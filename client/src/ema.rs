//! Les couleurs des ema d'invocation (D17b) : celles de leur creature, tirees de son modele (le corps, puis la piece
//! qui en tranche le plus), comme les deux teintes des oeufs d'apparition de Minecraft.
use crate::atlas::{Img, AT};
use crate::models::Model;
use std::sync::RwLock;

/// (fond, motifs) de chaque creature, par genre.
static COLORS: RwLock<Vec<[[u8; 3]; 2]>> = RwLock::new(Vec::new());

/// La couleur moyenne des points opaques d'un rectangle de l'atlas (u0, v0, u1, v1), et leur nombre.
fn mean(img: &Img, r: [f32; 4]) -> ([u64; 3], u64) {
    let (x0, x1) = ((r[0].min(r[2]) * AT as f32) as usize, (r[0].max(r[2]) * AT as f32).ceil() as usize);
    let (y0, y1) = ((r[1].min(r[3]) * AT as f32) as usize, (r[1].max(r[3]) * AT as f32).ceil() as usize);
    let (mut s, mut n) = ([0u64; 3], 0u64);
    for y in y0..y1 {
        for x in x0..x1.min(AT) {
            let i = (y * AT + x) * 4;
            if img.0.get(i + 3).is_some_and(|a| *a > 40) {
                for k in 0..3 {
                    s[k] += img.0[i + k] as u64;
                }
                n += 1;
            }
        }
    }
    (s, n)
}

/// Les deux couleurs d'un modele.
pub fn colors_of(img: &Img, model: &Model) -> [[u8; 3]; 2] {
    let mut parts: Vec<(f32, [u8; 3])> = model
        .parts
        .iter()
        .filter_map(|p| {
            let (mut s, mut n) = ([0u64; 3], 0u64);
            for r in p.uv {
                let (a, b) = mean(img, r);
                (0..3).for_each(|k| s[k] += a[k]);
                n += b;
            }
            (n > 0).then(|| (p.h.x * p.h.y * p.h.z * 8.0, [(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8]))
        })
        .collect();
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let Some(&(_, body)) = parts.first() else { return [[200, 200, 200], [90, 90, 90]] };
    let total: f32 = parts.iter().map(|p| p.0).sum();
    let dist = |c: [u8; 3]| (0..3).map(|k| (c[k] as f32 - body[k] as f32).powi(2)).sum::<f32>().sqrt();
    let spots = parts.iter().filter(|p| p.0 >= total * 0.02).map(|p| p.1).max_by(|a, b| dist(*a).total_cmp(&dist(*b))).filter(|c| dist(*c) > 40.0);
    [body, spots.unwrap_or(body.map(|v| (v as f32 * 0.55) as u8))]
}

/// Retient les couleurs de chaque creature qui a un ema.
pub fn set_colors(img: &Img, models: &[Model]) {
    let mut all = vec![[[200, 200, 200], [90, 90, 90]]; 256];
    for kind in shared::ema::all_kinds().filter(|k| *k < 256) {
        if let Some(m) = models.get(crate::models::model_index(kind, 0)) {
            all[kind as usize] = colors_of(img, m);
        }
    }
    if let Ok(mut c) = COLORS.write() {
        *c = all;
    }
}

/// Les deux couleurs de l'ema d'une creature (0 a 1).
pub fn colors(kind: shared::mobs::Espece) -> [[f32; 3]; 2] {
    if let Some(c) = crate::betes_pays::couleurs(kind) {
        return c.map(|v| v.map(|x| x as f32 / 255.0));
    }
    let c = COLORS.read().ok().and_then(|c| c.get(kind as usize).copied()).unwrap_or([[200, 200, 200], [90, 90, 90]]);
    c.map(|v| v.map(|x| x as f32 / 255.0))
}
