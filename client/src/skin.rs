//! Skins : l'apparence d'un joueur, une image de 128 x 128 pixels. Elle suit le plan des skins de Minecraft,
//! deux fois plus fin : chaque partie du corps (tete, buste, bras, jambes) y a ses six faces, et une seconde
//! couche par-dessus (chapeau, veste, manches...) dont les pixels transparents laissent voir la premiere. Un skin
//! de Minecraft (64 x 64, ou l'ancien 64 x 32) se lit encore : chacun de ses pixels devient un carre de deux.
//!
//! Dans la marge que Minecraft laisse libre, quatre visages de plus : les expressions (`EXPRS`). Leurs pixels
//! opaques se posent sur le visage quand le personnage cligne des yeux, parle, a mal ou force.
//!
//! Les skins vivent dans l'atlas, dans la moitie basse de la seconde couche du panorama (voir `PAGE`) : une case
//! par joueur present, et quelques-unes pour feuilleter la bibliotheque.
use crate::atlas::AT;
use crate::models::{Model, Part, Role};
use crate::ui::Ui;
use glam::{EulerRot, Mat3, Quat, Vec3};

/// Cote d'un skin en pixels, et le rapport au plan de Minecraft (64 pixels).
pub const SIZE: usize = 128;
const K: usize = SIZE / 64;
pub const BYTES: usize = SIZE * SIZE * 4;
/// Nombre de cases de skin dans l'atlas.
pub const SLOTS: usize = 64;
/// Case du skin du joueur, case du skin par defaut, premiere case des joueurs presents, premiere case de la bibliotheque.
pub const OWN: usize = 0;
pub const DEFAULT: usize = 1;
pub const FIRST_REMOTE: usize = 2;
pub const FIRST_SHELF: usize = 40;
pub const FILE: &str = "saves/skin.png";

/// La couche de l'atlas qui garde les skins : la seconde du panorama du titre, dont les deux vues n'occupent que la
/// moitie haute. Les skins prennent la moitie basse, seize cases de 128 pixels par rangee.
pub const PAGE: usize = crate::gfx::PANO_LAYER + 1;
const PER_ROW: usize = AT / SIZE;

/// Coin haut-gauche, en pixels, de la case `slot` dans la page des skins.
pub fn origin(slot: usize) -> (usize, usize) {
    ((slot % PER_ROW) * SIZE, AT / 2 + (slot / PER_ROW) * SIZE)
}

/// Les six parties du corps, puis les visages des expressions (une partie de plus dans l'editeur).
pub const PARTS: [&str; 7] = ["Tête", "Buste", "Bras D", "Bras G", "Jambe D", "Jambe G", "Visages"];
/// Les six faces d'une partie, dans l'ordre ou l'editeur les propose.
pub const FACES: [&str; 6] = ["Devant", "Derrière", "Droite", "Gauche", "Dessus", "Dessous"];
/// Les expressions, dans l'ordre de leurs visages dans l'image (`expr_rect`).
pub const EXPRS: [&str; 4] = ["Yeux clos", "Parole", "Douleur", "Effort"];
/// Les expressions, telles que les choisit le dessin du personnage (0 : le visage tel quel).
pub const BLINK: u8 = 1;
pub const TALK: u8 = 2;
pub const HURT: u8 = 3;
pub const EFFORT: u8 = 4;

/// Une partie du corps dans le plan de Minecraft (pixels d'un skin de 64) : ses dimensions (largeur, hauteur,
/// profondeur), le coin de sa premiere couche et celui de la seconde.
struct Zone {
    size: (usize, usize, usize),
    base: (usize, usize),
    over: (usize, usize),
}

const ZONES: [Zone; 6] = [
    Zone { size: (8, 8, 8), base: (0, 0), over: (32, 0) },
    Zone { size: (8, 12, 4), base: (16, 16), over: (16, 32) },
    Zone { size: (4, 12, 4), base: (40, 16), over: (40, 32) },
    Zone { size: (4, 12, 4), base: (32, 48), over: (48, 48) },
    Zone { size: (4, 12, 4), base: (0, 16), over: (0, 32) },
    Zone { size: (4, 12, 4), base: (16, 48), over: (0, 48) },
];

/// Rectangle (x, y, largeur, hauteur) d'une face dans le plan de Minecraft, a l'echelle `k`.
fn face_rect_at(part: usize, face: usize, over: bool, k: usize) -> (usize, usize, usize, usize) {
    let z = &ZONES[part];
    let (w, h, d) = (z.size.0 * k, z.size.1 * k, z.size.2 * k);
    let (ox, oy) = if over { (z.over.0 * k, z.over.1 * k) } else { (z.base.0 * k, z.base.1 * k) };
    match face {
        0 => (ox + d, oy + d, w, h),
        1 => (ox + d + w + d, oy + d, w, h),
        2 => (ox, oy + d, d, h),
        3 => (ox + d + w, oy + d, d, h),
        4 => (ox + d, oy, w, d),
        _ => (ox + d + w, oy, w, d),
    }
}

/// Rectangle (x, y, largeur, hauteur) d'une face dans l'image. `face` suit l'ordre de `FACES`.
pub fn face_rect(part: usize, face: usize, over: bool) -> (usize, usize, usize, usize) {
    face_rect_at(part, face, over, K)
}

/// Rectangle du visage de l'expression `k` (0 a 3, l'ordre de `EXPRS`) : la colonne que Minecraft laisse vide a
/// droite des bras (x 56 a 64, y 16 a 48 dans un skin de 64), quatre visages de la taille de celui de la tete.
pub fn expr_rect(k: usize) -> (usize, usize, usize, usize) {
    let side = 8 * K;
    (SIZE - side, 16 * K + k * side, side, side)
}

fn px(skin: &mut [u8], x: usize, y: usize, c: [u8; 4]) {
    let i = (y * SIZE + x) * 4;
    skin[i..i + 4].copy_from_slice(&c);
}

pub fn get(skin: &[u8], x: usize, y: usize) -> [u8; 4] {
    let i = (y * SIZE + x) * 4;
    [skin[i], skin[i + 1], skin[i + 2], skin[i + 3]]
}

pub fn set(skin: &mut [u8], x: usize, y: usize, c: [u8; 4]) {
    if x < SIZE && y < SIZE {
        px(skin, x, y, c);
    }
}

// ---------------------------------------------------------------------------------------------
// Le skin de depart.

type Rgb = [u8; 3];

/// Une couleur eclaircie (k > 1) ou assombrie (k < 1), opaque.
fn tone(c: Rgb, k: f32) -> [u8; 4] {
    [(c[0] as f32 * k).clamp(0.0, 255.0) as u8, (c[1] as f32 * k).clamp(0.0, 255.0) as u8, (c[2] as f32 * k).clamp(0.0, 255.0) as u8, 255]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}

/// Un grain discret, toujours le meme pour un pixel donne : les aplats ne sont pas plats.
fn grain(x: usize, y: usize) -> f32 {
    let h = shared::util::hash(x as i32, y as i32, 7, 0x5EED);
    1.0 + ((h % 9) as f32 - 4.0) * 0.009
}

/// Peint chaque pixel d'une face : `f` recoit (x, y, largeur, hauteur) dans la face et rend la couleur, ou rien
/// pour laisser le pixel tel qu'il est.
fn paint(s: &mut [u8], part: usize, face: usize, over: bool, f: impl Fn(usize, usize, usize, usize) -> Option<[u8; 4]>) {
    let (x0, y0, w, h) = face_rect(part, face, over);
    for y in 0..h {
        for x in 0..w {
            if let Some(c) = f(x, y, w, h) {
                px(s, x0 + x, y0 + y, c);
            }
        }
    }
}

/// Distance d'une colonne au bord avant de la face (0 pour la colonne qui touche le devant). Les faces avant et
/// arriere n'ont pas de bord avant : elles rendent la distance au bord le plus proche.
fn from_front(face: usize, x: usize, w: usize) -> usize {
    match face {
        2 => w - 1 - x,
        3 => x,
        _ => x.min(w - 1 - x),
    }
}

/// Le voyageur du jeu : cheveux bleu nuit en meches, grands yeux bleus, haori orange sur un kimono blanc, obi bleu
/// nuit noue sur le cote, hakama bleu, jambieres claires et sandales rouges ; un cube brode dans le dos.
pub fn default_skin() -> Vec<u8> {
    let mut s = vec![0u8; BYTES];
    let skin: Rgb = [255, 214, 180];
    let hair: Rgb = [46, 52, 104];
    let jacket: Rgb = [255, 146, 56];
    let trim: Rgb = [198, 84, 40];
    let pants: Rgb = [52, 62, 112];
    let obi: Rgb = [36, 40, 78];
    let white: Rgb = [246, 244, 238];
    let red: Rgb = [226, 64, 76];
    let wood: Rgb = [150, 102, 62];
    let wrap: Rgb = [222, 214, 196];
    let iris: Rgb = [54, 138, 232];
    let ink: Rgb = [30, 28, 52];

    // Un aplat ombre : plus clair en haut, plus sombre en bas, un peu plus sombre au bord des faces de cote, le grain.
    let cloth = |c: Rgb, x: usize, y: usize, w: usize, h: usize, sx: usize, sy: usize| -> [u8; 4] {
        let v = 1.05 - 0.13 * y as f32 / h.max(1) as f32;
        let edge = if x == 0 || x + 1 == w { 0.92 } else { 1.0 };
        tone(c, v * edge * grain(sx + x, sy + y))
    };

    // ---- La tete.
    let bangs: [usize; 16] = [9, 8, 6, 5, 7, 6, 4, 5, 6, 4, 5, 7, 5, 6, 8, 9];
    for face in 0..6 {
        let (fx, fy, _, _) = face_rect(0, face, false);
        paint(&mut s, 0, face, false, |x, y, w, h| {
            let hc = |k: f32| tone(hair, k * grain(fx + x, fy + y));
            // Les meches : des traits plus clairs et plus sombres qui descendent.
            let strand = |x: usize, y: usize| match (x * 5 + y / 3) % 7 {
                0 => 1.18,
                3 => 0.86,
                _ => 1.0,
            };
            let skin_at = |k: f32| tone(skin, k * (1.04 - 0.08 * y as f32 / h as f32) * grain(fx + x, fy + y));
            Some(match face {
                // Le dessus : une couronne de reflets autour du sommet.
                4 => {
                    let (dx, dy) = (x as f32 - 7.5, y as f32 - 8.5);
                    let r = (dx * dx + dy * dy).sqrt();
                    hc(if (4.2..5.6).contains(&r) && (x + y) % 3 != 0 { 1.22 } else { strand(x, y) })
                }
                5 => skin_at(0.82),
                // L'arriere : tout en cheveux, les pointes inegales sur la nuque.
                1 => {
                    let tip = 13 + (x * 7 % 3);
                    if y < tip { hc(strand(x, y) * (1.08 - 0.12 * y as f32 / 16.0)) } else { skin_at(0.8) }
                }
                // Les cotes : les cheveux couvrent le haut et l'arriere, une patte descend devant l'oreille.
                2 | 3 => {
                    let d = from_front(face, x, w);
                    let low = match d {
                        0..=1 => 6,
                        2..=4 => 10,
                        5..=7 => 7,
                        _ => 13 + (x % 2),
                    };
                    if y < low {
                        hc(strand(x, y) * if d <= 1 { 0.92 } else { 1.0 })
                    } else if (6..=7).contains(&d) && (8..=11).contains(&y) {
                        // L'oreille, un ton plus sombre, son creux plus sombre encore.
                        skin_at(if d == 7 && (9..=10).contains(&y) { 0.78 } else { 0.92 })
                    } else {
                        skin_at(0.97)
                    }
                }
                // Le visage.
                _ => {
                    if y < bangs[x] || ((x == 0 || x == 15) && y < 11) {
                        hc(strand(x, y) * if y + 1 == bangs[x] { 0.82 } else { 1.0 })
                    } else {
                        let mut c = skin_at(1.0);
                        // L'ombre de la frange, les joues roses, le menton.
                        if y == bangs[x] {
                            c = tone(skin, 0.9);
                        }
                        if y == 12 && matches!(x, 2 | 3 | 12 | 13) {
                            c = tone(mix(skin, [255, 120, 130], 0.35), 1.0);
                        }
                        if y == 15 {
                            c = tone(skin, 0.9);
                        }
                        c
                    }
                }
            })
        });
    }
    // Les yeux : un trait de cils, le blanc vers l'exterieur, l'iris et son reflet ; les sourcils, le nez, la bouche.
    let (fx, fy, _, _) = face_rect(0, 0, false);
    let at = |s: &mut Vec<u8>, x: usize, y: usize, c: [u8; 4]| px(s, fx + x, fy + y, c);
    // (colonne du coin exterieur de l'oeil, sens vers le nez) : l'oeil gauche de l'image puis le droit.
    for (outer, step) in [(2usize, 1isize), (13, -1)] {
        let col = |k: isize| (outer as isize + k * step) as usize;
        // Le trait des cils, releve au coin exterieur.
        for k in 0..4 {
            at(&mut s, col(k), 8, tone(ink, 1.0));
        }
        at(&mut s, col(0), 7, tone(ink, 1.0));
        // Le blanc, cote exterieur ; l'iris, cote du nez, son reflet en haut, plus clair en bas.
        at(&mut s, col(1), 9, tone(white, 1.0));
        at(&mut s, col(1), 10, tone(white, 0.92));
        at(&mut s, col(1), 11, tone(skin, 0.86));
        at(&mut s, col(2), 9, tone(white, 1.0));
        at(&mut s, col(3), 9, tone(iris, 0.45));
        at(&mut s, col(2), 10, tone(iris, 1.0));
        at(&mut s, col(3), 10, tone(iris, 0.8));
        at(&mut s, col(2), 11, tone(iris, 1.25));
        at(&mut s, col(3), 11, tone(iris, 1.1));
        // Le sourcil, au-dessus, que la frange laisse voir.
        for k in 1..4 {
            let y = 6 + (k == 1) as usize;
            if y >= bangs[col(k)] {
                at(&mut s, col(k), y, tone(hair, 0.8));
            }
        }
    }
    at(&mut s, 8, 12, tone(skin, 0.86));
    at(&mut s, 7, 13, tone([196, 92, 100], 1.0));
    at(&mut s, 8, 13, tone([196, 92, 100], 1.0));
    at(&mut s, 6, 13, tone(skin, 0.9));

    // ---- Le buste : le haori, le col blanc du kimono croise en V, l'obi noue sur le cote, le cube dans le dos.
    for face in 0..6 {
        let (fx, fy, _, _) = face_rect(1, face, false);
        paint(&mut s, 1, face, false, |x, y, w, h| {
            let belt = (15..=18).contains(&y) && face < 4;
            Some(match face {
                4 => {
                    // Les epaules, le col autour du cou.
                    if (5..=10).contains(&x) && y >= 2 { tone(white, 0.95) } else { cloth(jacket, x, y, w, h, fx, fy) }
                }
                5 => tone(pants, 0.85),
                _ if belt => {
                    let stripe = if y == 16 { 1.25 } else if y == 18 { 0.8 } else { 1.0 };
                    tone(obi, stripe * grain(fx + x, fy + y))
                }
                0 => {
                    // Le V du col : un ruban blanc de chaque cote, le kimono bleu pale dedans, le cou en haut.
                    let d = (x as f32 - 7.5).abs();
                    let edge = 5.5 - y as f32 * 0.6;
                    if y == 0 && d < 2.0 {
                        tone(skin, 0.86)
                    } else if y < 10 && d < edge - 1.6 {
                        tone([204, 216, 236], 0.96 + 0.01 * y as f32)
                    } else if y < 10 && d < edge {
                        tone(white, 0.98)
                    } else if y >= 19 && (7..=8).contains(&x) {
                        // Le haori s'ouvre sous l'obi sur le hakama.
                        tone(pants, 0.9)
                    } else if y == 23 || (y >= 19 && (x == 6 || x == 9)) {
                        tone(trim, grain(fx + x, fy + y))
                    } else {
                        let fold = if x == 3 || x == 12 { 0.9 } else { 1.0 };
                        let neck = if y == 0 { 0.88 } else { 1.0 };
                        let c = cloth(jacket, x, y, w, h, fx, fy);
                        tone([c[0], c[1], c[2]], fold * neck)
                    }
                }
                _ => {
                    let fold = if face == 1 && (x == 4 || x == 11) { 0.92 } else { 1.0 };
                    if y == 23 {
                        tone(trim, grain(fx + x, fy + y))
                    } else {
                        let c = cloth(jacket, x, y, w, h, fx, fy);
                        tone([c[0], c[1], c[2]], fold)
                    }
                }
            })
        });
    }
    // Le noeud de l'obi, sur le devant a gauche ; le cube brode dans le dos.
    let (bx, by, _, _) = face_rect(1, 0, false);
    for (x, y) in [(10, 15), (11, 15), (12, 15), (10, 16), (11, 16), (12, 16), (11, 17), (10, 18), (12, 18), (10, 19), (13, 19)] {
        px(&mut s, bx + x, by + y, tone(obi, if y == 16 { 1.5 } else { 1.3 }));
    }
    // Le cube : son dessus clair, son flanc gauche creme, son flanc droit dans le ton du revers.
    const CUBE: [&str; 8] = ["...WW...", ".WWWWWW.", "LLWWWWRR", "LLLWWRRR", "LLLLRRRR", "LLLLRRRR", ".LLLRRR.", "...LR..."];
    let (kx, ky, _, _) = face_rect(1, 1, false);
    for (y, row) in CUBE.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let col = match c {
                'W' => tone(white, 1.0),
                'L' => tone(white, 0.82),
                'R' => tone(trim, 0.95),
                _ => continue,
            };
            px(&mut s, kx + 4 + x, ky + 4 + y, col);
        }
    }

    // ---- Les bras : la manche du haori, son revers sombre, le poignet blanc du kimono, la main.
    for arm in 2..4 {
        for face in 0..6 {
            let (fx, fy, _, _) = face_rect(arm, face, false);
            paint(&mut s, arm, face, false, |x, y, w, h| {
                Some(match face {
                    4 => cloth(jacket, x, y, w, h, fx, fy),
                    5 => tone(skin, 0.86),
                    _ => match y {
                        0..=14 => {
                            let fold = if (y == 6 || y == 11) && x % 3 != 0 { 0.9 } else { 1.0 };
                            let c = cloth(jacket, x, y, w, 24, fx, fy);
                            tone([c[0], c[1], c[2]], fold)
                        }
                        15 => tone(trim, grain(fx + x, fy + y)),
                        16..=17 => tone(white, if y == 17 { 0.9 } else { 1.0 }),
                        _ => {
                            // La main : les doigts se devinent en bas de la face avant.
                            let finger = face == 0 && y >= 21 && x % 2 == 1;
                            tone(skin, (1.0 - 0.02 * (y - 18) as f32) * if finger { 0.9 } else { 1.0 } * if x == 0 || x + 1 == w { 0.94 } else { 1.0 })
                        }
                    },
                })
            });
        }
    }

    // ---- Les jambes : le hakama, ses plis, les jambieres claires lacees en biais, les tabi blancs, les sandales.
    for leg in 4..6 {
        for face in 0..6 {
            let (fx, fy, _, _) = face_rect(leg, face, false);
            paint(&mut s, leg, face, false, |x, y, w, h| {
                Some(match face {
                    4 => tone(pants, 0.9),
                    5 => tone(wood, 0.9 * grain(fx + x, fy + y)),
                    _ => match y {
                        0..=13 => {
                            let fold = if (x == 2 || x == 5) && y > 2 { 0.86 } else { 1.0 };
                            let c = cloth(pants, x, y, w, h, fx, fy);
                            tone([c[0], c[1], c[2]], fold)
                        }
                        14..=19 => {
                            let lace = (x + y) % 4 == 0;
                            tone(if lace { mix(wrap, obi, 0.45) } else { wrap }, if y == 14 { 0.85 } else { grain(fx + x, fy + y) })
                        }
                        20..=21 => {
                            // Le tabi blanc ; la bride rouge de la sandale passe entre les orteils.
                            let strap = face == 0 && ((x == 3 || x == 4) || y == 21);
                            if strap { tone(red, if y == 21 { 0.9 } else { 1.0 }) } else { tone(white, 0.96) }
                        }
                        22 => tone(red, 0.8),
                        _ => tone(wood, grain(fx + x, fy + y)),
                    },
                })
            });
        }
    }

    // ---- La seconde couche : le volume des cheveux, le bas du haori qui retombe sur le hakama, le revers des manches.
    for face in [0usize, 1, 2, 3, 4] {
        let (fx, fy, _, _) = face_rect(0, face, true);
        paint(&mut s, 0, face, true, |x, y, w, _| {
            let h = shared::util::hash((fx + x) as i32, (fy + y) as i32, 3, 0xBEEF);
            let keep = match face {
                4 => h % 3 != 0 && !(5..=10).contains(&x) || (x + y) % 5 == 0,
                0 => y < bangs[x].saturating_sub(2) && h % 4 != 0,
                1 => y < 11 && h % 3 != 0,
                _ => y < if from_front(face, x, w) < 2 { 4 } else { 9 } && h % 3 != 0,
            };
            keep.then(|| tone(hair, if h % 5 == 0 { 1.2 } else { 0.96 }))
        });
    }
    // Les pointes de la frange, qui avancent sur le front.
    let (ox, oy, _, _) = face_rect(0, 0, true);
    for (x, y) in [(1usize, 8usize), (2, 6), (5, 6), (6, 5), (9, 5), (10, 6), (13, 6), (14, 8), (4, 5), (11, 5)] {
        px(&mut s, ox + x, oy + y, tone(hair, 0.9));
    }
    for face in 0..4 {
        paint(&mut s, 1, face, true, |x, y, _, _| {
            // Le bas du haori, de l'obi a l'ourlet, et le col blanc.
            if y >= 19 {
                if face == 0 && (7..=8).contains(&x) {
                    None
                } else {
                    Some(if y == 23 { tone(trim, 1.0) } else { tone(jacket, 0.96 - 0.03 * (y - 19) as f32) })
                }
            } else if face == 0 && y < 2 && (4..=11).contains(&x) && !(6..=9).contains(&x) {
                Some(tone(white, 1.0))
            } else {
                None
            }
        });
    }
    for arm in 2..4 {
        for face in 0..4 {
            paint(&mut s, arm, face, true, |_, y, _, _| match y {
                12..=14 => Some(tone(jacket, 0.98 - 0.02 * (y - 12) as f32)),
                15 => Some(tone(trim, 0.95)),
                _ => None,
            });
        }
    }
    for leg in 4..6 {
        for face in 0..4 {
            paint(&mut s, leg, face, true, |x, y, _, _| {
                // Les pans du haori sur le haut des cuisses (pas sur l'entrejambe, au milieu du devant).
                let inner = face == 0 && ((leg == 4 && x >= 6) || (leg == 5 && x <= 1));
                match y {
                    0..=2 if !inner => Some(tone(jacket, 0.9 - 0.03 * y as f32)),
                    3 if !inner => Some(tone(trim, 0.95)),
                    _ => None,
                }
            });
        }
    }

    draw_expressions(&mut s, skin, hair, ink);
    s
}

/// Les quatre expressions du skin de depart, posees sur son visage : yeux clos, bouche ouverte, grimace, effort.
fn draw_expressions(s: &mut [u8], skin: Rgb, hair: Rgb, ink: Rgb) {
    let put = |s: &mut [u8], k: usize, x: usize, y: usize, c: [u8; 4]| {
        let (ex, ey, _, _) = expr_rect(k);
        px(s, ex + x, ey + y, c);
    };
    // Des paupieres : la peau sur les yeux.
    let lids = |s: &mut [u8], k: usize| {
        for y in 8..=11 {
            for x in (2..=5).chain(10..=13) {
                put(s, k, x, y, tone(skin, if y == 11 { 0.95 } else { 1.0 }));
            }
        }
    };
    // 0 : les yeux clos, deux arcs de cils.
    lids(s, 0);
    for (a, b) in [(2usize, 5usize), (10, 13)] {
        for x in a..=b {
            put(s, 0, x, 10, tone(ink, 1.0));
        }
        put(s, 0, if a == 2 { a } else { b }, 9, tone(ink, 1.0));
    }
    // 1 : la parole, une bouche ouverte et sa langue.
    for x in 6..=9 {
        put(s, 1, x, 13, tone([84, 26, 40], 1.0));
    }
    put(s, 1, 7, 14, tone([224, 96, 108], 1.0));
    put(s, 1, 8, 14, tone([224, 96, 108], 0.9));
    put(s, 1, 6, 14, tone(skin, 0.88));
    put(s, 1, 9, 14, tone(skin, 0.88));
    // 2 : la douleur, des yeux plisses en chevrons et une bouche crispee.
    lids(s, 2);
    for (x, y) in [(3usize, 8usize), (4, 9), (5, 9), (3, 10), (12, 8), (11, 9), (10, 9), (12, 10)] {
        put(s, 2, x, y, tone(ink, 1.0));
    }
    for (k, x) in (5..=10).enumerate() {
        put(s, 2, x, 13 + (k % 2), tone([150, 60, 70], 1.0));
    }
    // 3 : l'effort, les sourcils fronces vers le nez et les dents serrees.
    for (x, y) in [(2usize, 6usize), (3, 6), (4, 7), (5, 7), (13, 6), (12, 6), (11, 7), (10, 7)] {
        put(s, 3, x, y, tone(hair, 0.7));
    }
    for x in 6..=9 {
        put(s, 3, x, 13, tone([248, 248, 244], 1.0));
        put(s, 3, x, 14, tone([120, 50, 60], 1.0));
    }
}

thread_local! {
    /// G49 : la case de peau de chaque profil connu (le notre, ceux des joueurs presents), pour l'icone des tetes.
    static PROFILES: std::cell::RefCell<std::collections::HashMap<u64, usize>> = Default::default();
}

pub fn set_profiles(map: std::collections::HashMap<u64, usize>) {
    PROFILES.with(|p| *p.borrow_mut() = map);
}

/// La case de peau d'un profil : celle de son joueur s'il est la, sinon celle par defaut.
pub fn profile_slot(art: u64) -> usize {
    PROFILES.with(|p| p.borrow().get(&art).copied().unwrap_or(DEFAULT))
}

/// Le rectangle (u0, v0, u1, v1) dans l'atlas d'un rectangle de pixels du skin de la case `slot`, un cheveu a
/// l'interieur pour que les voisins ne bavent pas.
fn rect_uv(slot: usize, r: (usize, usize, usize, usize)) -> [f32; 4] {
    let (sx, sy) = origin(slot);
    let (x, y, w, h) = r;
    let (e, at) = (0.02, AT as f32);
    [(sx + x) as f32 + e, (sy + y) as f32 + e, (sx + x + w) as f32 - e, (sy + y + h) as f32 - e].map(|v| v / at).pipe(|r| [r[0], PAGE as f32 + r[1], r[2], PAGE as f32 + r[3]])
}

/// G49 : les faces de la tete d'un skin (premiere couche ou chapeau), dans l'ordre des faces d'une boite (+X, -X,
/// dessus, dessous, devant, derriere), pour une tete de joueur posee.
pub fn head_rects(slot: usize, over: bool) -> [[f32; 4]; 6] {
    let uv = |face: usize| rect_uv(slot, face_rect(0, face, over));
    [uv(3), uv(2), uv(4), uv(5), uv(0), uv(1)]
}

/// Le bras droit entier d'un skin (premiere couche ou manche), dans l'ordre des faces d'une boite : le bras que l'on
/// voit en premiere personne, la main vide.
pub fn arm_rects(slot: usize, over: bool) -> [[f32; 4]; 6] {
    let uv = |face: usize| rect_uv(slot, face_rect(2, face, over));
    [uv(3), uv(2), uv(4), uv(5), uv(0), uv(1)]
}

/// Demi-epaisseur d'un bras ou d'une jambe.
pub const LIMB: f32 = 0.125;
/// De combien le bas d'un membre remonte dans le haut, un peu plus mince : plie, le membre ne s'ouvre pas au pli.
const TUCK: f32 = 0.02;

/// Le modele d'un joueur dont le skin occupe la case `slot`. La tete (0,48 de cote) se pose sur le buste sans
/// jour : le cou, son pivot, est a 1,50, le haut du buste et des bras aussi. Bras et jambes sont en deux pieces,
/// le haut et le bas, qui plient au coude et au genou (`Role::Lower`). Chaque piece a sa seconde couche, a peine
/// plus grande ; devant le visage, les quatre expressions. Les armures, faites pour ces proportions, tombent juste.
pub fn model(slot: usize) -> Model {
    let mut parts = Vec::new();
    let full = |part: usize, over: bool| -> [[f32; 4]; 6] {
        let uv = |face: usize| rect_uv(slot, face_rect(part, face, over));
        // Faces d'une boite : +X (la gauche du personnage), -X (sa droite), dessus, dessous, devant, derriere.
        [uv(3), uv(2), uv(4), uv(5), uv(0), uv(1)]
    };
    // Une moitie de membre : les faces de cote coupees en deux dans la hauteur ; le haut garde le dessus de la
    // partie, le bas son dessous (les faces du pli, cachees, prennent l'autre).
    let half = |part: usize, over: bool, low: bool| -> [[f32; 4]; 6] {
        let side = |face: usize| {
            let (x, y, w, h) = face_rect(part, face, over);
            rect_uv(slot, (x, if low { y + h / 2 } else { y }, w, h / 2))
        };
        let cap = |face: usize| rect_uv(slot, face_rect(part, face, over));
        [side(3), side(2), cap(if low { 5 } else { 4 }), cap(5), side(0), side(1)]
    };
    for over in [false, true] {
        let grow = |g: f32| if over { g } else { 0.0 };
        // La tete et le buste.
        parts.push(Part { c: Vec3::new(0.0, 1.74, 0.0), h: Vec3::splat(0.24 + grow(0.03)), rot: Vec3::ZERO, pivot: Vec3::new(0.0, 1.74, 0.0), leg: 0, uv: full(0, over), role: Role::Whole });
        parts.push(Part { c: Vec3::new(0.0, 1.13, 0.0), h: Vec3::new(0.25, 0.37, 0.125) + Vec3::splat(grow(0.016)), rot: Vec3::ZERO, pivot: Vec3::new(0.0, 1.13, 0.0), leg: 0, uv: full(1, over), role: Role::Whole });
        // Les bras (droit, gauche) puis les jambes : (partie, x, haut, bas, attache, sens du balancement, cote du pli).
        let limbs: [(usize, f32, f32, f32, f32, i8, f32); 4] = [
            (2, -0.375, 1.5, 0.76, 1.47, 1, -1.0),
            (3, 0.375, 1.5, 0.76, 1.47, -1, -1.0),
            (4, -0.125, 0.76, 0.0, 0.76, -1, 1.0),
            (5, 0.125, 0.76, 0.0, 0.76, 1, 1.0),
        ];
        for (part, x, top, bottom, attach, leg, bend_side) in limbs {
            let mid = (top + bottom) / 2.0;
            let g = grow(0.016);
            let pivot = Vec3::new(x, attach, 0.0);
            let hu = (top - mid) / 2.0;
            parts.push(Part { c: Vec3::new(x, mid + hu, 0.0), h: Vec3::new(LIMB + g, hu + g * 0.5, LIMB + g), rot: Vec3::ZERO, pivot, leg, uv: half(part, over, false), role: Role::Whole });
            // Le bas : du pli au bout, et un peu au-dessus du pli, dans le haut.
            let hl = (mid - bottom + TUCK) / 2.0;
            let joint = Vec3::new(x, mid, bend_side * LIMB);
            let thin = LIMB + g - 0.004;
            parts.push(Part { c: Vec3::new(x, bottom + hl - g * 0.5, 0.0), h: Vec3::new(thin, hl + g * 0.5, thin), rot: Vec3::ZERO, pivot, leg, uv: half(part, over, true), role: Role::Lower(joint) });
        }
    }
    // Les expressions : des visages minces juste devant celui de la tete, sous la seconde couche.
    for k in 0..EXPRS.len() {
        let uv = rect_uv(slot, expr_rect(k));
        let c = Vec3::new(0.0, 1.74, 0.24 + 0.009);
        parts.push(Part { c, h: Vec3::new(0.24, 0.24, 0.001), rot: Vec3::ZERO, pivot: c, leg: 0, uv: [uv; 6], role: Role::Face(k as u8) });
    }
    Model { parts }
}

/// Le personnage pour Blockbench : ses pieces au repos (sans les expressions, que seul le jeu montre) et le skin, dans
/// un .bbmodel de 128 pixels. On y repeint le skin sur le modele ; la texture enregistree en skin.png se lit dans
/// l'editeur de skin (« Importer »). Les proportions, elles, restent ici : les armures et les plis en dependent.
pub fn bbmodel(skin: &[u8]) -> Result<String, String> {
    let (sx, sy, at) = (origin(DEFAULT).0 as f32, origin(DEFAULT).1 as f32, AT as f32);
    let mut m = model(DEFAULT);
    m.parts.retain(|p| p.plain());
    // Les faces, ramenees de la case de l'atlas a une image qui n'a que le skin, en haut a gauche.
    for p in &mut m.parts {
        for uv in &mut p.uv {
            *uv = [(uv[0] * at - sx) / at, ((uv[1] - PAGE as f32) * at - sy) / at, (uv[2] * at - sx) / at, ((uv[3] - PAGE as f32) * at - sy) / at];
        }
    }
    let mut img = crate::atlas::Img(vec![0; AT * AT * 4]);
    for y in 0..SIZE {
        img.0[y * AT * 4..y * AT * 4 + SIZE * 4].copy_from_slice(&skin[y * SIZE * 4..(y + 1) * SIZE * 4]);
    }
    crate::assets::bbmodel("joueur", (0, 0, SIZE), 0.0, &m, &img)
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}

/// Lit un skin dans une image PNG de 128 x 128, ou de Minecraft : 64 x 64, ou 64 x 32, l'ancien format (bras et
/// jambes gauches y sont copies des droits). Un skin de Minecraft est agrandi deux fois, sans expressions : la
/// marge ou elles vivent y est videe, Minecraft n'y garantit rien.
pub fn decode(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut dec = png::Decoder::new(data);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("image illisible : {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("image illisible : {e}"))?;
    let (w, h) = (info.width as usize, info.height as usize);
    if !((w == SIZE && h == SIZE) || (w == 64 && (h == 64 || h == 32))) {
        return Err(format!("un skin fait 128 x 128 ou 64 x 64 pixels (celui-ci : {w} x {h})"));
    }
    let n = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        _ => return Err("format de couleurs non pris en charge".into()),
    };
    let read = |x: usize, y: usize| -> [u8; 4] {
        let p = &buf[(y * w + x) * n..];
        match n {
            4 => [p[0], p[1], p[2], p[3]],
            3 => [p[0], p[1], p[2], 255],
            2 => [p[0], p[0], p[0], p[1]],
            _ => [p[0], p[0], p[0], 255],
        }
    };
    let mut skin = vec![0u8; BYTES];
    if w == SIZE {
        for y in 0..SIZE {
            for x in 0..SIZE {
                px(&mut skin, x, y, read(x, y));
            }
        }
    } else {
        // Le skin de Minecraft, a sa taille, puis chaque pixel en carre de K.
        let mut small = vec![[0u8; 4]; 64 * 64];
        for y in 0..h {
            for x in 0..64 {
                small[y * 64 + x] = read(x, y);
            }
        }
        if h == 32 {
            for (from, to) in [(2, 3), (4, 5)] {
                for face in 0..6 {
                    let (ax, ay, fw, fh) = face_rect_at(from, face, false, 1);
                    let (bx, by, _, _) = face_rect_at(to, face, false, 1);
                    for y in 0..fh {
                        for x in 0..fw {
                            small[(by + y) * 64 + bx + fw - 1 - x] = small[(ay + y) * 64 + ax + x];
                        }
                    }
                }
            }
        }
        for y in 0..SIZE {
            for x in 0..SIZE {
                px(&mut skin, x, y, small[(y / K) * 64 + x / K]);
            }
        }
        for k in 0..EXPRS.len() {
            let (ex, ey, ew, eh) = expr_rect(k);
            for y in ey..ey + eh {
                for x in ex..ex + ew {
                    px(&mut skin, x, y, [0; 4]);
                }
            }
        }
    }
    // La premiere couche est toujours pleine : un trou y laisserait voir a travers le corps.
    for part in 0..6 {
        for face in 0..6 {
            let (x0, y0, w, h) = face_rect(part, face, false);
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    skin[(y * SIZE + x) * 4 + 3] = 255;
                }
            }
        }
    }
    Ok(skin)
}

pub fn encode(skin: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, SIZE as u32, SIZE as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut w) = enc.write_header() {
            let _ = w.write_image_data(skin);
        }
    }
    out
}

/// Le skin enregistre du joueur, ou celui de depart.
pub fn load() -> Vec<u8> {
    crate::plat::load(FILE).and_then(|d| decode(&d).ok()).unwrap_or_else(default_skin)
}

pub fn save(skin: &[u8]) -> Result<(), String> {
    crate::plat::store(FILE, &encode(skin))
}

/// Dessine un personnage dans l'interface : `view` l'oriente, `walk` balance ses membres, `feet` est la
/// place de ses pieds et `scale` la taille d'un bloc a l'ecran.
pub fn doll(ui: &mut Ui, model: &Model, view: Mat3, walk: f32, cx: f32, feet: f32, scale: f32) {
    let mut faces: Vec<(f32, [[f32; 2]; 4], [[f32; 2]; 4], f32)> = Vec::new();
    for p in model.parts.iter().filter(|p| p.plain()) {
        let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        if p.leg != 0 {
            q = Quat::from_rotation_x(walk.sin() * 0.6 * p.leg as f32) * q;
        }
        let center = p.pivot + q * (p.c - p.pivot);
        for (f, (n, corners)) in crate::mesh::FACES.iter().enumerate() {
            let normal = view * (q * Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32));
            if normal.z <= 0.01 {
                continue;
            }
            let (mut pts, mut uvs, mut depth) = ([[0.0; 2]; 4], [[0.0; 2]; 4], 0.0);
            for k in 0..4 {
                let v = view * (center + q * ((Vec3::from(corners[k]) * 2.0 - Vec3::ONE) * p.h));
                pts[k] = [cx + v.x * scale, feet - v.y * scale];
                depth += v.z / 4.0;
                let [a, b] = crate::mesh::UVS[k];
                uvs[k] = [p.uv[f][0] + a * (p.uv[f][2] - p.uv[f][0]), p.uv[f][1] + b * (p.uv[f][3] - p.uv[f][1])];
            }
            faces.push((depth, pts, uvs, crate::mesh::SHADE[f] as f32 / 255.0));
        }
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, pts, uvs, shade) in faces {
        ui.quad4(pts, uvs, [[shade, shade, shade, 1.0]; 4]);
    }
}

// ---------------------------------------------------------------------------------------------
// L'editeur.

/// Ce que l'editeur demande a qui l'affiche.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Ask {
    Nothing,
    /// Fermer l'editeur.
    Close,
    /// Le skin vient d'etre enregistre : il faut le montrer aux autres joueurs.
    Saved,
}

pub const TOOLS: [&str; 4] = ["Pinceau", "Gomme", "Pot", "Pipette"];

pub struct Editor {
    /// Le skin en cours de dessin.
    pub px: Vec<u8>,
    /// Il a change depuis la derniere fois qu'on l'a envoye dans l'atlas.
    pub dirty: bool,
    part: usize,
    face: usize,
    over: bool,
    tool: usize,
    color: [u8; 3],
    mirror: bool,
    undo: Vec<Vec<u8>>,
    /// Angle du personnage dans l'apercu ; il tourne tout seul tant qu'on ne le saisit pas.
    spin: f32,
    held: bool,
    /// Ce qui est enregistre : « Retour » sans enregistrer y revient.
    saved: Vec<u8>,
    pub note: String,
    /// Onglet : 0 l'editeur, 1 la bibliotheque.
    pub tab: usize,
}

/// La palette : des gris, puis huit teintes en cinq tons.
fn palette() -> Vec<[u8; 3]> {
    let mut out: Vec<[u8; 3]> = [0u8, 40, 80, 120, 160, 200, 230, 255].iter().map(|v| [*v, *v, *v]).collect();
    let hues: [[f32; 3]; 8] = [[1.0, 0.1, 0.1], [1.0, 0.5, 0.1], [1.0, 0.9, 0.2], [0.3, 0.8, 0.25], [0.15, 0.75, 0.75], [0.2, 0.4, 1.0], [0.6, 0.3, 0.9], [1.0, 0.4, 0.7]];
    for tone in [0.35f32, 0.6, 0.85, 1.0, 1.25] {
        for h in hues {
            // Au-dela de 1, le ton tire vers le blanc.
            out.push(h.map(|c| if tone <= 1.0 { (c * tone * 255.0) as u8 } else { ((c + (1.0 - c) * (tone - 1.0) * 2.4).min(1.0) * 255.0) as u8 }));
        }
    }
    // Quelques teintes de peau et de cuir.
    out.extend([[255, 224, 196], [255, 214, 180], [232, 180, 140], [196, 140, 100], [150, 100, 70], [110, 70, 48], [80, 52, 36], [50, 34, 26]]);
    out
}

fn button(ui: &mut Ui, mouse: (f32, f32), x: f32, y: f32, w: f32, h: f32, s: f32, text: &str, on: bool) -> bool {
    let hot = mouse.0 >= x && mouse.0 < x + w && mouse.1 >= y && mouse.1 < y + h;
    let fill = match (on, hot) {
        (true, _) => [0.85, 0.65, 0.16, 1.0],
        (false, true) => [0.34, 0.34, 0.44, 1.0],
        (false, false) => [0.17, 0.17, 0.23, 1.0],
    };
    ui.bevel(x, y, w, h, s, fill, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
    ui.text((x + (w - Ui::text_width(text, s)) / 2.0).floor(), (y + (h - 8.0 * s) / 2.0).floor(), s, text, [1.0; 4]);
    hot
}

impl Editor {
    pub fn open() -> Editor {
        let px = load();
        Editor { saved: px.clone(), px, dirty: true, part: 0, face: 0, over: false, tool: 0, color: [232, 72, 84], mirror: false, undo: Vec::new(), spin: 0.5, held: false, note: String::new(), tab: 0 }
    }

    /// Prend un skin venu d'ailleurs (un fichier, la bibliotheque) comme point de depart.
    pub fn take(&mut self, px: Vec<u8>) {
        self.remember();
        self.px = px;
        self.dirty = true;
    }

    /// Ce qui etait enregistre : pour le remettre si l'on quitte sans enregistrer.
    pub fn saved(&self) -> &[u8] {
        &self.saved
    }

    fn remember(&mut self) {
        self.undo.push(self.px.clone());
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
    }

    /// Les visages des expressions sont en cours de dessin (la septieme partie).
    fn faces(&self) -> bool {
        self.part == 6
    }

    /// Le rectangle de la face en cours dans l'image.
    fn rect(&self) -> (usize, usize, usize, usize) {
        if self.faces() {
            expr_rect(self.face.min(EXPRS.len() - 1))
        } else {
            face_rect(self.part, self.face, self.over)
        }
    }

    /// Ce que l'on devine sous un pixel transparent de la face en cours : la premiere couche sous la seconde, le
    /// visage sous une expression. Rien sous la premiere couche, toujours pleine.
    fn under(&self) -> Option<(usize, usize)> {
        if self.faces() {
            let (x, y, _, _) = face_rect(0, 0, false);
            Some((x, y))
        } else if self.over {
            let (x, y, _, _) = face_rect(self.part, self.face, false);
            Some((x, y))
        } else {
            None
        }
    }

    /// Pose l'outil sur le pixel (x, y) de la face en cours ; `first` : le trait commence.
    fn paint(&mut self, x: usize, y: usize, first: bool) {
        let (x0, y0, w, h) = self.rect();
        let at = |px: &[u8], x: usize, y: usize| get(px, x0 + x, y0 + y);
        match self.tool {
            3 => {
                let c = at(&self.px, x, y);
                if c[3] > 0 {
                    self.color = [c[0], c[1], c[2]];
                }
                self.tool = 0;
            }
            2 => {
                if !first {
                    return;
                }
                // Remplit la plage de pixels de meme couleur qui touche celui-ci, sans sortir de la face.
                let (from, to) = (at(&self.px, x, y), [self.color[0], self.color[1], self.color[2], 255]);
                if from == to {
                    return;
                }
                let mut todo = vec![(x, y)];
                while let Some((cx, cy)) = todo.pop() {
                    if at(&self.px, cx, cy) != from {
                        continue;
                    }
                    set(&mut self.px, x0 + cx, y0 + cy, to);
                    if cx > 0 {
                        todo.push((cx - 1, cy));
                    }
                    if cy > 0 {
                        todo.push((cx, cy - 1));
                    }
                    if cx + 1 < w {
                        todo.push((cx + 1, cy));
                    }
                    if cy + 1 < h {
                        todo.push((cx, cy + 1));
                    }
                }
                self.dirty = true;
            }
            tool => {
                // La gomme n'efface que la seconde couche et les expressions : la premiere couche reste pleine.
                if tool == 1 && !self.over && !self.faces() {
                    return;
                }
                let c = if tool == 1 { [0, 0, 0, 0] } else { [self.color[0], self.color[1], self.color[2], 255] };
                set(&mut self.px, x0 + x, y0 + y, c);
                if self.mirror {
                    set(&mut self.px, x0 + w - 1 - x, y0 + y, c);
                }
                self.dirty = true;
            }
        }
    }

    /// Dessine l'editeur dans le cadre (x, y, w, h). `click` : le bouton vient d'etre enfonce ; `down` : il est tenu.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, ui: &mut Ui, model: &Model, mouse: (f32, f32), click: bool, down: bool, x: f32, y: f32, w: f32, h: f32, s: f32, dt: f32) -> Ask {
        let mut ask = Ask::Nothing;
        let bh = 14.0 * s;
        let hit = |bx: f32, by: f32, bw: f32, bhh: f32| mouse.0 >= bx && mouse.0 < bx + bw && mouse.1 >= by && mouse.1 < by + bhh;

        // ---- A gauche : le personnage, que l'on fait tourner en le saisissant.
        let (pw, ph) = (96.0 * s, h - 34.0 * s);
        ui.bevel(x, y, pw, ph, s, [0.04, 0.05, 0.11, 1.0], [0.06, 0.06, 0.09, 1.0], [0.3, 0.3, 0.38, 1.0]);
        if click && hit(x, y, pw, ph) {
            self.held = true;
        }
        if !down {
            self.held = false;
        }
        if self.held {
            self.spin = (mouse.0 - (x + pw / 2.0)) / (pw / 2.0) * 3.2;
        } else if let Some(fixed) = std::env::var("EPICUBE_SPIN").ok().and_then(|v| v.parse::<f32>().ok()) {
            // Aide au developpement : l'apercu fige a cet angle.
            self.spin = fixed;
        } else {
            self.spin += dt * 0.6;
        }
        let view = Mat3::from_rotation_x(0.14) * Mat3::from_rotation_y(self.spin);
        let scale = ((ph - 14.0 * s) / 2.15).min(pw / 1.25);
        doll(ui, model, view, (self.spin * 2.0).sin() * 0.25, x + pw / 2.0, y + ph - 7.0 * s, scale);

        // ---- Au milieu : les parties du corps, les faces, et la face choisie en grand.
        let mx = x + pw + 8.0 * s;
        // Les six parties sur deux rangees, les visages des expressions au bout de la troisieme, apres les faces.
        for (k, name) in PARTS.iter().enumerate() {
            let (bx, by) = if k < 6 { (mx + (k % 3) as f32 * 62.0 * s, y + (k / 3) as f32 * (bh + 2.0 * s)) } else { (mx + 124.0 * s, y + 2.0 * (bh + 2.0 * s) + 2.0 * s) };
            if button(ui, mouse, bx, by, 60.0 * s, bh, s, name, self.part == k) && click {
                self.part = k;
                if self.faces() {
                    self.face = self.face.min(EXPRS.len() - 1);
                }
            }
        }
        let fy = y + 2.0 * (bh + 2.0 * s) + 2.0 * s;
        let names: &[&str] = if self.faces() { &EXPRS } else { &FACES };
        for (k, name) in names.iter().enumerate() {
            // Deux colonnes a gauche du bouton des visages, puis deux rangees.
            let bx = mx + (k % 2) as f32 * 62.0 * s;
            let by = fy + (k / 2) as f32 * (bh + 2.0 * s);
            if button(ui, mouse, bx, by, 60.0 * s, bh, s, name, self.face == k) && click {
                self.face = k;
            }
        }
        let (x0, y0, fw, fh) = self.rect();
        let cy = fy + 3.0 * (bh + 2.0 * s) + 4.0 * s;
        let room = (y + h - 34.0 * s - cy).max(40.0 * s);
        let cell = ((186.0 * s / fw as f32).min(room / fh as f32) / s).floor().max(2.0) * s;
        let cx = mx + ((186.0 * s - cell * fw as f32) / 2.0).floor();
        ui.rect(cx - s, cy - s, cell * fw as f32 + 2.0 * s, cell * fh as f32 + 2.0 * s, [0.0, 0.0, 0.0, 1.0]);
        for py in 0..fh {
            for px_ in 0..fw {
                let (qx, qy) = (cx + px_ as f32 * cell, cy + py as f32 * cell);
                // Un damier sous les pixels transparents de la seconde couche.
                let dark = (px_ + py) % 2 == 0;
                ui.rect(qx, qy, cell, cell, if dark { [0.22, 0.22, 0.26, 1.0] } else { [0.3, 0.3, 0.34, 1.0] });
                let c = get(&self.px, x0 + px_, y0 + py);
                if c[3] > 0 {
                    ui.rect(qx, qy, cell - s * 0.5, cell - s * 0.5, [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]);
                } else if let Some((ux, uy)) = self.under() {
                    // Sous un pixel vide de la seconde couche, on devine la premiere ; sous une expression, le visage.
                    let u = get(&self.px, ux + px_, uy + py);
                    ui.rect(qx + cell * 0.25, qy + cell * 0.25, cell * 0.5, cell * 0.5, [u[0] as f32 / 255.0, u[1] as f32 / 255.0, u[2] as f32 / 255.0, 0.55]);
                }
            }
        }
        if down && hit(cx, cy, cell * fw as f32, cell * fh as f32) {
            if click {
                self.remember();
            }
            let (px_, py) = (((mouse.0 - cx) / cell) as usize, ((mouse.1 - cy) / cell) as usize);
            self.paint(px_.min(fw - 1), py.min(fh - 1), click);
        }

        // ---- A droite : la couche, les outils, la couleur.
        let rx = mx + 194.0 * s;
        let rw = (x + w - rx).max(96.0 * s);
        let half = (rw - 2.0 * s) / 2.0;
        if button(ui, mouse, rx, y, half, bh, s, "Couche 1", !self.over) && click {
            self.over = false;
        }
        if button(ui, mouse, rx + half + 2.0 * s, y, half, bh, s, "Couche 2", self.over) && click {
            self.over = true;
        }
        for (k, name) in TOOLS.iter().enumerate() {
            let (bx, by) = (rx + (k % 2) as f32 * (half + 2.0 * s), y + (1 + k / 2) as f32 * (bh + 2.0 * s));
            if button(ui, mouse, bx, by, half, bh, s, name, self.tool == k) && click {
                self.tool = k;
            }
        }
        let ty = y + 3.0 * (bh + 2.0 * s);
        if button(ui, mouse, rx, ty, half, bh, s, "Miroir", self.mirror) && click {
            self.mirror = !self.mirror;
        }
        if button(ui, mouse, rx + half + 2.0 * s, ty, half, bh, s, "Annuler", false) && click {
            if let Some(before) = self.undo.pop() {
                self.px = before;
                self.dirty = true;
            }
        }
        // La couleur en main, puis la palette.
        let py0 = ty + bh + 5.0 * s;
        ui.rect(rx, py0, rw, 9.0 * s, [0.0, 0.0, 0.0, 1.0]);
        ui.rect(rx + s, py0 + s, rw - 2.0 * s, 7.0 * s, [self.color[0] as f32 / 255.0, self.color[1] as f32 / 255.0, self.color[2] as f32 / 255.0, 1.0]);
        let sw = (rw / 8.0).floor();
        for (k, c) in palette().into_iter().enumerate() {
            let (qx, qy) = (rx + (k % 8) as f32 * sw, py0 + 12.0 * s + (k / 8) as f32 * sw);
            ui.rect(qx, qy, sw - s, sw - s, [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]);
            if c == self.color {
                ui.rect(qx, qy + sw - 2.0 * s, sw - s, s, [1.0; 4]);
            }
            if click && hit(qx, qy, sw - s, sw - s) {
                self.color = c;
                if self.tool == 1 || self.tool == 3 {
                    self.tool = 0;
                }
            }
        }

        // ---- En bas : enregistrer, repartir du skin de depart, lire ou ecrire le fichier, revenir.
        let by = y + h - 28.0 * s;
        let bw = ((w - 8.0 * s) / 5.0).floor();
        let at = |k: usize| x + k as f32 * (bw + 2.0 * s);
        if button(ui, mouse, at(0), by, bw, bh, s, "Enregistrer", false) && click {
            match save(&self.px) {
                Ok(()) => {
                    self.saved = self.px.clone();
                    self.note = "Skin enregistré.".into();
                    ask = Ask::Saved;
                }
                Err(e) => self.note = format!("Enregistrement impossible : {e}"),
            }
        }
        if button(ui, mouse, at(1), by, bw, bh, s, "Skin de départ", false) && click {
            self.take(default_skin());
        }
        if button(ui, mouse, at(2), by, bw, bh, s, "Importer", false) && click {
            // Un skin de Minecraft pose dans le dossier du jeu sous le nom « skin.png ».
            match std::fs::read("skin.png").map_err(|_| "posez un fichier skin.png (128 x 128 ou 64 x 64) dans le dossier du jeu".to_string()).and_then(|d| decode(&d)) {
                Ok(px) => {
                    self.take(px);
                    self.note = "skin.png importé : enregistrez pour le garder.".into();
                }
                Err(e) => self.note = format!("Import : {e}."),
            }
        }
        if button(ui, mouse, at(3), by, bw, bh, s, "Exporter", false) && click {
            self.note = match std::fs::write("skin.png", encode(&self.px)) {
                Ok(()) => "Écrit dans skin.png, dans le dossier du jeu.".into(),
                Err(e) => format!("Export impossible : {e}"),
            };
        }
        if button(ui, mouse, at(4), by, bw, bh, s, "Retour", false) && click {
            ask = Ask::Close;
        }
        ui.text(x, by + bh + 4.0 * s, s, &self.note, [0.6, 1.0, 0.6, 1.0]);
        ask
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_tile_the_image_without_overlap() {
        // Chaque pixel d'une face n'appartient qu'a elle, sur les deux couches.
        let mut owner = vec![0u16; SIZE * SIZE];
        for over in [false, true] {
            for part in 0..6 {
                for face in 0..6 {
                    let (x0, y0, w, h) = face_rect(part, face, over);
                    assert!(x0 + w <= SIZE && y0 + h <= SIZE);
                    for y in y0..y0 + h {
                        for x in x0..x0 + w {
                            assert_eq!(owner[y * SIZE + x], 0, "partie {part}, face {face}");
                            owner[y * SIZE + x] = 1;
                        }
                    }
                }
            }
        }
        // Les visages des expressions tiennent dans la marge, sans toucher une face.
        for k in 0..EXPRS.len() {
            let (x0, y0, w, h) = expr_rect(k);
            assert!(x0 + w <= SIZE && y0 + h <= SIZE);
            assert_eq!((w, h), (face_rect(0, 0, false).2, face_rect(0, 0, false).3));
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    assert_eq!(owner[y * SIZE + x], 0, "expression {k}");
                    owner[y * SIZE + x] = 1;
                }
            }
        }
        // Le plan de Minecraft, deux fois plus fin : le visage en (16, 16), seize pixels de cote.
        assert_eq!(face_rect(0, 0, false), (16, 16, 16, 16));
        assert_eq!(face_rect(1, 0, false), (40, 40, 16, 24));
        assert_eq!(face_rect(3, 0, false), (72, 104, 8, 24));
    }

    #[test]
    fn minecraft_skins_are_doubled() {
        // Un skin de 64 x 64 : chaque pixel devient un carre de deux, la marge des expressions est videe.
        let mut small = vec![0u8; 64 * 64 * 4];
        for (i, v) in small.iter_mut().enumerate() {
            *v = (i * 7 % 251) as u8;
        }
        let mut png = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut png, 64, 64);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&small).unwrap();
        }
        let big = decode(&png).unwrap();
        let at = |x: usize, y: usize| [0, 1, 2].map(|c| small[(y * 64 + x) * 4 + c]);
        // Le coin du visage (8, 8) et un pixel de la jambe gauche (20, 52).
        for (x, y) in [(8, 8), (20, 52), (45, 20)] {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                assert_eq!(get(&big, 2 * x + dx, 2 * y + dy)[..3], at(x, y));
            }
        }
        let (ex, ey, _, _) = expr_rect(0);
        assert_eq!(get(&big, ex + 3, ey + 3)[3], 0);
        assert!(decode(&encode(&vec![0; BYTES])).is_ok());
    }

    #[test]
    fn the_model_is_closed_at_the_neck_and_bends() {
        let m = model(DEFAULT);
        let (head, body) = (&m.parts[0], &m.parts[1]);
        // La tete se pose sur le buste, les bras partent du haut du buste.
        assert!((head.c.y - head.h.y - (body.c.y + body.h.y)).abs() < 1e-5);
        let arm_top = m.parts[2].c.y + m.parts[2].h.y;
        assert!((arm_top - (body.c.y + body.h.y)).abs() < 1e-5);
        // Bras et jambes : un haut, un bas qui plie, dans chaque couche ; quatre expressions.
        let lower = m.parts.iter().filter(|p| matches!(p.role, Role::Lower(_))).count();
        let faces = m.parts.iter().filter(|p| matches!(p.role, Role::Face(_))).count();
        assert_eq!((lower, faces), (8, 4));
        // Le bas d'un membre rejoint le haut au pli : il monte jusqu'au-dessus du pli.
        for w in m.parts.windows(2) {
            if let Role::Lower(joint) = w[1].role {
                assert!(w[1].c.y + w[1].h.y > joint.y && w[0].c.y - w[0].h.y <= joint.y + 1e-5);
                assert_eq!((w[0].pivot, w[0].leg), (w[1].pivot, w[1].leg));
            }
        }
        // Les pieds touchent le sol.
        let low = m.parts.iter().filter(|p| p.plain()).map(|p| p.c.y - p.h.y).fold(f32::MAX, f32::min);
        assert!(low.abs() < 0.02, "{low}");
    }

    /// Ecrit le personnage et le skin de depart pour Blockbench, dans exemples/blockbench/joueur.bbmodel :
    /// cargo test -p client --lib ecrire_le_joueur_blockbench -- --ignored
    #[test]
    #[ignore]
    fn ecrire_le_joueur_blockbench() {
        std::fs::create_dir_all("../exemples/blockbench").unwrap();
        std::fs::write("../exemples/blockbench/joueur.bbmodel", bbmodel(&default_skin()).unwrap()).unwrap();
    }

    #[test]
    fn the_character_goes_to_blockbench() {
        let doc: serde_json::Value = serde_json::from_str(&bbmodel(&default_skin()).unwrap()).unwrap();
        // Tete, buste, et le haut et le bas de chaque membre, dans les deux couches ; la texture a la taille du skin.
        assert_eq!(doc["elements"].as_array().unwrap().len(), 2 * (2 + 8));
        assert_eq!(doc["resolution"]["width"], SIZE);
        // Le visage pointe sur le visage du skin.
        let head = &doc["elements"][0]["faces"]["north"]["uv"];
        let (x, y, w, _) = face_rect(0, 0, false);
        let us: Vec<f64> = head.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!((us[0].min(us[2]), us[1].min(us[3]), (us[2] - us[0]).abs()), (x as f64, y as f64, w as f64));
    }

    #[test]
    fn the_default_skin_has_its_expressions() {
        let skin = default_skin();
        for k in 0..EXPRS.len() {
            let (x0, y0, w, h) = expr_rect(k);
            let opaque = (y0..y0 + h).flat_map(|y| (x0..x0 + w).map(move |x| (x, y))).filter(|(x, y)| get(&skin, *x, *y)[3] > 0).count();
            // Quelques pixels, pas tout le visage : le reste du visage reste celui de la tete.
            assert!(opaque > 3 && opaque < w * h / 2, "expression {k} : {opaque} pixels");
        }
    }

    #[test]
    fn skins_survive_the_png() {
        let skin = default_skin();
        assert_eq!(decode(&encode(&skin)).unwrap(), skin);
        assert!(decode(b"pas une image").is_err());
        // Le skin de depart couvre toute la premiere couche.
        for part in 0..6 {
            for face in 0..6 {
                let (x, y, _, _) = face_rect(part, face, false);
                assert_eq!(get(&skin, x, y)[3], 255);
            }
        }
        // Les cases de l'atlas tiennent dans la moitie basse de leur page, sous les vues du panorama.
        let (x, y) = origin(SLOTS - 1);
        assert!(x + SIZE <= AT && y + SIZE <= AT && origin(0).1 >= AT / 2);
        assert!(PAGE < crate::atlas::PAGES + 2);
    }

    #[test]
    fn the_editor_paints_fills_mirrors_and_undoes() {
        let mut ed = Editor { px: default_skin(), saved: default_skin(), dirty: false, part: 1, face: 0, over: false, tool: 0, color: [1, 2, 3], mirror: true, undo: Vec::new(), spin: 0.0, held: false, note: String::new(), tab: 0 };
        // Les expressions se peignent et s'effacent dans leur visage.
        ed.part = 6;
        ed.face = 1;
        let (ex, ey, _, _) = expr_rect(1);
        ed.paint(0, 0, true);
        assert_eq!(get(&ed.px, ex, ey), [1, 2, 3, 255]);
        ed.tool = 1;
        ed.paint(0, 0, true);
        assert_eq!(get(&ed.px, ex, ey)[3], 0);
        ed.tool = 0;
        ed.part = 1;
        ed.face = 0;
        ed.px = default_skin();
        let (x0, y0, w, _) = face_rect(1, 0, false);
        // Le pinceau, en miroir : le pixel et son symetrique.
        ed.remember();
        ed.paint(1, 2, true);
        assert_eq!(get(&ed.px, x0 + 1, y0 + 2), [1, 2, 3, 255]);
        assert_eq!(get(&ed.px, x0 + w - 2, y0 + 2), [1, 2, 3, 255]);
        // La gomme ne troue pas la premiere couche ; elle efface la seconde.
        ed.tool = 1;
        ed.paint(1, 2, true);
        assert_eq!(get(&ed.px, x0 + 1, y0 + 2)[3], 255);
        ed.over = true;
        let (ox, oy, _, _) = face_rect(1, 0, true);
        ed.tool = 0;
        ed.paint(0, 0, true);
        ed.tool = 1;
        ed.paint(0, 0, true);
        assert_eq!(get(&ed.px, ox, oy)[3], 0);
        // Le pot remplit une plage sans sortir de la face ; la pipette reprend une couleur.
        ed.over = false;
        ed.part = 4;
        ed.tool = 2;
        ed.color = [9, 9, 9];
        let before = ed.px.clone();
        ed.paint(0, 0, true);
        let (lx, ly, lw, lh) = face_rect(4, 0, false);
        assert_eq!(get(&ed.px, lx, ly), [9, 9, 9, 255]);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let inside = x >= lx && x < lx + lw && y >= ly && y < ly + lh;
                assert!(inside || get(&ed.px, x, y) == get(&before, x, y), "le pot a deborde en {x}, {y}");
            }
        }
        ed.tool = 3;
        ed.color = [0, 0, 0];
        ed.paint(0, 0, true);
        assert_eq!((ed.color, ed.tool), ([9, 9, 9], 0));
        // Annuler revient au skin d'avant le premier trait.
        let first = ed.undo.first().cloned().unwrap();
        ed.px = first.clone();
        assert_eq!(ed.px, default_skin());
    }
}

