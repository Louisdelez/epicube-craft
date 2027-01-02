//! Mods : le paquet d'un mod (ou d'un plugin), le registre des blocs qu'ils ajoutent.
//!
//! Un mod est une archive zip (ou, pendant qu'on l'ecrit, un dossier) qui contient :
//!   mod.json      son identite : id, nom, version, description, auteur, dependances
//!   mod.wasm      ce qu'il fait, dans le monde et a l'ecran du joueur (un mod Go : les deux cotes en un fichier)
//!   serveur.wasm, client.wasm   ou chaque cote a part (un mod Rust)
//!   textures/     les images PNG de ses blocs
//! Le serveur d'une partie envoie ses mods aux joueurs qui ne les ont pas : rien a installer a la main.
//!
//! Un plugin a la meme forme, avec `plugin.json` et `plugin.wasm` : il ne tourne que sur le serveur
//! (dossier `plugins`), n'ajoute pas de contenu et n'est jamais envoye aux joueurs.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use crate::util::TableRapide;

/// Dossier des mods installes, a cote du jeu ou du serveur.
pub const DIR: &str = "mods";
/// Mods recus des serveurs rejoints, ranges sous leur empreinte.
pub const CACHE: &str = "mods/cache";
/// Dossier des plugins d'un serveur : ils ne tournent que la, et ne partent jamais chez les joueurs.
pub const PLUGINS: &str = "plugins";
/// Reglages des plugins modifiables par l'administrateur : `plugins/config/<id>.json`.
pub const PLUGIN_CONFIG: &str = "plugins/config";
/// Taille maximale d'un mod, et de ce qu'il contient une fois decompresse.
pub const MAX_SIZE: usize = 1 << 30;
/// Une archive piegee ne remplit pas la memoire.
const MAX_UNPACKED: u64 = 4 << 30;
/// Taille d'un morceau de mod envoye sur la connexion du jeu.
pub const PART: usize = 128 << 10;
/// L'ancienne place des blocs de mods, de FIRST_BLOCK a LAST_BLOCK : les mondes qui s'en servent la gardent, et elle
/// sert encore en premier.
pub const FIRST_BLOCK: crate::blocks::B = 160;
pub const LAST_BLOCK: crate::blocks::B = 255;
/// Les blocs de mods suivants, sans fin ecrite : a partir d'ici.
pub const MORE_BLOCKS: crate::blocks::B = crate::registre::LIBRE;
/// Les objets de mods suivants : a partir d'ici (un bloc et un objet n'ont jamais le meme numero).
pub const MORE_ITEMS: crate::items::Id = crate::registre::BLOCS_END;

/// Vrai si `b` est un bloc decrit par ses donnees (`BlockDef`) : celui d'un mod, ou d'un pays ajoute par la partie. Les
/// blocs des pays du jeu ont leurs tables (`apport`).
#[inline]
pub fn is_mod_block(b: crate::blocks::B) -> bool {
    (FIRST_BLOCK..=LAST_BLOCK).contains(&b) || b >= crate::blocks::ORIGINE_END && !crate::apport::est_bloc(b) && !crate::apport::est_objet(b)
}

/// Vrai si `id` peut etre un objet decrit par ses donnees (`ItemDef`) : celui d'un pays ou d'un mod.
#[inline]
pub fn is_mod_item(id: crate::items::Id) -> bool {
    (FIRST_ITEM..FIRST_ITEM + ITEMS).contains(&id) || id >= crate::blocks::ORIGINE_END && !crate::apport::est_objet(id) && !crate::apport::est_bloc(id)
}
/// Tuiles reservees aux textures des mods : elles occupent un second carre, sous l'atlas du jeu.
pub const FIRST_TILE: crate::blocks::Tile = 1024;
pub const TILES: crate::blocks::Tile = 704;
/// Les tuiles suivantes, autant qu'on veut : a partir d'ici.
pub const MORE_TILES: crate::blocks::Tile = crate::registre::LIBRE;

/// La tuile de la `k`-ieme texture des mods de la partie.
pub fn tile_at(k: usize) -> crate::blocks::Tile {
    if k < TILES as usize { FIRST_TILE + k as crate::blocks::Tile } else { MORE_TILES + (k as crate::blocks::Tile - TILES) }
}

/// Le rang de cette tuile parmi les textures des mods, si c'en est une.
pub fn tile_rank(t: crate::blocks::Tile) -> Option<usize> {
    match t {
        t if t >= MORE_TILES => Some((t - MORE_TILES + TILES) as usize),
        t if (FIRST_TILE..FIRST_TILE + TILES).contains(&t) => Some((t - FIRST_TILE) as usize),
        _ => None,
    }
}
/// Longueur maximale du nom et du contenu d'un message entre le script serveur et le script client.
pub const MSG_NAME: usize = 64;
pub const MSG_DATA: usize = 16 << 10;

pub type Hash = [u8; 32];

pub fn hash_of(data: &[u8]) -> Hash {
    Sha256::digest(data).into()
}

/// L'empreinte de ces octets, en lettres, assez longue pour qu'aucune autre ne la porte.
pub fn empreinte_de(data: &[u8]) -> String {
    hex(&hash_of(data))[..32].to_string()
}

pub fn hex(h: &Hash) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Identite d'un mod, lue dans son fichier mod.json.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    #[serde(alias = "nom")]
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, alias = "auteur")]
    pub author: String,
    /// Le mod est un mode de jeu : il se choisit a l'ecran « Heberger une partie ».
    #[serde(default)]
    pub mode: Option<ModeDef>,
    /// Ce que l'hote regle avant d'ouvrir la partie (la page « Reglages de la partie », sous la roue dentee de l'ecran
    /// Jouer). Le programme les lit par `server.Setting(cle)` (Go) ou `store::reglage` (Rust).
    #[serde(default, alias = "reglages", skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<Setting>,
    /// Les mods (ou plugins) dont il a besoin, avec leur version minimale (« * » : n'importe laquelle). Ils sont
    /// charges avant lui ; s'il en manque un, il n'est pas charge. S'ecrit `{"rubis": ">=1.2"}` ou `["rubis"]`.
    #[serde(default, alias = "dependances", with = "deps", skip_serializing_if = "BTreeMap::is_empty")]
    pub depends: BTreeMap<String, String>,
}

/// Les dependances ecrites comme on veut : un objet `{"id": "version"}` ou une liste `["id"]`.
mod deps {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer>(v: &BTreeMap<String, String>, s: S) -> Result<S::Ok, S::Error> {
        v.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
        Ok(match serde_json::Value::deserialize(d)? {
            serde_json::Value::Array(list) => list.iter().filter_map(|v| v.as_str()).map(|id| (id.to_string(), "*".to_string())).collect(),
            serde_json::Value::Object(map) => map.into_iter().map(|(k, v)| (k, v.as_str().unwrap_or("*").to_string())).collect(),
            _ => BTreeMap::new(),
        })
    }
}

/// Compare deux versions ecrites « 1.2.3 » (les parties absentes valent 0, le texte apres un tiret est ignore).
pub fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let parts = |v: &str| -> Vec<u64> { v.trim().trim_start_matches('v').split(['-', '+']).next().unwrap_or("").split('.').map(|p| p.trim().parse().unwrap_or(0)).collect() };
    let (pa, pb) = (parts(a), parts(b));
    (0..pa.len().max(pb.len())).map(|i| pa.get(i).unwrap_or(&0).cmp(pb.get(i).unwrap_or(&0))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
}

/// Vrai si `version` repond a l'exigence `want` : « * », « 1.2 » ou « >=1.2 » (au moins), « =1.2 » (exactement),
/// « <2 » (avant).
pub fn version_ok(version: &str, want: &str) -> bool {
    use std::cmp::Ordering::*;
    let want = want.trim();
    if want.is_empty() || want == "*" {
        return true;
    }
    let c = |w: &str| version_cmp(version, w);
    if let Some(w) = want.strip_prefix(">=") {
        c(w) != Less
    } else if let Some(w) = want.strip_prefix("<=") {
        c(w) != Greater
    } else if let Some(w) = want.strip_prefix('>') {
        c(w) == Greater
    } else if let Some(w) = want.strip_prefix('<') {
        c(w) == Less
    } else if let Some(w) = want.strip_prefix('=') {
        c(w) == Equal
    } else {
        c(want) != Less
    }
}

/// Un reglage d'un mod : un interrupteur, un nombre, un choix ou un texte.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Setting {
    /// La cle sous laquelle le script le lit (minuscules, chiffres, `_`).
    #[serde(alias = "cle")]
    pub key: String,
    #[serde(alias = "nom")]
    pub name: String,
    /// Ce qu'il change, en une phrase.
    #[serde(default, alias = "description")]
    pub about: String,
    /// « interrupteur », « nombre », « choix » ou « texte ».
    #[serde(default, rename = "type")]
    pub kind: String,
    /// La valeur par defaut : vrai ou faux, un nombre, l'un des choix, un texte.
    #[serde(default, alias = "defaut", with = "loose")]
    pub default: String,
    #[serde(default)]
    pub min: Option<i64>,
    #[serde(default)]
    pub max: Option<i64>,
    /// Le pas des boutons - et +.
    #[serde(default, alias = "pas")]
    pub step: Option<i64>,
    /// L'unite affichee apres un nombre (« s », « blocs »).
    #[serde(default, alias = "unite")]
    pub unit: String,
    #[serde(default, alias = "choix")]
    pub choices: Vec<String>,
}

/// Un reglage se lit dans le store du mod sous cette cle.
pub const SETTING_PREFIX: &str = "reglage.";

impl Setting {
    pub fn is_switch(&self) -> bool {
        matches!(self.kind.as_str(), "interrupteur" | "switch" | "bool") || (self.kind.is_empty() && matches!(self.default.as_str(), "oui" | "non"))
    }

    pub fn is_number(&self) -> bool {
        matches!(self.kind.as_str(), "nombre" | "number" | "int") || (self.kind.is_empty() && self.default.parse::<i64>().is_ok())
    }

    pub fn is_choice(&self) -> bool {
        matches!(self.kind.as_str(), "choix" | "choice") || (self.kind.is_empty() && !self.choices.is_empty())
    }

    /// Une valeur remise dans les bornes du reglage (un interrupteur vaut « oui » ou « non »).
    pub fn clean(&self, v: &str) -> String {
        if self.is_switch() {
            return if matches!(v, "oui" | "1" | "true" | "vrai") { "oui" } else { "non" }.into();
        }
        if self.is_number() {
            let n = v.trim().parse::<i64>().or_else(|_| self.default.parse::<i64>()).unwrap_or(0);
            return n.clamp(self.min.unwrap_or(i64::MIN), self.max.unwrap_or(i64::MAX)).to_string();
        }
        if self.is_choice() && !self.choices.iter().any(|c| c == v) {
            return self.choices.first().cloned().unwrap_or_default();
        }
        v.chars().take(200).collect()
    }
}

/// Les valeurs par defaut ecrites en JSON comme on veut : `true`, `20`, `"normal"`.
mod loose {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &str, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(v)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        Ok(match serde_json::Value::deserialize(d)? {
            serde_json::Value::Bool(b) => if b { "oui" } else { "non" }.into(),
            serde_json::Value::Number(n) => n.as_i64().map_or_else(|| n.to_string(), |i| i.to_string()),
            serde_json::Value::String(s) => s,
            _ => String::new(),
        })
    }
}

/// Un mode de jeu apporte par un mod (UHC, Bed Wars...).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModeDef {
    #[serde(alias = "nom")]
    pub name: String,
    /// Ce qu'on y fait, en une phrase.
    #[serde(default, alias = "description")]
    pub about: String,
    /// Etiquettes sous lesquelles les parties de ce mode se trouvent dans l'annuaire.
    #[serde(default, alias = "etiquettes")]
    pub tags: Vec<String>,
    /// Places par defaut.
    #[serde(default, alias = "joueurs")]
    pub players: u16,
    /// Le monde est garde d'une partie a l'autre (un monde de survie) ; sinon chaque partie en cree un neuf.
    #[serde(default, alias = "monde_garde")]
    pub keep_world: bool,
    /// Mode de jeu donne aux joueurs : « survie », « creatif », « aventure » ou « spectateur ».
    #[serde(default, alias = "jeu")]
    pub game: String,
}

/// Un identifiant de mod : minuscules, chiffres, tirets, de 2 a 32 caracteres.
pub fn valid_id(id: &str) -> bool {
    (2..=32).contains(&id.len()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

impl Manifest {
    fn parse(text: &str, file: &str) -> Result<Manifest, String> {
        let mut m: Manifest = serde_json::from_str(text).map_err(|e| format!("{file} illisible : {e}"))?;
        if !valid_id(&m.id) {
            return Err(format!("identifiant invalide « {} » (minuscules, chiffres, tirets, 2 à 32 caractères)", m.id));
        }
        m.depends.retain(|id, _| valid_id(id));
        let trim = |s: &str, n: usize| s.trim().chars().filter(|c| !c.is_control()).take(n).collect::<String>();
        m.name = trim(&m.name, 48);
        m.version = trim(&m.version, 24);
        m.description = trim(&m.description, 200);
        m.author = trim(&m.author, 48);
        if m.name.is_empty() || m.version.is_empty() {
            return Err(format!("{file} : « name » et « version » sont obligatoires"));
        }
        Ok(m)
    }
}

/// Un mod charge en memoire : son archive telle qu'on l'echange, et ses fichiers.
#[derive(Clone)]
pub struct Pack {
    pub manifest: Manifest,
    pub hash: Hash,
    /// L'archive zip, telle qu'elle est envoyee aux joueurs.
    pub bytes: Vec<u8>,
    /// Un plugin (`plugin.json`) : il ne tourne que sur le serveur et ne part jamais chez les joueurs.
    pub plugin: bool,
    files: BTreeMap<String, Vec<u8>>,
}

impl Pack {
    /// Lit une archive zip. Les fichiers peuvent etre a la racine ou dans un dossier unique.
    pub fn from_zip(bytes: Vec<u8>) -> Result<Pack, String> {
        if bytes.len() > MAX_SIZE {
            return Err(format!("mod trop gros ({} Mo au plus)", MAX_SIZE >> 20));
        }
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes[..])).map_err(|e| format!("archive illisible : {e}"))?;
        let mut files = BTreeMap::new();
        let mut total = 0u64;
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).map_err(|e| format!("archive illisible : {e}"))?;
            if f.is_dir() {
                continue;
            }
            let name = f.name().replace('\\', "/");
            // Fichiers caches et residus de macOS : ignores.
            if name.split('/').any(|part| part.starts_with('.') || part == "__MACOSX") {
                continue;
            }
            total += f.size();
            if total > MAX_UNPACKED {
                return Err("le contenu du mod est trop gros".into());
            }
            let mut data = Vec::new();
            (&mut f).take(MAX_UNPACKED).read_to_end(&mut data).map_err(|e| format!("archive illisible : {e}"))?;
            files.insert(name, data);
        }
        // mod.json (ou plugin.json) fixe la racine : on retire le dossier qui l'entoure, s'il y en a un.
        let found = |name: &'static str| files.keys().filter(|k| *k == name || k.ends_with(&format!("/{name}"))).min_by_key(|k| k.len()).map(|k| (k[..k.len() - name.len()].to_string(), name));
        let (root, file) = found("mod.json").or_else(|| found("plugin.json")).ok_or("mod.json (ou plugin.json) absent de l'archive")?;
        let files: BTreeMap<String, Vec<u8>> = files.into_iter().filter_map(|(k, v)| k.strip_prefix(&root).map(|k| (k.to_string(), v))).collect();
        let text = std::str::from_utf8(&files[file]).map_err(|_| format!("{file} n'est pas du texte"))?;
        let manifest = Manifest::parse(text, file)?;
        Ok(Pack { manifest, hash: hash_of(&bytes), bytes, plugin: file == "plugin.json", files })
    }

    /// Fabrique l'archive d'un mod a partir de son dossier. Le meme dossier donne toujours la meme archive.
    pub fn from_dir(dir: &Path) -> Result<Pack, String> {
        let mut files = BTreeMap::new();
        collect(dir, "", &mut files).map_err(|e| format!("{} : {e}", dir.display()))?;
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(zip::DateTime::default());
        for (name, data) in &files {
            w.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
            w.write_all(data).map_err(|e| e.to_string())?;
        }
        Pack::from_zip(w.finish().map_err(|e| e.to_string())?.into_inner())
    }

    pub fn file(&self, name: &str) -> Option<&[u8]> {
        self.files.get(name).map(|v| v.as_slice())
    }

    /// Noms des fichiers du mod.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(|k| k.as_str())
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.file(name).and_then(|d| std::str::from_utf8(d).ok())
    }

    pub fn info(&self) -> Info {
        let m = &self.manifest;
        Info { id: m.id.clone(), name: m.name.clone(), version: m.version.clone(), hash: self.hash, size: self.bytes.len() as u32 }
    }
}

/// Dossiers d'un mod qui partent dans son archive ; le reste (sources, compilation) reste chez son createur.
const FOLDERS: [&str; 6] = ["textures", "sons", "musiques", "modeles", "noms", "donnees"];
/// Fichiers de la racine d'un mod qui partent dans son archive.
const ROOT_FILES: [&str; 4] = [".json", ".wasm", ".png", ".txt"];

fn collect(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            if !prefix.is_empty() || FOLDERS.contains(&name.as_str()) {
                collect(&path, &format!("{prefix}{name}/"), out)?;
            }
        } else if !prefix.is_empty() || ROOT_FILES.iter().any(|ext| name.ends_with(ext)) {
            out.insert(format!("{prefix}{name}"), std::fs::read(&path)?);
        }
    }
    Ok(())
}

/// Charge tous les mods d'un dossier : les archives .zip et les dossiers qui contiennent un mod.json (ou un
/// plugin.json). Renvoie les mods, dans l'ordre de leur identifiant, et les problemes rencontres.
pub fn load_dir(dir: &Path) -> (Vec<Pack>, Vec<String>) {
    let (mut packs, mut problems): (Vec<Pack>, Vec<String>) = (Vec::new(), Vec::new());
    let Ok(entries) = std::fs::read_dir(dir) else { return (packs, problems) };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let pack = if path.is_dir() && (path.join("mod.json").exists() || path.join("plugin.json").exists()) {
            Pack::from_dir(&path)
        } else if path.is_file() && name.ends_with(".zip") {
            std::fs::read(&path).map_err(|e| e.to_string()).and_then(Pack::from_zip)
        } else {
            continue;
        };
        match pack {
            Ok(p) if packs.iter().any(|q| q.manifest.id == p.manifest.id) => problems.push(format!("{name} : le mod « {} » est présent deux fois", p.manifest.id)),
            Ok(p) => packs.push(p),
            Err(e) => problems.push(format!("{name} : {e}")),
        }
    }
    packs.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    (packs, problems)
}

/// Les mods d'un dossier (`mods`), sans les plugins egares la : ceux-la sont signales.
pub fn load_mods(dir: &Path) -> (Vec<Pack>, Vec<String>) {
    let (packs, mut problems) = load_dir(dir);
    let (plugins, mods): (Vec<Pack>, Vec<Pack>) = packs.into_iter().partition(|p| p.plugin);
    problems.extend(plugins.iter().map(|p| format!("« {} » est un plugin : il se range dans le dossier {PLUGINS} du serveur, pas dans {}", p.manifest.id, dir.display())));
    (mods, problems)
}

/// Les plugins d'un dossier (`plugins`) ; un mod depose la par erreur est signale.
pub fn load_plugins(dir: &Path) -> (Vec<Pack>, Vec<String>) {
    let (packs, mut problems) = load_dir(dir);
    let (plugins, mods): (Vec<Pack>, Vec<Pack>) = packs.into_iter().partition(|p| p.plugin);
    problems.extend(mods.iter().map(|p| format!("« {} » est un mod (mod.json) : il se range dans le dossier {DIR}, pas dans {}", p.manifest.id, dir.display())));
    (plugins, problems)
}

/// Range les mods pour que chacun passe apres ceux dont il depend (a egalite, par identifiant), et retire ceux dont
/// une dependance manque, est trop ancienne, ou tourne en rond. `others` : ce qui est deja charge (les mods, pour des
/// plugins qui en dependent), avec leur version.
pub fn order(packs: Vec<Pack>, others: &[(String, String)]) -> (Vec<Pack>, Vec<String>) {
    let mut problems = Vec::new();
    let mut left: Vec<Pack> = packs;
    left.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    // D'abord, ceux a qui il manque quelque chose : on les retire, puis ceux qui dependaient d'eux, et ainsi de suite.
    loop {
        let known: Vec<(String, String)> = others.iter().cloned().chain(left.iter().map(|p| (p.manifest.id.clone(), p.manifest.version.clone()))).collect();
        let bad = left.iter().position(|p| {
            p.manifest.depends.iter().any(|(id, want)| match known.iter().find(|(k, _)| k == id) {
                Some((_, v)) => !version_ok(v, want),
                None => true,
            })
        });
        let Some(i) = bad else { break };
        let p = left.remove(i);
        let why: Vec<String> = p
            .manifest
            .depends
            .iter()
            .filter_map(|(id, want)| match known.iter().find(|(k, _)| k == id) {
                Some((_, v)) if version_ok(v, want) => None,
                Some((_, v)) => Some(format!("{id} {want} (présent : {v})")),
                None => Some(if want == "*" { id.clone() } else { format!("{id} {want}") }),
            })
            .collect();
        problems.push(format!("« {} » n'est pas chargé : il lui faut {}", p.manifest.id, why.join(", ")));
    }
    // Puis l'ordre : a chaque tour, le premier (par identifiant) dont toutes les dependances sont deja placees.
    let mut out: Vec<Pack> = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let ready = left.iter().position(|p| p.manifest.depends.keys().all(|id| others.iter().any(|(k, _)| k == id) || out.iter().any(|q| &q.manifest.id == id)));
        match ready {
            Some(i) => out.push(left.remove(i)),
            None => {
                for p in left.drain(..) {
                    problems.push(format!("« {} » n'est pas chargé : ses dépendances tournent en rond", p.manifest.id));
                }
            }
        }
    }
    (out, problems)
}

/// Ce que le serveur annonce d'un mod aux joueurs qui arrivent.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Info {
    pub id: String,
    pub name: String,
    pub version: String,
    pub hash: Hash,
    pub size: u32,
}

/// Image a peindre dans une tuile de l'atlas : un fichier du mod.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TileDef {
    pub tile: crate::blocks::Tile,
    pub mod_id: String,
    pub file: String,
}

/// Outil qui accelere le minage d'un bloc de mod.
pub mod tool {
    pub const NONE: u8 = 0;
    pub const PICK: u8 = 1;
    pub const AXE: u8 = 2;
    pub const SHOVEL: u8 = 3;
}

/// Un bloc ajoute par un mod.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BlockDef {
    /// Numero du bloc dans le monde, de FIRST_BLOCK a 255.
    pub id: crate::blocks::B,
    /// Nom complet : « mod:bloc ».
    pub key: String,
    /// Nom affiche.
    pub name: String,
    /// Tuiles du dessus, des cotes et du dessous.
    pub tiles: [crate::blocks::Tile; 3],
    pub hardness: f32,
    /// Lumiere emise, de 0 a 15.
    pub light: u8,
    pub tool: u8,
    /// Laisse passer la lumiere (verre, grille...).
    pub clear: bool,
    /// Objet laisse quand on le casse ; 0 = le bloc lui-meme, `DROP_NOTHING` = rien.
    pub drop: crate::items::Id,    /// Forme : 0 un cube plein, 1 une plante (deux plans croises, que l'on traverse).
    #[serde(default)]
    pub shape: u8,
}

pub const DROP_NOTHING: crate::items::Id = crate::items::Id::MAX;

/// Premier numero d'objet reserve aux mods, et leur nombre.
pub const FIRST_ITEM: crate::items::Id = 1000;
pub const ITEMS: crate::items::Id = 1000;

/// Genre d'outil d'un objet de mod (0 : ce n'est pas un outil).
pub mod kind {
    pub const NONE: u8 = 0;
    pub const PICK: u8 = 1;
    pub const AXE: u8 = 2;
    pub const SHOVEL: u8 = 3;
    pub const SWORD: u8 = 4;
    pub const HOE: u8 = 5;
}

/// Un objet ajoute par un mod.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ItemDef {
    /// Numero de l'objet, a partir de FIRST_ITEM.
    pub id: crate::items::Id,
    /// Nom complet : « mod:objet ».
    pub key: String,
    pub name: String,
    /// Tuile de son icone.
    pub tile: crate::blocks::Tile,
    /// Taille d'une pile, de 1 a 64.
    pub stack: u8,
    /// Faim et reserve rendues quand on le mange (0 : ne se mange pas).
    pub food: f32,
    pub saturation: f32,
    /// Secondes de combustion dans un four (0 : pas un combustible).
    pub fuel: f32,
    /// Nombre d'usages (0 : ne s'use pas).
    pub durability: u16,
    /// Genre d'outil (voir `kind`) et niveau, de 0 (bois) a 4 (tamahagane).
    pub tool: u8,
    pub tier: u8,
    /// Degats au corps a corps (0 : ceux du genre d'outil, ou de la main).
    pub damage: f32,
}

/// Une recette d'artisanat ajoutee par un mod : `cells` compte `w * h` objets, 0 pour une case vide.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RecipeDef {
    pub w: u8,
    pub h: u8,
    pub cells: Vec<crate::items::Id>,
    pub out: crate::items::Id,
    pub n: u8,
}

/// Une cuisson au four ajoutee par un mod.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SmeltDef {
    pub input: crate::items::Id,
    pub out: crate::items::Id,
}

/// Un filon que la generation du monde seme : des amas de `block` a la place de `replace`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct OreDef {
    pub block: crate::blocks::B,
    /// Bloc remplace ; 0 : la roche du lieu (pierre, ardoise, roche de Yomi ou de Takamagahara).
    pub replace: crate::blocks::B,
    /// Monde concerne : 0 le monde ordinaire, 1 Yomi, 2 Takamagahara.
    pub dim: crate::terre::Terre,
    /// Amas par chunk, et blocs par amas.
    pub veins: u8,
    pub size: u8,
    pub min_y: u16,
    pub max_y: u16,
}

/// Une creature ajoutee par un mod : elle se comporte comme une creature du jeu (`base`), avec ses
/// propres points de vie, degats, taille, couleur et butin.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct MobDef {
    /// Son numero (voir `registre`), a partir de `registre::PAYS` ; 0 : une creature du jeu.
    pub id: u32,
    /// Nom complet : « mod:creature ».
    pub key: String,
    pub name: String,
    /// Genre de la creature du jeu dont elle a le comportement et la silhouette.
    pub base: crate::mobs::Espece,
    pub hp: f32,
    /// Degats au contact (0 : ceux de la creature de base).
    pub damage: f32,
    /// Taille par rapport a la creature de base.
    pub scale: f32,
    /// Teinte donnee a son modele.
    pub color: [u8; 3],
    /// Part des creatures de base qui naissent sous cette forme, de 0 a 1.
    pub rarity: f32,
    /// Butin : (objet, minimum, maximum).
    pub loot: Vec<(crate::items::Id, u8, u8)>,
    /// Son propre modele : un fichier Blockbench du mod (« modeles/golem.bbmodel »), ou vide pour
    /// garder la silhouette de la creature de base.
    pub model: String,
}

/// Tout ce que les mods d'une partie ajoutent au jeu. Le serveur l'etablit, les joueurs le recoivent.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Content {
    pub blocks: Vec<BlockDef>,
    pub items: Vec<ItemDef>,
    pub recipes: Vec<RecipeDef>,
    pub smelts: Vec<SmeltDef>,
    pub ores: Vec<OreDef>,
    pub mobs: Vec<MobDef>,
    /// Les mondes ajoutes (voir `terre`).
    pub terres: Vec<crate::terre::TerreDef>,
    /// Commandes des mods, pour que le chat les propose : (nom, aide).
    pub commands: Vec<(String, String)>,
}

/// Le contenu de la partie et ses index : un bloc parmi cent mille se trouve aussi vite qu'un parmi dix.
struct Catalogue {
    content: std::sync::Arc<Content>,
    blocs: TableRapide<u32, u32>,
    objets: TableRapide<u32, u32>,
    creatures: TableRapide<u32, u32>,
    terres: TableRapide<u32, u32>,
    cuissons: TableRapide<u32, u32>,
    /// Nom complet d'un objet, sinon d'un bloc.
    noms: std::collections::HashMap<String, crate::items::Id>,
    noms_blocs: std::collections::HashMap<String, crate::blocks::B>,
    /// Le mot des commandes (tire du nom affiche) : un bloc, sinon un objet.
    mots: std::collections::HashMap<String, crate::items::Id>,
}

impl Catalogue {
    fn new(c: Content) -> Catalogue {
        // Le premier de la liste garde la place, comme une recherche depuis le debut.
        fn rangs(ids: impl DoubleEndedIterator<Item = (usize, u32)>) -> TableRapide<u32, u32> {
            ids.rev().map(|(k, id)| (id, k as u32)).collect()
        }
        let noms_blocs: std::collections::HashMap<_, _> = c.blocks.iter().rev().map(|d| (d.key.clone(), d.id)).collect();
        let mut noms = noms_blocs.clone();
        noms.extend(c.items.iter().rev().map(|d| (d.key.clone(), d.id)));
        let mots = c.items.iter().rev().map(|d| (&d.name, d.id)).chain(c.blocks.iter().rev().map(|d| (&d.name, d.id))).map(|(n, id)| (crate::commands::mot(n), id)).collect();
        Catalogue {
            blocs: rangs(c.blocks.iter().map(|d| d.id).enumerate()),
            objets: rangs(c.items.iter().map(|d| d.id).enumerate()),
            creatures: rangs(c.mobs.iter().map(|d| d.id).enumerate()),
            terres: rangs(c.terres.iter().map(|d| d.id).enumerate()),
            cuissons: rangs(c.smelts.iter().map(|d| d.input).enumerate()),
            noms,
            noms_blocs,
            mots,
            content: std::sync::Arc::new(c),
        }
    }
}

static CONTENT: RwLock<Option<std::sync::Arc<Catalogue>>> = RwLock::new(None);
/// Change a chaque `set_content` : chaque fil garde le catalogue sous la main tant que l'edition est la sienne.
static EDITION: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Lit le catalogue de la partie, sans verrou tant qu'il n'a pas change : le dessin et la lumiere y passent a chaque
/// case d'un bloc de pays ou de mod.
fn catalogue<R>(f: impl FnOnce(&Catalogue) -> Option<R>) -> Option<R> {
    thread_local! {
        static ICI: std::cell::RefCell<(u32, Option<std::sync::Arc<Catalogue>>)> = const { std::cell::RefCell::new((0, None)) };
    }
    let edition = EDITION.load(std::sync::atomic::Ordering::Acquire);
    let c = ICI.with(|ici| {
        let mut ici = ici.borrow_mut();
        if ici.0 != edition {
            *ici = (edition, CONTENT.read().ok().and_then(|c| c.clone()));
        }
        // L'empruntee est rendue avant `f`, qui peut relire le catalogue a son tour.
        ici.1.clone()
    })?;
    f(&c)
}

/// Remplace ce que les mods ajoutent au jeu (pour la partie en cours).
pub fn set_content(mut c: Content) {
    c.blocks.retain(|d| is_mod_block(d.id));
    c.items.retain(|d| is_mod_item(d.id));
    let recettes = c.recipes.clone();
    if let Ok(mut slot) = CONTENT.write() {
        *slot = Some(std::sync::Arc::new(Catalogue::new(c)));
        EDITION.fetch_add(1, std::sync::atomic::Ordering::Release);
    }
    crate::modeles::apprendre_des_mods(&recettes);
}

/// Retire tout ce que les mods avaient ajoute.
pub fn clear_content() {
    set_content(Content::default());
}

pub fn content() -> std::sync::Arc<Content> {
    catalogue(|c| Some(c.content.clone())).unwrap_or_default()
}

/// Lit le bloc de mod de numero `id`, s'il existe.
pub fn with<R>(id: crate::blocks::B, f: impl FnOnce(&BlockDef) -> R) -> Option<R> {
    if !is_mod_block(id) {
        return None;
    }
    catalogue(|c| c.content.blocks.get(*c.blocs.get(&id)? as usize).map(f))
}

/// Lit l'objet de mod de numero `id`, s'il existe.
pub fn with_item<R>(id: crate::items::Id, f: impl FnOnce(&ItemDef) -> R) -> Option<R> {
    if !is_mod_item(id) {
        return None;
    }
    catalogue(|c| c.content.items.get(*c.objets.get(&id)? as usize).map(f))
}

/// Lit la creature de mod de numero `skin`, si elle existe.
pub fn with_mob<R>(skin: u32, f: impl FnOnce(&MobDef) -> R) -> Option<R> {
    if skin == 0 {
        return None;
    }
    if let Some(d) = crate::betes::def(skin) {
        return Some(f(d));
    }
    catalogue(|c| c.content.mobs.get(*c.creatures.get(&skin)? as usize).map(f))
}

/// Lit le monde ajoute de numero `id`, s'il existe.
pub fn with_terre<R>(id: crate::terre::Terre, f: impl FnOnce(&crate::terre::TerreDef) -> R) -> Option<R> {
    catalogue(|c| c.content.terres.get(*c.terres.get(&id)? as usize).map(f))
}

/// Change chaque fois que le contenu de la partie change : de quoi savoir qu'une liste gardee est a refaire.
pub fn edition() -> u32 {
    EDITION.load(std::sync::atomic::Ordering::Acquire)
}

/// L'objet (ou le bloc) de mod que designe ce mot des commandes.
pub fn item_by_word(mot: &str) -> Option<crate::items::Id> {
    catalogue(|c| c.mots.get(mot).copied())
}

/// Numero du bloc de mod de ce nom complet.
pub fn block_by_key(key: &str) -> Option<crate::blocks::B> {
    catalogue(|c| c.noms_blocs.get(key).copied())
}

/// Numero de l'objet (ou du bloc) de mod de ce nom complet.
pub fn item_by_key(key: &str) -> Option<crate::items::Id> {
    catalogue(|c| c.noms.get(key).copied())
}

/// Ce que donne la cuisson de cet objet, d'apres les pays et les mods.
pub fn smelt_of(id: crate::items::Id) -> Option<crate::items::Id> {
    catalogue(|c| c.content.smelts.get(*c.cuissons.get(&id)? as usize).map(|d| d.out))
}

// ---------------------------------------------------------------- temps du jeu pendant un appel de script

thread_local! {
    /// Le temps que le jeu a pris pour repondre au script pendant l'appel en cours (voir `hosted`).
    static HOST: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// Le plus de temps du jeu qu'un appel peut se voir rendre : un script ne retient jamais le serveur plus
/// longtemps que son temps a lui plus celui-ci. Batir la carte d'une partie prend deux secondes au jeu sur une bonne machine, cinq
/// ou dix sur une autre : coupe la, le mod repartait de zero et oubliait les equipes que les joueurs avaient choisies.
pub const HOST_MAX: Duration = Duration::from_secs(20);

/// Execute ce que le jeu fait pour repondre a un script (generer un morceau de monde, garnir un coffre) sans
/// le compter dans le temps accorde au script : la limite arrete les scripts qui tournent en rond, pas ceux
/// qui demandent au jeu un travail long.
pub fn hosted<R>(f: impl FnOnce() -> R) -> R {
    let began = Instant::now();
    let out = f();
    HOST.with(|h| h.set(h.get() + began.elapsed()));
    out
}

/// Remet a zero le temps du jeu, au debut d'un appel de script.
pub fn host_reset() {
    HOST.with(|h| h.set(Duration::ZERO));
}

/// Le temps du jeu pris depuis le debut de l'appel en cours (borne par `HOST_MAX`).
pub fn host_time() -> Duration {
    HOST.with(|h| h.get()).min(HOST_MAX)
}

thread_local! {
    /// Un script repart de zero (voir `script::Script`) : son demarrage refait ses declarations.
    static RESTARTING: Cell<bool> = const { Cell::new(false) };
}

/// Un script coupe en route repart-il de zero ? Son demarrage refait alors les declarations du chargement
/// (commandes, blocs, regles...) : le jeu les a deja, il rend les memes reponses sans rien changer.
pub fn restarting() -> bool {
    RESTARTING.with(|r| r.get())
}

/// Execute `f` (le redemarrage d'un script) avec `restarting` vrai.
pub(crate) fn restarting_during<R>(f: impl FnOnce() -> R) -> R {
    let was = RESTARTING.with(|r| r.replace(true));
    let out = f();
    RESTARTING.with(|r| r.set(was));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    const JSON: &str = r#"{"id":"essai","name":"Essai","version":"1.0"}"#;

    #[test]
    fn archive_with_or_without_a_folder() {
        let flat = Pack::from_zip(zip_of(&[("mod.json", JSON), ("mod.wasm", "x = 1")])).unwrap();
        assert_eq!(flat.manifest.id, "essai");
        assert_eq!(flat.text("mod.wasm"), Some("x = 1"));
        let nested = Pack::from_zip(zip_of(&[("essai/mod.json", JSON), ("essai/textures/a.png", "p"), ("__MACOSX/essai/._mod.json", "x")])).unwrap();
        assert_eq!(nested.file("textures/a.png"), Some(&b"p"[..]));
        assert!(Pack::from_zip(zip_of(&[("mod.wasm", "x = 1")])).is_err());
        assert!(Pack::from_zip(zip_of(&[("mod.json", r#"{"id":"Mauvais Nom","name":"x","version":"1"}"#)])).is_err());
    }

    #[test]
    fn a_plugin_is_a_pack_with_plugin_json() {
        let p = Pack::from_zip(zip_of(&[("plugin.json", JSON), ("plugin.wasm", "x")])).unwrap();
        assert!(p.plugin);
        assert!(!Pack::from_zip(zip_of(&[("mod.json", JSON)])).unwrap().plugin);
    }

    #[test]
    fn versions_and_dependencies() {
        assert!(version_ok("1.10.0", ">=1.9"));
        assert!(!version_ok("1.2", ">=1.10"));
        assert!(version_ok("2.0.0-beta", "2"));
        assert!(version_ok("0.1", "*"));
        assert!(!version_ok("2.0", "<2"));
        assert!(version_ok("1.4", "=1.4.0"));
        let pack = |id: &str, deps: &str| Pack::from_zip(zip_of(&[("mod.json", &format!(r#"{{"id":"{id}","name":"x","version":"1.0","depends":{deps}}}"#))])).unwrap();
        let (ok, problems) = order(vec![pack("zeta", "[]"), pack("alpha", r#"{"zeta":">=1"}"#), pack("beta", r#"["absent"]"#), pack("gamma", r#"["beta"]"#), pack("delta", r#"{"zeta":">=2"}"#)], &[]);
        let ids: Vec<&str> = ok.iter().map(|p| p.manifest.id.as_str()).collect();
        assert_eq!(ids, ["zeta", "alpha"]);
        assert_eq!(problems.len(), 3, "{problems:?}");
        let (ok, problems) = order(vec![pack("un", r#"["deux"]"#), pack("deux", r#"["un"]"#)], &[]);
        assert!(ok.is_empty() && problems.len() == 2);
        // Un plugin peut dependre d'un mod deja charge.
        let (ok, _) = order(vec![pack("eco", r#"["rubis"]"#)], &[("rubis".into(), "1.0".into())]);
        assert_eq!(ok.len(), 1);
    }

    #[test]
    fn a_folder_always_gives_the_same_archive() {
        let dir = std::env::temp_dir().join(format!("epicube-mod-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("textures")).unwrap();
        std::fs::write(dir.join("mod.json"), JSON).unwrap();
        std::fs::write(dir.join("textures/a.png"), "p").unwrap();
        let (a, b) = (Pack::from_dir(&dir).unwrap(), Pack::from_dir(&dir).unwrap());
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.file("textures/a.png"), Some(&b"p"[..]));
        let _ = std::fs::remove_dir_all(dir);
    }
}
