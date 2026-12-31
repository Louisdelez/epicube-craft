//! Un ordinateur en cartes, posees cote a cote. Quarante-neuf fils les traversent toutes : c'est son bus. Chaque carte a une plaque de
//! porcelaine, imprimee de pistes, et une puce ; le nom et le circuit de chacune sont ecrits dans son plan, et rien n'empeche d'en faire
//! d'autres.
use super::*;
use crate::informatique::exemples as textes;

/// Le bus : sept fils de front, sept rangs ; le premier en bas a gauche, vu du bout ou il commence.
pub const BUS: usize = 49;
fn fil_du_bus(p: [usize; 3]) -> bool {
    (2..15).contains(&p[0]) && p[0] % 2 == 0 && p[1] < 14 && p[1] % 2 == 1
}
/// Le trait des puces de silicium (nm) : assez epais pour tenir douze volts.
const TRAIT: u16 = 4000;

fn grave(mot: &str, nm: u16) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Grave, mesure: nm, axe: 0, taille: (0, 0) }
}
fn imprime() -> Corps {
    Corps { matiere: m("porcelaine"), forme: Forme::Imprime, mesure: 35, axe: 0, taille: (0, 0) }
}
fn avec(p: &mut Plan, circuit: &str, programme: &str) {
    p.gravure = Some(Gravure { circuit: circuit.into(), programme: programme.into() });
}

/// Une carte ordinaire : les fils du bus, sa plaque, et sa puce devant.
pub fn carte(nom: &str, circuit: &str, programme: &str) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(imprime(), |q| q[2] == 8 && (1..15).contains(&q[0]) && q[1] < 15);
    p.remplir(fil("cuivre", 2000), fil_du_bus);
    p.remplir(grave("silicium_p_leger", TRAIT), |q| q == [0, 8, 8]);
    avec(&mut p, circuit, programme);
    p
}
/// Celle ou le bus commence : le plus entre par le dessus, le moins par l'arriere, et sa puce bat la mesure.
pub fn carte_horloge() -> Plan {
    let mut p = carte("Horloge et courant", textes::HORLOGE, "");
    p.vider(|q| q[2] < 8 && fil_du_bus(q) && !(q[1] == 1 && q[0] <= 8 && q[2] == 7));
    p.remplir(massif("cuivre"), |q| match q {
        [2..=4, 1, 6] | [3, 1..=15, 6] | [3..=8, 15, 6] | [7..=8, 15, 7] => true,
        [6..=15, 1, 6] | [15, 1..=8, 6] | [15, 8, 7] => true,
        _ => false,
    });
    p
}
/// Celle ou il finit : cinq bornes pour le dehors, une par face libre.
pub fn carte_portes() -> Plan {
    let mut p = Plan::nouveau("Portes du dehors");
    p.remplir(imprime(), |q| q[2] == 8 && ((2..14).contains(&q[0]) && (2..15).contains(&q[1]) || q[0] == 13 && q[1] == 1));
    p.remplir(fil("cuivre", 2000), |q| fil_du_bus(q) && q[2] < 9);
    p.remplir(massif("cuivre"), |q| match q {
        // Devant, au bout, dessus, dessous, derriere : dans l'ordre ou elles touchent la plaque.
        [0..=2, 14, 9] | [0, 8..=14, 9] | [0, 8, 7..=8] => true,
        [4, 14, 9..=13] | [4, 8..=14, 13] | [4..=7, 8, 13] | [7, 8, 14..=15] => true,
        [6, 14..=15, 9] | [7..=8, 15, 7..=9] => true,
        [10, 14, 9] | [10, 0..=14, 10] | [7..=9, 0, 10] | [7, 0, 7..=9] => true,
        [12, 14, 9..=11] | [13..=15, 14, 11] | [15, 8..=13, 11] | [15, 8, 7..=10] => true,
        _ => false,
    });
    p.remplir(grave("silicium_p_leger", TRAIT), |q| q == [1, 10, 8]);
    avec(&mut p, textes::PORTS, "");
    p
}
fn face_de_chene(p: &mut Plan, vitre: std::ops::Range<usize>) {
    p.remplir(massif("chene"), |q| q[0] == 0 && !vitre.contains(&q[1]));
}
/// Un ecran d'ambre, trois de haut pour quatre de large, et sa memoire dans la vitre.
pub fn carte_ecran() -> Plan {
    let mut p = carte("Écran d'ambre", textes::ECRAN, "");
    p.remplir(grave("verre", TRAIT), |q| q[0] == 0 && (3..15).contains(&q[1]));
    face_de_chene(&mut p, 3..15);
    p
}
/// Soixante-quatre touches sous une vitre : le doigt change la charge de celle qu'il touche.
pub fn carte_clavier() -> Plan {
    let mut p = carte("Clavier", textes::CLAVIER, "");
    p.remplir(grave("verre", TRAIT), |q| q[0] == 0 && (6..10).contains(&q[1]));
    face_de_chene(&mut p, 6..10);
    p
}
pub fn processeur() -> Plan {
    carte("Processeur", textes::PROCESSEUR, "")
}
pub fn memoire_vive() -> Plan {
    carte("Mémoire vive", textes::VIVE, "")
}
pub fn memoire_morte() -> Plan {
    carte("Mémoire morte", textes::MORTE, textes::SYSTEME)
}
pub fn cartouche() -> Plan {
    carte("Cartouche", textes::DURABLE, "")
}

/// Les cartes d'un ordinateur entier, dans l'ordre ou elles se posent, de la gauche vers la droite.
pub fn ordinateur() -> Vec<Plan> {
    vec![carte_horloge(), processeur(), memoire_morte(), memoire_vive(), cartouche(), carte_ecran(), carte_clavier(), carte_portes()]
}

/// La plus simple des puces : un battement lent, un bit qui se retourne, une broche.
pub fn puce_a_clignoter() -> Plan {
    let mut p = Plan::nouveau("Puce à clignoter");
    p.remplir(massif("porcelaine"), |q| q.iter().all(|x| dans(*x, 6, 11)));
    // Le plus par l'ouest, le moins par l'est, la sortie par le haut.
    p.remplir(massif("cuivre"), |q| q[1] == 8 && q[2] == 8 || q[0] == 8 && q[2] == 8 && q[1] > 8);
    p.remplir(massif("cuivre"), |q| dans(q[2], 7, 9) && (dans(q[1], 7, 9) && !dans(q[0], 5, 12) || dans(q[0], 7, 9) && q[1] > 11));
    p.remplir(grave("silicium_p_leger", TRAIT), |q| q == [8, 8, 8]);
    avec(&mut p, textes::CLIGNOTANT, "");
    p
}
/// Elle, sa pile et une ampoule.
pub fn clignotant_grave() -> Cablage {
    let mut m = Cablage::default();
    let debout = vers(&[(0, 2)]);
    m.pose([0, 0, 0], puce_a_clignoter(), 0).pose([0, 1, 0], ampoule("Petite ampoule", 2, 60), debout);
    m.fil(&[[-1, 0, 0], [-2, 0, 0], [-2, 0, 2]]).pile([-1, 0, 2], 1, 12.0).fil(&[[0, 0, 2], [1, 0, 2], [1, 0, 0], [1, 2, 0], [0, 2, 0]]);
    m
}

/// L'ordinateur et ce qui le fait vivre : une pile, un haut-parleur que son programme fait chanter, une lampe au bout de sa premiere sortie.
/// Les cartes se suivent vers le sud, l'ecran regarde l'ouest.
pub fn bureau() -> Cablage {
    let mut m = Cablage::default();
    for (k, p) in ordinateur().into_iter().enumerate() {
        m.pose([0, 0, k as i32], p, 0);
    }
    let debout = vers(&[(0, 2)]);
    m.pile([0, 1, 0], 3, 12.0).fil(&[[0, 2, 0], [1, 2, 0], [1, 0, 0]]).fil(&[[1, 2, 0], [1, 2, 7], [0, 2, 7]]);
    m.pose([0, 1, 7], haut_parleur(1000), vers(&[(4, 2), (2, 1)])).pose([1, 1, 7], ampoule("Petite ampoule", 2, 60), debout).fil(&[[1, 0, 7]]);
    m
}
