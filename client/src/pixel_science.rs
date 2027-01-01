//! Les textures de la science : les matieres dont on fait les pieces, l'atelier, la batterie, les relais, le panneau
//! solaire. Une case d'une piece vaut deux pixels de cote : comme sur les autres blocs, un dessin de seize.
use crate::pixel_usa::{image, N};
use crate::pixels::art::{self, noise2, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G, P};
use shared::apport::*;
use shared::blocks::Tile;
use shared::science::matieres::{matiere, Matiere, Nature, MATIERES};

pub fn art(tile: Tile) -> Option<Art> {
    if let Some(k) = tile.checked_sub(T_PLANS).filter(|k| *k < 0x10_0000) {
        let px = crate::pieces::icone(k)?;
        return Some(shape(N, 9000, false, move |x, y| {
            let c = px[y as usize * N + x as usize];
            if c >> 24 == 0 { None } else { pxh(c & 0xFF_FFFF, G::Flat, 0.5, 0.2) }
        }));
    }
    let k = tile.checked_sub(T_SCIENCE).filter(|k| *k < 256)?;
    if (k as usize) < MATIERES.len() {
        return Some(texture(matiere(k as u8), k));
    }
    Some(match k {
        S_SPIRES => spires(false),
        S_SPIRES_DEBOUT => spires(true),
        S_POLE => shape(N, 9066, false, |x, y| pxh(shade(0xFFFFFF, if x < 2.0 || y < 2.0 { 1.0 } else if x >= 30.0 || y >= 30.0 { 0.72 } else { 0.9 }), G::Flat, 0.5, 0.4)),
        S_PIECE => bloc(PIECE, 0)?,
        S_BATTERIE => batterie(),
        S_PLUS => borne(0xC83A2C, true),
        S_MOINS => borne(0x2C5AA8, false),
        S_SOLAIRE => solaire(),
        S_SOLAIRE_BORD => shape(N, 9076, false, |_, y| pxh(if y < 22.0 { 0xAEB6BE } else if y < 26.0 { 0xC8CED4 } else { 0x7C848C }, G::Metal, 0.5, 0.5)),
        S_FIL => image(&["", "....oooooo", "..oocccccboo", ".occoooooobbo", ".ocobbbbbbobo", ".occoooooobbo", ".obccccccbbbo", ".occoooooobbo", ".obccccccbbbo", ".occoooooobbo", ".obbbbbbbbbbo", "..oobbbbbboo.cc", "....oooooocccoo", "..........ooo"], &[('o', 0x6E3418), ('b', 0xB8623A), ('c', 0xF0A070)]),
        S_LOUPE => lot(true),
        S_PUCE => puce(),
        S_VITRE => shape(N, 9080, false, |x, y| {
            let (i, j) = (x as i32 / 2, y as i32 / 2);
            // Une vitre noire, un reflet en biais.
            pxh(match (i + j).rem_euclid(16) { 3 | 4 => 0x2A2D36, 9 => 0x24272F, _ => 0x1C1E25 }, G::Flat, 0.5, 0.8)
        }),
        S_CARTE => carte(),
        S_RAMURE => ramure(),
        S_NEUTRE => shape(N, 9082, false, |x, y| {
            let n = rnd(x as i32 / 2, y as i32 / 2, 9082);
            pxh(if n > 0.86 { 0xFFFFFF } else if n < 0.16 { 0xE2E2E2 } else { 0xF2F2F2 }, G::Fine, 0.5, 0.1)
        }),
        S_RELAIS..=202 => relais(k >= S_RELAIS + 2, k % 2 == 0),
        _ => return None,
    })
}

/// La face d'une matiere, d'apres sa nature : un metal brosse, le fil du bois, les rangs de la brique...
fn texture(m: &Matiere, k: Tile) -> Art {
    let c = (m.couleur[0] as u32) << 16 | (m.couleur[1] as u32) << 8 | m.couleur[2] as u32;
    let graine = 9100 + k;
    let mot = m.mot;
    let p = |t: f32, g: G, s: f32| -> Option<P> { pxh(shade(c, t), g, 0.5, s) };
    shape(N, graine, m.transparente, move |x, y| {
        let (i, j) = (x as i32 / 2, y as i32 / 2);
        let n = rnd(i, j, graine);
        match mot {
            "verre" => match (i + j).rem_euclid(16) {
                3 | 4 => p(1.25, G::Flat, 0.9),
                9 => p(1.0, G::Flat, 0.9),
                _ => None,
            },
            "glace" => p(if (i * 2 + j) % 13 == 0 { 1.2 } else { 1.0 }, G::Glow, 0.8),
            "brique" => {
                let decale = if j / 4 % 2 == 0 { 0 } else { 4 };
                let joint = j % 4 == 3 || (i + decale) % 8 == 7;
                if joint { pxh(0xB4A898, G::Fine, 0.2, 0.0) } else { p([0.86, 1.0, 1.1][((i + decale) / 8 + j / 4 * 3).rem_euclid(3) as usize], G::Stone, 0.0) }
            }
            "chene" | "pin" => {
                let v = noise2(x / 32.0, y / 32.0, 2, 8, graine);
                p(if j % 8 == 7 { 0.72 } else if v > 0.62 { 0.88 } else if v < 0.36 { 1.1 } else { 1.0 }, G::Wood, 0.0)
            }
            "coton" => p(if (i + j) % 2 == 0 { 1.0 } else { 0.9 }, G::Fine, 0.0),
            "papier" => p(if n > 0.93 { 0.94 } else { 1.0 }, G::Fine, 0.0),
            "granite" | "charbon" | "charbon_bois" | "graphite" => p(if n > 0.78 { 1.22 } else if n < 0.24 { 0.78 } else { 1.0 }, G::Stone, 0.1),
            "silicium_n" | "silicium_p" => p(if i % 8 == 0 || j % 8 == 0 { 0.8 } else { 1.0 }, G::Metal, 0.7),
            _ if m.nature == Nature::Metal => {
                // Un metal brosse : de longues traces a peine marquees, et le reflet en biais.
                let v = noise2(x / 32.0, y / 32.0, 3, 16, graine);
                let reflet = (i - j).rem_euclid(16) < 3;
                p(if v > 0.68 { 0.9 } else if reflet { 1.12 } else { 1.0 }, G::Metal, 0.7)
            }
            _ if matches!(m.nature, Nature::Electrolyte) || mot.starts_with("eau") => p(if (i + (j / 2) * 3) % 9 < 2 && j % 2 == 0 { 1.2 } else { 1.0 }, G::Glow, 0.7),
            _ => p(if n > 0.85 { 1.06 } else if n < 0.14 { 0.94 } else { 1.0 }, G::Fine, 0.1),
        }
    })
}

/// Une plaquette gravee : des carres de portes, des rues de metal entre eux.
fn puce() -> Art {
    shape(N, 9079, false, |x, y| {
        let (i, j) = (x as i32, y as i32);
        let n = rnd(i / 2, j / 2, 9079);
        let c = if i % 8 == 0 || j % 8 == 0 { 0xB08A3C } else if (i % 8 == 4 && j % 2 == 0) || (j % 8 == 5 && i % 2 == 1) { 0x8E96B8 } else if n > 0.6 { 0x4A5074 } else { 0x343852 };
        pxh(c, G::Metal, 0.5, 0.7)
    })
}

/// Une carte : une plaque claire, des pistes de cuivre qui tournent a angle droit, et leurs pastilles.
fn carte() -> Art {
    shape(N, 9081, false, |x, y| {
        let (i, j) = (x as i32 / 2, y as i32 / 2);
        const PISTES: [&str; 16] = [
            "...#....o..#....", "...#.......#....", "o..####....#..##", "#.....#....#..#.", "#.....#..###..#.", "####..#..#....#.", "...#..o..#..o.#.", "...#.....#..#.#.",
            "o..#######..#.##", "#...........#...", "####..o..####...", "...#..#..#......", "...#..#..#..####", ".###..####..#...", ".#..........#..o", ".#..o.......#..#",
        ];
        match PISTES[j as usize % 16].as_bytes()[i as usize % 16] {
            b'#' => pxh(0xC4783C, G::Metal, 0.5, 0.6),
            b'o' => pxh(0xE8B070, G::Metal, 0.5, 0.7),
            _ => pxh(if rnd(i, j, 9081) > 0.8 { 0xDDD9CC } else { 0xE6E2D6 }, G::Fine, 0.5, 0.2),
        }
    })
}

/// Un bobinage : des spires serrees, blanches (la piece les teinte de son metal).
fn spires(debout: bool) -> Art {
    shape(N, 9064 + debout as u32, false, move |x, y| {
        let v = if debout { x } else { y } as i32 % 4;
        pxh([0xFFFFFF, 0xE4E4E4, 0xB4B4B4, 0x6E6E6E][v as usize], G::Flat, 0.5, 0.5)
    })
}

/// Le flanc de la batterie : un bac noir, une etiquette, deux traits jaunes.
fn batterie() -> Art {
    shape(N, 9068, false, |x, y| {
        let (i, j) = (x as i32 / 2, y as i32 / 2);
        let bord = i.min(j).min(15 - i).min(15 - j);
        let c = if bord == 0 {
            if i == 0 || j == 0 { 0x565C66 } else { 0x1C1E24 }
        } else if (4..=11).contains(&j) && (3..=12).contains(&i) {
            // L'etiquette « 12 V ».
            const MOTS: [&str; 5] = [".#.##..#.#", "##...#.#.#", ".#..#..#.#", ".#.#...#.#", ".#.###..#."];
            let ici = (6..=10).contains(&j) && MOTS[(j - 6) as usize].as_bytes()[(i - 3) as usize] == b'#';
            if ici { 0x22242A } else { 0xE8B83A }
        } else if j == 2 || j == 13 {
            0x3E434C
        } else {
            0x2C3038
        };
        pxh(c, G::Flat, 0.5, 0.2)
    })
}

/// Une borne de la batterie : son plot de plomb et sa bague, rouge au plus, bleue au moins.
fn borne(c: u32, plus: bool) -> Art {
    shape(N, 9069 + plus as u32, false, move |x, y| {
        let (i, j) = (x as i32 / 2, y as i32 / 2);
        let bord = i.min(j).min(15 - i).min(15 - j);
        let (dx, dy) = (i as f32 - 7.5, j as f32 - 7.5);
        let r = (dx * dx + dy * dy).sqrt();
        let signe = (dy.abs() < 1.0 && dx.abs() < 2.6) || (plus && dx.abs() < 1.0 && dy.abs() < 2.6);
        let t = if signe {
            0x2A2C32
        } else if r < 4.6 {
            if dx + dy < -2.0 { 0xD4D8DE } else { 0xA8AEB8 }
        } else if r < 6.4 {
            shade(c, if dx + dy < 0.0 { 1.2 } else { 0.8 })
        } else if bord == 0 {
            if i == 0 || j == 0 { 0x565C66 } else { 0x1C1E24 }
        } else {
            0x2C3038
        };
        pxh(t, G::Flat, 0.5, 0.4)
    })
}

/// Un panneau solaire : quatre cellules de silicium, leurs fils d'argent, le cadre d'aluminium.
fn solaire() -> Art {
    shape(N, 9075, false, |x, y| {
        let (i, j) = (x as i32, y as i32);
        if i < 2 || j < 2 || i > 29 || j > 29 {
            return pxh(if i < 2 || j < 2 { 0xC8CED4 } else { 0x8A929A }, G::Metal, 0.7, 0.6);
        }
        let (a, b) = ((i - 2) % 14, (j - 2) % 14);
        // Les coins coupes des cellules rondes.
        if a == 13 || b == 13 || a.min(12 - a) + b.min(12 - b) < 2 {
            return pxh(0xDCE2E8, G::Flat, 0.4, 0.3);
        }
        if a == 4 || a == 8 {
            return pxh(0xA8B4C4, G::Flat, 0.5, 0.8);
        }
        pxh(if (a + b) % 13 < 3 { 0x2E4A86 } else if b % 3 == 0 { 0x1A2C58 } else { 0x20376C }, G::Flat, 0.5, 0.9)
    })
}

/// Le dessus d'un relais : sa bobine de cuivre au milieu, ses deux lames ; le courant passe de gauche a droite quand elles se
/// touchent. `repos` : elles se touchent sans courant.
fn relais(repos: bool, colle: bool) -> Art {
    let ferme = repos != colle;
    shape(N, 9071, false, move |x, y| {
        let (i, j) = (x as i32 / 2, y as i32 / 2);
        let bord = i.min(j).min(15 - i).min(15 - j);
        let c = if bord == 0 {
            if i == 0 || j == 0 { 0x8A929A } else { 0x4A5058 }
        } else if (6..=9).contains(&i) && !(6..=9).contains(&j) {
            // La bobine, d'un cote a l'autre.
            if j % 2 == 0 { 0xE08A52 } else { 0x9A4E28 }
        } else if (7..=8).contains(&j) {
            // Les lames et leurs contacts d'argent.
            match i {
                1..=5 => 0xD8B45A,
                10..=14 => 0xD8B45A,
                6 | 9 => 0xF2F4F6,
                _ if ferme => 0xF2F4F6,
                _ => 0x262A30,
            }
        } else if !ferme && j == 6 && (6..=9).contains(&i) {
            0xB08A3A
        } else if (12..=13).contains(&i) && (2..=3).contains(&j) {
            // Le temoin : la bobine tire.
            if colle { 0xFF5A40 } else { 0x5A2A26 }
        } else if repos && (2..=3).contains(&i) && (2..=3).contains(&j) {
            0xE8E2D0
        } else {
            0x39404A
        };
        pxh(c, G::Flat, 0.5, if colle && c == 0xFF5A40 { 0.9 } else { 0.3 })
    })
}

/// L'atelier : un plateau d'acier quadrille, ses tiroirs, son etau ; la piece sans plan ; la tringlerie.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    match (b, f) {
        (ATELIER, 0) => Some(shape(N, 9200, false, |x, y| {
            let (i, j) = (x as i32 / 2, y as i32 / 2);
            let bord = i.min(j).min(15 - i).min(15 - j);
            let c = if bord == 0 {
                if i == 0 || j == 0 { 0xA8B0B8 } else { 0x5C646C }
            } else if (3..=12).contains(&i) && (3..=12).contains(&j) {
                // Le plan de travail, quadrille comme le papier d'un dessin.
                if (5..=8).contains(&i) && (5..=10).contains(&j) || (5..=10).contains(&i) && (9..=10).contains(&j) { 0xE08A52 } else if i % 3 == 0 || j % 3 == 0 { 0x5A86B8 } else { 0x2E5A8E }
            } else {
                0x868E96
            };
            pxh(c, G::Flat, 0.5, 0.3)
        })),
        (ATELIER, 2) => Some(art::planks(&crate::pixel_usa::trois([0x5E4630, 0x7A5C3E, 0x967450]), "abcd", N, 9202)),
        (ATELIER, _) => Some(shape(N, 9201 + f, false, move |x, y| {
            let (i, j) = (x as i32 / 2, y as i32 / 2);
            let c = if j < 3 {
                [0xB4BCC4, 0x868E96, 0x5C646C][j as usize]
            } else if i == 0 || i == 15 || j == 15 {
                0x4A3624
            } else if f == 3 {
                // La facade : trois tiroirs de tole, leur poignee.
                let k = (j - 3) % 4;
                if k == 0 { 0x3A424C } else if k == 2 && (6..=9).contains(&i) { 0xD8DEE4 } else if i == 1 { 0x7E98AE } else { 0x5E7A92 }
            } else {
                // Les flancs : un panneau de bois, une cle et un tournevis pendus.
                match (i, j) {
                    (4..=5, 6..=12) => 0xB8C0C8,
                    (3, 5) | (6, 5) | (3, 6) | (6, 6) => 0xB8C0C8,
                    (10..=11, 5..=8) => 0xC8402E,
                    (10, 9..=12) => 0xB8C0C8,
                    _ if j % 4 == 0 => 0x6A5036,
                    _ => 0x866646,
                }
            };
            pxh(c, G::Flat, 0.5, 0.2)
        })),
        (PIECE, _) => Some(image(&["", ".......cc", ".....ccaacc", "...ccaaaaaacc", ".ccaaaaaaaaaacc", ".bbccaaaaaaccdd", ".bbbbccaaccdddd", ".bbbbbbccdddddd", ".bbwbbbbddddwdd", ".bbbwbbbdddwddd", ".bbbbbbbddddddd", ".bbbbbbbddddddd", "...bbbbbddddd", ".....bbbddd", ".......bd"], &[('a', 0xC8D0D8), ('b', 0x98A2AC), ('c', 0xE8EEF2), ('d', 0x6E7882), ('w', 0xE08A52)])),
        (TRINGLERIE, _) => Some(shape(N, 9230, true, |x, y| {
            let (i, j) = (x as i32 / 2, y as i32 / 2);
            // Une barre de fer rouille et son anneau, en croix (le monde ne montre que les bras relies).
            let (a, b) = ((7..=8).contains(&i), (7..=8).contains(&j));
            if !a && !b {
                return None;
            }
            pxh(if (6..=9).contains(&i) && (6..=9).contains(&j) { 0x8E969E } else if (i + j) % 5 == 0 { 0x8A5A3A } else if (a && i == 7) || (b && j == 7) { 0x7A828A } else { 0x565E66 }, G::Flat, 0.5, 0.2)
        })),
        _ => machine(b, f),
    }
}

/// Les couleurs communes aux machines : tole claire, tole, ombre, joint, verre sombre, ecran, voyants.
const TOLE: &[(char, u32)] = &[
    ('w', 0xE8ECF0), ('a', 0xC2C9D0), ('b', 0x9AA3AC), ('c', 0x6E7882), ('k', 0x2A2F36), ('n', 0x434B55), ('s', 0x16324A), ('e', 0x4FC3E8), ('g', 0x58E078), ('r', 0xE0523E), ('y', 0xF2C23A),
    ('o', 0xE08A3A), ('u', 0xC47A45), ('m', 0x7E5A3A), ('v', 0x7A4FC0), ('V', 0xB48CF0), ('B', 0x2F6FB8), ('t', 0x1C1E22), ('T', 0x34373D), ('G', 0x3E7A4A),
];

/// Les machines de l'atelier : leur facade (3), leur dessus (0) ; leurs flancs et leur dessous se ressemblent.
fn machine(b: u32, f: Tile) -> Option<Art> {
    let facade: [&str; 16] = match b {
        // La poupee et sa pince, le chariot, une piece de laiton qui tourne.
        TOUR_HORLOGER => ["cccccccccccccccc", "caaaaaaaaaaaaaac", "ckkkkkkkkkkkkkkc", "cknnnnnnnnnnnnkc", "cknccnnnnnnncnkc", "cknccbnnnnncbnkc", "cknccbyyyyubbnkc", "cknccbyyuuubbnkc", "cknccbnnbnncbnkc", "cknccnnnbbnncnkc", "ckbbbbbbbbbbbbkc", "ckccccccccccccck", "cmmmmmmmmmmmmmmc", "cmmmwwmmmmwwmmmc", "cmmmmmmmmmmmmmmc", "cccccccccccccccc"],
        // Une broche derriere sa vitre, un ecran, un bouton rouge.
        CENTRE_USINAGE => ["wwwwwwwwwwwwwwwc", "waaaaaaaaaaaaabc", "wakkkkkkkkkabbbc", "waksssbssskabeec", "wakssbbbsskabeec", "wakssbbbsskabbbc", "wakssswssskabgbc", "wakssswssskabybc", "waksscccsskabrbc", "wakcccccccksabbc", "wakkkkkkkkkabbbc", "waaaaaaaaaaaaabc", "wBBBBBBBBBBBBBBc", "wBBBBBBBBBBBBBBc", "bccccccccccccccc", "cccccccccccccccc"],
        // Une carte verte et ses pistes de cuivre sous le capot.
        GRAVEUSE_CARTES => ["wwwwwwwwwwwwwwwc", "waaaaaaaaaaaaabc", "waakkkkkkkkkkabc", "waakGGGGGGGGkabc", "waakGuuuGGuGkabc", "waakGuGuuuuGkabc", "waakGuGGGGuGkabc", "waakGuuGkkuGkabc", "waakGGuGkkuGkabc", "waakGGuuuuuGkabc", "waakkkkkkkkkkabc", "waaaaaaaaaaaaabc", "wabggbybbeeeebbc", "wabbbbbbbeeeebbc", "bccccccccccccccc", "cccccccccccccccc"],
        // Des binoculaires, une lampe violette, une plaquette ronde.
        ALIGNEUR => ["cccccckkkkcccccc", "cwwwwckVVkcwwwwc", "caaaackVVkcaaaac", "caaaaakvvkaaaaac", "caakkkkvvkkkkaac", "caaakkaVVaakkaac", "caaaaaaVVaaaaaac", "caaaaccVVccaaaac", "caaacBBVVBBcaaac", "caaccBeeeeBccaac", "caacBBBBBBBBcaac", "caaaccccccccaaac", "cabbbbbbbbbbbbbc", "cabgbybbbbeeeebc", "cabbbbbbbbbbbbbc", "cccccccccccccccc"],
        // Une longue machine blanche, une fenetre d'eau bleue, un trait de laser.
        SCANNER_DUV => ["wwwwwwwwwwwwwwww", "waaaaaaaaaaaaaaw", "waBBBBBBBBBBBBaw", "waaaaaaaaaaaaaaw", "wakkkkkkkkkkkkaw", "wakssssVVsssskaw", "wakssssVVsssskaw", "waksssaVVassskaw", "waksseeVVeesskaw", "wakBBBBBBBBBBkaw", "wakkkkkkkkkkkkaw", "waaaaaaaaaaaaaaw", "wabbbbbbbbbbgbaw", "wabbbbbbbbbbybaw", "waaaaaaaaaaaaaaw", "cccccccccccccccc"],
        // La goutte d'etain et son eclair, les miroirs courbes, dans le noir du vide.
        SCANNER_EUV => ["wwwwwwwwwwwwwwww", "wkkkkkkkkkkkkkkw", "wktttttttttttVkw", "wktbbtttttttVbkw", "wkttbbtttttVtbkw", "wktttbttttVttbkw", "wktVVbVVVVtttbkw", "wktttbtttttttbkw", "wkttbbtttVttbtkw", "wktbbttttVttttkw", "wkttttttVVVtttkw", "wktttttBBBBBttkw", "wkkkkkkkkkkkkkkw", "waaagaayaaeeeeaw", "waaaaaaaaaeeeeaw", "cccccccccccccccc"],
        // Un moule rond et ses sculptures, deux verins.
        PRESSE_PNEUS => ["cbcccccccccccbcc", "cbckkkkkkkkkcbcc", "cbkkTtTtTtTkkbcc", "ckkTtTtTtTtTkkcc", "ckTtTkkkkkTtTkcc", "ckTtkkbbbkkTtkcc", "ckTTkbbccbkTTkcc", "ckttkbcwcbkttkcc", "ckTTkbccbbkTTkcc", "ckTtkkbbbkkTtkcc", "ckTtTkkkkkTtTkcc", "ckkTtTtTtTtTkkcc", "cbkkTtTtTtTkkbcc", "cbckkkkkkkkkcbcc", "yyyyyyyyyyyyyyyy", "tytytytytytytyty"],
        // Un creuset, le metal qui coule, le sable.
        FONDERIE => ["nnnnnnnnnnnnnnnn", "nbkkkbnnnnnnnnnn", "nbkkkbbbbbnnnnnn", "nTkkkTnnnnnnnnnn", "nTyyyTnnnnnnnnnn", "nTyyyyyynnnnnnnn", "nTTooTTyynnnnnnn", "nnTTTTnnyynnnnnn", "nnnnnnnnoynnnnnn", "nnnnnnnnoynnnnnn", "nmmmmmmmoymmmmmn", "nmuuuuuuooyuuumn", "nmuyyooooooyyumn", "nmuuuuuuuuuuuumn", "nmmmmmmmmmmmmmmn", "nnnnnnnnnnnnnnnn"],
        // Un portique jaune, un bloc de coque pendu.
        CHANTIER_NAVAL => ["eeeeeeeeeeeeeeee", "eyyyyyyyyyyyyyye", "eoyoyoyoyoyoyoye", "eyeeeeeekeeeeeye", "eoeeeeeekeeeeeoe", "eyeeeekkkkkeeeye", "eoeerrrrrrrreeoe", "eyeerrrrrrrreeye", "eoeeerrrrrreeeoe", "eyeeeecccceeeeye", "eoeeeeeeeeeeeeoe", "eyecccccccccceye", "eobbbbbbbbbbbboe", "BBBBBBBBBBBBBBBB", "BsBBBBsBBBsBBBBs", "ssssssssssssssss"],
        CHASSIS => ["yccccccccccccccy", "caaaaaaaaaaaaaab", "cabkkkkkkkkkkbab", "cakbkkkkkkkkbkab", "cakkbkkkkkkbkkab", "cakkkbkkkkbkkkab", "cakkkkbkkbkkkkab", "cakkkkkbbkkkkkab", "cakkkkkbbkkkkkab", "cakkkkbkkbkkkkab", "cakkkbkkkkbkkkab", "cakkbkkkkkkbkkab", "cakbkkkkkkkkbkab", "cabkkkkkkkkkkbab", "caaaaaaaaaaaaaab", "ybbbbbbbbbbbbbby"],
        _ => return None,
    };
    let facade = facade.map(|l| &l[..16.min(l.len())]);
    let clair = matches!(b, SCANNER_DUV | SCANNER_EUV | CENTRE_USINAGE | GRAVEUSE_CARTES);
    let (haut, corps, bas) = if b == FONDERIE { ('b', 'n', 'T') } else if clair { ('w', 'a', 'b') } else { ('a', 'b', 'c') };
    let dessine = |d: &dyn Fn(i32, i32) -> char| {
        let l: Vec<String> = (0..16).map(|j| (0..16).map(|i| d(i, j)).collect()).collect();
        let l: Vec<&str> = l.iter().map(|x| x.as_str()).collect();
        image(&l, TOLE)
    };
    if b == CHASSIS || f == 3 {
        return Some(image(&facade, TOLE));
    }
    Some(match f {
        // Le dessus : la tole, ses vis, et une grille ou un hublot de la couleur de la machine.
        0 => {
            let vif = match b { TOUR_HORLOGER => 'y', CENTRE_USINAGE => 'B', GRAVEUSE_CARTES => 'G', ALIGNEUR => 'V', SCANNER_DUV => 'e', SCANNER_EUV => 'v', PRESSE_PNEUS => 'T', FONDERIE => 'o', _ => 'r' };
            dessine(&move |i, j| {
                let bord = i.min(j).min(15 - i).min(15 - j);
                if bord == 0 { if i == 0 || j == 0 { haut } else { bas } } else if bord == 1 && (i + j == 2 || i + j == 28 || (i - j).abs() == 13 && bord == 1 && (i == 1 || j == 1)) { 'k' } else if (4..=11).contains(&i) && (4..=11).contains(&j) { if bord == 4 { 'k' } else if j % 2 == 0 { vif } else { 'n' } } else { corps }
            })
        }
        2 => dessine(&|i, j| if i % 5 == 0 || j % 5 == 0 { 'c' } else { 'n' }),
        // Les flancs : des ouies, une bande.
        _ => dessine(&move |i, j| {
            if j == 0 || i == 0 { haut } else if j == 15 || i == 15 { bas } else if (3..=8).contains(&j) && (4..=11).contains(&i) { if j % 2 == 1 { 'k' } else { corps } } else if j == 12 { if b == CHANTIER_NAVAL || b == PRESSE_PNEUS { if i % 4 < 2 { 'y' } else { 'k' } } else { 'B' } } else { corps }
        }),
    })
}

/// Le multimetre : un boitier jaune, son ecran, son bouton rond, ses deux cordons.
pub fn multimetre() -> Art {
    image(&["...kkkkkkkk", "..kyyyyyyyyk", "..kyssssssyk", "..kysgsggsyk", "..kysgsgssyk", "..kyssssssyk", "..kyyyyyyyyk", "..kyyykkyyyk", "..kyykwwkyyk", "..kyykwrkyyk", "..kyyykkyyyk", "..kyryyyynyk", "..kkrkkkknkk", "....r....n", ".rrrr....nnnn", "r............n"], &[('k', 0x2A2C32), ('y', 0xF0B828), ('s', 0xB8C8A8), ('g', 0x2E3A2A), ('w', 0xE8ECF0), ('r', 0xD03A2C), ('n', 0x3A3E46)])
}

/// L'analyseur : un boitier bleu, sa sonde, son ecran ou montent des raies.
pub fn analyseur() -> Art {
    image(&["............kk", "...........kwk", "..kkkkkkkkkwk", ".kbbbbbbbbbk", ".kbssssssbbk", ".kbsrsssgsbk", ".kbsrsysgsbk", ".kbsrsysgsbk", ".kbsssssssbk", ".kbbbbbbbbbk", ".kbkkbkkbrbk", ".kbkkbkkbbbk", ".kbbbbbbbbbk", "..kkkkkkkkk"], &[('k', 0x22262E), ('b', 0x3A78C8), ('s', 0x122018), ('r', 0xF05048), ('y', 0xF8D850), ('g', 0x58E078), ('w', 0xD8E0E8)])
}
/// L'oscilloscope : un boitier gris, un ecran vert ou ondule une trace, deux boutons, sa sonde.
pub fn oscilloscope() -> Art {
    image(&["....kkkkkk", "...k......k", ".kkkkkkkkkkkkk", ".kgggggggggggk", ".kgssssssssgnk", ".kgsllssssllgk", ".kgslslsslslnk", ".kglsslssslsgk", ".kgsssslslssgk", ".kgsssslllssnk", ".kgssssssssgrk", ".kgggggggggggk", ".kkkkkkkkkkkkk", "..kk......kkr", ".............r"], &[('k', 0x22262E), ('g', 0xB8BEC6), ('s', 0x0E3020), ('l', 0x7CFF9A), ('n', 0x3A3E46), ('r', 0xD03A2C)])
}
/// La cle du mecanicien : une cle plate, sa machoire ouverte, l'autre bout en anneau.
pub fn cle() -> Art {
    image(&["..........kk.kk", ".........kwk.kbk", ".........kwk.kbk", ".........kwakabk", ".........kaaaabk", "........kwaabbk", ".......kwaabkk", "......kwaabk", ".....kwaabk", "....kwaabk", ".kkkwaabk", "kwaaaabk", "kwak.kabk", "kak...kbk", "kabk.kabk", ".kabbbbk", "..kkkkk"], &[('k', 0x22262E), ('w', 0xF0F4F8), ('a', 0xB4BEC8), ('b', 0x7C8894)])
}
/// Un ouvrage dont on ne connait pas encore les cubes : une caisse et son plan.
pub fn ouvrage() -> Art {
    image(&["", ".kkkkkkkkkkkkkk", ".kmmmmmmmmmmmmk", ".kmBBBBBBBBBBmk", ".kmBwwwwBwBwBmk", ".kmBwBBwBwBwBmk", ".kmBwBBwBwwwBmk", ".kmBwwwwBBBwBmk", ".kmBBBBBBBBwBmk", ".kmBwwwwwwwwBmk", ".kmBBBBBBBBBBmk", ".kmmmmmmmmmmmmk", ".kkkkkkkkkkkkkk"], &[('k', 0x2E2018), ('m', 0xA8794A), ('B', 0x2E5A8E), ('w', 0xBFD8F0)])
}
/// Une courroie de cuir, repliee en boucle.
pub fn courroie() -> Art {
    image(&["....kkkkkk", "..kkaaaaaakk", ".kaabbbbbbaak", ".kabkkkkkkbak", "kabk......kbbk", "kabk......kbck", "kabk......kbck", "kabk......kbck", "kabk......kbck", "kabbk....kbbck", ".kabbkkkkbbck", ".kkabbbbbbckk", "...kkcccckk", ".....kkkk"], &[('k', 0x2E1C12), ('a', 0xC08A58), ('b', 0x8E5E36), ('c', 0x66401F)])
}
/// La brouette, vue de cote : les poignees a gauche, la roue devant.
pub fn brouette() -> Art {
    image(&["", "", "", "ss", ".sssccccccccccc", "...saaaaaaaaaab", "...bcaaaaaaaab", "....baaaaaaabk", "....bcaaaaabb", ".....bbbbbbbkkk", ".....sssssssskkk", "....ss..ss.kffkk", "....s...s.kkfffk", "...ss...s.kffkfk", "...s......kkfkkk", "............kkk"],
        &[('s', 0x7A5432), ('c', 0xD2A46E), ('a', 0xB07E4C), ('b', 0x8A6038), ('k', 0x4A4A52), ('f', 0xC49A66)])
}
/// La charrette a bras : la caisse sur sa grande roue, les brancards a droite.
pub fn charrette() -> Art {
    image(&["", "s..s...s..s", "sssssssssss", "s..s...s..s", "scccccccccs", "saaaaaaaaas", "saaaaaaaaas", "bbbbbkkkbbbssss", "ssskkfffkksbbbss", "...kfkfkfk....ss", "..kffkfkffk", "..kfffkfffk", "..kffkfkffk", "...kfkfkfk", "...kkfffkk", ".....kkk"],
        &[('s', 0x7A5432), ('c', 0xD2A46E), ('a', 0xB07E4C), ('b', 0x8A6038), ('k', 0x4A4A52), ('f', 0xC49A66)])
}
/// Des branches nues, qui se raccordent d'un bord a l'autre : deux tiges, leurs rameaux, leurs brindilles.
fn ramure() -> Art {
    let mut px = [[0u8; N]; N];
    let mut pose = |x: f32, y: f32, v: u8| {
        let c = &mut px[(y.floor() as i32).rem_euclid(N as i32) as usize][(x.floor() as i32).rem_euclid(N as i32) as usize];
        *c = (*c).max(v);
    };
    let (mut pile, mut n) = (vec![(4.0f32, 31.5f32, -1.2f32, 31i32, 3u8, 1i32), (20.0, 31.5, -1.8, 33, 3, 2)], 0);
    while let Some((mut x, mut y, mut a, long, gros, g)) = pile.pop() {
        for k in 0..long {
            pose(x, y, gros);
            if gros == 3 && (k as f32) < long as f32 * 0.4 {
                pose(x + 1.0, y, 2);
            }
            n += 1;
            a += (rnd(n, g, 71) - 0.5) * 0.42;
            x += a.cos();
            y += a.sin();
            if gros > 1 && k % 5 == 3 {
                let cote = if (k / 5 + g) % 2 == 0 { 1.0 } else { -1.0 };
                pile.push((x, y, a + cote * (0.65 + 0.4 * rnd(n, g, 72)), (long as f32 * (0.3 + 0.2 * rnd(n, g, 73))) as i32, gros - 1, g * 7 + k));
            }
        }
    }
    shape(N, 9083, false, move |x, y| {
        let c = [0, 0x9A9A9A, 0x868686, 0x707070][px[y as usize % N][x as usize % N] as usize];
        if c == 0 { None } else { pxh(c, G::Flat, 0.5, 0.0) }
    })
}

/// Un lot de matiere, en gris clair : l'icone le teinte de sa couleur. Une loupe de metal, ou un tas de morceaux.
pub fn lot(loupe: bool) -> Art {
    if loupe {
        image(&["", "", "", "", "....aaaaaa", "..aaawwwaabb", ".aawwwwaaabbc", ".awwaaaaabbbc", "aaaaaaabbbbcc", "abaabbbbbcccd", ".bbbbbbccccd", "..cccccccdd", "....ddddd"], &[('w', 0xFFFFFF), ('a', 0xE6E6E6), ('b', 0xC4C4C4), ('c', 0x9C9C9C), ('d', 0x6E6E6E)])
    } else {
        image(&["", "", "", "......aa", ".....awab", "....aabbc.a", "...awabcaab", "..aabbcawabb", "..abbcaabbbc", ".aabaabbcabcc", ".awabbbcaabbcc", "aabbcabbabbccd", "abccaabbccbccd", ".ddddddddddddd"], &[('w', 0xFFFFFF), ('a', 0xE0E0E0), ('b', 0xB8B8B8), ('c', 0x8A8A8A), ('d', 0x5C5C5C)])
    }
}
/// Une chute : un bout de barre coupe de biais et deux eclats, en gris clair ; l'icone les teinte.
pub fn chute() -> Art {
    let pal = [('w', 0xFFFFFF), ('a', 0xE4E4E4), ('b', 0xBEBEBE), ('c', 0x8C8C8C)];
    image(&["", "", "..........ww", ".........wwac", ".......wwaabc", "......waaabbc", "....wwaaabbcc", "..wwaaabbbcc", "..aaaabbbcc", "..babbbcc", "..bbbcc...ww", "...cc....waac", ".....w....bbc", "....wabc...c", "....bbcc", ".....c"], &pal)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque matiere, chaque dessin de la science se dessine, et deux matieres ne se confondent pas.
    #[test]
    fn chaque_dessin_existe() {
        let mut vus = std::collections::HashSet::new();
        for k in 2..MATIERES.len() as Tile {
            let a = art(T_SCIENCE + k).unwrap();
            assert!(vus.insert(a.px.clone()), "{}", matiere(k as u8).mot);
        }
        for k in S_SPIRES..=S_CARTE {
            assert!(art(T_SCIENCE + k).is_some(), "{k}");
        }
        for (k, _) in shared::science::modeles() {
            assert!(art(crate::pieces::tuile(*k)).is_some());
        }
        for f in 0..4 {
            assert!(bloc(ATELIER, f).is_some());
        }
        let mut faces = std::collections::HashSet::new();
        for b in TOUR_HORLOGER..=CHASSIS {
            assert!((0..4).all(|f| bloc(b, f).is_some()));
            assert!(faces.insert(bloc(b, 3).unwrap().px.clone()));
        }
    }
}
