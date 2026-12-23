//! Lot S6 du plan de la Terre : l'horizon, de ses pieds jusqu'a l'espace.
//!
//! La surface de la Terre est coupee en tuiles emboitees (`shared::planete::horizon`) : grosses au loin, fines de pres,
//! chacune a sa vraie place sur la boule. Le serveur les donne a la demande. Une tuile fait place a ses quatre enfants
//! quand on en approche ; avant cela, chaque sommet a glisse jusqu'a la surface de la tuile plus grosse : rien ne saute,
//! et deux tuiles voisines de tailles differentes se touchent sans marche. Les tuiles s'effacent la ou de vrais blocs
//! sont dessines.
//!
//! La precision : tout se place en `f64` depuis le centre de la Terre, puis se dessine en `f32` depuis l'oeil.
use glam::{DMat3, DVec3, Mat4, Vec3};
use shared::planete::astres::Ciel;
use shared::planete::globe;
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
    aspects: Aspects,
}

/// Ce que montre chaque aspect du sol (voir `shared::planete::milieu::Aspect`) : sa couleur vue de loin et sa tuile, puis
/// la couleur moyenne de cette tuile.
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
    /// La part du soleil que la lune cache.
    pub eclipse: f32,
    /// La portee des vrais chunks.
    pub vue: i32,
    /// Combien de fois plus fin que d'ordinaire : le globe de la carte du monde, vu de loin par un champ etroit. Il se passe
    /// alors de l'eclat du soleil sur la mer.
    pub finesse: f64,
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
    groupe: wgpu::BindGroup,
    /// (la place dans la carte) des tuiles a dessiner, dans l'ordre des instances.
    dessin: Vec<usize>,
    nuages: bool,
    pipes: [wgpu::RenderPipeline; 3],
    pipes_ms: Option<[wgpu::RenderPipeline; 3]>,
    image: u64,
    /// Les tuiles a demander au serveur, a la prochaine occasion.
    demandes: Vec<Tuile>,
    pub actif: bool,
}

/// Le materiel et les groupes du moteur dont l'horizon se sert.
pub struct Moteur<'a> {
    pub device: &'a wgpu::Device,
    pub scene: &'a wgpu::BindGroupLayout,
    pub deja: &'a wgpu::BindGroupLayout,
    pub format: wgpu::TextureFormat,
    pub profondeur: wgpu::TextureFormat,
    pub quatre: bool,
    pub vrais_chunks: &'a wgpu::TextureView,
    pub cache: Option<&'a wgpu::PipelineCache>,
}

pub fn source() -> String {
    format!("{}\n{}", include_str!("shader.wgsl"), include_str!("horizon.wgsl"))
}

impl Horizon {
    pub fn new(m: &Moteur) -> Horizon {
        let module = m.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("horizon"), source: wgpu::ShaderSource::Wgsl(source().into()) });
        let layout = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("horizon"),
            entries: &[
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
            ],
        });
        let pl = m.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("horizon"), bind_group_layouts: &[m.scene, m.deja, &layout], push_constant_ranges: &[] });
        const SOMMETS_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Snorm8x4, 3 => Snorm8x4, 4 => Uint8x4, 9 => Uint8x4];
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
                    targets: &[Some(if fs == "fs_nuages" {
                        wgpu::ColorTargetState { format: m.format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::COLOR }
                    } else {
                        wgpu::ColorTargetState { format: m.format, blend: None, write_mask: wgpu::ColorWrites::ALL }
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: m.profondeur,
                    depth_write_enabled: sol,
                    depth_compare: wgpu::CompareFunction::GreaterEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: n, ..Default::default() },
                multiview: None,
                cache: m.cache,
            })
        };
        let deux = |n| [pipe("horizon", "vs_horizon", "fs_horizon", true, n), pipe("l'air", "vs_air", "fs_air", false, n), pipe("les nuages", "vs_air", "fs_nuages", false, n)];
        let ix = indices();
        let reglages = m.device.create_buffer(&wgpu::BufferDescriptor { label: Some("horizon : reglages"), size: std::mem::size_of::<Reglages>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let groupe = m.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("horizon"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 1, resource: reglages.as_entire_binding() }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(m.vrais_chunks) }],
        });
        Horizon {
            tuiles: HashMap::new(),
            faites: mpsc::channel(),
            libres: Vec::new(),
            tampons: Vec::new(),
            n_indices: ix.len() as u32,
            indices: wgpu::util::DeviceExt::create_buffer_init(m.device, &wgpu::util::BufferInitDescriptor { label: Some("horizon : indices"), contents: bytemuck::cast_slice(&ix), usage: wgpu::BufferUsages::INDEX }),
            instances: m.device.create_buffer(&wgpu::BufferDescriptor { label: Some("horizon : places"), size: GARDEES as u64 * 64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            reglages,
            groupe,
            dessin: Vec::new(),
            nuages: false,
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
        self.actif = vue.is_some();
        self.nuages = vue.as_ref().is_some_and(|v| v.nuages.is_some());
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
            self.tuiles.insert(f.t, Etat::Prete(Prete { d: f.d, place, centre: f.centre, axes: f.axes, rayon: f.rayon, vue: self.image }));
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
            if o.length() - (p.rayon as f32) < TOUT_PRES {
                dessous.push((inst[inst.len() - 1], p.place));
            }
        }
        // Le lointain compte la hauteur des arbres : au bord des vrais chunks, il passe au-dessus de leur sol, et l'on
        // verrait le vide entre les deux. Une copie plus basse des tuiles proches ferme ce jour.
        for (mut i, place) in dessous.into_iter().take(GARDEES.saturating_sub(inst.len())) {
            i.0[3][3] += ABAISSE;
            inst.push(i);
            self.dessin.push(place);
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&inst));
        // Du repere du joueur au monde plat de l'affichage : la grille est droite sur quelques centaines de metres.
        let plat = Mat4::from_translation(vue.oeil_plat) * Mat4::from_mat3(l.s.inverse().as_mat3());
        let soleil = (versmoi * vue.ciel.vers_le_soleil()).as_vec3();
        let centre = (versmoi * -l.oeil).as_vec3();
        let r = Reglages {
            vp: vp.to_cols_array_2d(),
            plat: plat.to_cols_array_2d(),
            centre: [centre.x, centre.y, centre.z, (l.oeil.length() - l.altitude) as f32],
            soleil: [soleil.x, soleil.y, soleil.z, l.altitude as f32],
            chunk: [(vue.oeil_plat.x / 16.0).floor() as i32, (vue.oeil_plat.z / 16.0).floor() as i32, vue.vue + 1, 0],
            droite: (droite * vue.champ[0]).extend(0.0).to_array(),
            haut: (haut * vue.champ[1]).extend(0.0).to_array(),
            avant: avant.extend((vue.finesse > 1.0) as u8 as f32).to_array(),
            espace: colonnes(l.axes),
            // Le vent pousse les nuages vers l'est, d'une dizaine de metres par seconde.
            cube: colonnes(globe::ROTATION.transpose() * DMat3::from_rotation_z(-vue.nuages.map_or(0.0, |n| n[2] as f64) * 9.0 / globe::RAYON) * l.axes),
            temps: {
                let (a, t) = shared::planete::climat::derive(vue.ciel.jd);
                [a.cos() as f32, a.sin() as f32, t as f32, vue.nuages.map_or(0.0, |n| n[0])]
            },
            nuages: [vue.nuages.is_some() as u8 as f32, vue.nuages.map_or(0.0, |n| n[1]), vue.nuages.map_or(0.0, |n| n[2]), vue.eclipse],
            aspects: *vue.aspects,
        };
        queue.write_buffer(&self.reglages, 0, bytemuck::bytes_of(&r));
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
        let [sol, air, _] = if quatre { self.pipes_ms.as_ref().unwrap_or(&self.pipes) } else { &self.pipes };
        pass.set_bind_group(2, &self.groupe, &[]);
        if !self.dessin.is_empty() {
            pass.set_pipeline(sol);
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.set_vertex_buffer(1, self.instances.slice(..));
            let mut tampon = usize::MAX;
            for (k, &place) in self.dessin.iter().enumerate() {
                if place / PAR != tampon {
                    tampon = place / PAR;
                    pass.set_vertex_buffer(0, self.tampons[tampon].slice(..));
                }
                pass.draw_indexed(0..self.n_indices, ((place % PAR) * SOMMETS) as i32, k as u32..k as u32 + 1);
            }
        }
        // Le ciel derriere, la ou rien n'est dessine.
        pass.set_pipeline(air);
        pass.draw(0..3, 0..1);
    }

    /// Les nuages, apres les astres et avant ce qui est translucide : les montagnes les percent.
    pub fn dessiner_nuages<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, quatre: bool) {
        if self.actif && self.nuages {
            pass.set_pipeline(&if quatre { self.pipes_ms.as_ref().unwrap_or(&self.pipes) } else { &self.pipes }[2]);
            pass.set_bind_group(2, &self.groupe, &[]);
            pass.draw(0..3, 0..1);
        }
    }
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
            rayon = rayon.max(p.length());
            let np = pente(&d, i, j, pas);
            let m = d.m[pi(i, j)];
            let (mut hausse, mut ng, mut mg) = (0.0, np, m);
            if let (Some(g), Some(tg)) = (gros, t.parent()) {
                // Les deux points de la grosse grille entre lesquels on tombe, le long de ses aretes et de sa diagonale.
                let (a, b) = ((quart(i / 2, t.x), quart((j + 1) / 2, t.z)), (quart((i + 1) / 2, t.x), quart(j / 2, t.z)));
                let q = (place(tg, a.0, a.1, g.h[pi(a.0, a.1)]) + place(tg, b.0, b.1, g.h[pi(b.0, b.1)])) * 0.5;
                let haut = (tourne * (axes * p + centre)).normalize();
                hausse = (q - p).dot(haut) as f32;
                ng = (pente(g, a.0, a.1, pas * 2.0) + pente(g, b.0, b.1, pas * 2.0)).normalize();
                mg = g.m[pi(a.0, a.1)];
            }
            s.push(Sommet { pos: p.as_vec3().to_array(), hausse, n: court(np, 0), n_gros: court(ng, 0), m: [m[0], m[1], m[2], 0], m_gros: [mg[0], mg[1], mg[2], 0] });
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
    Faite { t, d, sommets: s, centre, axes, rayon: rayon * 1.02 + 60.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate(h: i16) -> Donnees {
        Donnees { h: vec![h; shared::planete::horizon::L.pow(2)], m: vec![[0, 0, 255]; shared::planete::horizon::L.pow(2)] }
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
