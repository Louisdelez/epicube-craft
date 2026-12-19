// Passe finale : contours a l'encre (ruptures de profondeur et aretes) et couleurs plus vives.
struct P {
    a: vec4<f32>, // x = plan proche, y = plan lointain, z = tan(champ / 2), w = rapport largeur / hauteur
    b: vec4<f32>, // x = 1 / largeur, y = 1 / hauteur (de la scene), z = force de l'encre, w = epaisseur en pixels
    c: vec4<f32>, // x, y = pixels de la scene par pixel d'ecran, z = effet de `/filtre`, w = rayon du flou des menus
    d: vec4<f32>, // x, y = le soleil a l'ecran, z = force des rayons, w = force du halo
    e: vec4<f32>, // rgb = teinte de l'ambiance, w = saturation
    f: vec4<f32>, // x = contraste, y = nuages en volume (couverture, 0 sans), z = leur altitude, w = l'heure (s)
    g: vec4<f32>, // xyz = la camera, w = la pluie
    h: vec4<f32>, // xyz = sa droite, w = la lumiere du jour
    i: vec4<f32>, // xyz = son haut, w = rapport largeur / hauteur
    j: vec4<f32>, // xyz = devant, w = tangente du demi-champ
    k: vec4<f32>, // xyz = la direction du soleil, w = anticrenelage FXAA (1)
    l: vec4<f32>, // rgb = teinte du soleil
    m: vec4<f32>, // rgb = le ciel au zenith
    n: vec4<f32>, // rgb = le ciel a l'horizon
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var scene: texture_2d<f32>;
// Lue comme une texture ordinaire : OpenGL ne sait pas lire un pixel precis d'une texture de profondeur.
@group(0) @binding(2) var depth: texture_2d<f32>;
// Un echantillonneur « au plus proche » : la profondeur ne se lit, dans un navigateur, qu'a travers lui.
@group(0) @binding(3) var nearest: sampler;
// Les effets, au quart de la scene : le halo des lumieres, les rayons du soleil, les nuages en volume.
@group(0) @binding(4) var bloom: texture_2d<f32>;
@group(0) @binding(5) var rays: texture_2d<f32>;
@group(0) @binding(6) var smooth_samp: sampler;
@group(0) @binding(7) var clouds: texture_2d<f32>;

struct PO {
    @builtin(position) pos: vec4<f32>,
    // Ou l'on est a l'ecran, de (0, 0) en haut a gauche a (1, 1) en bas a droite. On ne se fie pas a la
    // position du pixel que donne la carte : dans un navigateur (WebGL), elle arrive nulle.
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) i: u32) -> PO {
    // Un seul triangle qui couvre tout l'ecran.
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    var o: PO;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return o;
}

// Le pixel de la scene que recouvre ce point de l'ecran.
fn pixel(uv: vec2<f32>) -> vec2<i32> {
    return clampc(vec2<i32>(uv * vec2<f32>(textureDimensions(scene))));
}

fn clampc(c: vec2<i32>) -> vec2<i32> {
    let size = vec2<i32>(textureDimensions(scene));
    return clamp(c, vec2<i32>(0, 0), size - vec2<i32>(1, 1));
}

// Profondeur du pixel `c` de la scene (qui a la taille de la texture de profondeur).
fn depth_at(c: vec2<i32>) -> f32 {
    let uv = (vec2<f32>(clampc(c)) + vec2<f32>(0.5, 0.5)) / vec2<f32>(textureDimensions(scene));
    return textureSampleLevel(depth, nearest, uv, 0.0).r;
}

// Distance a la camera, en blocs.
fn lin(c: vec2<i32>) -> f32 {
    // Profondeur inversee : 1 tout pres, 0 au loin.
    // (forme stable quand le plan lointain est tres loin)
    let d = depth_at(c);
    return p.a.x * p.a.y / (p.a.x + d * (p.a.y - p.a.x));
}

// Position dans le repere de la camera.
fn vpos(c: vec2<i32>, z: f32) -> vec3<f32> {
    let ndc = (vec2<f32>(c) + vec2<f32>(0.5, 0.5)) * p.b.xy * 2.0 - vec2<f32>(1.0, 1.0);
    return vec3<f32>(ndc.x * p.a.z * p.a.w * z, -ndc.y * p.a.z * z, -z);
}

// Agrandissement d'une scene calculee plus petite que l'ecran : chaque pixel d'ecran lit celui qu'il recouvre.
@fragment
fn fs_blit(i: PO) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(scene, pixel(i.uv), 0).rgb, 1.0);
}

// n° 71 de l'audit Horizon : l'anticrenelage FXAA (la version rapide de Timothy Lottes) : la ou la clarte change
// brusquement, la couleur se moyenne le long du bord.
fn fxaa(uv: vec2<f32>) -> vec3<f32> {
    let px = 1.0 / vec2<f32>(textureDimensions(scene));
    let lw = vec3<f32>(0.299, 0.587, 0.114);
    let rgb_m = textureSampleLevel(scene, smooth_samp, uv, 0.0).rgb;
    let l_nw = dot(textureSampleLevel(scene, smooth_samp, uv + vec2<f32>(-1.0, -1.0) * px, 0.0).rgb, lw);
    let l_ne = dot(textureSampleLevel(scene, smooth_samp, uv + vec2<f32>(1.0, -1.0) * px, 0.0).rgb, lw);
    let l_sw = dot(textureSampleLevel(scene, smooth_samp, uv + vec2<f32>(-1.0, 1.0) * px, 0.0).rgb, lw);
    let l_se = dot(textureSampleLevel(scene, smooth_samp, uv + vec2<f32>(1.0, 1.0) * px, 0.0).rgb, lw);
    let l_m = dot(rgb_m, lw);
    let l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
    let l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
    if (l_max - l_min < max(0.0312, l_max * 0.125)) {
        return rgb_m;
    }
    var dir = vec2<f32>(-((l_nw + l_ne) - (l_sw + l_se)), (l_nw + l_sw) - (l_ne + l_se));
    let reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125, 1.0 / 128.0);
    let rcp = 1.0 / (min(abs(dir.x), abs(dir.y)) + reduce);
    dir = clamp(dir * rcp, vec2<f32>(-8.0), vec2<f32>(8.0)) * px;
    let a = 0.5 * (textureSampleLevel(scene, smooth_samp, uv + dir * (1.0 / 3.0 - 0.5), 0.0).rgb + textureSampleLevel(scene, smooth_samp, uv + dir * (2.0 / 3.0 - 0.5), 0.0).rgb);
    let b = a * 0.5 + 0.25 * (textureSampleLevel(scene, smooth_samp, uv - dir * 0.5, 0.0).rgb + textureSampleLevel(scene, smooth_samp, uv + dir * 0.5, 0.0).rgb);
    let l_b = dot(b, lw);
    if (l_b < l_min || l_b > l_max) {
        return a;
    }
    return b;
}

@fragment
fn fs_post(i: PO) -> @location(0) vec4<f32> {
    let c = pixel(i.uv);
    var col = textureLoad(scene, c, 0).rgb;
    if (p.k.w > 0.5) {
        col = fxaa(i.uv);
    }
    let d0 = depth_at(c);
    if (p.b.z > 0.0 && d0 > 0.00001) {
        let t = i32(p.b.w);
        let dx = vec2<i32>(t, 0);
        let dy = vec2<i32>(0, t);
        let z = lin(c);
        let zr = lin(c + dx);
        let zl = lin(c - dx);
        let zd = lin(c + dy);
        let zu = lin(c - dy);
        // Rupture de profondeur : silhouette d'un objet devant un autre.
        let lap = abs(zr + zl - 2.0 * z) + abs(zd + zu - 2.0 * z);
        var e = smoothstep(0.025, 0.07, lap / z);
        // Arete : la surface change d'orientation.
        let p0 = vpos(c, z);
        let n0 = normalize(cross(vpos(c + dx, zr) - p0, vpos(c + dy, zd) - p0));
        let n1 = normalize(cross(p0 - vpos(c - dx, zl), p0 - vpos(c - dy, zu)));
        e = max(e, smoothstep(0.3, 0.7, 1.0 - dot(n0, n1)));
        // Les traits s'effacent au loin pour ne pas noircir l'horizon.
        let fade = 1.0 - smoothstep(28.0, 85.0, z);
        col = mix(col, vec3<f32>(0.07, 0.05, 0.13), e * fade * p.b.z);
    }
    // G21 : le flou du fond des menus : une moyenne gaussienne sur un disque du rayon voulu.
    if (p.c.w >= 1.0) {
        let step = p.c.w / 3.0;
        var acc = vec3<f32>(0.0);
        var sum = 0.0;
        for (var y = -3; y <= 3; y++) {
            for (var x = -3; x <= 3; x++) {
                let o = vec2<f32>(f32(x), f32(y));
                let k = exp(-dot(o, o) / 4.5);
                acc += textureLoad(scene, clampc(c + vec2<i32>(round(o * step))), 0).rgb * k;
                sum += k;
            }
        }
        col = acc / sum;
    }
    // Les effets de l'ordinateur : les rayons du soleil, le halo des lumieres (les nuages en volume sont deja dans la
    // scene : voir `fs_sky_clouds`).
    if (p.d.z > 0.0) {
        col += textureSampleLevel(rays, smooth_samp, i.uv, 0.0).rgb * p.d.z * p.l.rgb;
    }
    if (p.d.w > 0.0) {
        col += textureSampleLevel(bloom, smooth_samp, i.uv, 0.0).rgb * p.d.w * 0.9;
    }
    // L'ambiance de la contree : sa teinte, sa saturation, son contraste.
    col *= p.e.rgb;
    let luma = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    col = mix(vec3<f32>(luma), col, p.e.w);
    col = (col - vec3<f32>(0.5)) * p.f.x + vec3<f32>(0.5);
    let grey = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    col = mix(vec3<f32>(grey), col, 1.08);
    // G12 : l'effet d'ecran de `/filtre` : 1 inverser, 2 kappa (tout en vert d'eau), 3 jorogumo (les yeux multiples),
    // 4 flou.
    let fx = i32(p.c.z + 0.5);
    if (fx == 1) {
        col = vec3<f32>(1.0) - col;
    } else if (fx == 2) {
        let g = dot(col, vec3<f32>(0.299, 0.587, 0.114));
        col = vec3<f32>(g * 0.45, g * 1.1 + 0.04, g * 0.55);
    } else if (fx == 3) {
        let size = vec2<f32>(textureDimensions(scene));
        var acc = col;
        for (var k = 0; k < 6; k++) {
            let a = f32(k) * 1.0472;
            let off = vec2<f32>(cos(a), sin(a)) * 0.035;
            acc += textureLoad(scene, pixel(i.uv + off), 0).rgb;
        }
        col = acc / 7.0;
    } else if (fx == 4) {
        let t = max(i32(p.b.w), 1) * 2;
        var acc = vec3<f32>(0.0);
        for (var y = -2; y <= 2; y++) {
            for (var x = -2; x <= 2; x++) {
                acc += textureLoad(scene, clampc(c + vec2<i32>(x, y) * t), 0).rgb;
            }
        }
        col = acc / 25.0;
    }
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

// ---- Les effets, au quart de la scene.

// Les lumieres qui rayonnent : la couleur des pixels qui luisent (l'alpha de la scene porte leur lueur), moyennee sur
// le carre de quatre sur quatre que couvre ce pixel ; dans l'alpha, le ciel (pour les rayons du soleil).
@fragment
fn fs_bright(i: PO) -> @location(0) vec4<f32> {
    let t = 1.0 / vec2<f32>(textureDimensions(scene));
    var acc = vec3<f32>(0.0);
    var sky = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2<f32>(f32(k % 2) * 2.0 - 1.0, f32(k / 2) * 2.0 - 1.0) * t;
        let s = textureSampleLevel(scene, smooth_samp, i.uv + o, 0.0);
        acc += s.rgb * s.a;
        let d = textureSampleLevel(depth, nearest, i.uv + o, 0.0).r;
        sky += select(0.0, 1.0, d <= 0.00001);
    }
    return vec4<f32>(acc * 0.25, sky * 0.25);
}

// Le flou du halo, en deux temps (en largeur, puis en hauteur) : neuf points ponderes en cinq lectures.
fn blur(uv: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
    let t = dir / vec2<f32>(textureDimensions(scene)) * 1.6;
    var acc = textureSampleLevel(scene, smooth_samp, uv, 0.0) * 0.227;
    acc += textureSampleLevel(scene, smooth_samp, uv + t * 1.3846, 0.0) * 0.3162;
    acc += textureSampleLevel(scene, smooth_samp, uv - t * 1.3846, 0.0) * 0.3162;
    acc += textureSampleLevel(scene, smooth_samp, uv + t * 3.2308, 0.0) * 0.0703;
    acc += textureSampleLevel(scene, smooth_samp, uv - t * 3.2308, 0.0) * 0.0703;
    return acc;
}

@fragment
fn fs_blur_h(i: PO) -> @location(0) vec4<f32> {
    return blur(i.uv, vec2<f32>(1.0, 0.0));
}

@fragment
fn fs_blur_v(i: PO) -> @location(0) vec4<f32> {
    return blur(i.uv, vec2<f32>(0.0, 1.0));
}

// Les rayons du soleil : en remontant vers le soleil, le ciel qu'on croise eclaire ce pixel ; les feuillages et les
// reliefs, qui le cachent, l'assombrissent. Ils s'effacent quand le soleil quitte l'ecran.
@fragment
fn fs_rays(i: PO) -> @location(0) vec4<f32> {
    let sun = p.d.xy;
    let n = 40;
    let delta = (i.uv - sun) / f32(n) * 0.92;
    var uv = i.uv;
    var illum = 1.0;
    var acc = 0.0;
    // Un decalage propre a chaque pixel : pas de bandes.
    let jitter = fract(sin(dot(i.uv, vec2<f32>(12.9898, 78.233))) * 43758.547);
    uv -= delta * jitter;
    for (var k = 0; k < n; k++) {
        uv -= delta;
        let m = textureSampleLevel(scene, smooth_samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).a;
        acc += m * illum;
        illum *= 0.955;
    }
    let off = length((sun - vec2<f32>(0.5)) * vec2<f32>(p.i.w, 1.0));
    let k = acc / f32(n) * (1.0 - smoothstep(0.55, 1.1, off));
    return vec4<f32>(vec3<f32>(k * 0.9), 1.0);
}

// ---- Les nuages en volume : une couche de nuages entre leur altitude et 45 blocs plus haut, que le regard traverse.

fn hash3(p: vec3<f32>) -> f32 {
    let q = fract(p * 0.3183099 + vec3<f32>(0.1, 0.17, 0.13));
    let r = q * 17.0;
    return fract(r.x * r.y * r.z * (r.x + r.y + r.z));
}

fn noise3(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let s = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), s.x), mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), s.x), s.y);
    let b = mix(mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), s.x), mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), s.x), s.y);
    return mix(a, b, s.z);
}

// La densite des nuages en un point : de grandes masses, deformees par des plus petites, posees sur un fond plat et
// arrondies en haut ; le vent les pousse.
fn cloud_density(q: vec3<f32>) -> f32 {
    let lo = p.f.z;
    let hi = lo + 45.0;
    let hgt = clamp((q.y - lo) / (hi - lo), 0.0, 1.0);
    let wind = vec3<f32>(p.f.w * 2.2, 0.0, p.f.w * 0.9);
    let x = (q + wind) * 0.011;
    var n = noise3(x) * 0.55 + noise3(x * 2.03 + vec3<f32>(3.1)) * 0.28 + noise3(x * 4.1 + vec3<f32>(7.7)) * 0.17;
    let shape = smoothstep(0.0, 0.12, hgt) * (1.0 - smoothstep(0.45, 1.0, hgt));
    return clamp((n - (1.0 - p.f.y)) * 3.2, 0.0, 1.0) * shape;
}

@fragment
fn fs_clouds(i: PO) -> @location(0) vec4<f32> {
    let eye = p.g.xyz;
    let ndc = vec2<f32>(i.uv.x * 2.0 - 1.0, 1.0 - i.uv.y * 2.0);
    let dir = normalize(p.j.xyz + p.h.xyz * ndc.x * p.j.w * p.i.w + p.i.xyz * ndc.y * p.j.w);
    let lo = p.f.z;
    let hi = lo + 45.0;
    if (abs(dir.y) < 0.001) {
        return vec4<f32>(0.0);
    }
    var t0 = (lo - eye.y) / dir.y;
    var t1 = (hi - eye.y) / dir.y;
    if (t0 > t1) {
        let s = t0;
        t0 = t1;
        t1 = s;
    }
    t0 = max(t0, 0.0);
    t1 = min(t1, t0 + 700.0);
    if (t1 <= t0 || t0 > 2600.0) {
        return vec4<f32>(0.0);
    }
    let steps = 26;
    let dt = (t1 - t0) / f32(steps);
    let jitter = fract(sin(dot(i.uv, vec2<f32>(12.9898, 78.233))) * 43758.547);
    var t = t0 + dt * jitter;
    var trans = 1.0;
    var col = vec3<f32>(0.0);
    let sun = normalize(p.k.xyz);
    let day = p.h.w;
    // Le soleil sur les nuages : blanc a midi, dore au crepuscule ; la nuit, un gris bleute.
    let lit_col = mix(vec3<f32>(0.16, 0.19, 0.28), p.l.rgb * 1.05, day);
    let shade_col = mix(vec3<f32>(0.05, 0.06, 0.1), mix(p.n.rgb, p.m.rgb, 0.5) * 0.75, day) * (1.0 - 0.45 * p.g.w);
    let toward = max(dot(dir, sun), 0.0);
    for (var k = 0; k < steps; k++) {
        let q = eye + dir * t;
        let dens = cloud_density(q);
        if (dens > 0.01) {
            // La lumiere qui traverse le nuage jusqu'ici : deux pas vers le soleil.
            let l1 = cloud_density(q + sun * 6.0);
            let l2 = cloud_density(q + sun * 16.0);
            let light = exp(-(l1 + l2) * 2.2) * (0.6 + 0.4 * pow(toward, 6.0));
            let c = mix(shade_col, lit_col, light);
            let a = 1.0 - exp(-dens * dt * 0.09);
            col += trans * a * c;
            trans *= 1.0 - a;
            if (trans < 0.03) {
                break;
            }
        }
        t += dt;
    }
    // Au loin, les nuages se fondent dans l'horizon.
    let far = smoothstep(900.0, 2600.0, t0);
    let alpha = (1.0 - trans) * (1.0 - far);
    col = mix(col, p.n.rgb * (1.0 - trans), far);
    return vec4<f32>(col * (1.0 - far), alpha);
}

// Les nuages calcules, poses dans la scene au plan du ciel : la carte saute les pixels deja couverts par un bloc, et
// les blocs translucides, dessines ensuite, passent devant eux.
@fragment
fn fs_sky_clouds(i: PO) -> @location(0) vec4<f32> {
    return textureSampleLevel(clouds, smooth_samp, i.uv, 0.0);
}
