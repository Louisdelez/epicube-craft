//! Les peintures des kakejiku (D16e) : cinquante et une estampes originales, a la maniere des ukiyo-e et des
//! lavis, dessinees ici point par point. Chaque peinture a sa monture de soie, un filet sombre et le sceau rouge
//! du peintre ; le dessin lui-meme est fait de formes simples (disques, triangles, vagues, traits) en aplats.
//!
//! `paint(k, x, y)` donne la couleur (0xRRGGBB) du point (x, y) de la peinture `k`, en blocs depuis son coin haut
//! gauche (y vers le bas).
use shared::kakejiku::VARIANTS;

type C = u32;

fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

fn shade(c: C, k: f32) -> C {
    if k < 1.0 {
        mix(0x000000, c, k)
    } else {
        mix(c, 0xFFFFFF, k - 1.0)
    }
}

fn hash(x: i32, y: i32, s: u32) -> f32 {
    (shared::util::hash(x, y, 7, s) & 0xFFFF) as f32 / 65535.0
}

/// Un bruit doux (valeurs aux noeuds d'une grille, lissees).
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - ix as f32, y - iy as f32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = hash(ix, iy, s) + (hash(ix + 1, iy, s) - hash(ix, iy, s)) * sx;
    let b = hash(ix, iy + 1, s) + (hash(ix + 1, iy + 1, s) - hash(ix, iy + 1, s)) * sx;
    a + (b - a) * sy
}

fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.55 + noise(x * 2.1, y * 2.1, s + 1) * 0.3 + noise(x * 4.3, y * 4.3, s + 2) * 0.15
}

/// Distance d'un point a un segment.
fn seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    ((p.0 - a.0 - dx * t).powi(2) + (p.1 - a.1 - dy * t).powi(2)).sqrt()
}

fn dist(p: (f32, f32), c: (f32, f32)) -> f32 {
    ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt()
}

/// Dans une ellipse de centre `c`, de demi-axes `r`.
fn ell(p: (f32, f32), c: (f32, f32), r: (f32, f32)) -> bool {
    ((p.0 - c.0) / r.0).powi(2) + ((p.1 - c.1) / r.1).powi(2) < 1.0
}

/// Sous la ligne d'une montagne de sommet `top`, de demi-largeur a la base `half` (base en `base`), aux flancs
/// un peu tremblants.
fn mount(p: (f32, f32), top: (f32, f32), half: f32, base: f32, s: u32) -> bool {
    let k = (p.0 - top.0).abs() / half;
    let wob = (noise(p.0 * 3.0, 0.0, s) - 0.5) * 0.08 * (base - top.1);
    p.1 > top.1 + k * (base - top.1) + wob
}

/// Un pin : un tronc et trois etages de branches.
fn pine(p: (f32, f32), x: f32, base: f32, size: f32) -> Option<C> {
    if (p.0 - x).abs() < size * 0.05 && p.1 < base && p.1 > base - size * 0.9 {
        return Some(0x4A3020);
    }
    for k in 0..3 {
        let cy = base - size * (0.35 + 0.22 * k as f32);
        let w = size * (0.45 - 0.1 * k as f32);
        if ell(p, (x + (k as f32 - 1.0) * size * 0.05, cy), (w, size * 0.09)) {
            return Some(if p.1 < cy - size * 0.03 { 0x3E6A3A } else { 0x24452A });
        }
    }
    None
}

/// Des fleurs de cerisier semees autour d'un rameau (a < b).
fn blossoms(p: (f32, f32), a: (f32, f32), b: (f32, f32), spread: f32, s: u32, petal: C) -> Option<C> {
    if seg(p, a, b) < spread * 0.08 {
        return Some(0x3A2418);
    }
    let cell = spread * 0.22;
    let (ix, iy) = ((p.0 / cell).floor() as i32, (p.1 / cell).floor() as i32);
    for oy in -1..=1 {
        for ox in -1..=1 {
            let (cx, cy) = (ix + ox, iy + oy);
            let c = ((cx as f32 + hash(cx, cy, s)) * cell, (cy as f32 + hash(cx, cy, s + 9)) * cell);
            if seg(c, a, b) < spread && hash(cx, cy, s + 3) < 0.7 && dist(p, c) < cell * 0.42 {
                return Some(if dist(p, c) < cell * 0.12 { 0xF8E070 } else { petal });
            }
        }
    }
    None
}

/// Un torii de taille `s`, pose en `base`, centre en `x`.
fn torii(p: (f32, f32), x: f32, base: f32, s: f32) -> bool {
    let post = ((p.0 - (x - s * 0.32)).abs() < s * 0.05 || (p.0 - (x + s * 0.32)).abs() < s * 0.05) && p.1 > base - s * 0.8 && p.1 < base;
    let top = (p.0 - x).abs() < s * 0.55 - (p.1 - (base - s * 0.86)).abs() * 0.4 && (p.1 - (base - s * 0.86)).abs() < s * 0.06;
    let tie = (p.0 - x).abs() < s * 0.42 && (p.1 - (base - s * 0.66)).abs() < s * 0.035;
    post || top || tie
}

/// Une pagode de `floors` etages, centree en `x`, posee en `base`.
fn pagoda(p: (f32, f32), x: f32, base: f32, s: f32, floors: i32) -> Option<C> {
    let step = s / floors as f32;
    for k in 0..floors {
        let y0 = base - step * k as f32;
        let w = s * (0.32 - 0.035 * k as f32);
        // Le toit : une aile retroussee.
        let roof_y = y0 - step * 0.78;
        let dx = (p.0 - x).abs();
        if dx < w * 1.35 && p.1 > roof_y - (w * 1.35 - dx) * 0.25 && p.1 < roof_y + step * 0.12 + (dx / w).powi(4) * -0.02 {
            return Some(0x2A2A34);
        }
        if dx < w * 0.8 && p.1 > roof_y && p.1 < y0 {
            return Some(if ((p.0 - x) / (w * 0.4)).floor() as i32 % 2 == 0 { 0xB23A2A } else { 0x8A2A20 });
        }
    }
    if (p.0 - x).abs() < s * 0.015 && p.1 < base - step * floors as f32 + step * 0.1 && p.1 > base - step * floors as f32 - s * 0.2 {
        return Some(0xC8A040);
    }
    None
}

/// Une grue en vol, ailes ouvertes, tournee vers la droite.
fn crane(p: (f32, f32), c: (f32, f32), s: f32) -> Option<C> {
    let q = ((p.0 - c.0) / s, (p.1 - c.1) / s);
    if ell(q, (0.0, 0.0), (0.38, 0.12)) || seg(q, (0.3, -0.05), (0.62, -0.25)) < 0.04 {
        return Some(if dist(q, (0.64, -0.27)) < 0.06 { 0xD03028 } else { 0xF4F0E6 });
    }
    if dist(q, (0.66, -0.26)) < 0.07 {
        return Some(0xD03028);
    }
    if seg(q, (0.66, -0.25), (0.86, -0.2)) < 0.025 {
        return Some(0x5A5040);
    }
    // Les ailes, aux plumes noires du bout.
    for side in [-1.0f32, 1.0] {
        let tip = (-0.15, side * 0.75);
        if seg(q, (0.05, 0.0), tip) < 0.13 - (q.1.abs() * 0.08) {
            return Some(if q.1.abs() > 0.5 { 0x1A1A1E } else { 0xF4F0E6 });
        }
    }
    if seg(q, (-0.35, 0.0), (-0.7, 0.12)) < 0.02 {
        return Some(0x2A2A2E);
    }
    None
}

/// Une carpe koi, nageant vers `dir` (radians), robe blanche a taches rouges (ou d'or).
fn koi(p: (f32, f32), c: (f32, f32), s: f32, dir: f32, gold: bool, seed: u32) -> Option<C> {
    let (sn, cs) = dir.sin_cos();
    let d = ((p.0 - c.0) / s, (p.1 - c.1) / s);
    let q = (d.0 * cs + d.1 * sn, -d.0 * sn + d.1 * cs);
    let tail = q.0 < -0.42 && q.0 > -0.75 && q.1.abs() < (-0.42 - q.0) * 0.9;
    let fin = ell(q, (0.05, 0.2), (0.12, 0.07)) || ell(q, (0.05, -0.2), (0.12, 0.07));
    if ell(q, (0.0, 0.0), (0.48, 0.16)) || tail || fin {
        if ell(q, (0.34, -0.06), (0.03, 0.03)) || ell(q, (0.34, 0.06), (0.03, 0.03)) {
            return Some(0x101010);
        }
        let spot = noise(q.0 * 6.0 + seed as f32, q.1 * 6.0, seed) > 0.55;
        return Some(match (spot, gold) {
            (true, false) => 0xE04020,
            (true, true) => 0x101010,
            (false, false) => 0xF6F2EA,
            (false, true) => 0xF0B030,
        });
    }
    None
}

/// Des vagues : la surface en `y0`, d'amplitude `a` ; l'ecume au bord et des lignes paralleles dessous.
fn waves(p: (f32, f32), y0: f32, a: f32, wl: f32, phase: f32, deep: C, light: C) -> Option<C> {
    let surf = y0 + a * (p.0 / wl * std::f32::consts::TAU + phase).sin() + a * 0.4 * (p.0 / wl * 2.3 * std::f32::consts::TAU + phase * 1.7).sin();
    if p.1 < surf {
        return None;
    }
    let depth = p.1 - surf;
    if depth < a * 0.25 {
        return Some(0xF4F2EA);
    }
    let line = ((depth / (a * 0.6)) * std::f32::consts::TAU).sin();
    Some(if line > 0.85 { light } else { mix(light, deep, (depth / (a * 4.0)).min(1.0) * 0.6 + 0.4) })
}

/// Une flamme qui monte de `base`, centree en `x`.
fn flame(p: (f32, f32), x: f32, base: f32, h: f32, s: u32) -> Option<C> {
    let t = (base - p.1) / h;
    if !(0.0..1.0).contains(&t) {
        return None;
    }
    let wob = (noise(p.1 * 4.0 / h, x, s) - 0.5) * h * 0.25 * t;
    let w = h * 0.28 * (1.0 - t).powf(0.7) * (t * 4.0).min(1.0);
    let dx = (p.0 - x - wob).abs();
    if dx > w {
        return None;
    }
    Some(if dx < w * 0.35 && t < 0.6 { 0xFFE890 } else if dx < w * 0.7 { 0xF89020 } else { 0xD83018 })
}

/// Un chat assis, de dos ou de face (silhouette), en `c` (pieds), de hauteur `s`.
fn cat(p: (f32, f32), c: (f32, f32), s: f32, fur: C) -> Option<C> {
    let q = ((p.0 - c.0) / s, (c.1 - p.1) / s);
    let body = ell(q, (0.0, 0.3), (0.26, 0.3));
    let head = ell(q, (0.0, 0.72), (0.2, 0.17));
    let ear = |sx: f32| {
        let e = (q.0 - sx * 0.13, q.1 - 0.84);
        e.1 > 0.0 && e.1 < 0.16 && e.0.abs() < (0.16 - e.1) * 0.5
    };
    let tail = seg(q, (0.22, 0.06), (0.42, 0.3)) < 0.04 || seg(q, (0.42, 0.3), (0.38, 0.5)) < 0.04;
    if head && (ell(q, (-0.08, 0.74), (0.035, 0.05)) || ell(q, (0.08, 0.74), (0.035, 0.05))) {
        return Some(0xE8C030);
    }
    (body || head || ear(-1.0) || ear(1.0) || tail).then_some(fur)
}

/// La monture, le filet et le sceau ; dedans, la peinture (`art` en coordonnees 0..1 dans le cadre peint, et
/// en blocs : (u, v, largeur, hauteur)).
pub fn paint(k: usize, x: f32, y: f32) -> C {
    let (w, h) = (VARIANTS[k].w as f32, VARIANTS[k].h as f32);
    let m = 0.06;
    // La soie de la monture : une couleur par peinture, un tissage fin.
    let silk = [0xB8A27A, 0x5A6A58, 0x7A5A48, 0x4A5468, 0x8A7A58, 0x6A4A5A][k % 6];
    if x < m || y < m || x > w - m || y > h - m {
        let weave = if ((x * 64.0) as i32 + (y * 64.0) as i32) % 2 == 0 { 1.04 } else { 0.95 };
        // Les jiku, les baguettes du haut et du bas, sur les rouleaux plus hauts que larges.
        if h >= w && (y < m * 0.6 || y > h - m * 0.6) {
            return shade(0x3A2418, 0.9 + hash((x * 32.0) as i32, (y * 32.0) as i32, 3) * 0.2);
        }
        return shade(silk, weave);
    }
    let edge = m + 0.015;
    if x < edge || y < edge || x > w - edge || y > h - edge {
        return 0x2A2018;
    }
    // Le sceau : un petit carre rouge en bas a droite, ses traits blancs.
    let (sx, sy) = (w - edge - 0.1, h - edge - 0.1);
    if (x - sx).abs() < 0.05 && (y - sy).abs() < 0.05 {
        let (lx, ly) = (((x - sx + 0.05) * 64.0) as i32, ((y - sy + 0.05) * 64.0) as i32);
        return if (lx == 2 || ly == 3 || (lx == 4 && ly > 2)) && (1..6).contains(&lx) && (1..6).contains(&ly) { 0xF0E0D0 } else { 0xC0281E };
    }
    let (aw, ah) = (w - 2.0 * edge, h - 2.0 * edge);
    let (px, py) = (x - edge, y - edge);
    let grain = 0.97 + hash((x * 32.0) as i32, (y * 32.0) as i32, k as u32 + 100) * 0.05;
    shade(art(k, (px, py), aw, ah), grain)
}

/// Le papier : un blanc casse jauni par le temps, qui fonce vers les bords.
fn paper(p: (f32, f32), aw: f32, ah: f32) -> C {
    let e = (p.0.min(aw - p.0).min(p.1).min(ah - p.1) * 6.0).min(1.0);
    mix(0xC8B48C, 0xEEE2C4, e * 0.7 + 0.3)
}

fn sky(p: (f32, f32), ah: f32, top: C, bottom: C) -> C {
    mix(top, bottom, p.1 / ah)
}

/// La peinture elle-meme, en blocs dans le cadre peint (`aw` sur `ah`).
fn art(k: usize, p: (f32, f32), aw: f32, ah: f32) -> C {
    use std::f32::consts::PI;
    let (u, v) = (p.0 / aw, p.1 / ah);
    let cx = aw / 2.0;
    match VARIANTS[k].name {
        // Le soleil levant sur la mer.
        "Hinode" => {
            let mut c = sky(p, ah, 0xF4D8A0, 0xF8EAD0);
            if dist(p, (cx, ah * 0.55)) < aw * 0.26 {
                c = 0xD8301E;
            }
            if let Some(w) = waves(p, ah * 0.62, ah * 0.035, aw * 0.35, 0.3, 0x1E3A6A, 0x5A8AC0) {
                c = w;
            }
            c
        }
        // La grue devant le disque rouge.
        "Tsuru" => {
            let mut c = paper(p, aw, ah);
            if dist(p, (cx, ah * 0.5)) < aw * 0.34 {
                c = 0xC8402E;
            }
            crane(p, (cx, ah * 0.5), aw * 0.55).unwrap_or(c)
        }
        // Deux koi dans l'etang.
        "Koi" => {
            let ripple = ((dist(p, (aw * 0.7, ah * 0.3)) * 14.0).sin() * 0.5 + 0.5) * 0.08;
            let c = shade(0x1E4A5A, 0.95 + ripple);
            koi(p, (aw * 0.4, ah * 0.35), aw * 0.4, 0.4, false, 3).or_else(|| koi(p, (aw * 0.6, ah * 0.7), aw * 0.35, PI + 0.3, true, 5)).unwrap_or(c)
        }
        // Le daruma, un oeil peint.
        "Daruma" => {
            let c = mix(0xE8D4A8, 0xD8BC88, v);
            let b = (cx, ah * 0.56);
            if ell(p, b, (aw * 0.34, ah * 0.38)) {
                if ell(p, (cx, ah * 0.46), (aw * 0.2, ah * 0.15)) {
                    if dist(p, (cx - aw * 0.08, ah * 0.45)) < aw * 0.05 {
                        return 0x101010;
                    }
                    if dist(p, (cx + aw * 0.08, ah * 0.45)) < aw * 0.05 && dist(p, (cx + aw * 0.08, ah * 0.45)) > aw * 0.035 {
                        return 0x101010;
                    }
                    if seg(p, (cx - aw * 0.12, ah * 0.39), (cx - aw * 0.03, ah * 0.37)) < aw * 0.012 || seg(p, (cx + aw * 0.12, ah * 0.39), (cx + aw * 0.03, ah * 0.37)) < aw * 0.012 {
                        return 0x101010;
                    }
                    return 0xF6EEDC;
                }
                if ell(p, (cx, ah * 0.75), (aw * 0.12, ah * 0.06)) {
                    return 0xE8C040;
                }
                return if u > 0.62 { 0xA82418 } else { 0xD0301E };
            }
            c
        }
        // Le masque de kitsune.
        "Kitsune" => {
            let c = mix(0x2A3A5A, 0x1A2238, v);
            let q = ((p.0 - cx) / aw, v);
            let face = ell(p, (cx, ah * 0.58), (aw * 0.3, ah * 0.3)) || (q.1 > 0.12 && q.1 < 0.42 && (q.0.abs() - 0.18).abs() < (0.42 - q.1) * 0.35);
            if face {
                if (q.1 > 0.18 && q.1 < 0.36 && (q.0.abs() - 0.18).abs() < (0.36 - q.1) * 0.18) || (q.1 > 0.5 && q.1 < 0.56 && q.0.abs() > 0.06 && q.0.abs() < 0.2 && (q.1 - 0.5) < (q.0.abs() - 0.06) * 0.6) {
                    return 0xD02818;
                }
                if dist(p, (cx, ah * 0.78)) < aw * 0.03 {
                    return 0x101010;
                }
                return 0xF8F4EC;
            }
            c
        }
        // Les feuilles d'erable qui tombent.
        "Momiji" => {
            let mut c = mix(0xF0E2C0, 0xE4CC98, v);
            for i in 0..5 {
                let (lx, ly) = (aw * (0.2 + hash(i, 0, 21) * 0.6), ah * (0.15 + 0.17 * i as f32));
                let d = ((p.0 - lx), (p.1 - ly));
                let a = d.1.atan2(d.0) + hash(i, 1, 21) * 6.0;
                let r = aw * 0.13 * (0.55 + 0.45 * (a * 5.0).cos().abs().powf(0.5));
                if (d.0 * d.0 + d.1 * d.1).sqrt() < r {
                    c = [0xD8301E, 0xE86018, 0xC02028, 0xE8A020, 0xB82818][i as usize];
                }
            }
            c
        }
        // Le rameau de prunier en fleurs.
        "Ume" => {
            let c = paper(p, aw, ah);
            blossoms(p, (aw * 0.05, ah * 0.85), (aw * 0.9, ah * 0.2), aw * 0.2, 11, 0xE0506A).unwrap_or(c)
        }
        // Le cercle d'encre, d'un seul geste.
        "Ensō" => {
            let c = paper(p, aw, ah);
            let r = dist(p, (cx, ah * 0.5));
            let a = (p.1 - ah * 0.5).atan2(p.0 - cx);
            let thick = aw * (0.05 + 0.03 * (a * 1.5).sin()) * if a > 2.6 { 0.3 } else { 1.0 };
            if (r - aw * 0.3).abs() < thick && fbm(p.0 * 20.0, p.1 * 20.0, 5) > 0.25 {
                return 0x181818;
            }
            c
        }
        // La grande houle sous le ciel pale.
        "Nami" => {
            let c = sky(p, ah, 0xE8DCB8, 0xD8C8A0);
            waves(p, ah * 0.45, ah * 0.12, aw * 0.45, 0.0, 0x14305A, 0x4A7AB0).unwrap_or(c)
        }
        // Le pont rouge sur la riviere.
        "Hashi" => {
            let mut c = sky(p, ah, 0xD8E0D0, 0xC8D0B8);
            if mount(p, (aw * 0.25, ah * 0.2), aw * 0.4, ah * 0.6, 4) {
                c = 0x8AA088;
            }
            if p.1 > ah * 0.6 {
                c = mix(0x5A8AA0, 0x3A6A88, (p.1 - ah * 0.6) / (ah * 0.4));
            }
            let arch = ah * 0.55 - (aw * 0.3).powi(2) * 0.0 - ((1.0 - ((p.0 - cx) / (aw * 0.35)).powi(2)).max(0.0)).sqrt() * ah * 0.2;
            if (p.0 - cx).abs() < aw * 0.38 && (p.1 - arch).abs() < ah * 0.035 {
                c = 0xC0301E;
            }
            if (p.0 - cx).abs() < aw * 0.36 && (p.1 - (arch - ah * 0.1)).abs() < ah * 0.015 {
                c = 0xC0301E;
            }
            if (p.0 - cx).abs() < aw * 0.36 && p.1 > arch - ah * 0.1 && p.1 < arch && ((p.0 - cx) / (aw * 0.06)).fract().abs() < 0.15 {
                c = 0xA02818;
            }
            c
        }
        // Le bateau a voile au soleil couchant.
        "Fune" => {
            let mut c = sky(p, ah, 0xE89858, 0xF4D090);
            if dist(p, (aw * 0.7, ah * 0.5)) < ah * 0.18 {
                c = 0xF8E8B0;
            }
            if p.1 > ah * 0.6 {
                c = if ((p.1 * 30.0 + (p.0 * 3.0).sin()) as i32) % 3 == 0 { 0xE8A060 } else { 0x4A3A5A };
            }
            let hull = p.1 > ah * 0.55 && p.1 < ah * 0.63 && (p.0 - aw * 0.32).abs() < aw * 0.12 - (p.1 - ah * 0.55) * 0.8;
            let sail = p.1 > ah * 0.2 && p.1 < ah * 0.53 && (p.0 - aw * 0.32).abs() < aw * 0.07;
            if hull || (sail && ((p.1 * 40.0) as i32 % 5 != 0)) {
                c = if hull { 0x2A1E1A } else { 0xE8DCC0 };
            }
            c
        }
        // Le soleil qui se couche derriere les monts.
        "Yūhi" => {
            let mut c = sky(p, ah, 0xD85030, 0xF8C060);
            if dist(p, (aw * 0.6, ah * 0.55)) < ah * 0.22 {
                c = 0xFCE8A0;
            }
            if mount(p, (aw * 0.3, ah * 0.35), aw * 0.35, ah, 2) {
                c = 0x5A3048;
            }
            if mount(p, (aw * 0.78, ah * 0.5), aw * 0.3, ah, 6) {
                c = 0x3A2038;
            }
            c
        }
        // Les rizieres en terrasses, et les paysans.
        "Tanbo" => {
            let mut c = sky(p, ah, 0xC8D8E0, 0xE0E8D8);
            if p.1 > ah * 0.35 {
                let band = ((p.1 - ah * 0.35) / (ah * 0.13) + (p.0 / aw * PI).sin() * 0.4).floor() as i32;
                c = if band % 2 == 0 { 0x7AA848 } else { 0x9AC060 };
                if (((p.1 - ah * 0.35) / (ah * 0.13) + (p.0 / aw * PI).sin() * 0.4).fract()) < 0.08 {
                    c = 0x6A8AA8;
                }
            }
            for i in 0..3 {
                let fx = aw * (0.25 + 0.25 * i as f32);
                let fy = ah * (0.62 + 0.1 * (i % 2) as f32);
                let hat = p.1 < fy && p.1 > fy - ah * 0.06 && (p.0 - fx).abs() < (p.1 - (fy - ah * 0.06)) * 1.8;
                if hat {
                    c = 0xE0C880;
                } else if (p.0 - fx).abs() < aw * 0.012 && p.1 > fy && p.1 < fy + ah * 0.12 {
                    c = 0x3A4A6A;
                }
            }
            c
        }
        // Les bambous dans le brouillard.
        "Take" => {
            let mut c = mix(0xE8ECDC, 0xC8D4B8, v);
            for (i, (bx, wdt, tone)) in [(0.25, 0.06, 0.7), (0.55, 0.08, 1.0), (0.8, 0.05, 0.55)].iter().enumerate() {
                let x0 = aw * bx + (p.1 * 0.3).sin() * 0.01;
                if (p.0 - x0).abs() < aw * wdt {
                    let node = ((p.1 + i as f32 * 0.3) / (ah * 0.14)).fract() < 0.05;
                    c = mix(0xE8ECDC, if node { 0x2A4A1A } else { 0x4A7A30 }, *tone);
                }
                // Les feuilles, en lames.
                for j in 0..3 {
                    let ly = ah * (0.15 + 0.3 * j as f32 + 0.07 * i as f32);
                    if seg(p, (x0, ly), (x0 + aw * 0.25 * if j % 2 == 0 { 1.0 } else { -1.0 }, ly + ah * 0.05)) < aw * 0.025 {
                        c = mix(0xE8ECDC, 0x3A6A28, *tone);
                    }
                }
            }
            c
        }
        // Le voyageur au chapeau de paille sur le chemin de montagne.
        "Tabibito" => {
            let mut c = mix(0xD8DCD0, 0xE8E0C8, v);
            if mount(p, (aw * 0.7, ah * 0.15), aw * 0.6, ah * 0.6, 8) {
                c = 0x9AA8A0;
            }
            if p.1 > ah * 0.6 {
                c = 0xB8A878;
            }
            if seg(p, (aw * 0.3, ah), (aw * 0.6, ah * 0.6)) < aw * 0.08 {
                c = 0xD8C898;
            }
            let (fx, fy) = (aw * 0.48, ah * 0.72);
            if p.1 < fy - ah * 0.08 && p.1 > fy - ah * 0.12 && (p.0 - fx).abs() < aw * 0.16 - (fy - ah * 0.08 - p.1) * 2.0 {
                c = 0xD8B860;
            } else if (p.0 - fx).abs() < aw * 0.07 && p.1 > fy - ah * 0.08 && p.1 < fy + ah * 0.06 {
                c = 0x3A4A7A;
            } else if seg(p, (fx + aw * 0.08, fy - ah * 0.06), (fx + aw * 0.12, fy + ah * 0.1)) < aw * 0.015 {
                c = 0x5A3A20;
            }
            c
        }
        // La cascade entre les rochers.
        "Taki" => {
            let mut c = mix(0xD8E0D8, 0xC0CCC4, v);
            let fall = (p.0 - cx).abs() < aw * (0.15 + v * 0.05);
            if !fall && fbm(p.0 * 3.0, p.1 * 3.0, 31) > 0.35 + (p.0 - cx).abs() / aw * 0.1 {
                c = shade(0x4A5048, 0.8 + fbm(p.0 * 8.0, p.1 * 8.0, 32) * 0.5);
            }
            if fall {
                c = if ((p.0 * 40.0 + (p.1 * 3.0).sin() * 2.0) as i32) % 3 == 0 { 0xF8FCFF } else { 0xB8D8E8 };
            }
            if p.1 > ah * 0.85 {
                c = if fbm(p.0 * 10.0, p.1 * 10.0, 33) > 0.5 { 0xF4F8F8 } else { 0x7AA0B8 };
            }
            if let Some(t) = pine(p, aw * 0.15, ah * 0.4, aw * 0.4) {
                c = t;
            }
            c
        }
        // Le mont Fuji, sa neige, les nuages en bandes.
        "Fuji" => {
            let mut c = sky(p, ah, 0x6A9AC8, 0xE8E0C8);
            if mount(p, (cx, ah * 0.22), aw * 0.55, ah * 0.85, 12) {
                let snow = p.1 < ah * 0.36 + (p.0 * 25.0).sin() * 0.03;
                c = if snow { 0xF8F8F4 } else { mix(0x3A5A8A, 0x2A3A5A, (p.0 - cx).abs() / aw * 2.0) };
            }
            for band in [0.55, 0.7] {
                if (p.1 - ah * band - (p.0 * 4.0).sin() * 0.03).abs() < ah * 0.03 && (p.0 / aw + band * 3.0).fract() < 0.7 {
                    c = 0xF0E8D8;
                }
            }
            if p.1 > ah * 0.85 {
                c = 0x3A6A4A;
            }
            c
        }
        // Le cerisier en fleurs.
        "Sakura" => {
            let c = mix(0xE8E0F0, 0xF4ECE0, v);
            let trunk = seg(p, (aw * 0.3, ah), (aw * 0.4, ah * 0.45)) < aw * 0.05;
            if trunk {
                return 0x3A2418;
            }
            blossoms(p, (aw * 0.4, ah * 0.45), (aw * 0.85, ah * 0.15), aw * 0.35, 13, 0xF0A0B8)
                .or_else(|| blossoms(p, (aw * 0.38, ah * 0.5), (aw * 0.08, ah * 0.2), aw * 0.28, 14, 0xF4B8C8))
                .or_else(|| (p.1 > ah * 0.9).then_some(0x7AA060))
                .unwrap_or(c)
        }
        // La lanterne de pierre au jardin, la nuit.
        "Tōrō" => {
            let mut c = mix(0x1A2440, 0x2A3A4A, v);
            if dist(p, (aw * 0.8, ah * 0.18)) < aw * 0.1 {
                c = 0xF0E8C0;
            }
            let stone = 0x8A8A80;
            let q = ((p.0 - cx).abs(), p.1);
            if (q.1 > ah * 0.25 && q.1 < ah * 0.33 && q.0 < aw * 0.3 - (q.1 - ah * 0.25) * 0.0 - (ah * 0.33 - q.1) * 1.4) || (q.1 > ah * 0.18 && q.1 < ah * 0.25 && q.0 < aw * 0.05) {
                c = stone;
            }
            if q.1 > ah * 0.33 && q.1 < ah * 0.5 && q.0 < aw * 0.14 {
                c = if q.0 < aw * 0.08 && q.1 > ah * 0.36 && q.1 < ah * 0.47 { 0xF8C850 } else { stone };
            }
            if q.1 > ah * 0.5 && q.1 < ah * 0.55 && q.0 < aw * 0.18 {
                c = stone;
            }
            if q.1 > ah * 0.55 && q.1 < ah * 0.82 && q.0 < aw * 0.06 {
                c = shade(stone, 0.85);
            }
            if q.1 > ah * 0.82 {
                c = if q.0 < aw * 0.15 { stone } else { 0x2A4030 };
            }
            // La lueur autour de la flamme.
            let g = (1.0 - dist(p, (cx, ah * 0.42)) / (aw * 0.35)).max(0.0);
            mix(c, 0xF8D070, g * g * 0.5)
        }
        // Le chat sur le rebord, la lune derriere.
        "Neko" => {
            let mut c = mix(0x2A2A4A, 0x4A3A5A, v);
            if dist(p, (cx, ah * 0.4)) < aw * 0.3 {
                c = 0xF4E8C0;
            }
            if p.1 > ah * 0.8 {
                c = 0x3A2A20;
            }
            cat(p, (cx, ah * 0.8), ah * 0.5, 0x181418).unwrap_or(c)
        }
        // Le tigre dans les bambous.
        "Tora" => {
            let mut c = mix(0xE0DCC0, 0xC8C4A0, v);
            for bx in [0.12, 0.88] {
                if (p.0 - aw * bx).abs() < aw * 0.04 {
                    c = if ((p.1 / (ah * 0.2)).fract()) < 0.05 { 0x2A4A1A } else { 0x5A8A3A };
                }
            }
            let body = ell(p, (cx, ah * 0.6), (aw * 0.32, ah * 0.16));
            let head = ell(p, (aw * 0.72, ah * 0.48), (aw * 0.14, ah * 0.13));
            let legs = [0.3, 0.42, 0.6, 0.72].iter().any(|lx| (p.0 - aw * lx).abs() < aw * 0.035 && p.1 > ah * 0.6 && p.1 < ah * 0.86);
            let tail = seg(p, (aw * 0.2, ah * 0.58), (aw * 0.08, ah * 0.4)) < aw * 0.025;
            if body || head || legs || tail {
                let stripe = ((p.0 * 9.0 + (p.1 * 7.0).sin() * 0.8).sin()) > 0.55;
                if head && (dist(p, (aw * 0.68, ah * 0.45)) < aw * 0.02 || dist(p, (aw * 0.78, ah * 0.45)) < aw * 0.02) {
                    return 0x101010;
                }
                c = if stripe { 0x1A1410 } else if head && p.1 > ah * 0.52 { 0xF4ECDC } else { 0xE08A28 };
            }
            c
        }
        // Le maquillage d'un acteur de kabuki.
        "Kumadori" => {
            let c = 0x1A1A1A;
            if !ell(p, (cx, ah * 0.52), (aw * 0.33, ah * 0.42)) {
                return if v < 0.2 { 0x2A2A3A } else { c };
            }
            let q = (p.0 - cx, p.1);
            let red = seg((q.0.abs(), q.1), (aw * 0.08, ah * 0.34), (aw * 0.3, ah * 0.2)) < aw * 0.03 || seg((q.0.abs(), q.1), (aw * 0.06, ah * 0.6), (aw * 0.28, ah * 0.7)) < aw * 0.025 || ell(p, (cx, ah * 0.74), (aw * 0.1, ah * 0.03));
            let eye = ell((q.0.abs(), q.1), (aw * 0.12, ah * 0.44), (aw * 0.07, ah * 0.025));
            let brow = seg((q.0.abs(), q.1), (aw * 0.05, ah * 0.38), (aw * 0.2, ah * 0.33)) < aw * 0.02;
            if eye || brow {
                return 0x101010;
            }
            if red {
                return 0xC81E18;
            }
            0xF8F4F0
        }
        // Le chateau blanc sur ses murs de pierre.
        "Shiro" => {
            let mut c = sky(p, ah, 0x8AB0D0, 0xE0E8E8);
            if p.1 > ah * 0.65 {
                let row = (p.1 / (ah * 0.05)) as i32;
                let col = ((p.0 + row as f32 * 0.07) / (aw * 0.1)) as i32;
                c = shade(0x8A8478, 0.85 + hash(col, row, 41) * 0.3);
                if (p.0 - cx).abs() > aw * 0.42 - (p.1 - ah * 0.65) * 0.4 {
                    c = 0x6A9A5A;
                }
            }
            for (k2, (y0, half)) in [(0.65, 0.3), (0.47, 0.22), (0.31, 0.14)].iter().enumerate() {
                let y0 = ah * y0;
                let half = aw * half;
                if (p.0 - cx).abs() < half && p.1 < y0 && p.1 > y0 - ah * 0.1 {
                    c = if ((p.0 - cx) / (half * 0.25)).floor() as i32 % 2 == 0 && p.1 > y0 - ah * 0.07 && p.1 < y0 - ah * 0.03 { 0x2A2A2A } else { 0xF4F2EA };
                }
                let roof_y = y0 - ah * 0.1;
                let dx = (p.0 - cx).abs();
                if dx < half * 1.25 && p.1 < roof_y + ah * 0.02 && p.1 > roof_y - ah * 0.06 + dx / half * ah * 0.04 - (k2 as f32) * 0.0 {
                    c = 0x3A4A58;
                }
            }
            if (p.0 - cx).abs() < aw * 0.04 && p.1 > ah * 0.13 && p.1 < ah * 0.17 {
                c = 0xD8A830;
            }
            c
        }
        // La lune d'automne et les herbes de pampa.
        "Tsukimi" => {
            let mut c = mix(0x14183A, 0x2A2A4A, v);
            if dist(p, (aw * 0.62, ah * 0.35)) < aw * 0.22 {
                c = 0xF4ECC8;
            }
            for i in 0..9 {
                let bx = aw * (0.05 + 0.11 * i as f32);
                let top = (bx + aw * (hash(i, 2, 51) - 0.5) * 0.4, ah * (0.35 + hash(i, 3, 51) * 0.2));
                if seg(p, (bx, ah), top) < aw * 0.008 {
                    c = 0x6A6A48;
                }
                if dist(p, top) < aw * 0.06 && fbm(p.0 * 30.0, p.1 * 30.0, i as u32) > 0.45 {
                    c = 0xD8C8A0;
                }
            }
            c
        }
        // Les quatre elements (godai) : la terre, le vent, l'eau, le feu.
        "Chi" => {
            let mut c = mix(0xB89868, 0x7A5A38, v);
            for (i, (sx, sy, r)) in [(0.3, 0.75, 0.2), (0.65, 0.7, 0.25), (0.5, 0.45, 0.15)].iter().enumerate() {
                if ell(p, (aw * sx, ah * sy), (aw * r, ah * r * 0.7)) {
                    c = shade(0x6A6458, 0.8 + fbm(p.0 * 6.0, p.1 * 6.0, i as u32 + 60) * 0.5);
                }
            }
            c
        }
        "Kaze" => {
            let c = mix(0xE8F0E8, 0xC8DCD8, v);
            for i in 0..4 {
                let (sx, sy) = (aw * (0.25 + 0.2 * (i % 2) as f32), ah * (0.2 + 0.2 * i as f32));
                let d = dist(p, (sx, sy));
                let a = (p.1 - sy).atan2(p.0 - sx);
                let spiral = (d / (aw * 0.05) - a / PI).rem_euclid(2.0);
                if d < aw * 0.2 && spiral < 0.35 {
                    return 0x4A8A90;
                }
                if (p.1 - sy - ah * 0.1).abs() < ah * 0.012 && p.0 > sx && p.0 < sx + aw * 0.5 {
                    return 0x6AAAB0;
                }
            }
            c
        }
        "Mizu" => {
            let c = mix(0x2A5A8A, 0x143058, v);
            let r = dist(p, (cx, ah * 0.5));
            if ((r / (aw * 0.06)).fract() < 0.18) && r < aw * 0.45 {
                return 0x8AC0E0;
            }
            if dist(p, (cx, ah * 0.5)) < aw * 0.04 {
                return 0xE8F4FF;
            }
            c
        }
        "Hi" => {
            let c = mix(0x2A0A0A, 0x501810, v);
            flame(p, cx, ah * 0.95, ah * 0.85, 71).or_else(|| flame(p, cx - aw * 0.25, ah * 0.95, ah * 0.5, 72)).or_else(|| flame(p, cx + aw * 0.25, ah * 0.95, ah * 0.55, 73)).unwrap_or(c)
        }
        // La grande vague, ses griffes d'ecume, la petite montagne au loin.
        "Ōnami" => {
            let mut c = mix(0xD8CCA8, 0xE8DCC0, v);
            if mount(p, (aw * 0.6, ah * 0.62), aw * 0.08, ah * 0.75, 81) {
                c = if p.1 < ah * 0.66 { 0xF8F8F4 } else { 0x2A4A7A };
            }
            // La vague : une crete qui monte a gauche et retombe en griffes.
            let crest = ah * (0.85 - 0.65 * (-(p.0 / aw - 0.35).powi(2) * 9.0).exp());
            if p.1 > crest {
                let depth = p.1 - crest;
                c = if depth < ah * 0.04 { 0xF4F2EA } else if ((depth / (ah * 0.05)) * PI).sin() > 0.8 { 0x6A9ACA } else { 0x14306A };
            }
            let curl = dist(p, (aw * 0.42, ah * 0.28));
            if curl < ah * 0.13 && curl > ah * 0.07 && p.0 > aw * 0.36 {
                c = if (curl - ah * 0.07) < ah * 0.02 { 0x14306A } else { 0xF4F2EA };
            }
            if p.1 > crest - ah * 0.05 && p.1 < crest && (p.0 * 30.0).sin() > 0.3 && p.0 > aw * 0.38 && p.0 < aw * 0.6 {
                c = 0xF4F2EA;
            }
            // Les barques dans le creux.
            for bx in [0.65, 0.82] {
                if (p.0 - aw * bx).abs() < aw * 0.06 && (p.1 - ah * 0.86).abs() < ah * 0.02 {
                    c = 0xD8C8A0;
                }
            }
            c
        }
        // La route du Tokaido : les pins, le relais, les voyageurs, le mont.
        "Kaidō" => {
            let mut c = sky(p, ah, 0x9AB8D0, 0xE8E0C8);
            if mount(p, (aw * 0.75, ah * 0.15), aw * 0.25, ah * 0.6, 91) {
                c = if p.1 < ah * 0.25 { 0xF8F8F4 } else { 0x5A7A9A };
            }
            if p.1 > ah * 0.6 {
                c = 0x8AA060;
            }
            if (p.1 - ah * 0.75 - (p.0 / aw * PI * 2.0).sin() * ah * 0.04).abs() < ah * 0.06 {
                c = 0xD8C898;
            }
            for i in 0..6 {
                if let Some(t) = pine(p, aw * (0.06 + 0.17 * i as f32), ah * 0.68, ah * 0.5) {
                    c = t;
                }
            }
            for i in 0..4 {
                let fx = aw * (0.2 + 0.18 * i as f32);
                let fy = ah * 0.76 + (fx / aw * PI * 2.0).sin() * ah * 0.04;
                if ell(p, (fx, fy - ah * 0.06), (aw * 0.02, ah * 0.025)) {
                    c = 0xD8B860;
                } else if (p.0 - fx).abs() < aw * 0.01 && p.1 > fy - ah * 0.05 && p.1 < fy + ah * 0.03 {
                    c = [0x3A4A7A, 0x7A3A2A, 0x2A2A2A, 0x5A6A3A][i as usize];
                }
            }
            c
        }
        // La fete : les lanternes rouges et les feux d'artifice.
        "Matsuri" => {
            let mut c = mix(0x10142A, 0x2A1A3A, v);
            for (i, (fx, fy, col)) in [(0.2, 0.25, 0xF8D050), (0.5, 0.15, 0xF06080), (0.8, 0.3, 0x80E0F0)].iter().enumerate() {
                let d = dist(p, (aw * fx, ah * fy));
                let a = (p.1 - ah * fy).atan2(p.0 - aw * fx);
                if d < ah * 0.2 && ((a * 12.0 / PI).fract() < 0.25) && hash((a * 12.0 / PI) as i32, i as i32, 101) > 0.2 && d > ah * 0.03 {
                    c = mix(c, *col, 1.0 - d / (ah * 0.25));
                }
            }
            if (p.1 - (ah * 0.55 + ((p.0 / aw) * PI * 4.0).cos().abs() * ah * -0.05)).abs() < ah * 0.006 {
                c = 0x2A1A10;
            }
            for i in 0..9 {
                let lx = aw * (0.06 + 0.11 * i as f32);
                let ly = ah * 0.62 - ((lx / aw) * PI * 4.0).cos().abs() * ah * 0.05;
                if ell(p, (lx, ly), (aw * 0.035, ah * 0.07)) {
                    let rib = ((p.1 - ly) / (ah * 0.025)).fract() < 0.2;
                    c = if rib { 0x8A1810 } else { 0xE83820 };
                }
            }
            if p.1 > ah * 0.85 {
                c = 0x1A1010;
            }
            c
        }
        // Les monts dans la brume, au lavis.
        "Kiri" => {
            let mut c = mix(0xF0ECE0, 0xE0DCD0, v);
            for (i, (tx, ty, half, tone)) in [(0.2, 0.2, 0.35, 0.35), (0.55, 0.3, 0.3, 0.55), (0.85, 0.15, 0.3, 0.45), (0.4, 0.55, 0.4, 0.8)].iter().enumerate() {
                if mount(p, (aw * tx, ah * ty), aw * half, ah * 1.2, i as u32 + 110) {
                    let mist = ((p.1 - ah * (ty + 0.25)) / (ah * 0.2)).clamp(0.0, 1.0);
                    c = mix(0x2A2A2A, 0xF0ECE0, 1.0 - tone + mist * tone * 0.9);
                }
            }
            if let Some(t) = pine(p, aw * 0.12, ah * 0.95, ah * 0.4) {
                c = mix(t, 0x1A1A1A, 0.5);
            }
            c
        }
        // La riviere sinueuse et ses ponts.
        "Kawa" => {
            let mut c = mix(0x9AB880, 0x7AA060, v);
            let river = ah * (0.5 + 0.2 * (p.0 / aw * PI * 2.0).sin());
            if (p.1 - river).abs() < ah * 0.1 {
                c = if ((p.0 * 12.0 + p.1 * 30.0) as i32) % 4 == 0 { 0x8AC0E0 } else { 0x3A7AA8 };
            }
            for bx in [0.25, 0.75] {
                let by = ah * (0.5 + 0.2 * (bx * PI * 2.0).sin());
                if (p.0 - aw * bx).abs() < aw * 0.05 && (p.1 - by).abs() < ah * 0.14 {
                    c = if (p.0 - aw * bx).abs() > aw * 0.035 { 0xA02818 } else { 0xC8A070 };
                }
            }
            if p.1 < ah * 0.15 {
                c = 0xD8E4E8;
            }
            for i in 0..5 {
                if let Some(t) = pine(p, aw * (0.1 + 0.2 * i as f32), ah * (0.3 + 0.05 * (i % 2) as f32), ah * 0.25) {
                    c = t;
                }
            }
            c
        }
        // Le gashadokuro, le squelette geant, penche sur le mur.
        "Gashadokuro" => {
            let mut c = mix(0x2A2838, 0x4A3A48, v);
            if p.1 > ah * 0.8 {
                c = 0x2A2018;
            }
            let bone = 0xE8E2D0;
            let skull = ell(p, (aw * 0.62, ah * 0.32), (aw * 0.17, ah * 0.22));
            if skull {
                if ell(p, (aw * 0.56, ah * 0.3), (aw * 0.04, ah * 0.06)) || ell(p, (aw * 0.68, ah * 0.3), (aw * 0.04, ah * 0.06)) {
                    return 0x101010;
                }
                if p.1 > ah * 0.44 && ((p.0 * 40.0) as i32) % 3 == 0 {
                    return 0x3A3430;
                }
                return bone;
            }
            for i in 0..5 {
                let ry = ah * (0.6 + 0.05 * i as f32);
                if seg(p, (aw * 0.3, ry), (aw * 0.5, ry - ah * 0.05)) < ah * 0.012 {
                    c = bone;
                }
            }
            if seg(p, (aw * 0.4, ah * 0.85), (aw * 0.55, ah * 0.5)) < ah * 0.02 {
                c = bone;
            }
            if seg(p, (aw * 0.78, ah * 0.45), (aw * 0.92, ah * 0.7)) < ah * 0.02 || seg(p, (aw * 0.92, ah * 0.7), (aw * 0.82, ah * 0.85)) < ah * 0.018 {
                c = bone;
            }
            for f in 0..4 {
                if seg(p, (aw * 0.82, ah * 0.85), (aw * (0.76 + 0.04 * f as f32), ah * 0.93)) < ah * 0.008 {
                    c = bone;
                }
            }
            // Le petit samourai qui recule.
            let (sx, sy) = (aw * 0.15, ah * 0.8);
            if ell(p, (sx, sy - ah * 0.12), (aw * 0.025, ah * 0.035)) || ((p.0 - sx).abs() < aw * 0.025 && p.1 > sy - ah * 0.09 && p.1 < sy) {
                c = 0x8A2A20;
            }
            if seg(p, (sx + aw * 0.02, sy - ah * 0.06), (sx + aw * 0.1, sy - ah * 0.16)) < ah * 0.006 {
                c = 0xD8D8E0;
            }
            c
        }
        // Le Ryujin dans les nuages au-dessus de la mer.
        "Ryūjin" => {
            let mut c = mix(0x1A2A3A, 0x3A4A5A, v);
            if fbm(p.0 * 2.0, p.1 * 3.0, 121) > 0.58 && p.1 < ah * 0.6 {
                c = 0x8A90A0;
            }
            if let Some(w) = waves(p, ah * 0.8, ah * 0.04, aw * 0.2, 1.0, 0x0A1A3A, 0x4A6A9A) {
                c = w;
            }
            // Le corps : une longue ondulation d'ecailles.
            let spine = ah * (0.45 + 0.15 * (p.0 / aw * PI * 3.0).sin());
            if (p.1 - spine).abs() < ah * 0.06 && p.0 > aw * 0.1 && p.0 < aw * 0.75 {
                let scale = ((p.0 * 20.0).sin() * (p.1 * 20.0).sin()) > 0.2;
                c = if (p.1 - spine) > ah * 0.03 { 0xE8C860 } else if scale { 0x2A7A5A } else { 0x40A070 };
            }
            let head = (aw * 0.8, ah * (0.45 + 0.15 * (0.8 * PI * 3.0).sin()) - ah * 0.03);
            if ell(p, head, (aw * 0.08, ah * 0.09)) {
                c = if dist(p, (head.0 + aw * 0.02, head.1 - ah * 0.03)) < ah * 0.02 { 0xF8D040 } else { 0x40A070 };
            }
            if seg(p, (head.0 + aw * 0.06, head.1), (head.0 + aw * 0.16, head.1 + ah * 0.08)) < ah * 0.006 || seg(p, (head.0 - aw * 0.02, head.1 - ah * 0.08), (head.0 - aw * 0.06, head.1 - ah * 0.2)) < ah * 0.01 {
                c = 0xE8DCC0;
            }
            if dist(p, (aw * 0.9, ah * 0.6)) < ah * 0.05 {
                c = 0xF8F4E0;
            }
            c
        }
        // Le phenix (hōō) aux plumes de feu.
        "Hōō" => {
            let mut c = mix(0xE8C878, 0xD8A858, v);
            if dist(p, (cx, ah * 0.4)) < aw * 0.35 {
                c = 0xF0D890;
            }
            for i in 0..7 {
                let a = -PI * 0.9 + i as f32 * 0.3;
                let tip = (cx + a.cos() * aw * 0.45, ah * 0.45 + a.sin() * ah * 0.4);
                if seg(p, (cx, ah * 0.5), tip) < aw * 0.035 {
                    c = [0xC82818, 0xE85018, 0x2A7A6A, 0xE8A020, 0x3A5AA8, 0xC82818, 0xE85018][i as usize];
                }
            }
            for i in 0..3 {
                let tip = (cx + (i as f32 - 1.0) * aw * 0.15, ah * 0.95);
                if seg(p, (cx, ah * 0.55), tip) < aw * 0.02 + (p.1 - ah * 0.55).max(0.0) * 0.03 {
                    c = [0x3A5AA8, 0xC82818, 0x2A7A6A][i];
                }
            }
            if ell(p, (cx, ah * 0.52), (aw * 0.08, ah * 0.12)) {
                c = 0xE8A020;
            }
            if dist(p, (cx + aw * 0.04, ah * 0.36)) < aw * 0.05 {
                c = if dist(p, (cx + aw * 0.05, ah * 0.35)) < aw * 0.012 { 0x101010 } else { 0xC82818 };
            }
            c
        }
        // La pagode a cinq etages sous les erables.
        "Gojūnotō" => {
            let mut c = sky(p, ah, 0xA8C8E0, 0xF0E8D0);
            if p.1 > ah * 0.85 {
                c = 0x6A8A4A;
            }
            if let Some(t) = pagoda(p, cx, ah * 0.86, ah * 0.72, 5) {
                c = t;
            }
            for (tx, ty) in [(0.12, 0.55), (0.88, 0.6), (0.2, 0.75)] {
                if ell(p, (aw * tx, ah * ty), (aw * 0.15, ah * 0.12)) && fbm(p.0 * 8.0, p.1 * 8.0, 131) > 0.35 {
                    c = if fbm(p.0 * 12.0, p.1 * 12.0, 132) > 0.5 { 0xD83018 } else { 0xE86A20 };
                }
            }
            c
        }
        // Raijin, le tonnerre : les tambours dans les nuages noirs et les eclairs.
        "Raijin" => {
            let mut c = mix(0x1A1A2A, 0x3A3A4A, v);
            if fbm(p.0 * 1.5, p.1 * 2.0, 141) > 0.5 {
                c = 0x5A5A6A;
            }
            // L'eclair : une ligne brisee.
            let pts = [(0.55, 0.3), (0.45, 0.5), (0.58, 0.55), (0.42, 0.95)];
            for w2 in pts.windows(2) {
                if seg(p, (aw * w2[0].0, ah * w2[0].1), (aw * w2[1].0, ah * w2[1].1)) < aw * 0.012 {
                    c = 0xF8F4C0;
                }
            }
            // La couronne de tambours.
            for i in 0..8 {
                let a = i as f32 / 8.0 * PI * 2.0;
                let d = (cx + a.cos() * aw * 0.3, ah * 0.3 + a.sin() * ah * 0.2);
                if dist(p, d) < aw * 0.05 {
                    c = if dist(p, d) < aw * 0.03 { 0xE8D8A8 } else { 0xA02818 };
                }
            }
            if seg(p, (cx - aw * 0.3, ah * 0.3), (cx + aw * 0.3, ah * 0.3)).min(seg(p, (cx, ah * 0.1), (cx, ah * 0.5))) < aw * 0.004 {
                c = 0xA02818;
            }
            c
        }
        // Les etoiles et la voie lactee au-dessus du sanctuaire.
        "Hoshi" => {
            let mut c = mix(0x080A20, 0x1A1A40, v);
            let band = (p.1 - (ah * 0.8 - p.0 * 0.6)).abs();
            if band < ah * 0.12 {
                c = mix(c, 0x6A6AA0, (1.0 - band / (ah * 0.12)) * fbm(p.0 * 6.0, p.1 * 6.0, 151));
            }
            let (ix, iy) = ((p.0 * 16.0) as i32, (p.1 * 16.0) as i32);
            if hash(ix, iy, 152) > 0.94 && dist(p, ((ix as f32 + 0.5) / 16.0, (iy as f32 + 0.5) / 16.0)) < 0.02 {
                c = 0xF8F4E0;
            }
            if dist(p, (aw * 0.2, ah * 0.2)) < aw * 0.06 {
                c = 0xF8F0C8;
            }
            if p.1 > ah * 0.85 {
                c = 0x0A0A10;
            }
            if torii(p, cx, ah * 0.86, ah * 0.3) {
                c = 0x1A1010;
            }
            c
        }
        // Le jardin sec : le sable ratisse et ses pierres.
        "Karesansui" => {
            let mut c = 0xE8E0CC;
            let stones = [(0.3, 0.35, 0.1), (0.7, 0.6, 0.13), (0.55, 0.25, 0.06)];
            let mut near = f32::MAX;
            for (sx, sy, r) in stones {
                let d = dist(p, (aw * sx, ah * sy)) - aw * r;
                near = near.min(d);
                if d < 0.0 {
                    return shade(0x5A5850, 0.8 + fbm(p.0 * 10.0, p.1 * 10.0, 161) * 0.5);
                }
            }
            let rake = if near < aw * 0.12 { near / (aw * 0.025) } else { p.1 / (ah * 0.025) };
            if rake.fract() < 0.25 {
                c = 0xC8C0A8;
            }
            if near < aw * 0.015 {
                c = 0x5A7A3A;
            }
            c
        }
        // L'ikebana dans son vase.
        "Ikebana" => {
            let mut c = mix(0xE8E0D0, 0xD8CCB8, v);
            if p.1 > ah * 0.75 {
                c = 0x6A5040;
            }
            if ell(p, (cx, ah * 0.72), (aw * 0.12, ah * 0.1)) {
                c = 0x2A4A6A;
            }
            for (i, (tx, ty)) in [(0.25, 0.15), (0.6, 0.25), (0.8, 0.45)].iter().enumerate() {
                if seg(p, (cx, ah * 0.65), (aw * tx, ah * ty)) < aw * 0.012 {
                    c = 0x3A5A2A;
                }
                if dist(p, (aw * tx, ah * ty)) < aw * 0.06 {
                    c = [0xE83850, 0xF8F0F0, 0xE8A020][i];
                }
            }
            c
        }
        // Les lucioles au bord du ruisseau, la nuit.
        "Hotaru" => {
            let mut c = mix(0x0A1420, 0x1A2A2A, v);
            if (p.1 - ah * 0.7 - (p.0 * 3.0).sin() * 0.05).abs() < ah * 0.06 {
                c = 0x1A3A4A;
            }
            for i in 0..14 {
                let f = (aw * hash(i, 0, 171), ah * (0.15 + hash(i, 1, 171) * 0.7));
                let d = dist(p, f);
                if d < aw * 0.06 {
                    c = mix(c, 0xD8F870, (1.0 - d / (aw * 0.06)).powi(2));
                }
            }
            for i in 0..8 {
                let bx = aw * (0.05 + 0.12 * i as f32);
                if seg(p, (bx, ah), (bx + aw * 0.05, ah * (0.55 + hash(i, 4, 171) * 0.2))) < aw * 0.008 {
                    c = 0x1A2A1A;
                }
            }
            c
        }
        // L'ours dans la foret.
        "Kuma" => {
            let mut c = mix(0xC8D8B8, 0x8AA878, v);
            for i in 0..4 {
                if (p.0 - aw * (0.1 + 0.27 * i as f32)).abs() < aw * 0.04 {
                    c = 0x5A4030;
                }
            }
            let fur = 0x2A1E18;
            if ell(p, (cx, ah * 0.65), (aw * 0.3, ah * 0.18)) || ell(p, (aw * 0.72, ah * 0.5), (aw * 0.12, ah * 0.11)) || dist(p, (aw * 0.66, ah * 0.4)) < aw * 0.04 || dist(p, (aw * 0.78, ah * 0.4)) < aw * 0.04 {
                c = fur;
            }
            for lx in [0.3, 0.42, 0.58, 0.7] {
                if (p.0 - aw * lx).abs() < aw * 0.04 && p.1 > ah * 0.7 && p.1 < ah * 0.9 {
                    c = fur;
                }
            }
            if ell(p, (aw * 0.6, ah * 0.6), (aw * 0.06, ah * 0.025)) {
                c = 0xF0F0E8;
            }
            if dist(p, (aw * 0.76, ah * 0.48)) < aw * 0.012 {
                c = 0xE8E0C0;
            }
            c
        }
        // Orochi, le serpent a huit tetes, au-dessus des flots noirs.
        "Orochi" => {
            let mut c = mix(0x2A1A2A, 0x4A2A2A, v);
            if p.1 > ah * 0.8 {
                c = 0x1A1A2A;
            }
            for i in 0..8 {
                let bx = aw * (0.08 + 0.12 * i as f32);
                let top = (bx + aw * 0.06 * (i as f32 * 1.7).sin(), ah * (0.2 + 0.15 * hash(i, 0, 181)));
                let neck = seg(p, (bx, ah * 0.85), top) < aw * 0.035;
                if neck {
                    c = if ((p.1 * 30.0) as i32) % 3 == 0 { 0x3A5A2A } else { 0x5A7A3A };
                }
                if ell(p, top, (aw * 0.05, ah * 0.035)) {
                    c = if dist(p, (top.0 + aw * 0.015, top.1 - ah * 0.01)) < aw * 0.012 { 0xF83018 } else { 0x4A6A2A };
                }
            }
            c
        }
        // Les crosses de fougere.
        "Shida" => {
            let mut c = mix(0xE0E8D0, 0xC8D8B8, v);
            for (i, (sx, lean)) in [(0.3, -0.15), (0.6, 0.1), (0.8, 0.25)].iter().enumerate() {
                let a = (aw * sx, ah);
                let b = (aw * (sx + lean), ah * 0.2);
                if seg(p, a, b) < aw * 0.01 {
                    c = 0x3A5A2A;
                }
                let t = ((p.1 - b.1) / (a.1 - b.1)).clamp(0.0, 1.0);
                let sx2 = b.0 + (a.0 - b.0) * t;
                let leaf = (p.0 - sx2).abs() < aw * 0.15 * (1.0 - (t - 0.5).abs() * 1.6) && ((p.1 / (ah * 0.04)).fract() < 0.6);
                if leaf && t > 0.05 {
                    c = mix(0x4A8A3A, 0x2A5A2A, (i as f32) / 3.0);
                }
            }
            c
        }
        // Les deux chouettes sur la branche, la lune derriere.
        "Fukurō" => {
            let mut c = mix(0x2A3A5A, 0x1A2238, v);
            if dist(p, (aw * 0.7, ah * 0.3)) < aw * 0.2 {
                c = 0xE8E0B8;
            }
            if (p.1 - ah * 0.7 - (p.0 - cx) * 0.1).abs() < ah * 0.03 {
                c = 0x3A2418;
            }
            for ox in [0.32, 0.62] {
                let o = (aw * ox, ah * 0.52);
                if ell(p, o, (aw * 0.12, ah * 0.17)) {
                    let eye = [-1.0f32, 1.0].iter().any(|s| dist(p, (o.0 + s * aw * 0.05, o.1 - ah * 0.06)) < aw * 0.04);
                    let pupil = [-1.0f32, 1.0].iter().any(|s| dist(p, (o.0 + s * aw * 0.05, o.1 - ah * 0.06)) < aw * 0.017);
                    c = if pupil { 0x101010 } else if eye { 0xF8C830 } else if p.1 > o.1 && ((p.0 * 30.0).sin() * (p.1 * 30.0).sin()) > 0.3 { 0xA8885A } else { 0x7A5A3A };
                }
            }
            c
        }
        // Les tournesols dans le vase de terre.
        "Himawari" => {
            let mut c = mix(0x8AB0C8, 0xC8D8D8, v);
            if p.1 > ah * 0.8 {
                c = 0x8A6A4A;
            }
            if ell(p, (cx, ah * 0.75), (aw * 0.14, ah * 0.12)) {
                c = 0xB86A3A;
            }
            for (fx, fy) in [(0.3, 0.3), (0.55, 0.2), (0.75, 0.38), (0.45, 0.45)] {
                let f = (aw * fx, ah * fy);
                if seg(p, (cx, ah * 0.68), f) < aw * 0.01 {
                    c = 0x4A7A3A;
                }
                let d = dist(p, f);
                let a = (p.1 - f.1).atan2(p.0 - f.0);
                if d < aw * 0.05 {
                    c = 0x5A3A1A;
                } else if d < aw * (0.08 + 0.02 * (a * 8.0).cos()) {
                    c = 0xF8C020;
                }
            }
            c
        }
        // La maree sur les rochers, les mouettes.
        "Shio" => {
            let mut c = sky(p, ah, 0xB8D0E0, 0xE8E8D8);
            if let Some(w) = waves(p, ah * 0.45, ah * 0.05, aw * 0.3, 2.0, 0x1A4A6A, 0x6AA0C0) {
                c = w;
            }
            if ell(p, (aw * 0.3, ah * 0.75), (aw * 0.2, ah * 0.15)) || ell(p, (aw * 0.75, ah * 0.85), (aw * 0.15, ah * 0.12)) {
                c = shade(0x4A4440, 0.8 + fbm(p.0 * 8.0, p.1 * 8.0, 191) * 0.4);
            }
            for (gx, gy) in [(0.6, 0.15), (0.75, 0.22)] {
                let q = (p.0 - aw * gx, p.1 - ah * gy);
                if (q.1 + (q.0.abs() / (aw * 0.05)).min(1.0) * ah * -0.02).abs() < ah * 0.006 && q.0.abs() < aw * 0.05 {
                    c = 0x2A2A2A;
                }
            }
            c
        }
        // Le tanuki au chapeau de paille, sa bouteille de sake.
        "Tanuki" => {
            let mut c = mix(0xE8DCC0, 0xD0C0A0, v);
            let fur = 0x7A5A3A;
            if ell(p, (cx, ah * 0.65), (aw * 0.24, ah * 0.22)) {
                c = if ell(p, (cx, ah * 0.7), (aw * 0.14, ah * 0.14)) { 0xD8C8A8 } else { fur };
            }
            if ell(p, (cx, ah * 0.36), (aw * 0.16, ah * 0.13)) {
                c = if ell(p, (cx - aw * 0.06, ah * 0.36), (aw * 0.05, ah * 0.035)) || ell(p, (cx + aw * 0.06, ah * 0.36), (aw * 0.05, ah * 0.035)) { 0x2A1E14 } else { fur };
                if dist(p, (cx, ah * 0.42)) < aw * 0.02 {
                    c = 0x101010;
                }
            }
            if p.1 < ah * 0.26 && p.1 > ah * 0.16 && (p.0 - cx).abs() < aw * 0.22 - (ah * 0.26 - p.1) * 1.5 {
                c = 0xD8B860;
            }
            if ell(p, (aw * 0.78, ah * 0.7), (aw * 0.06, ah * 0.1)) {
                c = 0xF0ECE0;
            }
            if p.1 > ah * 0.86 {
                c = 0x8A7A5A;
            }
            c
        }
        // L'arriere-cour : l'engawa, le shoji, le kaki.
        "Uraniwa" => {
            let mut c = sky(p, ah, 0xB8D0E0, 0xD8E0D0);
            if p.1 > ah * 0.7 {
                c = if ((p.0 / (aw * 0.1)) as i32) % 2 == 0 { 0x8A6A48 } else { 0x7A5A3A };
            }
            if p.0 < aw * 0.45 && p.1 > ah * 0.3 && p.1 < ah * 0.7 {
                let gx = (p.0 / (aw * 0.09)).fract() < 0.1;
                let gy = ((p.1 - ah * 0.3) / (ah * 0.08)).fract() < 0.08;
                c = if gx || gy { 0x5A3A20 } else { 0xF4EEDC };
            }
            if p.1 > ah * 0.25 && p.1 < ah * 0.3 && p.0 < aw * 0.55 {
                c = 0x3A2A20;
            }
            if seg(p, (aw * 0.75, ah * 0.7), (aw * 0.72, ah * 0.3)) < aw * 0.03 {
                c = 0x4A3020;
            }
            if ell(p, (aw * 0.72, ah * 0.28), (aw * 0.22, ah * 0.15)) && fbm(p.0 * 8.0, p.1 * 8.0, 201) > 0.4 {
                c = 0x4A6A2A;
            }
            for (kx, ky) in [(0.65, 0.3), (0.8, 0.25), (0.75, 0.38)] {
                if dist(p, (aw * kx, ah * ky)) < aw * 0.035 {
                    c = 0xE86A18;
                }
            }
            c
        }
        // L'etang aux nenuphars, vu d'en haut, et un koi.
        "Ike" => {
            let mut c = mix(0x2A5A5A, 0x1A4048, v);
            for (lx, ly, r) in [(0.3, 0.2, 0.12), (0.7, 0.35, 0.1), (0.25, 0.65, 0.14), (0.72, 0.8, 0.11)] {
                let d = dist(p, (aw * lx, ah * ly));
                let a = (p.1 - ah * ly).atan2(p.0 - aw * lx);
                if d < aw * r && !(a > 0.0 && a < 0.5) {
                    c = if d < aw * r * 0.3 && (lx < 0.5) { 0xF0A0C0 } else { 0x4A8A3A };
                }
            }
            koi(p, (aw * 0.55, ah * 0.55), aw * 0.35, 1.2, false, 7).unwrap_or(c)
        }
        _ => paper(p, aw, ah),
    }
}
