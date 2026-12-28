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
    forced().iter().any(|f| f == id) || st.extensions.get(id).copied().unwrap_or_else(|| default_on(id))
}

/// Aide au developpement : `EPICUBE_EXTENSIONS=visee,effets` allume ces extensions pour la session, sans rien
/// ecrire dans les reglages.
fn forced() -> &'static [String] {
    static FORCED: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    FORCED.get_or_init(|| std::env::var("EPICUBE_EXTENSIONS").unwrap_or_default().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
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
    /// C12 : une touche, que le joueur change (sa place dans `controls::candidates`, -1 : aucune).
    Key { default: f32 },
}

impl Knob {
    pub fn default(&self) -> f32 {
        match *self {
            Knob::Range { default, .. } => default,
            Knob::Flag { default } => default as u8 as f32,
            Knob::Key { default } => default,
        }
    }
}

/// La place d'une touche (`KeyC`, `F7`) parmi celles que l'on peut donner a une action ; -1 : aucune.
pub fn key_index(name: &str) -> f32 {
    crate::controls::candidates().iter().position(|k| format!("{k:?}") == name).map_or(-1.0, |i| i as f32)
}

/// La touche a cette place, s'il y en a une.
pub fn key_at(v: f32) -> Option<winit::keyboard::KeyCode> {
    (v >= 0.0).then(|| crate::controls::candidates().get(v as usize).copied()).flatten()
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
        Knob::Key { .. } => v,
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
        Knob::Key { .. } => key_at(v).map_or_else(|| "aucune".to_string(), crate::controls::place_name),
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
    /// Vague 5 : elle agit comme le joueur (`"actions": true`), elle triche (`"triche": true`).
    pub actions: bool,
    pub cheat: bool,
    /// Les extensions dont elle lit la memoire et les fichiers (`"lit": ["plans"]`).
    pub reads: Vec<String>,
}

struct Manifest {
    id: String,
    name: String,
    description: String,
    author: String,
    version: String,
    on: bool,
    params: Vec<Param>,
    actions: bool,
    cheat: bool,
    reads: Vec<String>,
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
            "touche" => Knob::Key { default: key_index(r["defaut"].as_str().unwrap_or_default()) },
            "nombre" => {
                let f = |k: &str, d: f64| r[k].as_f64().unwrap_or(d) as f32;
                let (min, max) = (f("min", 0.0), f("max", 1.0));
                if !(min < max) {
                    return Err(format!("extension.json : réglage « {key} » : « min » doit être plus petit que « max »"));
                }
                let step = f("pas", ((max - min) / 10.0) as f64).max((max - min) / 1000.0);
                Knob::Range { min, max, step, default: f("defaut", min as f64).clamp(min, max), unit: clean(r["unite"].as_str().unwrap_or_default(), 12) }
            }
            t => return Err(format!("extension.json : réglage « {key} » : type « {t} » inconnu (nombre, interrupteur ou touche)")),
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
        actions: v["actions"].as_bool().unwrap_or(false),
        cheat: v["triche"].as_bool().unwrap_or(false),
        reads: v["lit"].as_array().map(|l| l.iter().filter_map(|x| x.as_str()).map(crate::ext_monde::clean_name).filter(|x| !x.is_empty()).take(8).collect()).unwrap_or_default(),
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
                actions: m.actions,
                cheat: m.cheat,
                reads: m.reads,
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
        // Les suivantes lisent la place que prennent les premieres (`Taken`) : elles passent apres.
        let order = ["boussole", MINIMAP, "images-ping", NIGHT, "equipement", "visee", "effets", "objets-ramasses", "inventaire", "vie-armure", "monture", "recharge", "viseur", "noms-contrees", "ecran-infos",
            // Vague 2 : les info-bulles dans cet ordre (une ligne de chacune, de la plus courte a la plus longue), puis les fenetres.
            "faim-detaillee", "barre-armure-detaillee", "objet-tenu", "objets-nouveaux", "usure-chiffres", "enchantements-expliques", "fiche-outil", "comparer-equipement", "contenu-boites", "recettes", "exploits", "statistiques",
            // Vagues 3 et 4 : la memoire, les touches, le monde, la camera.
            "carte-du-monde", "barres-de-vie", "etat-creatures", "monstres-du-sommeil", "objets-disparaissent", "plans", "surcouches", "compteur-totems", "zoom", "troisieme-personne", "camera-libre",
            // Vague 5 : celles qui agissent, le chat, puis les triches.
            "souris-inventaire", "tri-inventaire", "artisanat-rapide", "commerce-rapide", "objets-verrouilles", "marcher-inventaire", "frapper-a-travers", "pose-bedrock", "outils-construction", "ouvrir-a-travers", "touches-commandes", "vol-elytre", "tetes-chat", "chat-ameliore", "outils-chat", "plans-imprimante", "peche-automatique", "cristaux-instantanes"];
        let mut v = scan_dir(Path::new(GAME_DIR), true);
        v.sort_by_key(|i| order.iter().position(|o| *o == i.id).unwrap_or(order.len()));
        v
    };
    /// Toutes les extensions connues (du jeu, puis du dossier), relues quand le dossier change.
    static CATALOG: RefCell<Option<(u32, Vec<Installed>)>> = const { RefCell::new(None) };
}

/// Les extensions livrees avec le jeu.
/// Vague 6 : les touches des extensions allumees, pour la page des Controles : (extension, cle, titre).
pub fn key_rows(st: &Settings) -> Vec<(String, String, String)> {
    with_catalog(|c| {
        c.iter()
            .filter(|i| forced().contains(&i.id) || st.extensions.get(&i.id).copied().unwrap_or(i.on))
            .flat_map(|i| i.params.iter().filter(|p| matches!(p.kind, Knob::Key { .. })).map(|p| (i.id.clone(), p.key.clone(), format!("{} : {}", i.name, p.name))).collect::<Vec<_>>())
            .collect()
    })
}

/// La touche d'un reglage « touche » d'une extension.
pub fn ext_key(st: &Settings, id: &str, key: &str) -> Option<winit::keyboard::KeyCode> {
    key_at(param(st, id, key))
}

/// Donne une touche (ou aucune) a un reglage « touche ».
pub fn set_ext_key(st: &mut Settings, id: &str, key: &str, k: Option<winit::keyboard::KeyCode>) {
    st.ext_opts.insert(format!("{id}.{key}"), k.map_or(-1.0, |k| key_index(&format!("{k:?}"))));
}

/// Vague 5 : ce que la Bibliotheque dit d'une extension avant qu'on l'allume : elle agit a la place du joueur
/// (`"actions": true`), elle triche (`"triche": true` : un serveur peut la refuser).
pub fn tags(i: &Installed) -> String {
    let mut t = String::new();
    if i.actions {
        t.push_str("  [agit]");
    }
    if i.cheat {
        t.push_str("  [triche]");
    }
    t
}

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
    /// C12 : le reglage « touche » qui attend sa nouvelle touche.
    pub key_wait: Option<String>,
    rx: Receiver<Reply>,
    tx: Sender<Reply>,
}

impl Page {
    pub fn open() -> Page {
        let (tx, rx) = mpsc::channel();
        Page { installed: scan(), hub: None, asked: false, tab: 0, busy: None, note: None, page: 0, settings: None, drag: None, key_wait: None, rx, tx }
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
pub(crate) mod eop {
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
    // Vague 1 du plan des extensions (`docs/plan-extensions.md`) : C1, l'etat du joueur.
    pub const XP: u32 = 520;
    pub const AIR: u32 = 521;
    pub const ARMOR_POINTS: u32 = 522;
    pub const ABSORPTION: u32 = 523;
    pub const EFFECTS: u32 = 524;
    pub const COOLDOWN: u32 = 525;
    pub const USING: u32 = 526;
    pub const SLOT: u32 = 527;
    pub const SELECTED: u32 = 528;
    pub const MOTION: u32 = 529;
    pub const STATE: u32 = 530;
    pub const MOUNT: u32 = 531;
    pub const BIOME: u32 = 532;
    pub const LIGHT: u32 = 533;
    pub const PLAYERS: u32 = 534;
    // C2, la visee ; C3, les entites ; C4, les blocs ; C6, le HUD du jeu.
    pub const TARGET: u32 = 535;
    pub const ENTITIES: u32 = 536;
    pub const BLOCK: u32 = 537;
    pub const HIDE: u32 = 538;
    pub const LAYOUT: u32 = 539;
    // Vague 2 : C7, la fiche d'un objet ; C8, les ecrans du jeu et leurs info-bulles ; C10, le contenu du jeu ;
    // C9 (les fenetres des extensions) passe par C_OPEN, C_CLOSE et C_MOUSE, comme pour les mods.
    pub const ITEM: u32 = 540;
    pub const DIG: u32 = 541;
    pub const HOVER: u32 = 542;
    pub const WINDOW: u32 = 543;
    pub const TIP: u32 = 544;
    pub const RECIPES: u32 = 545;
    pub const ITEMS: u32 = 546;
    pub const TRADES: u32 = 547;
    pub const EXPLOITS: u32 = 548;
    pub const MISSING: u32 = 549;
    pub const STATS: u32 = 550;
    pub const ASK: u32 = 551;
    pub const SATIETY: u32 = 552;
    pub const BUTTONS: u32 = 553;
    pub const TABS: u32 = 554;
    pub const SLOTS: u32 = 555;
    pub const ABOVE: u32 = 556;
    // Vague 3 : C11, la memoire et les fichiers ; C12, les touches ; C13, le dessin dans le monde.
    pub const LOAD: u32 = 557;
    pub const STORE: u32 = 558;
    pub const KEYS: u32 = 559;
    pub const FILES: u32 = 560;
    pub const READ_FILE: u32 = 561;
    pub const WRITE_FILE: u32 = 562;
    pub const OPEN_FILES: u32 = 563;
    pub const PLACE: u32 = 564;
    pub const KEY_DOWN: u32 = 565;
    pub const MODIFIERS: u32 = 566;
    pub const PRESSED: u32 = 567;
    pub const HOLD_WHEEL: u32 = 568;
    pub const PROJECT: u32 = 569;
    pub const VISIBLE: u32 = 570;
    pub const W_BOX: u32 = 571;
    pub const W_LINE: u32 = 572;
    pub const W_FACE: u32 = 573;
    pub const W_GHOST: u32 = 574;
    // Vague 4 : C14, la camera.
    pub const ZOOM: u32 = 575;
    pub const ORBIT: u32 = 576;
    pub const FREE_CAM: u32 = 577;
    pub const ROLL: u32 = 578;
    pub const FREEZE: u32 = 579;
    pub const LOCK_LOOK: u32 = 580;
    pub const MOUSE_LOOK: u32 = 581;
    // Vague 5 : C15, agir comme le joueur ; C16, le chat ; C17, les effets montres chez soi.
    pub const PRESS: u32 = 600;
    pub const HOLD: u32 = 601;
    pub const CLICK_SLOT: u32 = 602;
    pub const SWAP_SLOT: u32 = 603;
    pub const SELECT: u32 = 604;
    pub const LOOK_AT: u32 = 605;
    pub const PUT: u32 = 606;
    pub const ATTACK: u32 = 607;
    pub const SAY: u32 = 608;
    pub const TRADE: u32 = 609;
    pub const LOCK: u32 = 610;
    pub const WALK: u32 = 611;
    pub const THROUGH_PLANTS: u32 = 612;
    pub const CAN_ACT: u32 = 613;
    pub const PENDING: u32 = 614;
    pub const CHAT_REWRITE: u32 = 615;
    pub const CHAT_HIDE: u32 = 616;
    pub const CHAT_INPUT: u32 = 617;
    pub const SET_CHAT_INPUT: u32 = 618;
    pub const CHAT_HEADS: u32 = 619;
    pub const HIDE_ENTITY: u32 = 620;
    pub const LOCAL_HIT: u32 = 621;
    pub const CRAFT: u32 = 622;
    pub const KEY_NAME: u32 = 623;
    pub const LOAD_OF: u32 = 624;
    pub const FILES_OF: u32 = 625;
    pub const READ_FILE_OF: u32 = 626;
    pub const IN_GAME: u32 = 627;
    pub const MY_NAME: u32 = 628;
}

/// Ce que les extensions partagent avec le jeu hors du dessin d'une image : leurs demandes au serveur, les boutons
/// de la souris, et les lignes qu'elles ajoutent a l'info-bulle en cours.
#[derive(Default)]
pub(crate) struct Io {
    /// L'emaki (1) et le carnet (2), a demander au serveur.
    asks: Cell<u8>,
    buttons: Cell<[bool; 2]>,
    /// Vrai pendant l'evenement « tooltip » ; ses lignes.
    tipping: Cell<bool>,
    tips: RefCell<Vec<String>>,
    /// C11 : la memoire des extensions, par extension et par monde.
    pub(crate) stores: RefCell<crate::ext_monde::Stores>,
    /// C13 : ce qu'elles dessinent dans le monde a cette image, et la camera de l'image.
    pub(crate) world: RefCell<Vec<crate::ext_monde::W3>>,
    pub(crate) cam: Cell<Option<crate::ext_monde::Cam>>,
    /// C12 : les touches tenues en jeu (`KeyC`, `ShiftLeft`...) ; les extensions qui gardent la molette en jeu.
    down: RefCell<Vec<String>>,
    pub(crate) wheel: RefCell<Vec<String>>,
    /// C14 : ce que la souris a tourne a cette image (cap, inclinaison ; degres).
    pub(crate) look: Cell<(f32, f32)>,
    /// C15 : la file des actions ; le serveur refuse-t-il les extensions qui agissent (et celles qui trichent) ?
    pub(crate) acts: RefCell<crate::ext_actions::Acts>,
    pub(crate) blocked: Cell<bool>,
    pub(crate) in_game: Cell<bool>,
    /// C16 : la ligne du chat en cours de lecture (reecrite, cachee) ; la saisie a remplacer ; la derniere vue.
    pub(crate) chat_line: RefCell<Option<(String, bool)>>,
    pub(crate) chat_set: RefCell<Option<String>>,
    /// C17 : les entites cachees chez soi (jusqu'a quand), les coups a montrer.
    pub(crate) hidden: RefCell<HashMap<u32, std::time::Instant>>,
    pub(crate) hits: RefCell<Vec<u32>>,
}

/// Les lignes qu'une info-bulle recoit des extensions, au plus.
const MAX_TIPS: usize = 24;

/// La souris et le clavier, pour les fenetres des extensions : position en pixels, boutons tenus, clic (0
/// gauche, 1 droit), molette, texte tape.
#[derive(Default)]
pub(crate) struct Pointer {
    pub mouse: (f32, f32),
    pub held: [bool; 2],
    pub click: Option<u8>,
    pub wheel: f32,
    pub text: String,
    /// C12 : les touches tenues en jeu, et la molette en jeu (hors des fenetres).
    pub down: Vec<String>,
    pub game_wheel: f32,
    /// C15 : le jeu a la souris (aucun menu, aucun ecran, pas le chat).
    pub in_game: bool,
}

/// Les elements du HUD du jeu qu'une extension peut masquer pour dessiner les siens (`Hide`).
pub(crate) mod hide {
    pub const CROSSHAIR: shared::items::Id = 1;
    pub const HEALTH: shared::items::Id = 1 << 1;
    pub const FOOD: shared::items::Id = 1 << 2;
    pub const ARMOR: shared::items::Id = 1 << 3;
    pub const AIR: shared::items::Id = 1 << 4;
    pub const EFFECTS: shared::items::Id = 1 << 5;
    pub const MOUNT: shared::items::Id = 1 << 6;
    pub const XP: shared::items::Id = 1 << 7;
    pub const DEBUG: shared::items::Id = 1 << 8;
    pub const PLAYERS: shared::items::Id = 1 << 9;
    pub const INDICATOR: shared::items::Id = 1 << 10;
    pub const ITEM_NAME: shared::items::Id = 1 << 11;

    /// Le nom d'un element, tel que l'extension l'ecrit.
    pub fn by_name(name: &str) -> Option<shared::items::Id> {
        Some(match name {
            "viseur" => CROSSHAIR,
            "vie" => HEALTH,
            "faim" => FOOD,
            "armure" => ARMOR,
            "air" => AIR,
            "effets" => EFFECTS,
            "monture" => MOUNT,
            "experience" => XP,
            "f3" => DEBUG,
            "joueurs" => PLAYERS,
            "indicateur" => INDICATOR,
            "nom-objet" => ITEM_NAME,
            _ => return None,
        })
    }
}

/// Les evenements qu'un jeu en cours peut mettre en file pour les extensions, au plus, entre deux images.
const MAX_QUEUED: usize = 256;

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
    /// Les elements du HUD du jeu que les extensions masquent (`hide`).
    pub hide: shared::items::Id,
    /// C14 : la camera que demandent les extensions pour cette image.
    pub cam: CamAsk,
    /// C15 : les gestes tenus a cette image (un bit par `ext_actions::GESTURES`), le regard a donner au joueur, les
    /// cases verrouillees, marcher dans les ecrans, viser a travers les plantes ; C16 : les tetes dans le chat.
    pub hold: shared::items::Id,
    pub look: Option<(f32, f32)>,
    pub locked: Vec<String>,
    pub walk: bool,
    pub through_plants: bool,
    pub chat_heads: bool,
}

/// C14 : ce que les extensions font de la camera, image par image (rien : la camera du jeu).
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct CamAsk {
    /// Le champ de vision multiplie (un zoom : moins de 1).
    pub fov: Option<f32>,
    /// La camera autour du joueur : recul, cap et inclinaison ajoutes (radians), decalage de cote (vue d'epaule).
    pub orbit: Option<[f32; 4]>,
    /// La camera detachee : sa position dans le monde, son cap et son inclinaison (radians, comme `App::yaw`).
    pub free: Option<([f64; 3], f32, f32)>,
    /// Le roulis, en radians.
    pub roll: f32,
    /// Le joueur ne bouge plus (les touches de deplacement vont a l'extension), ou ne tourne plus la tete.
    pub freeze: bool,
    pub lock_look: bool,
}

impl CamAsk {
    /// La camera n'est plus aux yeux du joueur.
    pub fn detached(&self) -> bool {
        self.orbit.is_some() || self.free.is_some()
    }
}

/// Un cap a la boussole (degres, comme `Look`) -> le cap du jeu (radians).
pub(crate) fn yaw_of(heading: f64) -> f32 {
    std::f32::consts::PI - (heading as f32).to_radians()
}

thread_local! {
    /// Le jeu, prete aux extensions le temps de leurs appels.
    static LENT: Cell<*const App> = const { Cell::new(std::ptr::null()) };
}

/// Prete le jeu aux extensions jusqu'a ce que la valeur rendue disparaisse.
pub(crate) struct Lend;

impl Lend {
    pub(crate) fn new(app: &App) -> Lend {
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

pub(crate) fn num(a: &[Val], i: usize) -> Option<f64> {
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

fn api(id: &str, state: &Rc<RefCell<State>>, scale: &Rc<Cell<f32>>, next: &Rc<RefCell<Layout>>, io: &Rc<Io>) -> Api {
    let base = cm::api(id, state);
    let (id, state, scale, next, io) = (id.to_string(), state.clone(), scale.clone(), next.clone(), io.clone());
    Rc::new(move |code: u32, a: &[Val]| -> Result<Vec<Val>, String> {
        let n = |v: f32| Val::Num(v as f64);
        let k = scale.get();
        match code {
            eop::NIGHT => {
                next.borrow_mut().night = Some(num(a, 0).unwrap_or(1.0).clamp(0.0, 1.0) as f32);
                return Ok(Vec::new());
            }
            eop::ZOOM => {
                let z = num(a, 0).unwrap_or(1.0).clamp(0.02, 1.5) as f32;
                let mut l = next.borrow_mut();
                l.cam.fov = Some(l.cam.fov.map_or(z, |f| f.min(z)));
                return Ok(Vec::new());
            }
            eop::ORBIT => {
                let dist = num(a, 0).unwrap_or(4.0).clamp(0.0, 32.0) as f32;
                let (yaw, pitch, side) = (num(a, 1).unwrap_or(0.0) as f32, num(a, 2).unwrap_or(0.0) as f32, num(a, 3).unwrap_or(0.0).clamp(-4.0, 4.0) as f32);
                next.borrow_mut().cam.orbit = Some([dist, -yaw.to_radians(), pitch.to_radians().clamp(-1.5, 1.5), side]);
                return Ok(Vec::new());
            }
            eop::FREE_CAM => {
                let (Some(x), Some(y), Some(z)) = (num(a, 0), num(a, 1), num(a, 2)) else {
                    return Err("freeCam(x, y, z, cap, inclinaison) : des nombres sont attendus".into());
                };
                let pitch = (num(a, 4).unwrap_or(0.0) as f32).to_radians().clamp(-1.55, 1.55);
                next.borrow_mut().cam.free = Some(([x, y.clamp(-512.0, 1024.0), z], yaw_of(num(a, 3).unwrap_or(0.0)), pitch));
                return Ok(Vec::new());
            }
            eop::ROLL => {
                next.borrow_mut().cam.roll = (num(a, 0).unwrap_or(0.0) as f32).to_radians();
                return Ok(Vec::new());
            }
            eop::FREEZE => {
                next.borrow_mut().cam.freeze |= !matches!(a.first(), Some(Val::Bool(false)));
                return Ok(Vec::new());
            }
            eop::LOCK_LOOK => {
                next.borrow_mut().cam.lock_look |= !matches!(a.first(), Some(Val::Bool(false)));
                return Ok(Vec::new());
            }
            eop::MOUSE_LOOK => {
                let (h, p) = io.look.get();
                return Ok(vec![n(h), n(p)]);
            }
            eop::HIDE => {
                let Some(Val::Str(name)) = a.first() else {
                    return Err("hide(élément) : un texte est attendu".into());
                };
                let bit = hide::by_name(name).ok_or_else(|| format!("hide : « {name} » inconnu (viseur, vie, faim, armure, air, effets, monture, experience, f3, joueurs, indicateur, nom-objet)"))?;
                next.borrow_mut().hide |= bit;
                return Ok(Vec::new());
            }
            // La place deja prise par les extensions passees avant elle a cette image (`Reserve`), en points.
            eop::LAYOUT => {
                let l = next.borrow();
                let k = k.max(1e-3);
                return Ok(vec![n(l.top / k), n(l.top_left / k), n(l.right / k), l.toasts.map_or(Val::Num(-1.0), |t| n(t / k)), n(l.corner.0 / k), n(l.corner.1 / k)]);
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
            eop::TIP => {
                if !io.tipping.get() {
                    return Err("tip : seulement pendant OnTooltip".into());
                }
                let mut tips = io.tips.borrow_mut();
                if let (Some(Val::Str(line)), true) = (a.first(), tips.len() < MAX_TIPS) {
                    tips.push(line.chars().filter(|c| !c.is_control()).take(120).collect());
                }
                return Ok(Vec::new());
            }
            eop::ASK => {
                let bit = match a.first() {
                    Some(Val::Str(w)) if w == "exploits" => 1,
                    Some(Val::Str(w)) if w == "statistiques" => 2,
                    _ => return Err("ask : « exploits » ou « statistiques »".into()),
                };
                io.asks.set(io.asks.get() | bit);
                return Ok(Vec::new());
            }
            eop::BUTTONS => return Ok(io.buttons.get().map(Val::Bool).to_vec()),
            eop::ABOVE => {
                let mut st = state.borrow_mut();
                st.above = Some(st.draws.len());
                return Ok(Vec::new());
            }
            eop::TABS => return Ok(shared::creatif::TABS.iter().map(|t| Val::Str(t.to_string())).collect()),
            eop::FILES => return Ok(crate::ext_monde::files(&id)),
            // La memoire et les fichiers d'une autre extension, qu'elle nomme dans `"lit"` (en lecture seule).
            eop::LOAD_OF | eop::FILES_OF | eop::READ_FILE_OF => {
                let Some(Val::Str(other)) = a.first() else { return Err("le nom d'une extension est attendu".into()) };
                if !with_catalog(|c| c.iter().any(|i| i.id == id && i.reads.contains(other))) {
                    return Err(format!("« {other} » n'est pas dans \"lit\" de son extension.json"));
                }
                return match code {
                    eop::FILES_OF => Ok(crate::ext_monde::files(other)),
                    eop::READ_FILE_OF => crate::ext_monde::read_file(other, &a[1..]),
                    _ => with_app(|app| crate::ext_monde::store_get(&mut io.stores.borrow_mut(), other, &app.place, &a[1..])).unwrap_or(Ok(vec![Val::Nil])),
                };
            }
            eop::READ_FILE => return crate::ext_monde::read_file(&id, a),
            eop::WRITE_FILE => return crate::ext_monde::write_file(&id, a),
            eop::OPEN_FILES => {
                crate::ext_monde::open_files(&id);
                return Ok(Vec::new());
            }
            eop::KEY_DOWN => {
                let Some(Val::Str(key)) = a.first() else { return Err("keyDown(touche) : un nom de touche est attendu (KeyC, F7...)".into()) };
                return Ok(vec![Val::Bool(io.down.borrow().iter().any(|d| d == key))]);
            }
            eop::MODIFIERS => {
                let down = io.down.borrow();
                let any = |a: &str, b: &str| Val::Bool(down.iter().any(|d| d == a || d == b));
                return Ok(vec![any("ShiftLeft", "ShiftRight"), any("ControlLeft", "ControlRight"), any("AltLeft", "AltRight")]);
            }
            eop::HOLD_WHEEL => {
                let mut w = io.wheel.borrow_mut();
                w.retain(|x| *x != id);
                if matches!(a.first(), Some(Val::Bool(true))) {
                    w.push(id.clone());
                }
                return Ok(Vec::new());
            }
            eop::W_BOX | eop::W_LINE | eop::W_FACE | eop::W_GHOST => {
                let kind = match code {
                    eop::W_BOX => "box",
                    eop::W_LINE => "line",
                    eop::W_FACE => "face",
                    _ => "ghost",
                };
                let d = crate::ext_monde::parse(kind, a)?;
                let mut w = io.world.borrow_mut();
                if w.len() < crate::ext_monde::MAX_WORLD {
                    w.push(d);
                }
                return Ok(Vec::new());
            }
            // Une icone se demande aussi par le numero de l'objet (celui que rendent Held et Armor).
            op::C_ICON if matches!(a.get(3), Some(Val::Num(_))) => {
                let mut st = state.borrow_mut();
                if let (Some(x), Some(y), Some(item)) = (num(a, 0), num(a, 1), num(a, 3)) {
                    if st.draws.len() < 2000 && (0.0..shared::items::Id::MAX as f64).contains(&item) {
                        st.draws.push(Draw::Icon { x: x as f32, y: y as f32, size: num(a, 2).unwrap_or(16.0) as f32, id: item as shared::items::Id });
                    }
                }
                return Ok(Vec::new());
            }
            eop::PRESS..=eop::TRADE | eop::LOCK | eop::WALK | eop::THROUGH_PLANTS | eop::HIDE_ENTITY | eop::LOCAL_HIT | eop::CRAFT => {
                // Agir : seulement les extensions qui le disent, sur un serveur qui le permet.
                if !with_catalog(|c| c.iter().any(|i| i.id == id && i.actions)) {
                    return Err("cette extension n'agit pas : ajoutez \"actions\": true à son extension.json".into());
                }
                if io.blocked.get() {
                    return Err("ce serveur refuse les extensions qui agissent".into());
                }
                return crate::ext_actions::op(code, a, &io, &next);
            }
            eop::CAN_ACT => return Ok(vec![Val::Bool(with_catalog(|c| c.iter().any(|i| i.id == id && i.actions)) && !io.blocked.get())]),
            eop::PENDING => return Ok(vec![Val::Num(io.acts.borrow().queue.len() as f64)]),
            eop::IN_GAME => return Ok(vec![Val::Bool(io.in_game.get())]),
            eop::CHAT_REWRITE | eop::CHAT_HIDE => {
                let mut line = io.chat_line.borrow_mut();
                let Some(l) = line.as_mut() else { return Err("seulement pendant OnChat".into()) };
                if code == eop::CHAT_HIDE {
                    l.1 = true;
                } else if let Some(Val::Str(t)) = a.first() {
                    l.0 = t.chars().filter(|c| !c.is_control()).take(512).collect();
                }
                return Ok(Vec::new());
            }
            eop::SET_CHAT_INPUT => {
                if let Some(Val::Str(t)) = a.first() {
                    *io.chat_set.borrow_mut() = Some(t.chars().filter(|c| !c.is_control()).take(256).collect());
                }
                return Ok(Vec::new());
            }
            eop::CHAT_HEADS => {
                next.borrow_mut().chat_heads = true;
                return Ok(Vec::new());
            }
            500..=699 => {}
            _ => return base(code, a),
        }
        // Ce qui se lit dans le jeu ; rien hors d'une partie (les essais).
        let got = with_app(|app| -> Result<Vec<Val>, String> {
            Ok(match code {
                eop::FPS => vec![n(app.fps.round())],
                eop::PING => vec![n(app.ping_ms.round())],
                eop::TIME => vec![n((app.heure_ici() as f32 * 24.0 + 6.0) % 24.0)],
                eop::DIMENSION => vec![n(app.dim as f32)],
                eop::MODE => vec![n(app.mode as f32)],
                eop::DEBUG => vec![Val::Bool(app.debug)],
                eop::HEALTH => vec![n(app.hp), Val::Num(app.attr(false, app.me, shared::zokusei::MAX_HEALTH, 20.0))],
                eop::FOOD => vec![n(app.hunger)],
                eop::LOOK => vec![n(bearing(app.yaw)), n(app.pitch.to_degrees()), n(app.vrai_nord())],
                eop::HELD => item_vals(app.inv.get(app.sel).copied().flatten()),
                eop::OFFHAND => item_vals(app.offhand),
                eop::ARMOR => {
                    let i = match num(a, 0) {
                        Some(i) if (1.0..=4.0).contains(&i) => i as usize - 1,
                        _ => return Err("armor(i) : i va de 1 (tête) à 4 (pieds)".into()),
                    };
                    item_vals(app.armor.get(i).copied().flatten())
                }
                eop::COUNT => vec![Val::Num(num(a, 0).map_or(0, |i| app.count_of(i as shared::items::Id)) as f64)],
                eop::PLAYER_POS => app.abs(app.pos).map(Val::Num).to_vec(),
                // Le nom de la touche d'un reglage « touche » : sa place sur le clavier, et le nom qu'attend `KeyDown`.
                eop::KEY_NAME => {
                    let key = match a.first() {
                        Some(Val::Str(key)) => key,
                        _ => return Err("keyName(clé) : un texte est attendu".into()),
                    };
                    match key_at(param(&app.opts, &id, key)) {
                        Some(k) => vec![Val::Str(crate::controls::place_name(k)), Val::Str(format!("{k:?}"))],
                        None => vec![Val::Str("aucune".into()), Val::Str(String::new())],
                    }
                }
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
                eop::XP => vec![Val::Num(app.xp_level as f64), n(app.xp_progress)],
                eop::AIR => vec![n(app.air.clamp(0.0, 10.0)), Val::Num(10.0)],
                eop::ARMOR_POINTS => {
                    let (points, toughness) = app.armor_points();
                    vec![n(points), n(toughness)]
                }
                eop::ABSORPTION => vec![n(app.absorb)],
                eop::EFFECTS => app
                    .effects
                    .iter()
                    .filter_map(|&(k, amp, ticks)| {
                        let d = shared::effects::def_of(k)?;
                        let secs = if ticks < 0.0 { -1.0 } else { (ticks / 20.0) as f64 };
                        Some([Val::Str(d.name.to_string()), Val::Num(amp as f64 + 1.0), Val::Num(secs), Val::Num(d.color as f64), Val::Bool(d.category != shared::effects::Category::Bad)])
                    })
                    .flatten()
                    .collect(),
                eop::COOLDOWN => vec![n(app.attack_ready())],
                eop::USING => match app.using() {
                    Some((what, k)) => vec![Val::Str(what.into()), n(k)],
                    None => vec![Val::Nil],
                },
                eop::SLOT => {
                    let i = match num(a, 0) {
                        Some(i) if (0.0..36.0).contains(&i) => i as usize,
                        _ => return Err("slot(i) : i va de 0 à 35 (0 à 8 : la barre rapide)".into()),
                    };
                    item_vals(app.inv.get(i).copied().flatten())
                }
                eop::SELECTED => vec![Val::Num(app.sel as f64)],
                eop::MOTION => vec![n(app.vel.x), n(app.vel.y), n(app.vel.z)],
                eop::STATE => [
                    app.on_ground,
                    app.sneaking,
                    app.sprinting,
                    app.gliding,
                    app.underwater,
                    app.burning,
                    app.sleep_at.is_some(),
                    app.fly,
                    app.riding.is_some(),
                ]
                .into_iter()
                .map(Val::Bool)
                .collect(),
                eop::MOUNT => match app.mount() {
                    Some((word, name, hp, jump)) => vec![
                        Val::Str(word.into()),
                        Val::Str(name),
                        hp.map_or(Val::Num(-1.0), |h| n(h[0])),
                        hp.map_or(Val::Num(-1.0), |h| n(h[1])),
                        jump.map_or(Val::Num(-1.0), n),
                    ],
                    None => vec![Val::Nil],
                },
                eop::BIOME => {
                    let here = app.abs(app.pos);
                    let (x, z) = (num(a, 0).unwrap_or(here[0]), num(a, 1).unwrap_or(here[2]));
                    vec![Val::Str(app.biome_name(x.floor() as i32, z.floor() as i32))]
                }
                eop::LIGHT => {
                    let here = app.abs(app.pos + glam::Vec3::Y * 0.5);
                    let p = [num(a, 0).unwrap_or(here[0]), num(a, 1).unwrap_or(here[1]), num(a, 2).unwrap_or(here[2])];
                    match app.light_at(app.loc(p)) {
                        [255, ..] => vec![Val::Nil],
                        l => vec![Val::Num((l[0] / 17) as f64), Val::Num((l[1] / 17) as f64)],
                    }
                }
                eop::PLAYERS => app
                    .tab
                    .iter()
                    .flat_map(|(name, platform, ping, mode, _)| [Val::Str(name.clone()), Val::Num(*ping as f64), Val::Num(*mode as f64), Val::Num(*platform as f64)])
                    .collect(),
                eop::TARGET => app.target_vals(),
                eop::LOAD => crate::ext_monde::store_get(&mut io.stores.borrow_mut(), &id, &app.place, a)?,
                eop::STORE => crate::ext_monde::store_set(&mut io.stores.borrow_mut(), &id, &app.place, a)?,
                eop::KEYS => crate::ext_monde::store_keys(&mut io.stores.borrow_mut(), &id, &app.place, a),
                eop::PLACE => vec![Val::Str(app.place.clone())],
                eop::MY_NAME => vec![Val::Str(app.my_name.clone())],
                eop::CHAT_INPUT => vec![if app.chat.open { Val::Str(app.chat.text.clone()) } else { Val::Nil }],
                eop::PRESSED => {
                    let Some(Val::Str(key)) = a.first() else { return Err("pressed(clé) : la clé d'un réglage « touche »".into()) };
                    let bound = params(&id).iter().any(|p| p.key == *key && matches!(p.kind, Knob::Key { .. }));
                    if !bound {
                        return Err(format!("pressed : « {key} » n'est pas un réglage « touche » de l'extension"));
                    }
                    let name = key_at(param(&app.opts, &id, key)).map(|k| format!("{k:?}"));
                    vec![Val::Bool(name.is_some_and(|n| io.down.borrow().contains(&n)))]
                }
                eop::PROJECT | eop::VISIBLE => {
                    let (Some(x), Some(y), Some(z)) = (num(a, 0), num(a, 1), num(a, 2)) else {
                        return Err("project(x, y, z) : trois nombres sont attendus".into());
                    };
                    match io.cam.get() {
                        None => vec![Val::Nil],
                        Some(cam) if code == eop::VISIBLE => vec![Val::Bool(app.ext_visible(&cam, [x, y, z]))],
                        Some(cam) => app.ext_project(&cam, [x, y, z], k).map_or(vec![Val::Nil], |(sx, sy, d)| vec![n(sx), n(sy), n(d)]),
                    }
                }
                eop::ENTITIES => {
                    let r = num(a, 0).unwrap_or(32.0).clamp(1.0, 128.0) as f32;
                    app.entity_vals(r)
                }
                eop::BLOCK => {
                    let (Some(x), Some(y), Some(z)) = (num(a, 0), num(a, 1), num(a, 2)) else {
                        return Err("block(x, y, z) : des nombres sont attendus".into());
                    };
                    app.block_vals(x.floor() as i32, y.floor() as i32, z.floor() as i32)
                }
                eop::ITEM => app.ext_item_arg(a, 0).map_or(vec![Val::Nil], |st| crate::ext_contenu::sheet_vals(&st)),
                eop::DIG => {
                    let (Some(st), Some(Val::Str(b))) = (app.ext_item_arg(a, 0), a.last()) else {
                        return Ok(vec![Val::Nil]);
                    };
                    app.ext_dig(st, b)?
                }
                eop::HOVER => app.ext_hover_vals(k),
                eop::SLOTS => app.ext_slots.borrow().iter().flat_map(|&(r, x, y, size)| [Val::Str(crate::ext_contenu::slot_word(r)), n(x / k), n(y / k), n(size / k)]).collect(),
                eop::WINDOW => app.ext_window_vals(),
                eop::RECIPES => {
                    let uses = match a.first() {
                        Some(Val::Str(m)) if m == "pour" => false,
                        Some(Val::Str(m)) if m == "usages" => true,
                        _ => return Err("recipes : « pour » ou « usages », puis l'objet".into()),
                    };
                    app.ext_item_arg(a, 1).map_or(Vec::new(), |st| app.ext_recipes(st, uses))
                }
                eop::ITEMS => app.ext_items(num(a, 0)),
                eop::TRADES => app.ext_trades(),
                eop::EXPLOITS => app.ext_exploits(),
                eop::MISSING => match a.first() {
                    Some(Val::Str(key)) => app.ext_missing(key),
                    _ => return Err("missing(clé) : un texte est attendu".into()),
                },
                eop::STATS => app.ext_stats(),
                eop::SATIETY => vec![n(app.satiety[0]), n(app.satiety[1])],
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
    pub(crate) io: Rc<Io>,
    /// Les boutons de la souris tenus a l'image d'avant (pour « release »), et quand l'emaki et le carnet ont ete
    /// demandes au serveur pour la derniere fois.
    held: [bool; 2],
    asked: [f32; 2],
    /// Lignes a ecrire dans le chat du joueur.
    chat: Vec<String>,
    /// Les evenements du jeu en attente (voir `App::ext_event`), envoyes a la prochaine image.
    pub(crate) queued: Vec<(&'static str, Vec<Val>)>,
    /// L'heure (`App::clock`) du dernier « tick » envoye : vingt par seconde, comme le jeu.
    tick_clock: f32,
    /// Quand la memoire des extensions a ete ecrite pour la derniere fois.
    saved_at: f32,
    /// La derniere contree annoncee (monde, nom), relue toutes les demi-secondes ; l'heure de la relecture.
    biome: Option<(shared::terre::Terre, String)>,
    biome_clock: f32,
    /// La fenetre du jeu ouverte a la derniere image (vide : aucune).
    screen: String,
    /// Les objets du sac a l'image d'avant (seulement si une extension ecoute « pickup »), et les ramassages
    /// attendus : l'objet, jusqu'a quand, combien il y en avait.
    counts: HashMap<shared::items::Id, u32>,
    pickups: Vec<(shared::items::Id, f32, u32)>,
}

impl Runtime {
    /// Charge les programmes des extensions allumees, si le dossier ou les interrupteurs ont change.
    fn sync(&mut self, st: &Settings) {
        let generation = GENERATION.load(Ordering::Relaxed);
        // Le choix du joueur, sinon l'etat d'origine lu dans le catalogue deja ouvert (`on` le relirait : le
        // catalogue serait emprunte deux fois et le jeu s'arreterait).
        // Vague 5 : sur un serveur qui refuse les extensions qui agissent, celles qui trichent ne tournent pas.
        let blocked = self.io.blocked.get();
        let wanted: Vec<String> = with_catalog(|c| c.iter().filter(|i| !(blocked && i.cheat)).filter(|i| forced().contains(&i.id) || st.extensions.get(&i.id).copied().unwrap_or(i.on)).map(|i| i.id.clone()).collect());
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
            match Script::wasm(&bytes, api(&i.id, &state, &scale, &self.next, &self.io), Side::Extension) {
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
        self.emit_to(None, event, args);
    }

    /// C16 : une ligne du chat passe d'extension en extension : chacune lit ce que les precedentes en ont fait (une
    /// heure ajoutee, un mot souligne) ; une seule qui la cache, et elle disparait.
    pub(crate) fn chat_chain(&mut self, text: String, kind: u8) -> Option<String> {
        let ids: Vec<String> = self.running.iter().filter(|r| r.state.borrow().listens.contains("chat")).map(|r| r.id.clone()).collect();
        let mut line = text;
        for id in ids {
            *self.io.chat_line.borrow_mut() = Some((line.clone(), false));
            self.emit_to(Some(std::slice::from_ref(&id)), "chat", &[Val::Str(line.clone()), Val::Num(kind as f64)]);
            let (next, hidden) = self.io.chat_line.borrow_mut().take()?;
            if hidden {
                return None;
            }
            line = next;
        }
        Some(line)
    }

    /// Une extension qui tourne ecoute-t-elle cet evenement ?
    pub(crate) fn listens(&self, event: &str) -> bool {
        self.running.iter().any(|r| r.state.borrow().listens.contains(event))
    }

    /// Les extensions dont la fenetre est ouverte (`OpenScreen`).
    fn open_screens(&self) -> Vec<String> {
        self.running.iter().filter(|r| r.state.borrow().screen_open).map(|r| r.id.clone()).collect()
    }

    /// Un evenement pour toutes les extensions qui l'ecoutent, ou seulement pour celles-ci.
    fn emit_to(&mut self, only: Option<&[String]>, event: &str, args: &[Val]) {
        for r in &mut self.running {
            if !r.state.borrow().listens.contains(event) || only.is_some_and(|o| !o.contains(&r.id)) {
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
    key: ([i32; 2], shared::terre::Terre, Option<i32>),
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

/// Un nom sans son article (« un cerf » -> « cerf »), tel qu'une extension l'affiche.
fn bare(label: &str) -> String {
    for article in ["un ", "une ", "le ", "la ", "les ", "des ", "l'", "l’"] {
        if let Some(rest) = label.strip_prefix(article) {
            return rest.to_string();
        }
    }
    label.to_string()
}

/// Le cap, en degres : 0 au nord (-Z), 90 a l'est (+X), comme les boussoles.
pub(crate) fn bearing(yaw: f32) -> f32 {
    yaw.sin().atan2(-yaw.cos()).to_degrees().rem_euclid(360.0)
}

fn mul(c: [u8; 3], k: f32) -> [u8; 3] {
    c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8)
}

impl App {
    /// Les evenements qui se lisent dans l'etat du jeu : la contree ou l'on entre (« biome »), la fenetre qui
    /// s'ouvre ou se ferme (« screen »). Lus seulement si une extension les ecoute.
    fn ext_watch(&mut self) {
        let listens = |e: &str| self.ext.borrow().running.iter().any(|r| r.state.borrow().listens.contains(e));
        if listens("screen") {
            let screen = if self.chat.open {
                "chat".to_string()
            } else if self.window != shared::proto::WindowKind::None {
                format!("{:?}", self.window).to_lowercase()
            } else {
                String::new()
            };
            if self.ext.borrow().screen != screen {
                self.ext.borrow_mut().screen = screen.clone();
                self.ext_event("screen", vec![Val::Str(screen)]);
            }
        }
        if listens("pickup") {
            let pending = std::mem::take(&mut self.ext.borrow_mut().pickups);
            let mut keep = Vec::new();
            for (item, until, before) in pending {
                let now = self.count_of(item);
                if now > before {
                    let word = shared::commands::item_word(item);
                    self.ext_event("pickup", vec![Val::Str(word), Val::Str(shared::items::name(item)), Val::Num((now - before) as f64), Val::Num(item as f64)]);
                } else if self.clock < until {
                    keep.push((item, until, before));
                }
            }
            let mut counts = HashMap::new();
            for st in self.inv.iter().flatten().chain(self.offhand.iter()) {
                *counts.entry(st.id).or_insert(0) += st.n as u32;
            }
            let mut rt = self.ext.borrow_mut();
            rt.pickups = keep;
            rt.counts = counts;
        } else {
            self.ext.borrow_mut().pickups.clear();
        }
        if listens("biome") && self.clock - self.ext.borrow().biome_clock >= 0.5 {
            let here = self.abs(self.pos);
            let now = (self.dim, self.biome_name(here[0].floor() as i32, here[2].floor() as i32));
            let mut rt = self.ext.borrow_mut();
            rt.biome_clock = self.clock;
            if rt.biome.as_ref() != Some(&now) {
                rt.biome = Some(now.clone());
                drop(rt);
                self.ext_event("biome", vec![Val::Str(now.1), Val::Num(now.0 as f64)]);
            }
        }
    }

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

    /// Une extension masque-t-elle cet element du HUD du jeu (`hide`) ?
    pub(crate) fn ext_hides(&self, bit: shared::items::Id) -> bool {
        self.ext.borrow().layout.hide & bit != 0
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
    fn count_of(&self, id: shared::items::Id) -> u32 {
        self.inv.iter().flatten().chain(self.offhand.iter()).filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }

    /// Le retour en garde de l'arme tenue, de 0 (on vient de frapper) a 1 (pret) ; 1 pour ce qui frappe sans attendre.
    pub(crate) fn attack_ready(&self) -> f32 {
        let held = self.inv.get(self.sel).copied().flatten().map(|st| st.id);
        let mut weapon = shared::items::weapon(held);
        weapon.speed = self.attack_speed(weapon.speed);
        if weapon.speed >= 3.9 {
            1.0
        } else {
            (self.since_hit * weapon.speed as f32).clamp(0.0, 1.0)
        }
    }

    /// Ce que le joueur est en train d'utiliser, et ou il en est (0 a 1) : l'arc tendu, l'aliment entame, le hoko
    /// charge, le bouclier leve ou abattu, la tōmegane.
    pub(crate) fn using(&self) -> Option<(&'static str, f32)> {
        let held = self.inv.get(self.sel).copied().flatten().map(|st| st.id);
        Some(if self.draw_t > 0.0 {
            ("arc", shared::items::draw_power(self.draw_t as f64) as f32)
        } else if self.eat_t > 0.0 {
            ("manger", (self.eat_t / 1.6).clamp(0.0, 1.0))
        } else if self.charging {
            ("hoko", 1.0)
        } else if self.shield_off > 0.0 && held == Some(shared::items::SHIELD) {
            ("bouclier-abattu", (1.0 - self.shield_off / 5.0).clamp(0.0, 1.0))
        } else if self.blocking {
            ("bouclier", 1.0)
        } else if self.scope > 0.0 {
            ("longue-vue", self.scope.clamp(0.0, 1.0))
        } else {
            return None;
        })
    }

    /// La monture ou le vehicule ou l'on est assis : son mot, son nom, sa vie (vie, maximum) s'il en a une, et la
    /// barre de saut (0 a 1) si elle saute.
    pub(crate) fn mount(&self) -> Option<(&'static str, String, Option<[f32; 2]>, Option<f32>)> {
        let id = self.riding?;
        let m = self.mobs.get(&id)?;
        let name = self.mob_names.get(&id).cloned().unwrap_or_else(|| bare(&shared::mobs::label(m.espece())));
        let hp = self.steed_hp.or(m.health.filter(|_| !shared::mobs::vehicle(m.kind)));
        let jump = self.steed_jumper.then(|| self.ride_charge.map_or(0.0, |t| shared::proto::ride_jump((t * shared::TPS as f32).ceil() as u32)));
        Some((shared::commands::mob_word(m.espece()), name, hp, jump))
    }

    /// Le nom du pays (surface), de la contree (Yomi) ou du ciel (Takamagahara) a cette colonne du monde.
    pub(crate) fn biome_name(&self, x: i32, z: i32) -> String {
        match self.dim {
            shared::terre::YOMI => shared::gen::yomi_biome(self.graine(), x, z).name().to_string(),
            d if shared::terre::vide(d) => shared::takama::biome(self.graine(), x, z).name().to_string(),
            _ => shared::gen::pays_at(self.graine(), x, z).name().to_string(),
        }
    }

    /// Ce que vise le joueur (voir `Target` dans le kit) : un joueur, une creature, un bloc, ou rien.
    fn target_vals(&self) -> Vec<Val> {
        if let Some((id, r)) = self.aimed_player.and_then(|id| self.others.get(&id).map(|r| (id, r))) {
            return self.player_vals(id, r);
        }
        if let Some(id) = self.aimed_mob {
            if let Some(v) = self.mob_vals(id) {
                return v;
            }
        }
        let Some((b, prev)) = self.target else { return vec![Val::Nil] };
        let (blk, meta) = self.world.block(b.x, b.y, b.z);
        let p = self.abs(b.as_vec3());
        let n = prev - b;
        let face = match (n.x, n.y, n.z) {
            (0, 1, 0) => "haut",
            (0, -1, 0) => "bas",
            (0, 0, -1) => "nord",
            (0, 0, 1) => "sud",
            (1, 0, 0) => "est",
            _ => "ouest",
        };
        let progress = self.dig.filter(|d| d.0 == b).and(self.dig_frac).unwrap_or(0.0);
        let tool = match shared::items::best_tool(blk) {
            Some(shared::items::PICK) => "pioche",
            Some(shared::items::AXE) => "hache",
            Some(shared::items::SHOVEL) => "pelle",
            Some(shared::items::HOE) => "houe",
            Some(shared::items::SWORD) => "katana",
            _ => "",
        };
        let held = self.inv.get(self.sel).copied().flatten().map(|st| st.id);
        // Une piece de l'atelier porte le nom de son plan.
        let art = if blk == shared::apport::PIECE { self.world.chunks.get(&(b.x >> 4, b.z >> 4)).map_or(0, |c| c.art_at((b.x & 15) as usize, b.y as usize, (b.z & 15) as usize)) } else { 0 };
        let nom = match crate::pieces::nom(art) {
            Some(n) => Val::Str(n.into()),
            None => Val::Str(shared::items::name(blk)),
        };
        vec![
            Val::Str("bloc".into()),
            Val::Str(shared::commands::item_word(blk)),
            nom,
            Val::Num(p[0].round()),
            Val::Num(p[1].round()),
            Val::Num(p[2].round()),
            Val::Str(face.into()),
            Val::Num(progress.clamp(0.0, 1.0) as f64),
            Val::Str(tool.into()),
            Val::Bool(shared::items::can_harvest_at(blk, meta, held)),
            Val::Num(meta as f64),
        ]
    }

    /// Une creature vue d'une extension : sorte, numero, mot, nom, position, vie et vie maximale.
    fn mob_vals(&self, id: u32) -> Option<Vec<Val>> {
        let m = self.mobs.get(&id)?;
        let p = self.abs(m.shown);
        let top = self.attr(true, id, shared::zokusei::MAX_HEALTH, shared::mobs::max_hp(m.kind));
        let [hp, max] = m.health.map_or([top, top], |h| [h[0] as f64, h[1] as f64]);
        let name = self.mob_names.get(&id).cloned().unwrap_or_else(|| bare(&shared::mobs::label(m.espece())));
        let kind = if shared::mobs::hostile(m.kind) { "hostile" } else { "creature" };
        Some(vec![Val::Str(kind.into()), Val::Num(id as f64), Val::Str(shared::commands::mob_word(m.espece()).into()), Val::Str(name), Val::Num(p[0]), Val::Num(p[1]), Val::Num(p[2]), Val::Num(hp), Val::Num(max)])
    }

    /// Les joueurs, les creatures et les objets au sol a moins de `r` blocs, dix valeurs chacun (voir `Entities`).
    fn entity_vals(&self, r: f32) -> Vec<Val> {
        const MAX: usize = 512;
        let mut out = Vec::new();
        let near = |p: glam::Vec3| p.distance(self.pos) <= r;
        for (id, o) in self.others.iter().filter(|(_, o)| near(o.shown)).take(MAX) {
            let p = self.abs(o.shown);
            out.extend([Val::Str("joueur".into()), Val::Num(*id as f64), Val::Str("joueur".into()), Val::Str(o.name.clone()), Val::Num(p[0]), Val::Num(p[1]), Val::Num(p[2]), Val::Num(-1.0), Val::Num(-1.0), Val::Num(-1.0)]);
        }
        for id in self.mobs.iter().filter(|(_, m)| near(m.shown)).map(|(id, _)| *id).take(MAX) {
            if let Some(v) = self.mob_vals(id) {
                out.extend(v);
                out.push(Val::Num(-1.0));
            }
        }
        for (id, d) in self.drops.iter().filter(|(_, d)| near(d.pos)).take(MAX) {
            let p = self.abs(d.pos);
            out.extend([Val::Str("objet".into()), Val::Num(*id as f64), Val::Str(shared::commands::item_word(d.item)), Val::Str(shared::items::name(d.item)), Val::Num(p[0]), Val::Num(p[1]), Val::Num(p[2]), Val::Num(-1.0), Val::Num(-1.0), Val::Num(d.age as f64)]);
        }
        out
    }

    /// Le bloc a cette case du monde : mot, nom, meta ; rien si son chunk n'est pas charge chez le joueur.
    fn block_vals(&self, x: i32, y: i32, z: i32) -> Vec<Val> {
        let p = self.loc([x as f64, y as f64, z as f64]);
        let (lx, ly, lz) = (p.x.floor() as i32, y, p.z.floor() as i32);
        if !self.world.chunks.contains_key(&(lx >> 4, lz >> 4)) {
            return vec![Val::Nil];
        }
        let (b, m) = self.world.block(lx, ly, lz);
        // Le mot du bloc : « air », « eau », « lave » ; un bloc sans nom propre (« bloc ») garde son numero.
        let word = match b {
            shared::blocks::AIR => "air".to_string(),
            shared::blocks::WATER => "eau".to_string(),
            shared::blocks::LAVA => "lave".to_string(),
            _ => match shared::commands::item_word(b) {
                w if w == "bloc" || w == "objet" || w.is_empty() => format!("bloc_{b}"),
                w => w,
            },
        };
        vec![Val::Str(word), Val::Str(shared::items::name(b)), Val::Num(m as f64)]
    }

    /// Un objet au sol vient de disparaitre tout pres du joueur : s'il arrive dans son sac, c'est un ramassage
    /// (« pickup »). Le compte d'avant est celui de l'image d'avant : le sac et l'objet changent au meme tick.
    pub(crate) fn ext_dropped(&self, item: shared::items::Id) {
        let mut rt = self.ext.borrow_mut();
        if rt.pickups.iter().all(|p| p.0 != item) {
            let before = rt.counts.get(&item).copied().unwrap_or(0);
            rt.pickups.push((item, self.clock + 1.0, before));
        }
    }

    /// Le joueur frappe une creature ou un joueur (« hit »).
    pub(crate) fn ext_hit(&self, id: u32) {
        let vals = match self.others.get(&id) {
            Some(r) => Some(self.player_vals(id, r)),
            None => self.mob_vals(id),
        };
        if let Some(v) = vals {
            self.ext_event("hit", v);
        }
    }

    fn player_vals(&self, id: u32, r: &crate::Remote) -> Vec<Val> {
        let p = self.abs(r.shown);
        vec![Val::Str("joueur".into()), Val::Num(id as f64), Val::Str("joueur".into()), Val::Str(r.name.clone()), Val::Num(p[0]), Val::Num(p[1]), Val::Num(p[2]), Val::Num(-1.0), Val::Num(-1.0)]
    }

    /// Met un evenement en file pour les extensions qui l'ecoutent : il part a la prochaine image.
    pub(crate) fn ext_event(&self, name: &'static str, args: Vec<Val>) {
        let mut rt = self.ext.borrow_mut();
        if self.joined && rt.queued.len() < MAX_QUEUED {
            rt.queued.push((name, args));
        }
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
            let seed = self.graine();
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
        if shared::terre::plafond(self.dim) {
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
        rt.io.world.borrow_mut().clear();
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
            let above = st.above.take();
            if st.screen_open {
                // Sa fenetre paraitra par-dessus l'ecran du jeu (`draw_extensions_over`).
            } else if show {
                // Ce qui suit `Above` attend que le HUD du jeu soit dessine (`draw_extensions_late`).
                if let Some(i) = above.filter(|i| *i < st.draws.len()) {
                    st.late = st.draws.split_off(i);
                }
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

    /// Apres le HUD du jeu (la barre rapide, la vie, la faim), sous le chat : ce que les extensions ont dessine apres
    /// `Above` (l'usure sur les cases de la barre rapide).
    pub(crate) fn draw_extensions_late(&self, ui: &mut Ui) {
        let Ok(rt) = self.ext.try_borrow() else { return };
        for r in &rt.running {
            let mut st = r.state.borrow_mut();
            if st.late.is_empty() {
                continue;
            }
            let mut late = std::mem::take(&mut st.late);
            std::mem::swap(&mut st.draws, &mut late);
            cm::flush(&mut st, ui, r.scale.get());
            st.draws = late;
        }
    }

    /// Dans l'ecran du jeu ouvert, avant l'objet tenu par la souris et l'info-bulle : ce que les extensions dessinent
    /// sur ses cases (`OnWindowDraw`).
    pub(crate) fn draw_window_overlays(&self, ui: &mut Ui, s: f32) {
        let _ = s;
        let Ok(mut rt) = self.ext.try_borrow_mut() else { return };
        if !self.joined || rt.running.is_empty() {
            return;
        }
        let _lent = Lend::new(self);
        rt.emit("over", &[]);
        for r in &rt.running {
            let mut st = r.state.borrow_mut();
            // Une fenetre d'extension ouverte garde ses dessins pour `draw_extensions_over`, par-dessus tout l'ecran.
            if !st.screen_open {
                cm::flush(&mut st, ui, r.scale.get());
            }
        }
    }

    /// Apres l'ecran du jeu : les fenetres des extensions.
    pub(crate) fn draw_extensions_over(&self, ui: &mut Ui, s: f32) {
        let Ok(rt) = self.ext.try_borrow_mut() else { return };
        if !self.joined || rt.running.is_empty() {
            return;
        }
        let _ = s;
        for r in &rt.running {
            let mut st = r.state.borrow_mut();
            cm::flush(&mut st, ui, r.scale.get());
        }
    }

    /// Une fenetre d'extension est-elle ouverte ?
    pub(crate) fn ext_screen_open(&self) -> bool {
        self.ext.try_borrow().is_ok_and(|rt| rt.running.iter().any(|r| r.state.borrow().screen_open))
    }

    /// Echap ferme les fenetres des extensions, comme celles du jeu.
    pub(crate) fn close_ext_screens(&mut self) {
        let mut rt = self.ext.borrow_mut();
        let open = rt.open_screens();
        for r in &rt.running {
            r.state.borrow_mut().screen_open = false;
        }
        let _lent = Lend::new(self);
        rt.emit_to(Some(&open), "close", &[]);
    }

    /// Les lignes que les extensions ajoutent a l'info-bulle d'une case d'un ecran du jeu (`OnTooltip`).
    pub(crate) fn ext_tooltip(&self, r: shared::proto::SlotRef) -> Vec<String> {
        let Ok(mut rt) = self.ext.try_borrow_mut() else { return Vec::new() };
        if !rt.running.iter().any(|x| x.state.borrow().listens.contains("tooltip")) {
            return Vec::new();
        }
        let _lent = Lend::new(self);
        rt.io.tipping.set(true);
        rt.emit("tooltip", &[Val::Str(crate::ext_contenu::slot_word(r))]);
        rt.io.tipping.set(false);
        let tips = std::mem::take(&mut *rt.io.tips.borrow_mut());
        tips
    }

    /// Le clavier ecrit-il dans un champ de l'ecran du jeu ouvert (le nom a l'enclume, la recherche creative) ?
    pub(crate) fn window_typing(&self) -> bool {
        self.window == shared::proto::WindowKind::Anvil || (self.window == shared::proto::WindowKind::Inventory && self.mode == shared::rules::CREATIVE && self.creative_tab == shared::creatif::SEARCH)
    }

    /// Les touches enfoncees, les evenements en file et les ticks, pour les extensions ; la souris et le texte pour
    /// leurs fenetres ; puis ce qu'elles ont ecrit dans le chat et demande au serveur.
    pub(crate) fn run_extensions(&mut self, keys: &[String], p: &Pointer) {
        if self.joined {
            self.ext_watch();
            let mut rt = self.ext.borrow_mut();
            rt.sync(&self.opts);
            // La molette d'une extension eteinte lui est reprise.
            let ids: Vec<String> = rt.running.iter().map(|r| r.id.clone()).collect();
            rt.io.wheel.borrow_mut().retain(|x| ids.contains(x));
            let _lent = Lend::new(self);
            for r in &rt.running {
                let k = r.scale.get().max(1e-3);
                r.state.borrow_mut().mouse = (p.mouse.0 / k, p.mouse.1 / k);
            }
            rt.io.buttons.set(p.held);
            rt.io.in_game.set(p.in_game);
            let open = rt.open_screens();
            if open.is_empty() {
                for k in keys {
                    rt.emit("key", &[Val::Str(k.clone())]);
                }
            } else {
                // Une fenetre d'extension ouverte : le clavier et la souris ne vont qu'a elle.
                let only = Some(open.as_slice());
                for k in keys {
                    rt.emit_to(only, "key", &[Val::Str(k.clone())]);
                }
                let k = rt.running.iter().find(|r| open.contains(&r.id)).map_or(1.0, |r| r.scale.get().max(1e-3));
                let (x, y) = (Val::Num((p.mouse.0 / k) as f64), Val::Num((p.mouse.1 / k) as f64));
                if let Some(b) = p.click {
                    rt.emit_to(only, "click", &[x.clone(), y.clone(), Val::Num(b as f64)]);
                }
                for b in 0..2 {
                    if rt.held[b] && !p.held[b] {
                        rt.emit_to(only, "release", &[x.clone(), y.clone(), Val::Num(b as f64)]);
                    }
                }
                if p.wheel != 0.0 {
                    rt.emit_to(only, "wheel", &[Val::Num(p.wheel as f64)]);
                }
                if !p.text.is_empty() {
                    rt.emit_to(only, "text", &[Val::Str(p.text.clone())]);
                }
            }
            rt.held = p.held;
            // C12 : les touches des extensions (leurs reglages « touche ») : enfoncee (« action »), lachee (« action-up »).
            let before = rt.io.down.replace(p.down.clone());
            let mut acts: Vec<(String, &'static str, String)> = Vec::new();
            // La fenetre d'une extension ouverte garde le clavier : les touches des autres ne partent pas.
            let open = rt.open_screens();
            for r in rt.running.iter().filter(|r| open.is_empty() || open.contains(&r.id)) {
                for prm in params(&r.id).into_iter().filter(|q| matches!(q.kind, Knob::Key { .. })) {
                    let Some(name) = key_at(param(&self.opts, &r.id, &prm.key)).map(|k| format!("{k:?}")) else { continue };
                    let (was, is) = (before.contains(&name), p.down.contains(&name));
                    if is && !was {
                        acts.push((r.id.clone(), "action", prm.key.clone()));
                    } else if was && !is {
                        acts.push((r.id.clone(), "action-up", prm.key.clone()));
                    }
                }
            }
            for (to, event, key) in acts {
                rt.emit_to(Some(std::slice::from_ref(&to)), event, &[Val::Str(key)]);
            }
            if p.game_wheel != 0.0 {
                rt.emit("scroll", &[Val::Num(p.game_wheel as f64)]);
            }
            // La memoire des extensions s'ecrit sur le disque toutes les trois secondes au plus.
            if rt.saved_at > self.clock || self.clock - rt.saved_at >= 3.0 {
                rt.saved_at = self.clock;
                rt.io.stores.borrow_mut().save_all();
            }
            for (name, args) in std::mem::take(&mut rt.queued) {
                rt.emit(name, &args);
            }
            // Vingt ticks par seconde ; apres une longue pause (chargement), on reprend sans rattraper.
            if rt.tick_clock > self.clock || self.clock - rt.tick_clock > 1.0 {
                rt.tick_clock = self.clock;
            }
            while self.clock - rt.tick_clock >= 0.05 {
                rt.tick_clock += 0.05;
                rt.emit("tick", &[]);
            }
            let lines: Vec<String> = rt.running.iter().flat_map(|r| std::mem::take(&mut r.state.borrow_mut().chat)).collect();
            rt.chat.extend(lines);
            // L'emaki et le carnet demandes : une fois par seconde au plus chacun.
            let asks = rt.io.asks.replace(0);
            let mut send = [false; 2];
            for (i, sent) in send.iter_mut().enumerate() {
                if asks & (1 << i) != 0 && (self.clock - rt.asked[i] >= 1.0 || self.clock < rt.asked[i]) {
                    rt.asked[i] = self.clock;
                    *sent = true;
                }
            }
            drop(_lent);
            drop(rt);
            if send[0] {
                self.ask_emaki();
            }
            if send[1] {
                self.ask_stats();
            }
        }
        let lines = std::mem::take(&mut self.ext.borrow_mut().chat);
        for line in lines {
            self.chat.push(line, shared::proto::chat::INFO);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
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
    pub(crate) fn at_root() {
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
        assert_eq!(
            ids,
            [
                "boussole", "mini-carte", "images-ping", "vision-nocturne", "equipement", "visee", "effets", "objets-ramasses", "inventaire", "vie-armure", "monture", "recharge", "viseur", "noms-contrees", "ecran-infos",
                "faim-detaillee", "barre-armure-detaillee", "objet-tenu", "objets-nouveaux", "usure-chiffres", "enchantements-expliques", "fiche-outil", "comparer-equipement", "contenu-boites", "recettes", "exploits", "statistiques",
                "carte-du-monde", "barres-de-vie", "etat-creatures", "monstres-du-sommeil", "objets-disparaissent", "plans", "surcouches", "compteur-totems", "zoom", "troisieme-personne", "camera-libre",
                "souris-inventaire", "tri-inventaire", "artisanat-rapide", "commerce-rapide", "objets-verrouilles", "marcher-inventaire", "frapper-a-travers", "pose-bedrock", "outils-construction", "ouvrir-a-travers", "touches-commandes", "vol-elytre", "tetes-chat", "chat-ameliore", "outils-chat", "plans-imprimante", "peche-automatique", "cristaux-instantanes"
            ]
        );
        let st = Settings::default();
        // Les cinq premieres et la visee sont allumees, sauf la vision nocturne ; les autres de la vague 1 attendent
        // qu'on les allume. Toutes ont des reglages.
        assert!(on(&st, "boussole") && on(&st, "visee") && !on(&st, NIGHT) && !on(&st, "ecran-infos") && on(&st, "une-extension-installee"));
        // Toutes ont des reglages (la taille au moins), sauf la vision nocturne ; celles de la vague 2 sont eteintes.
        let bare = [NIGHT, "comparer-equipement", "statistiques", "frapper-a-travers", "tetes-chat"];
        assert!(builtins().iter().all(|b| b.params.len() >= 2 || bare.contains(&b.id.as_str())));
        assert!(["recettes", "exploits", "faim-detaillee"].iter().all(|id| !on(&st, id)));
        // Celles des vagues suivantes attendent aussi qu'on les allume ; la camera libre triche.
        assert!(["carte-du-monde", "barres-de-vie", "etat-creatures", "monstres-du-sommeil", "objets-disparaissent", "plans", "surcouches", "compteur-totems", "zoom", "troisieme-personne", "camera-libre"].iter().all(|id| !on(&st, id)));
        assert!(["souris-inventaire", "tri-inventaire", "artisanat-rapide", "commerce-rapide", "objets-verrouilles", "marcher-inventaire", "frapper-a-travers", "pose-bedrock", "outils-construction", "ouvrir-a-travers", "touches-commandes", "vol-elytre", "tetes-chat", "chat-ameliore", "outils-chat", "plans-imprimante", "peche-automatique", "cristaux-instantanes"].iter().all(|id| !on(&st, id)));
        let cheats = ["camera-libre", "plans-imprimante", "peche-automatique", "cristaux-instantanes"];
        assert!(builtins().iter().all(|b| b.cheat == cheats.contains(&b.id.as_str())));
        // Vague 5 : celles qui agissent le disent, les triches aussi ; les autres n'agissent pas.
        let readers = ["tetes-chat", "chat-ameliore", "outils-chat"];
        for b in builtins() {
            let wave5 = ["souris-inventaire", "tri-inventaire", "artisanat-rapide", "commerce-rapide", "objets-verrouilles", "marcher-inventaire", "frapper-a-travers", "pose-bedrock", "outils-construction", "ouvrir-a-travers", "touches-commandes", "vol-elytre", "tetes-chat", "chat-ameliore", "outils-chat", "plans-imprimante", "peche-automatique", "cristaux-instantanes"].contains(&b.id.as_str());
            assert_eq!(b.actions, wave5 && !readers.contains(&b.id.as_str()), "{} : \"actions\"", b.id);
        }
        // Chacune se charge, passe une image et recoit chaque evenement sans partie (rien a lire du jeu) sans erreur.
        let events: [(&str, Vec<Val>); 26] = [
            ("tick", vec![]),
            ("pickup", vec![Val::Str("riz".into()), Val::Str("Riz".into()), Val::Num(3.0), Val::Num(300.0)]),
            ("hurt", vec![Val::Num(2.0), Val::Num(18.0)]),
            ("hit", vec![Val::Str("hostile".into()), Val::Num(7.0), Val::Str("oni".into()), Val::Str("oni".into()), Val::Num(0.0), Val::Num(64.0), Val::Num(0.0), Val::Num(12.0), Val::Num(20.0)]),
            ("death", vec![Val::Str("Aiko tombe de trop haut".into())]),
            ("exploit", vec![Val::Str("histoire/racine".into()), Val::Str("Le jeu".into())]),
            ("biome", vec![Val::Str("Plaine".into()), Val::Num(0.0)]),
            ("screen", vec![Val::Str("chest".into())]),
            ("totem", vec![]),
            ("bite", vec![]),
            ("key", vec![Val::Str("KeyK".into())]),
            ("key", vec![Val::Str("KeyJ".into())]),
            ("key", vec![Val::Str("KeyR".into())]),
            ("tooltip", vec![Val::Str("survol".into())]),
            ("over", vec![]),
            ("click", vec![Val::Num(320.0), Val::Num(180.0), Val::Num(0.0)]),
            ("release", vec![Val::Num(320.0), Val::Num(180.0), Val::Num(0.0)]),
            ("wheel", vec![Val::Num(-1.0)]),
            ("text", vec![Val::Str("riz".into())]),
            ("key", vec![Val::Str("Backspace".into())]),
            ("close", vec![]),
            ("action", vec![Val::Str("touche".into())]),
            ("action-up", vec![Val::Str("touche".into())]),
            ("scroll", vec![Val::Num(1.0)]),
            ("info", vec![Val::Str("Impossible de dormir".into())]),
            ("chat", vec![Val::Str("<Aiko> bonjour".into()), Val::Num(0.0)]),
        ];
        for b in builtins() {
            let state = Rc::new(RefCell::new(State::default()));
            let next = Rc::new(RefCell::new(Layout::default()));
            let bytes = program_of(&b).unwrap_or_else(|| panic!("{} : extension.wasm absent", b.id));
            let mut script = Script::wasm(&bytes, api(&b.id, &state, &Rc::new(Cell::new(1.0)), &next, &Rc::default()), Side::Extension).unwrap();
            state.borrow_mut().screen = (640.0, 360.0);
            for (name, args) in &events {
                let mut a = vec![Val::Str((*name).into()), Val::Nil, Val::Nil];
                a.extend(args.iter().cloned());
                script.handle(kind::EVENT, &a, 500).unwrap_or_else(|e| panic!("{} ({name}) : {e}", b.id));
            }
            script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap_or_else(|e| panic!("{} : {e}", b.id));
            // Les fenetres : leur touche les ouvre (et la souris se libere), puis elles se dessinent.
            if let Some(key) = [("recettes", "KeyR"), ("exploits", "KeyJ"), ("statistiques", "KeyK")].iter().find(|w| w.0 == b.id).map(|w| w.1) {
                state.borrow_mut().screen_open = false;
                state.borrow_mut().draws.clear();
                script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str(key.into())], 500).unwrap();
                assert!(state.borrow().screen_open, "{} : sa touche n'ouvre pas sa fenetre", b.id);
                script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap();
                assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { .. })), "{} : fenetre vide", b.id);
                script.handle(kind::EVENT, &[Val::Str("wheel".into()), Val::Nil, Val::Nil, Val::Num(-1.0)], 500).unwrap();
                script.handle(kind::EVENT, &[Val::Str("click".into()), Val::Nil, Val::Nil, Val::Num(320.0), Val::Num(180.0), Val::Num(0.0)], 500).unwrap();
            }
            // Hors partie, le mode de jeu se lit 0 (survie) : la vie au-dela de 20 prend la place des coeurs.
            if b.id == "vie-armure" {
                assert_eq!(next.borrow().hide, hide::HEALTH | hide::ARMOR);
            }
            // Le nom d'une contree s'ecrit en grand apres l'evenement « biome ».
            if b.id == "noms-contrees" {
                assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { size, .. } if *size > 2.0)));
            }
        }
    }

    #[test]
    fn elements_du_hud() {
        assert_eq!(hide::by_name("viseur"), Some(hide::CROSSHAIR));
        assert_eq!(hide::by_name("f3"), Some(hide::DEBUG));
        assert_eq!(hide::by_name("inconnu"), None);
        // Un element inconnu est une erreur ; un connu se range dans la mise en page de l'image.
        let state = Rc::new(RefCell::new(State::default()));
        let next = Rc::new(RefCell::new(Layout::default()));
        let f = api("essai", &state, &Rc::new(Cell::new(2.0)), &next, &Rc::default());
        assert!(f(eop::HIDE, &[Val::Str("rien".into())]).is_err());
        f(eop::HIDE, &[Val::Str("faim".into())]).unwrap();
        f(eop::RESERVE, &[Val::Str("haut".into()), Val::Num(24.0)]).unwrap();
        assert_eq!(next.borrow().hide, hide::FOOD);
        // La place prise se relit en points (l'echelle 2 la double a l'ecran).
        let taken = f(eop::LAYOUT, &[]).unwrap();
        assert_eq!(taken[0], Val::Num(24.0));
        // Hors partie, ce qui se lit du jeu ne rend rien, sans erreur.
        assert_eq!(f(eop::TARGET, &[]).unwrap(), vec![Val::Nil]);
        assert!(f(eop::SLOT, &[Val::Num(40.0)]).is_err() || f(eop::SLOT, &[Val::Num(40.0)]).unwrap() == vec![Val::Nil]);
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
        let mut script = Script::wasm(TEMPLATE_WASM, api("essai", &state, &Rc::new(Cell::new(1.0)), &next, &Rc::default()), Side::Extension).unwrap();
        state.borrow_mut().screen = (480.0, 270.0);
        script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap();
        assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { .. })));
        script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str("KeyK".into())], 500).unwrap();
        assert!(!state.borrow().chat.is_empty());
    }

    #[test]
    fn info_bulles_et_demandes() {
        // Une ligne d'info-bulle ne s'ajoute que pendant l'evenement « tooltip », et le nombre en est borne.
        let state = Rc::new(RefCell::new(State::default()));
        let next = Rc::new(RefCell::new(Layout::default()));
        let io: Rc<Io> = Rc::default();
        let f = api("essai", &state, &Rc::new(Cell::new(1.0)), &next, &io);
        assert!(f(eop::TIP, &[Val::Str("hors bulle".into())]).is_err());
        assert!(io.tips.borrow().is_empty());
        io.tipping.set(true);
        for k in 0..40 {
            f(eop::TIP, &[Val::Str(format!("ligne {k}"))]).unwrap();
        }
        assert_eq!(io.tips.borrow().len(), MAX_TIPS);
        // Les demandes au serveur se notent ; une demande inconnue est une erreur.
        f(eop::ASK, &[Val::Str("exploits".into())]).unwrap();
        f(eop::ASK, &[Val::Str("statistiques".into())]).unwrap();
        assert!(f(eop::ASK, &[Val::Str("autre".into())]).is_err());
        assert_eq!(io.asks.get(), 3);
        // `Above` marque ou commencent les dessins qui passent par-dessus le HUD du jeu.
        f(op::C_RECT, &[Val::Num(0.0), Val::Num(0.0), Val::Num(4.0), Val::Num(4.0), Val::Num(1.0), Val::Num(1.0), Val::Num(1.0), Val::Num(1.0)]).unwrap();
        f(eop::ABOVE, &[]).unwrap();
        assert_eq!(state.borrow().above, Some(1));
        // Les boutons de la souris se lisent tels que le jeu les a vus.
        io.buttons.set([true, false]);
        assert_eq!(f(eop::BUTTONS, &[]).unwrap(), vec![Val::Bool(true), Val::Bool(false)]);
        // Hors partie, la fiche d'un objet, ses recettes, l'emaki et le carnet ne rendent rien, sans erreur.
        for op in [eop::ITEM, eop::HOVER, eop::EXPLOITS, eop::STATS, eop::TRADES] {
            let v = f(op, &[Val::Str("main".into())]).unwrap();
            assert!(v.is_empty() || v == vec![Val::Nil], "{op} : {v:?}");
        }
    }

    #[test]
    fn extension_en_rust() {
        // Le modele en Rust fait la meme chose que celui en Go, par le meme jeu de fonctions.
        let wasm = include_bytes!("../../modeles/extension-rust/extension.wasm");
        let state = Rc::new(RefCell::new(State::default()));
        let next = Rc::new(RefCell::new(Layout::default()));
        let mut script = Script::wasm(wasm, api("essai", &state, &Rc::new(Cell::new(1.0)), &next, &Rc::default()), Side::Extension).unwrap();
        state.borrow_mut().screen = (480.0, 270.0);
        script.handle(kind::EVENT, &[Val::Str("hud".into()), Val::Nil, Val::Nil], 500).unwrap();
        assert!(state.borrow().draws.iter().any(|d| matches!(d, Draw::Text { .. })));
        script.handle(kind::EVENT, &[Val::Str("key".into()), Val::Nil, Val::Nil, Val::Str("KeyK".into())], 500).unwrap();
        assert!(state.borrow().chat.iter().any(|l| l.contains("points de vie")), "{:?}", state.borrow().chat);
    }
}
