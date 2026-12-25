//! Les vehicules de la Suisse (lots G8, G9 et M10) : la locomotive a cremaillere, la diligence postale et ses deux
//! chevaux, le siege et la cabine d'un cable. Decrits comme ceux d'Amerique (voir `vehicules_usa`).
use crate::models::{b, pair, pair_r, r, Col, Raw};
use crate::vehicules_usa::roue;
use glam::Vec3;
use shared::cables::PENDANT;
use shared::mobs::{Espece, BOB, CABINE, CREMAILLERE, EXPRESS_CIMES, GRANDE_CABINE, POSTALE, TELESIEGE};

pub fn brut(e: Espece) -> Option<Vec<Raw>> {
    let mut v = Vec::new();
    match e {
        CREMAILLERE => cremaillere(&mut v),
        POSTALE => postale(&mut v),
        TELESIEGE => siege(&mut v),
        CABINE => cabine(&mut v),
        BOB => bob(&mut v),
        EXPRESS_CIMES => express(&mut v),
        GRANDE_CABINE => grande_cabine(&mut v),
        _ => return None,
    }
    Some(v)
}

/// La chaudiere penche vers l'avant : dans la pente, elle est de niveau, et l'eau couvre le foyer.
fn cremaillere(v: &mut Vec<Raw>) {
    let (noir, rouge, laiton, creme, verre, gris) = ([48, 46, 54], [168, 44, 40], [224, 180, 84], [236, 224, 196], [126, 166, 192], [128, 128, 138]);
    b(v, [0.0, 0.55, 0.0], [0.72, 0.12, 2.0], noir);
    b(v, [0.0, 0.55, 2.02], [0.8, 0.14, 0.06], rouge);
    b(v, [0.0, 0.55, -2.02], [0.8, 0.14, 0.06], rouge);
    // La chaudiere, ses cercles de laiton, la porte de la boite a fumee.
    let penche = [14.0, 0.0, 0.0];
    let au = |d: f32, h: f32| [0.0, 1.42 - (d - 0.2) * 0.249 + h, d];
    r(v, au(0.7, 0.0), [0.36, 0.52, 1.25], rouge, penche);
    r(v, au(0.7, 0.0), [0.5, 0.36, 1.25], rouge, penche);
    for d in [-0.3, 0.5, 1.3] {
        r(v, au(d, 0.0), [0.37, 0.535, 0.03], laiton, penche);
        r(v, au(d, 0.0), [0.515, 0.37, 0.03], laiton, penche);
    }
    r(v, au(1.93, 0.0), [0.38, 0.38, 0.05], noir, penche);
    r(v, au(1.99, 0.0), [0.07, 0.07, 0.04], laiton, penche);
    // La cheminee droite, le dome, la lanterne.
    b(v, [0.0, 1.95, 1.55], [0.14, 0.52, 0.14], noir);
    b(v, [0.0, 2.45, 1.55], [0.19, 0.06, 0.19], laiton);
    b(v, [0.0, 2.02, 0.6], [0.2, 0.18, 0.2], laiton);
    b(v, [0.0, 0.92, 2.04], [0.12, 0.12, 0.08], laiton);
    b(v, [0.0, 0.92, 2.13], [0.08, 0.08, 0.015], [255, 244, 190]);
    // Les soutes a eau, la cabine.
    pair(v, [0.66, 0.95, 0.55], [0.14, 0.28, 0.75], rouge);
    pair(v, [0.805, 0.95, 0.55], [0.008, 0.2, 0.62], creme);
    b(v, [0.0, 0.72, -1.25], [0.8, 0.05, 0.75], [142, 100, 62]);
    pair(v, [0.78, 1.12, -1.25], [0.035, 0.4, 0.72], rouge);
    pair(v, [0.822, 1.12, -1.25], [0.008, 0.06, 0.6], laiton);
    for z in [-0.58, -1.92] {
        pair(v, [0.78, 1.95, z], [0.035, 0.45, 0.05], rouge);
    }
    b(v, [0.0, 1.15, -0.56], [0.78, 0.42, 0.03], rouge);
    pair(v, [0.52, 1.92, -0.56], [0.2, 0.26, 0.02], verre);
    b(v, [0.0, 2.44, -1.25], [0.92, 0.05, 0.86], noir);
    b(v, [0.0, 1.32, -1.55], [0.68, 0.04, 0.2], [142, 100, 62]);
    // Les roues, la roue dentee entre elles.
    for z in [-1.35, 0.0, 1.35] {
        roue(v, [0.66, 0.42, z], 0.42, 0.05, 4, noir, gris);
    }
    pair(v, [0.74, 0.42, 0.0], [0.02, 0.045, 1.4], gris);
    roue(v, [0.05, 0.42, 0.68], 0.42, 0.05, 4, laiton, gris);
}

fn cheval(v: &mut Vec<Raw>, x: f32, z: f32, robe: Col, crin: Col) {
    let (cuir, laiton) = ([72, 48, 36], [224, 180, 84]);
    let ombre = robe.map(|c| (c as f32 * 0.82) as u8);
    b(v, [x, 1.12, z], [0.27, 0.3, 0.66], robe);
    b(v, [x, 1.02, z + 0.45], [0.24, 0.24, 0.24], ombre);
    r(v, [x, 1.6, z + 0.78], [0.14, 0.4, 0.18], robe, [28.0, 0.0, 0.0]);
    r(v, [x, 1.72, z + 0.62], [0.05, 0.4, 0.09], crin, [28.0, 0.0, 0.0]);
    r(v, [x, 1.92, z + 1.1], [0.12, 0.13, 0.3], robe, [32.0, 0.0, 0.0]);
    r(v, [x, 1.79, z + 1.3], [0.125, 0.09, 0.1], ombre, [32.0, 0.0, 0.0]);
    for s in [1.0, -1.0] {
        b(v, [x + 0.08 * s, 2.16, z + 0.94], [0.03, 0.09, 0.04], robe);
        b(v, [x + 0.122 * s, 1.97, z + 1.06], [0.006, 0.03, 0.03], [30, 24, 26]);
        for (dz, sens) in [(0.46, s as i8), (-0.5, -s as i8)] {
            let pivot = Vec3::new(x + 0.16 * s, 0.9, z + dz);
            for (y, h, c) in [(0.62, 0.3, robe), (0.22, 0.14, ombre), (0.05, 0.05, [44, 38, 40])] {
                v.push(Raw { c: Vec3::new(pivot.x, y, pivot.z), h: Vec3::new(0.08, h, 0.085), color: c, rot: Vec3::ZERO, pivot, leg: sens });
            }
        }
    }
    r(v, [x, 0.95, z - 0.74], [0.06, 0.34, 0.07], crin, [-12.0, 0.0, 0.0]);
    // Le collier a grelots, les traits.
    r(v, [x, 1.4, z + 0.55], [0.25, 0.33, 0.05], cuir, [20.0, 0.0, 0.0]);
    b(v, [x, 1.12, z - 0.05], [0.285, 0.315, 0.04], cuir);
    b(v, [x, 1.44, z - 0.05], [0.05, 0.04, 0.05], laiton);
}

fn postale(v: &mut Vec<Raw>) {
    let (jaune, noir, bois, rouge, verre, laiton, cuir) = ([232, 184, 62], [46, 42, 48], [150, 106, 64], [160, 52, 44], [130, 168, 190], [226, 186, 96], [112, 72, 46]);
    // La caisse jaune sur son train noir.
    b(v, [0.0, 0.92, -0.2], [0.74, 0.1, 1.25], noir);
    b(v, [0.0, 1.22, -0.2], [0.76, 0.24, 1.2], jaune);
    pair(v, [0.768, 1.0, -0.2], [0.008, 0.03, 1.2], noir);
    for z in [-1.35, -0.55, 0.2, 0.95] {
        pair(v, [0.74, 1.85, z], [0.035, 0.42, 0.06], jaune);
    }
    for (z, l) in [(-0.95, 0.34), (-0.17, 0.31), (0.58, 0.31)] {
        pair(v, [0.73, 1.85, z], [0.012, 0.36, l], verre);
    }
    b(v, [0.0, 1.85, 0.98], [0.74, 0.42, 0.035], jaune);
    b(v, [0.0, 1.85, -1.38], [0.74, 0.42, 0.035], jaune);
    b(v, [0.0, 1.98, 1.02], [0.34, 0.2, 0.012], verre);
    pair(v, [0.775, 1.24, -0.17], [0.012, 0.18, 0.3], noir);
    pair(v, [0.79, 1.3, 0.05], [0.012, 0.03, 0.05], laiton);
    // Le cor de la poste peint sur la portiere : une boucle et son pavillon.
    pair(v, [0.792, 1.2, -0.22], [0.008, 0.07, 0.07], laiton);
    b(v, [0.0, 2.3, -0.2], [0.82, 0.05, 1.28], noir);
    // Les banquettes du dedans, celle de l'imperiale, la galerie et ses malles.
    for z in [0.35, -0.6] {
        b(v, [0.0, 1.2, z], [0.68, 0.05, 0.22], rouge);
    }
    b(v, [0.0, 2.52, -0.1], [0.74, 0.05, 0.22], rouge);
    b(v, [0.0, 2.72, -0.36], [0.74, 0.18, 0.03], rouge);
    pair(v, [0.8, 2.48, -0.85], [0.02, 0.02, 0.6], laiton);
    b(v, [-0.3, 2.52, -0.95], [0.34, 0.17, 0.32], cuir);
    b(v, [0.38, 2.47, -0.85], [0.26, 0.12, 0.4], bois);
    b(v, [-0.3, 2.52, -0.95], [0.35, 0.18, 0.03], laiton);
    // Le siege du postillon, le coffre de l'arriere, les lanternes.
    b(v, [0.0, 1.3, 1.35], [0.6, 0.05, 0.28], bois);
    b(v, [0.0, 1.66, 1.28], [0.6, 0.05, 0.2], cuir);
    r(v, [0.0, 1.18, 1.72], [0.6, 0.24, 0.03], jaune, [24.0, 0.0, 0.0]);
    b(v, [0.0, 1.12, -1.62], [0.6, 0.26, 0.2], cuir);
    b(v, [0.0, 1.24, -1.62], [0.61, 0.025, 0.21], laiton);
    pair(v, [0.84, 1.75, 1.0], [0.06, 0.1, 0.06], [255, 226, 140]);
    // Les roues, les essieux, le timon.
    for z in [-1.05, 0.95] {
        b(v, [0.0, 0.62, z], [0.86, 0.05, 0.06], noir);
        roue(v, [0.92, 0.62, z], 0.62, 0.045, 2, jaune, [150, 116, 48]);
    }
    b(v, [0.0, 0.78, 2.6], [0.04, 0.04, 1.35], bois);
    b(v, [0.0, 0.8, 1.85], [0.72, 0.03, 0.04], bois);
    cheval(v, 0.42, 2.85, [134, 88, 56], [52, 38, 34]);
    cheval(v, -0.42, 2.85, [196, 186, 172], [236, 228, 212]);
}

/// Un banc a deux places, son repose-pieds, la perche qui le pend au cable.
fn siege(v: &mut Vec<Raw>) {
    let (bois, clair, fer, fonce) = ([164, 114, 66], [198, 150, 94], [92, 98, 110], [60, 64, 74]);
    for (z, c) in [(-0.12, bois), (0.06, clair), (0.24, bois)] {
        b(v, [0.0, 0.47, z], [0.72, 0.03, 0.08], c);
    }
    for (y, c) in [(0.72, clair), (0.92, bois), (1.12, clair)] {
        b(v, [0.0, y, -0.25], [0.72, 0.08, 0.025], c);
    }
    pair(v, [0.74, 0.8, -0.25], [0.03, 0.42, 0.03], fer);
    pair(v, [0.74, 0.45, 0.05], [0.03, 0.03, 0.32], fer);
    pair(v, [0.74, 0.78, 0.1], [0.03, 0.025, 0.26], fer);
    pair(v, [0.74, 0.6, 0.34], [0.025, 0.2, 0.025], fer);
    b(v, [0.0, 0.08, 0.5], [0.6, 0.025, 0.05], fonce);
    pair(v, [0.5, 0.27, 0.42], [0.02, 0.2, 0.02], fonce);
    // La perche : du dossier jusqu'a la poulie, au milieu du cable.
    b(v, [0.0, 1.24, -0.25], [0.77, 0.035, 0.035], fer);
    b(v, [0.0, 1.9, -0.25], [0.035, 0.65, 0.035], fer);
    let h = PENDANT as f32;
    b(v, [0.0, h, -0.18], [0.035, 0.035, 0.1], fer);
    b(v, [0.0, h + 0.05, -0.1], [0.05, 0.1, 0.22], fonce);
}

/// La cabine du funiculaire a eau : le reservoir dessous, les bancs, les larges vitres.
fn cabine(v: &mut Vec<Raw>) {
    let (rouge, creme, noir, bois, verre, eau, fer) = ([176, 50, 46], [240, 230, 206], [52, 50, 58], [152, 108, 66], [138, 178, 202], [70, 118, 170], [100, 104, 116]);
    b(v, [0.0, -0.12, 0.0], [0.7, 0.14, 1.1], eau);
    b(v, [0.0, -0.12, 0.0], [0.72, 0.03, 1.12], fer);
    b(v, [0.0, 0.05, 0.0], [0.88, 0.04, 1.4], noir);
    b(v, [0.0, 0.11, 0.0], [0.82, 0.02, 1.34], bois);
    pair(v, [0.86, 0.5, 0.0], [0.03, 0.42, 1.38], rouge);
    pair(v, [0.895, 0.86, 0.0], [0.008, 0.05, 1.38], creme);
    pair(v, [0.895, 0.3, 0.0], [0.008, 0.03, 1.3], creme);
    for z in [-1.35, -0.45, 0.45, 1.35] {
        pair(v, [0.86, 1.4, z], [0.03, 0.5, 0.045], rouge);
    }
    for z in [-0.9, 0.0, 0.9] {
        pair(v, [0.85, 1.4, z], [0.01, 0.48, 0.4], verre);
    }
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.5, 1.38 * s], [0.86, 0.42, 0.03], rouge);
        b(v, [0.0, 1.4, 1.37 * s], [0.8, 0.46, 0.01], verre);
    }
    pair(v, [0.62, 0.52, 0.0], [0.2, 0.03, 1.2], bois);
    b(v, [0.0, 1.95, 0.0], [0.94, 0.05, 1.46], creme);
    b(v, [0.0, 2.04, 0.0], [0.6, 0.05, 1.1], rouge);
    // Le bras, jusqu'au cable.
    let h = PENDANT as f32;
    b(v, [0.0, (h + 2.05) / 2.0, 0.0], [0.05, (h - 2.05) / 2.0, 0.05], fer);
    b(v, [0.0, h + 0.05, 0.0], [0.06, 0.12, 0.4], noir);
    b(v, [0.0, 1.86, 0.0], [0.07, 0.05, 0.07], [255, 230, 150]);
}

/// Le bob a quatre (M15) : une coque effilee, quatre places en file, deux paires de patins, un guidon de corde.
fn bob(v: &mut Vec<Raw>) {
    let (rouge, creme, acier, sombre, bois, cuir) = ([186, 46, 42], [240, 232, 210], [170, 180, 194], [58, 60, 70], [176, 128, 78], [96, 60, 38]);
    b(v, [0.0, 0.26, -0.15], [0.4, 0.04, 1.35], bois);
    pair_r(v, [0.42, 0.46, -0.2], [0.035, 0.22, 1.3], rouge, [0.0, 0.0, -6.0]);
    pair(v, [0.47, 0.54, -0.2], [0.008, 0.035, 1.28], creme);
    pair(v, [0.44, 0.69, -0.2], [0.05, 0.025, 1.32], creme);
    // Le nez, releve.
    r(v, [0.0, 0.42, 1.36], [0.36, 0.06, 0.34], rouge, [24.0, 0.0, 0.0]);
    r(v, [0.0, 0.62, 1.2], [0.34, 0.05, 0.28], rouge, [34.0, 0.0, 0.0]);
    b(v, [0.0, 0.36, 1.62], [0.26, 0.09, 0.07], creme);
    b(v, [0.0, 0.46, -1.52], [0.4, 0.22, 0.035], rouge);
    // Les quatre places.
    for z in [0.62, 0.04, -0.54, -1.12] {
        b(v, [0.0, 0.32, z], [0.34, 0.03, 0.2], cuir);
        b(v, [0.0, 0.45, z - 0.24], [0.34, 0.13, 0.025], bois);
    }
    // Les patins d'acier, et ceux de devant qui tournent.
    for (z, l) in [(0.95, 0.42), (-0.95, 0.5)] {
        b(v, [0.0, 0.2, z], [0.42, 0.03, 0.05], sombre);
        pair(v, [0.4, 0.13, z], [0.03, 0.08, 0.05], sombre);
        pair(v, [0.4, 0.035, z], [0.022, 0.03, l], acier);
        pair_r(v, [0.4, 0.1, z + l + 0.06], [0.022, 0.03, 0.1], acier, [-40.0, 0.0, 0.0]);
    }
    b(v, [0.0, 0.66, 0.96], [0.2, 0.02, 0.02], acier);
    pair(v, [0.2, 0.66, 0.9], [0.025, 0.025, 0.07], cuir);
    pair(v, [0.3, 0.72, -1.5], [0.02, 0.1, 0.02], acier);
}

/// L'express des cimes (M15) : la cremaillere a la taille d'un wagon, rouge et creme, un fanal, une roue dentee.
fn express(v: &mut Vec<Raw>) {
    let (rouge, creme, noir, laiton, verre, gris) = ([172, 42, 42], [242, 232, 204], [46, 46, 54], [230, 186, 88], [128, 170, 196], [132, 134, 146]);
    b(v, [0.0, 0.26, 0.0], [0.44, 0.07, 0.86], noir);
    b(v, [0.0, 0.26, 0.9], [0.46, 0.09, 0.04], rouge);
    let penche = [12.0, 0.0, 0.0];
    let au = |d: f32| [0.0, 0.74 - d * 0.212, d];
    r(v, au(0.32), [0.2, 0.32, 0.5], rouge, penche);
    r(v, au(0.32), [0.32, 0.2, 0.5], rouge, penche);
    for d in [0.0, 0.36, 0.7] {
        r(v, au(d), [0.21, 0.335, 0.02], laiton, penche);
        r(v, au(d), [0.335, 0.21, 0.02], laiton, penche);
    }
    r(v, au(0.84), [0.22, 0.22, 0.03], noir, penche);
    b(v, [0.0, 0.98, 0.62], [0.08, 0.26, 0.08], noir);
    b(v, [0.0, 1.24, 0.62], [0.12, 0.04, 0.12], laiton);
    b(v, [0.0, 1.06, 0.2], [0.11, 0.1, 0.11], laiton);
    b(v, [0.0, 0.5, 0.92], [0.075, 0.075, 0.05], laiton);
    b(v, [0.0, 0.5, 0.975], [0.05, 0.05, 0.008], [255, 246, 196]);
    // La cabine.
    pair(v, [0.42, 0.68, -0.5], [0.025, 0.34, 0.38], rouge);
    pair(v, [0.449, 0.74, -0.5], [0.006, 0.08, 0.34], creme);
    b(v, [0.0, 0.62, -0.88], [0.42, 0.28, 0.025], rouge);
    b(v, [0.0, 0.66, -0.12], [0.42, 0.32, 0.02], rouge);
    pair(v, [0.27, 1.16, -0.12], [0.1, 0.12, 0.012], verre);
    for z in [-0.14, -0.86] {
        pair(v, [0.41, 1.18, z], [0.025, 0.2, 0.025], creme);
    }
    b(v, [0.0, 1.4, -0.5], [0.5, 0.035, 0.46], noir);
    b(v, [0.0, 1.45, -0.5], [0.34, 0.02, 0.34], creme);
    for z in [-0.6, 0.0, 0.6] {
        roue(v, [0.4, 0.2, z], 0.19, 0.03, 3, noir, gris);
    }
    roue(v, [0.04, 0.2, 0.3], 0.19, 0.035, 4, laiton, gris);
}

/// La grande cabine (M15) : huit places debout, des vitres tout autour, un toit arrondi, le long bras de son chariot.
fn grande_cabine(v: &mut Vec<Raw>) {
    let (rouge, creme, noir, bois, verre, fer) = ([180, 44, 42], [244, 236, 214], [50, 50, 58], [158, 112, 70], [150, 190, 212], [108, 114, 128]);
    b(v, [0.0, 0.05, 0.0], [1.12, 0.05, 1.7], noir);
    b(v, [0.0, 0.12, 0.0], [1.06, 0.02, 1.64], bois);
    pair(v, [1.1, 0.5, 0.0], [0.035, 0.38, 1.7], rouge);
    pair(v, [1.14, 0.84, 0.0], [0.01, 0.05, 1.7], creme);
    pair(v, [1.14, 0.24, 0.0], [0.01, 0.03, 1.66], creme);
    for z in [-1.66, -0.84, 0.0, 0.84, 1.66] {
        pair(v, [1.1, 1.42, z], [0.035, 0.54, 0.045], rouge);
    }
    for z in [-1.25, -0.42, 0.42, 1.25] {
        pair(v, [1.09, 1.42, z], [0.01, 0.52, 0.37], verre);
    }
    for s in [1.0, -1.0] {
        b(v, [0.0, 0.5, 1.68 * s], [1.08, 0.38, 0.035], rouge);
        b(v, [0.0, 0.84, 1.72 * s], [1.08, 0.05, 0.01], creme);
        b(v, [0.0, 1.42, 1.67 * s], [1.0, 0.52, 0.01], verre);
        b(v, [0.0, 1.42, 1.68 * s], [0.04, 0.54, 0.03], rouge);
        // Une lanterne a chaque bout.
        b(v, [0.0, 0.55, 1.74 * s], [0.09, 0.09, 0.03], [255, 240, 180]);
    }
    // Les barres ou l'on se tient.
    pair(v, [0.5, 1.72, 0.0], [0.018, 0.018, 1.5], fer);
    b(v, [0.0, 2.0, 0.0], [1.18, 0.05, 1.78], creme);
    b(v, [0.0, 2.1, 0.0], [0.86, 0.06, 1.46], rouge);
    b(v, [0.0, 2.18, 0.0], [0.4, 0.04, 0.9], noir);
    let h = PENDANT as f32;
    for s in [1.0, -1.0] {
        r(v, [0.0, (h + 2.2) / 2.0, 0.24 * s], [0.05, (h - 2.2) / 2.0, 0.06], fer, [-10.0 * s, 0.0, 0.0]);
    }
    b(v, [0.0, h + 0.02, 0.0], [0.07, 0.09, 0.8], noir);
    for z in [-0.62, -0.2, 0.2, 0.62] {
        b(v, [0.0, h + 0.1, z], [0.085, 0.085, 0.085], fer);
    }
}
