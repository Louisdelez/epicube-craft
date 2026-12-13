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
/// Le niveau par defaut, celui des cartes graphiques d'ordinateur.
pub const DEFAULT: u8 = 2;
/// Le niveau 128 demande un atlas de 4096 pixels par couche (pres de 800 Mo de memoire graphique).
pub const HD: u8 = 3;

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
    // n° 139 : les tuiles se font sur tous les coeurs (3 s sur un seul au demarrage), puis s'ecrivent dans l'ordre.
    let todo: Vec<usize> = (0..pages * 1024).filter(|t| t / 1024 != 1).collect();
    let one = |t: usize| -> Vec<u8> {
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
        tile
    };
    for (t, tile) in on_all_cores(&todo, one) {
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
    // Chaque bloc dessine par formules a son propre dessin a chaque resolution (16 ou 64) ; les autres blocs sont
    // reduits en 16, et gardent leur dessin de 32, agrandi au pixel pres, au-dela : pas de grain ajoute, qui scintille.
    let natives: HashMap<u16, crate::pixels::Recipe> = live_natives(&img.0).into_iter().collect();
    // Tout dessin par formules (blocs, plantes, feu, particules) prend son dessin a la resolution choisie, sur tous
    // les coeurs.
    let todo: Vec<usize> = natives.keys().map(|t| *t as usize).filter(|t| *t < tiles).collect();
    let drawn = on_all_cores(&todo, |t| {
        let recipe = &natives[&(t as u16)];
        if level == 0 { upscale(&recipe(16).rgba(), 16, 16, TILE / 16) } else { recipe(TILE).rgba() }
    });
    for (t, out) in drawn {
        write_tile(img, t, &out);
    }
    for (t, on) in block_tiles().iter().enumerate() {
        if !*on || t >= tiles || natives.contains_key(&(t as u16)) {
            continue;
        }
        if level == 0 {
            let px = read_tile(img, t);
            write_tile(img, t, &reduce(&px, 16));
        }
    }
}

/// `f` sur chaque element de `todo`, reparti entre les coeurs (en alternance : les tuiles lourdes se suivent).
fn on_all_cores<F: Fn(usize) -> Vec<u8> + Sync>(todo: &[usize], f: F) -> Vec<(usize, Vec<u8>)> {
    let n = shared::fils::rapides().clamp(1, 16);
    let f = &f;
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..n).map(|i| s.spawn(move || todo.iter().skip(i).step_by(n).map(|&t| (t, f(t))).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    })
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
    let natives: HashMap<u16, crate::pixels::Recipe> = if level == HD { live_natives(img).into_iter().filter(|(t, _)| *t as usize / 1024 == page).collect() } else { HashMap::new() };
    for t in page * 1024..(page + 1) * 1024 {
        let custom = if level >= 2 { hd.get(&(t as u16)).cloned() } else { None };
        let tile = match custom {
            Some(px) => px,
            None if natives.contains_key(&(t as u16)) => natives[&(t as u16)](2 * TILE).rgba(),
            // Les autres blocs restent agrandis au pixel pres.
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
        // 16 : les couleurs restent celles du dessin.
        let r = reduce(&px, 16);
        assert!(r.chunks(4).all(|p| p[0] == 200 || p[0] == 90));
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
                    (2, None) => upscale(&src, TILE, TILE, 2),
                    (3, Some(n)) => n(2 * TILE).rgba(),
                    (3, None) => upscale(&src, TILE, TILE, 2),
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

/// Liste des tuiles de blocs pas encore dessinees par formules (developpement) :
/// `cargo test -q -p client --lib tuiles_a_redessiner -- --ignored --nocapture`.
#[cfg(test)]
#[test]
#[ignore]
fn tuiles_a_redessiner() {
    use shared::blocks::{self, Shape};
    let img = crate::atlas::build();
    let natives: std::collections::HashSet<u16> = live_natives(&img.0).into_iter().map(|(t, _)| t).collect();
    let mut seen = std::collections::BTreeMap::<u16, (String, String)>::new();
    for b in blocks::base_ids() {
        let shape = blocks::shape(b);
        if b == blocks::AIR || matches!(shape, Shape::Fluid) {
            continue;
        }
        for m in 0..16 {
            for f in 0..6 {
                let t = blocks::tile(b, m, f);
                if (t as usize) / 1024 == 1 || natives.contains(&t) {
                    continue;
                }
                seen.entry(t).or_insert_with(|| (shared::props::key(b).unwrap_or("?").to_string(), format!("{shape:?}")));
            }
        }
    }
    for (t, (name, shape)) in &seen {
        println!("{t} {name} {shape}");
    }
    println!("{} tuiles", seen.len());
}
