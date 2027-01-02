//! Modeles 3D des objets.
//!
//! Chaque objet est un vrai modele en boites, concu piece par piece (lame, garde et poignee d'un
//! katana, douves et cercles d'un seau...) dans `itemdefs`. Ce module leur peint une texture en pixel
//! art, matiere par matiere, puis tire de chaque modele son icone d'inventaire : ce qu'on voit dans
//! les cases est donc exactement ce qu'on tient en main et ce qui tourne au sol.
//!
//! Les objets s'exportent au format Blockbench (assets/items/<numero>_<nom>.bbmodel), texture
//! comprise. Un fichier modifie dans Blockbench est relu au demarrage, et son icone refaite.
//!
//! Les blocs qui ne sont pas des cubes (rails, pousses, lanternes...) gardent un modele plat : leur
//! dessin, auquel on donne un peu d'epaisseur.
use crate::assets;
use crate::atlas::{Img, AT, TILE};
use crate::itemdefs;
use crate::models::{margin, Model, Part};
use glam::{EulerRot, Mat3, Quat, Vec3};
use shared::blocks::{shape, Shape};
use shared::items;
use shared::util::hash;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Cote du dessin d'un objet, en pixels.
pub const N: usize = 32;
/// Ligne de l'atlas ou commencent les textures des modeles d'objets, et cote de la case de chacun.
pub const ITEM_Y: usize = 1472;
pub const ICELL: usize = 96;
const PER_ROW: usize = AT / ICELL;
/// Cases de la zone d'origine (cinq rangees pleines et onze cases), puis une rangee de plus, dans les
/// tuiles 320 a 383 laissees libres pour elle (lignes 640 a 768 de l'atlas).
const MAIN_CELLS: usize = PER_ROW * 5 + 11;
const EXTRA_Y: usize = 656;
/// La suite, sur la troisieme page de l'atlas, sous ses huit premieres rangees de tuiles (2048 a 2303) et la
/// rangee des modeles de creatures (voir `models::cell_origin`) : deux rangees, avant les modeles suivants.
const PAGE3_Y: usize = 2 * AT + 8 * TILE + crate::models::CELL;
const PAGE3_CELLS: usize = PER_ROW * 2;
/// Puis le bas de la quatrieme page, sous ses seize rangees de tuiles (3072 a 3583) : quatre rangees (six
/// rangees de tuiles). Dessous viennent les etoffes des bannieres (`t::DESIGNS`), puis la derniere rangee de
/// tuiles (les voyelles longues de la police).
const PAGE4_Y: usize = 3 * AT + 16 * TILE;
const PAGE4_CELLS: usize = PER_ROW * 4;
/// Enfin la cinquieme page, sous les pierres, le rangement et les tuiles qui les suivent (seize rangees de
/// tuiles, 4096 a 4607) : quatre rangees (six rangees de tuiles). Dessous viennent les modeles de creatures
/// (`models::cell_origin`).
pub const PAGE5_Y: usize = 4 * AT + 16 * TILE;
const PAGE5_CELLS: usize = PER_ROW * 4;
/// Puis la sixieme page, sous les modeles de creatures (six rangees de cases de modele, 24 rangees de tuiles) :
/// deux rangees (trois rangees de tuiles). Dessous viennent les tuiles de l'archeologie (`t::HORI`).
const PAGE6_Y: usize = 5 * AT + 24 * TILE;
const PAGE6_CELLS: usize = PER_ROW * 2;
/// Et quatre cases restees libres sur la troisieme page : rangees de tuiles 17 a 19, colonnes 20 a 31.
const SPARE_X: usize = 20 * TILE;
const SPARE_Y: usize = 2 * AT + 17 * TILE;
const SPARE_CELLS: usize = 4;
/// G7 : puis les trois dernieres rangees de tuiles de la cinquieme page (29 a 31, tuiles 5024 a 5119), restees
/// libres : deux rangees de cases.
const SPARE2_Y: usize = 4 * AT + 29 * TILE;
const SPARE2_CELLS: usize = PER_ROW * 2;
/// Une troisieme reserve, au bas de la sixieme page (rangees de tuiles 30 et 31) : une rangee de cases.
const SPARE3_Y: usize = 5 * AT + 30 * TILE;
/// (G17 : les cases 16 a 20 laissent la place aux tuiles des blocs de commande, `t::G17_TILES`.)
const SPARE3_CELLS: usize = 16;
/// Encre des contours.
const INK: [u8; 3] = [28, 24, 36];

pub type Shapes = HashMap<shared::items::Id, Model>;

// ---------------------------------------------------------------------------------------------
// Matieres

/// Motif peint sur les faces d'une boite.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pat {
    /// Uni, avec un simple biseau clair / sombre.
    Plain,
    /// Fil du bois : traits sombres dans le sens de la longueur.
    Grain,
    /// Metal poli : reflets en biais.
    Metal,
    /// Tressage en losanges (poignee de sabre), dans la seconde couleur.
    Wrap,
    /// Grain irregulier : points clairs et sombres.
    Speck,
    /// Bandes de la seconde couleur, en travers de la longueur.
    Bands,
    /// Points epars de la seconde couleur.
    Dots,
    /// Coeur lumineux.
    Glow,
    /// Ecailles : arcs de la seconde couleur.
    Scales,
    /// Le motif d'un tesson de haniwa (`hakkutsu::motif`), grave dans la seconde couleur sur les grandes faces.
    Motif(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub col: u32,
    pub alt: u32,
    pub pat: Pat,
    /// Biseau clair / sombre au bord des faces ; coupe sur les formes rondes, faites de pieces empilees.
    pub bevel: bool,
}

pub const fn m(col: u32) -> Mat {
    Mat { col, alt: col, pat: Pat::Plain, bevel: true }
}

pub const fn mp(col: u32, pat: Pat) -> Mat {
    Mat { col, alt: col, pat, bevel: true }
}

pub const fn ma(col: u32, alt: u32, pat: Pat) -> Mat {
    Mat { col, alt, pat, bevel: true }
}

/// Eclaircit (k > 0) ou assombrit (k < 0) une matiere.
pub fn shade(mut mat: Mat, k: f32) -> Mat {
    let f = |col: u32| {
        let c = [(col >> 16 & 255) as f32, (col >> 8 & 255) as f32, (col & 255) as f32];
        let v = c.map(|x| (if k >= 0.0 { x + (255.0 - x) * k } else { x * (1.0 + k) }) as u32);
        v[0] << 16 | v[1] << 8 | v[2]
    };
    mat.col = f(mat.col);
    mat.alt = f(mat.alt);
    mat
}

/// Ton d'une couleur : 0 la teinte, positif vers la lumiere (chaude), negatif vers l'ombre (froide).
fn tone(col: u32, t: i32) -> [u8; 3] {
    let c = [(col >> 16 & 255) as f32, (col >> 8 & 255) as f32, (col & 255) as f32];
    let (to, k, gain) = if t > 0 { ([255.0, 246.0, 214.0], 0.3 * t as f32, 1.0) } else { ([38.0, 28.0, 66.0], 0.17 * (-t) as f32, 0.84f32.powi(-t)) };
    let k = k.min(0.8);
    [0, 1, 2].map(|i| (c[i] * gain * (1.0 - k) + to[i] * k).clamp(0.0, 255.0) as u8)
}

/// Couleur du pixel (px, py) d'une face de `w` x `h` pixels.
fn texel(mat: Mat, px: usize, py: usize, w: usize, h: usize, seed: u32) -> [u8; 3] {
    let mut t = 0i32;
    // Biseau : lumiere en haut a gauche, ombre en bas a droite.
    if !mat.bevel {
    } else if w >= 3 && h >= 3 {
        if py == h - 1 || px == w - 1 {
            t = -1;
        } else if py == 0 || px == 0 {
            t = 1;
        }
    } else if (w == 2 && px == 1 && h > 2) || (h == 2 && py == 1 && w > 2) {
        t = -1;
    }
    // (along, across) : position le long du grand cote, puis en travers.
    let (along, across, len) = if h >= w { (py, px, h) } else { (px, py, w) };
    let (ia, ic) = (along as i32, across as i32);
    let mut col = mat.col;
    match mat.pat {
        Pat::Plain => {}
        Pat::Grain => {
            if hash(ic, ia / 5, 1, seed) % 4 == 0 && hash(ic, ia, 2, seed) % 5 != 0 {
                t -= 1;
            }
        }
        Pat::Metal => {
            let d = (px + py + (seed % 5) as usize) % 9;
            if d == 2 || d == 3 {
                t += 1;
            } else if d == 7 && w.min(h) >= 3 {
                t -= 1;
            }
        }
        Pat::Wrap => {
            // Losanges : la seconde couleur apparait au creux du tressage.
            let a = along % 4;
            if matches!((a, across % 2), (1, 0) | (2, 0) | (0, 1) | (3, 1)) {
                col = mat.alt;
            } else if a == 3 {
                t -= 1;
            }
        }
        Pat::Speck => match hash(px as i32, py as i32, 3, seed) % 9 {
            0 => t -= 1,
            1 => t += 1,
            _ => {}
        },
        Pat::Bands => {
            if along % 4 == 1 && len >= 4 {
                col = mat.alt;
            }
        }
        Pat::Dots => {
            if hash(px as i32, py as i32, 4, seed) % 6 == 0 {
                col = mat.alt;
                t = 0;
            }
        }
        Pat::Glow => {
            let (dx, dy) = ((px as f32 + 0.5) / w as f32 - 0.42, (py as f32 + 0.5) / h as f32 - 0.4);
            let d = (dx * dx + dy * dy).sqrt();
            if w.min(h) >= 3 {
                t = if d < 0.16 {
                    2
                } else if d < 0.34 {
                    1
                } else if d > 0.56 {
                    -1
                } else {
                    0
                };
            }
        }
        Pat::Scales => {
            let k = (px + (py / 2 % 2) * 2) % 4;
            if (k == 0 && py % 2 == 0) || (k == 1 && py % 2 == 1) {
                col = mat.alt;
            }
        }
        Pat::Motif(k) => {
            let (u, v) = ((px as f32 + 0.5) / w as f32, (py as f32 + 0.5) / h as f32);
            if w >= 8 && h >= 8 && crate::hakkutsu::motif(k as usize, u, v) {
                col = mat.alt;
                t = 0;
            }
        }
    }
    tone(col, t.clamp(-2, 2))
}

// ---------------------------------------------------------------------------------------------
// Boites de construction

/// Boite d'un modele en cours de conception. Unite : le seizieme de bloc ; x a droite, y vers le
/// haut (0 = la base), z vers celui qui regarde.
#[derive(Clone, Copy, Debug)]
pub struct Bx {
    pub c: Vec3,
    pub s: Vec3,
    pub q: Quat,
    pub m: Mat,
}

fn euler(rot: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::ZYX, rot[2].to_radians(), rot[1].to_radians(), rot[0].to_radians())
}

#[derive(Default)]
pub struct Kit {
    pub v: Vec<Bx>,
}

impl Kit {
    /// Boite droite : centre, dimensions, matiere.
    pub fn b(&mut self, c: [f32; 3], s: [f32; 3], m: Mat) {
        self.v.push(Bx { c: c.into(), s: s.into(), q: Quat::IDENTITY, m });
    }

    /// Boite inclinee de `rot` degres (x, y, z) autour de son centre.
    pub fn r(&mut self, c: [f32; 3], s: [f32; 3], m: Mat, rot: [f32; 3]) {
        self.v.push(Bx { c: c.into(), s: s.into(), q: euler(rot), m });
    }

    /// Barre tendue du point `a` au point `b` du plan de face, large de `w`, epaisse de `d`.
    pub fn seg(&mut self, a: [f32; 2], b: [f32; 2], w: f32, d: f32, m: Mat) {
        self.segz(a, b, 0.0, w, d, m);
    }

    /// Comme `seg`, a la profondeur `z`.
    pub fn segz(&mut self, a: [f32; 2], b: [f32; 2], z: f32, w: f32, d: f32, m: Mat) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        let c = Vec3::new((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z);
        self.v.push(Bx { c, s: Vec3::new(w, len, d), q: Quat::from_rotation_z((-dx).atan2(dy)), m });
    }

    /// Ligne brisee de barres passant par `pts`.
    pub fn line(&mut self, pts: &[[f32; 2]], w: f32, d: f32, m: Mat) {
        for p in pts.windows(2) {
            // Leger recouvrement pour fermer les coudes.
            let (dx, dy) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
            let l = (dx * dx + dy * dy).sqrt().max(0.01);
            let e = w * 0.2 / l;
            self.seg([p[0][0] - dx * e, p[0][1] - dy * e], [p[1][0] + dx * e, p[1][1] + dy * e], w, d, m);
        }
    }

    /// Fait tourner autour de `pivot` toutes les boites ajoutees depuis l'indice `from`.
    pub fn turn(&mut self, from: usize, rot: [f32; 3], pivot: [f32; 3]) {
        let (q, p) = (euler(rot), Vec3::from(pivot));
        for b in &mut self.v[from..] {
            b.c = p + q * (b.c - p);
            b.q = q * b.q;
        }
    }

    /// Deplace toutes les boites ajoutees depuis l'indice `from`.
    pub fn shift(&mut self, from: usize, by: [f32; 3]) {
        for b in &mut self.v[from..] {
            b.c += Vec3::from(by);
        }
    }

    /// Disque (octogone) de diametre `d` et de hauteur `h` : deux paves croises a 45 degres.
    pub fn disc(&mut self, c: [f32; 3], d: f32, h: f32, mut m: Mat) {
        m.bevel = false;
        let s = d * 0.82;
        self.b(c, [s, h, s], m);
        self.r(c, [s, h, s], m, [0.0, 45.0, 0.0]);
    }

    /// Boule de rayon `r` : six disques empiles, plus clairs en haut, plus sombres en bas.
    pub fn ball(&mut self, c: [f32; 3], r: f32, m: Mat) {
        const LAYERS: usize = 6;
        let h = 2.0 * r / LAYERS as f32;
        for i in 0..LAYERS {
            let y = -r + (i as f32 + 0.5) * h;
            let d = 2.0 * (r * r - y * y).sqrt().max(r * 0.42);
            let lit = [-0.16, -0.08, 0.0, 0.0, 0.07, 0.14][i];
            self.disc([c[0], c[1] + y, c[2]], d, h + 0.02, shade(m, lit));
        }
    }

    /// Couronne carree : quatre parois d'epaisseur `t`, de cote exterieur `side`, hautes de `h`, centrees en `c`.
    pub fn ring(&mut self, c: [f32; 3], side: f32, h: f32, t: f32, m: Mat) {
        let o = (side - t) / 2.0;
        for s in [-1.0, 1.0] {
            self.b([c[0] + s * o, c[1], c[2]], [t, h, side], m);
            self.b([c[0], c[1], c[2] + s * o], [side - 2.0 * t, h, t], m);
        }
    }

    /// Couronne ronde (octogone) de diametre `d` : deux couronnes carrees croisees a 45 degres.
    pub fn hoop(&mut self, c: [f32; 3], d: f32, h: f32, t: f32, mut m: Mat) {
        m.bevel = false;
        self.ring(c, d * 0.82, h, t, m);
        let from = self.v.len();
        self.ring(c, d * 0.82, h, t, m);
        self.turn(from, [0.0, 45.0, 0.0], c);
    }
}

/// Facon de presenter un objet : dans sa case d'inventaire et dans la main.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    /// Outil ou arme : dresse en diagonale.
    Tool,
    /// Objet pose, vu de trois quarts par-dessus.
    Thing,
    /// Objet plat presente de face.
    Flat,
    /// De face, penche de tant de degres.
    Roll(f32),
}

impl Pose {
    /// Rotation du modele devant l'oeil pour dessiner l'icone (on regarde vers -z).
    fn view(self) -> Mat3 {
        let r = |x: f32, y: f32, z: f32| Mat3::from_rotation_x(x.to_radians()) * Mat3::from_rotation_y(y.to_radians()) * Mat3::from_rotation_z(z.to_radians());
        match self {
            Pose::Tool => r(10.0, -26.0, -42.0),
            Pose::Thing => r(26.0, -34.0, 0.0),
            Pose::Flat => r(8.0, -20.0, 0.0),
            Pose::Roll(a) => r(8.0, -20.0, a),
        }
    }

    /// Rotation du modele dans la main, dans le repere (droite, haut, avant).
    pub fn hand(self) -> Mat3 {
        let r = |x: f32, y: f32, z: f32| Mat3::from_rotation_z(z.to_radians()) * Mat3::from_rotation_x(x.to_radians()) * Mat3::from_rotation_y(y.to_radians());
        match self {
            Pose::Tool => r(20.0, -104.0, 6.0),
            Pose::Thing => r(-12.0, 205.0, 0.0),
            Pose::Flat | Pose::Roll(_) => r(-6.0, 200.0, 0.0),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Textures

/// Objets qui ont un vrai modele : tout ce qui ne se pose pas comme un bloc.
pub fn ids() -> Vec<shared::items::Id> {
    (256..items::ITEM_END)
        .chain(items::TOOL_BASE..items::TOOL_BASE + 20)
        .chain(items::COOKED_RICE..items::MORE_END)
        .chain(items::TOOL4_BASE..=items::SHIELD)
        .chain(items::TAMA_SHARD..items::REALM_END)
        .chain(items::WASHI..items::LORE_END)
        .chain(items::TOKKURI..items::ALCHEMY_END)
        .chain(items::ARMOR_BASE..items::ARMOR_END)
        .chain(items::EXTRA_BASE..items::EXTRA_END)
        .chain(items::wood_funes())
        // Les sceaux, les barques et les objets des pays se montrent par leur dessin, comme ceux des mods : leur
        // texture n'est pas dans l'atlas.
        .chain(items::LATE_BASE..items::LATE_END)
        .filter(|id| crate::pages::fixe(items::icon(*id)))
        .collect()
}

/// Blocs qui ne sont pas des cubes : leur modele est leur dessin, en epaisseur.
pub fn flat_ids() -> Vec<shared::items::Id> {
    shared::blocks::all_ids().filter(|id| mince(*id) && crate::pages::fixe(items::icon(*id))).collect()
}

/// Un bloc qui n'est pas un cube et qui se montre par son dessin.
pub fn mince(id: shared::items::Id) -> bool {
    !matches!(shape(id), Shape::Cube | Shape::None | Shape::Fluid) && !solid_shape(id) && items::place_block(id).is_some()
}

/// Demi-blocs, marches, clotures, kido et nattes : tenus ou poses au sol, ils gardent leur forme.
fn solid_shape(id: shared::items::Id) -> bool {
    shared::blocks::is_block_item(id) && shared::apport::meuble_de(id) || shared::blocks::is_block_item(id) && matches!(shape(id), Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Gate | Shape::Mat | Shape::Trapdoor | Shape::Shelf)
}

/// Modele d'un bloc de construction : ses boites, chaque face habillee de la partie de tuile qu'elle couvre.
pub fn block_model(b: shared::blocks::B) -> Model {
    let near = |dx: i32, dz: i32| if dz == 0 && dx != 0 { b } else { shared::blocks::AIR };
    let e = 0.0004;
    let mut model = Model::default();
    // Un meuble montre ses pieces, chacune sa matiere ; un bloc, ses boites.
    let pieces: Vec<shared::blocks::Piece> = if shared::apport::meuble_de(b) {
        shared::usa::meubles::en_main(b)
    } else {
        let tiles = std::array::from_fn(|f| shared::blocks::tile(b, 0, f));
        shared::blocks::boxes(b, 0, false, near).into_iter().map(|x| (x, tiles, false)).collect()
    };
    for (k, tiles, _) in pieces {
        let (mn, mx) = (Vec3::new(k[0], k[1], k[2]), Vec3::new(k[3], k[4], k[5]));
        let c = (mn + mx) / 2.0 - Vec3::splat(0.5);
        let h = (mx - mn) / 2.0;
        // Pour chaque face : la partie de la tuile qu'elle couvre (u de gauche a droite, v de haut en bas).
        let spans = [
            (1.0 - mx.z, 1.0 - mn.z, 1.0 - mx.y, 1.0 - mn.y),
            (mn.z, mx.z, 1.0 - mx.y, 1.0 - mn.y),
            (mn.x, mx.x, mn.z, mx.z),
            (mn.x, mx.x, 1.0 - mx.z, 1.0 - mn.z),
            (mn.x, mx.x, 1.0 - mx.y, 1.0 - mn.y),
            (1.0 - mx.x, 1.0 - mn.x, 1.0 - mx.y, 1.0 - mn.y),
        ];
        let uv = std::array::from_fn(|f| {
            let (u0, v0) = crate::atlas::tile_uv(tiles[f]);
            let s = 1.0 / 32.0 - 2.0 * e;
            let (a, b2, c2, d) = spans[f];
            [u0 + e + a * s, v0 + e + c2 * s, u0 + e + b2 * s, v0 + e + d * s]
        });
        model.parts.push(Part { c, h, rot: Vec3::ZERO, pivot: c, leg: 0, uv, role: crate::models::Role::Whole });
    }
    model
}

/// Case de texture d'un objet dans l'atlas : coin haut-gauche et cote.
/// Les objets qui ont chacun leur case : tous, sauf les ema d'invocation, qui partagent celle du premier.
fn cell_ids() -> Vec<shared::items::Id> {
    ids().into_iter().filter(|id| shared::ema::kind_of(*id).is_none() || *id == shared::ema::FIRST).collect()
}

pub fn cell(id: shared::items::Id) -> Option<(usize, usize, usize)> {
    let id = if shared::ema::kind_of(id).is_some() { shared::ema::FIRST } else { id };
    let k = cell_ids().iter().position(|i| *i == id)?;
    if k < MAIN_CELLS {
        Some(((k % PER_ROW) * ICELL, ITEM_Y + (k / PER_ROW) * ICELL, ICELL))
    } else if k < MAIN_CELLS + PER_ROW {
        Some(((k - MAIN_CELLS) * ICELL, EXTRA_Y, ICELL))
    } else {
        let j = k - MAIN_CELLS - PER_ROW;
        if j < PAGE3_CELLS {
            Some(((j % PER_ROW) * ICELL, PAGE3_Y + (j / PER_ROW) * ICELL, ICELL))
        } else {
            let j = j - PAGE3_CELLS;
            if j < PAGE4_CELLS {
                Some(((j % PER_ROW) * ICELL, PAGE4_Y + (j / PER_ROW) * ICELL, ICELL))
            } else {
                let j = j - PAGE4_CELLS;
                if j < PAGE5_CELLS {
                    Some(((j % PER_ROW) * ICELL, PAGE5_Y + (j / PER_ROW) * ICELL, ICELL))
                } else {
                    let j = j - PAGE5_CELLS;
                    // La deuxieme rangee laisse ses cases 8 a 15 aux tuiles du kensa, du shiken et des glaces
                    // (`t::KENSA`, rangee de tuiles 26, colonnes 12 a 23).
                    let j = if j >= PER_ROW + 8 { j + 8 } else { j };
                    if j < PAGE6_CELLS {
                        Some(((j % PER_ROW) * ICELL, PAGE6_Y + (j / PER_ROW) * ICELL, ICELL))
                    } else {
                        let s = j - PAGE6_CELLS;
                        if s < SPARE_CELLS {
                            Some((SPARE_X + s * ICELL, SPARE_Y, ICELL))
                        } else {
                            let s = s - SPARE_CELLS;
                            if s < SPARE2_CELLS {
                                Some(((s % PER_ROW) * ICELL, SPARE2_Y + (s / PER_ROW) * ICELL, ICELL))
                            } else {
                                let s = s - SPARE2_CELLS;
                                (s < SPARE3_CELLS).then_some((s * ICELL, SPARE3_Y, ICELL))
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Taille en pixels des six faces d'une boite, a `density` pixels par unite.
fn face_px(s: Vec3, density: f32) -> [(usize, usize); 6] {
    let n = |v: f32| ((v * density).round() as usize).max(1);
    [(n(s.z), n(s.y)), (n(s.z), n(s.y)), (n(s.x), n(s.z)), (n(s.x), n(s.z)), (n(s.x), n(s.y)), (n(s.x), n(s.y))]
}

/// Range les faces dans une case, des plus hautes aux plus basses, en rangees ; None si elles n'y tiennent pas.
fn pack(v: &[Bx], density: f32) -> Option<Vec<[[usize; 4]; 6]>> {
    let mut faces: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(v.len() * 6);
    for (k, b) in v.iter().enumerate() {
        for (f, (w, h)) in face_px(b.s, density).into_iter().enumerate() {
            faces.push((k, f, w, h));
        }
    }
    faces.sort_by(|a, b| b.3.cmp(&a.3).then(b.2.cmp(&a.2)));
    let (mut x, mut y, mut row) = (0usize, 0usize, 0usize);
    let mut out = vec![[[0usize; 4]; 6]; v.len()];
    for (k, f, w, h) in faces {
        if w > ICELL || h > ICELL {
            return None;
        }
        if x + w > ICELL {
            x = 0;
            y += row;
            row = 0;
        }
        if y + h > ICELL {
            return None;
        }
        out[k][f] = [x, y, w, h];
        x += w;
        row = row.max(h);
    }
    Some(out)
}

/// Peint la texture d'un objet dans sa case et renvoie son modele ; `None` si la case deborde.
pub fn bake(img: &mut Img, id: shared::items::Id, kit: &Kit) -> Option<Model> {
    let (ox, oy, _) = cell(id)?;
    for y in 0..ICELL {
        for x in 0..ICELL {
            img.set_px(ox + x, oy + y, [0, 0, 0, 0]);
        }
    }
    let rects = [2.0, 1.5, 1.0].into_iter().find_map(|d| pack(&kit.v, d))?;
    let mut model = Model::default();
    for (k, (b, faces)) in kit.v.iter().zip(rects).enumerate() {
        let mut uv = [[0f32; 4]; 6];
        for (f, [x, y, w, h]) in faces.into_iter().enumerate() {
            let seed = id as u32 * 7919 + (k * 6 + f) as u32;
            for py in 0..h {
                for px in 0..w {
                    let c = texel(b.m, px, py, w, h, seed);
                    img.set_px(ox + x + px, oy + y + py, [c[0], c[1], c[2], 255]);
                }
            }
            let (ex, ey) = (margin(w as f32), margin(h as f32));
            let s = AT as f32;
            uv[f] = [((ox + x) as f32 + ex) / s, ((oy + y) as f32 + ey) / s, ((ox + x + w) as f32 - ex) / s, ((oy + y + h) as f32 - ey) / s];
        }
        // L'objet est centre sur l'origine et tient dans un cube de cote 1.
        let c = (b.c - Vec3::new(0.0, 8.0, 0.0)) / 16.0;
        let (rz, ry, rx) = b.q.to_euler(EulerRot::ZYX);
        let rot = Vec3::new(rx.to_degrees(), ry.to_degrees(), rz.to_degrees());
        model.parts.push(Part { c, h: b.s / 32.0, rot, pivot: c, leg: 0, uv, role: crate::models::Role::Whole });
    }
    Some(model)
}

// ---------------------------------------------------------------------------------------------
// Modeles plats des blocs minces

/// Coin haut-gauche, dans l'atlas, de la tuile d'un objet.
fn tile_origin(id: shared::items::Id) -> (usize, usize) {
    let tile = items::icon(id) as usize;
    ((tile % 32) * TILE, (tile / 32) * TILE)
}

/// Rectangle de l'atlas couvrant les pixels [x0, x1[ x [y0, y1[ du dessin, a peine rentre pour ne pas baver.
fn rect(o: (usize, usize), x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
    let k = (TILE / N) as f32;
    let e = 0.04;
    let u = |x: f32, grow: f32| (o.0 as f32 + x * k + e * grow) / AT as f32;
    let v = |y: f32, grow: f32| (o.1 as f32 + y * k + e * grow) / AT as f32;
    [u(x0, (x1 - x0).signum()), v(y0, (y1 - y0).signum()), u(x1, (x0 - x1).signum()), v(y1, (y0 - y1).signum())]
}

/// Donne de l'epaisseur au dessin d'un bloc mince : ses pixels opaques, regroupes en grands rectangles.
pub fn extrude(img: &Img, id: shared::items::Id) -> Model {
    let o = tile_origin(id);
    let k = TILE / N;
    epaissir(o, |x, y| img.0[((o.1 + y * k) * AT + o.0 + x * k) * 4 + 3] > 127)
}

/// Le modele d'un objet : celui du jeu, ou celui que l'on tire du dessin d'un objet de pays ou de mod.
pub enum Forme<'a> {
    Jeu(&'a Model),
    Dessin(std::sync::Arc<Model>),
}

impl std::ops::Deref for Forme<'_> {
    type Target = Model;
    fn deref(&self) -> &Model {
        match self {
            Forme::Jeu(m) => m,
            Forme::Dessin(m) => m,
        }
    }
}

/// Le modele de l'objet `id`. Un objet de pays ou de mod n'en a pas d'avance : son dessin prend de l'epaisseur la
/// premiere fois qu'on le voit hors d'une case. None : un bloc plein, ou un objet sans modele.
pub fn forme(shapes: &Shapes, id: shared::items::Id) -> Option<Forme<'_>> {
    forme_de(shapes, id, 0)
}
/// De meme ; un outil dessine par un joueur (sa parure `art`) n'a pas le modele du jeu, `nobori::push_item_cloth` le montre.
pub fn forme_de(shapes: &Shapes, id: shared::items::Id, art: u64) -> Option<Forme<'_>> {
    type Dessins = HashMap<(shared::blocks::Tile, shared::items::Id, u16, u32), std::sync::Arc<Model>>;
    static DESSINS: std::sync::Mutex<Option<Dessins>> = std::sync::Mutex::new(None);
    let (id, art) = crate::pieces::reel(id, art);
    if crate::pieces::dessine(id, art) || crate::pieces::bati(id).is_some() {
        return Some(Forme::Dessin(Default::default()));
    }
    if let Some(m) = shapes.get(&id) {
        return Some(Forme::Jeu(m));
    }
    // Une piece de l'atelier n'a pas de modele a elle : `nobori::push_item_cloth` montre celle de son plan.
    if id == shared::apport::PIECE as shared::items::Id || id == shared::apport::LOT || id == shared::apport::CHUTE || id == shared::apport::OUVRAGE {
        return Some(Forme::Dessin(Default::default()));
    }
    let tile = items::icon(id);
    let bloc = shared::blocks::is_block_item(id);
    // Un bloc de pays ou de mod qui n'est pas un cube : ses boites, ou son dessin en epaisseur.
    let boites = bloc && solid_shape(id);
    if id == 0 || crate::pages::fixe(tile) || (bloc && !boites && !mince(id)) {
        return None;
    }
    // Sa case de l'atlas peut changer de place, et un autre mod prendre son numero : le modele suit.
    let (place, edition) = (crate::pages::place(tile), shared::mods::edition());
    let mut d = DESSINS.lock().unwrap_or_else(|e| e.into_inner());
    let d = d.get_or_insert_with(HashMap::new);
    if d.len() > 512 {
        d.clear();
    }
    // La forme d'un bloc compte autant que sa texture : un demi-bloc et ses marches ont la meme.
    // Un meuble a plusieurs peaux : le modele suit la place de chacune.
    let place = if shared::apport::meuble_de(id) { shared::usa::meubles::en_main(id).iter().fold(place, |a, p| a.wrapping_mul(31).wrapping_add(crate::pages::place(p.1[0]))) } else { place };
    let m = d.entry((tile, if boites { id } else { 0 }, place, edition)).or_insert_with(|| {
        if boites {
            return std::sync::Arc::new(block_model(id));
        }
        let px = crate::pages::pixels(tile);
        let k = TILE / N;
        let o = ((place as usize % 32) * TILE, (place as usize / 32) * TILE);
        std::sync::Arc::new(epaissir(o, |x, y| px[(y * k * TILE + x * k) * 4 + 3] > 127))
    });
    Some(Forme::Dessin(m.clone()))
}

/// Un dessin de la case qui commence en `o` de l'atlas, en volume : ses pixels `solid`, en grands rectangles.
fn epaissir(o: (usize, usize), solid: impl Fn(usize, usize) -> bool) -> Model {
    let n = N as f32;
    let mut used = [[false; N]; N];
    let mut model = Model::default();
    for y in 0..N {
        for x in 0..N {
            if used[y][x] || !solid(x, y) {
                continue;
            }
            let mut x1 = x;
            while x1 < N && solid(x1, y) && !used[y][x1] {
                x1 += 1;
            }
            let mut y1 = y + 1;
            while y1 < N && (x..x1).all(|i| solid(i, y1) && !used[y1][i]) {
                y1 += 1;
            }
            for row in used.iter_mut().take(y1).skip(y) {
                row[x..x1].fill(true);
            }
            let (fx0, fy0, fx1, fy1) = (x as f32, y as f32, x1 as f32, y1 as f32);
            let c = Vec3::new((fx0 + fx1) / 2.0 / n - 0.5, 0.5 - (fy0 + fy1) / 2.0 / n, 0.0);
            let uv = [
                rect(o, fx1 - 1.0, fy0, fx1, fy1),
                rect(o, fx0, fy0, fx0 + 1.0, fy1),
                rect(o, fx0, fy0, fx1, fy0 + 1.0),
                rect(o, fx0, fy1 - 1.0, fx1, fy1),
                rect(o, fx0, fy0, fx1, fy1),
                rect(o, fx1, fy0, fx0, fy1),
            ];
            model.parts.push(Part { c, h: Vec3::new((fx1 - fx0) / 2.0 / n, (fy1 - fy0) / 2.0 / n, 1.0 / 32.0), rot: Vec3::ZERO, pivot: c, leg: 0, uv, role: crate::models::Role::Whole });
        }
    }
    model
}

// ---------------------------------------------------------------------------------------------
// Icones

/// Texel de l'atlas sous le point (a, b) d'un rectangle de texture.
fn sample(img: &Img, r: [f32; 4], a: f32, b: f32) -> [u8; 4] {
    let x = ((r[0] + a * (r[2] - r[0])) * AT as f32) as usize;
    let y = ((r[1] + b * (r[3] - r[1])) * AT as f32) as usize;
    // L'image du jeu a trois pages de haut : v va de 0 a 3.
    let rows = img.0.len() / (AT * 4);
    let i = (y.min(rows - 1) * AT + x.min(AT - 1)) * 4;
    [img.0[i], img.0[i + 1], img.0[i + 2], img.0[i + 3]]
}

type Hit = ([u8; 3], f32, usize);

/// Les pieces d'un modele telles qu'elles sont posees : leur centre et leur rotation.
fn placed(model: &Model) -> Vec<(Vec3, Quat, &Part)> {
    model
        .parts
        .iter()
        .map(|p| {
            let q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
            (p.pivot + q * (p.c - p.pivot), q, p)
        })
        .collect()
}

/// Le cadre de l'icone d'un objet : la rotation du modele devant l'oeil, le milieu de l'objet projete, et
/// l'echelle qui lui fait remplir la case (points de l'icone par unite du modele).
fn icon_frame(id: shared::items::Id, model: &Model) -> (Mat3, Vec3, f32) {
    let view = itemdefs::pose(id).view();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (c, q, p) in placed(model) {
        for k in 0..8 {
            let corner = Vec3::new(if k & 1 == 0 { -p.h.x } else { p.h.x }, if k & 2 == 0 { -p.h.y } else { p.h.y }, if k & 4 == 0 { -p.h.z } else { p.h.z });
            let v = view * (c + q * corner);
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let span = (hi.x - lo.x).max(hi.y - lo.y).max(0.05);
    (view, (lo + hi) / 2.0, (N as f32 - 4.0) * itemdefs::fill(id) / span)
}

/// Ou tombe, sur l'icone d'un objet (N points de cote, l'origine en haut a gauche), un point de son modele.
pub fn icon_point(id: shared::items::Id, model: &Model, p: Vec3) -> [f32; 2] {
    let (view, mid, ppu) = icon_frame(id, model);
    let v = view * p;
    [(v.x - mid.x) * ppu + N as f32 / 2.0, N as f32 / 2.0 - (v.y - mid.y) * ppu]
}

/// Dessine l'icone d'un objet d'apres son modele : N x N pixels RGBA.
pub fn draw_icon(img: &Img, id: shared::items::Id, model: &Model) -> Vec<[u8; 4]> {
    let (view, mid, ppu) = icon_frame(id, model);
    let inv = view.transpose();
    let parts = placed(model);
    let light = Vec3::new(-0.45, 0.75, 0.5).normalize();

    // Lance un rayon : couleur, profondeur et piece touchee.
    let trace = |sx: f32, sy: f32| -> Option<Hit> {
        let (o, d) = (inv * Vec3::new(sx, sy, 50.0), inv * Vec3::NEG_Z);
        let mut best: Option<Hit> = None;
        for (k, (c, q, p)) in parts.iter().enumerate() {
            let qi = q.inverse();
            let (lo_, ld) = (qi * (o - *c), qi * d);
            let (mut t0, mut t1, mut axis) = (f32::MIN, f32::MAX, 0);
            let mut miss = false;
            for a in 0..3 {
                if ld[a].abs() < 1e-6 {
                    if lo_[a].abs() > p.h[a] {
                        miss = true;
                    }
                    continue;
                }
                let (ta, tb) = ((-p.h[a] - lo_[a]) / ld[a], (p.h[a] - lo_[a]) / ld[a]);
                let (near, far) = (ta.min(tb), ta.max(tb));
                if near > t0 {
                    t0 = near;
                    axis = a;
                }
                t1 = t1.min(far);
            }
            if miss || t0 > t1 || best.is_some_and(|b| b.1 <= t0) {
                continue;
            }
            let hit = lo_ + ld * t0;
            let n = |a: usize| ((hit[a] + p.h[a]) / (2.0 * p.h[a])).clamp(0.0, 0.9999);
            let plus = ld[axis] < 0.0;
            let (f, a, b) = match (axis, plus) {
                (0, true) => (0, 1.0 - n(2), 1.0 - n(1)),
                (0, false) => (1, n(2), 1.0 - n(1)),
                (1, true) => (2, n(0), n(2)),
                (1, false) => (3, n(0), 1.0 - n(2)),
                (_, true) => (4, n(0), 1.0 - n(1)),
                (_, false) => (5, 1.0 - n(0), 1.0 - n(1)),
            };
            let px = sample(img, p.uv[f], a.clamp(0.0, 0.9999), b.clamp(0.0, 0.9999));
            if px[3] < 128 {
                continue;
            }
            let mut normal = Vec3::ZERO;
            normal[axis] = if plus { 1.0 } else { -1.0 };
            let lit = 0.76 + 0.36 * (view * (*q * normal)).dot(light).max(0.0);
            let col = [0, 1, 2].map(|i| (px[i] as f32 * lit).min(255.0) as u8);
            best = Some((col, t0, k));
        }
        best
    };

    const SS: usize = 3;
    let mut px = vec![None::<Hit>; N * N];
    for y in 0..N {
        for x in 0..N {
            let mut hits: Vec<Hit> = Vec::with_capacity(SS * SS);
            for j in 0..SS {
                for i in 0..SS {
                    let sx = mid.x + (x as f32 + (i as f32 + 0.5) / SS as f32 - N as f32 / 2.0) / ppu;
                    let sy = mid.y - (y as f32 + (j as f32 + 0.5) / SS as f32 - N as f32 / 2.0) / ppu;
                    hits.extend(trace(sx, sy));
                }
            }
            if hits.len() * 3 >= SS * SS {
                // Couleur la plus frequente parmi les rayons : pas de degrade flou.
                px[y * N + x] = hits.iter().max_by_key(|h| hits.iter().filter(|o| o.0 == h.0).count()).copied();
            }
        }
    }
    let around = |x: usize, y: usize| {
        [(1i32, 0i32), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(move |(dx, dy)| {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            ((0..N as i32).contains(&nx) && (0..N as i32).contains(&ny)).then(|| ny as usize * N + nx as usize)
        })
    };
    let mut out = vec![[0u8; 4]; N * N];
    for y in 0..N {
        for x in 0..N {
            match px[y * N + x] {
                Some((mut c, depth, part)) => {
                    // Trait d'ombre la ou une autre piece passe nettement devant.
                    if around(x, y).any(|i| px[i].is_some_and(|(_, d2, p2)| p2 != part && depth - d2 > 1.6 / 16.0)) {
                        c = c.map(|v| (v as u32 * 62 / 100) as u8);
                    }
                    out[y * N + x] = [c[0], c[1], c[2], 255];
                }
                // Contour a l'encre.
                None if around(x, y).any(|i| px[i].is_some()) => out[y * N + x] = [INK[0], INK[1], INK[2], 255],
                None => {}
            }
        }
    }
    out
}

/// Refait l'icone de chaque objet d'apres son modele, dans sa tuile de l'atlas.
pub fn icons(img: &mut Img, shapes: &Shapes) {
    // Les ema gardent leur icone dessinee, que l'on teinte.
    let todo: Vec<(shared::items::Id, &Model)> = ids().into_iter().filter(|id| shared::ema::kind_of(*id).is_none()).filter_map(|id| shapes.get(&id).map(|m| (id, m))).collect();
    // Chaque icone se dessine d'apres l'atlas tel qu'il est avant toutes les icones (aucun modele ne lit la case
    // d'un autre objet) : on les dessine en parallele, puis on les pose (plus d'une seconde au demarrage sinon).
    let drawn: Vec<(shared::items::Id, Vec<[u8; 4]>)> = {
        let img: &Img = img;
        {
            let n = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 12);
            let per = todo.len().div_ceil(n).max(1);
            std::thread::scope(|s| {
                let jobs: Vec<_> = todo.chunks(per).map(|part| s.spawn(move || part.iter().map(|&(id, m)| (id, draw_icon(img, id, m))).collect::<Vec<_>>())).collect();
                jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
            })
        }
    };
    place_icons(img, drawn);
}

/// Pose les icones dessinees dans leurs cases de l'atlas.
fn place_icons(img: &mut Img, drawn: Vec<(shared::items::Id, Vec<[u8; 4]>)>) {
    let k = TILE / N;
    for (id, icon) in drawn {
        let o = tile_origin(id);
        for y in 0..TILE {
            for x in 0..TILE {
                img.set_px(o.0 + x, o.1 + y, icon[(y / k) * N + x / k]);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Construction, export et relecture

/// Construit tous les modeles : les objets piece par piece, les blocs minces d'apres leur dessin.
pub fn build(img: &mut Img) -> Shapes {
    let mut shapes = Shapes::new();
    for id in flat_ids() {
        shapes.insert(id, extrude(img, id));
    }
    for id in shared::blocks::all_ids().filter(|id| solid_shape(*id) && items::place_block(*id).is_some() && crate::pages::fixe(items::icon(*id))) {
        shapes.insert(id, block_model(id));
    }
    for id in ids() {
        if let Some(model) = bake(img, id, &itemdefs::design(id)) {
            shapes.insert(id, model);
        }
    }
    shapes
}

/// Nom de fichier d'un objet : son numero (qui fait foi a la relecture), puis son nom sans accents ni espaces.
pub fn file_name(id: shared::items::Id) -> String {
    let slug: String = items::name(id).to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("{id:03}_{}.bbmodel", slug.trim_matches('_'))
}

/// Exporte tous les objets dans `dir`/items. Renvoie le nombre de fichiers ecrits.
pub fn export(dir: &Path, img: &Img, shapes: &Shapes) -> Result<usize, String> {
    let out = dir.join("items");
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut n = 0;
    for id in ids() {
        if let (Some(model), Some(cell)) = (shapes.get(&id), cell(id)) {
            fs::write(out.join(file_name(id)), assets::bbmodel(&items::name(id), cell, 0.5, model, img)?).map_err(|e| e.to_string())?;
            n += 1;
        }
    }
    Ok(n)
}

/// Applique les fichiers de `dir`/items par-dessus les modeles integres. Renvoie un compte rendu par fichier.
pub fn load(dir: &Path, img: &mut Img, shapes: &mut Shapes) -> Vec<String> {
    let mut log = Vec::new();
    let Ok(files) = fs::read_dir(dir.join("items")) else { return log };
    for f in files.flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        if !name.ends_with(".bbmodel") {
            continue;
        }
        // Le numero en tete du nom dit de quel objet il s'agit.
        let Some((id, cell)) = name.split('_').next().and_then(|n| n.parse::<shared::items::Id>().ok()).and_then(|id| Some((id, cell(id)?))) else {
            log.push(format!("{name} : numero d'objet inconnu, fichier ignore"));
            continue;
        };
        match fs::read_to_string(f.path()).map_err(|e| e.to_string()).and_then(|t| assets::read_bbmodel(&t, cell, 0.5, img)) {
            Ok(model) => {
                shapes.insert(id, model);
            }
            Err(e) => log.push(format!("{name} : {e}")),
        }
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_a_real_model() {
        let mut img = crate::atlas::build();
        let shapes = build(&mut img);
        icons(&mut img, &shapes);
        // La derniere rangee de cases partage sa hauteur avec des tuiles, a partir de la douzieme case.
        assert!(cell_ids().len() <= MAIN_CELLS + PER_ROW + PAGE3_CELLS + PAGE4_CELLS + PAGE5_CELLS + PAGE6_CELLS - 8 + SPARE_CELLS + SPARE2_CELLS + SPARE3_CELLS, "plus d'objets que de cases de texture libres");
        assert!(PAGE6_Y + 2 * ICELL <= 5 * AT + (shared::blocks::t::HORI as usize - 5 * 1024) / 32 * TILE, "les cases de la sixieme page passent sous les tuiles de l'archeologie");
        let mut names = std::collections::HashSet::new();
        for id in ids() {
            let kit = itemdefs::design(id);
            let name = items::name(id);
            assert!(kit.v.len() >= 3, "{name} : un vrai modele a plusieurs pieces ({})", kit.v.len());
            assert!([2.0, 1.5].into_iter().any(|d| pack(&kit.v, d).is_some()), "{name} : la texture ne tient pas dans sa case");
            // Tout tient dans le cube de l'objet, a peu de chose pres.
            for p in &shapes[&id].parts {
                assert!(p.c.abs().max_element() <= 0.75, "{name} : piece hors du cube ({:?})", p.c);
            }
            // L'icone est dessinee, avec assez de pixels pour se lire.
            let o = tile_origin(id);
            let k = TILE / N;
            let opaque = (0..N * N).filter(|i| img.0[((o.1 + i / N * k) * AT + o.0 + i % N * k) * 4 + 3] > 127).count();
            assert!(opaque >= 90, "{name} : icone presque vide ({opaque} pixels)");
            assert!(names.insert(file_name(id)), "deux objets auraient le meme fichier : {}", file_name(id));
        }
        for id in flat_ids() {
            assert!(!shapes[&id].parts.is_empty(), "{} n'a aucun pixel", items::name(id));
        }
    }

    #[test]
    fn blockbench_roundtrip_keeps_models() {
        let mut img = crate::atlas::build();
        let shapes = build(&mut img);
        for id in [items::tool_id(items::SWORD, 2), items::YUMI, items::BENTO, items::KOBAN, items::BUCKET] {
            let cell = cell(id).unwrap();
            let text = assets::bbmodel(&items::name(id), cell, 0.5, &shapes[&id], &img).unwrap();
            let mut copy = Img(img.0.clone());
            let back = assets::read_bbmodel(&text, cell, 0.5, &mut copy).unwrap();
            assert_eq!(copy.0, img.0, "la texture de {} doit revenir identique", items::name(id));
            assert_eq!(back.parts.len(), shapes[&id].parts.len());
            for (a, b) in shapes[&id].parts.iter().zip(&back.parts) {
                assert!(a.c.distance(b.c) < 1e-4 && a.h.distance(b.h) < 1e-4 && a.rot.distance(b.rot) < 1e-2, "piece deplacee dans {}", items::name(id));
                for f in 0..6 {
                    for k in 0..4 {
                        assert!((a.uv[f][k] - b.uv[f][k]).abs() < 1e-5, "UV modifie dans {}", items::name(id));
                    }
                }
            }
        }
    }

    /// Les cases des modeles d'objets, effacees avant d'etre peintes, ne tombent sur aucune tuile deja dessinee.
    #[test]
    fn item_cells_cover_no_tile() {
        let base = crate::atlas::build();
        let mut clash = Vec::new();
        for id in ids() {
            let Some((ox, oy, n)) = cell(id) else { continue };
            if (oy..oy + n).any(|y| (ox..ox + n).any(|x| base.0[(y * AT + x) * 4 + 3] > 0)) {
                clash.push(items::name(id));
            }
        }
        assert!(clash.is_empty(), "des cases d'objets recouvrent des tuiles : {}", clash.join(", "));
    }
}

#[cfg(test)]
mod icones_paralleles {
    use super::*;

    /// Les icones dessinees en parallele (d'apres l'atlas d'avant) sont exactement celles qu'on obtenait en les
    /// dessinant une a une, chacune apres les precedentes : aucun modele ne lit la case d'un autre objet.
    #[test]
    fn meme_atlas_qu_une_a_une() {
        let mut a = crate::atlas::build();
        let _ = crate::models::build(&mut a);
        let shapes = build(&mut a);
        let mut b = Img(a.0.clone());
        icons(&mut a, &shapes);
        for id in ids().into_iter().filter(|id| shared::ema::kind_of(*id).is_none()) {
            let Some(m) = shapes.get(&id) else { continue };
            let icon = draw_icon(&b, id, m);
            place_icons(&mut b, vec![(id, icon)]);
        }
        assert!(a.0 == b.0, "les icones different");
    }
}
