//! Aleatoire deterministe et bruit de valeur.

pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 32) as u32
    }
    /// Flottant dans [0, 1).
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
    /// Entier dans [a, b).
    pub fn range(&mut self, a: i32, b: i32) -> i32 {
        a + (self.next() % ((b - a).max(1) as u32)) as i32
    }
    /// Flottant double dans [0, 1).
    pub fn d(&mut self) -> f64 {
        self.f() as f64
    }
    pub fn chance(&mut self, p: impl Into<f64>) -> bool {
        (self.f() as f64) < p.into()
    }
}

/// n° 112 : un hachage rapide pour les caches de la generation (cles de quelques entiers, jamais choisies par un
/// joueur) : celui de la bibliotheque standard (SipHash, fait contre les cles hostiles) y prenait un temps notable.
#[derive(Default, Clone, Copy)]
pub struct Rapide(u64);

impl std::hash::Hasher for Rapide {
    fn finish(&self) -> u64 {
        // Un dernier melange : les bits du haut choisissent la case de la table.
        let mut z = self.0;
        z = (z ^ (z >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        z ^ (z >> 32)
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u64(*b as u64);
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64);
    }
    fn write_u16(&mut self, v: u16) {
        self.write_u64(v as u64);
    }
    fn write_u32(&mut self, v: u32) {
        self.write_u64(v as u64);
    }
    fn write_i32(&mut self, v: i32) {
        self.write_u64(v as u32 as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }
}

/// Une table au hachage rapide (`Rapide`).
pub type TableRapide<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Rapide>>;

/// n° 116 de l'audit Horizon : un cache partage entre les fils de la generation, en 64 eclats (chacun sa table et
/// son verrou) : ce qu'un fil a calcule (le climat d'une colonne, les coins du relief) sert aux autres, qui
/// generent les chunks voisins. Chaque eclat se vide au-dela de `max` entrees.
pub struct Eclats<K, V> {
    shards: std::sync::OnceLock<Box<[std::sync::Mutex<TableRapide<K, V>>]>>,
    max: usize,
}

impl<K: std::hash::Hash + Eq, V: Clone> Eclats<K, V> {
    pub const fn new(max: usize) -> Self {
        Eclats { shards: std::sync::OnceLock::new(), max }
    }

    fn shard(&self, key: &K) -> &std::sync::Mutex<TableRapide<K, V>> {
        use std::hash::BuildHasher;
        let shards = self.shards.get_or_init(|| (0..64).map(|_| Default::default()).collect());
        let h = std::hash::BuildHasherDefault::<Rapide>::default().hash_one(key);
        &shards[(h >> 58) as usize]
    }

    /// La valeur gardee pour `key`, ou celle que `make` calcule (hors du verrou : deux fils peuvent la calculer
    /// ensemble, elle est la meme).
    pub fn get_or(&self, key: K, make: impl FnOnce() -> V) -> V {
        let shard = self.shard(&key);
        if let Some(v) = shard.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return v.clone();
        }
        let v = make();
        let mut m = shard.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= self.max {
            m.clear();
        }
        m.insert(key, v.clone());
        v
    }
}

pub fn hash(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed
        ^ (x as u32).wrapping_mul(0x85EB_CA6B)
        ^ (y as u32).wrapping_mul(0xC2B2_AE35)
        ^ (z as u32).wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h
}

#[inline]
fn lat(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    (hash(x, y, z, seed) & 0xFFFF) as f32 / 32767.5 - 1.0
}

#[inline]
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Bruit de valeur 2D dans [-1, 1]. Les coordonnees sont lues en double precision : a des dizaines
/// de millions de blocs de l'origine, un flottant simple ne distingue plus deux blocs voisins et le
/// relief se figerait en marches ; la case du reseau est donc calculee en f64, seul le reste passe en f32.
pub fn noise2(x: impl Into<f64>, y: impl Into<f64>, seed: u32) -> f32 {
    let (x, y) = (x.into(), y.into());
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i64 as i32, yf as i64 as i32);
    let (tx, ty) = (smooth((x - xf) as f32), smooth((y - yf) as f32));
    let a = lerp(lat(xi, yi, 0, seed), lat(xi.wrapping_add(1), yi, 0, seed), tx);
    let b = lerp(lat(xi, yi.wrapping_add(1), 0, seed), lat(xi.wrapping_add(1), yi.wrapping_add(1), 0, seed), tx);
    lerp(a, b, ty)
}

/// Bruit de valeur 3D dans [-1, 1].
pub fn noise3(x: impl Into<f64>, y: impl Into<f64>, z: impl Into<f64>, seed: u32) -> f32 {
    let (x, y, z) = (x.into(), y.into(), z.into());
    let (xf, yf, zf) = (x.floor(), y.floor(), z.floor());
    let (xi, yi, zi) = (xf as i64 as i32, yf as i64 as i32, zf as i64 as i32);
    let (tx, ty, tz) = (smooth((x - xf) as f32), smooth((y - yf) as f32), smooth((z - zf) as f32));
    let mut r = [0.0f32; 2];
    for (k, item) in r.iter_mut().enumerate() {
        let z = zi.wrapping_add(k as i32);
        let a = lerp(lat(xi, yi, z, seed), lat(xi.wrapping_add(1), yi, z, seed), tx);
        let b = lerp(lat(xi, yi.wrapping_add(1), z, seed), lat(xi.wrapping_add(1), yi.wrapping_add(1), z, seed), tx);
        *item = lerp(a, b, ty);
    }
    lerp(r[0], r[1], tz)
}

/// Bruit fractal 2D, normalise dans [-1, 1].
pub fn fbm2(x: impl Into<f64>, y: impl Into<f64>, seed: u32, oct: u32) -> f32 {
    let (x, y) = (x.into(), y.into());
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f64, 0.0f32, 0.0f32);
    for o in 0..oct {
        sum += noise2(x * freq, y * freq, seed.wrapping_add(o * 131)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

/// Applique `f` a chaque element, sur tous les coeurs, et rend les resultats dans l'ordre (outil des essais longs).
pub fn en_parallele<T: Sync, R: Send>(v: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let part = v.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        let fils: Vec<_> = v.chunks(part).map(|c| s.spawn(|| c.iter().map(&f).collect::<Vec<R>>())).collect();
        fils.into_iter().flat_map(|t| t.join().expect("un essai a panique")).collect()
    })
}
