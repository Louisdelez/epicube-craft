//! Les textures de la Suisse, premiere etape (lots A5, M1 et M2) : la pierre a batir, les murs et les toits, les
//! minerais et les cristaux. Memes regles que `pixel_usa`, dont elles prennent les outils.
//!
//! La palette du pays (M1) : le gris froid du gneiss et le noir de l'ardoise en haut ; le jaune du calcaire du Jura
//! et le vert-gris de la molasse en bas ; le bois des chalets bruni par le soleil, presque noir au sud ; le blanc de la
//! chaux et le rouge des tuiles plates ; un seul vert vif, celui du cuivre des clochers.
use crate::pixel_usa::{feuillets, image, mix, pierre, strates, toit, trois, MOELLONS, N};
use crate::pixels::art::{self, noise, noise2, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

/// Un mur ou un toit de la Suisse ; None si cette famille n'est pas d'ici. `f` : 0 le dessus, 1 les cotes, 2 le dessous.
pub fn mur(fam: usize, f: Tile) -> Option<Art> {
    use shared::ishi::*;
    let graine = 15000 + fam as u32 * 8;
    Some(match fam {
        CALCAIRE_JAUNE => art::stone(&vec![('d', 0xB89E62), ('a', 0xC8AE70), ('b', 0xD6BE82), ('c', 0xE6D29C)], N, graine),
        CALCAIRE_JAUNE_TAILLE => art::bricks(&MOELLONS, &pierre(0xD4BC80), N, graine),
        MOLASSE => if f == 1 { strates(&[0x9C9A82, 0xA8A68E, 0x92907A, 0xB2B098, 0xA09E86], graine) } else { art::sand(&trois([0x8E8C76, 0x9E9C86, 0xB0AE98]), N, graine) },
        MOLASSE_TAILLEE => art::bricks(&MOELLONS, &pierre(0xA6A48C), N, graine),
        GNEISS => gneiss(graine, f == 1),
        DALLES_GNEISS => toit([0x5A5854, 0x72706A, 0x8C8A84], 16.0, 8.0, G::Stone, graine),
        SERPENTINE => veines([0x22402E, 0x30563E, 0x427050], 0x8CB09A, graine),
        MARBRE_BLANC => veines([0xC8C6C0, 0xE2E0DA, 0xF4F2EE], 0x8A8C90, graine),
        MARBRE_POLI => art::smooth(0xF0EEE8, &[0.92, 0.97, 1.0, 1.04, 1.08], &[0.04, 0.2, 0.52, 0.2, 0.04], 4, 0.3, N, graine),
        ARDOISE_NOIRE => feuillets([0x202328, 0x2C3036, 0x40454C], graine),
        TOIT_ARDOISE_NOIRE => ecailles([0x1C1F24, 0x2A2E34, 0x3C4148], graine),
        TUILE_PLATE => tuiles_plates(graine),
        CUIVRE_VERT => cuivre_vert(graine),
        PIERRE_SECHE => pierre_seche(graine),
        CREPI_BLANC => art::smooth(0xECE8DE, &[0.9, 0.96, 1.0, 1.04, 1.1], &[0.06, 0.24, 0.42, 0.2, 0.08], 2, 0.6, N, graine),
        SGRAFFITO => sgraffito(graine),
        MADRIER_NOIRCI => if f == 1 { madriers(graine) } else { art::planks(&trois([0x3A2618, 0x4E3220, 0x664430]), "abcd", N, graine) },
        COLOMBAGE => if f == 1 { colombage(graine) } else { art::planks(&trois([0x3E2A1C, 0x543A26, 0x6C4C32]), "abcd", N, graine) },
        // Les profondeurs de la Terre.
        GABBRO => grenue([0x2C302E, 0x3C423E, 0x555C56, 0x8E9690], graine),
        PERIDOTITE => grenue([0x5E6E2E, 0x7A8C3A, 0x98AC4C, 0xC2D272], graine),
        RINGWOODITE => grenue([0x243E78, 0x34549A, 0x4A70BC, 0x86A8E4], graine),
        BRIDGMANITE => grenue([0x5E3A22, 0x7C4E2C, 0x9C683A, 0xCC9858], graine),
        FER_DU_NOYAU => fer(graine),
        CENTRE_DE_LA_TERRE => centre(graine),
        TAVILLONS => toit([0x6C665C, 0x8E887C, 0xACA698], 6.0, 4.0, G::WoodV, graine),
        _ => return None,
    })
}

/// Le gneiss : des bandes claires et sombres, pliees, sur les cotes ; un grain moucheté dessus.
fn gneiss(graine: u32, cote: bool) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let pli = (noise2(u, v, 2, 2, graine) - 0.5) * 9.0;
        let bande = if cote { (y + pli + x * 0.15).rem_euclid(32.0) } else { (x + y * 0.5 + pli).rem_euclid(32.0) };
        let k = (bande / 4.0).floor() as i32;
        let c = match k % 4 {
            0 => 0x5C5A58,
            1 | 3 => 0x8A8884,
            _ => 0xB0AEA8,
        };
        let r = rnd(x as i32, y as i32, graine);
        let c = if r > 0.93 { 0x2E2C2A } else if r < 0.05 { 0xD8D6D0 } else { c };
        pxh(c, G::Stone, 0.3 + (k % 4) as f32 * 0.15, 0.0)
    })
}

/// Une roche grenue des profondeurs : de gros cristaux serres, un eclat clair ici et la.
fn grenue(t: [u32; 4], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        // Chaque cristal est la case du germe le plus proche.
        let (gx, gy) = ((x / 5.0).floor() as i32, (y / 5.0).floor() as i32);
        let tour = |v: i32| v.rem_euclid(6);
        let mut pres = (f32::MAX, 0.0f32, f32::MAX);
        for j in -1..=1 {
            for i in -1..=1 {
                let (a, b) = (gx + i, gy + j);
                let r = |k: i32| rnd(tour(a) + 7 * k, tour(b), graine);
                let d = ((a as f32 + 0.2 + 0.6 * r(1)) * 5.0 - x).powi(2) + ((b as f32 + 0.2 + 0.6 * r(2)) * 5.0 - y).powi(2);
                if d < pres.0 {
                    pres = (d, r(3), pres.0);
                } else if d < pres.2 {
                    pres.2 = d;
                }
            }
        }
        let bord = pres.2.sqrt() - pres.0.sqrt() < 0.7;
        let c = if bord { t[0] } else if pres.1 > 0.86 { t[3] } else if pres.1 > 0.42 { t[2] } else { t[1] };
        pxh(c, G::Stone, if bord { 0.15 } else { 0.35 + pres.1 * 0.4 }, 0.1)
    })
}

/// Le fer de la graine : de larges lames croisees, comme dans une meteorite.
fn fer(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (a, b) = ((x + y).rem_euclid(16.0), (x - y).rem_euclid(16.0));
        let c = if a < 1.5 || b < 1.5 { 0xD8D4CA } else if a < 8.0 { if b < 8.0 { 0x9A968E } else { 0xAEAAA0 } } else if b < 8.0 { 0x86827C } else { 0x9A968E };
        pxh(c, G::Flat, if a < 1.5 || b < 1.5 { 0.6 } else { 0.4 }, 0.6)
    })
}

/// Le centre de la Terre : une rose des vents d'or dans le fer.
fn centre(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = ((x + 0.5 - 16.0).abs(), (y + 0.5 - 16.0).abs());
        let (g, p) = (u.max(v), u.min(v));
        let c = if g > 14.0 {
            0x3A2A1A
        } else if g < 2.5 {
            0xFFF6C8
        } else if p < (13.0 - g) * 0.28 {
            if (x < 16.0) == (y < 16.0) { 0xF8C84A } else { 0xD89A2A }
        } else if g - p < 1.0 && g < 8.0 {
            0xB06A24
        } else if (u * u + v * v).sqrt() > 11.0 && (u * u + v * v).sqrt() < 12.6 {
            0xC88A2E
        } else {
            0x7A1E18
        };
        pxh(c, G::Flat, if c == 0x7A1E18 { 0.3 } else { 0.6 }, 0.5)
    })
}

/// Une roche veinee : la serpentine, le marbre.
fn veines(t: [u32; 3], veine: u32, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let n = noise(u, v, 3, graine);
        let w = (noise2(u, v, 2, 3, graine + 1) * 6.0).sin().abs();
        if w < 0.08 {
            return pxh(veine, G::Fine, 0.4, 0.1);
        }
        let c = if n < 0.38 { t[0] } else if n < 0.68 { t[1] } else { t[2] };
        pxh(c, G::Stone, n, 0.1)
    })
}

/// L'ardoise des toits : des ecailles arrondies, en quinconce.
fn ecailles(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let r = (y / 8.0).floor();
        let xx = (x + if r as i32 % 2 == 0 { 0.0 } else { 4.0 }).rem_euclid(8.0);
        let yy = y - r * 8.0;
        // Le bas de chaque ecaille s'arrondit.
        let bord = ((xx - 4.0) / 4.0).powi(2) + ((yy - 2.0) / 6.0).powi(2) > 1.0 && yy > 4.0;
        if bord || xx < 0.6 {
            return pxh(shade(t[0], 0.7), G::Flat, 0.1, 0.0);
        }
        let ton = rnd((x / 8.0) as i32, r as i32, graine);
        let c = if ton < 0.3 { t[0] } else if ton < 0.8 { t[1] } else { t[2] };
        pxh(if yy < 1.5 { shade(c, 0.84) } else { c }, G::Stone, 0.3 + yy * 0.08, 0.05)
    })
}

/// Les tuiles plates a queue de castor : longues, le bout arrondi, rouges et un peu brunies.
fn tuiles_plates(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let r = (y / 8.0).floor();
        let xx = (x + if r as i32 % 2 == 0 { 0.0 } else { 3.0 }).rem_euclid(6.0);
        let yy = y - r * 8.0;
        let bout = yy > 5.0 && ((xx - 3.0) / 3.0).powi(2) + ((yy - 5.0) / 3.0).powi(2) > 1.0;
        if bout || xx < 0.7 {
            return pxh(0x5A2416, G::Flat, 0.1, 0.0);
        }
        let ton = rnd((x / 6.0) as i32, r as i32, graine);
        let c = if ton < 0.25 { 0x8C3A24 } else if ton < 0.75 { 0xA8482C } else { 0xBE5E3A };
        pxh(if yy < 1.5 { shade(c, 0.82) } else if xx < 1.8 { shade(c, 1.1) } else { c }, G::Fine, 0.3 + yy * 0.08, 0.05)
    })
}

/// Le cuivre des clochers, vert-de-gris, en longues bandes agrafees.
fn cuivre_vert(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let p = x.rem_euclid(8.0);
        let n = noise(x / 32.0, y / 32.0, 4, graine);
        let base = if n > 0.7 { 0x7CBCA4 } else if n > 0.4 { 0x5FA58E } else { 0x4E927C };
        let base = if noise(x / 32.0, y / 32.0, 6, graine + 3) > 0.82 { mix(base, 0x9A6A3E, 0.45) } else { base };
        let c = if p < 1.0 { 0x3A6E5E } else if p < 2.0 { 0x9AD4BE } else { base };
        pxh(c, G::Metal, 0.3 + p * 0.05, 0.2)
    })
}

/// La pierre seche : des moellons de toutes tailles, poses sans mortier, les vides en ombre.
fn pierre_seche(graine: u32) -> Art {
    const RANGS: [&str; 16] = [
        "jbbbbbjccbbbbbjb", "jbbbbbjcbbbbbbjb", "jaaaaajcbbbbbbja", "jjjjjjjaaaaaaajj", "bbbjcbbbbbjjcbbb", "bbbjcbbbbbjjcbbb", "aaajcbbbbbjjaaaa", "jjjjaaaaaajjjjjj",
        "cbbbbbbjcbbbjcbb", "cbbbbbbjcbbbjcbb", "abbbbbbjaaaajabb", "aaaaaaajjjjjjaaa", "jjjjjjjjcbbbbbjj", "cbbbjcbbcbbbbbjc", "abbbjabbaaaaaajb", "jjjjjjjjjjjjjjja",
    ];
    art::bricks(&RANGS, &vec![('j', 0x34322E), ('d', 0x6C6A64), ('a', 0x7C7A74), ('b', 0x908E86), ('c', 0xA8A69E)], N, graine)
}

/// Le sgraffito : un crepi blanc ou l'on a gratte, jusqu'a la couche grise, des frises et des losanges.
fn sgraffito(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let frise = yi < 5 && ((xi + yi * 2) % 8 < 2 || yi == 0 || yi == 4);
        let (dx, dy) = ((xi - 16).abs(), (yi - 18).abs());
        let losange = dx + dy == 9 || dx + dy == 5 || (dx + dy < 2);
        let coin = (xi < 3 || xi > 28) && yi > 8 && yi % 4 == 0;
        let n = noise(x / 32.0, y / 32.0, 4, graine);
        if frise || losange || coin {
            return pxh(if n > 0.5 { 0x6C6A66 } else { 0x5E5C58 }, G::Fine, 0.2, 0.0);
        }
        pxh(if n > 0.75 { 0xF4F0E8 } else if n > 0.3 { 0xE8E4DA } else { 0xDCD8CE }, G::Fine, 0.5, 0.0)
    })
}

/// Les madriers d'un chalet, brunis au soleil : des poutres couchees, arrondies, jointes de sombre.
fn madriers(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let yy = y.rem_euclid(8.0);
        let r = (y / 8.0).floor() as i32;
        let ton = rnd(r, 7, graine);
        let base = if ton < 0.3 { 0x3E2818 } else if ton < 0.7 { 0x4A3020 } else { 0x563826 };
        let fente = noise(x / 32.0, y / 32.0, 8, graine + r as u32) > 0.86 && (2.0..6.0).contains(&yy);
        let c = if yy < 1.0 { 0x1E140C } else if yy < 2.0 { shade(base, 1.25) } else if yy > 6.5 { shade(base, 0.78) } else if fente { shade(base, 0.7) } else { base };
        pxh(c, G::Wood, 0.2 + yy * 0.09, 0.05)
    })
}

/// Le colombage : un remplissage blanc entre des poutres brunes, une contre-fiche en travers.
fn colombage(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let cadre = xi < 3 || xi > 28 || yi < 3 || yi > 28;
        let fiche = (xi - yi).abs() <= 1 && (3..29).contains(&xi);
        let n = noise(x / 32.0, y / 32.0, 4, graine);
        if cadre || fiche {
            let bord = xi == 2 || xi == 29 || yi == 2 || yi == 29 || (xi - yi).abs() == 1;
            return pxh(if bord { 0x2E1E12 } else if n > 0.6 { 0x5A3E28 } else { 0x4A3220 }, G::Wood, 0.4, 0.05);
        }
        pxh(if n > 0.7 { 0xF2EEE4 } else if n > 0.3 { 0xE8E2D6 } else { 0xDCD6C8 }, G::Fine, 0.5, 0.0)
    })
}

/// Un bloc seul de la Suisse ; None si ce n'en est pas un.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let graine = 16000 + (b - BLOCS) * 16 + f;
    let gneiss = || gneiss(400, true);
    let calcaire = || art::stone(&vec![('d', 0xB89E62), ('a', 0xC8AE70), ('b', 0xD6BE82), ('c', 0xE6D29C)], N, 401);
    let fente = |tons: [u32; 3]| art::ore(&gneiss(), &vec![('k', tons[0]), ('o', tons[1]), ('h', tons[2])], 0.6, graine);
    Some(match b {
        FENTE_CRISTAL => fente([0x9AB0BC, 0xDCEEF6, 0xFFFFFF]),
        FENTE_FUME => fente([0x2E2620, 0x5E4E42, 0x9C8A7C]),
        FENTE_FLUORITE => fente([0x9A3E6A, 0xD87EA8, 0xF6C6DC]),
        SEL_GEMME => art::ore(&art::stone(&pierre(0xB8A49C), N, graine), &vec![('k', 0xD0B8B4), ('o', 0xEEDEDA), ('h', 0xFFF8F6)], 0.3, graine),
        ROCHE_ASPHALTE => art::ore(&calcaire(), &vec![('k', 0x121212), ('o', 0x242220), ('h', 0x3A3632)], 0.1, graine),
        OR_FILON => art::ore(&gneiss(), &vec![('k', 0x8A6A16), ('o', 0xDCB42C), ('h', 0xFFF0A0)], 0.7, graine),
        BLOC_CRISTAL => shape(N, graine, true, move |x, y| {
            // Des prismes debout, chacun avec sa face claire.
            let k = (x / 6.0).floor();
            let xx = x - k * 6.0;
            let haut = 4.0 + rnd(k as i32, 3, graine) * 10.0;
            let c = if xx < 1.0 { 0x8AA4B0 } else if xx < 2.5 { 0xFFFFFF } else if y < haut { 0xC8DCE6 } else { 0xE2EEF4 };
            pxh(c, G::Glow, 0.5, 0.6)
        }),
        BANC_TRAITE..=RECEPTION => poste(b, f),
        // La lanterne de neige : du washi tendu sur un cadre clair, un coeur de cristal.
        LANTERNE_NEIGE => image(&["aaaaaaaaaaaaaaaa", "abbbbbbbbbbbbbba", "abccccccccccccba", "abcbbbbbbbbbbcba", "abcbddddddddbcba", "abcbdeeeeeedbcba", "abcbdeffffedbcba", "abcbdefggfedbcba", "abcbdefggfedbcba", "abcbdeffffedbcba", "abcbdeeeeeedbcba", "abcbddddddddbcba", "abcbbbbbbbbbbcba", "abccccccccccccba", "abbbbbbbbbbbbbba", "aaaaaaaaaaaaaaaa"], &[('a', 0x8A9AA4), ('b', 0xF2EEE2), ('c', 0xE4DECE), ('d', 0xEAF4FA), ('e', 0xF6FBFE), ('f', 0xFFFFFF), ('g', 0xFFFDE8)]),
        // La boite a secret : du hinoki marquete, sans serrure qu'on voie.
        BOITE_SECRET => image(&["aaaaaaaaaaaaaaaa", "abbbbcbbbbcbbbba", "abddbcbddbcbddba", "abddbcbddbcbddba", "accccccccccccca", "abbbbcbbbbcbbbba", "abddbcbddbcbddba", "abddbcbddbcbddba", "acccccccccccccca", "abbbbcbbbbcbbbba", "abddbcbddbcbddba", "abddbcbddbcbddba", "acccccccccccccca", "abbbbcbbbbcbbbba", "abbbbcbbbbcbbbba", "aaaaaaaaaaaaaaaa"], &[('a', 0x6A4A2A), ('b', 0xE2C69A), ('c', 0x9A6A3A), ('d', 0xC8A474)]),
        // L'horloge de gare : le cadran blanc, les aiguilles noires, la trotteuse rouge, le boitier sombre.
        HORLOGE_GARE => image(&["kkkkkkkkkkkkkkkk", "kggggggggggggggk", "kgggwwwwwwwwgggk", "kggwwwwkwwwwwggk", "kgwwwwwkwwwwwwgk", "kgwkwwwkwwwwkwgk", "kgwwwwwkwwwwwwgk", "kgwwwwwkwwwrwwgk", "kgkwwwwkkkkrwkgk", "kgwwwwwwwwrwwwgk", "kgwwwwwwwwwwwwgk", "kgwkwwwwwwwwkwgk", "kggwwwwkwwwwwggk", "kgggwwwwwwwwgggk", "kggggggggggggggk", "kkkkkkkkkkkkkkkk"], &[('k', 0x1E2024), ('g', 0x4A4E56), ('w', 0xF8F6F0), ('r', 0xC4201C)]),
        _ => return None,
    })
}

/// Le poste d'un metier suisse : un meuble de bois clair (epicea, arole, noyer selon le poste) et, dessus et sur les
/// cotes, ce qu'on y fait.
fn poste(b: u32, f: Tile) -> Art {
    use ap::*;
    let graine = 16500 + (b - BLOCS) * 4;
    let bois = match b {
        CONCHE | PRESSOIR_VIN => [0x4A3020, 0x5E3E2A, 0x764E36],
        ETAU_CRISTAUX | ETABLI_GOUGES => [0xA8865A, 0xC09C6C, 0xD6B482],
        FOUR_PAIN => [0x8E8C76, 0x9E9C86, 0xB0AE98],
        _ => [0x8C6438, 0xA67A48, 0xC0945C],
    };
    let fond = if b == FOUR_PAIN { art::bricks(&MOELLONS, &pierre(0xA6A48C), N, graine) } else { art::planks(&trois(bois), "abcd", N, graine) };
    if f == 2 {
        return fond;
    }
    let cadre = shape(N, graine + 1, false, move |x, y| {
        let bord = x.floor().min(y.floor()).min(31.0 - x.floor()).min(31.0 - y.floor());
        if bord < 1.0 { pxh(bois[0], G::Flat, 0.8, 0.0) } else if bord < 3.0 { pxh(bois[2], G::Wood, 0.7, 0.0) } else { None }
    });
    let corps = fond.over(&cadre);
    let pal: Vec<(char, u32)> = vec![
        ('k', 0x2A2C32), ('g', 0x7A828C), ('l', 0xC6CED6), ('w', 0xF4F2EC), ('e', 0xD8D0BC), ('r', 0xC4302C), ('R', 0x8A1E1C), ('y', 0xE8C04A), ('o', 0xB8862C),
        ('b', 0x5A3E28), ('n', 0xA67C50), ('c', 0x6A4028), ('C', 0x3E2416), ('v', 0x4C7A3C), ('V', 0x7CAC50), ('z', 0x7A4A8A), ('Z', 0xB89CC8), ('a', 0xDCEEF6), ('p', 0xE8B488),
    ];
    let dessin: &[&str] = match (b, f) {
        // Le banc de traite : le seau de bois cercle de fer, le tabouret a un pied.
        (BANC_TRAITE, 0) => &["", "", "....nnnnnnnn", "...nkkkkkkkkn", "...nkwwwwwwkn", "...nkwwwewwkn", "...nkwwwwwwkn", "...nkkkkkkkkn", "....nnnnnnnn"],
        (BANC_TRAITE, _) => &["", "", "", "", "...gnnnnnng", "...nnnnnnnn", "...gnnnnnng", "...nnnnnnnn", "...gnnnnnng", "....nnnnnn", "", "....bbbbbbbbb", ".......bb", ".......bb", ".......bb"],
        // Le pressoir : la vis, la maie et le jus.
        (PRESSOIR_VIN, 0) => &["", "", "...bbbbbbbbbb", "...bzzzzzzzzb", "...bzZzzZzzzb", "...bzzzkkzZzb", "...bzZzkkzzzb", "...bzzzzzZzzb", "...bzzZzzzzzb", "...bbbbbbbbbb"],
        (PRESSOIR_VIN, _) => &["", ".......kk", ".......kk", "....kkkkkkkk", ".......kk", "...bnbnbnbnbn", "...nbnbnbnbnb", "...bnbnbnbnbn", "...nbnbnbnbnb", "..kkkkkkkkkkkk", "..k..........kzz", "..kkkkkkkkkkkk"],
        // Le bureau des guides : la carte des cols, la corde lovee.
        (BUREAU_GUIDES, 0) => &["", "", "..eeeeeeeeee", "..eewwgwweee", "..ewwgggwwee", "..ewgwwwgwee", "..egwwrwwgwe", "..eewwwwwgwe", "..eeeeeeeeee", "", "...yyyyy", "..yoooooy", "..yo...oy", "..yoooooy", "...yyyyy"],
        (BUREAU_GUIDES, _) => &["", "", "...rrrrrr", "..rwwwwwwr", "..rwrrrrwr", "..rwwwwwwr", "...rrrrrr", "", "..bbbbbbbbbbbb", "..b..........b", "..b..........b"],
        // L'etau du cristallier : une pointe serree entre deux machoires.
        (ETAU_CRISTAUX, 0) => &["", "", "", "...gggg..gggg", "...glllaalllg", "...gllaaaallg", "...gllaawallg", "...glllaalllg", "...gggg..gggg", "", "", "......kkkk", "......kggk", "......kkkk"],
        (ETAU_CRISTAUX, _) => &["", "", ".......a", "......aaa", "...ggawaagg", "...glawaalg", "...gggggggg", "....kkkkkk", ".....kggk", ".....kggk", "....kkkkkk"],
        // La conche : le chocolat qu'on brasse des jours entiers, et son rouleau de granit.
        (CONCHE, 0) => &["", "", "..kkkkkkkkkkkk", "..kCCCCCCCCCCk", "..kCcCCcCCcCCk", "..kCCgggggCCCk", "..kCcglllgcCCk", "..kCCgggggCCCk", "..kCCcCCCcCCCk", "..kCCCCCCCCCCk", "..kkkkkkkkkkkk"],
        (CONCHE, _) => &["", "", "", "..kkkkkkkkkkkk", "..kCCCCCCCCCCk", "..kgggggggggggk", "..kgllgllgllgk", "..kgggggggggggk", "..kkkkkkkkkkkk", "...k........k", "...k........k"],
        // Le four a pain : la bouche, la braise, la pelle.
        (FOUR_PAIN, 0) => &["", "", "....eeeeeeee", "...eennnnnnee", "...ennnnnnnne", "...ennnnnnnne", "...eennnnnnee", "....eeeeeeee"],
        (FOUR_PAIN, _) => &["", "", "", "", "", ".....kkkkkk", "....kkCCCCkk", "...kkCCCCCCkk", "...kCCyoryCCk", "...kCoyrroyCk", "...kkkkkkkkkk"],
        // L'etabli du sculpteur : les gouges rangees, un ours ebauche.
        (ETABLI_GOUGES, 0) => &["", "", "..b.b.b.b.b", "..g.g.g.g.g", "..l.l.l.l.l", "..l.l.l.l.l", "", "", "......cccc", ".....cnnnnc", ".....cnccnc", "....cnnnnnnc", "....cnnnnnnc", ".....cc..cc"],
        (ETABLI_GOUGES, _) => &["", "", "..cccccccccccc", "..nnnnnnnnnnnn", "...c........c", "...c..gggg..c", "...c..gggg..c", "...c........c", "..cccccccccccc", "...c........c"],
        // Le metier a broder : le tambour, une fleur rouge sur la toile blanche.
        (METIER_BRODER, 0) => &["", "", "....nnnnnnnn", "...nwwwwwwwwn", "..nwwwwrrwwwwn", "..nwwwrRRrwwwn", "..nwwwwrrwwwwn", "..nwwwwvwwwwwn", "..nwwwVvVwwwwn", "..nwwwwvwwwwwn", "...nwwwwwwwwn", "....nnnnnnnn"],
        (METIER_BRODER, _) => &["", "", "", "..nnnnnnnnnnnn", "..wwwwwwwwwwww", "..wewewewewewe", "..nnnnnnnnnnnn", "...n........n", "...n........n", "...n........n"],
        // Le chevalet du forestier : la bille sur ses pieds en croix, la scie.
        (CHEVALET, 0) => &["", "", "", "..cccccccccccc", "..cnnnnnnnnnnc", "..cnnccccnnnnc", "..cnncnncnnnnc", "..cnnccccnnnnc", "..cnnnnnnnnnnc", "..cccccccccccc"],
        (CHEVALET, _) => &["", "", "..kkkkkkkkkkkk", "..lglglglglglg", "", "...c.......c", "....c.....c", ".....c...c", "......c.c", ".......c", "......c.c", ".....c...c", "....c.....c"],
        // Le guichet postal : le cor jaune et les casiers.
        (POSTE_GUICHET, 0) => &["", "", "..yyyyyyyyyyyy", "..ykkkkkkkkkky", "..ykyyyyyyyyky", "..ykyooooooyky", "..ykyo....oyky", "..ykyooooooyky", "..ykyyyyyyyyky", "..ykkkkkkkkkky", "..yyyyyyyyyyyy"],
        (POSTE_GUICHET, _) => &["", "", "..bbbbbbbbbbbb", "..bwbebwbebwbb", "..bbbbbbbbbbbb", "..bebwbebwbebb", "..bbbbbbbbbbbb", "", "....yyyyyy", "...yoooooyy", "..yoyyyyyyoy", "...yyyyyyyy"],
        // La reception de l'hotel : le registre, la sonnette, les clefs.
        (RECEPTION, 0) => &["", "", "..kkkkkkk", "..kwewewk", "..kweweek", "..kwewewk", "..kkkkkkk", "", ".........lll", "........lgggl", "........ggggg", "..........k"],
        (RECEPTION, _) => &["", "", "..y..y..y..y", "..o..o..o..o", "..o..o..o..o", "", "..rrrrrrrrrrrr", "..RRRRRRRRRRRR", "..rrrrrrrrrrrr", "..bbbbbbbbbbbb"],
        _ => return corps,
    };
    let v: Vec<String> = dessin.iter().map(|r| format!("{:.<16}", r.chars().take(16).collect::<String>())).chain(std::iter::repeat_n(".".repeat(16), 16 - dessin.len().min(16))).take(16).collect();
    corps.over(&art::sprite(&v, &pal, N))
}

/// Un objet de la Suisse ; None si ce n'en est pas un.
pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    let pointe = |a: u32, b: u32, c: u32| {
        image(
            &["......a", ".....aba", ".....abba", "....abbca", "....abbcca", "...abbbcca", "...abbbcca", "...abbbcca", "...abbbcca", "...abbbcca", "...abbbcca", "...aabbcaa", "....aaaaa"],
            &[('a', a), ('b', b), ('c', c)],
        )
    };
    Some(match id {
        CRISTAL_ROCHE => pointe(0x8AA4B0, 0xF4FAFC, 0xC4D8E2),
        QUARTZ_FUME => pointe(0x2A221C, 0x8C7868, 0x55463A),
        FLUORITE => image(&["...aaaaa", "..abbbbba", ".abcbbbbba", ".abbcbbbba", ".abbbcbbba", ".abbbbcbba", ".abbbbbcba", "..abbbbba", "...aaaaa"], &[('a', 0x7A2E52), ('b', 0xD87EA8), ('c', 0xF8D0E2)]),
        FRANC => image(&["....aaaaa", "..aabbbbbaa", ".abbcccccbba", ".abcbbbbbcba", "abcbbcbcbbcba", "abcbbbcbbbcba", "abcbbbcbbbcba", "abcbbbcbbbcba", ".abcbbbbbcba", ".abbcccccbba", "..aabbbbbaa", "....aaaaa"], &[('a', 0x6A6E74), ('b', 0xC8CED6), ('c', 0xF4F8FC)]),
        PAIN_SEIGLE => image(&["", "....aaaaaa", "..aabbbbbbaa", ".abbcbbbcbbba", "abbbbcbbbcbbba", "abbbbbbbbbbbba", ".abbbbbbbbbba", "..aaaaaaaaaa"], &[('a', 0x4A2E1A), ('b', 0x6E4428), ('c', 0x9A6A44)]),
        TRESSE => image(&["", "..aa..aa..aa", ".abba.abba.abba", "abccbabccbabccba", "abbcbabbcbabbcba", ".abba.abba.abba", "..aa..aa..aa"], &[('a', 0x8A4E18), ('b', 0xC88434), ('c', 0xF0C070)]),
        BISCOME => image(&["", "..aaaaaaaaaa", ".abbbbbbbbbba", ".abwwwwwwwwba", ".abwrrbbggwba", ".abwrrbbggwba", ".abwwwwwwwwba", ".abbbbbbbbbba", "..aaaaaaaaaa"], &[('a', 0x4A2A16), ('b', 0x7A4A26), ('w', 0xF4EEE0), ('r', 0xC4302C), ('g', 0x4C7A3C)]),
        CARTE_COLS => image(&["", ".aaaaaaaaaaaa", ".abbbbcbbbbba", ".abbbcccbbbba", ".abbcccccbbba", ".abcccdcccbba", ".accccdddccca", ".abbbbbdbbbba", ".abbbbbbdbbba", ".aaaaaaaaaaaa"], &[('a', 0x8A7A5A), ('b', 0xEEE4C8), ('c', 0x9AA0A6), ('d', 0xC4302C)]),
        DENTELLE => image(&["", ".a.a.a.a.a.a", "aaaaaaaaaaaaa", "a.a.aaa.a.a.a", "aa.aa.aa.aa.a", "a.aaa.a.aaa.a", "aa.a.aaa.a.aa", "a.aaa.a.aaa.a", "aaaaaaaaaaaaa", ".a.a.a.a.a.a"], &[('a', 0xF6F4EE)]),
        MASQUE_FETE => image(&["...aaaaaaaa", "..abbbbbbbba", ".abbbbbbbbbba", ".abkkbbbbkkba", ".abkkbbbbkkba", ".abbbbccbbbba", ".abbbbccbbbba", ".abbbbbbbbbba", ".abwkwkwkwkba", "..abbbbbbbba", "...aaaaaaaa"], &[('a', 0x3E2416), ('b', 0x8A5A30), ('c', 0x6A4022), ('k', 0x1A1A1A), ('w', 0xF4F0E4)]),
        LENTILLE => image(&["", "....aaaaa", "..aabbbbbaa", ".abbcccbbbba", ".abcccbbbbba", ".abccbbbbbba", ".abbbbbbbbba", "..aabbbbbaa", "....aaaaa"], &[('a', 0x7A8A94), ('b', 0xD4E6EE), ('c', 0xFFFFFF)]),
        COLIS => image(&["", "..aaaaaaaaaaa", "..abbbbcbbbba", "..abbbbcbbbba", "..acccccccca", "..abbbbcbbbba", "..abbbbcbbbba", "..aaaaaaaaaaa"], &[('a', 0x6A4A2A), ('b', 0xC89A62), ('c', 0xC4302C)]),
        MONTRE_LAQUEE => image(&["......aa", ".....abba", "...cccccccc", "..cddddddddc", ".cddeeeeeeddc", ".cdeeeekeeedc", ".cdeeeekeeedc", ".cdeeeekkkedc", ".cdeeeeeeeedc", ".cddeeeeeeddc", "..cddddddddc", "...cccccccc"], &[('a', 0x7A4E18), ('b', 0xF0C85A), ('c', 0x1A1414), ('d', 0xA0201C), ('e', 0xF6F2E6), ('k', 0x2E323A)]),
        PIOLET_ARETE => image(&["..aaaaaaaaa", ".abbbbbbbbba", "..aaaacaaaa", "......cd", "......cd", "......cd", "......cd", "......cd", "......cd", "......cd", "......cd", "......ee", "......ee", ".......e"], &[('a', 0x5A6068), ('b', 0xC8D0D8), ('c', 0xB89A70), ('d', 0x8A6A44), ('e', 0x3A3E44)]),
        CLOCHETTE_CIMES => image(&[".......aa", "......a..a", ".......aa", "......bbbb", ".....bcccdb", "....bccccddb", "....bcccdddb", "....bccccddb", "...bccccccddb", "...bbbbbbbbbb", ".......ee", "........e"], &[('a', 0x8A6A2A), ('b', 0x6A8A9A), ('c', 0xE6F2F8), ('d', 0xA8C4D2), ('e', 0xF4FAFC)]),
        RIZ_GRATINE => image(&["", "...aaaaaaaaaa", "..abbcbbbcbbba", "..abcbbbcbbcba", ".adddddddddddda", ".aeeeeeeeeeeeea", "..aeeeeeeeeeea", "...aaaaaaaaaa"], &[('a', 0x5A4A3A), ('b', 0xE8B44A), ('c', 0xC4842A), ('d', 0xF4EEDC), ('e', 0xB8A08A)]),
        MONTRE_CHEMINOT => image(&["......aa", ".....abba", "...cccccccc", "..cddddddddc", ".cddeeeeeeddc", ".cdeeeekeeedc", ".cdeeeekeeedc", ".cdeeeekkkedc", ".cdeeeeeeeedc", ".cddeeeeeeddc", "..cddddddddc", "...cccccccc"], &[('a', 0x5A5E66), ('b', 0xB8C2CC), ('c', 0x3E2A1A), ('d', 0x8A5A30), ('e', 0xF6F2E6), ('k', 0x2E323A)]),
        SAC_GUIDE => image(&["....aaaaaaa", "...abbbbbbba", "..abcccccccba", "..abcdddddcba", "..abcdeeedcba", "..abcdddddcba", "..abcccccccba", "..abbbbbbbbba", "..abfffffffba", "..abbbbbbbbba", "...aaaaaaaaa"], &[('a', 0x3A2416), ('b', 0x7A5030), ('c', 0xA87048), ('d', 0x8A6040), ('e', 0xD8B070), ('f', 0xEEE8DA)]),
        LUNETTES_NEIGE => image(&["", "", "a............a", "aaaaaaaaaaaaaa", ".abbba..abbba", ".abcba..abcba", ".abbbaddabbba", "..aaa....aaa"], &[('a', 0x3A3E44), ('b', 0x3A9A9A), ('c', 0xA8E4E0), ('d', 0x8A6A44)]),
        COUVERTURE_REFUGE => image(&["", "..aaaaaaaaaaaa", "..abbbbbbbbbba", "..acccccccccca", "..abbbbbbbbbba", "..acccccccccca", "..abbbbbbbbbba", "..addddddddda", "..abbbbbbbbbba", "..aaaaaaaaaaaa"], &[('a', 0x6A3A2A), ('b', 0xEEE8DA), ('c', 0xB83A2C), ('d', 0x2A2A2A)]),
        BURGER_ALPAGE => image(&["", "....aaaaaa", "..aabbbbbbaa", ".abbcbbbcbbba", ".dddddddddddd", ".eeeeeeeeeeee", ".ffffffffffff", ".abbbbbbbbbba", "..aaaaaaaaaa"], &[('a', 0x8A5420), ('b', 0xD8984A), ('c', 0xF6E8C0), ('d', 0xF2C84A), ('e', 0x6A3A22), ('f', 0x5A9A3A)]),
        ASPHALTE => image(&["....aaa", "..aabbbaa", ".abbbcbbba", "abbcbbbbbba", "abbbbbbcbba", ".abbbbbbba", "..aaabbaa", ".....aa"], &[('a', 0x0A0A0A), ('b', 0x22201E), ('c', 0x4A4640)]),
        _ => return None,
    })
}
