//! Extensions : ce qui ne change que l'experience du joueur, chez lui (les mods « client » de Minecraft). Une
//! extension ne touche ni au monde ni aux regles : le serveur n'en sait rien, elle marche dans toutes les parties,
//! en solo comme en ligne. Elle se distingue ainsi des mods (`mods`), qui ajoutent du contenu au jeu et que le
//! serveur envoie a ses joueurs.
//!
//! - Les extensions livrees avec le jeu sont ecrites ici : boussole, mini-carte, images par seconde et ping, vision
//!   nocturne, equipement (armure et objet tenu, avec leur usure).
//! - Les autres sont dans le dossier `extensions`, a cote du jeu : un dossier (ou son archive .zip) avec
//!   `extension.json` et `extension.lua`, un script d'ecran du meme Lua que celui des mods, avec en plus ce que voit
//!   le joueur (vie, faim, cap, objet tenu, armure, images par seconde, ping). On les telecharge depuis Epicube Hub,
//!   on les depose a la main, ou on les cree depuis Parametres -> Extensions.
//!
//! Chacune s'allume et s'eteint par son interrupteur ; le choix est garde dans les parametres (`extension_<id>`).
use crate::mods::{self as cm, Draw, State};
use crate::settings::Settings;
use crate::ui::Ui;
use crate::App;
use glam::Vec3;
use shared::blocks;
use shared::items::Stack;
use shared::script::{kind, op, Api, Script, Val};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

/// Le dossier des extensions, a cote du jeu.
pub const DIR: &str = "extensions";
/// Le poids d'une extension, au plus.
const MAX_SIZE: usize = 4 << 20;
/// Temps accorde au script d'une extension par evenement, en millisecondes.
const EVENT_MS: u64 = 10;

pub const COMPASS: &str = "boussole";
pub const MINIMAP: &str = "mini-carte";
pub const FPS: &str = "images-ping";
pub const NIGHT: &str = "vision-nocturne";
pub const GEAR: &str = "equipement";

/// Une extension livree avec le jeu.
pub struct Builtin {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Allumee tant que le joueur n'a rien choisi.
    pub on: bool,
}

pub const BUILTINS: [Builtin; 5] = [
    Builtin { id: COMPASS, name: "Boussole", about: "En haut au milieu : le cap, les points cardinaux et les degrés.", on: true },
    Builtin { id: MINIMAP, name: "Mini-carte", about: "En haut à droite : les environs vus du ciel (ou la grotte), les joueurs, les créatures hostiles et la position.", on: true },
    Builtin { id: FPS, name: "Images par seconde et ping", about: "En haut à gauche : les images par seconde et la latence avec le serveur, en ms.", on: true },
    Builtin { id: NIGHT, name: "Vision nocturne", about: "On voit comme en plein jour, la nuit et sous terre. La touche N l'allume et l'éteint (Contrôles).", on: false },
    Builtin { id: GEAR, name: "Équipement", about: "En bas à droite : l'armure portée en colonne et l'objet tenu, avec les blocs ou les coups qu'il leur reste.", on: true },
];

/// Une extension est-elle allumee ? (Une extension installee l'est tant qu'on ne l'a pas eteinte.)
pub fn on(st: &Settings, id: &str) -> bool {
    st.extensions.get(id).copied().unwrap_or_else(|| BUILTINS.iter().find(|b| b.id == id).is_none_or(|b| b.on))
}

/// Allume ou eteint une extension ; un choix egal a l'etat d'origine s'efface du fichier.
pub fn set(st: &mut Settings, id: &str, value: bool) {
    let default = BUILTINS.iter().find(|b| b.id == id).is_none_or(|b| b.on);
    if value == default {
        st.extensions.remove(id);
    } else {
        st.extensions.insert(id.to_string(), value);
    }
}

/// Un reglage d'extension (la roue a cote de son interrupteur).
pub struct Param {
    /// Son nom dans le fichier des parametres (`reglage_<id>.<cle>`), en minuscules.
    pub key: &'static str,
    pub name: &'static str,
    pub kind: Knob,
}

/// La sorte d'un reglage.
pub enum Knob {
    /// Une valeur de `min` a `max`, par pas de `step` ; `unit` dit comment l'ecrire (« % » : la valeur fois cent).
    Range { min: f32, max: f32, step: f32, default: f32, unit: &'static str },
    /// Oui ou non (1 ou 0 dans le fichier).
    Flag { default: bool },
}

impl Knob {
    pub fn default(&self) -> f32 {
        match *self {
            Knob::Range { default, .. } => default,
            Knob::Flag { default } => default as u8 as f32,
        }
    }
}

/// La taille, que toutes les extensions qui dessinent ont.
const SIZE: Param = Param { key: "taille", name: "Taille", kind: Knob::Range { min: 0.5, max: 2.0, step: 0.25, default: 1.0, unit: "%" } };

/// Les reglages d'une extension : ceux de chaque extension du jeu, la taille pour une extension installee.
pub fn params(id: &str) -> Vec<Param> {
    match id {
        COMPASS => vec![SIZE, Param { key: "degres", name: "Cap en degrés", kind: Knob::Flag { default: true } }],
        MINIMAP => vec![
            SIZE,
            Param { key: "portee", name: "Portée", kind: Knob::Range { min: 32.0, max: 128.0, step: 16.0, default: 64.0, unit: " blocs" } },
            Param { key: "coordonnees", name: "Coordonnées", kind: Knob::Flag { default: true } },
            Param { key: "creatures", name: "Créatures hostiles", kind: Knob::Flag { default: true } },
        ],
        FPS => vec![SIZE, Param { key: "ping", name: "Ping", kind: Knob::Flag { default: true } }],
        NIGHT => vec![Param { key: "intensite", name: "Intensité", kind: Knob::Range { min: 0.25, max: 1.0, step: 0.25, default: 1.0, unit: "%" } }],
        GEAR => vec![SIZE, Param { key: "tenu", name: "Objet tenu", kind: Knob::Flag { default: true } }],
        _ => vec![SIZE],
    }
}

/// La valeur d'un reglage (sa valeur d'origine si le joueur n'y a pas touche).
pub fn param(st: &Settings, id: &str, key: &str) -> f32 {
    let Some(p) = params(id).into_iter().find(|p| p.key == key) else { return 1.0 };
    let v = st.ext_opts.get(&format!("{id}.{key}")).copied().unwrap_or(p.kind.default());
    match p.kind {
        Knob::Range { min, max, .. } => v.clamp(min, max),
        Knob::Flag { .. } => (v >= 0.5) as u8 as f32,
    }
}

/// Un reglage oui ou non.
pub fn flag(st: &Settings, id: &str, key: &str) -> bool {
    param(st, id, key) >= 0.5
}

/// Change un reglage ; une valeur egale a celle d'origine s'efface du fichier.
pub fn set_param(st: &mut Settings, id: &str, key: &str, v: f32) {
    let Some(p) = params(id).into_iter().find(|p| p.key == key) else { return };
    let k = format!("{id}.{key}");
    if (v - p.kind.default()).abs() < 1e-4 {
        st.ext_opts.remove(&k);
    } else {
        st.ext_opts.insert(k, v);
    }
}

/// Remet les reglages d'une extension a leur valeur d'origine.
pub fn reset_params(st: &mut Settings, id: &str) {
    st.ext_opts.retain(|k, _| k.split_once('.').is_none_or(|(i, _)| i != id));
}

/// Une valeur de reglage a l'ecran : « 125 % », « 64 blocs ».
pub fn shown(kind: &Knob, v: f32) -> String {
    match kind {
        Knob::Range { unit: "%", .. } => format!("{:.0} %", v * 100.0),
        Knob::Range { unit, .. } => format!("{v:.0}{unit}"),
        Knob::Flag { .. } => (if v >= 0.5 { "oui" } else { "non" }).to_string(),
    }
}

/// Le dossier `extensions` a change (installation, suppression, creation) : les scripts sont a recharger.
static GENERATION: AtomicU32 = AtomicU32::new(0);

fn changed() {
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

// ---------------------------------------------------------------------------------------------------------------
// Les extensions installees.

/// Une extension du dossier `extensions`.
#[derive(Clone)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    /// L'archive .zip de l'extension ; None pour un dossier (une extension en cours d'ecriture).
    pub file: Option<PathBuf>,
    pub path: PathBuf,
}

struct Manifest {
    id: String,
    name: String,
    description: String,
    author: String,
    version: String,
}

fn manifest(text: &str) -> Result<Manifest, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("extension.json illisible : {e}"))?;
    let field = |k: &str, max: usize| v[k].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).take(max).collect::<String>();
    let id = field("id", 32);
    if !shared::mods::valid_id(&id) {
        return Err("extension.json : « id » doit faire de 2 à 32 minuscules, chiffres et tirets".into());
    }
    if BUILTINS.iter().any(|b| b.id == id) {
        return Err(format!("extension.json : « {id} » est le nom d'une extension du jeu"));
    }
    let name = field("name", 48);
    Ok(Manifest { name: if name.is_empty() { id.clone() } else { name }, id, description: field("description", 200), author: field("author", 48), version: field("version", 16) })
}

/// Lit une archive : son manifeste et son script. Les fichiers sont a la racine, ou dans un seul dossier.
fn read_zip(bytes: &[u8]) -> Result<(Manifest, Option<String>), String> {
    use std::io::Read;
    if bytes.len() > MAX_SIZE {
        return Err("extension trop grosse (4 Mo au plus)".into());
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("archive illisible : {e}"))?;
    let json = zip.file_names().filter(|n| n.ends_with("extension.json")).min_by_key(|n| n.matches('/').count()).map(str::to_string).ok_or("extension.json absent de l'archive")?;
    let prefix = json.trim_end_matches("extension.json").to_string();
    let mut read = |name: &str| -> Option<String> {
        let mut f = zip.by_name(name).ok()?;
        let mut s = String::new();
        f.by_ref().take(MAX_SIZE as u64).read_to_string(&mut s).ok()?;
        Some(s)
    };
    let m = manifest(&read(&json).ok_or("extension.json illisible")?)?;
    Ok((m, read(&format!("{prefix}extension.lua"))))
}

/// Les extensions du dossier `extensions`, par ordre de nom.
pub fn scan() -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(DIR) else { return Vec::new() };
    let mut out: Vec<Installed> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let found = if path.is_dir() && path.join("extension.json").exists() {
            std::fs::read_to_string(path.join("extension.json")).map_err(|e| e.to_string()).and_then(|t| manifest(&t)).map(|m| (m, None))
        } else if path.is_file() && name.ends_with(".zip") && !name.starts_with('.') {
            std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| read_zip(&b)).map(|(m, _)| (m, Some(path.clone())))
        } else {
            continue;
        };
        match found {
            // Deux copies de la meme extension : la premiere trouvee l'emporte.
            Ok((m, file)) if !out.iter().any(|i| i.id == m.id) => out.push(Installed { id: m.id, name: m.name, description: m.description, author: m.author, version: m.version, file, path }),
            Ok(_) => {}
            Err(e) => eprintln!("[extension] {name} : {e}"),
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Le script d'une extension installee.
fn script_of(i: &Installed) -> Option<String> {
    match &i.file {
        Some(zip) => read_zip(&std::fs::read(zip).ok()?).ok()?.1,
        None => std::fs::read_to_string(i.path.join("extension.lua")).ok(),
    }
}

/// Ce que contient une extension neuve : un exemple court, a modifier.
const TEMPLATE_LUA: &str = r#"-- Une extension : elle dessine par-dessus le jeu, chez vous seulement.
-- Modifiez ce fichier, puis Parametres -> Extensions -> Recharger (ou relancez la partie).
-- Tout ce que l'on peut appeler est decrit dans docs/extensions.md.

-- L'evenement « hud » arrive a chaque image : on y dessine.
on("hud", function()
  local largeur, hauteur = draw.screen()
  -- L'heure du jeu, en bas a gauche, au-dessus du chat.
  local h = game.time()
  local texte = string.format("%02d:%02d", math.floor(h), math.floor((h % 1) * 60))
  draw.rect(2, hauteur - 44, draw.text_width(texte) + 6, 11, 0, 0, 0, 0.45)
  draw.text(5, hauteur - 42, texte, 1, 0.92, 0.7)
end)

-- Une touche enfoncee en jeu : son nom (« KeyK », « Digit1 », « F7 »...).
on("key", function(touche)
  if touche == "KeyK" then
    local vie, vie_max = player.health()
    chat("Il me reste " .. vie .. " points de vie sur " .. vie_max .. ".")
  end
end)
"#;

/// Cree une extension neuve dans le dossier `extensions` et rend son dossier.
pub fn create() -> Result<PathBuf, String> {
    let mut n = 1;
    let (id, dir) = loop {
        let id = if n == 1 { "mon-extension".to_string() } else { format!("mon-extension-{n}") };
        let dir = Path::new(DIR).join(&id);
        if !dir.exists() && !Path::new(DIR).join(format!("{id}.zip")).exists() {
            break (id, dir);
        }
        n += 1;
        if n > 999 {
            return Err("trop d'extensions « mon-extension »".into());
        }
    };
    let json = serde_json::json!({
        "id": id,
        "name": if n == 1 { "Mon extension".to_string() } else { format!("Mon extension {n}") },
        "version": "1.0.0",
        "description": "Ce que fait l'extension, en une phrase.",
        "author": "Moi",
    });
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("extension.json"), serde_json::to_string_pretty(&json).unwrap_or_default()).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("extension.lua"), TEMPLATE_LUA).map_err(|e| e.to_string())?;
    changed();
    Ok(dir)
}

// ---------------------------------------------------------------------------------------------------------------
// La bibliotheque d'Epicube Hub.

const GAME: &str = "epicube-craft";

/// Une extension publiee sur Epicube Hub.
#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub size: u64,
    sha256: String,
}

enum Reply {
    List(Result<Vec<Entry>, String>),
    Installed(String, Result<(), String>),
}

fn problem(e: crate::plat::Fail) -> String {
    match e {
        crate::plat::Fail::Status(r) if r.status == 404 => "le Hub ne propose pas encore d'extensions".to_string(),
        crate::plat::Fail::Status(r) => format!("le Hub a répondu {}", r.status),
        crate::plat::Fail::Transport => "Epicube Hub est injoignable".to_string(),
    }
}

async fn fetch_list() -> Result<Vec<Entry>, String> {
    let url = format!("{}/api/games/{GAME}/extensions", crate::plat::hub());
    let value = crate::plat::Req::get(&url).timeout(60).call().await.map_err(problem)?.json().ok_or_else(|| "réponse du Hub illisible".to_string())?;
    let field = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    Ok(value
        .as_array()
        .ok_or("réponse du Hub illisible")?
        .iter()
        .map(|v| Entry {
            id: field(v, "slug"),
            name: field(v, "name"),
            description: field(v, "description"),
            author: field(v, "author"),
            version: field(v, "version"),
            size: v["size_bytes"].as_u64().unwrap_or(0),
            sha256: field(v, "sha256"),
        })
        .filter(|e| shared::mods::valid_id(&e.id) && !BUILTINS.iter().any(|b| b.id == e.id))
        .collect())
}

/// Telecharge une extension, la verifie, et la range dans le dossier `extensions`.
async fn fetch_one(e: &Entry) -> Result<(), String> {
    let url = format!("{}/api/games/{GAME}/extensions/{}/download", crate::plat::hub(), e.id);
    let bytes = crate::plat::Req::get(&url).timeout(60).call().await.map_err(problem)?.body;
    if bytes.len() > MAX_SIZE {
        return Err("extension trop grosse".into());
    }
    if shared::mods::hex(&shared::mods::hash_of(&bytes)) != e.sha256 {
        return Err("le fichier reçu n'est pas celui annoncé par le Hub".into());
    }
    let (m, _) = read_zip(&bytes)?;
    if m.id != e.id {
        return Err("l'archive ne contient pas l'extension attendue".into());
    }
    std::fs::create_dir_all(DIR).map_err(|e| e.to_string())?;
    // Ecrit a cote puis renomme : une coupure ne laisse pas une extension a moitie ecrite.
    let (tmp, dest) = (Path::new(DIR).join(format!(".{}.part", e.id)), Path::new(DIR).join(format!("{}.zip", e.id)));
    std::fs::write(&tmp, &bytes).and_then(|_| std::fs::rename(&tmp, &dest)).map_err(|e| e.to_string())
}

/// La page Parametres -> Extensions : ce qui est la, et la bibliotheque.
pub struct Page {
    pub installed: Vec<Installed>,
    /// None : la liste du Hub n'est pas encore demandee ou arrivee.
    pub hub: Option<Result<Vec<Entry>, String>>,
    asked: bool,
    /// 0 : les extensions du joueur ; 1 : la bibliotheque.
    pub tab: u8,
    pub busy: Option<String>,
    pub note: Option<String>,
    pub page: usize,
    /// Les reglages ouverts (la roue d'une extension), et le curseur que l'on tire.
    pub settings: Option<String>,
    pub drag: Option<u8>,
    rx: Receiver<Reply>,
    tx: Sender<Reply>,
}

impl Page {
    pub fn open() -> Page {
        let (tx, rx) = mpsc::channel();
        Page { installed: scan(), hub: None, asked: false, tab: 0, busy: None, note: None, page: 0, settings: None, drag: None, rx, tx }
    }

    /// Montre la bibliotheque (et demande sa liste la premiere fois).
    pub fn show_hub(&mut self) {
        self.tab = 1;
        self.page = 0;
        if !self.asked {
            self.asked = true;
            let tx = self.tx.clone();
            crate::plat::spawn(async move {
                let _ = tx.send(Reply::List(fetch_list().await));
            });
        }
    }

    pub fn poll(&mut self) {
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::List(list) => self.hub = Some(list),
                Reply::Installed(id, result) => {
                    self.busy = None;
                    self.rescan();
                    self.note = Some(match result {
                        Ok(()) => format!("« {id} » est installée."),
                        Err(e) => format!("« {id} » n'a pas pu être installée : {e}"),
                    });
                }
            }
        }
    }

    /// Relit le dossier ; les scripts des parties en cours se rechargent.
    pub fn rescan(&mut self) {
        self.installed = scan();
        changed();
    }

    pub fn installed(&self, id: &str) -> Option<&Installed> {
        self.installed.iter().find(|i| i.id == id)
    }

    pub fn install(&mut self, e: &Entry) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(e.id.clone());
        self.note = None;
        let (tx, e) = (self.tx.clone(), e.clone());
        crate::plat::spawn(async move {
            let result = fetch_one(&e).await;
            let _ = tx.send(Reply::Installed(e.id, result));
        });
    }

    /// Supprime une extension telechargee (une archive ; un dossier reste : c'est le travail de son createur).
    pub fn remove(&mut self, id: &str) {
        for i in self.installed.iter().filter(|i| i.id == id) {
            if let Some(file) = &i.file {
                let _ = std::fs::remove_file(file);
            }
        }
        self.rescan();
        self.note = Some(format!("« {id} » est supprimée."));
    }

    pub fn create(&mut self) {
        self.note = Some(match create() {
            Ok(dir) => {
                crate::plat::open_path(&dir.to_string_lossy());
                format!("Extension créée dans {} : modifiez extension.lua.", dir.display())
            }
            Err(e) => format!("Extension non créée : {e}"),
        });
        self.installed = scan();
    }

    pub fn open_dir(&mut self) {
        let _ = std::fs::create_dir_all(DIR);
        let full = std::fs::canonicalize(DIR).unwrap_or_else(|_| PathBuf::from(DIR));
        if !crate::plat::open_path(&full.to_string_lossy()) {
            self.note = Some(format!("Le dossier des extensions : {}", full.display()));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Les scripts des extensions installees.

/// Fonctions propres aux extensions (les autres sont celles des scripts d'ecran des mods).
mod eop {
    pub const FPS: u32 = 500;
    pub const PING: u32 = 501;
    pub const TIME: u32 = 502;
    pub const DIMENSION: u32 = 503;
    pub const HEALTH: u32 = 504;
    pub const FOOD: u32 = 505;
    pub const LOOK: u32 = 506;
    pub const HELD: u32 = 507;
    pub const ARMOR: u32 = 508;
    pub const MODE: u32 = 509;
}

const EXT_PRELUDE: &str = r#"
game = {
  fps = function() return call(500) end,
  ping = function() return call(501) end,
  time = function() return call(502) end,
  dimension = function() return call(503) end,
  mode = function() return call(509) end,
}
player.health = function() return call(504) end
player.food = function() return call(505) end
player.look = function() return call(506) end
player.held = function() return call(507) end
player.armor = function(i) return call(508, i) end
send = function() end
"#;

/// Un objet vu d'une extension : son nom, son nombre, l'usure qui lui reste, son usure neuve, son numero.
#[derive(Clone, Default)]
struct ItemView(Option<(String, u8, u16, u16, u16)>);

impl ItemView {
    fn of(st: Option<Stack>) -> ItemView {
        ItemView(st.map(|s| (shared::items::name(s.id), s.n, s.dur, shared::items::max_dur(s.id), s.id)))
    }
    fn vals(&self) -> Vec<Val> {
        match &self.0 {
            Some((name, n, dur, max, id)) => vec![Val::Str(name.clone()), Val::Num(*n as f64), Val::Num(*dur as f64), Val::Num(*max as f64), Val::Num(*id as f64)],
            None => vec![Val::Nil],
        }
    }
}

/// Ce que les scripts voient du jeu a cette image.
#[derive(Clone, Default)]
struct Seen {
    fps: f32,
    ping: f32,
    time: f32,
    dim: u8,
    mode: u8,
    health: (f32, f32),
    food: f32,
    look: (f32, f32),
    held: ItemView,
    armor: [ItemView; 4],
}

fn api(id: &str, state: &Rc<RefCell<State>>, seen: &Rc<RefCell<Seen>>) -> Api {
    let base = cm::api(id, state);
    let (state, seen) = (state.clone(), seen.clone());
    Rc::new(move |code: u32, a: &[Val]| -> Result<Vec<Val>, String> {
        let n = |v: f32| Val::Num(v as f64);
        let s = seen.borrow();
        Ok(match code {
            eop::FPS => vec![n(s.fps.round())],
            eop::PING => vec![n(s.ping.round())],
            eop::TIME => vec![n(s.time)],
            eop::DIMENSION => vec![n(s.dim as f32)],
            eop::MODE => vec![n(s.mode as f32)],
            eop::HEALTH => vec![n(s.health.0), n(s.health.1)],
            eop::FOOD => vec![n(s.food)],
            eop::LOOK => vec![n(s.look.0), n(s.look.1)],
            eop::HELD => s.held.vals(),
            eop::ARMOR => {
                let i = match a.first() {
                    Some(Val::Num(i)) if (1.0..=4.0).contains(i) => *i as usize - 1,
                    _ => return Err("player.armor(i) : i va de 1 (tête) à 4 (pieds)".into()),
                };
                s.armor[i].vals()
            }
            // Une icone se demande aussi par le numero de l'objet (celui que rendent player.held et player.armor).
            op::C_ICON if matches!(a.get(3), Some(Val::Num(_))) => {
                let mut st = state.borrow_mut();
                if let (Some(Val::Num(x)), Some(Val::Num(y)), Some(Val::Num(id))) = (a.first(), a.get(1), a.get(3)) {
                    if st.draws.len() < 2000 && *id >= 0.0 && *id < u16::MAX as f64 {
                        let size = match a.get(2) {
                            Some(Val::Num(z)) => *z as f32,
                            _ => 16.0,
                        };
                        st.draws.push(Draw::Icon { x: *x as f32, y: *y as f32, size, id: *id as u16 });
                    }
                }
                Vec::new()
            }
            _ => {
                drop(s);
                return base(code, a);
            }
        })
    })
}

struct Running {
    id: String,
    state: Rc<RefCell<State>>,
    script: Script,
}

/// Les scripts des extensions allumees, dans la partie en cours.
#[derive(Default)]
pub struct Runtime {
    /// Ce qui a ete charge : le numero du dossier et les extensions allumees.
    loaded: Option<(u32, Vec<String>)>,
    running: Vec<Running>,
    seen: Rc<RefCell<Seen>>,
}

impl Runtime {
    /// Charge les scripts des extensions allumees, si le dossier ou les interrupteurs ont change.
    fn sync(&mut self, st: &Settings) {
        let generation = GENERATION.load(Ordering::Relaxed);
        let wanted: Vec<String> = st.extensions.iter().filter(|(_, on)| !**on).map(|(id, _)| id.clone()).collect();
        if self.loaded.as_ref().is_some_and(|(g, off)| *g == generation && *off == wanted) {
            return;
        }
        self.loaded = Some((generation, wanted));
        self.running.clear();
        for i in scan().into_iter().filter(|i| on(st, &i.id)) {
            let Some(source) = script_of(&i) else { continue };
            let state = Rc::new(RefCell::new(State::default()));
            let prelude = cm::prelude().replacen("\nreturn function(kind", &format!("{EXT_PRELUDE}\nreturn function(kind"), 1);
            match Script::lua(&format!("{}/extension.lua", i.id), &prelude, &source, api(&i.id, &state, &self.seen)) {
                Ok(script) => {
                    println!("Extension chargée : {} {}", i.name, i.version);
                    self.running.push(Running { id: i.id, state, script });
                }
                Err(e) => eprintln!("[extension {}] extension.lua n'a pas pu être chargé : {e}", i.id),
            }
        }
    }

    fn emit(&mut self, event: &str, args: &[Val]) {
        for r in &mut self.running {
            if !r.state.borrow().listens.contains(event) {
                continue;
            }
            let mut vals = vec![Val::Str(event.to_string()), Val::Nil, Val::Nil];
            vals.extend_from_slice(args);
            if let Err(e) = r.script.handle(kind::EVENT, &vals, EVENT_MS) {
                let mut st = r.state.borrow_mut();
                st.errors += 1;
                if st.errors <= 20 {
                    eprintln!("[extension {}] événement « {event} » : {e}", r.id);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La mini-carte : les colonnes autour du joueur, gardees d'une image a l'autre et relues peu a peu.

/// Blocs de cote de la mini-carte.
const MAP: i32 = 64;

#[derive(Default)]
struct MapCache {
    /// (x, z) relatifs a l'origine du monde charge -> (couleur, hauteur, instant de la lecture).
    cols: HashMap<(i32, i32), ([u8; 3], i32, f32)>,
    /// Ce qui oblige a tout relire : l'origine, le monde, le plafond de la vue en grotte.
    key: ([i32; 2], u8, Option<i32>),
    /// Augmente quand une colonne lue change d'aspect : le dessin est alors a refaire.
    version: u64,
    /// Le dernier dessin (ses rectangles) et ce dont il depend : la case du joueur, la portee, la grotte, la
    /// version des colonnes et la place a l'ecran. Il resert tant que rien de cela ne bouge.
    drawn: Option<(MapDraw, Vec<([f32; 4], [f32; 4])>)>,
    /// La case du joueur et la portee pour lesquelles plus aucune colonne ne manque : inutile de les chercher.
    full: Option<(i32, i32, i32)>,
    /// Ou en est la relecture des colonnes vieillies (une case apres l'autre).
    cursor: usize,
}

#[derive(Clone, Copy, PartialEq)]
struct MapDraw {
    at: (i32, i32),
    n: i32,
    cave: Option<i32>,
    version: u64,
    screen: [f32; 3],
}

/// Colonnes manquantes lues par image (on arrive dans un endroit neuf), et colonnes vieillies relues par image :
/// peu a la fois, pour ne jamais faire d'a-coup.
const MAP_NEW: usize = 1400;
const MAP_OLD: usize = 48;

thread_local! {
    static MAP_CACHE: RefCell<MapCache> = RefCell::new(MapCache::default());
}

/// Le cap, en degres : 0 au nord (-Z), 90 a l'est (+X), comme les boussoles.
fn bearing(yaw: f32) -> f32 {
    yaw.sin().atan2(-yaw.cos()).to_degrees().rem_euclid(360.0)
}

fn mul(c: [u8; 3], k: f32) -> [u8; 3] {
    c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8)
}

fn rgba(c: [u8; 3], a: f32) -> [f32; 4] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, a]
}

/// La couleur d'une jauge d'usure : verte pleine, rouge vide.
fn wear_color(k: f32) -> [f32; 4] {
    let k = k.clamp(0.0, 1.0);
    [(2.0 * (1.0 - k)).min(1.0), (2.0 * k).min(1.0) * 0.9 + 0.1, 0.25, 1.0]
}

impl App {
    /// La vision nocturne de l'extension : allumee, et pas eteinte par sa touche.
    pub(crate) fn ext_night_vision(&self) -> bool {
        on(&self.opts, NIGHT) && !self.night_off
    }

    /// La lumiere de la vision nocturne (son reglage d'intensite).
    pub(crate) fn ext_night_level(&self) -> f32 {
        param(&self.opts, NIGHT, "intensite")
    }

    /// L'echelle d'une extension du jeu : celle de l'interface fois son reglage de taille.
    fn ext_scale(&self, id: &str, s: f32) -> f32 {
        s * param(&self.opts, id, "taille")
    }

    /// La place que prend la boussole en haut de l'ecran (les barres de boss descendent d'autant).
    pub(crate) fn ext_top(&self, s: f32) -> f32 {
        if on(&self.opts, COMPASS) && self.joined {
            let k = self.ext_scale(COMPASS, s);
            if flag(&self.opts, COMPASS, "degres") { 24.0 * k } else { 15.0 * k }
        } else {
            0.0
        }
    }

    /// La place que prend la mini-carte a droite (les effets se rangent a sa gauche).
    pub(crate) fn ext_right(&self, s: f32) -> f32 {
        if on(&self.opts, MINIMAP) && self.joined {
            self.map_size(s) + 8.0 * s
        } else {
            0.0
        }
    }

    /// Le cote de la mini-carte a l'ecran.
    fn map_size(&self, s: f32) -> f32 {
        (MAP as f32 * self.ext_scale(MINIMAP, s)).floor()
    }

    /// Le haut de la mini-carte : sous la languette des amis.
    fn map_top(s: f32) -> f32 {
        26.0 * s
    }

    /// Ou commencent les notifications en haut a droite : sous la languette des amis, ou sous la mini-carte (et ses
    /// coordonnees) quand elle est la.
    pub(crate) fn ext_toasts_top(&self, s: f32) -> f32 {
        if on(&self.opts, MINIMAP) && self.joined {
            let k = self.ext_scale(MINIMAP, s);
            let coords = if flag(&self.opts, MINIMAP, "coordonnees") { 14.0 * k } else { 2.0 * s };
            (App::map_top(s) + self.map_size(s) + coords + 4.0 * s).floor()
        } else {
            26.0 * s
        }
    }

    /// La hauteur et la largeur de la colonne de l'equipement (les sous-titres et la sauvegarde s'en ecartent).
    pub(crate) fn ext_gear_size(&self, s: f32) -> (f32, f32) {
        let rows = self.gear_rows();
        if rows.is_empty() || !on(&self.opts, GEAR) || !self.joined {
            return (0.0, 0.0);
        }
        let s = self.ext_scale(GEAR, s);
        let tw = rows.iter().map(|(_, t, _)| Ui::text_width(t, s)).fold(0.0, f32::max);
        (rows.len() as f32 * 18.0 * s + 6.0 * s, tw + 26.0 * s)
    }

    /// L'equipement montre : l'armure portee (tete en haut), puis l'objet tenu ; le texte et sa couleur.
    fn gear_rows(&self) -> Vec<(Stack, String, [f32; 4])> {
        let mut out = Vec::new();
        // Le reglage « objet tenu » eteint : l'armure seule.
        let tenu = flag(&self.opts, GEAR, "tenu");
        let held = self.inv.get(self.sel).copied().flatten().filter(|_| tenu);
        for st in self.armor.iter().copied().flatten().chain(held).chain(self.offhand.filter(|_| tenu)) {
            let max = shared::items::max_dur(st.id);
            let (text, color) = if max > 0 {
                (format!("{}/{max}", st.dur), wear_color(st.dur as f32 / max as f32))
            } else {
                (format!("{}", self.count_of(st.id)), [1.0; 4])
            };
            out.push((st, text, color));
        }
        out
    }

    /// Combien le joueur en porte en tout (pour un objet sans usure : des blocs, des fleches...).
    fn count_of(&self, id: u16) -> u32 {
        self.inv.iter().flatten().chain(self.offhand.iter()).filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }

    /// Les extensions livrees avec le jeu, sous les fenetres et les menus.
    pub(crate) fn draw_extensions(&self, ui: &mut Ui, s: f32) {
        if !self.joined {
            return;
        }
        if on(&self.opts, FPS) && !self.debug {
            self.ext_fps(ui, s);
        }
        if on(&self.opts, COMPASS) {
            self.ext_compass(ui, s);
        }
        if on(&self.opts, MINIMAP) {
            self.ext_minimap(ui, s);
        }
        if on(&self.opts, GEAR) {
            self.ext_gear(ui, s);
        }
    }

    fn ext_fps(&self, ui: &mut Ui, s: f32) {
        let ping_shown = flag(&self.opts, FPS, "ping");
        let s = self.ext_scale(FPS, s);
        let fps = self.fps.round();
        let ping = self.ping_ms.round();
        let fc = if fps >= 50.0 { [0.5, 1.0, 0.5, 1.0] } else if fps >= 25.0 { [1.0, 0.9, 0.4, 1.0] } else { [1.0, 0.45, 0.4, 1.0] };
        let pc = if ping <= 80.0 { [0.5, 1.0, 0.5, 1.0] } else if ping <= 200.0 { [1.0, 0.9, 0.4, 1.0] } else { [1.0, 0.45, 0.4, 1.0] };
        let (a, b) = (format!("{fps:.0} FPS"), format!("{ping:.0} ms"));
        let (wa, wb, gap) = (Ui::text_width(&a, s), Ui::text_width(&b, s), 8.0 * s);
        let (x, y) = (2.0 * s, 2.0 * s);
        let bw = if ping_shown { wa + gap + wb + 8.0 * s } else { wa + 8.0 * s };
        ui.rect(x, y, bw, 12.0 * s, [0.0, 0.0, 0.0, 0.45]);
        ui.text(x + 4.0 * s, y + 2.0 * s, s, &a, fc);
        if ping_shown {
            ui.rect((x + 4.0 * s + wa + gap / 2.0).floor(), y + 3.0 * s, s, 6.0 * s, [1.0, 1.0, 1.0, 0.3]);
            ui.text(x + 4.0 * s + wa + gap, y + 2.0 * s, s, &b, pc);
        }
    }

    fn ext_compass(&self, ui: &mut Ui, s: f32) {
        let degrees = flag(&self.opts, COMPASS, "degres");
        let s = self.ext_scale(COMPASS, s);
        let w = ui.w;
        let bw = (200.0 * s).min(w * 0.45).floor();
        let bh = 12.0 * s;
        let (x0, y0) = (((w - bw) / 2.0).floor(), 2.0 * s);
        let cx = (w / 2.0).floor();
        let cap = bearing(self.yaw);
        // On voit 140 degres de part et d'autre ; tout palit vers les bords.
        let span = 140.0;
        let ppd = bw / span;
        ui.rect(x0, y0, bw, bh, [0.0, 0.0, 0.0, 0.45]);
        ui.rect(x0, y0 + bh - s, bw, s, [1.0, 1.0, 1.0, 0.12]);
        let first = ((cap - span / 2.0) / 15.0).ceil() as i32;
        let last = ((cap + span / 2.0) / 15.0).floor() as i32;
        for k in first..=last {
            let deg = k * 15;
            let off = deg as f32 - cap;
            let x = cx + off * ppd;
            let fade = (1.0 - (off.abs() / (span / 2.0))).clamp(0.0, 1.0).powf(0.6);
            let name = match deg.rem_euclid(360) {
                0 => "N",
                45 => "NE",
                90 => "E",
                135 => "SE",
                180 => "S",
                225 => "SO",
                270 => "O",
                315 => "NO",
                _ => "",
            };
            if name.is_empty() {
                ui.rect(x.floor(), y0 + bh - 4.0 * s, s, 3.0 * s, [1.0, 1.0, 1.0, 0.6 * fade]);
            } else {
                let col = if name == "N" { [1.0, 0.35, 0.3, fade] } else if name.len() == 1 { [1.0, 1.0, 1.0, fade] } else { [0.75, 0.78, 0.85, fade] };
                let tw = Ui::text_width(name, s);
                ui.text((x - tw / 2.0).floor(), y0 + 2.0 * s, s, name, col);
            }
        }
        // Le repere du milieu, et le cap en degres dessous.
        ui.rect(cx - s, y0 - s, 2.0 * s, 2.0 * s, [0.95, 0.75, 0.2, 1.0]);
        ui.rect(cx - s, y0 + bh - s, 2.0 * s, 2.0 * s, [0.95, 0.75, 0.2, 1.0]);
        if !degrees {
            return;
        }
        let deg = format!("{:.0}°", cap.round() % 360.0);
        let tw = Ui::text_width(&deg, s);
        ui.rect((cx - tw / 2.0 - 3.0 * s).floor(), y0 + bh + s, tw + 6.0 * s, 9.0 * s, [0.0, 0.0, 0.0, 0.45]);
        ui.text((cx - tw / 2.0).floor(), y0 + bh + 2.0 * s, s, &deg, [0.95, 0.85, 0.55, 1.0]);
    }

    /// La couleur et la hauteur d'une colonne vue d'en haut (ou du plafond `cave`, sous terre). None : pas chargee.
    fn map_column(&self, x: i32, z: i32, cave: Option<i32>, tints: &mut HashMap<(i32, i32), [[f32; 3]; 3]>) -> Option<([u8; 3], i32)> {
        if !self.world.chunks.contains_key(&(x >> 4, z >> 4)) {
            return None;
        }
        let top = match cave {
            Some(c) => c,
            None => self.world.column_top(x, z),
        };
        if top < 0 {
            return Some(([16, 16, 20], 0));
        }
        let (b, y, depth) = shared::ezu::column(|yy| self.world.block(x, yy, z).0, top);
        let mut c = crate::ezu::color(b);
        // L'herbe, le feuillage et l'eau prennent la teinte de leur pays, comme dans le monde.
        let which = if b == blocks::WATER {
            Some(2)
        } else if blocks::foliage(b) {
            Some(1)
        } else if b == blocks::GRASS || b == blocks::TALLGRASS {
            Some(0)
        } else {
            None
        };
        if let (Some(k), 0) = (which, self.dim) {
            let (ax, az) = (x + self.origin[0], z + self.origin[1]);
            let seed = self.world_seed;
            let t = tints.entry((ax >> 2, az >> 2)).or_insert_with(|| {
                use shared::pays::Pays;
                let p = shared::gen::pays_at(seed, ax, az);
                let refs = [Pays::Plains.grass_color(), Pays::Plains.foliage_color(), Pays::Plains.water_color()];
                let now = [p.grass_color(), p.foliage_color(), p.water_color()];
                std::array::from_fn(|i| std::array::from_fn(|j| now[i][j] as f32 / (refs[i][j] as f32).max(1.0)))
            });
            c = std::array::from_fn(|j| (c[j] as f32 * t[k][j]).clamp(0.0, 255.0) as u8);
        }
        if depth > 0 {
            c = mul(c, 1.0 - (depth.min(12) as f32) * 0.04);
        }
        if let Some(ceiling) = cave {
            // Sous terre : les murs en sombre, le sol d'autant plus sombre qu'il est bas.
            c = if y >= ceiling { [38, 38, 44] } else { mul(c, 1.0 - ((ceiling - y).min(14) as f32) * 0.045) };
        }
        Some((c, y))
    }

    /// Sous terre ? Du solide au-dessus de la tete (pas un feuillage ni de l'eau), ou un monde a plafond.
    fn map_cave(&self) -> Option<i32> {
        let (x, y, z) = (self.pos.x.floor() as i32, self.pos.y.floor() as i32, self.pos.z.floor() as i32);
        if self.dim == 1 {
            return Some(y + 2);
        }
        let top = self.world.column_top(x, z);
        let solid = (y + 2..=top).filter(|&yy| {
            let b = self.world.block(x, yy, z).0;
            b != blocks::AIR && !blocks::foliage(b) && blocks::shape(b) == blocks::Shape::Cube
        });
        (solid.count() >= 3).then_some(y + 2)
    }

    fn ext_minimap(&self, ui: &mut Ui, s: f32) {
        let size = self.map_size(s);
        let (x0, y0) = ((ui.w - size - 4.0 * s).floor(), App::map_top(s));
        // Les reperes (fleche, nord, coordonnees) suivent la taille ; la portee dit combien de blocs on voit.
        let s = self.ext_scale(MINIMAP, s);
        let n = (param(&self.opts, MINIMAP, "portee") as i32 / 2 * 2).max(2);
        let cell = size / n as f32;
        // Le bord de la case `i` : arrondi au pixel, pour que les cases se touchent sans trou.
        let edge = |o: f32, i: i32| (o + i as f32 * cell).floor();
        let (px, pz) = (self.pos.x.floor() as i32, self.pos.z.floor() as i32);
        let cave = self.map_cave();
        let half = n / 2;
        let now = self.clock;
        MAP_CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            let key = (self.origin, self.dim, cave);
            if cache.key != key {
                cache.cols.clear();
                cache.key = key;
                cache.version += 1;
                cache.full = None;
            }
            // Ce qui manque d'abord, puis ce qui est vieux de plus de trois secondes ; un peu a chaque image.
            let mut tints = HashMap::new();
            let cells = (n * n) as usize;
            let cell_at = |i: usize| (px + (i % n as usize) as i32 - half, pz + (i / n as usize) as i32 - half);
            // Les colonnes qui manquent (on vient d'arriver, ou de bouger) : toutes les cases sont passees en revue,
            // tant qu'il en manque.
            if cache.full != Some((px, pz, n)) {
                let (mut budget, mut left) = (MAP_NEW, false);
                for i in 0..cells {
                    let (x, z) = cell_at(i);
                    if cache.cols.contains_key(&(x, z)) {
                        continue;
                    }
                    if budget == 0 {
                        left = true;
                        break;
                    }
                    budget -= 1;
                    match self.map_column(x, z, cave, &mut tints) {
                        Some((c, h)) => {
                            cache.cols.insert((x, z), (c, h, now));
                            cache.version += 1;
                        }
                        // Pas encore chargee : on la cherchera encore.
                        None => left = true,
                    }
                }
                cache.full = (!left).then_some((px, pz, n));
            }
            // Les colonnes vieilles de plus de trois secondes : quelques cases par image, l'une apres l'autre.
            let mut budget = MAP_OLD;
            for _ in 0..cells.min(256) {
                let (x, z) = cell_at(cache.cursor % cells);
                cache.cursor = cache.cursor.wrapping_add(1);
                let Some(old) = cache.cols.get(&(x, z)).copied() else { continue };
                if now - old.2 <= 3.0 {
                    continue;
                }
                if let Some((c, h)) = self.map_column(x, z, cave, &mut tints) {
                    if (old.0, old.1) != (c, h) {
                        cache.version += 1;
                    }
                    cache.cols.insert((x, z), (c, h, now));
                }
                budget -= 1;
                if budget == 0 {
                    break;
                }
            }
            if cache.cols.len() > 4 * (n * n).max(MAP * MAP) as usize {
                cache.cols.retain(|(x, z), _| (x - px).abs() <= n && (z - pz).abs() <= n);
            }
            ui.bevel(x0 - 2.0 * s, y0 - 2.0 * s, size + 4.0 * s, size + 4.0 * s, s, [0.04, 0.04, 0.06, 0.9], [0.55, 0.5, 0.42, 1.0], [0.1, 0.08, 0.06, 1.0]);
            let want = MapDraw { at: (px, pz), n, cave, version: cache.version, screen: [x0, y0, cell] };
            if let Some((_, rects)) = cache.drawn.as_ref().filter(|d| d.0 == want) {
                for (r, c) in rects {
                    ui.rect(r[0], r[1], r[2], r[3], *c);
                }
                return;
            }
            let mut rects = Vec::with_capacity(1024);
            // Une rangee a la fois, les points voisins de la meme couleur en un seul rectangle.
            for dz in -half..half {
                let (y, rh) = (edge(y0, dz + half), edge(y0, dz + half + 1) - edge(y0, dz + half));
                let mut run: Option<(f32, [f32; 4])> = None;
                for dx in -half..=half {
                    let col = (dx < half).then(|| {
                        let (x, z) = (px + dx, pz + dz);
                        match cache.cols.get(&(x, z)) {
                            Some(&(c, h, _)) => {
                                // L'ombre des cartes : plus clair si plus haut que la colonne au nord, plus sombre si plus bas.
                                let k = match cache.cols.get(&(x, z - 1)) {
                                    Some(&(_, hn, _)) if cave.is_none() && h > hn => 1.12,
                                    Some(&(_, hn, _)) if cave.is_none() && h < hn => 0.82,
                                    _ => 1.0,
                                };
                                rgba(mul(c, k), 1.0)
                            }
                            None => [0.08, 0.08, 0.1, 1.0],
                        }
                    });
                    let x = edge(x0, dx + half);
                    match (run, col) {
                        (Some((_, rc)), Some(c)) if rc == c => {}
                        (prev, next) => {
                            if let Some((rx, rc)) = prev {
                                rects.push(([rx, y, x - rx, rh], rc));
                            }
                            run = next.map(|c| (x, c));
                        }
                    }
                }
            }
            for (r, c) in &rects {
                ui.rect(r[0], r[1], r[2], r[3], *c);
            }
            cache.drawn = Some((want, rects));
        });
        let inside = |p: Vec3| -> Option<(f32, f32)> {
            let (dx, dz) = (p.x - self.pos.x, p.z - self.pos.z);
            (dx.abs() < half as f32 - 1.0 && dz.abs() < half as f32 - 1.0).then(|| (x0 + (dx + half as f32) * cell, y0 + (dz + half as f32) * cell))
        };
        // Les creatures hostiles en rouge (si le reglage les montre), les autres joueurs en blanc.
        let hostiles = flag(&self.opts, MINIMAP, "creatures");
        for m in self.mobs.values().filter(|m| hostiles && shared::mobs::hostile(m.kind)) {
            if let Some((mx, my)) = inside(m.shown) {
                ui.rect((mx - s).floor(), (my - s).floor(), 2.0 * s, 2.0 * s, [0.95, 0.2, 0.15, 1.0]);
            }
        }
        for r in self.others.values() {
            if let Some((mx, my)) = inside(r.shown) {
                ui.rect((mx - 2.0 * s).floor(), (my - 2.0 * s).floor(), 4.0 * s, 4.0 * s, [0.0, 0.0, 0.0, 0.8]);
                ui.rect((mx - s).floor(), (my - s).floor(), 2.0 * s, 2.0 * s, [1.0, 1.0, 1.0, 1.0]);
            }
        }
        // Le joueur : une fleche qui tourne avec son regard, le nord en haut de la carte.
        let (cx, cy) = (x0 + size / 2.0, y0 + size / 2.0);
        let a = bearing(self.yaw).to_radians();
        let (sin, cos) = a.sin_cos();
        let turn = |(x, y): (f32, f32), k: f32| [cx + (x * cos - y * sin) * k * s, cy + (x * sin + y * cos) * k * s];
        let uv = [Ui::white(); 4];
        let arrow = [(0.0, -4.5), (3.2, 3.5), (0.0, 1.6), (-3.2, 3.5)];
        ui.quad4(arrow.map(|p| turn(p, 1.45)), uv, [[0.0, 0.0, 0.0, 0.85]; 4]);
        ui.quad4(arrow.map(|p| turn(p, 1.0)), uv, [[1.0, 1.0, 1.0, 1.0], [0.95, 0.75, 0.2, 1.0], [0.95, 0.75, 0.2, 1.0], [0.95, 0.75, 0.2, 1.0]]);
        // Le nord, et la position dessous.
        ui.rect((cx - 4.0 * s).floor(), y0, 8.0 * s, 9.0 * s, [0.0, 0.0, 0.0, 0.55]);
        ui.text((cx - Ui::text_width("N", s) / 2.0).floor(), y0 + s, s, "N", [1.0, 0.35, 0.3, 1.0]);
        if flag(&self.opts, MINIMAP, "coordonnees") {
            let p = self.abs(self.pos);
            let line = format!("{} {} {}", p[0].floor(), p[1].floor(), p[2].floor());
            let tw = Ui::text_width(&line, s);
            let ly = y0 + size + 4.0 * s;
            ui.rect((cx - tw / 2.0 - 3.0 * s).floor(), ly, tw + 6.0 * s, 10.0 * s, [0.0, 0.0, 0.0, 0.45]);
            ui.text((cx - tw / 2.0).floor(), ly + 1.5 * s, s, &line, [1.0; 4]);
        }
        if cave.is_some() {
            let tag = "grotte";
            let tw = Ui::text_width(tag, s);
            ui.text((x0 + size - tw - 2.0 * s).floor(), y0 + size - 9.0 * s, s, tag, [0.8, 0.8, 0.85, 0.9]);
        }
    }

    fn ext_gear(&self, ui: &mut Ui, s: f32) {
        let rows = self.gear_rows();
        if rows.is_empty() {
            return;
        }
        let (gh, gw) = self.ext_gear_size(s);
        let s = self.ext_scale(GEAR, s);
        let (w, h) = (ui.w, ui.h);
        let (x0, y0) = (w - gw - 2.0 * s, h - gh - 2.0 * s);
        ui.rect(x0, y0, gw, gh, [0.0, 0.0, 0.0, 0.35]);
        let armor = self.armor.iter().flatten().count();
        for (k, (st, text, color)) in rows.iter().enumerate() {
            // Un petit ecart entre l'armure et ce que l'on tient.
            let gap = if k >= armor && armor > 0 { 4.0 * s } else { 0.0 };
            let y = (y0 + 3.0 * s + k as f32 * 18.0 * s + gap - if armor > 0 && armor < rows.len() { 4.0 * s } else { 0.0 }).floor();
            let ix = w - 2.0 * s - 19.0 * s;
            ui.item(ix, y, 16.0 * s, st);
            let tw = Ui::text_width(text, s);
            ui.text((ix - 4.0 * s - tw + 0.5 * s).floor(), y + 4.5 * s, s, text, [0.0, 0.0, 0.0, 0.7]);
            ui.text((ix - 4.0 * s - tw).floor(), y + 4.0 * s, s, text, *color);
        }
    }

    /// Les scripts des extensions installees : ils voient le joueur, recoivent les touches et dessinent.
    pub(crate) fn run_extensions(&mut self, ui: &mut Ui, s: f32, keys: &[String]) {
        if !self.joined {
            return;
        }
        let opts = self.opts.clone();
        self.ext.sync(&opts);
        if self.ext.running.is_empty() {
            return;
        }
        {
            let held = self.inv.get(self.sel).copied().flatten();
            let mut seen = self.ext.seen.borrow_mut();
            *seen = Seen {
                fps: self.fps,
                ping: self.ping_ms,
                time: (self.time * 24.0 + 6.0) % 24.0,
                dim: self.dim,
                mode: self.mode,
                health: (self.hp, self.attr(false, self.me, shared::zokusei::MAX_HEALTH, 20.0) as f32),
                food: self.hunger,
                look: (bearing(self.yaw), self.pitch.to_degrees()),
                held: ItemView::of(held),
                armor: std::array::from_fn(|i| ItemView::of(self.armor.get(i).copied().flatten())),
            };
        }
        let here = self.abs(self.pos);
        // Chacune a son reglage de taille : son ecran est d'autant plus petit (en points) qu'elle dessine gros.
        let scale = |id: &str| s * param(&opts, id, "taille");
        for r in &self.ext.running {
            let mut st = r.state.borrow_mut();
            st.pos = here;
            let k = scale(&r.id);
            st.screen = (ui.w / k, ui.h / k);
        }
        for k in keys {
            self.ext.emit("key", &[Val::Str(k.clone())]);
        }
        self.ext.emit("hud", &[]);
        let mut lines = Vec::new();
        for r in &self.ext.running {
            let mut st = r.state.borrow_mut();
            cm::flush(&mut st, ui, scale(&r.id));
            st.out.clear();
            lines.append(&mut st.chat);
        }
        for line in lines {
            self.chat.push(line, shared::proto::chat::INFO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_des_points_cardinaux() {
        // Le regard suit (sin yaw, cos yaw) : yaw 0 regarde +Z, le sud.
        assert!((bearing(0.0) - 180.0).abs() < 0.01);
        assert!((bearing(std::f32::consts::PI) - 0.0).abs() < 0.01 || (bearing(std::f32::consts::PI) - 360.0).abs() < 0.01);
        assert!((bearing(std::f32::consts::FRAC_PI_2) - 90.0).abs() < 0.01);
        assert!((bearing(-std::f32::consts::FRAC_PI_2) - 270.0).abs() < 0.01);
    }

    #[test]
    fn manifeste() {
        assert!(manifest(r#"{"id":"ma-boussole","name":"Ma boussole"}"#).is_ok());
        assert!(manifest(r#"{"id":"Pas Bon"}"#).is_err());
        // Le nom d'une extension du jeu est reserve.
        assert!(manifest(r#"{"id":"boussole"}"#).is_err());
    }

    #[test]
    fn reglages() {
        let mut st = Settings::default();
        // Les valeurs d'origine, sans rien dans le fichier.
        assert_eq!(param(&st, MINIMAP, "taille"), 1.0);
        assert_eq!(param(&st, MINIMAP, "portee"), 64.0);
        assert!(flag(&st, MINIMAP, "coordonnees"));
        assert!(st.text().lines().all(|l| !l.starts_with("reglage_")));
        // Un reglage change s'ecrit ; hors bornes, il est ramene dedans ; remis a l'origine, il s'efface.
        set_param(&mut st, MINIMAP, "portee", 96.0);
        set_param(&mut st, COMPASS, "degres", 0.0);
        set_param(&mut st, "une-extension", "taille", 9.0);
        assert!(st.text().contains("reglage_mini-carte.portee=96\n"));
        assert!(!flag(&st, COMPASS, "degres"));
        assert_eq!(param(&st, "une-extension", "taille"), 2.0);
        set_param(&mut st, MINIMAP, "portee", 64.0);
        assert!(!st.text().contains("reglage_mini-carte"));
        reset_params(&mut st, COMPASS);
        assert!(flag(&st, COMPASS, "degres"));
        // Toutes les extensions du jeu ont des reglages ; une cle inconnue ne s'ecrit pas.
        assert!(BUILTINS.iter().all(|b| !params(b.id).is_empty()));
        set_param(&mut st, MINIMAP, "inconnu", 3.0);
        assert!(!st.text().contains("inconnu"));
    }

    #[test]
    fn interrupteurs() {
        let mut st = Settings::default();
        assert!(on(&st, COMPASS) && !on(&st, NIGHT) && on(&st, "une-extension-installee"));
        set(&mut st, NIGHT, true);
        set(&mut st, COMPASS, true);
        assert!(on(&st, NIGHT) && st.extensions.len() == 1);
    }

    #[test]
    fn archive() {
        use std::io::Write;
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        w.start_file("horloge/extension.json", opts).unwrap();
        w.write_all(br#"{"id":"horloge","name":"Horloge","version":"1.0"}"#).unwrap();
        w.start_file("horloge/extension.lua", opts).unwrap();
        w.write_all(b"on('hud', function() end)").unwrap();
        let bytes = w.finish().unwrap().into_inner();
        let (m, lua) = read_zip(&bytes).unwrap();
        assert_eq!((m.id.as_str(), m.name.as_str()), ("horloge", "Horloge"));
        assert!(lua.unwrap().contains("hud"));
    }

    #[test]
    fn script_d_exemple() {
        // Le script que cree « Creer » se charge et dessine.
        let state = Rc::new(RefCell::new(State::default()));
        let seen = Rc::new(RefCell::new(Seen { time: 13.5, health: (18.0, 20.0), ..Default::default() }));
        let prelude = cm::prelude().replacen("\nreturn function(kind", &format!("{EXT_PRELUDE}\nreturn function(kind"), 1);
        let mut script = Script::lua("essai/extension.lua", &prelude, TEMPLATE_LUA, api("essai", &state, &seen)).unwrap();
        state.borrow_mut().screen = (480.0, 270.0);
        script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 200).unwrap();
        assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { text, .. } if text == "13:30")));
        script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str("KeyK".into())], 200).unwrap();
        assert!(state.borrow().chat.iter().any(|l| l.contains("18")));
    }
}
