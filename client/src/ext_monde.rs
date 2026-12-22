//! Vague 3 du plan des extensions (`docs/plan-extensions.md`) : ce qu'elles gardent d'une partie a l'autre (C11),
//! et ce qu'elles dessinent dans le monde (C13). Leurs touches (C12) sont des reglages, dans `extensions.rs`.
//!
//! La memoire d'une extension est a elle et a un monde : `extensions-donnees/<extension>/<monde>.txt`, une ligne
//! par cle. Ses fichiers (des plans, une carte exportee) sont dans `extensions-donnees/<extension>/fichiers`, ou le
//! joueur les depose et les reprend : une extension ne touche a rien d'autre sur le disque.

use crate::{atlas, push_box, push_frame, App, Tex, Vtx};
use glam::{Mat4, Vec3};
use shared::script::Val;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

pub const DATA_DIR: &str = "extensions-donnees";
/// Une memoire d'extension, au plus, par monde.
const MAX_STORE: usize = 2 << 20;
const MAX_KEY: usize = 96;
const MAX_VALUE: usize = 256 * 1024;
/// Un fichier lu ou ecrit par une extension, au plus.
const MAX_FILE: usize = 8 << 20;
/// Ce qu'une image recoit de dessins dans le monde, au plus, toutes extensions comprises.
pub const MAX_WORLD: usize = 8192;

/// Un nom de fichier sans danger : minuscules, chiffres, `.`, `_` et `-`, ni vide ni cache.
pub fn clean_name(s: &str) -> String {
    let t: String = s.chars().take(80).map(|c| c.to_ascii_lowercase()).map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' }).collect();
    let t = t.trim_start_matches('.').to_string();
    if t.is_empty() {
        "_".into()
    } else {
        t
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

/// La memoire d'une extension dans un monde (C11).
#[derive(Default)]
pub struct Store {
    place: String,
    map: BTreeMap<String, String>,
    bytes: usize,
    dirty: bool,
}

pub fn ext_dir(id: &str) -> PathBuf {
    PathBuf::from(DATA_DIR).join(clean_name(id))
}

pub fn files_dir(id: &str) -> PathBuf {
    ext_dir(id).join("fichiers")
}

fn store_path(id: &str, place: &str) -> PathBuf {
    ext_dir(id).join(format!("{}.txt", clean_name(place)))
}

impl Store {
    fn load(id: &str, place: &str) -> Store {
        let mut s = Store { place: place.to_string(), ..Default::default() };
        if let Ok(text) = std::fs::read_to_string(store_path(id, place)) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('\t') {
                    let (k, v) = (unescape(k), unescape(v));
                    s.bytes += k.len() + v.len();
                    s.map.insert(k, v);
                }
            }
        }
        s
    }

    /// Ecrit la memoire si elle a change (un fichier a cote, puis renomme : jamais a moitie ecrit).
    pub fn save(&mut self, id: &str) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let path = store_path(id, &self.place);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if self.map.is_empty() {
            let _ = std::fs::remove_file(&path);
            return;
        }
        let text: String = self.map.iter().map(|(k, v)| format!("{}\t{}\n", escape(k), escape(v))).collect();
        let tmp = path.with_extension("txt.part");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

/// Les memoires des extensions allumees, par extension.
#[derive(Default)]
pub struct Stores {
    map: HashMap<String, Store>,
}

impl Stores {
    fn get(&mut self, id: &str, place: &str) -> &mut Store {
        let s = self.map.entry(id.to_string()).or_default();
        if s.place != place || (s.place.is_empty() && s.map.is_empty()) {
            s.save(id);
            *s = Store::load(id, place);
        }
        s
    }

    pub fn save_all(&mut self) {
        for (id, s) in self.map.iter_mut() {
            s.save(id);
        }
    }
}

impl Drop for Stores {
    fn drop(&mut self) {
        self.save_all();
    }
}

fn text(a: &[Val], i: usize) -> Option<&str> {
    match a.get(i) {
        Some(Val::Str(s)) => Some(s),
        _ => None,
    }
}

/// `Store`, `Load`, `Keys` : la memoire de l'extension `id` dans le monde `place`.
pub fn store_get(stores: &mut Stores, id: &str, place: &str, a: &[Val]) -> Result<Vec<Val>, String> {
    let key = text(a, 0).ok_or("load(clé) : un texte est attendu")?;
    Ok(vec![stores.get(id, place).map.get(key).map_or(Val::Nil, |v| Val::Str(v.clone()))])
}

pub fn store_set(stores: &mut Stores, id: &str, place: &str, a: &[Val]) -> Result<Vec<Val>, String> {
    let key = text(a, 0).ok_or("store(clé, valeur) : la clé est un texte")?;
    if key.is_empty() || key.len() > MAX_KEY {
        return Err(format!("store : une clé fait de 1 à {MAX_KEY} octets"));
    }
    let s = stores.get(id, place);
    let old = s.map.get(key).map_or(0, |v| key.len() + v.len());
    match a.get(1) {
        None | Some(Val::Nil) => {
            if s.map.remove(key).is_some() {
                s.bytes -= old;
                s.dirty = true;
            }
        }
        Some(v) => {
            let v = match v {
                Val::Str(t) => t.clone(),
                Val::Num(n) => n.to_string(),
                Val::Bool(b) => b.to_string(),
                _ => return Err("store : la valeur est un texte, un nombre ou un booléen".into()),
            };
            if v.len() > MAX_VALUE {
                return Err(format!("store : une valeur fait {} Ko au plus", MAX_VALUE / 1024));
            }
            if s.bytes - old + key.len() + v.len() > MAX_STORE {
                return Err(format!("store : la mémoire d'une extension fait {} Mo au plus par monde", MAX_STORE >> 20));
            }
            if s.map.get(key) != Some(&v) {
                s.bytes = s.bytes - old + key.len() + v.len();
                s.map.insert(key.to_string(), v);
                s.dirty = true;
            }
        }
    }
    Ok(Vec::new())
}

pub fn store_keys(stores: &mut Stores, id: &str, place: &str, a: &[Val]) -> Vec<Val> {
    let prefix = text(a, 0).unwrap_or("");
    stores.get(id, place).map.keys().filter(|k| k.starts_with(prefix)).take(8192).map(|k| Val::Str(k.clone())).collect()
}

/// Les fichiers du dossier de l'extension, par ordre de nom.
pub fn files(id: &str) -> Vec<Val> {
    let mut names: Vec<String> = std::fs::read_dir(files_dir(id))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with('.') && *n == clean_name(n))
        .collect();
    names.sort();
    names.into_iter().take(1024).map(Val::Str).collect()
}

pub fn read_file(id: &str, a: &[Val]) -> Result<Vec<Val>, String> {
    let name = text(a, 0).ok_or("readFile(nom) : un texte est attendu")?;
    if clean_name(name) != name {
        return Ok(vec![Val::Nil]);
    }
    let path = files_dir(id).join(name);
    match std::fs::metadata(&path) {
        Ok(m) if m.len() as usize > MAX_FILE => Err(format!("readFile : {} Mo au plus", MAX_FILE >> 20)),
        Ok(_) => Ok(vec![std::fs::read(&path).map_or(Val::Nil, |b| Val::Str(String::from_utf8_lossy(&b).into_owned()))]),
        Err(_) => Ok(vec![Val::Nil]),
    }
}

pub fn write_file(id: &str, a: &[Val]) -> Result<Vec<Val>, String> {
    let (Some(name), Some(body)) = (text(a, 0), text(a, 1)) else {
        return Err("writeFile(nom, texte) : deux textes sont attendus".into());
    };
    if clean_name(name) != name {
        return Err("writeFile : un nom de minuscules, chiffres, « . », « _ » et « - »".into());
    }
    if body.len() > MAX_FILE {
        return Err(format!("writeFile : {} Mo au plus", MAX_FILE >> 20));
    }
    let dir = files_dir(id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(name), body).map_err(|e| e.to_string())?;
    Ok(Vec::new())
}

/// Ouvre le dossier des fichiers de l'extension dans le gestionnaire de fichiers.
pub fn open_files(id: &str) {
    let dir = files_dir(id);
    let _ = std::fs::create_dir_all(&dir);
    crate::plat::open_path(&dir.to_string_lossy());
}

// ---------------------------------------------------------------------------------------------------------------
// C13 : dessiner dans le monde.

/// La camera de l'image en cours, pour placer a l'ecran un point du monde.
#[derive(Clone, Copy)]
pub struct Cam {
    pub vp: Mat4,
    pub eye: Vec3,
    pub w: f32,
    pub h: f32,
}

/// Un dessin dans le monde, en coordonnees du monde ; `through` : visible a travers les blocs.
#[derive(Clone, Debug, PartialEq)]
pub enum W3 {
    Box { a: [f64; 3], b: [f64; 3], col: [u8; 4], through: bool },
    Line { a: [f64; 3], b: [f64; 3], col: [u8; 4], through: bool },
    Face { p: [i64; 3], face: u8, col: [u8; 4], through: bool },
    Ghost { p: [i64; 3], block: shared::blocks::B, alpha: u8 },
}

/// Les faces, telles que les ecrit une extension, dans l'ordre de l'atlas : +X, -X, +Y, -Y, +Z, -Z.
pub const FACES: [&str; 6] = ["est", "ouest", "haut", "bas", "sud", "nord"];

pub fn color(a: &[Val], i: usize) -> [u8; 4] {
    let c = |k: usize, d: f64| (match a.get(i + k) {
        Some(Val::Num(n)) if n.is_finite() => *n,
        _ => d,
    })
    .clamp(0.0, 1.0);
    [(c(0, 1.0) * 255.0) as u8, (c(1, 1.0) * 255.0) as u8, (c(2, 1.0) * 255.0) as u8, (c(3, 1.0) * 255.0) as u8]
}

fn vec3(a: &[Val], i: usize) -> Option<[f64; 3]> {
    let n = |k: usize| match a.get(i + k) {
        Some(Val::Num(n)) if n.is_finite() && n.abs() < shared::terre::bord(shared::terre::GLOBE) => Some(*n),
        _ => None,
    };
    Some([n(0)?, n(1)?, n(2)?])
}

fn truth(a: &[Val], i: usize) -> bool {
    matches!(a.get(i), Some(Val::Bool(true))) || matches!(a.get(i), Some(Val::Num(n)) if *n != 0.0)
}

/// Lit un dessin dans le monde : `box`, `line` (deux points, couleur, a travers), `face` (bloc, face, couleur, a
/// travers), `ghost` (bloc, mot, opacite).
pub fn parse(kind: &str, a: &[Val]) -> Result<W3, String> {
    Ok(match kind {
        "box" | "line" => {
            let (Some(p), Some(q)) = (vec3(a, 0), vec3(a, 3)) else {
                return Err(format!("{kind}(x1, y1, z1, x2, y2, z2, couleur) : six nombres sont attendus"));
            };
            let (col, through) = (color(a, 6), truth(a, 10));
            if kind == "box" {
                W3::Box { a: p, b: q, col, through }
            } else {
                W3::Line { a: p, b: q, col, through }
            }
        }
        "face" => {
            let p = vec3(a, 0).ok_or("face(x, y, z, face, couleur) : trois nombres sont attendus")?;
            let face = match a.get(3) {
                Some(Val::Str(f)) => FACES.iter().position(|w| w == f).ok_or_else(|| format!("face : « {f} » inconnue (haut, bas, nord, sud, est, ouest)"))?,
                _ => return Err("face : la face est un texte (haut, bas, nord, sud, est, ouest)".into()),
            };
            W3::Face { p: p.map(|v| v.floor() as i64), face: face as u8, col: color(a, 4), through: truth(a, 8) }
        }
        "ghost" => {
            let p = vec3(a, 0).ok_or("ghost(x, y, z, bloc, opacité) : trois nombres sont attendus")?;
            let block = match a.get(3) {
                Some(Val::Str(w)) => shared::commands::block_from(w).ok_or_else(|| format!("ghost : bloc « {w} » inconnu"))?,
                _ => return Err("ghost : le bloc est un mot".into()),
            };
            let alpha = match a.get(4) {
                Some(Val::Num(n)) if n.is_finite() => n.clamp(0.05, 1.0),
                _ => 0.5,
            };
            W3::Ghost { p: p.map(|v| v.floor() as i64), block, alpha: (alpha * 255.0) as u8 }
        }
        _ => return Err(format!("dessin « {kind} » inconnu")),
    })
}

/// La lumiere des dessins a plat : pleine, sans ombre.
const LIT: [u8; 4] = [0, 0, 255, 0];

/// Un repere dont la troisieme direction suit `d`.
fn basis_along(d: Vec3) -> [Vec3; 3] {
    let f = d.normalize_or(Vec3::Z);
    let helper = if f.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let r = helper.cross(f).normalize();
    let u = f.cross(r);
    [r, u, f]
}

impl App {
    /// Un point du monde -> son point a l'ecran (en points de l'extension, a l'echelle `k`) et sa distance a l'oeil.
    pub(crate) fn ext_project(&self, cam: &Cam, p: [f64; 3], k: f32) -> Option<(f32, f32, f32)> {
        let p = self.loc(p);
        let clip = cam.vp * p.extend(1.0);
        if clip.w <= 0.05 {
            return None;
        }
        let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
        let k = k.max(1e-3);
        Some(((nx * 0.5 + 0.5) * cam.w / k, (0.5 - ny * 0.5) * cam.h / k, p.distance(cam.eye)))
    }

    /// Rien de plein entre l'oeil et ce point (le bloc ou il se trouve ne compte pas).
    pub(crate) fn ext_visible(&self, cam: &Cam, p: [f64; 3]) -> bool {
        let p = self.loc(p);
        let d = p - cam.eye;
        let len = d.length();
        if len > 512.0 {
            return false;
        }
        let dir = d / len.max(1e-4);
        let target = p.floor();
        let mut t = 0.05;
        while t < len {
            let q = cam.eye + dir * t;
            if q.floor() != target && shared::blocks::solid(self.world.block_at(q), 0) {
                return false;
            }
            t += 0.15;
        }
        true
    }

    /// Ce que les extensions ont dessine dans le monde a cette image, dans les listes du rendu.
    pub(crate) fn ext_world_draw(&self, overlay: &mut Vec<Vtx>, through: &mut Vec<Vtx>) {
        let list = match self.ext.try_borrow() {
            Ok(rt) => std::mem::take(&mut *rt.io.world.borrow_mut()),
            Err(_) => return,
        };
        for d in list {
            match d {
                W3::Box { a, b, col, through: t } => {
                    let (p, q) = (self.loc(a), self.loc(b));
                    let (lo, hi) = (p.min(q), p.max(q));
                    let half = ((hi - lo) / 2.0).max(Vec3::splat(0.001));
                    let th = (half.max_element() * 0.01).clamp(0.008, 0.04);
                    push_frame(if t { through } else { overlay }, (lo + hi) / 2.0, half + Vec3::splat(0.002), th, col);
                }
                W3::Line { a, b, col, through: t } => {
                    let (p, q) = (self.loc(a), self.loc(b));
                    let len = p.distance(q);
                    if len < 1e-3 {
                        continue;
                    }
                    push_box(if t { through } else { overlay }, (p + q) / 2.0, basis_along(q - p), Vec3::ZERO, Vec3::new(0.015, 0.015, len / 2.0), col, Tex::Flat, LIT);
                }
                W3::Face { p, face, col, through: t } => {
                    let c = self.loc([p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5]);
                    let axis = face as usize / 2;
                    let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
                    let mut off = Vec3::ZERO;
                    off[axis] = sign * 0.503;
                    let mut half = Vec3::splat(0.5);
                    half[axis] = 0.002;
                    push_box(if t { through } else { overlay }, c + off, [Vec3::X, Vec3::Y, Vec3::Z], Vec3::ZERO, half, col, Tex::Flat, LIT);
                }
                W3::Ghost { p, block, alpha } => {
                    let c = self.loc([p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5]);
                    let rects: [[f32; 4]; 6] = std::array::from_fn(|f| {
                        let (u, v) = atlas::tile_uv(shared::blocks::tile(block, 0, f));
                        [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
                    });
                    push_box(overlay, c, [Vec3::X, Vec3::Y, Vec3::Z], Vec3::ZERO, Vec3::splat(0.495), [255, 255, 255, alpha], Tex::Faces(&rects), LIT);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memoire_des_extensions() {
        // Les autres essais placent le dossier courant a la racine du depot : celui-ci aussi, avant d'ecrire.
        crate::extensions::tests::at_root();
        assert_eq!(clean_name("Mon Monde/../x"), "mon_monde_.._x");
        assert_eq!(clean_name(".cache"), "cache");
        assert_eq!(unescape(&escape("a\tb\nc\\d")), "a\tb\nc\\d");
        let id = format!("essai-{}", std::process::id());
        let mut st = Stores::default();
        let s = |v: &str| Val::Str(v.into());
        store_set(&mut st, &id, "solo-monde", &[s("pp:maison"), s("10 64 -3")]).unwrap();
        store_set(&mut st, &id, "solo-monde", &[s("pp:mine"), Val::Num(4.0)]).unwrap();
        assert_eq!(store_get(&mut st, &id, "solo-monde", &[s("pp:mine")]).unwrap(), vec![s("4")]);
        assert_eq!(store_keys(&mut st, &id, "solo-monde", &[s("pp:")]).len(), 2);
        // Un autre monde a sa propre memoire ; on la retrouve en revenant.
        assert_eq!(store_get(&mut st, &id, "serveur", &[s("pp:mine")]).unwrap(), vec![Val::Nil]);
        assert_eq!(store_get(&mut st, &id, "solo-monde", &[s("pp:maison")]).unwrap(), vec![s("10 64 -3")]);
        store_set(&mut st, &id, "solo-monde", &[s("pp:mine")]).unwrap();
        assert_eq!(store_keys(&mut st, &id, "solo-monde", &[]).len(), 1);
        assert!(store_set(&mut st, &id, "solo-monde", &[s(""), s("x")]).is_err());
        assert!(store_set(&mut st, &id, "solo-monde", &[s("gros"), s(&"x".repeat(MAX_VALUE + 1))]).is_err());
        drop(st);
        let mut again = Stores::default();
        assert_eq!(store_get(&mut again, &id, "solo-monde", &[s("pp:maison")]).unwrap(), vec![s("10 64 -3")]);
        store_set(&mut again, &id, "solo-monde", &[s("pp:maison")]).unwrap();
        drop(again);
        assert!(!store_path(&id, "solo-monde").exists());
        // Les fichiers : seulement des noms sages, dans le dossier de l'extension.
        assert!(write_file(&id, &[s("../x"), s("a")]).is_err());
        write_file(&id, &[s("plan.txt"), s("0 0 0 pierre")]).unwrap();
        assert_eq!(files(&id), vec![s("plan.txt")]);
        assert_eq!(read_file(&id, &[s("plan.txt")]).unwrap(), vec![s("0 0 0 pierre")]);
        assert_eq!(read_file(&id, &[s("absent.txt")]).unwrap(), vec![Val::Nil]);
        let _ = std::fs::remove_dir_all(ext_dir(&id));
        let _ = std::fs::remove_dir(DATA_DIR);
    }

    #[test]
    fn dessins_dans_le_monde() {
        let n = |v: f64| Val::Num(v);
        let s = |v: &str| Val::Str(v.into());
        let b = parse("box", &[n(0.0), n(64.0), n(0.0), n(1.0), n(65.0), n(1.0), n(1.0), n(0.0), n(0.0), n(1.0), Val::Bool(true)]).unwrap();
        assert_eq!(b, W3::Box { a: [0.0, 64.0, 0.0], b: [1.0, 65.0, 1.0], col: [255, 0, 0, 255], through: true });
        assert!(parse("line", &[n(0.0)]).is_err());
        assert_eq!(parse("face", &[n(2.5), n(64.0), n(-0.5), s("haut")]).unwrap(), W3::Face { p: [2, 64, -1], face: 2, col: [255; 4], through: false });
        assert!(parse("face", &[n(0.0), n(0.0), n(0.0), s("dessus")]).is_err());
        assert!(matches!(parse("ghost", &[n(0.0), n(0.0), n(0.0), s("pierre"), n(0.4)]).unwrap(), W3::Ghost { alpha: 102, .. }));
        assert!(parse("ghost", &[n(0.0), n(0.0), n(0.0), s("rien_de_tel")]).is_err());
    }
}
