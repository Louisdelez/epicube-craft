//! Les bois qui restent dessines au pixel pres : troncs et tiges ecorces des essences du Japon, bambou, pied de
//! champignon (voir `pixel_art` pour les outils et les regles).
//!
//! Memes regles que les bois deja dessines (`art::bark`, `art::rings`, `art::planks`) : les couleurs de l'ancien
//! dessin, en peu de tons, des amas plutot que des pixels seuls, le ton le plus sombre jamais contre le plus clair,
//! la lumiere en haut a gauche, le fil du bois en long. Le dessin de 16 donne la composition ; 32, 64 et 128 y
//! ajoutent leurs details.
#![allow(unused_imports)]
use super::art::*;
use super::natif::Art;
use super::{color, Pal};

/// La couleur `ch` d'une palette, sans son opacite.
fn rgb(pal: &Pal, ch: char) -> u32 {
    color(pal, ch) & 0xFF_FFFF
}

/// Un melange de deux couleurs (`k` = 0 : `a`, 1 : `b`).
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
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

/// Le ton le plus clair ne touche jamais le plus sombre : c'est lui qui recule d'un ton (le contraire de
/// `Draft::guard`, pour garder entiers les traits sombres).
fn soften(d: &mut Draft, lo: u8, hi: u8) {
    let before = d.idx.clone();
    for i in 0..before.len() {
        if before[i] == hi && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|s| before[d.at(i, s.0, s.1)] == lo) {
            d.idx[i] = hi - 1;
        }
    }
}

/// Une matiere a fibres debout (bois nu, pied de champignon) : de longues veines, claires ou sombres, qui courent
/// sur toute la hauteur de la tuile, a peine rompues.
fn fibrous(tones: &[u32; 5], shares: &[f32; 5], res: usize, seed: u32) -> Art {
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    let f = fine(res);
    grid(res, |i, u, v| {
        // Des veines debout (aucune variation en hauteur), un peu ondulees, puis le fil fin.
        field[i] = 0.5 * noise2(u, v, 8, 1, seed) + 0.32 * noise2(u, v, 16, 2, seed + 3) + 0.18 * noise2(u, v, f * 2, (f / 4).max(1), seed + 5);
    });
    d.rank(&field, shares, 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.42, 0.08);
    d.art(tones)
}

/// Le bois nu d'un tronc ecorce : la couleur des planches, plus douce, un fil debout de longues veines.
pub fn stripped(wood: &Pal, res: usize, seed: u32) -> Art {
    let (a, b, c, d) = (rgb(wood, 'a'), rgb(wood, 'b'), rgb(wood, 'c'), rgb(wood, 'd'));
    // Des planches (`a` < `d` < `b` < `c` en clarte), le bois nu garde le haut de la gamme.
    let tones = [mix(a, d, 0.5), d, b, mix(b, c, 0.5), c];
    fibrous(&tones, &[0.07, 0.2, 0.41, 0.21, 0.11], res, seed)
}

/// Le bout d'un tronc ecorce : les cernes du bois nu, sans ecorce, cercles d'un liseré du bois du flanc.
pub fn stripped_rings(wood: &Pal, rings: &Pal, res: usize, seed: u32) -> Art {
    let (wd, wb) = (rgb(wood, 'd'), rgb(wood, 'b'));
    let (rc, rd) = (rgb(rings, 'c'), rgb(rings, 'd'));
    // 0 le liseré, 1 les traits des cernes, 2 a 4 les cernes, du plus sombre au plus clair.
    let tones = [wd, mix(wd, wb, 0.6), rc, mix(rc, rd, 0.5), rd];
    let mut d = Draft::new(res);
    // Les bandes, du coeur au liseré (une par pixel de 16) : le coeur, une bande claire, un trait, deux bandes, un
    // trait, une bande, le liseré.
    const BANDS: [u8; 8] = [2, 4, 1, 3, 4, 1, 3, 0];
    grid(res, |i, u, v| {
        let (dx, dy) = ((u - 0.5) * 16.0, (v - 0.5) * 16.0);
        // Des cernes presque carres ; au-dela de 16, a peine ondules, et des traits plus fins.
        let wob = if res > 16 { 0.6 * (noise(u, v, 4, seed) - 0.5) } else { 0.0 };
        let r = ((dx.abs().powi(4) + dy.abs().powi(4)).powf(0.25) + wob).max(0.0);
        let edge = (u.min(v).min(1.0 - u).min(1.0 - v) * 16.0) < 1.0;
        let band = (r.floor() as usize).min(6);
        let mut k = if edge { 0 } else { BANDS[band] };
        if res > 16 && k == 1 && r.fract() >= 0.5 {
            // Le trait n'occupe que la moitie de sa bande : l'autre prend le ton de la bande suivante.
            k = BANDS[band + 1].max(2);
        }
        d.idx[i] = k;
        d.h[i] = match k {
            0 => 0.35,
            1 => 0.45,
            _ => 0.6,
        };
    });
    d.clean(1);
    soften(&mut d, 0, 4);
    d.art(&tones)
}

/// Une ecorce lisse (shirakaba, sakura, kaede) : un fond a peine veine, barre en travers de lenticelles sombres,
/// courtes, ombrees au-dessus, leur levre basse eclairee. `a` les lenticelles, `d` < `b` < `c` le fond.
pub fn smooth_bark(pal: &Pal, res: usize, seed: u32) -> Art {
    let (a, b, c, dd) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'), rgb(pal, 'd'));
    let tones = [a, dd, b, mix(b, c, 0.5), c];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        field[i] = 0.6 * noise2(u, v, 8, 1, seed) + 0.25 * noise2(u, v, 16, 2, seed + 3) + 0.15 * noise2(u, v, fine(res) * 2, 4, seed + 5);
    });
    d.rank(&field, &[0.12, 0.53, 0.23, 0.12], 1);
    d.clean(2);
    // Les lenticelles, en unites de 16 : une ou deux par rangee, une rangee toutes les deux lignes, aucune au bord
    // du bloc (le raccord passe entre deux rangees).
    let unit = res as f32 / 16.0;
    let mut marks: Vec<(f32, f32, f32)> = Vec::new();
    for row in 0..7 {
        let n = 1 + (rnd(row, 1, seed) * 1.7) as i32;
        for k in 0..n {
            let x = ((rnd(row, 2 + k, seed) * 8.0).floor() + 8.0 * k as f32 + if row % 2 == 0 { 0.0 } else { 4.0 }).rem_euclid(16.0);
            let len = 2.0 + (rnd(row, 5 + k, seed) * 3.6).floor();
            marks.push((x, (row * 2 + 1) as f32, len));
        }
    }
    let thin = res >= 32;
    for y in 0..res {
        for x in 0..res {
            let i = y * res + x;
            // La position du centre du pixel, en unites de 16.
            let (fx, fy) = ((x as f32 + 0.5) / unit, (y as f32 + 0.5) / unit);
            // Le trait d'abord, puis sa levre claire, puis son ombre : un trait n'est jamais recouvert.
            let (mut dash, mut lip, mut shadow) = (false, false, false);
            for (mx, my, len) in &marks {
                let along = (fx - mx).rem_euclid(16.0);
                if along >= *len {
                    continue;
                }
                let across = wrap((fy - my - 0.5) / 16.0) * 16.0;
                // Les bouts s'amincissent (au-dela du dessin de 16).
                let end = along.min(len - along);
                dash |= if thin && end < 0.5 { (-0.5..0.0).contains(&across) } else { across.abs() < 0.5 };
                lip |= thin && (0.5..1.0).contains(&across) && end > 0.5;
                shadow |= thin && (-1.0..-0.5).contains(&across) && end > 0.5;
            }
            if dash {
                d.idx[i] = 0;
                d.h[i] = 0.15;
            } else if lip {
                d.idx[i] = d.idx[i].max(3);
            } else if shadow {
                d.idx[i] = d.idx[i].min(1);
            }
        }
    }
    soften(&mut d, 0, 4);
    for i in 0..d.idx.len() {
        if d.idx[i] > 0 {
            d.h[i] = 0.45 + 0.08 * d.idx[i] as f32;
        }
    }
    d.art(&tones)
}

/// Les tiges ou les lattes debout d'un bloc de bambou : quatre par bloc, chacune de quatre colonnes de 16 (`profile`
/// donne leurs tons, la premiere est le jour entre deux tiges), marquees de deux noeuds decales d'une tige a l'autre.
/// `node` : le ton du noeud et les colonnes qu'il barre ; au-dela de 16, un sillon sombre puis un bourrelet clair.
/// `tones` : du plus sombre au plus clair.
fn slats(tones: &[u32; 5], profile: [u8; 4], node: (u8, [bool; 4]), res: usize, seed: u32) -> Art {
    const NODES: [f32; 4] = [3.0, 6.0, 1.0, 5.0];
    let mut d = Draft::new(res);
    let fine_px = res >= 32;
    for y in 0..res {
        for x in 0..res {
            let i = y * res + x;
            let (u, v) = ((x as f32 + 0.5) / res as f32, (y as f32 + 0.5) / res as f32);
            let (fx, fy) = (u * 16.0, v * 16.0);
            let stalk = (fx / 4.0) as usize % 4;
            let col = (fx as usize) % 4;
            let mut k = profile[col];
            if fine_px && col > 0 {
                // Le fil : des veines debout qui deplacent un peu les bandes de lumiere.
                let s = fx.rem_euclid(4.0) + 0.45 * (noise2(u, v, 32, 2, seed + stalk as u32) - 0.5);
                let c = (s.floor() as usize).clamp(1, 3);
                k = profile[c];
                if k >= 3 && noise2(u, v, fine(res) * 4, 3, seed + 7) > 0.74 {
                    k -= 1;
                }
            }
            // Le noeud : deux par tige et par bloc.
            let dn = (fy - NODES[stalk]).rem_euclid(8.0);
            if dn < 1.0 && node.1[col] {
                k = if fine_px && dn >= 0.5 { (profile[col] + 1).min(4) } else { node.0 };
            }
            d.idx[i] = k;
            d.h[i] = if col == 0 { 0.15 } else { 0.45 + 0.1 * k as f32 };
        }
    }
    d.art(tones)
}

/// La botte de bambou (et la palissade) : des tiges rondes, eclairees a gauche, ombrees a droite, leurs noeuds
/// sombres. `l` le jour entre les tiges, `n` le noeud, `b` la tige, `B` son reflet.
pub fn bamboo_bundle(pal: &Pal, res: usize, seed: u32) -> Art {
    let (l, n, b, bb) = (rgb(pal, 'l'), rgb(pal, 'n'), rgb(pal, 'b'), rgb(pal, 'B'));
    let tones = [l, n, b, mix(b, bb, 0.5), bb];
    slats(&tones, [0, 3, 4, 2], (1, [false, true, true, true]), res, seed)
}

/// Les planches de bambou : des lattes plates, debout, chacune marquee d'un noeud a sa hauteur. `a` le joint,
/// `b` l'ombre, `d` le noeud, `c` la latte.
pub fn bamboo_planks(pal: &Pal, res: usize, seed: u32) -> Art {
    let (a, b, c, d) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'), rgb(pal, 'd'));
    let tones = [a, b, d, mix(d, c, 0.55), c];
    slats(&tones, [0, 3, 4, 1], (2, [false, true, true, false]), res, seed)
}

/// Les bouts d'une botte de bambou : seize tiges coupees rangees en carre, leur paroi eclairee en haut a gauche,
/// leur creux pale (la cloison du noeud), le jour sombre entre elles.
pub fn bamboo_ends(gap: u32, wall: u32, hollow: u32, res: usize) -> Art {
    let tones = [gap, mix(gap, wall, 0.55), wall, mix(wall, hollow, 0.45), hollow];
    let mut d = Draft::new(res);
    grid(res, |i, u, v| {
        // Le centre de la tige la plus proche (quatre sur quatre), en unites de 16.
        let (cx, cy) = ((u * 4.0).fract() * 4.0 - 2.0, (v * 4.0).fract() * 4.0 - 2.0);
        let r = (cx * cx + cy * cy).sqrt();
        let lit = cx + cy < 0.0;
        let (k, h) = if r > 2.0 {
            (0, 0.1)
        } else if r > 1.1 {
            // La paroi : claire du cote de la lumiere ; en 32 et plus, son bord exterieur ombre en bas a droite.
            if lit {
                (3, 0.8)
            } else if res >= 32 && r > 1.75 {
                (1, 0.6)
            } else {
                (2, 0.7)
            }
        } else if res >= 32 && lit && r > 0.75 {
            // Le creux : la paroi y jette son ombre en haut a gauche.
            (3, 0.45)
        } else {
            (4, 0.5)
        };
        d.idx[i] = k;
        d.h[i] = h;
    });
    d.art(&tones)
}

/// La mosaique de bambou : des lattes tressees, couchees et debout en damier (deux lattes par carre de 8), chacune
/// eclairee sur son bord haut (ou gauche), ombree sur l'autre ; la latte qui passe dessous s'assombrit a ses bouts.
/// `b` < `a` < `c`.
pub fn bamboo_mosaic(pal: &Pal, res: usize, seed: u32) -> Art {
    let (a, b, c) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'));
    let tones = [b, mix(b, a, 0.5), a, mix(a, c, 0.5), c];
    let mut d = Draft::new(res);
    grid(res, |i, u, v| {
        // Le dessin decale de deux pixels de 16 : le bord du bloc passe au milieu des lattes, sans joint.
        let (fx, fy) = ((u * 16.0 + 2.0).rem_euclid(16.0), (v * 16.0 + 2.0).rem_euclid(16.0));
        let flat = ((fx / 8.0) as i32 + (fy / 8.0) as i32) % 2 == 0;
        // Le travers de la latte (0 a 4) et son long (0 a 8).
        let (across, along) = if flat { (fy.rem_euclid(4.0), fx.rem_euclid(8.0)) } else { (fx.rem_euclid(4.0), fy.rem_euclid(8.0)) };
        let mut k: i32 = if across < 1.0 {
            4
        } else if across >= 3.0 {
            1
        } else {
            2
        };
        if res >= 32 {
            // Le fil le long de la latte, et l'ombre de la latte voisine sur ses bouts.
            let (lu, lv) = if flat { (u, v) } else { (v, u) };
            if (1.0..3.0).contains(&across) && noise2(lu, lv, 4, fine(res) * 2, seed) > 0.68 {
                k += 1;
            }
            if along >= 7.5 || along < 0.5 {
                k -= 1;
            }
            if (0.5..1.0).contains(&across) {
                k = 3;
            }
        }
        d.idx[i] = k.clamp(0, 4) as u8;
        d.h[i] = 0.35 + 0.12 * k as f32;
    });
    d.clean(1);
    d.art(&tones)
}

/// La tige qui pousse (ses faces etroites n'en montrent qu'une bande) : des bandes debout de quatre colonnes,
/// claires puis sombres, ses noeuds. `B` la bande claire, `b` la sombre, `d` l'ombre sous le noeud, `n` le noeud.
pub fn bamboo_stalk(pal: &Pal, res: usize) -> Art {
    let (b, bb, dd, n) = (rgb(pal, 'b'), rgb(pal, 'B'), rgb(pal, 'd'), rgb(pal, 'n'));
    let tones = [n, dd, b, mix(b, bb, 0.5), bb];
    let mut d = Draft::new(res);
    grid(res, |i, u, v| {
        let (fx, fy) = (u * 16.0, v * 16.0);
        let col = fx.rem_euclid(4.0);
        let mut k = if col < 2.0 { 4 } else { 2 };
        if res >= 32 && (col < 0.5 || (1.5..2.0).contains(&col)) {
            k = 3;
        }
        let dn = (fy - 4.0).rem_euclid(8.0);
        if dn < 1.0 {
            k = if res >= 32 && dn >= 0.5 { 3 } else { 0 };
        } else if dn < 2.0 && col >= 3.0 {
            k = 1;
        }
        d.idx[i] = k;
        d.h[i] = 0.4 + 0.12 * k as f32;
    });
    d.art(&tones)
}

/// Le pied d'un champignon geant : creme, de longues fibres debout. `g` < `f` < `w`.
pub fn mushroom_stem(pal: &Pal, res: usize, seed: u32) -> Art {
    let (w, f, g) = (rgb(pal, 'w'), rgb(pal, 'f'), rgb(pal, 'g'));
    let tones = [g, f, mix(f, w, 0.5), w, mix(w, 0xFFFFFF, 0.25)];
    fibrous(&tones, &[0.05, 0.12, 0.23, 0.48, 0.12], res, seed)
}

/// La chair d'un champignon geant : une pate beige en taches douces, piquee de pores sombres en amas, leur bord bas
/// eclaire. `o` < `p` < `q`.
pub fn mushroom_flesh(pal: &Pal, res: usize, seed: u32) -> Art {
    let (o, p, q) = (rgb(pal, 'o'), rgb(pal, 'p'), rgb(pal, 'q'));
    let tones = [o, mix(o, p, 0.5), p, mix(p, q, 0.5), q];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| {
        let c = cells(u, v, 5, 5, 0.9, seed);
        // Le pore : un creux au centre de la cellule, eclaire sur son bord bas a droite.
        let pore = (1.0 - c.f1 / 0.07).max(0.0);
        let lip = if c.dx + c.dy > 0.0 { 0.25 * (1.0 - ((c.f1 - 0.075) / 0.03).abs().min(1.0)) } else { 0.0 };
        field[i] = 0.55 * fbm(u, v, 4, 2, seed + 2) + 0.25 * noise(u, v, fine(res), seed + 4) - 0.8 * pore + lip;
    });
    d.rank(&field, &[0.08, 0.2, 0.44, 0.2, 0.08], 0);
    d.clean(2);
    d.guard(0, 4);
    heights(&mut d, 0.35, 0.1);
    d.art(&tones)
}

/// Les taches d'un chapeau, en unites de 16 : leur centre et leur rayon. Six, une par case d'une grille de trois
/// sur deux, pour qu'elles ne se chevauchent pas.
fn spots(seed: u32, big: f32) -> Vec<(f32, f32, f32)> {
    (0..6)
        .map(|k| {
            let (cx, cy) = ((k % 3) as f32 * 16.0 / 3.0, (k / 3) as f32 * 8.0);
            // Le centre tombe sur un coin de pixel (tache paire) ou au milieu d'un pixel (tache impaire).
            let odd = rnd(k, 3, seed) < 0.5;
            let x = (cx + 1.2 + rnd(k, 1, seed) * 3.0).floor() + if odd { 0.5 } else { 0.0 };
            let y = (cy + 1.2 + rnd(k, 2, seed) * 5.6).floor() + if odd { 0.5 } else { 0.0 };
            // En 16 : deux pixels sur deux, trois sur trois, ou quatre sur quatre aux coins arrondis ; au-dela, des
            // ronds de meme surface.
            let r = if odd { 1.55 } else if rnd(k, 4, seed) < big { 1.95 } else { 1.1 };
            (x, y, r)
        })
        .collect()
}

/// L'ecart (en unites de 16) du centre du pixel `(u, v)` a une tache, la tuile se repetant.
fn spot_dist(u: f32, v: f32, s: &(f32, f32, f32), shift: f32) -> f32 {
    let dx = wrap((u * 16.0 - s.0 - shift) / 16.0) * 16.0;
    let dy = wrap((v * 16.0 - s.1 - shift) / 16.0) * 16.0;
    (dx * dx + dy * dy).sqrt()
}

/// La peau d'un chapeau de shiitake geant : un brun en taches douces, craquele de flocons pales eclaires en haut a
/// gauche. `d` < `b` < `l` la peau, `c` < `w` les flocons.
pub fn shiitake_cap(pal: &Pal, res: usize, seed: u32) -> Art {
    let (dd, b, l, c, w) = (rgb(pal, 'd'), rgb(pal, 'b'), rgb(pal, 'l'), rgb(pal, 'c'), rgb(pal, 'w'));
    let tones = [dd, mix(dd, b, 0.5), b, l, c, w];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| field[i] = 0.65 * fbm(u, v, 4, 2, seed) + 0.35 * noise(u, v, fine(res), seed + 3));
    d.rank(&field, &[0.1, 0.22, 0.46, 0.22], 0);
    d.clean(2);
    let sp = spots(seed, 0.35);
    grid(res, |i, u, v| {
        for s in &sp {
            if spot_dist(u, v, s, 0.0) < s.2 {
                // Le flocon : son bord en haut a gauche accroche la lumiere.
                let lit = spot_dist(u, v, s, 0.45) > s.2;
                d.idx[i] = if lit { 5 } else { 4 };
                d.h[i] = 0.85;
                return;
            }
        }
        d.h[i] = 0.4 + 0.1 * d.idx[i] as f32;
    });
    d.art(&tones)
}

/// La peau d'un chapeau de beni-tengu-take geant : un rouge en taches douces, a pois blancs ombres en bas a droite.
/// `d` < `r` < `h` la peau, `s` < `w` les pois.
pub fn tengu_cap(pal: &Pal, res: usize, seed: u32) -> Art {
    let (dd, r, h, s, w) = (rgb(pal, 'd'), rgb(pal, 'r'), rgb(pal, 'h'), rgb(pal, 's'), rgb(pal, 'w'));
    let tones = [dd, mix(dd, r, 0.5), r, h, s, w];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| field[i] = 0.65 * fbm(u, v, 4, 2, seed) + 0.35 * noise(u, v, fine(res), seed + 3));
    d.rank(&field, &[0.2, 0.35, 0.39, 0.06], 0);
    d.clean(2);
    let sp = spots(seed, 0.2);
    grid(res, |i, u, v| {
        for sp in &sp {
            if spot_dist(u, v, sp, 0.0) < sp.2 {
                let shade = spot_dist(u, v, sp, -0.5) > sp.2;
                d.idx[i] = if shade { 4 } else { 5 };
                d.h[i] = 0.85;
                return;
            }
        }
        d.h[i] = 0.4 + 0.1 * d.idx[i] as f32;
    });
    d.art(&tones)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    type Make = Box<dyn Fn(usize) -> Art>;

    /// Les tuiles pleines de ce fichier, avec l'ancien dessin de 16 (pour sa couleur moyenne), et si elles ont des
    /// joints (tiges, lattes) : le raccord s'y juge au joint le plus marque.
    fn all() -> Vec<(String, Make, Canvas, bool)> {
        use shared::woods as w;
        let mut v: Vec<(String, Make, Canvas, bool)> = Vec::new();
        for (e, look) in WOOD_LOOKS.iter().enumerate() {
            let e = e as w::Essence;
            if e == w::TAKE {
                continue;
            }
            let seed = 700 + e as u32 * 16;
            let (wood, rings) = (look.planks, look.rings);
            let name = w::essence_name(e).to_string();
            let old = Canvas::tiled(&BARE, wood).fibers(color(wood, 'd'), 20, 5, 12, true, seed + 6).fibers(color(wood, 'c'), 14, 4, 9, true, seed + 7);
            v.push((format!("ecorce {name}"), Box::new(move |r| stripped(wood, r, seed + 6)), old, false));
            let pale = [('a', color(wood, 'd')), ('b', color(wood, 'b')), ('c', color(rings, 'c')), ('d', color(rings, 'd'))];
            v.push((format!("bout {name}"), Box::new(move |r| stripped_rings(wood, rings, r, seed + 7)), Canvas::tiled(&LOG_TOP, &pale), true));
            let (map, pal, smooth) = look.bark;
            if smooth {
                let old = Canvas::tiled(map, pal).fibers(color(pal, 'a'), 14, 2, 5, false, seed).fibers(color(pal, 'd'), 12, 2, 4, false, seed + 1);
                v.push((format!("lisse {name}"), Box::new(move |r| smooth_bark(pal, r, seed)), old, false));
            }
        }
        v.push(("botte".into(), Box::new(|r| bamboo_bundle(BAMBOO_PAL_BUNDLE, r, 1)), Canvas::tiled(&PALISADE, BAMBOO_PAL_BUNDLE), true));
        v.push(("botte ecorcee".into(), Box::new(|r| bamboo_bundle(BAMBOO_PAL_STRIPPED, r, 2)), Canvas::tiled(&PALISADE, BAMBOO_PAL_STRIPPED), true));
        v.push(("palissade".into(), Box::new(|r| bamboo_bundle(BAMBOO_PAL, r, 3)), Canvas::tiled(&PALISADE, BAMBOO_PAL), true));
        v.push(("bouts bambou".into(), Box::new(|r| bamboo_ends(0x2E5420, 0x86BE56, 0xC8D890, r)), Canvas::tiled(&BAMBOO_ENDS, &[('r', 0x2E5420), ('b', 0x86BE56), ('h', 0xC8D890)]), true));
        v.push(("bouts ecorces".into(), Box::new(|r| bamboo_ends(0x7A6426, 0xDCC468, 0xF0E4A8, r)), Canvas::tiled(&BAMBOO_ENDS, &[('r', 0x7A6426), ('b', 0xDCC468), ('h', 0xF0E4A8)]), true));
        v.push(("planches bambou".into(), Box::new(|r| bamboo_planks(TAKE_PLANKS_PAL, r, 4)), Canvas::tiled(&TAKE_PLANKS, TAKE_PLANKS_PAL), true));
        v.push(("mosaique".into(), Box::new(|r| bamboo_mosaic(TAKE_MOSAIC_PAL, r, 5)), Canvas::tiled(&TAKE_MOSAIC, TAKE_MOSAIC_PAL), true));
        v.push(("tige".into(), Box::new(|r| bamboo_stalk(TAKE_STALK_PAL, r)), Canvas::tiled(&TAKE_STALK, TAKE_STALK_PAL), true));
        v.push(("pied".into(), Box::new(|r| mushroom_stem(KINOKO_STEM_PAL, r, 6)), Canvas::tiled(&KINOKO_STEM, KINOKO_STEM_PAL), false));
        v.push(("chair".into(), Box::new(|r| mushroom_flesh(KINOKO_FLESH_PAL, r, 7)), Canvas::tiled(&KINOKO_FLESH, KINOKO_FLESH_PAL), false));
        v.push(("shiitake".into(), Box::new(|r| shiitake_cap(KINOKO_BROWN_PAL, r, 8)), Canvas::tiled(&KINOKO_BROWN, KINOKO_BROWN_PAL), false));
        v.push(("beni-tengu".into(), Box::new(|r| tengu_cap(KINOKO_RED_PAL, r, 9)), Canvas::tiled(&KINOKO_RED, KINOKO_RED_PAL), false));
        v
    }

    fn lum(c: u32) -> f64 {
        ((c >> 16) & 0xFF) as f64 * 0.299 + ((c >> 8) & 0xFF) as f64 * 0.587 + (c & 0xFF) as f64 * 0.114
    }

    /// Les tuiles pleines n'ont pas de trou, gardent la couleur moyenne de l'ancien dessin et la meme d'une resolution
    /// a l'autre, et se raccordent : l'ecart entre le bord droit et le bord gauche n'est pas plus marque qu'entre deux
    /// colonnes voisines (ou que le joint le plus marque, pour les tiges et les lattes).
    #[test]
    fn bois_sans_raccord() {
        for (name, make, old, joints) in all() {
            let was = old.px.iter().map(|c| lum(*c)).sum::<f64>() / old.px.len() as f64;
            let base = make(16).px.iter().map(|c| lum(*c)).sum::<f64>() / 256.0;
            assert!((base - was).abs() < 10.0, "{name} : {base} contre {was} avant");
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                assert!(a.px.iter().all(|p| *p >> 24 == 0xFF), "{name} en {res} : un trou");
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                assert!((mean - base).abs() < 10.0, "{name} en {res} : {mean} contre {base} en 16");
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let cols: Vec<f64> = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).collect();
                let lines: Vec<f64> = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).collect();
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let (inner, inner_r) = if joints {
                    (cols.iter().cloned().fold(0.0, f64::max) / 2.2, lines.iter().cloned().fold(0.0, f64::max) / 2.2)
                } else {
                    (cols.iter().sum::<f64>() / cols.len() as f64, lines.iter().sum::<f64>() / lines.len() as f64)
                };
                // Les bouts de tronc ont leur liseré : ils ne se repetent pas, on n'y juge que le reste.
                if name.starts_with("bout ") {
                    continue;
                }
                assert!(seam <= inner * 2.2 + 40.0 && rows <= inner_r * 2.2 + 40.0, "{name} en {res} : raccord {seam} / {rows} contre {inner} / {inner_r}");
            }
        }
    }

    /// Une planche pour juger les dessins : par ligne, une matiere ; en colonnes, l'ancien dessin, puis le nouveau en
    /// 16, 32, 64 et 128 (chacun agrandi a 128), puis neuf tuiles de 32 cote a cote (raccords).
    /// BOIS=fichier.png [BOIS_FILTRE=nom,nom] cargo test -p client --lib bois_planche -- --ignored
    #[test]
    #[ignore]
    fn bois_planche() {
        let Ok(path) = std::env::var("BOIS") else { return };
        let only = std::env::var("BOIS_FILTRE").unwrap_or_default();
        let mut rows: Vec<(String, Make, Option<Canvas>)> = all().into_iter().map(|(n, m, o, _)| (n, m, Some(o))).collect();
        // Les bois deja dessines, pour comparer.
        let look = &WOOD_LOOKS[shared::woods::SUGI as usize];
        let (bp, rp, pp) = (look.bark.1, look.rings, look.planks);
        rows.push(("ref ecorce sugi".into(), Box::new(move |r| art::bark(bp, "abcd", r, 716)), None));
        rows.push(("ref cernes sugi".into(), Box::new(move |r| art::rings(rp, "bcd", bp, "abc", r, 725)), None));
        rows.push(("ref planches sugi".into(), Box::new(move |r| art::planks(pp, "abcd", r, 718)), None));
        rows.push(("sprite bambou".into(), Box::new(|r| art::sprite(&BAMBOO_STALK, BAMBOO_PAL, r)), None));
        let rows: Vec<_> = rows.into_iter().filter(|(n, _, _)| only.is_empty() || only.split(',').any(|o| n.contains(o))).collect();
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
        for (row, (_, make, old)) in rows.iter().enumerate() {
            if let Some(old) = old {
                for y in 0..cell {
                    for x in 0..cell {
                        put(0, row, x, y, old.px[(y * N / cell) * N + x * N / cell] | 0xFF00_0000);
                    }
                }
            }
            for (col, res) in [16, 32, 64, 128].iter().enumerate() {
                let a = make(*res);
                let k = cell / res;
                for y in 0..cell {
                    for x in 0..cell {
                        put(col + 1, row, x, y, a.px[(y / k) * res + x / k]);
                    }
                }
            }
            let a = make(16);
            for y in 0..cell {
                for x in 0..cell {
                    let (sx, sy) = ((x * 48 / cell) % 16, (y * 48 / cell) % 16);
                    put(5, row, x, y, a.px[sy * 16 + sx]);
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}
