// ---- Lot S6 du plan de la Terre : l'horizon (voir `horizon.rs`), a la suite de `shader.wgsl`. Tout se calcule dans le
// repere du joueur : l'oeil a l'origine, y vers le haut, un metre par unite.
struct HU {
    vp: mat4x4<f32>,
    plat: mat4x4<f32>,      // du repere du joueur au monde plat de l'affichage (sans curvature : tout pres)
    centre: vec4<f32>,      // le centre de la Terre ; w = son rayon ici
    soleil: vec4<f32>,      // vers le soleil ; w = l'altitude de l'oeil
    chunk: vec4<i32>,       // xy = le chunk de l'oeil, z = la portee des vrais chunks, w = la part (sur mille) des eaux qui se dessinent a part, au-dessus de leur fond
    droite: vec4<f32>,      // les rayons de la vue, pour le ciel : la droite (longue comme le demi-champ), le haut, l'avant
    haut: vec4<f32>,        // w = une averse est tout pres (l'arc-en-ciel)
    avant: vec4<f32>,       // w = 1 pour le globe de la carte du monde : sans l'eclat du soleil sur la mer
    espace_x: vec4<f32>,    // du repere du joueur a l'espace, puis au cube des faces
    espace_y: vec4<f32>,
    espace_z: vec4<f32>,
    cube_x: vec4<f32>,
    cube_y: vec4<f32>,
    cube_z: vec4<f32>,
    temps: vec4<f32>,       // la derive des perturbations (cosinus, sinus), les jours, la part de pluie d'ici
    nuages: vec4<f32>,      // x = 1 s'ils se dessinent, y = le ciel est au moins couvert de tant, z = l'horloge, w = la part cachee du soleil
    lune: vec4<f32>,        // vers la lune ; w = ce qu'elle eclaire (le soleil : 1)
    lune_nord: vec4<f32>,   // son nord ; w = le sinus de son rayon
    galaxie_x: vec4<f32>,   // du repere du joueur a celui de la Voie lactee
    galaxie_y: vec4<f32>,
    galaxie_z: vec4<f32>,
    ciel: vec4<f32>,        // x = l'ouverture de l'oeil, y = la brume, z = la part de la nuit, w = la force du soleil (les eclipses)
    couche: vec4<f32>,      // les nuages : x = leur base, y = leur sommet (m), z = nappe (0) ou tas (1), w = la pluie
    derive: vec4<f32>,      // ou lire leur bruit pour l'oeil (m) ; w = le couvert d'ici
    derive_haut: vec4<f32>, // de meme pour les voiles ; w = leur part
    jet: vec4<f32>,         // d'ou souffle le vent d'altitude, dans l'espace ; w = ce qu'un orage laisse de jour
    ambiant: vec4<f32>,     // la lumiere moyenne du ciel d'ici ; w = la part de la lune dans l'ombre de la Terre
    cyclones: array<vec4<f32>, 8>, // les plus proches, par deux : vers l'oeil, et le rayon de ses vents ; la phase et le sens de ses bandes, leur etalement, s'il est ouvert
    vus: array<vec4<f32>, 256>,    // chaque aspect du sol : sa couleur vue de loin, w = sa tuile
    tuiles: array<vec4<f32>, 256>, // la couleur moyenne de cette tuile, sans la teinte du lieu
};
@group(2) @binding(1) var<uniform> hu: HU;

const AIR_H: f32 = 8000.0;      // l'air s'amincit de moitie tous les 5,5 km
const AIR_HAUT: f32 = 70000.0;  // au-dessus, plus rien
const AIR_LOIN: f32 = 90000.0;  // au niveau de la mer, un relief s'efface aux deux tiers a cette distance

// La pluie ferme la vue.
fn air_loin() -> f32 {
    return AIR_LOIN * 2.0 / (1.0 + hu.ciel.y + 26.0 * u.sky.w);
}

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

// La lumiere du ciel, comme `shade`, avec le jour de la-bas : celle du soleil prend la couleur de l'air qu'elle traverse (voir
// `atmosphere::teinte`).
fn teinte_du_jour(sn: f32) -> vec3<f32> {
    let t = passage(0.0, max(sn, 0.0));
    let c = pow(t / max(max(t.r, t.g), t.b), vec3<f32>(1.0 / 2.2));
    return mix(vec3<f32>(0.62, 0.72, 1.0), mix(vec3<f32>(1.0), c, 0.6), jour_de(sn));
}
fn lumiere(sn: f32) -> vec3<f32> {
    let jour = 0.3 + 0.7 * jour_de(sn) * (1.0 - hu.nuages.w * 0.95);
    var lit = gamma(pow(0.8, 15.0 * (1.0 - jour))) * teinte_du_jour(sn);
    let peak = max(max(lit.r, lit.g), max(lit.b, 0.001));
    lit = mix(lit, lit * (floor(peak * 6.0 + 0.5) / 6.0 / peak), u.look.x);
    return max(lit, vec3<f32>(u.params.w));
}

struct HV {
    @invariant @builtin(position) pos: vec4<f32>,
    @location(0) p: vec3<f32>,
    @location(1) @interpolate(flat) mat: u32,
    @location(2) couleur: vec4<f32>, // w = la part d'eau
    @location(3) n: vec4<f32>,       // la pente, dans les axes du monde plat du lieu ; w = la part de l'air
    @location(4) vue: vec4<f32>,     // vers l'oeil, dans les memes axes ; w = le jour
    @location(5) l: vec3<f32>,       // vers le soleil, de meme
    @location(6) creux: f32,         // la profondeur de l'eau (m) ; de sa surface, moins que zero sous la rive
    @location(7) corail: f32,        // la part de sable de corail dans son fond
    @location(9) arbre: vec3<f32>,   // la part des arbres, celle de ceux qui perdent leurs feuilles, et celle de l'herbe
    @location(8) rive: vec2<f32>,    // entre une eau et sa rive : la part du fond dans la couleur du sol, et combien d'eau il a sur lui (m)
};

// Deux aspects et la part du premier.
fn aspect(m: vec4<u32>) -> vec4<f32> {
    let k = f32(m.z) / 255.0;
    let c = mix(hu.vus[m.y].rgb, hu.vus[m.x].rgb, k);
    return vec4<f32>(c, mix(f32(m.y < 2u), f32(m.x < 2u), k));
}

// Le premier aspect d'un milieu (`milieu::ASPECTS`) : pour chacun, son sol, puis ses arbres ; et celui de la neige.
const ASPECTS: u32 = 40u;
const DERNIER: u32 = 152u;
const NEIGE: u32 = 6u;
// L'herbe toute fanee (`feuillage::PAILLE`).
const PAILLE = vec3<f32>(0.690, 0.627, 0.400);
fn arbres_de(m: vec4<u32>) -> vec3<f32> {
    let milieu = vec2<f32>(m.xy >= vec2<u32>(ASPECTS)) * vec2<f32>(m.xy < vec2<u32>(DERNIER));
    let bois = vec2<f32>((m.xy - ASPECTS) % 2u);
    let a = milieu * bois;
    let h = milieu - a;
    return mix(vec3<f32>(a.y, a.y * hu.tuiles[m.y].w, h.y), vec3<f32>(a.x, a.x * hu.tuiles[m.x].w, h.x), f32(m.z) / 255.0);
}
// Ce que la saison fait de ce lieu (voir `horizon::saisons`) : la neige au sol (0, un sol nu ; 1, tout blanc ; au-dela, d'autant plus
// epaisse), la part des arbres nus, celle des arbres roux, et celle de l'herbe fanee.
fn saison_de(p: vec3<f32>) -> vec4<f32> {
    let v = normalize(p - hu.centre.xyz);
    let e = hu.espace_x.xyz * v.x + hu.espace_y.xyz * v.y + hu.espace_z.xyz * v.z;
    let q = vec2<f32>(atan2(e.y, e.x) / 6.2831853 + 0.5 + 0.5 / 180.0, (45.5 - asin(clamp(e.z, -1.0, 1.0)) * 28.64789) / 182.0);
    let y = textureSampleLevel(saisons, repete, q, 0.0) * 8160.0 - 1000.0;
    let sec = textureSampleLevel(saisons, repete, q + vec2<f32>(0.0, 0.5), 0.0).xy;
    let h = altitude(p);
    // (Le gel gagne l'herbe sur neuf degres, donc sur quatorze cents metres : voir `feuillage::herbe`.)
    let gel = smoothstep(-700.0, 700.0, h - sec.x * 8160.0 + 1000.0) * f32(sec.x < 0.99);
    return vec4<f32>(max(h - y.x, 0.0) / max(y.y - y.x, 16.0), smoothstep(y.z - 150.0, y.z + 150.0, h), smoothstep(y.w - 150.0, y.w + 150.0, h), 1.0 - (1.0 - gel) * (1.0 - sec.y));
}

// La profondeur de l'eau en ce point (voir `planete::horizon::Donnees`) ; la ou on ne la sait pas, on n'en voit pas le fond.
fn creux_de(m: vec4<u32>) -> f32 {
    if (m.x < 2u && m.z >= 254u && m.y > 1u) {
        return f32(m.y - 2u) * 0.5;
    }
    return select(0.0, 80.0, m.x < 2u || m.y < 2u);
}
// Son fond est-il de sable de corail, ou cette rive ?
const CORAIL: u32 = 36u;
fn corail_de(m: vec4<u32>) -> f32 {
    return f32(m.x < 2u && m.z == 254u || m.x == CORAIL);
}
// Ce qui vient de sous la surface d'une eau lointaine : son fond, tant qu'elle n'est pas profonde, et sa propre couleur. (De vraies
// lumieres.) `cv` : le cosinus de l'angle ou on la voit.
fn dessous_de_loin(creux: f32, corail: f32, cv: f32, jour: vec3<f32>) -> vec3<f32> {
    let eau = hu.vus[0].rgb;
    let boit = EAU_BOIT + vec3<f32>(0.06, 0.14, 0.34) * charge_de_l_eau(eau / u.eau.rgb);
    let s = creux / sqrt(1.0 - (1.0 - cv * cv) * 0.5627);
    // Du sable, mouille.
    let fond = pow(mix(hu.vus[4].rgb, hu.vus[CORAIL].rgb, corail) * jour, GAMMA) * 0.62;
    return mix(pow(eau * jour, GAMMA), fond, exp(-boit * (s + 0.8 * creux)));
}

struct SV {
    @location(0) pos: vec3<f32>,
    @location(1) hausse: f32,
    @location(2) n0: vec4<f32>,
    @location(3) n1: vec4<f32>,
    @location(4) mats: vec4<u32>,
    @location(5) ix: vec4<f32>,
    @location(6) iy: vec4<f32>,
    @location(7) iz: vec4<f32>,
    @location(8) io: vec4<f32>, // xy = de quand a quand le sommet rejoint la tuile du dessous ; z = la profondeur des jupes ; w = de combien la tuile est abaissee (moins que zero : c'est une copie, pour fermer les jours)
    @location(9) mats_gros: vec4<u32>,
    @location(10) eau: vec4<i32>, // la surface des eaux et leur fond, en demi-metres (voir `horizon::nappe`), ici puis pour la tuile du dessus
};
// Le sol et le fond des eaux ; ou (`mer`) leur surface, un plan qui passe sous la rive : le sol le perce la ou il en sort.
fn au_loin(s: SV, mer: bool) -> HV {
    var o: HV;
    let coin = vec3<f32>(s.ix.w, s.iy.w, s.iz.w);
    let tourne = mat3x3<f32>(s.ix.xyz, s.iy.xyz, s.iz.xyz);
    var p = coin + tourne * s.pos;
    let d0 = length(p);
    let k = clamp((d0 - s.io.x) / max(s.io.y - s.io.x, 1.0), 0.0, 1.0);
    let haut = normalize(p - hu.centre.xyz);
    o.couleur = mix(aspect(s.mats), aspect(s.mats_gros), k);
    o.mat = select(s.mats.x, s.mats.y, s.mats.z < 128u);
    o.corail = mix(corail_de(s.mats), corail_de(s.mats_gros), k);
    o.arbre = mix(arbres_de(s.mats), arbres_de(s.mats_gros), k);
    let eau = mix(vec2<f32>(s.eau.xy), vec2<f32>(s.eau.zw), k) * 0.5;
    let mouille = mix(f32(s.eau.y < 0), f32(s.eau.w < 0), k);
    // L'eau s'arrete un huitieme de bloc plus bas, comme de pres.
    var de = s.hausse * k - abs(s.io.w);
    o.rive = vec2<f32>(0.0, eau.x - eau.y);
    if (mer) {
        o.creux = eau.x - eau.y;
        o.couleur.w = mouille;
        // (De haut, le sol reprend sa place et sa couleur : elle passe un rien au-dessus.)
        de += eau.x - 0.125 + 0.3 * smoothstep(1500.0, 3000.0, hu.soleil.w);
    } else {
        let part = f32(hu.chunk.w) / 1000.0;
        o.creux = mix(creux_de(s.mats), creux_de(s.mats_gros), k);
        de += eau.y * part - 0.125 * o.couleur.w - s.n0.w * s.io.z;
        if (s.io.w < 0.0 && mouille > 0.5) {
            de = s.hausse * k + eau.y - 2.0;
        }
        if (mouille > 0.5 && (part > 0.5 || s.io.w < 0.0)) {
            // Du sable.
            o.mat = select(4u, CORAIL, o.corail > 0.5);
            o.couleur = vec4<f32>(hu.vus[o.mat].rgb, 0.0);
            o.rive.x = 1.0;
        }
    }
    p += haut * de;
    o.pos = hu.vp * vec4<f32>(p, 1.0);
    o.p = p;
    let n = normalize(mix(s.n0.xyz, s.n1.xyz, k));
    // Les axes du lieu : le haut, et ceux de la tuile couches dessus.
    let ax = normalize(tourne[0] - haut * dot(tourne[0], haut));
    let az = cross(ax, haut);
    let v = -normalize(p);
    let sn = dot(haut, hu.soleil.xyz);
    o.vue = vec4<f32>(dot(v, ax), dot(v, haut), dot(v, az), sn);
    o.l = vec3<f32>(dot(hu.soleil.xyz, ax), sn, dot(hu.soleil.xyz, az));
    o.n = vec4<f32>(n, 1.0 - exp(-epaisseur(vec3<f32>(0.0), p) / air_loin()));
    return o;
}
@vertex
fn vs_horizon(s: SV) -> HV {
    return au_loin(s, false);
}
@vertex
fn vs_mer(s: SV) -> HV {
    return au_loin(s, true);
}

// La texture d'un bloc, repetee tous les metres dans le plan `q`, ou sa couleur moyenne au loin.
fn grain(m: u32, q: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let tuile = u32(hu.vus[m].w);
    let o = vec2<f32>(f32(tuile % 32u) / 32.0, f32(tuile / 32u) / 32.0);
    let inset = 0.5 / atlas_size() * 32.0;
    return tex_d(o + clamp(fract(q), vec2<f32>(inset), vec2<f32>(1.0 - inset)) / 32.0, dx / 32.0, dy / 32.0).rgb;
}

// Les vrais blocs sont la : l'horizon s'efface.
fn bloc_ici(plat: vec2<f32>, dist: f32) -> bool {
    if (dist > 4096.0) {
        return false;
    }
    let c = vec2<i32>(floor(plat / 16.0));
    let d = abs(c - hu.chunk.xy);
    return max(d.x, d.y) <= hu.chunk.z && textureLoad(near_grid, c & vec2<i32>(511), 0).r > 0.5 && textureLoad(fades, c & vec2<i32>(511), 0).r > 0.999;
}

// De meme pour l'eau, a un pixel et demi pres : entre les deux surfaces, aucun jour ne doit percer.
fn eau_ici(plat: vec2<f32>, dist: f32, dx: vec2<f32>, dy: vec2<f32>) -> bool {
    if (!bloc_ici(plat, dist)) {
        return false;
    }
    let f = fract(plat / 16.0);
    if (all(min(f, 1.0 - f) * 16.0 > (abs(dx) + abs(dy)) * 1.5)) {
        return true;
    }
    return bloc_ici(plat + dx * 1.5, dist) && bloc_ici(plat - dx * 1.5, dist) && bloc_ici(plat + dy * 1.5, dist) && bloc_ici(plat - dy * 1.5, dist);
}

@fragment
fn fs_horizon(i: HV) -> @location(0) vec4<f32> {
    let dist = length(i.p);
    let plat = (hu.plat * vec4<f32>(i.p, 1.0)).xyz;
    let dx = dpdx(plat);
    let dy = dpdy(plat);
    var ici = bloc_ici(plat.xz, dist);
    if (ici && i.couleur.w > 0.5) {
        ici = eau_ici(plat.xz, dist, dx.xz, dy.xz);
    }
    // (Un `discard` n'arrete pas toutes les cartes : sans `else`, tout ce que cachent les vrais blocs serait calcule quand meme.)
    var vu = vec4<f32>(0.0);
    if (ici) {
        discard;
    } else {
        vu = sol_de_loin(i, dist, plat, dx, dy);
    }
    return vu;
}
// Cette facette est-elle a plat (1) ou debout (0) ?
fn d_aplomb(dx: vec3<f32>, dy: vec3<f32>) -> f32 {
    let f = cross(dx, dy);
    return abs(f.y) / max(length(f), 1e-12);
}
fn sol_de_loin(i: HV, dist: f32, plat: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec4<f32> {
    let n = normalize(i.n.xyz);
    let v = normalize(i.vue.xyz);
    let l = i.l;
    let sn = i.vue.w;
    // Une pente de blocs, c'est du dessus et du flanc : chacun compte pour ce qu'on en voit, avec son ombrage.
    let vu = max(vec3<f32>(abs(n.x) * abs(v.x), n.y * max(v.y, 0.0), abs(n.z) * abs(v.z)), vec3<f32>(0.0, 1e-4, 0.0));
    let part = vu / (vu.x + vu.y + vu.z);
    let clair = vec3<f32>(select(190.0, 214.0, n.x > 0.0), 255.0, select(154.0, 178.0, n.z > 0.0)) / 255.0;
    // Une face tournee loin du soleil est a l'ombre, comme de pres.
    let au_soleil = vec3<f32>(f32(l.x * n.x > 0.0), f32(l.y > 0.0), f32(l.z * n.z > 0.0));
    let ombre = u.fx.z * 0.5 * (1.0 - au_soleil) * rebond(i.couleur.rgb);
    // Les ombres des coins, au pied de chaque marche : ce qu'elles otent en moyenne aux flancs et aux dessus, selon la
    // hauteur des marches.
    let raide = length(n.xz) / max(n.y, 0.05);
    let coins = 0.5 * u.look.y * vec3<f32>(0.66 / max(raide, 1.0), 0.33 * min(raide, 1.0), 0.66 / max(raide, 1.0));
    let k = dot(part, clair * (1.0 - ombre) * (1.0 - coins * mix(vec3<f32>(1.0), vec3<f32>(0.35), au_soleil * u.light.w)));
    let teinte = teinte_du_jour(sn);
    // L'ombre des nuages court sur le relief.
    let clairiere = soleil_entre_nuages(i.p, sn);
    let eau = clamp(i.couleur.w, 0.0, 1.0);
    var base = i.couleur.rgb;
    var mat = i.mat;
    if (i.rive.x > 0.002) {
        let sable = mix(hu.vus[4].rgb, hu.vus[CORAIL].rgb, i.corail);
        // Rien ne tient sur une paroi : la gorge d'une chute est de roche nue.
        let paroi = 1.0 - smoothstep(0.55, 0.8, d_aplomb(dx, dy));
        mat = select(mat, 2u, paroi > 0.5 && i.rive.x > 0.5);
        let fond = mix(sable, 0.5 * (hu.vus[2].rgb + hu.vus[22].rgb), paroi);
        if (i.rive.x < 0.998) {
            // Le sable du fond ne remonte pas sur toute la rive : juste un peu plus haut que l'eau.
            let sec = clamp((base - sable * i.rive.x) / (1.0 - i.rive.x), vec3<f32>(0.0), vec3<f32>(1.0));
            base = mix(fond, sec, smoothstep(0.0, 0.6, -i.rive.y));
        } else {
            base = fond;
        }
    }
    // Les feuilles roussissent, puis tombent : restent les branches, et le sol entre elles. La neige : sur les dessus, et, epaisse, sur les
    // marches qu'elle comble ; une pente raide la laisse glisser, et un arbre n'en porte que sur sa tete.
    let sec = (1.0 - eau) * (1.0 - i.rive.x);
    let saison = saison_de(i.p);
    let nu = i.arbre.y * saison.y * sec;
    base = mix(base, PAILLE, i.arbre.z * saison.w * sec);
    base = mix(base, vec3<f32>(0.62, 0.43, 0.20), i.arbre.y * saison.z * (1.0 - saison.y) * 0.75 * sec);
    base = mix(base, vec3<f32>(0.37, 0.32, 0.27), nu * 0.85);
    let neige = saison.x * (1.0 - smoothstep(1.0, 3.5, raide)) * sec;
    if (neige > 0.0) {
        let dessus = min(neige * mix(1.0, 0.5, i.arbre.x - nu), 1.0) * (1.0 - 0.55 * nu);
        let flancs = clamp(neige * 0.25, 0.0, 1.0) * (1.0 - i.arbre.x);
        let blanc = mix(flancs, dessus, part.y);
        base = mix(base, hu.vus[NEIGE].rgb, blanc);
        mat = select(mat, NEIGE, blanc > 0.5);
    }
    if (eau > 0.0) {
        base += eau * (pow(dessous_de_loin(i.creux, i.corail, max(v.y, 0.0), vec3<f32>(1.0)), 1.0 / GAMMA) - hu.vus[0].rgb);
    }
    // (L'eau renvoie surtout le ciel : elle s'y voit moins.)
    let lit = lumiere(sn) * mix(mix(0.62, 0.80, eau), 1.0, clairiere) * hu.jet.w;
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
        let g = grain(mat, q, qx, qy) / max(hu.tuiles[mat].rgb, vec3<f32>(0.02));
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
        mer += teinte * pow(max(dot(reflect(-l, w), v), 0.0), large) * mix(1.6, 0.45, clamp(dist / 3000.0, 0.0, 1.0)) * clamp(sn * 6.0, 0.0, 1.0) * reflets * clairiere * (1.0 - hu.avant.w);
        col = mix(col, mer, eau);
    }
    var vue = mix(col, couleur_de_l_air(i.p), i.n.w);
    // (Le globe de la carte, lui, se regarde sans air.)
    let tout_l_air = smoothstep(6000.0, 20000.0, hu.soleil.w) * (1.0 - hu.avant.w);
    if (tout_l_air > 0.0) {
        vue = mix(vue, sous_tout_l_air(col, i.p), tout_l_air);
    }
    return vec4<f32>(select(vue, vu_dans_l_eau(vue, dans_l_eau(i.p, dist)), u.vent.w > 0.0), 0.0);
}

// La mer et les lacs, repris une fois la scene dessinee : ils en renvoient les rives et les nuages, comme l'eau des blocs (`eau_vue`). De
// haut, ou rien de la scene ne s'y voit plus, le dessin de `fs_horizon` suffit.
@fragment
fn fs_mer(i: HV) -> @location(0) vec4<f32> {
    // (Sur la rive, elle s'amincit.)
    let eau = smoothstep(0.0, 0.4, i.creux) * f32(i.couleur.w > 0.002) * (1.0 - smoothstep(3000.0, 6000.0, hu.soleil.w));
    let dist = length(i.p);
    let plat = (hu.plat * vec4<f32>(i.p, 1.0)).xyz;
    let dx = dpdx(plat);
    let dy = dpdy(plat);
    var vu = vec4<f32>(0.0);
    if (eau < 0.01 || eau_ici(plat.xz, dist, dx.xz, dy.xz)) {
        discard;
    } else {
        vu = vec4<f32>(mer_de_loin(i, dist, plat, dx.xz, dy.xz, 1.0 - smoothstep(0.80, 0.96, d_aplomb(dx, dy))), eau);
        // Les nuages sont deja dessines : ceux qui passent devant elle la couvrent encore.
        if (hu.nuages.x > 0.5 && hu.soleil.w > hu.couche.x) {
            let n = nuages_en(i.pos.xy / vec2<f32>(textureDimensions(scene_depth)), normalize(i.p));
            vu = vec4<f32>(mix(vu.rgb, n.c.rgb, n.c.a * f32(n.t < dist)), eau);
        }
    }
    return vu;
}
fn mer_de_loin(i: HV, dist: f32, plat: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>, tombe: f32) -> vec3<f32> {
    let haut = normalize(i.p - hu.centre.xyz);
    let sn = i.vue.w;
    let r = rides(plat.xz, dx, dy, 1.0, 0, 16);
    // Les axes du monde plat, dans le repere du joueur.
    let ax = vec3<f32>(hu.plat[0].x, hu.plat[1].x, hu.plat[2].x);
    let az = vec3<f32>(hu.plat[0].z, hu.plat[1].z, hu.plat[2].z);
    let w0 = normalize(haut - ax * r.x - az * r.y);
    let clairiere = soleil_entre_nuages(i.p, sn);
    let corps = dessous_de_loin(i.creux, i.corail, max(dot(haut, -i.p) / dist, 0.0), lumiere(sn) * mix(0.62, 1.0, clairiere) * hu.jet.w);
    // Ses rayons droits : ce qu'il en reste derriere les nuages.
    let droits = exp(-(1.0 / max(clairiere, 1e-3) - 1.0) / 0.11);
    let eclat = pow(teinte_du_jour(sn), GAMMA) * clamp((sn - 0.02) * 4.0, 0.0, 1.0) * droits * (1.0 - hu.nuages.w) * hu.jet.w;
    let col = surface_de_l_eau(hu.vp, i.p, -i.p / dist, dist, haut, w0, r.z, corps, hu.soleil.xyz, eclat, false, 1.0);
    let blanc = vec3<f32>(0.90, 0.94, 0.97) * lumiere(sn) * mix(0.62, 1.0, clairiere) * hu.jet.w;
    var mousse = mix(col, blanc, moutons(plat.xz, sqrt(length(dx) * length(dy)) * 1.2, 1.0) * 0.85);
    if (tombe > 0.0) {
        // Une chute, d'une marche a l'autre du relief : blanche, en paquets qui descendent.
        let pas = max(length(dx), length(dy));
        let long = normalize(dx + dy + vec2<f32>(1e-6, 0.0));
        let x = plat.x * 0.94 + plat.z * select(0.77, -0.77, abs(long.x * 0.94 + long.y * 0.77) < 0.5);
        let y = plat.y + u.cam.w * 12.0;
        let net = 1.0 - smoothstep(vec2<f32>(0.35), vec2<f32>(1.1), pas * vec2<f32>(0.9, 0.2));
        let paquets = mix(0.5, bruit_plat(vec2<f32>(x * 0.9, y * 0.16)), net.x) + mix(0.5, bruit_plat(vec2<f32>(x * 0.2 + 60.0, y * 0.05)), net.y);
        mousse = mix(mousse, blanc * (0.66 + 0.26 * paquets), tombe * 0.94);
    }
    return mix(mousse, couleur_de_l_air(i.p), i.n.w);
}

// ---- Le ciel, du sol a l'espace : l'air que traverse le regard, et derriere lui le noir et les etoiles.
struct AV {
    @builtin(position) pos: vec4<f32>,
    @location(0) d: vec3<f32>,
    @location(1) uv: vec2<f32>,
};
@vertex
fn vs_air(@builtin(vertex_index) k: u32) -> AV {
    let q = vec2<f32>(f32(i32(k & 1u) * 4 - 1), f32(i32(k >> 1u) * 4 - 1));
    var o: AV;
    o.pos = vec4<f32>(q, 0.0, 1.0);
    o.d = hu.avant.xyz + hu.droite.xyz * q.x + hu.haut.xyz * q.y;
    o.uv = vec2<f32>(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
    return o;
}

const VOILES: f32 = 9500.0;
const RAYON: f32 = 6371007.0;

// La place des nuages est celle des perturbations de `shared::planete::climat`, au meme calcul : ils sont serres la ou il pleut.
fn hasard(x: i32, y: i32, z: i32, graine: u32) -> f32 {
    var h = graine ^ (bitcast<u32>(x) * 0x85EBCA6Bu) ^ (bitcast<u32>(y) * 0xC2B2AE35u) ^ (bitcast<u32>(z) * 0x27D4EB2Fu);
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    h ^= h >> 12u;
    h *= 0x297A2D39u;
    h ^= h >> 15u;
    return f32(h & 0xFFFFu) / 32767.5 - 1.0;
}

// `shared::util::noise3`.
fn bruit(p: vec3<f32>, graine: u32) -> f32 {
    let f = floor(p);
    let i = vec3<i32>(f);
    var t = p - f;
    t = t * t * (3.0 - 2.0 * t);
    let a = mix(hasard(i.x, i.y, i.z, graine), hasard(i.x + 1, i.y, i.z, graine), t.x);
    let b = mix(hasard(i.x, i.y + 1, i.z, graine), hasard(i.x + 1, i.y + 1, i.z, graine), t.x);
    let c = mix(hasard(i.x, i.y, i.z + 1, graine), hasard(i.x + 1, i.y, i.z + 1, graine), t.x);
    let e = mix(hasard(i.x, i.y + 1, i.z + 1, graine), hasard(i.x + 1, i.y + 1, i.z + 1, graine), t.x);
    return mix(mix(a, b, t.y), mix(c, e, t.y), t.z);
}

// Les vrais cyclones du moment (voir `air::cyclone`) : une nappe pleine autour du mur, deux bras en spirale, et l'oeil clair.
fn tourbillons(e: vec3<f32>, ailleurs: f32) -> f32 {
    var c = ailleurs;
    for (var k = 0; k < 8; k += 2) {
        let o = hu.cyclones[k];
        let s = hu.cyclones[k + 1];
        let vers = dot(e, o.xyz);
        if (o.w <= 0.0 || vers < 0.95) {
            continue;
        }
        let dehors = e - o.xyz * vers;
        let x = atan2(length(dehors), vers) * RAYON / o.w;
        let q = x * s.z;
        if (q > 11.0) {
            continue;
        }
        let est = normalize(vec3<f32>(-e.y, e.x, 1e-6));
        let bande = sin(atan2(dot(dehors, cross(e, est)), dot(dehors, est)) * 2.0 * s.y + log(max(x, 0.3)) * 5.0 - s.x);
        let n = clamp((8.0 - q) / 3.0 + 0.8 * bande * clamp((q - 2.0) / 3.0, 0.0, 1.0), 0.0, 1.0);
        c = mix(max(c, n), 0.0, s.w * (1.0 - smoothstep(0.34, 0.52, x)));
    }
    return c;
}

// La part du ciel couverte au-dessus de ce point (`climat::temps`) ; `dist` : a quelle distance de l'oeil.
fn couverture(p: vec3<f32>, dist: f32) -> f32 {
    let v = normalize(p - hu.centre.xyz);
    let e = hu.espace_x.xyz * v.x + hu.espace_y.xyz * v.y + hu.espace_z.xyz * v.z;
    let t = hu.temps.z;
    let d = vec3<f32>(e.x * hu.temps.x - e.y * hu.temps.y, e.x * hu.temps.y + e.y * hu.temps.x, e.z);
    let n = bruit(d * (RAYON / 900000.0) + 100.0 + t * 0.42, 0xC1E1u) * 0.75 + bruit(d * (RAYON / 170000.0) + vec3<f32>(300.0 + t * 1.9, 300.0 - t * 1.3, 300.0 + t), 0xC1E2u) * 0.35;
    // Le rang de cette valeur : presque celui d'une loi de Gauss.
    let z = n / 0.305;
    let rang = 1.0 / (1.0 + exp(-1.5976 * z - 0.07056 * z * z * z));
    // D'ordinaire : beaucoup de pluie a l'equateur, peu vers 25 degres, assez vers 55. Pres de soi, ce qu'en dit le climat.
    let l = abs(asin(clamp(e.z, -1.0, 1.0))) * 57.2958;
    let ailleurs = 0.03 + 0.24 * exp(-l * l / 110.0) + 0.17 * exp(-(l - 57.0) * (l - 57.0) / 420.0);
    let pres = 1.0 - smoothstep(60000.0, 900000.0, dist);
    let part = mix(ailleurs, hu.temps.w, pres);
    let c = tourbillons(e, clamp(1.0 - max(rang - part * 0.9, 0.0) / (0.12 + part * 1.6), 0.0, 1.0));
    return mix(c, max(hu.derive.w, hu.nuages.y), 1.0 - smoothstep(15000.0, 60000.0, dist));
}

// Ou le rayon coupe la sphere a l'altitude `h` : ses deux distances (la premiere plus grande que la seconde : jamais).
fn coupe(d: vec3<f32>, h: f32) -> vec2<f32> {
    let alt = hu.soleil.w;
    let b = (hu.centre.w + alt) * d.y;
    let c = (alt - h) * (2.0 * hu.centre.w + alt + h);
    let q = b * b - c;
    if (q <= 0.0) {
        return vec2<f32>(1.0, 0.0);
    }
    let s = -(b + select(-1.0, 1.0, b >= 0.0) * sqrt(q));
    let o = c / s;
    return vec2<f32>(min(s, o), max(s, o));
}
