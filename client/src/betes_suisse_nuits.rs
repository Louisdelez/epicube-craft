//! Les modeles des creatures de la nuit suisse (lot B11) : le porteur de borne, le reitre de fer, le cristallier de
//! glace, le bonhomme d'hiver. Decrits comme ceux des USA (`betes_pays`), ils se peignent a la premiere rencontre.
use crate::betes_pays::membres;
use crate::models::{b, pair, pair_r, r, Raw, BLACK};
use shared::mobs::Espece;
use shared::suisse::betes::*;

/// Le modele d'une creature de la nuit suisse, s'il en est une.
pub fn brut(e: Espece, v: &mut Vec<Raw>) -> bool {
    match e {
        PORTEUR_DE_BORNE => porteur(v),
        REITRE_DE_FER => reitre(v),
        CRISTALLIER => cristallier(v),
        BONHOMME_HIVER => bonhomme(v),
        _ => return false,
    }
    true
}

/// La pierre brulante luit.
pub fn luit(e: Espece) -> bool {
    e == PORTEUR_DE_BORNE || e == CRISTALLIER
}

fn porteur(v: &mut Vec<Raw>) {
    // Le porteur de borne : un paysan d'autrefois, voute, en hardes brunes, qui porte au-dessus de sa tete la borne
    // qu'il a deplacee de son vivant, rouge de braise.
    let (hardes, ombre, peau, pierre, braise) = ([104, 78, 52], [70, 52, 36], [150, 160, 150], [96, 88, 84], [255, 120, 40]);
    membres(v, hardes, ombre, [52, 40, 30], 150.0);
    b(v, [0.0, 1.08, 0.02], [0.27, 0.34, 0.16], hardes);
    b(v, [0.0, 0.78, 0.02], [0.28, 0.04, 0.17], ombre);
    b(v, [0.0, 1.1, 0.185], [0.08, 0.3, 0.006], ombre);
    b(v, [0.0, 1.6, 0.06], [0.19, 0.19, 0.19], peau);
    // Le visage creux, les yeux de braise.
    pair(v, [0.075, 1.64, 0.252], [0.04, 0.03, 0.004], BLACK);
    pair(v, [0.075, 1.64, 0.257], [0.018, 0.016, 0.004], braise);
    b(v, [0.0, 1.52, 0.252], [0.08, 0.015, 0.004], [60, 40, 36]);
    // La borne : un bloc de pierre taillee, fendu de braise.
    b(v, [0.0, 2.04, 0.04], [0.24, 0.18, 0.16], pierre);
    b(v, [0.0, 2.04, 0.205], [0.16, 0.025, 0.006], braise);
    b(v, [0.05, 2.12, 0.205], [0.025, 0.07, 0.006], [255, 200, 90]);
    b(v, [0.0, 2.23, 0.04], [0.2, 0.01, 0.13], [130, 120, 112]);
}

fn reitre(v: &mut Vec<Raw>) {
    // Le reitre de fer : morion et cuirasse, chausses bouffantes rouges et jaunes, la hallebarde dressee.
    let (fer, sombre, rouge, jaune, peau, bois) = ([170, 176, 184], [96, 100, 110], [168, 40, 44], [222, 186, 70], [176, 196, 192], [110, 78, 48]);
    membres(v, rouge, jaune, [40, 36, 40], 0.0);
    b(v, [0.0, 1.1, 0.0], [0.27, 0.34, 0.16], fer);
    b(v, [0.0, 1.16, 0.165], [0.2, 0.22, 0.006], [200, 206, 214]);
    b(v, [0.0, 0.8, 0.0], [0.28, 0.04, 0.17], sombre);
    pair(v, [0.12, 0.62, 0.115], [0.04, 0.1, 0.004], rouge);
    pair(v, [0.36, 1.36, 0.0], [0.11, 0.1, 0.11], fer);
    b(v, [0.0, 1.66, 0.0], [0.19, 0.19, 0.19], peau);
    pair(v, [0.08, 1.7, 0.193], [0.04, 0.025, 0.004], BLACK);
    b(v, [0.0, 1.57, 0.193], [0.1, 0.02, 0.004], [120, 110, 100]);
    // Le morion : sa bombe, sa crete, ses bords releves.
    b(v, [0.0, 1.88, 0.0], [0.22, 0.06, 0.22], fer);
    b(v, [0.0, 1.97, 0.0], [0.03, 0.05, 0.18], sombre);
    pair_r(v, [0.0, 1.84, 0.26], [0.26, 0.015, 0.06], fer, [20.0, 0.0, 0.0]);
    // La hallebarde : la hampe, le fer et le croc.
    r(v, [0.36, 1.2, 0.2], [0.022, 0.9, 0.022], bois, [0.0, 0.0, 0.0]);
    b(v, [0.36, 2.06, 0.2], [0.012, 0.14, 0.03], [220, 226, 232]);
    b(v, [0.36, 1.96, 0.27], [0.012, 0.07, 0.06], [200, 206, 214]);
}

fn cristallier(v: &mut Vec<Raw>) {
    // Le cristallier de glace : un corps de glace bleutee, herisse de cristaux, les yeux blancs.
    let (glace, sombre, clair, blanc) = ([140, 190, 220], [80, 130, 170], [200, 236, 250], [250, 252, 255]);
    membres(v, glace, sombre, [60, 100, 140], 0.0);
    b(v, [0.0, 1.06, 0.0], [0.25, 0.3, 0.15], glace);
    b(v, [0.0, 1.06, 0.155], [0.1, 0.22, 0.006], clair);
    b(v, [0.0, 1.5, 0.0], [0.18, 0.15, 0.17], glace);
    pair(v, [0.07, 1.53, 0.172], [0.035, 0.03, 0.004], blanc);
    // Les cristaux : sur les epaules et la tete, des prismes droits.
    pair(v, [0.2, 1.46, -0.05], [0.04, 0.1, 0.04], clair);
    b(v, [0.0, 1.72, 0.0], [0.04, 0.08, 0.04], clair);
    b(v, [0.09, 1.69, -0.05], [0.03, 0.05, 0.03], blanc);
    b(v, [-0.08, 1.7, 0.04], [0.03, 0.06, 0.03], clair);
    b(v, [0.0, 1.18, -0.17], [0.05, 0.14, 0.03], clair);
}

fn bonhomme(v: &mut Vec<Raw>) {
    // Le bonhomme d'hiver : trois boules de neige, des yeux de charbon, un nez de carotte, des bras de bois, un
    // chapeau noir.
    let (neige, ombre, charbon, carotte, bois) = ([246, 248, 252], [206, 214, 228], [36, 36, 42], [236, 120, 40], [110, 78, 48]);
    b(v, [0.0, 0.3, 0.0], [0.36, 0.3, 0.34], neige);
    b(v, [0.0, 0.04, 0.0], [0.34, 0.04, 0.32], ombre);
    b(v, [0.0, 0.88, 0.0], [0.27, 0.28, 0.26], neige);
    b(v, [0.0, 1.4, 0.0], [0.2, 0.2, 0.2], neige);
    for y in [0.78, 0.92, 1.06] {
        b(v, [0.0, y, 0.262], [0.03, 0.03, 0.006], charbon);
    }
    pair(v, [0.08, 1.46, 0.202], [0.03, 0.03, 0.006], charbon);
    b(v, [0.0, 1.38, 0.26], [0.025, 0.025, 0.06], carotte);
    pair_r(v, [0.4, 1.0, 0.0], [0.15, 0.02, 0.02], bois, [0.0, 0.0, 25.0]);
    // Le chapeau.
    b(v, [0.0, 1.62, 0.0], [0.24, 0.02, 0.24], charbon);
    b(v, [0.0, 1.76, 0.0], [0.15, 0.13, 0.15], charbon);
    b(v, [0.0, 1.66, 0.0], [0.152, 0.025, 0.152], [150, 40, 40]);
}
