// Passe finale : contours a l'encre (ruptures de profondeur et aretes) et couleurs plus vives.
struct P {
    a: vec4<f32>, // x = plan proche, y = plan lointain, z = tan(champ / 2), w = rapport largeur / hauteur
    b: vec4<f32>, // x = 1 / largeur, y = 1 / hauteur (de la scene), z = force de l'encre, w = epaisseur en pixels
    c: vec4<f32>, // x, y = pixels de la scene par pixel d'ecran, z = effet de `/filtre`, w = rayon du flou des menus
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var scene: texture_2d<f32>;
// Lue comme une texture ordinaire : OpenGL ne sait pas lire un pixel precis d'une texture de profondeur.
@group(0) @binding(2) var depth: texture_2d<f32>;
// Un echantillonneur « au plus proche » : la profondeur ne se lit, dans un navigateur, qu'a travers lui.
@group(0) @binding(3) var nearest: sampler;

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
    let d = depth_at(c);
    return p.a.x * p.a.y / (p.a.y - d * (p.a.y - p.a.x));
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

@fragment
fn fs_post(i: PO) -> @location(0) vec4<f32> {
    let c = pixel(i.uv);
    var col = textureLoad(scene, c, 0).rgb;
    let d0 = depth_at(c);
    if (p.b.z > 0.0 && d0 < 0.99999) {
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
