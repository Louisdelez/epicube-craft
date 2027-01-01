//! Les modeles des creatures de pays (voir `shared::usa::betes`) : decrits par le code comme ceux du jeu
//! (`models::raw`), ils se peignent a la premiere rencontre, chacun dans sa case de `pages`.
use crate::atlas::{Img, AT};
use crate::models::{b, eyes, feet, legs, pair, pair_r, r, Col, Model, Raw, BLACK, CELL, WHITE};
use shared::mobs::Espece;
use shared::betes::fiche;
use shared::usa::betes::*;
use std::collections::HashMap;

/// Les modeles peints.
#[derive(Default)]
pub struct Betes {
    faits: HashMap<Espece, Model>,
}

impl Betes {
    /// Peint les modeles des creatures qu'on voit, au besoin.
    pub fn charger(&mut self, vues: impl Iterator<Item = u32>) {
        for e in vues {
            if fiche(e).is_none() && !shared::mobs::d_amerique(e) {
                continue;
            }
            let Some(((page, x, y), neuve)) = crate::pages::modele(e) else { continue };
            if !neuve && self.faits.contains_key(&e) {
                continue;
            }
            let Some((mut model, px)) = peint(e) else { continue };
            let (du, dv) = (x as f32 / AT as f32, page as f32 + y as f32 / AT as f32);
            for uv in model.parts.iter_mut().flat_map(|p| &mut p.uv) {
                *uv = [uv[0] + du, uv[1] + dv, uv[2] + du, uv[3] + dv];
            }
            crate::pages::peindre(e, &px);
            self.faits.insert(e, model);
        }
    }

    pub fn modele(&self, e: Espece) -> Option<&Model> {
        self.faits.get(&e)
    }
}

/// Le modele d'une creature et sa texture, dans une case a elle (256 pixels de cote).
pub fn peint(e: Espece) -> Option<(Model, Vec<u8>)> {
    let parts = brut(e)?;
    let mut img = Img(vec![0u8; AT * CELL * 4]);
    let model = crate::models::bake_at(&mut img, (0, 0), CELL, e as usize, &parts);
    let px = (0..CELL).flat_map(|r| &img.0[r * AT * 4..(r * AT + CELL) * 4]).copied().collect();
    Some((model, px))
}

/// Les deux couleurs de son ema : son corps, et la piece qui en tranche le plus.
pub fn couleurs(e: Espece) -> Option<[[u8; 3]; 2]> {
    let mut parts = brut(e)?;
    parts.sort_by(|a, b| (b.h.x * b.h.y * b.h.z).total_cmp(&(a.h.x * a.h.y * a.h.z)));
    let corps = parts.first()?.color;
    let loin = |c: [u8; 3]| (0..3).map(|k| (c[k] as i32 - corps[k] as i32).pow(2)).sum::<i32>();
    let total: f32 = parts.iter().map(|p| p.h.x * p.h.y * p.h.z).sum();
    let taches = parts.iter().filter(|p| p.h.x * p.h.y * p.h.z > total * 0.01).map(|p| p.color).max_by_key(|c| loin(*c))?;
    Some([corps, taches])
}

pub(crate) fn brut(e: Espece) -> Option<Vec<Raw>> {
    let mut v = Vec::new();
    if let Some(s) = shared::planete::especes::de(e) {
        return crate::betes_vivant::brut(s);
    }
    match e {
        VACHE => vache(&mut v),
        COCHON => cochon(&mut v),
        MOUTON => mouton(&mut v),
        POULE => poule(&mut v),
        DINDON => dindon(&mut v),
        BISON => bison(&mut v),
        EPOUVANTAIL => epouvantail(&mut v),
        HORS_LA_LOI => hors_la_loi(&mut v),
        FEU_DES_MARAIS => feu(&mut v),
        MINEUR_FANTOME => mineur(&mut v),
        HABITANT => habitant(&mut v),
        shared::suisse::betes::HABITANT => montagnard(&mut v),
        _ if shared::mobs::d_amerique(e) => return crate::vehicules_usa::brut(e),
        _ => return (crate::betes_suisse::brut(e, &mut v) || crate::betes_terre::brut(e, &mut v)).then_some(v),
    }
    Some(v)
}

fn vache(v: &mut Vec<Raw>) {
    // La longhorn du Texas : robe rousse tachee de blanc, cornes immenses qui se relevent au bout.
    let (robe, creme, sombre, corne) = ([158, 84, 46], [240, 226, 206], [96, 50, 32], [232, 220, 190]);
    b(v, [0.0, 0.98, -0.04], [0.33, 0.32, 0.66], robe);
    b(v, [0.0, 0.67, -0.04], [0.26, 0.05, 0.56], creme);
    for (x, y, z, hy, hz) in [(0.332, 1.04, 0.2, 0.16, 0.14), (0.332, 0.9, -0.34, 0.12, 0.2), (0.332, 1.14, -0.52, 0.08, 0.08)] {
        pair(v, [x, y, z], [0.004, hy, hz], creme);
    }
    b(v, [0.0, 1.302, -0.1], [0.05, 0.006, 0.5], creme);
    // Le cou, la tete, le mufle.
    r(v, [0.0, 1.1, 0.66], [0.19, 0.2, 0.2], robe, [-18.0, 0.0, 0.0]);
    b(v, [0.0, 1.2, 0.95], [0.18, 0.19, 0.2], robe);
    b(v, [0.0, 1.23, 1.152], [0.07, 0.15, 0.006], creme);
    b(v, [0.0, 1.08, 1.18], [0.13, 0.09, 0.07], [222, 170, 150]);
    pair(v, [0.06, 1.1, 1.252], [0.025, 0.02, 0.004], sombre);
    eyes(v, 0.14, 1.27, 1.153, 0.035, [70, 40, 26]);
    pair_r(v, [0.25, 1.26, 0.9], [0.09, 0.05, 0.03], sombre, [0.0, 0.0, -16.0]);
    // Les cornes : a plat, puis vers le haut.
    b(v, [0.0, 1.42, 0.9], [0.14, 0.04, 0.06], sombre);
    pair_r(v, [0.3, 1.44, 0.9], [0.18, 0.04, 0.045], corne, [0.0, 0.0, 6.0]);
    pair_r(v, [0.58, 1.52, 0.91], [0.13, 0.035, 0.038], corne, [0.0, 0.0, 28.0]);
    pair_r(v, [0.74, 1.67, 0.93], [0.028, 0.1, 0.03], [120, 100, 84], [8.0, 0.0, -14.0]);
    // Le pis, la queue.
    b(v, [0.0, 0.6, -0.4], [0.13, 0.06, 0.14], [232, 168, 160]);
    r(v, [0.0, 0.94, -0.74], [0.03, 0.28, 0.03], robe, [8.0, 0.0, 0.0]);
    b(v, [0.0, 0.62, -0.78], [0.05, 0.09, 0.05], sombre);
    for (z, phase) in [(0.46, 1), (-0.54, -1)] {
        legs(v, [0.2, 0.4, z], [0.085, 0.3, 0.09], robe, phase);
        feet(v, [0.2, 0.06, z], [0.09, 0.06, 0.095], sombre, phase, 0.7);
    }
}

fn cochon(v: &mut Vec<Raw>) {
    // Le cochon de Virginie : rose, une ceinture blanche, des taches noires.
    let (peau, groin, noir) = ([236, 164, 156], [214, 122, 120], [66, 48, 52]);
    b(v, [0.0, 0.56, -0.04], [0.31, 0.27, 0.5], peau);
    b(v, [0.0, 0.56, 0.2], [0.316, 0.276, 0.09], [250, 226, 214]);
    pair(v, [0.312, 0.62, -0.28], [0.004, 0.1, 0.12], noir);
    b(v, [0.1, 0.832, -0.2], [0.1, 0.004, 0.14], noir);
    b(v, [0.0, 0.62, 0.62], [0.24, 0.23, 0.18], peau);
    b(v, [0.0, 0.54, 0.83], [0.11, 0.085, 0.05], groin);
    pair(v, [0.045, 0.545, 0.882], [0.02, 0.03, 0.004], noir);
    eyes(v, 0.15, 0.68, 0.802, 0.034, [60, 40, 40]);
    pair_r(v, [0.17, 0.87, 0.64], [0.075, 0.06, 0.03], groin, [24.0, 0.0, -12.0]);
    r(v, [0.02, 0.68, -0.58], [0.03, 0.06, 0.03], groin, [0.0, 0.0, 30.0]);
    b(v, [-0.03, 0.75, -0.59], [0.045, 0.022, 0.03], groin);
    for (z, phase) in [(0.3, 1), (-0.36, -1)] {
        legs(v, [0.19, 0.19, z], [0.085, 0.13, 0.085], peau, phase);
        feet(v, [0.19, 0.035, z], [0.088, 0.035, 0.088], noir, phase, 0.32);
    }
}

fn mouton(v: &mut Vec<Raw>) {
    // Le mouton churro : longue toison, tete et pattes sombres, cornes enroulees.
    let (laine, ombre, face, corne) = ([244, 238, 224], [214, 204, 186], [92, 74, 66], [196, 172, 136]);
    // Le corps tondu ; la laine se pose par-dessus, a sa couleur (voir `toison`).
    b(v, [0.0, 0.8, -0.04], [0.28, 0.27, 0.46], laine);
    b(v, [0.0, 1.06, 0.56], [0.14, 0.17, 0.15], laine);
    b(v, [0.0, 1.08, 0.8], [0.135, 0.15, 0.14], face);
    b(v, [0.0, 1.0, 0.942], [0.08, 0.06, 0.012], [60, 48, 46]);
    b(v, [0.0, 1.26, 0.74], [0.15, 0.06, 0.13], laine);
    eyes(v, 0.095, 1.13, 0.942, 0.03, [180, 130, 60]);
    pair_r(v, [0.22, 1.12, 0.72], [0.08, 0.04, 0.03], face, [0.0, 0.0, -18.0]);
    pair(v, [0.2, 1.24, 0.66], [0.05, 0.055, 0.09], corne);
    pair(v, [0.235, 1.13, 0.6], [0.045, 0.09, 0.05], corne);
    pair(v, [0.25, 1.04, 0.69], [0.04, 0.045, 0.08], corne);
    b(v, [0.0, 0.94, -0.62], [0.08, 0.11, 0.05], ombre);
    for (z, phase) in [(0.34, 1), (-0.4, -1)] {
        legs(v, [0.19, 0.24, z], [0.07, 0.24, 0.07], face, phase);
    }
}

/// La laine d'un mouton de pays, par-dessus son modele : ses touffes, et sa couleur si elle ne se teint pas (None : celle
/// de sa toison, `state & 15`).
pub fn toison_de(e: Espece) -> Option<(Vec<([f32; 3], [f32; 3], f32)>, Option<u32>)> {
    match e {
        MOUTON => Some((toison(), None)),
        shared::suisse::betes::NEZ_NOIR => Some((crate::betes_suisse::toison(), Some(crate::betes_suisse::LAINE))),
        _ => None,
    }
}

/// La laine du mouton : centre, demi-tailles et nuance de chaque touffe, dans le repere du modele.
pub fn toison() -> Vec<([f32; 3], [f32; 3], f32)> {
    let mut v = vec![([0.0, 0.82, -0.04], [0.37, 0.34, 0.54], 1.0), ([0.0, 1.12, 0.58], [0.19, 0.19, 0.15], 1.0)];
    for (x, y, z) in [(0.2, 1.17, 0.2), (-0.2, 1.17, -0.02), (0.18, 1.17, -0.3), (0.0, 1.18, 0.36)] {
        v.push(([x, y, z], [0.14, 0.035, 0.13], 1.04));
    }
    for (z, y) in [(0.26, 0.5), (-0.1, 0.48), (-0.4, 0.5)] {
        v.extend([0.31, -0.31].map(|x| ([x, y, z], [0.07, 0.07, 0.13], 0.88)));
    }
    v
}

fn poule(v: &mut Vec<Raw>) {
    // La poule Rhode Island : rousse, queue verte, crete rouge.
    let (plume, dore, queue, rouge, bec) = ([156, 62, 36], [204, 110, 54], [38, 58, 50], [218, 46, 44], [238, 184, 66]);
    b(v, [0.0, 0.36, 0.0], [0.15, 0.15, 0.2], plume);
    b(v, [0.0, 0.34, 0.17], [0.12, 0.12, 0.06], dore);
    pair(v, [0.165, 0.38, -0.02], [0.02, 0.1, 0.14], dore);
    r(v, [0.0, 0.5, -0.24], [0.05, 0.14, 0.08], queue, [28.0, 0.0, 0.0]);
    pair_r(v, [0.05, 0.46, -0.24], [0.035, 0.12, 0.06], queue, [34.0, 0.0, -14.0]);
    r(v, [0.0, 0.53, 0.17], [0.085, 0.11, 0.08], dore, [10.0, 0.0, 0.0]);
    b(v, [0.0, 0.66, 0.22], [0.085, 0.085, 0.085], plume);
    b(v, [0.0, 0.645, 0.335], [0.035, 0.03, 0.04], bec);
    b(v, [0.0, 0.58, 0.3], [0.03, 0.04, 0.02], rouge);
    for (z, h) in [(0.17, 0.03), (0.22, 0.045), (0.27, 0.03)] {
        b(v, [0.0, 0.745 + h, z], [0.014, h, 0.022], rouge);
    }
    eyes(v, 0.05, 0.68, 0.306, 0.02, [230, 130, 40]);
    legs(v, [0.07, 0.12, 0.0], [0.02, 0.1, 0.02], bec, 1);
    feet(v, [0.07, 0.012, 0.03], [0.045, 0.012, 0.06], bec, 1, 0.22);
}

fn dindon(v: &mut Vec<Raw>) {
    // Le dindon : corps de bronze, roue deployee, tete bleue et caroncule rouge.
    let (bronze, sombre, roue, bord, bleu, rouge) = ([104, 66, 42], [62, 42, 34], [136, 82, 44], [242, 222, 184], [108, 164, 196], [214, 52, 46]);
    b(v, [0.0, 0.5, 0.0], [0.24, 0.23, 0.29], bronze);
    b(v, [0.0, 0.46, 0.28], [0.19, 0.18, 0.06], sombre);
    pair(v, [0.26, 0.52, -0.02], [0.025, 0.15, 0.22], sombre);
    pair(v, [0.27, 0.44, -0.12], [0.02, 0.06, 0.14], bord);
    // La roue, sept plumes en eventail.
    for k in -3i32..=3 {
        let a = k as f32 * 22.0;
        let (s, c) = a.to_radians().sin_cos();
        r(v, [s * 0.36, 0.62 + c * 0.32, -0.33 - 0.004 * k.unsigned_abs() as f32], [0.085, 0.24, 0.012], roue, [0.0, 0.0, -a]);
        r(v, [s * 0.585, 0.62 + c * 0.545, -0.335 - 0.004 * k.unsigned_abs() as f32], [0.1, 0.035, 0.013], bord, [0.0, 0.0, -a]);
        r(v, [s * 0.5, 0.62 + c * 0.46, -0.326 - 0.004 * k.unsigned_abs() as f32], [0.088, 0.022, 0.013], BLACK, [0.0, 0.0, -a]);
    }
    r(v, [0.0, 0.78, 0.28], [0.07, 0.17, 0.07], bleu, [14.0, 0.0, 0.0]);
    b(v, [0.0, 0.96, 0.35], [0.075, 0.075, 0.085], bleu);
    b(v, [0.0, 0.94, 0.47], [0.032, 0.028, 0.05], [236, 190, 100]);
    b(v, [0.03, 0.87, 0.46], [0.018, 0.075, 0.018], rouge);
    b(v, [0.0, 0.76, 0.37], [0.045, 0.09, 0.03], rouge);
    eyes(v, 0.045, 0.98, 0.437, 0.018, [40, 30, 30]);
    legs(v, [0.11, 0.15, 0.0], [0.03, 0.14, 0.03], [222, 138, 110], 1);
    feet(v, [0.11, 0.015, 0.04], [0.06, 0.015, 0.08], [222, 138, 110], 1, 0.29);
}

fn bison(v: &mut Vec<Raw>) {
    // Le bison : la bosse, la criniere sombre jusqu'aux genoux, l'arriere ras et fauve.
    let (criniere, noir, fauve, corne) = ([74, 46, 32], [44, 28, 24], [128, 84, 52], [58, 48, 44]);
    b(v, [0.0, 1.0, -0.42], [0.42, 0.4, 0.56], fauve);
    b(v, [0.0, 1.18, 0.3], [0.52, 0.54, 0.46], criniere);
    b(v, [0.0, 1.76, 0.18], [0.34, 0.12, 0.36], criniere);
    b(v, [0.0, 1.9, 0.16], [0.2, 0.05, 0.24], noir);
    r(v, [0.0, 1.5, -0.3], [0.3, 0.1, 0.3], fauve, [-22.0, 0.0, 0.0]);
    b(v, [0.0, 0.6, 0.34], [0.36, 0.1, 0.36], noir);
    // La tete basse, la barbe, la toque.
    b(v, [0.0, 1.02, 0.92], [0.31, 0.32, 0.24], criniere);
    b(v, [0.0, 1.36, 0.86], [0.25, 0.09, 0.22], noir);
    b(v, [0.0, 0.84, 1.2], [0.18, 0.16, 0.08], [92, 62, 48]);
    b(v, [0.0, 0.78, 1.284], [0.13, 0.07, 0.008], BLACK);
    b(v, [0.0, 0.6, 1.0], [0.14, 0.14, 0.12], noir);
    eyes(v, 0.21, 1.1, 1.163, 0.036, [104, 60, 30]);
    pair_r(v, [0.36, 1.26, 0.86], [0.08, 0.05, 0.05], corne, [0.0, 0.0, 12.0]);
    pair_r(v, [0.44, 1.38, 0.87], [0.035, 0.11, 0.036], corne, [0.0, 0.0, 10.0]);
    pair_r(v, [0.36, 1.08, 0.8], [0.07, 0.05, 0.03], noir, [0.0, 0.0, -22.0]);
    r(v, [0.0, 1.06, -1.02], [0.03, 0.2, 0.03], fauve, [12.0, 0.0, 0.0]);
    b(v, [0.0, 0.82, -1.07], [0.055, 0.08, 0.05], noir);
    legs(v, [0.3, 0.37, 0.42], [0.13, 0.28, 0.13], noir, 1);
    feet(v, [0.3, 0.05, 0.42], [0.1, 0.05, 0.11], BLACK, 1, 0.65);
    legs(v, [0.26, 0.37, -0.68], [0.1, 0.28, 0.12], fauve, -1);
    feet(v, [0.26, 0.05, -0.68], [0.095, 0.05, 0.11], BLACK, -1, 0.65);
}

/// Les bras le long du corps, en avant de `tendu` degres, et les jambes d'un humain.
pub(crate) fn membres(v: &mut Vec<Raw>, bras: Col, jambes: Col, pied: Col, tendu: f32) {
    legs(v, [0.12, 0.42, 0.0], [0.1, 0.36, 0.11], jambes, 1);
    feet(v, [0.12, 0.07, 0.03], [0.11, 0.07, 0.15], pied, 1, 0.78);
    if tendu == 0.0 {
        legs(v, [0.34, 1.12, 0.0], [0.08, 0.34, 0.09], bras, -1);
    } else {
        let (s, c) = tendu.to_radians().sin_cos();
        pair_r(v, [0.34, 1.4 - 0.3 * c, 0.3 * s], [0.08, 0.34, 0.09], bras, [-tendu, 0.0, 0.0]);
    }
}

fn epouvantail(v: &mut Vec<Raw>) {
    // L'epouvantail : sac de toile cousu, chapeau de paille, veste de toile, paille aux manches.
    let (sac, paille, veste, jean, fil) = ([212, 180, 128], [234, 190, 84], [154, 62, 44], [74, 92, 128], [60, 40, 36]);
    membres(v, veste, jean, [94, 66, 44], 78.0);
    b(v, [0.0, 1.1, 0.0], [0.26, 0.34, 0.15], veste);
    b(v, [0.0, 1.06, 0.152], [0.07, 0.3, 0.006], sac);
    b(v, [0.0, 0.8, 0.0], [0.265, 0.035, 0.155], paille);
    b(v, [0.13, 1.2, 0.156], [0.06, 0.06, 0.006], [226, 180, 90]);
    pair_r(v, [0.34, 1.32, 0.72], [0.1, 0.06, 0.1], paille, [0.0, 0.0, 0.0]);
    pair(v, [0.12, 0.16, 0.02], [0.13, 0.035, 0.14], paille);
    b(v, [0.0, 1.46, 0.0], [0.15, 0.04, 0.13], paille);
    b(v, [0.0, 1.68, 0.0], [0.21, 0.21, 0.2], sac);
    // Le visage cousu : des yeux en triangle qui luisent, une bouche de fil.
    pair_r(v, [0.09, 1.74, 0.202], [0.05, 0.04, 0.004], BLACK, [0.0, 0.0, 18.0]);
    pair(v, [0.09, 1.735, 0.207], [0.022, 0.02, 0.004], [255, 150, 40]);
    b(v, [0.0, 1.585, 0.202], [0.13, 0.012, 0.004], fil);
    for x in [-0.1f32, -0.05, 0.0, 0.05, 0.1] {
        b(v, [x, 1.585, 0.205], [0.008, 0.032, 0.004], fil);
    }
    // Le chapeau, en deux etages.
    b(v, [0.0, 1.88, 0.0], [0.38, 0.025, 0.36], paille);
    b(v, [0.0, 1.95, 0.0], [0.23, 0.06, 0.22], paille);
    b(v, [0.0, 1.92, 0.0], [0.236, 0.02, 0.226], veste);
    r(v, [0.02, 2.07, -0.03], [0.14, 0.09, 0.13], paille, [-14.0, 0.0, 8.0]);
}

fn hors_la_loi(v: &mut Vec<Raw>) {
    // Le hors-la-loi : cache-poussiere pale, foulard rouge, chapeau noir, le visage d'un mort.
    let (manteau, ombre, peau, foulard, noir, or) = ([186, 190, 200], [130, 136, 152], [198, 214, 214], [176, 44, 48], [42, 40, 52], [226, 182, 76]);
    membres(v, manteau, [86, 90, 110], noir, 0.0);
    b(v, [0.0, 1.1, 0.0], [0.26, 0.34, 0.15], manteau);
    b(v, [0.0, 1.1, 0.153], [0.09, 0.32, 0.005], [98, 78, 84]);
    b(v, [0.0, 0.79, 0.0], [0.27, 0.03, 0.16], [84, 56, 44]);
    b(v, [0.0, 0.79, 0.165], [0.045, 0.035, 0.008], or);
    pair(v, [0.2, 0.52, -0.02], [0.07, 0.26, 0.16], manteau);
    b(v, [0.0, 0.5, -0.155], [0.25, 0.28, 0.02], ombre);
    b(v, [0.15, 1.28, 0.157], [0.035, 0.035, 0.006], or);
    b(v, [0.0, 1.45, 0.02], [0.17, 0.05, 0.16], foulard);
    r(v, [0.0, 1.36, 0.17], [0.1, 0.07, 0.015], foulard, [0.0, 0.0, 45.0]);
    b(v, [0.0, 1.68, 0.0], [0.2, 0.2, 0.2], peau);
    // Le foulard lui couvre le bas du visage ; les yeux brillent bleu.
    b(v, [0.0, 1.58, 0.0], [0.208, 0.1, 0.21], foulard);
    pair(v, [0.085, 1.73, 0.203], [0.05, 0.026, 0.004], BLACK);
    pair(v, [0.085, 1.73, 0.208], [0.022, 0.018, 0.004], [120, 230, 255]);
    b(v, [0.0, 1.85, 0.0], [0.35, 0.02, 0.33], noir);
    pair_r(v, [0.36, 1.88, 0.0], [0.05, 0.018, 0.28], noir, [0.0, 0.0, 32.0]);
    b(v, [0.0, 1.97, 0.0], [0.2, 0.11, 0.19], noir);
    b(v, [0.0, 1.89, 0.0], [0.206, 0.025, 0.196], [150, 110, 60]);
}

fn habitant(v: &mut Vec<Raw>) {
    // L'habitant des villes : chemise de coton clair, bretelles, pantalon de toile, bottes, chapeau de feutre.
    let (chemise, toile, peau, cuir, feutre, poil) = ([232, 222, 200], [74, 92, 126], [240, 200, 168], [96, 62, 40], [150, 118, 82], [112, 74, 44]);
    membres(v, chemise, toile, cuir, 0.0);
    b(v, [0.0, 1.1, 0.0], [0.26, 0.34, 0.15], chemise);
    b(v, [0.0, 0.79, 0.0], [0.266, 0.035, 0.156], cuir);
    b(v, [0.0, 0.79, 0.16], [0.04, 0.03, 0.008], [226, 182, 76]);
    for z in [0.153, -0.153] {
        pair(v, [0.14, 1.12, z], [0.025, 0.31, 0.005], [140, 60, 46]);
    }
    b(v, [0.0, 1.43, 0.02], [0.15, 0.035, 0.15], [176, 60, 52]);
    b(v, [0.0, 1.68, 0.0], [0.2, 0.2, 0.2], peau);
    // Les cheveux, les favoris, la moustache.
    b(v, [0.0, 1.72, -0.03], [0.208, 0.15, 0.185], poil);
    eyes(v, 0.085, 1.7, 0.203, 0.04, [62, 84, 104]);
    b(v, [0.0, 1.63, 0.208], [0.035, 0.035, 0.02], [226, 180, 148]);
    b(v, [0.0, 1.585, 0.204], [0.09, 0.02, 0.008], poil);
    // Le chapeau.
    b(v, [0.0, 1.87, 0.0], [0.34, 0.02, 0.32], feutre);
    b(v, [0.0, 1.97, 0.0], [0.2, 0.1, 0.19], feutre);
    b(v, [0.0, 2.075, 0.0], [0.08, 0.008, 0.17], [122, 94, 64]);
}

fn montagnard(v: &mut Vec<Raw>) {
    // L'habitant des Alpes : bredzon bleu nuit aux revers brodes, manches blanches bouffantes, drap brun, guetres, et le
    // chapeau de paille ronde ; les bords ont la taille de celui de l'Amerique, pour porter le meme ruban de metier.
    let (blanc, bleu, drap, peau, cuir, paille, poil, brode) = ([240, 238, 230], [44, 56, 92], [104, 78, 58], [238, 194, 160], [70, 48, 36], [214, 184, 112], [92, 62, 40], [226, 206, 120]);
    membres(v, blanc, drap, cuir, 0.0);
    b(v, [0.0, 1.1, 0.0], [0.26, 0.34, 0.15], bleu);
    b(v, [0.0, 1.16, 0.153], [0.07, 0.28, 0.005], blanc);
    // Les revers : une fleur brodee de chaque cote, un lisere clair.
    pair(v, [0.085, 1.16, 0.156], [0.014, 0.28, 0.005], brode);
    pair(v, [0.165, 1.28, 0.154], [0.03, 0.03, 0.005], WHITE);
    pair(v, [0.165, 1.28, 0.158], [0.012, 0.012, 0.005], brode);
    // Les manches courtes et bouffantes.
    pair(v, [0.36, 1.33, 0.0], [0.115, 0.12, 0.145], bleu);
    b(v, [0.0, 0.79, 0.0], [0.266, 0.035, 0.156], cuir);
    b(v, [0.0, 0.79, 0.16], [0.045, 0.03, 0.008], brode);
    b(v, [0.0, 1.43, 0.02], [0.13, 0.03, 0.14], blanc);
    b(v, [0.0, 1.68, 0.0], [0.2, 0.2, 0.2], peau);
    b(v, [0.0, 1.74, -0.03], [0.208, 0.13, 0.185], poil);
    eyes(v, 0.085, 1.7, 0.203, 0.04, [70, 96, 70]);
    b(v, [0.0, 1.63, 0.208], [0.035, 0.035, 0.02], [224, 170, 138]);
    // La barbe en collier, les joues rouges de l'altitude.
    b(v, [0.0, 1.5, 0.12], [0.15, 0.04, 0.09], poil);
    pair(v, [0.13, 1.62, 0.202], [0.035, 0.025, 0.004], [226, 146, 122]);
    b(v, [0.0, 1.87, 0.0], [0.3, 0.02, 0.29], paille);
    b(v, [0.0, 1.95, 0.0], [0.2, 0.08, 0.19], paille);
}

/// Ce que porte l'habitant de son metier : le tablier ou le gilet, le ruban de son chapeau, son insigne de niveau, dans
/// le repere de son modele. `kasa` : il est du Japon, son chapeau est plus haut.
pub fn atours(metier: shared::trade::Metier, niveau: u8, kasa: bool) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let Some(f) = shared::metiers::fiche(metier) else { return vec![] };
    let insigne = [[140, 140, 140], [220, 220, 224], [240, 200, 60], [60, 200, 110], [100, 230, 230]][(niveau.clamp(1, 5) - 1) as usize];
    let ruban = if kasa { ([0.0, 2.02, 0.0], [0.245, 0.02, 0.245]) } else { ([0.0, 1.905, 0.0], [0.206, 0.022, 0.196]) };
    vec![([0.0, 0.98, 0.16], [0.2, 0.28, 0.008], f.tenue[0]), ([0.0, 1.27, 0.162], [0.11, 0.03, 0.008], f.tenue[0]), (ruban.0, ruban.1, f.tenue[1]), ([0.17, 1.3, 0.164], [0.035, 0.035, 0.008], insigne)]
}

fn feu(v: &mut Vec<Raw>) {
    // Le feu des marais : une flamme pale qui flotte, un coeur blanc, des lueurs autour.
    let (coeur, clair, vert, bleu) = ([244, 255, 240], [186, 255, 200], [98, 230, 160], [70, 176, 190]);
    b(v, [0.0, 0.2, 0.0], [0.1, 0.12, 0.1], coeur);
    r(v, [0.0, 0.2, 0.0], [0.15, 0.13, 0.15], clair, [0.0, 45.0, 0.0]);
    r(v, [0.0, 0.36, 0.0], [0.1, 0.12, 0.1], vert, [0.0, 20.0, 8.0]);
    r(v, [0.02, 0.52, 0.0], [0.055, 0.09, 0.055], bleu, [0.0, 45.0, -12.0]);
    for (x, y, z) in [(0.24, 0.3, 0.05), (-0.2, 0.42, -0.12), (-0.18, 0.1, 0.18), (0.1, 0.56, -0.2)] {
        b(v, [x, y, z], [0.03, 0.035, 0.03], clair);
    }
    pair(v, [0.045, 0.24, 0.152], [0.016, 0.03, 0.004], [30, 70, 70]);
}

fn mineur(v: &mut Vec<Raw>) {
    // Le mineur fantome : salopette de toile, barbe blanche, chapeau a bougie, pioche a la main.
    let (chemise, jean, peau, barbe, cuir, fer) = ([176, 92, 84], [92, 112, 146], [190, 206, 200], [236, 236, 228], [102, 74, 54], [150, 156, 168]);
    membres(v, chemise, jean, [78, 56, 46], 0.0);
    b(v, [0.0, 1.1, 0.0], [0.26, 0.34, 0.15], chemise);
    b(v, [0.0, 0.98, 0.0], [0.268, 0.22, 0.158], jean);
    pair(v, [0.14, 1.3, 0.0], [0.04, 0.15, 0.158], jean);
    pair(v, [0.14, 1.19, 0.162], [0.02, 0.02, 0.006], [226, 182, 76]);
    b(v, [0.0, 1.68, 0.0], [0.2, 0.2, 0.19], peau);
    b(v, [0.0, 1.53, 0.12], [0.18, 0.12, 0.1], barbe);
    b(v, [0.0, 1.4, 0.16], [0.11, 0.06, 0.06], barbe);
    b(v, [0.0, 1.64, 0.2], [0.045, 0.04, 0.03], [214, 170, 160]);
    pair(v, [0.085, 1.74, 0.193], [0.045, 0.03, 0.004], BLACK);
    pair(v, [0.085, 1.74, 0.198], [0.02, 0.02, 0.004], WHITE);
    b(v, [0.0, 1.87, 0.0], [0.28, 0.02, 0.27], cuir);
    b(v, [0.0, 1.96, 0.0], [0.21, 0.08, 0.2], cuir);
    b(v, [0.0, 1.99, 0.22], [0.03, 0.06, 0.03], WHITE);
    b(v, [0.0, 2.08, 0.22], [0.02, 0.035, 0.02], [255, 190, 70]);
    // La pioche.
    r(v, [0.36, 0.86, 0.26], [0.025, 0.025, 0.36], [140, 100, 62], [-20.0, 0.0, 0.0]);
    r(v, [0.36, 0.99, 0.6], [0.03, 0.24, 0.035], fer, [-20.0, 0.0, 0.0]);
}

/// Rien de plus que son corps : de quoi savoir si une creature luit (le feu des marais).
pub fn luit(e: Espece) -> bool {
    e == FEU_DES_MARAIS || crate::betes_suisse::luit(e)
}

/// Un fantome se voit a demi.
pub fn fantome(e: Espece) -> bool {
    matches!(e, HORS_LA_LOI | MINEUR_FANTOME | FEU_DES_MARAIS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::betes::toutes;
    use glam::Vec3;

    /// Chaque creature de pays a son modele, qui tient dans sa case et dans la hauteur de son corps.
    /// Un modele trop grand pour sa case retombait sur un seul pixel noir : le bateau a aubes etait une ombre.
    #[test]
    fn chaque_vehicule_a_ses_couleurs() {
        use shared::mobs::{BOB, CANOE, CREMAILLERE, GRANDE_CABINE, LOCO_PACIFIQUE, MONTGOLFIERE, POSTALE, VOITURE};
        for e in (CANOE..=VOITURE).chain(MONTGOLFIERE..=LOCO_PACIFIQUE).chain(POSTALE..=CREMAILLERE).chain(BOB..=GRANDE_CABINE).chain([shared::mobs::BROUETTE, shared::mobs::CHARRETTE]).chain(shared::mobs::RAMES.into_iter().flatten()) {
            let (m, px) = peint(e).expect("un modele");
            let coins: std::collections::HashSet<[u32; 2]> = m.parts.iter().flat_map(|p| &p.uv).map(|u| [u[0].to_bits(), u[1].to_bits()]).collect();
            assert!(coins.len() >= m.parts.len() * 5, "{e} : {} faces pour {} pieces", coins.len(), m.parts.len());
            let teintes: std::collections::HashSet<&[u8]> = px.chunks(4).filter(|p| p[3] > 0).collect();
            assert!(teintes.len() >= 8, "{e} : {} teintes", teintes.len());
        }
    }

    #[test]
    fn chaque_creature_de_pays_a_son_modele() {
        let mut fautes = Vec::new();
        for e in toutes() {
            let (m, px) = peint(e).expect("un modele");
            let mot = fiche(e).unwrap().mot;
            if m.parts.len() < 8 || px.len() != CELL * CELL * 4 {
                fautes.push(format!("{mot} : {} pieces", m.parts.len()));
            }
            let (bas, haut) = m.parts.iter().filter(|p| p.rot == Vec3::ZERO).fold((9.0f32, -9.0f32), |(a, b), p| (a.min(p.c.y - p.h.y), b.max(p.c.y + p.h.y)));
            // Les nageoires sont tournees : on ne compte pas les pieds de qui vit dans l'eau.
            if !(bas > -0.01 && bas < if shared::usa::faune::nageuse(e) || shared::usa::faune::poisson(e) { 0.3 } else { 0.12 }) {
                fautes.push(format!("{mot} : les pieds a {bas}"));
            }
            if haut as f64 >= fiche(e).unwrap().taille.1 + 0.35 {
                fautes.push(format!("{mot} : le haut a {haut} pour {}", fiche(e).unwrap().taille.1));
            }
            assert!(couleurs(e).is_some());
        }
        assert!(fautes.is_empty(), "{}", fautes.join("\n"));
    }
}
