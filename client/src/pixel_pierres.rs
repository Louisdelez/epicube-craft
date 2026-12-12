//! Les pierres, les terres, les mousses, les carreaux d'Arita et les lanternes, au pixel pres : les memes regles que
//! `pixel_art` (une petite gamme par matiere, des amas plutot que des pixels isoles, jamais le ton le plus sombre
//! contre le plus clair, la lumiere en haut a gauche, des tuiles qui se raccordent).
//!
//! Les dessins de 16 (cadres, sculptures, strates, joints) gardent leur composition : en 16, le dessin tel quel ; au
//! dela, chaque case garde sa place, les aretes restent fines (un pixel en 32, une demi-case au-dela) et les faces
//! prennent le grain de la pierre, de plus en plus fin a mesure que la resolution monte.

use super::art::*;
use super::natif::Art;
use super::{color, tone, Pal};
use std::f32::consts::{FRAC_PI_2, PI};

// ---------------------------------------------------------------- outils

#[cfg(test)]
fn luma(c: u32) -> f32 {
    ((c >> 16) & 0xFF) as f32 * 0.299 + ((c >> 8) & 0xFF) as f32 * 0.587 + (c & 0xFF) as f32 * 0.114
}

fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

fn opaque(c: u32) -> u32 {
    0xFF00_0000 | (c & 0xFF_FFFF)
}

/// La taille d'une case du dessin de 16, en pixels.
fn unit(res: usize) -> usize {
    (res / 16).max(1)
}

/// Le centre d'un pixel, en cases du dessin de 16.
fn at16(res: usize, x: usize, y: usize) -> (f32, f32) {
    let k = res as f32 / 16.0;
    ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k)
}

/// L'ecart de `a` a `b` sur une tuile de 16 qui se repete (de -8 a 8).
fn wrap16(a: f32, b: f32) -> f32 {
    (a - b + 8.0).rem_euclid(16.0) - 8.0
}

/// Une matiere en amas (la meme regle que `art::blotches`) : `big` la periode des grandes taches, `grain` la part du
/// grain fin, `shares` les parts des tons.
fn blotches(res: usize, seed: u32, big: i32, grain: f32, jitter: f32, shares: &[f32]) -> Draft {
    let mut d = Draft::new(res);
    let p = fine(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let (x, y) = ((i % res) as i32, (i / res) as i32);
        let j = jitter * (16.0 / res as f32).sqrt();
        field[i] = (1.0 - grain) * fbm(u, v, big, 2, seed) + grain * noise(u, v, p, seed + 7) + j * (rnd(x, y, seed + 9) - 0.5);
    });
    d.rank(&field, shares, 0);
    d.clean(2);
    if shares.len() > 2 {
        d.guard(0, shares.len() as u8 - 1);
    }
    heights(&mut d, 0.25, 0.6 / (shares.len() - 1).max(1) as f32);
    d
}

/// La hauteur de chaque pixel suivant son ton.
fn heights(d: &mut Draft, lo: f32, step: f32) {
    for i in 0..d.idx.len() {
        d.h[i] = lo + step * d.idx[i] as f32;
    }
}

/// Un dessin de 16, case par case.
fn map16(f: impl Fn(i32, i32) -> char) -> Vec<String> {
    (0..16).map(|y| (0..16).map(|x| f(x, y)).collect()).collect()
}

/// Les six tons d'une pierre taillee, d'apres sa palette : le joint `j`, le sombre `d`, l'ombre `a`, la face `b`, un
/// entre-deux, la lumiere `c`.
fn cut_tones(pal: &Pal) -> [u32; 6] {
    let c = |ch: char| color(pal, ch) & 0xFF_FFFF;
    [c('j'), c('d'), c('a'), c('b'), mix(c('b'), c('c'), 0.5), c('c')]
}

/// Les six tons d'une pierre d'une seule couleur (`k` : la clarte de chaque ton, 1 la couleur).
fn tint6(base: u32, k: [f32; 6]) -> [u32; 6] {
    k.map(|k| tone(base, k))
}

/// Le grain d'une face, en trois tons (0 l'ombre, 1 la face, 2 l'eclat).
fn face(res: usize, seed: u32, big: i32, grain: f32, shares: [f32; 3]) -> Draft {
    blotches(res, seed, big, grain, 0.3 * grain, &shares)
}

/// Une pierre taillee d'apres son dessin de 16 : `j` le joint (ou le creux), `d` un trait sombre, `a` l'arete ombree,
/// `b` la face (son grain), `c` l'arete eclairee, `e` un trait en relief (eclaire en haut a gauche, ombre en bas a
/// droite), `.` le vide, et les couleurs de `extra` en aplats. Au-dela de 16, une arete n'occupe que la moitie de sa
/// case du cote du bord : l'autre moitie passe au ton suivant, vers la face.
pub fn carve<S: AsRef<str>>(map: &[S], t: &[u32; 6], extra: &[(char, u32)], face: &Draft) -> Art {
    let res = face.res;
    let rows: Vec<Vec<char>> = map.iter().map(|l| l.as_ref().chars().collect()).collect();
    let at = |x: i32, y: i32| rows[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize];
    let u = unit(res);
    let half = u / 2;
    let flat = |c: char| matches!(c, 'b');
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (cx, cy, bx, by) = ((x / u) as i32, (y / u) as i32, x % u, y % u);
            let i = y * res + x;
            let g = face.idx[i].min(2) as usize;
            let (c, h, s) = match at(cx, cy) {
                '.' => continue,
                'j' => (t[0], 0.08, 0.0),
                'd' => (t[1], 0.3, 0.0),
                'a' => {
                    let outer = u >= 2 && ((flat(at(cx, cy - 1)) && by >= half) || (flat(at(cx - 1, cy)) && bx >= half));
                    (t[if outer { 1 } else { 2 }], 0.45, 0.0)
                }
                'c' => {
                    let inner = u >= 2 && ((flat(at(cx, cy + 1)) && by >= half) || (flat(at(cx + 1, cy)) && bx >= half));
                    (t[if inner { 4 } else { 5 }], 0.9, 0.0)
                }
                'b' => (t[2 + g], 0.55 + 0.05 * g as f32, 0.0),
                'e' => {
                    let lit = u >= 2 && ((at(cx, cy - 1) != 'e' && by < half) || (at(cx - 1, cy) != 'e' && bx < half));
                    let dim = u >= 2 && ((at(cx, cy + 1) != 'e' && by >= u - half) || (at(cx + 1, cy) != 'e' && bx >= u - half));
                    (t[if lit && !dim { 5 } else if dim && !lit { 3 } else { 4 }], 0.85, 0.0)
                }
                other => match extra.iter().find(|(k, _)| *k == other) {
                    Some((_, c)) => (*c, 0.8, 0.6),
                    None => panic!("caractere {other:?} absent du dessin grave"),
                },
            };
            out.px[i] = opaque(c);
            out.h[i] = (h * 255.0) as u8;
            out.shine[i] = (s * 255.0) as u8;
        }
    }
    out
}

/// Des fissures (les `j` d'un dessin de 16) : un trait sombre d'une case en 16 et en 32, d'une demi-case au-dela, qui
/// relie les cases voisines.
fn cracks<S: AsRef<str>>(mut a: Art, map: &[S], dark: u32) -> Art {
    let res = a.res;
    let u = unit(res);
    let rows: Vec<Vec<char>> = map.iter().map(|l| l.as_ref().chars().collect()).collect();
    let on = |x: i32, y: i32| rows[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize] == 'j';
    let w = if u <= 2 { u } else { u / 2 };
    let mut put = |px: i32, py: i32| {
        for dy in 0..w as i32 {
            for dx in 0..w as i32 {
                let i = (py + dy).rem_euclid(res as i32) as usize * res + (px + dx).rem_euclid(res as i32) as usize;
                a.px[i] = opaque(dark);
                a.h[i] = 10;
            }
        }
    };
    for cy in 0..16 {
        for cx in 0..16 {
            if !on(cx, cy) {
                continue;
            }
            let (x0, y0) = (cx * u as i32 + (u - w) as i32 / 2, cy * u as i32 + (u - w) as i32 / 2);
            put(x0, y0);
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                if on(cx + dx, cy + dy) {
                    for s in 0..=u as i32 {
                        put(x0 + dx * s, y0 + dy * s);
                    }
                }
            }
        }
    }
    a
}

/// Des amas d'une autre couleur (taches, paillettes, lueurs) : `big` la periode des amas, `cover` la part de la tuile
/// qu'ils couvrent. Chaque amas s'eclaire en haut a gauche (`tones[2]`) et s'ombre en bas a droite (`tones[0]`).
fn flecks(mut a: Art, tones: [u32; 3], big: i32, cover: f32, seed: u32, shine: f32) -> Art {
    let res = a.res;
    let n = res * res;
    let mut field = vec![0.0; n];
    grid(res, |i, u, v| field[i] = 0.7 * noise(u, v, big, seed) + 0.3 * noise(u, v, big * 2, seed + 1));
    let mut sorted = field.clone();
    sorted.sort_by(f32::total_cmp);
    let thr = sorted[(((1.0 - cover) * n as f32) as usize).min(n - 1)];
    let mut m: Vec<bool> = field.iter().map(|f| *f > thr).collect();
    let idx = |x: i32, y: i32| (y.rem_euclid(res as i32) * res as i32 + x.rem_euclid(res as i32)) as usize;
    // Pas de pixel seul : un amas a au moins deux pixels cote a cote.
    for _ in 0..2 {
        let before = m.clone();
        for y in 0..res as i32 {
            for x in 0..res as i32 {
                if before[idx(x, y)] && ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| before[idx(x + dx, y + dy)]) {
                    m[idx(x, y)] = false;
                }
            }
        }
    }
    for y in 0..res as i32 {
        for x in 0..res as i32 {
            let i = idx(x, y);
            if !m[i] {
                continue;
            }
            let lit = !m[idx(x - 1, y)] || !m[idx(x, y - 1)];
            let dim = !m[idx(x + 1, y)] || !m[idx(x, y + 1)];
            let k = if lit && !dim { 2 } else if dim && !lit { 0 } else { 1 };
            a.px[i] = opaque(tones[k]);
            a.h[i] = (150 + 40 * k) as u8;
            a.shine[i] = (shine * 255.0) as u8;
        }
    }
    a
}

/// Des veines fines qui serpentent (les lignes de niveau d'un bruit etire `px` x `py`), interrompues par endroits :
/// un pixel de large en 16 et en 32, puis la meme part de la tuile.
fn veins(mut a: Art, col: u32, px: i32, py: i32, cover: f32, seed: u32) -> Art {
    let res = a.res;
    let mut f = vec![0.0; res * res];
    let mut keep = vec![false; res * res];
    grid(res, |i, u, v| {
        f[i] = (v * py as f32 + 0.6 * fbm(u, v, px, 2, seed)).fract() - 0.5;
        keep[i] = noise(u, v, 3, seed + 3) < cover;
    });
    let w = (res / 32).max(1);
    let idx = |x: usize, y: usize| (y % res) * res + (x % res);
    let mut line = vec![false; res * res];
    for y in 0..res {
        for x in 0..res {
            let i = idx(x, y);
            // La ligne passe ou le bruit monte au-dessus de zero (et non ou il retombe d'un tour).
            let rise = |j: usize| f[i] <= 0.0 && f[j] > 0.0 && f[j] - f[i] < 0.5;
            if keep[i] && (rise(idx(x + 1, y)) || rise(idx(x, y + 1))) {
                for d in 0..w {
                    line[idx(x + d, y)] = true;
                }
            }
        }
    }
    for i in 0..res * res {
        if line[i] {
            a.px[i] = opaque(col);
            a.h[i] = 40;
        }
    }
    a
}

/// Un ovale pose sur la tuile (centre et rayons en cases de 16 ; la tuile se repete) : son bord sombre (`tones[0]`),
/// son corps (`tones[1]`), son eclat en haut a gauche (`tones[2]`). `inner` peut peindre le corps (dx, dy depuis le
/// centre, en cases).
fn oval(a: &mut Art, (cx, cy): (f32, f32), (rx, ry): (f32, f32), tones: [u32; 3], shine: f32, inner: impl Fn(f32, f32) -> Option<u32>) {
    let res = a.res;
    let px = 16.0 / res as f32;
    let w = px.max(0.5);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let (dx, dy) = (wrap16(fx, cx), wrap16(fy, cy));
            let e = ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
            if e >= 1.0 {
                continue;
            }
            let depth = (1.0 - e) * rx.min(ry);
            let side = dx / rx + dy / ry;
            let i = y * res + x;
            let (c, h) = if depth < w {
                (tones[0], 0.55)
            } else if depth < 2.0 * w && side < -0.25 {
                (tones[2], 0.95)
            } else {
                (inner(dx, dy).unwrap_or(tones[1]), 0.85)
            };
            a.px[i] = opaque(c);
            a.h[i] = (h * 255.0) as u8;
            a.shine[i] = (shine * 255.0) as u8;
        }
    }
}

/// Des creux ronds (centre et rayons en cases de 16) : leur fond sombre, leur bord d'en bas a droite eclaire (la paroi
/// qui recoit la lumiere). En 16, un pixel sombre par case.
fn pits(a: &mut Art, list: &[(f32, f32, f32, f32)], dark: u32, deep: u32, rim: u32) {
    let res = a.res;
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            for (cx, cy, rx, ry) in list {
                let (dx, dy) = (wrap16(fx, *cx), wrap16(fy, *cy));
                let e = ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
                let i = y * res + x;
                if e < 1.0 {
                    // Le fond : plus sombre sous la levre d'en haut a gauche.
                    let shadow = res >= 64 && dx + dy < 0.0;
                    a.px[i] = opaque(if shadow || res < 64 { deep } else { dark });
                    a.h[i] = 10;
                } else if e < 1.0 + 0.9 * 16.0 / res as f32 / rx.min(*ry) && dx + dy > 0.15 && res >= 32 {
                    a.px[i] = opaque(rim);
                    a.h[i] = 120;
                }
            }
        }
    }
}

/// Un dessin de 16 sur fond transparent, qui se repete (des racines, des brins) : la meme regle que `art::sprite`
/// (diagonales rejointes en 32, chaque forme eclairee du cote de la lumiere), mais les bords de la tuile se
/// raccordent a la tuile voisine.
fn tiled_sprite<S: AsRef<str>>(map: &[S], pal: &Pal, res: usize) -> Art {
    let src: Vec<Option<u32>> = map
        .iter()
        .flat_map(|row| row.as_ref().chars().map(|ch| if ch == '.' { None } else { Some(color(pal, ch) & 0xFF_FFFF) }).collect::<Vec<_>>())
        .collect();
    let mut out = Art::blank(res);
    let at = |x: i32, y: i32| src[y.rem_euclid(16) as usize * 16 + x.rem_euclid(16) as usize];
    if res <= 16 {
        for y in 0..16 {
            for x in 0..16 {
                if let Some(c) = at(x, y) {
                    out.px[(y * 16 + x) as usize] = opaque(c);
                    out.h[(y * 16 + x) as usize] = 150;
                }
            }
        }
        return out;
    }
    let mut g: Vec<Option<u32>> = vec![None; 32 * 32];
    for y in 0..16i32 {
        for x in 0..16i32 {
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
                g[(y as usize * 2 + q / 2) * 32 + x as usize * 2 + q % 2] = *c;
            }
        }
    }
    let cell = |x: i32, y: i32| g[y.rem_euclid(32) as usize * 32 + x.rem_euclid(32) as usize];
    let k = res / 32;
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
            out.px[y * res + x] = opaque(col);
            out.h[y * res + x] = (h * 255.0) as u8;
        }
    }
    out
}

/// Des points (en cases de 16) choisis au hasard sur la tuile, loin les uns des autres.
fn scatter(n: usize, margin: f32, seed: u32) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    let mut k = 0;
    while out.len() < n && k < 400 {
        let p = (rnd(k, 1, seed) * 16.0, rnd(k, 2, seed) * 16.0);
        k += 1;
        if out.iter().all(|q| wrap16(p.0, q.0).hypot(wrap16(p.1, q.1)) > margin) {
            out.push(p);
        }
    }
    out
}

// ---------------------------------------------------------------- mousses et terres

/// La mousse : des coussinets serres, chacun eclaire en haut a gauche et ombre en bas a droite, sans jour entre eux.
pub fn moss(pal: &Pal, shares: &[f32], res: usize, seed: u32) -> Art {
    let r = ramp(pal, "abcd", 5);
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 6, 6, 1.0, seed);
        let lit = (-(c.dx + c.dy) / 0.09).clamp(-1.0, 1.0);
        field[i] = 0.2 * lit + 0.45 * fbm(u, v, 4, 2, seed + 5) + 0.35 * noise(u, v, fine(res), seed + 3);
    });
    d.rank(&field, shares, 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.3, 0.15);
    d.art(&r)
}

/// Les parts des tons de la mousse verte, du plus sombre au plus clair.
const MOSS_SHARES: &[f32] = &[0.24, 0.34, 0.24, 0.13, 0.05];

pub fn moss_green(res: usize) -> Art {
    moss(super::MOSS_PAL, MOSS_SHARES, res, 145)
}

/// La mousse lumineuse : la mousse, semee d'amas jaune-vert qui luisent.
pub fn glow_moss(res: usize) -> Art {
    flecks(moss(super::MOSS_PAL, MOSS_SHARES, res, 145), [0x8CC850, 0xB8F06A, 0xECFFB0], 10, 0.09, 147, 0.7)
}

pub fn crimson_moss(res: usize) -> Art {
    moss(super::CRIMSON_PAL, &[0.28, 0.34, 0.22, 0.12, 0.04], res, 161)
}

/// La mousse asagi des sols de Yomi.
pub const ASAGI_MOSS: &Pal = &[('a', 0x0E4A46), ('b', 0x16645E), ('c', 0x1F8A7E), ('d', 0x34B8A4)];

pub fn asagi_moss(res: usize) -> Art {
    moss(ASAGI_MOSS, &[0.34, 0.34, 0.2, 0.09, 0.03], res, 1161)
}

/// Le flanc de la roche de Yomi frangee de mousse (la pourpre, l'asagi).
pub fn yomi_fringe(pal: &'static Pal, res: usize, seed: u32) -> Art {
    art_stone_abyss(res).over(&cap(pal, res, seed, true))
}

/// La roche de Yomi, telle que la dessine la roche du jeu (`t::ABYSS_ROCK`).
fn art_stone_abyss(res: usize) -> Art {
    stone(super::ABYSS_PAL, res, 46)
}

/// Des visages qui affleurent : deux yeux et une bouche creuses, trois ou quatre par tuile.
fn faces(a: &mut Art, seed: u32, n: usize, dark: u32, deep: u32, rim: u32) {
    let mut list = Vec::new();
    for (cx, cy) in scatter(n, 6.0, seed) {
        let (cx, cy) = (cx.floor() + 0.5, cy.floor() + 0.5);
        list.push((cx - 1.0, cy, 0.62, 0.62));
        list.push((cx + 1.0, cy, 0.62, 0.62));
        list.push((cx, cy + 2.0, 0.9, 0.62));
    }
    pits(a, &list, dark, deep, rim);
}

/// Le sable des ames : un sable brun et sombre ou se creusent des visages.
pub fn soul_sand(res: usize) -> Art {
    let r = ramp(super::SOUL_PAL, "abc", 5);
    let mut a = blotches(res, 163, 4, 0.6, 0.2, &[0.12, 0.28, 0.34, 0.18, 0.08]).art(&r);
    faces(&mut a, 164, 3, tone(r[0], 0.75), tone(r[0], 0.6), r[4]);
    a
}

/// La terre des ames : une terre brune plus sombre, plus tassee, aux visages plus rares.
pub fn soul_soil(res: usize) -> Art {
    let r = tints(0x4A3A30, &[0.8, 0.9, 1.0, 1.1, 1.2]);
    let mut a = blotches(res, 1171, 4, 0.55, 0.18, &[0.08, 0.24, 0.38, 0.22, 0.08]).art(&r);
    faces(&mut a, 1172, 2, 0x2A201A, 0x201812, r[4]);
    a
}

/// La boue : une pate sombre et lisse, a peine marbree, qui luit par endroits.
pub fn mud(res: usize) -> Art {
    let r = ramp(super::MUD_PAL, "abcd", 5);
    let mut d = blotches(res, 791, 3, 0.25, 0.06, &[0.16, 0.36, 0.3, 0.13, 0.05]);
    for i in 0..d.idx.len() {
        d.shine[i] = 0.15 + 0.1 * d.idx[i] as f32;
    }
    let g = color(super::MUD_PAL, 'g') & 0xFF_FFFF;
    flecks(d.art(&r), [r[3], mix(r[4], g, 0.5), g], 6, 0.03, 792, 0.9)
}

/// La boue tassee : une terre ocre en briquettes de mottes, piquee de brins de paille couches.
pub fn packed_mud(res: usize) -> Art {
    let r = ramp(super::PACKED_MUD_PAL, "abcd", 5);
    let mut a = blotches(res, 793, 4, 0.5, 0.16, &[0.08, 0.24, 0.38, 0.22, 0.08]).art(&r);
    let straw = color(super::PACKED_MUD_PAL, 's') & 0xFF_FFFF;
    let u = unit(res);
    let tall = if u == 1 { 1 } else { u / 2 };
    // Des brins de deux ou trois cases, couches, chacun sur son ombre.
    for row in 0..16usize {
        for k in 0..2 {
            if rnd(row as i32, k, 794) < 0.45 {
                continue;
            }
            let x0 = (rnd(row as i32, k + 5, 794) * 16.0) as usize + k as usize * 8;
            let len = 2 + (rnd(row as i32, k + 9, 794) * 1.99) as usize;
            for c in 0..len * u {
                let x = (x0 * u + c) % res;
                for dy in 0..tall {
                    let y = row * u + dy;
                    a.px[y * res + x] = opaque(if c == 0 { tone(straw, 1.06) } else { straw });
                    a.h[y * res + x] = 200;
                    if u >= 2 {
                        let ys = (y + tall) % res;
                        a.px[ys * res + x] = opaque(r[1]);
                        a.h[ys * res + x] = 60;
                    }
                }
            }
        }
    }
    a
}

/// Les racines de hirugi : des racines arquees, ajourees, qui se raccordent d'un bloc a l'autre.
pub fn hirugi_roots(res: usize) -> Art {
    tiled_sprite(&super::HIRUGI_ROOTS, super::HIRUGI_ROOTS_PAL, res)
}

/// Les racines boueuses : la boue, les racines par-dessus (le flanc) ; vues de dessus, les racines coupees, rondes,
/// leur coeur clair.
pub fn muddy_roots(top: bool, res: usize) -> Art {
    let mut a = mud(res);
    if !top {
        return a.over(&hirugi_roots(res));
    }
    let bark = color(super::HIRUGI_ROOTS_PAL, 'R') & 0xFF_FFFF;
    let wood = color(super::HIRUGI_ROOTS_PAL, 'r') & 0xFF_FFFF;
    let heart = color(super::HIRUGI_ROOTS_PAL, 'h') & 0xFF_FFFF;
    for (cx, cy) in scatter(6, 4.5, 796) {
        let rad = 1.3 + rnd(cx as i32, cy as i32, 797) * 0.5;
        oval(&mut a, (cx.floor() + 0.5, cy.floor() + 0.5), (rad, rad), [bark, wood, heart], 0.2, |dx, dy| (dx.hypot(dy) < rad * 0.4).then_some(heart));
    }
    a
}

/// La terre aride : une terre seche semee de cailloux, chacun eclaire en haut a gauche.
pub fn arid(res: usize) -> Art {
    let mut a = blotches(res, 797, 4, 0.6, 0.22, &[0.2, 0.34, 0.3, 0.12, 0.04]).art(&ramp(super::DIRT_PAL, "abcd", 5));
    let (p, q) = (color(super::PEBBLE_PAL, 'p') & 0xFF_FFFF, color(super::PEBBLE_PAL, 'q') & 0xFF_FFFF);
    for (k, (cx, cy)) in scatter(7, 4.0, 798).into_iter().enumerate() {
        let (rx, ry) = (1.1 + rnd(k as i32, 1, 799) * 0.9, 0.9 + rnd(k as i32, 2, 799) * 0.5);
        oval(&mut a, (cx, cy), (rx, ry), [q, p, tone(p, 1.18)], 0.1, |_, _| None);
    }
    a
}

/// Le sable rouge.
pub fn red_sand(res: usize) -> Art {
    sand(super::AKASUNA_PAL, res, 361)
}

/// Le sable (`gravel` faux) ou le gravier a fouiller, a son usure `d` (0 a 3) : des grains tasses plus sombres, un
/// tesson ocre a demi enfoui qui se degage, et les traits du hake qui s'y creusent.
pub fn hori(gravel_: bool, d: usize, res: usize) -> Art {
    let mut a = if gravel_ { gravel(super::GRAVEL_PAL, res, 63) } else { sand(super::SAND_PAL, res, 61) };
    // Les grains tasses depuis des siecles : des amas un ton plus sombres.
    let mut packed = vec![0.0; res * res];
    grid(res, |i, u, v| packed[i] = 0.6 * noise(u, v, 8, 471 + gravel_ as u32) + 0.4 * noise(u, v, fine(res) * 2, 472));
    for i in 0..res * res {
        if packed[i] > 0.66 {
            a.px[i] = opaque(tone(a.px[i] & 0xFF_FFFF, 0.86));
            a.h[i] = a.h[i].saturating_sub(30);
        }
    }
    let shown: f32 = [0.0, 0.35, 0.7, 1.0][d];
    let u = unit(res);
    let stroke = if u == 1 { 1 } else { u / 2 };
    // Les traits du hake, en travers, de plus en plus longs.
    if d > 0 {
        for row in [1usize, 4, 13] {
            let half = 3.0 + 1.5 * d as f32;
            for x in 0..res {
                let (fx, _) = at16(res, x, 0);
                if (fx - 8.0).abs() >= half {
                    continue;
                }
                for dy in 0..stroke {
                    let i = (row * u + dy) * res + x;
                    a.px[i] = opaque(tone(a.px[i] & 0xFF_FFFF, 1.14));
                }
            }
        }
    }
    if shown > 0.0 {
        let s = shown.sqrt();
        oval(&mut a, (8.0, 9.0), (3.5 * s + 0.3, 2.25 * s + 0.3), [0x7A3A22, 0xC4693E, 0xE08A58], 0.2, |dx, dy| (((dx + dy) / 2.5).rem_euclid(1.0) < 0.3).then_some(0xA8532E));
    }
    a
}

/// Le bout du basalte : des anneaux de colonnes serrees autour du coeur, un joint sombre au bord.
pub fn basalt_end(res: usize) -> Art {
    const BASALT: [u32; 4] = [0x26222C, 0x34303A, 0x46414C, 0x5A5560];
    let mut d = Draft::new(res);
    grid(res, |i, u, v| {
        let (x, y) = ((u - 0.5) * 16.0, (v - 0.5) * 16.0);
        let ring = (x.abs().max(y.abs()) * 0.7 + (x.abs() + y.abs()) * 0.3) / 1.6;
        let grain = noise(u, v, fine(res), 2301);
        let band: u8 = if ring > 4.6 { 0 } else if (ring as i32) % 2 == 0 { 2 } else { 1 };
        let k = band + (band > 0 && grain > 0.68) as u8;
        d.idx[i] = k.min(3);
        d.h[i] = 0.2 + 0.2 * k as f32;
    });
    d.clean(2);
    d.art(&BASALT)
}

// ---------------------------------------------------------------- pierres

/// Une pierre polie (le dessin `POLISHED`) dans la palette `pal` : une grande face a peine marbree, l'arete claire en
/// haut a gauche, l'arete sombre en bas a droite.
pub fn polished(pal: &Pal, res: usize, seed: u32) -> Art {
    carve(&super::POLISHED, &cut_tones(pal), &[], &face(res, seed, 2, 0.12, [0.14, 0.74, 0.12]))
}

/// La pierre lisse : son dessus (une dalle polie) et son flanc (deux dalles).
pub fn smooth_stone(side: bool, res: usize) -> Art {
    let map: &[&str] = if side { &super::POLISHED_SIDE } else { &super::POLISHED };
    carve(map, &cut_tones(super::ISHIGAKI_PAL), &[], &face(res, 5 + side as u32, 2, 0.12, [0.12, 0.76, 0.12]))
}

/// Un bloc sculpte d'apres son dessin de 16 (`CARVED`, `KUMO`, `BOAR_FACE`...) : la pierre taillee, son grain fin.
pub fn sculpted<S: AsRef<str>>(map: &[S], pal: &Pal, extra: &[(char, u32)], res: usize, seed: u32) -> Art {
    carve(map, &cut_tones(pal), extra, &face(res, seed, 3, 0.3, [0.18, 0.66, 0.16]))
}

/// Le flanc sculpte des briques d'oya-ishi : le mon dans son cadre, entre deux rangs de briques.
pub fn oya_band(res: usize) -> Art {
    let band: Vec<Vec<char>> = super::CARVED_BRICK_BAND.iter().map(|l| l.chars().collect()).collect();
    let carved: Vec<Vec<char>> = super::CARVED.iter().map(|l| l.chars().collect()).collect();
    let map = map16(|x, y| {
        let b = band[y as usize][x as usize];
        if b != '.' { b } else { carved[y as usize][x as usize] }
    });
    sculpted(&map, super::OYA_BRICK_PAL, &[], res, 337)
}

/// L'oya-ishi brut : un tuf vert-gris, ses taches couleur de miso.
pub fn oya(res: usize) -> Art {
    let m = color(super::OYA_PAL, 'm') & 0xFF_FFFF;
    let base = blotches(res, 323, 4, 0.5, 0.18, &[0.03, 0.12, 0.35, 0.34, 0.16]).art(&ramp(super::OYA_PAL, "dabc", 5));
    flecks(base, [tone(m, 0.82), m, tone(m, 1.12)], 5, 0.1, 324, 0.0)
}

/// Des briques fendues : les briques par formules, une fissure qui court par-dessus.
pub fn cracked_bricks(map: &'static super::Map, pal: &'static Pal, res: usize, seed: u32) -> Art {
    cracks(bricks(map, pal, res, seed), &super::CRACKS, color(super::CRACK_LIGHT, 'j'))
}

/// L'ardoise de muraille : des moellons d'ardoise dans leur mortier.
pub fn slate_wall(res: usize) -> Art {
    cobble(SLATE_WALL_PAL, res, 57)
}

/// L'ardoise de muraille : le mortier et les moellons un ton plus clairs que les briques.
const SLATE_WALL_PAL: &Pal = &[('j', 0x22242C), ('a', 0x32343F), ('b', 0x42454F), ('c', 0x565A68)];

/// Le shinsha brut : un rouge vermillon, veine de sombre.
pub fn shinsha(res: usize) -> Art {
    veins(stone(super::SHINSHA_PAL, res, 389), color(super::SHINSHA_PAL, 'm'), 3, 3, 0.5, 390)
}

/// Le sumi-ishi : `k` 0 le dessus, 1 le flanc veine, 2 le dore (seme de paillettes d'or).
pub fn sumi(k: u8, res: usize) -> Art {
    let base = stone(super::SUMI_PAL, res, 405);
    match k {
        0 => base,
        1 => veins(stone(super::SUMI_PAL, res, 407), color(super::SUMI_PAL, 'c'), 3, 4, 0.6, 408),
        _ => {
            let m = color(super::SUMI_PAL, 'm') & 0xFF_FFFF;
            flecks(base, [tone(m, 0.7), m, tone(m, 1.25)], 7, 0.09, 415, 1.0)
        }
    }
}

/// Flanc de gres, redessine sans pixel isole : une bande claire en haut, un fil sombre, le grain, un second fil, une
/// bande sombre en bas.
const SAGAN_SIDE: [&str; 16] = [
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "dddddddddddddddd",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "dddddddddddddddd",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "jjjjjjjjjjjjjjjj",
];

/// Le gres (sagan, akasagan), `k` : 0 le dessus (une dalle de sable serre), 1 le flanc en strates, 2 le dessous, 3 le
/// flanc sculpte de vagues seigaiha, 4 le flanc taille (deux dalles).
pub fn sagan(pal: &Pal, k: u8, res: usize, seed: u32) -> Art {
    let t = cut_tones(pal);
    let sandy = |s: u32, shares: [f32; 3]| blotches(res, s, 4, 0.62, 0.2, &shares);
    match k {
        0 => carve(&super::POLISHED, &t, &[], &sandy(seed, [0.22, 0.56, 0.22])),
        1 => carve(&SAGAN_SIDE, &t, &[], &sandy(seed + 2, [0.2, 0.6, 0.2])),
        2 => carve(&SAGAN_SIDE, &t, &[], &sandy(seed + 3, [0.36, 0.52, 0.12])),
        3 => carve(&super::SAGAN_CARVED, &t, &[], &sandy(seed + 5, [0.16, 0.68, 0.16])),
        _ => carve(&super::SAGAN_CUT, &t, &[], &sandy(seed + 4, [0.2, 0.6, 0.2])),
    }
}

/// L'ardoise scellee de la Cite de Kurayami : une ardoise presque noire dans un cadre de fer ; dessus, un sceau carre
/// dont les traits luisent d'un bleu de sasayaki ; sur le flanc, des blocs epais lies par une bande de fer a rivets.
pub fn fuin(side: bool, res: usize) -> Art {
    let t = tint6(0x2C2F36, [0.5, 0.62, 0.86, 1.0, 1.08, 1.16]);
    let iron = [('k', 0x18191E), ('g', 0x3FB8C8), ('G', 0x8AE8F0), ('r', 0x8A8F98)];
    let map = if side {
        map16(|x, y| match (x, y) {
            (_, 0) | (0, _) => 'k',
            (_, 15) | (15, _) => 'k',
            (3 | 12, 8) => 'r',
            (_, 7 | 8) => 'k',
            (_, 3) | (_, 12) => 'j',
            (7, 1..=2) | (7, 13..=14) | (8, 4..=6) | (8, 9..=11) => 'j',
            _ => 'b',
        })
    } else {
        map16(|x, y| {
            let (dx, dy) = ((x as f32 - 7.5).abs(), (y as f32 - 7.5).abs());
            let ring = dx.max(dy);
            if x == 0 || y == 0 || x == 15 || y == 15 {
                'k'
            } else if ring == 4.5 && (x + y) % 6 == 0 {
                'G'
            } else if ring == 4.5 || (ring < 2.0 && (dx < 1.0 || dy < 1.0)) {
                'g'
            } else if ring == 3.5 || ring == 5.5 {
                'j'
            } else {
                'b'
            }
        })
    };
    carve(&map, &t, &iron, &face(res, 811 + side as u32, 3, 0.5, [0.22, 0.6, 0.18]))
}

/// La roche ardente : une pierre noire et rouge de braise, fendue de veines orange vif qui luisent (les bords d'un
/// pavage de plaques), plus chaudes au creux des fentes.
pub fn ardent(res: usize) -> Art {
    let r = [0x2A1414, 0x3A1A18, 0x5A2014, 0x8A2A12, 0xE05A18, 0xFFB848];
    let mut d = Draft::new(res);
    grid(res, |i, u, v| {
        let c = cells(u, v, 3, 3, 0.85, 661);
        let gap = (c.f2 - c.f1) * 16.0;
        // Les memes largeurs a toute resolution (en cases de 16) : le coeur de la fente, jaune, d'une demi-case (en 16,
        // des points chauds dans le trait orange), puis deux bords de plus en plus sombres.
        let t5 = 0.5;
        let grain = noise(u, v, fine(res), 662);
        let k = if gap < t5 {
            5
        } else if gap < t5 + 0.5 {
            4
        } else if gap < t5 + 1.0 {
            3
        } else if grain > 0.66 {
            2
        } else if grain < 0.4 {
            0
        } else {
            1
        };
        d.idx[i] = k;
        d.h[i] = 0.7 - 0.1 * k as f32;
        d.shine[i] = if k >= 4 { 0.6 } else { 0.1 };
    });
    d.clean(1);
    d.art(&r)
}

/// La roche-mere de suisho : des facettes lilas en losanges aux aretes violettes, piquees de creux sombres ou
/// percent de petits cristaux clairs.
pub fn budding(res: usize) -> Art {
    let mut out = Art::blank(res);
    grid(res, |i, u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let (fu, fv) = ((x + y) / 8.0, (y - x) / 8.0);
        let (iu, iv) = (fu.floor() as i32, fv.floor() as i32);
        let (tu, tv) = (fu - iu as f32, fv - iv as f32);
        // La facette : la meme d'une tuile a l'autre (la grille se decale de 8 cases par tuile).
        let key = ((iu + iv).rem_euclid(4), (iu - iv).rem_euclid(4));
        let tint = rnd(key.0, key.1, 681);
        let pit = rnd(key.0, key.1, 682) < 0.3;
        let w = (16.0 / res as f32).max(0.75) / 8.0 * std::f32::consts::SQRT_2;
        let edge = tu < w || tv < w;
        let c = if pit && (tu - 0.5).abs() < 0.3 && (tv - 0.5).abs() < 0.3 {
            // Le creux, et son cristal au milieu, eclaire en haut.
            if (tu - 0.5).abs() < 0.13 && (tv - 0.5).abs() < 0.13 {
                if tv < 0.5 { 0xFAF6FF } else { 0xD8CCFA }
            } else {
                0x4A3878
            }
        } else if edge {
            0x6A50A8
        } else if tv < 0.5 {
            [0xC8B4F0, 0xBCA6EA, 0xD0BEF4][(tint * 2.99) as usize]
        } else {
            [0x9C84D4, 0x9480CE, 0xA892DC][(tint * 2.99) as usize]
        };
        out.px[i] = opaque(c);
        out.h[i] = if edge { 90 } else { 180 };
        out.shine[i] = 120;
    });
    out
}

// ---------------------------------------------------------------- Ryugu

/// Le palais de Ryugu, `k` : 0 la pierre (des plaques bleu-vert usees par la mer), 1 les briques, 2 la pierre sombre
/// (un cadre et une grecque en relief), 3 la lanterne (un globe de nacre qui luit dans un cadre de pierre sombre).
pub fn ryugu(k: u8, res: usize) -> Art {
    match k {
        0 => ryugu_plates(res),
        1 => bricks(&super::SMALL_BRICKS, RYUGU_BRICK_PAL, res, 623),
        2 => {
            let map = map16(|x, y| {
                let ch = super::POLISHED[y as usize].as_bytes()[x as usize] as char;
                let (dx, dy) = ((x as f32 - 7.5).abs(), (y as f32 - 7.5).abs());
                let ring = dx.max(dy);
                // La grecque : un carre, puis un second carre ouvert en bas a droite, et son crochet au milieu.
                if ch != 'b' {
                    ch
                } else if ring == 4.5 || (ring == 2.5 && !(x == 10 && y >= 8)) || (x == 7 && (8..=10).contains(&y)) || (y == 8 && (7..=8).contains(&x)) {
                    'e'
                } else {
                    'b'
                }
            });
            carve(&map, &tint6(0x284A3E, [0.62, 0.8, 0.93, 1.0, 1.25, 1.45]), &[], &face(res, 624, 3, 0.2, [0.14, 0.74, 0.12]))
        }
        _ => ryugu_lantern(res),
    }
}

const RYUGU_BRICK_PAL: &Pal = &[('j', 0x2E6A64), ('d', 0x4E9A8E), ('a', 0x5FA89A), ('b', 0x72BCAC), ('c', 0x9AD8CC)];

/// Les plaques de la pierre de Ryugu : des rangs de plaques decalees, chacune de sa teinte, eclairees en haut a
/// gauche, un joint sombre entre elles.
fn ryugu_plates(res: usize) -> Art {
    const TINTS: [u32; 4] = [0x5FA89A, 0x6FB8A8, 0x4E9A8E, 0x7CC2B0];
    let grain = face(res, 621, 3, 0.55, [0.2, 0.6, 0.2]);
    let mut out = Art::blank(res);
    let px = 16.0 / res as f32;
    let w = if res <= 32 { px } else { 0.5 };
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let row = (fy / 4.0).floor() as i32;
            let shift = if row.rem_euclid(2) == 1 { 2.0 } else { 0.0 };
            let xs = (fx + shift).rem_euclid(16.0);
            let col = (xs / 4.0).floor() as i32;
            let (lx, ly) = (xs - col as f32 * 4.0, fy - row as f32 * 4.0);
            let i = y * res + x;
            let tint = TINTS[(rnd(col, row.rem_euclid(4), 622) * 3.99) as usize];
            let (c, h) = if lx < w || ly < w {
                (0x3E7A72, 0.1)
            } else if lx < 2.0 * w || ly < 2.0 * w {
                (tone(tint, 1.12), 0.8)
            } else if lx > 4.0 - w || ly > 4.0 - w {
                (tone(tint, 0.86), 0.45)
            } else {
                (tone(tint, [0.88, 0.94, 1.0][grain.idx[i].min(2) as usize]), 0.6)
            };
            out.px[i] = opaque(c);
            out.h[i] = (h * 255.0) as u8;
        }
    }
    out
}

/// La lanterne de Ryugu : un cadre de pierre sombre a deux montants croises, et derriere, un globe de nacre en
/// anneaux nets, plus clair au coeur, un reflet en haut a gauche.
fn ryugu_lantern(res: usize) -> Art {
    let frame = [0x203E36, 0x30584C, 0x44786A];
    let pearl = [0x9AD8CC, 0xB8E8E0, 0xD8F4F0, 0xF4FFFC];
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let bar = (7.0..9.0).contains(&fx) || (7.0..9.0).contains(&fy);
            let rim = fx < 1.0 || fy < 1.0 || fx >= 15.0 || fy >= 15.0;
            let (c, h, glow) = if rim || bar {
                // Le cadre : eclaire en haut a gauche de chaque montant.
                let lit = (fx < 0.5 || fy < 0.5) || (bar && ((fx - 7.0).abs() < 0.5 || (fy - 7.0).abs() < 0.5));
                let dim = (fx >= 15.5 || fy >= 15.5) || (bar && ((fx - 9.0).abs() < 0.5 || (fy - 9.0).abs() < 0.5));
                (frame[if res > 16 && lit && !dim { 2 } else if res > 16 && dim { 0 } else { 1 }], 0.9, 0.2)
            } else {
                let r = (fx - 8.0).hypot(fy - 8.0) / 8.0;
                let k = if r < 0.42 { 3 } else if r < 0.72 { 2 } else if r < 0.92 { 1 } else { 0 };
                // Un reflet dans chaque carreau, en haut a gauche.
                let (lx, ly) = (fx.rem_euclid(8.0), fy.rem_euclid(8.0));
                let gleam = (1.5..3.0).contains(&lx) && (1.5..3.0).contains(&ly);
                (pearl[if gleam { 3 } else { k }], 0.5, 0.9)
            };
            out.px[i] = opaque(c);
            out.h[i] = (h * 255.0) as u8;
            out.shine[i] = (glow * 255.0) as u8;
        }
    }
    out
}

// ---------------------------------------------------------------- sekiei et basalte poli

const QUARTZ: u32 = 0xECE6DE;
const BASALT: u32 = 0x4A4A50;

fn quartz_tones() -> [u32; 6] {
    tint6(QUARTZ, [0.74, 0.84, 0.95, 1.0, 1.04, 1.09])
}

/// Le sekiei (le quartz), `k` dans l'ordre de ses tuiles : 0 a 2 le bloc (dessus, flanc, dessous : un blanc laiteux en
/// grandes plaques a peine marquees), 3 le dessus sculpte, 4 le flanc sculpte, 5 le bout du pilier, 6 son flanc
/// cannele, 7 les briques.
pub fn sekiei(k: u8, res: usize) -> Art {
    let t = quartz_tones();
    let milky = |seed: u32| face(res, seed, 2, 0.12, [0.1, 0.8, 0.1]);
    match k {
        0..=2 => {
            let r = [tone(QUARTZ, 0.96), QUARTZ, tone(QUARTZ, 1.04)];
            let d = blotches(res, 1190 + k as u32, 2, 0.15, 0.04, &[0.18, 0.66, 0.16]);
            d.art(&r)
        }
        3 => {
            let map = map16(|x, y| {
                let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
                let tl = x < 15 - y;
                match ring {
                    r if r == 7.5 => if (x == 15 || y == 15) && !(x == 0 || y == 0) { 'a' } else { 'c' },
                    r if r == 4.5 => 'j',
                    r if r == 3.5 => if tl { 'a' } else { 'c' },
                    r if r == 1.5 => 'e',
                    _ => 'b',
                }
            });
            carve(&map, &t, &[], &milky(1193))
        }
        4 => {
            let map = map16(|x, y| match y {
                0 | 8 => 'c',
                7 | 15 => 'a',
                1 | 14 => 'j',
                _ if x == 2 || x == 13 => 'j',
                _ if x == 3 => 'c',
                _ if x == 12 => 'a',
                _ => 'b',
            });
            carve(&map, &t, &[], &milky(1194))
        }
        5 => {
            let map = map16(|x, y| {
                let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
                let tl = x < 15 - y;
                match ring {
                    r if r == 7.5 => if (x == 15 || y == 15) && !(x == 0 || y == 0) { 'a' } else { 'c' },
                    r if r == 5.5 || r == 2.5 => 'j',
                    r if r == 4.5 || r == 1.5 => if tl { 'a' } else { 'c' },
                    _ => 'b',
                }
            });
            carve(&map, &t, &[], &milky(1195))
        }
        6 => {
            let map = map16(|x, _| ['a', 'b', 'b', 'c'][x as usize % 4]);
            carve(&map, &t, &[], &milky(1196))
        }
        _ => bricks(&super::SMALL_BRICKS, QUARTZ_BRICK_PAL, res, 1197),
    }
}

const QUARTZ_BRICK_PAL: &Pal = &[('j', 0xB8B0A6), ('d', 0xCFC8BE), ('a', 0xDCD5CC), ('b', 0xECE6DE), ('c', 0xF8F4EE)];

/// Le basalte poli, `k` : 0 le bout (des carres emboites), 1 le flanc (des colonnes debout), 2 le basalte lisse.
pub fn basalt_polished(k: u8, res: usize) -> Art {
    let t = tint6(BASALT, [0.62, 0.74, 0.88, 1.0, 1.07, 1.15]);
    let grain = face(res, 1198 + k as u32, 3, 0.5, [0.22, 0.58, 0.2]);
    match k {
        0 => {
            let map = map16(|x, y| {
                let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
                let tl = x < 15 - y;
                match ring {
                    r if r == 7.5 => 'j',
                    r if r == 6.5 => if tl { 'c' } else { 'a' },
                    r if r == 4.5 || r == 2.5 => if tl { 'a' } else { 'c' },
                    _ => 'b',
                }
            });
            carve(&map, &t, &[], &grain)
        }
        1 => {
            let map = map16(|x, _| match x % 4 {
                0 => 'j',
                1 => 'c',
                3 => 'a',
                _ => 'b',
            });
            carve(&map, &t, &[], &grain)
        }
        _ => {
            let r = [t[2], t[3], t[4]];
            blotches(res, 1200, 3, 0.4, 0.1, &[0.2, 0.6, 0.2]).art(&r)
        }
    }
}

// ---------------------------------------------------------------- minerais

/// Le minerai de sekiei : des eclats blancs dans la roche de Yomi.
pub fn sekiei_ore(res: usize) -> Art {
    const PAL: &Pal = &[('o', 0xEEE8E0), ('h', 0xFFFFFF), ('k', 0xCCC2BA)];
    ore(&stone(super::ABYSS_PAL, res, 167), PAL, 0.7, 1166)
}

/// Le maizokin : des koban ovales, frappes d'un trait, pris dans la pierre (ou l'ardoise).
pub fn koban_ore(slate: bool, res: usize) -> Art {
    let mut a = if slate { stone(super::SLATE_PAL, res, 149) } else { stone(super::STONE_PAL, res, 31) };
    let c = |ch: char| color(super::KOBAN_ORE_PAL, ch) & 0xFF_FFFF;
    for (cx, cy) in [(3.5, 3.5), (13.0, 5.5), (6.0, 11.5)] {
        oval(&mut a, (cx, cy), (3.0, 2.5), [c('k'), c('o'), c('h')], 0.9, |dx, dy| (dy.abs() < 0.5 && dx.abs() < 1.5).then_some(c('c')));
    }
    a
}

// ---------------------------------------------------------------- lanternes

/// L'andon : un cadre de bois sombre a croisillon, quatre carreaux de papier ; eteint, le papier mat et sa fibre ;
/// allume, la lumiere en anneaux nets, plus claire au coeur de chaque carreau.
pub fn andon(on: bool, res: usize) -> Art {
    let wood = 0x3E2A20;
    let w = [tone(wood, 0.7), wood, tone(wood, 1.3)];
    let paper = if on { [0xF0C870, 0xFFE9A8, 0xFFF3C8, 0xFFFBEA] } else { [0x968A72, 0xA39780, 0xB9AD94, 0xC8BEA8] };
    let mut out = Art::blank(res);
    let u = unit(res);
    let e = (u / 2).max(1);
    for y in 0..res {
        for x in 0..res {
            let (cx, cy, bx, by) = (x / u, y / u, x % u, y % u);
            let i = y * res + x;
            let frame = |c: usize| c == 0 || c == 7 || c == 8 || c == 15;
            if frame(cx) || frame(cy) {
                // La baguette : son bord tourne vers le carreau d'en haut (ou de gauche) prend la lumiere.
                let lead = |c: usize, s: usize| (c == 8 || c == 15) && s < e && u > 1;
                let tail = |c: usize, s: usize| (c == 0 || c == 7) && s >= u - e && u > 1;
                let k = if frame(cx) && !frame(cy) {
                    1 + lead(cx, bx) as i32 - tail(cx, bx) as i32
                } else if frame(cy) && !frame(cx) {
                    1 + lead(cy, by) as i32 - tail(cy, by) as i32
                } else {
                    1
                };
                out.px[i] = opaque(w[k.clamp(0, 2) as usize]);
                out.h[i] = (180 + 25 * k) as u8;
                continue;
            }
            // Le carreau : 6 cases de cote, entre deux baguettes.
            let (fx, fy) = at16(res, x, y);
            let (lx, ly) = ((fx - 1.0).rem_euclid(8.0) - 3.0, (fy - 1.0).rem_euclid(8.0) - 3.0);
            let k = if on {
                let r = lx.abs().max(ly.abs()) * 0.6 + lx.hypot(ly) * 0.4;
                if r < 1.0 { 3 } else if r < 2.0 { 2 } else if r < 2.8 { 1 } else { 0 }
            } else {
                // Eteint : l'ombre du cadre dans le coin d'en bas a droite, quelques fibres claires.
                let fiber = res >= 32 && noise2(fx / 16.0, fy / 16.0, 3, fine(res) * 2, 98) > 0.76;
                if lx + ly > 3.5 { 0 } else if fiber || (lx.abs() < 1.0 && ly.abs() < 1.0) { 2 } else { 1 }
            };
            out.px[i] = opaque(paper[k]);
            out.h[i] = 100;
            out.shine[i] = if on { 230 } else { 30 };
        }
    }
    out
}

// ---------------------------------------------------------------- carreaux d'Arita

/// Un dessin de 32 reduit en 16 : chaque carre de deux sur deux prend sa couleur la plus presente ; a egalite, la
/// couleur peinte, puis le fond (`ground`), puis le trait sombre (`ink`), pour que le carreau ne s'assombrisse pas.
fn shrink(a: &Art, res: usize, ink: u32, ground: u32) -> Art {
    let k = a.res / res;
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let block: Vec<usize> = (0..k * k).map(|j| (y * k + j / k) * a.res + x * k + j % k).collect();
            let cols: Vec<u32> = block.iter().map(|i| a.px[*i] & 0xFF_FFFF).collect();
            // La couleur la plus presente ; a egalite, la couleur peinte, puis le fond, puis le trait.
            let rank = |c: u32| (cols.iter().filter(|d| **d == c).count(), c != ground && c != ink & 0xFF_FFFF, c == ground);
            let pick = cols.iter().copied().max_by_key(|c| rank(*c)).unwrap_or(ground);
            let i = y * res + x;
            out.px[i] = opaque(pick);
            out.h[i] = a.h[block[0]];
            out.shine[i] = a.shine[block[0]];
        }
    }
    out
}

/// Le carreau d'Arita : une porcelaine blanche peinte d'un quart de medaillon dans un coin (en bas a droite), bordee
/// d'un filet sur les deux bords d'en face. Quatre carreaux tournes chacun d'un quart de tour, coins joints,
/// referment le medaillon. G38 : seize motifs, un par couleur, comme les seize terres cuites emaillees de Minecraft :
/// le kiku (chrysantheme), le seigaiha (vagues), l'asanoha (feuille de chanvre), le karakusa (rinceau), le shippo
/// (anneaux), le kikko (ecaille de tortue), l'uroko (ecailles), l'ichimatsu (damier), le yagasuri (pennes de fleche),
/// le sakura, le tomoe (tourbillon), le hishi (losanges), le kagome (vannerie), le same-komon (points), l'ume (prunier)
/// et le tatewaku (lignes ondulees), peints a la couleur de la teinture et releves d'une seconde couleur (or, rouge de
/// fer, bleu de cobalt ou vert).
pub fn arita(c: usize, res: usize) -> Art {
    const GOLD: u32 = 0xD9A441;
    const IRON: u32 = 0xB5372A;
    const COBALT: u32 = 0x2A4DB5;
    const LEAF: u32 = 0x3F7F4E;
    const ACCENT: [u32; 16] = [GOLD, COBALT, GOLD, IRON, COBALT, IRON, LEAF, GOLD, COBALT, GOLD, GOLD, IRON, LEAF, GOLD, COBALT, GOLD];
    let ground = 0xF3EFE4;
    // Le blanc se peint en bleu pale : blanc sur blanc, il ne se verrait pas.
    let main = if c == shared::dyes::WHITE as usize { 0x9DB4D6 } else { shared::dyes::RGB[c] };
    let deep = tone(main, 0.62);
    let pale = mix(main, ground, 0.55);
    let accent = ACCENT[c];
    let paint = move |x: f32, y: f32| -> u32 {
        let (dx, dy) = (31.5 - x, 31.5 - y);
        let dist = (dx * dx + dy * dy).sqrt();
        // La place dans le quart de tour, de 0 a 1.
        let turn = (dy.atan2(dx) / FRAC_PI_2).clamp(0.0, 0.9999);
        // La pastille du coin d'en face, les filets des deux bords loin du medaillon, puis son coeur.
        let far = ((x + 0.5).powi(2) + (y + 0.5).powi(2)).sqrt();
        if far < 4.5 || dist < 4.5 {
            return accent;
        }
        if x < 1.5 || y < 1.5 || dist < 6.0 {
            return deep;
        }
        if (2.5..3.5).contains(&x) || (2.5..3.5).contains(&y) {
            return accent;
        }
        // Une bande sur deux pleine, l'autre claire, un trait sombre entre elles.
        let bands = |s: f32, wide: f32| {
            if s % wide < 1.3 {
                deep
            } else if (s / wide) as i32 % 2 == 0 {
                main
            } else {
                pale
            }
        };
        // Les coordonnees depuis le coin du medaillon, et son angle (0 a un quart de tour).
        let (ux, uy, ang) = (dx, dy, turn * FRAC_PI_2);
        // Un trait de largeur `w` a la distance `d` d'une ligne.
        let line = |d: f32, w: f32| d.abs() < w;
        let painted = match c % 16 {
            // Kiku : quatre petales par quart, aux bouts ronds, un plein, un clair.
            0 => {
                let k = turn * 4.0;
                let t = k.fract();
                let tip = 20.0 + 4.5 * (PI * t).sin();
                // L'ecart au bord du petale, mesure le long de l'arc.
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 4.0;
                if dist > tip {
                    None
                } else if dist > tip - 1.5 || edge < 0.8 {
                    Some(deep)
                } else if k as i32 % 2 == 0 {
                    Some(main)
                } else {
                    Some(pale)
                }
            }
            // Seigaiha : les vagues, en arcs autour du coin.
            1 => (dist <= 26.0).then(|| bands(dist - 6.0, 5.0)),
            // Asanoha : la feuille de chanvre, des rayons et des chevrons dont les pointes suivent les rayons.
            2 => {
                let t = (turn * 3.0).fract();
                let ray = t.min(1.0 - t) * FRAC_PI_2 * dist / 3.0;
                let zig = 4.0 * (1.0 - (2.0 * t - 1.0).abs());
                if dist > 25.0 - zig {
                    None
                } else if ray < 0.8 {
                    Some(deep)
                } else {
                    Some(bands(dist - 6.0 + zig, 9.5))
                }
            }
            // Karakusa : le rinceau, des bandes qui s'ecartent en spirale (de deux bandes par quart de tour : elles se
            // raccordent d'un carreau au suivant).
            3 => (dist <= 26.0).then(|| bands(dist - 6.0 + turn * 10.0, 5.0)),
            // Shippo : trois anneaux qui se chevauchent sur l'arc du milieu.
            4 => (dist <= 26.0).then(|| {
                let rings: Vec<f32> = (0..3)
                    .map(|k| {
                        let a = (k as f32 + 0.5) / 3.0 * FRAC_PI_2;
                        ((ux - 16.0 * a.cos()).powi(2) + (uy - 16.0 * a.sin()).powi(2)).sqrt()
                    })
                    .collect();
                if rings.iter().any(|r| line(r - 8.5, 0.9)) {
                    deep
                } else if rings.iter().filter(|r| **r < 8.5).count() == 1 {
                    main
                } else {
                    pale
                }
            }),
            // Kikko : des hexagones emboites (la distance au centre mesuree en hexagone).
            5 => {
                let seg = (ang % (PI / 3.0)) - PI / 6.0;
                let h = dist * seg.cos();
                (h <= 24.0).then(|| bands(h - 6.0, 5.0))
            }
            // Uroko : des triangles poses sur chaque anneau, deux de plus par anneau.
            6 => (dist <= 26.0).then(|| {
                let r = (dist - 6.0) / 6.0;
                let t = (turn * 3.0 + 0.5 * (r.floor() as i32 % 2) as f32).fract();
                let rise = 1.0 - (2.0 * t - 1.0).abs();
                if line(r.fract() - rise, 0.12) || r.fract() < 0.1 {
                    deep
                } else if r.fract() < rise {
                    main
                } else {
                    pale
                }
            }),
            // Ichimatsu : un damier en anneaux et en secteurs.
            7 => (dist <= 26.0).then(|| {
                let (r, t) = ((dist - 6.0) / 5.0, turn * 6.0);
                if r.fract() < 0.18 || t.fract() < 0.16 {
                    deep
                } else if (r as i32 + t as i32) % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
            // Yagasuri : les pennes de fleche, des chevrons dans chaque secteur.
            8 => (dist <= 26.0).then(|| {
                let t = (turn * 3.0).fract();
                if t.min(1.0 - t) < 0.05 {
                    deep
                } else {
                    bands(dist - 6.0 + 5.0 * (2.0 * t - 1.0).abs(), 6.5)
                }
            }),
            // Sakura : des petales echancres au bout.
            9 => {
                let k = turn * 2.5;
                let t = k.fract();
                let notch = 3.5 * (-((t - 0.5) * 9.0).powi(2)).exp();
                let tip = 21.0 + 4.0 * (PI * t).sin() - notch;
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 2.5;
                if dist > tip {
                    None
                } else if dist > tip - 1.5 || edge < 0.8 {
                    Some(deep)
                } else if dist < 10.0 {
                    Some(pale)
                } else {
                    Some(main)
                }
            }
            // Tomoe : trois virgules qui tournent, larges et serrees.
            10 => (dist <= 26.0).then(|| {
                let s = dist * 0.8 + turn * 18.0;
                if s % 9.0 < 2.2 {
                    deep
                } else if (s / 9.0) as i32 % 2 == 0 {
                    main
                } else {
                    ground
                }
            }),
            // Hishi : des losanges.
            11 => (dist <= 26.0).then(|| {
                let (u, v) = ((ux + uy) / 6.0, (ux - uy) / 6.0);
                if u.fract() < 0.17 || v.rem_euclid(1.0) < 0.17 {
                    deep
                } else if (u.floor() as i32 + v.floor() as i32) % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
            // Kagome : la vannerie, trois familles de lignes a soixante degres.
            12 => (dist <= 26.0).then(|| {
                let fam = [0.0f32, PI / 3.0, 2.0 * PI / 3.0].map(|a| (ux * a.cos() + uy * a.sin()).rem_euclid(7.0));
                if fam.iter().any(|d| *d < 1.3) {
                    deep
                } else if fam.iter().filter(|d| **d < 3.5).count() >= 2 {
                    main
                } else {
                    pale
                }
            }),
            // Same-komon : de fins points en arcs.
            13 => (dist <= 26.0).then(|| {
                let r = ((dist - 6.0) / 4.0).round() * 4.0 + 6.0;
                let n = (r * FRAC_PI_2 / 4.0).round().max(1.0);
                let a = ((turn * n).round() / n) * FRAC_PI_2;
                let d = ((ux - r * a.cos()).powi(2) + (uy - r * a.sin()).powi(2)).sqrt();
                if d < 1.4 {
                    deep
                } else {
                    pale
                }
            }),
            // Ume : des petales ronds, et les etamines au coeur.
            14 => {
                let k = turn * 2.0;
                let t = k.fract();
                let tip = 16.0 + 8.0 * (PI * t).sin().sqrt();
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 2.0;
                if dist > tip {
                    None
                } else if dist < 9.0 && (turn * 8.0).fract() < 0.3 {
                    Some(accent)
                } else if dist > tip - 1.5 || edge < 0.7 {
                    Some(deep)
                } else {
                    Some(main)
                }
            }
            // Tatewaku : des lignes qui ondulent en s'eloignant du coin.
            _ => (dist <= 26.0).then(|| {
                let t = (turn * 4.0 + 0.09 * (dist * 0.55).sin()).fract();
                if t.min(1.0 - t) < 0.09 {
                    deep
                } else if (turn * 4.0 + 0.09 * (dist * 0.55).sin()) as i32 % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
        };
        match painted {
            Some(col) => col,
            // Un dernier filet autour du medaillon, puis la porcelaine nue.
            None if (28.2..29.4).contains(&dist) => main,
            None => ground,
        }
    };
    // Chaque pixel prend la couleur du dessin de 32 a sa place : en 32, le dessin tel quel ; au-dela, les memes
    // traits, aux bords plus nets.
    if res < 32 {
        return shrink(&arita(c, 32), res, deep, ground);
    }
    let mut out = Art::blank(res);
    let k = 32.0 / res as f32;
    for y in 0..res {
        for x in 0..res {
            let i = y * res + x;
            let c = paint((x as f32 + 0.5) * k - 0.5, (y as f32 + 0.5) * k - 0.5);
            out.px[i] = opaque(c);
            out.h[i] = if c == ground { 150 } else { 170 };
            out.shine[i] = 200;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    type Make = Box<dyn Fn(usize) -> Art>;

    /// Les blocs pleins : nom, dessin, a joints (les cadres et les briques se voient au bord : voir `tuiles_sans_raccord`).
    fn full_blocks() -> Vec<(&'static str, Make, bool)> {
        use super::super as px;
        vec![
            ("mousse", Box::new(moss_green), false),
            ("mousse lumineuse", Box::new(glow_moss), false),
            ("mousse pourpre", Box::new(crimson_moss), false),
            ("mousse asagi", Box::new(asagi_moss), false),
            ("sable des ames", Box::new(soul_sand), false),
            ("terre des ames", Box::new(soul_soil), false),
            ("boue", Box::new(mud), false),
            ("boue tassee", Box::new(packed_mud), false),
            ("racines boueuses dessus", Box::new(|r| muddy_roots(true, r)), false),
            ("terre aride", Box::new(arid), false),
            ("sable rouge", Box::new(red_sand), false),
            ("sable a fouiller 2", Box::new(|r| hori(false, 2, r)), false),
            ("gravier a fouiller 3", Box::new(|r| hori(true, 3, r)), false),
            ("bout du basalte", Box::new(basalt_end), true),
            ("pierre lisse", Box::new(|r| smooth_stone(false, r)), true),
            ("pierre lisse flanc", Box::new(|r| smooth_stone(true, r)), true),
            ("oya", Box::new(oya), false),
            ("oya poli", Box::new(|r| polished(px::OYA_PAL, r, 327)), true),
            ("oya sculpte", Box::new(|r| sculpted(&px::CARVED, px::OYA_BRICK_PAL, &[], r, 333)), true),
            ("oya briques sculptees", Box::new(oya_band), true),
            ("sagan", Box::new(|r| sagan(px::SAGAN_PAL, 0, r, 341)), true),
            ("sagan flanc", Box::new(|r| sagan(px::SAGAN_PAL, 1, r, 341)), true),
            ("sagan sculpte", Box::new(|r| sagan(px::SAGAN_PAL, 3, r, 341)), true),
            ("sagan taille", Box::new(|r| sagan(px::SAGAN_PAL, 4, r, 341)), true),
            ("akasagan flanc", Box::new(|r| sagan(px::AKASAGAN_PAL, 1, r, 351)), true),
            ("ardoise muraille", Box::new(slate_wall), true),
            ("ardoise polie", Box::new(|r| polished(px::SLATE_BRICK_PAL, r, 371)), true),
            ("ardoise briques fendues", Box::new(|r| cracked_bricks(&px::SMALL_BRICKS, px::SLATE_BRICK_PAL, r, 373)), true),
            ("ardoise carreaux fendus", Box::new(|r| cracked_bricks(&px::SLATE_TILES, px::SLATE_BRICK_PAL, r, 375)), true),
            ("ardoise sculptee", Box::new(|r| sculpted(&px::CARVED, px::SLATE_BRICK_PAL, &[], r, 377)), true),
            ("shinsha", Box::new(shinsha), false),
            ("shinsha poli", Box::new(|r| polished(px::SHINSHA_PAL, r, 393)), true),
            ("shinsha sculpte", Box::new(|r| sculpted(&px::KUMO, px::SHINSHA_PAL, &[], r, 397)), true),
            ("sumi", Box::new(|r| sumi(0, r)), false),
            ("sumi flanc", Box::new(|r| sumi(1, r)), false),
            ("sumi poli", Box::new(|r| polished(px::SUMI_PAL, r, 409)), true),
            ("sumi briques fendues", Box::new(|r| cracked_bricks(&px::SMALL_BRICKS, px::SUMI_PAL, r, 411)), true),
            ("sumi sculpte", Box::new(|r| sculpted(&px::BOAR_FACE, px::SUMI_PAL, &[('m', 0xE8B828)], r, 413)), true),
            ("sumi dore", Box::new(|r| sumi(2, r)), false),
            ("ryugu", Box::new(|r| ryugu(0, r)), true),
            ("ryugu briques", Box::new(|r| ryugu(1, r)), true),
            ("ryugu sombre", Box::new(|r| ryugu(2, r)), true),
            ("lanterne ryugu", Box::new(|r| ryugu(3, r)), true),
            ("roche ardente", Box::new(ardent), true),
            ("roche mere suisho", Box::new(budding), true),
            ("ardoise scellee", Box::new(|r| fuin(false, r)), true),
            ("ardoise scellee flanc", Box::new(|r| fuin(true, r)), true),
            ("sekiei", Box::new(|r| sekiei(0, r)), false),
            ("sekiei sculpte", Box::new(|r| sekiei(3, r)), true),
            ("sekiei sculpte flanc", Box::new(|r| sekiei(4, r)), true),
            ("pilier sekiei", Box::new(|r| sekiei(5, r)), true),
            ("pilier sekiei flanc", Box::new(|r| sekiei(6, r)), true),
            ("briques sekiei", Box::new(|r| sekiei(7, r)), true),
            ("basalte poli", Box::new(|r| basalt_polished(0, r)), true),
            ("basalte poli flanc", Box::new(|r| basalt_polished(1, r)), true),
            ("basalte lisse", Box::new(|r| basalt_polished(2, r)), false),
            ("minerai sekiei", Box::new(sekiei_ore), false),
            ("maizokin", Box::new(|r| koban_ore(false, r)), false),
            ("maizokin ardoise", Box::new(|r| koban_ore(true, r)), false),
            ("andon", Box::new(|r| andon(false, r)), true),
            ("andon allume", Box::new(|r| andon(true, r)), true),
            ("arita rouge", Box::new(|r| arita(14, r)), true),
            ("arita blanc", Box::new(|r| arita(0, r)), true),
        ]
    }

    /// Les dessins encadres : le bord de la tuile est leur cadre (une dalle polie, un bloc sculpte, une lanterne) ; il se
    /// voit d'un bloc a l'autre, comme dans le dessin de 16.
    const CADRES: [&str; 18] = ["akasagan", "ardoise briques", "ardoise carreaux", "sumi briques", "pierre lisse", "oya poli", "oya sculpte", "ardoise polie", "ardoise sculptee", "shinsha poli", "shinsha sculpte", "sumi poli", "sumi sculpte", "sagan", "ryugu sombre", "ardoise scellee", "andon", "arita"];

    /// Les blocs pleins n'ont pas de trou, gardent la meme couleur moyenne d'une resolution a l'autre, et se
    /// raccordent (la meme regle que `art::tests::tuiles_sans_raccord`).
    #[test]
    fn pierres_sans_raccord() {
        let lum = |c: u32| luma(c) as f64;
        for (name, make, joints) in full_blocks() {
            let framed = CADRES.iter().any(|c| name.starts_with(c));
            let base = make(16).px.iter().map(|c| lum(*c)).sum::<f64>() / 256.0;
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                assert!(a.px.iter().all(|p| *p != 0), "{name} en {res} : un trou");
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                assert!((mean - base).abs() < 10.0, "{name} en {res} : {mean} contre {base} en 16");
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let (inner, inner_r) = if joints {
                    let cols = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).fold(0.0, f64::max);
                    let lines = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).fold(0.0, f64::max);
                    (cols / 2.2, lines / 2.2)
                } else {
                    let a = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                    let b = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                    (a, b)
                };
                assert!(framed || (seam <= inner * 2.2 + 40.0 && rows <= inner_r * 2.2 + 40.0), "{name} en {res} : raccord {seam} / {rows} contre {inner} / {inner_r}");
            }
        }
    }

    /// Une planche pour juger les dessins : par ligne, un bloc ; en colonnes, le dessin en 16, 32, 64 et 128 (chacun
    /// agrandi a 128), puis neuf tuiles de 32 (les raccords).
    /// ART=/chemin/planche.png ART_FILTRE=mousse,boue cargo test -p client --lib pierres_planche -- --ignored
    #[test]
    #[ignore]
    fn pierres_planche() {
        let Ok(path) = std::env::var("ART") else { return };
        let mut rows: Vec<(&str, Make)> = full_blocks().into_iter().map(|(n, m, _)| (n, m)).collect();
        rows.push(("racines hirugi", Box::new(hirugi_roots)));
        rows.push(("racines boueuses", Box::new(|r| muddy_roots(false, r))));
        rows.push(("flanc asagi", Box::new(|r| yomi_fringe(&[('g', 0x16645E), ('h', 0x1F8A7E), ('d', 0x0E4A46)], r, 1163))));
        for c in 0..16 {
            rows.push((["arita 0", "arita 1", "arita 2", "arita 3", "arita 4", "arita 5", "arita 6", "arita 7", "arita 8", "arita 9", "arita 10", "arita 11", "arita 12", "arita 13", "arita 14", "arita 15"][c], Box::new(move |r| arita(c, r))));
        }
        let only = std::env::var("ART_FILTRE").unwrap_or_default();
        let rows: Vec<(&str, Make)> = rows.into_iter().filter(|(n, _)| only.is_empty() || only.split(',').any(|o| n.starts_with(o))).collect();
        let cell = 128usize;
        let cols = 5;
        let (w, h) = (cols * (cell + 6), rows.len() * (cell + 6));
        let mut out = vec![40u8; w * h * 4];
        let mut put = |cx: usize, cy: usize, x: usize, y: usize, c: u32| {
            let o = ((cy * (cell + 6) + y) * w + cx * (cell + 6) + x) * 4;
            if c >> 24 > 0 {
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
            for y in 0..cell {
                for x in 0..cell {
                    let (sx, sy) = ((x * 96 / cell) % 32, (y * 96 / cell) % 32);
                    put(4, row, x, y, a.px[sy * 32 + sx]);
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}

#[cfg(test)]
mod moyennes {
    /// Outil : la clarte moyenne des tuiles de ce module dans l'atlas (TUILES="44,45,219").
    #[test]
    #[ignore]
    fn clarte_des_tuiles() {
        let img = crate::atlas::build();
        let (at, tl) = (crate::atlas::AT, crate::atlas::TILE);
        for t in std::env::var("TUILES").unwrap_or_default().split(',').filter(|s| !s.is_empty()) {
            let t: usize = t.trim().parse().unwrap();
            let (page, k) = (t / 1024, t % 1024);
            let (ox, oy) = ((k % 32) * tl, (k / 32) * tl);
            let mut s = 0.0;
            for y in 0..tl {
                for x in 0..tl {
                    let i = ((page * at + oy + y) * at + ox + x) * 4;
                    s += img.0[i] as f64 * 0.299 + img.0[i + 1] as f64 * 0.587 + img.0[i + 2] as f64 * 0.114;
                }
            }
            println!("tuile {t} : {:.1}", s / (tl * tl) as f64);
        }
    }
}
