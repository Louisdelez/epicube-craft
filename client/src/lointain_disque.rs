//! n° 51 de l'audit Horizon : les resumes des chunks generes pour le terrain lointain (`lointain::summarize`, une
//! vingtaine de millisecondes chacun), gardes sur disque comme Horizon les garde : un monde rouvert retrouve son
//! terrain lointain detaille sans le generer de nouveau.
//!
//! - Un dossier par graine (`saves/.lointain/<graine>`), un fichier par region de 32 x 32 chunks, ou l'on ne fait
//!   qu'ajouter : un en-tete (`MAGIC`, `FORMAT`, la cle), puis des enregistrements (x, z, longueur, colonnes
//!   compressees).
//! - La cle dit de quoi dependent les colonnes : le format, la version du jeu, la graine, et l'empreinte d'un chunk
//!   genere a l'ouverture (`fingerprint`) : si la generation a change, les fichiers sont vides au premier usage.
//! - Au plus `KEEP_SEEDS` graines gardees : les dossiers les moins recemment ouverts partent.
use crate::lointain::{Column, Span};
use shared::gen::Seed;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::hash::{Hash, Hasher};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

const MAGIC: &[u8; 4] = b"ELOD";
/// 2 : les resumes gardent tout ce qui depasse du sol le plus bas du chunk (n° 46).
const FORMAT: u32 = 2;
const HEADER: u64 = 16;
/// Un enregistrement : x et z du chunk, puis la longueur des colonnes compressees.
const RECORD: u64 = 12;
/// Les colonnes d'un chunk font quelques Ko compressees : au-dela, le fichier est abime.
const MAX_RECORD: u32 = 1 << 20;
/// Les dossiers de graines gardes.
const KEEP_SEEDS: usize = 8;

struct Region {
    file: File,
    /// Le dernier enregistrement de chaque chunk : ou commencent ses colonnes, et leur longueur.
    index: HashMap<(i32, i32), (u64, u32)>,
}

pub struct DiskCache {
    dir: PathBuf,
    seed: Seed,
    key: OnceLock<u64>,
    regions: Mutex<HashMap<(i32, i32), Option<Region>>>,
}

impl DiskCache {
    /// Le cache d'une graine, sous `root` (rien n'est ouvert ni genere ici).
    pub fn new(root: PathBuf, seed: Seed) -> Arc<DiskCache> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        seed.hash(&mut h);
        Arc::new(DiskCache { dir: root.join(format!("{:016x}", h.finish())), seed, key: OnceLock::new(), regions: Mutex::new(HashMap::new()) })
    }

    /// La cle des fichiers : le format, la version, la graine, et l'empreinte d'un chunk genere (calculee une fois,
    /// au premier usage, dans le fil qui en a besoin).
    fn key(&self) -> u64 {
        *self.key.get_or_init(|| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (FORMAT, env!("CARGO_PKG_VERSION"), self.seed).hash(&mut h);
            fingerprint(self.seed).hash(&mut h);
            h.finish()
        })
    }

    pub fn get(&self, x: i32, z: i32) -> Option<Vec<Column>> {
        let key = self.key();
        let mut regions = self.regions.lock().unwrap_or_else(|e| e.into_inner());
        let region = self.region(&mut regions, x, z, key, false)?;
        let &(at, len) = region.index.get(&(x, z))?;
        let mut bytes = vec![0; len as usize];
        region.file.seek(SeekFrom::Start(at)).ok()?;
        region.file.read_exact(&mut bytes).ok()?;
        drop(regions);
        decode(&bytes)
    }

    /// Ecrit un chunk pas encore garde (un chunk deja garde reste tel quel : la cle vide les fichiers perimes).
    pub fn put(&self, x: i32, z: i32, cols: &[Column]) {
        let key = self.key();
        let bytes = encode(cols);
        let mut regions = self.regions.lock().unwrap_or_else(|e| e.into_inner());
        let Some(region) = self.region(&mut regions, x, z, key, true) else { return };
        if region.index.contains_key(&(x, z)) || bytes.len() as u32 > MAX_RECORD {
            return;
        }
        let Ok(end) = region.file.seek(SeekFrom::End(0)) else { return };
        let mut rec = Vec::with_capacity(RECORD as usize + bytes.len());
        rec.extend_from_slice(&x.to_le_bytes());
        rec.extend_from_slice(&z.to_le_bytes());
        rec.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        rec.extend_from_slice(&bytes);
        if region.file.write_all(&rec).is_ok() {
            region.index.insert((x, z), (end + RECORD, bytes.len() as u32));
        } else {
            // Disque plein ou fichier abime : on n'ecrit plus dans cette region.
            regions.insert((x.div_euclid(32), z.div_euclid(32)), None);
        }
    }

    /// La region du chunk, ouverte (et lue) au premier usage ; `create` : la creer si elle manque.
    fn region<'a>(&self, regions: &'a mut HashMap<(i32, i32), Option<Region>>, x: i32, z: i32, key: u64, create: bool) -> Option<&'a mut Region> {
        let rk = (x.div_euclid(32), z.div_euclid(32));
        let need = match regions.get(&rk) {
            Some(Some(_)) => false,
            Some(None) => create,
            None => true,
        };
        if need {
            let r = self.open(rk, key, create);
            regions.insert(rk, r);
        }
        regions.get_mut(&rk)?.as_mut()
    }

    fn open(&self, (rx, rz): (i32, i32), key: u64, create: bool) -> Option<Region> {
        let path = self.dir.join(format!("r_{rx}_{rz}.bin"));
        if !path.exists() && !create {
            return None;
        }
        if create {
            std::fs::create_dir_all(&self.dir).ok()?;
            touch_and_prune(&self.dir);
        }
        let mut file = OpenOptions::new().read(true).write(true).create(create).truncate(false).open(&path).ok()?;
        let mut head = [0u8; HEADER as usize];
        let fresh = file.read_exact(&mut head).is_err() || &head[0..4] != MAGIC || head[4..8] != FORMAT.to_le_bytes() || head[8..16] != key.to_le_bytes();
        let mut index = HashMap::new();
        if fresh {
            // Nouveau, ou d'une autre version : vide.
            file.set_len(0).ok()?;
            file.seek(SeekFrom::Start(0)).ok()?;
            let mut h = Vec::with_capacity(HEADER as usize);
            h.extend_from_slice(MAGIC);
            h.extend_from_slice(&FORMAT.to_le_bytes());
            h.extend_from_slice(&key.to_le_bytes());
            file.write_all(&h).ok()?;
        } else {
            let len = file.metadata().ok()?.len();
            let mut at = HEADER;
            let mut rec = [0u8; RECORD as usize];
            let mut coupe = false;
            // Par grands morceaux : une lecture par enregistrement (un millier par region) tenait le verrou des regions
            // plusieurs secondes quand le disque etait occupe, et tous les fils du lointain l'attendaient.
            let mut lu = BufReader::with_capacity(1 << 18, &mut file);
            lu.seek(SeekFrom::Start(at)).ok()?;
            while at + RECORD <= len {
                if lu.read_exact(&mut rec).is_err() {
                    break;
                }
                let x = i32::from_le_bytes(rec[0..4].try_into().ok()?);
                let z = i32::from_le_bytes(rec[4..8].try_into().ok()?);
                let n = u32::from_le_bytes(rec[8..12].try_into().ok()?);
                if n > MAX_RECORD || at + RECORD + n as u64 > len {
                    // Un enregistrement coupe (le jeu s'est arrete pendant l'ecriture) : on reprend avant lui.
                    coupe = true;
                    break;
                }
                index.insert((x, z), (at + RECORD, n));
                at += RECORD + n as u64;
                if lu.seek_relative(n as i64).is_err() {
                    break;
                }
            }
            drop(lu);
            if coupe {
                file.set_len(at).ok()?;
            }
        }
        Some(Region { file, index })
    }
}

/// L'empreinte de la generation : le resume d'un chunk genere, haché.
fn fingerprint(seed: Seed) -> u64 {
    let cols = crate::lointain::summarize(&shared::gen::generate(0, seed, 3, -5));
    let mut h = std::collections::hash_map::DefaultHasher::new();
    encode_raw(&cols).hash(&mut h);
    h.finish()
}

/// Marque le dossier comme ouvert, et ne garde que les `KEEP_SEEDS` dossiers de graines les plus recents.
fn touch_and_prune(dir: &std::path::Path) {
    let _ = std::fs::write(dir.join("ouvert"), []);
    let Some(root) = dir.parent() else { return };
    let Ok(rd) = std::fs::read_dir(root) else { return };
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| (std::fs::metadata(e.path().join("ouvert")).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
        .collect();
    if dirs.len() <= KEEP_SEEDS {
        return;
    }
    dirs.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    for (_, d) in dirs.into_iter().skip(KEEP_SEEDS) {
        if d != dir {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// La marque d'un bloc dont le numero entier (quatre octets) suit.
const GRAND: u16 = 0xFFFF;

/// Les colonnes, a plat : par colonne, le nombre de piles, puis chaque pile (min, max, bloc).
fn encode_raw(cols: &[Column]) -> Vec<u8> {
    let mut out = Vec::with_capacity(cols.len() * 16);
    for c in cols {
        out.extend_from_slice(&(c.len() as u16).to_le_bytes());
        for s in c {
            out.extend_from_slice(&s.min.to_le_bytes());
            out.extend_from_slice(&s.max.to_le_bytes());
            // Un bloc d'un pays ne tient pas sur deux octets : une marque, puis son numero entier.
            match u16::try_from(s.b) {
                Ok(b) if b != GRAND => out.extend_from_slice(&b.to_le_bytes()),
                _ => {
                    out.extend_from_slice(&GRAND.to_le_bytes());
                    out.extend_from_slice(&s.b.to_le_bytes());
                }
            }
        }
    }
    out
}

fn encode(cols: &[Column]) -> Vec<u8> {
    let mut out = (cols.len() as u16).to_le_bytes().to_vec();
    out.extend(miniz_oxide::deflate::compress_to_vec(&encode_raw(cols), 3));
    out
}

fn decode(bytes: &[u8]) -> Option<Vec<Column>> {
    let n = u16::from_le_bytes(bytes.get(0..2)?.try_into().ok()?) as usize;
    let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes[2..], 1 << 22).ok()?;
    let mut at = 0;
    let mut take = |k: usize| {
        let s = raw.get(at..at + k);
        at += k;
        s
    };
    let mut cols = Vec::with_capacity(n);
    for _ in 0..n {
        let m = u16::from_le_bytes(take(2)?.try_into().ok()?) as usize;
        let mut c = Column::with_capacity(m);
        for _ in 0..m {
            let s = take(6)?;
            let (min, max) = (i16::from_le_bytes([s[0], s[1]]), i16::from_le_bytes([s[2], s[3]]));
            let b = match u16::from_le_bytes([s[4], s[5]]) {
                GRAND => shared::blocks::B::from_le_bytes(take(4)?.try_into().ok()?),
                b => b as shared::blocks::B,
            };
            c.push(Span { min, max, b });
        }
        cols.push(c);
    }
    Some(cols)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        // Dans `target`, sur le disque du depot.
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/essais").join(format!("lointain-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn summaries_come_back_from_disk_after_reopening() {
        let root = dir("retour");
        let seed = Seed::new(1234, shared::gen::GEN);
        let cols = crate::lointain::summarize(&shared::gen::generate(0, seed, 7, 9));
        {
            let d = DiskCache::new(root.clone(), seed);
            assert!(d.get(7, 9).is_none());
            d.put(7, 9, &cols);
            d.put(-40, 33, &cols);
            assert_eq!(d.get(7, 9).as_deref(), Some(cols.as_slice()));
        }
        let d = DiskCache::new(root.clone(), seed);
        assert_eq!(d.get(7, 9).as_deref(), Some(cols.as_slice()));
        assert_eq!(d.get(-40, 33).as_deref(), Some(cols.as_slice()));
        assert!(d.get(8, 9).is_none());
        // Un enregistrement coupe a la fin (arret pendant l'ecriture) : le reste se relit.
        let path = d.dir.join("r_0_0.bin");
        let len = std::fs::metadata(&path).unwrap().len();
        OpenOptions::new().append(true).open(&path).unwrap().write_all(&[1, 0, 0, 0, 2, 0, 0, 0, 200, 0, 0, 0, 5]).unwrap();
        let d = DiskCache::new(root.clone(), seed);
        assert_eq!(d.get(7, 9).as_deref(), Some(cols.as_slice()));
        d.put(1, 2, &cols);
        assert!(std::fs::metadata(&path).unwrap().len() > len);
        assert_eq!(DiskCache::new(root.clone(), seed).get(1, 2).as_deref(), Some(cols.as_slice()));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn another_key_clears_the_files() {
        let root = dir("cle");
        let seed = Seed::new(99, shared::gen::GEN);
        let cols = vec![vec![Span { min: 0, max: 60, b: shared::blocks::STONE }]; 256];
        let d = DiskCache::new(root.clone(), seed);
        d.put(0, 0, &cols);
        let path = d.dir.join("r_0_0.bin");
        // Une autre cle (une autre generation) dans l'en-tete : le fichier repart de zero.
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[8] ^= 1;
        std::fs::write(&path, bytes).unwrap();
        assert!(DiskCache::new(root.clone(), seed).get(0, 0).is_none());
        let _ = std::fs::remove_dir_all(root);
    }
}
