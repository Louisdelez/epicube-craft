//! Des vues en trois dimensions dans l'interface : l'atelier, les vignettes de la bibliotheque. Chacune a sa camera ; toutes se dessinent
//! dans une meme image, avec leur profondeur et quatre echantillons par pixel, et l'interface y lit son carre.
use crate::gfx::Vtx;
use glam::Mat4;
use std::collections::HashMap;
use std::sync::Arc;

/// Un maillage qui ne change pas d'une image a l'autre : sa cle change quand il change.
#[derive(Clone)]
pub struct Lot {
    pub cle: u64,
    pub plein: Arc<Vec<Vtx>>,
    pub clair: Arc<Vec<Vtx>>,
}

/// Ce qu'il faut dessiner : ou dans l'image (x, y, l, h, en pixels), depuis ou, et quoi. `vif` : ce qui change a chaque image, plein puis
/// transparent ; `dessus` : ce qui se voit meme derriere le reste (des reperes).
pub struct Demande {
    pub rect: [u32; 4],
    pub vp: Mat4,
    pub fond: [f32; 3],
    pub lots: Vec<Lot>,
    pub vif: Vec<Vtx>,
    pub vif_clair: Vec<Vtx>,
    pub dessus: Vec<Vtx>,
}

const SOURCE: &str = r#"
struct M { vp: mat4x4<f32>, fond: vec4<f32> };
@group(0) @binding(0) var<uniform> m: M;
@group(0) @binding(1) var atlas: texture_2d_array<f32>;
@group(0) @binding(2) var samp: sampler;
struct O { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) c: vec4<f32>, @location(2) t: vec3<f32>, @location(3) @interpolate(flat) page: f32 };
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) c: vec4<f32>, @location(3) l: vec4<f32>, @location(4) t: vec4<f32>) -> O {
    var o: O;
    o.pos = m.vp * vec4<f32>(p, 1.0);
    o.page = floor(uv.y);
    o.uv = vec2<f32>(uv.x, uv.y - o.page);
    o.c = c;
    o.t = t.rgb * (255.0 / 128.0);
    return o;
}
fn lu(i: O) -> vec4<f32> {
    let x = textureSample(atlas, samp, i.uv, i32(i.page));
    return vec4<f32>(x.rgb * i.c.rgb * i.t, x.a * i.c.a);
}
@fragment fn plein(i: O) -> @location(0) vec4<f32> {
    let x = lu(i);
    if (x.a < 0.4) { discard; }
    return vec4<f32>(x.rgb, 1.0);
}
@fragment fn clair(i: O) -> @location(0) vec4<f32> {
    return lu(i);
}
@vertex fn vs_fond(@builtin(vertex_index) k: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(k & 1u) * 4.0 - 1.0, f32(k >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn fond(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return m.fond;
}
"#;
const COULEUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const PROFONDEUR: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Un pas entre deux cameras dans leur tampon.
const PAS: u64 = 256;

struct Garde {
    plein: Option<(wgpu::Buffer, u32)>,
    clair: Option<(wgpu::Buffer, u32)>,
    vu: u32,
}

struct Image {
    taille: (u32, u32),
    lue: wgpu::TextureView,
    /// La meme, vue comme une simple image : une cible ne peut pas etre un tableau.
    cible: wgpu::TextureView,
    fine: wgpu::TextureView,
    fond: wgpu::TextureView,
}

pub struct Vues {
    couche: wgpu::BindGroupLayout,
    pipes: [wgpu::RenderPipeline; 4],
    gardes: HashMap<u64, Garde>,
    image: Option<Image>,
    cameras: Option<(wgpu::Buffer, u64)>,
    n: u32,
}

impl Vues {
    pub fn neuves(device: &wgpu::Device) -> Vues {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("vues"), source: wgpu::ShaderSource::Wgsl(SOURCE.into()) });
        let couche = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vues"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(80) },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("vues"), bind_group_layouts: &[&couche], push_constant_ranges: &[] });
        let sommets = [wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vtx>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Unorm8x4, 3 => Unorm8x4, 4 => Unorm8x4],
        }];
        let faire = |vs: &str, fs: &str, sommets: &[wgpu::VertexBufferLayout], clair: bool, ecrit: bool, compare: wgpu::CompareFunction| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("vues"),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &module, entry_point: vs, buffers: sommets, compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: fs,
                    targets: &[Some(wgpu::ColorTargetState { format: COULEUR, blend: clair.then_some(wgpu::BlendState::ALPHA_BLENDING), write_mask: if clair { wgpu::ColorWrites::COLOR } else { wgpu::ColorWrites::ALL } })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState { format: PROFONDEUR, depth_write_enabled: ecrit, depth_compare: compare, stencil: Default::default(), bias: Default::default() }),
                multisample: wgpu::MultisampleState { count: 4, ..Default::default() },
                multiview: None,
                cache: None,
            })
        };
        // Profondeur inversee, comme dans le monde : un tout pres, zero au loin.
        use wgpu::CompareFunction::{Always, GreaterEqual};
        let pipes = [
            // Le fond efface aussi la profondeur : deux fenetres l'une sur l'autre partagent l'image.
            faire("vs_fond", "fond", &[], false, true, Always),
            faire("vs", "plein", &sommets, false, true, GreaterEqual),
            faire("vs", "clair", &sommets, true, false, GreaterEqual),
            faire("vs", "clair", &sommets, true, false, Always),
        ];
        Vues { couche, pipes, gardes: HashMap::new(), image: None, cameras: None, n: 0 }
    }

    /// L'image ou l'interface lit ses vues.
    pub fn image(&self) -> Option<&wgpu::TextureView> {
        self.image.as_ref().map(|i| &i.lue)
    }

    fn tampon(device: &wgpu::Device, v: &[Vtx]) -> Option<(wgpu::Buffer, u32)> {
        use wgpu::util::DeviceExt;
        (!v.is_empty()).then(|| (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("vues"), contents: bytemuck::cast_slice(v), usage: wgpu::BufferUsages::VERTEX }), v.len() as u32))
    }

    /// Dessine ces vues. `taille` : celle de l'ecran, que l'image des vues suit.
    pub fn dessiner(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, (atlas, samp): (&wgpu::TextureView, &wgpu::Sampler), taille: (u32, u32), demandes: &[Demande]) {
        self.n = self.n.wrapping_add(1);
        let taille = (taille.0.max(16), taille.1.max(16));
        if self.image.as_ref().is_none_or(|i| i.taille != taille) {
            let faire = |format, samples, usage| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("vues"),
                    size: wgpu::Extent3d { width: taille.0, height: taille.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
            };
            let r = wgpu::TextureUsages::RENDER_ATTACHMENT;
            let lue = faire(COULEUR, 1, r | wgpu::TextureUsages::TEXTURE_BINDING);
            self.image = Some(Image {
                taille,
                // Comme l'atlas, un tableau d'une couche : l'interface lit la couche dans v.
                lue: lue.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }),
                cible: lue.create_view(&Default::default()),
                fine: faire(COULEUR, 4, r).create_view(&Default::default()),
                fond: faire(PROFONDEUR, 4, r).create_view(&Default::default()),
            });
        }
        // Les cameras.
        let mut octets = vec![0u8; demandes.len() * PAS as usize];
        for (k, d) in demandes.iter().enumerate() {
            let mut m = [0.0f32; 20];
            m[..16].copy_from_slice(&d.vp.to_cols_array());
            m[16..19].copy_from_slice(&d.fond);
            m[19] = 1.0;
            octets[k * PAS as usize..][..80].copy_from_slice(bytemuck::cast_slice(&m));
        }
        if self.cameras.as_ref().is_none_or(|c| c.1 < octets.len() as u64) {
            let n = (octets.len() as u64).next_power_of_two().max(4096);
            let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some("vues"), size: n, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.cameras = Some((b, n));
        }
        let cameras = &self.cameras.as_ref().unwrap().0;
        queue.write_buffer(cameras, 0, &octets);
        let groupe = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vues"),
            layout: &self.couche,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: cameras, offset: 0, size: wgpu::BufferSize::new(80) }) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(atlas) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(samp) },
            ],
        });
        for l in demandes.iter().flat_map(|d| &d.lots) {
            let n = self.n;
            self.gardes.entry(l.cle).or_insert_with(|| Garde { plein: Self::tampon(device, &l.plein), clair: Self::tampon(device, &l.clair), vu: n }).vu = n;
        }
        // Ce qu'on n'a pas montre depuis deux secondes se rend.
        self.gardes.retain(|_, g| self.n.wrapping_sub(g.vu) < 120);
        let vifs: Vec<[Option<(wgpu::Buffer, u32)>; 3]> = demandes.iter().map(|d| [&d.vif, &d.vif_clair, &d.dessus].map(|v| Self::tampon(device, v))).collect();
        let image = self.image.as_ref().unwrap();
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("vues"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &image.fine, resolve_target: Some(&image.cible), ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard } })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &image.fond,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        for (k, d) in demandes.iter().enumerate() {
            let [x, y, w, h] = d.rect;
            let (w, h) = (w.min(taille.0.saturating_sub(x)), h.min(taille.1.saturating_sub(y)));
            if w == 0 || h == 0 {
                continue;
            }
            // La camera est celle du carre entier, meme quand il deborde.
            pass.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, w, h);
            pass.set_bind_group(0, &groupe, &[(k as u64 * PAS) as u32]);
            pass.set_pipeline(&self.pipes[0]);
            pass.draw(0..3, 0..1);
            let gardes = || d.lots.iter().filter_map(|l| self.gardes.get(&l.cle));
            let mut tracer = |pipe: usize, l: Vec<&(wgpu::Buffer, u32)>| {
                if !l.is_empty() {
                    pass.set_pipeline(&self.pipes[pipe]);
                    for (b, n) in l {
                        pass.set_vertex_buffer(0, b.slice(..));
                        pass.draw(0..*n, 0..1);
                    }
                }
            };
            tracer(1, gardes().filter_map(|g| g.plein.as_ref()).chain(vifs[k][0].as_ref()).collect());
            tracer(2, gardes().filter_map(|g| g.clair.as_ref()).chain(vifs[k][1].as_ref()).collect());
            tracer(3, vifs[k][2].as_ref().into_iter().collect());
        }
    }
    /// Plus rien a montrer : tout se rend.
    pub fn vider(&mut self) {
        self.gardes.clear();
        self.image = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sur une vraie carte, sans fenetre : la carte accepte tout ce qu'on lui demande, et les cubes sont la ou on les attend.
    #[test]
    fn la_carte_accepte_les_vues() {
        let inst = wgpu::Instance::default();
        let Some(ad) = pollster::block_on(inst.request_adapter(&Default::default())) else { return println!("pas de carte") };
        let (device, queue) = pollster::block_on(ad.request_device(&Default::default(), None)).unwrap();
        device.push_error_scope(wgpu::ErrorFilter::Validation);
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 4, height: 4, depth_or_array_layers: 2 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let blanc = [255u8; 4 * 4 * 4 * 2];
        queue.write_texture(atlas.as_image_copy(), &blanc, wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(16), rows_per_image: Some(4) }, atlas.size());
        let vue = atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let samp = device.create_sampler(&Default::default());
        let mut l = Vec::new();
        crate::scene::boite(&mut l, glam::Vec3::splat(6.0), glam::Vec3::splat(10.0), [1.0, 0.0, 0.0, 0.6]);
        let o = crate::scene::Oeil::devant([16, 16, 16]);
        let demande = |x: u32, lots: Vec<Lot>, dessus: Vec<Vtx>| Demande { rect: [x, 0, 128, 128], vp: o.vp(128.0, 128.0), fond: [0.0, 0.0, 1.0], lots, vif: Vec::new(), vif_clair: l.clone(), dessus };
        let mut v = Vues::neuves(&device);
        for (taille, k) in [((256u32, 128u32), 0u64), ((256, 128), 1), ((512, 128), 2)] {
            let mut enc = device.create_command_encoder(&Default::default());
            let lot = Lot { cle: k, plein: Vec::new().into(), clair: l.clone().into() };
            v.dessiner(&device, &queue, &mut enc, (&vue, &samp), taille, &[demande(0, vec![lot], Vec::new()), demande(128, Vec::new(), l.clone())]);
            queue.submit([enc.finish()]);
        }
        assert!(v.image().is_some());
        if let Some(e) = pollster::block_on(device.pop_error_scope()) {
            panic!("{e}");
        }
    }
}
