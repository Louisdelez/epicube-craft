//! Les textures de la Suisse, etape 3 (lots A7 et A10) : la glace bleue des glaciers, le pont de neige, les fleurs des
//! etages et le palmier du Tessin. Du pixel net, peu de tons par dessin, comme le reste du pays (`pixel_suisse_terre`).
use crate::pixel_usa::{image, plante};
use crate::pixels::natif::Art;
use shared::apport as ap;
use shared::blocks::Tile;

/// Le dessin d'un bloc de l'etape 3 ; None s'il n'est pas d'ici.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    let vert = [('t', 0x4C7A32), ('u', 0x6A9C44), ('v', 0x8ABC5C)];
    let avec = |plus: &[(char, u32)]| -> Vec<(char, u32)> { vert.iter().chain(plus).copied().collect() };
    Some(match b {
        // La glace bleue : un bleu franc, des stries claires en biais, quelques bulles sombres.
        GLACE_GLACIER => image(
            &[
                "bbabbbccbbbabbbb",
                "babbbccbbbbbabbb",
                "bbbbccbbbabbbbab",
                "bbbccbbbbbbbbbbb",
                "bbccbbbabbbbdbbb",
                "bccbbbbbbbbddbbb",
                "ccbbbabbbbddbbab",
                "cbbbbbbbbddbbbbb",
                "bbbabbbbddbbbbbb",
                "bbbbbbbddbbbabbc",
                "babbbbddbbbbbbcc",
                "bbbbbddbbbbbbccb",
                "bbabddbbbabbccbb",
                "bbbddbbbbbbccbbb",
                "bbddbbbabbccbbab",
                "bddbbbbbbccbbbbb",
            ],
            &[('a', 0x5A8AD2), ('b', 0x7CAEEC), ('c', 0xAAD2FA), ('d', 0x6A9DE2)],
        ),
        // Le pont de neige : de la neige, mais une fissure grise la traverse et elle s'affaisse au milieu.
        PONT_NEIGE => image(
            &[
                "aaaabaaaaaaabaaa",
                "aaaaaaaaabaaaaaa",
                "abaaaaaaaaaaaaba",
                "aaaaaaaaaaaaaaaa",
                "aaaaaabaaaaaaaaa",
                "aaaaaaaaaaabaaaa",
                "ccaaaaaaaaaaaaaa",
                "aaccaaaaaaaaaacc",
                "aaaaccbbaaaaccaa",
                "aaaaaaccbbccaaaa",
                "aaaaaaaaccaaaaaa",
                "abaaaaaaaaaaaaaa",
                "aaaaaaaabaaaabaa",
                "aaaaaaaaaaaaaaaa",
                "aabaaaaaaaaaaaaa",
                "aaaaaaaaaaabaaaa",
            ],
            &[('a', 0xF2F6FA), ('b', 0xDCE6F0), ('c', 0x9AAEC2)],
        ),
        // L'edelweiss : une etoile de feutre blanc, son coeur jaune, des feuilles gris-vert.
        EDELWEISS => plante(
            &[
                "......w..w......",
                "...w..wwww..w...",
                "....wwwyywww....",
                "..wwwwyyyywwww..",
                "....wwwyywww....",
                "...w..wwww..w...",
                "......w.gw......",
                ".......gg.......",
                "....g..g...g....",
                ".....gggg.gg....",
                "......gg.g......",
                ".......gg.......",
                ".......g........",
            ],
            &[('w', 0xE8EAE2), ('y', 0xD8C04A), ('g', 0x8C9C78)],
        ),
        // La gentiane bleue : des trompettes d'un bleu profond, droites sur leur rosette.
        GENTIANE_BLEUE => plante(
            &[
                "...b.b....b.b...",
                "...bab....bab...",
                "...bab.b..bab...",
                "...bbbbab.bbb...",
                "....d.bab..d....",
                "....t.bbb..t....",
                "....t..d...t....",
                "....t..t...t....",
                "..u.t..t..ut.u..",
                ".uvut.ut.uvtuv..",
                "..uvuutuuvuvu...",
                "...uuvtvuuu.....",
                "....uuttuu......",
            ],
            &avec(&[('b', 0x2848C8), ('a', 0x5C7CF0), ('d', 0x1A2E86)]),
        ),
        // Le narcisse : six petales blancs, la coupe jaune, de longues feuilles fines.
        NARCISSE => plante(
            &[
                ".....w.w........",
                "....wwoww.......",
                "...wwoyoww..w.w.",
                "....wwoww..wwoww",
                ".....wtw..wwoyow",
                "......t....wwoww",
                "......t.....wtw.",
                "..u...t...u..t..",
                "...u..t..u...t..",
                "...u..tu.u..t...",
                "....u.tu.u.ut...",
                "....u.tuu..t....",
                ".....uttu.t.....",
                "......ttttt.....",
            ],
            &avec(&[('w', 0xF6F4EC), ('o', 0xE89A2A), ('y', 0xF4D040)]),
        ),
        // Le palmier du Tessin : un stipe brun et fibreux, puis l'eventail de ses palmes.
        PALMIER if f == 0 => image(
            &[
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                ".....kmmmk......",
                ".....knmnk......",
            ],
            &[('k', 0x4A3424), ('m', 0x6E4E34), ('n', 0x856044)],
        ),
        PALMIER => image(
            &[
                "..v....v....v...",
                "...v...v...v....",
                "v...v..v..v...v.",
                ".v..vv.v.vv..v..",
                "..vv.vvvvv.vv...",
                "vvvvvvvuvvvvvvv.",
                "...uuvuuuvuu....",
                "..u.u.uuu.u.u...",
                ".u..u..k..u..u..",
                "u..u..kmk..u..u.",
                "...u..kmk..u....",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
                "......kmk.......",
                "......knk.......",
            ],
            &[('k', 0x4A3424), ('m', 0x6E4E34), ('n', 0x856044), ('v', 0x5E9A3C), ('u', 0x467A2C)],
        ),
        _ => return None,
    })
}
