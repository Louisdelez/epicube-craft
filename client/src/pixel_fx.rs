//! Le feu anime et les dessins des particules, au pixel pres comme les blocs (`pixel_art`).
//!
//! - Le feu (et l'onibi, sa flamme bleue) : seize images qui bouclent, des langues de flamme qui montent ; le shader
//!   passe d'une image a la suivante (`FRAMES` images par seconde). La premiere image sert aussi de tuile du bloc.
//! - Les particules : de petits dessins de 16 x 16 points, la plupart en gris que la couleur de la particule teinte
//!   (fumees, gouttes, etincelles, feuilles...), quelques-uns en couleur (flammes, coeurs, lave). La fumee a huit
//!   tailles : la particule passe de la plus grande a la plus petite en se dissipant.

use super::art::noise2;
use super::natif::Art;

/// Les seize images du feu (rangee 26 de la quatrieme page, libre jusque-la).
pub const FIRE0: shared::blocks::Tile = 3904;
/// Les seize images de l'onibi, a la suite.
pub const ONIBI0: shared::blocks::Tile = 3920;
/// Le nombre d'images, autant par seconde : une boucle par seconde.
pub const FRAMES: shared::blocks::Tile = 16;
/// Les dessins des particules (rangee 27).
pub const SPRITE0: shared::blocks::Tile = 3936;

/// Les tons du feu, du plus sombre (le bout des langues) au plus clair (le coeur, en bas).
pub const FIRE_TONES: [u32; 5] = [0x9A2410, 0xD8461A, 0xF07A22, 0xF8B23A, 0xFFE58A];
/// Ceux de l'onibi, le feu follet bleu.
pub const ONIBI_TONES: [u32; 5] = [0x1C3E9A, 0x2E6AD8, 0x4C9CF0, 0x6FC8FF, 0xE4F6FF];

/// Une image du feu a la resolution `res` : la chaleur baisse en montant ; des langues de hauteurs differentes, et un
/// bruit qui monte d'une periode entiere par boucle (l'image `FRAMES` est l'image 0 : l'animation boucle sans saut).
pub fn fire(tones: [u32; 5], res: usize, frame: u32, seed: u32) -> Art {
    let n = res;
    let phase = frame as f32 / FRAMES as f32;
    let mut cls = vec![0u8; n * n];
    for y in 0..n {
        for x in 0..n {
            let u = (x as f32 + 0.5) / n as f32;
            let v = (y as f32 + 0.5) / n as f32;
            let h = 1.0 - v;
            // La hauteur des langues change lentement (deux battements par boucle).
            let tongue = noise2(u, phase, 6, 2, seed).powf(0.8);
            let top = 0.42 + 0.66 * tongue;
            let base = 1.0 - h / top;
            // Les volutes montent : une et deux periodes par boucle.
            let rise1 = noise2(u, v + phase, 6, 4, seed + 1);
            let rise2 = noise2(u, v + phase * 2.0, 12, 8, seed + 2);
            let heat = base * 1.1 + (rise1 - 0.5) * 0.7 + (rise2 - 0.5) * 0.3 + if y + 1 == n { 0.3 } else { 0.0 };
            cls[y * n + x] = match heat {
                h if h < 0.1 => 0,
                h if h < 0.26 => 1,
                h if h < 0.45 => 2,
                h if h < 0.64 => 3,
                h if h < 0.84 => 4,
                _ => 5,
            };
        }
    }
    clean(&mut cls, n);
    let mut out = Art::blank(n);
    for i in 0..n * n {
        if cls[i] > 0 {
            out.px[i] = 0xFF00_0000 | tones[cls[i] as usize - 1];
            out.h[i] = 90 + cls[i] * 30;
        }
    }
    out
}

/// Un pixel sans voisin de sa classe prend la classe la plus courante autour de lui (pas de point isole).
fn clean(cls: &mut [u8], n: usize) {
    let src = cls.to_vec();
    for y in 0..n {
        for x in 0..n {
            let me = src[y * n + x];
            let near: Vec<u8> = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                .iter()
                .filter_map(|(dx, dy)| {
                    let (a, b) = (x as i32 + dx, y as i32 + dy);
                    (a >= 0 && b >= 0 && a < n as i32 && b < n as i32).then(|| src[b as usize * n + a as usize])
                })
                .collect();
            if near.contains(&me) {
                continue;
            }
            let mut best = (0, me);
            for c in &near {
                let k = near.iter().filter(|d| *d == c).count();
                if k > best.0 {
                    best = (k, *c);
                }
            }
            cls[y * n + x] = best.1;
        }
    }
}

/// Les dessins des particules, dans l'ordre de leurs tuiles (a partir de `SPRITE0`).
pub mod s {
    /// La fumee, de la plus petite (0) a la plus grande (7).
    pub const PUFF: shared::blocks::Tile = 0;
    pub const FLAME: shared::blocks::Tile = 8;
    pub const SOUL: shared::blocks::Tile = 9;
    /// Une flamme grise que la couleur de la particule teinte.
    pub const FLAME_GRAY: shared::blocks::Tile = 10;
    pub const LAVA: shared::blocks::Tile = 11;
    pub const DRIP: shared::blocks::Tile = 12;
    pub const SPLASH: shared::blocks::Tile = 13;
    pub const BUBBLE: shared::blocks::Tile = 14;
    pub const HEART: shared::blocks::Tile = 15;
    pub const DARK_HEART: shared::blocks::Tile = 16;
    pub const NOTE: shared::blocks::Tile = 17;
    pub const SPARK: shared::blocks::Tile = 18;
    pub const SWIRL: shared::blocks::Tile = 19;
    pub const LEAF: shared::blocks::Tile = 20;
    pub const PETAL: shared::blocks::Tile = 21;
    pub const GLYPH: shared::blocks::Tile = 22;
    pub const SNOW: shared::blocks::Tile = 23;
    pub const ASH: shared::blocks::Tile = 24;
    pub const COUNT: shared::blocks::Tile = 25;
}

const D: u32 = 0x8A8A8A;
const M: u32 = 0xB4B4B4;
const L: u32 = 0xDADADA;
const W: u32 = 0xFFFFFF;

/// Un dessin de 16 x 16 points (0 : transparent).
type Grid = [[u32; 16]; 16];

fn from_map(map: &[&str; 16], pal: &[(char, u32)]) -> Grid {
    let mut g = [[0u32; 16]; 16];
    for (y, row) in map.iter().enumerate() {
        for (x, ch) in row.chars().enumerate().take(16) {
            if let Some((_, c)) = pal.iter().find(|(k, _)| *k == ch) {
                g[y][x] = *c;
            }
        }
    }
    g
}

/// Un dessin fait point par point : `f(x, y)` en coordonnees centrees (le milieu du dessin est en 7,5).
fn paint(f: impl Fn(f32, f32) -> u32) -> Grid {
    let mut g = [[0u32; 16]; 16];
    for (y, row) in g.iter_mut().enumerate() {
        for (x, c) in row.iter_mut().enumerate() {
            *c = f(x as f32 - 7.5, y as f32 - 7.5);
        }
    }
    g
}

/// Le dessin a la resolution de l'atlas : chaque point devient un carre de `res / 16` pixels.
fn grow(g: &Grid, res: usize) -> Art {
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let c = g[y * 16 / res][x * 16 / res];
            if c != 0 {
                out.px[y * res + x] = 0xFF00_0000 | c;
                out.h[y * res + x] = 160;
            }
        }
    }
    out
}

/// Une bouffee de fumee de rayon `r` (en points) : bord ombre en bas a droite, eclat en haut a gauche, contour un peu
/// irregulier.
fn puff(k: shared::blocks::Tile) -> Grid {
    let r = [0.8, 1.6, 2.6, 3.0, 3.6, 4.2, 4.9, 5.6][k as usize];
    paint(|x, y| {
        let d = (x * x + y * y).sqrt();
        let sector = ((y.atan2(x) / std::f32::consts::TAU + 0.5) * 8.0) as i32;
        let wob = 1.0 + (super::art::rnd(sector, k as i32, 77) - 0.5) * 0.22 * (k as f32 / 7.0);
        let r = r * wob;
        if d > r {
            return 0;
        }
        let lit = -(x + y) / (r * 1.42);
        if d > r - 1.0 {
            if x + y > 0.0 { D } else { M }
        } else if lit > 0.35 && k > 1 {
            W
        } else if lit < -0.3 && k > 2 {
            M
        } else {
            L
        }
    })
}

const FLAME_MAP: [&str; 16] = [
    "................",
    "........r.......",
    ".......rr.......",
    ".......ror......",
    "......roor......",
    "......royor.....",
    ".....rooyor.....",
    ".....royyor.....",
    "....rooyyoor....",
    "....royywyor....",
    "....roywwyor....",
    "....roywwyor....",
    ".....roywyor....",
    "......ryyyr.....",
    ".......rrr......",
    "................",
];

const HEART_MAP: [&str; 16] = [
    "................",
    "................",
    "..kkkk...kkkk...",
    ".krrrrk.krrrrk..",
    "krrwwrrkrrrrrrk.",
    "krwwrrrrrrrrrrk.",
    "krwrrrrrrrrrrrk.",
    "krrrrrrrrrrrrrk.",
    ".krrrrrrrrrrrk..",
    "..krrrrrrrrrk...",
    "...krrrrrrrk....",
    "....krrrrrk.....",
    ".....krrrk......",
    "......krk.......",
    ".......k........",
    "................",
];

const NOTE_MAP: [&str; 16] = [
    "................",
    ".........dd.....",
    ".........dldd...",
    ".........dlwld..",
    ".........dl.dld.",
    ".........dl..dd.",
    ".........dl.....",
    ".........dl.....",
    ".........dl.....",
    "......dddll.....",
    ".....dlllll.....",
    "....dlwllll.....",
    "....dlllll......",
    ".....dddd.......",
    "................",
    "................",
];

const GLYPH_MAP: [&str; 16] = [
    "................",
    "................",
    "................",
    ".....ll..ll.....",
    "......w..w......",
    "......wwww......",
    "......w..w......",
    ".......ww.......",
    ".......ww.......",
    "......w..w......",
    ".....ll..ll.....",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// Le dessin `k` des particules (voir `s`) a la resolution `res`.
pub fn sprite(k: shared::blocks::Tile, res: usize) -> Art {
    let gray = [('d', D), ('m', M), ('l', L), ('w', W)];
    let g = match k {
        0..=7 => puff(k),
        s::FLAME => from_map(&FLAME_MAP, &[('r', 0xC8401A), ('o', 0xF08A26), ('y', 0xFFC848), ('w', 0xFFF4C0)]),
        s::SOUL => from_map(&FLAME_MAP, &[('r', 0x2456C0), ('o', 0x4CA0F0), ('y', 0x8CDCFF), ('w', 0xE8FAFF)]),
        s::FLAME_GRAY => from_map(&FLAME_MAP, &[('r', D), ('o', M), ('y', L), ('w', W)]),
        s::LAVA => paint(|x, y| {
            let d = (x * x + y * y).sqrt();
            match d {
                d if d < 1.0 => 0xFFF0A0,
                d if d < 2.0 => 0xFFC040,
                d if d < 3.0 => 0xF07A22,
                d if d < 3.6 => 0xB8341A,
                _ => 0,
            }
        }),
        s::DRIP => paint(|x, y| {
            let (cy, r) = (2.0, 2.9);
            let d = (x * x + (y - cy) * (y - cy)).sqrt();
            let tip = y > -3.5 && y < cy && x.abs() < (y + 3.5) / (cy + 3.5) * r * 0.9;
            if d >= r && !tip {
                return 0;
            }
            if x < -0.5 && y > cy - 2.0 && y < cy + 0.5 && x > -2.5 {
                W
            } else if d > r - 1.0 && (x > 0.0 || y > cy) {
                M
            } else {
                L
            }
        }),
        s::SPLASH => paint(|x, y| {
            let drops = [(-3.0, -1.0), (2.5, -3.0), (0.5, 2.5)];
            for (k, (cx, cy)) in drops.iter().enumerate() {
                let (dx, dy) = (x - cx, y - cy);
                if dx.abs() < 1.0 && dy.abs() < 1.0 {
                    return if dx < 0.0 && dy < 0.0 && k != 2 { W } else { L };
                }
            }
            0
        }),
        s::BUBBLE => paint(|x, y| {
            let d = (x * x + y * y).sqrt();
            if d > 2.6 && d < 3.7 {
                if x + y < -2.5 { W } else { L }
            } else if (x + 1.0).abs() < 0.6 && (y + 1.0).abs() < 0.6 {
                W
            } else {
                0
            }
        }),
        s::HEART => from_map(&HEART_MAP, &[('k', 0x8A1020), ('r', 0xE0303A), ('w', 0xFF9AA0)]),
        s::DARK_HEART => from_map(&HEART_MAP, &[('k', 0x2A0610), ('r', 0x6E1220), ('w', 0x9C2C3C)]),
        s::NOTE => from_map(&NOTE_MAP, &gray),
        s::SPARK => paint(|x, y| {
            let (a, b) = ((x + 0.5).abs(), (y + 0.5).abs());
            let (a, b) = (a.round(), b.round());
            let on = (b == 0.0 && a <= 5.0) || (a == 0.0 && b <= 5.0) || a + b <= 2.0;
            match () {
                _ if !on => 0,
                _ if a + b <= 1.0 => W,
                _ if a + b <= 3.0 => L,
                _ => M,
            }
        }),
        s::SWIRL => paint(|x, y| {
            let (a, b) = ((x + 0.5).round(), (y + 0.5).round());
            let on = (a.abs() == b.abs() && a.abs() <= 2.0) || (a == 0.0 && b.abs() <= 1.0) || (b == 0.0 && a.abs() <= 1.0);
            match () {
                _ if !on => 0,
                _ if a == 0.0 && b == 0.0 => W,
                _ if a.abs() + b.abs() <= 2.0 => L,
                _ => M,
            }
        }),
        s::LEAF | s::PETAL => {
            let (la, lb) = if k == s::LEAF { (5.2, 2.4) } else { (3.8, 2.8) };
            paint(move |x, y| {
                let a = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
                let b = (x - y) * std::f32::consts::FRAC_1_SQRT_2;
                let e = (a / la).powi(2) + (b / lb).powi(2);
                if e > 1.0 {
                    0
                } else if k == s::LEAF && b.abs() < 0.5 {
                    M
                } else if e > 0.55 && a + b > 0.0 {
                    D
                } else if a + b < -2.0 {
                    W
                } else {
                    L
                }
            })
        }
        s::GLYPH => from_map(&GLYPH_MAP, &gray),
        s::SNOW => paint(|x, y| {
            let (a, b) = ((x + 0.5).round(), (y + 0.5).round());
            let on = (a == 0.0 && b.abs() <= 3.0) || (b == 0.0 && a.abs() <= 3.0) || (a.abs() == b.abs() && a.abs() <= 2.0);
            match () {
                _ if !on => 0,
                _ if a.abs() + b.abs() <= 1.0 => W,
                _ => L,
            }
        }),
        _ => paint(|x, y| {
            // La cendre : trois points en equerre.
            let (a, b) = ((x + 0.5).round(), (y + 0.5).round());
            match (a, b) {
                (0.0, 0.0) | (1.0, 0.0) => L,
                (0.0, 1.0) => M,
                _ => 0,
            }
        }),
    };
    grow(&g, res)
}

/// Les couleurs d'une torche : sa flamme (du coeur pale au bord sombre), sa bague laquee (claire, sombre) et son
/// manche de bois (clair, moyen, sombre).
pub struct Torch {
    pub flame: [u32; 4],
    pub ring: [u32; 2],
    pub wood: [u32; 3],
}

/// La torche ordinaire (bonbori) : flamme jaune, bague de laque rouge.
pub const TORCH: Torch = Torch { flame: [0xFFF6C8, 0xFFD24A, 0xF59A2A, 0xC8501A], ring: [0xB0302A, 0x7A1E1A], wood: [0x8A6038, 0x6A4628, 0x4A301C] };
/// La torche de cuivre : flamme verte, bague de cuivre.
pub const COPPER: Torch = Torch { flame: [0xE6FFF0, 0x8CF0B4, 0x3FD98C, 0x1E9A5C], ring: [0xD07A44, 0x8E4A26], wood: [0x8A6038, 0x6A4628, 0x4A301C] };
/// La lanterne d'onibi : flamme bleue, bague d'indigo.
pub const SOUL: Torch = Torch { flame: [0xE8FAFF, 0x8CDCFF, 0x4CA0F0, 0x2456C0], ring: [0x3E4E7E, 0x26304E], wood: [0x6A4E3A, 0x4E382A, 0x34241A] };
/// La petite ampoule du voyant, allumee et eteinte.
/// Le voyant : une petite ampoule rouge sur un pied d'acier.
pub const SIGNAL_ON: Torch = Torch { flame: [0xFFEAE0, 0xFF9A7A, 0xFF4A30, 0xC02A1A], ring: [0x5A5E66, 0x3A3D44], wood: [0xA4AAB2, 0x7C828A, 0x565B63] };
pub const SIGNAL_OFF: Torch = Torch { flame: [0x9A7A74, 0x7E4A44, 0x64302C, 0x4A2220], ring: [0x5A5E66, 0x3A3D44], wood: [0xA4AAB2, 0x7C828A, 0x565B63] };

/// Une torche a la facon des jeux de blocs : un baton de deux points de large au milieu de la tuile (colonnes 7 et 8
/// sur 16), sa flamme en haut (lignes 6 et 7), une bague, puis le manche jusqu'en bas. Le modele 3D lit ces colonnes
/// sur ses quatre flancs, la flamme sur son dessus.
pub fn torch(c: &Torch, res: usize) -> Art {
    let mut out = Art::blank(res);
    let k = res as f32 / 16.0;
    for y in 0..res {
        for x in 0..res {
            let gx = (x as f32 + 0.5) / k;
            let gy = (y as f32 + 0.5) / k;
            if !(7.0..9.0).contains(&gx) || gy < 6.0 {
                continue;
            }
            // Position dans le baton : 0 a gauche (cote eclaire), 1 a droite.
            let fx = (gx - 7.0) / 2.0;
            let col = if gy < 8.0 {
                // La flamme : un coeur pale en haut a gauche, puis jaune, orange, et un bord plus sombre a droite en bas.
                let d = ((fx - 0.35).powi(2) + ((gy - 6.0) / 2.0 - 0.3).powi(2)).sqrt();
                match d {
                    d if d < 0.22 => c.flame[0],
                    d if d < 0.45 => c.flame[1],
                    d if d < 0.7 => c.flame[2],
                    _ => c.flame[3],
                }
            } else if gy < 9.0 {
                if fx < 0.5 { c.ring[0] } else { c.ring[1] }
            } else {
                // Le manche : clair a gauche, sombre a droite ; en 32 et plus, un ton moyen entre les deux et des noeuds.
                let band = ((gy - 9.0) / 2.5).floor() as i32;
                let knot = res >= 32 && (gy - 9.0) % 2.5 < 0.5 / k.max(1.0) * 2.0 && band % 2 == 1;
                let tone = if res >= 32 { if fx < 0.34 { 0 } else if fx < 0.67 { 1 } else { 2 } } else if fx < 0.5 { 0 } else { 2 };
                c.wood[if knot { (tone + 1).min(2) } else { tone }]
            };
            out.px[y * res + x] = 0xFF00_0000 | col;
            out.h[y * res + x] = 160;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La boucle du feu se referme : l'image qui suivrait la derniere est la premiere.
    #[test]
    fn le_feu_boucle() {
        let a = fire(FIRE_TONES, 32, 0, 7);
        let b = fire(FIRE_TONES, 32, FRAMES as u32, 7);
        assert_eq!(a.px, b.px);
        let c = fire(FIRE_TONES, 32, 1, 7);
        assert_ne!(a.px, c.px);
        // Le bas brule, le haut a des trous.
        let n = 32;
        assert!((0..n).all(|x| a.px[(n - 1) * n + x] != 0));
        assert!((0..n).any(|x| a.px[x] == 0));
    }

    /// Chaque dessin de particule a des points pleins et des bords transparents.
    #[test]
    fn dessins_des_particules() {
        for k in 0..s::COUNT {
            let a = sprite(k, 16);
            assert!(a.px.iter().any(|p| *p != 0), "dessin {k} vide");
            assert!((0..16).all(|x| a.px[x] == 0 || k == s::FLAME), "dessin {k} touche le haut");
        }
        // La fumee grossit d'une taille a la suivante.
        let full = |k: shared::blocks::Tile| sprite(k, 16).px.iter().filter(|p| **p != 0).count();
        assert!((0..7).all(|k| full(k) < full(k + 1)));
    }

    /// Planche : `FX=fichier.png cargo test -p client --lib planche_fx -- --ignored`. Le feu (seize images en 16 et en
    /// 64) puis les dessins des particules, sur fond sombre.
    #[test]
    #[ignore]
    fn planche_fx() {
        let path = std::env::var("FX").unwrap_or_else(|_| "fx.png".into());
        let cell = 64usize;
        let cols = 16usize;
        let rows = 6usize;
        let (w, h) = (cols * cell, rows * cell);
        let mut img = vec![0u8; w * h * 4];
        for p in img.chunks_mut(4) {
            p.copy_from_slice(&[40, 44, 56, 255]);
        }
        let mut put = |art: &Art, cx: usize, cy: usize| {
            for y in 0..cell {
                for x in 0..cell {
                    let c = art.px[(y * art.res / cell) * art.res + x * art.res / cell];
                    if c != 0 {
                        let i = ((cy * cell + y) * w + cx * cell + x) * 4;
                        img[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
                    }
                }
            }
        };
        for f in 0..FRAMES as usize {
            put(&fire(FIRE_TONES, 16, f as u32, 7), f, 0);
            put(&fire(FIRE_TONES, 64, f as u32, 7), f, 1);
            put(&fire(ONIBI_TONES, 32, f as u32, 9), f, 2);
        }
        for k in 0..s::COUNT as usize {
            put(&sprite(k as shared::blocks::Tile, 16), k % cols, 3 + k / cols);
        }
        for (i, c) in [&TORCH, &COPPER, &SOUL, &SIGNAL_ON, &SIGNAL_OFF].iter().enumerate() {
            put(&torch(c, 16), i * 2, 5);
            put(&torch(c, 64), i * 2 + 1, 5);
        }
        assert!(crate::gfx::save_png(std::path::Path::new(&path), &img, w as u32, h as u32));
    }
}
