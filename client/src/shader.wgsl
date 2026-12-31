struct U {
    view_proj: mat4x4<f32>,
    cam: vec4<f32>,    // xyz = camera, w = secondes ecoulees
    fog: vec4<f32>,    // rgb = couleur du brouillard, a = debut
    params: vec4<f32>, // x = lumiere du jour, y = fin du brouillard, z = luminosite reglee, w = lumiere minimale
    sun: vec4<f32>,    // rgb = teinte de la lumiere du ciel
    opts: vec4<f32>,   // G21 : x = filtrage (0, 1 RGSS, 2 anisotrope), y = prises, z = dernier mipmap, w = feuilles decoupees
    look: vec4<f32>,   // Textures : x = aplats de lumiere (0 doux, 1 paliers nets), y = ombres des coins, z = relief des blocs,
                       // w = la carte de relief est la (1) ou non (0 : le relief se lit dans la clarte des textures)
    light: vec4<f32>,  // xyz = d'ou vient la lumiere du ciel (soleil, ou lune), w = sa force (0 a 1)
    fx: vec4<f32>,     // x = relief (0 simple, 1 profond, 2 avec ses ombres), y = aretes adoucies, z = force des ombres
                       // du soleil (0 sans), w = eau (0 simple, 1 vagues et reflets, 2 et sa profondeur)
    zenith: vec4<f32>, // rgb = le ciel au zenith, w = taille de la carte des ombres
    shadow_vp: mat4x4<f32>, // de la scene a la carte des ombres
    anim: vec4<f32>,   // les tuiles animees : l'eau, la lave, les braises, le feu
    anim2: vec4<f32>,  // la premiere image du feu, la tuile de l'onibi, sa premiere image, le nombre d'images (par seconde)
    sky: vec4<f32>,    // ciel garde : x, y = cosinus et sinus de l'angle du soleil, z = la nuit, w = la pluie
    horizon: vec4<f32>, // rgb = le ciel a l'horizon
    right: vec4<f32>,  // xyz = la droite de la camera, w = la portee des nuages
    up: vec4<f32>,     // xyz = le haut de la camera
    lampes: array<vec4<f32>, 4>, // les lampes-tempete portees : xyz = leur place, w = leur force (0 : aucune)
    // La planete ronde (`shared::planete`) : x = 1 sur la boule, y = le cote d'une face en blocs, z = d'une face a
    // la suivante dans le monde plat.
    planete: vec4<f32>,
    plan_sun: vec4<f32>, // xyz = la direction du soleil dans l'espace (le jour de chaque point de la boule)
    // Le repere du joueur sur la boule (l'est, le haut, le nord) : la voute du ciel y est tournee.
    plan_x: vec4<f32>,
    plan_y: vec4<f32>,
    plan_z: vec4<f32>,
    plan_lune: vec4<f32>,  // sur la Terre : vers la lune ; w = le rouge de son eclipse
    plan_ombre: vec4<f32>, // la lune devant le soleil ; w = sa taille a cote de lui (0 : pas d'eclipse)
    plan_astre: vec4<f32>, // le soleil, et le haut d'ici : comme les deux precedents, dans le repere des etoiles
    plan_haut: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d_array<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var samp_ui: sampler;
// G21 : le fondu de chaque chunk (128 × 128, replie), de 0 (il apparait) a 1.
@group(0) @binding(4) var fades: texture_2d<f32>;
// La carte de relief, comme l'atlas : r = hauteur, g = brillance, b = lueur. Lue en douceur.
@group(0) @binding(5) var relief_map: texture_2d_array<f32>;
@group(0) @binding(6) var smooth_samp: sampler;
// Les ombres du soleil : la profondeur de la scene vue du soleil.
@group(0) @binding(7) var shadow_map: texture_depth_2d;
@group(0) @binding(8) var shadow_samp: sampler_comparison;
// Les lettres et les formes lisses de l'interface.
@group(0) @binding(9) var lettres: texture_2d<f32>;
// La profondeur des blocs opaques, pour l'eau (groupe 1, ordinateur seulement).
@group(1) @binding(0) var scene_depth: texture_2d<f32>;
@group(1) @binding(1) var near_samp: sampler;

// Le ciel est deja autour de la camera, dans l'espace : `vertex` ne le courbe pas.
var<private> sans_courbe: bool = false;

// Un point du monde plat de la planete a sa place sur la boule (comme `shared::planete::mini::monde`) : sa face, ses
// deux parametres d'angles egaux, et la distance au centre en `y`.
// Le pli de la grille pres des aretes (`shared::planete::grille::plier`, memes nombres) : les rangees de blocs y
// arrivent a angle droit et passent d'une face a l'autre sans cassure.
const BANDE: f32 = 0.5;
fn bosse(t: f32) -> f32 {
    if (t < 0.0) {
        return t;
    }
    if (t < 1.0) {
        return t * (1.0 - t) * (1.0 - t);
    }
    return 0.0;
}
fn pente(s: f32) -> f32 {
    let x2 = min(abs(s), 1.0) * min(abs(s), 1.0);
    let x4 = x2 * x2;
    let x8 = x4 * x4;
    let etirement = 1.0 + 16.0 * 0.5 * BANDE * bosse((1.0 - abs(s)) / BANDE);
    return sin(s * 1.57079633) * 0.5 * (1.0 - x8 * x8) * etirement;
}

fn courbe(p: vec3<f32>) -> vec3<f32> {
    let n = u.planete.y;
    let s = u.planete.z;
    let f = clamp(round((p.x - n * 0.5) / s), 0.0, 5.0);
    let q = 0.78539816;
    let a0 = (p.x - f * s) / n * 2.0 - 1.0;
    let b0 = p.z / n * 2.0 - 1.0;
    let a = tan((a0 - pente(a0) * BANDE * bosse((1.0 - abs(b0)) / BANDE)) * q);
    let b = tan((b0 - pente(b0) * BANDE * bosse((1.0 - abs(a0)) / BANDE)) * q);
    var d: vec3<f32>;
    switch (i32(f)) {
        case 0: { d = vec3<f32>(1.0, b, a); }
        case 1: { d = vec3<f32>(-1.0, b, -a); }
        case 2: { d = vec3<f32>(a, 1.0, b); }
        case 3: { d = vec3<f32>(a, -1.0, -b); }
        case 4: { d = vec3<f32>(-a, b, 1.0); }
        default: { d = vec3<f32>(a, b, -1.0); }
    }
    return normalize(d) * p.y;
}

// La lumiere du jour en ce point : la meme partout, sauf sur la planete, ou chaque point a son heure.
fn jour_ici(wpos: vec3<f32>) -> f32 {
    if (u.planete.x < 0.5) {
        return u.params.x;
    }
    let sn = dot(normalize(wpos), u.plan_sun.xyz);
    return 0.3 + 0.7 * clamp(sn * 3.0 + 0.5, 0.0, 1.0);
}

const NEAR: f32 = 0.08;
const FAR: f32 = 100000000.0;

// La taille d'une couche de l'atlas : 2048, ou 4096 pour les textures en 128.
fn atlas_size() -> f32 {
    return f32(textureDimensions(atlas).x);
}

struct VO {
    @builtin(position) pos: vec4<f32>,
    // n° 72 : au centroide : en MSAA, un pixel du bord d'une face est colorie a un point qu'elle couvre, et non a son
    // centre, qui peut tomber hors d'elle (la texture voisine de l'atlas deborderait). Sans MSAA, rien ne change.
    @location(0) @interpolate(perspective, centroid) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    // n° 24 de l'audit Horizon : peu d'emplacements entre les deux shaders (6 au lieu de 8), les valeurs regroupees.
    // light.w tel quel : 1 = surface d'eau, 0.5 = vegetation, (16 + raccords) / 255 = vitre raccordee.
    @location(2) light: vec4<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) wpos: vec3<f32>,
    // n° 72 : `uv` au centre du pixel (xy), pour la taille du pixel dans la texture (ses derivees) : au centroide,
    // elles sauteraient le long des aretes et la mipmap avec. z : la distance a la camera.
    @location(5) uvd: vec3<f32>,
};

// light.w : 1 = surface d'eau (vagues), 0.5 = vegetation (balancement).
@vertex
fn vs_main(
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) light: vec4<f32>,
    @location(4) tint: vec4<f32>,
) -> VO {
    return vertex(pos, uv, color, light, tint);
}

// Un sommet compact du terrain (`gfx::TVtx`) : sa position dans le chunk et sa place dans l'atlas en entiers ; le
// coin du chunk vient de l'appel (une instance par chunk).
fn terrain_pos(p: vec4<u32>, origin: vec2<i32>) -> vec3<f32> {
    let y = f32((p.y << 4u) | (p.w & 15u)) / 2048.0 - 16.0;
    return vec3<f32>(f32(origin.x) + f32(p.x) / 2048.0 - 8.0, y, f32(origin.y) + f32(p.z) / 2048.0 - 8.0);
}

fn terrain_uv(p: vec4<u32>, uv: vec2<u32>) -> vec2<f32> {
    return vec2<f32>(f32(uv.x) / 65536.0, f32(p.w >> 4u) + f32(uv.y) / 65536.0);
}

@vertex
fn vs_terrain(
    @location(0) p: vec4<u32>,
    @location(1) uv: vec2<u32>,
    @location(2) color: vec4<f32>,
    @location(3) light: vec4<f32>,
    @location(4) tint: vec4<f32>,
    @location(5) origin: vec2<i32>,
) -> VO {
    return chunk_nudged(vertex(terrain_pos(p, origin), terrain_uv(p, uv), color, light, tint), origin);
}

// Un chunk qui apparait sur le terrain lointain se dessine un cheveu plus pres (profondeur inversee), comme une tuile
// qui apparait (`vs_far`) : il passe devant les memes blocs du terrain lointain, sans pixel dispute.
fn chunk_nudged(o: VO, origin: vec2<i32>) -> VO {
    var r = o;
    if (u.up.w > 0.5) {
        let v = textureLoad(fades, (origin >> vec2<u32>(4u)) & vec2<i32>(511), 0).r * 255.0;
        if (v < 254.5) {
            // En s'effacant, un peu plus encore, comme Horizon : le terrain lointain, plus grossier, depasse un peu.
            r.pos.z *= select(1.0 + 5e-6 * 64.0 * (1.0 - v / 127.0), 1.02, v > 127.5);
        }
    }
    return r;
}

// n° 2 de l'audit Horizon : les faces du terrain en enregistrements de 24 octets (`faces.rs`), lus ici dans le tampon
// du terrain ; un enregistrement redonne les mots memes de chacun des quatre sommets (`faces::expand`). Le sommet n°
// 4 x place + coin ; le coin du chunk et le debut des sommets des faces gardees entieres viennent de l'appel.
@group(2) @binding(4) var<storage, read> tq: array<u32>;

// Les mots d'un sommet compact (`gfx::TVtx`) : position (2), place dans l'atlas, couleur, lumiere, teinte.
struct TW {
    a: u32,
    b: u32,
    uv: u32,
    color: u32,
    light: u32,
    tint: u32,
};

// Le bord du k-ieme seizieme d'une tuile, en dedans de sa marge (`mesh::INSET`), ou au ras (`raw`).
fn tw_edge(k: u32, raw: bool) -> u32 {
    return select((262144u + k * 1247232u + 5000u) / 10000u, k * 128u, raw);
}

// Le coin c d'un tour qui part de `start` dans le sens `dir` : (du, dw).
fn tw_corner(start: u32, dir: u32, c: u32) -> vec2<u32> {
    let s = (start + select(c, 4u - c, dir == 1u)) & 3u;
    return vec2<u32>(select(0u, 1u, s == 1u || s == 2u), select(0u, 1u, s >= 2u));
}

fn tw_texel(t: u32, sel: u32, c: u32, raw: bool) -> u32 {
    let su = (sel >> (2u * c)) & 1u;
    let sv = (sel >> (2u * c + 1u)) & 1u;
    let u = (t & 31u) * 2048u + tw_edge(select((t >> 10u) & 15u, ((t >> 14u) & 15u) + 1u, su == 1u), raw);
    let v = ((t >> 5u) & 31u) * 2048u + tw_edge(select((t >> 18u) & 15u, ((t >> 22u) & 15u) + 1u, sv == 1u), raw);
    return u | (v << 16u);
}

// `faces::SHADE_CODES` et `MOVE_CODES`, quatre par mot.
fn tw_code(t0: u32, t1: u32, k: u32) -> u32 {
    return (select(t1, t0, k < 4u) >> ((k & 3u) * 8u)) & 255u;
}

fn tw_light(sky: u32, block: u32, shade: u32, mov: u32) -> u32 {
    return ((sky * 17u) >> 2u) | (((block * 17u) >> 2u) << 8u) | (tw_code(0x3C230A00u, 0x0000FF55u, shade) << 16u) | (tw_code(0x60401000u, 0x00FFFA80u, mov) << 24u);
}

// La teinte, et sa marque (`faces::TINT_MARKS`) en alpha.
fn tw_tint(rgb: u32, mark: u32) -> u32 {
    return (rgb & 0xFFFFFFu) | (((0x00FAFEFFu >> (mark * 8u)) & 255u) << 24u);
}

fn tw_grey(g: u32) -> u32 {
    return g | (g << 8u) | (g << 16u) | 0xFF000000u;
}

fn terrain_words(index: u32, fulls: u32) -> TW {
    let s = (index >> 2u) * 6u;
    let c = index & 3u;
    let w5 = tq[s + 5u];
    var o: TW;
    if ((w5 & 0x80000000u) != 0u) {
        // Gardee entiere : ses quatre sommets.
        let v = (fulls + tq[s] + c) * 6u;
        o.a = tq[v];
        o.b = tq[v + 1u];
        o.uv = tq[v + 2u];
        o.color = tq[v + 3u];
        o.light = tq[v + 4u];
        o.tint = tq[v + 5u];
        return o;
    }
    let w0 = tq[s];
    let w1 = tq[s + 1u];
    let w2 = tq[s + 2u];
    let w3 = tq[s + 3u];
    let w4 = tq[s + 4u];
    if ((w5 & 0x40000000u) != 0u) {
        // Une plante en croix : deux pieds, deux hauteurs, une lumiere.
        let d = tw_corner((w2 >> 29u) & 3u, w2 >> 31u, c);
        let dx = bitcast<u32>(bitcast<i32>(w2 << 20u) >> 20u);
        let dz = bitcast<u32>(bitcast<i32>((w2 >> 12u) << 20u) >> 20u);
        let x = (w0 & 0xFFFFu) + d.x * dx;
        let z = (w0 >> 16u) + d.x * dz;
        let y20 = (w1 & 0xFFFFFu) + d.y * (w1 >> 20u);
        o.a = x | ((y20 >> 4u) << 16u);
        o.b = z | (((y20 & 15u) | (((w2 >> 24u) & 31u) << 4u)) << 16u);
        o.uv = tw_texel(w3, w4 & 255u, c, (w4 >> 31u) == 1u);
        o.color = tw_grey((w4 >> 8u) & 255u);
        o.light = tw_light((w4 >> 16u) & 63u, (w4 >> 22u) & 63u, (w3 >> (26u + 3u * d.y)) & 7u, select((w4 >> 28u) & 7u, (w5 >> 24u) & 7u, d.y == 1u));
        o.tint = tw_tint(w5, (w5 >> 27u) & 3u);
        return o;
    }
    // Une face sur la grille de 1/16 de bloc, perpendiculaire a un axe.
    let axis = w1 & 3u;
    let d = tw_corner((w1 >> 10u) & 3u, (w1 >> 12u) & 1u, c);
    let du = d.x * (((w1 >> 2u) & 15u) + 1u);
    let dw = d.y * (((w1 >> 6u) & 15u) + 1u);
    var g = vec3<u32>(w0 & 511u, (w0 >> 18u) & 8191u, (w0 >> 9u) & 511u);
    if (axis == 0u) {
        g.y += du;
        g.z += dw;
    } else if (axis == 1u) {
        g.z += du;
        g.x += dw;
    } else {
        g.x += du;
        g.y += dw;
    }
    let y20 = g.y * 128u;
    o.a = (g.x * 128u) | ((y20 >> 4u) << 16u);
    o.b = (g.z * 128u) | (((y20 & 15u) | (((w1 >> 13u) & 31u) << 4u)) << 16u);
    o.uv = tw_texel(w3, w4 >> 24u, c, (w0 >> 31u) == 1u);
    o.color = tw_grey((w1 >> 18u) & 255u);
    let shade = select(select((w3 >> 26u) & 7u, (w3 >> 29u) & 7u, c == 1u), select((w5 >> 24u) & 7u, (w5 >> 27u) & 7u, c == 3u), c >= 2u);
    let mov = select(select((w1 >> 26u) & 7u, (w1 >> 29u) & 7u, c == 1u), select((w2 >> 24u) & 7u, (w2 >> 27u) & 7u, c == 3u), c >= 2u);
    o.light = tw_light((w4 >> (6u * c)) & 63u, (w5 >> (6u * c)) & 63u, shade, mov);
    o.tint = tw_tint(w2, w2 >> 30u);
    return o;
}

fn tw_p(t: TW) -> vec4<u32> {
    return vec4<u32>(t.a & 0xFFFFu, t.a >> 16u, t.b & 0xFFFFu, t.b >> 16u);
}

fn tw_uv(t: TW) -> vec2<u32> {
    return vec2<u32>(t.uv & 0xFFFFu, t.uv >> 16u);
}

@vertex
fn vs_terrain_packed(@builtin(vertex_index) index: u32, @location(5) origin: vec4<i32>) -> VO {
    let t = terrain_words(index, u32(origin.z));
    let p = tw_p(t);
    return chunk_nudged(vertex(terrain_pos(p, origin.xy), terrain_uv(p, tw_uv(t)), unpack4x8unorm(t.color), unpack4x8unorm(t.light), unpack4x8unorm(t.tint)), origin.xy);
}

// Les sommets animes par le shader (light.w, en 255e), gardes sur la carte d'une image a l'autre (gfx::Kept) :
const DOME_LOW: u32 = 40u;  // voute, couleur de l'horizon
const DOME_HIGH: u32 = 41u; // voute, couleur du zenith
const STAR: u32 = 42u;      // etoile (tint.rg = son numero, pour le scintillement)
const ORB: u32 = 43u;       // soleil ou lune
const CLOUD: u32 = 44u;     // nuage : pos = son centre sans la derive ; tint = rayon x 8, coin (x, y), a plat
const RAIN: u32 = 45u;      // goutte : pos.xz = sa colonne, pos.y = le sol ; tint = graine, haut ou bas du coin
const SNOW: u32 = 46u;      // flocon, de meme

fn anim_code(light: vec4<f32>) -> u32 {
    return u32(round(light.w * 255.0));
}

const NEUTRAL: vec4<f32> = vec4<f32>(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0);

// Le ciel garde (n° 41 et 23 de l'audit) : construit autour de la camera une fois pour toutes ; la voute prend ses
// couleurs, les astres tournent et les etoiles scintillent ici ; puis tout est pousse au plan le plus lointain, pour
// ne colorier que les pixels que le terrain n'a pas couverts.
@vertex
fn vs_sky(
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) light: vec4<f32>,
    @location(4) tint: vec4<f32>,
) -> VO {
    let code = anim_code(light);
    sans_courbe = true;
    let boule = u.planete.x > 0.5 && u.planete.w < 0.5;
    var p = pos;
    var c = color;
    var t = tint;
    if (code == DOME_LOW || code == DOME_HIGH) {
        c = vec4<f32>(select(u.zenith.rgb, u.horizon.rgb, code == DOME_LOW), 1.0);
        // Sur la Terre, `horizon.wgsl` peint l'air lui-meme.
        if (u.planete.w > 0.5) {
            var o: VO;
            o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return o;
        }
        // Sur la planete, la voute suit le haut du joueur.
        if (boule) {
            p = u.plan_x.xyz * pos.x + u.plan_y.xyz * pos.y + u.plan_z.xyz * pos.z;
        }
    } else if (code == STAR || code == ORB) {
        p = vec3<f32>(pos.x * u.sky.x - pos.y * u.sky.y, pos.x * u.sky.y + pos.y * u.sky.x, pos.z);
        if (u.planete.w > 0.5 && code == ORB) {
            // Les astres de la Terre, chacun a sa place : x et y dans le plan de l'image, z dit lequel.
            var au = u.plan_astre.xyz;
            var cote = u.plan_haut.xyz;
            var k = 1.0;
            if (pos.z > 1.5 && pos.z < 2.5) {
                // La lune, son cote eclaire vers le soleil ; elle palit le jour, et rougit dans l'ombre de la Terre.
                au = u.plan_lune.xyz;
                cote = u.plan_astre.xyz;
                c = vec4<f32>(c.rgb * mix(vec3<f32>(1.0), vec3<f32>(0.80, 0.30, 0.18), u.plan_lune.w), c.a * mix(0.45, 1.0, max(u.sky.z, u.planete.z)) * f32(u.plan_ombre.w == 0.0));
            } else if (pos.z > 2.5) {
                // La lune devant le soleil : de la couleur du ciel, on ne la voit que la ou elle le cache.
                au = u.plan_ombre.xyz;
                k = u.plan_ombre.w;
                c = vec4<f32>(mix(u.zenith.rgb, u.horizon.rgb, 0.25) * 0.8 * (1.0 - u.planete.z), 1.0);
                if (k == 0.0) {
                    c.a = 0.0;
                }
            }
            let droite = normalize(cote - au * dot(cote, au) + vec3<f32>(1e-5, 0.0, 0.0));
            p = au * 90.0 + (droite * pos.x + cross(droite, au) * pos.y) * k;
        } else if (u.planete.w > 0.5) {
            p = pos;
        }
        if (u.planete.w > 0.5) {
            // La voute tourne autour de l'axe des poles.
            p = u.plan_x.xyz * p.x + u.plan_y.xyz * p.y + u.plan_z.xyz * p.z;
        }
        if (code == STAR) {
            let i = tint.r * 255.0 + tint.g * 255.0 * 256.0;
            let tw = 0.75 + 0.25 * sin(u.cam.w * 2.0 + i);
            // Sur la Terre, planete.z dit combien on est deja dans l'espace : les etoiles y brillent en plein jour.
            c.a = c.a * max(u.sky.z, u.planete.z * u.planete.w) * tw;
            // Sous l'horizon, l'etoile ne se voit pas.
            if (u.planete.w < 0.5 && select(p.y, dot(p, u.plan_y.xyz), boule) < -0.05 * 95.0) {
                c.a = 0.0;
            }
        } else {
            c.a = c.a * (1.0 - u.sky.w);
        }
        if (u.planete.w > 0.5) {
            // Sous l'horizon vrai (planete.x : de combien il baisse), rien ne se voit a travers la mer toute proche.
            if (normalize(p).y < -u.planete.x - 0.12) {
                c.a = 0.0;
            }
        }
        t = NEUTRAL;
    }
    var o = vertex(p + u.cam.xyz, uv, c, vec4<f32>(light.xyz, 0.0), t);
    // Au plan le plus lointain (0 en profondeur inversee).
    o.pos.z = o.pos.w * 1e-12;
    return o;
}

fn vertex(pos: vec3<f32>, uv: vec2<f32>, color: vec4<f32>, light_in: vec4<f32>, tint_in: vec4<f32>) -> VO {
    var p = pos;
    var light = light_in;
    var tint = tint_in;
    var color_out = color;
    let t = u.cam.w;
    let code = anim_code(light);
    if (code == CLOUD) {
        // Le nuage derive de 0,9 bloc par seconde ; detaille, il fait face a la camera ; rapide, a plat.
        let r = tint.r * 255.0 / 8.0;
        let k = vec2<f32>(tint.g * 2.0 - 1.0, tint.b * 2.0 - 1.0);
        let c = pos - vec3<f32>(t * 0.9, 0.0, 0.0);
        let far = abs(c.xz - u.cam.xz);
        if (max(far.x, far.y) > u.right.w) {
            var o: VO;
            o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return o;
        }
        if (tint.a > 0.5) {
            p = c + vec3<f32>(k.x * r, 0.0, k.y * r);
        } else {
            p = c + u.right.xyz * (k.x * r) + u.up.xyz * (k.y * r);
        }
        light.w = 0.0;
        tint = NEUTRAL;
    } else if (code == RAIN || code == SNOW) {
        // La goutte tombe de 12 blocs au-dessus de la camera, sur 24, a sa vitesse ; sous le premier toit, rien.
        let seed = tint.r;
        let rain = code == RAIN;
        let speed = select(1.6 + seed, 14.0 + seed * 6.0, rain);
        let span = 24.0;
        let y = u.cam.y + 12.0 - (seed * span + t * speed) % span;
        var o: VO;
        if (y < pos.y || u.sky.w <= 0.0) {
            o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return o;
        }
        let half = select(0.035, 0.38, rain);
        p = vec3<f32>(pos.x, y + (tint.g * 2.0 - 1.0) * half, pos.z);
        if (!rain) {
            p.x += sin(t * 1.3 + seed * 6.0) * 0.35;
            p.z += cos(t * 1.1 + seed * 9.0) * 0.35;
        }
        color_out.a = u.sky.w * 200.0 / 255.0;
        light.w = 0.0;
        tint = NEUTRAL;
    } else if (light.w > 0.9) {
        p.y += sin(t * 1.7 + pos.x * 0.9 + pos.z * 0.6) * 0.035 + sin(t * 1.1 + pos.z * 1.3) * 0.025 - 0.03;
    } else if (light.w > 0.3) {
        p.x += sin(t * 1.6 + pos.x * 1.3 + pos.z * 1.7 + pos.y) * 0.05;
        p.z += sin(t * 1.3 + pos.x * 1.1 - pos.z * 1.5) * 0.05;
    }
    // Sur la planete, tout ce qui est dans le monde plat se courbe ici ; les nuages, a plat, ne s'y montrent pas.
    if (u.planete.x > 0.5 && u.planete.w < 0.5 && !sans_courbe) {
        if (code == CLOUD) {
            var o: VO;
            o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return o;
        }
        p = courbe(p);
    }
    var o: VO;
    o.pos = u.view_proj * vec4<f32>(p, 1.0);
    o.uv = uv;
    o.uvd = vec3<f32>(uv, distance(p, u.cam.xyz));
    o.color = color_out;
    o.light = light;
    // La teinte du pays : 128/255 laisse la couleur telle quelle.
    o.tint = vec4<f32>(tint.rgb * (255.0 / 128.0), tint.a);
    o.wpos = p;
    return o;
}

// ---- La carte des ombres : la scene vue du soleil, sa profondeur seule.
struct SO {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_shadow(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>) -> SO {
    var o: SO;
    o.pos = u.shadow_vp * vec4<f32>(pos, 1.0);
    o.uv = uv;
    return o;
}

@vertex
fn vs_shadow_terrain(@location(0) p: vec4<u32>, @location(1) uv: vec2<u32>, @location(5) origin: vec2<i32>) -> SO {
    var o: SO;
    o.pos = u.shadow_vp * vec4<f32>(terrain_pos(p, origin), 1.0);
    o.uv = terrain_uv(p, uv);
    return o;
}

@vertex
fn vs_shadow_terrain_packed(@builtin(vertex_index) index: u32, @location(5) origin: vec4<i32>) -> SO {
    let t = terrain_words(index, u32(origin.z));
    let p = tw_p(t);
    var o: SO;
    o.pos = u.shadow_vp * vec4<f32>(terrain_pos(p, origin.xy), 1.0);
    o.uv = terrain_uv(p, tw_uv(t));
    return o;
}

// ---- n° 58 : une boite par instance (`gfx::BoxInst`), deployee en 36 sommets : les coins de `mesh::FACES`, leur
// place dans la tuile (`mesh::UVS`), l'ombrage de chaque face (`mesh::SHADE`), comme `push_box` le faisait.
struct BoxIn {
    @location(0) o: vec3<f32>,
    @location(1) ax: vec3<f32>,
    @location(2) ay: vec3<f32>,
    @location(3) az: vec3<f32>,
    @location(4) r0: vec4<f32>,
    @location(5) r1: vec4<f32>,
    @location(6) r2: vec4<f32>,
    @location(7) r3: vec4<f32>,
    @location(8) r4: vec4<f32>,
    @location(9) r5: vec4<f32>,
    @location(10) color: vec4<f32>,
    @location(11) light: vec4<f32>,
};

struct BoxV {
    pos: vec3<f32>,
    uv: vec2<f32>,
    face: u32,
};

fn box_vertex(vi: u32, b: BoxIn) -> BoxV {
    var corners = array<vec3<f32>, 24>(
        vec3<f32>(1., 0., 1.), vec3<f32>(1., 0., 0.), vec3<f32>(1., 1., 0.), vec3<f32>(1., 1., 1.),
        vec3<f32>(0., 0., 0.), vec3<f32>(0., 0., 1.), vec3<f32>(0., 1., 1.), vec3<f32>(0., 1., 0.),
        vec3<f32>(0., 1., 1.), vec3<f32>(1., 1., 1.), vec3<f32>(1., 1., 0.), vec3<f32>(0., 1., 0.),
        vec3<f32>(0., 0., 0.), vec3<f32>(1., 0., 0.), vec3<f32>(1., 0., 1.), vec3<f32>(0., 0., 1.),
        vec3<f32>(0., 0., 1.), vec3<f32>(1., 0., 1.), vec3<f32>(1., 1., 1.), vec3<f32>(0., 1., 1.),
        vec3<f32>(1., 0., 0.), vec3<f32>(0., 0., 0.), vec3<f32>(0., 1., 0.), vec3<f32>(1., 1., 0.),
    );
    var uvs = array<vec2<f32>, 4>(vec2<f32>(0., 1.), vec2<f32>(1., 1.), vec2<f32>(1., 0.), vec2<f32>(0., 0.));
    var order = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    var rects = array<vec4<f32>, 6>(b.r0, b.r1, b.r2, b.r3, b.r4, b.r5);
    let f = vi / 6u;
    let k = order[vi % 6u];
    let q = corners[f * 4u + k] * 2.0 - 1.0;
    let r = rects[f];
    let t = uvs[k];
    var o: BoxV;
    o.pos = b.o + b.ax * q.x + b.ay * q.y + b.az * q.z;
    o.uv = vec2<f32>(r.x + t.x * (r.z - r.x), r.y + t.y * (r.w - r.y));
    o.face = f;
    return o;
}

@vertex
fn vs_box(@builtin(vertex_index) vi: u32, b: BoxIn) -> VO {
    var shade = array<u32, 6>(214u, 190u, 255u, 120u, 178u, 154u);
    let v = box_vertex(vi, b);
    // Comme `push_box` : la couleur entiere fois l'ombrage de la face, divise par 255, arrondi vers le bas.
    let c = vec3<u32>(round(b.color.rgb * 255.0)) * shade[v.face] / 255u;
    let color = vec4<f32>(vec3<f32>(c) / 255.0, b.color.a);
    return vertex(v.pos, v.uv, color, b.light, vec4<f32>(128.0, 128.0, 128.0, 255.0) / 255.0);
}

// n° 67 : une particule par instance : un carre autour de son centre, deja tourne vers la camera (comme `push_sprite`).
struct QuadIn {
    @location(0) o: vec3<f32>,
    @location(1) r: vec3<f32>,
    @location(2) u: vec3<f32>,
    @location(3) rect: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) light: vec4<f32>,
};

fn quad_vertex(vi: u32, q: QuadIn) -> BoxV {
    var ab = array<vec2<f32>, 4>(vec2<f32>(0., 1.), vec2<f32>(1., 1.), vec2<f32>(1., 0.), vec2<f32>(0., 0.));
    var order = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let t = ab[order[vi % 6u]];
    var o: BoxV;
    o.pos = q.o + q.r * (t.x * 2.0 - 1.0) + q.u * (1.0 - t.y * 2.0);
    o.uv = vec2<f32>(q.rect.x + (q.rect.z - q.rect.x) * t.x, q.rect.y + (q.rect.w - q.rect.y) * t.y);
    o.face = 0u;
    return o;
}

@vertex
fn vs_quad(@builtin(vertex_index) vi: u32, q: QuadIn) -> VO {
    let v = quad_vertex(vi, q);
    return vertex(v.pos, v.uv, q.color, q.light, vec4<f32>(128.0, 128.0, 128.0, 255.0) / 255.0);
}

@vertex
fn vs_shadow_quad(@builtin(vertex_index) vi: u32, q: QuadIn) -> SO {
    let v = quad_vertex(vi, q);
    var o: SO;
    o.pos = u.shadow_vp * vec4<f32>(v.pos, 1.0);
    o.uv = v.uv;
    return o;
}

@vertex
fn vs_shadow_box(@builtin(vertex_index) vi: u32, b: BoxIn) -> SO {
    let v = box_vertex(vi, b);
    var o: SO;
    o.pos = u.shadow_vp * vec4<f32>(v.pos, 1.0);
    o.uv = v.uv;
    return o;
}

// Les feuilles et les plantes gardent leurs trous : leur ombre est ajouree.
@fragment
fn fs_shadow(i: SO) {
    let page = floor(i.uv.y);
    let a = textureSampleLevel(atlas, samp, vec2<f32>(i.uv.x, i.uv.y - page), i32(page), 0.0).a;
    if (a < 0.3) {
        discard;
    }
}

// L'atlas range une page par couche : le jeu, les mods, puis la suite du jeu. Les coordonnees sont celles de
// pages empilees : v de 0 a 1 pour le jeu, de 1 a 2 pour les mods, de 2 a 3 pour la suite du jeu, etc. Le niveau
// de detail se calcule sur ces coordonnees continues : au bord d'une page, le saut d'une couche a l'autre ne le
// fausse pas.
//
// G21 : le niveau de detail se calcule ici, borne au dernier mipmap choisi ; le filtrage RGSS prend quatre points
// sur une grille tournee dans le pixel ; l'anisotrope, jusqu'a 2, 4 ou 8 points le long du grand axe du pixel,
// chacun au niveau de detail de son petit axe.
fn tex(uv: vec2<f32>) -> vec4<f32> {
    return tex_d(uv, dpdx(uv), dpdy(uv));
}

// La meme, avec les derivees donnees : le relief profond deplace le point lu, pas sa taille a l'ecran.
// Les liquides bougent : deux copies de leur tuile glissent l'une sur l'autre, dans deux directions, et le pixel le plus
// clair des deux l'emporte. Les pixels restent nets (le dessin n'est jamais melange), les cretes de l'eau se croisent,
// les veines de la lave coulent entre ses plaques.
fn tex_d(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let page = floor(uv.y);
    let id = page * 1024.0 + floor((uv.y - page) * 32.0) * 32.0 + floor(uv.x * 32.0);
    // Le feu et l'onibi : une image apres l'autre (n images par seconde), prises a la suite dans l'atlas.
    if (id == u.anim.w || id == u.anim2.y) {
        let n = u.anim2.w;
        let tile = select(u.anim2.z, u.anim2.x, id == u.anim.w) + floor(fract(u.cam.w) * n);
        let pg = floor(tile / 1024.0);
        let k = tile - pg * 1024.0;
        let o = vec2<f32>(floor(k % 32.0) / 32.0, pg + floor(k / 32.0) / 32.0);
        return tex_raw(o + fract(uv * 32.0) / 32.0, dx, dy);
    }
    let kind = select(select(select(0, 3, id == u.anim.z), 2, id == u.anim.y), 1, id == u.anim.x);
    if (kind == 0) {
        return tex_raw(uv, dx, dy);
    }
    let o = floor(uv * 32.0) / 32.0;
    let f = fract(uv * 32.0);
    let t = u.cam.w;
    var a = vec2<f32>(t * 0.031, t * 0.017);
    var b = vec2<f32>(-t * 0.022, t * 0.039);
    if (kind > 1) {
        a = vec2<f32>(t * 0.011, t * 0.006);
        b = vec2<f32>(-t * 0.007, -t * 0.012);
    }
    let ca = tex_raw(o + fract(f + a) / 32.0, dx, dy);
    let cb = tex_raw(o + fract(f + b) / 32.0, dx, dy);
    let w = vec3<f32>(0.299, 0.587, 0.114);
    let c = select(cb, ca, dot(ca.rgb, w) >= dot(cb.rgb, w));
    // Dans le noyau de la Terre, ce liquide est du fer en fusion : presque blanc, ses plaques a peine plus sombres.
    if (kind > 1 && u.planete.w > 0.5 && u.planete.y > 0.5) {
        let l = dot(c.rgb, w);
        return vec4<f32>(mix(vec3<f32>(1.0, 0.72, 0.30), vec3<f32>(1.0, 0.98, 0.86), smoothstep(0.25, 0.75, l)), c.a);
    }
    return c;
}

fn tex_raw(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let page = floor(uv.y);
    let p = vec2<f32>(uv.x, uv.y - page);
    let size = atlas_size();
    let lx = length(dx) * size;
    let ly = length(dy) * size;
    let top = u.opts.z;
    if (u.opts.x > 1.5) {
        let major = select(dy, dx, lx >= ly);
        let big = max(lx, ly);
        let small = max(min(lx, ly), 1e-6);
        let n = clamp(ceil(big / small), 1.0, u.opts.y);
        let lod = clamp(log2(max(big / n, 1e-6)), 0.0, top);
        var acc = vec4<f32>(0.0);
        for (var k = 0; k < 8; k++) {
            if (f32(k) >= n) {
                break;
            }
            let o = (f32(k) + 0.5) / n - 0.5;
            acc += textureSampleLevel(atlas, samp, p + major * o, i32(page), lod);
        }
        return acc / n;
    }
    let lod = clamp(log2(max(max(lx, ly), 1e-6)), 0.0, top);
    if (u.opts.x > 0.5) {
        var acc = textureSampleLevel(atlas, samp, p + dx * 0.125 + dy * 0.375, i32(page), lod);
        acc += textureSampleLevel(atlas, samp, p - dx * 0.375 + dy * 0.125, i32(page), lod);
        acc += textureSampleLevel(atlas, samp, p + dx * 0.375 - dy * 0.125, i32(page), lod);
        acc += textureSampleLevel(atlas, samp, p - dx * 0.125 - dy * 0.375, i32(page), lod);
        return acc * 0.25;
    }
    return textureSampleLevel(atlas, samp, p, i32(page), lod);
}

// G21 : le fondu du chunk ou tombe ce point (1 hors des chunks : le ciel, les entites sans eclairage).
fn fade(i: VO) -> f32 {
    if (i.light.z > 0.5 || u.planete.x > 0.5 && u.planete.w < 0.5) {
        return 1.0;
    }
    let c = vec2<i32>(floor(i.wpos.xz / 16.0)) & vec2<i32>(511);
    return textureLoad(fades, c, 0).r;
}

// n° 50, comme Horizon : avec le terrain lointain dessous, un chunk qui apparait se fond par-dessus, en trame (voir
// `far_faded`) ; il passe dans le pipeline des faces decoupees le temps de son fondu (`Kind::Cut`).
fn chunk_faded(i: VO, dx: vec3<f32>, dy: vec3<f32>) -> bool {
    if (u.up.w < 0.5) {
        return false;
    }
    let v = fade(i) * 255.0;
    if (v > 254.5) {
        return false;
    }
    let c = vec2<i32>(floor(i.wpos.xz / 16.0));
    let shown = chunk_shown(v, fade_start(bitcast<vec2<u32>>(c)));
    let n = abs(cross(dx, dy));
    var plane = i.wpos.xy;
    if (n.x >= n.y && n.x >= n.z) {
        plane = i.wpos.yz;
    } else if (n.y >= n.z) {
        plane = i.wpos.xz;
    }
    return dither_hidden(shown, plane, max(length(dx), length(dy)));
}

// La part montree d'un chunk dont la case de la grille des fondus vaut `v` (0 a 127 : il apparait ; 128 a 254 : il
// s'efface, `Gfx::render`), sa colonne commencant a `start`.
fn chunk_shown(v: f32, start: f32) -> f32 {
    let out = v > 127.5;
    let k = select(v / 127.0, (v - 128.0) / 126.0, out);
    let ramp = clamp((k - start) * 2.0, 0.0, 1.0);
    return select(ramp, 1.0 - ramp, out);
}

// La luminosite reglee (params.z, 0,5 par defaut) : au-dessus, la courbe claire de Minecraft (1 - (1 - v)^4) ;
// au-dessous, des ombres plus profondes.
fn gamma(v: f32) -> f32 {
    let k = u.params.z * 2.0 - 1.0;
    if (k >= 0.0) {
        return mix(v, 1.0 - pow(1.0 - v, 4.0), k);
    }
    return mix(v, v * v, -k);
}

// La part du brouillard en ce point (0 pres, 1 au loin).
fn fog_of(i: VO) -> f32 {
    let f = clamp((i.uvd.z - u.fog.a) / (u.params.y - u.fog.a), 0.0, 1.0);
    return f * f * (3.0 - 2.0 * f);
}

// La lumiere des lampes portees en ce point : un cran de moins par bloc, comme celle d'une lampe posee.
fn portee(p: vec3<f32>) -> f32 {
    var l = 0.0;
    for (var k = 0; k < 4; k += 1) {
        if (u.lampes[k].w > 0.0) {
            l = max(l, u.lampes[k].w - distance(p, u.lampes[k].xyz) / 15.0);
        }
    }
    return l;
}

// light.x = lumiere du ciel, light.y = lumiere des blocs, light.z = 1 pour ignorer eclairage et brouillard.
// `sunlit` : la part de la lumiere du ciel qui arrive ici (1 au soleil, moins a l'ombre d'un arbre ou d'une falaise).
fn shade(i: VO, t: vec4<f32>, sunlit: f32) -> vec3<f32> {
    let base = t.rgb * i.color.rgb * i.tint.rgb;
    if (i.light.z > 0.5) {
        return base;
    }
    // Le ciel eclaire avec sa propre teinte (bleutee la nuit), les torches en orange chaud.
    var sky = gamma(pow(0.8, 15.0 * (1.0 - i.light.x * jour_ici(i.wpos)))) * u.sun.rgb;
    // Les ombres du soleil n'otent que sa part directe : le ciel eclaire encore l'ombre.
    sky *= 1.0 - u.fx.z * 0.5 * (1.0 - sunlit);
    let blk = gamma(pow(0.8, 15.0 * (1.0 - max(i.light.y, portee(i.wpos))))) * vec3<f32>(1.0, 0.85, 0.62);
    var lit = max(sky, blk);
    // Ombres en paliers, comme sur un celluloid.
    // Aplats de celluloid : on arrondit l'intensite, pas chaque couleur a part
    // (sinon la lumiere chaude des lanternes se decompose en anneaux rouges et jaunes).
    // La force des aplats se regle (Parametres > Textures) : 0 une lumiere continue, 1 des paliers francs.
    let peak = max(max(lit.r, lit.g), max(lit.b, 0.001));
    lit = mix(lit, lit * (floor(peak * 6.0 + 0.5) / 6.0 / peak), u.look.x);
    // Ombres des coins : les sommets du terrain portent le nombre de blocs pleins autour d'eux (voir mesh::TERRAIN).
    if (i.light.z > 0.02) {
        let occ = clamp((i.light.z * 255.0 - 10.0) / 75.0, 0.0, 1.0);
        lit *= 1.0 - u.look.y * 0.5 * occ;
    }
    lit = max(lit, vec3<f32>(u.params.w));
    // Sans terrain lointain, le chunk qui apparait sort du brouillard (G21) ; avec, il apparait en trame par-dessus
    // (`chunk_faded`).
    let f = select(fade(i), 1.0, u.up.w > 0.5);
    return mix(u.fog.rgb, mix(base * lit, u.fog.rgb, fog_of(i)), f);
}

// La clarte d'un point de la tuile ou tombe `uv`, decale de `d` (en tuile) : on reste dans la tuile, qui se repete.
fn lum_at(uv: vec2<f32>, d: vec2<f32>, lod: f32) -> f32 {
    let o = floor(uv * 32.0) / 32.0;
    let p = o + fract(fract(uv * 32.0) + d) / 32.0;
    let page = floor(p.y);
    let c = textureSampleLevel(atlas, samp, vec2<f32>(p.x, p.y - page), i32(page), lod).rgb;
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// Un point de la carte de relief : la tuile `o` (son coin), `f` la place dans la tuile (0 a 1, qui se repete). Lu
// texel par texel et melange a la main : la tuile se repete sans deborder sur ses voisines, donc sans raccord.
fn relief_at(o: vec2<f32>, f: vec2<f32>, lod: f32) -> vec4<f32> {
    let lv = clamp(i32(round(lod)), 0, 5);
    let size = 64i >> u32(lv);
    let page = i32(floor(o.y + 0.5 / 32.0));
    let tile = vec2<i32>(i32(round(o.x * 32.0)), i32(round((o.y - f32(page)) * 32.0)));
    let base = tile * i32(size);
    let p = fract(f) * f32(size) - 0.5;
    let i0 = vec2<i32>(floor(p));
    let t = p - floor(p);
    let s = i32(size);
    let a = textureLoad(relief_map, base + (i0 % s + s) % s, page, lv);
    let b = textureLoad(relief_map, base + ((i0 + vec2<i32>(1, 0)) % s + s) % s, page, lv);
    let c = textureLoad(relief_map, base + ((i0 + vec2<i32>(0, 1)) % s + s) % s, page, lv);
    let d = textureLoad(relief_map, base + ((i0 + vec2<i32>(1, 1)) % s + s) % s, page, lv);
    return mix(mix(a, b, t.x), mix(c, d, t.x), t.y);
}

// Ce qu'une image garde du fragment, calcule avant toute branche (les derivees l'exigent).
struct Deriv {
    dp1: vec3<f32>,
    dp2: vec3<f32>,
    du1: vec2<f32>,
    du2: vec2<f32>,
};

fn deriv(i: VO) -> Deriv {
    var d: Deriv;
    d.dp1 = dpdx(i.wpos);
    d.dp2 = dpdy(i.wpos);
    d.du1 = dpdx(i.uvd.xy);
    d.du2 = dpdy(i.uvd.xy);
    return d;
}

// La normale de la face, tournee vers la camera.
fn face_normal(i: VO, d: Deriv) -> vec3<f32> {
    let n = normalize(cross(d.dp1, d.dp2));
    return n * select(-1.0, 1.0, dot(n, u.cam.xyz - i.wpos) >= 0.0);
}

// La part du soleil qui arrive en ce point : sa carte des ombres (seize points compares, des bords doux), et la face
// tournee vers lui ou non. 1 sans ombres du soleil.
fn sun_shadow(wpos: vec3<f32>, n: vec3<f32>, facing: bool) -> f32 {
    if (u.fx.z <= 0.0 || u.zenith.w < 1.0) {
        return 1.0;
    }
    let l = u.light.xyz;
    let ndl = dot(n, l);
    // Un petit pas vers la lumiere et le long de la normale : la surface ne s'ombre pas elle-meme.
    let c = u.shadow_vp * vec4<f32>(wpos + n * 0.06 + l * 0.03, 1.0);
    let p = c.xyz / c.w;
    let uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    var vis = 1.0;
    if (all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0)) && p.z < 1.0) {
        let texel = 1.0 / u.zenith.w;
        var sum = 0.0;
        for (var y = -1; y <= 2; y++) {
            for (var x = -1; x <= 2; x++) {
                sum += textureSampleCompareLevel(shadow_map, shadow_samp, uv + (vec2<f32>(f32(x), f32(y)) - 0.5) * texel * 1.2, p.z);
            }
        }
        vis = sum / 16.0;
        // Au bord de la carte, l'ombre s'efface plutot que de s'arreter net.
        let edge = max(abs(p.x), abs(p.y));
        vis = mix(vis, 1.0, smoothstep(0.82, 1.0, edge));
    }
    if (facing) {
        vis *= smoothstep(-0.08, 0.22, ndl);
    }
    return vis;
}

// Ce que le relief fait d'un point d'un bloc : ou lire la texture (le relief profond la creuse), de combien
// l'eclaircir ou l'assombrir, son reflet, sa lueur, et la part du soleil qui l'atteint.
struct Surf {
    uv: vec2<f32>,
    f: f32,
    spec: f32,
    glow: f32,
    sun: f32,
};

// La profondeur d'un point de la tuile (0 au sommet, 1 au fond des creux).
fn depth_at(o: vec2<f32>, f: vec2<f32>, lod: f32) -> f32 {
    return 1.0 - relief_at(o, f, lod).r;
}

// Relief des blocs (Parametres > Textures). La carte de relief donne la hauteur de chaque point (les blocs dessines par
// formules, la vraie ; les autres, leur clarte) ; la normale s'incline selon sa pente, et la lumiere du ciel (le soleil
// ou la lune, d'ou ils sont) ou celle des torches eclaire ou assombrit chaque bosse. Profond : vue de biais, la texture se
// creuse (parallaxe), et les bosses ombrent les creux. Les aretes des blocs s'adoucissent. Le repere de la face vient des
// derivees : les variantes tournees ou retournees restent justes. De loin, rien.
fn surface(i: VO, d: Deriv) -> Surf {
    var s: Surf;
    s.uv = i.uv;
    s.f = 1.0;
    s.spec = 0.0;
    s.glow = 0.0;
    let terrain = i.light.z > 0.02 && i.light.z < 0.5;
    let unlit = i.light.z > 0.5;
    let n = face_normal(i, d);
    s.sun = 1.0;
    if (!unlit) {
        // Les plantes en croix se voient des deux cotes : elles ne s'ombrent pas d'etre tournees.
        s.sun = sun_shadow(i.wpos, n, i.light.w < 0.3);
    }
    let lod = log2(max(max(length(d.du1), length(d.du2)) * 2048.0, 1e-6));
    if (u.look.w < 0.5) {
        // Sans carte de relief (telephones, web) : la clarte de la texture sert de hauteur.
        let size = atlas_size();
        let near = lod;
        if (u.look.z > 0.0 && terrain && near < 2.0) {
            let tl = tangents(n, d);
            let h = lum_at(i.uv, vec2<f32>(0.0), max(lod + log2(size / 2048.0), 0.0));
            let e = 1.0 / 64.0;
            let l0 = max(lod + log2(size / 2048.0), 0.0);
            let hx = lum_at(i.uv, vec2<f32>(e, 0.0), l0) - h;
            let hy = lum_at(i.uv, vec2<f32>(0.0, e), l0) - h;
            let light = normalize(vec3<f32>(0.4, 0.85, 0.35));
            let m = normalize(n - 5.0 * u.look.z * (hx * tl[0] + hy * tl[1]));
            let fade = clamp(2.0 - near, 0.0, 1.0);
            s.f = clamp(1.0 + 1.3 * (dot(m, light) - dot(n, light)) * fade, 0.6, 1.4);
        }
        return s;
    }
    let o = floor(i.uv * 32.0) / 32.0;
    var f = fract(i.uv * 32.0);
    let here = relief_at(o, f, lod);
    s.glow = here.b;
    if (!terrain || lod > 2.5 || u.look.z <= 0.0) {
        return s;
    }
    let fade = clamp(2.5 - lod, 0.0, 1.0);
    let tl = tangents(n, d);
    let tg = tl[0];
    let bt = tl[1];
    let v = normalize(u.cam.xyz - i.wpos);
    let k = u.look.z;
    // La lumiere : celle du ciel la ou il eclaire, celle des torches (comme venue de pres de l'oeil) ailleurs.
    let wsky = i.light.x * u.light.w;
    let wblk = i.light.y * 0.8;
    let lb = normalize(v + n * 0.6 + vec3<f32>(0.0, 0.4, 0.0));
    var l = normalize(u.light.xyz * wsky + lb * wblk + n * 0.001);
    if (wsky + wblk < 0.02) {
        l = normalize(vec3<f32>(0.4, 0.85, 0.35));
    }
    var depth = 1.0 - here.r;
    var shadow = 1.0;
    let scale = 0.06 * k;
    // Relief profond : on suit le regard dans l'epaisseur de la texture jusqu'a toucher le relief (parallaxe).
    if (u.fx.x > 0.5 && i.uvd.z < 28.0 && k > 0.0) {
        let vt = vec3<f32>(dot(v, tg), dot(v, bt), dot(v, n));
        let steps = mix(28.0, 10.0, clamp(vt.z, 0.0, 1.0));
        let delta = -vt.xy / max(vt.z, 0.2) * scale / steps;
        var cur = f;
        var layer = 0.0;
        var dh = depth_at(o, cur, lod);
        var prev = cur;
        var prev_d = dh;
        var prev_layer = 0.0;
        for (var n_ = 0; n_ < 28; n_++) {
            if (f32(n_) >= steps || layer >= dh) {
                break;
            }
            prev = cur;
            prev_d = dh;
            prev_layer = layer;
            cur += delta;
            layer += 1.0 / steps;
            dh = depth_at(o, cur, lod);
        }
        // Entre les deux derniers pas, la ou le regard croise le relief.
        let after = dh - layer;
        let before = prev_d - prev_layer;
        let w = clamp(after / min(after - before, -1e-4), 0.0, 1.0);
        let hit = mix(cur, prev, w);
        let near = 1.0 - smoothstep(18.0, 28.0, i.uvd.z);
        f = mix(f, hit, near * fade);
        depth = depth_at(o, f, lod);
        // Ses ombres : du point touche vers la lumiere, une bosse plus haute le cache.
        if (u.fx.x > 1.5) {
            let lt = vec3<f32>(dot(l, tg), dot(l, bt), dot(l, n));
            if (lt.z > 0.05 && depth > 0.02) {
                var occ = 0.0;
                for (var j = 1; j <= 8; j++) {
                    let t = f32(j) / 8.0;
                    let ray = depth * (1.0 - t);
                    let q = f + lt.xy / lt.z * scale * (depth - ray);
                    occ = max(occ, (ray - depth_at(o, q, lod)) * (1.0 - t));
                }
                shadow = 1.0 - clamp(occ * 6.0, 0.0, 0.55) * near * fade;
            }
        }
        s.uv = o + fract(f) / 32.0;
    }
    // La normale du relief, d'apres la pente de la hauteur.
    let e = 1.0 / 64.0;
    let hx = depth_at(o, f - vec2<f32>(e, 0.0), lod) - depth_at(o, f + vec2<f32>(e, 0.0), lod);
    let hy = depth_at(o, f - vec2<f32>(0.0, e), lod) - depth_at(o, f + vec2<f32>(0.0, e), lod);
    let m = normalize(n - 2.2 * k * (hx * tg + hy * bt) * fade);
    let lit = 1.0 + 1.3 * (dot(m, l) - dot(n, l));
    s.f = clamp(lit, 0.55, 1.45) * shadow;
    // Le reflet des points brillants (minerais, clous, packs « PBR ») : la lumiere du ciel, renvoyee vers l'oeil.
    let shine = relief_at(o, f, lod).g;
    if (shine > 0.01 && wsky > 0.01) {
        let r = reflect(-u.light.xyz, m);
        s.spec = shine * pow(max(dot(r, v), 0.0), 36.0) * 0.9 * wsky * s.sun * fade;
    }
    return s;
}

// Le repere de la face : la direction ou la texture avance en u, et en v.
fn tangents(n: vec3<f32>, d: Deriv) -> array<vec3<f32>, 2> {
    let p2 = cross(d.dp2, n);
    let p1 = cross(n, d.dp1);
    var tg = p2 * d.du1.x + p1 * d.du2.x;
    var bt = p2 * d.du1.y + p1 * d.du2.y;
    let k = inverseSqrt(max(max(dot(tg, tg), dot(bt, bt)), 1e-12));
    return array<vec3<f32>, 2>(normalize(tg * k), normalize(bt * k));
}

@fragment
fn fs_opaque(i: VO) -> @location(0) vec4<f32> {
    let d = deriv(i);
    let wdx = dpdx(i.wpos);
    let wdy = dpdy(i.wpos);
    if (chunk_faded(i, wdx, wdy)) {
        discard;
    }
    let s = surface(i, d);
    var t = tex_d(s.uv, d.du1, d.du2);
    // G79 : le flanc du bloc d'herbe (teinte marquee a 250) : seule sa bordure d'herbe (alpha 254) prend la teinte du
    // pays ; la terre reste telle quelle.
    var j = i;
    if (abs(i.tint.a - 250.0 / 255.0) < 0.002 && t.a > 0.998) {
        j.tint = vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
    // G21 : feuilles pleines (tint.a < 1 marque le feuillage) : les trous prennent la couleur sombre du feuillage.
    if (u.opts.w < 0.5 && i.tint.a < 0.995 && t.a < 0.3) {
        let page = floor(i.uv.y);
        let avg = textureSampleLevel(atlas, samp, vec2<f32>(i.uv.x, i.uv.y - page), i32(page), 4.0 + log2(atlas_size() / 2048.0));
        t = vec4<f32>(avg.rgb * 0.45, 1.0);
    }
    if (t.a < 0.3) {
        discard;
    }
    let col = shade(j, vec4<f32>(t.rgb * s.f, t.a), s.sun) + s.spec * u.sun.rgb * (1.0 - fog_of(i));
    return vec4<f32>(col, s.glow);
}

// Les blocs pleins et opaques (pierre, terre, bois...) : leur texture n'a pas de trou, donc pas de `discard`.
// Sans lui, les cartes des telephones (Apple, Mali, Adreno) ecartent ce qui est cache avant de le colorier.
@fragment
fn fs_solid(i: VO) -> @location(0) vec4<f32> {
    let d = deriv(i);
    let s = surface(i, d);
    let t = tex_d(s.uv, d.du1, d.du2);
    var j = i;
    if (abs(i.tint.a - 250.0 / 255.0) < 0.002 && t.a > 0.998) {
        j.tint = vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
    let col = shade(j, vec4<f32>(t.rgb * s.f, t.a), s.sun) + s.spec * u.sun.rgb * (1.0 - fog_of(i));
    return vec4<f32>(col, s.glow);
}

// Lueur : une silhouette blanche translucide, decoupee comme la texture.
@fragment
fn fs_glow(i: VO) -> @location(0) vec4<f32> {
    let t = tex_d(i.uv, dpdx(i.uvd.xy), dpdy(i.uvd.xy));
    if (t.a < 0.3) {
        discard;
    }
    return vec4<f32>(1.0, 1.0, 0.92, 0.45);
}

// La pente de la surface de l'eau : quelques vagues de directions, de tailles et de vitesses differentes.
fn waves(p: vec2<f32>, t: f32) -> vec3<f32> {
    var dx = 0.0;
    var dz = 0.0;
    var dirs = array<vec2<f32>, 5>(vec2<f32>(0.8, 0.6), vec2<f32>(-0.4, 0.92), vec2<f32>(0.95, -0.3), vec2<f32>(-0.7, -0.71), vec2<f32>(0.2, -0.98));
    var freq = array<f32, 5>(0.9, 1.7, 3.1, 5.3, 8.7);
    var amp = array<f32, 5>(0.05, 0.03, 0.016, 0.009, 0.005);
    var speed = array<f32, 5>(1.1, 1.6, 2.3, 3.1, 4.2);
    for (var k = 0; k < 5; k++) {
        let c = cos(dot(dirs[k], p) * freq[k] + t * speed[k]) * amp[k] * freq[k];
        dx += dirs[k].x * c;
        dz += dirs[k].y * c;
    }
    return normalize(vec3<f32>(-dx, 1.0, -dz));
}

// La distance d'une profondeur (inversee : 1 tout pres, 0 au loin).
fn lin_depth(z: f32) -> f32 {
    return NEAR * FAR / (NEAR + z * (FAR - NEAR));
}

@fragment
fn fs_trans(i: VO) -> @location(0) vec4<f32> {
    let d = deriv(i);
    let wdx = dpdx(i.wpos);
    let wdy = dpdy(i.wpos);
    if (chunk_faded(i, wdx, wdy)) {
        discard;
    }
    var uv = i.uv;
    // Vitres et shoji raccordes (Parametres > Textures) : la ou le voisin est une vitre pareille, le cadre du bord
    // droit (et du bas) disparait ; celui du voisin sert pour les deux, et le treillis continue d'un bloc a l'autre.
    if (i.light.w > 0.05 && i.light.w < 0.2) {
        let mask = u32(round(i.light.w * 255.0)) - 16u;
        let o = floor(uv * 32.0) / 32.0;
        var f = fract(uv * 32.0);
        if ((mask & 1u) != 0u && f.x > 0.93) {
            f.x -= 0.1;
        }
        if ((mask & 2u) != 0u && f.y > 0.93) {
            f.y -= 0.1;
        }
        uv = o + f / 32.0;
    }
    let t = tex_d(uv, d.du1, d.du2);
    var a = t.a * i.color.a;
    if (a < 0.01) {
        discard;
    }
    let n = face_normal(i, d);
    let unlit = i.light.z > 0.5;
    var sunlit = 1.0;
    if (!unlit) {
        sunlit = sun_shadow(i.wpos, n, true);
    }
    var col = shade(i, t, sunlit);
    // L'eau (Parametres > Textures) : des vagues qui bougent, le ciel qui s'y reflete (plus fort vu de biais), l'eclat
    // du soleil ; profonde, plus sombre et plus opaque a mesure que le fond s'eloigne, une ecume claire au bord.
    if (u.fx.w > 0.5 && i.light.w > 0.9 && n.y > 0.5 && !unlit) {
        let v = normalize(u.cam.xyz - i.wpos);
        let w = waves(i.wpos.xz, u.cam.w);
        let fres = 0.02 + 0.98 * pow(1.0 - max(dot(w, v), 0.0), 5.0);
        let r = reflect(-v, w);
        let sky = mix(u.fog.rgb, u.zenith.rgb, clamp(r.y * 1.6, 0.0, 1.0));
        let open = smoothstep(0.45, 1.0, i.light.x);
        let fg = fog_of(i);
        col = mix(col, sky, fres * 0.8 * open * (1.0 - fg));
        let glint = pow(max(dot(reflect(-u.light.xyz, w), v), 0.0), 280.0) * 3.5 * u.light.w * open * sunlit;
        col += glint * u.sun.rgb * (1.0 - fg);
        a = mix(a, 1.0, fres * 0.55);
        if (u.fx.w > 1.5) {
            let floor_z = lin_depth(textureLoad(scene_depth, vec2<i32>(i.pos.xy), 0).r);
            let deep = max(floor_z - lin_depth(i.pos.z), 0.0);
            let k = 1.0 - exp(-deep * 0.16);
            col = mix(col, col * vec3<f32>(0.3, 0.5, 0.62), k * 0.65 * (1.0 - fg));
            a = clamp(mix(0.3, 0.96, k), a * 0.6, 1.0);
            // L'ecume : la ou l'eau est a peine profonde, des bulles qui vont et viennent.
            let foam = (1.0 - smoothstep(0.0, 0.3, deep)) * (0.55 + 0.45 * sin(u.cam.w * 2.0 + i.wpos.x * 3.0 + i.wpos.z * 2.3));
            col = mix(col, vec3<f32>(0.92, 0.95, 0.97) * max(jour_ici(i.wpos), 0.25), foam * 0.45 * (1.0 - fg));
            a = max(a, foam * 0.7);
        }
    }
    return vec4<f32>(col, a);
}

struct UO {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_ui(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>) -> UO {
    var o: UO;
    o.pos = vec4<f32>(pos, 0.0, 1.0);
    o.uv = uv;
    o.color = color;
    return o;
}

@fragment
fn fs_ui(i: UO) -> @location(0) vec4<f32> {
    // Une lettre, une icone, un coin rond (`lettres.rs`) : sa page ne dit que l'opacite.
    if (i.uv.y >= 64.0) {
        return vec4<f32>(i.color.rgb, i.color.a * textureSampleLevel(lettres, smooth_samp, vec2<f32>(i.uv.x, i.uv.y - 64.0), 0.0).r);
    }
    let page = floor(i.uv.y);
    return textureSampleLevel(atlas, samp_ui, vec2<f32>(i.uv.x, i.uv.y - page), i32(page), 0.0) * i.color;
}

// ---- n° 45 a 54 de l'audit Horizon : le terrain lointain, en cubes (voir `lointain.rs`) : un quad par instance, la
// texture des blocs repetee bloc par bloc, la meme lumiere et le meme brouillard que de pres.
struct FarU {
    org: vec4<i32>,  // xy = le coin de l'affichage, en blocs du monde
    near: vec4<i32>, // xy = le chunk de la camera (affichage), z = la portee des vrais chunks (en chunks), w = 1
};
// Par tuile : son coin (blocs du monde), son niveau (une case = 2^niveau blocs), 1 si elle se dessine.
@group(2) @binding(0) var<storage, read> far_slots: array<vec4<i32>>;
@group(2) @binding(1) var<uniform> fu: FarU;
// Les chunks dessines de pres (512 x 512, replie) : le terrain lointain s'y efface.
@group(2) @binding(2) var near_grid: texture_2d<f32>;

// Les coins des faces, dans l'ordre de `mesh::FACES` (+x, -x, +y, -y, +z, -z) : 3 bits par coin (x, y, z), 12 par
// face, deux faces par mot. Des calculs plutot que des tableaux indexes au vol (que la carte recopie en memoire lente
// a chaque sommet : 8 ms pour un million de quads).
fn far_corner(face: u32, c: u32) -> vec3<f32> {
    let word = select(select(0x681decu, 0x9484feu, face < 4u), 0x5a0ecdu, face < 2u);
    let b = (word >> ((face & 1u) * 12u + c * 3u)) & 7u;
    return vec3<f32>(f32(b & 1u), f32((b >> 1u) & 1u), f32(b >> 2u));
}

fn far_normal(face: u32) -> vec3<f32> {
    let axis = face >> 1u;
    let n = vec3<f32>(f32(axis == 0u), f32(axis == 1u), f32(axis == 2u));
    return select(n, -n, (face & 1u) != 0u);
}

// L'ombrage de chaque face, comme `mesh::SHADE`.
fn far_shade(face: u32) -> f32 {
    switch face {
        case 0u: { return 214.0 / 255.0; }
        case 1u: { return 190.0 / 255.0; }
        case 2u: { return 1.0; }
        case 3u: { return 120.0 / 255.0; }
        case 4u: { return 178.0 / 255.0; }
        default: { return 154.0 / 255.0; }
    }
}

struct FarV {
    @builtin(position) pos: vec4<f32>,
    // La place dans la tuile, en blocs (la texture s'y repete) ; la place dans l'affichage.
    // xyz : la place dans la tuile ; w : la distance a la camera (n° 24 : 5 emplacements au lieu de 8).
    @location(0) local: vec4<f32>,
    @location(1) wpos: vec3<f32>,
    // La tuile (16 bits bas) et ses marques (16 hauts) ; son fondu (`lointain::Far::fade`, n° 50 ; 0 : entiere) ;
    // le coin de la tuile de la carte (x, z).
    @location(2) @interpolate(flat) ids: vec4<u32>,
    @location(3) tint: vec4<f32>,
};

fn far_tile(i: FarV) -> u32 {
    return i.ids.x & 0xffffu;
}

fn far_info(i: FarV) -> u32 {
    return i.ids.x >> 16u;
}

fn far_fade_code(i: FarV) -> u32 {
    return i.ids.y;
}

fn far_origin(i: FarV) -> vec2<i32> {
    return vec2<i32>(bitcast<i32>(i.ids.z), bitcast<i32>(i.ids.w));
}

// Les quads (`lointain::FarQuad`, 5 mots chacun) : la place, la hauteur, la tuile et ses marques, la teinte, la tuile
// de la carte a laquelle il appartient.
@group(2) @binding(3) var<storage, read> far_quads: array<u32>;

@vertex
fn vs_far(@builtin(vertex_index) index: u32) -> FarV {
    var o: FarV;
    // Le sommet n° 4 x quad + coin (`Gfx::draw_far`).
    let q = (index >> 2u) * 5u;
    let vi = index & 3u;
    let w0 = far_quads[q];
    let w1 = far_quads[q + 1u];
    let w2 = far_quads[q + 2u];
    let w3 = far_quads[q + 3u];
    let slot = far_quads[q + 4u];
    let a = vec4<u32>(w0 & 255u, (w0 >> 8u) & 255u, (w0 >> 16u) & 255u, w0 >> 24u);
    let y = vec2<i32>(i32(w1 << 16u) >> 16u, i32(w1) >> 16u);
    let ti = vec2<u32>(w2 & 0xffffu, w2 >> 16u);
    let tint = vec4<f32>(vec4<u32>(w3 & 255u, (w3 >> 8u) & 255u, (w3 >> 16u) & 255u, w3 >> 24u)) / 255.0;
    let s = far_slots[slot];
    if (s.w == 0) {
        o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return o;
    }
    let cell = f32(1u << u32(s.z));
    let face = ti.y & 7u;
    let base = vec3<f32>(f32(a.x) * cell, f32(y.x) / 8.0, f32(a.y) * cell);
    let size = vec3<f32>(f32(a.z) * cell, f32(y.y - y.x) / 8.0, f32(a.w) * cell);
    let local = base + far_corner(face, vi) * size;
    let w = local + vec3<f32>(f32(s.x - fu.org.x), 0.0, f32(s.y - fu.org.y));
    o.pos = u.view_proj * vec4<f32>(w, 1.0);
    let fade = u32(s.w - 1);
    o.ids = vec4<u32>(w2, fade, bitcast<u32>(s.x), bitcast<u32>(s.y));
    // Une tuile qui apparait se dessine un cheveu plus pres (profondeur inversee : plus pres, plus grand), la plus
    // recente le plus : elle passe devant celles qu'elle remplace, sans pixel dispute.
    let step = (fade + 128u) % 129u;
    if (fade != 0u && step < 64u) {
        o.pos.z *= 1.0 + 5e-6 * f32(64u - step);
    }
    o.local = vec4<f32>(local, distance(w, u.cam.xyz));
    o.wpos = w;
    // a : la profondeur de l'eau sous une face du dessus, en blocs.
    o.tint = vec4<f32>(tint.rgb * (255.0 / 128.0), tint.a * 255.0);
    return o;
}

// La variante d'un bloc (`mesh::variant`) : sa texture tourne et se retourne selon sa place.
fn far_variant(x: i32, y: i32, z: i32, f: u32) -> u32 {
    var h = (u32(x) * 0x9E3779B1u) ^ (u32(y) * 0x85EBCA77u) ^ (u32(z) * 0xC2B2AE3Du) ^ (f * 0x27D4EB2Fu);
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    return (h ^ (h >> 12u)) & 7u;
}

// La texture d'une face lointaine en ce point : sa tuile repetee bloc par bloc (tournee comme de pres), et, au-dela du
// dernier mipmap, la couleur moyenne de la tuile (pas de fourmillement au loin).
fn far_texel(i: FarV, top: f32) -> vec4<f32> {
    let face = far_info(i) & 7u;
    var uvb: vec2<f32>;
    switch face {
        case 0u: { uvb = vec2<f32>(-i.local.z, -i.local.y); }
        case 1u: { uvb = vec2<f32>(i.local.z, -i.local.y); }
        case 2u: { uvb = vec2<f32>(i.local.x, i.local.z); }
        case 3u: { uvb = vec2<f32>(i.local.x, -i.local.z); }
        case 4u: { uvb = vec2<f32>(i.local.x, -i.local.y); }
        default: { uvb = vec2<f32>(-i.local.x, -i.local.y); }
    }
    var dx = dpdx(uvb) / 32.0;
    var dy = dpdy(uvb) / 32.0;
    var f = fract(uvb);
    if ((far_info(i) & 16u) != 0u) {
        let b = floor(i.local.xyz - far_normal(face) * 0.5);
        let r = far_variant(far_origin(i).x + i32(b.x), i32(b.y), far_origin(i).y + i32(b.z), face);
        for (var k = 0u; k < (r & 3u); k++) {
            f = vec2<f32>(f.y, 1.0 - f.x);
            dx = vec2<f32>(dx.y, -dx.x);
            dy = vec2<f32>(dy.y, -dy.x);
        }
        if ((r & 4u) != 0u) {
            f.x = 1.0 - f.x;
            dx.x = -dx.x;
            dy.x = -dy.x;
        }
    }
    let o = vec2<f32>(f32(far_tile(i) % 32u) / 32.0, f32(far_tile(i) / 32u) / 32.0);
    let inset = 0.5 / atlas_size() * 32.0;
    var t = tex_d(o + clamp(f, vec2<f32>(inset), vec2<f32>(1.0 - inset)) / 32.0, dx, dy);
    let page = floor(o.y);
    let mid = vec2<f32>(o.x + 0.5 / 32.0, o.y - page + 0.5 / 32.0);
    let avg = textureSampleLevel(atlas, samp, mid, i32(page), log2(atlas_size() / 32.0));
    // Le feuillage : ses trous prennent sa couleur sombre (comme les feuilles pleines).
    if (t.a < 0.3) {
        t = vec4<f32>(avg.rgb * 0.45, 1.0);
    }
    let lod = log2(max(max(length(dx), length(dy)) * atlas_size(), 1e-6));
    let k = clamp(lod - top, 0.0, 1.0);
    return vec4<f32>(mix(t.rgb, avg.rgb * select(1.0, 0.8, avg.a < 0.9), k), t.a);
}

// La lumiere d'une face lointaine (comme `shade`, sans ombres de coin) : le ciel `sky` (0 a 1), la lueur `blk`.
fn far_lit(sky: f32, blk: f32) -> vec3<f32> {
    let s = gamma(pow(0.8, 15.0 * (1.0 - sky * u.params.x))) * u.sun.rgb;
    let b = gamma(pow(0.8, 15.0 * (1.0 - blk))) * vec3<f32>(1.0, 0.85, 0.62);
    var lit = max(s, b);
    let peak = max(max(lit.r, lit.g), max(lit.b, 0.001));
    lit = mix(lit, lit * (floor(peak * 6.0 + 0.5) / 6.0 / peak), u.look.x);
    return max(lit, vec3<f32>(u.params.w));
}

// Le terrain lointain s'efface la ou les vrais chunks sont dessines.
fn far_hidden(i: FarV) -> bool {
    let p = i.wpos - far_normal(far_info(i) & 7u) * 0.01;
    let c = vec2<i32>(floor(p.xz / 16.0));
    let d = abs(c - fu.near.xy);
    if (max(d.x, d.y) > fu.near.z) {
        return false;
    }
    // Sous un chunk qui apparait encore, le terrain lointain reste (n° 50).
    return textureLoad(near_grid, c & vec2<i32>(511), 0).r > 0.5 && textureLoad(fades, c & vec2<i32>(511), 0).r > 0.999;
}

// n° 50, comme Horizon : si un pixel d'une tuile qui apparait (ou s'efface) est encore laisse de cote. Chaque colonne
// de sa grille (un chunk ; 2^niveau blocs pour les grosses cases) commence a son tour sur la premiere moitie du fondu
// et se fond sur la seconde, en trame ordonnee 4 x 4 dans le plan de la face, a l'echelle de la puissance de deux de
// bloc la plus proche d'un pixel et demi : la trame reste collee au terrain quand la camera bouge.
fn far_faded(code: u32, local: vec3<f32>, face: u32, dx: vec3<f32>, dy: vec3<f32>) -> bool {
    if (code == 0u) {
        return false;
    }
    let step = (code - 1u) % 129u;
    let out = step >= 64u;
    let progress = f32(select(step, step - 64u, out)) / 64.0;
    let size = exp2(f32(max((code - 1u) / 129u, 4u)));
    let start = fade_start(bitcast<vec2<u32>>(vec2<i32>(floor(local.xz / size))));
    let ramp = clamp((progress - start) * 2.0, 0.0, 1.0);
    let shown = select(ramp, 1.0 - ramp, out);
    var plane = local.xy;
    if (face < 2u) {
        plane = local.yz;
    } else if (face < 4u) {
        plane = local.xz;
    }
    return dither_hidden(shown, plane, max(length(dx), length(dy)));
}

// Le debut du fondu d'une colonne (un chunk), tire de sa place : sur la premiere moitie du fondu.
fn fade_start(cell: vec2<u32>) -> f32 {
    var h = (cell.x * 73856093u) ^ (cell.y * 19349663u);
    h = (h ^ (h >> 13u)) * 0x5bd1e995u;
    return f32((h ^ (h >> 15u)) & 1023u) / 2048.0;
}

// La trame d'un fondu : laisse de cote si la part montree `shown` ne couvre pas ce point du plan de la face (trame
// ordonnee 4 x 4, a l'echelle de la puissance de deux de bloc la plus proche d'un pixel et demi, `pixel` en blocs).
fn dither_hidden(shown: f32, plane: vec2<f32>, pixel: f32) -> bool {
    let unit = exp2(ceil(log2(max(pixel * 1.5, 1.0 / 16.0))));
    let p = bitcast<vec2<u32>>(vec2<i32>(floor(plane / unit))) & vec2<u32>(3u);
    // La matrice de Bayer 4 x 4 par lignes (0 8 2 10, 12 4 14 6, 3 11 1 9, 15 7 13 5), quatre bits chacun.
    let rows = select(0x6e4ca280u, 0x5d7f91b3u, p.y >= 2u);
    let bayer = (rows >> (((p.y & 1u) * 4u + p.x) * 4u)) & 15u;
    return (f32(bayer) + 0.5) / 16.0 >= shown;
}

fn far_fog(i: FarV) -> f32 {
    let f = clamp((i.local.w - u.fog.a) / (u.params.y - u.fog.a), 0.0, 1.0);
    return f * f * (3.0 - 2.0 * f);
}

@fragment
fn fs_far(i: FarV) -> @location(0) vec4<f32> {
    let t = far_texel(i, u.opts.z);
    let ldx = dpdx(i.local.xyz);
    let ldy = dpdy(i.local.xyz);
    if (far_hidden(i) || far_faded(far_fade_code(i), i.local.xyz, far_info(i) & 7u, ldx, ldy)) {
        discard;
    }
    // La bordure d'herbe des flancs (alpha 254) seule prend la teinte du pays.
    var tint = i.tint.rgb;
    if ((far_info(i) & 8u) != 0u && t.a > 0.998) {
        tint = vec3<f32>(1.0);
    }
    let face = far_info(i) & 7u;
    let base = t.rgb * far_shade(face) * tint;
    let sky = f32((far_info(i) >> 8u) & 15u) / 15.0;
    let blk = select(0.0, 1.0, (far_info(i) & 64u) != 0u);
    let c = mix(base * far_lit(sky, blk), u.fog.rgb, far_fog(i));
    return vec4<f32>(c, 0.0);
}

// L'eau lointaine, comme l'eau de pres (`fs_trans`) : sa texture (qui bouge), sa teinte, plus sombre au large, le
// ciel qui s'y reflete vu de biais ; sans fourmillement au loin (la couleur moyenne de sa tuile).
@fragment
fn fs_far_water(i: FarV) -> @location(0) vec4<f32> {
    let t = far_texel(i, min(u.opts.z, 1.0));
    let ldx = dpdx(i.local.xyz);
    let ldy = dpdy(i.local.xyz);
    if (far_hidden(i) || far_faded(far_fade_code(i), i.local.xyz, far_info(i) & 7u, ldx, ldy)) {
        discard;
    }
    let face = far_info(i) & 7u;
    var col = t.rgb * far_shade(face) * i.tint.rgb * far_lit(1.0, 0.0);
    var a = 0.82;
    let fg = far_fog(i);
    // Plus sombre et plus opaque a mesure que le fond s'eloigne, comme l'eau profonde de pres (`fs_trans`).
    var k = 0.6;
    if (face == 2u) {
        k = 1.0 - exp(-i.tint.a * 0.16);
    }
    if (u.fx.w > 1.5) {
        col = mix(col, col * vec3<f32>(0.3, 0.5, 0.62), k * 0.65 * (1.0 - fg));
        a = clamp(mix(0.3, 0.96, k), a * 0.6, 1.0);
    }
    if (face == 2u) {
        let v = normalize(u.cam.xyz - i.wpos);
        var n = vec3<f32>(0.0, 1.0, 0.0);
        if (u.fx.w > 0.5) {
            n = normalize(mix(waves(i.wpos.xz, u.cam.w), n, clamp(i.local.w / 160.0, 0.0, 1.0)));
        }
        let fres = 0.02 + 0.98 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
        let r = reflect(-v, n);
        let sky = mix(u.fog.rgb, u.zenith.rgb, clamp(r.y * 1.6, 0.0, 1.0));
        col = mix(col, sky, fres * 0.8 * (1.0 - fg));
        a = mix(a, 1.0, fres * 0.55);
    }
    return vec4<f32>(mix(col, u.fog.rgb, fg), mix(a, 1.0, fg));
}
