//! n° 2 de l'audit Horizon : une face du terrain proche en un seul enregistrement de 24 octets, au lieu de ses
//! quatre sommets compacts (`gfx::TVtx`, 4 x 24 octets). Le shader (`terrain_vertex`) redeploie un enregistrement en
//! les mots memes de chacun des quatre sommets (`expand` fait de meme ici) ; un enregistrement n'est garde que s'il
//! redonne les quatre sommets bit pour bit : l'image ne change pas. Les autres faces (petites pieces, textures
//! partielles) gardent leurs quatre sommets, places apres les enregistrements de leur maillage ; leur enregistrement
//! dit ou (`FULL`).
//!
//! Comme Horizon, deux sortes d'enregistrements. La plupart des faces sont des faces de blocs sur la grille de 1/16
//! de bloc, une texture, une couleur et une teinte par face :
//!
//! - mot 0 : le coin bas de la face (x 9 bits, z 9 bits, y 13 bits, en seiziemes), `RAW` ;
//! - mot 1 : l'axe auquel elle est perpendiculaire, son etendue (1 a 16 seiziemes de chaque cote), d'ou partent ses
//!   coins et dans quel sens ils tournent, la page de l'atlas, le gris de sa couleur, le mouvement des coins 0 et 1 ;
//! - mot 2 : sa teinte (rgb), le mouvement des coins 2 et 3, la marque de la teinte (son alpha : `TINT_MARKS`) ;
//! - mot 3 : sa tuile dans la page, le rectangle de la tuile qu'elle montre (en 1/16), l'ombre des coins 0 et 1 ;
//! - mot 4 : la lumiere du ciel de chaque coin (6 bits : la somme de quatre niveaux), quel bord de la tuile prend
//!   chaque coin ;
//! - mot 5 : la lumiere des blocs de chaque coin, l'ombre des coins 2 et 3, `CROSS` et `FULL` eteints.
//!
//! Les plantes en croix (`CROSS`) : des faces debout, en travers du bloc, une seule lumiere :
//!
//! - mot 0 : le pied A (x et z en 2048e de bloc, comme les sommets) ;
//! - mot 1 : la hauteur du bas (20 bits), la hauteur de la face (12 bits) ;
//! - mot 2 : de A au pied B (x et z, 12 bits signes chacun), la page, d'ou partent les coins et dans quel sens ;
//! - mot 3 : la tuile et son rectangle (comme ci-dessus), l'ombre du bas et du haut ;
//! - mot 4 : quel bord de la tuile prend chaque coin, le gris, la lumiere du ciel, celle des blocs, le mouvement du
//!   bas, `RAW` ;
//! - mot 5 : la teinte, le mouvement du haut, la marque de la teinte, `CROSS`.
//!
//! La neige au sol (`CROSS` et `NAPPE`, voir `neige`) : un morceau du dessus d'un bloc, a quatre hauteurs :
//!
//! - mot 0 : son coin bas, comme une face (mais y en blocs et seiziemes de la neige la plus basse) ;
//! - mot 1 : la hauteur de chaque coin au-dessus (7 bits, en 64es de bloc), son etendue en x ;
//! - mot 2 : le gris de chaque coin (7 bits, depuis 128), son etendue en z ;
//! - mot 3 : le creux de chaque coin (4 bits), sa tuile et sa page, d'ou partent ses coins ;
//! - mots 4 et 5 : la lumiere du ciel, et celle des blocs, de chaque coin (6 bits) ; de combien de quarts de tour tourne sa tuile.
use crate::gfx::TVtx;

/// Le bit du mot 5 d'une face gardee en quatre sommets ; le mot 0 dit alors ou ils sont, en sommets, depuis le
/// debut de ceux du maillage.
pub const FULL: u32 = 1 << 31;
/// Le bit du mot 5 d'une plante en croix.
pub const CROSS: u32 = 1 << 30;
/// Avec `CROSS`, le bit du mot 5 d'un morceau de neige.
const NAPPE: u32 = 1 << 29;
/// Le bit (mot 0 d'une face, mot 4 d'une plante) d'une texture posee sans marge, au ras des bords de sa tuile.
const RAW: u32 = 1 << 31;

/// Les coins d'une face, dans l'ordre ou ils tournent : (du, dw) de chacun.
const ROUND: [[u32; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];

/// Les valeurs de `light[2]` (sans eclairage, ombre des coins : `mesh::TERRAIN` + n x `mesh::AO_STEP`), et de
/// `light[3]` (mouvement, marques), qu'un enregistrement sait dire : 3 bits par coin.
const SHADE_CODES: [u8; 8] = [0, 10, 35, 60, 85, 255, 0, 0];
const MOVE_CODES: [u8; 8] = [0, 16, 64, 96, 128, 250, 255, crate::liquides::LAVE];
/// L'alpha de la teinte : 255, ou une marque (254 : du feuillage, 250 : le cote d'un bloc d'herbe).
const TINT_MARKS: [u8; 4] = [255, 254, 250, 0];

/// Les mots d'un sommet compact.
pub fn words(v: &TVtx) -> [u32; 6] {
    bytemuck::cast(*v)
}

/// Le bord d'une tuile ou commence le `k`-ieme seizieme de sa texture, en 65536e de page : comme le fait le
/// maillage (`mesh::INSET` en dedans des bords, 1/32 de page par tuile) ; `raw` : sans marge.
fn uv_edge(k: u32, raw: bool) -> u32 {
    if raw {
        k * 128
    } else {
        (262144 + k * 1247232 + 5000) / 10000
    }
}

/// Le coin `c` d'un tour qui part de `start` dans le sens `dir` : (du, dw).
fn corner(start: u32, dir: u32, c: u32) -> [u32; 2] {
    ROUND[((start + if dir == 1 { 4 - c } else { c }) & 3) as usize]
}

/// La place dans l'atlas du coin `c` : la tuile et son rectangle (bits 0 a 25 de `t`), et quel bord il prend
/// (`sel`, 2 bits par coin).
fn texel(t: u32, sel: u32, c: u32, raw: bool) -> u32 {
    let (su, sv) = (sel >> (2 * c) & 1, sel >> (2 * c + 1) & 1);
    let (tu, tv) = (t & 31, t >> 5 & 31);
    let (au, bu, av, bv) = (t >> 10 & 15, (t >> 14 & 15) + 1, t >> 18 & 15, (t >> 22 & 15) + 1);
    let u = tu * 2048 + uv_edge(if su == 1 { bu } else { au }, raw);
    let v = tv * 2048 + uv_edge(if sv == 1 { bv } else { av }, raw);
    u | v << 16
}

fn tint(rgb: u32, mark: u32) -> u32 {
    (rgb & 0xFF_FFFF) | (TINT_MARKS[mark as usize] as u32) << 24
}

fn grey(g: u32) -> u32 {
    g | g << 8 | g << 16 | 255 << 24
}

fn light(sky: u32, block: u32, shade: u32, mov: u32) -> u32 {
    (sky * 17) >> 2 | ((block * 17) >> 2) << 8 | (SHADE_CODES[shade as usize] as u32) << 16 | (MOVE_CODES[mov as usize] as u32) << 24
}

/// Les mots du sommet `c` (0 a 3) de la face `r` (pas `FULL`) : ce que redonne le shader.
pub fn expand(r: &[u32; 6], c: u32) -> [u32; 6] {
    let [w0, w1, w2, w3, w4, w5] = *r;
    if w5 & CROSS != 0 && w5 & NAPPE != 0 {
        let d = corner(w3 >> 31 | 2, 1, c);
        let (gx, gz) = ((w0 & 511) + d[0] * ((w1 >> 28) + 1), (w0 >> 9 & 511) + d[1] * ((w2 >> 28) + 1));
        let y20 = (w0 >> 18 & 8191) * 128 + (w1 >> (7 * c) & 127) * 32;
        let p = [gx * 128, y20 >> 4, gz * 128, (y20 & 15) | (w3 >> 26 & 31) << 4];
        // (La texture suit le bloc : le bord de droite d'une case n'est pas celui de gauche de la suivante.)
        let (kx, kz) = (gx - (w0 & 511 & !15), gz - (w0 >> 9 & 511 & !15));
        let (ku, kv) = [(kx, kz), (kz, 16 - kx), (16 - kx, 16 - kz), (16 - kz, kx)][(w4 >> 24 & 3) as usize];
        let uv = ((w3 >> 16 & 31) * 2048 + uv_edge(ku, false)) | ((w3 >> 21 & 31) * 2048 + uv_edge(kv, false)) << 16;
        let lit = (w4 >> (6 * c) & 63) * 17 >> 2 | ((w5 >> (6 * c) & 63) * 17 >> 2) << 8 | (10 + 5 * (w3 >> (4 * c) & 15)) << 16;
        return [p[0] | p[1] << 16, p[2] | p[3] << 16, uv, grey(128 + (w2 >> (7 * c) & 127)), lit, tint(0x80_8080, 0)];
    }
    if w5 & CROSS != 0 {
        let [du, dw] = corner(w2 >> 29 & 3, w2 >> 31, c);
        let sext = |x: u32| ((x << 20) as i32 >> 20) as u32;
        let x = (w0 & 0xFFFF).wrapping_add(du.wrapping_mul(sext(w2 & 4095)));
        let z = (w0 >> 16).wrapping_add(du.wrapping_mul(sext(w2 >> 12 & 4095)));
        let y20 = (w1 & 0xF_FFFF) + dw * (w1 >> 20);
        let page = w2 >> 24 & 31;
        let p = [x, y20 >> 4, z, (y20 & 15) | page << 4];
        let lit = light(w4 >> 16 & 63, w4 >> 22 & 63, w3 >> (26 + 3 * dw) & 7, if dw == 1 { w5 >> 24 & 7 } else { w4 >> 28 & 7 });
        return [p[0] | p[1] << 16, p[2] | p[3] << 16, texel(w3, w4 & 255, c, w4 & RAW != 0), grey(w4 >> 8 & 255), lit, tint(w5, w5 >> 27 & 3)];
    }
    let (axis, eu, ew) = (w1 & 3, (w1 >> 2 & 15) + 1, (w1 >> 6 & 15) + 1);
    let [du, dw] = corner(w1 >> 10 & 3, w1 >> 12 & 1, c);
    let mut g = [w0 & 511, w0 >> 18 & 8191, w0 >> 9 & 511];
    let (u, w) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    g[u] += du * eu;
    g[w] += dw * ew;
    let page = w1 >> 13 & 31;
    let y20 = g[1] * 128;
    let p = [g[0] * 128, y20 >> 4, g[2] * 128, (y20 & 15) | page << 4];
    let shade = [w3 >> 26 & 7, w3 >> 29 & 7, w5 >> 24 & 7, w5 >> 27 & 7][c as usize];
    let mov = [w1 >> 26 & 7, w1 >> 29 & 7, w2 >> 24 & 7, w2 >> 27 & 7][c as usize];
    let lit = light(w4 >> (6 * c) & 63, w5 >> (6 * c) & 63, shade, mov);
    [p[0] | p[1] << 16, p[2] | p[3] << 16, texel(w3, w4 >> 24, c, w0 & RAW != 0), grey(w1 >> 18 & 255), lit, tint(w2, w2 >> 30)]
}

/// Le tour des coins d'apres le (du, dw) de chacun : d'ou il part, dans quel sens.
fn round_of(steps: [[u32; 2]; 4]) -> Option<(u32, u32)> {
    let s: Vec<u32> = steps.iter().map(|d| ROUND.iter().position(|r| r == d).map(|k| k as u32)).collect::<Option<_>>()?;
    let start = s[0];
    if (0..4).all(|c| s[c as usize] == (start + c) & 3) {
        Some((start, 0))
    } else if (0..4).all(|c| s[c as usize] == (start + 4 - c) & 3) {
        Some((start, 1))
    } else {
        None
    }
}

/// L'enregistrement de la face `q` (ses quatre sommets), s'il les redonne exactement.
pub fn pack_quad(q: &[TVtx]) -> Option<[u32; 6]> {
    pack_face(q).or_else(|| nappe(q))
}

/// Un morceau de neige : un rectangle du dessus d'un bloc, sans en sortir, sur la grille de 1/16, ses coins chacun a sa hauteur.
fn nappe(q: &[TVtx]) -> Option<[u32; 6]> {
    let c0 = q[0];
    if q.iter().any(|v| v.tint != crate::gfx::NO_TINT || v.light[3] != 0 || v.p[0] % 128 != 0 || v.p[2] % 128 != 0 || v.color[0] < 128) {
        return None;
    }
    let bornes = |k: usize| (q.iter().map(|v| v.p[k] as u32 / 128).min().unwrap_or(0), q.iter().map(|v| v.p[k] as u32 / 128).max().unwrap_or(0));
    let ((x0, x1), (z0, z1)) = (bornes(0), bornes(2));
    let y = |v: &TVtx| (v.p[1] as u32) << 4 | (v.p[3] as u32 & 15);
    let y0 = q.iter().map(y).min()? / 128;
    let dedans = |a: u32, b: u32| a < b && b <= (a & !15) + 16 && a <= 511;
    if !dedans(x0, x1) || !dedans(z0, z1) || y0 > 8191 {
        return None;
    }
    let mut r = [x0 | z0 << 9 | y0 << 18, (x1 - x0 - 1) << 28, (z1 - z0 - 1) << 28, 0, 0, CROSS | NAPPE];
    for (c, v) in q.iter().enumerate() {
        let haut = (y(v) - y0 * 128) / 32;
        if haut > 127 {
            return None;
        }
        r[1] |= haut << (7 * c);
        r[2] |= (v.color[0] as u32 - 128) << (7 * c);
        r[3] |= ((v.light[2] as u32).saturating_sub(10) / 5).min(15) << (4 * c);
        for (k, x) in [(4, v.light[0]), (5, v.light[1])] {
            r[k] |= (x as u32 * 4).div_ceil(17).min(63) << (6 * c);
        }
    }
    let (u, v) = (q.iter().map(|v| v.uv[0]).min()? as u32 >> 11, q.iter().map(|v| v.uv[1]).min()? as u32 >> 11);
    // (Le premier coin dit d'ou l'on part : le troisieme du tour, ou le quatrieme.)
    r[3] |= u << 16 | v << 21 | (c0.p[3] as u32 >> 4 & 31) << 26 | ((c0.p[0] as u32 / 128 == x0) as u32) << 31;
    (0..4).map(|tour| [r[0], r[1], r[2], r[3], r[4] | tour << 24, r[5]]).find(|r| (0..4).all(|c| expand(r, c) == words(&q[c as usize])))
}

/// Une face de bloc, ou une plante.
fn pack_face(q: &[TVtx]) -> Option<[u32; 6]> {
    let c0 = q[0];
    if q.iter().any(|v| v.color != c0.color || v.tint != c0.tint || v.p[3] >> 4 != c0.p[3] >> 4) {
        return None;
    }
    let [r, g, b, a] = c0.color;
    if r != g || g != b || a != 255 {
        return None;
    }
    let mark = TINT_MARKS.iter().position(|&m| m == c0.tint[3])? as u32;
    let page = (c0.p[3] >> 4) as u32;
    if page > 31 {
        return None;
    }
    // La texture : une tuile, deux bords de chaque cote (en dedans de la marge, ou au ras) ; le bord de chaque coin.
    let (umin, umax) = (q.iter().map(|v| v.uv[0]).min()? as u32, q.iter().map(|v| v.uv[0]).max()? as u32);
    let (vmin, vmax) = (q.iter().map(|v| v.uv[1]).min()? as u32, q.iter().map(|v| v.uv[1]).max()? as u32);
    let (tu, tv) = (umin >> 11, vmin >> 11);
    let edges = |raw: bool| {
        let edge = |x: u32, tile: u32| x.checked_sub(tile * 2048).and_then(|o| (0..=16).find(|&k| uv_edge(k, raw) == o));
        let (au, av) = (edge(umin, tu)?, edge(vmin, tv)?);
        let bu = if umax == umin { 16 } else { edge(umax, tu)? };
        let bv = if vmax == vmin { 16 } else { edge(vmax, tv)? };
        (au <= 15 && av <= 15 && bu > 0 && bv > 0).then_some(tu | tv << 5 | au << 10 | (bu - 1) << 14 | av << 18 | (bv - 1) << 22)
    };
    let (tex, raw) = match edges(false) {
        Some(t) => (t, 0),
        None => (edges(true)?, RAW),
    };
    let mut sel = 0u32;
    for (c, v) in q.iter().enumerate() {
        sel |= ((v.uv[0] as u32 != umin) as u32) << (2 * c) | ((v.uv[1] as u32 != vmin) as u32) << (2 * c + 1);
    }
    // La lumiere : les deux premieres en 6 bits, les deux autres par leur code.
    let six = |x: u8| (0..64u32).find(|&k| (k * 17) >> 2 == x as u32);
    let code = |t: &[u8; 8], x: u8| t.iter().position(|&y| y == x).map(|k| k as u32);
    let mut lit = [[0u32; 4]; 4];
    for (c, v) in q.iter().enumerate() {
        lit[c] = [six(v.light[0])?, six(v.light[1])?, code(&SHADE_CODES, v.light[2])?, code(&MOVE_CODES, v.light[3])?];
    }
    let tint = c0.tint[0] as u32 | (c0.tint[1] as u32) << 8 | (c0.tint[2] as u32) << 16;
    let pos: Vec<[u32; 3]> = q.iter().map(|v| [v.p[0] as u32, (v.p[1] as u32) << 4 | (v.p[3] as u32 & 15), v.p[2] as u32]).collect();
    let mut rec = rect(&pos, page, r as u32, tint, mark, tex, sel, &lit).or_else(|| cross(&pos, page, r as u32, tint, mark, tex, sel, &lit))?;
    if raw != 0 {
        rec[if rec[5] & CROSS != 0 { 4 } else { 0 }] |= RAW;
    }
    (0..4).all(|c| expand(&rec, c) == words(&q[c as usize])).then_some(rec)
}

/// Une face sur la grille de 1/16 de bloc, perpendiculaire a un axe.
#[allow(clippy::too_many_arguments)]
fn rect(pos: &[[u32; 3]], page: u32, grey: u32, tint: u32, mark: u32, tex: u32, sel: u32, lit: &[[u32; 4]; 4]) -> Option<[u32; 6]> {
    if pos.iter().flatten().any(|x| x % 128 != 0) {
        return None;
    }
    let p: Vec<[u32; 3]> = pos.iter().map(|c| c.map(|x| x / 128)).collect();
    let axis = (0..3).find(|&a| p.iter().all(|c| c[a] == p[0][a]))?;
    let (u, w) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    let lo = |d: usize| p.iter().map(|c| c[d]).min().unwrap_or(0);
    let hi = |d: usize| p.iter().map(|c| c[d]).max().unwrap_or(0);
    let (eu, ew) = (hi(u) - lo(u), hi(w) - lo(w));
    if !(1..=16).contains(&eu) || !(1..=16).contains(&ew) {
        return None;
    }
    let mut base = [0u32; 3];
    base[axis] = p[0][axis];
    base[u] = lo(u);
    base[w] = lo(w);
    if base[0] > 511 || base[2] > 511 || base[1] > 8191 {
        return None;
    }
    let (start, dir) = round_of(std::array::from_fn(|c| [(p[c][u] != base[u]) as u32, (p[c][w] != base[w]) as u32]))?;
    let sky = (0..4).fold(0, |a, c| a | lit[c][0] << (6 * c));
    let block = (0..4).fold(0, |a, c| a | lit[c][1] << (6 * c));
    let (sh, mv) = (lit.map(|l| l[2]), lit.map(|l| l[3]));
    Some([
        base[0] | base[2] << 9 | base[1] << 18,
        axis as u32 | (eu - 1) << 2 | (ew - 1) << 6 | start << 10 | dir << 12 | page << 13 | grey << 18 | mv[0] << 26 | mv[1] << 29,
        tint | mv[2] << 24 | mv[3] << 27 | mark << 30,
        tex | sh[0] << 26 | sh[1] << 29,
        sky | sel << 24,
        block | sh[2] << 24 | sh[3] << 27,
    ])
}

/// Une face debout en travers du bloc (une plante en croix) : deux pieds, deux hauteurs, une lumiere.
#[allow(clippy::too_many_arguments)]
fn cross(pos: &[[u32; 3]], page: u32, grey: u32, tint: u32, mark: u32, tex: u32, sel: u32, lit: &[[u32; 4]; 4]) -> Option<[u32; 6]> {
    let a = pos[0];
    let b = *pos.iter().find(|c| c[0] != a[0] || c[2] != a[2])?;
    let (y0, y1) = (pos.iter().map(|c| c[1]).min()?, pos.iter().map(|c| c[1]).max()?);
    let (dx, dz) = (b[0] as i32 - a[0] as i32, b[2] as i32 - a[2] as i32);
    if !(-2048..2048).contains(&dx) || !(-2048..2048).contains(&dz) || y1 - y0 > 4095 || y1 == y0 {
        return None;
    }
    let mut steps = [[0u32; 2]; 4];
    for (s, c) in steps.iter_mut().zip(pos) {
        let du = if [c[0], c[2]] == [a[0], a[2]] {
            0
        } else if [c[0], c[2]] == [b[0], b[2]] {
            1
        } else {
            return None;
        };
        *s = [du, (c[1] == y1) as u32];
    }
    let (start, dir) = round_of(steps)?;
    // Une lumiere ; l'ombre et le mouvement du bas, puis du haut.
    if lit.iter().any(|l| l[0] != lit[0][0] || l[1] != lit[0][1]) {
        return None;
    }
    let (mut sh, mut mv) = ([None; 2], [None; 2]);
    for (s, l) in steps.iter().zip(lit) {
        let k = s[1] as usize;
        if *sh[k].get_or_insert(l[2]) != l[2] || *mv[k].get_or_insert(l[3]) != l[3] {
            return None;
        }
    }
    let (sh, mv) = (sh.map(|x| x.unwrap_or(0)), mv.map(|x| x.unwrap_or(0)));
    Some([
        a[0] | a[2] << 16,
        y0 | (y1 - y0) << 20,
        (dx as u32 & 4095) | (dz as u32 & 4095) << 12 | page << 24 | start << 29 | dir << 31,
        tex | sh[0] << 26 | sh[1] << 29,
        sel | grey << 8 | lit[0][0] << 16 | lit[0][1] << 22 | mv[0] << 28,
        tint | mv[1] << 24 | mark << 27 | CROSS,
    ])
}

/// Les faces de `verts` (quatre sommets chacune) : un enregistrement chacune, et les sommets de celles qu'aucun ne
/// redonne (`FULL` : le mot 0 dit ou elles sont dans cette liste-la).
pub fn compact(verts: &[TVtx]) -> (Vec<[u32; 6]>, Vec<TVtx>) {
    let mut recs = Vec::with_capacity(verts.len() / 4);
    let mut full = Vec::new();
    for q in verts.chunks_exact(4) {
        match pack_quad(q) {
            Some(r) => recs.push(r),
            None => {
                recs.push([full.len() as u32, 0, 0, 0, 0, FULL]);
                full.extend_from_slice(q);
            }
        }
    }
    (recs, full)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque face du terrain redonne ses quatre sommets, bit pour bit ; presque toutes en un enregistrement.
    #[test]
    fn les_faces_compactes_redonnent_leurs_sommets() {
        use std::collections::HashMap;
        let seed = shared::gen::Seed::current(5);
        let (mut quads, mut fulls) = ([0; 2], [0; 2]);
        for k in 0..12 {
            // Des pays differents : plaines, forets, eau, montagnes.
            let (cx, cz) = ((k * 37) % 300 - 150, (k * 91) % 300 - 150);
            let mut chunks = HashMap::new();
            for dz in -1..2 {
                for dx in -1..2 {
                    chunks.insert((cx + dx, cz + dz), shared::gen::generate(0, seed, cx + dx, cz + dz));
                }
            }
            let m = crate::mesh::mesh_chunk(&chunks, cx, cz, None).expect("maillage");
            let p = crate::gfx::pack(&m, cx as f32 * 16.0, cz as f32 * 16.0);
            for (sorte, verts) in [&p.ov, &p.tv].into_iter().enumerate() {
                let (recs, full) = compact(verts);
                assert_eq!(recs.len() * 4, verts.len());
                for (q, r) in verts.chunks_exact(4).zip(&recs) {
                    for c in 0..4 {
                        let got = if r[5] & FULL != 0 { words(&full[(r[0] + c) as usize]) } else { expand(r, c) };
                        assert_eq!(got, words(&q[c as usize]));
                    }
                }
                quads[sorte] += recs.len();
                fulls[sorte] += full.len() / 4;
            }
        }
        // Un enregistrement par face, plus quatre sommets pour les autres : pres de quatre fois moins qu'avant (les
        // plantes en croix comprises). L'eau porte a chaque point sa pente et sa houle : seule celle du large y tient.
        let slots = |k: usize| quads[k] + fulls[k] * 4;
        for (k, nom) in ["blocs", "eau"].into_iter().enumerate() {
            println!("{nom} : {} faces, {} en sommets, {:.2} fois moins de place", quads[k], fulls[k], (quads[k] * 4) as f64 / slots(k) as f64);
        }
        assert!(slots(0) * 37 < quads[0] * 40, "blocs : {} faces, {} en sommets", quads[0], fulls[0]);
        assert!(slots(1) < quads[1] * 4, "eau : {} faces, {} en sommets", quads[1], fulls[1]);
    }

    #[test]
    fn les_bords_des_tuiles_sont_ceux_du_maillage() {
        assert_eq!((uv_edge(0, false), uv_edge(8, false), uv_edge(16, false)), (26, 1024, 2022));
        assert_eq!((uv_edge(0, true), uv_edge(16, true)), (0, 2048));
    }
}
