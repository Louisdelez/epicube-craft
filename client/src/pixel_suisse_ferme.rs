//! Les textures de la ferme de la Suisse (lots B1, B4 et M5 de son plan) : les champs, le chaudron, la presse,
//! l'etagere et les meules a chaque age, le lait, le caille, les fromages, la laine, les graines et les legumes. Les
//! regles sont celles des USA (`pixel_usa`) : des dessins de 16 nets, peu de tons, la lumiere en haut a gauche.
use crate::pixel_usa::{image, Gamme, Toile, GRAINS, N};
use crate::pixels::art::{self, noise, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport::{self as ap, *};
use shared::blocks::Tile;

/// Le dessin d'une texture de la ferme suisse ; None si ce n'en est pas une.
pub fn art(tile: Tile) -> Option<Art> {
    if let Some(k) = tile.checked_sub(T_BLOCS).filter(|k| *k < ap::NEUFS.len() as Tile * 16) {
        let b = BLOCS + k / 16;
        return (neuf(b)?.pays == "suisse").then(|| bloc(b, k % 16)).flatten();
    }
    let id = OBJETS + tile.checked_sub(T_OBJETS).filter(|k| *k < ap::OBJETS_NEUFS.len() as Tile)?;
    (objet_de(id)?.pays == "suisse").then(|| objet(id)).flatten()
}

fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

// ---------------------------------------------------------------- les blocs

fn bloc(b: u32, f: Tile) -> Option<Art> {
    if f >= neuf(b)?.textures as Tile {
        return None;
    }
    let graine = 9100 + (b - BLOCS) * 16 + f;
    Some(match b {
        _ if culture_de(b) => champ(b, f),
        CHAUDRON_CUIVRE => match f {
            0 => cuivre(graine),
            1 => flammes(graine),
            _ => caille_dans_le_chaudron(graine),
        },
        PRESSE_FROMAGE => match f {
            0 => art::planks(&crate::pixel_usa::trois([0x9A7A52, 0xB8966A, 0xD2B488]), "abcd", N, graine),
            _ => toile(graine),
        },
        ETAGERE_CAVE => art::planks(&crate::pixel_usa::trois([0x4E3A28, 0x664C34, 0x806244]), "abcd", N, graine),
        _ if shared::suisse::fromage::est_meule(b) => croute(b, f as u8, graine),
        _ => return None,
    })
}

/// Le cuivre martele du chaudron : des cupules claires et sombres, des reflets.
fn cuivre(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = art::cells(x / 32.0, y / 32.0, 4, 4, 0.7, graine);
        let creux = c.f1 < 0.09;
        let bord = c.f2 - c.f1 < 0.05;
        let col = if bord { 0x8E4A22 } else if creux { 0xE89A5C } else if rnd(c.id as i32, 3, graine) > 0.5 { 0xC8743C } else { 0xB4642E };
        pxh(col, G::Flat, if creux { 0.7 } else { 0.4 }, if creux { 0.5 } else { 0.1 })
    })
}

/// Le feu sous le chaudron : des langues jaunes et orange sur des braises.
fn flammes(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let langue = (noise(x / 32.0, 0.0, 4, graine) * 18.0 + 6.0).floor();
        let h = 31.0 - y;
        let col = if h < 3.0 {
            if rnd(x as i32 / 2, 7, graine) > 0.5 { 0x8A2A14 } else { 0x4A1C10 }
        } else if h < langue * 0.45 {
            0xFFE070
        } else if h < langue * 0.75 {
            0xFFA030
        } else if h < langue {
            0xD8501C
        } else {
            0x2A1610
        };
        pxh(col, G::Flat, 0.5, if h < langue { 0.4 } else { 0.0 })
    })
}

/// Le lait qui caille au chaudron : un blanc creme, des grumeaux, un peu de petit-lait.
fn caille_dans_le_chaudron(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = art::cells(x / 32.0, y / 32.0, 5, 5, 0.8, graine);
        let col = if c.f2 - c.f1 < 0.04 { 0xD8D4B0 } else if c.f1 < 0.08 { 0xFFFFF4 } else { 0xF4EEDA };
        pxh(col, G::Flat, 0.5, 0.1)
    })
}

/// La toile de lin qui cercle le moule : une trame serree.
fn toile(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let fil = (xi + yi) % 2 == 0;
        let col = if yi % 8 == 0 { 0xA89878 } else if fil { 0xE8DEC6 } else { 0xD4C8AC };
        pxh(col, G::Flat, 0.4, 0.0)
    })
}

/// La croute d'une meule : sa pate a son etage, plus sombre avec l'age ; durcie, grisee et fendillee.
fn croute(b: u32, etat: u8, graine: u32) -> Art {
    let tons: [u32; 4] = match b {
        // La pate molle : une fleur blanche, duveteuse.
        MEULE_PLAINE => [0xF6F2E6, 0xF2ECDC, 0xE8DEC6, 0xDACCAC],
        // Le fromage a racler : une croute morgee, orangee.
        MEULE_MONTAGNE => [0xF2DCA8, 0xE4AE68, 0xCC8A46, 0xAE6E34],
        // La meule d'alpage : brun dore, marquee d'un poincon.
        _ => [0xF4DE9E, 0xE0B462, 0xBC8C3C, 0x92682C],
    };
    let age = etat.min(3) as usize;
    let durcie = etat >= 4;
    let base = if durcie { mix(tons[3], 0x7E766A, 0.45) } else { tons[age] };
    let plaine = b == MEULE_PLAINE;
    shape(N, graine, true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let n = noise(x / 32.0, y / 32.0, 8, graine);
        // Le cercle du poincon de l'alpage.
        let (dx, dy) = (x - 15.5, y - 15.5);
        let r = (dx * dx + dy * dy).sqrt();
        if b == MEULE_ALPAGE && (r - 8.0).abs() < 0.8 {
            return pxh(shade(base, 0.72), G::Flat, 0.3, 0.0);
        }
        if durcie && (rnd(xi / 3, yi, graine) > 0.93 || (xi * 7 + yi * 3) % 29 == 0) {
            return pxh(shade(base, 0.6), G::Flat, 0.2, 0.0);
        }
        let col = if plaine && rnd(xi, yi, graine + 1) > 0.8 {
            0xFFFFFF
        } else if n > 0.66 {
            shade(base, 1.08)
        } else if n < 0.3 {
            shade(base, 0.88)
        } else {
            base
        };
        pxh(col, G::Flat, 0.5, 0.05)
    })
}

/// Les champs : chaque culture a ses huit stades.
fn champ(b: u32, f: Tile) -> Art {
    let s = (f % 8) as i32;
    let mur = s == 7;
    let mut t = Toile::new();
    let jeune = |t: &mut Toile, xs: &[i32], c: char| {
        for x in xs {
            t.tige(*x, 15 - s.min(2), c);
        }
    };
    match b {
        POMMES_DE_TERRE => {
            let pal: Gamme = vec![('t', 0x4C7A32), ('u', 0x649A40), ('v', 0x88BC58), ('y', if mur { 0xB0A040 } else { 0x7CA848 }), ('f', 0xF4F0FA), ('p', 0xB89AD8), ('o', 0xC8A070)];
            for (k, x) in [3, 8, 13].into_iter().enumerate() {
                let haut = 13 - s.min(5) - k as i32 % 2;
                t.tige(x, haut + 1, 't');
                for y in (haut..15).step_by(2) {
                    t.pose(x - 2, y, if mur { &["y.y.y"] } else { &["uv.vu"] });
                }
                if (4..7).contains(&s) {
                    t.pose(x - 1, haut - 2, &["f.f", ".p."]);
                }
            }
            if mur {
                t.pose(5, 14, &["oo...oo"]);
            }
            t.art(&pal)
        }
        SEIGLE | ORGE | EPEAUTRE => {
            // Des tiges serrees qui blondissent ; le seigle est haut et bleute, l'orge a la barbe longue, l'epeautre roux.
            let (vert, mur_c, epi) = match b {
                SEIGLE => ([0x5A8C5A, 0x7AAE76], [0xB8A878, 0xD0C090], [0x9C9070, 0xC8BC98]),
                ORGE => ([0x6A9A3C, 0x8AB858], [0xD8C070, 0xEAD898], [0xE4D088, 0xF4E8B4]),
                _ => ([0x5C8A34, 0x7CAE48], [0xB88448, 0xD0A060], [0xA86A38, 0xC8884C]),
            };
            let pal: Gamme = if mur { vec![('t', mur_c[0]), ('u', mur_c[1]), ('g', epi[1]), ('o', epi[0])] } else { vec![('t', vert[0]), ('u', vert[1]), ('g', epi[1]), ('o', epi[0])] };
            let plus = if b == SEIGLE { 2 } else { 0 };
            for (k, x) in [1, 3, 5, 7, 9, 11, 13, 14].into_iter().enumerate() {
                let haut = (14 - s - plus - (k as i32 * 5 % 3) - if s > 3 { 2 } else { 0 }).max(1);
                t.tige(x, haut, if k % 2 == 0 { 't' } else { 'u' });
                if s >= 5 {
                    let barbe: &[&str] = match b {
                        ORGE => if k % 2 == 0 { &["g...", ".g..", "..go", "..og", "..go"] } else { &["...g", "..g.", "og..", "go..", "og.."] },
                        _ => if k % 2 == 0 { &["g..", ".go", "go.", ".go"] } else { &["..g", "og.", ".og", "og."] },
                    };
                    t.pose(x - 1, haut - 3, barbe);
                }
            }
            t.art(&pal)
        }
        LIN => {
            let pal: Gamme = vec![('t', 0x5A8A3E), ('u', if mur { 0xA89060 } else { 0x7AAA52 }), ('f', 0x6E9CE0), ('F', 0xA8C8F4), ('o', 0x9A7440)];
            for (k, x) in [2, 5, 8, 11, 14].into_iter().enumerate() {
                let haut = (13 - s - (k as i32 % 2)).max(2);
                t.tige(x, haut, if k % 2 == 0 { 't' } else { 'u' });
                if (4..7).contains(&s) {
                    t.pose(x - 1, haut - 2, &[".F.", "FfF", ".F."]);
                } else if mur {
                    t.pose(x - 1, haut - 1, &["o.o", ".o."]);
                }
            }
            t.art(&pal)
        }
        CHOUX => {
            let pal: Gamme = vec![('t', 0x3E6E48), ('u', 0x5E9468), ('v', 0x86B88E), ('w', 0xC4E0B0), ('x', 0xA4CC94)];
            if s < 2 {
                jeune(&mut t, &[4, 11], 'u');
                t.pose(3, 13 - s, &["v.v"]);
                t.pose(10, 13 - s, &["v.v"]);
                return t.art(&pal);
            }
            let r = 2 + s.min(6);
            for k in 0..=r * 2 {
                let dx = k - r;
                let h = r - dx.abs() / 2;
                t.tige(8 + dx, (15 - h).max(4), if dx.abs() % 3 == 0 { 't' } else { 'u' });
            }
            if s >= 4 {
                let tete: &[&str] = if mur { &["..wwww..", ".wwxwwww", "wwxwwxww", "wwwwxwww", ".xwwwwx."] } else { &["..vvvv..", ".vvxvvvv", "vvvvxvvv", ".vxvvvx."] };
                t.pose(4, 15 - r, tete);
            }
            t.art(&pal)
        }
        POIREAUX => {
            let pal: Gamme = vec![('t', 0x3C6A5A), ('u', 0x5A8E78), ('v', 0x86B4A0), ('w', 0xF0F0E4), ('x', 0xD4E0C0)];
            for x in [3, 8, 13] {
                let haut = (13 - s * 2 + (x % 2)).max(1);
                t.tige(x, haut, 'u');
                t.feuille(x, haut + 3, 1, 2 + s.min(3), 't', 'v');
                t.feuille(x, haut + 5, -1, 2 + s.min(3), 'u', 'v');
                if s >= 4 {
                    t.pose(x, 12, if mur { &["w", "w", "x", "w"] } else { &["x", "w", "w"] });
                }
            }
            t.art(&pal)
        }
        OIGNONS => {
            let pal: Gamme = vec![('t', 0x4E7E3A), ('u', if mur { 0xB0A456 } else { 0x72A850 }), ('o', 0xD8A048), ('O', 0xF0C878), ('d', 0xA47030)];
            for (k, x) in [2, 6, 10, 14].into_iter().enumerate() {
                let haut = (13 - s - (k as i32 % 2) * 2).max(2);
                t.tige(x, haut, 'u');
                t.tige(x + 1, haut + 2, 't');
                if s >= 5 {
                    t.pose(x - 1, 13, &[".OO.", "Oood", ".dd."]);
                }
            }
            t.art(&pal)
        }
        _ => {
            // La betterave : de larges feuilles aux nervures rouges ; mure, sa racine sort de terre.
            let pal: Gamme = vec![('t', 0x9C2844), ('u', 0x4E8A3C), ('v', 0x72B058), ('r', 0x8A1C3C), ('R', 0xB83860)];
            for x in [4, 11] {
                let haut = (13 - s - s / 2).max(2);
                t.tige(x, haut, 't');
                for (j, y) in ((haut + 1)..14).step_by(3).enumerate() {
                    let d = if j % 2 == 0 { 1 } else { -1 };
                    t.pose(x + if d > 0 { 1 } else { -3 }, y - 1, &["uv", "vuu"]);
                }
                if mur {
                    t.pose(x - 1, 13, &[".R.", "RrR", ".r."]);
                }
            }
            t.art(&pal)
        }
    }
}

// ---------------------------------------------------------------- les objets

/// Un seau de bois cercle de fer, plein : `lait` sa couleur, `marque` la fleur ou le brin de son etage.
fn seau(lait: [u32; 2], marque: Option<(u32, &[&str])>) -> Art {
    let mut rangs: Vec<String> = ["", "...kkkkkkkk", "..kLLLLLLLLk", "..kwwwwwwwwk", "..kgwwwwwwgk", "..kiggggggik", "..kgiiiiiigk", "...kggggggk", "...kiiiiiik", "...kggggggk", "....kiiiik", "....kkkkkk"].iter().map(|s| s.to_string()).collect();
    if let Some((_, m)) = marque {
        for (j, r) in m.iter().enumerate() {
            let mut l: Vec<char> = format!("{:.<16}", rangs[j + 2]).chars().collect();
            for (i, c) in r.chars().enumerate() {
                if c != '.' {
                    l[4 + i] = c;
                }
            }
            rangs[j + 2] = l.into_iter().collect();
        }
    }
    let r: Vec<&str> = rangs.iter().map(|s| s.as_str()).collect();
    let mut pal = vec![('k', 0x3A3E46), ('g', 0x8A6A46), ('i', 0x6A4E32), ('L', lait[1]), ('w', lait[0])];
    if let Some((c, _)) = marque {
        pal.push(('m', c));
        pal.push(('n', 0x4C7A32));
    }
    image(&r, &pal)
}

/// Un morceau de fromage : `forme` le dessin, `pate` et `croute` leurs tons.
fn fromage(forme: &[&str], pate: [u32; 2], croute: [u32; 2]) -> Art {
    image(forme, &[('a', pate[0]), ('b', pate[1]), ('c', croute[0]), ('d', croute[1]), ('h', shade(pate[1], 0.8))])
}

const PETITE_MEULE: [&str; 9] = ["....cccccc", "..ccaaaaaacc", ".caaaabaaaaac", ".caaaaaaabaac", ".dcaaaaaaaacd", ".ddccccccccdd", ".dddddddddddd", "..dddddddddd", "....dddddd"];
const DEMI_MEULE: [&str; 10] = ["..........cc", "........ccac", "......ccaaac", "....ccaabaad", "..ccaaaaaaad", "ccaaaaabaaad", "caaaaaaaaaad", "caabaaaaaabd", "caaaaaaaaaad", "dddddddddddd"];
const QUARTIER: [&str; 11] = ["c", "cac", "caac", "caahc", "cabaac", "caaaahc", "caahaaac", "caaaaaahc", "cahaaaaaac", "caaaaahaaac", "dddddddddddd"];

fn objet(id: u32) -> Option<Art> {
    let grains = |a: u32, b: u32, c: u32| image(&GRAINS, &[('a', a), ('b', b), ('c', c)]);
    let fleur: &[&str] = &[".m.", "mnm", ".m."];
    let brin: &[&str] = &["m", "mn", ".n"];
    Some(match id {
        LAIT_PLAINE => seau([0xFAF8F2, 0xFFFFFF], None),
        LAIT_MONTAGNE => seau([0xF4EEDC, 0xFFFBF0], Some((0x6A9A48, brin))),
        LAIT_ALPAGE => seau([0xF6E8C0, 0xFFF4D8], Some((0xF8F8F8, fleur))),
        PRESURE => image(&["", "......nn", "......nn", ".....kkkk", ".....kyyk", "....kyyyyk", "...kyyyyyyk", "...kyoyyyyk", "...kyyoyyyk", "...kyyyyoyk", "...kyyyyyyk", "....kkkkkk"], &[('n', 0x8A6038), ('k', 0x4A5A4E), ('y', 0xE8D8A0), ('o', 0xC8B070)]),
        EMPRESURE_PLAINE | EMPRESURE_MONTAGNE | EMPRESURE_ALPAGE => {
            let lait = match id {
                EMPRESURE_PLAINE => [0xEAE6D8, 0xFAF8F2],
                EMPRESURE_MONTAGNE => [0xE6DCC0, 0xF6EEDA],
                _ => [0xEAD8A8, 0xF8EAC4],
            };
            // Le seau, ses grumeaux qui prennent.
            image(&["", "...kkkkkkkk", "..kLwLLwLLLk", "..kwwLwwwLwk", "..kgwwwwwwgk", "..kiggggggik", "..kgiiiiiigk", "...kggggggk", "...kiiiiiik", "...kggggggk", "....kiiiik", "....kkkkkk"], &[('k', 0x3A3E46), ('g', 0x8A6A46), ('i', 0x6A4E32), ('L', lait[1]), ('w', lait[0])])
        }
        CAILLE_PLAINE | CAILLE_MONTAGNE | CAILLE_ALPAGE => {
            let c = match id {
                CAILLE_PLAINE => [0xFFFFFA, 0xECE8DC, 0xD0CABA],
                CAILLE_MONTAGNE => [0xFCF6E4, 0xE8DCC0, 0xC8B898],
                _ => [0xFFF2C8, 0xEED8A0, 0xCCB070],
            };
            image(&["", "", "....aaab", "..aabaaab", ".aaababbab", ".abaabaaabb", "aabbaabaabbc", "abaabbaabbcc", ".bbaabbbbcc", "..cbbbbccc", "eeeeeeeeeeee", ".eeeeeeeeee"], &[('a', c[0]), ('b', c[1]), ('c', c[2]), ('e', 0xB8A47C)])
        }
        PATE_MOLLE_JEUNE => fromage(&PETITE_MEULE, [0xFFF8E4, 0xF4E8C8], [0xFFFFFF, 0xE8E2D4]),
        PATE_MOLLE_MI_VIEILLE => fromage(&PETITE_MEULE, [0xF8EAC0, 0xEED89C], [0xF2EEE4, 0xD8CCB4]),
        PATE_MOLLE_VIEILLE => fromage(&PETITE_MEULE, [0xF0D88C, 0xE0C070], [0xE0D4BC, 0xBCAA88]),
        RACLER_JEUNE => fromage(&DEMI_MEULE, [0xFFF0B8, 0xF4DC94], [0xE8A860, 0xC8843C]),
        RACLER_MI_VIEUX => fromage(&DEMI_MEULE, [0xF8E098, 0xECCC78], [0xD08A44, 0xAC6A2C]),
        RACLER_VIEUX => fromage(&DEMI_MEULE, [0xF0D07C, 0xE0B85C], [0xB06C30, 0x8A5222]),
        ALPAGE_JEUNE => fromage(&QUARTIER, [0xFFEAA8, 0xF4D684], [0xE0B460, 0xBC8C3C]),
        ALPAGE_MI_VIEILLE => fromage(&QUARTIER, [0xF8DC88, 0xEAC868], [0xC08C3C, 0x9C6E2C]),
        ALPAGE_VIEILLE => fromage(&QUARTIER, [0xF0CC6C, 0xE0B450], [0x94682C, 0x70501E]),
        LAINE_NEZ_NOIR => image(&["", "....ww.ww", "..wwxwwwxww", ".wxwwwxwwwxw", ".wwwxwwwwwww", "wwxwwwwxwwxw", "wwwwxwwwwwww", ".wxwwwwxwwx", ".wwwwxwwwww", "..xwwwwwwx", "...wwxwww", ".....ww"], &[('w', 0xF2ECDE), ('x', 0xC8C0AC)]),
        POMME_DE_TERRE => image(&["", "", "....aaaa", "..aabbbbaa", ".abbbcbbbba", ".abbbbbbbcb", "abcbbbbbbbbc", "abbbbbbcbbbc", ".bbbcbbbbbc", ".cbbbbbbbcc", "..ccbbbccc", "....cccc"], &[('a', 0xE0B880), ('b', 0xC49058), ('c', 0x8E6234)]),
        POMME_DE_TERRE_CUITE => image(&["", "", "....aaaa", "..aayyyyaa", ".ayywwwwyya", ".aywwwywwya", "abywwwwwwybc", "abyywywwyybc", ".bbyyyyyybc", ".cbbbbbbbcc", "..ccbbbccc", "....cccc"], &[('a', 0xD49A5C), ('b', 0xA86A34), ('c', 0x74461E), ('y', 0xF4D070), ('w', 0xFFF0B0)]),
        GRAINS_SEIGLE => grains(0xC0C0A0, 0x8E9070, 0x5E6048),
        GRAINS_ORGE => grains(0xF6E8B0, 0xE0C878, 0xB0964C),
        GRAINS_EPEAUTRE => grains(0xE0A870, 0xB87C44, 0x80522A),
        GRAINES_LIN => grains(0xD89A5C, 0x9E5E2C, 0x5E3418),
        GRAINES_CHOU => grains(0x7A6A62, 0x4A3E3A, 0x2A2222),
        GRAINES_POIREAU => grains(0x5A5A60, 0x323238, 0x18181C),
        GRAINES_BETTERAVE => grains(0xC8A884, 0x9A7A58, 0x6A5038),
        FIBRE_LIN => image(&["..aa.....aa", "...aa...aa", "....abbaa", "....abba", "....bccb", "...abbcb", "...abbcbb", "..abbbccb", "..abbbbcbb", ".abbbbbcbb", ".abbbbbbcbb", "aabbbbbbccb", "abb.....cbb"], &[('a', 0xF4ECD0), ('b', 0xDCCCA0), ('c', 0xB4A070)]),
        CHOU => image(&["", "....aaaa", "..aabbbbaa", ".abbcbbbbba", ".abcbbbcbbb", "abbbbcbbbbbd", "abcbbbbbcbbd", "abbbcbbbbbdd", ".bbbbbbcbbdd", ".dbbcbbbbdd", "..ddbbbbdd", "....dddd"], &[('a', 0xD0EAB8), ('b', 0x9CCC84), ('c', 0x6E9E5C), ('d', 0x4A7A42)]),
        POIREAU => image(&["..........ggg", ".........gghg", "........ghhgg", ".......ghggh", "......ghhgh", ".....vghgv", "....vvgvv", "...wvvvw", "..wwwvx", ".wwwwx", "wwwwx", "wwwx", "xwx", "rr.r"], &[('g', 0x3C6A5A), ('h', 0x5A8E78), ('v', 0xA8CC98), ('w', 0xF4F2E6), ('x', 0xD8DCC4), ('r', 0xC8B48A)]),
        OIGNON => image(&["......t", "......tt", ".....ott", "....oooo", "...oOOooo", "..oOOoooOd", ".oOOoooOodd", ".oOoooOoodd", ".ooooOooddd", "..oooOoodd", "...ddddd", "....rrr"], &[('t', 0x6A8A3A), ('o', 0xD8A048), ('O', 0xF0C878), ('d', 0xA47030), ('r', 0xE8DCC0)]),
        BETTERAVE => image(&["...v...v", "..vuv.vuv", "..vuvvuv", "...tvvt", "....tt", "...RRRR", "..RrrrrR", ".RrrRrrrR", ".RrrrrRrr", ".RrRrrrrr", "..rrrrrr", "...rrr", "....r"], &[('v', 0x72B058), ('u', 0x4E8A3C), ('t', 0x9C2844), ('R', 0xB83860), ('r', 0x7A1838)]),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toutes les textures de la ferme suisse : celles de ses blocs a chaque meta, et de ses objets.
    fn toutes() -> Vec<(String, Tile)> {
        let mut v = Vec::new();
        for b in ap::blocs().filter(|b| neuf(*b).is_some_and(|n| n.pays == "suisse")) {
            for m in 0..64u8 {
                for f in 0..6 {
                    let t = shared::blocks::tile(b, m, f);
                    if t >= ap::T_BOIS {
                        v.push((format!("{}:{m}:{f}", shared::items::name(b)), t));
                    }
                }
                if shared::apport::meuble_de(b) {
                    for p in shared::usa::meubles::parts(b, m) {
                        v.extend(p.1.iter().filter(|t| **t >= ap::T_BLOCS).map(|t| (format!("{}:{m}", shared::items::name(b)), *t)));
                    }
                }
            }
            v.push((shared::items::name(b), shared::items::icon(b)));
        }
        v.extend(ap::objets().filter(|id| objet_de(*id).is_some_and(|o| o.pays == "suisse")).map(|id| (shared::items::name(id), shared::items::icon(id))));
        v.retain(|x| x.1 >= ap::T_BOIS);
        v.sort_by_key(|x| x.1);
        v.dedup_by_key(|x| x.1);
        v
    }

    /// Chaque texture se dessine ; les objets se detourent, et deux objets ne se confondent pas.
    #[test]
    fn chaque_texture_de_la_ferme_suisse_se_dessine() {
        let mut vues = std::collections::HashMap::new();
        let v = toutes();
        assert!(v.len() > 9 * 8 + 34, "{} textures", v.len());
        for (nom, t) in v {
            let a = crate::pixel_suisse_alpage::art(t).or_else(|| art(t)).or_else(|| crate::pixel_usa::art(t)).unwrap_or_else(|| panic!("{nom} : la texture {t:#x} manque"));
            let pleins = a.px.iter().filter(|p| **p != 0).count();
            assert!(pleins > 8, "{nom} : {pleins} pixels");
            if t >= ap::T_OBJETS {
                assert!((150..820).contains(&pleins), "{nom} : {pleins} pixels");
                if let Some(autre) = vues.insert(a.px.clone(), nom.clone()) {
                    panic!("{nom} ressemble a {autre}");
                }
            }
            let tons: std::collections::HashSet<_> = a.px.iter().collect();
            assert!(tons.len() >= 3, "{nom} : un aplat");
        }
        // Rien de ce qui n'est pas a elle.
        assert!(art(shared::blocks::tile(ap::MAIS, 0, 0)).is_none() && art(T_OBJETS).is_none());
    }
}
