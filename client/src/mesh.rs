//! Calcul de la lumiere et construction du maillage d'un chunk.
use crate::atlas::tile_uv;
use crate::gfx::{MeshData, Vtx};
use crate::lumiere::Light;
use shared::blocks::*;
use shared::chunk::{idx, Chunk, H};
use std::collections::HashMap;

/// Largeur de la zone de travail : le chunk et ses 8 voisins.
pub const P: usize = 48;
pub const LAYER: usize = P * P;

/// (normale, 4 coins) par face. Ordre des coins : bas-gauche, bas-droite, haut-droite, haut-gauche.
pub const FACES: [([i32; 3], [[f32; 3]; 4]); 6] = [
    ([1, 0, 0], [[1., 0., 1.], [1., 0., 0.], [1., 1., 0.], [1., 1., 1.]]),
    ([-1, 0, 0], [[0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.]]),
    ([0, 1, 0], [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]]),
    ([0, -1, 0], [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]]),
    ([0, 0, 1], [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]]),
    ([0, 0, -1], [[1., 0., 0.], [0., 0., 0.], [0., 1., 0.], [1., 1., 0.]]),
];
pub const UVS: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
/// L'ombrage de chaque face (+x, -x, +y, -y, +z, -z) : la lumiere vient d'en haut, un peu du sud-est ; chaque flanc a
/// sa propre valeur, et les aretes d'un bloc se lisent mieux.
pub const SHADE: [u8; 6] = [214, 190, 255, 120, 178, 154];
/// Retrait des UV pour eviter de deborder sur la tuile voisine.
pub const INSET: f32 = 0.0004;

/// L'eau telle qu'elle est (voir `eau_vue`) : le jour la traverse, et c'est l'image qui dit ce qu'elle en retient, couleur par couleur.
/// Sinon (Parametres > Textures > Eau), elle l'arrete peu a peu, de la meme facon pour toutes.
pub static EAU_CLAIRE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Ce qu'un bloc arrete de lumiere (0 a 15), pour l'oeil.
pub fn opacite(b: B) -> u8 {
    if b == WATER && EAU_CLAIRE.load(std::sync::atomic::Ordering::Relaxed) { 0 } else { opacity(b) }
}

fn flood(light: &mut [u8], bl: &[B], q: &mut Vec<u32>) {
    // n° 88 de l'audit Horizon : par seaux de niveau, du plus clair au plus sombre : chaque case ne se propage
    // qu'une fois, a sa lumiere definitive (une file simple repropageait une case chaque fois qu'elle s'eclairait plus).
    let table = shared::blocks::light_table().unwrap_or(&[]);
    let mut buckets: [Vec<u32>; 16] = Default::default();
    for &i in q.iter() {
        let l = light[i as usize].min(15);
        if l > 1 {
            buckets[l as usize].push(i);
        }
    }
    for lvl in (2..=15usize).rev() {
        let cur = std::mem::take(&mut buckets[lvl]);
        for &i in &cur {
            let i = i as usize;
            if light[i] as usize != lvl {
                continue;
            }
            let (x, z, y) = (i % P, (i / P) % P, i / LAYER);
            let mut visit = |n: usize| {
                let b = bl[n];
                let op = match table.get(b as usize) {
                    Some(&f) if !shared::mods::is_mod_block(b) && b != WATER => f & 15,
                    _ => opacite(b),
                };
                if op < 15 {
                    let nl = (lvl as u8).saturating_sub(1 + op);
                    if nl > light[n] {
                        light[n] = nl;
                        if nl > 1 {
                            buckets[nl as usize].push(n as u32);
                        }
                    }
                }
            };
            if x > 0 {
                visit(i - 1);
            }
            if x < P - 1 {
                visit(i + 1);
            }
            if z > 0 {
                visit(i - P);
            }
            if z < P - 1 {
                visit(i + P);
            }
            if y > 0 {
                visit(i - LAYER);
            }
            if y < H - 1 {
                visit(i + LAYER);
            }
        }
    }
}

/// G29 : le lissage de la lumiere (Options > Lissage de la lumiere) ; sans lui, chaque face prend la lumiere de la
/// case devant elle, sans ombre aux coins.
pub static SMOOTH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// G29 : le rayon du melange des biomes, de 0 (aucun) a 7 (Options > Melange des biomes) ; 2 par defaut.
pub static BLEND: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

/// La marque des sommets du terrain dans `light.z` (sur 255) : le shader y lit qu'il s'agit d'un bloc (pour son
/// relief), puis, par pas de `AO_STEP`, combien de blocs pleins entourent le coin (ses ombres de coin).
pub const TERRAIN: u8 = 10;
pub const AO_STEP: u8 = 25;

/// Variantes des blocs (Parametres > Textures) : les textures sans sens (terre, pierre, sable, herbe vue de dessus,
/// minerais, feuillages...) tournent et se retournent d'un bloc a l'autre, selon sa position : un sol ne montre plus le
/// meme motif repete a l'identique.
pub static VARIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Des touffes d'herbe en volume sur les blocs d'herbe a l'air libre (Parametres > Textures).
pub static TUFTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Les vitres et les shoji voisins se raccordent (Parametres > Textures).
pub static CONNECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// n° 10 de l'audit : feuilles decoupees (comme Minecraft « fancy ») ; sans elles, le feuillage est dessine plein et
/// les faces entre deux feuilles, de toutes especes, ne sont pas faites (bien moins de triangles en foret).
pub static CUT_LEAVES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Les faces entre deux feuilles decoupees, comme le « leafCulling » d'Horizon : `LEAVES_ALL` les dessine toutes
/// (son defaut, le feuillage « fancy » de Minecraft) ; `LEAVES_HIDDEN` retire celles qu'on ne verrait qu'a travers
/// deux couches de feuilles (la feuille d'en face a une feuille ou un bloc plein derriere elle) : une couronne vue du
/// dehors reste la meme ; `LEAVES_HOLLOW` (le notre depuis le debut) retire toutes celles entre deux feuilles de la
/// meme espece.
pub static LEAF_FACES: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(LEAVES_HOLLOW);
pub const LEAVES_ALL: u8 = 0;
#[cfg(test)]
pub const LEAVES_HIDDEN: u8 = 1;
pub const LEAVES_HOLLOW: u8 = 2;

/// La marque d'une vitre raccordee dans `light.w` : 16 + les cotes raccordes (1 a droite, 2 en bas de sa tuile).
pub const GLASS_MARK: u8 = 16;

/// Les tuiles qui peuvent tourner : leur dessin n'a ni haut ni bas.
pub(crate) fn turnable(tile: shared::blocks::Tile) -> bool {
    static SET: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let set = SET.get_or_init(|| {
        let mut tiles = vec![
            t::GRASS_TOP, t::DIRT, t::STONE, t::SAND, t::GRAVEL, t::BEDROCK, t::SNOW, t::OBSIDIAN, t::MOSS, t::ABYSS_ROCK, t::ZENITH_STONE,
            t::COAL_ORE, t::IRON_ORE, t::GOLD_ORE, t::DIAMOND_ORE, t::VOLT_ORE, t::VOLT_ORE_LIT, t::VOLT_ORE_LIT_SLATE, t::COPPER_ORE,
            t::SLATE_COPPER_ORE, t::GUNJO_ORE, t::SLATE_GUNJO_ORE,
        ];
        for e in 0..10 {
            tiles.push(shared::woods::tile_of(e, shared::woods::T_LEAVES));
        }
        let mut set = vec![false; tiles.iter().copied().max().unwrap_or(0) as usize + 1];
        for t in tiles {
            set[t as usize] = true;
        }
        set
    });
    set.get(tile as usize).copied().unwrap_or(false)
}

/// La variante d'une face (0 a 7, voir `quad_r`) : la meme pour une position et une face donnees.
fn variant(x: i32, y: i32, z: i32, f: usize) -> usize {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D) ^ (f as u32).wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    ((h ^ (h >> 12)) & 7) as usize
}

/// Le jour d'une case. La lave et le petrole n'emplissent pas la leur : ce qui les touche voit l'air au-dessus d'eux, et non la nuit d'un bloc
/// plein.
fn ciel_en(bl: &[B], sky: &[u8], i: usize) -> u8 {
    if matches!(bl[i], LAVA | shared::liquide::BRUT) && i + LAYER < sky.len() { sky[i + LAYER] } else { sky[i] }
}

/// Lumiere lissee d'un coin de face : moyenne des cellules ouvertes autour (un mur ne fait pas la nuit a son pied : ce qu'il cache du ciel,
/// ce sont les ombres de coin qui le disent) ; et la marque
/// du terrain avec le nombre de blocs pleins autour du coin (0 a 3), pour les ombres de coin du shader.
#[allow(clippy::too_many_arguments)]
fn corner(bl: &[B], sky: &[u8], blk: &[u8], x: i32, y: i32, z: i32, n: [i32; 3], c: [f32; 3]) -> (u8, u8, u8) {
    let mut t = [0usize; 2];
    let mut k = 0;
    for a in 0..3 {
        if n[a] == 0 {
            t[k] = a;
            k += 1;
        }
    }
    let base = [x + n[0], y + n[1], z + n[2]];
    if !SMOOTH.load(std::sync::atomic::Ordering::Relaxed) {
        if base[1] < 0 {
            return (0, 0, TERRAIN);
        }
        if base[1] >= H as i32 {
            return (255, 0, TERRAIN);
        }
        let i = (base[1] as usize * P + base[2] as usize) * P + base[0] as usize;
        return (sky[i].min(15) * 17, blk[i].min(15) * 17, TERRAIN);
    }
    let o1 = if c[t[0]] > 0.5 { 1 } else { -1 };
    let o2 = if c[t[1]] > 0.5 { 1 } else { -1 };
    let (mut s, mut b) = (0u32, 0u32);
    let mut samp = |d1: i32, d2: i32| -> bool {
        let mut p = base;
        p[t[0]] += d1;
        p[t[1]] += d2;
        if p[1] < 0 {
            return true;
        }
        if p[1] >= H as i32 {
            s += 15;
            return false;
        }
        let i = (p[1] as usize * P + p[2] as usize) * P + p[0] as usize;
        if opaque(bl[i]) {
            return true;
        }
        s += ciel_en(bl, sky, i) as u32;
        b += blk[i] as u32;
        false
    };
    let a0 = samp(0, 0);
    let a1 = samp(o1, 0);
    let a2 = samp(0, o2);
    let a3 = if !(a1 && a2) { samp(o1, o2) } else { true };
    let occ = a1 as u8 + a2 as u8 + a3 as u8;
    let ouvertes = (3 - occ as u32 + !a0 as u32).max(1);
    // (Par quarts de niveau : une face compacte n'en garde pas plus fin, voir `faces`.)
    let moyenne = |x: u32| (((x * 4 + ouvertes / 2) / ouvertes * 17) >> 2) as u8;
    (moyenne(s), moyenne(b), TERRAIN + occ * AO_STEP)
}

fn quad(v: &mut Vec<Vtx>, i: &mut Vec<u32>, pos: [[f32; 3]; 4], tile: shared::blocks::Tile, color: [[u8; 4]; 4], light: [[u8; 4]; 4]) {
    quad_r(v, i, pos, tile, 0, color, light);
}

/// Un corail ou un eventail (dans l'eau ou a sec ; voir `shared::sango`) : le corail en croix ; l'eventail au sol en
/// deux plans qui s'evasent ; au mur, un plan qui part du mur en montant.
#[allow(clippy::too_many_arguments)]
fn coral(v: &mut Vec<Vtx>, i: &mut Vec<u32>, w: [f32; 3], c: shared::sango::Coral, haut: f32, light: [u8; 4]) {
    use shared::sango::{block, Form};
    let tl = tile(block(c.form, c.color, c.dead), 0, 0);
    let [wx, wy, wz] = w;
    match (c.form, c.wall) {
        (Form::Fan, Some(d)) => {
            let o = shared::signal::DIRS4[d as usize & 3];
            let (ox, oz) = (o[0] as f32, o[2] as f32);
            let (ux, uz) = (oz, ox);
            let (cx, cz) = (wx + 0.5 - 0.5 * ox, wz + 0.5 - 0.5 * oz);
            let pos = [
                [cx - 0.5 * ux, wy + 0.25, cz - 0.5 * uz],
                [cx + 0.5 * ux, wy + 0.25, cz + 0.5 * uz],
                [cx + 0.5 * ux + 0.85 * ox, wy + 0.75, cz + 0.5 * uz + 0.85 * oz],
                [cx - 0.5 * ux + 0.85 * ox, wy + 0.75, cz - 0.5 * uz + 0.85 * oz],
            ];
            quad(v, i, pos, tl, [[255; 4]; 4], [light; 4]);
        }
        (Form::Fan, None) => {
            for (dx, dz) in [(1.0f32, 1.0f32), (1.0, -1.0)] {
                let (cx, cz) = (wx + 0.5, wz + 0.5);
                let (a, b) = (0.3, 0.45);
                let pos = [
                    [cx - a * dx, wy, cz - a * dz],
                    [cx + a * dx, wy, cz + a * dz],
                    [cx + b * dx, wy + 0.6, cz + b * dz],
                    [cx - b * dx, wy + 0.6, cz - b * dz],
                ];
                quad(v, i, pos, tl, [[255; 4]; 4], [light; 4]);
            }
        }
        _ => {
            for (p0, p1) in [((0.15, 0.15), (0.85, 0.85)), ((0.15, 0.85), (0.85, 0.15))] {
                let pos = [[wx + p0.0, wy, wz + p0.1], [wx + p1.0, wy, wz + p1.1], [wx + p1.0, wy + haut, wz + p1.1], [wx + p0.0, wy + haut, wz + p0.1]];
                quad(v, i, pos, tl, [[255; 4]; 4], [light; 4]);
            }
        }
    }
}

/// Une torche a la facon des jeux de blocs : un baton de 2 x 10 x 2 seiziemes, ses flancs lisent les colonnes 7 et 8
/// de sa tuile (lignes 6 a 16), son dessus la flamme (lignes 6 et 7). Au sol, debout au milieu ; contre un mur
/// (`attach` : la direction du mur), son pied a 3,5 seiziemes du bas contre le mur, penchee de 22,5 degres vers le
/// dehors (comme la torche murale de Minecraft).
fn torch(v: &mut Vec<Vtx>, i: &mut Vec<u32>, w: [f32; 3], attach: [i32; 3], tl: shared::blocks::Tile, light: [u8; 4]) {
    let [wx, wy, wz] = w;
    let (base, out, up, side) = if attach[1] == 0 {
        let a = [attach[0] as f32, 0.0, attach[2] as f32];
        let (c, s) = (22.5f32.to_radians().cos(), 22.5f32.to_radians().sin());
        // Vers le dehors (a l'oppose du mur) et vers le haut, penches ensemble.
        let o = [-a[0], 0.0, -a[2]];
        let up = [o[0] * s, c, o[2] * s];
        let out = [o[0] * c, -s, o[2] * c];
        let side = [a[2], 0.0, -a[0]];
        ([wx + 0.5 + a[0] * 0.5, wy + 3.5 / 16.0, wz + 0.5 + a[2] * 0.5], out, up, side)
    } else {
        ([wx + 0.5, wy, wz + 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    };
    // Le repere doit rester direct (x, y, z) pour que les faces restent tournees vers l'exterieur.
    let cross = [out[1] * up[2] - out[2] * up[1], out[2] * up[0] - out[0] * up[2], out[0] * up[1] - out[1] * up[0]];
    let side = if cross[0] * side[0] + cross[2] * side[2] + cross[1] * side[1] < 0.0 { [-side[0], -side[1], -side[2]] } else { side };
    let (u0, v0) = tile_uv(tl);
    let px = 1.0 / 16.0 / 32.0;
    for (f, (_, corners)) in FACES.iter().enumerate() {
        let b = v.len() as u32;
        for c in corners {
            let l = [(c[0] * 2.0 - 1.0) / 16.0, c[1] * 10.0 / 16.0, (c[2] * 2.0 - 1.0) / 16.0];
            let pos = [
                base[0] + out[0] * l[0] + up[0] * l[1] + side[0] * l[2],
                base[1] + out[1] * l[0] + up[1] * l[1] + side[1] * l[2],
                base[2] + out[2] * l[0] + up[2] * l[1] + side[2] * l[2],
            ];
            // Comme `cuboid` : chaque face lit la partie de la tuile qu'elle recouvre, en points de 16.
            let q = [c[0] as f32, c[1] as f32, c[2] as f32];
            let (tu, tv) = match f {
                0 => (1.0 - q[2], 1.0 - q[1]),
                1 => (q[2], 1.0 - q[1]),
                4 => (q[0], 1.0 - q[1]),
                5 => (1.0 - q[0], 1.0 - q[1]),
                _ => (q[0], q[2]),
            };
            let (gu, gv) = match f {
                2 => (7.0 + tu * 2.0, 6.0 + tv * 2.0),
                3 => (7.0 + tu * 2.0, 14.0 + tv * 2.0),
                _ => (7.0 + tu * 2.0, 6.0 + tv * 10.0),
            };
            // Un rien en dedans du bord des points (pas de bavure du pixel voisin).
            let (gu, gv) = (gu.clamp(7.02, 8.98), gv.clamp(6.02, 15.98));
            let sd = SHADE[f];
            v.push(Vtx { pos, uv: [u0 + gu * px, v0 + gv * px], color: [sd, sd, sd, 255], light, tint: crate::gfx::NO_TINT });
        }
        i.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}

/// Quart de tour a donner a une texture dessinee « vers +X » pour qu'elle pointe vers DIRS4[k].
const TURN: [usize; 4] = [0, 2, 1, 3];

/// Comme `quad`, la texture tournee de `rot` quarts de tour.
#[allow(clippy::too_many_arguments)]
fn quad_r(v: &mut Vec<Vtx>, i: &mut Vec<u32>, pos: [[f32; 3]; 4], tile: shared::blocks::Tile, rot: usize, color: [[u8; 4]; 4], light: [[u8; 4]; 4]) {
    let (u0, v0) = tile_uv(tile);
    let s = 1.0 / 32.0 - 2.0 * INSET;
    let base = v.len() as u32;
    for k in 0..4 {
        // `rot` de 4 a 7 : la meme rotation, la tuile retournee de gauche a droite (les variantes des blocs).
        let mut c = UVS[(k + rot) % 4];
        if rot & 4 != 0 {
            c[0] = 1.0 - c[0];
        }
        v.push(Vtx {
            pos: pos[k],
            uv: [u0 + INSET + c[0] * s, v0 + INSET + c[1] * s],
            color: color[k],
            light: light[k],
            tint: crate::gfx::NO_TINT,
        });
    }
    i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Un plan qui ne montre qu'une partie de sa tuile : `part` = (gauche, haut, largeur, hauteur), en fraction de tuile.
/// Sert aux petites pieces en croix (la meche et la flamme d'une bougie), dessinees a la meme echelle que les blocs.
fn quad_part(v: &mut Vec<Vtx>, i: &mut Vec<u32>, pos: [[f32; 3]; 4], tile: shared::blocks::Tile, part: [f32; 4], light: [u8; 4]) {
    let (u0, v0) = tile_uv(tile);
    let base = v.len() as u32;
    for k in 0..4 {
        v.push(Vtx { pos: pos[k], uv: [u0 + (part[0] + UVS[k][0] * part[2]) / 32.0, v0 + (part[1] + UVS[k][1] * part[3]) / 32.0], color: [255; 4], light, tint: crate::gfx::NO_TINT });
    }
    i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// La marge autour du petit dessin d'une meche ou d'une flamme, dans le coin de sa tuile (un pixel de texture).
pub const CORNER: f32 = 1.0 / 32.0;

/// Boite alignee sur les axes, de `mn` a `mx` dans le bloc pose en `o`. Chaque face lit la partie
/// de sa tuile qu'elle recouvre ; `rot` tourne la texture du dessus.
#[allow(clippy::too_many_arguments)]
/// G43 : les rectangles de l'atlas que `cuboid` donne aux six faces d'une boite (sans tour), pour la dessiner a
/// part, tournee : le coin 3 de chaque face (en haut a gauche), puis le coin 1 (en bas a droite).
pub fn face_rects(tiles: [shared::blocks::Tile; 6], mn: [f32; 3], mx: [f32; 3]) -> [[f32; 4]; 6] {
    let s = 1.0 / 32.0 - 2.0 * INSET;
    std::array::from_fn(|f| {
        let (u0, v0) = tile_uv(tiles[f]);
        let at = |c: [f32; 3]| {
            let q = [mn[0] + c[0] * (mx[0] - mn[0]), mn[1] + c[1] * (mx[1] - mn[1]), mn[2] + c[2] * (mx[2] - mn[2])];
            let (tu, tv): (f32, f32) = match f {
                0 => (1.0 - q[2], 1.0 - q[1]),
                1 => (q[2], 1.0 - q[1]),
                2 => (q[0], q[2]),
                3 => (q[0], 1.0 - q[2]),
                4 => (q[0], 1.0 - q[1]),
                _ => (1.0 - q[0], 1.0 - q[1]),
            };
            [u0 + INSET + tu.clamp(0.0, 1.0) * s, v0 + INSET + tv.clamp(0.0, 1.0) * s]
        };
        let (a, b) = (at(FACES[f].1[3]), at(FACES[f].1[1]));
        [a[0], a[1], b[0], b[1]]
    })
}

fn cuboid(v: &mut Vec<Vtx>, i: &mut Vec<u32>, o: [f32; 3], mn: [f32; 3], mx: [f32; 3], tiles: [shared::blocks::Tile; 6], rot: usize, light: [u8; 4]) {
    let s = 1.0 / 32.0 - 2.0 * INSET;
    for (f, (_, corners)) in FACES.iter().enumerate() {
        let (u0, v0) = tile_uv(tiles[f]);
        let base = v.len() as u32;
        for c in corners {
            let q = [mn[0] + c[0] * (mx[0] - mn[0]), mn[1] + c[1] * (mx[1] - mn[1]), mn[2] + c[2] * (mx[2] - mn[2])];
            let (mut tu, mut tv) = match f {
                0 => (1.0 - q[2], 1.0 - q[1]),
                1 => (q[2], 1.0 - q[1]),
                2 => (q[0], q[2]),
                3 => (q[0], 1.0 - q[2]),
                4 => (q[0], 1.0 - q[1]),
                _ => (1.0 - q[0], 1.0 - q[1]),
            };
            if f == 2 {
                for _ in 0..rot {
                    (tu, tv) = (tv, 1.0 - tu);
                }
            }
            let sd = SHADE[f];
            v.push(Vtx {
                pos: [o[0] + q[0], o[1] + q[1], o[2] + q[2]],
                uv: [u0 + INSET + tu.clamp(0.0, 1.0) * s, v0 + INSET + tv.clamp(0.0, 1.0) * s],
                color: [sd, sd, sd, 255],
                light,
                tint: crate::gfx::NO_TINT,
            });
        }
        i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Construit le maillage du chunk (cx, cz). Renvoie None tant qu'un voisin manque. (Le jeu passe par
/// `mesh_sections` ; les essais, par ici.)
#[cfg(test)]
pub fn mesh_chunk<C: std::borrow::Borrow<Chunk>>(chunks: &HashMap<(i32, i32), C>, cx: i32, cz: i32, tint: Option<&Tints>) -> Option<MeshData> {
    mesh_sections(chunks, cx, cz, tint, None, ALL_SECTIONS)
}

/// Toutes les tranches d'un chunk, une par bit.
pub const ALL_SECTIONS: u32 = (1 << crate::gfx::SECTIONS) - 1;

/// Le maillage des tranches `mask` du chunk (n° 90) : les autres restent vides (leurs marques se suivent).
/// `kept` : la lumiere gardee des neuf chunks (n° 82 et 85), dans l'ordre (dz + 1) * 3 + dx + 1 ; elle n'est alors
/// pas recalculee, et le maillage ne la rend pas (`light` vide). Sans elle, elle est calculee de zero sur toute la
/// hauteur.
pub fn mesh_sections<C: std::borrow::Borrow<Chunk>>(chunks: &HashMap<(i32, i32), C>, cx: i32, cz: i32, tint: Option<&Tints>, kept: Option<[&Light; 9]>, mask: u32) -> Option<MeshData> {
    // Les grandes grilles de travail (pres de 4 Mo par chunk) restent d'un maillage a l'autre, dans chaque fil :
    // elles ne sont plus allouees ni remises a zero en entier a chaque fois.
    thread_local! {
        static GRILLES: std::cell::RefCell<Grilles> = std::cell::RefCell::new(Grilles::default());
    }
    let mut g = GRILLES.with(|g| std::mem::take(&mut *g.borrow_mut()));
    let out = mesh_with(&mut g, chunks, cx, cz, tint, kept, mask);
    GRILLES.with(|cell| *cell.borrow_mut() = g);
    out
}

/// Les grilles de travail d'un maillage.
#[derive(Default)]
struct Grilles {
    bl: Vec<B>,
    me: Vec<u8>,
    sky: Vec<u8>,
    blk: Vec<u8>,
    tops: Vec<usize>,
    q: Vec<u32>,
    /// Lot C5 : le toit de chaque colonne de la grille (monde cubique), la premiere couche en plein ciel ; vide : aucun.
    toits: Vec<usize>,
}

fn mesh_with<C: std::borrow::Borrow<Chunk>>(g: &mut Grilles, chunks: &HashMap<(i32, i32), C>, cx: i32, cz: i32, tint: Option<&Tints>, kept: Option<[&Light; 9]>, mask: u32) -> Option<MeshData> {
    let asked = mask & ALL_SECTIONS;
    if asked == 0 {
        return None;
    }
    // Au-dessus de la plus haute tranche qui n'est pas toute d'air dans les neuf chunks, tout est de l'air : ces
    // couches ne sont ni recopiees ni lues (n° 88 et 90), sauf une tranche d'air au-dessus, que lisent les faces du
    // haut. Le chunk n'y a rien a dessiner, et ses tranches y sont ouvertes de toutes parts.
    let mut used = 0usize;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let c: &Chunk = chunks.get(&(cx + dx, cz + dz))?.borrow();
            if let Some(s) = (0..H / 16).rev().find(|&s| c.b.uniform(s) != Some(AIR)) {
                used = used.max(s + 1);
            }
        }
    }
    let used = if SKIP.load(std::sync::atomic::Ordering::Relaxed) { ((used + 1) * 16).min(H) } else { H };
    let mask = asked & if used >= H { ALL_SECTIONS } else { (1u32 << (used / 16)) - 1 };
    // Les couches a recopier : toutes pour calculer la lumiere, sinon celles des tranches demandees et deux de plus
    // de chaque cote (ce que le maillage d'un bloc lit autour de lui).
    let (ylo, yhi) = if kept.is_none() {
        (0, used)
    } else if mask == 0 {
        (0, 0)
    } else {
        let first = mask.trailing_zeros() as usize;
        let last = 31 - mask.leading_zeros() as usize;
        ((first * 16).saturating_sub(2), ((last + 1) * 16 + 2).min(used))
    };
    // Toutes les cases utiles de `bl` et `me` sont recopiees des neuf chunks ci-dessous : pas besoin de les vider.
    g.bl.resize(LAYER * H, 0);
    g.me.resize(LAYER * H, 0);
    let (bl, me) = (&mut g.bl, &mut g.me);
    // Les cases dont le bloc garde de l'eau (voir `shared::mizu`), rares : par leur indice dans la grande grille.
    let mut wet: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for dz in 0..3usize {
        for dx in 0..3usize {
            let c: &Chunk = chunks.get(&(cx + dx as i32 - 1, cz + dz as i32 - 1))?.borrow();
            for (&k, &a) in &c.art {
                if a & shared::mizu::WET != 0 {
                    let k = k as usize;
                    let (x, z, y) = (k % 16, (k / 16) % 16, k / 256);
                    wet.insert((y * P + dz * 16 + z) * P + dx * 16 + x);
                }
            }
            for y in ylo..yhi {
                for z in 0..16 {
                    let s = idx(0, y, z);
                    let d = (y * P + dz * 16 + z) * P + dx * 16;
                    c.b.copy_to(s, &mut bl[d..d + 16]);
                    c.m.copy_to(s, &mut me[d..d + 16]);
                }
            }
        }
    }

    // Lot C5 : les toits des colonnes d'un monde cubique (au-dessus, le plein ciel).
    g.toits.clear();
    for dz in 0..3usize {
        for dx in 0..3usize {
            let c: &Chunk = chunks.get(&(cx + dx as i32 - 1, cz + dz as i32 - 1))?.borrow();
            if let Some(t) = &c.toit {
                g.toits.resize(LAYER, 0);
                for z in 0..16 {
                    for x in 0..16 {
                        g.toits[(dz * 16 + z) * P + dx * 16 + x] = (t[z * 16 + x].saturating_add(1)).clamp(0, H as i32) as usize;
                    }
                }
            }
        }
    }
    let mut out = MeshData::default();
    if let Some(kept) = kept {
        // La lumiere gardee des neuf chunks, recopiee dans les couches utiles : rien a recalculer.
        g.sky.resize(LAYER * H, 0);
        g.blk.resize(LAYER * H, 0);
        for dz in 0..3usize {
            for dx in 0..3usize {
                let l = kept[dz * 3 + dx];
                if l.is_empty() {
                    return None;
                }
                for y in ylo..yhi {
                    for z in 0..16 {
                        let row = l.row(idx(0, y, z));
                        let d = (y * P + dz * 16 + z) * P + dx * 16;
                        for x in 0..16 {
                            let v = row[x];
                            g.sky[d + x] = v >> 4;
                            g.blk[d + x] = v & 15;
                        }
                    }
                }
            }
        }
    } else {
        light_from_scratch(g, used);
        let mut flat = vec![0u8; 16 * 16 * H];
        for y in 0..H {
            for z in 0..16usize {
                for x in 0..16usize {
                    let i = (y * P + z + 16) * P + x + 16;
                    flat[idx(x, y, z)] = g.sky[i] << 4 | g.blk[i];
                }
            }
        }
        out.light = Light::from_flat(&flat);
    }
    let (bl, me): (&[B], &[u8]) = (&g.bl, &g.me);
    let (sky, blk): (&[u8], &[u8]) = (&g.sky, &g.blk);
    let mut out = mesh_body(out, bl, me, sky, blk, &wet, cx, cz, tint, mask)?;
    // Les tranches d'air laissees de cote : ouvertes de toutes parts.
    for s in 0..crate::gfx::SECTIONS {
        if asked >> s & 1 == 1 && mask >> s & 1 == 0 {
            out.links[s] = (1 << 36) - 1;
        }
    }
    Some(out)
}

/// La lumiere des neuf chunks de `g`, calculee de zero (ciel puis blocs) ; au-dessus de la couche `used`, tout est de
/// l'air (pas recopie dans `g`).
fn light_from_scratch(g: &mut Grilles, used: usize) {
    // Lumiere du ciel : plein jour au-dessus du premier obstacle de chaque colonne.
    g.sky.clear();
    g.sky.resize(LAYER * H, 0);
    g.blk.clear();
    g.blk.resize(LAYER * H, 0);
    g.tops.clear();
    g.tops.resize(LAYER, 0);
    g.q.clear();
    let (bl, me): (&[B], &[u8]) = (&g.bl, &g.me);
    let (sky, blk, tops, q, toits) = (&mut g.sky, &mut g.blk, &mut g.tops, &mut g.q, &g.toits);
    let table = shared::blocks::light_table().unwrap_or(&[]);
    let op = |b: B| match table.get(b as usize) {
        Some(&f) if !shared::mods::is_mod_block(b) && b != WATER => f & 15,
        _ => opacite(b),
    };
    // n° 88 : au-dessus du plus haut bloc qui n'est pas de l'air, tout est de l'air en plein jour, rempli d'un coup ;
    // les colonnes ne se parcourent qu'en dessous, et les lumieres des blocs ne s'y cherchent qu'en dessous.
    let ceiling = (0..used).rev().find(|&y| bl[y * LAYER..(y + 1) * LAYER].iter().any(|&b| b != AIR)).map_or(0, |y| y + 1);
    sky[ceiling * LAYER..].fill(15);
    for z in 0..P {
        for x in 0..P {
            // Sous le toit d'un monde cubique (plus haut que ce qu'on a), pas de ciel.
            let toit = toits.get(z * P + x).copied().unwrap_or(0);
            for y in ceiling.min(H)..toit.min(H) {
                sky[(y * P + z) * P + x] = 0;
            }
            let mut y = ceiling;
            while y > 0 && ceiling >= toit.min(H) {
                let i = ((y - 1) * P + z) * P + x;
                // (Sous son toit, une colonne ne s'eclaire qu'a travers l'eau claire qui le fait.)
                if op(bl[i]) != 0 || y <= toit && bl[i] == AIR {
                    break;
                }
                sky[i] = 15;
                y -= 1;
            }
            tops[z * P + x] = if y < ceiling { y } else { y.max(toit.min(H)) };
        }
    }
    // Seules les cellules eclairees qui bordent une zone d'ombre ont besoin de se propager.
    for z in 0..P {
        for x in 0..P {
            let t = tops[z * P + x];
            let mut hi = t;
            if x > 0 {
                hi = hi.max(tops[z * P + x - 1]);
            }
            if x < P - 1 {
                hi = hi.max(tops[z * P + x + 1]);
            }
            if z > 0 {
                hi = hi.max(tops[(z - 1) * P + x]);
            }
            if z < P - 1 {
                hi = hi.max(tops[(z + 1) * P + x]);
            }
            for y in t..(hi + 1).min(H) {
                q.push(((y * P + z) * P + x) as u32);
            }
        }
    }
    flood(sky, bl, q);

    // Lumiere des blocs.
    q.clear();
    for (i, &b) in bl[..ceiling * LAYER].iter().enumerate() {
        let maybe = match table.get(b as usize) {
            Some(&f) if !shared::mods::is_mod_block(b) => f & shared::blocks::MAY_EMIT != 0,
            _ => true,
        };
        if b != AIR && maybe {
            let e = emit(b, me[i]);
            if e > 0 {
                blk[i] = e;
                q.push(i as u32);
            }
        }
    }
    flood(blk, bl, q);
}

/// Les carres des tranches `mask` du chunk du milieu des grilles.
#[allow(clippy::too_many_arguments)]
fn mesh_body(mut out: MeshData, bl: &[B], me: &[u8], sky: &[u8], blk: &[u8], wet: &std::collections::HashSet<usize>, cx: i32, cz: i32, tint: Option<&Tints>, mask: u32) -> Option<MeshData> {
    // Les faces a une seule face visible d'un bloc qui n'est pas plein et opaque (feuilles, dalles, vitres...) passent
    // de `oi` a `oc` une fois le bloc fini : `oi` ne garde que les blocs sans trou, dessines sans `discard`.
    let mut cut: Option<usize> = None;
    let mut skip = 0;
    // Les pieds des chutes, des qu'on voit de l'eau ; ceux de ce chunk levent des embruns.
    let pieds = std::cell::OnceCell::new();
    let charge = crate::liquides::Charge::default();
    for y in 0..H {
        // Ou commence chaque tranche de 16 couches dans les listes d'indices : la carte graphique ne dessine que
        // les tranches visibles (voir `gfx::ChunkMesh`).
        if y % 16 == 0 {
            cut_out(&mut out, &mut cut);
            out.marks[y / 16] = [out.oi.len() as u32, out.oc.len() as u32, out.oi2.len() as u32, out.ti.len() as u32];
        }
        if mask >> (y / 16) & 1 == 0 {
            continue;
        }
        // n° 91 : une tranche toute d'air, ou pleine et entouree de plein, n'a rien a montrer : sautee en entier.
        if y % 16 == 0 && SKIP.load(std::sync::atomic::Ordering::Relaxed) && section_hidden(bl, wet, y / 16) {
            skip = y + 16;
        }
        if y < skip {
            continue;
        }
        for z in 0..16usize {
            for x in 0..16usize {
                let (px, pz) = (x + 16, z + 16);
                let i = (y * P + pz) * P + px;
                let b = bl[i];
                cut_out(&mut out, &mut cut);
                if b == AIR {
                    continue;
                }
                // n° 91 : un bloc plein entoure de blocs pleins n'a rien a montrer.
                if y > 0 && y + 1 < H && opaque(b) && [i - 1, i + 1, i - P, i + P, i - LAYER, i + LAYER].iter().all(|&j| opaque(bl[j])) && (wet.is_empty() || !wet.contains(&i)) {
                    continue;
                }
                // Les blocs de mods gardent le `discard` : leur texture peut avoir des trous.
                if !opaque(b) || shared::mods::is_mod_block(b) {
                    cut = Some(out.oi.len());
                }
                let m = me[i];
                let (wx, wy, wz) = ((cx * 16 + x as i32) as f32, y as f32, (cz * 16 + z as i32) as f32);
                let glow = emit(b, m) * 17;
                let own = [ciel_en(bl, sky, i) * 17, (blk[i] * 17).max(glow), TERRAIN, 0];
                let sh = shape(b);
                // Un fruit n'est mur qu'a sa saison ; passee, il en reste une brindille.
                let (m, brindille) = if sh == Shape::Cross { tint.map_or((m, None), |t| t.fruit(b, m)) } else { (m, None) };
                let (o0, t0) = (out.ov.len(), out.tv.len());
                // Les feuilles sortent, roussissent et tombent (`planete::feuillage`).
                let saison = tint.and_then(|t| t.feuillage(b, x, y, z));
                // Une plante montre ce qu'elle a a cette saison : ses fleurs, ses feuilles seules, ou des tiges seches ; pas sous un toit.
                let plante = if brindille.is_none() && matches!(sh, Shape::Cross | Shape::Flat) && own[0] >= 10 * 17 { tint.and_then(|t| t.plante(b, m, x, y, z)) } else { None };
                let fanee = if brindille.is_some() { Some(brindille) } else { plante.map(|p| p.0) };
                // L'herbe sous la neige a les flancs blancs.
                let blanc = b == GRASS && y + 1 < H && bl[i + LAYER] == SNOW_LAYER;
                match sh {
                    // La neige au sol : une nappe (voir `neige`).
                    _ if b == SNOW_LAYER => {
                        let l = std::array::from_fn(|k| {
                            let (s, bk, ao) = corner(bl, sky, blk, px as i32, y as i32 - 1, pz as i32, [0, 1, 0], [(k % 2) as f32, 1.0, (k / 2) as f32]);
                            [s, bk.max(glow), ao]
                        });
                        let rot = if VARIED.load(std::sync::atomic::Ordering::Relaxed) { variant(cx * 16 + x as i32, y as i32, cz * 16 + z as i32, 2) & 3 } else { 0 };
                        crate::neige::dessiner(&mut out.ov, &mut out.oi, bl, me, i, [wx, wy, wz], l, rot);
                    }
                    _ if fanee == Some(None) => {}
                    // Une banniere se dessine a chaque image, avec son etoffe qui ondule (voir `nobori`).
                    Shape::None | Shape::Banner | Shape::Sign => {}
                    Shape::Cube if shared::portail::voile(b, m) => {
                        // Voile d'un torii allume, ou d'un portail entre pays : une lame translucide au milieu du cadre.
                        let corners = if m & 1 == 0 { FACES[4].1 } else { FACES[0].1 };
                        let mut pos = [[0f32; 3]; 4];
                        for (n, c) in corners.iter().enumerate() {
                            pos[n] = if m & 1 == 0 { [wx + c[0], wy + c[1], wz + 0.5] } else { [wx + 0.5, wy + c[1], wz + c[2]] };
                        }
                        let glow = [own[0], 200, 0, 0];
                        quad(&mut out.tv, &mut out.ti, pos, shared::portail::tile(b).unwrap_or(t::VEIL), [[255, 255, 255, 200]; 4], [glow; 4]);
                    }
                    Shape::Cube if b == KAMA => {
                        // Kama : quatre pieds, le fond, quatre parois, puis le contenu a (6 + 3 x niveau) / 16.
                        let tiles: [shared::blocks::Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
                        let o = [wx, wy, wz];
                        for (mn, mx) in [
                            ([0.0, 0.0, 0.0], [0.25, 0.1875, 0.25]),
                            ([0.75, 0.0, 0.0], [1.0, 0.1875, 0.25]),
                            ([0.0, 0.0, 0.75], [0.25, 0.1875, 1.0]),
                            ([0.75, 0.0, 0.75], [1.0, 0.1875, 1.0]),
                            ([0.0, 0.1875, 0.0], [1.0, 0.25, 1.0]),
                            ([0.0, 0.25, 0.0], [0.125, 1.0, 1.0]),
                            ([0.875, 0.25, 0.0], [1.0, 1.0, 1.0]),
                            ([0.125, 0.25, 0.0], [0.875, 1.0, 0.125]),
                            ([0.125, 0.25, 0.875], [0.875, 1.0, 1.0]),
                        ] {
                            cuboid(&mut out.ov, &mut out.oi, o, mn, mx, tiles, 0, own);
                        }
                        let level = m & 3;
                        if level > 0 {
                            let h = (6.0 + 3.0 * level as f32) / 16.0;
                            let kind = (m >> 2) & 3;
                            let skin = match kind {
                                1 => t::LAVA,
                                2 => t::SNOW,
                                _ => t::WATER,
                            };
                            let mut pos = [[0f32; 3]; 4];
                            for (k, c) in FACES[2].1.iter().enumerate() {
                                pos[k] = [wx + 0.125 + c[0] * 0.75, wy + h, wz + 0.125 + c[2] * 0.75];
                            }
                            if kind == 0 {
                                quad(&mut out.tv, &mut out.ti, pos, skin, [[255, 255, 255, 190]; 4], [own; 4]);
                            } else {
                                quad(&mut out.ov, &mut out.oi, pos, skin, [[255, 255, 255, 255]; 4], [own; 4]);
                            }
                        }
                    }
                    Shape::Cube if b == CACTUS => {
                        // Cactus : rentre d'un seizieme sur les cotes.
                        let tiles: [shared::blocks::Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
                        cuboid(&mut out.ov, &mut out.oi, [wx, wy, wz], [0.0625, 0.0, 0.0625], [0.9375, 1.0, 0.9375], tiles, 0, own);
                    }
                    Shape::Cube if b == PISTON_HEAD => {
                        // Tete de poussoir : un plateau au bout d'une tige.
                        let face = (m & 7) as usize;
                        let (axis, far) = (face / 2, face % 2 == 0);
                        let (mut mn, mut mx) = ([0.0f32; 3], [1.0f32; 3]);
                        mn[axis] = if far { 0.75 } else { 0.0 };
                        mx[axis] = if far { 1.0 } else { 0.25 };
                        let mut tiles = [t::PISTON_FACE; 6];
                        tiles[face] = tile(b, m, face);
                        cuboid(&mut out.ov, &mut out.oi, [wx, wy, wz], mn, mx, tiles, 0, own);
                        let (mut mn, mut mx) = ([0.375f32; 3], [0.625f32; 3]);
                        mn[axis] = if far { 0.0 } else { 0.25 };
                        mx[axis] = if far { 0.75 } else { 1.0 };
                        cuboid(&mut out.ov, &mut out.oi, [wx, wy, wz], mn, mx, [t::PISTON_ARM; 6], 0, own);
                    }
                    Shape::Thin => {
                        let o = [wx, wy, wz];
                        match b {
                            REPEATER | COMPARATOR => {
                                let mut tiles = [t::SLAB_SIDE; 6];
                                tiles[2] = tile(b, m, 2);
                                let k = (m & 3) as usize;
                                cuboid(&mut out.ov, &mut out.oi, o, [0.0; 3], [1.0, 0.125, 1.0], tiles, TURN[k], own);
                                if b == REPEATER && m & 32 != 0 {
                                    // Verrou : une barre en travers.
                                    let (mn, mx) = if k < 2 { ([0.44, 0.125, 0.12], [0.56, 0.2, 0.88]) } else { ([0.12, 0.125, 0.44], [0.88, 0.2, 0.56]) };
                                    cuboid(&mut out.ov, &mut out.oi, o, mn, mx, [t::BEDROCK; 6], 0, own);
                                }
                            }
                            _ if is_plate(b) => {
                                let down = if matches!(b, LIGHT_PLATE | HEAVY_PLATE) { m & 15 != 0 } else { m & 1 == 1 };
                                let h = if down { 0.03 } else { 0.0625 };
                                cuboid(&mut out.ov, &mut out.oi, o, [0.0625, 0.0, 0.0625], [0.9375, h, 0.9375], [tile(b, m, 0); 6], 0, own);
                            }
                            _ => {
                                // Sceau hanko : petit pave colle a son support, enfonce quand il est presse.
                                let a = shared::signal::attach_of(m);
                                let axis = (0..3).find(|i| a[*i] != 0).unwrap_or(1);
                                let depth = if m & 1 == 1 { 0.0625 } else { 0.125 };
                                let (mut mn, mut mx) = ([0.3125f32, 0.375, 0.3125], [0.6875f32, 0.625, 0.6875]);
                                if axis == 1 {
                                    (mn[2], mx[2]) = (0.375, 0.625);
                                }
                                (mn[axis], mx[axis]) = if a[axis] > 0 { (1.0 - depth, 1.0) } else { (0.0, depth) };
                                let skin = match b {
                                    HOOK => t::HOOK,
                                    // Le sceau de bois, dans les planches de son essence.
                                    _ if shared::woods::is_button(b) || b == shared::tsuika::SUMI_BUTTON => tile(b, m, 0),
                                    _ => t::BUTTON,
                                };
                                cuboid(&mut out.ov, &mut out.oi, o, mn, mx, [skin; 6], 0, own);
                            }
                        }
                    }
                    Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Pane | Shape::Ladder | Shape::Vine | Shape::Mat | Shape::Model | Shape::Door | Shape::Trapdoor | Shape::Gate => {
                        // Demi-blocs et marches font de l'ombre a ce qui est dessous : leur case est sombre,
                        // ils prennent la lumiere la plus forte de leurs voisins.
                        let lit = if matches!(sh, Shape::Slab | Shape::Stairs) {
                            let (mut s, mut k) = (sky[i], blk[i]);
                            for d in [1isize, -1, P as isize, -(P as isize), LAYER as isize, -(LAYER as isize)] {
                                let j = i as isize + d;
                                if j >= 0 && (j as usize) < bl.len() && opacity(bl[j as usize]) < 15 {
                                    s = s.max(sky[j as usize]);
                                    k = k.max(blk[j as usize]);
                                }
                            }
                            [s * 17, (k * 17).max(glow), 0, 0]
                        } else {
                            own
                        };
                        // Les voisins de cote, avec leur meta : les clotures s'y relient, les marches y tournent.
                        let near = |dx: i32, dz: i32| {
                            let j = (i as isize + dx as isize + dz as isize * P as isize) as usize;
                            (bl[j], me[j])
                        };
                        let tiles: [shared::blocks::Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
                        let rot = if b == TATAMI { (m & 1) as usize } else { 0 };
                        // G39 : les cloisons shoji, translucides comme les parois.
                        let see = shared::dyes::is_pane(b);
                        // G42 : le couvercle du jūbako est dessine a part, pour s'ouvrir en tournant (voir `lids`).
                        // G43 : la tete posee au sol aussi, pour regarder dans ses seize directions (voir `heads`).
                        let shown = if shared::jubako::is(b) {
                            1
                        } else if shared::dokuro::is(b) && m & shared::dokuro::WALL == 0 {
                            0
                        } else {
                            usize::MAX
                        };
                        for bx in boxes_in(b, m, false, near).into_iter().take(shown) {
                            let (v, ix) = if see { (&mut out.tv, &mut out.ti) } else { (&mut out.ov, &mut out.oi) };
                            cuboid(v, ix, [wx, wy, wz], [bx[0], bx[1], bx[2]], [bx[3], bx[4], bx[5]], tiles, rot, lit);
                        }
                    }
                    // Une piece de l'atelier se dessine a chaque image (`pieces`).
                    Shape::Pod if b == shared::apport::PIECE || shared::ro::bati(b) => {}
                    Shape::Bed | Shape::Candle | Shape::Shelf | Shape::Bamboo | Shape::Bush | Shape::Leaf | Shape::Pod | Shape::MossyMat => {
                        // Futons, nattes et bougies : chaque piece a sa boite et ses tuiles, le dessus tourne dans le
                        // sens du futon ; une meche ou une flamme, deux plans en croix.
                        let rot = if sh == Shape::Bed { top_turns(m & 3) } else { 0 };
                        for (bx, tiles, cross) in parts(b, m) {
                            if !cross {
                                cuboid(&mut out.ov, &mut out.oi, [wx, wy, wz], [bx[0], bx[1], bx[2]], [bx[3], bx[4], bx[5]], tiles, rot, own);
                                continue;
                            }
                            // La flamme brille d'elle-meme.
                            let lit = if tiles[0] == t::CANDLE_FLAME { [own[0], 255, 0, 0] } else { own };
                            // Les feuilles du bambou : deux plans a plat, chacun montre toute sa tuile.
                            let flat = bx[0] == bx[3] || bx[2] == bx[5];
                            let part = if flat { [0.0, 0.0, 1.0, 1.0] } else { [CORNER, CORNER, bx[3] - bx[0], bx[4] - bx[1]] };
                            let planes = [((bx[0], bx[2]), (bx[3], bx[5])), ((bx[0], bx[5]), (bx[3], bx[2]))];
                            for (p0, p1) in planes.into_iter().take(if flat { 1 } else { 2 }) {
                                let pos = [
                                    [wx + p0.0, wy + bx[1], wz + p0.1],
                                    [wx + p1.0, wy + bx[1], wz + p1.1],
                                    [wx + p1.0, wy + bx[4], wz + p1.1],
                                    [wx + p0.0, wy + bx[4], wz + p0.1],
                                ];
                                quad_part(&mut out.ov, &mut out.oi2, pos, tiles[0], part, lit);
                            }
                        }
                    }
                    Shape::Cube | Shape::Fluid => {
                        let fluid = sh == Shape::Fluid;
                        // Une plante qui atteint la surface s'y couche : rien n'en depasse.
                        let pointe = if y + 1 < H && bl[i + LAYER] == WATER { 1.0 } else { 0.8 };
                        // Le kombu se balance dans son eau.
                        if is_kelp(b, m) {
                            for (p0, p1) in [((0.15, 0.15), (0.85, 0.85)), ((0.15, 0.85), (0.85, 0.15))] {
                                let pos = [[wx + p0.0, wy, wz + p0.1], [wx + p1.0, wy, wz + p1.1], [wx + p1.0, wy + pointe, wz + p1.1], [wx + p0.0, wy + pointe, wz + p0.1]];
                                let top = [own[0], own[1], 0, 128];
                                quad(&mut out.ov, &mut out.oi2, pos, t::KOMBU, [[255; 4]; 4], [own, own, top, top]);
                            }
                        }
                        // Le corail dans son eau.
                        if let Some(c) = shared::sango::of(b, m).filter(|c| c.wet) {
                            coral(&mut out.ov, &mut out.oi2, [wx, wy, wz], c, pointe, own);
                        }
                        // Les umi-hotaru dans leur eau : les memes petites colonies qu'a sec.
                        if let Some((n, true)) = shared::umihotaru::of(b, m) {
                            let pb = shared::umihotaru::UMIHOTARU;
                            let tiles: [shared::blocks::Tile; 6] = std::array::from_fn(|f| tile(pb, n - 1, f));
                            for bx in boxes_in(pb, n - 1, false, |_, _| (AIR, 0)) {
                                cuboid(&mut out.ov, &mut out.oi, [wx, wy, wz], [bx[0], bx[1], bx[2]], [bx[3], bx[4], bx[5]], tiles, 0, own);
                            }
                        }
                        // L'amamo ondule aussi : le petit, ou les deux moities du grand.
                        if is_amamo(b, m) {
                            let tile = t::AMAMO + (m - AMAMO_SHORT) as shared::blocks::Tile;
                            for (p0, p1) in [((0.15, 0.15), (0.85, 0.85)), ((0.15, 0.85), (0.85, 0.15))] {
                                let pos = [[wx + p0.0, wy, wz + p0.1], [wx + p1.0, wy, wz + p1.1], [wx + p1.0, wy + pointe, wz + p1.1], [wx + p0.0, wy + pointe, wz + p0.1]];
                                let (s0, s1) = match m {
                                    AMAMO_LOW => (0, 64),
                                    AMAMO_HIGH => (64, 128),
                                    _ => (0, 96),
                                };
                                let (foot, top) = ([own[0], own[1], 0, s0], [own[0], own[1], 0, s1]);
                                quad(&mut out.ov, &mut out.oi2, pos, tile, [[255; 4]; 4], [foot, foot, top, top]);
                            }
                        }
                        let above = if y + 1 < H { bl[i + LAYER] } else { AIR };
                        // L'eau et la lave ont leur propre dessin.
                        if fluid {
                            let pieds: &Vec<crate::liquides::Pied> = pieds.get_or_init(|| crate::liquides::pieds(bl, me));
                            let g = crate::liquides::Grille { bl, me, wet, pieds, charge: &charge };
                            let coin = |cx: f32, cz: f32| {
                                let (s, bk, ao) = corner(bl, sky, blk, px as i32, y as i32, pz as i32, [0, 1, 0], [cx, 1.0, cz]);
                                [s, bk.max(glow), ao]
                            };
                            if b == LAVA {
                                crate::liquides::dessiner(&mut crate::liquides::Encre { v: &mut out.ov, i: &mut out.oi }, &g, b, i, y, [wx, wy, wz], own, coin);
                            }
                            if if b == WATER { !g.lame(i) } else { g.plein(WATER, i) } {
                                crate::liquides::dessiner(&mut crate::liquides::Encre { v: &mut out.tv, i: &mut out.ti }, &g, WATER, i, y, [wx, wy, wz], own, coin);
                            }
                            // (Apres l'eau qui le porte : il la couvre.)
                            if b == shared::liquide::BRUT {
                                crate::liquides::dessiner(&mut crate::liquides::Encre { v: &mut out.tv, i: &mut out.ti }, &g, b, i, y, [wx, wy, wz], own, coin);
                            }
                        }
                        let hgt = if b == SUNDIAL {
                            0.375
                        } else {
                            1.0
                        };
                        // G39 : les parois shoji se dessinent avec l'eau, translucides : on voit au travers de leur papier.
                        let trans = shared::dyes::is_glass(b);
                        let solid_leaves = shared::woods::is_leaves(b) && !CUT_LEAVES.load(std::sync::atomic::Ordering::Relaxed);
                        let leaf_faces = if shared::woods::is_leaves(b) { LEAF_FACES.load(std::sync::atomic::Ordering::Relaxed) } else { LEAVES_HOLLOW };
                        for (f, (n, corners)) in FACES.iter().enumerate().filter(|_| !fluid) {
                            let ny = y as i32 + n[1];
                            if ny < 0 {
                                continue;
                            }
                            let j = (ny.min(H as i32 - 1) as usize * P + (pz as i32 + n[2]) as usize) * P + (px as i32 + n[0]) as usize;
                            let nb = if ny >= H as i32 { AIR } else { bl[j] };
                            let visible = if opaque(b) {
                                !opaque(nb)
                            } else if solid_leaves {
                                !opaque(nb) && !shared::woods::is_leaves(nb)
                            } else if leaf_faces != LEAVES_HOLLOW && shared::woods::is_leaves(nb) {
                                // Comme Horizon, la feuille d'en face doit etre dans la meme tranche de 16 blocs du chunk :
                                // ce qu'il y a derriere elle est alors au plus au bord de la voisine, dont les changements
                                // remaillent celle-ci.
                                let (nx, nz) = (x as i32 + n[0], z as i32 + n[2]);
                                let inside = (0..16).contains(&nx) && (0..16).contains(&nz) && ny < H as i32 && ny / 16 == y as i32 / 16;
                                let by = ny + n[1];
                                let backed = inside && (0..H as i32).contains(&by) && {
                                    let k = bl[(by as usize * P + (pz as i32 + 2 * n[2]) as usize) * P + (px as i32 + 2 * n[0]) as usize];
                                    shared::woods::is_leaves(k) || opaque(k)
                                };
                                leaf_faces == LEAVES_ALL || !backed
                            } else {
                                (!opaque(nb) && nb != b) || (f == 2 && hgt < 1.0 && nb != b)
                            };
                            if !visible {
                                continue;
                            }
                            let mut pos = [[0f32; 3]; 4];
                            let mut light = [[0u8; 4]; 4];
                            for k in 0..4 {
                                let c = corners[k];
                                pos[k] = [wx + c[0], wy + c[1] * hgt, wz + c[2]];
                                let (s, bk, ao) = corner(&bl, &sky, &blk, px as i32, y as i32, pz as i32, *n, c);
                                // 128 : les feuilles fremissent (de 231 a 255, l'eau ondule : voir `liquides`) ; pas les branches nues.
                                let wave = if foliage(b) && saison.map_or(true, |s| s.0 != RAMURE) {
                                    128
                                } else {
                                    0
                                };
                                light[k] = [s, bk.max(glow), ao, wave];
                            }
                            // Une vitre raccordee : ses voisines de la meme vitre, a droite et en bas de sa tuile (les
                            // coins 0 -> 1 vont vers la droite, 3 -> 0 vers le bas).
                            if shared::dyes::is_glass(b) && CONNECTED.load(std::sync::atomic::Ordering::Relaxed) {
                                let step = |a: [f32; 3], c: [f32; 3]| [(c[0] - a[0]) as i32, (c[1] - a[1]) as i32, (c[2] - a[2]) as i32];
                                let same = |d: [i32; 3]| {
                                    let ny = y as i32 + d[1];
                                    if ny < 0 || ny >= H as i32 {
                                        return false;
                                    }
                                    let j = (ny as usize * P + (pz as i32 + d[2]) as usize) * P + (px as i32 + d[0]) as usize;
                                    bl[j] == b
                                };
                                let mask = same(step(corners[0], corners[1])) as u8 | (same(step(corners[3], corners[0])) as u8) << 1;
                                if mask != 0 {
                                    for l in light.iter_mut() {
                                        l[3] = GLASS_MARK + mask;
                                    }
                                }
                            }
                            let sd = SHADE[f];
                            let (v, ix) = if trans { (&mut out.tv, &mut out.ti) } else { (&mut out.ov, &mut out.oi) };
                            // Le carreau d'Arita tourne son motif du cote ou il regarde (meta : son sens dans DIRS4).
                            let tl = if blanc && !matches!(f, 2 | 3) { t::SNOW_SIDE } else { saison.map_or_else(|| tile(b, m, f), |s| s.0) };
                            let rot = if shared::dyes::glazed_color(b).is_some() {
                                TURN[(m & 3) as usize]
                            } else if (saison.is_some() || turnable(tl)) && VARIED.load(std::sync::atomic::Ordering::Relaxed) {
                                variant(cx * 16 + x as i32, y as i32, cz * 16 + z as i32, f)
                            } else {
                                0
                            };
                            quad_r(v, ix, pos, tl, rot, [[sd, sd, sd, 255]; 4], light);
                        }
                        // Des touffes d'herbe en volume sur l'herbe a l'air libre : deux plans en croix, bas et serres,
                        // places et tournes selon la position ; leur pointe se balance. Elles prennent la teinte du pays.
                        if b == GRASS && above == AIR && TUFTS.load(std::sync::atomic::Ordering::Relaxed) {
                            let (gx, gz) = (cx * 16 + x as i32, cz * 16 + z as i32);
                            let h = variant(gx, y as i32, gz, 9) as f32;
                            let pick = variant(gz, gx, y as i32, 3);
                            if pick < 5 {
                                let i1 = i + LAYER;
                                let lt = [sky[i1] * 17, blk[i1] * 17, 0, 0];
                                let top = [lt[0], lt[1], 0, 128];
                                let (ox, oz) = (0.2 + 0.08 * (h % 4.0), 0.2 + 0.08 * (pick as f32 % 4.0));
                                let tall = 0.3 + 0.04 * h;
                                let wide = 0.55;
                                for (p0, p1) in [((0.0, 0.0), (wide, wide)), ((0.0, wide), (wide, 0.0))] {
                                    let pos = [
                                        [wx + ox + p0.0, wy + 1.0, wz + oz + p0.1],
                                        [wx + ox + p1.0, wy + 1.0, wz + oz + p1.1],
                                        [wx + ox + p1.0, wy + 1.0 + tall, wz + oz + p1.1],
                                        [wx + ox + p0.0, wy + 1.0 + tall, wz + oz + p0.1],
                                    ];
                                    quad(&mut out.ov, &mut out.oi2, pos, tile(TALLGRASS, 0, 0), [[255; 4]; 4], [lt, lt, top, top]);
                                }
                            }
                        }
                    }
                    Shape::Cross if matches!(b, TORCH | COPPER_TORCH | SIGTORCH | shared::tamashii::TORCH) => {
                        torch(&mut out.ov, &mut out.oi2, [wx, wy, wz], shared::signal::attach_of(m), tile(b, m, 0), own);
                    }
                    // Un feu, et un petrole qui brule.
                    Shape::Cross if matches!(b, FIRE | ONIBI) => {
                        let hasard = |k: usize| variant(cx * 16 + x as i32, y as i32 + 7 * k as i32, cz * 16 + z as i32, k) as f32 / 7.0;
                        let mut encre = crate::liquides::Encre { v: &mut out.ov, i: &mut out.oi2 };
                        // (Une flamme brille toujours, meme celle qui laisse ses voisines eclairer pour elle.)
                        let own = [own[0], 255, own[2], own[3]];
                        if b == FIRE && y > 0 && bl[i - LAYER] == shared::liquide::BRUT {
                            let g = crate::liquides::Grille { bl, me, wet, pieds: &[], charge: &charge };
                            crate::liquides::flammes(&mut encre, &g, i, [wx, wy, wz], tile(b, m, 0), own, hasard);
                        } else if let Some(h) = flammes_d_herbe(m).filter(|_| b == FIRE) {
                            crate::liquides::feu_d_herbe(&mut encre, [wx, wy, wz], tile(b, m, 0), own, h, hasard);
                        } else {
                            crate::liquides::feu(&mut encre, [wx, wy, wz], tile(b, m, 0), own, hasard);
                        }
                    }
                    Shape::Cross if shared::sango::is(b) => {
                        if let Some(c) = shared::sango::of(b, m) {
                            coral(&mut out.ov, &mut out.oi2, [wx, wy, wz], c, 1.0, own);
                        }
                    }
                    Shape::Cross => {
                        // Le haut de l'himawari : sa tige en croix, et son coeur a part, tourne vers l'est (G8).
                        let sunflower = b == shared::flowers::HIMAWARI && m & shared::flowers::UPPER != 0 && fanee.is_none();
                        let tl = if let Some(Some(t)) = fanee { t } else if sunflower { t::TALL_FLOWERS } else { tile(b, m, 0) };
                        if sunflower {
                            // Le plan du coeur (sunflower_top) : x = 9,6 seiziemes, de -1 a 15 en hauteur, penche de 22,5
                            // degres autour de z ; sa face regarde l'est, son dos l'ouest.
                            let (c, s) = (0.923_88f32, 0.382_68f32);
                            let pt = |dy: f32, z: f32, off: f32| {
                                let dx = 1.6 + off;
                                [wx + (8.0 + dx * c - dy * s) / 16.0, wy + (8.0 + dx * s + dy * c) / 16.0, wz + z / 16.0]
                            };
                            let front = [pt(-9.0, 15.0, 0.08), pt(-9.0, 1.0, 0.08), pt(7.0, 1.0, 0.08), pt(7.0, 15.0, 0.08)];
                            let back = [pt(-9.0, 1.0, -0.08), pt(-9.0, 15.0, -0.08), pt(7.0, 15.0, -0.08), pt(7.0, 1.0, -0.08)];
                            quad(&mut out.ov, &mut out.oi2, front, t::G8_TILES + 1, [[255; 4]; 4], [own; 4]);
                            quad(&mut out.ov, &mut out.oi2, back, t::G8_TILES + 2, [[255; 4]; 4], [own; 4]);
                        }
                        // Levier et lanterne hitodama s'accrochent aussi aux murs (et le levier au plafond).
                        let a = if matches!(b, LEVER | SIGTORCH | TORCH | COPPER_TORCH | shared::tamashii::TORCH) { shared::signal::attach_of(m) } else { [0, -1, 0] };
                        let (ox, oz) = (a[0] as f32 * 0.3, a[2] as f32 * 0.3);
                        let lift = if a[1] == 0 { 0.2 } else { 0.0 };
                        let (y0, y1) = if a[1] > 0 { (wy + 1.0, wy) } else { (wy + lift, wy + 1.0 + lift) };
                        for (p0, p1) in [((0.15, 0.15), (0.85, 0.85)), ((0.15, 0.85), (0.85, 0.15))] {
                            let pos = [
                                [wx + p0.0 + ox, y0, wz + p0.1 + oz],
                                [wx + p1.0 + ox, y0, wz + p1.1 + oz],
                                [wx + p1.0 + ox, y1, wz + p1.1 + oz],
                                [wx + p0.0 + ox, y1, wz + p0.1 + oz],
                            ];
                            // Seul le haut des plantes se balance ; lanternes et leviers restent fixes.
                            let sway = if matches!(b, TORCH | COPPER_TORCH | shared::tamashii::TORCH | SIGTORCH | LEVER) { 0 } else { 128 };
                            let top = [own[0], own[1], 0, sway];
                            quad(&mut out.ov, &mut out.oi2, pos, tl, [[255; 4]; 4], [own, own, top, top]);
                        }
                        if tl == RAMURE {
                            out.ov[o0..].iter_mut().for_each(|v| v.tint = BRINDILLE);
                        }
                        if let Some((_, Some(vert))) = plante {
                            out.ov[o0..].iter_mut().for_each(|v| v.tint = vert);
                        }
                    }
                    Shape::Flat if !matches!(b, WIRE | shared::apport::TRINGLERIE) => {
                        let flat = |yy: f32| [[wx, yy, wz + 1.0], [wx + 1.0, yy, wz + 1.0], [wx + 1.0, yy, wz], [wx, yy, wz]];
                        if shared::blocks::segmented(b) {
                            // Les petales de sakura et la litiere, au ras du sol, tournes selon leur sens.
                            quad_r(&mut out.ov, &mut out.oi2, flat(wy + 0.02), tile(b, m, 2), ((m >> 2) & 3) as usize, [[255; 4]; 4], [own; 4]);
                        } else if b == TRIPWIRE {
                            // Corde tendue a mi-hauteur, dans l'axe de ses voisines.
                            let along_x = matches!(bl[i + 1], TRIPWIRE | HOOK) || matches!(bl[i - 1], TRIPWIRE | HOOK);
                            let col = if m & 1 == 1 { [255, 210, 210, 255] } else { [255; 4] };
                            quad_r(&mut out.ov, &mut out.oi2, flat(wy + 0.45), t::ROPE, if along_x { 0 } else { 1 }, [col; 4], [own; 4]);
                        } else {
                            // Rails : droits dans un axe, ou l'un des quatre virages.
                            let shape = (m & 7) as usize;
                            let rot = if shape >= 2 { [0, 3, 1, 2][(shape - 2).min(3)] } else { shape };
                            let tl = if b == RAIL || shape < 2 { tile(b, m, 2) } else { tile(b, m & 8, 2) };
                            let mut corners = flat(wy + 0.04);
                            // En pente : le bord qui monte est un bloc plus haut.
                            if let Some(r) = shared::signal::rail_rise(m) {
                                for c in corners.iter_mut() {
                                    c[1] += match r {
                                        [1, _, _] => c[0] - wx,
                                        [-1, _, _] => wx + 1.0 - c[0],
                                        [_, _, 1] => c[2] - wz,
                                        _ => wz + 1.0 - c[2],
                                    };
                                }
                            }
                            quad_r(&mut out.ov, &mut out.oi2, corners, tl, rot, [[255; 4]; 4], [own; 4]);
                        }
                    }
                    Shape::Flat => {
                        // Fil de cuivre ou vieille tringlerie : un point central, un bras vers chaque cote relie, et un trait
                        // vertical quand il grimpe sur le bloc voisin. La tringle tiree se tend : elle luit un peu.
                        let get = |q: [i32; 3]| -> (B, u8) {
                            if q[1] < 0 || q[1] >= H as i32 {
                                return (AIR, 0);
                            }
                            let j = (q[1] as usize * P + q[2] as usize) * P + q[0] as usize;
                            (bl[j], me[j])
                        };
                        let links = shared::signal::links(&get, [px as i32, y as i32, pz as i32]);
                        let arms = shared::signal::arms(&get, [px as i32, y as i32, pz as i32]);
                        let col = if b == WIRE { [226, 128, 78, 255] } else if m & 1 == 1 { [168, 150, 132, 255] } else { [122, 116, 112, 255] };
                        let lit = own;
                        let flat = |yy: f32| [[wx, yy, wz + 1.0], [wx + 1.0, yy, wz + 1.0], [wx + 1.0, yy, wz], [wx, yy, wz]];
                        quad(&mut out.ov, &mut out.oi2, flat(wy + 0.034), t::WIRE_DOT, [col; 4], [lit; 4]);
                        for k in 0..4 {
                            if arms[k] {
                                quad_r(&mut out.ov, &mut out.oi2, flat(wy + 0.03), t::WIRE_ARM, TURN[k], [col; 4], [lit; 4]);
                            }
                            if links[k] == 2 {
                                let d = shared::signal::DIRS4[k];
                                let corners = FACES[[1, 0, 5, 4][k]].1;
                                let mut pos = [[0f32; 3]; 4];
                                for (n, c) in corners.iter().enumerate() {
                                    pos[n] = [wx + c[0] + d[0] as f32 * 0.97, wy + c[1], wz + c[2] + d[2] as f32 * 0.97];
                                }
                                quad(&mut out.ov, &mut out.oi2, pos, t::WIRE_V, [col; 4], [lit; 4]);
                            }
                        }
                    }
                }
                // L'eau gardee dans le bloc : une source autour de lui, teinte comme l'eau de son pays.
                if wet.contains(&i) {
                    let t1 = out.tv.len();
                    let watery = |j: usize| bl[j] == WATER || wet.contains(&j);
                    let hgt = if y + 1 < H && watery(i + LAYER) { 1.0 } else { 0.875 };
                    for (f, (n, corners)) in FACES.iter().enumerate() {
                        let ny = y as i32 + n[1];
                        if ny < 0 {
                            continue;
                        }
                        let j = (ny.min(H as i32 - 1) as usize * P + (pz as i32 + n[2]) as usize) * P + (px as i32 + n[0]) as usize;
                        let (nb, nw) = if ny >= H as i32 { (AIR, false) } else { (bl[j], watery(j)) };
                        if nw || (opaque(nb) && !(f == 2 && hgt < 1.0)) {
                            continue;
                        }
                        let mut pos = [[0f32; 3]; 4];
                        let mut light = [[0u8; 4]; 4];
                        for k in 0..4 {
                            let c = corners[k];
                            pos[k] = [wx + c[0], wy + c[1] * hgt, wz + c[2]];
                            let (s, bk, ao) = corner(&bl, &sky, &blk, px as i32, y as i32, pz as i32, *n, c);
                            light[k] = [s, bk.max(glow), ao, if c[1] > 0.5 && hgt < 1.0 { 255 } else { 0 }];
                        }
                        let sd = SHADE[f];
                        quad(&mut out.tv, &mut out.ti, pos, tile(WATER, 0, f), [[sd, sd, sd, 255]; 4], light);
                    }
                    if let Some(tn) = tint {
                        let col = tn.water(x, y, z);
                        for q in &mut out.tv[t1..] {
                            q.tint = col;
                        }
                    }
                }
                // G21 : le feuillage se marque (teinte opaque a 254) : sans « feuilles decoupees », il devient plein.
                if shared::woods::is_leaves(b) {
                    for q in &mut out.ov[o0..] {
                        q.tint[3] = 254;
                    }
                }
                if let Some((_, t)) = saison {
                    for q in &mut out.ov[o0..] {
                        q.tint = t;
                    }
                }
                if let (Some(tn), Some(kind)) = (tint, tint_kind(b).filter(|_| !blanc && saison.is_none())) {
                    let col = if kind == Tint::Water { tn.water(x, y, z) } else { tn.at(kind, x, z) };
                    let col = if matches!(kind, Tint::Grass | Tint::GrassTop) { tn.herbe(b, col, y) } else { col };
                    let v = if kind == Tint::Water { &mut out.tv[t0..] } else { &mut out.ov[o0..] };
                    for quad in v.chunks_mut(4) {
                        // L'herbe se teint sur le dessus ; sur les flancs, seule sa bordure d'herbe (G79 : la teinte porte
                        // la marque `GRASS_SIDE_MARK`, et le shader ne teint que les pixels d'alpha 254 de la tuile) ;
                        // le dessous, jamais.
                        let side = kind == Tint::GrassTop && !quad.iter().all(|q| q.pos[1] > wy + 0.99);
                        if side && quad.iter().all(|q| q.pos[1] < wy + 0.01) {
                            continue;
                        }
                        for q in quad {
                            q.tint = if side { [col[0], col[1], col[2], GRASS_SIDE_MARK] } else { col };
                        }
                    }
                }
            }
        }
    }
    cut_out(&mut out, &mut cut);
    out.marks[H / 16] = [out.oi.len() as u32, out.oc.len() as u32, out.oi2.len() as u32, out.ti.len() as u32];
    out.links = section_links(bl, mask);
    out.pieds = pieds.into_inner().map(|l| {
        let ici = |p: &&crate::liquides::Pied| (16..32).contains(&p.case[0]) && (16..32).contains(&p.case[2]);
        l.iter().filter(ici).map(|p| ([(cx * 16 + p.case[0] - 16) as f32 + 0.5, p.case[1] as f32 + 0.9, (cz * 16 + p.case[2] - 16) as f32 + 0.5], p.haut, p.large)).collect()
    });
    Some(out)
}

/// Passe a `oc` les faces de `oi` ajoutees depuis `cut` (le bloc qui vient d'etre maille n'est pas plein).
/// n° 91 : la tranche `s` du chunk du milieu de `bl` n'a aucune face a montrer : toute d'air, ou de blocs pleins
/// et opaques (sans eau gardee) jusqu'a une case autour, comme le bloc entoure de pleins, ou toute d'eau jusqu'a une
/// case autour (l'eau ne se dessine pas contre l'eau).
fn section_hidden(bl: &[B], wet: &std::collections::HashSet<usize>, s: usize) -> bool {
    let (y0, y1) = (s * 16, s * 16 + 16);
    let all_air = (y0..y1).all(|y| (16..32).all(|z| bl[(y * P + z) * P + 16..(y * P + z) * P + 32].iter().all(|&b| b == AIR)));
    if all_air {
        return true;
    }
    if y0 == 0 || y1 >= H {
        return false;
    }
    let solid = |b: B| opaque(b) && !shared::mods::is_mod_block(b);
    let around = |keep: &dyn Fn(B) -> bool| (y0 - 1..y1 + 1).all(|y| (15..33).all(|z| bl[(y * P + z) * P + 15..(y * P + z) * P + 33].iter().all(|&b| keep(b))));
    let first = bl[(y0 * P + 16) * P + 16];
    if first == WATER {
        return around(&|b| b == WATER);
    }
    around(&solid) && (wet.is_empty() || !wet.iter().any(|&i| (y0 * LAYER..y1 * LAYER).contains(&i)))
}

/// n° 91 : les tranches cachees sont sautees ; les essais le coupent pour comparer.
static SKIP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn cut_out(out: &mut MeshData, cut: &mut Option<usize>) {
    if let Some(from) = cut.take() {
        let moved: Vec<u32> = out.oi.drain(from..).collect();
        out.oc.extend(moved);
    }
}

/// Pour chaque tranche de 16 couches du chunk du milieu de `bl`, les paires de faces (0 : -x, 1 : +x, 2 : -y,
/// 3 : +y, 4 : -z, 5 : +z) reliees par des cases qu'on voit a travers : le bit `a * 6 + b` (et `b * 6 + a`).
/// Le rendu s'en sert pour ne pas dessiner les grottes qu'aucun passage ne laisse voir (`gfx`).
pub fn section_links(bl: &[B], mask: u32) -> [u64; crate::gfx::SECTIONS] {
    const ALL: u64 = (1 << 36) - 1;
    let mut out = [0u64; crate::gfx::SECTIONS];
    let mut seen = vec![false; 4096];
    let mut stack: Vec<u16> = Vec::with_capacity(4096);
    for (s, links_of) in out.iter_mut().enumerate() {
        if mask >> s & 1 == 0 {
            continue;
        }
        // Les cases de la tranche qui arretent la vue, une fois chacune.
        let mut solid = [false; 4096];
        let mut any = false;
        for (i, c) in solid.iter_mut().enumerate() {
            let (x, y, z) = (i % 16, i / 256, (i / 16) % 16);
            *c = opaque(bl[((s * 16 + y) * P + z + 16) * P + x + 16]);
            any |= *c;
        }
        if !any {
            *links_of = ALL;
            continue;
        }
        seen.copy_from_slice(&solid);
        let mut links = 0u64;
        for start in 0..4096 {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            stack.push(start as u16);
            let mut faces = 0u8;
            while let Some(i) = stack.pop() {
                let i = i as usize;
                let (x, y, z) = (i % 16, i / 256, (i / 16) % 16);
                faces |= (x == 0) as u8 | ((x == 15) as u8) << 1 | ((y == 0) as u8) << 2 | ((y == 15) as u8) << 3 | ((z == 0) as u8) << 4 | ((z == 15) as u8) << 5;
                let mut go = |j: usize| {
                    if !seen[j] {
                        seen[j] = true;
                        stack.push(j as u16);
                    }
                };
                if x > 0 {
                    go(i - 1);
                }
                if x < 15 {
                    go(i + 1);
                }
                if y > 0 {
                    go(i - 256);
                }
                if y < 15 {
                    go(i + 256);
                }
                if z > 0 {
                    go(i - 16);
                }
                if z < 15 {
                    go(i + 16);
                }
            }
            for a in 0..6 {
                if faces >> a & 1 == 1 {
                    for b in 0..6 {
                        if faces >> b & 1 == 1 {
                            links |= 1 << (a * 6 + b);
                        }
                    }
                }
            }
            if links == ALL {
                break;
            }
        }
        *links_of = links;
    }
    out
}

/// Ce qui prend la teinte de son pays : l'herbe (le dessus du bloc d'herbe, les herbes, fougeres et cannes), le
/// feuillage (des hinoki, kusu, matsu, keyaki, hirugi, et la liane tsuta), l'eau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tint {
    GrassTop,
    Grass,
    Foliage,
    Water,
}

/// G79 : la marque (alpha de la teinte) des flancs du bloc d'herbe : le shader n'y teint que la bordure d'herbe.
pub const GRASS_SIDE_MARK: u8 = 250;

pub fn tint_kind(b: B) -> Option<Tint> {
    use shared::woods;
    match b {
        GRASS => Some(Tint::GrassTop),
        TALLGRASS | WARABI | KAYA | ZENMAI | SATOKIBI => Some(Tint::Grass),
        TSUTA => Some(Tint::Foliage),
        WATER => Some(Tint::Water),
        _ if [woods::HINOKI, woods::KUSU, woods::MATSU, woods::KEYAKI, woods::HIRUGI].iter().any(|e| woods::leaves(*e) == b) => Some(Tint::Foliage),
        // Le feuillage d'une essence d'un autre pays qui suit sa contree.
        _ if b >= shared::apport::BOIS && woods::is_leaves(b) && woods::of(b).and_then(|f| woods::neuve(f.1)).is_some_and(|n| n.teinte) => Some(Tint::Foliage),
        _ => None,
    }
}

/// La place d'un chunk dans le monde : sa graine, son rang, l'altitude de son bas, et le pas de l'annee (`planete::neige::pas`) la ou il y
/// a des saisons.
#[derive(Clone, Copy)]
pub struct Lieu {
    pub seed: shared::gen::Seed,
    pub chunk: (i32, i32),
    pub bas: i32,
    pub quand: Option<usize>,
}

/// Les teintes des 16 x 16 colonnes d'un chunk de la surface, rapportees a celles de la plaine de susuki (128 = la
/// texture telle quelle) : lues dans les pays tous les quatre blocs, adoucies sur huit blocs (le melange des biomes).
pub struct Tints {
    cols: [[[[u8; 4]; 16]; 16]; 3],
    /// G83 : les cotes des grottes d'iō, par quart de chunk (la maille des biomes de Minecraft), et la teinte de leur
    /// eau.
    io: [[Option<(i32, i32)>; 4]; 4],
    io_water: [u8; 4],
    /// Ou en sont les arbres de la Terre (`planete::feuillage`), et la place de la premiere case du chunk.
    arbres: Option<(shared::planete::feuillage::Arbres, [i32; 3])>,
}

/// La tuile des branches nues.
const RAMURE: shared::blocks::Tile = shared::apport::T_SCIENCE + shared::apport::S_RAMURE;
/// La teinte d'une brindille ou le fruit n'est plus : un brun d'ecorce.
const BRINDILLE: [u8; 4] = [0x6E, 0x60, 0x54, 255];

/// La couleur moyenne d'une tuile de feuilles ou d'herbe.
fn moyenne_de(t: shared::blocks::Tile) -> [f32; 3] {
    thread_local!(static VUES: std::cell::RefCell<HashMap<shared::blocks::Tile, [f32; 3]>> = Default::default());
    VUES.with(|v| {
        if let Some(c) = v.borrow().get(&t) {
            return *c;
        }
        // (L'atlas n'est pas encore la : une valeur d'attente, qui ne se garde pas.)
        let Some(c) = crate::pages::moyenne(t) else { return [92.0, 140.0, 72.0] };
        let c = c.map(|c| c as f32);
        v.borrow_mut().insert(t, c);
        c
    })
}

/// La teinte qui donne a une texture de cette couleur moyenne la couleur `vers`.
fn vers(moyenne: [f32; 3], vers: u32) -> [f32; 3] {
    std::array::from_fn(|k| ((vers >> (16 - 8 * k) & 255) as f32 / moyenne[k].max(1.0) * 128.0).min(255.0))
}

impl Tints {
    /// Celles d'un chunk, a cette saison.
    pub fn de(l: Lieu) -> Tints {
        let (x, z) = (l.chunk.0 * 16, l.chunk.1 * 16);
        let arbres = l.quand.map(|q| {
            let (lat, lon) = shared::planete::globe::latlon_de(x as f64 + 8.0, z as f64 + 8.0);
            (shared::planete::feuillage::Arbres::en(lat, lon, q), [x, l.bas, z])
        });
        Tints { arbres, ..Tints::new(l.seed, l.chunk.0, l.chunk.1) }
    }

    /// Ce que montre le feuillage `b` a cette saison, dans la case (x, y, z) du chunk : sa tuile et sa teinte. Rien : comme d'ordinaire.
    fn feuillage(&self, b: B, x: usize, y: usize, z: usize) -> Option<(shared::blocks::Tile, [u8; 4])> {
        use shared::planete::feuillage::{caduc, Montre};
        use shared::woods;
        let (arbres, o) = self.arbres.as_ref()?;
        let e = woods::leaves_of(b)?;
        let c = caduc(e)?;
        match arbres.montre(c, [o[0] + x as i32, o[1] + y as i32, o[2] + z as i32]) {
            Montre::Fleurs => None,
            Montre::Ramure => {
                let t = vers([128.0; 3], c.ramure).map(|v| v as u8);
                Some((RAMURE, [t[0], t[1], t[2], 255]))
            }
            Montre::Feuilles(k) if e == woods::KAEDE && k > 0.5 => None,
            Montre::Feuilles(k) => {
                if k <= 0.0 && c.ete.is_none() {
                    return None;
                }
                // (Les cerisiers et les erables du Japon ont la couleur de leur fete : le reste de l'annee, des feuilles ordinaires.)
                let tuile = tile(if matches!(e, woods::SAKURA | woods::KAEDE) { woods::leaves(woods::KEYAKI) } else { b }, 0, 0);
                let moyenne = moyenne_de(tuile);
                let ete = match c.ete {
                    Some(v) => vers(moyenne, v),
                    None if tint_kind(b).is_some() => self.at(Tint::Foliage, x, z)[..3].try_into().map(|c: [u8; 3]| c.map(|c| c as f32)).unwrap_or([128.0; 3]),
                    None => [128.0; 3],
                };
                let roux = vers(moyenne, if e == woods::KAEDE { 0xD08A30 } else { c.automne });
                let t: [u8; 3] = std::array::from_fn(|i| (ete[i] + (roux[i] - ete[i]) * k) as u8);
                Some((tuile, [t[0], t[1], t[2], 254]))
            }
        }
    }

    /// La teinte `col` de l'herbe `b`, a mesure qu'elle fane.
    fn herbe(&self, b: B, col: [u8; 4], y: usize) -> [u8; 4] {
        let Some((arbres, o)) = &self.arbres else { return col };
        let [gel, soif] = arbres.herbe((o[1] + y as i32) as f32);
        let k = 1.0 - (1.0 - gel) * (1.0 - soif);
        if k <= 0.0 {
            return col;
        }
        let paille = vers(moyenne_de(tile(b, 0, 2)), shared::planete::feuillage::PAILLE);
        let t: [u8; 3] = std::array::from_fn(|i| (col[i] as f32 + (paille[i] - col[i] as f32) * k) as u8);
        [t[0], t[1], t[2], col[3]]
    }

    /// Un fruit a cette saison : son age ; ou, quand elle est passee, ce qu'il en reste (une brindille, un chaume dans l'eau).
    fn fruit(&self, b: B, m: u8) -> (u8, Option<shared::blocks::Tile>) {
        match self.arbres.as_ref().map(|a| a.0.fruit(b, m)) {
            None => (m, None),
            Some(Some(m)) => (m, None),
            Some(None) => (m, Some(if b == shared::apport::PLANT_MANOOMIN { tile(KARE_SUSUKI, 0, 0) } else { RAMURE })),
        }
    }

    /// Ce que la saison montre d'une plante a fleurs : sa tuile (aucune : elle n'est plus la) et sa teinte. None : comme d'ordinaire.
    fn plante(&self, b: B, m: u8, x: usize, y: usize, z: usize) -> Option<(Option<shared::blocks::Tile>, Option<[u8; 4]>)> {
        use shared::planete::feuillage::Port;
        let (arbres, o) = self.arbres.as_ref()?;
        let double = shared::kusa::double(b);
        Some(match arbres.port(b, m, [o[0] + x as i32, o[1] + y as i32, o[2] + z as i32]) {
            Port::Fleurie => return None,
            Port::Rien => (None, None),
            Port::Seche => (Some(tile(if double { KARE_SUSUKI } else { KARESHIBA }, 0, 0)), None),
            Port::Buisson => (Some(tile(KOKEMOMO, 1, 0)), None),
            Port::Touffe => {
                let (herbe, m) = if double { (KAYA, m & shared::flowers::UPPER) } else { (TALLGRASS, 0) };
                (Some(tile(herbe, m, 0)), Some(self.herbe(herbe, self.at(Tint::Grass, x, z), y)))
            }
        })
    }

    pub fn new(seed: shared::gen::Seed, wcx: i32, wcz: i32) -> Tints {
        use shared::gen::Pays;
        const N: usize = 11;
        let (x0, z0) = (wcx * 16 - 20, wcz * 16 - 20);
        let mut grid = [[[[0f32; 3]; N]; N]; 3];
        for j in 0..N {
            for i in 0..N {
                let p = shared::gen::pays_at(seed, x0 + 4 * i as i32, z0 + 4 * j as i32);
                for (k, c) in [p.grass_color(), p.foliage_color(), p.water_color()].iter().enumerate() {
                    grid[k][j][i] = [c[0] as f32, c[1] as f32, c[2] as f32];
                }
            }
        }
        let refs = [Pays::Plains.grass_color(), Pays::Plains.foliage_color(), Pays::Plains.water_color()];
        let mut io = [[None; 4]; 4];
        for (j, row) in io.iter_mut().enumerate() {
            for (i, band) in row.iter_mut().enumerate() {
                *band = shared::gen::io_band(seed, wcx * 16 + 4 * i as i32 + 2, wcz * 16 + 4 * j as i32 + 2);
            }
        }
        let mut io_water = [128u8, 128, 128, 255];
        for c in 0..3 {
            io_water[c] = (shared::gen::IO_WATER[c] as f32 / refs[2][c].max(1) as f32 * 128.0).round().clamp(0.0, 255.0) as u8;
        }
        let mut cols = [[[[128u8; 4]; 16]; 16]; 3];
        // G29 : sans melange, la couleur de la contree de chaque colonne ; sinon un chapeau de 4 + 2 x rayon blocs (8 pour
        // le rayon 2 de Minecraft).
        let blend = BLEND.load(std::sync::atomic::Ordering::Relaxed).min(7);
        if blend == 0 {
            for z in 0..16 {
                for x in 0..16 {
                    let p = shared::gen::pays_at(seed, wcx * 16 + x as i32, wcz * 16 + z as i32);
                    for (k, c) in [p.grass_color(), p.foliage_color(), p.water_color()].iter().enumerate() {
                        let mut t = [128u8, 128, 128, 255];
                        for j in 0..3 {
                            t[j] = (c[j] as f32 / refs[k][j].max(1) as f32 * 128.0).round().clamp(0.0, 255.0) as u8;
                        }
                        cols[k][z][x] = t;
                    }
                }
            }
            return Tints { cols, io, io_water, arbres: None };
        }
        let half = 4.0 + 2.0 * blend as f32;
        for (k, cols) in cols.iter_mut().enumerate() {
            for z in 0..16 {
                for x in 0..16 {
                    // La moyenne ponderee des points de grille a moins de huit blocs (un chapeau).
                    let (fx, fz) = ((x + 20) as f32, (z + 20) as f32);
                    let (mut acc, mut wsum) = ([0f32; 3], 0f32);
                    for j in 0..N {
                        for i in 0..N {
                            let (dx, dz) = ((4 * i) as f32 - fx, (4 * j) as f32 - fz);
                            let w = (1.0 - dx.abs() / half).max(0.0) * (1.0 - dz.abs() / half).max(0.0);
                            if w > 0.0 {
                                for c in 0..3 {
                                    acc[c] += grid[k][j][i][c] * w;
                                }
                                wsum += w;
                            }
                        }
                    }
                    let mut t = [128u8, 128, 128, 255];
                    for c in 0..3 {
                        t[c] = (acc[c] / wsum / refs[k][c].max(1) as f32 * 128.0).round().clamp(0.0, 255.0) as u8;
                    }
                    cols[z][x] = t;
                }
            }
        }
        Tints { cols, io, io_water, arbres: None }
    }

    /// La teinte de l'eau de la case (x, y, z) du chunk : celle des grottes d'iō dans leurs cotes, sinon celle de la
    /// contree.
    pub fn water(&self, x: usize, y: usize, z: usize) -> [u8; 4] {
        match self.io[z >> 2][x >> 2] {
            Some((lo, hi)) if (lo..=hi).contains(&(y as i32)) => self.io_water,
            _ => self.at(Tint::Water, x, z),
        }
    }

    pub fn at(&self, kind: Tint, x: usize, z: usize) -> [u8; 4] {
        let k = match kind {
            Tint::GrassTop | Tint::Grass => 0,
            Tint::Foliage => 1,
            Tint::Water => 2,
        };
        self.cols[k][z][x]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les faces des blocs pleins se dessinent sans `discard` (`fs_solid`) : leur texture ne doit pas avoir de trou,
    /// sinon il se verrait en couleur du pixel vide. Chaque bloc plein est maille seul et les pixels de ses faces
    /// pleines sont lus dans l'atlas.
    #[test]
    fn les_faces_pleines_n_ont_pas_de_trou() {
        let (img, ..) = crate::build_assets();
        let at = crate::atlas::AT as f32;
        let mut holes = Vec::new();
        // Les textures des pays n'ont pas de case dans cet atlas : leur essai est dans `pixel_pays`.
        for b in shared::blocks::base_ids().filter(|&b| b != AIR && crate::pages::fixe(tile(b, 0, 0))) {
            let mut chunks = HashMap::new();
            for cz in -1..2 {
                for cx in -1..2 {
                    chunks.insert((cx, cz), Chunk::new());
                }
            }
            chunks.get_mut(&(0, 0)).unwrap().set(8, 100, 8, b);
            let Some(m) = mesh_chunk(&chunks, 0, 0, None) else { continue };
            for tri in m.oi.chunks(3) {
                let v: Vec<&Vtx> = tri.iter().map(|&i| &m.ov[i as usize]).collect();
                let (u0, u1) = (v.iter().map(|q| q.uv[0]).fold(f32::MAX, f32::min), v.iter().map(|q| q.uv[0]).fold(f32::MIN, f32::max));
                let (v0, v1) = (v.iter().map(|q| q.uv[1]).fold(f32::MAX, f32::min), v.iter().map(|q| q.uv[1]).fold(f32::MIN, f32::max));
                // Les centres des pixels couverts par le triangle (sa boite, un peu en dedans).
                let (x0, x1) = ((u0 * at + 0.5).floor() as usize, ((u1 * at - 0.5).ceil() as usize).max((u0 * at + 0.5).floor() as usize + 1));
                let (y0, y1) = ((v0 * at + 0.5).floor() as usize, ((v1 * at - 0.5).ceil() as usize).max((v0 * at + 0.5).floor() as usize + 1));
                let hole = (y0..y1).any(|y| (x0..x1).any(|x| img.0.get((y * crate::atlas::AT + x) * 4 + 3).is_some_and(|&a| a < 77)));
                if hole {
                    holes.push(b);
                    break;
                }
            }
        }
        assert!(holes.is_empty(), "blocs pleins a texture trouee : {holes:?}");
    }


    /// n° 91 : sauter les tranches toutes d'air ou pleines entourees de plein ne change rien au maillage.
    #[test]
    fn sauter_les_tranches_cachees_ne_change_rien() {
        use std::sync::atomic::Ordering::Relaxed;
        let (mut skipped, mut wet) = (0, 0);
        // Des terres et des mers : des tranches d'air, de pierre et d'eau a sauter.
        for (ox, oz) in [(0, 0), (40, 0), (0, 40), (90, -90), (-60, 30)] {
            let mut chunks = HashMap::new();
            for cz in -1..2 {
                for cx in -1..2 {
                    let mut c = shared::gen::generate(0, shared::gen::Seed::current(5), ox + cx, oz + cz);
                    // Les mers generees ont des herbes : une mer posee en l'air, toute d'eau, sur trois tranches.
                    if ox == 0 && oz == 0 {
                        for y in 200..250 {
                            for z in 0..16 {
                                for x in 0..16 {
                                    c.set(x, y, z, WATER);
                                }
                            }
                        }
                    }
                    chunks.insert((ox + cx, oz + cz), c);
                }
            }
            let mut g = Grilles::default();
            mesh_with(&mut g, &chunks, ox, oz, None, None, ALL_SECTIONS);
            for s in 0..crate::gfx::SECTIONS {
                if section_hidden(&g.bl, &Default::default(), s) {
                    skipped += 1;
                    wet += (g.bl[(s * 16 * P + 16) * P + 16] == WATER) as usize;
                }
            }
            let with = mesh_chunk(&chunks, ox, oz, None).unwrap();
            SKIP.store(false, Relaxed);
            let without = mesh_chunk(&chunks, ox, oz, None).unwrap();
            SKIP.store(true, Relaxed);
            let bytes = |m: &MeshData| (bytemuck::cast_slice::<Vtx, u8>(&m.ov).to_vec(), bytemuck::cast_slice::<Vtx, u8>(&m.tv).to_vec(), m.oi.clone(), m.oc.clone(), m.oi2.clone(), m.ti.clone(), m.marks, m.links, (0..16 * 16 * H).map(|i| if m.light.is_empty() { 0 } else { m.light.get(i) }).collect::<Vec<u8>>());
            assert!(bytes(&with) == bytes(&without), "chunk {ox}, {oz}");
            // Avec la lumiere gardee, en entier ou quelques tranches (n° 90) : les couches d'air du haut laissees de
            // cote ne changent rien non plus (les grilles du fil gardent ce que le maillage d'avant y a mis).
            let light = with.light.clone();
            let kept: [&Light; 9] = [&light; 9];
            for mask in [ALL_SECTIONS, 1 << 5, 0b111 << 10, 1 << 13, 1 << 23] {
                let with = mesh_sections(&chunks, ox, oz, None, Some(kept), mask);
                SKIP.store(false, Relaxed);
                let without = mesh_sections(&chunks, ox, oz, None, Some(kept), mask);
                SKIP.store(true, Relaxed);
                assert_eq!(with.is_some(), without.is_some(), "chunk {ox}, {oz}, tranches {mask:b}");
                if let (Some(a), Some(b)) = (with, without) {
                    assert!(bytes(&a) == bytes(&b), "chunk {ox}, {oz}, tranches {mask:b}");
                }
            }
        }
        assert!(skipped > 20 && wet > 0, "{skipped} tranches sautees, dont {wet} d'eau");
    }

    /// Mesure, pas un vrai test : `cargo test --release -p client -- --ignored --nocapture vitesse`.
    #[test]
    #[ignore]
    fn vitesse_de_maillage() {
        let mut chunks = HashMap::new();
        for cz in -3..4 {
            for cx in -3..4 {
                chunks.insert((cx, cz), shared::gen::generate(0, shared::gen::Seed::current(5), cx, cz));
            }
        }
        for round in 0..6 {
            // n° 91 : une fois sur deux sans sauter les tranches cachees, pour comparer.
            SKIP.store(round % 2 == 0, std::sync::atomic::Ordering::Relaxed);
            let t = web_time::Instant::now();
            let (mut n, mut tris) = (0, 0);
            for cz in -2..3 {
                for cx in -2..3 {
                    let m = mesh_chunk(&chunks, cx, cz, None).unwrap();
                    tris += (m.oi.len() + m.oc.len() + m.oi2.len() + m.ti.len()) / 3;
                    n += 1;
                }
            }
            let what = if round % 2 == 0 { "tranches cachees sautees" } else { "sans raccourci" };
            println!("maillage ({what}) : {:.2} ms par chunk, {} triangles en moyenne", t.elapsed().as_secs_f64() * 1000.0 / n as f64, tris / n);
        }
        SKIP.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Mesure : `cargo test --profile verif -p client -- --ignored --nocapture vitesse_d_une_tranche`.
    #[test]
    #[ignore]
    fn vitesse_d_une_tranche() {
        let mut chunks = HashMap::new();
        for cz in -2..3 {
            for cx in -2..3 {
                chunks.insert((cx, cz), shared::gen::generate(0, shared::gen::Seed::current(5), cx, cz));
            }
        }
        let mut lights = HashMap::new();
        for cz in -1..2 {
            for cx in -1..2 {
                lights.insert((cx, cz), mesh_chunk(&chunks, cx, cz, None).unwrap().light);
            }
        }
        let around: Vec<(i32, i32)> = (-1..2).flat_map(|dz| (-1..2).map(move |dx| (dx, dz))).collect();
        let kept: [&Light; 9] = std::array::from_fn(|k| &lights[&around[k]]);
        let avg = lights.values().map(|l: &Light| l.bytes()).sum::<usize>() / lights.len();
        println!("lumiere gardee : {avg} octets par chunk en moyenne, au lieu de {}", 16 * 16 * H);
        // Une fois pour rien : les grilles de travail du fil sont allouees.
        mesh_sections(&chunks, 0, 0, None, Some(kept), ALL_SECTIONS).unwrap();
        const N: u32 = 20;
        let t = web_time::Instant::now();
        let mut full = None;
        for _ in 0..N {
            full = mesh_sections(&chunks, 0, 0, None, Some(kept), ALL_SECTIONS);
        }
        let full = full.unwrap();
        println!("chunk entier, lumiere gardee : {:?} ({} carres)", t.elapsed() / N, full.ov.len() / 4);
        let t = web_time::Instant::now();
        for _ in 0..N {
            mesh_chunk(&chunks, 0, 0, None).unwrap();
        }
        println!("chunk entier, lumiere calculee : {:?}", t.elapsed() / N);
        let mut sum = std::time::Duration::ZERO;
        for s in 0..crate::gfx::SECTIONS {
            let t = web_time::Instant::now();
            let mut m = None;
            for _ in 0..N {
                m = mesh_sections(&chunks, 0, 0, None, Some(kept), 1 << s);
            }
            let m = m.unwrap();
            sum += t.elapsed() / N;
            println!("tranche {s} : {:?} ({} carres)", t.elapsed() / N, m.ov.len() / 4 + m.tv.len() / 4);
        }
        println!("les {} tranches une a une : {sum:?}", crate::gfx::SECTIONS);
    }

    /// Les trois modes des faces entre deux feuilles, comme le « leafCulling » d'Horizon.
    #[test]
    fn leaf_faces_follow_horizon_modes() {
        let mut chunks = HashMap::new();
        for cz in -1..2 {
            for cx in -1..2 {
                chunks.insert((cx, cz), Chunk::new());
            }
        }
        // Un cube de 4 x 4 x 4 feuilles, dans une seule tranche (16 a 31).
        let c = chunks.get_mut(&(0, 0)).unwrap();
        for y in 20..24 {
            for z in 2..6 {
                for x in 2..6 {
                    c.set(x, y, z, shared::woods::leaves(shared::woods::HINOKI));
                }
            }
        }
        let count = |mode: u8| {
            LEAF_FACES.store(mode, std::sync::atomic::Ordering::Relaxed);
            let m = mesh_chunk(&chunks, 0, 0, None).unwrap();
            m.ov.iter().filter(|v| (2.0..=6.0).contains(&v.pos[0]) && (20.0..=24.0).contains(&v.pos[1]) && (2.0..=6.0).contains(&v.pos[2])).count() / 4
        };
        let (all, hidden, hollow) = (count(LEAVES_ALL), count(LEAVES_HIDDEN), count(LEAVES_HOLLOW));
        LEAF_FACES.store(LEAVES_HOLLOW, std::sync::atomic::Ordering::Relaxed);
        // Toutes : 6 faces par feuille ; creux : la seule enveloppe ; cachees : l'enveloppe, et la premiere couche
        // de faces derriere elle (dans chaque rangee de 4, deux faces par direction).
        assert_eq!((all, hidden, hollow), (64 * 6, 16 * 6 * 2, 16 * 6));
    }

    /// E2b : le dessus de l'herbe, l'eau et le feuillage prennent la teinte de leur pays ; les flancs de l'herbe et
    /// la pierre non. Les teintes se lisent dans les pays, adoucies d'une colonne a l'autre.
    #[test]
    fn the_pays_tint_grass_leaves_and_water() {
        let mut chunks = HashMap::new();
        for cz in -1..2 {
            for cx in -1..2 {
                let mut c = Chunk::new();
                for z in 0..16 {
                    for x in 0..16 {
                        c.set(x, 10, z, STONE);
                    }
                }
                chunks.insert((cx, cz), c);
            }
        }
        let c = chunks.get_mut(&(0, 0)).unwrap();
        c.set(3, 11, 3, GRASS);
        c.set(6, 11, 6, WATER);
        // Une marche gorgee d'eau a cote de l'eau : son eau se dessine, teinte, et ne cache pas sa voisine par la
        // face commune.
        c.set(7, 11, 6, shared::woods::stairs(0));
        c.set_wet_i(idx(7, 11, 6), true);
        c.set(9, 11, 9, shared::woods::leaves(shared::woods::HINOKI));
        let red = [200, 100, 50, 255];
        let tn = Tints { cols: [[[red; 16]; 16]; 3], io: [[None; 4]; 4], io_water: red, arbres: None };
        let m = mesh_chunk(&chunks, 0, 0, Some(&tn)).unwrap();
        let at = |v: &[Vtx], x: f32, z: f32| v.iter().filter(|q| q.pos[0] >= x && q.pos[0] <= x + 1.0 && q.pos[2] >= z && q.pos[2] <= z + 1.0 && q.pos[1] > 10.5).map(|q| (q.pos[1], q.tint)).collect::<Vec<_>>();
        let grass = at(&m.ov, 3.0, 3.0);
        assert!(grass.iter().any(|g| g.0 > 11.9 && g.1 == red));
        // G79 : les flancs portent la teinte marquee : seule leur bordure d'herbe se colore.
        assert!(grass.iter().any(|g| g.0 < 11.1 && g.1 == [200, 100, 50, GRASS_SIDE_MARK]));
        assert!(at(&m.tv, 6.0, 6.0).iter().all(|w| w.1 == red) && !at(&m.tv, 6.0, 6.0).is_empty());
        assert!(at(&m.ov, 9.0, 9.0).iter().filter(|w| w.0 > 11.5).all(|w| w.1 == red));
        let wet = m.tv.iter().filter(|q| q.pos[0] >= 7.0 && q.pos[0] <= 8.0 && q.pos[2] >= 6.0 && q.pos[2] <= 7.0 && q.pos[1] > 10.5).collect::<Vec<_>>();
        assert!(!wet.is_empty() && wet.iter().all(|q| q.tint == red), "l'eau de la marche");
        assert!(!m.tv.chunks(4).any(|q| q.iter().all(|v| v.pos[0] == 7.0 && v.pos[2] >= 6.0 && v.pos[2] <= 7.0)), "pas de face entre les deux eaux");
        assert!(m.ov.iter().filter(|q| q.pos[1] < 10.5).all(|q| q.tint == crate::gfx::NO_TINT));
        // Lues dans le monde : au coeur d'un marais, l'herbe brune ; pres du centre d'une plaine, telle quelle.
        let seed = shared::gen::Seed::current(7);
        let find = |want: shared::gen::Pays| (0..400).flat_map(|r: i32| (-r..=r).map(move |a| (a * 16, r * 16))).find(|&(x, z)| (-2..=2).all(|i| (-2..=2).all(|j| shared::gen::pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap();
        let (sx, sz) = find(shared::gen::Pays::Swamp);
        let swamp = Tints::new(seed, sx >> 4, sz >> 4).at(Tint::GrassTop, 8, 8);
        let (px, pz) = find(shared::gen::Pays::Plains);
        let plain = Tints::new(seed, px >> 4, pz >> 4).at(Tint::GrassTop, 8, 8);
        assert!(plain.iter().take(3).all(|c| (126..=130).contains(c)), "{plain:?}");
        assert!(swamp[2] < 100 && swamp[0] < plain[0], "{swamp:?}");
    }
}
