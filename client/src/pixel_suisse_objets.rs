//! Les textures de l'horlogerie et de la montagne de la Suisse (lots M6, M8, B11) : l'etabli d'horloger, l'horloge de
//! clocher, l'automate a figure, la borne ; les pieces, les montres, les outils de montagne. Comme celles des USA,
//! elles se dessinent a la demande (`pixel_usa::art` les demande ici d'abord).
//!
//! La palette : le laiton et l'acier bleui des ateliers, le noyer des etablis, le gres des clochers, le gris des
//! bornes. Peu de tons, la lumiere en haut a gauche.
use crate::pixel_usa::{image, trois, Gamme, N};
use crate::pixels::art;
use crate::pixels::natif::Art;
use shared::apport as ap;
use shared::blocks::Tile;

/// L'acier, le laiton, le blanc des cadrans, le rubis, la nuit et la lune, le noyer.
fn atelier() -> Gamme {
    vec![
        ('k', 0x2E323A),
        ('g', 0x6E7680),
        ('l', 0xB8C2CC),
        ('L', 0xEEF2F6),
        ('o', 0x7A4E18),
        ('y', 0xBE8C2A),
        ('Y', 0xF0C85A),
        ('w', 0xFFF0B0),
        ('e', 0xF6F2E6),
        ('E', 0xCFC8B4),
        ('r', 0xB81E36),
        ('R', 0xF0607A),
        ('z', 0x1E2E66),
        ('Z', 0x3E5CA8),
        ('m', 0xF4E8A0),
        ('b', 0x4A2E1A),
        ('n', 0x7A5434),
        ('c', 0xA87C50),
        ('v', 0x2E6A44),
        ('V', 0x4E9A60),
        ('s', 0x9C9488),
        ('S', 0xC8C0B2),
    ]
}

/// Un dessin de seize pixels pose sur un fond.
fn sur(fond: Art, rangs: &[&str]) -> Art {
    let v: Vec<String> = rangs.iter().map(|r| format!("{:.<16}", r.chars().take(16).collect::<String>())).chain(std::iter::repeat_n(".".repeat(16), 16 - rangs.len().min(16))).take(16).collect();
    fond.over(&art::sprite(&v, &atelier(), N))
}

fn noyer(graine: u32) -> Art {
    art::planks(&trois([0x4A2E1A, 0x6A4628, 0x86603A]), "abcd", N, graine)
}

fn gres(graine: u32) -> Art {
    art::stone(&vec![('d', 0x9A8A6E), ('a', 0xAA9A7C), ('b', 0xBAAA8A), ('c', 0xCABA9A)], N, graine)
}

fn granit(graine: u32) -> Art {
    art::stone(&vec![('d', 0x6A6C70), ('a', 0x7A7C80), ('b', 0x8A8C90), ('c', 0x9A9CA0)], N, graine)
}

/// Le dessin d'un bloc de la Suisse ; None si ce n'en est pas un.
pub(crate) fn bloc(b: u32, f: Tile) -> Option<Art> {
    let graine = 9100 + (b - ap::BLOCS) * 16 + f;
    Some(match (b, f) {
        // L'etabli : le dessus a son tapis vert et ses rouages, la face ses tiroirs a boutons de laiton et sa loupe.
        (ap::ETABLI_HORLOGER, 0) => sur(noyer(graine), &["", "", "..bbbbbbbbbbbb", "..bvvvvvvvvvvb", "..bvVvvvvyvvvb", "..bvvvvvyYyvvb", "..bvvlvvvyvvvb", "..bvvvvvvvvvvb", "..bvvvvvvvoovb", "..bvYvvvvvoovb", "..bvvvvvvvvvvb", "..bbbbbbbbbbbb"]),
        (ap::ETABLI_HORLOGER, 1) => sur(noyer(graine), &["", "", "bbbbbbbbbbbbbbbb", "", "", "", "..cccccccccccc", "..c..........c", "..c....YY....c", "..c..........c", "..cccccccccccc"]),
        (ap::ETABLI_HORLOGER, 2) => noyer(graine),
        (ap::ETABLI_HORLOGER, _) => sur(noyer(graine), &["...kkk", "..kLlLk", "..klLlk", "..kLlLk", "...kkk.bbbbbbbbb", "....g..b.......b", "....g..bnnnnnnnb", "...gg..bnnnYnnnb", "bbbbbbbbbbbbbbbb", "bcccccccccccccb", "bcnnnnYnnnnnncb", "bcccccccccccccb", "bcnnnnYnnnnnncb", "bcccccccccccccb", "bbbbbbbbbbbbbbbb"]),
        // L'horloge de clocher : du gres, et le grand cadran sur sa face.
        (ap::HORLOGE_CLOCHER, 3) => sur(gres(graine), &["", "....oooooooo", "...oYeeeeeeYo", "..oYeekeekeeYo", ".oYeeeeeeeeeeYo", ".oeeeeekeeeeeeo", ".okeeeekeeeekeo", ".oeeeeekeeeeeeo", ".oeeeeekkkkkeeo", ".okeeeeeeeeekeo", ".oeeeeeeeeeeeeo", ".oYeeeeeeeeeeYo", "..oYeekeekeeYo", "...oYeeeeeeYo", "....oooooooo"]),
        (ap::HORLOGE_CLOCHER, 0) => sur(gres(graine), &["", "", "", "", ".......yy", "......yYYy", ".....yYwwYy", ".....yYwwYy", "......yYYy", ".......yy"]),
        (ap::HORLOGE_CLOCHER, _) => sur(gres(graine), &["ssssssssssssssss", "S..............S", "S..............S", "", "", "", "", "", "", "", "", "", "", "S..............S", "S..............S", "ssssssssssssssss"]),
        // L'automate : une boite de noyer, et sur sa face un petit sonneur qui leve son marteau.
        (ap::AUTOMATE_FIGURE, 3) | (ap::AUTOMATE_FIGURE, 4) => {
            let geste = f == 4;
            let haut: &[&str] = if geste { &["", "..........yy", "..........yY", ".........y", "....ee...y", "...eeee.y", "...eRee.y"] } else { &["", "", "", "", "....ee", "...eeee", "...eRee"] };
            let bas: &[&str] = if geste {
                &["....ee..y", "...rrrrry", "..rrrrrr", "..rrrrrr", "...zzzz", "...z..z", "..bbbbbbbbbb", ".bnnnnnnnnnnb", ".bccccccccccb"]
            } else {
                &["....ee", "...rrrrr", "..rrrrrrr", "..rrrrrrry", "...zzzz.yy", "...z..z.yY", "..bbbbbbbbbb", ".bnnnnnnnnnnb", ".bccccccccccb"]
            };
            let rangs: Vec<&str> = haut.iter().chain(bas.iter()).copied().collect();
            sur(noyer(graine), &rangs)
        }
        (ap::AUTOMATE_FIGURE, 0) => sur(noyer(graine), &["", "", "", "....yyyyyyyy", "...yoooooooooy", "...yo......oy", "...yo..Y...oy", "...yo......oy", "...yoooooooooy", "....yyyyyyyy"]),
        (ap::AUTOMATE_FIGURE, _) => sur(noyer(graine), &["", "", "", "", "", "....kkkk", "...kgllgk", "...kl..lk", "...kgllgk", "....kkkk"]),
        // La borne : du granit, une croix gravee sur le dessus, un chiffre sur les cotes.
        (ap::BORNE, 0) => sur(granit(graine), &["", "", "", "", "", ".......ss", ".......ss", "....ssssssss", "....ssssssss", ".......ss", ".......ss"]),
        (ap::BORNE, _) => sur(granit(graine), &["", "", "", "....ssssssss", "....sSSSSSSs", "", "......sss", ".....s...s", ".........s", "........s", ".......s", "......s", ".....sssss", "", "....sSSSSSSs", "....ssssssss"]),
        // Le ratelier paravalanche (A13) : des poutres de melèze gris, en grille, et le fer des attaches.
        (ap::RATELIER, _) => image(&["..kk........kk..", ".kssk......kssk.", "sSSSSSSSSSSSSSSs", "ssssssssssssssss", ".kssk......kssk.", ".kssk......kssk.", "sSSSSSSSSSSSSSSs", "ssssssssssssssss", ".kssk......kssk.", ".kssk......kssk.", "sSSSSSSSSSSSSSSs", "ssssssssssssssss", ".kssk......kssk.", ".kssk......kssk.", ".kgsk......kgsk.", ".kssk......kssk."], &[('k', 0x3A3630), ('s', 0x7A6E5E), ('S', 0xA49884), ('g', 0x6E7680)]),
        _ => return None,
    })
}

/// Le dessin d'un objet de la Suisse ; None si ce n'en est pas un.
pub(crate) fn objet(id: u32) -> Option<Art> {
    let pal = atelier();
    let i = |rangs: &[&str]| image(rangs, &pal);
    Some(match id {
        ap::RESSORT => i(&["", "....kkkkkkk", "...kllllllgk", "..klgkkkkkglk", "..klk.....klk", "..klk.kkk.klk", "..klk.klgkklk", "..klk.kgk.klk", "..klk.....glk", "..klgkkkkkglk", "...kgllllllk", "....kkkkkkkk"]),
        ap::ROUAGE => i(&["......yy", "...yy.yY.yy", "...yYyyyyYy", "....yoooooy", "..yyoo..ooyyy", "..yYo....oYY", "...yo.oo.oy", "..yYo....oYY", "..yyoo..ooyy", "....yoooooy", "...yYyyyyYy", "...yy.yY.yy", "......yy"]),
        ap::ECHAPPEMENT => i(&["", ".......k", "......klk", ".....klLlk", "....kl.k.lk", "...kl..k..lk", "..rl...k...lr", "..R....k....R", ".......k", "......kgk", ".....kllgk", "......kgk", ".......k"]),
        ap::CADRAN => i(&["", "....EEEEEE", "...EeeeeeeE", "..EeekeekeeE", "..EeeeeeeeeE", ".EekeeekeeekE", ".EeeeeekeeeeE", ".EeeeeekkkeeE", ".EekeeeeeeekE", "..EeeeeeeeeE", "..EeekeekeeE", "...EeeeeeeE", "....EEEEEE"]),
        ap::BOITIER => i(&["......yy", ".....yYYy", "....oyyyyo", "...oYwwwwYo", "..oYw....wYo", "..oy......yo", "..oy......yo", "..oy......yo", "..oy......yo", "..oYw....wYo", "...oYyyyyYo", "....oooooo"]),
        ap::VERRE_CRISTAL => i(&["", "", "....llllll", "...lLLLeeel", "..lLLeeeeeel", "..lLeeeeeeel", "..leeeeeeeel", "..leeeeeeegl", "..leeeeeeggl", "...leeeeggl", "....llllll"]),
        ap::MOUVEMENT => i(&["", "...yy..kk", "..yYYykllk", "..yooykllk.yy", "...yy..kk.yYYy", ".kkkkkkkkkyooy", ".klllllllkkyy", ".klyyklYlk", ".klyoklrlk..kk", ".kllllllllkkllk", ".kkkkkkkkk.kllk", "...........kk"]),
        ap::MONTRE_POCHE => i(&[".......yy", "......y..y", "......yYYy", ".....oyyyyo", "...oYeeeeeYo", "..oYeekeekeYo", "..yeeeekeeeey", "..yekeekkkeey", "..yeeeeeeeeey", "..oYeekeekeYo", "...oYeeeeeYo", ".....ooooo"]),
        ap::MONTRE_LUNE => i(&[".......yy", "......y..y", "......yYYy", ".....oyyyyo", "...oYzzzzzYo", "..oYezZmZzeYo", "..yeezzzzeeey", "..yekeekkkeey", "..yeeeekeeeey", "..oYeeeeeeYo", "...oYeeeeeYo", ".....ooooo"]),
        ap::MONTRE_REPETITION => i(&[".......ll", "......l..l", "......lLLl", ".....glllllgk", "...gLeeeeeLgk", "..gLeekeekeLg", "..leeeekeeeel", "..lekeekkkeel", "..leeeeeeeeel", "..gLeekeekeLg", "...gLeeeeeLg", ".....ggggg"]),
        ap::PIOLET => i(&["..kkkkkkkkk", ".kLlllllllgk", "..kk..kgk.kk", "......kgk", "......nbn", "......nbn", "......nbn", "......nbn", "......nbn", "......nbn", "......nbn", "......kgk", ".......k"]),
        ap::CRAMPONS => i(&["", "", "...nnnnnnnnn", "..nccccccccn", "..nbbbbbbbbn", "..kgggggggggk", "..klllllllllk", "..kgkgkgkgkgk", "..l.l.l.l.l.l", "..g.g.g.g.g.g"]),
        ap::CORDE => i(&["", "....rrrrrr", "...rRRRRRRr", "..rRrrrrrrRr", "..rR.rRRr.Rr", "..rR.r..r.Rr", "..rR.rRRr.Rr", "..rRrrrrrrRr", "...rRRRRRRr", "....rrrrrr.r", "...........Rr", "............r"]),
        ap::PITON => i(&["", "....kkkkk", "...kLlllgk", "...kl...gk", "...kl...gk", "...kggggk", ".....klk", ".....klk", "....kklkk", ".....klk", ".....klgk", ".....kggk", ".....kgk", "......k"]),
        // Les raquettes (M9) : un cadre de frene courbe, un treillis de corde, la bride de cuir.
        ap::RAQUETTES => i(&["", ".....nnnn", "....nEEEEn", "...nEnEnEEn", "...nnEnEnEn", "...nEbbbbEn", "...nEbnnbEn", "...nnEnEnEn", "...nEnEnEEn", "....nEEEEn", ".....nnnn", "......nn", ".......n"]),
        // Les skis : deux lattes de frene, releves au bout, et les fixations.
        ap::SKIS => i(&["...cc......cc", "..cn......cn", "..cn......cn", "..cn......cn", "..cn......cn", "..cn......cn", ".kgk.....kgk", ".kgk.....kgk", "..cn......cn", "..cn......cn", "..cn......cn", "..cn......cn", "..cn......cn", "..cn......cn", "..bb......bb"]),
        // La luge : le plateau de lattes, les patins releves et la corde.
        ap::LUGE => i(&["", "", "", "...........E", "..........E", "..cccccccccE", "..nnnnnnnnnc", "..cccccccccc", "..b..b..b..bn", "..b..b..b...bn", ".kggggggggggggk", "..kkkkkkkkkkkk"]),
        ap::COR_DES_ALPES => i(&["..............yy", ".............nyn", "............nn", "...........nb", "..........nb", ".........nb", "........nb", ".......nb", ".....nnnb", "...nnccnb", "..ncccnnb", "..ncbcnb", "...nnnb"]),
        _ => return None,
    })
}
