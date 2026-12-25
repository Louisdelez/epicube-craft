//! Les textures de la quatrieme etape de la Suisse, « Les gens » : la maison, la ville, l'hotel, le chocolat, les plats,
//! les vetements, les fetes et les jeux. Un meuble emprunte l'essentiel de sa peau aux blocs du jeu
//! (`shared::suisse::meubles`) : on ne dessine ici que ce qui n'est qu'a lui.
//!
//! La palette : le vert des catelles, le rouge des volets et des geraniums, le bois blond, le laiton, le brun du
//! chocolat. Peu de tons, la lumiere en haut a gauche.
use crate::pixel_usa::{image, trois, Gamme, N};
use crate::pixel_usa_terre::bol;
use crate::pixels::art::{self, noise, rnd};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

/// Une catelle : un carreau en relief, son bord clair, son fond email, son joint.
fn catelles(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x.floor().rem_euclid(16.0), y.floor().rem_euclid(16.0));
        let bord = u.min(v).min(15.0 - u).min(15.0 - v);
        let n = rnd((x / 16.0) as i32, (y / 16.0) as i32, graine);
        let losange = (u - 7.5).abs() + (v - 7.5).abs();
        let c = if bord < 1.0 { 0x24402E }
            else if bord < 2.0 { if u < 15.0 - v { 0x86C49A } else { 0x38704C } }
            else if (losange - 4.5).abs() < 0.8 { 0x9AD2AA }
            else if losange < 4.0 { 0x64A87C }
            else if n > 0.5 { 0x4C8E64 } else { 0x46865E };
        pxh(c, G::Flat, if bord < 1.0 { 0.1 } else { 0.7 }, 0.5)
    })
}

/// Un liquide epais et calme : trois tons, un reflet.
pub(crate) fn epais(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let n = noise(x / 32.0, y / 32.0, 4, graine);
        let l = (x + y * 1.6 + n * 14.0).rem_euclid(16.0);
        pxh(if l < 2.0 { t[2] } else if n > 0.5 { t[1] } else { t[0] }, G::Flat, 0.4, 0.6)
    })
}

/// La porte d'un foyer de fonte, fermee ou rouge.
fn foyer(feu: bool, graine: u32) -> Art {
    shape(N, graine, false, move |x, y| {
        let bord = x.min(31.0 - x).min(y).min(31.0 - y);
        let fente = (6.0..26.0).contains(&x) && (10.0..26.0).contains(&y) && x.rem_euclid(6.0) < 3.0;
        if fente {
            let t = rnd(x as i32 / 2, y as i32 / 2, graine);
            return pxh(if !feu { 0x141214 } else if t > 0.6 { 0xFFE070 } else if t > 0.25 { 0xFF9030 } else { 0xD84818 }, G::Flat, 0.2, 0.0);
        }
        pxh(if bord < 2.0 { 0xC89A48 } else if (13.0..19.0).contains(&x) && (4.0..7.0).contains(&y) { 0xE8C070 } else { 0x34323A }, G::Metal, 0.6, 0.3)
    })
}

/// Une texture de bloc ; None si ce bloc n'est pas d'ici.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let graine = 17000 + (b - BLOCS) * 16 + f;
    let bois = |t: [u32; 3]| art::planks(&trois(t), "abcd", N, graine);
    Some(match (b, f) {
        (CATELLES, _) => catelles(17001),
        // La frise du poele : des coeurs blancs sur le vert.
        (POELE, 0) => image(&["wwwwwwwwwwwwwwww", "vvvvvvvvvvvvvvvv", "vwwvwwvvvwwvwwvv", "wwwwwwwvwwwwwwwv", "wwwwwwwvwwwwwwwv", "vwwwwwvvvwwwwwvv", "vvwwwvvvvvwwwvvv", "vvvwvvvvvvvwvvvv", "vvvvvvvvvvvvvvvv", "wwwwwwwwwwwwwwww", "vvvvvvvvvvvvvvvv", "vwwvwwvvvwwvwwvv", "wwwwwwwvwwwwwwwv", "vwwwwwvvvwwwwwvv", "vvwwwvvvvvwwwvvv", "vvvwvvvvvvvwvvvv"], &[('v', 0x3E7A56), ('w', 0xEEF0E2)]),
        (POELE, _) => foyer(f == 2, graine),
        // Le berceau : l'arole sculpte de rosaces.
        (BERCEAU, _) => bois([0xB08A58, 0xC8A470, 0xDCBC88]).over(&image(&["", "......cccc", "....cc.cc.cc", "...c..cccc..c", "..c.c..cc..c.c", "..cccc.cc.cccc", "..c.cccccccc.c", "..cccc.cc.cccc", "..c.c..cc..c.c", "...c..cccc..c", "....cc.cc.cc", "......cccc", "", "cccccccccccccccc"], &[('c', 0x7A5430)])),
        // Le volet : des chevrons rouges et blancs dans leur cadre.
        (VOLET, _) => shape(N, graine, false, |x, y| {
            let (x, y) = (x.floor(), y.floor());
            let bord = x.min(31.0 - x).min(y).min(31.0 - y);
            let flamme = ((x - 15.5).abs() + y).rem_euclid(16.0) < 8.0;
            pxh(if bord < 1.0 { 0x5E1A16 } else if bord < 3.0 { 0x8E2A22 } else if flamme { 0xF0EADC } else { 0xB8362C }, G::Wood, 0.6, 0.0)
        }),
        (GERANIUMS, _) => image(&["...rr.....rr", "..rRrr...rRrr.rr", "..rrRr.r.rrRrrRr", ".rrrr.rRr.rr..rr", ".rRrvrrRrrv.vr", "vrrv.vrrrvvvvrRr", "vvvvvvvvv.vVvrrr", ".vVvVvvvVvvvvvv", "vvvvvvVvvvvVvvVv", "vVv.vvvvv.vvvvvv", ".v.v.vVv.v.vv.v", "..v...v...v..v"], &[('r', 0xD8302C), ('R', 0xFF7A66), ('v', 0x3E7A34), ('V', 0x6CAA4C)]),
        (BASSIN_TRONC, _) => epais([0x3E7498, 0x5490B4, 0xB4DCEC], graine),
        // Les assiettes sur leur etagere.
        (VAISSELIER, _) => image(&["nnnnnnnnnnnnnnnn", "n.wwww..wwww...n", "nwzzzzwwzzzzww.n", "nwzwwzwwzwwzww.n", "nwzwwzwwzwwzwz.n", "nwzzzzwwzzzzww.n", "n.wwww..wwww...n", "nnnnnnnnnnnnnnnn", "n..rrr..yyy..rrn", "n.rwwwr.yyy.rwwn", "n.rwrwr.yYy.rwrn", "n.rwwwr.yyy.rwwn", "n..rrr..yyy..rrn", "nnnnnnnnnnnnnnnn", "nnnnnnnnnnnnnnnn", "nnnnnnnnnnnnnnnn"].map(|r| r.replace('.', "m")).each_ref().map(|r| r.as_str()), &[('n', 0x6A4628), ('m', 0x4A2E1A), ('w', 0xF4F0E4), ('z', 0x3E6CB0), ('r', 0xB8362C), ('y', 0xD8A048), ('Y', 0x8A5A20)]),
        // Les pendeloques de cristal, pleines de lumiere.
        (LUSTRE, _) => shape(N, graine, true, |x, y| {
            let (u, v) = (x.rem_euclid(8.0) - 3.5, y.rem_euclid(11.0) - 5.0);
            let d = u.abs() * 1.4 + v.abs();
            (d < 5.6).then(|| pxh(if d < 1.6 { 0xFFFFFF } else if u + v < 0.0 { 0xFFF2C8 } else { 0xE8C880 }, G::Flat, 0.8, 0.8)).flatten()
        }),
        // Le fer forge : des barreaux, des volutes, un coeur.
        (BALCON_FER, _) => shape(N, graine, true, |x, y| {
            let u = x.rem_euclid(16.0) - 7.5;
            let lisse = y < 2.0 || y > 30.0;
            let barreau = (u.abs() - 7.5).abs() < 1.0;
            let haut = ((u.abs() - 3.0).hypot(y - 10.0) - 3.0).abs() < 0.8;
            let coeur = y >= 10.0 && (u.abs() - (22.0 - y) * 0.5).abs() < 0.8 && y < 22.0;
            let pied = y > 22.0 && u.abs() < 0.9;
            (lisse || barreau || haut || coeur || pied).then(|| pxh(if lisse { 0x565C68 } else { 0x2A2E36 }, G::Metal, 0.8, 0.2)).flatten()
        }),
        // Le vitrail : une cime blanche, le ciel, un lac.
        (VITRAIL_ALPESTRE, _) => shape(N, graine, false, |x, y| {
            let (x, y) = (x.floor(), y.floor());
            let crete = 9.0 + (x - 15.0).abs() * 0.9;
            let neige = crete + 4.0 + ((x as i32 / 3) % 2) as f32 * 2.0;
            let plomb = x < 1.0 || x > 30.0 || y < 1.0 || y > 30.0 || (y - crete).abs() < 0.9 || y == 23.0 || (x == 10.0 || x == 21.0) && y > 23.0 || y < crete && (x == 7.0 || x == 24.0);
            let c = if plomb { 0x2A2630 } else if y < crete { if y < 6.0 { 0x6CA8E4 } else { 0xF4C86C } } else if y < neige { 0xF8FAFC } else if y < 23.0 { 0x5C7AA8 } else if (x + y).rem_euclid(8.0) < 2.0 { 0x9CDCE4 } else { 0x3C9CB0 };
            pxh(c, G::Flat, if plomb { 0.9 } else { 0.4 }, 0.4)
        }),
        (MIROIR, _) => shape(N, graine, false, |x, y| {
            let l = (x + y).rem_euclid(32.0);
            pxh(if (6.0..9.0).contains(&l) || (11.0..12.5).contains(&l) { 0xFFFFFF } else if y < 16.0 { 0xC8DCE8 } else { 0xB0C8D8 }, G::Flat, 0.5, 0.9)
        }),
        // Le cuir des malles : des sangles, des coins de laiton, des etiquettes.
        (BAGAGES, _) => image(&["yyccccccccccccyy", "ycCCbCCCCCCbCCcy", "cCCCbCCCCCCbCCCc", "cCCCbCwwwwCbCCCc", "cCCCbCwzzwCbCCCc", "cCCCbCwwwwCbCCCc", "cCrrbCCCCCCbCCCc", "cCrwbCCCCCCbCCCc", "cCrrbCCyyCCbCCCc", "ccccbccyyccbcccc", "cCCCbCCCCCCbCCCc", "cCCCbCCCCCCbCvvc", "cCCCbCCCCCCbCvwc", "cCCCbCCCCCCbCvvc", "ycCCbCCCCCCbCCcy", "yyccccccccccccyy"], &[('c', 0x5E3A20), ('C', 0x8E5E34), ('b', 0x3E2616), ('y', 0xD8A840), ('w', 0xF0E8D4), ('z', 0x3E6CB0), ('r', 0xB8362C), ('v', 0x4C8E5A)]),
        (TORREFACTEUR, _) => foyer(f == 1, graine),
        (BROYEUR, _) => epais([0x3E2416, 0x522F1C, 0x7A4A2C], graine),
        (CONCHE, 0) => epais([0x3A2014, 0x4C2A1A, 0x8A5434], graine),
        (CONCHE, 1) => bois([0x4A3020, 0x5E3E2A, 0x764E36]),
        (CONCHE, 2) => epais([0x7A4A2C, 0x8E5A38, 0xC08A5C], graine),
        // Le devant de la conche : la roue et sa courroie.
        (CONCHE, _) => image(&["gggggggggggggggg", "gccccclllcccccCg", "gcccllkkkllcccCg", "gcclkkClCkklccCg", "gclkCClClCCklcCg", "gclkClClClCklcCg", "gclkllllllklcccg", "gclkClClClCklcCg", "gclkCClClCCklcCg", "gcclkkClCkklccCg", "gcccllkkkllcccCg", "gccccclllcccccCg", "gccccccccccccccg", "gccccccccccccccg", "gCCCCCCCCCCCCCCg", "gggggggggggggggg"], &[('g', 0x7A828C), ('c', 0x6A4630), ('C', 0x503222), ('l', 0xC6CED6), ('k', 0x3A3E46)]),
        // La fondue : creme et doree, des bulles.
        (CAQUELON, 0) => shape(N, graine, true, move |x, y| {
            let (i, j) = ((x / 6.0) as i32, (y / 6.0) as i32);
            let (cx, cy) = (i as f32 * 6.0 + 2.0 + rnd(i, j, graine) * 2.0, j as f32 * 6.0 + 2.0 + rnd(j, i, graine) * 2.0);
            let d = (x - cx).hypot(y - cy);
            pxh(if d < 1.2 { 0xFFFBE4 } else if d < 2.2 && rnd(i, j, 3) > 0.4 { 0xE8C060 } else if noise(x / 32.0, y / 32.0, 4, graine) > 0.5 { 0xFAE49C } else { 0xF4D884 }, G::Flat, 0.4, 0.6)
        }),
        (CAQUELON, _) => shape(N, graine, false, |x, y| {
            let d = ((x - 15.5).abs() / 14.0).max(0.0) + (31.0 - y) / 40.0;
            (d < 1.0).then(|| pxh(if d < 0.35 { 0xFFF4C0 } else if d < 0.6 { 0xFFC040 } else { 0x4C8CE8 }, G::Flat, 0.2, 0.0)).flatten()
        }),
        // La demi-meule : la croute, puis la tranche qui fond.
        (DEMI_MEULE, 0) => shape(N, graine, true, move |x, y| {
            let n = noise(x / 32.0, y / 32.0, 6, graine);
            pxh(if n > 0.62 { 0xD89A4C } else if n > 0.36 { 0xC4843A } else { 0xA86C2C }, G::Flat, n, 0.1)
        }),
        (DEMI_MEULE, _) => shape(N, graine, false, move |x, y| {
            let coule = 5.0 + 4.0 * noise(x / 32.0, 0.3, 8, graine);
            let trou = rnd(x as i32 / 3, y as i32 / 3, graine) > 0.94;
            pxh(if y < 2.0 { 0x8E5424 } else if y < coule { 0xE8A040 } else if trou { 0xD8B858 } else { 0xF8E090 }, G::Flat, 0.4, if y < coule { 0.7 } else { 0.2 })
        }),
        // Le tableau des heures : un titre noir, des lignes, une locomotive.
        (TABLEAU_HEURES, _) => image(&["wwwwwwwwwwwwwwww", "wkkkkkkkkkkkkkkw", "wwwwwwwwwwwwwwww", "wrrwkkkkkkwkkwew", "wwwwwwwwwwwwwwww", "wrrwkkkkwwwkkwew", "wwwwwwwwwwwwwwww", "wrrwkkkkkwwkkwew", "wwwwwwwwwwwwwwww", "wrrwkkkkkkwkkwew", "weeeeeeeeeeeeeew", "wwwwkwwwwkkkwwww", "wwwkkkkkkkwkwwww", "wwkkkkkkkkkkkwww", "wwwkwwkwwkwwkwww", "wwwwwwwwwwwwwwww"], &[('w', 0xF4EEDC), ('k', 0x3A342E), ('r', 0xB8362C), ('e', 0xC8BCA0)]),
        // Le tapis de jass : vert, une ardoise, des cartes.
        (TABLE_JASS, _) => shape(N, graine, true, move |x, y| pxh(if rnd(x as i32, y as i32, graine) > 0.7 { 0x357A48 } else { 0x2E6C40 }, G::Flat, 0.2, 0.0)).over(&image(&["", "", "..www", "..wrw......kkkk", "..www.www..kwwk", "......wyw..kwkk", "......www..kkkk", "", ".........www", ".........wvw", "..kkkk...www", "..kwkk", "..kwwk.www", "..kkkk.wbw", ".......www"], &[('w', 0xF8F2E0), ('r', 0xC4302C), ('y', 0xD8A030), ('v', 0x3E7A34), ('b', 0x7A4A24), ('k', 0x3A3E46)])),
        // Le lampion : des plis de papier rouge et blanc, une cime decoupee.
        (LAMPION, _) => shape(N, graine, true, |x, y| {
            let pli = y.rem_euclid(4.0) < 1.0;
            let d = (x - 15.5).abs() / 16.0;
            let cime = y > 10.0 + (x.rem_euclid(16.0) - 8.0).abs() * 1.4 && y < 22.0;
            pxh(match (cime, pli) { (true, false) => 0xFFF8E0, (true, true) => 0xF4D8A0, (_, false) if d < 0.5 => 0xFF7A48, (_, false) => 0xE8503C, _ => 0xB8302C }, G::Flat, 0.4, 0.1)
        }),
        (POTEAU_POMME, _) => shape(N, graine, true, |x, y| {
            let d = (x - 10.0).hypot(y - 10.0);
            pxh(if d < 3.0 { 0xFFB8A0 } else if d < 13.0 { 0xD8362C } else { 0xA8241E }, G::Flat, 0.5, 0.6)
        }),
        _ => return None,
    })
}

/// Une assiette vue d'un peu haut, et ce qu'on y a servi : cinq rangs de douze.
fn assiette(dessus: [&str; 5], pal: &[(char, u32)]) -> Art {
    let mut p: Gamme = vec![('W', 0xFFFFFF), ('E', 0xD8DCE0), ('G', 0xA4ACB4)];
    p.extend_from_slice(pal);
    let l: Vec<String> = dessus.iter().map(|r| format!("..{r:.<12}")).collect();
    image(&["", "", &l[0], &l[1], &l[2], &l[3], &l[4], "WWWWWWWWWWWWWWWW", "WEEEEEEEEEEEEEEG", ".WEEEEEEEEEEEEG", "..GGEEEEEEEEGG", "....GGGGGGGG"], &p)
}

/// Un gateau rond : la croute, le dessus a deux tons.
fn gateau(t: [u32; 2], croute: [u32; 2]) -> Art {
    image(&["", "", "....pppppppp", "..ppaabaababpp", ".paabaabbaabaap", "pabbaabaabaabbap", "pqabaabbaabaabqp", "qpqqabaabaabqqpq", "qqppqqqqqqqqppqq", ".qqqppppppppqqq", "..qqqqqqqqqqqq", "....qqqqqqqq"], &[('a', t[0]), ('b', t[1]), ('p', croute[0]), ('q', croute[1])])
}

/// Des petites pieces rondes en tas (malakoffs, tailles, pains d'anis).
fn pieces(t: [u32; 4]) -> Art {
    image(&["", "......aaaa", "....aabbbbcc", "...aabbbbbbcc", "...abbdbbbbbc", "...cbbbbbdbcc", ".aaaccbbbbccaaa", "aabbbccccccabbbc", "abbbbbcaabbbbbbbc", "abdbbbcabbdbbbcc", "cbbbbccabbbbbdc", ".ccccc.cbbbbbcc", "........cccccc"], &[('a', t[0]), ('b', t[1]), ('c', t[2]), ('d', t[3])])
}

/// Une tablette de chocolat, un coin deballe.
pub(crate) fn tablette(t: [u32; 3], papier: [u32; 2]) -> Art {
    image(&["..kkkkkkkkkkkk", ".kaabkaabkaabk", ".kabbkabbkabbk", ".kkkkkkkkkkkkk", ".kaabkaabkaabk", ".kabbkabbkabbk", ".kkkkkkkkkkkkk", ".kaabkaabllllk", ".klllllllppppk", ".kppppppppPPpk", ".kpPPPPpppPPpk", ".kpPppPpppppPk", ".kpPPPPppppppk", ".kppppppppPPPk", ".kPPPPPPPPPPPk", "..kkkkkkkkkkk"], &[('k', t[2]), ('a', t[0]), ('b', t[1]), ('l', 0xE8ECF0), ('p', papier[0]), ('P', papier[1])])
}

/// Le dessin d'un objet ; None s'il n'est pas d'ici.
pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    let (ble, dore) = ([0xF4D494, 0xD8A458], [0xF8E090, 0xE8B848]);
    Some(match id {
        FEVES_TORREFIEES => image(&["", "....kkkk", "...kaabbk", "..kaabbbk.kkkk", "..kabbbbkkaabbk", "..kbbbbkkaabbbk", "...kbbk.kabbbbk", "....kk..kbbbbk", "..kkkk...kbbk", ".kaabbk...kk", ".kabbbbk.kkkk", ".kbbbbbkkaabbk", "..kbbbk.kabbbk", "...kkk..kbbbbk", ".........kkkk"], &[('k', 0x2E180C), ('a', 0x8E5630), ('b', 0x5E3218)]),
        PATE_CACAO => image(&["", "", ".....kkkkkk", "...kkaabbbbkk", "..kaabbbbbbbbk", ".kaabbbbabbbbbk", ".kabbbbaabbbbck", ".kbbabbbbbbbcck", ".kbaabbbbbbccck", "..kbbbbbbcccck", "...kkbbccccck", ".....kkkkkkk"], &[('k', 0x24120A), ('a', 0x8A5434), ('b', 0x54301C), ('c', 0x3A2014)]),
        CHOCOLAT_NOIR => tablette([0x7A4A2C, 0x4C2A1A, 0x2A150C], [0x2E5A8E, 0xD8A840]),
        CHOCOLAT_LAIT => tablette([0xC08A5C, 0x965E38, 0x5A3218], [0xB8362C, 0xF4EEDC]),
        // Le Plateau.
        ROSTI => assiette(["..aabaabaa", ".abaabbaaba", "abbabaabbaba", "baabbabaabab", ".cbccbcbbcc"], &[('a', 0xF4C860), ('b', 0xD8983C), ('c', 0x9A6020)]),
        EMINCE => assiette(["..wwmwww..", ".wmmwwmwbaba", "wwmwwmmwabab", "wmmwmwwwbaba", ".wwwwmww.ab"], &[('w', 0xF4E8CC), ('m', 0xB88A5C), ('a', 0xF4C860), ('b', 0xD8983C)]),
        MUESLI => bol(["....rwnwar", "...wnwrwwnwr", "..wrwanwrwwa"], &[('w', 0xF8F0DC), ('r', 0xC4303C), ('a', 0x9CC45C)]),
        SOUPE_ORGE => bol(["....owwoww", "...wowcwowvw", "..owwvwowcwo"], &[('w', 0xE8D8A8), ('o', 0xF8F0D0), ('c', 0xE8883C), ('v', 0x6CA048)]),
        CHOUCROUTE => assiette(["...rrr.mmm", "..rRRrrmMMm", ".wwyrrwwmmyw", "ywwyywwyywwy", ".ywwyywywwy"], &[('w', 0xF4ECC4), ('y', 0xD8CC88), ('r', 0xC46450), ('R', 0xE89478), ('m', 0xE8A8A0), ('M', 0xB86458)]),
        // L'Ouest.
        PAPET => assiette(["...ssssss", ".vvsSsssSvv", "vVvssssssvVv", "yvVvyyvVvyvy", ".yyvvyyyvvy"], &[('s', 0xA8482C), ('S', 0xD87850), ('v', 0x7CAC50), ('V', 0xB4D488), ('y', 0xF0E0A0)]),
        FILETS_PERCHE => assiette(["..aab.aab", ".aabb.aabb.y", "aabbcaabbcyY", "abbccabbccyy", ".ccc..ccc.vv"], &[('a', 0xFCE0A0), ('b', 0xE0B060), ('c', 0xB07C38), ('y', 0xF4DC48), ('Y', 0xFFF4A0), ('v', 0x5C9A44)]),
        GATEAU_FROMAGE => gateau(dore, ble),
        TAILLE => pieces([0xF4C878, 0xD89C4C, 0x9A6428, 0x7A3E24]),
        MALAKOFF => pieces([0xFCD888, 0xE4AC50, 0xA87430, 0xFFF0C0]),
        SOUPE_LEGUMES => bol(["....vocovc", "...covcvvoco", "..vcvoccvcvo"], &[('v', 0x6CA048), ('o', 0xE8883C), ('c', 0xE4C878)]),
        // Les alpages.
        MACARONIS => assiette(["..yYy.yYy", ".yYyoyYyyoy", "yYywyYyowyYy", "oyYyyoyYywyo", ".yyoyyyyoyy"], &[('y', 0xF0C858), ('Y', 0xFFE89C), ('o', 0xB07434), ('w', 0xFCF4D8)]),
        RACLETTE => assiette(["....ffff", "..fFFfffff.p", ".fFffffffFpP", "pfffoffffopp", "Pp.ff..ff.vv"], &[('f', 0xF8D878), ('F', 0xFFF0B8), ('o', 0xD8983C), ('p', 0xD8B878), ('P', 0xF0DCA8), ('v', 0x5C8A3C)]),
        MERINGUES => assiette([".....ww", "..ww.wWWw", ".wWWwWWWWww", "wWWWWwcccwWw", "wwcccccccccw"], &[('w', 0xF0E4D0), ('W', 0xFFFCF4), ('c', 0xFFF4DC)]),
        SERAC_GRILLE => assiette(["", ".aaaaaaaaa", "abobobobobab", "aobobobobobc", "ccccccccccc"], &[('a', 0xFCF4DC), ('b', 0xF0E0B8), ('o', 0xB47838), ('c', 0xC8A870)]),
        // Les grandes vallees.
        ASSIETTE_SECHEE => assiette(["..rRr..yYy", ".rRRrrryYYy", "rRrrRRryyyyn", "rrRRrrRrynnn", ".rrr.rrr.nn"], &[('r', 0x8E2A2C), ('R', 0xC45450), ('y', 0xF0D070), ('Y', 0xFFF0B0), ('n', 0x7A5430)]),
        CHOLERA => gateau([0xE4AC50, 0xC4843A], ble),
        TARTE_ABRICOTS => gateau([0xF8A83C, 0xE07C24], ble),
        RISOTTO_SAFRAN => assiette(["...yYyyYy", "..yyYyyYyyy", ".yYyyryyYyyY", "yyYyyyyryyYy", ".yyyYyyyyyy"], &[('y', 0xF4C030), ('Y', 0xFFE88C), ('r', 0xC43C20)]),
        // L'Est.
        CAPUNS => assiette(["..vVv..vVv", ".vVVvv.vVVvv", "vVvvvvvVvvvv", "wvvvwwwvvvww", ".wwmwwwmwww"], &[('v', 0x3E7A34), ('V', 0x74AC54), ('w', 0xF8F0D8), ('m', 0xA84840)]),
        SOUPE_GRISONS => bol(["....wowmwo", "...owmwowvwm", "..wowvwowmwo"], &[('w', 0xF0E4C4), ('o', 0xFCF4DC), ('m', 0xA84840), ('v', 0x6CA048)]),
        VIANDE_GRISONS => image(&["", ".........cccc", ".......ccaabbc", ".....ccaabbabbc", "....caabbabbbdc", "...cabbabbbddc", "..cabbabbddcc", ".cabbabbdccaac", ".cabbbddcaabbc", "..cddccaabbabc", "...cccabbabbdc", "....cabbabbdc", "....cabbbddc", ".....ccccc"], &[('a', 0xD86058), ('b', 0xA83438), ('d', 0x7A2024), ('c', 0x4A1418)]),
        PIZOKEL => assiette(["..yYy.vyYy", ".yYyvyYyyvy", "yYyyoyYyvyYy", "vyYyyyoyYyyv", ".yyvyyyyvyy"], &[('y', 0xDCC48C), ('Y', 0xF4E4B8), ('v', 0x5C9244), ('o', 0xE8B848)]),
        TOURTE_NOIX => gateau([0xC89454, 0xA87038], [0xE4BC74, 0xB88440]),
        // Le Tessin.
        POLENTA => assiette(["...yyyyyy", "..yYYYyyyy", ".yYYyyyyyoy", "yYyyyyyyooyy", ".yyyyyyyyy"], &[('y', 0xF0BC30), ('Y', 0xFFE480), ('o', 0xD89420)]),
        BRASATO => assiette(["..mMMm.yyy", ".mMMmmmyYYy", "mMmmmmmyyyyy", "ssmmmsssyyys", ".sssssssss"], &[('m', 0x7A3A24), ('M', 0xA85C3C), ('s', 0x4E1E18), ('y', 0xF0BC30), ('Y', 0xFFE480)]),
        PAIN_CHATAIGNES => image(&["", "", ".....aaaaaa", "...aabbbbbbaa", "..abbbabbabbba", ".abbabbabbabbbc", ".abbbabbabbabbc", "abbbabbabbabbbbc", "abbbbbbbbbbbbbcc", "cbbbbbbbbbbbbbcc", "ccbbbbbbbbbbcccd", ".dccccccccccccd", "..dddddddddddd"], &[('a', 0xC08A5C), ('b', 0x946038), ('c', 0x6E4424), ('d', 0x4A2C16)]),
        MINESTRONE => bol(["....rvrwrv", "...vrorrvrwr", "..rwrvrorrvr"], &[('r', 0xC8502C), ('v', 0x6CA048), ('w', 0xF4E8C4), ('o', 0xE8983C)]),
        TOURTE_PAIN => gateau([0x6A4028, 0x8E5A38], [0x8E5A38, 0x5E3820]),
        // Les fetes. Le pain d'anis : un moule sculpte, blanc comme neige.
        PAIN_ANIS => image(&["", ".aaaaaaaaaaaaa", "aabbbbbbbbbbbbc", "abbbbbcbcbbbbbc", "abbbcbcccbcbbbc", "abbccccbccccbbc", "abbbcbcccbcbbbc", "abbbbbcbcbbbbbc", "abbbbbbcbbbbbbc", "abbcbbbcbbbcbbc", "abbbccbcbccbbbc", "abbbbbccccbbbbc", "abbbbbbbbbbbbbc", "acccccccccccccc", ".ddddddddddddd"], &[('a', 0xFFFFFF), ('b', 0xF4EEDC), ('c', 0xC8B890), ('d', 0xA08850)]),
        SOUPE_AOUT => bol(["....wrwvwm", "...vwmwrwwvw", "..wrwwvwmwrw"], &[('w', 0xE8D49C), ('r', 0xC4303C), ('m', 0xC07860), ('v', 0x6CA048)]),
        GATEAU_ROIS => image(&["....yy.yy.yy", "....yyyyyyyy", "....oyoyoyoy", "......aaaa", "...aabbbbaaaa", "..abbwbabbwbba", ".aaabbabbabbaaa", "abbbaccccccabwba", "abwbbaccccabbbba", "cbbbbaaaaaabbbbc", ".ccabbwbbbwbacc", "...ccbbwbbbcc", ".....cccccc"], &[('y', 0xF4C840), ('o', 0xB8862C), ('a', 0xF4C878), ('b', 0xD89C4C), ('c', 0x9A6428), ('w', 0xFFFFFF)]),
        // Les vetements.
        PELERINE_LODEN => image(&["......kkkk", ".....kaabbk", "....kaakkbbk", "....kakkkkbk", "...kaabyybbbk", "...kaaabbbbbk", "..kaabaabbcbbk", "..kaabaabbcbbk", ".kaaabaabbcbbbk", ".kaabaaabbbcbbk", ".kaabaaabbbcbbk", "kaaabaaabbbcbbbk", "kaabaaaabbbbcbbk", "kcccccccccccccck", ".kkkkkkkkkkkkkk"], &[('k', 0x1E3424), ('a', 0x5C8A64), ('b', 0x44704E), ('c', 0x2E5038), ('y', 0xD8B060)]),
        BREDZON => image(&["", "...kkk....kkk", "..kaabk..kaabk", ".kaaabrkkraabbk", "kaakaabrrabbkbbk", "kaakaaabbbbbkbbk", "kwwkaafbbfbbkwwk", "kwwkaaabbbbbkwwk", ".kk.kaabbbbbk.kk", "....kafbbbfbk", "....kaabbbbbk", "....kaabbbbbk", "....kccccccck", ".....kkkkkkk"], &[('k', 0x1A2A4A), ('a', 0x5678B0), ('b', 0x3E5C94), ('c', 0x2A4270), ('r', 0xC4302C), ('w', 0xF8F4EA), ('f', 0xF4F0D8)]),
        SOULIERS_CLOUTES => image(&["", "..kkkk....kkkk", "..kaabk..kaabk", "..kwabk..kwabk", "..kawbk..kawbk", "..kwabk..kwabk", "..kaabk..kaabk", ".kaaabk.kaaabk", "kaaabbkkaaabbk", "kabbbbkkabbbbk", "kkkkkkkkkkkkkk", "gkgkgkggkgkgkg", "g.g.g..g.g.g"], &[('k', 0x2E1C10), ('a', 0x9A6A3C), ('b', 0x744A28), ('w', 0xE0D0B0), ('g', 0xA8B0B8)]),
        BONNET_NEZ_NOIR => image(&["", "......wwww", ".....wWWwwe", "....kwWwweek", "...kwWwwwweek", "..kwWwwwwwweek", "..kWwwkwwkwwek", ".kwWwkkwwkkweek", ".kwwwwwwwwwweek", ".kwwwwwwwwwweek", ".kKKKKKKKKKKKKk", ".kKkKkKkKkKkKKk", ".kKKKKKKKKKKKKk", "..kkkkkkkkkkkk"], &[('k', 0x2A2628), ('K', 0x4A4448), ('w', 0xF0E8D8), ('W', 0xFFFFFF), ('e', 0xC8BCA4)]),
        GANTS_GUIDE => image(&["", "...kk.kk", "..kaakaakk", "..kaakaakak", "..kabkabkakk", ".kkabkabkabk", "kaakabbabbabk", "kaabaabbbbbbk", ".kabbabbbbbbk", "..kbbbbbbbbk", "...kbbbbbbck", "...kbbbbbcck", "...krrrrrrrk", "...krwrwrwrk", "...kkkkkkkkk"], &[('k', 0x3A2414), ('a', 0xE0B47C), ('b', 0xC08E54), ('c', 0x946638), ('r', 0xB8362C), ('w', 0xF4EEDC)]),
        // Les transports et les jeux.
        CABLE => image(&["", ".....kkkkkk", "...kkglglgkk", "..kglkkkkkglk", ".kglk....kkglk", ".klgk.....klgk", "kglk.......kglk", "klgk.......klgk", "kglk.......kglk", ".klgk.....klgk", ".kglkk...kkglk", "..kglkkkkkglk", "...kkglglgkkgk", ".....kkkkkkkglk", "............klgk", ".............kk"], &[('k', 0x2E323A), ('g', 0x6E7680), ('l', 0xC0C8D0)]),
        BILLET_MONTAGNE => image(&["", "", "", "eeeeeeeeeeeeeeee", "ewwwwwwwwwwwwwwe", "ewrrrrrrwwwwkwwe", ".ewwwwwwwwwkkkw.", ".ewkkkkwwwkkwkkw", "ewwwwwwwwkkwwwkk", "ewkkkkkkwkwwwwke", "ewwwwwwwwwwwwwwe", "eeeeeeeeeeeeeeee"], &[('e', 0xB89058), ('w', 0xF4E4B8), ('r', 0xB8362C), ('k', 0x4C6A8E)]),
        COR_POSTILLON => image(&["", "....kkkkkkk", "..kkaabbbbckk", ".kaakkkkkkkbck", ".kakk.....kkbk", "kabk.......kbck", "kabk.......kbck", "kabk.......kbck", ".kabk.....kbck", ".kaabkkkkkbbckk", "..kkaabbbbckaabk", "ll..kkkkkkkaabbk", "kabbbbbbbbbbbbck", "kk.kkkkkkkkkbbck", "............kcck", ".............kk"], &[('k', 0x5E3E10), ('a', 0xFFE48C), ('b', 0xE0AC38), ('c', 0xA8782C), ('l', 0xE8ECF0)]),
        PALET => image(&["", "", "", "", "....kkkkkkkk", "..kkaaaaaaaakk", ".kaaabbbbbbbbbk", "kaabbbbbbbbbbbck", "kabbbbbbbbbbbbck", "kkbbbbbbbbbbcckk", "kdkkkkkkkkkkkkdk", ".kdddddddddddddk", "..kkkddddddkkk", ".....kkkkkk"], &[('k', 0x16181C), ('a', 0x7A828C), ('b', 0x4A505A), ('c', 0x343840), ('d', 0x262A30)]),
        PLANCHETTE => image(&["..kkkkkkkkkk", ".kaabbkbbkbbk", ".kabbbkbbkbbk", ".kabbbkbbkbbk", ".krrrrrrrrrrk", ".kwwwwwwwwwwk", ".kabbbkbbkbck", ".kabbbkbbkbck", ".kabbbkbbkbck", ".kabbbkbbkbck", ".kkkkkkkkkkkk", "......knck", "......knck", "......knck", "......knck", ".......kk"], &[('k', 0x4A2E16), ('a', 0xE8C890), ('b', 0xD0A868), ('c', 0xA87E46), ('n', 0xC09458), ('r', 0xB8362C), ('w', 0xF4EEDC)]),
        PIERRE_BERGER => image(&["", ".....kkkkkk", "...kkaaaabbkk", "..kaaaabbbbbbk", ".kaaabbbbbbbbck", ".kaabbdddbdbbck", "kaabbbdbbbdbbcck", "kabbbbddbbdbbcck", "kabbbbdbbbdbbcck", "kabbbbdddbdbbcck", ".kbbbbbbbbbbcck", ".kbbbbbbbbbccck", "..kcbbbbbccccck", "...kkccccccckk", ".....kkkkkkk"], &[('k', 0x3A3C40), ('a', 0xC8CAC4), ('b', 0xA4A6A2), ('c', 0x7C7E7C), ('d', 0x54565A)]),
        PIERRE_CURLING => image(&["", ".....rrrrrrr", "....rRRrrrrrr", "....rr.....rr", "....rr", "...kkkkkkkkkk", ".kkaaaabbbbbbkk", "kaaaabbbbbbbbbck", "kaabbbbbbbbbbcck", "krrrrrrrrrrrrrrk", "kabbbbbbbbbbbcck", "kbbbbbbbbbbbccck", ".kkbbbbbbccccck", "...kkkkkkkkkk"], &[('k', 0x34383E), ('a', 0xC4C8CC), ('b', 0x989EA4), ('c', 0x6C7278), ('r', 0xB8362C), ('R', 0xF07868)]),
        CARNET_SUISSE => image(&["", "..kkkkkkkkkkk", ".kaabbbbbbbbbk", ".kabbbbbbbbbbek", ".kabbbbwbbbbbek", ".kabbbwwwbbbbek", ".kabbwwbwwbbbek", ".kabwwbbbwwbbek", ".kawwbbbbbwwbek", ".kabbbbbbbbbbek", ".kabyyyyyyyybek", ".kabbbbbbbbbbek", ".kcccccccccccek", ".keeeeeeeeeeeek", "..kkkkkkkkkkkk"], &[('k', 0x2A1210), ('a', 0xD86454), ('b', 0xB03A30), ('c', 0x7E241E), ('e', 0xF4EEDC), ('w', 0xFFFFFF), ('y', 0xE8C04A)]),
        CHAUDRON_EMIGRANT => image(&["....kkkkkkkk", "...kk......kk", "..kk........kk", "..k..........k", ".kkkkkkkkkkkkkk", "kaabbbbbbbbbbbck", ".kkkkkkkkkkkkkk", ".kaaabbbbbbbbck", ".kaabbbvbbbbbck", ".kaabbvvbbbbcck", ".kabbbbbbvbbcck", ".kabbbbbbbbbcck", "..kbbbbbbbcccck", "...kkbbbccccck", ".....kkkkkkkk"], &[('k', 0x4A2410), ('a', 0xF4B078), ('b', 0xC87440), ('c', 0x904A24), ('v', 0x5CA088)]),
        MONTRE_TRAITE => image(&[".......kk", "......kyyk", "......kyyk", ".....kkkkkk", "...kkyyyyyykk", "..kyywwwwwwyok", ".kyywwwkwwwwyok", ".kywwwwkwwwwwok", ".kywrwwkwwwwwok", ".kywwwwkkkkwwok", ".kywwwwwwwwwwok", ".kyywwzwwwzwyok", "..kyywwzzzwyok", "...kkyooooookk", ".....kkkkkk"], &[('k', 0x5E3E10), ('y', 0xF4CC5C), ('o', 0xA8782C), ('w', 0xFBF6E6), ('r', 0xC4302C), ('z', 0x3E5CA8)]),
        _ => return None,
    })
}
