//! Les cartes ezu chez le client (les regles dans `shared::ezu`) : les cartes recues du serveur, colonne par
//! colonne ; leurs marques ; la couleur de chaque bloc (la moyenne du dessus de sa texture) ; et leur image, peinte
//! dans l'atlas a mesure qu'on les regarde, dans seize cases de 128 x 128 points (deux tuiles sur deux).
use crate::atlas::{Img, AT, TILE};
use crate::gfx::Gfx;
use shared::blocks::{self, t};
use shared::ezu;
use std::cell::RefCell;
use std::collections::HashMap;

/// La couleur de chaque bloc sur les cartes.
type Palette = shared::util::TableRapide<blocks::B, [u8; 3]>;

/// Les cases de l'atlas pour les cartes.
pub const SLOTS: usize = 16;

/// La tuile du coin haut-gauche de la case `k` (deux tuiles de large, deux de haut).
pub fn slot_tile(k: usize) -> shared::items::Id {
    t::ISHI0 + 128 + (k / 16 * 64 + k % 16 * 2) as shared::items::Id
}

struct Map {
    scale: u8,
    locked: bool,
    /// Pour une carte de la Terre, la latitude et la longitude de son centre.
    lieu: Option<[f64; 2]>,
    px: Vec<u32>,
    version: u32,
}

struct Slot {
    id: u32,
    /// La version de la carte peinte (u32::MAX : pas encore).
    painted: u32,
    used: u64,
}

struct State {
    maps: HashMap<u32, Map>,
    /// Les marques de chaque carte (elles peuvent arriver avant elle).
    marks: HashMap<u32, Vec<[u8; 4]>>,
    slots: Vec<Option<Slot>>,
    palette: Palette,
    /// L'opacite moyenne de l'eau (0 a 1), pour l'horizon de la Terre.
    eau: f32,
    frame: u64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { maps: HashMap::new(), marks: HashMap::new(), slots: (0..SLOTS).map(|_| None).collect(), palette: Palette::default(), eau: 0.7, frame: 0 });
}

/// La couleur de chaque bloc sur les cartes : la moyenne du dessus de sa texture (les points opaques).
pub fn set_palette(img: &Img) {
    let mean = |tile: shared::items::Id| -> Option<[u8; 3]> {
        if !crate::pages::fixe(tile) {
            return crate::pages::moyenne(tile);
        }
        let (tx, ty) = ((tile % 32) as usize * TILE, (tile / 32) as usize * TILE);
        let (mut s, mut n) = ([0u64; 3], 0u64);
        for y in 0..TILE {
            for x in 0..TILE {
                let i = ((ty + y) * AT + tx + x) * 4;
                if img.0.get(i + 3).is_some_and(|a| *a > 40) {
                    for k in 0..3 {
                        s[k] += img.0[i + k] as u64;
                    }
                    n += 1;
                }
            }
        }
        (n > 0).then(|| [(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8])
    };
    let mut palette = Palette::default();
    for b in blocks::base_ids().filter(|b| *b < shared::registre::PAYS) {
        if blocks::shape(b) != blocks::Shape::None {
            // Le dessus ; a defaut (une plante en croix dont le dessus est vide), le cote.
            palette.insert(b, mean(blocks::tile(b, 0, 2)).or_else(|| mean(blocks::tile(b, 0, 0))).unwrap_or([128; 3]));
        }
    }
    let tuile = blocks::tile(blocks::WATER, 0, 2);
    let eau = crate::pages::fixe(tuile).then(|| {
        let (tx, ty) = ((tuile % 32) as usize * TILE, (tuile / 32) as usize * TILE);
        let somme: u64 = (0..TILE * TILE).filter_map(|k| img.0.get(((ty + k / TILE) * AT + tx + k % TILE) * 4 + 3)).map(|a| *a as u64).sum();
        somme as f32 / (TILE * TILE * 255) as f32
    });
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.palette = palette;
        s.eau = eau.unwrap_or(s.eau);
        for slot in s.slots.iter_mut().flatten() {
            slot.painted = u32::MAX;
        }
    });
}

/// La couleur d'un bloc dans la palette ; un bloc de pays ou de mod y entre la premiere fois qu'une carte le montre, de
/// la moyenne de sa texture.
fn teinte(palette: &mut Palette, b: blocks::B) -> [u8; 3] {
    if let Some(c) = palette.get(&b) {
        return *c;
    }
    let c = if b >= shared::registre::PAYS { [2, 0].into_iter().find_map(|f| crate::pages::moyenne(blocks::tile(b, 0, f))) } else { None }.unwrap_or([128; 3]);
    palette.insert(b, c);
    c
}

/// L'opacite moyenne de l'eau, de 0 a 1.
pub fn opacite_de_l_eau() -> f32 {
    STATE.with(|s| s.borrow().eau)
}

/// La couleur d'un bloc sur les cartes (celle de la mini-carte aussi).
pub fn color(b: blocks::B) -> [u8; 3] {
    STATE.with(|s| teinte(&mut s.borrow_mut().palette, b))
}

/// Une nouvelle partie : plus aucune carte.
pub fn reset() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.maps.clear();
        // Les blocs des mods de l'autre partie.
        s.palette.retain(|b, _| !shared::mods::is_mod_block(*b));
        s.marks.clear();
        s.slots.iter_mut().for_each(|x| *x = None);
    });
}

/// L'atlas vient d'etre repeint : les cartes sont a refaire.
pub fn repaint() {
    STATE.with(|s| s.borrow_mut().slots.iter_mut().flatten().for_each(|x| x.painted = u32::MAX));
}

/// Des colonnes d'une carte arrivent du serveur (`ServerMsg::Ezu`).
pub fn receive(id: u32, scale: u8, locked: bool, lieu: Option<[f64; 2]>, x0: u8, w: u8, data: &[u8]) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let m = s.maps.entry(id).or_insert_with(|| Map { scale, locked, lieu, px: vec![0; ezu::SIZE * ezu::SIZE], version: 0 });
        (m.scale, m.locked, m.lieu) = (scale, locked, lieu);
        if ezu::unpack(&mut m.px, x0 as usize, w as usize, data) {
            m.version = m.version.wrapping_add(1) % (u32::MAX - 1);
        }
    });
}

/// Les marques d'une carte arrivent (`ServerMsg::EzuMarks`).
pub fn receive_marks(id: u32, marks: Vec<[u8; 4]>) {
    STATE.with(|s| s.borrow_mut().marks.insert(id, marks));
}

/// Les marques d'une carte.
pub fn marks(id: u32) -> Vec<[u8; 4]> {
    STATE.with(|s| s.borrow().marks.get(&id).cloned().unwrap_or_default())
}

/// L'echelle d'une carte connue, si elle est figee, et son lieu sur la Terre.
pub fn info(id: u32) -> Option<(u8, bool, Option<[f64; 2]>)> {
    STATE.with(|s| s.borrow().maps.get(&id).map(|m| (m.scale, m.locked, m.lieu)))
}

/// Le rectangle de l'atlas ou la carte `id` est peinte (u, v du coin haut-gauche puis du coin bas-droit), ou rien
/// tant qu'elle ne l'est pas : elle le sera a l'image suivante. Les cases sont comptees : au-dela, la carte
/// regardee depuis le plus longtemps cede la sienne.
pub fn rect(id: u32) -> Option<[f32; 4]> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if !s.maps.contains_key(&id) {
            return None;
        }
        let frame = s.frame;
        let k = match s.slots.iter().position(|x| x.as_ref().is_some_and(|x| x.id == id)) {
            Some(k) => k,
            None => {
                let k = s.slots.iter().position(|x| x.is_none()).or_else(|| (0..SLOTS).filter(|k| s.slots[*k].as_ref().is_some_and(|x| x.used + 30 < frame)).min_by_key(|k| s.slots[*k].as_ref().map_or(0, |x| x.used)))?;
                s.slots[k] = Some(Slot { id, painted: u32::MAX, used: frame });
                k
            }
        };
        let slot = s.slots[k].as_mut()?;
        slot.used = frame;
        if slot.painted == u32::MAX {
            return None;
        }
        let (u, v) = crate::atlas::tile_uv(slot_tile(k));
        let e = 0.02 / 32.0;
        Some([u + e, v + e, u + 2.0 / 32.0 - e, v + 2.0 / 32.0 - e])
    })
}

/// L'image d'une carte, 128 x 128 points RVBA : chaque bloc de sa couleur, assombri selon son ombre ; le papier ou
/// rien n'a ete vu.
pub fn compose(px: &[u32], palette: &Palette) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() * 4);
    for (k, v) in px.iter().enumerate() {
        let rgb = if *v == 0 {
            let h = shared::util::hash(k as i32, 7, 3, 11);
            let d = (h % 9) as u8;
            [222 + d, 208 + d, 172 + d]
        } else {
            let c = palette.get(&(v & ezu::BLOC)).copied().unwrap_or([255, 0, 255]);
            let f = ezu::SHADES[(v >> ezu::OMBRE) as usize];
            c.map(|x| (x as u32 * f / 255) as u8)
        };
        out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
    out
}

/// A chaque image : peint dans l'atlas les cartes regardees qui ont change (deux a la fois).
pub fn flush(gfx: &mut Gfx) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.frame += 1;
        let mut done = 0;
        for k in 0..SLOTS {
            let Some((id, painted)) = s.slots[k].as_ref().map(|x| (x.id, x.painted)) else { continue };
            let Some(version) = s.maps.get(&id).map(|m| m.version) else { continue };
            if painted == version {
                continue;
            }
            let State { maps, palette, .. } = &mut *s;
            for v in &maps[&id].px {
                if shared::mods::is_mod_block(v & ezu::BLOC) {
                    teinte(palette, v & ezu::BLOC);
                }
            }
            let img = compose(&maps[&id].px, palette);
            gfx.write_map(slot_tile(k), &img);
            if let Some(x) = s.slots[k].as_mut() {
                x.painted = version;
            }
            done += 1;
            if done >= 2 {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D14b : les cases des cartes tiennent dans les tuiles libres ; les colonnes recues s'assemblent ; l'image dit
    /// la couleur et l'ombre de chaque point ; une carte attend sa peinture.
    #[test]
    fn the_client_paints_its_maps() {
        assert_eq!(slot_tile(0), t::ISHI0 + 128);
        assert_eq!(slot_tile(SLOTS - 1) + 33, t::ISHI0 + 128 + 63);
        reset();
        let mut px = vec![0; ezu::SIZE * ezu::SIZE];
        px[5] = blocks::GRASS | ezu::HIGH << ezu::OMBRE;
        px[6] = blocks::GRASS | ezu::LOW << ezu::OMBRE;
        receive_marks(3, vec![[0, 1, 2, 3]]);
        receive(3, 1, false, None, 0, 128, &ezu::pack(&px, 0, 128));
        assert_eq!(info(3), Some((1, false, None)));
        assert_eq!(marks(3), vec![[0, 1, 2, 3]]);
        let palette: Palette = [(blocks::GRASS, [100u8, 200, 50])].into_iter().collect();
        let img = compose(&px, &palette);
        assert_eq!(&img[20..24], &[100, 200, 50, 255]);
        assert_eq!(&img[24..28], &[70, 141, 35, 255]);
        assert!(img[0] >= 222, "le papier");
        // Pas encore peinte : rien a l'image ou on la demande.
        assert_eq!(rect(3), None);
        assert_eq!(rect(4), None, "une carte inconnue");
        STATE.with(|s| s.borrow_mut().slots[0].as_mut().unwrap().painted = 1);
        assert!(rect(3).is_some());
    }
}
