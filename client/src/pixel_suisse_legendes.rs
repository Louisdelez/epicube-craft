//! Les textures de la cinquieme etape de la Suisse, « Legendes et liens » : les blocs et les objets que l'on fait avec
//! le Japon et l'Amerique, et les cinq objets d'or. Comme les autres, elles se dessinent a la demande.
//!
//! La palette : la laque rouge et l'or, le papier creme et le noir des decoupages, l'acier bleui, le cuivre du dragon.
//! Peu de tons, la lumiere en haut a gauche.
use crate::pixel_suisse_gens::{epais, tablette};
use crate::pixel_usa::{image, trois, Gamme, N};
use crate::pixels::art::{self, noise, rnd};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

/// Les seize paravents : la moitie gauche d'un papier decoupe, que l'on deplie. `#` est le papier noir, `r` le rouge,
/// `b` l'eau, `v` le vert, `y` l'or.
const PARAVENTS: [[&str; 14]; 16] = [
    // Un sapin et ses oiseaux.
    ["", "......#", "..#...#", ".###.##", "......#", "....###", ".#...##", "###.###", "....###", "..#####", "......#", ".#.####", "###...#", "#######"],
    // La cime, et le soleil derriere.
    ["", ".....rr", "....rrr", "....rrr", "......#", ".....##", "....##.", "...##.#", "..##.##", ".##.###", "##.####", "#######", ".#.#.#.", "#######"],
    // La montee a l'alpage : les vaches.
    ["", "", ".......", "#..#...", "####...", ".#####.", "..#.#..", "..#.#..", "#######", "...#..#", "...####", "#...###", "##..#.#", "#######"],
    // Deux grues.
    ["....rr.", "...rrr.", "....r..", "..##...", ".#..#..", "....#..", "...##..", ".####..", "######.", ".####..", "...#...", "...#...", "..##...", "bbbbbbb"],
    // Un chalet sous son grand toit.
    ["", "......#", "....###", "..#####", "#######", "..#.#.#", "..#####", "..#.#.#", "..#####", ".######", "..#.#..", ".v#.#v.", "vv#.#vv", "#######"],
    // La vague.
    ["", "...bbb.", "..b..bb", ".b.b..b", ".bb.b..", "b..b.b.", "bb..b.b", "b.b..bb", "bb.b..b", "bbb.b..", "b.bb.b.", "bbbb.bb", "bbbbbbb", "bbbbbbb"],
    // Un coeur, et des fleurs.
    ["", "...rrr.", "..rrrrr", "..rrrrr", "..rrrrr", "#..rrrr", "##..rrr", ".##..rr", "v.#...r", "vv##...", ".v.##.#", "..v.###", ".vvv.##", "vvvvvv#"],
    // Des bambous et la lune.
    ["#....yy", "#.#.yyy", "##..yyy", "#....yy", "##.....", "#.##...", "#...#..", "##..##.", "#...#..", "#.#.#.#", "##..##.", "#...#..", "#..##..", "#######"],
    // Un torii dans la neige.
    ["", "#######", ".######", "...#...", "...####", "...####", "...#...", "...#...", "...#...", "...#...", "...#...", "..###..", ".......", "#######"],
    // Un lac, une voile.
    ["", "......#", ".....##", "....###", "...####", "..#####", "......#", ".######", "..#####", "bbbbbbb", ".b.b.b.", "bbbbbbb", "b.b.b.b", "bbbbbbb"],
    // Deux dahus sur leur pente.
    ["", "", ".#.....", "..#....", ".##....", "####...", ".#####.", "..####.", "..#..#.", "..#..#.", "###..#.", "#######", "#######", "#######"],
    // L'edelweiss.
    ["", "......#", "....#.#", ".#..###", "..#####", "...###y", ".####yy", "####yyy", ".####yy", "...###y", "..#####", ".#..#v.", "...vv.v", "..vvvvv"],
    // Un train sur son viaduc.
    ["", "", "....#..", "...#...", ".##.###", "#######", "#######", ".#..#..", "#######", ".##.##.", ".#...#.", ".#...#.", ".#...#.", ".#...#."],
    // Des carpes.
    ["", "..rr...", ".rrrr..", "rr.rrr.", ".rrrrr.", "..rrrr#", "...rr##", "..r.rr#", ".rr....", "b......", ".bb..b.", "bb.bb.b", ".bb.bb.", "bbbbbbb"],
    // Un pin tordu.
    ["", "..###..", ".#####.", "..#.###", "....#..", "...##.#", "..##.##", ".##...#", ".#.....", ".##....", "..##...", "...##..", "..####.", "#######"],
    // La fete : des lampions.
    ["#######", ".#...#.", ".r...y.", "rrr.yyy", "rrr.yyy", "rrr.yyy", ".r...y.", ".#...#.", "", "...#..#", "..###.#", "...#.##", "..#.#.#", "#######"],
];

fn paravent(k: usize) -> Art {
    let l: Vec<String> = std::iter::once(String::new())
        .chain(PARAVENTS[k].iter().map(|r| {
            let g = format!("{r:.<7}");
            format!(".{g}{}", g.chars().rev().collect::<String>())
        }))
        .collect();
    let vues: Vec<&str> = l.iter().map(String::as_str).collect();
    papier(41 + k as u32).over(&image(&vues, &[('#', 0x26222A), ('r', 0xC83C34), ('b', 0x3A6AA8), ('v', 0x4E8248), ('y', 0xE4AC3C)]))
}

/// Un papier creme, ses fibres.
fn papier(graine: u32) -> Art {
    shape(N, graine, false, move |x, y| {
        let n = rnd(x as i32 / 3, y as i32, graine);
        pxh(if n > 0.93 { 0xE4D8B8 } else if n > 0.5 { 0xF6EED8 } else { 0xF2E8CE }, G::Flat, 0.2, 0.0)
    })
}

/// Le vitrail des heures : le meme paysage, la meme cime ; seul le ciel dit l'heure.
fn vitrail(k: usize) -> Art {
    // Le haut du ciel, le bas du ciel, l'astre, l'eau.
    const CIELS: [[u32; 4]; 8] = [
        [0x8CB8E4, 0xFFC890, 0xFFE8A0, 0x7CA8C8],
        [0x5CA4EC, 0xA8D8F4, 0xFFF4B0, 0x4C98C8],
        [0x3C90E8, 0x7CC4F4, 0xFFF8D0, 0x3C9CD0],
        [0x5C8CD0, 0xF8C060, 0xFFD060, 0x5C90B0],
        [0x54468C, 0xF07848, 0xFF9848, 0x7C5478],
        [0x24285C, 0x4C4888, 0xF0F0D0, 0x2C3868],
        [0x141840, 0x2A3068, 0xF8F8E0, 0x1C2850],
        [0x2C3870, 0xA86C98, 0xF4E8C0, 0x46548C],
    ];
    let c = CIELS[k];
    shape(N, 18200 + k as u32, false, move |x, y| {
        let (x, y) = (x.floor(), y.floor());
        let crete = 13.0 + (x - 18.0).abs() * 0.8;
        // L'astre monte, passe, et redescend d'une teinte a l'autre.
        let a = (k % 5) as f32;
        let (ax, ay) = (6.0 + a * 5.0, 9.0 - (a - 2.0).abs().mul_add(-1.0, 2.0) * 1.8);
        let d = (x - ax).hypot(y - ay);
        let bord = x < 1.0 || x > 30.0 || y < 1.0 || y > 30.0;
        let plomb = bord || (y - crete).abs() < 0.9 && y < 24.0 || y == 24.0 || (d - 4.0).abs() < 0.5 && y < crete || (x == 9.0 || x == 22.0) && y > 24.0 || (x == 15.0 && y < ay - 4.0 && y < crete);
        let t = if plomb { 0x26242E }
            else if y < crete { if d < 4.0 { c[2] } else if y < 8.0 { c[0] } else { c[1] } }
            else if y < 24.0 { if y < crete + 4.0 + (x as i32 / 3 % 2) as f32 * 2.0 { 0xF4F8FC } else { 0x54688E } }
            else if (x * 2.0 + y * 3.0).rem_euclid(11.0) < 2.0 { c[2] } else { c[3] };
        pxh(t, G::Flat, if plomb { 0.9 } else { 0.4 }, 0.4)
    })
}

/// La grande horloge : le cadran d'email, ses aiguilles ; en marche, ses rouages brillent.
fn horloge(marche: bool) -> Art {
    shape(N, 18300 + marche as u32, false, move |x, y| {
        let (u, v) = (x - 15.5, y - 15.5);
        let (d, a) = (u.hypot(v), v.atan2(u));
        let heure = (a / std::f32::consts::TAU * 12.0 + 12.0).rem_euclid(1.0);
        let index = d > 10.5 && d < 13.0 && (heure < 0.12 || heure > 0.88);
        // Arretee, il est huit heures vingt ; en marche, dix heures dix.
        let bras = |cx: f32, cy: f32, l: f32| {
            let t = (u * cx + v * cy).clamp(0.0, l);
            (u - cx * t).hypot(v - cy * t) < 0.9
        };
        let aig = if marche { bras(-0.87, -0.5, 6.5) || bras(0.87, -0.5, 9.0) } else { bras(-0.87, 0.5, 6.5) || bras(0.87, 0.5, 9.0) };
        let (c, g, s) = if d > 14.8 { (if marche { 0x7A5434 } else { 0x54402E }, G::Wood, 0.0) }
            else if d > 13.2 { (if marche { if u + v < 0.0 { 0xF6D478 } else { 0xC8942E } } else { 0x7C6434 }, G::Metal, 0.8) }
            else if aig || d < 1.6 { (0x1E2438, G::Flat, 0.3) }
            else if index { (0x2E3A5E, G::Flat, 0.2) }
            else if marche && (d - 5.0).abs() < 1.6 && (a * 5.0).sin() > 0.2 { (0xE8BC58, G::Metal, 0.8) }
            else if !marche && rnd(x as i32 / 2, y as i32 / 2, 77) > 0.86 { (0xB4AC96, G::Flat, 0.0) }
            else { (if marche { 0xFAF6E8 } else { 0xD4CCB6 }, G::Flat, 0.3) };
        pxh(c, g, 0.5, s)
    })
}

pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    if !(TABLE_CAQUELON..=GRANDE_HORLOGE).contains(&b) {
        return None;
    }
    let graine = 18000 + (b - TABLE_CAQUELON) * 32 + f;
    Some(match (b, f) {
        // Une natte de tatami, son galon vert.
        (TABLE_CAQUELON, 0) => shape(N, graine, false, |x, y| {
            let (x, y) = (x.floor(), y.floor());
            let galon = x < 3.0 || x > 28.0;
            pxh(if galon { if (y / 2.0) as i32 % 2 == 0 { 0x3E6A4A } else { 0x4C7E58 } } else if y as i32 % 2 == 0 { if x as i32 % 8 == 7 { 0xB4AC68 } else { 0xD0C884 } } else { 0xC2B974 }, G::Flat, 0.4, 0.1)
        }),
        (TABLE_CAQUELON, _) => epais([0xF4D884, 0xFAE49C, 0xFFFBE4], graine),
        (PARAVENT, k) => paravent(k as usize & 15),
        // L'edelweiss du jardin, et le dome de verre.
        (JARDIN_POCHE, 0) => image(&["", "......w..w", "....w.wwww.w", ".....wwyyww", "....wwyYYyww", ".....wwyyww", "....w.wwww.w", "......wvvw", ".......vV", "...v...vV..v", "...Vv..vV.vV", "....Vv.vVvV", "..v..VvvVV..v", "..Vv..vvV..vV", "...VvvvvVvvV", "....VVvvvVV"], &[('w', 0xF6F8F0), ('y', 0xE8C850), ('Y', 0xFFE890), ('v', 0x9CB884), ('V', 0x6C9058)]),
        (JARDIN_POCHE, _) => shape(N, graine, true, |x, y| {
            let bord = x.min(31.0 - x).min(y).min(31.0 - y);
            let reflet = (6.0..8.0).contains(&(x + y).rem_euclid(32.0));
            (bord < 1.5 || reflet).then(|| pxh(if bord < 1.5 { 0xC8E0E8 } else { 0xFFFFFF }, G::Flat, 0.5, 0.9)).flatten()
        }),
        // Le plateau du planetaire : les douze heures et leurs anneaux ; puis le soleil.
        (PLANETAIRE, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 15.5);
            let (d, a) = (u.hypot(v), v.atan2(u));
            let trait_ = (a / std::f32::consts::TAU * 12.0 + 12.0).rem_euclid(1.0) < 0.14;
            let etoile = rnd(x as i32, y as i32, 5) > 0.95;
            pxh(if d > 14.5 { 0x5C4020 } else if (d - 13.5).abs() < 1.0 || (d - 8.0).abs() < 0.6 { 0xE8BC58 } else if d > 9.0 && trait_ { 0xF6DC94 } else if etoile { 0xF0F4FF } else { 0x20305E }, if d > 12.0 { G::Metal } else { G::Flat }, 0.5, 0.6)
        }),
        (PLANETAIRE, _) => shape(N, graine, false, move |x, y| {
            let n = noise(x / 32.0, y / 32.0, 5, graine);
            pxh(if n > 0.62 { 0xFFF6C4 } else if n > 0.4 { 0xFFD860 } else { 0xF4A832 }, G::Flat, 0.3, 0.4)
        }),
        // Le casier : neuf cases, des lettres dedans.
        (POSTE_MONDES, 0) => image(&["nnnnnnnnnnnnnnnn", "ncccccccccccccCn", "nckkkCkkkCkkkkCn", "nckwwCkkkCkrrkCn", "ncwwwCkkkCkrrrCn", "ncCCCCCCCCCCCCCn", "nckkkCkkkCkkkkCn", "nckkkCbbkCkkkkCn", "nckkkCbbbCkwwkCn", "ncCCCCCCCCCCCCCn", "nckkkCkkkCkkkkCn", "ncyykCkkkCkkkkCn", "ncyyyCkwwCkkvvCn", "ncCCCCCCCCCCCCCn", "nnnnnnnnnnnnnnnn"], &[('n', 0x5A3A22), ('c', 0xD0A06A), ('C', 0xA87848), ('k', 0x2C2022), ('w', 0xF6F0DC), ('r', 0xC44438), ('b', 0x4C74B0), ('y', 0xE8C45C), ('v', 0x5C945C)]),
        // Le cor de la poste, sur sa plaque.
        (POSTE_MONDES, _) => image(&["bbbbbbbbbbbbbbbb", "bBBBBBBBBBBBBBBb", "bBBBBBBBBBBBBBBb", "bBBBByyyyyBBBBBb", "bBBByoBBBoyBBBBb", "bBBByBBBBByBBBBb", "bBBByBBBBByBByYb", "bBBByoBBBoyyyYYb", "byBBByyyyyoooyYb", "byyyyyyooBBBByYb", "bBBBrrBBBBBBBBBb", "bBBrBBrBBBBBBBBb", "bBBBrrBBBBBBBBBb", "bBBBBBBBBBBBBBBb", "bbbbbbbbbbbbbbbb", "bbbbbbbbbbbbbbbb"], &[('b', 0x1E3260), ('B', 0x30508C), ('y', 0xE8BC50), ('Y', 0xFFE898), ('o', 0xA87828), ('r', 0xC83C3C)]),
        (VITRAIL_HEURES, k) => vitrail(k as usize & 7),
        // Deux plats du banquet : un roti, une salade de couleurs.
        (BANQUET, 0) => shape(N, graine, true, move |x, y| {
            let n = noise(x / 32.0, y / 32.0, 5, graine);
            pxh(if (x + y).rem_euclid(10.0) < 1.5 { 0x7A3A1E } else if n > 0.55 { 0xD88C4C } else { 0xB86434 }, G::Flat, 0.5, 0.5)
        }),
        (BANQUET, _) => shape(N, graine, true, move |x, y| {
            let n = rnd(x as i32 / 4, y as i32 / 4, graine);
            pxh(if n > 0.85 { 0xE84C3C } else if n > 0.7 { 0xF8E4A0 } else if n > 0.35 { 0x74B04C } else { 0x4C8838 }, G::Flat, 0.5, 0.2)
        }),
        (GRANDE_HORLOGE, f) => horloge(f == 1),
        _ => art::planks(&trois([0x7A5434, 0x94683E, 0xAC8050]), "abcd", N, graine),
    })
}

pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    let laque: Gamme = vec![('k', 0x22181C), ('r', 0x8E1E24), ('R', 0xC83434), ('q', 0xEC6858), ('y', 0xE8B848), ('Y', 0xFFE898), ('o', 0x9A6C20)];
    Some(match id {
        // L'arbalete : l'arc d'acier en travers, le fut de noyer, le carreau pret.
        ARBALETE_TELL => image(&["..........kkkkk", ".......kkkglLLk", ".....kkgglkkkLk", "....kggkkk.klLk", "...kgkkw..kwlgk", "...kgk.w.kwYkgk", "..kgk..wkwykkgk", "..kgk..kwyk.kgk", "..kgk.kynk..kgk", "..kgkknnwwwkgk", "..kkynnk...kgk", "...kncnk..kgk", "..kncckkkkgk", ".knccknkggk", "kncckk.kkk", "kkkk"], &[('k', 0x241E22), ('g', 0x7C8896), ('l', 0xAAB6C4), ('L', 0xE4ECF4), ('w', 0xF0E8D0), ('y', 0xE8B848), ('Y', 0xFFE898), ('n', 0x94602E), ('c', 0x6A4020)]),
        ESCARBOUCLE => image(&["", ".....kkkkkk", "....krrRRqqk", "...krRRqqwwqk", "..krRRqqwwwRrk", ".krRRRqqqwRRrdk", ".kRRRRRqqRRRrdk", ".krRRrRRRRrRrdk", ".kdrRRrRRrRrddk", "..kdrRRrrRrddk", "...kdrRRRrddk", "....kdrRrddk", ".....kdrrdk", "......kddk", ".......kk"], &[('k', 0x3A0A16), ('d', 0x7A1024), ('r', 0xB81C30), ('R', 0xEC3440), ('q', 0xFF8070), ('w', 0xFFF0E0)]),
        // La pierre du dragon : un oeuf de pierre a taches rouges, tiede dedans.
        PIERRE_DRAGON => image(&["", "......kkkk", "....kkaabbkk", "...kaaabbrrbk", "..kaarrbbbrrbk", "..kabrrrbbbbbk", ".kaabbrbbyybbck", ".kabbbbbyYYybck", ".kabrrbbyYYybck", ".kabrrrbbyybbck", ".kbbbrbbbbbrcck", "..kbbbbbrrbbck", "..kcbbbbrrbcck", "...kccbbbbcck", "....kkcccckk", "......kkkk"], &[('k', 0x2A2024), ('a', 0xB8A8A0), ('b', 0x8C7C7C), ('c', 0x5C5058), ('r', 0xB43428), ('y', 0xF08C30), ('Y', 0xFFE090)]),
        CORNE_ROLLIBOCK => image(&["", "....kkkkk", "..kkaabbckk", ".kaakkkkkbck", ".kak....kkbk", "kabk......kck", "kabk.kkk..kbk", "kbbk.kbbk.kbk", "kabbk.kbk.kck", ".kabbkkk.kbck", ".kkabbbbbbck.ww", "..kkaabbbck.wWw", "...wkkkkkk.wWWw", "..wWw..ww..wWw", "...w..wWWw..w", ".......ww"], &[('k', 0x26222A), ('a', 0x9A8C88), ('b', 0x6C6064), ('c', 0x484048), ('w', 0x90C8E8), ('W', 0xE8F8FF)]),
        CLEF_HORLOGER => image(&["", "...kkk..kkk", "..kYykkkkYyk", ".kYykykkYykyk", ".kyk.kyyk.kyk", ".kyk.kyyk.kok", ".kyykyookyyok", "..kookkkkook", "...kkkyykkk", ".....kYyk", ".....kYok", ".....kYyk", "....kkYokk", "....kYyyok", "....kyooRk", ".....kkkkk"], &[('k', 0x3A2810), ('Y', 0xFFEAA0), ('y', 0xE8B848), ('o', 0xA87424), ('R', 0xE83C54)]),
        SERVANTE_THE => image(&[".....kkkk", "....khhhhk", "....khhhhk", "....kppppk", "....kphphk", ".....kppk", "....kbwwbk", "...kbbwwbbkkk", "..kbbrrrrbprrk", "..kbbrrrrbprrk", "...kbbbbbbkkk", "...kbfbbbbk", "...kbbbfbbk", "..kbbbbbbbbk", "..kbbfbbbfbk", "..kkkkkkkkkk"], &[('k', 0x201C28), ('h', 0x34303C), ('p', 0xFAEEDC), ('b', 0x44609C), ('w', 0xFFFFFF), ('r', 0xC03C38), ('f', 0xF0B0C0)]),
        SKIS_LAQUES => image(&["...RR......RR", "..Rq......Rq", "..Rq......Rq", "..Ry......Ry", "..RY......RY", "..Ry......Ry", ".kkkk....kkkk", ".kkkk....kkkk", "..Rq......Rq", "..Ry......Ry", "..RY......RY", "..Ry......Ry", "..Rq......Rq", "..Rr......Rr", "..rr......rr"], &laque),
        CHOCOLAT_THE => tablette([0xB4CC78, 0x86A44C, 0x4C6428], [0xF2E8CE, 0xC83C34]),
        BOB => image(&["", "", "", "", "............kk", "..........kkRk", ".kk.kk.kk.kRqk", "kRkkRkkRkkkRqqk", "kRRRRRRRRRRRRqqk", "kwwwwwwwwwwwwwRk", "krrrrrrrrrrrrrk", ".kkkkkkkkkkkkk", "..k.k......k.k.l", ".llllll..llllll", "..gggg....gggg"], &[('k', 0x2A1A1E), ('r', 0x8E2428), ('R', 0xC83C38), ('q', 0xF07C68), ('w', 0xF6EEDC), ('l', 0xD0DAE4), ('g', 0x8894A4)]),
        GRANDE_CABINE => image(&["gggggggggggggggg", "....kkkkkkkk", "......kggk", "......kggk", "..kkkkkkkkkkkk", ".kwwwwwwwwwwwwk", ".kRRRRRRRRRRRRk", ".kRvVvRvVvRvVRk", ".kRvvvRvvvRvvRk", ".kRvvvRvvvRvvRk", ".kwwwwwwwwwwwwk", ".kRRRRRRRRRRRRk", ".kRRRRRRRRRRRrk", ".krrrrrrrrrrrrk", "..kkkkkkkkkkkk"], &[('g', 0x7C8494), ('k', 0x2A2228), ('w', 0xF6EEDC), ('R', 0xC83C38), ('r', 0x8E2428), ('v', 0x90BCD8), ('V', 0xDCF0FA)]),
        PONT_SUSPENDU => image(&["", "c..............c", "cc............cc", "c.cc........cc.c", "c...cccccccc...c", "c..c..c..c..c..c", "nnknnknnknnknnkn", "NNkNNkNNkNNkNNkN", "nnknnknnknnknnkn", "c..c..c..c..c..c", "c...cccccccc...c", "c.cc........cc.c", "cc............cc", "c..............c"], &[('c', 0xC8AC74), ('n', 0x94602E), ('N', 0xBC8448), ('k', 0x4A2E1A)]),
        // L'accordeon ouvert : le soufflet rouge, les touches d'un cote, les boutons de l'autre.
        ACCORDEON => image(&["", "", ".kkk........kkk", "kWnkkkkkkkkkknnk", "kWnkRrRrRrRrknyk", "kknkRrRrRrRrknnk", "kWnkRrRrRrRrknyk", "kWnkRrRrRrRrknnk", "kknkRrRrRrRrknyk", "kWnkRrRrRrRrknnk", "kWnkRrRrRrRrknyk", "kknkRrRrRrRrknnk", "kWnkkkkkkkkkknnk", ".kkk........kkk"], &[('k', 0x241A1C), ('W', 0xF6F2E6), ('n', 0x7A4A2C), ('R', 0xD84840), ('r', 0x8E2428), ('y', 0xF0C858)]),
        TABLETTE_PACANES => tablette([0xD8A06C, 0x965E38, 0x5A3218], [0x3E6E8C, 0xE8C45C]),
        // La tasse, la creme, la feuille d'erable.
        CHOCOLAT_ERABLE => image(&["....s....s", ".....s....s", "....s....s", "", "..kkkkkkkkkk", ".kwwWWwwbbbbk", ".kbwwwbbrbbbkkk", ".kerrerrrreek.kk", ".keerrrrreeek.kk", ".keeerrreeeekkk", ".keerrerreeek", ".keeeereeeeek", "..keeeeeeeek", "...kkkkkkkk"], &[('s', 0xD8D4D0), ('k', 0x3A2418), ('w', 0xF4E8D4), ('W', 0xFFFFFF), ('b', 0x7A4628), ('e', 0xF2EAD6), ('r', 0xD8542C)]),
        EXPRESS_CIMES => image(&["", "..kkkkkk", "..kwwwwk...kk", "..kvvkvk..kyyk", "..kvvkvk...kk", "..kRkkRk.y.kk", "..kRRRRkkykkkk", "..kwwwRRyRRyRRk", "..kRRRRRyRRyRRkk", "..kRRRRRyRRyRRyk", "..krrrrrrrrrrrk", ".kkkkkkkkkkkkkkk", "..kggk.kyyk.kggk", "..kggk.kyyk.kggk", "...kk...kk...kk"], &[('k', 0x262228), ('w', 0xF6EEDC), ('v', 0x90BCD8), ('R', 0xC83C38), ('r', 0x8E2428), ('y', 0xE8B848), ('g', 0x8C94A4)]),
        // Trois fusees liees d'un ruban, une couleur par pays.
        BOUQUET_FINAL => image(&["...r..........v", "..rrr...b....vvv", "..rwr..bbb..vyv", "..rwr..bwb..vyv", "..rrr..bwb..vyv", "...rwr.bwb.vyv", "...rwr.bbb.vvv", "....rr.bwb.vv", ".....yyyyyy", "....yYYYYYYy", ".....yyyyyy", "......n.nn", ".....n..n.n", ".....n..n..n", "....n...n...n"], &[('r', 0xC83434), ('w', 0xF8F4EC), ('b', 0x3A5EA8), ('v', 0x4E8A4C), ('y', 0xE8B848), ('Y', 0xFFE898), ('n', 0xB08850)]),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    /// Chaque teinte du vitrail, chaque paravent est different des autres ; tous les objets de l'etape ont leur dessin.
    #[test]
    fn tout_est_dessine() {
        use shared::apport as ap;
        for (b, n) in [(ap::PARAVENT, 16), (ap::VITRAIL_HEURES, 8), (ap::GRANDE_HORLOGE, 2)] {
            let vues: std::collections::HashSet<Vec<u8>> = (0..n).map(|f| super::bloc(b, f).unwrap().rgba()).collect();
            assert_eq!(vues.len(), n as usize);
        }
        for id in ap::ARBALETE_TELL..=ap::BOUQUET_FINAL {
            assert!(super::objet(id).is_some(), "{}", shared::items::name(id));
        }
    }
}
