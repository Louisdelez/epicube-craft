//! Les modeles des betes sauvages de la Suisse (lots B7 a B10 de son plan) et de ses deux chiens (B6) : decrits par
//! le code comme ceux des USA (`betes_terre`), dont ils pretent les cervides, les ours, les poissons et les rapaces ;
//! peints a la premiere rencontre. Le saint-bernard n'a pas de tonnelet.
use crate::betes_terre::{aile, cervide, ours, poisson, queue, rapace};
use crate::models::{b, eyes, feet, legs, pair, pair_r, r, Col, Raw, BLACK, WHITE};
use shared::mobs::Espece;
use shared::suisse::faune::*;

/// Le modele d'une bete sauvage de Suisse, s'il en est une.
pub fn brut(e: Espece, v: &mut Vec<Raw>) -> bool {
    match e {
        BOUQUETIN => bouquetin(v),
        CHAMOIS => chamois(v),
        MARMOTTE => marmotte(v),
        LIEVRE_VARIABLE => lievre(v),
        HERMINE => hermine(v),
        LAGOPEDE => lagopede(v),
        AIGLE_ROYAL => rapace(v, 0.86, [92, 62, 40], [62, 44, 32], [178, 132, 64], [72, 52, 38], [70, 66, 66], [214, 150, 44]),
        GYPAETE => {
            rapace(v, 1.08, [214, 144, 76], [58, 54, 60], [236, 222, 196], [58, 54, 60], [206, 200, 186], [232, 84, 62]);
            // La barbe noire sous le bec, le bandeau de l'oeil.
            b(v, [0.0, 0.44, 0.5], [0.02, 0.05, 0.02], BLACK);
            pair(v, [0.094, 0.565, 0.36], [0.003, 0.012, 0.05], BLACK);
        }
        CERF_ELAPHE => cerf(v),
        CHEVREUIL => chevreuil(v),
        LYNX => lynx(v),
        OURS_BRUN => ours(v, 0.9, [112, 74, 48], [78, 52, 36], [152, 114, 80], true),
        ECUREUIL => ecureuil(v),
        BLAIREAU => blaireau(v),
        GRAND_TETRAS => tetras(v),
        CASSENOIX => cassenoix(v),
        SALAMANDRE => salamandre(v),
        VIPERE => vipere(v),
        APOLLON => apollon(v),
        SANGLIER => sanglier(v),
        TRUITE => {
            poisson(v, [0.07, 0.11, 0.26], [122, 120, 74], [236, 224, 192], [112, 106, 72]);
            for (y, z, c) in [(0.2, 0.1, [196, 64, 52]), (0.13, -0.04, [40, 36, 34]), (0.19, -0.14, [196, 64, 52]), (0.11, 0.16, [40, 36, 34])] {
                pair(v, [0.073, y, z], [0.004, 0.014, 0.014], c);
            }
        }
        OMBLE => {
            poisson(v, [0.07, 0.11, 0.26], [70, 86, 98], [226, 108, 74], [222, 124, 92]);
            for (y, z) in [(0.2, 0.08), (0.18, -0.08), (0.22, -0.18)] {
                pair(v, [0.073, y, z], [0.004, 0.012, 0.012], [236, 220, 190]);
            }
        }
        FERA => poisson(v, [0.065, 0.1, 0.25], [150, 172, 184], [238, 240, 242], [122, 140, 152]),
        BROCHET => {
            poisson(v, [0.07, 0.1, 0.34], [86, 112, 64], [228, 224, 182], [108, 112, 66]);
            // Le long bec plat, les barres claires.
            b(v, [0.0, 0.13, 0.42], [0.045, 0.03, 0.08], [96, 120, 70]);
            for z in [0.16, 0.0, -0.16] {
                pair(v, [0.073, 0.15, z], [0.004, 0.05, 0.02], [190, 198, 120]);
            }
        }
        CYGNE => cygne(v),
        GREBE => grebe(v),
        ECREVISSE => ecrevisse(v),
        CIGOGNE => cigogne(v),
        _ => return false,
    }
    true
}

/// Le battement des ailes : sa frequence et son ampleur.
pub fn battement(e: Espece) -> (f32, f32) {
    match e {
        AIGLE_ROYAL => (2.0, 0.55),
        GYPAETE => (1.2, 0.5),
        APOLLON => (2.8, 1.0),
        CIGOGNE => (1.6, 0.5),
        _ => (0.0, 0.0),
    }
}

/// Les quatre pattes d'un quadrupede : a `z` devant et derriere, l'ecart `x`, leur hauteur, leur couleur et celle des
/// pieds.
fn pattes(v: &mut Vec<Raw>, x: f32, [av, ar]: [f32; 2], haut: f32, epais: f32, robe: Col, pied: Col) {
    for (z, phase) in [(av, 1), (ar, -1)] {
        legs(v, [x, haut * 0.55, z], [epais, haut * 0.45, epais * 1.1], robe, phase);
        feet(v, [x, haut * 0.06, z + 0.01], [epais * 1.05, haut * 0.06, epais * 1.3], pied, phase, haut);
    }
}

fn bouquetin(v: &mut Vec<Raw>) {
    let (robe, ventre, sombre, corne) = ([126, 104, 80], [214, 200, 176], [70, 56, 44], [150, 128, 96]);
    cervide(v, 0.6, [0.24, 0.26, 0.44], robe, ventre, sombre);
    // Les grandes cornes noueuses, en arc vers l'arriere ; la barbiche.
    for (y, z, rx, h) in [(1.56, 0.6, -18.0, 0.1), (1.72, 0.5, -42.0, 0.1), (1.82, 0.35, -68.0, 0.09), (1.84, 0.2, -96.0, 0.07)] {
        pair_r(v, [0.075, y, z], [0.042, h, 0.042], corne, [rx, 0.0, -6.0]);
        pair_r(v, [0.075, y, z + 0.002], [0.046, 0.012, 0.046], [112, 94, 70], [rx, 0.0, -6.0]);
    }
    b(v, [0.0, 1.2, 0.86], [0.03, 0.07, 0.03], sombre);
}

fn chamois(v: &mut Vec<Raw>) {
    let (robe, ventre, sombre) = ([112, 86, 64], [196, 176, 146], [40, 32, 30]);
    cervide(v, 0.6, [0.19, 0.21, 0.38], robe, ventre, sombre);
    // La face blanche barree de noir, les petites cornes en crochet.
    pair(v, [0.1, 1.23, 0.62], [0.004, 0.08, 0.09], WHITE);
    pair(v, [0.101, 1.25, 0.64], [0.004, 0.025, 0.07], BLACK);
    pair_r(v, [0.05, 1.4, 0.6], [0.018, 0.09, 0.018], BLACK, [-6.0, 0.0, 0.0]);
    pair(v, [0.05, 1.49, 0.56], [0.016, 0.018, 0.04], BLACK);
    b(v, [0.0, 0.94, 0.0], [0.03, 0.01, 0.34], sombre);
}

fn marmotte(v: &mut Vec<Raw>) {
    let (robe, creme, sombre) = ([150, 112, 74], [214, 186, 146], [72, 52, 40]);
    b(v, [0.0, 0.2, -0.02], [0.15, 0.13, 0.22], robe);
    b(v, [0.0, 0.08, 0.0], [0.12, 0.02, 0.18], creme);
    b(v, [0.0, 0.32, 0.2], [0.11, 0.1, 0.1], robe);
    b(v, [0.0, 0.29, 0.31], [0.06, 0.05, 0.03], creme);
    b(v, [0.0, 0.31, 0.342], [0.02, 0.014, 0.004], BLACK);
    // Les incisives orange.
    b(v, [0.0, 0.25, 0.342], [0.016, 0.02, 0.004], [236, 150, 62]);
    eyes(v, 0.07, 0.36, 0.303, 0.02, [40, 28, 24]);
    pair(v, [0.08, 0.42, 0.16], [0.022, 0.02, 0.014], sombre);
    queue(v, [0.0, 0.2, -0.3], [0.04, 0.04, 0.08], sombre, [0.2, -0.22]);
    pattes(v, 0.1, [0.12, -0.14], 0.1, 0.035, robe, sombre);
}

fn lievre(v: &mut Vec<Raw>) {
    let (blanc, gris) = ([238, 238, 242], [196, 196, 206]);
    b(v, [0.0, 0.22, -0.04], [0.11, 0.11, 0.18], blanc);
    b(v, [0.0, 0.34, 0.16], [0.08, 0.08, 0.09], blanc);
    b(v, [0.0, 0.31, 0.26], [0.04, 0.035, 0.02], gris);
    eyes(v, 0.055, 0.37, 0.25, 0.018, [70, 50, 40]);
    // Les longues oreilles a bout noir.
    pair_r(v, [0.04, 0.52, 0.12], [0.025, 0.12, 0.014], blanc, [-14.0, 0.0, -8.0]);
    pair_r(v, [0.05, 0.63, 0.09], [0.026, 0.03, 0.016], BLACK, [-14.0, 0.0, -8.0]);
    b(v, [0.0, 0.26, -0.24], [0.04, 0.04, 0.03], blanc);
    pair(v, [0.08, 0.1, -0.12], [0.045, 0.1, 0.09], blanc);
    pattes(v, 0.07, [0.12, -0.1], 0.13, 0.03, blanc, gris);
}

fn hermine(v: &mut Vec<Raw>) {
    let (brun, creme) = ([150, 104, 66], [244, 232, 200]);
    b(v, [0.0, 0.12, -0.02], [0.06, 0.055, 0.19], brun);
    b(v, [0.0, 0.07, 0.02], [0.05, 0.012, 0.16], creme);
    b(v, [0.0, 0.17, 0.22], [0.055, 0.05, 0.06], brun);
    b(v, [0.0, 0.14, 0.29], [0.04, 0.03, 0.02], creme);
    b(v, [0.0, 0.16, 0.312], [0.012, 0.01, 0.004], BLACK);
    eyes(v, 0.035, 0.19, 0.28, 0.014, [24, 20, 20]);
    pair(v, [0.04, 0.23, 0.2], [0.016, 0.016, 0.01], brun);
    queue(v, [0.0, 0.14, -0.26], [0.022, 0.022, 0.08], brun, [0.14, -0.2]);
    queue(v, [0.0, 0.14, -0.37], [0.025, 0.025, 0.035], BLACK, [0.14, -0.2]);
    pattes(v, 0.04, [0.13, -0.13], 0.07, 0.02, brun, brun);
}

/// Un oiseau qui marche : son corps, sa tete, son bec, sa queue et ses pattes.
fn oiseau(v: &mut Vec<Raw>, k: f32, corps: Col, tete: Col, bec: Col, queue_: Col, patte: Col) {
    let s = |p: [f32; 3]| p.map(|a| a * k);
    b(v, s([0.0, 0.25, 0.0]), s([0.12, 0.11, 0.17]), corps);
    pair(v, s([0.122, 0.26, -0.02]), s([0.006, 0.08, 0.13]), corps);
    b(v, s([0.0, 0.42, 0.14]), s([0.07, 0.07, 0.08]), tete);
    b(v, s([0.0, 0.41, 0.25]), s([0.02, 0.018, 0.04]), bec);
    eyes(v, 0.05 * k, 0.44 * k, 0.21 * k, 0.014 * k, [30, 24, 22]);
    queue(v, s([0.0, 0.28, -0.22]), s([0.08, 0.02, 0.08]), queue_, [0.28 * k, -0.15 * k]);
    legs(v, s([0.05, 0.08, 0.02]), s([0.016, 0.07, 0.016]), patte, 1);
    feet(v, s([0.05, 0.01, 0.04]), s([0.03, 0.01, 0.04]), patte, 1, 0.15 * k);
}

fn lagopede(v: &mut Vec<Raw>) {
    oiseau(v, 1.0, WHITE, [244, 244, 246], [40, 36, 36], [40, 36, 40], [236, 236, 236]);
    // Le sourcil rouge du male.
    pair(v, [0.05, 0.47, 0.17], [0.022, 0.01, 0.025], [214, 52, 48]);
}

fn cerf(v: &mut Vec<Raw>) {
    cervide(v, 0.85, [0.26, 0.28, 0.54], [142, 88, 54], [194, 154, 112], [72, 46, 34]);
    // La criniere du cou, le miroir pale, la grande ramure.
    b(v, [0.0, 1.36, 0.56], [0.16, 0.18, 0.14], [104, 66, 44]);
    b(v, [0.0, 1.1, -0.555], [0.16, 0.15, 0.02], [222, 198, 152]);
    let bois = [214, 192, 156];
    pair_r(v, [0.18, 1.95, 0.62], [0.03, 0.24, 0.03], bois, [-34.0, 0.0, -20.0]);
    pair_r(v, [0.3, 2.24, 0.4], [0.026, 0.2, 0.026], bois, [-60.0, 0.0, -14.0]);
    for (y, z) in [(1.86, 0.78), (2.04, 0.66), (2.24, 0.5), (2.34, 0.3)] {
        pair_r(v, [0.15 + (y - 1.8) * 0.36, y, z], [0.018, 0.1, 0.018], bois, [32.0, 0.0, -10.0]);
    }
}

fn chevreuil(v: &mut Vec<Raw>) {
    cervide(v, 0.62, [0.17, 0.19, 0.36], [170, 106, 64], [236, 222, 200], [70, 50, 40]);
    let bois = [206, 186, 150];
    pair_r(v, [0.06, 1.37, 0.56], [0.016, 0.1, 0.016], bois, [-10.0, 0.0, -8.0]);
    pair_r(v, [0.07, 1.42, 0.62], [0.012, 0.05, 0.012], bois, [40.0, 0.0, -8.0]);
    pair_r(v, [0.07, 1.44, 0.5], [0.012, 0.04, 0.012], bois, [-50.0, 0.0, -8.0]);
    b(v, [0.0, 0.95, -0.37], [0.12, 0.12, 0.02], WHITE);
}

fn lynx(v: &mut Vec<Raw>) {
    let (robe, creme, tache) = ([186, 142, 98], [236, 222, 196], [104, 74, 54]);
    b(v, [0.0, 0.62, -0.04], [0.18, 0.17, 0.38], robe);
    b(v, [0.0, 0.44, -0.02], [0.14, 0.02, 0.32], creme);
    for (y, z) in [(0.7, 0.18), (0.6, 0.02), (0.72, -0.14), (0.58, -0.26), (0.68, -0.34)] {
        pair(v, [0.182, y, z], [0.004, 0.03, 0.035], tache);
    }
    r(v, [0.0, 0.74, 0.4], [0.13, 0.15, 0.12], robe, [-18.0, 0.0, 0.0]);
    b(v, [0.0, 0.86, 0.54], [0.14, 0.13, 0.12], robe);
    // Les favoris, les pinceaux noirs des oreilles.
    pair(v, [0.15, 0.8, 0.54], [0.04, 0.07, 0.06], creme);
    b(v, [0.0, 0.81, 0.68], [0.07, 0.06, 0.04], creme);
    b(v, [0.0, 0.84, 0.722], [0.026, 0.018, 0.004], [170, 100, 96]);
    eyes(v, 0.07, 0.9, 0.663, 0.026, [176, 168, 70]);
    pair(v, [0.09, 1.02, 0.5], [0.04, 0.05, 0.02], robe);
    pair(v, [0.09, 1.1, 0.5], [0.012, 0.04, 0.012], BLACK);
    queue(v, [0.0, 0.7, -0.48], [0.045, 0.045, 0.07], robe, [0.7, -0.42]);
    queue(v, [0.0, 0.7, -0.57], [0.047, 0.047, 0.03], BLACK, [0.7, -0.42]);
    pattes(v, 0.12, [0.3, -0.36], 0.46, 0.06, robe, creme);
}

fn ecureuil(v: &mut Vec<Raw>) {
    let (roux, creme) = ([192, 90, 40], [244, 226, 196]);
    b(v, [0.0, 0.14, -0.02], [0.06, 0.07, 0.1], roux);
    b(v, [0.0, 0.12, 0.04], [0.045, 0.05, 0.06], creme);
    b(v, [0.0, 0.23, 0.1], [0.055, 0.055, 0.06], roux);
    b(v, [0.0, 0.22, 0.165], [0.02, 0.015, 0.008], [60, 36, 28]);
    eyes(v, 0.04, 0.25, 0.155, 0.014, [20, 16, 16]);
    pair(v, [0.035, 0.3, 0.08], [0.012, 0.03, 0.01], roux);
    pair(v, [0.035, 0.34, 0.08], [0.008, 0.016, 0.008], [150, 60, 30]);
    // La queue en panache, relevee dans le dos.
    queue(v, [0.0, 0.2, -0.15], [0.045, 0.08, 0.045], roux, [0.12, -0.1]);
    queue(v, [0.0, 0.33, -0.19], [0.06, 0.07, 0.055], roux, [0.12, -0.1]);
    queue(v, [0.0, 0.42, -0.13], [0.055, 0.04, 0.05], [210, 110, 50], [0.12, -0.1]);
    pattes(v, 0.045, [0.06, -0.08], 0.07, 0.018, roux, roux);
}

fn blaireau(v: &mut Vec<Raw>) {
    let (gris, sombre) = ([142, 138, 132], [34, 32, 34]);
    b(v, [0.0, 0.26, -0.04], [0.2, 0.15, 0.3], gris);
    b(v, [0.0, 0.11, -0.02], [0.17, 0.02, 0.26], sombre);
    // La tete blanche aux deux bandes noires.
    b(v, [0.0, 0.28, 0.33], [0.12, 0.1, 0.1], WHITE);
    b(v, [0.0, 0.24, 0.48], [0.06, 0.05, 0.06], WHITE);
    pair(v, [0.06, 0.29, 0.36], [0.03, 0.104, 0.104], sombre);
    b(v, [0.0, 0.25, 0.542], [0.03, 0.02, 0.004], BLACK);
    eyes(v, 0.07, 0.3, 0.432, 0.016, [20, 16, 16]);
    pair(v, [0.1, 0.38, 0.28], [0.03, 0.02, 0.012], WHITE);
    queue(v, [0.0, 0.3, -0.37], [0.05, 0.04, 0.06], gris, [0.3, -0.32]);
    pattes(v, 0.13, [0.18, -0.22], 0.14, 0.05, sombre, sombre);
}

fn tetras(v: &mut Vec<Raw>) {
    let (noir, vert, blanc) = ([44, 44, 52], [42, 92, 72], [236, 232, 224]);
    b(v, [0.0, 0.45, -0.02], [0.17, 0.17, 0.26], noir);
    b(v, [0.0, 0.48, 0.22], [0.13, 0.14, 0.06], vert);
    pair(v, [0.172, 0.46, -0.04], [0.006, 0.12, 0.2], [96, 74, 54]);
    r(v, [0.0, 0.68, 0.28], [0.06, 0.12, 0.06], noir, [10.0, 0.0, 0.0]);
    b(v, [0.0, 0.82, 0.32], [0.07, 0.07, 0.08], noir);
    b(v, [0.0, 0.74, 0.36], [0.04, 0.04, 0.03], noir);
    b(v, [0.0, 0.8, 0.42], [0.03, 0.03, 0.04], [226, 214, 184]);
    pair(v, [0.068, 0.85, 0.34], [0.006, 0.018, 0.04], [214, 48, 44]);
    eyes(v, 0.07, 0.84, 0.39, 0.015, [40, 30, 26]);
    // La queue en eventail, tachee de blanc.
    r(v, [0.0, 0.72, -0.32], [0.18, 0.18, 0.025], noir, [-24.0, 0.0, 0.0]);
    for x in [-0.12, 0.0, 0.12] {
        r(v, [x, 0.84, -0.37], [0.025, 0.02, 0.006], blanc, [-24.0, 0.0, 0.0]);
    }
    legs(v, [0.07, 0.15, 0.0], [0.025, 0.14, 0.025], [92, 88, 80], 1);
    feet(v, [0.07, 0.015, 0.03], [0.045, 0.015, 0.06], [92, 88, 80], 1, 0.28);
}

fn cassenoix(v: &mut Vec<Raw>) {
    let (brun, sombre) = ([96, 66, 48], [56, 44, 38]);
    oiseau(v, 1.0, brun, sombre, BLACK, BLACK, [60, 54, 50]);
    // Les gouttes blanches, le bec long, le bout blanc de la queue.
    for (y, z) in [(0.3, 0.1), (0.22, 0.04), (0.28, -0.04), (0.2, -0.1), (0.36, 0.14)] {
        pair(v, [0.124, y, z], [0.004, 0.012, 0.012], WHITE);
    }
    b(v, [0.0, 0.405, 0.3], [0.016, 0.016, 0.04], BLACK);
    queue(v, [0.0, 0.28, -0.31], [0.081, 0.021, 0.015], WHITE, [0.28, -0.15]);
}

fn salamandre(v: &mut Vec<Raw>) {
    let (noir, jaune) = ([30, 28, 32], [246, 200, 40]);
    b(v, [0.0, 0.05, 0.0], [0.05, 0.035, 0.12], noir);
    b(v, [0.0, 0.055, 0.15], [0.05, 0.03, 0.045], noir);
    for (x, z) in [(0.03, 0.15), (-0.03, 0.14), (0.025, 0.06), (-0.02, -0.02), (0.02, -0.08)] {
        b(v, [x, 0.087, z], [0.014, 0.004, 0.018], jaune);
    }
    eyes(v, 0.035, 0.075, 0.17, 0.012, [24, 20, 20]);
    queue(v, [0.0, 0.045, -0.18], [0.03, 0.025, 0.07], noir, [0.05, -0.12]);
    queue(v, [0.0, 0.04, -0.28], [0.02, 0.02, 0.05], noir, [0.05, -0.12]);
    queue(v, [0.012, 0.067, -0.2], [0.012, 0.004, 0.014], jaune, [0.05, -0.12]);
    for (z, phase) in [(0.09, 1), (-0.08, -1)] {
        legs(v, [0.065, 0.025, z], [0.02, 0.02, 0.016], noir, phase);
    }
}

fn vipere(v: &mut Vec<Raw>) {
    let (gris, sombre, clair) = ([150, 128, 104], [62, 48, 40], [208, 186, 150]);
    // Lovee, la tete levee ; le zigzag sombre du dos.
    for (y, t, e) in [(0.04, 0.18, 0.04), (0.11, 0.12, 0.038)] {
        for (cx, cz, hx, hz) in [(0.0, t, t + e, e), (0.0, -t, t + e, e), (t, 0.0, e, t - e), (-t, 0.0, e, t - e)] {
            b(v, [cx, y, cz], [hx, 0.04, hz], gris);
            b(v, [cx, y + 0.042, cz], [if hx > hz { hx * 0.6 } else { hx * 0.5 }, 0.004, if hz > hx { hz * 0.6 } else { hz * 0.5 }], sombre);
        }
    }
    r(v, [0.0, 0.21, 0.02], [0.035, 0.08, 0.035], gris, [26.0, 0.0, 0.0]);
    b(v, [0.0, 0.3, 0.12], [0.06, 0.032, 0.075], gris);
    b(v, [0.0, 0.272, 0.13], [0.05, 0.01, 0.065], clair);
    b(v, [0.0, 0.334, 0.1], [0.03, 0.004, 0.04], sombre);
    b(v, [0.0, 0.29, 0.22], [0.005, 0.004, 0.035], [196, 70, 72]);
    eyes(v, 0.036, 0.312, 0.19, 0.014, [196, 96, 48]);
    queue(v, [0.0, 0.16, -0.18], [0.02, 0.02, 0.05], gris, [0.1, -0.16]);
}

fn apollon(v: &mut Vec<Raw>) {
    let (blanc, noir, rouge) = ([242, 238, 228], [38, 34, 36], [214, 46, 50]);
    b(v, [0.0, 0.1, 0.0], [0.013, 0.015, 0.07], noir);
    b(v, [0.0, 0.105, 0.08], [0.015, 0.015, 0.015], noir);
    pair_r(v, [0.016, 0.135, 0.1], [0.003, 0.026, 0.003], noir, [36.0, 0.0, -18.0]);
    // Les ailes blanches, leurs taches noires, les ocelles rouges cernees de noir.
    aile(v, [0.09, 0.108, 0.045], [0.08, 0.003, 0.055], blanc, [0.0, 20.0, 0.0], [0.01, 0.108]);
    aile(v, [0.07, 0.108, -0.045], [0.06, 0.003, 0.05], blanc, [0.0, -14.0, 0.0], [0.01, 0.108]);
    aile(v, [0.1, 0.111, 0.06], [0.012, 0.002, 0.012], noir, [0.0, 20.0, 0.0], [0.01, 0.108]);
    aile(v, [0.14, 0.111, 0.03], [0.01, 0.002, 0.01], noir, [0.0, 20.0, 0.0], [0.01, 0.108]);
    aile(v, [0.08, 0.111, -0.05], [0.016, 0.002, 0.016], noir, [0.0, -14.0, 0.0], [0.01, 0.108]);
    aile(v, [0.08, 0.112, -0.05], [0.01, 0.002, 0.01], rouge, [0.0, -14.0, 0.0], [0.01, 0.108]);
}

fn sanglier(v: &mut Vec<Raw>) {
    let (soies, sombre, groin) = ([76, 60, 50], [46, 38, 34], [150, 112, 104]);
    b(v, [0.0, 0.58, -0.04], [0.24, 0.26, 0.42], soies);
    b(v, [0.0, 0.86, 0.1], [0.06, 0.04, 0.3], sombre);
    b(v, [0.0, 0.56, 0.52], [0.17, 0.19, 0.14], soies);
    b(v, [0.0, 0.47, 0.76], [0.1, 0.09, 0.12], [92, 74, 64]);
    b(v, [0.0, 0.46, 0.885], [0.08, 0.07, 0.006], groin);
    pair(v, [0.035, 0.47, 0.892], [0.014, 0.02, 0.004], sombre);
    // Les defenses.
    pair_r(v, [0.09, 0.44, 0.82], [0.012, 0.045, 0.012], WHITE, [0.0, 0.0, -24.0]);
    eyes(v, 0.12, 0.64, 0.623, 0.02, [40, 26, 20]);
    pair_r(v, [0.13, 0.76, 0.46], [0.05, 0.07, 0.02], sombre, [0.0, 0.0, 20.0]);
    queue(v, [0.0, 0.72, -0.48], [0.015, 0.1, 0.015], sombre, [0.8, -0.46]);
    pattes(v, 0.15, [0.28, -0.3], 0.32, 0.06, sombre, [30, 26, 24]);
}

fn cygne(v: &mut Vec<Raw>) {
    b(v, [0.0, 0.26, -0.02], [0.2, 0.15, 0.32], WHITE);
    pair_r(v, [0.17, 0.32, -0.08], [0.05, 0.08, 0.26], [236, 236, 236], [-10.0, 0.0, 0.0]);
    // Le long cou en S, le bec orange au tubercule noir.
    r(v, [0.0, 0.48, 0.24], [0.05, 0.16, 0.05], WHITE, [-14.0, 0.0, 0.0]);
    r(v, [0.0, 0.66, 0.26], [0.045, 0.08, 0.045], WHITE, [16.0, 0.0, 0.0]);
    b(v, [0.0, 0.76, 0.32], [0.055, 0.05, 0.075], WHITE);
    b(v, [0.0, 0.73, 0.44], [0.032, 0.026, 0.06], [236, 120, 40]);
    b(v, [0.0, 0.765, 0.39], [0.026, 0.035, 0.02], BLACK);
    eyes(v, 0.05, 0.775, 0.36, 0.014, [30, 26, 26]);
    queue(v, [0.0, 0.34, -0.38], [0.1, 0.04, 0.08], WHITE, [0.3, -0.3]);
    legs(v, [0.08, 0.08, 0.0], [0.03, 0.08, 0.03], BLACK, 1);
}

fn grebe(v: &mut Vec<Raw>) {
    let (dos, ventre, roux) = ([92, 82, 74], [242, 238, 232], [178, 88, 40]);
    b(v, [0.0, 0.16, 0.0], [0.12, 0.09, 0.2], dos);
    b(v, [0.0, 0.11, 0.04], [0.1, 0.05, 0.16], ventre);
    r(v, [0.0, 0.3, 0.16], [0.04, 0.1, 0.04], ventre, [-8.0, 0.0, 0.0]);
    b(v, [0.0, 0.41, 0.2], [0.045, 0.045, 0.06], [58, 48, 44]);
    // La collerette rousse et noire, la huppe.
    pair(v, [0.05, 0.38, 0.2], [0.02, 0.05, 0.04], roux);
    pair(v, [0.068, 0.37, 0.2], [0.004, 0.04, 0.03], BLACK);
    pair_r(v, [0.025, 0.47, 0.18], [0.012, 0.03, 0.03], BLACK, [-20.0, 0.0, 12.0]);
    b(v, [0.0, 0.4, 0.3], [0.012, 0.012, 0.05], [196, 120, 120]);
    eyes(v, 0.04, 0.42, 0.25, 0.012, [196, 40, 40]);
    legs(v, [0.06, 0.04, -0.12], [0.02, 0.04, 0.02], [70, 76, 60], 1);
}

fn ecrevisse(v: &mut Vec<Raw>) {
    let (carapace, sombre, bord) = ([112, 84, 58], [76, 58, 42], [168, 112, 74]);
    b(v, [0.0, 0.07, 0.02], [0.045, 0.035, 0.08], carapace);
    for k in 0..4 {
        queue(v, [0.0, 0.06 - 0.003 * k as f32, -0.09 - 0.035 * k as f32], [0.04 - 0.004 * k as f32, 0.026, 0.015], if k % 2 == 0 { carapace } else { sombre }, [0.06, -0.06]);
    }
    queue(v, [0.0, 0.04, -0.24], [0.055, 0.008, 0.028], bord, [0.06, -0.06]);
    pair_r(v, [0.065, 0.06, 0.12], [0.013, 0.013, 0.045], carapace, [0.0, 26.0, 0.0]);
    pair(v, [0.09, 0.06, 0.22], [0.03, 0.02, 0.055], carapace);
    pair(v, [0.09, 0.06, 0.29], [0.012, 0.014, 0.016], bord);
    pair_r(v, [0.022, 0.11, 0.17], [0.003, 0.003, 0.09], bord, [-24.0, 12.0, 0.0]);
    pair(v, [0.02, 0.1, 0.1], [0.008, 0.009, 0.008], BLACK);
    for (z, phase) in [(0.05, 1), (0.01, -1), (-0.03, 1)] {
        legs(v, [0.06, 0.028, z], [0.022, 0.025, 0.007], bord, phase);
    }
}

fn cigogne(v: &mut Vec<Raw>) {
    let rouge = [214, 62, 46];
    b(v, [0.0, 0.56, 0.0], [0.13, 0.12, 0.24], WHITE);
    // Les ailes blanches au bout noir ; le cou, la tete, le long bec rouge, les longues pattes rouges.
    let ep = [0.1, 0.6];
    aile(v, [0.34, 0.6, -0.02], [0.22, 0.015, 0.15], WHITE, [0.0, 0.0, 4.0], ep);
    aile(v, [0.74, 0.62, -0.05], [0.2, 0.012, 0.13], BLACK, [0.0, -6.0, 4.0], ep);
    r(v, [0.0, 0.72, 0.26], [0.045, 0.12, 0.045], WHITE, [26.0, 0.0, 0.0]);
    b(v, [0.0, 0.84, 0.36], [0.05, 0.05, 0.065], WHITE);
    b(v, [0.0, 0.82, 0.53], [0.016, 0.018, 0.12], rouge);
    eyes(v, 0.035, 0.86, 0.41, 0.012, [30, 26, 26]);
    queue(v, [0.0, 0.56, -0.3], [0.09, 0.02, 0.07], WHITE, [0.56, -0.24]);
    legs(v, [0.05, 0.24, 0.02], [0.015, 0.22, 0.015], rouge, 1);
}

/// Un chien : sa taille, sa robe, sa tete, ses oreilles, son poitrail, ses pattes.
fn chien(v: &mut Vec<Raw>, k: f32, robe: Col, tete: Col, oreille: Col, poitrail: Col, patte: Col) {
    let s = |p: [f32; 3]| p.map(|a| a * k);
    b(v, s([0.0, 0.6, -0.04]), s([0.2, 0.2, 0.42]), robe);
    b(v, s([0.0, 0.52, 0.36]), s([0.14, 0.18, 0.07]), poitrail);
    r(v, s([0.0, 0.74, 0.42]), s([0.14, 0.15, 0.12]), robe, [-20.0, 0.0, 0.0]);
    b(v, s([0.0, 0.88, 0.56]), s([0.16, 0.15, 0.15]), tete);
    b(v, s([0.0, 0.8, 0.76]), s([0.09, 0.075, 0.08]), poitrail);
    b(v, s([0.0, 0.84, 0.842]), s([0.04, 0.026, 0.006]), BLACK);
    eyes(v, 0.08 * k, 0.94 * k, 0.712 * k, 0.025 * k, [70, 44, 28]);
    // Les oreilles tombantes.
    pair(v, s([0.165, 0.86, 0.54]), s([0.025, 0.1, 0.07]), oreille);
    queue(v, s([0.0, 0.6, -0.5]), s([0.05, 0.05, 0.16]), robe, [0.66 * k, -0.44 * k]);
    queue(v, s([0.0, 0.52, -0.66]), s([0.05, 0.05, 0.06]), poitrail, [0.66 * k, -0.44 * k]);
    for (z, phase) in [(0.3, 1), (-0.34, -1)] {
        legs(v, s([0.12, 0.26, z]), s([0.06, 0.22, 0.065]), patte, phase);
        feet(v, s([0.12, 0.03, z + 0.02]), s([0.065, 0.03, 0.08]), poitrail, phase, 0.5 * k);
    }
}

/// Le saint-bernard : blanc et rouge, le masque sombre. Sans tonnelet.
pub fn saint_bernard(v: &mut Vec<Raw>) {
    let (blanc, rouge, sombre) = ([244, 240, 232], [170, 84, 40], [96, 50, 30]);
    chien(v, 1.12, blanc, blanc, rouge, blanc, blanc);
    // La selle rouge du dos et des flancs, les tempes et le masque.
    b(v, [0.0, 0.902, -0.06], [0.2, 0.03, 0.36], rouge);
    pair(v, [0.226, 0.7, -0.1], [0.004, 0.13, 0.28], rouge);
    pair(v, [0.13, 1.06, 0.6], [0.05, 0.08, 0.12], rouge);
    pair(v, [0.08, 1.05, 0.799], [0.04, 0.03, 0.004], sombre);
    // Les babines.
    pair(v, [0.07, 0.84, 0.86], [0.03, 0.05, 0.03], blanc);
}

/// Le bouvier bernois : noir, feu et blanc.
pub fn bouvier(v: &mut Vec<Raw>) {
    let (noir, feu, blanc) = ([32, 30, 32], [176, 94, 44], [244, 242, 236]);
    chien(v, 1.0, noir, noir, noir, blanc, feu);
    // La liste blanche du front, les joues et les sourcils feu.
    b(v, [0.0, 0.96, 0.712], [0.03, 0.08, 0.004], blanc);
    pair(v, [0.1, 0.82, 0.7], [0.04, 0.04, 0.05], feu);
    pair(v, [0.07, 0.99, 0.712], [0.022, 0.014, 0.004], feu);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bete sauvage de Suisse a son modele et ses couleurs d'ema ; celles qui volent battent des ailes.
    #[test]
    fn chaque_bete_sauvage_a_son_modele() {
        for k in 0..SAUVAGES.len() as Espece {
            let e = FAUNE + k;
            let mut v = Vec::new();
            assert!(brut(e, &mut v) && v.len() >= 5, "{}", shared::mobs::label(e));
            assert!(crate::betes_pays::peint(e).is_some() && crate::betes_pays::couleurs(e).is_some());
            assert_eq!(battement(e).0 > 0.0, volante(e), "{}", shared::mobs::label(e));
        }
        for e in [shared::suisse::betes::SAINT_BERNARD, shared::suisse::betes::BOUVIER] {
            let mut v = Vec::new();
            assert!(crate::betes_suisse::brut(e, &mut v) && v.len() > 10);
        }
    }
}
