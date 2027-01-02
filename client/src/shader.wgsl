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
    plan_lune: vec4<f32>,  // sur la Terre : vers la lune, dans le repere des etoiles
    eau: vec4<f32>,        // rgb = la couleur d'une eau sans fond ; w = le vent (m/s)
    vent: vec4<f32>,       // xy = vers ou il souffle, dans le monde plat ; z = 1 si la voute du ciel de la Terre se lit ; w = ce qu'il
                           // y a d'eau au-dessus de l'oeil (m ; 0 : il est dehors)
    vers_x: vec4<f32>,     // du monde plat au repere du joueur : les images des trois axes
    vers_y: vec4<f32>,     // w = de combien l'horizon baisse
    vers_z: vec4<f32>,
    gris: vec4<f32>,       // ce que renvoie un ciel couvert ; w = sa part
    boit: vec4<f32>,       // rgb = ce qu'un metre de l'eau ou l'on est retient ; w = la hauteur de l'image (pixels)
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
// Et leur image, que l'eau montre au travers et renvoie ; le ciel entier de la Terre (`fs_voute`), pour ce qui n'est pas a l'ecran.
@group(1) @binding(2) var scene_vue: texture_2d<f32>;
@group(1) @binding(3) var scene_lisse: sampler;
@group(1) @binding(4) var ciel_entier: texture_2d<f32>;
@group(1) @binding(5) var ciel_tourne: sampler;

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
    // light.w tel quel : 1 = surface d'eau, 0.5 = vegetation, (16 + raccords) / 255 = vitre raccordee, de 217 a 229 = petrole.
    @location(2) light: vec4<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) wpos: vec3<f32>,
    // n° 72 : `uv` au centre du pixel (xy), pour la taille du pixel dans la texture (ses derivees) : au centroide,
    // elles sauteraient le long des aretes et la mipmap avec. z : la distance a la camera.
    // w : 1 = lave. (`light.w` ne le dirait pas : d'un bout a l'autre d'une herbe qui balance, il passe par toutes les valeurs.)
    @location(5) uvd: vec4<f32>,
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
    return ((sky * 17u) >> 2u) | (((block * 17u) >> 2u) << 8u) | (tw_code(0x3C230A00u, 0x0000FF55u, shade) << 16u) | (tw_code(0x60401000u, 0x3CFFFA80u, mov) << 24u);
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
    if ((w5 & 0x60000000u) == 0x60000000u) {
        // Un morceau de neige : le dessus d'un bloc, chaque coin a sa hauteur, son gris et son creux.
        let d = tw_corner((w3 >> 31u) | 2u, 1u, c);
        let g0 = vec2<u32>(w0, w0 >> 9u) & vec2<u32>(511u);
        let g = g0 + d * (vec2<u32>(w1 >> 28u, w2 >> 28u) + 1u);
        let y20 = ((w0 >> 18u) & 8191u) * 128u + ((w1 >> (7u * c)) & 127u) * 32u;
        var k = g - (g0 & vec2<u32>(0xFFFFFFF0u));
        let tour = (w4 >> 24u) & 3u;
        if ((tour & 1u) != 0u) { k = vec2<u32>(k.y, 16u - k.x); }
        if (tour >= 2u) { k = vec2<u32>(16u) - k; }
        o.a = (g.x * 128u) | ((y20 >> 4u) << 16u);
        o.b = (g.y * 128u) | (((y20 & 15u) | (((w3 >> 26u) & 31u) << 4u)) << 16u);
        o.uv = (((w3 >> 16u) & 31u) * 2048u + tw_edge(k.x, false)) | ((((w3 >> 21u) & 31u) * 2048u + tw_edge(k.y, false)) << 16u);
        o.color = tw_grey(128u + ((w2 >> (7u * c)) & 127u));
        o.light = ((((w4 >> (6u * c)) & 63u) * 17u) >> 2u) | (((((w5 >> (6u * c)) & 63u) * 17u) >> 2u) << 8u) | ((10u + 5u * ((w3 >> (4u * c)) & 15u)) << 16u);
        o.tint = 0xFF808080u;
        return o;
    }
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
const LAVE: u32 = 60u;      // lave (`liquides::LAVE`)
const STAR: u32 = 42u;      // etoile (tint.rg = son numero, pour le scintillement)
const ORB: u32 = 43u;       // soleil ou lune
const CLOUD: u32 = 44u;     // nuage : pos = son centre sans la derive ; tint = rayon x 8, coin (x, y), a plat
const RAIN: u32 = 45u;      // goutte : pos.xz = sa colonne, pos.y = le sol ; uv = le coin ; tint : voir `precipitation`
const SNOW: u32 = 46u;      // flocon, de meme
const BOUFFEE: u32 = 47u;   // bouffee de fumee ou de vapeur ; tint.r = un hasard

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
        if (u.planete.w > 0.5) {
            p = pos;
        }
        if (u.planete.w > 0.5) {
            // La voute tourne autour de l'axe des poles.
            p = u.plan_x.xyz * p.x + u.plan_y.xyz * p.y + u.plan_z.xyz * p.z;
        }
        if (code == STAR) {
            let i = tint.r * 255.0 + tint.g * 255.0 * 256.0;
            var tw = 0.75 + 0.25 * sin(u.cam.w * 2.0 + i);
            if (u.planete.w > 0.5) {
                // L'air qui tremble les fait scintiller, d'autant plus qu'elles sont basses, et les voile ; une planete, non ; et la
                // lune les cache.
                let bas = clamp(1.0 - normalize(p).y, 0.0, 1.0) * (1.0 - u.planete.z);
                let gigue = sin(u.cam.w * (7.0 + 5.0 * fract(i * 0.37)) + i) * sin(u.cam.w * 3.1 + i * 1.7);
                tw = (1.0 + (0.10 + 0.40 * bas * bas) * gigue * (1.0 - tint.b)) * mix(1.0, 0.25, smoothstep(0.75, 1.0, bas));
                if (dot(normalize(pos), u.plan_lune.xyz) > 0.99999) {
                    tw = 0.0;
                }
            }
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

// Une goutte ou un flocon, a sa vraie taille. Beaucoup de petites gouttes et peu de grosses (Marshall et Palmer, 1948) ; chacune tombe a la
// vitesse ou l'air la retient autant que la pesanteur la tire (Atlas, 1973 : 4 m/s pour un millimetre, 9 pour quatre) ; l'oeil en garde la
// trace, un filet couche par le vent. Au sol, elle eclate ; sur l'eau, elle fait un rond. `tint` : ou elle en est de sa chute, sa grosseur,
// et la force d'averse qu'il lui faut ; `light.z` : elle tombe dans l'eau.
fn precipitation(pos: vec3<f32>, coin: vec2<f32>, light: vec4<f32>, tint: vec4<f32>, pluie: bool) -> VO {
    var o: VO;
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    if (tint.b >= u.sky.w) {
        return o;
    }
    let q = coin * 2.0 - 1.0;
    let t = u.cam.w;
    let gros = tint.g * tint.g;
    let d = select(4.0 + 9.0 * gros, 1.0 + 3.5 * gros, pluie);
    let v = select(0.9 + 0.5 * tint.g, 9.65 - 10.3 * exp(-0.6 * d), pluie);
    // (Sur dix-huit metres, dont neuf au-dessus de l'oeil.)
    let haut = u.cam.y + 9.0;
    let y = haut - fract((haut + tint.r * 18.0 + t * v) / 18.0) * 18.0;
    let vent = u.vent.xy * u.eau.w * 0.7;
    let penche = vent * min(1.0 / v, 1.1 / max(length(vent), 0.01));
    var c = vec3<f32>(pos.x, max(y, pos.y), pos.z);
    c.x -= penche.x * (c.y - u.cam.y);
    c.z -= penche.y * (c.y - u.cam.y);
    let dist = distance(c, u.cam.xyz);
    let pixel = 2.0 * dist / (max(u.boit.w, 1.0) * length(vec3<f32>(u.view_proj[0].y, u.view_proj[1].y, u.view_proj[2].y)));
    var genre = 0.0;
    var a = smoothstep(0.25, 0.8, dist) * (1.0 - smoothstep(7.0, 10.0, distance(c.xz, u.cam.xz)));
    var p: vec3<f32>;
    if (y < pos.y) {
        let depuis = (pos.y - y) / v;
        let eau = light.z > 0.5;
        let duree = select(0.10, 0.55, eau);
        let r = select(0.010 + 0.25 * depuis, 0.02 + 0.30 * depuis, eau) * (0.6 + 0.2 * d);
        if (!pluie || depuis > duree || r < 0.8 * pixel) {
            return o;
        }
        genre = select(1.0, 0.5, eau);
        a *= 1.0 - depuis / duree;
        p = c + vec3<f32>(q.x * r, 0.008, q.y * r);
    } else if (pluie) {
        let chute = vec3<f32>(penche.x * v, -v, penche.y * v);
        let axe = normalize(chute);
        let demi = 0.0005 * d;
        let large = max(demi, 0.6 * pixel);
        p = c + normalize(cross(axe, c - u.cam.xyz)) * (q.x * large) + axe * (q.y * length(chute) * 0.014);
        a *= 0.5 * clamp(demi / large, 0.14, 1.0);
    } else {
        c.x += sin(t * 1.3 + tint.r * 40.0) * 0.3;
        c.z += cos(t * 1.1 + tint.r * 57.0) * 0.3;
        let demi = 0.0005 * d;
        let large = max(demi, 0.7 * pixel);
        p = c + (u.right.xyz * q.x + u.up.xyz * q.y) * large;
        a *= 0.95 * clamp(demi / large, 0.2, 1.0);
    }
    if (u.planete.x > 0.5 && u.planete.w < 0.5) {
        p = courbe(p);
    }
    o.pos = u.view_proj * vec4<f32>(p, 1.0);
    o.uv = coin;
    o.uvd = vec4<f32>(coin, dist, 0.0);
    o.color = vec4<f32>(genre, 0.0, 0.0, a);
    o.light = vec4<f32>(light.xy, 0.0, light.w);
    o.tint = vec4<f32>(1.0);
    o.wpos = p;
    return o;
}
// Un filet de pluie, plus clair en son milieu (une goutte montre tout le ciel, renverse) ; le rond qu'elle fait dans l'eau, dont la pente
// renvoie le ciel d'un cote et le fond de l'autre ; son eclat au sol ; ou un flocon.
fn goutte(i0: VO, neige: bool) -> vec4<f32> {
    var i = i0;
    let q = i.uvd.xy * 2.0 - 1.0;
    let genre = i.color.r;
    var a = i.color.a;
    var clair = 0.8;
    i.color = vec4<f32>(1.0);
    if (neige) {
        a *= smoothstep(1.0, 0.4, length(q));
        clair = 0.97;
    } else if (genre < 0.25) {
        a *= (1.0 - q.y * q.y) * (1.0 - 0.6 * q.x * q.x);
    } else {
        let s = (length(q) - 0.78) / 0.14;
        if (genre < 0.75) {
            let pente = -2.33 * s * exp(-s * s) * dot(normalize(q + 1e-4), normalize(u.cam.xz - i.wpos.xz + 1e-4));
            a *= 0.6 * abs(pente);
            clair = select(0.10, 0.95, pente > 0.0);
        } else {
            a *= 0.5 * exp(-s * s);
        }
    }
    // (Dans l'air, la lumiere du ciel la traverse : sombre sur un nuage clair, claire sur un bois sombre.)
    return vec4<f32>(max(shade(i, vec4<f32>(vec3<f32>(clair), 1.0), 1.0), u.fog.rgb * select(0.0, 0.84, genre < 0.25)), a);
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
        return precipitation(pos, uv, light, tint, code == RAIN);
    } else if (light.w > 0.85) {
        // Une flaque n'ondule pas ; une eau profonde d'un demi-metre, pleinement ; le petrole, comme l'eau qui le porte.
        // Entre les coins d'une case, la houle est droite : ses voisines, decoupees autrement, gardent le meme bord.
        let q = floor(pos.xz + 1e-3);
        let f = clamp(pos.xz - q, vec2<f32>(0.0), vec2<f32>(1.0));
        let dos = mix(mix(houle(q), houle(q + vec2<f32>(1.0, 0.0)), f.x), mix(houle(q + vec2<f32>(0.0, 1.0)), houle(q + 1.0), f.x), f.y);
        let c = light.w * 255.0;
        p.y += dos * clamp(select((c - 218.0) / 11.0, (c - 231.0) / 24.0, c > 230.0), 0.0, 1.0);
    } else if (light.w > 0.3 && light.w < 0.7) {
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
    o.uvd = vec4<f32>(uv, distance(p, u.cam.xyz), f32(code == LAVE));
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
        // Une langue, pas une couronne : vers ses bords la flamme est plus courte et moins chaude, et son pied est rond. (Par
        // colonnes entieres de pixels, qui restent nets.)
        let f = fract(uv * 32.0);
        let m = atlas_size() / 32.0;
        let c = 2.0 * (floor(f.x * m) + 0.5) / m - 1.0;
        let y = f.y - floor(0.95 * abs(c) * sqrt(abs(c)) * m) / m;
        let pied = max(0.0, 1.0 - (1.0 - (floor(f.y * m) + 0.5) / m) * 4.0);
        if (y < 0.0 || c * c + pied * pied > 1.0) {
            return vec4<f32>(0.0);
        }
        return tex_raw(o + vec2<f32>(f.x, y) / 32.0, dx, dy);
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
// L'oeil sous l'eau : combien d'eau jusqu'a un point (`d`, depuis l'oeil), qui peut etre dehors.
fn dans_l_eau(d: vec3<f32>, dist: f32) -> f32 {
    return select(dist, dist * u.vent.w / max(d.y, 1e-4), d.y > u.vent.w);
}
// Ce qui s'en voit encore : le rouge se perd d'abord.
fn vu_dans_l_eau(col: vec3<f32>, eau: f32) -> vec3<f32> {
    return mix(u.fog.rgb, col, exp(-u.boit.rgb * eau / 2.2 * 24.0 / u.params.y));
}
fn fog_of(i: VO) -> f32 {
    let dist = select(i.uvd.z, dans_l_eau(i.wpos - u.cam.xyz, i.uvd.z), u.vent.w > 0.0);
    let f = clamp((dist - u.fog.a) / (u.params.y - u.fog.a), 0.0, 1.0);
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
// Ce qu'il reste d'une ombre sur un bloc de cette couleur. Les blocs clairs vont par etendues (la neige, le sel, le sable, un mur blanc) : la
// lumiere y rebondit de l'un a l'autre, et leurs ombres sont claires.
fn rebond(base: vec3<f32>) -> f32 {
    return 1.0 - 0.42 * dot(base * base, vec3<f32>(0.3333)) * u.light.w;
}

fn shade(i: VO, t: vec4<f32>, sunlit: f32) -> vec3<f32> {
    let base = t.rgb * i.color.rgb * i.tint.rgb;
    if (i.light.z > 0.5) {
        return base;
    }
    // Le ciel eclaire avec sa propre teinte (bleutee la nuit), les torches en orange chaud.
    var sky = gamma(pow(0.8, 15.0 * (1.0 - i.light.x * jour_ici(i.wpos)))) * u.sun.rgb;
    // Sous l'eau, elle en a deja traverse : il n'en reste vite que le bleu.
    if (u.vent.w > 0.0 && u.fx.w > 1.5) {
        sky *= exp(-u.boit.rgb * (0.8 / 2.2 * max(u.vent.w + u.cam.y - i.wpos.y, 0.0)));
    }
    // Les ombres du soleil n'otent que sa part directe : le ciel eclaire encore l'ombre, et ce que renvoient les blocs d'a cote.
    sky *= 1.0 - u.fx.z * 0.5 * (1.0 - sunlit) * rebond(base);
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
        // (Un coin ne cache que du ciel : en plein soleil, il se voit a peine.)
        lit *= 1.0 - u.look.y * 0.5 * occ * mix(1.0, 0.35, sunlit * u.light.w);
    }
    lit = max(lit, vec3<f32>(u.params.w));
    // Sans terrain lointain, le chunk qui apparait sort du brouillard (G21) ; avec, il apparait en trame par-dessus
    // (`chunk_faded`).
    if (u.vent.w > 0.0) {
        return vu_dans_l_eau(base * lit, dans_l_eau(i.wpos - u.cam.xyz, i.uvd.z));
    }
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

// La pente d'un liquide qui coule, lissee d'un sommet a l'autre (voir `liquides::code_pente`).
fn coule_la(c: vec2<f32>) -> vec2<f32> {
    let e = (c * 255.0 - 128.0) / 127.0;
    return sign(e) * e * e * 2.0;
}

// ---- La lave : sa lumiere vient de sa chaleur, et sa croute se dechire ou elle coule.

// Ce que rayonne une matiere chauffee a `k` kelvins (Planck), en parts d'un papier blanc au soleil : du rouge, du vert, pas de bleu.
fn braise(k: f32) -> vec3<f32> {
    return vec3<f32>(exp(15.03 - 22932.0 / k), exp(17.03 - 28586.0 / k), 0.0);
}

fn deux_hasards(c: vec2<f32>) -> vec2<f32> {
    let q = vec2<u32>(vec2<i32>(c));
    var h = q.x * 374761393u + q.y * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return vec2<f32>(f32(h & 65535u), f32(h >> 16u)) / 65535.0;
}

// Les plaques d'une croute : x = ce qui separe du joint le plus proche (en parts de plaque), y = un hasard propre a la plaque.
fn plaques(p: vec2<f32>) -> vec2<f32> {
    let c = floor(p);
    var a = 9.0;
    var b = 9.0;
    var qui = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = c + vec2<f32>(f32(x), f32(y));
            let h = deux_hasards(g);
            let r = g + 0.15 + 0.7 * h - p;
            let d = dot(r, r);
            if (d < a) {
                b = a;
                a = d;
                qui = fract(h.x * 7.13 + h.y * 3.71);
            } else if (d < b) {
                b = d;
            }
        }
    }
    return vec2<f32>(sqrt(b) - sqrt(a), qui);
}

// La chaleur d'une lave en un point (°C), et le hasard de sa plaque. `c` : sa croute, de 0 (vive) a 4 (presque figee). Une lave jeune est
// toute fendillee ; en vieillissant, elle ne garde que ses grands joints.
fn chaleur(p: vec2<f32>, c: f32) -> vec2<f32> {
    var joints = array<vec3<f32>, 5>(vec3<f32>(1150.0, 1020.0, 0.34), vec3<f32>(1130.0, 880.0, 0.20), vec3<f32>(1080.0, 740.0, 0.13), vec3<f32>(980.0, 580.0, 0.09), vec3<f32>(800.0, 360.0, 0.05));
    let k = i32(c);
    let j = mix(joints[k], joints[min(k + 1, 4)], c - f32(k));
    let q = p + 0.10 * sin(p.yx * 5.1 + vec2<f32>(0.0, 1.7));
    let g = plaques(q * 1.5);
    let f = plaques(q * 4.7 + 31.0);
    let loin = min(g.x / j.z, f.x / 0.24 + 0.35 + 0.22 * c);
    return vec2<f32>(mix(j.x, j.y + 130.0 * (fract(g.y + 0.37 * f.y) - 0.5), smoothstep(0.0, 1.0, loin)), fract(g.y + f.y));
}

fn est_lave(i: VO) -> bool {
    return i.uvd.w > 0.999 && !(u.planete.w > 0.5 && u.planete.y > 0.5);
}

fn lave_vue(i0: VO, n: vec3<f32>) -> vec4<f32> {
    var i = i0;
    let incline = i.color.a < 0.998;
    let c = clamp((250.0 - select(i.color.r, i.color.b, incline) * 255.0) / 50.0, 0.0, 3.999);
    // Sur trente-deux points par metre, comme les textures des blocs. Elle descend la pente ; a plat, elle derive a peine.
    var p = i.wpos.xz;
    var v = vec2<f32>(0.0);
    if (abs(n.y) < 0.12) {
        p = vec2<f32>(i.wpos.x + i.wpos.z, i.wpos.y);
        v = vec2<f32>(0.0, -0.5);
    } else if (incline) {
        v = -1.3 * coule_la(i.color.rg);
    }
    p = (floor(p * 32.0) + 0.5) / 32.0;
    v *= 1.0 - 0.22 * c;
    var h = vec2<f32>(0.0);
    let t = u.cam.w;
    if (dot(v, v) > 1e-6) {
        // Deux copies decalees se relaient, pour que le courant n'etire pas les plaques sans fin.
        let a = fract(t / 6.0);
        let b = fract(t / 6.0 + 0.5);
        h = mix(chaleur(p - v * 6.0 * (a - 0.5), c), chaleur(p - v * 6.0 * (b - 0.5) + 17.0, c), abs(2.0 * a - 1.0));
    } else {
        h = chaleur(p - vec2<f32>(0.021, 0.013) * t * clamp(3.0 - c, 0.0, 1.0), c);
    }
    // L'oeil s'ouvre la ou il fait sombre.
    let jour = clamp((jour_ici(i.wpos) - 0.3) / 0.7, 0.0, 1.0) * i.light.x;
    let feu = 1.0 - exp(-braise(h.x + 273.0) * exp2(mix(4.8, 2.3, jour)));
    // La croute, entre les joints : une pierre noire et luisante.
    i.color = vec4<f32>(1.0);
    i.light.y *= 0.3;
    let pierre = shade(i, vec4<f32>(vec3<f32>(0.23, 0.22, 0.23) * (0.75 + 0.5 * h.y), 1.0), sun_shadow(i.wpos, n, true));
    let col = pow(pow(pierre, vec3<f32>(2.2)) + feu * (1.0 - fog_of(i)), vec3<f32>(1.0 / 2.2));
    return vec4<f32>(col, clamp(feu.r * 1.2 - 0.1, 0.0, 1.0));
}

@fragment
fn fs_opaque(i: VO) -> @location(0) vec4<f32> {
    let d = deriv(i);
    if (est_lave(i)) {
        return lave_vue(i, face_normal(i, d));
    }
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
    if (est_lave(i)) {
        return lave_vue(i, face_normal(i, d));
    }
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
    // ω² = g k
    var speed = array<f32, 5>(2.97, 4.08, 5.51, 7.21, 9.24);
    for (var k = 0; k < 5; k++) {
        let c = cos(dot(dirs[k], p) * freq[k] + t * speed[k]) * amp[k] * freq[k];
        dx += dirs[k].x * c;
        dz += dirs[k].y * c;
    }
    return normalize(vec3<f32>(-dx, 1.0, -dz));
}

// Ce que la houle souleve en un point (m) : elle grandit avec le vent, et court comme le veut sa longueur.
fn houle(p: vec2<f32>) -> f32 {
    let t = u.cam.w;
    let h = min(0.25 + u.eau.w * 0.09, 1.0);
    return (sin(t * 3.26 - p.x * 0.9 - p.y * 0.6) * 0.035 + sin(t * 3.57 - p.y * 1.3) * 0.025 - 0.03) * h;
}

// La distance d'une profondeur (inversee : 1 tout pres, 0 au loin).
fn lin_depth(z: f32) -> f32 {
    return NEAR * FAR / (NEAR + z * (FAR - NEAR));
}

// ---- L'eau telle qu'elle est : ce qu'on voit au travers (elle boit le rouge d'abord), ce qui s'y reflete (d'autant plus qu'on la regarde
// de biais), et le soleil qui y scintille. De pres (`eau_vue`), et au large (`fs_mer`).

// Ce qu'un metre d'eau claire retient (un lac propre : on y voit a une dizaine de metres).
const EAU_BOIT: vec3<f32> = vec3<f32>(0.42, 0.11, 0.10);

// Les rides du vent. La variance de leurs pentes croit avec lui (Cox et Munk, 1954), et se partage entre les longueurs d'onde, de
// celles que sa force permet (k > 0,77 g / U², Pierson et Moskowitz) aux plus fines. Chacune court comme le veut la sienne (ω² = g k
// en eau profonde), porte les plus courtes (ses cretes s'aiguisent), et va par groupes. `dx`, `dy` : ce que couvre un pixel, dans les
// deux sens de l'ecran (m) ; `i0`, `i1` : de quelle onde a quelle autre. xy = la pente ici ; z = la variance de celles qu'un pixel ne
// distingue plus ; w = le creux ou la bosse, qui etale ou rassemble la lumiere sur le fond.
fn rides(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, calme: f32, i0: i32, i1: i32) -> vec4<f32> {
    let t = u.cam.w;
    let vent = max(u.eau.w, 1.0);
    // Le vent n'est jamais egal : des risees courent sur l'eau.
    let risee = 0.62 + 0.76 * bruit_plat(p * 0.019 - u.vent.xy * (t * vent * 0.011));
    let groupe = 0.9 * bruit_plat(p * 0.13 - u.vent.xy * (t * 0.17) + 31.0) - 0.45;
    let total = (0.003 + 0.00512 * u.eau.w + 0.02 * u.sky.w) * calme * calme * risee * risee;
    let part = total * 0.585 / log2(53.0 * vent * vent);
    let pente = sqrt(2.0 * part);
    var r = vec4<f32>(0.0, 0.0, total, 0.0);
    // Aucune ne court droit : sans cela, vues de haut, les plus longues feraient un quadrillage.
    var q = p + 8.0 * vec2<f32>(sin(p.y * 0.041 + 1.7 * sin(p.x * 0.017)), sin(p.x * 0.036 + 1.9 * sin(p.y * 0.013)));
    var k = 0.11 * pow(1.5, f32(i0));
    // Leurs axes sont fixes (le vent qui tourne ne fait que changer leur part) : chacun a 111° du precedent.
    let axe = 0.262 + 1.9416 * f32(i0);
    var d = vec2<f32>(cos(axe), sin(axe));
    let serre = min(length(dx), length(dy));
    for (var i = i0; i < i1 && k * serre < 2.4; i++) {
        let face = dot(d, u.vent.xy);
        let pixel = k * (abs(dot(d, dx)) + abs(dot(d, dy)));
        let net = (1.0 - smoothstep(0.6, 2.4, pixel)) * smoothstep(0.35, 1.2, k * vent * vent / 7.55);
        if (net > 0.0) {
            let sens = select(-d, d, face > 0.0);
            let de_face = 0.35 + 1.3 * face * face;
            // Une crete n'est longue que de trois ou quatre ondes : elle se courbe, et le groupe ou elle court a sa propre allure, la
            // moitie de la sienne. Sans cela, deux trains qui se croisent font un quadrillage.
            let court = sqrt(9.81 * k + 7.4e-5 * k * k * k) * t;
            let le_long = k * dot(sens, q) - court;
            let du_groupe = le_long + 0.5 * court;
            let travers = k * (sens.x * q.y - sens.y * q.x);
            let m1 = sin(0.17 * travers + 0.07 * du_groupe + f32(i) * 2.4);
            let m2 = sin(0.11 * du_groupe - 0.083 * travers + f32(i) * 4.1);
            let m3 = sin(0.31 * travers - 0.13 * du_groupe + 1.9 * m2 + f32(i) * 1.3);
            let a = le_long + f32(i) * 1.7 + 1.4 * m1 + 1.5 * m2;
            let g = pente * sqrt(de_face) * net * (1.0 + select(-groupe, groupe, (i & 1) == 0)) * (0.84 + 0.76 * m3);
            let c = cos(a);
            let s = sin(a);
            r += vec4<f32>(sens * c * g, -part * de_face * net * net, -s * g * k);
            q += sens * (s * g * 1.5 / k);
        }
        d = vec2<f32>(-0.36237 * d.x - 0.93203 * d.y, 0.93203 * d.x - 0.36237 * d.y);
        k *= 1.5;
    }
    r.z = max(r.z, total * 0.12);
    return r;
}

// Les moutons : la part de l'eau que le vent couvre d'ecume (Monahan et O'Muircheartaigh, 1980 : 1 % a 10 m/s, un dixieme a 20). De loin,
// un pixel n'en voit que la moyenne.
fn moutons(p: vec2<f32>, pas: f32, calme: f32) -> f32 {
    let part = min(3.84e-6 * pow(max(u.eau.w, 0.01), 3.41), 0.8) * calme * calme;
    if (part < 4e-4) {
        return 0.0;
    }
    let t = u.cam.w;
    // Au-dessus de quel seuil se tient cette part-la d'un bruit en cloche (Abramowitz et Stegun, 26.2.22).
    let l = sqrt(-2.0 * log(min(part, 0.5)));
    let seuil = 0.5 + 0.138 * (l - (2.30753 + 0.27061 * l) / (1.0 + 0.99229 * l + 0.04481 * l * l)) - 0.5 * max(part - 0.5, 0.0);
    let n = 0.55 * bruit_plat(p * 0.21 - u.vent.xy * (t * 0.5)) + 0.3 * bruit_plat(p * 0.63 - u.vent.xy * (t * 0.9) + 17.0) + 0.15 * bruit_plat(p * 2.9 - u.vent.xy * (t * 2.2));
    let bulles = 0.55 + 0.45 * bruit_plat(p * 8.0 + vec2<f32>(t * 0.9, 0.0));
    return mix(smoothstep(seuil - 0.03, seuil + 0.06, n) * bulles, part * 0.75, smoothstep(0.7, 2.5, pas));
}

// La part renvoyee par la surface, selon le cosinus de l'angle ou on la voit.
fn fresnel(c: f32) -> f32 {
    let x = 1.0 - clamp(c, 0.0, 1.0);
    return 0.02 + 0.98 * x * x * x * x * x;
}

fn a_l_ecran(c: vec4<f32>) -> vec2<f32> {
    return vec2<f32>(0.5 + 0.5 * c.x / c.w, 0.5 - 0.5 * c.y / c.w);
}
fn dans_l_ecran(q: vec2<f32>) -> bool {
    return all(q > vec2<f32>(0.0)) && all(q < vec2<f32>(1.0));
}
// A quelle distance (le long du regard central) est ce que l'ecran montre la.
fn loin_en(q: vec2<f32>) -> f32 {
    let taille = vec2<f32>(textureDimensions(scene_depth));
    return lin_depth(textureLoad(scene_depth, vec2<i32>(clamp(q, vec2<f32>(0.0), vec2<f32>(0.9999)) * taille), 0).r);
}

// Le ciel dans une direction (dans le repere du joueur ; `plat` : dans le monde plat), quand elle n'est pas a l'ecran : sa lumiere, et
// (alpha) la part de ce qu'il a de noir. Elles se melangent ; `ciel_vu` en fait une couleur de l'ecran. `etage` : 0 net, 3 fondu.
fn ciel_brut(r: vec3<f32>, plat: bool, etage: f32) -> vec4<f32> {
    if (u.vent.z < 0.5) {
        return vec4<f32>(pow(mix(u.fog.rgb, u.zenith.rgb, clamp(r.y * 1.6, 0.0, 1.0)), GAMMA), 0.0);
    }
    var d = r;
    if (plat) {
        d = normalize(u.vers_x.xyz * r.x + u.vers_y.xyz * r.y + u.vers_z.xyz * r.z);
    }
    // (Comme `vers_voute`.)
    let c = u.vers_y.w;
    let e = asin(clamp(d.y, -1.0, 1.0)) + c;
    let k = sqrt(abs(e) / select(1.5707963 - c, 1.5707963 + c, e > 0.0));
    let q = vec2<f32>(atan2(d.x, d.z) / 6.2831853, clamp(0.5 + 0.5 * sign(e) * k, 0.003, 0.997));
    let l = textureSampleLevel(ciel_entier, ciel_tourne, q, etage);
    return vec4<f32>(1.0 - exp(-max(l.rgb, vec3<f32>(0.0))), 1.0 - l.a);
}
fn ciel_vu(l: vec4<f32>) -> vec3<f32> {
    let clair = pow(l.rgb, 1.0 / GAMMA);
    if (u.vent.z < 0.5) {
        return clair;
    }
    return mix(clair + vec3<f32>(0.010, 0.014, 0.030) * l.a, u.gris.rgb, u.gris.w);
}

// A combien de metres un rayon rencontre quelque chose de ce qui est a l'ecran (x ; 0 : rien), et la distance (y) au-dela de laquelle ce que
// l'ecran montre dans sa direction est bien ce qu'il verrait. `c0` : d'ou il part, `cr` : vers ou, tous deux a l'ecran. `rasant` : le
// cosinus de l'angle ou l'on voit la surface ; de biais, un pixel y couvre des metres, et le fond tout proche ne doit pas l'arreter.
// `foulee` : de combien chaque pas s'allonge.
fn butee(vp: mat4x4<f32>, c0: vec4<f32>, cr: vec4<f32>, dist: f32, rasant: f32, foulee: f32) -> vec2<f32> {
    let pixels = length(vec3<f32>(vp[0].y, vp[1].y, vp[2].y)) * f32(textureDimensions(scene_depth).y) * 0.5;
    // (Deux pixels, vus de biais ; des que le rayon a monte d'un et demi, il ne frole plus rien.)
    let marge = 2.0 / (pixels * max(rasant, 0.004));
    // A quatre cents fois la hauteur de l'oeil, l'eau et l'oeil voient la meme chose dans la meme direction, a trois pixels pres.
    let loin = max(400.0 * dist * rasant, dist);
    var t = max(0.2, dist * 0.012);
    var avant = 0.0;
    var fin = c0.w;
    // (Passe vingt kilometres, le regard et le rayon ne se quittent plus.)
    for (var k = 0; k < 22 && t < 20000.0 + dist; k++) {
        let c = c0 + cr * t;
        if (c.w <= 0.05 || (foulee > 2.0 && fin > loin * 1.3)) {
            break;
        }
        let q = au_bord(a_l_ecran(c));
        if (!dans_l_ecran(q)) {
            break;
        }
        let z = loin_en(q);
        let m = select(marge, 0.01, t * rasant * pixels > 1.5 * c.w);
        if (z < c.w * (1.0 - m) && c.w - z < (t - avant) * 1.5 + 0.3 + c.w * m) {
            // Quelque chose l'arrete entre les deux derniers pas.
            var a = avant;
            var b = t;
            for (var j = 0; j < 5; j++) {
                let g = (a + b) * 0.5;
                let cm = c0 + cr * g;
                if (loin_en(au_bord(a_l_ecran(cm))) < cm.w * (1.0 - select(marge, 0.01, g * rasant * pixels > 1.5 * cm.w))) {
                    b = g;
                } else {
                    a = g;
                }
            }
            return vec2<f32>(b, loin);
        }
        fin = c.w;
        avant = t;
        t *= foulee;
    }
    return vec2<f32>(0.0, min(fin * 1.2, loin));
}
// Un rayon qui sort a peine par le cote de l'image y montre ce qui est au bord : mieux qu'un pan de ciel a la place d'une montagne.
fn au_bord(q: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(select(q.x, clamp(q.x, 0.003, 0.997), abs(q.x - 0.5) < 0.75), q.y);
}

// Ce que l'ecran montre en ce point : rien pres du haut, ou l'image s'arrete.
fn a_cette_place(q: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(pow(textureSampleLevel(scene_vue, scene_lisse, q, 0.0).rgb, GAMMA), smoothstep(0.0, 0.05, min(q.y, 1.0 - q.y)));
}
// Ce que l'ecran montre au bout d'un rayon : la ou `butee` l'arrete, ou elle a arrete son voisin ; sinon a l'infini. Alpha : 0 quand il n'y
// a rien. `net` : meme un nuage, ou un astre (un reflet brouille n'en a que faire : `ciel_brut` les a deja, fondus).
fn montre(c0: vec4<f32>, cr: vec4<f32>, ou_: vec2<f32>, net: bool) -> vec4<f32> {
    if (ou_.x > 0.0) {
        var c = c0 + cr * ou_.x;
        var q = au_bord(a_l_ecran(c));
        if (c.w > 1e-3 && dans_l_ecran(q)) {
            if (net) {
                return a_cette_place(q);
            }
            // Il passe par-dessus ce qui a arrete son voisin, et va jusqu'a ce qu'on voit derriere.
            var z = loin_en(q);
            if (z > c.w * 1.5) {
                c = c0 + cr * (ou_.x * z / c.w);
                let q1 = au_bord(a_l_ecran(c));
                if (dans_l_ecran(q1)) {
                    q = q1;
                    z = loin_en(q1);
                }
            }
            if (z > c.w * 0.5 && z < FAR * 0.9) {
                return a_cette_place(q);
            }
        } else if (net) {
            return vec4<f32>(0.0);
        }
    }
    if (cr.w < 1e-3) {
        return vec4<f32>(0.0);
    }
    let q = au_bord(a_l_ecran(cr));
    if (!dans_l_ecran(q)) {
        return vec4<f32>(0.0);
    }
    // (Plus pres que l'eau elle-meme, c'est une branche ou un pont au-dessus d'elle.)
    let z = loin_en(q);
    if (z < select(c0.w, ou_.y, net) || (!net && z > FAR * 0.9)) {
        return vec4<f32>(0.0);
    }
    return a_cette_place(q);
}
// Les deux a la fois, pour un rayon seul.
fn rencontre(vp: mat4x4<f32>, p: vec3<f32>, r: vec3<f32>, dist: f32, rasant: f32) -> vec4<f32> {
    let c0 = vp * vec4<f32>(p, 1.0);
    let cr = vp * vec4<f32>(r, 0.0);
    let m = montre(c0, cr, butee(vp, c0, cr, dist, rasant, 1.55), true);
    return vec4<f32>(pow(m.rgb, 1.0 / GAMMA), m.a);
}
// Ou un petit miroir `w` de l'eau renvoie le regard : s'il repart vers le bas, il rencontre une autre ride, qui le releve.
fn renvoie(v: vec3<f32>, haut: vec3<f32>, w: vec3<f32>) -> vec3<f32> {
    let r = reflect(-v, w);
    return normalize(r + haut * max(0.015 - dot(r, haut), 0.0) * 2.0);
}

const GAMMA: vec3<f32> = vec3<f32>(2.2);

// Ce que renvoie l'eau vue d'en haut : `dessous` (une vraie lumiere) vient de sous la surface. `haut` : la surface au repos, `w0` : avec ses
// rides, `flou` : la variance de celles qu'on ne distingue pas ; `l` : vers le soleil, `eclat` : ses rayons droits.
fn surface_de_l_eau(vp: mat4x4<f32>, p: vec3<f32>, v: vec3<f32>, dist: f32, haut: vec3<f32>, w0: vec3<f32>, flou: f32, dessous: vec3<f32>, l: vec3<f32>, eclat: vec3<f32>, plat: bool, ouvert: f32) -> vec3<f32> {
    let cv = dot(v, haut);
    let vers = (v - haut * cv) / max(sqrt(max(1.0 - cv * cv, 0.0)), 1e-3);
    // Une ride qui tourne le dos est cachee par celle de devant.
    let w1 = normalize(w0 + v * max(0.04 - dot(w0, v), 0.0) * 1.2);
    // Au loin, un pixel porte mille petites pentes : autant de miroirs, chacun tourne vers un autre coin du ciel. De biais, on voit
    // surtout ceux qui font face : ils renvoient un ciel plus haut, et les reflets s'etirent debout.
    let ecart = sqrt(flou * 0.5);
    let n = select(min(i32(ecart * 80.0) + 2, 8), 1, ecart < 0.01);
    let c0 = vp * vec4<f32>(p, 1.0);
    let pixel = floor(a_l_ecran(c0) * vec2<f32>(textureDimensions(scene_depth)));
    let grain = fract(52.9829189 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715))));
    // (Des miroirs bien ecartes voient chacun tout un pan de ciel.)
    let etage = select(0.0, 3.0, n > 1 && 7.2 * ecart > f32(n) * (0.03 + 0.05 * grain));
    // Ce que l'ecran a deja (une rive, une montagne) : deux rayons disent a quelle distance, et chaque miroir y regarde a sa place.
    var butees = array<vec2<f32>, 2>(vec2<f32>(0.0), vec2<f32>(0.0));
    let paire = ecart > 0.03;
    for (var k = 0; k < select(1, 2, paire); k++) {
        let e = select(0.0, f32(k) * 1.8 - 0.9, paire);
        let r = renvoie(v, haut, normalize(w1 + vers * (e * ecart)));
        butees[k] = butee(vp, c0, vp * vec4<f32>(r, 0.0), dist, cv, select(2.3, 1.55, n == 1));
    }
    if (!paire) {
        butees[1] = butees[0];
    }
    var ciel = vec4<f32>(0.0);
    var du_ciel = 0.0;
    var renvoi = vec3<f32>(0.0);
    var rendu = 0.0;
    var tout = 0.0;
    for (var j = 0; j < n; j++) {
        let e = select(3.6 * (f32(j) + grain) / f32(n) - 1.8, 0.0, n == 1);
        let w = normalize(w1 + vers * (e * ecart));
        let c = dot(w, v);
        if (c < 0.01 && n > 1) {
            continue;
        }
        let f = fresnel(max(c, 0.0));
        let r = renvoie(v, haut, w);
        var la = butees[select(0, 1, e > 0.0)];
        if (la.x <= 0.0) {
            la = butees[select(1, 0, e > 0.0)];
        }
        let rive = montre(c0, vp * vec4<f32>(r, 0.0), la, n == 1);
        let g = exp(-0.5 * e * e) * max(c, 0.01);
        let part = g * f * (1.0 - rive.a);
        if (part > 0.0) {
            ciel += part * ciel_brut(r, plat, etage);
            du_ciel += part;
        }
        renvoi += g * f * rive.a * rive.rgb;
        rendu += g * f;
        tout += g;
    }
    if (du_ciel > 0.0) {
        renvoi += du_ciel * mix(dessous * 0.2176, pow(ciel_vu(ciel / du_ciel), GAMMA), ouvert);
    }
    tout = max(tout, 1e-5);
    // Le soleil, renvoye par toutes les petites rides bien tournees.
    let h = normalize(v + l);
    let ch = max(dot(h, w0), 0.05);
    let var_ = max(flou, 6e-4);
    let c2 = ch * ch;
    let brille = exp(-(1.0 - c2) / (c2 * var_)) / (var_ * c2 * c2) * fresnel(dot(h, v)) / (4.0 * max(cv, 0.08));
    return pow(dessous * (1.0 - rendu / tout) + renvoi / tout + eclat * min(brille, 40.0) * f32(dot(l, haut) > 0.0), 1.0 / GAMMA);
}

// Ce que porte une eau, d'apres sa couleur : 0 pour un lac clair, davantage pour un marais (elle boit surtout le bleu, et l'on n'y voit pas
// loin), moins pour la mer, plus pure (les types d'eau de Jerlov).
fn charge_de_l_eau(t: vec3<f32>) -> f32 {
    let x = t.r / max(t.b, 0.05) - 1.0;
    return clamp(x * select(0.36, 0.5, x > 0.0), -0.21, 6.0);
}

// L'eau des blocs. `dx`, `dy` : ce que couvre un pixel, sur la surface.
fn eau_vue(i0: VO, n: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>, sunlit: f32) -> vec3<f32> {
    let pas = sqrt(length(dx) * length(dy)) * 1.2;
    var i = i0;
    var coule = vec2<f32>(0.0);
    // Une chute s'y abat : elle y fait bouillonner l'air qu'elle entraine.
    var remous = 0.0;
    if (i.color.b < 0.5) {
        coule = coule_la(i.color.rg);
        remous = i.color.b * 2.125;
    }
    i.color = vec4<f32>(1.0);
    let v = normalize(u.cam.xyz - i.wpos);
    let dist = i.uvd.z;
    let calme = clamp((i.light.w * 255.0 - 231.0) / 24.0, 0.0, 1.0);
    let r = rides(i.wpos.xz, dx, dy, calme, 0, 16);
    var haut = n;
    var w0 = n;
    if (abs(n.y) > 0.35) {
        haut = normalize(vec3<f32>(-coule.x, 1.0, -coule.y));
        w0 = normalize(vec3<f32>(-coule.x - r.x, 1.0, -coule.y - r.y));
    }
    let corps = shade(i, vec4<f32>(u.eau.rgb, 1.0), 1.0);
    let ouvert = smoothstep(0.45, 1.0, i.light.x);
    var blanche = i;
    blanche.tint = vec4<f32>(1.0);
    let jour = shade(blanche, vec4<f32>(1.0), sunlit);
    let zs = (u.view_proj * vec4<f32>(i.wpos, 1.0)).w;
    if (dot(v, haut) < 0.0) {
        // Vue du dessous : le ciel entier tient dans une fenetre ronde (Snell), et au-dela la surface est un miroir.
        let k = dot(v, w0);
        let t = refract(-v, -w0, 1.333);
        var f = 1.0;
        var dehors = vec3<f32>(0.0);
        if (dot(t, t) > 0.5) {
            f = fresnel(sqrt(max(1.0 - 1.777 * (1.0 - k * k), 0.0)));
            let la = rencontre(u.view_proj, i.wpos, t, dist, abs(k));
            dehors = mix(ciel_vu(ciel_brut(t, true, 0.0)), la.rgb, la.a);
        }
        // (Ce qui est dehors porte deja le voile de l'eau.)
        let la = rencontre(u.view_proj, i.wpos, reflect(-v, -w0), dist, abs(k));
        let fond = vu_dans_l_eau(mix(u.fog.rgb, la.rgb, la.a), dist);
        return mix(dehors, fond, f);
    }
    // Au travers : le fond, que chaque ride deplace.
    var sous = pow(corps, GAMMA);
    let q0 = a_l_ecran(u.view_proj * vec4<f32>(i.wpos, 1.0));
    var q = q0;
    var s = max(loin_en(q0) / zs - 1.0, 0.0) * dist;
    let casse = refract(-v, w0, 0.75) - refract(-v, haut, 0.75);
    let b = i.wpos + (casse - v) * min(s, 6.0);
    let q1 = a_l_ecran(u.view_proj * vec4<f32>(b, 1.0));
    if (dans_l_ecran(q1)) {
        let z1 = loin_en(q1);
        if (z1 > zs) {
            q = q1;
            s = (z1 / zs - 1.0) * dist;
        }
    }
    let boit = EAU_BOIT + vec3<f32>(0.06, 0.14, 0.34) * charge_de_l_eau(i.tint.rgb);
    // (La lumiere qui arrive au fond a deja traverse l'eau, tout droit ou presque.)
    let passe = exp(-boit * (s + 0.8 * s * max(dot(v, haut), 0.05)));
    if (passe.g > 0.01) {
        var fond = pow(textureSampleLevel(scene_vue, scene_lisse, q, 0.0).rgb, GAMMA);
        // Mouille, un fond est plus sombre : la surface lui renvoie la moitie de sa lumiere, qu'il reboit.
        fond *= mix(vec3<f32>(1.0), 0.5 / (1.0 - 0.47 * min(fond, vec3<f32>(1.0))), smoothstep(0.0, 0.01, s));
        // Les rides rassemblent le soleil en un filet de lumiere sur le fond.
        let h = s * max(dot(v, haut), 0.05);
        if (h > 0.05 && h < 14.0 && u.light.w * sunlit * ouvert > 0.02) {
            let ls = refract(-u.light.xyz, haut, 0.75);
            let o = i.wpos.xz - v.xz * s - ls.xz * (h / max(-ls.y, 0.3));
            let fin = max(pas, 0.02 * h);
            let bosse = rides(o, vec2<f32>(fin, 0.0), vec2<f32>(0.0, fin), calme, 4, 13).w;
            let foyer = clamp(1.0 / max(abs(1.0 + 0.25 * h * bosse), 0.28), 0.5, 3.2);
            fond *= mix(1.0, foyer, 0.75 * u.light.w * sunlit * ouvert * exp(-0.12 * h));
        }
        sous = mix(sous, fond, passe);
    }
    let eclat = pow(u.sun.rgb, GAMMA) * u.light.w * ouvert * sunlit;
    var col = surface_de_l_eau(u.view_proj, i.wpos, v, dist, haut, w0, r.z, sous, u.light.xyz, eclat, true, ouvert);
    // L'eau vive entraine de l'air, et blanchit.
    let vive = eau_vive(i.wpos.xz, coule, pas);
    let bulles = mix(0.5 * bruit_plat(i.wpos.xz * 4.0 + vec2<f32>(u.cam.w * 1.1, 0.0)) + 0.5 * bruit_plat(i.wpos.xz * 9.0 - vec2<f32>(0.0, u.cam.w * 1.7)), 0.5, smoothstep(0.1, 0.35, pas));
    let ecume = max(max(vive, smoothstep(0.0, 0.25, remous * 1.25 - bulles) * 0.9), moutons(i.wpos.xz, pas, calme) * 0.85 * ouvert);
    col = mix(col, vec3<f32>(0.90, 0.94, 0.97) * jour, ecume);
    return mix(col, u.fog.rgb, fog_of(i));
}

// La part d'ecume d'une eau qui devale : des veines d'air couchees dans le sens ou elle coule, d'autant plus serrees que la pente est
// forte. `pente` : vers le haut.
fn eau_vive(p: vec2<f32>, pente: vec2<f32>, pas: f32) -> f32 {
    let raide = length(pente);
    if (raide < 0.1) {
        return 0.0;
    }
    let aval = -pente / raide;
    let part = smoothstep(0.1, 1.3, raide);
    // Deux dessins emportes par le courant se relaient : aucun ne s'etire.
    let vite = 1.5 + 2.0 * min(raide, 1.5);
    var s = 0.0;
    for (var j = 0; j < 2; j++) {
        let f = fract(u.cam.w * 0.7 + f32(j) * 0.5);
        let o = p - aval * ((f - 0.5) * vite / 0.7) + f32(j) * 13.7;
        var m = 0.0;
        for (var k = -3; k <= 3; k++) {
            let q = o + aval * (f32(k) * 0.1);
            m += 0.6 * bruit_plat(q * 7.5) + 0.4 * bruit_plat(q * 18.0);
        }
        s += m / 7.0 * (1.0 - abs(2.0 * f - 1.0));
    }
    let seuil = 0.66 - 0.28 * part;
    let veine = smoothstep(seuil - 0.1, seuil + 0.16, s);
    return mix(veine, part * 0.6, smoothstep(0.12, 0.5, pas)) * (0.45 + 0.4 * part);
}

fn bruit_plat(p: vec2<f32>) -> f32 {
    let c = floor(p);
    let f = p - c;
    let s = f * f * (3.0 - 2.0 * f);
    return mix(mix(deux_hasards(c).x, deux_hasards(c + vec2<f32>(1.0, 0.0)).x, s.x), mix(deux_hasards(c + vec2<f32>(0.0, 1.0)).x, deux_hasards(c + 1.0).x, s.x), s.y);
}

// Une bouffee de fumee ou de vapeur : ronde, moutonnee, plus claire du cote du ciel, et qui s'efface contre ce qu'elle touche.
fn bouffee(i0: VO) -> vec4<f32> {
    var i = i0;
    let q = i.uvd.xy * 2.0 - 1.0;
    let g = i.tint.r * 128.0;
    i.tint = vec4<f32>(1.0);
    let m = q * 1.7 + vec2<f32>(g * 1.37, g * 0.71 + u.cam.w * 0.25);
    let n = bruit_plat(m) * 0.6 + bruit_plat(m * 2.3 + 9.0) * 0.4;
    let d = length(q) + (n - 0.5) * 0.75;
    var a = i.color.a * smoothstep(1.0, 0.1, d) * smoothstep(1.0, 0.8, length(q));
    if (u.fx.w > 1.5) {
        a *= clamp((lin_depth(textureLoad(scene_depth, vec2<i32>(i.pos.xy), 0).r) - lin_depth(i.pos.z)) * 4.0, 0.0, 1.0);
    }
    return vec4<f32>(shade(i, vec4<f32>(vec3<f32>(0.86 - 0.14 * q.y + 0.2 * (n - 0.5)), 1.0), 1.0), a);
}

// L'eau qui tombe : un jet clair a la levre, a la fois loupe et miroir ; puis l'air qu'elle entraine la blanchit et la dechire en brins.
// `color.r` : cet air ; `color.g` : depuis combien de temps elle tombe (sur quatre secondes) : ses brins la suivent, et s'etirent a mesure
// qu'elle accelere.
fn eau_qui_tombe(i0: VO, n0: vec3<f32>, sunlit: f32, pas: f32) -> vec4<f32> {
    var i = i0;
    let air = i.color.r;
    let nourri = i.color.b * i.color.b;
    let y = u.cam.w - i.color.g * 4.0;
    i.color = vec4<f32>(1.0);
    // (Quel que soit son cote, un jet montre des brins debout, de la meme largeur.)
    let long = normalize(vec2<f32>(1e-4 - n0.z, n0.x));
    let x = i.wpos.x * 0.94 + i.wpos.z * select(0.77, -0.77, abs(long.x * 0.94 + long.y * 0.77) < 0.5);
    // De loin, les brins les plus fins se fondent ; restent les paquets d'eau, qui tombent d'un seul tenant.
    let net = 1.0 - smoothstep(vec3<f32>(0.35), vec3<f32>(1.1), pas * vec3<f32>(6.0, 17.0, 41.0));
    let a = mix(0.5, bruit_plat(vec2<f32>(x * 6.0, y * 2.2)), net.x);
    let b = mix(0.5, bruit_plat(vec2<f32>(x * 17.0 + 40.0, y * 5.0)), net.y);
    let c = mix(0.5, bruit_plat(vec2<f32>(x * 41.0 + 80.0, y * 11.0)), net.z);
    let paquets = 0.6 * bruit_plat(vec2<f32>(x * 1.9 + 20.0, y * 1.1)) + 0.4 * bruit_plat(vec2<f32>(x * 0.6 + 60.0, y * 0.5));
    let brins = 0.45 * a + 0.35 * b + 0.2 * c;
    let blanc = smoothstep(0.74 - 0.58 * air, 0.96 - 0.44 * air, brins + 0.15 * air * nourri);
    let v = normalize(u.cam.xyz - i.wpos);
    // Il s'effiloche par les bords d'abord.
    let flanc = 1.0 - abs(dot(n0.xz, v.xz)) / max(length(v.xz), 0.2);
    let plein = smoothstep(0.40 * air - 0.14, 0.40 * air + 0.05, brins - 0.22 * air * flanc + 0.25 * nourri);
    let n = n0 * select(-1.0, 1.0, dot(n0, v) > 0.0);
    let bord = normalize(vec3<f32>(1e-4 - n.z, 0.0, n.x));
    let w = normalize(n + bord * ((a - 0.5) * 1.1 + (b - 0.5) * 0.9) + vec3<f32>(0.0, (c - 0.5) * 0.4, 0.0));
    let ouvert = smoothstep(0.45, 1.0, i.light.x);
    // A l'ombre, c'est le ciel qui l'eclaire. (L'ecume est blanche, quelle que soit la teinte de l'eau.)
    i.tint = vec4<f32>(1.0);
    let jour = shade(i, vec4<f32>(1.0), max(sunlit, 0.4)) * mix(vec3<f32>(0.88, 0.97, 1.12), vec3<f32>(1.0), sunlit);
    let ecume = min(vec3<f32>(0.93, 0.96, 0.98) * jour * (0.72 + 0.42 * smoothstep(0.25, 0.75, 0.6 * b + 0.4 * c) + 0.55 * (paquets - 0.5) * nourri), vec3<f32>(1.0));
    if (u.fx.w < 1.5) {
        let clair = mix(u.fog.rgb, u.zenith.rgb, 0.4) * max(ouvert, 0.1);
        return vec4<f32>(mix(mix(clair, ecume, blanc), u.fog.rgb, fog_of(i)), mix(0.35, 0.93, blanc) * plein);
    }
    // Ce qui est derriere, que le jet tord.
    let dist = i.uvd.z;
    let zs = (u.view_proj * vec4<f32>(i.wpos, 1.0)).w;
    var q = a_l_ecran(u.view_proj * vec4<f32>(i.wpos, 1.0));
    let loin = clamp(loin_en(q) / zs - 1.0, 0.0, 0.5) * dist;
    let q1 = a_l_ecran(u.view_proj * vec4<f32>(i.wpos + (refract(-v, w, 0.75) * 1.0) * min(loin, 3.0), 1.0));
    if (dans_l_ecran(q1) && loin_en(q1) > zs) {
        q = q1;
    }
    let fond = pow(textureSampleLevel(scene_vue, scene_lisse, q, 0.0).rgb, GAMMA) * exp(-EAU_BOIT * 0.4);
    let eclat = pow(u.sun.rgb, GAMMA) * u.light.w * ouvert * sunlit;
    let clair = surface_de_l_eau(u.view_proj, i.wpos, v, dist, n, w, 0.02, fond, u.light.xyz, eclat, true, ouvert);
    return vec4<f32>(mix(mix(clair, ecume, blanc * 0.95), u.fog.rgb, fog_of(i)), plein);
}

// ---- Le petrole : un miroir noir. Un quart de millimetre arrete toute la lumiere. Vers ses bords il n'en reste que des microns : bruns,
// puis irises, puis gris (l'echelle de Bonn, qui sert a jauger les marees noires vues d'avion) ; ce que renvoient ses deux faces s'ajoute ou
// s'annule, selon la couleur.
fn petrole_vue(i0: VO, n: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>, sunlit: f32) -> vec4<f32> {
    var i = i0;
    let incline = i.color.a < 0.998;
    // (Le monde ne compte pas sous le centimetre : le dernier tient lieu de tout ce qui est plus fin.)
    let mince = clamp(select(i.color.r, i.color.b, incline) / 0.12, 0.0, 1.0);
    var coule = vec2<f32>(0.0);
    if (incline) {
        coule = coule_la(i.color.rg);
    }
    i.color = vec4<f32>(1.0);
    i.tint = vec4<f32>(1.0);
    let porte = i.light.w * 255.0 - 217.0;
    let v = normalize(u.cam.xyz - i.wpos);
    let dist = i.uvd.z;
    var haut = n;
    var w0 = n;
    var flou = 6e-4;
    // (Une couche mince sur le flanc d'une marche brille comme lui.)
    if (abs(n.y) > select(0.7, 0.35, incline)) {
        haut = normalize(vec3<f32>(-coule.x, 1.0, -coule.y));
        // Il eteint les rides courtes : la pente moyenne d'une eau huilee est moitie de celle d'une eau propre (Cox et Munk, 1954).
        let r = rides(i.wpos.xz, dx, dy, clamp((porte - 1.0) / 11.0, 0.0, 1.0), 0, 11);
        w0 = normalize(vec3<f32>(-coule.x - r.x, 1.0, -coule.y - r.y));
        flou = max(r.z * 0.35, 6e-4);
    }
    if (dot(v, haut) < 0.0) {
        // Vu d'en dessous, il bouche le jour.
        return vec4<f32>(select(vec3<f32>(0.0), vu_dans_l_eau(vec3<f32>(0.0), dist), u.vent.w > 0.0), smoothstep(0.1, 0.6, mince));
    }
    let ouvert = smoothstep(0.45, 1.0, i.light.x);
    let corps = pow(shade(i, vec4<f32>(mix(vec3<f32>(0.24, 0.15, 0.08), vec3<f32>(0.10, 0.085, 0.07), smoothstep(0.65, 1.0, mince)), 1.0), sunlit), GAMMA);
    // (Plus refringent que l'eau : de face, il renvoie 3,6 % du jour, elle deux.)
    let r = renvoie(v, haut, w0);
    let jour = pow(mix(u.fog.rgb, u.zenith.rgb, clamp(r.y * 1.6, 0.0, 1.0)), GAMMA) * max(ouvert, 0.03);
    var col = vec3<f32>(0.0);
    if (u.fx.w > 1.5) {
        let eclat = pow(u.sun.rgb, GAMMA) * u.light.w * ouvert * sunlit;
        col = surface_de_l_eau(u.view_proj, i.wpos, v, dist, haut, w0, flou, corps + 0.016 * jour, u.light.xyz, eclat, true, ouvert);
    } else {
        let f = 0.036 + 0.964 * pow(1.0 - clamp(dot(v, w0), 0.0, 1.0), 5.0);
        col = pow(mix(corps, jour, f), 1.0 / GAMMA);
    }
    var a = smoothstep(0.0, 0.6, mince);
    if (porte > 0.5) {
        // Son epaisseur, en microns, de 0,04 a 200 ; le chemin de plus que fait la lumiere renvoyee par le fond du film.
        let e = 0.04 * pow(5000.0, mince);
        let c = clamp(dot(v, w0), 0.0, 1.0);
        let s = sin(6.2832 * 1.47 * e * sqrt(1.0 - (1.0 - c * c) / 2.16) / vec3<f32>(0.61, 0.54, 0.46));
        let pas = sqrt(length(dx) * length(dy));
        let irise = mix(vec3<f32>(0.5), s * s, exp(-e / 1.5) * (1.0 - smoothstep(0.03, 0.15, pas)));
        let film = smoothstep(0.02, 0.2, mince) * (1.0 - smoothstep(0.55, 0.8, mince));
        col = pow(pow(col, GAMMA) + irise * 0.06 * jour * film, 1.0 / GAMMA);
        a = 0.35 * smoothstep(0.0, 0.15, mince) + 0.65 * smoothstep(0.5, 0.85, mince);
    }
    return vec4<f32>(mix(col, u.fog.rgb, fog_of(i)), a);
}

@fragment
fn fs_trans(i0: VO) -> @location(0) vec4<f32> {
    let quoi = anim_code(i0.light);
    if (quoi == BOUFFEE) {
        return bouffee(i0);
    }
    if (quoi == RAIN || quoi == SNOW) {
        return goutte(i0, quoi == SNOW);
    }
    var i = i0;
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
    if (i.light.w > 0.7 && i.light.w < 0.85 && !unlit) {
        return eau_qui_tombe(i, n, sunlit, max(length(wdx.xz), length(wdy.xz)));
    }
    if (i.light.w > 0.85 && i.light.w < 0.9 && !unlit) {
        return petrole_vue(i, n, wdx.xz, wdy.xz, sunlit);
    }
    if (i.light.w > 0.9 && !unlit) {
        if (u.fx.w > 1.5) {
            return vec4<f32>(eau_vue(i, n, wdx.xz, wdy.xz, sunlit), 1.0);
        }
        // (Sa couleur porte sa pente.)
        i.color = vec4<f32>(vec3<f32>(max(i.color.b, step(i.color.b, 0.5))), i.color.a);
    }
    var col = shade(i, t, sunlit);
    // L'eau sans sa vraie optique (Parametres > Textures, et les petites cartes) : des vagues qui bougent, le ciel qui s'y reflete
    // (plus fort vu de biais), l'eclat du soleil.
    if (u.fx.w > 0.5 && i.light.w > 0.9 && n.y > 0.5 && !unlit) {
        let v = normalize(u.cam.xyz - i.wpos);
        // Les rides d'une flaque sont faibles ; une surface en pente penche les siennes.
        let calme = clamp((i.light.w * 255.0 - 231.0) / 24.0, 0.12, 1.0);
        let w0 = waves(i.wpos.xz, u.cam.w);
        let w = normalize(vec3<f32>(w0.x * calme + n.x, w0.y * n.y, w0.z * calme + n.z));
        let fres = 0.02 + 0.98 * pow(1.0 - max(dot(w, v), 0.0), 5.0);
        let r = reflect(-v, w);
        let sky = mix(u.fog.rgb, u.zenith.rgb, clamp(r.y * 1.6, 0.0, 1.0));
        let open = smoothstep(0.45, 1.0, i.light.x);
        let fg = fog_of(i);
        col = mix(col, sky, fres * 0.8 * open * (1.0 - fg));
        let glint = pow(max(dot(reflect(-u.light.xyz, w), v), 0.0), 280.0) * 3.5 * u.light.w * open * sunlit;
        col += glint * u.sun.rgb * (1.0 - fg);
        a = mix(a, 1.0, fres * 0.55);
        // L'eau vive, en pente, blanchit.
        let vive = smoothstep(0.03, 0.3, 1.0 - n.y) * (0.6 + 0.4 * sin(u.cam.w * 6.0 + i.wpos.x * 9.0 + i.wpos.z * 7.0)) * calme;
        col = mix(col, vec3<f32>(0.9, 0.94, 0.97) * max(jour_ici(i.wpos), 0.25) * max(i.light.x, i.light.y), vive * 0.5 * (1.0 - fg));
        a = max(a, vive * 0.75);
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
