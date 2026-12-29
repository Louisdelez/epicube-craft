//! Des fours, des creusets et des bacs a electrolyse tout faits. Rien que des briques et des trous : le noyau ne sait pas qu'il s'agit de fours.
use super::*;

/// Un fut de briques, creux de `creux` cases de cote sur toute sa hauteur ; `fond` : ferme en bas.
fn briques(nom: &str, creux: usize, fond: bool) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif("brique"), |_| true);
    let a = (16 - creux) / 2;
    p.vider(|q| dans(q[0], a, a + creux) && dans(q[2], a, a + creux) && (!fond || q[1] > 1));
    p
}

/// Un etage de four, ouvert en haut et en bas : on en empile, et plus c'est haut, plus il tire.
pub fn fut() -> Plan {
    briques("Fût de four", 6, false)
}
/// Le bas d'un four qui tire tout seul : un event sur chaque cote, deux cases au-dessus du fond ; plus bas, le metal fondu reste.
pub fn bas_a_events() -> Plan {
    let mut p = briques("Bas de four à évents", 6, true);
    p.vider(|q| dans(q[1], 4, 7) && (dans(q[2], 6, 9) || dans(q[0], 6, 9)));
    p
}
/// Le bas d'un four qu'on souffle : une seule tuyere, sur sa face -X, ou se raccorde un tuyau.
pub fn bas_a_tuyere() -> Plan {
    let mut p = briques("Bas de four à tuyère", 6, true);
    p.vider(|q| q[0] < 6 && dans(q[1], 6, 8) && dans(q[2], 7, 9));
    p
}
/// Un soufflet a piston : une caisse de pin, un plateau de chene que pousse une came, l'air entre et sort par la face +Z. A chaque
/// coup, cent soixante-dix litres.
pub fn soufflet() -> Plan {
    let mut p = Plan::nouveau("Soufflet à piston");
    p.remplir(massif("pin"), |_| true);
    p.vider(|q| dans(q[0], 1, 15) && dans(q[2], 1, 11) && q[1] < 15);
    p.vider(|q| dans(q[0], 6, 10) && (dans(q[2], 11, 14) && dans(q[1], 13, 15) || dans(q[2], 12, 14) && dans(q[1], 6, 15) || q[2] >= 14 && dans(q[1], 6, 10)));
    p.remplir(coulisse("chene", 100, 1), |q| dans(q[0], 1, 15) && dans(q[2], 1, 11) && dans(q[1], 10, 12) || dans(q[0], 6, 10) && dans(q[2], 6, 10) && q[1] < 10);
    p
}
/// Un clapet a air : une large planche legere sur son siege ; l'air monte et ne redescend pas.
pub fn clapet_a_air() -> Plan {
    let mut p = Plan::nouveau("Clapet à air");
    p.remplir(massif("pin"), |q| dans(q[0], 1, 15) && dans(q[2], 1, 15));
    let carre = |q: [usize; 3], a: usize| dans(q[0], a, 16 - a) && dans(q[2], a, 16 - a);
    p.vider(|q| carre(q, 6) || carre(q, 4) && dans(q[1], 2, 5) || carre(q, 2) && dans(q[1], 5, 12));
    p.remplir(massif("pin"), |q| q[1] == 9 && dans(q[0], 2, 14) && (q[2] == 4 || q[2] == 11));
    p.remplir(coulisse("pin", 1000, 1), |q| q[1] == 5 && carre(q, 3));
    p
}
/// Un creuset perce au fond : ce qui fond coule dessous, les morceaux restent.
pub fn creuset() -> Plan {
    let mut p = briques("Creuset percé", 10, true);
    p.remplir(massif("brique"), |q| q[1] < 3);
    p.vider(|q| dans(q[0], 7, 9) && dans(q[2], 7, 9));
    p
}
/// Un moule ouvert, long comme un lingot.
pub fn moule() -> Plan {
    let mut p = Plan::nouveau("Moule à lingot");
    p.remplir(massif("brique"), |q| q[1] < 8);
    p.vider(|q| dans(q[0], 4, 12) && dans(q[2], 2, 14) && q[1] > 3);
    p
}
/// Un four a reverbere, en deux pieces : le feu souffle par la face -X, et ses flammes passent par +X...
pub fn chauffe() -> Plan {
    let mut p = briques("Chauffe de réverbère", 8, true);
    p.remplir(massif("brique"), |q| q[1] > 13);
    p.vider(|q| q[0] < 6 && dans(q[1], 4, 6) && dans(q[2], 7, 9) || q[0] > 9 && dans(q[1], 10, 13) && dans(q[2], 5, 11));
    // La porte ou l'on jette le charbon.
    p.vider(|q| q[2] > 9 && dans(q[1], 10, 13) && dans(q[0], 6, 10));
    p
}
/// ... sur la sole, ou le metal ne touche pas le charbon ; un trou d'air du cote +X, une sortie en haut.
pub fn sole() -> Plan {
    let mut p = briques("Sole de réverbère", 10, true);
    p.remplir(massif("brique"), |q| q[1] > 13 && !(dans(q[0], 9, 13) && dans(q[2], 6, 10)));
    p.vider(|q| q[0] < 5 && dans(q[1], 10, 13) && dans(q[2], 5, 11) || q[0] > 9 && dans(q[1], 8, 10) && dans(q[2], 7, 9));
    p
}
/// Un four a chaux : large, et trois fois plus d'air.
pub fn bas_large() -> Plan {
    let mut p = briques("Bas de four à chaux", 8, true);
    p.vider(|q| dans(q[1], 2, 5) && (dans(q[2], 6, 9) || dans(q[0], 6, 9)));
    p
}
pub fn fut_large() -> Plan {
    briques("Fût large", 8, false)
}
/// Une meule a charbon de bois : presque pas d'air...
pub fn meule() -> Plan {
    let mut p = briques("Meule à charbon", 12, true);
    p.vider(|q| q[1] == 2 && q[2] == 7);
    p
}
/// ... et son dome, un trou de fumee au milieu.
pub fn dome() -> Plan {
    let mut p = briques("Dôme de meule", 12, false);
    p.remplir(massif("brique"), |q| q[1] > 13 && !(q[0] == 8 && q[2] == 8));
    p
}

/// Un bac de porcelaine ouvert, deux plaques qui y pendent, chacune menee dehors : le moins vers -X, le plus vers +X.
fn bac(nom: &str, paroi: &str, moins: &str, plus: &str) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif(paroi), |_| true);
    p.vider(|q| dans(q[0], 1, 15) && q[1] > 0 && dans(q[2], 1, 15));
    for (mot, x, a, b) in [(moins, 3, 0, 3), (plus, 12, 13, 16)] {
        p.remplir(massif(mot), |q| q[0] == x && dans(q[1], 3, 15) && dans(q[2], 2, 14) || dans(q[0], a, b) && q[1] == 13 && dans(q[2], 7, 9));
    }
    p
}
/// Pour l'eau rendue conductrice par la soude, ou la saumure.
pub fn bac_a_eau() -> Plan {
    bac("Bac d'électrolyse", "porcelaine", "nickel", "nickel")
}
/// Pour affiner : la cathode pend haut ; l'anode de graphite descend dans le metal brut pose au fond.
pub fn bac_d_affinage() -> Plan {
    let mut p = bac("Bac d'affinage", "porcelaine", "cuivre", "graphite");
    p.vider(|q| q[0] == 3 && dans(q[1], 1, 6) && dans(q[2], 1, 15));
    p.remplir(massif("graphite"), |q| q[0] == 12 && dans(q[1], 1, 3) && dans(q[2], 2, 14));
    p
}
/// Pour l'aluminium : au fond, une dalle de graphite qui est la cathode ; a une case du bain, un bloc de graphite, l'anode.
pub fn bac_a_aluminium() -> Plan {
    let mut p = Plan::nouveau("Bac à aluminium");
    p.remplir(massif("brique"), |_| true);
    p.vider(|q| dans(q[0], 2, 14) && q[1] > 3 && dans(q[2], 2, 14));
    p.remplir(massif("graphite"), |q| dans(q[0], 2, 14) && dans(q[1], 2, 4) && dans(q[2], 2, 14) || q[0] < 2 && dans(q[1], 2, 4) && dans(q[2], 6, 10));
    p.remplir(massif("graphite"), |q| dans(q[0], 3, 13) && dans(q[1], 5, 12) && dans(q[2], 3, 13) || q[0] > 12 && dans(q[1], 10, 12) && dans(q[2], 6, 10));
    p
}
pub fn couvercle() -> Plan {
    let mut p = Plan::nouveau("Couvercle");
    p.remplir(massif("brique"), |q| q[1] < 3 && !(dans(q[0], 6, 10) && dans(q[2], 6, 10)));
    p
}

/// Un bas fourneau qui tire tout seul : `n` futs sur un bas a events. Il lui faut un lit mince, et de la hauteur au-dessus.
pub fn bas_fourneau(n: i32) -> Montage {
    std::iter::once(([0, 0, 0], bas_a_events(), 0)).chain((1..=n).map(|y| ([0, y, 0], fut(), 0))).collect()
}
/// Une soufflerie : la came et son volant, le soufflet, un clapet qui laisse entrer l'air, un qui le laisse sortir en haut, par +X
/// de (0, 3, 1). Ce qui fait tourner l'arbre (un moulin, un moteur, une machine a vapeur) reste a choisir.
pub fn soufflerie() -> Montage {
    vec![
        ([0, 0, 0], came(), 0), ([0, 0, -1], volant(), 0), ([0, 0, -2], palier(), 0),
        ([0, 1, 0], soufflet(), 0), ([0, 1, 1], tuyau("Té", &[0, 2, 3]), vers(&[(0, 5), (2, 2)])), ([0, 0, 1], clapet_a_air(), 0), ([0, 2, 1], clapet_a_air(), 0),
        ([0, 3, 1], tuyau("Tuyau coudé", &[0, 2]), vers(&[(0, 0), (2, 3)])),
    ]
}
/// Un bas fourneau souffle, de `n` futs ; son bas est en (2, 3, 1).
pub fn four_souffle(n: i32) -> Montage {
    let mut l = soufflerie();
    l.push(([1, 3, 1], tuyau("Tuyau droit", &[0, 1]), 0));
    l.push(([2, 3, 1], bas_a_tuyere(), 0));
    l.extend((1..=n).map(|y| ([2, 3 + y, 1], fut(), 0)));
    l
}
pub fn four_a_chaux() -> Montage {
    vec![([0, 0, 0], bas_large(), 0), ([0, 1, 0], fut_large(), 0), ([0, 2, 0], fut_large(), 0)]
}
pub fn reverbere() -> Montage {
    let mut l = vec![([0, 0, 0], chauffe(), 0), ([1, 0, 0], sole(), 0)];
    l.extend((1..4).map(|y| ([1, y, 0], fut(), 0)));
    l
}
pub fn coulee() -> Montage {
    vec![([0, 0, 0], moule(), 0), ([0, 1, 0], creuset(), 0)]
}

pub fn fours() -> Vec<Plan> {
    vec![fut(), bas_a_events(), bas_a_tuyere(), soufflet(), clapet_a_air(), creuset(), moule(), chauffe(), sole(), bas_large(), fut_large(), meule(), dome(), bac_a_eau(), bac_d_affinage(), bac_a_aluminium(), couvercle()]
}
