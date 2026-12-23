// ---- Lot S6 du plan de la Terre : l'horizon (voir `horizon.rs`), a la suite de `shader.wgsl`. Tout se calcule dans le
// repere du joueur : l'oeil a l'origine, y vers le haut, un metre par unite.
struct HU {
    vp: mat4x4<f32>,
    plat: mat4x4<f32>,      // du repere du joueur au monde plat de l'affichage (sans curvature : tout pres)
    centre: vec4<f32>,      // le centre de la Terre ; w = son rayon ici
    soleil: vec4<f32>,      // vers le soleil ; w = l'altitude de l'oeil
    chunk: vec4<i32>,       // xy = le chunk de l'oeil, z = la portee des vrais chunks
    droite: vec4<f32>,      // les rayons de la vue, pour le ciel : la droite (longue comme le demi-champ), le haut, l'avant
    haut: vec4<f32>,
    avant: vec4<f32>,
    vus: array<vec4<f32>, 256>,    // chaque aspect du sol : sa couleur vue de loin, w = sa tuile
    tuiles: array<vec4<f32>, 256>, // la couleur moyenne de cette tuile, sans la teinte du lieu
};
@group(2) @binding(1) var<uniform> hu: HU;

const AIR_H: f32 = 8000.0;      // l'air s'amincit de moitie tous les 5,5 km
const AIR_HAUT: f32 = 70000.0;  // au-dessus, plus rien
const AIR_LOIN: f32 = 90000.0;  // au niveau de la mer, un relief s'efface aux deux tiers a cette distance

fn altitude(p: vec3<f32>) -> f32 {
    // Pres du sol, la difference de deux grands nombres perdrait les metres : par la fleche de l'arc.
    let h = hu.soleil.w + p.y;
    let r = hu.centre.w + hu.soleil.w;
    let a = vec2<f32>(p.x, p.z);
    let y = r + p.y;
    let l = sqrt(y * y + dot(a, a));
    return h + dot(a, a) / (l + abs(y)) + select(0.0, -2.0 * y, y < 0.0);
}

// Combien d'air (en metres d'air du niveau de la mer) entre `a` et `b`.
fn epaisseur(a: vec3<f32>, b: vec3<f32>) -> f32 {
    let l = distance(a, b);
    let d = (b - a) / max(l, 1e-3);
    // La part du rayon qui est dans l'air.
    let oc = a - hu.centre.xyz;
    let r = hu.centre.w + AIR_HAUT;
    let m = -dot(oc, d);
    let q = m * m - (dot(oc, oc) - r * r);
    if (q <= 0.0) {
        return 0.0;
    }
    let t0 = clamp(m - sqrt(q), 0.0, l);
    let t1 = clamp(m + sqrt(q), 0.0, l);
    // Le point le plus bas du rayon : l'air y est le plus epais, les pas s'y serrent.
    let bas = clamp(m, t0, t1);
    var s = 0.0;
    for (var k = 0; k < 6; k += 1) {
        let u0 = f32(k) / 6.0;
        let u1 = f32(k + 1) / 6.0;
        let um = (u0 + u1) * 0.5;
        let g = bas + (t1 - bas) * um * um;
        s += exp(-max(altitude(a + d * g), 0.0) / AIR_H) * (t1 - bas) * (u1 * u1 - u0 * u0);
        let h = bas - (bas - t0) * um * um;
        s += exp(-max(altitude(a + d * h), 0.0) / AIR_H) * (bas - t0) * (u1 * u1 - u0 * u0);
    }
    return s;
}

// Le jour la-bas : la hauteur du soleil sur l'horizon du point `p`.
fn hauteur_du_soleil(p: vec3<f32>) -> f32 {
    return dot(normalize(p - hu.centre.xyz), hu.soleil.xyz);
}
fn jour_de(sn: f32) -> f32 {
    return clamp(sn * 3.0 + 0.5, 0.0, 1.0);
}

// La lumiere du ciel, comme `shade`, avec le jour de la-bas.
fn teinte_du_jour(sn: f32) -> vec3<f32> {
    return mix(vec3<f32>(0.62, 0.72, 1.0), vec3<f32>(1.0, 0.98, 0.93), jour_de(sn));
}
fn lumiere(sn: f32) -> vec3<f32> {
    let jour = 0.3 + 0.7 * jour_de(sn);
    var lit = gamma(pow(0.8, 15.0 * (1.0 - jour))) * teinte_du_jour(sn);
    let peak = max(max(lit.r, lit.g), max(lit.b, 0.001));
    lit = mix(lit, lit * (floor(peak * 6.0 + 0.5) / 6.0 / peak), u.look.x);
    return max(lit, vec3<f32>(u.params.w));
}

// La couleur de l'air dans la direction `d`, eclaire comme au point `p` : celle du ciel du jeu vu du sol, un bleu
// d'altitude vu de haut.
fn couleur_de_l_air(p: vec3<f32>) -> vec3<f32> {
    let j = jour_de(hauteur_du_soleil(p));
    let espace = mix(vec3<f32>(0.010, 0.016, 0.040), vec3<f32>(0.42, 0.64, 0.98), j);
    return mix(u.horizon.rgb, espace, smoothstep(9000.0, 60000.0, hu.soleil.w));
}

struct HV {
    @builtin(position) pos: vec4<f32>,
    @location(0) p: vec3<f32>,
    @location(1) @interpolate(flat) mat: u32,
    @location(2) couleur: vec4<f32>, // w = la part d'eau
    @location(3) n: vec4<f32>,       // la pente, dans les axes du monde plat du lieu ; w = la part de l'air
    @location(4) vue: vec4<f32>,     // vers l'oeil, dans les memes axes ; w = le jour
    @location(5) l: vec3<f32>,       // vers le soleil, de meme
};

// Deux aspects et la part du premier.
fn aspect(m: vec4<u32>) -> vec4<f32> {
    let k = f32(m.z) / 255.0;
    let c = mix(hu.vus[m.y].rgb, hu.vus[m.x].rgb, k);
    return vec4<f32>(c, mix(f32(m.y < 2u), f32(m.x < 2u), k));
}

@vertex
fn vs_horizon(
    @location(0) pos: vec3<f32>,
    @location(1) hausse: f32,
    @location(2) n0: vec4<f32>,
    @location(3) n1: vec4<f32>,
    @location(4) mats: vec4<u32>,
    @location(5) ix: vec4<f32>,
    @location(6) iy: vec4<f32>,
    @location(7) iz: vec4<f32>,
    @location(9) mats_gros: vec4<u32>,
    @location(8) io: vec4<f32>, // xy = de quand a quand le sommet rejoint la tuile du dessous ; z = la profondeur des jupes ; w = de combien la tuile est abaissee
    ) -> HV {
    var o: HV;
    let coin = vec3<f32>(ix.w, iy.w, iz.w);
    let tourne = mat3x3<f32>(ix.xyz, iy.xyz, iz.xyz);
    var p = coin + tourne * pos;
    let d0 = length(p);
    let k = clamp((d0 - io.x) / max(io.y - io.x, 1.0), 0.0, 1.0);
    let haut = normalize(p - hu.centre.xyz);
    o.couleur = mix(aspect(mats), aspect(mats_gros), k);
    // L'eau s'arrete un huitieme de bloc plus bas, comme de pres.
    p += haut * (hausse * k - n0.w * io.z - 0.125 * o.couleur.w - io.w);
    o.pos = hu.vp * vec4<f32>(p, 1.0);
    o.p = p;
    o.mat = select(mats.x, mats.y, mats.z < 128u);
    let n = normalize(mix(n0.xyz, n1.xyz, k));
    // Les axes du lieu : le haut, et ceux de la tuile couches dessus.
    let ax = normalize(tourne[0] - haut * dot(tourne[0], haut));
    let az = cross(ax, haut);
    let v = -normalize(p);
    let sn = dot(haut, hu.soleil.xyz);
    o.vue = vec4<f32>(dot(v, ax), dot(v, haut), dot(v, az), sn);
    o.l = vec3<f32>(dot(hu.soleil.xyz, ax), sn, dot(hu.soleil.xyz, az));
    o.n = vec4<f32>(n, 1.0 - exp(-epaisseur(vec3<f32>(0.0), p) / AIR_LOIN));
    return o;
}

// La texture d'un bloc, repetee tous les metres dans le plan `q`, ou sa couleur moyenne au loin.
fn grain(m: u32, q: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let tuile = u32(hu.vus[m].w);
    let o = vec2<f32>(f32(tuile % 32u) / 32.0, f32(tuile / 32u) / 32.0);
    let inset = 0.5 / atlas_size() * 32.0;
    return tex_d(o + clamp(fract(q), vec2<f32>(inset), vec2<f32>(1.0 - inset)) / 32.0, dx / 32.0, dy / 32.0).rgb;
}

@fragment
fn fs_horizon(i: HV) -> @location(0) vec4<f32> {
    let dist = length(i.p);
    let plat = (hu.plat * vec4<f32>(i.p, 1.0)).xyz;
    let dx = dpdx(plat);
    let dy = dpdy(plat);
    // Les vrais blocs sont la : l'horizon s'efface.
    if (dist < 4096.0) {
        let c = vec2<i32>(floor(plat.xz / 16.0));
        let d = abs(c - hu.chunk.xy);
        if (max(d.x, d.y) <= hu.chunk.z && textureLoad(near_grid, c & vec2<i32>(511), 0).r > 0.5 && textureLoad(fades, c & vec2<i32>(511), 0).r > 0.999) {
            discard;
        }
    }
    let n = normalize(i.n.xyz);
    let v = normalize(i.vue.xyz);
    let l = i.l;
    let sn = i.vue.w;
    // Une pente de blocs, c'est du dessus et du flanc : chacun compte pour ce qu'on en voit, avec son ombrage.
    let vu = max(vec3<f32>(abs(n.x) * abs(v.x), n.y * max(v.y, 0.0), abs(n.z) * abs(v.z)), vec3<f32>(0.0, 1e-4, 0.0));
    let part = vu / (vu.x + vu.y + vu.z);
    let clair = vec3<f32>(select(190.0, 214.0, n.x > 0.0), 255.0, select(154.0, 178.0, n.z > 0.0)) / 255.0;
    // Une face tournee loin du soleil est a l'ombre, comme de pres.
    let ombre = u.fx.z * 0.5 * (1.0 - vec3<f32>(f32(l.x * n.x > 0.0), f32(l.y > 0.0), f32(l.z * n.z > 0.0)));
    // Les ombres des coins, au pied de chaque marche : ce qu'elles otent en moyenne aux flancs et aux dessus, selon la
    // hauteur des marches.
    let raide = length(n.xz) / max(n.y, 0.05);
    let coins = 0.5 * u.look.y * vec3<f32>(0.66 / max(raide, 1.0), 0.33 * min(raide, 1.0), 0.66 / max(raide, 1.0));
    let k = dot(part, clair * (1.0 - ombre) * (1.0 - coins));
    let teinte = teinte_du_jour(sn);
    let lit = lumiere(sn);
    var base = i.couleur.rgb;
    let eau = clamp(i.couleur.w, 0.0, 1.0);
    // De pres, la vraie texture des blocs, sur la face qu'on voit le plus.
    // Des qu'un pixel couvre un demi-bloc, elle ne ferait plus que des moires.
    let pas = max(length(dx), length(dy));
    let pres = (1.0 - smoothstep(350.0, 1100.0, dist)) * (1.0 - smoothstep(0.2, 0.6, pas));
    if (pres > 0.0 && eau < 0.5) {
        var q = plat.xz;
        var qx = dx.xz;
        var qy = dy.xz;
        if (part.x > max(part.y, part.z)) {
            q = plat.zy;
            qx = dx.zy;
            qy = dy.zy;
        } else if (part.z > part.y) {
            q = plat.xy;
            qx = dx.xy;
            qy = dy.xy;
        }
        let g = grain(i.mat, q, qx, qy) / max(hu.tuiles[i.mat].rgb, vec3<f32>(0.02));
        base *= mix(vec3<f32>(1.0), g, pres);
    }
    var col = base * lit * mix(k, 1.0, eau);
    if (eau > 0.0) {
        // Le ciel s'y reflete, plus fort vu de biais ; et l'eclat du soleil.
        var w = vec3<f32>(0.0, 1.0, 0.0);
        if (u.fx.w > 0.5) {
            w = normalize(mix(waves(plat.xz, u.cam.w), w, clamp(dist / 160.0, 0.0, 1.0)));
        }
        // Au loin, les vagues empechent le miroir parfait.
        let biais = max(dot(w, v), mix(0.0, 0.10, clamp(dist / 2000.0, 0.0, 1.0)));
        // Sans reflets de pres (Parametres > Textures), ils ne viennent que peu a peu au loin.
        let reflets = select(smoothstep(150.0, 3000.0, dist), 1.0, u.fx.w > 0.5);
        let fres = (0.02 + 0.98 * pow(1.0 - biais, 5.0)) * reflets;
        let ciel = mix(couleur_de_l_air(i.p), u.zenith.rgb, clamp(reflect(-v, w).y * 1.6, 0.0, 1.0) * (1.0 - smoothstep(9000.0, 60000.0, hu.soleil.w)));
        // De pres, `fs_trans` assombrit aussi le reflet : par la profondeur, ou par la transparence de l'eau.
        let pres_eau = select(vec3<f32>(0.85), vec3<f32>(0.545, 0.675, 0.753), u.fx.w > 1.5);
        var mer = mix(base * lit, ciel * mix(pres_eau, vec3<f32>(1.0), smoothstep(150.0, 3000.0, dist)), fres * 0.8);
        let large = mix(280.0, 60.0, clamp(dist / 3000.0, 0.0, 1.0));
        mer += teinte * pow(max(dot(reflect(-l, w), v), 0.0), large) * mix(1.6, 0.45, clamp(dist / 3000.0, 0.0, 1.0)) * clamp(sn * 6.0, 0.0, 1.0) * reflets;
        col = mix(col, mer, eau);
    }
    return vec4<f32>(mix(col, couleur_de_l_air(i.p), i.n.w), 0.0);
}

// ---- Le ciel, du sol a l'espace : l'air que traverse le regard, et derriere lui le noir et les etoiles.
struct AV {
    @builtin(position) pos: vec4<f32>,
    @location(0) d: vec3<f32>,
};
@vertex
fn vs_air(@builtin(vertex_index) k: u32) -> AV {
    let q = vec2<f32>(f32(i32(k & 1u) * 4 - 1), f32(i32(k >> 1u) * 4 - 1));
    var o: AV;
    o.pos = vec4<f32>(q, 0.0, 1.0);
    o.d = hu.avant.xyz + hu.droite.xyz * q.x + hu.haut.xyz * q.y;
    return o;
}

// La part du ciel que l'air cache dans la direction `d` (0 : l'espace, 1 : on ne voit que l'air).
fn voile(d: vec3<f32>) -> f32 {
    return 1.0 - exp(-epaisseur(vec3<f32>(0.0), d * 4.0e7) / 2400.0);
}

@fragment
fn fs_air(i: AV) -> @location(0) vec4<f32> {
    let d = normalize(i.d);
    // La hauteur au-dessus de l'horizon vrai, qui baisse quand on monte.
    let r = hu.centre.w;
    let creux = acos(clamp(r / (r + max(hu.soleil.w, 0.0)), 0.0, 1.0));
    let e = asin(clamp(d.y, -1.0, 1.0)) + creux;
    // Le degrade de la voute du jeu : l'horizon en bas, le zenith a une trentaine de degres.
    let sol = mix(u.horizon.rgb, u.zenith.rgb, clamp(tan(clamp(e, 0.0, 1.5)) / 0.55, 0.0, 1.0));
    // Vu de haut, la couleur vient d'ou l'air est le plus epais : le point du rayon le plus proche de la Terre.
    let t = max(dot(hu.centre.xyz, d), 0.0);
    let haut = smoothstep(9000.0, 60000.0, hu.soleil.w);
    let c = mix(sol, couleur_de_l_air(d * t), haut);
    // Tout pres, sous la mer et rien derriere : le fond n'est pas charge, l'eau translucide se pose sur du sombre.
    if (e < 0.0 && hu.soleil.w > 0.0 && hu.soleil.w < -d.y * 4096.0) {
        return vec4<f32>(hu.vus[0].rgb * vec3<f32>(0.4, 0.6, 0.7) * lumiere(hu.soleil.y), 0.0);
    }
    return vec4<f32>(c * voile(d), 0.0);
}
