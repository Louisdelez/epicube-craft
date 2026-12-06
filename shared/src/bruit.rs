//! G14 : les bruits de la generation 3, faits comme ceux de Minecraft (en nos propres mots) :
//! - un hasard de 128 bits (xoroshiro128++), tire de la graine de 64 bits et du **nom** de chaque bruit, si bien que
//!   chaque bruit a sa propre graine (PositionalRandomFactory.fromHashOf) ;
//! - le bruit de Perlin a gradient (ImprovedNoise) : une permutation de 256 cases melangee, seize gradients, la
//!   courbe 6t⁵ − 15t⁴ + 10t³, un decalage d'origine tire au hasard ;
//! - les octaves (PerlinNoise) : une premiere octave (la plus lente, 2^premiere), une amplitude par octave, la
//!   valeur ramenee par 2^(n−1) / (2^n − 1) ;
//! - le bruit normalise (NormalNoise) : deux jeux d'octaves, le second lu a 1,0181268882175227 fois la position,
//!   la somme ramenee a un ecart attendu de 1/6 par 0,1 × (1 + 1/(n + 1)) ;
//! - le bruit melange du relief (BlendedNoise) : deux bruits limites de seize octaves et un bruit principal de huit
//!   qui choisit entre eux, aux echelles 684,412 × 0,25 et 684,412 × 0,125, facteurs 80 et 160.

/// Le hasard xoroshiro128++ de Minecraft.
#[derive(Clone, Copy, Debug)]
pub struct Xoro {
    lo: u64,
    hi: u64,
}

fn mix_stafford13(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Xoro {
    /// Le hasard d'une graine de 64 bits (RandomSupport.upgradeSeedTo128bit).
    pub fn new(seed: u64) -> Xoro {
        let lo = seed ^ 0x6A09_E667_F3BC_C909;
        let hi = lo.wrapping_add(0x9E37_79B9_7F4A_7C15);
        Xoro::raw(mix_stafford13(lo), mix_stafford13(hi))
    }

    fn raw(lo: u64, hi: u64) -> Xoro {
        if lo == 0 && hi == 0 {
            Xoro { lo: 0x9E37_79B9_7F4A_7C15, hi: 0x6A09_E667_F3BC_C909 }
        } else {
            Xoro { lo, hi }
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let (l, h) = (self.lo, self.hi);
        let out = l.wrapping_add(h).rotate_left(17).wrapping_add(l);
        let h = h ^ l;
        self.lo = l.rotate_left(49) ^ h ^ (h << 21);
        self.hi = h.rotate_left(28);
        out
    }

    /// Un nombre de 0 (compris) a 1 (exclu), sur 53 bits.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Un entier de 0 a `n` exclu.
    pub fn next_below(&mut self, n: u32) -> u32 {
        ((self.next_u64() >> 32) * n as u64 >> 32) as u32
    }

    /// Le hasard propre a un nom, tire de celui-ci (fromHashOf) : le nom est hache sur 128 bits et mele au hasard.
    pub fn named(&self, name: &str) -> Xoro {
        let (a, b) = hash128(name.as_bytes());
        Xoro::raw(a ^ self.lo, b ^ self.hi)
    }
}

/// Un hachage de 128 bits d'une suite d'octets (deux FNV-1a de 64 bits brasses).
fn hash128(bytes: &[u8]) -> (u64, u64) {
    let (mut a, mut b): (u64, u64) = (0xcbf2_9ce4_8422_2325, 0x84222325_cbf29ce4 ^ 0x5bd1_e995);
    for &x in bytes {
        a ^= x as u64;
        a = a.wrapping_mul(0x0100_0000_01b3);
        b = (b ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(5);
    }
    (mix_stafford13(a), mix_stafford13(b ^ a.rotate_left(32)))
}

/// Les seize gradients de Minecraft (les douze aretes du cube, et quatre repetees).
const GRAD: [[f64; 3]; 16] = [
    [1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
    [1.0, -1.0, 0.0],
    [-1.0, -1.0, 0.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0],
    [0.0, -1.0, 1.0],
    [0.0, 1.0, -1.0],
    [0.0, -1.0, -1.0],
    [1.0, 1.0, 0.0],
    [0.0, -1.0, 1.0],
    [-1.0, 1.0, 0.0],
    [0.0, -1.0, -1.0],
];

fn grad(h: u8, x: f64, y: f64, z: f64) -> f64 {
    let g = GRAD[(h & 15) as usize];
    g[0] * x + g[1] * y + g[2] * z
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

/// Le bruit de Perlin a gradient (ImprovedNoise).
#[derive(Clone)]
pub struct Improved {
    p: [u8; 256],
    pub xo: f64,
    pub yo: f64,
    pub zo: f64,
}

impl Improved {
    pub fn new(rng: &mut Xoro) -> Improved {
        let (xo, yo, zo) = (rng.next_f64() * 256.0, rng.next_f64() * 256.0, rng.next_f64() * 256.0);
        let mut p = [0u8; 256];
        for (i, v) in p.iter_mut().enumerate() {
            *v = i as u8;
        }
        for i in 0..256usize {
            let j = rng.next_below((256 - i) as u32) as usize;
            p.swap(i, i + j);
        }
        Improved { p, xo, yo, zo }
    }

    fn perm(&self, i: i32) -> i32 {
        self.p[(i & 255) as usize] as i32
    }

    /// La valeur en (x, y, z), de −1 a 1 environ. `y_scale`/`y_max` : l'etalement vertical du bruit melange (0 : aucun).
    pub fn noise_smeared(&self, x: f64, y: f64, z: f64, y_scale: f64, y_max: f64) -> f64 {
        let (dx, dy, dz) = (x + self.xo, y + self.yo, z + self.zo);
        let (ix, iy, iz) = (dx.floor() as i32, dy.floor() as i32, dz.floor() as i32);
        let (fx, fy, fz) = (dx - ix as f64, dy - iy as f64, dz - iz as f64);
        // Le bruit melange etale chaque octave en hauteur : la fraction verticale est ramenee a un pas de `y_scale`.
        let smear = if y_scale != 0.0 {
            let m = if y_max >= 0.0 && y_max < fy { y_max } else { fy };
            (m / y_scale + 1.0e-7).floor() * y_scale
        } else {
            0.0
        };
        self.sample(ix, iy, iz, fx, fy - smear, fz, fy)
    }

    pub fn noise(&self, x: f64, y: f64, z: f64) -> f64 {
        self.noise_smeared(x, y, z, 0.0, 0.0)
    }

    #[allow(clippy::too_many_arguments)]
    fn sample(&self, ix: i32, iy: i32, iz: i32, fx: f64, fy: f64, fz: f64, fy_fade: f64) -> f64 {
        let a = self.perm(ix);
        let b = self.perm(ix + 1);
        let aa = self.perm(a + iy);
        let ab = self.perm(a + iy + 1);
        let ba = self.perm(b + iy);
        let bb = self.perm(b + iy + 1);
        let g = |h: i32, x: f64, y: f64, z: f64| grad(self.perm(h) as u8, x, y, z);
        let d000 = g(aa + iz, fx, fy, fz);
        let d100 = g(ba + iz, fx - 1.0, fy, fz);
        let d010 = g(ab + iz, fx, fy - 1.0, fz);
        let d110 = g(bb + iz, fx - 1.0, fy - 1.0, fz);
        let d001 = g(aa + iz + 1, fx, fy, fz - 1.0);
        let d101 = g(ba + iz + 1, fx - 1.0, fy, fz - 1.0);
        let d011 = g(ab + iz + 1, fx, fy - 1.0, fz - 1.0);
        let d111 = g(bb + iz + 1, fx - 1.0, fy - 1.0, fz - 1.0);
        let (u, v, w) = (fade(fx), fade(fy_fade), fade(fz));
        lerp(w, lerp(v, lerp(u, d000, d100), lerp(u, d010, d110)), lerp(v, lerp(u, d001, d101), lerp(u, d011, d111)))
    }
}

/// Les octaves d'un bruit de Perlin (PerlinNoise).
#[derive(Clone)]
pub struct Perlin {
    octaves: Vec<Option<Improved>>,
    amps: Vec<f64>,
    input0: f64,
    value0: f64,
}

impl Perlin {
    /// `first` : la premiere octave (la plus lente, negative) ; `amps` : une amplitude par octave (0 : sautee).
    pub fn new(rng: &Xoro, first: i32, amps: &[f64]) -> Perlin {
        let n = amps.len();
        let octaves = amps
            .iter()
            .enumerate()
            .map(|(i, a)| (*a != 0.0).then(|| Improved::new(&mut rng.named(&format!("octave_{}", first + i as i32)))))
            .collect();
        Perlin { octaves, amps: amps.to_vec(), input0: 2f64.powi(first), value0: 2f64.powi(n as i32 - 1) / (2f64.powi(n as i32) - 1.0) }
    }

    pub fn value(&self, x: f64, y: f64, z: f64) -> f64 {
        let (mut sum, mut f, mut v) = (0.0, self.input0, self.value0);
        for (o, a) in self.octaves.iter().zip(&self.amps) {
            if let Some(o) = o {
                sum += a * o.noise(wrap(x * f), wrap(y * f), wrap(z * f)) * v;
            }
            f *= 2.0;
            v /= 2.0;
        }
        sum
    }

    /// L'octave `i` en partant de la plus rapide (getOctaveNoise du bruit melange).
    fn fast(&self, i: usize) -> Option<&Improved> {
        let n = self.octaves.len();
        (i < n).then(|| self.octaves[n - 1 - i].as_ref()).flatten()
    }
}

/// Garde les coordonnees dans une plage ou les nombres a virgule restent precis (PerlinNoise.wrap).
pub fn wrap(v: f64) -> f64 {
    v - (v / 33_554_432.0 + 0.5).floor() * 33_554_432.0
}

/// Le bruit normalise (NormalNoise) : deux jeux d'octaves.
#[derive(Clone)]
pub struct Normal {
    a: Perlin,
    b: Perlin,
    factor: f64,
}

/// Le second jeu est lu un peu a cote (NormalNoise.INPUT_FACTOR).
const INPUT_FACTOR: f64 = 1.018_126_888_217_522_7;

impl Normal {
    pub fn new(rng: &Xoro, name: &str, first: i32, amps: &[f64]) -> Normal {
        let base = rng.named(name);
        let a = Perlin::new(&base.named("a"), first, amps);
        let b = Perlin::new(&base.named("b"), first, amps);
        let lo = amps.iter().position(|a| *a != 0.0).unwrap_or(0);
        let hi = amps.iter().rposition(|a| *a != 0.0).unwrap_or(0);
        let span = (hi - lo) as f64;
        // L'ecart attendu : 0,1 × (1 + 1/(n + 1)) ; la valeur est ramenee a 1/6 de celui-ci.
        let factor = (1.0 / 6.0) / (0.1 * (1.0 + 1.0 / (span + 1.0)));
        Normal { a, b, factor }
    }

    pub fn value(&self, x: f64, y: f64, z: f64) -> f64 {
        (self.a.value(x, y, z) + self.b.value(x * INPUT_FACTOR, y * INPUT_FACTOR, z * INPUT_FACTOR)) * self.factor
    }
}

/// Le bruit melange du relief (BlendedNoise).
#[derive(Clone)]
pub struct Blended {
    min: Perlin,
    max: Perlin,
    main: Perlin,
    xz_scale: f64,
    y_scale: f64,
    xz_mul: f64,
    y_mul: f64,
    smear: f64,
}

impl Blended {
    /// Les reglages de la surface : echelle 0,25 et 0,125, facteurs 80 et 160, etalement 8.
    pub fn overworld(rng: &Xoro) -> Blended {
        let base = rng.named("terrain");
        let ones16 = [1.0; 16];
        let ones8 = [1.0; 8];
        let (xz_scale, y_scale) = (684.412 * 0.25, 684.412 * 0.125);
        Blended {
            min: Perlin::new(&base.named("min"), -15, &ones16),
            max: Perlin::new(&base.named("max"), -15, &ones16),
            main: Perlin::new(&base.named("main"), -7, &ones8),
            xz_scale,
            y_scale,
            xz_mul: xz_scale / 80.0,
            y_mul: y_scale / 160.0,
            smear: 8.0,
        }
    }

    /// La valeur en un point du monde (en blocs).
    pub fn value(&self, x: f64, y: f64, z: f64) -> f64 {
        let (d, e, f) = (x * self.xz_mul, y * self.y_mul, z * self.xz_mul);
        let g = self.y_mul * self.smear;
        let mut h = 0.0;
        let mut k = 1.0;
        for i in 0..8 {
            if let Some(o) = self.main.fast(i) {
                h += o.noise_smeared(wrap(d * k), wrap(e * k), wrap(f * k), g * k, e * k) / k;
            }
            k /= 2.0;
        }
        let q = (h / 10.0 + 1.0) / 2.0;
        let (only_max, only_min) = (q >= 1.0, q <= 0.0);
        let mut k = 1.0;
        let (mut l, mut m) = (0.0, 0.0);
        for i in 0..16 {
            let (r, s, t) = (wrap(x * self.xz_scale * k), wrap(y * self.y_scale * k), wrap(z * self.xz_scale * k));
            let u = self.y_scale * k;
            if !only_max {
                if let Some(o) = self.min.fast(i) {
                    l += o.noise_smeared(r, s, t, u * self.smear, y * u) / k;
                }
            }
            if !only_min {
                if let Some(o) = self.max.fast(i) {
                    m += o.noise_smeared(r, s, t, u * self.smear, y * u) / k;
                }
            }
            k /= 2.0;
        }
        let q = q.clamp(0.0, 1.0);
        (l / 512.0 + (m / 512.0 - l / 512.0) * q) / 128.0
    }
}

/// Les bruits de la surface d'une graine : le climat, le decalage, le dentele, le relief et la surface.
pub struct Overworld {
    pub temperature: Normal,
    pub vegetation: Normal,
    pub continentalness: Normal,
    pub erosion: Normal,
    pub ridge: Normal,
    pub shift: Normal,
    pub jagged: Normal,
    pub terrain: Blended,
    /// L'epaisseur des couches du dessus (le bruit `surface`).
    pub surface: Normal,
    /// Le decalage des strates du canyon (`clay_bands_offset`).
    pub bands: Normal,
    /// La limite de la neige en altitude (le bruit de temperature des biomes).
    pub frost: Improved,
}

impl Overworld {
    /// Les bruits d'une graine ; `large` : le grand archipel (les bruits du climat deux octaves plus lents).
    pub fn new(seed: u64, large: bool) -> Overworld {
        let rng = Xoro::new(seed);
        let k = if large { 2 } else { 0 };
        Overworld {
            temperature: Normal::new(&rng, "temperature", -10 - k, &[1.5, 0.0, 1.0, 0.0, 0.0, 0.0]),
            vegetation: Normal::new(&rng, "vegetation", -8 - k, &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
            continentalness: Normal::new(&rng, "continentalness", -9 - k, &[1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0]),
            erosion: Normal::new(&rng, "erosion", -9 - k, &[1.0, 1.0, 0.0, 1.0, 1.0]),
            ridge: Normal::new(&rng, "ridge", -7, &[1.0, 2.0, 1.0, 0.0, 0.0, 0.0]),
            shift: Normal::new(&rng, "offset", -3, &[1.0, 1.0, 1.0, 0.0]),
            jagged: Normal::new(&rng, "jagged", -16, &[1.0; 16]),
            terrain: Blended::overworld(&rng),
            surface: Normal::new(&rng, "surface", -6, &[1.0, 1.0, 1.0]),
            bands: Normal::new(&rng, "clay_bands_offset", -8, &[1.0]),
            frost: Improved::new(&mut rng.named("frost")),
        }
    }

    /// Les bruits d'une graine, gardes une fois faits (ils coutent quelques millisecondes).
    pub fn of(seed: u64, large: bool) -> std::sync::Arc<Overworld> {
        use std::collections::HashMap;
        use std::sync::{Arc, Mutex};
        static ALL: Mutex<Option<HashMap<(u64, bool), Arc<Overworld>>>> = Mutex::new(None);
        let mut g = ALL.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        if m.len() > 8 {
            m.clear();
        }
        m.entry((seed, large)).or_insert_with(|| Arc::new(Overworld::new(seed, large))).clone()
    }

    /// Le decalage des coordonnees (shift_x, shift_z) en un point : quatre fois le bruit lu au quart.
    pub fn shift_at(&self, x: f64, z: f64) -> (f64, f64) {
        (self.shift.value(x * 0.25, 0.0, z * 0.25) * 4.0, self.shift.value(z * 0.25, x * 0.25, 0.0) * 4.0)
    }

    /// Les cinq grandeurs du climat en un point (continentalite, erosion, bizarrerie, temperature, humidite), lues
    /// au quart de la position decalee (ShiftedNoise, echelle 0,25).
    pub fn climate(&self, x: f64, z: f64) -> [f64; 5] {
        let (sx, sz) = self.shift_at(x, z);
        let (qx, qz) = (x * 0.25 + sx, z * 0.25 + sz);
        [
            self.continentalness.value(qx, 0.0, qz),
            self.erosion.value(qx, 0.0, qz),
            self.ridge.value(qx, 0.0, qz),
            self.temperature.value(qx, 0.0, qz),
            self.vegetation.value(qx, 0.0, qz),
        ]
    }

    /// Le dentele en un point (le bruit `jagged`, echelle 1 500 en largeur, 0 en hauteur).
    pub fn jag(&self, x: f64, z: f64) -> f64 {
        self.jagged.value(x * 1500.0, 0.0, z * 1500.0)
    }

    /// L'epaisseur des couches du dessus d'une colonne : bruit × 2,75 + 3 + hasard × 0,25 (SurfaceSystem).
    pub fn surface_depth(&self, x: i32, z: i32, r: f64) -> i32 {
        (self.surface.value(x as f64, 0.0, z as f64) * 2.75 + 3.0 + r * 0.25) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_noises_behave_like_minecraft() {
        // Le hasard : deterministe, et chaque nom a le sien.
        let r = Xoro::new(42);
        assert_eq!(r.named("a").next_u64(), Xoro::new(42).named("a").next_u64());
        assert_ne!(r.named("a").next_u64(), r.named("b").next_u64());
        let f = Xoro::new(7).next_f64();
        assert!((0.0..1.0).contains(&f));
        // Le Perlin est nul aux noeuds de sa grille (une fois l'origine retiree) et reste dans [−1, 1].
        let n = Improved::new(&mut Xoro::new(3));
        assert!(n.noise(-n.xo, -n.yo, -n.zo).abs() < 1e-9);
        let mut lo: f64 = 0.0;
        let mut hi: f64 = 0.0;
        for i in 0..4000 {
            let v = n.noise(i as f64 * 0.37, i as f64 * 0.11, i as f64 * 0.23);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        assert!(lo > -1.1 && hi < 1.1 && hi - lo > 1.0, "{lo} {hi}");
        // Le climat : etale comme celui de Minecraft (la continentalite deborde un peu de [−1, 1], l'ecart type
        // est de l'ordre de 0,3 a 0,5).
        let w = Overworld::new(12345, false);
        let mut sum = 0.0;
        let mut sq = 0.0;
        let k = 2000;
        for i in 0..k {
            let c = w.climate((i % 50) as f64 * 397.0, (i / 50) as f64 * 397.0);
            sum += c[0];
            sq += c[0] * c[0];
            assert!(c.iter().all(|v| v.abs() < 2.0));
        }
        let mean = sum / k as f64;
        let sd = (sq / k as f64 - mean * mean).sqrt();
        assert!(sd > 0.15 && sd < 0.8, "ecart type {sd}");
        // Le bruit melange reste petit (quelques dixiemes).
        let b = w.terrain.value(100.0, 64.0, 100.0);
        assert!(b.abs() < 2.0, "{b}");
        let d = w.surface_depth(10, 10, 0.5);
        assert!((0..=7).contains(&d), "{d}");
    }
}

