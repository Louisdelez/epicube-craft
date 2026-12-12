//! Pixel art du jeu, dessine a la main, d'inspiration japonaise : blocs, objets, icones.
//! Chaque caractere est un pixel ; la palette donne sa couleur ; '.' est transparent.
//! Les blocs sont dessines en 16 x 16 puis affines en 32 x 32 : les diagonales sont adoucies
//! et de petits motifs (brins, cailloux, fibres) sont poses au pixel pres.
//! Les motifs se continuent d'un bloc a l'autre, sans raccord visible.
use crate::atlas::{Img, TILE};
use shared::blocks::t;
use shared::items;
use shared::util::hash;

type Map = [&'static str; 16];
type Pal = [(char, u32)];
/// Cote d'une texture de bloc, en pixels.
const N: usize = 32;

fn color(pal: &Pal, ch: char) -> u32 {
    match pal.iter().find(|(c, _)| *c == ch) {
        Some((_, rgb)) => 0xFF00_0000 | rgb,
        None => panic!("couleur {ch:?} absente de la palette"),
    }
}

/// Image de 32 x 32 pixels en cours de dessin ; 0 = transparent.
#[derive(Clone)]
pub(crate) struct Canvas {
    px: Vec<u32>,
    /// La texture se repete : ce qui sort d'un bord rentre par l'autre.
    wrap: bool,
    /// Couleurs que les motifs ajoutes ne recouvrent jamais (joints, cadres).
    locked: Vec<u32>,
}

impl Canvas {
    /// Lit un dessin de 8, 16 ou 32 pixels de cote. Avec `smooth`, un dessin 16 x 16 est agrandi
    /// en adoucissant ses diagonales (un coin n'est arrondi que si deux voisins sont identiques).
    fn from_map<S: AsRef<str>>(map: &[S], pal: &Pal, wrap: bool, smooth: bool) -> Canvas {
        let n = map.len();
        assert!(n == 8 || n == 16 || n == 32, "dessin de {n} lignes : 8, 16 ou 32 attendues");
        let mut src = vec![0u32; n * n];
        for (y, row) in map.iter().enumerate() {
            let row = row.as_ref();
            assert_eq!(row.chars().count(), n, "ligne {y} : {n} pixels attendus dans {row:?}");
            for (x, ch) in row.chars().enumerate() {
                if ch != '.' {
                    src[y * n + x] = color(pal, ch);
                }
            }
        }
        let at = |x: i32, y: i32| -> u32 {
            let m = n as i32;
            if wrap {
                src[(y.rem_euclid(m) * m + x.rem_euclid(m)) as usize]
            } else if x < 0 || y < 0 || x >= m || y >= m {
                0
            } else {
                src[(y * m + x) as usize]
            }
        };
        let f = N / n;
        let mut px = vec![0u32; N * N];
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let c = at(x, y);
                let mut quad = [c; 4];
                if smooth && f == 2 {
                    let (up, right, left, down) = (at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1));
                    if left == up && left != down && up != right {
                        quad[0] = up;
                    }
                    if up == right && up != left && right != down {
                        quad[1] = right;
                    }
                    if down == left && down != right && left != up {
                        quad[2] = left;
                    }
                    if right == down && right != up && down != left {
                        quad[3] = down;
                    }
                }
                for dy in 0..f {
                    for dx in 0..f {
                        let q = if f == 2 { quad[dy * 2 + dx] } else { c };
                        px[(y as usize * f + dy) * N + x as usize * f + dx] = q;
                    }
                }
            }
        }
        Canvas { px, wrap, locked: Vec::new() }
    }

    /// Texture de bloc qui se repete.
    fn tiled(map: &Map, pal: &Pal) -> Canvas {
        Canvas::from_map(map, pal, true, true)
    }

    /// Dessin sur fond transparent (plante, objet pose, incrustation).
    fn cutout<S: AsRef<str>>(map: &[S], pal: &Pal) -> Canvas {
        Canvas::from_map(map, pal, false, true)
    }

    /// Objet : dessine en 16 x 16 puis affine en 32 x 32, les diagonales adoucies. C'est ce dessin
    /// qui sert d'icone, et auquel on donne de l'epaisseur pour le tenir en main.
    fn item<S: AsRef<str>>(map: &[S], pal: &Pal) -> Canvas {
        Canvas::from_map(map, pal, false, true)
    }

    /// Icone : agrandie telle quelle, chaque pixel reste carre.
    fn icon<S: AsRef<str>>(map: &[S], pal: &Pal) -> Canvas {
        Canvas::from_map(map, pal, false, false)
    }

    fn set(&mut self, x: i32, y: i32, c: u32) {
        let m = N as i32;
        let (x, y) = if self.wrap {
            (x.rem_euclid(m), y.rem_euclid(m))
        } else if x < 0 || y < 0 || x >= m || y >= m {
            return;
        } else {
            (x, y)
        };
        let i = (y * m + x) as usize;
        if !self.locked.contains(&self.px[i]) {
            self.px[i] = c;
        }
    }

    /// Protege certaines couleurs de la palette contre les motifs ajoutes ensuite.
    fn lock(mut self, pal: &Pal, chars: &str) -> Canvas {
        self.locked = chars.chars().map(|ch| color(pal, ch)).collect();
        self
    }

    /// Pose un autre dessin par-dessus (ses pixels transparents laissent voir celui-ci).
    fn over(mut self, top: &Canvas) -> Canvas {
        for (dst, src) in self.px.iter_mut().zip(&top.px) {
            if *src != 0 {
                *dst = *src;
            }
        }
        self
    }

    /// Seme `count` exemplaires d'un petit motif.
    fn sprinkle(mut self, stamp: &[&str], pal: &Pal, count: usize, seed: u32) -> Canvas {
        for i in 0..count {
            let (x, y) = ((hash(i as i32, 0, 0, seed) % N as u32) as i32, (hash(i as i32, 1, 0, seed) % N as u32) as i32);
            for (dy, row) in stamp.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    if ch != '.' {
                        self.set(x + dx as i32, y + dy as i32, color(pal, ch));
                    }
                }
            }
        }
        self
    }

    /// Seme des traits d'un pixel de large (fibres du bois, veines), verticaux ou horizontaux.
    fn fibers(mut self, c: u32, count: usize, min: u32, max: u32, vertical: bool, seed: u32) -> Canvas {
        for i in 0..count {
            let h = |k: i32| hash(i as i32, k, 0, seed);
            let (x, y) = ((h(0) % N as u32) as i32, (h(1) % N as u32) as i32);
            let len = (min + h(2) % (max - min + 1)) as i32;
            for k in 0..len {
                if vertical {
                    self.set(x, y + k, c);
                } else {
                    self.set(x + k, y, c);
                }
            }
        }
        self
    }

    /// Le dessin couche : ses lignes deviennent ses colonnes (l'ecorce d'une buche couchee).
    fn turned(&self) -> Canvas {
        let mut px = vec![0u32; N * N];
        for y in 0..N {
            for x in 0..N {
                px[y * N + x] = self.px[x * N + y];
            }
        }
        Canvas { px, wrap: self.wrap, locked: Vec::new() }
    }

    /// G39 : copie une paroi shoji : le treillis (`lattice`) plein, le papier washi translucide (`paper` sur 255),
    /// comme le verre de Minecraft qui laisse voir au travers.
    fn blit_paper(&self, img: &mut Img, tile: u16, lattice: u32, paper: u8) {
        let k = TILE / N;
        let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
        for y in 0..N {
            for x in 0..N {
                let c = self.px[y * N + x];
                let a = if c & 0xFF_FFFF == lattice & 0xFF_FFFF { 255 } else { paper };
                let rgba = if c == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, a] };
                for dy in 0..k {
                    for dx in 0..k {
                        img.set_px(ox + x * k + dx, oy + y * k + dy, rgba);
                    }
                }
            }
        }
    }

    /// Copie le dessin dans une tuile de l'atlas.
    /// G79 : ne pose que les pixels peints ; les autres gardent ce qui est dessous.
    fn blit_over(&self, img: &mut Img, tile: u16, alpha: u8) {
        let k = TILE / N;
        let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
        for y in 0..N {
            for x in 0..N {
                let c = self.px[y * N + x];
                if c != 0 {
                    for dy in 0..k {
                        for dx in 0..k {
                            img.set_px(ox + x * k + dx, oy + y * k + dy, [(c >> 16) as u8, (c >> 8) as u8, c as u8, alpha]);
                        }
                    }
                }
            }
        }
    }

    fn blit(&self, img: &mut Img, tile: u16, alpha: u8) {
        let k = TILE / N;
        let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
        for y in 0..N {
            for x in 0..N {
                let c = self.px[y * N + x];
                let rgba = if c == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, alpha] };
                for dy in 0..k {
                    for dx in 0..k {
                        img.set_px(ox + x * k + dx, oy + y * k + dy, rgba);
                    }
                }
            }
        }
    }
}

/// Dessin decale vers le bas de `dy` lignes : sert aux plantes qui poussent.
fn lowered(map: &Map, dy: usize) -> Vec<String> {
    (0..16).map(|y| if y < dy { ".".repeat(16) } else { map[y - dy].to_string() }).collect()
}

/// Vagues seigaiha : eventails de cercles concentriques qui se chevauchent. Fond des menus.
fn seigaiha() -> Canvas {
    let mut px = vec![0u32; N * N];
    for y in 0..N as i32 {
        for x in 0..N as i32 {
            let mut c = 0xFF1C_2647u32;
            // Les eventails du bas recouvrent ceux du haut.
            'fans: for cy in [48, 32, 16, 0] {
                let xs: &[i32] = if (cy / 16) % 2 == 1 { &[0, 32] } else { &[16, -16, 48] };
                for &cx in xs {
                    let d2 = (x - cx).pow(2) + (y - cy).pow(2);
                    if d2 <= 256 && y <= cy {
                        let d = (d2 as f32).sqrt() as i32;
                        c = if matches!(d, 14..=16 | 9..=10 | 4..=5) { 0xFF3D_4E86 } else { 0xFF23_2F55 };
                        break 'fans;
                    }
                }
            }
            px[(y * N as i32 + x) as usize] = c;
        }
    }
    Canvas { px, wrap: true, locked: Vec::new() }
}

// ---------------------------------------------------------------- sols et roches

const GRASS: Map = [
    "bbbcbbbbabbbbcbb",
    "bbbabbcbbbbbbabb",
    "bcbbbbabbbcbbbbb",
    "babbbbbbbbabbbcb",
    "bbbbcbbbbbbbbbab",
    "bbbbabbbcbbbdbbb",
    "cbbbbbbbabbbbbbb",
    "abbbdbbbbbbcbbbb",
    "bbbbbbbcbbbabbbb",
    "bbcbbbbabbbbbbcb",
    "bbabbbbbbbdbbbab",
    "bbbbbcbbbbbbbbbb",
    "bbbbbabbbcbbbbbb",
    "dbbbbbbbbabbcbbb",
    "bbbcbbbbbbbbabbb",
    "bbbabbbdbbbbbbbb",
];
const GRASS_PAL: &Pal = &[('a', 0x4A8238), ('b', 0x5F9C45), ('c', 0x79B655), ('d', 0x95CB6A)];

const DIRT: Map = [
    "bbbbcbbbbbabbbbb",
    "bcbbbbbbbbbbbcbb",
    "bbbbbabbbdbbbbbb",
    "bbbbbbbbbbbbbbab",
    "abbcbbbbbbbbbbbb",
    "bbbbbbbbabbcbbbb",
    "bbbbbddbbbbbbbbb",
    "bbbbbdabbbbbbcbb",
    "bcbbbbbbbbbbbbbb",
    "bbbbbbbbbcbbabbb",
    "bbabbbbbbbbbbbbb",
    "bbbbbcbbbbbbbbdb",
    "bbbbbbbbbabbbbab",
    "cbbbbbbbbbbbbbbb",
    "bbbabbbbcbbbbbbb",
    "bbbbbbbbbbbbabbc",
];
const DIRT_PAL: &Pal = &[('a', 0x5E4030), ('b', 0x7A5540), ('c', 0x8E6A4E), ('d', 0xA88462)];

/// Bord d'herbe (ou de neige) qui retombe sur le cote d'un bloc de terre.
const CAP: Map = [
    "gggggggggggggggg",
    "hghgggghgghggghg",
    "gggdggggdgggggdg",
    "gdg.gdgg.gdgdg.g",
    ".g...g.d...g...d",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const CAP_GRASS: &Pal = &[('g', 0x5F9C45), ('h', 0x79B655), ('d', 0x4A8238)];
const CAP_SNOW: &Pal = &[('g', 0xEEF3FA), ('h', 0xFFFFFF), ('d', 0xD3DEEE)];

/// Pierre de jardin : fissures et taches de mousse. Sert aussi, recoloree, aux autres roches.
const STONE: Map = [
    "bbbbbbcccbbbbbbb",
    "bbccbbbbbbbbabbb",
    "bbbbbbbbbbbaabbb",
    "ddbbbbbbbccbbbbd",
    "bbddbbbbbbbbbbdb",
    "bbbbbbabbbbbbbbb",
    "bcccbbaabbbbcccb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbddbbbbb",
    "abbbbbbbdbbdbbba",
    "aabbcccbbbbbbbba",
    "bbbbbbbbbbbbmbbb",
    "bbbbbbbbbbbmmbbb",
    "bbbddbbbbbbbbbbb",
    "bbdbbbbbccbbbbbb",
    "bbbbbbbbbbbbbbbb",
];
const STONE_PAL: &Pal = &[('a', 0x6B727E), ('b', 0x858C98), ('c', 0x9BA2AD), ('d', 0x565C67), ('m', 0x6E8F4A)];
const BEDROCK_PAL: &Pal = &[('a', 0x2A2C33), ('b', 0x3A3D46), ('c', 0x4C505B), ('d', 0x1C1D22), ('m', 0x33363E)];
const OBSIDIAN_PAL: &Pal = &[('a', 0x1E1830), ('b', 0x2C2444), ('c', 0x40355F), ('d', 0x130F20), ('m', 0x6A58A0)];
const ABYSS_PAL: &Pal = &[('a', 0x6A2A2C), ('b', 0x873A3A), ('c', 0xA24E48), ('d', 0x4C1C20), ('m', 0xD9763C)];
const ZENITH_PAL: &Pal = &[('a', 0xBFB79A), ('b', 0xD8D1B4), ('c', 0xECE7CF), ('d', 0xA39B80), ('m', 0xB9A7DA)];

/// Muraille de chateau (ishigaki) : grosses pierres ajustees, joints sombres.
const WALL: Map = [
    "ccccccjcccccccbj",
    "cbbbbbjcbbbbbbbj",
    "bbbbbbjbbbbbbbbj",
    "bbbbbajbbbbbbbaj",
    "baaaaajbaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
    "cjcccccccjcccccc",
    "bjcbbbbbbjcbbbbb",
    "bjbbbbbbajbbbbbb",
    "ajbaaaaaajbaaaaa",
    "jjjjjjjjjjjjjjjj",
    "cccbjccccccbjccc",
    "bbbbjcbbbbbbjcbb",
    "bbbajbbbbbbajbbb",
    "aaaajbaaaaaajbaa",
    "jjjjjjjjjjjjjjjj",
];
const WALL_PAL: &Pal = &[('j', 0x4A4E58), ('a', 0x6F7682), ('b', 0x8A919C), ('c', 0xA3A9B3)];
/// Torchis du fourneau kamado.
const CLAY_PAL: &Pal = &[('j', 0x5E4E40), ('a', 0x7D6A58), ('b', 0x978370), ('c', 0xAE9A86)];

/// Sable ratisse d'un jardin sec : lignes ondulees.
const SAND: Map = [
    "bbbbbbbbbbbbbbbb",
    "ccccbbbbbbbbcccc",
    "bbbbccccccccbbbb",
    "aaaabbbbbbbbaaaa",
    "bbbbaaaaaaaabbbb",
    "bbbbbbbbbbbbbbbb",
    "bbcbbbbbbbbbbbbb",
    "bbbbbbbbbbcbbbbb",
    "bbbbbbbbbbbbbbbb",
    "ccccbbbbbbbbcccc",
    "bbbbccccccccbbbb",
    "aaaabbbbbbbbaaaa",
    "bbbbaaaaaaaabbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbcbbbbbbb",
    "bbbbcbbbbbbbbbbb",
];
const SAND_PAL: &Pal = &[('a', 0xCDBD90), ('b', 0xE3D5A6), ('c', 0xF0E6C0)];

const GRAVEL: Map = [
    "jabjjbbjjacjjabj",
    "abbjbccjabbjabbj",
    "jbjjbbjjjbjjjbjj",
    "jjacjjjabjjacjja",
    "bjbbjabjbbjbbbjb",
    "jjjjjbbjjjjjbjjj",
    "acjjabjjacjjjjab",
    "bbjabbjjbbjacjbb",
    "jjjjbjjabjjbbjjj",
    "jabjjjabbjjjjabj",
    "abbjacjbjjabjbbj",
    "jbjjbbjjjabbjjjj",
    "jjabjjjacjbjjacj",
    "cjbbjabjbbjjabbj",
    "bjjjjbbjjjjjjbjj",
    "jjacjjjjabjacjja",
];
const GRAVEL_PAL: &Pal = &[('j', 0x55585F), ('a', 0x74787F), ('b', 0x8F939A), ('c', 0xAEB1B6)];

const SNOW: Map = [
    "bbbcbbbbbbbbcbbb",
    "bbccbbbbabbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbccbbb",
    "abbbbcbbbbbbcbbb",
    "bbbbbbbbbbbbbbba",
    "bbbbbbbbabbbbbbb",
    "bccbbbbbbbbbbbbb",
    "bbcbbbbbbbbcbbbb",
    "bbbbbbabbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbccbbbbbbabb",
    "cbbbbbcbbbbbbbbb",
    "bbbbbbbbbbcbbbbb",
    "bbbabbbbbbbbbbbc",
    "bbbbbbbbbcbbbbbb",
];
const SNOW_PAL: &Pal = &[('a', 0xD3DEEE), ('b', 0xEEF3FA), ('c', 0xFFFFFF)];

const ICE: Map = [
    "bbbbbbbcbbbbbbbb",
    "bbbbbbcbbbbbbbba",
    "bbbbbcbbbbbbbbab",
    "bbbbcbbbbbbbbabb",
    "bbbbbbbbbbbbabbb",
    "bbbbbbbbbbbbbbbb",
    "cbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbcbbbb",
    "bbbbbbbbbbcbbbbb",
    "bbbabbbbbcbbbbbb",
    "bbabbbbbcbbbbbbb",
    "babbbbbbbbbbbbbc",
    "abbbbbbbbbbbbbcb",
    "bbbbbbbbbbbbbcbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbcbbbbbbb",
];
const ICE_PAL: &Pal = &[('a', 0x8FB8E0), ('b', 0xA9CDEE), ('c', 0xD4E8FA)];

const FARMLAND: Map = [
    "abcbabcbabcbabcb",
    "abcbabcbabcbabcb",
    "abcbabbbabcbabcb",
    "abcbabcbabcbabcb",
    "abcbabcbabcbacbb",
    "abbbabcbabcbabcb",
    "abcbabcbabcbabcb",
    "abcbabcbabbbabcb",
    "abcbabcbabcbabcb",
    "abcbacbbabcbabcb",
    "abcbabcbabcbabcb",
    "abcbabcbabcbabbb",
    "abcbabcbabcbabcb",
    "abbbabcbabcbabcb",
    "abcbabcbacbbabcb",
    "abcbabcbabcbabcb",
];
const FARMLAND_PAL: &Pal = &[('a', 0x3E2A1E), ('b', 0x553A2A), ('c', 0x6B4A36)];

// ---------------------------------------------------------------- eau, lave, minerais

const WATER_PAL: &Pal = &[('a', 0x2F6FC0), ('b', 0x3F86D6), ('c', 0x6FAEEA), ('d', 0xA8D4F6)];

const LAVA: Map = [
    "bbbbccbbbbbbbbbb",
    "bbbcddcbbbbabbbb",
    "bbbbccbbbbaaabbb",
    "bbbbbbbbbbbabbbb",
    "abbbbbbbbbbbbbba",
    "aabbbbccbbbbbbaa",
    "abbbbcddcbbbbbba",
    "bbbbbcdddcbbbbbb",
    "bbbbbbccccbbbbbb",
    "bbabbbbbbbbbbbbb",
    "baaabbbbbbbbccbb",
    "bbabbbbbbbbcddcb",
    "bbbbbbbbbbbbccbb",
    "bbbbbbabbbbbbbbb",
    "bbbbbaaabbbbbbbb",
    "bbbbbbabbbbbbbbb",
];
const LAVA_PAL: &Pal = &[('a', 0xB8320E), ('b', 0xE4601A), ('c', 0xF79A2A), ('d', 0xFFD95A)];
const EMBER_PAL: &Pal = &[('a', 0x7A2A10), ('b', 0xF08A24), ('c', 0xFFC04A), ('d', 0xFFF0A8)];

/// Pepites incrustees dans la pierre.
const ORE: Map = [
    "................",
    "..kk............",
    ".kohk.......kk..",
    ".koook.....kohk.",
    "..kkk......kook.",
    "............kk..",
    "......kk........",
    ".....kohk.......",
    ".....koook......",
    "......kook......",
    ".......kk.......",
    "..kk............",
    ".kohk......kkk..",
    ".kook.....kohok.",
    "..kk.......kkk..",
    "................",
];
const COAL_PAL: &Pal = &[('o', 0x2A2C33), ('h', 0x4C505B), ('k', 0x1C1D22)];
const IRON_PAL: &Pal = &[('o', 0xD9A27A), ('h', 0xF2CBA8), ('k', 0x9C6B4C)];
const GOLD_PAL: &Pal = &[('o', 0xE8B93A), ('h', 0xFFE38A), ('k', 0xA87A1E)];
/// Le maizōkin : des koban ovales, frappes d'un trait, pris dans la roche.
const KOBAN_ORE: Map = [
    "................",
    "..kkkk..........",
    ".kohhok.........",
    ".koccok....kkkk.",
    ".kohhok...kohhok",
    "..kkkk....koccok",
    "..........kohhok",
    "...........kkkk.",
    "................",
    "....kkkk........",
    "...kohhok.......",
    "...koccok.......",
    "...kohhok.......",
    "....kkkk........",
    "................",
    "................",
];
const KOBAN_ORE_PAL: &Pal = &[('o', 0xF0C24A), ('h', 0xFFF0A0), ('c', 0xB8861E), ('k', 0x6E5210)];
const DIAMOND_PAL: &Pal = &[('o', 0x4FD6CF), ('h', 0xB8F5EE), ('k', 0x2B8E8A)];
const VOLT_PAL: &Pal = &[('o', 0x9A6AE8), ('h', 0xD9C8FF), ('k', 0x5A3AA0)];

// ---------------------------------------------------------------- bois et feuillage

/// Ecorce de cedre : longues fibres verticales.
const BARK: Map = [
    "bcbabdbbcabbdbcb",
    "bcbabdbbcabbdbcb",
    "bcbabcbbcabbdbcb",
    "bcbabcbacabbcbcb",
    "bdbabcbacabbcbbb",
    "bdbbbcbacbbbcabb",
    "bdbbbcbbcbbacabd",
    "bcbbacbbdbbacabd",
    "bcbbacbbdbbacbbd",
    "acbbadbbdbbbcbbc",
    "acbbadbbcabbcbbc",
    "acbabdbbcabbdbbc",
    "bcbabdbbcabbdbcb",
    "bcbabdbacabbdbcb",
    "bcbabdbacabbdbcb",
    "bcbabdbbcabbdbcb",
];
const BARK_PAL: &Pal = &[('a', 0x4A2E22), ('b', 0x6B4433), ('c', 0x86583F), ('d', 0x9C6B4C)];

const LOG_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "abddddddddddddba",
    "abdccccccccccdba",
    "abdcddddddddcdba",
    "abdcdccccccdcdba",
    "abdcdcddddcdcdba",
    "abdcdcdccdcdcdba",
    "abdcdcdccdcdcdba",
    "abdcdcddddcdcdba",
    "abdcdccccccdcdba",
    "abdcddddddddcdba",
    "abdccccccccccdba",
    "abddddddddddddba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];
const LOG_TOP_PAL: &Pal = &[('a', 0x4A2E22), ('b', 0x86583F), ('c', 0xC9A26B), ('d', 0xE0BE86)];

/// Feuillage parseme de fleurs de cerisier.
const LEAVES: Map = [
    "abbcbbabbcbbabbc",
    "bcbbabbcpbbabbcb",
    "bbabbcbpqpbcbbab",
    "cbbcbbabpbbbabbc",
    "bbabbcbbbabcbbab",
    "abbcbabbcbbbabcb",
    "bcbbbbcbbabbcbbb",
    "bbabpbbbabbcbbab",
    "cbbpqpabbcbbabbc",
    "bbabpbbcbbabbcbb",
    "abbcbbabbcbbbbab",
    "bcbbabbbabbcbabb",
    "bbabbcbbcbbbbcbp",
    "cbbbabbabbabcbpq",
    "bbcbbbcbbcbbbabp",
    "babbabbbabbcbbab",
];
const LEAVES_PAL: &Pal = &[('a', 0x2F5E2E), ('b', 0x3F7A38), ('c', 0x55964A), ('p', 0xF4B6C8), ('q', 0xFBD9E3)];

/// Parquet de hinoki : lames claires, joints decales.
const PLANKS: Map = [
    "cccccccccccacccc",
    "bbbbdbbbbbbabbbb",
    "bbbbbbbddbbabbbb",
    "aaaaaaaaaaaaaaaa",
    "cccacccccccccccc",
    "bbbabbbbbdbbbbbb",
    "bdbabbbbbbbbbddb",
    "aaaaaaaaaaaaaaaa",
    "cccccccccccccacc",
    "bbbbbbdbbbbbbabb",
    "bbddbbbbbbbbbabb",
    "aaaaaaaaaaaaaaaa",
    "ccccccccaccccccc",
    "bbbbdbbbabbbbbbb",
    "bbbbbbbbabbddbbb",
    "aaaaaaaaaaaaaaaa",
];
const HINOKI_PAL: &Pal = &[('a', 0x9C7A4A), ('b', 0xC9A56C), ('c', 0xDDBB82), ('d', 0xB8935B)];
/// Cedre fonce, pour les meubles.
const CEDAR_PAL: &Pal = &[('a', 0x3E2A20), ('b', 0x6B4433), ('c', 0x86583F), ('d', 0x5A3A28)];

/// Ecorce lisse, barree de lenticelles : le shirakaba (blanc, marque de noir), le sakura et le kaede.
const BARK_BANDS: Map = [
    "bbbcbbbbbbbbcbbb",
    "bbbbbbbaabbbbbbb",
    "cbbbbbbbbbbbbbdb",
    "bbaaabbbbbbcbbbb",
    "bbbbbbbbdbbbbbbb",
    "bbbbbcbbbbbaaabb",
    "bdbbbbbbbbbbbbbb",
    "bbbbbbbaabbbbbcb",
    "bbcbbbbbbbbdbbbb",
    "aabbbbbbbbbbbbba",
    "bbbbbdbbcbbbbbbb",
    "bbbbbbbbbbaaabbb",
    "bbbaabbbbbbbbbbb",
    "bcbbbbbbbdbbbcbb",
    "bbbbbbbaaaabbbbb",
    "bbdbbbbbbbbbbbbb",
];

/// Ecorce en plaques, craquelee : le matsu.
const BARK_PLATES: Map = [
    "abbbcabbbbabbcba",
    "abccbabbcbabbbba",
    "abbbbabcbbadbbba",
    "aabbdaabbbaabbda",
    "cbaaabbbaadbaaab",
    "bbbabbcbbabbbabb",
    "bcbabbbbbabcbabb",
    "bbbabdbbbabbbabc",
    "dbbaabbbdaabbaab",
    "aaabbaaaabbaaabb",
    "bbabbbcbabbbbabb",
    "bcabbbbbabcbbabc",
    "bbabbdbbabbbbabb",
    "bbaabbbdaabbdaab",
    "aabbaaaabbaaabba",
    "abbbbabbbbabbbba",
];

/// Bois nu d'un tronc ecorce : un fil clair et des veines qui courent le long du tronc.
const BARE: Map = [
    "bbcbbbdbbbcbbbbd",
    "bbcbbbdbbbcbbbbd",
    "bbcbbbdbbbbbbbbd",
    "bbbbbbdbbbbbcbbb",
    "dbbbbbbbbcbbcbbb",
    "dbbcbbbbbcbbcbbb",
    "dbbcbbbbbcbbbbdb",
    "bbbcbbdbbbbbbbdb",
    "bbbbbbdbbbbbbbdb",
    "bbbbbbdbbbcbbbbb",
    "bcbbbbbbbbcbbbbb",
    "bcbbbbbbbbcbbdbb",
    "bcbbdbbbbbbbbdbb",
    "bbbbdbbbcbbbbdbb",
    "bbbbdbbbcbbbbbbb",
    "bbcbbbbbcbbbbbbd",
];

/// Jeune feuillu : deux rameaux sur une tige.
const SPROUT: Map = [
    "................",
    "................",
    "................",
    "......pp........",
    ".....pqqp.......",
    ".....pqqp..pp...",
    "......pp..pqqp..",
    ".......t..pqqp..",
    "..pp...t...pp...",
    ".pqqp..t..t.....",
    ".pqqp..t.t......",
    "..pp.t.tt.......",
    "......ttt.......",
    ".......t........",
    ".......t........",
    "......ttt.......",
];

/// Jeune conifere : un petit cone d'aiguilles.
const CONE: Map = [
    "................",
    ".......q........",
    "......pqp.......",
    "......pqp.......",
    ".....pqqqp......",
    ".....ppqpp......",
    "....pqqqqqp.....",
    "....ppqqqpp.....",
    "...pqqqqqqqp....",
    "...pppqqqppp....",
    "..pqqqqqqqqqp...",
    "..ppppqtqpppp...",
    ".......t........",
    ".......t........",
    ".......t........",
    "......ttt.......",
];

/// Pousse de hirugi : une longue graine verte, deux feuilles au bout.
const PROPAGULE: Map = [
    "................",
    "................",
    "....pp....pp....",
    "...pqqp..pqqp...",
    "...pqqqppqqqp...",
    "....pqqqqqqp....",
    ".....ppqqpp.....",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......t........",
    ".......t........",
];

/// L'allure d'une essence de bois (voir `shared::woods`) : le motif et les couleurs de son ecorce, les couleurs de
/// ses cernes, de ses planches et de son feuillage, le dessin de sa pousse.
struct WoodLook {
    /// Le motif de l'ecorce, ses couleurs, et si elle est lisse (barree de lenticelles) plutot que fibreuse.
    bark: (&'static Map, &'static Pal, bool),
    rings: &'static Pal,
    planks: &'static Pal,
    leaves: &'static Pal,
    sapling: (&'static Map, &'static Pal),
}

/// Les quatre couleurs des planches d'une essence, de la plus sombre a la plus claire puis l'intermediaire
/// (`a`, `b`, `c`, `d` de sa palette) : pour ce qui se fabrique dans ce bois sans passer par une tuile (la barque).
pub(crate) fn planks_rgb(essence: u8) -> [u32; 4] {
    let pal = WOOD_LOOKS[(essence as usize).min(WOOD_LOOKS.len() - 1)].planks;
    ['a', 'b', 'c', 'd'].map(|ch| color(pal, ch) & 0x00FF_FFFF)
}

/// Les dix essences, dans l'ordre de `shared::woods` : hinoki, sugi, shirakaba, kusu, matsu, keyaki, hirugi,
/// sakura, yanagi, kaede ; puis le bambou, dont seules les planches servent telles quelles (ses autres tuiles sont
/// dessinees a part, `bamboo_tiles`) ; puis les deux tiges de Yomi, kurenai et asagi (leurs places de feuillage et
/// de pousse sont repeintes par `yomi_tiles`).
const WOOD_LOOKS: [WoodLook; 13] = [
    // Hinoki : l'ecorce rousse et le parquet clair de toujours, un feuillage vert franc.
    WoodLook {
        bark: (&BARK, BARK_PAL, false),
        rings: LOG_TOP_PAL,
        planks: HINOKI_PAL,
        leaves: &[('a', 0x2C5A28), ('b', 0x3C7634), ('c', 0x529246), ('p', 0x3C7634), ('q', 0x62A254)],
        sapling: (&SPROUT, &[('p', 0x3C7634), ('q', 0x62A254), ('t', 0x6B4433)]),
    },
    // Sugi : une ecorce brune et sombre, un bois brun, des aiguilles d'un vert profond.
    WoodLook {
        bark: (&BARK, &[('a', 0x2A170E), ('b', 0x44281A), ('c', 0x5A3824), ('d', 0x6C4630)], false),
        rings: &[('a', 0x2A170E), ('b', 0x5A3824), ('c', 0x8A6238), ('d', 0xA67C4C)],
        planks: &[('a', 0x4E3820), ('b', 0x725430), ('c', 0x84643C), ('d', 0x624828)],
        leaves: CEDAR_LEAF_PAL,
        sapling: (&CONE, &[('p', 0x1F4A34), ('q', 0x2E6442), ('t', 0x44281A)]),
    },
    // Shirakaba : l'ecorce blanche marquee de noir, un bois blond, un feuillage tendre.
    WoodLook {
        bark: (&BARK_BANDS, &[('a', 0x3A3836), ('b', 0xDAD8D0), ('c', 0xF0EEE8), ('d', 0xB9B6AC)], true),
        rings: &[('a', 0xC9C6BC), ('b', 0x9E9A8E), ('c', 0xC8B780), ('d', 0xDCCB96)],
        planks: &[('a', 0x968656), ('b', 0xC0AF79), ('c', 0xD2C28E), ('d', 0xAC9C68)],
        leaves: &[('a', 0x4E7A30), ('b', 0x68983E), ('c', 0x86B454), ('p', 0x68983E), ('q', 0x9CC466)],
        sapling: (&SPROUT, &[('p', 0x68983E), ('q', 0x9CC466), ('t', 0xD0CEC6)]),
    },
    // Kusu : une ecorce olive, un bois fauve, un feuillage lustre aux jeunes feuilles claires.
    WoodLook {
        bark: (&BARK, &[('a', 0x3A2D10), ('b', 0x554319), ('c', 0x6A5524), ('d', 0x7C6630)], false),
        rings: &[('a', 0x3A2D10), ('b', 0x6A5524), ('c', 0x9A6E4C), ('d', 0xB4855C)],
        planks: &[('a', 0x765238), ('b', 0xA07350), ('c', 0xB28662), ('d', 0x8C6444)],
        leaves: &[('a', 0x1E5226), ('b', 0x2A6C30), ('c', 0x3E8A3E), ('p', 0x74B04A), ('q', 0x9CCB62)],
        sapling: (&SPROUT, &[('p', 0x2A6C30), ('q', 0x74B04A), ('t', 0x554319)]),
    },
    // Matsu : une ecorce grise en plaques, un coeur orange, des aiguilles bleutees.
    WoodLook {
        bark: (&BARK_PLATES, &[('a', 0x3E3530), ('b', 0x6E6058), ('c', 0x85766A), ('d', 0x5A4E46)], false),
        rings: &[('a', 0x3E3530), ('b', 0x6E6058), ('c', 0xB0603A), ('d', 0xC87848)],
        planks: &[('a', 0x7C4022), ('b', 0xA85A32), ('c', 0xBC6E42), ('d', 0x944E2A)],
        leaves: &[('a', 0x1E4634), ('b', 0x2A5C42), ('c', 0x3C7652), ('p', 0x2A5C42), ('q', 0x4C8A62)],
        sapling: (&CONE, &[('p', 0x2A5C42), ('q', 0x4C8A62), ('t', 0x6E6058)]),
    },
    // Keyaki : tout en brun sombre, un feuillage epais.
    WoodLook {
        bark: (&BARK, &[('a', 0x241A0E), ('b', 0x3C2E1A), ('c', 0x4C3B24), ('d', 0x5A472C)], false),
        rings: &[('a', 0x241A0E), ('b', 0x4C3B24), ('c', 0x4A311A), ('d', 0x5E4022)],
        planks: &[('a', 0x2A1A0A), ('b', 0x422B14), ('c', 0x52381E), ('d', 0x36220E)],
        leaves: &[('a', 0x1C4020), ('b', 0x28562A), ('c', 0x386E38), ('p', 0x28562A), ('q', 0x467E44)],
        sapling: (&SPROUT, &[('p', 0x28562A), ('q', 0x467E44), ('t', 0x3C2E1A)]),
    },
    // Hirugi : une ecorce brune, un bois rouge, un feuillage vif piquete de jaune.
    WoodLook {
        bark: (&BARK, &[('a', 0x3A2C1A), ('b', 0x54432A), ('c', 0x675336), ('d', 0x77603F)], false),
        rings: &[('a', 0x3A2C1A), ('b', 0x675336), ('c', 0x7A3A34), ('d', 0x8E4A40)],
        planks: &[('a', 0x54241F), ('b', 0x753630), ('c', 0x884640), ('d', 0x642C27)],
        leaves: &[('a', 0x2E5E22), ('b', 0x3F7A2C), ('c', 0x58963C), ('p', 0x8FB04A), ('q', 0xB4CC66)],
        sapling: (&PROPAGULE, &[('p', 0x3F7A2C), ('q', 0x58963C), ('t', 0x6E8A3A)]),
    },
    // Sakura : une ecorce sombre aux reflets pourpres, un bois rose, un feuillage tout en fleurs.
    WoodLook {
        bark: (&BARK_BANDS, &[('a', 0x24141C), ('b', 0x3A2430), ('c', 0x51343F), ('d', 0x2E1B25)], true),
        rings: &[('a', 0x24141C), ('b', 0x51343F), ('c', 0xDDA8A4), ('d', 0xECC2BC)],
        planks: &[('a', 0xBC8A86), ('b', 0xE2B2AC), ('c', 0xEEC8C2), ('d', 0xD0A09A)],
        leaves: &[('a', 0xD482A4), ('b', 0xE8A6C0), ('c', 0xF4C2D6), ('p', 0xFBDCE8), ('q', 0xFFF4F8)],
        sapling: (&SAKURA, SAKURA_PAL),
    },
    // Yanagi : une ecorce grise, un bois presque blanc, un feuillage gris-vert.
    WoodLook {
        bark: (&BARK, &[('a', 0x3F3735), ('b', 0x574D4B), ('c', 0x6B6160), ('d', 0x7B7170)], false),
        rings: &[('a', 0x3F3735), ('b', 0x6B6160), ('c', 0xD9CFCE), ('d', 0xECE4E2)],
        planks: &[('a', 0xBDB1B0), ('b', 0xE3D9D8), ('c', 0xF1EAE9), ('d', 0xD1C6C5)],
        leaves: &[('a', 0x5A625A), ('b', 0x747972), ('c', 0x8E9488), ('p', 0x747972), ('q', 0xA8AE9E)],
        sapling: (&SPROUT, &[('p', 0x747972), ('q', 0xA8AE9E), ('t', 0x574D4B)]),
    },
    // Kaede : une ecorce lisse et brune, un bois gris-beige, un feuillage rouge (et ses deux autres couleurs).
    WoodLook {
        bark: (&BARK_BANDS, &[('a', 0x3A2A1C), ('b', 0x554230), ('c', 0x6A5440), ('d', 0x47362A)], true),
        rings: &[('a', 0x3A2A1C), ('b', 0x6A5440), ('c', 0x968A80), ('d', 0xADA196)],
        planks: &[('a', 0x716659), ('b', 0x95897F), ('c', 0xA89C92), ('d', 0x857970)],
        leaves: MAPLE_LEAF_PAL,
        sapling: (&SAKURA, &[('p', 0xB8382A), ('q', 0xD9562E), ('t', 0x554230)]),
    },
    // Take : un bambou jaune paille, ses planches claires.
    WoodLook {
        bark: (&BARK, BAMBOO_PAL_BUNDLE, false),
        rings: BAMBOO_PAL_BUNDLE,
        planks: TAKE_PLANKS_PAL,
        leaves: BAMBOO_LEAF_PAL,
        sapling: (&TAKENOKO_SHOOT, TAKENOKO_PAL),
    },
    // Kurenai : une tige rouge sang aux veines roses, un bois pourpre.
    WoodLook {
        bark: (&BARK, &[('a', 0x3A0C16), ('b', 0x5E1626), ('c', 0x7E2236), ('d', 0xB0405A)], false),
        rings: &[('a', 0x3A0C16), ('b', 0x6A1A2C), ('c', 0x8C3A52), ('d', 0xA6506A)],
        planks: &[('a', 0x4A1A2C), ('b', 0x6C2A44), ('c', 0x823650), ('d', 0x5A2238)],
        leaves: &[('a', 0x5E0E14), ('b', 0x8A1A1E), ('c', 0xB02A2C), ('p', 0x8A1A1E), ('q', 0xB02A2C)],
        sapling: (&SPROUT, &[('p', 0x8A1A1E), ('q', 0xB02A2C), ('t', 0x6A1A2C)]),
    },
    // Asagi : une tige bleu-vert, sombre, veinee de lueurs claires ; un bois sarcelle.
    WoodLook {
        bark: (&BARK, &[('a', 0x0E2A2C), ('b', 0x184444), ('c', 0x226060), ('d', 0x3FB0A0)], false),
        rings: &[('a', 0x0E2A2C), ('b', 0x226060), ('c', 0x3A8A86), ('d', 0x52A89E)],
        planks: &[('a', 0x1C4A4A), ('b', 0x2A6A66), ('c', 0x36807A), ('d', 0x245C58)],
        leaves: &[('a', 0x0C4E48), ('b', 0x167A72), ('c', 0x22A496), ('p', 0x167A72), ('q', 0x22A496)],
        sapling: (&SPROUT, &[('p', 0x167A72), ('q', 0x22A496), ('t', 0x184444)]),
    },
];
/// Les feuillages orange et dore du kaede.
const KAEDE_ORANGE_PAL: &Pal = &[('a', 0x9A3E10), ('b', 0xC45A18), ('c', 0xE07A28), ('p', 0xF0A030), ('q', 0xFFD070)];
const KAEDE_GOLD_PAL: &Pal = &[('a', 0xB06A18), ('b', 0xD88A28), ('c', 0xF0AA3C), ('p', 0xFFD070), ('q', 0xFFE9A0)];

/// Les dix essences de bois : pour chacune l'ecorce (debout et couchee), les cernes, le bois nu du tronc ecorce
/// (debout, couche, et ses cernes), les planches, le feuillage et la pousse, a leur place dans l'atlas (`woods::tile_of` : le hinoki, le feuillage du sugi et celui du
/// sakura gardent les tuiles de toujours).
fn woods(img: &mut Img) {
    use shared::woods as w;
    for (e, look) in WOOD_LOOKS.iter().enumerate() {
        let (e, seed) = (e as u8, 700 + e as u32 * 16);
        let (map, pal, smooth) = look.bark;
        // Le hinoki garde le grain qu'il a toujours eu. Une ecorce lisse n'a pas de fibres : ses lenticelles la
        // barrent en travers.
        let grain = if e == w::HINOKI { 81 } else { seed };
        // L'ecorce fibreuse est dessinee en 32 (des plaques et des crevasses, voir `natif`).
        if smooth {
            let bark = Canvas::tiled(map, pal).fibers(color(pal, 'a'), 14, 2, 5, false, grain).fibers(color(pal, 'd'), 12, 2, 4, false, grain + 1);
            bark.blit(img, w::tile_of(e, w::T_BARK), 255);
            bark.turned().blit(img, w::tile_of(e, w::T_BARK_LYING), 255);
        } else {
            native(img, w::tile_of(e, w::T_BARK), move |r| natif::bark(&Canvas::tiled(map, pal), r, grain));
            native(img, w::tile_of(e, w::T_BARK_LYING), move |r| natif::bark(&Canvas::tiled(map, pal), r, grain).turned());
        }
        let rings = look.rings;
        native(img, w::tile_of(e, w::T_RINGS), move |r| natif::rings(&Canvas::tiled(&LOG_TOP, rings), rings, r, seed + 9));
        // Le tronc ecorce : le bois nu, de la couleur des planches, son fil le long du tronc ; a ses bouts, les
        // memes cernes, cercles de ce bois nu au lieu de l'ecorce.
        let wood = look.planks;
        let bare = Canvas::tiled(&BARE, wood).fibers(color(wood, 'd'), 20, 5, 12, true, seed + 6).fibers(color(wood, 'c'), 14, 4, 9, true, seed + 7);
        bare.blit(img, w::tile_of(e, w::T_STRIPPED), 255);
        bare.turned().blit(img, w::tile_of(e, w::T_STRIPPED_LYING), 255);
        let pale = [('a', color(wood, 'd')), ('b', color(wood, 'b')), ('c', color(look.rings, 'c')), ('d', color(look.rings, 'd'))];
        Canvas::tiled(&LOG_TOP, &pale).blit(img, w::tile_of(e, w::T_STRIPPED_RINGS), 255);
        let boards = if e == w::HINOKI { 86 } else { seed + 2 };
        let planks = look.planks;
        native(img, w::tile_of(e, w::T_PLANKS), move |r| natif::planks(&Canvas::tiled(&PLANKS, planks), r, boards));
        let leaves = look.leaves;
        native(img, w::tile_of(e, w::T_LEAVES), move |r| foliage(leaves, e, seed + 4, r));
        Canvas::cutout(look.sapling.0, look.sapling.1).blit(img, w::tile_of(e, w::T_SAPLING), 255);
    }
    native(img, w::tile_of(w::KAEDE, w::T_ORANGE), |r| foliage(KAEDE_ORANGE_PAL, w::KAEDE, 870, r));
    native(img, w::tile_of(w::KAEDE, w::T_GOLD), |r| foliage(KAEDE_GOLD_PAL, w::KAEDE, 880, r));
    bamboo_tiles(img);
    yomi_tiles(img);
    tamashii_tiles(img);
    g7_tiles(img);
    g8_tiles(img);
    g10_tiles(img);
    g17_tiles(img);
}

/// Les tuiles de G10 : le hoshi-momen a ses quatre degres, du rouleau gris et fripe, seche comme un vieux chiffon, au
/// ballot presque blanc et rebondi pret a eclore : un flanc d'etoffe aux plis couches, un dessus en spirale de rouleau,
/// et le flanc de devant avec son visage (yeux clos et sourcils tristes a sec, puis entrouverts, puis grands ouverts,
/// joues roses) ; et l'icone du furoshiki.
fn g10_tiles(img: &mut Img) {
    const STAGES: [[u32; 4]; 4] = [
        [0x4A443E, 0x6A625A, 0x847A70, 0x9A9086],
        [0x5E5A54, 0x8A847A, 0xA49C90, 0xBCB4A8],
        [0x76726C, 0xB2AEA4, 0xCAC6BA, 0xDEDACE],
        [0x8C8A86, 0xD6D4CC, 0xE8E6DE, 0xF8F6F0],
    ];
    for (k, c) in STAGES.iter().enumerate() {
        let wrinkle = 3 - k as i32;
        let side = drawn(true, |x, y| {
            // Les plis couches de l'etoffe, plus serres et plus sombres a sec.
            let fold = ((y + (x * 0.35).sin() * (1.0 + wrinkle as f32)) / (4.0 + k as f32)).floor() as i32;
            let seam = ((y + (x * 0.35).sin() * (1.0 + wrinkle as f32)) % (4.0 + k as f32)) < 1.0;
            let n = hash(x as i32, fold, 0, 2401 + k as u32) % 9;
            0xFF00_0000 | c[if seam { 1 } else if (n as i32) < wrinkle { 1 } else if n == 8 { 3 } else { 2 }]
        });
        side.blit(img, t::G10_TILES + k as u16, 255);
        let top = drawn(true, |x, y| {
            let (u, v) = (x - 15.5, y - 15.5);
            let r = (u * u + v * v).sqrt();
            let a = v.atan2(u);
            // La spirale du rouleau.
            let turn = ((r - a * 0.9).rem_euclid(3.6)) < 1.0;
            0xFF00_0000 | c[if turn { 1 } else if r > 13.5 { 2 } else { 3 }]
        });
        top.blit(img, t::G10_TILES + 4 + k as u16, 255);
        let face = drawn(true, |x, y| {
            let (xi, yi) = (x as i32, y as i32);
            // Le visage, dans la partie du flanc que montre le rouleau (x de 6 a 26, y de 12 a 32).
            for cx in [11, 20] {
                let dx = xi - cx;
                let eye = match k {
                    0 => yi == 21 && dx.abs() <= 2 || yi == 20 && dx.abs() == 2,
                    1 => yi == 21 && dx.abs() <= 2 || yi == 22 && dx.abs() <= 1,
                    2 => (20..=22).contains(&yi) && dx.abs() <= 1,
                    _ => (19..=23).contains(&yi) && dx.abs() <= 1 || (20..=22).contains(&yi) && dx.abs() == 2,
                };
                if eye {
                    let shine = k >= 2 && dx == 0 && yi == 20;
                    return 0xFF00_0000 | if shine { 0xFFFFFF } else { 0x2A2430 };
                }
                // Les sourcils tristes a sec.
                let out = if cx < 16 { -dx } else { dx };
                if k == 0 && (yi == 17 && (0..=1).contains(&out) || yi == 18 && out == -1) {
                    return 0xFF00_0000 | c[0];
                }
                // Les joues roses, en dehors des yeux, des qu'il reprend vie.
                if k >= 2 && yi == 24 && (2..=3).contains(&out) {
                    return 0xFF00_0000 | 0xF0A6B4;
                }
            }
            if yi == 25 && (15..=16).contains(&xi) {
                return 0xFF00_0000 | if k >= 2 { 0xA85464 } else { c[0] };
            }
            let fold = ((y + (x * 0.35).sin() * (1.0 + wrinkle as f32)) % (4.0 + k as f32)) < 1.0;
            0xFF00_0000 | c[if fold && !(13..=28).contains(&yi) { 1 } else { 2 }]
        });
        face.blit(img, t::G10_TILES + 8 + k as u16, 255);
    }
    Canvas::item(&FUROSHIKI, &item_pal(0xE8E4DA, 0xFAF8F2, 0xB4AEA2, 0x78482A)).blit(img, t::FUROSHIKI_ICON, 255);
}

/// Le furoshiki : un ballot d'etoffe noue en deux oreilles, une sangle de cuir devant.
const FUROSHIKI: Map = [
    "................",
    "....kk....kk....",
    "...kXXk..kXxk...",
    "...kXxxkkxxdk...",
    "....kxxXXxdk....",
    "...kkkxxxxkkk...",
    "..kXXxxxxxxxxk..",
    ".kXXxxxxxxxxxdk.",
    ".kXxxxxxxxxxxdk.",
    ".kxcccccccccccdk",
    ".kxccccccccccck.",
    ".kxxxxxxxxxxxdk.",
    ".kxxxxxxxxxxddk.",
    "..kxxxxxxxxddk..",
    "...kkkkkkkkkk...",
    "................",
];

/// Les tuiles de G17 : les meirei-ban, des coffrets laqués cerclés de fer — orange pour l'impulsion, violet pour la
/// répétition, vert pour la chaîne — dont le devant porte un sceau (le hanko de l'ordre), le dos une grille d'aération,
/// les flancs une flèche qui va du dos au devant (doublée d'un chevron quand le bloc est conditionnel) ; l'icône du
/// shirabe-bō (une baguette de bois au bout de jade) et celle du meirei-guruma.
fn g17_tiles(img: &mut Img) {
    const LACQUER: [[u32; 3]; 3] = [[0x8A4A1C, 0xC8742C, 0xE89A4C], [0x3E2A5E, 0x6A4A96, 0x9274C0], [0x2A5236, 0x4C8A58, 0x76B282]];
    for (k, c) in LACQUER.iter().enumerate() {
        let frame = |x: f32, y: f32| x < 2.0 || y < 2.0 || x >= 30.0 || y >= 30.0;
        let rivet = |x: f32, y: f32| (x as i32 % 30 == 3 || x as i32 == 28) && (y as i32 % 30 == 3 || y as i32 == 28);
        let grain = |x: f32, y: f32| c[if hash(x as i32, y as i32 / 3, 0, 4701 + k as u32) % 7 == 0 { 0 } else { 1 }];
        let front = drawn(true, move |x, y| {
            if frame(x, y) {
                return 0xFF00_0000 | 0x4A4650;
            }
            if rivet(x, y) {
                return 0xFF00_0000 | 0xB8B4C0;
            }
            // Le sceau : un carre clair, son trait rouge en forme d'ordre.
            let (u, v) = (x - 15.5, y - 15.5);
            if u.abs() < 9.0 && v.abs() < 9.0 {
                let edge = u.abs() > 7.0 || v.abs() > 7.0;
                let glyph = (u.abs() < 1.0 && v.abs() < 5.0) || (v.abs() < 1.0 && u.abs() < 5.0) || ((u - v).abs() < 1.0 && u.abs() < 4.0);
                return 0xFF00_0000 | if edge || glyph { 0xC0302A } else { 0xF2E6CC };
            }
            0xFF00_0000 | grain(x, y)
        });
        front.blit(img, t::g17(k as u16 * 4), 255);
        let back = drawn(true, move |x, y| {
            if frame(x, y) {
                return 0xFF00_0000 | 0x4A4650;
            }
            // La grille d'aeration du dos.
            if (6.0..26.0).contains(&x) && (6.0..26.0).contains(&y) && (y as i32 % 4 < 2) {
                return 0xFF00_0000 | 0x2A2630;
            }
            0xFF00_0000 | grain(x, y)
        });
        back.blit(img, t::g17(k as u16 * 4 + 1), 255);
        for cond in 0..2u16 {
            let side = drawn(true, move |x, y| {
                if frame(x, y) {
                    return 0xFF00_0000 | 0x4A4650;
                }
                // La fleche du dos (en bas) vers le devant (en haut), et le chevron du conditionnel.
                let (u, v) = (x - 15.5, y - 15.5);
                let shaft = u.abs() < 1.5 && (-6.0..10.0).contains(&v);
                let head = v < -4.0 && v > -12.0 && (u.abs() - (v + 12.0)).abs() < 1.5;
                let chevron = cond == 1 && v > 2.0 && v < 10.0 && (u.abs() - (v - 2.0)).abs() < 1.5 && u.abs() > 2.0;
                if shaft || head || chevron {
                    return 0xFF00_0000 | c[2];
                }
                0xFF00_0000 | grain(x, y)
            });
            side.blit(img, t::g17(k as u16 * 4 + 2 + cond), 255);
        }
    }
    Canvas::item(&SHIRABE_BO, &item_pal(0x9A6A3A, 0xC08A52, 0x6A4424, 0x5CC8A0)).blit(img, t::g17(12), 255);
    Canvas::item(&GURUMA, &item_pal(0x8A5A30, 0xB07A44, 0x5A3A1E, 0xC8742C)).blit(img, t::g17(13), 255);
    // G18 : le densho, un livre relie de jade, son sceau d'or.
    Canvas::item(&DENSHO, &item_pal(0x2E8A6A, 0x4CB890, 0x1E5A46, 0xE2B84A)).blit(img, t::g17(14), 255);
}

const DENSHO: Map = [
    "................",
    "................",
    "...kkkkkkkkkk...",
    "..kdxxxxxxxxxk..",
    "..kdxxxxxxxxxk..",
    "..kdxxxccxxxxk..",
    "..kdxxcXXcxxxk..",
    "..kdxxcXXcxxxk..",
    "..kdxxxccxxxxk..",
    "..kdxxxxxxxxxk..",
    "..kdxxxxxxxxxk..",
    "..kdwwwwwwwwwk..",
    "..kdkkkkkkkkkk..",
    "...k............",
    "................",
    "................",
];

const SHIRABE_BO: Map = [
    "................",
    "............kk..",
    "...........kcck.",
    "..........kcXck.",
    "..........kccck.",
    ".........kxkkk..",
    "........kxdk....",
    ".......kxdk.....",
    "......kxdk......",
    ".....kxdk.......",
    "....kxdk........",
    "...kxdk.........",
    "..kxdk..........",
    "..kdk...........",
    "...k............",
    "................",
];

const GURUMA: Map = [
    "................",
    "................",
    ".....kkkkkk.....",
    ".....kcccck.....",
    ".....kcwwck.....",
    ".....kcccck.....",
    "..kkkkkkkkkkkk..",
    "..kXxxxxxxxxxk..",
    "..kxxxxxxxxxdk..",
    "..kxxxxxxxxxdk..",
    "..kddddddddddk..",
    "...kkkkkkkkkk...",
    "...kik....kik...",
    "....k......k....",
    "................",
    "................",
];

/// Les tuiles de G8 : le bout du basalte (des anneaux de colonnes serrees) et son flanc refait en stries debout ; la
/// face du coeur de l'himawari (des petales autour d'un disque de graines) et son dos vert ; les icones du mouton
/// cru et grille et du charbon de bois.
fn g8_tiles(img: &mut Img) {
    const BASALT: [u32; 4] = [0x26222C, 0x34303A, 0x46414C, 0x5A5560];
    let end = drawn(true, |x, y| {
        let (u, v) = (x - 15.5, y - 15.5);
        let ring = (u.abs().max(v.abs()) * 0.7 + (u.abs() + v.abs()) * 0.3) / 3.2;
        let k = hash(x as i32, y as i32, 0, 2301) % 7;
        let shade = if ring as i32 % 2 == 0 { 2 } else { 1 } + (k == 0) as usize;
        0xFF00_0000 | BASALT[if ring > 4.6 { 0 } else { shade.min(3) }]
    });
    end.blit(img, t::G8_TILES, 255);
    let side = drawn(true, |x, y| {
        let col = (x / 5.0).floor() as i32;
        let seam = (x % 5.0) < 1.0;
        let k = hash(col, (y / 3.0).floor() as i32, 0, 2302) % 5;
        0xFF00_0000 | BASALT[if seam { 0 } else if k == 0 { 3 } else if k < 3 { 2 } else { 1 }]
    });
    side.blit(img, t::BASALT, 255);
    let face = drawn(false, |x, y| {
        let r = ((x - 16.0).powi(2) + (y - 16.0).powi(2)).sqrt();
        let a = (y - 16.0).atan2(x - 16.0);
        let petal = r < 11.0 + 4.0 * (a * 8.0).cos().abs();
        if r < 7.0 {
            0xFF00_0000 | if hash(x as i32, y as i32, 0, 2303) % 3 == 0 { 0x8A5A2A } else { 0x5A3218 }
        } else if petal {
            0xFF00_0000 | if r < 9.0 { 0xE8A820 } else if (a * 8.0).cos().abs() > 0.7 { 0xF8DA5A } else { 0xF2C230 }
        } else {
            0
        }
    });
    face.blit(img, t::G8_TILES + 1, 255);
    let back = drawn(false, |x, y| {
        let r = ((x - 16.0).powi(2) + (y - 16.0).powi(2)).sqrt();
        let a = (y - 16.0).atan2(x - 16.0);
        if r < 9.0 {
            0xFF00_0000 | if r < 4.0 { 0x3E7A2E } else { 0x4E8A3A }
        } else if r < 11.0 + 4.0 * (a * 8.0).cos().abs() {
            0xFF00_0000 | 0xD8A828
        } else {
            0
        }
    });
    back.blit(img, t::G8_TILES + 2, 255);
    Canvas::item(&MEAT, &item_pal(0xE07A86, 0xF8C4CA, 0xA84858, 0)).blit(img, items::icon(items::RAW_MUTTON), 255);
    Canvas::item(&MEAT, &item_pal(0x9A5A34, 0xC88C5C, 0x5E3420, 0)).blit(img, items::icon(items::COOKED_MUTTON), 255);
    Canvas::item(&LUMP, &item_pal(0x3A2E2A, 0x6A5648, 0x1E1814, 0)).blit(img, items::icon(items::CHARCOAL), 255);
    // G9 : l'oeuf bleu des grues du froid, l'oeuf brun de celles du chaud.
    Canvas::item(&ORB, &item_pal(0x9CC8E0, 0xDDF0FA, 0x5E8EAE, 0)).blit(img, items::icon(items::AO_TAMAGO), 255);
    Canvas::item(&ORB, &item_pal(0xC08A5A, 0xE6BE92, 0x845432, 0)).blit(img, items::icon(items::CHA_TAMAGO), 255);
}

/// Les blocs de G7 : le dōdan rouge (un buisson de petites feuilles vermillon), le chemin de terre battue (une terre
/// tassee plus claire, ses flancs de terre coiffes d'une bande tassee), puis les gama-tōrō (ocre, vert, nacre) : leurs
/// bouts, une lueur ronde dans un cadre, et leurs flancs, des bandes de lumiere debout.
fn g7_tiles(img: &mut Img) {
    // Le dōdan : des grappes de feuilles en losange, d'un rouge plus sombre vers le bas, ajourees.
    let shrub = drawn(false, |x, y| {
        let (cx, cy) = ((x / 4.0).floor() as i32, (y / 4.0).floor() as i32);
        let h = hash(cx, cy, 0, 2207);
        let (lx, ly) = (x % 4.0 - 2.0, y % 4.0 - 2.0);
        let round = ((x - 16.0) / 15.0).powi(2) + ((y - 19.0) / 13.0).powi(2);
        if round > 1.0 || h % 5 == 0 || lx.abs() + ly.abs() > 2.2 {
            return 0;
        }
        let dark = y / 32.0 + (h >> 4) as f32 % 3.0 * 0.08;
        0xFF00_0000 | if lx.abs() + ly.abs() < 0.8 { 0xF0_5A3A } else if dark > 0.75 { 0x7A_1A1A } else if dark > 0.5 { 0xB0_2A22 } else { 0xD8_3E2A }
    });
    shrub.blit(img, t::G7_TILES, 255);
    const PATH_PAL: &Pal = &[('a', 0x7A5A3A), ('b', 0x957048), ('c', 0xA8845A), ('d', 0xBC9A6E)];
    let path = || Canvas::tiled(&DIRT, PATH_PAL).sprinkle(&["dd"], PATH_PAL, 22, 2211).sprinkle(&["a"], PATH_PAL, 20, 2212);
    path().blit(img, t::G7_TILES + 1, 255);
    let dirt = Canvas::tiled(&DIRT, DIRT_PAL).sprinkle(&["a"], DIRT_PAL, 30, 2213).sprinkle(&["c"], DIRT_PAL, 20, 2214);
    let band = drawn(true, |x, y| {
        let edge = 3.0 + (hash(x as i32 / 2, 0, 0, 2215) % 2) as f32;
        if y < 2.0 {
            0
        } else if y < edge {
            0xFF00_0000 | if hash(x as i32, y as i32, 0, 2216) % 3 == 0 { 0xBC9A6E } else { 0xA8845A }
        } else {
            0
        }
    });
    let gap = drawn(true, |_, y| if y < 2.0 { 0xFF00_0000 | 0x957048 } else { 0 });
    dirt.over(&band).over(&gap).blit(img, t::G7_TILES + 2, 255);
    // Les gama-tōrō : (clair, moyen, sombre) de chaque robe.
    let looks: [(u32, u32, u32); 3] = [(0xFFF4C8, 0xF2CE6E, 0xC8902E), (0xEEFFD8, 0xB6E6A0, 0x6EA866), (0xFFEEFA, 0xEAC2EE, 0xB07AC0)];
    for (k, (lit, mid, deep)) in looks.into_iter().enumerate() {
        let end = drawn(true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let r = ((x - 16.0).powi(2) + (y - 16.0).powi(2)).sqrt();
            0xFF00_0000 | if edge < 2.0 { deep } else if r < 6.0 { 0xFFFFFF } else if r < 10.0 { lit } else if edge < 4.0 { mid } else { lit }
        });
        end.blit(img, t::G7_TILES + 3 + k as u16, 255);
        let side = drawn(true, move |x, y| {
            let col = (x / 4.0).floor() as i32;
            let wave = ((y / 32.0 * std::f32::consts::TAU + col as f32 * 1.3).sin() * 0.5 + 0.5) * 3.0;
            let seam = x % 4.0 < 1.0;
            0xFF00_0000 | if seam { mid } else if (x % 4.0 - 2.5).abs() < 0.6 && wave > 1.5 { 0xFFFFFF } else if wave > 2.2 { lit } else if wave < 0.6 { deep } else { mid }
        });
        side.blit(img, t::G7_TILES + 6 + k as u16, 255);
    }
}

/// Les blocs des âmes (G4) : la lanterne et le tsuri-dōrō d'onibi a flamme bleue, l'obsidienne en larmes et ses
/// coulees violettes, l'irori d'onibi allume, le tōrō de rappel (son flanc d'obsidienne fendu de lumiere, son dessus
/// a quatre fenetres qui s'allument une a une avec sa charge, son dessous).
fn tamashii_tiles(img: &mut Img) {
    Canvas::tiled(&BONBORI, &[('k', 0x2E3A5E), ('y', 0xD8F4FF), ('f', 0x5AD8FF), ('t', 0x3A2A22)]).blit(img, t::TAMASHII0, 255);
    let mut soul = STEEL_PAL.to_vec();
    soul.push(('l', 0x5AD8FF));
    soul.push(('f', 0xD8F8FF));
    Canvas::tiled(&TSURIDORO, &soul).blit(img, t::TAMASHII0 + 1, 255);
    let obsidian = || {
        Canvas::tiled(&STONE, OBSIDIAN_PAL)
            .sprinkle(&["c"], OBSIDIAN_PAL, 26, 41)
            .sprinkle(&["a"], OBSIDIAN_PAL, 20, 42)
            .sprinkle(&["cc", "c."], OBSIDIAN_PAL, 5, 43)
            .sprinkle(&["d"], OBSIDIAN_PAL, 10, 44)
            .sprinkle(&["m.", "mm"], OBSIDIAN_PAL, 3, 45)
    };
    // Les larmes : des coulees d'un violet vif, plus claires a leur tete, sur une colonne sur quatre.
    let tears = drawn(true, |x, y| {
        let col = x as i32 / 2;
        let h = hash(col, 0, 0, 1301);
        if h % 4 != 0 {
            return 0;
        }
        let start = ((h >> 8) % 32) as f32;
        let len = 4.0 + ((h >> 4) % 9) as f32;
        let d = (y - start).rem_euclid(32.0);
        if d < len {
            0xFF00_0000 | if d < 1.5 { 0xE2A8FF } else if d < len * 0.5 { 0xA24CF0 } else { 0x7A2AC8 }
        } else {
            0
        }
    });
    obsidian().over(&tears).blit(img, t::TAMASHII0 + 2, 255);
    irori_fire(true, [0xFFD8_F8FF, 0xFF5A_D8FF, 0xFF1E_6E9E]).blit(img, t::TAMASHII1, 255);
    // Le tōrō de rappel : l'obsidienne en larmes, ceinte d'un cadre de pierre sombre ; une fente de lumiere au flanc.
    let frame = drawn(true, |x, y| {
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        if edge < 2.0 {
            0xFF22_1A2E
        } else if edge < 3.0 {
            0xFF4A_3A66
        } else {
            0
        }
    });
    let slit = drawn(true, |x, y| if (14.0..18.0).contains(&x) && (8.0..24.0).contains(&y) { if (15.0..17.0).contains(&x) { 0xFFFF_C46A } else { 0xFF7A_2AC8 } } else { 0 });
    obsidian().over(&tears).over(&frame).over(&slit).blit(img, t::TAMASHII1 + 1, 255);
    for c in 0..=4u16 {
        let top = drawn(true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            // Quatre fenetres, une par charge : en haut a gauche, en haut a droite, en bas a droite, en bas a gauche.
            let (qx, qy) = ((x >= 16.0) as u16, (y >= 16.0) as u16);
            let order = match (qx, qy) {
                (0, 0) => 0,
                (1, 0) => 1,
                (1, 1) => 2,
                _ => 3,
            };
            let (lx, ly) = (x % 16.0, y % 16.0);
            let window = (5.0..11.0).contains(&lx) && (5.0..11.0).contains(&ly);
            if edge < 2.0 {
                0xFF22_1A2E
            } else if window && order < c {
                if (7.0..9.0).contains(&lx) && (7.0..9.0).contains(&ly) { 0xFFFF_F0C0 } else { 0xFFFF_A63A }
            } else if window {
                0xFF14_0E1E
            } else {
                0
            }
        });
        obsidian().over(&top).blit(img, t::TAMASHII1 + 2 + c, 255);
    }
    obsidian().over(&frame).blit(img, t::TAMASHII1 + 7, 255);
}

/// La botte de bambou : des tiges vertes serrees, leurs noeuds decales (la palissade, en vert) ; ecorcee, les
/// memes tiges jaune paille.
const BAMBOO_PAL_BUNDLE: &Pal = &[('l', 0x2E5420), ('b', 0x5E9A3A), ('B', 0x86BE56), ('n', 0x3A6626), ('a', 0x2E5420), ('c', 0x86BE56), ('d', 0x5E9A3A)];
const BAMBOO_PAL_STRIPPED: &Pal = &[('l', 0x7A6426), ('b', 0xC2A848), ('B', 0xDCC468), ('n', 0x96802E)];
/// Ses bouts : les tiges coupees, creuses, rangees en carre.
const BAMBOO_ENDS: Map = [
    "rbbrrbbrrbbrrbbr",
    "bhhbbhhbbhhbbhhb",
    "bhhbbhhbbhhbbhhb",
    "rbbrrbbrrbbrrbbr",
    "rbbrrbbrrbbrrbbr",
    "bhhbbhhbbhhbbhhb",
    "bhhbbhhbbhhbbhhb",
    "rbbrrbbrrbbrrbbr",
    "rbbrrbbrrbbrrbbr",
    "bhhbbhhbbhhbbhhb",
    "bhhbbhhbbhhbbhhb",
    "rbbrrbbrrbbrrbbr",
    "rbbrrbbrrbbrrbbr",
    "bhhbbhhbbhhbbhhb",
    "bhhbbhhbbhhbbhhb",
    "rbbrrbbrrbbrrbbr",
];
/// Les planches de bambou : des lattes debout, chacune marquee d'un noeud a sa hauteur.
const TAKE_PLANKS: Map = [
    "accbaccbaccbaccb",
    "accbaccbaddbaccb",
    "accbaccbaccbaccb",
    "addbaccbaccbaccb",
    "accbaccbaccbaccb",
    "accbaccbaccbaddb",
    "accbaddbaccbaccb",
    "accbaccbaccbaccb",
    "accbaccbaccbaccb",
    "accbaccbaddbaccb",
    "accbaccbaccbaccb",
    "addbaccbaccbaccb",
    "accbaccbaccbaccb",
    "accbaccbaccbaddb",
    "accbaddbaccbaccb",
    "accbaccbaccbaccb",
];
const TAKE_PLANKS_PAL: &Pal = &[('a', 0x8A7430), ('b', 0xB09838), ('c', 0xDCC660), ('d', 0xC8B04A)];
/// La mosaique : des lattes tressees, couchees et debout en damier.
const TAKE_MOSAIC: Map = [
    "aaaaaaaaacbaacba",
    "cccccccccacbaacb",
    "bbbbbbbbbaacbaac",
    "aaaaaaaacbaacbaa",
    "aaaaaaaaacbaacba",
    "cccccccccacbaacb",
    "bbbbbbbbbaacbaac",
    "aaaaaaaacbaacbaa",
    "acbaacbaaaaaaaaa",
    "acbaacbacccccccc",
    "acbaacbabbbbbbbb",
    "acbaacbaaaaaaaaa",
    "acbaacbaaaaaaaaa",
    "acbaacbacccccccc",
    "acbaacbabbbbbbbb",
    "acbaacbaaaaaaaaa",
];
const TAKE_MOSAIC_PAL: &Pal = &[('a', 0xC8B04A), ('b', 0x9A8234), ('c', 0xE2CE72)];
/// La tige qui pousse : un vert franc, plus clair a gauche, ses noeuds sombres (chaque face n'en montre qu'une
/// bande de deux ou trois pixels).
const TAKE_STALK: Map = [
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "nnnnnnnnnnnnnnnn",
    "BBbbBBbbBBbbBBbb",
    "BBbdBBbdBBbdBBbd",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "BBbbBBbbBBbbBBbb",
    "nnnnnnnnnnnnnnnn",
    "BBbbBBbbBBbbBBbb",
    "BBbdBBbdBBbdBBbd",
    "BBbbBBbbBBbbBBbb",
];
const TAKE_STALK_PAL: &Pal = &[('b', 0x5E9A3A), ('B', 0x86BE56), ('d', 0x4A8030), ('n', 0x3A6626)];
/// Ses feuilles : quelques petites feuilles a la tige du bas du bouquet ; de longues feuilles en eventail aux
/// deux du haut (deux plans en croix, la tige au milieu).
const BAMBOO_SMALL_LEAVES: Map = [
    "................",
    "................",
    "..........pp....",
    ".........pqp....",
    "........qp......",
    "................",
    "................",
    "....pp..........",
    "....pqp.........",
    "......pq........",
    "................",
    "................",
    "...........pp...",
    "..........pqp...",
    ".........qp.....",
    "................",
];
const BAMBOO_LARGE_LEAVES: Map = [
    ".pp..........pp.",
    "..qpp......ppq..",
    "....qpp..ppq....",
    "......qp.q......",
    "..pp.......pp...",
    "pppqp.....pqppp.",
    "....qpp..pq.....",
    "......pqp.......",
    ".pp.........pp..",
    "..qppp....ppq...",
    ".....qpp.pq.....",
    "...pp.........pp",
    "pppqp.......pqpp",
    "....qp....pq....",
    "......p..p......",
    "................",
];
const BAMBOO_LEAF_PAL: &Pal = &[('a', 0x3E7A2C), ('b', 0x5A9A3A), ('c', 0x7CB850), ('p', 0x5A9A3A), ('q', 0x8CC45C)];
/// La pousse takenoko : un cone de gaines brunes, la pointe verte.
const TAKENOKO_SHOOT: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......gg.......",
    ".......gG.......",
    "......gGg.......",
    "......shs.......",
    ".....sshss......",
    ".....shSss......",
    "....sshSShs.....",
    "....shsSSss.....",
    "...sshssShss....",
    "...ssssssssss...",
];
const TAKENOKO_PAL: &Pal = &[('g', 0x5E9A3A), ('G', 0x86BE56), ('s', 0x7A5A34), ('S', 0x9C7A48), ('h', 0x4E3A22)];

/// Les tuiles a part du bambou (`woods::tile_of(TAKE, ..)`) : la botte et ses bouts, ecorcee ou non, debout et
/// couchee ; les planches, la mosaique ; la tige, ses feuilles et la pousse.
fn bamboo_tiles(img: &mut Img) {
    use shared::woods as w;
    let at = |k| w::tile_of(w::TAKE, k);
    let bundle = Canvas::tiled(&PALISADE, BAMBOO_PAL_BUNDLE);
    bundle.blit(img, at(w::T_BARK), 255);
    bundle.turned().blit(img, at(w::T_BARK_LYING), 255);
    let bare = Canvas::tiled(&PALISADE, BAMBOO_PAL_STRIPPED);
    bare.blit(img, at(w::T_STRIPPED), 255);
    bare.turned().blit(img, at(w::T_STRIPPED_LYING), 255);
    Canvas::tiled(&BAMBOO_ENDS, &[('r', 0x2E5420), ('b', 0x86BE56), ('h', 0xC8D890)]).blit(img, at(w::T_RINGS), 255);
    Canvas::tiled(&BAMBOO_ENDS, &[('r', 0x7A6426), ('b', 0xDCC468), ('h', 0xF0E4A8)]).blit(img, at(w::T_STRIPPED_RINGS), 255);
    Canvas::tiled(&TAKE_PLANKS, TAKE_PLANKS_PAL).blit(img, at(w::T_PLANKS), 255);
    Canvas::tiled(&TAKE_MOSAIC, TAKE_MOSAIC_PAL).blit(img, at(w::T_MOSAIC), 255);
    Canvas::tiled(&TAKE_STALK, TAKE_STALK_PAL).blit(img, t::TAKE0 + 15, 255);
    Canvas::cutout(&BAMBOO_SMALL_LEAVES, BAMBOO_LEAF_PAL).blit(img, t::TAKE0 + 14, 255);
    Canvas::cutout(&BAMBOO_LARGE_LEAVES, BAMBOO_LEAF_PAL).blit(img, at(w::T_LEAVES), 255);
    Canvas::cutout(&TAKENOKO_SHOOT, TAKENOKO_PAL).blit(img, at(w::T_SAPLING), 255);
}

/// Le feuillage d'une essence : des touffes claires, des creux sombres, et ce qui la distingue (les fleurs du
/// sakura, les jeunes feuilles du kusu, les feuilles dorees du kaede).
fn foliage(pal: &Pal, essence: u8, seed: u32, res: usize) -> natif::Art {
    use shared::woods as w;
    // Le feuillage seul (sans les fleurs du dessin du sakura), dessine par formules, puis les fleurs de l'essence,
    // dessinees en 32.
    let plain: Vec<String> = LEAVES.iter().map(|r| r.replace(['p', 'q'], "b")).collect();
    let leaves = natif::leaves(&Canvas::from_map(&plain, pal, true, true), res, seed);
    let empty = Canvas { px: vec![0; N * N], wrap: true, locked: Vec::new() };
    let flowers = match essence {
        // Des fleurs ouvertes, le coeur clair.
        w::SAKURA => empty.sprinkle(&[".p.", "pqp", ".p."], pal, 9, seed + 2).sprinkle(&["p"], pal, 14, seed + 3),
        w::KUSU | w::HIRUGI => empty.sprinkle(&["pq", ".p"], pal, 6, seed + 2),
        w::KAEDE => empty.sprinkle(&["p"], pal, 18, seed + 2),
        w::SHIRAKABA | w::YANAGI => empty.sprinkle(&["q"], pal, 14, seed + 2),
        _ => return leaves,
    };
    leaves.over(&natif::Art::from_canvas(&flowers, res))
}

// ---------------------------------------------------------------- constructions japonaises

/// Paroi shoji : papier washi tendu sur un treillis de bois.
const SHOJI: Map = [
    "wwwwwwwwwwwwwwww",
    "wppppwppppwppppw",
    "wppppwppppwppppw",
    "wpppqwpppqwpppqw",
    "wppqqwppqqwppqqw",
    "wwwwwwwwwwwwwwww",
    "wppppwppppwppppw",
    "wppppwppppwppppw",
    "wpppqwpppqwpppqw",
    "wppqqwppqqwppqqw",
    "wwwwwwwwwwwwwwww",
    "wppppwppppwppppw",
    "wppppwppppwppppw",
    "wpppqwpppqwpppqw",
    "wppqqwppqqwppqqw",
    "wwwwwwwwwwwwwwww",
];
const SHOJI_PAL: &Pal = &[('w', 0x5A3A28), ('p', 0xF2E9D8), ('q', 0xE0D4BC)];

/// Tuiles kawara : ecailles bleu-gris en quinconce.
const KAWARA: Map = [
    "jaaaaaajjaaaaaaj",
    "abbbbbbaabbbbbba",
    "abccccbaabccccba",
    "abbbbbbaabbbbbba",
    "jabbbbajjabbbbaj",
    "jjaaaajjjjaaaajj",
    "jjjjjjjjjjjjjjjj",
    "jjjjjjjjjjjjjjjj",
    "aaajjaaaaaajjaaa",
    "bbbaabbbbbbaabbb",
    "ccbaabccccbaabcc",
    "bbbaabbbbbbaabbb",
    "bbajjabbbbajjabb",
    "aajjjjaaaajjjjaa",
    "jjjjjjjjjjjjjjjj",
    "jjjjjjjjjjjjjjjj",
];
const KAWARA_PAL: &Pal = &[('j', 0x2E3440), ('a', 0x4A5366), ('b', 0x66718A), ('c', 0x8C97AE)];

// Palissade de bambou : quatre tiges serrees, les noeuds decales d'une tige a l'autre.
const PALISADE: Map = [
    "lbBblbBblbBblbBb",
    "lbBblbBblnnnlbBb",
    "lbBblbBblbBblbBb",
    "lnnnlbBblbBblbBb",
    "lbBblbBblbBblbBb",
    "lbBblbBblbBblnnn",
    "lbBblnnnlbBblbBb",
    "lbBblbBblbBblbBb",
    "lbBblbBblbBblbBb",
    "lbBblbBblnnnlbBb",
    "lbBblbBblbBblbBb",
    "lnnnlbBblbBblbBb",
    "lbBblbBblbBblbBb",
    "lbBblbBblbBblnnn",
    "lbBblnnnlbBblbBb",
    "lbBblbBblbBblbBb",
];
// Echelle de corde : deux cordes torsadees et quatre barreaux de bois, noues aux cordes.
const ROPE_LADDER: Map = [
    "..rR........rR..",
    "..RRWWWWWWWWRR..",
    "..RRwwwwwwwwRR..",
    "..Rr........Rr..",
    "..rR........rR..",
    "..RRWWWWWWWWRR..",
    "..RRwwwwwwwwRR..",
    "..Rr........Rr..",
    "..rR........rR..",
    "..RRWWWWWWWWRR..",
    "..RRwwwwwwwwRR..",
    "..Rr........Rr..",
    "..rR........rR..",
    "..RRWWWWWWWWRR..",
    "..RRwwwwwwwwRR..",
    "..Rr........Rr..",
];
const LADDER_PAL: &Pal = &[('r', 0xC8A872), ('R', 0x8E7448), ('w', 0x8A5C36), ('W', 0xB8854F)];
// Tatami : paille de jonc tressee en rangs, bordee de deux liseres de tissu (heri).
const TATAMI: Map = [
    "hHaaaaaaaaacaaHh",
    "hHbbbbbbbcbbbbHh",
    "hHaaaaacaaaaaaHh",
    "hHbbbcbbbbbbbbHh",
    "hHacaaaaaaaaaaHh",
    "hHbbbbbbbbbbcbHh",
    "hHaaaaaaaacaaaHh",
    "hHbbbbbbcbbbbbHh",
    "hHaaaacaaaaaaaHh",
    "hHbbcbbbbbbbbbHh",
    "hHcaaaaaaaaaacHh",
    "hHbbbbbbbbbcbbHh",
    "hHaaaaaaacaaaaHh",
    "hHbbbbbcbbbbbbHh",
    "hHaaacaaaaaaaaHh",
    "hHbcbbbbbbbbbbHh",
];
const TATAMI_PAL: &Pal = &[('a', 0xCFC58A), ('b', 0xBDB276), ('c', 0xA69A5E), ('h', 0x2E4A3A), ('H', 0x5B7B64)];

const BENCH_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "accccdccccdcccca",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "adddddddddddddda",
    "accccdccccdcccca",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "adddddddddddddda",
    "accccdccccdcccca",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "acbbbdcbbbdcbbba",
    "aaaaaaaaaaaaaaaa",
];

/// Scie et maillet accroches au flanc de l'etabli.
const TOOLS: Map = [
    "................",
    "................",
    "..ss......hhhh..",
    "..ss......hhhh..",
    "..ss.......tt...",
    "..ss.......tt...",
    "..ss.......tt...",
    "..ss.......tt...",
    "..ss.......tt...",
    "..tt.......tt...",
    "..tt.......tt...",
    "..tt............",
    "................",
    "................",
    "................",
    "................",
];
const TOOLS_PAL: &Pal = &[('s', 0xC8CED8), ('h', 0x8E96A4), ('t', 0x2A1C16)];

/// Gueule du fourneau ; 'f' et 'g' sont le feu (sombres quand il est eteint).
const HEARTH: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....kkkkkkkk....",
    "...kkddddddkk...",
    "...kddddddddk...",
    "...kddffffddk...",
    "...kdffggffdk...",
    "...kdfggggfdk...",
    "...kkkkkkkkkk...",
    "................",
    "................",
    "................",
];
const HEARTH_OFF: &Pal = &[('k', 0x2A2420), ('d', 0x14100E), ('f', 0x1E1814), ('g', 0x2A2018)];
const HEARTH_ON: &Pal = &[('k', 0x2A2420), ('d', 0x4A1C0C), ('f', 0xF08A24), ('g', 0xFFD95A)];

/// Coffre tansu : cedre sombre et ferrures.
const TANSU: Map = [
    "iiaaaaaaaaaaaaii",
    "icccccccccccccci",
    "abbbbbbbbbbbbbba",
    "abbbbbbiibbbbbba",
    "abbbbbbssbbbbbba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "abbbbbbbbbbbbbba",
    "abbbbbbiibbbbbba",
    "abbbbbbssbbbbbba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "ibbbbbbiibbbbbbi",
    "iiaaaaaassaaaaii",
];
/// La face de la moitie de gauche d'un tansu double (vue de face) : ses tiroirs filent vers la droite.
const TANSU_L: Map = [
    "iiaaaaaaaaaaaaaa",
    "iccccccccccccccc",
    "abbbbbbbbbbbbbbb",
    "abbbbbbbbbbbbbbi",
    "abbbbbbbbbbbbbbs",
    "abbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "accccccccccccccc",
    "abbbbbbbbbbbbbbb",
    "abbbbbbbbbbbbbbi",
    "abbbbbbbbbbbbbbs",
    "abbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "accccccccccccccc",
    "ibbbbbbiibbbbbbb",
    "iiaaaaaassaaaaaa",
];
/// La face de la moitie de droite : le reflet de la gauche.
const TANSU_R: Map = [
    "aaaaaaaaaaaaaaii",
    "ccccccccccccccci",
    "bbbbbbbbbbbbbbba",
    "ibbbbbbbbbbbbbba",
    "sbbbbbbbbbbbbbba",
    "bbbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "ccccccccccccccca",
    "bbbbbbbbbbbbbbba",
    "ibbbbbbbbbbbbbba",
    "sbbbbbbbbbbbbbba",
    "bbbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "ccccccccccccccca",
    "bbbbbbbiibbbbbbi",
    "aaaaaassaaaaaaii",
];
/// Le flanc, le dessus et le dessous du tansu : un panneau de bois aux coins ferres.
const TANSU_SIDE: Map = [
    "iiaaaaaaaaaaaaii",
    "icccccccccccccci",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "iaaaaaaaaaaaaaai",
    "iiaaaaaaaaaaaaii",
];
/// Le couvercle du taru : des planches cerclees de fer, sa poignee.
/// Le shodana : sa facade vide, un cadre et six cases (trois en haut, trois en bas, larges de six, cinq et cinq).
const SHODANA_FRONT: Map = [
    "ffffffffffffffff",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fwwwwwwwwwwwwwwf",
    "ffffffffffffffff",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "fkkkkkfkkkkfkkkf",
    "ffffffffffffffff",
];
/// Son cadre, sur les flancs et le dessus.
const SHODANA_RIM: Map = [
    "ffffffffffffffff",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "f..............f",
    "ffffffffffffffff",
];
/// Les livres des cases pleines du shodana (bit `k` pour la case `k`) : des dos de couleurs, de hauteurs inegales,
/// un filet d'or pres du haut.
fn shodana_books(mask: u8) -> Vec<String> {
    let mut rows = vec![vec!['.'; 16]; 16];
    let cols: [(usize, usize); 3] = [(1, 5), (7, 10), (12, 14)];
    let spines = ['r', 'b', 'g', 'y', 'p', 'o'];
    for k in 0..6usize {
        if mask & (1 << k) == 0 {
            continue;
        }
        let (c0, c1) = cols[k % 3];
        let (r0, r1) = if k < 3 { (1, 6) } else { (9, 14) };
        for x in c0..=c1 {
            let top = r0 + (x * 7 + k * 3) % 3;
            let ch = spines[(x * 5 + k) % 6];
            for row in rows.iter_mut().take(r1 + 1).skip(top) {
                row[x] = ch;
            }
            rows[top + 1][x] = 'a';
        }
    }
    rows.into_iter().map(|r| r.into_iter().collect()).collect()
}
/// La table du yumi-shi : dessus, deux fleches empennees en croix.
const YUMISHI_TOP: Map = [
    "................",
    ".w............w.",
    "..ww........ww..",
    "...ss......ss...",
    "....s......s....",
    ".....s....s.....",
    "......s..s......",
    ".......ss.......",
    ".......ss.......",
    "......s..s......",
    ".....s....s.....",
    "....s......s....",
    "...t........t...",
    "..tt........tt..",
    "................",
    "................",
];
/// Sa facade : un yumi (l'arc long) bande, sa corde, sur le bois clair.
const YUMISHI_FRONT: Map = [
    "................",
    "...bb...........",
    "....b.s.........",
    ".....bs.........",
    ".....bs.........",
    "......b.........",
    "......bs........",
    "......gs........",
    "......gs........",
    "......bs........",
    "......b.........",
    ".....bs.........",
    ".....bs.........",
    "....b.s.........",
    "...bb...........",
    "................",
];
/// Le livre ouvert sur le kendai : deux pages de washi, leurs lignes d'encre, la couture au milieu.
const KENDAI_BOOK: Map = [
    "cccccccccccccccc",
    "cwwwwwwbwwwwwwwc",
    "cwiiiiwbwiiiiiwc",
    "cwwwwwwbwwwwwwwc",
    "cwiiiwwbwiiiwwwc",
    "cwwwwwwbwwwwwwwc",
    "cwiiiiwbwiiiiwwc",
    "cwwwwwwbwwwwwwwc",
    "cwiiwwwbwiiiiiwc",
    "cwwwwwwbwwwwwwwc",
    "cwiiiiwbwiiwwwwc",
    "cwwwwwwbwwwwwwwc",
    "cwiiiwwbwiiiiwwc",
    "cwwwwwwbwwwwwwwc",
    "cwwwwwwbwwwwwwwc",
    "cccccccccccccccc",
];
/// La tablette du kendai, vue de dessus : un cadre de bois sombre, la planche claire.
const KENDAI_TOP: Map = [
    "dddddddddddddddd",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "d..............d",
    "dddddddddddddddd",
];
/// La kajiba : le dessus, une plaque d'acier (l'enclume) dans un cadre de bois sombre, ses rivets aux coins.
const KAJIBA_TOP: Map = [
    "wwwwwwwwwwwwwwww",
    "wddddddddddddddw",
    "wdrkkkkkkkkkkrdw",
    "wdkiiiiiiiiiikdw",
    "wdkiIIIIIIIIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIiiiiiiIikdw",
    "wdkiIIIIIIIIikdw",
    "wdkiiiiiiiiiikdw",
    "wdrkkkkkkkkkkrdw",
    "wddddddddddddddw",
    "wwwwwwwwwwwwwwww",
];
/// Ses flancs : des sangles de fer sur le bois, haut et bas.
const KAJIBA_SIDE: Map = [
    "kkkkkkkkkkkkkkkk",
    "kIkkkkkkkkkkkkIk",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "kIkkkkkkkkkkkkIk",
    "kkkkkkkkkkkkkkkk",
];
/// L'ishikiri-dai : le dessus, une dalle de pierre cerclee de hinoki, fendue au milieu pour la lame.
const ISHIKIRI_TOP: Map = [
    "wwwwwwwwwwwwwwww",
    "wbbbbbbbbbbbbbbw",
    "wbaabaabbaabaabw",
    "wbaaaaaaaaaaaabw",
    "wbbaaaaaaaaaabbw",
    "wbaaaaaaaaaaaabw",
    "wbaaaaaaaaaaaabw",
    "wbaaakkkkkkaaabw",
    "wbaaakkkkkkaaabw",
    "wbaaaaaaaaaaaabw",
    "wbaaaaaaaaaaaabw",
    "wbbaaaaaaaaaabbw",
    "wbaaaaaaaaaaaabw",
    "wbaabaabbaabaabw",
    "wbbbbbbbbbbbbbbw",
    "wwwwwwwwwwwwwwww",
];
/// Le flanc : le rebord de pierre en haut, le bati de hinoki dessous, aux coins ferres.
const ISHIKIRI_SIDE: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "iiwwwwwwwwwwwwii",
    "iwwdwwwwwwwwdwwi",
    "wwwdwwwwwwwwdwww",
    "wwwdwwwwwwwwdwww",
    "wwwdwwwwwwwwdwww",
    "iwwdwwwwwwwwdwwi",
    "iiddddddddddddii",
];
/// La lame de la scie, qui sort de la fente : la moitie haute d'un disque d'acier dente, son moyeu au ras de la
/// pierre ; dessinee deux fois plus haute que large, comme le plan qui la montre (quatorze seiziemes sur sept).
const ISHIKIRI_SAW: Map = [
    "................",
    ".....t.ss.t.....",
    "....tsssssst....",
    "....ssssssss....",
    "...ssssssssss...",
    "..tsssssssssst..",
    "..sssssllsssss..",
    ".tsssllllllssst.",
    "..sssllllllsss..",
    ".sssllllllllsss.",
    ".sssllllllllsss.",
    ".ssslllhhlllsss.",
    "tsslllhhhhlllsst",
    "tsslllhhhhlllsst",
    "tsslllhhhhlllsst",
    "tsslllhhhhlllsst",
];
/// Le tatara : la bouche du foyer et, en bas, les trois tuyeres des soufflets.
const TATARA_FRONT: Map = [
    "................",
    "................",
    "................",
    "................",
    ".....kkkkkk.....",
    "....kddddddk....",
    "....kdffffdk....",
    "....kdfggfdk....",
    "....kdfggfdk....",
    "....kkkkkkkk....",
    "................",
    "................",
    "..kk...kk...kk..",
    "..kd...kd...kd..",
    "................",
    "................",
];
/// Le dessus du tatara : une plaque de fer rivetee, l'event au milieu.
const TATARA_TOP: Map = [
    "iiiiiiiiiiiiiiii",
    "iIiiiiiiiiiiiiIi",
    "iiaaaaaaaaaaaaii",
    "iiabbbbbbbbbbaii",
    "iiabbbbbbbbbbaii",
    "iiabbbkkkkbbbaii",
    "iiabbkkddkkbbaii",
    "iiabbkddddkbbaii",
    "iiabbkddddkbbaii",
    "iiabbkkddkkbbaii",
    "iiabbbkkkkbbbaii",
    "iiabbbbbbbbbbaii",
    "iiabbbbbbbbbbaii",
    "iiaaaaaaaaaaaaii",
    "iIiiiiiiiiiiiiIi",
    "iiiiiiiiiiiiiiii",
];
const TARU_TOP: Map = [
    "iiiiiiiiiiiiiiii",
    "iaaaaaaaaaaaaaai",
    "iabbbbbbbbbbbbai",
    "iabbbbsssbbbbbai",
    "iaaaaaaaaaaaaaai",
    "iabbbbbbbbbbbbai",
    "iabbbbbbbbbbbbai",
    "iaaaaaaaaaaaaaai",
    "iabbbbbbbbbbbbai",
    "iabbbbbbbbbbbbai",
    "iaaaaaaaaaaaaaai",
    "iabbbbbbbbbbbbai",
    "iabbbbbbbbbbbbai",
    "iaaaaaaaaaaaaaai",
    "iaaaaaaaaaaaaaai",
    "iiiiiiiiiiiiiiii",
];
/// Le taru ouvert : son bord, et le noir dedans.
const TARU_OPEN: Map = [
    "iiiiiiiiiiiiiiii",
    "iaaaaaaaaaaaaaai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iajjjjjjjjjjjjai",
    "iaaaaaaaaaaaaaai",
    "iiiiiiiiiiiiiiii",
];
/// Le flanc du taru : des douelles et deux cercles de fer cloutes.
const TARU_SIDE: Map = [
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "iiiiiiiiiiiiiiii",
    "isiiiiisiiiiiisi",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
    "isiiiiisiiiiiisi",
    "iiiiiiiiiiiiiiii",
    "cbbacbbacbbacbba",
    "cbbacbbacbbacbba",
];
/// Le fond du taru : des planches.
const TARU_BOTTOM: Map = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "acccccccccccccca",
    "acccccccccccccca",
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "acccccccccccccca",
    "aaaaaaaaaaaaaaaa",
];
const TANSU_PAL: &Pal = &[('a', 0x3E2A20), ('b', 0x5A3E2E), ('c', 0x74523C), ('i', 0x2A2C33), ('s', 0x8E96A4)];

/// Lanterne andon : cadre de bois, papier eclaire de l'interieur.
const ANDON: Map = [
    "wwwwwwwwwwwwwwww",
    "wppppppwwppppppw",
    "wppppppwwppppppw",
    "wppqqppwwppqqppw",
    "wpqqqqpwwpqqqqpw",
    "wppqqppwwppqqppw",
    "wppppppwwppppppw",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wppppppwwppppppw",
    "wppqqppwwppqqppw",
    "wpqqqqpwwpqqqqpw",
    "wppqqppwwppqqppw",
    "wppppppwwppppppw",
    "wppppppwwppppppw",
    "wwwwwwwwwwwwwwww",
];
const ANDON_OFF: &Pal = &[('w', 0x3E2A20), ('p', 0xB9AD94), ('q', 0xA39780)];
const ANDON_ON: &Pal = &[('w', 0x3E2A20), ('p', 0xFFE9A8), ('q', 0xFFF8DC)];

/// Baril de feux d'artifice.
const HANABI: Map = [
    "rrrrrrrrrrrrrrrr",
    "rsrrrrrrrrrrrrsr",
    "rrrrrrrrrrrrrrrr",
    "dddddddddddddddd",
    "wwwwwwwwwwwwwwww",
    "wwwwwwkwwkwwwwww",
    "wwwwwkkkkkkwwwww",
    "wwwwwwkwwkwwwwww",
    "wwwwwkkkkkkwwwww",
    "wwwwwwkwwkwwwwww",
    "wwwwwwwwwwwwwwww",
    "dddddddddddddddd",
    "rrrrrrrrrrrrrrrr",
    "rsrrrrrrrrrrrrsr",
    "rrrrrrrrrrrrrrrr",
    "qqqqqqqqqqqqqqqq",
];
const HANABI_PAL: &Pal = &[('r', 0xC8382A), ('s', 0xE86A4A), ('d', 0x7A1E18), ('w', 0xF2E9D8), ('k', 0x2A2420), ('q', 0x9A2A20)];

/// Futon indigo a petits motifs, oreiller blanc.
const FUTON: Map = [
    "wwwwwiiiiiiiiiii",
    "wqqqwiiiwiiiwiii",
    "wqqqwiiwiwiwiwii",
    "wqqqwiiiwiiiwiii",
    "wqqqwiiiiiiiiiii",
    "wqqqwiwiiiwiiiwi",
    "wqqqwwiwiwiwiwiw",
    "wqqqwiwiiiwiiiwi",
    "wqqqwiiiiiiiiiii",
    "wqqqwiiiwiiiwiii",
    "wqqqwiiwiwiwiwii",
    "wqqqwiiiwiiiwiii",
    "wqqqwiiiiiiiiiii",
    "wqqqwiwiiiwiiiwi",
    "wqqqwwiwiwiwiwiw",
    "wwwwwiwiiiwiiiwi",
];
const FUTON_PAL: &Pal = &[('w', 0xF2EEE4), ('q', 0xDAD4C6), ('i', 0x2B3A67)];

const FUR: Map = [
    "bbcbbbbbbcbbbbbb",
    "bcbbbabbcbbbbabb",
    "bbbbabbbbbbbabbb",
    "bbbbbbbcbbbbbbbc",
    "cbbbbbcbbbbbbbcb",
    "bbbabbbbbbabbbbb",
    "bbabbbbbbabbbcbb",
    "bbbbbcbbbbbbcbbb",
    "bbbbcbbbbbbbbbbb",
    "abbbbbbbabbbbbba",
    "bbbbbbbabbbcbbab",
    "bbcbbbbbbbcbbbbb",
    "bcbbbbabbbbbbbbb",
    "bbbbbabbbbbbbcbb",
    "bbbbbbbbbcbbcbbb",
    "bbbbbbbbcbbbbbbb",
];
const FUR_PAL: &Pal = &[('a', 0xB79C7C), ('b', 0xCDB596), ('c', 0xE2CFB4)];

/// Portail de l'Abime : un torii vermillon sur fond de nuit.
const TORII: Map = [
    "dddddddddddddddd",
    "drrrrrrrrrrrrrrd",
    "ddrrrrrrrrrrrrdd",
    "ddddrrddddrrdddd",
    "ddrrrrrrrrrrrrdd",
    "ddddrrddddrrdddd",
    "ddddrrdppdrrdddd",
    "ddddrrpppprrdddd",
    "ddddrrpqqprrdddd",
    "ddddrrpqqprrdddd",
    "ddddrrpppprrdddd",
    "ddddrrdppdrrdddd",
    "ddddrrddddrrdddd",
    "ddddrrddddrrdddd",
    "dddkrrkddkrrkddd",
    "dddddddddddddddd",
];
const TORII_PAL: &Pal = &[('d', 0x1E1830), ('r', 0xC8382A), ('p', 0x8A3AD0), ('q', 0xD8A0FF), ('k', 0x7A1E18)];

/// Portail du Zenith : pleine lune et etoiles.
const MOON_GATE: Map = [
    "tttttttttttttttt",
    "tnnnnnnnnnnnnnnt",
    "tnnsnnnnnnnnnsnt",
    "tnnnnnmmmmnnnnnt",
    "tnnnnmmmmmmnnnnt",
    "tnnnmmmmmwmmnnnt",
    "tnsnmmmmmmmmnnnt",
    "tnnnmmwmmmmmnnnt",
    "tnnnmmmmmmmmnsnt",
    "tnnnmmmmmwmmnnnt",
    "tnnnnmmmmmmnnnnt",
    "tnnnnnmmmmnnnnnt",
    "tnsnnnnnnnnnnnnt",
    "tnnnnnnnnnnsnnnt",
    "tnnnnnnnnnnnnnnt",
    "tttttttttttttttt",
];
const MOON_PAL: &Pal = &[('t', 0x3FA89A), ('n', 0x1A2450), ('s', 0xF2EEE4), ('m', 0xF4E8B0), ('w', 0xD9C98A)];

const STEEL: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccba",
    "acbbbbbbbbbbbbda",
    "acbsbbbbbbbbsbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbsbbbbbbbbsbda",
    "acbbbbbbbbbbbbda",
    "abddddddddddddda",
    "aaaaaaaaaaaaaaaa",
];
const STEEL_PAL: &Pal = &[('a', 0x5A606B), ('b', 0xB8BEC8), ('c', 0xDCE0E6), ('d', 0x8E96A4), ('s', 0x6B727E)];
/// Minerais bruts et charbon en bloc : des mottes serrees, le metal qui affleure.
const RAW: Map = [
    "bbcbbabbbcbbbabb",
    "bccbaabbccbbaabb",
    "babbbdbbbbaabbcb",
    "aabbddbbcbbbbccb",
    "bbbbbbbccbbdbbbb",
    "bcbaabbbbbddbabb",
    "ccbbabbdbbbbbaab",
    "bbbbbbddbbcbbbbb",
    "babbcbbbbccbbdbb",
    "aabccbbabbbbddbb",
    "bbbbbbaabbabbbbc",
    "bdbbbbbbbaabbbcc",
    "ddbbcbbdbbbbbbbb",
    "bbbccbddbbcbaabb",
    "babbbbbbbccbbabb",
    "bbabbcbbbbbbbbbd",
];
const RAW_IRON_PAL: &Pal = &[('a', 0x7A6252), ('b', 0xA88A74), ('c', 0xC8AA92), ('d', 0xE8C8A8)];
const RAW_GOLD_PAL: &Pal = &[('a', 0x8A6A1E), ('b', 0xC89A2E), ('c', 0xE8BE4A), ('d', 0xFFE38A)];
const RAW_COPPER_PAL: &Pal = &[('a', 0x6E3E2A), ('b', 0xA8603E), ('c', 0xD8825A), ('d', 0x5FB898)];
const COAL_BLOCK_PAL: &Pal = &[('a', 0x16171C), ('b', 0x24262E), ('c', 0x363944), ('d', 0x4C505B)];
const GOLD_BLOCK_PAL: &Pal = &[('a', 0xA87A1E), ('b', 0xF2C640), ('c', 0xFFE38A), ('d', 0xD09A28), ('s', 0xB8861E)];
const DIAMOND_BLOCK_PAL: &Pal = &[('a', 0x2B8E8A), ('b', 0x6FE0D8), ('c', 0xC0F8F2), ('d', 0x48BCB6), ('s', 0x3AA09A)];
/// Le gunjo (le lapis-lazuli) : l'outremer des peintres, un bleu profond aux eclats plus clairs.
const GUNJO_PAL: &Pal = &[('o', 0x2F55C0), ('h', 0x86A8F4), ('k', 0x182C74)];
const GUNJO_BLOCK_PAL: &Pal = &[('a', 0x152768), ('b', 0x2A4DB5), ('c', 0x6C92EA), ('d', 0x1F3A90), ('s', 0x1B327E)];
/// L'akagane (le cuivre) : orange vif, quelques taches de vert-de-gris.
const COPPER_PAL: &Pal = &[('o', 0xE07A4E), ('h', 0x6FC8A8), ('k', 0x7A3A22)];

// ---- L'akagane ouvrage (shared::copper) : chaque dessin, peint dans les quatre patines.
/// Bloc d'akagane : une plaque biseautee, rivetee aux coins.
const COPPER_PLATE: Map = [
    "cccccccccccccccc",
    "cbbbbbbbbbbbbbbd",
    "cbsbbbbbbbbbbsbd",
    "cbbbbbbbbbbbbbbd",
    "cbbbbbcbbbbbbbbd",
    "cbbbbbbbbbbbbbbd",
    "cbbbbbbbbbbcbbbd",
    "cbbbbbbbbbbbbbbd",
    "cbbbcbbbbbbbbbbd",
    "cbbbbbbbbbbbbbbd",
    "cbbbbbbbbcbbbbbd",
    "cbbbbbbbbbbbcbbd",
    "cbbbbcbbbbbbbbbd",
    "cbsbbbbbbbbbbsbd",
    "cbbbbbbbbbbbbbbd",
    "cddddddddddddddd",
];
/// Akagane taille : quatre briques de metal.
const COPPER_CUT: Map = [
    "cccccccdcccccccd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "dddddddaddddddda",
    "cccccccdcccccccd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "cbbbbbbdcbbbbbbd",
    "dddddddaddddddda",
];
/// Akagane cisele : un mon en losange (hishi) frappe dans le metal.
const COPPER_CHISELED: Map = [
    "cccccccccccccccc",
    "ccccccccccccccda",
    "ccbbbbbbbbbbbbda",
    "ccbbbbbaabbbbbda",
    "ccbbbbaccabbbbda",
    "ccbbbacbbcabbbda",
    "ccbbacbaabcabbda",
    "ccbacbaccabcabda",
    "ccbacbaccabcabda",
    "ccbbacbaabcabbda",
    "ccbbbacbbcabbbda",
    "ccbbbbaccabbbbda",
    "ccbbbbbaabbbbbda",
    "ccbbbbbbbbbbbbda",
    "cdddddddddddddda",
    "caaaaaaaaaaaaaaa",
];
/// Grille d'akagane : des barreaux autour de jours carres.
const COPPER_GRATE_MAP: Map = [
    "acccacccacccaccc",
    "c..dc..dc..dc..d",
    "c..dc..dc..dc..d",
    "cdddcdddcdddcddd",
    "acccacccacccaccc",
    "c..dc..dc..dc..d",
    "c..dc..dc..dc..d",
    "cdddcdddcdddcddd",
    "acccacccacccaccc",
    "c..dc..dc..dc..d",
    "c..dc..dc..dc..d",
    "cdddcdddcdddcddd",
    "acccacccacccaccc",
    "c..dc..dc..dc..d",
    "c..dc..dc..dc..d",
    "cdddcdddcdddcddd",
];
/// Ampoule d'akagane : une fenetre a croisillons (kumiko), le temoin du ki au milieu.
const COPPER_BULB_MAP: Map = [
    "cccccccccccccccc",
    "cbbbbbbbbbbbbbda",
    "cbaaaaaaaaaaaada",
    "cballllaallllada",
    "cbalwwlaawwllada",
    "cbalwllaawlllada",
    "cballllaallllada",
    "cbaaaaavvaaaaada",
    "cbaaaaavvaaaaada",
    "cbalwwlaawwllada",
    "cbalwllaawlllada",
    "cballllaallllada",
    "cballllaallllada",
    "cbaaaaaaaaaaaada",
    "cdddddddddddddda",
    "caaaaaaaaaaaaaaa",
];
/// Les quatre patines (neuf, terni, patine, rokusho) : contour, fond, reflet, ombre, rivet, tache de vert-de-gris.
pub(crate) const COPPER_AGES: [[u32; 6]; 4] = [
    [0x7A3A22, 0xD9774A, 0xF4A67A, 0xA9522F, 0x8E4528, 0xE88A5C],
    [0x6A4A42, 0xB08472, 0xD3A893, 0x8B6558, 0x5E7F6E, 0x79B394],
    [0x3F5F50, 0x6E9C82, 0x98C4A8, 0x557D68, 0x9A6A54, 0x5FB596],
    [0x2A6658, 0x4FAE97, 0x84D9C2, 0x3A8C7A, 0x2F7A69, 0x6CCDB5],
];

/// Les huit tuiles de chaque patine : bloc, taille, cisele, grille, puis l'ampoule eteinte, allumee, eteinte et
/// alimentee, allumee et alimentee (le temoin violet du ki).
fn copper_tiles(img: &mut Img) {
    for age in 0..4usize {
        let [a, b, c, d, s, g] = COPPER_AGES[age];
        let pal: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('d', d), ('s', s), ('g', g)];
        let base = t::COPPER0 + age as u16 * 8;
        let seed = 180 + age as u32 * 10;
        let specks = [0, 6, 14, 10][age];
        let patina = |cv: Canvas, k: u32| if specks > 0 { cv.lock(&pal, "a").sprinkle(&["g"], &pal, specks, seed + k) } else { cv };
        patina(Canvas::tiled(&COPPER_PLATE, &pal), 0).blit(img, base, 255);
        patina(Canvas::tiled(&COPPER_CUT, &pal), 1).blit(img, base + 1, 255);
        patina(Canvas::tiled(&COPPER_CHISELED, &pal), 2).blit(img, base + 2, 255);
        // La grille garde ses jours : pas de taches, qui les boucheraient.
        Canvas::tiled(&COPPER_GRATE_MAP, &pal).blit(img, base + 3, 255);
        for k in 0..4u16 {
            let (lit, powered) = (k & 1 == 1, k & 2 == 2);
            let glass = if lit { 0xFFD27A } else { 0x5C3B26 };
            let mut bp = pal.clone();
            bp.push(('l', glass));
            bp.push(('w', if lit { 0xFFF4CC } else { 0x7A5236 }));
            bp.push(('v', if powered { 0xB48CFF } else { glass }));
            Canvas::tiled(&COPPER_BULB_MAP, &bp).blit(img, base + 4 + k, 255);
        }
    }
}

/// Koshi : des barreaux de deux pixels, tenus par deux traverses (nuki).
const KOSHI: Map = [
    ".cd..cd..cd..cd.",
    "cccccccccccccccc",
    "dddddddddddddddd",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    ".cd..cd..cd..cd.",
    "cccccccccccccccc",
    "dddddddddddddddd",
    ".cd..cd..cd..cd.",
];
/// Kusari debout : un maillon de face, un maillon de profil, au milieu de la tuile (la chaine en prend trois
/// pixels de large).
const KUSARI_V: Map = [
    ".......cd.......",
    "......cbbd......",
    "......c..d......",
    "......c..d......",
    "......cbbd......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    "......cbbd......",
    "......c..d......",
    "......c..d......",
    "......cbbd......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
];
/// Kusari couche : les memes maillons, en travers.
const KUSARI_H: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".cccc....cccc...",
    "cb..bccccb..bccc",
    "db..bddddb..bddd",
    ".dddd....dddd...",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
/// Tsuri-doro vu de face : l'anse, le toit evase, le foyer et ses jours. Les boites du modele en decoupent le corps
/// (colonnes 5 a 10 des lignes 8 a 15) et le chapeau (colonnes 6 a 9 des lignes 6 a 8) ; l'avant-toit deborde
/// pour l'icone.
const TSURIDORO: Map = [
    "................",
    "................",
    ".......aa.......",
    "......a..a......",
    "......a..a......",
    ".......aa.......",
    "......acda......",
    "....acbbbbda....",
    "...aaaaaaaaaa...",
    ".....abllba.....",
    ".....alffla.....",
    ".....alffla.....",
    ".....alffla.....",
    ".....abllba.....",
    ".....acbbda.....",
    ".....aaaaaa.....",
];
/// Hiraishin debout, pour son icone : la pointe, la tige, une bague.
const HIRAISHIN: Map = [
    ".......cd.......",
    "......cbbd......",
    "......cbbd......",
    "......adda......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    "......cbbd......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
    ".......cd.......",
];

/// Koshi, kusari, tsuri-doro et icone du hiraishin, pour chaque patine ; puis ceux de fer et le bonbori a flamme
/// verte.
fn metalwork_tiles(img: &mut Img) {
    let lantern = |metal: &[(char, u32)], glow: u32, flame: u32| -> Vec<(char, u32)> {
        let mut p = metal.to_vec();
        p.push(('l', glow));
        p.push(('f', flame));
        p
    };
    for age in 0..4usize {
        let [a, b, c, d, _, _] = COPPER_AGES[age];
        let pal: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('d', d)];
        let base = t::COPPER1 + age as u16 * 5;
        Canvas::tiled(&KOSHI, &pal).blit(img, base, 255);
        Canvas::tiled(&KUSARI_V, &pal).blit(img, base + 1, 255);
        Canvas::tiled(&KUSARI_H, &pal).blit(img, base + 2, 255);
        Canvas::tiled(&TSURIDORO, &lantern(&pal, 0x6FE3A8, 0xD9FFE9)).blit(img, base + 3, 255);
        Canvas::tiled(&HIRAISHIN, &pal).blit(img, base + 4, 255);
    }
    Canvas::tiled(&KOSHI, STEEL_PAL).blit(img, t::IRON_BARS, 255);
    Canvas::tiled(&KUSARI_V, STEEL_PAL).blit(img, t::IRON_CHAIN, 255);
    Canvas::tiled(&KUSARI_H, STEEL_PAL).blit(img, t::IRON_CHAIN_SIDE, 255);
    Canvas::tiled(&TSURIDORO, &lantern(STEEL_PAL, 0xFFC45A, 0xFFF1B8)).blit(img, t::LANTERN, 255);
    Canvas::tiled(&BONBORI, &[('k', 0xB86A3C), ('y', 0xDFF5E6), ('f', 0x3FD98C), ('t', 0x5A3A28)]).blit(img, t::COPPER_TORCH, 255);
}

/// Porte fusuma, moitie haute : le ciel de papier, le soleil rouge, un nuage, et les sommets a l'encre qui
/// descendent sur la moitie basse.
const FUSUMA_TOP: Map = [
    "wwwwwwwwwwwwwwww",
    "wppppppppppppppw",
    "wppppppppppppppw",
    "wpppppppppprrppw",
    "wppppppppprrrrpw",
    "wppppppppprrrrpw",
    "wpppppppppprrppw",
    "wpqqqqqppppppppw",
    "wpppppppqqqqqppw",
    "wppppppppppppppw",
    "wppppppppppppppw",
    "wpppkppppppppppw",
    "wppkkkpppppppkpw",
    "wpkkkkkpppppkkkw",
    "wkkkkkkkpppkkkkw",
    "wkkkkkkkkpkkkkkw",
];
/// Porte fusuma, moitie basse : le pied des montagnes, la brume, le hikite (la prise du doigt), des roseaux et
/// la plinthe.
const FUSUMA: Map = [
    "whkkkkkkkkkkkkhw",
    "wqqqqqqqqqqqqqqw",
    "wppppppppppppppw",
    "wppppppppppppppw",
    "wppppppppppppppw",
    "wppppppppppppppw",
    "wpppppppppphhppw",
    "wppppppppphqqhpw",
    "wpppppppppphhppw",
    "wppppppppppppppw",
    "wpkppkpppppppkpw",
    "wpkpkkppkpppkkpw",
    "wqkqkkqqkqqqkkqw",
    "wqqqqqqqqqqqqqqw",
    "wwwwwwwwwwwwwwww",
    "whhhhhhhhhhhhhhw",
];
const FUSUMA_PAL: &Pal = &[('w', 0x3E2A20), ('p', 0xF2E9D8), ('q', 0xDDD2BE), ('k', 0x6B727E), ('r', 0xC8382A), ('h', 0x2A2420)];
/// Porte de kura (le fer des entrepots), moitie haute : plaques rivetees, un judas a barreau.
const KURA_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "acbbbaaaaaabbbda",
    "acbbba.aa.abbbda",
    "acbbba.aa.abbbda",
    "acbbbaaaaaabbbda",
    "acbbbbbbbbbbbbda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
];
/// Porte de kura, moitie basse : une bande, la plaque de la serrure, les rivets du bas.
const KURA: Map = [
    "acbbbbbbbbbbbbda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbaaabda",
    "acbbbbbbbbacabda",
    "acbbbbbbbbasabda",
    "acbbbbbbbbaaabda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "acsbbbbbbbbbbsda",
    "aaaaaaaaaaaaaaaa",
];
/// Porte d'akagane, moitie haute : une fenetre a croisillons (kumiko) a jour, puis la tole.
const AKAGANE_DOOR_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccda",
    "acaaaaaaaaaaaada",
    "aca....dd....ada",
    "aca....dd....ada",
    "acaddddddddddada",
    "aca....dd....ada",
    "aca....dd....ada",
    "acaaaaaaaaaaaada",
    "acbbbbbbbbbbbbda",
    "acbsbbbbbbbbsbda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
];
/// Porte d'akagane, moitie basse : un panneau en relief, la poignee, les rivets du bas.
const AKAGANE_DOOR: Map = [
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acbccccccccccbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbsdbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbbdbda",
    "acbcbbbbbbbbdbda",
    "acbddddddddddbda",
    "acbbbbbbbbbbbbda",
    "acsbbbbbbbbbbsda",
    "acbbbbbbbbbbbbda",
    "aaaaaaaaaaaaaaaa",
];
/// Trappe d'akagane : quatre jours dans la tole, un rivet au milieu.
const AKAGANE_TRAP: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccda",
    "acbbbbbbbbbbbbda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acbbbbbssbbbbbda",
    "acbbbbbssbbbbbda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acb....bb....bda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "aaaaaaaaaaaaaaaa",
];
/// Trappe de kura : une tole percee de petits jours.
const KURA_TRAP: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccda",
    "acbbbbbbbbbbbbda",
    "acb..bb..bb..bda",
    "acb..bb..bb..bda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acb..bb..bb..bda",
    "acb..bb..bb..bda",
    "acbbbbbbbbbbbbda",
    "acbbbbbbbbbbbbda",
    "acb..bb..bb..bda",
    "acb..bb..bb..bda",
    "acbbbbbbbbbbbbda",
    "adddddddddddddda",
    "aaaaaaaaaaaaaaaa",
];
/// Age-buta (la trappe de plancher) : trois planches, deux traverses, le trou ou passe le doigt.
const AGEBUTA: Map = [
    "aaaaaaaaaaaaaaaa",
    "acbbdacbbdacbbda",
    "acbbdacbbdacbbda",
    "acccccccccccccca",
    "adddddddddddddda",
    "acbbdacbbdacbbda",
    "acbbdacbbdacbbda",
    "acbbdac..dacbbda",
    "acbbdac..dacbbda",
    "acbbdacbbdacbbda",
    "acbbdacbbdacbbda",
    "acccccccccccccca",
    "adddddddddddddda",
    "acbbdacbbdacbbda",
    "acbbdacbbdacbbda",
    "aaaaaaaaaaaaaaaa",
];
const AGEBUTA_PAL: &Pal = &[('a', 0x5A3A22), ('b', 0xA8763E), ('c', 0xC89458), ('d', 0x8A5E30)];

/// Le visage sculpte dans la kabocha : deux yeux et un grand sourire ; `o` la chair, `k` le creux (eteint ou
/// eclaire par la lanterne).
const KABOCHA_FACE: Map = [
    "dddddddddddddddd",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dgokkogdgokkogdG",
    "dgkkkkgdgkkkkgdG",
    "dgokkogdgokkogdG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dgokggdggGggkogG",
    "dggokkkkkkkkogdG",
    "dggGokkkkkkogdgG",
    "dggGggookkoogdgG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dddddddddddddddd",
];

/// Le tansu d'akagane de chaque patine, et le visage de la kabocha sculptee, eteint et allume.
/// Une couleur assombrie (k < 1) ou eclaircie vers le blanc (k > 1).
fn tone(c: u32, k: f32) -> u32 {
    let ch = |shift: u32| {
        let v = ((c >> shift) & 0xFF) as f32;
        let v = if k < 1.0 { v * k } else { v + (255.0 - v) * (k - 1.0) };
        (v.round().clamp(0.0, 255.0) as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

/// Melange de deux couleurs : la part `k` de la seconde.
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |shift: u32| {
        let (x, y) = (((a >> shift) & 0xFF) as f32, ((b >> shift) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

/// La fourrure teinte, sur la quatrieme page : le pelage du tanuki, une teinte par couleur (la blanche comprise).
// ---- Les petites fleurs (`shared::flowers`), dans l'ordre de leur plage.
/// Tanpopo : une houppe jaune, les feuilles dentelees au pied.
const F_TANPOPO: Map = [
    "................",
    "................",
    "................",
    ".....yyyyy......",
    "....yyYyyyy.....",
    "...yyYYoYYyy....",
    "...yyYoooYyy....",
    "...yyYYoYYyy....",
    "....yyyYyyy.....",
    ".....yyyyy......",
    ".......g........",
    ".......g........",
    "..l....g...l....",
    "..ll...g..ll....",
    "...ll..g.ll.....",
    "....lllglll.....",
];
const F_TANPOPO_PAL: &Pal = &[('y', 0xF2C230), ('Y', 0xF8DA5A), ('o', 0xD89A18), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Tanpopo doree : la meme, d'or, qui scintille.
const F_KIN_TANPOPO: Map = [
    "................",
    "..w.........w...",
    "................",
    ".....yyyyy......",
    "....yyYyyyy..w..",
    "...yyYYoYYyy....",
    "...yyYoooYyy....",
    "...yyYYoYYyy....",
    "....yyyYyyy.....",
    ".w...yyyyy......",
    ".......g........",
    ".......g........",
    "..l....g...l....",
    "..ll...g..ll....",
    "...ll..g.ll.....",
    "....lllglll.....",
];
const F_KIN_TANPOPO_PAL: &Pal = &[('y', 0xE0A818), ('Y', 0xFFE680), ('o', 0xB07A08), ('w', 0xFFF6C0), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Kakitsubata : l'iris des marais, ses feuilles en lames.
const F_KAKITSUBATA: Map = [
    "................",
    "......b.........",
    ".....bBb........",
    "..b..bBb..b.....",
    "..bb.bwb.bb.....",
    "...bbBwBbb......",
    "....bBBBb.......",
    ".....bBb........",
    "...l..g..l......",
    "...l..g..l......",
    "...ll.g.ll......",
    "....l.g.l.......",
    "....l.g.l.......",
    "....llgll.......",
    ".....lgl........",
    ".....lgl........",
];
const F_KAKITSUBATA_PAL: &Pal = &[('b', 0x5A8FD8), ('B', 0x8AB8F0), ('w', 0xF4F0D0), ('g', 0x4E8A3A), ('l', 0x3F7F3A)];
/// Azami : le chardon, sa houppe magenta sur une coupe verte.
const F_AZAMI: Map = [
    "................",
    "................",
    "....m.m.m.......",
    "...m.mmm.m......",
    "....mMMMm.......",
    "...mmMMMmm......",
    "....mMMMm.......",
    "....ggggg.......",
    ".....ggg........",
    "......g.........",
    "..l...g...l.....",
    "..ll..g..ll.....",
    "...ll.g.ll......",
    "....l.g.l.......",
    "......g.........",
    "......g.........",
];
const F_AZAMI_PAL: &Pal = &[('m', 0xB83AA8), ('M', 0xD46CC8), ('g', 0x4E8A3A), ('l', 0x6E9A58)];
/// Nazuna : de minuscules fleurs blanches, des fruits en coeur le long de la tige.
const F_NAZUNA: Map = [
    "................",
    "......w.w.......",
    ".....wwwww......",
    "......wgw.......",
    ".......g........",
    ".....p.g........",
    "......pg.p......",
    ".......gp.......",
    "....p..g........",
    ".....p.g.p......",
    ".......gp.......",
    ".......g........",
    "..l....g....l...",
    "..ll...g...ll...",
    "...llllglll.....",
    "....lllglll.....",
];
const F_NAZUNA_PAL: &Pal = &[('w', 0xF2F2EC), ('p', 0x8DBA5A), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Tsubaki : le camelia rouge, ses feuilles sombres et luisantes.
const F_TSUBAKI: Map = [
    "................",
    "................",
    ".....rrrr.......",
    "....rRRRRr......",
    "...rRRyyRRr.....",
    "...rRyyyyRr.....",
    "...rRRyyRRr.....",
    "....rRRRRr......",
    ".....rrrr.......",
    "...dd.g.dd......",
    "..dddDgDddd.....",
    "...ddDgDdd......",
    ".......g........",
    ".......g........",
    ".......g........",
    ".......g........",
];
const F_TSUBAKI_PAL: &Pal = &[('r', 0xB01E28), ('R', 0xD8343C), ('y', 0xF0D040), ('d', 0x1F5A2E), ('D', 0x2E7A3E), ('g', 0x4E8A3A)];
/// Oniyuri : le lis tigre, orange tachete, aux petales retrousses.
const F_ONIYURI: Map = [
    "................",
    "..o.......o.....",
    "..oo.....oo.....",
    "...oo.k.oo......",
    "...oOOOOOo......",
    "..ooOkOOkOoo....",
    ".o..oOOOOo..o...",
    ".....oOOo.......",
    "......kk........",
    ".......g........",
    "....l..g..l.....",
    ".....l.g.l......",
    "......lgl.......",
    ".......g........",
    "......lgl.......",
    ".......g........",
];
const F_ONIYURI_PAL: &Pal = &[('o', 0xE8681A), ('O', 0xF5913A), ('k', 0x5A2A1A), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Shirayuri : le lis blanc en trompette.
const F_SHIRAYURI: Map = [
    "................",
    "....w.....w.....",
    "....ww...ww.....",
    ".....wwWwww.....",
    "......wWWw......",
    ".....wwyWww.....",
    "....w.wWWw.w....",
    "......wWWw......",
    ".......ww.......",
    ".......g........",
    "...l...g...l....",
    "....l..g..l.....",
    ".....l.g.l......",
    "......lgl.......",
    ".......g........",
    ".......g........",
];
const F_SHIRAYURI_PAL: &Pal = &[('w', 0xF4F4EE), ('W', 0xD4D4C6), ('y', 0xE8C040), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Nadeshiko : l'oeillet rose aux petales frangés.
const F_NADESHIKO: Map = [
    "................",
    "................",
    "....p.p.p.p.....",
    "...pPpPpPpPp....",
    "....pPPPPPp.....",
    "...pPPdddPPp....",
    "....pPPdPPp.....",
    "...pPpPPPpPp....",
    "....p.p.p.p.....",
    ".......g........",
    "..l....g....l...",
    "...l...g...l....",
    "....l..g..l.....",
    ".....l.g.l......",
    "......lgl.......",
    ".......g........",
];
const F_NADESHIKO_PAL: &Pal = &[('p', 0xE88AB0), ('P', 0xF6B8D0), ('d', 0xB0406A), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Nojigiku : le chrysantheme sauvage, rayons blancs et coeur jaune.
const F_NOJIGIKU: Map = [
    "................",
    ".......w........",
    "...w...w...w....",
    "....w..w..w.....",
    ".....wyyyw......",
    "..wwwyyyyywww...",
    ".....wyyyw......",
    "....w..w..w.....",
    "...w...w...w....",
    ".......w........",
    ".......g........",
    "...l...g...l....",
    "....l..g..l.....",
    ".....l.g.l......",
    "......lgl.......",
    ".......g........",
];
const F_NOJIGIKU_PAL: &Pal = &[('w', 0xF0F0E8), ('y', 0xF2C230), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Kikyo : la campanule, etoile bleue a cinq branches.
const F_KIKYO: Map = [
    "................",
    "................",
    ".......b........",
    "......bBb.......",
    "..bb..bBb..bb...",
    "...bBBbwbBBb....",
    "....bBwwwBb.....",
    "....bBBwBBb.....",
    "...bBb.b.bBb....",
    "...bb..g..bb....",
    ".......g........",
    "...l...g...l....",
    "....l..g..l.....",
    ".....l.g.l......",
    "......lgl.......",
    ".......g........",
];
const F_KIKYO_PAL: &Pal = &[('b', 0x3C4CC0), ('B', 0x6878E0), ('w', 0xD8E0FF), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Suzuran : le muguet, ses clochettes blanches sous l'arc de la tige, deux larges feuilles.
const F_SUZURAN: Map = [
    "................",
    "......gggg......",
    ".....g....g.....",
    "....g......w....",
    "...w.......ww...",
    "..ww........w...",
    "..w.....w.......",
    ".......ww.......",
    "...l...g...l....",
    "..ll...g...ll...",
    "..ll...g...ll...",
    "..ll...g...ll...",
    "...ll..g..ll....",
    "...ll..g..ll....",
    "....ll.g.ll.....",
    ".....llgll......",
];
const F_SUZURAN_PAL: &Pal = &[('w', 0xF8F8F0), ('g', 0x5E9E3E), ('l', 0x3C8A3E)];

const FLOWER_SPRITES: [(&Map, &Pal); 12] = [
    (&F_TANPOPO, F_TANPOPO_PAL),
    (&F_KIN_TANPOPO, F_KIN_TANPOPO_PAL),
    (&F_KAKITSUBATA, F_KAKITSUBATA_PAL),
    (&F_AZAMI, F_AZAMI_PAL),
    (&F_NAZUNA, F_NAZUNA_PAL),
    (&F_TSUBAKI, F_TSUBAKI_PAL),
    (&F_ONIYURI, F_ONIYURI_PAL),
    (&F_SHIRAYURI, F_SHIRAYURI_PAL),
    (&F_NADESHIKO, F_NADESHIKO_PAL),
    (&F_NOJIGIKU, F_NOJIGIKU_PAL),
    (&F_KIKYO, F_KIKYO_PAL),
    (&F_SUZURAN, F_SUZURAN_PAL),
];

// ---- Les grandes fleurs (bas, haut) et les petales de sakura (1 a 4), vus d'en haut.
/// Himawari, le bas : la tige et ses grandes feuilles.
const F_HIMAWARI_LOW: Map = [
    "................",
    ".......g........",
    "..ll...g........",
    ".llll..g........",
    "..llllgg........",
    "....lllg..ll....",
    ".......g.llll...",
    ".......gllll....",
    ".......gll......",
    "..ll...g........",
    ".llll..g........",
    "..lllllg........",
    "......lg..l.....",
    ".......g.ll.....",
    ".......gll......",
    ".......g........",
];
const F_HIMAWARI_LOW_PAL: &Pal = &[('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Himawari, le haut : la grande fleur jaune au coeur brun.
const F_HIMAWARI_TOP: Map = [
    "....y.yy.y......",
    "..yyyyyyyyy.....",
    ".yyYYYYYYYyy....",
    ".yYYbbbbbYYy....",
    "yyYbBBbBBbYyy...",
    ".yYbBbbbBbYy....",
    "yyYbBBbBBbYyy...",
    ".yYYbbbbbYYy....",
    ".yyYYYYYYYyy....",
    "..yyyyyyyyy.....",
    "....y.yyly......",
    ".......gll......",
    "..ll...g........",
    ".lll...g........",
    "..lllllg........",
    ".......g........",
];
const F_HIMAWARI_TOP_PAL: &Pal = &[('y', 0xF2C230), ('Y', 0xF8DA5A), ('b', 0x6A3A1A), ('B', 0x8A5A2A), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Hagi, le bas : un buisson de petites feuilles.
const F_HAGI_LOW: Map = [
    "................",
    "...l.....l......",
    "..ll.l..ll.l....",
    ".lll.ll.l.ll....",
    "..l.lll.llll....",
    ".ll..lgllgl.l...",
    "..lll.gg.gll....",
    ".l.ll..gg.l.ll..",
    "..llll.gglll....",
    "...l.llggll.....",
    "..lll.lgg.ll....",
    "...ll..gg.l.....",
    "....l..gg.......",
    ".......gg.......",
    ".......gg.......",
    "......gggg......",
];
const F_HAGI_LOW_PAL: &Pal = &[('g', 0x5A6E2A), ('l', 0x5E9E3E)];
/// Hagi, le haut : des grappes magenta sur des tiges arquees.
const F_HAGI_TOP: Map = [
    "...m.......m....",
    "..mMm..m..mMm...",
    "...m..mMm..m.m..",
    ".m.l...m.m..mMm.",
    "mMml.m.l.Mm..m..",
    ".m.lmMml..m.l...",
    "..l..m.l.l..l.m.",
    "..l..l.lll.l.mMm",
    ".m.l.l.ll.l..lm.",
    "mMm.l.lll.l.l...",
    ".m.l..lll.ll....",
    "...ll.lgl..l....",
    "..l.lllgll.l....",
    ".l...l.gg.l.....",
    "..l..l.gglll....",
    ".......gg.......",
];
const F_HAGI_TOP_PAL: &Pal = &[('m', 0xB83AA8), ('M', 0xE070D0), ('l', 0x5E9E3E), ('g', 0x5A6E2A)];
/// Tsutsuji, le bas : le pied d'un buisson sombre.
const F_TSUTSUJI_LOW: Map = [
    "................",
    "...dd.d..dd.....",
    "..dDDdDddDDd....",
    ".ddDrDdDdDdDd...",
    ".dDdDdDrDdDdd...",
    "..dDdDdDdDdDd...",
    ".dDrDdDdDDdrd...",
    "..dDdDDdDdDd....",
    "..ddDdgDgdDd....",
    "...dd.ggg.dd....",
    ".......gg.......",
    "......g.gg......",
    "......g..g......",
    ".......g.g......",
    ".......gg.......",
    "......gggg......",
];
const F_TSUTSUJI_LOW_PAL: &Pal = &[('d', 0x1F5A2E), ('D', 0x2E7A3E), ('r', 0xC82A30), ('g', 0x5A4A2A)];
/// Tsutsuji, le haut : un buisson couvert de fleurs rouges.
const F_TSUTSUJI_TOP: Map = [
    "................",
    ".....rr..rr.....",
    "...rrRrrrRrr....",
    "..rRRrdrRRrrr...",
    ".rrRrrDdrrRRr...",
    ".rRdrRRrDdrRr...",
    "..rrDrRrrRrdr...",
    ".rRrdDrRRrDrr...",
    ".rrRRrdrrRrRr...",
    "..rDrRrDdrRr....",
    "..dDdrrDdrrdd...",
    ".dDdDdDdDdDdd...",
    ".dDdDrDdDdDrd...",
    "..dDdDdDdDdDd...",
    ".dDdDdDdDdDdd...",
    "..ddDdDdDdDd....",
];
const F_TSUTSUJI_TOP_PAL: &Pal = &[('r', 0xC82A30), ('R', 0xE85058), ('d', 0x1F5A2E), ('D', 0x2E7A3E)];
/// Shakuyaku, le bas : un feuillage decoupe.
const F_SHAKUYAKU_LOW: Map = [
    "................",
    "..ll.......ll...",
    ".llll.....llll..",
    "..llll...llll...",
    "....llg.gll.....",
    "..ll..ggg..ll...",
    ".llll..g..llll..",
    "..llll.g.llll...",
    "....lllglll.....",
    "......lgl.......",
    "..ll...g...ll...",
    ".llll..g..llll..",
    "..lllllglllll...",
    ".....llgll......",
    ".......g........",
    "......ggg.......",
];
const F_SHAKUYAKU_LOW_PAL: &Pal = &[('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Shakuyaku, le haut : trois grosses fleurs roses.
const F_SHAKUYAKU_TOP: Map = [
    "................",
    "...pp......pp...",
    "..pPPp....pPPp..",
    ".pPPPPp..pPPPPp.",
    ".pPwwPp..pPwwPp.",
    ".pPPPPp..pPPPPp.",
    "..pPPp.pp.pPPp..",
    "...ppgpPPp.pp...",
    ".....pPwwPp.....",
    ".....pPPPPp.....",
    "..l...pPPp..l...",
    ".lll...pp..lll..",
    "..lll..g..lll...",
    "....lllglll.....",
    "......lgl.......",
    ".......g........",
];
const F_SHAKUYAKU_TOP_PAL: &Pal = &[('p', 0xE07AA0), ('P', 0xF4AAC4), ('w', 0xFCE0EA), ('g', 0x4E8A3A), ('l', 0x5E9E3E)];
/// Petales de sakura : 1 touffe(s), vus d'en haut.
const F_HANABIRA1: Map = [
    "..p.............",
    ".pPp.p..........",
    "..p.pPp.........",
    "..g..p..........",
    "p..g.g..........",
    "Pp..g..p........",
    "p..gg.pP........",
    "...g...p........",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const F_HANABIRA1_PAL: &Pal = &[('p', 0xF0A0C0), ('P', 0xFAD0E0), ('g', 0x5E9E3E)];
/// Petales de sakura : 2 touffe(s), vus d'en haut.
const F_HANABIRA2: Map = [
    "..p.......p.....",
    ".pPp.p...pPp.p..",
    "..p.pPp...p.pPp.",
    "..g..p....g..p..",
    "p..g.g..p..g.g..",
    "Pp..g..pPp..g..p",
    "p..gg.pPp..gg.pP",
    "...g...p...g...p",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const F_HANABIRA2_PAL: &Pal = &[('p', 0xF0A0C0), ('P', 0xFAD0E0), ('g', 0x5E9E3E)];
/// Petales de sakura : 3 touffe(s), vus d'en haut.
const F_HANABIRA3: Map = [
    "..p.......p.....",
    ".pPp.p...pPp.p..",
    "..p.pPp...p.pPp.",
    "..g..p....g..p..",
    "p..g.g..p..g.g..",
    "Pp..g..pPp..g..p",
    "p..gg.pPp..gg.pP",
    "...g...p...g...p",
    "..........p.....",
    ".........pPp.p..",
    "..........p.pPp.",
    "..........g..p..",
    "........p..g.g..",
    "........Pp..g..p",
    "........p..gg.pP",
    "...........g...p",
];
const F_HANABIRA3_PAL: &Pal = &[('p', 0xF0A0C0), ('P', 0xFAD0E0), ('g', 0x5E9E3E)];
/// Petales de sakura : 4 touffe(s), vus d'en haut.
const F_HANABIRA4: Map = [
    "..p.......p.....",
    ".pPp.p...pPp.p..",
    "..p.pPp...p.pPp.",
    "..g..p....g..p..",
    "p..g.g..p..g.g..",
    "Pp..g..pPp..g..p",
    "p..gg.pPp..gg.pP",
    "...g...p...g...p",
    "..p.......p.....",
    ".pPp.p...pPp.p..",
    "..p.pPp...p.pPp.",
    "..g..p....g..p..",
    "p..g.g..p..g.g..",
    "Pp..g..pPp..g..p",
    "p..gg.pPp..gg.pP",
    "...g...p...g...p",
];
const F_HANABIRA4_PAL: &Pal = &[('p', 0xF0A0C0), ('P', 0xFAD0E0), ('g', 0x5E9E3E)];

const TALL_SPRITES: [(&Map, &Pal); 8] = [
    (&F_HIMAWARI_LOW, F_HIMAWARI_LOW_PAL),
    (&F_HIMAWARI_TOP, F_HIMAWARI_TOP_PAL),
    (&F_HAGI_LOW, F_HAGI_LOW_PAL),
    (&F_HAGI_TOP, F_HAGI_TOP_PAL),
    (&F_TSUTSUJI_LOW, F_TSUTSUJI_LOW_PAL),
    (&F_TSUTSUJI_TOP, F_TSUTSUJI_TOP_PAL),
    (&F_SHAKUYAKU_LOW, F_SHAKUYAKU_LOW_PAL),
    (&F_SHAKUYAKU_TOP, F_SHAKUYAKU_TOP_PAL),
];
const PETAL_SPRITES: [(&Map, &Pal); 4] = [
    (&F_HANABIRA1, F_HANABIRA1_PAL),
    (&F_HANABIRA2, F_HANABIRA2_PAL),
    (&F_HANABIRA3, F_HANABIRA3_PAL),
    (&F_HANABIRA4, F_HANABIRA4_PAL),
];

/// Les fleurs : une tuile par petite fleur (`t::FLOWERS`), deux par grande fleur (`t::TALL_FLOWERS`), une par
/// nombre de petales (`t::PETALS`).
fn flower_tiles(img: &mut Img) {
    for (i, &(map, pal)) in FLOWER_SPRITES.iter().enumerate() {
        Canvas::cutout(map, pal).blit(img, t::FLOWERS + i as u16, 255);
    }
    for (i, &(map, pal)) in TALL_SPRITES.iter().enumerate() {
        Canvas::cutout(map, pal).blit(img, t::TALL_FLOWERS + i as u16, 255);
    }
    for (i, &(map, pal)) in PETAL_SPRITES.iter().enumerate() {
        Canvas::cutout(map, pal).blit(img, t::PETALS + i as u16, 255);
    }    flora_tiles(img);
}

// ---------------------------------------------------------------- les fleurs venues ensuite (`t::FLORA0`)

const F_KURO_HIGANBANA: Map = [
    "................",
    "..s..s....s..s..",
    "...s.s....s.s...",
    ".s..kkK..Kkk..s.",
    "..sskKkkkkKkss..",
    "....kkKrrKkk....",
    "...s.kkrrkk.s...",
    "......kKKk......",
    ".......gg.......",
    ".......g........",
    ".......g........",
    "........g.......",
    ".......g........",
    ".......g........",
    ".......g........",
    ".......g........",
];
const F_KURO_HIGANBANA_PAL: &Pal = &[('k', 0x2A1A24), ('K', 0x4A2A3C), ('r', 0x8A1A2A), ('s', 0x6A3A4A), ('g', 0x2E4A2A)];

const F_KAGARIBIBANA: Map = [
    "................",
    "....o....o......",
    "....oO..Oo..o...",
    ".....oOOo..Oo...",
    "..o..oyOo.Oo....",
    "..Oo.OyyOOo.....",
    "...OoOyyOo......",
    "....OOyyO.......",
    ".....OyO........",
    "......g.........",
    "......g...ll....",
    ".....lgl.lgl....",
    "....llg..g......",
    "......g.g.......",
    "......gg........",
    "......g.........",
];
const F_KAGARIBIBANA_PAL: &Pal = &[('o', 0xE0602A), ('O', 0xF08A3A), ('y', 0xFFD050), ('g', 0x4E8A3A), ('l', 0x3E7A32)];

const F_GEKKA: Map = [
    "................",
    "................",
    ".....w...w......",
    "....wWw.wWw.....",
    "...w.wWwWw.w....",
    "..wWwWooOWwWw...",
    "...wWoOOOoWw....",
    "..wWwoOyOowWw...",
    "...wWoOOOoWw....",
    "..wWwWooowWw....",
    "...w.wWwWw.w....",
    "....w..g..w.....",
    ".......g........",
    "......lgl.......",
    ".....l.g.l......",
    ".......g........",
];
const F_GEKKA_PAL: &Pal = &[('w', 0xC8C4D8), ('W', 0xF4F2FA), ('o', 0xE07020), ('O', 0xF0A040), ('y', 0xFFE080), ('g', 0x4A6A4A), ('l', 0x3A5A3A)];

const F_GEKKA_TOJI: Map = [
    "................",
    "................",
    "................",
    "................",
    "......aa........",
    ".....abBa.......",
    ".....bBBb.......",
    ".....abBa.......",
    "......bb........",
    "......lg........",
    ".......g........",
    "......lgl.......",
    ".....l.g.l......",
    ".......g........",
    ".......g........",
    ".......g........",
];
const F_GEKKA_TOJI_PAL: &Pal = &[('a', 0x5E5E66), ('b', 0x84848E), ('B', 0xA8A8B2), ('g', 0x4A6A4A), ('l', 0x3A5A3A)];

const F_UTSUBO_LOW: Map = [
    "......g..g......",
    ".....lg..gl.....",
    "....l.g..g.l....",
    "...l..gggg..l...",
    "..ll...gg...ll..",
    ".lLl...gg...lLl.",
    ".lLl..lggl..lLl.",
    "llLl.lLggLl.lLll",
    ".lL..lLggLl..Ll.",
    ".lL.lLLggLLl.Ll.",
    "..l.lL.gg.Ll.l..",
    "...lL..gg..Ll...",
    "...l...gg...l...",
    "..l....gg....l..",
    ".......gg.......",
    ".......gg.......",
];
const F_UTSUBO_LOW_PAL: &Pal = &[('g', 0x3E7A3A), ('l', 0x4E8A3A), ('L', 0x6AA84E)];

const F_UTSUBO_TOP: Map = [
    "................",
    "................",
    "......cCCc......",
    ".....cCttCc.....",
    "....cCtTTtCc....",
    "....CtTTTTtC....",
    "....cCtTTtCc....",
    ".....cCttCc.....",
    "......cCCc......",
    "...p..cggc..p...",
    "..pPp..gg..pPp..",
    "...p.l.gg.l.p...",
    ".....lLggLl.....",
    "....lL.gg.Ll....",
    "...l...gg...l...",
    ".......gg.......",
];
const F_UTSUBO_TOP_PAL: &Pal = &[('c', 0x2A7A8A), ('C', 0x3AA0B0), ('t', 0x60C8D0), ('T', 0x9AE4E8), ('p', 0x7A5AA0), ('P', 0xA07AC8), ('g', 0x3E7A3A), ('l', 0x4E8A3A), ('L', 0x6AA84E)];

const F_KUSUDAMA: Map = [
    "llLLllllllLLll..",
    ".lLl.lLLl.lLl...",
    "..l...gg...l....",
    ".......g........",
    ".......g........",
    "......pPp.......",
    ".....pPqPp......",
    "....pPqQqPp.....",
    "....PqQQQqP.....",
    "....pPqQqPp.....",
    ".....pPqPp......",
    "......pPp.......",
    ".......r........",
    "......r.r.......",
    "................",
    "................",
];
const F_KUSUDAMA_PAL: &Pal = &[('l', 0x3E7A32), ('L', 0x5E9E3E), ('g', 0x4E8A3A), ('p', 0xD86A9A), ('P', 0xEC92B8), ('q', 0xF6BCD4), ('Q', 0xFFE4F0), ('r', 0xC8385A)];
/// La liane tsuta (le lierre du Japon) : deux tiges qui serpentent sous des feuilles en coeur, cernees d'encre,
/// eclairees en haut a gauche ; elle se raccorde d'une case a l'autre, en haut comme sur les cotes.
const TSUTA_VINE: Map = [
    ".dLsdLdLllllmd..",
    "dLlLLlLdLllms...",
    "dLllllmddLmdsd..",
    ".dLllmd..dLdsLd.",
    "..dLmd..dLlLLlLd",
    "d..sd...dLllllmd",
    "LddLd....dLllmdd",
    "lLLlLd....sLmddL",
    "llllmd...dLddLdL",
    "Lllmd...dLlLLlLd",
    "dLms..d.dLllllmd",
    ".ddLddLd.dLllmd.",
    ".dLlLLlLd.dLmd..",
    ".dLllllmd..ds...",
    "..dLllmdLddLd...",
    "..dsLmdLlLLlLd..",
];
const TSUTA_PAL: &Pal = &[('s', 0x6B5A2E), ('d', 0x24502A), ('m', 0x3D8434), ('l', 0x4F9C3C), ('L', 0x86C95A)];
/// La liane hozuki : deux tiges qui pendent, garnies de petites feuilles ; murie, des lanternes de hozuki orange,
/// coeur clair. Son bout s'arrete plus haut.
const HZ_PLANT: Map = [
    ".....g....g.....",
    "...LGg....g.....",
    "....kg.....gGL..",
    "....g......gk...",
    "....gGL....g....",
    "....gk....g.....",
    ".....g..LGg.....",
    ".....g...kg.....",
    "...LGg.....g....",
    "....kg.....g....",
    "....g......gGL..",
    "....gGL...g.k...",
    "....gk....g.....",
    ".....g....g.....",
    ".....g...LGg....",
    ".....g....kg....",
];
const HZ_PLANT_LIT: Map = [
    ".....g....g.....",
    "...LGg....g.....",
    "....kg.....gGL..",
    "....g......gk...",
    "...rOrL....g....",
    "..rOyOr...g.....",
    "..rOOyr.LGg.....",
    "..rOOOr..kg.....",
    "...rOr.....g....",
    "....rg....rOr...",
    "....g....rOyOr..",
    "....gGL..rOOyr..",
    "....gk...rOOOr..",
    ".....g....rOr...",
    ".....g...LGr....",
    ".....g....kg....",
];
const HZ_TIP: Map = [
    ".....g....g.....",
    "...LGg....g.....",
    "....kg.....gGL..",
    "....g......gk...",
    "....gGL....g....",
    "....gk....g.....",
    ".....g..LGg.....",
    ".....g...kg.....",
    "...LGg.....g....",
    "....kg.....k....",
    "....g...........",
    "....gGL.........",
    "....kk..........",
    "................",
    "................",
    "................",
];
const HZ_TIP_LIT: Map = [
    ".....g....g.....",
    "...LGg....g.....",
    "....kg.....gGL..",
    "....g......gk...",
    "....gGL....g....",
    "....gk....g.....",
    ".....g..LGg.....",
    ".....g...kg.....",
    "...LGg.....g....",
    "....gg.....k....",
    "...rOr..........",
    "..rOyOr.........",
    "..rOOyr.........",
    "..rOOOr.........",
    "...rOr..........",
    "....r...........",
];
const HOZUKI_PAL: &Pal = &[('g', 0x4A7A2E), ('G', 0x5E9E3E), ('L', 0x86C95A), ('k', 0x2B5A26), ('r', 0xC8501A), ('O', 0xF08A24), ('y', 0xFFE08A)];
const NOBANA_PAL: &Pal = &[('p', 0xF2C832), ('P', 0xFFF6D8), ('g', 0x5E9E3E)];
/// Les spores du kusudama : un vert tendre, grene.
const SPORE: Map = [
    "aabaabaaabaabaab",
    "abaabaaabaaabaab",
    "baabaabaabaabaab",
    "aabaabaaabaabaab",
    "abaabaaabaaabaab",
    "baabaabaabaabaab",
    "aabaabaaabaabaab",
    "abaabaaabaaabaab",
    "baabaabaabaabaab",
    "aabaabaaabaabaab",
    "abaabaaabaaabaab",
    "baabaabaabaabaab",
    "aabaabaaabaabaab",
    "abaabaaabaaabaab",
    "baabaabaabaabaab",
    "aabaabaaabaabaab",
];

/// Les fleurs venues ensuite : kuro-higanbana, kagaribibana, gekka bijin eclos et ferme, utsubokazura (bas,
/// haut), les nobana (un a quatre, les petales en jaune et blanc), le kusudama et ses spores.
fn flora_tiles(img: &mut Img) {
    let sprites: [(&Map, &Pal); 6] = [
        (&F_KURO_HIGANBANA, F_KURO_HIGANBANA_PAL),
        (&F_KAGARIBIBANA, F_KAGARIBIBANA_PAL),
        (&F_GEKKA, F_GEKKA_PAL),
        (&F_GEKKA_TOJI, F_GEKKA_TOJI_PAL),
        (&F_UTSUBO_LOW, F_UTSUBO_LOW_PAL),
        (&F_UTSUBO_TOP, F_UTSUBO_TOP_PAL),
    ];
    for (i, &(map, pal)) in sprites.iter().enumerate() {
        Canvas::cutout(map, pal).blit(img, t::FLORA0 + i as u16, 255);
    }
    for (i, &(map, _)) in PETAL_SPRITES.iter().enumerate() {
        Canvas::cutout(map, NOBANA_PAL).blit(img, t::FLORA0 + 6 + i as u16, 255);
    }
    Canvas::cutout(&F_KUSUDAMA, F_KUSUDAMA_PAL).blit(img, t::FLORA0 + 10, 255);
    Canvas::tiled(&SPORE, &[('a', 0x9CCB62), ('b', 0xC8E89A)]).blit(img, t::FLORA0 + 11, 255);
    Canvas::cutout(&TSUTA_VINE, TSUTA_PAL).blit(img, t::FLORA0 + 12, 255);
    for (k, map) in [&HZ_TIP, &HZ_TIP_LIT, &HZ_PLANT, &HZ_PLANT_LIT].into_iter().enumerate() {
        Canvas::cutout(map, HOZUKI_PAL).blit(img, t::FLORA0 + 13 + k as u16, 255);
    }
    Canvas::cutout(&HOTARU_LICHEN, HOTARU_PAL).blit(img, t::FLORA0 + 21, 255);
    // Les herbes de `kusa` : FLORA0 + 22 a 31.
    for (k, map, pal) in [
        (22, &K_WARABI, K_FERN_PAL),
        (23, &K_KAYA_LOW, K_GRASS_PAL),
        (24, &K_KAYA_UP, K_GRASS_PAL),
        (25, &K_ZENMAI_LOW, K_FERN_PAL),
        (26, &K_ZENMAI_UP, K_FERN_PAL),
        (27, &K_KAREKI, K_DEAD_PAL),
        (28, &K_SASA, K_SASA_PAL),
        (29, &K_KARESHIBA, K_DRY_PAL),
        (30, &K_KARE_SUSUKI, K_DRY_PAL),
        (31, &K_HOTARUBUKURO, K_HOTARU_PAL),
    ] {
        Canvas::cutout(map, pal).blit(img, t::FLORA0 + k, 255);
    }
    // Les champignons geants : la peau des deux chapeaux, le pied, la chair.
    for (k, (map, pal)) in [(&KINOKO_BROWN, KINOKO_BROWN_PAL), (&KINOKO_RED, KINOKO_RED_PAL), (&KINOKO_STEM, KINOKO_STEM_PAL), (&KINOKO_FLESH, KINOKO_FLESH_PAL)].into_iter().enumerate() {
        Canvas::tiled(map, pal).blit(img, t::FLORA0 + 17 + k as u16, 255);
    }
    satsuki_tiles(img);
    ishi_tiles(img);
}

/// Le feuillage du satsuki : un vert profond ; `p` et `q`, les fleurs, verts eux aussi quand il n'en porte pas.
const SATSUKI_PAL: &Pal = &[('a', 0x24502A), ('b', 0x346C34), ('c', 0x4A8A42), ('p', 0x346C34), ('q', 0x4A8A42)];
/// En fleurs : des fleurs magenta au coeur rose (les satsuki du Japon).
const SATSUKI_HANA_PAL: &Pal = &[('a', 0x24502A), ('b', 0x346C34), ('c', 0x4A8A42), ('p', 0xD23C8C), ('q', 0xF7A6CF)];
/// Ses tiges, sous le pave de feuilles : quatre rameaux qui partent d'un pied (vus ecrases de moitie).
const SATSUKI_STEMS: Map = [
    "..w...w....w..w.",
    "..w...w....w..w.",
    "...w..w...w..w..",
    "...w..w...w..w..",
    "....w.w..w..w...",
    "....w.w..w..w...",
    ".....ww..w.w....",
    ".....ww..ww.....",
    "......w.ww......",
    "......wwww......",
    ".......ww.......",
    ".......ww.......",
    ".......WW.......",
    ".......WW.......",
    ".......WW.......",
    ".......WW.......",
];
const SATSUKI_STEMS_PAL: &Pal = &[('w', 0x6B4A2E), ('W', 0x4E3420)];
/// Les racines higene : des radicelles pales qui pendent du haut.
const HIGENE_ROOTS: Map = [
    "rr.r..rrr.r..rr.",
    ".r.r...r..r..r..",
    ".r..r..r.r...r..",
    ".r..r..r.r..r...",
    "..r.r..r.r..r...",
    "..r..r.r..r.r...",
    "..r..r..r.r..r..",
    "..R..r..r.R..r..",
    "..r..R..r....r..",
    "..r.....R....R..",
    "..R.....r.......",
    ".........r......",
    ".........R......",
    "................",
    "................",
    "................",
];
const ROOTS_PAL: &Pal = &[('r', 0xC9A878), ('R', 0x9E7E56)];

/// Le satsuki (FLORA1) : le dessus et les cotes du buisson, simple puis en fleurs ; ses tiges ; ses feuillages ;
/// la terre nebari, de la terre parcourue de racines ; les racines higene.
fn satsuki_tiles(img: &mut Img) {
    let leaves = |pal: &Pal, seed: u32, blooming: bool| {
        let c = Canvas::tiled(&LEAVES, pal).sprinkle(&["cc.", "bcc", ".bb"], pal, 10, seed).sprinkle(&["a"], pal, 26, seed + 1);
        if blooming {
            c.sprinkle(&[".p.", "pqp", ".p."], pal, 7, seed + 2).sprinkle(&["p"], pal, 10, seed + 3)
        } else {
            c
        }
    };
    leaves(SATSUKI_PAL, 701, false).blit(img, t::FLORA1, 255);
    leaves(SATSUKI_PAL, 711, false).sprinkle(&["a"], SATSUKI_PAL, 20, 712).blit(img, t::FLORA1 + 1, 255);
    leaves(SATSUKI_HANA_PAL, 721, true).blit(img, t::FLORA1 + 2, 255);
    leaves(SATSUKI_HANA_PAL, 731, true).sprinkle(&["a"], SATSUKI_HANA_PAL, 20, 732).blit(img, t::FLORA1 + 3, 255);
    Canvas::cutout(&SATSUKI_STEMS, SATSUKI_STEMS_PAL).blit(img, t::FLORA1 + 4, 255);
    leaves(SATSUKI_PAL, 741, false).blit(img, t::FLORA1 + 5, 255);
    leaves(SATSUKI_HANA_PAL, 751, true).blit(img, t::FLORA1 + 6, 255);
    Canvas::tiled(&DIRT, DIRT_PAL)
        .sprinkle(&["a"], DIRT_PAL, 30, 761)
        .sprinkle(&["r..", ".r.", ".rr"], ROOTS_PAL, 6, 762)
        .sprinkle(&["R", "r"], ROOTS_PAL, 8, 763)
        .blit(img, t::FLORA1 + 7, 255);
    Canvas::cutout(&HIGENE_ROOTS, ROOTS_PAL).blit(img, t::FLORA1 + 8, 255);
    Canvas::cutout(&FUKI_LOW, FUKI_PAL).blit(img, t::FLORA1 + 9, 255);
    Canvas::cutout(&FUKI_UP, FUKI_PAL).blit(img, t::FLORA1 + 10, 255);
    Canvas::cutout(&AKITABUKI_LEAF, FUKI_PAL).blit(img, t::FLORA1 + 11, 255);
    Canvas::tiled(&AKITABUKI_EDGE, FUKI_PAL).blit(img, t::FLORA1 + 12, 255);
    Canvas::cutout(&AKITABUKI_STEM, FUKI_PAL).blit(img, t::FLORA1 + 13, 255);
    for (k, pal) in [KAKAO_GREEN, KAKAO_TAN, KAKAO_RIPE].into_iter().enumerate() {
        Canvas::tiled(&KAKAO_POD, pal).blit(img, t::FLORA1 + 14 + k as u16, 255);
    }
    Canvas::cutout(&KAKAO_STEM, FUKI_PAL).blit(img, t::FLORA1 + 17, 255);
    // La litiere ochiba : une a quatre feuilles de momiji mortes, chacune dans son quart.
    for (n, map) in [&OCHIBA1, &OCHIBA2, &OCHIBA3, &OCHIBA4].into_iter().enumerate() {
        Canvas::cutout(map, OCHIBA_PAL).blit(img, if n == 3 { t::OCHIBA4 } else { t::OCHIBA + n as u16 }, 255);
    }
    // La haigoke (FLORA2) : le bloc et le dessus du tapis, les pans bas, haut et du tapis du haut, la pendante et son
    // bout.
    let pale = Canvas::tiled(&GRASS, HAIGOKE_PAL).sprinkle(&["c", "b", "a"], HAIGOKE_PAL, 30, 771).sprinkle(&["d"], HAIGOKE_PAL, 12, 772);
    pale.blit(img, t::FLORA2, 255);
    pale.clone().sprinkle(&["d"], HAIGOKE_PAL, 8, 773).blit(img, t::FLORA2 + 1, 255);
    for (k, map) in [&HAIGOKE_LOW, &HAIGOKE_TALL, &HAIGOKE_UPPER, &HAIGOKE_HANG, &HAIGOKE_TIP].into_iter().enumerate() {
        Canvas::cutout(map, HAIGOKE_PAL).blit(img, t::FLORA2 + 2 + k as u16, 255);
    }
    // Le coeur de kodama : l'ecorce du yanagi et son visage, ses cernes et son coeur, deracine, endormi, eveille.
    let look = &WOOD_LOOKS[shared::woods::YANAGI as usize];
    let (map, pal, _) = look.bark;
    let bark = Canvas::tiled(map, pal).fibers(color(pal, 'a'), 30, 4, 10, true, 781).fibers(color(pal, 'd'), 22, 3, 8, true, 782);
    for (k, face) in [KODAMA_UPROOTED, KODAMA_DORMANT, KODAMA_AWAKE].into_iter().enumerate() {
        bark.clone().over(&Canvas::cutout(&KODAMA_FACE, face)).blit(img, t::FLORA2 + 7 + k as u16, 255);
        Canvas::tiled(&LOG_TOP, look.rings).over(&Canvas::cutout(&KODAMA_CORE, face)).blit(img, t::FLORA2 + 10 + k as u16, 255);
    }
    // L'amas d'urushi : des gouttes de laque ; le bloc : la laque prise en masse.
    Canvas::cutout(&HOTARU_LICHEN, URUSHI_DRIP_PAL).blit(img, t::FLORA2 + 13, 255);
    Canvas::tiled(&GRASS, URUSHI_PAL).sprinkle(&["d"], URUSHI_PAL, 10, 783).sprinkle(&["a"], URUSHI_PAL, 12, 784).blit(img, t::FLORA2 + 14, 255);
    // La mangrove de hirugi : la boue luisante, la boue tassee piquee de paille, les racines ajourees (cote, dessus),
    // les racines boueuses (cote, dessus), la pousse pendue a ses cinq ages.
    let mud = Canvas::tiled(&DIRT, MUD_PAL).sprinkle(&["a"], MUD_PAL, 30, 791).sprinkle(&["gd"], MUD_PAL, 9, 792);
    mud.blit(img, t::FLORA2 + 15, 255);
    Canvas::tiled(&DIRT, PACKED_MUD_PAL).sprinkle(&["ss"], PACKED_MUD_PAL, 14, 793).sprinkle(&["s", ".s"], PACKED_MUD_PAL, 12, 794).sprinkle(&["a"], PACKED_MUD_PAL, 16, 795).blit(img, t::FLORA2 + 16, 255);
    let roots = Canvas::cutout(&HIRUGI_ROOTS, HIRUGI_ROOTS_PAL);
    roots.blit(img, t::FLORA2 + 17, 255);
    roots.turned().blit(img, t::FLORA2 + 18, 255);
    mud.clone().over(&roots).blit(img, t::FLORA2 + 19, 255);
    mud.clone().sprinkle(&[".R.", "RhR", ".R."], HIRUGI_ROOTS_PAL, 7, 796).blit(img, t::FLORA2 + 20, 255);
    for age in 0..=shared::hirugi::RIPE as usize {
        let len = 3 + 2 * age;
        let rows: Vec<String> = (0..16)
            .map(|y: usize| {
                (0..16)
                    .map(|x: usize| match (y, x) {
                        (0, 5..=10) | (1, 6..=9) => 'l',
                        (1, 5) | (1, 10) | (2, 7..=8) => 'L',
                        (y, 7 | 8) if (3..3 + len).contains(&y) && y == 2 + len => 'k',
                        (y, 7) if (3..3 + len).contains(&y) => 'p',
                        (y, 8) if (3..3 + len).contains(&y) => 'P',
                        _ => '.',
                    })
                    .collect()
            })
            .collect();
        Canvas::cutout(&rows, if age as u8 == shared::hirugi::RIPE { PROPAGULE_RIPE_PAL } else { PROPAGULE_PAL }).blit(img, t::FLORA2 + 21 + age as u16, 255);
    }
    // Les autres terres : la terre aretsuchi semee de cailloux ; l'humus fuyodo (dessus d'aiguilles de sugi, cote
    // bordé d'humus) ; le kinshi (dessus de filaments, cote borde de blanc mauve).
    let dirt = Canvas::tiled(&DIRT, DIRT_PAL).sprinkle(&["a"], DIRT_PAL, 30, 797);
    dirt.clone().sprinkle(&["pq", "q."], PEBBLE_PAL, 16, 798).sprinkle(&["p"], PEBBLE_PAL, 14, 799).blit(img, t::FLORA2 + 26, 255);
    Canvas::tiled(&DIRT, FUYODO_PAL)
        .fibers(color(FUYODO_PAL, 'n'), 26, 3, 6, false, 801)
        .fibers(color(FUYODO_PAL, 'o'), 22, 3, 6, true, 802)
        .sprinkle(&["a"], FUYODO_PAL, 20, 803)
        .blit(img, t::FLORA2 + 27, 255);
    dirt.clone().over(&Canvas::cutout(&CAP, CAP_FUYODO)).blit(img, t::FLORA2 + 28, 255);
    Canvas::tiled(&GRASS, KINSHI_PAL).sprinkle(&["c", "b", "a"], KINSHI_PAL, 30, 804).sprinkle(&["w.", ".w"], KINSHI_PAL, 12, 805).sprinkle(&["w"], KINSHI_PAL, 18, 806).blit(img, t::FLORA2 + 29, 255);
    dirt.clone().over(&Canvas::cutout(&CAP, CAP_KINSHI)).blit(img, t::FLORA2 + 30, 255);
    // Le kabu (FLORA2 + 31 a 34) : des feuilles nervurees de rouge qui montent d'un age a l'autre ; mur, le haut de
    // sa racine rouge pointe hors de terre.
    for age in 0..4u16 {
        let drop = (3 - age as usize) * 4;
        Canvas::cutout(&lowered(&KABU_PLANT, drop), if age == 3 { KABU_RIPE_PAL } else { KABU_LEAF }).blit(img, t::FLORA2 + 31 + age, 255);
    }
    // La tige accrochee a son fruit (FLORA2 + 35), puis la suika : ses flancs rayes de noir, son dessus en etoile.
    Canvas::cutout(&STEM_BENT, SOY_RIPE).blit(img, t::FLORA2 + 35, 255);
    suika_face(false).blit(img, t::FLORA2 + 36, 255);
    suika_face(true).blit(img, t::FLORA2 + 37, 255);
    // Le buisson de kokemomo (FLORA2 + 38 a 41) : une pousse, un petit buisson, puis le buisson aux baies vertes et
    // aux baies rouges.
    for age in 0..4u16 {
        let (sink, pal) = [(8, KOKEMOMO_YOUNG), (4, KOKEMOMO_YOUNG), (0, KOKEMOMO_GREEN), (0, KOKEMOMO_RED)][age as usize];
        Canvas::cutout(&lowered(&KOKEMOMO_BUSH, sink), pal).blit(img, t::FLORA2 + 38 + age, 255);
    }
    // Les cultures anciennes : la pousse de kagaribibana (FLORA2 + 42, 43), petite puis en bouton ; la pousse
    // d'utsubokazura (+ 44 a 47 pour son bas, d'age 0 a 3 ; + 48 pour son haut a l'age 3).
    Canvas::cutout(&lowered(&KAGARI_SPROUT, 5), KAGARI_SPROUT_PAL).blit(img, t::FLORA2 + 42, 255);
    Canvas::cutout(&KAGARI_SPROUT, KAGARI_SPROUT_PAL).blit(img, t::FLORA2 + 43, 255);
    for age in 0..4u16 {
        let sink = [9, 5, 1, 0][age as usize];
        Canvas::cutout(&lowered(&UTSUBO_SPROUT, sink), F_UTSUBO_LOW_PAL).blit(img, t::FLORA2 + 44 + age, 255);
    }
    Canvas::cutout(&UTSUBO_BUD, F_UTSUBO_TOP_PAL).blit(img, t::FLORA2 + 48, 255);
    // Le saru-no-koshikake (FLORA2 + 49 a 51) : son chapeau zone de roux, sa tranche brune sur sa chair creme, ses
    // pores dessous.
    for k in 0..3u16 {
        saru_face(k).blit(img, t::FLORA2 + 49 + k, 255);
    }
}

/// Les pierres des familles `ishi` (t::ISHI0 + k, dans l'ordre de `shared::ishi`).
fn ishi_tiles(img: &mut Img) {
    let at = |k: u16| t::ISHI0 + k;
    let rock = |pal: &Pal, seed: u32| {
        Canvas::tiled(&STONE, pal).sprinkle(&["c"], pal, 26, seed).sprinkle(&["a"], pal, 20, seed + 1).sprinkle(&["cc", "c."], pal, 5, seed + 2).sprinkle(&["d"], pal, 10, seed + 3)
    };
    let speckled = |pal: &Pal, seed: u32| rock(pal, seed).sprinkle(&["m"], pal, 40, seed + 5).sprinkle(&["m.", ".m"], pal, 6, seed + 6);
    let polished = |pal: &Pal, seed: u32| Canvas::tiled(&POLISHED, pal).sprinkle(&["d"], pal, 14, seed).sprinkle(&["m"], pal, 10, seed + 1);
    let bricks = |map: &Map, pal: &Pal, seed: u32| Canvas::tiled(map, pal).lock(pal, "j").sprinkle(&["a"], pal, 24, seed).sprinkle(&["c"], pal, 16, seed + 1);
    let carved = |pal: &Pal, seed: u32| Canvas::tiled(&CARVED, pal).lock(pal, "j").sprinkle(&["a"], pal, 10, seed);
    let cracked = |c: Canvas, pal: &Pal| c.over(&Canvas::cutout(&CRACKS, pal));
    let mossy = |c: Canvas, seed: u32| c.sprinkle(&["g", "h"], MOSS_SPOTS, 34, seed).sprinkle(&["gh", "hg"], MOSS_SPOTS, 8, seed + 1).sprinkle(&[".g.", "ggg"], MOSS_SPOTS, 4, seed + 2);
    // La muraille moussue ; l'ishigaki, moussu, fendu, sculpte ; la pierre lisse.
    let wall = Canvas::tiled(&WALL, WALL_PAL).lock(WALL_PAL, "j").sprinkle(&["a"], WALL_PAL, 30, 301).sprinkle(&["c"], WALL_PAL, 20, 302);
    mossy(wall, 303).blit(img, at(0), 255);
    let ishigaki = bricks(&STONE_BRICKS, ISHIGAKI_PAL, 305);
    ishigaki.clone().blit(img, at(1), 255);
    mossy(ishigaki.clone(), 307).blit(img, at(2), 255);
    cracked(ishigaki, ISHIGAKI_PAL).blit(img, at(3), 255);
    carved(ISHIGAKI_PAL, 309).blit(img, at(4), 255);
    Canvas::tiled(&POLISHED, ISHIGAKI_PAL).blit(img, at(5), 255);
    Canvas::tiled(&POLISHED_SIDE, ISHIGAKI_PAL).blit(img, at(6), 255);
    // Mikage-ishi, senryoku-gan, anzan-gan, et leurs polis.
    for (k, pal, seed) in [(7u16, MIKAGE_PAL, 311u32), (9, SENRYOKU_PAL, 315), (11, ANZAN_PAL, 319)] {
        speckled(pal, seed).blit(img, at(k), 255);
        polished(pal, seed + 2).blit(img, at(k + 1), 255);
    }
    // L'oya-ishi et ses taches couleur de miso ; poli, en briques, sculpte.
    let oya = rock(OYA_PAL, 323).sprinkle(&["m"], OYA_PAL, 18, 324).sprinkle(&["mm", "m."], OYA_PAL, 5, 325).sprinkle(&["d"], OYA_PAL, 30, 326);
    oya.blit(img, at(13), 255);
    polished(OYA_PAL, 327).blit(img, at(14), 255);
    bricks(&SMALL_BRICKS, OYA_BRICK_PAL, 329).blit(img, at(15), 255);
    polished(OYA_PAL, 331).blit(img, at(16), 255);
    carved(OYA_BRICK_PAL, 333).blit(img, at(17), 255);
    bricks(&SMALL_BRICKS, OYA_BRICK_PAL, 335).blit(img, at(18), 255);
    carved(OYA_BRICK_PAL, 337).over(&Canvas::cutout(&CARVED_BRICK_BAND, OYA_BRICK_PAL)).blit(img, at(19), 255);
    // Le hokai-seki, blanc et veine.
    Canvas::tiled(&STONE, HOKAI_PAL).fibers(color(HOKAI_PAL, 'd'), 6, 3, 7, false, 339).sprinkle(&["c"], HOKAI_PAL, 20, 340).blit(img, at(20), 255);
    // Le sagan et l'akasagan : dessus, flanc en strates, dessous, flanc sculpte de vagues seigaiha, flanc taille.
    for (k, pal, seed) in [(21u16, SAGAN_PAL, 341u32), (26, AKASAGAN_PAL, 351)] {
        Canvas::tiled(&POLISHED, pal).sprinkle(&["a"], pal, 30, seed).sprinkle(&["c"], pal, 20, seed + 1).blit(img, at(k), 255);
        Canvas::tiled(&SAGAN_SIDE, pal).sprinkle(&["a"], pal, 16, seed + 2).blit(img, at(k + 1), 255);
        Canvas::tiled(&SAGAN_SIDE, pal).sprinkle(&["a", "j"], pal, 40, seed + 3).blit(img, at(k + 2), 255);
        Canvas::tiled(&SAGAN_CARVED, pal).blit(img, at(k + 3), 255);
        Canvas::tiled(&SAGAN_CUT, pal).sprinkle(&["a"], pal, 12, seed + 4).blit(img, at(k + 4), 255);
    }
    Canvas::tiled(&SAND, AKASUNA_PAL).sprinkle(&["a"], AKASUNA_PAL, 30, 361).sprinkle(&["c"], AKASUNA_PAL, 22, 362).blit(img, at(31), 255);
    // Les briques de doro et d'urushi.
    bricks(&SMALL_BRICKS, DORO_BRICK_PAL, 363).blit(img, at(32), 255);
    bricks(&SMALL_BRICKS, URUSHI_BRICK_PAL, 365).blit(img, at(33), 255);
    carved(URUSHI_BRICK_PAL, 367).blit(img, at(34), 255);
    // L'ardoise : de muraille, polie, en briques (fendues), en carreaux (fendus), sculptee.
    Canvas::tiled(&WALL, SLATE_BRICK_PAL).lock(SLATE_BRICK_PAL, "j").sprinkle(&["a"], SLATE_BRICK_PAL, 30, 369).sprinkle(&["c"], SLATE_BRICK_PAL, 16, 370).blit(img, at(35), 255);
    Canvas::tiled(&POLISHED, SLATE_BRICK_PAL).sprinkle(&["a"], SLATE_BRICK_PAL, 12, 371).blit(img, at(36), 255);
    let sb = bricks(&SMALL_BRICKS, SLATE_BRICK_PAL, 373);
    sb.clone().blit(img, at(37), 255);
    cracked(sb, CRACK_LIGHT).blit(img, at(38), 255);
    let tiles = bricks(&SLATE_TILES, SLATE_BRICK_PAL, 375);
    tiles.clone().blit(img, at(39), 255);
    cracked(tiles, CRACK_LIGHT).blit(img, at(40), 255);
    carved(SLATE_BRICK_PAL, 377).blit(img, at(41), 255);
    // L'io-ishi, jaune et poreux, et le shinsha, rouge vermillon veine de sombre : bruts, polis, en briques,
    // sculptes (l'io-ishi d'un visage de mochi souffre, le shinsha d'une araignee des grottes).
    let io = rock(IO_PAL, 379).sprinkle(&["d"], IO_PAL, 34, 380).sprinkle(&["dd", "d."], IO_PAL, 8, 381).sprinkle(&["m"], IO_PAL, 14, 382);
    io.blit(img, at(42), 255);
    polished(IO_PAL, 383).blit(img, at(43), 255);
    bricks(&SMALL_BRICKS, IO_PAL, 385).blit(img, at(44), 255);
    Canvas::tiled(&IO_FACE, IO_PAL).lock(IO_PAL, "j").sprinkle(&["a"], IO_PAL, 8, 387).blit(img, at(45), 255);
    let shu = rock(SHINSHA_PAL, 389).fibers(color(SHINSHA_PAL, 'm'), 5, 2, 6, false, 390).sprinkle(&["d"], SHINSHA_PAL, 16, 391);
    shu.blit(img, at(46), 255);
    polished(SHINSHA_PAL, 393).blit(img, at(47), 255);
    bricks(&SMALL_BRICKS, SHINSHA_PAL, 395).blit(img, at(48), 255);
    Canvas::tiled(&KUMO, SHINSHA_PAL).lock(SHINSHA_PAL, "j").sprinkle(&["a"], SHINSHA_PAL, 8, 397).blit(img, at(49), 255);
    // Les kuro-renga des forteresses de Yomi, noirs aux joints rouge sombre : en briques, fendus, sculptes (un masque
    // d'oni dans son cadre) ; les beni-renga, rouge sang.
    let kuro = bricks(&SMALL_BRICKS, KURO_PAL, 399);
    kuro.clone().blit(img, at(50), 255);
    cracked(kuro, CRACK_LIGHT).blit(img, at(51), 255);
    Canvas::tiled(&ONI_MASK, KURO_PAL).lock(KURO_PAL, "j").sprinkle(&["a"], KURO_PAL, 8, 401).blit(img, at(52), 255);
    bricks(&SMALL_BRICKS, BENI_PAL, 403).blit(img, at(53), 255);
    // Le sumi-ishi des bastions, noir d'encre : dessus, flanc veine, poli, en briques (fendues), sculpte d'une hure
    // de sanglier ; le dore, seme de paillettes d'or.
    let sumi = rock(SUMI_PAL, 405).sprinkle(&["d"], SUMI_PAL, 30, 406);
    sumi.clone().blit(img, at(54), 255);
    Canvas::tiled(&STONE, SUMI_PAL).fibers(color(SUMI_PAL, 'd'), 6, 2, 6, false, 407).sprinkle(&["c"], SUMI_PAL, 16, 408).blit(img, at(55), 255);
    Canvas::tiled(&POLISHED, SUMI_PAL).sprinkle(&["a"], SUMI_PAL, 10, 409).blit(img, at(56), 255);
    let sb = bricks(&SMALL_BRICKS, SUMI_PAL, 411);
    sb.clone().blit(img, at(57), 255);
    cracked(sb, CRACK_LIGHT).blit(img, at(58), 255);
    Canvas::tiled(&BOAR_FACE, SUMI_PAL).lock(SUMI_PAL, "j").sprinkle(&["a"], SUMI_PAL, 8, 413).blit(img, at(59), 255);
    sumi.sprinkle(&["m"], SUMI_PAL, 26, 415).sprinkle(&["mm", "m."], SUMI_PAL, 6, 416).blit(img, at(60), 255);
    // La tama du Ryujin : une coquille noire et violette, piquetee de reflets d'ame magenta.
    rock(TAMA_PAL, 417).sprinkle(&["m"], TAMA_PAL, 18, 418).sprinkle(&["c", "c"], TAMA_PAL, 10, 419).blit(img, at(61), 255);
    // Les jūbako : une laque nacree (nue) ou de sa teinture, un lustre en biais, un cadre sombre, des ferrures d'or.
    for k in 0..17u16 {
        let base = if k == 0 { 0x9868AC } else { shared::dyes::RGB[(k - 1) as usize] };
        jubako(base).blit(img, at(62 + k), 255);
    }
    // Le crane de gashadokuro : son visage (au sol, dans le bas de la tuile ; adosse, au milieu), son crane nu.
    skull(Some(16.0)).blit(img, at(79), 255);
    skull(Some(8.0)).blit(img, at(80), 255);
    skull(None).blit(img, at(81), 255);
    // Les autres tetes (D16c), dans l'ordre de `dokuro::HONE` : leur visage au sol, adosse, puis le reste.
    for k in 0..6u16 {
        head(k, Some(16.0)).blit(img, at(237 + 3 * k), 255);
        head(k, Some(8.0)).blit(img, at(238 + 3 * k), 255);
        head(k, None).blit(img, at(239 + 3 * k), 255);
    }
    // Le bloc de koban : des pieces d'or ovales empilees en quinconce ; le bloc de tamahagane : un acier sombre
    // aux vagues de trempe ; le coeur du phare tōrō : l'etoile d'Orochi, blanche et brulante.
    koban_block().blit(img, at(82), 255);
    tamahagane_block().blit(img, at(83), 255);
    toro_core().blit(img, at(84), 255);
    toro_shell().blit(img, at(85), 255);
    // La sasayaki-goke : sa mousse noire aux lueurs ; le mimi-goke (dessus, cote), ses vrilles au repos et
    // eveillees, le cristal de l'accorde ; le sakebi-goke (cote, machoires) ; la haha-goke (dessus, cote).
    goke(0).blit(img, at(86), 255);
    goke(1).blit(img, at(87), 255);
    goke(2).blit(img, at(88), 255);
    tendrils(false).blit(img, at(89), 255);
    tendrils(true).blit(img, at(90), 255);
    goke_crystal().blit(img, at(91), 255);
    goke(3).blit(img, at(92), 255);
    goke(4).blit(img, at(93), 255);
    goke(5).blit(img, at(94), 255);
    goke(6).blit(img, at(95), 255);
    // Le shinbitsu : sa face au fermoir de jade, son dessus, son flanc.
    shinbitsu(0).blit(img, at(96), 255);
    shinbitsu(1).blit(img, at(97), 255);
    shinbitsu(2).blit(img, at(98), 255);
    // Le palais celeste : les briques celestes, le jade lilas, le bout et le flanc de son pilier, le shakujo.
    celestial(0).blit(img, at(99), 255);
    celestial(1).blit(img, at(100), 255);
    celestial(2).blit(img, at(101), 255);
    celestial(3).blit(img, at(102), 255);
    celestial(4).blit(img, at(103), 255);
    // La glycine celeste : sa tige, son bouton, son bouton fane.
    glycine(0).blit(img, at(104), 255);
    glycine(1).blit(img, at(105), 255);
    glycine(2).blit(img, at(106), 255);
    // La jishaku-ishi : son dessus, son flanc.
    jishaku(true).blit(img, at(107), 255);
    jishaku(false).blit(img, at(108), 255);
    // L'ezu-dai : son dessus, son flanc, sa facade.
    ezudai(0).blit(img, at(109), 255);
    ezudai(1).blit(img, at(110), 255);
    ezudai(2).blit(img, at(111), 255);
    // Le palais de Ryugu : sa pierre, ses briques, sa pierre sombre, sa lanterne.
    for k in 0..4u16 {
        ryugu(k as u8).blit(img, at(112 + k), 255);
    }
    // Le kanju, endormi et eveille.
    kanju(false).blit(img, at(118), 255);
    kanju(true).blit(img, at(119), 255);
    // Le kaimen, sec et gorge d'eau.
    kaimen(false).blit(img, at(116), 255);
    kaimen(true).blit(img, at(117), 255);
    // Les umi-hotaru : leur flanc, leur dessus ; la roche ardente.
    umihotaru(false).blit(img, at(120), 255);
    umihotaru(true).blit(img, at(121), 255);
    ardent().blit(img, at(122), 255);
    // La roche de shōnyū (et les concretions qui en sont faites).
    shonyu().blit(img, at(123), 255);
    // Le suishō : son bloc, sa roche-mere, son cristal, le kage-shōji ; les pousses et le cristal en main.
    suisho(0).blit(img, at(124), 255);
    suisho(1).blit(img, at(125), 255);
    suisho(2).blit(img, at(126), 255);
    let smoke: Vec<(char, u32)> = vec![('w', 0x2A1E18), ('p', 0x4A4252), ('q', 0x3C3646)];
    Canvas::tiled(&SHOJI, &smoke).lock(&smoke, "w").sprinkle(&["q"], &smoke, 26, 92).blit(img, at(127), 255);
    for k in 0..4u8 {
        bud_icon(k).blit(img, at(224 + k as u16), 255);
    }
    // La sasayaki-suji, les veines de la mousse des murmures.
    suji().blit(img, at(228), 255);
    // Le hachi : la terre cuite de son flanc, son bord et sa terre vus d'en haut.
    hachi(false).blit(img, at(232), 255);
    hachi(true).blit(img, at(233), 255);
    // L'ashiba : son plancher de lattes de bambou, son chant, ses croisillons noues de corde (ajoures).
    ashiba(0).blit(img, at(234), 255);
    ashiba(1).blit(img, at(235), 255);
    ashiba(2).blit(img, at(236), 255);
    // Les kakejiku : le dos de papier fort et sa tranche ; puis chaque peinture, case par case (voir `kakejiku`).
    drawn(true, |x, y| {
        let g = (shared::util::hash(x as i32, y as i32, 0, 453) & 15) as f32;
        0xFF00_0000 | tone(0x8A6A48, 0.9 + g * 0.012 + if (y as i32) % 8 == 0 { -0.1 } else { 0.0 })
    })
    .blit(img, t::KAKEJIKU, 255);
    // Quatre cases par tuile, seize pixels par bloc ; chaque pixel moyenne quatre points de la peinture.
    for q in 0..shared::kakejiku::tiles().div_ceil(4) {
        let canvas = drawn(false, move |x, y| {
            let (qx, qy) = ((x >= 16.0) as u16, (y >= 16.0) as u16);
            let Some((k, col, row)) = shared::kakejiku::cell_at(4 * q + 2 * qy + qx) else { return 0 };
            let (px, py) = (x - 16.0 * qx as f32, y - 16.0 * qy as f32);
            let mut sum = [0u32; 3];
            for (sx, sy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                let c = crate::kakejiku::paint(k, col as f32 + (px + sx) / 16.0, row as f32 + (py + sy) / 16.0);
                for (a, s) in sum.iter_mut().enumerate() {
                    *s += (c >> (16 - 8 * a)) & 255;
                }
            }
            0xFF00_0000 | (sum[0] / 4) << 16 | (sum[1] / 4) << 8 | sum[2] / 4
        });
        let (k, col, row) = shared::kakejiku::cell_at(4 * q).unwrap_or((0, 0, 0));
        canvas.blit(img, shared::kakejiku::cell(k, col, row).0, 255);
    }
    // La tokonoma : un fond de soie tissee et un cadre de laque ; la hotaru-tokonoma : un fond de nuit pique de
    // lueurs et un cadre d'un bleu-vert luisant.
    for (k, (back, wood, glow)) in [(0xC8A878u32, 0x3A2418u32, false), (0x1A2E48, 0x2A8A8A, true)].into_iter().enumerate() {
        drawn(true, move |x, y| {
            let g = (shared::util::hash(x as i32, y as i32, k as i32, 451) & 15) as f32;
            let weave = if (x as i32 / 2 + y as i32 / 2) % 2 == 0 { 1.04 } else { 0.94 };
            let c = if glow && g > 13.5 { 0x9AF4E8 } else { tone(back, weave + g * 0.006) };
            0xFF00_0000 | c
        })
        .blit(img, t::TOKONOMA + 2 * k as u16, 255);
        drawn(true, move |x, y| {
            let g = (shared::util::hash(x as i32, y as i32, k as i32, 452) & 15) as f32;
            let grain = ((y * 0.7 + (x * 0.3).sin() * 2.0) as i32 % 5) as f32;
            let c = if glow && (x as i32 + y as i32) % 9 == 0 { 0x8AF0E0 } else { tone(wood, 0.85 + grain * 0.05 + g * 0.004) };
            0xFF00_0000 | c
        })
        .blit(img, t::TOKONOMA + 2 * k as u16 + 1, 255);
    }
    // La funki-ishi (flanc, dessus troue d'un event) ; l'iō-toge en main, dressee.
    funki(false).blit(img, at(229), 255);
    funki(true).blit(img, at(230), 255);
    // Le chikuonki : un coffre de keyaki laque, cadre clair et panneau sombre, clous de laiton aux coins ; dessus,
    // le plateau noir a sillons, son bord de laiton et son axe.
    drawn(true, |x, y| {
        let g = (shared::util::hash(x as i32, y as i32, 0, 461) & 15) as f32;
        let grain = ((y * 0.45 + (x * 0.35).sin() * 1.6) as i32 % 4) as f32;
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        let corner = [(3.0, 3.0), (29.0, 3.0), (3.0, 29.0), (29.0, 29.0)].iter().any(|(cx, cy)| (x - cx).hypot(y - cy) < 1.6);
        let c = if corner {
            0xE8C060
        } else if edge < 3.0 {
            tone(0x8A5A34, 0.95 + grain * 0.04 + g * 0.004)
        } else if edge < 4.0 {
            0x3A2018
        } else {
            tone(0x5A3420, 0.9 + grain * 0.05 + g * 0.006)
        };
        0xFF00_0000 | c
    })
    .blit(img, t::CHIKUONKI, 255);
    drawn(true, |x, y| {
        let g = (shared::util::hash(x as i32, y as i32, 1, 461) & 15) as f32;
        let r = (x - 16.0).hypot(y - 16.0);
        let c = if r < 1.6 {
            0xE8C060
        } else if r < 4.0 {
            0xC83A2E
        } else if r < 12.5 {
            if (r * 1.4) as i32 % 2 == 0 { 0x2A2632 } else { 0x1A1820 }
        } else if r < 13.5 {
            0xD8A848
        } else {
            let grain = ((x * 0.45 + (y * 0.35).sin() * 1.6) as i32 % 4) as f32;
            tone(0x6A4028, 0.92 + grain * 0.05 + g * 0.005)
        };
        0xFF00_0000 | c
    })
    .blit(img, t::CHIKUONKI + 1, 255);
    // La note qui s'echappe du chikuonki : une croche vermillon cernee d'encre.
    drawn(false, |x, y| {
        let head = |x: f32, y: f32| ((x - 11.0) / 5.2).powi(2) + ((y - 23.0) / 3.6).powi(2);
        let stem = |x: f32, y: f32| (14.6..17.0).contains(&x) && (5.0..23.0).contains(&y);
        let flag = |x: f32, y: f32| {
            let t = (y - 5.0) / 9.0;
            (0.0..1.0).contains(&t) && (x - (16.0 + 7.0 * t.sqrt())).abs() < 1.6
        };
        let fill = |x: f32, y: f32| head(x, y) < 1.0 || stem(x, y) || flag(x, y);
        if fill(x, y) {
            0xFFE8_4A3A
        } else if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| fill(x + dx, y + dy)) {
            0xFF1E_1C28
        } else {
            0
        }
    })
    .blit(img, t::ONPU, 255);
    let upside: Vec<String> = DRIP.iter().rev().map(|r| r.to_string()).collect();
    let toge: &Pal = &[('a', 0xA88A18), ('b', 0xD8B828), ('c', 0xF8E070)];
    Canvas::cutout(&upside, toge).blit(img, at(231), 255);
    // Les coraux sango : dans l'ordre de leurs blocs (`shared::sango`), apres les cases des cartes.
    for k in 0..30u8 {
        sango(k).blit(img, at(192 + k as u16), 255);
    }
}

/// Le kanju, le joyau des marees : une cage de bois flotte sombre aux traverses de cuivre vert-de-gris, et au
/// milieu le joyau, ferme (bleu nuit) quand il dort, ouvert (un oeil d'or sur l'eau claire) quand il veille.
fn kanju(awake: bool) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, awake as i32, 641) & 15) as f32 - 7.5) * 0.03;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let (u, v) = (x / n - 0.5, y / n - 0.5);
        let r = (u * u + v * v).sqrt();
        let c = if edge < 3.0 || u.abs() < 0.04 || v.abs() < 0.04 {
            if (xi + yi) % 7 == 0 { tone(0x4E9A7A, 1.0) } else { tone(0x6A4A2E, 1.0 + grain) }
        } else if r < 0.28 {
            if awake {
                if r < 0.1 { tone(0x201810, 1.0) } else if r < 0.2 { tone(0xE8B840, 1.1 - r) } else { tone(0x9AE8F0, 1.0 + grain) }
            } else {
                tone(0x1E3A6A, 1.0 + grain - r)
            }
        } else {
            tone(0x30485A, 1.0 + grain)
        };
        0xFF00_0000 | c
    })
}

/// Les umi-hotaru, les lucioles de mer : un flanc vert d'algue a bandes verticales plus sombres, pique de points
/// clairs ; leur dessus, un bouton de lumiere vert-jaune au milieu d'une collerette verte.
fn umihotaru(top: bool) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, top as i32, 651) & 15) as f32 - 7.5) * 0.03;
        let c = if top {
            let (u, v) = (x / n - 0.5, y / n - 0.5);
            let r = (u * u + v * v).sqrt();
            if r < 0.16 {
                tone(0xE8FF9A, 1.05 - r)
            } else if r < 0.26 {
                tone(0xA8E05A, 1.0 + grain)
            } else {
                tone(0x4E8A3A, 1.0 + grain)
            }
        } else {
            let band = if (xi / 3) % 2 == 0 { 1.0 } else { 0.82 };
            if shared::util::hash(xi, yi, 2, 652) % 23 == 0 {
                tone(0xC8F08A, 1.0)
            } else {
                tone(0x5A9A40, band + grain - y / n * 0.15)
            }
        };
        0xFF00_0000 | c
    })
}

/// Le suishō, `k` : 0 le bloc (des facettes lilas pales, en losanges, aux aretes violettes), 1 la roche-mere (le
/// meme, piquee de creux sombres ou percent de petits cristaux clairs), 2 le cristal des pousses (plus clair, presque
/// blanc).
fn suisho(k: u8) -> Canvas {
    drawn(true, move |x, y| {
        let (u, v) = ((x + y * 0.5) / 7.0, (y - x * 0.5 + 32.0) / 7.0);
        let (fu, fv) = (u.fract(), v.fract());
        let cell = hash(u as i32, v as i32, k as i32, 681) % 3;
        let edge = fu < 0.14 || fv < 0.14;
        let c = match k {
            2 => {
                if edge {
                    0xB8A0F0
                } else if fu + fv < 0.8 {
                    [0xFAF6FF, 0xEDE4FF, 0xFFFFFF][cell as usize]
                } else {
                    [0xD8CCFA, 0xCCBCF4, 0xE2D8FF][cell as usize]
                }
            }
            _ => {
                let pit = k == 1 && hash(u as i32, v as i32, 9, 682) % 4 == 0 && (fu - 0.5).abs() < 0.3 && (fv - 0.5).abs() < 0.3;
                if pit {
                    if (fu - 0.5).abs() < 0.1 && (fv - 0.5).abs() < 0.12 { 0xF4EEFF } else { 0x4A3878 }
                } else if edge {
                    0x6A50A8
                } else if fu + fv < 0.8 {
                    [0xC8B4F0, 0xB8A2E8, 0xD4C4F6][cell as usize]
                } else {
                    [0x9C84D4, 0x8C74C8, 0xA892DC][cell as usize]
                }
            }
        };
        0xFF00_0000 | c
    })
}

/// L'image en main d'une pousse de suishō (`k` 0 a 2) ou du cristal de roche (3) : une a cinq aiguilles de cristal
/// dressees, de plus en plus hautes, claires a gauche, ombrees a droite, cernees de violet.
/// La sasayaki-suji : des veines bleu nuit qui se ramifient sur un fond vide, avec des points d'un cyan pale ou
/// elles se croisent (le motif se raccorde d'une case a l'autre).
fn funki(top: bool) -> Canvas {
    drawn(true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 7, 691) & 15) as f32 - 7.5) * 0.03;
        // Une croute de soufre bosselee, des veines rouille, des trous ou fume le gaz.
        let bump = ((x * 0.45).sin() + (y * 0.38 + (x * 0.2).cos() * 2.0).sin()) * 0.06;
        let pit = shared::util::hash(xi / 3, yi / 3, 5, 692) % 23 == 0;
        let rust = ((x * 0.31 + y * 0.17).sin() * (y * 0.23).cos()).abs() < 0.05;
        let c = if top {
            let d = ((x - 15.5).powi(2) + (y - 15.5).powi(2)).sqrt();
            if d < 4.0 {
                tone(0x2A2010, 1.0 + grain)
            } else if d < 6.0 {
                tone(0x8A5A18, 1.0 + grain)
            } else if d < 7.0 {
                tone(0xF8E890, 1.0 + grain)
            } else {
                tone(0xE0C030, 1.0 + bump + grain)
            }
        } else if pit {
            tone(0x4A3A14, 1.0)
        } else if rust {
            tone(0xB06A20, 1.0 + grain)
        } else {
            tone(0xE0C030, 1.0 + bump + grain)
        };
        c
    })
}

fn ashiba(k: u8) -> Canvas {
    drawn(k != 2, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 3, 711) & 15) as f32 - 7.5) * 0.012;
        let cane = |c: u32, k: f32| tone(c, k + grain);
        match k {
            // Le plancher : des lattes de bambou de quatre pixels, leurs noeuds, deux liens de corde.
            0 => {
                let lath = yi / 4;
                let edge = yi % 4 == 3;
                let knot = (xi + lath * 11) % 16 == 0;
                if (xi == 5 || xi == 26) && yi % 4 != 3 {
                    cane(0x9A7A4A, 1.0)
                } else if edge {
                    cane(0x7A8A3A, 0.8)
                } else if knot {
                    cane(0x8A9A40, 0.85)
                } else {
                    cane(if lath % 2 == 0 { 0xC8C060 } else { 0xB4B050 }, 1.0)
                }
            }
            // Le chant du plancher : une tige couchee.
            1 => {
                let band = yi % 16;
                if band < 3 || band > 12 {
                    cane(0x7A8A3A, 0.85)
                } else if (xi + yi / 16 * 7) % 12 == 0 {
                    cane(0x8A9A40, 0.85)
                } else {
                    cane(0xBCB858, 1.0)
                }
            }
            // Les croisillons : deux tiges en X, une traverse en bas, des noeuds de corde ; le reste a jour.
            _ => {
                let d1 = (x - y).abs();
                let d2 = (x + y - 31.0).abs();
                let rope = (d1 < 3.0 && d2 < 3.0) || ((xi < 3 || xi > 28) && (yi > 26 || yi < 3));
                if rope {
                    0xFFC8_B080
                } else if d1 < 1.6 || d2 < 1.6 {
                    0xFF00_0000 | cane(0xB8B455, 1.0)
                } else if yi >= 26 && yi <= 28 {
                    0xFF00_0000 | cane(0xA8A84A, 0.95)
                } else {
                    0
                }
            }
        }
    })
}

fn hachi(top: bool) -> Canvas {
    drawn(true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 3, 701) & 15) as f32 - 7.5) * 0.008;
        if top {
            // Vu d'en haut, la case du pot va de 10 a 22 : le bord de terre cuite, puis la terre.
            let d = (x - 15.5).abs().max((y - 15.5).abs());
            if d < 4.5 {
                let crumb = shared::util::hash(xi, yi, 4, 702) % 5 == 0;
                tone(if crumb { 0x5A3A22 } else { 0x3C2614 }, 1.0 + grain)
            } else {
                tone(0xB4602E, 1.06 + grain)
            }
        } else {
            // Le flanc : la terre cuite, un liseré clair sous le bord, des traces de tour.
            let band = (yi % 16) < 2;
            let ring = (yi % 16) == 6 || (yi % 16) == 11;
            let c = if band { 0xE09058 } else if ring { 0xA85A30 } else { 0xC8703A };
            tone(c, 1.0 + grain)
        }
    })
}

fn suji() -> Canvas {
    drawn(false, move |x, y| {
        let w = std::f32::consts::TAU / N as f32;
        let a = (2.0 * w * x + 1.6 * (w * y).sin()).sin();
        let b = (3.0 * w * y + 1.4 * (2.0 * w * x).sin()).sin();
        let c = (w * (x + y) + 1.2 * (3.0 * w * y).cos()).sin();
        let (xi, yi) = (x as i32, y as i32);
        let near = [a.abs() < 0.16, b.abs() < 0.14, c.abs() < 0.12];
        let n = near.iter().filter(|v| **v).count();
        if n >= 2 {
            0xFF9C_F0F0
        } else if n == 1 {
            if shared::util::hash(xi, yi, 5, 681) % 9 == 0 {
                0xFF2A_7C88
            } else if a.abs() < 0.07 || b.abs() < 0.06 {
                0xFF0C_2E3A
            } else {
                0xFF14_4652
            }
        } else {
            0
        }
    })
}

fn bud_icon(k: u8) -> Canvas {
    let spikes: &[(f32, f32, f32)] = match k {
        0 => &[(16.0, 4.0, 10.0), (21.0, 2.5, 6.0)],
        1 => &[(15.0, 4.5, 15.0), (21.0, 3.0, 9.0), (10.0, 2.5, 7.0)],
        2 => &[(16.0, 5.0, 20.0), (22.0, 3.5, 13.0), (9.5, 3.0, 11.0)],
        _ => &[(16.0, 5.0, 27.0), (23.0, 3.5, 17.0), (9.0, 3.5, 19.0), (12.5, 2.5, 10.0), (20.0, 2.5, 9.0)],
    };
    let spikes = spikes.to_vec();
    drawn(false, move |x, y| {
        let mut out = 0;
        for (cx, w, h) in spikes.iter() {
            let (top, foot) = (31.0 - h, 31.0);
            if y < top || y > foot {
                continue;
            }
            // Une pointe sur les deux premiers tiers de la largeur, puis le fut droit.
            let reach = ((y - top) / (w * 1.6)).min(1.0) * w;
            let dx = x + 0.5 - cx;
            if dx.abs() <= reach + 0.5 {
                out = if dx.abs() > reach - 0.6 {
                    0xFF5A_40A0
                } else if dx < 0.0 {
                    0xFFF0_E8FF
                } else {
                    0xFFB8_A4EC
                };
            }
        }
        out
    })
}

/// La roche de shōnyū : un calcaire beige rose en couches ondulees, de minces coulees plus claires qui descendent,
/// quelques grains sombres.
fn shonyu() -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 7, 671) & 15) as f32 - 7.5) * 0.025;
        // Des couches ondulees : la hauteur, decalee d'une vague le long de x.
        let wave = (x / n * std::f32::consts::TAU * 2.0).sin() * 1.2;
        let band = ((y + wave) / 4.0).floor() as i32;
        let shade = [1.0, 0.92, 1.06, 0.96, 0.88, 1.02][band.rem_euclid(6) as usize];
        // Des coulees : certaines colonnes plus claires, plus longues vers le bas.
        let streak = shared::util::hash(xi, 0, 3, 672) % 7 == 0 && (shared::util::hash(xi, 1, 3, 673) % 16) as f32 <= y;
        let c = if shared::util::hash(xi, yi, 2, 674) % 53 == 0 {
            tone(0x6A4E3E, 1.0)
        } else if streak {
            tone(0xD8B8A0, 1.04 + grain)
        } else {
            tone(0xA8846C, shade + grain)
        };
        0xFF00_0000 | c
    })
}

/// La roche ardente : une pierre noire et rouge de braise, fendue de veines orange vif qui luisent (les bords
/// d'un pavage de plaques tirees au hasard), plus chaudes au creux des fentes.
fn ardent() -> Canvas {
    drawn(true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 5, 661) & 15) as f32 - 7.5) * 0.04;
        // La distance au bord de la plaque : les deux centres les plus proches d'une grille de 9.
        let cell = 9i32;
        let (cx, cy) = (xi.div_euclid(cell), yi.div_euclid(cell));
        let mut d = [f32::MAX, f32::MAX];
        for j in -1..=1 {
            for i in -1..=1 {
                let h = shared::util::hash((cx + i).rem_euclid(N as i32 / cell + 1), (cy + j).rem_euclid(N as i32 / cell + 1), 0, 662);
                let px = ((cx + i) * cell) as f32 + 1.0 + (h % 7) as f32;
                let py = ((cy + j) * cell) as f32 + 1.0 + ((h >> 4) % 7) as f32;
                let r = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
                if r < d[0] {
                    d = [r, d[0]];
                } else if r < d[1] {
                    d[1] = r;
                }
            }
        }
        let gap = d[1] - d[0];
        let c = if gap < 0.9 {
            tone(0xFFB040, 1.1)
        } else if gap < 1.8 {
            tone(0xE05A18, 1.0 + grain)
        } else if gap < 2.8 {
            tone(0x7A2412, 1.0 + grain)
        } else {
            tone(0x3A1A18, 1.0 + grain)
        };
        0xFF00_0000 | c
    })
}

/// Le kaimen, l'eponge de mer : un jaune de paille crible de pores ronds, plus sombres au fond ; gorge d'eau, un ocre
/// fonce, luisant, aux pores pleins d'eau.
fn kaimen(wet: bool) -> Canvas {
    drawn(true, move |x, y| {
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, wet as i32, 631) & 15) as f32 - 7.5) * 0.03;
        let base = if wet { 0x9C8A2E } else { 0xD8C850 };
        // Des pores de deux tailles, places au hasard sur une grille.
        let mut f = 1.0 + grain;
        for (cell, size) in [(8i32, 2.6f32), (5, 1.4)] {
            let (cx, cy) = (xi.div_euclid(cell), yi.div_euclid(cell));
            let h = shared::util::hash(cx, cy, cell, 632 + wet as u32);
            let (px, py) = ((cx * cell) as f32 + 1.5 + (h % 5) as f32, (cy * cell) as f32 + 1.5 + ((h >> 4) % 5) as f32);
            let r = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
            if r < size {
                f = if wet { 0.55 } else { 0.62 } + r / size * 0.2;
            } else if r < size + 0.8 {
                f = 1.12;
            }
        }
        let mut c = tone(base, f);
        if wet && f < 0.8 && shared::util::hash(xi, yi, 3, 633) % 4 == 0 {
            c = tone(0x5A7AA8, 1.0);
        }
        0xFF00_0000 | c
    })
}

/// Le palais de Ryugu, `k` : 0 la pierre (des plaques bleu-vert, comme d'ecailles usees par la mer), 1 les briques
/// (des pierres taillees claires aux joints sombres), 2 la pierre sombre (un vert de fond de mer, des lignes en
/// grecques), 3 la lanterne (un globe de nacre qui luit dans un cadre de pierre de Ryugu sombre).
fn ryugu(k: u8) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, k as i32, 621) & 15) as f32 - 7.5) * 0.025;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let (u, v) = (x / n, y / n);
        let c = match k {
            0 => {
                // Des plaques de tailles inegales, chacune de sa teinte entre le bleu-vert et le vert d'eau.
                let cell = shared::util::hash(xi / 8 + (yi / 8) % 2 * 3, yi / 6, 0, 622);
                let tint = [0x5FA89A, 0x6FB8A8, 0x4E9A8E, 0x7CC2B0][(cell % 4) as usize];
                let seam = xi % 8 == 0 || yi % 6 == 0;
                if seam { tone(0x3E7A72, 1.0) } else { tone(tint, 1.0 + grain) }
            }
            1 => {
                // Des briques en quinconce, claires, aux joints sombres.
                let row = yi / 8;
                let off = if row % 2 == 0 { 0 } else { 8 };
                let seam = yi % 8 == 0 || (xi + off) % 16 == 0;
                if seam { tone(0x2E6A64, 1.0) } else { tone(0x78C4B4, 1.0 + grain - (y % 8.0) * 0.01) }
            }
            2 => {
                // Le fond sombre, un cadre et une grecque claire au milieu.
                let mut c = tone(0x284A3E, 1.0 + grain);
                if edge < 2.0 {
                    c = tone(0x3C6A5A, 1.0);
                }
                let (a, b) = ((u - 0.5).abs(), (v - 0.5).abs());
                let ring = (a.max(b) - 0.28).abs() < 0.035 || ((a.max(b) - 0.14).abs() < 0.035 && !(u > 0.5 && b < 0.06));
                if ring {
                    c = tone(0x5C9480, 1.0);
                }
                c
            }
            _ => {
                // Le globe de nacre dans son cadre : des coins sombres, des montants, la lueur au centre.
                let r = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
                if edge < 2.5 || (u - 0.5).abs() < 0.03 || (v - 0.5).abs() < 0.03 {
                    tone(0x30584C, 1.0 + grain)
                } else if r < 0.42 {
                    tone(0xD8F4F0, 1.0 + (0.42 - r) * 0.5 + grain * 0.5)
                } else {
                    tone(0x9AD8CC, 1.0 + grain)
                }
            }
        };
        0xFF00_0000 | c
    })
}

/// Un corail sango, `k` dans l'ordre de ses blocs : le bloc (0-9), le corail (10-19), l'eventail (20-29), chacun
/// vivant (ses cinq couleurs) puis blanchi (un gris d'os). Chaque couleur a son dessin : le kuda-sango ses tubes, le
/// momo-sango ses circonvolutions, l'awa-sango ses bulles, l'hi-sango ses flammes, le tsuno-sango ses cornes.
fn sango(k: u8) -> Canvas {
    let (form, color, dead) = (k / 10, k % 5, k % 10 >= 5);
    let base = if dead { 0xB4ACA2 } else { shared::sango::RGB[color as usize] };
    drawn(form == 0, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, k as i32, 611) & 15) as f32 - 7.5) * 0.03;
        let (u, v) = (x / n, y / n);
        let tau = std::f32::consts::TAU;
        match form {
            0 => {
                // Le bloc : sa matiere poreuse, le dessin de sa couleur en creux et en relief.
                let f = match color {
                    0 => {
                        let (cu, cv) = ((u * 4.0).fract() - 0.5, (v * 4.0).fract() - 0.5);
                        let r = (cu * cu + cv * cv).sqrt();
                        if r < 0.16 { 0.55 } else if r < 0.3 { 1.15 } else { 1.0 }
                    }
                    1 => {
                        let w = ((u * 3.0 * tau).sin() * 0.12 + v * 5.0).fract();
                        if w < 0.22 { 0.7 } else if w > 0.8 { 1.12 } else { 1.0 }
                    }
                    2 => {
                        let h = shared::util::hash(xi / 4, yi / 4, 2, 612);
                        let (cu, cv) = ((u * 8.0).fract() - 0.5, (v * 8.0).fract() - 0.5);
                        if h % 3 == 0 && cu * cu + cv * cv < 0.12 { 1.25 } else { 0.95 }
                    }
                    3 => {
                        let w = (u * 4.0 + ((v * 6.0).fract() - 0.5).abs() * 0.8).fract();
                        if w < 0.2 { 0.68 } else { 1.05 }
                    }
                    _ => {
                        let w = ((u + v * 0.5) * 5.0).fract();
                        if w < 0.18 { 1.2 } else if w > 0.85 { 0.72 } else { 1.0 }
                    }
                };
                0xFF00_0000 | tone(base, f + grain)
            }
            1 => {
                // Le corail : un pied, des branches qui montent et se divisent ; le reste a jour.
                let foot = (u - 0.5).abs() < 0.1 && v > 0.6;
                let mut hit = foot;
                for b in 0..5 {
                    let bx = 0.15 + 0.175 * b as f32;
                    let lean = (bx - 0.5) * (1.0 - v) * 0.6;
                    let wave = match color {
                        1 => (v * tau * 1.5).sin() * 0.05,
                        3 => ((v * 8.0).fract() - 0.5).abs() * 0.08,
                        _ => 0.0,
                    };
                    let top = 0.08 + 0.1 * ((b * 7 + color as usize) % 3) as f32;
                    if v > top && v < 0.75 && (u - (0.5 + (bx - 0.5) * (0.75 - v) / 0.6 + lean * 0.0 + wave)).abs() < 0.075 {
                        hit = true;
                    }
                    // Le bout de chaque branche : un tube, une boule, une bulle, une flamme ou une corne.
                    let tip_x = 0.5 + (bx - 0.5) * (0.75 - top) / 0.6;
                    let (du, dv) = (u - tip_x, v - top);
                    let tip = match color {
                        0 => du.abs() < 0.08 && dv.abs() < 0.06,
                        2 => du * du + dv * dv < 0.008,
                        _ => du * du + dv * dv < 0.005,
                    };
                    hit |= tip;
                }
                if !hit {
                    return 0;
                }
                let shade = 0.72 + (1.0 - v) * 0.3;
                0xFF00_0000 | tone(base, shade + grain)
            }
            _ => {
                // L'eventail : un demi-disque qui s'ouvre depuis le bas, nervure de rayons, le bord dechiquete.
                let (du, dv) = (u - 0.5, 1.0 - v);
                let r = (du * du + dv * dv).sqrt();
                let a = du.atan2(dv);
                let rim = 0.46 + ((a * 7.0).sin() * 0.03) + (shared::util::hash((a * 20.0) as i32, 0, k as i32, 613) % 3) as f32 * 0.012;
                if r > rim || dv < 0.02 || a.abs() > 1.35 {
                    return 0;
                }
                let rib = ((a * 6.0).rem_euclid(1.0) - 0.5).abs() < 0.12;
                let holes = color == 2 && shared::util::hash(xi / 3, yi / 3, k as i32, 614) % 7 == 0 && r > 0.12;
                if holes {
                    return 0;
                }
                let f = if rib { 0.62 } else { 0.86 + (r - 0.25) * 0.4 };
                0xFF00_0000 | tone(base, f + grain)
            }
        }
    })
}

/// L'ezu-dai, la table de cartographie : du bois de sugi clair. `face` : 0 le dessus (une carte de washi epinglee,
/// ses terres et sa riviere, un pinceau et une regle posees en travers) ; 1 le flanc (des rouleaux de cartes dans un
/// casier) ; 2 la facade (deux tiroirs a poignee de laiton).
fn ezudai(face: u8) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi / 3, face as i32, 501) & 15) as f32 - 7.5) * 0.025;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let plank = (y / (n / 4.0)).fract() < 0.06;
        let mut c = tone(0xB88A58, 1.0 + grain);
        if plank {
            c = tone(0x8A6238, 1.0);
        }
        if edge < 1.5 {
            c = tone(0x6E4A2A, 1.0);
        }
        let (u, v) = (x / n, y / n);
        match face {
            0 => {
                // La carte : un washi creme, ses terres vertes, une riviere bleue, des marques ; le cadre de bois.
                if (0.14..0.86).contains(&u) && (0.14..0.86).contains(&v) {
                    let land = shared::util::hash(xi / 5, yi / 5, 0, 502) % 5;
                    c = if ((u - 0.5) * 3.0 + (v * 9.0).sin() * 0.25).abs() < 0.12 {
                        tone(0x4A80C8, 1.0 + grain)
                    } else if land < 2 {
                        tone(0x8CB45C, 1.0 + grain)
                    } else {
                        tone(0xEDE2C4, 1.0 + grain)
                    };
                    if (0.14..0.17).contains(&u) || (0.83..0.86).contains(&u) || (0.14..0.17).contains(&v) || (0.83..0.86).contains(&v) {
                        c = tone(0xC8B48C, 1.0);
                    }
                }
                // Le pinceau en travers, son manche de bambou et sa pointe noire.
                if ((u - v) - 0.38).abs() < 0.03 && (0.55..0.9).contains(&u) {
                    c = if u > 0.84 { tone(0x1C1820, 1.0) } else { tone(0xD8C070, 1.0 + grain) };
                }
                // Les pointes des coins.
                for (a, b) in [(0.2, 0.2), (0.8, 0.2), (0.2, 0.8), (0.8, 0.8)] {
                    if (u - a).abs() < 0.025 && (v - b).abs() < 0.025 {
                        c = tone(0xB0303A, 1.0);
                    }
                }
            }
            1 => {
                // Le casier : quatre cases sombres, un rouleau de washi dans chacune.
                let (cu, cv) = ((u * 2.0).fract(), (v * 2.0).fract());
                if edge >= 2.0 && (0.12..0.88).contains(&cu) && (0.15..0.85).contains(&cv) {
                    let r = ((cu - 0.5).powi(2) + (cv - 0.5).powi(2)).sqrt();
                    c = if r < 0.26 { tone(0xEDE2C4, 1.0 - r + grain) } else if r < 0.3 { tone(0xA89070, 1.0) } else { tone(0x4A3220, 1.0 + grain) };
                }
            }
            _ => {
                // Deux tiroirs, une poignee de laiton au milieu de chacun.
                let dv = (v * 2.0).fract();
                if edge >= 2.0 && (0.1..0.9).contains(&u) && (0.12..0.88).contains(&dv) {
                    c = tone(0xA27448, 1.0 + grain);
                    if (u - 0.5).abs() < 0.08 && (dv - 0.5).abs() < 0.08 {
                        c = tone(0xD8B048, 1.0);
                    }
                } else if edge >= 2.0 && (0.1..0.9).contains(&u) {
                    c = tone(0x5A3A22, 1.0);
                }
            }
        }
        0xFF00_0000 | c
    })
}

/// La jishaku-ishi, la pierre d'aimant : une pierre d'ishigaki sculptee, grise, veinee de fer sombre ; le dessus porte
/// un cercle grave autour d'un coeur de fer poli, le flanc un cadre et des stries de limaille.
fn jishaku(top: bool) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, top as i32, 491) & 15) as f32 - 7.5) * 0.03;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let vein = shared::util::hash(xi / 3, (yi + xi / 2) / 3, 0, 492) % 9 == 0;
        let mut c = if vein { tone(0x3A3C44, 1.0 + grain) } else { tone(0x8C8C90, 1.0 + grain) };
        if edge < 1.0 {
            c = tone(0x4C4C52, 1.0);
        } else if edge < 2.0 {
            c = tone(0xA8A8AC, 1.0 + grain);
        }
        let (u, v) = (x - n * 0.5, y - n * 0.5);
        let r = (u * u + v * v).sqrt() / n;
        if top {
            if r < 0.14 {
                c = tone(0xC8CCD4, 1.05 - r * 2.0 + grain);
            } else if (0.26..0.31).contains(&r) {
                c = tone(0x3A3A40, 1.0);
            }
        } else if edge >= 3.0 && edge < 4.0 {
            c = tone(0x5A5A60, 1.0);
        } else if edge >= 4.0 && (x as i32 + y as i32) % 5 == 0 {
            c = tone(0x46464E, 1.0 + grain);
        }
        0xFF00_0000 | c
    })
}

/// La glycine celeste. `kind` : 0 la tige (un sarment mauve tordu en spirale, pique de lueurs lilas) ; 1 le bouton
/// (des grappes de petales lilas et blancs, serrees autour d'un coeur d'or pale) ; 2 le bouton fane (les memes
/// grappes, ternies d'un gris de cendre).
fn glycine(kind: u8) -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, kind as i32, 481) & 15) as f32 - 7.5) * 0.03;
        let c = match kind {
            0 => {
                // Des sillons en biais, comme une liane qui s'enroule ; des lueurs claires ca et la.
                let twist = ((x + y * 0.5) / (n / 4.0)).fract();
                let fleck = shared::util::hash(xi / 2, yi / 2, 0, 482) % 11 == 0;
                if fleck {
                    tone(0xD8C4F0, 1.0 + grain)
                } else if twist < 0.18 {
                    tone(0x4A2C66, 1.0 + grain)
                } else {
                    tone(0x7A4E9C, 0.9 + twist * 0.25 + grain)
                }
            }
            _ => {
                // Quatre grappes de petales, chacune un rond clair au coeur dore.
                let q = n / 2.0;
                let (u, v) = ((x % q) - q * 0.5, (y % q) - q * 0.5);
                let r = (u * u + v * v).sqrt() / (q * 0.5);
                let petal = ((v.atan2(u) * 5.0).cos() * 0.5 + 0.5) * 0.35;
                let base = if r < 0.22 {
                    0xF2D88A
                } else if r < 0.62 + petal {
                    if r < 0.4 { 0xF4ECFF } else { 0xC8A4EC }
                } else {
                    0x8A5CB8
                };
                if kind == 2 {
                    // Fane : la couleur s'en va vers un gris de cendre mauve.
                    let g = tone(base, 0.72 + grain);
                    let mix = |s: u32| ((((g >> s) & 255) * 2 + 0x5A) / 3) << s;
                    mix(16) | mix(8) | mix(0)
                } else {
                    tone(base, 1.0 + grain)
                }
            }
        };
        0xFF00_0000 | c
    })
}

/// Les pierres du palais celeste. `kind` : 0 les briques celestes (une pierre creme, des briques en quinconce aux
/// joints dores) ; 1 le jade lilas (seize carreaux mauves biseautes) ; 2 le bout de son pilier (des cadres
/// concentriques) ; 3 son flanc (des cannelures debout) ; 4 le shakujo celeste (un blanc de nacre, l'anneau d'or du
/// socle en bas).
fn celestial(kind: u8) -> Canvas {
    const CREAM: u32 = 0xE6E0AE;
    const LILAC: u32 = 0xB48CC4;
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, kind as i32, 471) & 15) as f32 - 7.5) * 0.025;
        let c = match kind {
            0 => {
                let row = (y / (n / 4.0)).floor();
                let shift = if row as i32 % 2 == 0 { 0.0 } else { n / 4.0 };
                let (u, v) = ((x + shift) % (n / 2.0), y % (n / 4.0));
                if u < 1.0 || v < 1.0 {
                    tone(0xB0A470, 1.0 + grain)
                } else if v >= n / 4.0 - 1.0 || u >= n / 2.0 - 1.0 {
                    tone(CREAM, 0.88 + grain)
                } else {
                    tone(CREAM, 1.0 + grain)
                }
            }
            1 => {
                let (u, v) = (x % (n / 4.0), y % (n / 4.0));
                let q = n / 4.0;
                if u < 1.0 || v < 1.0 {
                    tone(LILAC, 1.18 + grain)
                } else if u >= q - 1.0 || v >= q - 1.0 {
                    tone(LILAC, 0.72 + grain)
                } else {
                    tone(LILAC, 1.0 + grain)
                }
            }
            2 => {
                let ring = (x - n * 0.5 + 0.5).abs().max((y - n * 0.5 + 0.5).abs());
                let k = (ring / (n / 8.0)).floor() as i32;
                tone(LILAC, if k % 2 == 0 { 1.06 } else { 0.8 } + grain)
            }
            3 => {
                let u = x % (n / 4.0);
                let edge = y < 1.0 || y >= n - 1.0;
                tone(LILAC, if edge { 0.7 } else if u < 1.0 { 1.2 } else if u >= n / 4.0 - 1.5 { 0.74 } else { 1.0 } + grain)
            }
            _ => {
                if y >= n - n / 16.0 {
                    tone(0xE0B858, 1.0 + grain)
                } else {
                    let mid = 1.0 - ((x - n * 0.5 + 0.5).abs() / n) * 0.3;
                    tone(0xFAF6FF, mid + grain * 0.4)
                }
            }
        };
        0xFF00_0000 | c
    })
}

/// Le shinbitsu, le coffre des kami : une obsidienne violet-noir aux reflets, cerclee de jade ; la ligne du couvercle
/// aux trois quarts de la hauteur ; `kind` 0 la face (un fermoir de jade ou luit un oeil), 1 le dessus, 2 le flanc.
fn shinbitsu(kind: u8) -> Canvas {
    const STONE: u32 = 0x1A1026;
    const JADE: u32 = 0x3CB88A;
    drawn(true, move |x, y| {
        let n = N as f32;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let grain = ((shared::util::hash(x as i32, y as i32, 0, 461) & 15) as f32 - 7.5) * 0.03;
        let gleam = shared::util::hash(x as i32 / 3, y as i32 / 3, 0, 462) % 17 == 0;
        let mut c = if gleam { tone(0x5A3C8C, 1.0 + grain) } else { tone(STONE, 1.0 + grain) };
        if edge < 2.0 {
            c = tone(JADE, if edge < 1.0 { 0.6 } else { 1.0 });
        }
        let seam = (y - n * 0.36).abs() < 1.0;
        match kind {
            0 => {
                if seam {
                    c = tone(JADE, 0.75);
                }
                // Le fermoir : un carre de jade, un oeil d'ambre au milieu.
                let (u, v) = ((x - n * 0.5).abs(), (y - n * 0.42).abs());
                if u < 3.0 && v < 4.0 {
                    c = if u < 1.2 && v < 1.6 { 0xF0C040 } else { tone(JADE, 1.1) };
                }
            }
            1 => {
                if edge >= 2.0 && edge < 3.0 {
                    c = tone(JADE, 0.7);
                }
            }
            _ => {
                if seam {
                    c = tone(JADE, 0.75);
                }
            }
        }
        0xFF00_0000 | c
    })
}

/// La mousse des murmures : un noir bleute grenu, des veines plus sombres, des lueurs cyan eparses. `kind` : 0 la
/// mousse, 1 le dessus du mimi-goke (un anneau clair), 2 son cote (un liseré au bord du demi-bloc), 3 le cote du
/// sakebi-goke (de l'os au bord du demi-bloc), 4 ses machoires (un anneau d'os, une gorge qui luit), 5 le dessus de
/// la haha-goke (une croix d'os, un coeur qui luit), 6 son cote (de l'os en bas, la mousse en haut).
fn goke(kind: u8) -> Canvas {
    const MOSS: u32 = 0x0E2A30;
    const GLOW: u32 = 0x3CE6F0;
    const BONE: u32 = 0xE6DCC0;
    drawn(true, move |x, y| {
        let n = N as f32;
        let (xi, yi) = (x as i32, y as i32);
        let grain = ((shared::util::hash(xi, yi, 0, 451) & 15) as f32 - 7.5) * 0.03;
        let vein = ((x / n * std::f32::consts::TAU * 2.0).sin() + (y / n * std::f32::consts::TAU * 3.0 + x * 0.2).cos()).abs() < 0.25;
        let spark = shared::util::hash(xi / 2, yi / 2, 0, 452) % 23 == 0;
        let mut c = if spark {
            tone(GLOW, 0.8 + grain)
        } else if vein {
            tone(MOSS, 0.6 + grain)
        } else {
            tone(MOSS, 1.0 + grain)
        };
        let (u, v) = ((x / n) * 2.0 - 1.0, (y / n) * 2.0 - 1.0);
        let r = (u * u + v * v).sqrt();
        let bone = |k: f32| tone(BONE, k + grain * 0.5);
        match kind {
            1 if (0.55..0.75).contains(&r) => c = tone(0x1E5A64, 1.0 + grain),
            2 if (n * 0.5..n * 0.5 + 2.0).contains(&y) => c = tone(0x1E5A64, 1.1 + grain),
            3 if (n * 0.5..n * 0.5 + 3.0).contains(&y) => c = bone(0.9),
            4 => {
                if (0.6..0.9).contains(&r) {
                    // Les dents de la machoire, en dents de scie.
                    let a = v.atan2(u) / std::f32::consts::TAU * 12.0;
                    c = if r < 0.6 + a.fract() * 0.12 { bone(0.75) } else { bone(1.0) };
                } else if r < 0.35 {
                    c = tone(GLOW, 0.55 + r);
                } else if r < 0.6 {
                    c = tone(0x081418, 1.0 + grain);
                }
            }
            5 => {
                if u.abs() < 0.12 || v.abs() < 0.12 {
                    c = bone(0.95);
                }
                if r < 0.25 {
                    c = tone(GLOW, 0.9 - r);
                }
            }
            6 if y > n * 0.55 => c = if (yi % 6 == 0) || ((xi + if yi / 6 % 2 == 0 { 0 } else { 5 }) % 10 == 0) { bone(0.7) } else { bone(1.0) },
            _ => {}
        }
        0xFF00_0000 | c
    })
}

/// Les vrilles du mimi-goke : trois tiges ondulees, sombres au repos, cyan eveillees ; le fond est a jour.
fn tendrils(awake: bool) -> Canvas {
    drawn(false, move |x, y| {
        let n = N as f32;
        for (k, base) in [0.22f32, 0.5, 0.78].into_iter().enumerate() {
            let sway = (y / n * std::f32::consts::TAU + k as f32 * 2.0).sin() * n * 0.05;
            if (x - base * n - sway).abs() < 1.3 && y > n * (0.15 + 0.12 * (k % 2) as f32) {
                let tip = y < n * 0.35;
                return match (awake, tip) {
                    (true, true) => 0xFF8CF8FF,
                    (true, false) => 0xFF3CC8D8,
                    (false, true) => 0xFF2E7A84,
                    (false, false) => 0xFF14363C,
                };
            }
        }
        0
    })
}

/// Le cristal du mimi-goke accorde : une gemme violette, claire au coeur, a facettes.
fn goke_crystal() -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (u, v) = ((x / n) * 2.0 - 1.0, (y / n) * 2.0 - 1.0);
        let facet = if (u + v) > 0.0 { 0.85 } else { 1.1 };
        let core = (u * u + v * v).sqrt() < 0.3;
        0xFF00_0000 | if core { 0xE8D0FF } else { tone(0x9C6AD8, facet) }
    })
}

/// Le bloc de koban : des ovales d'or frappes, cercles de fonce, en quinconce sur un fond d'or terni.
fn koban_block() -> Canvas {
    const GOLD: u32 = 0xE8B830;
    drawn(true, move |x, y| {
        let n = N as f32;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let row = (y / (n / 4.0)).floor();
        let shift = if row as i32 % 2 == 0 { 0.0 } else { n / 4.0 };
        let (u, v) = (((x + shift) % (n / 2.0)) / (n / 2.0) - 0.5, (y % (n / 4.0)) / (n / 4.0) - 0.5);
        let d = (u * u / 0.2 + v * v / 0.22).sqrt();
        let c = if edge < 1.0 {
            tone(GOLD, 0.5)
        } else if d < 0.82 {
            // Les stries de la piece, et un reflet en haut a gauche.
            let stripe = if ((v + 0.5) * 6.0) as i32 % 2 == 0 { 1.0 } else { 0.9 };
            tone(GOLD, stripe + if u < -0.1 && v < -0.1 { 0.18 } else { 0.0 })
        } else if d < 1.0 {
            tone(GOLD, 0.6)
        } else {
            tone(GOLD, 0.75 + (shared::util::hash(x as i32, y as i32, 0, 441) & 7) as f32 * 0.01)
        };
        0xFF00_0000 | c
    })
}

/// Le bloc de tamahagane : un acier gris-bleu sombre, ses vagues de trempe claires (hamon) et un liseré.
fn tamahagane_block() -> Canvas {
    const STEEL: u32 = 0x3A3E48;
    drawn(true, move |x, y| {
        let n = N as f32;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let wave = (x / n * std::f32::consts::TAU * 2.0).sin() * n * 0.06;
        let band = ((y - n * 0.62 - wave) / (n * 0.07)).abs();
        let grain = ((shared::util::hash(x as i32, y as i32, 0, 443) & 15) as f32 - 7.5) * 0.012;
        let c = if edge < 1.0 {
            tone(STEEL, 0.55)
        } else if edge < 2.0 {
            tone(STEEL, 1.35)
        } else if band < 1.0 {
            tone(0xA8B0C0, 1.0 - band * 0.25 + grain)
        } else {
            tone(STEEL, 1.0 + grain + if y < n * 0.5 { 0.06 } else { 0.0 })
        };
        0xFF00_0000 | c
    })
}

/// La lanterne de cristal du phare : un cadre clair, a jour au milieu, deux reflets en biais.
fn toro_shell() -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
        let d = x + y;
        if edge < 1.0 {
            0xFF8CC8D8
        } else if edge < 2.0 {
            0xFFD8F4FC
        } else if (d - n * 0.55).abs() < 1.0 || (d - n * 0.75).abs() < 0.6 {
            0xFFF0FCFF
        } else {
            0
        }
    })
}

/// Le coeur du phare : une etoile a quatre branches, blanche au centre, bleutee aux pointes, sur un fond clair.
fn toro_core() -> Canvas {
    drawn(true, move |x, y| {
        let n = N as f32;
        let (u, v) = ((x + 0.5) / n * 2.0 - 1.0, (y + 0.5) / n * 2.0 - 1.0);
        let star = u.abs().powf(0.6) + v.abs().powf(0.6);
        let c = if star < 0.55 {
            0xFFFFFF
        } else if star < 0.95 {
            0xD8F4FF
        } else {
            0x9ADCE8
        };
        0xFF00_0000 | c
    })
}

/// Le crane charbonneux du gashadokuro : un os noirci et grenu ; avec `face`, la rangee du haut de son visage (huit
/// pixels de Minecraft, seize ici, au milieu de la tuile) : orbites, nez, dents.
fn skull(face: Option<f32>) -> Canvas {
    const BONE: u32 = 0x3C3836;
    drawn(true, move |x, y| {
        let grain = (shared::util::hash(x as i32, y as i32, 0, 433) & 15) as f32;
        let mut c = tone(BONE, 0.9 + grain * 0.014);
        if let Some(top) = face {
            // En pixels du visage (0 a 8) ; hors du visage, l'os nu.
            let (u, v) = ((x - 8.0) / 2.0, (y - top) / 2.0);
            if (0.0..8.0).contains(&u) && (0.0..8.0).contains(&v) {
                let (i, j) = (u as i32, v as i32);
                let eye = (2..=4).contains(&j) && (matches!(i, 1 | 2) || matches!(i, 5 | 6));
                let nose = j == 5 && matches!(i, 3 | 4);
                let teeth = j == 6 && (1..=6).contains(&i);
                c = if eye {
                    if j == 2 { 0x141210 } else { 0x0A0908 }
                } else if nose {
                    0x151311
                } else if teeth {
                    if i % 2 == 0 { 0x6A6460 } else { 0x2A2624 }
                } else if j == 7 {
                    tone(c, 0.8)
                } else {
                    c
                };
            }
        }
        0xFF00_0000 | c
    })
}

/// Une tete (D16c) : 0 le crane de samourai squelette (l'os pale), 1 l'oni (la peau rouge, les yeux d'or, les
/// crocs), 2 le joueur (la peau claire, les cheveux noirs), 3 la chōchin-obake (le papier et ses cotes rouges, l'oeil
/// unique, la langue), 4 Ryūjin (les ecailles de jade, les yeux d'or, les crocs), 5 l'inoshishi-bito (le poil brun,
/// le groin rose, les defenses). Avec `face`, la rangee du haut du visage, comme `skull`.
fn head(kind: u16, face: Option<f32>) -> Canvas {
    let base: u32 = [0xE2DAC6, 0xDC3E38, 0xE8B48A, 0xFFEEC2, 0x40B07E, 0x965C3E][kind as usize];
    drawn(true, move |x, y| {
        let grain = (shared::util::hash(x as i32, y as i32, kind as i32, 437) & 15) as f32;
        let mut c = tone(base, 0.92 + grain * 0.011);
        // Le dessus et les cotes : les cheveux du joueur, les cotes du papier, les ecailles du dragon, la soie du
        // sanglier.
        match kind {
            2 if face.is_none() || y < face.unwrap_or(0.0) + 4.0 => c = tone(0x2A2220, 0.9 + grain * 0.012),
            3 if (y as i32) % 8 == 0 => c = 0xA0342C,
            4 if ((x as i32 / 4) + (y as i32 / 4)) % 2 == 0 => c = tone(0x2A8060, 0.95 + grain * 0.01),
            5 if grain > 11.0 => c = tone(0x56342A, 1.0),
            _ => {}
        }
        if let Some(top) = face {
            let (u, v) = ((x - 8.0) / 2.0, (y - top) / 2.0);
            if (0.0..8.0).contains(&u) && (0.0..8.0).contains(&v) {
                let (i, j) = (u as i32, v as i32);
                let side = matches!(i, 1 | 2) || matches!(i, 5 | 6);
                c = match kind {
                    0 => {
                        if (2..=4).contains(&j) && side {
                            0x1A1614
                        } else if j == 5 && matches!(i, 3 | 4) {
                            0x2A2420
                        } else if j == 6 && (1..=6).contains(&i) {
                            if i % 2 == 0 { 0xF4F0E4 } else { 0x4A4440 }
                        } else {
                            tone(base, 0.92 + grain * 0.011)
                        }
                    }
                    1 => {
                        if j == 3 && side {
                            if matches!(i, 2 | 5) { 0x201010 } else { 0xFFD848 }
                        } else if j == 1 && side {
                            0x5A1410
                        } else if j == 6 && (2..=5).contains(&i) {
                            if matches!(i, 2 | 5) { 0xF6EED6 } else { 0x501412 }
                        } else if j == 7 && matches!(i, 2 | 5) {
                            0xF6EED6
                        } else {
                            tone(base, 0.92 + grain * 0.011)
                        }
                    }
                    2 => {
                        if j < 2 {
                            tone(0x2A2220, 0.9 + grain * 0.012)
                        } else if j == 4 && side {
                            if matches!(i, 1 | 6) { 0xF8F8F8 } else { 0x3A2A60 }
                        } else if j == 6 && (3..=4).contains(&i) {
                            0xB87A60
                        } else {
                            tone(base, 0.95 + grain * 0.006)
                        }
                    }
                    3 => {
                        if (2..=4).contains(&j) && (2..=5).contains(&i) {
                            if (3..=4).contains(&j) && (3..=4).contains(&i) { 0xFFC43C } else { 0xFFFFFF }
                        } else if j >= 6 && (3..=4).contains(&i) {
                            0xE0485A
                        } else if j == 0 || j == 7 {
                            0x2C2630
                        } else if (y as i32) % 8 == 0 {
                            0xA0342C
                        } else {
                            tone(base, 0.95 + grain * 0.005)
                        }
                    }
                    4 => {
                        if j == 2 && side {
                            if matches!(i, 2 | 5) { 0x101010 } else { 0xF4CC5C }
                        } else if j >= 5 && (1..=6).contains(&i) {
                            if j == 5 && matches!(i, 1 | 6) {
                                0xFAEECC
                            } else if j == 6 {
                                0xF4CC5C
                            } else {
                                0x286048
                            }
                        } else {
                            tone(base, 0.92 + grain * 0.011)
                        }
                    }
                    _ => {
                        if j == 2 && side {
                            if matches!(i, 2 | 5) { 0xFFC850 } else { 0x3A2018 }
                        } else if (4..=6).contains(&j) && (2..=5).contains(&i) {
                            if j == 5 && matches!(i, 3 | 4) { 0x6A3030 } else { 0xECA09C }
                        } else if (5..=6).contains(&j) && matches!(i, 1 | 6) {
                            0xF6EED6
                        } else {
                            tone(base, 0.92 + grain * 0.011)
                        }
                    }
                };
            }
        }
        0xFF00_0000 | c
    })
}

/// Une face de jūbako : la laque de `base`, son lustre, son cadre et ses coins d'or.
fn jubako(base: u32) -> Canvas {
    const GOLD: u32 = 0xD8A838;
    drawn(true, move |x, y| {
        let n = N as f32;
        let edge = x.min(y).min(n - x).min(n - y);
        let corner = x.min(n - x) < 6.0 && y.min(n - y) < 6.0;
        let c = if corner && edge < 4.0 {
            if edge < 1.0 { tone(GOLD, 0.7) } else { GOLD }
        } else if edge < 2.0 {
            tone(base, 0.55)
        } else if edge < 3.0 {
            tone(base, 0.75)
        } else {
            // Le lustre : une bande claire en biais, et un grain fin de laque.
            let d = (x - y) / n;
            let shine = (-(d - 0.1) * (d - 0.1) * 30.0).exp() * 0.35;
            let grain = ((shared::util::hash(x as i32, y as i32, 0, 431) & 7) as f32 - 3.5) * 0.012;
            tone(base, 1.0 + shine + grain.max(-0.05) - if y > n * 0.75 { 0.08 } else { 0.0 })
        };
        0xFF00_0000 | c
    })
}

const TAMA_PAL: &Pal = &[('j', 0x07050A), ('a', 0x120C1A), ('b', 0x1E1428), ('c', 0x3A2452), ('d', 0x0A0710), ('m', 0xC050F0)];

const SUMI_PAL: &Pal = &[('j', 0x0E0C10), ('a', 0x1E1A20), ('b', 0x2A252C), ('c', 0x38323A), ('d', 0x141116), ('m', 0xE8B828)];
/// Une hure de sanglier sculptee dans un cadre : les oreilles, les yeux, le groin, les defenses.
const BOAR_FACE: Map = [
    "jjjjjjjjjjjjjjjj",
    "jaaaaaaaaaaaaaaj",
    "jabjbbbbbbbbjbaj",
    "jabjjbbbbbbjjbaj",
    "jabbcccccccccbaj",
    "jabcccccccccccaj",
    "jabccjjccccjjcaj",
    "jabcccccccccccaj",
    "jabcccjjjjjcccaj",
    "jabccjcjjjcjccaj",
    "jabcmcjjjjjcmcaj",
    "jabcmcccccccmcaj",
    "jabbcccccccccbaj",
    "jabbbbbbbbbbbbaj",
    "jaaaaaaaaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
];

const KURO_PAL: &Pal = &[('j', 0x4A1A1E), ('a', 0x2A2228), ('b', 0x342A30), ('c', 0x40343A), ('d', 0x201A1E), ('m', 0x8A2A26)];
const BENI_PAL: &Pal = &[('j', 0x24080A), ('a', 0x5E1014), ('b', 0x701A1C), ('c', 0x842628), ('d', 0x480C10), ('m', 0x9A3030)];
/// Un masque d'oni sculpte dans un cadre : deux cornes, les yeux, la bouche aux crocs.
const ONI_MASK: Map = [
    "jjjjjjjjjjjjjjjj",
    "jaaaaaaaaaaaaaaj",
    "jabbbbbbbbbbbbaj",
    "jabbjbbbbbbjbbaj",
    "jabbjjbbbbjjbbaj",
    "jabbbccccccbbbaj",
    "jabbcjjccjjcbbaj",
    "jabbcjmccmjcbbaj",
    "jabbccccccccbbaj",
    "jabbcccjjcccbbaj",
    "jabbcjjjjjjcbbaj",
    "jabbcjcjjcjcbbaj",
    "jabbbccccccbbbaj",
    "jabbbbbbbbbbbbaj",
    "jaaaaaaaaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
];

const IO_PAL: &Pal = &[('j', 0x8A7212), ('a', 0xC8AA24), ('b', 0xDCC03A), ('c', 0xEED85C), ('d', 0xA88C1A), ('m', 0xF4E890)];
const SHINSHA_PAL: &Pal = &[('j', 0x4E1210), ('a', 0x9E2A1E), ('b', 0xB83A28), ('c', 0xD05438), ('d', 0x7E2016), ('m', 0x5A1612)];
/// Le visage d'un mochi souffre, rond et content, dans un cadre.
const IO_FACE: Map = [
    "jjjjjjjjjjjjjjjj",
    "jccccccccccccccj",
    "jcbbbbbbbbbbbbaj",
    "jcbbbccccccbbbaj",
    "jcbbccbbbbbcbbaj",
    "jcbcbbbbbbbbabaj",
    "jcbcbjjbbjjbabaj",
    "jcbcbjjbbjjbabaj",
    "jcbcbbbbbbbbabaj",
    "jcbcbbjbbjbbabaj",
    "jcbcbbbjjbbbabaj",
    "jcbbabbbbbbabbaj",
    "jcbbbaaaaaabbbaj",
    "jcbbbbbbbbbbbbaj",
    "jaaaaaaaaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
];
/// Une araignee des grottes, huit pattes et deux yeux, dans un cadre.
const KUMO: Map = [
    "jjjjjjjjjjjjjjjj",
    "jccccccccccccccj",
    "jcbbbbbbbbbbbbaj",
    "jcbjbbbbbbbbjbaj",
    "jcbbjbbjjbbjbbaj",
    "jcjbbjjjjjjbbjaj",
    "jcbjjjcjjcjjjbaj",
    "jcbbbjjjjjjbbbaj",
    "jcbjjjjjjjjjjbaj",
    "jcjbbjjjjjjbbjaj",
    "jcbbjbjjjjbjbbaj",
    "jcbjbbbjjbbbjbaj",
    "jcbbbbbbbbbbbbaj",
    "jcbbbbbbbbbbbbaj",
    "jaaaaaaaaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
];

const MOSS_SPOTS: &Pal = &[('g', 0x5E8A3A), ('h', 0x7AA84A)];
const CRACK_LIGHT: &Pal = &[('j', 0x0C0D12)];
const ISHIGAKI_PAL: &Pal = &[('j', 0x4C525C), ('a', 0x6E7480), ('b', 0x868C98), ('c', 0x9EA4AE), ('d', 0x60666F), ('m', 0x7A808A)];
const MIKAGE_PAL: &Pal = &[('a', 0x9A6A5A), ('b', 0xB4826E), ('c', 0xCC9C86), ('d', 0x7A4E44), ('m', 0x4A3430), ('j', 0x6A443C)];
const SENRYOKU_PAL: &Pal = &[('a', 0xB8B8B4), ('b', 0xD2D2CE), ('c', 0xEAEAE6), ('d', 0x8E8E8C), ('m', 0x4A4A4C), ('j', 0x8E8E8C)];
const ANZAN_PAL: &Pal = &[('a', 0x76787A), ('b', 0x8A8C8E), ('c', 0xA0A2A4), ('d', 0x5E6062), ('m', 0x6A6C70), ('j', 0x54565A)];
const OYA_PAL: &Pal = &[('a', 0x7E8476), ('b', 0x949A8A), ('c', 0xAAB09E), ('d', 0x646A5E), ('m', 0x8A6A4A), ('j', 0x565C50)];
const OYA_BRICK_PAL: &Pal = &[('j', 0x50564A), ('a', 0x7A8072), ('b', 0x90968A), ('c', 0xA6AC9C), ('d', 0x646A5E), ('m', 0x8A6A4A)];
const HOKAI_PAL: &Pal = &[('a', 0xD6D4CC), ('b', 0xE6E4DC), ('c', 0xF4F2EC), ('d', 0xC4C2BA), ('m', 0xDAD6CA)];
const SAGAN_PAL: &Pal = &[('j', 0xB09A64), ('a', 0xCDBB86), ('b', 0xDCCB98), ('c', 0xE8DAAE), ('d', 0xBFAC78), ('m', 0xD4C290)];
const AKASAGAN_PAL: &Pal = &[('j', 0x8E4220), ('a', 0xA8562C), ('b', 0xBA6634), ('c', 0xCC7A44), ('d', 0x9A4C26), ('m', 0xB25E30)];
const AKASUNA_PAL: &Pal = &[('a', 0xB0582A), ('b', 0xC46A34), ('c', 0xD27E44)];
const DORO_BRICK_PAL: &Pal = &[('j', 0x5E4A38), ('a', 0x8A7258), ('b', 0x9E8668), ('c', 0xB09A7C), ('d', 0x7A644C), ('m', 0x947C60)];
const URUSHI_BRICK_PAL: &Pal = &[('j', 0x5A1A0E), ('a', 0xA8361A), ('b', 0xC84E22), ('c', 0xE07034), ('d', 0x8A2C16), ('m', 0xD0602A)];
const SLATE_BRICK_PAL: &Pal = &[('j', 0x16181E), ('a', 0x2A2C36), ('b', 0x3A3D4A), ('c', 0x4C505E), ('d', 0x22242C), ('m', 0x34363F)];

/// Pierre polie : un aplat borde de clair en haut et a gauche, de sombre en bas et a droite.
const POLISHED: Map = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
/// Le flanc de la pierre lisse : deux dalles l'une sur l'autre.
const POLISHED_SIDE: Map = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
/// Pierres d'ishigaki : deux assises de grandes pierres taillees, decalees d'un quart.
const STONE_BRICKS: Map = [
    "jcccccccjccccccc",
    "jcbbbbbbjcbbbbbb",
    "jcbbbbbbjcbbbbbb",
    "jcbbbbbbjcbbbbbb",
    "jcbbbbbbjcbbbbbb",
    "jcbbbbbbjcbbbbbb",
    "jaaaaaaajaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "cccjcccccccjcccc",
    "bbbjcbbbbbbjcbbb",
    "bbbjcbbbbbbjcbbb",
    "bbbjcbbbbbbjcbbb",
    "bbbjcbbbbbbjcbbb",
    "bbbjcbbbbbbjcbbb",
    "aaajaaaaaaajaaaa",
    "jjjjjjjjjjjjjjjj",
];
/// Petites briques : quatre assises decalees.
const SMALL_BRICKS: Map = [
    "jcccccccjccccccc",
    "jcbbbbbbjcbbbbbb",
    "jaaaaaaajaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "cccjcccccccjcccc",
    "bbbjcbbbbbbjcbbb",
    "aaajaaaaaaajaaaa",
    "jjjjjjjjjjjjjjjj",
    "jcccccccjccccccc",
    "jcbbbbbbjcbbbbbb",
    "jaaaaaaajaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "cccjcccccccjcccc",
    "bbbjcbbbbbbjcbbb",
    "aaajaaaaaaajaaaa",
    "jjjjjjjjjjjjjjjj",
];
/// Carreaux d'ardoise : seize petits carreaux.
const SLATE_TILES: Map = [
    "cccjcccjcccjcccj",
    "cbbjcbbjcbbjcbbj",
    "cbajcbajcbajcbaj",
    "jjjjjjjjjjjjjjjj",
    "cccjcccjcccjcccj",
    "cbbjcbbjcbbjcbbj",
    "cbajcbajcbajcbaj",
    "jjjjjjjjjjjjjjjj",
    "cccjcccjcccjcccj",
    "cbbjcbbjcbbjcbbj",
    "cbajcbajcbajcbaj",
    "jjjjjjjjjjjjjjjj",
    "cccjcccjcccjcccj",
    "cbbjcbbjcbbjcbbj",
    "cbajcbajcbajcbaj",
    "jjjjjjjjjjjjjjjj",
];
/// Bloc sculpte : un cadre et, au milieu, un mon (un blason rond a quatre petales) creuse dans la pierre.
const CARVED: Map = [
    "jjjjjjjjjjjjjjjj",
    "jccccccccccccccj",
    "jcbbbbbbbbbbbbaj",
    "jcbbbbjjjjbbbbaj",
    "jcbbbjjccjjbbbaj",
    "jcbbjjcbbajjbbaj",
    "jcbjjcbjjbajjbaj",
    "jcbjcbjccjbajbaj",
    "jcbjcbjcajbajbaj",
    "jcbjjcbjjbajjbaj",
    "jcbbjjcaaajjbbaj",
    "jcbbbjjaajjbbbaj",
    "jcbbbbjjjjbbbbaj",
    "jcbbbbbbbbbbbbaj",
    "jaaaaaaaaaaaaaaj",
    "jjjjjjjjjjjjjjjj",
];
/// Les briques en haut et en bas d'un flanc sculpte de briques d'oya-ishi.
const CARVED_BRICK_BAND: Map = [
    "jcccccccjccccccc",
    "jaaaaaaajaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "jjjjjjjjjjjjjjjj",
    "cccjcccccccjcccc",
    "aaajaaaaaaajaaaa",
];
/// Fissures : un trait sombre qui court, a poser sur une pierre.
const CRACKS: Map = [
    "......j.........",
    ".....j..........",
    ".....j.....j....",
    "....j.....j.....",
    "...jj....j......",
    "..j......j......",
    "..j.......j.....",
    "...........jj...",
    "....j.........j.",
    "....jj.........j",
    ".....j..........",
    "......j.....j...",
    "......j....j....",
    ".....j....j.....",
    "..........j.....",
    "................",
];
/// Flanc de gres : des strates, une bande claire en haut, sombre en bas.
const SAGAN_SIDE: Map = [
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "dddddddddddddddd",
    "bbbbbbbbbbbbbbbb",
    "bbbbbcbbbbbbbbbb",
    "bbbbbbbbbbbcbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbabbbbbbbbbbbbb",
    "bbbbbbbbbabbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbcb",
    "dddddddddddddddd",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "jjjjjjjjjjjjjjjj",
];
/// Flanc de gres sculpte : entre deux bandeaux, des vagues seigaiha.
const SAGAN_CARVED: Map = [
    "cccccccccccccccc",
    "aaaaaaaaaaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "bbbjjbbbbbbjjbbb",
    "bbjbbjbbbbjbbjbb",
    "bjbccbjbbjbccbjb",
    "jbcbbcbjjbcbbcbj",
    "bcbjjbcbbcbjjbcb",
    "cbjbbjbccbjbbjbc",
    "bjbccbjbbjbccbjb",
    "jbcbbcbjjbcbbcbj",
    "bcbbbbcbbcbbbbcb",
    "bbbbbbbbbbbbbbbb",
    "jjjjjjjjjjjjjjjj",
    "cccccccccccccccc",
    "aaaaaaaaaaaaaaaa",
];
/// Flanc de gres taille : deux dalles.
const SAGAN_CUT: Map = [
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "jjjjjjjjjjjjjjjj",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
    "jjjjjjjjjjjjjjjj",
];

/// Une face du saru-no-koshikake : 0 le dessus, des zones roux, brunes et ocre en anneaux ondules, la plus
/// exterieure creme ; 1 la tranche, deux rangees brunes (le haut du chapeau) sur la chair creme, a la hauteur ou
/// tombent ses consoles ; 2 le dessous, creme, crible de pores.
fn saru_face(k: u16) -> Canvas {
    drawn(true, move |x, y| {
        let speck = hash(x as i32, y as i32, k as i32, 57) % 9;
        match k {
            0 => {
                let (dx, dy) = (x - 16.0, y - 16.0);
                let r = dx.hypot(dy) + (dy.atan2(dx) * 5.0).sin() * 0.9;
                let ring = [0xFF6A_2E16, 0xFF8E_4A22, 0xFFB0_6E30, 0xFF7A_3A1C, 0xFFC8_944A, 0xFFE6_D4AC][((r / 2.6) as usize).min(5)];
                if speck == 0 && r < 13.0 {
                    0xFF5A_2610
                } else {
                    ring
                }
            }
            1 if matches!(y as i32 % 8, 4 | 5) => {
                if speck < 2 {
                    0xFF5E_2C14
                } else {
                    0xFF8A_4A22
                }
            }
            _ if speck == 0 || (k == 2 && (x as i32 + 2 * (y as i32)) % 5 == 0) => 0xFFC4_AE86,
            _ => 0xFFEA_DCB8,
        }
    })
}

/// La pousse de kagaribibana : une tige et ses feuilles, un bouton orange ferme.
const KAGARI_SPROUT: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......oo.......",
    "......oOOo......",
    "......oOOo......",
    ".......gg.......",
    ".......g..ll....",
    "..ll...g.lgl....",
    "...lgl.g.g......",
    ".....l.gg.......",
    ".......g........",
    "......gg........",
    ".......g........",
];
const KAGARI_SPROUT_PAL: &Pal = &[('o', 0xC8502A), ('O', 0xE0783A), ('g', 0x4E8A3A), ('l', 0x3E7A32)];

/// Le bas de la pousse d'utsubokazura : une rosette de feuilles larges autour d'une tige.
const UTSUBO_SPROUT: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......gg.......",
    "......lggl......",
    ".....lLggLl.....",
    "..l..lLggLl..l..",
    ".lLl.lLggLl.lLl.",
    ".lLLl.LggL.lLLl.",
    "..lLLl.gg.lLLl..",
    "...lLLlgglLLl...",
    "....lLLggLLl....",
    ".....llggll.....",
    ".......gg.......",
];

/// Le haut de la pousse d'utsubokazura a l'age 3 : la jeune urne fermee, teintee de vert d'eau.
const UTSUBO_BUD: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......cc.......",
    "......cCCc......",
    "......CttC......",
    "......cCCc......",
    ".......gg.......",
    "....l..gg..l....",
    ".....lLggLl.....",
    "......lggl......",
    ".......gg.......",
    ".......gg.......",
];

/// Le kokemomo : un buisson bas de petites feuilles luisantes, ses baies rondes en grappes.
const KOKEMOMO_BUSH: Map = [
    "................",
    "................",
    "......g..G......",
    "....gGgggGg.g...",
    "...gGbbgGgggGg..",
    "..gGgbbGgGbbgGg.",
    ".gGgGggGgGbbGgg.",
    ".gGbbgGgGgGgGgG.",
    "gGgbbGgGbbgGgGg.",
    "gGgGgGgGbbGgbbGg",
    ".gGgGbbgGgGgbbG.",
    ".GgGgbbGgGgGgGg.",
    "..GgGgGgGgGgGg..",
    "...G.g.GgG.g.G..",
    "......G..G......",
    ".......GG.......",
];
const KOKEMOMO_YOUNG: &Pal = &[('g', 0x4E8A3A), ('G', 0x2E5E2A), ('b', 0x4E8A3A)];
const KOKEMOMO_GREEN: &Pal = &[('g', 0x4E8A3A), ('G', 0x2E5E2A), ('b', 0xB8D888)];
const KOKEMOMO_RED: &Pal = &[('g', 0x4E8A3A), ('G', 0x2E5E2A), ('b', 0xD8283A)];

/// La tige mure qui se couche vers son fruit : elle part du sol et file vers le bord.
const STEM_BENT: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "............y...",
    "...........yy...",
    ".......ggggggggg",
    ".......gg.......",
    ".......g........",
    "......gg..y.....",
    ".......g.yy.....",
    ".......gg.......",
    ".......g........",
];

/// Une face de suika : un vert franc zebre de bandes noires dentelees (la suika rayee du Japon) ; le dessus les fait
/// converger vers la queue.
fn suika_face(top: bool) -> Canvas {
    drawn(true, move |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let stripe = if top {
            let r = dx.hypot(dy);
            if r < 2.5 {
                return 0xFF6B_5A2E;
            }
            (dy.atan2(dx) / std::f32::consts::TAU * 8.0 + (r * 0.9).sin() * 0.08).rem_euclid(1.0)
        } else {
            (x / 8.0 + (y * std::f32::consts::TAU / 8.0).sin() * 0.12 + (y * std::f32::consts::TAU / 16.0).sin() * 0.06).rem_euclid(1.0)
        };
        let speck = hash(x as i32, y as i32, 0, 91) % 7;
        if stripe < 0.3 {
            if speck == 0 { 0xFF1E_3A1E } else { 0xFF14_2A16 }
        } else if speck == 0 {
            0xFF5E_A84A
        } else {
            0xFF3E_8A3A
        }
    })
}

/// Le kabu : quatre touffes de feuilles larges, aux nervures rouges, et le haut des racines rondes.
const KABU_PLANT: Map = [
    "................",
    "................",
    "................",
    "................",
    ".gg..gg...gg..gg",
    "ggrg.grg.grg.grg",
    "grgg.ggg.gggggrg",
    ".grg..rg..rg.gr.",
    "..r...r....r..r.",
    ".gr..gr...gr..r.",
    "ggr..rgg.ggr.gr.",
    ".rr...r...rr..r.",
    "..r...r....r..r.",
    ".bbb..bbb..bbb.b",
    "bBbbbbBbbbbBbbbb",
    ".bb....bb...bb..",
];
const KABU_LEAF: &Pal = &[('g', 0x4E9A3E), ('r', 0xA8324A), ('b', 0x4E9A3E), ('B', 0x3E7E34)];
const KABU_RIPE_PAL: &Pal = &[('g', 0x4E9A3E), ('r', 0xA8324A), ('b', 0x9A1E3E), ('B', 0xC8506A)];

const PEBBLE_PAL: &Pal = &[('p', 0x8C8478), ('q', 0x6A6258)];
const FUYODO_PAL: &Pal = &[('a', 0x4A2E1C), ('b', 0x5E3C24), ('c', 0x6E4A2C), ('d', 0x80583A), ('n', 0xA8642C), ('o', 0x8A4E22)];
const CAP_FUYODO: &Pal = &[('g', 0x6E4A2C), ('h', 0xA8642C), ('d', 0x5E3C24)];
const KINSHI_PAL: &Pal = &[('a', 0x5E4E5E), ('b', 0x6E5C6C), ('c', 0x7E6A7A), ('d', 0x8E7A8A), ('w', 0xB8A8B8)];
const CAP_KINSHI: &Pal = &[('g', 0x7E6A7A), ('h', 0xB8A8B8), ('d', 0x6E5C6C)];

/// Les racines du hirugi : des arceaux qui s'entrecroisent, du jour entre eux.
const HIRUGI_ROOTS: Map = [
    "..rR.....Rr...rR",
    "..rR....rR....rR",
    ".rR....rR....rR.",
    ".rR...rRh...rR..",
    "rR...rR.rR.rR...",
    "rR..rR...rRR....",
    "Rr.rR.....rR....",
    ".rRR.....rRrR...",
    "..rR....rR..rR..",
    "..rRr..rR....rR.",
    ".rR.rRrR......rR",
    ".rR..rRR.......r",
    "rR...rR.rR....rR",
    "R...rR...rR..rR.",
    "...rR.....rRrR..",
    "..rR.......rR...",
];
const HIRUGI_ROOTS_PAL: &Pal = &[('r', 0x7A4E34), ('R', 0x52321F), ('h', 0x9E6E4A)];
const MUD_PAL: &Pal = &[('a', 0x332A30), ('b', 0x463A40), ('c', 0x55474C), ('d', 0x67585C), ('g', 0x8C7E86)];
const PACKED_MUD_PAL: &Pal = &[('a', 0x7A5840), ('b', 0x936C50), ('c', 0xA57E5E), ('d', 0xB89270), ('s', 0xDCC484)];
const PROPAGULE_PAL: &Pal = &[('l', 0x6AAE44), ('L', 0x3E7A2C), ('p', 0x86B850), ('P', 0x5E8E36), ('k', 0x8E6A34)];
const PROPAGULE_RIPE_PAL: &Pal = &[('l', 0x6AAE44), ('L', 0x3E7A2C), ('p', 0x9AA048), ('P', 0x6E7A30), ('k', 0x7A4A26)];

/// Le pan bas d'un tapis de haigoke, qui monte a mi-hauteur du mur.
const HAIGOKE_LOW: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".c.a.....cb.dcd.",
    ".c.d.d...dd.dac.",
    ".d.bdc...cd.dbc.",
    "cdbccbb.cbc.dbc.",
    "ccbbdacddcabcbcb",
    "cdcabbdccbbcdbdb",
    "bccadcacbacabdac",
    "ddbcbccadacbdcbc",
    "cabcdabadcdabbbb",
];
/// Le pan haut, sur tout le mur sous un tapis du haut.
const HAIGOKE_TALL: Map = [
    "b..ccbb.........",
    "bb.bcccb..c....b",
    "cb.bbdcccdbd.d.c",
    "bccbbcddcbdabbbb",
    "cbdddbdcbbbbcccd",
    "accccbcdbabcdcca",
    "ccdcbcbccccbcccb",
    "cccdcacbdccbdbbb",
    "ccdddcccccbdbadc",
    "ccccbccacacccbcc",
    "ddbcbcdddbcbbbaa",
    "dcbcdbbccdabbdba",
    "acdcccbacbbbdbac",
    "cdcdbccbcccdabcb",
    "bbcdccdcacbbbacc",
    "cdcbbbcdbcccdcbc",
];
/// Le pan du tapis du haut, qui prolonge le pan haut.
const HAIGOKE_UPPER: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...d....c.......",
    "...cc...d......a",
    "...bb...d.....cc",
    "c.bcb..ab..ac.bc",
    "dbacb.cbb..dabcc",
    "cbbadabbbccbabbb",
    "bcacdbcaabbbcdac",
    "baccdbcbccbccdcc",
];
/// La haigoke pendante : des meches grises.
const HAIGOKE_HANG: Map = [
    ".c..a.c.cd.c.cd.",
    ".c....c.bc.b.cc.",
    ".d.ba.d.cc.c.ba.",
    ".c.ac.b.bd.b.b..",
    ".b.cc.c..c.b.ac.",
    ".c.bb.a.cc.b.dc.",
    ".d.cc...cc.b.ca.",
    ".cccc.c.ab.a.dcc",
    ".c.bb.d.ddcbcc..",
    ".c.cd.b.cc.c.db.",
    ".c.ac.d.dd.b.cb.",
    ".a.cc.b.d.....c.",
    ".c.ac.d.ad.c.ca.",
    ".b.ba.c.bc.a.ad.",
    ".c.cb.a.dc.a.bc.",
    ".a.ad.c.db.c..a.",
];
/// Son bout : des meches qui s'arretent.
const HAIGOKE_TIP: Map = [
    ".b.bb.c.cb.c.cc.",
    ".a.bc.b.cc.c.cc.",
    ".b.cc.d.cd.c.cc.",
    ".c.ca.a.bc.c.bb.",
    ".b.cc.b.cc.c.cb.",
    ".c.cc.c.bd.c.cb.",
    ".d.bd.c.cd.c.bc.",
    ".b.cc.c.ac.a.da.",
    ".c.bb.b..d.c..b.",
    ".d..c.b..c.c..d.",
    ".a..a.b..c.a..b.",
    ".b..c....c.c....",
    ".c..c....c.c....",
    ".c..c....c.c....",
    ".b..a......c....",
    "................",
];
/// Le gris-vert cendre de la haigoke.
const HAIGOKE_PAL: &Pal = &[('a', 0x5E6A5C), ('b', 0x7A8878), ('c', 0x98A494), ('d', 0xB8C0B0)];

/// Le visage du coeur de kodama, sur l'ecorce : deux yeux et une fente.
const KODAMA_FACE: Map = [
    "................",
    "................",
    "................",
    "...kkkk..kkkk...",
    "..koOOokkoOOok..",
    "..koOOokkoOOok..",
    "...kkkk..kkkk...",
    "................",
    "........k.......",
    ".......k........",
    ".......kk.......",
    "........k.......",
    "........kk......",
    "........k.......",
    ".......k........",
    "................",
];
/// Son coeur au milieu des cernes.
const KODAMA_CORE: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....kkkkkk.....",
    ".....kooook.....",
    ".....koOOok.....",
    ".....koOOok.....",
    ".....kooook.....",
    ".....kkkkkk.....",
    "................",
    "................",
    "................",
    "................",
    "................",
];
/// Deracine : des yeux eteints ; endormi : des yeux clos, bruns ; eveille : des yeux de braise.
const KODAMA_UPROOTED: &Pal = &[('k', 0x3A332E), ('o', 0x4E4640), ('O', 0x5A5048)];
const KODAMA_DORMANT: &Pal = &[('k', 0x2A2420), ('o', 0x5A3A22), ('O', 0x7A4A26)];
const KODAMA_AWAKE: &Pal = &[('k', 0x2A2420), ('o', 0xE0701A), ('O', 0xFFD060)];
/// L'urushi, la laque brute : un ambre sombre et brillant.
const URUSHI_PAL: &Pal = &[('a', 0x7A3A0A), ('b', 0xA8520E), ('c', 0xD07A1C), ('d', 0xF0B048)];
const URUSHI_DRIP_PAL: &Pal = &[('m', 0xC8661A), ('l', 0xE89030), ('d', 0x9A4A10), ('G', 0xFFD878), ('k', 0x5A2A08)];

/// La litiere : une, deux, trois ou quatre feuilles d'erable mortes, une par quart, en etoile a cinq pointes.
const OCHIBA1: Map = [
    "...o............",
    ".o.oo.o.........",
    "..oOOo..........",
    "oooOOooo........",
    ".ooOoOo.........",
    "..ooOo..........",
    "...os...........",
    "....s...........",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const OCHIBA2: Map = [
    "...o............",
    ".o.oo.o.........",
    "..oOOo..........",
    "oooOOooo........",
    ".ooOoOo.........",
    "..ooOo..........",
    "...os...........",
    "....s...........",
    "................",
    ".............y..",
    "..........y.yy.y",
    "...........yYYy.",
    ".........yyyYyyy",
    "..........yyYy..",
    "...........yyy..",
    "............ys..",
];
const OCHIBA3: Map = [
    "...o............",
    ".o.oo.o.....r...",
    "..oOOo....r.rr.r",
    "oooOOooo...rRRr.",
    ".ooOoOo..rrrRRrr",
    "..ooOo....rrRr..",
    "...os......rRrr.",
    "....s.......rs..",
    "................",
    ".............y..",
    "..........y.yy.y",
    "...........yYYy.",
    ".........yyyYyyy",
    "..........yyYy..",
    "...........yyy..",
    "............ys..",
];
const OCHIBA4: Map = [
    "...o............",
    ".o.oo.o.....r...",
    "..oOOo....r.rr.r",
    "oooOOooo...rRRr.",
    ".ooOoOo..rrrRRrr",
    "..ooOo....rrRr..",
    "...os......rRrr.",
    "....s.......rs..",
    "..b.............",
    "b.bb.b.......y..",
    ".bBBb.....y.yy.y",
    "bbbBBbb....yYYy.",
    ".bbBbb...yyyYyyy",
    "..bBb.....yyYy..",
    "...bs......yyy..",
    "....s.......ys..",
];
/// Orange, rouge, brun et jaune passes, la queue brune.
const OCHIBA_PAL: &Pal = &[
    ('o', 0xC8642A),
    ('O', 0xE08A44),
    ('r', 0xA83A24),
    ('R', 0xC85A3A),
    ('b', 0x8A5A2E),
    ('B', 0xAA7A44),
    ('y', 0xC89A3A),
    ('Y', 0xE0BC5A),
    ('s', 0x5A3A1E),
];

/// La cabosse de kakao : des cotes en long, plus claires sur leur arete.
const KAKAO_POD: Map = [
    "abccbaabccbaabcc",
    "abccbaabccbaabcc",
    "abcdbaabcdbaabcd",
    "abccbaabccbaabcc",
    "abccbaabccbaabcc",
    "abccbaabcdbaabcc",
    "abcdbaabccbaabcc",
    "abccbaabccbaabcd",
    "abccbaabccbaabcc",
    "abccbaabcdbaabcc",
    "abcdbaabccbaabcc",
    "abccbaabccbaabcc",
    "abccbaabccbaabcd",
    "abccbaabcdbaabcc",
    "abccbaabccbaabcc",
    "abcdbaabccbaabcc",
];
/// Verte, puis blonde, puis mure, d'un orange brun.
const KAKAO_GREEN: &Pal = &[('a', 0x3E6A22), ('b', 0x5A8A2E), ('c', 0x76A83A), ('d', 0x9AC85A)];
const KAKAO_TAN: &Pal = &[('a', 0x8A6A2A), ('b', 0xAE8A3A), ('c', 0xC8A452), ('d', 0xE0C27A)];
const KAKAO_RIPE: &Pal = &[('a', 0x7A3A14), ('b', 0x9E5220), ('c', 0xC0702E), ('d', 0xDE9450)];
/// La queue qui la tient au tronc : un crochet vert.
const KAKAO_STEM: Map = [
    "........ssss....",
    "........sSSs....",
    ".......sSs......",
    ".......sS.......",
    "......sSs.......",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
    "......sS........",
];

/// Les fuki et les akita-buki : un vert tendre, des nervures claires, des tiges vert pale.
const FUKI_PAL: &Pal = &[('a', 0x2E6B2A), ('b', 0x4C9A3A), ('c', 0x6FBF4E), ('v', 0xB6E07A), ('s', 0x8DB85A), ('S', 0x6A9440)];
/// Le bas du fuki : deux tiges et deux petites feuilles rondes.
const FUKI_LOW: Map = [
    "................",
    "................",
    "................",
    "..bbb......ccc..",
    ".bcvcb....cbvbc.",
    ".bcvcbb..bbbvbc.",
    "..bvb.s..s.bvb..",
    "....s.s..s.s....",
    ".....ss..ss.....",
    "......s..s......",
    "......s..s......",
    "......ss.s......",
    ".......s.s......",
    ".......sss......",
    ".......SS.......",
    ".......SS.......",
];
/// Le haut du fuki : deux grandes feuilles rondes en eventail sur leurs tiges.
const FUKI_UP: Map = [
    "..aabba...abbaa.",
    ".abccvba.abvccba",
    "abccvccbabcvcccb",
    "bccvcvcbbcvcvccb",
    "bcvcccvbbvcccvcb",
    "abcccccbbcccccba",
    ".abcccba.abcccba",
    "..aabba...abbaa.",
    ".....s.....s....",
    ".....s.....s....",
    "......s...s.....",
    "......s...s.....",
    ".......s.s......",
    ".......s.s......",
    ".......sss......",
    ".......sS.......",
];
/// La feuille de l'akita-buki vue de dessus : une large feuille ronde a nervures rayonnantes.
const AKITABUKI_LEAF: Map = [
    "....aabbbbaa....",
    "..abbccvccbbba..",
    ".abccvcvcvccbba.",
    ".bcvcccvcccvcba.",
    "abccvccvccvccbba",
    "abcccvcvcvcccbba",
    "bccccvvvvvccccbb",
    "bvvvvvvsvvvvvvvb",
    "bccccvvvvvccccbb",
    "abcccvcvcvcccbba",
    "abccvccvccvccbba",
    ".bcvcccvcccvcba.",
    ".abccvcvcvccbba.",
    "..abbccvccbbba..",
    "....aabbbbaa....",
    "................",
];
/// La tranche de la feuille.
const AKITABUKI_EDGE: Map = [
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
    "bbcbbbcbbbbcbbcb",
    "aabaaaabaabaaaba",
];
/// La tige de l'akita-buki : verte et pale, striee en long (vue sur deux plans en croix).
const AKITABUKI_STEM: Map = [
    "....sSvsSSsS....",
    "....sSvsSSsS....",
    "....sSssSvsS....",
    "....sSssSvsS....",
    "....sSvsSssS....",
    "....sSvsSssS....",
    "....sSssSSvS....",
    "....sSssSSvS....",
    "....sSvsSssS....",
    "....sSvsSssS....",
    "....sSssSvsS....",
    "....sSssSvsS....",
    "....sSvsSSsS....",
    "....sSvsSSsS....",
    "....SSssSSSS....",
    "....SSssSSSS....",
];

/// La peau d'un chapeau de shiitake geant : brune, craquelee de clair.
const KINOKO_BROWN: Map = [
    "bbbbbbbbbdbbbbbb",
    "bbdblbbbbbbddbbb",
    "dlccbbblbdbbbddb",
    "bdcwclbbbbbblbbb",
    "blbccbbblbccldbb",
    "bbdbbbbbbdcwclbd",
    "bllbbbbbbbbccbbb",
    "bccdlbbdbdbbdbbb",
    "cwcbbbbbbbbbbbbb",
    "ccbbbbbbbbbbbbbb",
    "bbblbbccbbbbbbbl",
    "bbbbbcwcdbllblbb",
    "bbbbbccbblbblbcc",
    "bbdbbbbblbbbbcwc",
    "lbbbblbbbbbbbccb",
    "bbbblbbbdbbbdblb",
];
/// La peau d'un chapeau de beni-tengu-take geant : rouge, a pois blancs.
const KINOKO_RED: Map = [
    "drrdrdhhrdhrrrrr",
    "rdrhrrhrrwrrrdrr",
    "hrwwrdrrrrsrrrrr",
    "rrwsrhrrrrrrrrrr",
    "rdrdrrrrrdrrrrrr",
    "rrrrrrdrrrrrdrrr",
    "rrhrrrrrdrrrrwwr",
    "rrrrrrdrrdrrrwsr",
    "rrrrrwwrrrrrrrdr",
    "rrrrrwshrrhrrrrr",
    "rrrrrrrrdrrrrrrr",
    "rrrrrrrrrrrhrrrr",
    "rhrhrdrhrdwrhrrr",
    "rwrrhrrrdrrsrrrr",
    "rrsrrrdrrrdrrrwr",
    "rrrrdrrdrrrrdhds",
];
/// Le pied d'un champignon geant : creme, fibreux.
const KINOKO_STEM: Map = [
    "wwwwwwwwfwgwwfww",
    "wwwwwwwwfwwwwfwf",
    "wwwwwwwwfwwwwfwf",
    "wwwwwwwwfwggwfwf",
    "fgwwwwwwfwwwffgf",
    "fwwwwwwwgwwwffwf",
    "fwwwwwwwwwwwffwg",
    "fwwwwwwwwwwwfgww",
    "gwwwwwwwwwwwfwww",
    "wwwwwwwwwwwwfwww",
    "wwwwwwwwwwwwfwww",
    "wwwwwwwwwwwwgwww",
    "wwwwwwwwwwwwwgwg",
    "wwwwwwwwggwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwfwwwwwww",
];
/// La chair d'un champignon geant, face a un bloc pareil : beige, grenee.
const KINOKO_FLESH: Map = [
    "opppopppoppppppp",
    "ppoppppppqopqpop",
    "pqppoqppppppoqpp",
    "ppopppqpppopppop",
    "opppopppoppqpppp",
    "pqopppopppopppoq",
    "opppopppoppppppp",
    "ppopppoppppppppp",
    "opppppppopqpoppp",
    "ppqpqpppppqppppp",
    "ppppopqpopppoppp",
    "ppoqppopppoqppop",
    "opppopppoppqoppp",
    "ppppppopppopppop",
    "qpppoppqqpppoppp",
    "ppopppppppopppop",
];
/// Le lichen hotaru : des plaques gris-vert piquees de points qui luisent.
const HOTARU_LICHEN: Map = [
    ".........kmmlk..",
    "..mmlk...mmkmGk.",
    ".dmmmmk..mmklmk.",
    ".lGmmmk..llGlmk.",
    ".mGmmlk..kGGdk..",
    ".kkGmk....kkk.Gk",
    "k..kk........dmm",
    ".......mlk...kGk",
    ".....mmdmmk...k.",
    ".....mmklGk..mmk",
    "k....lGmkmkGmmml",
    "..mk.kmmmk.mdGmk",
    "kGmk..kkk..mmmmm",
    ".klk.......kmmdk",
    "..k......mmkkkk.",
    ".........lk.....",
];
const HOTARU_PAL: &Pal = &[('m', 0x6E8F6A), ('l', 0x8DB08A), ('d', 0x4F6B52), ('G', 0xC8F7E6), ('k', 0x2E3E34)];
/// La fougere warabi : trois crosses, folioles alternees, bouts enroules.
const K_WARABI: Map = [
    "................",
    "................",
    "........dF......",
    "..Fd....FF......",
    "..FF..Ffd.f.dF..",
    "...fdff.df..FF..",
    "....fd.fd.fd....",
    "....fdfFdfFdfF..",
    ".....fdfdff.f...",
    "......dfdfdf....",
    "....FfFfdfff....",
    ".....fffdff.....",
    "......ffdd......",
    ".......ddfFF....",
    ".......ddd......",
    ".......ddd......",
];
/// Les hautes herbes kaya, moitie haute.
const K_KAYA_UP: Map = [
    "................",
    ".......t........",
    ".......t........",
    ".......g........",
    ".......g........",
    ".......g........",
    ".......g........",
    ".......g.......g",
    "......tg.......g",
    ".......t......g.",
    "......th......gg",
    "h...t.th......g.",
    "hh...tggh....g..",
    "h.h..g.gh...gg..",
    "h.h..ggg.h.g.g..",
    ".h.hg..g.h.gg...",
];
/// Les hautes herbes kaya, moitie basse.
const K_KAYA_LOW: Map = [
    ".h..h..gghg.g...",
    ".h.gh..g.gh.g...",
    ".h.g.h.g.gg.g...",
    "h.hg.h.gg.gg....",
    ".hhg..hgg..g....",
    "..h...hg...g...g",
    "..h...hg...hg.g.",
    "..hh..gh...hg.g.",
    "..ghh.gh..gh.g..",
    ".g.hh.gh..g.gg..",
    ".g.h.hggh.g.gg..",
    ".g.h.h.gh.g.g.g.",
    ".g.h.ghgh.ggh.g.",
    ".g.h.ghgh.ggh.g.",
    ".g.h.ghgh.ggh.g.",
    ".g.h.ghgh.ggh.g.",
];
/// La grande fougere zenmai, moitie haute.
const K_ZENMAI_UP: Map = [
    "................",
    "......Fd........",
    ".......d........",
    "......FdF.......",
    ".......d........",
    "d.....FdF.......",
    ".d...F.d.F......",
    "FdF...fdf.....Fd",
    ".d...F.d.F.....d",
    ".FdF..fdf.....Fd",
    "F.d.F.Fd..F.F.d.",
    ".fdf...fdf...fdf",
    ".F.d.FF.d.FF..dF",
    "..fdf..fdf..fdfd",
    ".F.d.FF.d.FF.d.d",
    "..fdf..fdf..fddF",
];
/// La grande fougere zenmai, moitie basse.
const K_ZENMAI_LOW: Map = [
    "..F.d.F.d.F.ddF.",
    "...fdf.fdf.fddF.",
    "..F.d.F.dFF.dFF.",
    "...fdf.fdffddf..",
    "...F.dFFdFFddF..",
    "....fdffdfddf...",
    "...F.dFFdFdd.F..",
    "....fdffddfdf...",
    ".....d..dd.d....",
    "....FdFFdFFdF...",
    "......d.d.d.....",
    ".....FdFdFdF....",
    "......ddd.d.....",
    "......ddd.d.....",
    "......ddd.d.....",
    "......ddd.d.....",
];
/// Le buisson mort kareki : brindilles brunes.
const K_KAREKI: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......d..d......",
    ".......b.d......",
    ".......db.......",
    ".....b..b..b....",
    "...d.b..b..d.d..",
    "....db..b..bb...",
    "......d.b.b.....",
    "......b.b.b.....",
    ".......dbb......",
];
/// Le buisson sasa : longues feuilles de bambou nain en eventail.
const K_SASA: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......L..L......",
    "......l..dL.....",
    "....L.l.Lgg.....",
    ".LL..ll.gggL.L.l",
    "..lgLll.ggd.g.l.",
    "...ldgllggdd.l..",
    "....lllldgg.Ll.g",
    "dgg..glldddgl.dL",
    "..dgggdlggglgg..",
    ".....ggdggg.....",
];
/// L'herbe seche kareshiba : brins blonds, courts.
const K_KARESHIBA: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "........w.......",
    "..w.....w.....w.",
    "..w.w...o....w..",
    "..o...w.o.w..y..",
    "...ow.y.ow.wy...",
    "w..o...yo...w...",
    "..woo..oy..yy..w",
    "..oyo..oy..y.yo.",
    "..o.y.o.oy.y.o..",
    "..o.oyo.oy.yoy..",
    "..o.oyo.oy.yoy..",
];
/// La haute herbe seche (kare-susuki) : brins blonds et plumets.
const K_KARE_SUSUKI: Map = [
    "...........wW...",
    "...........yWw..",
    "y......wW..wW...",
    "y.......WwWyWw..",
    ".y....wWW.yw....",
    "..y....Wwwy.....",
    "...y..wW.oWw....",
    "....y.oWwyo.....",
    "....yo...yoo....",
    ".....y...yoo....",
    "....oy..y.o.o...",
    "....oy..y..oo...",
    "...o..y.y..o.o..",
    "...o..y.y..o.o..",
    "...o..y.y..o.o..",
    "...o..y.y..o.o..",
];
/// Le buisson hotarubukuro : clochettes mauves, et ses lucioles.
const K_HOTARUBUKURO: Map = [
    "................",
    ".....y...y......",
    ".y..............",
    "..............y.",
    ".......p........",
    "......PPP..p....",
    ".......P.dPPP...",
    "....p....d.P....",
    "...PPP.g.d......",
    "...dPgdg.d.dgp..",
    "..p.dgd.gdggPPP.",
    ".PPP.dgdggd..P..",
    "ggPdd.dgdgddyg.d",
    "..gg.dg.gddg.dd.",
    "....ggdddggdd...",
    "......gggd......",
];
const K_FERN_PAL: &Pal = &[('d', 0x2F6A2C), ('f', 0x4E9A3C), ('F', 0x86C95A)];
const K_GRASS_PAL: &Pal = &[('g', 0x5E9A3E), ('h', 0x7DB24E), ('t', 0x9CCB66)];
const K_DEAD_PAL: &Pal = &[('b', 0x8A6A3E), ('d', 0x5E4426), ('l', 0xA8864E)];
const K_SASA_PAL: &Pal = &[('g', 0x3E7E34), ('l', 0x5FA044), ('L', 0x8CCB5E), ('d', 0x26562A)];
const K_DRY_PAL: &Pal = &[('y', 0xD2BA78), ('o', 0xA88E54), ('w', 0xEDE2C4), ('W', 0xF8F2E2)];
const K_HOTARU_PAL: &Pal = &[('g', 0x3E7E34), ('d', 0x2A5A2C), ('p', 0xA884C8), ('P', 0xCDB0E6), ('y', 0xF8EC70)];
const KINOKO_BROWN_PAL: &Pal = &[('b', 0x9A6238), ('d', 0x7C4A2A), ('l', 0xB07644), ('c', 0xCFA87A), ('w', 0xEED9B4)];
const KINOKO_RED_PAL: &Pal = &[('r', 0xD8322A), ('d', 0xB0241E), ('h', 0xEA5044), ('w', 0xF8F2E8), ('s', 0xF0C4BC)];
const KINOKO_STEM_PAL: &Pal = &[('w', 0xEDE4CF), ('f', 0xD8CBAE), ('g', 0xC4B596)];
const KINOKO_FLESH_PAL: &Pal = &[('p', 0xE2C9A0), ('o', 0xC9A77A), ('q', 0xF0DDBC)];

/// Une matiere unie, a peine mouchetee : trois tons ecartes de `spread`, des grains de chacun.
fn plain(base: u32, spread: f32, specks: usize, seed: u32) -> Canvas {
    let pal: Vec<(char, u32)> = vec![('a', tone(base, 1.0 - spread)), ('b', base), ('c', tone(base, 1.0 + spread))];
    drawn(true, |_, _| 0xFF00_0000 | base).sprinkle(&["cc", "c."], &pal, specks / 3, seed).sprinkle(&["a"], &pal, specks, seed + 1).sprinkle(&["c"], &pal, specks, seed + 2).sprinkle(&["aa"], &pal, specks / 4, seed + 3)
}

/// La terre cuite, nue (suyaki) ou teinte (raku) : une pate mate, mouchetee, que raient les traces du tour.
fn fired(base: u32, seed: u32) -> Canvas {
    plain(base, 0.07, 34, seed).fibers(tone(base, 0.9), 7, 5, 12, false, seed + 7).fibers(tone(base, 1.08), 5, 4, 9, false, seed + 8)
}

/// Le carreau d'Arita : une porcelaine blanche peinte d'un quart de medaillon dans un coin (en bas a droite), bordee
/// d'un filet sur les deux bords d'en face. Quatre carreaux tournes chacun d'un quart de tour, coins joints,
/// referment le medaillon. G38 : seize motifs, un par couleur, comme les seize terres cuites emaillees de Minecraft :
/// le kiku (chrysantheme), le seigaiha (vagues), l'asanoha (feuille de chanvre), le karakusa (rinceau), le shippo
/// (anneaux), le kikko (ecaille de tortue), l'uroko (ecailles), l'ichimatsu (damier), le yagasuri (pennes de fleche),
/// le sakura, le tomoe (tourbillon), le hishi (losanges), le kagome (vannerie), le same-komon (points), l'ume (prunier)
/// et le tatewaku (lignes ondulees), peints a la couleur de la teinture et releves d'une seconde couleur (or, rouge de
/// fer, bleu de cobalt ou vert).
fn arita(c: usize) -> Canvas {
    use std::f32::consts::{FRAC_PI_2, PI};
    const GOLD: u32 = 0xD9A441;
    const IRON: u32 = 0xB5372A;
    const COBALT: u32 = 0x2A4DB5;
    const LEAF: u32 = 0x3F7F4E;
    const ACCENT: [u32; 16] = [GOLD, COBALT, GOLD, IRON, COBALT, IRON, LEAF, GOLD, COBALT, GOLD, GOLD, IRON, LEAF, GOLD, COBALT, GOLD];
    let ground = 0xF3EFE4;
    // Le blanc se peint en bleu pale : blanc sur blanc, il ne se verrait pas.
    let main = if c == shared::dyes::WHITE as usize { 0x9DB4D6 } else { shared::dyes::RGB[c] };
    let deep = tone(main, 0.62);
    let pale = mix(main, ground, 0.55);
    let accent = ACCENT[c];
    let paint = move |x: i32, y: i32| -> u32 {
        let (dx, dy) = (31.5 - x as f32, 31.5 - y as f32);
        let dist = (dx * dx + dy * dy).sqrt();
        // La place dans le quart de tour, de 0 a 1.
        let turn = (dy.atan2(dx) / FRAC_PI_2).clamp(0.0, 0.9999);
        // La pastille du coin d'en face, les filets des deux bords loin du medaillon, puis son coeur.
        let far = ((x as f32 + 0.5).powi(2) + (y as f32 + 0.5).powi(2)).sqrt();
        if far < 4.5 || dist < 4.5 {
            return accent;
        }
        if x < 2 || y < 2 || dist < 6.0 {
            return deep;
        }
        if x == 3 || y == 3 {
            return accent;
        }
        // Une bande sur deux pleine, l'autre claire, un trait sombre entre elles.
        let bands = |s: f32, wide: f32| {
            if s % wide < 1.3 {
                deep
            } else if (s / wide) as i32 % 2 == 0 {
                main
            } else {
                pale
            }
        };
        // Les coordonnees depuis le coin du medaillon, et son angle (0 a un quart de tour).
        let (ux, uy, ang) = (dx, dy, turn * FRAC_PI_2);
        // Un trait de largeur `w` a la distance `d` d'une ligne.
        let line = |d: f32, w: f32| d.abs() < w;
        let painted = match c % 16 {
            // Kiku : quatre petales par quart, aux bouts ronds, un plein, un clair.
            0 => {
                let k = turn * 4.0;
                let t = k.fract();
                let tip = 20.0 + 4.5 * (PI * t).sin();
                // L'ecart au bord du petale, mesure le long de l'arc.
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 4.0;
                if dist > tip {
                    None
                } else if dist > tip - 1.5 || edge < 0.8 {
                    Some(deep)
                } else if k as i32 % 2 == 0 {
                    Some(main)
                } else {
                    Some(pale)
                }
            }
            // Seigaiha : les vagues, en arcs autour du coin.
            1 => (dist <= 26.0).then(|| bands(dist - 6.0, 5.0)),
            // Asanoha : la feuille de chanvre, des rayons et des chevrons dont les pointes suivent les rayons.
            2 => {
                let t = (turn * 3.0).fract();
                let ray = t.min(1.0 - t) * FRAC_PI_2 * dist / 3.0;
                let zig = 4.0 * (1.0 - (2.0 * t - 1.0).abs());
                if dist > 25.0 - zig {
                    None
                } else if ray < 0.8 {
                    Some(deep)
                } else {
                    Some(bands(dist - 6.0 + zig, 9.5))
                }
            }
            // Karakusa : le rinceau, des bandes qui s'ecartent en spirale (de deux bandes par quart de tour : elles se
            // raccordent d'un carreau au suivant).
            3 => (dist <= 26.0).then(|| bands(dist - 6.0 + turn * 10.0, 5.0)),
            // Shippo : trois anneaux qui se chevauchent sur l'arc du milieu.
            4 => (dist <= 26.0).then(|| {
                let rings: Vec<f32> = (0..3)
                    .map(|k| {
                        let a = (k as f32 + 0.5) / 3.0 * FRAC_PI_2;
                        ((ux - 16.0 * a.cos()).powi(2) + (uy - 16.0 * a.sin()).powi(2)).sqrt()
                    })
                    .collect();
                if rings.iter().any(|r| line(r - 8.5, 0.9)) {
                    deep
                } else if rings.iter().filter(|r| **r < 8.5).count() == 1 {
                    main
                } else {
                    pale
                }
            }),
            // Kikko : des hexagones emboites (la distance au centre mesuree en hexagone).
            5 => {
                let seg = (ang % (PI / 3.0)) - PI / 6.0;
                let h = dist * seg.cos();
                (h <= 24.0).then(|| bands(h - 6.0, 5.0))
            }
            // Uroko : des triangles poses sur chaque anneau, deux de plus par anneau.
            6 => (dist <= 26.0).then(|| {
                let r = (dist - 6.0) / 6.0;
                let t = (turn * 3.0 + 0.5 * (r.floor() as i32 % 2) as f32).fract();
                let rise = 1.0 - (2.0 * t - 1.0).abs();
                if line(r.fract() - rise, 0.12) || r.fract() < 0.1 {
                    deep
                } else if r.fract() < rise {
                    main
                } else {
                    pale
                }
            }),
            // Ichimatsu : un damier en anneaux et en secteurs.
            7 => (dist <= 26.0).then(|| {
                let (r, t) = ((dist - 6.0) / 5.0, turn * 6.0);
                if r.fract() < 0.18 || t.fract() < 0.16 {
                    deep
                } else if (r as i32 + t as i32) % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
            // Yagasuri : les pennes de fleche, des chevrons dans chaque secteur.
            8 => (dist <= 26.0).then(|| {
                let t = (turn * 3.0).fract();
                if t.min(1.0 - t) < 0.05 {
                    deep
                } else {
                    bands(dist - 6.0 + 5.0 * (2.0 * t - 1.0).abs(), 6.5)
                }
            }),
            // Sakura : des petales echancres au bout.
            9 => {
                let k = turn * 2.5;
                let t = k.fract();
                let notch = 3.5 * (-((t - 0.5) * 9.0).powi(2)).exp();
                let tip = 21.0 + 4.0 * (PI * t).sin() - notch;
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 2.5;
                if dist > tip {
                    None
                } else if dist > tip - 1.5 || edge < 0.8 {
                    Some(deep)
                } else if dist < 10.0 {
                    Some(pale)
                } else {
                    Some(main)
                }
            }
            // Tomoe : trois virgules qui tournent, larges et serrees.
            10 => (dist <= 26.0).then(|| {
                let s = dist * 0.8 + turn * 18.0;
                if s % 9.0 < 2.2 {
                    deep
                } else if (s / 9.0) as i32 % 2 == 0 {
                    main
                } else {
                    ground
                }
            }),
            // Hishi : des losanges.
            11 => (dist <= 26.0).then(|| {
                let (u, v) = ((ux + uy) / 6.0, (ux - uy) / 6.0);
                if u.fract() < 0.17 || v.rem_euclid(1.0) < 0.17 {
                    deep
                } else if (u.floor() as i32 + v.floor() as i32) % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
            // Kagome : la vannerie, trois familles de lignes a soixante degres.
            12 => (dist <= 26.0).then(|| {
                let fam = [0.0f32, PI / 3.0, 2.0 * PI / 3.0].map(|a| (ux * a.cos() + uy * a.sin()).rem_euclid(7.0));
                if fam.iter().any(|d| *d < 1.3) {
                    deep
                } else if fam.iter().filter(|d| **d < 3.5).count() >= 2 {
                    main
                } else {
                    pale
                }
            }),
            // Same-komon : de fins points en arcs.
            13 => (dist <= 26.0).then(|| {
                let r = ((dist - 6.0) / 4.0).round() * 4.0 + 6.0;
                let n = (r * FRAC_PI_2 / 4.0).round().max(1.0);
                let a = ((turn * n).round() / n) * FRAC_PI_2;
                let d = ((ux - r * a.cos()).powi(2) + (uy - r * a.sin()).powi(2)).sqrt();
                if d < 1.4 {
                    deep
                } else {
                    pale
                }
            }),
            // Ume : des petales ronds, et les etamines au coeur.
            14 => {
                let k = turn * 2.0;
                let t = k.fract();
                let tip = 16.0 + 8.0 * (PI * t).sin().sqrt();
                let edge = t.min(1.0 - t) * FRAC_PI_2 * dist / 2.0;
                if dist > tip {
                    None
                } else if dist < 9.0 && (turn * 8.0).fract() < 0.3 {
                    Some(accent)
                } else if dist > tip - 1.5 || edge < 0.7 {
                    Some(deep)
                } else {
                    Some(main)
                }
            }
            // Tatewaku : des lignes qui ondulent en s'eloignant du coin.
            _ => (dist <= 26.0).then(|| {
                let t = (turn * 4.0 + 0.09 * (dist * 0.55).sin()).fract();
                if t.min(1.0 - t) < 0.09 {
                    deep
                } else if (turn * 4.0 + 0.09 * (dist * 0.55).sin()) as i32 % 2 == 0 {
                    main
                } else {
                    pale
                }
            }),
        };
        match painted {
            Some(col) => col,
            // Un dernier filet autour du medaillon, puis la porcelaine nue.
            None if (28.2..29.4).contains(&dist) => main,
            None => ground,
        }
    };
    drawn(true, move |x, y| 0xFF00_0000 | paint(x as i32, y as i32))
}

fn dyed_tiles(img: &mut Img) {
    for c in 0..16u16 {
        let base = shared::dyes::WOOL_RGB[c as usize];
        // Le noir garde des reflets visibles.
        let light = if c == shared::dyes::BLACK as u16 { 1.12 } else { 1.22 };
        let pal: Vec<(char, u32)> = vec![('a', tone(base, 0.8)), ('b', base), ('c', tone(base, light))];
        Canvas::tiled(&FUR, &pal).sprinkle(&["c", "b"], &pal, 26, 99).sprinkle(&["a"], &pal, 20, 100).blit(img, t::DYED_WOOL + c, 255);
        // La paroi shoji teinte : le treillis de bois de la paroi nue, le papier washi a la couleur de la teinture
        // (eclaircie : la lumiere le traverse).
        let paper = mix(shared::dyes::RGB[c as usize], 0xF2E9D8, if c == shared::dyes::WHITE as u16 { 0.0 } else { 0.38 });
        let shoji: Vec<(char, u32)> = vec![('w', 0x5A3A28), ('p', paper), ('q', tone(paper, 0.88))];
        Canvas::tiled(&SHOJI, &shoji).lock(&shoji, "w").sprinkle(&["q"], &shoji, 26, 91).blit_paper(img, t::DYED_GLASS + c, 0x5A3A28, 150);
        // Le raku (la terre cuite teinte), le carreau d'Arita (l'emaillee), la poudre de shikkui (une poussiere
        // grenue) et le shikkui (un enduit lisse, a peine marque par la taloche).
        let k = c as usize;
        fired(shared::dyes::TERRACOTTA_RGB[k], 420 + c as u32 * 11).blit(img, t::RAKU + c, 255);
        arita(k).blit(img, t::ARITA + c, 255);
        let grain = shared::dyes::POWDER_RGB[k];
        let sand: Vec<(char, u32)> = vec![('a', tone(grain, 0.86)), ('b', grain), ('c', tone(grain, 1.16))];
        plain(grain, 0.1, 96, 530 + c as u32 * 17).sprinkle(&["ca", "ac"], &sand, 14, 531 + c as u32 * 17).sprinkle(&["a.", "ca"], &sand, 10, 532 + c as u32 * 17).blit(img, t::SHIKKUI_POWDER + c, 255);
        plain(shared::dyes::CONCRETE_RGB[k], 0.035, 18, 640 + c as u32 * 13).blit(img, t::SHIKKUI + c, 255);
    }
}

/// La couette kakebuton : un semis de losanges kasuri sur le fond de la couleur.
const KAKEBUTON: Map = [
    "iiiiiiiiiiiiiiii",
    "iiiwiiiiiiiwiiii",
    "iiwiwiiiiiwiwiii",
    "iiiwiiiiiiiwiiii",
    "iiiiiiiiiiiiiiii",
    "iiiiiiiwiiiiiiiw",
    "wiiiiiwiwiiiiiwi",
    "iiiiiiiwiiiiiiiw",
    "iiiiiiiiiiiiiiii",
    "iiiwiiiiiiiwiiii",
    "iiwiwiiiiiwiwiii",
    "iiiwiiiiiiiwiiii",
    "iiiiiiiiiiiiiiii",
    "iiiiiiiwiiiiiiiw",
    "wiiiiiwiwiiiiiwi",
    "iiiiiiiwiiiiiiiw",
];
/// Le matelas shikibuton : un coton blanc, pique de loin en loin.
const SHIKIBUTON: Map = [
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwqwwwwwwwqwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwqwwwwwwwq",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
];
/// L'oreiller makura, vu du dessus : la toile ecrue, nouee de rouge aux deux bouts.
const MAKURA: Map = [
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
    "ppprrpppppprrppp",
];
/// La natte goza : les brins de paille, une rangee claire, une rangee liee par les fils de chaine.
const GOZA: Map = [
    "bbbbbbbbbbbbbbbb",
    "acaaacaaacaaacaa",
    "bbbbbbbbbbbbbbbb",
    "aaacaaacaaacaaac",
    "bbbbbbbbbbbbbbbb",
    "acaaacaaacaaacaa",
    "bbbbbbbbbbbbbbbb",
    "aaacaaacaaacaaac",
    "bbbbbbbbbbbbbbbb",
    "acaaacaaacaaacaa",
    "bbbbbbbbbbbbbbbb",
    "aaacaaacaaacaaac",
    "bbbbbbbbbbbbbbbb",
    "acaaacaaacaaacaa",
    "bbbbbbbbbbbbbbbb",
    "aaacaaacaaacaaac",
];
/// L'oreiller de paille roulee de la natte, lie de deux cordelettes.
const GOZA_ROLL: Map = [
    "bbbbrbbbbbbrbbbb",
    "aaaaraaaaaaraaaa",
    "bbbbrbbbbbbrbbbb",
    "ccccrccccccrcccc",
    "bbbbrbbbbbbrbbbb",
    "aaaaraaaaaaraaaa",
    "bbbbrbbbbbbrbbbb",
    "ccccrccccccrcccc",
    "bbbbrbbbbbbrbbbb",
    "aaaaraaaaaaraaaa",
    "bbbbrbbbbbbrbbbb",
    "ccccrccccccrcccc",
    "bbbbrbbbbbbrbbbb",
    "aaaaraaaaaaraaaa",
    "bbbbrbbbbbbrbbbb",
    "ccccrccccccrcccc",
];
/// Le futon plie pour le jour : le matelas en trois, la couette par-dessus, l'oreiller au sommet.
const FUTON_ICON: Map = [
    "................",
    "................",
    ".....kkkkkk.....",
    "....krpppprk....",
    "....krpppprk....",
    "..kkkkkkkkkkkk..",
    ".kxxxXxxxXxxxxk.",
    ".kxXxxxXxxxXxxk.",
    ".kddddddddddddk.",
    ".kxxxXxxxXxxxxk.",
    ".kxXxxxXxxxXxxk.",
    ".kkkkkkkkkkkkkk.",
    "kwwwwwwwwwwwwwwk",
    "kwqqqqqqqqqqqqwk",
    "kwwwwwwwwwwwwwwk",
    ".kkkkkkkkkkkkkk.",
];
/// La natte goza roulee, nouee d'une cordelette.
const GOZA_ICON: Map = [
    "................",
    "................",
    "................",
    "................",
    "..kkkkkkkkkkkk..",
    ".kcckbbbbrbbbbk.",
    "kcbbckaaaraaaaak",
    "kcbcckbbbrbbbbbk",
    "kcbbckaaaraaaaak",
    "kcccckbbbrbbbbbk",
    ".kcckaaaaraaaak.",
    "..kkkkkkkkkkkk..",
    "................",
    "................",
    "................",
    "................",
];
/// La bougie rosoku : plus large en haut, comme les bougies de cire japonaises, la meche dressee.
const ROSOKU_ICON: Map = [
    "................",
    ".......n........",
    ".......nn.......",
    "....kkkkkkkk....",
    "....kXxxxxdk....",
    "....kXxxxxdk....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kXxxdk.....",
    ".....kkkkkk.....",
    "................",
];
const BEDDING_PAL: &Pal = &[('w', 0xF2EEE4), ('q', 0xDAD4C6), ('p', 0xE9DDC0), ('r', 0xC8382A), ('k', 0x1E1830)];
const GOZA_PAL: &Pal = &[('a', 0xD8B45A), ('b', 0xE8CC7A), ('c', 0xA88838), ('r', 0x8A3A22), ('k', 0x1E1830)];

/// Un petit dessin dans le coin de sa tuile, a un pixel des bords (la marge `mesh::CORNER`), sur fond transparent : la
/// meche et la flamme d'une bougie, que le maillage ne lit que la.
fn corner(rows: &[&str], pal: &Pal) -> Canvas {
    let mut px = vec![0u32; N * N];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch != '.' {
                px[(y + 1) * N + x + 1] = color(pal, ch);
            }
        }
    }
    Canvas { px, wrap: false, locked: Vec::new() }
}

/// La cire d'une bougie : unie, a peine marbree.
fn wax(base: u32, seed: u32) -> Canvas {
    plain(base, 0.05, 14, seed)
}

/// La couleur de la cire teinte : celle du shikkui, adoucie d'un peu d'ivoire.
fn wax_color(c: usize) -> u32 {
    mix(shared::dyes::CONCRETE_RGB[c], 0xFFF4DC, 0.16)
}

/// Les futons, la natte goza et les bougies rosoku : ce qui les habille, et leurs icones.
fn bedding_tiles(img: &mut Img) {
    const IVORY: u32 = 0xEADFB8;
    let candle = |wax: u32| -> Vec<(char, u32)> { vec![('k', 0x1E1830), ('n', 0x2A2420), ('x', wax), ('X', tone(wax, 1.3)), ('d', tone(wax, 0.78))] };
    for c in 0..16u16 {
        let k = c as usize;
        let base = shared::dyes::WOOL_RGB[k];
        // Le motif : un ton clair de la couleur ; sur le blanc, un indigo pale.
        let motif = if c == shared::dyes::WHITE as u16 { 0x8FA3CC } else { mix(base, 0xFFFFFF, if c == shared::dyes::BLACK as u16 { 0.45 } else { 0.6 }) };
        let pal: Vec<(char, u32)> = vec![('i', base), ('w', motif)];
        Canvas::tiled(&KAKEBUTON, &pal).blit(img, t::FUTON_QUILT + c, 255);
        let mut icon = BEDDING_PAL.to_vec();
        icon.extend([('x', base), ('X', motif), ('d', tone(base, 0.72))]);
        Canvas::item(&FUTON_ICON, &icon).blit(img, t::FUTON_ICONS + c, 255);
        wax(wax_color(k), 760 + c as u32 * 7).blit(img, t::CANDLES + c, 255);
        Canvas::item(&ROSOKU_ICON, &candle(wax_color(k))).blit(img, t::CANDLE_ICONS + c, 255);
    }
    Canvas::tiled(&SHIKIBUTON, BEDDING_PAL).blit(img, t::FUTON_MATTRESS, 255);
    Canvas::tiled(&MAKURA, BEDDING_PAL).blit(img, t::FUTON_PILLOW, 255);
    plain(0xC8382A, 0.06, 10, 741).blit(img, t::FUTON_PILLOW_END, 255);
    Canvas::tiled(&GOZA, GOZA_PAL).sprinkle(&["c"], GOZA_PAL, 8, 742).blit(img, t::GOZA, 255);
    Canvas::tiled(&GOZA_ROLL, GOZA_PAL).blit(img, t::GOZA_PILLOW, 255);
    plain(0xA88838, 0.1, 30, 743).blit(img, t::GOZA_PILLOW_END, 255);
    Canvas::item(&GOZA_ICON, GOZA_PAL).blit(img, t::GOZA_ICON, 255);
    wax(IVORY, 744).blit(img, t::ROSOKU, 255);
    Canvas::item(&ROSOKU_ICON, &candle(IVORY)).blit(img, t::ROSOKU_ICON, 255);
    // La meche noircie (deux pixels de cote) ; la flamme, en goutte : le coeur clair, la base bleue.
    let fire: &Pal = &[('n', 0x2A2420), ('m', 0x4A4038), ('y', 0xFFD23A), ('w', 0xFFF6C8), ('o', 0xFF8A1E), ('b', 0x4A8CE0)];
    corner(&["mn", "nn"], fire).blit(img, t::CANDLE_WICK, 255);
    corner(&["..yy..", "..yy..", ".yyyy.", ".ywwy.", "yywwyy", "yowwoy", ".oooo.", "..bb.."], fire).blit(img, t::CANDLE_FLAME, 255);
}

/// Le metier hataori, de face : la chaine tendue entre ses deux ensouples, le peigne en travers, et l'etoffe
/// indigo qui monte.
const HATAORI_FRONT: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "abkwkwkwkwkwkwba",
    "abkwkwkwkwkwkwba",
    "abkwkwkwkwkwkwba",
    "abddddddddddddba",
    "abkwkwkwkwkwkwba",
    "abkwkwkwkwkwkwba",
    "abiIiIiIiIiIiIba",
    "abIiIiIiIiIiIiba",
    "abiIiIiIiIiIiIba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "aaaaaaaaaaaaaaaa",
];
/// Son cote : les montants, une jambe de force, la nappe de fils vue par la tranche et le rouleau d'etoffe.
const HATAORI_SIDE: Map = [
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "abakkkkkkkkkkaba",
    "abakkkkkkkkddaba",
    "abakkkkkkddkkaba",
    "abakkkkddkkkkaba",
    "abakkddkkkkkkaba",
    "abaddkkkkkkkkaba",
    "abakkkkkkkkkkaba",
    "abawwwwwwwwiIaba",
    "abakkkkkkkkIiaba",
    "aaaaaaaaaaaaaaaa",
    "acccccccccccccca",
    "aaaaaaaaaaaaaaaa",
];
/// Son dessus : la chaine, le peigne, la navette rouge posee dessus, l'etoffe deja tissee.
const HATAORI_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "abwtwtwtwtwtwtba",
    "abwtwtwtwtwtwtba",
    "abwtwtwtwtwtwtba",
    "abwtwtwtwtwtwtba",
    "abddddddddddddba",
    "abwtwtwtwtwtwtba",
    "abwtwtwrrrrtwtba",
    "abiIiIiIiIiIiIba",
    "abIiIiIiIiIiIiba",
    "abiIiIiIiIiIiIba",
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];
const HATAORI_PAL: &Pal = &[('a', 0x9C7A4A), ('b', 0xC9A56C), ('c', 0xDDBB82), ('d', 0xB8935B), ('k', 0x3E2A20), ('w', 0xF2EAD6), ('t', 0xD8CDB0), ('i', 0x2E4A7A), ('I', 0x4468A0), ('r', 0xC8382A)];

/// L'icone d'une banniere nobori : sa traverse de cedre, et l'etoffe qui en pend (14 points sur 28, la ou
/// l'interface pose les motifs : `ui::BANNER_CLOTH`).
fn banner_icon(cloth: u32) -> Canvas {
    const INK: u32 = 0x1E1830;
    let mut px = vec![0u32; N * N];
    let mut set = |x: usize, y: usize, c: u32| px[y * N + x] = 0xFF00_0000 | c;
    for x in 4..28 {
        let end = x == 4 || x == 27;
        set(x, 0, INK);
        set(x, 1, if end { INK } else { 0x86583F });
        set(x, 2, if end { INK } else { 0x6B4433 });
        set(x, 3, INK);
    }
    for y in 3..32 {
        for x in 8..24 {
            let c = if x == 8 || x == 23 || y == 31 {
                INK
            } else if x == 9 || x == 22 || y == 30 {
                tone(cloth, 0.84)
            } else if (y - 3) % 4 == 3 {
                tone(cloth, 0.955)
            } else {
                cloth
            };
            set(x, y, c);
        }
    }
    Canvas { px, wrap: false, locked: Vec::new() }
}

/// Le bois de la hampe et de la traverse des bannieres, par morceaux (voir `nobori::push_banner`) : le bout
/// (3 points de cote, en haut a gauche), la traverse (a sa droite : clair dessus, sombre dessous) et la hampe
/// (dessous : claire a gauche, sombre a droite).
fn banner_pole() -> Canvas {
    let [dark, mid, light] = [0x5A3A28u32, 0x6B4433, 0x86583F];
    let mut px = vec![0xFF00_0000 | mid; N * N];
    for y in 0..N {
        for x in 0..N {
            let c = if x >= 4 && y < 3 {
                [light, mid, dark][y]
            } else if x < 3 && y >= 4 {
                [light, mid, dark][x]
            } else if x < 3 && y < 3 {
                if x == 1 && y == 1 { light } else { mid }
            } else {
                mid
            };
            px[y * N + x] = 0xFF00_0000 | c;
        }
    }
    Canvas { px, wrap: false, locked: Vec::new() }
}

/// Les bannieres nobori et le metier hataori : les icones des bannieres, leur bois, les faces du metier.
fn banner_tiles(img: &mut Img) {
    for c in 0..16u16 {
        banner_icon(shared::dyes::WOOL_RGB[c as usize]).blit(img, t::BANNER_ICONS + c, 255);
    }
    banner_pole().blit(img, t::BANNER_POLE, 255);
    Canvas::tiled(&HATAORI_FRONT, HATAORI_PAL).blit(img, t::LOOM_FRONT, 255);
    Canvas::tiled(&HATAORI_SIDE, HATAORI_PAL).blit(img, t::LOOM_SIDE, 255);
    Canvas::tiled(&HATAORI_TOP, HATAORI_PAL).blit(img, t::LOOM_TOP, 255);
}

fn chest_and_kabocha_tiles(img: &mut Img) {
    // Les ferrures sombres, le fermoir clair, et les taches de patine comme sur les blocs d'akagane.
    for age in 0..4usize {
        let [a, b, c, d, _, g] = COPPER_AGES[age];
        let pal: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('i', d), ('s', c), ('g', g)];
        let specks = [0, 6, 14, 10][age];
        let cv = Canvas::tiled(&TANSU, &pal);
        let cv = if specks > 0 { cv.lock(&pal, "ais").sprinkle(&["g"], &pal, specks, 410 + age as u32) } else { cv };
        cv.blit(img, t::COPPER_CHEST0 + age as u16, 255);
    }
    let face = |hollow: u32, rim: u32| -> Vec<(char, u32)> {
        let mut p = KABOCHA_PAL.to_vec();
        p.push(('k', hollow));
        p.push(('o', rim));
        p
    };
    Canvas::tiled(&KABOCHA_FACE, &face(0x3A2412, 0xE8902A)).blit(img, t::KABOCHA_FACE, 255);
    Canvas::tiled(&KABOCHA_FACE, &face(0xFFE27A, 0xFFB040)).blit(img, t::KABOCHA_LIT, 255);
}

/// L'icone d'une porte : ses deux moities reduites de moitie, l'une sur l'autre, au milieu de la case (on garde
/// les bords : colonnes et lignes 0, 2, 4, 6, 9, 11, 13 et 15).
fn door_icon(top: &Map, low: &Map) -> Vec<String> {
    let pick = |k: usize| (k * 15 + 3) / 7;
    (0..16)
        .map(|y| {
            let src = if y < 8 { top[pick(y)] } else { low[pick(y - 8)] };
            let row: Vec<char> = src.chars().collect();
            (0..16).map(|x| if (4..12).contains(&x) { row[pick(x - 4)] } else { '.' }).collect()
        })
        .collect()
}

/// Portes (haut, bas, icone) et trappes : fusuma et age-buta de bois, kura de fer, akagane de chaque patine.
fn door_tiles(img: &mut Img) {
    Canvas::tiled(&FUSUMA_TOP, FUSUMA_PAL).blit(img, t::DOOR_TOP, 255);
    Canvas::tiled(&FUSUMA, FUSUMA_PAL).blit(img, t::DOOR, 255);
    Canvas::item(&door_icon(&FUSUMA_TOP, &FUSUMA), FUSUMA_PAL).blit(img, t::DOOR_ICONS, 255);
    Canvas::tiled(&KURA_TOP, STEEL_PAL).blit(img, t::IRON_DOOR_TOP, 255);
    Canvas::tiled(&KURA, STEEL_PAL).blit(img, t::IRON_DOOR, 255);
    Canvas::item(&door_icon(&KURA_TOP, &KURA), STEEL_PAL).blit(img, t::DOOR_ICONS + 1, 255);
    Canvas::tiled(&AGEBUTA, AGEBUTA_PAL).blit(img, t::TRAPDOOR, 255);
    Canvas::tiled(&KURA_TRAP, STEEL_PAL).blit(img, t::IRON_TRAPDOOR, 255);
    // Les fusuma et les age-buta des autres essences (le hinoki garde les siens) : le meme paysage a l'encre, le
    // cadre dans le bois de l'essence, le papier a peine teinte par lui ; la trappe, dans ses planches.
    for (e, look) in WOOD_LOOKS.iter().enumerate().skip(1) {
        use shared::woods as w;
        let e = e as u8;
        let wood = |ch: char| color(look.planks, ch) & 0x00FF_FFFF;
        let pal: Vec<(char, u32)> = vec![
            ('w', mix(wood('a'), 0x000000, 0.25) & 0x00FF_FFFF),
            ('p', mix(0xF2E9D8, wood('c'), 0.18) & 0x00FF_FFFF),
            ('q', mix(0xDDD2BE, wood('c'), 0.25) & 0x00FF_FFFF),
            ('k', 0x6B727E),
            ('r', 0xC8382A),
            ('h', mix(wood('a'), 0x000000, 0.5) & 0x00FF_FFFF),
        ];
        Canvas::tiled(&FUSUMA_TOP, &pal).blit(img, w::tile_of(e, w::T_DOOR_HIGH), 255);
        Canvas::tiled(&FUSUMA, &pal).blit(img, w::tile_of(e, w::T_DOOR_LOW), 255);
        Canvas::item(&door_icon(&FUSUMA_TOP, &FUSUMA), &pal).blit(img, w::tile_of(e, w::T_DOOR_ICON), 255);
        Canvas::tiled(&AGEBUTA, look.planks).blit(img, w::tile_of(e, w::T_TRAPDOOR), 255);
    }
    for age in 0..4usize {
        let [a, b, c, d, s, _] = COPPER_AGES[age];
        let pal: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('d', d), ('s', s)];
        let base = t::COPPER_DOOR0 + age as u16 * 3;
        Canvas::tiled(&AKAGANE_DOOR, &pal).blit(img, base, 255);
        Canvas::tiled(&AKAGANE_DOOR_TOP, &pal).blit(img, base + 1, 255);
        Canvas::tiled(&AKAGANE_TRAP, &pal).blit(img, base + 2, 255);
        Canvas::item(&door_icon(&AKAGANE_DOOR_TOP, &AKAGANE_DOOR), &pal).blit(img, t::DOOR_ICONS + 2 + age as u16, 255);
    }
}

/// Les icones des panneaux : le kanban sur son pied, l'ema sous sa potence et ses chaines, tous deux traces de
/// quelques traits d'encre et marques d'un sceau vermillon.
const KANBAN_ICON: Map = [
    "................",
    ".hhhhhhhhhhhhhh.",
    ".hcccccccccccch.",
    ".hbkkkbkkkkbbbh.",
    ".hbbbbbbbbbbbbh.",
    ".hbkkkkkbkkkbbh.",
    ".hbbbbbbbbbbbbh.",
    ".hbkkbkkkbbrrbh.",
    ".hddddddddddddh.",
    ".hhhhhhhhhhhhhh.",
    ".......dh.......",
    ".......dh.......",
    ".......dh.......",
    ".......dh.......",
    ".......dh.......",
    "................",
];
const EMA_ICON: Map = [
    "................",
    "..dddddddddddd..",
    "..hhhhhhhhhhhh..",
    "....g......g....",
    "....G......G....",
    "....g......g....",
    ".hhhhhhhhhhhhhh.",
    ".hcccccccccccch.",
    ".hbkkkkbkkkbbbh.",
    ".hbbbbbbbbbbbbh.",
    ".hbkkbkkkkbrrbh.",
    ".hbbbbbbbbbbbbh.",
    ".hddddddddddddh.",
    ".hhhhhhhhhhhhhh.",
    "................",
    "................",
];

/// Les icones des kanban et des ema de chaque essence, dans les couleurs de ses planches (`t::SIGN_ICONS` : les
/// kanban, puis les ema).
fn sign_icons(img: &mut Img) {
    for (e, look) in WOOD_LOOKS.iter().enumerate() {
        let wood = |ch: char| color(look.planks, ch) & 0x00FF_FFFF;
        let pal: Vec<(char, u32)> = vec![
            ('a', wood('a')),
            ('b', wood('b')),
            ('c', wood('c')),
            ('d', wood('d')),
            ('h', mix(wood('a'), 0x000000, 0.4) & 0x00FF_FFFF),
            ('k', 0x2A2430),
            ('r', 0xC8382A),
            ('g', 0x6A7084),
            ('G', 0x3A3C4A),
        ];
        Canvas::item(&KANBAN_ICON, &pal).blit(img, t::SIGN_ICONS + e as u16, 255);
        Canvas::item(&EMA_ICON, &pal).blit(img, t::SIGN_ICONS + 16 + e as u16, 255);
    }
}

const CACTUS: Map = [
    "abbcbbbaabbcbbba",
    "abscbbbaabbcbbba",
    "abbcbbbaabbcbsba",
    "abbcbbbaabbcbbba",
    "abbcbbsaabbcbbba",
    "abbcbbbaabscbbba",
    "abbcbbbaabbcbbba",
    "asbcbbbaabbcbbsa",
    "abbcbbbaabbcbbba",
    "abbcbsbaabbcbbba",
    "abbcbbbaasbcbbba",
    "abbcbbbaabbcbbba",
    "abscbbbaabbcbsba",
    "abbcbbbaabbcbbba",
    "abbcbbsaabbcbbba",
    "abbcbbbaabbcbbba",
];
const CACTUS_PAL: &Pal = &[('a', 0x2F6A3A), ('b', 0x44894A), ('c', 0x62A85E), ('s', 0xECE9D2)];

// ---------------------------------------------------------------- plantes et objets poses

/// Riz mur : tiges vertes, epis dores qui retombent.
const RICE: Map = [
    "....y.....y.....",
    "...yy....yy...y.",
    "..y.y...y.y..yy.",
    ".y..g..y..g.y.g.",
    ".y..g..y..g.y.g.",
    "....g.....g...g.",
    "..g.g...g.g...g.",
    "..g.gg..g.gg..g.",
    "..g.g...g.g..gg.",
    "..gg.g..gg.g.g..",
    "...g.g...g.g.g..",
    "...g.g...g.g.gg.",
    "...gg....gg...g.",
    "...g.g...g.g..g.",
    "..gg.g..gg.g.gg.",
    "..g..g..g..g.g..",
];
const RICE_GREEN: &Pal = &[('y', 0x6FA844), ('g', 0x5E9A3E)];
const RICE_RIPE: &Pal = &[('y', 0xE2B84A), ('g', 0x9AA04A)];

/// Radis daikon : fanes vertes, collet blanc qui sort de terre.
const DAIKON: Map = [
    "................",
    "................",
    "................",
    "................",
    "..g...g...g...g.",
    ".gg..gg..gg..gg.",
    ".g.g.g.g.g.g.g.g",
    ".g.g.g.g.g.g.g.g",
    "..gg..gg..gg..gg",
    "..g...g...g...g.",
    "..g...g...g...g.",
    ".ggg.ggg.ggg.ggg",
    "..g...g...g...g.",
    ".www.www.www.www",
    ".wrw.wrw.wrw.wrw",
    "..w...w...w...w.",
];
const DAIKON_LEAF: &Pal = &[('g', 0x4E9A3E), ('w', 0x4E9A3E), ('r', 0x3E7E34)];
const DAIKON_RIPE: &Pal = &[('g', 0x4E9A3E), ('w', 0xF2EEE4), ('r', 0xD8D2C4)];

/// Jeune cerisier en fleurs.
const SAKURA: Map = [
    "................",
    "......pp........",
    ".....pqqp..pp...",
    "....pqqqqppqqp..",
    "....pqqqqpqqqp..",
    ".....pqqp.pqp...",
    "......pp...p....",
    ".......t..t.....",
    ".......t.t......",
    ".......tt.......",
    ".......t........",
    "......tt........",
    "......t.........",
    "......t.........",
    ".....ttt........",
    "....ttttt.......",
];
const SAKURA_PAL: &Pal = &[('p', 0xE890AE), ('q', 0xF9C8D6), ('t', 0x5A3A28)];

/// Lanterne de papier au bout d'une perche.
const BONBORI: Map = [
    "................",
    "................",
    "......kkkk......",
    ".....kyyyyk.....",
    ".....kyffyk.....",
    ".....kyffyk.....",
    ".....kyyyyk.....",
    "......kkkk......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    ".......tt.......",
    "......tttt......",
];
const BONBORI_PAL: &Pal = &[('k', 0x8A2A22), ('y', 0xF7E3A6), ('f', 0xFFB23A), ('t', 0x5A3A28)];
const SIGNAL_ON: &Pal = &[('k', 0x4A3A7A), ('y', 0xD9C8FF), ('f', 0xB48CFF), ('t', 0x5A3A28)];
const SIGNAL_OFF: &Pal = &[('k', 0x2E2A40), ('y', 0x5A5470), ('f', 0x443E58), ('t', 0x5A3A28)];

const WIRE: Map = [
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    "wwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwww",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
];

/// Le fil est blanc : sa couleur vient de la puissance du signal.
const WIRE_PAL: &Pal = &[('w', 0xFFFFFF)];

const LEVER: Map = [
    "................",
    "................",
    "................",
    "..........rr....",
    ".........rrrr...",
    "..........rr....",
    ".........tt.....",
    "........tt......",
    ".......tt.......",
    ".......tt.......",
    "......tt........",
    "......tt........",
    "....ssssssss....",
    "...sccccccccs...",
    "...sbbbbbbbbs...",
    "...ssssssssss...",
];
const LEVER_PAL: &Pal = &[('r', 0xC8382A), ('t', 0x5A3A28), ('s', 0x565C67), ('c', 0x9BA2AD), ('b', 0x858C98)];

/// Herbes de la pampa (susuki).
const SUSUKI: Map = [
    "................",
    "................",
    "....h......h....",
    "...hg.....h.....",
    "...g..h...g..h..",
    "..gg..g..gg..g..",
    "..g..gg..g..gg..",
    "..g..g..gg..g...",
    ".gg..g..g...g..h",
    ".g..gg..g..gg..g",
    ".g..g..gg..g..gg",
    ".g.gg..g..gg..g.",
    "gg.g..gg..g..gg.",
    "g..g..g..gg..g..",
    "g.gg.gg..g..gg..",
    "g.g..g..gg..g...",
];
const SUSUKI_PAL: &Pal = &[('g', 0x5E9A3E), ('h', 0x9CCB66)];

/// Lycoris rouge (higanbana).
const HIGANBANA: Map = [
    "................",
    "...r.r..r.r.....",
    "..r..rrrr..r....",
    ".r..rrrrrr..r...",
    "...rrryyrrr.....",
    ".r.rrryyrrr.r...",
    "..r.rrrrrr.r....",
    "...r.rrrr.r.....",
    "..r...gg...r....",
    ".......g........",
    ".......g........",
    ".......g........",
    ".......g........",
    "......gg........",
    "......g.........",
    "......g.........",
];
const HIGANBANA_PAL: &Pal = &[('r', 0xD8322A), ('y', 0xF2C84A), ('g', 0x4E8A3A)];

/// Satokibi : trois cannes a noeuds, quelques feuilles fines.
const SATOKIBI: Map = [
    "..g.....h....g..",
    "..gl....h...lg..",
    "..g.l...hl.l.g..",
    "..n..l..n.l..n..",
    "..g...l.g....g..",
    "..g.....g....g..",
    ".lg.....gl...g..",
    "l.n.....n.l..n..",
    "..g.....g..l.g..",
    "..g.....g....g..",
    "..g....lg....gl.",
    "..n...l.n....n.l",
    "..g.....g....g..",
    "..g.....g....g..",
    "..g.....g....g..",
    "..n.....n....n..",
];
const SATOKIBI_PAL: &Pal = &[('g', 0x8CC45A), ('n', 0x5E8A3A), ('l', 0x6FAF4A), ('h', 0xB8E07A)];
/// Shiitake : un chapeau brun mouchete de blanc sur un pied creme.
const SHIITAKE: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cccccc.....",
    "...cccwccccc....",
    "..ccccccccwcc...",
    "..cwcccccccccc..",
    "..dddddddddddd..",
    "......ssss......",
    "......ssss......",
    "......ssss......",
    ".....ssssss.....",
];
const SHIITAKE_PAL: &Pal = &[('c', 0x8A5A36), ('w', 0xE8D8C0), ('d', 0x5E3A22), ('s', 0xEDE2C8)];
/// Beni-tengu-take : un chapeau rouge seme de points blancs.
const BENITENGU: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "......rrrr......",
    "....rrwrrrrr....",
    "...rrrrrrwrrr...",
    "..rwrrrrrrrrwr..",
    "..rrrrwrrrrrrr..",
    "..dddddddddddd..",
    "......ssss......",
    "......ssss......",
    "......ssss......",
    "......ssss......",
    ".....ssssss.....",
];
const BENITENGU_PAL: &Pal = &[('r', 0xD8322A), ('w', 0xF6F0E6), ('d', 0x9A2420), ('s', 0xF2EEE4)];
/// Fleur de saboten : une touffe rose au coeur jaune.
const CACTUS_FLOWER: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....p..p..p.....",
    "...pqp.pqpqp....",
    "..pqyqppqyqp....",
    "...pqpqpqqp.....",
    "....p.pqp.p.....",
    ".......p........",
    "......ggg.......",
    ".....ggggg......",
    "....ggggggg.....",
];
const CACTUS_FLOWER_PAL: &Pal = &[('p', 0xE86AA0), ('q', 0xF6A8C8), ('y', 0xF2D84A), ('g', 0x44894A)];

/// Kombu : de longues lanieres brunes et vertes qui ondulent, avec de petites vessies.
const KOMBU: Map = [
    "...k.....l......",
    "..kk....ll...k..",
    "..k....ll...kk..",
    "..kk...l....k...",
    "...kb..ll..bk...",
    "...k....l..kk...",
    "..kk....ll..k...",
    "..k.....l...kk..",
    "..kk...ll....k..",
    "...kb..l....bk..",
    "...k...ll...k...",
    "..kk....l...kk..",
    "..k.....ll...k..",
    "..kk.....l..kk..",
    "...k....ll..k...",
    "...kk...l...kk..",
];
const KOMBU_PAL: &Pal = &[('k', 0x5A7A2A), ('l', 0x7A6A2A), ('b', 0xA89A3A)];
/// Amamo : de fins rubans verts qui montent du fond ; le petit, le bas et le haut du grand.
const AMAMO_SHORT: Map = [
    "................",
    "................",
    "................",
    "......g.........",
    ".....g.....h....",
    ".....g....h.....",
    "..h..gg...h..g..",
    "..h...g..hh..g..",
    "...h..g..h..gg..",
    "...h..gg.h..g...",
    "...hh..g.h.gg...",
    "....h..g.hhg....",
    "....hh.gg.hg....",
    ".....h..g.gg....",
    ".....hh.gggd....",
    "......hhdgdd....",
];
const AMAMO_LOW: Map = [
    "..h....g....h...",
    "..h....g...hh...",
    "..hh...gg..h..g.",
    "...h....g..h..g.",
    "...h....g.hh.gg.",
    "...hh...g.h..g..",
    "....h..gg.h.gg..",
    "....h..g..h.g...",
    "....hh.g.hh.g...",
    ".....h.g.h.gg...",
    ".....h.gghhg....",
    ".....hh.gh.g....",
    "......h.ghgg....",
    "......hhgdgd....",
    ".......hdgdd....",
    ".......ddgd.....",
];
const AMAMO_HIGH: Map = [
    "................",
    "................",
    "........g.......",
    ".......g........",
    "...h...g........",
    "...h...g....h...",
    "...h...g...h....",
    "..hh...gg..h....",
    "..h.....g..h..g.",
    "..h.....g..h..g.",
    "..hh....g.hh..g.",
    "...h....g.h..gg.",
    "...h...gg.h..g..",
    "...hh..g..h..g..",
    "....h..g..h.gg..",
    "....h..g..h.g...",
];
const AMAMO_PAL: &Pal = &[('g', 0x3E9A4A), ('h', 0x2E7A3E), ('d', 0x1E5A2E)];
/// Les oeufs d'umigame : une coquille creme tachetee de vert ; fendue une fois, deux fois.
const UMIGAME_EGG0: Map = [
    "cwwwwwwwwwwcwwww",
    "wwwwwwcwwwwwwwww",
    "wcwwwwwwwggwcwww",
    "wwggwwwcwwwwwwww",
    "wwcwwwwwwwwwwcww",
    "wwwwwwwgcwwwwwww",
    "wwwcwwwwwwwwwwcw",
    "wwwwwwwwwcwwwwww",
    "wwwwcwwwwwwwggwc",
    "wwwwwgwwwwcwwwww",
    "wwwwwcgwwwwwwwww",
    "cwwwwwwwwwwcwwww",
    "wwwwwwcwwwwwwwww",
    "wgwwwwwwwwgwcwww",
    "wwwwwwwcwwwgwwww",
    "wwcwwwwwwwwwwcww",
];
const UMIGAME_EGG1: Map = [
    "cwwwwwwdwwwcwwww",
    "wwwwwwcdwwwwwwww",
    "wcwwwwwwdggwcwww",
    "wwggwwwcdwwwwwww",
    "wwcwwwwdwwwwwcww",
    "wwwwwwdgcwwwwwww",
    "wwwcwwdwwwwwwwcw",
    "wwwwwwwwwcwwwwww",
    "wwwwcwwwwwwwggwc",
    "wwwwwgwwwwcwwwww",
    "wwwwwcgwwwwwwwww",
    "cwwwwwwwwwwcwwww",
    "wwwwwwcwwwwwwwww",
    "wgwwwwwwwwgwcwww",
    "wwwwwwwcwwwgwwww",
    "wwcwwwwwwwwwwcww",
];
const UMIGAME_EGG2: Map = [
    "cwwwwwwdwwwcwwww",
    "wwwwwwcdwwwwwwww",
    "wcwwwwwwdggwcwww",
    "wwggwwwcdwwwwwww",
    "wwcwwwwdwwwwwcww",
    "wwwwwwdgcwwwwwww",
    "wwwcwwdwwwwwwwcw",
    "wwwwwddwwcwwwwww",
    "wwwddwwdwwwwggwc",
    "wwwwwgwwddcwwwww",
    "wwwwwcgwwwdwwwww",
    "cwwwwwwwwdwcwwww",
    "wwwwwwcwwdwwwwww",
    "wgwwwwwwwwgwcwww",
    "wwwwwwwcwwwgwwww",
    "wwcwwwwwwwwwwcww",
];
const UMIGAME_EGG_PAL: &Pal = &[('w', 0xF2EAD2), ('c', 0xE4DABA), ('g', 0x7AAA6A), ('d', 0x5A4A3A)];
/// Le frai de gama : des oeufs ronds et translucides, un point sombre au coeur, en grappes sur l'eau.
const GAMA_TAMAGO: Map = [
    "..jj.......jj...",
    ".jkkj.....jkkj..",
    ".jkoj.jj..jokj..",
    "..jj.jkkj..jj.jj",
    ".....jkoj....jkk",
    "..jj..jj..jj.jko",
    ".jkkj....jkkj.jj",
    ".jokj.jj.jkoj...",
    "..jj.jkkj.jj..jj",
    ".....jkoj....jkk",
    ".jj...jj..jj.jok",
    "jkkj.....jkkj.jj",
    "jkoj..jj.jokj...",
    ".jj..jkkj.jj..jj",
    ".....jokj....jkk",
    "......jj.....jko",
];
const GAMA_TAMAGO_PAL: &Pal = &[('j', 0xB8C8B0), ('k', 0xDCE8D4), ('o', 0x2A3028)];
/// Le bonsho : le bronze patine d'une cloche de temple, ses bandes et ses mamelons (nyu) ; son dessus, la couronne.
const BONSHO_SIDE: Map = [
    "kkkkkkkkkkkkkkkk",
    "bbbbbbbbbbbbbbbb",
    "bnbnbbgbbnbnbbgb",
    "bbbbbbbbbbbbbbbb",
    "bnbnbbbgbnbnbbbb",
    "bbbbbbbbbbbbbbbb",
    "kkkkkkkkkkkkkkkk",
    "bbgbbbbbbbbgbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbgbbbbbbbbgb",
    "bbbbbbbbbbbbbbbb",
    "kkkkkkkkkkkkkkkk",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbsbbbbbbbbb",
    "hhhhhhhhhhhhhhhh",
    "kkkkkkkkkkkkkkkk",
];
const BONSHO_TOP: Map = [
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbgbbbbbbbbbb",
    "bbbbbbbbbbbbgbbb",
    "bbbbbkkkkkkbbbbb",
    "bbbbkhhhhhhkbbbb",
    "bbbbkhkkkkhkbbbb",
    "bbgbkhkbbkhkbbbb",
    "bbbbkhkbbkhkbbbb",
    "bbbbkhkkkkhkbgbb",
    "bbbbkhhhhhhkbbbb",
    "bbbbbkkkkkkbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbgbbbbbbbbbbbbb",
    "bbbbbbbbbbbgbbbb",
    "bbbbbbbbbbbbbbbb",
];
const BONSHO_PAL: &Pal = &[('b', 0x8A6A2E), ('n', 0xB08A3E), ('g', 0x4E8A6E), ('k', 0x5A4220), ('h', 0xC49E4E), ('s', 0x6E9A7E)];
/// L'oeuf de baku : une coquille rouge brique, mouchetee de taches de jade ; ses fentes sombres.
const BAKU_EGG_SIDE0: Map = [
    "rrrrrrrrrsrrrror",
    "orrrrrrrsSsrrorr",
    "rrrsrrrrrsrrrrrr",
    "orsSsrrrrrrorrro",
    "rrrsrrrrrrrssrrr",
    "rrrrrrrorrsSsrro",
    "rrrrrrrrrrrssoor",
    "rrrrrrrorrrrrrrr",
    "orrrrrrrrrrrrrrr",
    "rrrrrrsrrrrrrrrr",
    "rrrrrsSsrrrrrror",
    "rrrrrosrrorrssrr",
    "rrssrrrrorrosSsr",
    "osSsrrrrrrrrrssr",
    "orsrrorrrrrorrrr",
    "rorrrorrrrrrrrrr",
];
const BAKU_EGG_SIDE1: Map = [
    "rrrrrrrkrsrrrror",
    "orrrrrrksSsrrorr",
    "rrrsrrrrksrrrrrr",
    "orsSsrrrkrrorrro",
    "rrrsrrrkrrrssrrr",
    "rrrrrrrkrrsSsrro",
    "rrrrrrrrkrrssoor",
    "rrrrrrrorrrrrrrr",
    "orrrrrrrrrrrrrrr",
    "rrrrrrsrrrrrrrrr",
    "rrrrrsSsrrrrrror",
    "rrrrrosrrorrssrr",
    "rrssrrrrorrosSsr",
    "osSsrrrrrrrrrssr",
    "orsrrorrrrrorrrr",
    "rorrrorrrrrrrrrr",
];
const BAKU_EGG_SIDE2: Map = [
    "rrrrrrrkrsrrrror",
    "orrrrrrksSsrrorr",
    "rrrsrrrrksrrrrrr",
    "orsSsrrrkrrorrro",
    "rrrsrrrkrrrssrrr",
    "rrrrrrrkrrsSsrro",
    "rrrrrrkrkrrssoor",
    "rrrrrkrokrrrrrrr",
    "orrrkrrrrkkrrrrr",
    "rrrrkrsrrrrkrrrr",
    "rrrkrsSsrrrrrror",
    "rrrrrosrrorrssrr",
    "rrssrrrrorrosSsr",
    "osSsrrrrrrrrrssr",
    "orsrrorrrrrorrrr",
    "rorrrorrrrrrrrrr",
];
const BAKU_EGG_TOP0: Map = [
    "rrrorrrrrrrrrror",
    "rrrrrrrrorrrrrrr",
    "rrrrrrrrrrrsrror",
    "rrrssrrrrrsSsrrr",
    "rrrsSsrrrrssrrro",
    "rrrssrrrrrrrrorr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "oorrrrrssorrrrrr",
    "oroorrrsSsrrrrrr",
    "rorrrrrrsrororrr",
    "rrrsrrrrrrrrsrrr",
    "rrsSsrrrrrrsSsro",
    "rrssroorrrrrsror",
    "rrrrrrrrrrrrrror",
    "rrrrrrrrrrorrrrr",
];
const BAKU_EGG_TOP1: Map = [
    "rrrorrrrrrrrrror",
    "rrrrrrrrorrrrrrr",
    "rrrrrrrrrrrsrror",
    "rrrssrrrrrsSsrrr",
    "rrrsSsrrrrssrrro",
    "rrrssrrrrrrrrorr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrkkrrrrrrr",
    "oorrrrrskkrrrrrr",
    "oroorrrsSsrrrrrr",
    "rorrrrrrsrororrr",
    "rrrsrrrrrrrrsrrr",
    "rrsSsrrrrrrsSsro",
    "rrssroorrrrrsror",
    "rrrrrrrrrrrrrror",
    "rrrrrrrrrrorrrrr",
];
const BAKU_EGG_TOP2: Map = [
    "rrrorrrrrrrrrror",
    "rrrrrrrrorrrrrrr",
    "rrrrrrrrrrrsrror",
    "rrrssrrrrrsSsrrr",
    "rrrsSsrrrkssrrro",
    "rrrssrrrrkrrrorr",
    "rrrrrkkrrrrrrrrr",
    "rrrrrrrkkrrrrrrr",
    "oorrrrrskkrrrrrr",
    "oroorrrsSskrrrrr",
    "rorrrrrrsrkrorrr",
    "rrrsrrrrrrrrsrrr",
    "rrsSsrrrrrrsSsro",
    "rrssroorrrrrsror",
    "rrrrrrrrrrrrrror",
    "rrrrrrrrrrorrrrr",
];
const BAKU_EGG_PAL: &Pal = &[('r', 0x9A4234), ('o', 0x7A3028), ('s', 0x3E9A84), ('S', 0x7CCCB4), ('k', 0x2A1816)];
/// Bloc de nori : des feuilles d'algue sechee, noires et vertes, liees de paille.
const NORI_SIDE: Map = [
    "aabaaaabaaaabaaa",
    "abbaaabbaaabbaab",
    "aaaabaaaabaaaaba",
    "yyyyyyyyyyyyyyyy",
    "abaaaabaaaabaaaa",
    "aabaabbaaabbaaab",
    "baaaaaaabaaaaaba",
    "aaabaaaaaaabaaaa",
    "abaaabaaabaaaaba",
    "aaaabbaaaaabbaaa",
    "baaaaaabaaaaaaab",
    "aabaaaaaabaaabaa",
    "yyyyyyyyyyyyyyyy",
    "aaabaaabaaaabaaa",
    "abbaabbaaabbaaba",
    "aaaaaaaabaaaaaaa",
];
const NORI_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "abaaaaaaaaaaaaba",
    "abaccccccccccaba",
    "abacaaaaaaaacaba",
    "abacabbbbbbacaba",
    "abacabaaaabacaba",
    "abacabaccabacaba",
    "abacabaccabacaba",
    "abacabaaaabacaba",
    "abacabbbbbbacaba",
    "abacaaaaaaaacaba",
    "abaccccccccccaba",
    "abaaaaaaaaaaaaba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];
const NORI_PAL: &Pal = &[('a', 0x1E2A1E), ('b', 0x2E4A2A), ('c', 0x3E5E34), ('y', 0xC9A56C)];

/// Botte de wara : des tiges de riz dorees, dressees, serrees par deux cordes de paille tressee rouge sombre ; aux
/// bouts, les tiges coupees.
const WARA_SIDE: Map = [
    "abacabaabcabaaba",
    "abacabaabcabaaba",
    "abaccbaabcabacba",
    "rsrsrsrsrsrsrsrs",
    "srsrsrsrsrsrsrsr",
    "abacabaabcabaaba",
    "abbcabaabcbbaaba",
    "abacabaabcabaaba",
    "abacabbabcabaaba",
    "abacabaabcabaabb",
    "abacabaabccbaaba",
    "rsrsrsrsrsrsrsrs",
    "srsrsrsrsrsrsrsr",
    "abacabaabcabaaba",
    "abacabaabcabaaba",
    "cbacabaabcabaaba",
];
const WARA_TOP: Map = [
    "rsrsrsrsrsrsrsrs",
    "sabaabacabaabaar",
    "racbaabaacbaabas",
    "sbaacbaabaacbaar",
    "rabaabacabaabaas",
    "sacbaabaacbaacbr",
    "rbaacbaabaabaaas",
    "sabaabacbaacbaar",
    "racbaabaabaabacs",
    "sbaacbaacbaabaar",
    "rabaabaabaacbaas",
    "sacbaacbaabaacbr",
    "rbaabaabacbaabas",
    "sabacbaabaabacar",
    "rcbaabaacbaabaas",
    "srsrsrsrsrsrsrsr",
];
const WARA_PAL: &Pal = &[('a', 0xD8B45A), ('b', 0xE8CC7A), ('c', 0xA88838), ('r', 0x8A3A22), ('s', 0x6A2A18)];

/// Nid de mitsubachi : une boule de fibres beiges en couches ; devant, l'entree sombre, et le miel qui coule.
const NEST_SIDE: Map = [
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
];
const NEST_FRONT: Map = [
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbckkkkkkcbbba",
    "bbcccckkkkcccccb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
    "aaabbbaaaabbbaaa",
    "abbbccbbbbccbbba",
    "bbccccccccccccbb",
    "dddddddddddddddd",
];
const NEST_TOP: Map = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbba",
    "abccccccccccccba",
    "abcddddddddddcba",
    "abcdaaaaaaaadcba",
    "abcdabbbbbbadcba",
    "abcdabccccbadcba",
    "abcdabcddcbadcba",
    "abcdabcddcbadcba",
    "abcdabccccbadcba",
    "abcdabbbbbbadcba",
    "abcdaaaaaaaadcba",
    "abcddddddddddcba",
    "abccccccccccccba",
    "abbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];
const NEST_PAL: &Pal = &[('a', 0xD8B878), ('b', 0xC8A060), ('c', 0xB8884A), ('d', 0x8A6234), ('k', 0x3A2418), ('h', 0xF2A62A)];
/// Su-bako : une ruche de bois en boites empilees (jubako), une fente d'entree.
const HIVE_SIDE: Map = [
    "kkkkkkkkkkkkkkkk",
    "abaaaabaaaaabaaa",
    "aaaabaaaaabaaaab",
    "baaaaaabaaaaaaaa",
    "kkkkkkkkkkkkkkkk",
    "aabaaaaabaaaabaa",
    "aaaaabaaaaabaaaa",
    "abaaaaaaabaaaaab",
    "kkkkkkkkkkkkkkkk",
    "aaaabaaaaaabaaaa",
    "baaaaaabaaaaaaba",
    "aaabaaaaaabaaaaa",
    "kkkkkkkkkkkkkkkk",
    "abaaaaabaaaabaaa",
    "aaaabaaaaaaaaaba",
    "kkkkkkkkkkkkkkkk",
];
const HIVE_FRONT: Map = [
    "kkkkkkkkkkkkkkkk",
    "abaaaabaaaaabaaa",
    "aaaabaaaaabaaaab",
    "baaaaaabaaaaaaaa",
    "kkkkkkkkkkkkkkkk",
    "aabaaaaabaaaabaa",
    "aaaaabaaaaabaaaa",
    "abaaaaaaabaaaaab",
    "kkkkkkkkkkkkkkkk",
    "aaaabaaaaaabaaaa",
    "baaaaaabaaaaaaba",
    "aaabaaaaaabaaaaa",
    "kkkkkkkkkkkkkkkk",
    "abaaddddddddbaaa",
    "aaaaddddddddaaba",
    "kkkkkkkkkkkkkkkk",
];
const HIVE_TOP: Map = [
    "kkkkkkkkkkkkkkkk",
    "kaaabaaaaaabaaak",
    "kaaaaaaabaaaaaak",
    "kabaaaaaaaaaabak",
    "kaaaaccccccaaaak",
    "kaaaacaaaacaaaak",
    "kaabacaaaacabaak",
    "kaaaacaaaacaaaak",
    "kaaaacaaaacaaaak",
    "kaaaacaaaacaaaak",
    "kabaaccccccaaabk",
    "kaaaaaaaaaaaaaak",
    "kaaabaaaaaabaaak",
    "kaaaaaaabaaaaaak",
    "kabaaaaaaaaaabak",
    "kkkkkkkkkkkkkkkk",
];
const HIVE_PAL: &Pal = &[('a', 0xC8955A), ('b', 0xA87440), ('c', 0x86583F), ('k', 0x5E3A22), ('d', 0x2A1A12), ('h', 0xF2A62A)];
/// Bloc de cire : des alveoles dorees.
const WAX: Map = [
    "abbbaaabbbaaabbb",
    "bccbabccbabccbab",
    "bccbabccbabccbab",
    "abbbaaabbbaaabbb",
    "aabbbaaabbbaaabb",
    "abccbabccbabccba",
    "abccbabccbabccba",
    "aabbbaaabbbaaabb",
    "abbbaaabbbaaabbb",
    "bccbabccbabccbab",
    "bccbabccbabccbab",
    "abbbaaabbbaaabbb",
    "aabbbaaabbbaaabb",
    "abccbabccbabccba",
    "abccbabccbabccba",
    "aabbbaaabbbaaabb",
];
const WAX_PAL: &Pal = &[('a', 0xB8781E), ('b', 0xE8A82A), ('c', 0xF8D060)];

/// Kama : fonte noire cerclee, deux rivets et un cercle de cuivre sous le rebord.
const KAMA_SIDE: Map = [
    "kkkkkkkkkkkkkkkk",
    "hhhhhhhhhhhhhhhh",
    "cccccccccccccccc",
    "aaaaaaaaaaaaaaaa",
    "aaraaaaaaaaaaraa",
    "aaaaaabaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "abaaaaaaaaaabaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaabaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaabaaaaaaaaaba",
    "dddddddddddddddd",
    "kddk........kddk",
    "kddk........kddk",
    "kkkk........kkkk",
];
const KAMA_PAL: &Pal = &[('k', 0x1A1820), ('h', 0x5A5E6A), ('c', 0xB8733A), ('a', 0x34343E), ('b', 0x464854), ('r', 0x7A7E8A), ('d', 0x26262E)];
/// Kama vu d'en haut : le rebord et le fond sombre.
const KAMA_TOP: Map = [
    "kkkkkkkkkkkkkkkk",
    "khhhhhhhhhhhhhhk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "kh............hk",
    "khhhhhhhhhhhhhhk",
    "kkkkkkkkkkkkkkkk",
];

// ---------------------------------------------------------------- circuits de reiseki

const WIRE_DOT: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "......wwww......",
    ".....wwwwww.....",
    ".....wwwwww.....",
    ".....wwwwww.....",
    ".....wwwwww.....",
    "......wwww......",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const WIRE_ARM: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "........wwwwwwww",
    "........wwwwwwww",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const WIRE_V: Map = [
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
    ".......ww.......",
];
/// Relais ofuda : talisman de papier sur une plaque laquee. La pointe indique la sortie (vers la droite).
const OFUDA: Map = [
    "ssssssssssssssss",
    "skkkkkkkkkkkkkks",
    "skkkkkkkkkkkkkks",
    "skkwwwwwwwwkkkks",
    "skkwwwwwwwwwkkks",
    "skkwrrwrwrwwwkks",
    "skkwwwwwwwwwwwks",
    "skkwrwrrwrwwwwws",
    "skkwwwwwwwwwwwks",
    "skkwrrwrwwwwwkks",
    "skkwwwwwwwwwkkks",
    "skkwwwwwwwwkkkks",
    "skkkkkkkkkkkkkks",
    "skggggggggkkkkks",
    "skkkkkkkkkkkkkks",
    "ssssssssssssssss",
];
const OFUDA_OFF: &Pal = &[('s', 0x565C67), ('k', 0x2A2030), ('w', 0xB8B0A0), ('r', 0x6A2A2A), ('g', 0x6A5428)];
const OFUDA_ON: &Pal = &[('s', 0x565C67), ('k', 0x2A2030), ('w', 0xFFF6E0), ('r', 0x9A5AFF), ('g', 0xE8B93A)];

/// Balance onmyo : le yin et le yang. Le temoin de droite s'allume en mode soustraction.
const ONMYO: Map = [
    "ssssssssssssssss",
    "skkkkkkkkkkkkkks",
    "skkkkwwwwwkkkkks",
    "skkkwwwwwwwkkkks",
    "skkwwwwbbwwwkkks",
    "skkwwwbbbbwwkkfs",
    "skwwwwbbbbbbkffs",
    "skwwwwwbbbbbkffs",
    "skwwwwwbbbbbkffs",
    "skwwwbbbbbbbkffs",
    "skkwwbbwwbbbkkfs",
    "skkwbbbwwbbbkkks",
    "skkkbbbbbbbkkkks",
    "skkkkbbbbbkkkkks",
    "skkkkkkkkkkkkkks",
    "ssssssssssssssss",
];

/// Sceau hanko : laque rouge.
const HANKO: Map = [
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
    "rrrrrrrrrrrrrrrr",
    "rrhrrrrdrrrrhrrr",
];
const HANKO_PAL: &Pal = &[('r', 0xB8322A), ('h', 0xE86A4A), ('d', 0x8A2A22)];

/// Cerclages de fer des mecanismes karakuri.
const BANDS: Map = [
    "................",
    "iiiiiiiiiiiiiiii",
    "iIiiiiiIiiiiiIii",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "iIiiiiiIiiiiiIii",
    "iiiiiiiiiiiiiiii",
    "................",
];
const GEAR: Map = [
    "................",
    "................",
    "................",
    ".......gg.......",
    "....gg.gg.gg....",
    "....gggggggg....",
    ".....gggggg.....",
    "...gggkkkkggg...",
    "...gggkkkkggg...",
    ".....gggggg.....",
    "....gggggggg....",
    "....gg.gg.gg....",
    ".......gg.......",
    "................",
    "................",
    "................",
];
const FRAME: Map = [
    "aaaaaaaaaaaaaaaa",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "a..............a",
    "aaaaaaaaaaaaaaaa",
];
const GLUE: Map = [
    "................",
    "................",
    "................",
    ".....wwwww......",
    "...wwwwwwwww....",
    "...wwwhhwwwww...",
    "..wwwhhwwwwwww..",
    "..wwwwwwwwwwww..",
    "..wwwwwwwwgwww..",
    "...wwwwwwwwww...",
    "...wwwgwwwwww...",
    "....wwwwwwww....",
    "......wwww......",
    "................",
    "................",
    "................",
];
const HOLE: Map = [
    "aaaaaaaaaaaaaaaa",
    "akkkkkkkkkkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkxxxxkkkkka",
    "akkkkkkkkkkkkkka",
    "aaaaaaaaaaaaaaaa",
];
const MOUTH: Map = [
    "................",
    "................",
    "................",
    "................",
    "....kkkkkkkk....",
    "...kddddddddk...",
    "...kddddddddk...",
    "...kddddddddk...",
    "...kddddddddk...",
    "...kddddddddk...",
    "....kkkkkkkk....",
    "................",
    "................",
    "................",
    "................",
    "................",
];
/// Dessus de l'artisan karakuri : la grille de 3 x 3 cases, cerclee de laiton.
const ARTISAN_GRID: Map = [
    "gggggggggggggggg",
    "gkkkkkkkkkkkkkkg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gkkkkkkkkkkkkkkg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gkkkkkkkkkkkkkkg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gk....k....k..kg",
    "gkkkkkkkkkkkkkkg",
    "gggggggggggggggg",
];
/// Bouche du lanceur karakuri : une ouverture ronde, un arc tendu en travers.
const LAUNCH: Map = [
    "................",
    "................",
    "................",
    ".....kkkkkk.....",
    "....kddddddk....",
    "...kddgddgddk...",
    "...kdddggdddk...",
    "...kdgggggddk...",
    "...kdddggdddk...",
    "...kddgddgddk...",
    "....kddddddk....",
    ".....kkkkkk.....",
    "................",
    "................",
    "................",
    "................",
];
const KARAKURI_PAL: &Pal = &[
    ('i', 0x3E3A44),
    ('I', 0x8A919C),
    ('g', 0xE8B93A),
    ('k', 0x1E1830),
    ('a', 0x5A3A28),
    ('w', 0xE6EED2),
    ('h', 0xFFFFFF),
    ('x', 0x86583F),
    ('d', 0x0E0A16),
];

/// Daruma guetteur : le visage, le flanc et le dos (ou sort le signal).
const DARUMA: Map = [
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrggrrrrrrggrrr",
    "rrwwwwwwwwwwwwrr",
    "rwwkkkwwwwkkkwwr",
    "rwkwwwkwwkwwwkwr",
    "rwkwkwkwwkwkwkwr",
    "rwkwwwkwwkwwwkwr",
    "rwwkkkwwwwkkkwwr",
    "rwwwwwwkkwwwwwwr",
    "rrwwkwwwwwwkwwrr",
    "rrwwwkkkkkkwwwrr",
    "rrrwwwwwwwwwwrrr",
    "rrrrggggggggrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
];
const DARUMA_SIDE: Map = [
    "rrrrrrrrrrrrrrrr",
    "rdrrrrrrrrrrrrdr",
    "rrrrrrrrrrrrrrrr",
    "gggggggggggggggg",
    "rrrrrrrrrrrrrrrr",
    "rrrrrgrrrrgrrrrr",
    "rrrrggrrrrggrrrr",
    "rrrgggrrrrgggrrr",
    "rrrrggrrrrggrrrr",
    "rrrrrgrrrrgrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrdrrrrrrrrrrdrr",
    "gggggggggggggggg",
    "rrrrrrrrrrrrrrrr",
    "rdrrrrrrrrrrrrdr",
    "rrrrrrrrrrrrrrrr",
];
const DARUMA_BACK: Map = [
    "rrrrrrrrrrrrrrrr",
    "rdrrrrrrrrrrrrdr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrggggggrrrrr",
    "rrrrrgkkkkgrrrrr",
    "rrrrrgkkkkgrrrrr",
    "rrrrrgkkkkgrrrrr",
    "rrrrrgkkkkgrrrrr",
    "rrrrrggggggrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrr",
    "rdrrrrrrrrrrrrdr",
    "rrrrrrrrrrrrrrrr",
];
const DARUMA_PAL: &Pal = &[('r', 0xC8382A), ('d', 0x8A2A22), ('g', 0xE8B93A), ('w', 0xF2EEE4), ('k', 0x1E1830)];
const DARUMA_LIT: &Pal = &[('r', 0xC8382A), ('d', 0x8A2A22), ('g', 0xE8B93A), ('w', 0xF2EEE4), ('k', 0xD9C8FF)];
/// Bloc de reiseki : la plaque du bloc de fer, taillee dans la pierre d'esprit.
const REISEKI_PAL: &Pal = &[('a', 0x3A2470), ('b', 0x8A5AE0), ('c', 0xD9C8FF), ('d', 0x5A3AA0), ('s', 0x4A2E8A)];

/// Cadran solaire : un soleil d'or sur fond indigo ; en mode nuit, une lune pale.
const HIDOKEI: Map = [
    "ssssssssssssssss",
    "sbbbbbbbbbbbbbbs",
    "sbbbbbbggbbbbbbs",
    "sbbgbbbggbbbgbbs",
    "sbbbgbbbbbbgbbbs",
    "sbbbbbggggbbbbbs",
    "sbbbbggggggbbbbs",
    "sggbbggggggbbggs",
    "sggbbggggggbbggs",
    "sbbbbggggggbbbbs",
    "sbbbbbggggbbbbbs",
    "sbbbgbbbbbbgbbbs",
    "sbbgbbbggbbbgbbs",
    "sbbbbbbggbbbbbbs",
    "sbbbbbbbbbbbbbbs",
    "ssssssssssssssss",
];
const HIDOKEI_DAY: &Pal = &[('s', 0x565C67), ('b', 0x2E4A7A), ('g', 0xE8B93A)];
const HIDOKEI_NIGHT: &Pal = &[('s', 0x565C67), ('b', 0x1E1830), ('g', 0xC4CDE2)];
const LEVER_LIT: &Pal = &[('r', 0xB48CFF), ('t', 0x5A3A28), ('s', 0x565C67), ('c', 0x9BA2AD), ('b', 0x858C98)];

/// Dessin retourne de gauche a droite.
fn mirrored(map: &Map) -> Vec<String> {
    map.iter().map(|row| row.chars().rev().collect()).collect()
}

/// Rail droit, le long de l'axe X : deux fers sur des traverses de bois.
const RAIL: Map = [
    "................",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "................",
];
const RAIL_POWERED: Map = [
    "................",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    ".wwvvwwvvwwvvww.",
    ".wwvvwwvvwwvvww.",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "................",
];
const RAIL_DETECTOR: Map = [
    "................",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".wwppppppppppww.",
    ".wwppppppppppww.",
    ".wwppppppppppww.",
    ".wwppppppppppww.",
    ".ww..ww..ww..ww.",
    "IIIIIIIIIIIIIIII",
    "iiiiiiiiiiiiiiii",
    ".ww..ww..ww..ww.",
    ".ww..ww..ww..ww.",
    "................",
];
const RAIL_PAL: &Pal = &[('w', 0x6B4433), ('I', 0xB6BCC6), ('i', 0x6B727E), ('v', 0x443E58), ('p', 0x86583F)];
const RAIL_GOLD_OFF: &Pal = &[('w', 0x6B4433), ('I', 0xE8B93A), ('i', 0xA87A1E), ('v', 0x443E58), ('p', 0x86583F)];
const RAIL_GOLD_ON: &Pal = &[('w', 0x6B4433), ('I', 0xFFE38A), ('i', 0xE8B93A), ('v', 0xB48CFF), ('p', 0x86583F)];
const RAIL_SEEN: &Pal = &[('w', 0x6B4433), ('I', 0xB6BCC6), ('i', 0x6B727E), ('v', 0x443E58), ('p', 0xC8382A)];

/// Corde shimenawa : paille tressee et bandelettes de papier (shide).
const ROPE: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "yYyyYyyYyyYyyYyy",
    "yyYyyYyyYyyYyyYy",
    "..ww......ww....",
    "...ww......ww...",
    "..ww......ww....",
    "................",
    "................",
    "................",
    "................",
];
const ROPE_PAL: &Pal = &[('y', 0xC9A56C), ('Y', 0x9C7A4A), ('w', 0xF2EEE4)];

/// Tambour taiko : corps laque, clous et cordage en zigzag.
const TAIKO: Map = [
    "kkkkkkkkkkkkkkkk",
    "wwwwwwwwwwwwwwww",
    "gkgkgkgkgkgkgkgk",
    "rrrrrrrrrrrrrrrr",
    "yrrrrrryyrrrrrry",
    "ryrrrryrryrrrryr",
    "rryrryrrrryrryrr",
    "rrryyrrrrrryyrrr",
    "rrryyrrrrrryyrrr",
    "rryrryrrrryrryrr",
    "ryrrrryrryrrrryr",
    "yrrrrrryyrrrrrry",
    "rrrrrrrrrrrrrrrr",
    "gkgkgkgkgkgkgkgk",
    "wwwwwwwwwwwwwwww",
    "kkkkkkkkkkkkkkkk",
];
const TAIKO_PAL: &Pal = &[('k', 0x1E1830), ('w', 0xF2EAD8), ('g', 0xE8B93A), ('r', 0x8A2A22), ('y', 0xE2B84A)];

const CART_ICON: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".kkkkkkkkkkkkkk.",
    ".kxXxxxxxxxxxdk.",
    ".kxxxxxxxxxxxdk.",
    ".kxxxxxxxxxxxdk.",
    "..kxxxxxxxxxdk..",
    "..kkkkkkkkkkkk..",
    "...kik....kik...",
    "...kkk....kkk...",
    "................",
    "................",
    "................",
];

/// Dessin calcule au pixel pres, a partir d'une fonction (x, y) -> couleur (0 = transparent).
fn drawn(wrap: bool, f: impl Fn(f32, f32) -> u32) -> Canvas {
    let mut px = vec![0u32; N * N];
    for y in 0..N {
        for x in 0..N {
            px[y * N + x] = f(x as f32 + 0.5, y as f32 + 0.5);
        }
    }
    Canvas { px, wrap, locked: Vec::new() }
}

/// Le daiza du Chika-jingū (E7a) : un socle de pierre de jade pale, ceint d'un filet d'or et d'une bande vermillon ;
/// dessus, une coupe de laque noire bordee d'or, vide ou portant l'Œil de Ryūjin (une bille d'ambre, pupille fendue) ;
/// dessous, la pierre nue. Puis l'icone de l'oeil.
/// L'ardoise scellee de la Cite de Kurayami (E7c) : une ardoise presque noire, cerclee d'un cadre de fer sombre ; sur
/// le dessus, un sceau carre grave dont les traits luisent d'un bleu de sasayaki ; sur le flanc, des blocs epais lies
/// par une bande de fer a rivets.
fn fuin_tiles(img: &mut Img) {
    let slate = |x: f32, y: f32, s: i32| {
        let g = (hash(x as i32 / 2, y as i32 / 2, s, 811) & 15) as f32;
        tone(0x2C2F36, 0.85 + g * 0.02)
    };
    let frame = |x: f32, y: f32| x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0;
    drawn(true, move |x, y| {
        let (dx, dy) = ((x - 16.0).abs(), (y - 16.0).abs());
        let ring = dx.max(dy);
        0xFF00_0000
            | if frame(x, y) {
                0x18191E
            } else if (8.5..10.0).contains(&ring) || (ring < 4.5 && (dx < 1.0 || dy < 1.0)) {
                0x3FB8C8
            } else if (7.5..11.0).contains(&ring) {
                0x15171C
            } else {
                slate(x, y, 0)
            }
    })
    .blit(img, t::FUIN, 255);
    drawn(true, move |x, y| {
        let band = (14.0..18.0).contains(&y);
        let rivet = band && ((x - 6.0).abs() < 1.2 || (x - 26.0).abs() < 1.2) && (y - 16.0).abs() < 1.2;
        let joint = (x as i32 % 16 == 0 && !band) || y as i32 == 7 || y as i32 == 24;
        0xFF00_0000
            | if rivet {
                0x8A8F98
            } else if band || frame(x, y) {
                0x18191E
            } else if joint {
                0x1E2026
            } else {
                slate(x, y, 1)
            }
    })
    .blit(img, t::FUIN + 1, 255);
}

/// Le dōjō des épreuves (E7d). L'autel des épreuves : une cage de bronze sombre a croisillons, une bande de papier
/// ofuda, et dedans une flamme : braise en attente, flamme orangee en eveil, flamme violette maudit, rien endormi ;
/// dessus, le treillis et son sceau. Le coffre scellé : une malle de laque rouge cerclee de laiton (noire et violette,
/// maudite), sa serrure, eteinte ou qui luit. Le cœur de fer : du fer noir a rivets. Puis les deux clés.
fn shiren_tiles(img: &mut Img) {
    let bronze = |x: f32, y: f32, s: i32| tone(0x5A4A36, 0.85 + (hash(x as i32, y as i32, s, 911) & 7) as f32 * 0.03);
    let lattice = |x: f32, y: f32| x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 || (x as i32 % 10 < 2) || (y as i32 % 10 < 2);
    for (k, flame) in [(0u16, Some((0x8A3A18u32, 0.45f32))), (1, Some((0xF09030, 1.0))), (2, Some((0x8A5AE8, 1.0))), (3, None)] {
        drawn(true, move |x, y| {
            let paper = (13.0..19.0).contains(&x) && (3.0..11.0).contains(&y);
            let fire = flame.and_then(|(c, a)| {
                let d = ((x - 16.0) / (5.0 * a + 2.0)).powi(2) + ((y - 21.0) / (7.0 * a + 2.0)).powi(2);
                (d < 1.0).then(|| if d < 0.3 { tone(c, 1.35) } else { c })
            });
            0xFF00_0000
                | if paper {
                    if (x - 16.0).abs() < 1.0 && (5.0..9.0).contains(&y) { 0xB82A22 } else { 0xEDE2C8 }
                } else if lattice(x, y) {
                    bronze(x, y, 0)
                } else if let Some(c) = fire {
                    c
                } else {
                    0x16120E
                }
        })
        .blit(img, t::SHIREN + k, 255);
    }
    drawn(true, move |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        0xFF00_0000 | if (5.0..6.5).contains(&r) { 0xC8A040 } else if lattice(x, y) { bronze(x, y, 1) } else { 0x16120E }
    })
    .blit(img, t::SHIREN + 4, 255);
    let lacquer = |x: f32, y: f32, om: bool| {
        let base = if om { 0x24182E } else { 0x8E2420 };
        tone(base, 0.9 + (hash(x as i32 / 3, y as i32 / 3, 7, 913) & 7) as f32 * 0.025)
    };
    let brass = |om: bool| if om { 0x8A6AC8 } else { 0xD4A838 };
    // Les faces : fermee, ouverte, maudite fermee, maudite ouverte.
    for k in 0..4u16 {
        let (om, lit) = (k >= 2, k % 2 == 1);
        drawn(true, move |x, y| {
            let band = x < 2.0 || x > 30.0 || y < 2.0 || y > 30.0 || (14.5..17.5).contains(&y);
            let lock = (12.0..20.0).contains(&x) && (11.0..21.0).contains(&y);
            let hole = (15.0..17.0).contains(&x) && (14.0..19.0).contains(&y);
            0xFF00_0000
                | if hole {
                    if lit { if om { 0xC89AFF } else { 0xFFD870 } } else { 0x120C0A }
                } else if lock {
                    tone(brass(om), 1.1)
                } else if band {
                    brass(om)
                } else {
                    lacquer(x, y, om)
                }
        })
        .blit(img, t::HOKO + k, 255);
    }
    for (k, om) in [(4u16, false), (5, true)] {
        drawn(true, move |x, y| {
            let band = x < 2.0 || x > 30.0 || y < 2.0 || y > 30.0 || (14.5..17.5).contains(&y);
            0xFF00_0000 | if band { brass(om) } else { lacquer(x, y, om) }
        })
        .blit(img, t::HOKO + k, 255);
    }
    drawn(true, move |x, y| {
        let band = x < 2.0 || x > 30.0 || y < 2.0 || y > 30.0 || (14.5..17.5).contains(&x);
        0xFF00_0000 | if band { brass(false) } else { lacquer(x, y, false) }
    })
    .blit(img, t::HOKO + 6, 255);
    drawn(true, move |x, y| {
        let rivet = ((x - 6.0).abs() < 1.5 || (x - 26.0).abs() < 1.5) && ((y - 6.0).abs() < 1.5 || (y - 26.0).abs() < 1.5);
        let g = (hash(x as i32 / 2, y as i32 / 2, 3, 917) & 7) as f32;
        0xFF00_0000 | if rivet { 0x9A9EA6 } else if x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 { 0x18191C } else { tone(0x34363C, 0.85 + g * 0.03) }
    })
    .blit(img, t::KAKU, 255);
    // Les clés : l'anneau, la tige, les dents, le gland.
    for (k, metal, teeth, tassel) in [(0u16, 0xC89A3Cu32, 0xC89A3Cu32, 0xC8302Au32), (1, 0x2A2432, 0xD4A838, 0x7A3AA0)] {
        drawn(false, move |x, y| {
            let r = (x - 16.0).hypot(y - 8.0);
            let c = if (3.0..5.5).contains(&r) {
                Some(metal)
            } else if (14.5..17.5).contains(&x) && (12.0..28.0).contains(&y) {
                Some(metal)
            } else if (17.5..22.0).contains(&x) && ((22.0..24.0).contains(&y) || (26.0..28.0).contains(&y)) {
                Some(teeth)
            } else if (14.0..18.0).contains(&x) && y < 3.0 {
                Some(tassel)
            } else {
                None
            };
            c.map_or(0, |c| 0xFF00_0000 | c)
        })
        .blit(img, t::KAGI_ICON + k, 255);
    }
}

fn daiza_tiles(img: &mut Img) {
    let jade = |x: f32, y: f32, s: i32| {
        let g = (hash(x as i32, y as i32, s, 733) & 15) as f32;
        tone(0xB9CDB4, 0.9 + g * 0.012)
    };
    let eye = |x: f32, y: f32, cx: f32, cy: f32, r: f32| -> Option<u32> {
        let d = (x - cx).hypot(y - cy);
        if d > r {
            return None;
        }
        // La pupille fendue, le reflet, l'ambre plus sombre au bord.
        Some(if (x - cx).abs() < r * 0.16 && (y - cy).abs() < r * 0.7 {
            0x2A1A10
        } else if (x - cx + r * 0.4).hypot(y - cy + r * 0.4) < r * 0.18 {
            0xFFF4D0
        } else if d > r * 0.8 {
            0xB06A18
        } else {
            0xECA828
        })
    };
    // Le flanc.
    drawn(true, move |x, y| {
        0xFF00_0000
            | if (3.0..4.5).contains(&y) || (27.5..29.0).contains(&y) {
                0xD4A838
            } else if (5.5..8.0).contains(&y) {
                0xB83A2E
            } else if x < 1.5 || x > 30.5 {
                tone(jade(x, y, 0), 0.8)
            } else {
                jade(x, y, 0)
            }
    })
    .blit(img, t::DAIZA, 255);
    // Le dessus, vide puis garni.
    for k in 0..2u16 {
        drawn(true, move |x, y| {
            let r = (x - 16.0).hypot(y - 16.0);
            let c = if k == 1 && r < 7.5 {
                eye(x, y, 16.0, 16.0, 7.5).unwrap_or(0x1C1418)
            } else if r < 8.5 {
                0x1C1418
            } else if r < 10.0 {
                0xD4A838
            } else if x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 {
                tone(jade(x, y, 1), 0.85)
            } else {
                jade(x, y, 1)
            };
            0xFF00_0000 | c
        })
        .blit(img, t::DAIZA + 1 + k, 255);
    }
    drawn(true, move |x, y| 0xFF00_0000 | tone(jade(x, y, 2), 0.8)).blit(img, t::DAIZA + 3, 255);
    // L'icone : l'oeil seul, cerne d'encre.
    drawn(false, move |x, y| match eye(x, y, 16.0, 16.0, 11.0) {
        Some(c) => 0xFF00_0000 | c,
        None if (x - 16.0).hypot(y - 16.0) < 12.5 => 0xFF1E_1C28,
        None => 0,
    })
    .blit(img, t::RYUJIN_ME_ICON, 255);
}

/// Eau : des rides claires et des creux sombres qui ondulent d'un bord a l'autre de la tuile.
/// Tout est fait de sinus dont la periode divise la tuile : le dessin se prolonge sans couture dans
/// les blocs voisins, et aucune tache isolee ne trahit la grille des blocs.
fn water() -> Canvas {
    use std::f32::consts::TAU;
    let [deep, base, light, glint] = ['a', 'b', 'c', 'd'].map(|ch| color(WATER_PAL, ch));
    drawn(true, move |x, y| {
        let (u, v) = (x / N as f32, y / N as f32);
        // Trois rides par tuile, dont la ligne serpente ; une seconde famille, plus lache, les croise.
        let ride = (TAU * (3.0 * v + 0.16 * (TAU * (u + 0.2)).sin() + 0.07 * (TAU * (2.0 * u + v)).sin())).sin();
        let houle = (TAU * (2.0 * v - u + 0.12 * (TAU * 2.0 * u).sin())).sin();
        // Les cretes ne brillent que par endroits, les creux ne s'assombrissent qu'ailleurs.
        let eclat = (TAU * (2.0 * u + v) + 1.3 * (TAU * v).sin()).sin();
        if ride > 0.93 && eclat > 0.35 {
            glint
        } else if ride > 0.8 && eclat > -0.15 {
            light
        } else if houle < -0.9 && eclat < 0.1 {
            deep
        } else {
            base
        }
    })
}

/// Virage de rail qui relie le bord droit au bord du bas : deux arcs autour du coin.
fn rail_curve() -> Canvas {
    drawn(false, |x, y| {
        let (dx, dy) = (32.0 - x, 32.0 - y);
        let r = dx.hypot(dy);
        if (r - 24.0).abs() < 1.0 || (r - 8.0).abs() < 1.0 {
            0xFFB6_BCC6
        } else if (r - 26.0).abs() < 1.0 || (r - 10.0).abs() < 1.0 {
            0xFF6B_727E
        } else if (4.0..30.0).contains(&r) && ((dy.atan2(dx) / std::f32::consts::FRAC_PI_2 * 4.0 + 0.25).fract() < 0.5) {
            // Traverses en eventail.
            0xFF6B_4433
        } else {
            0
        }
    })
}

/// Cible de kyudo : anneaux noirs et blancs, mouche rouge, sur un paillasson.
fn target_face() -> Canvas {
    drawn(true, |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        if r > 15.0 {
            0xFFC9_A56C
        } else if r < 2.5 {
            0xFFC8_382A
        } else if ((r - 2.5) / 3.2) as u32 % 2 == 0 {
            0xFFF2_EEE4
        } else {
            0xFF1E_1830
        }
    })
}

/// Peau du tambour, cerclee de laque et de clous.
fn drum_skin() -> Canvas {
    drawn(true, |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        if r > 15.5 {
            0xFF1E_1830
        } else if r > 13.0 {
            if (((y - 16.0).atan2(x - 16.0) / std::f32::consts::TAU * 16.0).rem_euclid(1.0)) < 0.35 { 0xFFE8_B93A } else { 0xFF8A_2A22 }
        } else if r > 11.0 || ((x * 0.9 + y * 0.4) as u32 % 7 == 0 && r < 9.0) {
            0xFFDD_D2B8
        } else {
            0xFFF2_EAD8
        }
    })
}

// ---------------------------------------------------------------- ferme et cuisine

const SOY_PLANT: Map = [
    "................",
    "......g..g......",
    ".....ggg.gg.....",
    "..g..ggy.gg..g..",
    ".ggg..gg.g..ggg.",
    ".gyg..ggg...gyg.",
    "..gg...g...gg...",
    "...gg..g..gg....",
    "....gg.g.gg.....",
    "..g..ggggg..g...",
    ".gyg..ggg..gyg..",
    "..gg...g...gg...",
    "...gg..g..gg....",
    "....gg.g.gg.....",
    ".....ggggg......",
    ".......g........",
];
const SOY_GREEN: &Pal = &[('g', 0x5E9A3E), ('y', 0x7AB84A)];
const SOY_RIPE: &Pal = &[('g', 0x8A9A3E), ('y', 0xE2D9B0)];

/// Theier : 'l' marque les jeunes pousses, claires quand elles sont bonnes a cueillir.
const TEA_BUSH: Map = [
    "................",
    "................",
    "................",
    "................",
    ".....gggggg.....",
    "...gglgggglgg...",
    "..ggggglgggggg..",
    "..glggggggglgg..",
    ".gggggdggggggdg.",
    ".ggdgggggdggggg.",
    ".gggggggggggdgg.",
    ".gdggggdggggggg.",
    "..ggggggggdggg..",
    "..gggdggggggg...",
    "....ggg.tt.gg...",
    ".......tt.......",
];
const TEA_PLAIN: &Pal = &[('g', 0x2F6B3A), ('l', 0x2F6B3A), ('d', 0x1F4A2A), ('t', 0x5A3A28)];
const TEA_READY: &Pal = &[('g', 0x2F6B3A), ('l', 0xB8E06A), ('d', 0x1F4A2A), ('t', 0x5A3A28)];

const VINE: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......g........",
    "......gg..g.....",
    "..g...g..gg.....",
    "..gg..g.gg......",
    "...gg.ggg..gg...",
    "....ggggggggg...",
    "..gggggggg......",
    ".....gggg.......",
];
const KABOCHA_SIDE: Map = [
    "dddddddddddddddd",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGygdggGggdygG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dgyGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dggGggdggGggdggG",
    "dddddddddddddddd",
];
const KABOCHA_PAL: &Pal = &[('d', 0x1F4A2A), ('g', 0x2F6B3A), ('G', 0x4A8A4A), ('y', 0xC9A56C)];

const BAMBOO_STALK: Map = [
    ".......bB.ll....",
    ".......bBll.....",
    ".......nn.......",
    ".......bB.......",
    "....ll.bB.......",
    ".....llbB.......",
    ".......nn.......",
    ".......bB.......",
    ".......bB..ll...",
    ".......bBll.....",
    ".......nn.......",
    ".......bB.......",
    "...ll..bB.......",
    "....lllbB.......",
    ".......nn.......",
    ".......bB.......",
];
const BAMBOO_PAL: &Pal = &[('b', 0x6FAE4A), ('B', 0x9AD06A), ('n', 0x3E6A2A), ('l', 0x4A8A3A)];

// Objets de cuisine. 'c' est le contenu d'un bol.
const BOWL: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..kkkkkkkkkkkk..",
    ".kcccccccccccck.",
    ".kxxxxxxxxxxxdk.",
    "..kxXxxxxxxxdk..",
    "..kxxxxxxxxxdk..",
    "...kxxxxxxxdk...",
    "....kkkkkkkk....",
    ".....kddddk.....",
    ".....kkkkkk.....",
    "................",
    "................",
];
const FISH: Map = [
    "................",
    "................",
    "................",
    "................",
    ".....kkkkk......",
    "...kkxxxxxkk..kk",
    "..kxXXxxxxxxkkxk",
    ".kxkxxxxxxxxxxxk",
    ".kxxxxxxxxxxxxdk",
    "..kxxxxxddddkkdk",
    "...kkdddddkk..kk",
    ".....kkkkk......",
    "................",
    "................",
    "................",
    "................",
];
const NIGIRI: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "...kkkkkkkkkk...",
    "..kxXxxxxxxdk...",
    "..kxxxxxxxxxdk..",
    ".kkkkkkkkkkkkkk.",
    ".kwwwwwwwwwwwwk.",
    ".kwwwwwwwwwwwwk.",
    "..kkkkkkkkkkkk..",
    "................",
    "................",
    "................",
    "................",
];
const LEAF: Map = [
    "................",
    "................",
    "..........kk....",
    "........kkggk...",
    ".......kgggGk...",
    "......kggGggk...",
    ".....kggGgggk...",
    "....kggGgggk....",
    "....kgGgggk.....",
    "...kgGgggk......",
    "...kGgggk.......",
    "..kkgkkk........",
    "..kk............",
    "................",
    "................",
    "................",
];
const LEAF_PAL: &Pal = &[('k', 0x1E1830), ('g', 0x5EA83E), ('G', 0xB8E06A)];
const POD: Map = [
    "................",
    "................",
    "................",
    "................",
    "..........kkk...",
    "........kkxxk...",
    "......kkxXxxk...",
    "....kkxXxxxdk...",
    "...kxXxxxxdk....",
    "..kxXxxxddkk....",
    "..kxxxddkk......",
    "...kkkkk........",
    "................",
    "................",
    "................",
    "................",
];
const WEDGE: Map = [
    "................",
    "................",
    "................",
    "................",
    "..kk........kk..",
    "..kdk......kdk..",
    "..kdxk....kxdk..",
    "...kdxkkkkxdk...",
    "...kdxxxxxxdk...",
    "....kdxXXxdk....",
    ".....kddddk.....",
    "......kkkk......",
    "................",
    "................",
    "................",
    "................",
];
const BENTO_BOX: Map = [
    "................",
    "................",
    "................",
    ".kkkkkkkkkkkkkk.",
    ".kwwwwwwkyyyyyk.",
    ".kwwnwwwkyyyyyk.",
    ".kwwwwnwkkkkkkk.",
    ".kwwwwwwkgggggk.",
    ".kkkkkkkkgggggk.",
    ".kxxxxxxkgggggk.",
    ".kxxdxxxkgggggk.",
    ".kkkkkkkkkkkkkk.",
    "................",
    "................",
    "................",
    "................",
];
const SCISSORS: Map = [
    "................",
    "................",
    "...kk......kk...",
    "..kiik....kiik..",
    "..kiiik..kiiik..",
    "...kiiikkiiik...",
    "....kiiiiiik....",
    ".....kiiiik.....",
    "....kkikkikk....",
    "...ksk.kk.ksk...",
    "..ksk......ksk..",
    "..kk........kk..",
    "................",
    "................",
    "................",
    "................",
];
const ROD: Map = [
    "..............kk",
    ".............ksk",
    "............kskw",
    "...........ksk.w",
    "..........ksk..w",
    ".........ksk...w",
    "........ksk....w",
    ".......ksk.....w",
    "......ksk......w",
    ".....ksk.......w",
    "....ksk.......kw",
    "...ksk........kk",
    "..ksk...........",
    ".ksk............",
    "ksk.............",
    "kk..............",
];

/// Dessus du kabocha : cotes rayonnantes autour du pedoncule.
fn kabocha_top() -> Canvas {
    drawn(true, |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let r = dx.hypot(dy);
        if r < 3.0 {
            0xFF86_583F
        } else if (dy.atan2(dx) / std::f32::consts::TAU * 8.0).rem_euclid(1.0) < 0.22 || r > 15.0 {
            0xFF1F_4A2A
        } else if r < 9.0 {
            0xFF4A_8A4A
        } else {
            0xFF2F_6B3A
        }
    })
}

/// Dessus du foyer irori : cadre de bois, lit de cendres, braises au centre quand il cuit.
fn irori_top(lit: bool) -> Canvas {
    irori_fire(lit, [0xFFFF_D95A, 0xFFF0_8A24, 0xFFB8_320E])
}

/// Le dessus du foyer, sa flamme de trois couleurs (claire, vive, sombre) : orange, ou bleue pour celui d'onibi.
fn irori_fire(lit: bool, fire: [u32; 3]) -> Canvas {
    drawn(true, move |x, y| {
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        let r = (x - 16.0).hypot(y - 16.0);
        let speck = hash(x as i32, y as i32, 0, 77) % 9;
        if edge < 2.0 {
            0xFF3E_2A20
        } else if edge < 5.0 {
            0xFF86_583F
        } else if lit && r < 4.0 {
            if speck < 4 { fire[0] } else { fire[1] }
        } else if r < 7.0 {
            match (lit, speck) {
                (true, 0..=2) => fire[1],
                (true, 3..=5) => fire[2],
                _ => 0xFF2E_2A30,
            }
        } else if speck == 0 {
            0xFF8E_96A4
        } else {
            0xFFB8_BEC8
        }
    })
}

// ---------------------------------------------------------------- armes

/// Arc long : poignee de cuir rouge, corde a droite.
const YUMI: Map = [
    "..........kk....",
    ".........kssk...",
    "........kssk.w..",
    ".......kssk..w..",
    "......kssk...w..",
    ".....kssk....w..",
    "....krrk.....w..",
    "....krrk.....w..",
    ".....kssk....w..",
    "......kssk...w..",
    ".......kssk..w..",
    "........kssk.w..",
    ".........ksskw..",
    "..........kssk..",
    "...........kk...",
    "................",
];
const YARI: Map = [
    ".............kkk",
    "............khlk",
    "...........khllk",
    "..........khlhkk",
    ".........kshhk..",
    "........kssk....",
    ".......kssk.....",
    "......kssk......",
    ".....kssk.......",
    "....kssk........",
    "...kssk.........",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "kkk.............",
    "................",
];
const NAGINATA: Map = [
    "............kkk.",
    "...........khlk.",
    "..........khllk.",
    "..........khlk..",
    ".........khlk...",
    ".........kgk....",
    "........kssk....",
    ".......kssk.....",
    "......kssk......",
    ".....kssk.......",
    "....kssk........",
    "...kssk.........",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "kkk.............",
];
const TANTO: Map = [
    "................",
    "................",
    "................",
    "................",
    "..........kk....",
    ".........khlk...",
    "........khlk....",
    ".......khlk.....",
    "......khlk......",
    "....kkgkk.......",
    "....ksk.........",
    "...ksk..........",
    "...kk...........",
    "................",
    "................",
    "................",
];
const TETSUBO: Map = [
    "..........kkkk..",
    ".........khlhhk.",
    "........khghhghk",
    "........khhhhhhk",
    ".......khghhghk.",
    ".......khhhhhk..",
    "......khghhk....",
    "......khhhk.....",
    ".....kkhkk......",
    "....kssk........",
    "...kssk.........",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "kkk.............",
    "................",
];
const KUNAI: Map = [
    "................",
    "................",
    "................",
    "...........kk...",
    "..........khlk..",
    ".........khlk...",
    "........khlk....",
    ".......khhk.....",
    "......kkhk......",
    ".....kskk.......",
    "....ksk.........",
    "..kkkk..........",
    ".kk.kk..........",
    ".kkkk...........",
    "................",
    "................",
];
/// Bouclier tate : planches cerclees de fer, frappe d'un disque rouge.
const TATE: Map = [
    "................",
    "..kkkkkkkkkkkk..",
    "..kssssssssssk..",
    "..khhhhhhhhhhk..",
    "..kssssrrssssk..",
    "..kssrrrrrrssk..",
    "..kssrrrrrrssk..",
    "..ksrrrrrrrrsk..",
    "..ksrrrrrrrrsk..",
    "..kssrrrrrrssk..",
    "..kssrrrrrrssk..",
    "..kssssrrssssk..",
    "..khhhhhhhhhhk..",
    "..kssssssssssk..",
    "..kkkkkkkkkkkk..",
    "................",
];

// ---------------------------------------------------------------- grottes et biomes

/// Stalactite : large a la racine, effilee vers la pointe. Retournee, c'est une stalagmite.
const DRIP: Map = [
    "..aaabbbbbbaaa..",
    "...aabbcbbbaa...",
    "...aabbcbbba....",
    "....abbcbbba....",
    "....abbcbba.....",
    ".....abcbba.....",
    ".....abcbba.....",
    ".....abcba......",
    "......acba......",
    "......acba......",
    "......aca.......",
    "......aca.......",
    ".......ca.......",
    ".......ca.......",
    ".......c........",
    "................",
];
const DRIP_PAL: &Pal = &[('a', 0x6E5E50), ('b', 0x9A8670), ('c', 0xC4B098)];

/// Inscription de la stele maudite.
const CURSE: Map = [
    "................",
    "................",
    "....rrrrrrrr....",
    ".......rr.......",
    "..rrrrrrrrrrrr..",
    ".......rr.......",
    "....rr.rr.rr....",
    "...rr..rr..rr...",
    ".......rr.......",
    "....rrrrrrrr....",
    "....r..rr..r....",
    "....rrrrrrrr....",
    "....r..rr..r....",
    "....rrrrrrrr....",
    "................",
    "................",
];
const CURSE_PAL: &Pal = &[('r', 0xC8382A)];
const CEDAR_LEAF_PAL: &Pal = &[('a', 0x16382A), ('b', 0x1F4A34), ('c', 0x2E6442), ('p', 0x1F4A34), ('q', 0x2E6442)];
const MAPLE_LEAF_PAL: &Pal = &[('a', 0x8A2A1E), ('b', 0xB8382A), ('c', 0xD9562E), ('p', 0xF0A030), ('q', 0xFFD070)];
const MOSS_PAL: &Pal = &[('a', 0x3A5E2A), ('b', 0x4A7434), ('c', 0x5E8A40), ('d', 0x74A04E)];
const SLATE_PAL: &Pal = &[('a', 0x2A2C36), ('b', 0x3A3D4A), ('c', 0x4C505E), ('d', 0x1E2028), ('m', 0x3A3D4A)];
const BASALT_PAL: &Pal = &[('a', 0x34303A), ('b', 0x46414C), ('c', 0x5A5560), ('d', 0x26222C), ('m', 0x46414C)];

/// Cristal de roche : facettes claires qui accrochent la lumiere.
fn crystal() -> Canvas {
    drawn(true, |x, y| {
        let (u, v) = ((x + y * 0.5) / 8.0, (y - x * 0.5 + 32.0) / 8.0);
        let (fu, fv) = (u.fract(), v.fract());
        let cell = hash(u as i32, v as i32, 0, 61) % 3;
        if fu < 0.13 || fv < 0.13 {
            0xFF8A_6AD8
        } else if fu + fv < 0.75 {
            [0xFFF4_ECFF, 0xFFE0_D2FF, 0xFFFF_FFFF][cell as usize]
        } else {
            [0xFFC8_B4F8, 0xFFB4_9CF0, 0xFFD9_C8FF][cell as usize]
        }
    })
}

/// Toile : rayons et cercles de fil.
fn cobweb() -> Canvas {
    drawn(false, |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let r = dx.hypot(dy);
        let spoke = (dy.atan2(dx) / std::f32::consts::TAU * 8.0).rem_euclid(1.0);
        if r < 16.5 && (spoke < 0.09 || spoke > 0.91 || ((r / 5.0).fract() < 0.2 && r > 3.0)) {
            0xFFE6_E6EE
        } else {
            0
        }
    })
}

/// Lotus : feuille ronde fendue, fleur rose au centre.
fn lotus() -> Canvas {
    drawn(false, |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let r = dx.hypot(dy);
        let notch = dx > 0.0 && dy.abs() < dx * 0.22;
        if r < 3.0 {
            0xFFFF_E38A
        } else if r < 6.5 && ((dy.atan2(dx) / std::f32::consts::TAU * 7.0).rem_euclid(1.0) < 0.72) {
            if r < 5.0 { 0xFFFB_D9E3 } else { 0xFFF4_B6C8 }
        } else if r < 13.5 && !notch {
            if r > 12.0 { 0xFF2F_6B3A } else if (dx * 0.7 + dy) as i32 % 5 == 0 { 0xFF5E_9A3E } else { 0xFF4A_8A3A }
        } else {
            0
        }
    })
}

// ---------------------------------------------------------------- Yomi et Takamagahara

/// Onibi : flamme bleue des morts.
const FLAME: Map = [
    "................",
    "................",
    "................",
    ".......b........",
    "......bb........",
    "......bcb.......",
    ".....bbcb..b....",
    ".....bccbb.b....",
    "....bbcwcbbb....",
    "....bcwwccb.....",
    "....bcwwwcb.....",
    "....bbcwwcb.....",
    ".....bccccb.....",
    ".....bbccbb.....",
    "......bbbb......",
    "................",
];
const ONIBI_PAL: &Pal = &[('b', 0x2E6AD8), ('c', 0x6FC8FF), ('w', 0xE4F6FF)];
/// Le feu : des langues de flamme qui emplissent la case.
const FIRE: Map = [
    "................",
    "..b........b....",
    "..b...b....bb...",
    ".bb...bb...bcb..",
    ".bcb..bcb.bbcb..",
    ".bcb.bbcb.bccb..",
    "bbccbbccbbbccbb.",
    "bcccbcccbbccccb.",
    "bccwccccbcccwcbb",
    "bccwwcccccccwwcb",
    "bcwwwccwccccwwcb",
    "bcwwwwcwwcccwwwb",
    "bcwwwwwwwcwwwwwb",
    "bcwwwwwwwwwwwwcb",
    "bbcwwwwwwwwwwcbb",
    ".bbccccccccccbb.",
];
const FIRE_PAL: &Pal = &[('b', 0xD8461A), ('c', 0xF59A2A), ('w', 0xFFE27A)];

/// Robe de plumes celeste.
const ROBE: Map = [
    "................",
    "....kk....kk....",
    "...kwwkkkkwwk...",
    "..kwwwwwwwwwwk..",
    ".kwwXwwwwwwXwwk.",
    ".kwkkwwwwwwkkwk.",
    ".kk.kwwXXwwk.kk.",
    "....kwwwwwwk....",
    "....kwXwwXwk....",
    "....kwwwwwwk....",
    "...kwwwXXwwwk...",
    "...kwXwwwwXwk...",
    "..kwwwwwwwwwwk..",
    "..kwXwwXXwwXwk..",
    "..kkkkkkkkkkkk..",
    "................",
];
const ROBE_PAL: &Pal = &[('k', 0x1E1830), ('w', 0xF2EEE4), ('X', 0xF4B6C8)];
const CRIMSON_PAL: &Pal = &[('a', 0x6A1420), ('b', 0x8E1E2A), ('c', 0xB42E34), ('d', 0xD9483E)];
const SOUL_PAL: &Pal = &[('a', 0x3A2E26), ('b', 0x4E3E32), ('c', 0x62503F)];
const BONE_PAL: &Pal = &[('a', 0x9A9078), ('b', 0xDCD4BC), ('c', 0xF2EEDC), ('d', 0xB8AE94), ('s', 0x8A8068)];
const WISTERIA_PAL: &Pal = &[('a', 0x5A3A8A), ('b', 0x7A52B4), ('c', 0x9C74D8), ('p', 0xD9C8FF), ('q', 0xF2E8FF)];
const IRON_SAND_PAL: &Pal = &[('o', 0x2A2E3A), ('h', 0x8FA3D8), ('k', 0x14161E)];

/// Voile de torii : remous violets.
fn veil() -> Canvas {
    drawn(true, |x, y| {
        let swirl = ((x * 0.4).sin() * 3.0 + y * 0.5 + (y * 0.25).cos() * 4.0).rem_euclid(8.0);
        let spark = hash(x as i32, y as i32, 0, 83) % 23 == 0;
        if spark {
            0xFFF2_E8FF
        } else if swirl < 2.5 {
            0xFFB4_8CFF
        } else if swirl < 5.0 {
            0xFF7A_3AD0
        } else {
            0xFF4A_1E8A
        }
    })
}

/// Porte celeste : nuit etoilee cerclee d'or.
fn gateway() -> Canvas {
    drawn(true, |x, y| {
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        let star = hash(x as i32, y as i32, 0, 87) % 19 == 0;
        if edge < 2.0 {
            0xFFE8_B93A
        } else if edge < 4.0 {
            0xFFA8_7A1E
        } else if star {
            0xFFF2_F4F8
        } else if (x - 16.0).hypot(y - 16.0) < 6.0 {
            0xFF2E_3A6A
        } else {
            0xFF12_1830
        }
    })
}

/// Koban : piece d'or ovale, frappee de traits.
const KOBAN: Map = [
    "................",
    "................",
    ".....kkkkkk.....",
    "....kxXXxxxk....",
    "...kxXxxxxxdk...",
    "...kxxddddxdk...",
    "...kxxxxxxxdk...",
    "...kxxddddxdk...",
    "...kxxxxxxxdk...",
    "...kxxddddxdk...",
    "...kxxxxxxxdk...",
    "...kxxxxxxddk...",
    "....kxxxdddk....",
    ".....kkkkkk.....",
    "................",
    "................",
];
/// Papier washi : une feuille claire aux fibres visibles, un coin replie.
const WASHI: Map = [
    "................",
    "................",
    "...kkkkkkkkk....",
    "...kxxxxxxxXk...",
    "...kxxdxxxxXXk..",
    "...kxxxxxdxxxk..",
    "...kxdxxxxxxxk..",
    "...kxxxxdxxxxk..",
    "...kxxxxxxxdxk..",
    "...kxxdxxxxxxk..",
    "...kxxxxxxdxxk..",
    "...kxxxxxxxxxk..",
    "...kxdxxxxxxxk..",
    "...kkkkkkkkkkk..",
    "................",
    "................",
];
/// Livre : couverture de toile indigo cousue a la japonaise (fil sur la tranche), pages blanches.
const BOOK: Map = [
    "................",
    "................",
    "....kkkkkkkkk...",
    "...kxXxxxxxxxk..",
    "...kwXxxxxxxxk..",
    "...kxXxxcccxxk..",
    "...kwXxxcccxxk..",
    "...kxXxxcccxxk..",
    "...kwXxxcccxxk..",
    "...kxXxxxxxxxk..",
    "...kwXxxxxxxxk..",
    "...kxXxxxxxxxk..",
    "...kkwwwwwwwwk..",
    "....kkkkkkkkk...",
    "................",
    "................",
];
/// Makimono enchante : un rouleau de soie violette deroule a moitie sur ses deux baguettes, ecrit d'or.
const MAKIMONO: Map = [
    "................",
    "................",
    "..kk........kk..",
    ".kssk......kssk.",
    ".kssxkkkkkkxssk.",
    ".kssxxXxxyxxssk.",
    ".kssxXxyxxxxssk.",
    ".kssxxxxxyxxssk.",
    ".kssxyxxXxxxssk.",
    ".kssxxxyxxxxssk.",
    ".kssxxxxxxyxssk.",
    ".kssxkkkkkkxssk.",
    ".kssk......kssk.",
    "..kk........kk..",
    "................",
    "................",
];
const VERMILION_PAL: &Pal = &[('a', 0x7A1E18), ('b', 0xC8382A), ('c', 0xE0563E), ('d', 0xB02E24)];

// ---------------------------------------------------------------- ciel

const SUN: Map = [
    "................",
    ".....kkkkkk.....",
    "...kkrrrrrrkk...",
    "..krryyyyyyrrk..",
    "..kryyyyyyyyrk..",
    ".kryyyyyyyyyyrk.",
    ".kryyyywwyyyyrk.",
    ".kryyywwwwyyyrk.",
    ".kryyywwwwyyyrk.",
    ".kryyyywwyyyyrk.",
    ".kryyyyyyyyyyrk.",
    "..kryyyyyyyyrk..",
    "..krryyyyyyrrk..",
    "...kkrrrrrrkk...",
    ".....kkkkkk.....",
    "................",
];
const SUN_PAL: &Pal = &[('k', 0xC8382A), ('r', 0xF08A24), ('y', 0xFFD95A), ('w', 0xFFF6C8)];

const MOON: Map = [
    "................",
    ".....kkkkkk.....",
    "...kkmmmmmmkk...",
    "..kmmmmmmmmmmk..",
    "..kmmccmmmmmmk..",
    ".kmmmccmmmmmmmk.",
    ".kmmmmmmmmccmmk.",
    ".kmmmmmmmcccmmk.",
    ".kmmmmmmmmccmmk.",
    ".kmmcmmmmmmmmmk.",
    ".kmmmmmmmmmmmmk.",
    "..kmmmmmcmmmmk..",
    "..kmmmmmmmmmmk..",
    "...kkmmmmmmkk...",
    ".....kkkkkk.....",
    "................",
];
const MOON_DISC_PAL: &Pal = &[('k', 0xAAB4CC), ('m', 0xE6ECF8), ('c', 0xC4CDE2)];

// ---------------------------------------------------------------- icones de l'interface (8 x 8)

/// Icones de la barre de vie, de faim, d'armure et de souffle : 9 x 9 points, sur la meme grille que la
/// police (un point = une unite d'interface). Elles se chevauchent d'un point quand on les aligne.
pub const HUD_DOTS: usize = 9;
/// Pixels d'atlas par point d'une icone.
pub const HUD_PX: usize = 7;

/// Coeur : deux lobes ronds, une pointe nette, un reflet en haut a gauche et l'ombre a droite.
const HEART: [&str; 9] = [
    ".kk...kk.",
    "kRRk.kRrk",
    "kRwrkrrrk",
    "kRrrrrrdk",
    "krrrrrrdk",
    ".krrrrdk.",
    "..krrdk..",
    "...kdk...",
    "....k....",
];
const HEART_PAL: &Pal = &[('k', 0x1E1830), ('r', 0xE0352E), ('R', 0xFF6A5A), ('w', 0xFFE4DC), ('d', 0xA01E2A)];
const HEART_EMPTY_PAL: &Pal = &[('k', 0x1E1830), ('r', 0x3A2E4A), ('R', 0x3A2E4A), ('w', 0x4A3C5C), ('d', 0x2E2440)];
/// Empoisonne : le coeur verdit ; maudit : il noircit ; l'absorption ajoute des coeurs dores.
const HEART_POISON_PAL: &Pal = &[('k', 0x1E1830), ('r', 0x8AA83A), ('R', 0xB4D266), ('w', 0xECFFD0), ('d', 0x5E7A22)];
const HEART_WITHER_PAL: &Pal = &[('k', 0x0E0A10), ('r', 0x2E2830), ('R', 0x4A424C), ('w', 0x8A8290), ('d', 0x1C161E)];
const HEART_GOLD_PAL: &Pal = &[('k', 0x1E1830), ('r', 0xE8B428), ('R', 0xFFD95A), ('w', 0xFFF6D0), ('d', 0xB07E14)];

/// Onigiri : boulette de riz en triangle et sa bande d'algue.
const ONIGIRI: [&str; 9] = [
    "....k....",
    "...kwk...",
    "..kwwsk..",
    "..kwwsk..",
    ".kwwwwsk.",
    ".kwnnnsk.",
    "kwwnnnwsk",
    "kwwnnnwsk",
    ".kkkkkkk.",
];
const ONIGIRI_PAL: &Pal = &[('k', 0x1E1830), ('w', 0xF6F2E8), ('s', 0xC9C2B4), ('n', 0x26402C)];
const ONIGIRI_EMPTY_PAL: &Pal = &[('k', 0x1E1830), ('w', 0x3A2E4A), ('s', 0x2E2440), ('n', 0x241C34)];

/// Cuirasse de la barre d'armure : epaules, plastron et ses deux rangs de lacage.
const CUIRASS: [&str; 9] = [
    "kk.....kk",
    "kakkkkkak",
    "kahaaaaak",
    ".kaaaaak.",
    ".klllllk.",
    ".kaaaaak.",
    ".klllllk.",
    ".kaaaaak.",
    "..kkkkk..",
];
const CUIRASS_PAL: &Pal = &[('k', 0x1E1830), ('a', 0xAEB6C8), ('h', 0xF2F4F8), ('l', 0xC0362C)];
const CUIRASS_EMPTY_PAL: &Pal = &[('k', 0x1E1830), ('a', 0x3A2E4A), ('h', 0x4A3C5C), ('l', 0x2E2440)];

/// Bulle d'air.
const BUBBLE: [&str; 9] = [
    ".........",
    "...kkk...",
    "..kbbbk..",
    ".kbhbbbk.",
    ".kbbbbbk.",
    ".kbbbbbk.",
    "..kbbbk..",
    "...kkk...",
    ".........",
];

/// Peint une icone du HUD dans le coin haut-gauche de sa tuile, a HUD_PX pixels par point.
fn hud_icon(img: &mut Img, tile: u16, rows: &[&str; 9], pal: &Pal) {
    let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let ch = rows.get(y / HUD_PX).and_then(|r| r.chars().nth(x / HUD_PX)).unwrap_or('.');
            let c = if ch == '.' { [0; 4] } else { let v = color(pal, ch); [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255] };
            img.set_px(ox + x, oy + y, c);
        }
    }
}

const BUBBLE_PAL: &Pal = &[('k', 0x1E1830), ('b', 0x6FAEEA), ('h', 0xE4F2FF)];

// ---------------------------------------------------------------- objets (16 x 16)

const PICKAXE: Map = [
    "................",
    "....kkkkkkk.....",
    "...khhhhhhhk....",
    "..khlllllhhhk...",
    "..kkkkkkskhhhk..",
    ".......kskkhhk..",
    "......kssk.khhk.",
    ".....kssk..khhk.",
    "....kssk....khk.",
    "...kssk.....kk..",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "ksk.............",
    ".k..............",
    "................",
];
const AXE: Map = [
    "................",
    ".........kkk....",
    "........khhhk...",
    ".......khlhhhk..",
    "......kshlhhhhk.",
    ".....ksskhhhhhk.",
    "....kssk.khhhhk.",
    "...kssk...khhk..",
    "..kssk.....kk...",
    ".kssk...........",
    "kssk............",
    "ksk.............",
    ".k..............",
    "................",
    "................",
    "................",
];
const SHOVEL: Map = [
    "................",
    "..........kkkk..",
    ".........khhhhk.",
    "........khlhhhk.",
    "........khhlhhk.",
    "........khhhhk..",
    ".......kskhhk...",
    "......kssk.kk...",
    ".....kssk.......",
    "....kssk........",
    "...kssk.........",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "kkk.............",
    "................",
];
/// Katana : lame legerement courbe, garde doree.
const KATANA: Map = [
    "..............kk",
    ".............khk",
    "............khlk",
    "...........khlk.",
    "..........khlk..",
    ".........khlk...",
    "........khlk....",
    ".......khlk.....",
    "......khlk......",
    "..kk.khlk.......",
    "..kgkhlk........",
    "...kggk.........",
    "..kskgk.........",
    ".kssk.kk........",
    "kssk............",
    "kkk.............",
];
const HOE: Map = [
    "................",
    "......kkkkkkk...",
    ".....khhhhhhhk..",
    ".....khllllhhk..",
    "......kkkkskhk..",
    ".........kskhk..",
    "........kssk.k..",
    ".......kssk.....",
    "......kssk......",
    ".....kssk.......",
    "....kssk........",
    "...kssk.........",
    "..kssk..........",
    ".kssk...........",
    "kssk............",
    "kkk.............",
];

const STICK: Map = [
    "................",
    "................",
    "............kk..",
    "...........kxXk.",
    "..........kxXk..",
    ".........kxxk...",
    "........kxXk....",
    ".......kxxk.....",
    "......kxXk......",
    ".....kxxk.......",
    "....kxXk........",
    "...kxxk.........",
    "..kxxk..........",
    "..kkk...........",
    "................",
    "................",
];
const LUMP: Map = [
    "................",
    "................",
    ".....kkkkk......",
    "...kkxxxxxkk....",
    "..kxxXXxxxxxk...",
    "..kxXXxxxxdxk...",
    ".kxxXxxxxxddxk..",
    ".kxxxxxxxxxdxk..",
    ".kxxxxxxddxxxk..",
    ".kxxxdxxxdxxxk..",
    "..kxddxxxxxxk...",
    "..kxxxxxxxdk....",
    "...kkxxxddk.....",
    ".....kkkkk......",
    "................",
    "................",
];
const INGOT: Map = [
    "................",
    "................",
    "................",
    "................",
    "....kkkkkkkkk...",
    "...kXXXXXXXXk...",
    "..kXxxxxxxxkdk..",
    ".kxxxxxxxxkddk..",
    ".kkkkkkkkkkddk..",
    ".kddddddddkdk...",
    ".kkkkkkkkkkk....",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const GEM: Map = [
    "................",
    "................",
    ".....kkkkkk.....",
    "....kXXxxxxk....",
    "...kXXxxxxxdk...",
    "..kxXxxxxxxddk..",
    "..kkkkkkkkkkkk..",
    "..kxxxdxxdxxdk..",
    "...kxxdxxdxdk...",
    "....kxdxxddk....",
    ".....kxxddk.....",
    "......kxdk......",
    ".......kk.......",
    "................",
    "................",
    "................",
];
const DUST: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......kk........",
    ".....kxXk...kk..",
    "....kxxxxk.kxk..",
    "...kxXxxxxkxxxk.",
    "..kxxxxxdxxxxxdk",
    ".kxxxxxdxxxxxddk",
    ".kkkkkkkkkkkkkk.",
    "................",
    "................",
    "................",
];
const ORB: Map = [
    "................",
    "................",
    ".....kkkkkk.....",
    "....kxxxxxxk....",
    "...kxXXxxxxxk...",
    "..kxXXxxxxxxxk..",
    "..kxXxxxxxxxxk..",
    "..kxxxxxxxxxdk..",
    "..kxxxxxxxxxdk..",
    "..kxxxxxxxxddk..",
    "...kxxxxxxddk...",
    "....kxxxdddk....",
    ".....kkkkkk.....",
    "................",
    "................",
    "................",
];
/// Gerbe de riz.
const SHEAF: Map = [
    "................",
    "..y...y...y.....",
    ".yy..yy..yy.....",
    ".y.y.y.y.y.y....",
    "..yy..yy..yy....",
    "...y...y...y....",
    "...g...g..g.....",
    "....g..g.g......",
    ".....g.gg.......",
    "......ggg.......",
    ".....kkkkk......",
    "......ggg.......",
    "......g.g.......",
    ".....g..g.......",
    ".....g...g......",
    "................",
];
const RICE_BALL: Map = [
    "................",
    ".......kk.......",
    "......kwwk......",
    ".....kwwwwk.....",
    "....kwwwwwwk....",
    "....kwwwwwwk....",
    "...kwwwwwwwwk...",
    "...kwwwwwwwwk...",
    "..kwwwnnnnwwwk..",
    "..kwwwnnnnwwwk..",
    ".kwwwwnnnnwwwwk.",
    ".kwwwwnnnnwwwwk.",
    ".kwwwwnnnnwwwwk.",
    "..kkkkkkkkkkkk..",
    "................",
    "................",
];
const RADISH: Map = [
    "...........g.g..",
    "..........ggg...",
    ".........kgggk..",
    "........kwwgk...",
    ".......kwwwk....",
    "......kwwwwk....",
    ".....kwwdwk.....",
    "....kwwwwk......",
    "....kwdwwk......",
    "...kwwwwk.......",
    "...kwwdk........",
    "..kwwwk.........",
    "..kwwk..........",
    ".kwwk...........",
    ".kwk............",
    "..k.............",
];
const MEAT: Map = [
    "................",
    "................",
    "......kkkkk.....",
    "....kkxxxxxkk...",
    "...kxxXXxxxxxk..",
    "..kxxXxxxxxxxk..",
    "..kxxxxxxxxxdk..",
    "..kxxxxxxxxddk..",
    "...kxxxxxxddk...",
    "....kkxxxddkk...",
    "......kkkkwwk...",
    ".........kwwwk..",
    "..........kwwk..",
    "...........kk...",
    "................",
    "................",
];
const HIDE: Map = [
    "................",
    "..kk........kk..",
    ".kxxk......kxxk.",
    ".kxxxkkkkkkxxxk.",
    "..kxxxxxxxxxxk..",
    "...kxxXxxxxxk...",
    "...kxXxxxxxdk...",
    "...kxxxxxxxdk...",
    "...kxxxxxxddk...",
    "..kxxxxxxxxxxk..",
    ".kxxxkkkkkkxxxk.",
    ".kxxk......kxxk.",
    "..kk........kk..",
    "................",
    "................",
    "................",
];
const FEATHER: Map = [
    "............kk..",
    "..........kkwwk.",
    ".........kwwwwk.",
    "........kwwXwk..",
    ".......kwwXwwk..",
    "......kwwXwwk...",
    ".....kwwXwwk....",
    "....kwwXwwk.....",
    "...kwwXwwk......",
    "...kwXwwk.......",
    "..kkXwkk........",
    "..ksk...........",
    ".ksk............",
    ".kk.............",
    "................",
    "................",
];
const THREAD: Map = [
    "................",
    "................",
    "................",
    "....kkkkkk......",
    "...kwwwwwwk.....",
    "..kwwkkkkwwk....",
    "..kwk....kwk....",
    "..kwk....kwkkk..",
    "..kwwkkkkwwwwwk.",
    "...kwwwwwwkkwwk.",
    "....kkkkkk..kwk.",
    ".............k..",
    "................",
    "................",
    "................",
    "................",
];
const BONE: Map = [
    "...........kk.kk",
    "..........kwwkwk",
    "..........kwwwwk",
    "...........kwwk.",
    "..........kwwk..",
    ".........kwwk...",
    "........kwwk....",
    ".......kwwk.....",
    "......kwwk......",
    ".....kwwk.......",
    "....kwwk........",
    "...kwwk.........",
    ".kkwwk..........",
    "kwwwwk..........",
    "kwkwwk..........",
    "kk.kk...........",
];
/// Seau en bois cercle de fer (oke) ; 'c' est son contenu.
const PAIL: Map = [
    "................",
    "................",
    "..kkkkkkkkkkkk..",
    "..kcccccccccck..",
    "..kkkkkkkkkkkk..",
    "..kxxxXxxxxxdk..",
    "..kiiiiiiiiiik..",
    "..kxxxXxxxxxdk..",
    "...kxxXxxxxdk...",
    "...kxxXxxxxdk...",
    "...kiiiiiiiik...",
    "...kxxXxxxxdk...",
    "....kkkkkkkk....",
    "................",
    "................",
    "................",
];
/// Briquet : anneau d'acier et silex.
const STRIKER: Map = [
    "................",
    "................",
    "................",
    "..kkkk..........",
    ".kxxxxk....kk...",
    ".kx..xk...kddk..",
    ".kx..xk..kdddk..",
    ".kxxxxk.kdddk...",
    "..kkkk.kdddk....",
    ".......kddk.....",
    "........kk......",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const ARROW: Map = [
    ".............kkk",
    "............kxxk",
    "...........kxxxk",
    "..........ksxxkk",
    ".........kssk...",
    "........kssk....",
    ".......kssk.....",
    "......kssk......",
    ".....kssk.......",
    "....kssk........",
    "..kkssk.........",
    ".kwkskk.........",
    "kwwkk...........",
    "kwk.............",
    "kk..............",
    "................",
];

/// Palette d'un objet : contour, teinte principale, reflet, ombre, contenu.
fn item_pal(x: u32, light: u32, dark: u32, content: u32) -> Vec<(char, u32)> {
    vec![
        ('k', 0x1E1830),
        ('x', x),
        ('X', light),
        ('d', dark),
        ('c', content),
        ('w', 0xF2EEE4),
        ('s', 0x86583F),
        ('g', 0x5E9A3E),
        ('y', 0xE2B84A),
        ('n', 0x2A3A2A),
        ('i', 0x3E3A44),
    ]
}

/// Nuage : boule blanche aux bords en escalier, ombre bleutee en bas.
fn puff() -> Canvas {
    let mut px = vec![0u32; N * N];
    // Dessine sur une grille de 16 : de gros pixels, lisibles de loin.
    for y in 0..16i32 {
        for x in 0..16i32 {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
            let d = dx.hypot(dy);
            if d > 7.6 {
                continue;
            }
            let lit = dx.hypot(dy + 2.0) < 6.4;
            let c = if d > 6.6 && dy > 0.0 {
                0xFFA9_C4EC
            } else if lit {
                0xFFFF_FFFF
            } else if (x + y) % 2 == 0 && dx.hypot(dy + 2.0) < 7.2 {
                0xFFFF_FFFF
            } else {
                0xFFCE_E2FA
            };
            for k in 0..4 {
                px[((y * 2 + k / 2) * N as i32 + x * 2 + k % 2) as usize] = c;
            }
        }
    }
    Canvas { px, wrap: false, locked: Vec::new() }
}

/// Fissures de minage : des lignes brisees partent du centre, plus longues a chaque stade.
fn cracks(stage: u32) -> Canvas {
    let mut px = vec![0u32; N * N];
    for i in 0..(3 + stage as i32 * 2) {
        let h = hash(i, 0, 0, 52);
        let mut a = i as f32 * 2.4 + (h % 100) as f32 / 100.0;
        let len = 3 + stage as i32 * 2 - ((h >> 8) % 2) as i32;
        let (mut x, mut y) = (8.0f32, 8.0f32);
        for step in 0..len {
            let (gx, gy) = (x.floor() as i32, y.floor() as i32);
            if (0..16).contains(&gx) && (0..16).contains(&gy) {
                for k in 0..4 {
                    px[((gy * 2 + k / 2) * N as i32 + gx * 2 + k % 2) as usize] = 0xFF14_101E;
                }
            }
            // La fissure change un peu de direction a chaque pas.
            a += ((hash(i, step, 1, 52) % 100) as f32 / 100.0 - 0.5) * 0.9;
            x += a.cos();
            y += a.sin();
        }
    }
    Canvas { px, wrap: false, locked: Vec::new() }
}

/// Les dessins par formules, par tuile : de quoi les refaire a une autre resolution (`texres`), avec l'empreinte de
/// leur dessin en 32 dans l'atlas (un pack qui recouvre la tuile en change l'empreinte : son dessin reste).
pub type Recipe = std::sync::Arc<dyn Fn(usize) -> natif::Art + Send + Sync>;
static NATIVE: std::sync::Mutex<Vec<(u16, u64, Recipe)>> = std::sync::Mutex::new(Vec::new());

/// Les dessins par formules de l'atlas.
pub fn natives() -> Vec<(u16, u64, Recipe)> {
    NATIVE.lock().map(|v| v.clone()).unwrap_or_default()
}

/// L'empreinte d'une tuile de l'atlas.
pub fn tile_sum(img: &[u8], tile: u16) -> u64 {
    let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for y in 0..TILE {
        let i = ((oy + y) * crate::atlas::AT + ox) * 4;
        for b in &img[i..i + TILE * 4] {
            h = (h ^ *b as u64).wrapping_mul(0x100_0000_01B3);
        }
    }
    h
}

/// Pose dans l'atlas le dessin par formule d'une tuile (en 32, chaque pixel garde son opacite) et le retient.
fn native(img: &mut Img, tile: u16, recipe: impl Fn(usize) -> natif::Art + Send + Sync + 'static) -> natif::Art {
    let recipe: Recipe = std::sync::Arc::new(recipe);
    let art = recipe(N);
    let k = TILE / N;
    let (ox, oy) = ((tile as usize % 32) * TILE, (tile as usize / 32) * TILE);
    for y in 0..N {
        for x in 0..N {
            let c = art.px[y * N + x];
            let rgba = if c == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8] };
            for dy in 0..k {
                for dx in 0..k {
                    img.set_px(ox + x * k + dx, oy + y * k + dy, rgba);
                }
            }
        }
    }
    let sum = tile_sum(&img.0, tile);
    if let Ok(mut v) = NATIVE.lock() {
        v.retain(|(t, _, _)| *t != tile);
        v.push((tile, sum, recipe));
    }
    art
}

/// Un minerai sur sa pierre (ou son ardoise), dessine par formules.
fn ore_on(img: &mut Img, tile: u16, base: (&'static Pal, u32), pal: &'static Pal, shine: f32) {
    native(img, tile, move |r| natif::ore(&natif::stone(&Canvas::tiled(&STONE, base.0), r, base.1), pal, shine, tile as u32 * 7 + 3));
}

/// Peint tout le pixel art par-dessus ce que le code avait genere.
pub fn paint(img: &mut Img) {
    if let Ok(mut v) = NATIVE.lock() {
        v.clear();
    }
    // ---- Sols.
    // L'herbe et la terre, dessinees en 32 (voir `natif`).
    let dirt_art = |r: usize| natif::dirt(&Canvas::tiled(&DIRT, DIRT_PAL), r, 21);
    native(img, t::GRASS_TOP, |r| natif::grass(&Canvas::tiled(&GRASS, GRASS_PAL), r, 11));
    native(img, t::DIRT, dirt_art);
    native(img, t::SNOW, |r| natif::snow(&Canvas::tiled(&SNOW, SNOW_PAL), r, 26));
    // G79 : la bordure d'herbe du flanc porte l'alpha 254 : c'est elle seule que la teinte du pays colore (le
    // grass_block_side_overlay de Minecraft).
    native(img, t::GRASS_SIDE, move |r| dirt_art(r).over(&natif::cap(CAP_GRASS, r, 17, true).alpha(254)));
    native(img, t::SNOW_SIDE, move |r| dirt_art(r).over(&natif::cap(CAP_SNOW, r, 18, false)));

    // ---- Roches : la meme pierre, recoloree.
    let rock = |img: &mut Img, tile: u16, pal: &'static Pal, seed: u32| native(img, tile, move |r| natif::stone(&Canvas::tiled(&STONE, pal), r, seed)).canvas();
    let stone = rock(img, t::STONE, STONE_PAL, 31);
    rock(img, t::BEDROCK, BEDROCK_PAL, 36);
    rock(img, t::OBSIDIAN, OBSIDIAN_PAL, 41);
    rock(img, t::ABYSS_ROCK, ABYSS_PAL, 46);
    rock(img, t::ZENITH_STONE, ZENITH_PAL, 51);
    let wall = |pal: &Pal, seed: u32| {
        Canvas::tiled(&WALL, pal).lock(pal, "j").sprinkle(&["a"], pal, 30, seed).sprinkle(&["c"], pal, 20, seed + 1).sprinkle(&["b"], pal, 16, seed + 2)
    };
    native(img, t::COBBLE, |r| natif::cobble(&Canvas::tiled(&WALL, WALL_PAL), r, 56));
    native(img, t::SAND, |r| natif::sand(&Canvas::tiled(&SAND, SAND_PAL), r, 61));
    native(img, t::GRAVEL, |r| natif::gravel(&Canvas::tiled(&GRAVEL, GRAVEL_PAL), r, 63));
    // Le sable et le gravier a fouiller (D16i), a leurs quatre usures : des grains tasses plus sombres, un tesson
    // ocre a demi enfoui qui se degage, et les traits du hake qui s'y creusent.
    let sand = natif::sand(&Canvas::tiled(&SAND, SAND_PAL), N, 61).canvas();
    let gravel = natif::gravel(&Canvas::tiled(&GRAVEL, GRAVEL_PAL), N, 63).canvas();
    for (k, base) in [sand, gravel].into_iter().enumerate() {
        for d in 0..4u16 {
            let mut c = base.clone();
            for y in 0..N {
                for x in 0..N {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let px = c.px[y * N + x];
                    let rgb = px & 0xFF_FFFF;
                    let g = hash(x as i32, y as i32, k as i32, 471);
                    // Les grains tasses depuis des siecles.
                    let mut out = if g % 11 == 0 { tone(rgb, 0.78) } else if g % 17 == 1 { tone(rgb, 0.9) } else { rgb };
                    // Le tesson enfoui : de plus en plus de lui a chaque usure.
                    let r = ((fx - 16.0) / 7.0).powi(2) + ((fy - 18.0) / 4.5).powi(2);
                    let shown = [0.0, 0.35, 0.7, 1.0][d as usize];
                    if r < shown {
                        out = if r > shown - 0.18 { 0x7A3A22 } else if (fx as i32 + fy as i32) % 7 == 0 { 0x9A4A2A } else { 0xC4693E };
                    } else if d > 0 && (fy as i32) % 5 == 2 && ((fx - 16.0).abs() as u16) < 6 + 3 * d {
                        // Les traits du hake, en travers.
                        out = tone(rgb, 1.12);
                    }
                    c.px[y * N + x] = 0xFF00_0000 | out;
                }
            }
            c.blit(img, t::HORI + 4 * k as u16 + d, 255);
        }
    }
    // La jarre haniwa (D16j) : la terre cuite, deux filets sombres en haut et en bas du flanc ; le dessus, la levre
    // autour de l'ouverture sombre ; le dessous ; puis le flanc orne de chaque tesson, son motif grave au milieu.
    let clay = |x: f32, y: f32, s: u32| {
        let g = (hash(x as i32, y as i32, s as i32, 481) & 15) as f32;
        tone(0xC4693E, 0.92 + g * 0.008)
    };
    let side = move |x: f32, y: f32, motif: Option<usize>| {
        let band = (2.0..3.5).contains(&y) || (28.5..30.0).contains(&y);
        let inner = motif.is_some_and(|k| (4.0..28.0).contains(&x) && (4.5..27.5).contains(&y) && crate::hakkutsu::motif(k, (x - 4.0) / 24.0, (y - 4.5) / 23.0));
        0xFF00_0000 | if band { 0x7A3A22 } else if inner { 0x4A2216 } else { clay(x, y, 0) }
    };
    drawn(true, move |x, y| side(x, y, None)).blit(img, t::HANIWA, 255);
    drawn(true, move |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        0xFF00_0000 | if r < 8.0 { 0x2A1610 } else if r < 10.0 { 0x7A3A22 } else { clay(x, y, 1) }
    })
    .blit(img, t::HANIWA + 1, 255);
    drawn(true, move |x, y| 0xFF00_0000 | tone(clay(x, y, 2), 0.85)).blit(img, t::HANIWA + 2, 255);
    for k in 0..shared::hakkutsu::MOTIFS.len() {
        drawn(true, move |x, y| side(x, y, Some(k))).blit(img, t::HANIWA_FACES + k as u16, 255);
    }
    // L'icone de la jarre : le corps arrondi, le col, la levre, cernes d'encre.
    drawn(false, move |x, y| {
        let body = ((x - 16.0) / 12.0).powi(2) + ((y - 19.0) / 10.5).powi(2) < 1.0;
        let neck = (11.0..21.0).contains(&x) && (6.0..10.0).contains(&y);
        let lip = (9.0..23.0).contains(&x) && (3.0..6.0).contains(&y);
        let fill = |x: f32, y: f32| ((x - 16.0) / 12.0).powi(2) + ((y - 19.0) / 10.5).powi(2) < 1.0 || ((11.0..21.0).contains(&x) && (6.0..10.0).contains(&y)) || ((9.0..23.0).contains(&x) && (3.0..6.0).contains(&y));
        if body || neck || lip {
            let band = body && ((12.0..13.5).contains(&y) || (25.0..26.5).contains(&y));
            0xFF00_0000 | if band || lip && y < 4.0 { 0x7A3A22 } else { tone(0xC4693E, 1.0 - (x - 16.0).abs() * 0.012) }
        } else if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| fill(x + dx, y + dy)) {
            0xFF1E_1C28
        } else {
            0
        }
    })
    .blit(img, t::HANIWA_ICON, 255);
    // Le kagami-mochi (D16k) : le flanc, un mochi blanc ceint d'un papier rouge et d'un cordon dore ; le dessus, le
    // petit mochi pose sur le grand, une orange daidai et sa feuille au milieu ; la coupe, la peau du mochi autour
    // de l'anko ; le dessous, le papier. Le mochi ne fait que la moitie basse du bloc : le flanc se peint en bas.
    let mochi = |x: f32, y: f32, s: i32| {
        let g = (hash(x as i32, y as i32, s, 491) & 7) as f32;
        tone(0xF2EEE2, 0.97 + g * 0.006)
    };
    drawn(true, move |x, y| {
        0xFF00_0000
            | if y < 17.0 {
                0xFAF8F0
            } else if (25.0..26.5).contains(&y) {
                if (x as i32) % 4 == 0 { 0xB08A2A } else { 0xE0B84A }
            } else if y >= 27.0 {
                if (x as i32 + y as i32) % 9 == 0 { 0xA81E26 } else { 0xC8282E }
            } else {
                mochi(x, y, 0)
            }
    })
    .blit(img, t::KAGAMI, 255);
    drawn(true, move |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        let leaf = ((x - 19.5) / 3.0).powi(2) + ((y - 12.0) / 1.6).powi(2) < 1.0;
        0xFF00_0000
            | if r < 3.8 {
                if r < 1.2 { 0xB8561A } else { tone(0xF0902A, 1.05 - r * 0.04) }
            } else if leaf {
                0x3E7A2E
            } else if r < 10.0 {
                tone(0xFFFDF6, 1.0 - r * 0.004)
            } else if r < 11.0 {
                0xD8D2C2
            } else {
                mochi(x, y, 1)
            }
    })
    .blit(img, t::KAGAMI + 1, 255);
    drawn(true, move |x, y| {
        let g = hash(x as i32, y as i32, 2, 493);
        0xFF00_0000
            | if y < 18.0 || y >= 28.0 {
                mochi(x, y, 2)
            } else if g % 9 == 0 {
                0x3A1A1A
            } else if g % 7 == 1 {
                0x7A3A36
            } else {
                0x5A2828
            }
    })
    .blit(img, t::KAGAMI + 2, 255);
    drawn(true, move |x, y| 0xFF00_0000 | tone(mochi(x, y, 3), 0.9)).blit(img, t::KAGAMI + 3, 255);
    // Son icone : deux mochi l'un sur l'autre sur leur papier rouge, l'orange daidai et sa feuille, cernes d'encre.
    drawn(false, move |x, y| {
        let low = ((x - 16.0) / 13.0).powi(2) + ((y - 21.0) / 5.5).powi(2) < 1.0;
        let high = ((x - 16.0) / 9.5).powi(2) + ((y - 14.5) / 4.5).powi(2) < 1.0;
        let orange = (x - 16.0).hypot(y - 8.0) < 4.0;
        let leaf = ((x - 20.5) / 3.0).powi(2) + ((y - 4.5) / 1.5).powi(2) < 1.0;
        let paper = (2.0..30.0).contains(&x) && (25.0..29.0).contains(&y);
        let fill = |x: f32, y: f32| {
            ((x - 16.0) / 13.0).powi(2) + ((y - 21.0) / 5.5).powi(2) < 1.0
                || ((x - 16.0) / 9.5).powi(2) + ((y - 14.5) / 4.5).powi(2) < 1.0
                || (x - 16.0).hypot(y - 8.0) < 4.0
                || ((x - 20.5) / 3.0).powi(2) + ((y - 4.5) / 1.5).powi(2) < 1.0
                || ((2.0..30.0).contains(&x) && (25.0..29.0).contains(&y))
        };
        if orange {
            0xFF00_0000 | tone(0xF0902A, 1.1 - (x - 14.0).hypot(y - 6.0) * 0.05)
        } else if leaf {
            0xFF3E_7A2E
        } else if high || low {
            0xFF00_0000 | tone(0xFAF6EA, 1.0 - (y - 12.0).max(0.0) * 0.008)
        } else if paper {
            0xFFC8_282E
        } else if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| fill(x + dx, y + dy)) {
            0xFF1E_1C28
        } else {
            0
        }
    })
    .blit(img, t::KAGAMI_ICON, 255);
    // L'icone du yoroi-kake (D16l) : le socle laque, les montants de bois, la barre d'epaules vermillon, le pommeau,
    // cernes d'encre.
    let stand = |x: f32, y: f32| -> Option<u32> {
        if (5.0..27.0).contains(&x) && (27.0..30.0).contains(&y) {
            Some(if y < 28.0 { 0xC0392B } else { 0x2A2228 })
        } else if (6.0..26.0).contains(&x) && (8.0..11.0).contains(&y) {
            Some(0xC0392B)
        } else if (11.0..21.0).contains(&x) && (17.0..19.0).contains(&y) {
            Some(0x704828)
        } else if (14.5..17.5).contains(&x) && (3.0..27.0).contains(&y) {
            Some(if y < 5.5 { 0x2A2228 } else { 0x96643A })
        } else if ((11.5..13.5).contains(&x) || (18.5..20.5).contains(&x)) && (19.0..27.0).contains(&y) {
            Some(0x96643A)
        } else {
            None
        }
    };
    drawn(false, move |x, y| match stand(x, y) {
        Some(c) => 0xFF00_0000 | c,
        None if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| stand(x + dx, y + dy).is_some()) => 0xFF1E_1C28,
        None => 0,
    })
    .blit(img, t::YOROI_KAKE_ICON, 255);
    // Les icones des gabarits maki-e (D16m) : une plaque de laque bordee de vermillon, le motif en or, cernes d'encre.
    for k in 0..shared::makie::PATTERNS {
        let plate = crate::itemdefs::MAKIE_PLATES[k % crate::itemdefs::MAKIE_PLATES.len()];
        let motif = shared::makie::MOTIFS[k];
        let shape = move |x: f32, y: f32| -> Option<u32> {
            if !(5.0..27.0).contains(&x) || !(5.0..27.0).contains(&y) {
                return None;
            }
            let on = |r: &[f32; 4]| (x - (16.0 + r[0] * 8.5)).abs() <= (r[2] * 8.5).max(0.9) && (y - (16.0 - r[1] * 8.5)).abs() <= (r[3] * 8.5).max(0.9);
            Some(if motif.iter().any(on) {
                0xE8B83A
            } else if !(6.5..25.5).contains(&x) || !(6.5..25.5).contains(&y) {
                0xC0392B
            } else {
                plate
            })
        };
        drawn(false, move |x, y| match shape(x, y) {
            Some(c) => 0xFF00_0000 | c,
            None if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| shape(x + dx, y + dy).is_some()) => 0xFF1E_1C28,
            None => 0,
        })
        .blit(img, t::MAKIE_ICON + k as u16, 255);
    }
    // L'icone du kekkai (D17a) : l'anneau vermillon barre du sceau qui interdit le passage, ses deux shide de papier.
    let seal = |x: f32, y: f32| -> Option<u32> {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let r = dx.hypot(dy);
        let bar = (dx + dy).abs() < 2.6 && r < 11.0;
        if (8.0..12.0).contains(&r) || bar {
            Some(if r > 10.6 || (dx + dy).abs() > 2.0 && bar && r < 8.0 { 0x8E1E1A } else { 0xD8352B })
        } else if ((5.0..8.0).contains(&x) || (24.0..27.0).contains(&x)) && (3.0..9.0).contains(&y) && ((y as i32 + x as i32) % 4 != 0) {
            Some(0xF4EEE0)
        } else {
            None
        }
    };
    drawn(false, move |x, y| match seal(x, y) {
        Some(c) => 0xFF00_0000 | c,
        None if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| seal(x + dx, y + dy).is_some()) => 0xFF1E_1C28,
        None => 0,
    })
    .blit(img, t::KEKKAI_ICON, 255);
    // L'icone de l'akari : une petite lanterne de papier qui luit, son anse et son pied laques.
    let lamp = |x: f32, y: f32| -> Option<u32> {
        let body = ((x - 16.0) / 8.0).powi(2) + ((y - 17.0) / 9.0).powi(2) < 1.0;
        if (13.0..19.0).contains(&x) && ((5.0..8.0).contains(&y) || (25.5..28.5).contains(&y)) {
            Some(0x2A2228)
        } else if (15.0..17.0).contains(&x) && (2.0..5.0).contains(&y) {
            Some(0x2A2228)
        } else if body {
            let rib = (y as i32 - 10) % 4 == 0;
            let glow = 1.15 - (x - 15.0).hypot(y - 16.0) * 0.035;
            Some(if rib { tone(0xD89A30, 1.0) } else { tone(0xFFE27A, glow) })
        } else {
            None
        }
    };
    drawn(false, move |x, y| match lamp(x, y) {
        Some(c) => 0xFF00_0000 | c,
        None if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| lamp(x + dx, y + dy).is_some()) => 0xFF1E_1C28,
        None => 0,
    })
    .blit(img, t::AKARI_ICON, 255);
    // L'ema d'invocation (D17b), en clair pour etre teint : la plaque a toit pointu et sa cordelette, cernees d'encre ;
    // puis ses motifs seuls, une creature stylisee peinte au milieu.
    let plaque = |x: f32, y: f32| -> Option<u32> {
        let roof = y >= 6.0 && y < 12.0 && (x - 16.0).abs() <= 12.0 - (12.0 - y) * 1.6;
        let board = (4.0..28.0).contains(&x) && (11.0..27.0).contains(&y);
        if (15.0..17.0).contains(&x) && (2.0..7.0).contains(&y) {
            Some(0x8A8A8A)
        } else if roof {
            Some(0xC8C8C8)
        } else if board {
            Some(if (y as i32) % 5 == 0 { 0xE6E6E6 } else { 0xFFFFFF })
        } else {
            None
        }
    };
    drawn(false, move |x, y| match plaque(x, y) {
        Some(c) => 0xFF00_0000 | c,
        None if [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.2)].iter().any(|(dx, dy)| plaque(x + dx, y + dy).is_some()) => 0xFF1E_1C28,
        None => 0,
    })
    .blit(img, t::EMA_ICON, 255);
    drawn(false, |x, y| {
        let head = (x - 20.0).hypot(y - 16.0) < 3.2;
        let body = ((x - 14.0) / 6.0).powi(2) + ((y - 19.0) / 3.6).powi(2) < 1.0;
        let legs = ((10.5..12.0).contains(&x) || (16.0..17.5).contains(&x)) && (21.0..25.0).contains(&y);
        let spots = [(7.0, 13.5), (25.0, 13.5), (7.0, 24.5), (25.0, 24.5)].iter().any(|(cx, cy)| (x - cx).hypot(y - cy) < 1.4);
        if head || body || legs || spots {
            0xFFFF_FFFF
        } else {
            0
        }
    })
    .blit(img, t::EMA_SPOTS, 255);
    // Le hinagata (D17c) : un bloc de laque indigo cerne d'or, son signe au milieu selon le mode : la fleche qui entre
    // (Garder), celle qui sort (Charger), l'equerre (Coin), les lignes d'ecriture (Donnee).
    for mode in 0..4u16 {
        drawn(false, move |x, y| {
            let edge = x < 2.0 || y < 2.0 || x >= 30.0 || y >= 30.0;
            let rim = x < 4.0 || y < 4.0 || x >= 28.0 || y >= 28.0;
            let (u, v) = (x - 16.0, y - 16.0);
            let sign = match mode {
                0 => (u.abs() < 1.6 && (-9.0..2.0).contains(&v)) || (v >= 0.0 && v < 6.0 && u.abs() < 6.0 - v) || ((8.0..10.0).contains(&v) && u.abs() < 9.0),
                1 => (u.abs() < 1.6 && (-2.0..9.0).contains(&v)) || (v < -2.0 && v >= -8.0 && u.abs() < 6.0 + (v + 2.0)) || ((8.0..10.0).contains(&v) && u.abs() < 9.0),
                2 => ((-9.0..-6.0).contains(&u) && (-9.0..9.0).contains(&v)) || ((6.0..9.0).contains(&v) && (-9.0..9.0).contains(&u)),
                _ => u.abs() < 9.0 && [-7.0, -2.0, 3.0, 8.0].iter().any(|r| (v - r).abs() < 1.2) && !(v > 7.0 && u > 3.0),
            };
            if edge {
                0xFF1E_1C28
            } else if rim {
                if ((x + y) as i32) % 6 < 3 { 0xFFC8_A040 } else { 0xFFA8_8030 }
            } else if sign {
                0xFFF4_E6C0
            } else if ((x as i32) * 7 + (y as i32) * 3) % 11 == 0 {
                0xFF2A_3466
            } else {
                0xFF22_2A55
            }
        })
        .blit(img, t::HINAGATA + mode, 255);
    }
    // Le kuhaku : un petit cube rose en pointilles, le vide qu'on reserve.
    drawn(false, |x, y| {
        let (u, v) = ((x - 16.0).abs(), (y - 16.0).abs());
        let ring = (u.max(v) - 9.0).abs() < 1.3;
        let dash = (((x + y) / 3.0) as i32) % 2 == 0;
        let core = u.max(v) < 3.0;
        if ring && dash {
            0xFFF0_8AA0
        } else if core {
            0xFFFF_C8D2
        } else {
            0
        }
    })
    .blit(img, t::KUHAKU_ICON, 255);
    // Le kumiki (D17d) : du hinoki clair veine ; son devant porte le tenon en queue d'aronde, ses flancs les traits des
    // assemblages, son dos la mortaise.
    for face in 0..3u16 {
        drawn(false, move |x, y| {
            let edge = x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5;
            let (u, v) = (x - 16.0, y - 16.0);
            let grain = ((y * 0.9 + (x * 0.35).sin() * 2.0) as i32) % 5 == 0;
            let mark = match face {
                // La queue d'aronde : plus large en haut, son col en bas.
                0 => (-10.0..4.0).contains(&v) && u.abs() < 4.0 + (4.0 - v) * 0.45 || ((4.0..10.0).contains(&v) && u.abs() < 3.0),
                1 => (u.abs() < 1.0 && v.abs() < 12.0) || (v.abs() < 1.0 && u.abs() < 12.0 && ((u / 4.0) as i32) % 2 == 0),
                _ => u.abs() < 5.0 && v.abs() < 5.0 && !(u.abs() < 3.5 && v.abs() < 3.5),
            };
            if edge {
                0xFF3A_2A1C
            } else if mark {
                if face == 0 { 0xFF8A_5A30 } else { 0xFF6E_4A2A }
            } else if grain {
                0xFFC8_A070
            } else {
                0xFFE0_BC88
            }
        })
        .blit(img, t::KUMIKI + face, 255);
    }
    // Le kensa (D17e) : une dalle d'ardoise cerclee de laque ; son sceau dit son mode : depart (une fleche verte), note
    // (trois traits de pinceau bleus), echec (une croix rouge), reussite (le maru dore).
    for mode in 0..4u16 {
        drawn(false, move |x, y| {
            let edge = x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5;
            let rim = !edge && (x < 3.5 || y < 3.5 || x >= 28.5 || y >= 28.5);
            let (u, v) = (x - 16.0, y - 16.0);
            let r = (u * u + v * v).sqrt();
            let (mark, ink) = match mode {
                0 => ((u > -8.0 && u < 2.0 && v.abs() < 2.0) || (u >= 2.0 && u < 9.0 && v.abs() < 9.0 - u), 0xFF5C_C870),
                1 => ((v + 6.0).abs() < 1.2 && u.abs() < 8.0 || v.abs() < 1.2 && u.abs() < 6.0 || (v - 6.0).abs() < 1.2 && u.abs() < 8.0, 0xFF6A_A8E8),
                2 => (((u - v).abs() < 2.2 || (u + v).abs() < 2.2) && r < 10.0, 0xFFE0_4A40),
                _ => ((r - 7.5).abs() < 2.0, 0xFFF0_C850),
            };
            if edge {
                0xFF1A_1418
            } else if rim {
                0xFF9A_2A26
            } else if mark {
                ink
            } else if ((x * 0.7 + y * 0.3) as i32) % 7 == 0 {
                0xFF3E_4048
            } else {
                0xFF34_363E
            }
        })
        .blit(img, t::KENSA + mode, 255);
    }
    // Le shiken : un cadre de bois sombre autour d'une ardoise ; un rouleau en son milieu, sa couleur dit l'etat :
    // pret (gris), en cours (orange), reussi (vert), echoue (rouge).
    for state in 0..4u16 {
        drawn(false, move |x, y| {
            let edge = x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5;
            let frame = !edge && (x < 5.5 || y < 5.5 || x >= 26.5 || y >= 26.5);
            let (u, v) = (x - 16.0, y - 16.0);
            let seal = [0xFFA0_A0A8u32, 0xFFF0_9A3A, 0xFF5C_C870, 0xFFE0_4A40][state as usize];
            let paper = u.abs() < 7.0 && v.abs() < 6.0;
            let rod = u.abs() < 9.0 && (v.abs() - 7.0).abs() < 1.2;
            let line = paper && u.abs() < 5.0 && ((v + 2.0).abs() < 0.8 || (v - 1.0).abs() < 0.8);
            if edge {
                0xFF1E_140C
            } else if frame {
                if ((x + y * 3.0) as i32) % 9 == 0 { 0xFF4A_3220 } else { 0xFF5E_4028 }
            } else if rod {
                0xFF3A_2818
            } else if line {
                0xFF2A_2A30
            } else if paper {
                if u > 3.0 && v > 2.0 { seal } else { 0xFFF2_E8D4 }
            } else {
                seal & 0xFF7F_7F7F | 0xFF20_2020
            }
        })
        .blit(img, t::SHIKEN + state, 255);
    }
    Canvas::tiled(&ICE, ICE_PAL).sprinkle(&["c.", ".c"], ICE_PAL, 6, 65).sprinkle(&["a"], ICE_PAL, 10, 66).blit(img, t::ICE, 255);
    // La glace tassee : un bleu laiteux, mat, aux fines failles blanches ; la glace bleue : un bleu profond et lisse,
    // aux reflets clairs.
    let grain = |x: f32, y: f32, k: u32| {
        let (a, b) = (x as u32, y as u32);
        (a.wrapping_mul(73_856_093) ^ b.wrapping_mul(19_349_663) ^ k.wrapping_mul(83_492_791)) % 1000
    };
    drawn(true, move |x, y| {
        let crack = ((x * 0.9 + y * 0.35) % 11.0 < 0.9 && (y as i32 / 4) % 3 != 1) || ((y * 1.1 - x * 0.3).rem_euclid(13.0) < 0.8 && (x as i32 / 5) % 2 == 0);
        let g = grain(x, y, 1);
        if crack {
            0xFFE8_F2FC
        } else if g < 140 {
            0xFF8E_B4D8
        } else if g < 320 {
            0xFFA4_C4E4
        } else {
            0xFF98_BCE0
        }
    })
    .blit(img, t::ASSHUKU, 255);
    drawn(true, move |x, y| {
        let shine = ((x + y) % 16.0 - 8.0).abs() < 1.0 && (x - y).abs() < 14.0;
        let g = grain(x, y, 2);
        if shine {
            0xFFB8_E0FF
        } else if g < 120 {
            0xFF4E_86D8
        } else if g < 300 {
            0xFF68_9CE8
        } else {
            0xFF5A_92E0
        }
    })
    .blit(img, t::AOGORI, 255);
    // La neige poudreuse : un blanc plus doux que la neige tassee, poudre de grains bleutes et de paillettes.
    drawn(true, move |x, y| {
        let g = grain(x, y, 4);
        if g < 12 {
            0xFFFF_FFFF
        } else if g < 150 {
            0xFFD6_E2EE
        } else if g < 380 {
            0xFFE6_EEF6
        } else {
            0xFFF2_F6FA
        }
    })
    .blit(img, t::KONAYUKI, 255);
    Canvas::tiled(&FARMLAND, FARMLAND_PAL).sprinkle(&["c"], FARMLAND_PAL, 18, 67).sprinkle(&["a"], FARMLAND_PAL, 18, 68).blit(img, t::FARMLAND, 255);
    // La terre labouree humide, plus sombre.
    let wet: &Pal = &[('a', 0x2A1C14), ('b', 0x3A281C), ('c', 0x4A3426)];
    Canvas::tiled(&FARMLAND, wet).sprinkle(&["c"], wet, 18, 69).sprinkle(&["a"], wet, 18, 70).blit(img, t::FARMLAND_WET, 255);

    // ---- Fluides et minerais.
    water().blit(img, t::WATER, 200);
    let molten = |pal: &Pal, seed: u32| Canvas::tiled(&LAVA, pal).sprinkle(&["d"], pal, 12, seed).sprinkle(&["a"], pal, 12, seed + 1);
    molten(LAVA_PAL, 73).blit(img, t::LAVA, 255);
    molten(EMBER_PAL, 75).blit(img, t::EMBER, 255);
    // Les minerais : des veines en relief et brillantes, dessinees par formules (voir `natif::ore`).
    for (tile, pal, shine) in [
        (t::COAL_ORE, COAL_PAL, 0.15),
        (t::IRON_ORE, IRON_PAL, 0.6),
        (t::GOLD_ORE, GOLD_PAL, 0.9),
        (t::DIAMOND_ORE, DIAMOND_PAL, 1.0),
        (t::VOLT_ORE, VOLT_PAL, 0.8),
    ] {
        ore_on(img, tile, (STONE_PAL, 31), pal, shine);
    }

    // ---- Bois et feuillage : les dix essences.
    woods(img);
    let boards = |pal: &Pal, seed: u32| {
        Canvas::tiled(&PLANKS, pal)
            .lock(pal, "a")
            .fibers(color(pal, 'd'), 28, 3, 9, false, seed)
            .fibers(color(pal, 'c'), 12, 2, 6, false, seed + 1)
    };

    // ---- Constructions.
    Canvas::tiled(&SHOJI, SHOJI_PAL).lock(SHOJI_PAL, "w").sprinkle(&["q"], SHOJI_PAL, 26, 91).blit_paper(img, t::GLASS, 0x5A3A28, 120);
    Canvas::tiled(&KAWARA, KAWARA_PAL).lock(KAWARA_PAL, "j").sprinkle(&["c"], KAWARA_PAL, 14, 92).sprinkle(&["a"], KAWARA_PAL, 14, 93).blit(img, t::BRICK, 255);
    Canvas::tiled(&BENCH_TOP, HINOKI_PAL).lock(HINOKI_PAL, "ad").fibers(color(HINOKI_PAL, 'd'), 14, 2, 5, false, 94).blit(img, t::CRAFT_TOP, 255);
    boards(CEDAR_PAL, 95).over(&Canvas::cutout(&TOOLS, TOOLS_PAL)).blit(img, t::CRAFT_SIDE, 255);
    let clay = |r: usize| natif::cobble(&Canvas::tiled(&WALL, CLAY_PAL), r, 96);
    native(img, t::FURNACE_SIDE, clay);
    native(img, t::FURNACE_FRONT, move |r| clay(r).over(&natif::Art::from_canvas(&Canvas::cutout(&HEARTH, HEARTH_OFF), r)));
    native(img, t::FURNACE_ON, move |r| clay(r).over(&natif::Art::from_canvas(&Canvas::cutout(&HEARTH, HEARTH_ON), r)));
    Canvas::tiled(&TANSU, TANSU_PAL).lock(TANSU_PAL, "ais").fibers(color(TANSU_PAL, 'c'), 16, 3, 7, false, 97).blit(img, t::CHEST, 255);
    // Le rangement (`kura`) : face, moities de gauche et de droite, flanc ; pour le tansu, puis le tansu a clochette.
    let trapped_pal: &Pal = &[('a', 0x3E2A20), ('b', 0x5A3E2E), ('c', 0x74523C), ('i', 0x2A2C33), ('s', 0xC8382A)];
    for (k, pal, seed) in [(0u16, TANSU_PAL, 97u32), (4, trapped_pal, 167)] {
        for (j, map) in [&TANSU, &TANSU_L, &TANSU_R, &TANSU_SIDE].into_iter().enumerate() {
            Canvas::tiled(map, pal).lock(pal, "ais").fibers(color(pal, 'c'), 16, 3, 7, false, seed + j as u32).blit(img, t::KURA0 + k + j as u16, 255);
        }
    }
    // Le taru : couvercle ferme, ouvert, flanc, fond.
    let taru: &Pal = &[('a', 0x5A3C24), ('b', 0x8A6038), ('c', 0x9E7044), ('i', 0x3A3C44), ('s', 0x9EA6B4), ('j', 0x1A120C)];
    for (j, map) in [&TARU_TOP, &TARU_OPEN, &TARU_SIDE, &TARU_BOTTOM].into_iter().enumerate() {
        Canvas::tiled(map, taru).lock(taru, "aisj").fibers(color(taru, 'c'), 10, 2, 6, j == 2, 401 + j as u32).blit(img, t::KURA0 + 8 + j as u16, 255);
    }
    // Le shodana : ses soixante-quatre facades (une par jeu de cases pleines), son dessus et ses flancs.
    let shelf_pal: &Pal = &[('f', 0x3E2A20), ('w', 0x86583F), ('k', 0x1A120C)];
    let book_pal: &Pal = &[('r', 0x9A2A2A), ('b', 0x2A4A8A), ('g', 0x2E6A3A), ('y', 0xB88A2A), ('p', 0x6A2A7A), ('o', 0x8A5A2A), ('a', 0xE8C860)];
    for mask in 0..64u8 {
        Canvas::tiled(&SHODANA_FRONT, shelf_pal).over(&Canvas::cutout(&shodana_books(mask), book_pal)).blit(img, t::KURA0 + 64 + mask as u16, 255);
    }
    boards(CEDAR_PAL, 411).over(&Canvas::cutout(&SHODANA_RIM, shelf_pal)).blit(img, t::KURA0 + 28, 255);
    boards(CEDAR_PAL, 412).over(&Canvas::cutout(&SHODANA_RIM, shelf_pal)).blit(img, t::KURA0 + 29, 255);
    // Le kendai : la tablette cerclee de bois sombre, ses flancs et son socle de sugi, son pied, le livre ouvert.
    let rim: &Pal = &[('d', 0x4A3020)];
    boards(CEDAR_PAL, 417).over(&Canvas::cutout(&KENDAI_TOP, rim)).blit(img, t::KURA0 + 30, 255);
    boards(CEDAR_PAL, 418).over(&Canvas::cutout(&SHODANA_RIM, &[('f', 0x4A3020)])).blit(img, t::KURA0 + 31, 255);
    boards(CEDAR_PAL, 419).blit(img, t::KURA0 + 56, 255);
    boards(CEDAR_PAL, 420).over(&Canvas::cutout(&BANDS, &[('i', 0x4A3020), ('I', 0x6A4A30)])).blit(img, t::KURA0 + 58, 255);
    Canvas::tiled(&KENDAI_BOOK, &[('c', 0xA8322A), ('w', 0xF2EEE4), ('i', 0x6A6060), ('b', 0xC8B89A)]).blit(img, t::KURA0 + 57, 255);
    // La table du yumi-shi : du hinoki clair, des fleches dessus, un arc devant, des fleches debout sur les flancs.
    let fletch: &Pal = &[('w', 0xF2EEE4), ('s', 0x6A4A2A), ('t', 0x8A8E96), ('b', 0x3A2418), ('g', 0xC8A040)];
    boards(HINOKI_PAL, 413).over(&Canvas::cutout(&YUMISHI_TOP, fletch)).blit(img, t::KURA0 + 24, 255);
    boards(HINOKI_PAL, 414).over(&Canvas::cutout(&BANDS, &[('i', 0x6A4A2A), ('I', 0x9C7A4A)])).blit(img, t::KURA0 + 25, 255);
    boards(HINOKI_PAL, 415).over(&Canvas::cutout(&YUMISHI_FRONT, fletch)).blit(img, t::KURA0 + 26, 255);
    boards(HINOKI_PAL, 416).blit(img, t::KURA0 + 27, 255);
    // La kajiba : dessus d'acier, flancs cercles de fer, facade aux outils, pied de bois.
    let kajiba_pal: &Pal = &[('w', 0x3E2A20), ('d', 0x5A3A28), ('k', 0x2A2C33), ('r', 0xC8C8D0), ('i', 0x55545C), ('I', 0x7A7A84)];
    Canvas::tiled(&KAJIBA_TOP, kajiba_pal).lock(kajiba_pal, "kr").sprinkle(&["i"], kajiba_pal, 10, 408).blit(img, t::KURA0 + 20, 255);
    let straps: &Pal = &[('k', 0x2A2C33), ('I', 0x8A8E96)];
    let side = boards(CEDAR_PAL, 409).over(&Canvas::cutout(&KAJIBA_SIDE, straps));
    side.blit(img, t::KURA0 + 21, 255);
    side.clone().over(&Canvas::cutout(&TOOLS, TOOLS_PAL)).blit(img, t::KURA0 + 22, 255);
    boards(CEDAR_PAL, 410).blit(img, t::KURA0 + 23, 255);
    // L'ishikiri-dai : dessus, flanc, dessous, lame.
    let ishi_pal: &Pal = &[('a', 0x858C98), ('b', 0x6B727E), ('k', 0x1A1A20), ('w', 0xC9A56C), ('d', 0x9C7A4A), ('i', 0x3A3C44)];
    Canvas::tiled(&ISHIKIRI_TOP, ishi_pal).lock(ishi_pal, "kw").sprinkle(&["b"], ishi_pal, 14, 405).blit(img, t::KURA0 + 16, 255);
    Canvas::cutout(&ISHIKIRI_SIDE, ishi_pal).blit(img, t::KURA0 + 17, 255);
    boards(HINOKI_PAL, 407).blit(img, t::KURA0 + 18, 255);
    let saw: &Pal = &[('s', 0xB8BEC8), ('l', 0xDDE2EA), ('h', 0x4A4E58), ('t', 0x8A909A)];
    Canvas::cutout(&ISHIKIRI_SAW, saw).blit(img, t::KURA0 + 19, 255);
    // Le tatara : une argile sombre cerclee de fer ; sa bouche, eteinte puis rougeoyante ; son dessus de fer.
    let tatara_pal: &Pal = &[('j', 0x3A2A22), ('a', 0x5A3E30), ('b', 0x6E4C3A), ('c', 0x86604A)];
    let iron_bands: &Pal = &[('i', 0x2E2C30), ('I', 0x8A8E96)];
    let tatara = wall(tatara_pal, 403).over(&Canvas::cutout(&BANDS, iron_bands));
    tatara.blit(img, t::KURA0 + 14, 255);
    tatara.clone().over(&Canvas::cutout(&TATARA_FRONT, HEARTH_OFF)).blit(img, t::KURA0 + 12, 255);
    tatara.clone().over(&Canvas::cutout(&TATARA_FRONT, HEARTH_ON)).blit(img, t::KURA0 + 13, 255);
    let tatara_top: &Pal = &[('i', 0x2E2C30), ('I', 0x8A8E96), ('a', 0x3E3C42), ('b', 0x55545C), ('k', 0x1E1C20), ('d', 0x0E0C0C)];
    Canvas::tiled(&TATARA_TOP, tatara_top).lock(tatara_top, "iIkd").sprinkle(&["b"], tatara_top, 18, 404).blit(img, t::KURA0 + 15, 255);
    Canvas::tiled(&ANDON, ANDON_OFF).lock(ANDON_OFF, "w").sprinkle(&["q"], ANDON_OFF, 16, 98).blit(img, t::LAMP_OFF, 255);
    Canvas::tiled(&ANDON, ANDON_ON).blit(img, t::LAMP_ON, 255);
    Canvas::tiled(&HANABI, HANABI_PAL).blit(img, t::EXPLOSIVE, 255);
    Canvas::tiled(&FUTON, FUTON_PAL).blit(img, t::BED, 255);
    Canvas::tiled(&FUR, FUR_PAL).sprinkle(&["c", "b"], FUR_PAL, 26, 99).sprinkle(&["a"], FUR_PAL, 20, 100).blit(img, t::WOOL, 255);
    Canvas::tiled(&TORII, TORII_PAL).blit(img, t::ABYSS_PORTAL, 255);
    Canvas::tiled(&MOON_GATE, MOON_PAL).blit(img, t::ZENITH_PORTAL, 255);
    Canvas::tiled(&STEEL, STEEL_PAL).lock(STEEL_PAL, "as").sprinkle(&["c"], STEEL_PAL, 10, 101).blit(img, t::IRON_BLOCK, 255);
    Canvas::tiled(&CACTUS, CACTUS_PAL).blit(img, t::CACTUS, 255);
    seigaiha().blit(img, t::SEIGAIHA, 255);
    puff().blit(img, t::PUFF, 255);
    for stage in 0..4u16 {
        cracks(stage as u32).blit(img, t::CRACK0 + stage, 220);
    }

    // ---- Circuits de reiseki.
    for (tile, map) in [(t::WIRE_DOT, &WIRE_DOT), (t::WIRE_ARM, &WIRE_ARM), (t::WIRE_V, &WIRE_V)] {
        Canvas::icon(map, WIRE_PAL).blit(img, tile, 255);
    }
    Canvas::cutout(&mirrored(&LEVER), LEVER_LIT).blit(img, t::LEVER_ON, 255);
    for on in 0..2u16 {
        let pal = if on == 1 { OFUDA_ON } else { OFUDA_OFF };
        for delay in 0..4u16 {
            // La perle glisse sur sa tringle : un cran par battement de retard.
            let mut c = Canvas::tiled(&OFUDA, pal);
            c.wrap = false;
            let bead = if on == 1 { 0xFFD9_C8FF } else { 0xFFC8_382A };
            for dy in 0..4 {
                for dx in 0..4 {
                    c.set(4 + delay as i32 * 4 + dx, 25 + dy, bead);
                }
            }
            c.blit(img, t::REPEATER0 + on * 4 + delay, 255);
        }
        for sub in 0..2u16 {
            let (white, black) = if on == 1 { (0xFFF6E0, 0x7A4AD0) } else { (0xB8B0A0, 0x3A3050) };
            let lamp = if sub == 1 { 0xE8322A } else { 0x4A3A3A };
            let pal = [('s', 0x565C67), ('k', 0x2A2030), ('w', white), ('b', black), ('f', lamp)];
            Canvas::tiled(&ONMYO, &pal).blit(img, t::COMPARATOR0 + sub * 2 + on, 255);
        }
    }
    Canvas::tiled(&HANKO, HANKO_PAL).blit(img, t::BUTTON, 255);
    boards(CEDAR_PAL, 111).blit(img, t::PLATE, 255);
    let box_side = boards(HINOKI_PAL, 112).over(&Canvas::cutout(&BANDS, KARAKURI_PAL));
    box_side.blit(img, t::PISTON_SIDE, 255);
    box_side.clone().over(&Canvas::cutout(&GEAR, KARAKURI_PAL)).blit(img, t::PISTON_BACK, 255);
    let face = boards(HINOKI_PAL, 113).over(&Canvas::cutout(&FRAME, KARAKURI_PAL));
    face.blit(img, t::PISTON_FACE, 255);
    face.clone().over(&Canvas::cutout(&GLUE, KARAKURI_PAL)).blit(img, t::STICKY_FACE, 255);
    Canvas::tiled(&HOLE, KARAKURI_PAL).blit(img, t::PISTON_OPEN, 255);
    boards(CEDAR_PAL, 114).blit(img, t::PISTON_ARM, 255);
    Canvas::tiled(&DARUMA, DARUMA_PAL).blit(img, t::OBSERVER_FRONT, 255);
    Canvas::tiled(&DARUMA_SIDE, DARUMA_PAL).blit(img, t::OBSERVER_SIDE, 255);
    Canvas::tiled(&DARUMA_BACK, DARUMA_PAL).blit(img, t::OBSERVER_BACK, 255);
    Canvas::tiled(&DARUMA_BACK, DARUMA_LIT).blit(img, t::OBSERVER_BACK_ON, 255);
    Canvas::tiled(&STEEL, REISEKI_PAL).lock(REISEKI_PAL, "as").sprinkle(&["c"], REISEKI_PAL, 14, 115).blit(img, t::VOLT_BLOCK, 255);
    Canvas::tiled(&HIDOKEI, HIDOKEI_DAY).blit(img, t::SUNDIAL_TOP, 255);
    Canvas::tiled(&HIDOKEI, HIDOKEI_NIGHT).blit(img, t::SUNDIAL_NIGHT, 255);
    boards(HINOKI_PAL, 116).blit(img, t::SUNDIAL_SIDE, 255);
    let chest_side = boards(CEDAR_PAL, 117).over(&Canvas::cutout(&BANDS, KARAKURI_PAL));
    chest_side.blit(img, t::DROPPER_SIDE, 255);
    chest_side.clone().over(&Canvas::cutout(&MOUTH, KARAKURI_PAL)).blit(img, t::DROPPER_FRONT, 255);
    chest_side.clone().over(&Canvas::cutout(&LAUNCH, KARAKURI_PAL)).blit(img, t::DISPENSER_FRONT, 255);
    // Artisan karakuri : engrenages sur les flancs, la bouche a l'avant, la grille dessus.
    let artisan = boards(HINOKI_PAL, 119).over(&Canvas::cutout(&BANDS, KARAKURI_PAL));
    artisan.clone().over(&Canvas::cutout(&GEAR, KARAKURI_PAL)).blit(img, t::ARTISAN_SIDE, 255);
    artisan.clone().over(&Canvas::cutout(&MOUTH, KARAKURI_PAL)).blit(img, t::ARTISAN_FRONT, 255);
    boards(HINOKI_PAL, 120).over(&Canvas::cutout(&ARTISAN_GRID, KARAKURI_PAL)).blit(img, t::ARTISAN_TOP, 255);
    rock(img, t::SLAB_SIDE, STONE_PAL, 118);

    // ---- Rails, tremie, tambour, cible, corde.
    Canvas::icon(&RAIL, RAIL_PAL).blit(img, t::RAIL, 255);
    rail_curve().blit(img, t::RAIL_CURVE, 255);
    Canvas::icon(&RAIL_POWERED, RAIL_GOLD_OFF).blit(img, t::POWERED_RAIL, 255);
    Canvas::icon(&RAIL_POWERED, RAIL_GOLD_ON).blit(img, t::POWERED_RAIL_ON, 255);
    Canvas::icon(&RAIL_DETECTOR, RAIL_PAL).blit(img, t::DETECTOR_RAIL, 255);
    Canvas::icon(&RAIL_DETECTOR, RAIL_SEEN).blit(img, t::DETECTOR_RAIL_ON, 255);
    // Rail d'eveil : des rails de fer, un coeur rouge qui s'allume.
    let wake_off: &Pal = &[('w', 0x6B4433), ('I', 0xB6BCC6), ('i', 0x6B727E), ('v', 0x6A1A1E), ('p', 0x86583F)];
    let wake_on: &Pal = &[('w', 0x6B4433), ('I', 0xD8DEE8), ('i', 0x8A919C), ('v', 0xFF4A3A), ('p', 0x86583F)];
    Canvas::icon(&RAIL_POWERED, wake_off).blit(img, t::ACTIVATOR_RAIL, 255);
    Canvas::icon(&RAIL_POWERED, wake_on).blit(img, t::ACTIVATOR_RAIL_ON, 255);
    Canvas::icon(&ROPE, ROPE_PAL).blit(img, t::ROPE, 255);
    boards(CEDAR_PAL, 121).blit(img, t::HOOK, 255);
    Canvas::tiled(&HOLE, KARAKURI_PAL).blit(img, t::HOPPER_TOP, 255);
    boards(HINOKI_PAL, 122).over(&Canvas::cutout(&FRAME, KARAKURI_PAL)).blit(img, t::HOPPER_SIDE, 255);
    Canvas::tiled(&TAIKO, TAIKO_PAL).blit(img, t::NOTE, 255);
    drum_skin().blit(img, t::NOTE_TOP, 255);
    target_face().blit(img, t::TARGET, 255);

    // ---- Ferme et cuisine.
    for stage in 0..4u16 {
        let drop = (3 - stage as usize) * 4;
        Canvas::cutout(&lowered(&SOY_PLANT, drop), if stage == 3 { SOY_RIPE } else { SOY_GREEN }).blit(img, t::SOY0 + stage, 255);
        Canvas::cutout(&lowered(&VINE, (3 - stage as usize) * 2), if stage == 3 { SOY_RIPE } else { SOY_GREEN }).blit(img, t::STEM0 + stage, 255);
        let (sink, pal) = [(8, TEA_PLAIN), (4, TEA_PLAIN), (0, TEA_PLAIN), (0, TEA_READY)][stage as usize];
        Canvas::cutout(&lowered(&TEA_BUSH, sink), pal).blit(img, t::TEA0 + stage, 255);
    }
    Canvas::tiled(&KABOCHA_SIDE, KABOCHA_PAL).blit(img, t::KABOCHA_SIDE, 255);
    kabocha_top().blit(img, t::KABOCHA_TOP, 255);
    Canvas::cutout(&BAMBOO_STALK, BAMBOO_PAL).blit(img, t::BAMBOO, 255);
    // Menuiserie : palissade, echelle de corde, tatami.
    Canvas::tiled(&PALISADE, BAMBOO_PAL).blit(img, t::PALISADE, 255);
    Canvas::cutout(&ROPE_LADDER, LADDER_PAL).blit(img, t::LADDER, 255);
    Canvas::tiled(&TATAMI, TATAMI_PAL).lock(TATAMI_PAL, "hH").sprinkle(&["c"], TATAMI_PAL, 6, 95).blit(img, t::TATAMI, 255);
    boards(CEDAR_PAL, 131).over(&Canvas::cutout(&BANDS, KARAKURI_PAL)).blit(img, t::COMPOST_SIDE, 255);
    let soil: &Pal = &[('a', 0x5A3A28), ('k', 0x4A3320), ('x', 0x6B4A2A)];
    let ripe: &Pal = &[('a', 0x5A3A28), ('k', 0x6B4A2A), ('x', 0xE6EED2)];
    Canvas::tiled(&HOLE, soil).sprinkle(&["x"], soil, 40, 132).blit(img, t::COMPOST_TOP, 255);
    Canvas::tiled(&HOLE, ripe).sprinkle(&["x"], ripe, 70, 133).blit(img, t::COMPOST_FULL, 255);
    let grill = wall(CLAY_PAL, 134).over(&Canvas::cutout(&BANDS, KARAKURI_PAL));
    grill.blit(img, t::SMOKER_SIDE, 255);
    grill.clone().over(&Canvas::cutout(&HEARTH, HEARTH_OFF)).blit(img, t::SMOKER_FRONT, 255);
    grill.clone().over(&Canvas::cutout(&HEARTH, HEARTH_ON)).blit(img, t::SMOKER_ON, 255);
    irori_top(false).blit(img, t::IRORI_TOP, 255);
    irori_top(true).blit(img, t::IRORI_ON, 255);
    boards(CEDAR_PAL, 135).blit(img, t::IRORI_SIDE, 255);

    // ---- Biomes et souterrains.
    let moss = Canvas::tiled(&GRASS, MOSS_PAL).sprinkle(&["c", "b", "a"], MOSS_PAL, 30, 145).sprinkle(&["d"], MOSS_PAL, 12, 146);
    moss.blit(img, t::MOSS, 255);
    let glow: &Pal = &[('g', 0xB8F06A), ('h', 0xECFFB0)];
    moss.clone().sprinkle(&[".g.", "ghg", ".g."], glow, 9, 147).sprinkle(&["g"], glow, 26, 148).blit(img, t::GLOW_MOSS, 255);
    Canvas::cutout(&DRIP, DRIP_PAL).blit(img, t::STALACTITE, 255);
    let upside: Vec<String> = DRIP.iter().rev().map(|r| r.to_string()).collect();
    Canvas::cutout(&upside, DRIP_PAL).blit(img, t::STALAGMITE, 255);
    let slate = rock(img, t::SLATE, SLATE_PAL, 149);
    rock(img, t::BASALT, BASALT_PAL, 154);
    crystal().blit(img, t::CRYSTAL, 255);
    cobweb().blit(img, t::COBWEB, 255);
    lotus().blit(img, t::LOTUS, 255);
    wall(WALL_PAL, 159).over(&Canvas::cutout(&CURSE, CURSE_PAL)).blit(img, t::SPAWNER, 255);
    for (k, (pal, shine)) in [(COAL_PAL, 0.15), (IRON_PAL, 0.6), (GOLD_PAL, 0.9), (DIAMOND_PAL, 1.0), (VOLT_PAL, 0.8)].into_iter().enumerate() {
        ore_on(img, t::SLATE_ORE0 + k as u16, (SLATE_PAL, 149), pal, shine);
    }
    // Minerai de reiseki touche : ses cristaux s'illuminent un moment.
    let volt_lit: &Pal = &[('o', 0xC8A8FF), ('h', 0xFFF4FF), ('k', 0x8A5AE8)];
    ore_on(img, t::VOLT_ORE_LIT, (STONE_PAL, 31), volt_lit, 1.0);
    ore_on(img, t::VOLT_ORE_LIT_SLATE, (SLATE_PAL, 149), volt_lit, 1.0);
    // Plaque d'or, coffre piege (son fermoir rouge), porte de fer (un fusuma d'acier).
    let gold: &Pal = &[('a', 0xA87A1E), ('b', 0xE8B93A), ('c', 0xFFE38A), ('d', 0xC8962A), ('s', 0xB8862A)];
    Canvas::tiled(&STEEL, gold).lock(gold, "as").sprinkle(&["c"], gold, 10, 166).blit(img, t::LIGHT_PLATE, 255);
    let trapped: &Pal = &[('a', 0x3E2A20), ('b', 0x5A3E2E), ('c', 0x74523C), ('i', 0x2A2C33), ('s', 0xC8382A)];
    Canvas::tiled(&TANSU, trapped).lock(trapped, "ais").fibers(color(trapped, 'c'), 16, 3, 7, false, 167).blit(img, t::TRAPPED_CHEST, 255);
    Canvas::cutout(&KAMA_SIDE, KAMA_PAL).blit(img, t::KAMA_SIDE, 255);
    Canvas::tiled(&NORI_SIDE, NORI_PAL).blit(img, t::NORI_BLOCK_SIDE, 255);
    // Nid et su-bako : leur entree, et le miel qui coule quand ils sont pleins.
    let honey = |map: &Map, pal: &Pal| {
        let mut c = Canvas::tiled(map, pal);
        c.wrap = false;
        // Coulures de miel, en pixels du dessin (doubles sur la toile).
        for (x, top, len) in [(3, 7, 5), (6, 7, 3), (10, 7, 6), (12, 7, 2)] {
            for y in 2 * top..2 * (top + len) {
                for dx in 0..2 {
                    c.set(2 * x + dx, y, if y == 2 * (top + len) - 1 { 0xFFF8C85A } else { 0xFFF2A62A });
                }
            }
        }
        c
    };
    Canvas::tiled(&NEST_SIDE, NEST_PAL).blit(img, t::NEST_SIDE, 255);
    Canvas::tiled(&NEST_FRONT, NEST_PAL).blit(img, t::NEST_FRONT, 255);
    honey(&NEST_FRONT, NEST_PAL).blit(img, t::NEST_FRONT_HONEY, 255);
    Canvas::tiled(&NEST_TOP, NEST_PAL).blit(img, t::NEST_TOP, 255);
    Canvas::tiled(&HIVE_SIDE, HIVE_PAL).blit(img, t::HIVE_SIDE, 255);
    Canvas::tiled(&HIVE_FRONT, HIVE_PAL).blit(img, t::HIVE_FRONT, 255);
    honey(&HIVE_FRONT, HIVE_PAL).blit(img, t::HIVE_FRONT_HONEY, 255);
    Canvas::tiled(&HIVE_TOP, HIVE_PAL).blit(img, t::HIVE_TOP, 255);
    Canvas::tiled(&WAX, WAX_PAL).blit(img, t::WAX_BLOCK, 255);
    Canvas::tiled(&NORI_TOP, NORI_PAL).blit(img, t::NORI_BLOCK_TOP, 255);
    Canvas::tiled(&WARA_SIDE, WARA_PAL).blit(img, t::WARA_SIDE, 255);
    Canvas::tiled(&WARA_TOP, WARA_PAL).blit(img, t::WARA_TOP, 255);
    // Akagane (cuivre), minerais bruts et blocs de stockage.
    ore_on(img, t::COPPER_ORE, (STONE_PAL, 31), COPPER_PAL, 0.7);
    ore_on(img, t::SLATE_COPPER_ORE, (SLATE_PAL, 149), COPPER_PAL, 0.7);
    for (tile, pal, seed) in [(t::RAW_IRON_BLOCK, RAW_IRON_PAL, 171), (t::RAW_GOLD_BLOCK, RAW_GOLD_PAL, 172), (t::RAW_COPPER_BLOCK, RAW_COPPER_PAL, 173), (t::COAL_BLOCK, COAL_BLOCK_PAL, 174)] {
        Canvas::tiled(&RAW, pal).sprinkle(&["c"], pal, 12, seed).sprinkle(&["a"], pal, 8, seed + 10).blit(img, tile, 255);
    }
    Canvas::tiled(&STEEL, GOLD_BLOCK_PAL).lock(GOLD_BLOCK_PAL, "as").sprinkle(&["c"], GOLD_BLOCK_PAL, 10, 175).blit(img, t::GOLD_BLOCK, 255);
    Canvas::tiled(&STEEL, DIAMOND_BLOCK_PAL).lock(DIAMOND_BLOCK_PAL, "as").sprinkle(&["c"], DIAMOND_BLOCK_PAL, 10, 176).blit(img, t::DIAMOND_BLOCK, 255);
    // Le gunjo : le minerai dans la pierre et dans l'ardoise, et son bloc aux veines plus sombres.
    ore_on(img, t::GUNJO_ORE, (STONE_PAL, 31), GUNJO_PAL, 0.8);
    ore_on(img, t::SLATE_GUNJO_ORE, (SLATE_PAL, 149), GUNJO_PAL, 0.8);
    // Le maizōkin : des koban dans la pierre et dans l'ardoise.
    stone.clone().over(&Canvas::cutout(&KOBAN_ORE, KOBAN_ORE_PAL)).blit(img, t::MAIZOKIN, 255);
    slate.clone().over(&Canvas::cutout(&KOBAN_ORE, KOBAN_ORE_PAL)).blit(img, t::SLATE_MAIZOKIN, 255);
    daiza_tiles(img);
    fuin_tiles(img);
    shiren_tiles(img);
    Canvas::tiled(&STEEL, GUNJO_BLOCK_PAL).lock(GUNJO_BLOCK_PAL, "as").sprinkle(&["d"], GUNJO_BLOCK_PAL, 30, 177).sprinkle(&["c"], GUNJO_BLOCK_PAL, 12, 178).blit(img, t::GUNJO_BLOCK, 255);
    // L'argile nendo, grise et bleutee, petrie en mottes ; la terre cuite suyaki, cuite sans email.
    plain(0xA1A6B3, 0.06, 22, 181).sprinkle(&[".cc.", "cbbc", ".aa."], &[('a', 0x8D93A2), ('b', 0xA1A6B3), ('c', 0xB4B8C3)], 6, 182).blit(img, t::NENDO, 255);
    fired(0x985E44, 183).blit(img, t::SUYAKI, 255);
    copper_tiles(img);
    metalwork_tiles(img);
    door_tiles(img);
    sign_icons(img);
    chest_and_kabocha_tiles(img);
    dyed_tiles(img);
    bedding_tiles(img);
    banner_tiles(img);
    flower_tiles(img);
    Canvas::cutout(&KAMA_TOP, KAMA_PAL).blit(img, t::KAMA_TOP, 255);

    // ---- Yomi et Takamagahara (tuiles logees a droite des modeles).
    Canvas::tiled(&GRASS, CRIMSON_PAL).sprinkle(&["c", "b", "a"], CRIMSON_PAL, 30, 161).sprinkle(&["d"], CRIMSON_PAL, 14, 162).blit(img, t::CRIMSON_MOSS, 255);
    Canvas::tiled(&SAND, SOUL_PAL).sprinkle(&["a"], SOUL_PAL, 40, 163).sprinkle(&["aa", "a."], SOUL_PAL, 10, 164).sprinkle(&["c"], SOUL_PAL, 24, 165).blit(img, t::SOUL_SAND, 255);
    Canvas::cutout(&FLAME, ONIBI_PAL).blit(img, t::ONIBI, 255);
    Canvas::cutout(&FIRE, FIRE_PAL).blit(img, t::FIRE, 255);
    Canvas::tiled(&STEEL, BONE_PAL).lock(BONE_PAL, "as").sprinkle(&["d"], BONE_PAL, 20, 166).blit(img, t::BONE_BLOCK, 255);
    ore_on(img, t::SATETSU, (ABYSS_PAL, 167), IRON_SAND_PAL, 0.5);
    ore_on(img, t::ABYSS_GOLD, (ABYSS_PAL, 167), GOLD_PAL, 0.9);
    Canvas::tiled(&LEAVES, WISTERIA_PAL).sprinkle(&["cc.", "bcc", ".bb"], WISTERIA_PAL, 10, 172).sprinkle(&[".p.", "pqp", ".p."], WISTERIA_PAL, 6, 173).blit(img, t::WISTERIA, 255);
    veil().blit(img, t::VEIL, 255);
    gateway().blit(img, t::GATEWAY, 255);
    Canvas::item(&LUMP, &item_pal(0x3A4A6A, 0x8FA3D8, 0x1E2A44, 0)).blit(img, items::icon(items::TAMA_SHARD), 255);
    Canvas::item(&ROBE, ROBE_PAL).blit(img, items::icon(items::HAGOROMO), 255);
    Canvas::item(&ORB, &item_pal(0xF7B8A0, 0xFFE0D0, 0xE0806A, 0)).blit(img, items::icon(items::PEACH), 255);

    // ---- Villages et sanctuaires.
    boards(VERMILION_PAL, 181).blit(img, t::VERMILION, 255);
    Canvas::item(&KOBAN, &item_pal(0xE8B93A, 0xFFE38A, 0xA87A1E, 0)).blit(img, items::icon(items::KOBAN), 255);
    Canvas::item(&WASHI, &item_pal(0xF4EEDC, 0xFFFFFF, 0xD8CDB0, 0)).blit(img, items::icon(items::WASHI), 255);
    Canvas::item(&BOOK, &item_pal(0x2E3F7A, 0x1C2852, 0x22305E, 0xF2EEE4)).blit(img, items::icon(items::BOOK), 255);
    Canvas::item(&MAKIMONO, &item_pal(0x8A4AC8, 0xC69AF0, 0x5E2E94, 0)).blit(img, items::icon(items::MAKIMONO), 255);

    // ---- Plantes et objets poses : fond transparent.
    for stage in 0..4u16 {
        let drop = (3 - stage as usize) * 4;
        let rice = if stage == 3 { RICE_RIPE } else { RICE_GREEN };
        Canvas::cutout(&lowered(&RICE, drop), rice).blit(img, t::WHEAT0 + stage, 255);
        let daikon = if stage == 3 { DAIKON_RIPE } else { DAIKON_LEAF };
        Canvas::cutout(&lowered(&DAIKON, drop), daikon).blit(img, t::CARROT0 + stage, 255);
    }
    for (tile, map, pal) in [
        (t::TORCH, &BONBORI, BONBORI_PAL),
        (t::SIGTORCH_ON, &BONBORI, SIGNAL_ON),
        (t::SIGTORCH_OFF, &BONBORI, SIGNAL_OFF),
        (t::WIRE, &WIRE, WIRE_PAL),
        (t::LEVER, &LEVER, LEVER_PAL),
        (t::TALLGRASS, &SUSUKI, SUSUKI_PAL),
        (t::FLOWER, &HIGANBANA, HIGANBANA_PAL),
        (t::SATOKIBI, &SATOKIBI, SATOKIBI_PAL),
        (t::SHIITAKE, &SHIITAKE, SHIITAKE_PAL),
        (t::BENITENGU, &BENITENGU, BENITENGU_PAL),
        (t::CACTUS_FLOWER, &CACTUS_FLOWER, CACTUS_FLOWER_PAL),
        (t::KOMBU, &KOMBU, KOMBU_PAL),
        (t::AMAMO, &AMAMO_SHORT, AMAMO_PAL),
        (t::AMAMO + 1, &AMAMO_LOW, AMAMO_PAL),
        (t::AMAMO + 2, &AMAMO_HIGH, AMAMO_PAL),
        (t::UMIGAME_EGG, &UMIGAME_EGG0, UMIGAME_EGG_PAL),
        (t::UMIGAME_EGG + 1, &UMIGAME_EGG1, UMIGAME_EGG_PAL),
        (t::UMIGAME_EGG + 2, &UMIGAME_EGG2, UMIGAME_EGG_PAL),
        (t::GAMA_TAMAGO, &GAMA_TAMAGO, GAMA_TAMAGO_PAL),
        (t::BAKU_TAMAGO + 0, &BAKU_EGG_SIDE0, BAKU_EGG_PAL),
        (t::BAKU_TAMAGO + 1, &BAKU_EGG_TOP0, BAKU_EGG_PAL),
        (t::BAKU_TAMAGO + 2, &BAKU_EGG_SIDE1, BAKU_EGG_PAL),
        (t::BAKU_TAMAGO + 3, &BAKU_EGG_TOP1, BAKU_EGG_PAL),
        (t::BAKU_TAMAGO + 4, &BAKU_EGG_SIDE2, BAKU_EGG_PAL),
        (t::BAKU_TAMAGO + 5, &BAKU_EGG_TOP2, BAKU_EGG_PAL),
        (t::BONSHO, &BONSHO_SIDE, BONSHO_PAL),
        (t::BONSHO + 1, &BONSHO_TOP, BONSHO_PAL),
        (t::SUN, &SUN, SUN_PAL),
        (t::MOON, &MOON, MOON_DISC_PAL),
    ] {
        Canvas::cutout(map, pal).blit(img, tile, 255);
    }

    // ---- Icones de l'interface.
    hud_icon(img, t::ARMOR, &CUIRASS, CUIRASS_PAL);
    hud_icon(img, t::ARMOR_EMPTY, &CUIRASS, CUIRASS_EMPTY_PAL);
    hud_icon(img, t::HEART, &HEART, HEART_PAL);
    hud_icon(img, t::HEART_EMPTY, &HEART, HEART_EMPTY_PAL);
    hud_icon(img, t::HEART_POISON, &HEART, HEART_POISON_PAL);
    hud_icon(img, t::HEART_WITHER, &HEART, HEART_WITHER_PAL);
    hud_icon(img, t::HEART_GOLD, &HEART, HEART_GOLD_PAL);
    hud_icon(img, t::FOOD, &ONIGIRI, ONIGIRI_PAL);
    hud_icon(img, t::FOOD_EMPTY, &ONIGIRI, ONIGIRI_EMPTY_PAL);
    hud_icon(img, t::BUBBLE, &BUBBLE, BUBBLE_PAL);

    // ---- Outils : cinq formes, quatre matieres.
    let tiers = [(0xB8935B, 0xDDBB82), (0x8A919C, 0xB6BCC6), (0xC8CED8, 0xF2F4F8), (0x4FD6CF, 0xB8F5EE)];
    for (kind, map) in [&PICKAXE, &AXE, &SHOVEL, &KATANA, &HOE].into_iter().enumerate() {
        for (tier, (head, light)) in tiers.into_iter().enumerate() {
            let pal = [('k', 0x1E1830), ('h', head), ('l', light), ('s', 0x86583F), ('g', 0xE8B93A)];
            Canvas::item(map, &pal).blit(img, t::ITEM_TOOLS + (kind * 4 + tier) as u16, 255);
        }
    }

    // ---- Autres objets : (objet, forme, teinte, reflet, ombre, contenu).
    let list: [(u16, &Map, u32, u32, u32, u32); 32] = [
        (items::STICK, &STICK, 0x86583F, 0xB07A56, 0x5A3A28, 0),
        (items::COAL, &LUMP, 0x33363E, 0x5A5E6A, 0x1C1D22, 0),
        (items::IRON_INGOT, &INGOT, 0xC8CED8, 0xF2F4F8, 0x8E96A4, 0),
        (items::GOLD_INGOT, &INGOT, 0xE8B93A, 0xFFE38A, 0xA87A1E, 0),
        (items::DIAMOND, &GEM, 0x4FD6CF, 0xB8F5EE, 0x2B8E8A, 0),
        (items::VOLT_DUST, &DUST, 0x9A6AE8, 0xD9C8FF, 0x5A3AA0, 0),
        (items::SEEDS, &DUST, 0xE2D9B0, 0xF7F0D0, 0xB0A478, 0),
        (items::WHEAT_ITEM, &SHEAF, 0, 0, 0, 0),
        (items::BREAD, &RICE_BALL, 0, 0, 0, 0),
        (items::CARROT_ITEM, &RADISH, 0, 0, 0xD8D2C4, 0),
        (items::RAW_MEAT, &MEAT, 0xD85A66, 0xF2A0A8, 0x9A3440, 0),
        (items::COOKED_MEAT, &MEAT, 0xA8643A, 0xD09A6A, 0x6E3E22, 0),
        (items::LEATHER, &HIDE, 0xA8643A, 0xD09A6A, 0x6E3E22, 0),
        (items::FEATHER, &FEATHER, 0, 0xC4CDE2, 0, 0),
        (items::EGG, &ORB, 0xF2EAD8, 0xFFFFFF, 0xC8BEA6, 0),
        (items::STRING, &THREAD, 0, 0, 0, 0),
        (items::BONE, &BONE, 0, 0, 0, 0),
        (items::ROTTEN, &MEAT, 0xB8322A, 0xE86A4A, 0x6A1A1E, 0),
        (items::SPORE, &DUST, 0xF7E3A6, 0xFFF6D0, 0xC8A85A, 0),
        (items::PEARL, &ORB, 0x8FA3D8, 0xE4ECFF, 0x4A5C9A, 0),
        (items::EMBER_CRYSTAL, &GEM, 0xF08A24, 0xFFD95A, 0xB8320E, 0),
        (items::HONOO_BO, &STICK, 0xE8701E, 0xFFD95A, 0xB8320E, 0),
        (items::HONOO_KONA, &DUST, 0xF0A02A, 0xFFE07A, 0xB8620E, 0),
        (items::BUCKET, &PAIL, 0xB07A56, 0xD0A070, 0x7A5038, 0x5A3A28),
        (items::WATER_BUCKET, &PAIL, 0xB07A56, 0xD0A070, 0x7A5038, 0x3F86D6),
        (items::LAVA_BUCKET, &PAIL, 0xB07A56, 0xD0A070, 0x7A5038, 0xF08A24),
        (items::LIGHTER, &STRIKER, 0xC8CED8, 0xF2F4F8, 0x565C67, 0),
        (items::APPLE, &ORB, 0xD8322A, 0xFF9A8A, 0x8A1E1E, 0),
        (items::FLINT, &LUMP, 0x565C67, 0x8A919C, 0x33363E, 0),
        (items::WYRM_HEART, &ORB, 0x4FD6CF, 0xE4FFFA, 0x2B7E9A, 0),
        (items::ARROW, &ARROW, 0xC8CED8, 0, 0, 0),
        (items::CART, &CART_ICON, 0xB07A56, 0xD0A070, 0x7A5038, 0),
    ];
    for (id, map, x, light, dark, content) in list {
        Canvas::item(map, &item_pal(x, light, dark, content)).blit(img, items::icon(id), 255);
    }
    // Le seau de konayuki : un seau plein de neige poudreuse.
    Canvas::item(&PAIL, &item_pal(0xB07A56, 0xD0A070, 0x7A5038, 0xEEF4FA)).blit(img, items::icon(shared::kori::KONAYUKI_BUCKET), 255);

    // ---- Cuisine et ferme : (objet, forme, teinte, reflet, ombre, contenu).
    let (wood, wood_l, wood_d) = (0x86583F, 0xB07A56, 0x5A3A28);
    let more: [(u16, &Map, u32, u32, u32, u32); 25] = [
        (items::COOKED_RICE, &BOWL, wood, wood_l, wood_d, 0xF2EEE4),
        (items::MISO_SOUP, &BOWL, wood, wood_l, wood_d, 0xC9853A),
        (items::KINOKO_JIRU, &BOWL, wood, wood_l, wood_d, 0x8E5A34),
        (items::NABE, &BOWL, 0x3E3A44, 0x6B727E, 0x1E1830, 0xB8322A),
        (items::GREEN_TEA, &BOWL, 0xE6E6E6, 0xFFFFFF, 0xA8A8B0, 0x8AB84A),
        (items::BOWL, &BOWL, wood, wood_l, wood_d, 0x3A2618),
        (items::SOY_BEANS, &POD, 0xC9B56C, 0xE2D9B0, 0x9C8A4A, 0),
        (items::EDAMAME, &POD, 0x6FAE4A, 0x9AD06A, 0x3E6A2A, 0),
        (items::TOFU, &INGOT, 0xF2EEE4, 0xFFFFFF, 0xC8BEA6, 0),
        (items::TAMAGOYAKI, &INGOT, 0xF2C84A, 0xFFE38A, 0xC8962A, 0),
        (items::NORI, &INGOT, 0x2A3A2A, 0x3E5A3E, 0x1A241A, 0),
        (items::RAW_BIRD, &MEAT, 0xF2B8A8, 0xFFD8CC, 0xC88878, 0),
        (items::YAKITORI, &MEAT, 0xC8843A, 0xE8B06A, 0x8A5422, 0),
        (items::RAW_FISH, &FISH, 0x6FA0C8, 0xB8D8F0, 0x3E6A94, 0),
        (items::COOKED_FISH, &FISH, 0xC8A070, 0xE8C89A, 0x8A6238, 0),
        (items::FUGU, &FISH, 0xE8C84A, 0xFFF0A0, 0xA8862A, 0),
        (items::SUSHI, &NIGIRI, 0xF08A6A, 0xFFB8A0, 0xC85A3E, 0),
        (items::DRIED_TEA, &DUST, 0x5A6A2A, 0x8A9A4A, 0x3A4A1A, 0),
        (items::KABOCHA_SLICE, &WEDGE, 0xF0A030, 0xFFD070, 0x2F6B3A, 0),
        (items::ROAST_KABOCHA, &WEDGE, 0xC87A22, 0xE8A84A, 0x4A3A1A, 0),
        (items::KABOCHA_SEEDS, &DUST, 0xE8E0C0, 0xFFF8E0, 0xB8AC84, 0),
        (items::FERTILIZER, &DUST, 0xE6E6E6, 0xFFFFFF, 0xA8A8B0, 0),
        (items::BENTO, &BENTO_BOX, 0xC8843A, 0xE8B06A, 0x8A5422, 0),
        (items::SHEARS, &SCISSORS, 0, 0, 0, 0),
        (items::FISHING_ROD, &ROD, 0, 0, 0, 0),
    ];
    for (id, map, x, light, dark, content) in more {
        Canvas::item(map, &item_pal(x, light, dark, content)).blit(img, items::icon(id), 255);
    }
    Canvas::item(&LEAF, LEAF_PAL).blit(img, items::icon(items::TEA_LEAF), 255);

    // ---- Outils de tamahagane (acier bleu nuit) et armes.
    let steel = [('k', 0x1E1830), ('h', 0x3A4A6A), ('l', 0x8FA3D8), ('s', 0x5A3A28), ('g', 0xE8B93A)];
    for (kind, map) in [&PICKAXE, &AXE, &SHOVEL, &KATANA, &HOE].into_iter().enumerate() {
        Canvas::item(map, &steel).blit(img, t::ITEM_TOOLS + 20 + kind as u16, 255);
    }
    let arms = [('k', 0x1E1830), ('h', 0xC8CED8), ('l', 0xF2F4F8), ('s', 0x86583F), ('g', 0xE8B93A), ('w', 0xF2EEE4), ('r', 0xC8382A)];
    let club = [('k', 0x1E1830), ('h', 0x565C67), ('l', 0x8A919C), ('s', 0x86583F), ('g', 0xC8CED8)];
    for (id, map) in [(items::YUMI, &YUMI), (items::YARI, &YARI), (items::NAGINATA, &NAGINATA), (items::TANTO, &TANTO), (items::KUNAI, &KUNAI), (items::SHIELD, &TATE)] {
        Canvas::item(map, &arms).blit(img, items::icon(id), 255);
    }
    Canvas::item(&TETSUBO, &club).blit(img, items::icon(items::TETSUBO), 255);
    Canvas::item(&INGOT, &item_pal(0x3A4A6A, 0x8FA3D8, 0x1E2A44, 0)).blit(img, items::icon(items::TAMAHAGANE), 255);
    moon_phases(img);
}


/// Les phases de la lune, tirees de la pleine lune : gibbeuse, quartier, croissant, eclaires a droite (la
/// lune qui croit ; le ciel les retourne pour celle qui decroit). Ce qui n'est pas eclaire reste a peine
/// visible.
fn moon_phases(img: &mut Img) {
    use crate::atlas::{AT, TILE};
    let at = |t: u16| ((t as usize % 32) * TILE, (t as usize / 32) * TILE);
    let (sx, sy) = at(t::MOON);
    let src: Vec<[u8; 4]> = (0..TILE * TILE)
        .map(|i| {
            let (x, y) = (sx + i % TILE, sy + i / TILE);
            let o = (y * AT + x) * 4;
            [img.0[o], img.0[o + 1], img.0[o + 2], img.0[o + 3]]
        })
        .collect();
    // Le disque : la boite des pixels visibles de la pleine lune.
    let seen: Vec<(usize, usize)> = (0..TILE * TILE).filter(|i| src[*i][3] > 0).map(|i| (i % TILE, i / TILE)).collect();
    let (x0, x1) = (seen.iter().map(|p| p.0).min().unwrap_or(0) as f32, seen.iter().map(|p| p.0).max().unwrap_or(TILE - 1) as f32);
    let (y0, y1) = (seen.iter().map(|p| p.1).min().unwrap_or(0) as f32, seen.iter().map(|p| p.1).max().unwrap_or(TILE - 1) as f32);
    let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, ((x1 - x0) / 2.0).max(1.0), ((y1 - y0) / 2.0).max(1.0));
    for (tile, edge) in [(t::MOON_GIBBOUS, -0.5f32), (t::MOON_QUARTER, 0.0), (t::MOON_CRESCENT, 0.55)] {
        let (dx, dy) = at(tile);
        for i in 0..TILE * TILE {
            let (x, y) = (i % TILE, i / TILE);
            let mut c = src[i];
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let lit = u > edge * (1.0 - v * v).max(0.0).sqrt();
            if !lit {
                c = [c[0] / 8, c[1] / 8, c[2] / 7, c[3] / 3];
            }
            img.set_px(dx + x, dy + y, c);
        }
    }
}
#[cfg(test)]
mod tests {
    /// G38 : les seize medaillons d'Arita, quatre carreaux tournes chacun, dans une image (a regarder).
    #[test]
    #[ignore]
    fn dump_arita() {
        use super::N;
        let (m, k) = (2 * N, 3usize);
        let w = 4 * m * k;
        let mut out = vec![0u8; w * w * 4];
        for c in 0..16usize {
            let px = &super::arita(c).px;
            let (ox, oy) = ((c % 4) * m, (c / 4) * m);
            for y in 0..m {
                for x in 0..m {
                    // Le coin du medaillon au centre : chaque quart est le carreau tourne.
                    let (tx, ty) = (x % N, y % N);
                    let (sx, sy) = match (x < N, y < N) {
                        (true, true) => (tx, ty),
                        (false, true) => (N - 1 - ty, tx),
                        (false, false) => (N - 1 - tx, N - 1 - ty),
                        (true, false) => (ty, N - 1 - tx),
                    };
                    let v = px[sy * N + sx];
                    for j in 0..k {
                        for i in 0..k {
                            let o = (((oy + y) * k + j) * w + (ox + x) * k + i) * 4;
                            out[o..o + 4].copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
                        }
                    }
                }
            }
        }
        let png = crate::assets::encode_png(&out, w as u32, w as u32).unwrap();
        std::fs::write("/Volumes/Dev/atelier-epicube/arita.png", png).unwrap();
    }

    /// E2d : les glaces tassee et bleue sont peintes, bleutees pour les glaces, et rien ne les efface.
    #[test]
    fn the_new_ices_are_painted() {
        use shared::blocks::t;
        let mut img = crate::atlas::build();
        let _ = crate::models::build(&mut img);
        let _ = crate::items3d::build(&mut img);
        let (at, tl) = (crate::atlas::AT, crate::atlas::TILE);
        let px = |tile: u16| {
            let (page, k) = (tile as usize / 1024, tile as usize % 1024);
            let (ox, oy) = ((k % 32) * tl, (k / 32) * tl);
            let i = ((page * at + oy + tl / 2) * at + ox + tl / 2) * 4;
            [img.0[i], img.0[i + 1], img.0[i + 2], img.0[i + 3]]
        };
        for tile in [t::ASSHUKU, t::AOGORI, t::KONAYUKI, t::KONAYUKI_BUCKET_ICON, t::MAIZOKIN, t::SLATE_MAIZOKIN, t::DAIZA, t::DAIZA + 1, t::DAIZA + 2, t::DAIZA + 3, t::RYUJIN_ME_ICON, t::FUIN, t::FUIN + 1, t::SHIREN, t::SHIREN + 4, t::HOKO, t::HOKO + 6, t::KAKU, t::KAGI_ICON, t::KAGI_ICON + 1] {
            assert!(px(tile)[3] > 0, "tuile {tile} vide");
        }
        // La neige poudreuse est presque blanche.
        assert!(px(t::KONAYUKI)[..3].iter().all(|c| *c > 200), "{:?}", px(t::KONAYUKI));
        assert_eq!(shared::items::icon(shared::kori::KONAYUKI_BUCKET), t::KONAYUKI_BUCKET_ICON);
        assert_eq!(shared::items::icon(shared::jingu::RYUJIN_ME), t::RYUJIN_ME_ICON);
        // Le dessus garni montre la pupille de l'oeil, le vide la laque noire.
        assert_ne!(px(t::DAIZA + 2), px(t::DAIZA + 1));
        for tile in [t::ASSHUKU, t::AOGORI] {
            let p = px(tile);
            assert!(p[2] > p[0], "tuile {tile} pas bleue : {p:?}");
        }
    }
}

// ---------------------------------------------------------------- Yomi (E8a)

/// Le champignon kurenai : un chapeau rouge pique de jaune, un pied pale ; l'asagi, sarcelle pique d'orange.
const YOMI_FUNGUS: Map = [
    "................",
    "................",
    "................",
    ".....cccccc.....",
    "...ccsccccscc...",
    "..cccccccccccc..",
    "..ccsccccsccdc..",
    "...ddccccccdd...",
    ".....dd..dd.....",
    ".......pp.......",
    ".......pp.......",
    "......ppqp......",
    ".......pp.......",
    ".......pq.......",
    "......pppp......",
    "................",
];
/// Les racines : des brins qui montent du sol et se courbent.
const YOMI_ROOTS: Map = [
    "................",
    "................",
    "....r.......r...",
    "...r.....r...r..",
    "...r....r....r..",
    "....r...r...r...",
    "....r...r...r...",
    ".r..rr..r..rr...",
    "..r..r..r..r..r.",
    "..r..r.rr..r..r.",
    "..rr.r.r...r.rr.",
    "...r.rrr..rr.r..",
    "...rr.rr..r.rr..",
    "....r.rr.rr.r...",
    "....rrrrrrrrr...",
    "................",
];
/// Les pousses de Yomi : de courtes pointes sarcelle.
const YOMI_SPROUTS: Map = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..s.........s...",
    "..s...s.....s...",
    ".ss...s..s..ss..",
    ".s...ss..s...s..",
    ".s..s.s..ss..s..",
    "ss..s.s.s.s.ss..",
    "s..ss.ss..s..s.s",
    "s.ss..s...ss.s.s",
    "................",
];
/// La liane qui pend (ou monte) : son bout, son corps.
const YOMI_VINE_TIP: Map = [
    "...v.....v...v..",
    "...v.....vv..v..",
    "..vv......v..vv.",
    "..v......vv...v.",
    "..vl.....v...lv.",
    "...v.....vl...v.",
    "...vv.....v...v.",
    "....v.....v..vv.",
    "...lv....vv..v..",
    "....v....l...v..",
    "....l.........l.",
    "................",
    "................",
    "................",
    "................",
    "................",
];
const YOMI_VINE: Map = [
    "...v.....v...v..",
    "...v.....vv..v..",
    "..vv......v..vv.",
    "..v......vv...v.",
    "..vl.....v...lv.",
    "...v.....vl...v.",
    "...vv.....v...v.",
    "....v.....v..vv.",
    "...lv....vv..v..",
    "...v.....v...v..",
    "..vv.....vv..vl.",
    "..v.......v...v.",
    "..v......lv...v.",
    "..vv......v..vv.",
    "...v.....vv..v..",
    "...v.....v...v..",
];
/// L'eclat de sekiei : un cristal blanc, ses faces.
const SEKIEI_SHARD: Map = [
    "................",
    "................",
    "..........kk....",
    ".........kwwk...",
    "........kwhwk...",
    ".......kwhwwk...",
    "......kwhwwk....",
    ".....kwwhwk.....",
    "....kwwwwk......",
    "...kwwgwk.......",
    "..kwwggk........",
    "..kwggk.........",
    "...kkk..........",
    "................",
    "................",
    "................",
];

/// Les tuiles des blocs de Yomi (`shared::yomi::tile`) et des familles du sekiei et du basalte.
fn yomi_tiles(img: &mut Img) {
    use shared::woods as w;
    let rock = Canvas::tiled(&STONE, ABYSS_PAL).sprinkle(&["c"], ABYSS_PAL, 26, 1167).sprinkle(&["a"], ABYSS_PAL, 20, 1168).sprinkle(&["cc", "c."], ABYSS_PAL, 5, 1169).sprinkle(&["d"], ABYSS_PAL, 10, 1170);
    // La mousse asagi ; les flancs des deux mousses, la roche frangee.
    const ASAGI_MOSS: &Pal = &[('a', 0x0E4A46), ('b', 0x16645E), ('c', 0x1F8A7E), ('d', 0x34B8A4)];
    Canvas::tiled(&GRASS, ASAGI_MOSS).sprinkle(&["c", "b", "a"], ASAGI_MOSS, 30, 1161).sprinkle(&["d"], ASAGI_MOSS, 14, 1162).blit(img, t::YOMI0, 255);
    rock.clone().over(&Canvas::cutout(&CAP, &[('g', 0x8E1E2A), ('h', 0xB42E34), ('d', 0x6A1420)])).blit(img, t::YOMI0 + 1, 255);
    rock.clone().over(&Canvas::cutout(&CAP, &[('g', 0x16645E), ('h', 0x1F8A7E), ('d', 0x0E4A46)])).blit(img, t::YOMI0 + 2, 255);
    // La terre des ames : une terre brune et sombre ou affleurent des visages.
    plain(0x4A3A30, 0.14, 40, 1171).sprinkle(&["a.a", "...", ".a."], &[('a', 0x2A201A)], 5, 1172).blit(img, t::YOMI0 + 3, 255);
    // Le chōchin-take : une lanterne de papier orange, ses cotes sombres, sa lumiere qui perce.
    drawn(true, |x, y| {
        let rib = (x as i32 % 8 == 0) || (y as i32 % 11 == 0);
        let glow = shared::util::hash(x as i32 / 2, y as i32 / 2, 0, 1173) % 9 == 0;
        0xFF00_0000 | if rib { 0xB45A24 } else if glow { 0xFFE4A0 } else { tone(0xF0A048, 1.0 + ((shared::util::hash(x as i32, y as i32, 0, 1174) & 7) as f32 - 3.5) * 0.02) }
    })
    .blit(img, t::YOMI0 + 4, 255);
    Canvas::cutout(&YOMI_SPROUTS, &[('s', 0x1F8A7E)]).blit(img, t::YOMI0 + 5, 255);
    // Le minerai de sekiei : des eclats blancs dans la roche de Yomi.
    rock.clone().over(&Canvas::cutout(&ORE, &[('o', 0xE8E2DA), ('h', 0xFFFFFF), ('k', 0xB8ACA4)])).blit(img, t::YOMI0 + 6, 255);
    Canvas::item(&SEKIEI_SHARD, &[('k', 0x8A8280), ('w', 0xEEE8E2), ('h', 0xFFFFFF), ('g', 0xCFC6C0)]).blit(img, shared::yomi::SEKIEI_ICON, 255);
    // Les blocs de reishi (les chapeaux), les champignons, les racines, les lianes de chaque tige.
    for (e, base, light, dark, spot, stem) in [(w::KURENAI, 0x8A1A1E, 0xB02A2C, 0x5E0E14, 0xF0C040, 0xE8D8C0), (w::ASAGI, 0x167A72, 0x22A496, 0x0C4E48, 0xF08A30, 0xD8E0D0)] {
        drawn(true, move |x, y| {
            let bump = shared::util::hash(x as i32 / 3, y as i32 / 3, e as i32, 1180) % 5;
            let fine = ((shared::util::hash(x as i32, y as i32, e as i32, 1181) & 7) as f32 - 3.5) * 0.03;
            0xFF00_0000 | tone(match bump { 0 => light, 1 => dark, _ => base }, 1.0 + fine)
        })
        .blit(img, w::tile_of(e, w::T_LEAVES), 255);
        Canvas::cutout(&YOMI_FUNGUS, &[('c', base), ('d', dark), ('s', spot), ('p', stem), ('q', tone(stem, 0.85))]).blit(img, w::tile_of(e, w::T_SAPLING), 255);
        Canvas::cutout(&YOMI_ROOTS, &[('r', light)]).blit(img, w::tile_of(e, w::T_MOSAIC), 255);
        let vine: &Pal = &[('v', light), ('l', if e == w::KURENAI { 0xF07050 } else { 0x7AF0D8 })];
        // La nejire-zuru monte : son bout est en haut.
        let tip: Vec<&str> = if e == w::KURENAI { YOMI_VINE_TIP.to_vec() } else { YOMI_VINE_TIP.iter().rev().copied().collect() };
        Canvas::cutout(&tip, vine).blit(img, w::tile_of(e, w::T_ORANGE), 255);
        Canvas::cutout(&YOMI_VINE, vine).blit(img, w::tile_of(e, w::T_GOLD), 255);
    }
    // Le sekiei : un blanc laiteux a peine veine ; sculpte, en pilier, en briques ; le basalte poli et lisse.
    let at = |k: u16| t::ISHI0 + k;
    let grain = |x: f32, y: f32, seed: u32| ((shared::util::hash(x as i32, y as i32, 0, seed) & 7) as f32 - 3.5) * 0.012;
    const QUARTZ: u32 = 0xECE6DE;
    for (k, seed) in [(439u16, 1190u32), (440, 1191), (441, 1192)] {
        drawn(true, move |x, y| 0xFF00_0000 | tone(QUARTZ, 1.0 + grain(x, y, seed))).blit(img, at(k), 255);
    }
    let n = N as f32;
    drawn(true, move |x, y| {
        let ring = (x - n * 0.5 + 0.5).abs().max((y - n * 0.5 + 0.5).abs());
        let k = if ring > n * 0.5 - 1.5 || (ring > n * 0.3 - 1.0 && ring < n * 0.3 + 1.0) { 0.82 } else { 1.0 };
        0xFF00_0000 | tone(QUARTZ, k + grain(x, y, 1193))
    })
    .blit(img, at(442), 255);
    drawn(true, move |x, y| {
        let band = y < 2.0 || y > n - 3.0 || (y > n * 0.5 - 2.0 && y < n * 0.5 + 1.0) || ((y > 6.0 && y < n - 7.0) && (x < 2.0 || x > n - 3.0));
        0xFF00_0000 | tone(QUARTZ, if band { 0.8 } else { 1.0 } + grain(x, y, 1194))
    })
    .blit(img, at(443), 255);
    drawn(true, move |x, y| {
        let ring = (x - n * 0.5 + 0.5).abs().max((y - n * 0.5 + 0.5).abs());
        0xFF00_0000 | tone(QUARTZ, if (ring / 3.0) as i32 % 2 == 1 { 0.9 } else { 1.0 } + grain(x, y, 1195))
    })
    .blit(img, at(444), 255);
    drawn(true, move |x, y| {
        let u = x % 8.0;
        0xFF00_0000 | tone(QUARTZ, if u < 1.0 { 0.84 } else if u > 6.5 { 1.04 } else { 1.0 } + grain(x, y, 1196))
    })
    .blit(img, at(445), 255);
    drawn(true, move |x, y| {
        let row = (y / 8.0).floor() as i32;
        let shift = if row % 2 == 0 { 0.0 } else { 8.0 };
        let (u, v) = ((x + shift) % 16.0, y % 8.0);
        0xFF00_0000 | tone(QUARTZ, if u < 1.0 || v < 1.0 { 0.8 } else { 1.0 } + grain(x, y, 1197))
    })
    .blit(img, at(446), 255);
    const BASALT: u32 = 0x4A4A50;
    drawn(true, move |x, y| {
        let ring = (x - n * 0.5 + 0.5).abs().max((y - n * 0.5 + 0.5).abs());
        0xFF00_0000 | tone(BASALT, if ring > n * 0.5 - 1.5 { 0.7 } else if (ring / 4.0) as i32 % 2 == 1 { 0.92 } else { 1.04 } + grain(x, y, 1198) * 3.0)
    })
    .blit(img, at(447), 255);
    drawn(true, move |x, y| {
        let u = x % 6.0;
        0xFF00_0000 | tone(BASALT, if u < 1.0 { 0.78 } else { 1.0 } + grain(x, y, 1199) * 3.0)
    })
    .blit(img, at(448), 255);
    plain(0x48484C, 0.08, 30, 1200).blit(img, at(449), 255);
}

// ---------------------------------------------------------------- blocs dessines par formules

/// Les blocs les plus vus (herbe, terre, pierre, sable, gravier, pavés, neige, minerais, bois, planches,
/// feuillages), dessines par des formules plutot qu'agrandis d'un dessin en 16 : des formes groupees (mottes,
/// cailloux, facettes, planches, plaques d'ecorce, bouquets de feuilles), chacune eclairee d'en haut a gauche, et
/// des fissures plus sombres. Les formules se calculent a toute resolution : 32 pour l'atlas du jeu, 64 et 128 pour
/// les textures fines (`texres`), ou elles ajoutent leurs propres details (brins plus fins, grains, sous-facettes).
///
/// Chaque dessin part d'un « relief » (une valeur par pixel) ; les couleurs de l'ancien dessin y sont reparties par
/// ordre de clarte, chacune en meme proportion : la couleur moyenne du bloc ne change pas (la teinte des pays et la
/// couleur des cartes ezu restent justes). Quelques pixels plus sombres (fissures, joints) et plus clairs (aretes)
/// s'y ajoutent, a parts egales. Chaque dessin a aussi sa hauteur (0 au fond d'une fissure, 1 au sommet d'une
/// bosse) et sa brillance (les minerais) : le shader en tire le relief des blocs.
pub mod natif {
    use super::{hash, tone, Canvas, Pal, N};

    /// Les unites du dessin : 32 de cote, quelle que soit la resolution.
    const A: f32 = N as f32;

    /// Un dessin a une resolution donnee : ses couleurs (0xAARRGGBB, 0 transparent), sa hauteur et sa brillance.
    #[derive(Clone)]
    pub struct Art {
        pub res: usize,
        pub px: Vec<u32>,
        pub h: Vec<u8>,
        pub shine: Vec<u8>,
    }

    impl Art {
        fn new(res: usize) -> Art {
            Art { res, px: vec![0; res * res], h: vec![0; res * res], shine: vec![0; res * res] }
        }

        /// Le dessin de 32 pixels de cote, pour l'atlas du jeu.
        pub fn canvas(&self) -> Canvas {
            assert_eq!(self.res, N);
            Canvas { px: self.px.clone(), wrap: true, locked: Vec::new() }
        }

        /// Un dessin pose par-dessus : ses pixels opaques remplacent ceux-ci (couleur, hauteur, brillance).
        pub fn over(mut self, top: &Art) -> Art {
            for i in 0..self.px.len() {
                if top.px[i] != 0 {
                    (self.px[i], self.h[i], self.shine[i]) = (top.px[i], top.h[i], top.shine[i]);
                }
            }
            self
        }

        /// L'opacite de chaque pixel plein (254 marque la bordure d'herbe que la teinte du pays colore).
        pub fn alpha(mut self, a: u8) -> Art {
            for p in &mut self.px {
                if *p != 0 {
                    *p = (*p & 0xFF_FFFF) | ((a as u32) << 24);
                }
            }
            self
        }

        /// Le dessin couche (l'ecorce d'une buche couchee) : ses lignes deviennent ses colonnes.
        pub fn turned(&self) -> Art {
            let n = self.res;
            let mut out = Art::new(n);
            for y in 0..n {
                for x in 0..n {
                    let (i, j) = (y * n + x, x * n + y);
                    (out.px[i], out.h[i], out.shine[i]) = (self.px[j], self.h[j], self.shine[j]);
                }
            }
            out
        }

        /// Un dessin de 32 agrandi tel quel (pour poser par-dessus de petits motifs dessines en 32).
        pub fn from_canvas(c: &Canvas, res: usize) -> Art {
            let k = res / N;
            let mut out = Art::new(res);
            for y in 0..res {
                for x in 0..res {
                    let p = c.px[(y / k) * N + x / k];
                    let i = y * res + x;
                    out.px[i] = if p == 0 { 0 } else { p | 0xFF00_0000 };
                    out.h[i] = (luma(p) / 1000).min(255) as u8;
                }
            }
            out
        }

        /// Les pixels RGBA (`res` x `res`), et la hauteur et la brillance (RG).
        pub fn rgba(&self) -> Vec<u8> {
            self.px.iter().flat_map(|p| if *p == 0 { [0; 4] } else { [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8] }).collect()
        }

        pub fn relief(&self) -> Vec<u8> {
            self.h.iter().zip(&self.shine).flat_map(|(h, s)| [*h, *s]).collect()
        }
    }

    fn luma(c: u32) -> u32 {
        ((c >> 16) & 0xFF) * 299 + ((c >> 8) & 0xFF) * 587 + (c & 0xFF) * 114
    }

    fn rnd(x: i32, y: i32, seed: u32) -> f32 {
        (hash(x, y, 7, seed) & 0xFFFF) as f32 / 65535.0
    }

    /// Bruit lisse qui se repete sur la tuile : `period` cases de cote (coordonnees du dessin, 0 a 32).
    fn noise(x: f32, y: f32, period: i32, seed: u32) -> f32 {
        let c = A / period as f32;
        let (fx, fy) = (x / c, y / c);
        let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let at = |i: i32, j: i32| rnd(i.rem_euclid(period), j.rem_euclid(period), seed);
        let a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
        let b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
        a + (b - a) * sy
    }

    fn fbm(x: f32, y: f32, period: i32, octaves: u32, seed: u32) -> f32 {
        let (mut sum, mut amp, mut norm, mut p) = (0.0, 1.0, 0.0, period);
        for o in 0..octaves {
            sum += noise(x, y, p, seed + o * 31) * amp;
            norm += amp;
            amp *= 0.5;
            p *= 2;
        }
        sum / norm
    }

    /// Cellules (Worley) qui se repetent sur la tuile : `cx` x `cy` cellules, `sy` etire la distance verticale.
    struct Cell {
        f1: f32,
        f2: f32,
        id: u32,
        dx: f32,
        dy: f32,
    }

    fn cells(x: f32, y: f32, cx: i32, cy: i32, sy: f32, jitter: f32, seed: u32) -> Cell {
        let (w, h) = (A / cx as f32, A / cy as f32);
        let (ci, cj) = ((x / w).floor() as i32, (y / h).floor() as i32);
        let mut best = Cell { f1: f32::MAX, f2: f32::MAX, id: 0, dx: 0.0, dy: 0.0 };
        for j in cj - 1..=cj + 1 {
            for i in ci - 1..=ci + 1 {
                let (wi, wj) = (i.rem_euclid(cx), j.rem_euclid(cy));
                let px = i as f32 * w + w * (0.5 + (rnd(wi, wj, seed) - 0.5) * jitter);
                let py = j as f32 * h + h * (0.5 + (rnd(wi, wj, seed + 1) - 0.5) * jitter);
                let (dx, dy) = (x - px, (y - py) * sy);
                let d = (dx * dx + dy * dy).sqrt();
                if d < best.f1 {
                    best.f2 = best.f1;
                    best = Cell { f1: d, f2: best.f2, id: (wj * cx + wi) as u32, dx, dy };
                } else if d < best.f2 {
                    best.f2 = d;
                }
            }
        }
        best
    }

    /// Eclairage d'une forme ronde : `dx`, `dy` l'ecart a son centre, `r` son rayon. Clair en haut a gauche.
    fn lit(dx: f32, dy: f32, r: f32) -> f32 {
        (-(dx + dy) / (r * 1.6)).clamp(-1.0, 1.0)
    }

    /// Une bosse ronde : 1 au centre, 0 au bord.
    fn dome(d: f32, r: f32) -> f32 {
        (1.0 - (d / r).powi(2)).max(0.0)
    }

    /// Ce que rend la formule d'un pixel : son relief (l'ordre des couleurs), son accent de clarte (1 = rien), sa
    /// hauteur (0 a 1) et sa brillance (0 a 1).
    struct Px {
        v: f32,
        a: f32,
        h: f32,
        s: f32,
    }

    fn px(v: f32, a: f32, h: f32) -> Px {
        Px { v, a, h, s: 0.0 }
    }

    /// Ou se trouve un pixel : son centre en coordonnees du dessin (0 a 32), sa place a la resolution du dessin, la
    /// taille d'un pixel en unites du dessin, et le facteur de resolution (1 en 32, 2 en 64, 4 en 128).
    #[derive(Clone, Copy)]
    struct At {
        x: f32,
        y: f32,
        ix: i32,
        iy: i32,
        k: f32,
    }

    /// Repartit les couleurs de `orig` selon le relief (la plus sombre au plus bas), en gardant leurs proportions.
    fn paint(orig: &Canvas, res: usize, f: impl Fn(At) -> Px) -> Art {
        let n = res * res;
        let k = res as f32 / A;
        let mut field = vec![0.0f32; n];
        let mut out = Art::new(res);
        let mut accent = vec![1.0f32; n];
        for iy in 0..res {
            for ix in 0..res {
                let at = At { x: (ix as f32 + 0.5) / k, y: (iy as f32 + 0.5) / k, ix: ix as i32, iy: iy as i32, k };
                let p = f(at);
                let i = iy * res + ix;
                field[i] = p.v + rnd(ix as i32, iy as i32, 991) * 1e-3;
                accent[i] = p.a;
                out.h[i] = (p.h.clamp(0.0, 1.0) * 255.0).round() as u8;
                out.shine[i] = (p.s.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
        // Les couleurs du dessin d'origine, chacune autant de fois qu'il faut a cette resolution.
        let rep = (n / (N * N)).max(1);
        let mut cols: Vec<u32> = orig.px.iter().flat_map(|c| std::iter::repeat_n(*c | 0xFF00_0000, rep)).collect();
        cols.truncate(n);
        cols.sort_by_key(|c| luma(*c));
        // Une couleur qui couvre a elle seule une grande part du dessin se partage en trois tons voisins.
        let mut start = 0;
        while start < cols.len() {
            let c = cols[start];
            let end = start + cols[start..].iter().take_while(|x| **x == c).count();
            let run = end - start;
            if run * 5 > n {
                for (j, x) in cols[start..end].iter_mut().enumerate() {
                    let third = j * 3 / run;
                    if third != 1 {
                        *x = 0xFF00_0000 | tone(c & 0xFF_FFFF, if third == 0 { 0.93 } else { 1.06 });
                    }
                }
            }
            start = end;
        }
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|a, b| field[*a].total_cmp(&field[*b]));
        for (rank, i) in idx.into_iter().enumerate() {
            let c = cols[rank];
            out.px[i] = if (accent[i] - 1.0).abs() < 0.001 { c } else { 0xFF00_0000 | tone(c & 0xFF_FFFF, accent[i]) };
        }
        out
    }

    /// L'herbe vue de dessus : des touffes de brins, la pointe claire, le pied dans l'ombre. Plus fine est la
    /// resolution, plus il y a de brins, et plus ils sont fins.
    pub fn grass(orig: &Canvas, res: usize, seed: u32) -> Art {
        let k = res as f32 / A;
        let n = res as i32;
        let mut blade = vec![0.0f32; res * res];
        let count = (70.0 * k.powf(1.6)) as i32;
        for i in 0..count {
            let h = |j: i32| hash(i, j, 0, seed);
            let (x0, y0) = ((h(0) % res as u32) as i32, (h(1) % res as u32) as i32);
            let len = (((3 + h(2) % 3) as f32) * k.powf(0.7)).round().max(2.0) as i32;
            let lean = (h(3) % 3) as i32 - 1;
            for j in 0..len {
                let (x, y) = ((x0 + if j >= len * 2 / 3 { lean } else { 0 }).rem_euclid(n), (y0 - j).rem_euclid(n));
                blade[y as usize * res + x as usize] = 0.35 + 0.5 * (j + 1) as f32 / len as f32;
            }
            let (x, y) = (x0.rem_euclid(n), (y0 + 1).rem_euclid(n));
            if blade[y as usize * res + x as usize] == 0.0 {
                blade[y as usize * res + x as usize] = -0.6;
            }
        }
        let oct = 3 + k.log2() as u32;
        paint(orig, res, |p| {
            let b = blade[p.iy as usize * res + p.ix as usize];
            let ground = fbm(p.x, p.y, 4, oct, seed + 5);
            let v = 1.1 * ground + 0.7 * b;
            let a = if b < -0.5 { 0.86 } else if b > 0.8 && rnd(p.ix, p.iy, seed + 9) < 0.35 { 1.12 } else { 1.0 };
            let h = if b > 0.0 { 0.45 + 0.5 * b } else if b < 0.0 { 0.15 } else { 0.25 + 0.3 * ground };
            px(v, a, h)
        })
    }

    /// La terre : des mottes, de petits cailloux eclaires par le haut et leur ombre portee ; en fin, des grains.
    pub fn dirt(orig: &Canvas, res: usize, seed: u32) -> Art {
        paint(orig, res, |p| {
            let c = cells(p.x, p.y, 6, 6, 1.0, 0.9, seed);
            let r = 1.3 + rnd(c.id as i32, 0, seed + 2) * 1.1;
            let pebble = rnd(c.id as i32, 1, seed + 2) < 0.45;
            let ground = fbm(p.x, p.y, 4, 3 + p.k.log2() as u32, seed + 3);
            let mut v = 0.55 * ground;
            let mut h = 0.25 + 0.35 * ground;
            let mut a = 1.0;
            if pebble && c.f1 < r {
                v += 0.55 + 0.35 * lit(c.dx, c.dy, r);
                h = 0.55 + 0.4 * dome(c.f1, r);
                if lit(c.dx, c.dy, r) > 0.45 {
                    a = 1.1;
                }
            } else if pebble && c.f1 < r + 1.0 && c.dx + c.dy > 0.0 {
                v -= 0.5;
                a = 0.86;
                h = 0.15;
            } else if p.k > 1.0 {
                // Les grains fins : de tout petits cailloux, visibles en 64 et en 128.
                let g = cells(p.x, p.y, 16, 16, 1.0, 1.0, seed + 8);
                if g.f1 < 0.55 && rnd(g.id as i32, 0, seed + 9) < 0.5 {
                    v += 0.25 * lit(g.dx, g.dy, 0.55);
                    h += 0.15 * dome(g.f1, 0.55);
                }
            }
            if rnd(p.ix, p.iy, seed + 4) < 0.025 {
                v -= 0.4;
                h -= 0.1;
            }
            px(v, a, h)
        })
    }

    /// La pierre : de grandes facettes, chacune de son ton, quelques fissures franches (plus fines a haute
    /// resolution), et en fin des sous-facettes et des piqures.
    pub fn stone(orig: &Canvas, res: usize, seed: u32) -> Art {
        paint(orig, res, |p| {
            let c = cells(p.x, p.y, 4, 4, 1.0, 0.85, seed);
            let edge = c.f2 - c.f1;
            let base = rnd(c.id as i32, 0, seed + 1);
            let rough = fbm(p.x, p.y, 4, 3 + p.k.log2() as u32, seed + 2);
            let mut v = 0.4 * base + 0.45 * rough + 0.12 * rnd(p.ix, p.iy, seed + 3);
            let mut h = 0.6 + 0.15 * base + 0.25 * rough;
            let mut a = 1.0;
            let width = 0.75 / p.k.sqrt();
            let crack = noise(p.x, p.y, 4, seed + 5) > 0.5;
            if crack && edge < 2.0 {
                let side = (-(c.dx + c.dy) / c.f1.max(0.5)).clamp(-1.0, 1.0);
                v += 0.3 * side * (1.0 - edge / 2.0);
                h -= 0.35 * (1.0 - edge / 2.0);
                if edge < width {
                    v = -1.0 + edge;
                    a = 0.82;
                    h = 0.02;
                }
            }
            if p.k > 1.0 {
                let f = cells(p.x, p.y, 11, 11, 1.0, 0.9, seed + 7);
                if f.f2 - f.f1 < 0.5 {
                    let side = (-(f.dx + f.dy) / f.f1.max(0.3)).clamp(-1.0, 1.0);
                    v += 0.12 * side;
                    h -= 0.08;
                }
                if rnd(p.ix, p.iy, seed + 8) < 0.006 {
                    a = 0.86;
                    h -= 0.25;
                }
            }
            if rnd(p.ix, p.iy, seed + 6) < 0.02 / p.k {
                a = 1.1;
            }
            px(v, a, h)
        })
    }

    /// Le sable : des rides souples que le vent a laissees, la crete claire, le creux plus sombre, et des grains.
    pub fn sand(orig: &Canvas, res: usize, seed: u32) -> Art {
        use std::f32::consts::TAU;
        paint(orig, res, |p| {
            let warp = 0.35 * (TAU * p.x / A + seed as f32).sin() + 0.6 * fbm(p.x, p.y, 2, 2, seed + 1);
            let s = (TAU * (p.y / 8.0 + warp)).sin();
            let mut v = 0.6 * s + 0.25 * fbm(p.x, p.y, 8, 2 + p.k.log2() as u32, seed + 2);
            let mut h = 0.45 + 0.35 * s;
            let g = rnd(p.ix, p.iy, seed + 3);
            let mut a = 1.0;
            if g < 0.04 {
                v += 0.6;
                a = 1.06;
                h += 0.1;
            } else if g > 0.965 {
                v -= 0.6;
                a = 0.92;
                h -= 0.1;
            }
            px(v, a, h)
        })
    }

    /// Le gravier : des cailloux serres, chacun de son ton et bombe, les joints dans l'ombre.
    pub fn gravel(orig: &Canvas, res: usize, seed: u32) -> Art {
        paint(orig, res, |p| {
            let c = cells(p.x, p.y, 7, 7, 1.0, 0.95, seed);
            let edge = c.f2 - c.f1;
            let r = 2.4;
            let mut v = 0.5 * rnd(c.id as i32, 0, seed + 1) + 0.35 * lit(c.dx, c.dy, r);
            let mut a = 1.0;
            let mut h = 0.35 + 0.6 * dome(c.f1, r + 0.6);
            if edge < 0.9 / p.k.sqrt() {
                v = -1.0 + edge * 0.3;
                a = 0.85;
                h = 0.05;
            } else if lit(c.dx, c.dy, r) > 0.7 {
                a = 1.08;
            }
            if p.k > 1.0 {
                v += 0.1 * (rnd(p.ix, p.iy, seed + 5) - 0.5);
            }
            px(v, a, h)
        })
    }

    /// Les planches : quatre lames de 8 unites, le chant du haut eclaire, le joint du bas dans l'ombre, un fil du
    /// bois qui ondule (plus serre a haute resolution), un aboutement par lame et ses deux clous.
    pub fn planks(orig: &Canvas, res: usize, seed: u32) -> Art {
        use std::f32::consts::TAU;
        let k = (res / N) as i32;
        paint(orig, res, |p| {
            let board = p.iy / (8 * k);
            let row = p.iy % (8 * k);
            let seam = (k / 2).max(1);
            let joint = (hash(board, 0, 0, seed) % N as u32) as i32 * k;
            let dj = (p.ix - joint).rem_euclid(N as i32 * k);
            let off = if dj < N as i32 * k / 2 { 0.0 } else { 3.7 };
            let grain = (TAU * ((p.y + off) / 3.2 + 0.9 * noise(p.x, p.y, 2, seed + board as u32))).sin();
            let fine = if k > 1 { 0.15 * (TAU * ((p.y + off) / 1.1 + 1.7 * noise(p.x, p.y * 2.0, 4, seed + 11))).sin() } else { 0.0 };
            let mut v = 0.3 * grain + fine + 0.25 * fbm(p.x, p.y * 3.0, 4, 2, seed + 7) + 0.15 * rnd(board, 1, seed);
            let mut h = 0.72 + 0.04 * grain + 0.04 * fine;
            let mut a = 1.0;
            let mut s = 0.0;
            if row >= 8 * k - seam {
                v = -1.0;
                a = 0.88;
                h = 0.05;
            } else if row < seam {
                v += 0.6;
                a = 1.1;
                h = 0.62;
            } else if row >= 8 * k - 2 * seam {
                v -= 0.25;
                h = 0.58;
            }
            if dj < seam && row >= seam {
                v = -0.9;
                a = 0.85;
                h = 0.08;
            }
            // Les deux clous de la lame, au bout de chaque planche.
            let nail = (N as i32 - 2) * k;
            let ny = |r: i32| (row - r * k).abs() < seam.max(1) && (row - r * k) >= 0;
            if dj >= nail && dj < nail + seam && (ny(2) || ny(5)) {
                v = -0.8;
                a = 0.78;
                h = 0.5;
                s = 0.5;
            }
            Px { v, a, h, s }
        })
    }

    /// L'ecorce : des plaques allongees, bombees, eclairees sur leur bord gauche, separees par des crevasses ; en fin,
    /// les fibres de chaque plaque.
    pub fn bark(orig: &Canvas, res: usize, seed: u32) -> Art {
        use std::f32::consts::TAU;
        paint(orig, res, |p| {
            let c = cells(p.x, p.y, 5, 2, 0.28, 0.9, seed);
            let edge = c.f2 - c.f1;
            let mut v = 0.4 * rnd(c.id as i32, 0, seed + 1) + 0.25 * fbm(p.x, p.y * 2.0, 4, 2, seed + 2) + 0.15 * rnd(p.ix, p.iy, seed + 3);
            let mut a = 1.0;
            let bulge = (1.0 - (c.dx / 3.2).powi(2)).max(0.0);
            let mut h = 0.45 + 0.45 * bulge;
            v += 0.35 * (-c.dx / 3.0).clamp(-1.0, 1.0);
            if p.k > 1.0 {
                let fiber = (TAU * (p.x / 0.9 + 0.6 * noise(p.x, p.y, 4, seed + 4))).sin();
                v += 0.12 * fiber;
                h += 0.05 * fiber;
            }
            if edge < 0.8 / p.k.sqrt() {
                v = -1.0 + edge * 0.2;
                a = if edge < 0.4 / p.k.sqrt() { 0.84 } else { 1.0 };
                h = 0.0;
            } else if c.dx < -1.5 && edge < 2.2 {
                a = 1.1;
            }
            px(v, a, h)
        })
    }

    /// Le bout d'un tronc : l'ecorce tout autour (autant que dans l'ancien dessin), puis les cernes, irreguliers,
    /// autour d'un coeur, et une fente sechee du coeur vers l'ecorce.
    pub fn rings(orig: &Canvas, pal: &Pal, res: usize, seed: u32) -> Art {
        let mut tones: Vec<u32> = ['a', 'b', 'c', 'd'].iter().map(|ch| super::color(pal, *ch)).collect();
        tones.sort_by_key(|c| luma(*c));
        let bark = orig.px.iter().filter(|c| **c == tones[0] || **c == tones[1]).count() * (res * res) / (N * N);
        let k = res as f32 / A;
        let dist = |x: f32, y: f32| {
            let (dx, dy) = ((x - 16.0) / 16.0, (y - 16.0) / 16.0);
            (dx.powi(4) + dy.powi(4)).powf(0.25) + 0.05 * noise(x, y, 4, seed)
        };
        let mut order: Vec<f32> = (0..res * res).map(|i| dist(((i % res) as f32 + 0.5) / k, ((i / res) as f32 + 0.5) / k)).collect();
        order.sort_by(|a, b| b.total_cmp(a));
        let edge = order[bark.min(res * res - 1)];
        let crack = rnd(0, 0, seed) * std::f32::consts::TAU;
        paint(orig, res, |p| {
            let d = dist(p.x, p.y);
            if d > edge {
                let v = -2.0 + 0.6 * rnd(p.ix, p.iy, seed + 1) + if d < edge + 0.06 { 0.5 } else { 0.0 };
                return px(v, if d > 0.97 { 0.88 } else { 1.0 }, 0.7 + 0.25 * rnd(p.ix / 2, p.iy / 2, seed + 4));
            }
            let (dx, dy) = (p.x - 16.0, p.y - 16.0);
            let r = (dx * dx + dy * dy).sqrt() + 1.2 * noise(p.x, p.y, 4, seed + 2);
            let ring = ((r / 2.6).fract() - 0.5).abs() * 2.0;
            let mut v = ring + 0.15 * rnd(p.ix, p.iy, seed + 3);
            let mut a = 1.0;
            let mut h = 0.5 + 0.1 * ring;
            let ang = dy.atan2(dx);
            if r > 2.0 && r < 11.0 && ((ang - crack + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs() * r < 0.7 / k.sqrt() {
                v = -0.5;
                a = 0.75;
                h = 0.1;
            }
            if r < 1.6 {
                v = 0.1;
            }
            px(v, a, h)
        })
    }

    /// Un feuillage : des bouquets de feuilles bombees, chacune claire en haut a gauche, les trous dans l'ombre ;
    /// en fin, la nervure de chaque feuille.
    pub fn leaves(orig: &Canvas, res: usize, seed: u32) -> Art {
        use std::f32::consts::PI;
        // Des feuilles en amande, chacune tournee a sa facon : la distance se mesure dans le repere de la feuille,
        // etiree en travers.
        let (n, stretch) = (7i32, 1.9f32);
        let w = A / n as f32;
        paint(orig, res, |p| {
            let (ci, cj) = ((p.x / w).floor() as i32, (p.y / w).floor() as i32);
            let (mut f1, mut f2) = (f32::MAX, f32::MAX);
            let (mut id, mut dx, mut dy, mut lx, mut ly) = (0u32, 0.0, 0.0, 0.0, 0.0);
            for j in cj - 1..=cj + 1 {
                for i in ci - 1..=ci + 1 {
                    let (wi, wj) = (i.rem_euclid(n), j.rem_euclid(n));
                    let cx = i as f32 * w + w * (0.5 + (rnd(wi, wj, seed) - 0.5));
                    let cy = j as f32 * w + w * (0.5 + (rnd(wi, wj, seed + 1) - 0.5));
                    let a = rnd(wi, wj, seed + 2) * PI;
                    let (ex, ey) = (p.x - cx, p.y - cy);
                    let (rx, ry) = (ex * a.cos() + ey * a.sin(), (-ex * a.sin() + ey * a.cos()) * stretch);
                    let d = (rx * rx + ry * ry).sqrt();
                    if d < f1 {
                        f2 = f1;
                        f1 = d;
                        (id, dx, dy, lx, ly) = ((wj * n + wi) as u32, ex, ey, rx, ry / stretch);
                    } else if d < f2 {
                        f2 = d;
                    }
                }
            }
            let edge = f2 - f1;
            let r = 3.2;
            let mut v = 0.55 * lit(dx, dy, r) + 0.25 * rnd(id as i32, 0, seed + 1) + 0.1 * rnd(p.ix, p.iy, seed + 2);
            let mut a = 1.0;
            let mut h = 0.35 + 0.6 * dome(f1, r + 1.2);
            // La nervure : le long de la feuille, un peu plus claire.
            if ly.abs() < 0.18 + 0.12 / p.k && lx.abs() < r * 0.85 {
                v += if p.k > 1.0 { 0.2 } else { 0.1 };
                h += 0.03;
            }
            if edge < 0.8 / p.k.sqrt() {
                v = -1.0;
                a = if edge < 0.45 / p.k.sqrt() { 0.78 } else { 1.0 };
                h = 0.0;
            } else if lit(dx, dy, r) > 0.6 {
                a = 1.1;
            }
            px(v, a, h)
        })
    }

    /// Les paves (et les murs de pierres appareillees) : des pierres arrondies, chacune de son ton et eclairee d'en
    /// haut a gauche, dans un mortier sombre et creux.
    pub fn cobble(orig: &Canvas, res: usize, seed: u32) -> Art {
        paint(orig, res, |p| {
            let c = cells(p.x, p.y, 5, 5, 1.0, 0.8, seed);
            let edge = c.f2 - c.f1;
            let r = 3.2;
            let mut v = 0.4 * rnd(c.id as i32, 0, seed + 1) + 0.45 * lit(c.dx, c.dy, r) + 0.15 * fbm(p.x, p.y, 8, 2 + p.k.log2() as u32, seed + 2);
            let mut a = 1.0;
            let mut h = 0.45 + 0.5 * dome(c.f1, r + 1.0);
            if edge < 1.1 {
                v = -1.5 + edge * 0.3;
                h = 0.05 + 0.05 * edge;
                if edge < 0.5 {
                    a = 0.88;
                }
            } else if lit(c.dx, c.dy, r) > 0.65 && edge > 1.6 {
                a = 1.08;
            }
            if p.k > 1.0 && rnd(p.ix, p.iy, seed + 3) < 0.01 {
                a = 0.88;
                h -= 0.15;
            }
            px(v, a, h)
        })
    }

    /// La neige : de douces ondulations soufflees, et quelques cristaux qui scintillent.
    pub fn snow(orig: &Canvas, res: usize, seed: u32) -> Art {
        paint(orig, res, |p| {
            let drift = 0.7 * fbm(p.x, p.y, 2, 3, seed) + 0.3 * fbm(p.x * 2.0, p.y, 4, 2 + p.k.log2() as u32, seed + 1);
            let sparkle = rnd(p.ix, p.iy, seed + 2) < 0.012;
            let v = drift + if sparkle { 0.5 } else { 0.0 };
            let h = 0.2 + 0.7 * ((drift - 0.3) * 2.5).clamp(0.0, 1.0) + if sparkle { 0.08 } else { 0.0 };
            Px { v, a: if sparkle { 1.12 } else { 1.0 }, h, s: if sparkle { 0.9 } else { 0.15 } }
        })
    }

    /// Les veines d'un minerai sur sa pierre : des amas de pepites bosselees, serrees au coeur de l'amas et plus
    /// petites a son bord ; chaque pepite a son bord sombre, son haut eclaire et brillant.
    pub fn ore(stone: &Art, pal: &Pal, shine: f32, seed: u32) -> Art {
        let res = stone.res;
        let k = res as f32 / A;
        let (o, hi, dark) = (super::color(pal, 'o'), super::color(pal, 'h'), super::color(pal, 'k'));
        let mut out = stone.clone();
        for iy in 0..res {
            for ix in 0..res {
                let (x, y) = ((ix as f32 + 0.5) / k, (iy as f32 + 0.5) / k);
                let c = cells(x, y, 4, 4, 1.0, 0.9, seed);
                if rnd(c.id as i32, 0, seed + 1) > 0.6 {
                    continue;
                }
                let reach = 3.6 + 2.0 * rnd(c.id as i32, 2, seed + 1);
                if c.f1 > reach + 1.5 {
                    continue;
                }
                let g = cells(x, y, 11, 11, 1.0, 1.0, seed + 5);
                let core = 1.0 - (c.f1 / (reach + 1.5)).min(1.0);
                let r = (0.55 + 1.15 * rnd(g.id as i32, 0, seed + 6)) * (0.45 + 0.75 * core);
                let d = g.f1 + 0.55 * (noise(x, y, 16, seed + 2) - 0.5) + 0.3 * (noise(x, y, 32, seed + 3) - 0.5);
                // Des grains epars autour de l'amas, a haute resolution.
                let speck = k > 1.0 && d < r + 1.2 && rnd(ix as i32, iy as i32, seed + 4) < 0.05;
                if d >= r && !speck {
                    continue;
                }
                let i = iy * res + ix;
                let l = lit(g.dx, g.dy, r.max(0.4));
                let rim = !speck && d > r - 0.45 / k.sqrt();
                out.px[i] = if speck { o } else if rim { dark } else if l > 0.3 { hi } else { o };
                out.h[i] = if rim { 175 } else { (195.0 + 60.0 * dome(d.max(0.0), r)) as u8 };
                out.shine[i] = if rim { (shine * 70.0) as u8 } else { (shine * 255.0) as u8 };
            }
        }
        out
    }

    /// La bordure d'herbe (ou de neige) qui retombe sur le flanc d'un bloc : sur fond transparent, une frange
    /// irreguliere, claire en haut, dont des meches descendent plus bas.
    pub fn cap(pal: &Pal, res: usize, seed: u32, ragged: bool) -> Art {
        let (g, hi, d) = (super::color(pal, 'g'), super::color(pal, 'h'), super::color(pal, 'd'));
        let k = res / N;
        let mut out = Art::new(res);
        for x in 0..res as i32 {
            let ax = x / k as i32;
            let base = (7.0 + 3.0 * noise((x as f32 + 0.5) / k as f32, 0.5, 8, seed)) * k as f32;
            let drop = if ragged && rnd(ax, 0, seed + 1) < 0.14 { (1 + (rnd(ax, 1, seed + 1) * 3.0) as i32) * k as i32 } else { 0 };
            // A haute resolution, des brins isoles depassent de la frange.
            let wisp = if ragged && k > 1 && rnd(x, 7, seed + 4) < 0.25 { (rnd(x, 8, seed + 4) * 2.5 * k as f32) as i32 } else { 0 };
            let len = base as i32 + drop + wisp;
            for y in 0..len {
                let c = if y >= len - k as i32 {
                    d
                } else if y < k as i32 || (y < 2 * k as i32 && rnd(x, y, seed + 2) < 0.5) {
                    hi
                } else if rnd(x, y, seed + 3) < 0.18 {
                    if ragged { super::mix(g & 0xFF_FFFF, d & 0xFF_FFFF, 0.5) | 0xFF00_0000 } else { hi }
                } else {
                    g
                };
                let i = y as usize * res + x as usize;
                out.px[i] = c;
                out.h[i] = (190.0 - 60.0 * y as f32 / len as f32) as u8;
            }
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::super::*;

        fn mean(c: &[u32]) -> [f64; 3] {
            let mut s = [0.0; 3];
            for p in c {
                for (k, sh) in [16, 8, 0].iter().enumerate() {
                    s[k] += ((p >> sh) & 0xFF) as f64;
                }
            }
            s.map(|v| v / c.len() as f64)
        }

        /// La couleur moyenne des blocs redessines reste celle de leur ancien dessin, a toutes les resolutions.
        #[test]
        fn meme_couleur_moyenne() {
            let plain: Vec<String> = LEAVES.iter().map(|r| r.replace(['p', 'q'], "b")).collect();
            let leaves = Canvas::from_map(&plain, LEAVES_PAL, true, true);
            type Draw = fn(&Canvas, usize) -> super::Art;
            let all: [(Canvas, Draw); 9] = [
                (Canvas::tiled(&GRASS, GRASS_PAL), |c, r| super::grass(c, r, 11)),
                (Canvas::tiled(&DIRT, DIRT_PAL), |c, r| super::dirt(c, r, 21)),
                (Canvas::tiled(&STONE, STONE_PAL), |c, r| super::stone(c, r, 31)),
                (Canvas::tiled(&SAND, SAND_PAL), |c, r| super::sand(c, r, 61)),
                (Canvas::tiled(&PLANKS, HINOKI_PAL), |c, r| super::planks(c, r, 86)),
                (Canvas::tiled(&BARK, BARK_PAL), |c, r| super::bark(c, r, 81)),
                (leaves, |c, r| super::leaves(c, r, 5)),
                (Canvas::tiled(&WALL, WALL_PAL), |c, r| super::cobble(c, r, 56)),
                (Canvas::tiled(&SNOW, SNOW_PAL), |c, r| super::snow(c, r, 26)),
            ];
            for (k, (old, draw)) in all.iter().enumerate() {
                for res in [32, 64, 128] {
                    let art = draw(old, res);
                    let (a, b) = (mean(&old.px), mean(&art.px));
                    for c in 0..3 {
                        assert!((a[c] - b[c]).abs() < 6.0, "dessin {k} en {res} : {a:?} contre {b:?}");
                    }
                    assert!(art.px.iter().all(|p| *p != 0), "dessin {k} en {res} : un trou");
                    // Le relief a du relief : des creux et des bosses.
                    let (lo, hi) = (art.h.iter().min().unwrap(), art.h.iter().max().unwrap());
                    assert!(hi - lo > 60, "dessin {k} en {res} : relief plat ({lo} a {hi})");
                }
            }
        }
    }
}
