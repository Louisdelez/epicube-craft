//! Les dernieres pierres, les metaux et les mineraux, au pixel pres : granites et andesites (bruts et polis),
//! io-ishi, ishigaki et murailles moussus, fendus ou sculptes, kuro-renga, palais celeste, blocs de stockage (or, fer,
//! diamant, gunjo, reiseki, koban, tamahagane), minerais bruts en bloc, akagane dans ses quatre patines, et quelques
//! blocs de matiere (cire, mochi, mizuame, urushi, reishi). Les memes regles que `pixel_art` et `pixel_pierres` : une
//! petite gamme par matiere, des amas plutot que des pixels isoles, jamais le ton le plus sombre contre le plus clair,
//! la lumiere en haut a gauche, des tuiles qui se raccordent.
//!
//! Les metaux sont lisses : de grands aplats, un biseau net (clair en haut a gauche, sombre en bas a droite), quelques
//! reflets. Le dessin de 16 donne la composition ; en 32, 64 et 128, les memes formes, aux bords plus fins et aux
//! details plus nombreux.

use super::art::*;
use super::natif::Art;
use super::pierres;
use super::{color, tone, Pal};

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

/// La couleur `ch` d'une palette, sans son opacite.
fn rgb(pal: &Pal, ch: char) -> u32 {
    color(pal, ch) & 0xFF_FFFF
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

/// L'epaisseur d'une arete, en cases de 16 : une case en 16, un pixel en 32, une demi-case au-dela.
fn edge_w(res: usize) -> f32 {
    if res <= 32 { 16.0 / res as f32 } else { 0.5 }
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
    [rgb(pal, 'j'), rgb(pal, 'd'), rgb(pal, 'a'), rgb(pal, 'b'), mix(rgb(pal, 'b'), rgb(pal, 'c'), 0.5), rgb(pal, 'c')]
}

/// Les six tons d'une pierre d'une seule couleur (`k` : la clarte de chaque ton, 1 la couleur).
fn tint6(base: u32, k: [f32; 6]) -> [u32; 6] {
    k.map(|k| tone(base, k))
}

/// Le grain d'une face, en trois tons (0 l'ombre, 1 la face, 2 l'eclat).
fn face(res: usize, seed: u32, big: i32, grain: f32, shares: [f32; 3]) -> Draft {
    blotches(res, seed, big, grain, 0.3 * grain, &shares)
}

/// Des amas d'une autre couleur (taches, paillettes, lueurs) : `big` la periode des amas, `cover` la part de la tuile
/// qu'ils couvrent, `keep` les cases de 16 ou ils peuvent se poser. Chaque amas s'eclaire en haut a gauche
/// (`tones[2]`) et s'ombre en bas a droite (`tones[0]`).
fn flecks_in(mut a: Art, tones: [u32; 3], big: i32, cover: f32, seed: u32, shine: f32, keep: impl Fn(f32, f32) -> bool) -> Art {
    let res = a.res;
    let n = res * res;
    let mut field = vec![0.0; n];
    grid(res, |i, u, v| field[i] = 0.7 * noise(u, v, big, seed) + 0.3 * noise(u, v, big * 2, seed + 1));
    let mut sorted = field.clone();
    sorted.sort_by(f32::total_cmp);
    let thr = sorted[(((1.0 - cover) * n as f32) as usize).min(n - 1)];
    let mut m: Vec<bool> = (0..n)
        .map(|i| {
            let (fx, fy) = at16(res, i % res, i / res);
            field[i] > thr && keep(fx, fy)
        })
        .collect();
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

fn flecks(a: Art, tones: [u32; 3], big: i32, cover: f32, seed: u32, shine: f32) -> Art {
    flecks_in(a, tones, big, cover, seed, shine, |_, _| true)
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
    let w = edge_w(res);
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

/// Le dessin `new` la ou `keep` le veut (en cases de 16), `old` ailleurs.
fn within(mut new: Art, old: &Art, keep: impl Fn(f32, f32) -> bool) -> Art {
    let res = new.res;
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            if !keep(fx, fy) {
                let i = y * res + x;
                (new.px[i], new.h[i], new.shine[i]) = (old.px[i], old.h[i], old.shine[i]);
            }
        }
    }
    new
}

/// La brillance de tout le dessin.
fn shiny(mut a: Art, s: f32) -> Art {
    let v = (s * 255.0) as u8;
    for p in &mut a.shine {
        *p = (*p).max(v);
    }
    a
}

// ---------------------------------------------------------------- pierres

/// Une pierre mouchetee (mikage-ishi, senryoku-gan, anzan-gan) : la pierre en grandes taches, semee d'amas de la
/// couleur `m` de sa palette (sombres dans le granite rose et le blanc, a peine marques dans l'andesite).
pub fn speckled(pal: &Pal, res: usize, seed: u32) -> Art {
    let r = ramp(pal, "dabc", 5);
    let base = blotches(res, seed, 4, 0.5, 0.18, &[0.03, 0.12, 0.37, 0.32, 0.16]).art(&r);
    let m = rgb(pal, 'm');
    let a = flecks(base, [tone(m, 0.82), m, mix(m, rgb(pal, 'a'), 0.45)], 12, 0.07, seed + 5, 0.0);
    // Quelques eclats clairs, plus rares.
    flecks(a, [rgb(pal, 'b'), rgb(pal, 'c'), tone(rgb(pal, 'c'), 1.08)], 11, 0.05, seed + 6, 0.1)
}

/// La meme pierre polie : la dalle (le dessin `POLISHED`), sa face a peine marbree, quelques mouchetures.
pub fn speckled_polished(pal: &Pal, res: usize, seed: u32) -> Art {
    let a = pierres::carve(&super::POLISHED, &cut_tones(pal), &[], &face(res, seed, 2, 0.15, [0.16, 0.7, 0.14]));
    let m = rgb(pal, 'm');
    let inside = |fx: f32, fy: f32| fx > 1.5 && fy > 1.5 && fx < 14.5 && fy < 14.5;
    flecks_in(a, [tone(m, 0.85), m, mix(m, rgb(pal, 'b'), 0.4)], 9, 0.07, seed + 3, 0.2, inside)
}

/// L'io-ishi, la pierre de soufre : un jaune poreux, des trous sombres bordes de clair en bas a droite, quelques
/// amas pales.
pub fn io(res: usize) -> Art {
    let pal = super::IO_PAL;
    let r = ramp(pal, "dabc", 5);
    let mut a = blotches(res, 379, 4, 0.4, 0.16, &[0.03, 0.12, 0.37, 0.32, 0.16]).art(&r);
    let (j, d, c) = (rgb(pal, 'j'), rgb(pal, 'd'), rgb(pal, 'c'));
    let w = edge_w(res);
    for (k, (cx, cy)) in scatter(6, 4.8, 380).into_iter().enumerate() {
        let (cx, cy) = (cx.floor() + 0.5, cy.floor() + 0.5);
        let (rx, ry) = if k % 2 == 0 { (1.0, 0.75) } else { (0.75, 1.0) };
        for y in 0..res {
            for x in 0..res {
                let (fx, fy) = at16(res, x, y);
                let (dx, dy) = (wrap16(fx, cx), wrap16(fy, cy));
                let e = ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
                let i = y * res + x;
                if e < 1.0 {
                    // Le fond du trou, plus sombre sous la levre d'en haut a gauche.
                    let deep = res <= 16 || dx + dy < 0.3;
                    a.px[i] = opaque(if deep { j } else { d });
                    a.h[i] = 10;
                } else if res > 16 && e < 1.0 + w / rx.min(ry) && dx + dy > 0.4 {
                    a.px[i] = opaque(c);
                    a.h[i] = 150;
                }
            }
        }
    }
    a
}

/// Le hokai-seki : un marbre blanc en grandes plaques, parcouru de fines veines grises.
pub fn hokai(res: usize) -> Art {
    let pal = super::HOKAI_PAL;
    let base = blotches(res, 339, 3, 0.25, 0.08, &[0.03, 0.14, 0.4, 0.29, 0.14]).art(&ramp(pal, "dabc", 5));
    let a = veins(base, tone(rgb(pal, 'd'), 0.9), 3, 3, 0.4, 340);
    veins(a, rgb(pal, 'd'), 4, 5, 0.2, 341)
}

/// Le vert de la mousse qui gagne une pierre : des coussinets serres, poses de preference dans les creux (les joints)
/// et sur le haut des pierres, chacun eclaire en haut a gauche. `cover` : la part de la tuile.
fn mossy(mut a: Art, cover: f32, seed: u32) -> Art {
    let res = a.res;
    let n = res * res;
    let r = ramp(super::MOSS_PAL, "abcd", 5);
    let lum = |c: u32| ((c >> 16) & 0xFF) as f32 * 0.299 + ((c >> 8) & 0xFF) as f32 * 0.587 + (c & 0xFF) as f32 * 0.114;
    let mut field = vec![0.0; n];
    grid(res, |i, u, v| {
        // Les creux d'abord : la mousse s'y loge.
        let dark = 1.0 - (lum(a.px[i]) / 160.0).min(1.0);
        field[i] = 0.6 * fbm(u, v, 3, 2, seed) + 0.25 * noise(u, v, fine(res), seed + 2) + 0.35 * dark;
    });
    let mut sorted = field.clone();
    sorted.sort_by(f32::total_cmp);
    let thr = sorted[(((1.0 - cover) * n as f32) as usize).min(n - 1)];
    let mut m: Vec<bool> = field.iter().map(|f| *f > thr).collect();
    let idx = |x: i32, y: i32| (y.rem_euclid(res as i32) * res as i32 + x.rem_euclid(res as i32)) as usize;
    for _ in 0..2 {
        let before = m.clone();
        for y in 0..res as i32 {
            for x in 0..res as i32 {
                let k = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(dx, dy)| before[idx(x + dx, y + dy)]).count();
                if before[idx(x, y)] && k == 0 {
                    m[idx(x, y)] = false;
                } else if !before[idx(x, y)] && k >= 3 {
                    m[idx(x, y)] = true;
                }
            }
        }
    }
    let mut tuft = Draft::new(res);
    let mut f2 = vec![0.0; n];
    grid(res, |i, u, v| {
        let c = cells(u, v, 6, 6, 1.0, seed + 4);
        f2[i] = 0.35 * (-(c.dx + c.dy) / 0.09).clamp(-1.0, 1.0) + 0.65 * noise(u, v, fine(res), seed + 5);
    });
    tuft.rank(&f2, &[0.25, 0.5, 0.25], 1);
    for y in 0..res as i32 {
        for x in 0..res as i32 {
            let i = idx(x, y);
            if !m[i] {
                continue;
            }
            // Le bord du coussinet : clair en haut a gauche, sombre en bas a droite.
            let lit = !m[idx(x - 1, y)] || !m[idx(x, y - 1)];
            let dim = !m[idx(x + 1, y)] || !m[idx(x, y + 1)];
            let k = if dim && !lit { 0 } else if lit && !dim { 4 } else { tuft.idx[i] as usize };
            a.px[i] = opaque(r[k]);
            a.h[i] = (140 + 25 * k) as u8;
            a.shine[i] = 0;
        }
    }
    a
}

/// La muraille moussue : les paves de la muraille, gagnes de mousse.
pub fn mossy_wall(res: usize) -> Art {
    mossy(cobble(super::WALL_PAL, res, 56), 0.36, 303)
}

/// L'ishigaki moussu.
pub fn mossy_ishigaki(res: usize) -> Art {
    mossy(bricks(&super::STONE_BRICKS, super::ISHIGAKI_PAL, res, 305), 0.3, 307)
}

/// L'ishigaki fendu.
pub fn cracked_ishigaki(res: usize) -> Art {
    pierres::cracked_bricks(&super::STONE_BRICKS, super::ISHIGAKI_PAL, res, 305)
}

/// L'ishigaki sculpte : le mon dans son cadre.
pub fn carved_ishigaki(res: usize) -> Art {
    pierres::sculpted(&super::CARVED, super::ISHIGAKI_PAL, &[], res, 309)
}

/// L'io-ishi sculpte : le visage d'un mochi souffre dans son cadre.
pub fn carved_io(res: usize) -> Art {
    pierres::sculpted(&super::IO_FACE, super::IO_PAL, &[], res, 387)
}

/// Les kuro-renga fendus.
pub fn cracked_kuro(res: usize) -> Art {
    pierres::cracked_bricks(&super::SMALL_BRICKS, super::KURO_PAL, res, 399)
}

/// Les kuro-renga sculptes : un masque d'oni dans son cadre, les yeux rouges.
pub fn carved_kuro(res: usize) -> Art {
    pierres::sculpted(&super::ONI_MASK, super::KURO_PAL, &[('m', rgb(super::KURO_PAL, 'm'))], res, 401)
}

/// Les briques d'urushi sculptees.
pub fn carved_urushi(res: usize) -> Art {
    pierres::sculpted(&super::CARVED, super::URUSHI_BRICK_PAL, &[], res, 367)
}

// ---------------------------------------------------------------- palais celeste et pierre d'aimant

const CREAM: u32 = 0xE6E0AE;
const LILAC: u32 = 0xB48CC4;

/// Les briques celestes : une pierre creme en petites briques decalees, aux joints dores.
const CELESTIAL_PAL: &Pal = &[('j', 0xB0A470), ('d', 0xCCC594), ('a', 0xD8D2A0), ('b', CREAM), ('c', 0xF2EECA)];

pub fn celestial_bricks(res: usize) -> Art {
    bricks(&super::SMALL_BRICKS, CELESTIAL_PAL, res, 471)
}

/// Le jade lilas : seize carreaux biseautes, chacun eclaire en haut a gauche, un joint fin entre eux.
pub fn lilac_jade(res: usize) -> Art {
    let map = map16(|x, y| {
        let (lx, ly) = (x % 4, y % 4);
        if (lx == 3 && ly == 0) || (lx == 0 && ly == 3) {
            'b'
        } else if lx == 0 || ly == 0 {
            'c'
        } else if lx == 3 || ly == 3 {
            'a'
        } else {
            'b'
        }
    });
    let t = tint6(LILAC, [0.6, 0.7, 0.8, 1.0, 1.1, 1.2]);
    pierres::carve(&map, &t, &[], &face(res, 472, 2, 0.12, [0.1, 0.8, 0.1]))
}

/// Le pilier de jade lilas : son bout (des cadres emboites autour d'un carre), son flanc (des cannelures debout).
pub fn lilac_pillar(side: bool, res: usize) -> Art {
    let t = tint6(LILAC, [0.6, 0.7, 0.8, 1.0, 1.1, 1.2]);
    let map = if side {
        map16(|x, _| ['a', 'b', 'b', 'c'][x as usize % 4])
    } else {
        map16(|x, y| {
            let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
            let tl = x < 15 - y;
            match ring {
                r if r == 7.5 => if tl { 'c' } else { 'a' },
                r if r == 5.5 || r == 2.5 => 'j',
                r if r == 4.5 || r == 1.5 => if tl { 'a' } else { 'c' },
                _ => 'b',
            }
        })
    };
    pierres::carve(&map, &t, &[], &face(res, 473 + side as u32, 2, 0.12, [0.1, 0.8, 0.1]))
}

/// La jishaku-ishi, la pierre d'aimant : une pierre grise taillee, veinee de fer sombre. Dessus, un cercle grave
/// autour d'un coeur de fer poli ; sur le flanc, un cadre et des traits de limaille en biais.
pub fn jishaku(top: bool, res: usize) -> Art {
    let t = tint6(0x8C8C90, [0.5, 0.62, 0.82, 1.0, 1.1, 1.2]);
    let map = map16(|x, y| {
        let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
        let tl = x < 15 - y;
        if ring == 7.5 {
            return if tl { 'c' } else { 'a' };
        }
        if top {
            let r = (x as f32 - 7.5).hypot(y as f32 - 7.5);
            if (4.6..5.6).contains(&r) {
                'j'
            } else if (5.6..6.4).contains(&r) && x + y > 15 {
                'c'
            } else {
                'b'
            }
        } else if ring == 5.5 {
            'j'
        } else if ring == 4.5 {
            if tl { 'a' } else { 'c' }
        } else if ring < 4.0 && (x + y) % 4 == 0 && ring > 0.0 {
            'd'
        } else {
            'b'
        }
    });
    let rows: Vec<Vec<char>> = map.iter().map(|l| l.chars().collect()).collect();
    let a = pierres::carve(&map, &t, &[], &face(res, 491 + top as u32, 3, 0.4, [0.2, 0.62, 0.18]));
    // Les veines de fer ne courent que sur la face de la pierre, pas sur ses aretes.
    let mut a = within(veins(a.clone(), 0x3A3C44, 3, 3, 0.3, 492), &a, |fx, fy| rows[fy as usize][fx as usize] == 'b');
    if top {
        oval(&mut a, (8.0, 8.0), (2.6, 2.6), [0x5A5E68, 0xA8AEB8, 0xDCE0E8], 0.8, |dx, dy| (dx + dy > 0.9).then_some(0x8A909C));
    }
    a
}

// ---------------------------------------------------------------- metaux

/// Les sept tons d'un metal, du plus sombre au plus clair : le contour, l'ombre, la face sombre, la face, la face
/// claire, la lumiere, l'eclat.
type Metal = [u32; 7];

/// Les tons d'un metal d'apres sa palette (`a`, `s`, `d`, `b`, `c`, ranges par clarte).
fn metal_tones(pal: &Pal) -> Metal {
    let r = ramp(pal, "asdbc", 5);
    [r[0], r[1], r[2], r[3], mix(r[3], r[4], 0.35), mix(r[3], r[4], 0.7), r[4]]
}

/// Les tons d'un metal d'une seule couleur (`k` : la clarte de chaque ton).
/// Les tons d'un metal assombris (ou eclaircis) d'un meme facteur.
fn dim(t: Metal, k: f32) -> Metal {
    t.map(|c| tone(c, k))
}

fn metal_tint(base: u32, k: [f32; 7]) -> Metal {
    k.map(|k| tone(base, k))
}

/// Le biseau d'un cadre a `inset` cases du bord, d'epaisseur `w` : 2 le cote eclaire (haut, gauche), 1 les coins
/// d'en haut a droite et d'en bas a gauche, 0 le cote ombre ; rien hors du biseau.
fn bevel(fx: f32, fy: f32, inset: f32, w: f32) -> Option<u8> {
    let (l, t, r, b) = (fx - inset, fy - inset, 16.0 - inset - fx, 16.0 - inset - fy);
    let m = l.min(t).min(r).min(b);
    if m < 0.0 || m >= w {
        return None;
    }
    let (lit, dim) = (l.min(t), r.min(b));
    Some(if (lit - dim).abs() < 1e-3 { 1 } else if lit < dim { 2 } else { 0 })
}

/// La distance au bord de la tuile, en cases de 16.
fn border(fx: f32, fy: f32) -> f32 {
    fx.min(fy).min(16.0 - fx).min(16.0 - fy)
}

/// Une plaque de metal : chaque pixel prend le ton que lui donne `paint` (un rang dans `t`, ou rien pour la face, qui
/// prend alors le ton du grain `grain` : 2, 3 ou 4). Le biseau du bord est commun a tous les blocs.
fn plate(t: &Metal, grain: &Draft, shine: f32, paint: impl Fn(f32, f32) -> Option<usize>) -> Art {
    let res = grain.res;
    let w = edge_w(res);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let k = match bevel(fx, fy, 0.0, w) {
                Some(2) => 5,
                Some(1) => 3,
                Some(_) => 1,
                None => paint(fx, fy).unwrap_or(2 + grain.idx[i].min(2) as usize),
            };
            out.px[i] = opaque(t[k]);
            out.h[i] = (60 + 28 * k) as u8;
            out.shine[i] = (shine * (0.6 + 0.07 * k as f32) * 255.0).min(255.0) as u8;
        }
    }
    out
}

/// Le grain d'un metal brosse : des traits couches, clairs ou sombres, de trois a neuf cases de long (un pixel de
/// haut en 16 et en 32, une demi-case au-dela), sur une face unie. `p` : la part des rangs qui en portent un.
fn brushed(res: usize, seed: u32, p: f32) -> Draft {
    let mut d = Draft::new(res);
    d.idx.iter_mut().for_each(|k| *k = 1);
    let u = unit(res);
    let thick = if u <= 2 { 1 } else { u / 2 };
    for row in 0..16i32 {
        for k in 0..2 {
            if rnd(row, k, seed) > p {
                continue;
            }
            let x0 = (rnd(row, k + 2, seed) * 16.0) as usize + 8 * k as usize;
            let len = 3 + (rnd(row, k + 4, seed) * 6.99) as usize;
            let tone_ = if rnd(row, k + 6, seed) > 0.45 { 2 } else { 0 };
            for x in x0 * u..(x0 + len) * u {
                for dy in 0..thick {
                    d.idx[(row as usize * u + dy) * res + x % res] = tone_;
                }
            }
        }
    }
    d
}

/// Le grain d'un metal martele : de larges taches a peine marquees.
fn hammered(res: usize, seed: u32) -> Draft {
    face(res, seed, 3, 0.3, [0.2, 0.62, 0.18])
}

/// Un rivet (une tete ronde de `rad` cases) : son eclat en haut a gauche, son ombre en bas a droite.
fn rivet(fx: f32, fy: f32, (cx, cy): (f32, f32), rad: f32) -> Option<usize> {
    let (dx, dy) = (fx - cx, fy - cy);
    if dx.hypot(dy) >= rad {
        return None;
    }
    let s = (dx + dy) / rad;
    Some(if s < -0.35 { 6 } else if s > 0.45 { 1 } else { 4 })
}

/// Les quatre rivets d'un bloc, a trois cases des coins.
fn corner_rivets(fx: f32, fy: f32) -> Option<usize> {
    [(3.0, 3.0), (13.0, 3.0), (3.0, 13.0), (13.0, 13.0)].iter().find_map(|c| rivet(fx, fy, *c, 1.0))
}

/// Le bloc de fer : un acier brosse, quatre rivets.
pub fn iron_block(res: usize) -> Art {
    plate(&dim(metal_tones(super::STEEL_PAL), 0.9), &brushed(res, 101, 0.4), 0.7, corner_rivets)
}

/// Un panneau en relief a trois cases du bord, deux reflets en biais dans son coin d'en haut a gauche.
fn panel(fx: f32, fy: f32, res: usize) -> Option<usize> {
    let w = edge_w(res);
    let m = border(fx, fy);
    if m < 2.0 {
        // La gorge entre le biseau du bloc et le panneau.
        return Some(2);
    }
    if let Some(b) = bevel(fx, fy, 2.0, w) {
        return Some([1, 4, 5][b as usize]);
    }
    let s = fx + fy;
    if (6.5..8.5).contains(&s) {
        return Some(if (7.0..8.0).contains(&s) { 6 } else { 5 });
    }
    if (10.0..11.0).contains(&s) {
        return Some(5);
    }
    None
}

/// Le bloc d'or : un panneau en relief dans son cadre, deux reflets en biais.
pub fn gold_block(res: usize) -> Art {
    plate(&metal_tones(super::GOLD_BLOCK_PAL), &brushed(res, 175, 0.3), 0.9, |fx, fy| panel(fx, fy, res))
}

/// Le bloc de diamant : une pierre taillee en pyramide, sa table au milieu ; chaque facette de son ton (la plus
/// claire en haut, la plus sombre en bas).
pub fn diamond_block(res: usize) -> Art {
    let w = edge_w(res);
    plate(&dim(metal_tones(super::DIAMOND_BLOCK_PAL), 0.9), &hammered(res, 176), 1.0, move |fx, fy| {
        let (dx, dy) = (fx - 8.0, fy - 8.0);
        let m = dx.abs().max(dy.abs());
        if m < 3.0 {
            // La table : son bord clair en haut a gauche, sombre en bas a droite.
            if m >= 3.0 - w {
                return Some(if dx + dy < 0.0 { 6 } else { 2 });
            }
            return Some(if dx < -0.8 && dy < -0.8 && res > 16 { 6 } else { 4 });
        }
        if dy.abs() >= dx.abs() {
            Some(if dy < 0.0 { 5 } else { 2 })
        } else {
            Some(if dx < 0.0 { 4 } else { 3 })
        }
    })
}

/// Le bloc de gunjo : le lapis en taches d'outremer, quelques paillettes claires, dans son cadre.
pub fn gunjo_block(res: usize) -> Art {
    let t = metal_tones(super::GUNJO_BLOCK_PAL);
    let grain = face(res, 177, 4, 0.3, [0.3, 0.5, 0.2]);
    let a = plate(&t, &grain, 0.6, |_, _| None);
    let w = edge_w(res);
    flecks_in(a, [t[4], t[5], t[6]], 10, 0.05, 178, 0.9, move |fx, fy| border(fx, fy) > w + 0.5)
}

/// Le bloc de reiseki : des cristaux violets serres, chacun eclaire en haut a gauche, dans son cadre.
pub fn reiseki_block(res: usize) -> Art {
    let t = metal_tones(super::REISEKI_PAL);
    let px = 16.0 / res as f32;
    let mut out = plate(&t, &hammered(res, 115), 0.9, |fx, fy| {
        let c = cells(fx / 16.0, fy / 16.0, 4, 4, 0.8, 116);
        let gap = (c.f2 - c.f1) * 16.0;
        if gap < px.max(0.5) {
            // Le joint : en 16, d'une case entiere, un ton moins sombre (la couleur du bloc ne change pas).
            return Some(if res <= 16 { 2 } else { 1 });
        }
        let lit = -(c.dx + c.dy) * 16.0 / 2.2;
        Some(if lit > 0.9 && gap > 1.2 { 6 } else if lit > 0.3 { 5 } else if lit < -0.7 { 2 } else { 3 })
    });
    out = shiny(out, 0.5);
    out
}

/// Le bloc de koban : des pieces d'or ovales, debout et en quinconce, rayees des traits frappes (goza-me), sur un
/// fond d'or terni.
pub fn koban_block(res: usize) -> Art {
    let t = metal_tint(0xE8B830, [0.5, 0.62, 0.76, 0.88, 1.0, 1.1, 1.24]);
    let mut a = plate(&t, &hammered(res, 441), 0.8, |_, _| Some(2));
    let w = edge_w(res);
    for (k, j) in (0..4).flat_map(|k| [(k, 0), (k, 1)]) {
        let (cx, cy) = (k as f32 * 4.0 + 2.0, (k % 2) as f32 * 4.0 + 4.0 + 8.0 * j as f32);
        oval(&mut a, (cx, cy), (1.85, 3.7), [t[if res > 16 { 1 } else { 2 }], t[4], t[6]], 0.9, |_, dy| (res > 16 && (dy + 8.0).rem_euclid(2.0) < 1.0).then_some(t[3]));
    }
    // Le biseau du bloc passe par-dessus les pieces.
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            if let Some(b) = bevel(fx, fy, 0.0, w) {
                a.px[y * res + x] = opaque(t[[1, 3, 5][b as usize]]);
            }
        }
    }
    a
}

/// Le bloc de tamahagane : un acier gris-bleu sombre au grain feuillete, la ligne de trempe (hamon) qui ondule.
pub fn tamahagane_block(res: usize) -> Art {
    let t = metal_tint(0x3A3E48, [0.62, 0.78, 0.9, 1.0, 1.12, 1.3, 1.5]);
    let mut t = t;
    t[5] = 0xA8B0C0;
    t[6] = 0xD4DAE4;
    let w = edge_w(res);
    plate(&t, &brushed(res, 443, 0.55), 0.6, move |fx, fy| {
        let wave = (fx / 16.0 * std::f32::consts::TAU * 2.0).sin() * 1.1 + (fx / 16.0 * std::f32::consts::TAU * 3.0).cos() * 0.4;
        let d = fy - 10.0 - wave;
        if (-0.75..0.75).contains(&d) {
            Some(if d < -0.75 + w || res <= 16 { 6 } else { 5 })
        } else if (0.75..1.75).contains(&d) && noise(fx / 16.0, fy / 16.0, 8, 444) > 0.45 {
            Some(4)
        } else {
            None
        }
    })
}

// ---------------------------------------------------------------- minerais bruts

/// Des mottes de minerai brut serrees : chacune bombee, eclairee en haut a gauche, son eclat pres du sommet, une fente
/// sombre entre elles. `r` : cinq tons, du fond des fentes a l'eclat.
fn lumps(r: &[u32; 5], res: usize, seed: u32, shine: f32) -> Art {
    let mut d = Draft::new(res);
    // Les fentes gardent la meme part de la tuile a toute resolution : la couleur du bloc ne change pas.
    let px = 1.0 / 32.0;
    grid(res, |i, u, v| {
        let c = cells(u, v, 4, 4, 0.85, seed);
        let gap = c.f2 - c.f1;
        let rad = 0.15;
        let lit = (-(c.dx + c.dy) / rad).clamp(-1.0, 1.0);
        let tone_ = rnd(c.id as i32, 5, seed);
        let k = if gap < 0.03 + px * 0.5 {
            0.0
        } else if gap < 0.07 + px && lit < 0.0 {
            1.0
        } else if lit > 0.55 && c.f1 < rad * 0.75 && tone_ > 0.3 {
            4.0
        } else {
            2.0 + tone_ * 0.9 + lit * 0.9 + 0.5 * (noise(u, v, fine(res), seed + 3) - 0.5)
        };
        d.idx[i] = k.round().clamp(0.0, 4.0) as u8;
        d.h[i] = if k == 0.0 { 0.05 } else { 0.35 + 0.6 * (1.0 - (c.f1 / rad).min(1.0)).sqrt() };
    });
    d.clean(2);
    d.guard(0, 4);
    let mut a = d.art(r);
    for i in 0..a.shine.len() {
        a.shine[i] = (shine * 60.0 * d.idx[i] as f32) as u8;
    }
    a
}

/// Le bloc de minerai brut (fer, or, akagane) : ses mottes ; l'akagane porte des taches de vert-de-gris dans ses fentes.
pub fn raw_block(pal: &Pal, res: usize, seed: u32, verdigris: bool) -> Art {
    let (a, b, c) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'));
    if verdigris {
        let r = [a, mix(a, b, 0.5), b, c, tone(c, 1.16)];
        let g = rgb(pal, 'd');
        return flecks(lumps(&r, res, seed, 0.5), [tone(g, 0.7), g, tone(g, 1.2)], 9, 0.06, seed + 1, 0.2);
    }
    let d = rgb(pal, 'd');
    lumps(&[a, b, mix(b, c, 0.5), c, d], res, seed, 0.6)
}

/// Le bloc de charbon : des mottes noires, leurs aretes qui luisent a peine.
pub fn coal_block(res: usize) -> Art {
    let p = super::COAL_BLOCK_PAL;
    lumps(&[rgb(p, 'a'), mix(rgb(p, 'a'), rgb(p, 'b'), 0.5), rgb(p, 'b'), rgb(p, 'c'), rgb(p, 'd')], res, 174, 0.3)
}

// ---------------------------------------------------------------- akagane

/// Les tons de l'akagane a une patine (`COPPER_AGES` : contour, fond, reflet, ombre, rivet, vert-de-gris), pour la
/// pierre taillee de `pierres::carve` : le joint, l'ombre, la face sombre, la face, la face claire, le reflet.
fn copper_tones(age: usize) -> ([u32; 6], u32, u32) {
    let [a, b, c, d, s, g] = super::COPPER_AGES[age];
    ([a, d, mix(d, b, 0.55), b, mix(b, c, 0.45), c], s, g)
}

/// L'akagane, `shape` : 0 le bloc (une plaque biseautee, rivetee aux coins), 1 le taille (quatre briques de metal),
/// 2 le cisele (un hishi, le losange, frappe dans une plaque) ; `age` : sa patine (0 neuf a 3), dont les taches de
/// vert-de-gris gagnent la plaque.
pub fn akagane(shape: u8, age: usize, res: usize) -> Art {
    let (t, s, g) = copper_tones(age);
    let map = match shape {
        0 => super::POLISHED.iter().map(|r| r.to_string()).collect::<Vec<_>>(),
        1 => map16(|x, y| {
            let (lx, ly) = (x % 8, y % 8);
            if (lx == 7 && ly == 0) || (lx == 0 && ly == 7) {
                'b'
            } else if lx == 0 || ly == 0 {
                'c'
            } else if lx == 7 || ly == 7 {
                'a'
            } else {
                'b'
            }
        }),
        _ => map16(|x, y| {
            let ring = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
            let tl = x < 15 - y;
            let l = (x as f32 - 7.5).abs() + (y as f32 - 7.5).abs();
            let side = (x as f32 - 7.5) + (y as f32 - 7.5) < 0.0;
            if ring == 7.5 {
                if tl { 'c' } else { 'a' }
            } else if ring == 6.5 {
                if tl { 'a' } else { 'b' }
            } else if (5.0..6.0).contains(&l) {
                // Le losange grave : sa paroi d'en haut a gauche dans l'ombre, celle d'en bas a droite eclairee.
                if side { 'd' } else { 'b' }
            } else if l < 2.0 {
                'a'
            } else if (2.0..3.0).contains(&l) {
                // Le losange du milieu, en relief.
                if side { 'c' } else { 'a' }
            } else {
                'b'
            }
        }),
    };
    let mut a = pierres::carve(&map, &t, &[], &face(res, 180 + shape as u32 + 10 * age as u32, 2, 0.12, [0.12, 0.76, 0.12]));
    if shape == 0 {
        // Les rivets : leur tete de la couleur du rivet, eclairee en haut a gauche.
        for y in 0..res {
            for x in 0..res {
                let (fx, fy) = at16(res, x, y);
                if let Some(k) = corner_rivets(fx, fy) {
                    let c = match k {
                        6 => t[5],
                        1 => t[0],
                        _ => s,
                    };
                    a.px[y * res + x] = opaque(c);
                    a.h[y * res + x] = 230;
                }
            }
        }
    }
    a = shiny(a, [0.7, 0.5, 0.35, 0.3][age.min(3)]);
    let cover = [0.0, 0.07, 0.15, 0.1][age.min(3)];
    if cover > 0.0 {
        a = flecks(a, [mix(g, t[1], 0.4), g, mix(g, 0xFFFFFF, 0.25)], 7, cover, 190 + shape as u32 + 10 * age as u32, 0.1);
    }
    a
}

// ---------------------------------------------------------------- matieres

/// Les alveoles d'une ruche, en quinconce (quatre de large, quatre rangs, chaque rang decale d'une demi-alveole) :
/// la plus proche, l'ecart a la suivante (en cases de 16), et l'ecart au centre.
fn combs(fx: f32, fy: f32) -> (f32, f32, f32, f32) {
    let (mut f1, mut f2, mut best) = (f32::MAX, f32::MAX, (0.0, 0.0));
    for row in 0i32..4 {
        for col in 0..4 {
            let cx = col as f32 * 4.0 + 2.0 + if row.rem_euclid(2) == 1 { 2.0 } else { 0.0 };
            let cy = row as f32 * 4.0 + 2.0;
            let (dx, dy) = (wrap16(fx, cx), wrap16(fy, cy));
            // Des alveoles un peu plus larges que hautes : la distance se mesure en hexagone.
            let d = (dx.abs() * 0.866 + dy.abs() * 0.5).max(dy.abs()) * 1.05;
            if d < f1 {
                f2 = f1;
                f1 = d;
                best = (dx, dy);
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    (f1, f2, best.0, best.1)
}

/// Le bloc de cire : des alveoles dorees serrees, chacune cernee de cire sombre, son creux eclaire en bas a droite
/// (la paroi qui recoit la lumiere) et son rebord clair en haut a gauche.
pub fn wax(res: usize) -> Art {
    let p = super::WAX_PAL;
    let r = [tone(rgb(p, 'a'), 0.85), rgb(p, 'a'), mix(rgb(p, 'a'), rgb(p, 'b'), 0.5), rgb(p, 'b'), rgb(p, 'c')];
    let w = edge_w(res);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let (f1, f2, dx, dy) = combs(fx, fy);
            let gap = f2 - f1;
            let s = dx + dy;
            let k = if gap < w * 0.9 {
                1
            } else if gap < w * 1.9 && s < 0.0 {
                4
            } else if f1 < 1.1 {
                if s > 0.2 { 3 } else { 2 }
            } else {
                3
            };
            let k = if res > 16 && gap < w * 0.45 { 0 } else { k };
            let i = y * res + x;
            out.px[i] = opaque(r[k]);
            out.h[i] = (60 + 45 * k) as u8;
            out.shine[i] = 120;
        }
    }
    out
}

/// Le bloc de mochi : une pate blanche et douce, un peu rosee vers ses bords, bombee (claire en haut a gauche),
/// poudree de fecule.
pub fn mochi(res: usize) -> Art {
    let r = [0xD6BEC4, 0xE8D2D6, 0xF2E4E4, 0xFAF2EE, 0xFFFCF8];
    let w = edge_w(res);
    let soft = face(res, 838, 3, 0.2, [0.25, 0.5, 0.25]);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let (dx, dy) = (fx - 8.0, fy - 8.0);
            // Un coussin : plus rose a mesure qu'on s'eloigne du milieu, plus clair du cote de la lumiere.
            let d = (dx.abs().powi(3) + dy.abs().powi(3)).powf(1.0 / 3.0) / 8.0 + (dx + dy) / 40.0;
            let k = match bevel(fx, fy, 0.0, w) {
                Some(2) => 3,
                Some(1) => 2,
                Some(_) => 0,
                None => {
                    let base: i32 = if d > 0.82 { 1 } else if d > 0.55 { 2 } else { 3 };
                    let hl = (fx - 5.0).hypot(fy - 5.0) < 1.6;
                    if hl { 4 } else { (base + soft.idx[i] as i32 - 1).clamp(1, 3) as usize }
                }
            };
            out.px[i] = opaque(r[k]);
            out.h[i] = (120 + 25 * k) as u8;
            out.shine[i] = 40;
        }
    }
    flecks_in(out, [r[3], r[4], r[4]], 12, 0.04, 839, 0.0, move |fx, fy| border(fx, fy) > w + 0.5)
}

/// Le bloc de mizuame : un sirop d'ambre epais, plus sombre vers le bas, dans un cadre de sirop fige ; un reflet dore
/// en biais en haut a gauche.
pub fn mizuame(res: usize) -> Art {
    let r = [0x96561A, 0xB8701E, 0xD08A2A, 0xEAA43A, 0xF6C066, 0xFFE4A8];
    let w = edge_w(res);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let m = border(fx, fy);
            let k = if m < w {
                0
            } else if let Some(b) = bevel(fx, fy, 1.0, w) {
                [1, 2, 4][b as usize]
            } else {
                // Des couches de sirop qui ondulent, plus claires en haut.
                let wave = 0.6 * (fx / 16.0 * std::f32::consts::TAU).sin();
                let band = if fy + wave < 5.5 { 3 } else if fy + wave < 11.0 { 2 } else { 1 };
                let s = fx + fy;
                if (5.0..6.5).contains(&s) && fx > 2.0 && fy > 2.0 {
                    5
                } else if (7.5..8.5).contains(&s) && fx > 2.0 && fy > 2.0 && fx < 7.0 && fy < 7.0 {
                    4
                } else {
                    band
                }
            };
            out.px[i] = opaque(r[k]);
            out.h[i] = (80 + 30 * k) as u8;
            out.shine[i] = 200;
        }
    }
    out
}

/// Le bloc d'urushi : la laque prise en masse, ambre et brune, lisse et luisante, quelques coulures plus claires.
pub fn urushi_block(res: usize) -> Art {
    let r = ramp(super::URUSHI_PAL, "abcd", 5);
    let mut d = blotches(res, 783, 3, 0.15, 0.06, &[0.3, 0.38, 0.2, 0.09, 0.03]);
    for i in 0..d.idx.len() {
        d.shine[i] = 0.4 + 0.1 * d.idx[i] as f32;
    }
    flecks(d.art(&r), [r[3], r[4], mix(r[4], 0xFFF0C0, 0.4)], 9, 0.04, 784, 0.9)
}

/// Le chapeau de reishi : une chair laquee en bosses serrees, chacune eclairee en haut a gauche.
pub fn reishi(base: u32, light: u32, dark: u32, res: usize, seed: u32) -> Art {
    let r = [tone(dark, 0.85), dark, base, light, mix(light, 0xFFE8C8, 0.25)];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 5, 5, 0.9, seed);
        let lit = (-(c.dx + c.dy) / 0.11).clamp(-1.0, 1.0);
        field[i] = 0.4 * lit + 0.35 * fbm(u, v, 3, 2, seed + 2) + 0.25 * noise(u, v, fine(res), seed + 4);
    });
    d.rank(&field, &[0.08, 0.24, 0.4, 0.21, 0.07], 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.3, 0.14);
    for i in 0..d.idx.len() {
        d.shine[i] = 0.25 + 0.08 * d.idx[i] as f32;
    }
    d.art(&r)
}

/// Le bloc de suisho : des facettes lilas en losanges aux aretes violettes, la moitie haute de chacune plus claire.
pub fn suisho_block(res: usize) -> Art {
    let mut out = Art::blank(res);
    grid(res, |i, u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let (fu, fv) = ((x + y) / 8.0, (y - x) / 8.0);
        let (iu, iv) = (fu.floor() as i32, fv.floor() as i32);
        let (tu, tv) = (fu - iu as f32, fv - iv as f32);
        let key = ((iu + iv).rem_euclid(4), (iu - iv).rem_euclid(4));
        let tint = rnd(key.0, key.1, 681);
        let w = 1.0 / 8.0 * std::f32::consts::SQRT_2;
        let edge = tu < w || tv < w;
        let c = if edge {
            0x6A50A8
        } else if tv < 0.5 {
            [0xC8B4F0, 0xBCA6EA, 0xD0BEF4][(tint * 2.99) as usize]
        } else {
            [0x9C84D4, 0x9480CE, 0xA892DC][(tint * 2.99) as usize]
        };
        // Un eclat clair au coin d'en haut de chaque facette (en 32 et au-dela).
        let c = if res > 16 && !edge && tu < 2.5 * w && tv < 2.5 * w && tint > 0.5 { 0xE8DEFA } else { c };
        out.px[i] = opaque(c);
        out.h[i] = if edge { 90 } else { 180 };
        out.shine[i] = 140;
    });
    out
}

/// L'obsidienne en larmes : l'obsidienne, des amas violets qui luisent, et des larmes qui en coulent.
pub fn crying_obsidian(res: usize) -> Art {
    let mut a = stone(super::OBSIDIAN_PAL, res, 41);
    let tears = [0x5A1E9A, 0x7A2AC8, 0xA24CF0, 0xE2A8FF];
    let u = unit(res);
    let w = if u == 1 { 1 } else { u / 2 };
    // Les coulees : une colonne sur quatre environ, de longueurs differentes, la goutte claire en bas.
    for col in 0..16 {
        let h = rnd(col, 0, 1301);
        if h > 0.3 {
            continue;
        }
        let start = (rnd(col, 1, 1301) * 16.0) as usize;
        let len = 3 + (rnd(col, 2, 1301) * 6.0) as usize;
        for k in 0..len * u {
            let y = (start * u + k) % res;
            let t = k as f32 / (len * u) as f32;
            let c = if t > 0.86 { tears[3] } else if t > 0.55 { tears[2] } else if t > 0.2 { tears[1] } else { tears[0] };
            for dx in 0..w {
                let x = (col as usize * u + (u - w) / 2 + dx) % res;
                a.px[y * res + x] = opaque(c);
                a.h[y * res + x] = 120;
                a.shine[y * res + x] = 220;
            }
        }
    }
    flecks(a, [tears[1], tears[2], tears[3]], 7, 0.08, 1302, 0.9)
}

/// La croute de soufre de la funki-ishi : un jaune bossele en amas.
fn sulfur_crust(res: usize, seed: u32) -> Art {
    let r = [0xA88A1E, 0xC8A426, 0xE0C030, 0xECD050, 0xF8E890];
    blotches(res, seed, 4, 0.45, 0.16, &[0.08, 0.24, 0.42, 0.2, 0.06]).art(&r)
}

/// La funki-ishi, la pierre des fumerolles : dessus, la croute de soufre et, au milieu, l'event (un trou sombre cerne
/// de rouille, puis d'un bourrelet clair) ; sur le flanc, la croute veinee de rouille, piquee de trous ou fume le gaz.
pub fn funki(top: bool, res: usize) -> Art {
    let mut a = sulfur_crust(res, 691 + top as u32);
    if top {
        for y in 0..res {
            for x in 0..res {
                let (fx, fy) = at16(res, x, y);
                let (dx, dy) = (fx - 8.0, fy - 8.0);
                let d = dx.hypot(dy) + 0.12 * (dx + dy);
                let i = y * res + x;
                let c = if d < 2.0 {
                    0x2A2010
                } else if d < 3.0 {
                    if dx + dy > 0.0 { 0xB06A20 } else { 0x8A5A18 }
                } else if d < 3.8 && dx + dy < 1.0 {
                    0xF8E890
                } else {
                    continue;
                };
                a.px[i] = opaque(c);
                a.h[i] = if d < 2.0 { 0 } else { 200 };
            }
        }
        return a;
    }
    let mut a = veins(a, 0xB06A20, 3, 3, 0.5, 693);
    for (cx, cy) in scatter(5, 5.0, 694) {
        let (cx, cy) = (cx.floor() + 0.5, cy.floor() + 0.5);
        oval(&mut a, (cx, cy), (1.0, 0.8), [0x4A3A14, 0x2A2010, 0x2A2010], 0.0, |_, _| None);
    }
    a
}

/// La terre nebari : la terre, parcourue de racines pales (eclairees dessus, leur ombre dessous).
pub fn nebari(res: usize) -> Art {
    let mut a = darker(dirt(super::DIRT_PAL, res, 761), 0.72);
    let (r, rr) = (rgb(super::ROOTS_PAL, 'r'), rgb(super::ROOTS_PAL, 'R'));
    let roots = veins(Art::blank(res), r, 3, 3, 0.55, 762);
    let roots2 = veins(Art::blank(res), r, 2, 4, 0.4, 763);
    // Les racines font une case d'epais a toute resolution.
    let thick = unit(res).max(1);
    let on = |i: usize| (0..thick).any(|k| {
        let j = (i + res * res - k * res) % (res * res);
        roots.px[j] != 0 || roots2.px[j] != 0
    });
    for i in 0..res * res {
        let below = (i + res) % (res * res);
        if on(i) {
            a.px[i] = opaque(r);
            a.h[i] = 200;
            if !on(below) {
                a.px[below] = opaque(rr);
                a.h[below] = 120;
            }
        }
    }
    a
}

/// Une image assombrie d'un facteur `k` (ses pixels vides restent vides).
fn darker(mut a: Art, k: f32) -> Art {
    for c in a.px.iter_mut().filter(|c| **c != 0) {
        *c = opaque(tone(*c & 0xFF_FFFF, k));
    }
    a
}

const PATH_PAL: &Pal = &[('a', 0x7A5A3A), ('b', 0x957048), ('c', 0xA8845A), ('d', 0xBC9A6E)];

/// Le chemin de terre battue : une terre tassee, plus claire et plus lisse, ou affleurent quelques cailloux.
pub fn path(res: usize) -> Art {
    let r = ramp(PATH_PAL, "abcd", 5);
    let mut a = blotches(res, 2211, 3, 0.4, 0.12, &[0.06, 0.22, 0.42, 0.22, 0.08]).art(&r);
    for (k, (cx, cy)) in scatter(4, 6.0, 2212).into_iter().enumerate() {
        let rx = 0.9 + rnd(k as i32, 1, 2213) * 0.5;
        oval(&mut a, (cx, cy), (rx, 0.75), [r[1], r[3], r[4]], 0.0, |_, _| None);
    }
    a
}

/// Le flanc du chemin : la terre, coiffee d'une bande de terre battue au bord irregulier.
pub fn path_side(res: usize) -> Art {
    let mut a = darker(dirt(super::DIRT_PAL, res, 21), 0.85);
    let top = path(res);
    let u = unit(res);
    for x in 0..res {
        let col = (x / u) as i32;
        let depth = 3 + (rnd(col / 2, 0, 2215) * 1.99) as usize;
        for y in 0..(depth * u).min(res) {
            let i = y * res + x;
            // La bande tassee, un ton plus claire que la terre, son bord bas sombre.
            a.px[i] = if y + u.max(2) / 2 >= depth * u && y >= u { opaque(rgb(PATH_PAL, 'a')) } else { top.px[i] };
            a.h[i] = 160;
        }
    }
    a
}

/// Le bloc d'ossements : des os couches en rangs decales, chacun arrondi a ses deux bouts (les condyles), eclaire
/// dessus et ombre dessous, dans un fond de moelle sombre.
pub fn bones(res: usize) -> Art {
    let p = super::BONE_PAL;
    let r = ramp(p, "sadbc", 5);
    let w = edge_w(res);
    let grain = face(res, 166, 3, 0.4, [0.2, 0.6, 0.2]);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let row = (fy / 4.0).floor();
            let shift = if row as i32 % 2 == 0 { 0.0 } else { 8.0 };
            let lx = (fx + shift).rem_euclid(16.0);
            let lx = lx.rem_euclid(16.0) - 8.0;
            let ly = fy - row * 4.0 - 2.0;
            // L'os : une tige de deux cases, renflee a ses bouts (a sept cases du milieu).
            let knob = (7.0 - lx.abs()).max(0.0);
            let half = if knob < 1.6 { 2.0 } else { 1.0 };
            let inside = lx.abs() < 7.4 && ly.abs() < half;
            // Le fond de moelle (1), l'ombre portee sous les os (0).
            let k = if !inside {
                if ly >= 1.0 && ly < 1.0 + w { 0 } else { 1 }
            } else if ly < -half + w {
                4
            } else if ly >= half - w {
                1
            } else if knob < 1.6 && lx.abs() > 7.4 - w {
                1
            } else {
                if grain.idx[i] == 0 { 2 } else { 3 }
            };
            out.px[i] = opaque(r[k]);
            out.h[i] = (40 + 50 * k) as u8;
        }
    }
    // Un ton plus clair : la couleur de l'ancien bloc.
    darker(out, 1.2)
}

/// La roche de shonyu (et ses concretions) : un calcaire beige rose en couches ondulees, de minces coulees plus
/// claires qui descendent, quelques grains sombres.
pub fn shonyu(res: usize) -> Art {
    let r = [0x7E5E4C, 0x94705C, 0xA8846C, 0xBC9A82, 0xD8B8A0];
    let grain = face(res, 671, 4, 0.55, [0.25, 0.5, 0.25]);
    let mut out = Art::blank(res);
    let w = edge_w(res);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let wave = (fx / 16.0 * std::f32::consts::TAU * 2.0).sin() * 0.6;
            let band = ((fy + wave) / 2.0).floor().rem_euclid(8.0) as usize;
            let base: i32 = [2, 1, 3, 2, 1, 2, 3, 2][band];
            // Le fil sombre sous chaque couche claire.
            let seam = band == 1 || band == 4;
            let k = if seam && ((fy + wave) / 2.0).fract() > 1.0 - w / 2.0 { 0 } else { (base + grain.idx[i] as i32 - 1).clamp(1, 3) };
            out.px[i] = opaque(r[k as usize]);
            out.h[i] = (80 + 35 * k) as u8;
        }
    }
    // Les coulees : quelques colonnes plus claires, de longueurs differentes.
    let u = unit(res);
    let cw = if u == 1 { 1 } else { u / 2 };
    for col in 0..16 {
        if rnd(col, 0, 672) > 0.22 {
            continue;
        }
        let start = (rnd(col, 1, 672) * 16.0) as usize;
        let len = 4 + (rnd(col, 2, 672) * 7.0) as usize;
        for k in 0..len * u {
            let y = (start * u + k) % res;
            for dx in 0..cw {
                let x = col as usize * u + dx;
                out.px[y * res + x] = opaque(if k + u >= len * u { r[3] } else { r[4] });
                out.h[y * res + x] = 220;
            }
        }
    }
    out
}

/// Le cristal de roche (les pousses de suisho) : les facettes du suisho, plus pales, presque blanches.
pub fn rock_crystal(res: usize) -> Art {
    let mut out = Art::blank(res);
    grid(res, |i, u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        // Des losanges de huit cases : deux par tuile, la teinte de chacun se repete d'une tuile a l'autre.
        let (fu, fv) = ((x + y) / 8.0, (y - x) / 8.0);
        let (iu, iv) = (fu.floor() as i32, fv.floor() as i32);
        let (tu, tv) = (fu - iu as f32, fv - iv as f32);
        let tint = rnd((iu + iv).rem_euclid(4), (iu - iv).rem_euclid(4), 683);
        let w = 1.0 / 8.0 * std::f32::consts::SQRT_2;
        let edge = tu < w || tv < w;
        let c = if edge {
            0xB8A0F0
        } else if tv < 0.5 {
            [0xFAF6FF, 0xEDE4FF, 0xF4EEFF][(tint * 2.99) as usize]
        } else {
            [0xD8CCFA, 0xCCBCF4, 0xE2D8FF][(tint * 2.99) as usize]
        };
        out.px[i] = opaque(c);
        out.h[i] = if edge { 90 } else { 200 };
        out.shine[i] = 200;
    });
    out
}

/// Enleve les pixels presque seuls d'une silhouette (moins de deux voisins pleins).
fn trim(mut a: Art) -> Art {
    let res = a.res as i32;
    let before = a.px.clone();
    for y in 0..res {
        for x in 0..res {
            let i = (y * res + x) as usize;
            if before[i] == 0 {
                continue;
            }
            let n = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < res && ny < res && before[(ny * res + nx) as usize] != 0
                })
                .count();
            if n < 2 {
                a.px[i] = 0;
            }
        }
    }
    a
}

/// Le dodan rouge : un buisson rond de petites feuilles vermillon, en grappes eclairees en haut a gauche, plus
/// sombres vers le bas, ajoure.
pub fn dodan(res: usize) -> Art {
    const PAL: &Pal = &[('a', 0x7A1A1A), ('b', 0xB02A22), ('c', 0xD83E2A), ('d', 0xF05A3A)];
    let mut a = leaves(PAL, "abcd", res, 2207, false);
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let i = y * res + x;
            let e = ((fx - 8.0) / 7.6).powi(2) + ((fy - 9.4) / 6.6).powi(2) + 0.08 * (noise(fx / 16.0, fy / 16.0, 6, 2208) - 0.5);
            if e > 1.0 {
                a.px[i] = 0;
            } else if fy > 12.5 && a.px[i] != 0 {
                // Le bas du buisson, dans l'ombre.
                a.px[i] = opaque(tone(a.px[i] & 0xFF_FFFF, 0.8));
            }
        }
    }
    trim(trim(a))
}

/// L'amas d'urushi : des gouttes de laque collees au mur, chacune bombee (un reflet clair en haut a gauche), une
/// coulure qui pend sous les plus grosses.
pub fn urushi_drops(res: usize) -> Art {
    let p = super::URUSHI_DRIP_PAL;
    let (m, l, d, g, k) = (rgb(p, 'm'), rgb(p, 'l'), rgb(p, 'd'), rgb(p, 'G'), rgb(p, 'k'));
    let mut a = Art::blank(res);
    let w = edge_w(res);
    for (n, (cx, cy)) in scatter(9, 4.2, 1313).into_iter().enumerate() {
        let rad = 1.4 + rnd(n as i32, 1, 1314) * 1.0;
        let (cx, cy) = (cx.clamp(2.5, 13.5), cy.clamp(2.0, 12.5));
        let drip = rad > 1.6;
        for y in 0..res {
            for x in 0..res {
                let (fx, fy) = at16(res, x, y);
                let (dx, dy) = (fx - cx, fy - cy);
                let tail = drip && dy > 0.0 && dy < rad + 2.2 && dx.abs() < 0.5 + 0.35 * (rad + 2.2 - dy) / (rad + 2.2);
                let r = dx.hypot(dy);
                if r >= rad && !tail {
                    continue;
                }
                let i = y * res + x;
                let rim = r >= rad - w && !tail;
                let c = if (dx + 0.45 * rad).hypot(dy + 0.45 * rad) < rad * 0.32 {
                    g
                } else if rim && dx + dy > -0.3 {
                    k
                } else if rim || dx + dy > rad * 0.5 || (tail && r >= rad) {
                    d
                } else if dx + dy < -rad * 0.3 {
                    l
                } else {
                    m
                };
                a.px[i] = opaque(c);
                a.h[i] = 200;
                a.shine[i] = 230;
            }
        }
    }
    a
}

/// Une icone dessinee au pixel pres (`art::sprite`) d'apres un dessin de 16 fait par `f` (`.` le vide), cernee d'un
/// trait d'encre `k`.
fn icon16(f: impl Fn(i32, i32) -> char, pal: &Pal, res: usize) -> Art {
    let map = map16(&f);
    let at = |x: i32, y: i32| if (0..16).contains(&x) && (0..16).contains(&y) { map[y as usize].as_bytes()[x as usize] as char } else { '.' };
    let inked = map16(|x, y| {
        if at(x, y) != '.' {
            at(x, y)
        } else if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| at(x + dx, y + dy) != '.') {
            'k'
        } else {
            '.'
        }
    });
    sprite(&inked, pal, res)
}

/// L'icone du kekkai : l'anneau vermillon barre du sceau qui interdit le passage, ses deux shide de papier.
pub fn kekkai(res: usize) -> Art {
    icon16(
        |x, y| {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 8.5);
            let r = dx.hypot(dy);
            if (3.3..5.3).contains(&r) {
                if r > 4.6 || dx + dy > 2.5 { 'R' } else { 'r' }
            } else if (dx + dy).abs() < 1.1 && r < 3.3 {
                'r'
            } else if (x == 1 || x == 2 || x == 13 || x == 14) && (1..=4).contains(&y) && (x + y) % 3 != 0 && !(x == 2 && y == 4) && !(x == 13 && y == 4) {
                'w'
            } else {
                '.'
            }
        },
        &[('k', 0x1E1C28), ('R', 0x8E1E1A), ('r', 0xD8352B), ('w', 0xF4EEE0)],
        res,
    )
}

/// L'icone du kuhaku : un petit cube rose en pointilles autour de son coeur plein, le vide qu'on reserve.
pub fn kuhaku(res: usize) -> Art {
    let map = map16(|x, y| {
        let (dx, dy) = ((x as f32 - 7.5).abs(), (y as f32 - 7.5).abs());
        let m = dx.max(dy);
        if m == 5.5 && ((x + y) / 2) % 2 == 0 {
            'p'
        } else if m < 1.0 {
            'w'
        } else if m < 2.0 {
            'q'
        } else {
            '.'
        }
    });
    sprite(&map, &[('p', 0xF08AA0), ('q', 0xE87890), ('w', 0xFFC8D2)], res)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Make = Box<dyn Fn(usize) -> Art>;

    /// Les blocs pleins : nom, dessin, encadre (le bord de la tuile est son cadre ou son joint : il se voit d'un bloc a
    /// l'autre, comme dans le dessin de 16).
    fn full_blocks() -> Vec<(&'static str, Make, bool)> {
        use super::super as px;
        let mut v: Vec<(&'static str, Make, bool)> = vec![
            ("mikage", Box::new(|r| speckled(px::MIKAGE_PAL, r, 311)), false),
            ("mikage poli", Box::new(|r| speckled_polished(px::MIKAGE_PAL, r, 313)), true),
            ("senryoku", Box::new(|r| speckled(px::SENRYOKU_PAL, r, 315)), false),
            ("senryoku poli", Box::new(|r| speckled_polished(px::SENRYOKU_PAL, r, 317)), true),
            ("anzan", Box::new(|r| speckled(px::ANZAN_PAL, r, 319)), false),
            ("anzan poli", Box::new(|r| speckled_polished(px::ANZAN_PAL, r, 321)), true),
            ("io", Box::new(io), false),
            ("io poli", Box::new(|r| pierres::polished(px::IO_PAL, r, 383)), true),
            ("io sculpte", Box::new(carved_io), true),
            ("hokai", Box::new(hokai), false),
            ("muraille moussue", Box::new(mossy_wall), true),
            ("ishigaki moussu", Box::new(mossy_ishigaki), true),
            ("ishigaki fendu", Box::new(cracked_ishigaki), true),
            ("ishigaki sculpte", Box::new(carved_ishigaki), true),
            ("kuro fendus", Box::new(cracked_kuro), true),
            ("kuro sculptes", Box::new(carved_kuro), true),
            ("urushi sculptees", Box::new(carved_urushi), true),
            ("briques celestes", Box::new(celestial_bricks), true),
            ("jade lilas", Box::new(lilac_jade), true),
            ("pilier jade", Box::new(|r| lilac_pillar(false, r)), true),
            ("pilier jade flanc", Box::new(|r| lilac_pillar(true, r)), true),
            ("jishaku", Box::new(|r| jishaku(true, r)), true),
            ("jishaku flanc", Box::new(|r| jishaku(false, r)), true),
            ("fer", Box::new(iron_block), true),
            ("or", Box::new(gold_block), true),
            ("diamant", Box::new(diamond_block), true),
            ("gunjo", Box::new(gunjo_block), true),
            ("reiseki", Box::new(reiseki_block), true),
            ("koban", Box::new(koban_block), true),
            ("tamahagane", Box::new(tamahagane_block), true),
            ("fer brut", Box::new(|r| raw_block(px::RAW_IRON_PAL, r, 171, false)), true),
            ("or brut", Box::new(|r| raw_block(px::RAW_GOLD_PAL, r, 172, false)), true),
            ("akagane brut", Box::new(|r| raw_block(px::RAW_COPPER_PAL, r, 173, true)), true),
            ("charbon", Box::new(coal_block), true),
            ("cire", Box::new(wax), true),
            ("mochi", Box::new(mochi), true),
            ("mizuame", Box::new(mizuame), true),
            ("urushi", Box::new(urushi_block), false),
            ("reishi", Box::new(|r| reishi(0x8A1A1E, 0xB02A2C, 0x5E0E14, r, 1180)), false),
            ("reishi asagi", Box::new(|r| reishi(0x167A72, 0x22A496, 0x0C4E48, r, 1182)), false),
            ("suisho", Box::new(suisho_block), true),
            ("obsidienne en larmes", Box::new(crying_obsidian), true),
            ("funki", Box::new(|r| funki(true, r)), true),
            ("funki flanc", Box::new(|r| funki(false, r)), true),
            ("nebari", Box::new(nebari), true),
            ("chemin", Box::new(path), false),
            ("chemin flanc", Box::new(path_side), true),
            ("ossements", Box::new(bones), true),
            ("shonyu", Box::new(shonyu), false),
            ("cristal de roche", Box::new(rock_crystal), false),
        ];
        for age in 0..4usize {
            for shape in 0..3u8 {
                let name: &'static str = Box::leak(format!("akagane {shape} patine {age}").into_boxed_str());
                v.push((name, Box::new(move |r| akagane(shape, age, r)), true));
            }
        }
        v
    }

    /// Les blocs pleins n'ont pas de trou, gardent la meme couleur moyenne d'une resolution a l'autre, et (sauf les
    /// blocs encadres) se raccordent (la meme regle que `art::tests::tuiles_sans_raccord`).
    #[test]
    fn mineraux_sans_raccord() {
        let lum = |c: u32| luma(c) as f64;
        for (name, make, framed) in full_blocks() {
            let base = make(16).px.iter().map(|c| lum(*c)).sum::<f64>() / 256.0;
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                assert!(a.px.iter().all(|p| *p != 0), "{name} en {res} : un trou");
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                assert!((mean - base).abs() < 10.0, "{name} en {res} : {mean} contre {base} en 16");
                if framed {
                    continue;
                }
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let inner = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                let inner_r = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                assert!(seam <= inner * 2.2 + 40.0 && rows <= inner_r * 2.2 + 40.0, "{name} en {res} : raccord {seam} / {rows} contre {inner} / {inner_r}");
            }
        }
    }

    /// Une planche pour juger les dessins : par ligne, un bloc ; en colonnes, le dessin en 16, 32, 64 et 128 (chacun
    /// agrandi a 128), puis neuf tuiles de 16 et neuf de 32 (les raccords).
    /// ART=/chemin/planche.png ART_FILTRE=fer,or cargo test -p client --lib mineraux_planche -- --ignored
    #[test]
    #[ignore]
    fn mineraux_planche() {
        let Ok(path) = std::env::var("ART") else { return };
        let mut rows: Vec<(&str, Make)> = full_blocks().into_iter().map(|(n, m, _)| (n, m)).collect();
        rows.push(("dodan", Box::new(dodan)));
        rows.push(("amas urushi", Box::new(urushi_drops)));
        rows.push(("kekkai", Box::new(kekkai)));
        rows.push(("kuhaku", Box::new(kuhaku)));
        let only = std::env::var("ART_FILTRE").unwrap_or_default();
        let rows: Vec<(&str, Make)> = rows.into_iter().filter(|(n, _)| only.is_empty() || only.split(',').any(|o| n.starts_with(o))).collect();
        let cell = 128usize;
        let cols = 6;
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
            for (col, res) in [(4usize, 16usize), (5, 32)] {
                let a = make(res);
                for y in 0..cell {
                    for x in 0..cell {
                        let (sx, sy) = ((x * 3 * res / cell) % res, (y * 3 * res / cell) % res);
                        put(col, row, x, y, a.px[sy * res + sx]);
                    }
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}
