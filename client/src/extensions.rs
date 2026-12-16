//! Extensions : ce qui ne change que l'experience du joueur, chez lui (les mods « client » de Minecraft). Une
//! extension ne touche ni au monde ni aux regles : le serveur n'en sait rien, elle marche dans toutes les parties,
//! en solo comme en ligne. Elle se distingue ainsi des mods (`mods`), qui ajoutent du contenu au jeu et que le
//! serveur envoie a ses joueurs, et des plugins, qui ne vivent que sur le serveur.
//!
//! Une extension est un dossier (ou son archive .zip) avec `extension.json` et `extension.wasm`, un programme ecrit
//! en Go (le kit `kit-go/client`) et compile en WebAssembly. Celles du jeu sont dans `extensions-du-jeu` (boussole,
//! mini-carte, images par seconde et ping, vision nocturne, equipement), ecrites de la meme facon que celles que
//! chacun ajoute dans `extensions` : on les telecharge depuis Epicube Hub, on les depose a la main, ou on les cree
//! depuis Parametres -> Extensions.
//!
//! Chacune s'allume et s'eteint par son interrupteur (`extension_<id>` dans les parametres) et a ses reglages,
//! declares dans son `extension.json` (la roue a cote de l'interrupteur, `reglage_<id>.<cle>`).
use crate::mods::{self as cm, Draw, State};
use crate::settings::Settings;
use crate::ui::Ui;
use crate::App;
use shared::blocks;
use shared::items::Stack;
use shared::script::{kind, op, Api, Script, Side, Val};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

/// Le dossier des extensions, a cote du jeu.
pub const DIR: &str = "extensions";
/// Le dossier des extensions livrees avec le jeu.
pub const GAME_DIR: &str = "extensions-du-jeu";
/// Le poids d'une extension, au plus.
const MAX_SIZE: usize = 8 << 20;
/// Temps accorde au script d'une extension par evenement, en millisecondes.
const EVENT_MS: u64 = 10;

pub const MINIMAP: &str = "mini-carte";
pub const NIGHT: &str = "vision-nocturne";

/// Une extension est-elle allumee ? (Allumee tant qu'on ne l'a pas eteinte, sauf si son extension.json dit
/// `"allumee": false`.)
pub fn on(st: &Settings, id: &str) -> bool {
    st.extensions.get(id).copied().unwrap_or_else(|| default_on(id))
}

fn default_on(id: &str) -> bool {
    with_catalog(|c| c.iter().find(|i| i.id == id).is_none_or(|i| i.on))
}

/// Allume ou eteint une extension ; un choix egal a l'etat d'origine s'efface du fichier.
pub fn set(st: &mut Settings, id: &str, value: bool) {
    if value == default_on(id) {
        st.extensions.remove(id);
    } else {
        st.extensions.insert(id.to_string(), value);
    }
}

/// Un reglage d'extension (la roue a cote de son interrupteur).
#[derive(Clone, Debug)]
pub struct Param {
    /// Son nom dans le fichier des parametres (`reglage_<id>.<cle>`), en minuscules.
    pub key: String,
    pub name: String,
    pub kind: Knob,
}

/// La sorte d'un reglage.
#[derive(Clone, Debug)]
pub enum Knob {
    /// Une valeur de `min` a `max`, par pas de `step` ; `unit` dit comment l'ecrire (« % » : la valeur fois cent).
    Range { min: f32, max: f32, step: f32, default: f32, unit: String },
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

/// La taille, que toute extension a (sauf `"taille": false` dans son extension.json).
fn size() -> Param {
    Param { key: "taille".into(), name: "Taille".into(), kind: Knob::Range { min: 0.5, max: 2.0, step: 0.25, default: 1.0, unit: "%".into() } }
}

/// Les reglages d'une extension.
pub fn params(id: &str) -> Vec<Param> {
    with_catalog(|c| c.iter().find(|i| i.id == id).map(|i| i.params.clone())).unwrap_or_else(|| vec![size()])
}

/// La valeur d'un reglage (sa valeur d'origine si le joueur n'y a pas touche ; 1 pour un reglage inconnu).
pub fn param(st: &Settings, id: &str, key: &str) -> f32 {
    let Some(p) = params(id).into_iter().find(|p| p.key == key) else { return 1.0 };
    let v = st.ext_opts.get(&format!("{id}.{key}")).copied().unwrap_or(p.kind.default());
    match p.kind {
        Knob::Range { min, max, .. } => v.clamp(min, max),
        Knob::Flag { .. } => (v >= 0.5) as u8 as f32,
    }
}

/// Un reglage oui ou non.
#[cfg(test)]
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
        Knob::Range { unit, .. } if unit == "%" => format!("{:.0} %", v * 100.0),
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
// Les extensions : celles du jeu et celles du dossier `extensions`.

/// Une extension du jeu ou du dossier `extensions`.
#[derive(Clone)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    /// L'archive .zip de l'extension ; None pour un dossier (une extension en cours d'ecriture, ou du jeu).
    pub file: Option<PathBuf>,
    pub path: PathBuf,
    /// Livree avec le jeu.
    pub builtin: bool,
    /// Allumee tant que le joueur n'a rien choisi.
    pub on: bool,
    pub params: Vec<Param>,
}

struct Manifest {
    id: String,
    name: String,
    description: String,
    author: String,
    version: String,
    on: bool,
    params: Vec<Param>,
}

/// Lit un extension.json. Ses reglages s'ecrivent comme ceux des mods :
/// `{"cle": "portee", "nom": "Portée", "type": "nombre", "defaut": 64, "min": 32, "max": 128, "pas": 16, "unite": " blocs"}`
/// ou `{"cle": "ping", "nom": "Ping", "type": "interrupteur", "defaut": true}`.
fn manifest(text: &str) -> Result<Manifest, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("extension.json illisible : {e}"))?;
    let clean = |s: &str, max: usize| s.chars().filter(|c| !c.is_control()).take(max).collect::<String>();
    let field = |k: &str, max: usize| clean(v[k].as_str().unwrap_or_default(), max);
    let id = field("id", 32);
    if !shared::mods::valid_id(&id) {
        return Err("extension.json : « id » doit faire de 2 à 32 minuscules, chiffres et tirets".into());
    }
    let mut params = Vec::new();
    if v["taille"].as_bool() != Some(false) {
        params.push(size());
    }
    for r in v["reglages"].as_array().into_iter().flatten().take(16) {
        let key = clean(r["cle"].as_str().unwrap_or_default(), 32).to_lowercase();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') || params.iter().any(|p: &Param| p.key == key) {
            return Err(format!("extension.json : réglage « {key} » : « cle » doit être un mot unique (lettres, chiffres, _ et -)"));
        }
        let name = clean(r["nom"].as_str().unwrap_or(&key), 48);
        let kind = match r["type"].as_str().unwrap_or("nombre") {
            "interrupteur" => Knob::Flag { default: r["defaut"].as_bool().unwrap_or(false) },
            "nombre" => {
                let f = |k: &str, d: f64| r[k].as_f64().unwrap_or(d) as f32;
                let (min, max) = (f("min", 0.0), f("max", 1.0));
                if !(min < max) {
                    return Err(format!("extension.json : réglage « {key} » : « min » doit être plus petit que « max »"));
                }
                let step = f("pas", ((max - min) / 10.0) as f64).max((max - min) / 1000.0);
                Knob::Range { min, max, step, default: f("defaut", min as f64).clamp(min, max), unit: clean(r["unite"].as_str().unwrap_or_default(), 12) }
            }
            t => return Err(format!("extension.json : réglage « {key} » : type « {t} » inconnu (nombre ou interrupteur)")),
        };
        params.push(Param { key, name, kind });
    }
    let name = field("name", 48);
    Ok(Manifest {
        name: if name.is_empty() { id.clone() } else { name },
        id,
        description: field("description", 200),
        author: field("author", 48),
        version: field("version", 16),
        on: v["allumee"].as_bool().unwrap_or(true),
        params,
    })
}

/// Lit une archive : son manifeste et son programme. Les fichiers sont a la racine, ou dans un seul dossier.
fn read_zip(bytes: &[u8]) -> Result<(Manifest, Option<Vec<u8>>), String> {
    use std::io::Read;
    if bytes.len() > MAX_SIZE {
        return Err("extension trop grosse (8 Mo au plus)".into());
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("archive illisible : {e}"))?;
    let json = zip.file_names().filter(|n| n.ends_with("extension.json")).min_by_key(|n| n.matches('/').count()).map(str::to_string).ok_or("extension.json absent de l'archive")?;
    let prefix = json.trim_end_matches("extension.json").to_string();
    let mut read = |name: &str| -> Option<Vec<u8>> {
        let mut f = zip.by_name(name).ok()?;
        let mut s = Vec::new();
        f.by_ref().take(MAX_SIZE as u64 * 4).read_to_end(&mut s).ok()?;
        Some(s)
    };
    let m = manifest(&String::from_utf8_lossy(&read(&json).ok_or("extension.json illisible")?))?;
    Ok((m, read(&format!("{prefix}extension.wasm"))))
}

/// Les extensions d'un dossier, par ordre de nom.
fn scan_dir(dir: &Path, builtin: bool) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Installed> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let found = if path.is_dir() && path.join("extension.json").exists() {
            std::fs::read_to_string(path.join("extension.json")).map_err(|e| e.to_string()).and_then(|t| manifest(&t)).map(|m| (m, None))
        } else if path.is_file() && name.ends_with(".zip") && !name.starts_with('.') && !builtin {
            std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| read_zip(&b)).map(|(m, _)| (m, Some(path.clone())))
        } else {
            continue;
        };
        match found {
            Ok((m, _)) if !builtin && builtins().iter().any(|b| b.id == m.id) => eprintln!("[extension] {name} : « {} » est le nom d'une extension du jeu", m.id),
            // Deux copies de la meme extension : la premiere trouvee l'emporte.
            Ok((m, file)) if !out.iter().any(|i| i.id == m.id) => out.push(Installed {
                id: m.id,
                name: m.name,
                description: m.description,
                author: m.author,
                version: m.version,
                file,
                path,
                builtin,
                on: m.on,
                params: m.params,
            }),
            Ok(_) => {}
            Err(e) => eprintln!("[extension] {name} : {e}"),
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Les extensions du dossier `extensions`, par ordre de nom.
pub fn scan() -> Vec<Installed> {
    scan_dir(Path::new(DIR), false)
}

thread_local! {
    static BUILTINS: Vec<Installed> = {
        // Les extensions du jeu, dans l'ordre ou le joueur les connait.
        let order = ["boussole", MINIMAP, "images-ping", NIGHT, "equipement"];
        let mut v = scan_dir(Path::new(GAME_DIR), true);
        v.sort_by_key(|i| order.iter().position(|o| *o == i.id).unwrap_or(order.len()));
        v
    };
    /// Toutes les extensions connues (du jeu, puis du dossier), relues quand le dossier change.
    static CATALOG: RefCell<Option<(u32, Vec<Installed>)>> = const { RefCell::new(None) };
}

/// Les extensions livrees avec le jeu.
pub fn builtins() -> Vec<Installed> {
    BUILTINS.with(|b| b.clone())
}

fn with_catalog<R>(f: impl FnOnce(&[Installed]) -> R) -> R {
    CATALOG.with(|c| {
        let generation = GENERATION.load(Ordering::Relaxed);
        let mut c = c.borrow_mut();
        if c.as_ref().is_none_or(|(g, _)| *g != generation) {
            let mut all = builtins();
            all.extend(scan());
            *c = Some((generation, all));
        }
        f(&c.as_ref().map(|c| c.1.as_slice()).unwrap_or_default())
    })
}

/// Le programme d'une extension.
fn program_of(i: &Installed) -> Option<Vec<u8>> {
    match &i.file {
        Some(zip) => read_zip(&std::fs::read(zip).ok()?).ok()?.1,
        None => std::fs::read(i.path.join("extension.wasm")).ok(),
    }
}

/// Ce que contient une extension neuve : un exemple court, a modifier, deja compile.
const TEMPLATE_GO: &str = include_str!("../../modeles/extension-go/main.go");
const TEMPLATE_WASM: &[u8] = include_bytes!("../../modeles/extension-go/extension.wasm");
const TEMPLATE_BUILD_SH: &str = include_str!("../../modeles/extension-go/construire.sh");
const TEMPLATE_BUILD_BAT: &str = include_str!("../../modeles/extension-go/construire.bat");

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
        "reglages": [{"cle": "secondes", "nom": "Secondes", "type": "interrupteur", "defaut": false}],
    });
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let write = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).map_err(|e| e.to_string());
    write("extension.json", serde_json::to_string_pretty(&json).unwrap_or_default().as_bytes())?;
    write("main.go", TEMPLATE_GO.as_bytes())?;
    write("go.mod", format!("module {id}\n\ngo 1.24\n").as_bytes())?;
    write("extension.wasm", TEMPLATE_WASM)?;
    write("construire.sh", TEMPLATE_BUILD_SH.as_bytes())?;
    write("construire.bat", TEMPLATE_BUILD_BAT.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir.join("construire.sh"), std::fs::Permissions::from_mode(0o755));
    }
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
        .filter(|e| shared::mods::valid_id(&e.id) && !builtins().iter().any(|b| b.id == e.id))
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
                format!("Extension créée dans {} : modifiez main.go, puis lancez construire.", dir.display())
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
// Les programmes des extensions allumees.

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
    pub const SETTING: u32 = 510;
    pub const MAP: u32 = 511;
    pub const NEARBY: u32 = 512;
    pub const CAVE: u32 = 513;
    pub const NIGHT: u32 = 514;
    pub const RESERVE: u32 = 515;
    pub const DEBUG: u32 = 516;
    pub const COUNT: u32 = 517;
    pub const OFFHAND: u32 = 518;
    pub const PLAYER_POS: u32 = 519;
}

/// La place que les extensions ont prise a l'ecran (en pixels), et ce qu'elles demandent au jeu, pour une image.
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Layout {
    /// Hauteur prise en haut au milieu (les barres de boss descendent d'autant).
    pub top: f32,
    /// Hauteur prise en haut a gauche (l'annonce de la musique descend d'autant).
    pub top_left: f32,
    /// Largeur prise a droite (les effets se rangent a sa gauche).
    pub right: f32,
    /// Ou commencent les notifications en haut a droite.
    pub toasts: Option<f32>,
    /// Hauteur et largeur prises en bas a droite (les sous-titres s'en ecartent).
    pub corner: (f32, f32),
    /// La lumiere de la vision nocturne, si une extension l'allume.
    pub night: Option<f32>,
}

thread_local! {
    /// Le jeu, prete aux extensions le temps de leurs appels.
    static LENT: Cell<*const App> = const { Cell::new(std::ptr::null()) };
}

/// Prete le jeu aux extensions jusqu'a ce que la valeur rendue disparaisse.
struct Lend;

impl Lend {
    fn new(app: &App) -> Lend {
        LENT.set(app as *const App);
        Lend
    }
}

impl Drop for Lend {
    fn drop(&mut self) {
        LENT.set(std::ptr::null());
    }
}

fn with_app<R>(f: impl FnOnce(&App) -> R) -> Option<R> {
    let p = LENT.get();
    // SAFETY : le pointeur n'est pose que par `Lend::new`, d'une reference qui vit plus longtemps que le `Lend`, et
    // efface quand il disparait ; le jeu n'est alors que lu.
    (!p.is_null()).then(|| f(unsafe { &*p }))
}

fn num(a: &[Val], i: usize) -> Option<f64> {
    match a.get(i) {
        Some(Val::Num(n)) if n.is_finite() => Some(*n),
        _ => None,
    }
}

/// Un objet vu d'une extension : son nom, son nombre, l'usure qui lui reste, son usure neuve, son numero.
fn item_vals(st: Option<Stack>) -> Vec<Val> {
    match st {
        Some(s) => vec![
            Val::Str(shared::items::name(s.id)),
            Val::Num(s.n as f64),
            Val::Num(s.dur as f64),
            Val::Num(shared::items::max_dur(s.id) as f64),
            Val::Num(s.id as f64),
        ],
        None => vec![Val::Nil],
    }
}

fn api(id: &str, state: &Rc<RefCell<State>>, scale: &Rc<Cell<f32>>, next: &Rc<RefCell<Layout>>) -> Api {
    let base = cm::api(id, state);
    let (id, state, scale, next) = (id.to_string(), state.clone(), scale.clone(), next.clone());
    Rc::new(move |code: u32, a: &[Val]| -> Result<Vec<Val>, String> {
        let n = |v: f32| Val::Num(v as f64);
        let k = scale.get();
        match code {
            eop::NIGHT => {
                next.borrow_mut().night = Some(num(a, 0).unwrap_or(1.0).clamp(0.0, 1.0) as f32);
                return Ok(Vec::new());
            }
            eop::RESERVE => {
                let (x, y) = (num(a, 1).unwrap_or(0.0).clamp(0.0, 4096.0) as f32 * k, num(a, 2).unwrap_or(0.0).clamp(0.0, 4096.0) as f32 * k);
                let mut l = next.borrow_mut();
                match a.first() {
                    Some(Val::Str(z)) if z == "haut" => l.top = l.top.max(x),
                    Some(Val::Str(z)) if z == "haut-gauche" => l.top_left = l.top_left.max(x),
                    Some(Val::Str(z)) if z == "droite" => l.right = l.right.max(x),
                    Some(Val::Str(z)) if z == "notifications" => l.toasts = Some(l.toasts.unwrap_or(0.0).max(x)),
                    Some(Val::Str(z)) if z == "bas-droite" => l.corner = (l.corner.0.max(x), l.corner.1.max(y)),
                    _ => return Err("reserve : la zone est « haut », « haut-gauche », « droite », « notifications » ou « bas-droite »".into()),
                }
                return Ok(Vec::new());
            }
            // Une icone se demande aussi par le numero de l'objet (celui que rendent Held et Armor).
            op::C_ICON if matches!(a.get(3), Some(Val::Num(_))) => {
                let mut st = state.borrow_mut();
                if let (Some(x), Some(y), Some(item)) = (num(a, 0), num(a, 1), num(a, 3)) {
                    if st.draws.len() < 2000 && (0.0..u16::MAX as f64).contains(&item) {
                        st.draws.push(Draw::Icon { x: x as f32, y: y as f32, size: num(a, 2).unwrap_or(16.0) as f32, id: item as u16 });
                    }
                }
                return Ok(Vec::new());
            }
            500..=599 => {}
            _ => return base(code, a),
        }
        // Ce qui se lit dans le jeu ; rien hors d'une partie (les essais).
        let got = with_app(|app| -> Result<Vec<Val>, String> {
            Ok(match code {
                eop::FPS => vec![n(app.fps.round())],
                eop::PING => vec![n(app.ping_ms.round())],
                eop::TIME => vec![n((app.time * 24.0 + 6.0) % 24.0)],
                eop::DIMENSION => vec![n(app.dim as f32)],
                eop::MODE => vec![n(app.mode as f32)],
                eop::DEBUG => vec![Val::Bool(app.debug)],
                eop::HEALTH => vec![n(app.hp), Val::Num(app.attr(false, app.me, shared::zokusei::MAX_HEALTH, 20.0))],
                eop::FOOD => vec![n(app.hunger)],
                eop::LOOK => vec![n(bearing(app.yaw)), n(app.pitch.to_degrees())],
                eop::HELD => item_vals(app.inv.get(app.sel).copied().flatten()),
                eop::OFFHAND => item_vals(app.offhand),
                eop::ARMOR => {
                    let i = match num(a, 0) {
                        Some(i) if (1.0..=4.0).contains(&i) => i as usize - 1,
                        _ => return Err("armor(i) : i va de 1 (tête) à 4 (pieds)".into()),
                    };
                    item_vals(app.armor.get(i).copied().flatten())
                }
                eop::COUNT => vec![Val::Num(num(a, 0).map_or(0, |i| app.count_of(i as u16)) as f64)],
                eop::PLAYER_POS => app.abs(app.pos).map(Val::Num).to_vec(),
                eop::SETTING => {
                    let key = match a.first() {
                        Some(Val::Str(key)) => key,
                        _ => return Err("setting(clé) : un texte est attendu".into()),
                    };
                    vec![n(param(&app.opts, &id, key))]
                }
                eop::CAVE => vec![app.map_cave().map_or(Val::Nil, |y| Val::Num(y as f64))],
                eop::NEARBY => {
                    let r = num(a, 0).unwrap_or(32.0).clamp(1.0, 256.0) as f32;
                    let mut out = Vec::new();
                    let mut put = |kind: &str, p: glam::Vec3| {
                        if p.distance(app.pos) <= r && out.len() < 3 * 512 {
                            let w = app.abs(p);
                            out.extend([Val::Str(kind.into()), Val::Num(w[0]), Val::Num(w[2])]);
                        }
                    };
                    for o in app.others.values() {
                        put("joueur", o.shown);
                    }
                    for m in app.mobs.values() {
                        put(if shared::mobs::hostile(m.kind) { "hostile" } else { "creature" }, m.shown);
                    }
                    out
                }
                eop::MAP => {
                    let (Some(x), Some(z), Some(w), Some(d)) = (num(a, 0), num(a, 1), num(a, 2), num(a, 3)) else {
                        return Err("map(x, z, largeur, profondeur, plafond) : des nombres sont attendus".into());
                    };
                    let (w, d) = (w.clamp(1.0, 256.0) as i32, d.clamp(1.0, 256.0) as i32);
                    // Le sixieme argument : le numero de la derniere carte recue. Si c'est toujours elle, le texte
                    // ne repart pas (rien a la place) ; le numero suit toujours.
                    let (text, ver) = app.map_cols(x.floor() as i32, z.floor() as i32, w, d, num(a, 4).map(|c| c.floor() as i32), num(a, 5));
                    vec![text.map_or(Val::Nil, Val::Str), Val::Num(ver as f64)]
                }
                _ => return Err(format!("fonction n° {code} inconnue de cette version du jeu")),
            })
        });
        got.unwrap_or(Ok(vec![Val::Nil]))
    })
}

struct Running {
    id: String,
    state: Rc<RefCell<State>>,
    script: Script,
    /// L'echelle de son dessin : celle de l'interface fois son reglage de taille.
    scale: Rc<Cell<f32>>,
    /// Son etape dans la mesure de l'image (`EPICUBE_BENCH`, F3 + 1) : son dessin a part du reste de l'interface.
    step: &'static str,
}

/// Les programmes des extensions allumees, dans la partie en cours.
#[derive(Default)]
pub struct Runtime {
    /// Ce qui a ete charge : le numero du dossier et les extensions allumees.
    loaded: Option<(u32, Vec<String>)>,
    running: Vec<Running>,
    /// La place prise a la derniere image, et celle que prend l'image en cours.
    pub(crate) layout: Layout,
    next: Rc<RefCell<Layout>>,
    /// Lignes a ecrire dans le chat du joueur.
    chat: Vec<String>,
}

impl Runtime {
    /// Charge les programmes des extensions allumees, si le dossier ou les interrupteurs ont change.
    fn sync(&mut self, st: &Settings) {
        let generation = GENERATION.load(Ordering::Relaxed);
        // Le choix du joueur, sinon l'etat d'origine lu dans le catalogue deja ouvert (`on` le relirait : le
        // catalogue serait emprunte deux fois et le jeu s'arreterait).
        let wanted: Vec<String> = with_catalog(|c| c.iter().filter(|i| st.extensions.get(&i.id).copied().unwrap_or(i.on)).map(|i| i.id.clone()).collect());
        if self.loaded.as_ref().is_some_and(|(g, ids)| *g == generation && *ids == wanted) {
            return;
        }
        self.loaded = Some((generation, wanted.clone()));
        // Celles qui tournent deja gardent leur etat ; les autres demarrent.
        self.running.retain(|r| wanted.contains(&r.id));
        let all = with_catalog(|c| c.to_vec());
        for i in all.iter().filter(|i| wanted.contains(&i.id)) {
            if self.running.iter().any(|r| r.id == i.id) {
                continue;
            }
            let Some(bytes) = program_of(i) else {
                eprintln!("[extension {}] extension.wasm absent : construisez-la (construire.sh ou construire.bat)", i.id);
                continue;
            };
            let state = Rc::new(RefCell::new(State::default()));
            let scale = Rc::new(Cell::new(1.0));
            match Script::wasm(&bytes, api(&i.id, &state, &scale, &self.next), Side::Extension) {
                Ok(script) => {
                    if !i.builtin {
                        println!("Extension chargée : {} {}", i.name, i.version);
                    }
                    // Une etiquette par extension et par lancement du jeu : la memoire qu'elle garde est minuscule.
                    let step: &'static str = Box::leak(format!("ext. {}", i.id).into_boxed_str());
                    self.running.push(Running { id: i.id.clone(), state, script, scale, step });
                }
                Err(e) => eprintln!("[extension {}] extension.wasm n'a pas pu être chargé : {e}", i.id),
            }
        }
        // Dans l'ordre du catalogue : celles du jeu dessinent les premieres.
        self.running.sort_by_key(|r| all.iter().position(|i| i.id == r.id));
    }

    fn emit(&mut self, event: &str, args: &[Val]) {
        for r in &mut self.running {
            if !r.state.borrow().listens.contains(event) {
                continue;
            }
            let mut vals = vec![Val::Str(event.to_string()), Val::Nil, Val::Nil];
            vals.extend_from_slice(args);
            if event == "hud" {
                crate::prof::mark(r.step);
            }
            if let Err(e) = r.script.handle(kind::EVENT, &vals, EVENT_MS) {
                let mut st = r.state.borrow_mut();
                st.errors += 1;
                if st.errors <= 20 {
                    eprintln!("[extension {}] événement « {event} » : {e}", r.id);
                }
            }
        }
        if event == "hud" {
            crate::prof::mark("interface");
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La carte vue du ciel : les colonnes autour du joueur, gardees d'une image a l'autre et relues peu a peu.

#[derive(Default)]
struct MapCache {
    /// (x, z) relatifs a l'origine du monde charge -> (couleur, hauteur, instant de la lecture).
    cols: HashMap<(i32, i32), ([u8; 3], i32, f32)>,
    /// Ce qui oblige a tout relire : l'origine, le monde, le plafond de la vue en grotte.
    key: ([i32; 2], u8, Option<i32>),
    /// L'image pour laquelle les budgets ci-dessous valent, et ce qu'il en reste.
    frame: f32,
    new_left: usize,
    old_left: usize,
    /// La derniere carte rendue, et ce qui l'a demandee : rendue telle quelle si rien n'a change (avant, les 4 000
    /// colonnes etaient remises en texte a chaque image).
    last: Option<((i32, i32, i32, i32), String)>,
    /// Le numero de `last`, qui change avec elle.
    version: u64,
}

/// Colonnes manquantes lues par image (on arrive dans un endroit neuf), et colonnes vieillies relues par image :
/// peu a la fois, pour ne jamais faire d'a-coup.
const MAP_NEW: usize = 1400;
const MAP_OLD: usize = 64;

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

impl App {
    /// La vision nocturne : une extension l'allume, et sa touche ne l'a pas eteinte.
    pub(crate) fn ext_night_vision(&self) -> bool {
        self.ext.borrow().layout.night.is_some() && !self.night_off
    }

    /// La lumiere de la vision nocturne.
    pub(crate) fn ext_night_level(&self) -> f32 {
        self.ext.borrow().layout.night.unwrap_or(0.0)
    }

    /// La place que prennent les extensions en haut au milieu (les barres de boss descendent d'autant).
    pub(crate) fn ext_top(&self, _s: f32) -> f32 {
        self.ext.borrow().layout.top
    }

    /// La place que prennent les extensions en haut a gauche.
    pub(crate) fn ext_top_left(&self, _s: f32) -> f32 {
        self.ext.borrow().layout.top_left
    }

    /// La place que prennent les extensions a droite (les effets se rangent a leur gauche).
    pub(crate) fn ext_right(&self, _s: f32) -> f32 {
        self.ext.borrow().layout.right
    }

    /// Ou commencent les notifications en haut a droite : sous la languette des amis, ou sous ce que les extensions
    /// y ont mis (la mini-carte).
    pub(crate) fn ext_toasts_top(&self, s: f32) -> f32 {
        self.ext.borrow().layout.toasts.map_or(26.0 * s, |t| t.max(26.0 * s).floor())
    }

    /// La hauteur et la largeur prises en bas a droite (l'equipement : les sous-titres et la sauvegarde s'en ecartent).
    pub(crate) fn ext_gear_size(&self, _s: f32) -> (f32, f32) {
        self.ext.borrow().layout.corner
    }

    /// Combien le joueur en porte en tout (pour un objet sans usure : des blocs, des fleches...).
    fn count_of(&self, id: u16) -> u32 {
        self.inv.iter().flatten().chain(self.offhand.iter()).filter(|s| s.id == id).map(|s| s.n as u32).sum()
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

    /// Les colonnes d'un rectangle du monde vues du ciel, rangee apres rangee : « rrggbbhhhh » chacune (hhhh, la
    /// hauteur plus 64), « ---------- » pour une colonne pas encore lue. Les colonnes sont gardees d'une image a
    /// l'autre ; il en est lu de neuves et relu de vieilles un peu a chaque image.
    ///
    /// Avec `since`, le numero de la carte que l'appelant a deja : rien si elle n'a pas change (les 40 000 signes de
    /// la mini-carte ne sont plus recopies a chaque image), sinon la carte et son numero.
    fn map_cols(&self, x0: i32, z0: i32, w: i32, d: i32, cave: Option<i32>, since: Option<f64>) -> (Option<String>, u64) {
        use std::fmt::Write;
        let (ox, oz) = (x0 - self.origin[0], z0 - self.origin[1]);
        let now = self.clock;
        MAP_CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            let key = (self.origin, self.dim, cave);
            if cache.key != key {
                cache.cols.clear();
                cache.key = key;
                cache.last = None;
            }
            if cache.frame != now {
                (cache.frame, cache.new_left, cache.old_left) = (now, MAP_NEW, MAP_OLD);
            }
            let mut tints = HashMap::new();
            // Une premiere passe lit ce qui manque ou a vieilli ; le texte n'est refait que si une colonne a change.
            let mut changed = cache.last.as_ref().is_none_or(|(k, _)| *k != (ox, oz, w, d));
            let mut cols = Vec::with_capacity((w * d) as usize);
            for z in oz..oz + d {
                for x in ox..ox + w {
                    let col = match cache.cols.get(&(x, z)).copied() {
                        Some(old) if now - old.2 > 3.0 && cache.old_left > 0 => {
                            cache.old_left -= 1;
                            let got = self.map_column(x, z, cave, &mut tints).unwrap_or((old.0, old.1));
                            changed |= got != (old.0, old.1);
                            cache.cols.insert((x, z), (got.0, got.1, now));
                            Some(got)
                        }
                        Some(old) => Some((old.0, old.1)),
                        None if cache.new_left > 0 => {
                            cache.new_left -= 1;
                            let got = self.map_column(x, z, cave, &mut tints);
                            if let Some((c, h)) = got {
                                changed = true;
                                cache.cols.insert((x, z), (c, h, now));
                            }
                            got
                        }
                        None => None,
                    };
                    cols.push(col);
                }
            }
            if !changed {
                if let Some((_, text)) = &cache.last {
                    let ver = cache.version;
                    return (since.is_none_or(|v| v != ver as f64).then(|| text.clone()), ver);
                }
            }
            let mut out = String::with_capacity((w * d) as usize * 10);
            for col in cols {
                match col {
                    Some((c, h)) => {
                        let _ = write!(out, "{:02x}{:02x}{:02x}{:04x}", c[0], c[1], c[2], (h + 64).clamp(0, 0xffff));
                    }
                    None => out.push_str("----------"),
                }
            }
            cache.last = Some(((ox, oz, w, d), out.clone()));
            cache.version += 1;
            if cache.cols.len() > 4 * (w * d).max(64 * 64) as usize {
                let (cx, cz, r) = (ox + w / 2, oz + d / 2, w.max(d));
                cache.cols.retain(|(x, z), _| (x - cx).abs() <= r && (z - cz).abs() <= r);
            }
            (Some(out), cache.version)
        })
    }

    /// Les extensions dessinent par-dessus le jeu, sous les fenetres et les menus. `show` faux (l'interface masquee) :
    /// elles tournent sans que leur dessin paraisse (la vision nocturne reste).
    pub(crate) fn draw_extensions(&self, ui: &mut Ui, s: f32, show: bool) {
        let mut rt = self.ext.borrow_mut();
        if !self.joined {
            rt.layout = Layout::default();
            return;
        }
        rt.sync(&self.opts);
        let _lent = Lend::new(self);
        *rt.next.borrow_mut() = Layout::default();
        let here = self.abs(self.pos);
        for r in &rt.running {
            // Chacune a son reglage de taille : son ecran est d'autant plus petit (en points) qu'elle dessine gros.
            let k = s * param(&self.opts, &r.id, "taille");
            r.scale.set(k);
            let mut st = r.state.borrow_mut();
            st.pos = here;
            st.screen = (ui.w / k, ui.h / k);
        }
        rt.emit("hud", &[]);
        let mut lines = Vec::new();
        for r in &rt.running {
            let mut st = r.state.borrow_mut();
            if show {
                cm::flush(&mut st, ui, r.scale.get());
            } else {
                st.draws.clear();
            }
            st.out.clear();
            lines.append(&mut st.chat);
        }
        rt.chat.extend(lines);
        let next = rt.next.borrow().clone();
        rt.layout = next;
    }

    /// Les touches enfoncees en jeu, pour les extensions ; puis ce qu'elles ont ecrit dans le chat.
    pub(crate) fn run_extensions(&mut self, keys: &[String]) {
        if self.joined && !keys.is_empty() {
            let mut rt = self.ext.borrow_mut();
            let _lent = Lend::new(self);
            for k in keys {
                rt.emit("key", &[Val::Str(k.clone())]);
            }
            let lines: Vec<String> = rt.running.iter().flat_map(|r| std::mem::take(&mut r.state.borrow_mut().chat)).collect();
            rt.chat.extend(lines);
        }
        let lines = std::mem::take(&mut self.ext.borrow_mut().chat);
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

    /// Les essais tournent dans le dossier du client : les extensions du jeu sont un cran plus haut.
    fn at_root() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/..")).unwrap());
    }

    #[test]
    fn manifeste() {
        at_root();
        let m = manifest(r#"{"id":"ma-boussole","name":"Ma boussole","reglages":[{"cle":"rayon","nom":"Rayon","type":"nombre","defaut":40,"min":10,"max":90,"pas":10,"unite":" blocs"},{"cle":"nord","type":"interrupteur","defaut":true}]}"#).unwrap();
        assert_eq!(m.params.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["taille", "rayon", "nord"]);
        assert_eq!(m.params[1].kind.default(), 40.0);
        assert_eq!(shown(&m.params[1].kind, 40.0), "40 blocs");
        assert!(manifest(r#"{"id":"Pas Bon"}"#).is_err());
        assert!(manifest(r#"{"id":"essai","reglages":[{"cle":"x","type":"nombre","min":3,"max":1}]}"#).is_err());
        assert!(manifest(r#"{"id":"essai","taille":false}"#).unwrap().params.is_empty());
    }

    #[test]
    fn les_extensions_du_jeu() {
        at_root();
        let ids: Vec<String> = builtins().into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["boussole", "mini-carte", "images-ping", "vision-nocturne", "equipement"]);
        let st = Settings::default();
        // Toutes sont allumees, sauf la vision nocturne ; toutes ont des reglages.
        assert!(on(&st, "boussole") && !on(&st, NIGHT) && on(&st, "une-extension-installee"));
        assert!(builtins().iter().all(|b| b.params.len() >= 2 || b.id == NIGHT));
        // Chacune se charge et passe une image sans partie (rien a lire du jeu) sans erreur.
        for b in builtins() {
            let state = Rc::new(RefCell::new(State::default()));
            let next = Rc::new(RefCell::new(Layout::default()));
            let bytes = program_of(&b).unwrap_or_else(|| panic!("{} : extension.wasm absent", b.id));
            let mut script = Script::wasm(&bytes, api(&b.id, &state, &Rc::new(Cell::new(1.0)), &next), Side::Extension).unwrap();
            state.borrow_mut().screen = (640.0, 360.0);
            script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap_or_else(|e| panic!("{} : {e}", b.id));
        }
    }

    #[test]
    fn reglages() {
        at_root();
        let mut st = Settings::default();
        // Les valeurs d'origine, sans rien dans le fichier.
        assert_eq!(param(&st, MINIMAP, "taille"), 1.0);
        assert_eq!(param(&st, MINIMAP, "portee"), 64.0);
        assert!(flag(&st, MINIMAP, "coordonnees"));
        assert!(st.text().lines().all(|l| !l.starts_with("reglage_")));
        // Un reglage change s'ecrit ; hors bornes, il est ramene dedans ; remis a l'origine, il s'efface.
        set_param(&mut st, MINIMAP, "portee", 96.0);
        set_param(&mut st, "boussole", "degres", 0.0);
        set_param(&mut st, "une-extension", "taille", 9.0);
        assert!(st.text().contains("reglage_mini-carte.portee=96\n"));
        assert!(!flag(&st, "boussole", "degres"));
        assert_eq!(param(&st, "une-extension", "taille"), 2.0);
        set_param(&mut st, MINIMAP, "portee", 64.0);
        assert!(!st.text().contains("reglage_mini-carte"));
        reset_params(&mut st, "boussole");
        assert!(flag(&st, "boussole", "degres"));
        set_param(&mut st, MINIMAP, "inconnu", 3.0);
        assert!(!st.text().contains("inconnu"));
    }

    #[test]
    fn interrupteurs() {
        at_root();
        let mut st = Settings::default();
        set(&mut st, NIGHT, true);
        set(&mut st, "boussole", true);
        assert!(on(&st, NIGHT) && st.extensions.len() == 1);
    }

    #[test]
    fn archive() {
        use std::io::Write;
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        w.start_file("horloge/extension.json", opts).unwrap();
        w.write_all(br#"{"id":"horloge","name":"Horloge","version":"1.0"}"#).unwrap();
        w.start_file("horloge/extension.wasm", opts).unwrap();
        w.write_all(TEMPLATE_WASM).unwrap();
        let bytes = w.finish().unwrap().into_inner();
        let (m, wasm) = read_zip(&bytes).unwrap();
        assert_eq!((m.id.as_str(), m.name.as_str()), ("horloge", "Horloge"));
        assert_eq!(wasm.unwrap().len(), TEMPLATE_WASM.len());
    }

    #[test]
    fn extension_d_exemple() {
        // Le programme que cree « Créer » se charge et dessine : l'heure (rien hors d'une partie), puis une ligne
        // dans le chat a la touche K.
        let state = Rc::new(RefCell::new(State::default()));
        let next = Rc::new(RefCell::new(Layout::default()));
        let mut script = Script::wasm(TEMPLATE_WASM, api("essai", &state, &Rc::new(Cell::new(1.0)), &next), Side::Extension).unwrap();
        state.borrow_mut().screen = (480.0, 270.0);
        script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap();
        assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { .. })));
        script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str("KeyK".into())], 500).unwrap();
        assert!(!state.borrow().chat.is_empty());
    }

    #[test]
    fn extension_en_rust() {
        // Le modele en Rust fait la meme chose que celui en Go, par le meme jeu de fonctions.
        let wasm = include_bytes!("../../modeles/extension-rust/extension.wasm");
        let state = Rc::new(RefCell::new(State::default()));
        let next = Rc::new(RefCell::new(Layout::default()));
        let mut script = Script::wasm(wasm, api("essai", &state, &Rc::new(Cell::new(1.0)), &next), Side::Extension).unwrap();
        state.borrow_mut().screen = (480.0, 270.0);
        script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap();
        assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { .. })));
        script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str("KeyK".into())], 500).unwrap();
        assert!(state.borrow().chat.iter().any(|l| l.contains("points de vie")), "{:?}", state.borrow().chat);
    }
}
