//! Les textures de l'etape 3 de la Suisse (lots B2, B3 et B5 de son plan) : la vigne, le safran, la gentiane, les
//! fruits des vergers, le bisse, les andains et la botte de foin ; le raisin, le jus, les fruits, le safran, la
//! gentiane, la faux, le foin, la sonnaille. Les regles sont celles des USA (`pixel_usa`) : des dessins de 16 nets,
//! peu de tons, la lumiere en haut a gauche.
use crate::pixel_usa::{image, Toile, GRAINS};
use crate::pixels::natif::Art;
use shared::apport::*;
use shared::blocks::Tile;

/// Le dessin d'une texture de l'etape 3 ; None si ce n'en est pas une.
pub fn art(tile: Tile) -> Option<Art> {
    if let Some(k) = tile.checked_sub(T_BLOCS).filter(|k| *k < NEUFS.len() as Tile * 16) {
        let b = BLOCS + k / 16;
        return (VIGNE..=BOTTE_FOIN).contains(&b).then(|| bloc(b, k % 16)).flatten();
    }
    let id = OBJETS + tile.checked_sub(T_OBJETS).filter(|k| *k < OBJETS_NEUFS.len() as Tile)?;
    (RAISIN..=SONNAILLE).contains(&id).then(|| objet(id)).flatten()
}

// ---------------------------------------------------------------- les blocs

fn bloc(b: u32, f: Tile) -> Option<Art> {
    if f >= neuf(b)?.textures as Tile {
        return None;
    }
    let s = f as i32;
    Some(match b {
        VIGNE => vigne(s),
        CROCUS_SAFRAN => safran(s),
        GENTIANE => gentiane(s),
        CERISES_BRANCHE => cerises(s),
        ABRICOTS_BRANCHE => abricots(s),
        NOIX_BRANCHE => noix(s),
        CHATAIGNES_BRANCHE => chataignes(s),
        BISSE => eau_du_bisse(),
        ANDAIN => andain(&[('a', 0x3E7A2A), ('b', 0x5A9A38), ('c', 0x7EBA4E), ('d', 0x2E5C22)]),
        FOIN_SEC => andain(&[('a', 0x9A8840), ('b', 0xC8B260), ('c', 0xE4D088), ('d', 0x76683A)]),
        BOTTE_FOIN if f == 0 => image(&[
            "aabbcbbaabbcbbaa", "abccbbaabccbbaab", "bcbbaabbcbbaabbc", "cbbaabkkkkbaabbc", "bbaabkbbccbkabbc", "baabkbcbbaabkabb", "aabkbcbaabbcbkab", "abbkcbaakkbcbkbb",
            "bbckbaakkbbabkbc", "bcbkbbaabbcabkcb", "cbbakbbccbaakbcb", "bbaabkbbbbakbcbb", "baabbbkkkkkbcbba", "aabbccbbaabcbbaa", "abbcbbaabbcbbaab", "bbcbbaabbcbbaabb",
        ], &[('a', 0x9C8842), ('b', 0xC8B462), ('c', 0xE6D28A), ('k', 0x7A6A34)]),
        BOTTE_FOIN => image(&[
            "abcbabcbabcbabcb", "bcbabcbabcbabcba", "ccccccccccccccc", "abbbabbbabbbabbb", "nnnnnnnnnnnnnnnn", "kkkkkkkkkkkkkkkk", "babbbabbbabbbabb", "cbcbcbcbcbcbcbcb",
            "abbbabbbabbbabbb", "bcbabcbabcbabcba", "nnnnnnnnnnnnnnnn", "kkkkkkkkkkkkkkkk", "babbbabbbabbbabb", "cbcbcbcbcbcbcbcb", "abbbabbbabbbabbb", "aaaaaaaaaaaaaaaa",
        ], &[('a', 0x9C8842), ('b', 0xC8B462), ('c', 0xE6D28A), ('n', 0x8A5A2E), ('k', 0x5E3A1C)]),
        _ => return None,
    })
}

/// La vigne sur son echalas : le cep monte, les feuilles s'ouvrent, les grappes vertes puis noires.
fn vigne(s: i32) -> Art {
    let mut t = Toile::new();
    t.tige(8, 1, 'p');
    t.p(8, 0, 'q');
    let haut = (14 - s * 2).max(3);
    t.tige(7, haut, 'b');
    if s >= 2 {
        t.tige(6, 14, 'b');
    }
    for k in 0..=s.min(6) {
        let y = 13 - k * 2;
        let x = if k % 2 == 0 { 2 } else { 9 };
        t.pose(x, y - 1, &[".vV", "vVvVv", ".vvv"]);
    }
    if s >= 5 {
        let g = if s == 7 { ['r', 'R'] } else { ['g', 'G'] };
        for (x, y) in [(3, 9), (10, 11), (4, 5)].into_iter().take((s - 4) as usize) {
            let r = [format!("{}{}{}", g[1], g[0], g[1]), format!("{}{}{}", g[0], g[1], g[0]), format!(".{}", g[0])];
            t.pose(x, y, &[r[0].as_str(), r[1].as_str(), r[2].as_str()]);
        }
    }
    t.art(&[('p', 0x8A6A44), ('q', 0xA8865A), ('b', 0x5A3C22), ('v', 0x3E7A2C), ('V', 0x5E9C3C), ('g', 0x7EA43A), ('G', 0xA6C85A), ('r', 0x3A1E46), ('R', 0x6A3A7A)])
}

/// Le crocus : de fines feuilles, un bouton, la fleur mauve aux trois brins rouges.
fn safran(s: i32) -> Art {
    let mut t = Toile::new();
    for (k, x) in [2, 5, 9, 12].into_iter().enumerate() {
        let h = 15 - (s + 1).min(5) - (k as i32 % 2);
        t.tige(x, h, if k % 2 == 0 { 'v' } else { 'V' });
        t.tige(x + 1, h + 2, 'v');
    }
    match s {
        5 | 6 => {
            t.pose(6, 7 + (6 - s), &[".l", "lL", "lL", ".v"]);
            t.pose(11, 8 + (6 - s), &["l", "L", "v"]);
        }
        7 => {
            t.pose(4, 5, &["p.r.p", "Ppryp", ".PpP.", "..v"]);
            t.pose(10, 7, &["p.r", "PpP", ".v"]);
        }
        _ => {}
    }
    t.art(&[('v', 0x4A7A34), ('V', 0x6A9A44), ('l', 0xB8A0D8), ('L', 0x9A80C0), ('p', 0xA080D0), ('P', 0x7A58AA), ('r', 0xC81E1E), ('y', 0xF0C030)])
}

/// La gentiane jaune : une rosette de larges feuilles bleutees, puis la haute tige aux etoiles jaunes.
fn gentiane(s: i32) -> Art {
    let mut t = Toile::new();
    let large = (s + 2).min(6);
    let (bas, haut) = ("v".repeat(large as usize * 2 + 1), "V".repeat(large as usize * 2 - 1));
    t.pose(8 - large, 13, &[bas.as_str()]);
    t.pose(8 - large + 1, 12, &[haut.as_str()]);
    t.pose(7, 14, &["vVv"]);
    if s >= 4 {
        let haut = 13 - (s - 3) * 3;
        t.tige(8, haut.max(1), 's');
        for k in 0..(s - 3) {
            let y = 11 - k * 3;
            t.pose(6, y, &["v.v.v"]);
            if s >= 6 {
                t.pose(6, y - 1, &["y.Y.y"]);
                t.pose(7, y, &["Y.Y"]);
            }
        }
    }
    t.art(&[('v', 0x4E7E62), ('V', 0x6EA07E), ('s', 0x5A8A48), ('y', 0xE8B020), ('Y', 0xF8D850)])
}

/// Ce qui pend sous la branche : la queue, puis le fruit, de vert a mur selon l'age.
fn pendu(rangs: &[&str], pal: &[(char, u32)]) -> Art {
    let mut t = Toile::new();
    t.pose(0, 0, rangs);
    t.art(pal)
}

fn cerises(s: i32) -> Art {
    let (a, b) = [(0x6A9A3A, 0x8EBC52), (0xB8C858, 0xD8E07A), (0xD84A3A, 0xF07A5A), (0x9A1020, 0xD02A36)][s as usize];
    pendu(&["......k", ".....k.k", "....k...k", "...k.....k", "..k.......k", ".ab.......ab", "abba.....abba", "abaa.....abaa", ".aa.......aa", "", "", "......k", ".....k.k", "....ab..ab", "...abba.abba", "...aaa..aaa"], &[('k', 0x4A6A2A), ('a', a), ('b', b)])
}

fn abricots(s: i32) -> Art {
    let (a, b, r) = [(0x6A9A3A, 0x8EBC52, 0x6A9A3A), (0xA8C050, 0xC8D870, 0xA8C050), (0xE0A040, 0xF0C060, 0xE08A40), (0xE88A28, 0xF8B848, 0xD05A2A)][s as usize];
    pendu(&["....k", "....k.vv", "...aaa.v", "..abbaa", ".abbaaar", ".aaaaarr", "..aarrr", "...rr", "", "...........k", "..........aaa", ".........abbaa", ".........aaarr", "..........arr"], &[('k', 0x5A4A2A), ('v', 0x4A7A2C), ('a', a), ('b', b), ('r', r)])
}

fn noix(s: i32) -> Art {
    let (a, b) = [(0x5A8A3A, 0x7AAA4E), (0x5A8A3A, 0x7AAA4E), (0x6A8A3A, 0x8AAA52), (0x6A7A3A, 0x8A9A4E)][s as usize];
    let ouverte = s == 3;
    let nb = if ouverte { "abnnba" } else { "abbbba" };
    let (pres, loin) = (format!(".{nb}"), format!(".......{nb}"));
    pendu(&["....k", "....k", "..aaaa", ".abbbaa", pres.as_str(), ".abbbaa", "..aaaa", "", "..........k", "..........k", "........aaaa", ".......abbbaa", loin.as_str(), "........aaaa"], &[('k', 0x4A5A2A), ('a', a), ('b', b), ('n', 0x8A6A44)])
}

fn chataignes(s: i32) -> Art {
    let (a, b) = [(0x6A9A3A, 0x9ACA5A), (0x6A9A3A, 0x9ACA5A), (0x8A9A3A, 0xBACA5A), (0x9A8A4A, 0xC8B470)][s as usize];
    // La bogue herissee ; mure, elle s'ouvre sur ses chataignes.
    let coeur = format!("b{}b", if s == 3 { "aanna" } else { "abbba" });
    let (pres, loin) = (format!("..{coeur}"), format!(".........{coeur}"));
    pendu(&["....k", "..b.b.b", "...aabaa", pres.as_str(), "...abbba", "..b.b.b", "", "", "", "...........k", "..........b.b.b", "...........aabaa", loin.as_str(), "...........abbba", "..........b.b.b"], &[('k', 0x4A5A2A), ('a', a), ('b', b), ('n', 0x6A3A1E)])
}

/// L'eau du bisse : un courant clair entre ses joues de meleze.
fn eau_du_bisse() -> Art {
    image(&[
        "aabbaabbccaabbaa", "abbccbbaabbccbba", "bbaabbccbbaabbcc", "baabbaabbccbbaab", "aabbccbbaabbaabb", "abbaabbccbbaabba", "bccbbaabbaabbccb", "cbbaabbccbbaabbc",
        "aabbaabbccaabbaa", "abbccbbaabbccbba", "bbaabbccbbaabbcc", "baabbaabbccbbaab", "aabbccbbaabbaabb", "abbaabbccbbaabba", "bccbbaabbaabbccb", "cbbaabbccbbaabbc",
    ], &[('a', 0x2E6E9E), ('b', 0x3E86B6), ('c', 0x8CC4E4)])
}

/// Un andain vu d'en haut : des brins couches en travers, serres.
fn andain(pal: &[(char, u32)]) -> Art {
    image(&[
        "abcabdabcabdabca", "bcabdabcabdabcab", "cabdabcabdabcabd", "abdabcabdabcabda", "bdabcabdabcabdab", "dabcabdabcabdabc", "abcabdabcabdabca", "bcabdabcabdabcab",
        "cabdabcabdabcabd", "abdabcabdabcabda", "bdabcabdabcabdab", "dabcabdabcabdabc", "abcabdabcabdabca", "bcabdabcabdabcab", "cabdabcabdabcabd", "abdabcabdabcabda",
    ], pal)
}

// ---------------------------------------------------------------- les objets

fn objet(id: u32) -> Option<Art> {
    let grains = |a: u32, b: u32, c: u32| image(&GRAINS, &[('a', a), ('b', b), ('c', c)]);
    Some(match id {
        RAISIN => image(&["......kk", "......k.vv", "...rRr.vvv", "..rRrRrRvv", "..RrRrRrR", ".rRrRrRrR", "..RrRrRrR", "...rRrRr", "...RrRrR", "....rRr", "....RrR", ".....r"], &[('k', 0x5A3C22), ('v', 0x4E8A34), ('r', 0x3A1E46), ('R', 0x6A3A7A)]),
        SARMENT => image(&["...........vv", "..........vVVv", ".........kbvv", "........kbbn", ".......kbbn", ".vv...kbbn", "vVVv.kbbn", ".vvvkbbn", "...kbbn", "..kbbn", ".kbbn", "kbbn", ".kk"], &[('k', 0x4A301A), ('b', 0x7A5434), ('n', 0x9A7444), ('v', 0x5E9C3C), ('V', 0x7EBC54)]),
        JUS_RAISIN => image(&["......cc", "......kk", ".....g..g", ".....g..g", "....gggggg", "....grRrrg", "....gRrrrg", "....grrRrg", "....grrrrg", "....gRrrRg", "....gggggg"], &[('c', 0x8A6A44), ('k', 0xD8E8F0), ('g', 0xC8E0E8), ('r', 0x5A2A6A), ('R', 0x8A4A9A)]),
        CERISES => image(&[".........vv", "......kkvvv", ".....k.kvv", "....k...k", "...k....k", "..k......k", "..rr.....k", ".rRrr...rrr", "rRrrrr.rRrrr", "rrrrrr.rrrrr", ".rrrr..rrrrr", "..rr....rrr"], &[('k', 0x4A6A2A), ('v', 0x5E9C3C), ('r', 0xA01424), ('R', 0xE84A50)]),
        ABRICOT => image(&["......kvv", "......kvVv", "....oooo", "...oyyooo", "..oyyoooor", "..ooooooor", "..oooooorr", "...ooorrr", "....orrr"], &[('k', 0x5A4A2A), ('v', 0x4E8A34), ('V', 0x6EAA4A), ('o', 0xF0A040), ('y', 0xF8D070), ('r', 0xD8643A)]),
        NOIX => image(&["....nnnn", "...nbnbnn", "..nbnnbnbn", "..nnbnnbnn", "..nbnnbnbn", "..nnbnbnnn", "...nnbnnn", "....nnnn"], &[('n', 0x8A6A44), ('b', 0x6A4E30)]),
        CHATAIGNE => image(&[".....k", "....kbbk", "...kbcbbk", "..kbcbbbbk", "..kbbbbbbk", "..kbbbbbbk", "...kbbbbk", "...eeeeee", "....eeee"], &[('k', 0x3A2214), ('b', 0x6A3A1E), ('c', 0x9A5A30), ('e', 0xD8C49A)]),
        CHATAIGNES_GRILLEES => image(&["", "..kbbk...kbbk", ".kbyyyk.kbyyk", ".kbyyyk.kyyyk", ".kbbbbk.kbbbk", "..eeee...eee", "", "....kbbk", "...kbyybk", "...kbbbbk", "....eeee"], &[('k', 0x2A1A10), ('b', 0x5A2E16), ('y', 0xE8C880), ('e', 0xB09A70)]),
        BULBE_SAFRAN => image(&["......v", "....v.vV", "....vVv", "....nkn", "...nknkn", "..nknknkn", ".nknknknkn", ".knknknknk", ".nknknknkn", "..nknknkn", "...nknkn", "....www"], &[('v', 0x6A9A44), ('V', 0x8ABA5A), ('n', 0x8A6A44), ('k', 0x6A4E30), ('w', 0xE0D0B0)]),
        SAFRAN => image(&["..rr....rr", "..rRr..rRr", "...rR..rR", ".r.rRr.rRr", "rRr.rR.rR", "rRr.rRrRr", ".rRr.rRr", "..rRrrRr", "...rRRr", "....rRr", "....rRr", ".....r"], &[('r', 0xB81818), ('R', 0xE84A30)]),
        GRAINES_GENTIANE => grains(0xC8A060, 0x9A7840, 0x6A5028),
        RACINE_GENTIANE => image(&["..yyy", ".yYYYy", "..yYYyy", "...yYYYy", "....yYYyy", ".yy..yYYYy", "..yYy.yYYy", "...yy..yYYy.y", "........yYYyy", "....yyy..yYYy", "......yyyyYy", "..........yy"], &[('y', 0x9A7434), ('Y', 0xD0A858)]),
        REMEDE_GENTIANE => image(&[".....kk", ".....cc", "....g..g", "....gyyg", "...gyyyyg", "...gYYYYg", "...gyWWyg", "...gYYYYg", "...gyyyyg", "....gggg"], &[('k', 0x6A4A2A), ('c', 0x8A6A44), ('g', 0x6A5A3A), ('y', 0xB08A30), ('Y', 0xC89A3A), ('W', 0xF4E8B0)]),
        FAUX => image(&["..bbbbbbbbb", ".bcccccccbbkk", "bcbbbbbbbbbkk", "bb........kk", "..........kk", ".........kk", "......hh.kk", ".......hkk", "........kk", ".......kk", "......kk", ".....kk", "....kk"], &[('b', 0xB8C2CC), ('c', 0xEEF2F6), ('k', 0x7A5434), ('h', 0x9A7444)]),
        FOIN => image(&["", "...a.b.c.a", "..b.ca.b.cb", ".abcabcabcab", ".bcabcabcabc", ".nnnnnnnnnnn", ".cabcabcabca", ".abcabcabcab", "..c.ab.c.a", "...b.c.a.b"], &[('a', 0x9C8842), ('b', 0xC8B462), ('c', 0xE6D28A), ('n', 0x8A5A2E)]),
        SONNAILLE => image(&["....nnnnnn", "...n......n", "...n......n", "....kkkkkk", "...kyyyyYk", "..kyyyyYYyk", "..kyyyYYyyk", ".kyyyyyyyyyk", ".kyyyyyyyyyk", ".kkkkkkkkkkk", "......o"], &[('n', 0x5A3A22), ('k', 0x4A3A1A), ('y', 0xA87A30), ('Y', 0xE0B860), ('o', 0x6A5A3A)]),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bloc et chaque objet de l'etape 3 a son dessin, de chacune de ses textures.
    #[test]
    fn tout_a_son_dessin() {
        for b in VIGNE..=BOTTE_FOIN {
            for f in 0..neuf(b).unwrap().textures as Tile {
                assert!(art(T_BLOCS + (b - BLOCS) * 16 + f).is_some(), "{} {f}", neuf(b).unwrap().mot);
            }
        }
        for id in RAISIN..=SONNAILLE {
            assert!(art(T_OBJETS + (id - OBJETS)).is_some(), "{}", objet_de(id).unwrap().mot);
        }
        assert!(art(T_BLOCS + (HORLOGE_GARE - BLOCS) * 16).is_none());
    }
}
