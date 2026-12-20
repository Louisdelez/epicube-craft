//! Les textures de la quatrieme etape des USA : le desert, les vergers, les cultures du sud, les lacs, et ce qu'on
//! rapporte de la chasse et de la peche. Memes regles que `pixel_usa`, dont elles prennent les outils.
use crate::pixel_usa::{image, pelure, plante, viande, Gamme, Toile, FILET, GRAINS, N, STEAK};
use crate::pixels::art::{self, noise, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

/// Une texture de bloc ; None si ce bloc n'est pas d'ici.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let graine = 9000 + (b - BLOCS) * 16 + f;
    Some(match b {
        SAGUARO => saguaro(f, graine),
        JOSUE => if f == 0 { coupe(graine) } else { ecailles(graine) },
        TETE_JOSUE => plante(
            &["s......s.....s", ".s..u..s..u.s", "..su.u.su.us", "s..uv.uuvu..s", ".ssuvuuvvuss", "...uuvvvuu...s", "sssuvvvvvussss", "..uuuvvvuuu", ".s.uuvvuuu.s", "s.s.uuuuu.s.s", "...s.ununs.s", "..s...nn...s", "......nn", ".....nnn"],
            &[('s', 0xC8D088), ('u', 0x5E7C44), ('v', 0x8AA660), ('n', 0x6E5840)],
        ),
        AGAVE => agave(f),
        FIGUIER => figuier(f),
        MYRTILLIER => buisson(f, 0x2E5A30, 0x4A7E40, 0x6EA458, ('m', 0x3E4E9A), ('M', 0x8494D4), 0xF4EEE8),
        CANNEBERGIER => buisson(f, 0x3A5430, 0x587A3E, 0x84A050, ('m', 0xB8242C), ('M', 0xF06A60), 0xF4C4D0),
        POMMES_BRANCHE => pendu(f, [0xF6907A, 0xD23A30, 0x8E1E22], false),
        PECANS_BRANCHE => pendu(f, [0xC89058, 0x8E5A32, 0x5A361E], true),
        AVOCATS_BRANCHE => pendu(f, [0x7C9C4A, 0x44682E, 0x28421E], true),
        MIKANS_BRANCHE => pendu(f, [0xFFC058, 0xF08A20, 0xB85C10], false),
        PLANT_MANOOMIN => manoomin(f),
        KUZU => feuillage(graine),
        KUZU_RACINE => match f {
            0 => racines(graine, true),
            _ => racines(graine, false),
        },
        BARRAGE => barrage(graine),
        _ if culture_de(b) => return champ(b, f),
        _ => return None,
    })
}

/// Le saguaro : des cotes verticales, l'arete claire, le creux sombre, des bouquets d'epines ; dessus, l'etoile des cotes.
fn saguaro(f: Tile, graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        if f == 0 {
            let (dx, dy) = (x - 15.5, y - 15.5);
            let (d, a) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
            let cote = (a * 5.0).cos();
            return pxh(if d < 3.0 { 0xC8D098 } else if cote > 0.55 { 0x8CB468 } else if cote > -0.3 { 0x5E8C48 } else { 0x3E6836 }, G::Flat, 0.5 + cote * 0.3, 0.0);
        }
        let l = (x.floor() as i32).rem_euclid(6);
        let epine = l == 2 && (y.floor() as i32 + (x as i32 / 6) * 3).rem_euclid(6) < 2;
        if epine {
            return pxh(0xEFE6C0, G::Flat, 0.95, 0.0);
        }
        pxh([0x35602F, 0x4E7E40, 0x8CB468, 0x74A256, 0x5A8A46, 0x44703A][l as usize], G::Flat, [0.1, 0.5, 0.9, 0.7, 0.45, 0.2][l as usize], 0.0)
    })
}

/// Le tronc de Josue : des ecailles de feuilles mortes rabattues.
fn ecailles(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let rang = (y / 5.0).floor() as i32;
        let u = (x + if rang % 2 == 0 { 0.0 } else { 3.0 }).rem_euclid(32.0);
        let (l, k) = (u.rem_euclid(6.4) / 6.4, (u / 6.4) as i32);
        let v = (y / 5.0).fract();
        // La pointe de chaque ecaille descend.
        let creux = (l - 0.5).abs() * 1.6 + v * 0.75 > 1.05;
        let t = rnd(k, rang, graine);
        let c = if creux { 0x4A3A2A } else if v < 0.25 { 0x7A6448 } else if t > 0.6 { 0xB49A74 } else { 0x9A8260 };
        pxh(c, G::WoodV, if creux { 0.1 } else { 0.8 - v * 0.4 }, 0.0)
    })
}

fn coupe(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let d = ((x - 15.5).powi(2) + (y - 15.5).powi(2)).sqrt() + noise(x / 32.0, y / 32.0, 5, graine) * 2.0;
        pxh(if d > 13.5 { 0x7A6448 } else if d.rem_euclid(4.0) < 1.2 { 0xB89C70 } else { 0xD2BA8E }, G::Flat, 0.5, 0.0)
    })
}

fn agave(f: Tile) -> Art {
    let pal = [('s', 0x2E5450), ('u', 0x4E7E72), ('v', 0x7CAA98), ('w', 0xB4D2BE), ('k', 0x3A2A24), ('y', 0xF0D058), ('t', 0x8A9A58)];
    match f {
        0 => plante(&["....k...k", ".k..w..w..k", ".w.vu.uv.w", "..vuuvuuv", "...suvus"], &pal),
        1 => plante(&["......k", "..k...w...k", "..w..vw...w", "k.vu.vu..uv.k", ".wvuuvuuuvvw", "..vvuuvuuvv", "...ssuvuss"], &pal),
        2 => plante(&["......k......k", ".k....w.....w", "..w..vw....vu", "..vu.vu...uv", "k..vuvvu.uuv...k", ".wvvuuvuuuvvvww", "..uvvuuvuuvvvu", "....ssuuvuuss", "......sssss"], &pal),
        _ => plante(
            &["......yy", ".....yyyy", "......tt.yy", "..yy..t.yyyy", ".yyyy.ttt.yy", "...yy.tt", "..k..ttt.....k", "...w..tt....w", "k..vw.tu...vw.", ".w.vu.vu..uv..k", "..vvuuvvuuuv.w", "kwwvvuuvuuvvvw", "..uvvvuuvuuvvu", "....ssuuvuuss", "......sssss"],
            &pal,
        ),
    }
}

/// Des raquettes empilees, leurs epines, puis les fleurs et les figues au bord.
fn figuier(f: Tile) -> Art {
    let pal = [('s', 0x3E6A3A), ('u', 0x5C9048), ('v', 0x84B460), ('e', 0xEFE8C4), ('y', 0xF8D048), ('r', 0xC02E50), ('R', 0xF07890)];
    match f {
        0 => plante(&["....vvv", "...vueuu", "...uuuuu", "...euueu", "....uus", ".....s"], &pal),
        1 => plante(&["..vv", ".vueu", ".uuuu..vvv", ".eueu.vueuu", "..uus.uuuuu", "...uvveuueu", "....uuuuus", "....ueuus", ".....uss"], &pal),
        2 => plante(&["..y......y", ".vvv....vvv", "vueuu..vueuu", "uuuuu..uuuuu", "euueu..euueu", ".uuus.vvuus", "..uvvvvuu", "..vuuueuu", "..uueuuuu", "..euuuueu", "...uueus", "....uss"], &pal),
        _ => plante(&[".R.r.....R.r", ".r.r....Rr.r", ".vvv....vvvr", "vueuu..vueuu", "uuuuur.uuuuu", "euueuR.euueu", ".uuus.vvuus", "..uvvvvuu", "..vuuueuuR", "..uueuuuur", "..euuuueu", "...uueus", "....uss"], &pal),
    }
}

/// Un buisson a baies : petit, feuillu, en fleurs, puis charge.
fn buisson(f: Tile, s: u32, u: u32, v: u32, m: (char, u32), clair: (char, u32), fleur: u32) -> Art {
    let pal = [('s', s), ('u', u), ('v', v), m, clair, ('f', fleur), ('b', 0x5A4632)];
    match f {
        0 => plante(&["......v", "....uvu.v", "...uuvuuvu", "....suusu", ".....bsb", "......b"], &pal),
        1 => plante(&["....v...v", "..vuvu.vuv", ".vuuvuuuvuu", ".uusuvuusuvu", "..suusuusus", "...sbsubss", "....bb.b", ".....bb"], &pal),
        2 => plante(&["....v...v", "..fuvu.vfv.v", ".vuuvfuuvuuuv", ".fusuvuusfvuu", "vuuuusufuuusfu", "uufsuuuusuuvu", ".suusfusuufus", "..ssbsusbuss", "....bb.sbb", "....bb.bb", ".....bbb"], &pal),
        _ => plante(&["....v...v", "..Muvu.vMv.v", ".vmuvMuuvmuuv", ".MusumuusMvuM", "vmuuusuMuumsum", "uumMuuumsuuvM", ".sumsMusMumus", "..ssmsuMbmss", "....bm.sbm", "....bb.bb", ".....bbb"], &pal),
    }
}

/// Un fruit pendu a sa queue : le bouton, la fleur nouee, le fruit vert, le fruit mur ; long ou rond.
fn pendu(f: Tile, t: [u32; 3], long: bool) -> Art {
    let pal = [('q', 0x5A4632), ('u', 0x5A8A3E), ('v', 0x86B25A), ('w', 0xF8F0EC), ('y', 0xF0D060), ('a', t[0]), ('b', t[1]), ('c', t[2]), ('g', 0x9CC060), ('h', 0x74A044)];
    let rangs: &[&str] = match (f, long) {
        (0, _) => &["....q.....q", "...uq....wqw", "..wywv...wyw", "...w.....qw", ".........w"],
        (1, _) => &["....q.....q", "...uqv...uq", "...gh....gg", "...hh....hh"],
        (2, false) => &["....q.....q", "...uqv...uqv", "..ggh....ggh", "..ghh....ghh", "...hh"],
        (2, true) => &["....q.....q", "...uqv...uqv", "...gh....gh", "...gh....hh", "...hh....hh"],
        (_, false) => &["....q......q", "...uqv....uqv", "..aabb...aabb", ".aabbbb.aabbbb", ".abbbbc.abbbbc", ".bbbbcc.bbbbcc", "..bbcc...bbcc"],
        _ => &["....q......q", "...uqv....uqv", "...ab.....ab", "..aabb...aabb", "..abbc...abbc", "..abbc...abbc", "..bbcc...bbcc", "...cc.....cc"],
    };
    // Il pend : le dessin part du haut de sa case.
    let mut v: Vec<String> = rangs.iter().map(|r| format!("{r:.<16}")).collect();
    v.resize(16, ".".repeat(16));
    art::sprite(&v, &pal, N)
}

/// Le manoomin : des herbes d'eau droites ; mur, leurs epis penches.
fn manoomin(f: Tile) -> Art {
    let mut t = Toile::new();
    let pal: Gamme = vec![('t', 0x5C7E3A), ('u', 0x7CA04C), ('v', 0xA4C068), ('g', 0xA87C4A), ('G', 0xD4AC6C), ('f', 0xC8D490)];
    for (k, x) in [1, 3, 6, 8, 10, 13].into_iter().enumerate() {
        let haut = [12, 8, 4, 1][f as usize] + [2, 0, 1, 3, 0, 2][k];
        t.tige(x, haut, if k % 2 == 0 { 't' } else { 'u' });
        if f >= 1 {
            t.feuille(x, 13 - k as i32 % 3, if k % 2 == 0 { 1 } else { -1 }, 3, 'u', 'v');
        }
        if f == 2 {
            t.pose(x - 1, haut - 1, &[".f", "ff", "f."]);
        }
        if f == 3 {
            t.pose(x - 1, haut - 1, if k % 2 == 0 { &[".Gg", "gG.", ".gG", "Gg.", ".g"] } else { &["gG.", ".Gg", "Gg.", ".gG", "g."] });
        }
    }
    t.art(&pal)
}

/// Le kuzu : de grandes feuilles a trois lobes qui se recouvrent, des trous ou l'on voit dessous.
fn feuillage(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let mut vu: Option<(u32, f32)> = None;
        for k in 0..15 {
            let (cx, cy) = (rnd(k, 1, graine) * 32.0, rnd(k, 2, graine) * 32.0);
            let enroule = |v: f32| (v + 48.0).rem_euclid(32.0) - 16.0;
            let (dx, dy) = (enroule(x - cx), enroule(y - cy));
            let lobe = |ox: f32, oy: f32, r: f32| ((dx - ox).powi(2) + (dy - oy).powi(2)).sqrt() < r;
            if lobe(0.0, 2.2, 3.1) || lobe(-2.7, -1.2, 2.6) || lobe(2.7, -1.2, 2.6) {
                let t = rnd(k, 3, graine);
                let nervure = dx.abs() < 0.6 || (dy + 1.2).abs() < 0.5 && dx.abs() < 3.6;
                let c = if nervure { 0xA4C86A } else if dy + dx < -1.0 { 0x7CAC4A } else if t > 0.5 { 0x568A38 } else { 0x447630 };
                vu = Some((c, 0.4 + t * 0.5));
            }
        }
        vu.and_then(|(c, h)| pxh(c, G::Flat, h, 0.0))
    })
}

/// La racine de kuzu : des cordes brunes serrees ; dessus, les feuilles en repartent.
fn racines(graine: u32, dessus: bool) -> Art {
    let fond = shape(N, graine, true, move |x, y| {
        let k = (x / 4.0).floor();
        let w = (x + (y * 0.4 + k).sin() * 1.6).rem_euclid(4.0);
        pxh(if w < 0.9 { 0x3E2C1E } else if w < 2.2 { 0x8A6A46 } else { 0x6A4E34 }, G::WoodV, (w / 4.0).min(0.9), 0.0)
    });
    if dessus { fond.over(&feuillage(graine)) } else { fond }
}

/// Le barrage : des branches rongees, en travers, la boue entre elles.
fn barrage(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let mut c: Option<(u32, f32)> = None;
        for k in 0..9 {
            let (y0, pente) = (k as f32 * 3.7 + rnd(k, 1, graine) * 2.0, (rnd(k, 2, graine) - 0.5) * 0.5);
            let d = (y - y0 - (x - 16.0) * pente + 48.0).rem_euclid(32.0) - 16.0;
            if d.abs() < 1.6 {
                let ronge = (x - rnd(k, 3, graine) * 32.0).abs() < 2.0;
                c = Some((if ronge { 0xE4C898 } else if d < -0.5 { 0x9A7650 } else if d < 0.8 { 0x76563A } else { 0x523A28 }, 0.9 - d.abs() * 0.3));
            }
        }
        let (c, h) = c.unwrap_or((if noise(x / 32.0, y / 32.0, 8, graine) > 0.55 { 0x4A3C30 } else { 0x3A2E26 }, 0.1));
        pxh(c, G::WoodV, h, 0.0)
    })
}

/// Les cinq cultures du sud, du semis (0) a la recolte (7).
fn champ(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let s = f as i32;
    let mur = s == 7;
    let mut t = Toile::new();
    let verts: Gamme = vec![('t', 0x4C7A32), ('u', 0x68983E), ('v', 0x8CBC58), ('b', 0x6E5438)];
    let avec = |plus: &[(char, u32)]| -> Gamme { verts.iter().chain(plus).copied().collect() };
    // Les plants dresses : leurs tiges, et des feuilles de part et d'autre.
    let mut plants = |t: &mut Toile, xs: &[i32], haut: i32| {
        for (k, &x) in xs.iter().enumerate() {
            let h = (14 - s * (14 - haut) / 7 + k as i32 % 2).max(haut);
            t.tige(x, h, 't');
            for (j, y) in (h..15).step_by(2).enumerate() {
                let d = if (j + k) % 2 == 0 { 1 } else { -1 };
                t.pose(x + if d > 0 { 1 } else { -3 }, y, &["uvu", ".u"]);
            }
        }
    };
    Some(match b {
        TOMATIER | PIMENTIER => {
            let pal = if b == TOMATIER { avec(&[('r', 0xD8382C), ('R', 0xF88868), ('g', 0xA8C860), ('f', 0xF8E060)]) } else { avec(&[('r', 0xD02420), ('R', 0xF06048), ('g', 0x5EA040), ('f', 0xF8F4EC)]) };
            if b == TOMATIER && s >= 3 {
                // Son tuteur.
                t.tige(4, 13 - s, 'b');
                t.tige(11, 13 - s, 'b');
            }
            plants(&mut t, &[5, 10], if b == TOMATIER { 2 } else { 5 });
            let places = [(2, 9), (7, 6), (12, 8), (7, 11), (11, 12), (3, 13)];
            for (k, &(x, y)) in places.iter().enumerate() {
                match s {
                    4 | 5 if k % 2 == 0 => t.p(x, y, 'f'),
                    6 => t.pose(x, y, &["gg", "gg"]),
                    7 if b == TOMATIER => t.pose(x, y, &["Rr", "rr"]),
                    7 => t.pose(x, y, &["g", "R", "r", "r"]),
                    _ => {}
                }
            }
            t.art(&pal)
        }
        PLANT_GOMBO => {
            plants(&mut t, &[4, 11], 1);
            for (k, &(x, y)) in [(6, 5), (2, 8), (13, 4), (9, 8), (6, 10)].iter().enumerate() {
                match s {
                    5 | 6 if k % 2 == 0 => t.pose(x - 1, y, &["f.f", ".k", "f.f"]),
                    7 => t.pose(x, y - 1, &[".g", "gG", "gG", "G"]),
                    _ => {}
                }
            }
            t.art(&avec(&[('g', 0xB4D070), ('G', 0x7CA044), ('f', 0xF8F0B8), ('k', 0x8A2A48)]))
        }
        PLANT_ARACHIDE => {
            plants(&mut t, &[3, 8, 13], 7);
            if (4..7).contains(&s) {
                t.p(5, 10, 'f');
                t.p(10, 11, 'f');
            }
            if mur {
                t.pose(1, 13, &[".aa", "aba", ".bb"]);
                t.pose(6, 14, &["aba", "bb"]);
                t.pose(11, 13, &["aa", "ba", "bb"]);
            }
            t.art(&avec(&[('a', 0xE4C088), ('b', 0xB88A50), ('f', 0xF8D040)]))
        }
        PLANT_PATATE => {
            // Des lianes rampantes aux feuilles en coeur.
            for k in -(s + 1)..=(s + 1) {
                t.p(8 + k, 15 - (k.abs() % 3 == 2) as i32, 't');
            }
            for (k, x) in [7, 3, 11, 0, 13, 5, 9].into_iter().enumerate() {
                if k as i32 <= s {
                    t.pose(x, 11 + (k as i32 % 3) - (s > 4) as i32, &["u.u", "uvu", ".u"]);
                }
            }
            if (4..7).contains(&s) {
                t.pose(8, 8, &["f.f", ".k"]);
            }
            if mur {
                t.pose(2, 13, &[".rr", "rRr", "rr"]);
                t.pose(10, 14, &["rRr", ".rr"]);
            }
            t.art(&avec(&[('r', 0xB84E3A), ('R', 0xE08A68), ('f', 0xF0D8F4), ('k', 0x9A4A9A)]))
        }
        _ => return None,
    })
}

/// Un plat dans son bol : ce qui affleure, sur un bol de bois.
pub(crate) fn bol(dessus: [&str; 3], pal: &[(char, u32)]) -> Art {
    let mut p: Gamme = vec![('B', 0x5A3E28), ('n', 0xA67C50), ('m', 0x7E5A3A)];
    p.extend_from_slice(pal);
    image(&["", "", dessus[0], dessus[1], dessus[2], ".BnBBBBBBBBBmB", ".BnnnnnnnnnmmB", "..BnnnnnnnmmB", "..BnnnnnnmmmB", "...BnnnnmmmB", "....BBmmmBB", "......BBB"], &p)
}

pub(crate) fn poisson(id: u32, cuit: bool) -> Art {
    let chat = matches!(id, ap::POISSON_CHAT | ap::POISSON_CHAT_GRILLE);
    let t: [u32; 4] = match (chat, cuit) {
        (true, false) => [0x9AA0A8, 0x6A727C, 0x444A54, 0xE0DCD0],
        (false, false) => [0xA8B46A, 0x74863E, 0x4A5A2A, 0xECE8CC],
        (true, true) => [0xD8A868, 0xA8743C, 0x744824, 0xF0D8A8],
        (false, true) => [0xE4B870, 0xB88440, 0x80542A, 0xF4DCA8],
    };
    let pal = [('a', t[0]), ('b', t[1]), ('c', t[2]), ('w', t[3]), ('k', 0x1E1C1E), ('m', shade(t[2], 0.7))];
    if chat {
        image(&["............cc", "...........cb", ".........bbbc", ".......bbbbcc", "......abbbc", ".....aabbbc", "....aabbbc.c", "...aabbbcc", ".m.abkbbcw", "..maabbcww", "m..wabbww", ".mmwwwww", "...m.mm", "..m....m"], &pal)
    } else {
        image(&["...........c.c", "..........cbcb", ".....cc.c.bbb", "....cbcbcbbbc", "....bbcbbbcb", "...abbbcbbbcc", "..aabcbbcbb", ".aabbbbcbbw", ".abkbbbbbww.c", "aabbbbbbwwcc", "ccbbbbwww.c", ".wbbwwww", "..wwww"], &pal)
    }
}

fn crustace(id: u32) -> Art {
    let t = match id {
        ap::HOMARD_CRU => [0x6A7A94, 0x3E4C68, 0x26304A],
        ap::CRABE_CRU => [0x8CB4D0, 0x4C7CA8, 0x2E4E78],
        _ => [0xF89068, 0xDC4A30, 0x9C2820],
    };
    let pal = [('a', t[0]), ('b', t[1]), ('c', t[2]), ('k', 0x1A181C), ('w', 0xF4E8D8)];
    if matches!(id, ap::HOMARD_CRU | ap::HOMARD_CUIT) {
        image(&["..bb.......bb", ".aabb.....aabb", ".ab.b.c.c.ab.b", ".abbc.k.k.abbc", "..bc..bab..bc", "...bb.bab.bb", "....bbabbbb", ".c..babbbc..c", "..cccabbbccc", "....cabbbc", "..cc.abbc.cc", ".....bbbc", ".....abbc", ".....cbbc", "....bacbab", "....bb.bb"], &pal)
    } else {
        image(&["", "", ".bb........bb", "aab.b....b.abb", "ab.bb.k.k.bb.b", ".bbc..b.b..cbb", "..cbaaaaaabbc", ".c.abaabbabb.c", "c.aabbbbbbbbc.c", "..babbwbbwbbc", ".cc.bbbbbbc.cc", "c...cccccc....c", "..cc......cc"], &pal)
    }
}

/// Le dessin d'un objet ; None s'il n'est pas d'ici.
pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    let grains = |a: u32, b: u32, c: u32| image(&GRAINS, &[('a', a), ('b', b), ('c', c)]);
    // Une galette de tarte : la pate tressee, la garniture.
    let tarte = |a: u32, b: u32, c: u32| image(&["", "", "....pppppp", "..ppabababpp", ".pqbababbabqp", ".pabqqababqap", "pabaabqqabbabp", "qbabbabaqbabaq", "qqabababbabaqq", "cqqqbabaabqqqc", ".ccqqqqqqqqcc", "...cccccccc"], &[('p', 0xF0CC88), ('q', 0xD09C54), ('c', 0x98682E), ('a', a), ('b', b), ('A', c)]);
    Some(match id {
        FIGUE_BARBARIE => image(&["", ".....ccc", "....cRrrc", "....aRrrrb", "...aRrerrrb", "...arrrrerb", "..arerrrrrb", "..arrrrrerb", "..arrerrrrb", "..arrrrerb", "...arrrrrb", "....bbbbb"], &[('a', 0xF090A0), ('R', 0xF8A8B0), ('r', 0xC83458), ('b', 0x841E3C), ('c', 0x8CA850), ('e', 0xF4DCA0)]),
        COEUR_AGAVE | AGAVE_CONFIT => {
            let t = if id == COEUR_AGAVE { [0xF0F0D0, 0xC8D4A0, 0x8CA468, 0x5E7C4C] } else { [0xF4C878, 0xC8863C, 0x8C5222, 0x5C3216] };
            image(&["......d.d", "...d.dcd.d", "....dccccd", "...acdacdac", "..aabcabcabc", "..cabcabcabcd", ".aabbcabbcabc", ".cabcaabcaabc", ".bcabbcabbcad", "..cabcaabcad", "..dcabbcabcd", "...dccabccd", ".....dddd"], &[('a', t[0]), ('b', t[1]), ('c', t[2]), ('d', t[3])])
        }
        NOIX_PECAN => image(&["", ".........aa", ".......aabbb", "......abbcbbc", ".....abcbbcbc", ".....abbcbbcc", "..aa.bcbbcbc", ".abbbcbcbbcc", "abcbbcbbccc", "abbcbbcc", "bcbbcbc", "bbcbbcc", ".ccbcc"], &[('a', 0xD8A068), ('b', 0xA06A3A), ('c', 0x6A4022)]),
        AVOCAT => image(&["...........ss", ".........ssGGs", ".......ssGggGs", "......sGgggggs", ".....sGggyygGs", "....sGgyyyygGs", "....sgyynnyygs", "...sGgynNnnygs", "...sgyynnnmygs", "...sgyynnmmgGs", "...sGgyymmygs", "....sGgyyygGs", ".....ssGGGss", ".......sss"], &[('s', 0x2E3E22), ('G', 0x7CA044), ('g', 0xBCD47C), ('y', 0xF0EEA8), ('n', 0x8E5630), ('N', 0xD09860), ('m', 0x5E3418)]),
        MYRTILLES => image(&["", "....u", "...uvu..aa", "..u.uv.abbm", "......mabkbm", "...aa.mbkkbm", "..abbm.bbbm", ".abkbbm.mmaa", ".bkkkbm..abbm", ".bbkbbm.abkbbm", "..bbbm..bkkkbm", "...mm...bbkbbm", ".........bbbm", "..........mm"], &[('a', 0xA4B4EC), ('b', 0x5468B4), ('k', 0x2A2E5E), ('m', 0x36407E), ('u', 0x4C7A32), ('v', 0x84B450)]),
        TOMATE => image(&["......t", "...u..tu.uu", "...uvuuvuu", "..aauuvuubbb", ".aaabbubbbbbb", ".abaabbbbbbbc", "aabbbbbbbbbbcc", "aabbbbbbbbbbcc", "abbbbbbbbbbbcc", "bbbbbbbbbbbccc", ".bbbbbbbbbccc", ".cbbbbbbbcccc", "..cccbbccccc", "....cccccc"], &[('a', 0xF89878), ('b', 0xDC3A2C), ('c', 0x98221E), ('t', 0x5A4632), ('u', 0x4C8232), ('v', 0x84B450)]),
        PIMENT => image(&["............tt", "...........tt", ".........uuu", "........uuvu", "........abbuu", ".......abbbc", "......aabbbc", "......abbbc", ".....abbbbc", "....abbbbc", "...abbbbc", "..abbbcc", ".abbcc", "bbcc"], &[('a', 0xF88868), ('b', 0xD82820), ('c', 0x921818), ('t', 0x4C7A32), ('u', 0x5C9038), ('v', 0x8CBC58)]),
        GOMBO => image(&["...........tt", "..........tttt", ".........uttu", "........avbuc", ".......avbvbc", "......avbvbbc", ".....avbvbbc", "....avbvbbc", "...avbvbbc", "...vbvbbc", "..avvbbc", "..vbbc", ".abbc", ".bc", "c"], &[('a', 0xD4E89C), ('v', 0xB0CC70), ('b', 0x88AC4C), ('c', 0x567A30), ('t', 0x5A6E34), ('u', 0x6E9040)]),
        ARACHIDES => image(&["", "..........aa", "........aabbb", ".......abcbbc", "......abbbcbb", "......bcbbbc", ".aaa..abbcc", "abbba.bcbbb", "bcbbbabbbcbc", "bbcbcbbcbbbc", "cbbbcbcbbbcc", ".cccbbbbcc", "....ccccc"], &[('a', 0xF4D8A8), ('b', 0xD8AC70), ('c', 0x9C7040)]),
        PATATE_DOUCE | PATATE_DOUCE_ROTIE => {
            let t = if id == PATATE_DOUCE { [0xE89878, 0xBC5840, 0x7E3430] } else { [0xF8B858, 0xD87C28, 0x6E3A22] };
            image(&["", "..........aa.c", "........aabbbc", ".......abbbbb", ".....aabbcbbc", "....abbbbbbbc", "...abbcbbbbc", "..abbbbbbbcc", ".abbbbbcbbc", ".abbcbbbbcc", ".bbbbbbbcc", ".cbbbbccc", "c.cccc"], &[('a', t[0]), ('b', t[1]), ('c', t[2])])
        }
        MANOOMIN => image(&["", ".......a", "..a....ab....a", "..ab..abb...ab", "...bb..bc..abb", "a...bc..c..bc", "ab...c.a..bc", ".bb...aab..c", "..bc...bbc..a", "...c.a..bc.ab", ".a...ab..c.bc", ".ab...bb...c", "..bc...bc", "...c....c"], &[('a', 0xA87C50), ('b', 0x6A4A30), ('c', 0x3A281C)]),
        BOL_MANOOMIN => bol(["....gGrgGg", "..GgrgGgGgrG", ".BgGgGrgGgGgGB"], &[('g', 0x6A4A30), ('G', 0xB48A58), ('r', 0xC8282E)]),
        GUMBO => bol(["....rgobrg", "..oborgobrog", ".BobrobogbrobB"], &[('r', 0xD84030), ('g', 0x88AC4C), ('o', 0xC07830), ('b', 0x8A4A20)]),
        GUACAMOLE => bol(["....gvgrvg", "..vgvgvgvrgv", ".BgvgrgvgvgvgB"], &[('g', 0x8CB048), ('v', 0xBCD47C), ('r', 0xD83A2C)]),
        SEAU_SEVE => image(&["....kkkkkk", "..kk......kk", ".k..........k", "k............k", "kkkkkkkkkkkkkk", "kLwwvwwwwvwwik", "kLLvwwwvwwigik", ".kLLLLLLLLggk", ".kLlllllllgik", ".kLlllllllgik", "..kLlllllgik", "..kLlllllgik", "..kkllllggkk", "....kkkkkk"], &[('k', 0x3A3E46), ('L', 0xF0F4F8), ('l', 0xC8D0D8), ('g', 0x98A2AC), ('i', 0x6A727C), ('w', 0xE4EEF0), ('v', 0xFFFFFF)]),
        SIROP_ERABLE => image(&[".....nnnn", ".....nmmn", "......gg", "......gg.gg", "....gwgggg.g", "...gwabbbg.g", "..gwabbbbbgg", "..gabbeebbcg", "..gabeeeebcg", "..gabbeebbcg", "..gabbbebbcg", "..gbbbbbbccg", "...gbbbbccg", "....gggggg"], &[('n', 0xC89E6C), ('m', 0x8C6844), ('g', 0x9CB0BC), ('w', 0xFFFFFF), ('a', 0xF0A048), ('b', 0xB85E1C), ('c', 0x7A3812), ('e', 0xF8D8A0)]),
        MIKAN => image(&["........u", "......tuvuu", ".....ut.uu", "...aaabtbb", "..aaabbbbbbb", ".aabbbcbbbbbb", ".abbbbbbbbcbbc", ".abcbbbbbbbbbc", ".bbbbbbcbbbbcc", ".bbbbbbbbbbbcc", "..bbcbbbbcbcc", "...ccbbbbccc", ".....ccccc"], &[('a', 0xFFC868), ('b', 0xF59020), ('c', 0xC46410), ('t', 0x5A4632), ('u', 0x3C7A34), ('v', 0x7CB050)]),
        GRAINES_KUZU => grains(0x9A7450, 0x5E4028, 0x38241A),
        TARTE_PECANS => tarte(0x9A5E2E, 0x6A3C1C, 0),
        TARTE_MYRTILLES => tarte(0x5C6AC0, 0x30387C, 0),
        CREPES => image(&["", "......yy", ".....yyyy.s", "...aassyssaaa", "..aasssssssaaa", ".abbssbssbbsbbb", ".cbbsbbsbbbscc", ".acccsccscccaaa", ".abbbsbbbbbbbbb", ".ccbbsbbbbbbccc", ".aaccccccccccaa", "..bbbbbbbbbbbb", "...cccccccccc", "wwwwwwwwwwwwwww", "..eeeeeeeeeee"], &[('a', 0xF4CC88), ('b', 0xDCA456), ('c', 0xA8702E), ('s', 0x9C4C18), ('y', 0xFFF0A0), ('w', 0xF4F2EC), ('e', 0xC4C0B8)]),
        GIBIER_CRU | GIBIER_GRILLE => viande(&FILET, id == GIBIER_GRILLE, [0xD86058, 0xA83038, 0x701C28], [0xA46A3E, 0x784626, 0x4E2C18]),
        ALLIGATOR_CRU | ALLIGATOR_GRILLE => viande(&STEAK, id == ALLIGATOR_GRILLE, [0xF8E0D4, 0xECBCB0, 0xC48C88], [0xE8B870, 0xC08A48, 0x8A5C2C]),
        POISSON_CHAT | POISSON_CHAT_GRILLE => poisson(id, id == POISSON_CHAT_GRILLE),
        ACHIGAN | ACHIGAN_GRILLE => poisson(id, id == ACHIGAN_GRILLE),
        HOMARD_CRU | HOMARD_CUIT | CRABE_CRU | CRABE_CUIT => crustace(id),
        FOURRURE => pelure([0xB48A60, 0x8A623E, 0x5E4028]),
        SONNETTE => image(&["", "...........k", ".........aak", "........abbc", ".......kbbc", "......akkc", ".....abbkc", "....kbbbc", "....akkc", "...abbkc", "..kbbbc", "..akkc", ".abbc", ".bbc", "bc"], &[('a', 0xF0DCB0), ('b', 0xCCAC78), ('c', 0x8E6C44), ('k', 0x5A4230)]),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bloc et chaque objet de l'etape a son dessin, et deux ages d'un buisson ne se ressemblent pas.
    #[test]
    fn tout_est_dessine() {
        for b in ap::SAGUARO..=ap::BARRAGE {
            let n = ap::neuf(b).unwrap();
            let arts: Vec<Art> = (0..n.textures as Tile).map(|f| bloc(b, f).unwrap_or_else(|| panic!("{} {f}", n.mot))).collect();
            assert!(arts.windows(2).all(|w| w[0].px != w[1].px), "{}", n.mot);
        }
        for id in ap::FIGUE_BARBARIE..=ap::SONNETTE {
            let a = objet(id).unwrap_or_else(|| panic!("{}", ap::objet_de(id).unwrap().mot));
            let pleins = a.px.iter().filter(|p| **p >> 24 != 0).count();
            assert!((120..=1000).contains(&pleins), "{} : {pleins}", ap::objet_de(id).unwrap().mot);
        }
    }
}
