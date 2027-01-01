//! La brouette et la charrette a bras : du bois assemble, des roues cerclees de fer. Le devant est vers +z.
use crate::models::{b, pair, pair_r, r, Col, Raw};
use crate::vehicules_usa::roue;
use shared::mobs::{Espece, BROUETTE, CHARRETTE};

const BOIS: Col = [168, 122, 74];
const CLAIR: Col = [190, 146, 94];
const SOMBRE: Col = [122, 84, 50];
const FER: Col = [82, 82, 88];

pub fn brut(e: Espece) -> Option<Vec<Raw>> {
    let mut v = Vec::new();
    match e {
        BROUETTE => brouette(&mut v),
        CHARRETTE => charrette(&mut v),
        _ => return None,
    }
    Some(v)
}
/// Ou elle pivote quand on la leve ou qu'on la pose : son essieu (haut, avant).
pub fn essieu(e: Espece) -> [f32; 2] {
    if e == BROUETTE { [0.21, 0.62] } else { [0.52, 0.0] }
}
/// Ou se ferme la main droite de qui la mene (sur le cote, haut, avant) ; la gauche, en face.
pub fn poignee(e: Espece) -> [f32; 3] {
    if e == BROUETTE { [0.24, 0.42, -0.92] } else { [0.22, 0.715, 1.94] }
}
/// Ou repose ce qu'elle porte : le fond de sa caisse (haut, avant), et de combien le tas y est reduit.
pub fn caisse(e: Espece) -> ([f32; 2], f32) {
    if e == BROUETTE { ([0.40, -0.02], 0.30) } else { ([0.765, 0.0], 0.46) }
}

fn brouette(v: &mut Vec<Raw>) {
    // Les deux longerons, des poignees a l'essieu, et les poignees tournees.
    pair_r(v, [0.24, 0.32, -0.12], [0.022, 0.026, 0.78], SOMBRE, [7.0, 0.0, 0.0]);
    pair_r(v, [0.24, 0.425, -0.93], [0.02, 0.02, 0.09], CLAIR, [7.0, 0.0, 0.0]);
    // La caisse : un fond, deux flancs qui s'ouvrent, un dosseret, un devant tres couche ou glisse la charge.
    b(v, [0.0, 0.385, -0.06], [0.24, 0.014, 0.33], CLAIR);
    pair_r(v, [0.31, 0.53, -0.04], [0.014, 0.155, 0.38], BOIS, [0.0, 0.0, -22.0]);
    r(v, [0.0, 0.53, -0.43], [0.30, 0.155, 0.014], BOIS, [-16.0, 0.0, 0.0]);
    r(v, [0.0, 0.54, 0.41], [0.30, 0.19, 0.014], BOIS, [38.0, 0.0, 0.0]);
    pair_r(v, [0.372, 0.675, -0.04], [0.018, 0.012, 0.40], SOMBRE, [0.0, 0.0, -22.0]);
    // Les joints des planches.
    for x in [-0.12, 0.0, 0.12] {
        b(v, [x, 0.4005, -0.06], [0.004, 0.001, 0.33], SOMBRE);
    }
    // Les deux pieds, leur entretoise.
    pair_r(v, [0.25, 0.17, -0.40], [0.022, 0.18, 0.026], SOMBRE, [8.0, 0.0, 0.0]);
    b(v, [0.0, 0.14, -0.42], [0.25, 0.016, 0.016], SOMBRE);
    // L'essieu, ses paliers, et la roue seule.
    b(v, [0.0, 0.21, 0.62], [0.25, 0.014, 0.014], FER);
    pair(v, [0.24, 0.215, 0.62], [0.026, 0.04, 0.045], FER);
    roue(v, [0.0, 0.21, 0.62], 0.21, 0.028, 5, FER, CLAIR);
}

fn charrette(v: &mut Vec<Raw>) {
    // Le plancher, ses lattes, les traverses.
    b(v, [0.0, 0.745, 0.0], [0.46, 0.018, 0.80], CLAIR);
    for x in [-0.28, -0.09, 0.09, 0.28] {
        b(v, [x, 0.7645, 0.0], [0.004, 0.001, 0.80], SOMBRE);
    }
    for z in [-0.6, 0.0, 0.6] {
        b(v, [0.0, 0.70, z], [0.47, 0.03, 0.035], SOMBRE);
    }
    // Les ridelles : deux lisses sur quatre montants, une planche pleine en bas.
    pair(v, [0.475, 0.90, 0.0], [0.014, 0.14, 0.80], BOIS);
    pair(v, [0.475, 1.17, 0.0], [0.016, 0.026, 0.82], SOMBRE);
    for z in [-0.76, -0.26, 0.26, 0.76] {
        pair(v, [0.499, 0.97, z], [0.014, 0.23, 0.024], SOMBRE);
    }
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.90, 0.80 * s], [0.46, 0.14, 0.014], BOIS);
        b(v, [0.0, 1.17, 0.80 * s], [0.48, 0.026, 0.016], SOMBRE);
    }
    // Les brancards, la barre ou l'on pousse du ventre, et les deux chambrieres qui la tiennent quand on la pose.
    pair(v, [0.36, 0.715, 1.12], [0.024, 0.026, 0.88], SOMBRE);
    b(v, [0.0, 0.715, 1.94], [0.38, 0.02, 0.02], CLAIR);
    pair(v, [0.36, 0.47, 1.05], [0.018, 0.22, 0.02], BOIS);
    // L'essieu, ses brides, et les deux grandes roues.
    b(v, [0.0, 0.52, 0.0], [0.60, 0.022, 0.022], FER);
    b(v, [0.0, 0.61, 0.0], [0.42, 0.07, 0.05], SOMBRE);
    pair(v, [0.34, 0.60, 0.0], [0.03, 0.10, 0.012], FER);
    roue(v, [0.58, 0.52, 0.0], 0.52, 0.032, 6, FER, BOIS);
}
