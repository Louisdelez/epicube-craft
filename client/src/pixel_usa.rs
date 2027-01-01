//! Les textures des USA (lots O1 et O2) : les bois, les pierres, les murs et les toits, les sols et les minerais, les
//! plantes, les champs, les postes des metiers, les objets et les barques. Rien n'est dans l'atlas : `pixel_pays`
//! demande un dessin la premiere fois qu'on le voit.
//!
//! La palette du pays : des terres cuites et des ocres au sud-ouest, des gris francs et des verts sombres au nord, le
//! bois blanchi et la peinture a la chaux des villages. Les regles sont celles du jeu (`pixel_art`) : peu de tons, des
//! amas, la lumiere en haut a gauche.
use crate::pixels::art::{self, cells, noise, noise2, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{px, pxh, shape, G};
use crate::pixels::{bois, meubles};
use shared::apport as ap;
use shared::blocks::Tile;
use shared::ishi;
use shared::woods as w;

pub(crate) const N: usize = 32;
pub(crate) type Gamme = Vec<(char, u32)>;

/// Le dessin d'une texture des USA ; None si ce n'en est pas une.
pub fn art(tile: Tile) -> Option<Art> {
    let dans = |debut: Tile, n: usize, pas: Tile| tile.checked_sub(debut).filter(|k| *k < n as Tile * pas).map(|k| ((k / pas) as usize, k % pas));
    if let Some((k, f)) = dans(ap::T_BOIS, w::NEUVES.len(), 16) {
        return bois_de(w::PREMIERE + k as u32, f);
    }
    if let Some((k, f)) = dans(ap::T_PIERRES, ishi::FAMS.len() - ishi::SEVENTH, 4) {
        return (f < 3).then(|| mur(ishi::SEVENTH + k, f));
    }
    if let Some((k, f)) = dans(ap::T_BLOCS, ap::NEUFS.len(), 16) {
        return bloc(ap::BLOCS + k as u32, f);
    }
    if let Some((k, _)) = dans(ap::T_OBJETS, ap::OBJETS_NEUFS.len(), 1) {
        return Some(objet(ap::OBJETS + k as u32));
    }
    let (k, malle) = dans(ap::T_BARQUES, w::NEUVES.len(), 2)?;
    Some(barque(w::PREMIERE + k as u32, malle == 1))
}

pub(crate) fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Une gamme `a` sombre, `b` moyen, `c` clair, `d` entre `a` et `b`.
pub(crate) fn trois(t: [u32; 3]) -> Gamme {
    vec![('a', t[0]), ('b', t[1]), ('c', t[2]), ('d', mix(t[0], t[1], 0.5))]
}

/// Une gamme de pierre tiree d'une couleur : `j` le joint, `d`, `a`, `b`, `c`.
pub(crate) fn pierre(base: u32) -> Gamme {
    vec![('j', shade(base, 0.62)), ('d', shade(base, 0.82)), ('a', shade(base, 0.9)), ('b', base), ('c', shade(base, 1.22))]
}

// ---------------------------------------------------------------- les bois

/// Les quatre couleurs des planches d'une essence des USA (voir `pixels::planks_rgb`).
pub fn planches(e: w::Essence) -> Option<[u32; 4]> {
    let t = w::neuve(e)?.bois;
    Some([t[0], t[1], t[2], mix(t[0], t[1], 0.5)])
}

fn bois_de(e: w::Essence, forme: Tile) -> Option<Art> {
    let n = w::neuve(e)?;
    let graine = 5000 + e * 16;
    let (ecorce, planche) = (trois(n.ecorce), trois(n.bois));
    let cernes = vec![('a', n.ecorce[0]), ('b', n.bois[0]), ('c', n.bois[1]), ('d', n.bois[2])];
    let peau = || match n.allure {
        1 => bois::smooth_bark(&vec![('a', n.ecorce[0]), ('b', n.ecorce[1]), ('c', n.ecorce[2]), ('d', mix(n.ecorce[1], n.ecorce[0], 0.16))], N, graine),
        2 => bois::stripped(&ecorce, N, graine),
        3 => plaques(n.ecorce, graine),
        _ => art::bark(&ecorce, "abcd", N, graine),
    };
    Some(match forme {
        w::T_BARK => peau(),
        w::T_BARK_LYING => peau().turned(),
        w::T_RINGS => art::rings(&cernes, "bcd", &ecorce, "abc", N, graine + 9),
        w::T_STRIPPED => bois::stripped(&planche, N, graine + 6),
        w::T_STRIPPED_LYING => bois::stripped(&planche, N, graine + 6).turned(),
        w::T_STRIPPED_RINGS => bois::stripped_rings(&planche, &cernes, N, graine + 7),
        w::T_PLANKS => art::planks(&planche, "abcd", N, graine + 2),
        w::T_LEAVES => art::leaves(&trois(n.feuilles), "abc", N, graine + 4, true),
        w::T_SAPLING => pousse(e, n),
        w::T_DOOR_LOW => porte(n.bois, false, graine),
        w::T_DOOR_HIGH => porte(n.bois, true, graine),
        w::T_DOOR_ICON => porte_icone(n.bois, graine),
        w::T_TRAPDOOR => meubles::agebuta(&planche, N, graine + 3),
        w::T_SIGN_ICON => crate::pixels::sign_icon(&planche, false),
        k if k == w::T_SIGN_ICON + 1 => crate::pixels::sign_icon(&planche, true),
        _ => return None,
    })
}

/// Une ecorce en plaques (les pins, le pacanier) : des ecailles hautes, separees de crevasses sombres.
fn plaques(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let c = ecaille(u, v, graine);
        let bord = c.f2 - c.f1;
        if bord < 0.03 {
            return pxh(t[0], G::WoodV, 0.15, 0.0);
        }
        let clair = -(c.dx + c.dy) * 5.0 + rnd(c.id as i32, 4, graine) * 0.7 - 0.2;
        let ton = if clair > 0.45 { t[2] } else if clair > -0.25 { t[1] } else { mix(t[0], t[1], 0.55) };
        pxh(ton, G::WoodV, 0.6, 0.0)
    })
}

/// La cellule etiree d'une ecaille d'ecorce : six de large, deux de haut, qui se raccordent d'un bloc a l'autre.
fn ecaille(u: f32, v: f32, graine: u32) -> art::Cell {
    let (cx, cy, plat) = (6, 3, 0.45);
    let mut m = art::Cell { f1: f32::MAX, f2: f32::MAX, id: 0, dx: 0.0, dy: 0.0 };
    let (ci, cj) = ((u * cx as f32).floor() as i32, (v * cy as f32).floor() as i32);
    for j in cj - 1..=cj + 1 {
        for i in ci - 2..=ci + 2 {
            let (wi, wj) = (i.rem_euclid(cx), j.rem_euclid(cy));
            let x = (i as f32 + 0.5 + (rnd(wi, wj, graine) - 0.5) * 0.6) / cx as f32;
            // Une colonne sur deux est decalee d'une demi-ecaille.
            let y = (j as f32 + 0.5 + (wi % 2) as f32 * 0.5 + (rnd(wi, wj, graine + 1) - 0.5) * 0.4) / cy as f32;
            let (dx, dy) = (u - x, (v - y) * plat);
            let d = (dx * dx + dy * dy).sqrt();
            if d < m.f1 {
                m = art::Cell { f1: d, f2: m.f1, id: (wj * cx + wi) as u32, dx, dy };
            } else if d < m.f2 {
                m.f2 = d;
            }
        }
    }
    m
}

/// Une porte de ferme : un cadre, deux panneaux en bas ; en haut, quatre carreaux.
fn porte(t: [u32; 3], haut: bool, graine: u32) -> Art {
    let (cadre, fond, clair) = (t[1], mix(t[0], t[1], 0.45), t[2]);
    shape(N, graine + 5, false, move |x, y| {
        let (x, y) = (x.floor(), y.floor());
        let bord = x.min(31.0 - x);
        if bord < 1.0 || (haut && y < 1.0) || (!haut && y > 30.0) {
            return pxh(t[0], G::Flat, 0.3, 0.0);
        }
        // Le bouton de laiton, a hauteur de main.
        if !haut && (25.0..28.0).contains(&x) && (1.0..4.0).contains(&y) {
            return pxh(if y < 2.0 || x < 26.0 { 0xF0D080 } else { 0xB88A34 }, G::Flat, 0.9, 0.7);
        }
        // Les panneaux : `l`, `h` leurs bords.
        let (y0, y1) = if haut { (5.0, 27.0) } else { (6.0, 26.0) };
        let dedans = |a: f32, b: f32| (a..b).contains(&x) && (y0..y1).contains(&y);
        for (a, b) in [(5.0, 15.0), (17.0, 27.0)] {
            if !dedans(a, b) {
                continue;
            }
            let (g, d, hh, bb) = (x - a, b - 1.0 - x, y - y0, y1 - 1.0 - y);
            if haut {
                // Deux carreaux l'un sur l'autre : le verre laisse voir un reflet.
                if (y - 15.0).abs() < 1.5 || g < 1.0 || hh < 1.0 {
                    return pxh(t[0], G::Flat, 0.3, 0.0);
                }
                let r = (x + y) % 11.0;
                return pxh(if r < 2.0 { 0xDDEFF4 } else { 0x9CC4D2 }, G::Flat, 0.4, 0.5);
            }
            if g < 1.0 || hh < 1.0 {
                return pxh(t[0], G::Flat, 0.2, 0.0);
            }
            if d < 1.0 || bb < 1.0 {
                return pxh(clair, G::Flat, 0.6, 0.0);
            }
            return pxh(if g < 3.0 || hh < 3.0 || d < 3.0 || bb < 3.0 { fond } else { cadre }, G::WoodV, 0.45, 0.0);
        }
        pxh(if x < 2.0 || (haut && y < 2.0) { clair } else { cadre }, G::WoodV, 0.6, 0.0)
    })
}

fn porte_icone(t: [u32; 3], graine: u32) -> Art {
    let (haut, bas) = (porte(t, true, graine), porte(t, false, graine));
    let mut a = Art::blank(N);
    for y in 0..N {
        for x in 8..24 {
            let (de, yy) = if y < 16 { (&haut, y * 2) } else { (&bas, (y - 16) * 2) };
            let j = yy * N + (x - 8) * 2;
            let i = y * N + x;
            (a.px[i], a.h[i], a.shine[i]) = (de.px[j], de.h[j], de.shine[j]);
        }
    }
    a
}

/// La pousse d'une essence : en fleche pour les coniferes, en boule pour les autres.
fn pousse(e: w::Essence, n: &w::Neuve) -> Art {
    let pal: Gamme = vec![('s', n.feuilles[0]), ('m', n.feuilles[1]), ('l', n.feuilles[2]), ('t', n.ecorce[0]), ('u', n.ecorce[1])];
    let conifere = [w::PIN_LONG, w::PONDEROSA, w::DOUGLAS, w::SEQUOIA, w::SEQUOIA_COTIER, w::CYPRES].contains(&e);
    if conifere {
        plante(&[".......l", "......lm", "......lms", ".....lmms", "......ms", ".....lmms", "....lmmmss", ".....mmss", "....lmmmss", "...lmmmmmss", ".....mtss", ".......t", "......ut"], &pal)
    } else {
        plante(&[".....lll", "....lmmml", "...lmmlmms", "...mmlmmms.l", "...smmmmssllm", "....sssmt.mms", ".......t.t.s", "..l....tt", ".lmm...t", "..ms.t.t", "....ttut", ".......t", "......ut"], &pal)
    }
}

// ---------------------------------------------------------------- les murs et les toits

/// Les appareils, en 16 : `j` le joint, `c` l'arete claire, `a` l'arete sombre, `b` la face.
pub(crate) const MOELLONS: [&str; 16] = [
    "jjjjjjjjjjjjjjjj", "jccccccjcccccccc", "jcbbbbbjcbbbbbbb", "jcbbbbbjcbbbbbbb", "jcbbbbbjcbbbbbbb", "jcbbbbbjcbbbbbbb", "jcbbbbbjcbbbbbbb", "jaaaaaajaaaaaaaa",
    "jjjjjjjjjjjjjjjj", "cccjccccccccjccc", "bbbjcbbbbbbbjcbb", "bbbjcbbbbbbbjcbb", "bbbjcbbbbbbbjcbb", "bbbjcbbbbbbbjcbb", "bbbjcbbbbbbbjcbb", "aaajaaaaaaaajaaa",
];
pub(crate) const BRIQUES: [&str; 16] = [
    "jjjjjjjjjjjjjjjj", "ccccccjcccccccjc", "bbbbbbjcbbbbbbjc", "aaaaaajaaaaaaaja", "jjjjjjjjjjjjjjjj", "ccjcccccccjccccc", "bbjcbbbbbbjcbbbb", "aajaaaaaaajaaaaa",
    "jjjjjjjjjjjjjjjj", "ccccccjcccccccjc", "bbbbbbjcbbbbbbjc", "aaaaaajaaaaaaaja", "jjjjjjjjjjjjjjjj", "ccjcccccccjccccc", "bbjcbbbbbbjcbbbb", "aajaaaaaaajaaaaa",
];
/// L'adobe : de grosses briques de terre aux joints noyes dans l'enduit.
const ADOBES: [&str; 16] = [
    "ccccccccccccccjc", "bbbbbbbbbbbbbbjc", "bbbbbbbbbbbbbbjc", "bbbbbbbbbbbbbbjc", "jjjjjjjjjjjjjjjj", "cccccccjcccccccc", "bbbbbbbjcbbbbbbb", "bbbbbbbjcbbbbbbb",
    "bbbbbbbjcbbbbbbb", "jjjjjjjjjjjjjjjj", "cccjcccccccccccc", "bbbjcbbbbbbbbbbb", "bbbjcbbbbbbbbbbb", "bbbjcbbbbbbbbbbb", "bbbjcbbbbbbbbbbb", "jjjjjjjjjjjjjjjj",
];

/// Un mur ou un toit : `f` 0 le dessus, 1 les cotes, 2 le dessous.
fn mur(fam: usize, f: Tile) -> Art {
    use shared::ishi::*;
    let graine = 6000 + fam as u32 * 8;
    if let Some(a) = crate::pixel_usa_gens::mur(fam, f) {
        return a;
    }
    if let Some(a) = crate::pixel_suisse_terre::mur(fam, f) {
        return a;
    }
    match fam {
        GRANITE_GRIS => granite(0xA9A8A4, graine),
        GRANITE_GRIS_TAILLE => art::bricks(&MOELLONS, &pierre(0xA3A29E), N, graine),
        GRES_ROUGE => if f == 1 { strates(&[0xB8562E, 0xC96A3A, 0xA84A28, 0xD27A48, 0xBE5E34], graine) } else { art::sand(&trois([0xB4562E, 0xC66A3C, 0xD48050]), N, graine) },
        GRES_ROUGE_TAILLE => art::bricks(&MOELLONS, &pierre(0xC0643A), N, graine),
        GRES_CREME => if f == 1 { strates(&[0xD8C49A, 0xE4D2AC, 0xCDB486, 0xEBDCBA, 0xD2BC90], graine) } else { art::sand(&trois([0xCDB486, 0xDECBA2, 0xEADAB8]), N, graine) },
        CALCAIRE => art::stone(&vec![('d', 0xB4AE9C), ('a', 0xC4BEAC), ('b', 0xD2CDBC), ('c', 0xE2DECF)], N, graine),
        CALCAIRE_TAILLE => art::bricks(&MOELLONS, &pierre(0xD3CEBD), N, graine),
        ARDOISE_BLEUE => feuillets([0x3C4A5C, 0x4C5C70, 0x62748A], graine),
        BRIQUE_ROUGE => art::bricks(&BRIQUES, &vec![('j', 0xC9BCA8), ('d', 0x7E3226), ('a', 0x8E3A2C), ('b', 0xA44836), ('c', 0xBC6048)], N, graine),
        ADOBE => art::bricks(&ADOBES, &vec![('j', 0xAE8052), ('d', 0xB5875A), ('a', 0xBC8E60), ('b', 0xC89A6C), ('c', 0xD4AA7E)], N, graine),
        STUC => art::smooth(0xE9DEC6, &[0.93, 0.97, 1.0, 1.1, 1.25], &[0.06, 0.24, 0.42, 0.2, 0.08], 5, 0.5, N, graine),
        PLATRE => art::smooth(0xF4F1EA, &[0.95, 0.98, 1.0, 1.2, 1.5], &[0.04, 0.2, 0.5, 0.2, 0.06], 3, 0.25, N, graine),
        TOIT_ARDOISE => toit([0x39434F, 0x4A5664, 0x5E6C7C], 8.0, 8.0, G::Stone, graine),
        TOLE_ONDULEE => tole(graine),
        TUILE_RONDE => art::kawara(&vec![('j', 0x6E2C1A), ('a', 0xA64A2A), ('b', 0xC2623A), ('c', 0xDC8656)], N, graine),
        BARDEAUX => toit([0x5E4C3C, 0x7C6650, 0x9A8268], 8.0, 5.0, G::WoodV, graine),
        k if k >= CLIN => clin(shared::dyes::RGB[(k - CLIN) & 15], graine),
        _ => art::stone(&pierre(0x909090), N, graine),
    }
}

/// Le granite : un grain serre de quartz clair et de mica noir.
pub(crate) fn granite(base: u32, graine: u32) -> Art {
    let fond = art::stone(&pierre(base), N, graine);
    let mut a = fond;
    for i in 0..N * N {
        let (x, y) = ((i % N) as i32, (i / N) as i32);
        let r = rnd(x / 2, y / 2, graine + 3);
        let seul = (x + y) % 2 == 0;
        if r > 0.9 && (x % 2 == 0 || seul) {
            a.px[i] = 0xFF00_0000 | shade(base, 0.6);
        } else if r < 0.08 && (y % 2 == 0 || seul) {
            a.px[i] = 0xFF00_0000 | shade(base, 1.45);
        }
    }
    a
}

/// Un gres en bancs : des couches couchees, un peu ondulees.
pub(crate) fn strates(tons: &'static [u32], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let onde = (noise2(u, v, 3, 4, graine) - 0.5) * 4.0;
        // Des bancs d'epaisseurs inegales, qui se raccordent d'un bloc a l'autre.
        const BANCS: [f32; 7] = [0.0, 5.0, 8.0, 14.0, 18.0, 25.0, 29.0];
        let yy = (y + onde).rem_euclid(32.0);
        let k = BANCS.iter().rposition(|b| *b <= yy).unwrap_or(0);
        let haut = yy - BANCS[k] < 1.0;
        let c = tons[k % tons.len()];
        pxh(if haut { shade(c, 0.84) } else { c }, G::Fine, if haut { 0.4 } else { 0.6 }, 0.0)
    })
}

/// L'ardoise en place : des feuillets minces, presque couches.
pub(crate) fn feuillets(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let n = 0.6 * noise2(u, v, 2, 12, graine) + 0.4 * noise2(u, v, 5, 16, graine + 1);
        let c = if n < 0.32 { t[0] } else if n < 0.5 { mix(t[0], t[1], 0.6) } else if n < 0.68 { t[1] } else { t[2] };
        pxh(c, G::Fine, n, 0.1)
    })
}

/// Un toit d'ardoises ou de bardeaux : des rangs en quinconce, chacun a l'ombre de celui du dessus.
pub(crate) fn toit(t: [u32; 3], large: f32, haut: f32, g: G, graine: u32) -> Art {
    let rangs = (32.0 / haut / 2.0).round().max(1.0) * 2.0;
    let haut = 32.0 / rangs;
    shape(N, graine, true, move |x, y| {
        let r = (y / haut).floor();
        let (yy, xx) = (y - r * haut, (x + if r as i32 % 2 == 0 { 0.0 } else { large / 2.0 }).rem_euclid(32.0));
        let k = (xx / large).floor();
        let l = xx - k * large;
        if l < 1.0 || yy < 1.0 {
            return pxh(shade(t[0], 0.7), G::Flat, 0.1, 0.0);
        }
        let ton = rnd(k as i32, r as i32, graine);
        let c = if ton < 0.3 { mix(t[0], t[1], 0.6) } else if ton < 0.75 { t[1] } else { mix(t[1], t[2], 0.6) };
        let c = if l < 2.0 { shade(c, 1.14) } else if yy > haut - 1.2 { shade(c, 1.1) } else if yy < 2.0 { shade(c, 0.84) } else { c };
        pxh(c, g, 0.4 + 0.4 * yy / haut, 0.0)
    })
}

/// La tole ondulee : quatre ondes debout, un liseré de rouille, deux rangs de clous.
fn tole(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let p = (x / 8.0).fract();
        let c = if p < 0.12 { 0x6A7278 } else if p < 0.38 { 0xC4CCD0 } else if p < 0.62 { 0xA6AEB4 } else { 0x868E96 };
        let rouille = noise(x / 32.0, y / 32.0, 5, graine) > 0.72;
        if (0.25..0.38).contains(&p) && (y.floor() as i32 % 16) == 3 {
            return pxh(0x5A4234, G::Flat, 0.8, 0.2);
        }
        pxh(if rouille { mix(c, 0xA8562E, 0.55) } else { c }, G::Metal, 0.3 + 0.5 * (1.0 - (p - 0.3).abs()), 0.35)
    })
}

/// Le clin : quatre planches peintes qui se recouvrent, l'ombre de l'une sur l'autre.
fn clin(couleur: u32, graine: u32) -> Art {
    // Une peinture a la chaux : la teinture adoucie.
    let base = mix(mix(couleur, 0xEDE6D8, 0.22), 0x6A6258, 0.08);
    shape(N, graine, true, move |x, y| {
        let yy = y % 8.0;
        let r = (y / 8.0).floor() as i32;
        let coupe = ((rnd(r, 1, graine) * 32.0).floor() - x.floor()).abs() < 0.5;
        let c = if yy < 1.0 { shade(base, 0.62) } else if yy < 2.0 { shade(base, 0.86) } else if yy > 7.0 { shade(base, 1.2) } else if coupe { shade(base, 0.78) } else { base };
        pxh(c, if yy < 1.0 { G::Flat } else { G::Wood }, 0.2 + yy * 0.09, 0.05)
    })
}

// ---------------------------------------------------------------- les dessins de 16

/// Un dessin de 16 complete : ses rangs allonges a 16 cases, et poses en bas (`sol`) ou au milieu.
fn carte(rangs: &[&str], sol: bool) -> Vec<String> {
    let large = |s: &str| format!("{s:.<16}");
    let vide = 16usize.saturating_sub(rangs.len());
    let dessus = if sol { vide } else { vide / 2 };
    let mut v = vec![".".repeat(16); dessus];
    v.extend(rangs.iter().map(|r| large(r)));
    v.resize(16, ".".repeat(16));
    v
}

pub(crate) fn plante(rangs: &[&str], pal: &[(char, u32)]) -> Art {
    art::sprite(&carte(rangs, true), pal, N)
}

pub(crate) fn image(rangs: &[&str], pal: &[(char, u32)]) -> Art {
    art::sprite(&carte(rangs, false), pal, N)
}

/// Une toile de 16 ou l'on pose des tiges, des feuilles et des tetes.
pub(crate) struct Toile([[char; 16]; 16]);

impl Toile {
    pub(crate) fn new() -> Toile {
        Toile([['.'; 16]; 16])
    }

    pub(crate) fn p(&mut self, x: i32, y: i32, c: char) {
        if (0..16).contains(&x) && (0..16).contains(&y) {
            self.0[y as usize][x as usize] = c;
        }
    }

    /// Une tige debout, du rang `haut` au sol.
    pub(crate) fn tige(&mut self, x: i32, haut: i32, c: char) {
        for y in haut..16 {
            self.p(x, y, c);
        }
    }

    /// Une feuille arquee qui part de (x, y) vers la droite (`s` = 1) ou la gauche (-1).
    pub(crate) fn feuille(&mut self, x: i32, y: i32, s: i32, long: i32, c: char, d: char) {
        for k in 1..=long {
            let yy = y - if k <= long / 2 { k } else { long - k + 1 - (k == long) as i32 };
            self.p(x + s * k, yy, if k > long / 2 { d } else { c });
        }
    }

    pub(crate) fn pose(&mut self, x: i32, y: i32, m: &[&str]) {
        for (j, r) in m.iter().enumerate() {
            for (i, c) in r.chars().enumerate() {
                if c != '.' {
                    self.p(x + i as i32, y + j as i32, c);
                }
            }
        }
    }

    pub(crate) fn art(&self, pal: &[(char, u32)]) -> Art {
        let v: Vec<String> = self.0.iter().map(|r| r.iter().collect()).collect();
        art::sprite(&v, pal, N)
    }
}

// ---------------------------------------------------------------- les blocs seuls

fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let n = neuf(b)?;
    let graine = 7000 + (b - BLOCS) * 16 + f;
    if f >= n.textures as Tile {
        return None;
    }
    if let Some(a) = crate::pixel_science::bloc(b, f).or_else(|| crate::pixel_terre::bloc(b, f)) {
        return Some(a);
    }
    if let Some(a) = crate::pixel_suisse_gens::bloc(b, f).or_else(|| crate::pixel_suisse_legendes::bloc(b, f)).or_else(|| crate::pixel_suisse_eaux::bloc(b, f)) { return Some(a); }
    if let Some(a) = crate::pixel_suisse_terre::bloc(b, f).or_else(|| crate::pixel_usa_terre::bloc(b, f)).or_else(|| crate::pixel_usa_gens::bloc(b, f)).or_else(|| crate::pixel_usa_legende::bloc(b, f)).or_else(|| crate::pixel_suisse_objets::bloc(b, f)) {
        return Some(a);
    }
    let roche = || art::stone(&vec![('d', 0x6E6E70), ('a', 0x7A7A7C), ('b', 0x868688), ('c', 0x949496)], N, 300);
    let minerai = |tons: [u32; 3], brille: f32| art::ore(&roche(), &vec![('k', tons[0]), ('o', tons[1]), ('h', tons[2])], brille, graine);
    Some(match b {
        SABLE_GYPSE => art::sand(&trois([0xDCDCDA, 0xECECE8, 0xF8F8F4]), N, graine),
        GYPSE => art::stone(&vec![('d', 0xC8C6C0), ('a', 0xD6D4CE), ('b', 0xE4E2DC), ('c', 0xF2F0EC)], N, graine),
        CROUTE_SEL => croute(graine),
        TOURBE => art::dirt(&vec![('a', 0x2A2018), ('b', 0x3A2D22), ('c', 0x4A3A2C), ('d', 0x32271D)], N, graine),
        TERRE_ROUGE => art::dirt(&vec![('a', 0x8A3A22), ('b', 0xA44C2E), ('c', 0xBA6040), ('d', 0x964328)], N, graine),
        GRAVIER_OR => paillettes(art::gravel(&vec![('j', 0x5E564E), ('a', 0x7E766C), ('b', 0x968E84), ('c', 0xACA49A)], N, graine), graine),
        MINERAI_TURQUOISE => minerai([0x1E8A86, 0x36B8AE, 0x7CE4D6], 0.35),
        MINERAI_BORAX => minerai([0xB8B4A4, 0xDCD8CA, 0xFAF8F0], 0.3),
        CUIVRE_NATIF => minerai([0x8A4226, 0xC86C3E, 0xF0A070], 0.7),
        SUINTEMENT => suintement(graine),
        BLOC_TURQUOISE => veines(0x3CB4AA, 0x1F6E68, 0x8A5A34, graine),
        BLOC_BORAX => art::packed_ice(&[0xCFCBBE, 0xDEDACE, 0xECE9E0, 0xF8F6F0], 0xB4AE9C, N, graine),
        BALLE_COTON => ballot(graine),
        BOTTE_BLE => if f == 0 { pailles(true, graine) } else { pailles(false, graine) },
        RONDINS => if f == 0 { art::planks(&trois([0x6E4E32, 0x8C6844, 0xA88258]), "abcd", N, graine) } else { rondins(graine) },
        _ if plante_de(b) => return Some(herbe(b, f)),
        _ if culture_de(b) => champ(b, f),
        LIT => match f {
            0 => courtepointe(),
            1 => art::planks(&trois([0x6E4E32, 0x8C6844, 0xA88258]), "abcd", N, graine),
            _ => image(&["", "", "b", "bn", "bn", "bwwwrrbbrrbbrrb", "bwwwwrbbbrrbbrb", "nwwwwrrbbbrrbbn", "nnnnnnnnnnnnnnn", ".m...........m", ".m...........m", ".b...........b"], &[('b', 0x2E5A96), ('r', 0xB83A34), ('w', 0xF6F0E2), ('n', 0x9A7048), ('m', 0x6E4E32)]),
        },
        CLOCHE => cloche(f),
        _ if poste_de(b) => poste(b, f),
        _ => return None,
    })
}

/// La croute de sel : des polygones blancs, aux bords releves.
fn croute(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = cells(x / 32.0, y / 32.0, 3, 3, 0.8, graine);
        let bord = c.f2 - c.f1;
        if bord < 0.035 {
            return pxh(0xFFFFFF, G::Flat, 0.9, 0.2);
        }
        if bord < 0.075 {
            return pxh(0xC9C2B4, G::Flat, 0.3, 0.0);
        }
        pxh(if rnd(c.id as i32, 1, graine) > 0.5 { 0xE8E4DA } else { 0xDED9CD }, G::Fine, 0.5, 0.0)
    })
}

/// Des paillettes d'or semees sur un gravier.
fn paillettes(mut a: Art, graine: u32) -> Art {
    for k in 0..11 {
        let (x, y) = ((rnd(k, 0, graine) * 31.0) as usize, (rnd(k, 1, graine) * 31.0) as usize);
        for (dx, dy, c) in [(0, 0, 0xFFE27A), (1, 0, 0xF0B93A), (0, 1, 0xE0A428)] {
            let i = (y + dy) % N * N + (x + dx) % N;
            (a.px[i], a.h[i], a.shine[i]) = (0xFF00_0000 | c, 200, 220);
        }
    }
    a
}

/// Le suintement : une terre gorgee d'huile noire aux reflets irises.
fn suintement(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let n = 0.65 * noise(u, v, 4, graine) + 0.35 * noise(u, v, 9, graine + 1);
        if n > 0.56 {
            let iris = noise(u, v, 7, graine + 2);
            let c = if iris > 0.74 { 0x4A3A6A } else if iris > 0.64 { 0x2E4A54 } else if n > 0.7 { 0x15131A } else { 0x1E1B22 };
            return pxh(c, G::Glow, 0.2, 0.8);
        }
        pxh(if n > 0.48 { 0x4A3A2C } else if n > 0.34 { 0x6A5440 } else { 0x7E6650 }, G::Fine, 0.5, 0.0)
    })
}

/// Le bloc de turquoise : une pierre bleu-vert polie, sa matrice brune en toile d'araignee.
fn veines(base: u32, sombre: u32, matrice: u32, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = cells(x / 32.0, y / 32.0, 4, 4, 1.0, graine);
        let bord = c.f2 - c.f1;
        if bord < 0.022 {
            return pxh(mix(matrice, 0x2A1A10, 0.35), G::Flat, 0.3, 0.1);
        }
        if bord < 0.045 {
            return pxh(mix(sombre, base, 0.4), G::Flat, 0.45, 0.3);
        }
        pxh(if rnd(c.id as i32, 1, graine) > 0.66 { shade(base, 1.12) } else { base }, G::Glow, 0.6, 0.5)
    })
}

/// La balle de coton : une toile ecrue, la fibre qui deborde, deux cordes.
fn ballot(graine: u32) -> Art {
    let fibre = art::wool(0xF3F0E6, N, graine);
    let cordes = shape(N, graine, true, |x, y| {
        let (a, b) = ((x - 8.0).abs(), (x - 24.0).abs());
        if a.min(b) < 1.0 {
            return pxh(if (y as i32 / 2) % 2 == 0 { 0xB08A52 } else { 0x8C6A3A }, G::Flat, 0.9, 0.0);
        }
        None
    });
    fibre.over(&cordes)
}

/// La botte de ble : les pailles debout et leurs deux liens ; dessus, les bouts coupes.
fn pailles(bout: bool, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        if bout {
            let c = cells(x / 32.0, y / 32.0, 9, 9, 0.8, graine);
            let d = c.f2 - c.f1;
            return pxh(if d < 0.018 { 0x9A7428 } else if rnd(c.id as i32, 2, graine) > 0.5 { 0xE8C868 } else { 0xD6B04C }, G::Flat, 0.5, 0.0);
        }
        if (y - 8.0).abs() < 1.5 || (y - 24.0).abs() < 1.5 {
            return pxh(if (x as i32 / 2) % 2 == 0 { 0x9C5A2C } else { 0x7C4420 }, G::Flat, 0.9, 0.0);
        }
        let n = noise2(x / 32.0, y / 32.0, 16, 2, graine);
        pxh(if n < 0.3 { 0xB48A34 } else if n < 0.65 { 0xD6B04C } else { 0xEED070 }, G::WoodV, n, 0.0)
    })
}

/// Le mur de rondins : deux troncs couches par bloc, le torchis clair entre eux.
fn rondins(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let yy = y % 16.0;
        if yy < 2.0 {
            return pxh(if noise(x / 32.0, y / 32.0, 12, graine) > 0.6 { 0xC6BAA2 } else { 0xB0A48C }, G::Flat, 0.15, 0.0);
        }
        let t = (yy - 2.0) / 14.0;
        let fente = noise2(x / 32.0, y / 32.0, 3, 16, graine) > 0.74;
        let c = if t < 0.1 { 0x8C6844 } else if t < 0.4 { 0xA07A50 } else if t < 0.75 { 0x86623E } else { 0x64462C };
        pxh(if fente { shade(c, 0.74) } else { c }, G::Wood, 1.0 - (t - 0.35).abs(), 0.0)
    })
}

// ---------------------------------------------------------------- les plantes sauvages

fn herbe(b: u32, f: Tile) -> Art {
    use ap::*;
    let vert: Gamme = vec![('t', 0x4C7A32), ('u', 0x6A9C44), ('v', 0x8ABC5C), ('s', 0x365A26)];
    let avec = |plus: &[(char, u32)]| -> Gamme { vert.iter().chain(plus).copied().collect() };
    match b {
        ARMOISE => art::tall_grass(&vec![('a', 0x5E6E5C), ('b', 0x7C8E78), ('c', 0x9CAE96), ('d', 0xB8C8B0)], "abcd", N, 7301).over(&plante(
            &["..a.....b", ".aba...bcb..a", "..ab.a.bb..aba", "...bbab.b.ab", "....dbbabbd", ".....dddbd", "......dd", "......dd"],
            &[('a', 0xA6B69E), ('b', 0x8A9C84), ('c', 0xC6D2BC), ('d', 0x6A5A48)],
        )),
        HERBE_BISON => art::tall_grass(&vec![('a', 0x7A7A38), ('b', 0x9C9A4C), ('c', 0xBCB868), ('d', 0xD4CE84)], "abcd", N, 7311),
        BARBON => {
            let pal = vec![('a', 0x7A4A2C), ('b', 0xA0683C), ('c', 0xC48A54), ('d', 0xDCAA70)];
            if f == 0 {
                // Le pied : des brins qui montent jusqu'en haut du bloc.
                return shape(N, 7321, false, |x, y| {
                    let k = (x / 3.0).floor();
                    let l = x - k * 3.0 + (y / 32.0 - 0.5) * (rnd(k as i32, 1, 7321) - 0.5) * 4.0;
                    ((0.5..2.2).contains(&l) && rnd(k as i32, 2, 7321) > 0.18).then(|| px(if l < 1.2 { 0xC48A54 } else if y > 22.0 { 0x6E6A34 } else { 0x9C6A3C }, G::Flat)).flatten()
                });
            }
            art::tall_grass(&pal, "abcd", N, 7322).over(&plante(
                &["", "..d...d....d", ".d.d.dcd..d.d", "..c...c.c..c", "..c..c...c.c", "...c.c...cc", "...b.b...b", "...b.b...b", "...bb...bb", "....b...b", "....b...b", "....b..b", "....b..b", "....b..b", "....b..b"],
                &[('d', 0xE8C088), ('c', 0xC48A54), ('b', 0xA0683C)],
            ))
        }
        LUPIN => plante(&["......w", ".....wbw....w", ".....bbb...wbw", "..w..bab...bbb", ".wbw.bbb...bab", ".bbb.bab...bbb", ".bab..t....bab", ".bbb..t.....t", "..t..ut.u..ut", "..t.u.tu..u.t", ".ut..vtv...tt", "u.tu..t..v.t", "..tt..t.u.ut", "...t..tu..t", "...tt.t..tt", "....tttttt"], &avec(&[('w', 0xE8ECFA), ('b', 0x4A62C8), ('a', 0x344A9E)])),
        RUDBECKIE => plante(&["...y.y", "..yyoyy", "...onno..y.y", "..yynny.yyoyy", "...y.y...onno", "....t...yynny", "....t....y.y", "..u.t.....t", "...ut.u...t", "....tu...ut", "..v.t...u.t", "...vt..v.t", "....tt..vt", ".....t..t", ".....ttt"], &avec(&[('y', 0xFFCC2E), ('o', 0xE89A1C), ('n', 0x4A2A1C)])),
        CASTILLEJA => plante(&["...r", "..rpr....r", "..ror...rpr", ".rpror..ror", "..ror..rpror", "..rt....ror", "...t..r..t", "..ut..rr.t", "...tu.ro.tu", "...t..t..t", "..vt.ut.ut", "...t..t..t", "...tt.t.tt", "....ttttt"], &avec(&[('r', 0xE04A24), ('p', 0xFF8A4A), ('o', 0xB8321A)])),
        ECHINACEE => plante(&[".....kk", "....knnk", "...ppnnpp", "..pp.pp.pp..kk", "..p..t...p.knnk", ".....t....ppnnpp", "..u..t....p.pp.p", "...ut.......t", "....tu.....ut", "....t.u....t", "..v.t..v...t", "...vt...v.tt", "....tt...tt", ".....t...t", ".....ttttt"], &avec(&[('p', 0xD878B4), ('k', 0xE88A3A), ('n', 0x8A4022)])),
        PAVOT => plante(&["..oo.......oo", ".oyyo.....oyyo", ".oyyo.oo..oyyo", "..oo.oyyo..oo", "...t.oyyo..t", "...t..oo...t", "..ut...t..t", "...tu..t..tu", "..u.t..t.t", ".u..tu.t.tu", "..vv.ttttv", "....vvttvv"], &avec(&[('o', 0xF07A18), ('y', 0xFFB43A)])),
        TRILLE => plante(&["....w..w", "...www.ww", "....wwyw", "....wyyww", "...wwww.ww", "....w.w.w", ".......t", "...uu..t..uu", "..uuvu.t.uvuu", ".uvvvuutuuvvvu", "..uuuu.t.uuuu", ".......t", ".......t"], &avec(&[('w', 0xFAF8F2), ('y', 0xF0D050)])),
        CANNEBERGE => plante(&["...u....u", "..uvu..uvu..u", "...ur...u.ruv", "..u.rr.ur..ru", ".uvu.rutrr.uvu", "..ur.t.tr.r.u", ".r.rrtut..rr", ".rr.t..t.t", "...tttttt"], &avec(&[('r', 0xC8282E)])),
        SPARTINE => art::tall_grass(&vec![('a', 0x4A6A3A), ('b', 0x6A8C4A), ('c', 0x8CAE5E), ('d', 0xB4C878)], "abcd", N, 7391),
        SARRACENIE => plante(&["...rr", "..rggr....rr", "..rddr...rggr", "...gg.rr.rddr", "...gg.ggr.gg", "...grrddr.gg", "...gg.gg..rg", "...rg.gr..gg", "...gg.gg..gr", "....g.gg.gg", "....gg.g.g", "....gg.ggg", ".....gggg", "....ugggu"], &avec(&[('r', 0xB8343C), ('g', 0x9CC25A), ('d', 0x4A2A28)])),
        YUCCA => plante(&[".......w", "......www", ".....wwyw", "......www", ".....wywww", "......wyw", "..s....t....s", "...s...t...s", ".s.us..t..su.s", "..suu.utu.uus", "s..uvuutuuvu..s", ".ssuvvutuvvuss", "...ssuvuvuss", ".....ssuss"], &avec(&[('w', 0xF6F2E2), ('y', 0xDCD6A8)])),
        RHODODENDRON => plante(&["....p..pp", "..ppqpppqp", ".pqppqpppqpp", "..ppqpppqpp.p", ".up.pp.uppuppq", "uvuuppuvuupqp", ".uuvu.uuvuupu", "..uu.uvuu.uvu", "...b..uu.uuu", "...bb..b..b", "....bb.b.bb", ".....bbbbb", "......bbb"], &avec(&[('p', 0xD860A0), ('q', 0xF4A8CC), ('b', 0x5A4232)])),
        QUENOUILLE => {
            if f == 0 {
                plante(&["..t...t..t...u", "..t...t..t..u", "..tu..t..t..u", "..t.u.t..tu.u", "u.t.u.tu.t.uu", ".ut.u.t.ut.u", ".ut..ut.utu.", "..tu.ut.ut.u", "..tu.ut.utu", "..tvu.tvutu", "..tvu.tvutv", "...tvuttvut", "...tvuttvut", "...ttvuttut", "....ttuttt", "....tttttt"], &vert)
            } else {
                plante(&["..t", "..t......t", "..n......t", ".nmn.t...n", ".nmn.t..nmn..", ".nmn.n..nmn", ".nmn.mn.nmn.u", ".nmn.mn.nmn.u", "..n.nmn..n..u", "..t..n...t.u", "..t..t...t.u", "..t..t..ut.u", "..tu.t..ut.u", "..t.ut..ut.u", "..t.ut...tu", "..t..t...tu"], &avec(&[('n', 0x5C3A22), ('m', 0x84552F)]))
            }
        }
        MOUSSE_ESPAGNOLE => shape(N, 7431, false, |x, y| {
            let k = (x / 2.0).floor() as i32;
            let long = 14.0 + rnd(k / 2, 1, 7431) * 18.0;
            let l = (x / 2.0 + (y * 0.35 + rnd(k / 2, 3, 7431) * 6.0).sin() * 0.45).fract();
            (y < long && l < 0.72 && rnd(k, 2, 7431) > 0.14).then(|| px(if l < 0.36 { 0xA8B49A } else if y > long - 6.0 { 0x92A084 } else { 0x7C8A70 }, G::Flat)).flatten()
        }),
        ANCOLIE => plante(&["...b.b", "..bbwbb...b.b", "...wyw...bbwbb", "..bbwbb...wyw", "...b.b...bbwbb", "....t.....b.b", "....t.....t", "..u.t....t", ".uvut..u.t", "..u.tu.uvtu", "....t.u.tu", "...uttv.t", "..uvu.ttt", "...u...t"], &avec(&[('b', 0x6A82E0), ('w', 0xF4F4FC), ('y', 0xF0D860)])),
        _ => plante(&["u.............u", ".u..u.....u..u", ".vu..u...u..uv", "..vu.vu.uv.uv", ".uvvu.vtv.uvvu", "..u.vu.t.uv.u", ".uvu.vutuv.uvu", "...uu.vtv.uu", "..u.vvutuvv.u", "...uu.utu.uu", ".....uvtvu", "......utu", ".......t"], &vert),
    }
}

// ---------------------------------------------------------------- les champs

/// Une culture a son stade (`f` : 0 a 7 ; le mais a ses huit hauts ensuite).
fn champ(b: u32, f: Tile) -> Art {
    use ap::*;
    let s = (f % 8) as i32;
    let mur = s == 7;
    let mut t = Toile::new();
    match b {
        MAIS => {
            let pal: Gamme = vec![('t', 0x5C8A34), ('u', 0x74A844), ('v', 0x94C65C), ('y', 0xF0C83C), ('o', 0xD8A028), ('p', 0xC89A5C), ('s', 0xE8D48A)];
            if f >= 8 {
                // Le haut : les tiges, puis la panicule et l'epi.
                for (k, x) in [3, 8, 12].into_iter().enumerate() {
                    let haut = 13 - (s - 3).max(0) * 3 + k as i32;
                    t.tige(x, haut.max(3), 'u');
                    for y in ((haut.max(3) + 2)..15).step_by(4) {
                        t.feuille(x, y, if (y + k as i32) % 2 == 0 { 1 } else { -1 }, 4, 'u', 'v');
                    }
                    if s >= 6 {
                        t.pose(x - 1, (haut.max(3) - 3).max(0), &["p.p", "ppp", ".p."]);
                    }
                    if s >= 6 && k != 1 {
                        t.pose(x + 1, 9, if mur { &["s.", "yy", "yo", "yo", "uv"] } else { &["s.", "vv", "uv", "uv"] });
                    }
                }
                return t.art(&pal);
            }
            for (k, x) in [3, 8, 12].into_iter().enumerate() {
                let haut = if s >= 4 { 0 } else { 13 - s * 3 };
                t.tige(x, haut, 't');
                for y in ((haut + 2)..15).step_by(4) {
                    t.feuille(x, y, if (y / 2 + k as i32) % 2 == 0 { 1 } else { -1 }, 2 + s.min(3), 'u', 'v');
                }
            }
            t.art(&pal)
        }
        BLE => {
            // Des tiges serrees, qui blondissent en epis barbus.
            let pal: Gamme = if mur { vec![('t', 0xC49A3C), ('u', 0xD8B04C), ('g', 0xF0D070), ('o', 0xB88828)] } else { vec![('t', 0x5C8A34), ('u', 0x7CAE48), ('g', 0xB0C45A), ('o', 0x8CA040)] };
            for (k, x) in [1, 3, 5, 7, 9, 11, 13, 14].into_iter().enumerate() {
                let haut = 14 - s - (k as i32 * 5 % 3) - if s > 3 { 2 } else { 0 };
                t.tige(x, haut.max(2), if k % 2 == 0 { 't' } else { 'u' });
                if s >= 5 {
                    let y = haut.max(3);
                    t.pose(x - 1, y - 3, if k % 2 == 0 { &["g..", ".go", "go.", ".go"] } else { &["..g", "og.", ".og", "og."] });
                }
            }
            t.art(&pal)
        }
        HARICOT => {
            let pal: Gamme = vec![('t', 0x4C7A32), ('u', 0x68983E), ('v', 0x88BA56), ('g', 0xB4CC6A), ('f', 0xF0E4F4), ('p', 0x8A6A46)];
            for x in [4, 11] {
                // La rame, et la liane qui s'y enroule.
                if s >= 2 {
                    t.tige(x, 13 - s * 2 + 2, 'p');
                }
                for k in 0..=(2 + s * 2).min(15) {
                    let y = 15 - k;
                    t.p(x + [0, 1, 0, -1][(k % 4) as usize], y, 't');
                    if k % 3 == 1 {
                        t.pose(x + if k % 2 == 0 { 1 } else { -3 }, y - 1, &["uvu", ".u."]);
                    }
                    if s >= 4 && s < 7 && k % 5 == 3 {
                        t.p(x + 2, y, 'f');
                    }
                    if mur && k % 4 == 2 {
                        t.pose(x + if k % 8 < 4 { 2 } else { -2 }, y, &["g", "g", "g"]);
                    }
                }
            }
            t.art(&pal)
        }
        COURGE => {
            let pal: Gamme = vec![('t', 0x4C7A32), ('u', 0x5E9038), ('v', 0x84B450), ('y', 0xFFCC3A), ('o', 0xE08A24), ('c', 0xF0AA3C), ('d', 0xB8641A)];
            let large = 2 + s;
            for k in -large..=large {
                t.p(8 + k, 15 - (k.abs() % 3 == 1) as i32, 't');
            }
            for (k, x) in [8, 4, 12, 1, 14].into_iter().enumerate() {
                if (k as i32) * 2 <= s {
                    let y = 12 - (k as i32 % 2) - (s >= 4) as i32;
                    t.pose(x - 2, y - 1, if s < 2 { &[".uu", ".uv", "..t"] } else { &[".uuu", "uuvvu", "uvvuu", "..t"] });
                }
            }
            if (4..7).contains(&s) {
                t.pose(6, 9, &["y.y", ".o.", "y.y"]);
                t.pose(11, 10, &["y.y", ".o."]);
            }
            if mur {
                t.pose(3, 10, &[".cc.", "cocd", "cocd", "oodd", ".dd."]);
                t.pose(10, 11, &[".cc.", "cood", "oodd", ".dd."]);
            }
            t.art(&pal)
        }
        COTON => {
            let pal: Gamme = vec![('t', 0x5E4A32), ('u', 0x5C8A3C), ('v', 0x7CAC50), ('w', 0xFFFFFF), ('x', 0xE4E2DA), ('b', 0x8A6038), ('f', 0xF6E8C8)];
            for (x, r) in [(4, 0), (11, 1)] {
                let haut = (14 - s - s / 2 + r).max(3);
                t.tige(x, haut, if s < 2 { 'u' } else { 't' });
                for (k, y) in ((haut + 1)..15).step_by(3).enumerate() {
                    let d = if k % 2 == 0 { 1 } else { -1 };
                    t.p(x + d, y, 't');
                    t.pose(x + if d > 0 { 1 } else { -3 }, y - 1, &["uv", "vuu"]);
                    if (4..6).contains(&s) {
                        t.p(x + d * 2, y - 2, 'f');
                    } else if s == 6 {
                        t.pose(x + d * 2, y - 2, &["b"]);
                    } else if mur {
                        t.pose(x + if d > 0 { 1 } else { -3 }, y - 3, &[".w.", "wwx", "bxb"]);
                    }
                }
                if mur {
                    t.pose(x - 1, haut - 2, &[".w.", "wwx", "wxx"]);
                }
            }
            t.art(&pal)
        }
        TOURNESOL => {
            let pal: Gamme = vec![('t', 0x5C8A34), ('u', 0x74A844), ('v', 0x94C65C), ('y', 0xFFD02E), ('o', 0xE89A1C), ('n', 0x4A2E1C), ('m', 0x6E4A2A)];
            let haut = (13 - s - s / 2).max(5);
            t.tige(8, haut, 't');
            if s >= 4 {
                t.tige(3, haut + 5, 't');
            }
            for (k, y) in ((haut + 2)..15).step_by(3).enumerate() {
                t.feuille(8, y, if k % 2 == 0 { 1 } else { -1 }, 3 + (s > 3) as i32, 'u', 'v');
            }
            if mur {
                t.pose(4, 0, &["..y.y.y", ".yoyyyoy", "yyonnnoyy", ".ynmnmny", "yynnnnnyy", ".yomnmoy", "..yoyoy", "...y.y"]);
                t.pose(1, 7, &[".yyy", "yonoy", "ynnny", ".yyy"]);
            } else if s >= 5 {
                t.pose(6, haut - 3, &[".yvy", "vyvyv", ".vvv"]);
            }
            t.art(&pal)
        }
        _ => {
            // Le topinambour : des touffes hautes, de petites fleurs jaunes ; mur, ses tubercules affleurent.
            let pal: Gamme = vec![('t', 0x4C7A32), ('u', 0x68983E), ('v', 0x88BA56), ('y', 0xFFD84A), ('n', 0xB07A28), ('r', 0xC08A78), ('q', 0xDCB0A0)];
            for (k, x) in [3, 7, 12].into_iter().enumerate() {
                let haut = (14 - s - s / 3 + k as i32).max(3);
                t.tige(x, haut, 't');
                for (j, y) in ((haut + 1)..15).step_by(3).enumerate() {
                    t.feuille(x, y, if (j + k) % 2 == 0 { 1 } else { -1 }, 2 + (s > 2) as i32, 'u', 'v');
                }
                if s >= 5 {
                    t.pose(x - 1, haut - 2, &[".y.", "yny", ".y."]);
                }
            }
            if mur {
                t.pose(4, 13, &[".qq", "qrr", ".rr"]);
                t.pose(9, 14, &["qr", "rr"]);
            }
            t.art(&pal)
        }
    }
}

// ---------------------------------------------------------------- les postes des metiers

/// Le poste d'un metier : `f` 0 le dessus, 1 les cotes, 2 le dessous, 3 la face.
/// La courtepointe : des moulinets de tissu rouge et bleu sur fond creme, surpiques.
fn courtepointe() -> Art {
    let lignes: Vec<String> = (0..16)
        .map(|y: i32| {
            (0..16)
                .map(|x: i32| {
                    let (qx, qy, u, v) = ((x / 4) % 4, (y / 4) % 4, x % 4, y % 4);
                    // Chaque carre est coupe en deux triangles, un quart de tour plus loin que son voisin.
                    let plein = match (qx % 2, qy % 2) {
                        (0, 0) => u > v,
                        (1, 0) => u + v >= 4,
                        (1, 1) => u < v,
                        _ => u + v < 3,
                    };
                    let rouge = (qx / 2 + qy / 2) % 2 == 0;
                    match (plein, rouge, u == 0 || v == 0) {
                        (true, true, false) => 'r',
                        (true, true, true) => 'R',
                        (true, false, false) => 'b',
                        (true, false, true) => 'B',
                        (false, _, true) => 'e',
                        _ => 'w',
                    }
                })
                .collect()
        })
        .collect();
    let pal: Gamme = vec![('r', 0xB83A34), ('R', 0xA03030), ('b', 0x2E5A96), ('B', 0x274C80), ('w', 0xF6F0E2), ('e', 0xE4DAC4)];
    art::sprite(&lignes, &pal, N)
}

/// La cloche d'ecole : de la fonte sombre, un filet de laiton, une levre claire.
fn cloche(f: Tile) -> Art {
    let fonte = art::stone(&vec![('d', 0x4A4E56), ('a', 0x565B64), ('b', 0x636872), ('c', 0x767C86)], N, 7900);
    let pal: Gamme = vec![('y', 0xE8C04A), ('o', 0xB8862C), ('L', 0x9AA2AE), ('k', 0x33363C)];
    let rayures = |r: &[(usize, char)]| -> Vec<String> { (0..16).map(|y| r.iter().find(|q| q.0 == y).map_or(".".repeat(16), |q| q.1.to_string().repeat(16))).collect() };
    match f {
        0 => fonte.over(&art::sprite(&rayures(&[(3, 'y'), (4, 'o'), (12, 'k'), (13, 'L'), (14, 'L'), (15, 'k')]), &pal, N)),
        1 => fonte,
        _ => image(&["......bbbb", ".....b....b", "......kkkk", ".....kLggk", "....kLgggik", "....kLgggik", "....yyyyyyy", "...kLggggggik", "...kLggggggik", "...kLggggggik", "..kLLggggggiik", "..LLLLLLLLLLLL", "...kkkkkkkkkk", "......ookk", "......ook"], &[('b', 0x7E5A3A), ('k', 0x33363C), ('L', 0x9AA2AE), ('g', 0x6A707A), ('i', 0x4A4E56), ('y', 0xE8C04A), ('o', 0xB8862C)]),
    }
}

fn poste(b: u32, f: Tile) -> Art {
    use ap::*;
    let fer: [(char, u32); 5] = [('k', 0x2A2C32), ('i', 0x50555E), ('g', 0x7A828C), ('l', 0xAEB6C0), ('L', 0xD6DCE2)];
    let mut pal: Gamme = fer.to_vec();
    pal.extend([('b', 0x5A3E28), ('m', 0x7E5A3A), ('n', 0xA67C50), ('c', 0xC89E6C), ('y', 0xE8C04A), ('o', 0xD88A2C), ('r', 0xB03A2C), ('w', 0xF2EEE2), ('e', 0xD6CCB4), ('v', 0x4C7A3C), ('V', 0x7CAC50), ('z', 0x3A78A8), ('Z', 0x8AC4E0), ('p', 0x8A5A3A), ('q', 0xC88A5A)]);
    // Le corps : en bois, ou en fer et en pierre pour la forge, la meule et le poele.
    let (graine, bois_tons) = (8000 + b - BLOCS, if b % 2 == 0 { [0x6E4E32, 0x8C6844, 0xA88258] } else { [0x7C5A34, 0xA07848, 0xC09860] });
    let fond = match b {
        POSTE_FORGERON => art::stone(&vec![('d', 0x3A3D44), ('a', 0x444850), ('b', 0x50555E), ('c', 0x5E646E)], N, graine),
        POSTE_MEUNIER => granite(0xAEA89C, graine),
        POSTE_CUISINIER => art::stone(&vec![('d', 0x2A2B30), ('a', 0x32343A), ('b', 0x3C3E46), ('c', 0x4A4D56)], N, graine),
        _ => art::planks(&trois(bois_tons), "abcd", N, graine),
    };
    if f == 2 {
        return fond;
    }
    let cadre = shape(N, graine + 1, false, move |x, y| {
        let (x, y) = (x.floor(), y.floor());
        let bord = x.min(y).min(31.0 - x).min(31.0 - y);
        let clair = x < 31.0 - x && x <= y.min(31.0 - y) || y < 31.0 - y && y <= x.min(31.0 - x);
        let t = if matches!(b, POSTE_FORGERON | POSTE_CUISINIER) { [0x24262C, 0x4A4D56, 0x6A707A] } else if b == POSTE_MEUNIER { [0x7A7468, 0x9A9488, 0xC4BEB2] } else { [bois_tons[0], bois_tons[1], bois_tons[2]] };
        if bord < 1.0 { pxh(if clair { t[2] } else { t[0] }, G::Flat, 0.8, 0.0) } else if bord < 3.0 { pxh(t[1], G::Wood, 0.75, 0.0) } else if bord < 4.0 { pxh(t[0], G::Flat, 0.2, 0.0) } else { None }
    });
    let corps = fond.over(&cadre);
    let dessin: &[&str] = match (b, f) {
        (_, 1) => return corps,
        (POSTE_FERMIER, 0) => &["", "", "...kkkkkkkkkk", "..kggggggggggk", "..kgyoyyoyyogk", "..kgoyyoyyoygk", "..kgyyoyyoyygk", "..kgyoyykyyogk", "..kgoyykLkyygk", "..kgyyoykyoygk", "..kgyoyyoyyogk", "..kgoyyoyoyygk", "..kggggggggggk", "...kkkkkkkkkk"],
        (POSTE_FERMIER, _) => &["", "", ".......ll", ".......gg", "..llllllllllll", "..gggggggggggg", ".......gg", "....kkkkkkkk", "....kcncncnk", "....kncncnck", "....kcncncnk", "....kkkkkkkk", ".......yy", "......oyyo"],
        (POSTE_FORGERON, 0) => &["", "", "..LLLLLLLLLLL", "..LllllllllllL", "..lllllllllllg", "..llgllllllllg", "..lllllllgllLg", "..lllllllllllg", "..llllgllllllg", "..lllllllllllg", "..lllllllllklg", "..llglllllllkg", "..lllllllllllg", "..ggggggggggg"],
        (POSTE_FORGERON, _) => &["", "", "", "..LLLLLLLLLLLL", "lllllllllllll", ".gglllllllllg", "....glllllg", ".....glllg", ".....glllg", ".....glllg", "....gllllgg", "...glllllllg", "..gggggggggggg", "..kkkkkkkkkkkk"],
        (POSTE_MARCHAND, 0) => &["", "", "..wwwwww", "..wkkkew..yyy", "..weeeew.yoooy", "..wkkeew.yoyoy", "..weeeew.yoooy", "..wkkkew..yyy", "..wwwwww", "", "...LLL..rrrrr", "...LlL..rwwwr", "...LLL..rrrrr"],
        (POSTE_MARCHAND, _) => &["", "", "..rwrwrwrwrwrw", "..rwrwrwrwrwrw", "...w.w.w.w.w", "", "..kkkkk.kkkkk", "..kyyok.kZzzk", "..kyook.kzzzk", "..kkkkk.kkkkk", "..kVVvk.kqppk", "..kVvvk.kpppk", "..kkkkk.kkkkk"],
        (POSTE_MENUISIER, 0) => &["", "", "..cccccccccccc", "..cnnnnnnnnnnc", "..cnllllllnnnc", "..cnLLLLLLbbnc", "..cng.g.g.bbnc", "..cnnnnnnnnnnc", "..cnnpppnnlnnc", "..cnnpkpnnlnnc", "..cnnpppnnlnnc", "..cnnnnnnnrnnc", "..cccccccccccc"],
        (POSTE_MENUISIER, _) => &["", "", "..bbbbbbbbbbbb", "..b..ll....gbb", "..b..LL...gggb", "..b..LL....n.b", "..b..LL....n.b", "..b..bb....n.b", "..b..bb....n.b", "..bbbbbbbbbbbb", "..bnnnnnnnnnnb", "..bnnnnkknnnnb", "..bnnnnnnnnnnb", "..bbbbbbbbbbbb"],
        (POSTE_ELEVEUR, 0) => &["", "", "..yyoyyoyyoyyo", "..oyyoyyoyyoyy", "..yoyyoyyoyyoy", "..yyoyyoyyoyyo", "..oyyoyyoyyoyy", "..yoyyoyyoyyoy", "..yyoyyoyyoyyo", "..oyyoyyoyyoyy", "..yoyyoyyoyyoy", "..yyoyyoyyoyyo", "..oyyoyyoyyoyy", "..yoyyoyyoyyoy"],
        (POSTE_ELEVEUR, _) => &["", "", "...bb......bb", "...nm......nm", "..cccccccccccc", "..mmmmmmmmmmmm", "...nm.ee...nm", "...nm.e.e..nm", "...nm.e.e..nm", "...nm.ee...nm", "...nm.e....nm", "...nm......nm", "..yoyyoyyoyyoy", "..oyyoyyoyyoyy"],
        (POSTE_MEUNIER, 0) => &["", ".....eeeeee", "...eewwwwwwee", "..eewgwwwgwwee", "..ewwwgwgwwwwe", ".ewwwwwgwwwwwwe", ".eggggkkkggggwe", ".ewwwgkkkgwwwwe", ".ewwgwkkkwgwwwe", ".ewgwwwgwwwgwwe", "..ewwwwgwwwwwe", "..eewwwgwwwwee", "...eewwwwwwee", ".....eeeeee"],
        (POSTE_MEUNIER, _) => &["", "", "......mm", ".....mnnm", "..wwwwwwwwwwww", "..wegewegewege", "..eeeeeeeeeeee", "..kkkkkkkkkkkk", "..wwwwwwwwwwww", "..gewegewegewe", "..eeeeeeeeeeee", ".....wwww", "....wwwwww", "...wwwwwwww"],
        (POSTE_TISSERAND, 0) => &["", "", "..wwww...rrrr", ".wweeww.rrrrrr", ".weewew.rrppprr", ".wwewew.rrrrpr", "..wwww...rrrr", "", "..bbbbbbbbbbbb", "", "..zzzz...yyyy", ".zzZZzz.yyooyy", ".zZzzZz.yoyyoy", "..zzzz...yyyy"],
        (POSTE_TISSERAND, _) => &["", "....nnnnn", "...nm.b.mn", "..nm..b..mn", "..n.b.b.b.n", "..nbbbcbbbn.w", "..n.b.b.b.nwww", "..nm..b..mnwew", "...nm.b.mn.www", "....nnnnn...b", "......b.....b", ".....bbb....b", "..mmmmmmmmmmmm", "..m..........m"],
        (POSTE_TRAPPEUR, 0) => &["", "", "..pppppppppp", "..pqqqqqqqqpp", "..pqqqpqqqqqp", "..pqqqqqqpqqp", "..pqqqqqqqqqp", "..pqpqqqqqqqp", "..pqqqqqpqqqp", "..pqqqqqqqqpp", "..ppqqqqqqpp", "...pppppppp"],
        (POSTE_TRAPPEUR, _) => &["", "..bbbbbbbbbbbb", "..b.e..e..e.eb", "..bepqqqqqqpeb", "..b.qqqqqqqq.b", "..beqqqqqqqqeb", "..b.pqqqqqqp.b", "..beqqqqqqqqeb", "..b.qqqqqqqq.b", "..beqqqqqqqqeb", "..bepqqppqqpeb", "..b.e.e..e.e.b", "..bbbbbbbbbbbb"],
        (POSTE_ORPAILLEUR, 0) => &["", "", "..bbbbbbbbbbbb", "..bZzzZzzzZzzb", "..bmmmmmmmmmmb", "..bzzyzzzZzzzb", "..bzZzzzyzzzzb", "..bmmmmmmmmmmb", "..bzzzZzzzzyzb", "..bzyzzzzzZzzb", "..bmmmmmmmmmmb", "..bZzzzyzzzzzb", "..bbbbbbbbbbbb"],
        (POSTE_ORPAILLEUR, _) => &["", "", "bb", "nnbbb", "ZZnnnbbb", ".zZZnnnnbbb", "...zzZZnnnnbbb", "..b...zzZZnnnn", "..n.......zzZZ", "..n....n....zZ", "..n....n....n", "..n....n....n", "..n....n....n", ".yy....n....n"],
        (POSTE_DOCTEUR, 0) => &["", "", "..wwwwwwwwwwww", "..wwwwwrrwwwww", "..wwwwwrrwwwww", "..wwwrrrrrrwww", "..wwwrrrrrrwww", "..wwwwwrrwwwww", "..wwwwwrrwwwww", "..wwwwwwwwwwww", "..wLLLLLwoowvv", "..wwwwwwwoowvv", "..eeeeeeeeeeee"],
        (POSTE_DOCTEUR, _) => &["", "", ".....bbbbbb", "....bb....bb", "..kkkkkkkkkkkk", "..kppppppppppk", "..kpppwwwwpppk", "..kyppwrrwppyk", "..kppprrrrpppk", "..kpppwrrwpppk", "..kpppwwwwpppk", "..kppppppppppk", "..kkkkkkkkkkkk"],
        (POSTE_INSTITUTRICE, 0) => &["", "", "..eeeeee.eeeee", "..wwwwwe.wwwwe", "..wkkkwe.wkkwe", "..wwwwwe.wwwwe", "..wkkkwe.wkkwe", "..wwwwwe.wwwwe", "..wkkwwe.wkkwe", "..wwwwwe.wwwwe", "", "..kk...nnnnnr", "..kk"],
        (POSTE_INSTITUTRICE, _) => &["", "", "..nnnnnnnnnnnn", "..nkkkkkkkkkkn", "..nkwkwwkwwkkn", "..nkwkwkkwkkkn", "..nkwkkwkwwkkn", "..nkkkkkkkkkkn", "..nkwwwwkwkwkn", "..nkkkkkkkkkkn", "..nnnnnnnnnnnn", "....m......m", "....m......m"],
        (POSTE_TELEGRAPHISTE, 0) => &["", "", "..wwwwwwwwwwww", "..wk.kkk.k.kkw", "..wwwwwwwwwwww", "", "...mmmmmmmmmm", "...myyyyyyyym", "...mykkyooyym", "...myyyyooyym", "...mmmmmmmmmm", "...r........z", "...r........z"],
        (POSTE_TELEGRAPHISTE, _) => &["", "", "......kk", "...yyyyyyyy", "..y..oo...k", "..mmmmmmmmmm.w", "..mnnnnnnnnm.w", "..bbbbbbbbbbbb", "..b.rr..zz.b", "..b.rr..zz.b", "..b.oo..oo.b", "..bbbbbbbbbbbb"],
        (POSTE_CUISINIER, 0) => &["", "", "..iiiii..iiiii", ".iikkkii.ikkki", ".ikkrkki.krrrk", ".ikrrrki.krork", ".ikkrkki.krrrk", ".iikkkii.ikkki", "..iiiii..iiiii", "", "..iiiiiiiiiiii", "..igggggggggi", "..iiiiiiiiiiii"],
        (POSTE_CUISINIER, _) => &["", "", "..LlLlLlLlLlLl", "..gggggggggggg", "..ikkkkkkkkkki", "..ikroroorokki", "..ikoyoyyoyoki", "..ikyyoyyoyyki", "..ikkkkkkkkkki", "..iiiiiLLiiiii", "..igggggggggggi", "..igiiiiiiiigi", "..igggggggggggi"],
        _ => return corps,
    };
    let v: Vec<String> = dessin.iter().map(|r| format!("{:.<16}", r.chars().take(16).collect::<String>())).chain(std::iter::repeat_n(".".repeat(16), 16 - dessin.len().min(16))).take(16).collect();
    corps.over(&art::sprite(&v, &pal, N))
}

// ---------------------------------------------------------------- les objets

/// Un petit tas de grains : `a` clair, `b` moyen, `c` sombre.
pub(crate) const GRAINS: [&str; 9] = ["......ab", "....ab.bc.ab", "...abc.abc.bc", "..ab.abc.abc", ".abc.bc.ab.bc", "..bc.ab.abc.ab", "...ab.abc.abc", "....bc.bc.bc", "......ab"];
/// Une piece de viande : `g` le gras, `a` clair, `b` moyen, `c` sombre, `o` l'os.
pub(crate) const STEAK: [&str; 11] = ["....gggg", "..ggaaaagg", ".gaaababaagg", ".gabbbaabbbag", "gaabaoobbaabcg", "gabbooobabbbcg", "gabaaobbbabcc", ".gabbbabbbbcg", "..gcbbbbbccg", "...ggccccgg", ".....gggg"];
const COTE: [&str; 11] = [".......gggg", ".....ggaaagg", "....gaababbag", "...gaabbbabcg", "..gabbabbbbcg", ".oogabbbabcg", "oOOogcbbbcg", "oOo.ogcccg", ".ooOo.gg", "..ooOo", "....oo"];
pub(crate) const CUISSE: [&str; 12] = ["...aaaa", "..aaabbba", ".aababbbbb", ".aabbbbabbc", ".abbabbbbbc", ".bbbbbbabbc", "..bbabbbbccO", "...cbbbbcc.OO", "....cccc.OOO", "........OOo", "........Oo", "..........o"];
pub(crate) const FILET: [&str; 10] = ["..........aaa", "......aaaabbba", "...aaabbabbbbc", ".aaabbbbbbabc", "aabbbabbbbbcc", "abbabbbbabbc", "abbbbbabbcc", "cbbbabbbcc", ".ccbbbcc", "...ccc"];

pub(crate) fn viande(m: &[&str], cuite: bool, cru: [u32; 3], grille: [u32; 3]) -> Art {
    let t = if cuite { grille } else { cru };
    image(m, &[('a', t[0]), ('b', t[1]), ('c', t[2]), ('g', if cuite { 0xE0B070 } else { 0xF6DCC8 }), ('o', 0xD8CCB0), ('O', 0xF8F2E0)])
}

/// Une peau tendue : clair, bord, ombre.
pub(crate) fn pelure(t: [u32; 3]) -> Art {
    image(&[".bb........bb", ".bab.bbbb.bab", "..babaaaabab", "..baaaacaaab", ".baacaaaaaab", ".baaaaaacaab", ".baaaaaaaaac", ".bacaaaaaaac", ".baaaacaaaac", "..baaaaaaac", "..bacccccac", ".bac.....cab", ".bb.......cc"], &[('a', t[0]), ('b', t[1]), ('c', t[2])])
}

fn objet(id: u32) -> Art {
    if id == ap::MULTIMETRE {
        return crate::pixel_science::multimetre();
    }
    if id == ap::ANALYSEUR {
        return crate::pixel_science::analyseur();
    }
    if id == ap::OSCILLOSCOPE {
        return crate::pixel_science::oscilloscope();
    }
    if id == ap::CLE_MECANICIEN {
        return crate::pixel_science::cle();
    }
    if id == ap::COURROIE {
        return crate::pixel_science::courroie();
    }
    if id == ap::OUVRAGE {
        return crate::pixel_science::ouvrage();
    }
    if id == ap::LOT {
        return crate::pixel_science::lot(false);
    }
    if id == ap::BROUETTE {
        return crate::pixel_science::brouette();
    }
    if id == ap::CHARRETTE {
        return crate::pixel_science::charrette();
    }
    if id == ap::CHUTE {
        return crate::pixel_science::chute();
    }
    if let Some(a) = crate::pixel_terre::objet(id) {
        return a;
    }
    if let Some(a) = crate::pixel_suisse_gens::objet(id).or_else(|| crate::pixel_suisse_legendes::objet(id)).or_else(|| crate::pixel_suisse_terre::objet(id)).or_else(|| crate::pixel_usa_terre::objet(id)).or_else(|| crate::pixel_usa_gens::objet(id)).or_else(|| crate::pixel_usa_legende::objet(id)).or_else(|| crate::pixel_suisse_objets::objet(id)) {
        return a;
    }
    use ap::*;
    let grains = |a: u32, b: u32, c: u32| image(&GRAINS, &[('a', a), ('b', b), ('c', c)]);
    let bois_fer: Gamme = vec![('b', 0x5A3E28), ('m', 0x7E5A3A), ('n', 0xA67C50), ('c', 0xC89E6C), ('k', 0x3A3E46), ('i', 0x6A727C), ('g', 0x98A2AC), ('l', 0xC8D0D8), ('L', 0xF0F4F8), ('r', 0xB03A2C), ('w', 0xF2EEE2), ('e', 0xD0C4A6), ('y', 0xE8C04A), ('o', 0xB8862C), ('t', 0x36B8AE), ('T', 0x7CE4D6), ('z', 0x8A5A34)];
    match id {
        TURQUOISE => image(&["......aaa", "....aabbbaa", "...abbbcbbba", "..abbmbbbbbbc", "..abmbbbbmbbc", ".abbmbbbmbbbcc", ".abbbmbbmbbbbc", "..bbbbmmbbbcc", "..cbbbmbbbbc", "...ccbbbbcc", ".....cccc"], &[('a', 0x9AF0E4), ('b', 0x3CBCB2), ('c', 0x1F7E78), ('m', 0x6E4A2C)]),
        BORAX => image(&[".....a", "....aab...a", "....abb..aab", "..a.abc..abb", ".aababc.aabbc", ".abbabcaabbbc", ".abbabcabbbcc", "aabbabcabbbcc", "abbbbbbbbbccd", "cbbbbbbbbccd", ".ccccccccdd"], &[('a', 0xFFFFFF), ('b', 0xE8E6DC), ('c', 0xC8C4B4), ('d', 0xA49E8C)]),
        SEL => grains(0xFFFFFF, 0xECEAE6, 0xC4C2C0),
        PETROLE => image(&["......kk", ".....kLLk", "......kk", "....kkkkkk", "...kgggggkk", "..kgsssssskk", "..kgsspssskk", "..kgspqpsskk", "..kgsspssskk", "..kgsssssskk", "..kgsssssskk", "...kkkkkkkk"], &[('k', 0x2A2C32), ('g', 0x8A949E), ('L', 0xB0B8C0), ('s', 0x1A181E), ('p', 0x4A3A6A), ('q', 0x3A7A84)]),
        DOLLAR => image(&[".....kkkkkk", "...kkaaaaaakk", "..kaabbbbbbbck", "..kabbaaabbbck", ".kabbabbbbbbcck", ".kabbbaabbbbcck", ".kabbbbbabbbcck", ".kabbaaabbbbcck", "..kabbabbbbbck", "..kabbbbbbbcck", "...kkccccccckk", ".....kkkkkk"], &[('k', 0x5A6068), ('a', 0xFFFFFF), ('b', 0xC8CED6), ('c', 0x8E96A0)]),
        GRAINS_MAIS => grains(0xFFE684, 0xF0C030, 0xC08A1C),
        HARICOTS => grains(0xE09080, 0xA83C34, 0x6E2220),
        GRAINES_COURGE => grains(0xFFF8E0, 0xE8D8A8, 0xB8A06A),
        GRAINS_BLE => grains(0xF4DC98, 0xD8B054, 0xA67C2C),
        GRAINES_COTON => grains(0xE8E2D4, 0x9A8468, 0x5E4A36),
        GRAINES_TOURNESOL => grains(0xE8E4DC, 0x55504C, 0x2A2624),
        EPI_MAIS => image(&["...........yy", "..........yoyy", ".........yyoyo", "........yoyyoy", ".......yyoyyo", "......yoyyoyv", ".....uyyoyyv", "....uuoyyovv", "...vuuuyovvu", "..vvuuuuvvu", "..vuuvvvuu", ".vuuvuuu", ".tuuu", "tt"], &[('y', 0xFFDA4A), ('o', 0xE0A828), ('u', 0x6A9C44), ('v', 0x9CCB68), ('t', 0x4C7A32)]),
        COURGE_FRUIT => image(&["........tt", ".......tt", "......st", "....aassaa", "...aabbcbbb", "..aabcbbcbbd", "..abbcbbcbdd", "..abbcbbcbbd", "..abbcbbcbdd", "..bbbcbbcbdd", "...bbcbbcdd", "....dddddd"], &[('a', 0xFFC85C), ('b', 0xF0982C), ('c', 0xC86E1C), ('d', 0xA85418), ('s', 0x6A8A3C), ('t', 0x4A6A2C)]),
        GERBE_BLE => image(&["..g.g..g.g.g", ".gog.gog.gogg", "..ogogogogog", "..gogogogogo", "...ogogogog", "....ttutut", ".....tutu", ".....rrrr", ".....rrrr", "....tutut", "...tuttutu", "..tut.tu.tut", ".tu...tu..ut"], &[('g', 0xF8E088), ('o', 0xD0A038), ('t', 0xC49A3C), ('u', 0xE0BC58), ('r', 0xA03A2C)]),
        COTON_FIL => image(&["......ww", "....wwwwww", "...wwxwwwxw", "..wwwwwxwwww", "..wxwwwwwwxw", "..wwwxwwxwwx", "...xwwwwwwx", "..bbxxwwxxbb", "...bbbxxbbb", ".....bbbb", "......bb", "......bt", ".......t"], &[('w', 0xFFFFFF), ('x', 0xDCDAD2), ('b', 0x8A6038), ('t', 0x5E4024)]),
        TOPINAMBOUR_TUBERCULE | TOPINAMBOUR_CUIT => {
            let t = if id == TOPINAMBOUR_CUIT { [0xE8B878, 0xC08848, 0x84562A] } else { [0xE4BCA8, 0xC49080, 0x8E5E54] };
            image(&["....aa", "...aabb...a", "...abbba.ab", "..aabbbbabbb", ".aabbcbbbbbc", ".abbbbbbbcbc", ".abcbbbbbbbcc", "..bbbbcbbbbbc", "..cbbbbbcbcc", "...ccbbbbcc", "..cbbccccbb", "...cc....cc"], &[('a', t[0]), ('b', t[1]), ('c', t[2])])
        }
        PAIN => image(&["......aaaa", "....aabbbbaa", "..aabccbbbbba", ".aabbbccbbbbbc", "aabccbbbbccbbc", "abbbccbbbbccbc", "abbbbbbccbbbbc", "cbbbbbbbccbbcc", ".ccbbbbbbbccc", "...cccccccc"], &[('a', 0xF0C888), ('b', 0xD09850), ('c', 0x9A6428)]),
        PAIN_MAIS => image(&["....aaaaaaa", "...aaaaaaaaab", "..aaabaaaabbc", ".aaaaaaabaabcc", "aaabaaaaaaabcc", "bbbbbbbbbbbccc", "ycyyyycyyybccc", "yyyycyyyyybcc", "yycyyyyycybc", "bbbbbbbbbbb"], &[('a', 0xF2C050), ('b', 0xC8882C), ('c', 0x9A641E), ('y', 0xFFE28A)]),
        MAIS_GRILLE => image(&["...........yy", "..........yoky", ".........ykoyo", "........yoyyky", ".......kyoyyo", "......yoykoy", ".....yyoyyo", "....ykoyyk", "...yyoyko", "...noyyo", "..nn.yo", ".nn", "nn"], &[('y', 0xF8C43A), ('o', 0xD08A20), ('k', 0x7A4A1C), ('n', 0xC8A468)]),
        COURGE_ROTIE => image(&["", "..dd......dd", ".daad....daad", ".daabddddbaad", ".daabbaabbaac", "..dabaaaabac", "..dabaayabac", "...dbayaabc", "...dcbaabcc", "....dcbbcd", ".....dccd", "......dd"], &[('a', 0xFFB850), ('b', 0xE08A28), ('c', 0xB05E1A), ('d', 0x7C4418), ('y', 0xFFE8A0)]),
        SOUPE_TROIS_SOEURS => image(&["", "", "...yoyrygoyy", "..yogyyoyryog", ".bboyrygoyyobb", ".bnbbbbbbbbbmb", ".bnnnnnnnnnmmb", "..bnnnnnnnmmb", "..bnnnnnnmmmb", "...bnnnnmmmb", "....bbmmmbb", "......bbb"], &[('y', 0xF4C84A), ('o', 0xE08A30), ('r', 0xA83C34), ('g', 0x6A9C44), ('b', 0x5A3E28), ('n', 0xB88A58), ('m', 0x8A6038)]),
        BOEUF_CRU | BOEUF_GRILLE => viande(&STEAK, id == BOEUF_GRILLE, [0xE87068, 0xC84440, 0x98282C], [0xA86A3C, 0x7E4826, 0x563018]),
        PORC_CRU | PORC_GRILLE => viande(&COTE, id == PORC_GRILLE, [0xF8B4A8, 0xEC8E88, 0xC8666A], [0xE0A868, 0xC08444, 0x8A5628]),
        DINDE_CRUE | DINDE_ROTIE => viande(&CUISSE, id == DINDE_ROTIE, [0xF8D4C0, 0xECB09C, 0xC88474], [0xE8A04C, 0xC0702A, 0x8A4618]),
        BISON_CRU | BISON_GRILLE => viande(&FILET, id == BISON_GRILLE, [0xC84C48, 0x9C2C30, 0x6A1A22], [0x8E5630, 0x643A20, 0x422412]),
        CUIR_BISON => pelure([0x7A5030, 0xA47448, 0x4E3018]),
        LASSO => image(&["....eeeeee", "..eeoo..ooee", ".eeo......oee", ".eo........oe", "eeo........oee", "eo..........oe", "eeo........oee", ".eo........oe", ".eeo......oee", "..eeoo..ooee", "....eeeeeoo", "..........oe", "...........oee", ".............e"], &[('e', 0xE0C088), ('o', 0xA67C44)]),
        BATEE => image(&["", "", "....kkkkkk", "..kkllllllkk", ".klggggggggik", "klggiiiiiiggik", "kggiiyiiiiigik", "kggiiiiyiiigik", "kiggiiyiyiggik", ".kigggggggiik", "..kkiiiiiikk", "....kkkkkk"], &[('k', 0x3A3E46), ('l', 0xC8D0D8), ('g', 0x98A2AC), ('i', 0x6A727C), ('y', 0xFFD84A)]),
        HACHE_BUCHERON => image(&["......Ll", ".....LllgL", "....LllgggL", "...Lllggggin", "...Llgg.gnnn", "...Ll...nnm", "....L..nnm", "......nnm", ".....nnm", "....nnm", "...nnm", "..nnm", ".rrm", "rrm", ".r"], &bois_fer),
        TOMAHAWK => image(&["", ".......ll", "......Llgg", ".....Llggin", ".....Lgg.nn", ".....L..nnz", ".......nnz", "......nnr", ".....nnr.w", "....nnm.ww", "...nnm..we", "..nnm...e", "..nm"], &bois_fer),
        COUTEAU => image(&["............L", "...........LL", "..........Llg", ".........Llg", "........Llg", ".......Llg", "......Llg", ".....Llg", "...yyLg", "...oyy", "..mn.o", ".mnm", "mnm", "mm"], &bois_fer),
        HARPON => image(&["...........LLL", "............lL", ".........L.l.L", ".........lln", "..........nm", ".........nm.", "........em", ".......ene", "......nme", ".....nm..e", "....nm...e", "...nm...ee", "..nm...e", ".nm...ee", "nm"], &bois_fer),
        BATTE | BATTE_LAQUEE => {
            let t = if id == BATTE { [0xE0B888, 0xB88050, 0x84542E, 0xE8E0D0, 0xB8A888] } else { [0xE04A38, 0xA82420, 0x681014, 0xF0C850, 0xB8862C] };
            image(&["...........aa", "..........aabb", ".........aabbc", "........aabbc", ".......aabbc", "......aabbc", "......abbc", ".....abbc", "....abbc", "....abc", "...wbc", "..wxc", ".wxw", "bxw", "bbb", ".b"], &[('a', t[0]), ('b', t[1]), ('c', t[2]), ('w', t[3]), ('x', t[4])])
        }
        BOUSSOLE_RIVES => image(&[".....yyyyyy", "...yytttttoyy", "..yttwwwwwttoy", "..ytwwwrwwwtoo", ".ytwwwwrwwwwtoo", ".ytwwwrrwwwwtoo", ".ytwwwrpbwwwtoo", ".ytwwwwbbwwwtoo", "..ytwwwbwwwtoo", "..yttwwbwwttoo", "...ootttttooo", ".....oooooo"], &[('y', 0xF0D070), ('o', 0xA87828), ('t', 0x36B8AE), ('w', 0xF6F2E4), ('r', 0xC8382A), ('b', 0x34508E), ('p', 0x8A5AD0)]),
        ATLAS => image(&["", "..bbbbbbbbbbb", ".bccccccccccbe", ".bcyyyyyyyycbe", ".bcyggZZggycbe", ".bcyggZgggycbe", ".bcyZZZrggycbe", ".bcygZZZggycbe", ".bcygggZZZycbe", ".bcyyyyyyyycbe", ".bccccccccccbe", "..beeeeeeeeeee", "..bbbbbbbbbbb"], &[('b', 0x4E3018), ('c', 0x7A5030), ('y', 0xE8C04A), ('g', 0x9CB868), ('Z', 0x6AA8D0), ('r', 0xC8382A), ('e', 0xF0E8D0)]),
        SAC_COUCHAGE => image(&["", "", "", "...wwwwwwwwww", "..wxwzzzzzzzzq", ".wxxxwzzzrzzzqq", ".wxoxwzzzrzzzqq", ".wxxxwzzzrzzzqq", ".wxoxwzzzrzzzqq", ".wxxxwzzzrzzqqq", "..wwwqqqqrqqqq", "...qqqqqqqqqq"], &[('w', 0xF6F2E4), ('x', 0xDCD4BC), ('o', 0xA89868), ('z', 0xC8B060), ('q', 0x94803C), ('r', 0x8A3A28)]),
        SOUDURE => image(&["......LLL", ".....LlgL...b", "....Llgg...bn", "...Llgg...bn", "..Lgg....bn", "........bn", ".....kkkbkkk", "....kwweewwgk", "....kwewwewgk", "....kgwwwwggk", "....kiggggiik", ".....kiiiiik", "......kkkkk"], &[('L', 0xD6E0F4), ('l', 0x8AA0D0), ('g', 0x566CA8), ('k', 0x3A3E46), ('i', 0x6A727C), ('w', 0xFFFFFF), ('e', 0xE0DCD0), ('b', 0x5A3E28), ('n', 0xA67C50)]),
        POP_CORN => image(&["...ww..ww", "..wwxwwxww.w", ".wxwwwywwwxww", ".wwwywwwwywwx", "..wywwxwwwwy", "..rwrwrwrwrw", "..rwrwrwrwrw", "..rwrwrwrwrw", "...wrwrwrwr", "...wrwrwrwr", "...wrwrwrwr", "....rrrrrr"], &[('w', 0xFFFBF0), ('x', 0xE8DCC0), ('y', 0xF4C84A), ('r', 0x8A3A28)]),
        PEMMICAN => image(&["", "..eeeeeeeeee", ".eabbrabbabbe", ".ebbabbbrbbae", ".earbbabbbbbc", ".ebbbbrbabbac", ".ebabbbbbbrbc", "..cccccccccc", "...eabbrabbe", "...ebbabbbrc", "....cccccccc"], &[('a', 0xC89058), ('b', 0x8E5630), ('c', 0x52301A), ('e', 0xE4C898), ('r', 0xB0282E)]),
        _ => image(&["........g", ".......gG", "..aa..g.g", ".abbc.g..aa", ".bbbcg..abbc", ".bbccaa.bbbc", "..ccabbcbbcc", "....bbbc.cc", ".aa.bbcc", "abbc.cc.aa", "bbbc...abbc", "bbcc...bbbc", ".cc....bbcc", "........cc"], &[('a', 0xF08088), ('b', 0xC8282E), ('c', 0x84161E), ('g', 0x4C7A32), ('G', 0x7CAC50)]),
    }
}

/// Une barque, dans le bois de son essence ; avec sa malle.
fn barque(e: w::Essence, malle: bool) -> Art {
    let [a, b, c, d] = planches(e).unwrap_or([0x6E4E32, 0x8C6844, 0xA88258, 0x7C5A3A]);
    let pal = [('a', a), ('b', b), ('c', c), ('d', d), ('k', shade(a, 0.6)), ('m', 0x6E4630), ('M', 0x9A6A42), ('y', 0xE8C04A)];
    let coque: &[&str] = if malle {
        &["", "", ".....mmmmmm", ".....MMMMMm", "c....mmyymm..cc", "cc...MMyyMm..cc", "cbcccmmmmmmccbc", "ckkkkkkkkkkkkbc", ".cbbbbbbbbbbbba", ".cbbdbbbbdbbbaa", "..cbbbbbbbbbaa", "...aaaaaaaaaa"]
    } else {
        &["...........cb", "..........cb", ".........cb", "c.......cb...cc", "cc.....cb....cc", "cbccccccbcccccb", "ckkkkkcbkkkkkbc", ".cbbbbcbbbbbbba", ".cbbdbbbbdbbbaa", "..cbbbbbbbbbaa", "...aaaaaaaaaa"]
    };
    image(coque, &pal)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toutes les textures que les blocs et les objets des USA demandent (ceux des autres pays ont leurs essais).
    fn toutes() -> Vec<(String, Tile)> {
        let mut v = Vec::new();
        for b in ap::blocs().filter(|b| ap::neuf(*b).is_none_or(|n| n.pays == "usa")) {
            for m in if ap::culture_de(b) || ap::poste_de(b) || ap::haute(b) { 0..64u8 } else { 0..1 } {
                for f in 0..6 {
                    let t = shared::blocks::tile(b, m, f);
                    if t >= ap::T_BOIS {
                        v.push((format!("{}:{m}:{f}", shared::items::name(b)), t));
                    }
                }
            }
            v.push((shared::items::name(b), shared::items::icon(b)));
        }
        v.extend(ap::objets().filter(|id| *id < ap::ELEMENTS && ap::objet_de(*id).is_none_or(|o| o.pays == "usa")).map(|id| (shared::items::name(id), shared::items::icon(id))));
        // Les elements et les mineraux ont leur essai (`pixel_cristaux`).
        // L'ema d'une bete se peint comme ceux du Japon, dans l'atlas du jeu.
        v.retain(|x| x.1 >= ap::T_BOIS);
        v.sort_by_key(|x| x.1);
        v.dedup_by_key(|x| x.1);
        v
    }

    /// Chaque texture demandee se dessine ; celles des cubes couvrent leur case, les plantes et les objets se
    /// detourent, et deux objets ne se confondent pas.
    #[test]
    fn chaque_texture_des_usa_se_dessine() {
        let mut vues = std::collections::HashMap::new();
        for (nom, t) in toutes() {
            let a = art(t).unwrap_or_else(|| panic!("{nom} : la texture {t:#x} manque"));
            let pleins = a.px.iter().filter(|p| **p != 0).count();
            let decoupe = t >= ap::T_OBJETS;
            assert!(pleins > 8, "{nom} : {pleins} pixels");
            if decoupe {
                assert!((150..820).contains(&pleins), "{nom} : {pleins} pixels");
                if let Some(autre) = vues.insert(a.px.clone(), nom.clone()) {
                    panic!("{nom} ressemble a {autre}");
                }
            }
            let tons: std::collections::HashSet<_> = a.px.iter().collect();
            assert!(tons.len() >= 3, "{nom} : un aplat");
        }
    }

    /// La planche, pour la regarder : `cargo test -p client --lib -- --ignored planche_des_usa`.
    #[test]
    #[ignore]
    fn planche_des_usa() {
        let v = toutes();
        for (part, filtre) in [("bois", ap::T_BOIS..ap::T_PIERRES), ("pierres", ap::T_PIERRES..ap::T_BLOCS), ("blocs", ap::T_BLOCS..ap::T_OBJETS), ("objets", ap::T_OBJETS..u32::MAX)] {
            let l: Vec<Tile> = v.iter().map(|x| x.1).filter(|t| filtre.contains(t)).collect();
            let (col, cote) = (16usize, 72usize);
            let (w, h) = (col * cote, l.len().div_ceil(col) * cote);
            let mut img = vec![46u8; w * h * 4];
            img.chunks_mut(4).for_each(|p| p[3] = 255);
            for (k, t) in l.iter().enumerate() {
                let a = art(*t).unwrap();
                for y in 0..64 {
                    for x in 0..64 {
                        let c = a.px[y / 2 * N + x / 2];
                        if c != 0 {
                            let o = ((k / col * cote + 4 + y) * w + k % col * cote + 4 + x) * 4;
                            img[o..o + 3].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
                        }
                    }
                }
            }
            let f = std::env::temp_dir().join(format!("usa_{part}.png"));
            assert!(crate::gfx::save_png(&f, &img, w as u32, h as u32));
            println!("{}", f.display());
        }
    }
}
