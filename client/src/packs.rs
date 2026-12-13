//! Les packs de ressources (Parametres > Packs de ressources) : d'autres textures et d'autres modeles pour le jeu,
//! chacun dans son dossier `packs/<pack>/`, allume ou eteint par un interrupteur, dans l'ordre choisi.
//!
//! Un pack a la meme forme que le dossier `assets` (voir docs/ressources.md), avec un `pack.json` qui le presente :
//! - `textures/blocs/<nom>.png` et `textures/objets/<nom>.png` : une texture par fichier, comme dans Minecraft ;
//! - `textures/atlas.png` : l'atlas entier exporte par le jeu (a sa taille, ou deux fois plus grand en 128) ;
//! - `models/<nom>.bbmodel` : les modeles des creatures ;
//! - `sons/sfx`, `sons/ambiance`, `sons/musique` : des sons qui remplacent ceux du jeu du meme nom.
//!
//! Ce qu'un pack ne donne pas laisse voir le pack d'en dessous, puis le jeu. Le pack le plus haut dans la liste
//! l'emporte ; le dossier `assets` passe encore par-dessus tous.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const DIR: &str = "packs";
/// Une archive deposee dans le dossier : 256 Mo au plus une fois decompressee.
const MAX_UNZIPPED: u64 = 256 << 20;

#[derive(Clone, Debug)]
pub struct Pack {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub dir: PathBuf,
}

#[derive(Default)]
struct Manifest {
    id: String,
    name: String,
    version: String,
    author: String,
    description: String,
}

impl Manifest {
    fn parse(text: &str) -> Result<Manifest, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let field = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        Ok(Manifest { id: field("id"), name: field("name"), version: field("version"), author: field("author"), description: field("description") })
    }
}

/// L'identifiant d'un pack tire du nom de son dossier : minuscules, chiffres et tirets.
fn id_of(name: &str) -> String {
    let mut id: String = name.to_lowercase().chars().map(|c| if c.is_ascii_lowercase() || c.is_ascii_digit() { c } else { '-' }).collect();
    while id.contains("--") {
        id = id.replace("--", "-");
    }
    let id: String = id.trim_matches('-').chars().take(32).collect();
    if id.len() < 2 { "pack".into() } else { id }
}

fn read_pack(dir: &Path) -> Option<Pack> {
    let folder = dir.file_name()?.to_string_lossy().to_string();
    let has_content = ["textures", "models", "sons"].iter().any(|d| dir.join(d).is_dir());
    let manifest = std::fs::read_to_string(dir.join("pack.json")).ok();
    if manifest.is_none() && !has_content {
        return None;
    }
    let m: Manifest = manifest.and_then(|t| Manifest::parse(&t).map_err(|e| eprintln!("[pack] {folder}/pack.json : {e}")).ok()).unwrap_or_default();
    let id = if shared::mods::valid_id(&m.id) { m.id } else { id_of(&folder) };
    Some(Pack {
        id,
        name: if m.name.trim().is_empty() { folder } else { m.name.chars().take(40).collect() },
        version: m.version.chars().take(16).collect(),
        author: m.author.chars().take(32).collect(),
        description: m.description.chars().take(200).collect(),
        dir: dir.to_path_buf(),
    })
}

/// Decompresse une archive deposee dans le dossier des packs dans un dossier de son nom (une seule fois). Le pack peut
/// etre a la racine de l'archive ou dans un dossier.
fn unzip(path: &Path) -> Result<PathBuf, String> {
    use std::io::Read;
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let target = path.with_file_name(&stem);
    if target.exists() {
        return Ok(target);
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("archive illisible : {e}"))?;
    // Le dossier du pack dans l'archive : celui de pack.json ou de textures/, le moins profond.
    let names: Vec<String> = zip.file_names().map(str::to_string).collect();
    let root = names
        .iter()
        .filter_map(|n| n.strip_suffix("pack.json").or_else(|| ["textures/", "sons/", "models/"].iter().find_map(|d| n.find(d).map(|i| &n[..i]))))
        .min_by_key(|p| p.len())
        .unwrap_or("")
        .to_string();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = f.enclosed_name() else { continue };
        let Ok(rel) = name.strip_prefix(&root) else { continue };
        if f.is_dir() || rel.as_os_str().is_empty() {
            continue;
        }
        total += f.size();
        if total > MAX_UNZIPPED {
            let _ = std::fs::remove_dir_all(&target);
            return Err("archive trop grosse (256 Mo au plus)".into());
        }
        let out = target.join(rel);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut data = Vec::new();
        f.by_ref().take(MAX_UNZIPPED).read_to_end(&mut data).map_err(|e| e.to_string())?;
        std::fs::write(&out, data).map_err(|e| e.to_string())?;
    }
    Ok(target)
}

/// Les packs du dossier, par ordre de nom (les archives decompressees au passage).
pub fn scan() -> Vec<Pack> {
    let Ok(entries) = std::fs::read_dir(DIR) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    for zip in paths.clone().iter().filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))) {
        match unzip(zip) {
            Ok(dir) if !paths.contains(&dir) => paths.push(dir),
            Ok(_) => {}
            Err(e) => eprintln!("[pack] {} : {e}", zip.display()),
        }
    }
    paths.sort();
    let mut out: Vec<Pack> = Vec::new();
    for p in paths.iter().filter(|p| p.is_dir()) {
        if p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            continue;
        }
        if let Some(pack) = read_pack(p) {
            if !out.iter().any(|o| o.id == pack.id) {
                out.push(pack);
            }
        }
    }
    out
}

/// Les packs allumes, du plus prioritaire au moins prioritaire (copie des parametres, lue par `build_assets`).
static ENABLED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn set_enabled(list: &[String]) {
    if let Ok(mut e) = ENABLED.lock() {
        *e = list.to_vec();
    }
}

pub fn enabled() -> Vec<String> {
    ENABLED.lock().map(|e| e.clone()).unwrap_or_default()
}

/// Les dossiers des packs allumes, du plus prioritaire au moins prioritaire.
pub fn enabled_dirs() -> Vec<PathBuf> {
    let list = enabled();
    if list.is_empty() {
        return Vec::new();
    }
    let all = scan();
    list.iter().filter_map(|id| all.iter().find(|p| &p.id == id).map(|p| p.dir.clone())).collect()
}

/// Pose les packs allumes sur l'atlas et les modeles du jeu : du moins prioritaire au plus prioritaire.
pub fn apply(img: &mut crate::atlas::Img, models: &mut [crate::models::Model]) -> Vec<String> {
    let list = enabled();
    if list.is_empty() {
        return Vec::new();
    }
    let all = scan();
    let mut log = Vec::new();
    for id in list.iter().rev() {
        match all.iter().find(|p| &p.id == id) {
            Some(p) => {
                let lines = crate::assets::load(&p.dir, img, models);
                log.push(format!("Pack de ressources : {} ({} fichier(s))", p.name, lines.len()));
            }
            None => log.push(format!("Pack de ressources {id} introuvable dans {DIR}")),
        }
    }
    log
}

/// La page des packs dans les parametres.
pub struct Page {
    pub packs: Vec<Pack>,
    pub page: usize,
    pub note: Option<String>,
}

impl Page {
    pub fn open() -> Page {
        Page { packs: scan(), page: 0, note: None }
    }

    pub fn rescan(&mut self) {
        self.packs = scan();
    }

    /// Les packs dans l'ordre de la page : les allumes d'abord (dans leur ordre), puis les autres.
    pub fn ordered(&self, on: &[String]) -> Vec<Pack> {
        let mut out: Vec<Pack> = on.iter().filter_map(|id| self.packs.iter().find(|p| &p.id == id).cloned()).collect();
        out.extend(self.packs.iter().filter(|p| !on.contains(&p.id)).cloned());
        out
    }

    /// Cree un pack a partir des ressources du jeu : l'atlas et les modeles exportes, et son pack.json, prets a
    /// etre retouches.
    pub fn create(&mut self, img: &crate::atlas::Img, models: &[crate::models::Model]) {
        let mut n = 1;
        let dir = loop {
            let d = Path::new(DIR).join(if n == 1 { "mon-pack".to_string() } else { format!("mon-pack-{n}") });
            if !d.exists() {
                break d;
            }
            n += 1;
        };
        let made = std::fs::create_dir_all(&dir).map_err(|e| e.to_string()).and_then(|_| {
            let json = "{\n  \"id\": \"ID\",\n  \"name\": \"Mon pack\",\n  \"version\": \"1.0.0\",\n  \"author\": \"\",\n  \"description\": \"Mes textures pour Epicube Craft.\"\n}\n";
            let id = dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            std::fs::write(dir.join("pack.json"), json.replace("ID", &id)).map_err(|e| e.to_string())?;
            Ok(crate::assets::export_textures(&dir, img)? + crate::assets::export_models(&dir, img, models)?)
        });
        self.note = Some(match made {
            Ok(_) => format!("Pack créé dans {} : retouchez les images de textures/blocs, puis Recharger.", dir.display()),
            Err(e) => format!("Création impossible : {e}"),
        });
        self.rescan();
    }

    pub fn open_dir(&mut self) {
        let _ = std::fs::create_dir_all(DIR);
        let full = std::fs::canonicalize(DIR).unwrap_or_else(|_| PathBuf::from(DIR));
        if !crate::plat::open_path(&full.to_string_lossy()) {
            self.note = Some(format!("Le dossier des packs : {}", full.display()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiants() {
        assert_eq!(id_of("Mon Super Pack (HD)"), "mon-super-pack-hd");
        assert_eq!(id_of("é"), "pack");
    }

    #[test]
    fn archive() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("epicube-packs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("Beau Pack.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("beau/pack.json", o).unwrap();
            z.write_all(br#"{"name":"Beau pack","version":"2"}"#).unwrap();
            z.start_file("beau/textures/lisez-moi.txt", o).unwrap();
            z.write_all(b"ok").unwrap();
            z.start_file("../evasion.txt", o).unwrap();
            z.write_all(b"non").unwrap();
            z.finish().unwrap();
        }
        let out = unzip(&zip_path).unwrap();
        assert!(out.join("pack.json").exists() && out.join("textures/lisez-moi.txt").exists());
        assert!(!dir.join("evasion.txt").exists());
        let p = read_pack(&out).unwrap();
        assert_eq!((p.id.as_str(), p.name.as_str(), p.version.as_str()), ("beau-pack", "Beau pack", "2"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
