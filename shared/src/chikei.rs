//! Le chikei, le relief de la generation 2 (le routeur de bruit de Minecraft 26.3, en nos propres mots) :
//! - six grandeurs climatiques lues dans des bruits lents : la continentalite (de la fosse oceane au coeur des
//!   terres), l'erosion (des massifs aux plaines rabotees), la bizarrerie et ses crêtes (« pics et vallees »), la
//!   temperature et l'humidite ;
//! - trois courbes de relief en tirent la hauteur moyenne (le decalage), la raideur (le facteur) et le dentele des
//!   pics ; la mer est a 127 (63 dans Minecraft), les plages au ras, les fleuves la ou les vallees se creusent ;
//! - la densite en trois dimensions : le gradient de la hauteur, decale et raidi par les courbes, plus un bruit 3D ;
//!   la pierre est la ou elle est positive, d'ou surplombs, arches et falaises. Elle se calcule aux coins de cellules
//!   de 4 x 8 x 4 blocs, puis s'interpole ;
//! - les nappes locales : chaque cellule de 16 x 12 x 16 blocs du sous-sol a son niveau d'eau (ou de lave tout au
//!   fond), ou reste seche ;
//! - la roche-mere en degrade : pleine au fond, puis 80, 60, 40 et 20 % sur les quatre blocs du dessus.
use crate::chunk::H;
use crate::gen::Seed;
use crate::util::{fbm2, hash, noise2, noise3};
use std::cell::RefCell;
use std::sync::Arc;

pub mod splines;

/// La forme du relief d'un climat : les splines de Minecraft en generation 3, nos courbes avant.
pub fn shape_of(world: Seed, cl: &Climate) -> Shape {
    let s = if world.mc() { splines::shape(cl) } else { shape(cl) };
    if world.kind() == crate::sekai::KAMI {
        amplify(s)
    } else {
        s
    }
}

/// Le niveau de la mer de la generation 2 (63 dans Minecraft, decale de 64).
pub const SEA: i32 = 127;
/// Les cellules de la densite : 4 blocs de cote, 8 de haut.
pub const CELL_W: i32 = 4;
pub const CELL_H: i32 = 8;
/// Les niveaux d'une colonne de coins (le haut compris).
pub const LEVELS: usize = H / CELL_H as usize + 1;
/// Sous ce niveau, une nappe est de lave (−54 dans Minecraft).
pub const LAVA_LEVEL: i32 = 10;

/// Le climat d'une colonne.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Climate {
    /// Continentalite : fosse (−1,2) a coeur des terres (1).
    pub c: f32,
    /// Erosion : massifs (−1) a plaines (1).
    pub e: f32,
    /// Bizarrerie, et les pics et vallees qu'on en tire (vallee −1, pic 1).
    pub w: f32,
    pub pv: f32,
    pub t: f32,
    pub h: f32,
    /// G14 : lu sur les bruits de Minecraft (generation 3).
    pub mc: bool,
}

/// Une grandeur climatique : un bruit fractal lent, etire vers la repartition des bruits de Minecraft.
fn field(seed: u32, k: u32, x: f64, z: f64, scale: f64, oct: u32) -> f32 {
    (fbm2(x / scale, z / scale, seed.wrapping_add(k), oct) * 2.4).clamp(-1.2, 1.2)
}

/// Pics et vallees : 1 sur les crêtes (|w| = 2/3), −1 au fond des vallees (w = 0).
pub fn peaks_valleys(w: f32) -> f32 {
    -((w.abs() - 2.0 / 3.0).abs() - 1.0 / 3.0) * 3.0
}

pub fn climate(world: Seed, x: i32, z: i32) -> Climate {
    // n° 116 de l'audit Horizon : le climat d'une colonne ne depend que d'elle ; la generation le relit pour chaque
    // bloc d'une grotte (`cavern_at`), de la surface et du decor : il est garde, partage entre les fils.
    static CACHE: crate::util::Eclats<(Seed, i32, i32), Climate> = crate::util::Eclats::new(1024);
    CACHE.get_or((world, x, z), || climate_of(world, x, z))
}

fn climate_of(world: Seed, x: i32, z: i32) -> Climate {
    // G14 : la generation 3 lit les bruits normalises de Minecraft, sur la graine de 64 bits.
    if world.mc() {
        let [c, e, w, t, h] = world.noises().climate(x as f64, z as f64).map(|v| v as f32);
        return Climate { c, e, w, pv: peaks_valleys(w), t, h, mc: true };
    }
    let seed = world.n;
    // Le grand archipel (large_biomes) : les bruits du climat, sauf la bizarrerie, quatre fois plus lents.
    let big = if world.kind() == crate::sekai::ARCHIPEL { 4.0 } else { 1.0 };
    let (fx, fz) = (x as f64, z as f64);
    // Le decalage des bruits (shift) : un peu de houle sur les coordonnees, pour casser les lignes droites.
    let sx = fx + noise2(fx / 260.0, fz / 260.0, seed.wrapping_add(400)) as f64 * 16.0;
    let sz = fz + noise2(fx / 260.0, fz / 260.0, seed.wrapping_add(401)) as f64 * 16.0;
    let mut c = (field(seed, 410, sx, sz, 900.0 * big, 5) + 0.06).min(1.2);
    // L'ile des shiitake : nos bruits descendent plus souvent que ceux de Minecraft au fond de leur echelle ; une
    // tache lente sur cinq environ garde ses iles, ailleurs le fond reste une fosse.
    if c < -1.05 && noise2(sx / 700.0 / big, sz / 700.0 / big, seed.wrapping_add(460)) < 0.6 {
        c = -1.04;
    }
    let e = field(seed, 420, sx, sz, 700.0 * big, 4);
    let w = field(seed, 430, sx, sz, 300.0, 3).clamp(-1.0, 1.0);
    let t = field(seed, 440, sx, sz, 1400.0 * big, 3).clamp(-1.0, 1.0);
    let h = field(seed, 450, sx, sz, 1000.0 * big, 3).clamp(-1.0, 1.0);
    Climate { c, e, w, pv: peaks_valleys(w), t, h, mc: false }
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k.clamp(0.0, 1.0)
}

/// Une courbe par morceaux : les points (x, y) dans l'ordre, lisse entre deux points.
fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    if x <= points[0].0 {
        return points[0].1;
    }
    for p in points.windows(2) {
        if x <= p[1].0 {
            let k = (x - p[0].0) / (p[1].0 - p[0].0);
            let k = k * k * (3.0 - 2.0 * k);
            return p[0].1 + (p[1].1 - p[0].1) * k;
        }
    }
    points[points.len() - 1].1
}

/// La forme du relief : le decalage (0 au niveau de la mer, 1 vers 256 blocs plus haut), le facteur (la raideur :
/// grand, le sol suit sa hauteur ; petit, le bruit 3D le sculpte) et le dentele des pics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub offset: f32,
    pub factor: f32,
    pub jagged: f32,
}

/// Les trois courbes de relief (les splines du TerrainProvider, refaites a la main).
pub fn shape(cl: &Climate) -> Shape {
    let (c, e, pv) = (cl.c, cl.e, cl.pv);
    // L'interieur des terres : un fond qui monte quand l'erosion baisse, et des crêtes sur les pics.
    let base = curve(&[(-1.0, 0.35), (-0.4, 0.22), (0.0, 0.1), (0.4, 0.04), (1.0, 0.02)], e);
    let ridge = curve(&[(-1.0, 0.5), (-0.4, 0.34), (0.0, 0.18), (0.5, 0.05), (1.0, 0.02)], e);
    let far = curve(&[(0.03, 0.7), (0.3, 1.0), (0.6, 1.3)], c);
    let inland = base + pv.max(0.0) * ridge * far - (-pv).max(0.0) * 0.04;
    // Les iles des shiitake au-dessus de l'eau, les fosses, les mers, puis la cote qui remonte au ras de l'eau.
    let mut offset = curve(&[(-1.12, 0.03), (-1.05, -0.22), (-0.51, -0.22), (-0.44, -0.12), (-0.18, -0.12), (-0.16, 0.0), (-0.11, 0.008), (0.03, 0.02)], c);
    if c > -0.11 {
        // Du rivage aux terres : la cote, puis les terres pleines.
        let k = ((c + 0.11) / 0.25).clamp(0.0, 1.0);
        offset = lerp(0.0 + 0.4 * inland.min(0.05), inland, k);
    }
    // Les fleuves : au fond des vallees, le sol plonge sous la mer, sauf au coeur des massifs.
    if pv < -0.85 && (-0.11..0.55).contains(&c) && e > -0.5 {
        let k = ((-0.85 - pv) / 0.15).clamp(0.0, 1.0);
        offset = lerp(offset, offset.min(-0.04), k);
    }
    let factor = if c < -0.11 { 3.5 } else { curve(&[(-1.0, 3.0), (-0.2, 4.0), (0.4, 5.5), (1.0, 6.0)], e) };
    let jagged = if c > 0.03 { 0.63 * ((pv - 0.2) / 0.8).clamp(0.0, 1.0) * ((-e - 0.3) / 0.7).clamp(0.0, 1.0) } else { 0.0 };
    Shape { offset, factor, jagged }
}

/// Le monde des kami (amplified) : le decalage positif double, la raideur s'adoucit vers 1,25, le dentele double.
pub fn amplify(s: Shape) -> Shape {
    Shape { offset: if s.offset > 0.0 { s.offset * 2.0 } else { s.offset }, factor: 1.25 - 6.25 / (s.factor + 5.0), jagged: s.jagged * 2.0 }
}

/// La hauteur ou le relief se poserait sans le bruit 3D (la surface preliminaire).
pub fn preliminary(s: &Shape) -> i32 {
    ((1.5 - (0.50375 - s.offset)) * (H as f32 / 3.0)) as i32
}

fn quarter_negative(v: f32) -> f32 {
    if v > 0.0 {
        v
    } else {
        v * 0.25
    }
}

/// Le bruit 3D qui sculpte le sol (le bruit melange de Minecraft) : trois octaves, serrees en hauteur.
fn base3(seed: u32, x: i32, y: i32, z: i32) -> f32 {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let mut sum = 0.0;
    let mut amp = 0.3;
    let mut f = 1.0 / 70.0;
    for o in 0..3 {
        sum += noise3(fx * f, fy * f * 4.0, fz * f, seed.wrapping_add(460 + o)) * amp;
        amp *= 0.5;
        f *= 2.0;
    }
    sum
}

/// G14 : la densite de la generation 3, celle de Minecraft (`sloped_cheese` puis `slide`) : 4 × quart du negatif de
/// ((profondeur + dentele × demi du negatif du bruit dentele) × facteur), plus le bruit melange ; elle glisse vers
/// −0,078125 de 304 a 320 (MC 240 a 256) et vers 0,1171875 de 24 a 0 (MC −40 a −64).
fn density_mc(n: &crate::bruit::Overworld, x: i32, y: i32, z: i32, s: &Shape, jag: f32) -> f32 {
    let g = 1.5 - 3.0 * y as f32 / H as f32;
    let depth = g + s.offset - 0.50375;
    let half = if jag > 0.0 { jag } else { jag * 0.5 };
    let v = (depth + s.jagged * half) * s.factor;
    let sloped = 4.0 * quarter_negative(v) + n.terrain.value(x as f64, (y - 64) as f64, z as f64) as f32;
    // G15 : les grottes du routeur : pres de la surface (relief sous 1,5625), seules les entrees y percent ; plus
    // bas, le dessous entier. Au-dessus du sol, rien a creuser.
    let (fx, fy, fz) = (x as f64, (y - 64) as f64, z as f64);
    let mut d = if sloped <= 0.0 {
        sloped
    } else if sloped < 1.5625 {
        sloped.min(5.0 * n.caves.entrances(fx, fy, fz) as f32)
    } else {
        n.caves.underground(fx, fy, fz, sloped as f64) as f32
    };
    let top = ((y - 304) as f32 / 16.0).clamp(0.0, 1.0);
    d = lerp(d, -0.078125, top);
    let bottom = ((24 - y) as f32 / 24.0).clamp(0.0, 1.0);
    lerp(d, 0.1171875, bottom)
}

/// G15 : le monde-grotte (le relief `caves` de Minecraft, celui de Yomi) : le bruit melange de Yomi, qui glisse vers
/// 0,9375 sous le toit (de 168 a 192) et vers 2,5 au fond (de 24 a 0) ; rien au-dessus du toit.
fn density_hollow(n: &crate::bruit::Overworld, x: i32, y: i32, z: i32) -> f32 {
    // Au-dessus du toit, le monde s'arrete net (tres negatif : l'interpolation coupe au toit meme).
    if y > crate::sekai::ROOF {
        return -100.0;
    }
    let d = n.hollow.value(x as f64, (y - 64) as f64, z as f64) as f32;
    let top = ((y - (crate::sekai::ROOF - 24)) as f32 / 24.0).clamp(0.0, 1.0);
    let d = lerp(d, 0.9375, top);
    let bottom = ((24 - y) as f32 / 32.0).clamp(0.0, 1.0);
    lerp(d, 2.5, bottom)
}

/// G15 : le monde des nuages (le relief `floating_islands`, celui de l'End) : le bruit melange de l'End sur 256 blocs
/// (MC 0 a 256, ici 64 a 320), qui glisse vers −23,4375 en haut (de MC 184 a 440) et vers −0,234375 en bas (de MC 32
/// a 4).
fn density_islands(n: &crate::bruit::Overworld, x: i32, y: i32, z: i32) -> f32 {
    let my = y - 64;
    if !(0..256).contains(&my) {
        return -1.0;
    }
    let d = n.islands.value(x as f64, my as f64, z as f64) as f32;
    let top = ((440 - my) as f32 / 256.0).clamp(0.0, 1.0);
    let d = lerp(-23.4375, d, top);
    let bottom = ((my - 4) as f32 / 28.0).clamp(0.0, 1.0);
    lerp(-0.234375, d, bottom)
}

/// La densite a un coin de cellule : positive, de la pierre.
fn density(seed: u32, x: i32, y: i32, z: i32, s: &Shape, jag: f32) -> f32 {
    let g = 1.5 - 3.0 * y as f32 / H as f32;
    let depth = g + s.offset - 0.50375;
    let half = if jag > 0.0 { jag } else { jag * 0.5 };
    let v = (depth + s.jagged * half) * s.factor;
    // Le bruit 3D compte d'autant plus que le relief est peu raide : les massifs se creusent de surplombs.
    let mut d = 4.0 * quarter_negative(v) + base3(seed, x, y, z) * (4.0 / s.factor).clamp(0.6, 1.4);
    // En haut, le relief s'efface ; tout au fond, il se remplit.
    let top = H as i32 - 88;
    if y > top {
        d = lerp(d, -0.08, (y - top) as f32 / 24.0);
    }
    if y < 24 {
        d = lerp(d, 0.12, (24 - y) as f32 / 24.0);
    }
    d
}

/// Les densites d'une colonne de coins, de 8 en 8 blocs.
/// Une colonne de niveaux : la densite, et (generation 3) l'interrupteur et le tube des nouilles, interpoles a part
/// comme dans Minecraft.
#[derive(Clone)]
struct Levels {
    d: [f32; LEVELS],
    toggle: [f32; LEVELS],
    tube: [f32; LEVELS],
}

fn corner(world: Seed, ix: i32, iz: i32) -> Arc<Levels> {
    // n° 116 : les coins du relief, partages entre les fils : les chunks voisins, generes par d'autres fils, se
    // partagent leurs coins.
    static CACHE: crate::util::Eclats<(Seed, i32, i32), Arc<Levels>> = crate::util::Eclats::new(256);
    CACHE.get_or((world, ix, iz), || Arc::new(corner_of(world, ix, iz)))
}

fn corner_of(world: Seed, ix: i32, iz: i32) -> Levels {
    let seed = world.n;
    let (x, z) = (ix * CELL_W, iz * CELL_W);
    let s = shape_of(world, &climate(world, x, z));
    let mut d = Levels { d: [0.0; LEVELS], toggle: [-1.0; LEVELS], tube: [0.0; LEVELS] };
    if world.mc() {
        let n = world.noises();
        let jag = n.jag(x as f64, z as f64) as f32;
        let kind = world.kind();
        for k in 0..LEVELS {
            let y = k as i32 * CELL_H;
            d.d[k] = match kind {
                crate::sekai::GROTTE => density_hollow(&n, x, y, z),
                crate::sekai::NUAGES => {
                    d.d[k] = density_islands(&n, x, y, z);
                    continue;
                }
                _ => density_mc(&n, x, y, z, &s, jag),
            };
            // Les nouilles ne comptent que dans la pierre.
            if d.d[k] > 0.0 {
                let (t, tube) = n.caves.noodle(x as f64, (y - 64) as f64, z as f64);
                (d.toggle[k], d.tube[k]) = (t as f32, tube as f32);
            }
        }
    } else {
        let jag = noise2(x as f64 / 9.0, z as f64 / 9.0, seed.wrapping_add(470));
        for k in 0..LEVELS {
            d.d[k] = density(seed, x, k as i32 * CELL_H, z, &s, jag);
        }
    }
    d
}

/// Les densites d'une colonne aux niveaux des coins, interpolees entre ses quatre coins.
fn levels(seed: Seed, x: i32, z: i32) -> Levels {
    let (ix, iz) = (x.div_euclid(CELL_W), z.div_euclid(CELL_W));
    let (kx, kz) = (x.rem_euclid(CELL_W) as f32 / CELL_W as f32, z.rem_euclid(CELL_W) as f32 / CELL_W as f32);
    let (a, b, c, d) = (corner(seed, ix, iz), corner(seed, ix + 1, iz), corner(seed, ix, iz + 1), corner(seed, ix + 1, iz + 1));
    let mix = |f: fn(&Levels) -> &[f32; LEVELS]| {
        let mut col = [0.0f32; LEVELS];
        let (a, b, c, d) = (f(&a), f(&b), f(&c), f(&d));
        for k in 0..LEVELS {
            let top = a[k] + (b[k] - a[k]) * kx;
            let bot = c[k] + (d[k] - c[k]) * kx;
            col[k] = top + (bot - top) * kz;
        }
        col
    };
    Levels { d: mix(|l| &l.d), toggle: mix(|l| &l.toggle), tube: mix(|l| &l.tube) }
}

/// Une grandeur d'un bloc, entre deux niveaux.
fn lerp_level(col: &[f32; LEVELS], y: usize) -> f32 {
    let k = y / CELL_H as usize;
    if k + 1 >= LEVELS {
        return col[LEVELS - 1];
    }
    let t = (y % CELL_H as usize) as f32 / CELL_H as f32;
    col[k] + (col[k + 1] - col[k]) * t
}

/// La densite d'un bloc : celle du relief et des grottes, moins les nouilles la ou leur interrupteur est ouvert.
fn at(col: &Levels, y: usize) -> f32 {
    let d = lerp_level(&col.d, y);
    if d > 0.0 && lerp_level(&col.toggle, y) >= 0.0 {
        d.min(lerp_level(&col.tube, y))
    } else {
        d
    }
}

/// La densite interpolee de chaque bloc d'une colonne.
pub fn column_density(seed: Seed, x: i32, z: i32) -> Vec<f32> {
    // G70 : un monde tatami : plein jusqu'au dessus de ses couches (sous l'eau et la neige).
    if let Some(f) = crate::sekai::flat_of(seed) {
        let g = if f.layers.is_empty() { -1 } else { crate::sekai::flat_ground(f) };
        return (0..H).map(|y| if y as i32 <= g { 1.0 } else { -1.0 }).collect();
    }
    let col = levels(seed, x, z);
    (0..H).map(|y| at(&col, y)).collect()
}

/// n° 114 : une colonne lue a la demande : la densite des seuls blocs demandes, et son sol (`top`), sans calculer ses
/// 384 blocs. Pour qui n'en lit que quelques-uns (les grottes luxuriantes, le relief vu des chunks voisins) ; les
/// valeurs sont celles de `column_density`.
pub struct Colonne {
    col: Option<Levels>,
    /// Monde tatami : son sol.
    flat: i32,
    top: i32,
}

impl Colonne {
    pub fn new(seed: Seed, x: i32, z: i32) -> Colonne {
        if let Some(f) = crate::sekai::flat_of(seed) {
            let g = if f.layers.is_empty() { -1 } else { crate::sekai::flat_ground(f) };
            return Colonne { col: None, flat: g, top: g.clamp(0, H as i32 - 1) * (g >= 0) as i32 };
        }
        let col = levels(seed, x, z);
        let top = top_of(&col);
        Colonne { col: Some(col), flat: 0, top }
    }

    /// La densite du bloc `y` (comme `column_density(..)[y]`).
    pub fn d(&self, y: usize) -> f32 {
        match &self.col {
            Some(col) => at(col, y),
            None => {
                if y as i32 <= self.flat {
                    1.0
                } else {
                    -1.0
                }
            }
        }
    }

    /// Le plus haut bloc plein (comme `top(&column_density(..))`).
    pub fn top(&self) -> i32 {
        self.top
    }
}

/// Le plus haut bloc plein d'une colonne (0 s'il n'y en a pas).
pub fn top(dens: &[f32]) -> i32 {
    dens.iter().rposition(|d| *d > 0.0).unwrap_or(0) as i32
}

/// Le plus haut bloc plein de la colonne en (x, z), sans calculer toute la colonne.
pub fn top_at(seed: Seed, x: i32, z: i32) -> i32 {
    if let Some(f) = crate::sekai::flat_of(seed) {
        return crate::sekai::flat_ground(f);
    }
    let col = levels(seed, x, z);
    top_of(&col)
}

/// Le plus haut bloc plein d'une colonne de niveaux (0 s'il n'y en a pas). n° 114 : une cellule dont les deux niveaux
/// sont nettement negatifs est de l'air d'un bout a l'autre (la densite d'un bloc y est entre les deux, et les nouilles
/// ne creusent que la pierre) : on la saute sans lire ses blocs. « Nettement » laisse de la place aux arrondis de
/// l'interpolation ; une cellule douteuse est lue bloc par bloc, comme avant.
fn top_of(col: &Levels) -> i32 {
    let mut k = (H - 1) / CELL_H as usize;
    loop {
        let (a, b) = (col.d[k], col.d[(k + 1).min(LEVELS - 1)]);
        let air = a.max(b) < -(a.abs() + b.abs()) * 1.0e-4;
        if !air {
            let (lo, hi) = (k * CELL_H as usize, ((k + 1) * CELL_H as usize).min(H));
            if let Some(y) = (lo..hi).rev().find(|y| at(col, *y) > 0.0) {
                return y as i32;
            }
        }
        if k == 0 {
            return 0;
        }
        k -= 1;
    }
}

/// G81 : le bloc (x, y, z) du relief est-il plein (avant l'eau et les grottes creusees) ?
pub fn solid_at(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    if let Some(f) = crate::sekai::flat_of(seed) {
        return y <= crate::sekai::flat_ground(f);
    }
    (0..H as i32).contains(&y) && at(&levels(seed, x, z), y as usize) > 0.0
}

/// Roche-mere ? Pleine en 0, puis 80, 60, 40 et 20 % de chances en 1, 2, 3 et 4.
pub fn bedrock(seed: u32, x: i32, y: i32, z: i32) -> bool {
    y == 0 || ((1..=4).contains(&y) && (hash(x, y, z, seed.wrapping_add(30)) % 5) < (5 - y) as u32)
}

/// La nappe locale d'une case creusee (l'Aquifer de Minecraft, simplifie) : ce qui la remplit, eau, lave ou air.
/// `surface` est le haut du sol de la colonne. Chaque cellule de 16 x 12 x 16 blocs a son niveau : sous la mer,
/// celui de la mer ; pres de la surface, sec ; plus bas, une fois sur trois un niveau tire dans la cellule ; sous 10,
/// de la lave.
pub fn aquifer(seed: u32, x: i32, y: i32, z: i32, surface: i32) -> u8 {
    fill(y, aquifer_level(seed, x, y, z, surface), false)
}

/// Le niveau de la nappe de la cellule de (`x`, `y`, `z`) (`i32::MIN` : seche).
fn aquifer_level(seed: u32, x: i32, y: i32, z: i32, surface: i32) -> i32 {
    if y < LAVA_LEVEL {
        return i32::MAX;
    }
    let (cx, cy, cz) = (x.div_euclid(16), y.div_euclid(12), z.div_euclid(16));
    let r = hash(cx, cy, cz, seed.wrapping_add(480));
    if surface < SEA && y > surface - 12 {
        SEA
    } else if cy * 12 + 12 > surface - 12 {
        i32::MIN
    } else if r % 3 == 0 {
        cy * 12 + 2 + ((r >> 8) % 10) as i32
    } else {
        i32::MIN
    }
}

/// Ce qui remplit une case sous un niveau : air au-dessus, lave sous la cote 12 (ou dans une poche de lave), eau
/// ailleurs.
fn fill(y: i32, level: i32, pocket: bool) -> u8 {
    if level == i32::MAX {
        2
    } else if y > level {
        0
    } else if level < LAVA_LEVEL + 2 || pocket {
        2
    } else {
        1
    }
}

/// G15 : la nappe d'une case, avec en generation 3 les poches de lave de Minecraft : une nappe dont le niveau est
/// sous la cote 54 (MC −10) devient de la lave la ou le bruit `aquifer_lava`, lu par cellules de 64 × 40 × 64, depasse
/// 0,3 en valeur absolue.
pub fn aquifer_of(world: Seed, x: i32, y: i32, z: i32, surface: i32) -> u8 {
    // Le monde des nuages n'a ni nappes ni lave : du ciel entre les iles.
    if world.kind() == crate::sekai::NUAGES {
        return 0;
    }
    let level = aquifer_level(world.n, x, y, z, surface);
    let pocket = world.mc() && level != i32::MIN && level != i32::MAX && level <= 54 && world.noises().caves.lava_pocket(x, y - 64, z);
    fill(y, level, pocket)
}

/// G66 : une nappe de l'Aquifer de Minecraft : son niveau (en Y de Minecraft) et son liquide (1 eau, 2 lave).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Fluid {
    level: i32,
    kind: u8,
}

impl Fluid {
    fn at(self, y: i32) -> u8 {
        if y < self.level {
            self.kind
        } else {
            0
        }
    }
}

/// Le niveau d'une nappe a sec.
// G74 : la valeur de Minecraft (DimensionType.WAY_BELOW_MIN_Y), qui ne deborde pas quand on soustrait deux niveaux.
const WAY_BELOW: i32 = -32512;

/// Le liquide de tout le monde : la lave sous −54, la mer jusqu'a 63.
fn global_fluid(y: i32) -> Fluid {
    if y < -54 {
        Fluid { level: -54, kind: 2 }
    } else {
        Fluid { level: 63, kind: 1 }
    }
}

/// Les points d'ou l'on lit la surface autour d'une nappe, en chunks.
const SURFACE_SAMPLES: [[i32; 2]; 13] = [[0, 0], [-2, -1], [-1, -1], [0, -1], [1, -1], [-3, 0], [-2, 0], [-1, 0], [1, 0], [-2, 1], [-1, 1], [0, 1], [1, 1]];

thread_local! {
    static PRELIM: RefCell<crate::util::TableRapide<(Seed, i32, i32), i32>> = RefCell::new(Default::default());
    static AQUIFERS: RefCell<crate::util::TableRapide<(Seed, i32, i32, i32), Fluid>> = RefCell::new(Default::default());
}

/// La surface preliminaire (en Y de Minecraft), lue par quarts de bloc comme le NoiseChunk.
fn prelim_mc(world: Seed, x: i32, z: i32) -> i32 {
    let key = (world, x >> 2, z >> 2);
    if let Some(v) = PRELIM.with(|m| m.borrow().get(&key).copied()) {
        return v;
    }
    let v = preliminary(&shape_of(world, &climate(world, (x >> 2) * 4, (z >> 2) * 4))) - 64;
    PRELIM.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 1 << 16 {
            m.clear();
        }
        m.insert(key, v);
    });
    v
}

/// Le point d'une cellule de 16 × 12 × 16 ou se lit sa nappe.
fn aquifer_spot(world: Seed, c: [i32; 3]) -> [i32; 3] {
    let r = hash(c[0], c[1], c[2], world.n.wrapping_add(0xa9f));
    [c[0] * 16 + (r % 10) as i32, c[1] * 12 + ((r >> 8) % 9) as i32, c[2] * 16 + ((r >> 16) % 10) as i32]
}

/// La nappe d'une cellule (Aquifer.computeFluid).
fn aquifer_status(world: Seed, c: [i32; 3]) -> Fluid {
    let key = (world, c[0], c[1], c[2]);
    if let Some(v) = AQUIFERS.with(|m| m.borrow().get(&key).copied()) {
        return v;
    }
    let [x, y, z] = aquifer_spot(world, c);
    let v = (|| {
        let global = global_fluid(y);
        let mut lowest = i32::MAX;
        let (top, bottom) = (y + 12, y - 12);
        let mut under = false;
        for [ox, oz] in SURFACE_SAMPLES {
            let (sx, sz) = (x + ox * 16, z + oz * 16);
            let pre = prelim_mc(world, sx, sz);
            let adjusted = pre + 8;
            let start = ox == 0 && oz == 0;
            if start && bottom > adjusted {
                return global;
            }
            let pokes = top > adjusted;
            if pokes || start {
                let at_surface = global_fluid(adjusted);
                if at_surface.at(adjusted) != 0 {
                    if start {
                        under = true;
                    }
                    if pokes {
                        return at_surface;
                    }
                }
            }
            lowest = lowest.min(pre);
        }
        let noises = world.noises();
        // Le gouffre de Kurayami reste sec.
        let cl = climate(world, x, z);
        let deep_dark = cl.e < -0.225 && (prelim_mc(world, x, z) - y) as f32 / 128.0 > 0.9;
        let (full, part) = if deep_dark {
            (-1.0, -1.0)
        } else {
            let below = (lowest + 8 - y) as f64;
            let factor = if under { 1.0 - (below / 64.0).clamp(0.0, 1.0) } else { 0.0 };
            let n = noises.caves.aquifer_floodedness(x as f64, y as f64, z as f64).clamp(-1.0, 1.0);
            let full_at = -0.3 + (factor - 1.0) / -1.0 * 1.1;
            let part_at = -0.8 + (factor - 1.0) / -1.0 * 1.2;
            (n - full_at, n - part_at)
        };
        let level = if full > 0.0 {
            global.level
        } else if part > 0.0 {
            let cy = y.div_euclid(40);
            let spread = noises.caves.aquifer_spread(x.div_euclid(16) as f64, cy as f64, z.div_euclid(16) as f64) * 10.0;
            let quantized = (spread / 3.0).floor() as i32 * 3;
            lowest.min(cy * 40 + 20 + quantized)
        } else {
            WAY_BELOW
        };
        let mut kind = global.kind;
        if level <= -10 && level != WAY_BELOW && global.kind != 2 && noises.caves.lava_pocket(x, y, z) {
            kind = 2;
        }
        Fluid { level, kind }
    })();
    AQUIFERS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 1 << 16 {
            m.clear();
        }
        m.insert(key, v);
    });
    v
}

/// La pression entre deux nappes voisines (Aquifer.calculatePressure) : la barriere de roche qui les separe.
fn pressure(world: Seed, p: [i32; 3], barrier: &mut Option<f64>, a: Fluid, b: Fluid) -> f64 {
    let y = p[1];
    let (ta, tb) = (a.at(y), b.at(y));
    if (ta == 2 && tb == 1) || (ta == 1 && tb == 2) {
        return 2.0;
    }
    let diff = (a.level - b.level).abs();
    if diff == 0 {
        return 0.0;
    }
    let average = 0.5 * (a.level as f64 + b.level as f64);
    let above = y as f64 + 0.5 - average;
    let headroom = diff as f64 / 2.0 - above.abs();
    let gradient = if above > 0.0 {
        if headroom > 0.0 {
            headroom / 1.5
        } else {
            headroom / 2.5
        }
    } else {
        let center = 3.0 + headroom;
        if center > 0.0 {
            center / 3.0
        } else {
            center / 10.0
        }
    };
    let noise = if (-2.0..=2.0).contains(&gradient) {
        *barrier.get_or_insert_with(|| world.noises().caves.aquifer_barrier(p[0] as f64, p[1] as f64, p[2] as f64))
    } else {
        0.0
    };
    2.0 * (noise + gradient)
}

/// G66 : ce qui remplit une case de densite `density` (au plus 0) en generation 4, selon l'Aquifer de Minecraft 26.3
/// (NoiseBasedAquifer) : 0 air, 1 eau, 2 lave, 3 roche (une barriere entre deux nappes). Chaque cellule de 16 × 12
/// × 16 blocs a sa nappe, lue en un point tire dans la cellule : sous la lave du fond ou la mer, ou bien noyee selon le
/// bruit d'inondation (a fond, au niveau de la mer ; a moitie, a un niveau tire par cellules de 40 de haut, jamais au-
/// dessus de la surface) ; sinon seche ; une nappe profonde est de la lave la ou le bruit de lave le veut. Une case
/// prend la nappe du plus proche des points voisins ; pres de la frontiere de deux nappes de niveaux differents, la
/// pression et le bruit de barriere y dressent un mur de roche.
pub fn aquifer_mc(world: Seed, x: i32, y: i32, z: i32, density: f64) -> u8 {
    if density > 0.0 {
        return 3;
    }
    // G70 : un monde tatami : son eau s'il en a, de l'air sinon.
    if let Some(f) = crate::sekai::flat_of(world) {
        return (f.layers.iter().any(|l| l.0 == crate::blocks::WATER) && y <= crate::sekai::flat_sea(f)) as u8;
    }
    let y = y - 64;
    // Le monde des nuages n'a ni nappes ni lave.
    if world.kind() == crate::sekai::NUAGES {
        return 0;
    }
    if global_fluid(y).at(y) == 2 {
        return 2;
    }
    let anchor = [(x - 5).div_euclid(16), (y + 1).div_euclid(12), (z - 5).div_euclid(16)];
    let mut best = [(i32::MAX, [0; 3]); 3];
    for dx in 0..=1 {
        for dy in -1..=1 {
            for dz in 0..=1 {
                let c = [anchor[0] + dx, anchor[1] + dy, anchor[2] + dz];
                let s = aquifer_spot(world, c);
                let d = (s[0] - x).pow(2) + (s[1] - y).pow(2) + (s[2] - z).pow(2);
                if best[0].0 >= d {
                    best = [(d, c), best[0], best[1]];
                } else if best[1].0 >= d {
                    best = [best[0], (d, c), best[1]];
                } else if best[2].0 >= d {
                    best[2] = (d, c);
                }
            }
        }
    }
    let similarity = |a: i32, b: i32| 1.0 - (b - a).abs() as f64 / 25.0;
    let s1 = aquifer_status(world, best[0].1);
    let sim12 = similarity(best[0].0, best[1].0);
    let fluid = s1.at(y);
    if sim12 <= 0.0 {
        return fluid;
    }
    if fluid == 1 && global_fluid(y - 1).at(y - 1) == 2 {
        return fluid;
    }
    let p = [x, y, z];
    let mut barrier = None;
    let s2 = aquifer_status(world, best[1].1);
    if density + sim12 * pressure(world, p, &mut barrier, s1, s2) > 0.0 {
        return 3;
    }
    let s3 = aquifer_status(world, best[2].1);
    let sim13 = similarity(best[0].0, best[2].0);
    if sim13 > 0.0 && density + sim12 * sim13 * pressure(world, p, &mut barrier, s1, s3) > 0.0 {
        return 3;
    }
    let sim23 = similarity(best[1].0, best[2].0);
    if sim23 > 0.0 && density + sim12 * sim23 * pressure(world, p, &mut barrier, s2, s3) > 0.0 {
        return 3;
    }
    fluid
}

/// La densite d'un bloc (celle de `column_density`).
pub fn density_at(seed: Seed, x: i32, y: i32, z: i32) -> f32 {
    if !(0..H as i32).contains(&y) {
        return if y < 0 { 1.0 } else { -1.0 };
    }
    at(&levels(seed, x, z), y as usize)
}

#[cfg(test)]
mod tests {
    /// n° 114 : une colonne lue a la demande donne les memes densites et le meme sol que la colonne entiere.
    #[test]
    fn colonne_a_la_demande() {
        for seed in [Seed::current(424242), Seed::current(3).with_kind(crate::sekai::GROTTE)] {
            for i in 0..200 {
                let (x, z) = (i * 41 - 4000, (i * 67) % 3001 - 1500);
                let full = column_density(seed, x, z);
                let col = Colonne::new(seed, x, z);
                assert_eq!(col.top(), top(&full), "colonne {x} {z}");
                for (y, d) in full.iter().enumerate() {
                    assert_eq!(col.d(y).to_bits(), d.to_bits(), "colonne {x} {z}, bloc {y}");
                }
            }
        }
    }

    /// n° 114 : sauter les cellules d'air trouve le meme sol que la lecture bloc par bloc.
    #[test]
    fn sol_trouve_en_sautant_l_air() {
        for seed in [Seed::current(424242), Seed::current(7), Seed::current(3).with_kind(crate::sekai::GROTTE)] {
            for i in 0..600 {
                let (x, z) = (i * 37 - 9000, (i * 53) % 4001 - 2000);
                let col = levels(seed, x, z);
                let naive = (0..H).rev().find(|y| at(&col, *y) > 0.0).unwrap_or(0) as i32;
                assert_eq!(top_of(&col), naive, "colonne {x} {z}");
            }
        }
    }

    use super::*;

    /// G66 : les nappes de Minecraft : la lave sous −54, la mer au-dessus du fond, des nappes noyees et seches sous
    /// terre, et des barrieres de roche entre elles.
    #[test]
    fn aquifers_follow_minecraft() {
        let seed = Seed::new(20251, 4);
        assert_eq!(aquifer_mc(seed, 0, 5, 0, -1.0), 2, "la lave du fond");
        let (mut air, mut water, mut lava, mut wall) = (0, 0, 0, 0);
        for x in (-400..400).step_by(7) {
            for z in (-400..400).step_by(7) {
                let d = column_density(seed, x, z);
                let h = top(&d);
                for y in (4..h - 4).step_by(3) {
                    if d[y as usize] > 0.0 {
                        continue;
                    }
                    match aquifer_mc(seed, x, y, z, d[y as usize] as f64) {
                        0 => air += 1,
                        1 => water += 1,
                        2 => lava += 1,
                        _ => wall += 1,
                    }
                }
            }
        }
        assert!(air > water && water > 0 && lava > 0 && wall > 0, "air {air}, eau {water}, lave {lava}, murs {wall}");
    }

    /// E1 : la mer a 127, des fosses aux pics, la densite interpolee qui donne le sommet, la roche-mere en degrade,
    /// les nappes.
    #[test]
    fn the_chikei_shapes_the_land() {
        assert!(peaks_valleys(0.0) == -1.0 && (peaks_valleys(2.0 / 3.0) - 1.0).abs() < 1e-5 && peaks_valleys(1.0).abs() < 1e-5);
        let flat = Shape { offset: 0.0, factor: 4.0, jagged: 0.0 };
        assert_eq!(preliminary(&flat), 127);
        let ocean = shape(&Climate { c: -0.8, ..Default::default() });
        assert!(preliminary(&ocean) < 100, "fosse {}", preliminary(&ocean));
        let peak = shape(&Climate { c: 0.8, e: -1.0, pv: 1.0, ..Default::default() });
        assert!(preliminary(&peak) > 220 && peak.jagged > 0.6, "pic {:?}", peak);
        let river = shape(&Climate { c: 0.2, e: 0.5, pv: -1.0, ..Default::default() });
        assert!(preliminary(&river) < SEA, "fleuve {}", preliminary(&river));
        // Sur une grande etendue : des mers, des terres, des sommets ; le sommet de la densite est continu.
        let (mut wet, mut high, mut n) = (0, 0, 0);
        for i in -20..20 {
            for j in -20..20 {
                let d = column_density(Seed::current(12345), i * 401, j * 397);
                let t = top(&d);
                assert!(t > 40 && t < H as i32 - 60, "sommet {t}");
                wet += (t < SEA) as i32;
                high += (t > 200) as i32;
                n += 1;
            }
        }
        assert!(wet > n / 10 && wet < n * 7 / 10 && high > 0, "mers {wet}, sommets {high} sur {n}");
        let (a, b) = (top(&column_density(Seed::current(7), 100, 100)), top(&column_density(Seed::current(7), 101, 100)));
        assert!((a - b).abs() < 12 && top_at(Seed::current(7), 100, 100) == a);
        // La roche-mere : 80 % en 1, 20 % en 4, rien en 5.
        let count = |y| (0..1000).filter(|k| bedrock(7, *k, y, 0)).count();
        assert!((720..880).contains(&count(1)) && (140..260).contains(&count(4)) && count(5) == 0);
        // Les nappes : lave au fond, la mer sous la mer, sec pres de la surface.
        assert_eq!(aquifer(7, 0, 5, 0, 150), 2);
        assert_eq!(aquifer(7, 0, 120, 0, 110), 1);
        assert_eq!(aquifer(7, 0, 140, 0, 150), 0);
    }
}

