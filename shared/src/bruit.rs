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
        Self::new(rng, "terrain", 0.25, 0.125, 80.0, 160.0, 8.0)
    }

    /// G15 : un bruit melange a d'autres reglages (celui de Yomi : 0,25, 0,375, 80, 60, 8 ; celui de l'End : 0,25,
    /// 0,25, 80, 160, 4).
    pub fn new(rng: &Xoro, name: &str, xz: f64, y: f64, xz_factor: f64, y_factor: f64, smear: f64) -> Blended {
        let base = rng.named(name);
        let ones16 = [1.0; 16];
        let ones8 = [1.0; 8];
        let (xz_scale, y_scale) = (684.412 * xz, 684.412 * y);
        Blended {
            min: Perlin::new(&base.named("min"), -15, &ones16),
            max: Perlin::new(&base.named("max"), -15, &ones16),
            main: Perlin::new(&base.named("main"), -7, &ones8),
            xz_scale,
            y_scale,
            xz_mul: xz_scale / xz_factor,
            y_mul: y_scale / y_factor,
            smear,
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

/// La couleur de la terre cuite nue dans `Overworld::clay`.
pub const PLAIN: u8 = 255;

/// G58 : les strates du canyon (SurfaceSystem.generateBands) : de la terre cuite nue, une couche orange tous les un a
/// cinq blocs, des bandes jaunes, brunes (deux de large au moins) et rouges, six a quinze de chaque ; puis neuf a
/// quinze couches blanches, tous les quatre a dix-neuf blocs, bordees de gris clair une fois sur deux de chaque cote.
fn clay_bands(rng: &mut Xoro) -> [u8; 192] {
    use crate::dyes::{BROWN, LIGHT_GRAY, ORANGE, RED, WHITE, YELLOW};
    let mut out = [PLAIN; 192];
    let mut i = 0usize;
    while i < 192 {
        i += rng.next_below(5) as usize + 1;
        if i < 192 {
            out[i] = ORANGE;
        }
        i += 1;
    }
    let bands = |rng: &mut Xoro, out: &mut [u8; 192], width: usize, color: u8| {
        let n = 6 + rng.next_below(10);
        for _ in 0..n {
            let k = width + rng.next_below(3) as usize;
            let l = rng.next_below(192) as usize;
            for j in 0..k {
                if l + j >= 192 {
                    break;
                }
                out[l + j] = color;
            }
        }
    };
    bands(rng, &mut out, 1, YELLOW);
    bands(rng, &mut out, 2, BROWN);
    bands(rng, &mut out, 1, RED);
    let whites = 9 + rng.next_below(7);
    let (mut j, mut k) = (0, 0usize);
    while j < whites && k < 192 {
        out[k] = WHITE;
        if k > 1 && rng.next_u64() & 1 == 1 {
            out[k - 1] = LIGHT_GRAY;
        }
        if k + 1 < 192 && rng.next_u64() & 1 == 1 {
            out[k + 1] = LIGHT_GRAY;
        }
        j += 1;
        k += rng.next_below(16) as usize + 4;
    }
    out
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
    /// G58 : les 192 strates du canyon (SurfaceSystem.generateBands) : la couleur de chacune, `PLAIN` pour la terre
    /// cuite nue.
    pub clay: [u8; 192],
    /// G58 : les cheminees du canyon erode (`badlands_pillar`, `badlands_pillar_roof`, `badlands_surface`).
    pub pillar: Normal,
    pub pillar_roof: Normal,
    pub badlands_surface: Normal,
    /// G68 : les veines de calcite des pics de pierre (le bruit `calcite`).
    pub calcite: Normal,
    /// La limite de la neige en altitude (le bruit de temperature des biomes).
    pub frost: Improved,
    /// G15 : les bruits des grottes.
    pub caves: Caves,
    /// G15 : le relief du monde-grotte (celui de Yomi) et celui du monde des nuages (celui de l'End).
    pub hollow: Blended,
    pub islands: Blended,
}

/// G15 : les bruits des grottes du routeur de Minecraft (salles « fromage » et leurs couches, entrees, spaghetti en
/// 2D et en 3D et leur rugosite, nouilles, piliers), aux octaves et amplitudes de Minecraft.
pub struct Caves {
    layer: Normal,
    cheese: Normal,
    entrance: Normal,
    s3d_1: Normal,
    s3d_2: Normal,
    s3d_rarity: Normal,
    s3d_thickness: Normal,
    s2d: Normal,
    s2d_modulator: Normal,
    s2d_elevation: Normal,
    s2d_thickness: Normal,
    rough: Normal,
    rough_modulator: Normal,
    noodle: Normal,
    noodle_thickness: Normal,
    ridge_a: Normal,
    ridge_b: Normal,
    pillar: Normal,
    pillar_rareness: Normal,
    pillar_thickness: Normal,
    lava: Normal,
    barrier: Normal,
    floodedness: Normal,
    spread: Normal,
}

/// La rarete des spaghetti en 3D (type 1 de `weird_scaled_sampler`) : 0,75, 1, 1,5 ou 2.
fn rarity_3d(v: f64) -> f64 {
    if v < -0.5 {
        0.75
    } else if v < 0.0 {
        1.0
    } else if v < 0.5 {
        1.5
    } else {
        2.0
    }
}

/// La rarete des spaghetti en 2D (type 2) : 0,5, 0,75, 1, 2 ou 3.
fn rarity_2d(v: f64) -> f64 {
    if v < -0.75 {
        0.5
    } else if v < -0.5 {
        0.75
    } else if v < 0.5 {
        1.0
    } else if v < 0.75 {
        2.0
    } else {
        3.0
    }
}

/// La pente lineaire bornee (`y_clamped_gradient`), en Y de Minecraft.
fn gradient(y: f64, y0: f64, y1: f64, v0: f64, v1: f64) -> f64 {
    v0 + (v1 - v0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0)
}

impl Caves {
    fn new(rng: &Xoro) -> Caves {
        let n = |name: &str, first: i32, amps: &[f64]| Normal::new(rng, name, first, amps);
        Caves {
            layer: n("cave_layer", -8, &[1.0]),
            cheese: n("cave_cheese", -8, &[0.5, 1.0, 2.0, 1.0, 2.0, 1.0, 0.0, 2.0, 0.0]),
            entrance: n("cave_entrance", -7, &[0.4, 0.5, 1.0]),
            s3d_1: n("spaghetti_3d_1", -7, &[1.0]),
            s3d_2: n("spaghetti_3d_2", -7, &[1.0]),
            s3d_rarity: n("spaghetti_3d_rarity", -11, &[1.0]),
            s3d_thickness: n("spaghetti_3d_thickness", -8, &[1.0]),
            s2d: n("spaghetti_2d", -7, &[1.0]),
            s2d_modulator: n("spaghetti_2d_modulator", -11, &[1.0]),
            s2d_elevation: n("spaghetti_2d_elevation", -8, &[1.0]),
            s2d_thickness: n("spaghetti_2d_thickness", -11, &[1.0]),
            rough: n("spaghetti_roughness", -5, &[1.0]),
            rough_modulator: n("spaghetti_roughness_modulator", -8, &[1.0]),
            noodle: n("noodle", -8, &[1.0]),
            noodle_thickness: n("noodle_thickness", -8, &[1.0]),
            ridge_a: n("noodle_ridge_a", -7, &[1.0]),
            ridge_b: n("noodle_ridge_b", -7, &[1.0]),
            pillar: n("pillar", -7, &[1.0, 1.0]),
            pillar_rareness: n("pillar_rareness", -8, &[1.0]),
            pillar_thickness: n("pillar_thickness", -8, &[1.0]),
            lava: n("aquifer_lava", -1, &[1.0]),
            barrier: n("aquifer_barrier", -3, &[1.0]),
            floodedness: n("aquifer_fluid_level_floodedness", -7, &[1.0]),
            spread: n("aquifer_fluid_level_spread", -5, &[1.0]),
        }
    }

    /// Un bruit lu a l'echelle (xz, y).
    fn at(n: &Normal, x: f64, y: f64, z: f64, xz: f64, ys: f64) -> f64 {
        n.value(x * xz, y * ys, z * xz)
    }

    /// Un bruit ramene de [−1, 1] a [de, a] (`mapped_noise`).
    fn mapped(n: &Normal, x: f64, y: f64, z: f64, xz: f64, ys: f64, from: f64, to: f64) -> f64 {
        (from + to) * 0.5 + (to - from) * 0.5 * Self::at(n, x, y, z, xz, ys)
    }

    /// La rugosite des parois des spaghetti.
    fn roughness(&self, x: f64, y: f64, z: f64) -> f64 {
        Self::mapped(&self.rough_modulator, x, y, z, 1.0, 1.0, 0.0, -0.1) * (Self::at(&self.rough, x, y, z, 1.0, 1.0).abs() - 0.4)
    }

    /// Les entrees et les spaghetti en 3D (en Y de Minecraft) : negatif, du vide.
    pub fn entrances(&self, x: f64, y: f64, z: f64) -> f64 {
        let r = rarity_3d(Self::at(&self.s3d_rarity, x, y, z, 2.0, 1.0));
        let s1 = r * self.s3d_1.value(x / r, y / r, z / r).abs();
        let s2 = r * self.s3d_2.value(x / r, y / r, z / r).abs();
        let thick = Self::mapped(&self.s3d_thickness, x, y, z, 1.0, 1.0, -0.065, -0.088);
        let spaghetti = (s1.max(s2) + thick).clamp(-1.0, 1.0);
        let mouth = Self::at(&self.entrance, x, y, z, 0.75, 0.5) + 0.37 + gradient(y, -10.0, 30.0, 0.3, 0.0);
        mouth.min(self.roughness(x, y, z) + spaghetti)
    }

    /// Les spaghetti en 2D : des tunnels qui ondulent autour d'une hauteur.
    fn spaghetti_2d(&self, x: f64, y: f64, z: f64) -> f64 {
        let r = rarity_2d(Self::at(&self.s2d_modulator, x, y, z, 2.0, 1.0));
        let wiggled = r * self.s2d.value(x / r, y / r, z / r).abs();
        let elevation = Self::mapped(&self.s2d_elevation, x, y, z, 1.0, 0.0, -8.0, 8.0);
        let thickness = Self::mapped(&self.s2d_thickness, x, y, z, 2.0, 1.0, -0.6, -1.3);
        let around = (elevation + gradient(y, -64.0, 320.0, 8.0, -40.0)).abs();
        let thick = (around + thickness).powi(3);
        (wiggled + 0.083 * thickness).max(thick).clamp(-1.0, 1.0)
    }

    /// Les piliers des grandes salles.
    fn pillars(&self, x: f64, y: f64, z: f64) -> f64 {
        let p = Self::at(&self.pillar, x, y, z, 25.0, 0.3);
        let rare = Self::mapped(&self.pillar_rareness, x, y, z, 1.0, 1.0, 0.0, -2.0);
        let thick = Self::mapped(&self.pillar_thickness, x, y, z, 1.0, 1.0, 0.0, 1.1);
        (p * 2.0 + rare) * thick.powi(3)
    }

    /// Le dessous (`underground`) : les salles « fromage » serrees par le bruit de couche, les entrees, les spaghetti
    /// en 2D, et les piliers qui y restent ; `sloped` est la densite du relief.
    pub fn underground(&self, x: f64, y: f64, z: f64, sloped: f64) -> f64 {
        let layer = Self::at(&self.layer, x, y, z, 1.0, 8.0);
        let cheese = (0.27 + Self::at(&self.cheese, x, y, z, 1.0, 0.666_666_666_666_666_6)).clamp(-1.0, 1.0) + (1.5 - 0.64 * sloped).clamp(0.0, 0.5);
        let caves = 4.0 * layer * layer + cheese;
        let open = caves.min(self.entrances(x, y, z)).min(self.spaghetti_2d(x, y, z) + self.roughness(x, y, z));
        let p = self.pillars(x, y, z);
        open.max(if p < 0.03 { -1.0e6 } else { p })
    }

    /// G66 : les bruits de l'Aquifer de Minecraft (en Y de Minecraft) : la barriere entre deux nappes (aux echelles 1
    /// et 0,5), l'inondation d'une nappe (1 et 0,67), l'ecart de son niveau, lu par cellules (1 et 0,714).
    pub fn aquifer_barrier(&self, x: f64, y: f64, z: f64) -> f64 {
        self.barrier.value(x, y * 0.5, z)
    }
    pub fn aquifer_floodedness(&self, x: f64, y: f64, z: f64) -> f64 {
        self.floodedness.value(x, y * 0.67, z)
    }
    pub fn aquifer_spread(&self, x: f64, y: f64, z: f64) -> f64 {
        self.spread.value(x, y * 0.714_285_714_285_714_3, z)
    }

    /// Une poche de lave dans les nappes profondes (en Y de Minecraft) : le bruit lu par cellules de 64 × 40 × 64.
    pub fn lava_pocket(&self, x: i32, y: i32, z: i32) -> bool {
        self.lava.value(x.div_euclid(64) as f64, y.div_euclid(40) as f64, z.div_euclid(64) as f64).abs() > 0.3
    }

    /// Les nouilles : (l'interrupteur, negatif hors des nouilles ; le tube, negatif dedans), de −60 a 320.
    pub fn noodle(&self, x: f64, y: f64, z: f64) -> (f64, f64) {
        if !(-60.0..=320.0).contains(&y) {
            return (-1.0, 0.0);
        }
        let toggle = Self::at(&self.noodle, x, y, z, 1.0, 1.0);
        let thick = Self::mapped(&self.noodle_thickness, x, y, z, 1.0, 1.0, -0.05, -0.1);
        let k = 2.666_666_666_666_666_5;
        let ridges = 1.5 * Self::at(&self.ridge_a, x, y, z, k, k).abs().max(Self::at(&self.ridge_b, x, y, z, k, k).abs());
        (toggle, thick + ridges)
    }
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
            clay: clay_bands(&mut rng.named("clay_bands")),
            pillar: Normal::new(&rng, "badlands_pillar", -2, &[1.0, 1.0, 1.0, 1.0]),
            pillar_roof: Normal::new(&rng, "badlands_pillar_roof", -8, &[1.0]),
            badlands_surface: Normal::new(&rng, "badlands_surface", -6, &[1.0, 1.0, 1.0]),
            calcite: Normal::new(&rng, "calcite", -9, &[1.0, 1.0, 1.0, 1.0]),
            frost: Improved::new(&mut rng.named("frost")),
            caves: Caves::new(&rng),
            hollow: Blended::new(&rng, "terrain_caves", 0.25, 0.375, 80.0, 60.0, 8.0),
            islands: Blended::new(&rng, "terrain_islands", 0.25, 0.25, 80.0, 160.0, 4.0),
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

