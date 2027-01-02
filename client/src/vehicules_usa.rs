//! Les vehicules d'Amerique : le canoe d'ecorce, le chariot bache, le bateau a aubes, la locomotive et sa voiture ;
//! et ceux des deux rives : le canoe laque, la montgolfiere, la locomotive du Pacifique et son wagon-salon.
//! Decrits comme les creatures (`models::Raw`) ; une piece dont `leg` vaut 2 a 5 est une roue, qui tourne autour de
//! son `pivot` a la vitesse du vehicule.
use crate::models::{b, pair, pair_r, r, Col, Raw};
use glam::Vec3;
use shared::mobs::{Espece, CANOE, CANOE_LAQUE, CHARIOT, LOCOMOTIVE, LOCO_PACIFIQUE, LUGE, MONTGOLFIERE, VAPEUR, VOITURE, WAGON_SALON};

/// Le rayon de chaque sorte de roue : celle du chariot, celle des aubes, celle du train, celle des
/// wagons.
pub fn rayon(leg: i8) -> Option<f32> {
    match leg {
        2 => Some(0.62),
        3 => Some(1.45),
        4 => Some(0.42),
        5 => Some(0.2),
        6 => Some(0.52),
        _ => None,
    }
}

pub fn brut(e: Espece) -> Option<Vec<Raw>> {
    let mut v = Vec::new();
    match e {
        CANOE => canoe(&mut v, [[214, 172, 118], [62, 46, 40], [176, 116, 70], [236, 208, 160]]),
        // La laque noire au-dehors, rouge au bord, l'or des coutures.
        CANOE_LAQUE => {
            canoe(&mut v, [[150, 34, 32], [232, 192, 96], [34, 28, 36], [196, 60, 48]]);
            laques(&mut v);
        }
        LUGE => luge(&mut v),
        MONTGOLFIERE => montgolfiere(&mut v),
        WAGON_SALON => wagon_salon(&mut v),
        LOCO_PACIFIQUE => loco_pacifique(&mut v),
        CHARIOT => chariot(&mut v),
        VAPEUR => vapeur(&mut v),
        LOCOMOTIVE => locomotive(&mut v),
        VOITURE => voiture(&mut v),
        _ if shared::mobs::rame(e).is_some() => rame(&mut v, shared::mobs::rame(e)?),
        _ if shared::mobs::a_bras(e) => return crate::vehicules_bras::brut(e),
        _ => return crate::vehicules_suisse::brut(e),
    }
    Some(v)
}

/// Une roue : sa jante en huit pans, ses rayons, son moyeu. `x` : sa place de cote (et `-x`, l'autre).
pub(crate) fn roue(v: &mut Vec<Raw>, [x, y, z]: [f32; 3], rr: f32, ep: f32, leg: i8, jante: Col, rayons: Col) {
    for x in [x, -x] {
        let pivot = Vec3::new(x, y, z);
        let mut piece = |c: [f32; 3], h: [f32; 3], color: Col, a: f32| v.push(Raw { c: pivot + Vec3::from(c), h: Vec3::from(h), color, rot: Vec3::new(a, 0.0, 0.0), pivot, leg });
        for k in 0..8 {
            piece([0.0, rr - 0.05, 0.0], [ep, 0.05, rr * 0.42], jante, k as f32 * 45.0);
        }
        for k in 0..4 {
            piece([0.0, 0.0, 0.0], [ep * 0.7, rr - 0.06, 0.035], rayons, k as f32 * 45.0 + 22.5);
        }
        piece([0.0, 0.0, 0.0], [ep * 1.5, rr * 0.2, rr * 0.2], jante, 0.0);
    }
}

/// Un canoe : l'ecorce de bouleau, l'envers brun dehors, les coutures noires de resine, les membrures de cedre.
fn canoe(v: &mut Vec<Raw>, [ecorce, couture, cedre, clair]: [Col; 4]) {
    b(v, [0.0, 0.05, 0.0], [0.34, 0.04, 0.95], ecorce);
    pair_r(v, [0.42, 0.28, 0.0], [0.035, 0.24, 0.86], ecorce, [0.0, 0.0, -10.0]);
    for s in [1.0, -1.0] {
        pair_r(v, [0.24, 0.3, 1.13 * s], [0.035, 0.25, 0.36], ecorce, [0.0, -42.0 * s, 0.0]);
        b(v, [0.0, 0.07, 1.06 * s], [0.18, 0.04, 0.22], ecorce);
        // La proue et la poupe se relevent de meme.
        r(v, [0.0, 0.5, 1.36 * s], [0.035, 0.3, 0.06], cedre, [-14.0 * s, 0.0, 0.0]);
    }
    pair_r(v, [0.455, 0.53, 0.0], [0.035, 0.025, 0.88], cedre, [0.0, 0.0, -10.0]);
    for z in [-0.6, -0.2, 0.2, 0.6] {
        pair_r(v, [0.458, 0.27, z], [0.006, 0.22, 0.018], couture, [0.0, 0.0, -10.0]);
    }
    for z in [-0.75, 0.0, 0.75] {
        b(v, [0.0, 0.48, z], [0.4, 0.02, 0.045], cedre);
    }
    b(v, [0.0, 0.1, 0.0], [0.33, 0.012, 0.9], clair);
    // La pagaie, posee en travers.
    r(v, [0.1, 0.55, -0.1], [0.022, 0.022, 0.6], clair, [0.0, 24.0, 0.0]);
    r(v, [0.36, 0.55, 0.47], [0.075, 0.016, 0.16], clair, [0.0, 24.0, 0.0]);
}

/// La luge de la Suisse (M9) : un plateau de lattes de frene sur deux patins cercles de fer, releves devant.
fn luge(v: &mut Vec<Raw>) {
    let (frene, sombre, fer) = ([206, 170, 118], [150, 112, 70], [84, 86, 92]);
    for x in [-0.32, -0.16, 0.0, 0.16, 0.32] {
        b(v, [x, 0.36, -0.1], [0.065, 0.03, 0.52], frene);
    }
    for s in [1.0, -1.0] {
        // Les montants et les patins, releves a l'avant.
        for z in [-0.42, 0.2] {
            b(v, [0.38 * s, 0.22, z], [0.04, 0.12, 0.04], sombre);
        }
        b(v, [0.38 * s, 0.07, -0.1], [0.05, 0.035, 0.54], sombre);
        b(v, [0.38 * s, 0.04, -0.1], [0.055, 0.012, 0.54], fer);
        r(v, [0.38 * s, 0.22, 0.52], [0.05, 0.035, 0.2], sombre, [-50.0, 0.0, 0.0]);
    }
    // La traverse de l'avant, ou l'on pose les pieds, et la corde pour tirer, qui pend.
    b(v, [0.0, 0.32, 0.5], [0.42, 0.03, 0.05], sombre);
    r(v, [0.0, 0.22, 0.58], [0.015, 0.1, 0.015], [222, 210, 180], [-12.0, 0.0, 0.0]);
}

fn chariot(v: &mut Vec<Raw>) {
    let (bleu, rouge, bois, toile, ombre, fer) = ([78, 112, 148], [184, 62, 46], [150, 104, 62], [242, 234, 214], [214, 202, 178], [74, 72, 78]);
    // La caisse bleue, relevee aux deux bouts, comme un bateau.
    b(v, [0.0, 0.86, 0.0], [0.7, 0.06, 1.35], bois);
    pair(v, [0.7, 1.1, 0.0], [0.05, 0.24, 1.38], bleu);
    for s in [1.0, -1.0] {
        r(v, [0.0, 1.14, 1.4 * s], [0.74, 0.28, 0.05], bleu, [12.0 * s, 0.0, 0.0]);
    }
    pair(v, [0.755, 1.3, 0.0], [0.015, 0.035, 1.38], rouge);
    // Les arceaux et la bache : cinq pans.
    for (z, dz) in [(0.0, 0.0), (0.95, 0.12), (-0.95, 0.12)] {
        let long = if z == 0.0 { 0.52 } else { 0.46 };
        pair(v, [0.74, 1.62, z], [0.035, 0.32, long], toile);
        pair_r(v, [0.58, 2.08, z], [0.035, 0.27, long], toile, [0.0, 0.0, 40.0]);
        b(v, [0.0, 2.27 + dz, z], [0.44, 0.035, long], toile);
    }
    for z in [-0.48, 0.48] {
        b(v, [0.0, 2.33, z], [0.45, 0.03, 0.03], ombre);
        pair(v, [0.78, 1.62, z], [0.012, 0.32, 0.03], ombre);
    }
    b(v, [0.0, 1.72, -1.38], [0.7, 0.42, 0.02], ombre);
    // Le banc, les essieux, les roues rouges, le timon.
    b(v, [0.0, 1.28, 1.12], [0.66, 0.035, 0.2], bois);
    b(v, [0.0, 1.46, 0.94], [0.66, 0.12, 0.025], bois);
    for z in [-0.95, 0.95] {
        b(v, [0.0, 0.62, z], [0.8, 0.06, 0.06], fer);
        b(v, [0.0, 0.73, z], [0.6, 0.06, 0.1], bois);
        roue(v, [0.9, 0.62, z], 0.62, 0.045, 2, rouge, [206, 96, 66]);
    }
    b(v, [0.0, 0.72, 2.4], [0.045, 0.045, 1.2], bois);
    b(v, [0.0, 0.78, 2.1], [0.72, 0.03, 0.045], bois);
    // Le tonneau d'eau, la lanterne.
    b(v, [0.0, 1.02, -1.66], [0.22, 0.26, 0.2], [134, 88, 52]);
    b(v, [0.0, 1.14, -1.66], [0.23, 0.025, 0.21], fer);
    b(v, [0.62, 1.9, 1.46], [0.07, 0.09, 0.07], [252, 214, 120]);
}

fn vapeur(v: &mut Vec<Raw>) {
    let (blanc, creme, rouge, noir, pont, or, verre) = ([244, 240, 230], [222, 212, 190], [186, 46, 42], [44, 42, 50], [170, 124, 78], [224, 178, 84], [116, 158, 186]);
    // La coque basse et large ; l'etrave arrondie.
    b(v, [0.0, 0.2, -0.6], [2.45, 0.5, 5.4], blanc);
    b(v, [0.0, 0.2, 5.1], [1.95, 0.5, 0.35], blanc);
    b(v, [0.0, 0.2, 5.7], [1.2, 0.5, 0.35], blanc);
    b(v, [0.0, 0.62, -0.6], [2.52, 0.08, 5.45], rouge);
    b(v, [0.0, 0.62, 5.3], [1.8, 0.08, 0.6], rouge);
    b(v, [0.0, 0.73, -0.1], [2.4, 0.04, 5.6], pont);
    // Le pont du bas : les salons, les fenetres, les colonnes.
    b(v, [0.0, 1.75, -0.9], [1.65, 1.0, 3.6], blanc);
    for k in 0..6 {
        pair(v, [1.665, 1.85, -3.9 + k as f32 * 1.2], [0.012, 0.42, 0.3], verre);
        pair(v, [1.67, 1.36, -3.9 + k as f32 * 1.2], [0.015, 0.035, 0.36], or);
    }
    b(v, [0.0, 1.5, 2.72], [0.42, 0.75, 0.02], rouge);
    pair(v, [1.05, 1.85, 2.72], [0.3, 0.4, 0.015], verre);
    for k in 0..7 {
        pair(v, [2.28, 1.75, -4.6 + k as f32 * 1.4], [0.05, 1.0, 0.05], creme);
    }
    pair(v, [2.3, 1.2, -0.4], [0.02, 0.03, 4.3], creme);
    // Le pont du haut, sa frise et son garde-corps, les bancs.
    b(v, [0.0, 2.8, -0.4], [2.5, 0.07, 4.6], pont);
    pair(v, [2.5, 2.7, -0.4], [0.025, 0.14, 4.6], blanc);
    b(v, [0.0, 2.7, 4.2], [2.5, 0.14, 0.025], blanc);
    pair(v, [2.42, 3.45, -0.4], [0.03, 0.035, 4.55], rouge);
    b(v, [0.0, 3.45, 4.12], [2.42, 0.035, 0.03], rouge);
    for k in 0..7 {
        pair(v, [2.42, 3.15, -4.8 + k as f32 * 1.48], [0.025, 0.3, 0.025], blanc);
    }
    for k in 0..4 {
        let z = -0.6 - k as f32 * 1.15;
        pair(v, [1.3, 3.2, z], [0.62, 0.04, 0.22], pont);
        pair(v, [1.3, 3.5, z - 0.22], [0.62, 0.2, 0.025], pont);
        pair(v, [1.3, 3.0, z], [0.55, 0.16, 0.04], noir);
    }
    // La cabine du pilote.
    b(v, [0.0, 3.75, 1.5], [0.95, 0.9, 0.85], blanc);
    b(v, [0.0, 4.0, 2.36], [0.75, 0.38, 0.015], verre);
    pair(v, [0.96, 4.0, 1.5], [0.015, 0.38, 0.6], verre);
    b(v, [0.0, 4.7, 1.5], [1.15, 0.07, 1.05], rouge);
    b(v, [0.0, 4.86, 1.5], [0.28, 0.1, 0.28], or);
    // Les deux cheminees couronnees.
    pair(v, [1.15, 4.6, 3.05], [0.22, 1.8, 0.22], noir);
    pair(v, [1.15, 6.35, 3.05], [0.32, 0.14, 0.32], noir);
    pair(v, [1.15, 6.12, 3.05], [0.25, 0.06, 0.25], or);
    b(v, [0.0, 5.3, 3.05], [0.95, 0.04, 0.04], noir);
    // La roue a aubes, derriere.
    pair(v, [2.2, 1.1, -6.5], [0.1, 0.12, 1.1], blanc);
    let pivot = Vec3::new(0.0, 1.25, -7.2);
    for k in 0..8 {
        let a = k as f32 * 45.0;
        v.push(Raw { c: pivot + Vec3::new(0.0, 1.22, 0.0), h: Vec3::new(1.95, 0.22, 0.05), color: rouge, rot: Vec3::new(a, 0.0, 0.0), pivot, leg: 3 });
        for x in [-1.8, 0.0, 1.8] {
            v.push(Raw { c: pivot + Vec3::new(x, 0.6, 0.0), h: Vec3::new(0.05, 0.6, 0.05), color: [214, 92, 72], rot: Vec3::new(a, 0.0, 0.0), pivot, leg: 3 });
        }
    }
    b(v, [0.0, 1.25, -7.2], [2.1, 0.1, 0.1], noir);
}

fn locomotive(v: &mut Vec<Raw>) {
    let (noir, vert, rouge, laiton, cabine, verre) = ([46, 46, 56], [38, 78, 66], [182, 50, 42], [226, 180, 82], [128, 44, 38], [120, 160, 186]);
    // Le chassis, le chasse-pierres.
    b(v, [0.0, 0.55, 0.1], [0.6, 0.12, 2.9], noir);
    for k in 0..4 {
        b(v, [0.0, 0.2 + k as f32 * 0.12, 3.2 - k as f32 * 0.07], [0.66 - k as f32 * 0.1, 0.05, 0.1], rouge);
    }
    r(v, [0.0, 0.4, 3.12], [0.3, 0.3, 0.05], rouge, [-28.0, 0.0, 0.0]);
    // La chaudiere : un cylindre en trois boites, ses cercles de laiton.
    let (y, z) = (1.35, 0.95);
    b(v, [0.0, y, z], [0.38, 0.6, 1.85], vert);
    b(v, [0.0, y, z], [0.58, 0.38, 1.85], vert);
    b(v, [0.0, y, z], [0.5, 0.5, 1.85], vert);
    for dz in [-1.2, -0.2, 0.8, 1.7] {
        b(v, [0.0, y, z + dz], [0.39, 0.615, 0.035], laiton);
        b(v, [0.0, y, z + dz], [0.595, 0.39, 0.035], laiton);
        b(v, [0.0, y, z + dz], [0.512, 0.512, 0.035], laiton);
    }
    b(v, [0.0, y, 2.84], [0.42, 0.42, 0.06], noir);
    b(v, [0.0, y, 2.92], [0.08, 0.08, 0.04], laiton);
    // La cheminee en entonnoir, la lanterne, la cloche, le dome.
    b(v, [0.0, 2.2, 2.3], [0.16, 0.3, 0.16], noir);
    b(v, [0.0, 2.6, 2.3], [0.26, 0.14, 0.26], noir);
    b(v, [0.0, 2.82, 2.3], [0.36, 0.1, 0.36], noir);
    b(v, [0.0, 2.14, 2.82], [0.2, 0.2, 0.14], laiton);
    b(v, [0.0, 2.14, 2.97], [0.14, 0.14, 0.015], [255, 244, 190]);
    b(v, [0.0, 2.12, 1.4], [0.12, 0.14, 0.12], laiton);
    b(v, [0.0, 2.1, 0.4], [0.24, 0.2, 0.24], laiton);
    // La cabine ouverte a l'arriere.
    b(v, [0.0, 0.76, -1.95], [0.85, 0.06, 0.95], [140, 96, 58]);
    pair(v, [0.83, 1.2, -1.9], [0.035, 0.42, 0.85], cabine);
    for z in [-1.1, -2.7] {
        pair(v, [0.83, 2.05, z], [0.035, 0.45, 0.06], cabine);
    }
    b(v, [0.0, 1.25, -1.02], [0.83, 0.5, 0.035], cabine);
    pair(v, [0.62, 2.0, -1.02], [0.2, 0.3, 0.02], verre);
    pair(v, [0.87, 1.2, -1.9], [0.01, 0.16, 0.5], laiton);
    b(v, [0.0, 2.58, -1.9], [1.0, 0.06, 1.1], noir);
    b(v, [0.0, 1.36, -2.1], [0.7, 0.04, 0.25], [140, 96, 58]);
    // Les roues rouges, la bielle.
    for z in [-1.9, -0.7, 0.5, 1.7, 2.5] {
        roue(v, [0.66, 0.42, z], 0.42, 0.05, 4, rouge, [220, 120, 90]);
    }
    pair(v, [0.75, 0.45, -0.1], [0.02, 0.045, 1.9], [190, 190, 200]);
}

fn voiture(v: &mut Vec<Raw>) {
    let (jaune, vert, bois, creme, noir) = ([226, 182, 88], [50, 92, 74], [150, 104, 62], [238, 228, 204], [52, 50, 58]);
    b(v, [0.0, 0.68, 0.0], [0.86, 0.1, 2.7], noir);
    b(v, [0.0, 0.8, 0.0], [0.86, 0.04, 2.7], bois);
    // Les flancs a claire-voie, les montants, le toit a lanterneau.
    pair(v, [0.86, 1.12, 0.0], [0.03, 0.3, 2.35], jaune);
    pair(v, [0.895, 1.12, 0.0], [0.008, 0.05, 2.2], vert);
    pair(v, [0.87, 1.45, 0.0], [0.045, 0.035, 2.38], vert);
    for z in [-2.3, -0.77, 0.77, 2.3] {
        pair(v, [0.85, 1.95, z], [0.04, 0.5, 0.05], vert);
    }
    b(v, [0.0, 2.5, 0.0], [1.0, 0.06, 2.85], vert);
    b(v, [0.0, 2.65, 0.0], [0.45, 0.1, 2.4], creme);
    // Les six banquettes, deux par rang.
    for z in [1.5, 0.0, -1.5] {
        pair(v, [0.44, 1.36, z], [0.34, 0.05, 0.26], [170, 60, 50]);
        pair(v, [0.44, 1.7, z - 0.26], [0.34, 0.3, 0.035], [170, 60, 50]);
        pair(v, [0.44, 1.08, z], [0.3, 0.24, 0.05], noir);
    }
    // Les plates-formes des bouts, leur garde-corps, l'attelage.
    for s in [1.0, -1.0] {
        b(v, [0.0, 1.45, 2.62 * s], [0.8, 0.03, 0.03], noir);
        pair(v, [0.75, 1.12, 2.62 * s], [0.03, 0.32, 0.03], noir);
        b(v, [0.0, 0.62, 2.9 * s], [0.08, 0.06, 0.25], noir);
        for dz in [-0.45, 0.45] {
            roue(v, [0.66, 0.42, 1.75 * s + dz], 0.42, 0.05, 4, noir, [110, 106, 116]);
        }
    }
    b(v, [0.0, 2.3, 0.0], [0.08, 0.12, 0.08], [255, 226, 140]);
}

/// Une voiture ou une motrice des vraies lignes : la caisse et ses fenetres ouvertes, deux portes par cote, quatre rangs
/// de sieges ; la motrice a sa cabine et son nez a l'avant.
fn rame(v: &mut Vec<Raw>, (sorte, motrice): (usize, bool)) {
    // La caisse, sa bande, son filet, le toit, les sieges, le nez.
    let [caisse, bande, filet, toit, siege, nez]: [Col; 6] = [
        [[206, 212, 218], [58, 150, 86], [120, 200, 120], [150, 156, 164], [54, 92, 160], [226, 230, 234]],
        [[196, 202, 210], [34, 72, 140], [200, 48, 52], [120, 126, 136], [44, 62, 108], [214, 218, 224]],
        [[200, 38, 40], [244, 242, 236], [60, 56, 62], [104, 108, 118], [92, 70, 120], [200, 38, 40]],
        [[242, 244, 248], [28, 84, 172], [60, 140, 214], [214, 220, 228], [40, 82, 150], [242, 244, 248]],
    ][sorte];
    let (noir, sol, verre, feu) = ([44, 44, 52], [122, 116, 112], [44, 58, 74], [255, 246, 206]);
    let l = 4.25f32;
    // Le chassis, le plancher, les bogies.
    b(v, [0.0, 0.8, 0.0], [1.3, 0.14, l], noir);
    b(v, [0.0, 0.97, 0.0], [1.38, 0.04, l], sol);
    pair(v, [1.2, 0.55, 0.0], [0.12, 0.16, 1.2], [70, 72, 80]);
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.5, 2.9 * s], [0.8, 0.12, 1.0], noir);
        for dz in [-0.6, 0.6] {
            roue(v, [0.68, 0.42, 2.9 * s + dz], 0.42, 0.05, 4, noir, [120, 120, 130]);
        }
        b(v, [0.0, 0.7, (l + 0.12) * s], [0.1, 0.08, 0.16], noir);
    }
    // Les flancs : le bas, sa bande ; le haut sous le toit ; les montants entre les fenetres ; les portes.
    let avant = if motrice { 2.0 } else { l };
    let (mi, demi) = ((avant - l) / 2.0, (avant + l) / 2.0);
    pair(v, [1.4, 1.36, mi], [0.04, 0.38, demi], caisse);
    pair(v, [1.445, 1.5, mi], [0.008, 0.12, demi], bande);
    pair(v, [1.445, 1.3, mi], [0.008, 0.035, demi], filet);
    pair(v, [1.4, 2.98, mi], [0.04, 0.18, demi], caisse);
    pair(v, [1.445, 2.98, mi], [0.008, 0.05, demi], bande);
    let mut z = -l + 0.12;
    while z < avant {
        pair(v, [1.4, 2.27, z], [0.04, 0.53, 0.12], caisse);
        z += 1.66;
    }
    for z in if motrice { vec![1.2, -3.35] } else { vec![3.35, -3.35] } {
        pair(v, [1.41, 2.06, z], [0.045, 1.08, 0.5], [filet, caisse][(sorte == 1) as usize]);
        pair(v, [1.462, 2.3, z], [0.006, 0.42, 0.3], verre);
        pair(v, [1.462, 1.6, z], [0.008, 0.7, 0.015], noir);
    }
    // Le toit, sa climatisation ; le fond.
    b(v, [0.0, 3.22, mi], [1.42, 0.07, demi], toit);
    b(v, [0.0, 3.34, mi], [1.1, 0.06, demi - 0.05], toit);
    b(v, [0.0, 3.48, -0.9], [0.72, 0.1, 0.9], [176, 182, 190]);
    let mut bout = |z: f32| {
        pair(v, [0.98, 2.06, z], [0.42, 1.08, 0.04], caisse);
        b(v, [0.0, 2.95, z], [0.56, 0.2, 0.04], caisse);
    };
    bout(-l + 0.04);
    if !motrice {
        bout(l - 0.04);
    }
    // Les sieges, leur dossier, le couloir au milieu ; les barres, les lampes du plafond.
    for k in 0..if motrice { 3 } else { 4 } {
        let z = if motrice { 0.9 } else { 2.55 } - k as f32 * 1.7;
        pair(v, [0.86, 1.48, z], [0.42, 0.07, 0.3], siege);
        pair(v, [0.86, 1.86, z - 0.32], [0.42, 0.42, 0.05], siege);
        pair(v, [0.86, 1.2, z], [0.34, 0.22, 0.06], noir);
        pair(v, [0.36, 2.12, z - 0.32], [0.02, 1.08, 0.02], [214, 216, 220]);
    }
    b(v, [0.0, 3.13, mi], [0.12, 0.025, demi - 0.4], feu);
    if !motrice {
        return;
    }
    // La cabine de conduite : une cloison, puis le nez, carre pour un train de banlieue, long pour le Shinkansen.
    b(v, [0.0, 2.06, 2.0], [1.38, 1.08, 0.04], caisse);
    b(v, [0.0, 2.35, 2.045], [0.3, 0.4, 0.006], verre);
    if sorte == 3 {
        for k in 0..9 {
            let t = k as f32 / 8.0;
            let (h, large) = (1.12 * (1.0 - t * t * 0.82), 1.42 - 0.62 * t * t);
            b(v, [0.0, 0.92 + h, 2.25 + k as f32 * 0.3], [large, h, 0.16], nez);
            pair(v, [large + 0.006, 1.26, 2.25 + k as f32 * 0.3], [0.006, 0.09, 0.16], bande);
        }
        r(v, [0.0, 2.72, 3.22], [0.86, 0.04, 0.44], verre, [32.0, 0.0, 0.0]);
        pair(v, [0.5, 1.5, 4.72], [0.18, 0.07, 0.05], feu);
        b(v, [0.0, 3.2, 2.2], [1.36, 0.09, 0.2], toit);
        return;
    }
    pair(v, [1.4, 1.36, 3.1], [0.04, 0.38, 1.1], caisse);
    pair(v, [1.445, 1.5, 3.1], [0.008, 0.12, 1.1], bande);
    pair(v, [1.4, 2.98, 3.0], [0.04, 0.18, 1.0], caisse);
    pair(v, [1.41, 2.27, 3.0], [0.03, 0.53, 0.94], verre);
    b(v, [0.0, 3.22, 3.0], [1.42, 0.07, 1.02], toit);
    b(v, [0.0, 1.4, 4.18], [1.42, 0.46, 0.1], if sorte == 1 { bande } else { nez });
    b(v, [0.0, 1.05, 4.24], [1.3, 0.14, 0.1], noir);
    r(v, [0.0, 2.38, 4.06], [1.4, 0.58, 0.06], verre, [-9.0, 0.0, 0.0]);
    b(v, [0.0, 3.02, 3.98], [1.42, 0.16, 0.09], if sorte == 2 { bande } else { nez });
    b(v, [0.0, 3.02, 4.08], [0.5, 0.09, 0.02], [255, 190, 90]);
    pair(v, [1.0, 1.52, 4.29], [0.2, 0.11, 0.02], feu);
    pair(v, [1.0, 1.3, 4.29], [0.14, 0.05, 0.02], [214, 40, 40]);
    if sorte != 1 {
        // Le pantographe.
        r(v, [0.0, 3.72, -2.6], [0.04, 0.03, 0.5], noir, [-32.0, 0.0, 0.0]);
        b(v, [0.0, 3.98, -2.2], [0.8, 0.03, 0.06], noir);
    }
}

/// L'or sur la coque laquee : un filet, une vague a la proue et a la poupe.
fn laques(v: &mut Vec<Raw>) {
    let or = [240, 204, 108];
    pair_r(v, [0.448, 0.46, 0.0], [0.006, 0.012, 0.84], or, [0.0, 0.0, -10.0]);
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.82, 1.39 * s], [0.045, 0.03, 0.07], or);
        for (y, l) in [(0.34, 0.14), (0.24, 0.1)] {
            pair_r(v, [0.285, y, 1.1 * s], [0.006, 0.014, l], or, [0.0, -42.0 * s, 0.0]);
        }
    }
}

fn montgolfiere(v: &mut Vec<Raw>) {
    let (osier, sombre, corde, rouge, washi, or, feu, laiton) = ([178, 132, 78], [132, 92, 52], [108, 88, 62], [212, 62, 56], [248, 240, 222], [236, 190, 72], [255, 214, 110], [214, 168, 76]);
    // La nacelle d'osier, ses tresses, son bord de cuir.
    b(v, [0.0, 0.1, 0.0], [0.62, 0.06, 0.5], sombre);
    pair(v, [0.62, 0.5, 0.0], [0.04, 0.38, 0.54], osier);
    for z in [0.5, -0.5] {
        b(v, [0.0, 0.5, z], [0.6, 0.38, 0.04], osier);
    }
    for y in [0.3, 0.6] {
        pair(v, [0.665, y, 0.0], [0.008, 0.035, 0.54], sombre);
        for z in [0.545, -0.545] {
            b(v, [0.0, y, z], [0.66, 0.035, 0.008], sombre);
        }
    }
    pair(v, [0.62, 0.9, 0.0], [0.065, 0.045, 0.58], [112, 62, 40]);
    for z in [0.5, -0.5] {
        b(v, [0.0, 0.9, z], [0.6, 0.045, 0.065], [112, 62, 40]);
    }
    // Les sacs de lest, les cordages, le bruleur et sa flamme.
    for z in [0.28, -0.28] {
        pair(v, [0.73, 0.62, z], [0.06, 0.13, 0.09], [206, 190, 150]);
    }
    for z in [0.46, -0.46] {
        pair_r(v, [0.66, 1.85, z], [0.018, 0.98, 0.018], corde, [0.0, 0.0, -5.0]);
    }
    b(v, [0.0, 2.02, 0.0], [0.2, 0.1, 0.2], laiton);
    b(v, [0.0, 1.86, 0.0], [0.62, 0.02, 0.02], laiton);
    b(v, [0.0, 2.3, 0.0], [0.08, 0.2, 0.08], feu);
    // L'enveloppe de washi : des anneaux de huit pans, rouge et blanc, la ceinture d'or.
    for (y, h, rr, k) in [(2.95, 0.2, 0.75, 0), (3.35, 0.24, 1.15, 1), (3.85, 0.3, 1.55, 0), (4.45, 0.34, 1.85, 1), (5.1, 0.34, 1.95, 2), (5.75, 0.34, 1.8, 1), (6.32, 0.26, 1.42, 0), (6.74, 0.18, 0.95, 1)] {
        let col = [rouge, washi, or][k];
        for a in 0..8 {
            let t = a as f32 * 45.0;
            let (s, c) = t.to_radians().sin_cos();
            let autre = if k == 2 { col } else if a % 2 == 0 { col } else { [washi, rouge][k] };
            r(v, [s * rr * 0.96, y, c * rr * 0.96], [rr * 0.41, h + 0.02, 0.05], autre, [0.0, t, 0.0]);
        }
    }
    b(v, [0.0, 6.94, 0.0], [0.62, 0.05, 0.62], rouge);
    b(v, [0.0, 7.02, 0.0], [0.24, 0.05, 0.24], or);
}

/// Le chassis d'un wagon des mines, ses quatre petites roues.
fn chassis(v: &mut Vec<Raw>, long: f32) {
    b(v, [0.0, 0.24, 0.0], [0.4, 0.06, long], [50, 48, 56]);
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.24, (long + 0.07) * s], [0.05, 0.04, 0.08], [96, 94, 104]);
        roue(v, [0.42, 0.2, (long - 0.22) * s], 0.2, 0.035, 5, [60, 58, 66], [150, 148, 158]);
    }
}

fn wagon_salon(v: &mut Vec<Raw>) {
    let (vert, clair, or, bois, velours) = ([38, 92, 74], [72, 146, 118], [230, 186, 88], [140, 92, 56], [176, 48, 52]);
    chassis(v, 0.68);
    b(v, [0.0, 0.34, 0.0], [0.58, 0.04, 0.72], bois);
    // Les flancs bas, leur filet d'or, les colonnes tournees et le toit a lanterneau.
    pair(v, [0.57, 0.56, 0.0], [0.025, 0.18, 0.7], vert);
    pair(v, [0.598, 0.6, 0.0], [0.006, 0.02, 0.66], or);
    pair(v, [0.57, 0.75, 0.0], [0.035, 0.02, 0.72], or);
    for z in [0.68, -0.68] {
        pair(v, [0.55, 1.25, z], [0.03, 0.5, 0.03], or);
    }
    b(v, [0.0, 1.8, 0.0], [0.66, 0.05, 0.78], vert);
    b(v, [0.0, 1.9, 0.0], [0.34, 0.07, 0.62], clair);
    b(v, [0.0, 1.62, 0.0], [0.07, 0.1, 0.07], [255, 226, 150]);
    // Quatre fauteuils de velours, deux a deux, une lanterne de papier entre eux.
    for z in [0.38, -0.32] {
        pair(v, [0.32, 0.5, z], [0.18, 0.1, 0.16], velours);
        pair(v, [0.32, 0.76, z - 0.17], [0.18, 0.22, 0.04], velours);
        pair(v, [0.32, 1.0, z - 0.17], [0.18, 0.02, 0.05], or);
    }
}

fn loco_pacifique(v: &mut Vec<Raw>) {
    let (noir, vert, rouge, or, verre) = ([44, 44, 54], [34, 84, 68], [186, 54, 46], [230, 186, 88], [124, 166, 190]);
    chassis(v, 0.7);
    // Le chasse-pierres, la chaudiere cerclee de laiton.
    for k in 0..3 {
        b(v, [0.0, 0.1 + k as f32 * 0.09, 0.9 - k as f32 * 0.05], [0.42 - k as f32 * 0.07, 0.035, 0.07], rouge);
    }
    let (y, z) = (0.72, 0.28);
    for (w, h) in [(0.22, 0.36), (0.35, 0.22), (0.3, 0.3)] {
        b(v, [0.0, y, z], [w, h, 0.5], vert);
        for dz in [-0.28, 0.1, 0.44] {
            b(v, [0.0, y, z + dz], [w + 0.01, h + 0.01, 0.02], or);
        }
    }
    b(v, [0.0, y, 0.8], [0.26, 0.26, 0.03], noir);
    b(v, [0.0, y, 0.84], [0.06, 0.06, 0.02], or);
    // La cheminee evasee, la lanterne, le dome, la cloche de temple.
    b(v, [0.0, 1.2, 0.58], [0.08, 0.16, 0.08], noir);
    b(v, [0.0, 1.42, 0.58], [0.15, 0.08, 0.15], noir);
    b(v, [0.0, 1.52, 0.58], [0.19, 0.03, 0.19], rouge);
    b(v, [0.0, 1.16, 0.8], [0.09, 0.09, 0.06], or);
    b(v, [0.0, 1.16, 0.865], [0.06, 0.06, 0.01], [255, 246, 196]);
    b(v, [0.0, 1.12, 0.2], [0.12, 0.1, 0.12], or);
    // La cabine rouge au toit releve, comme celui d'un sanctuaire.
    pair(v, [0.46, 0.72, -0.5], [0.025, 0.4, 0.26], rouge);
    b(v, [0.0, 0.72, -0.25], [0.46, 0.4, 0.025], rouge);
    pair(v, [0.28, 1.32, -0.25], [0.14, 0.16, 0.015], verre);
    for z in [-0.25, -0.75] {
        pair(v, [0.45, 1.32, z], [0.025, 0.22, 0.025], rouge);
    }
    b(v, [0.0, 1.57, -0.5], [0.56, 0.035, 0.38], noir);
    pair_r(v, [0.58, 1.6, -0.5], [0.09, 0.025, 0.38], noir, [0.0, 0.0, 24.0]);
    b(v, [0.0, 1.64, -0.5], [0.34, 0.04, 0.34], noir);
    b(v, [0.0, 1.69, -0.5], [0.05, 0.02, 0.36], or);
    pair(v, [0.49, 0.72, -0.5], [0.006, 0.14, 0.14], or);
    b(v, [0.0, 0.42, -0.62], [0.4, 0.12, 0.1], [36, 32, 34]);
}
