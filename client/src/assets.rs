//! Ressources modifiables : l'atlas en PNG et les modeles au format Blockbench (.bbmodel).
//!
//! `export` ecrit `assets/textures/atlas.png` et `assets/models/<nom>.bbmodel`.
//! Au lancement, `load` relit ces fichiers s'ils existent : on peut donc retoucher les textures
//! dans un editeur d'images et les modeles dans Blockbench, puis relancer le jeu.
use crate::atlas::{Img, AT};
use crate::models::{cell_origin, margin, Model, Part, CELL, NAMES};
use base64::Engine;
use glam::Vec3;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const DIR: &str = "assets";
/// Marge, en pixels, entre le bord d'une face et la zone de texture reellement lue.
const MARGIN: f32 = 0.5;
/// Faces Blockbench correspondant aux notres (+X, -X, +Y, -Y, +Z, -Z), le modele regardant vers le nord.
const FACE_NAMES: [&str; 6] = ["west", "east", "up", "down", "north", "south"];

pub(crate) fn encode_png(rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    drop(writer);
    Ok(out)
}

/// Decode un PNG en RGBA 8 bits : (pixels, largeur, hauteur).
pub(crate) fn decode_png(data: &[u8]) -> Result<(Vec<u8>, usize, usize), String> {
    let mut dec = png::Decoder::new(data);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        other => return Err(format!("format de couleur non gere : {other:?}")),
    };
    Ok((rgba, info.width as usize, info.height as usize))
}

/// Identifiant stable au format UUID, derive d'un nom.
pub(crate) fn uuid(seed: &str) -> String {
    let mut h = [0x9E37_79B9u32, 0x85EB_CA6B, 0xC2B2_AE35, 0x27D4_EB2F];
    for (i, b) in seed.bytes().enumerate() {
        let k = i % 4;
        h[k] = (h[k] ^ b as u32).wrapping_mul(0x0100_0193).rotate_left(5);
        h[(k + 1) % 4] ^= h[k];
    }
    format!("{:08x}-{:04x}-4{:03x}-a{:03x}-{:08x}{:04x}", h[0], h[1] >> 16, h[1] & 0xFFF, h[2] & 0xFFF, h[3], h[2] >> 16)
}

/// Ecrit un modele et sa texture dans un fichier .bbmodel lisible par Blockbench.
/// `cell` : coin et cote de la case de texture dans l'atlas ; `lift` : hauteur ajoutee, en blocs, pour
/// poser sur le sol de Blockbench un modele centre sur l'origine.
pub(crate) fn bbmodel(name: &str, cell: (usize, usize, usize), lift: f32, model: &Model, img: &Img) -> Result<String, String> {
    let (ox, oy, side) = cell;
    let mut tex = vec![0u8; side * side * 4];
    for y in 0..side {
        let src = ((oy + y) * AT + ox) * 4;
        tex[y * side * 4..(y + 1) * side * 4].copy_from_slice(&img.0[src..src + side * 4]);
    }
    let data = base64::engine::general_purpose::STANDARD.encode(encode_png(&tex, side as u32, side as u32)?);

    let mut elements = Vec::new();
    let mut outliner = Vec::new();
    for (k, p) in model.parts.iter().enumerate() {
        let id = uuid(&format!("{name}-{k}"));
        // Blockbench compte en pixels (16 par bloc) et place l'avant au nord (-Z) : demi-tour autour de Y.
        let (lo, hi) = ((p.c - p.h) * 16.0, (p.c + p.h) * 16.0);
        let mut faces = serde_json::Map::new();
        for (f, face) in FACE_NAMES.iter().enumerate() {
            // Pixels entiers dans le fichier ; la petite marge anti-debordement est remise a la lecture.
            // (la marge d'un demi-pixel est retiree avant d'arrondir).
            let px = |v: f32, other: f32, o: usize| {
                let x = v * AT as f32 - o as f32;
                (x - MARGIN * (other - v).signum()).round()
            };
            let [u0, v0, u1, v1] = p.uv[f];
            let (a, b, c, d) = (px(u0, u1, ox), px(v0, v1, oy), px(u1, u0, ox), px(v1, v0, oy));
            // Le demi-tour retourne aussi le dessus et le dessous.
            let uv = if f == 2 || f == 3 { json!([c, d, a, b]) } else { json!([a, b, c, d]) };
            faces.insert(face.to_string(), json!({ "uv": uv, "texture": 0 }));
        }
        // Le nom garde le sens du balancement : jambe_a avance quand jambe_b recule.
        let prefix = match p.leg {
            0 => "piece",
            l if l > 0 => "jambe_a",
            _ => "jambe_b",
        };
        let pivot = p.pivot * 16.0;
        elements.push(json!({
            "name": format!("{prefix}_{k}"),
            "type": "cube",
            "uuid": id,
            "from": [-hi.x, lo.y + lift * 16.0, -hi.z],
            "to": [-lo.x, hi.y + lift * 16.0, -lo.z],
            "origin": [-pivot.x, pivot.y + lift * 16.0, -pivot.z],
            "rotation": [-p.rot.x, p.rot.y, -p.rot.z],
            "autouv": 0,
            "color": k % 8,
            "faces": faces,
        }));
        outliner.push(json!(id));
    }
    let doc = json!({
        "meta": { "format_version": "4.10", "model_format": "free", "box_uv": false },
        "name": name,
        "resolution": { "width": side, "height": side },
        "elements": elements,
        "outliner": outliner,
        "textures": [{
            "name": format!("{name}.png"),
            "id": "0",
            "uuid": uuid(&format!("{name}-texture")),
            "width": side,
            "height": side,
            "uv_width": side,
            "uv_height": side,
            "particle": false,
            "render_mode": "default",
            "visible": true,
            "mode": "bitmap",
            "source": format!("data:image/png;base64,{data}"),
        }],
    });
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}

/// Exporte l'atlas et tous les modeles. Renvoie le nombre de fichiers ecrits.
pub fn export(dir: &Path, img: &Img, models: &[Model]) -> Result<usize, String> {
    let tex_dir = dir.join("textures");
    fs::create_dir_all(&tex_dir).map_err(|e| e.to_string())?;
    fs::write(tex_dir.join("atlas.png"), encode_png(&img.0, AT as u32, (crate::atlas::PAGES * AT) as u32)?).map_err(|e| e.to_string())?;
    Ok(1 + export_models(dir, img, models)?)
}

/// Ecrit chaque texture des blocs dans son fichier, `textures/blocs/<nom>.png` (le nom de la tuile) : en 32 x 32,
/// le dessin du jeu, ou en 64 x 64 pour une case dessinee plus finement. Rend le nombre de fichiers.
pub fn export_textures(dir: &Path, img: &Img) -> Result<usize, String> {
    let out = dir.join("textures").join("blocs");
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let t = crate::atlas::TILE;
    let blocks = crate::texres::block_tiles();
    let mut n = 0;
    for (name, tile) in shared::blocks::t::NAMES {
        let tile = *tile as usize;
        if !blocks.get(tile).copied().unwrap_or(false) {
            continue;
        }
        let (ox, oy) = ((tile % 32) * t, (tile / 32) * t);
        let px = |x: usize, y: usize| { let i = ((oy + y) * AT + ox + x) * 4; [img.0[i], img.0[i + 1], img.0[i + 2], img.0[i + 3]] };
        // Un dessin de 32 agrandi : chaque carre de deux pixels est d'une seule couleur.
        let doubled = (0..t).all(|y| (0..t).all(|x| px(x, y) == px(x & !1, y & !1)));
        let side = if doubled { t / 2 } else { t };
        let k = t / side;
        let rgba: Vec<u8> = (0..side).flat_map(|y| (0..side).flat_map(move |x| px(x * k, y * k))).collect();
        fs::write(out.join(format!("{name}.png")), encode_png(&rgba, side as u32, side as u32)?).map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

/// Ecrit les modeles des creatures, `models/<nom>.bbmodel`. Rend le nombre de fichiers.
pub fn export_models(dir: &Path, img: &Img, models: &[Model]) -> Result<usize, String> {
    let model_dir = dir.join("models");
    fs::create_dir_all(&model_dir).map_err(|e| e.to_string())?;
    let mut n = 0;
    for (i, m) in models.iter().enumerate() {
        let name = NAMES[i];
        fs::write(model_dir.join(format!("{name}.bbmodel")), {
            let (ox, oy) = cell_origin(i);
            bbmodel(name, (ox, oy, CELL), 0.0, m, img)?
        }).map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

fn vec3(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    Some(Vec3::new(a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32, a.get(2)?.as_f64()? as f32))
}

/// Relit un .bbmodel : cubes (inclines ou non), texture de 256 x 256 au plus.
pub(crate) fn read_bbmodel(text: &str, cell: (usize, usize, usize), lift: f32, img: &mut Img) -> Result<Model, String> {
    let (ox, oy, side) = cell;
    let doc: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let res_w = doc["resolution"]["width"].as_f64().unwrap_or(side as f64) as f32;
    let res_h = doc["resolution"]["height"].as_f64().unwrap_or(side as f64) as f32;
    // Texture incorporee.
    let source = doc["textures"][0]["source"].as_str().ok_or("pas de texture incorporee")?;
    let b64 = source.split_once("base64,").map(|x| x.1).ok_or("texture non incorporee en base64")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|e| e.to_string())?;
    let (rgba, tw, th) = decode_png(&bytes)?;
    if tw > side || th > side {
        return Err(format!("texture de {tw} x {th} pixels, {side} x {side} au maximum"));
    }
    for y in 0..side {
        for x in 0..side {
            let c = if x < tw && y < th {
                let i = (y * tw + x) * 4;
                [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
            } else {
                [0; 4]
            };
            img.set_px(ox + x, oy + y, c);
        }
    }

    let mut model = Model::default();
    for el in doc["elements"].as_array().ok_or("pas d'elements")? {
        if el["type"].as_str().is_some_and(|t| t != "cube") {
            continue;
        }
        let (from, to) = (vec3(&el["from"]).ok_or("cube sans 'from'")?, vec3(&el["to"]).ok_or("cube sans 'to'")?);
        let (lo, hi) = (from.min(to) / 16.0, from.max(to) / 16.0);
        // Demi-tour inverse de celui de l'export.
        let c = Vec3::new(-(lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0 - lift, -(lo.z + hi.z) / 2.0);
        let h = ((hi - lo) / 2.0).max(Vec3::splat(0.001));
        let mut uv = [[0f32; 4]; 6];
        for (f, face) in FACE_NAMES.iter().enumerate() {
            let r = &el["faces"][*face]["uv"];
            let get = |k: usize| r[k].as_f64().unwrap_or(0.0) as f32;
            let (mut a, mut b, mut c2, mut d) = (get(0), get(1), get(2), get(3));
            if f == 2 || f == 3 {
                (a, b, c2, d) = (c2, d, a, b);
            }
            let (sx, sy) = (tw as f32 / res_w, th as f32 / res_h);
            let s = AT as f32;
            // Marge vers l'interieur du rectangle, pour ne pas deborder sur la face voisine.
            let (ex, ey) = (
                margin((c2 - a).abs() * sx) * (c2 - a).signum(),
                margin((d - b).abs() * sy) * (d - b).signum(),
            );
            uv[f] = [
                (ox as f32 + a * sx + ex) / s,
                (oy as f32 + b * sy + ey) / s,
                (ox as f32 + c2 * sx - ex) / s,
                (oy as f32 + d * sy - ey) / s,
            ];
        }
        let name = el["name"].as_str().unwrap_or("").to_lowercase();
        let leg = if name.starts_with("jambe_b") {
            -1
        } else if name.starts_with("jambe") || name.starts_with("leg") {
            1
        } else {
            0
        };
        // Inclinaison et pivot, ramenes dans notre repere par le meme demi-tour.
        let rot = vec3(&el["rotation"]).map(|r| Vec3::new(-r.x, r.y, -r.z)).unwrap_or(Vec3::ZERO);
        let pivot = vec3(&el["origin"]).map(|o| Vec3::new(-o.x, o.y, -o.z) / 16.0 - Vec3::Y * lift).unwrap_or(c);
        model.parts.push(Part { c, h, rot, pivot, leg, uv, role: crate::models::Role::Whole });
    }
    if model.parts.is_empty() {
        return Err("aucun cube".to_string());
    }
    Ok(model)
}

/// Applique les fichiers du dossier de ressources par-dessus ce que le code a genere.
/// Renvoie une ligne par fichier pris en compte ou refuse.
/// Pose une texture de `side` pixels de cote dans la case `tile` de l'atlas : agrandie au pixel pres si elle est
/// plus petite que la case ; en 128, gardee pour la resolution 128 et reduite de moitie dans l'atlas.
fn put_texture(img: &mut Img, tile: shared::items::Id, rgba: &[u8], side: usize) {
    let t = crate::atlas::TILE;
    let (ox, oy) = ((tile as usize % 32) * t, (tile as usize / 32) * t);
    if side <= t {
        let k = t / side;
        for y in 0..t {
            for x in 0..t {
                let i = ((y / k) * side + x / k) * 4;
                img.set_px(ox + x, oy + y, [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]);
            }
        }
        return;
    }
    // En 128 : chaque carre de quatre pixels donne un pixel de la case, pese par son opacite.
    for y in 0..t {
        for x in 0..t {
            let (mut c, mut a) = ([0u32; 3], 0u32);
            for d in 0..4 {
                let i = ((y * 2 + d / 2) * side + x * 2 + d % 2) * 4;
                let al = rgba[i + 3] as u32;
                a += al;
                for k in 0..3 {
                    c[k] += rgba[i + k] as u32 * al;
                }
            }
            let px = if a == 0 { [0; 4] } else { [(c[0] / a) as u8, (c[1] / a) as u8, (c[2] / a) as u8, (a / 4) as u8] };
            img.set_px(ox + x, oy + y, px);
        }
    }
    crate::texres::put_hd(tile, rgba.to_vec());
}

/// Reduit une image carree de `side` pixels a `to` (une puissance de deux plus petite) : chaque carre de pixels en
/// donne un, pese par son opacite (un bord transparent ne fonce pas la couleur).
fn reduce(rgba: &[u8], side: usize, to: usize) -> Vec<u8> {
    let k = side / to;
    let mut out = vec![0u8; to * to * 4];
    for y in 0..to {
        for x in 0..to {
            let (mut c, mut a) = ([0u64; 3], 0u64);
            for dy in 0..k {
                for dx in 0..k {
                    let i = ((y * k + dy) * side + x * k + dx) * 4;
                    let al = rgba[i + 3] as u64;
                    a += al;
                    for n in 0..3 {
                        c[n] += rgba[i + n] as u64 * al;
                    }
                }
            }
            let o = (y * to + x) * 4;
            if a > 0 {
                out[o..o + 4].copy_from_slice(&[(c[0] / a) as u8, (c[1] / a) as u8, (c[2] / a) as u8, (a / (k * k) as u64) as u8]);
            }
        }
    }
    out
}

pub fn load(dir: &Path, img: &mut Img, models: &mut [Model]) -> Vec<String> {
    let mut log = Vec::new();
    let atlas = dir.join("textures").join("atlas.png");
    if let Ok(data) = fs::read(&atlas) {
        match decode_png(&data) {
            // Une page (fichier d'avant la troisieme page), trois (d'avant les blocs teints), quatre (d'avant les pierres),
            // cinq (d'avant la sixieme page des modeles) ou toutes.
            Ok((rgba, w, h)) if w == AT && [1, 3, 4, 5, crate::atlas::PAGES].contains(&(h / AT)) && h % AT == 0 => {
                // Une case vide dans le fichier garde la texture du code : un atlas exporte avant l'arrivee d'un
                // bloc ne l'efface pas.
                let t = crate::atlas::TILE;
                for (ty, tx) in (0..h / t).flat_map(|ty| (0..AT / t).map(move |tx| (ty, tx))) {
                    let row = |y: usize| ((ty * t + y) * AT + tx * t) * 4..((ty * t + y) * AT + tx * t + t) * 4;
                    if !(0..t).all(|y| rgba[row(y)].chunks_exact(4).all(|p| p[3] == 0)) {
                        for y in 0..t {
                            img.0[row(y)].copy_from_slice(&rgba[row(y)]);
                        }
                    }
                }
                log.push(format!("Textures : {}", atlas.display()));
            }
            // Un atlas deux fois plus grand : des textures en 128 (voir `texres`). Chaque case pleine se garde telle
            // quelle pour l'atlas en 128, et se reduit de moitie pour les autres resolutions.
            Ok((rgba, w, h)) if w == 2 * AT && h % (2 * AT) == 0 && h / (2 * AT) <= crate::atlas::PAGES => {
                let (t, side) = (crate::atlas::TILE, 2 * AT);
                let big = 2 * t;
                for (ty, tx) in (0..h / big).flat_map(|ty| (0..side / big).map(move |tx| (ty, tx))) {
                    let mut px = Vec::with_capacity(big * big * 4);
                    for y in 0..big {
                        let i = ((ty * big + y) * side + tx * big) * 4;
                        px.extend_from_slice(&rgba[i..i + big * 4]);
                    }
                    if px.chunks_exact(4).all(|p| p[3] == 0) {
                        continue;
                    }
                    for y in 0..t {
                        for x in 0..t {
                            let (mut c, mut a) = ([0u32; 3], 0u32);
                            for d in 0..4 {
                                let i = ((y * 2 + d / 2) * big + x * 2 + d % 2) * 4;
                                let al = px[i + 3] as u32;
                                a += al;
                                for k in 0..3 {
                                    c[k] += px[i + k] as u32 * al;
                                }
                            }
                            let rgba = if a == 0 { [0; 4] } else { [(c[0] / a) as u8, (c[1] / a) as u8, (c[2] / a) as u8, (a / 4) as u8] };
                            img.set_px(tx * t + x, ty * t + y, rgba);
                        }
                    }
                    crate::texres::put_hd((ty * 32 + tx) as shared::items::Id, px);
                }
                log.push(format!("Textures en 128 : {}", atlas.display()));
            }
            Ok((_, w, h)) => log.push(format!("{} ignore : {w} x {h} pixels au lieu de {AT} x {AT} ou {AT} x {} (ou le double, en 128)", atlas.display(), crate::atlas::PAGES * AT)),
            Err(e) => log.push(format!("{} illisible : {e}", atlas.display())),
        }
    }
    // Une texture par fichier, a la maniere des packs de Minecraft : textures/blocs/<nom>.png ou
    // textures/objets/<nom>.png, <nom> etant celui de la tuile (`shared::blocks::t::NAMES`, « grass_top », « dirt »).
    // L'image fait 8, 16, 32, 64 ou 128 pixels de cote : plus petite que la case, elle est agrandie au pixel pres ; en
    // 128, elle sert telle quelle a la resolution 128 et reduite de moitie aux autres.
    let mut files = 0;
    for sub in ["blocs", "objets"] {
        let Ok(entries) = fs::read_dir(dir.join("textures").join(sub)) else { continue };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png"))).collect();
        paths.sort();
        for path in paths {
            let name = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
            // Un objet se nomme aussi par son mot de /donner (« pomme », « epee_en_fer »).
            let item = || (sub == "objets" && !name.starts_with(|c: char| c.is_ascii_digit())).then(|| shared::commands::item_from(&name)).flatten().map(shared::items::icon);
            let Some(tile) = shared::blocks::t::by_name(&name).or_else(item) else {
                log.push(format!("{} ignore : aucune texture ne s'appelle « {name} » (voir docs/ressources.md)", path.display()));
                continue;
            };
            match fs::read(&path).map_err(|e| e.to_string()).and_then(|d| decode_png(&d)) {
                Ok((rgba, w, h)) if w == h && [8, 16, 32, 64, 128].contains(&w) && (tile as usize) < crate::atlas::PAGES * 1024 => {
                    put_texture(img, tile, &rgba, w);
                    files += 1;
                }
                // n° 38 de l'audit Horizon : un pack plus fin que le 128 (256, 512...) est reduit au 128, le plus fin que
                // garde l'atlas : la memoire graphique des textures reste bornee (voir `gfx::ATLAS_BUDGET`).
                Ok((rgba, w, h)) if w == h && w > 128 && w <= 4096 && w.is_power_of_two() && (tile as usize) < crate::atlas::PAGES * 1024 => {
                    put_texture(img, tile, &reduce(&rgba, w, 128), 128);
                    files += 1;
                }
                Ok((_, w, h)) => log.push(format!("{} ignore : {w} x {h} pixels (il faut un carre de 8, 16, 32, 64, 128 pixels ou plus, en puissance de deux)", path.display())),
                Err(e) => log.push(format!("{} illisible : {e}", path.display())),
            }
        }
    }
    if files > 0 {
        log.push(format!("Textures separees : {files} dans {}", dir.join("textures").display()));
    }
    // Le relief des textures (packs « PBR ») : la meme grille que l'atlas (ou le double, reduit de moitie) ; dans
    // chaque pixel, R la hauteur (noir au creux, blanc au sommet), G la brillance, B la lueur. Une image grise suffit
    // (la hauteur seule). Une case vide garde le relief du jeu.
    let relief = dir.join("textures").join("relief.png");
    if let Ok(data) = fs::read(&relief) {
        match decode_png(&data) {
            Ok((rgba, w, h)) if (w == AT || w == 2 * AT) && h % w == 0 && h / w <= crate::atlas::PAGES => {
                let k = w / AT;
                let t = crate::atlas::TILE;
                let big = t * k;
                for (ty, tx) in (0..h / big).flat_map(|ty| (0..32).map(move |tx| (ty, tx))) {
                    let at = |x: usize, y: usize| ((ty * big + y) * w + tx * big + x) * 4;
                    if (0..big).all(|y| (0..big).all(|x| rgba[at(x, y) + 3] == 0)) {
                        continue;
                    }
                    let mut px = vec![0u8; t * t * 4];
                    for y in 0..t {
                        for x in 0..t {
                            let i = at(x * k, y * k);
                            px[(y * t + x) * 4..(y * t + x) * 4 + 4].copy_from_slice(&[rgba[i], rgba[i + 1], rgba[i + 2], 255]);
                        }
                    }
                    crate::texres::put_relief((ty * 32 + tx) as shared::items::Id, px);
                }
                log.push(format!("Relief : {}", relief.display()));
            }
            Ok((_, w, h)) => log.push(format!("{} ignore : {w} x {h} pixels (il faut la taille de l'atlas)", relief.display())),
            Err(e) => log.push(format!("{} illisible : {e}", relief.display())),
        }
    }
    for (i, name) in NAMES.iter().enumerate() {
        let path = dir.join("models").join(format!("{name}.bbmodel"));
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let (ox, oy) = cell_origin(i);
        match read_bbmodel(&text, (ox, oy, CELL), 0.0, img) {
            Ok(m) => {
                models[i] = m;
                log.push(format!("Modele : {}", path.display()));
            }
            Err(e) => log.push(format!("{} refuse : {e}", path.display())),
        }
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{atlas, models};

    /// n° 38 : une texture plus fine que le 128 se reduit au 128 ; un pixel transparent ne fonce pas sa couleur, et
    /// le budget de la memoire graphique ne laisse l'atlas double qu'aux cartes qui ont la leur.
    #[test]
    fn un_pack_trop_fin_se_reduit_au_128() {
        let side = 512;
        let mut px = vec![0u8; side * side * 4];
        for y in 0..side {
            for x in 0..side {
                let i = (y * side + x) * 4;
                // Des carres de 4 pixels, rouges ou bleus ; dans les rouges, un pixel sur deux est transparent.
                let red = (x / 4 + y / 4) % 2 == 0;
                px[i..i + 4].copy_from_slice(&if red { if x % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 0, 0] } } else { [0, 0, 255, 255] });
            }
        }
        let out = reduce(&px, side, 128);
        assert_eq!(out.len(), 128 * 128 * 4);
        assert_eq!(&out[0..4], &[255, 0, 0, 127]);
        assert_eq!(&out[4..8], &[0, 0, 255, 255]);
        assert!(crate::gfx::atlas_bytes(1) <= crate::gfx::atlas_budget(true));
        assert!(crate::gfx::atlas_bytes(2) > crate::gfx::atlas_budget(true));
        assert!(crate::gfx::atlas_bytes(2) <= crate::gfx::atlas_budget(false));
    }

    /// Un atlas exporte avant l'arrivee d'un bloc garde la texture que le code lui dessine, et rien ne la recouvre.
    #[test]
    fn exported_atlas_keeps_new_tiles() {
        let mut img = atlas::build();
        let mut models = models::build(&mut img);
        load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets")), &mut img, &mut models);
        let shapes = crate::items3d::build(&mut img);
        crate::items3d::icons(&mut img, &shapes);
        let before = atlas::build();
        for t in [shared::blocks::t::PALISADE, shared::blocks::t::LADDER, shared::blocks::t::TATAMI, shared::blocks::t::HEART_POISON, shared::blocks::t::HEART_WITHER, shared::blocks::t::HEART_GOLD, shared::blocks::t::FIRE, shared::blocks::t::MOON_GIBBOUS, shared::blocks::t::MOON_QUARTER, shared::blocks::t::MOON_CRESCENT] {
            let (tx, ty) = ((t % 32) as usize * atlas::TILE, (t / 32) as usize * atlas::TILE);
            let seen = (0..atlas::TILE).flat_map(|y| (0..atlas::TILE).map(move |x| (x, y))).filter(|(x, y)| img.0[((ty + y) * AT + tx + x) * 4 + 3] > 0).count();
            assert!(seen > 200, "tuile {t} vide");
            // Ni les modeles ni les objets ne l'ont recouverte : elle est restee celle du code.
            let same = (0..atlas::TILE).all(|y| { let i = ((ty + y) * AT + tx) * 4; img.0[i..i + atlas::TILE * 4] == before.0[i..i + atlas::TILE * 4] });
            assert!(same, "tuile {t} recouverte");
        }
    }

    #[test]
    fn une_texture_par_fichier() {
        let dir = std::env::temp_dir().join(format!("epicube-textures-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("textures/blocs")).unwrap();
        fs::create_dir_all(dir.join("textures/objets")).unwrap();
        // La terre en 16 x 16 : un damier rouge et bleu ; un nom inconnu ; une image de travers.
        let px: Vec<u8> = (0..16 * 16).flat_map(|i| if (i % 16 + i / 16) % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }).collect();
        fs::write(dir.join("textures/blocs/dirt.png"), encode_png(&px, 16, 16).unwrap()).unwrap();
        fs::write(dir.join("textures/objets/pas_une_texture.png"), encode_png(&px, 16, 16).unwrap()).unwrap();
        fs::write(dir.join("textures/blocs/stone.png"), encode_png(&px[..16 * 8 * 4], 16, 8).unwrap()).unwrap();
        let mut img = atlas::build();
        let stone = img.0.clone();
        let log = load(&dir, &mut img, &mut []);
        assert!(log.iter().any(|l| l.contains("Textures separees : 1")), "{log:?}");
        assert!(log.iter().any(|l| l.contains("pas_une_texture")) && log.iter().any(|l| l.contains("stone.png ignore")), "{log:?}");
        // Chaque pixel du dessin couvre un carre de 4 x 4 de la case (64 / 16), au pixel pres.
        let t = shared::blocks::t::DIRT as usize;
        let at = |x: usize, y: usize| { let i = (((t / 32) * atlas::TILE + y) * AT + (t % 32) * atlas::TILE + x) * 4; [img.0[i], img.0[i + 1], img.0[i + 2]] };
        assert_eq!((at(0, 0), at(3, 3), at(4, 0), at(63, 63)), ([255, 0, 0], [255, 0, 0], [0, 0, 255], [255, 0, 0]));
        // La pierre, refusee, est restee celle du jeu.
        let s = shared::blocks::t::STONE as usize;
        let i = ((s / 32) * atlas::TILE * AT + (s % 32) * atlas::TILE) * 4;
        assert_eq!(img.0[i..i + 4], stone[i..i + 4]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn le_modele_de_pack_se_charge() {
        let mut img = atlas::build();
        let log = load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../modeles/pack-de-ressources")), &mut img, &mut []);
        assert!(log.iter().any(|l| l.contains("Textures separees : 5")), "{log:?}");
        assert!(!log.iter().any(|l| l.contains("ignore") || l.contains("illisible")), "{log:?}");
    }

    #[test]
    fn bbmodel_roundtrip() {
        let mut img = atlas::build();
        let built = models::build(&mut img);
        for (i, original) in built.iter().enumerate() {
            let (ox, oy) = cell_origin(i);
            let text = bbmodel(NAMES[i], (ox, oy, CELL), 0.0, original, &img).unwrap();
            let mut copy = Img(img.0.clone());
            let back = read_bbmodel(&text, (ox, oy, CELL), 0.0, &mut copy).unwrap();
            assert_eq!(copy.0, img.0, "la texture de {} doit revenir identique", NAMES[i]);
            assert_eq!(back.parts.len(), original.parts.len());
            for (a, b) in back.parts.iter().zip(&original.parts) {
                assert!(a.c.distance(b.c) < 1e-3 && a.h.distance(b.h) < 1e-3, "boite deplacee dans {}", NAMES[i]);
                assert_eq!(a.leg, b.leg);
                assert!(a.rot.distance(b.rot) < 1e-3 && a.pivot.distance(b.pivot) < 1e-3, "pivot ou inclinaison perdus");
                for f in 0..6 {
                    for k in 0..4 {
                        assert!((a.uv[f][k] - b.uv[f][k]).abs() < 1e-4, "UV modifie dans {}", NAMES[i]);
                    }
                }
            }
        }
    }

    #[test]
    fn png_roundtrip() {
        let img = atlas::build();
        let bytes = encode_png(&img.0, AT as u32, (atlas::PAGES * AT) as u32).unwrap();
        let (back, w, h) = decode_png(&bytes).unwrap();
        assert_eq!((w, h), (AT, atlas::PAGES * AT));
        assert_eq!(back, img.0);
    }
}
/// Aide au developpement : liste les tuiles de l'atlas que rien ne dessine (pour placer une tuile neuve).
/// `cargo test -p client --lib list_free_tiles -- --ignored --nocapture`
#[cfg(test)]
mod free_tiles {
    use super::*;
    use crate::{atlas, models};
    #[test]
    #[ignore]
    fn list_free_tiles() {
        let mut img = atlas::build();
        let mut models = models::build(&mut img);
        load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets")), &mut img, &mut models);
        let shapes = crate::items3d::build(&mut img);
        crate::items3d::icons(&mut img, &shapes);
        let free: Vec<shared::items::Id> = (0..1024).filter(|t| {
            let (tx, ty) = ((t % 32) as usize * atlas::TILE, (t / 32) as usize * atlas::TILE);
            (0..atlas::TILE).all(|y| (0..atlas::TILE).all(|x| img.0[((ty + y) * AT + tx + x) * 4 + 3] == 0))
        }).collect();
        println!("LIBRES {:?}", free);
    }
}
