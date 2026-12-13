//! Les plantes, les coraux, les mousses, les lianes, les fruits et ce que font les betes (oeufs, frai, toiles), au
//! pixel pres : les memes regles que `pixel_art` (une petite gamme par matiere, des amas plutot que des pixels isoles,
//! jamais le ton le plus sombre contre le plus clair, la lumiere en haut a gauche, des tuiles qui se raccordent).
//!
//! Les plantes a jour (coraux, eventails, lianes, racines, lichens) sont des dessins de 16 sur fond transparent : en
//! 16, le dessin tel quel ; au-dela, chaque forme prend son modele (`art::sprite`, ou `tiled_sprite` pour celles qui
//! se raccordent d'un bloc a l'autre). Les blocs pleins sont dessines par formules, en tons ranges, et se raccordent.

use super::art::*;
use super::natif::Art;
use super::{color, Pal};
use std::f32::consts::TAU;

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

/// L'ecart le plus court entre deux positions d'une tuile qui se repete (en unites de tuile).
fn wrap(d: f32) -> f32 {
    d - d.round()
}

/// La hauteur de chaque pixel suivant son ton.
fn heights(d: &mut Draft, lo: f32, step: f32) {
    for i in 0..d.idx.len() {
        d.h[i] = lo + step * d.idx[i] as f32;
    }
}

/// Une matiere rangee en tons : `field` donne la clarte de chaque pixel (la tuile se repete), `shares` la part de
/// chaque ton, du plus sombre au plus clair. Pas de pixel seul, le plus sombre jamais contre le plus clair.
fn ranked(res: usize, shares: &[f32], field: impl Fn(f32, f32, usize) -> f32) -> Draft {
    let mut d = Draft::new(res);
    let mut f = vec![0.0; res * res];
    grid(res, |i, u, v| f[i] = field(u, v, i));
    d.rank(&f, shares, 0);
    d.clean(2);
    if shares.len() > 2 {
        d.guard(0, shares.len() as u8 - 1);
    }
    heights(&mut d, 0.3, 0.55 / (shares.len() - 1).max(1) as f32);
    d
}

/// Un dessin par tons : `f` donne, pour chaque pixel, le rang de son ton (ou `None`, le vide). Les pixels seuls sont
/// rattaches a leurs voisins, le plus sombre ne touche jamais le plus clair.
fn levels(res: usize, top: u8, wrap_edges: bool, f: impl Fn(f32, f32) -> Option<f32>) -> Draft {
    let mut d = Draft::new(res);
    grid(res, |i, u, v| match f(u, v) {
        Some(k) => d.idx[i] = k.round().clamp(0.0, top as f32) as u8,
        None => d.hole[i] = true,
    });
    if wrap_edges || d.hole.iter().all(|h| !h) {
        d.clean(2);
    } else {
        clean_cut(&mut d, 2);
    }
    guard_cut(&mut d, 0, top);
    heights(&mut d, 0.3, 0.6 / top.max(1) as f32);
    d
}

/// `Draft::clean` pour un dessin a jour : un pixel n'a pas de voisin de l'autre cote du bord.
fn clean_cut(d: &mut Draft, passes: usize) {
    let res = d.res as i32;
    let diag = d.res <= 16;
    for _ in 0..passes {
        let before = d.idx.clone();
        for i in 0..before.len() {
            if d.hole[i] {
                continue;
            }
            let (x, y) = (i as i32 % res, i as i32 / res);
            let at = |dx: i32, dy: i32| {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= res || ny >= res {
                    None
                } else {
                    let j = (ny * res + nx) as usize;
                    if d.hole[j] { None } else { Some(before[j]) }
                }
            };
            let me = before[i];
            let side = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let corners = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
            if side.iter().any(|s| at(s.0, s.1) == Some(me)) || (diag && corners.iter().any(|s| at(s.0, s.1) == Some(me))) {
                continue;
            }
            let mut count = [0u8; 16];
            for s in side {
                if let Some(k) = at(s.0, s.1) {
                    count[k as usize & 15] += 1;
                }
            }
            let best = (0..16).max_by_key(|k| (count[*k], 16 - (*k as i32 - me as i32).abs())).unwrap();
            if count[best] > 0 {
                d.idx[i] = best as u8;
            }
        }
    }
}

/// `Draft::guard` qui ignore les trous.
fn guard_cut(d: &mut Draft, lo: u8, hi: u8) {
    let before = d.idx.clone();
    for i in 0..before.len() {
        if d.hole[i] || before[i] != lo {
            continue;
        }
        if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|s| {
            let j = d.at(i, s.0, s.1);
            !d.hole[j] && before[j] == hi
        }) {
            d.idx[i] = lo + 1;
        }
    }
}

/// Un dessin de 16 sur fond transparent (la meme regle que `art::sprite`).
fn cut<S: AsRef<str>>(map: &[S], pal: &Pal, res: usize) -> Art {
    sprite(map, pal, res)
}

/// Un dessin de 16 sur fond transparent qui se repete (des racines, des brins, des lianes) : la meme regle que
/// `art::sprite` (diagonales rejointes en 32, chaque forme eclairee du cote de la lumiere), mais les bords de la
/// tuile se raccordent a la tuile voisine.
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

/// Un dessin de 16 vide (les lignes du haut des dessins poses au sol).
const E: &str = "................";

// ---------------------------------------------------------------- coraux

/// La couleur d'un corail : vivant, la sienne ; blanchi, un gris d'os.
fn coral_base(color: u8, dead: bool) -> u32 {
    if dead { 0xB4ACA2 } else { shared::sango::RGB[color as usize % 5] }
}

/// La gamme d'un corail pose (`k` le fond d'une bouche, `d` l'ombre, `b` la couleur, `c` la lumiere, `h` l'eclat).
fn coral_pal(color: u8, dead: bool) -> Vec<(char, u32)> {
    let base = coral_base(color, dead);
    vec![('k', shade(base, 0.5)), ('d', shade(base, 0.72)), ('b', base), ('c', shade(base, 1.2)), ('h', shade(base, 1.42))]
}

/// Les coraux poses, dans l'ordre des couleurs : le kuda-sango et ses tubes ouverts, le momo-sango et ses
/// circonvolutions, l'awa-sango et ses bulles au bout des tiges, l'hi-sango et ses rameaux en flammes, le tsuno-sango
/// et ses cornes.
const CORALS: [[&str; 16]; 5] = [
    [
        E,
        "........ckc.....",
        "........hbd.....",
        ".ckc....cbd.....",
        ".hbd....cbd.ckc.",
        ".cbd....cbd.hbd.",
        ".cbd.ckccbd.cbd.",
        ".cbd.hbdcbd.cbd.",
        ".cbd.cbdcbd.cbd.",
        ".cbd.cbdcbd.cbd.",
        "..cbdcbdcbd.cbd.",
        "..cbdcbdcbdcbd..",
        "...cbbbbbbbbd...",
        "...dbbbbbbbbd...",
        "....dbbbbbbd....",
        ".....dddddd.....",
    ],
    [
        E,
        E,
        "......hcc.......",
        "...hccbbbc.hcc..",
        "..hcbbbbbbccbbc.",
        "..cbdddddbbbbbd.",
        ".hcbbbbbdbdddbd.",
        ".cbddddbdbdbbdd.",
        ".cbdbbbbdbdbbd..",
        "..dbbdddbbbdbd..",
        "..ddbbbbbddbd...",
        "...ddddbddd.....",
        "......dbd.......",
        "......dbd.......",
        ".....dbbbd......",
        ".....ddddd......",
    ],
    [
        E,
        "..hc......hc....",
        ".hcbc....hcbc...",
        ".cbbd....cbbd...",
        "..dd..hc..dd....",
        "...b.hcbc..b.hc.",
        "...b.cbbd..bhcbc",
        "...b..dd...bcbbd",
        "....b..b..b..dd.",
        "....b..b..b..b..",
        ".....b.b.b..b...",
        ".....bbbbb.b....",
        "......bbbbb.....",
        "......dbbd......",
        "......dbbd......",
        ".....dddddd.....",
    ],
    [
        E,
        "...c.....c......",
        "...cb...cb...c..",
        "....b.c.b...cb..",
        ".c..bcb.b.c..b..",
        ".cb.bb..bcb..b.c",
        "..bdb...bb..bdcb",
        "...bb.c.b..bb.b.",
        "...bdcb.bd.bdbb.",
        "....bb..bb.bb...",
        "....bd.bbd.b....",
        ".....bdbb.bd....",
        "......bbbbd.....",
        "......dbbd......",
        "......dbbd......",
        ".....dddddd.....",
    ],
    [
        E,
        ".h............h.",
        ".cb..........cb.",
        ".cbd...hc...cbd.",
        "..cbd..cb..cbd..",
        "..cbbd.cbdcbbd..",
        "...cbbdcbdcbd...",
        "...cbbbcbbbbd...",
        "....cbbbbbbd....",
        "....cbbbbbbd....",
        ".....cbbbbd.....",
        ".....cbbbbd.....",
        "......cbbd......",
        "......cbbd......",
        "......dbbd......",
        ".....dddddd.....",
    ],
];

/// Les eventails, dans le meme ordre : des tubes qui rayonnent, un eventail festonne aux nervures sinueuses, un
/// eventail perce de bulles, un eventail aux pointes de flammes, des cornes fourchues.
const FANS: [[&str; 16]; 5] = [
    [
        E,
        E,
        E,
        E,
        E,
        ".......ck.......",
        "..ck...cb...kc..",
        "..cb...cb...bd..",
        "...cb..cb..bd...",
        "ck.cb..cb..bd.kc",
        "cbd.cb.cb.bd.bd.",
        ".cbd.cbcbbd.bd..",
        "..cbdcbcbbdbd...",
        "....cbbcbbbd....",
        ".....dbbbbd.....",
        "......dbbd......",
    ],
    [
        E,
        E,
        E,
        E,
        E,
        ".....hc..hc.....",
        "...hccbchbbc.c..",
        "..hcbdbbbbdbbbd.",
        ".hcbbdbbbbdbbdd.",
        ".cdbbbdbbdbbdbd.",
        "hcbdbbdbbdbbdbbd",
        "cbbbdbbdbdbdbbbd",
        ".dbbbdbbbbdbbbd.",
        "..ddbbdbbdbbdd..",
        "....ddbbbbdd....",
        "......dbbd......",
    ],
    [
        E,
        E,
        E,
        E,
        E,
        "......hccb......",
        "....hcbbbbbd....",
        "...hbd..cbbbbd..",
        "..hcbc..cb..bd..",
        "..cbbbccbb..bbd.",
        ".cbb..bbbbcbbbd.",
        ".cbb..cbd..cbbd.",
        "..cbccbbd..cbd..",
        "...dbbbbbccbd...",
        ".....dbbbbdd....",
        "......dbbd......",
    ],
    [
        E,
        E,
        E,
        E,
        ".......h........",
        "...h...cb...h...",
        "...cb.hcbb.cb.h.",
        "..hcbbcbdbbcbbd.",
        "..cbbdbbdbbdbd..",
        ".hcbbbdbdbdbbd..",
        ".cbdbbbddbbdbbd.",
        "..cbdbbdbbdbbd..",
        "...cbddbbddbd...",
        "....cbbdbbbd....",
        ".....dbbbbd.....",
        "......dbbd......",
    ],
    [
        E,
        E,
        E,
        E,
        E,
        E,
        ".h.h..h..h..h.h.",
        ".cbcbcbd.cbcbcd.",
        "..cbbbd..cbbbd..",
        "h..cbbd..cbbd..h",
        "cb..cbbdcbbd..bd",
        ".cbb.cbbbbd.bbd.",
        "..cbbbcbbbbbbd..",
        "....cbbbbbbd....",
        ".....dbbbbd.....",
        "......dbbd......",
    ],
];

/// Un corail pose (`fan` : son eventail), vivant ou blanchi : le meme dessin, en gris.
pub fn coral(color: u8, dead: bool, fan: bool, res: usize) -> Art {
    let map = if fan { &FANS[color as usize % 5] } else { &CORALS[color as usize % 5] };
    cut(map, &coral_pal(color, dead), res)
}

/// Les centres (en cases de 16) des tubes du bloc de kuda-sango : quatre rangs de deux, en quinconce.
fn tube_centres() -> Vec<(f32, f32)> {
    (0..8).map(|k| ((2 + 8 * (k % 2) + 4 * ((k / 2) % 2)) as f32, (2 + 4 * (k / 2)) as f32)).collect()
}

/// Le plus proche de `pts` (en cases de 16, la tuile se repete) : son rang, et l'ecart.
fn nearest(pts: &[(f32, f32)], x: f32, y: f32) -> (usize, f32, f32) {
    let mut best = (0, f32::MAX, 0.0, 0.0);
    for (k, (cx, cy)) in pts.iter().enumerate() {
        let (dx, dy) = (16.0 * wrap((x - cx) / 16.0), 16.0 * wrap((y - cy) / 16.0));
        let d = dx * dx + dy * dy;
        if d < best.1 {
            best = (k, d, dx, dy);
        }
    }
    (best.0, best.2, best.3)
}

/// Un bloc de corail, vivant ou blanchi (le meme dessin, en gris). Le kuda-sango : des tubes serres en quinconce,
/// leur bouche sombre, leur levre eclairee en haut a gauche. Le momo-sango : des circonvolutions, sillons sombres et
/// cretes claires. L'awa-sango : des bulles rondes de tailles diverses, serrees, un jour sombre entre elles. L'hi-sango
/// : des flammes qui montent en chevrons. Le tsuno-sango : des cornes couchees en biais, annelees.
pub fn coral_block(color: u8, dead: bool, res: usize) -> Art {
    let base = coral_base(color, dead);
    let tones = tints(base, &[0.68, 0.92, 1.1, 1.24, 1.4]);
    let seed = 611 + color as u32 * 7;
    let px = 16.0 / res as f32;
    let fine_n = |u: f32, v: f32| noise(u, v, fine(res), seed + 3) - 0.5;
    let d = match color % 5 {
        0 => {
            let pts = tube_centres();
            levels(res, 4, true, |u, v| {
                let (x, y) = (u * 16.0, v * 16.0);
                let (k, dx, dy) = nearest(&pts, x, y);
                let rm = 1.2 + if res >= 32 { 0.3 * (rnd(k as i32, 1, seed) - 0.5) } else { 0.0 };
                let d = (dx * dx + dy * dy).sqrt();
                let side = -(dx + dy) / d.max(0.01);
                Some(if d < rm {
                    // La bouche : le fond sombre, la paroi d'en bas a droite qui recoit le jour.
                    if res >= 32 && dx + dy > 0.35 && d > rm - 2.0 * px { 1.0 } else { 0.0 }
                } else if d < rm + 0.9 {
                    if side > 0.3 {
                        if res >= 32 && d > rm + 0.4 && side > 0.75 { 4.0 } else { 3.0 }
                    } else if side < -0.4 {
                        2.0
                    } else {
                        2.6
                    }
                } else if d < rm + 0.9 + 2.0 * px && side < 0.0 {
                    // L'ombre portee du tube, en bas a droite.
                    0.6
                } else {
                    1.6 + 0.8 * fine_n(u, v)
                })
            })
        }
        1 => levels(res, 4, true, |u, v| {
            // Des sillons paralleles qui serpentent : le sillon sombre, la levre du dessous au jour, le dos de la
            // circonvolution, son flanc bas dans l'ombre.
            let y = v * 16.0;
            let t = (y / 4.0 + 1.1 * (noise(u, v, 2, seed) - 0.5) + 0.45 * (noise(u, v, 4, seed + 1) - 0.5)).rem_euclid(1.0);
            Some(if t < 0.2 {
                0.0
            } else if t < 0.36 {
                if res >= 32 && t > 0.24 && t < 0.31 { 4.0 } else { 3.0 }
            } else if t < 0.76 {
                2.0 + 0.6 * fine_n(u, v)
            } else {
                1.0
            })
        }),
        2 => levels(res, 4, true, |u, v| {
            let c = cells(u, v, 4, 4, 0.85, seed);
            let r = 0.07 + 0.06 * rnd(c.id as i32, 2, seed);
            if c.f1 < r {
                let (nx, ny) = (c.dx / r, c.dy / r);
                let l = -(nx + ny) * 0.9 + 0.4 * (1.0 - nx * nx - ny * ny);
                Some(if l > 0.75 && res >= 32 { 4.0 } else if l > 0.3 { 3.0 } else if l > -0.45 { 2.0 } else { 1.0 })
            } else {
                Some(if c.f2 - c.f1 < 0.04 { 0.0 } else { 0.6 + 0.8 * fine_n(u, v) })
            }
        }),
        3 => levels(res, 4, true, |u, v| {
            // Le bord de la tuile tombe au milieu d'une colonne de chevrons : le raccord ne se voit pas.
            let (x, y) = (u * 16.0 + 2.0, v * 16.0);
            let col = (x / 4.0).floor().rem_euclid(4.0) as i32;
            let lift = rnd(col, 3, seed) * 4.0;
            let t = ((y + lift) / 4.0 - 1.1 * ((x / 4.0).fract() - 0.5).abs() + 0.15 * fine_n(u, v)).rem_euclid(1.0);
            Some(if t < 0.18 {
                0.0
            } else if t < 0.3 {
                1.0
            } else if t < 0.5 {
                if res >= 32 && t < 0.38 && (x / 4.0).fract() < 0.5 { 4.0 } else { 3.0 }
            } else if t < 0.8 {
                2.0
            } else {
                1.4
            })
        }),
        _ => levels(res, 4, true, |u, v| {
            let (x, y) = (u * 16.0, v * 16.0);
            // Des cornes couchees en biais : chacune une bande, annelee en travers.
            let band = ((x + y) / 8.0 + 0.12 * (noise(u, v, 2, seed) - 0.5)).rem_euclid(1.0);
            let ring = ((x - y) / 2.6 + 0.6 * noise(u, v, 3, seed + 2)).rem_euclid(1.0);
            Some(if band < 0.14 {
                0.0
            } else if band < 0.32 {
                if res >= 32 && band > 0.22 && ring < 0.4 { 4.0 } else { 3.0 }
            } else if ring < 0.22 {
                1.0
            } else if band < 0.7 {
                2.0 + 0.5 * fine_n(u, v)
            } else {
                1.6
            })
        }),
    };
    d.art(&tones)
}

// ---------------------------------------------------------------- kaimen

/// Le kaimen, l'eponge de mer : un jaune de paille a peine bossele, crible de pores ronds (leur levre d'en haut a
/// gauche porte son ombre au fond, celle d'en bas a droite prend le jour) ; gorge d'eau, un ocre plus sombre, ses
/// pores pleins d'une eau bleue.
pub fn kaimen(wet: bool, res: usize) -> Art {
    let seed = 631 + wet as u32 * 5;
    let mut tones = if wet { tints(0x9C8A2E, &[0.66, 0.86, 1.02, 1.12, 1.26]) } else { tints(0xD8C850, &[0.64, 0.84, 0.98, 1.06, 1.15]) };
    tones.push(0x4A6A90);
    let px = 16.0 / res as f32;
    let mut d = levels(res, 4, true, |u, v| {
        let lump = fbm(u, v, 3, 2, seed);
        let mut k = if lump > 0.56 { 3.0 } else { 2.0 };
        for (n, big, rmin, rmax) in [(0u32, 4, 0.85, 1.25), (1, 8, 0.4, 0.55)] {
            if n == 1 && res < 32 {
                continue;
            }
            let c = cells((u + 0.11).fract(), (v + 0.17).fract(), big, big, 0.7, seed + 10 * n);
            let r = (rmin + (rmax - rmin) * rnd(c.id as i32, 4, seed + n)) / 16.0;
            let lip = px.max(0.5) / 16.0;
            if c.f1 < r {
                // Le fond du pore : dans l'ombre sous la levre d'en haut a gauche (les petits pores, des 32, a peine
                // creuses).
                // Gorgee d'eau, l'eau emplit les grands pores jusqu'au bord.
                k = if n == 0 && (wet || c.dx + c.dy < 0.3 * r) { 0.0 } else { 1.0 };
            } else if c.f1 < r + lip && n == 0 {
                let side = c.dx + c.dy;
                if side > 0.3 * r {
                    k = 4.0;
                } else if side < -0.3 * r {
                    k = 1.0;
                }
            }
        }
        Some(k)
    });
    if wet {
        for i in 0..d.idx.len() {
            if d.idx[i] == 0 {
                d.idx[i] = 5;
                d.shine[i] = 0.7;
            }
        }
    }
    d.art(&tones)
}

// ---------------------------------------------------------------- mousses

/// Une mousse en coussinets serres (la meme regle que `pierres::moss`), d'apres ses cinq tons.
fn cushions(tones: &[u32], shares: &[f32], res: usize, seed: u32) -> Art {
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 6, 6, 1.0, seed);
        let lit = (-(c.dx + c.dy) / 0.09).clamp(-1.0, 1.0);
        field[i] = 0.2 * lit + 0.45 * fbm(u, v, 4, 2, seed + 5) + 0.35 * noise(u, v, fine(res), seed + 3);
    });
    d.rank(&field, shares, 0);
    d.clean(2);
    d.guard(0, shares.len() as u8 - 1);
    heights(&mut d, 0.3, 0.15);
    d.art(tones)
}

/// Pose une forme (ou `inside`, en cases de 16, est vrai) de trois tons : son bord d'en haut a gauche eclaire
/// (`tones[2]`), celui d'en bas a droite ombre (`tones[0]`), le reste `tones[1]`. Le bord a un pixel en 16 et en 32,
/// une demi-case au-dela. `wrap` : la forme se repete d'une tuile a l'autre.
fn paint(a: &mut Art, tones: [u32; 3], h: u8, wrap_edges: bool, inside: impl Fn(f32, f32) -> bool) {
    let res = a.res;
    let px = 16.0 / res as f32;
    let e = px.max(0.5);
    let w = |t: f32| if wrap_edges { t.rem_euclid(16.0) } else { t };
    let at = |x: f32, y: f32| {
        let (x, y) = (w(x), w(y));
        (wrap_edges || (0.0..16.0).contains(&x) && (0.0..16.0).contains(&y)) && inside(x, y)
    };
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = ((x as f32 + 0.5) * px, (y as f32 + 0.5) * px);
            if !inside(fx, fy) {
                continue;
            }
            let lit = !at(fx - e, fy) || !at(fx, fy - e);
            let dim = !at(fx + e, fy) || !at(fx, fy + e);
            let k = if lit && !dim { 2 } else if dim && !lit { 0 } else { 1 };
            let i = y * res + x;
            a.px[i] = opaque(tones[k]);
            a.h[i] = h.saturating_add(20 * k as u8);
        }
    }
}

const GOKE_MOSS: u32 = 0x0E2A30;
const GOKE_GLOW: u32 = 0x3CE6F0;
const GOKE_BONE: u32 = 0xE6DCC0;

/// La mousse des murmures : un noir bleute en coussinets, semee de lueurs cyan.
fn whisper_moss(res: usize) -> Art {
    let tones = tints(GOKE_MOSS, &[0.62, 0.8, 1.0, 1.18, 1.36]);
    let mut moss = cushions(&tones, &[0.16, 0.3, 0.3, 0.17, 0.07], res, 451);
    dots(&mut moss, &spots(7, 4.5, 452), 1.0, [shade(GOKE_GLOW, 0.55), shade(GOKE_GLOW, 0.8), GOKE_GLOW], 200, 220);
    moss
}

/// La mousse des murmures et ses blocs. `kind` : 0 la mousse, 1 le dessus du mimi-goke (un anneau clair), 2 son
/// cote (un liseré au bord du demi-bloc), 3 le cote du sakebi-goke (une bande d'os au bord du demi-bloc), 4 ses
/// machoires (un anneau de dents d'os, une gorge sombre qui luit au fond), 5 le dessus de la haha-goke (une croix
/// d'os, un coeur qui luit), 6 son cote (des os empiles en bas, la mousse en haut).
pub fn goke(kind: u8, res: usize) -> Art {
    let mut a = whisper_moss(res);
    let teal = [0x164A54, 0x1E5A64, 0x3A8A94];
    let bone = [shade(GOKE_BONE, 0.72), shade(GOKE_BONE, 0.9), GOKE_BONE];
    let glow = [shade(GOKE_GLOW, 0.7), GOKE_GLOW, shade(GOKE_GLOW, 1.5)];
    let ring = |x: f32, y: f32| ((x - 8.0).powi(2) + (y - 8.0).powi(2)).sqrt();
    match kind {
        1 => paint(&mut a, teal, 170, false, |x, y| (4.4..6.0).contains(&ring(x, y))),
        2 => paint(&mut a, teal, 170, true, |_, y| (8.0..9.0).contains(&y)),
        3 => paint(&mut a, bone, 190, true, |_, y| (8.0..9.5).contains(&y)),
        4 => {
            paint(&mut a, [0x061014, 0x081418, 0x0C2026], 20, false, |x, y| ring(x, y) < 5.0);
            // Les dents : un anneau d'os, dentele vers le dedans.
            paint(&mut a, bone, 190, false, |x, y| {
                let r = ring(x, y);
                let t = ((y - 8.0).atan2(x - 8.0) / TAU * 12.0).rem_euclid(1.0);
                (4.6 - 1.4 * (1.0 - (t - 0.5).abs() * 2.0)..7.0).contains(&r)
            });
            paint(&mut a, glow, 200, false, |x, y| ring(x, y) < 2.2);
        }
        5 => {
            paint(&mut a, bone, 190, true, |x, y| (7.0..9.0).contains(&x) || (7.0..9.0).contains(&y));
            paint(&mut a, glow, 210, false, |x, y| ring(x, y) < 2.4);
        }
        6 => {
            // Des os couches, en rangs decales, un joint sombre entre eux.
            let mut b = Art::blank(a.res);
            paint(&mut b, bone, 190, true, |x, y| {
                if y < 8.0 {
                    return false;
                }
                let row = ((y - 8.0) / 4.0).floor();
                let off = if row as i32 % 2 == 0 { 0.0 } else { 4.0 };
                let (lx, ly) = ((x + off).rem_euclid(8.0), (y - 8.0).rem_euclid(4.0));
                lx < 7.0 && ly < 3.0
            });
            let res = a.res;
            for i in 0..res * res {
                if (i / res) as f32 * 16.0 / res as f32 >= 8.0 {
                    a.px[i] = if b.px[i] != 0 { b.px[i] } else { opaque(shade(GOKE_BONE, 0.6)) };
                    a.h[i] = if b.px[i] != 0 { b.h[i] } else { 30 };
                    a.shine[i] = 0;
                }
            }
        }
        _ => {}
    }
    a
}

/// Le cristal du mimi-goke accorde : une gemme violette a grandes facettes, chacune d'un ton, une arete claire en
/// haut a gauche, une arete sombre en bas a droite, un coeur plus clair.
pub fn goke_crystal(res: usize) -> Art {
    let tones = tints(0x9C6AD8, &[0.62, 0.8, 0.92, 1.05, 1.22, 1.5]);
    let d = levels(res, 5, true, |u, v| {
        let c = cells((u + 0.13).fract(), (v + 0.07).fract(), 3, 3, 0.8, 575);
        let gap = c.f2 - c.f1;
        let px = 1.0 / res as f32;
        let core = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() < 0.18;
        let face = 1.5 + 2.0 * rnd(c.id as i32, 1, 575) + if core { 1.0 } else { 0.0 };
        Some(if gap < px * 0.6 + 0.02 {
            // L'arete : claire si elle regarde le jour.
            if c.dx + c.dy < 0.0 { 5.0 } else { 1.0 }
        } else {
            face.min(4.0)
        })
    });
    d.art(&tones)
}

/// Le centre d'un pixel, en cases de 16.
fn at16(res: usize, x: usize, y: usize) -> (f32, f32) {
    let k = 16.0 / res as f32;
    ((x as f32 + 0.5) * k, (y as f32 + 0.5) * k)
}

/// Une boule (centre et rayon en cases de 16) eclairee en haut a gauche : `tones` du plus sombre au plus clair.
fn ball(a: &mut Art, (cx, cy): (f32, f32), r: f32, tones: &[u32], shine: f32) {
    let res = a.res;
    for y in 0..res {
        for x in 0..res {
            let (fx, fy) = at16(res, x, y);
            let (nx, ny) = ((fx - cx) / r, (fy - cy) / r);
            let q = nx * nx + ny * ny;
            if q >= 1.0 {
                continue;
            }
            let l = (0.5 - 0.42 * (nx + ny) + 0.2 * (1.0 - q)).clamp(0.0, 0.999);
            let k = (l * tones.len() as f32) as usize;
            let i = y * res + x;
            a.px[i] = opaque(tones[k]);
            a.h[i] = (120.0 + 120.0 * (1.0 - q).sqrt()) as u8;
            a.shine[i] = (shine * 255.0) as u8;
        }
    }
}

/// Une matiere unie en amas (une pate, un fond), d'apres ses tons.
fn plain(tones: &[u32], shares: &[f32], big: i32, grain: f32, res: usize, seed: u32) -> Art {
    ranked(res, shares, |u, v, _| (1.0 - grain) * fbm(u, v, big, 2, seed) + grain * noise(u, v, fine(res), seed + 7)).art(tones)
}

// ---------------------------------------------------------------- glycine celeste

/// La glycine celeste. `kind` : 0 la tige (un sarment mauve tordu en spirale, des brins en biais, pique de lueurs
/// lilas) ; 1 le bouton (quatre rosettes de petales lilas, blancs au coeur, autour d'un coeur d'or pale) ; 2 le bouton
/// fane (les memes rosettes, ternies d'un gris de cendre mauve).
pub fn glycine(kind: u8, res: usize) -> Art {
    if kind == 0 {
        let tones = [0x4A2866, 0x5E3880, 0x8452B4, 0x9862C2, 0xBC8AE0];
        let d = levels(res, 4, true, |u, v| {
            let (x, y) = (u * 16.0, v * 16.0);
            // Les brins s'enroulent : des bandes en biais, un sillon sombre, la levre au-dessus eclairee.
            let t = ((x + 0.5 * y) / 4.0 + 0.08 * (noise(u, v, 4, 482) - 0.5)).rem_euclid(1.0);
            let f = noise(u, v, fine(res), 483) - 0.5;
            Some(if t < 0.2 {
                0.0
            } else if t < 0.42 {
                if res >= 32 && t < 0.3 { 4.0 } else { 3.0 + f }
            } else if t < 0.82 {
                2.0 + f
            } else {
                1.0
            })
        });
        let mut a = d.art(&tones);
        dots(&mut a, &spots(6, 4.5, 484), 1.0, [0xA88AD0, 0xD8C4F0, 0xF2E8FF], 200, 180);
        return a;
    }
    let fade = |c: u32| {
        let g = shade(c, 0.78);
        mix(g, 0x5A5A5A, 0.33)
    };
    let raw = [0x5E3A8A, 0x8A5CB8, 0xA07ACC, 0xC8A4EC, 0xE2CCF6, 0xF4ECFF, 0xC8A858, 0xF2D88A];
    let tones: Vec<u32> = raw.iter().map(|c| if kind == 2 { fade(*c) } else { *c }).collect();
    let d = levels(res, 7, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let (lx, ly) = (x.rem_euclid(8.0) - 4.0, y.rem_euclid(8.0) - 4.0);
        let r = (lx * lx + ly * ly).sqrt() / 4.0;
        let a = ly.atan2(lx);
        let lobe = (a * 5.0 + 0.4).cos() * 0.5 + 0.5;
        let edge = 0.66 + 0.3 * lobe;
        let side = -(lx + ly) / (lx * lx + ly * ly).sqrt().max(0.01);
        Some(if r < 0.24 {
            if side > 0.2 && res >= 32 { 7.0 } else { 6.0 }
        } else if r < edge {
            // Les petales : blancs au coeur, lilas au bord, la creuse entre deux petales plus sombre.
            let base = if r < 0.45 { 4.6 } else { 3.2 };
            let notch = if lobe < 0.25 && r > 0.45 { -1.2 } else { 0.0 };
            base + notch + if side > 0.5 && r > 0.45 { 0.9 } else if side < -0.5 { -0.8 } else { 0.0 }
        } else if r < edge + 0.18 && side < 0.0 {
            0.0
        } else {
            1.0 + 0.8 * (noise(u, v, fine(res), 485) - 0.5)
        })
    });
    d.art(&tones)
}

// ---------------------------------------------------------------- kanju, umi-hotaru

/// Le kanju, le joyau des marees : une cage de bois flotte sombre, des traverses de cuivre vert-de-gris en croix, un
/// fond d'ardoise bleue ; au milieu le joyau, ferme (une boule bleu nuit) quand il dort, ouvert (un oeil d'or sur une
/// eau claire, sa pupille sombre) quand il veille.
pub fn kanju(awake: bool, res: usize) -> Art {
    let slate = tints(0x30485A, &[0.82, 0.92, 1.0, 1.1]);
    let mut a = plain(&slate, &[0.15, 0.35, 0.35, 0.15], 3, 0.4, res, 641);
    paint(&mut a, [0x2E6A54, 0x4E9A7A, 0x7AC8A4], 180, true, |x, y| (x - 8.0).abs() < 0.75 || (y - 8.0).abs() < 0.75);
    let wood = [0x4A3220, 0x6A4A2E, 0x8E6A44];
    paint(&mut a, wood, 200, false, |x, y| x < 2.0 || y < 2.0 || x >= 14.0 || y >= 14.0);
    // Les clous de cuivre aux coins du cadre.
    for (cx, cy) in [(1.0, 1.0), (15.0, 1.0), (1.0, 15.0), (15.0, 15.0)] {
        paint(&mut a, [0x2E6A54, 0x4E9A7A, 0x7AC8A4], 220, false, |x, y| (x - cx).abs() < 1.0 && (y - cy).abs() < 1.0);
    }
    if awake {
        ball(&mut a, (8.0, 8.0), 4.6, &[0x4AA8C0, 0x6ACCDC, 0x9AE8F0, 0xC8F8FC], 0.9);
        ball(&mut a, (8.0, 8.0), 3.0, &[0xA87A20, 0xD8A838, 0xE8B840, 0xFFDC7A], 0.9);
        paint(&mut a, [0x140C08, 0x201810, 0x3A2A18], 60, false, |x, y| (x - 8.0).abs() < 0.9 && (y - 8.0).abs() < 1.9);
    } else {
        ball(&mut a, (8.0, 8.0), 4.6, &[0x0E1E3A, 0x162C54, 0x1E3A6A, 0x2E5290, 0x5A7EB8], 0.8);
    }
    a
}

/// Les umi-hotaru, les lucioles de mer : leur flanc, des cotes d'algue verte debout (le sillon sombre, l'arete
/// eclairee), piquees de points pales qui luisent ; leur dessus, un bouton de lumiere vert-jaune au milieu d'une
/// collerette verte.
pub fn umihotaru(top: bool, res: usize) -> Art {
    let green = [0x2E5A24, 0x40782E, 0x5A9A40, 0x72B04E, 0x8CC864];
    if top {
        let mut a = plain(&green[1..4], &[0.45, 0.4, 0.15], 3, 0.4, res, 651);
        ball(&mut a, (8.0, 8.0), 4.4, &[0x5E9A3A, 0x7EB84A, 0xA8E05A, 0xC0EC72], 0.5);
        ball(&mut a, (8.0, 8.0), 2.6, &[0xB8E86A, 0xD8F888, 0xE8FF9A, 0xFAFFD8], 1.0);
        return a;
    }
    let d = levels(res, 4, true, |u, v| {
        let x = u * 16.0;
        let t = (x / 4.0).fract();
        let f = noise(u, v, fine(res), 652) - 0.5;
        Some(if t < 0.25 { 0.0 } else if t < 0.5 { 3.4 + f } else if t < 0.85 { 2.2 + f } else { 1.0 })
    });
    let mut a = d.art(&green.map(|c| shade(c, 0.86)));
    dots(&mut a, &spots(6, 4.5, 653), 1.0, [0x9AD068, 0xC8F08A, 0xEEFFC0], 200, 220);
    a
}

// ---------------------------------------------------------------- fruits

/// Une face de suika : un vert franc zebre de bandes sombres dentelees (la suika rayee du Japon), le vert eclaire
/// en long au milieu de chaque bande claire ; le dessus les fait converger vers la queue.
pub fn suika(top: bool, res: usize) -> Art {
    let tones = [0x122614, 0x1E3A1E, 0x2E6A2E, 0x3E8A3A, 0x5EA84A];
    let stem = [0x4A3E20, 0x6B5A2E, 0x8A7640];
    let d = levels(res, 4, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let f = noise(u, v, fine(res), 91) - 0.5;
        let (t, tooth) = if top {
            let (dx, dy) = (x - 8.0, y - 8.0);
            let r = dx.hypot(dy);
            ((dy.atan2(dx) / TAU * 8.0).rem_euclid(1.0), 0.06 * ((r * 2.2).sin()))
        } else {
            // Les dents de la bande : un zigzag de deux pixels de haut.
            let zig = ((y / 2.0).fract() - 0.5).abs() * 2.0;
            ((x / 4.0 + 0.06 * (y * TAU / 16.0).sin()).rem_euclid(1.0), 0.07 * zig)
        };
        let t = (t + tooth).rem_euclid(1.0);
        Some(if t < 0.12 {
            0.0
        } else if t < 0.3 {
            1.0
        } else if t < 0.5 {
            3.0 + f
        } else if t < 0.72 {
            if res >= 32 && t < 0.62 && f > -0.1 { 4.0 } else { 3.4 + f }
        } else {
            2.0 + f
        })
    });
    let mut a = d.art(&tones);
    if top {
        paint(&mut a, stem, 200, false, |x, y| (x - 8.0).hypot(y - 8.0) < 1.6);
    }
    a
}

/// Le flanc de la kabocha (le potiron vert du Japon) : des cotes bombees, chacune eclairee a gauche, un sillon sombre
/// entre elles, quelques verrues fauves ; le haut et le bas un peu plus sombres.
fn kabocha_side_draft(res: usize) -> Draft {
    levels(res, 5, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let t = (x / 4.0).fract();
        let f = noise(u, v, fine(res), 1201) - 0.5;
        let rim = if !(1.0..15.0).contains(&y) { -1.0 } else { 0.0 };
        Some(if t < 0.16 {
            0.0
        } else if t < 0.4 {
            (3.6 + f + rim).min(4.0)
        } else if t < 0.8 {
            2.2 + f + rim
        } else {
            1.2 + rim * 0.5
        })
    })
}

const KABOCHA_TONES: [u32; 6] = [0x173A20, 0x1F4A2A, 0x2F6B3A, 0x3C7C42, 0x4A8A4A, 0xC9A56C];

pub fn kabocha_side(res: usize) -> Art {
    let mut a = kabocha_side_draft(res).art(&KABOCHA_TONES);
    // Quelques verrues fauves.
    dots(&mut a, &[(6.0, 3.0), (14.0, 6.0), (2.0, 11.0), (10.0, 13.0)], 0.72, [0xA88452, 0xC9A56C, 0xE0C48E], 180, 0);
    a
}

/// Le dessus de la kabocha : les cotes rayonnent autour du pedoncule brun.
pub fn kabocha_top(res: usize) -> Art {
    let d = levels(res, 4, true, |u, v| {
        let (dx, dy) = (u * 16.0 - 8.0, v * 16.0 - 8.0);
        let r = dx.hypot(dy);
        let t = (dy.atan2(dx) / TAU * 8.0).rem_euclid(1.0);
        let f = noise(u, v, fine(res), 1203) - 0.5;
        Some(if r > 7.4 {
            1.0
        } else if t < 0.18 {
            0.0
        } else if t < 0.45 {
            3.4 + f - r * 0.05
        } else {
            2.2 + f - r * 0.05
        })
    });
    let mut a = d.art(&KABOCHA_TONES[..5]);
    paint(&mut a, [0x5E3A26, 0x86583F, 0xA87A58], 210, false, |x, y| (x - 8.0).hypot(y - 8.0) < 2.0);
    a
}

/// Le visage sculpte : deux yeux et un grand sourire, le bord de chair orange autour du creux (eteint, sombre ; dans
/// la lanterne, d'un jaune de flamme).
const KABOCHA_CARVE: [&str; 16] = [
    E,
    E,
    E,
    "..okkoo..ookko..",
    "..kkkko..okkkk..",
    "..okkoo..ookko..",
    E,
    E,
    "..ok........ko..",
    "...okkkkkkkko...",
    "....okkkkkko....",
    "......okko......",
    E,
    E,
    E,
    E,
];

pub fn kabocha_face(lit: bool, res: usize) -> Art {
    let (hollow, rim) = if lit { (0xFFE27A, 0xFFB040) } else { (0x3A2412, 0xE8902A) };
    // La chair : tout le visage, son bord eclaire en haut a gauche ; le creux par-dessus, uni (la lumiere vient du
    // dedans).
    let flesh: Vec<String> = KABOCHA_CARVE.iter().map(|r| r.replace('k', "o")).collect();
    let face = tiled_sprite(&flesh, &[('o', rim)], res);
    let mut hole = tiled_sprite(&KABOCHA_CARVE.map(|r| r.replace('o', ".")), &[('k', hollow)], res);
    for i in 0..hole.px.len() {
        if hole.px[i] != 0 {
            hole.px[i] = opaque(hollow);
            hole.h[i] = 20;
            hole.shine[i] = if lit { 255 } else { 0 };
        }
    }
    let face = face.over(&hole);
    kabocha_side(res).over(&face)
}

/// Le cactus : deux cotes par face, chacune eclairee a gauche, un sillon sombre entre elles ; des epines claires par
/// paires, chacune avec son ombre.
pub fn cactus(res: usize) -> Art {
    let tones = [0x24542E, 0x2F6A3A, 0x44894A, 0x55984F, 0x62A85E];
    let d = levels(res, 4, true, |u, v| {
        let x = u * 16.0;
        let t = (x / 8.0).fract();
        let f = noise2(u, v, 2, fine(res), 1301) - 0.5;
        Some(if !(0.07..0.93).contains(&t) {
            0.0
        } else if t < 0.2 {
            2.8 + f
        } else if t < 0.36 {
            4.0
        } else if t < 0.72 {
            2.4 + f
        } else {
            1.0 + f * 0.5
        })
    });
    let mut a = d.art(&tones);
    // Les epines : un point clair, son ombre en bas a droite, en quinconce le long des cotes.
    let cell = |x: f32, y: f32, cx: f32, cy: f32| (cx..cx + 1.0).contains(&x) && (cy..cy + 1.0).contains(&y);
    for (sx, sy) in [(2.0, 1.0), (10.0, 3.0), (5.0, 6.0), (13.0, 8.0), (2.0, 11.0), (10.0, 13.0), (5.0, 14.0), (13.0, 4.0)] {
        paint(&mut a, [0x1E4626, 0x24542E, 0x2F6A3A], 90, true, |x, y| cell(x, y, sx + 1.0, sy) || cell(x, y, sx, sy + 1.0));
        paint(&mut a, [0xB8B49A, 0xECE9D2, 0xFFFDF0], 220, true, |x, y| cell(x, y, sx, sy));
    }
    a
}

/// La cabosse de kakao (verte, blonde, mure) : des cotes en long, l'arete eclairee, le sillon sombre, la peau
/// grumeleuse.
pub fn kakao_pod(stage: u8, res: usize) -> Art {
    let pal = [super::KAKAO_GREEN, super::KAKAO_TAN, super::KAKAO_RIPE][stage.min(2) as usize];
    let (a, b, c, d) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'), rgb(pal, 'd'));
    let tones = [shade(a, 0.85), a, b, c, d];
    levels(res, 4, true, |u, v| {
        let x = u * 16.0;
        let t = (x / 16.0 * 3.0).fract();
        let f = noise2(u, v, 3, fine(res), 1401 + stage as u32) - 0.5;
        Some(if t < 0.1 {
            0.0
        } else if t < 0.25 {
            1.4 + f
        } else if t < 0.6 {
            if t > 0.38 && t < 0.5 { 4.0 } else { 3.0 + f }
        } else {
            1.8 + f
        })
    })
    .art(&tones)
}

/// Les vrilles du mimi-goke : trois tiges ondulees, sombres au pied, leur bout enroule ; au repos d'un bleu de nuit,
/// eveillees d'un cyan qui luit.
const TENDRILS: [&str; 16] = [
    E,
    "..........cc....",
    "...cc....c..c...",
    "..c..c...cc.....",
    "..cc.....b......",
    "...b.....b...cc.",
    "...b.....b..c..c",
    "....b...b...cc..",
    "....b...b....b..",
    ".....b...b...b..",
    ".....b...b..b...",
    "....d...d...b...",
    "....d...d...d...",
    "....d...d....d..",
    ".....d...d...d..",
    ".....d...d...d..",
];

pub fn tendrils(awake: bool, res: usize) -> Art {
    let pal: &Pal = if awake { &[('d', 0x1E8A98), ('b', 0x3CC8D8), ('c', 0x8CF8FF)] } else { &[('d', 0x0E2428), ('b', 0x14363C), ('c', 0x2E7A84)] };
    let mut a = cut(&TENDRILS, pal, res);
    if awake {
        a.shine.iter_mut().zip(&a.px).for_each(|(s, p)| *s = if *p != 0 { 200 } else { 0 });
    }
    a
}

/// La sasayaki-suji, les veines de la mousse des murmures : des nervures sombres qui se croisent en biais, une lueur
/// cyan a chaque croisement ; elles se raccordent d'un bloc a l'autre.
const SUJI: [&str; 16] = [
    "..d.......k.....",
    "..d......k......",
    "...d....k.......",
    "...dd..k........",
    "....dck.........",
    "....kc..........",
    "...k..dd........",
    "..k.....d.......",
    "kk.......d....kk",
    "..........d..k..",
    "...........dck..",
    "...........cd...",
    "..........k..d..",
    ".........k....d.",
    "........k......d",
    "..d....k.......d",
];

pub fn suji(res: usize) -> Art {
    let mut a = tiled_sprite(&SUJI, &[('k', 0x0C2E3A), ('d', 0x144652), ('c', 0x9CF0F0)], res);
    for i in 0..a.px.len() {
        if a.px[i] != 0 && (a.px[i] & 0xFF) > 0xC0 {
            a.shine[i] = 230;
        }
    }
    a
}

// ---------------------------------------------------------------- satsuki, haigoke, kinshi

/// Des fleurs semees sur un feuillage (en cases de 16, la tuile se repete) : cinq petales magenta autour d'un coeur
/// rose, eclaires en haut a gauche.
fn blossoms(a: &mut Art, n: usize, seed: u32, petal: [u32; 3], heart: [u32; 3]) {
    let mut pts: Vec<(f32, f32)> = Vec::new();
    let mut k = 0;
    while pts.len() < n && k < 400 {
        let p = ((rnd(k, 1, seed) * 16.0).floor() + 0.5, (rnd(k, 2, seed) * 16.0).floor() + 0.5);
        k += 1;
        if pts.iter().all(|q| (16.0 * wrap((p.0 - q.0) / 16.0)).hypot(16.0 * wrap((p.1 - q.1) / 16.0)) > 4.5) {
            pts.push(p);
        }
    }
    for (cx, cy) in pts {
        let d = |x: f32, y: f32| (16.0 * wrap((x - cx) / 16.0), 16.0 * wrap((y - cy) / 16.0));
        paint(a, petal, 200, true, |x, y| {
            let (dx, dy) = d(x, y);
            dx.abs() + dy.abs() < 1.7
        });
        paint(a, heart, 220, true, |x, y| {
            let (dx, dy) = d(x, y);
            dx.abs() < 0.55 && dy.abs() < 0.55
        });
    }
}

/// Le satsuki : un feuillage vert profond, en touffes ; en fleurs, seme de fleurs magenta au coeur rose. `k` : 0 le
/// dessus du buisson, 1 ses cotes, 2 le feuillage (le bloc).
pub fn satsuki(k: u8, bloom: bool, res: usize) -> Art {
    let tones = [0x23502A, 0x326A36, 0x448442, 0x5CA04E, 0x78BD61];
    let seed = [701, 711, 741][k as usize % 3] + if bloom { 20 } else { 0 };
    // Des touffes de feuilles serrees (quatre par quatre) : chacune eclairee en haut a gauche, separees par un trait
    // sombre d'un pixel de 16 a toutes les tailles.
    let edge = 0.9 / 16.0;
    let mut a = levels(res, 4, true, |u, v| {
        let c = cells(u, v, 4, 4, 0.9, seed);
        if c.f2 - c.f1 < edge {
            return Some(0.0);
        }
        let lit = (-(c.dx + c.dy) / 0.16).clamp(-1.0, 1.0);
        Some(2.0 + 1.1 * lit + 0.5 * (rnd(c.id as i32, 2, seed) - 0.5) + 0.4 * (noise(u, v, fine(res), seed + 4) - 0.5))
    })
    .art(&tones);
    if bloom {
        blossoms(&mut a, 5, seed + 2, [0xA82A6E, 0xD23C8C, 0xEE6AAE], [0xE88ABE, 0xF7A6CF, 0xFFD8EA]);
    }
    a
}

/// Les tiges du satsuki, sous le pave de feuilles : quatre rameaux bruns qui partent d'un pied.
pub fn satsuki_stems(res: usize) -> Art {
    let pal: &Pal = &[('w', 0x6B4A2E), ('W', 0x4E3420), ('l', 0x86603C)];
    const MAP: [&str; 16] = [
        "..l...l....l..l.",
        "..lw..lw...lw.lw",
        "...lw.lw..lw.lw.",
        "...lw.lw..lw.lw.",
        "....lwlw.lw.lw..",
        "....lwlw.lw.lw..",
        ".....lwwlw.lw...",
        ".....lwwlwlw....",
        "......lwlww.....",
        "......lwwww.....",
        ".......lww......",
        ".......lWW......",
        ".......lWW......",
        ".......lWW......",
        ".......lWW......",
        ".......WWW......",
    ];
    cut(&MAP, pal, res)
}

const HAIGOKE: [u32; 5] = [0x4E5A4C, 0x5E6A5C, 0x7A8878, 0x98A494, 0xB8C0B0];

/// La haigoke, une mousse d'un gris-vert cendre : le bloc, en coussinets ; le dessus du tapis, plus clair.
pub fn haigoke(carpet: bool, res: usize) -> Art {
    let shares: &[f32] = if carpet { &[0.08, 0.2, 0.34, 0.26, 0.12] } else { &[0.12, 0.26, 0.34, 0.2, 0.08] };
    cushions(&HAIGOKE, shares, res, 771 + carpet as u32)
}

/// Les pans de haigoke (dessins de 16 qui se raccordent) : des meches debout, chacune eclairee a gauche, plus claires
/// a leur bout. `kind` : 0 le pan bas (jusqu'a mi-hauteur), 1 le pan haut (tout le mur), 2 le pan du tapis du haut,
/// 3 la pendante, 4 son bout.
pub fn haigoke_pan(kind: u8, res: usize) -> Art {
    let pal: &Pal = &[('a', HAIGOKE[1]), ('b', HAIGOKE[2]), ('c', HAIGOKE[3]), ('d', HAIGOKE[4])];
    let seed = 790 + kind as u32;
    let map: Vec<String> = (0..16)
        .map(|y: i32| {
            (0..16)
                .map(|x: i32| {
                    let r = |k: i32| rnd(x, k, seed);
                    // Les meches : une colonne sur deux pend (la pendante), toutes poussent (les pans).
                    let hang = kind >= 3;
                    // Les meches pendantes, par une ou par deux.
                    if hang && matches!(x, 1 | 4 | 6 | 9 | 11 | 14) {
                        return '.';
                    }
                    let (top, bottom) = match kind {
                        0 => (7 + (r(1) * 4.0) as i32, 16),
                        1 => ((r(1) * 3.0) as i32 - 1, 16),
                        2 => (8 + (r(1) * 4.0) as i32, 16),
                        3 => (-1, 16),
                        _ => (-1, 7 + (r(1) * 8.0) as i32),
                    };
                    if y < top || y >= bottom {
                        return '.';
                    }
                    // Le bout de la meche s'eclaire ; le long de la meche, des amas de deux ou trois pixels.
                    let tip = if hang { y == bottom - 1 && bottom < 16 } else { y == top && top >= 0 };
                    let run = rnd(x, y / 3 + (r(2) * 3.0) as i32, seed + 3);
                    if tip {
                        'd'
                    } else if x % 2 == 1 && !hang && run > 0.7 {
                        'a'
                    } else if run > 0.55 {
                        'c'
                    } else {
                        'b'
                    }
                })
                .collect()
        })
        .collect();
    if kind == 1 || kind == 3 { tiled_sprite(&map, pal, res) } else { cut(&map, pal, res) }
}

/// Le kinshi, la terre tissee de mycelium : une terre gris-mauve, parcourue de filaments blancs qui serpentent ; son
/// flanc, la terre coiffee d'une frange blanc mauve.
pub fn kinshi(side: bool, res: usize) -> Art {
    if side {
        return dirt(super::DIRT_PAL, res, 21).over(&cap(super::CAP_KINSHI, res, 805, true));
    }
    let tones = [0x5E4E5E, 0x6E5C6C, 0x7E6A7A, 0x8E7A8A];
    let mut a = ranked(res, &[0.12, 0.38, 0.36, 0.14], |u, v, _| 0.55 * fbm(u, v, 4, 2, 804) + 0.45 * noise(u, v, fine(res), 806)).art(&tones);
    // Les filaments : de courts brins blancs brises, qui courent sur la terre.
    strands(&mut a, 6, 1.6, 807, [0x9A8A9A, 0xB8A8B8, 0xD8CCD8]);
    a
}

/// L'akita-buki : sa grande feuille ronde vue de dessus (`v` les nervures qui rayonnent), sa tranche, sa tige.
const AKITABUKI_LEAF: [&str; 16] = [
    "....aabbbbaa....",
    "..abcccvcccbba..",
    ".abcvcccvcccvba.",
    ".bccvcccvccvcba.",
    "abcccvccvcvccbba",
    "bccccvcvvvccccba",
    "bvvvvvvvsvvvvvvb",
    "bccccvvvvvccccba",
    "abcccvcvcvcccbba",
    "abccvccvccvccba.",
    ".abcvccbvcbvcba.",
    ".abbcvbbvbbvbba.",
    "..aabbbbvbbbaa..",
    "....aaabbbaa....",
    E,
    E,
];

pub fn akitabuki_leaf(res: usize) -> Art {
    cut(&AKITABUKI_LEAF, super::FUKI_PAL, res)
}

/// La tranche de la feuille : le dessus clair, le dessous plus sombre, une nervure qui la traverse par endroits.
pub fn akitabuki_edge(res: usize) -> Art {
    let tones = [0x24561F, 0x2E6B2A, 0x4C9A3A, 0x5EAE44, 0x6FBF4E];
    levels(res, 4, true, |u, v| {
        let y = v * 16.0;
        let f = noise2(u, v, fine(res), 2, 1601) - 0.5;
        let vein = (u * 16.0 / 5.0).fract() < 0.2;
        Some(if (y / 2.0).fract() < 0.5 { if vein { 4.0 } else { 3.0 + f } } else { 1.2 + f })
    })
    .art(&tones)
}

/// La tige de l'akita-buki : vert pale, striee en long, eclairee a gauche (vue sur deux plans en croix).
pub fn akitabuki_stem(res: usize) -> Art {
    const MAP: [&str; 16] = [
        "....vsssssSS....",
        "....vsvsssSS....",
        "....vsvssSSS....",
        "....vssssSSS....",
        "....vssvsSSS....",
        "....vssvssSS....",
        "....vssssSSS....",
        "....vsssvsSS....",
        "....vsssvsSS....",
        "....vssssSSS....",
        "....vsvsssSS....",
        "....vsvssSSS....",
        "....vssssSSS....",
        "....vsssvsSS....",
        "....SssssSSS....",
        "....SSsSSSSS....",
    ];
    cut(&MAP, super::FUKI_PAL, res)
}

/// La liane tsuta (le lierre du Japon) : deux tiges qui serpentent, garnies de feuilles en coeur eclairees en haut a
/// gauche ; elle se raccorde d'une case a l'autre, en haut comme sur les cotes.
const TSUTA: [&str; 16] = [
    "L.Ll.......s..mL",
    "LLll...LL.Ll...L",
    "Lllms..LLLlls..l",
    "lmm.s..lLllms...",
    ".m...LL.lmm.s...",
    "Ll...LLLlm.s.LL.",
    "ll...lLllm.s.LLL",
    "lm..s.lmm.s..lLl",
    "mLl.s..m..s...lm",
    "Llls..LL.Ll...Lm",
    "llms..LLLlls..lL",
    "mm.sLLlLllms...l",
    "l.s.LLLlmm..LL.L",
    "l.s.lLllm...LLLl",
    "m..s.lmm....lLll",
    "...s..m....s.lmm",
];

pub fn tsuta(res: usize) -> Art {
    tiled_sprite(&TSUTA, &[('s', 0x6B5A2E), ('m', 0x2E6A2E), ('l', 0x4F9C3C), ('L', 0x86C95A)], res)
}

/// Le lichen hotaru : des plaques gris-vert, chacune eclairee en haut a gauche, au coeur pique d'un point qui luit.
const LICHEN: [&str; 16] = [
    E,
    "..mml....mlm....",
    ".mllmd..mlGmd...",
    ".lGlmd..mmmd....",
    ".mmmd....dd.....",
    "..dd......mlm...",
    "..........lGlm..",
    ".....mlm..mmmd..",
    "....mlGlm..dd...",
    "....mmlmd.......",
    "..ml.ddd...mml..",
    ".mlGm.....mlGm..",
    ".mmmd.....mmmd..",
    "..dd.......dd...",
    E,
    E,
];

/// Le lichen hotaru (`urushi` : les gouttes de laque de l'amas d'urushi, sur le meme dessin).
pub fn lichen(pal: &Pal, res: usize) -> Art {
    let mut a = cut(&LICHEN, pal, res);
    let glow = color(pal, 'G');
    for i in 0..a.px.len() {
        if a.px[i] != 0 && (a.px[i] & 0xFF_FFFF) == (glow & 0xFF_FFFF) {
            a.shine[i] = 255;
        }
    }
    a
}

/// Les racines higene : des radicelles pales qui pendent du haut, plus sombres a leur bout.
const HIGENE: [&str; 16] = [
    "rRrr.rrRrr.rrRr.",
    ".r.r..r..r..r.r.",
    ".r.r..r..R..r.r.",
    ".r..r.r..r..r.R.",
    ".R..r.R..r..R...",
    ".r..r.r...r.r...",
    "..r.r..r..r.r...",
    "..r.R..r..R..r..",
    "..r....r..r..r..",
    "..R....R.....R..",
    "..r.....r....r..",
    ".........r......",
    ".........R......",
    E,
    E,
    E,
];

pub fn higene(res: usize) -> Art {
    cut(&HIGENE, &[('r', 0xC9A878), ('R', 0x9E7E56)], res)
}

// ---------------------------------------------------------------- lotus, toile, oeufs, frai

/// Le lotus, vu de dessus : une feuille ronde fendue jusqu'au coeur, ses nervures claires qui rayonnent, son bord
/// sombre ; au milieu la fleur rose, ses petales clairs au coeur jaune.
pub fn lotus(res: usize) -> Art {
    let tones = [0x1F4A2A, 0x2F6B3A, 0x3E7E3A, 0x4A8A3A, 0x5E9A3E, 0xC8507A, 0xE07898, 0xF4B6C8, 0xFBD9E3, 0xF2C850, 0xFFE38A];
    let d = levels(res, 10, false, |u, v| {
        let (dx, dy) = (u * 16.0 - 8.0, v * 16.0 - 8.0);
        let r = dx.hypot(dy);
        let a = dy.atan2(dx);
        let side = -(dx + dy) / r.max(0.01);
        let notch = dx > 0.0 && dy.abs() < dx * 0.3 + 0.2;
        if r < 1.4 {
            return Some(if side > 0.0 { 10.0 } else { 9.0 });
        }
        if r < 4.0 {
            // Huit petales, clairs au bout eclaire, rose plus sombre dans les creux.
            let p = ((a / TAU * 8.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let edge = 3.0 + 1.0 * (1.0 - p);
            if r < edge {
                return Some(if p > 0.8 { 5.0 } else if r < 2.5 { 8.0 } else if side > 0.2 { 8.0 } else if side < -0.4 { 6.0 } else { 7.0 });
            }
        }
        if r > 6.9 || notch {
            return None;
        }
        let rib = ((a / TAU * 10.0).rem_euclid(1.0) - 0.5).abs() < 0.09 && r > 4.0;
        Some(if r > 6.1 { 0.0 } else if rib { 4.0 } else if side > 0.3 { 3.0 } else if side < -0.5 { 1.0 } else { 2.0 })
    });
    d.art(&tones)
}

/// La toile de tsuchigumo : huit fils qui rayonnent du coeur, des cercles de fil tendus de l'un a l'autre, d'un
/// blanc gris (les rayons plus clairs que les cercles).
const COBWEB: [&str; 16] = [
    "w......w......w.",
    ".w....vwv....w..",
    "..wvvv.w.vvvw...",
    "..vw...w...wv...",
    ".v..w..w..w..v..",
    ".v...wvwvw...v..",
    "v...vvw.wvv...v.",
    "wwwwww...wwwwww.",
    "v...vvw.wvv...v.",
    ".v...wvwvw...v..",
    ".v..w..w..w..v..",
    "..vw...w...wv...",
    "..wvvv.w.vvvw...",
    ".w....vwv....w..",
    "w......w......w.",
    E,
];

pub fn cobweb(res: usize) -> Art {
    cut(&COBWEB, &[('w', 0xE6E6EE), ('v', 0xC8C8D2)], res)
}

/// Les oeufs d'umigame : une coquille creme, mate, semee de taches vertes ; fendue une fois, deux fois (la fente
/// sombre, sa levre eclairee).
pub fn umigame_egg(crack: u8, res: usize) -> Art {
    let shell = [0xD4CAAA, 0xE4DABA, 0xEDE4C8, 0xF2EAD2, 0xFAF4E4];
    let a = plain(&shell, &[0.06, 0.2, 0.36, 0.28, 0.1], 3, 0.45, res, 1701);
    let mut a = a;
    let pts = spots(10, 3.5, 1702);
    let (big, small) = pts.split_at(5);
    dots(&mut a, big, 1.0, [0x5A8A4A, 0x7AAA6A, 0x9AC48A], 160, 0);
    dots(&mut a, small, 0.72, [0x5A8A4A, 0x7AAA6A, 0x9AC48A], 160, 0);
    if crack > 0 {
        // La fente : une ligne brisee qui descend du haut, une seconde branche a la seconde felure.
        let pts: &[(f32, f32)] = if crack == 1 { &[(7.5, 0.0), (6.5, 2.5), (7.5, 4.5), (6.0, 6.5)] } else { &[(7.5, 0.0), (6.5, 2.5), (7.5, 4.5), (6.0, 6.5), (4.0, 8.0), (6.5, 8.5), (9.0, 10.0), (9.5, 13.0)] };
        let near = |x: f32, y: f32, wd: f32| {
            pts.windows(2).any(|s| {
                let ((x0, y0), (x1, y1)) = (s[0], s[1]);
                let (vx, vy) = (x1 - x0, y1 - y0);
                let t = (((x - x0) * vx + (y - y0) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                (x - x0 - t * vx).hypot(y - y0 - t * vy) < wd
            })
        };
        let wd = if res <= 16 { 0.55 } else { 0.5 };
        paint(&mut a, [0x3E3226, 0x5A4A3A, 0x6E5C48], 20, false, |x, y| near(x, y, wd));
    }
    a
}

/// Le frai de gama : des oeufs ronds et translucides, un point sombre au coeur, en grappes sur l'eau (le reste a
/// jour) ; il se raccorde d'un bloc a l'autre.
pub fn frog_spawn(res: usize) -> Art {
    let mut a = Art::blank(res);
    let jelly = [0xA8B8A0, 0xB8C8B0, 0xCCDAC4, 0xE4EEDC];
    let eggs = [(2.5, 2.5), (7.0, 3.5), (12.5, 2.0), (4.5, 7.5), (10.0, 7.0), (14.5, 9.0), (2.0, 12.0), (7.5, 12.0), (12.0, 13.0), (5.5, 15.5)];
    for (cx, cy) in eggs {
        // La tuile se repete : chaque oeuf est pose aussi la ou il deborde.
        for (ox, oy) in [(0.0, 0.0), (16.0, 0.0), (-16.0, 0.0), (0.0, 16.0), (0.0, -16.0)] {
            ball(&mut a, (cx + ox, cy + oy), 1.9, &jelly, 0.8);
            ball(&mut a, (cx + ox + 0.25, cy + oy + 0.25), 0.75, &[0x1E241C, 0x2A3028, 0x3A4236], 0.3);
        }
    }
    a
}

// ---------------------------------------------------------------- champignons de Yomi, saru-no-koshikake

/// Le saru-no-koshikake. `k` : 0 son chapeau, des zones concentriques festonnees, d'un roux sombre au coeur a une
/// creme au bord ; 1 sa tranche, une chair creme rayee de croutes brunes ; 2 son dessous, une creme percee de pores.
pub fn saru(k: u8, res: usize) -> Art {
    match k {
        0 => {
            let tones = [0x4E200E, 0x6A2E16, 0x8E4A22, 0xB06E30, 0xC8944A, 0xD8B47A, 0xE6D4AC];
            levels(res, 6, true, |u, v| {
                let (dx, dy) = (16.0 * wrap(u - 0.5), 16.0 * wrap(v - 0.5));
                let r = dx.hypot(dy) + (dy.atan2(dx) * 5.0).sin() * 0.45;
                let zone = [1.0, 2.0, 3.0, 1.6, 4.0, 5.0][((r / 1.35) as usize).min(5)];
                // Chaque zone bombee : son bord vers le coeur dans l'ombre, l'autre au jour.
                let f = (r / 1.35).fract();
                let lift = if f > 0.6 && dx + dy < 0.0 { 1.0 } else if f < 0.25 { -0.8 } else { 0.0 };
                Some(zone + lift + 0.5 * (noise(u, v, fine(res), 1801) - 0.5))
            })
            .art(&tones)
        }
        1 => {
            let tones = [0x5E2C14, 0x8A4A22, 0xC4AE86, 0xDCCCA4, 0xEADCB8, 0xF4EAD0];
            levels(res, 5, true, |u, v| {
                let y = v * 16.0;
                let t = (y / 4.0).fract();
                let f = noise(u, v, fine(res), 1802) - 0.5;
                Some(if (0.5..0.75).contains(&t) { if f > 0.25 { 0.0 } else { 1.0 } } else if t < 0.25 && t > 0.0 { 4.0 + f } else { 3.0 + f })
            })
            .art(&tones)
        }
        _ => {
            let tones = [0x9A8462, 0xC4AE86, 0xDCCCA4, 0xEADCB8, 0xF4EAD0];
            let mut a = plain(&tones[2..], &[0.25, 0.5, 0.25], 3, 0.4, res, 1803);
            for j in 0..6 {
                for i in 0..6 {
                    let (cx, cy) = ((i as f32 + 0.5 * (j % 2) as f32) * 16.0 / 6.0 + 1.0, j as f32 * 16.0 / 6.0 + 1.0);
                    paint(&mut a, [tones[0], tones[1], tones[1]], 40, true, |x, y| {
                        let (dx, dy) = (16.0 * wrap((x - cx) / 16.0), 16.0 * wrap((y - cy) / 16.0));
                        (dx / 0.55).powi(2) + (dy / 0.95).powi(2) < 1.0
                    });
                }
            }
            a
        }
    }
}

/// Le chōchin-take : une lanterne de papier orange, ses cerceaux de bambou sombres en travers (le papier bombe entre
/// deux, plus clair au milieu), une couture debout, la lumiere qui perce en taches.
pub fn chochin_take(res: usize) -> Art {
    let tones = [0x7A3010, 0xB45A24, 0xD87A34, 0xF0A048, 0xFFC878, 0xFFE4A0];
    let d = levels(res, 5, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let t = (y / 4.0).fract();
        let f = noise(u, v, fine(res), 1174) - 0.5;
        // Les lueurs se choisissent par pixel de 16 : le meme dessin a toutes les tailles.
        let glow = noise((x.floor() + 0.5) / 16.0, (y.floor() + 0.5) / 16.0, 8, 1173) > 0.72;
        Some(if t < 0.13 {
            0.0
        } else if t < 0.25 {
            2.0
        } else if glow && t > 0.45 && t < 0.9 {
            5.0
        } else if t < 0.85 {
            3.6 + f
        } else {
            2.8 + f
        })
    });
    let mut a = d.art(&tones);
    for i in 0..a.px.len() {
        if a.px[i] & 0xFF_FFFF == tones[5] || a.px[i] & 0xFF_FFFF == tones[4] {
            a.shine[i] = 220;
        }
    }
    a
}

/// Le reishi : un chapeau de laque, en arcs de croissance bombes (le sillon sombre, l'arete au jour), luisant.
pub fn reishi(base: u32, light: u32, dark: u32, seed: u32, res: usize) -> Art {
    let tones = [shade(dark, 0.8), dark, base, light, shade(light, 1.3)];
    let mut d = levels(res, 4, true, |u, v| {
        let y = v * 16.0;
        let t = (y / 4.0 + 0.5 * (noise2(u, v, 3, 2, seed) - 0.5)).rem_euclid(1.0);
        let f = noise(u, v, fine(res), seed + 1) - 0.5;
        Some(if t < 0.15 {
            0.0
        } else if t < 0.32 {
            if noise(u, v, 6, seed + 2) > 0.6 { 4.0 } else { 3.0 }
        } else if t < 0.75 {
            2.0 + f
        } else {
            1.0 + f * 0.6
        })
    });
    for i in 0..d.shine.len() {
        d.shine[i] = 0.25 + 0.15 * d.idx[i] as f32;
    }
    d.art(&tones)
}

/// Les racines de Yomi : des brins qui montent du sol et se courbent, clairs en haut, de la couleur du chapeau au pied.
const YOMI_ROOTS: [&str; 16] = [
    E,
    E,
    "....r.......r...",
    "...r.....r...r..",
    "...r....r....r..",
    "....r...r...r...",
    "....r...r...r...",
    ".r..rr..r..rr...",
    "..r..r..r..r..r.",
    "..r..r.rr..r..r.",
    "..rR.r.r...r.rR.",
    "...R.rRR..rR.R..",
    "...RR.RR..R.RR..",
    "....R.RR.RR.R...",
    "....RRRRRRRRR...",
    E,
];

pub fn yomi_roots(light: u32, base: u32, res: usize) -> Art {
    cut(&YOMI_ROOTS, &[('r', light), ('R', base)], res)
}

/// La liane de Yomi (la shidare-zuru pend, la nejire-zuru monte) : son corps se raccorde d'un bloc a l'autre ; son
/// bout s'arrete. Des bourgeons qui luisent.
pub fn yomi_vine(tip: bool, rising: bool, vine: u32, bud: u32, res: usize) -> Art {
    let map: Vec<String> = if tip {
        let t = &super::YOMI_VINE_TIP;
        if rising { t.iter().rev().map(|r| r.to_string()).collect() } else { t.iter().map(|r| r.to_string()).collect() }
    } else {
        super::YOMI_VINE.iter().map(|r| r.to_string()).collect()
    };
    let pal: &Pal = &[('v', vine), ('l', bud)];
    let mut a = if tip { cut(&map, pal, res) } else { tiled_sprite(&map, pal, res) };
    for i in 0..a.px.len() {
        if a.px[i] != 0 && luma_of(a.px[i]) + 30 > luma_of(bud) {
            a.shine[i] = 230;
        }
    }
    a
}

fn luma_of(c: u32) -> u32 {
    (((c >> 16) & 0xFF) * 299 + ((c >> 8) & 0xFF) * 587 + (c & 0xFF) * 114) / 1000
}

// ---------------------------------------------------------------- gama-toro

/// Un gama-tōrō (le clair, le moyen et le sombre de sa robe). Le bout : un cadre sombre, une lueur ronde au milieu,
/// blanche au coeur, cerclee de clair. Le flanc : des plis de membrane debout, chacun eclaire a gauche, des bandes
/// de lumiere qui ondulent.
pub fn gama_toro(end: bool, (lit, mid, deep): (u32, u32, u32), res: usize) -> Art {
    let tones = [shade(deep, 0.85), deep, mid, mix(mid, lit, 0.5), lit, 0xFFFFFF];
    let d = levels(res, 5, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let f = noise(u, v, fine(res), 2221) - 0.5;
        if end {
            let edge = x.min(y).min(16.0 - x).min(16.0 - y);
            let r = (x - 8.0).hypot(y - 8.0);
            Some(if edge < 1.0 {
                if x + y < 16.0 && (x < 1.0 || y < 1.0) { 2.0 } else { 0.0 }
            } else if edge < 2.0 {
                2.0
            } else if r < 3.0 {
                5.0
            } else if r < 4.6 {
                4.0
            } else if r < 5.6 {
                3.0
            } else {
                3.8 + f
            })
        } else {
            let col = (x / 4.0).floor();
            let t = (x / 4.0).fract();
            let wave = ((v * TAU + col * 1.3).sin() * 0.5 + 0.5) * 3.0;
            Some(if t < 0.2 {
                1.0
            } else if t > 0.45 && t < 0.7 && wave > 1.6 {
                5.0
            } else if wave > 2.0 || t < 0.4 {
                4.0
            } else if wave < 0.7 {
                2.0
            } else {
                3.0 + f * 0.6
            })
        }
    });
    let mut a = d.art(&tones);
    a.shine.iter_mut().for_each(|s| *s = 160);
    a
}

// ---------------------------------------------------------------- nori, wara, goza

/// Le bloc de nori : des feuilles d'algue sechee empilees, d'un vert presque noir (le bord de chaque feuille prend le
/// jour), liees de deux brins de paille tressee. Dessus : les feuilles pliees en carres concentriques.
pub fn nori(top: bool, res: usize) -> Art {
    let tones = [0x141E14, 0x1E2A1E, 0x2E4A2A, 0x3E5E34, 0x8A7048, 0xC9A56C, 0xE0C08A];
    levels(res, 6, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let f = noise(u, v, fine(res), 2301) - 0.5;
        if top {
            let ring = (x - 7.5).abs().max((y - 7.5).abs());
            let t = (ring / 2.0).fract();
            let lit = x - 7.5 < 0.0 && (y - 7.5).abs() <= (x - 7.5).abs() || y - 7.5 < 0.0 && (x - 7.5).abs() <= (y - 7.5).abs();
            return Some(if t < 0.25 { 1.0 } else if t < 0.5 && lit { 3.0 } else { 2.0 + 0.6 * f });
        }
        if (3.0..4.0).contains(&y) || (12.0..13.0).contains(&y) {
            // La paille : des torons en biais, clairs et fauves.
            let s = ((x + y) / 2.0).fract();
            return Some(if s < 0.5 { 6.0 } else { 5.0 });
        }
        if (2.0..3.0).contains(&y) || (11.0..12.0).contains(&y) {
            return Some(4.0);
        }
        // Les feuilles empilees : chacune son bord clair en haut, le reste sombre, quelques plis plus clairs.
        let t = (y / 2.0).fract();
        let fold = noise2(u, v, 4, 8, 2302) > 0.66;
        Some(if t < 0.5 { if fold { 2.0 } else { 1.0 } } else if f > 0.3 && res >= 32 { 1.0 } else { 0.0 })
    })
    .art(&tones)
}

/// La botte de wara : des tiges de riz dorees, debout et serrees (chacune claire a gauche, un jour sombre entre
/// elles), liees de deux cordes de paille rouge sombre tressee. Dessus : les tiges coupees, cerclees de la corde.
pub fn wara(top: bool, res: usize) -> Art {
    let tones = [0x6A2A18, 0x8A3A22, 0xA8762E, 0xC09C48, 0xD8B45A, 0xE8CC7A, 0xF6E2A0];
    levels(res, 6, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let cord = |p: f32, q: f32| if ((p + q) / 2.0).fract() < 0.5 { 1.0 } else { 0.0 };
        if top {
            let edge = x.min(y).min(16.0 - x).min(16.0 - y);
            if edge < 1.0 {
                let along = if x < 1.0 || x >= 15.0 { y } else { x };
                return Some(cord(along, 0.0));
            }
            // Les bouts des tiges, serres en quinconce : chacun bombe, eclaire en haut a gauche, le jour sombre
            // entre eux.
            let (gx, gy) = (x / 4.0, y / 4.0);
            let row = gy.floor();
            let off = if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
            let (lx, ly) = ((gx + off).fract() - 0.5, gy.fract() - 0.5);
            let r = lx.hypot(ly);
            return Some(if r > 0.47 { 2.0 } else if lx + ly < -0.25 { 6.0 } else if lx + ly > 0.2 { 3.0 } else { 4.6 + 0.6 * (noise(u, v, fine(res), 2402) - 0.5) });
        }
        if (3.0..5.0).contains(&y) || (11.0..13.0).contains(&y) {
            return Some(cord(x, y));
        }
        // Des tiges de quatre pixels de 16 : l'ombre entre deux, le dos au jour, le flanc.
        let t = (x / 4.0 + 0.08 * (noise2(u, v, 3, 1, 2403) - 0.5)).rem_euclid(1.0);
        let f = noise2(u, v, fine(res), 2, 2404) - 0.5;
        Some(if t < 0.25 { 2.0 } else if t < 0.5 { 5.0 + f } else { 4.0 + f })
    })
    .art(&tones)
}

/// La natte goza : des rangs de jonc tresse, chaque rang eclaire en haut et ombre en bas, le fil de chaine qui le
/// lie tous les quatre pixels, en quinconce d'un rang a l'autre.
pub fn goza(res: usize) -> Art {
    let tones = [0x8A6E2C, 0xA88838, 0xC4A24C, 0xD8B45A, 0xE8CC7A, 0xF4DE9A];
    levels(res, 5, true, |u, v| {
        let (x, y) = (u * 16.0, v * 16.0);
        let row = (y / 2.0).floor() as i32;
        let t = (y / 2.0).fract();
        let off = if row % 2 == 0 { 1.0 } else { 3.0 };
        let knot = ((x - off).rem_euclid(4.0)) < 1.0;
        let f = noise2(u, v, fine(res), 8, 2501) - 0.5;
        Some(if knot && row % 2 == 1 { 1.0 } else if t < 0.5 { 4.0 + f } else if knot { 0.0 } else { 2.6 + f })
    })
    .art(&tones)
}

/// Le reishi pose, a ses trois ages : des chapeaux laques brun-rouge en demi-lune (le bord fauve, un eclat clair en
/// haut a gauche, le dessous sombre), de plus en plus nombreux, sur un pied court.
const REISHI: [[&str; 16]; 3] = [
    [
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        "......ooooo.....",
        ".....oRhrrro....",
        ".....oRrrrrk....",
        "......kkkkk.....",
        ".......sS.......",
        ".......sS.......",
    ],
    [
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        E,
        "..ooooo.........",
        ".oRhrrro........",
        ".oRrrrrk.ooooo..",
        "..kkkkk.oRhrrro.",
        "...sS...oRrrrrk.",
        "...sS....kkkkk..",
        "...sS.....sS....",
        "...sS.....sS....",
    ],
    [
        E,
        E,
        E,
        E,
        E,
        "..ooooo.........",
        ".oRhRrrro.......",
        "oRrrrrrrkoooooo.",
        "okrrrrrkoRhrrrro",
        ".kkkkkkkoRrrrrrk",
        "...sS....kkkkkk.",
        "...ooooo...sS...",
        "..oRhrrro..sS...",
        "..oRrrrrk..sS...",
        "...kkkkk...sS...",
        ".....sS....sS...",
    ],
];

pub fn reishi_plant(age: u8, res: usize) -> Art {
    let pal: &Pal = &[('k', 0x5E1810), ('r', 0x96301E), ('R', 0xB24A2C), ('o', 0xE6AA5A), ('h', 0xFFD2BE), ('s', 0xC4A078), ('S', 0x9A7A56)];
    let mut a = cut(&REISHI[age.min(2) as usize], pal, res);
    // La laque luit.
    for i in 0..a.px.len() {
        let c = a.px[i] & 0xFF_FFFF;
        if a.px[i] != 0 && (c >> 16) > 0x80 && ((c >> 8) & 0xFF) < 0x80 {
            a.shine[i] = 150;
        }
    }
    a
}

/// Des points (en cases de 16, aux coins des pixels de 16) choisis au hasard sur la tuile, loin les uns des autres.
fn spots(n: usize, margin: f32, seed: u32) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    let mut k = 0;
    while out.len() < n && k < 600 {
        let p = ((rnd(k, 1, seed) * 16.0).floor(), (rnd(k, 2, seed) * 16.0).floor());
        k += 1;
        if out.iter().all(|q| (16.0 * wrap((p.0 - q.0) / 16.0)).hypot(16.0 * wrap((p.1 - q.1) / 16.0)) > margin) {
            out.push(p);
        }
    }
    out
}

/// Des points ronds (rayon `r` en cases de 16 : 1 fait un carre de deux pixels en 16, un rond au-dela), eclaires en
/// haut a gauche ; ils se raccordent d'un bloc a l'autre.
fn dots(a: &mut Art, pts: &[(f32, f32)], r: f32, tones: [u32; 3], h: u8, shine: u8) {
    for (cx, cy) in pts {
        let inside = |x: f32, y: f32| (16.0 * wrap((x - cx) / 16.0)).hypot(16.0 * wrap((y - cy) / 16.0)) < r;
        paint(a, tones, h, true, inside);
        if shine > 0 {
            let res = a.res;
            for y in 0..res {
                for x in 0..res {
                    let (fx, fy) = at16(res, x, y);
                    if inside(fx, fy) {
                        a.shine[y * res + x] = shine;
                    }
                }
            }
        }
    }
}

/// Des brins fins (filaments, fils), chacun de deux traits brises d'un pixel de 16 de large, poses au hasard.
fn strands(a: &mut Art, n: usize, len: f32, seed: u32, tones: [u32; 3]) {
    for (k, (cx, cy)) in spots(n, 3.0, seed).into_iter().enumerate() {
        let dir = |j: u32| {
            let t = rnd(k as i32, j as i32, seed + 5) * TAU;
            (t.cos(), t.sin())
        };
        let (d1, d2) = (dir(1), dir(2));
        let (mx, my) = (cx + 0.5 + d1.0 * len, cy + 0.5 + d1.1 * len);
        let segs = [((cx + 0.5, cy + 0.5), (mx, my)), ((mx, my), (mx + d2.0 * len * 0.8, my + d2.1 * len * 0.8))];
        let w = if a.res <= 16 { 0.5 } else { 0.4 };
        paint(a, tones, 180, true, |x, y| {
            segs.iter().any(|((x0, y0), (x1, y1))| {
                let (vx, vy) = (x1 - x0, y1 - y0);
                let (px, py) = (16.0 * wrap((x - x0) / 16.0), 16.0 * wrap((y - y0) / 16.0));
                let t = ((px * vx + py * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                (px - t * vx).hypot(py - t * vy) < w
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Make = Box<dyn Fn(usize) -> Art>;

    /// Les blocs pleins (ils se raccordent d'un bloc a l'autre) : nom, dessin, encadre (le cadre se voit d'un bloc a
    /// l'autre, comme dans le dessin de 16).
    fn full_blocks() -> Vec<(String, Make, bool)> {
        let mut v: Vec<(String, Make, bool)> = Vec::new();
        for c in 0..5u8 {
            for dead in [false, true] {
                v.push((format!("bloc corail {c}{}", if dead { " blanchi" } else { "" }), Box::new(move |r| coral_block(c, dead, r)), false));
            }
        }
        v.push(("kaimen".into(), Box::new(|r| kaimen(false, r)), false));
        v.push(("kaimen mouille".into(), Box::new(|r| kaimen(true, r)), false));
        for k in 0..7u8 {
            v.push((format!("goke {k}"), Box::new(move |r| goke(k, r)), k == 6));
        }
        v.push(("cristal goke".into(), Box::new(goke_crystal), false));
        for k in 0..3u8 {
            v.push((format!("glycine {k}"), Box::new(move |r| glycine(k, r)), false));
        }
        v.push(("kanju".into(), Box::new(|r| kanju(false, r)), true));
        v.push(("kanju eveille".into(), Box::new(|r| kanju(true, r)), true));
        v.push(("umihotaru flanc".into(), Box::new(|r| umihotaru(false, r)), false));
        v.push(("umihotaru dessus".into(), Box::new(|r| umihotaru(true, r)), false));
        v.push(("suika".into(), Box::new(|r| suika(false, r)), false));
        v.push(("suika dessus".into(), Box::new(|r| suika(true, r)), true));
        v.push(("kabocha".into(), Box::new(kabocha_side), true));
        v.push(("kabocha dessus".into(), Box::new(kabocha_top), true));
        v.push(("kabocha sculptee".into(), Box::new(|r| kabocha_face(false, r)), true));
        v.push(("kabocha lanterne".into(), Box::new(|r| kabocha_face(true, r)), true));
        v.push(("cactus".into(), Box::new(cactus), false));
        for k in 0..3u8 {
            v.push((format!("kakao {k}"), Box::new(move |r| kakao_pod(k, r)), true));
        }
        for (n, k, bloom) in [("satsuki dessus", 0u8, false), ("satsuki flanc", 1, false), ("satsuki fleuri", 0, true), ("satsuki fleuri flanc", 1, true), ("feuillage satsuki", 2, false), ("feuillage satsuki fleuri", 2, true)] {
            v.push((n.into(), Box::new(move |r| satsuki(k, bloom, r)), false));
        }
        v.push(("haigoke".into(), Box::new(|r| haigoke(false, r)), false));
        v.push(("tapis haigoke".into(), Box::new(|r| haigoke(true, r)), false));
        v.push(("kinshi".into(), Box::new(|r| kinshi(false, r)), false));
        v.push(("kinshi flanc".into(), Box::new(|r| kinshi(true, r)), true));
        v.push(("akitabuki tranche".into(), Box::new(akitabuki_edge), false));
        for k in 0..3u8 {
            v.push((format!("oeuf umigame {k}"), Box::new(move |r| umigame_egg(k, r)), k > 0));
        }
        for k in 0..3u8 {
            v.push((format!("saru {k}"), Box::new(move |r| saru(k, r)), k == 0));
        }
        v.push(("chochin take".into(), Box::new(chochin_take), false));
        v.push(("bloc reishi".into(), Box::new(|r| reishi(0x8A1A1E, 0xB02A2C, 0x5E0E14, 1180, r)), false));
        v.push(("bloc reishi asagi".into(), Box::new(|r| reishi(0x167A72, 0x22A496, 0x0C4E48, 1181, r)), false));
        for (k, look) in [(0xFFF4C8, 0xF2CE6E, 0xC8902E), (0xEEFFD8, 0xB6E6A0, 0x6EA866), (0xFFEEFA, 0xEAC2EE, 0xB07AC0)].into_iter().enumerate() {
            v.push((format!("gama toro bout {k}"), Box::new(move |r| gama_toro(true, look, r)), true));
            v.push((format!("gama toro flanc {k}"), Box::new(move |r| gama_toro(false, look, r)), false));
        }
        v.push(("nori".into(), Box::new(|r| nori(false, r)), false));
        v.push(("nori dessus".into(), Box::new(|r| nori(true, r)), true));
        v.push(("wara".into(), Box::new(|r| wara(false, r)), false));
        v.push(("wara dessus".into(), Box::new(|r| wara(true, r)), true));
        v.push(("goza".into(), Box::new(goza), false));
        v
    }

    /// Les dessins a jour (plantes, coraux poses, lianes).
    fn cutouts() -> Vec<(String, Make)> {
        let mut v: Vec<(String, Make)> = Vec::new();
        for c in 0..5u8 {
            for dead in [false, true] {
                v.push((format!("corail {c}{}", if dead { " blanchi" } else { "" }), Box::new(move |r| coral(c, dead, false, r))));
                v.push((format!("eventail {c}{}", if dead { " blanchi" } else { "" }), Box::new(move |r| coral(c, dead, true, r))));
            }
        }
        v.push(("vrilles".into(), Box::new(|r| tendrils(false, r))));
        v.push(("vrilles eveillees".into(), Box::new(|r| tendrils(true, r))));
        v.push(("suji".into(), Box::new(suji)));
        v.push(("tiges satsuki".into(), Box::new(satsuki_stems)));
        for k in 0..5u8 {
            v.push((format!("pan haigoke {k}"), Box::new(move |r| haigoke_pan(k, r))));
        }
        v.push(("feuille akitabuki".into(), Box::new(akitabuki_leaf)));
        v.push(("tige akitabuki".into(), Box::new(akitabuki_stem)));
        v.push(("tsuta".into(), Box::new(tsuta)));
        v.push(("lichen".into(), Box::new(|r| lichen(super::super::HOTARU_PAL, r))));
        v.push(("higene".into(), Box::new(higene)));
        v.push(("lotus".into(), Box::new(lotus)));
        v.push(("toile".into(), Box::new(cobweb)));
        v.push(("frai".into(), Box::new(frog_spawn)));
        v.push(("racines kurenai".into(), Box::new(|r| yomi_roots(0xB02A2C, 0x8A1A1E, r))));
        v.push(("racines asagi".into(), Box::new(|r| yomi_roots(0x22A496, 0x167A72, r))));
        v.push(("shidare zuru".into(), Box::new(|r| yomi_vine(true, false, 0xB02A2C, 0xF07050, r))));
        v.push(("shidare zuru corps".into(), Box::new(|r| yomi_vine(false, false, 0xB02A2C, 0xF07050, r))));
        v.push(("nejire zuru".into(), Box::new(|r| yomi_vine(true, true, 0x22A496, 0x7AF0D8, r))));
        for k in 0..3u8 {
            v.push((format!("reishi {k}"), Box::new(move |r| reishi_plant(k, r))));
        }
        v.push(("kusudama".into(), Box::new(|r| sprite(&super::super::F_KUSUDAMA, super::super::F_KUSUDAMA_PAL, r))));
        v
    }

    /// Les blocs pleins n'ont pas de trou, gardent la meme couleur moyenne d'une resolution a l'autre, et se
    /// raccordent (la meme regle que `art::tests::tuiles_sans_raccord`).
    #[test]
    fn plantes_sans_raccord() {
        let lum = |c: u32| luma(c) as f64;
        let mut errs = Vec::new();
        for (name, make, framed) in full_blocks() {
            let base = make(16).px.iter().map(|c| lum(*c)).sum::<f64>() / 256.0;
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                if a.px.iter().any(|p| *p == 0) {
                    errs.push(format!("{name} en {res} : un trou"));
                }
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                if (mean - base).abs() >= 10.0 {
                    errs.push(format!("{name} en {res} : {mean:.1} contre {base:.1} en 16"));
                }
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let inner = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                let inner_r = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).sum::<f64>() / (res - 1) as f64;
                // Un raccord pas plus marque que le trait le plus fort du dedans (les rayures, les joints) passe aussi.
                let max_c = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).fold(0.0, f64::max);
                let max_r = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).fold(0.0, f64::max);
                let bad = |seam: f64, mean: f64, max: f64| seam > mean * 2.2 + 40.0 && seam > max * 1.05 + 40.0;
                if !framed && (bad(seam, inner, max_c) || bad(rows, inner_r, max_r)) {
                    errs.push(format!("{name} en {res} : raccord {seam:.0} / {rows:.0} contre {inner:.0} / {inner_r:.0}"));
                }
            }
        }
        // Les dessins a jour ont du vide et du plein, a chaque resolution.
        for (name, make) in cutouts() {
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                let full = a.px.iter().filter(|p| **p != 0).count();
                if full == 0 || full == res * res {
                    errs.push(format!("{name} en {res} : {full} pixels pleins"));
                }
            }
        }
        assert!(errs.is_empty(), "{}", errs.join("\n"));
    }

    /// Une planche pour juger les dessins : par ligne, un bloc ; en colonnes, le dessin en 16, 32, 64 et 128 (chacun
    /// agrandi a 128), puis les raccords (neuf tuiles de 32, quatre de 16, quatre de 64).
    /// ART=/chemin/planche.png ART_FILTRE=corail,kaimen cargo test -p client --lib plantes_planche -- --ignored
    #[test]
    #[ignore]
    fn plantes_planche() {
        let Ok(path) = std::env::var("ART") else { return };
        let mut rows: Vec<(String, Make)> = full_blocks().into_iter().map(|(n, m, _)| (n, m)).collect();
        rows.extend(cutouts());
        let only = std::env::var("ART_FILTRE").unwrap_or_default();
        let rows: Vec<(String, Make)> = rows.into_iter().filter(|(n, _)| only.is_empty() || only.split(',').any(|o| n.starts_with(o))).collect();
        let cell = 128usize;
        let cols = 7;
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
            // Puis les raccords : neuf tuiles de 32, quatre de 16 et quatre de 64.
            for (col, res, n) in [(4usize, 32usize, 3usize), (5, 16, 2), (6, 64, 2)] {
                let a = make(res);
                for y in 0..cell {
                    for x in 0..cell {
                        let (sx, sy) = ((x * res * n / cell) % res, (y * res * n / cell) % res);
                        put(col, row, x, y, a.px[sy * res + sx]);
                    }
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}
