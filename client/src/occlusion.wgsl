// n° 17 de l'audit Horizon : l'occlusion par la carte graphique.
//
// Apres le terrain de chaque image, une pyramide de profondeur (Hi-Z) : chaque niveau garde, pour chaque case, la
// profondeur la plus lointaine des quatre cases du niveau d'en dessous (profondeur inversee : la plus petite). A
// l'image suivante, avant le terrain, un calcul projette la boite de chaque appel de dessin avec la camera de l'image
// d'avant, et retire l'appel (zero instance) si toute la boite est derriere ce qui etait deja dessine. La boite est
// grossie du chemin parcouru par la camera : ce qu'un pas de cote decouvre reste dessine.

// Premier niveau : la moitie de la profondeur de la scene.
@group(0) @binding(0) var first_src: texture_depth_2d;
@group(0) @binding(1) var first_dst: texture_storage_2d<r32float, write>;

@compute @workgroup_size(8, 8)
fn hiz_first(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(first_dst);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let m = vec2<i32>(textureDimensions(first_src)) - vec2<i32>(1, 1);
    let p = vec2<i32>(id.xy) * 2;
    let a = textureLoad(first_src, min(p, m), 0);
    let b = textureLoad(first_src, min(p + vec2<i32>(1, 0), m), 0);
    let c = textureLoad(first_src, min(p + vec2<i32>(0, 1), m), 0);
    let d = textureLoad(first_src, min(p + vec2<i32>(1, 1), m), 0);
    textureStore(first_dst, vec2<i32>(id.xy), vec4<f32>(min(min(a, b), min(c, d)), 0.0, 0.0, 0.0));
}

// Les niveaux suivants, chacun de la moitie du precedent.
@group(0) @binding(2) var down_src: texture_2d<f32>;
@group(0) @binding(3) var down_dst: texture_storage_2d<r32float, write>;

@compute @workgroup_size(8, 8)
fn hiz_down(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(down_dst);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let m = vec2<i32>(textureDimensions(down_src)) - vec2<i32>(1, 1);
    let p = vec2<i32>(id.xy) * 2;
    let a = textureLoad(down_src, min(p, m), 0).r;
    let b = textureLoad(down_src, min(p + vec2<i32>(1, 0), m), 0).r;
    let c = textureLoad(down_src, min(p + vec2<i32>(0, 1), m), 0).r;
    let d = textureLoad(down_src, min(p + vec2<i32>(1, 1), m), 0).r;
    textureStore(down_dst, vec2<i32>(id.xy), vec4<f32>(min(min(a, b), min(c, d)), 0.0, 0.0, 0.0));
}

struct CullU {
    // La camera de l'image ou la pyramide a ete faite.
    vp: mat4x4<f32>,
    // x : de combien grossir les boites (blocs) ; y : le nombre de niveaux ; zw : la taille du premier niveau, en
    // demi-pixels de la scene.
    k: vec4<f32>,
    // x : le premier appel a trier dans `cmds` ; y : leur nombre.
    info: vec4<u32>,
}

struct Box {
    lo: vec4<f32>,
    hi: vec4<f32>,
}

// Comme wgpu::util::DrawIndexedIndirectArgs (20 octets).
struct Cmd {
    count: u32,
    instances: u32,
    first: u32,
    base: i32,
    first_instance: u32,
}

@group(0) @binding(4) var<uniform> cu: CullU;
@group(0) @binding(5) var<storage, read> boxes: array<Box>;
@group(0) @binding(6) var<storage, read_write> cmds: array<Cmd>;
@group(0) @binding(7) var hiz: texture_2d<f32>;

@compute @workgroup_size(64)
fn cull(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= cu.info.y) {
        return;
    }
    let b = boxes[i];
    let lo = b.lo.xyz - vec3<f32>(cu.k.x);
    let hi = b.hi.xyz + vec3<f32>(cu.k.x);
    var mn = vec2<f32>(1e9, 1e9);
    var mx = vec2<f32>(-1e9, -1e9);
    var near = 0.0;
    for (var c = 0u; c < 8u; c++) {
        let p = vec3<f32>(select(lo.x, hi.x, (c & 1u) != 0u), select(lo.y, hi.y, (c & 2u) != 0u), select(lo.z, hi.z, (c & 4u) != 0u));
        let q = cu.vp * vec4<f32>(p, 1.0);
        // La boite touche le plan de la camera : on la dessine.
        if (q.w <= 0.1) {
            return;
        }
        let n = q.xyz / q.w;
        mn = min(mn, n.xy);
        mx = max(mx, n.xy);
        near = max(near, n.z);
    }
    // Hors de l'image d'avant, meme en partie : on ne sait pas ce qu'il y a devant, on la dessine.
    if (mn.x < -1.0 || mn.y < -1.0 || mx.x > 1.0 || mx.y > 1.0) {
        return;
    }
    let size = cu.k.zw;
    let u0 = vec2<f32>(mn.x * 0.5 + 0.5, 0.5 - mx.y * 0.5) * size;
    let u1 = vec2<f32>(mx.x * 0.5 + 0.5, 0.5 - mn.y * 0.5) * size;
    let ext = max(u1.x - u0.x, u1.y - u0.y);
    let lvl = clamp(ceil(log2(max(ext, 1.0))), 0.0, cu.k.y - 1.0);
    let li = i32(lvl);
    let ms = vec2<i32>(textureDimensions(hiz, li)) - vec2<i32>(1, 1);
    let s = exp2(-lvl);
    let a = clamp(vec2<i32>(floor(u0 * s)), vec2<i32>(0, 0), ms);
    let z = clamp(vec2<i32>(floor(u1 * s)), vec2<i32>(0, 0), ms);
    // Au niveau choisi, la boite tient dans deux cases sur deux.
    var far = textureLoad(hiz, a, li).r;
    far = min(far, textureLoad(hiz, vec2<i32>(z.x, a.y), li).r);
    far = min(far, textureLoad(hiz, vec2<i32>(a.x, z.y), li).r);
    far = min(far, textureLoad(hiz, z, li).r);
    if (near < far) {
        cmds[cu.info.x + i].instances = 0u;
    }
}
