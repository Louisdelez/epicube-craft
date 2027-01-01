//! Lot S6 du plan de la Terre : l'horizon, de ses pieds jusqu'a l'espace.
//!
//! La surface de la Terre est coupee en tuiles emboitees (`shared::planete::horizon`) : grosses au loin, fines de pres,
//! chacune a sa vraie place sur la boule. Le serveur les donne a la demande. Une tuile fait place a ses quatre enfants
//! quand on en approche ; avant cela, chaque sommet a glisse jusqu'a la surface de la tuile plus grosse : rien ne saute,
//! et deux tuiles voisines de tailles differentes se touchent sans marche. Les tuiles s'effacent la ou de vrais blocs
//! sont dessines.
//!
//! La precision : tout se place en `f64` depuis le centre de la Terre, puis se dessine en `f32` depuis l'oeil.
use crate::nuages::{Bruit, Nuages};
use glam::{DMat3, DVec3, Mat4, Vec3};
use shared::planete::astres::Ciel;
use shared::planete::{atmosphere, globe};
use shared::planete::horizon::{pi, Donnees, Tuile, N};
use std::collections::HashMap;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Une tuile se coupe quand l'oeil en est a moins de tant de fois son cote.
const PRES: f64 = 1.6;
/// Le niveau le plus fin qu'on demande : 2,2 m d'un point a l'autre ; plus pres, il y a les vrais blocs.
const FIN: u8 = 16;
/// Les tuiles gardees dans la carte, par tampons de `PAR`.
const GARDEES: usize = 1280;
const PAR: usize = 128;
/// Les tuiles demandees au serveur en meme temps.
const EN_ROUTE: usize = 48;
/// Jusqu'ou une tuile a sa copie abaissee, en metres : un peu plus que les vrais chunks ; et de combien elle descend, plus
/// que les plus hautes forets.
const TOUT_PRES: f32 = 700.0;
const ABAISSE: f32 = 32.0;
/// Les sommets d'une tuile : ses points, puis les quatre jupes qui descendent de ses bords.
const COTE: usize = N + 1;
const SOMMETS: usize = COTE * COTE + 4 * COTE;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Sommet {
    pos: [f32; 3],
    hausse: f32,
    n: [i8; 4],
    n_gros: [i8; 4],
    /// L'aspect de la tuile puis celui de la tuile du dessus : les deux plus presents, et la part du premier.
    m: [u8; 4],
    m_gros: [u8; 4],
    /// La surface des eaux et leur fond (voir `nappe`), pour l'une et pour l'autre.
    eau: [i16; 4],
}
const SOMMET: u64 = std::mem::size_of::<Sommet>() as u64;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance([[f32; 4]; 4]);

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Reglages {
    vp: [[f32; 4]; 4],
    plat: [[f32; 4]; 4],
    centre: [f32; 4],
    soleil: [f32; 4],
    chunk: [i32; 4],
    droite: [f32; 4],
    haut: [f32; 4],
    avant: [f32; 4],
    /// Du repere du joueur a l'espace, puis au cube des faces (par colonnes).
    espace: [[f32; 4]; 3],
    cube: [[f32; 4]; 3],
    /// Le temps qu'il fait (`shared::planete::climat`) : le cosinus et le sinus de la derive, les jours, la part de pluie d'ici.
    temps: [f32; 4],
    /// Les nuages : 1 s'ils se dessinent, de combien le ciel est au moins couvert, l'horloge, la part cachee du soleil.
    nuages: [f32; 4],
    /// La suite sert a `ciel.wgsl` (voir `HU`).
    lune: [f32; 4],
    lune_nord: [f32; 4],
    galaxie: [[f32; 4]; 3],
    lueur: [f32; 4],
    couche: [f32; 4],
    derive: [f32; 4],
    derive_haut: [f32; 4],
    jet: [f32; 4],
    ambiant: [f32; 4],
    /// Les quatre cyclones les plus proches (`air::Oeil`) : vers leur oeil et leur rayon ; puis leur phase, leur sens, leur etalement, s'ils ont un oeil.
    cyclones: [[f32; 4]; 8],
    aspects: Aspects,
}

/// Ce que montre chaque aspect du sol (voir `shared::planete::milieu::Aspect`) : sa couleur vue de loin et sa tuile, puis
/// la couleur moyenne de cette tuile et, d'une foret, la part de ses arbres qui perdent leurs feuilles.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Aspects {
    pub vus: [[f32; 4]; 256],
    pub tuiles: [[f32; 4]; 256],
}

/// Une tuile prete : ses donnees (ses enfants s'y accrochent), sa place dans la carte, son centre et ses axes.
struct Prete {
    d: Arc<Donnees>,
    place: usize,
    centre: DVec3,
    axes: DMat3,
    rayon: f64,
    eau: bool,
    vue: u64,
}

enum Etat {
    Demandee(Instant),
    /// Ses donnees sont la, un fil en fait les sommets.
    EnCours,
    Prete(Prete),
}

struct Faite {
    t: Tuile,
    d: Arc<Donnees>,
    sommets: Vec<Sommet>,
    centre: DVec3,
    axes: DMat3,
    rayon: f64,
    eau: bool,
}

/// Le joueur sur la boule : sa place, ses axes, et ce qui relie le monde plat a l'espace.
#[derive(Clone, Copy)]
pub struct Lieu {
    /// L'oeil dans l'espace, et son altitude.
    pub oeil: DVec3,
    pub altitude: f64,
    /// Les axes du joueur dans l'espace (y vers le haut).
    pub axes: DMat3,
    /// Du monde plat (autour de l'oeil) au repere du joueur : presque une rotation, avec la forme de la grille ici.
    pub s: DMat3,
}

impl Lieu {
    pub fn new(p: DVec3) -> Lieu {
        let oeil = globe::monde(p);
        let j = globe::repere(p);
        let haut = j.y_axis.normalize();
        let x = (j.x_axis - haut * j.x_axis.dot(haut)).normalize();
        let axes = DMat3::from_cols(x, haut, x.cross(haut));
        Lieu { oeil, altitude: shared::planete::profondeur::altitude(p), axes, s: axes.transpose() * j }
    }

    /// L'heure du soleil en ce lieu (0,25 : midi).
    pub fn heure_ici(&self, ciel: &Ciel) -> f64 {
        ciel.heure_solaire(self.oeil.y.atan2(self.oeil.x).to_degrees())
    }

    /// De combien l'horizon baisse vu d'ici, en radians.
    pub fn creux(&self) -> f64 {
        (globe::RAYON / (globe::RAYON + self.altitude.max(0.0))).acos()
    }
}

/// Ce que l'image demande a l'horizon.
pub struct Vue {
    pub lieu: Lieu,
    /// La projection, le regard (droite, haut, avant) dans le repere du joueur, et la tangente du demi-champ.
    pub proj: Mat4,
    pub regard: [Vec3; 3],
    pub champ: [f32; 2],
    /// L'oeil dans l'affichage plat.
    pub oeil_plat: Vec3,
    pub ciel: Ciel,
    /// Les nuages d'ici : la part du temps ou il pleut, de combien le ciel est au moins couvert, et l'horloge ; None : sans.
    pub nuages: Option<[f32; 3]>,
    /// La part du soleil que la lune cache, et la part de la lune dans l'ombre de la Terre.
    pub eclipse: [f32; 2],
    /// Les nuages et l'air d'ici, et ce qu'un orage laisse de jour.
    pub couches: Nuages,
    pub assombri: f32,
    /// De combien une averse est tout pres.
    pub averse: f32,
    /// Un eclair, a l'instant (0 a 1) : il allume les nuages du dedans.
    pub eclair: f32,
    /// La portee des vrais chunks.
    pub vue: i32,
    /// Combien de fois plus fin que d'ordinaire : le globe de la carte du monde, vu de loin par un champ etroit. Il se passe
    /// alors de l'eclat du soleil sur la mer.
    pub finesse: f64,
    /// L'eau se dessine a part, par-dessus la scene, et en renvoie les rives.
    pub mer: bool,
    /// Le pas de l'annee dont il montre la neige et les feuilles ; rien la ou il n'y a pas de saisons (l'Astral).
    pub saison: Option<usize>,
    pub aspects: Box<Aspects>,
}

pub struct Horizon {
    tuiles: HashMap<Tuile, Etat>,
    faites: (mpsc::Sender<Faite>, mpsc::Receiver<Faite>),
    libres: Vec<usize>,
    tampons: Vec<wgpu::Buffer>,
    indices: wgpu::Buffer,
    n_indices: u32,
    instances: wgpu::Buffer,
    reglages: wgpu::Buffer,
    /// Le groupe de la scene, celui de la voute et celui des nuages (chacun sans la texture ou il ecrit), et de quoi les refaire quand
    /// l'ecran change de taille.
    groupes: [wgpu::BindGroup; 4],
    layout: wgpu::BindGroupLayout,
    fixes: [wgpu::TextureView; 6],
    /// Les saisons (voir `saisons`) : leur carte, le pas de l'annee qu'elle montre, et celui que l'on calcule.
    saisons: wgpu::Texture,
    montre: Option<usize>,
    en_calcul: Option<(usize, mpsc::Receiver<Vec<u8>>)>,
    sampler: wgpu::Sampler,
    faits: [wgpu::TextureView; 2],
    taille: (u32, u32),
    pub bruit: Arc<Bruit>,
    avant: [wgpu::RenderPipeline; 4],
    /// Le ciel que l'eau renvoie (voir `reflets`), et la tranche a refaire (aucune encore : tout).
    reflets: [wgpu::TextureView; 3],
    tranche: Option<u32>,
    /// (la place dans la carte) des tuiles a dessiner, dans l'ordre des instances.
    dessin: Vec<usize>,
    /// Lesquelles ont de l'eau.
    mouillees: Vec<bool>,
    nuages: bool,
    /// Assez bas pour que l'eau renvoie les rives.
    mer: bool,
    /// Le sol, l'air, les nuages, et la mer reprise par-dessus.
    pipes: [wgpu::RenderPipeline; 4],
    pipes_ms: Option<[wgpu::RenderPipeline; 4]>,
    image: u64,
    /// Les tuiles a demander au serveur, a la prochaine occasion.
    demandes: Vec<Tuile>,
    pub actif: bool,
}

/// Le materiel et les groupes du moteur dont l'horizon se sert.
pub struct Moteur<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub scene: &'a wgpu::BindGroupLayout,
    pub deja: &'a wgpu::BindGroupLayout,
    pub format: wgpu::TextureFormat,
    pub profondeur: wgpu::TextureFormat,
    pub quatre: bool,
    pub vrais_chunks: &'a wgpu::Texture,
    pub cache: Option<&'a wgpu::PipelineCache>,
}

pub fn source() -> String {
    use crate::gfx::shader;
    format!("{}\n{}\n{}", shader("shader.wgsl", include_str!("shader.wgsl")), shader("horizon.wgsl", include_str!("horizon.wgsl")), shader("ciel.wgsl", include_str!("ciel.wgsl")))
}

/// La taille de la voute calculee d'avance, et le format de ce qui garde de vraies lumieres.
const VOUTE: (u32, u32) = (256, 160);
/// Le ciel que l'eau renvoie, et en combien d'images il se refait.
const REFLETS: (u32, u32) = (512, 320);
const TRANCHES: u32 = 8;
const LUMIERE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DISTANCE: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

fn toile(device: &wgpu::Device, nom: &str, format: wgpu::TextureFormat, (w, h): (u32, u32)) -> wgpu::TextureView {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(nom),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    t.create_view(&Default::default())
}
/// Le ciel que l'eau renvoie : en entier, net, et fondu (huit fois plus petit : ce que mille petites rides en renvoient ensemble).
fn reflets(device: &wgpu::Device) -> [wgpu::TextureView; 3] {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("reflets"),
        size: wgpu::Extent3d { width: REFLETS.0, height: REFLETS.1, depth_or_array_layers: 1 },
        mip_level_count: 4,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: LUMIERE,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let etage = |k: u32, n: Option<u32>| t.create_view(&wgpu::TextureViewDescriptor { base_mip_level: k, mip_level_count: n, ..Default::default() });
    [etage(0, None), etage(0, Some(1)), etage(3, Some(1))]
}
/// Le bruit des nuages, dans la carte.
fn relief(device: &wgpu::Device, queue: &wgpu::Queue, b: &Bruit) -> wgpu::TextureView {
    let cube = |n: usize| wgpu::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: n as u32 };
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("nuages : bruit"),
        size: cube(b.niveaux[0].0),
        mip_level_count: b.niveaux.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    for (k, (n, v)) in b.niveaux.iter().enumerate() {
        queue.write_texture(
            wgpu::ImageCopyTexture { texture: &t, mip_level: k as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            v,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(*n as u32 * 4), rows_per_image: Some(*n as u32) },
            cube(*n),
        );
    }
    t.create_view(&Default::default())
}
/// Un nombre sur seize bits (un infime y vaut zero).
fn demi(x: f32) -> u16 {
    let b = x.to_bits();
    let e = (b >> 23 & 0xFF) as i32 - 112;
    if e <= 0 { 0 } else { (b >> 16 & 0x8000) as u16 | (e.min(30) as u16) << 10 | (b >> 13 & 0x3FF) as u16 }
}
/// La table de la lumiere qui a deja rebondi dans l'air, dans la carte (voir `atmosphere::diffus`).
fn rebonds(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    use shared::planete::atmosphere::{diffus, DIFFUS};
    let taille = wgpu::Extent3d { width: DIFFUS[0] as u32, height: DIFFUS[1] as u32, depth_or_array_layers: 1 };
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ciel : rebonds"),
        size: taille,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: LUMIERE,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let v: Vec<u16> = diffus().iter().flat_map(|c| [c[0], c[1], c[2], 1.0].map(demi)).collect();
    queue.write_texture(
        wgpu::ImageCopyTexture { texture: &t, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        bytemuck::cast_slice(&v),
        wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(DIFFUS[0] as u32 * 8), rows_per_image: Some(DIFFUS[1] as u32) },
        taille,
    );
    t.create_view(&Default::default())
}
/// Les saisons, de loin : pour chaque lieu (une case de deux degres), l'altitude ou le sol commence a blanchir, et celle ou il est tout
/// blanc ; puis celle au-dessus de laquelle les arbres sont nus, et celle ou ils ont roussi (par trente-deux metres, depuis mille metres
/// sous la mer). Sous cette carte, une autre : l'altitude ou le gel a fane la moitie de l'herbe, et la part que la soif en a fanee.
const SAISONS: (usize, usize) = (180, 91);
fn saison_en(lat: f64, lon: f64, quand: usize) -> [[u8; 4]; 2] {
    use shared::planete::{feuillage, neige::Annee};
    let annee = Annee::en(lat, lon);
    let arbres = feuillage::Arbres::de(&annee, lat, quand);
    // Plus haut, il fait plus froid : la premiere altitude ou c'est vrai.
    let des = |oui: &dyn Fn(f64) -> bool| {
        let (mut bas, mut haut) = (0u32, 255u32);
        while bas < haut {
            let m = (bas + haut) / 2;
            if oui(m as f64 * 32.0 - 1000.0) { haut = m } else { bas = m + 1 }
        }
        bas as u8
    };
    let feuilles = |y: f64| arbres.feuilles(y as f32, arbres.d_ici());
    [
        [des(&|y| annee.neige(y, quand) >= 0.005), des(&|y| annee.neige(y, quand) >= 0.125), des(&|y| feuilles(y).0 < 0.5), des(&|y| feuilles(y).1 > 0.5)],
        [des(&|y| arbres.herbe(y as f32)[0] > 0.5), (arbres.herbe(0.0)[1] * 255.0) as u8, 0, 255],
    ]
}
fn saisons(quand: usize) -> Vec<u8> {
    let mut v = vec![[[255u8; 4]; 2]; SAISONS.0 * SAISONS.1];
    let lot = SAISONS.0 * SAISONS.1.div_ceil(3);
    std::thread::scope(|s| {
        for (k, bande) in v.chunks_mut(lot).enumerate() {
            s.spawn(move || {
                for (i, c) in bande.iter_mut().enumerate() {
                    let i = k * lot + i;
                    *c = saison_en(90.0 - 2.0 * (i / SAISONS.0) as f64, 2.0 * (i % SAISONS.0) as f64 - 180.0, quand);
                }
            });
        }
    });
    [0, 1].into_iter().flat_map(|k| v.iter().flat_map(move |c| c[k])).collect()
}
fn ecrire_les_saisons(queue: &wgpu::Queue, t: &wgpu::Texture, v: &[u8]) {
    queue.write_texture(
        wgpu::ImageCopyTexture { texture: t, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        v,
        wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(SAISONS.0 as u32 * 4), rows_per_image: Some(SAISONS.1 as u32 * 2) },
        t.size(),
    );
}
/// Ni neige, ni arbre nu, ni herbe seche.
fn sans_saison() -> Vec<u8> {
    let n = SAISONS.0 * SAISONS.1;
    [[255u8; 4], [255, 0, 0, 255]].into_iter().flat_map(|c| std::iter::repeat_n(c, n)).flatten().collect()
}
fn toile_des_saisons(m: &Moteur) -> wgpu::Texture {
    let t = m.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("saisons"),
        size: wgpu::Extent3d { width: SAISONS.0 as u32, height: SAISONS.1 as u32 * 2, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    ecrire_les_saisons(m.queue, &t, &sans_saison());
    t
}

/// Les quatre groupes : la scene lit tout ; la voute ne lit ni elle-meme ni les nuages ; les nuages lisent la voute ; et pour fondre les
/// reflets, eux a la place de la voute (`net`). `fixes` : les vrais
/// chunks, le bruit, la voute, une toile vide, et la lumiere qui a deja rebondi.
fn groupes(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, reglages: &wgpu::Buffer, fixes: &[wgpu::TextureView; 6], sampler: &wgpu::Sampler, faits: &[wgpu::TextureView; 2], net: &wgpu::TextureView) -> [wgpu::BindGroup; 4] {
    let [chunks, bruit, voute, vide, diffus, saisons] = fixes;
    let un = |voute: &wgpu::TextureView, couleur: &wgpu::TextureView, loin: &wgpu::TextureView| {
        let t = |binding: u32, v| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("horizon"),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: reglages.as_entire_binding() },
                t(2, chunks),
                t(3, voute),
                t(4, bruit),
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(sampler) },
                t(6, couleur),
                t(7, loin),
                t(8, diffus),
                t(9, saisons),
            ],
        })
    };
    [un(voute, &faits[0], &faits[1]), un(vide, vide, vide), un(voute, vide, vide), un(net, vide, vide)]
}

/// Les quatre cyclones les plus proches, pour `tourbillons`.
fn cyclones(ici: DVec3, jd: f64) -> [[f32; 4]; 8] {
    let mut v: Vec<_> = shared::planete::air::cyclones(jd).iter().copied().collect();
    v.sort_by(|a, b| b.d.dot(ici).total_cmp(&a.d.dot(ici)));
    let mut r = [[0.0; 4]; 8];
    for (o, r) in v.iter().zip(r.chunks_exact_mut(2)) {
        let (phase, sens) = o.phase(jd);
        r[0] = o.d.as_vec3().extend(o.rayon as f32).to_array();
        r[1] = [phase as f32, sens as f32, o.etale() as f32, o.ouvert() as u8 as f32];
    }
    r
}

impl Horizon {
    pub fn new(m: &Moteur) -> Horizon {
        let module = m.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("horizon"), source: wgpu::ShaderSource::Wgsl(source().into()) });
        let image = |binding: u32, filterable: bool, view_dimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension, multisampled: false },
            count: None,
        };
        let layout = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("horizon"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                image(2, false, wgpu::TextureViewDimension::D2),
                image(3, true, wgpu::TextureViewDimension::D2),
                image(4, true, wgpu::TextureViewDimension::D3),
                wgpu::BindGroupLayoutEntry { binding: 5, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                image(6, true, wgpu::TextureViewDimension::D2),
                image(7, false, wgpu::TextureViewDimension::D2),
                image(8, true, wgpu::TextureViewDimension::D2),
                image(9, true, wgpu::TextureViewDimension::D2),
            ],
        });
        let pl = m.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("horizon"), bind_group_layouts: &[m.scene, m.deja, &layout], push_constant_ranges: &[] });
        const SOMMETS_ATTRS: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Snorm8x4, 3 => Snorm8x4, 4 => Uint8x4, 9 => Uint8x4, 10 => Sint16x4];
        const INSTANCE_ATTRS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4];
        let pipe = |label: &str, vs: &str, fs: &str, sol: bool, n: u32| {
            let tampons = [
                wgpu::VertexBufferLayout { array_stride: SOMMET, step_mode: wgpu::VertexStepMode::Vertex, attributes: &SOMMETS_ATTRS },
                wgpu::VertexBufferLayout { array_stride: 64, step_mode: wgpu::VertexStepMode::Instance, attributes: &INSTANCE_ATTRS },
            ];
            m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &module, entry_point: vs, buffers: if sol { &tampons } else { &[] }, compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: fs,
                    targets: &[Some(if matches!(fs, "fs_nuages" | "fs_mer") {
                        wgpu::ColorTargetState { format: m.format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::COLOR }
                    } else {
                        wgpu::ColorTargetState { format: m.format, blend: None, write_mask: wgpu::ColorWrites::ALL }
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: m.profondeur,
                    depth_write_enabled: fs == "fs_horizon",
                    depth_compare: wgpu::CompareFunction::GreaterEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: n, ..Default::default() },
                multiview: None,
                cache: m.cache,
            })
        };
        let deux = |n| [pipe("horizon", "vs_horizon", "fs_horizon", true, n), pipe("l'air", "vs_air", "fs_air", false, n), pipe("les nuages", "vs_air", "fs_nuages", false, n), pipe("la mer", "vs_mer", "fs_mer", true, n)];
        // D'avance : la voute, puis les nuages et leur distance.
        let pipe_avant = |fs: &str, cibles: &[wgpu::TextureFormat]| {
            let cibles: Vec<_> = cibles.iter().map(|f| Some(wgpu::ColorTargetState { format: *f, blend: None, write_mask: wgpu::ColorWrites::ALL })).collect();
            m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &module, entry_point: "vs_plein", buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState { module: &module, entry_point: fs, targets: &cibles, compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: m.cache,
            })
        };
        let avant = [pipe_avant("fs_voute", &[LUMIERE]), pipe_avant("fs_couches", &[LUMIERE, DISTANCE]), pipe_avant("fs_reflets", &[LUMIERE]), pipe_avant("fs_flou", &[LUMIERE])];
        let reflets = reflets(m.device);
        let bruit = Arc::new(Bruit::nouveau());
        let sampler = m.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ciel"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let saisons = toile_des_saisons(m);
        let fixes = [m.vrais_chunks.create_view(&Default::default()), relief(m.device, m.queue, &bruit), toile(m.device, "voute", LUMIERE, VOUTE), toile(m.device, "vide", LUMIERE, (1, 1)), rebonds(m.device, m.queue), saisons.create_view(&Default::default())];
        let faits = [toile(m.device, "nuages", LUMIERE, (1, 1)), toile(m.device, "nuages : distance", DISTANCE, (1, 1))];
        let ix = indices();
        let reglages = m.device.create_buffer(&wgpu::BufferDescriptor { label: Some("horizon : reglages"), size: std::mem::size_of::<Reglages>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        Horizon {
            tuiles: HashMap::new(),
            faites: mpsc::channel(),
            libres: Vec::new(),
            tampons: Vec::new(),
            n_indices: ix.len() as u32,
            indices: wgpu::util::DeviceExt::create_buffer_init(m.device, &wgpu::util::BufferInitDescriptor { label: Some("horizon : indices"), contents: bytemuck::cast_slice(&ix), usage: wgpu::BufferUsages::INDEX }),
            instances: m.device.create_buffer(&wgpu::BufferDescriptor { label: Some("horizon : places"), size: GARDEES as u64 * 64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            groupes: groupes(m.device, &layout, &reglages, &fixes, &sampler, &faits, &reflets[1]),
            reglages,
            layout,
            fixes,
            saisons,
            montre: None,
            en_calcul: None,
            sampler,
            faits,
            taille: (1, 1),
            reflets,
            tranche: None,
            bruit,
            avant,
            dessin: Vec::new(),
            mouillees: Vec::new(),
            nuages: false,
            mer: false,
            pipes: deux(1),
            pipes_ms: m.quatre.then(|| deux(4)),
            image: 0,
            demandes: Vec::new(),
            actif: false,
        }
    }

    /// Des tuiles arrivent du serveur : un fil en fait les sommets.
    pub fn recevoir(&mut self, list: Vec<(Tuile, Vec<u8>)>) {
        for (t, b) in list {
            if !matches!(self.tuiles.get(&t), Some(Etat::Demandee(_))) {
                continue;
            }
            // Sans la tuile du dessus, on ne saurait pas ou glisser : elle est la, sauf si elle vient d'etre jetee.
            let gros = match t.parent().map(|p| self.tuiles.get(&p)) {
                None => None,
                Some(Some(Etat::Prete(p))) => Some(p.d.clone()),
                Some(_) => {
                    self.tuiles.remove(&t);
                    continue;
                }
            };
            self.tuiles.insert(t, Etat::EnCours);
            let retour = self.faites.0.clone();
            let travail = move || {
                // Une tuile illisible (un serveur abime) se montre comme une mer plate plutot que de se redemander sans fin.
                let d = Donnees::deballer(&b).unwrap_or_else(|| Donnees { h: vec![0; shared::planete::horizon::L.pow(2)], m: vec![[0, 0, 255]; shared::planete::horizon::L.pow(2)] });
                let _ = retour.send(faire(t, Arc::new(d), gros.as_deref()));
            };
            if !shared::fils::confier(shared::fils::Urgence::Proche, travail) {
                self.tuiles.remove(&t);
            }
        }
    }

    /// Les tuiles a demander au serveur (videes).
    pub fn demandes(&mut self) -> Vec<Tuile> {
        std::mem::take(&mut self.demandes)
    }

    /// La hauteur du sol dans cette direction de l'espace, d'apres la tuile la plus fine qu'on en a.
    pub fn sol(&self, d: DVec3) -> Option<f64> {
        let (x, z) = globe::colonne(d);
        let face = globe::face_de_x(x) as u8;
        let mut t = Tuile { face, niveau: 0, x: 0, z: 0 };
        let mut h = None;
        while let Some(Etat::Prete(p)) = self.tuiles.get(&t) {
            let (x0, z0) = t.point(0, 0);
            let (u, v) = (((x - x0) / t.pas()).clamp(0.0, N as f64 - 1e-3), ((z - z0) / t.pas()).clamp(0.0, N as f64 - 1e-3));
            let (i, j) = (u as i32, v as i32);
            let (a, b) = (u.fract(), v.fract());
            let c = |k: i32, l: i32| p.d.h[pi(i + k, j + l)] as f64;
            h = Some((c(0, 0) * (1.0 - a) + c(1, 0) * a) * (1.0 - b) + (c(0, 1) * (1.0 - a) + c(1, 1) * a) * b);
            let m = N as f64 / 2.0;
            t = t.enfants()[(u >= m) as usize + 2 * (v >= m) as usize];
        }
        h
    }

    /// (tuiles gardees, dessinees, attendues), pour l'ecran de mise au point.
    pub fn compte(&self) -> (usize, usize, usize) {
        let pretes = self.tuiles.values().filter(|e| matches!(e, Etat::Prete(_))).count();
        (pretes, self.dessin.len(), self.tuiles.len() - pretes)
    }

    /// Choisit les tuiles de cette image, et range tout dans la carte.
    pub fn image(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, vue: Option<Vue>) {
        self.dessin.clear();
        self.mouillees.clear();
        self.actif = vue.is_some();
        self.nuages = vue.as_ref().is_some_and(|v| v.nuages.is_some());
        self.mer = vue.as_ref().is_some_and(|v| v.mer && v.finesse <= 1.0 && (-0.5..6000.0).contains(&v.lieu.altitude));
        let Some(vue) = vue else {
            if !self.tuiles.is_empty() {
                // Hors de la Terre, tout s'oublie.
                self.tuiles.clear();
                self.libres.clear();
                self.tampons.clear();
                self.demandes.clear();
                while self.faites.1.try_recv().is_ok() {}
            }
            return;
        };
        self.image += 1;
        // Les tuiles faites entrent dans la carte, quelques-unes par image.
        for f in self.faites.1.try_iter().take(12).collect::<Vec<_>>() {
            if !matches!(self.tuiles.get(&f.t), Some(Etat::EnCours)) {
                continue;
            }
            let Some(place) = self.place(device) else {
                self.tuiles.remove(&f.t);
                continue;
            };
            queue.write_buffer(&self.tampons[place / PAR], (place % PAR) as u64 * SOMMETS as u64 * SOMMET, bytemuck::cast_slice(&f.sommets));
            self.tuiles.insert(f.t, Etat::Prete(Prete { d: f.d, place, centre: f.centre, axes: f.axes, rayon: f.rayon, eau: f.eau, vue: self.image }));
        }
        let maintenant = Instant::now();
        self.tuiles.retain(|_, e| !matches!(e, Etat::Demandee(t) if maintenant.duration_since(*t) > Duration::from_secs(15)));

        let l = &vue.lieu;
        let [droite, haut, avant] = vue.regard;
        let vp = vue.proj * Mat4::look_to_rh(Vec3::ZERO, avant, haut);
        let plans = plans(&vp);
        let cache = Horizon::cachee(l);
        let pres = PRES * vue.finesse;
        let versmoi = l.axes.transpose();
        let hors_champ = |o: Vec3, rayon: f64| plans.iter().any(|q| q.truncate().dot(o) + q.w < -rayon as f32);
        let mut manquent: Vec<(f64, Tuile)> = Vec::new();
        let mut choisies: Vec<(Tuile, f32)> = Vec::new();
        let mut pile: Vec<Tuile> = (0..6).map(|face| Tuile { face, niveau: 0, x: 0, z: 0 }).collect();
        for t in &pile {
            if !self.tuiles.contains_key(t) {
                manquent.push((0.0, *t));
            }
        }
        while let Some(t) = pile.pop() {
            let Some(Etat::Prete(p)) = self.tuiles.get_mut(&t) else { continue };
            p.vue = self.image;
            let d = ((p.centre - l.oeil).length() - p.rayon).max(0.0);
            if cache(p.centre, p.rayon) {
                continue;
            }
            // Une vue fine prend beaucoup de tuiles : celles qu'on ne voit pas attendent.
            if vue.finesse > 1.0 && hors_champ((versmoi * (p.centre - l.oeil)).as_vec3(), p.rayon) {
                continue;
            }
            let mut baisse = 0.0;
            // Le cote d'une tuile, a la louche : la grille etire ses cases d'un tiers au plus.
            if d < pres * cote(t) && t.niveau < FIN {
                let e = t.enfants();
                let mut toutes = true;
                for e in e {
                    match self.tuiles.get(&e) {
                        Some(Etat::Prete(_)) => {}
                        Some(_) => toutes = false,
                        None => {
                            toutes = false;
                            // Les plus grosses d'abord, puis les plus proches.
                            manquent.push((e.niveau as f64 + (d / cote(t)).min(4.0) * 0.2, e));
                        }
                    }
                }
                if toutes {
                    pile.extend(e);
                    continue;
                }
                // En attendant ses enfants, elle comble. Mais a grosses mailles, elle passe parfois au-dessus de la tete :
                // on se croirait sous un couvercle. Elle descend alors sous les pieds.
                if let (true, Some(Etat::Prete(p))) = (d <= 0.0, self.tuiles.get(&t)) {
                    baisse = au_dessus(t, &p.d, l);
                }
            }
            choisies.push((t, baisse));
        }
        // Ce qui manque part au serveur.
        let en_route = self.tuiles.values().filter(|e| !matches!(e, Etat::Prete(_))).count();
        manquent.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t) in manquent.into_iter().take(EN_ROUTE.saturating_sub(en_route)) {
            self.tuiles.insert(t, Etat::Demandee(maintenant));
            self.demandes.push(t);
        }
        // Les places : chaque tuile vue depuis l'oeil.
        let mut inst: Vec<Instance> = Vec::with_capacity(choisies.len());
        let mut dessous: Vec<(Instance, usize)> = Vec::new();
        for (t, baisse) in choisies {
            let Some(Etat::Prete(p)) = self.tuiles.get(&t) else { continue };
            let o = (versmoi * (p.centre - l.oeil)).as_vec3();
            if hors_champ(o, p.rayon) {
                continue;
            }
            let m = (versmoi * p.axes).as_mat3();
            // Elle a rejoint la tuile du dessus avant que celle-ci la remplace.
            let loin = if t.niveau == 0 { 1e12 } else { pres * cote(t) * 2.0 };
            let w = |v: Vec3, k: f32| [v.x, v.y, v.z, k];
            inst.push(Instance([w(m.x_axis, o.x), w(m.y_axis, o.y), w(m.z_axis, o.z), [(loin * 0.72) as f32, (loin * 0.98) as f32, (t.pas() * 1.5).clamp(4.0, 60_000.0) as f32, baisse]]));
            self.dessin.push(p.place);
            self.mouillees.push(p.eau);
            if o.length() - (p.rayon as f32) < TOUT_PRES {
                dessous.push((inst[inst.len() - 1], p.place));
            }
        }
        // Le lointain compte la hauteur des arbres : au bord des vrais chunks, il passe au-dessus de leur sol, et l'on
        // verrait le vide entre les deux. Une copie plus basse des tuiles proches ferme ce jour ; sous l'eau, elle passe juste sous le fond
        // (`au_loin` la reconnait a son signe).
        for (mut i, place) in dessous.into_iter().take(GARDEES.saturating_sub(inst.len())) {
            // (Une tuile deja descendue sous les pieds n'a pas son fond a sa place.)
            i.0[3][3] = if i.0[3][3] > 0.0 { i.0[3][3] + ABAISSE } else { -ABAISSE };
            inst.push(i);
            self.dessin.push(place);
            // (L'eau, elle, n'a qu'une surface.)
            self.mouillees.push(false);
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&inst));
        // Du repere du joueur au monde plat de l'affichage : la grille est droite sur quelques centaines de metres.
        let plat = Mat4::from_translation(vue.oeil_plat) * Mat4::from_mat3(l.s.inverse().as_mat3());
        let soleil = (versmoi * vue.ciel.vers_le_soleil()).as_vec3();
        let au_ciel = |d: DVec3, w: f32| (versmoi * d).as_vec3().extend(w).to_array();
        let c = &vue.couches;
        let astres = c.astres(l, &vue.ciel, vue.eclipse);
        let etoiles = globe_des_etoiles(&vue.ciel);
        let [bas, haut_] = c.origine(l.oeil).map(|o| o.as_vec3());
        let ambiant = atmosphere::moyenne(l.altitude.clamp(0.0, 6000.0), &astres, c.couche.brume as f64).as_vec3() + Vec3::new(0.030, 0.032, 0.040) * vue.eclair / c.expo;
        let centre = (versmoi * -l.oeil).as_vec3();
        let r = Reglages {
            vp: vp.to_cols_array_2d(),
            plat: plat.to_cols_array_2d(),
            centre: [centre.x, centre.y, centre.z, (l.oeil.length() - l.altitude) as f32],
            soleil: [soleil.x, soleil.y, soleil.z, l.altitude as f32],
            chunk: [(vue.oeil_plat.x / 16.0).floor() as i32, (vue.oeil_plat.z / 16.0).floor() as i32, vue.vue + 1, if self.mer { (1000.0 * ((3000.0 - l.altitude) / 1000.0).clamp(0.0, 1.0)) as i32 } else { 0 }],
            droite: (droite * vue.champ[0]).extend(0.0).to_array(),
            haut: (haut * vue.champ[1]).extend(vue.averse).to_array(),
            avant: avant.extend((vue.finesse > 1.0) as u8 as f32).to_array(),
            espace: colonnes(l.axes),
            // Le vent pousse les nuages vers l'est, d'une dizaine de metres par seconde.
            cube: colonnes(globe::ROTATION.transpose() * DMat3::from_rotation_z(-vue.nuages.map_or(0.0, |n| n[2] as f64) * 9.0 / globe::RAYON) * l.axes),
            temps: {
                let (a, t) = shared::planete::climat::derive(vue.ciel.jd);
                [a.cos() as f32, a.sin() as f32, t as f32, vue.nuages.map_or(0.0, |n| n[0])]
            },
            nuages: [vue.nuages.is_some() as u8 as f32, vue.nuages.map_or(0.0, |n| n[1]), vue.nuages.map_or(0.0, |n| n[2]), vue.eclipse[0]],
            lune: au_ciel(vue.ciel.vers_la_lune(l.oeil), astres[1].force as f32),
            lune_nord: au_ciel(etoiles * DVec3::new(0.0, -0.3978, 0.9175), (shared::planete::astres::R_LUNE / (vue.ciel.lune - l.oeil).length()) as f32),
            galaxie: colonnes(GALAXIE.transpose() * etoiles.transpose() * l.axes),
            lueur: [c.expo, c.couche.brume, nuit(&astres, l), astres[0].force as f32],
            couche: [c.couche.bas, c.couche.haut, c.couche.tas, vue.nuages.map_or(0.0, |n| n[1])],
            derive: bas.extend(c.couche.couvert).to_array(),
            derive_haut: haut_.extend(c.couche.voile).to_array(),
            jet: c.jet().as_vec3().extend(vue.assombri).to_array(),
            ambiant: ambiant.extend(vue.eclipse[1]).to_array(),
            cyclones: cyclones(l.oeil.normalize(), vue.ciel.jd),
            aspects: *vue.aspects,
        };
        queue.write_buffer(&self.reglages, 0, bytemuck::bytes_of(&r));
        self.suivre_les_saisons(queue, vue.saison);
    }

    /// Tous les cinq jours, la neige avance ou recule, les arbres changent : un fil refait leur carte.
    fn suivre_les_saisons(&mut self, queue: &wgpu::Queue, quand: Option<usize>) {
        let Some(quand) = quand else {
            if self.montre.take().is_some() {
                ecrire_les_saisons(queue, &self.saisons, &sans_saison());
            }
            return;
        };
        if let Some((q, v)) = self.en_calcul.as_ref().and_then(|(q, r)| r.try_recv().ok().map(|v| (*q, v))) {
            (self.montre, self.en_calcul) = (Some(q), None);
            ecrire_les_saisons(queue, &self.saisons, &v);
        }
        if self.montre != Some(quand) && self.en_calcul.is_none() {
            let (envoi, retour) = mpsc::channel();
            self.en_calcul = Some((quand, retour));
            std::thread::spawn(move || envoi.send(saisons(quand)));
        }
    }

    /// Une place libre dans la carte ; au besoin, celle de la tuile qu'on n'a pas regardee depuis le plus longtemps.
    fn place(&mut self, device: &wgpu::Device) -> Option<usize> {
        if let Some(p) = self.libres.pop() {
            return Some(p);
        }
        if self.tampons.len() * PAR < GARDEES {
            let n = self.tampons.len();
            self.tampons.push(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("horizon : sommets"),
                size: (PAR * SOMMETS) as u64 * SOMMET,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.libres.extend((n * PAR + 1..(n + 1) * PAR).rev());
            return Some(n * PAR);
        }
        let (t, vue) = self.tuiles.iter().filter_map(|(t, e)| if let Etat::Prete(p) = e { Some((*t, p.vue)) } else { None }).min_by_key(|(t, v)| (*v, u8::MAX - t.niveau))?;
        if vue + 2 >= self.image {
            return None;
        }
        match self.tuiles.remove(&t) {
            Some(Etat::Prete(p)) => Some(p.place),
            _ => None,
        }
    }

    /// Ce que l'arrondi de la Terre cache a l'oeil : (centre, rayon) d'une tuile -> cachee.
    fn cachee(l: &Lieu) -> impl Fn(DVec3, f64) -> bool {
        // Les poles etires, l'ellipsoide est une boule.
        let rond = |p: DVec3| DVec3::new(p.x, p.y, p.z / (1.0 - globe::APLATISSEMENT));
        let oeil = rond(l.oeil);
        // La mer la plus basse sous le relief : 500 m sous le niveau de l'ellipsoide.
        let r = globe::GRAND_AXE - 500.0;
        let vers_l_horizon = (oeil.length_squared() - r * r).max(0.0).sqrt();
        move |c, rayon| (rond(c) - oeil).length() - rayon * 1.01 > vers_l_horizon + ((r + 9500.0).powi(2) - r * r).sqrt()
    }

    pub fn dessiner<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, quatre: bool, multi: bool) {
        let _ = multi;
        if !self.actif {
            return;
        }
        let [sol, air, ..] = if quatre { self.pipes_ms.as_ref().unwrap_or(&self.pipes) } else { &self.pipes };
        pass.set_bind_group(2, &self.groupes[0], &[]);
        self.tuiles_dans(pass, sol, false);
        // Le ciel derriere, la ou rien n'est dessine.
        pass.set_pipeline(air);
        pass.draw(0..3, 0..1);
    }

    /// La mer et les lacs, une fois la scene dessinee (voir `fs_mer`).
    pub fn dessiner_mer<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, quatre: bool) {
        if self.actif && self.mer {
            pass.set_bind_group(2, &self.groupes[0], &[]);
            self.tuiles_dans(pass, &if quatre { self.pipes_ms.as_ref().unwrap_or(&self.pipes) } else { &self.pipes }[3], true);
        }
    }

    fn tuiles_dans<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, pipe: &'a wgpu::RenderPipeline, eau: bool) {
        if !self.dessin.is_empty() {
            pass.set_pipeline(pipe);
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.set_vertex_buffer(1, self.instances.slice(..));
            let mut tampon = usize::MAX;
            for (k, &place) in self.dessin.iter().enumerate().filter(|(k, _)| !eau || self.mouillees[*k]) {
                if place / PAR != tampon {
                    tampon = place / PAR;
                    pass.set_vertex_buffer(0, self.tampons[tampon].slice(..));
                }
                pass.draw_indexed(0..self.n_indices, ((place % PAR) * SOMMETS) as i32, k as u32..k as u32 + 1);
            }
        }
    }

    /// Tout le ciel d'ici, nuages compris, pour ce que l'eau en renvoie.
    pub fn reflets(&self) -> &wgpu::TextureView {
        &self.reflets[0]
    }

    /// Avant la scene : la lumiere de toute la voute, puis les nuages, a la moitie de sa taille.
    pub fn preparer(&mut self, device: &wgpu::Device, enc: &mut wgpu::CommandEncoder, scene: [&wgpu::BindGroup; 2], taille: (u32, u32)) {
        if !self.actif {
            return;
        }
        let taille = (taille.0.div_ceil(2).max(1), taille.1.div_ceil(2).max(1));
        if taille != self.taille {
            self.taille = taille;
            self.faits = [toile(device, "nuages", LUMIERE, taille), toile(device, "nuages : distance", DISTANCE, taille)];
            self.groupes = groupes(device, &self.layout, &self.reglages, &self.fixes, &self.sampler, &self.faits, &self.reflets[1]);
        }
        // `tranche` : celle-la seulement, le reste demeure.
        let mut passe = |pipe: &wgpu::RenderPipeline, cibles: &[&wgpu::TextureView], groupe: &wgpu::BindGroup, tranche: Option<u32>| {
            let load = if tranche.is_some() { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) };
            let cibles: Vec<_> = cibles.iter().map(|view| Some(wgpu::RenderPassColorAttachment { view, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })).collect();
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("ciel"), color_attachments: &cibles, depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None });
            p.set_pipeline(pipe);
            p.set_bind_group(0, scene[0], &[]);
            p.set_bind_group(1, scene[1], &[]);
            p.set_bind_group(2, groupe, &[]);
            if let Some(k) = tranche {
                p.set_scissor_rect(0, REFLETS.1 / TRANCHES * k, REFLETS.0, REFLETS.1 / TRANCHES);
            }
            p.draw(0..3, 0..1);
        };
        passe(&self.avant[0], &[&self.fixes[2]], &self.groupes[1], None);
        if self.nuages {
            passe(&self.avant[1], &[&self.faits[0], &self.faits[1]], &self.groupes[2], None);
        }
        // Le ciel que l'eau renvoie change peu d'une image a l'autre : une tranche a la fois.
        passe(&self.avant[2], &[&self.reflets[1]], &self.groupes[2], self.tranche);
        passe(&self.avant[3], &[&self.reflets[2]], &self.groupes[3], None);
        self.tranche = Some(self.tranche.map_or(0, |k| (k + 1) % TRANCHES));
    }

    /// Les nuages, apres les astres et avant ce qui est translucide : les montagnes les percent.
    pub fn dessiner_nuages<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, quatre: bool) {
        if self.actif && self.nuages {
            pass.set_pipeline(&if quatre { self.pipes_ms.as_ref().unwrap_or(&self.pipes) } else { &self.pipes }[2]);
            pass.set_bind_group(2, &self.groupes[0], &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Du repere des etoiles (celui de la Terre en l'an 2000) a l'espace.
fn globe_des_etoiles(c: &Ciel) -> DMat3 {
    shared::planete::astres::tourne(c.jd)
}
/// Du repere des etoiles a celui de la Voie lactee (Hipparcos, 1997) : x vers son centre, z vers son pole nord ; par lignes.
const GALAXIE: DMat3 = DMat3::from_cols(
    DVec3::new(-0.054_875_560_4, -0.873_437_090_2, -0.483_835_015_5),
    DVec3::new(0.494_109_427_9, -0.444_829_630_0, 0.746_982_244_5),
    DVec3::new(-0.867_666_149_0, -0.198_076_373_4, 0.455_983_776_2),
);
/// Combien la nuit est noire (1 : on voit la Voie lactee) : le soleil a dix-huit degres sous l'horizon, et pas de lune, ou peu.
pub fn nuit(astres: &[atmosphere::Astre; 2], l: &Lieu) -> f32 {
    // Hors de l'air, le ciel est toujours noir.
    let espace = ((l.altitude - 12_000.0) / 40_000.0).clamp(0.0, 1.0);
    let t = ((-astres[0].vers.y - l.creux().sin() - 0.07) / 0.22).clamp(0.0, 1.0);
    let lune = astres[1].force / atmosphere::LUNE * (astres[1].vers.y * 3.0).clamp(0.0, 1.0);
    ((t * t * (3.0 - 2.0 * t)).max(espace) * (1.0 - 0.7 * lune.min(1.0))) as f32
}
/// Combien les etoiles se voient : les plus brillantes des que le soleil est a quatre degres sous l'horizon, toutes a douze ; et
/// quelques-unes pendant une eclipse totale.
pub fn etoiles(astres: &[atmosphere::Astre; 2], l: &Lieu) -> f32 {
    let t = ((-astres[0].vers.y - l.creux().sin() - 0.07) / 0.14).clamp(0.0, 1.0);
    let totale = ((0.02 - astres[0].force) / 0.02).clamp(0.0, 1.0) * 0.6;
    (t * t * (3.0 - 2.0 * t)).max(totale) as f32
}

/// De combien abaisser cette tuile pour qu'elle passe sous l'oeil, la ou il se trouve : 0 si elle y passe deja.
fn au_dessus(t: Tuile, d: &Donnees, l: &Lieu) -> f32 {
    let (x, z) = globe::colonne(l.oeil.normalize());
    let (x0, z0) = t.point(0, 0);
    let (i, j) = (((x - x0) / t.pas()).floor(), ((z - z0) / t.pas()).floor());
    if globe::face_de_x(x) != t.face as usize || !(0.0..N as f64).contains(&i) || !(0.0..N as f64).contains(&j) {
        return 0.0;
    }
    let (i, j) = (i as i32, j as i32);
    let haut = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|k| d.h[pi(i + k.0, j + k.1)]).max().unwrap_or(0) as f64;
    // Dix metres sous l'oeil ; jamais plus d'un kilometre et demi, sous terre l'horizon ne se voit pas.
    if haut > l.altitude { (haut - l.altitude + 10.0).min(1500.0) as f32 } else { 0.0 }
}

/// Une matrice, comme les shaders la lisent.
fn colonnes(m: DMat3) -> [[f32; 4]; 3] {
    [m.x_axis, m.y_axis, m.z_axis].map(|c| c.as_vec3().extend(0.0).to_array())
}

/// Le cote moyen d'une tuile, en metres.
fn cote(t: Tuile) -> f64 {
    10_007_000.0 / (1u64 << t.niveau) as f64
}

/// Les plans du champ de vision (vers l'interieur), sans celui du fond.
fn plans(vp: &Mat4) -> [glam::Vec4; 4] {
    let (x, y, w) = (vp.row(0), vp.row(1), vp.row(3));
    [w + x, w - x, w + y, w - y].map(|p| p / p.truncate().length())
}

/// Deux triangles par case, la diagonale toujours du meme cote (`faire` s'appuie dessus), puis les jupes, vues des deux
/// cotes de la tuile.
fn indices() -> Vec<u16> {
    let p = |i: usize, j: usize| (j * COTE + i) as u16;
    let mut v = Vec::with_capacity(N * N * 6 + 4 * N * 6);
    for j in 0..N {
        for i in 0..N {
            v.extend([p(i, j), p(i, j + 1), p(i + 1, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)]);
        }
    }
    for b in 0..4 {
        for k in 0..N {
            let bord = |k: usize| match b {
                0 => p(k, 0),
                1 => p(k, N),
                2 => p(0, k),
                _ => p(N, k),
            };
            let bas = |k: usize| (COTE * COTE + b * COTE + k) as u16;
            v.extend([bord(k), bord(k + 1), bas(k), bord(k + 1), bas(k + 1), bas(k)]);
        }
    }
    v
}

/// L'eau en un point d'une tuile : la hauteur de sa surface et celle de son fond, comptees depuis celle du point, en demi-metres. Sur une
/// rive, la surface est celle des eaux d'a cote, qui passe sous la terre ; loin de toute eau, elle est bien plus bas.
fn nappe(d: &Donnees, i: i32, j: i32) -> [i16; 2] {
    let mouille = |i: i32, j: i32| {
        let m = d.m[pi(i, j)];
        if m[2] >= 128 { m[0] < 2 } else { m[1] < 2 }
    };
    let h = d.h[pi(i, j)] as f32;
    if mouille(i, j) {
        // Une eau seule dit sa profondeur, ou qu'on ne la sait pas ; melee a autre chose, elle n'est guere profonde.
        let m = d.m[pi(i, j)];
        return [0, -match m { [0..=1, 2..=255, 254..=255] => (m[1] as i16 - 2).max(1), [0..=1, _, 254..=255] | [0..=1, 0..=1, _] => 160, _ => 6 }];
    }
    // (Les six points avec qui il fait des triangles, voir `indices`.)
    let (mut s, mut n) = (0.0f32, 0.0f32);
    for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)] {
        if mouille(i + x, j + z) {
            (s, n) = (s + d.h[pi(i + x, j + z)] as f32, n + 1.0);
        }
    }
    [if n > 0.0 { ((s / n - h) * 2.0).round().clamp(-32_000.0, -1.0) as i16 } else { -60 }, 0]
}

/// Les sommets d'une tuile : chaque point a sa vraie place, la hauteur qui le separe de la tuile du dessus (`gros`), la
/// pente et la matiere de l'une et de l'autre.
fn faire(t: Tuile, d: Arc<Donnees>, gros: Option<&Donnees>) -> Faite {
    let n = N as i32;
    let milieu = t.point(n / 2, n / 2);
    let centre = globe::monde(DVec3::new(milieu.0, d.h[pi(n / 2, n / 2)] as f64, milieu.1));
    let axes = Lieu::new(DVec3::new(milieu.0, 0.0, milieu.1)).axes;
    let tourne = axes.transpose();
    let place = |t: Tuile, i: i32, j: i32, h: i16| {
        let (x, z) = t.point(i, j);
        tourne * (globe::monde(DVec3::new(x, h as f64, z)) - centre)
    };
    let pas = cote(t) / N as f64;
    let pente = |d: &Donnees, i: i32, j: i32, pas: f64| {
        let h = |i, j| d.h[pi(i, j)] as f64;
        DVec3::new((h(i - 1, j) - h(i + 1, j)) / (2.0 * pas), 1.0, (h(i, j - 1) - h(i, j + 1)) / (2.0 * pas)).normalize()
    };
    let court = |v: DVec3, bas: i8| [(v.x * 127.0).round() as i8, (v.y * 127.0).round() as i8, (v.z * 127.0).round() as i8, bas];
    // Le quart de la tuile du dessus ou l'on est.
    let quart = |i: i32, k: u32| (k & 1) as i32 * n / 2 + i;
    let mut s = Vec::with_capacity(SOMMETS);
    let mut rayon = 0.0f64;
    for j in 0..=n {
        for i in 0..=n {
            let p = place(t, i, j, d.h[pi(i, j)]);
            let np = pente(&d, i, j, pas);
            let (m, e) = (d.m[pi(i, j)], nappe(&d, i, j));
            rayon = rayon.max(p.length() - e[1] as f64 * 0.5);
            let (mut hausse, mut ng, mut mg, mut eg) = (0.0, np, m, e);
            if let (Some(g), Some(tg)) = (gros, t.parent()) {
                // Les deux points de la grosse grille entre lesquels on tombe, le long de ses aretes et de sa diagonale.
                let (a, b) = ((quart(i / 2, t.x), quart((j + 1) / 2, t.z)), (quart((i + 1) / 2, t.x), quart(j / 2, t.z)));
                let q = (place(tg, a.0, a.1, g.h[pi(a.0, a.1)]) + place(tg, b.0, b.1, g.h[pi(b.0, b.1)])) * 0.5;
                let haut = (tourne * (axes * p + centre)).normalize();
                hausse = (q - p).dot(haut) as f32;
                ng = (pente(g, a.0, a.1, pas * 2.0) + pente(g, b.0, b.1, pas * 2.0)).normalize();
                mg = g.m[pi(a.0, a.1)];
                let (ea, eb) = (nappe(g, a.0, a.1), nappe(g, b.0, b.1));
                eg = [0, 1].map(|k| ((ea[k] as i32 + eb[k] as i32) / 2) as i16);
            }
            s.push(Sommet { pos: p.as_vec3().to_array(), hausse, n: court(np, 0), n_gros: court(ng, 0), m: [m[0], m[1], m[2], 0], m_gros: [mg[0], mg[1], mg[2], 0], eau: [e[0], e[1], eg[0], eg[1]] });
        }
    }
    for b in 0..4 {
        for k in 0..COTE {
            let i = match b {
                0 => k,
                1 => N * COTE + k,
                2 => k * COTE,
                _ => k * COTE + N,
            };
            let mut v = s[i];
            v.n[3] = 127;
            s.push(v);
        }
    }
    let eau = s.iter().any(|v| [v.m, v.m_gros].iter().any(|m| m[0] < 2 || m[1] < 2));
    Faite { t, d, sommets: s, centre, axes, rayon: rayon * 1.02 + 60.0, eau }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate(h: i16) -> Donnees {
        Donnees { h: vec![h; shared::planete::horizon::L.pow(2)], m: vec![[0, 0, 255]; shared::planete::horizon::L.pow(2)] }
    }

    /// Le shader compte les aspects comme `planete::milieu`.
    #[test]
    fn le_shader_connait_les_milieux() {
        use shared::planete::milieu::{Matiere, ASPECTS, MILIEUX};
        for (nom, v) in [("ASPECTS", ASPECTS as usize), ("DERNIER", ASPECTS as usize + MILIEUX * 2), ("NEIGE", Matiere::Neige as usize)] {
            assert!(include_str!("horizon.wgsl").contains(&format!("const {nom}: u32 = {v}u;")), "{nom} : {v}");
        }
        let c = [16, 8, 0].map(|d| format!("{:.3}", (shared::planete::feuillage::PAILLE >> d & 255) as f32 / 255.0)).join(", ");
        assert!(include_str!("horizon.wgsl").contains(&format!("const PAILLE = vec3<f32>({c});")), "{c}");
    }

    /// La limite des neiges descend en janvier et remonte en aout, a l'envers au sud ; sous l'equateur, il n'y en a pas en plaine.
    #[test]
    fn la_limite_des_neiges_suit_l_annee() {
        let en = |lat: f64, lon: f64, quand: usize| saison_en(lat, lon, quand)[0].map(|v| v as i32 * 32 - 1000);
        for (nom, lat, lon, hiver, ete) in [("Alpes", 46.0, 10.0, 4, 43), ("Siberie", 62.0, 130.0, 4, 43), ("Patagonie", -50.0, -73.0, 43, 4), ("Congo", 0.0, 24.0, 4, 43)] {
            let (h, e) = (en(lat, lon, hiver), en(lat, lon, ete));
            println!("{nom} : {h:?} l'hiver, {e:?} l'ete");
            assert!(h[0] <= h[1] && e[0] <= e[1] && h[0] <= e[0], "{nom}");
        }
        let (h, e) = (en(46.0, 10.0, 4), en(46.0, 10.0, 43));
        assert!((200..1100).contains(&h[0]) && h[1] < 1700 && e[0] > 2200, "{h:?} {e:?}");
        assert!(h[2] < 0 && e[2] > 1800 && e[3] > 1800, "{h:?} {e:?}");
        assert!(en(62.0, 130.0, 4)[1] < 0 && en(0.0, 24.0, 4)[0] > 4000);
        // L'herbe : du Mali, seche en mars et verte en septembre ; de Siberie, fanee en plaine en janvier.
        let herbe = |lat: f64, lon: f64, quand: usize| saison_en(lat, lon, quand)[1];
        assert!(herbe(12.0, -8.0, 15)[1] > 220 && herbe(12.0, -8.0, 51)[1] < 30 && herbe(62.0, 130.0, 4)[0] < 31);
    }

    /// Le repere du joueur est droit, son haut s'eloigne du centre, et la forme de la grille y est presque une rotation.
    #[test]
    fn le_lieu_est_droit() {
        for (lat, lon) in [(45.9763, 7.6586), (-33.85, 151.21), (0.0, -140.0), (78.2, 15.6)] {
            let (x, z) = globe::colonne_de(lat, lon);
            let l = Lieu::new(DVec3::new(x, 500.0, z));
            assert!((l.axes.determinant() - 1.0).abs() < 1e-9);
            assert!(l.oeil.normalize().dot(l.axes.y_axis) > 0.99999);
            assert!((l.s * DVec3::Y - DVec3::Y).length() < 1e-6);
            assert!(l.s.determinant() > 0.5 && l.s.determinant() < 2.0, "{:?}", l.s);
        }
    }

    /// Un sommet qui a fini de glisser est sur la surface de la tuile du dessus, et les points communs ne bougent pas.
    #[test]
    fn les_enfants_rejoignent_leur_parent() {
        let g = Tuile { face: 2, niveau: 10, x: 512, z: 300 };
        let t = g.enfants()[3];
        let mut fin = plate(100);
        let mut gros = plate(100);
        for j in -1..=N as i32 + 1 {
            for i in -1..=N as i32 + 1 {
                gros.h[pi(i, j)] = (i * 7 + (j * j) % 90) as i16;
            }
        }
        for j in (0..=N as i32).step_by(2) {
            for i in (0..=N as i32).step_by(2) {
                fin.h[pi(i, j)] = gros.h[pi(32 + i / 2, 32 + j / 2)];
            }
        }
        let f = faire(t, Arc::new(fin), Some(&gros));
        for j in 0..=N {
            for i in 0..=N {
                let s = f.sommets[j * COTE + i];
                if i % 2 == 0 && j % 2 == 0 {
                    assert!(s.hausse.abs() < 0.01, "{i} {j} {}", s.hausse);
                } else {
                    let a = f.sommets[(j + 1) / 2 * 2 * COTE + i / 2 * 2];
                    let b = f.sommets[j / 2 * 2 * COTE + (i + 1) / 2 * 2];
                    let voulu = (a.pos[1] + b.pos[1]) / 2.0;
                    assert!((s.pos[1] + s.hausse - voulu).abs() < 0.2, "{i} {j} : {} pour {voulu}", s.pos[1] + s.hausse);
                }
            }
        }
    }

    /// Un lac est plat jusque sous sa rive, qui le perce la ou elle en sort ; de plus loin (la tuile du dessus), de meme.
    #[test]
    fn l_eau_ne_monte_pas_sur_la_rive() {
        let pose = |bord: i32| {
            let mut d = plate(372);
            for j in -1..=N as i32 + 1 {
                for i in -1..=N as i32 + 1 {
                    // Dix metres d'eau ; puis la terre monte de sept metres par point.
                    (d.h[pi(i, j)], d.m[pi(i, j)]) = if i + j / 3 <= bord { (372, [1, 22, 255]) } else { (372 + 7 * (i + j / 3 - bord) as i16, [8, 8, 255]) };
                }
            }
            d
        };
        let t = Tuile { face: 2, niveau: 12, x: 2048, z: 1200 };
        let f = faire(t, Arc::new(pose(30)), Some(&pose(18)));
        let (mut eaux, mut rives) = (0, 0);
        for j in 0..=N {
            for i in 0..=N {
                let s = f.sommets[j * COTE + i];
                let h = f.d.h[pi(i as i32, j as i32)] as f32;
                if i + j / 3 <= 30 {
                    assert_eq!(s.eau[..2], [0, -20]);
                    eaux += 1;
                } else if s.eau[0] != -60 {
                    assert_eq!((h + s.eau[0] as f32 * 0.5, s.eau[1]), (372.0, 0), "{i} {j}");
                    rives += 1;
                }
                // La meme surface, une fois la tuile du dessus rejointe (a un demi-metre pres, les pas de `eau`, et l'arrondi de la Terre).
                if s.eau[3] < 0 {
                    assert!((h + s.hausse + s.eau[2] as f32 * 0.5 - 372.0).abs() < 1.0, "{i} {j} : {}", h + s.hausse + s.eau[2] as f32 * 0.5);
                }
            }
        }
        assert!(eaux > 1000 && rives > 60, "{eaux} {rives}");
        // Une profondeur inconnue est celle du large ; une riviere plus etroite que la maille n'est guere profonde.
        let mut d = plate(0);
        assert_eq!(nappe(&d, 3, 3), [0, -160]);
        d.m[pi(3, 3)] = [1, 9, 180];
        assert_eq!(nappe(&d, 3, 3), [0, -6]);
        d.m[pi(3, 3)] = [9, 1, 180];
        assert_eq!(nappe(&d, 3, 3), [-1, 0]);
    }

    /// A midi a Greenwich, le soleil est presque au-dessus du meridien zero ; Tokyo est neuf heures plus tard.
    #[test]
    fn chaque_lieu_a_son_heure() {
        let ici = |lat, lon| {
            let (x, z) = globe::colonne_de(lat, lon);
            Lieu::new(DVec3::new(x, 0.0, z))
        };
        let ciel = Ciel::new(0, 0.25);
        let s = ciel.vers_le_soleil();
        assert!(ici(0.0, 0.0).axes.y_axis.dot(s) > 0.999);
        assert!(ici(0.0, 180.0).axes.y_axis.dot(s) < -0.9);
        let tokyo = ici(35.68, 139.69).heure_ici(&ciel);
        assert!(((tokyo - 0.25) * 24.0 - 9.3).abs() < 0.2, "{tokyo}");
        // Le matin, le soleil est a l'est.
        assert!(Ciel::new(0, 0.0).vers_le_soleil().y > 0.9);
    }

    /// Une tuile de plaine passe sous les pieds, une de montagne au-dessus de la tete ; et seulement la ou l'on est.
    #[test]
    fn une_grosse_tuile_ne_couvre_pas_la_tete() {
        let t = Tuile { face: 2, niveau: 9, x: 200, z: 300 };
        let (x, z) = t.point(20, 30);
        let l = Lieu::new(DVec3::new(x + 1.0, 100.0, z + 1.0));
        assert_eq!(au_dessus(t, &plate(50), &l), 0.0);
        assert_eq!(au_dessus(t, &plate(400), &l), 310.0);
        assert_eq!(au_dessus(Tuile { x: 201, ..t }, &plate(400), &l), 0.0);
    }

    /// Du sol, l'arrondi cache l'autre bout du monde mais pas la montagne d'a cote.
    #[test]
    fn l_arrondi_cache_le_bout_du_monde() {
        let (x, z) = globe::colonne_de(46.0, 7.0);
        let l = Lieu::new(DVec3::new(x, 500.0, z));
        let c = Horizon::cachee(&l);
        let a = |lat, lon| {
            let (x, z) = globe::colonne_de(lat, lon);
            globe::monde(DVec3::new(x, 0.0, z))
        };
        assert!(!c(a(46.0, 8.0), 1000.0));
        assert!(c(a(-40.0, 170.0), 100_000.0));
        assert!(c(a(35.0, 25.0), 1000.0));
    }
}
