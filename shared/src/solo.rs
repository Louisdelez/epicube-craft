//! n° 84 de l'audit Horizon : en solo, le serveur et la fenetre sont le meme programme. Un chunk n'a alors ni a etre
//! encode, compresse, envoye, decompresse puis decode (pres de 4 ms de processeur par chunk) : le serveur le copie
//! (0,1 ms : ses tranches uniformes ne sont qu'une valeur) et le depose ici ; la fenetre le reprend avec son ticket.
//!
//! Le jeton dit au serveur que la connexion vient de ce programme-ci : un autre jeu, meme sur cette machine, ne le
//! connait pas, et recoit ses chunks par le reseau.
use crate::chunk::Chunk;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Le jeton de ce programme, tire au lancement.
pub fn jeton() -> u64 {
    static J: OnceLock<u64> = OnceLock::new();
    *J.get_or_init(|| {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        h.write_usize(&J as *const _ as usize);
        h.finish() | 1
    })
}

fn boite() -> &'static Mutex<HashMap<u64, Chunk>> {
    static B: OnceLock<Mutex<HashMap<u64, Chunk>>> = OnceLock::new();
    B.get_or_init(Default::default)
}

/// Depose un chunk pour la fenetre ; renvoie son ticket.
pub fn deposer(c: Chunk) -> u64 {
    static SUIVANT: AtomicU64 = AtomicU64::new(1);
    let t = SUIVANT.fetch_add(1, Ordering::Relaxed);
    boite().lock().unwrap_or_else(|e| e.into_inner()).insert(t, c);
    t
}

/// Reprend le chunk de ce ticket (une seule fois).
pub fn prendre(t: u64) -> Option<Chunk> {
    boite().lock().unwrap_or_else(|e| e.into_inner()).remove(&t)
}

/// Oublie les chunks deposes que personne n'a repris (la partie s'arrete).
pub fn vider() {
    boite().lock().unwrap_or_else(|e| e.into_inner()).clear();
}
