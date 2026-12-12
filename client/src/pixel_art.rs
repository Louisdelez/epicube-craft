//! Les blocs dessines au pixel pres, a la facon des jeux de blocs : une petite gamme de tons par matiere, des amas
//! plutot que des pixels isoles, jamais le ton le plus sombre contre le plus clair, la lumiere en haut a gauche, et des
//! tuiles qui se raccordent d'un bloc a l'autre (et peuvent tourner sans laisser de raccord).
//!
//! Chaque dessin se fait a la resolution demandee (16, 32, 64 ou 128) : la meme composition, avec des amas plus fins a
//! mesure que la resolution monte.

use super::natif::Art;
use super::{color, Pal};
use shared::util::hash;

/// Un nombre au hasard (0 a 1), toujours le meme pour les memes coordonnees.
pub fn rnd(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, 11, seed) & 0xFFFF) as f32 / 65535.0
}

/// Bruit lisse qui se repete sur la tuile : `px` x `py` cases. `u`, `v` vont de 0 a 1 sur la tuile.
pub fn noise2(u: f32, v: f32, px: i32, py: i32, seed: u32) -> f32 {
    let (fx, fy) = (u * px as f32, v * py as f32);
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let at = |i: i32, j: i32| rnd(i.rem_euclid(px), j.rem_euclid(py), seed);
    let a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
    let b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
    a + (b - a) * sy
}

pub fn noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    noise2(u, v, period, period, seed)
}

pub fn fbm(u: f32, v: f32, period: i32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut p) = (0.0, 1.0, 0.0, period);
    for o in 0..octaves {
        sum += noise(u, v, p, seed + o * 31) * amp;
        norm += amp;
        amp *= 0.5;
        p *= 2;
    }
    sum / norm
}

/// La periode du bruit le plus fin : des amas de deux pixels en 16 et en 32, un peu plus gros au-dela.
pub fn fine(res: usize) -> i32 {
    match res {
        0..=16 => 8,
        17..=32 => 16,
        33..=64 => 24,
        _ => 32,
    }
}

/// Une cellule (Worley) qui se repete sur la tuile : la plus proche et l'ecart a la suivante, en unites de tuile.
pub struct Cell {
    pub f1: f32,
    pub f2: f32,
    pub id: u32,
    pub dx: f32,
    pub dy: f32,
}

pub fn cells(u: f32, v: f32, cx: i32, cy: i32, jitter: f32, seed: u32) -> Cell {
    let (w, h) = (1.0 / cx as f32, 1.0 / cy as f32);
    let (ci, cj) = ((u / w).floor() as i32, (v / h).floor() as i32);
    let mut best = Cell { f1: f32::MAX, f2: f32::MAX, id: 0, dx: 0.0, dy: 0.0 };
    for j in cj - 1..=cj + 1 {
        for i in ci - 1..=ci + 1 {
            let (wi, wj) = (i.rem_euclid(cx), j.rem_euclid(cy));
            let px = i as f32 * w + w * (0.5 + (rnd(wi, wj, seed) - 0.5) * jitter);
            let py = j as f32 * h + h * (0.5 + (rnd(wi, wj, seed + 1) - 0.5) * jitter);
            let (dx, dy) = (u - px, v - py);
            let d = (dx * dx + dy * dy).sqrt();
            if d < best.f1 {
                best.f2 = best.f1;
                best = Cell { f1: d, f2: best.f2, id: (wj * cx + wi) as u32, dx, dy };
            } else if d < best.f2 {
                best.f2 = d;
            }
        }
    }
    best
}

fn luma(c: u32) -> f32 {
    ((c >> 16) & 0xFF) as f32 * 0.299 + ((c >> 8) & 0xFF) as f32 * 0.587 + (c & 0xFF) as f32 * 0.114
}

fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// La gamme d'une matiere : les couleurs de sa palette (celles de `chars`), de la plus sombre a la plus claire,
/// completees par des tons intermediaires jusqu'a `n` tons.
pub fn ramp(pal: &Pal, chars: &str, n: usize) -> Vec<u32> {
    let mut r: Vec<u32> = chars.chars().map(|c| color(pal, c) & 0xFF_FFFF).collect();
    r.sort_by(|a, b| luma(*a).total_cmp(&luma(*b)));
    r.dedup();
    while r.len() < n {
        // Le plus grand ecart de clarte recoit un ton au milieu.
        let k = (0..r.len() - 1).max_by(|&i, &j| (luma(r[i + 1]) - luma(r[i])).total_cmp(&(luma(r[j + 1]) - luma(r[j])))).unwrap();
        let m = mix(r[k], r[k + 1], 0.5);
        r.insert(k + 1, m);
    }
    r
}

/// Un dessin en cours : pour chaque pixel, le rang de son ton dans la gamme, sa hauteur et sa brillance.
pub struct Draft {
    pub res: usize,
    pub idx: Vec<u8>,
    pub h: Vec<f32>,
    pub shine: Vec<f32>,
    pub hole: Vec<bool>,
}

impl Draft {
    pub fn new(res: usize) -> Draft {
        let n = res * res;
        Draft { res, idx: vec![0; n], h: vec![0.5; n], shine: vec![0.0; n], hole: vec![false; n] }
    }

    /// Le voisin (`dx`, `dy`) du pixel `i`, la tuile se repetant.
    pub fn at(&self, i: usize, dx: i32, dy: i32) -> usize {
        let r = self.res as i32;
        let (x, y) = ((i as i32 % r + dx).rem_euclid(r), (i as i32 / r + dy).rem_euclid(r));
        (y * r + x) as usize
    }

    /// Range les pixels selon `field` : les plus bas prennent le ton le plus sombre, en respectant les parts de chaque
    /// ton (`shares`, du plus sombre au plus clair).
    pub fn rank(&mut self, field: &[f32], shares: &[f32], first: u8) {
        let mut order: Vec<usize> = (0..field.len()).filter(|i| !self.hole[*i]).collect();
        order.sort_by(|a, b| field[*a].total_cmp(&field[*b]));
        let total: f32 = shares.iter().sum();
        let n = order.len() as f32;
        let (mut acc, mut k) = (0.0, 0usize);
        let mut bound = shares[0] / total * n;
        for (j, i) in order.iter().enumerate() {
            while k + 1 < shares.len() && j as f32 >= bound {
                k += 1;
                acc += shares[k - 1];
                bound = (acc + shares[k]) / total * n;
            }
            self.idx[*i] = first + k as u8;
        }
    }

    /// Les pixels isoles (sans voisin du meme ton) prennent le ton le plus courant autour d'eux. En 16, un voisin en
    /// diagonale suffit ; au-dela, il en faut un par un cote.
    pub fn clean(&mut self, passes: usize) {
        let diag = self.res <= 16;
        for _ in 0..passes {
            let before = self.idx.clone();
            for i in 0..before.len() {
                if self.hole[i] {
                    continue;
                }
                let me = before[i];
                let side = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                let corners = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
                let same = |d: &(i32, i32)| {
                    let j = self.at(i, d.0, d.1);
                    !self.hole[j] && before[j] == me
                };
                if side.iter().any(same) || (diag && corners.iter().any(same)) {
                    continue;
                }
                let mut count = [0u8; 16];
                for d in side {
                    let j = self.at(i, d.0, d.1);
                    if !self.hole[j] {
                        count[before[j] as usize & 15] += 1;
                    }
                }
                let best = (0..16).max_by_key(|k| (count[*k], 16 - (*k as i32 - me as i32).abs())).unwrap();
                if count[best] > 0 {
                    self.idx[i] = best as u8;
                }
            }
        }
    }

    /// Le ton le plus sombre ne touche jamais le plus clair : un ton entre les deux s'intercale.
    pub fn guard(&mut self, lo: u8, hi: u8) {
        let before = self.idx.clone();
        for i in 0..before.len() {
            if before[i] == lo && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| before[self.at(i, d.0, d.1)] == hi) {
                self.idx[i] = lo + 1;
            }
        }
    }

    /// Le dessin, avec les couleurs de `ramp`.
    pub fn art(&self, ramp: &[u32]) -> Art {
        let n = self.res * self.res;
        let mut a = Art::blank(self.res);
        for i in 0..n {
            if self.hole[i] {
                continue;
            }
            a.px[i] = 0xFF00_0000 | ramp[(self.idx[i] as usize).min(ramp.len() - 1)];
            a.h[i] = (self.h[i].clamp(0.0, 1.0) * 255.0).round() as u8;
            a.shine[i] = (self.shine[i].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        a
    }
}

/// Le centre de chaque pixel, en unites de tuile.
pub fn grid(res: usize, mut f: impl FnMut(usize, f32, f32)) {
    for y in 0..res {
        for x in 0..res {
            f(y * res + x, (x as f32 + 0.5) / res as f32, (y as f32 + 0.5) / res as f32);
        }
    }
}

/// Une matiere en amas : `big` la periode des grandes taches, `fine` la part du grain fin, `shares` les parts des
/// tons, la hauteur suivant le ton.
fn blotches(res: usize, seed: u32, big: i32, grain: f32, jitter: f32, shares: &[f32]) -> Draft {
    let mut d = Draft::new(res);
    let p = fine(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let (x, y) = ((i % res) as i32, (i / res) as i32);
        // Le grain au pixel pres s'efface a mesure que la resolution monte : des amas, pas du sable.
        let j = jitter * (16.0 / res as f32).sqrt();
        field[i] = (1.0 - grain) * fbm(u, v, big, 2, seed) + grain * noise(u, v, p, seed + 7) + j * (rnd(x, y, seed + 9) - 0.5);
    });
    d.rank(&field, shares, 0);
    d.clean(2);
    d.guard(0, shares.len() as u8 - 1);
    let top = (shares.len() - 1).max(1) as f32;
    for i in 0..d.idx.len() {
        d.h[i] = 0.25 + 0.6 * d.idx[i] as f32 / top;
    }
    d
}

/// La pierre : de grandes taches grises a peine marquees, quelques amas plus sombres, de rares eclats clairs.
pub fn stone(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "dabc", 5);
    blotches(res, seed, 4, 0.5, 0.18, &[0.07, 0.24, 0.42, 0.21, 0.06]).art(&r)
}

/// La terre : brune, des grumeaux sombres et des grains clairs.
pub fn dirt(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abcd", 5);
    blotches(res, seed, 4, 0.6, 0.22, &[0.07, 0.22, 0.4, 0.23, 0.08]).art(&r)
}

/// L'herbe vue de dessus : un gazon fin, plus vivant que la terre.
pub fn grass(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abcd", 5);
    blotches(res, seed, 4, 0.68, 0.24, &[0.09, 0.24, 0.36, 0.22, 0.09]).art(&r)
}

/// Le sable : fin, clair, a peine grene.
pub fn sand(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abc", 4);
    blotches(res, seed, 4, 0.62, 0.2, &[0.06, 0.3, 0.47, 0.17]).art(&r)
}

/// La neige : presque blanche, de douces ombres bleutees.
pub fn snow(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abc", 4);
    let mut d = blotches(res, seed, 3, 0.35, 0.12, &[0.05, 0.22, 0.45, 0.28]);
    for i in 0..d.idx.len() {
        d.shine[i] = if d.idx[i] == 3 { 0.5 } else { 0.1 };
    }
    d.art(&r)
}

/// Le gravier : des cailloux serres de tons differents, eclaires en haut a gauche, separes d'un joint sombre.
pub fn gravel(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "jabc", 5);
    let mut d = Draft::new(res);
    let px = 1.0 / res as f32;
    grid(res, |i, u, v| {
        let c = cells(u, v, 5, 5, 0.9, seed);
        let gap = c.f2 - c.f1;
        let base = 1 + (rnd(c.id as i32, 3, seed) * 2.99) as i32;
        let lit = -(c.dx + c.dy) / 0.12;
        let k = if gap < px * 0.3 + 0.035 {
            0
        } else {
            (base + if lit > 0.35 { 1 } else if lit < -0.45 { -1 } else { 0 }).clamp(1, 4)
        };
        d.idx[i] = k as u8;
        d.h[i] = if k == 0 { 0.1 } else { 0.4 + 0.5 * (1.0 - (c.f1 / 0.12).min(1.0)) };
    });
    d.clean(1);
    d.art(&r)
}

/// Les paves : de gros cailloux arrondis, chacun eclaire en haut a gauche et ombre en bas a droite, dans un mortier
/// sombre.
pub fn cobble(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "jabc", 5);
    let mut d = Draft::new(res);
    let px = 1.0 / res as f32;
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 4, 4, 0.75, seed);
        let gap = c.f2 - c.f1;
        let rad = 0.16;
        let lit = -(c.dx + c.dy) / rad;
        let tone = rnd(c.id as i32, 5, seed);
        if gap < 0.045 + px * 0.4 {
            d.idx[i] = 0;
            d.h[i] = 0.05;
            field[i] = -1.0;
        } else {
            // Le bord du caillou, du cote de l'ombre, plonge vers le joint.
            let rim = gap < 0.09 + px && lit < 0.0;
            let k = if rim { 1.0 } else { 2.0 + tone * 1.2 + lit.clamp(-1.0, 1.0) * 1.1 + 0.4 * (noise(u, v, fine(res), seed + 3) - 0.5) };
            d.idx[i] = k.round().clamp(1.0, 4.0) as u8;
            d.h[i] = 0.35 + 0.6 * (1.0 - (c.f1 / rad).min(1.0)).sqrt();
        }
    });
    d.clean(2);
    d.art(&r)
}

/// Les veines d'un minerai sur sa pierre : quelques amas de pierres de couleur, chacune avec son bord sombre et son
/// eclat clair en haut a gauche.
pub fn ore(stone: &Art, pal: &Pal, shine: f32, seed: u32) -> Art {
    let res = stone.res;
    let (o, hi, dark) = (color(pal, 'o') | 0xFF00_0000, color(pal, 'h') | 0xFF00_0000, color(pal, 'k') | 0xFF00_0000);
    let mut out = stone.clone();
    // Cinq amas, places loin les uns des autres et loin du bord, pour que la tuile tourne sans couper une pierre.
    let spots: Vec<(f32, f32)> = (0..5)
        .map(|k| {
            let a = k as f32 / 5.0 * std::f32::consts::TAU + rnd(k, 1, seed) * 0.6;
            let rr = if k == 0 { 0.0 } else { 0.22 + rnd(k, 2, seed) * 0.12 };
            (0.5 + rr * a.cos() + (rnd(k, 3, seed) - 0.5) * 0.08, 0.5 + rr * a.sin() + (rnd(k, 4, seed) - 0.5) * 0.08)
        })
        .collect();
    let mut inside = vec![false; res * res];
    grid(res, |i, u, v| {
        for (k, (cx, cy)) in spots.iter().enumerate() {
            let rad = 0.075 + rnd(k as i32, 6, seed) * 0.035;
            let (dx, dy) = (u - cx, v - cy);
            let wob = 0.025 * (noise(u, v, 8, seed + k as u32) - 0.5);
            if (dx * dx + dy * dy).sqrt() + wob < rad {
                inside[i] = true;
            }
        }
    });
    let at = |x: i32, y: i32| inside[((y.rem_euclid(res as i32)) * res as i32 + x.rem_euclid(res as i32)) as usize];
    let w = (res / 16).max(1) as i32;
    for y in 0..res as i32 {
        for x in 0..res as i32 {
            if !at(x, y) {
                continue;
            }
            let i = (y * res as i32 + x) as usize;
            // Le bord en bas a droite s'assombrit ; le haut a gauche s'eclaire.
            let edge_dark = !at(x + w, y) || !at(x, y + w);
            let edge_lit = !at(x - w, y) || !at(x, y - w);
            let (c, h, s) = if edge_dark && !edge_lit {
                (dark, 0.7, shine * 0.3)
            } else if edge_lit && !edge_dark {
                (hi, 0.95, shine)
            } else if edge_lit {
                (o, 0.85, shine * 0.7)
            } else {
                (o, 0.9, shine * 0.8)
            };
            out.px[i] = c;
            out.h[i] = (h * 255.0) as u8;
            out.shine[i] = (s * 255.0) as u8;
        }
    }
    out
}

/// Les planches : quatre lames, chacune avec son fil, un joint sombre dessous et une coupe a un endroit.
pub fn planks(pal: &Pal, chars: &str, res: usize, seed: u32) -> Art {
    let r = ramp(pal, chars, 5);
    let mut d = Draft::new(res);
    let board = res / 4;
    let line = (res / 32).max(1);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let (x, y) = (i % res, i / res);
        let b = y / board;
        let shift = rnd(b as i32, 0, seed) * 0.3 - 0.15;
        field[i] = 0.55 * noise2(u, v, 2, 16, seed + b as u32) + 0.45 * noise2(u, v, 4, res as i32 / 2, seed + 40) + shift;
        let cut = ((rnd(b as i32, 1, seed) * 0.6 + if b % 2 == 0 { 0.1 } else { 0.55 }) * res as f32) as usize % res;
        if y % board >= board - line || (x + res - cut) % res < line {
            d.hole[i] = true;
        }
    });
    d.rank(&field, &[0.12, 0.33, 0.38, 0.17], 1);
    for i in 0..d.idx.len() {
        if d.hole[i] {
            d.hole[i] = false;
            d.idx[i] = 0;
            d.h[i] = 0.1;
        } else {
            let y = i / res;
            // Le haut de chaque lame accroche la lumiere.
            if y % board < line && d.idx[i] < 4 {
                d.idx[i] += 1;
            }
            d.h[i] = 0.5 + 0.1 * d.idx[i] as f32;
        }
    }
    d.clean(1);
    d.art(&r)
}

/// L'ecorce : des cotes verticales, des sillons sombres entre elles.
pub fn bark(pal: &Pal, chars: &str, res: usize, seed: u32) -> Art {
    let r = ramp(pal, chars, 5);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        field[i] = 0.6 * noise2(u, v, 6, 2, seed) + 0.3 * noise2(u, v, 12, 4, seed + 5) + 0.1 * noise2(u, v, fine(res), fine(res) / 2, seed + 9);
    });
    d.rank(&field, &[0.14, 0.24, 0.32, 0.22, 0.08], 0);
    d.clean(2);
    d.guard(0, 4);
    for i in 0..d.idx.len() {
        d.h[i] = 0.2 + 0.18 * d.idx[i] as f32;
    }
    d.art(&r)
}

/// Le bout d'une buche : des cernes autour du coeur, l'ecorce en bordure.
pub fn rings(wood: &Pal, wood_chars: &str, bark_pal: &Pal, bark_chars: &str, res: usize, seed: u32) -> Art {
    let rw = ramp(wood, wood_chars, 4);
    let rb = ramp(bark_pal, bark_chars, 3);
    let mut out = Art::blank(res);
    let border = (res as f32 / 16.0).max(1.0);
    grid(res, |i, u, v| {
        let (x, y) = ((i % res) as f32, (i / res) as f32);
        let e = x.min(y).min(res as f32 - 1.0 - x).min(res as f32 - 1.0 - y);
        let (dx, dy) = (u - 0.5, v - 0.5);
        let d = (dx.abs().powi(3) + dy.abs().powi(3)).powf(1.0 / 3.0) + 0.02 * (noise(u, v, 6, seed) - 0.5);
        let (c, h) = if e < border {
            (rb[if e < border * 0.5 { 0 } else { 1 + (rnd(x as i32, y as i32, seed) * 1.99) as usize }], 0.3)
        } else {
            let ring = d * 9.0;
            let f = ring.fract();
            let k = if f < 0.28 { 0 } else if d < 0.08 { 3 } else if (ring as i32) % 2 == 0 { 2 } else { 1 };
            (rw[k], if k == 0 { 0.45 } else { 0.6 })
        };
        out.px[i] = 0xFF00_0000 | c;
        out.h[i] = (h * 255.0) as u8;
    });
    out
}

/// Le feuillage : des bouquets de feuilles serres, eclaires en haut a gauche, avec des jours entre eux.
pub fn leaves(pal: &Pal, chars: &str, res: usize, seed: u32, holes: bool) -> Art {
    let r = ramp(pal, chars, 5);
    let mut d = Draft::new(res);
    let px = 1.0 / res as f32;
    grid(res, |i, u, v| {
        let c = cells(u, v, 5, 5, 1.0, seed);
        let gap = c.f2 - c.f1;
        let lit = -(c.dx + c.dy) / 0.14;
        let leaf = noise(u, v, fine(res), seed + 4);
        let k = 1.6 + lit.clamp(-1.0, 1.0) * 1.2 + (leaf - 0.5) * 1.6 + rnd(c.id as i32, 2, seed) * 0.6;
        d.idx[i] = k.round().clamp(1.0, 4.0) as u8;
        if gap < 0.03 + px {
            d.idx[i] = 0;
            if holes && noise(u, v, 6, seed + 8) > 0.6 {
                d.hole[i] = true;
            }
        }
        d.h[i] = 0.3 + 0.6 * (1.0 - (c.f1 / 0.14).min(1.0));
    });
    d.clean(2);
    d.art(&r)
}

/// La bordure d'herbe (ou de neige) du flanc d'un bloc : une bande en haut, des brins qui retombent de longueurs
/// differentes, un liseré plus sombre au bout.
pub fn cap(pal: &Pal, res: usize, seed: u32, ragged: bool) -> Art {
    let r = ramp(pal, "dgh", 4);
    let mut out = Art::blank(res);
    let unit = res as f32 / 16.0;
    let cols = 16;
    for x in 0..res {
        let col = x * cols / res;
        let len = if ragged { 2.0 + (rnd(col as i32, 0, seed) * 3.6).floor() } else { 2.0 + (rnd(col as i32, 0, seed) * 1.6).floor() };
        let len_px = (len * unit).round() as usize;
        for y in 0..len_px.min(res) {
            let i = y * res + x;
            let (u, v) = ((x as f32 + 0.5) / res as f32, (y as f32 + 0.5) / res as f32);
            let n = noise(u, v, fine(res), seed + 3);
            let k = if y + (unit.max(1.0) as usize) >= len_px { 0 } else if n > 0.62 { 3 } else if n > 0.35 { 2 } else { 1 };
            out.px[i] = 0xFF00_0000 | r[k];
            out.h[i] = 200;
        }
    }
    out
}

/// L'eau : des rides couchees, claires sur leur crete, quelques eclats. En jeu, deux copies de la tuile glissent l'une
/// sur l'autre (voir `shader.wgsl`) : les cretes se croisent et l'eau bouge.
pub fn water(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abcd", 5);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        // Des rides etirees en largeur, qui ondulent.
        let w = v + 0.05 * (noise(u, v, 3, seed + 2) - 0.5);
        field[i] = 0.55 * noise2(u, w, 3, 9, seed) + 0.3 * noise2(u, w, 6, 18, seed + 5) + 0.15 * noise(u, v, fine(res), seed + 7);
    });
    d.rank(&field, &[0.12, 0.42, 0.3, 0.12, 0.04], 0);
    d.clean(2);
    d.guard(0, 4);
    for i in 0..d.idx.len() {
        d.h[i] = 0.3 + 0.12 * d.idx[i] as f32;
        d.shine[i] = 0.2 + 0.2 * d.idx[i] as f32;
    }
    d.art(&r)
}

/// La lave : une coulee orange, des plaques de croute sombre, des veines jaunes qui brillent. Elle aussi glisse en jeu.
pub fn lava(pal: &Pal, res: usize, seed: u32) -> Art {
    let mut r = ramp(pal, "abcd", 6);
    // Un ton de croute plus sombre que la palette.
    r.insert(0, mix(r[0], 0x3A0E04, 0.45));
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 4, 4, 0.9, seed);
        // Les veines suivent les bords des plaques ; l'interieur des plaques refroidit.
        let vein = 1.0 - ((c.f2 - c.f1) / 0.12).min(1.0);
        field[i] = 0.5 * vein + 0.35 * fbm(u, v, 4, 2, seed + 3) + 0.15 * noise(u, v, fine(res), seed + 6);
    });
    d.rank(&field, &[0.1, 0.18, 0.26, 0.22, 0.14, 0.07, 0.03], 0);
    d.clean(2);
    for i in 0..d.idx.len() {
        d.h[i] = 0.7 - 0.08 * d.idx[i] as f32;
    }
    d.art(&r)
}

/// Un disque du ciel au pixel pres : `tones` du centre au bord, puis un halo en anneaux de plus en plus transparents.
fn disc(res: usize, radius: f32, tones: &[u32], halo: u32, halo_alpha: f32, mut extra: impl FnMut(f32, f32, usize) -> Option<u32>) -> Art {
    let mut out = Art::blank(res);
    let rings = 3.0;
    grid(res, |i, u, v| {
        let (dx, dy) = (u - 0.5, v - 0.5);
        let d = (dx * dx + dy * dy).sqrt();
        if d < radius {
            // Le disque, eclaire en haut a gauche : les tons vont par bandes, du coeur au bord.
            let t = (d / radius + 0.25 * (dx + dy) / radius).clamp(0.0, 0.999);
            let k = (t * tones.len() as f32) as usize;
            let c = extra(u, v, k).unwrap_or(tones[k.min(tones.len() - 1)]);
            out.px[i] = 0xFF00_0000 | c;
        } else if d < 0.5 {
            // Le halo, en anneaux nets (pas de degrade continu, qui ferait flou).
            let t = ((d - radius) / (0.5 - radius)).clamp(0.0, 1.0);
            let step = ((1.0 - t) * rings).ceil() / rings;
            let a = (halo_alpha * step * step * 255.0) as u32;
            if a > 6 {
                out.px[i] = (a << 24) | halo;
            }
        }
    });
    out
}

/// Le soleil : un disque blanc et dore, son halo chaud.
pub fn sun(res: usize) -> Art {
    disc(res, 0.3, &[0xFFFDF0, 0xFFF6C8, 0xFFE68A, 0xFFD24F, 0xF8B53A], 0xFFE9A0, 0.55, |_, _, _| None)
}

/// La lune : un disque gris bleute marque de cratères, un halo pale.
pub fn moon(res: usize) -> Art {
    let tones = [0xF2F4F8, 0xDDE2EA, 0xC6CDD9, 0xAEB7C6];
    disc(res, 0.28, &tones, 0xC8D4F0, 0.3, |u, v, k| {
        let c = cells(u, v, 5, 5, 1.0, 913);
        let r = 0.05 + rnd(c.id as i32, 1, 913) * 0.04;
        if rnd(c.id as i32, 2, 913) < 0.55 && c.f1 < r {
            // Un cratere : son fond plus sombre, son bord eclaire du cote du soleil.
            let lit = -(c.dx + c.dy) > r * 0.5;
            Some(if lit { tones[0] } else { 0x9AA3B4 })
        } else if k == 0 {
            Some(tones[1])
        } else {
            None
        }
    })
}

/// Une touffe d'herbe haute : des brins de hauteurs et de courbures differentes, sombres au pied, clairs a la pointe,
/// le bord gauche de chaque brin eclaire.
pub fn tall_grass(pal: &Pal, chars: &str, res: usize, seed: u32) -> Art {
    let r = ramp(pal, chars, 5);
    let mut out = Art::blank(res);
    let unit = res as f32 / 16.0;
    let width = unit.max(1.0).round() as i32;
    let blades = 11;
    let mut order: Vec<usize> = (0..blades).collect();
    // Les brins du fond d'abord : ceux de devant passent par-dessus.
    order.sort_by(|a, b| rnd(*a as i32, 9, seed).total_cmp(&rnd(*b as i32, 9, seed)));
    for b in order {
        let x0 = (0.06 + 0.88 * (b as f32 + rnd(b as i32, 0, seed) * 0.8) / blades as f32) * res as f32;
        let height = (0.42 + 0.5 * rnd(b as i32, 1, seed)) * res as f32;
        let lean = (rnd(b as i32, 2, seed) - 0.5) * 0.5 * res as f32;
        let steps = height.ceil() as i32;
        for k in 0..steps {
            let t = k as f32 / height;
            // Le brin s'incline de plus en plus vers sa pointe.
            let x = x0 + lean * t * t;
            let y = res as f32 - 1.0 - k as f32;
            // Il s'affine : pleine largeur au pied, un pixel a la pointe.
            let w = if t > 0.7 { 1 } else { width };
            for dx in 0..w {
                let (px, py) = ((x as i32 + dx).clamp(0, res as i32 - 1), y as i32);
                if py < 0 {
                    continue;
                }
                let tone = if t > 0.86 { 4 } else if dx == 0 && t > 0.35 { 3 } else if t > 0.45 { 2 } else if t > 0.15 { 1 } else { 0 };
                let i = py as usize * res + px as usize;
                out.px[i] = 0xFF00_0000 | r[tone];
                out.h[i] = (120.0 + 120.0 * t) as u8;
            }
        }
    }
    out
}

/// Un ton plus clair (`k` > 1, vers un blanc chaud) ou plus sombre (`k` < 1, vers un violet sombre) : les ombres et
/// les lumieres changent un peu de teinte, comme au pinceau.
pub fn shade(c: u32, k: f32) -> u32 {
    if k >= 1.0 {
        mix(c, 0xFFF6DC, (k - 1.0).min(1.0))
    } else {
        mix(mix(c, 0x000000, 1.0 - k), 0x1A1030, (1.0 - k) * 0.35)
    }
}

/// Une gamme tiree d'une seule couleur : `steps` donne la clarte de chaque ton (1 = la couleur), du plus sombre au plus
/// clair. Toutes les teintes d'un bloc teint ont ainsi le meme dessin.
pub fn tints(base: u32, steps: &[f32]) -> Vec<u32> {
    steps.iter().map(|k| shade(base & 0xFF_FFFF, *k)).collect()
}

/// Un petit dessin de 16 (plante, fleur, champignon, pousse) a la resolution demandee. En 16, le dessin tel quel. Au
/// dela, il passe d'abord en 32, ses diagonales rejointes (un coin se remplit quand ses deux voisins sont de la meme
/// couleur), puis chaque forme prend son modele : le bord qui touche le vide s'eclaire du cote de la lumiere (en haut
/// a gauche) et s'assombrit de l'autre. Une tige fine devient claire d'un cote, sombre de l'autre ; jamais d'encre
/// noire autour. En 64 et 128, ces bords gardent la meme epaisseur relative : des aplats nets, pas de grain.
pub fn sprite<S: AsRef<str>>(map: &[S], pal: &Pal, res: usize) -> Art {
    let n = map.len();
    let src: Vec<Option<u32>> = map
        .iter()
        .flat_map(|row| row.as_ref().chars().map(|ch| if ch == '.' { None } else { Some(color(pal, ch) & 0xFF_FFFF) }).collect::<Vec<_>>())
        .collect();
    let mut out = Art::blank(res);
    if res <= n {
        let k = n / res;
        for y in 0..res {
            for x in 0..res {
                if let Some(c) = src[(y * k) * n + x * k] {
                    out.px[y * res + x] = 0xFF00_0000 | c;
                    out.h[y * res + x] = 150;
                }
            }
        }
        return out;
    }
    // Le dessin en 32, les diagonales rejointes.
    let m = 2 * n;
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { None } else { src[y as usize * n + x as usize] };
    let mut g: Vec<Option<u32>> = vec![None; m * m];
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let c = at(x, y);
            let (up, right, left, down) = (at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1));
            let mut quad = [c; 4];
            if left == up && left != down && up != right {
                quad[0] = up;
            }
            if up == right && up != left && right != down {
                quad[1] = right;
            }
            if down == left && down != right && left != up {
                quad[2] = left;
            }
            if right == down && right != up && down != left {
                quad[3] = down;
            }
            for (q, c) in quad.iter().enumerate() {
                g[(y as usize * 2 + q / 2) * m + x as usize * 2 + q % 2] = *c;
            }
        }
    }
    let cell = |x: i32, y: i32| if x < 0 || y < 0 || x >= m as i32 || y >= m as i32 { None } else { g[y as usize * m + x as usize] };
    let k = res / m;
    let e = (k / 2).max(1);
    for y in 0..res {
        for x in 0..res {
            let (cx, cy) = ((x / k) as i32, (y / k) as i32);
            let Some(c) = cell(cx, cy) else { continue };
            let (bx, by) = (x % k, y % k);
            let mut lit = 0;
            if bx < e && cell(cx - 1, cy).is_none() {
                lit += 1;
            }
            if by < e && cell(cx, cy - 1).is_none() {
                lit += 1;
            }
            if bx >= k - e && cell(cx + 1, cy).is_none() {
                lit -= 1;
            }
            if by >= k - e && cell(cx, cy + 1).is_none() {
                lit -= 1;
            }
            let (col, h) = match lit {
                l if l > 0 => (shade(c, 1.18), 0.8),
                l if l < 0 => (shade(c, 0.76), 0.35),
                _ => (c, 0.6),
            };
            out.px[y * res + x] = 0xFF00_0000 | col;
            out.h[y * res + x] = (h * 255.0) as u8;
        }
    }
    out
}

/// Des briques ou des pierres taillees, d'apres leur dessin de 16 (`j` le joint, `c` l'arete eclairee le long du joint
/// du haut et de gauche, `a` l'arete ombree le long du joint du bas, `b` la face) : le joint garde sa place, les aretes
/// restent fines a toutes les resolutions, et la face prend le grain de la pierre (`d`, `a`, `b`, `c` de la palette),
/// en amas.
pub fn bricks<S: AsRef<str>>(map: &[S], pal: &Pal, res: usize, seed: u32) -> Art {
    // Les tons dans l'ordre du dessin (le joint n'est pas toujours le plus sombre : les kuro-renga l'ont rouge).
    let c = |ch: char| color(pal, ch) & 0xFF_FFFF;
    let r = [c('j'), c('d'), c('a'), c('b'), mix(c('b'), c('c'), 0.5), c('c')];
    let rows: Vec<Vec<char>> = map.iter().map(|l| l.as_ref().chars().collect()).collect();
    let at = |x: i32, y: i32| rows[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize];
    // Le grain de la face : du plus sombre (`d`) au plus clair, surtout le ton moyen.
    let face = blotches(res, seed, 4, 0.55, 0.16, &[0.03, 0.2, 0.53, 0.18, 0.06]);
    let mut d = Draft::new(res);
    let unit = (res / 16).max(1);
    let e = (unit / 2).max(1);
    let (lo, hi) = (r.len() as u8 - 5, r.len() as u8 - 1);
    for y in 0..res {
        for x in 0..res {
            let (cx, cy) = ((x / unit) as i32, (y / unit) as i32);
            let (bx, by) = (x % unit, y % unit);
            let i = y * res + x;
            let ch = at(cx, cy);
            // Le grain va du ton 1 (`d`) au dernier (`c`), centre sur `b`.
            let grain = lo + face.idx[i];
            let (k, h) = match ch {
                'j' => (0, 0.1),
                'c' if (at(cx, cy - 1) == 'j' && by < e) || (at(cx - 1, cy) == 'j' && bx < e) => (hi, 0.9),
                'a' if at(cx, cy + 1) == 'j' && by >= unit - e => (lo + 1, 0.55),
                _ => (grain.min(hi - 1), 0.65 + 0.05 * face.idx[i] as f32),
            };
            d.idx[i] = k;
            d.h[i] = h;
        }
    }
    d.art(&r)
}

/// La hauteur de chaque pixel suivant son ton (du fond au sommet).
fn heights(d: &mut Draft, lo: f32, step: f32) {
    for i in 0..d.idx.len() {
        d.h[i] = lo + step * d.idx[i] as f32;
    }
}

/// La fourrure (la laine) : des touffes serrees, chacune eclairee en haut a gauche et ombree en bas a droite, sans jour
/// entre elles. Toute la gamme vient d'une seule couleur : les seize teintes ont le meme dessin.
pub fn wool(base: u32, res: usize, seed: u32) -> Art {
    let r = tints(base, &[0.8, 0.9, 1.0, 1.1, 1.2]);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        // Des boucles de fil : de petites touffes, chacune eclairee en haut a gauche, a peine separees.
        let c = cells(u, v, 6, 6, 0.9, seed);
        let lit = (-(c.dx + c.dy) / 0.09).clamp(-1.0, 1.0);
        field[i] = 0.3 * lit + 0.35 * fbm(u, v, 4, 2, seed + 5) + 0.35 * noise(u, v, fine(res), seed + 3);
    });
    d.rank(&field, &[0.07, 0.21, 0.42, 0.21, 0.09], 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.3, 0.15);
    d.art(&r)
}

/// Le shoji : un treillis de baguettes (trois carreaux sur trois, comme le dessin de 16), eclairees en haut a gauche ;
/// le papier washi translucide (`alpha`), une ombre douce dans le coin de chaque carreau, quelques fibres. `wood` :
/// la baguette ; `paper` : le papier et son ombre.
pub fn shoji(wood: u32, paper: (u32, u32), alpha: u8, res: usize, seed: u32) -> Art {
    let w = [shade(wood, 0.74), wood, shade(wood, 1.28)];
    let mut out = Art::blank(res);
    let unit = (res / 16).max(1);
    let e = (unit / 4).max(1);
    let bar = |x16: usize| matches!(x16, 0 | 5 | 10 | 15);
    for y in 0..res {
        for x in 0..res {
            let (x16, y16, sx, sy) = (x / unit, y / unit, x % unit, y % unit);
            let i = y * res + x;
            let (vx, vy) = (bar(x16), bar(y16));
            if vx || vy {
                // La baguette : son bord eclaire en haut (ou a gauche), son bord ombre en bas (ou a droite). Les
                // baguettes du bord de la tuile se joignent a celles de la tuile voisine : la paire n'a qu'un modele.
                let lead = |p16: usize, s: usize| (p16 != 0 && s < e && unit > 1) || (p16 == 15 && unit == 1);
                let tail = |p16: usize, s: usize| (p16 != 15 && s >= unit - e && unit > 1) || (p16 == 0 && unit == 1);
                let mut lit = 0;
                if vx && !vy {
                    lit += lead(x16, sx) as i32 - tail(x16, sx) as i32;
                } else if vy && !vx {
                    lit += lead(y16, sy) as i32 - tail(y16, sy) as i32;
                } else {
                    // Le croisement : la baguette debout passe devant.
                    lit += lead(x16, sx) as i32 - tail(x16, sx) as i32;
                }
                let k = (1 + lit).clamp(0, 2) as usize;
                out.px[i] = 0xFF00_0000 | w[k];
                out.h[i] = (180 + 30 * k) as u8;
                continue;
            }
            // Le carreau : 4 pixels de 16 de cote, entre deux baguettes.
            let (px, py) = (((x16 % 5) as f32 - 1.0) * unit as f32 + sx as f32 + 0.5, ((y16 % 5) as f32 - 1.0) * unit as f32 + sy as f32 + 0.5);
            let (pu, pv) = (px / (4 * unit) as f32, py / (4 * unit) as f32);
            let (u, v) = ((x as f32 + 0.5) / res as f32, (y as f32 + 0.5) / res as f32);
            let fiber = res >= 32 && noise2(u, v, 3, fine(res) * 2, seed) > 0.78;
            let shadow = pu + pv > 1.45 || fiber;
            out.px[i] = ((alpha as u32) << 24) | (if shadow { paper.1 } else { paper.0 } & 0xFF_FFFF);
            out.h[i] = if shadow { 90 } else { 110 };
        }
    }
    out
}

/// Les tuiles kawara : des ecailles en quinconce, deux rangs par bloc, chacune bombee (eclairee a gauche du milieu,
/// un reflet en haut, son bord bas dans l'ombre), separees par un joint sombre.
pub fn kawara(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "jabc", 5);
    let mut d = Draft::new(res);
    let px = 16.0 / res as f32;
    grid(res, |i, u, v| {
        let course = (v * 2.0).floor();
        let lv = (v * 2.0).fract() * 8.0;
        let lu = (u * 16.0 + course * 4.0).rem_euclid(8.0);
        let id = ((u * 16.0 + course * 4.0) / 8.0).floor().rem_euclid(2.0) as i32 + 2 * course as i32;
        // L'ecaille : un rectangle de 8 x 6, aux coins arrondis (plus en bas qu'en haut).
        let rad = if lv < 3.0 { 1.2 } else { 2.4 };
        let (cx, cy) = (lu.clamp(rad, 8.0 - rad), lv.clamp(rad, 6.0 - rad));
        let out = ((lu - cx).powi(2) + (lv - cy).powi(2)).sqrt() - rad;
        let inside = lv < 6.0 && out < 0.0;
        if !inside {
            d.idx[i] = 0;
            d.h[i] = 0.05;
            return;
        }
        let rim = out > -px.max(0.5);
        let s = lu / 8.0;
        let barrel = 1.0 - ((s - 0.4).abs() * 2.4).min(1.0);
        let gleam = (-((lv - 2.5) / 0.8).powi(2)).exp() * (1.0 - ((s - 0.45).abs() * 2.6).min(1.0));
        let low = ((lv - 3.8) / 2.0).clamp(0.0, 1.0);
        let l = 0.55 * barrel + 0.9 * gleam - 0.5 * low + 0.25 * (noise(u, v, fine(res), seed) - 0.5) + 0.12 * (rnd(id, 1, seed) - 0.5);
        let k = if rim { 1 } else if l > 0.75 { 4 } else if l > 0.42 { 3 } else if l > 0.05 { 2 } else { 1 };
        d.idx[i] = k;
        d.h[i] = 0.4 + 0.12 * k as f32 + 0.1 * barrel;
    });
    d.clean(1);
    d.guard(0, 4);
    d.art(&r)
}

/// La terre labouree : des sillons debout, quatre par bloc, la crete eclairee, le creux sombre, des mottes qui les
/// rompent par endroits.
pub fn farmland(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abc", 5);
    // Le grain de la terre : un ton de plus ou de moins, par amas.
    let mut d = blotches(res, seed, 4, 0.55, 0.2, &[0.25, 0.5, 0.25]);
    grid(res, |i, u, _| {
        // Le profil d'un sillon : le creux, la pente, la crete eclairee, la pente.
        let p = (u * 4.0).fract();
        let off = if p < 0.25 { -2 } else if (0.5..0.75).contains(&p) { 1 } else { 0 };
        let k = (1 + d.idx[i] as i32 + off).clamp(0, 4);
        d.idx[i] = k as u8;
    });
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.15, 0.17);
    d.art(&r)
}

/// La glace : un bleu clair a peine nuance, traverse de longues stries claires en biais (chacune doublee d'un fil
/// plus sombre), comme un reflet sur une surface lisse.
pub fn ice(pal: &Pal, chars: &str, res: usize, seed: u32, streaks: f32) -> Art {
    let r = ramp(pal, chars, 5);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| field[i] = 0.7 * fbm(u, v, 3, 2, seed) + 0.3 * noise(u, v, fine(res) / 2, seed + 4));
    d.rank(&field, &[0.0, 0.3, 0.5, 0.2, 0.0], 0);
    let px = 1.0 / res as f32;
    let w = (1.5 * px).max(0.045);
    grid(res, |i, u, v| {
        // Les stries : des droites u + v = constante, interrompues.
        let t = ((u + v) * 3.0 + 0.15 * noise(u, v, 2, seed + 7)).rem_euclid(1.0);
        let on = noise2(u, v, 3, 3, seed + 9) > 1.0 - streaks;
        if on && t < w * 3.0 {
            d.idx[i] = 4;
        } else if on && t >= w * 3.0 && t < w * 4.5 {
            d.idx[i] = 0;
        }
    });
    d.clean(1);
    for i in 0..d.idx.len() {
        d.h[i] = 0.55 + 0.05 * d.idx[i] as f32;
        d.shine[i] = 0.5 + 0.1 * d.idx[i] as f32;
    }
    d.art(&r)
}

/// La glace tassee : un bleu laiteux, mat, en plaques, que parcourent des failles fines et claires.
pub fn packed_ice(tones: &[u32], crack: u32, res: usize, seed: u32) -> Art {
    let mut r = tones.to_vec();
    r.push(crack);
    let mut d = blotches(res, seed, 3, 0.45, 0.1, &[0.2, 0.5, 0.3]);
    let px = 1.0 / res as f32;
    grid(res, |i, u, v| {
        let c = cells(u, v, 3, 3, 0.9, seed + 2);
        if c.f2 - c.f1 < (0.9 * px).max(0.028) && noise(u, v, 4, seed + 5) > 0.38 {
            d.idx[i] = 3;
            d.h[i] = 0.3;
        }
    });
    d.clean(1);
    d.art(&r)
}

/// Une matiere unie d'une seule couleur (argile, terre cuite, enduit, poudre) : de grandes taches a peine marquees,
/// `steps` la clarte des tons, `grain` la part du grain fin (0 : lisse, 0,7 : une poudre).
pub fn smooth(base: u32, steps: &[f32], shares: &[f32], big: i32, grain: f32, res: usize, seed: u32) -> Art {
    let r = tints(base, steps);
    let d = blotches(res, seed, big, grain, 0.12, shares);
    d.art(&r)
}

/// La terre cuite (suyaki, raku) : une pate mate en taches douces, rayee en travers des traces du tour.
pub fn fired(base: u32, res: usize, seed: u32) -> Art {
    let r = tints(base, &[0.86, 0.93, 1.0, 1.06, 1.12]);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        field[i] = 0.45 * fbm(u, v, 3, 2, seed) + 0.35 * noise2(u, v, 2, 10, seed + 3) + 0.2 * noise(u, v, fine(res), seed + 6);
    });
    d.rank(&field, &[0.06, 0.22, 0.44, 0.2, 0.08], 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.4, 0.06);
    d.art(&r)
}

/// L'argile : une pate grise et douce, petrie en mottes arrondies, eclairees en haut a gauche.
pub fn clay(base: u32, res: usize, seed: u32) -> Art {
    let r = tints(base, &[0.87, 0.94, 1.0, 1.06, 1.12]);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 4, 4, 0.9, seed);
        let lit = (-(c.dx + c.dy) / 0.14).clamp(-1.0, 1.0);
        field[i] = 0.35 * lit + 0.4 * fbm(u, v, 3, 2, seed + 2) + 0.25 * noise(u, v, fine(res), seed + 4);
    });
    d.rank(&field, &[0.06, 0.22, 0.44, 0.2, 0.08], 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.35, 0.1);
    d.art(&r)
}

/// Le tatami : les rangs de jonc tresse (`a`, `b`, le point de chaine `c` qui monte en biais d'un rang a l'autre),
/// chaque rang eclaire en haut et ombre en bas, bordes des deux liseres de tissu `h` (sombre) et `H`. Le dessin de 16
/// donne la composition.
pub fn tatami(map: &[&str], pal: &Pal, res: usize) -> Art {
    let (a, b, c, h, hh) = (color(pal, 'a') & 0xFF_FFFF, color(pal, 'b') & 0xFF_FFFF, color(pal, 'c') & 0xFF_FFFF, color(pal, 'h') & 0xFF_FFFF, color(pal, 'H') & 0xFF_FFFF);
    let rush = [c, mix(c, b, 0.5), b, a, shade(a, 1.1)];
    let cloth = [shade(h, 0.85), h, mix(h, hh, 0.5), hh, shade(hh, 1.15)];
    let mut out = Art::blank(res);
    let unit = (res / 16).max(1);
    for y in 0..res {
        for x in 0..res {
            let (x16, y16, sx, sy) = (x / unit, y / unit, x % unit, y % unit);
            let ch = map[y16].as_bytes()[x16] as char;
            let i = y * res + x;
            let (tones, mut k): (&[u32; 5], i32) = match ch {
                'h' => (&cloth, 1),
                'H' => (&cloth, 3),
                'a' => (&rush, 3),
                'b' => (&rush, 2),
                _ => (&rush, 0),
            };
            if unit >= 2 {
                if matches!(ch, 'h' | 'H') {
                    // Le liseré : un pli clair au bord du jonc, un fil sombre le long de la couture.
                    if ch == 'H' && ((x16 == 1 && sx >= unit - unit / 2) || (x16 == 14 && sx < unit / 2)) {
                        k += 1;
                    }
                    if (x16 == 0 && sx == 0) || (x16 == 15 && sx == unit - 1) {
                        k -= 1;
                    }
                } else {
                    // Le brin : sa face du haut prend la lumiere, celle du bas s'enfonce sous le rang suivant.
                    if sy == 0 && ch != 'c' {
                        k += 1;
                    } else if sy == unit - 1 {
                        k -= 1;
                    }
                    // En 64 et 128, le brin se tord : un petit cran sombre tous les quatre pixels de 16.
                    if unit >= 4 && (x16 + 2 * y16) % 4 == 0 && sx == 0 && ch != 'c' {
                        k -= 1;
                    }
                }
            }
            let k = k.clamp(0, 4) as usize;
            out.px[i] = 0xFF00_0000 | tones[k];
            out.h[i] = (90 + 30 * k) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    /// Les matieres opaques n'ont pas de trou, gardent la meme couleur moyenne d'une resolution a l'autre, et se
    /// raccordent : l'ecart entre le bord droit et le bord gauche n'est pas plus marque qu'entre deux colonnes voisines.
    #[test]
    fn tuiles_sans_raccord() {
        type Make = fn(usize) -> Art;
        let all: [(&str, Make); 25] = [
            ("fourrure", |r| wool(0xCDB596, r, 99)),
            ("laine blanche", |r| wool(shared::dyes::WOOL_RGB[0], r, 99)),
            ("laine noire", |r| wool(shared::dyes::WOOL_RGB[15], r, 99)),
            ("shoji", |r| shoji(0x5A3A28, (0xF2E9D8, 0xE0D4BC), 120, r, 91)),
            ("kawara", |r| kawara(KAWARA_PAL, r, 92)),
            ("labour", |r| farmland(FARMLAND_PAL, r, 67)),
            ("glace", |r| ice(ICE_PAL, "abc", r, 65, 0.5)),
            ("glace tassee", |r| packed_ice(&[0x8EB4D8, 0x98BCE0, 0xA4C4E4], 0xE8F2FC, r, 166)),
            ("glace bleue", |r| ice(&[('a', 0x4E86D8), ('b', 0x5A92E0), ('c', 0x689CE8), ('d', 0xB8E0FF)], "abcd", r, 167, 0.45)),
            ("poudreuse", |r| smooth(0xE6EEF6, &[0.93, 0.97, 1.0, 1.03, 1.06], &[0.06, 0.24, 0.42, 0.2, 0.08], 3, 0.6, r, 168)),
            ("nendo", |r| clay(0xA1A6B3, r, 181)),
            ("suyaki", |r| fired(0x985E44, r, 183)),
            ("shikkui", |r| smooth(shared::dyes::CONCRETE_RGB[0], &[0.95, 1.0, 1.04], &[0.2, 0.62, 0.18], 3, 0.25, r, 640)),
            ("poudre", |r| smooth(shared::dyes::POWDER_RGB[15], &[0.86, 0.93, 1.0, 1.07, 1.14], &[0.07, 0.23, 0.4, 0.22, 0.08], 4, 0.72, r, 530)),
            ("tatami", |r| tatami(&TATAMI, TATAMI_PAL, r)),
            ("briques", |r| bricks(&STONE_BRICKS, ISHIGAKI_PAL, r, 305)),
            ("pierre", |r| stone(STONE_PAL, r, 31)),
            ("terre", |r| dirt(DIRT_PAL, r, 21)),
            ("herbe", |r| grass(GRASS_PAL, r, 11)),
            ("sable", |r| sand(SAND_PAL, r, 61)),
            ("gravier", |r| gravel(GRAVEL_PAL, r, 63)),
            ("paves", |r| cobble(WALL_PAL, r, 56)),
            ("neige", |r| snow(SNOW_PAL, r, 26)),
            ("eau", |r| super::water(WATER_PAL, r, 7)),
            ("lave", |r| super::lava(LAVA_PAL, r, 73)),
        ];
        let lum = |c: u32| ((c >> 16) & 0xFF) as f64 * 0.299 + ((c >> 8) & 0xFF) as f64 * 0.587 + (c & 0xFF) as f64 * 0.114;
        for (name, make) in all {
            let base = make(16).px.iter().map(|c| lum(*c)).sum::<f64>() / 256.0;
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                assert!(a.px.iter().all(|p| *p != 0), "{name} en {res} : un trou");
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                assert!((mean - base).abs() < 10.0, "{name} en {res} : {mean} contre {base} en 16");
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                // La moyenne de tous les ecarts entre deux colonnes (ou deux lignes) voisines.
                let inner = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let inner_r = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                // Les briques, les tuiles et les treillis ont leurs joints : au bord, l'ecart n'y depasse pas celui du
                // joint le plus marque a l'interieur.
                let (inner, inner_r) = if JOINTS.contains(&name) {
                    let cols = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).fold(0.0, f64::max);
                    let lines = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).fold(0.0, f64::max);
                    (cols / 2.2, lines / 2.2)
                } else {
                    (inner, inner_r)
                };
                assert!(seam <= inner * 2.2 + 40.0 && rows <= inner_r * 2.2 + 40.0, "{name} en {res} : raccord {seam} / {rows} contre {inner} / {inner_r}");
            }
        }
    }

    /// Les dessins a joints ou a sillons (voir `tuiles_sans_raccord`).
    const JOINTS: [&str; 5] = ["shoji", "kawara", "tatami", "briques", "labour"];

    /// Une planche pour juger les dessins : par ligne, une matiere ; en colonnes, le dessin en 16, 32, 64 et 128 (chacun
    /// agrandi a 128), puis neuf tuiles de 32 cote a cote (raccords), puis le dessin tourne d'un quart (variantes).
    /// ART=fichier.png cargo test -p client --lib pixel_art_planche -- --ignored
    #[test]
    #[ignore]
    fn pixel_art_planche() {
        let Ok(path) = std::env::var("ART") else { return };
        type Make = Box<dyn Fn(usize) -> Art>;
        let wood = &[('a', 0x6E4A2E), ('b', 0x8A6040), ('c', 0xA87A52), ('d', 0xC29464)];
        let barkp = &[('a', 0x3E2A1C), ('b', 0x553A26), ('c', 0x6B4B32), ('d', 0x7F5C3E)];
        let leafp = &[('a', 0x2E5E22), ('b', 0x3F7A2C), ('c', 0x52933A), ('d', 0x6AAE4A)];
        let rows: Vec<(&str, Make)> = vec![
            ("pierre", Box::new(|r| stone(STONE_PAL, r, 31))),
            ("terre", Box::new(|r| dirt(DIRT_PAL, r, 21))),
            ("herbe", Box::new(|r| grass(GRASS_PAL, r, 11))),
            ("flanc", Box::new(|r| dirt(DIRT_PAL, r, 21).over(&cap(CAP_GRASS, r, 17, true)))),
            ("sable", Box::new(|r| sand(SAND_PAL, r, 61))),
            ("gravier", Box::new(|r| gravel(GRAVEL_PAL, r, 63))),
            ("paves", Box::new(|r| cobble(WALL_PAL, r, 56))),
            ("neige", Box::new(|r| snow(SNOW_PAL, r, 26))),
            ("diamant", Box::new(|r| ore(&stone(STONE_PAL, r, 31), DIAMOND_PAL, 1.0, 5))),
            ("fer", Box::new(|r| ore(&stone(STONE_PAL, r, 31), IRON_PAL, 0.6, 9))),
            ("planches", Box::new(move |r| planks(wood, "abcd", r, 3))),
            ("ecorce", Box::new(move |r| bark(barkp, "abcd", r, 4))),
            ("cernes", Box::new(move |r| rings(wood, "abcd", barkp, "abc", r, 5))),
            ("feuilles", Box::new(move |r| leaves(leafp, "abcd", r, 6, true))),
            ("eau", Box::new(|r| super::water(WATER_PAL, r, 7))),
            ("lave", Box::new(|r| super::lava(LAVA_PAL, r, 73))),
            ("herbe haute", Box::new(|r| super::tall_grass(SUSUKI_PAL, "gh", r, 43))),
            ("soleil", Box::new(super::sun)),
            ("lune", Box::new(super::moon)),
            ("tanpopo", Box::new(|r| super::sprite(&F_TANPOPO, F_TANPOPO_PAL, r))),
            ("tsubaki", Box::new(|r| super::sprite(&F_TSUBAKI, F_TSUBAKI_PAL, r))),
            ("kikyo", Box::new(|r| super::sprite(&F_KIKYO, F_KIKYO_PAL, r))),
            ("higanbana", Box::new(|r| super::sprite(&HIGANBANA, HIGANBANA_PAL, r))),
            ("riz", Box::new(|r| super::sprite(&RICE, RICE_RIPE, r))),
            ("daikon", Box::new(|r| super::sprite(&DAIKON, DAIKON_RIPE, r))),
            ("soja", Box::new(|r| super::sprite(&SOY_PLANT, SOY_GREEN, r))),
            ("the", Box::new(|r| super::sprite(&TEA_BUSH, TEA_READY, r))),
            ("pousse", Box::new(|r| super::sprite(&SAKURA, SAKURA_PAL, r))),
            ("shiitake", Box::new(|r| super::sprite(&SHIITAKE, SHIITAKE_PAL, r))),
            ("benitengu", Box::new(|r| super::sprite(&BENITENGU, BENITENGU_PAL, r))),
            ("fourrure", Box::new(|r| super::wool(0xCDB596, r, 99))),
            ("laine blanche", Box::new(|r| super::wool(shared::dyes::WOOL_RGB[0], r, 99))),
            ("laine rouge", Box::new(|r| super::wool(shared::dyes::WOOL_RGB[14], r, 99))),
            ("laine noire", Box::new(|r| super::wool(shared::dyes::WOOL_RGB[15], r, 99))),
            ("shoji", Box::new(|r| super::shoji(0x5A3A28, (0xF2E9D8, 0xE0D4BC), 255, r, 91))),
            ("kawara", Box::new(|r| super::kawara(KAWARA_PAL, r, 92))),
            ("labour", Box::new(|r| super::farmland(FARMLAND_PAL, r, 67))),
            ("glace", Box::new(|r| super::ice(ICE_PAL, "abc", r, 65, 0.5))),
            ("glace tassee", Box::new(|r| super::packed_ice(&[0x8EB4D8, 0x98BCE0, 0xA4C4E4], 0xE8F2FC, r, 66))),
            ("glace bleue", Box::new(|r| super::ice(&[('a', 0x4E86D8), ('b', 0x5A92E0), ('c', 0x689CE8), ('d', 0xB8E0FF)], "abcd", r, 67, 0.6))),
            ("poudreuse", Box::new(|r| super::smooth(0xE6EEF6, &[0.93, 0.97, 1.0, 1.03, 1.06], &[0.06, 0.24, 0.42, 0.2, 0.08], 3, 0.6, r, 68))),
            ("nendo", Box::new(|r| super::clay(0xA1A6B3, r, 181))),
            ("suyaki", Box::new(|r| super::fired(0x985E44, r, 183))),
            ("raku bleu", Box::new(|r| super::fired(shared::dyes::TERRACOTTA_RGB[11], r, 184))),
            ("shikkui", Box::new(|r| super::smooth(shared::dyes::CONCRETE_RGB[1], &[0.95, 1.0, 1.04], &[0.2, 0.62, 0.18], 3, 0.25, r, 640))),
            ("poudre", Box::new(|r| super::smooth(shared::dyes::POWDER_RGB[1], &[0.86, 0.93, 1.0, 1.07, 1.14], &[0.07, 0.23, 0.4, 0.22, 0.08], 4, 0.72, r, 530))),
            ("tatami", Box::new(|r| super::tatami(&TATAMI, TATAMI_PAL, r))),
            ("ishigaki", Box::new(|r| super::bricks(&STONE_BRICKS, ISHIGAKI_PAL, r, 305))),
            ("briques oya", Box::new(|r| super::bricks(&SMALL_BRICKS, OYA_BRICK_PAL, r, 329))),
            ("briques kuro", Box::new(|r| super::bricks(&SMALL_BRICKS, KURO_PAL, r, 399))),
            ("carreaux", Box::new(|r| super::bricks(&SLATE_TILES, SLATE_BRICK_PAL, r, 375))),
        ];
        let only = std::env::var("ART_FILTRE").unwrap_or_default();
        let rows: Vec<(&str, Make)> = rows.into_iter().filter(|(n, _)| only.is_empty() || only.split(',').any(|o| n.starts_with(o))).collect();
        let cell = 128usize;
        let cols = 6;
        let (w, h) = (cols * (cell + 6), rows.len() * (cell + 6));
        let mut out = vec![40u8; w * h * 4];
        let mut put = |cx: usize, cy: usize, x: usize, y: usize, c: u32| {
            let o = ((cy * (cell + 6) + y) * w + cx * (cell + 6) + x) * 4;
            let a = (c >> 24) as u8;
            if a > 0 {
                out[o..o + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
            }
        };
        for (row, (_, make)) in rows.iter().enumerate() {
            for (col, res) in [16, 32, 64, 128].iter().enumerate() {
                let a = make(*res);
                let k = cell / res;
                for y in 0..cell {
                    for x in 0..cell {
                        put(col, row, x, y, a.px[(y / k) * res + x / k]);
                    }
                }
            }
            let a = make(32);
            let t = a.turned();
            for y in 0..cell {
                for x in 0..cell {
                    // Neuf tuiles de 32 reduites de moitie... non : trois par trois a 42 pixels, au plus proche.
                    let (sx, sy) = ((x * 96 / cell) % 32, (y * 96 / cell) % 32);
                    put(4, row, x, y, a.px[sy * 32 + sx]);
                    // Variantes : la tuile, puis tournee, en damier.
                    let (bx, by) = (x * 64 / cell, y * 64 / cell);
                    let src = if ((bx / 32) + (by / 32)) % 2 == 0 { &a } else { &t };
                    put(5, row, x, y, src.px[(by % 32) * 32 + bx % 32]);
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}
