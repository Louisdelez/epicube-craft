// ---- Le ciel de la Terre (voir `shared::planete::atmosphere` et `nuages.rs`), a la suite de `horizon.wgsl` : la lumiere que l'air repand,
// calculee une fois par image pour toute la voute, puis le soleil, la lune et la Voie lactee derriere lui, et les nuages devant.
// Les lumieres sont vraies (le soleil vaut 1 hors de l'air) ; `hu.ciel.x` est l'ouverture de l'oeil.
@group(2) @binding(3) var voute: texture_2d<f32>;
@group(2) @binding(4) var bruits: texture_3d<f32>;
@group(2) @binding(5) var repete: sampler;
@group(2) @binding(6) var nuages_faits: texture_2d<f32>;
@group(2) @binding(7) var nuages_loin: texture_2d<f32>;
@group(2) @binding(8) var diffus: texture_2d<f32>;
@group(2) @binding(9) var saisons: texture_2d<f32>;

const RAYLEIGH: vec3<f32> = vec3<f32>(7.06e-6, 14.2e-6, 32.2e-6);
const MIE: f32 = 3.996e-6;
const MIE_PERDU: f32 = 8.396e-6;
const H_MIE: f32 = 1200.0;
const OZONE: vec3<f32> = vec3<f32>(2.51e-6, 1.735e-6, 0.023e-6);
const PI: f32 = 3.14159265;

// Ce que traverse un rayon jusqu'a l'espace, en metres d'air du sol (Chapman) : voir `atmosphere::chemin`.
fn chemin(h: f32, mu: f32, hc: f32) -> f32 {
    let x = (RAYON + h) / hc;
    let c = sqrt(x * 1.5707963);
    let droit = c / ((c - 1.0) * abs(mu) + 1.0);
    if (mu >= 0.0) {
        return hc * exp(-h / hc) * droit;
    }
    let s = sqrt(max(1.0 - mu * mu, 0.0));
    return hc * exp(-h / hc) * (2.0 * sqrt(s * x * 1.5707963) * exp(min(x * mu * mu / (1.0 + s), 60.0)) - droit);
}
// L'ozone : trois couches emboitees, de dix a quarante kilometres, que le rayon traverse de biais (voir `atmosphere::ozone`).
fn ozone(h: f32, mu: f32) -> f32 {
    let ici = (RAYON + h) * mu;
    let bas = vec3<f32>(10000.0, 15000.0, 20000.0);
    let haut = vec3<f32>(40000.0, 35000.0, 30000.0);
    let a = sqrt(max((bas - h) * (2.0 * RAYON + bas + h) + ici * ici, vec3<f32>(0.0)));
    let b = sqrt(max((haut - h) * (2.0 * RAYON + haut + h) + ici * ici, vec3<f32>(0.0)));
    let i = vec3<f32>(ici);
    return dot(max((b - a) - (clamp(i, -b, b) - clamp(i, -a, a)), vec3<f32>(0.0)), vec3<f32>(1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0));
}
// Le sinus de l'horizon vu de cette altitude (negatif).
fn bord(h: f32) -> f32 {
    return -sqrt(max(h, 0.0) * (2.0 * RAYON + h)) / (RAYON + max(h, 0.0));
}
// Ce qui reste d'un rayon qui vient de l'espace.
fn passage(h: f32, mu: f32) -> vec3<f32> {
    let m = max(mu, bord(h));
    return exp(-(RAYLEIGH * chemin(h, m, AIR_H) + vec3<f32>(MIE_PERDU * hu.ciel.y * chemin(h, m, H_MIE)) + OZONE * ozone(h, m)));
}
// La lumiere d'un astre a l'altitude `h` : il se couche peu a peu.
fn traverse(h: f32, mu: f32) -> vec3<f32> {
    return passage(h, mu) * clamp((mu - bord(h) + 0.00585) / 0.0093 + 0.5, 0.0, 1.0);
}
fn phase_mie(c: f32, g: f32) -> f32 {
    return 3.0 / (8.0 * PI) * (1.0 - g * g) * (1.0 + c * c) / ((2.0 + g * g) * pow(1.0 + g * g - 2.0 * g * c, 1.5));
}
// Une lumiere sur l'ecran (voir `atmosphere::ecran`).
fn ecran(l: vec3<f32>) -> vec3<f32> {
    return pow(1.0 - exp(-max(l, vec3<f32>(0.0))), vec3<f32>(1.0 / 2.2));
}
// Combien l'oeil est ouvert ; de l'espace, le blanc des nuages de toute une Terre le ferme a demi.
fn expo() -> f32 {
    return 20.0 * hu.ciel.x * mix(1.0, 0.42, smoothstep(12000.0, 60000.0, hu.soleil.w));
}

// ---- La voute : tous les regards possibles, serres vers l'horizon vrai.
fn creux() -> f32 {
    let h = max(hu.soleil.w, 0.0);
    return atan2(sqrt(h * (2.0 * hu.centre.w + h)), hu.centre.w);
}
fn vers_voute(d: vec3<f32>) -> vec2<f32> {
    let c = creux();
    let e = asin(clamp(d.y, -1.0, 1.0)) + c;
    let k = sqrt(abs(e) / select(1.5707963 - c, 1.5707963 + c, e > 0.0));
    return vec2<f32>(atan2(d.x, d.z) / (2.0 * PI), clamp(0.5 + 0.5 * sign(e) * k, 0.003, 0.997));
}
// Et l'inverse : le regard que garde ce point-la.
fn de_la_voute(uv: vec2<f32>) -> vec3<f32> {
    let c = creux();
    let s = uv.y * 2.0 - 1.0;
    let e = sign(s) * s * s * select(1.5707963 - c, 1.5707963 + c, s > 0.0) - c;
    let a = uv.x * 2.0 * PI;
    return vec3<f32>(cos(e) * sin(a), sin(e), cos(e) * cos(a));
}
fn voute_en(d: vec3<f32>) -> vec4<f32> {
    return textureSampleLevel(voute, repete, vers_voute(d), 0.0);
}

struct PV {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@vertex
fn vs_plein(@builtin(vertex_index) k: u32) -> PV {
    let q = vec2<f32>(f32(i32(k & 1u) * 4 - 1), f32(i32(k >> 1u) * 4 - 1));
    return PV(vec4<f32>(q, 0.0, 1.0), vec2<f32>(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5));
}

// Rouge, vert, bleu : la lumiere, deja a l'ouverture de l'oeil ; alpha : ce qui passe de derriere.
@fragment
fn fs_voute(i: PV) -> @location(0) vec4<f32> {
    let d = de_la_voute(i.uv);
    let h = max(hu.soleil.w, 1.0);
    let r = hu.centre.w + h;
    // Du bord de l'air (vu de l'espace) au sol ou a l'autre bord.
    let m = -r * d.y;
    let bas = m * m - h * (2.0 * hu.centre.w + h);
    let haut = m * m - (h - AIR_MAX) * (2.0 * hu.centre.w + AIR_MAX + h);
    if (haut <= 0.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let debut = max(m - sqrt(haut), 0.0);
    var fin = m + sqrt(haut);
    if (bas >= 0.0 && m > 0.0) {
        fin = m - sqrt(bas);
    }
    if (fin <= debut) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let cs = dot(d, hu.soleil.xyz);
    let cl = dot(d, hu.lune.xyz);
    var l = vec3<f32>(0.0);
    var passe = vec3<f32>(1.0);
    var avant = debut;
    // Du sol, les pas s'allongent ; de l'espace, ils sont egaux.
    let serre = select(0.0, 1.0, debut == 0.0);
    for (var k = 1; k <= 36; k += 1) {
        let v = f32(k) / 36.0;
        let bout = debut + (fin - debut) * v * mix(1.0, v, serre);
        let dt = bout - avant;
        let p = d * (avant + bout) * 0.5;
        avant = bout;
        let hp = max(altitude(p), 0.0);
        let n = normalize(p - hu.centre.xyz);
        let molecules = RAYLEIGH * exp(-hp / AIR_H);
        let large = dt * (1.0 / RAYON + abs(dot(n, d)) / sqrt(2.0 * RAYON * max(hp, 100.0)));
        let mie = exp(-hp / H_MIE) * hu.ciel.y;
        let perdu = molecules + vec3<f32>(MIE_PERDU * mie) + OZONE * max(1.0 - abs(hp - 25000.0) / 15000.0, 0.0);
        let reste = exp(-perdu * dt);
        var src = repandu(hp, dot(n, hu.soleil.xyz), cs, molecules, mie, large) * hu.ciel.w;
        src += repandu(hp, dot(n, hu.lune.xyz), cl, molecules, mie, large) * hu.lune.w;
        l += passe * src * (1.0 - reste) / max(perdu, vec3<f32>(1e-12));
        passe *= reste;
    }
    return vec4<f32>(min(l * expo(), vec3<f32>(60.0)), dot(passe, vec3<f32>(0.2126, 0.7152, 0.0722)));
}
const AIR_MAX: f32 = 100000.0;
// (`large` : de combien la hauteur du soleil change le long de ce pas ; l'ombre de la Terre s'y fond.)
fn repandu(h: f32, mu: f32, c: f32, molecules: vec3<f32>, mie: f32, large: f32) -> vec3<f32> {
    let direct = passage(h, mu) * clamp((mu - bord(h) + 0.00585) / (0.0093 + large) + 0.5, 0.0, 1.0) * (molecules * (3.0 / (16.0 * PI)) * (1.0 + c * c) + vec3<f32>(MIE * mie * phase_mie(c, 0.8)));
    return direct + deja(h, mu) * (molecules + vec3<f32>(MIE * mie));
}
// La lumiere qui a deja rebondi dans l'air (voir `atmosphere::diffus`) : la table garde des logarithmes.
fn deja(h: f32, mu: f32) -> vec3<f32> {
    let n = vec2<f32>(textureDimensions(diffus));
    let x = vec2<f32>(0.5 + 0.5 * sign(mu) * sqrt(abs(mu)), sqrt(clamp(h / AIR_MAX, 0.0, 1.0)));
    return exp2(textureSampleLevel(diffus, repete, (clamp(x, vec2<f32>(0.0), vec2<f32>(1.0)) * (n - 1.0) + 0.5) / n, 0.0).rgb);
}

// La part de l'air d'ici que les nuages mettent a l'ombre (voir `couvert`, dans `lib.rs`).
fn a_l_ombre() -> f32 {
    return clamp(max(hu.derive.w, hu.nuages.y) * 1.6 - 0.6, 0.0, 1.0) * clamp((hu.couche.x - hu.soleil.w) / 200.0, 0.0, 1.0);
}
// La couleur de l'air qui voile un relief, vers `d`.
fn couleur_de_l_air(p: vec3<f32>) -> vec3<f32> {
    let v = voute_en(normalize(p));
    // Sous la pluie et les nuages, l'air n'est plus eclaire que par eux.
    return mix(ecran(v.rgb / max(1.0 - v.a, 0.04)), u.horizon.rgb, max(hu.couche.w, a_l_ombre()) * min(20000.0 / max(length(p), 1.0), 1.0));
}

// Le sol vu de tres haut : tout l'air est entre lui et l'oeil, en boit sa part de chaque couleur, et y ajoute sa propre lumiere (le voile
// bleu des photos prises de l'espace).
fn sous_tout_l_air(col: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let passe = exp(-epaisseur(vec3<f32>(0.0), p) * (RAYLEIGH + vec3<f32>(MIE_PERDU * hu.ciel.y * 0.35)));
    let l = -log(1.0 - min(pow(max(col, vec3<f32>(0.0)), GAMMA), vec3<f32>(0.98)));
    return ecran(l * passe + voute_en(normalize(p)).rgb);
}

// ---- Derriere l'air.
// Les mers de la Lune : longitude, latitude, rayon (degres) et noirceur.
const MERS: array<vec4<f32>, 14> = array<vec4<f32>, 14>(
    vec4<f32>(-16.0, 33.0, 19.0, 1.0), vec4<f32>(17.5, 28.0, 11.5, 1.0), vec4<f32>(31.0, 8.5, 14.0, 1.0), vec4<f32>(59.0, 17.0, 8.0, 1.0),
    vec4<f32>(51.0, -7.8, 12.0, 0.9), vec4<f32>(35.0, -15.0, 6.0, 0.9), vec4<f32>(-16.5, -21.0, 12.0, 0.9), vec4<f32>(-38.5, -24.0, 7.0, 1.0),
    vec4<f32>(-57.0, 20.0, 17.0, 0.9), vec4<f32>(-52.0, 0.0, 15.0, 0.9), vec4<f32>(-30.0, 7.0, 13.0, 0.8), vec4<f32>(3.5, 13.0, 5.0, 0.9),
    vec4<f32>(-22.0, 56.0, 9.0, 0.6), vec4<f32>(15.0, 57.0, 9.0, 0.6),
);
fn lune(d: vec3<f32>, px: f32) -> vec4<f32> {
    let m = hu.lune.xyz;
    let r = hu.lune_nord.w;
    if (dot(d, m) < 0.99) {
        return vec4<f32>(0.0);
    }
    let droite = normalize(cross(m, hu.lune_nord.xyz));
    let haut = cross(droite, m);
    let q = vec2<f32>(dot(d, droite), dot(d, haut)) / r;
    let l = length(q);
    let flou = px / r;
    let disque = 1.0 - smoothstep(1.0 - flou, 1.0 + flou * 0.5, l);
    if (disque <= 0.0) {
        return vec4<f32>(0.0);
    }
    let z = sqrt(max(1.0 - dot(q, q), 0.0));
    // Sur la sphere : x vers l'est de la Lune, y vers son nord, z vers nous.
    let n = vec3<f32>(q, z);
    let grain = textureSampleLevel(bruits, repete, n * 0.7, 0.0);
    var sombre = 0.0;
    var mers = MERS;
    for (var k = 0; k < 14; k += 1) {
        let c = mers[k] * vec4<f32>(PI / 180.0, PI / 180.0, PI / 180.0, 1.0);
        let a = acos(clamp(dot(n, vec3<f32>(cos(c.y) * sin(c.x), sin(c.y), cos(c.y) * cos(c.x))), -1.0, 1.0));
        sombre = max(sombre, c.w * (1.0 - smoothstep(c.z * 0.75, c.z * 1.12, a + (grain.g - 0.5) * 0.12)));
    }
    let tycho = acos(clamp(dot(n, vec3<f32>(-0.139, -0.684, 0.716)), -1.0, 1.0));
    let sol = mix(1.0, 0.55, sombre) * (0.88 + 0.24 * grain.b) + 0.25 * exp(-tycho * tycho * 90.0);
    let eclaire = dot(droite * n.x + haut * n.y - m * n.z, hu.soleil.xyz);
    // Une poussiere sombre renvoie autant du bord que du centre ; et la Terre eclaire un peu sa nuit.
    let jour = smoothstep(0.0, 0.12, eclaire) * (0.75 + 0.25 * max(eclaire, 0.0));
    let rouge = mix(vec3<f32>(1.0, 0.98, 0.94), vec3<f32>(0.30, 0.07, 0.02), hu.ambiant.w);
    return vec4<f32>(sol * (jour * rouge + vec3<f32>(0.006, 0.007, 0.009) * hu.ciel.z), disque);
}

// La Voie lactee : le disque vu par la tranche, le bulbe vers le Sagittaire, et la bande de poussiere qui la fend.
fn voie_lactee(d: vec3<f32>) -> vec3<f32> {
    let g = hu.galaxie_x.xyz * d.x + hu.galaxie_y.xyz * d.y + hu.galaxie_z.xyz * d.z;
    let b = asin(clamp(g.z, -1.0, 1.0)) * 57.2958;
    let l = atan2(g.y, g.x) * 57.2958;
    let n = textureSampleLevel(bruits, repete, g * 0.9, 0.0);
    let f = textureSampleLevel(bruits, repete, g * 2.3 + vec3<f32>(0.3), 0.0);
    let bulbe = exp(-(l * l) / 700.0 - b * b / 130.0);
    let disque = exp(-abs(b) / (5.0 + 3.0 * n.r)) * (0.40 + 0.45 * exp(-(l * l) / 6000.0) + 0.25 * exp(-(l - 80.0) * (l - 80.0) / 500.0));
    let y = b - 1.5 - 3.0 * (n.g - 0.5);
    let rift = exp(-y * y / (4.0 + 26.0 * n.b * f.r)) * smoothstep(0.15, 0.55, f.r) * (1.0 - smoothstep(60.0, 120.0, abs(l - 20.0)));
    let clarte = (disque * (0.55 + 0.8 * f.g) + 0.9 * bulbe) * (1.0 - 0.8 * rift);
    return clarte * mix(vec3<f32>(0.75, 0.85, 1.0), vec3<f32>(1.0, 0.86, 0.68), clamp(bulbe * 1.5, 0.0, 1.0));
}

// L'arc-en-ciel : une averse en face du soleil renvoie chaque couleur sous son angle (Descartes) ; le second arc, plus pale, les a dans l'autre
// sens, et le ciel est plus sombre entre les deux.
fn arc_en_ciel(d: vec3<f32>) -> vec3<f32> {
    let s = hu.soleil.xyz;
    let a = acos(clamp(-dot(d, s), -1.0, 1.0)) * 57.2958;
    if (hu.haut.w < 0.01 || a > 58.0) {
        return vec3<f32>(0.0);
    }
    let p = (vec3<f32>(a) - vec3<f32>(42.2, 41.4, 40.6)) / 0.45;
    let q = (vec3<f32>(a) - vec3<f32>(50.7, 51.8, 53.2)) / 0.75;
    let gouttes = exp(-0.5 * p * p) + 0.10 * (1.0 - smoothstep(vec3<f32>(-1.0), vec3<f32>(1.0), p)) + 0.35 * exp(-0.5 * q * q) + 0.03 * smoothstep(vec3<f32>(-1.0), vec3<f32>(1.0), q);
    // Le rideau de pluie va du sol aux nuages ; les nuages, eux, cachent un peu le soleil.
    let rideau = smoothstep(-0.02, 0.01, d.y + sin(creux())) * (1.0 - smoothstep(0.55, 0.75, d.y));
    return traverse(max(hu.soleil.w, 0.0), s.y) * hu.ciel.w * gouttes * (0.10 * hu.haut.w * rideau * (1.0 - smoothstep(0.90, 1.0, hu.derive.w)));
}

fn hasard_pixel(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fs_air(i: AV) -> @location(0) vec4<f32> {
    let d = normalize(i.d);
    // La hauteur au-dessus de l'horizon vrai, qui baisse quand on monte.
    let e = asin(clamp(d.y, -1.0, 1.0)) + creux();
    let px = length(fwidth(d));
    let v = voute_en(d);
    var l = v.rgb;
    let h = max(hu.soleil.w, 0.0);
    if (e > -0.02) {
        let passe = passage(h, d.y);
        // Le soleil : trente-deux minutes d'arc, plus sombre au bord, et ce qu'il eblouit autour de lui.
        let s = hu.soleil.xyz;
        let au = dot(d, s);
        let la_lune = lune(d, px);
        if (au > 0.9) {
            let a = length(cross(d, s));
            let r = 0.004652;
            let x = min(a / r, 1.0);
            let disque = (1.0 - smoothstep(r - px, r + px * 0.5, a)) * (1.0 - 0.6 * (1.0 - sqrt(1.0 - x * x))) * (1.0 - la_lune.a);
            l += passe * disque * min(14700.0 * expo(), 3.0e5);
            let g = a * 57.2958;
            // (Hors de l'air, il n'y a plus que l'oeil pour l'etaler.)
            l += traverse(h, s.y) * hu.ciel.w * mix(0.08 * exp(-0.3 * g), 0.5, exp(-h / AIR_H)) / (g * g + 0.5) * min(expo(), 60.0) * smoothstep(0.43, 0.2, a);
            // La couronne, quand la lune le cache tout entier.
            l += vec3<f32>(0.9, 0.95, 1.0) * smoothstep(0.985, 1.0, 1.0 - hu.ciel.w) * 1.4 * exp(-max(a / r - 1.0, 0.0) * 1.3) * (1.0 - la_lune.a);
        }
        // La lune de la nuit eblouirait : l'oeil la regarde avec sa propre ouverture.
        l = l + la_lune.rgb * la_lune.a * passe * min(0.06 * expo(), 2.2);
        let nuit = hu.ciel.z;
        if (nuit > 0.01) {
            l += voie_lactee(d) * 0.030 * nuit * nuit * passe * (1.0 - la_lune.a);
        }
        l += arc_en_ciel(d) * expo();
    }
    // Tout pres, sous la mer et rien derriere : le fond n'est pas charge, l'eau translucide se pose sur du sombre.
    if (e < 0.0 && hu.soleil.w > 0.0 && hu.soleil.w < -d.y * (f32(hu.chunk.z) * 16.0 + 40.0)) {
        return vec4<f32>(hu.vus[0].rgb * vec3<f32>(0.4, 0.6, 0.7) * lumiere(hu.soleil.y), 0.0);
    }
    // Plus loin, ce qui n'est pas encore arrive est une mer vue de biais : elle renvoie le ciel, un peu au-dessus de l'horizon.
    if (e < 0.0) {
        l += voute_en(normalize(vec3<f32>(d.x, 0.16 - d.y, d.z))).rgb * (0.02 + 0.5 * pow(1.0 + max(e, -1.0), 12.0)) * v.a;
    }
    // L'air luit un peu, meme la nuit ; et un grain d'un demi-ton casse les bandes.
    let fond = vec3<f32>(0.010, 0.014, 0.030) * (1.0 - v.a) * (1.0 - min(l, vec3<f32>(1.0)));
    let vu = ecran(l) + fond + (hasard_pixel(i.pos.xy) - 0.5) / 255.0;
    return vec4<f32>(select(vu, vu_dans_l_eau(vu, dans_l_eau(d * 1e6, 1e6)), u.vent.w > 0.0), 0.0);
}

// ---- Les nuages.
const TUILE: f32 = 6144.0;
const EXTINCTION: f32 = 0.04;
// Jusqu'ou ils ont du volume ; au-dela, une nappe.
const VOLUME: f32 = 42000.0;

fn en_espace(p: vec3<f32>) -> vec3<f32> {
    return hu.espace_x.xyz * p.x + hu.espace_y.xyz * p.y + hu.espace_z.xyz * p.z;
}

// Le bruit, de `l` metres de periode, comme un pixel le voit de `t` metres : la ou il n'en distingue plus rien, sa moyenne.
fn bruit_vu(q: vec3<f32>, l: f32, t: f32) -> vec4<f32> {
    let lod = log2(max(t * 0.288 / l, 1.0));
    return mix(textureSampleLevel(bruits, repete, q / l, min(lod, 3.0)), vec4<f32>(0.5), smoothstep(2.5, 5.0, lod));
}
// La grande forme du bruit, qui change peu d'un kilometre a l'autre.
fn grande(p: vec3<f32>) -> f32 {
    return textureSampleLevel(bruits, repete, (en_espace(p) + hu.derive.xyz) / (TUILE * 8.0), 0.0).r;
}
// De combien ce point est dans le nuage (voir `nuages::densite`).
fn dedans(q: vec3<f32>, g: f32, h: f32, couvert: f32, lod: f32) -> f32 {
    let n = textureSampleLevel(bruits, repete, q / TUILE, lod).r;
    let tas = hu.couche.z;
    let pied = min(h / 0.06, 1.0);
    let t = clamp((h - 0.6) / 0.4, 0.0, 1.0);
    let forme = pied * mix(1.0 - t * t, sqrt(max(1.0 - h * h, 0.0)) * (1.0 - 0.25 * h), tas);
    let c = (0.918 * pow(couvert, 0.667) + 0.25 * pow(couvert, 6.7)) * (1.0 + 0.12 * tas) - 0.25 * max(1.0 - 12.0 * couvert, 0.0);
    return n + (g - 0.5) * 0.5 - 1.0 + c * forme;
}
// Son eau : elle se dilue au bord, dans l'air sec, et grandit en montant.
fn eau_de(d: f32, h: f32) -> f32 {
    let tas = hu.couche.z;
    let x = clamp(d * (2.5 + 3.5 * tas), 0.0, 1.0);
    return x * x * (3.0 - 2.0 * x) * mix(1.0, 0.45 + 0.55 * min(h * 2.5, 1.0), tas);
}
fn densite(p: vec3<f32>, g: f32, h: f32, couvert: f32, lod: f32) -> f32 {
    if (h <= 0.0 || h >= 1.0) {
        return 0.0;
    }
    return eau_de(dedans(en_espace(p) + hu.derive.xyz, g, h, couvert, lod), h);
}
// La meme, et ses bords : ils s'effilochent en bas et bourgeonnent en haut ; de tout pres, plus finement encore.
fn densite_fine(p: vec3<f32>, g: f32, h: f32, couvert: f32, lod: f32, fin: f32, pres: f32) -> f32 {
    if (h <= 0.0 || h >= 1.0) {
        return 0.0;
    }
    let q = en_espace(p) + hu.derive.xyz;
    var d = dedans(q, g, h, couvert, lod);
    let ronge = fin * (0.20 + 0.28 * hu.couche.z);
    if (d <= -0.35 * ronge) {
        return 0.0;
    }
    if (fin > 0.0) {
        let f = textureSampleLevel(bruits, repete, q / (TUILE / 7.0), max(lod - 1.0, 0.0));
        var chou = f.g * 0.60 + f.b * 0.28 + f.a * 0.12 - 0.50;
        if (pres > 0.0) {
            let e = textureSampleLevel(bruits, repete, q / (TUILE / 43.0), 0.0);
            chou += pres * (e.g * 0.65 + e.b * 0.35 - 0.45) * 0.30;
        }
        d += ronge * chou * clamp(h * 10.0 - 1.0, -1.0, 1.0) * clamp(1.15 - d, 0.0, 1.0);
    }
    return eau_de(d, h);
}

struct N {
    l: vec3<f32>, // deja multipliee par son opacite
    passe: f32,
    t: f32,
};

// La lumiere d'un nuage sous une epaisseur `tau` : ce qui y rebondit plusieurs fois va plus loin et dans tous les sens.
fn rebonds(tau: f32, c: f32) -> f32 {
    var s = 0.0;
    var a = 1.0;
    var b = 1.0;
    var g = 0.8;
    for (var k = 0; k < 4; k += 1) {
        s += a * exp(-tau * b) * mix(phase_hg(c, g), phase_hg(c, -0.3 * b), 0.35);
        a *= 0.62;
        b *= 0.35;
        g *= 0.5;
    }
    return s * 1.05;
}
fn phase_hg(c: f32, g: f32) -> f32 {
    return (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5));
}

// Ce que le soleil (ou la lune) et le ciel donnent aux nuages en ce point de la Terre.
struct Jour {
    astre: vec3<f32>,
    vers: vec3<f32>,
    ciel: vec3<f32>,
};
fn jour_en(p: vec3<f32>, h: f32) -> Jour {
    let n = normalize(p - hu.centre.xyz);
    let ms = dot(n, hu.soleil.xyz);
    let s = traverse(h, ms) * hu.ciel.w;
    let l = traverse(h, dot(n, hu.lune.xyz)) * hu.lune.w;
    var j: Jour;
    j.astre = s;
    j.vers = hu.soleil.xyz;
    if (l.g > s.g) {
        j.astre = l;
        j.vers = hu.lune.xyz;
    }
    // Le ciel d'ici ; au loin, d'apres la hauteur du soleil la-bas.
    let ciel = hu.ambiant.rgb * clamp((deja(h, ms) * hu.ciel.w + 1e-9) / (deja(h, hu.soleil.y) * hu.ciel.w + 1e-9), vec3<f32>(0.0), vec3<f32>(1e6));
    // Il leur vient aussi du sol et des autres nuages : plus gris que le bleu d'en haut.
    j.ciel = mix(vec3<f32>(dot(ciel, vec3<f32>(0.2126, 0.7152, 0.0722))), ciel, 0.6);
    return j;
}

// Le jour qui descend a travers une nappe d'epaisseur optique `tau` : tout le soleil et tout le ciel, melanges, donc gris. Il en passe un
// dixieme sous la pluie, un trentieme sous l'orage (deux flux, g = 0,85) ; un tas en perd la moitie par ses flancs.
fn sous_la_nappe(j: Jour, leve: f32, tau: f32) -> vec3<f32> {
    return (j.astre * max(leve, 0.0) * 0.318 + j.ciel) * (1.0 - 0.5 * hu.couche.z) / (1.0 + 0.11 * tau);
}

fn nuages_bas(d: vec3<f32>, jitter: f32) -> N {
    var r = N(vec3<f32>(0.0), 1.0, 1e12);
    let alt = hu.soleil.w;
    let base = hu.couche.x;
    let sommet = hu.couche.y;
    let bas = coupe(d, base);
    let haut = coupe(d, sommet);
    var a = 0.0;
    var b = 0.0;
    if (alt < base) {
        a = bas.y;
        b = haut.y;
    } else if (alt < sommet) {
        b = select(haut.y, bas.x, bas.x < bas.y && bas.x > 0.0);
    } else {
        if (haut.x >= haut.y || haut.y <= 0.0) {
            return r;
        }
        a = haut.x;
        b = select(haut.y, bas.x, bas.x < bas.y);
    }
    if (b <= a || a > VOLUME) {
        return r;
    }
    let bout = min(b, a + 26000.0);
    let c0 = couverture(d * a, a);
    let c1 = couverture(d * bout, bout);
    if (max(c0, c1) < 0.02) {
        return r;
    }
    let j = jour_en(d * a, mix(base, sommet, 0.5));
    let cs = dot(d, j.vers);
    let leve = dot(normalize(d * a - hu.centre.xyz), j.vers);
    let long = bout - a;
    let pas = i32(clamp(long / 70.0, 22.0, 60.0));
    // De loin dans la couche, des pas plus longs.
    let serre = clamp(1.0 - 4000.0 / long, 0.0, 0.85);
    var avant = 0.0;
    var loin = 0.0;
    var poids = 0.0;
    for (var k = 1; k <= pas; k += 1) {
        let s = f32(k) / f32(pas);
        let fin = long * s * mix(1.0, s, serre);
        let dt = fin - avant;
        let t = a + avant + dt * jitter;
        avant = fin;
        let p = d * t;
        let h = (altitude(p) - base) / (sommet - base);
        let lod = clamp(log2(t / 9000.0), 0.0, 3.0);
        let c = mix(c0, c1, s);
        let g = grande(p);
        let n = densite_fine(p, g, h, c, lod, 1.0 - smoothstep(9000.0, 22000.0, t), 1.0 - smoothstep(1200.0, 4500.0, t));
        if (n <= 0.003) {
            continue;
        }
        // Ce qu'il reste de nuage entre ce point et le soleil.
        var tau = 0.0;
        var l = 0.0;
        for (var m = 0; m < 6; m += 1) {
            let large = 24.0 * exp2(f32(m) * 0.95);
            let q = p + j.vers * (l + large * (0.35 + 0.3 * jitter));
            tau += densite(q, g, (altitude(q) - base) / (sommet - base), c, lod) * large;
            l += large;
        }
        // (Ces six pas font treize cents metres : au-dessus, il y en a autant a proportion.)
        let sur = tau * EXTINCTION * (1.0 - h) * (sommet - base) / 1313.0;
        let epais = sur * sur / (sur * sur + 900.0);
        let eteint = n * EXTINCTION;
        let lum = j.astre * rebonds(tau * EXTINCTION, cs)
            + mix(j.ciel * mix(0.35, 0.95, h) * (1.0 - 0.45 * hu.couche.w), sous_la_nappe(j, leve, sur), epais);
        let reste = exp(-eteint * dt);
        r.l += r.passe * lum * (1.0 - reste);
        loin += r.passe * (1.0 - reste) * t;
        poids += r.passe * (1.0 - reste);
        r.passe *= reste;
        if (r.passe < 0.015) {
            r.passe = 0.0;
            break;
        }
    }
    if (poids > 0.0) {
        r.t = loin / poids;
    }
    // La nappe prend la suite.
    let garde = 1.0 - smoothstep(VOLUME * 0.55, VOLUME, a);
    r.l *= garde;
    r.passe = mix(1.0, r.passe, garde);
    return r;
}

// Les memes, de tres loin ou de l'espace : ce qu'ils couvrent, et leur relief.
fn nappe(d: vec3<f32>) -> N {
    var r = N(vec3<f32>(0.0), 1.0, 1e12);
    let niveau = mix(hu.couche.x, min(hu.couche.y, hu.couche.x + 2500.0), 0.4);
    let c = coupe(d, niveau);
    let t = select(c.x, c.y, hu.soleil.w < niveau);
    let vu = smoothstep(VOLUME * 0.55, VOLUME, t);
    if (c.x >= c.y || t <= 0.0 || t > 5.0e7 || vu <= 0.0) {
        return r;
    }
    let p = d * t;
    let couvert = couverture(p, t);
    let q = en_espace(p) + hu.derive.xyz;
    let lod = clamp(log2(t / 30000.0), 0.0, 3.0);
    // Les vents les etirent et les enroulent.
    let w = bruit_vu(q, 900000.0, t).gbr - 0.5;
    let m = bruit_vu(q + w * 240000.0, 410000.0, t).r * 0.45
        + bruit_vu(q + w * 60000.0, 52000.0, t).r * 0.35
        + textureSampleLevel(bruits, repete, q / TUILE, lod).r * 0.20 * (1.0 - smoothstep(150000.0, 500000.0, t)) + 0.10 * smoothstep(150000.0, 500000.0, t);
    let f = couvert * 1.15 - 1.0 + m * 1.1;
    let alpha = 0.96 * smoothstep(-0.02, 0.40, f) * vu;
    if (alpha < 0.003) {
        return r;
    }
    let j = jour_en(p, niveau);
    let n = normalize(p - hu.centre.xyz);
    let dessus = select(0.0, 1.0, hu.soleil.w > niveau);
    // Au-dessus, le blanc ; au-dessous, d'autant plus gris qu'ils sont epais.
    let epais = smoothstep(0.0, 0.6, f);
    let recu = max(dot(n, j.vers), 0.0) * mix(mix(0.30, 0.10, epais), 0.24 + 0.05 * m, dessus) + 0.03 * clamp(dot(n, j.vers) * 20.0 + 1.0, 0.0, 1.0);
    r.l = (j.astre * recu + j.ciel * 0.7) * alpha;
    r.passe = 1.0 - alpha;
    r.t = t;
    return r;
}

// Les voiles de glace, entre huit et dix kilometres, peignes par le vent.
fn voiles(d: vec3<f32>) -> N {
    var r = N(vec3<f32>(0.0), 1.0, 1e12);
    let c = coupe(d, VOILES);
    let t = select(c.x, c.y, hu.soleil.w < VOILES);
    if (c.x >= c.y || t <= 0.0 || t > 5.0e7) {
        return r;
    }
    let p = d * t;
    let q = en_espace(p) + hu.derive_haut.xyz;
    // Le long du vent, tout s'etire.
    let long = dot(q, hu.jet.xyz);
    let e = q - hu.jet.xyz * long * 0.82;
    let w = bruit_vu(q, 61000.0, t);
    let f = bruit_vu(e + (w.gba - 0.5) * 5200.0, 21000.0, t);
    let g = mix(textureSampleLevel(bruits, repete, (e + (w.bag - 0.5) * 1800.0) / 5300.0, clamp(log2(t / 40000.0), 0.0, 3.0)), vec4<f32>(0.5), smoothstep(2.0e5, 8.0e5, t));
    let couvert = max(couverture(p, t), 0.25) * hu.derive_haut.w;
    let m = w.r * 0.5 + f.r * 0.5 - 1.0 + couvert * 0.95;
    let alpha = 0.55 * smoothstep(0.0, 0.5, m) * (0.35 + 0.65 * mix(f.g, g.g, 0.5) * 1.5) * (1.0 - smoothstep(1.0e6, 4.0e6, t) * 0.6);
    if (alpha < 0.003) {
        return r;
    }
    let j = jour_en(p, VOILES);
    let cs = dot(d, j.vers);
    let n = normalize(p - hu.centre.xyz);
    // Leurs cristaux a six pans ne devient presque rien a moins de vingt-deux degres : un anneau autour de l'astre, rouge en dedans.
    let a = acos(clamp(cs, -1.0, 1.0)) * 57.2958;
    let halo = smoothstep(vec3<f32>(21.2, 21.5, 21.8), vec3<f32>(21.9, 22.3, 22.7), vec3<f32>(a)) * exp(-max(a - 22.2, 0.0) / 2.2) * 0.40;
    r.l = (j.astre * (vec3<f32>(0.06 * clamp(dot(n, j.vers) * 6.0 + 0.5, 0.0, 1.0) + 0.5 * phase_hg(cs, 0.75)) + halo) * 1.6 + j.ciel * 0.9) * alpha;
    r.passe = 1.0 - alpha;
    r.t = t;
    return r;
}

// L'air entre le nuage et l'oeil. `gris` : sa lumiere a l'ombre des nuages d'ici, qui couvrent vingt kilometres, et combien il y est.
fn derriere_l_air(n: N, d: vec3<f32>, v: vec4<f32>, gris: vec4<f32>) -> N {
    var r = n;
    if (n.passe >= 1.0) {
        return r;
    }
    let x = epaisseur(vec3<f32>(0.0), d * n.t);
    let passe = exp(-x * (RAYLEIGH + vec3<f32>(MIE_PERDU * hu.ciel.y * 0.35)));
    let air = mix(v.rgb / max(1.0 - v.a, 0.04), gris.rgb, gris.a * min(20000.0 / max(n.t, 1.0), 1.0));
    r.l = (n.l * expo() * passe + air * (1.0 - passe) * (1.0 - n.passe));
    return r;
}

struct NF {
    @location(0) c: vec4<f32>,
    @location(1) t: f32,
};
// La lumiere des nuages vers ce regard (deja a l'ouverture de l'oeil), ce qui passe entre eux, et leur distance.
fn couches(d: vec3<f32>, jitter: f32) -> NF {
    var o = NF(vec4<f32>(0.0, 0.0, 0.0, 1.0), 1e12);
    // Vers le bas et sous les nuages, le sol est devant.
    let sol = coupe(d, -200.0);
    if (hu.soleil.w < hu.couche.x && d.y < 0.0 && sol.x < sol.y && sol.x > 0.0) {
        return o;
    }
    let v = voute_en(d);
    // Sous un ciel couvert, l'air n'est plus bleu : il n'a que la lumiere des nuages, d'en haut seulement.
    var gris = vec4<f32>(0.0, 0.0, 0.0, a_l_ombre());
    if (gris.a > 0.0) {
        let j = jour_en(vec3<f32>(0.0), hu.soleil.w);
        gris = vec4<f32>(sous_la_nappe(j, j.vers.y, (hu.couche.y - hu.couche.x) * 0.6 * EXTINCTION) * 0.6 * expo(), gris.a);
    }
    var l: array<N, 3>;
    l[0] = derriere_l_air(nuages_bas(d, jitter), d, v, gris);
    l[1] = derriere_l_air(nappe(d), d, v, gris);
    l[2] = derriere_l_air(voiles(d), d, v, gris);
    // D'en haut, les voiles passent devant.
    if (l[2].t < min(l[0].t, l[1].t)) {
        let x = l[0];
        l[0] = l[2];
        l[2] = x;
    }
    for (var k = 0; k < 3; k += 1) {
        o.c = vec4<f32>(o.c.rgb + l[k].l * o.c.a, o.c.a * l[k].passe);
        if (l[k].passe < 0.98) {
            o.t = min(o.t, l[k].t);
        }
    }
    return o;
}
// A part, en plus petit.
@fragment
fn fs_couches(i: PV) -> NF {
    let q = vec2<f32>(i.uv.x * 2.0 - 1.0, 1.0 - i.uv.y * 2.0);
    return couches(normalize(hu.avant.xyz + hu.droite.xyz * q.x + hu.haut.xyz * q.y), hasard_pixel(i.pos.xy));
}
// Tout le ciel d'ici, nuages compris, range comme la voute : ce que l'eau en renvoie, ou que l'on regarde.
@fragment
fn fs_reflets(i: PV) -> @location(0) vec4<f32> {
    let d = de_la_voute(i.uv);
    let v = voute_en(d);
    if (hu.nuages.x < 0.5) {
        return v;
    }
    let n = couches(d, 0.5).c;
    return vec4<f32>(v.rgb * n.a + n.rgb, v.a * n.a);
}

// Les memes, fondus (`voute` est ici leur image nette).
@fragment
fn fs_flou(i: PV) -> @location(0) vec4<f32> {
    let pas = 1.0 / vec2<f32>(textureDimensions(voute));
    var l = vec4<f32>(0.0);
    for (var k = 0; k < 16; k++) {
        let q = i.uv + (vec2<f32>(f32(k % 4), f32(k / 4)) * 2.0 - 3.0) * pas;
        let c = textureSampleLevel(voute, repete, vec2<f32>(q.x, clamp(q.y, pas.y * 0.5, 1.0 - pas.y * 0.5)), 0.0);
        l += vec4<f32>(1.0 - exp(-max(c.rgb, vec3<f32>(0.0))), c.a) / 16.0;
    }
    return vec4<f32>(-log(max(1.0 - l.rgb, vec3<f32>(1e-4))), l.a);
}

struct NV {
    c: vec4<f32>,
    t: f32,
};
// Les nuages faits a part, vers `d`, a leur place dans l'image : leur couleur a l'ecran, leur opacite, et leur distance.
fn nuages_en(uv: vec2<f32>, d: vec3<f32>) -> NV {
    let taille = vec2<f32>(textureDimensions(nuages_faits));
    // Un peu de flou efface le grain des pas.
    let o = 0.6 / taille;
    var c = vec4<f32>(0.0);
    var t = 5.0e7;
    for (var k = 0; k < 4; k++) {
        let q = clamp(uv + o * vec2<f32>(f32(k & 1) * 2.0 - 1.0, f32(k >> 1u) * 2.0 - 1.0), o, 1.0 - o);
        c += textureSampleLevel(nuages_faits, repete, q, 0.0) * 0.25;
        t = min(t, textureLoad(nuages_loin, vec2<i32>(q * taille), 0).r);
    }
    let alpha = 1.0 - c.a;
    // (De l'espace, un pixel couvre plus que ce qui les separe du sol : ils sont toujours devant lui.)
    t *= 1.0 - 0.02 * clamp(hu.soleil.w / 2.0e6, 0.0, 1.0);
    return NV(vec4<f32>(ecran(c.rgb / max(alpha, 0.004) + arc_en_ciel(d) * expo()), alpha), t);
}

struct NO {
    @location(0) c: vec4<f32>,
    @builtin(frag_depth) z: f32,
};
@fragment
fn fs_nuages(i: AV) -> NO {
    let d = normalize(i.d);
    let n = nuages_en(i.uv, d);
    if (n.c.a < 0.004) {
        discard;
    }
    let clip = hu.vp * vec4<f32>(d * n.t, 1.0);
    var r: NO;
    r.c = vec4<f32>(n.c.rgb + (hasard_pixel(i.pos.xy) - 0.5) / 255.0, n.c.a);
    r.z = clamp(clip.z / clip.w, 0.0, 1.0);
    if (u.vent.w > 0.0) {
        r.c.a *= exp(-0.05 * dans_l_eau(d * 1e6, 1e6));
    }
    return r;
}

// L'ombre que les nuages jettent sur ce point du sol (1 : plein soleil).
fn soleil_entre_nuages(p: vec3<f32>, sn: f32) -> f32 {
    let dist = length(p);
    if (hu.nuages.x < 0.5 || sn < 0.04 || dist > 60000.0) {
        return 1.0;
    }
    let base = hu.couche.x;
    let sommet = hu.couche.y;
    let h = altitude(p);
    if (h > base) {
        return 1.0;
    }
    let c = couverture(p, dist);
    var tau = 0.0;
    for (var k = 0; k < 3; k += 1) {
        let f = 0.15 + 0.3 * f32(k);
        let q = p + hu.soleil.xyz * ((mix(base, sommet, f) - h) / max(sn, 0.12));
        tau += densite(q, grande(q), f, c, 0.0) * (sommet - base) * 0.3 / max(sn, 0.12);
    }
    // Ce qui traverse un nuage, rebonds compris (deux flux) : un dixieme seulement sous les plus epais.
    return mix(1.0 / (1.0 + 0.11 * tau * EXTINCTION), 1.0, smoothstep(40000.0, 60000.0, dist));
}
