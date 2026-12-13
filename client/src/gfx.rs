//! Rendu wgpu : Vulkan en priorite, repli sur le backend natif si Vulkan est absent.
//! La scene est dessinee hors ecran, puis une passe finale ajoute les contours a l'encre
//! et l'interface.
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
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
    /// Debut de chaque tranche, en carres, dans chaque liste (voir `MeshData::marks`).
    pub marks: [[u32; 4]; SECTIONS + 1],
}

/// Range les carres de `m` liste par liste en sommets compacts (le chunk a son coin en `ox`, `oz`).
pub fn pack(m: &MeshData, ox: f32, oz: f32) -> Packed {
    let mut p = Packed::default();
    for (k, list) in [&m.oi, &m.oc, &m.oi2].into_iter().enumerate() {
        p.n[k] = (list.len() / 6) as u32;
        for q in list.chunks_exact(6) {
            p.ov.extend(m.ov[q[0] as usize..q[0] as usize + 4].iter().map(|v| TVtx::pack(v, ox, oz)));
        }
    }
    for q in m.ti.chunks_exact(6) {
        p.tv.extend(m.tv[q[0] as usize..q[0] as usize + 4].iter().map(|v| TVtx::pack(v, ox, oz)));
    }
    for (a, b) in p.marks.iter_mut().zip(m.marks.iter()) {
        *a = b.map(|i| i / 6);
    }
    p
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
pub const FAR: f32 = 600.0;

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
    /// Lumiere de chaque bloc du chunk : ciel dans les 4 bits hauts, blocs dans les 4 bas.
    pub light: Vec<u8>,
    /// Debut de chaque tranche de 16 couches dans `oi`, `oc`, `oi2` et `ti` (et leur fin, en dernier).
    pub marks: [[u32; 4]; SECTIONS + 1],
    /// Les faces de chaque tranche reliees par ce qu'on voit a travers (voir `mesh::section_links`).
    pub links: [u64; SECTIONS],
    /// Le meme maillage pret pour la carte, fait par le fil de maillage (sinon a l'envoi).
    pub packed: Option<Packed>,
}

/// Tranches de 16 couches d'un chunk.
pub const SECTIONS: usize = shared::chunk::H / 16;

/// La place d'un maillage dans le grand tampon du terrain (`terrain::Arena`), et le coin de son chunk (`origin`).
struct GpuMesh {
    v: crate::terrain::Lease,
    origin: u32,
    /// Carres des blocs pleins, puis des faces decoupees, puis de celles qui se voient des deux cotes.
    n: u32,
    nc: u32,
    n2: u32,
}

impl GpuMesh {
    /// L'appel qui dessine les carres `r` (comptes depuis le premier du maillage).
    fn cmd(&self, r: std::ops::Range<u32>) -> wgpu::util::DrawIndexedIndirectArgs {
        wgpu::util::DrawIndexedIndirectArgs { index_count: (r.end - r.start) * 6, instance_count: 1, first_index: r.start * 6, base_vertex: self.v.start as i32, first_instance: self.origin }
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
    marks: [[u32; 4]; SECTIONS + 1],
    /// La place du coin du chunk dans `Gfx::origins`.
    origin: u32,
    /// Les faces de chaque tranche reliees par ce qu'on voit a travers (voir `MeshData::links`).
    links: [u64; SECTIONS],
}

/// Les six directions des faces d'une tranche (voir `mesh::section_links`).
const DIRS6: [(i32, i32, i32); 6] = [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)];

/// Les tranches qu'on peut voir depuis la tranche de la camera, de proche en proche a travers ce qui laisse
/// passer la vue (l'algorithme des grottes de Tommaso Checchi) : on entre dans une tranche par une face, on n'en
/// ressort que par une face reliee a celle-ci, et toujours en s'eloignant de la camera. Les grottes fermees,
/// sous les pieds du joueur, ne sont pas dessinees. Par chunk, un bit par tranche.
fn caves(meshes: &HashMap<(i32, i32), ChunkMesh>, cam: Vec3, start: (i32, i32, i32)) -> HashMap<(i32, i32), u32> {
    let mut seen: HashMap<(i32, i32), u32> = HashMap::with_capacity(meshes.len());
    let mut queue = std::collections::VecDeque::new();
    seen.insert((start.0, start.2), 1 << start.1);
    queue.push_back((start, None::<usize>));
    while let Some(((cx, sy, cz), from)) = queue.pop_front() {
        let Some(m) = meshes.get(&(cx, cz)) else { continue };
        let links = m.links[sy as usize];
        for (f, d) in DIRS6.iter().enumerate() {
            if let Some(e) = from {
                if links >> (e * 6 + f) & 1 == 0 {
                    continue;
                }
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
            if !meshes.contains_key(&(n.0, n.2)) {
                continue;
            }
            let bits = seen.entry((n.0, n.2)).or_insert(0);
            if *bits >> n.1 & 1 == 0 {
                *bits |= 1 << n.1;
                // On entre dans la voisine par la face opposee.
                queue.push_back((n, Some(f ^ 1)));
            }
        }
    }
    seen
}

/// Les suites d'indices a dessiner dans la liste `col` (0 : blocs pleins, 1 : decoupes, 2 : vues des deux cotes,
/// 3 : transparentes) : les tranches de `mask`, les voisines fusionnees en un seul appel.
fn runs(marks: &[[u32; 4]; SECTIONS + 1], col: usize, mask: u32) -> impl Iterator<Item = std::ops::Range<u32>> + '_ {
    let mut s = 0;
    std::iter::from_fn(move || {
        while s < SECTIONS && (mask >> s & 1 == 0 || marks[s][col] == marks[s + 1][col]) {
            s += 1;
        }
        if s >= SECTIONS {
            return None;
        }
        let start = marks[s][col];
        while s < SECTIONS && (mask >> s & 1 == 1 || marks[s][col] == marks[s + 1][col]) {
            s += 1;
        }
        Some(start..marks[s][col])
    })
}

/// G21 : la grille des fondus, un octet par chunk, repliee sur 128 × 128 chunks.
const FADE_GRID: u32 = 128;

/// Le temps que la carte graphique passe sur chaque image (mode mesure, `EPICUBE_BENCH`) : deux horodatages,
/// au debut et a la fin de ses commandes, lus deux images plus tard pour ne jamais l'attendre.
struct GpuTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    reads: Vec<(wgpu::Buffer, Arc<std::sync::atomic::AtomicU8>)>,
    frame: usize,
    /// Nanosecondes par tic de l'horloge de la carte.
    period: f32,
}

const READ_FREE: u8 = 0;
const READ_WAIT: u8 = 1;
const READ_DONE: u8 = 2;

impl GpuTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTimer {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("chrono"), ty: wgpu::QueryType::Timestamp, count: 2 });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor { label: Some("chrono"), size: 16, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let reads = (0..4)
            .map(|_| (device.create_buffer(&wgpu::BufferDescriptor { label: Some("chrono"), size: 16, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), Arc::new(std::sync::atomic::AtomicU8::new(READ_FREE))))
            .collect();
        GpuTimer { set, resolve, reads, frame: 0, period: queue.get_timestamp_period() }
    }

    /// Les mesures arrivees (millisecondes).
    fn collect(&mut self, device: &wgpu::Device, out: &mut Vec<f32>) {
        device.poll(wgpu::Maintain::Poll);
        for (b, st) in &self.reads {
            if st.load(std::sync::atomic::Ordering::Acquire) == READ_DONE {
                {
                    let d = b.slice(..).get_mapped_range();
                    let t: &[u64] = bytemuck::cast_slice(&d);
                    if t[1] > t[0] {
                        out.push((t[1] - t[0]) as f32 * self.period / 1e6);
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

    /// La boule de centre `c` et de rayon `r` touche-t-elle le champ ?
    pub fn sees(&self, c: Vec3, r: f32) -> bool {
        let r = r + self.margin;
        self.planes.iter().all(|p| p.truncate().dot(c) + p.w >= -r)
    }
}

/// La boite [lo, hi] touche-t-elle la pyramide de vue ?
fn in_frustum(planes: &[glam::Vec4; 6], lo: Vec3, hi: Vec3) -> bool {
    planes.iter().all(|p| {
        // Le coin de la boite le plus avance dans le sens du plan.
        let v = Vec3::new(if p.x >= 0.0 { hi.x } else { lo.x }, if p.y >= 0.0 { hi.y } else { lo.y }, if p.z >= 0.0 { hi.z } else { lo.z });
        p.x * v.x + p.y * v.y + p.z * v.z + p.w >= 0.0
    })
}

/// Cibles hors ecran, recreees a chaque changement de taille.
struct Targets {
    color: wgpu::TextureView,
    depth_tex: wgpu::Texture,
    depth: wgpu::TextureView,
    /// La profondeur des blocs opaques, copiee avant l'eau : elle y lit sa profondeur (ordinateur seulement).
    depth_copy: Option<wgpu::Texture>,
    /// Ce que les blocs translucides lisent de la scene deja dessinee (groupe 1 du shader).
    scene_bind: wgpu::BindGroup,
    post_bind: wgpu::BindGroup,
    /// Scene encree, quand elle est calculee plus petite que l'ecran, et de quoi l'agrandir.
    ink: Option<wgpu::TextureView>,
    blit_bind: wgpu::BindGroup,
    /// Les effets en quart de resolution (ordinateur seulement).
    fx: Option<FxTargets>,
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
}

/// Ce que les cibles partagent d'une taille a l'autre.
struct TargetCtx {
    post_layout: wgpu::BindGroupLayout,
    scene_layout: wgpu::BindGroupLayout,
    pbuf: wgpu::Buffer,
    nearest: wgpu::Sampler,
    linear: wgpu::Sampler,
    /// Une image d'un pixel, pour les places vides des groupes.
    dummy: wgpu::TextureView,
    /// Un ordinateur avec une vraie carte : les effets lourds y sont permis.
    rich: bool,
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
    ent_buf: Dyn,
    over_buf: Dyn,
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
    /// Un chunk s'estompait a l'image d'avant : la grille des fondus est encore a envoyer.
    fade_was: bool,
    pub fade_secs: f32,
    t0: web_time::Instant,
    pub improved: bool,
    pipe_trans_depth: wgpu::RenderPipeline,
    ctx: TargetCtx,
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
    pipe_shadow: wgpu::RenderPipeline,
    pipe_shadow_cut: wgpu::RenderPipeline,
    /// Les passes des effets : les lumieres qui rayonnent, les rayons, le flou du halo, les nuages en volume.
    pipe_bright: wgpu::RenderPipeline,
    pipe_rays: wgpu::RenderPipeline,
    pipe_blur_h: wgpu::RenderPipeline,
    pipe_blur_v: wgpu::RenderPipeline,
    pipe_clouds: wgpu::RenderPipeline,
    /// Un ordinateur avec une vraie carte : relief profond, ombres, halo, rayons, nuages et eau profonde permis.
    pub rich: bool,
    pub meshes: HashMap<(i32, i32), ChunkMesh>,
    /// Les sommets de tout le terrain, chaque chunk a sa place (voir `terrain`).
    terrain_v: crate::terrain::Arena,
    /// Les indices des carres, les memes pour tous (`quad_indices`), et combien de carres ils couvrent.
    quad_ib: wgpu::Buffer,
    quad_cap: u32,
    /// Le coin de chaque chunk (x, z), lu par sommet du terrain d'apres le numero d'instance de l'appel.
    origins: wgpu::Buffer,
    origins_cap: u32,
    /// Les places libres dans `origins`.
    origins_free: Vec<u32>,
    origins_next: u32,
    tpipe_two: wgpu::RenderPipeline,
    tpipe_trans: wgpu::RenderPipeline,
    tpipe_shadow_cut: wgpu::RenderPipeline,
    /// Les appels de dessin du terrain de l'image, lus par la carte (`multi_draw_indexed_indirect`).
    cmd_buf: Dyn,
    /// La carte enchaine plusieurs appels de dessin en un seul (Vulkan, DirectX 12, Metal).
    multi_draw: bool,
    /// Mode mesure : le temps de la carte pour chaque image.
    timer: Option<GpuTimer>,
    /// Les temps mesures par la carte (millisecondes), depuis le debut de la mesure.
    pub gpu_times: Vec<f32>,
    /// Ne pas dessiner les grottes invisibles (EPICUBE_GROTTES=0 le coupe, pour comparer).
    pub cave_culling: bool,
    /// Les maillages envoyes depuis le lancement : la recherche des grottes visibles se refait quand il en vient.
    uploads: u64,
    /// La derniere recherche des tranches visibles a travers les grottes : depuis quelle tranche, apres combien
    /// d'envois et pour combien de chunks, et ce qu'elle a trouve (voir `caves`).
    cave: Option<((i32, i32, i32), u64, usize, HashMap<(i32, i32), u32>)>,
    pub backend: String,
    /// Aucune carte graphique utilisable : Windows calcule l'image sur le processeur, tres lentement.
    pub software: bool,
    /// De quoi refaire la surface d'affichage : sur un telephone, le systeme la retire quand l'application
    /// passe a l'arriere-plan et en donne une neuve a son retour.
    instance: wgpu::Instance,
    window: Arc<Window>,
    /// L'application est a l'arriere-plan : rien ne se dessine.
    pub asleep: bool,
    /// F2 : l'image a enregistrer apres la prochaine trame, et ce qu'il en est advenu.
    pub capture: Option<std::path::PathBuf>,
    /// G109 : la vue panoramique en cours, dessinee hors ecran au carre puis reduite (grabPanoramixScreenshot).
    pano: Option<Pano>,
    pub captured: Option<(std::path::PathBuf, bool)>,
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
}

/// Les couches de la carte de relief : une par page de l'atlas (une de plus si elles sont six, pour WebGL).
const RELIEF_LAYERS: u32 = if crate::atlas::PAGES % 6 == 0 { crate::atlas::PAGES as u32 + 1 } else { crate::atlas::PAGES as u32 };

/// La carte de relief d'un pixel (telephone, web : le relief se lit dans la clarte des textures).
fn relief_texture(device: &wgpu::Device, rich: bool) -> wgpu::Texture {
    let side = if rich { AT as u32 } else { 1 };
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("relief"),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: if rich { RELIEF_LAYERS } else { 2 } },
        mip_level_count: if rich { MIPS } else { 1 },
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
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
            view(1, &v.atlas),
            samp(2, &v.sampler),
            samp(3, &v.ui),
            view(4, &v.fade),
            view(5, &v.relief),
            samp(6, &v.linear),
            view(7, &v.shadow),
            samp(8, &v.compare),
        ],
    })
}

/// G109 : Minecraft dessine chaque vue d'un panorama en 4096 sur 4096, puis la reduit quatre fois (moyenne de
/// chaque carre de 4 sur 4) : des images de 1024 sur 1024.
pub const PANO_RENDER: u32 = 4096;
pub const PANO_SIDE: u32 = 1024;

/// G109 : la cible hors ecran d'une vue panoramique, sa reduction, et la taille de l'ecran a rendre ensuite.
struct Pano {
    tex: wgpu::Texture,
    factor: u32,
    saved: (u32, u32, f32),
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
const V2_ATTRS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

/// Niveaux de detail de l'atlas : chaque tuile de 64 px se reduit jusqu'a 1 px.
pub const MIPS: u32 = 7;

/// Les niveaux de detail d'un atlas `k` fois plus grand : un de plus par doublement, pour finir au meme pixel.
fn mips_for(k: usize) -> u32 {
    MIPS + k.max(1).trailing_zeros()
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

/// G110 : le coin (u, v) de la vue `face` (0 a 5) dans l'atlas ; elle y fait 0,5 de cote.
pub fn pano_uv(face: usize) -> (f32, f32) {
    ((face % 2) as f32 * 0.5, (PANO_LAYER + face / 4) as f32 + (face % 4 / 2) as f32 * 0.5)
}

fn write_atlas(queue: &wgpu::Queue, tex: &wgpu::Texture, square: &[u8], side: usize, page: usize) {
    let mut level = square[..side * side * 4].to_vec();
    let mut w = side;
    for mip in 0..mips_for(side / AT) {
        let origin = wgpu::Origin3d { x: 0, y: 0, z: page as u32 };
        queue.write_texture(
            wgpu::ImageCopyTexture { texture: tex, mip_level: mip, origin, aspect: wgpu::TextureAspect::All },
            &level,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(w as u32) },
            wgpu::Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
        );
        level = halve(&level, w);
        w /= 2;
    }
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
    let color = tex("scene", config.format, size, none).1;
    let (depth_tex, depth) = tex("profondeur", DEPTH_FORMAT, size, if c.rich { wgpu::TextureUsages::COPY_SRC } else { none });
    let depth_copy = c.rich.then(|| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("profondeur des blocs"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    });
    let copy_view = depth_copy.as_ref().map(|t| t.create_view(&Default::default()));
    let scene_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene deja dessinee"),
        layout: &c.scene_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(copy_view.as_ref().unwrap_or(&c.dummy)) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&c.nearest) },
        ],
    });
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
            clouds_bind: post_group(device, c, "nuages", d, &depth, d, d, d),
            a,
            b,
            rays,
            clouds,
        }
    });
    let post_bind = match &fx {
        Some(f) => post_group(device, c, "passe finale", &color, &depth, &f.a, &f.rays, &f.clouds),
        None => post_group(device, c, "passe finale", &color, &depth, d, d, d),
    };
    // Scene plus petite que l'ecran : une image intermediaire recoit les contours, puis est agrandie.
    let ink = (size != (config.width, config.height)).then(|| tex("encre", config.format, size, none).1);
    let blit_bind = post_group(device, c, "agrandissement", ink.as_ref().unwrap_or(&color), &depth, d, d, d);
    Targets { color, depth_tex, depth, depth_copy, scene_bind, post_bind, ink, blit_bind, fx }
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
        let (mut found, mut fallback) = (None, None);
        for &backends in tries {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..Default::default() });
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
                required_features: adapter.features() & (wgpu::Features::MULTI_DRAW_INDIRECT | wgpu::Features::INDIRECT_FIRST_INSTANCE | if std::env::var("EPICUBE_BENCH").is_ok() { wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS } else { wgpu::Features::empty() }) & if std::env::var("EPICUBE_MULTI").is_ok_and(|v| v == "0") { wgpu::Features::empty() } else { wgpu::Features::all() },
                // OpenGL n'offre pas toutes les limites habituelles : on prend ce que la carte sait faire.
                required_limits: if info.backend == wgpu::Backend::Gl {
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits())
                } else {
                    wgpu::Limits::default()
                },
                // En rendu logiciel la memoire est celle de l'ordinateur : on la reserve par petits blocs.
                memory_hints: if software { wgpu::MemoryHints::MemoryUsage } else { wgpu::MemoryHints::Performance },
            },
            None,
        ))
        .expect("impossible de creer le peripherique graphique");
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

        // Atlas de textures ; en 128 (`texres`), deux fois plus grand, si la carte le permet.
        let k = if crate::texres::scale() == 2 && device.limits().max_texture_dimension_2d >= 2 * AT as u32 { 2 } else { 1 };
        crate::texres::set_scale(k);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atlas"),
            // Une couche par page : le jeu, les mods, puis la suite du jeu (la suite du jeu, les blocs teints, les
            // pierres...). Chaque couche a ses niveaux de detail : une page ne deborde jamais sur l'autre.
            size: wgpu::Extent3d { width: (k * AT) as u32, height: (k * AT) as u32, depth_or_array_layers: ATLAS_LAYERS },
            mip_level_count: mips_for(k),
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        crate::demarrage::step("atlas");
        write_game_pages(&queue, &tex, atlas, k);
        crate::demarrage::step("shaders");
        let tex_view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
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
        let relief_tex = relief_texture(&device, rich);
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
                texture_entry(4, wgpu::TextureSampleType::Float { filterable: false }),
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
            ],
        });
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
            relief: relief_tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }),
            fade: fade_view,
            shadow: shadow_tex.create_view(&Default::default()),
            sampler,
            ui: ui_sampler,
            linear,
            compare,
        };
        let bind = scene_group(&device, &layout, &ubuf, &views);
        let nearest_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
            count: None,
        };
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
            entries: &[texture_entry(0, wgpu::TextureSampleType::Float { filterable: false }), nearest_entry(1)],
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
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ombres du soleil"),
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&views.atlas) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&views.sampler) },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("passe finale"),
            source: wgpu::ShaderSource::Wgsl(include_str!("post.wgsl").into()),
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

        // `depth` : None = pas de tampon de profondeur ; Some(ecrit) sinon.
        let make = |label: &str,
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
                depth_stencil: depth.map(|write| wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: write,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        let world = std::slice::from_ref(&world_layout);
        // Le terrain : ses sommets compacts, et le coin du chunk, un par appel (numero d'instance).
        let terrain_layouts = [
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<TVtx>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &TVTX_ATTRS },
            wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Instance, attributes: &ORIGIN_ATTRS },
        ];
        let terrain = &terrain_layouts[..];
        let pipe_opaque = make("opaque", &shader, &pl, "vs_main", "fs_opaque", world, None, Some(true), None);
        let pipe_solid = make("faces decoupees", &shader, &pl, "vs_terrain", "fs_opaque", terrain, None, Some(true), Some(wgpu::Face::Back));
        let pipe_full = make("blocs pleins", &shader, &pl, "vs_terrain", "fs_solid", terrain, None, Some(true), Some(wgpu::Face::Back));
        let tpipe_two = make("terrain vu des deux cotes", &shader, &pl, "vs_terrain", "fs_opaque", terrain, None, Some(true), None);
        let tpipe_trans = make("terrain transparent", &shader, &pl, "vs_terrain", "fs_trans", terrain, alpha, Some(false), None);
        let pipe_trans = make("transparent", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(false), None);
        let pipe_trans_depth = make("transparent, profondeur ecrite", &shader, &pl, "vs_main", "fs_trans", world, alpha, Some(true), None);
        // Le ciel, dessine apres le terrain au plan le plus lointain : la carte saute les pixels deja couverts (n° 23).
        let pipe_sky = make("ciel", &shader, &pl, "vs_sky", "fs_trans", world, alpha, Some(false), None);
        let pipe_ui = make("interface", &shader, &ui_pl, "vs_ui", "fs_ui", &[ui_layout], alpha, None, None);
        // Lueur : sans tenir compte de la profondeur, pour se voir a travers les murs.
        let pipe_glow = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lueur"),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: world, compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_glow",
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
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let pipe_through = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("a travers"),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: world, compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_trans",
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
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let pipe_post = make("passe finale", &post_shader, &post_pl, "vs_post", "fs_post", &[], None, None, None);
        let pipe_blit = make("agrandissement", &post_shader, &post_pl, "vs_post", "fs_blit", &[], None, None, None);
        // La carte des ombres : la profondeur seule, vue du soleil ; les faces decoupees (feuilles) gardent leurs trous.
        let shadow_pipe = |label: &str, vs: &str, buffers: &[wgpu::VertexBufferLayout], fs: Option<&str>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&shadow_pl),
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
                cache: None,
            })
        };
        let pipe_shadow = shadow_pipe("ombres du soleil", "vs_shadow_terrain", terrain, None);
        let tpipe_shadow_cut = shadow_pipe("ombres du soleil, terrain decoupe", "vs_shadow_terrain", terrain, Some("fs_shadow"));
        let pipe_shadow_cut = shadow_pipe("ombres du soleil, decoupees", "vs_shadow", world, Some("fs_shadow"));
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
                cache: None,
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
        let terrain_v = crate::terrain::Arena::new(&device, "terrain : sommets", std::mem::size_of::<TVtx>() as u64, 1 << 20, wgpu::BufferUsages::VERTEX);
        let quad_cap = 1 << 16;
        let quad_ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain : indices des carres"), contents: bytemuck::cast_slice(&quad_indices(quad_cap)), usage: wgpu::BufferUsages::INDEX });
        let origins_cap = 1024;
        let origins = device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : coins des chunks"), size: origins_cap as u64 * 8, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let cmd_buf = Dyn::with_usage(&device, 1 << 16, wgpu::BufferUsages::INDIRECT);
        let timer = device.features().contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS).then(|| GpuTimer::new(&device, &queue));
        let (ent_buf, over_buf, ui_buf, glow_buf, through_buf) = (dynbuf(), dynbuf(), dynbuf(), dynbuf(), dynbuf());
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
        let ctx = TargetCtx { post_layout, scene_layout, pbuf, nearest, linear, dummy, rich };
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
        Gfx {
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
            pipe_through,
            pipe_post,
            pipe_solid,
            pipe_full,
            pipe_blit,
            kept,
            pipe_sky,
            ent_buf,
            over_buf,
            glow_buf,
            through_buf,
            ui_buf,
            drawn: (0, 0),
            scale: 1.0,
            res: 1.0,
            win: (w, h),
            bind,
            fade_tex,
            fade_was: true,
            fade_secs: 0.75,
            t0: web_time::Instant::now(),
            improved: false,
            pipe_trans_depth,
            ctx,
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
            pipe_shadow,
            pipe_shadow_cut,
            pipe_bright,
            pipe_rays,
            pipe_blur_h,
            pipe_blur_v,
            pipe_clouds,
            rich,
            meshes: HashMap::new(),
            terrain_v,
            quad_ib,
            quad_cap,
            origins,
            origins_cap,
            origins_free: Vec::new(),
            origins_next: 0,
            tpipe_two,
            tpipe_trans,
            tpipe_shadow_cut,
            cmd_buf,
            multi_draw,
            timer,
            gpu_times: Vec::new(),
            cave_culling: std::env::var("EPICUBE_GROTTES").map_or(true, |v| v != "0"),
            uploads: 0,
            cave: None,
            backend,
            atlas_tex: tex,
            atlas_k: k,
            instance,
            window,
            asleep: false,
            capture: None,
            pano: None,
            captured: None,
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

    /// Textures des mods de la partie : un carre de AT pixels, range sous l'atlas du jeu.
    pub fn set_mod_atlas(&mut self, tiles: &[u8]) {
        self.sync();
        let k = self.atlas_k;
        write_atlas(&self.queue, &self.atlas_tex, &crate::texres::upscale(&tiles[..AT * AT * 4], AT, AT, k), k * AT, 1);
        if self.rich {
            write_atlas(&self.queue, &self.relief_tex, &crate::texres::lum_page(&tiles[..AT * AT * 4]), AT, 1);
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
    pub fn write_design(&mut self, tile: u16, px: &[u8]) {
        self.sync();
        self.write_rect(tile, px, 1, 2);
    }

    /// Ecrit l'image d'une carte ezu (deux tuiles sur deux) dans l'atlas, a tous les niveaux de detail.
    pub fn write_map(&mut self, tile: u16, px: &[u8]) {
        self.sync();
        self.write_rect(tile, px, 2, 2);
    }

    /// Ecrit une image de `wt` tuiles sur `ht` dans l'atlas, a partir de la tuile `tile` (son coin haut-gauche).
    fn write_rect(&mut self, tile: u16, px: &[u8], wt: usize, ht: usize) {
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
    fn scene_size(&self) -> (u32, u32) {
        (((self.config.width as f32 * self.scale).round() as u32).max(1), ((self.config.height as f32 * self.scale).round() as u32).max(1))
    }

    /// Change la resolution a laquelle la scene est calculee ; l'interface reste a la resolution de la fenetre.
    pub fn set_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.25, 1.0);
        if self.pano.is_none() && (scale - self.scale).abs() > 1e-3 {
            self.sync();
            self.scale = scale;
            self.targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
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

    pub fn size(&self) -> (f32, f32) {
        (self.config.width as f32, self.config.height as f32)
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
        self.targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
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
        self.targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
        self.pano = Some(Pano { tex, factor, saved });
    }

    /// G109 : le panorama est fini : retour a l'ecran.
    pub fn end_pano(&mut self) {
        self.sync();
        if let Some(p) = self.pano.take() {
            (self.config.width, self.config.height, self.scale) = p.saved;
            self.targets = make_targets(&self.device, &self.config, self.scene_size(), &self.ctx);
        }
    }

    pub fn in_pano(&self) -> bool {
        self.pano.is_some()
    }

    /// `i2` : triangles a dessiner des deux cotes, ranges a la suite de `i` dans le meme tampon.
    /// Loue la place d'un maillage dans le tampon du terrain et l'y ecrit.
    fn gpu_mesh(&mut self, v: &[TVtx], n: [u32; 3], origin: u32) -> Option<GpuMesh> {
        if v.is_empty() {
            return None;
        }
        let quads = (v.len() / 4) as u32;
        if quads > self.quad_cap {
            // Un chunk tres charge : les indices des carres s'allongent.
            self.quad_cap = quads.next_power_of_two();
            self.quad_ib = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain : indices des carres"), contents: bytemuck::cast_slice(&quad_indices(self.quad_cap)), usage: wgpu::BufferUsages::INDEX });
        }
        let vl = self.terrain_v.lease(&self.device, &self.queue, v.len() as u64);
        self.terrain_v.write(&self.queue, vl, v);
        Some(GpuMesh { v: vl, origin, n: n[0], nc: n[1], n2: n[2] })
    }

    /// Une place pour le coin d'un chunk.
    fn origin_slot(&mut self, key: (i32, i32)) -> u32 {
        let slot = self.origins_free.pop().unwrap_or_else(|| {
            self.origins_next += 1;
            self.origins_next - 1
        });
        if slot >= self.origins_cap {
            let cap = self.origins_cap * 2;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("terrain : coins des chunks"), size: cap as u64 * 8, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
            let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain : coins") });
            enc.copy_buffer_to_buffer(&self.origins, 0, &buf, 0, self.origins_cap as u64 * 8);
            self.queue.submit(Some(enc.finish()));
            (self.origins, self.origins_cap) = (buf, cap);
        }
        self.queue.write_buffer(&self.origins, slot as u64 * 8, bytemuck::cast_slice(&[key.0 * 16, key.1 * 16]));
        slot
    }

    /// Rend la place d'un maillage.
    fn free_mesh(&mut self, m: ChunkMesh) {
        for g in [m.opaque, m.trans].into_iter().flatten() {
            self.terrain_v.release(g.v);
        }
        self.origins_free.push(m.origin);
    }

    /// Le chunk n'est plus dessine (il s'est decharge).
    pub fn remove_mesh(&mut self, key: (i32, i32)) {
        self.sync();
        if let Some(m) = self.meshes.remove(&key) {
            self.free_mesh(m);
        }
    }

    /// Plus aucun chunk (on quitte la partie, ou le monde change).
    pub fn clear_meshes(&mut self) {
        self.sync();
        self.meshes.clear();
        self.terrain_v.clear();
        self.origins_free.clear();
        self.origins_next = 0;
        self.cave = None;
    }

    /// Ce que le terrain occupe dans la carte graphique (octets loues, octets reserves).
    pub fn terrain_bytes(&self) -> (u64, u64) {
        let v = std::mem::size_of::<TVtx>() as u64;
        (self.terrain_v.used() * v, self.terrain_v.capacity() * v + self.quad_cap as u64 * 24)
    }

    /// Dessine les appels `range` de `cmds` (deja copies dans `cmd_buf`) : en un seul appel si la carte sait les
    /// enchainer, un par un sinon.
    fn draw_kind<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cmds: &[wgpu::util::DrawIndexedIndirectArgs], range: std::ops::Range<usize>) {
        if range.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.terrain_v.buf.slice(..));
        pass.set_vertex_buffer(1, self.origins.slice(..));
        pass.set_index_buffer(self.quad_ib.slice(..), wgpu::IndexFormat::Uint32);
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
        // Un chunk remaille (un bloc qui change) ne refait pas son fondu.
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
        let origin = self.origin_slot(key);
        let (opaque, trans) = (self.gpu_mesh(&p.ov, p.n, origin), self.gpu_mesh(&p.tv, [0; 3], origin));
        let mesh = ChunkMesh { opaque, trans, lo, hi, born, marks: p.marks, links: m.links, origin };
        self.uploads += 1;
        self.meshes.insert(key, mesh);
    }

    /// Les blocs translucides du plus loin au plus proche, les particules, ce qui se voit a travers les murs, les lueurs.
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

    #[allow(clippy::too_many_arguments)]
    fn draw_translucent<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cmds: &[wgpu::util::DrawIndexedIndirectArgs], trans: std::ops::Range<usize>, over_n: u32, through_n: u32, glow_n: u32, planes: &[glam::Vec4; 6]) {
        pass.set_pipeline(&self.tpipe_trans);
        self.draw_kind(pass, cmds, trans);
        pass.set_pipeline(&self.pipe_trans);
        if !self.improved {
            if over_n > 0 {
                pass.set_vertex_buffer(0, self.over_buf.buf.slice(..));
                pass.draw(0..over_n, 0..1);
            }
            self.draw_kept(pass, Kept::Clouds, planes);
            self.draw_kept(pass, Kept::Weather, planes);
        }
        // G23 : le texte vu a travers les murs (Font.DisplayMode.SEE_THROUGH).
        if through_n > 0 {
            pass.set_pipeline(&self.pipe_through);
            pass.set_vertex_buffer(0, self.through_buf.buf.slice(..));
            pass.draw(0..through_n, 0..1);
        }
        // Lueur : la silhouette, par-dessus tout, meme derriere un mur.
        if glow_n > 0 {
            pass.set_pipeline(&self.pipe_glow);
            pass.set_vertex_buffer(0, self.glow_buf.buf.slice(..));
            pass.draw(0..glow_n, 0..1);
        }
    }

    /// `sky`, `ents`, `overlay` (transparent) et `ui` sont des listes de triangles non indexees.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        u: &Uniforms,
        post: Post,
        clear: [f32; 3],
        cam: Vec3,
        fwd: Vec3,
        ents: &[Vtx],
        overlay: &[Vtx],
        glow: &[Vtx],
        through: &[Vtx],
        ui: &[V2],
    ) {
        if self.asleep {
            return;
        }
        self.sync();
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
        let (w, h) = self.size();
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
            k: v3(f.sun_dir, 0.0),
            l: v3(f.sun_tint, 0.0),
            m: v3(f.zenith, 0.0),
            n: v3(f.horizon, 0.0),
        };
        write_belt(&self.device, &mut self.belt, &mut enc, &self.ctx.pbuf, bytemuck::bytes_of(&pu));

        // Chunks visibles : seuls ceux qui coupent la pyramide de vue sont dessines, du plus proche au plus lointain.
        let planes = frustum(&Mat4::from_cols_array_2d(&u.view_proj));
        let _ = fwd;
        // Les tranches qu'on peut voir a travers les grottes, depuis celle de la camera : refaites quand la camera
        // change de tranche ou qu'un maillage arrive. Hors du monde (au-dessus, en dessous, dans un chunk pas
        // encore maille), tout se voit.
        let start = ((cam.x / 16.0).floor() as i32, (cam.y / 16.0).floor() as i32, (cam.z / 16.0).floor() as i32);
        let cull = self.cave_culling && (0..SECTIONS as i32).contains(&start.1) && self.meshes.contains_key(&(start.0, start.2));
        if cull && !self.cave.as_ref().is_some_and(|c| c.0 == start && c.1 == self.uploads && c.2 == self.meshes.len()) {
            self.cave = Some((start, self.uploads, self.meshes.len(), caves(&self.meshes, cam, start)));
        }
        let cave = self.cave.as_ref().filter(|_| cull).map(|c| &c.3);
        // Dans chaque chunk visible, les tranches de 16 couches qui coupent la pyramide (un peu elargies : une
        // forme peut depasser de sa case) : les autres ne sont pas dessinees.
        let mut visible: Vec<(f32, &ChunkMesh, u32)> = self
            .meshes
            .iter()
            .filter_map(|(&(cx, cz), m)| {
                let lo = Vec3::new(cx as f32 * 16.0, m.lo, cz as f32 * 16.0);
                let hi = Vec3::new(lo.x + 16.0, m.hi, lo.z + 16.0);
                if !in_frustum(&planes, lo, hi) {
                    return None;
                }
                let mut mask = 0u32;
                let through = cave.map_or(u32::MAX, |c| c.get(&(cx, cz)).copied().unwrap_or(0));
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
                Some((d.x * d.x + d.z * d.z, m, mask))
            })
            .collect();
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // G21 : le fondu des chunks qui apparaissent (ChunkSectionFadeInTime) : de la couleur du brouillard a la leur.
        {
            let now = self.t0.elapsed().as_secs_f32();
            let mut grid = vec![255u8; (FADE_GRID * FADE_GRID) as usize];
            let mut fading = false;
            if self.fade_secs > 0.0 {
                for (&(cx, cz), m) in self.meshes.iter() {
                    let k = ((now - m.born) / self.fade_secs).clamp(0.0, 1.0);
                    if k < 1.0 {
                        let (x, z) = (cx.rem_euclid(FADE_GRID as i32) as u32, cz.rem_euclid(FADE_GRID as i32) as u32);
                        grid[(z * FADE_GRID + x) as usize] = (k * 255.0) as u8;
                        fading = true;
                    }
                }
            }
            // Rien ne s'estompe, ni maintenant ni a l'image d'avant : la grille, toute pleine, est deja la.
            let send = fading || self.fade_was;
            self.fade_was = fading;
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
            visible.iter().map(|(_, m, mask)| (0..4).flat_map(|col| runs(&m.marks, col, *mask)).map(|r| r.end - r.start).sum::<u32>()).sum::<u32>() * 2,
        );

        // Les appels de dessin du terrain, par sorte, copies en une fois pour la carte. Les ombres : tout ce qui est
        // autour de la camera ; la scene : les tranches visibles, du plus proche au plus lointain (les translucides,
        // a l'inverse).
        let mut cmds: Vec<wgpu::util::DrawIndexedIndirectArgs> = Vec::with_capacity(visible.len() * 8);
        let mut kinds: [std::ops::Range<usize>; KINDS] = Default::default();
        let shadows = self.shadow_size > 0 && u.fx[2] > 0.0;
        let shadow_key = (bytemuck::cast::<[[f32; 4]; 4], [u32; 16]>(u.shadow_vp), self.uploads, self.meshes.len(), self.shadow_size);
        let shadow_fresh = shadows && self.shadow_key != Some(shadow_key);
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
                    let col = kind as usize - Kind::Full as usize;
                    for (_, m, mask) in visible.iter() {
                        let Some(g) = &m.opaque else { continue };
                        let base = [0, g.n, g.n + g.nc][col];
                        cmds.extend(runs(&m.marks, col, *mask).map(|r| g.cmd(base + r.start..base + r.end)));
                    }
                }
                Kind::Trans => {
                    for (_, m, mask) in visible.iter().rev() {
                        let Some(g) = &m.trans else { continue };
                        cmds.extend(runs(&m.marks, 3, *mask).map(|r| g.cmd(r)));
                    }
                }
            }
            kinds[kind as usize] = start..cmds.len();
        }
        if self.multi_draw {
            let bytes: Vec<u8> = cmds.iter().flat_map(|c| c.as_bytes().to_vec()).collect();
            self.cmd_buf.fill_belt(&self.device, &mut self.belt, &mut enc, &bytes);
        }

        // Geometrie de l'image (ciel, creatures, effets, interface) : des tampons gardes d'une image a l'autre.
        let ent_n = self.ent_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ents);
        let over_n = self.over_buf.fill_belt(&self.device, &mut self.belt, &mut enc, overlay);
        let glow_n = self.glow_buf.fill_belt(&self.device, &mut self.belt, &mut enc, glow);
        let through_n = self.through_buf.fill_belt(&self.device, &mut self.belt, &mut enc, through);
        let ui_n = if self.pano.is_some() { 0 } else { self.ui_buf.fill_belt(&self.device, &mut self.belt, &mut enc, ui) };
        let color = |c: [f32; 3]| wgpu::Color { r: c[0] as f64, g: c[1] as f64, b: c[2] as f64, a: 1.0 };
        let scaled = self.targets.ink.is_some();

        let timing = self.timer.as_mut().and_then(|t| {
            t.collect(&self.device, &mut self.gpu_times);
            t.slot()
        });
        if let (Some(t), Some(_)) = (&self.timer, timing) {
            enc.write_timestamp(&t.set, 0);
        }
        // Passe 0 : les ombres du soleil, la profondeur de tout ce qui est autour de la camera, vue du soleil. Le
        // terrain n'y est redessine que si le soleil, la place de la camera ou le terrain ont change (n° 68) ; il est
        // garde a part, recopie, puis les creatures sont ajoutees par-dessus.
        if shadows {
            let ents_now = ent_n > 0;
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
                pass.set_pipeline(&self.pipe_shadow_cut);
                pass.set_vertex_buffer(0, self.ent_buf.buf.slice(..));
                pass.draw(0..ent_n, 0..1);
            }
            self.shadow_ents_was = ents_now;
        }
        // L'eau profonde lit la profondeur des blocs deja dessines : la scene se fait alors en deux passes, avec une
        // copie de la profondeur entre les deux. Sinon (telephones surtout), une seule passe.
        let split = u.fx[3] > 1.5 && self.targets.depth_copy.is_some();
        {
            // Passe 1 : la scene, hors ecran. L'alpha de l'image garde la lueur des blocs (le halo de la passe finale).
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.color,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { a: 0.0, ..color(clear) }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.targets.scene_bind, &[]);

            // Blocs pleins, du plus proche au plus lointain : les faces tournees vers l'arriere ne sont pas dessinees,
            // et ce qui est cache derriere un bloc deja trace est ecarte avant d'etre colorie.
            // Les blocs pleins et opaques d'abord, sans `discard`, puis les faces decoupees (feuilles, dalles...).
            for (pipe, kind) in [(&self.pipe_full, Kind::Full), (&self.pipe_solid, Kind::Cut)] {
                pass.set_pipeline(pipe);
                self.draw_kind(&mut pass, &cmds, kinds[kind as usize].clone());
            }
            // Formes vues des deux cotes (plantes, rails, fils), puis creatures et objets.
            pass.set_pipeline(&self.tpipe_two);
            self.draw_kind(&mut pass, &cmds, kinds[Kind::TwoSided as usize].clone());
            pass.set_pipeline(&self.pipe_opaque);
            if ent_n > 0 {
                pass.set_vertex_buffer(0, self.ent_buf.buf.slice(..));
                pass.draw(0..ent_n, 0..1);
            }
            // Le ciel, apres tout ce qui est opaque, au plan le plus lointain, sans ecrire la profondeur : seuls les
            // pixels encore vides sont colories (n° 23 ; avant, il etait dessine en entier puis recouvert).
            pass.set_pipeline(&self.pipe_sky);
            self.draw_kept(&mut pass, Kept::Sky, &planes);

            // G21 : transparence amelioree : particules et meteo avant les blocs translucides, en ecrivant la
            // profondeur : l'eau passe devant ce qui est derriere elle, et derriere ce qui est devant.
            if self.improved {
                pass.set_pipeline(&self.pipe_trans_depth);
                if over_n > 0 {
                    pass.set_vertex_buffer(0, self.over_buf.buf.slice(..));
                    pass.draw(0..over_n, 0..1);
                }
                self.draw_kept(&mut pass, Kept::Clouds, &planes);
                self.draw_kept(&mut pass, Kept::Weather, &planes);
            }
            if !split {
                self.draw_translucent(&mut pass, &cmds, kinds[Kind::Trans as usize].clone(), over_n, through_n, glow_n, &planes);
            }
        }
        if split {
            if let Some(copy) = &self.targets.depth_copy {
                enc.copy_texture_to_texture(self.targets.depth_tex.as_image_copy(), copy.as_image_copy(), copy.size());
            }
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene, translucide"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.color,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.targets.scene_bind, &[]);
            self.draw_translucent(&mut pass, &cmds, kinds[Kind::Trans as usize].clone(), over_n, through_n, glow_n, &planes);
        }
        // Les effets, au quart de la scene : les lumieres qui rayonnent (et le ciel autour du soleil), les rayons qui
        // en partent, le flou du halo en deux temps, les nuages en volume.
        if let Some(fx) = &self.targets.fx {
            let mut run = |target: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, bind: &wgpu::BindGroup| {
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
            };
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
            if clouds_on {
                run(&fx.clouds, &self.pipe_clouds, &fx.clouds_bind);
            }
        }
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
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, self.ui_buf.buf.slice(..));
                pass.draw(0..ui_n, 0..1);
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
            enc.write_timestamp(&t.set, 1);
            enc.resolve_query_set(&t.set, 0..2, &t.resolve, 0);
            enc.copy_buffer_to_buffer(&t.resolve, 0, &t.reads[k].0, 0, 16);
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
            let rgba = to_rgba(&b.slice(..).get_mapped_range(), bw, bh, row, self.config.format);
            if dev {
                let path = photo_path().unwrap_or_default();
                let ok = save_png(std::path::Path::new(&path), &rgba, bw, bh);
                eprintln!("Photo {} : {path}", if ok { "enregistree" } else { "ratee" });
                std::process::exit(0);
            }
            if let Some(path) = asked {
                let (rgba, bw, bh) = match &self.pano {
                    Some(p) => downscale(&rgba, bw, bh, p.factor),
                    None => (rgba, bw, bh),
                };
                let ok = path.parent().is_none_or(|d| std::fs::create_dir_all(d).is_ok()) && save_png(&path, &rgba, bw, bh);
                self.captured = Some((path, ok));
            }
        } else if let Some(path) = asked {
            self.captured = Some((path, false));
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
    std::fs::File::create(path)
        .ok()
        .and_then(|f| {
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().ok()?.write_image_data(rgba).ok()
        })
        .is_some()
}

#[cfg(test)]
mod tests {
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
    fn les_sommets_compacts_gardent_le_terrain() {
        use super::{pack, quad_indices};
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
        // Chaque carre, dans l'ordre de sa liste, retrouve ses sommets a la precision pres.
        let mut k = 0;
        for (n, (list, verts, packed)) in [(&m.oi, &m.ov, &p.ov), (&m.oc, &m.ov, &p.ov), (&m.oi2, &m.ov, &p.ov), (&m.ti, &m.tv, &p.tv)].into_iter().enumerate() {
            if n == 3 {
                k = 0;
            }
            for q in list.chunks_exact(6) {
                for j in 0..4 {
                    let (a, b) = (&verts[q[0] as usize + j], &packed[k * 4 + j]);
                    let (pos, uv) = b.unpack(ox, oz);
                    for d in 0..3 {
                        assert!((pos[d] - a.pos[d]).abs() <= 0.5 / 2048.0 + 1e-4, "position {:?} -> {:?}", a.pos, pos);
                    }
                    assert!((uv[0] - a.uv[0]).abs() <= 1e-5 && (uv[1] - a.uv[1]).abs() <= 1e-5, "uv {:?} -> {:?}", a.uv, uv);
                    assert_eq!((b.color, b.light, b.tint), (a.color, a.light, a.tint));
                }
                k += 1;
            }
        }
        // Les tranches, en carres.
        for (a, b) in p.marks.iter().zip(m.marks.iter()) {
            assert_eq!(a.map(|x| x * 6), *b);
        }
        assert_eq!(&quad_indices(2)[..], &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    }

    #[test]
    fn the_shaders_validate() {
        for (name, src) in [("shader.wgsl", include_str!("shader.wgsl")), ("post.wgsl", include_str!("post.wgsl"))] {
            let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{name} : {}", e.emit_to_string(src)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{name} : {e:?}"));
        }
    }
}
