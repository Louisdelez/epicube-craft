//! Rendu wgpu : Vulkan en priorite, repli sur le backend natif si Vulkan est absent.
//! La scene est dessinee hors ecran, puis une passe finale ajoute les contours a l'encre
//! et l'interface.
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex};
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::atlas::{AT, TILE};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vtx {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub color: [u8; 4],
    /// [ciel, bloc, sans eclairage, mouvement (eau, vegetation)]
    pub light: [u8; 4],
    /// La teinte du pays (herbe, feuillage, eau) : 128 laisse la texture telle quelle, jusqu'a deux fois plus vive.
    pub tint: [u8; 4],
}

/// Pas de teinte.
pub const NO_TINT: [u8; 4] = [128, 128, 128, 255];

/// n° 58 et 59 de l'audit Horizon : une boite orientee (piece de creature, d'objet porte...) en un seul
/// enregistrement de 152 octets, deployee en 36 sommets par le shader (`vs_box`) ; avant, le processeur ecrivait et
/// envoyait les 36 sommets (1 152 octets) de chaque boite a chaque image.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BoxInst {
    /// Le centre de la boite.
    pub o: [f32; 3],
    /// Ses trois demi-axes (l'axe fois la demi-taille).
    pub ax: [f32; 3],
    pub ay: [f32; 3],
    pub az: [f32; 3],
    /// Le rectangle de l'atlas de chaque face (+x, -x, +y, -y, +z, -z) : u0, v0, u1, v1.
    pub uv: [[f32; 4]; 6],
    pub color: [u8; 4],
    pub light: [u8; 4],
}

/// n° 67 : une particule (un carre tourne vers la camera) par instance, deployee par le shader (`vs_quad`) : 64 octets
/// au lieu de ses 6 sommets (192 octets) refaits et envoyes a chaque image.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct QuadInst {
    /// Le centre du carre.
    pub o: [f32; 3],
    /// Ses demi-axes : vers la droite et vers le haut de l'image (deja tournes et mis a sa taille).
    pub r: [f32; 3],
    pub u: [f32; 3],
    /// Le rectangle de l'atlas : u0, v0, u1, v1.
    pub uv: [f32; 4],
    pub color: [u8; 4],
    pub light: [u8; 4],
}

/// Les coins d'un carre de particule (comme `push_sprite`) : (a, b) de 0 a 1, puis l'ordre des deux triangles.
const QUAD_CORNERS: [(f32, f32); 4] = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];

impl QuadInst {
    /// Les 6 sommets du carre, comme les deploie `vs_quad`.
    pub fn expand(&self, out: &mut Vec<Vtx>) {
        let (o, r, u) = (glam::Vec3::from(self.o), glam::Vec3::from(self.r), glam::Vec3::from(self.u));
        let q = self.uv;
        for k in BOX_ORDER {
            let (a, b) = QUAD_CORNERS[k];
            let pos = (o + r * (a * 2.0 - 1.0) + u * (1.0 - b * 2.0)).to_array();
            out.push(Vtx { pos, uv: [q[0] + (q[2] - q[0]) * a, q[1] + (q[3] - q[1]) * b], color: self.color, light: self.light, tint: NO_TINT });
        }
    }
}

/// Les coins de chaque face (`mesh::FACES`), leur place dans la tuile (`mesh::UVS`), l'ordre des deux triangles.
const BOX_ORDER: [usize; 6] = [0, 1, 2, 0, 2, 3];

impl BoxInst {
    /// Les 36 sommets de la boite, comme les deploie `vs_box` (pour les listes qui restent en sommets : la lueur).
    pub fn expand(&self, out: &mut Vec<Vtx>) {
        let (o, ax, ay, az) = (glam::Vec3::from(self.o), glam::Vec3::from(self.ax), glam::Vec3::from(self.ay), glam::Vec3::from(self.az));
        for (f, (_, corners)) in crate::mesh::FACES.iter().enumerate() {
            let s = crate::mesh::SHADE[f] as u32;
            let c = self.color;
            let color = [(c[0] as u32 * s / 255) as u8, (c[1] as u32 * s / 255) as u8, (c[2] as u32 * s / 255) as u8, c[3]];
            let r = self.uv[f];
            for k in BOX_ORDER {
                let q = glam::Vec3::from(corners[k]) * 2.0 - glam::Vec3::ONE;
                let [a, b] = crate::mesh::UVS[k];
                let pos = (o + ax * q.x + ay * q.y + az * q.z).to_array();
                out.push(Vtx { pos, uv: [r[0] + a * (r[2] - r[0]), r[1] + b * (r[3] - r[1])], color, light: self.light, tint: NO_TINT });
            }
        }
    }
}

/// Un sommet du terrain, compact (24 octets au lieu de 32) : sa position dans le chunk et sa place dans l'atlas en
/// entiers, decodees par le shader (`vs_terrain`). Les quatre sommets d'un carre se suivent ; les indices sont
/// les memes pour tous les carres (`quad_indices`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TVtx {
    /// x et z : (position - coin du chunk + 8) x 2048 ; y : (hauteur + 16) x 2048 sur 20 bits, les 16 hauts ici et
    /// les 4 bas dans `p[3]`, avec la page de l'atlas au-dessus.
    pub p: [u16; 4],
    /// u et v dans la page, x 65536.
    pub uv: [u16; 2],
    pub color: [u8; 4],
    pub light: [u8; 4],
    pub tint: [u8; 4],
}

/// Le pas des positions compactes : 1/2048 de bloc.
const TPOS: f32 = 2048.0;

impl TVtx {
    /// Le sommet `v` d'un chunk dont le coin est en (`ox`, `oz`).
    pub fn pack(v: &Vtx, ox: f32, oz: f32) -> TVtx {
        let q = |x: f32, off: f32, max: f32| ((x + off) * TPOS).round().clamp(0.0, max) as u32;
        let (x, z) = (q(v.pos[0] - ox, 8.0, 65535.0), q(v.pos[2] - oz, 8.0, 65535.0));
        let y = q(v.pos[1], 16.0, ((1 << 20) - 1) as f32);
        let page = v.uv[1].floor().max(0.0);
        let frac = |f: f32| (f * 65536.0).round().clamp(0.0, 65535.0) as u16;
        TVtx {
            p: [x as u16, (y >> 4) as u16, z as u16, ((y & 15) | ((page as u32) << 4)) as u16],
            uv: [frac(v.uv[0]), frac(v.uv[1] - page)],
            color: v.color,
            light: v.light,
            tint: v.tint,
        }
    }

    /// La position et les coordonnees de texture d'origine (a la precision pres) : pour les essais.
    #[cfg(test)]
    pub fn unpack(&self, ox: f32, oz: f32) -> ([f32; 3], [f32; 2]) {
        let y = ((self.p[1] as u32) << 4 | (self.p[3] as u32 & 15)) as f32 / TPOS - 16.0;
        let page = (self.p[3] >> 4) as f32;
        ([self.p[0] as f32 / TPOS - 8.0 + ox, y, self.p[2] as f32 / TPOS - 8.0 + oz], [self.uv[0] as f32 / 65536.0, page + self.uv[1] as f32 / 65536.0])
    }
}

/// Le maillage d'un chunk pret pour la carte : les carres de chaque liste a la suite (blocs pleins, decoupes,
/// vus des deux cotes ; puis les translucides a part), en sommets compacts.
#[derive(Default)]
pub struct Packed {
    pub ov: Vec<TVtx>,
    pub tv: Vec<TVtx>,
    /// Carres des blocs pleins, des decoupes et des faces vues des deux cotes dans `ov`.
    pub n: [u32; 3],
    /// Debut de chaque tranche, en carres, dans chaque sorte (`GROUPS`), compte depuis le debut de sa liste ; la
    /// derniere ligne : la fin de chaque sorte.
    pub marks: [[u32; GROUPS]; SECTIONS + 1],
    /// Le centre de chaque carre translucide, dans l'ordre de `tv` : pour les ranger du plus loin au plus proche.
    pub tc: Vec<[f32; 3]>,
    /// Tous les carres translucides sont a plat, dans un meme plan (une eau calme) : ils ne se recouvrent jamais a
    /// l'ecran et ne sont jamais ranges (n° 27).
    pub flat: bool,
    /// n° 2 : quand la carte lit les faces en enregistrements (`COMPACT`), ceux des opaques puis des translucides, un
    /// par carre dans le meme ordre, et les sommets des carres qu'aucun ne redonne (`faces`) ; `ov` et `tv` sont
    /// alors vides.
    pub rec: [Vec<[u32; 6]>; 2],
    pub full: [Vec<TVtx>; 2],
}

impl Packed {
    /// Les carres de la liste `list` (0 : opaques, 1 : translucides).
    pub fn quads(&self, list: usize) -> usize {
        let v = if list == 0 { &self.ov } else { &self.tv };
        v.len() / 4 + self.rec[list].len()
    }
}

/// n° 2 : les maillages se font en enregistrements de 24 octets (`faces`) ; mis par `Gfx` quand ses shaders les
/// lisent (pas sur OpenGL).
pub static COMPACT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Les sortes de carres d'un maillage pret pour la carte (n° 7) : dans les blocs pleins puis dans les faces
/// decoupees, les carres sont ranges par orientation (les six de `DIRS6`, puis les autres) ; puis les faces vues des
/// deux cotes ; puis les translucides. Les faces tournees dos a la camera d'un chunk entier ne sont pas envoyees.
pub const GROUPS: usize = 16;
/// La liste de chaque sorte : 0 blocs pleins, 1 faces decoupees, 2 vues des deux cotes, 3 translucides.
const GROUP_LIST: [usize; GROUPS] = [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 3];
/// La premiere sorte de chaque liste (et la fin, en dernier).
/// (Les deux premieres listes ont sept sortes : les six orientations, plus « les autres ».)
const LIST_GROUPS: [usize; 5] = [0, 7, 14, 15, 16];

/// L'orientation d'un carre (son indice dans `DIRS6`), d'apres le sens de ses deux premiers triangles, celui que
/// lit la carte pour ecarter les faces de dos ; 6 s'il n'est pas tourne selon un axe.
fn quad_dir(v: &[Vtx]) -> usize {
    let (a, b, c) = (Vec3::from(v[0].pos), Vec3::from(v[1].pos), Vec3::from(v[2].pos));
    let n = (b - a).cross(c - a);
    let l = n.abs();
    let len = l.x + l.y + l.z;
    if len < 1e-9 {
        return 6;
    }
    let axis = if l.x >= l.y && l.x >= l.z { 0 } else if l.y >= l.z { 1 } else { 2 };
    if len - l[axis] > 1e-3 * len {
        return 6;
    }
    axis * 2 + (n[axis] > 0.0) as usize
}

/// Range les carres de `m` sorte par sorte (`GROUPS`) en sommets compacts (le chunk a son coin en `ox`, `oz`) :
/// dans chaque sorte, tranche par tranche.
pub fn pack(m: &MeshData, ox: f32, oz: f32) -> Packed {
    let mut p = Packed { flat: true, ..Default::default() };
    for (k, list) in [&m.oi, &m.oc, &m.oi2, &m.ti].into_iter().enumerate() {
        let (verts, out) = if k < 3 { (&m.ov, &mut p.ov) } else { (&m.tv, &mut p.tv) };
        if k < 3 {
            p.n[k] = (list.len() / 6) as u32;
        }
        let quads: Vec<&[u32]> = list.chunks_exact(6).collect();
        let sorted = LIST_GROUPS[k + 1] - LIST_GROUPS[k] > 1;
        let dirs: Vec<usize> = if sorted { quads.iter().map(|q| quad_dir(&verts[q[0] as usize..q[0] as usize + 4])).collect() } else { vec![0; quads.len()] };
        let mut at = 0u32;
        for (d, g) in (LIST_GROUPS[k]..LIST_GROUPS[k + 1]).enumerate() {
            for s in 0..SECTIONS {
                p.marks[s][g] = at;
                for qi in (m.marks[s][k] / 6) as usize..(m.marks[s + 1][k] / 6) as usize {
                    if dirs[qi] == d {
                        let q = quads[qi];
                        let v = &verts[q[0] as usize..q[0] as usize + 4];
                        out.extend(v.iter().map(|v| TVtx::pack(v, ox, oz)));
                        if k == 3 {
                            let c = v.iter().fold(Vec3::ZERO, |a, v| a + Vec3::from(v.pos)) * 0.25 + if crate::liquides::huileux(v[0].light[3]) { Vec3::Y * DESSUS } else { Vec3::ZERO };
                            p.flat &= matches!(quad_dir(v), 2 | 3) && p.tc.first().map_or(true, |f| f[1] == c.y);
                            p.tc.push(c.to_array());
                        }
                        at += 1;
                    }
                }
            }
            p.marks[SECTIONS][g] = at;
        }
    }
    if COMPACT.load(std::sync::atomic::Ordering::Relaxed) {
        p.compact();
    }
    p
}

impl Packed {
    /// n° 2 : les sommets en enregistrements (`faces`).
    pub fn compact(&mut self) {
        for (list, v) in [std::mem::take(&mut self.ov), std::mem::take(&mut self.tv)].into_iter().enumerate() {
            (self.rec[list], self.full[list]) = crate::faces::compact(&v);
        }
    }
}

/// Une etape de la recomposition d'une liste d'un maillage dans le tampon du terrain, en places de 24 octets :
/// recopier une place de l'ancien maillage, ou ecrire.
#[derive(Debug, PartialEq)]
enum SpliceOp {
    Copy { from: u64, to: u64, len: u64 },
    Write { to: u64, data: Vec<[u32; 6]> },
}

/// Comment recomposer une liste a la place `dst` (n° 90 et 93) : ses morceaux (`splice_plan`), une place par carre
/// (n° 2 : son enregistrement) ou quatre (ses sommets). Avec les enregistrements, apres les `total` carres : tous les
/// sommets entiers de l'ancien maillage (ses carres gardes y renvoient), puis ceux des nouvelles tranches, auxquels
/// renvoient leurs enregistrements, decales d'autant. `old` : (debut, carres, sommets entiers) de l'ancienne.
fn splice_list(old: Option<(u64, u32, u32)>, dst: u64, total: u32, segs: &[Seg], compact: bool, rec: &[[u32; 6]], verts: &[TVtx], full: &[TVtx]) -> Vec<SpliceOp> {
    let per = if compact { 1 } else { 4 };
    let old_full = if compact { old.map_or(0, |o| o.2) } else { 0 };
    let mut ops = Vec::new();
    for &(at, from_old, src, len) in segs {
        let (to, n) = (dst + at as u64 * per, len as u64 * per);
        if from_old {
            if let Some((start, ..)) = old {
                ops.push(SpliceOp::Copy { from: start + src as u64 * per, to, len: n });
            }
        } else if compact {
            let data = rec[src as usize..(src + len) as usize].iter().map(|r| if r[5] & crate::faces::FULL != 0 { [r[0] + old_full, r[1], r[2], r[3], r[4], r[5]] } else { *r }).collect();
            ops.push(SpliceOp::Write { to, data });
        } else {
            ops.push(SpliceOp::Write { to, data: verts[src as usize * 4..(src + len) as usize * 4].iter().map(crate::faces::words).collect() });
        }
    }
    if compact {
        let fulls = dst + total as u64;
        if let Some((start, quads, n)) = old.filter(|o| o.2 > 0) {
            ops.push(SpliceOp::Copy { from: start + quads as u64, to: fulls, len: n as u64 });
        }
        if !full.is_empty() {
            ops.push(SpliceOp::Write { to: fulls + old_full as u64, data: full.iter().map(crate::faces::words).collect() });
        }
    }
    ops
}

/// Un morceau d'un maillage recompose : (debut dans le nouveau, vient de l'ancien ?, debut dans sa source, carres),
/// en carres.
type Seg = (u32, bool, u32, u32);

/// Comment recomposer un maillage dont on remplace les tranches `mask` par celles de `p` : ses nouvelles marques,
/// et les morceaux de ses sommets opaques (listes a la suite) et translucides.
fn splice_plan(old: &[[u32; GROUPS]; SECTIONS + 1], p: &Packed, mask: u32) -> ([[u32; GROUPS]; SECTIONS + 1], [Vec<Seg>; 2]) {
    // Les nouvelles marques : chaque tranche garde son compte, sauf celles qu'on remplace.
    let mut marks = [[0u32; GROUPS]; SECTIONS + 1];
    for k in 0..4 {
        let mut acc = 0;
        for g in LIST_GROUPS[k]..LIST_GROUPS[k + 1] {
            for s in 0..SECTIONS {
                marks[s][g] = acc;
                acc += if mask >> s & 1 == 1 { p.marks[s + 1][g] - p.marks[s][g] } else { old[s + 1][g] - old[s][g] };
            }
            marks[SECTIONS][g] = acc;
        }
    }
    let base = |m: &[[u32; GROUPS]; SECTIONS + 1]| {
        let n = list_totals(m);
        [0, n[0], n[0] + n[1]]
    };
    let (ob, nb, pb) = (base(old), base(&marks), base(&p.marks));
    let mut segs: [Vec<Seg>; 2] = [Vec::new(), Vec::new()];
    for g in 0..GROUPS {
        let k = GROUP_LIST[g];
        let (list, o0, n0, p0) = if k < 3 { (0, ob[k], nb[k], pb[k]) } else { (1, 0, 0, 0) };
        for s in 0..SECTIONS {
            let from_old = mask >> s & 1 == 0;
            let (src, len) = if from_old { (o0 + old[s][g], old[s + 1][g] - old[s][g]) } else { (p0 + p.marks[s][g], p.marks[s + 1][g] - p.marks[s][g]) };
            if len == 0 {
                continue;
            }
            let dst = n0 + marks[s][g];
            match segs[list].last_mut() {
                Some(l) if l.1 == from_old && l.0 + l.3 == dst && l.2 + l.3 == src => l.3 += len,
                _ => segs[list].push((dst, from_old, src, len)),
            }
        }
    }
    (marks, segs)
}

/// Le nombre de carres de chaque liste (pleins, decoupes, deux cotes, translucides) d'apres les marques.
fn list_totals(m: &[[u32; GROUPS]; SECTIONS + 1]) -> [u32; 4] {
    std::array::from_fn(|k| m[SECTIONS][LIST_GROUPS[k + 1] - 1])
}

/// Les indices des carres : 0 1 2, 0 2 3, puis 4 5 6, 4 6 7... les memes pour tous les chunks.
fn quad_indices(quads: u32) -> Vec<u32> {
    (0..quads).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k)).collect()
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct V2 {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    pub view_proj: [[f32; 4]; 4],
    pub cam: [f32; 4],
    pub fog: [f32; 4],
    pub params: [f32; 4],
    pub sun: [f32; 4],
    /// G21 : le filtrage (0 aucun, 1 RGSS, 2 anisotrope), l'anisotropie (2, 4 ou 8 prises), le dernier niveau de
    /// mipmap (0 a 4), les feuilles decoupees (1) ou pleines (0).
    pub opts: [f32; 4],
    /// Textures : les aplats de lumiere (0 a 1), les ombres des coins (0 a 1), le relief des blocs (0 a 1), la carte de
    /// relief presente (1) ou non (0, le relief se lit alors dans la clarte des textures).
    pub look: [f32; 4],
    /// La direction d'ou vient la lumiere du ciel (le soleil, ou la lune la nuit), et sa force (0 a 1) pour les ombres
    /// portees, les reflets et le relief.
    pub light: [f32; 4],
    /// Le relief (0 simple, 1 profond, 2 profond avec ses ombres), les aretes adoucies (0 a 1), la force des ombres
    /// portees du soleil (0 sans), l'eau (0 simple, 1 vagues et reflets, 2 et sa profondeur).
    pub fx: [f32; 4],
    /// La couleur du ciel au zenith (les reflets de l'eau), et la taille de la carte des ombres en pixels.
    pub zenith: [f32; 4],
    /// La vue du soleil : de la scene a la carte des ombres.
    pub shadow_vp: [[f32; 4]; 4],
    /// Les tuiles animees : l'eau, la lave, les braises et le feu (leur numero dans l'atlas, -1 sans).
    pub anim: [f32; 4],
    /// Le feu et l'onibi image par image : la premiere image du feu, la tuile de l'onibi, sa premiere image, et le
    /// nombre d'images (une boucle par seconde).
    pub anim2: [f32; 4],
    /// Le ciel garde (n° 41 de l'audit) : cosinus et sinus de l'angle du soleil, la nuit (0 a 1, les etoiles), la
    /// pluie (0 a 1 : le soleil et la lune voiles, les gouttes).
    pub sky: [f32; 4],
    /// La couleur du ciel a l'horizon (le bas de la voute).
    pub horizon: [f32; 4],
    /// La droite et le haut de la camera : les nuages tournes vers elle sont deployes par le shader (n° 42).
    pub right: [f32; 4],
    pub up: [f32; 4],
    /// Les lampes-tempete portees les plus proches : leur place, leur force (0 a 1 ; 0 : aucune).
    pub lampes: [[f32; 4]; 4],
    /// La planete ronde : 1 sur la boule, le cote d'une face, d'une face a la suivante (`shared::planete::mini`).
    pub planete: [f32; 4],
    /// La direction du soleil dans l'espace, sur la planete.
    pub plan_sun: [f32; 4],
    /// Le repere du joueur sur la boule : l'est, le haut, le nord (la voute du ciel y est tournee).
    pub plan_x: [f32; 4],
    pub plan_y: [f32; 4],
    pub plan_z: [f32; 4],
    /// Sur la Terre : vers la lune, dans le repere des etoiles, que la voute tourne.
    pub plan_lune: [f32; 4],
    /// La couleur d'une eau sans fond, et le vent (m/s), qui la ride.
    pub eau: [f32; 4],
    /// Vers ou il souffle, dans le monde plat ; 1 si la voute du ciel de la Terre se lit (`Horizon::voute`).
    pub vent: [f32; 4],
    /// Du monde plat au repere du joueur : les images des trois axes ; w du deuxieme : de combien l'horizon baisse.
    pub vers: [[f32; 4]; 3],
    /// Ce que renvoie un ciel couvert, et sa part.
    pub gris: [f32; 4],
    /// Ce qu'un metre de l'eau ou l'on est retient de chaque couleur ; et la hauteur de l'image, en pixels.
    pub boit: [f32; 4],
}

/// La couleur d'une eau claire sans fond, sous la lumiere de midi : elle ne rend que 1 % du rouge, 3 % du vert et 5 % du bleu.
pub const EAU: [f32; 3] = [0.12, 0.215, 0.26];

/// `light.w` d'une bouffee de fumee ou de vapeur : sa texture est calculee (`bouffee`), sa teinte porte un hasard.
pub const BOUFFEE: u8 = 47;

/// Un shader du jeu. Le materiel de l'atelier : `EPICUBE_SHADERS` les relit d'un dossier, pour les regler sans rien recompiler.
pub fn shader(nom: &str, dedans: &'static str) -> std::borrow::Cow<'static, str> {
    let d = std::env::var("EPICUBE_SHADERS").ok();
    d.and_then(|d| std::fs::read_to_string(format!("{d}/{nom}")).ok()).map_or(dedans.into(), |s| s.into())
}

impl Default for Uniforms {
    fn default() -> Uniforms {
        Uniforms {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            cam: [0.0; 4],
            fog: [0.0; 4],
            params: [0.0; 4],
            sun: [1.0; 4],
            opts: [0.0; 4],
            look: [0.0; 4],
            light: [0.0, 1.0, 0.0, 0.0],
            fx: [0.0; 4],
            zenith: [0.0; 4],
            shadow_vp: Mat4::IDENTITY.to_cols_array_2d(),
            anim: [shared::blocks::t::WATER as f32, shared::blocks::t::LAVA as f32, shared::blocks::t::EMBER as f32, shared::blocks::t::FIRE as f32],
            anim2: [crate::pixels::fx::FIRE0 as f32, shared::blocks::t::ONIBI as f32, crate::pixels::fx::ONIBI0 as f32, crate::pixels::fx::FRAMES as f32],
            sky: [1.0, 0.0, 0.0, 0.0],
            horizon: [0.0; 4],
            right: [1.0, 0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0, 0.0],
            lampes: [[0.0; 4]; 4],
            planete: [0.0; 4],
            plan_sun: [0.0, 1.0, 0.0, 0.0],
            plan_x: [1.0, 0.0, 0.0, 0.0],
            plan_y: [0.0, 1.0, 0.0, 0.0],
            plan_z: [0.0, 0.0, 1.0, 0.0],
            plan_lune: [0.0, -1.0, 0.0, 0.0],
            eau: [EAU[0], EAU[1], EAU[2], 3.0],
            vent: [0.8, 0.6, 0.0, 0.0],
            vers: [[0.0; 4]; 3],
            gris: [0.0; 4],
            boit: [0.42, 0.11, 0.10, 0.0],
        }
    }
}

/// Les effets de la passe finale (Parametres > Textures, Video) : halo des lumieres, rayons du soleil, nuages en
/// volume, ambiance des contrees.
#[derive(Clone, Copy)]
pub struct PostFx {
    /// Le soleil a l'ecran (0 a 1, de haut a gauche), la force des rayons (0 sans), celle du halo (0 sans).
    pub sun_uv: [f32; 2],
    pub rays: f32,
    pub bloom: f32,
    /// L'ambiance de la contree : une teinte (1 = rien), la saturation et le contraste (1 = rien).
    pub grade: [f32; 3],
    pub saturation: f32,
    pub contrast: f32,
    /// Les nuages en volume : leur couverture (0 sans nuages en volume), leur altitude, l'heure (s).
    pub clouds: f32,
    pub cloud_y: f32,
    pub time: f32,
    /// La camera : sa position, ses axes (droite, haut, devant), le rapport largeur / hauteur.
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub fwd: [f32; 3],
    pub aspect: f32,
    /// La direction du soleil, la lumiere du jour (0 a 1), la pluie (0 a 1), la teinte du soleil, et le ciel.
    pub sun_dir: [f32; 3],
    pub daylight: f32,
    pub rain: f32,
    pub sun_tint: [f32; 3],
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
}

impl Default for PostFx {
    fn default() -> PostFx {
        PostFx {
            sun_uv: [0.5; 2],
            rays: 0.0,
            bloom: 0.0,
            grade: [1.0; 3],
            saturation: 1.0,
            contrast: 1.0,
            clouds: 0.0,
            cloud_y: 250.0,
            time: 0.0,
            eye: [0.0; 3],
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fwd: [0.0, 0.0, -1.0],
            aspect: 1.0,
            sun_dir: [0.0, 1.0, 0.0],
            daylight: 1.0,
            rain: 0.0,
            sun_tint: [1.0; 3],
            zenith: [0.3, 0.5, 0.9],
            horizon: [0.7, 0.8, 1.0],
        }
    }
}

/// Reglages de la passe finale.
#[derive(Clone, Copy)]
pub struct Post {
    /// Tangente du demi-champ de vision vertical.
    pub tan_half: f32,
    /// Force des contours a l'encre (0 = aucun).
    pub ink: f32,
    /// G12 : l'effet d'ecran de `/filtre` (0 aucun).
    pub filter: f32,
    /// G21 : le flou du fond des menus ouverts en partie (0 a 10, menuBackgroundBlurriness).
    pub blur: f32,
    pub fx: PostFx,
    /// n° 71 : l'anticrenelage FXAA.
    pub fxaa: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct PostU {
    a: [f32; 4],
    b: [f32; 4],
    /// x, y = pixels de la scene par pixel d'ecran.
    c: [f32; 4],
    /// Le soleil a l'ecran (x, y), la force des rayons, celle du halo.
    d: [f32; 4],
    /// L'ambiance : la teinte, la saturation ; puis le contraste, les nuages en volume, leur altitude, l'heure.
    e: [f32; 4],
    f: [f32; 4],
    /// La camera : position (et la pluie), droite (et la lumiere du jour), haut (et le rapport), devant.
    g: [f32; 4],
    h: [f32; 4],
    i: [f32; 4],
    j: [f32; 4],
    /// Le soleil (direction), sa teinte, le zenith, l'horizon.
    k: [f32; 4],
    l: [f32; 4],
    m: [f32; 4],
    n: [f32; 4],
}

pub const NEAR: f32 = 0.08;
/// Jusqu'ou portent les ombres du soleil autour de la camera (en blocs).
pub const SHADOW_REACH: f32 = 72.0;
/// Le plan le plus lointain : assez loin pour le terrain lointain jusqu'au bout du monde (n° 47 : 4 194 304 chunks,
/// 67 millions de blocs) ; la profondeur inversee, en nombres a virgule, garde la precision.
pub const FAR: f32 = 1.0e8;

/// Le pied d'une chute, d'ou montent ses embruns.
pub type Pied = ([f32; 3], f32, [f32; 2]);

#[derive(Default)]
pub struct MeshData {
    pub ov: Vec<Vtx>,
    /// Faces des blocs pleins et opaques, sans trou : dessinees sans `discard`.
    pub oi: Vec<u32>,
    /// Faces a une seule face visible des autres blocs (feuilles, dalles, vitres...) : decoupees par la texture.
    pub oc: Vec<u32>,
    /// Faces opaques visibles des deux cotes (plantes en croix, rails, fils) : memes sommets que `oi`.
    pub oi2: Vec<u32>,
    pub tv: Vec<Vtx>,
    pub ti: Vec<u32>,
    /// Lumiere de chaque bloc du chunk : ciel dans les 4 bits hauts, blocs dans les 4 bas (n° 82 : par tranche).
    pub light: crate::lumiere::Light,
    /// Debut de chaque tranche de 16 couches dans `oi`, `oc`, `oi2` et `ti` (et leur fin, en dernier).
    pub marks: [[u32; 4]; SECTIONS + 1],
    /// Les faces de chaque tranche reliees par ce qu'on voit a travers (voir `mesh::section_links`).
    pub links: [u64; SECTIONS],
    /// Le meme maillage pret pour la carte, fait par le fil de maillage (sinon a l'envoi).
    pub packed: Option<Packed>,
    /// Ou s'abattent les grandes chutes du chunk, de combien de metres, et de quel cote est l'air ; None : on n'a pas regarde.
    pub pieds: Option<Vec<Pied>>,
}

/// Tranches de 16 couches d'un chunk.
pub const SECTIONS: usize = shared::chunk::H / 16;

/// La place d'un maillage dans le grand tampon du terrain (`terrain::Arena`), et le coin de son chunk (`origin`).
struct GpuMesh {
    v: crate::terrain::Lease,
    /// Les translucides : leurs indices a eux dans `Gfx::trans_ib`, reranges quand la camera bouge (n° 26).
    ib: Option<crate::terrain::Lease>,
    /// Sa place dans `Gfx::origins` : le coin du chunk et le debut de ses sommets entiers (n° 2).
    origin: u32,
    /// Le sommet de son premier carre (n° 2 : 4 x sa place, un enregistrement par carre).
    base: i32,
    /// Ses carres, et les sommets des carres gardes entiers, apres eux (n° 2).
    quads: u32,
    nfull: u32,
    /// Carres des blocs pleins, puis des faces decoupees, puis de celles qui se voient des deux cotes.
    n: u32,
    nc: u32,
    n2: u32,
}

impl GpuMesh {
    /// L'appel qui dessine les carres `r` (comptes depuis le premier du maillage).
    fn cmd(&self, r: std::ops::Range<u32>) -> wgpu::util::DrawIndexedIndirectArgs {
        let first = self.ib.map_or(0, |ib| ib.start as u32);
        wgpu::util::DrawIndexedIndirectArgs { index_count: (r.end - r.start) * 6, instance_count: 1, first_index: first + r.start * 6, base_vertex: self.base, first_instance: self.origin }
    }
}

/// Les appels de dessin du terrain d'une image, ranges par sorte (voir `Gfx::render`) : chaque sorte se dessine
/// en un seul appel quand la carte sait en enchainer plusieurs (`multi_draw_indexed_indirect`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    ShadowFull,
    ShadowCut,
    Full,
    Cut,
    TwoSided,
    Trans,
}

const KINDS: usize = 6;

pub struct ChunkMesh {
    opaque: Option<GpuMesh>,
    trans: Option<GpuMesh>,
    /// Hauteurs entre lesquelles le maillage tient : elles bornent la boite testee contre le champ de vision.
    lo: f32,
    hi: f32,
    /// G21 : quand le chunk est apparu (secondes depuis le lancement du rendu), pour son fondu.
    born: f32,
    /// Debut des tranches, en carres (voir `Packed::marks`).
    marks: [[u32; GROUPS]; SECTIONS + 1],
    /// Recompose par tranches depuis son dernier envoi entier (n° 2 : les sommets entiers des tranches remplacees
    /// restent, jusqu'au prochain).
    splices: u32,
    /// Les faces de chaque tranche reliees par ce qu'on voit a travers (voir `MeshData::links`).
    links: [u64; SECTIONS],
    /// Le centre de chaque carre translucide (voir `Packed::tc`), et la case de la camera quand ils ont ete ranges.
    /// n° 27 : un chunk plat (`flat`), jamais range, n'en garde qu'un, qui dit son plan.
    centers: Vec<[f32; 3]>,
    sorted: Option<[i32; 3]>,
    /// Voir `Packed::flat`.
    flat: bool,
}

/// Les six directions des faces d'une tranche (voir `mesh::section_links`).
const DIRS6: [(i32, i32, i32); 6] = [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)];

/// Les tranches qu'on peut voir depuis la tranche de la camera, de proche en proche a travers ce qui laisse
/// passer la vue (l'algorithme des grottes de Tommaso Checchi) : on entre dans une tranche par une face, on n'en
/// ressort que par une face reliee a celle-ci, et toujours en s'eloignant de la camera. Les grottes fermees,
/// sous les pieds du joueur, ne sont pas dessinees. Par chunk, un bit par tranche.
///
/// n° 13 de l'audit Horizon : sur des tableaux denses (une case par chunk), et, quand seuls des maillages sont
/// arrives, sur un fil a part (`CaveWorker`) : l'image garde la recherche d'avant en attendant.
fn caves(g: &CaveGrid, cam: Vec3, start: (i32, i32, i32)) -> Cave {
    let mut seen = vec![0u32; g.links.len()];
    let mut queue = std::collections::VecDeque::with_capacity(4096);
    if let Some(i0) = g.idx(start.0, start.2) {
        seen[i0] = 1 << start.1;
        queue.push_back((start.0, start.1, start.2, 6usize));
    }
    while let Some((cx, sy, cz, from)) = queue.pop_front() {
        let Some(i) = g.idx(cx, cz).filter(|&i| g.has[i]) else { continue };
        let links = g.links[i][sy as usize];
        for (f, d) in DIRS6.iter().enumerate() {
            if from < 6 && links >> (from * 6 + f) & 1 == 0 {
                continue;
            }
            let n = (cx + d.0, sy + d.1, cz + d.2);
            if n.1 < 0 || n.1 >= SECTIONS as i32 {
                continue;
            }
            // Toujours en s'eloignant de la camera.
            let center = Vec3::new(n.0 as f32 * 16.0 + 8.0, n.1 as f32 * 16.0 + 8.0, n.2 as f32 * 16.0 + 8.0);
            if Vec3::new(d.0 as f32, d.1 as f32, d.2 as f32).dot(center - cam) <= 0.0 {
                continue;
            }
            let Some(j) = g.idx(n.0, n.2).filter(|&j| g.has[j]) else { continue };
            if seen[j] >> n.1 & 1 == 0 {
                seen[j] |= 1 << n.1;
                // On entre dans la voisine par la face opposee.
                queue.push_back((n.0, n.1, n.2, f ^ 1));
            }
        }
    }
    Cave { x0: g.x0, z0: g.z0, w: g.w, h: g.h, has: g.has.clone(), seen }
}

/// Les liens des tranches de tous les chunks, dans un tableau dense (voir `caves`).
struct CaveGrid {
    x0: i32,
    z0: i32,
    w: i32,
    h: i32,
    links: Vec<[u64; SECTIONS]>,
    has: Vec<bool>,
}

impl CaveGrid {
    fn of(meshes: &HashMap<(i32, i32), ChunkMesh>) -> CaveGrid {
        let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
        for &(cx, cz) in meshes.keys() {
            (lo, hi) = ((lo.0.min(cx), lo.1.min(cz)), (hi.0.max(cx), hi.1.max(cz)));
        }
        let (w, h) = if meshes.is_empty() { (0, 0) } else { (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1) };
        let mut g = CaveGrid { x0: lo.0, z0: lo.1, w, h, links: vec![[0; SECTIONS]; (w * h) as usize], has: vec![false; (w * h) as usize] };
        for (&(cx, cz), m) in meshes {
            let i = ((cz - g.z0) * w + cx - g.x0) as usize;
            (g.links[i], g.has[i]) = (m.links, true);
        }
        g
    }

    fn idx(&self, cx: i32, cz: i32) -> Option<usize> {
        let (x, z) = (cx - self.x0, cz - self.z0);
        (x >= 0 && z >= 0 && x < self.w && z < self.h).then(|| (z * self.w + x) as usize)
    }
}

/// Ce que la recherche des grottes a trouve : par chunk, un bit par tranche visible.
struct Cave {
    x0: i32,
    z0: i32,
    w: i32,
    h: i32,
    has: Vec<bool>,
    seen: Vec<u32>,
}

impl Cave {
    /// Les tranches visibles du chunk ; un chunk arrive apres la recherche : toutes, en attendant la suivante.
    fn get(&self, cx: i32, cz: i32) -> u32 {
        let (x, z) = (cx - self.x0, cz - self.z0);
        if x < 0 || z < 0 || x >= self.w || z >= self.h {
            return u32::MAX;
        }
        let i = (z * self.w + x) as usize;
        if self.has[i] { self.seen[i] } else { u32::MAX }
    }
}

/// Le fil de la recherche des grottes : une demande a la fois, la reponse reprise a l'image ou elle arrive.
struct CaveWorker {
    tx: std::sync::mpsc::Sender<(CaveGrid, Vec3, (i32, i32, i32), u64, usize)>,
    rx: std::sync::mpsc::Receiver<((i32, i32, i32), u64, usize, Cave)>,
    busy: bool,
}

impl CaveWorker {
    fn new() -> Option<CaveWorker> {
        let (tx, jobs) = std::sync::mpsc::channel::<(CaveGrid, Vec3, (i32, i32, i32), u64, usize)>();
        let (done, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("grottes".into())
            .spawn(move || {
                while let Ok((g, cam, start, uploads, n)) = jobs.recv() {
                    if done.send((start, uploads, n, caves(&g, cam, start))).is_err() {
                        return;
                    }
                }
            })
            .ok()?;
        Some(CaveWorker { tx, rx, busy: false })
    }
}

/// Les suites d'indices a dessiner dans la liste `col` (0 : blocs pleins, 1 : decoupes, 2 : vues des deux cotes,
/// 3 : transparentes) : les tranches de `mask`, les voisines fusionnees en un seul appel.
fn runs(marks: &[[u32; GROUPS]; SECTIONS + 1], col: usize, mask: u32) -> impl Iterator<Item = std::ops::Range<u32>> + '_ {
    runs_span(marks, col, mask).map(|(r, _, _)| r)
}

/// Comme `runs`, avec les tranches que couvre chaque suite (de la premiere a celle d'apres la derniere).
fn runs_span(marks: &[[u32; GROUPS]; SECTIONS + 1], col: usize, mask: u32) -> impl Iterator<Item = (std::ops::Range<u32>, usize, usize)> + '_ {
    let mut s = 0;
    std::iter::from_fn(move || {
        while s < SECTIONS && (mask >> s & 1 == 0 || marks[s][col] == marks[s + 1][col]) {
            s += 1;
        }
        if s >= SECTIONS {
            return None;
        }
        let (start, s0) = (marks[s][col], s);
        while s < SECTIONS && (mask >> s & 1 == 1 || marks[s][col] == marks[s + 1][col]) {
            s += 1;
        }
        Some((start..marks[s][col], s0, s))
    })
}

/// G21 : la grille des fondus, un octet par chunk, repliee sur 128 × 128 chunks.
const FADE_GRID: u32 = 512;

/// n° 17 : l'occlusion par la carte graphique (voir `occlusion.wgsl`) : la pyramide de profondeur faite apres le
/// terrain de chaque image, et le calcul qui retire, a l'image suivante, les appels du terrain caches derriere.
struct Occlusion {
    first: wgpu::ComputePipeline,
    down: wgpu::ComputePipeline,
    cull: wgpu::ComputePipeline,
    first_layout: wgpu::BindGroupLayout,
    down_layout: wgpu::BindGroupLayout,
    cull_layout: wgpu::BindGroupLayout,
    ubuf: wgpu::Buffer,
    boxes: Dyn,
    pyramid: Option<Pyramid>,
    /// La camera de l'image ou la pyramide a ete faite, et la place de l'oeil.
    prev: Option<(Mat4, Vec3)>,
    /// Allumee pour cette image (voir `render`).
    wanted: bool,
    /// Assez de chunks visibles pour qu'elle puisse servir.
    eligible: bool,
    /// n° 19 : l'essai qui decide si elle fait gagner.
    tune: Tune,
}

/// n° 19 de l'audit Horizon : l'occlusion essayee, gardee seulement si elle fait gagner. Quand il y a assez de chunks
/// visibles pour qu'elle puisse servir : 90 images avec, 90 sans (les 10 premieres de chaque ne comptent pas, le
/// temps que la pyramide se refasse), et le temps de travail moyen d'une image decide ; l'essai est refait chaque
/// minute (la vue change).
#[derive(Default)]
struct Tune {
    /// L'essai en cours : allumee ou non, images vues, temps cumule (secondes).
    trial: Option<(bool, u32, f32)>,
    /// La moyenne de l'essai allume, en attendant celle de l'essai eteint.
    on_avg: Option<f32>,
    /// Le verdict, et quand il a ete rendu.
    verdict: Option<(bool, std::time::Instant)>,
}

impl Tune {
    const SKIP: u32 = 10;
    const FRAMES: u32 = 90;
    const RETRY: std::time::Duration = std::time::Duration::from_secs(60);

    /// Allumee pour cette image ?
    fn want(&mut self) -> bool {
        if let Some((v, at)) = self.verdict {
            if at.elapsed() < Self::RETRY {
                return v;
            }
            self.verdict = None;
        }
        self.trial.get_or_insert((true, 0, 0.0)).0
    }

    /// Le temps de travail de l'image qui vient d'etre faite.
    fn note(&mut self, work: f32) {
        let Some((on, n, sum)) = self.trial.as_mut() else { return };
        *n += 1;
        if *n > Self::SKIP {
            *sum += work;
        }
        if *n < Self::SKIP + Self::FRAMES {
            return;
        }
        let avg = *sum / Self::FRAMES as f32;
        if *on {
            self.on_avg = Some(avg);
            self.trial = Some((false, 0, 0.0));
        } else {
            // Gardee si elle fait gagner au moins 3 % (le reste est du bruit).
            let keep = self.on_avg.take().is_some_and(|with| with < avg * 0.97);
            self.verdict = Some((keep, std::time::Instant::now()));
            self.trial = None;
        }
    }
}

/// La pyramide de profondeur, faite pour une texture de profondeur de la scene (son numero).
struct Pyramid {
    depth_id: wgpu::Id<wgpu::Texture>,
    /// La moitie de la scene, en pixels (le premier niveau, sans l'arrondi a une puissance de deux).
    half: (f32, f32),
    mips: u32,
    first_size: (u32, u32),
    first_bind: wgpu::BindGroup,
    down_binds: Vec<(wgpu::BindGroup, (u32, u32))>,
    all: wgpu::TextureView,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CullU {
    vp: [[f32; 4]; 4],
    k: [f32; 4],
    info: [u32; 4],
}

impl Occlusion {
    fn new(device: &wgpu::Device) -> Occlusion {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("occlusion"), source: wgpu::ShaderSource::Wgsl(include_str!("occlusion.wgsl").into()) });
        let c = wgpu::ShaderStages::COMPUTE;
        let storage = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: c,
            ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: wgpu::TextureFormat::R32Float, view_dimension: wgpu::TextureViewDimension::D2 },
            count: None,
        };
        let tex = |binding, sample_type| wgpu::BindGroupLayoutEntry { binding, visibility: c, ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None };
        let buf = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: c, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries });
        let first_layout = layout("pyramide : premier niveau", &[tex(0, wgpu::TextureSampleType::Depth), storage(1)]);
        let down_layout = layout("pyramide : niveaux", &[tex(2, wgpu::TextureSampleType::Float { filterable: false }), storage(3)]);
        let cull_layout = layout(
            "occlusion",
            &[
                buf(4, wgpu::BufferBindingType::Uniform),
                buf(5, wgpu::BufferBindingType::Storage { read_only: true }),
                buf(6, wgpu::BufferBindingType::Storage { read_only: false }),
                tex(7, wgpu::TextureSampleType::Float { filterable: false }),
            ],
        );
        let pipe = |layout: &wgpu::BindGroupLayout, entry: &str| {
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(entry), bind_group_layouts: &[layout], push_constant_ranges: &[] });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: Some(&pl), module: &module, entry_point: entry, compilation_options: Default::default(), cache: None })
        };
        Occlusion {
            first: pipe(&first_layout, "hiz_first"),
            down: pipe(&down_layout, "hiz_down"),
            cull: pipe(&cull_layout, "cull"),
            ubuf: device.create_buffer(&wgpu::BufferDescriptor { label: Some("occlusion"), size: std::mem::size_of::<CullU>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            boxes: Dyn::with_usage(device, 1 << 16, wgpu::BufferUsages::STORAGE),
            first_layout,
            down_layout,
            cull_layout,
            pyramid: None,
            prev: None,
            wanted: false,
            eligible: false,
            tune: Tune::default(),
        }
    }

    /// La pyramide pour cette profondeur de scene ; refaite (et la camera d'avant oubliee) si elle a change.
    fn fit(&mut self, device: &wgpu::Device, depth_tex: &wgpu::Texture, depth: &wgpu::TextureView) {
        if self.pyramid.as_ref().is_some_and(|p| p.depth_id == depth_tex.global_id()) {
            return;
        }
        self.prev = None;
        let (w, h) = (depth_tex.width(), depth_tex.height());
        // Un premier niveau en puissances de deux : chaque case d'un niveau couvre exactement deux sur deux du
        // precedent (le bord est recopie).
        let first_size = (w.div_ceil(2).max(1).next_power_of_two(), h.div_ceil(2).max(1).next_power_of_two());
        let mips = 32 - first_size.0.max(first_size.1).leading_zeros();
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("pyramide de profondeur"),
            size: wgpu::Extent3d { width: first_size.0, height: first_size.1, depth_or_array_layers: 1 },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let level = |m: u32| tex.create_view(&wgpu::TextureViewDescriptor { base_mip_level: m, mip_level_count: Some(1), ..Default::default() });
        let group = |layout: &wgpu::BindGroupLayout, entries: &[wgpu::BindGroupEntry]| device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("pyramide"), layout, entries });
        let l0 = level(0);
        let first_bind = group(&self.first_layout, &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(depth) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&l0) }]);
        let down_binds = (1..mips)
            .map(|m| {
                let (a, b) = (level(m - 1), level(m));
                let bind = group(&self.down_layout, &[wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&a) }, wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&b) }]);
                (bind, ((first_size.0 >> m).max(1), (first_size.1 >> m).max(1)))
            })
            .collect();
        let all = tex.create_view(&Default::default());
        self.pyramid = Some(Pyramid { depth_id: depth_tex.global_id(), half: (w as f32 / 2.0, h as f32 / 2.0), mips, first_size, first_bind, down_binds, all });
    }

    /// La pyramide, de la profondeur deja dessinee.
    fn build(&self, enc: &mut wgpu::CommandEncoder) {
        let Some(p) = &self.pyramid else { return };
        let mut cp = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("pyramide de profondeur"), timestamp_writes: None });
        cp.set_pipeline(&self.first);
        cp.set_bind_group(0, &p.first_bind, &[]);
        cp.dispatch_workgroups(p.first_size.0.div_ceil(8), p.first_size.1.div_ceil(8), 1);
        cp.set_pipeline(&self.down);
        for (bind, (w, h)) in &p.down_binds {
            cp.set_bind_group(0, bind, &[]);
            cp.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
    }
}

/// Le temps que la carte graphique passe sur chaque image (mode mesure, `EPICUBE_BENCH`) : deux horodatages,
/// au debut et a la fin de ses commandes, lus deux images plus tard pour ne jamais l'attendre.
/// Les etapes que le chrono de la carte separe (mode mesure) : un horodatage avant la premiere, et apres chacune.
pub const GPU_STEPS: [&str; 8] = ["ombres", "terrain proche", "pyramide", "lointain", "creatures, ciel, eau", "eau (2e passe)", "effets", "ecran et interface"];
const STAMPS: u32 = GPU_STEPS.len() as u32 + 1;

struct GpuTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    reads: Vec<(wgpu::Buffer, Arc<std::sync::atomic::AtomicU8>)>,
    frame: usize,
    /// Nanosecondes par tic de l'horloge de la carte.
    period: f32,
    /// Le temps cumule de chaque etape (`GPU_STEPS`), en millisecondes, et le nombre d'images mesurees.
    pub parts: ([f64; GPU_STEPS.len()], u32),
}

const READ_FREE: u8 = 0;
const READ_WAIT: u8 = 1;
const READ_DONE: u8 = 2;

impl Gfx {
    /// Le temps moyen de chaque etape de la carte (`GPU_STEPS`) depuis le dernier releve, en millisecondes ; le
    /// releve repart de zero.
    pub fn gpu_steps(&mut self) -> Vec<(&'static str, f64)> {
        let Some(t) = self.timer.as_mut() else { return Vec::new() };
        let (sum, n) = std::mem::replace(&mut t.parts, ([0.0; GPU_STEPS.len()], 0));
        if n == 0 {
            return Vec::new();
        }
        GPU_STEPS.iter().zip(sum).map(|(name, v)| (*name, v / n as f64)).collect()
    }
}

impl GpuTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTimer {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("chrono"), ty: wgpu::QueryType::Timestamp, count: STAMPS });
        let size = 8 * STAMPS as u64;
        let resolve = device.create_buffer(&wgpu::BufferDescriptor { label: Some("chrono"), size, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let reads = (0..4)
            .map(|_| (device.create_buffer(&wgpu::BufferDescriptor { label: Some("chrono"), size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), Arc::new(std::sync::atomic::AtomicU8::new(READ_FREE))))
            .collect();
        GpuTimer { set, resolve, reads, frame: 0, period: queue.get_timestamp_period(), parts: ([0.0; GPU_STEPS.len()], 0) }
    }

    /// Les mesures arrivees (millisecondes).
    fn collect(&mut self, device: &wgpu::Device, out: &mut Vec<f32>) {
        device.poll(wgpu::Maintain::Poll);
        for (b, st) in &self.reads {
            if st.load(std::sync::atomic::Ordering::Acquire) == READ_DONE {
                {
                    let d = b.slice(..).get_mapped_range();
                    let t: &[u64] = bytemuck::cast_slice(&d);
                    let last = STAMPS as usize - 1;
                    if t[last] > t[0] && t.windows(2).all(|w| w[1] >= w[0]) {
                        out.push((t[last] - t[0]) as f32 * self.period / 1e6);
                        for (i, w) in t.windows(2).enumerate() {
                            self.parts.0[i] += (w[1] - w[0]) as f64 * self.period as f64 / 1e6;
                        }
                        self.parts.1 += 1;
                    }
                }
                b.unmap();
                st.store(READ_FREE, std::sync::atomic::Ordering::Release);
            }
        }
    }

    /// Le tampon de lecture de cette image, s'il est libre.
    fn slot(&mut self) -> Option<usize> {
        self.frame += 1;
        let k = self.frame % self.reads.len();
        (self.reads[k].1.load(std::sync::atomic::Ordering::Acquire) == READ_FREE).then_some(k)
    }
}

/// Tampon de sommets garde d'une image a l'autre ; il ne grandit que lorsqu'il le faut.
struct Dyn {
    buf: wgpu::Buffer,
    cap: u64,
    usage: wgpu::BufferUsages,
}

impl Dyn {
    fn new(device: &wgpu::Device, cap: u64) -> Dyn {
        Dyn::with_usage(device, cap, wgpu::BufferUsages::VERTEX)
    }

    fn with_usage(device: &wgpu::Device, cap: u64, usage: wgpu::BufferUsages) -> Dyn {
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("image"), size: cap, usage, mapped_at_creation: false });
        Dyn { buf, cap, usage }
    }

    /// Comme `fill`, par la ceinture de transfert de l'image (n° 29).
    fn fill_belt<T: bytemuck::Pod>(&mut self, device: &wgpu::Device, belt: &mut wgpu::util::StagingBelt, enc: &mut wgpu::CommandEncoder, data: &[T]) -> u32 {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        if bytes.is_empty() {
            return 0;
        }
        if bytes.len() as u64 > self.cap {
            *self = Dyn::with_usage(device, (bytes.len() as u64).next_power_of_two(), self.usage);
        }
        write_belt(device, belt, enc, &self.buf, bytes);
        data.len() as u32
    }

    /// Copie `data` dans le tampon et renvoie le nombre de sommets.
    fn fill<T: bytemuck::Pod>(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) -> u32 {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        if bytes.is_empty() {
            return 0;
        }
        if bytes.len() as u64 > self.cap {
            *self = Dyn::with_usage(device, (bytes.len() as u64).next_power_of_two(), self.usage);
        }
        queue.write_buffer(&self.buf, 0, bytes);
        data.len() as u32
    }
}

/// Les geometries gardees sur la carte d'une image a l'autre, envoyees seulement quand elles changent (n° 41 a 44
/// de l'audit) : le ciel, les nuages, la pluie et la neige. Leur mouvement (le ciel qui tourne, les nuages qui
/// derivent et font face a la camera, les gouttes qui tombent) est calcule par le shader.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kept {
    Sky,
    Clouds,
    Weather,
}

/// Les sommets animes par le shader : leur code dans `light[3]` (voir `shader.wgsl`).
pub const DOME_LOW: u8 = 40;
pub const DOME_HIGH: u8 = 41;
pub const STAR: u8 = 42;
pub const ORB: u8 = 43;
pub const CLOUD: u8 = 44;
pub const RAIN: u8 = 45;
pub const SNOW: u8 = 46;

/// Un morceau d'une geometrie gardee, avec sa boite : seuls ceux dans le champ sont dessines (les nuages en seize
/// secteurs, n° 43).
#[derive(Clone, Debug)]
pub struct Part {
    pub range: std::ops::Range<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
}

struct KeptBuf {
    buf: Dyn,
    ver: u64,
    n: u32,
    parts: Vec<Part>,
    /// Decalage en x des boites (la derive des nuages, que le shader applique aux sommets).
    shift: f32,
}

/// Ecrit `bytes` au debut de `buf` par la ceinture de transfert (la taille arrondie au multiple de 4 que demande la
/// copie).
fn write_belt(device: &wgpu::Device, belt: &mut wgpu::util::StagingBelt, enc: &mut wgpu::CommandEncoder, buf: &wgpu::Buffer, bytes: &[u8]) {
    let n = (bytes.len() as u64).div_ceil(wgpu::COPY_BUFFER_ALIGNMENT) * wgpu::COPY_BUFFER_ALIGNMENT;
    let Some(size) = wgpu::BufferSize::new(n) else { return };
    if n > buf.size() {
        return;
    }
    let mut view = belt.write_buffer(enc, buf, 0, size, device);
    view[..bytes.len()].copy_from_slice(bytes);
}

/// Les six plans (normale vers l'interieur, distance) de la pyramide de vue d'une matrice vue-projection.
fn frustum(m: &Mat4) -> [glam::Vec4; 6] {
    let (r0, r1, r2, r3) = (m.row(0), m.row(1), m.row(2), m.row(3));
    [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2]
}

/// Le champ de vision de la camera, pour ne pas construire ce qui est derriere elle (n° 56 et 66 de l'audit) :
/// creatures, entites de bloc, objets au sol, particules.
pub struct Sight {
    planes: [glam::Vec4; 6],
    /// Ajoute au rayon : ce qui est juste hors champ porte encore une ombre du soleil dans le champ.
    margin: f32,
}

impl Sight {
    pub fn new(view_proj: &Mat4, margin: f32) -> Sight {
        // Plans normalises : la distance d'un point au plan se compare alors a un rayon.
        let planes = frustum(view_proj).map(|p| p / p.truncate().length().max(1e-6));
        Sight { planes, margin }
    }

    /// Tout se voit (la planete : le monde plat y est courbe par le shader).
    pub fn tout() -> Sight {
        Sight { planes: [glam::Vec4::W; 6], margin: 0.0 }
    }

    /// La boule de centre `c` et de rayon `r` touche-t-elle le champ ?
    pub fn sees(&self, c: Vec3, r: f32) -> bool {
        let r = r + self.margin;
        self.planes.iter().all(|p| p.truncate().dot(c) + p.w >= -r)
    }
}

/// La boite [lo, hi] touche-t-elle la pyramide de vue ?
/// n° 27 : les centres a garder d'un maillage : tous, ou celui qui dit le plan d'un maillage plat (jamais range).
/// Ce qui flotte sur l'eau se dessine apres elle : le centre de ses carres est note tant plus haut, et ils se rangent un metre et demi plus
/// pres qu'ils ne sont.
const DESSUS: f32 = 4096.0;
fn loin_de(c: &[f32; 3], oeil: Vec3) -> f32 {
    if c[1] >= DESSUS { Vec3::new(c[0], c[1] - DESSUS, c[2]).distance(oeil) - 1.5 } else { Vec3::from(*c).distance(oeil) }
}

fn kept_centers(tc: &[[f32; 3]], flat: bool) -> Vec<[f32; 3]> {
    if flat {
        tc.first().copied().into_iter().collect()
    } else {
        tc.to_vec()
    }
}

fn in_frustum(planes: &[glam::Vec4; 6], lo: Vec3, hi: Vec3) -> bool {
    planes.iter().all(|p| {
        // Le coin de la boite le plus avance dans le sens du plan.
        let v = Vec3::new(if p.x >= 0.0 { hi.x } else { lo.x }, if p.y >= 0.0 { hi.y } else { lo.y }, if p.z >= 0.0 { hi.z } else { lo.z });
        p.x * v.x + p.y * v.y + p.z * v.z + p.w >= 0.0
    })
}

/// Cibles hors ecran, recreees a chaque changement de taille.
struct Targets {
    color_tex: wgpu::Texture,
    color: wgpu::TextureView,
    depth_tex: wgpu::Texture,
    depth: wgpu::TextureView,
    /// La profondeur des blocs opaques, copiee avant l'eau : elle y lit sa profondeur (ordinateur seulement).
    depth_copy: Option<wgpu::Texture>,
    /// Et leur image : l'eau la montre au travers, et la renvoie.
    color_copy: Option<wgpu::Texture>,
    /// Ce que les blocs translucides lisent de la scene deja dessinee (groupe 1 du shader).
    scene_bind: wgpu::BindGroup,
    post_bind: wgpu::BindGroup,
    /// Scene encree, quand elle est calculee plus petite que l'ecran, et de quoi l'agrandir.
    ink: Option<wgpu::TextureView>,
    blit_bind: wgpu::BindGroup,
    /// Les effets en quart de resolution (ordinateur seulement).
    fx: Option<FxTargets>,
    /// n° 72 : quand l'anticrenelage MSAA est choisi.
    ms: Option<MsTargets>,
}

/// Les images des effets, au quart de la scene : le halo (deux, pour le flou en deux temps), les rayons du soleil,
/// les nuages en volume ; et ce que lit chaque passe.
struct FxTargets {
    a: wgpu::TextureView,
    b: wgpu::TextureView,
    rays: wgpu::TextureView,
    clouds: wgpu::TextureView,
    bright: wgpu::BindGroup,
    rays_bind: wgpu::BindGroup,
    blur_h: wgpu::BindGroup,
    blur_v: wgpu::BindGroup,
    clouds_bind: wgpu::BindGroup,
    /// Les nuages calcules, a poser dans la scene (sans l'image de la scene, qu'on est en train de dessiner).
    sky_clouds: wgpu::BindGroup,
}

/// Ce que les cibles partagent d'une taille a l'autre.
struct TargetCtx {
    post_layout: wgpu::BindGroupLayout,
    scene_layout: wgpu::BindGroupLayout,
    pbuf: wgpu::Buffer,
    nearest: wgpu::Sampler,
    linear: wgpu::Sampler,
    /// Lisse, et qui fait le tour de l'horizon.
    tourne: wgpu::Sampler,
    /// Une image d'un pixel, pour les places vides des groupes.
    dummy: wgpu::TextureView,
    /// Un ordinateur avec une vraie carte : les effets lourds y sont permis.
    rich: bool,
    /// n° 72 : l'anticrenelage MSAA 4 x du terrain (reglage), et ce que lit la recopie de sa profondeur.
    msaa: bool,
    ms_layout: wgpu::BindGroupLayout,
}

/// n° 72 : le terrain (et le ciel) dessines a quatre echantillons par pixel, puis ramenes a un.
struct MsTargets {
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    /// La profondeur a quatre echantillons, lue par la recopie (`fs_ms_depth`).
    bind: wgpu::BindGroup,
}

/// n° 72 : les pipelines de la scene a quatre echantillons, et la recopie de la profondeur.
struct MsPipes {
    full: wgpu::RenderPipeline,
    solid: wgpu::RenderPipeline,
    two: wgpu::RenderPipeline,
    far: Option<wgpu::RenderPipeline>,
    far_water: Option<wgpu::RenderPipeline>,
    opaque: wgpu::RenderPipeline,
    boxes: wgpu::RenderPipeline,
    quad: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    sky_clouds: wgpu::RenderPipeline,
    trans_depth: wgpu::RenderPipeline,
    trans: wgpu::RenderPipeline,
    ttrans: wgpu::RenderPipeline,
    through: wgpu::RenderPipeline,
    glow: wgpu::RenderPipeline,
    depth: wgpu::RenderPipeline,
}

/// Le format des images des effets.
const FX_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Gfx {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    /// La file de la carte, partagee avec le fil d'envoi.
    queue: Arc<wgpu::Queue>,
    /// Le fil d'envoi (n° 34 et 35) : il termine l'encodage, envoie l'image a la carte et la presente, pendant que
    /// le fil principal prepare la suivante. `sync` attend qu'il ait fini avant tout nouvel ecrit dans la file.
    sender: Option<std::sync::mpsc::Sender<(wgpu::CommandEncoder, Option<wgpu::SurfaceTexture>)>>,
    sent: Option<std::sync::mpsc::Receiver<()>>,
    in_flight: bool,
    /// Le chrono de la carte a lire une fois l'image envoyee.
    timer_after: Option<usize>,
    /// La ceinture de transfert des envois de chaque image (n° 29) : ses tampons de passage resservent d'une
    /// image a l'autre au lieu d'etre crees a chaque `write_buffer`.
    belt: wgpu::util::StagingBelt,
    config: wgpu::SurfaceConfiguration,
    targets: Targets,
    pipe_opaque: wgpu::RenderPipeline,
    pipe_trans: wgpu::RenderPipeline,
    pipe_ui: wgpu::RenderPipeline,
    pipe_glow: wgpu::RenderPipeline,
    /// n° 58 : les boites des creatures, deployees par le shader ; et leur ombre.
    pipe_box: wgpu::RenderPipeline,
    pipe_shadow_box: wgpu::RenderPipeline,
    box_buf: Dyn,
    /// n° 67 : les particules, une instance chacune.
    pipe_quad: wgpu::RenderPipeline,
    pipe_shadow_quad: wgpu::RenderPipeline,
    quad_buf: Dyn,
    /// G23 : ce qui se voit a travers les murs, couleurs comprises (le texte `see_through` des kazari).
    pipe_through: wgpu::RenderPipeline,
    pipe_post: wgpu::RenderPipeline,
    /// Blocs pleins : les faces tournees vers l'arriere sont ecartees.
    pipe_solid: wgpu::RenderPipeline,
    /// Les blocs pleins et opaques, sans `discard` (`fs_solid`).
    pipe_full: wgpu::RenderPipeline,
    pipe_blit: wgpu::RenderPipeline,
    /// Ciel, nuages, pluie : gardes tant que leur version ne change pas (voir `Kept`).
    kept: [KeptBuf; 3],
    pipe_sky: wgpu::RenderPipeline,
    /// n° 72 : le terrain a quatre echantillons (ordinateur seulement).
    ms_pipes: Option<MsPipes>,
    ent_buf: Dyn,
    over_buf: Dyn,
    /// Ce qui cache l'eau sans se voir : le dessus du creux d'une coque.
    mask_buf: Dyn,
    glow_buf: Dyn,
    through_buf: Dyn,
    ui_buf: Dyn,
    /// Derniere image : (chunks dessines, triangles de terrain).
    pub drawn: (usize, u32),
    /// Part de la resolution de la fenetre a laquelle la scene est calculee (0,25 a 1).
    scale: f32,
    /// Part de la resolution de la fenetre utilisee par la surface d'affichage, et taille de la fenetre.
    res: f32,
    win: (u32, u32),
    bind: wgpu::BindGroup,
    /// G21 : la grille des fondus des chunks, sa duree (s ; 0 sans fondu), l'heure zero, et la transparence
    /// amelioree (particules et meteo dessinees avant les blocs translucides, en ecrivant la profondeur).
    fade_tex: wgpu::Texture,
    lettres_tex: wgpu::Texture,
    /// Un chunk s'estompait a l'image d'avant : la grille des fondus est encore a envoyer.
    fade_was: bool,
    pub fade_secs: f32,
    t0: web_time::Instant,
    pub improved: bool,
    /// Lot S6 du plan de la Terre : l'horizon, fait a la premiere visite.
    pub horizon: Option<Box<crate::horizon::Horizon>>,
    /// Les chunks qui le cachent, tels qu'ils sont dans `near_tex`.
    couverts: Vec<(i32, i32)>,
    pipe_trans_depth: wgpu::RenderPipeline,
    ctx: TargetCtx,
    /// Le groupe 1 de l'eau : la scene dessinee, son image, et le ciel entier (refait quand l'un d'eux change).
    eau_bind: Option<wgpu::BindGroup>,
    ubuf: wgpu::Buffer,
    /// Le groupe 0 du shader, et de quoi le refaire quand la carte des ombres change de taille.
    layout: wgpu::BindGroupLayout,
    views: SceneViews,
    /// La carte de relief (hauteur, brillance, lueur), comme l'atlas ; un pixel sur telephone et sur le web.
    relief_tex: wgpu::Texture,
    /// La carte des ombres du soleil, sa taille (0 : aucune), et de quoi la dessiner.
    shadow_tex: wgpu::Texture,
    /// Les ombres du terrain seul, gardees tant que le soleil, la place de la camera et le terrain ne changent pas
    /// (n° 68) ; recopiees dans `shadow_tex`, ou les creatures sont ajoutees a chaque image.
    shadow_static: wgpu::Texture,
    shadow_static_view: wgpu::TextureView,
    /// Ce dont dependaient les ombres du terrain gardees : la vue du soleil, les envois de maillages, le nombre de
    /// chunks, la taille de la carte.
    shadow_key: Option<([u32; 16], u64, usize, u32)>,
    /// Des creatures etaient dans la carte des ombres a l'image d'avant : elle est a refaire depuis le terrain.
    shadow_ents_was: bool,
    pub shadow_size: u32,
    shadow_bind: wgpu::BindGroup,
    shadow_layout: wgpu::BindGroupLayout,
    pipe_shadow: wgpu::RenderPipeline,
    pipe_shadow_cut: wgpu::RenderPipeline,
    /// Les passes des effets : les lumieres qui rayonnent, les rayons, le flou du halo, les nuages en volume.
    pipe_bright: wgpu::RenderPipeline,
    pipe_rays: wgpu::RenderPipeline,
    pipe_blur_h: wgpu::RenderPipeline,
    pipe_blur_v: wgpu::RenderPipeline,
    pipe_clouds: wgpu::RenderPipeline,
    /// Les nuages en volume poses sur le ciel, dans la scene : avant les blocs translucides, qui passent devant eux.
    pipe_sky_clouds: wgpu::RenderPipeline,
    /// Un ordinateur avec une vraie carte : relief profond, ombres, halo, rayons, nuages et eau profonde permis.
    pub rich: bool,
    pub meshes: HashMap<(i32, i32), ChunkMesh>,
    /// Les sommets de tout le terrain, chaque chunk a sa place (voir `terrain`).
    terrain_v: crate::terrain::Arena,
    /// n° 2 : les faces du terrain en enregistrements (voir `faces`), lus par les shaders dans `terrain_v` ; le groupe
    /// qui le leur donne, et le groupe vide des ombres.
    compact: bool,
    terrain_layout: Option<wgpu::BindGroupLayout>,
    terrain_bind: Option<wgpu::BindGroup>,
    terrain_empty: wgpu::BindGroup,
    /// Les indices des carres translucides de chaque chunk, ranges du plus loin au plus proche des qu'il est pres.
    trans_ib: crate::terrain::Arena,
    /// Le tampon de passage des tranches recopiees d'une place a l'autre (`upload_sections`).
    splice_tmp: Option<wgpu::Buffer>,
    /// Les indices des carres, les memes pour tous (`quad_indices`), et combien de carres ils couvrent.
    quad_ib: wgpu::Buffer,
    quad_cap: u32,
    /// Le coin de chaque chunk (x, z), lu par sommet du terrain d'apres le numero d'instance de l'appel.
    origins: wgpu::Buffer,
    origins_cap: u32,
    /// Les places libres dans `origins`.
    origins_free: Vec<u32>,
    /// n° 4 : le tampon de passage du compactage du terrain (`compact_terrain`), fait au premier besoin.
    compact_scratch: Option<wgpu::Buffer>,
    origins_next: u32,
    tpipe_two: wgpu::RenderPipeline,
    tpipe_trans: wgpu::RenderPipeline,
    tpipe_shadow_cut: wgpu::RenderPipeline,
    /// Les appels de dessin du terrain de l'image, lus par la carte (`multi_draw_indexed_indirect`).
    cmd_buf: Dyn,
    /// La carte enchaine plusieurs appels de dessin en un seul (Vulkan, DirectX 12, Metal).
    multi_draw: bool,
    /// n° 17 : l'occlusion par la carte graphique, quand elle sait calculer et enchainer les appels
    /// (`EPICUBE_OCCLUSION=non` la coupe).
    occ: Option<Occlusion>,
    /// Mode mesure : le temps de la carte pour chaque image.
    timer: Option<GpuTimer>,
    /// Les temps mesures par la carte (millisecondes), depuis le debut de la mesure.
    pub gpu_times: Vec<f32>,
    /// Ne pas dessiner les grottes invisibles (EPICUBE_GROTTES=0 le coupe, pour comparer).
    pub cave_culling: bool,
    /// n° 45 a 54 : le terrain lointain (voir `lointain`) : le choix des tuiles, leurs sommets dans la carte, les
    /// indices communs, et le coin de chaque tuile dessinee (un par appel, numero d'instance).
    pub far: crate::lointain::Far,
    far_tiles: HashMap<crate::lointain::Key, FarTile>,
    far_solid: Option<FarArena>,
    far_water: Option<FarArena>,
    /// La plus grande place des quads lointains (opaques ; l'eau en a le quart), et si elle a deja manque.
    far_max: u32,
    far_full: bool,
    far_ib: wgpu::Buffer,
    far_slots: Option<wgpu::Buffer>,
    far_slot_data: Vec<[i32; 4]>,
    far_slot_free: Vec<u32>,
    far_slots_sent: usize,
    far_u: Option<wgpu::Buffer>,
    near_tex: Option<wgpu::Texture>,
    /// Le groupe 2 du terrain lointain, pour ses quads opaques puis son eau (refait quand une place grandit).
    far_bind: Option<[wgpu::BindGroup; 2]>,
    far_layout: Option<wgpu::BindGroupLayout>,
    near_view: Option<wgpu::TextureView>,
    /// Les plages a dessiner cette image : opaques, eau.
    far_draw: (Vec<(u32, u32)>, Vec<(u32, u32)>),
    /// Leurs appels, lus par la carte d'un coup (`multi_draw_indexed_indirect`) : le tampon, combien d'opaques, en
    /// tout.
    far_cmd: Option<wgpu::Buffer>,
    far_cmds: Vec<u32>,
    /// Les tuiles a dessiner, rangees par place (voir `far_frame`), et ce qui les a faites ; les vues cette image.
    far_list: Vec<FarItem>,
    far_water_order: Vec<u32>,
    far_list_at: Option<(u64, u64, (u64, u64), [i32; 2], u64)>,
    far_seen: Vec<bool>,
    /// Change a chaque tuile envoyee ou retiree.
    far_gen: u64,
    /// n° 50 : les anciennes des tuiles reprises, entieres sous les nouvelles le temps qu'elles apparaissent.
    far_prev: Vec<(FarTile, std::time::Instant)>,
    /// Le terrain lointain se dessine (les chunks qui apparaissent s'y fondent en trame, n° 50).
    far_on: bool,
    /// Les chunks qui apparaissent (une empreinte, `render`).
    fading_sig: u64,
    /// n° 50 : les chunks dechargés qui s'effacent sur le terrain lointain, et depuis quand.
    leaving: HashMap<(i32, i32), (ChunkMesh, f32)>,
    far_cmd_n: (u32, u32),
    /// Les maillages retires depuis le lancement, et l'etat des vrais chunks lors du dernier trace de `near_tex`.
    mesh_drops: u64,
    near_at: (u64, u64),
    meshed_at: Option<((u64, u64, (i32, i32), i32), i32)>,
    pipe_far: Option<wgpu::RenderPipeline>,
    pipe_far_water: Option<wgpu::RenderPipeline>,
    /// Les maillages envoyes depuis le lancement : la recherche des grottes visibles se refait quand il en vient.
    uploads: u64,
    /// La derniere recherche des tranches visibles a travers les grottes : depuis quelle tranche, apres combien
    /// d'envois et pour combien de chunks, et ce qu'elle a trouve (voir `caves`).
    cave: Option<((i32, i32, i32), u64, usize, Cave)>,
    /// Le fil qui la refait quand des maillages arrivent (n° 13).
    cave_worker: Option<CaveWorker>,
    pub backend: String,
    /// Aucune carte graphique utilisable : Windows calcule l'image sur le processeur, tres lentement.
    pub software: bool,
    /// Une puce graphique integree au processeur (n° 53 : terrain lointain reduit).
    integrated: bool,
    /// De quoi refaire la surface d'affichage : sur un telephone, le systeme la retire quand l'application
    /// passe a l'arriere-plan et en donne une neuve a son retour.
    instance: wgpu::Instance,
    window: Arc<Window>,
    /// L'application est a l'arriere-plan : rien ne se dessine.
    pub asleep: bool,
    /// F2 : l'image a enregistrer apres la prochaine trame.
    pub capture: Option<std::path::PathBuf>,
    /// G109 : la vue panoramique en cours, dessinee hors ecran au carre puis reduite (grabPanoramixScreenshot).
    pano: Option<Pano>,
    /// Les captures enregistrees (ou ratees) : l'image est convertie et ecrite en PNG par un fil a part, pour ne pas
    /// arreter le jeu (une capture en 16K prend plusieurs secondes) ; voir `take_captured`.
    saver: mpsc::Sender<SaveJob>,
    saved_tx: mpsc::Sender<(std::path::PathBuf, bool)>,
    saved_rx: mpsc::Receiver<(std::path::PathBuf, bool)>,
    /// C18 : la page des images de la galerie des captures (`shashin`), creee a sa premiere image et rendue a la
    /// fermeture de la galerie ; et les sommets de l'interface qui la lisent (a la place de l'atlas), pour l'image a
    /// dessiner.
    photos: Option<(wgpu::Texture, wgpu::TextureView)>,
    pub ui_photos: Vec<std::ops::Range<u32>>,
    /// Les vues en trois dimensions de l'interface (`vues`), et les sommets qui lisent leur image.
    vues: Option<crate::vues::Vues>,
    pub demandes: Vec<crate::vues::Demande>,
    pub ui_vues: Vec<std::ops::Range<u32>>,
    /// Premiere erreur signalee par le moteur graphique depuis la derniere lecture.
    fault: Arc<Mutex<Option<String>>>,
    atlas_tex: wgpu::Texture,
    /// L'atlas de la carte est `atlas_k` fois plus grand que celui du jeu (2 pour les textures en 128).
    atlas_k: usize,
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Ce que le groupe 0 du shader montre, garde pour le refaire.
struct SceneViews {
    atlas: wgpu::TextureView,
    relief: wgpu::TextureView,
    fade: wgpu::TextureView,
    shadow: wgpu::TextureView,
    sampler: wgpu::Sampler,
    ui: wgpu::Sampler,
    linear: wgpu::Sampler,
    compare: wgpu::Sampler,
    lettres: wgpu::TextureView,
}

/// Les couches de la carte de relief : une par page de l'atlas (une de plus si elles sont six, pour WebGL).
const RELIEF_LAYERS: u32 = if crate::atlas::PAGES % 6 == 0 { crate::atlas::PAGES as u32 + 1 } else { crate::atlas::PAGES as u32 };

/// La carte de relief d'un pixel (telephone, web : le relief se lit dans la clarte des textures).
fn relief_texture(device: &wgpu::Device, rich: bool, couches: u32) -> wgpu::Texture {
    let side = if rich { AT as u32 } else { 1 };
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("relief"),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: if rich { couches.max(RELIEF_LAYERS) } else { 2 } },
        mip_level_count: if rich { MIPS } else { 1 },
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// L'atlas `k` fois plus grand que celui du jeu. Une couche par page : le jeu, puis le panorama et les skins, puis les
/// textures des pays et des mods (`pages`). Chaque couche a ses niveaux de detail : une page ne deborde jamais sur
/// l'autre.
fn atlas_texture(device: &wgpu::Device, k: usize, couches: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas"),
        size: wgpu::Extent3d { width: (k * AT) as u32, height: (k * AT) as u32, depth_or_array_layers: couches.max(ATLAS_LAYERS) },
        mip_level_count: mips_for(k),
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn vue_couches(tex: &wgpu::Texture) -> wgpu::TextureView {
    tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}

/// Le groupe de la passe des ombres : les uniformes et l'atlas.
fn shadow_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, ubuf: &wgpu::Buffer, v: &SceneViews) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ombres du soleil"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&v.atlas) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&v.sampler) },
        ],
    })
}

/// Envoie la carte de relief (les pages empilees ; celle des mods a part).
fn write_relief(queue: &wgpu::Queue, tex: &wgpu::Texture, relief: &[u8]) {
    for page in (0..crate::atlas::PAGES).filter(|p| *p != 1) {
        if relief.len() >= (page + 1) * AT * AT * 4 {
            write_atlas(queue, tex, &relief[page * AT * AT * 4..], AT, page);
        }
    }
}

/// La carte des ombres du soleil (`side` pixels ; un seul quand il n'y en a pas).
fn shadow_texture(device: &wgpu::Device, side: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ombres du soleil"),
        size: wgpu::Extent3d { width: side.max(1), height: side.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn scene_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, ubuf: &wgpu::Buffer, v: &SceneViews) -> wgpu::BindGroup {
    scene_group_with(device, layout, ubuf, v, &v.atlas)
}

/// Le groupe 0, l'atlas remplace par une autre texture (C18 : la page des images de la galerie des captures).
fn scene_group_with(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, ubuf: &wgpu::Buffer, v: &SceneViews, atlas: &wgpu::TextureView) -> wgpu::BindGroup {
    fn view(b: u32, t: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding: b, resource: wgpu::BindingResource::TextureView(t) }
    }
    fn samp(b: u32, s: &wgpu::Sampler) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding: b, resource: wgpu::BindingResource::Sampler(s) }
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
            view(1, atlas),
            samp(2, &v.sampler),
            samp(3, &v.ui),
            view(4, &v.fade),
            view(5, &v.relief),
            samp(6, &v.linear),
            view(7, &v.shadow),
            samp(8, &v.compare),
            view(9, &v.lettres),
        ],
    })
}

/// G109 : Minecraft dessine chaque vue d'un panorama en 4096 sur 4096, puis la reduit quatre fois (moyenne de
/// chaque carre de 4 sur 4) : des images de 1024 sur 1024.
pub const PANO_RENDER: u32 = 4096;
pub const PANO_SIDE: u32 = 1024;

/// G109 : la cible hors ecran d'une vue panoramique, sa reduction, et la taille de l'ecran a rendre ensuite.
/// C18 : aussi celle d'une capture en tres haute definition (`begin_shot`) : avec l'interface ou sans, la taille
/// que voit le jeu (celle de la fenetre : la scene et l'interface s'y calculent comme a l'ecran, puis se dessinent
/// plus grand), et l'anticrenelage MSAA a remettre ensuite.
struct Pano {
    tex: wgpu::Texture,
    factor: u32,
    saved: (u32, u32, f32),
    ui: bool,
    shown: Option<(u32, u32)>,
    msaa: bool,
}

/// G109 : la taille de rendu d'une vue panoramique et sa reduction, selon la plus grande texture de la carte :
/// 4096 et 4 comme Minecraft ; 2048 et 2 sur une carte limitee a 2048.
pub fn pano_size(limit: u32) -> (u32, u32) {
    let side = PANO_RENDER.min(limit);
    let factor = (side / PANO_SIDE).max(1);
    let side = if side >= PANO_SIDE { PANO_SIDE * factor } else { side };
    (side, factor)
}

/// G109 : reduit une image RGBA de `factor` : chaque pixel est la moyenne d'un carre de `factor` sur `factor`
/// (Screenshot.takeScreenshot de Minecraft).
pub fn downscale(rgba: &[u8], w: u32, h: u32, factor: u32) -> (Vec<u8>, u32, u32) {
    if factor <= 1 {
        return (rgba.to_vec(), w, h);
    }
    let (ow, oh) = (w / factor, h / factor);
    let n = factor * factor;
    let mut out = Vec::with_capacity((ow * oh * 4) as usize);
    for y in 0..oh {
        for x in 0..ow {
            let mut sum = [0u32; 3];
            for j in 0..factor {
                for i in 0..factor {
                    let at = (((y * factor + j) * w + x * factor + i) * 4) as usize;
                    for c in 0..3 {
                        sum[c] += rgba[at + c] as u32;
                    }
                }
            }
            out.extend_from_slice(&[(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
        }
    }
    (out, ow, oh)
}
const VTX_ATTRS: [wgpu::VertexAttribute; 5] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Unorm8x4, 3 => Unorm8x4, 4 => Unorm8x4];
const TVTX_ATTRS: [wgpu::VertexAttribute; 5] =
    wgpu::vertex_attr_array![0 => Uint16x4, 1 => Uint16x2, 2 => Unorm8x4, 3 => Unorm8x4, 4 => Unorm8x4];
const ORIGIN_ATTRS: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![5 => Sint32x2];
/// n° 2 : avec les enregistrements, le debut des sommets entiers de la liste aussi.
const ORIGIN_ATTRS_PACKED: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![5 => Sint32x4];
/// Une place de `Gfx::origins` : le coin du chunk (x, z), le debut des sommets entiers de la liste, rien.
const ORIGIN_SIZE: u64 = 16;
/// n° 58 : une boite par instance (`BoxInst`).
const BOX_ATTRS: [wgpu::VertexAttribute; 12] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3,
    4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4,
    10 => Unorm8x4, 11 => Unorm8x4
];
/// n° 67 : une particule par instance (`QuadInst`).
const QUAD_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x4, 4 => Unorm8x4, 5 => Unorm8x4];
/// n° 47 : les quads du terrain lointain par paquets d'au plus tant : leurs indices (4 sommets chacun) sont communs.
const FAR_BATCH: u32 = 1 << 16;
/// La grille des chunks dessines de pres (repliee) : le terrain lointain ne se dessine pas sur eux. Assez grande
/// pour 128 chunks de distance de vue de chaque cote.
pub const NEAR_GRID: u32 = 512;
/// Les places des tuiles lointaines dans la carte (leur coin, leur niveau, si elles se dessinent).
const FAR_SLOTS: u32 = 32768;

/// Un grand tampon de quads du terrain lointain, partage par toutes les tuiles (comme le terrain des vrais chunks,
/// n° 4) : chaque tuile y a sa plage ; les plages libres se recollent.
struct FarArena {
    buf: wgpu::Buffer,
    cap: u32,
    free: Vec<(u32, u32)>,
}

impl FarArena {
    fn new(device: &wgpu::Device, label: &str, cap: u32) -> FarArena {
        let size = cap as u64 * std::mem::size_of::<crate::lointain::FarQuad>() as u64;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        FarArena { buf, cap, free: vec![(0, cap)] }
    }

    /// Double la place (au moins `need` de plus, au plus `max`), en recopiant les quads deja la. Faux si elle est
    /// deja au plus grand.
    fn grow(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, need: u32, max: u32) -> bool {
        let cap = (self.cap * 2).max(self.cap + need).min(max);
        if cap <= self.cap {
            return false;
        }
        let size = std::mem::size_of::<crate::lointain::FarQuad>() as u64;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain lointain : quads"), size: cap as u64 * size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain lointain : agrandi") });
        // Les envois deja demandes vers l'ancien tampon passent avant la copie (au meme `submit`).
        enc.copy_buffer_to_buffer(&self.buf, 0, &buf, 0, self.cap as u64 * size);
        queue.submit([enc.finish()]);
        let old = self.cap;
        self.buf = buf;
        self.cap = cap;
        self.release(old, cap - old);
        true
    }

    /// La premiere plage libre assez grande.
    fn alloc(&mut self, n: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        let i = self.free.iter().position(|f| f.1 >= n)?;
        let start = self.free[i].0;
        if self.free[i].1 == n {
            self.free.remove(i);
        } else {
            self.free[i] = (start + n, self.free[i].1 - n);
        }
        Some(start)
    }

    fn release(&mut self, start: u32, n: u32) {
        if n == 0 {
            return;
        }
        let i = self.free.partition_point(|f| f.0 < start);
        self.free.insert(i, (start, n));
        // Recolle avec la suivante, puis la precedente.
        if i + 1 < self.free.len() && self.free[i].0 + self.free[i].1 == self.free[i + 1].0 {
            self.free[i].1 += self.free[i + 1].1;
            self.free.remove(i + 1);
        }
        if i > 0 && self.free[i - 1].0 + self.free[i - 1].1 == self.free[i].0 {
            self.free[i - 1].1 += self.free[i].1;
            self.free.remove(i);
        }
    }

    fn used(&self) -> u32 {
        self.cap - self.free.iter().map(|f| f.1).sum::<u32>()
    }
}

/// Une tuile lointaine dans la carte : sa place (`far_slots`), ses plages de quads opaques et d'eau, sa hauteur.
struct FarTile {
    key: crate::lointain::Key,
    slot: u32,
    solid: (u32, u32),
    water: (u32, u32),
    y: (i32, i32),
    /// Les quads opaques de chaque direction (`lointain::FACE_ORDER`).
    faces: [u32; 6],
}

/// Le plus grand trou recolle entre deux plages a dessiner (en quads) : ses quads passent par le shader pour rien.
const FAR_GAP: u32 = 64;

/// Une tuile a dessiner, telle que `far_frame` la regarde a chaque image : sa boite (affichage), sa place, ses quads.
struct FarItem {
    /// Sa tuile (rien : une ancienne, entiere le temps que sa remplacante apparaisse).
    key: Option<crate::lointain::Key>,
    lo: [f32; 3],
    hi: [f32; 3],
    slot: u32,
    solid: u32,
    faces: [u32; 6],
    water: (u32, u32),
}

/// Les plages de quads a dessiner, voisines recollees : (debut, fin).
fn far_runs(mut r: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    r.retain(|x| x.1 > 0);
    r.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (s, n) in r {
        match out.last_mut() {
            // Un petit trou entre deux plages (des tuiles qu'on ne dessine pas) : un seul appel, le shader les saute.
            Some(last) if s <= last.1 + FAR_GAP => last.1 = last.1.max(s + n),
            _ => out.push((s, s + n)),
        }
    }
    out
}
const V2_ATTRS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

/// Niveaux de detail de l'atlas : chaque tuile de 64 px se reduit jusqu'a 1 px.
pub const MIPS: u32 = 7;

/// Les niveaux de detail d'un atlas `k` fois plus grand : un de plus par doublement, pour finir au meme pixel.
fn mips_for(k: usize) -> u32 {
    MIPS + k.max(1).trailing_zeros()
}

/// n° 38 de l'audit Horizon : la memoire graphique que les textures peuvent prendre. Comme Horizon, 256 Mo sur une
/// puce integree (elle la prend dans celle de l'ordinateur) ; 1 Go sur une carte a elle. Un pack plus fin que le 128
/// est reduit au 128 a sa lecture (`assets::reduce`).
pub fn atlas_budget(integrated: bool) -> u64 {
    if integrated {
        256 << 20
    } else {
        1 << 30
    }
}

/// La memoire de l'atlas `k` fois plus grand que celui du jeu, avec ses niveaux de detail (≈ 180 Mo, 720 en 128).
pub fn atlas_bytes(k: usize) -> u64 {
    let side = (k * AT) as u64;
    (0..mips_for(k)).map(|m| (side >> m).max(1).pow(2) * 4).sum::<u64>() * ATLAS_LAYERS as u64
}

/// Reduit une image RGBA carree de moitie ; la couleur est ponderee par l'opacite pour eviter les franges sombres.
fn halve(src: &[u8], w: usize) -> Vec<u8> {
    halve_rect(src, w, w)
}

/// Le meme, pour une image de `w` pixels de large et `h` de haut.
fn halve_rect(src: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (hw, hh) = (w / 2, h / 2);
    let mut out = vec![0u8; hw * hh * 4];
    for y in 0..hh {
        for x in 0..hw {
            let (mut c, mut a) = ([0u32; 3], 0u32);
            for d in 0..4 {
                let i = ((y * 2 + d / 2) * w + x * 2 + d % 2) * 4;
                let al = src[i + 3] as u32;
                a += al;
                for k in 0..3 {
                    c[k] += src[i + k] as u32 * al;
                }
            }
            let o = (y * hw + x) * 4;
            for k in 0..3 {
                out[o + k] = if a > 0 { (c[k] / a) as u8 } else { 0 };
            }
            out[o + 3] = (a / 4) as u8;
        }
    }
    out
}

/// Ecrit une page de l'atlas (un carre de AT pixels) dans sa couche de la texture : la page `page` des
/// coordonnees de texture (0 le jeu, 1 les mods, puis la suite du jeu).
/// Les pages du jeu de l'atlas (toutes sauf celle des mods), empilees dans `atlas`.
/// Textures en 128 (`texres`) : l'atlas de la carte est deux fois plus grand, chaque page y est refaite a sa taille.
fn write_game_pages(queue: &wgpu::Queue, tex: &wgpu::Texture, atlas: &[u8], k: usize) {
    for page in (0..crate::atlas::PAGES).filter(|p| *p != 1) {
        if k == 2 {
            write_atlas(queue, tex, &crate::texres::page_hd(atlas, page), 2 * AT, page);
        } else {
            write_atlas(queue, tex, &atlas[page * AT * AT * 4..], AT, page);
        }
    }
}

/// Les couches de la texture de l'atlas : ses pages, et une couche vide de plus quand elles sont six (ou un multiple
/// de six au-dela) ; sinon WebGL, dans wgpu, prend la texture pour un cube (ou un tableau de cubes) et le jeu web
/// s'arrete des son ouverture.
/// G110 : apres les pages, deux couches pour les six vues du panorama du titre (quatre par couche) ; la moitie basse
/// de la seconde, que les vues laissent libre, garde les skins des joueurs (`skin::PAGE`).
const ATLAS_LAYERS: u32 = if (crate::atlas::PAGES + 2) % 6 == 0 { crate::atlas::PAGES as u32 + 3 } else { crate::atlas::PAGES as u32 + 2 };

/// G110 : la premiere couche des vues du panorama.
pub const PANO_LAYER: usize = crate::atlas::PAGES;

/// n° 39 de l'audit Horizon : le seuil des faces decoupees (`discard` sous 0,3 d'opacite, dans `shader.wgsl`).
const CUT_ALPHA: u8 = 77;

/// La part des pixels d'une tuile qui passent le seuil, son opacite multipliee par `k`.
fn coverage(img: &[u8], w: usize, x0: usize, y0: usize, t: usize, k: f32) -> f32 {
    let mut n = 0;
    for y in y0..y0 + t {
        for x in x0..x0 + t {
            if (img[(y * w + x) * 4 + 3] as f32 * k).min(255.0) >= CUT_ALPHA as f32 {
                n += 1;
            }
        }
    }
    n as f32 / (t * t) as f32
}

/// Les tuiles decoupees d'une page (feuilles, grilles, plantes : opacite toute ou rien, des trous et du plein) et
/// leur couverture au niveau 0.
fn cutout_tiles(img: &[u8], w: usize, t: usize) -> Vec<(usize, usize, f32)> {
    let mut out = Vec::new();
    for ty in 0..w / t {
        for tx in 0..w / t {
            let (mut holes, mut solid, mut mid) = (0, 0, 0);
            for y in ty * t..(ty + 1) * t {
                for x in tx * t..(tx + 1) * t {
                    match img[(y * w + x) * 4 + 3] {
                        0..=9 => holes += 1,
                        246..=255 => solid += 1,
                        _ => mid += 1,
                    }
                }
            }
            if holes > 0 && solid > 0 && mid * 10 < t * t {
                out.push((tx, ty, coverage(img, w, tx * t, ty * t, t, 1.0)));
            }
        }
    }
    out
}

/// n° 39 : dans chaque tuile decoupee, l'opacite du niveau reduit est mise a l'echelle pour que la meme part de
/// pixels passe le seuil qu'au niveau 0 : le feuillage et les grilles ne s'amincissent plus au loin.
fn keep_coverage(img: &mut [u8], w: usize, t: usize, tiles: &[(usize, usize, f32)]) {
    for &(tx, ty, want) in tiles {
        let (x0, y0) = (tx * t, ty * t);
        let (mut lo, mut hi) = (0.0f32, 8.0f32);
        for _ in 0..12 {
            let mid = (lo + hi) / 2.0;
            if coverage(img, w, x0, y0, t, mid) < want {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        for y in y0..y0 + t {
            for x in x0..x0 + t {
                let i = (y * w + x) * 4 + 3;
                img[i] = (img[i] as f32 * hi).min(255.0) as u8;
            }
        }
    }
}

/// n° 39 : comme `halve_rect`, en moyennant la lumiere et non ses valeurs codees (sRGB) : les textures reduites
/// gardent leur clarte au lieu de s'assombrir.
fn halve_linear(src: &[u8], w: usize) -> Vec<u8> {
    static LUT: std::sync::OnceLock<([f32; 256], Vec<u8>)> = std::sync::OnceLock::new();
    let (to_lin, to_srgb) = LUT.get_or_init(|| {
        let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let enc = |v: f32| if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (std::array::from_fn(|i| lin(i as f32 / 255.0)), (0..4096).map(|i| (enc(i as f32 / 4095.0) * 255.0).round() as u8).collect())
    });
    let hw = w / 2;
    let mut out = vec![0u8; hw * hw * 4];
    for y in 0..hw {
        for x in 0..hw {
            let (mut c, mut a) = ([0f32; 3], 0u32);
            for d in 0..4 {
                let i = ((y * 2 + d / 2) * w + x * 2 + d % 2) * 4;
                let al = src[i + 3] as u32;
                a += al;
                for k in 0..3 {
                    c[k] += to_lin[src[i + k] as usize] * al as f32;
                }
            }
            let o = (y * hw + x) * 4;
            for k in 0..3 {
                out[o + k] = if a > 0 { to_srgb[((c[k] / a as f32) * 4095.0).round().clamp(0.0, 4095.0) as usize] } else { 0 };
            }
            out[o + 3] = (a / 4) as u8;
        }
    }
    out
}

/// Les niveaux de detail d'un carre de `side` pixels fait de tuiles de `tile0` pixels (64, ou 128 en textures 128).
pub fn niveaux(square: Vec<u8>, side: usize, tile0: usize) -> Vec<Vec<u8>> {
    let cut = cutout_tiles(&square, side, tile0);
    let mut out = vec![square];
    let mut w = side;
    for mip in 1..mips_for(tile0 / TILE) as usize {
        let mut level = halve_linear(&out[mip - 1], w);
        w /= 2;
        if !cut.is_empty() {
            keep_coverage(&mut level, w, (tile0 >> mip).max(1), &cut);
        }
        out.push(level);
    }
    out
}

/// Ecrit les niveaux d'un carre a sa place, (`x`, `y`) pixels du niveau 0, dans la couche `page`.
fn write_niveaux(queue: &wgpu::Queue, tex: &wgpu::Texture, niveaux: &[Vec<u8>], (x, y): (usize, usize), page: usize) {
    for (mip, level) in niveaux.iter().enumerate() {
        let w = (level.len() / 4).isqrt();
        let origin = wgpu::Origin3d { x: (x >> mip) as u32, y: (y >> mip) as u32, z: page as u32 };
        queue.write_texture(
            wgpu::ImageCopyTexture { texture: tex, mip_level: mip as u32, origin, aspect: wgpu::TextureAspect::All },
            level,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(w as u32) },
            wgpu::Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
        );
    }
}

fn write_atlas(queue: &wgpu::Queue, tex: &wgpu::Texture, square: &[u8], side: usize, page: usize) {
    let mut level = square[..side * side * 4].to_vec();
    let mut w = side;
    // Les tuiles font 64 pixels (128 en textures 128).
    let tile0 = 64 * (side / AT).max(1);
    let cut = cutout_tiles(&level, side, tile0);
    for mip in 0..mips_for(side / AT) {
        if mip > 0 && !cut.is_empty() {
            keep_coverage(&mut level, w, (tile0 >> mip).max(1), &cut);
        }
        let origin = wgpu::Origin3d { x: 0, y: 0, z: page as u32 };
        queue.write_texture(
            wgpu::ImageCopyTexture { texture: tex, mip_level: mip, origin, aspect: wgpu::TextureAspect::All },
            &level,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(w as u32) },
            wgpu::Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
        );
        level = halve_linear(&level, w);
        w /= 2;
    }
}

/// Une passe d'effet : toute l'image `target`, par ce pipeline.
fn fx_pass(enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, bind: &wgpu::BindGroup) {
    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("effet"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..3, 0..1);
}

/// Un groupe de la passe finale (ou d'une passe d'effet) : l'image lue, la profondeur, le halo, les rayons, les
/// nuages.
#[allow(clippy::too_many_arguments)]
fn post_group(device: &wgpu::Device, c: &TargetCtx, label: &str, input: &wgpu::TextureView, depth: &wgpu::TextureView, bloom: &wgpu::TextureView, rays: &wgpu::TextureView, clouds: &wgpu::TextureView) -> wgpu::BindGroup {
    fn view(b: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding: b, resource: wgpu::BindingResource::TextureView(v) }
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &c.post_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: c.pbuf.as_entire_binding() },
            view(1, input),
            view(2, depth),
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&c.nearest) },
            view(4, bloom),
            view(5, rays),
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&c.linear) },
            view(7, clouds),
        ],
    })
}

/// Le groupe 1 du shader : ce que les blocs translucides lisent de la scene deja dessinee.
fn scene_deja(device: &wgpu::Device, c: &TargetCtx, profondeur: &wgpu::TextureView, image: &wgpu::TextureView, voute: &wgpu::TextureView) -> wgpu::BindGroup {
    let vue = |binding, v| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) };
    let lire = |binding, s| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::Sampler(s) };
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene deja dessinee"),
        layout: &c.scene_layout,
        entries: &[vue(0, profondeur), lire(1, &c.nearest), vue(2, image), lire(3, &c.linear), vue(4, voute), lire(5, &c.tourne)],
    })
}

fn make_targets(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration, size: (u32, u32), c: &TargetCtx) -> Targets {
    let tex = |label: &str, format: wgpu::TextureFormat, size: (u32, u32), extra: wgpu::TextureUsages| {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | extra,
            view_formats: &[],
        });
        let v = t.create_view(&wgpu::TextureViewDescriptor::default());
        (t, v)
    };
    let none = wgpu::TextureUsages::empty();
    let (color_tex, color) = tex("scene", config.format, size, if c.rich { wgpu::TextureUsages::COPY_SRC } else { none });
    let (depth_tex, depth) = tex("profondeur", DEPTH_FORMAT, size, if c.rich { wgpu::TextureUsages::COPY_SRC } else { none });
    let copie = |label: &str, format: wgpu::TextureFormat| {
        c.rich.then(|| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        })
    };
    let (depth_copy, color_copy) = (copie("profondeur des blocs", DEPTH_FORMAT), copie("image des blocs", config.format));
    let copy_view = depth_copy.as_ref().map(|t| t.create_view(&Default::default()));
    // Sans l'image ni la voute : les passes qui les dessinent se servent aussi de ce groupe (voir `eau_bind`).
    let scene_bind = scene_deja(device, c, copy_view.as_ref().unwrap_or(&c.dummy), &c.dummy, &c.dummy);
    let d = &c.dummy;
    let fx = c.rich.then(|| {
        let q = ((size.0 / 4).max(1), (size.1 / 4).max(1));
        let a = tex("halo", FX_FORMAT, q, none).1;
        let b = tex("halo, flou", FX_FORMAT, q, none).1;
        let rays = tex("rayons", FX_FORMAT, q, none).1;
        let clouds = tex("nuages", FX_FORMAT, q, none).1;
        FxTargets {
            bright: post_group(device, c, "lumieres", &color, &depth, d, d, d),
            rays_bind: post_group(device, c, "rayons", &a, &depth, d, d, d),
            blur_h: post_group(device, c, "flou", &a, &depth, d, d, d),
            blur_v: post_group(device, c, "flou", &b, &depth, d, d, d),
            clouds_bind: post_group(device, c, "nuages", d, d, d, d, d),
            sky_clouds: post_group(device, c, "nuages devant le ciel", d, d, d, d, &clouds),
            a,
            b,
            rays,
            clouds,
        }
    });
    let post_bind = match &fx {
        Some(f) => post_group(device, c, "passe finale", &color, &depth, &f.a, &f.rays, d),
        None => post_group(device, c, "passe finale", &color, &depth, d, d, d),
    };
    // Scene plus petite que l'ecran : une image intermediaire recoit les contours, puis est agrandie.
    let ink = (size != (config.width, config.height)).then(|| tex("encre", config.format, size, none).1);
    let blit_bind = post_group(device, c, "agrandissement", ink.as_ref().unwrap_or(&color), &depth, d, d, d);
    let ms = c.msaa.then(|| {
        let ms_tex = |label: &str, format: wgpu::TextureFormat, extra: wgpu::TextureUsages| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 4,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let color = ms_tex("scene, 4 echantillons", config.format, none);
        let depth = ms_tex("profondeur, 4 echantillons", DEPTH_FORMAT, wgpu::TextureUsages::TEXTURE_BINDING);
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("profondeur a recopier"),
            layout: &c.ms_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&depth) }],
        });
        MsTargets { color, depth, bind }
    });
    Targets { color_tex, color, color_copy, depth_tex, depth, depth_copy, scene_bind, post_bind, ink, blit_bind, fx, ms }
}

impl Gfx {
    pub fn new(window: Arc<Window>, atlas: &[u8]) -> Gfx {
        let size = window.inner_size();
        let (w, h) = (size.width.max(1), size.height.max(1));

        // Vulkan d'abord (MoltenVK sur macOS), puis le moteur natif du systeme, puis OpenGL : les cartes
        // d'avant 2013 n'ont ni Vulkan ni DirectX 12, mais font tourner OpenGL. Le rendu logiciel de
        // Windows ne sert qu'en dernier recours. EPICUBE_BACKEND=auto, dx12, metal ou gl impose un moteur.
        let asked = std::env::var("EPICUBE_BACKEND").unwrap_or_default();
        let tries: &[wgpu::Backends] = match asked.as_str() {
            "metal" => &[wgpu::Backends::METAL, wgpu::Backends::PRIMARY],
            "gl" => &[wgpu::Backends::GL],
            "dx12" => &[wgpu::Backends::DX12],
            "" | "vulkan" => &[wgpu::Backends::VULKAN, wgpu::Backends::PRIMARY, wgpu::Backends::GL],
            _ => &[wgpu::Backends::PRIMARY, wgpu::Backends::GL],
        };
        // n° 141 de l'audit Horizon : sous DirectX 12, le compilateur DXC (bien plus rapide que FXC sur les puces
        // integrees) quand ses deux bibliotheques sont livrees a cote du jeu ; sinon FXC, comme avant.
        let dx12_shader_compiler = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.to_path_buf()))
            .filter(|d| cfg!(windows) && d.join("dxcompiler.dll").exists() && d.join("dxil.dll").exists())
            .map_or(wgpu::Dx12Compiler::Fxc, |d| wgpu::Dx12Compiler::Dxc { dxil_path: Some(d.clone()), dxc_path: Some(d) });
        let (mut found, mut fallback) = (None, None);
        for &backends in tries {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, dx12_shader_compiler: dx12_shader_compiler.clone(), ..Default::default() });
            let Ok(surface) = instance.create_surface(window.clone()) else { continue };
            let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            }));
            let Some(adapter) = adapter else { continue };
            // Un rendu calcule par le processeur : on le garde de cote, une vraie carte peut suivre.
            if adapter.get_info().device_type == wgpu::DeviceType::Cpu {
                fallback.get_or_insert((instance, surface, adapter));
                continue;
            }
            found = Some((instance, surface, adapter));
            break;
        }
        let found = found.or(fallback);
        let (instance, surface, adapter) = found.expect("aucune carte graphique compatible trouvee");
        let info = adapter.get_info();
        let backend = format!("{:?} - {}", info.backend, info.name);
        println!("Rendu : {backend}");
        let software = info.device_type == wgpu::DeviceType::Cpu;
        // Les effets lourds (relief profond, ombres du soleil, halo, rayons, nuages en volume, eau profonde) : sur
        // une vraie carte et un moteur moderne. OpenGL et le rendu logiciel gardent le rendu leger.
        let rich = !software && info.backend != wgpu::Backend::Gl;
        // Tout ce que le systeme propose, utile pour comprendre un mauvais choix ou un pilote manquant : quand on
        // tombe sur le rendu logiciel, ou sur demande (EPICUBE_CARTES, EPICUBE_BENCH). Le sondage coute cher.
        if software || std::env::var("EPICUBE_CARTES").is_ok() || std::env::var("EPICUBE_BENCH").is_ok() {
            for a in wgpu::Instance::new(wgpu::InstanceDescriptor::default()).enumerate_adapters(wgpu::Backends::all()) {
                let i = a.get_info();
                println!("  carte : {:?} - {} ({:?}, pilote {} {})", i.backend, i.name, i.device_type, i.driver, i.driver_info);
            }
        }
        if software {
            println!("Rendu logiciel : aucun pilote de carte graphique utilisable, le jeu sera tres lent");
        }
        if std::env::var("EPICUBE_BENCH").is_ok() {
            println!("Modes de presentation : {:?}", surface.get_capabilities(&adapter).present_modes);
        }

        crate::demarrage::step("carte graphique");
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: None,
                // Tout le terrain d'une sorte en un seul appel, quand la carte le sait (EPICUBE_MULTI=0 le coupe).
                required_features: adapter.features() & (wgpu::Features::MULTI_DRAW_INDIRECT | wgpu::Features::INDIRECT_FIRST_INSTANCE | wgpu::Features::PIPELINE_CACHE | if std::env::var("EPICUBE_BENCH").is_ok() { wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS } else { wgpu::Features::empty() }) & if std::env::var("EPICUBE_MULTI").is_ok_and(|v| v == "0") { wgpu::Features::empty() } else { wgpu::Features::all() },
                // OpenGL n'offre pas toutes les limites habituelles : on prend ce que la carte sait faire.
                // Les tampons aussi grands que la carte le permet (le terrain tient dans un seul, n° 4).
                required_limits: if info.backend == wgpu::Backend::Gl {
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits())
                } else {
                    wgpu::Limits {
                        max_buffer_size: adapter.limits().max_buffer_size.max(wgpu::Limits::default().max_buffer_size),
                        // C18 : les captures en tres haute definition (16K) demandent les plus grandes textures de la carte.
                        max_texture_dimension_2d: adapter.limits().max_texture_dimension_2d.max(wgpu::Limits::default().max_texture_dimension_2d),
                        max_storage_buffer_binding_size: adapter.limits().max_storage_buffer_binding_size.max(wgpu::Limits::default().max_storage_buffer_binding_size),
                        ..wgpu::Limits::default()
                    }
                },
                // En rendu logiciel la memoire est celle de l'ordinateur : on la reserve par petits blocs.
                memory_hints: if software { wgpu::MemoryHints::MemoryUsage } else { wgpu::MemoryHints::Performance },
            },
            None,
        ))
        .expect("impossible de creer le peripherique graphique");
        // n° 141 : les shaders compiles pour cette carte, gardes sur disque d'un lancement a l'autre (Vulkan : Windows et
        // Linux ; Metal garde les siens lui-meme). Un fichier abime ou d'une autre version est ignore.
        let pcache_path = wgpu::util::pipeline_cache_key(&info).map(std::path::PathBuf::from);
        let pcache = pcache_path.as_ref().filter(|_| device.features().contains(wgpu::Features::PIPELINE_CACHE)).map(|p| {
            let data = std::fs::read(p).ok();
            // Surete : `fallback` rejette des donnees qui ne viennent pas de cette carte et de ce pilote.
            unsafe { device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor { label: Some("shaders"), data: data.as_deref(), fallback: true }) }
        });
        // Sans cela, la moindre erreur du moteur graphique ferme le jeu : on la garde pour l'afficher.
        let fault = Arc::new(Mutex::new(None::<String>));
        let seen = fault.clone();
        device.on_uncaptured_error(Box::new(move |e| {
            eprintln!("Erreur graphique : {e}");
            if let Ok(mut first) = seen.lock() {
                first.get_or_insert_with(|| e.to_string());
            }
        }));

        // Format non sRGB : les couleurs sont ecrites telles qu'on les voit.
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        // Aide au developpement : EPICUBE_PHOTO=fichier.png enregistre l'image du jeu (voir `photo`).
        // La touche F2 (capture d'ecran) en a besoin aussi : on la garde des que la carte le permet.
        let copy = if caps.usages.contains(wgpu::TextureUsages::COPY_SRC) { wgpu::TextureUsages::COPY_SRC } else { wgpu::TextureUsages::empty() };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | copy,
            format,
            width: w,
            height: h,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        crate::demarrage::step("surface");
        surface.configure(&device, &config);

        // Atlas de textures ; en 128 (`texres`), deux fois plus grand, si la carte le permet et s'il tient dans son
        // budget (n° 38, `atlas_budget`) : pas sur une puce integree, qui prend sa memoire graphique dans celle de
        // l'ordinateur ; l'atlas y garde sa taille ordinaire.
        let integrated = info.device_type == wgpu::DeviceType::IntegratedGpu;
        let small = atlas_bytes(2) > atlas_budget(integrated) && std::env::var("EPICUBE_HD").map_or(true, |v| v != "oui");
        if small && crate::texres::scale() == 2 {
            println!("Textures 128 x 128 : l'atlas double ({} Mo) depasse le budget de cette carte ({} Mo), il garde sa taille ordinaire (EPICUBE_HD=oui pour forcer).", atlas_bytes(2) >> 20, atlas_budget(integrated) >> 20);
        }
        let k = if crate::texres::scale() == 2 && !small && device.limits().max_texture_dimension_2d >= 2 * AT as u32 { 2 } else { 1 };
        crate::texres::set_scale(k);
        let tex = atlas_texture(&device, k, ATLAS_LAYERS);
        crate::demarrage::step("atlas");
        write_game_pages(&queue, &tex, atlas, k);
        crate::demarrage::step("shaders");
        let tex_view = vue_couches(&tex);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            // Pixel art : chaque pixel reste net de pres ; de loin, le melange entre niveaux
            // supprime le scintillement sans deborder sur la tuile voisine.
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        // L'interface est en pixel art elle aussi : aucun lissage.
        let ui_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        // La carte de relief, lue en douceur : les bosses s'arrondissent d'un pixel a l'autre.
        let relief_tex = relief_texture(&device, rich, RELIEF_LAYERS);
        if rich {
            if let Some(r) = crate::texres::relief_map() {
                write_relief(&queue, &relief_tex, &r);
            }
        }
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lisse"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // Les ombres du soleil : quatre points compares a la fois (des bords adoucis).
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ombres"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_tex = shadow_texture(&device, 0);
        let shadow_static = shadow_texture(&device, 0);
        let shadow_static_view = shadow_static.create_view(&Default::default());

        let uniform_buffer = |label: &str, size: usize| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let ubuf = uniform_buffer("uniformes", std::mem::size_of::<Uniforms>());
        let pbuf = uniform_buffer("passe finale", std::mem::size_of::<PostU>());

        let uniform_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture_entry = |binding: u32, sample_type: wgpu::TextureSampleType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                // G21 et n° 50 : la grille des fondus, lue aussi par les sommets du terrain (`chunk_nudged`).
                wgpu::BindGroupLayoutEntry { visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ..texture_entry(4, wgpu::TextureSampleType::Float { filterable: false }) },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture_entry(7, wgpu::TextureSampleType::Depth),
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                texture_entry(9, wgpu::TextureSampleType::Float { filterable: true }),
            ],
        });
        let cote = crate::lettres::PAGE as u32;
        let lettres_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("lettres"),
            size: wgpu::Extent3d { width: cote, height: cote, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        crate::lettres::tout_renvoyer();
        let fade_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fondu des chunks"),
            size: wgpu::Extent3d { width: FADE_GRID, height: FADE_GRID, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let fade_view = fade_tex.create_view(&Default::default());
        let views = SceneViews {
            atlas: tex_view,
            relief: vue_couches(&relief_tex),
            fade: fade_view,
            shadow: shadow_tex.create_view(&Default::default()),
            sampler,
            ui: ui_sampler,
            linear,
            compare,
            lettres: lettres_tex.create_view(&Default::default()),
        };
        let bind = scene_group(&device, &layout, &ubuf, &views);
        let nearest_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
            count: None,
        };
        let lisse_entry = |binding: u32| wgpu::BindGroupLayoutEntry { ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), ..nearest_entry(binding) };
        let post_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("passe finale"),
            entries: &[
                uniform_entry(0),
                texture_entry(1, wgpu::TextureSampleType::Float { filterable: true }),
                texture_entry(2, wgpu::TextureSampleType::Float { filterable: false }),
                // La profondeur se lit a travers un echantillonneur « au plus proche » : sans lui, WebGL
                // tient la texture pour incomplete et n'en rend que des zeros.
                nearest_entry(3),
                texture_entry(4, wgpu::TextureSampleType::Float { filterable: true }),
                texture_entry(5, wgpu::TextureSampleType::Float { filterable: true }),
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture_entry(7, wgpu::TextureSampleType::Float { filterable: true }),
            ],
        });
        // Groupe 1 : ce que les blocs translucides lisent de la scene deja dessinee (la profondeur des blocs).
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene deja dessinee"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Float { filterable: false }),
                nearest_entry(1),
                texture_entry(2, wgpu::TextureSampleType::Float { filterable: true }),
                lisse_entry(3),
                texture_entry(4, wgpu::TextureSampleType::Float { filterable: true }),
                lisse_entry(5),
            ],
        });
        // La carte des ombres se dessine avec les seuls uniformes et l'atlas (pour les trous des feuilles).
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ombres du soleil"),
            entries: &[
                uniform_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shadow_bind = shadow_group(&device, &shadow_layout, &ubuf, &views);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(self::shader("shader.wgsl", include_str!("shader.wgsl"))),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("passe finale"),
            source: wgpu::ShaderSource::Wgsl(self::shader("post.wgsl", include_str!("post.wgsl"))),
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout, &scene_layout],
            push_constant_ranges: &[],
        });
        // L'interface se dessine dans la passe finale, sans la profondeur de la scene : le seul groupe 0.
        let ui_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("interface"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let shadow_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ombres du soleil"),
            bind_group_layouts: &[&shadow_layout],
            push_constant_ranges: &[],
        });
        // n° 2 de l'audit Horizon : les faces du terrain en enregistrements de 24 octets, lus par le shader dans le
        // tampon du terrain (groupe 2 ; groupe 1 vide pour les ombres). Pas sur OpenGL, qui ne lit pas de tampon de
        // stockage dans les sommets ; EPICUBE_COMPACT=non garde les sommets.
        let compact = info.backend != wgpu::Backend::Gl && std::env::var("EPICUBE_COMPACT").map_or(true, |v| v != "non");
        COMPACT.store(compact, std::sync::atomic::Ordering::Relaxed);
        let terrain_layout = compact.then(|| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("terrain : enregistrements"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                }],
            })
        });
        let empty_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("vide"), entries: &[] });
        let terrain_empty = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("vide"), layout: &empty_layout, entries: &[] });
        let tpl_own = terrain_layout.as_ref().map(|t| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("terrain"), bind_group_layouts: &[&layout, &scene_layout, t], push_constant_ranges: &[] }));
        let tshadow_own = terrain_layout.as_ref().map(|t| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ombres du terrain"), bind_group_layouts: &[&shadow_layout, &empty_layout, t], push_constant_ranges: &[] }));
        let tpl = tpl_own.as_ref().unwrap_or(&pl);
        let tshadow_pl = tshadow_own.as_ref().unwrap_or(&shadow_pl);
        let (tvs, tsvs) = if compact { ("vs_terrain_packed", "vs_shadow_terrain_packed") } else { ("vs_terrain", "vs_shadow_terrain") };
        let post_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&post_layout],
            push_constant_ranges: &[],
        });

        let world_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vtx>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &VTX_ATTRS,
        };
        let ui_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<V2>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &V2_ATTRS,
        };

        // `depth` : None = pas de tampon de profondeur ; Some(ecrit) sinon. `samples` : 1, ou 4 (n° 72).
        let make_n = |samples: u32,
                    label: &str,
                    module: &wgpu::ShaderModule,
                    layout: &wgpu::PipelineLayout,
                    vs: &str,
                    fs: &str,
                    buffers: &[wgpu::VertexBufferLayout],
                    blend: Option<wgpu::BlendState>,
                    depth: Option<bool>,
                    cull: Option<wgpu::Face>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module, entry_point: vs, buffers, compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: fs,
                    // Ce qui se melange n'ecrit pas l'alpha de la scene : il y garde la lueur des blocs (le halo).
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: if blend.is_some() { wgpu::ColorWrites::COLOR } else { wgpu::ColorWrites::ALL } })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState { cull_mode: cull, ..Default::default() },
                // n° 16 : profondeur inversee (1 tout pres, 0 au loin) : les nombres a virgule gardent leur precision au
                // loin, la ou elle manquait.
                depth_stencil: depth.map(|write| wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: write,
                    depth_compare: wgpu::CompareFunction::GreaterEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: samples, ..Default::default() },
                multiview: None,
                cache: pcache.as_ref(),
            })
        };
        let make = |label: &str,
                    module: &wgpu::ShaderModule,
                    layout: &wgpu::PipelineLayout,
                    vs: &str,
                    fs: &str,
                    buffers: &[wgpu::VertexBufferLayout],
                    blend: Option<wgpu::BlendState>,
                    depth: Option<bool>,
                    cull: Option<wgpu::Face>| make_n(1, label, module, layout, vs, fs, buffers, blend, depth, cull);
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        let world = std::slice::from_ref(&world_layout);
        // Le terrain : ses sommets compacts (ou, n° 2, rien : le shader lit ses enregistrements), et le coin du chunk,
        // un par appel (numero d'instance).
        let terrain_layouts = [
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<TVtx>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &TVTX_ATTRS },
            wgpu::VertexBufferLayout { array_stride: ORIGIN_SIZE, step_mode: wgpu::VertexStepMode::Instance, attributes: &ORIGIN_ATTRS },
        ];
        let packed_layouts = [wgpu::VertexBufferLayout { array_stride: ORIGIN_SIZE, step_mode: wgpu::VertexStepMode::Instance, attributes: &ORIGIN_ATTRS_PACKED }];
        let terrain = if compact { &packed_layouts[..] } else { &terrain_layouts[..] };
        let pipe_opaque = make("opaque", &shader, &pl, "vs_main", "fs_opaque", world, None, Some(true), None);
        let pipe_solid = make("faces decoupees", &shader, tpl, tvs, "fs_opaque", terrain, None, Some(true), Some(wgpu::Face::Back));
        let pipe_full = make("blocs pleins", &shader, tpl, tvs, "fs_solid", terrain, None, Some(true), Some(wgpu::Face::Back));
        let tpipe_two = make("terrain vu des deux cotes", &shader, tpl, tvs, "fs_opaque", terrain, None, Some(true), None);
        let tpipe_trans = make("terrain transparent", &shader, tpl, tvs, "fs_trans", terrain, alpha, Some(false), None);
        let pipe_trans = make("transparent", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(false), None);
        let pipe_trans_depth = make("transparent, profondeur ecrite", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(true), None);
        // Le ciel, dessine apres le terrain au plan le plus lointain : la carte saute les pixels deja couverts (n° 23).
        let pipe_sky = make("ciel", &shader, &pl, "vs_sky", "fs_trans", world, alpha, Some(false), None);
        // Les nuages en volume, au meme plan que le ciel : leur couleur est deja multipliee par leur opacite.
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let pipe_sky_clouds = make("nuages devant le ciel", &post_shader, &post_pl, "vs_post", "fs_sky_clouds", &[], over, Some(false), None);
        let pipe_ui = make("interface", &shader, &ui_pl, "vs_ui", "fs_ui", &[ui_layout], alpha, None, None);
        // n° 72 : le terrain et le ciel a quatre echantillons (ordinateur seulement), et la recopie de la profondeur :
        // de chaque pixel, l'echantillon le plus proche (profondeur inversee : le plus grand).
        let ms_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("profondeur a quatre echantillons"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: true },
                count: None,
            }],
        });
        // n° 47 : le terrain lointain, en cubes (pas sur WebGL, qui ne lit pas de tampon de stockage dans les
        // sommets) : un quad par instance ; le groupe 2 donne le coin de chaque tuile et la grille des vrais chunks.
        let far_ok = info.backend != wgpu::Backend::Gl;
        let far_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("terrain lointain"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
            ],
        });
        let far_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("terrain lointain"), bind_group_layouts: &[&layout, &scene_layout, &far_layout], push_constant_ranges: &[] });
        // Pas de tampon de sommets : le shader lit chaque quad dans `far_quads` (4 sommets par quad, un indice commun).
        let far_layouts: [wgpu::VertexBufferLayout; 0] = [];
        let pipe_far = far_ok.then(|| make("terrain lointain", &shader, &far_pl, "vs_far", "fs_far", &far_layouts, None, Some(true), Some(wgpu::Face::Back)));
        let pipe_far_water = far_ok.then(|| make("eau lointaine", &shader, &far_pl, "vs_far", "fs_far_water", &far_layouts, alpha, Some(false), Some(wgpu::Face::Back)));
        // Lueur : sans tenir compte de la profondeur, pour se voir a travers les murs.
        // Par-dessus tout, sans tenir compte de la profondeur : la lueur (`fs_glow`) et le texte vu a travers (`fs_trans`).
        let over_all = |samples: u32, label: &str, fs: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: world, compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: fs,
                    targets: &[Some(wgpu::ColorTargetState { format, blend: alpha, write_mask: wgpu::ColorWrites::COLOR })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: false,
                    depth_compare: wgpu::CompareFunction::Always,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: samples, ..Default::default() },
                multiview: None,
                cache: pcache.as_ref(),
            })
        };
        let pipe_glow = over_all(1, "lueur", "fs_glow");
        let pipe_through = over_all(1, "a travers", "fs_trans");
        let pipe_post = make("passe finale", &post_shader, &post_pl, "vs_post", "fs_post", &[], None, None, None);
        let pipe_blit = make("agrandissement", &post_shader, &post_pl, "vs_post", "fs_blit", &[], None, None, None);
        // La carte des ombres : la profondeur seule, vue du soleil ; les faces decoupees (feuilles) gardent leurs trous.
        let shadow_pipe_in = |layout: &wgpu::PipelineLayout, label: &str, vs: &str, buffers: &[wgpu::VertexBufferLayout], fs: Option<&str>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: vs, buffers, compilation_options: Default::default() },
                fragment: fs.map(|fs| wgpu::FragmentState { module: &shader, entry_point: fs, targets: &[], compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.5, clamp: 0.0 },
                }),
                multisample: Default::default(),
                multiview: None,
                cache: pcache.as_ref(),
            })
        };
        let shadow_pipe = |label: &str, vs: &str, buffers: &[wgpu::VertexBufferLayout], fs: Option<&str>| shadow_pipe_in(&shadow_pl, label, vs, buffers, fs);
        let pipe_shadow = shadow_pipe_in(tshadow_pl, "ombres du soleil", tsvs, terrain, None);
        let tpipe_shadow_cut = shadow_pipe_in(tshadow_pl, "ombres du soleil, terrain decoupe", tsvs, terrain, Some("fs_shadow"));
        let pipe_shadow_cut = shadow_pipe("ombres du soleil, decoupees", "vs_shadow", world, Some("fs_shadow"));
        let box_layout = [wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<BoxInst>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &BOX_ATTRS }];
        let pipe_shadow_box = shadow_pipe("ombres du soleil, boites", "vs_shadow_box", &box_layout, Some("fs_shadow"));
        let pipe_box = make("boites", &shader, &pl, "vs_box", "fs_opaque", &box_layout, None, Some(true), None);
        let quad_layout = [wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<QuadInst>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &QUAD_ATTRS }];
        let pipe_shadow_quad = shadow_pipe("ombres du soleil, particules", "vs_shadow_quad", &quad_layout, Some("fs_shadow"));
        let pipe_quad = make("particules", &shader, &pl, "vs_quad", "fs_opaque", &quad_layout, None, Some(true), None);
        let ms_pipes = rich.then(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("recopie de la profondeur"),
                source: wgpu::ShaderSource::Wgsl(
                    "@group(0) @binding(0) var ms: texture_depth_multisampled_2d;
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0);
}
@fragment fn fs_ms_depth(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    let c = vec2<i32>(p.xy);
    return max(max(textureLoad(ms, c, 0), textureLoad(ms, c, 1)), max(textureLoad(ms, c, 2), textureLoad(ms, c, 3)));
}"
                    .into(),
                ),
            });
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&ms_layout], push_constant_ranges: &[] });
            let depth = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("recopie de la profondeur"),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: "vs_full", buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState { module: &module, entry_point: "fs_ms_depth", targets: &[], compilation_options: Default::default() }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::Always,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: pcache.as_ref(),
            });
            MsPipes {
                full: make_n(4, "blocs pleins, 4 echantillons", &shader, tpl, tvs, "fs_solid", terrain, None, Some(true), Some(wgpu::Face::Back)),
                solid: make_n(4, "faces decoupees, 4 echantillons", &shader, tpl, tvs, "fs_opaque", terrain, None, Some(true), Some(wgpu::Face::Back)),
                two: make_n(4, "terrain vu des deux cotes, 4 echantillons", &shader, tpl, tvs, "fs_opaque", terrain, None, Some(true), None),
                far: far_ok.then(|| make_n(4, "terrain lointain, 4 echantillons", &shader, &far_pl, "vs_far", "fs_far", &far_layouts, None, Some(true), Some(wgpu::Face::Back))),
                far_water: far_ok.then(|| make_n(4, "eau lointaine, 4 echantillons", &shader, &far_pl, "vs_far", "fs_far_water", &far_layouts, alpha, Some(false), Some(wgpu::Face::Back))),
                opaque: make_n(4, "opaque, 4 echantillons", &shader, &pl, "vs_main", "fs_opaque", world, None, Some(true), None),
                boxes: make_n(4, "boites, 4 echantillons", &shader, &pl, "vs_box", "fs_opaque", &box_layout, None, Some(true), None),
                quad: make_n(4, "particules, 4 echantillons", &shader, &pl, "vs_quad", "fs_opaque", &quad_layout, None, Some(true), None),
                sky_clouds: make_n(4, "nuages devant le ciel, 4 echantillons", &post_shader, &post_pl, "vs_post", "fs_sky_clouds", &[], over, Some(false), None),
                sky: make_n(4, "ciel, 4 echantillons", &shader, &pl, "vs_sky", "fs_trans", world, alpha, Some(false), None),
                trans_depth: make_n(4, "transparent, profondeur ecrite, 4 echantillons", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(true), None),
                trans: make_n(4, "transparent, 4 echantillons", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(false), None),
                ttrans: make_n(4, "terrain transparent, 4 echantillons", &shader, tpl, tvs, "fs_trans", terrain, alpha, Some(false), None),
                through: over_all(4, "a travers, 4 echantillons", "fs_trans"),
                glow: over_all(4, "lueur, 4 echantillons", "fs_glow"),
                depth,
            }
        });
        // Les passes des effets, au quart de la scene.
        let fx_pipe = |label: &str, fs: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&post_pl),
                vertex: wgpu::VertexState { module: &post_shader, entry_point: "vs_post", buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: fs,
                    targets: &[Some(wgpu::ColorTargetState { format: FX_FORMAT, blend: None, write_mask: wgpu::ColorWrites::ALL })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: pcache.as_ref(),
            })
        };
        let pipe_bright = fx_pipe("lumieres", "fs_bright");
        let pipe_rays = fx_pipe("rayons", "fs_rays");
        let pipe_blur_h = fx_pipe("flou", "fs_blur_h");
        let pipe_blur_v = fx_pipe("flou", "fs_blur_v");
        let pipe_clouds = fx_pipe("nuages", "fs_clouds");
        let dynbuf = || Dyn::new(&device, 1 << 16);
        // Les appels du terrain portent le coin de leur chunk dans leur numero d'instance : il faut que la carte le
        // respecte dans les appels enchaines.
        let multi_draw = device.features().contains(wgpu::Features::MULTI_DRAW_INDIRECT | wgpu::Features::INDIRECT_FIRST_INSTANCE);
        // De quoi tenir une vingtaine de chunks au depart ; le tampon grandit avec la distance de vue.
        let mut terrain_v = crate::terrain::Arena::new(&device, "terrain : sommets", std::mem::size_of::<TVtx>() as u64, 1 << 20, if compact { wgpu::BufferUsages::STORAGE } else { wgpu::BufferUsages::VERTEX });
        // Les grandes distances de vue (jusqu'a 128 chunks) : les vrais chunks gardent au plus 1,5 Go (768 Mo sur une
        // puce integree) ; au-dela, le terrain lointain tient la place des chunks en trop. Lu par les shaders (n° 2) :
        // pas plus que ce qu'ils peuvent lire d'un coup.
        terrain_v.budget(if info.device_type == wgpu::DeviceType::IntegratedGpu { 768 << 20 } else { 1536 << 20 });
        if compact {
            terrain_v.budget(device.limits().max_storage_buffer_binding_size as u64);
        }
        let quad_cap = 1 << 16;
        let quad_ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain : indices des carres"), contents: bytemuck::cast_slice(&quad_indices(quad_cap)), usage: wgpu::BufferUsages::INDEX });
        let origins_cap = 1024;
        let origins = device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : coins des chunks"), size: origins_cap as u64 * ORIGIN_SIZE, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let computes = adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::COMPUTE_SHADERS) && info.backend != wgpu::Backend::Gl;
        let occ = (multi_draw && computes && !software && std::env::var("EPICUBE_OCCLUSION").map_or(true, |v| v != "non")).then(|| Occlusion::new(&device));
        let cmd_buf = Dyn::with_usage(&device, 1 << 16, wgpu::BufferUsages::INDIRECT | if occ.is_some() { wgpu::BufferUsages::STORAGE } else { wgpu::BufferUsages::empty() });
        let trans_ib = crate::terrain::Arena::new(&device, "terrain : indices translucides", 4, 1 << 18, wgpu::BufferUsages::INDEX);
        let timer = device.features().contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS).then(|| GpuTimer::new(&device, &queue));
        let (ent_buf, over_buf, mask_buf, ui_buf, glow_buf, through_buf) = (dynbuf(), dynbuf(), dynbuf(), dynbuf(), dynbuf(), dynbuf());
        let box_buf = dynbuf();
        let quad_buf = dynbuf();
        let kept = [(); 3].map(|_| KeptBuf { buf: dynbuf(), ver: u64::MAX, n: 0, parts: Vec::new(), shift: 0.0 });

        let nearest = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("au plus proche"), ..Default::default() });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lisse"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let dummy = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("vide"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FX_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let tourne = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("tour d'horizon"),
            address_mode_u: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ctx = TargetCtx { post_layout, scene_layout, pbuf, nearest, linear, tourne, dummy, rich, msaa: false, ms_layout };
        let targets = make_targets(&device, &config, (w, h), &ctx);
        let queue = Arc::new(queue);
        // Le fil d'envoi, en priorite haute comme celui de l'image.
        let (sender, sent) = {
            let (tx, rx) = std::sync::mpsc::channel::<(wgpu::CommandEncoder, Option<wgpu::SurfaceTexture>)>();
            let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
            let q = queue.clone();
            // Mesure du 13/12 sur un Mac Intel (MoltenVK) : 120 images/s dans les deux cas, mais le 1 % des images les
            // plus lentes passe de 9,5 a 11,5 ms avec le fil d'envoi. Il reste donc a l'essai (EPICUBE_ENVOI=fil),
            // en attendant des mesures sous Windows et Linux.
            let wanted = std::env::var("EPICUBE_ENVOI").is_ok_and(|v| v == "fil");
            let ok = if !wanted { Err(std::io::Error::other("envoi direct")) } else { std::thread::Builder::new().name("envoi a la carte".into()).spawn(move || {
                shared::fils::priorite_haute();
                for (enc, frame) in rx {
                    q.submit(Some(enc.finish()));
                    if let Some(f) = frame {
                        f.present();
                    }
                    if done_tx.send(()).is_err() {
                        break;
                    }
                }
            }) };
            match ok {
                Ok(_) => (Some(tx), Some(done_rx)),
                Err(_) => (None, None),
            }
        };
        if let (Some(c), Some(p)) = (&pcache, pcache_path) {
            if let Some(d) = c.get_data() {
                std::thread::spawn(move || {
                    let tmp = p.with_extension("tmp");
                    if std::fs::write(&tmp, &d).is_ok() {
                        let _ = std::fs::rename(&tmp, &p);
                    }
                });
            }
        }
        // n° 47 : les quads du terrain lointain (60 Mo d'opaques, 16 d'eau ; moitie moins sur une puce integree), les
        // places des tuiles, la grille des vrais chunks.
        let small = info.device_type == wgpu::DeviceType::IntegratedGpu;
        let far_solid = far_ok.then(|| FarArena::new(&device, "terrain lointain : quads", 1 << 20));
        let far_water = far_ok.then(|| FarArena::new(&device, "terrain lointain : eau", 1 << 18));
        // Elles doublent au besoin : jusqu'a 12 millions de quads (240 Mo) sur une carte a elle, 4 sur une puce
        // integree, jamais plus qu'un tampon de la carte.
        let far_idx: Vec<u32> = (0..FAR_BATCH).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|c| q * 4 + c)).collect();
        let far_ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain lointain : indices"), contents: bytemuck::cast_slice(&far_idx), usage: wgpu::BufferUsages::INDEX });
        let quad = std::mem::size_of::<crate::lointain::FarQuad>() as u64;
        let far_max = ((device.limits().max_buffer_size.min(device.limits().max_storage_buffer_binding_size as u64) / quad) as u32).min(if small { 4 << 20 } else { 12 << 20 });
        let far_slots = far_ok.then(|| device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain lointain : tuiles"), size: FAR_SLOTS as u64 * 16, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        let far_u = far_ok.then(|| device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain lointain : reglages"), size: 32, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        let near_tex = far_ok.then(|| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("vrais chunks"),
                size: wgpu::Extent3d { width: NEAR_GRID, height: NEAR_GRID, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        });
        let near_view = near_tex.as_ref().map(|t| t.create_view(&Default::default()));
        let (saved_tx, saved_rx) = mpsc::channel();
        let saver = spawn_saver(saved_tx.clone());
        Gfx {
            integrated: info.device_type == wgpu::DeviceType::IntegratedGpu,
            software,
            fault,
            surface,
            device,
            queue,
            sender,
            sent,
            in_flight: false,
            timer_after: None,
            belt: wgpu::util::StagingBelt::new(1 << 20),
            config,
            targets,
            pipe_opaque,
            pipe_trans,
            pipe_ui,
            pipe_glow,
            pipe_box,
            pipe_shadow_box,
            box_buf,
            pipe_quad,
            pipe_shadow_quad,
            quad_buf,
            pipe_through,
            pipe_post,
            pipe_solid,
            pipe_full,
            pipe_blit,
            kept,
            pipe_sky,
            ms_pipes,
            ent_buf,
            over_buf,
            mask_buf,
            glow_buf,
            through_buf,
            ui_buf,
            drawn: (0, 0),
            scale: 1.0,
            res: 1.0,
            win: (w, h),
            bind,
            fade_tex,
            lettres_tex,
            fade_was: true,
            fade_secs: 0.75,
            t0: web_time::Instant::now(),
            improved: false,
            pipe_trans_depth,
            ctx,
            eau_bind: None,
            ubuf,
            layout,
            views,
            relief_tex,
            shadow_tex,
            shadow_static,
            shadow_static_view,
            shadow_key: None,
            shadow_ents_was: false,
            shadow_size: 0,
            shadow_bind,
            shadow_layout,
            pipe_shadow,
            pipe_shadow_cut,
            pipe_bright,
            pipe_rays,
            pipe_blur_h,
            pipe_blur_v,
            pipe_clouds,
            pipe_sky_clouds,
            rich,
            meshes: HashMap::new(),
            splice_tmp: None,
            terrain_v,
            compact,
            terrain_layout,
            terrain_bind: None,
            terrain_empty,
            trans_ib,
            quad_ib,
            quad_cap,
            origins,
            origins_cap,
            origins_free: Vec::new(),
            compact_scratch: None,
            origins_next: 0,
            tpipe_two,
            tpipe_trans,
            tpipe_shadow_cut,
            cmd_buf,
            multi_draw,
            occ,
            timer,
            gpu_times: Vec::new(),
            cave_culling: std::env::var("EPICUBE_GROTTES").map_or(true, |v| v != "0"),
            uploads: 0,
            cave: None,
            cave_worker: CaveWorker::new(),
            far: crate::lointain::Far::new(),
            far_tiles: HashMap::new(),
            far_solid,
            far_water,
            far_max,
            far_full: false,
            far_ib,
            far_slots,
            far_slot_data: Vec::new(),
            far_slot_free: Vec::new(),
            far_slots_sent: 0,
            far_u,
            near_tex,
            horizon: None,
            couverts: Vec::new(),
            far_bind: None,
            far_layout: far_ok.then_some(far_layout),
            near_view,
            far_draw: (Vec::new(), Vec::new()),
            far_cmd: None,
            far_cmds: Vec::new(),
            far_list: Vec::new(),
            far_water_order: Vec::new(),
            far_list_at: None,
            far_seen: Vec::new(),
            far_gen: 0,
            far_prev: Vec::new(),
            far_on: false,
            fading_sig: 0,
            leaving: HashMap::new(),
            far_cmd_n: (0, 0),
            mesh_drops: 0,
            near_at: (u64::MAX, u64::MAX),
            meshed_at: None,
            pipe_far,
            pipe_far_water,
            backend,
            atlas_tex: tex,
            atlas_k: k,
            instance,
            window,
            asleep: false,
            capture: None,
            pano: None,
            saver,
            saved_tx,
            saved_rx,
            photos: None,
            ui_photos: Vec::new(),
            vues: None,
            demandes: Vec::new(),
            ui_vues: Vec::new(),
        }
    }

    /// L'application passe a l'arriere-plan : sa surface d'affichage n'est plus valable.
    pub fn suspend(&mut self) {
        self.sync();
        self.asleep = true;
    }

    /// L'application revient au premier plan : on lui refait une surface.
    pub fn resume(&mut self) {
        self.sync();
        if !self.asleep {
            return;
        }
        if let Ok(surface) = self.instance.create_surface(self.window.clone()) {
            let size = self.window.inner_size();
            self.surface = surface;
            self.asleep = false;
            self.resize(size.width.max(1), size.height.max(1));
        }
    }

    /// Remplace les textures (rechargement des ressources).
    /// Erreur graphique survenue depuis le dernier appel, s'il y en a une.
    pub fn take_fault(&self) -> Option<String> {
        self.fault.lock().ok().and_then(|mut f| f.take())
    }

    pub fn set_atlas(&mut self, atlas: &[u8]) {
        self.sync();
        write_game_pages(&self.queue, &self.atlas_tex, atlas, self.atlas_k);
        if self.rich {
            if let Some(r) = crate::texres::relief_map() {
                write_relief(&self.queue, &self.relief_tex, &r);
            }
        }
    }

    /// La carte des ombres du soleil : 0 aucune, 1 fine (2048 pixels), 2 tres fine (4096). Ordinateur seulement.
    pub fn set_shadows(&mut self, quality: u8) {
        let side = if !self.rich || quality == 0 { 0 } else if quality == 1 { 2048 } else { 4096.min(self.device.limits().max_texture_dimension_2d) };
        if side == self.shadow_size {
            return;
        }
        self.sync();
        self.shadow_size = side;
        self.shadow_tex = shadow_texture(&self.device, side);
        self.views.shadow = self.shadow_tex.create_view(&Default::default());
        self.shadow_static = shadow_texture(&self.device, side);
        self.shadow_static_view = self.shadow_static.create_view(&Default::default());
        self.shadow_key = None;
        self.bind = scene_group(&self.device, &self.layout, &self.ubuf, &self.views);
    }

    /// Le terrain lointain se refait en entier : les places des textures ont change dans l'atlas.
    pub fn far_again(&mut self) {
        self.far.clear();
        self.far_forget();
    }

    /// Les textures des pays et des mods que l'image va montrer (`pages`) entrent dans l'atlas, qui prend des couches de
    /// plus s'il le faut.
    fn recevoir_textures(&mut self) {
        let couches = crate::pages::couches() as u32;
        let (a, r) = (self.atlas_tex.depth_or_array_layers(), self.relief_tex.depth_or_array_layers());
        // L'atlas sert aussi de panorama et de skins : il ne descend pas sous ses couches de toujours.
        if couches.max(ATLAS_LAYERS) != a || (self.rich && couches.max(RELIEF_LAYERS) != r) {
            let mut enc = self.device.create_command_encoder(&Default::default());
            let mut copie = |de: &wgpu::Texture, vers: &wgpu::Texture| {
                for mip in 0..de.mip_level_count() {
                    let un = |t| wgpu::ImageCopyTexture { texture: t, mip_level: mip, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All };
                    let cote = (de.width() >> mip).max(1);
                    let taille = wgpu::Extent3d { width: cote, height: cote, depth_or_array_layers: de.depth_or_array_layers().min(vers.depth_or_array_layers()) };
                    enc.copy_texture_to_texture(un(de), un(vers), taille);
                }
            };
            let atlas = atlas_texture(&self.device, self.atlas_k, couches);
            copie(&self.atlas_tex, &atlas);
            self.atlas_tex = atlas;
            self.views.atlas = vue_couches(&self.atlas_tex);
            if self.rich {
                let relief = relief_texture(&self.device, true, couches);
                copie(&self.relief_tex, &relief);
                self.relief_tex = relief;
                self.views.relief = vue_couches(&self.relief_tex);
            }
            self.queue.submit([enc.finish()]);
            self.bind = scene_group(&self.device, &self.layout, &self.ubuf, &self.views);
            self.shadow_bind = shadow_group(&self.device, &self.shadow_layout, &self.ubuf, &self.views);
            self.shadow_key = None;
        }
        for e in crate::pages::prendre() {
            let k = self.atlas_k;
            write_niveaux(&self.queue, &self.atlas_tex, &e.niveaux, (e.x * k, e.y * k), e.page);
            if self.rich && !e.relief.is_empty() {
                write_niveaux(&self.queue, &self.relief_tex, &e.relief, (e.x, e.y), e.page);
            }
        }
    }

    /// Ecrit un skin (`skin::SIZE` pixels de cote) dans sa case de l'atlas, a tous les niveaux de detail.
    pub fn write_skin(&mut self, slot: usize, skin: &[u8]) {
        self.sync();
        let k = self.atlas_k;
        let (sx, sy) = crate::skin::origin(slot);
        let (sx, sy) = (sx * k, sy * k);
        let (mut level, mut w) = (crate::texres::upscale(skin, crate::skin::SIZE, crate::skin::SIZE, k), k * crate::skin::SIZE);
        for mip in 0..mips_for(k) {
            if w == 0 {
                break;
            }
            let k = 1usize << mip;
            // Les skins ont leur page, la moitie basse de la seconde couche du panorama (`skin::PAGE`).
            let origin = wgpu::Origin3d { x: (sx / k) as u32, y: (sy / k) as u32, z: crate::skin::PAGE as u32 };
            self.queue.write_texture(
                wgpu::ImageCopyTexture { texture: &self.atlas_tex, mip_level: mip, origin, aspect: wgpu::TextureAspect::All },
                &level,
                wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(w as u32) },
                wgpu::Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
            );
            level = halve(&level, w);
            w /= 2;
        }
    }

    /// G110 : ecrit une vue du panorama du titre (PANO_SIDE de cote) dans sa case de l'atlas, a tous les niveaux.
    pub fn write_panorama(&mut self, face: usize, rgba: &[u8]) {
        self.sync();
        let k = self.atlas_k;
        let side = PANO_SIDE as usize;
        let (x0, y0, z) = ((face % 2) * side * k, (face % 4 / 2) * side * k, (PANO_LAYER + face / 4) as u32);
        let (mut level, mut w) = (crate::texres::upscale(&rgba[..side * side * 4], side, side, k), side * k);
        for mip in 0..mips_for(k) {
            let k = 1usize << mip;
            let origin = wgpu::Origin3d { x: (x0 / k) as u32, y: (y0 / k) as u32, z };
            self.queue.write_texture(
                wgpu::ImageCopyTexture { texture: &self.atlas_tex, mip_level: mip, origin, aspect: wgpu::TextureAspect::All },
                &level,
                wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(w as u32) },
                wgpu::Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
            );
            level = halve(&level, w);
            w /= 2;
        }
    }

    /// Ecrit l'etoffe d'une banniere (une tuile de large, deux de haut) dans l'atlas, a tous les niveaux de detail.
    /// `tile` : sa tuile du haut ; sa page est sa couche de la texture (voir `write_atlas`).
    pub fn write_design(&mut self, tile: shared::blocks::Tile, px: &[u8]) {
        self.sync();
        self.write_rect(tile, px, 1, 2);
    }

    /// Ecrit l'image d'une carte ezu (deux tuiles sur deux) dans l'atlas, a tous les niveaux de detail.
    pub fn write_map(&mut self, tile: shared::blocks::Tile, px: &[u8]) {
        self.sync();
        self.write_rect(tile, px, 2, 2);
    }

    /// Ecrit une image de `wt` tuiles sur `ht` dans l'atlas, a partir de la tuile `tile` (son coin haut-gauche).
    fn write_rect(&mut self, tile: shared::blocks::Tile, px: &[u8], wt: usize, ht: usize) {
        let tile = tile as usize;
        let k = self.atlas_k;
        let (tx, ty) = ((tile % 32) * TILE * k, (tile % 1024 / 32) * TILE * k);
        let (mut level, mut w, mut h) = (crate::texres::upscale(px, wt * TILE, ht * TILE, k), wt * TILE * k, ht * TILE * k);
        for mip in 0..mips_for(k) {
            if w == 0 || h == 0 {
                break;
            }
            let k = 1usize << mip;
            let origin = wgpu::Origin3d { x: (tx / k) as u32, y: (ty / k) as u32, z: (tile / 1024) as u32 };
            self.queue.write_texture(
                wgpu::ImageCopyTexture { texture: &self.atlas_tex, mip_level: mip, origin, aspect: wgpu::TextureAspect::All },
                &level,
                wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(h as u32) },
                wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
            );
            level = halve_rect(&level, w, h);
            w /= 2;
            h /= 2;
        }
    }

    /// Taille, en pixels, de l'image de la scene avant agrandissement.
    pub fn scene_size(&self) -> (u32, u32) {
        (((self.config.width as f32 * self.scale).round() as u32).max(1), ((self.config.height as f32 * self.scale).round() as u32).max(1))
    }

    /// n° 19 : le temps de travail de l'image qui vient d'etre faite (sans l'attente de la limite d'images).
    pub fn note_work(&mut self, secs: f32) {
        if let Some(occ) = self.occ.as_mut().filter(|o| o.eligible) {
            occ.tune.note(secs);
        }
    }

    /// C18 : la plus grande texture de la carte et son plus grand tampon (la taille des captures).
    pub fn limits(&self) -> (u32, u64) {
        let l = self.device.limits();
        (l.max_texture_dimension_2d, l.max_buffer_size)
    }

    /// Change la resolution a laquelle la scene est calculee ; l'interface reste a la resolution de la fenetre.
    pub fn set_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.25, 1.0);
        if self.pano.is_none() && (scale - self.scale).abs() > 1e-3 {
            self.sync();
            self.scale = scale;
            self.remake_targets();
        }
    }

    /// n° 72 : l'anticrenelage MSAA 4 x du terrain (sur ordinateur, quand la carte le permet).
    pub fn set_msaa(&mut self, on: bool) {
        let on = on && self.ms_pipes.is_some() && self.ctx.rich;
        // Une capture en cours garde le sien (voir `begin_shot`) ; il revient avec l'ecran.
        if on != self.ctx.msaa && self.pano.is_none() {
            self.sync();
            self.ctx.msaa = on;
            self.remake_targets();
        }
    }

    pub fn set_vsync(&mut self, on: bool) {
        let free = match std::env::var("EPICUBE_PRESENT").as_deref() {
            Ok("immediate") => wgpu::PresentMode::Immediate,
            Ok("mailbox") => wgpu::PresentMode::Mailbox,
            _ => wgpu::PresentMode::AutoNoVsync,
        };
        let mode = if on { wgpu::PresentMode::Fifo } else { free };
        if self.config.present_mode != mode {
            self.sync();
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// La taille de l'image que voit le jeu ; pendant une capture en tres haute definition, celle de la fenetre.
    pub fn size(&self) -> (f32, f32) {
        match self.pano.as_ref().and_then(|p| p.shown) {
            Some((w, h)) => (w as f32, h as f32),
            None => (self.config.width as f32, self.config.height as f32),
        }
    }

    /// Part de la resolution de la fenetre a laquelle tout est dessine (0,25 a 1) ; le systeme agrandit le reste.
    /// A 0,5 sur un ecran a haute densite, on dessine quatre fois moins de pixels.
    ///
    /// Sur macOS, c'est la surface d'affichage elle-meme qui rapetisse : le systeme l'etire a la taille
    /// de la fenetre, et l'on gagne aussi sur la presentation de l'image. Windows et Linux n'etirent pas
    /// une surface plus petite que sa fenetre : la, seule la scene 3D est calculee en petit, puis agrandie
    /// par le jeu, et l'interface reste a la resolution de l'ecran.
    /// `whole` : rapetisser la surface entiere (interface comprise), ce que seul macOS sait etirer.
    pub fn set_res(&mut self, res: f32, whole: bool) {
        let res = res.clamp(0.25, 1.0);
        let surface = if whole && cfg!(target_os = "macos") { res } else { 1.0 };
        if (surface - self.res).abs() > 1e-3 {
            self.sync();
            self.res = surface;
            let (w, h) = self.win;
            self.resize(w, h);
        }
        // La scene est calculee a `res` fois la fenetre : dans une surface deja rapetissee, il n'y a plus rien a reduire.
        self.set_scale((res / surface).min(1.0));
    }

    pub fn res(&self) -> f32 {
        self.res
    }

    /// `w`, `h` : taille de la fenetre en pixels de l'ecran.
    pub fn resize(&mut self, w: u32, h: u32) {
        self.sync();
        if w == 0 || h == 0 {
            return;
        }
        self.end_pano();
        self.win = (w, h);
        self.config.width = ((w as f32 * self.res).round() as u32).max(1);
        self.config.height = ((h as f32 * self.res).round() as u32).max(1);
        self.surface.configure(&self.device, &self.config);
        self.remake_targets();
    }

    /// G109 : les images suivantes se dessinent hors ecran, au carre de 4096 (ou moins selon la carte), sans
    /// l'interface ni la reduction de resolution : les vues d'un panorama.
    pub fn begin_pano(&mut self) {
        self.sync();
        if self.pano.is_some() {
            return;
        }
        let (side, factor) = pano_size(self.device.limits().max_texture_dimension_2d);
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("panorama"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let saved = (self.config.width, self.config.height, self.scale);
        self.config.width = side;
        self.config.height = side;
        self.scale = 1.0;
        self.remake_targets();
        self.pano = Some(Pano { tex, factor, saved, ui: false, shown: None, msaa: self.ctx.msaa });
    }

    /// C18 : la prochaine image se dessine hors ecran, a `w` x `h` pixels (la capture en tres haute definition,
    /// comme Fabrishot), avec l'interface (`ui`, agrandie avec l'image) ou sans. Le jeu continue de voir la taille de
    /// la fenetre. Faux si la carte n'a pas la memoire : rien ne change, la capture se fait a la taille de l'ecran.
    pub fn begin_shot(&mut self, (w, h): (u32, u32), ui: bool) -> bool {
        self.sync();
        if self.pano.is_some() || w == 0 || h == 0 {
            return false;
        }
        let (saved, msaa) = ((self.config.width, self.config.height, self.scale), self.ctx.msaa);
        self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("capture"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        (self.config.width, self.config.height, self.scale) = (w, h, 1.0);
        self.ctx.msaa = msaa && (w as u64 * h as u64) <= crate::shashin::MSAA_PIXELS;
        let targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
        let invalid = pollster::block_on(self.device.pop_error_scope());
        let full = pollster::block_on(self.device.pop_error_scope());
        if let Some(e) = invalid.or(full) {
            eprintln!("Capture de {w} x {h} impossible : {e}");
            (self.config.width, self.config.height, self.scale) = saved;
            self.ctx.msaa = msaa;
            return false;
        }
        self.targets = targets;
        self.eau_bind = None;
        self.pano = Some(Pano { tex, factor: 1, saved, ui, shown: Some((saved.0, saved.1)), msaa });
        true
    }

    /// G109 : le panorama (ou la capture) est fini : retour a l'ecran.
    pub fn end_pano(&mut self) {
        self.sync();
        if let Some(p) = self.pano.take() {
            (self.config.width, self.config.height, self.scale) = p.saved;
            self.ctx.msaa = p.msaa;
            self.remake_targets();
        }
    }

    /// Les captures enregistrees depuis la derniere fois (ou ratees), dans l'ordre.
    pub fn take_captured(&mut self) -> Option<(std::path::PathBuf, bool)> {
        self.saved_rx.try_recv().ok()
    }

    /// C18 : ecrit une image de la galerie des captures dans la page des images, a (x, y) ; la page nait a la
    /// premiere image.
    pub fn write_photo(&mut self, x: u32, y: u32, w: u32, h: u32, rgba: &[u8]) {
        use crate::shashin::SIDE;
        if w == 0 || h == 0 || x + w > SIDE || y + h > SIDE || rgba.len() < (w * h * 4) as usize {
            return;
        }
        self.sync();
        let (tex, _) = self.photos.get_or_insert_with(|| {
            let t = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("galerie"),
                size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            // Comme l'atlas, un tableau de couches (ici une seule) : le shader de l'interface lit la couche dans v.
            let v = t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
            (t, v)
        });
        self.queue.write_texture(
            wgpu::ImageCopyTexture { texture: tex, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
            &rgba[..(w * h * 4) as usize],
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }

    /// Envoie les lettres et les formes dessinees depuis la derniere image.
    pub fn ecrire_lettres(&mut self) {
        let Some((y, px)) = crate::lettres::a_envoyer() else { return };
        self.sync();
        let l = crate::lettres::PAGE as u32;
        let h = px.len() as u32 / l;
        self.queue.write_texture(
            wgpu::ImageCopyTexture { texture: &self.lettres_tex, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: y as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
            &px,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(l), rows_per_image: Some(h) },
            wgpu::Extent3d { width: l, height: h, depth_or_array_layers: 1 },
        );
    }

    /// C18 : la galerie est fermee : sa page des images est rendue.
    pub fn drop_photos(&mut self) {
        if self.photos.is_some() {
            self.sync();
            self.photos = None;
        }
    }

    pub fn in_pano(&self) -> bool {
        self.pano.is_some()
    }

    /// Loue la place d'une liste d'un maillage (0 : opaques, 1 : translucides) dans le tampon du terrain et l'y
    /// ecrit : ses sommets, ou (n° 2) un enregistrement par carre puis les sommets des carres gardes entiers. `n` :
    /// carres des blocs pleins, des faces decoupees, puis de ceux qui se voient des deux cotes.
    fn gpu_mesh(&mut self, key: (i32, i32), p: &Packed, list: usize, n: [u32; 3]) -> Option<GpuMesh> {
        let quads = p.quads(list) as u32;
        if quads == 0 {
            return None;
        }
        self.quad_room(quads);
        let full = &p.full[list];
        let len = if self.compact { quads as u64 + full.len() as u64 } else { quads as u64 * 4 };
        let vl = self.terrain_lease(len)?;
        if self.compact {
            self.terrain_v.write(&self.queue, vl, &p.rec[list]);
            self.terrain_v.write_at(&self.queue, vl.start + quads as u64, full);
        } else {
            self.terrain_v.write(&self.queue, vl, if list == 0 { &p.ov } else { &p.tv });
        }
        let origin = self.origin_slot(key, (vl.start + quads as u64) as i32);
        Some(GpuMesh { v: vl, ib: None, origin, base: self.base_of(vl), quads, nfull: full.len() as u32, n: n[0], nc: n[1], n2: n[2] })
    }

    /// Le sommet du premier carre d'une place : avec des enregistrements, 4 sommets par place.
    fn base_of(&self, l: crate::terrain::Lease) -> i32 {
        if self.compact {
            (l.start * 4) as i32
        } else {
            l.start as i32
        }
    }

    /// Les indices des carres vont jusqu'a `quads` carres.
    fn quad_room(&mut self, quads: u32) {
        if quads > self.quad_cap {
            // Un chunk tres charge : les indices des carres s'allongent.
            self.quad_cap = quads.next_power_of_two();
            self.quad_ib = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain : indices des carres"), contents: bytemuck::cast_slice(&quad_indices(self.quad_cap)), usage: wgpu::BufferUsages::INDEX });
        }
    }

    /// Une place dans le tampon du terrain ; s'il a grandi, les shaders le relisent la (n° 2).
    fn terrain_lease(&mut self, n: u64) -> Option<crate::terrain::Lease> {
        let cap = self.terrain_v.capacity();
        let l = self.terrain_v.lease(&self.device, &self.queue, n);
        if self.terrain_v.capacity() != cap || self.terrain_bind.is_none() {
            self.terrain_rebind();
        }
        l
    }

    /// Le groupe qui donne le tampon du terrain aux shaders (n° 2).
    fn terrain_rebind(&mut self) {
        if let Some(layout) = &self.terrain_layout {
            self.terrain_bind = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("terrain : enregistrements"),
                layout,
                entries: &[wgpu::BindGroupEntry { binding: 4, resource: self.terrain_v.buf.as_entire_binding() }],
            }));
        }
    }

    /// Une place pour les indices translucides de `quads` carres, dans l'ordre du maillage.
    fn trans_indices(&mut self, quads: u32) -> Option<crate::terrain::Lease> {
        let l = self.trans_ib.lease(&self.device, &self.queue, quads as u64 * 6)?;
        self.trans_ib.write(&self.queue, l, &quad_indices(quads));
        Some(l)
    }

    /// Une place pour le coin d'un chunk, et le debut des sommets entiers d'une liste (n° 2).
    fn origin_slot(&mut self, key: (i32, i32), fulls: i32) -> u32 {
        let slot = self.origins_free.pop().unwrap_or_else(|| {
            self.origins_next += 1;
            self.origins_next - 1
        });
        if slot >= self.origins_cap {
            let cap = self.origins_cap * 2;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : coins des chunks"), size: cap as u64 * ORIGIN_SIZE, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
            let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain : coins") });
            enc.copy_buffer_to_buffer(&self.origins, 0, &buf, 0, self.origins_cap as u64 * ORIGIN_SIZE);
            self.queue.submit(Some(enc.finish()));
            (self.origins, self.origins_cap) = (buf, cap);
        }
        self.queue.write_buffer(&self.origins, slot as u64 * ORIGIN_SIZE, bytemuck::cast_slice(&[key.0 * 16, key.1 * 16, fulls, 0]));
        slot
    }

    /// n° 4 de l'audit Horizon : le tampon du terrain se compacte. Les chunks qui partent laissent des trous ; quand
    /// ils font plus d'un huitieme du tampon, les maillages qui suivent le premier trou y glissent, 32 Mo par image au
    /// plus (recopies par la carte, par un tampon de passage). Le tampon n'a plus a grandir pour des places eparses.
    fn compact_terrain(&mut self) {
        const BUDGET: u64 = 32 << 20;
        let stride = self.terrain_v.stride();
        let holes = self.terrain_v.holes();
        if holes * stride < 4 << 20 || holes < self.terrain_v.capacity() / 8 {
            return;
        }
        // Quel maillage commence ou : les chunks dessines et ceux qui s'effacent.
        let mut by_start: HashMap<u64, ((i32, i32), bool, usize)> = HashMap::new();
        for (k, m) in &self.meshes {
            for (list, g) in [&m.opaque, &m.trans].into_iter().enumerate() {
                if let Some(g) = g {
                    by_start.insert(g.v.start, (*k, false, list));
                }
            }
        }
        for (k, (m, _)) in &self.leaving {
            for (list, g) in [&m.opaque, &m.trans].into_iter().enumerate() {
                if let Some(g) = g {
                    by_start.insert(g.v.start, (*k, true, list));
                }
            }
        }
        let scratch = self.compact_scratch.get_or_insert_with(|| {
            self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : passage du compactage"), size: BUDGET, usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        });
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain : compactage") });
        let mut moved = 0u64;
        while let Some(next) = self.terrain_v.after_first_hole() {
            let Some(&(key, leaving, list)) = by_start.get(&next) else { break };
            let mesh = if leaving { self.leaving.get_mut(&key).map(|(m, _)| m) } else { self.meshes.get_mut(&key) };
            let Some(g) = mesh.and_then(|m| if list == 0 { m.opaque.as_mut() } else { m.trans.as_mut() }) else { break };
            let bytes = g.v.len * stride;
            if moved + bytes > BUDGET {
                break;
            }
            let old = g.v;
            let new = self.terrain_v.slide_down(old);
            enc.copy_buffer_to_buffer(&self.terrain_v.buf, old.start * stride, scratch, 0, bytes);
            enc.copy_buffer_to_buffer(scratch, 0, &self.terrain_v.buf, new.start * stride, bytes);
            g.v = new;
            g.base = if self.compact { (new.start * 4) as i32 } else { new.start as i32 };
            self.queue.write_buffer(&self.origins, g.origin as u64 * ORIGIN_SIZE, bytemuck::cast_slice(&[key.0 * 16, key.1 * 16, (new.start + g.quads as u64) as i32, 0]));
            moved += bytes;
        }
        if moved > 0 {
            self.queue.submit(Some(enc.finish()));
        }
    }

    /// Rend la place d'un maillage.
    fn free_mesh(&mut self, m: ChunkMesh) {
        for g in [m.opaque, m.trans].into_iter().flatten() {
            self.free_gpu(g);
        }
    }

    fn free_gpu(&mut self, g: GpuMesh) {
        self.terrain_v.release(g.v);
        if let Some(ib) = g.ib {
            self.trans_ib.release(ib);
        }
        self.origins_free.push(g.origin);
    }

    /// Le chunk n'est plus dessine (il s'est decharge).
    pub fn remove_mesh(&mut self, key: (i32, i32)) {
        self.sync();
        if let Some(m) = self.meshes.remove(&key) {
            // n° 50, comme Horizon : sur le terrain lointain, il s'efface en trame (le terrain lointain revient dessous
            // tout de suite).
            if self.far_on && self.fade_secs > 0.0 {
                if let Some((old, _)) = self.leaving.insert(key, (m, self.t0.elapsed().as_secs_f32())) {
                    self.free_mesh(old);
                }
            } else {
                self.free_mesh(m);
            }
            self.mesh_drops += 1;
        }
    }

    /// Les chunks qui ont fini de s'effacer (ou tous, sans terrain lointain).
    fn drop_leaving(&mut self, all: bool) {
        if self.leaving.is_empty() {
            return;
        }
        let now = self.t0.elapsed().as_secs_f32();
        let fade = self.fade_secs;
        let done: Vec<(i32, i32)> = self.leaving.iter().filter(|(_, (_, t))| all || now - t >= fade).map(|(k, _)| *k).collect();
        for k in done {
            if let Some((m, _)) = self.leaving.remove(&k) {
                self.free_mesh(m);
            }
        }
    }

    /// Plus aucun chunk (on quitte la partie, ou le monde change).
    /// Refait les images de la scene a sa taille. n° 33 de l'audit Horizon : si la memoire de la carte est pleine, les
    /// effets lourds (halo, rayons, nuages en volume, eau profonde) sautent au lieu de faire planter le jeu.
    fn remake_targets(&mut self) {
        self.eau_bind = None;
        self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let t = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
        if pollster::block_on(self.device.pop_error_scope()).is_some() && self.ctx.rich {
            eprintln!("Memoire graphique pleine : les effets lourds sont coupes.");
            drop(t);
            (self.ctx.rich, self.rich) = (false, false);
            self.targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
        } else {
            self.targets = t;
        }
    }

    /// n° 45 a 54 : le terrain lointain de cette image : `wish` None quand il n'y en a pas (reglage, dimension,
    /// menu) ; `origin` : le coin de l'affichage, en blocs du monde ; `eye` : la camera (affichage) ; `vp` : sa vue
    /// (les tuiles hors du champ ne se dessinent pas).
    pub fn far_frame(&mut self, wish: Option<crate::lointain::Wish>, origin: [i32; 2], eye: [f32; 3], vp: glam::Mat4) {
        self.far_on = wish.is_some();
        self.far_draw.0.clear();
        self.far_draw.1.clear();
        if self.far_bind.is_none() {
            self.far_rebind();
        }
        let Some(mut w) = wish.filter(|_| self.far_bind.is_some()) else {
            if self.far.clear() || !self.far_tiles.is_empty() {
                self.far_forget();
            }
            return;
        };
        if self.integrated {
            w.detail = 0.5;
        }
        let view = w.view;
        if self.far.update(&w) {
            self.far_forget();
        }
        // Les tuiles faites, quelques Mo par image ; une tuile refaite (des vrais chunks) remplace l'ancienne.
        let (mut n, mut bytes) = (0, 0usize);
        for r in &self.far.ready {
            n += 1;
            bytes += (r.mesh.solid.len() + r.mesh.water.len()) * std::mem::size_of::<crate::lointain::FarQuad>();
            if bytes > 4 << 20 {
                break;
            }
        }
        let batch: Vec<crate::lointain::Ready> = self.far.ready.drain(..n).collect();
        for r in batch {
            self.far_upload(r);
        }
        // Pas plus de 2 000 tuiles gardees en plus de celles qu'on dessine (au moins 6 000 en tout) : les plus
        // lointaines qu'on ne dessine pas partent, par paquets (le tri coute : pas a chaque image).
        let extra = self.far_tiles.len().saturating_sub(self.far.draw.len().max(4000) + 2000);
        let extra = if extra >= 256 { extra } else { 0 };
        for k in self.far.evict(extra) {
            if let Some(t) = self.far_tiles.remove(&k) {
                self.far_free(t);
            }
        }
        // Les vrais chunks dessines : la grille ou le terrain lointain s'efface.
        if self.near_at != (self.uploads, self.mesh_drops) {
            self.near_at = (self.uploads, self.mesh_drops);
            let g = NEAR_GRID as i32;
            let mut grid = vec![0u8; (NEAR_GRID * NEAR_GRID) as usize];
            for &(cx, cz) in self.meshes.keys() {
                grid[(cz.rem_euclid(g) * g + cx.rem_euclid(g)) as usize] = 255;
            }
            if let Some(tex) = &self.near_tex {
                self.queue.write_texture(
                    wgpu::ImageCopyTexture { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    &grid,
                    wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(NEAR_GRID), rows_per_image: Some(NEAR_GRID) },
                    wgpu::Extent3d { width: NEAR_GRID, height: NEAR_GRID, depth_or_array_layers: 1 },
                );
            }
        }
        // Les anciennes des tuiles reprises partent quand les nouvelles sont entieres.
        let now = std::time::Instant::now();
        if self.far_prev.iter().any(|(_, t)| now.saturating_duration_since(*t) >= crate::lointain::FADE) {
            let (gone, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.far_prev).into_iter().partition(|(_, t)| now.saturating_duration_since(*t) >= crate::lointain::FADE);
            self.far_prev = keep;
            for (t, _) in gone {
                self.far_free(t);
            }
        }
        let pc = [(eye[0] / 16.0).floor() as i32, (eye[2] / 16.0).floor() as i32];
        if let Some(fu) = &self.far_u {
            let data: [i32; 8] = [origin[0], origin[1], 0, 0, pc[0], pc[1], view + 1, 1];
            self.queue.write_buffer(fu, 0, bytemuck::cast_slice(&data));
        }
        // La liste de ce qui se dessine, rangee par place dans la carte (les plages se suivent, sans tri ni hachage a
        // chaque image) : refaite quand les tuiles, ce qu'on dessine ou les vrais chunks changent.
        let sig = (self.far_gen, self.far.version, self.near_at, origin, self.fading_sig);
        if self.far_list_at != Some(sig) {
            self.far_list_at = Some(sig);
            self.far_list.clear();
            // n° 50 : celles qui apparaissent, celles qui partent le temps du fondu, et les anciennes d'une tuile
            // reprise, entieres dessous.
            let tiles = self.far.draw.iter().chain(self.far.leaving.keys()).filter_map(|k| self.far_tiles.get(k).map(|t| (true, t)));
            for (fades, t) in tiles.chain(self.far_prev.iter().map(|(t, _)| (false, t))) {
                let k = &t.key;
                let [ox, oz] = k.origin();
                let (x0, z0) = (ox - origin[0] as i64, oz - origin[1] as i64);
                // Une tuile toute entiere sous les vrais chunks ne se dessine pas.
                let covered = k.level <= 1 && {
                    let n = 1 << k.level;
                    let (cx, cz) = ((x0 / 16) as i32, (z0 / 16) as i32);
                    // Un chunk qui apparait encore laisse voir la tuile (n° 50).
                    let now_s = self.t0.elapsed().as_secs_f32();
                    (0..n * n).all(|i| self.meshes.get(&(cx + i % n, cz + i / n)).is_some_and(|m| now_s - m.born >= self.fade_secs))
                };
                if covered {
                    continue;
                }
                let size = k.size() as f32;
                self.far_list.push(FarItem { key: fades.then_some(*k), lo: [x0 as f32, t.y.0 as f32, z0 as f32], hi: [x0 as f32 + size, t.y.1 as f32 + 1.0, z0 as f32 + size], slot: t.slot, solid: t.solid.0, faces: t.faces, water: t.water });
            }
            self.far_list.sort_unstable_by_key(|it| it.solid);
            let list = &self.far_list;
            self.far_water_order = (0..list.len() as u32).filter(|&i| list[i as usize].water.1 > 0).collect();
            self.far_water_order.sort_unstable_by_key(|&i| list[i as usize].water.0);
        }
        // Dans le champ de la camera ; seules les directions tournees vers elle (une face +x ne se voit que de plus
        // loin en x qu'elle).
        let planes = [vp.row(3) + vp.row(0), vp.row(3) - vp.row(0), vp.row(3) + vp.row(1), vp.row(3) - vp.row(1)];
        for d in self.far_slot_data.iter_mut() {
            d[3] = 0;
        }
        let fading = self.far.fading();
        let mut seen_list = std::mem::take(&mut self.far_seen);
        seen_list.clear();
        seen_list.resize(self.far_list.len(), false);
        let mut solid: Vec<(u32, u32)> = Vec::with_capacity(self.far_list.len() * 2);
        for (i, it) in self.far_list.iter().enumerate() {
            let (lo, hi) = (it.lo, it.hi);
            let seen = planes.iter().all(|p| {
                let v = glam::Vec3::new(if p.x > 0.0 { hi[0] } else { lo[0] }, if p.y > 0.0 { hi[1] } else { lo[1] }, if p.z > 0.0 { hi[2] } else { lo[2] });
                p.x * v.x + p.y * v.y + p.z * v.z + p.w >= 0.0
            });
            if !seen {
                continue;
            }
            seen_list[i] = true;
            // 1 + son fondu (`lointain::Far::fade`).
            let fade = match it.key {
                Some(k) if fading => self.far.fade(k, now),
                _ => 0,
            };
            if let Some(d) = self.far_slot_data.get_mut(it.slot as usize) {
                d[3] = 1 + fade as i32;
            }
            let mut at = it.solid;
            for (f, &face) in crate::lointain::FACE_ORDER.iter().enumerate() {
                let n = it.faces[f];
                let toward = match face {
                    0 => eye[0] > lo[0],
                    1 => eye[0] < hi[0],
                    2 => eye[1] > lo[1],
                    3 => eye[1] < hi[1],
                    4 => eye[2] > lo[2],
                    _ => eye[2] < hi[2],
                };
                if toward && n > 0 {
                    solid.push((at, n));
                }
                at += n;
            }
        }
        let water: Vec<(u32, u32)> = self.far_water_order.iter().filter(|&&i| seen_list[i as usize]).map(|&i| self.far_list[i as usize].water).collect();
        self.far_seen = seen_list;
        self.far_draw = (far_runs(solid), far_runs(water));
        // Les appels, par paquets de `FAR_BATCH` quads : le sommet n° 4 x quad + coin (5 mots par appel, comme
        // `DrawIndexedIndirectArgs`).
        self.far_cmds.clear();
        for (k, runs) in [&self.far_draw.0, &self.far_draw.1].into_iter().enumerate() {
            for &(s, e) in runs {
                let mut q = s;
                while q < e {
                    let n = (e - q).min(FAR_BATCH);
                    self.far_cmds.extend_from_slice(&[n * 6, 1, 0, q * 4, 0]);
                    q += n;
                }
            }
            if k == 0 {
                self.far_cmd_n.0 = (self.far_cmds.len() / 5) as u32;
            }
        }
        self.far_cmd_n.1 = (self.far_cmds.len() / 5) as u32;
        if self.multi_draw && !self.far_cmds.is_empty() {
            let size = (self.far_cmds.len() * 4) as u64;
            if self.far_cmd.as_ref().map_or(true, |b| b.size() < size) {
                self.far_cmd = Some(self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain lointain : appels"), size: size.next_power_of_two().max(4096), usage: wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
            }
            if let Some(b) = &self.far_cmd {
                self.queue.write_buffer(b, 0, bytemuck::cast_slice(&self.far_cmds));
            }
        }
        if let Some(buf) = &self.far_slots {
            let n = self.far_slot_data.len().max(self.far_slots_sent);
            self.far_slots_sent = self.far_slot_data.len();
            if n > 0 {
                let mut data = self.far_slot_data.clone();
                data.resize(n, [0; 4]);
                self.queue.write_buffer(buf, 0, bytemuck::cast_slice(&data));
            }
        }
    }

    /// Envoie une tuile faite a la carte (a la place de l'ancienne). Faux s'il n'y a plus de place.
    fn far_upload(&mut self, r: crate::lointain::Ready) -> bool {
        if let Some(old) = self.far_tiles.remove(&r.key) {
            // Dessinee : l'ancienne reste entiere dessous le temps que la nouvelle apparaisse (n° 50).
            if self.far.draw.contains(&r.key) && self.far_prev.len() < 512 {
                self.far_prev.push((old, std::time::Instant::now()));
                self.far.restart(r.key);
            } else {
                self.far_free(old);
            }
        }
        let (ns, nw) = (r.mesh.solid.len() as u32, r.mesh.water.len() as u32);
        let mut tries = 0;
        let (s, wa, slot) = loop {
            let (Some(sa), Some(wb)) = (self.far_solid.as_mut(), self.far_water.as_mut()) else { return false };
            let a = sa.alloc(ns);
            let b = wb.alloc(nw);
            let slot = self.far_slot_free.last().copied().or_else(|| ((self.far_slot_data.len() as u32) < FAR_SLOTS).then_some(self.far_slot_data.len() as u32));
            if let (Some(a), Some(b), Some(slot)) = (a, b, slot) {
                break (a, b, slot);
            }
            if let Some(a) = a {
                sa.release(a, ns);
            }
            if let Some(b) = b {
                wb.release(b, nw);
            }
            // Plus de place : les tuiles les plus lointaines qu'on ne dessine pas partent ; s'il n'y en a pas, la
            // place double.
            let gone = self.far.evict(256);
            tries += 1;
            if gone.is_empty() {
                let (dev, q, max) = (&self.device, &self.queue, self.far_max);
                let grown = match (a, b, self.far_solid.as_mut(), self.far_water.as_mut()) {
                    (None, _, Some(sa), _) => sa.grow(dev, q, ns, max),
                    (_, None, _, Some(wb)) => wb.grow(dev, q, nw, max / 4),
                    _ => false,
                };
                if grown {
                    self.far_rebind();
                }
                if !grown || tries > 16 {
                    if !self.far_full {
                        self.far_full = true;
                        eprintln!("Terrain lointain : la carte graphique est pleine ({:.0} Mo) ; les tuiles en trop attendront", self.far_bytes() as f64 / 1e6);
                    }
                    return false;
                }
                continue;
            }
            for k in gone {
                if let Some(t) = self.far_tiles.remove(&k) {
                    self.far_free(t);
                }
            }
        };
        if self.far_slot_free.last() == Some(&slot) {
            self.far_slot_free.pop();
        } else {
            self.far_slot_data.push([0; 4]);
        }
        let [ox, oz] = r.key.origin();
        let clamp = |v: i64| v.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        self.far_slot_data[slot as usize] = [clamp(ox), clamp(oz), r.key.level as i32, 0];
        let size = std::mem::size_of::<crate::lointain::FarQuad>() as u64;
        let mut m = r.mesh;
        for q in m.solid.iter_mut().chain(m.water.iter_mut()) {
            q.slot = slot;
        }
        if let (Some(sa), Some(wb)) = (&self.far_solid, &self.far_water) {
            if ns > 0 {
                self.queue.write_buffer(&sa.buf, s as u64 * size, bytemuck::cast_slice(&m.solid));
            }
            if nw > 0 {
                self.queue.write_buffer(&wb.buf, wa as u64 * size, bytemuck::cast_slice(&m.water));
            }
        }
        self.far_tiles.insert(r.key, FarTile { key: r.key, slot, solid: (s, ns), water: (wa, nw), y: m.y, faces: m.faces });
        self.far.have.insert(r.key, r.detailed);
        self.far.dirty = true;
        self.far_gen += 1;
        true
    }

    /// Refait les groupes du terrain lointain (au debut, et quand une de ses places a grandi : nouveau tampon).
    fn far_rebind(&mut self) {
        let (Some(layout), Some(slots), Some(fu), Some(view), Some(sa), Some(wa)) = (&self.far_layout, &self.far_slots, &self.far_u, &self.near_view, &self.far_solid, &self.far_water) else { return };
        let make = |quads: &wgpu::Buffer| {
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("terrain lointain"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: slots.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: fu.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 3, resource: quads.as_entire_binding() },
                ],
            })
        };
        self.far_bind = Some([make(&sa.buf), make(&wa.buf)]);
    }

    /// Rend la place d'une tuile lointaine. Ses quads sont effaces (tout a zero : un quad sans surface) : une plage
    /// libre peut se trouver dans une plage dessinee (`far_runs`), et sa place reprise par une autre tuile.
    fn far_free(&mut self, t: FarTile) {
        let size = std::mem::size_of::<crate::lointain::FarQuad>();
        for (arena, (start, n)) in [(&mut self.far_solid, t.solid), (&mut self.far_water, t.water)] {
            if let Some(a) = arena.as_mut().filter(|_| n > 0) {
                self.queue.write_buffer(&a.buf, start as u64 * size as u64, &vec![0u8; n as usize * size]);
                a.release(start, n);
            }
        }
        if let Some(d) = self.far_slot_data.get_mut(t.slot as usize) {
            *d = [0; 4];
        }
        self.far_slot_free.push(t.slot);
        self.far_gen += 1;
    }

    /// Oublie tout le terrain lointain de la carte (le monde a change).
    fn far_forget(&mut self) {
        let mut all: Vec<FarTile> = self.far_tiles.drain().map(|(_, t)| t).collect();
        all.extend(self.far_prev.drain(..).map(|(t, _)| t));
        for t in all {
            self.far_free(t);
        }
        self.far.have.clear();
        self.far.dirty = true;
    }

    /// n° 109 : la memoire du terrain lointain dans la carte (ses quads).
    pub fn far_bytes(&self) -> u64 {
        let q = std::mem::size_of::<crate::lointain::FarQuad>() as u64;
        self.far_solid.as_ref().map_or(0, |a| a.used() as u64 * q) + self.far_water.as_ref().map_or(0, |a| a.used() as u64 * q)
    }

    /// Le rayon (en chunks, au plus `max`) du disque autour du chunk `c` dont tous les chunks sont dessines : le
    /// terrain lointain commence la. Refait seulement quand des chunks arrivent ou partent.
    pub fn meshed_radius(&mut self, c: (i32, i32), max: i32) -> i32 {
        let at = (self.uploads, self.mesh_drops, c, max);
        if let Some((k, r)) = self.meshed_at.filter(|m| m.0 == at) {
            let _ = k;
            return r;
        }
        let mut hole = (max + 1) * (max + 1);
        for dz in -max..=max {
            for dx in -max..=max {
                let d2 = dx * dx + dz * dz;
                if d2 < hole && !self.meshes.contains_key(&(c.0 + dx, c.1 + dz)) {
                    hole = d2;
                }
            }
        }
        // Le plus grand rayon entier dont le disque n'a pas de trou.
        let mut r = 0;
        while (r + 1) * (r + 1) < hole && r < max {
            r += 1;
        }
        self.meshed_at = Some((at, r));
        r
    }

    /// Les tuiles lointaines dans la carte, et les quads dessines cette image (pour le banc d'essai).
    pub fn far_stats(&self) -> (usize, u32, usize) {
        (self.far_tiles.len(), self.far_draw.0.iter().chain(&self.far_draw.1).map(|r| r.1 - r.0).sum(), self.far_draw.0.len() + self.far_draw.1.len())
    }

    fn draw_far<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let Some([bind_solid, bind_water]) = &self.far_bind else { return };
        if self.far_draw.0.is_empty() && self.far_draw.1.is_empty() {
            return;
        }
        let (solid, water) = match self.ms() {
            Some(m) => (m.far.as_ref(), m.far_water.as_ref()),
            None => (self.pipe_far.as_ref(), self.pipe_far_water.as_ref()),
        };
        // Comme Horizon : pas une instance par quad (des groupes de 4 sommets occupent mal la carte), mais des
        // paquets de quads lus dans le tampon par le shader : le sommet n° `4 x quad + coin`.
        pass.set_index_buffer(self.far_ib.slice(..), wgpu::IndexFormat::Uint32);
        let (ns, n) = self.far_cmd_n;
        let stride = std::mem::size_of::<wgpu::util::DrawIndexedIndirectArgs>() as u64;
        for (pipe, bind, range) in [(solid, bind_solid, 0..ns), (water, bind_water, ns..n)] {
            let Some(pipe) = pipe else { continue };
            if range.is_empty() {
                continue;
            }
            pass.set_pipeline(pipe);
            pass.set_bind_group(2, bind, &[]);
            match (&self.far_cmd, self.multi_draw) {
                // Tous les appels d'un coup, lus par la carte.
                (Some(buf), true) => pass.multi_draw_indexed_indirect(buf, range.start as u64 * stride, range.len() as u32),
                _ => {
                    for c in self.far_cmds[range.start as usize * 5..range.end as usize * 5].chunks_exact(5) {
                        pass.draw_indexed(0..c[0], c[3] as i32, 0..1);
                    }
                }
            }
        }
    }

    /// Lot S6 du plan de la Terre : l'horizon de cette image, None hors de la Terre. `a_jour` dit si les cubes de la
    /// surface d'un chunk sont tous la : l'horizon s'y efface alors, sinon il reste derriere.
    pub fn horizon_frame(&mut self, vue: Option<crate::horizon::Vue>, a_jour: impl Fn((i32, i32)) -> bool) {
        if vue.is_none() && self.horizon.is_none() {
            return;
        }
        let Some(grille) = &self.near_tex else { return };
        // Sans copie de la scene, l'eau se dessine avec elle.
        let vue = vue.map(|v| crate::horizon::Vue { mer: v.mer && self.targets.depth_copy.is_some(), ..v });
        if self.horizon.is_none() {
            self.horizon = Some(Box::new(crate::horizon::Horizon::new(&crate::horizon::Moteur {
                device: &self.device,
                queue: &self.queue,
                scene: &self.layout,
                deja: &self.ctx.scene_layout,
                format: self.config.format,
                profondeur: DEPTH_FORMAT,
                quatre: self.ms_pipes.is_some(),
                vrais_chunks: grille,
                cache: None,
            })));
            self.eau_bind = None;
        }
        if vue.is_some() {
            let mut couverts: Vec<(i32, i32)> = self.meshes.keys().copied().filter(|k| a_jour(*k)).collect();
            couverts.sort_unstable();
            if couverts != self.couverts {
                let g = NEAR_GRID as i32;
                let mut grid = vec![0u8; (NEAR_GRID * NEAR_GRID) as usize];
                for &(cx, cz) in &couverts {
                    grid[(cz.rem_euclid(g) * g + cx.rem_euclid(g)) as usize] = 255;
                }
                if let Some(tex) = &self.near_tex {
                    self.queue.write_texture(
                        wgpu::ImageCopyTexture { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                        &grid,
                        wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(NEAR_GRID), rows_per_image: Some(NEAR_GRID) },
                        wgpu::Extent3d { width: NEAR_GRID, height: NEAR_GRID, depth_or_array_layers: 1 },
                    );
                }
                self.couverts = couverts;
            }
            // Le terrain lointain des pays refera la sienne a son retour.
            self.near_at = (u64::MAX as _, self.near_at.1);
        }
        self.horizon.as_mut().unwrap().image(&self.device, &self.queue, vue);
    }

    pub fn clear_meshes(&mut self) {
        self.sync();
        self.meshes.clear();
        self.leaving.clear();
        self.mesh_drops += 1;
        self.terrain_v.clear();
        self.trans_ib.clear();
        self.origins_free.clear();
        self.origins_next = 0;
        self.cave = None;
    }

    /// Ce que le terrain occupe dans la carte graphique (octets loues, octets reserves).
    pub fn terrain_bytes(&self) -> (u64, u64) {
        let v = std::mem::size_of::<TVtx>() as u64;
        (self.terrain_v.used() * v, self.terrain_v.capacity() * v + self.quad_cap as u64 * 24)
    }

    /// n° 2 : les carres du terrain dans la carte, et combien gardent leurs quatre sommets.
    pub fn terrain_faces(&self) -> (u64, u64) {
        let gs = self.meshes.values().flat_map(|m| [m.opaque.as_ref(), m.trans.as_ref()]).flatten();
        gs.fold((0, 0), |(q, f), g| (q + g.quads as u64, f + g.nfull as u64 / 4))
    }

    /// Dessine les appels `range` de `cmds` (deja copies dans `cmd_buf`) : en un seul appel si la carte sait les
    /// enchainer, un par un sinon.
    /// La passe de la scene : `clear` la commence (avec la couleur du fond), sinon elle reprend ce qui est dessine.
    fn scene_pass<'e>(&'e self, enc: &'e mut wgpu::CommandEncoder, clear: Option<wgpu::Color>) -> wgpu::RenderPass<'e> {
        // n° 72 : en MSAA, on dessine dans les images a quatre echantillons, ramenees a un dans l'image de la scene a
        // la fin de chaque passe.
        let ms = self.targets.ms.as_ref().filter(|_| self.ms_pipes.is_some());
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: ms.map_or(&self.targets.color, |m| &m.color),
                resolve_target: ms.map(|_| &self.targets.color),
                ops: wgpu::Operations { load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: ms.map_or(&self.targets.depth, |m| &m.depth),
                depth_ops: Some(wgpu::Operations { load: if clear.is_some() { wgpu::LoadOp::Clear(0.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_bind_group(1, &self.targets.scene_bind, &[]);
        pass
    }

    /// n° 72 : les pipelines a quatre echantillons, quand la scene l'est.
    fn ms(&self) -> Option<&MsPipes> {
        self.ms_pipes.as_ref().filter(|_| self.targets.ms.is_some())
    }

    /// n° 72 : en MSAA, la profondeur de la scene ramenee a un echantillon par pixel (le plus proche), dans
    /// `targets.depth` : la pyramide d'occlusion, l'eau profonde, les effets et les contours la lisent.
    fn resolve_depth(&self, enc: &mut wgpu::CommandEncoder) {
        let (Some(mt), Some(mp)) = (self.targets.ms.as_ref(), self.ms_pipes.as_ref()) else { return };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("recopie de la profondeur"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.targets.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&mp.depth);
        pass.set_bind_group(0, &mt.bind, &[]);
        pass.draw(0..3, 0..1);
    }

    fn draw_kind<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cmds: &[wgpu::util::DrawIndexedIndirectArgs], range: std::ops::Range<usize>) {
        self.draw_kind_with(pass, cmds, range, &self.quad_ib);
    }

    /// Comme `draw_kind`, avec ces indices-la (ceux des translucides).
    fn draw_kind_with<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cmds: &[wgpu::util::DrawIndexedIndirectArgs], range: std::ops::Range<usize>, ib: &'a wgpu::Buffer) {
        if range.is_empty() {
            return;
        }
        if self.compact {
            let Some(b) = &self.terrain_bind else { return };
            pass.set_bind_group(2, b, &[]);
            pass.set_vertex_buffer(0, self.origins.slice(..));
        } else {
            pass.set_vertex_buffer(0, self.terrain_v.buf.slice(..));
            pass.set_vertex_buffer(1, self.origins.slice(..));
        }
        pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
        if self.multi_draw {
            pass.multi_draw_indexed_indirect(&self.cmd_buf.buf, (range.start * std::mem::size_of::<wgpu::util::DrawIndexedIndirectArgs>()) as u64, range.len() as u32);
        } else {
            for c in &cmds[range] {
                pass.draw_indexed(c.first_index..c.first_index + c.index_count, c.base_vertex, c.first_instance..c.first_instance + 1);
            }
        }
    }

    pub fn upload(&mut self, key: (i32, i32), m: &MeshData) {
        self.sync();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for v in m.ov.iter().chain(m.tv.iter()) {
            lo = lo.min(v.pos[1]);
            hi = hi.max(v.pos[1]);
        }
        // Un chunk remaille (un bloc qui change) ne refait pas son fondu ; un chunk qui revient pendant qu'il s'efface
        // le refait.
        if let Some((m, _)) = self.leaving.remove(&key) {
            self.free_mesh(m);
        }
        let born = self.meshes.get(&key).map_or(self.t0.elapsed().as_secs_f32(), |m| m.born);
        if let Some(old) = self.meshes.remove(&key) {
            self.free_mesh(old);
        }
        let made;
        let p = match &m.packed {
            Some(p) => p,
            None => {
                made = pack(m, key.0 as f32 * 16.0, key.1 as f32 * 16.0);
                &made
            }
        };
        let (opaque, mut trans) = (self.gpu_mesh(key, p, 0, p.n), self.gpu_mesh(key, p, 1, [0; 3]));
        // Plus de place dans la carte (tres grandes distances de vue) : le chunk n'est pas garde, le terrain lointain
        // le remplace.
        if (opaque.is_none() && p.quads(0) > 0) || (trans.is_none() && p.quads(1) > 0) {
            for g in [opaque, trans].into_iter().flatten() {
                self.free_gpu(g);
            }
            self.mesh_drops += 1;
            return;
        }
        if let Some(t) = trans.as_mut() {
            t.ib = self.trans_indices(p.quads(1) as u32);
        }
        let mesh = ChunkMesh { opaque, trans, lo, hi, born, marks: p.marks, links: m.links, splices: 0, centers: kept_centers(&p.tc, p.flat), sorted: None, flat: p.flat };
        self.uploads += 1;
        self.meshes.insert(key, mesh);
    }

    /// Remplace les tranches `mask` du maillage du chunk par celles de `m` (n° 90 et 93) : le reste est recopie
    /// d'une place a l'autre dans la carte graphique, sans repasser par le processeur. Renvoie vrai quand le chunk
    /// gagnerait a etre refait en entier (n° 2 : les sommets entiers des tranches remplacees s'accumulent).
    pub fn upload_sections(&mut self, key: (i32, i32), m: &MeshData, mask: u32) -> bool {
        let mask = mask & crate::mesh::ALL_SECTIONS;
        if mask == crate::mesh::ALL_SECTIONS || !self.meshes.contains_key(&key) {
            self.upload(key, m);
            return false;
        }
        self.sync();
        let made;
        let p = match &m.packed {
            Some(p) => p,
            None => {
                made = pack(m, key.0 as f32 * 16.0, key.1 as f32 * 16.0);
                &made
            }
        };
        let Some(old) = self.meshes.remove(&key) else { return false };
        let (marks, segs) = splice_plan(&old.marks, p, mask);
        let t = list_totals(&marks);
        let new_n = [t[0], t[1], t[2]];
        let totals = [new_n.iter().sum::<u32>(), t[3]];
        self.quad_room(totals[0].max(totals[1]));
        // Une place par carre (n° 2 : son enregistrement), 4 sinon ; puis, avec les enregistrements, les sommets
        // entiers de l'ancien maillage, tous (ses carres gardes y renvoient), et ceux des nouvelles tranches.
        let compact = self.compact;
        let per = if compact { 1 } else { 4 };
        let olds = [old.opaque.as_ref(), old.trans.as_ref()];
        let old_full = olds.map(|g| if compact { g.map_or(0, |g| g.nfull) } else { 0 });
        let new_full = [0, 1].map(|l| if compact { p.full[l].len() as u32 } else { 0 });
        // Les places d'abord (le tampon peut grandir), puis les ecritures et les copies dans le tampon du moment.
        let leases: [Option<crate::terrain::Lease>; 2] = std::array::from_fn(|l| (totals[l] > 0).then(|| self.terrain_lease(totals[l] as u64 * per + (old_full[l] + new_full[l]) as u64)).flatten());
        let stride = std::mem::size_of::<TVtx>() as u64;
        let need: u64 = segs.iter().flatten().filter(|g| g.1).map(|g| g.3 as u64 * per * stride).sum::<u64>() + old_full.iter().map(|&n| n as u64 * stride).sum::<u64>();
        if need > self.splice_tmp.as_ref().map_or(0, |b| b.size()) {
            self.splice_tmp = Some(self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : tranches recopiees"), size: need.next_power_of_two(), usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        }
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain : tranches") });
        let mut back = Vec::new();
        let mut at = 0u64;
        for list in 0..2 {
            let Some(l) = leases[list] else { continue };
            let old = olds[list].map(|g| (g.v.start, g.quads, g.nfull));
            let (rec, verts) = if list == 0 { (&p.rec[0], &p.ov) } else { (&p.rec[1], &p.tv) };
            for op in splice_list(old, l.start, totals[list], &segs[list], compact, rec, verts, &p.full[list]) {
                match op {
                    SpliceOp::Copy { from, to, len } => {
                        let Some(tmp) = &self.splice_tmp else { continue };
                        enc.copy_buffer_to_buffer(&self.terrain_v.buf, from * stride, tmp, at, len * stride);
                        back.push((at, to * stride, len * stride));
                        at += len * stride;
                    }
                    SpliceOp::Write { to, data } => self.terrain_v.write_at(&self.queue, to, &data),
                }
            }
        }
        if let Some(tmp) = &self.splice_tmp {
            for (from, to, len) in back {
                enc.copy_buffer_to_buffer(tmp, from, &self.terrain_v.buf, to, len);
            }
        }
        self.queue.submit(Some(enc.finish()));
        let (mut lo, mut hi) = (old.lo, old.hi);
        for v in m.ov.iter().chain(m.tv.iter()) {
            lo = lo.min(v.pos[1]);
            hi = hi.max(v.pos[1]);
        }
        let mut links = old.links;
        for (s, l) in links.iter_mut().enumerate() {
            if mask >> s & 1 == 1 {
                *l = m.links[s];
            }
        }
        let mut gpu: [Option<GpuMesh>; 2] = [None, None];
        for list in 0..2 {
            let Some(v) = leases[list] else { continue };
            let origin = self.origin_slot(key, (v.start + totals[list] as u64) as i32);
            let ib = if list == 1 { self.trans_indices(totals[1]) } else { None };
            let n = if list == 0 { new_n } else { [0; 3] };
            gpu[list] = Some(GpuMesh { v, ib, origin, base: self.base_of(v), quads: totals[list], nfull: old_full[list] + new_full[list], n: n[0], nc: n[1], n2: n[2] });
        }
        let [opaque, trans] = gpu;
        let mut centers = vec![[0f32; 3]; totals[1] as usize];
        // n° 27 : les centres d'un ancien maillage plat ne sont pas gardes : celui de son plan les remplace (le chunk
        // est refait en entier aussitot si le nouveau ne l'est plus).
        let mut guessed = false;
        for &(dst, from_old, src, len) in &segs[1] {
            let to = &mut centers[dst as usize..(dst + len) as usize];
            if from_old && old.flat {
                to.fill(old.centers.first().copied().unwrap_or([0.0; 3]));
                guessed = true;
            } else {
                let from = if from_old { &old.centers } else { &p.tc };
                to.copy_from_slice(&from[src as usize..(src + len) as usize]);
            }
        }
        let splices = old.splices + 1;
        for g in [old.opaque, old.trans].into_iter().flatten() {
            self.free_gpu(g);
        }
        let flat = old.flat && p.flat && centers.iter().all(|c| c[1] == centers[0][1]);
        let stale = (splices >= 8 && [&opaque, &trans].iter().any(|g| g.as_ref().is_some_and(|g| g.nfull > 0))) || (guessed && !flat);
        let centers = kept_centers(&centers, flat);
        let mesh = ChunkMesh { opaque, trans, lo, hi, born: old.born, marks, links, splices, centers, sorted: None, flat };
        self.uploads += 1;
        self.meshes.insert(key, mesh);
        stale
    }

    /// Attend que l'image precedente soit partie par le fil d'envoi : rien ne doit etre ecrit dans la file avant
    /// (ce serait applique a l'image deja encodee). Puis lit le chrono et rend la ceinture de transfert.
    pub fn sync(&mut self) {
        if !self.in_flight {
            return;
        }
        self.in_flight = false;
        crate::prof::mark("gpu:attente");
        if let Some(rx) = &self.sent {
            if rx.recv().is_err() {
                self.sender = None;
            }
        }
        let k = self.timer_after.take();
        self.after_submit(k);
    }

    /// Ce qui suit l'envoi d'une image : la lecture du chrono de la carte, la ceinture de transfert rendue.
    fn after_submit(&mut self, timing: Option<usize>) {
        if let (Some(t), Some(k)) = (&self.timer, timing) {
            let st = t.reads[k].1.clone();
            st.store(READ_WAIT, std::sync::atomic::Ordering::Release);
            t.reads[k].0.slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { READ_DONE } else { READ_FREE }, std::sync::atomic::Ordering::Release));
        }
        self.belt.recall();
    }

    /// Donne une geometrie gardee (voir `Kept`) : envoyee a la carte seulement si `ver` a change. `shift` decale
    /// les boites des morceaux en x a chaque image (la derive des nuages).
    pub fn keep(&mut self, which: Kept, ver: u64, v: &[Vtx], parts: &[Part], shift: f32) {
        self.kept[which as usize].shift = shift;
        if self.kept[which as usize].ver == ver {
            return;
        }
        self.sync();
        let k = &mut self.kept[which as usize];
        k.ver = ver;
        k.n = k.buf.fill(&self.device, &self.queue, v);
        k.parts.clear();
        k.parts.extend_from_slice(parts);
    }

    /// Dessine une geometrie gardee : ses morceaux dans le champ, ou toute si elle n'en a pas.
    fn draw_kept<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, which: Kept, planes: &[glam::Vec4; 6]) {
        let k = &self.kept[which as usize];
        if k.n == 0 {
            return;
        }
        pass.set_vertex_buffer(0, k.buf.buf.slice(..));
        if k.parts.is_empty() {
            pass.draw(0..k.n, 0..1);
            return;
        }
        let d = Vec3::new(k.shift, 0.0, 0.0);
        for p in k.parts.iter().filter(|p| !p.range.is_empty() && in_frustum(planes, p.lo + d, p.hi + d)) {
            pass.draw(p.range.clone(), 0..1);
        }
    }

    /// Les blocs translucides du plus loin au plus proche, les particules, ce qui se voit a travers les murs, les lueurs.
    /// `under` : la camera est sous les nuages. Les nuages en cubes sont alors derriere les voiles, les verres et l'eau,
    /// et se dessinent avant eux ; vus d'au-dessus, ils passent devant la mer, et se dessinent apres.
    #[allow(clippy::too_many_arguments)]
    fn draw_translucent<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cmds: &[wgpu::util::DrawIndexedIndirectArgs], trans: std::ops::Range<usize>, over_n: [u32; 2], through_n: u32, glow_n: u32, under: bool, planes: &[glam::Vec4; 6]) {
        let ms = self.ms();
        if !self.improved && under {
            pass.set_pipeline(ms.map_or(&self.pipe_trans, |m| &m.trans));
            self.draw_kept(pass, Kept::Clouds, planes);
        }
        pass.set_pipeline(ms.map_or(&self.tpipe_trans, |m| &m.ttrans));
        self.draw_kind_with(pass, cmds, trans, &self.trans_ib.buf);
        pass.set_pipeline(ms.map_or(&self.pipe_trans, |m| &m.trans));
        if !self.improved {
            if over_n[0] > 0 {
                pass.set_vertex_buffer(0, self.over_buf.buf.slice(..));
                pass.draw(0..over_n[0], 0..1);
            }
            if !under {
                self.draw_kept(pass, Kept::Clouds, planes);
            }
            self.draw_kept(pass, Kept::Weather, planes);
        }
        // Les fumees et les vapeurs, par-dessus.
        if over_n[1] > over_n[0] {
            pass.set_vertex_buffer(0, self.over_buf.buf.slice(..));
            pass.draw(over_n[0]..over_n[1], 0..1);
        }
        // G23 : le texte vu a travers les murs (Font.DisplayMode.SEE_THROUGH).
        if through_n > 0 {
            pass.set_pipeline(ms.map_or(&self.pipe_through, |m| &m.through));
            pass.set_vertex_buffer(0, self.through_buf.buf.slice(..));
            pass.draw(0..through_n, 0..1);
        }
        // Lueur : la silhouette, par-dessus tout, meme derriere un mur.
        if glow_n > 0 {
            pass.set_pipeline(ms.map_or(&self.pipe_glow, |m| &m.glow));
            pass.set_vertex_buffer(0, self.glow_buf.buf.slice(..));
            pass.draw(0..glow_n, 0..1);
        }
    }

    /// `sky`, `ents`, `overlay` (transparent) et `ui` sont des listes de triangles non indexees.
    #[allow(clippy::too_many_arguments)]
    /// n° 57 de l'audit Horizon : une creature dans la boite `lo`..`hi` peut-elle se voir, d'apres la derniere
    /// recherche des grottes (l'image precedente) ? Oui si l'on ne sait pas : sans recherche, hors du monde, ou si
    /// une seule des tranches qu'elle touche se voit. Celles des grottes et des cavernes cachees ne sont pas construites.
    pub fn may_see(&self, lo: Vec3, hi: Vec3) -> bool {
        let Some(c) = self.cave.as_ref().filter(|_| self.cave_culling) else { return true };
        let sec = |v: f32| (v / 16.0).floor() as i32;
        let (y0, y1) = (sec(lo.y).max(0), sec(hi.y).min(SECTIONS as i32 - 1));
        if y0 > y1 {
            return true;
        }
        let mask = ((1u64 << (y1 + 1)) - (1u64 << y0)) as u32;
        for cx in sec(lo.x)..=sec(hi.x) {
            for cz in sec(lo.z)..=sec(hi.z) {
                if c.3.get(cx, cz) & mask != 0 {
                    return true;
                }
            }
        }
        false
    }

    pub fn render(
        &mut self,
        u: &Uniforms,
        post: Post,
        clear: [f32; 3],
        cam: Vec3,
        fwd: Vec3,
        ents: &[Vtx],
        ent_boxes: &[BoxInst],
        ent_quads: &[QuadInst],
        (overlay, fumees): (&[Vtx], u32),
        masks: &[Vtx],
        glow: &[Vtx],
        through: &[Vtx],
        ui: &[V2],
    ) {
        if self.asleep {
            return;
        }
        self.sync();
        self.recevoir_textures();
        let far_off = !self.far_on;
        self.drop_leaving(far_off);
        self.compact_terrain();
        crate::prof::mark("gpu:image");
        // G109 : une vue panoramique se dessine dans sa propre image, pas a l'ecran.
        let frame = match &self.pano {
            Some(_) => None,
            None => Some(match self.surface.get_current_texture() {
                Ok(f) => f,
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    self.surface.configure(&self.device, &self.config);
                    return;
                }
                Err(_) => return,
            }),
        };
        crate::prof::mark("gpu:prepare");
        let view = match (&frame, &self.pano) {
            (Some(f), _) => f.texture.create_view(&wgpu::TextureViewDescriptor::default()),
            (None, Some(p)) => p.tex.create_view(&wgpu::TextureViewDescriptor::default()),
            (None, None) => return,
        };
        // La taille de l'image dessinee (pendant une capture, la sienne, pas celle que voit le jeu).
        let (w, h) = (self.config.width as f32, self.config.height as f32);
        let mut enc = self.device.create_command_encoder(&Default::default());
        write_belt(&self.device, &mut self.belt, &mut enc, &self.ubuf, bytemuck::bytes_of(u));
        let (sw, sh) = self.scene_size();
        let (sw, sh) = (sw as f32, sh as f32);
        let f = &post.fx;
        let rich = self.targets.fx.is_some();
        let (rays_on, bloom_on, clouds_on) = (rich && f.rays > 0.0, rich && f.bloom > 0.0, rich && f.clouds > 0.0);
        let v3 = |a: [f32; 3], w: f32| [a[0], a[1], a[2], w];
        let pu = PostU {
            a: [NEAR, FAR, post.tan_half, w / h],
            // Trait plus epais sur les ecrans a haute densite.
            b: [1.0 / sw, 1.0 / sh, post.ink, (sh / 800.0).round().max(1.0)],
            // Le rayon du flou suit la hauteur de la scene : le meme a l'oeil sur tous les ecrans.
            c: [sw / w, sh / h, post.filter, post.blur * sh / 540.0],
            d: [f.sun_uv[0], f.sun_uv[1], if rays_on { f.rays } else { 0.0 }, if bloom_on { f.bloom } else { 0.0 }],
            e: v3(f.grade, f.saturation),
            f: [f.contrast, if clouds_on { f.clouds } else { 0.0 }, f.cloud_y, f.time],
            g: v3(f.eye, f.rain),
            h: v3(f.right, f.daylight),
            i: v3(f.up, f.aspect),
            j: v3(f.fwd, post.tan_half),
            k: v3(f.sun_dir, post.fxaa as u8 as f32),
            l: v3(f.sun_tint, 0.0),
            m: v3(f.zenith, 0.0),
            n: v3(f.horizon, 0.0),
        };
        write_belt(&self.device, &mut self.belt, &mut enc, &self.ctx.pbuf, bytemuck::bytes_of(&pu));

        crate::prof::mark("gpu:tri");
        // n° 26 : les carres translucides des chunks proches, ranges du plus loin au plus proche quand la camera change
        // de case (les indices seulement) ; plus loin, ils gardent l'ordre de leur dernier rangement.
        {
            let cell = [cam.x.floor() as i32, cam.y.floor() as i32, cam.z.floor() as i32];
            let (queue, ib) = (&self.queue, &self.trans_ib);
            for (&(cx, cz), m) in self.meshes.iter_mut() {
                let Some(l) = m.trans.as_ref().and_then(|g| g.ib) else { continue };
                let (dx, dz) = (cx as f32 * 16.0 + 8.0 - cam.x, cz as f32 * 16.0 + 8.0 - cam.z);
                if m.flat || m.sorted == Some(cell) || dx * dx + dz * dz > 48.0 * 48.0 || m.centers.len() < 2 || m.centers.len() as u32 != m.trans.as_ref().map_or(0, |g| g.quads) {
                    continue;
                }
                m.sorted = Some(cell);
                let d: Vec<f32> = m.centers.iter().map(|c| loin_de(c, cam)).collect();
                let mut order: Vec<u32> = (0..m.centers.len() as u32).collect();
                order.sort_unstable_by(|a, b| d[*b as usize].total_cmp(&d[*a as usize]));
                let idx: Vec<u32> = order.iter().flat_map(|&q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k)).collect();
                ib.write(queue, l, &idx);
            }
        }
        // Chunks visibles : seuls ceux qui coupent la pyramide de vue sont dessines, du plus proche au plus lointain.
        // Sur la planete, le monde plat est courbe par le shader : sa pyramide de vue ne dit rien des chunks, tout se
        // dessine (la mini-planete est petite).
        let boule = u.planete[0] > 0.5 && u.planete[3] < 0.5;
        let planes = if boule { [glam::Vec4::W; 6] } else { frustum(&Mat4::from_cols_array_2d(&u.view_proj)) };
        let _ = fwd;
        // Les tranches qu'on peut voir a travers les grottes, depuis celle de la camera : refaites quand la camera
        // change de tranche ou qu'un maillage arrive. Hors du monde (au-dessus, en dessous, dans un chunk pas
        // encore maille), tout se voit.
        crate::prof::mark("gpu:grottes");
        let start = ((cam.x / 16.0).floor() as i32, (cam.y / 16.0).floor() as i32, (cam.z / 16.0).floor() as i32);
        let cull = self.cave_culling && !boule && (0..SECTIONS as i32).contains(&start.1) && self.meshes.contains_key(&(start.0, start.2));
        // n° 13 : la camera change de tranche : refaite tout de suite. Seuls des maillages sont arrives : refaite par
        // le fil des grottes, l'image garde la precedente (les chunks arrives depuis s'y voient en entier).
        if let Some(w) = self.cave_worker.as_mut() {
            while let Ok(r) = w.rx.try_recv() {
                w.busy = false;
                if cull && r.0 == start {
                    self.cave = Some(r);
                }
            }
        }
        let same_start = self.cave.as_ref().is_some_and(|c| c.0 == start);
        let stale = !self.cave.as_ref().is_some_and(|c| c.1 == self.uploads && c.2 == self.meshes.len());
        if cull && (!same_start || (stale && self.cave_worker.is_none())) {
            self.cave = Some((start, self.uploads, self.meshes.len(), caves(&CaveGrid::of(&self.meshes), cam, start)));
        } else if cull && stale {
            if let Some(w) = self.cave_worker.as_mut().filter(|w| !w.busy) {
                w.busy = w.tx.send((CaveGrid::of(&self.meshes), cam, start, self.uploads, self.meshes.len())).is_ok();
            }
        }
        let cave = self.cave.as_ref().filter(|_| cull).map(|c| &c.3);
        crate::prof::mark("gpu:visibles");
        // Dans chaque chunk visible, les tranches de 16 couches qui coupent la pyramide (un peu elargies : une
        // forme peut depasser de sa case) : les autres ne sont pas dessinees.
        let mut visible: Vec<(f32, &ChunkMesh, u32, (i32, i32))> = self
            .meshes
            .iter()
            .chain(self.leaving.iter().map(|(k, (m, _))| (k, m)))
            .filter_map(|(&(cx, cz), m)| {
                let lo = Vec3::new(cx as f32 * 16.0, m.lo, cz as f32 * 16.0);
                let hi = Vec3::new(lo.x + 16.0, m.hi, lo.z + 16.0);
                if !in_frustum(&planes, lo, hi) {
                    return None;
                }
                let mut mask = 0u32;
                let through = cave.map_or(u32::MAX, |c| c.get(cx, cz));
                if through == 0 {
                    return None;
                }
                for s in (0..SECTIONS).filter(|s| through >> s & 1 == 1) {
                    let (y0, y1) = ((s as f32 * 16.0 - 2.0).max(m.lo), (s as f32 * 16.0 + 18.0).min(m.hi));
                    if y0 <= y1 && in_frustum(&planes, Vec3::new(lo.x, y0, lo.z), Vec3::new(hi.x, y1, hi.z)) {
                        mask |= 1 << s;
                    }
                }
                let d = (lo + hi) * 0.5 - cam;
                Some((d.x * d.x + d.z * d.z, m, mask, (cx, cz)))
            })
            .collect();
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        crate::prof::mark("gpu:fondu");
        // G21 : le fondu des chunks qui apparaissent (ChunkSectionFadeInTime) : de la couleur du brouillard a la leur.
        {
            let now = self.t0.elapsed().as_secs_f32();
            let mut grid = vec![255u8; (FADE_GRID * FADE_GRID) as usize];
            let mut fading = false;
            // Les chunks qui apparaissent (ce qui change quand l'un a fini : la liste du terrain lointain).
            let mut sig = 0u64;
            // Sans terrain lointain, de 0 a 255 (du brouillard a sa couleur) ; avec (n° 50), de 0 a 127 en apparaissant,
            // de 128 a 254 en s'effacant (`chunk_shown` dans le shader).
            if self.fade_secs > 0.0 {
                let far = self.far_on;
                for (&(cx, cz), m) in self.meshes.iter() {
                    let k = ((now - m.born) / self.fade_secs).clamp(0.0, 1.0);
                    if k < 1.0 {
                        sig ^= (cx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (cz as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F).rotate_left(17);
                        let (x, z) = (cx.rem_euclid(FADE_GRID as i32) as u32, cz.rem_euclid(FADE_GRID as i32) as u32);
                        grid[(z * FADE_GRID + x) as usize] = if far { (k * 127.0) as u8 } else { (k * 255.0) as u8 };
                        fading = true;
                    }
                }
                for (&(cx, cz), (_, t)) in self.leaving.iter() {
                    let k = ((now - t) / self.fade_secs).clamp(0.0, 1.0);
                    let (x, z) = (cx.rem_euclid(FADE_GRID as i32) as u32, cz.rem_euclid(FADE_GRID as i32) as u32);
                    grid[(z * FADE_GRID + x) as usize] = 128 + (k * 126.0) as u8;
                    fading = true;
                }
            }
            // Rien ne s'estompe, ni maintenant ni a l'image d'avant : la grille, toute pleine, est deja la.
            let send = fading || self.fade_was;
            self.fade_was = fading;
            self.fading_sig = sig;
            if send {
                self.queue.write_texture(
                    wgpu::ImageCopyTexture { texture: &self.fade_tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    &grid,
                    wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(FADE_GRID), rows_per_image: Some(FADE_GRID) },
                    wgpu::Extent3d { width: FADE_GRID, height: FADE_GRID, depth_or_array_layers: 1 },
                );
            }
        }
        self.drawn = (
            visible.len(),
            visible.iter().map(|(_, m, mask, _)| (0..GROUPS).flat_map(|col| runs(&m.marks, col, *mask)).map(|r| r.end - r.start).sum::<u32>()).sum::<u32>() * 2,
        );

        // Les appels de dessin du terrain, par sorte, copies en une fois pour la carte. Les ombres : tout ce qui est
        // autour de la camera ; la scene : les tranches visibles, du plus proche au plus lointain (les translucides,
        // a l'inverse).
        crate::prof::mark("gpu:appels");
        let mut cmds: Vec<wgpu::util::DrawIndexedIndirectArgs> = Vec::with_capacity(visible.len() * 8);
        let mut kinds: [std::ops::Range<usize>; KINDS] = Default::default();
        // n° 17 : la boite de chaque appel du terrain opaque (bas, haut), pour l'occlusion.
        let mut boxes: Vec<[f32; 8]> = Vec::new();
        let shadows = self.shadow_size > 0 && u.fx[2] > 0.0;
        let shadow_key = (bytemuck::cast::<[[f32; 4]; 4], [u32; 16]>(u.shadow_vp), self.uploads, self.meshes.len(), self.shadow_size);
        let shadow_fresh = shadows && self.shadow_key != Some(shadow_key);
        let (dither, now_s) = (self.far_on, self.t0.elapsed().as_secs_f32());
        for kind in [Kind::ShadowFull, Kind::ShadowCut, Kind::Full, Kind::Cut, Kind::TwoSided, Kind::Trans] {
            let start = cmds.len();
            match kind {
                Kind::ShadowFull | Kind::ShadowCut if shadow_fresh => {
                    let reach = SHADOW_REACH + 24.0;
                    for (&(cx, cz), m) in self.meshes.iter() {
                        let (dx, dz) = (cx as f32 * 16.0 + 8.0 - cam.x, cz as f32 * 16.0 + 8.0 - cam.z);
                        let Some(g) = m.opaque.as_ref().filter(|_| dx * dx + dz * dz <= reach * reach) else { continue };
                        let r = if kind == Kind::ShadowFull { 0..g.n } else { g.n..g.n + g.nc + g.n2 };
                        if !r.is_empty() {
                            cmds.push(g.cmd(r));
                        }
                    }
                }
                Kind::ShadowFull | Kind::ShadowCut => {}
                Kind::Full | Kind::Cut | Kind::TwoSided => {
                    let kcol = kind as usize - Kind::Full as usize;
                    for (_, m, mask, (cx, cz)) in visible.iter() {
                        let Some(g) = &m.opaque else { continue };
                        // n° 50 : un chunk qui apparait sur le terrain lointain se fond en trame (`chunk_faded`) : ses
                        // blocs pleins passent avec les faces decoupees (`fs_opaque`, qui peut laisser des pixels).
                        let fading = dither && (now_s - m.born < self.fade_secs || (!self.leaving.is_empty() && self.leaving.contains_key(&(*cx, *cz))));
                        let cols: &[usize] = match (kcol, fading) {
                            (0, true) => &[],
                            (1, true) => &[1, 0],
                            _ => std::slice::from_ref(&kcol),
                        };
                        for &col in cols {
                        let base = [0, g.n, g.n + g.nc][col];
                        // n° 7 : les faces d'une orientation ne se voient que du bon cote de leur plan ; tout le chunk
                        // (ou toute la tranche, en hauteur) est du mauvais cote : elles ne sont pas envoyees. Deux
                        // blocs de marge : une forme peut depasser de sa case.
                        let (x0, z0) = (*cx as f32 * 16.0, *cz as f32 * 16.0);
                        let below = (0..SECTIONS).filter(|&s| cam.y > s as f32 * 16.0 - 2.0).fold(0u32, |a, s| a | 1 << s);
                        let above = (0..SECTIONS).filter(|&s| cam.y < s as f32 * 16.0 + 18.0).fold(0u32, |a, s| a | 1 << s);
                        let seen = [cam.x < x0 + 18.0, cam.x > x0 - 2.0, true, true, cam.z < z0 + 18.0, cam.z > z0 - 2.0, true];
                        for g_ in LIST_GROUPS[col]..LIST_GROUPS[col + 1] {
                            let d = g_ - LIST_GROUPS[col];
                            let dm = if col < 2 && !seen[d] {
                                0
                            } else if col < 2 && d == 2 {
                                *mask & above
                            } else if col < 2 && d == 3 {
                                *mask & below
                            } else {
                                *mask
                            };
                            if dm != 0 {
                                for (r, s0, s1) in runs_span(&m.marks, g_, dm) {
                                    cmds.push(g.cmd(base + r.start..base + r.end));
                                    let y0 = (s0 as f32 * 16.0 - 2.0).max(m.lo - 1.0);
                                    let y1 = (s1 as f32 * 16.0 + 2.0).min(m.hi + 1.0).max(y0);
                                    boxes.push([x0 - 2.0, y0, z0 - 2.0, 0.0, x0 + 18.0, y1, z0 + 18.0, 0.0]);
                                }
                            }
                        }
                        }
                    }
                }
                Kind::Trans => {
                    // Tout le chunk d'un coup : ses carres sont ranges du plus loin au plus proche, d'une tranche a
                    // l'autre.
                    for (_, m, _, _) in visible.iter().rev() {
                        let Some(g) = &m.trans else { continue };
                        cmds.push(g.cmd(0..g.quads));
                    }
                }
            }
            kinds[kind as usize] = start..cmds.len();
        }
        if self.multi_draw {
            let bytes: Vec<u8> = cmds.iter().flat_map(|c| c.as_bytes().to_vec()).collect();
            self.cmd_buf.fill_belt(&self.device, &mut self.belt, &mut enc, &bytes);
        }
        crate::prof::mark("gpu:prepare");
        // n° 17 : les appels du terrain opaque caches derriere ce qui etait dessine a l'image d'avant sont retires par
        // la carte (zero instance). Un grand saut de la camera (teleportation) : tout est dessine.
        let occ_range = kinds[Kind::Full as usize].start..kinds[Kind::TwoSided as usize].end;
        // Elle ne sert que s'il y a beaucoup a cacher : la pyramide coute environ 0,35 ms (la carte doit relire la
        // profondeur au milieu de l'image) ; sur un Mac Intel, a 8 chunks de vue, elle ne retirait rien. Allumee
        // au-dela de 320 chunks visibles, eteinte en dessous de 240.
        // n° 19 : et, au-dela, seulement si l'essai montre qu'elle fait gagner (voir `Tune`).
        if let Some(occ) = self.occ.as_mut() {
            occ.eligible = if occ.eligible { visible.len() >= 240 } else { visible.len() > 320 };
            occ.wanted = occ.eligible && occ.tune.want();
            if !occ.eligible {
                occ.tune = Tune::default();
            }
            if !occ.wanted {
                occ.prev = None;
            }
        }
        let hiz = self.pano.is_none() && !boule && self.occ.as_ref().is_some_and(|o| o.wanted);
        if let Some(occ) = self.occ.as_mut().filter(|_| hiz) {
            occ.fit(&self.device, &self.targets.depth_tex, &self.targets.depth);
            let ready = occ.prev.filter(|p| p.1.distance(cam) < 8.0 && !occ_range.is_empty() && boxes.len() == occ_range.len());
            if let (Some((vp, eye)), Some(p)) = (ready, occ.pyramid.as_ref()) {
                let cu = CullU {
                    vp: vp.to_cols_array_2d(),
                    k: [eye.distance(cam) + 0.25, p.mips as f32, p.half.0, p.half.1],
                    info: [occ_range.start as u32, occ_range.len() as u32, 0, 0],
                };
                write_belt(&self.device, &mut self.belt, &mut enc, &occ.ubuf, bytemuck::bytes_of(&cu));
                occ.boxes.fill_belt(&self.device, &mut self.belt, &mut enc, &boxes);
                let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("occlusion"),
                    layout: &occ.cull_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 4, resource: occ.ubuf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 5, resource: occ.boxes.buf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 6, resource: self.cmd_buf.buf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&p.all) },
                    ],
                });
                let mut cp = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("occlusion"), timestamp_writes: None });
                cp.set_pipeline(&occ.cull);
                cp.set_bind_group(0, &bind, &[]);
                cp.dispatch_workgroups((occ_range.len() as u32).div_ceil(64), 1, 1);
            }
        }

        // Geometrie de l'image (ciel, creatures, effets, interface) : des tampons gardes d'une image a l'autre.
        let ent_n = self.ent_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ents);
        let box_n = self.box_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ent_boxes);
        let quad_n = self.quad_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ent_quads);
        let over_n = self.over_buf.fill_belt(&self.device, &mut self.belt, &mut enc, overlay);
        let over_n = [over_n - fumees.min(over_n), over_n];
        let mask_n = self.mask_buf.fill_belt(&self.device, &mut self.belt, &mut enc, masks);
        let glow_n = self.glow_buf.fill_belt(&self.device, &mut self.belt, &mut enc, glow);
        let through_n = self.through_buf.fill_belt(&self.device, &mut self.belt, &mut enc, through);
        let ui_n = if self.pano.as_ref().is_some_and(|p| !p.ui) { 0 } else { self.ui_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ui) };
        // C18 : les images de la galerie des captures se lisent dans leur page, a la place de l'atlas.
        let photo_bind = self.photos.as_ref().filter(|_| !self.ui_photos.is_empty() && ui_n > 0).map(|(_, v)| scene_group_with(&self.device, &self.layout, &self.ubuf, &self.views, v));
        // Les vues en trois dimensions de l'interface, dans leur image.
        let demandes = std::mem::take(&mut self.demandes);
        if !demandes.is_empty() && ui_n > 0 {
            let v = self.vues.get_or_insert_with(|| crate::vues::Vues::neuves(&self.device));
            v.dessiner(&self.device, &self.queue, &mut enc, (&self.views.atlas, &self.views.sampler), (self.config.width, self.config.height), &demandes);
        } else if let Some(v) = &mut self.vues {
            v.vider();
        }
        let vue_bind = self.vues.as_ref().and_then(|v| v.image()).map(|v| scene_group_with(&self.device, &self.layout, &self.ubuf, &self.views, v));
        let color = |c: [f32; 3]| wgpu::Color { r: c[0] as f64, g: c[1] as f64, b: c[2] as f64, a: 1.0 };
        let scaled = self.targets.ink.is_some();

        let timing = self.timer.as_mut().and_then(|t| {
            t.collect(&self.device, &mut self.gpu_times);
            t.slot()
        });
        // Le chrono de chaque etape (mode mesure) : l'horodatage `i` clot l'etape `i - 1` de `GPU_STEPS`.
        let stamp = |enc: &mut wgpu::CommandEncoder, timer: &Option<GpuTimer>, i: u32| {
            if let (Some(t), Some(_)) = (timer, timing) {
                enc.write_timestamp(&t.set, i);
            }
        };
        stamp(&mut enc, &self.timer, 0);
        // Passe 0 : les ombres du soleil, la profondeur de tout ce qui est autour de la camera, vue du soleil. Le
        // terrain n'y est redessine que si le soleil, la place de la camera ou le terrain ont change (n° 68) ; il est
        // garde a part, recopie, puis les creatures sont ajoutees par-dessus.
        if shadows {
            let ents_now = ent_n > 0 || box_n > 0 || quad_n > 0;
            let shadow_pass = |enc: &mut wgpu::CommandEncoder, view: &'_ wgpu::TextureView, clear: bool| -> wgpu::RenderPass<'_> {
                enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ombres du soleil"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                }).forget_lifetime()
            };
            if shadow_fresh {
                self.shadow_key = Some(shadow_key);
                let mut pass = shadow_pass(&mut enc, &self.shadow_static_view, true);
                pass.set_bind_group(0, &self.shadow_bind, &[]);
                pass.set_bind_group(1, &self.terrain_empty, &[]);
                pass.set_pipeline(&self.pipe_shadow);
                self.draw_kind(&mut pass, &cmds, kinds[Kind::ShadowFull as usize].clone());
                pass.set_pipeline(&self.tpipe_shadow_cut);
                self.draw_kind(&mut pass, &cmds, kinds[Kind::ShadowCut as usize].clone());
            }
            if shadow_fresh || ents_now || self.shadow_ents_was {
                enc.copy_texture_to_texture(self.shadow_static.as_image_copy(), self.shadow_tex.as_image_copy(), self.shadow_tex.size());
            }
            if ents_now {
                let mut pass = shadow_pass(&mut enc, &self.views.shadow, false);
                pass.set_bind_group(0, &self.shadow_bind, &[]);
                if ent_n > 0 {
                    pass.set_pipeline(&self.pipe_shadow_cut);
                    pass.set_vertex_buffer(0, self.ent_buf.buf.slice(..));
                    pass.draw(0..ent_n, 0..1);
                }
                if box_n > 0 {
                    pass.set_pipeline(&self.pipe_shadow_box);
                    pass.set_vertex_buffer(0, self.box_buf.buf.slice(..));
                    pass.draw(0..36, 0..box_n);
                }
                if quad_n > 0 {
                    pass.set_pipeline(&self.pipe_shadow_quad);
                    pass.set_vertex_buffer(0, self.quad_buf.buf.slice(..));
                    pass.draw(0..6, 0..quad_n);
                }
            }
            self.shadow_ents_was = ents_now;
        }
        stamp(&mut enc, &self.timer, 1);
        // Les nuages en volume, au quart de la scene, calcules d'avance : la scene les pose juste apres son ciel.
        if let Some(fx) = self.targets.fx.as_ref().filter(|_| clouds_on) {
            fx_pass(&mut enc, &fx.clouds, &self.pipe_clouds, &fx.clouds_bind);
        }
        // Le ciel et les nuages de la Terre, de meme.
        let taille = self.scene_size();
        if let Some(h) = self.horizon.as_mut().filter(|_| self.pano.as_ref().is_none_or(|p| p.shown.is_some())) {
            h.preparer(&self.device, &mut enc, [&self.bind, &self.targets.scene_bind], taille);
        }
        // L'eau profonde lit la profondeur des blocs deja dessines : la scene se fait alors en deux passes, avec une
        // copie de la profondeur entre les deux. Sinon (telephones surtout), une seule passe.
        let split = u.fx[3] > 1.5 && self.targets.depth_copy.is_some();
        if split && self.eau_bind.is_none() {
            let vue = |t: &Option<wgpu::Texture>| t.as_ref().map(|t| t.create_view(&Default::default()));
            let (p, i) = (vue(&self.targets.depth_copy), vue(&self.targets.color_copy));
            let d = &self.ctx.dummy;
            self.eau_bind = Some(scene_deja(&self.device, &self.ctx, p.as_ref().unwrap_or(d), i.as_ref().unwrap_or(d), self.horizon.as_ref().map_or(d, |h| h.reflets())));
        }
        {
            // Passe 1 : la scene, hors ecran. L'alpha de l'image garde la lueur des blocs (le halo de la passe finale).
            let bg = wgpu::Color { a: 0.0, ..color(clear) };
            // n° 72 : en MSAA, toute la scene se dessine a quatre echantillons (voir `scene_pass`).
            let ms = self.ms();
            let mut pass = self.scene_pass(&mut enc, Some(bg));

            // Blocs pleins, du plus proche au plus lointain : les faces tournees vers l'arriere ne sont pas dessinees,
            // et ce qui est cache derriere un bloc deja trace est ecarte avant d'etre colorie.
            // Les blocs pleins et opaques d'abord, sans `discard`, puis les faces decoupees (feuilles, dalles...).
            for (pipe, kind) in [(ms.map_or(&self.pipe_full, |m| &m.full), Kind::Full), (ms.map_or(&self.pipe_solid, |m| &m.solid), Kind::Cut)] {
                pass.set_pipeline(pipe);
                self.draw_kind(&mut pass, &cmds, kinds[kind as usize].clone());
            }
            // Formes vues des deux cotes (plantes, rails, fils), puis creatures et objets.
            pass.set_pipeline(ms.map_or(&self.tpipe_two, |m| &m.two));
            self.draw_kind(&mut pass, &cmds, kinds[Kind::TwoSided as usize].clone());
            // n° 17 : la pyramide de profondeur du terrain seul (les creatures bougent, les nuages sont translucides),
            // pour l'image suivante ; la scene reprend ensuite.
            // En mode mesure, la passe s'interrompt aussi pour les horodatages des etapes.
            let timed = timing.is_some() && self.timer.is_some();
            if hiz || timed {
                drop(pass);
                stamp(&mut enc, &self.timer, 2);
                if hiz {
                    self.resolve_depth(&mut enc);
                    if let Some(occ) = &self.occ {
                        occ.build(&mut enc);
                    }
                }
                stamp(&mut enc, &self.timer, 3);
                pass = self.scene_pass(&mut enc, None);
            }
            // n° 47 : le terrain lointain, au-dela des vrais chunks (pas dans les vues d'un panorama ; dans une
            // capture, comme a l'ecran).
            if self.pano.as_ref().is_none_or(|p| p.shown.is_some()) {
                self.draw_far(&mut pass);
                if let Some(h) = &self.horizon {
                    h.dessiner(&mut pass, ms.is_some(), self.multi_draw);
                }
            }
            if timed {
                drop(pass);
                stamp(&mut enc, &self.timer, 4);
                pass = self.scene_pass(&mut enc, None);
            }
            pass.set_pipeline(ms.map_or(&self.pipe_opaque, |m| &m.opaque));
            if ent_n > 0 {
                pass.set_vertex_buffer(0, self.ent_buf.buf.slice(..));
                pass.draw(0..ent_n, 0..1);
            }
            if box_n > 0 {
                pass.set_pipeline(ms.map_or(&self.pipe_box, |m| &m.boxes));
                pass.set_vertex_buffer(0, self.box_buf.buf.slice(..));
                pass.draw(0..36, 0..box_n);
            }
            if quad_n > 0 {
                pass.set_pipeline(ms.map_or(&self.pipe_quad, |m| &m.quad));
                pass.set_vertex_buffer(0, self.quad_buf.buf.slice(..));
                pass.draw(0..6, 0..quad_n);
            }
            // Le ciel, apres tout ce qui est opaque, au plan le plus lointain, sans ecrire la profondeur : seuls les
            // pixels encore vides sont colories (n° 23 ; avant, il etait dessine en entier puis recouvert).
            pass.set_pipeline(ms.map_or(&self.pipe_sky, |m| &m.sky));
            self.draw_kept(&mut pass, Kept::Sky, &planes);
            // Les nuages en volume, sur le ciel seul, et avant tout ce qui est translucide : un voile, un verre teinte
            // ou l'eau passent devant eux.
            if let Some(fx) = self.targets.fx.as_ref().filter(|_| clouds_on) {
                pass.set_pipeline(ms.map_or(&self.pipe_sky_clouds, |m| &m.sky_clouds));
                pass.set_bind_group(0, &fx.sky_clouds, &[]);
                pass.draw(0..3, 0..1);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_bind_group(1, &self.targets.scene_bind, &[]);
            }
            if let Some(h) = self.horizon.as_ref().filter(|_| self.pano.as_ref().is_none_or(|p| p.shown.is_some())) {
                h.dessiner_nuages(&mut pass, ms.is_some());
            }

            // Le dessus du creux d'une coque : il n'ecrit que sa profondeur, ou presque, et l'eau n'y passe pas.
            if mask_n > 0 {
                pass.set_pipeline(ms.map_or(&self.pipe_trans_depth, |m| &m.trans_depth));
                pass.set_vertex_buffer(0, self.mask_buf.buf.slice(..));
                pass.draw(0..mask_n, 0..1);
            }

            // G21 : transparence amelioree : particules et meteo avant les blocs translucides, en ecrivant la
            // profondeur : l'eau passe devant ce qui est derriere elle, et derriere ce qui est devant.
            if self.improved {
                pass.set_pipeline(ms.map_or(&self.pipe_trans_depth, |m| &m.trans_depth));
                if over_n[0] > 0 {
                    pass.set_vertex_buffer(0, self.over_buf.buf.slice(..));
                    pass.draw(0..over_n[0], 0..1);
                }
                self.draw_kept(&mut pass, Kept::Clouds, &planes);
                self.draw_kept(&mut pass, Kept::Weather, &planes);
            }
            if !split {
                self.draw_translucent(&mut pass, &cmds, kinds[Kind::Trans as usize].clone(), over_n, through_n, glow_n, f.eye[1] < f.cloud_y, &planes);
            }
        }
        stamp(&mut enc, &self.timer, 5);
        // n° 72 : la profondeur a quatre echantillons ramenee a un, pour l'eau profonde, les effets et les contours.
        self.resolve_depth(&mut enc);
        if let Some(occ) = self.occ.as_mut().filter(|_| hiz) {
            occ.prev = Some((Mat4::from_cols_array_2d(&u.view_proj), cam));
        }
        if split {
            for (de, copy) in [(&self.targets.depth_tex, &self.targets.depth_copy), (&self.targets.color_tex, &self.targets.color_copy)] {
                if let Some(copy) = copy {
                    enc.copy_texture_to_texture(de.as_image_copy(), copy.as_image_copy(), copy.size());
                }
            }
            // La scene reprend (a quatre echantillons en MSAA), pour la mer et les blocs translucides.
            let mut pass = self.scene_pass(&mut enc, None);
            if let Some(b) = &self.eau_bind {
                pass.set_bind_group(1, b, &[]);
            }
            if let Some(h) = self.horizon.as_ref().filter(|_| self.pano.as_ref().is_none_or(|p| p.shown.is_some())) {
                h.dessiner_mer(&mut pass, self.ms().is_some());
            }
            self.draw_translucent(&mut pass, &cmds, kinds[Kind::Trans as usize].clone(), over_n, through_n, glow_n, f.eye[1] < f.cloud_y, &planes);
        }
        stamp(&mut enc, &self.timer, 6);
        // Les effets, au quart de la scene : les lumieres qui rayonnent (et le ciel autour du soleil), les rayons qui
        // en partent, le flou du halo en deux temps. (Les nuages en volume : plus haut, avant la scene.)
        if let Some(fx) = &self.targets.fx {
            let mut run = |target, pipe, bind| fx_pass(&mut enc, target, pipe, bind);
            if bloom_on || rays_on {
                run(&fx.a, &self.pipe_bright, &fx.bright);
            }
            if rays_on {
                run(&fx.rays, &self.pipe_rays, &fx.rays_bind);
            }
            if bloom_on {
                run(&fx.b, &self.pipe_blur_h, &fx.blur_h);
                run(&fx.a, &self.pipe_blur_v, &fx.blur_v);
            }
        }
        stamp(&mut enc, &self.timer, 7);
        if let Some(ink) = &self.targets.ink {
            // Scene calculee en petit : les contours le sont aussi, avant l'agrandissement.
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("encre"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: ink,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(color(clear)), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipe_post);
            pass.set_bind_group(0, &self.targets.post_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            // Passe finale, a l'ecran : contours (ou simple agrandissement), puis l'interface par-dessus.
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("finale"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(color(clear)), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if scaled {
                pass.set_pipeline(&self.pipe_blit);
                pass.set_bind_group(0, &self.targets.blit_bind, &[]);
            } else {
                pass.set_pipeline(&self.pipe_post);
                pass.set_bind_group(0, &self.targets.post_bind, &[]);
            }
            pass.draw(0..3, 0..1);
            if ui_n > 0 {
                pass.set_pipeline(&self.pipe_ui);
                pass.set_vertex_buffer(0, self.ui_buf.buf.slice(..));
                // Dans l'ordre : l'interface ordinaire, les images de la galerie, l'interface par-dessus...
                let mut at = 0;
                let mut autres: Vec<(&std::ops::Range<u32>, &Option<wgpu::BindGroup>)> = self.ui_photos.iter().map(|r| (r, &photo_bind)).chain(self.ui_vues.iter().map(|r| (r, &vue_bind))).collect();
                autres.sort_by_key(|r| r.0.start);
                for (r, groupe) in autres {
                    let (a, b) = (r.start.clamp(at, ui_n), r.end.min(ui_n));
                    if a > at {
                        pass.set_bind_group(0, &self.bind, &[]);
                        pass.draw(at..a, 0..1);
                    }
                    if let Some(bind) = groupe.as_ref().filter(|_| b > a) {
                        pass.set_bind_group(0, bind, &[]);
                        pass.draw(a..b, 0..1);
                    }
                    at = at.max(b);
                }
                if at < ui_n {
                    pass.set_bind_group(0, &self.bind, &[]);
                    pass.draw(at..ui_n, 0..1);
                }
            }
        }
        crate::prof::mark("gpu:envoi");
        let asked = self.capture.take();
        let dev = self.pano.is_none() && photo_path().is_some() && photo_due();
        let shot = (self.pano.is_some() || self.config.usage.contains(wgpu::TextureUsages::COPY_SRC)) && (dev || asked.is_some());
        let (bw, bh) = (self.config.width, self.config.height);
        let row = (bw * 4).div_ceil(256) * 256;
        let buf = shot.then(|| {
            let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("photo"), size: (row * bh) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
            let src = match (&frame, &self.pano) {
                (Some(f), _) => f.texture.as_image_copy(),
                (None, Some(p)) => p.tex.as_image_copy(),
                (None, None) => unreachable!(),
            };
            enc.copy_texture_to_buffer(
                src,
                wgpu::ImageCopyBuffer { buffer: &b, layout: wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(bh) } },
                wgpu::Extent3d { width: bw, height: bh, depth_or_array_layers: 1 },
            );
            b
        });
        if let (Some(t), Some(k)) = (&self.timer, timing) {
            enc.write_timestamp(&t.set, STAMPS - 1);
            enc.resolve_query_set(&t.set, 0..STAMPS, &t.resolve, 0);
            enc.copy_buffer_to_buffer(&t.resolve, 0, &t.reads[k].0, 0, 8 * STAMPS as u64);
        }
        self.belt.finish();
        // Sans photo a lire, l'image part par le fil d'envoi (fin de l'encodage, envoi, presentation) ; le fil
        // principal repart aussitot.
        if buf.is_none() {
            if let Some(tx) = &self.sender {
                if let Some(k) = timing.filter(|_| self.timer.is_some()) {
                    self.timer_after = Some(k);
                }
                crate::prof::mark("gpu:present");
                match tx.send((enc, frame)) {
                    Ok(()) => {
                        self.in_flight = true;
                        return;
                    }
                    // Le fil d'envoi s'est arrete : l'image part d'ici.
                    Err(std::sync::mpsc::SendError((e, f))) => {
                        self.sender = None;
                        self.timer_after = None;
                        self.queue.submit(Some(e.finish()));
                        self.after_submit(timing);
                        if let Some(f) = f {
                            f.present();
                        }
                        return;
                    }
                }
            }
        }
        self.queue.submit(Some(enc.finish()));
        self.after_submit(timing);
        if let Some(b) = buf {
            b.slice(..).map_async(wgpu::MapMode::Read, |_| ());
            self.device.poll(wgpu::Maintain::Wait);
            if dev {
                let rgba = to_rgba(&b.slice(..).get_mapped_range(), bw, bh, row, self.config.format);
                let path = photo_path().unwrap_or_default();
                let ok = save_png(std::path::Path::new(&path), &rgba, bw, bh);
                eprintln!("Photo {} : {path}", if ok { "enregistree" } else { "ratee" });
                std::process::exit(0);
            }
            if let Some(path) = asked {
                // C18 : la conversion, la reduction (panorama) et l'ecriture du PNG se font sur un fil a part : le jeu
                // repart aussitot, meme pour une capture en 16K. Au-dela de la 4K, la compression rapide.
                // Les captures attendent leur tour (les six vues d'un panorama) : une seule a la fois en memoire.
                let job = SaveJob { buf: b, w: bw, h: bh, row, format: self.config.format, factor: self.pano.as_ref().map_or(1, |p| p.factor), path };
                SAVING.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                if let Err(mpsc::SendError(job)) = self.saver.send(job) {
                    SAVING.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
                    let _ = self.saved_tx.send((job.path, false));
                }
            }
        } else if let Some(path) = asked {
            let _ = self.saved_tx.send((path, false));
        }
        crate::prof::mark("gpu:present");
        if let Some(f) = frame {
            f.present();
        }
    }
}

impl Drop for Gfx {
    /// L'image encore aux mains du fil d'envoi part avant que la surface ne disparaisse.
    fn drop(&mut self) {
        self.sync();
    }
}

/// Aide au developpement : EPICUBE_PHOTO=fichier.png enregistre l'image du jeu apres EPICUBE_PHOTO_DELAI
/// secondes (10 par defaut), puis quitte. Sert a regarder le jeu sans ecran.
fn photo_path() -> Option<String> {
    std::env::var("EPICUBE_PHOTO").ok().filter(|p| !p.is_empty())
}

fn photo_due() -> bool {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = *START.get_or_init(std::time::Instant::now);
    let wait: f32 = std::env::var("EPICUBE_PHOTO_DELAI").ok().and_then(|v| v.parse().ok()).unwrap_or(10.0);
    start.elapsed().as_secs_f32() >= wait
}

/// C18 : une image lue sur la carte, a enregistrer : son tampon (deja lisible), sa taille, sa reduction (les vues
/// d'un panorama) et son fichier.
struct SaveJob {
    buf: wgpu::Buffer,
    w: u32,
    h: u32,
    row: u32,
    format: wgpu::TextureFormat,
    factor: u32,
    path: std::path::PathBuf,
}

/// C18 : le fil qui convertit, reduit et ecrit les captures en PNG, une a une, et dit lesquelles ont reussi. Le jeu
/// n'attend pas : une capture en 16K prend plusieurs secondes. Au-dela de la 4K, la compression rapide.
/// Les captures en cours d'enregistrement : le jeu les attend avant de quitter (`wait_saves`).
static SAVING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Attend, au plus `max`, que les captures en cours soient ecrites : une capture en 16K prise juste avant de
/// quitter ne reste pas coupee.
pub fn wait_saves(max: std::time::Duration) {
    let end = std::time::Instant::now() + max;
    while SAVING.load(std::sync::atomic::Ordering::Acquire) > 0 && std::time::Instant::now() < end {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn spawn_saver(done: mpsc::Sender<(std::path::PathBuf, bool)>) -> mpsc::Sender<SaveJob> {
    let (tx, jobs) = mpsc::channel::<SaveJob>();
    let _ = std::thread::Builder::new().name("captures".into()).spawn(move || {
        for j in jobs {
            let rgba = to_rgba(&j.buf.slice(..).get_mapped_range(), j.w, j.h, j.row, j.format);
            drop(j.buf);
            let (rgba, w, h) = if j.factor > 1 { downscale(&rgba, j.w, j.h, j.factor) } else { (rgba, j.w, j.h) };
            let fast = w as u64 * h as u64 > crate::shashin::MSAA_PIXELS;
            let ok = j.path.parent().is_none_or(|d| std::fs::create_dir_all(d).is_ok()) && write_png(&j.path, &rgba, w, h, fast);
            SAVING.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
            if done.send((j.path, ok)).is_err() {
                break;
            }
        }
    });
    tx
}

/// L'image lue sur la carte, en RVBA sans les octets de bourrage des lignes.
fn to_rgba(data: &[u8], w: u32, h: u32, row: u32, format: wgpu::TextureFormat) -> Vec<u8> {
    let bgra = matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for px in data[(y * row) as usize..][..(w * 4) as usize].chunks_exact(4) {
            rgba.extend_from_slice(&if bgra { [px[2], px[1], px[0], 255] } else { [px[0], px[1], px[2], 255] });
        }
    }
    rgba
}

pub fn save_png(path: &std::path::Path, rgba: &[u8], w: u32, h: u32) -> bool {
    write_png(path, rgba, w, h, false)
}

/// `fast` : la compression la plus rapide (les tres grandes captures), un fichier un peu plus lourd.
fn write_png(path: &std::path::Path, rgba: &[u8], w: u32, h: u32, fast: bool) -> bool {
    std::fs::File::create(path)
        .ok()
        .and_then(|f| {
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            if fast {
                e.set_compression(png::Compression::Fast);
            }
            e.write_header().ok()?.write_image_data(rgba).ok()
        })
        .is_some()
}

#[cfg(test)]
mod tests {
    /// n° 19 : l'occlusion est essayee allumee puis eteinte, et gardee seulement si elle fait gagner.
    #[test]
    fn l_occlusion_n_est_gardee_que_si_elle_fait_gagner() {
        let run = |with: f32, without: f32| {
            let mut t = super::Tune::default();
            let mut seen = Vec::new();
            for _ in 0..2 * (super::Tune::SKIP + super::Tune::FRAMES) {
                let on = t.want();
                seen.push(on);
                t.note(if on { with } else { without });
            }
            (t.want(), seen)
        };
        let (keep, seen) = run(0.010, 0.012);
        assert!(keep, "plus rapide allumee : gardee");
        assert!(seen[0] && !seen[seen.len() - 1], "essayee allumee, puis eteinte");
        assert!(!run(0.012, 0.010).0, "plus lente : eteinte");
        assert!(!run(0.0099, 0.010).0, "1 % : du bruit, eteinte");
    }

    /// G109 : chaque vue d'un panorama en 4096 reduite quatre fois (1024 sur 1024), comme Minecraft ; moins sur une
    /// carte limitee, la meme image au bout.
    #[test]
    fn panorama_views_like_minecraft() {
        assert_eq!(super::pano_size(16_384), (4096, 4));
        assert_eq!(super::pano_size(8192), (4096, 4));
        assert_eq!(super::pano_size(2048), (2048, 2));
        assert_eq!(super::pano_size(512), (512, 1));
        // Chaque pixel reduit est la moyenne de son carre (division entiere).
        let (w, h) = (4u32, 2u32);
        let rgba: Vec<u8> = [10, 20, 30, 40, 50, 60, 70, 81].iter().flat_map(|&v| [v, 255 - v, 7, 255]).collect();
        let (out, ow, oh) = super::downscale(&rgba, w, h, 2);
        assert_eq!((ow, oh), (2, 1));
        assert_eq!(out, vec![35, 220, 7, 255, 55, 199, 7, 255]);
        assert_eq!(super::downscale(&rgba, w, h, 1).0, rgba);
    }

    /// Les shaders se lisent et se valident (wgpu le fait au lancement : une erreur y arreterait le jeu).
    #[test]
    fn une_tranche_remplacee_donne_le_meme_maillage_que_tout_refaire() {
        use super::{pack, splice_plan, TVtx};
        use shared::blocks::*;
        use std::collections::HashMap;
        let mut chunks = HashMap::new();
        for cz in -1..2 {
            for cx in -1..2 {
                chunks.insert((cx, cz), shared::gen::generate(0, shared::gen::Seed::current(3), cx, cz));
            }
        }
        let before = crate::mesh::mesh_chunk(&chunks, 0, 0, None).unwrap();
        let old = pack(&before, 0.0, 0.0);
        // Un trou, une torche et un bloc de verre dans deux tranches, au bord de l'une d'elles.
        let c = chunks.get_mut(&(0, 0)).unwrap();
        let top = (0..shared::chunk::H).rev().find(|&y| c.get(5, y, 5) != AIR).unwrap();
        c.set(5, top, 5, AIR);
        c.set(6, top, 5, TORCH);
        c.set(5, 47, 5, GLASS);
        c.set(5, 48, 5, AIR);
        let after = crate::mesh::mesh_chunk(&chunks, 0, 0, None).unwrap();
        let whole = pack(&after, 0.0, 0.0);
        // La lumiere change jusqu'a quinze blocs des blocs changes : les tranches a seize blocs pres.
        let near = |y: usize| (0..super::SECTIONS).filter(move |s| s * 16 + 15 + 16 >= y && s * 16 <= y + 16).fold(0u32, |m, s| m | 1 << s);
        let mask = near(top) | near(47) | near(48);
        assert!(mask != crate::mesh::ALL_SECTIONS);
        let part = pack(&crate::mesh::mesh_sections(&chunks, 0, 0, None, None, mask).unwrap(), 0.0, 0.0);
        let (marks, segs) = splice_plan(&old.marks, &part, mask);
        assert_eq!(marks, whole.marks);
        for (list, (o, f, w)) in [(&old.ov, &part.ov, &whole.ov), (&old.tv, &part.tv, &whole.tv)].into_iter().enumerate() {
            let total = segs[list].iter().map(|g| g.0 + g.3).max().unwrap_or(0) as usize;
            let mut v = vec![TVtx { p: [0; 4], uv: [0; 2], color: [0; 4], light: [0; 4], tint: [0; 4] }; total * 4];
            for &(dst, from_old, src, len) in &segs[list] {
                let from = if from_old { o } else { f };
                v[dst as usize * 4..(dst + len) as usize * 4].copy_from_slice(&from[src as usize * 4..(src + len) as usize * 4]);
            }
            assert!(v == *w, "liste {list}");
        }
    }

    /// n° 2 : recompose par tranches, en enregistrements, deux fois de suite, le maillage redonne les sommets de celui
    /// qu'on aurait refait en entier.
    #[test]
    fn une_tranche_remplacee_en_enregistrements_redonne_tout_le_maillage() {
        use super::{list_totals, pack, splice_list, splice_plan, SpliceOp};
        use crate::faces::{expand, words, FULL};
        use shared::blocks::*;
        use std::collections::HashMap;
        let mut chunks = HashMap::new();
        for cz in -1..2 {
            for cx in -1..2 {
                chunks.insert((cx, cz), shared::gen::generate(0, shared::gen::Seed::current(3), cx, cz));
            }
        }
        let mut old = pack(&crate::mesh::mesh_chunk(&chunks, 0, 0, None).unwrap(), 0.0, 0.0);
        old.compact();
        let c = chunks.get_mut(&(0, 0)).unwrap();
        let top = (0..shared::chunk::H).rev().find(|&y| c.get(5, y, 5) != AIR).unwrap();
        c.set(5, top, 5, AIR);
        c.set(6, top, 5, TORCH);
        c.set(5, 47, 5, GLASS);
        c.set(5, 48, 5, AIR);
        let whole = pack(&crate::mesh::mesh_chunk(&chunks, 0, 0, None).unwrap(), 0.0, 0.0);
        let near = |y: usize| (0..super::SECTIONS).filter(move |s| s * 16 + 15 + 16 >= y && s * 16 <= y + 16).fold(0u32, |m, s| m | 1 << s);
        let mask = near(top) | near(47) | near(48);
        let mut part = pack(&crate::mesh::mesh_sections(&chunks, 0, 0, None, None, mask).unwrap(), 0.0, 0.0);
        part.compact();
        for list in 0..2 {
            // L'ancien maillage a la place 100 : ses enregistrements, puis ses sommets entiers.
            let mut arena = vec![[0u32; 6]; 1 << 20];
            let n = old.rec[list].len();
            arena[100..100 + n].copy_from_slice(&old.rec[list]);
            for (k, v) in old.full[list].iter().enumerate() {
                arena[100 + n + k] = words(v);
            }
            let mut at = (100u64, n as u32, old.full[list].len() as u32);
            let mut marks = old.marks;
            for round in 0..2 {
                let (m2, segs) = splice_plan(&marks, &part, mask);
                let t = list_totals(&m2);
                let total = if list == 0 { t[0] + t[1] + t[2] } else { t[3] };
                let dst = 200_000 * (round + 1);
                let ops = splice_list(Some(at), dst, total, &segs[list], true, &part.rec[list], &[], &part.full[list]);
                for op in ops {
                    match op {
                        SpliceOp::Copy { from, to, len } => {
                            let tmp: Vec<[u32; 6]> = arena[from as usize..(from + len) as usize].to_vec();
                            arena[to as usize..(to + len) as usize].copy_from_slice(&tmp);
                        }
                        SpliceOp::Write { to, data } => arena[to as usize..to as usize + data.len()].copy_from_slice(&data),
                    }
                }
                let want = if list == 0 { &whole.ov } else { &whole.tv };
                assert_eq!(want.len(), total as usize * 4);
                let fulls = dst + total as u64;
                for q in 0..total as usize {
                    let r = arena[dst as usize + q];
                    for c in 0..4u32 {
                        let got = if r[5] & FULL != 0 { arena[(fulls + (r[0] + c) as u64) as usize] } else { expand(&r, c) };
                        assert_eq!(got, words(&want[q * 4 + c as usize]), "liste {list}, tour {round}, carre {q}");
                    }
                }
                at = (dst, total, at.2 + part.full[list].len() as u32);
                marks = m2;
            }
        }
    }

    #[test]
    fn les_sommets_compacts_gardent_le_terrain() {
        use super::{pack, quad_indices, TVtx};
        use std::collections::HashMap;
        let seed = shared::gen::Seed::current(5);
        let mut chunks = HashMap::new();
        for cz in 3..6 {
            for cx in -7..-4 {
                chunks.insert((cx, cz), shared::gen::generate(0, seed, cx, cz));
            }
        }
        let m = crate::mesh::mesh_chunk(&chunks, -6, 4, None).expect("maillage");
        let (ox, oz) = (-6.0 * 16.0, 4.0 * 16.0);
        let p = pack(&m, ox, oz);
        assert_eq!(p.ov.len(), (m.oi.len() + m.oc.len() + m.oi2.len()) / 6 * 4);
        assert_eq!(p.tv.len(), m.ti.len() / 6 * 4);
        // Chaque sommet retrouve sa place a la precision pres.
        for (a, b) in m.ov.iter().chain(m.tv.iter()).map(|a| (a, TVtx::pack(a, ox, oz))) {
            let (pos, uv) = b.unpack(ox, oz);
            for d in 0..3 {
                assert!((pos[d] - a.pos[d]).abs() <= 0.5 / 2048.0 + 1e-4, "position {:?} -> {:?}", a.pos, pos);
            }
            assert!((uv[0] - a.uv[0]).abs() <= 1e-5 && (uv[1] - a.uv[1]).abs() <= 1e-5, "uv {:?} -> {:?}", a.uv, uv);
            assert_eq!((b.color, b.light, b.tint), (a.color, a.light, a.tint));
        }
        // Chaque liste garde tous ses carres, ranges par sorte puis par tranche : chaque carre d'une tranche et d'une
        // orientation est bien a sa place.
        let t = super::list_totals(&p.marks);
        for (k, (list, verts)) in [(&m.oi, &m.ov), (&m.oc, &m.ov), (&m.oi2, &m.ov), (&m.ti, &m.tv)].into_iter().enumerate() {
            assert_eq!(t[k] as usize, list.len() / 6);
            let base: usize = if k < 3 { t[..k].iter().sum::<u32>() as usize } else { 0 };
            let packed = if k < 3 { &p.ov } else { &p.tv };
            let mut want: Vec<Vec<u8>> = Vec::new();
            let mut got: Vec<Vec<u8>> = Vec::new();
            for (d, g) in (super::LIST_GROUPS[k]..super::LIST_GROUPS[k + 1]).enumerate() {
                for s in 0..super::SECTIONS {
                    for qi in (m.marks[s][k] / 6) as usize..(m.marks[s + 1][k] / 6) as usize {
                        let q = &list[qi * 6..qi * 6 + 6];
                        let v = &verts[q[0] as usize..q[0] as usize + 4];
                        if k < 2 && super::quad_dir(v) != d {
                            continue;
                        }
                        want.push(v.iter().flat_map(|a| bytemuck::bytes_of(&TVtx::pack(a, ox, oz)).to_vec()).collect());
                    }
                    for qi in p.marks[s][g]..p.marks[s + 1][g] {
                        let at = (base + qi as usize) * 4;
                        got.push(packed[at..at + 4].iter().flat_map(|a| bytemuck::bytes_of(a).to_vec()).collect());
                    }
                }
            }
            assert_eq!(want, got, "liste {k}");
        }
        // Le terrain a des faces dans les six orientations.
        for d in 0..6 {
            assert!(p.marks[super::SECTIONS][d] > p.marks[0][d], "orientation {d}");
        }
        assert_eq!(&quad_indices(2)[..], &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    }

    #[test]
    fn the_shaders_validate() {
        let horizon = crate::horizon::source();
        for (name, src) in [("shader.wgsl", include_str!("shader.wgsl")), ("post.wgsl", include_str!("post.wgsl")), ("horizon.wgsl", horizon.as_str())] {
            let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{name} : {}", e.emit_to_string(src)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{name} : {e:?}"));
        }
    }
}
