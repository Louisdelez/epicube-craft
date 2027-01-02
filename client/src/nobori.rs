//! Les bannieres nobori, cote client : l'etoffe de chacune (sa couleur, puis ses motifs l'un sur l'autre) est
//! peinte a la demande dans une case de l'atlas ; la hampe, la traverse et l'etoffe qui ondule se dessinent a
//! chaque image, comme les creatures (dans Minecraft, c'est le rendu de l'entite de bloc : BannerRenderer).
//!
//! Chaque motif est une forme : ce qu'il couvre de l'etoffe (`coverage`). Les formes sont les notres, dessinees
//! ici ; les emblemes sont ceux du jeu (lanterne hantee, chrysantheme, mitsudomoe...).
use crate::gfx::{Gfx, Vtx};
use crate::{push_box, Tex};
use glam::Vec3;
use shared::blocks::{self, t, B};
use shared::dyes;
use shared::nobori as n;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// L'etoffe, en points : deux fois plus haute que large, comme celle de Minecraft (20 x 40).
pub const W: usize = 32;
pub const H: usize = 64;
/// Le milieu de l'etoffe, et le coin des emblemes (24 points de cote).
const CX: f32 = 16.0;
const CY: f32 = 32.0;
const EMBLEM: i32 = 24;

/// La lanterne hantee chochin-obake : son chapeau, son oeil unique, sa gueule et sa langue pendante. Chaque
/// embleme symetrique est dessine par sa moitie gauche.
const CHOCHIN: [&str; 24] = [
    ".........###",
    "........####",
    "......######",
    "....########",
    "...#########",
    "...#########",
    "...######...",
    "...####.....",
    "...###......",
    "...###...###",
    "...###...###",
    "...###......",
    "...####.....",
    "...######...",
    "...#########",
    "........####",
    "........####",
    "...####.####",
    "...####.####",
    "....###.####",
    ".....##.####",
    ".........###",
    ".........###",
    "..........##",
];

/// Le crane dokuro : ses orbites, son nez, ses dents.
const DOKURO: [&str; 24] = [
    "......######",
    "....########",
    "...#########",
    "..##########",
    ".###########",
    ".###########",
    ".###########",
    ".###########",
    ".###.....###",
    ".##.......##",
    ".##.......##",
    ".##.......##",
    ".###.....##.",
    ".#########..",
    "..########..",
    "...#########",
    "....########",
    "....########",
    "....#.##.##.",
    "....#.##.##.",
    "....#.##.##.",
    "....########",
    ".....#######",
    "............",
];

/// Le sanglier inoshishi, de face : ses oreilles, ses yeux, son groin et ses defenses.
const INOSHISHI: [&str; 24] = [
    "............",
    "............",
    ".##.........",
    ".###........",
    ".####..#####",
    "..##########",
    "..##########",
    "..##########",
    "..###..#####",
    "..###..#####",
    "..##########",
    "..##########",
    "#..#########",
    "#..####..###",
    "##.####..###",
    "##.####..###",
    ".###########",
    ".###########",
    "..##########",
    "...#########",
    ".....#######",
    "............",
    "............",
    "............",
];

/// Un embleme dessine par sa moitie gauche couvre-t-il le point (x, y) de l'etoffe ?
fn mirrored(rows: &[&str; 24], x: usize, y: usize) -> bool {
    let (ex, ey) = (x as i32 - (W as i32 - EMBLEM) / 2, y as i32 - (H as i32 - EMBLEM) / 2);
    if !(0..EMBLEM).contains(&ex) || !(0..EMBLEM).contains(&ey) {
        return false;
    }
    let k = if ex < EMBLEM / 2 { ex } else { EMBLEM - 1 - ex };
    rows[ey as usize].as_bytes()[k as usize] == b'#'
}

/// Ce que le motif couvre du point (x, y) de l'etoffe, y vers le bas : 0 rien, 1 tout (les degrades bokashi
/// passent de l'un a l'autre).
pub fn coverage(pattern: u8, x: usize, y: usize) -> f32 {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    let (u, v) = (fx / W as f32, fy / H as f32);
    // Du milieu de l'etoffe : l'ecart, la distance et l'angle (0 vers la droite, en tournant vers le bas).
    let (dx, dy) = (fx - CX, fy - CY);
    let r = dx.hypot(dy);
    let th = dy.atan2(dx).rem_euclid(TAU);
    // Distance (en points) a chacune des deux diagonales de l'etoffe.
    let down = (fy - 2.0 * fx) / 5f32.sqrt();
    let up = (fy - (H as f32 - 2.0 * fx)) / 5f32.sqrt();
    // Dents de scie : 0 a chaque multiple de `period`, 1 au milieu.
    let tooth = |p: f32, period: f32| 1.0 - ((p / period).fract() - 0.5).abs() * 2.0;
    let on = match pattern {
        n::SQUARE_BOTTOM_LEFT => x < 11 && y >= 43,
        n::SQUARE_BOTTOM_RIGHT => x >= 21 && y >= 43,
        n::SQUARE_TOP_LEFT => x < 11 && y < 21,
        n::SQUARE_TOP_RIGHT => x >= 21 && y < 21,
        n::STRIPE_BOTTOM => y >= 43,
        n::STRIPE_TOP => y < 21,
        n::STRIPE_LEFT => x < 11,
        n::STRIPE_RIGHT => x >= 21,
        n::STRIPE_CENTER => (11..21).contains(&x),
        n::STRIPE_MIDDLE => (26..38).contains(&y),
        n::STRIPE_DOWNRIGHT => down.abs() < 4.5,
        n::STRIPE_DOWNLEFT => up.abs() < 4.5,
        // Quatre rayures de quatre points, deux points de marge.
        n::SMALL_STRIPES => ((x + 2) / 4) % 2 == 1,
        n::CROSS => down.abs() < 3.4 || up.abs() < 3.4,
        n::STRAIGHT_CROSS => (13..19).contains(&x) || (29..35).contains(&y),
        // Un triangle pose sur un bord, la pointe au milieu de l'etoffe.
        n::TRIANGLE_BOTTOM => H as f32 - fy < 30.0 * (1.0 - (dx / CX).abs()),
        n::TRIANGLE_TOP => fy < 30.0 * (1.0 - (dx / CX).abs()),
        // Trois ecailles en dents de scie.
        n::TRIANGLES_BOTTOM => H as f32 - fy < 1.0 + 10.0 * tooth(fx, W as f32 / 3.0),
        n::TRIANGLES_TOP => fy < 1.0 + 10.0 * tooth(fx, W as f32 / 3.0),
        n::DIAGONAL_LEFT => u + v < 1.0,
        n::DIAGONAL_UP_RIGHT => u + v > 1.0,
        n::DIAGONAL_UP_LEFT => v > u,
        n::DIAGONAL_RIGHT => v < u,
        n::CIRCLE => r < 8.6,
        n::RHOMBUS => dx.abs() / 10.0 + dy.abs() / 18.0 < 1.0,
        n::HALF_VERTICAL => x < W / 2,
        n::HALF_HORIZONTAL => y < H / 2,
        n::HALF_VERTICAL_RIGHT => x >= W / 2,
        n::HALF_HORIZONTAL_BOTTOM => y >= H / 2,
        n::BORDER => !(3..W - 3).contains(&x) || !(3..H - 3).contains(&y),
        n::GRADIENT => return 1.0 - v,
        n::GRADIENT_UP => return v,
        // Les montagnes yamagata : une bordure en dents de scie, comme l'ourlet d'un haori.
        n::YAMAGATA => fy.min(H as f32 - fy) < 2.0 + 4.0 * tooth(fx, 8.0) || fx.min(W as f32 - fx) < 2.0 + 4.0 * tooth(fy, 8.0),
        // Le mur de pierres ishigaki : des assises de huit points, les joints decales d'une assise a l'autre.
        n::ISHIGAKI => y % 8 == 7 || (x + if (y / 8) % 2 == 0 { 0 } else { 8 }) % 16 == 15,
        n::CHOCHIN => mirrored(&CHOCHIN, x, y),
        n::DOKURO => mirrored(&DOKURO, x, y),
        n::INOSHISHI => mirrored(&INOSHISHI, x, y),
        // Le chrysantheme kiku : un coeur, son anneau, et seize petales aux bouts ronds.
        n::KIKU => {
            let a = th * 16.0 / TAU;
            let off = ((a + 0.5).fract() - 0.5).abs();
            let slit = r > 6.3 && (0.5 - off) * (TAU / 16.0) * r < 0.55;
            r < 11.6 - 1.8 * (off * 2.0).powi(2) && !slit && !(2.3..3.5).contains(&r)
        }
        // Le mitsudomoe : trois virgules qui se poursuivent, la tete pres du centre, la queue gagnant le bord.
        n::TOMOE => (0..3).any(|k| {
            const R: f32 = 11.5;
            const HEAD: f32 = 3.2;
            const AT: f32 = 4.4;
            let phi = k as f32 * TAU / 3.0 - FRAC_PI_2;
            if (dx - AT * phi.cos()).hypot(dy - AT * phi.sin()) < HEAD {
                return true;
            }
            let a = (th - phi).rem_euclid(TAU) / (200.0 * PI / 180.0);
            let outer = AT + HEAD + (R - AT - HEAD) * (a / 0.25).min(1.0);
            let thick = 2.0 * HEAD * (1.0 - a).max(0.0).powf(1.5);
            a < 1.0 && thick >= 1.0 && r < outer && r > outer - thick
        }),
        // Le globe : son cercle, l'equateur, deux paralleles, un meridien droit et deux courbes.
        n::GLOBE => {
            let curve = (dx.abs() - 5.4 * (1.0 - (dy / 10.0).powi(2)).max(0.0).sqrt()).abs() < 0.7;
            (r - 10.0).abs() < 0.9 || (r < 10.0 && (curve || dx.abs() < 0.8 || dy.abs() < 0.8 || (dy.abs() - 5.4).abs() < 0.7))
        }
        // Le tourbillon uzumaki : une spirale de deux tours et demi, au bout arrondi.
        n::UZUMAKI => (0..3).any(|k| (k < 2 || th < PI) && (r - 4.3 * (th / TAU + k as f32)).abs() < 1.15) || (dx + 10.75).hypot(dy) < 1.15,
        // Le vent kaze : deux bourrasques qui s'enroulent, deux traits qui filent.
        n::KAZE => {
            let bar = |x0: f32, x1: f32, y0: f32| fx > x0 && fx < x1 && fy > y0 && fy < y0 + 2.0;
            // Un arc de cercle, sauf entre les angles `from` et `to`.
            let curl = |cx: f32, cy: f32, from: f32, to: f32| {
                let ang = (fy - cy).atan2(fx - cx).rem_euclid(TAU);
                ((fx - cx).hypot(fy - cy) - 4.5).abs() < 1.0 && !(from..to).contains(&ang)
            };
            bar(4.0, 20.0, 29.0)
                || curl(20.0, 25.5, 0.5 * PI, 0.9 * PI)
                || bar(11.0, 28.0, 33.0)
                || curl(11.0, 38.5, 1.5 * PI, 1.9 * PI)
                || bar(19.0, 27.0, 40.0)
                || bar(5.0, 11.0, 23.0)
        }
        _ => false,
    };
    if on {
        1.0
    } else {
        0.0
    }
}

fn rgb(color: u8) -> [f32; 3] {
    let c = dyes::WOOL_RGB[(color & 15) as usize];
    [((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32]
}

/// La couleur de chaque point de l'etoffe : le fond, puis chaque motif par-dessus ; un ourlet plus sombre sur
/// les cotes et en bas, et la trame du tissage.
pub fn texels(base: u8, art: u64) -> Vec<[u8; 3]> {
    let layers = n::unpack(art);
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let mut c = rgb(base);
            for &(p, color) in &layers {
                let k = coverage(p, x, y);
                if k > 0.0 {
                    let d = rgb(color);
                    for i in 0..3 {
                        c[i] += (d[i] - c[i]) * k;
                    }
                }
            }
            let shade = if x == 0 || x == W - 1 || y == H - 1 {
                0.84
            } else if y % 4 == 3 {
                0.955
            } else {
                1.0
            };
            out.push([(c[0] * shade) as u8, (c[1] * shade) as u8, (c[2] * shade) as u8]);
        }
    }
    out
}

/// L'etoffe telle qu'elle va dans l'atlas : deux pixels par point, opaque.
pub fn compose(base: u8, art: u64) -> Vec<u8> {
    let tx = texels(base, art);
    let mut out = vec![255u8; 2 * W * 2 * H * 4];
    for y in 0..2 * H {
        for x in 0..2 * W {
            let i = (y * 2 * W + x) * 4;
            out[i..i + 3].copy_from_slice(&tx[(y / 2) * W + x / 2]);
        }
    }
    out
}

/// Une etoffe peinte (ou a peindre) dans une case de l'atlas.
struct Entry {
    key: (u8, u64),
    /// La derniere image ou on l'a demandee.
    used: u64,
    ready: bool,
}

struct Cache {
    slots: Vec<Option<Entry>>,
    index: HashMap<(u8, u64), usize>,
    frame: u64,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache { slots: (0..t::DESIGN_SLOTS).map(|_| None).collect(), index: HashMap::new(), frame: 0 });
}

/// La tuile du haut de la case `slot` (celle du bas est une rangee plus loin).
pub fn slot_tile(slot: usize) -> shared::blocks::Tile {
    t::DESIGNS + (slot / 32 * 64 + slot % 32) as shared::blocks::Tile
}

/// Le rectangle de l'atlas ou l'etoffe d'une banniere (sa couleur de fond, ses motifs) est peinte : u, v du coin
/// haut-gauche puis du coin bas-droit. Rien tant qu'elle ne l'est pas : elle le sera a l'image suivante. Les cases
/// sont comptees : au-dela, l'etoffe demandee depuis le plus longtemps cede la sienne.
pub fn design(base: u8, art: u64) -> Option<[f32; 4]> {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let frame = c.frame;
        let key = (base & 15, art);
        if let Some(&k) = c.index.get(&key) {
            let e = c.slots[k].as_mut()?;
            e.used = frame;
            let (u, v) = crate::atlas::tile_uv(slot_tile(k));
            let e1 = 0.02 / 32.0;
            return e.ready.then_some([u + e1, v + e1, u + 1.0 / 32.0 - e1, v + 2.0 / 32.0 - e1]);
        }
        let free = c.slots.iter().position(|e| e.is_none());
        let k = free.or_else(|| {
            (0..c.slots.len())
                .filter(|k| c.slots[*k].as_ref().is_some_and(|e| e.used + 30 < frame))
                .min_by_key(|k| c.slots[*k].as_ref().map_or(0, |e| e.used))
        })?;
        if let Some(old) = c.slots[k].take() {
            c.index.remove(&old.key);
        }
        c.slots[k] = Some(Entry { key, used: frame, ready: false });
        c.index.insert(key, k);
        None
    })
}

/// A chaque image : peint dans l'atlas les etoffes demandees depuis la precedente (quelques-unes a la fois).
pub fn flush(gfx: &mut Gfx) {
    verser(&mut |t, px| gfx.write_design(t, px));
}
/// Celles qui restent a peindre, et ou : une tuile de large, deux de haut.
pub fn verser(ecrire: &mut dyn FnMut(shared::blocks::Tile, &[u8])) {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.frame += 1;
        let mut done = 0;
        for (k, e) in c.slots.iter_mut().enumerate() {
            if let Some(e) = e.as_mut().filter(|e| !e.ready) {
                ecrire(slot_tile(k), &compose(e.key.0, e.key.1));
                e.ready = true;
                done += 1;
                if done >= 12 {
                    break;
                }
            }
        }
    });
}

/// L'atlas vient d'etre repeint (ressources rechargees) : toutes les etoffes sont a refaire.
pub fn repaint() {
    CACHE.with(|c| {
        for e in c.borrow_mut().slots.iter_mut().flatten() {
            e.ready = false;
        }
    });
}

/// Un pixel de modele de Minecraft, a l'echelle des bannieres (deux tiers) : un vingt-quatrieme de bloc.
const PX: f32 = 1.0 / 24.0;

/// Un morceau de la tuile de la hampe : `x`, `y`, largeur et hauteur en points de la tuile.
fn pole_uv(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    let (u, v) = crate::atlas::tile_uv(t::BANNER_POLE);
    let k = 1.0 / 32.0 / 32.0;
    [u + (x + 0.1) * k, v + (y + 0.1) * k, u + (x + w - 0.1) * k, v + (y + h - 0.1) * k]
}

/// Dessine une banniere posee : sa hampe (si elle est debout), sa traverse et son etoffe, qui se balance.
/// `at` : le milieu du bas de sa case ; `phase` : ou elle en est de son balancement (0 a 1) ; `cloth` : le
/// rectangle de son etoffe dans l'atlas, ou rien (elle n'est pas encore peinte : sa couleur seule).
#[allow(clippy::too_many_arguments)]
pub fn push_banner(out: &mut Vec<Vtx>, at: Vec3, b: B, m: u8, phase: f32, cloth: Option<[f32; 4]>, light: [u8; 4]) {
    let Some(color) = dyes::banner_any(b) else { return };
    let wall = dyes::wall_banner_color(b).is_some();
    let basis = crate::yaw_basis(blocks::banner_yaw(b, m) as f32);
    let white = [255u8; 4];
    // La traverse, vue de bout : son dessus clair, son dessous sombre ; la hampe, de meme, de gauche a droite.
    let bar: [[f32; 4]; 6] = [pole_uv(0.0, 0.0, 3.0, 3.0), pole_uv(0.0, 0.0, 3.0, 3.0), pole_uv(4.0, 0.0, 27.0, 1.0), pole_uv(4.0, 2.0, 27.0, 1.0), pole_uv(4.0, 0.0, 27.0, 3.0), pole_uv(4.0, 0.0, 27.0, 3.0)];
    let pole: [[f32; 4]; 6] = [pole_uv(0.0, 4.0, 3.0, 28.0), pole_uv(0.0, 4.0, 3.0, 28.0), pole_uv(0.0, 0.0, 3.0, 3.0), pole_uv(0.0, 0.0, 3.0, 3.0), pole_uv(0.0, 4.0, 3.0, 28.0), pole_uv(0.0, 4.0, 3.0, 28.0)];
    // Debout : la hampe monte a 42 pixels, la traverse dessus, l'etoffe devant. Au mur : la traverse contre le
    // mur, l'etoffe pendue devant elle, qui descend dans la case du dessous.
    let (bar_y, bar_z, cloth_z) = if wall { (19.5 * PX, -10.5 * PX, -9.0 * PX) } else { (43.0 * PX, 0.0, 1.5 * PX) };
    if !wall {
        push_box(out, at, basis, Vec3::new(0.0, 21.0 * PX, 0.0), Vec3::new(PX, 21.0 * PX, PX), white, Tex::Faces(&pole), light);
    }
    push_box(out, at, basis, Vec3::new(0.0, bar_y, bar_z), Vec3::new(10.0 * PX, PX, PX), white, Tex::Faces(&bar), light);
    // L'etoffe pend de la traverse et s'ecarte du mur ou de la hampe, de 0,45 a 4,05 degres, en cinq secondes.
    let swing = (0.0125 - 0.01 * (TAU * phase).cos()) * PI;
    let hang = [basis[0], basis[1] * swing.cos() - basis[2] * swing.sin(), basis[2] * swing.cos() + basis[1] * swing.sin()];
    let top = at + basis[1] * (bar_y + PX) + basis[2] * cloth_z;
    let (center, half) = (Vec3::new(0.0, -20.0 * PX, 0.0), Vec3::new(10.0 * PX, 20.0 * PX, 0.5 * PX));
    match cloth {
        Some([u0, v0, u1, v1]) => {
            // Le dos montre l'etoffe a l'envers, comme vue a travers ; la tranche prend la couleur du bord.
            let e = 1.0 / 32.0 / 32.0;
            let faces = [[u1 - e, v0, u1, v1], [u0, v0, u0 + e, v1], [u0, v0, u1, v0 + e], [u0, v1 - e, u1, v1], [u0, v0, u1, v1], [u1, v0, u0, v1]];
            push_box(out, top, hang, center, half, white, Tex::Faces(&faces), light);
        }
        None => {
            let c = dyes::WOOL_RGB[color as usize];
            push_box(out, top, hang, center, half, [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255], Tex::Flat, light);
        }
    }
}

/// L'etoffe d'une banniere sur le pavois tate qu'elle pare, dans le repere de son modele (un cube de cote 1 centre
/// sur l'origine, voir `itemdefs`) : son centre et ses demi-dimensions. Deux fois plus haute que large, elle couvre
/// la planche de haut en bas, par-dessus les traverses de fer et le mon.
pub const SHIELD_CLOTH: ([f32; 3], [f32; 3]) = ([0.0, -0.025, 1.06 / 16.0], [7.2 / 32.0, 14.4 / 32.0, 0.04 / 16.0]);

/// Les quatre coins de cette etoffe sur l'icone du bouclier (32 points de cote) : en haut a gauche, en haut a
/// droite, en bas a droite, en bas a gauche. Recalcules quand les modeles changent.
static SHIELD_ICON: std::sync::Mutex<Option<[[f32; 2]; 4]>> = std::sync::Mutex::new(None);

/// Retient ou l'etoffe d'un bouclier pare tombe sur son icone, d'apres son modele.
pub fn set_shield_icon(shapes: &crate::items3d::Shapes) {
    let quad = shapes.get(&shared::items::SHIELD).map(|model| {
        let (c, h) = (Vec3::from(SHIELD_CLOTH.0), Vec3::from(SHIELD_CLOTH.1));
        [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].map(|[x, y]| crate::items3d::icon_point(shared::items::SHIELD, model, c + Vec3::new(x * h.x, y * h.y, h.z)))
    });
    if let Ok(mut slot) = SHIELD_ICON.lock() {
        *slot = quad;
    }
}

/// Les coins de l'etoffe sur l'icone du bouclier, s'ils sont connus.
pub fn shield_icon() -> Option<[[f32; 2]; 4]> {
    SHIELD_ICON.lock().ok().and_then(|slot| *slot)
}

/// Les motifs d'une banniere tenue ou tombee : son etoffe, posee sur le modele plat de l'objet (meme repere que
/// `push_item` : `origin` le centre du modele, `size` sa largeur en blocs). Et ceux d'un bouclier pare d'une
/// banniere : l'etoffe sur sa planche.
pub fn push_item_cloth(out: &mut Vec<Vtx>, origin: Vec3, basis: [Vec3; 3], size: f32, id: shared::blocks::Tile, art: u64, light: [u8; 4]) {
    let (id, art) = crate::pieces::reel(id, art);
    if let Some(b) = crate::pieces::bati(id) {
        return b.pousser(out, id, origin, basis, size, light);
    }
    if art == 0 {
        return;
    }
    // Une piece de l'atelier se montre telle qu'elle est.
    if id == shared::apport::PIECE as shared::items::Id || id == shared::apport::OUVRAGE {
        return crate::pieces::pousser_objet(out, origin, basis, size, art, light);
    }
    if crate::pieces::dessine(id, art) {
        return crate::pieces::pousser_outil(out, origin, basis, size, art, light);
    }
    if id == shared::apport::CHUTE {
        return crate::tas::en_main(out, origin, basis, size, &shared::items::Stack { art, ..shared::items::Stack::new(id, 1) }, light);
    }
    if id == shared::apport::LOT {
        return crate::pieces::pousser_lot(out, origin, basis, size, art, light);
    }
    let (color, center, half) = if id == shared::items::SHIELD {
        let Some(color) = n::shield_base(art) else { return };
        (color, Vec3::from(SHIELD_CLOTH.0) * size, Vec3::from(SHIELD_CLOTH.1) * size)
    } else {
        let Some(color) = n::banner(id) else { return };
        // L'etoffe de l'icone, en trente-deuxiemes : le modele de l'objet est ce dessin, epais d'un seizieme.
        let [cx, cy, cw, ch] = crate::ui::BANNER_CLOTH;
        (color, Vec3::new((cx + cw / 2.0) / 32.0 - 0.5, 0.5 - (cy + ch / 2.0) / 32.0, 0.0) * size, Vec3::new(cw / 64.0, ch / 64.0, 1.0 / 32.0 + 0.004) * size)
    };
    let Some([u0, v0, u1, v1]) = design(color, n::layers(art)) else { return };
    let e = 1.0 / 32.0 / 32.0;
    // Le dos montre l'etoffe a l'envers, comme vue a travers. En vue subjective, le repere de la main est en
    // miroir : la face se retourne elle aussi, pour que l'on y lise les motifs a l'endroit.
    let mirrored = basis[0].cross(basis[1]).dot(basis[2]) < 0.0;
    let front = if mirrored { [u1, v0, u0, v1] } else { [u0, v0, u1, v1] };
    let faces = [[u1 - e, v0, u1, v1], [u0, v0, u0 + e, v1], [u0, v0, u1, v0 + e], [u0, v1 - e, u1, v1], front, [u1, v0, u0, v1]];
    let at = origin + basis[0] * center.x + basis[1] * center.y + basis[2] * center.z;
    push_box(out, at, basis, Vec3::ZERO, half, [255; 4], Tex::Faces(&faces), light);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque motif couvre une partie de l'etoffe, jamais tout ni rien ; les motifs opposes se repondent.
    #[test]
    fn every_pattern_covers_part_of_the_cloth() {
        let area = |p: u8| -> f32 { (0..H).flat_map(|y| (0..W).map(move |x| coverage(p, x, y))).sum::<f32>() / (W * H) as f32 };
        for p in 0..n::PATTERNS {
            let a = area(p);
            assert!(a > 0.04 && a < 0.8, "le motif {p} ({}) couvre {a} de l'etoffe", n::NAMES[p as usize]);
        }
        assert_eq!(area(n::PATTERNS), 0.0);
        // Deux moities font l'etoffe entiere ; chaque motif a son symetrique.
        for (a, b) in [(n::HALF_VERTICAL, n::HALF_VERTICAL_RIGHT), (n::HALF_HORIZONTAL, n::HALF_HORIZONTAL_BOTTOM), (n::GRADIENT, n::GRADIENT_UP), (n::DIAGONAL_LEFT, n::DIAGONAL_UP_RIGHT), (n::DIAGONAL_RIGHT, n::DIAGONAL_UP_LEFT)] {
            for y in 0..H {
                for x in 0..W {
                    assert!((coverage(a, x, y) + coverage(b, x, y) - 1.0).abs() < 1e-5, "motifs {a} et {b} en ({x}, {y})");
                }
            }
        }
        for (a, b) in [(n::SQUARE_TOP_LEFT, n::SQUARE_TOP_RIGHT), (n::SQUARE_BOTTOM_LEFT, n::SQUARE_BOTTOM_RIGHT), (n::STRIPE_LEFT, n::STRIPE_RIGHT), (n::STRIPE_DOWNRIGHT, n::STRIPE_DOWNLEFT)] {
            for y in 0..H {
                for x in 0..W {
                    assert_eq!(coverage(a, x, y), coverage(b, W - 1 - x, y), "motifs {a} et {b} en ({x}, {y})");
                }
            }
        }
        for (a, b) in [(n::STRIPE_TOP, n::STRIPE_BOTTOM), (n::TRIANGLE_TOP, n::TRIANGLE_BOTTOM), (n::TRIANGLES_TOP, n::TRIANGLES_BOTTOM), (n::SQUARE_TOP_LEFT, n::SQUARE_BOTTOM_LEFT)] {
            for y in 0..H {
                for x in 0..W {
                    assert_eq!(coverage(a, x, y), coverage(b, x, H - 1 - y), "motifs {a} et {b} en ({x}, {y})");
                }
            }
        }
        // Les emblemes symetriques le sont ; tous tiennent dans leur carre, loin des bords.
        for p in [n::CHOCHIN, n::DOKURO, n::KIKU, n::TOMOE, n::GLOBE, n::INOSHISHI, n::UZUMAKI, n::KAZE] {
            for y in 0..H {
                for x in 0..W {
                    let inside = (4..28).contains(&x) && (20..44).contains(&y);
                    assert!(inside || coverage(p, x, y) == 0.0, "l'embleme {p} deborde en ({x}, {y})");
                    if matches!(p, n::CHOCHIN | n::DOKURO | n::INOSHISHI | n::KIKU | n::GLOBE) {
                        assert_eq!(coverage(p, x, y), coverage(p, W - 1 - x, y), "l'embleme {p} n'est pas symetrique en ({x}, {y})");
                    }
                }
            }
        }
    }

    /// L'etoffe : sa couleur de fond, puis ses motifs dans l'ordre ou ils ont ete tisses.
    #[test]
    fn the_cloth_stacks_its_patterns() {
        let plain = texels(dyes::RED, 0);
        assert_eq!(plain.len(), W * H);
        let red = dyes::WOOL_RGB[dyes::RED as usize];
        assert_eq!(plain[5 * W + 5], [(red >> 16) as u8, (red >> 8) as u8, red as u8]);
        // L'ourlet est plus sombre que le milieu.
        assert!(plain[5 * W][0] < plain[5 * W + 5][0]);
        // Un disque blanc sur le rouge, puis une bande noire en haut : chacun a sa place.
        let art = n::pack(&[(n::CIRCLE, dyes::WHITE), (n::STRIPE_TOP, dyes::BLACK)]);
        let flag = texels(dyes::RED, art);
        let (white, black) = (dyes::WOOL_RGB[dyes::WHITE as usize], dyes::WOOL_RGB[dyes::BLACK as usize]);
        assert_eq!(flag[32 * W + 16], [(white >> 16) as u8, (white >> 8) as u8, white as u8]);
        assert_eq!(flag[5 * W + 5], [(black >> 16) as u8, (black >> 8) as u8, black as u8]);
        assert_eq!(flag[50 * W + 5], plain[50 * W + 5]);
        // Le dernier tisse recouvre les autres.
        let over = texels(dyes::RED, n::pack(&[(n::STRIPE_TOP, dyes::BLACK), (n::HALF_HORIZONTAL, dyes::WHITE)]));
        assert_eq!(over[5 * W + 5], flag[32 * W + 16]);
        let px = compose(dyes::RED, art);
        assert_eq!(px.len(), 2 * W * 2 * H * 4);
        assert_eq!(&px[(64 * 2 * W + 32) * 4..(64 * 2 * W + 32) * 4 + 4], &[(white >> 16) as u8, (white >> 8) as u8, white as u8, 255]);
    }

    /// Les cases de l'atlas : une etoffe demandee est peinte a l'image suivante, et garde sa case.
    #[test]
    fn designs_take_their_slots() {
        assert_eq!((slot_tile(0), slot_tile(31), slot_tile(32), slot_tile(127)), (t::DESIGNS, t::DESIGNS + 31, t::DESIGNS + 64, t::DESIGNS + 223));
        // Les cases tiennent dans la quatrieme page, sous les modeles d'objets et avant la derniere rangee.
        assert!(t::DESIGNS >= t::PAGE4 + 22 * 32 && slot_tile(t::DESIGN_SLOTS - 1) + 32 < t::PAGE4 + 31 * 32);
        assert_eq!(design(dyes::BLUE, 7), None);
        CACHE.with(|c| assert_eq!(c.borrow().index.get(&(dyes::BLUE, 7)), Some(&0)));
        // Peinte (ici a la main : pas de carte graphique dans un test), elle rend son rectangle.
        CACHE.with(|c| c.borrow_mut().slots[0].as_mut().unwrap().ready = true);
        let r = design(dyes::BLUE, 7).unwrap();
        let (u, v) = crate::atlas::tile_uv(t::DESIGNS);
        assert!(r[0] > u && r[2] < u + 1.0 / 32.0 && r[1] > v && r[3] < v + 2.0 / 32.0 && r[3] - r[1] > 1.9 / 32.0);
        // Quand tout est pris, une etoffe qu'on vient de montrer ne cede pas sa case ; une oubliee, si.
        for k in 1..t::DESIGN_SLOTS as u64 {
            assert_eq!(design(dyes::RED, k), None);
        }
        assert_eq!(design(dyes::GREEN, 1), None);
        CACHE.with(|c| assert!(!c.borrow().index.contains_key(&(dyes::GREEN, 1))));
        CACHE.with(|c| c.borrow_mut().frame += 100);
        design(dyes::BLUE, 7);
        assert_eq!(design(dyes::GREEN, 1), None);
        CACHE.with(|c| {
            let c = c.borrow();
            assert!(c.index.contains_key(&(dyes::GREEN, 1)) && c.index.contains_key(&(dyes::BLUE, 7)) && c.index.len() == t::DESIGN_SLOTS);
        });
        repaint();
        assert_eq!(design(dyes::BLUE, 7), None);
    }

    /// Ecrit une planche de tous les motifs, pour les regarder (EPICUBE_PLANCHE=fichier.png).
    #[test]
    #[ignore]
    fn ecrire_la_planche_des_motifs() {
        let Ok(path) = std::env::var("EPICUBE_PLANCHE") else { return };
        let (cols, zoom, gap) = (14usize, 5usize, 6usize);
        let rows = (n::PATTERNS as usize).div_ceil(cols);
        let (cw, ch) = (W * zoom + gap, H * zoom + gap);
        let (w, h) = (cols * cw + gap, rows * ch + gap);
        let mut img = vec![40u8; w * h * 4];
        for p in 0..n::PATTERNS as usize {
            let tx = texels(dyes::GRAY, n::pack(&[(p as u8, dyes::WHITE)]));
            let (ox, oy) = (gap + p % cols * cw, gap + p / cols * ch);
            for y in 0..H * zoom {
                for x in 0..W * zoom {
                    let i = ((oy + y) * w + ox + x) * 4;
                    img[i..i + 3].copy_from_slice(&tx[(y / zoom) * W + x / zoom]);
                    img[i + 3] = 255;
                }
            }
        }
        for a in img.chunks_mut(4) {
            a[3] = 255;
        }
        std::fs::write(path, crate::assets::encode_png(&img, w as u32, h as u32).unwrap()).unwrap();
    }
}
