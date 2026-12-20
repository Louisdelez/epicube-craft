//! Les textures de la cinquieme etape des USA : la maison, la ville, les machines, les plats, les habits et les fetes.
//! Memes regles que `pixel_usa`, dont elles prennent les outils. Un meuble emprunte l'essentiel de sa peau aux blocs du
//! jeu (`shared::usa::meubles`) : on ne dessine ici que ce qui n'est qu'a lui.
use crate::pixel_usa::{image, plante, N};
use crate::pixel_usa_terre::bol;
use crate::pixels::art::{self, noise, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

/// Un mur de la ville ; None si cette famille n'est pas d'ici.
pub fn mur(fam: usize, f: Tile) -> Option<Art> {
    use shared::ishi::*;
    let graine = 12000 + fam as u32 * 8 + f;
    let pierre = |c: u32| vec![('j', shade(c, 0.62)), ('d', shade(c, 0.82)), ('a', shade(c, 0.9)), ('b', c), ('c', shade(c, 1.2))];
    Some(match fam {
        // Le beton : lisse, les traces des planches du coffrage.
        BETON => shape(N, graine, true, move |x, y| {
            let n = noise(x / 32.0, y / 32.0, 4, graine);
            let joint = f == 1 && y.rem_euclid(16.0) < 1.0;
            let trou = f == 1 && (x - 8.0).abs() < 1.1 && (y.rem_euclid(16.0) - 8.0).abs() < 1.1;
            let c = if joint || trou { 0x8C8A84 } else if n > 0.62 { 0xBEBCB4 } else if n > 0.36 { 0xB0AEA6 } else { 0xA4A29A };
            pxh(c, G::Fine, if joint || trou { 0.1 } else { 0.4 + n * 0.3 }, 0.0)
        }),
        BRIQUE_BRUNE => art::bricks(&RANGS, &vec![('j', 0x9C8C78), ('d', 0x4A2E24), ('a', 0x553628), ('b', 0x684432), ('c', 0x7E563E)], N, graine),
        GRANITE_NOIR => shape(N, graine, true, move |x, y| {
            let r = rnd(x as i32 / 2, y as i32 / 2, graine);
            let reflet = (x + y).rem_euclid(32.0) < 3.0;
            pxh(if r > 0.94 { 0x7A8290 } else if reflet { 0x4C5462 } else if r < 0.2 { 0x1C2028 } else { 0x2A2F3A }, G::Flat, 0.5, 0.6)
        }),
        CARREAUX_METRO => art::bricks(&RANGS, &vec![('j', 0xA8ACA4), ('d', 0xD6DCD4), ('a', 0xDDE2DA), ('b', 0xF0F2EC), ('c', 0xFFFFFF)], N, graine),
        // La terre cuite vernissee : de grands carreaux vert d'eau, un filet d'or.
        TERRE_CUITE if f == 1 => shape(N, graine, true, move |x, y| {
            let (l, h) = (x.rem_euclid(16.0), y.rem_euclid(16.0));
            let d = (l - 7.5).abs() + (h - 7.5).abs();
            let c = if l < 1.0 || h < 1.0 { 0x2E5A54 } else if (d - 5.0).abs() < 0.8 { 0xE2BC5C } else if l < 2.0 || h < 2.0 { 0x9CD6C4 } else if d < 4.0 { 0x58A896 } else { 0x70BCA8 };
            pxh(c, G::Flat, if l < 1.0 || h < 1.0 { 0.1 } else { 0.6 }, 0.5)
        }),
        TERRE_CUITE => art::bricks(&GRANDS, &pierre(0x70BCA8), N, graine),
        _ => return None,
    })
}

const RANGS: [&str; 16] = [
    "jjjjjjjjjjjjjjjj", "ccccccjcccccccjc", "bbbbbbjcbbbbbbjc", "aaaaaajaaaaaaaja", "jjjjjjjjjjjjjjjj", "ccjcccccccjccccc", "bbjcbbbbbbjcbbbb", "aajaaaaaaajaaaaa",
    "jjjjjjjjjjjjjjjj", "ccccccjcccccccjc", "bbbbbbjcbbbbbbjc", "aaaaaajaaaaaaaja", "jjjjjjjjjjjjjjjj", "ccjcccccccjccccc", "bbjcbbbbbbjcbbbb", "aajaaaaaaajaaaaa",
];
const GRANDS: [&str; 16] = [
    "jjjjjjjjjjjjjjjj", "jccccccjjccccccj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jaaaaaajjaaaaaaj", "jjjjjjjjjjjjjjjj",
    "jjjjjjjjjjjjjjjj", "jccccccjjccccccj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jcbbbbajjcbbbbaj", "jaaaaaajjaaaaaaj", "jjjjjjjjjjjjjjjj",
];

/// De l'eau ou un liquide calme : des reflets couches.
fn liquide(t: [u32; 3], bulles: Option<u32>, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        if let Some(c) = bulles {
            let (i, j) = ((x / 5.0) as i32, (y / 5.0) as i32);
            let (cx, cy) = (i as f32 * 5.0 + 1.0 + rnd(i, j, graine) * 3.0, j as f32 * 5.0 + 1.0 + rnd(j, i, graine + 1) * 3.0);
            if rnd(i, j, graine + 2) > 0.45 && (x - cx).hypot(y - cy) < 1.8 {
                return pxh(c, G::Flat, 0.9, 0.5);
            }
        }
        let n = noise(x / 64.0, y / 16.0, 4, graine);
        pxh(if n > 0.64 { t[2] } else if n > 0.4 { t[1] } else { t[0] }, G::Flat, 0.4, 0.6)
    })
}

/// Un verre qui brule : le coeur blanc, l'ambre, le bord.
fn lueur(t: [u32; 3], barres: bool) -> Art {
    shape(N, 3, false, move |x, y| {
        let (dx, dy) = ((x - 15.5).abs() / 16.0, (y - 15.5).abs() / 16.0);
        let d = dx.max(dy * 0.8);
        if barres && (x < 1.0 || x > 30.0 || y < 1.0 || y > 30.0) {
            return pxh(0x2E2A28, G::Flat, 0.2, 0.0);
        }
        pxh(if d < 0.35 { t[2] } else if d < 0.7 { t[1] } else { t[0] }, G::Flat, 0.5, 0.2)
    })
}

/// La gueule d'un foyer : une porte de fonte, ses fentes noires ou rouges.
fn porte_de_foyer(feu: bool, graine: u32) -> Art {
    shape(N, graine, false, move |x, y| {
        let bord = x.min(31.0 - x).min(y).min(31.0 - y);
        let fente = (6.0..26.0).contains(&x) && (9.0..25.0).contains(&y) && y.rem_euclid(6.0) < 3.0;
        if fente {
            let t = rnd(x as i32 / 2, y as i32 / 2, graine);
            return pxh(if !feu { 0x0E0C0E } else if t > 0.6 { 0xFFE070 } else if t > 0.25 { 0xFF9030 } else { 0xD84818 }, G::Flat, 0.2, 0.0);
        }
        if (14.0..18.0).contains(&x) && (4.0..6.0).contains(&y) {
            return pxh(0xC8A050, G::Flat, 0.9, 0.5);
        }
        pxh(if bord < 1.0 { 0x1C1A1E } else if bord < 2.0 { 0x5A565E } else { 0x3A363E }, G::Metal, 0.5, 0.2)
    })
}

/// Une enseigne au neon : des tubes qui dessinent un signe, sur un fond sombre.
fn neon(c: u32, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = ((x - 15.5).abs(), (y - 15.5).abs());
        // Un eventail de rayons dans un cadre : le signe des facades art deco.
        let cadre = (u.max(v) - 13.0).abs();
        let losange = (u + v * 0.8 - 8.0).abs();
        let barre = if v < 1.0 && u < 5.0 { 0.0 } else { 9.0 };
        let d = cadre.min(losange).min(barre);
        let col = if d < 0.8 { 0xFFFFFF } else if d < 1.8 { c } else if d < 3.0 { shade(c, 0.45) } else { 0x1A1620 };
        pxh(col, G::Flat, if d < 1.8 { 0.9 } else { 0.2 }, 0.3)
    })
}

/// Un vitrail : des pieces de verre dans leurs plombs.
fn vitrail(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, false, move |x, y| {
        let (u, v) = (x - 15.5, y - 31.5);
        let (d, a) = (u.hypot(v), u.atan2(-v));
        let bord = x < 1.0 || x > 30.0 || y < 1.0 || y > 30.0;
        let rayon = (a * 5.0).rem_euclid(1.0);
        let anneau = [10.0, 19.0, 28.0].iter().any(|r| (d - r).abs() < 0.7);
        if bord || anneau || (d > 10.0 && rayon.min(1.0 - rayon) * d < 2.6) {
            return pxh(0x2A2630, G::Flat, 0.9, 0.2);
        }
        let k = (a * 5.0).floor() as i32 + if d < 10.0 { 0 } else if d < 19.0 { 1 } else if d < 28.0 { 2 } else { 3 };
        pxh(t[k.rem_euclid(3) as usize], G::Flat, 0.4, 0.4)
    })
}

/// Une texture de bloc ; None si ce bloc n'est pas d'ici.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let graine = 11000 + (b - BLOCS) * 16 + f;
    Some(match (b, f) {
        // Le balancier de laiton derriere sa vitre.
        (HORLOGE_HAUTE, 0) => shape(N, graine, false, |x, y| {
            let bord = x.min(31.0 - x);
            let d = (x - 15.5).hypot(y - 20.0);
            let c = if bord < 4.0 { 0x5A3A24 } else if bord < 5.0 { 0x2E1C12 } else if d < 4.5 { if d < 3.0 && x < 15.0 { 0xFFE8A0 } else { 0xD8A840 } } else if (x - 15.5).abs() < 1.0 && y < 18.0 { 0xD8A840 } else { 0x241A18 };
            pxh(c, G::Flat, 0.5, if d < 4.5 { 0.6 } else { 0.1 })
        }),
        (HORLOGE_HAUTE, _) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 15.5);
            let d = u.hypot(v);
            let heure = (v.atan2(u) / std::f32::consts::TAU * 12.0).rem_euclid(1.0);
            let aiguille = (u.abs() < 1.0 && (-9.0..1.0).contains(&v)) || (v.abs() < 1.0 && (-1.0..6.0).contains(&u));
            let c = if d > 15.0 { 0x5A3A24 } else if d > 13.2 { 0xD8A840 } else if aiguille { 0x1E1A1E } else if d > 10.2 && d < 12.5 && heure.min(1.0 - heure) < 0.12 { 0x3A2E2A } else { 0xF6EED8 };
            pxh(c, G::Flat, if d > 13.2 { 0.8 } else { 0.4 }, 0.2)
        }),
        (BAIGNOIRE, _) => liquide([0x7CB8D0, 0x98D0E0, 0xC4E8F0], Some(0xFFFFFF), graine),
        (ABREUVOIR, _) => liquide([0x3C6E94, 0x5088B0, 0x86B8D4], None, graine),
        (LAMPE_PETROLE, _) => lueur([0xE08030, 0xFFC860, 0xFFF8D0], false),
        (REVERBERE, _) => lueur([0xF0A848, 0xFFD88A, 0xFFF8DC], true),
        (PLAFONNIER, _) => shape(N, graine, false, |x, y| {
            let r = x.rem_euclid(8.0);
            pxh(if r < 1.0 || y.rem_euclid(16.0) < 1.0 { 0xC89A48 } else if r < 4.0 { 0xFFF6D8 } else { 0xFFE6AC }, G::Flat, 0.5, 0.3)
        }),
        (BOITE_LETTRES, _) => shape(N, graine, false, |x, y| {
            let bord = x.min(31.0 - x).min(y).min(31.0 - y);
            let lettre = (9.0..23.0).contains(&x) && (13.0..22.0).contains(&y);
            let rabat = lettre && ((x - 15.5).abs() - (y - 13.0)).abs() < 0.9 && y < 19.0;
            pxh(if bord < 1.0 { 0x3A4458 } else if rabat { 0x5A6A84 } else if lettre { 0xF2EEE2 } else if bord < 2.0 { 0xA8B4C8 } else { 0x7A88A0 }, G::Flat, 0.5, 0.2)
        }),
        // Le coq, en tole decoupee.
        (GIROUETTE, _) => image(
            &["", "..........rr", ".kk......rrrr", ".kkk.....kkk", "kkkkk...kkykk", "k.kkkk..kkkkkyy", "..kkkkkkkkkrr", ".kkkkkkkkkkr", "..kkkkkkkkk", "...kkkkkkk", "....kkkkk", ".......k", ".......k", "..............kk", "kkkkkkkkkkkkkkkk", "..............kk"],
            &[('k', 0x4A3A2C), ('r', 0xB8382C), ('y', 0xE8B840)],
        ),
        (EPOUVANTAIL, _) => plante(&["", "", "..kk......kk", ".kyyk....kyyk", "..kk......kk", "", "......kk", "......yk", "", ".k..........k", ".kk.kk..kk.kk", "..kykkyykkyk", "...kk.kk.kk", "", "", ""], &[('k', 0x2A1408), ('y', 0xFFC848)]),
        (ROUE_CHARIOT, _) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 15.5);
            let (d, a) = (u.hypot(v), v.atan2(u));
            let r = (a / std::f32::consts::TAU * 8.0).rem_euclid(1.0);
            let rai = r.min(1.0 - r) * d * 0.785 < 1.1;
            let c = if d > 15.6 { return None } else if d > 14.4 { 0x5A5C62 } else if d > 11.8 { if u + v < 0.0 { 0x9A7448 } else { 0x7A5834 } } else if d < 3.6 { 0x5A3E24 } else if rai { 0x8A6438 } else { return None };
            pxh(c, G::WoodV, 0.7, 0.0)
        }),
        (CLOTURE_RANCH, _) => shape(N, graine, true, move |x, y| {
            let n = noise(x / 8.0, y / 64.0, 8, graine);
            let fente = (x - 11.0 - (y * 0.2).sin() * 2.0).abs() < 0.7 || (x - 24.0 + (y * 0.15).sin() * 2.0).abs() < 0.6;
            pxh(if fente { 0x5A5048 } else if n > 0.62 { 0xB8A890 } else if n > 0.38 { 0x9C8C76 } else { 0x84765F }, G::WoodV, n, 0.0)
        }),
        // Trois fils et leurs noeuds d'epines.
        (BARBELE, _) => shape(N, graine, true, |x, y| {
            let l = y.rem_euclid(10.0) - 5.0 + (x / 32.0 * std::f32::consts::TAU).sin() * 0.6;
            let k = x.rem_euclid(8.0) - 4.0;
            if l.abs() < 0.8 {
                return pxh(if l < 0.0 { 0xB8BCC2 } else { 0x7E848C }, G::Metal, 0.6, 0.4);
            }
            let epine = ((k - l).abs() < 0.7 || (k + l).abs() < 0.7) && l.abs() < 2.9;
            epine.then(|| pxh(0xD4D8DE, G::Metal, 0.9, 0.5)).flatten()
        }),
        (CHROME, _) => shape(N, graine, true, |x, y| {
            let p = y / 32.0;
            let c = if p < 0.06 || p > 0.95 { 0x6A7480 } else if p < 0.3 { 0xE8F0F6 } else if p < 0.46 { 0xB4C2CE } else if p < 0.54 { 0x6E7C8A } else if p < 0.8 { 0x9CACBA } else { 0xC8D4DE };
            pxh(if x.rem_euclid(32.0) < 1.0 { shade(c, 0.8) } else { c }, G::Metal, 0.5, 0.9)
        }),
        // La fonte ouvragee : des volutes et un coeur dans leur cadre.
        (FONTE_OUVRAGEE, _) => shape(N, graine, true, |x, y| {
            let (u, v) = ((x - 15.5).abs(), y - 15.5);
            let bord = u.max(v.abs()) > 14.0;
            let volute = ((u - 7.0).hypot(v - 6.0) - 4.6).abs() < 1.1 || ((u - 7.0).hypot(v + 6.0) - 4.6).abs() < 1.1 || u < 1.2 || ((u - 7.0).hypot(v - 6.0) < 1.6) || ((u - 7.0).hypot(v + 6.0) < 1.6);
            pxh(if bord { 0x5A606C } else if volute { 0x747C8A } else { 0x23262E }, G::Metal, if bord || volute { 0.9 } else { 0.1 }, 0.2)
        }),
        // La frise : des eventails d'or sur du noir, le signe des annees trente.
        (FRISE_DECO, _) => shape(N, graine, true, |x, y| {
            let u = x.rem_euclid(16.0) - 7.5;
            let v = 28.0 - y;
            let d = u.hypot(v.rem_euclid(32.0));
            let a = (u.atan2(v.max(0.1)) * 6.0).rem_euclid(1.0);
            let trait_or = y < 2.0 || y > 29.0 || (d < 24.0 && v > 0.0 && a.min(1.0 - a) < 0.17) || ((d - 8.0).abs() < 0.8 && v > 0.0);
            pxh(if trait_or { if x + y < 30.0 { 0xF4D480 } else { 0xD4A844 } } else if d < 8.0 && v > 0.0 { 0x2E6A64 } else { 0x1E2430 }, G::Flat, if trait_or { 0.9 } else { 0.3 }, if trait_or { 0.6 } else { 0.1 })
        }),
        (BITUME, _) => shape(N, graine, true, move |x, y| {
            let r = rnd(x as i32 / 2, y as i32 / 2, graine);
            pxh(if r > 0.93 { 0x6E7074 } else if r > 0.5 { 0x45474B } else { 0x3A3C40 }, G::Stone, r * 0.5 + 0.2, 0.0)
        }),
        (ENSEIGNE_ROUGE, _) => neon(0xFF4A50, graine),
        (ENSEIGNE_BLEUE, _) => neon(0x48B8FF, graine),
        (ENSEIGNE_DOREE, _) => neon(0xFFC040, graine),
        // Le balcon de La Nouvelle-Orleans : des barreaux et des volutes, a jour.
        (GRILLE_FONTE, _) => shape(N, graine, true, |x, y| {
            let u = x.rem_euclid(16.0) - 7.5;
            let lisse = y < 2.0 || y > 30.0 || (y - 9.0).abs() < 0.9;
            let barreau = (u.abs() - 7.5).abs() < 1.0;
            let volute = y > 10.0 && (((u.abs() - 3.4).hypot(y - 15.0) - 2.6).abs() < 0.8 || ((u.abs() - 3.4).hypot(y - 24.0) - 2.6).abs() < 0.8 || (u.abs() < 0.9));
            (lisse || barreau || volute).then(|| pxh(if x.rem_euclid(2.0) < 1.0 && lisse { 0x4A505A } else { 0x2C3038 }, G::Metal, 0.8, 0.2)).flatten()
        }),
        (VITRAIL_ROSE, _) => vitrail([0xF08CB0, 0xF8C8D8, 0xC85888], graine),
        (VITRAIL_BLEU, _) => vitrail([0x5C9CE0, 0xA8D4F4, 0x3C64B8], graine),
        (VITRAIL_DORE, _) => vitrail([0xF4C050, 0xFCE8A8, 0xD88830], graine),
        (CASIER_HOMARDS, _) => shape(N, graine, true, |x, y| {
            if x.rem_euclid(8.0) < 3.0 || y.rem_euclid(11.0) < 2.5 {
                return pxh(if x.rem_euclid(8.0) < 1.0 { 0xC8A878 } else { 0x98794E }, G::WoodV, 0.8, 0.0);
            }
            pxh(if ((x + y).rem_euclid(4.0)) < 1.0 || ((x - y).rem_euclid(4.0)) < 1.0 { 0x7A8A70 } else { 0x2A2824 }, G::Flat, 0.3, 0.0)
        }),
        // Le clavier : le dessus des touches, vu de haut comme de face.
        (PIANO, 0) => shape(N, graine, true, |x, y| {
            let k = (x / 3.2) as i32;
            let dans = x.rem_euclid(3.2);
            let noire = y.rem_euclid(32.0) < 22.0 && [0, 1, 3, 4, 5, 7, 8].contains(&(k % 10)) && dans > 2.0 || (y < 22.0 && dans < 0.9 && k > 0 && [0, 1, 3, 4, 5, 7, 8].contains(&((k - 1) % 10)));
            pxh(if noire { 0x1E1A1C } else if dans < 0.8 { 0xB4AC98 } else { 0xF8F4E6 }, G::Flat, if noire { 0.9 } else { 0.5 }, 0.3)
        }),
        (PIANO, _) => shape(N, graine, false, |x, y| {
            let (u, v) = ((x - 15.5).abs(), (y - 15.5).abs());
            let cadre = u > 13.5 || v > 13.5 || (u < 1.0);
            let partition = u > 2.0 && u < 10.0 && v < 9.0;
            pxh(if cadre { 0x7A4E2C } else if partition { if y.rem_euclid(4.0) < 1.0 { 0x9A9084 } else { 0xF4EEDC } } else { 0x4A2C1A }, G::WoodV, 0.5, 0.1)
        }),
        (SIGNAL, _) => lueur([0x1E7A44, 0x40D870, 0xD8FFE0], false),
        (PRESSE_POMMES, _) => shape(N, graine, true, |x, y| {
            let l = x.rem_euclid(5.3);
            pxh(if (y - 6.0).abs() < 1.4 || (y - 25.0).abs() < 1.4 { 0x6E747C } else if l < 1.2 { 0x7A2A22 } else if l < 2.2 { 0xD8B27C } else { 0xB48A54 }, G::WoodV, 0.6, 0.1)
        }),
        (EVAPORATEUR, 2) => liquide([0x9A4E18, 0xC87828, 0xF0B050], Some(0xF8DCA0), graine),
        (FRITEUSE, 2) => liquide([0xC89020, 0xE8B840, 0xFCE48C], Some(0xFFF4C0), graine),
        (EVAPORATEUR | FUMOIR | FRITEUSE, _) => porte_de_foyer(f == 1, graine),
        (SECHOIR, 0) => shape(N, graine, true, |x, y| {
            let k = (y / 8.0).floor() as i32;
            let l = y.rem_euclid(8.0);
            if !(1.0..7.0).contains(&l) {
                return (x.rem_euclid(10.0) < 1.6).then(|| pxh(0xA88A5C, G::WoodV, 0.3, 0.0)).flatten();
            }
            let n = noise(x / 12.0, y / 32.0, 6, 3 + k as u32);
            pxh(if n > 0.6 { 0xB85A40 } else if n > 0.4 { 0x8E3A2C } else { 0x6A2820 }, G::Flat, n, 0.1)
        }),
        (SECHOIR, _) => image(&["kkkkkkkkkkkkkkkk", ".ab..cb..ab..bc", ".ab..cb..ab..bc", ".ab..bb..bb..bc", ".bb..bc..bb..bb", ".bc..bc..bc..bb", ".bc......bc..c", "..c.......c", "", "", "", "", "", "", "", ""], &[('k', 0xB09468), ('a', 0xC06A4C), ('b', 0x94402E), ('c', 0x66281E)]),
        (DERRICK, _) => shape(N, graine, true, |x, y| {
            let cercle = y.rem_euclid(14.0) < 2.4;
            let coule = (x - 12.0).abs() < 2.0 && y < 18.0;
            pxh(if cercle { 0x5C6068 } else if coule { 0x141216 } else if x.rem_euclid(6.0) < 1.0 { 0x3E2A1C } else { 0x7A5836 }, G::WoodV, if cercle { 0.9 } else { 0.5 }, if coule { 0.7 } else { 0.0 })
        }),
        (FESTIN, _) => shape(N, graine, true, move |x, y| {
            let n = noise(x / 32.0, y / 32.0, 5, graine);
            pxh(if n > 0.7 { 0xF4C070 } else if n > 0.5 { 0xD88C40 } else if n > 0.3 { 0xB8682C } else { 0x8E481E }, G::Flat, n, 0.4)
        }),
        _ => return None,
    })
}

/// Un sac de toile, ce qu'il contient a son col.
fn sac(dedans: u32, clair: u32) -> Art {
    image(
        &["", "....aabaab", "...abbabbba", "...tabbabat", "...ttabbatu", "....uttttu", "...tttttttu", "..tttssttttu", ".ttssttttttuu", ".tsttttttttuu", ".tttttttttuuu", ".ttttttttuuuu", ".uttttttuuuuu", "..uuuuuuuuuu"],
        &[('a', clair), ('b', dedans), ('t', 0xD8C49A), ('s', 0xEEDFBC), ('u', 0xA88E62)],
    )
}

/// Une viande fumee ou sechee, en tranches.
fn tranches(t: [u32; 4]) -> Art {
    image(
        &["", ".........cccc", ".......ccaabbc", ".....ccaabbabbc", "....caabbabbbdc", "...cabbabbbddc", "..cabbabbddcc", ".cabbabbdccaac", ".cabbbddcaabbc", "..cddccaabbabc", "...cccabbabbdc", "....cabbabbdc", "....cabbbddc", ".....cdddcc", "......ccc"],
        &[('a', t[0]), ('b', t[1]), ('d', t[2]), ('c', t[3])],
    )
}

fn friture(t: [u32; 3]) -> Art {
    image(
        &["", "......aab", "....aababb", "...aabbabbc", "...abbabbbca", "..babbbabcaab", "..abbabbcaabbb", ".babbbbcaabbabc", ".bbabbccabbabbc", "..bbcc.babbabbc", "..cc...bbabbbc", ".rwrwrwrwrwrwrw", ".wrwrwrwrwrwrwr", "..rwrwrwrwrwrw"],
        &[('a', t[0]), ('b', t[1]), ('c', t[2]), ('r', 0xD84038), ('w', 0xF8F2E8)],
    )
}

fn tarte(a: u32, b: u32) -> Art {
    image(
        &["", "", "....pppppp", "..ppabababpp", ".pqbababbabqp", ".pabqqababqap", "pabaabqqabbabp", "qbabbabaqbabaq", "qqabababbabaqq", "cqqqbabaabqqqc", ".ccqqqqqqqqcc", "...cccccccc"],
        &[('p', 0xF0CC88), ('q', 0xD09C54), ('c', 0x98682E), ('a', a), ('b', b)],
    )
}

fn verre(t: [u32; 3], mousse: bool) -> Art {
    let pal = [('g', 0xB8CCD8), ('w', 0xFFFFFF), ('a', t[0]), ('b', t[1]), ('c', t[2]), ('p', 0xE84848), ('m', if mousse { 0xFFF4F0 } else { t[0] })];
    image(&["...........p", "..........pw", ".....mm..pp", "...mmmmmmw", "..mmwmmmmmm", "..gmmmmmmmg", "..gabababcg", "..gwabbbbcg", "..gwabbbbcg", "...gabbbcg", "...gwbbbcg", "...gabbbcg", "...gabbccg", "....gbbcg", "...ggggggg"], &pal)
}

/// Le dessin d'un objet ; None s'il n'est pas d'ici.
pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    Some(match id {
        SEMOULE => sac(0xE8B83C, 0xFFE488),
        FARINE => sac(0xECE6D8, 0xFFFFFF),
        HUILE => image(&["......nn", "......nn", "......gg", "......gg", ".....gwgg", "....gwabbg", "...gwabbbbg", "...gabbbbcg", "...gayyybcg", "...gaykybcg", "...gayyybcg", "...gabbbbcg", "...gbbbbccg", "...gbbbcccg", "....gggggg"], &[('n', 0x9C744A), ('g', 0x94A488), ('w', 0xFFFFFF), ('a', 0xFCE878), ('b', 0xE8BC38), ('c', 0xB88820), ('y', 0xF8F0D0), ('k', 0x6A4420)]),
        FROMAGE => image(&["", "", "........aaa", "......aabbbaa", "....aabbbbbbaa", "..aabbbbbbbbbaa", "aacccccccccccccc", "acbbbbcbbbbbbbbc", "acbbbcccbbbcbbbc", "acbbbbcbbbcccbbc", "accbbbbbbbbcbbcc", "acccbbbcbbbbbccc", ".ccccccccccccc"], &[('a', 0xFFE898), ('b', 0xF8C850), ('c', 0xD0942C)]),
        PALOURDES => image(&["", "", "......aaa", "....aababaa", "...abababab", "..ababababab", "..bababababc", "..cbbbbbbbcc", "...ccccccc", ".aaaa...aaaa", "ababab.ababab", "bababcabababc", "cbbbcccbbbbcc", ".cccc..ccccc"], &[('a', 0xF4ECDC), ('b', 0xC8B8A0), ('c', 0x86725C)]),
        CIDRE => image(&["", "", "..mmwmmwmm", ".mwmmmmmwmm", ".gmmmmmmmmg.gg", ".gabbbbbbcggggg", ".gwabbbbbcg..gg", ".gwabbbbbcg...g", ".gwabbbbbcg...g", ".gabbbbbbcg..gg", ".gabbbbbccgggg", ".gabbbbbccggg", ".gbbbbbcccg", ".gggggggggg"], &[('m', 0xFFF8E4), ('w', 0xFFFFFF), ('g', 0xA8BCC4), ('a', 0xF8C858), ('b', 0xDC9428), ('c', 0xA86418)]),
        SAUCISSE => image(&["", "...........nn", "..........abn", ".........aabbc", "........aabbbc", ".......aabbbc", "......aabbbc", "....naabbbc", "...abnabbc", "..aabbncc", ".aabbbcn", "aabbbc", "abbbc", "bbbc", ".cc"], &[('a', 0xD87850), ('b', 0xA8442C), ('c', 0x6E2418), ('n', 0xD8BC88)]),
        BOEUF_SECHE => image(&["", ".........aab", "........aabbc", ".....aababbc", "....aabbabc", "...aabbabbc.aa", "..aabbabbc.aabb", ".aabbabbc.aabbc", ".abbabbc.aabbc", ".bbabbcaaabbc", "..bbccaabbbc", "...c.aabbbc", "....aabbbc", "....bbbcc", ".....cc"], &[('a', 0xB05A40), ('b', 0x7C3426), ('c', 0x4C1E18)]),
        BISON_SECHE => image(&["", ".........aab", "........aabbc", ".....aababbc", "....aabbabc", "...aabbabbc.aa", "..aabbabbc.aabb", ".aabbabbc.aabbc", ".abbabbc.aabbc", ".bbabbcaaabbc", "..bbccaabbbc", "...c.aabbbc", "....aabbbc", "....bbbcc", ".....cc"], &[('a', 0x8A4838), ('b', 0x5C2822), ('c', 0x381614)]),
        SAUMON_FUME => tranches([0xFFC090, 0xF08858, 0xD86838, 0xB04A24]),
        POITRINE => tranches([0xE89078, 0xB85444, 0x8A3428, 0x2E1812]),
        TRAVERS => image(&["", ".w..w..w..w", ".w..w..w..w", ".aaaaaaaaaaac", "aabbabbabbabbc", "abbabbabbabbbc", "abbabbabbabbcc", "abbabbabbabbcc", "bbabbabbabbbcc", "bbbbbabbabbccc", ".cbbbbbbbbccc", "..ccccccccc", "..w..w..w..w", "..w..w..w..w"], &[('a', 0xE07848), ('b', 0xB04424), ('c', 0x6A2012), ('w', 0xF4E8D0)]),
        POULET_FRIT => friture([0xFCD078, 0xE0A040, 0xA86820]),
        POISSON_FRIT => friture([0xFCE4A0, 0xE8BC60, 0xB88434]),
        FRITES => image(&["...a....a", "..ab.a..ab.a", "..ab.ab.abaab", ".aab.abaababab", ".abbaabbababb", ".abbabbbabbbb", ".rrrrrrrrrrrr", ".rwrrwrrwrrwr", ".rwrrwrrwrrwr", "..rwrrwrrwrr", "..rwrrwrrwrs", "..rwrrwrrwrs", "...rrrrrrss", "...rrrrrrs"], &[('a', 0xF8A850), ('b', 0xDC7828), ('r', 0xD84038), ('w', 0xF8F2E8), ('s', 0x9C2420)]),
        BEIGNETS => image(&["", "", ".....wwww", "...wwwwwwww", "..wwwwwwwwwa", "..awwwwwwwab", "..aabwwwaabb", ".wwwaabbaawwww", "wwwwwwaawwwwwww", "wwwwwwwawwwwwwa", "aawwwwabaawwaab", "abaaaabbabaabbb", ".bbbbbb..bbbbb"], &[('w', 0xFFFFFF), ('a', 0xE8B060), ('b', 0xB07830)]),
        CHAUDREE => bol(["....wpwawp", "..wawwpwwaww", ".BwwpwawwpwwwB"], &[('w', 0xF8F0DC), ('p', 0xE8C880), ('a', 0xC8A888)]),
        HOMARD_BEURRE => image(&["..bb.......bb", ".aabb.....aabb", ".ab.b.c.c.ab.b", "..bbcbaabcbb", "....baaabb", "...yybabbyy", "..yyybbbbyyy", "wwwcbabbbcwwww", "weewcabbcweeew", ".weeebbbceeew", "..wweeeeeeww", "....wwwwww"], &[('a', 0xF89068), ('b', 0xDC4A30), ('c', 0x9C2820), ('y', 0xFCE070), ('w', 0xF4F2EC), ('e', 0xC8C4BC)]),
        TARTE_POMMES => tarte(0xF8D878, 0xDCA048),
        TARTE_COURGE => tarte(0xE88830, 0xC86820),
        SAUCE_CANNEBERGES => bol(["....rRrrrR", "..rrRrrrRrrr", ".BrrrrRrrrrrRB"], &[('r', 0xB01C30), ('R', 0xF06070)]),
        BISCUITS => image(&["", "....aaaa", "..aaaabbba", ".aabbbbbbbb", ".bwwwbwwbbc", ".wwwwwwwwwww", "wwwgwwwwwgwwa", "bwwwwwgwwwwbba", "cbwwwwwwwwwbbbb", ".cwwwgwwwwbbbbc", "eewwwwwwgwwccee", ".eeeeewwwweeee", "...eeeeeeeee"], &[('a', 0xF8DCA0), ('b', 0xE0B060), ('c', 0xB07C38), ('w', 0xF8F0E0), ('g', 0x5A5048), ('e', 0xC8C4BC)]),
        YEUX_NOIRS => bol(["....okogok", "..kogokokook", ".BokokokogokoB"], &[('o', 0xF0E0B8), ('k', 0x2A2024), ('g', 0x78A048)]),
        JAMBALAYA => bol(["....roygro", "..oryrogoryo", ".ByorgoyrorgoB"], &[('r', 0xC83C28), ('o', 0xE89048), ('y', 0xF8E0A0), ('g', 0x70A040)]),
        CHILI => bol(["....rkrryr", "..rkrrkrrkrr", ".BrrkryrrkrrkB"], &[('r', 0xB83420), ('k', 0x5A1A18), ('y', 0xF8C850)]),
        HARICOTS_COWBOY => bol(["....obobbo", "..bobbobobbo", ".BobobobbobobB"], &[('o', 0xC87840), ('b', 0x8A4420)]),
        GALETTE => image(&["", "", "......aaaaa", "....aabbabbaa", "...abbcbbbbcba", "...bbbbbcbbbbc", "..aaaaabbbbbcc", ".abbabbaabbcc", "abbbcbbbbacc", "bbcbbbbcbbc", "bbbbbcbbbbc", ".bbcbbbbbcc", "..ccbbbccc", "....ccc"], &[('a', 0xFCE8A0), ('b', 0xF0C860), ('c', 0xC08C34)]),
        TAMALES => image(&["", "...........uu", ".........uuvu", ".......aavvu", "......aabbvu", ".....vaabbu", "...uvvabbu.uu", "..uvvvnnu.uvvu", "..uvvnnuuavvu", ".uvvvvuuaabbu", "uvvvuuuvaabu", "uvvu..uvvnnu", "uuu..uvvnnu", ".....uvvvu", "......uuu"], &[('u', 0xB09048), ('v', 0xE8D490), ('a', 0xFCE8A0), ('b', 0xE8B84C), ('n', 0x8A6A3A)]),
        RAGOUT_PIMENT => bol(["....gvgmgv", "..vgmgvggmgv", ".BgvgmgvgmgvgB"], &[('g', 0x7C9C38), ('v', 0xB4CC68), ('m', 0x8A5430)]),
        MANOOMIN_BAIES => bol(["....gbGrgb", "..GrgbGgbGrg", ".BgGbGrgGbgGgB"], &[('g', 0x6A4A30), ('G', 0xB48A58), ('r', 0xC8282E), ('b', 0x4658A8)]),
        SAUMON_PLANCHE => image(&["", "", "..........dd", "........ddabd", "......ddabbad", "....ddabbabbd", "..nnabbabbadnn", ".npabbabbadnppn", "nppdabbaddnpppn", "npppdddnnppppnn", "nnpppppppppnnk", ".kknpppppnnkk", "...knnnnnkk", "....kkkkk"], &[('a', 0xFFC498), ('b', 0xF09060), ('d', 0xB85A34), ('n', 0x9C5C34), ('p', 0xC8885C), ('k', 0x5C3420)]),
        HAMBURGER => image(&["", "....aaaaaa", "..aaswaaswaa", ".aawaaasaabbb", ".aaaabaaabbbb", ".cccccccccccc", ".vuvvuvvuvvuv", ".yyrryyyrryyy", ".kmmmmmmmmmmk", ".kmmkmmmkmmkk", ".aaaaaaaaaabb", ".abbbbbbbbbbc", "..cccccccccc"], &[('a', 0xF4C070), ('b', 0xD89038), ('c', 0xA86420), ('s', 0xFFF4D0), ('w', 0xFFF4D0), ('u', 0x4C8C30), ('v', 0x8CCC50), ('y', 0xFCC838), ('r', 0xE04030), ('m', 0x7C4426), ('k', 0x4A2414)]),
        HOT_DOG => image(&["", "...........rr", ".........aarrs", ".......aabyrsb", ".....aabyrrybb", "....abbrryrsbb", "...abyrrrysbb", "..abrryrrsbb", ".abyrrrysbb", ".arryrrsbb", "rryrrysbbc", "rrrrsbbbc", ".ssbbbcc", "...ccc"], &[('a', 0xF8D088), ('b', 0xE0A04C), ('c', 0xA86C28), ('r', 0xD0583C), ('s', 0x98342A), ('y', 0xFCD838)]),
        BAGEL => image(&["", "....aaaaaa", "..aasabbasaa", ".aabbbsbbbbsa", ".abbsbbbbbbbb", "aabbbccccbsbbc", "absbcc..ccbbbc", "abbbc....cbbsc", "absbaa..aabbbc", "bbbbbaaaabbsbc", ".bbsbbbsbbbbc", ".cbbbbbbbsbcc", "..ccbbbbbbcc", "....cccccc"], &[('a', 0xF0B868), ('b', 0xCC8838), ('c', 0x8A5220), ('s', 0xFFF4D0)]),
        PIZZA => image(&["", "aaaaaaaaaa", "abbbbbbbbbaaa", ".cyyyyyyyybbba", ".cyrryyygyyybb", "..yrrryyyyrryc", "..yyrryyyrrrc", "...yyyygyrrc", "...yyyyyyyyc", "....yrryyyc", "....yrrryc", ".....yryyc", ".....yyyc", "......yyc", "......yc", ".......c"], &[('a', 0xF4C880), ('b', 0xD89848), ('c', 0xA86828), ('y', 0xFCD870), ('r', 0xD03C30), ('g', 0x4C8C38)]),
        LEVAIN => image(&["", "", ".....aaaaa", "...aawwabbaa", "..abwabbwabbb", ".abbabbwwabbbb", ".abbbbwwabbwbc", "abbbbwwabbwwbc", "abbbbbabbwwbbc", "bbbbbbbbwwbbcc", "bcbbbbbbbbbbcc", ".ccbbbbbbbccc", "..cccccccccc"], &[('a', 0xE8B068), ('b', 0xBC7838), ('c', 0x7C4820), ('w', 0xF8E8C8)]),
        SALADE_AGRUMES => bol(["....ovogvo", "..goavogoavg", ".BvoagovoagvoB"], &[('o', 0xFF9828), ('v', 0x9CCC58), ('g', 0x5C9438), ('a', 0xF8E058)]),
        MILK_SHAKE => verre([0xFCC8D8, 0xF098B8, 0xC86890], true),
        SODA => verre([0xB86838, 0x7C3818, 0x4C1C10], false),
        POMME_AMOUR => image(&[".......n", ".......n", ".......n", ".......n", "....rrnnrr", "...rwwrrrrs", "..rwwrrrrrrs", "..rwrrrrrrrs", "..rrrrrrrrss", "..rrrrrrrrss", "..crrrrrrsss", "..ccrrrrsscc", "...ccccsccc", ".....cccc"], &[('n', 0xE4C898), ('r', 0xE02830), ('w', 0xFFC0C0), ('s', 0x981420), ('c', 0xB46820)]),
        BONBONS => image(&["", "........pp.pp", ".........pPpp", "........pPPPp", ".yy.yy...pPpp", "..yYyy..pp.pp", ".yYYYy", "..yYyy....", ".yy.yy..", "......gg.gg", ".......gGgg", "......gGGGg", ".......gGgg", "......gg.gg"], &[('p', 0xE84880), ('P', 0xFFC0D8), ('y', 0xF0A020), ('Y', 0xFFE890), ('g', 0x50A848), ('G', 0xC8F0A8)]),
        CHAPEAU => image(&["", "", ".....aa.aa", "....aabaabb", "....abbbbbb", "....abbbbbc", "....bbbbbbc", "....kkykkkk", ".a..kkkkkkk..b", "aabbbbbbbbbbbbbc", ".bbbbbbbbbbbbcc", "..ccbbbbbbbccc", "....ccccccc"], &[('a', 0xD8B080), ('b', 0xA87C4C), ('c', 0x6E4C2C), ('k', 0x4A2C1C), ('y', 0xE8C050)]),
        MANTEAU_BISON => image(&["..aab....aab", ".abababcbabab", "ababbabcbabbab", "abbabbbcbbabba", "bbbbabbcbabbbb", "bb.babbcbabb.bb", "cb.abbabababb.bc", "cb.babbcbabb.bc", "...abbbcbbab", "...babbcbabb", "...abbabbabb", "...bbabcbabb", "...cbbbcbbbc", "...c.cc.cc.c"], &[('a', 0x9C7048), ('b', 0x6C4628), ('c', 0x402616)]),
        SALOPETTE => image(&["...bb....bb", "...by....yb", "...bb....bb", "...bbabbbbb", "...babsssbb", "...babbbbbb", "...aaabbbbb", "...kkkkkkkk", "...aabbbbbc", "...abbbbbbc", "...abbbcbbc", "...abbb.bbc", "...abbb.bbc", "...abbb.bbc", "...aabb.bcc", "...cccc.ccc"], &[('a', 0x7498D0), ('b', 0x4468A4), ('c', 0x2A4474), ('y', 0xF0C850), ('s', 0x8CB0E0), ('k', 0x345488)]),
        SANTIAGS => image(&["", ".abb...abb", ".aybb..aybb", ".abyb..abyb", ".aybb..aybb", ".abbb..abbb", ".abbb..abbb", ".abbbb.abbbb", ".abybbbabybbb", ".abbybbabbybbb", ".cbbbbbbcbbbbbb", ".ccccccccccccccc", ".kk....kk", ".kk....kk"], &[('a', 0xC88048), ('b', 0x94522C), ('c', 0x5A2E1A), ('k', 0x2E1A12), ('y', 0xF0D090)]),
        IMPERMEABLE => image(&["....aabb", "..aabccbbb", ".aabbccbbbbc", "aabbbkbbbbbbc", "abbbakbbbcbbbc", "bb.babbkbbc.bbc", "bb.babbbbbc.bbc", "bc.abbbkbbc.bcc", "...abbbbbbc", "...abbbkbbc", "..aabbbbbbcc", "..abbbbkbbbc", "..abbbbbbbbc", "..bccccccccc"], &[('a', 0xFFE878), ('b', 0xF0C030), ('c', 0xB88418), ('k', 0x4A3A20)]),
        TOILE_CIREE => image(&["", ".....aaaa", "...aaabbbaa", ".aaabbbbbbbaa", "aabbbbbbbbbbbc", "abbbbbbbbbbbcc", "abbbbbbbbbccbc", "aabbbbbbccbbbc", "cbaabbccbbbbcc", "cbbaccbbbbcc", ".ccbbbbbcc", "...ccbccc", ".....c"], &[('a', 0xFFEC98), ('b', 0xE8BC40), ('c', 0xA87C20)]),
        ECORCE_BOULEAU => image(&["", "...wwwwwww", "..wwaawwwwn", ".wwwwwwwaawnn", ".wkkwwwwwwwnnn", ".wwwwwkkkwwnn", ".waawwwwwwwnnn", ".wwwwwwwwwwnn", ".wwwkkwwaawnnn", ".wwwwwwwwwwnn", ".wkkkwwwkkwnnn", ".gwwwwwwwwwnn", "..ggwwwwwwnn", "....gggggg"], &[('w', 0xF4EEE0), ('a', 0xD8CCB8), ('g', 0xB0A490), ('k', 0x4A4038), ('n', 0xC89464)]),
        CANOE_ECORCE => image(&["", "..............w", "............wwwn", "k..........wwwn", "wk.......wwwwn", "wwkk...wwwakn", "nwwwkwwwwakn", "nwkwwwkwwkn", ".nwwkwwwkn", ".nkwwwkwn", "..nnwwnn", "....nn"], &[('w', 0xF0E4CC), ('a', 0xC8B494), ('k', 0x5A4632), ('n', 0x9A6C40)]),
        CHARIOT_BACHE => image(&["", "...wwwwwwwww", "..wwgwwgwwgww", ".wwwgwwgwwgwww", ".wwwgwwgwwgwwg", ".wwggwwgwwggwg", ".gwgwwwgwwwgwg", ".nnnnnnnnnnnnn", ".bbbbbbbbbbbbb", "..bbbkkbbbbkkb", "...kkkbkkbkkbkk", "...kbkkbk.kbkkb", "...kkkbkk.kkbkk", ".....kkk....kk"], &[('w', 0xF8F4E8), ('g', 0xC8C0AC), ('n', 0x9C7040), ('b', 0x3C6C9C), ('k', 0x5A3A20)]),
        BALLE => image(&["", "", ".....wwwww", "...wwwwwwrww", "..wrwwwwwwrwg", "..wwrwwwwrwwg", ".wwwwrwwwrwwgg", ".wwwrwwwwwrwgg", ".wwwwrwwwrwwgg", ".wwwrwwwwwrwgg", "..wwrwwwwrwgg", "..wrwwwwwwrgg", "...gwwwwggrg", ".....ggggg"], &[('w', 0xFCF8EE), ('g', 0xC8C0B0), ('r', 0xD83838)]),
        BANJO => image(&["............nn", "...........nnk", "..........nnk", ".........nkn", "........nkn", ".......nkn", "...gggnkn", "..gwwwkng", ".gwwwwwkwg", ".gwwwwwwwg", "gwwwkwwwwwg", "gwwkwwwwwsg", ".gwwwwwwsg", ".gwwwwwssg", "..gwsssgg", "...gggg"], &[('n', 0x9C6438), ('k', 0x4A2C1A), ('g', 0xC89838), ('w', 0xFCF4E0), ('s', 0xD8CCB0)]),
        COLLIER_PERLES => image(&["", "....vgvyvg", "..yv......yv", ".g..........g", ".v..........v", "y............y", "v............v", "g............g", ".v..........v", ".y..........y", "..gv......vg", "....yvggvy", "......yy", ".....yVVy", ".....yVVy", "......yy"], &[('v', 0x8C44B8), ('g', 0x3CA454), ('y', 0xF0C040), ('V', 0xC080E8)]),
        FER_LANCER => image(&["", "...aab..baa", "..aabb..bbaa", ".aabk....kbaa", ".abb......bbb", ".abk......kbb", ".abb......bbc", ".abk......kbc", ".abbb....bbbc", "..abk....kbc", "..abbbbbbbcc", "...bbkbbkcc", "....cccccc"], &[('a', 0xD0D4DC), ('b', 0x9098A4), ('c', 0x5A626E), ('k', 0x2E323A)]),
        CARNET => image(&["", "..cccccccccc", ".caaaaaaaabcp", ".cabbbbbbbbcp", ".cabeeeeeebcp", ".cabeyyyyebcp", ".cabeyrryebcp", ".cabeyyyyebcp", ".cabeeeeeebcp", ".cabbbbbbbbcp", ".cabbbbbbbbcp", ".cabbbbbbbbcp", ".ccccccccccpp", "..pppppppppp"], &[('c', 0x4A2416), ('a', 0xB87048), ('b', 0x8C4A2C), ('e', 0xD8A850), ('y', 0xF4E8C8), ('r', 0xC03830), ('p', 0xF0E6CC)]),
        PLAN_TELEGRAPHE => image(&["", ".bbbbbbbbbbbbb", "bBBBBBBBBBBBBBb", "bBwwBBwBBBBwwBb", "bBwBBwwwBBBBwBb", "bBBBBBwBBBBBBBb", "bBwwwwwwwwwwwBb", "bBBBwBBBBBwBBBb", "bBBBwBBBBBwBBBb", "bBBwwwBBBwwwBBb", "bBBBBBBBBBBBBBb", "bBwBwwwBwBBwwBb", "bBBBBBBBBBBBBBb", ".bbbbbbbbbbbbb"], &[('b', 0x1E3C78), ('B', 0x2E5CA8), ('w', 0xD8E8FC)]),
        BILLET => image(&["", "", "", ".aaaaaaaaaaaaa", "aabbbbbbbbbbbaa", "aabrrrrbbbbbbaa", ".abrwwrbkkkkba", ".abrwrrbbbbbba", ".abrrrrbkkkbba", "aabbbbbbbbbbbaa", "aabkkkkbkkkkbaa", ".aaaaaaaaaaaaa"], &[('a', 0xC8963C), ('b', 0xF8E8BC), ('r', 0xB83430), ('w', 0xFFF8E8), ('k', 0x7A6040)]),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bloc et chaque objet de l'etape a son dessin.
    #[test]
    fn tout_est_dessine() {
        for b in ap::FAUTEUIL_BASCULE..=ap::COUPE {
            let n = ap::neuf(b).unwrap();
            let arts: Vec<Art> = (0..n.textures as Tile).map(|f| bloc(b, f).unwrap_or_else(|| panic!("{} {f}", n.mot))).collect();
            assert!(arts.windows(2).all(|w| w[0].px != w[1].px), "{}", n.mot);
        }
        for id in ap::SEMOULE..=ap::BILLET {
            let a = objet(id).unwrap_or_else(|| panic!("{}", ap::objet_de(id).unwrap().mot));
            let pleins = a.px.iter().filter(|p| **p >> 24 != 0).count();
            assert!((120..=1000).contains(&pleins), "{} : {pleins}", ap::objet_de(id).unwrap().mot);
        }
        for f in shared::ishi::BETON..=shared::ishi::TERRE_CUITE {
            assert!((0..3).all(|k| mur(f, k).is_some()));
        }
    }
}
