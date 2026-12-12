//! La resolution des textures des blocs : 16, 32, 64 ou 128 pixels de cote (Parametres > Textures).
//!
//! Le jeu dessine ses blocs en 32 x 32, ranges dans des cases de 64 pixels de l'atlas. A partir de ce dessin :
//! - 16 x 16 : chaque carre de deux pixels du dessin devient un seul pixel (le plus proche de leur moyenne) ;
//! - 32 x 32 : le dessin tel quel ;
//! - 64 x 64 : chaque pixel du dessin se partage en quatre, avec son relief (un liseré clair du cote de la
//!   lumiere, une ombre de l'autre, la ou il depasse ses voisins) et un grain fin ;
//! - 128 x 128 : le meme travail en seize sous-pixels, dans un atlas deux fois plus grand (ordinateur seulement,
//!   au lancement du jeu). Un pack de ressources dessine en 128 s'y affiche a pleine resolution.
//!
//! Seules les textures des blocs pleins changent : les objets, l'interface et les creatures gardent leur dessin.

use crate::atlas::{Img, AT, PAGES, TILE};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

/// Les niveaux, dans l'ordre des reglages.
pub const LEVELS: [&str; 4] = ["16 x 16", "32 x 32", "64 x 64", "128 x 128"];
/// Le niveau des cartes graphiques d'ordinateur ; les telephones et le web restent au dessin du jeu.
pub const DEFAULT: u8 = if crate::plat::WEB || cfg!(any(target_os = "android", target_os = "ios", target_os = "tvos")) { 1 } else { 2 };
/// Le niveau 128 demande un atlas de 4096 pixels par couche (pres de 800 Mo de memoire graphique).
pub const HD: u8 = 3;
/// Le 128 n'est propose que sur ordinateur.
pub const HD_OFFERED: bool = !crate::plat::WEB && !cfg!(any(target_os = "android", target_os = "ios", target_os = "tvos"));

/// Le niveau applique a l'atlas en memoire.
static LEVEL: AtomicU8 = AtomicU8::new(1);

pub fn level() -> u8 {
    LEVEL.load(Ordering::Relaxed)
}

pub fn set_level(l: u8) {
    LEVEL.store(l.min(3), Ordering::Relaxed);
}

/// Le facteur de l'atlas de la carte graphique : 2 quand il a ete cree pour le 128 (au lancement).
static SCALE: AtomicU8 = AtomicU8::new(1);

pub fn scale() -> usize {
    SCALE.load(Ordering::Relaxed) as usize
}

pub fn set_scale(k: usize) {
    SCALE.store(k.clamp(1, 2) as u8, Ordering::Relaxed);
}

/// Les cases d'un pack de ressources dessinees en 128 (cote 2 x TILE), par numero de tuile.
static HD_TILES: Mutex<Option<HashMap<u16, Vec<u8>>>> = Mutex::new(None);

pub fn clear_hd() {
    if let Ok(mut m) = HD_TILES.lock() {
        *m = None;
    }
    if let Ok(mut m) = RELIEF_TILES.lock() {
        *m = None;
    }
}

/// Les cases du relief d'un pack (`textures/relief.png`) : 64 pixels de cote, RGBA (hauteur, brillance, lueur).
static RELIEF_TILES: Mutex<Option<HashMap<u16, Vec<u8>>>> = Mutex::new(None);

/// Garde la case `tile` du relief d'un pack.
pub fn put_relief(tile: u16, px: Vec<u8>) {
    if let Ok(mut m) = RELIEF_TILES.lock() {
        m.get_or_insert_with(HashMap::new).insert(tile, px);
    }
}

/// La carte de relief de l'atlas, faite avec lui (`make_relief`) : la carte graphique la prend a l'envoi de l'atlas.
static RELIEF: Mutex<Option<std::sync::Arc<Vec<u8>>>> = Mutex::new(None);

pub fn relief_map() -> Option<std::sync::Arc<Vec<u8>>> {
    RELIEF.lock().ok().and_then(|r| r.clone())
}

/// Les tuiles des blocs qui brillent d'eux-memes (lave, lanternes, torches, feu...) : leurs pixels clairs
/// rayonnent un halo (voir la passe finale).
pub fn glow_tiles() -> &'static [bool] {
    static SET: OnceLock<Vec<bool>> = OnceLock::new();
    SET.get_or_init(|| {
        use shared::blocks;
        let mut set = vec![false; PAGES * 1024];
        for b in blocks::base_ids() {
            for m in 0..16 {
                if blocks::emit(b, m) < 7 {
                    continue;
                }
                for f in 0..6 {
                    let t = blocks::tile(b, m, f) as usize;
                    if t < set.len() && t / 1024 != 1 {
                        set[t] = true;
                    }
                }
            }
        }
        set
    })
}

/// Les dessins par formules encore en place dans l'atlas (un pack ne les a pas recouverts), par tuile.
fn live_natives(img: &[u8]) -> Vec<(u16, crate::pixels::Recipe)> {
    let tiles = img.len() / (AT * 4) / TILE * 32;
    crate::pixels::natives()
        .into_iter()
        .filter(|(t, sum, _)| (*t as usize) < tiles && crate::pixels::tile_sum(img, *t) == *sum)
        .map(|(t, _, r)| (t, r))
        .collect()
}

/// Le relief de toute la carte, d'apres l'atlas a la resolution du dessin : une image RGBA comme l'atlas (les pages
/// empilees, AT de large, des tuiles de 64), ou R est la hauteur (0 au creux, 255 au sommet), G la brillance, B la
/// lueur (les pixels qui rayonnent). Les blocs dessines par formules donnent leur vraie hauteur ; un pack peut donner
/// la sienne (`textures/relief.png`) ; ailleurs, la clarte de chaque pixel, rapportee a celle de sa tuile.
pub fn make_relief(img: &Img) {
    let pages = img.0.len() / (AT * AT * 4);
    let mut out = vec![0u8; AT * AT * pages * 4];
    let level = level();
    let res = if level >= 2 { TILE } else { TILE / 2 };
    let natives: HashMap<u16, crate::pixels::Recipe> = live_natives(&img.0).into_iter().collect();
    let packed = RELIEF_TILES.lock().ok().and_then(|m| m.clone()).unwrap_or_default();
    let glow = glow_tiles();
    for t in 0..pages * 1024 {
        if t / 1024 == 1 {
            continue;
        }
        let px = read_tile(img, t);
        let mut tile = match (packed.get(&(t as u16)), natives.get(&(t as u16))) {
            (Some(p), _) => p.clone(),
            (None, Some(recipe)) => {
                let art = recipe(res);
                let k = TILE / res;
                let mut v = vec![0u8; TILE * TILE * 4];
                for y in 0..TILE {
                    for x in 0..TILE {
                        let i = (y / k) * res + x / k;
                        let o = (y * TILE + x) * 4;
                        v[o..o + 4].copy_from_slice(&[art.h[i], art.shine[i], 0, 255]);
                    }
                }
                v
            }
            (None, None) => lum_relief(&px),
        };
        if glow.get(t).copied().unwrap_or(false) {
            for (o, p) in tile.chunks_mut(4).zip(px.chunks(4)) {
                if p[3] > 128 {
                    let l = (p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) / 255.0;
                    o[2] = (((l - 0.4) / 0.35).clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }
        let (ox, oy) = origin(t);
        for y in 0..TILE {
            let i = ((oy + y) * AT + ox) * 4;
            out[i..i + TILE * 4].copy_from_slice(&tile[y * TILE * 4..(y + 1) * TILE * 4]);
        }
    }
    if let Ok(mut r) = RELIEF.lock() {
        *r = Some(std::sync::Arc::new(out));
    }
}

/// Le relief d'une tuile sans hauteur connue : la clarte de chaque pixel, rapportee a la moyenne de la tuile.
pub fn lum_relief(px: &[u8]) -> Vec<u8> {
    let luma = |p: &[u8]| (p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) / 255.0;
    let (mut sum, mut n) = (0.0, 0.0);
    for p in px.chunks(4).filter(|p| p[3] > 128) {
        sum += luma(p);
        n += 1.0;
    }
    let mean = if n > 0.0 { sum / n } else { 0.5 };
    px.chunks(4).flat_map(|p| {
        let h = if p[3] > 128 { ((0.5 + (luma(p) - mean) * 1.6).clamp(0.0, 1.0) * 255.0) as u8 } else { 0 };
        [h, 0, 0, 255]
    }).collect()
}

/// Le relief d'une page entiere de tuiles (celle des mods), d'apres leur clarte.
pub fn lum_page(page: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; AT * AT * 4];
    for t in 0..1024 {
        let (ox, oy) = ((t % 32) * TILE, (t / 32) * TILE);
        let mut px = Vec::with_capacity(TILE * TILE * 4);
        for y in 0..TILE {
            let i = ((oy + y) * AT + ox) * 4;
            px.extend_from_slice(&page[i..i + TILE * 4]);
        }
        let r = lum_relief(&px);
        for y in 0..TILE {
            let i = ((oy + y) * AT + ox) * 4;
            out[i..i + TILE * 4].copy_from_slice(&r[y * TILE * 4..(y + 1) * TILE * 4]);
        }
    }
    out
}

/// Garde la case `tile` d'un atlas deux fois plus grand (pack de ressources en 128).
pub fn put_hd(tile: u16, px: Vec<u8>) {
    if let Ok(mut m) = HD_TILES.lock() {
        m.get_or_insert_with(HashMap::new).insert(tile, px);
    }
}

/// Les tuiles des blocs pleins : celles qu'un cube montre sur l'une de ses faces, quel que soit son etat.
pub fn block_tiles() -> &'static [bool] {
    static SET: OnceLock<Vec<bool>> = OnceLock::new();
    SET.get_or_init(|| {
        use shared::blocks::{self, Shape};
        let mut set = vec![false; PAGES * 1024];
        for b in blocks::base_ids() {
            if !matches!(blocks::shape(b), Shape::Cube | Shape::Slab | Shape::Stairs) || b == blocks::WATER || b == blocks::LAVA {
                continue;
            }
            for m in 0..16 {
                for f in 0..6 {
                    let t = blocks::tile(b, m, f) as usize;
                    // La page des mods n'en fait jamais partie.
                    if t < set.len() && t / 1024 != 1 {
                        set[t] = true;
                    }
                }
            }
        }
        set
    })
}

/// Le coin haut-gauche d'une tuile dans l'atlas (les pages empilees).
fn origin(tile: usize) -> (usize, usize) {
    ((tile % 32) * TILE, (tile / 32) * TILE)
}

fn read_tile(img: &Img, tile: usize) -> Vec<u8> {
    let (ox, oy) = origin(tile);
    let mut out = Vec::with_capacity(TILE * TILE * 4);
    for y in 0..TILE {
        let i = ((oy + y) * AT + ox) * 4;
        out.extend_from_slice(&img.0[i..i + TILE * 4]);
    }
    out
}

fn write_tile(img: &mut Img, tile: usize, px: &[u8]) {
    let (ox, oy) = origin(tile);
    for y in 0..TILE {
        let i = ((oy + y) * AT + ox) * 4;
        img.0[i..i + TILE * 4].copy_from_slice(&px[y * TILE * 4..(y + 1) * TILE * 4]);
    }
}

/// Applique le niveau choisi aux tuiles des blocs de l'atlas (a appeler une fois l'atlas complet).
/// Au niveau 128, quand la carte a un atlas double, le travail se fait a l'envoi (`page_hd`).
pub fn apply(img: &mut Img) {
    let level = level();
    if level == 1 || (level == HD && scale() == 2) {
        return;
    }
    let tiles = img.0.len() / (AT * 4) / TILE * 32;
    // Les blocs dessines par formules se redessinent a 64 (avant toute retouche de l'atlas : leur empreinte doit etre
    // celle du dessin en 32).
    let natives: HashMap<u16, crate::pixels::Recipe> = if level >= 2 { live_natives(&img.0).into_iter().collect() } else { HashMap::new() };
    for (t, on) in block_tiles().iter().enumerate() {
        if !*on || t >= tiles {
            continue;
        }
        if let Some(recipe) = natives.get(&(t as u16)) {
            write_tile(img, t, &recipe(TILE).rgba());
            continue;
        }
        let px = read_tile(img, t);
        let out = if level == 0 { reduce(&px, 16) } else { detail(&px, TILE, t as u32) };
        write_tile(img, t, &out);
    }
}

/// Le niveau 16 : chaque carre devient le pixel le plus proche de sa moyenne (les couleurs restent celles du dessin).
fn reduce(px: &[u8], n: usize) -> Vec<u8> {
    let b = TILE / n;
    let mut out = px.to_vec();
    for cy in 0..n {
        for cx in 0..n {
            let (mut sum, mut seen) = ([0u32; 4], 0u32);
            for y in 0..b {
                for x in 0..b {
                    let i = ((cy * b + y) * TILE + cx * b + x) * 4;
                    for k in 0..4 {
                        sum[k] += px[i + k] as u32;
                    }
                    seen += 1;
                }
            }
            let mean = sum.map(|v| (v / seen) as i32);
            let mut best = (i32::MAX, 0usize);
            for y in 0..b {
                for x in 0..b {
                    let i = ((cy * b + y) * TILE + cx * b + x) * 4;
                    let d: i32 = (0..4).map(|k| (px[i + k] as i32 - mean[k]).pow(2)).sum();
                    if d < best.0 {
                        best = (d, i);
                    }
                }
            }
            let c = [px[best.1], px[best.1 + 1], px[best.1 + 2], px[best.1 + 3]];
            for y in 0..b {
                for x in 0..b {
                    let i = ((cy * b + y) * TILE + cx * b + x) * 4;
                    out[i..i + 4].copy_from_slice(&c);
                }
            }
        }
    }
    out
}

fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x8DA6_B343) ^ y.wrapping_mul(0xD816_3841) ^ seed.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^ (h >> 15)
}

/// La resolution du dessin d'une tuile : 32 quand chaque pixel du dessin y occupe un carre de deux (le dessin du
/// jeu), 64 sinon (une tuile peinte a pleine resolution, par un pack par exemple).
fn art_res(px: &[u8]) -> usize {
    for y in (0..TILE).step_by(2) {
        for x in (0..TILE).step_by(2) {
            let i = (y * TILE + x) * 4;
            for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                let j = ((y + dy) * TILE + x + dx) * 4;
                if px[i..i + 4] != px[j..j + 4] {
                    return TILE;
                }
            }
        }
    }
    TILE / 2
}

/// Le relief d'une tuile de `TILE` pixels, rendu en `out` pixels de cote : chaque pixel du dessin se partage en
/// sous-pixels ; ceux du bord qui regarde la lumiere (en haut a gauche) s'eclaircissent la ou le pixel depasse son
/// voisin, ceux de l'autre bord s'assombrissent, et ceux qui sont dans l'ombre d'un voisin plus haut aussi. Un grain
/// fin, propre a chaque tuile, casse les aplats. La transparence ne change pas.
pub fn detail(px: &[u8], out: usize, seed: u32) -> Vec<u8> {
    let n = art_res(px);
    let step = TILE / n;
    let sub = out / n;
    let at = |x: usize, y: usize| ((y * step) * TILE + x * step) * 4;
    let luma = |i: usize| (px[i] as f32 * 0.299 + px[i + 1] as f32 * 0.587 + px[i + 2] as f32 * 0.114) / 255.0;
    // La hauteur de chaque pixel du dessin : sa clarte ; les pixels transparents n'en ont pas.
    let h: Vec<Option<f32>> = (0..n * n).map(|k| { let i = at(k % n, k / n); (px[i + 3] >= 250).then(|| luma(i)) }).collect();
    let hn = |x: i32, y: i32| h[(y.rem_euclid(n as i32) as usize) * n + x.rem_euclid(n as i32) as usize];
    // Plus de sous-pixels : un liseré plus fin, donc un peu plus marque ; le grain s'adoucit d'autant.
    let (lift, shadow, grain) = if sub >= 4 { (1.25, 0.7, 0.05) } else if sub >= 2 { (1.0, 0.55, 0.045) } else { (0.0, 0.0, 0.035) };
    let mut res = vec![0u8; out * out * 4];
    for y in 0..n {
        for x in 0..n {
            let i = at(x, y);
            let here = h[y * n + x];
            for v in 0..sub {
                for u in 0..sub {
                    let (ox, oy) = (x * sub + u, y * sub + v);
                    let o = (oy * out + ox) * 4;
                    res[o..o + 4].copy_from_slice(&px[i..i + 4]);
                    let Some(hh) = here else { continue };
                    let mut f = 1.0 + ((hash(ox as u32, oy as u32, seed) & 0xFFFF) as f32 / 65535.0 - 0.5) * grain * 2.0;
                    let mut edge = |nb: Option<f32>, lit: bool| {
                        let Some(nb) = nb else { return };
                        let d = hh - nb;
                        if lit {
                            f += lift * d.max(0.0) - shadow * (-d).max(0.0);
                        } else {
                            f -= lift * d.max(0.0);
                        }
                    };
                    if sub > 1 {
                        let (xi, yi) = (x as i32, y as i32);
                        if v == 0 {
                            edge(hn(xi, yi - 1), true);
                        }
                        if u == 0 {
                            edge(hn(xi - 1, yi), true);
                        }
                        if v == sub - 1 {
                            edge(hn(xi, yi + 1), false);
                        }
                        if u == sub - 1 {
                            edge(hn(xi + 1, yi), false);
                        }
                    }
                    let f = f.clamp(0.72, 1.3);
                    for k in 0..3 {
                        res[o + k] = (px[i + k] as f32 * f).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    res
}

/// Une page de l'atlas en 128 : un carre de 2 x AT pixels. Les tuiles des blocs prennent leur relief en 128 (ou le
/// dessin d'un pack en 128) ; le reste est agrandi tel quel.
pub fn page_hd(img: &[u8], page: usize) -> Vec<u8> {
    let (k, side) = (2usize, 2 * AT);
    let mut out = vec![0u8; side * side * 4];
    let src = &img[page * AT * AT * 4..(page + 1) * AT * AT * 4];
    for y in 0..AT {
        for x in 0..AT {
            let i = (y * AT + x) * 4;
            for dy in 0..k {
                let o = ((y * k + dy) * side + x * k) * 4;
                out[o..o + 4].copy_from_slice(&src[i..i + 4]);
                out[o + 4..o + 8].copy_from_slice(&src[i..i + 4]);
            }
        }
    }
    let level = level();
    let hd = HD_TILES.lock().ok().and_then(|m| m.clone()).unwrap_or_default();
    let blocks = block_tiles();
    let natives: HashMap<u16, crate::pixels::Recipe> = if level == HD { live_natives(img).into_iter().filter(|(t, _)| *t as usize / 1024 == page).collect() } else { HashMap::new() };
    for t in page * 1024..(page + 1) * 1024 {
        let custom = if level >= 2 { hd.get(&(t as u16)).cloned() } else { None };
        let tile = match custom {
            Some(px) => px,
            None if natives.contains_key(&(t as u16)) => natives[&(t as u16)](2 * TILE).rgba(),
            None if level == HD && blocks.get(t).copied().unwrap_or(false) => {
                let (ox, oy) = ((t % 32) * TILE, (t % 1024 / 32) * TILE);
                let mut px = Vec::with_capacity(TILE * TILE * 4);
                for y in 0..TILE {
                    let i = ((oy + y) * AT + ox) * 4;
                    px.extend_from_slice(&src[i..i + TILE * 4]);
                }
                detail(&px, 2 * TILE, t as u32)
            }
            None => continue,
        };
        let (ox, oy) = ((t % 32) * 2 * TILE, (t % 1024 / 32) * 2 * TILE);
        let w = 2 * TILE;
        for y in 0..w {
            let o = ((oy + y) * side + ox) * 4;
            out[o..o + w * 4].copy_from_slice(&tile[y * w * 4..(y + 1) * w * 4]);
        }
    }
    out
}

/// Agrandit une image RGBA de `w` x `h` pixels `k` fois, chaque pixel reste carre.
pub fn upscale(px: &[u8], w: usize, h: usize, k: usize) -> Vec<u8> {
    if k == 1 {
        return px.to_vec();
    }
    let mut out = vec![0u8; w * k * h * k * 4];
    for y in 0..h * k {
        for x in 0..w * k {
            let i = ((y / k) * w + x / k) * 4;
            let o = (y * w * k + x) * 4;
            out[o..o + 4].copy_from_slice(&px[i..i + 4]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checker() -> Vec<u8> {
        // Un dessin en 32 : des carres de deux pixels, clairs et sombres en damier de quatre.
        let mut px = vec![0u8; TILE * TILE * 4];
        for y in 0..TILE {
            for x in 0..TILE {
                let c = if (x / 8 + y / 8) % 2 == 0 { 200 } else { 90 };
                px[(y * TILE + x) * 4..(y * TILE + x) * 4 + 4].copy_from_slice(&[c, c, c, 255]);
            }
        }
        px
    }

    #[test]
    fn niveaux() {
        let px = checker();
        assert_eq!(art_res(&px), 32);
        // 16 : les couleurs restent celles du dessin.
        let r = reduce(&px, 16);
        assert!(r.chunks(4).all(|p| p[0] == 200 || p[0] == 90));
        // 64 et 128 : la moyenne ne bouge presque pas, la transparence jamais.
        for out in [64, 128] {
            let d = detail(&px, out, 7);
            assert_eq!(d.len(), out * out * 4);
            let mean = |v: &[u8]| v.chunks(4).map(|p| p[0] as f64).sum::<f64>() / (v.len() / 4) as f64;
            assert!((mean(&d) - mean(&px)).abs() < 4.0, "{out} : {} contre {}", mean(&d), mean(&px));
            assert!(d.chunks(4).all(|p| p[3] == 255));
            // Le liseré : le bord haut d'un carre clair pose sous un sombre s'eclaircit, son bord bas s'assombrit.
            let a = out / 32;
            let (top, low) = ((4 * a * out + 5 * a + 1) * 4, ((8 * a - 1) * out + 5 * a + 1) * 4);
            assert!(d[top] > 200 && d[low] < 200, "{out} : {} {}", d[top], d[low]);
        }
    }

    #[test]
    fn tuiles_des_blocs() {
        let set = block_tiles();
        assert!(set[shared::blocks::t::STONE as usize]);
        assert!(set[shared::blocks::t::GRASS_TOP as usize]);
        assert!(!set[shared::blocks::t::FIRE as usize]);
    }
}

/// Planche d'apercu (developpement) : `EPICUBE_PLANCHE=fichier.png cargo test -p client --lib planche -- --ignored`.
/// Une ligne par bloc ; en colonnes, chaque niveau (16, 32, 64, 128), la tuile repetee deux fois sur deux.
#[cfg(test)]
#[test]
#[ignore]
fn planche() {
    use shared::blocks::t;
    let Ok(path) = std::env::var("EPICUBE_PLANCHE") else { return };
    let img = crate::atlas::build();
    let natives: HashMap<u16, crate::pixels::Recipe> = live_natives(&img.0).into_iter().collect();
    let wood = |k| shared::woods::tile_of(0, k);
    let tiles = [
        t::GRASS_TOP, t::GRASS_SIDE, t::DIRT, t::STONE, t::SAND, t::GRAVEL, wood(shared::woods::T_PLANKS), wood(shared::woods::T_BARK),
        wood(shared::woods::T_RINGS), wood(shared::woods::T_LEAVES), t::COBBLE, t::SNOW, t::COAL_ORE, t::IRON_ORE, t::GOLD_ORE, t::DIAMOND_ORE,
    ];
    let cell = 2 * 2 * TILE; // la tuile en 128, deux fois
    for (part, tiles) in tiles.chunks(4).enumerate() {
        // En colonnes : 16, 32, 64, 128, puis la hauteur en 64.
        let (w, h) = (5 * (cell + 8), tiles.len() * (cell + 8));
        let mut out = vec![30u8; w * h * 4];
        for (r, tile) in tiles.iter().enumerate() {
            let src = read_tile(&img, *tile as usize);
            let native = natives.get(tile);
            for lvl in 0..5 {
                let big = match (lvl, native) {
                    (0, _) => upscale(&reduce(&src, 16), TILE, TILE, 2),
                    (1, _) => upscale(&src, TILE, TILE, 2),
                    (2, Some(n)) => upscale(&n(TILE).rgba(), TILE, TILE, 2),
                    (2, None) => upscale(&detail(&src, TILE, *tile as u32), TILE, TILE, 2),
                    (3, Some(n)) => n(2 * TILE).rgba(),
                    (3, None) => detail(&src, 2 * TILE, *tile as u32),
                    (_, Some(n)) => upscale(&n(TILE).h.iter().flat_map(|v| [*v, *v, *v, 255]).collect::<Vec<u8>>(), TILE, TILE, 2),
                    (_, None) => upscale(&lum_relief(&src).chunks(4).flat_map(|p| [p[0], p[0], p[0], 255]).collect::<Vec<u8>>(), TILE, TILE, 2),
                };
                let side = 2 * TILE;
                for y in 0..cell {
                    for x in 0..cell {
                        let i = ((y % side) * side + x % side) * 4;
                        let (ox, oy) = (lvl * (cell + 8) + x, r * (cell + 8) + y);
                        let o = (oy * w + ox) * 4;
                        out[o..o + 4].copy_from_slice(&big[i..i + 4]);
                        out[o + 3] = 255;
                    }
                }
            }
        }
        std::fs::write(path.replace(".png", &format!("-{part}.png")), crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}
