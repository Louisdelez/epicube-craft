struct U {
    view_proj: mat4x4<f32>,
    cam: vec4<f32>,    // xyz = camera, w = secondes ecoulees
    fog: vec4<f32>,    // rgb = couleur du brouillard, a = debut
    params: vec4<f32>, // x = lumiere du jour, y = fin du brouillard, z = luminosite reglee, w = lumiere minimale
    sun: vec4<f32>,    // rgb = teinte de la lumiere du ciel
    opts: vec4<f32>,   // G21 : x = filtrage (0, 1 RGSS, 2 anisotrope), y = prises, z = dernier mipmap, w = feuilles decoupees
    look: vec4<f32>,   // Textures : x = aplats de lumiere (0 doux, 1 paliers nets), y = ombres des coins, z = relief des blocs
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d_array<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var samp_ui: sampler;
// G21 : le fondu de chaque chunk (128 × 128, replie), de 0 (il apparait) a 1.
@group(0) @binding(4) var fades: texture_2d<f32>;

// La taille d'une couche de l'atlas : 2048, ou 4096 pour les textures en 128.
fn atlas_size() -> f32 {
    return f32(textureDimensions(atlas).x);
}

struct VO {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) light: vec3<f32>,
    @location(3) dist: f32,
    @location(4) tint: vec4<f32>,
    @location(5) wpos: vec3<f32>,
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
    var p = pos;
    let t = u.cam.w;
    if (light.w > 0.9) {
        p.y += sin(t * 1.7 + pos.x * 0.9 + pos.z * 0.6) * 0.035 + sin(t * 1.1 + pos.z * 1.3) * 0.025 - 0.03;
    } else if (light.w > 0.3) {
        p.x += sin(t * 1.6 + pos.x * 1.3 + pos.z * 1.7 + pos.y) * 0.05;
        p.z += sin(t * 1.3 + pos.x * 1.1 - pos.z * 1.5) * 0.05;
    }
    var o: VO;
    o.pos = u.view_proj * vec4<f32>(p, 1.0);
    o.uv = uv;
    o.color = color;
    o.light = light.xyz;
    o.dist = distance(p, u.cam.xyz);
    // La teinte du pays : 128/255 laisse la couleur telle quelle.
    o.tint = vec4<f32>(tint.rgb * (255.0 / 128.0), tint.a);
    o.wpos = p;
    return o;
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
    let page = floor(uv.y);
    let p = vec2<f32>(uv.x, uv.y - page);
    let dx = dpdx(uv);
    let dy = dpdy(uv);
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
    if (i.light.z > 0.5) {
        return 1.0;
    }
    let c = vec2<i32>(floor(i.wpos.xz / 16.0)) & vec2<i32>(127);
    return textureLoad(fades, c, 0).r;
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

// light.x = lumiere du ciel, light.y = lumiere des blocs, light.z = 1 pour ignorer eclairage et brouillard.
fn shade(i: VO, t: vec4<f32>) -> vec3<f32> {
    let base = t.rgb * i.color.rgb * i.tint.rgb;
    if (i.light.z > 0.5) {
        return base;
    }
    // Le ciel eclaire avec sa propre teinte (bleutee la nuit), les torches en orange chaud.
    let sky = gamma(pow(0.8, 15.0 * (1.0 - i.light.x * u.params.x))) * u.sun.rgb;
    let blk = gamma(pow(0.8, 15.0 * (1.0 - i.light.y))) * vec3<f32>(1.0, 0.85, 0.62);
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
    let f = clamp((i.dist - u.fog.a) / (u.params.y - u.fog.a), 0.0, 1.0);
    return mix(u.fog.rgb, mix(base * lit, u.fog.rgb, f * f * (3.0 - 2.0 * f)), fade(i));
}

// La clarte d'un point de la tuile ou tombe `uv`, decale de `d` (en tuile) : on reste dans la tuile, qui se repete.
fn lum_at(uv: vec2<f32>, d: vec2<f32>, lod: f32) -> f32 {
    let o = floor(uv * 32.0) / 32.0;
    let p = o + fract(fract(uv * 32.0) + d) / 32.0;
    let page = floor(p.y);
    let c = textureSampleLevel(atlas, samp, vec2<f32>(p.x, p.y - page), i32(page), lod).rgb;
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// Relief des blocs (Parametres > Textures) : la clarte de la texture sert de hauteur ; la normale de la face s'incline
// selon sa pente, et la lumiere (d'en haut, un peu du sud-est, comme l'ombrage des faces) eclaire ou assombrit chaque
// bosse. Le repere de la face vient des derivees : les variantes tournees ou retournees restent justes. De loin, rien.
fn relief(i: VO, here: vec3<f32>) -> f32 {
    let dp1 = dpdx(i.wpos);
    let dp2 = dpdy(i.wpos);
    let du1 = dpdx(i.uv);
    let du2 = dpdy(i.uv);
    let size = atlas_size();
    let lod = log2(max(max(length(du1), length(du2)) * size, 1e-6));
    let near = lod - log2(size / 2048.0);
    var f = 1.0;
    if (u.look.z > 0.0 && i.light.z > 0.02 && i.light.z < 0.5 && near < 2.0) {
        var n = normalize(cross(dp1, dp2));
        n = n * select(-1.0, 1.0, dot(n, u.cam.xyz - i.wpos) >= 0.0);
        let p2 = cross(dp2, n);
        let p1 = cross(n, dp1);
        var tg = p2 * du1.x + p1 * du2.x;
        var bt = p2 * du1.y + p1 * du2.y;
        let k = inverseSqrt(max(max(dot(tg, tg), dot(bt, bt)), 1e-12));
        tg *= k;
        bt *= k;
        let h = dot(here, vec3<f32>(0.299, 0.587, 0.114));
        let e = 1.0 / 64.0;
        let l0 = max(lod, 0.0);
        let hx = lum_at(i.uv, vec2<f32>(e, 0.0), l0) - h;
        let hy = lum_at(i.uv, vec2<f32>(0.0, e), l0) - h;
        let light = normalize(vec3<f32>(0.4, 0.85, 0.35));
        let m = normalize(n - 5.0 * u.look.z * (hx * tg + hy * bt));
        let fade = clamp(2.0 - near, 0.0, 1.0);
        f = clamp(1.0 + 1.3 * (dot(m, light) - dot(n, light)) * fade, 0.6, 1.4);
    }
    return f;
}

@fragment
fn fs_opaque(i: VO) -> @location(0) vec4<f32> {
    var t = tex(i.uv);
    let r = relief(i, t.rgb);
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
    return vec4<f32>(shade(j, vec4<f32>(t.rgb * r, t.a)), 1.0);
}

// Les blocs pleins et opaques (pierre, terre, bois...) : leur texture n'a pas de trou, donc pas de `discard`.
// Sans lui, les cartes des telephones (Apple, Mali, Adreno) ecartent ce qui est cache avant de le colorier.
@fragment
fn fs_solid(i: VO) -> @location(0) vec4<f32> {
    let t = tex(i.uv);
    let r = relief(i, t.rgb);
    var j = i;
    if (abs(i.tint.a - 250.0 / 255.0) < 0.002 && t.a > 0.998) {
        j.tint = vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
    return vec4<f32>(shade(j, vec4<f32>(t.rgb * r, t.a)), 1.0);
}

// Lueur : une silhouette blanche translucide, decoupee comme la texture.
@fragment
fn fs_glow(i: VO) -> @location(0) vec4<f32> {
    let t = tex(i.uv);
    if (t.a < 0.3) {
        discard;
    }
    return vec4<f32>(1.0, 1.0, 0.92, 0.45);
}

@fragment
fn fs_trans(i: VO) -> @location(0) vec4<f32> {
    let t = tex(i.uv);
    let a = t.a * i.color.a;
    if (a < 0.01) {
        discard;
    }
    return vec4<f32>(shade(i, t), a);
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
    let page = floor(i.uv.y);
    return textureSampleLevel(atlas, samp_ui, vec2<f32>(i.uv.x, i.uv.y - page), i32(page), 0.0) * i.color;
}
