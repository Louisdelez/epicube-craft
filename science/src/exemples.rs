//! Des plans tout faits, pour commencer. Le noyau ne les connait pas : un joueur peut dessiner les memes, case par case.
use crate::geometrie::{tour, tourne_i, FACES, P3};
use crate::matieres::rang as mat;
use crate::plan::*;

mod electronique;
mod fours;
mod informatique;
mod vehicules;
pub use electronique::*;
pub use fours::*;
pub use informatique::*;
pub use vehicules::*;

fn m(mot: &str) -> u8 {
    mat(mot).unwrap_or_else(|| panic!("matiere inconnue : {mot}"))
}
pub fn massif(mot: &str) -> Corps {
    Corps::massif(m(mot))
}
/// Un fil de `um` micrometres.
pub fn fil(mot: &str, um: u16) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Fil, mesure: um, axe: 0, taille: (0, 0) }
}
/// Un bobinage autour de l'axe de cette face.
pub fn bobinage(mot: &str, um: u16, face: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Bobine, mesure: um, axe: face, taille: (0, 0) }
}
/// Un aimant, le nord vers cette face.
pub fn aimant(mot: &str, face: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Aimant, mesure: 0, axe: face, taille: (0, 0) }
}

/// Ce qui coulisse le long de l'axe `k`, avec ce jeu en micrometres.
pub fn coulisse(mot: &str, jeu: u16, k: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Coulisse, mesure: jeu, axe: 2 * k, taille: (0, 0) }
}
/// Perce d'un trou rond de `um` micrometres le long de l'axe `k`.
pub fn perce(mot: &str, um: u16, k: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Perce, mesure: um, axe: 2 * k, taille: (0, 0) }
}

/// La distance d'une case a l'axe `k` du bloc, en cases.
fn d(p: [usize; 3], k: usize) -> f64 {
    let c = p.map(|x| x as f64 - 7.5);
    (c[(k + 1) % 3].powi(2) + c[(k + 2) % 3].powi(2)).sqrt()
}
fn dans(x: usize, a: usize, b: usize) -> bool {
    (a..b).contains(&x)
}

/// Un cable de cuivre gaine de caoutchouc, du milieu vers chacune de ces faces.
pub fn cable(nom: &str, faces: &[usize]) -> Plan {
    let mut p = Plan::nouveau(nom);
    let bras = |q: [usize; 3], l: usize| {
        let (a, b) = (8 - l, 8 + l);
        faces.iter().any(|f| {
            let k = f / 2;
            let long = if f % 2 == 0 { q[k] >= a } else { q[k] < b };
            long && (0..3).filter(|j| *j != k).all(|j| dans(q[j], a, b))
        })
    };
    p.remplir(massif("caoutchouc"), |q| bras(q, 2));
    p.remplir(massif("cuivre"), |q| bras(q, 1));
    p
}

/// La pile de Volta : du zinc, de l'acide, du cuivre, dans un bac de verre ouvert en haut. Le plus est au cuivre (+X).
pub fn pile_volta() -> Plan {
    let mut p = Plan::nouveau("Pile de Volta");
    p.remplir(massif("verre"), |q| q[1] == 0 || q[2] == 0 || q[2] == 15);
    p.remplir(massif("acide"), |q| q[1] > 0 && q[1] < 14 && dans(q[2], 1, 15));
    p.remplir(massif("zinc"), |q| q[0] < 2);
    p.remplir(massif("cuivre"), |q| q[0] >= 14);
    p
}

/// Une ampoule : un filament de tungstene de `long` cases et `um` micrometres, dans le vide, entre deux plots de cuivre (-X et +X).
pub fn ampoule(nom: &str, long: usize, um: u16) -> Plan {
    let mut p = Plan::nouveau(nom);
    let r = |q: [usize; 3]| q.iter().map(|x| (*x as f64 - 7.5).powi(2)).sum::<f64>().sqrt();
    p.remplir(massif("verre"), |q| r(q) < 7.0);
    p.remplir(massif("vide"), |q| r(q) < 5.8);
    p.remplir(massif("cuivre"), |q| q[1] == 8 && q[2] == 8);
    let a = 8 - long / 2;
    p.remplir(fil("tungstene", um), |q| q[1] == 8 && q[2] == 8 && dans(q[0], a, a + long));
    p
}

/// L'induit d'un moteur, d'axe Z : un bobinage de gros fil autour d'un noyau de fer couche sur X, et deux plots sur la face +Z.
pub fn induit() -> Plan {
    let mut p = Plan::nouveau("Induit");
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    p.remplir(bobinage("cuivre", 20_000, 0), |q| dans(q[0], 6, 10) && dans(q[1], 4, 12) && dans(q[2], 4, 12));
    p.remplir(massif("fer"), |q| dans(q[0], 3, 13) && dans(q[1], 6, 10) && dans(q[2], 6, 10));
    p.remplir(massif("cuivre"), |q| (q[0] == 6 || q[0] == 9) && dans(q[1], 7, 9) && q[2] >= 12);
    p.remplir(massif("cuivre"), |q| (q[0] == 5 || q[0] == 10) && dans(q[1], 7, 9) && q[2] >= 14);
    p.liaisons[5] = Liaison::Pivot;
    p
}

/// Le collecteur : deux demi-coquilles de cuivre sur du chene, d'axe Z.
pub fn collecteur() -> Plan {
    let mut p = Plan::nouveau("Collecteur");
    p.remplir(massif("chene"), |q| d(q, 2) < 7.6 && q[2] < 15 || d(q, 2) < 2.2);
    p.remplir(massif("cuivre"), |q| d(q, 2) < 7.6 && q[2] < 14 && !dans(q[0], 7, 9) && (d(q, 2) > 5.5 || (q[2] < 2 && d(q, 2) > 2.2)));
    p.liaisons[4] = Liaison::Pivot;
    p
}

/// Un balai de graphite qui frotte par sa face -Y, et sort par +Y.
pub fn balai() -> Plan {
    let mut p = Plan::nouveau("Balai");
    p.remplir(massif("porcelaine"), |q| dans(q[0], 5, 11) && dans(q[2], 5, 11) && q[1] > 1);
    // Quatre cases de large : il ne quitte jamais les lames, et court-circuite la bobine le temps d'en changer.
    p.remplir(massif("graphite"), |q| dans(q[0], 6, 10) && dans(q[2], 6, 10) && q[1] < 8);
    p.remplir(massif("cuivre"), |q| dans(q[0], 7, 9) && dans(q[2], 7, 9) && q[1] >= 8);
    p.liaisons[3] = Liaison::Libre;
    p
}

pub fn bloc_aimant() -> Plan {
    let mut p = Plan::nouveau("Aimant néodyme");
    p.remplir(aimant("neodyme", 0), |q| dans(q[1], 2, 14) && dans(q[2], 2, 14));
    p
}

/// Un rotor aimante, d'axe Z.
pub fn rotor_aimante() -> Plan {
    let mut p = Plan::nouveau("Rotor aimanté");
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    p.remplir(aimant("neodyme", 0), |q| d(q, 2) < 6.5 && dans(q[2], 3, 13));
    p.liaisons[4] = Liaison::Pivot;
    p.liaisons[5] = Liaison::Pivot;
    p
}

/// Une bobine d'axe X, un noyau de fer, ses deux bouts sortis sur -Z et +Z.
pub fn bobine_fixe(um: u16) -> Plan {
    let mut p = Plan::nouveau("Bobine");
    p.remplir(bobinage("cuivre", um, 0), |q| dans(q[0], 1, 13) && d(q, 0) < 6.6);
    p.remplir(massif("fer"), |q| q[0] < 14 && d(q, 0) < 3.6);
    p.remplir(massif("cuivre"), |q| q[0] == 6 && dans(q[1], 7, 9) && (q[2] == 0 || q[2] == 15));
    p.remplir(massif("cuivre"), |q| q[0] == 6 && dans(q[1], 7, 9) && (q[2] == 1 || q[2] == 14));
    p
}

/// Une helice de bois de quatre pales inclinees, d'axe Z.
pub fn helice() -> Plan {
    let mut p = Plan::nouveau("Hélice");
    p.remplir(massif("pin"), |q| {
        let (x, y, z) = (q[0] as f64 - 7.5, q[1] as f64 - 7.5, q[2] as f64 - 7.5);
        // Chaque pale est une planche penchee, le long de x ou de y.
        let pale = |le_long: f64, travers: f64, sens: f64| le_long.abs() > 1.0 && (travers * sens * le_long.signum() - z).abs() < 0.9 && travers.abs() < 3.0;
        d(q, 2) < 7.4 && (pale(x, y, 1.0) || pale(y, x, -1.0))
    });
    p.remplir(massif("chene"), |q| d(q, 2) < 2.2);
    p.liaisons[5] = Liaison::Pivot;
    p
}

/// Un bout d'aile de moulin, le long de X : une vergue de chene et sa toile penchee. On en met bout a bout.
pub fn voile() -> Plan {
    let mut p = Plan::nouveau("Voile de moulin");
    p.remplir(massif("coton"), |q| {
        let (y, z) = (q[1] as f64 - 7.5, q[2] as f64 - 7.5);
        (z - y / 3.0).abs() < 0.6
    });
    p.remplir(massif("chene"), |q| dans(q[1], 7, 9) && dans(q[2], 6, 10));
    for f in 2..6 {
        p.liaisons[f] = Liaison::Libre;
    }
    p
}
/// Le moyeu d'un moulin : l'arbre d'axe Z, et la croix qui porte les voiles.
pub fn moyeu() -> Plan {
    let mut p = Plan::nouveau("Moyeu");
    p.remplir(massif("chene"), |q| d(q, 2) < 3.2 || dans(q[2], 6, 10) && (dans(q[0], 7, 9) || dans(q[1], 7, 9)));
    p.liaisons[5] = Liaison::Pivot;
    p
}
/// Une roue de turbine d'acier, d'axe Z : quatre larges pales couchees, qui avancent d'un quand elles tournent de deux, au ras
/// du tuyau.
pub fn turbine() -> Plan {
    let mut p = Plan::nouveau("Roue de turbine");
    p.remplir(massif("acier"), |q| {
        let (x, y, z) = (q[0] as f64 - 7.5, q[1] as f64 - 7.5, q[2] as f64 - 7.5);
        let pale = |le_long: f64, travers: f64, sens: f64| le_long.abs() > 1.0 && (0.5 * travers * sens * le_long.signum() - z).abs() < 0.9 && travers.abs() < 5f64.min(0.95 * le_long.abs());
        d(q, 2) < 7.6 && (pale(x, y, 1.0) || pale(y, x, -1.0))
    });
    p.remplir(massif("acier"), |q| d(q, 2) < 2.2);
    tourne_librement(p)
}

/// Un support de chene, qui tient un palier.
pub fn support() -> Plan {
    let mut p = Plan::nouveau("Support");
    p.remplir(massif("chene"), |q| dans(q[0], 4, 12) && dans(q[2], 5, 11) || q[1] < 2);
    p.remplir(massif("chene"), |q| dans(q[0], 6, 10) && dans(q[1], 6, 10));
    p
}

/// Une resistance chauffante de nichrome entre -X et +X, sur de la porcelaine.
pub fn rechaud() -> Plan {
    let mut p = Plan::nouveau("Réchaud");
    p.remplir(massif("porcelaine"), |q| q[1] < 8);
    p.remplir(massif("cuivre"), |q| q[1] == 8 && q[2] == 8 && (q[0] < 2 || q[0] >= 14));
    p.remplir(fil("nichrome", 1000), |q| q[1] == 8 && q[2] == 8 && dans(q[0], 2, 14));
    p
}

/// Une diode de silicium entre -X (P) et +X (N).
pub fn diode() -> Plan {
    let mut p = Plan::nouveau("Diode");
    p.remplir(massif("porcelaine"), |q| dans(q[1], 5, 11) && dans(q[2], 5, 11) && dans(q[0], 2, 14));
    p.remplir(massif("cuivre"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9));
    p.remplir(massif("silicium_p"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && dans(q[0], 6, 8));
    // Le cote peu dope tient la tension a l'envers, trois cents volts.
    p.remplir(massif("silicium_n_leger"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && q[0] == 8);
    p.remplir(massif("silicium_n"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && q[0] == 9);
    p
}

/// Un interrupteur ouvert ou ferme : un pont de cuivre entre -X et +X, ou un trou.
pub fn interrupteur(ferme: bool) -> Plan {
    let mut p = Plan::nouveau(if ferme { "Interrupteur fermé" } else { "Interrupteur ouvert" });
    p.remplir(massif("porcelaine"), |q| dans(q[1], 5, 8) && dans(q[2], 5, 11));
    p.remplir(massif("cuivre"), |q| q[1] == 8 && dans(q[2], 7, 9) && (ferme || !dans(q[0], 6, 10)));
    p.remplir(massif("cuivre"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && (q[0] < 2 || q[0] >= 14));
    p
}

/// Un tuyau d'acier : quatre cases de creux, du milieu vers chacune de ces faces.
pub fn tuyau(nom: &str, faces: &[usize]) -> Plan {
    let mut p = Plan::nouveau(nom);
    let bras = |q: [usize; 3], a: usize, b: usize| {
        faces.iter().any(|f| {
            let k = f / 2;
            (if f % 2 == 0 { q[k] >= a } else { q[k] < b }) && (0..3).filter(|j| *j != k).all(|j| dans(q[j], a, b))
        })
    };
    p.remplir(massif("acier"), |q| bras(q, 5, 11));
    p.vider(|q| bras(q, 6, 10));
    p
}

/// Une cuve d'acier ouverte en haut ; `sortie` : un trou de tuyau dans la face +X, au ras du fond.
pub fn cuve(nom: &str, sortie: bool) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif("acier"), |q| q[1] == 0 || [q[0], q[2]].iter().any(|x| *x == 0 || *x == 15));
    if sortie {
        // Le tuyau d'a cote passe au milieu : le fond de la cuve y monte.
        p.remplir(massif("acier"), |q| q[1] < 6);
        p.vider(|q| q[0] == 15 && dans(q[1], 6, 10) && dans(q[2], 6, 10));
    }
    p
}

/// Un foyer de brique, ouvert devant (+Z) et dessus : un lit de charbon, que l'on allume a la torche.
pub fn foyer() -> Plan {
    let mut p = Plan::nouveau("Foyer à charbon");
    p.remplir(massif("brique"), |q| q[1] < 2 || q[0] < 2 || q[0] > 13 || q[2] < 2);
    p.remplir(massif("charbon"), |q| dans(q[1], 2, 9) && dans(q[0], 2, 14) && dans(q[2], 2, 16));
    p
}

/// Une chaudiere ronde : de l'eau jusqu'au tiers, et la vapeur qui sort par la face -X.
pub fn chaudiere() -> Plan {
    let mut p = Plan::nouveau("Chaudière");
    p.remplir(massif("acier"), |q| d(q, 1) < 7.8);
    p.remplir(massif("acier"), |q| q[0] < 4 && dans(q[1], 5, 11) && dans(q[2], 5, 11));
    p.vider(|q| d(q, 1) < 6.8 && dans(q[1], 1, 15));
    p.vider(|q| q[0] < 4 && dans(q[1], 6, 10) && dans(q[2], 6, 10));
    p.remplir(massif("eau"), |q| d(q, 1) < 6.8 && dans(q[1], 1, 5));
    p
}

/// Un cylindre debout, ferme en haut : le piston et sa tige qui descend vers la came. Le fluide entre et sort par la face +Z.
pub fn cylindre() -> Plan {
    let mut p = Plan::nouveau("Cylindre et piston");
    p.remplir(massif("acier"), |q| dans(q[0], 3, 13) && q[2] >= 3);
    p.vider(|q| dans(q[0], 5, 11) && dans(q[2], 5, 11) && q[1] < 15);
    // Du haut du cylindre au milieu de la face : un tuyau s'y raccorde.
    p.vider(|q| dans(q[0], 6, 10) && (dans(q[2], 11, 14) && dans(q[1], 13, 15) || dans(q[2], 12, 14) && dans(q[1], 6, 15) || q[2] >= 14 && dans(q[1], 6, 10)));
    p.remplir(coulisse("acier", 50, 1), |q| dans(q[0], 5, 11) && dans(q[2], 5, 11) && dans(q[1], 10, 13));
    p.remplir(coulisse("acier", 50, 1), |q| dans(q[0], 6, 10) && dans(q[2], 6, 10) && q[1] < 10);
    p
}

/// Le tiroir d'une machine a vapeur : une tige a gorge, qui joint le cylindre (-Z) a la vapeur (+X) quand elle monte, a l'air
/// (-X) quand elle descend.
pub fn tiroir() -> Plan {
    let mut p = Plan::nouveau("Tiroir");
    p.remplir(massif("acier"), |q| dans(q[0], 3, 13) && q[2] < 13);
    p.remplir(massif("acier"), |q| q[0] >= 13 && dans(q[1], 5, 12) && dans(q[2], 5, 11));
    p.remplir(massif("acier"), |q| q[0] < 3 && q[1] < 4 && dans(q[2], 6, 10));
    // Le canal du cylindre, la vapeur, l'echappement.
    p.vider(|q| dans(q[0], 6, 10) && (q[2] < 3 && dans(q[1], 5, 10) || q[2] < 6 && dans(q[1], 5, 7)));
    p.vider(|q| dans(q[0], 10, 14) && dans(q[1], 9, 11) && dans(q[2], 6, 10) || q[0] >= 13 && dans(q[1], 6, 11) && dans(q[2], 6, 10));
    p.vider(|q| q[0] < 6 && dans(q[1], 1, 3) && dans(q[2], 7, 9));
    p.remplir(coulisse("acier", 50, 1), |q| dans(q[0], 6, 10) && dans(q[2], 6, 10));
    p.vider(|q| dans(q[0], 6, 10) && dans(q[2], 6, 10) && dans(q[1], 6, 11));
    p.remplir(coulisse("acier", 50, 1), |q| dans(q[0], 7, 9) && dans(q[2], 7, 9) && dans(q[1], 6, 11));
    p
}

fn tourne_librement(mut p: Plan) -> Plan {
    for f in 0..4 {
        p.liaisons[f] = Liaison::Libre;
    }
    p
}
/// Un disque excentre sur un arbre d'axe Z : il monte et descend de cinq cases ce qui s'y pose.
pub fn came() -> Plan {
    let mut p = Plan::nouveau("Came");
    p.remplir(massif("acier"), |q| d(q, 2) < 2.2);
    p.remplir(massif("acier"), |q| (q[0] as f64 - 7.5).hypot(q[1] as f64 - 10.0) < 5.5 && dans(q[2], 6, 10));
    // Le contrepoids : il porte le disque et ce qui s'y pose.
    p.remplir(massif("acier"), |q| d(q, 2) < 7.6 && q[1] < 5 && (dans(q[2], 1, 5) || dans(q[2], 11, 15)));
    p.remplir(massif("acier"), |q| dans(q[0], 6, 10) && q[1] < 8 && (dans(q[2], 1, 5) || dans(q[2], 11, 15)));
    tourne_librement(p)
}
/// Un volant : un lourd disque d'acier, d'axe Z.
pub fn volant() -> Plan {
    let mut p = Plan::nouveau("Volant");
    p.remplir(massif("acier"), |q| d(q, 2) < 2.2 || d(q, 2) < 7.6 && dans(q[2], 3, 13));
    tourne_librement(p)
}
pub fn arbre() -> Plan {
    let mut p = Plan::nouveau("Arbre");
    p.remplir(massif("acier"), |q| d(q, 2) < 2.2);
    tourne_librement(p)
}
/// Un palier d'acier : ce qui touche ses faces -Z et +Z y tourne.
pub fn palier() -> Plan {
    let mut p = Plan::nouveau("Palier");
    p.remplir(massif("acier"), |q| q[1] < 2 && dans(q[2], 3, 13) || dans(q[0], 5, 11) && q[1] < 11 && dans(q[2], 5, 11) || d(q, 2) < 2.2);
    p.liaisons[4] = Liaison::Pivot;
    p.liaisons[5] = Liaison::Pivot;
    p
}

/// Un clapet : ce qui monte souleve la pastille, ce qui redescend la plaque sur son siege.
pub fn clapet() -> Plan {
    let mut p = Plan::nouveau("Clapet");
    p.remplir(massif("acier"), |q| dans(q[0], 5, 11) && dans(q[2], 5, 11));
    p.remplir(massif("acier"), |q| dans(q[0], 2, 14) && dans(q[2], 2, 14) && dans(q[1], 4, 13));
    p.vider(|q| dans(q[0], 3, 13) && dans(q[2], 3, 13) && dans(q[1], 7, 12));
    p.vider(|q| dans(q[0], 6, 10) && dans(q[2], 6, 10));
    p.remplir(massif("acier"), |q| q[1] == 10 && dans(q[0], 3, 13) && (q[2] == 5 || q[2] == 10));
    p.remplir(coulisse("aluminium", 1000, 1), |q| q[1] == 7 && dans(q[0], 5, 11) && dans(q[2], 5, 11));
    p
}

/// Un robinet sur un tuyau d'axe Z : une plaque qui glisse le long de X, et le frottement la tient.
pub fn robinet() -> Plan {
    let mut p = Plan::nouveau("Robinet");
    p.remplir(massif("acier"), |q| dans(q[0], 5, 11) && dans(q[1], 5, 11));
    p.remplir(massif("acier"), |q| dans(q[0], 1, 15) && dans(q[1], 4, 12) && dans(q[2], 5, 11));
    p.vider(|q| dans(q[0], 6, 10) && dans(q[1], 6, 10));
    p.vider(|q| dans(q[0], 6, 14) && dans(q[1], 6, 10) && dans(q[2], 7, 9));
    // L'air entre derriere la plaque : sans cet event, le vide la retiendrait.
    p.vider(|q| q[0] == 14 && dans(q[1], 7, 9) && dans(q[2], 7, 9));
    p.remplir(coulisse("laiton", 20, 0), |q| dans(q[0], 10, 14) && dans(q[1], 6, 10) && dans(q[2], 7, 9));
    p
}

/// L'orientation qui envoie ces faces de la piece vers ces faces du monde.
pub fn vers(l: &[(usize, usize)]) -> u8 {
    (0..24).find(|t| l.iter().all(|(a, b)| tourne_i(&tour(*t), FACES[*a]) == FACES[*b])).unwrap_or(0)
}
/// Des pieces posees ensemble : ou, laquelle, tournee comment.
pub type Montage = Vec<(P3, Plan, u8)>;

/// Une machine a vapeur a simple effet : la chaudiere, le tiroir et le cylindre au-dessus de leurs deux cames,
/// l'arbre et son volant entre deux paliers. On la lance a la main.
pub fn machine_a_vapeur() -> Montage {
    // La came du tiroir, un quart de tour en avance : elle pointe vers +X.
    let quart = vers(&[(2, 0), (4, 4)]);
    vec![
        ([0, 0, -1], palier(), 0), ([0, 0, 0], came(), 0), ([0, 0, 1], came(), quart), ([0, 0, 2], volant(), 0), ([0, 0, 3], palier(), 0),
        ([0, 1, 0], cylindre(), 0), ([0, 1, 1], tiroir(), 0), ([1, 1, 1], chaudiere(), 0),
    ]
}
/// Une pompe a piston : sa came et son volant, le cylindre, un clapet dessous qui laisse entrer, un dessus qui laisse sortir. Sa
/// prise d'eau descend en (0, -1, 1), et elle monte l'eau en haut de `haut` blocs de tuyau.
pub fn pompe(haut: i32) -> Montage {
    let (te, droit, debout) = (tuyau("Té", &[0, 2, 3]), tuyau("Tuyau droit", &[0, 1]), vers(&[(0, 2)]));
    let mut l = vec![
        ([0, 0, 0], came(), 0), ([0, 0, -1], volant(), 0), ([0, 0, -2], palier(), 0),
        ([0, 1, 0], cylindre(), 0), ([0, 1, 1], te, vers(&[(0, 5), (2, 2)])), ([0, 0, 1], clapet(), 0), ([0, -1, 1], droit.clone(), debout), ([0, 2, 1], clapet(), 0),
    ];
    l.extend((0..haut).map(|y| ([0, 3 + y, 1], droit.clone(), debout)));
    l
}

pub fn tous() -> Vec<Plan> {
    let mut l = vec![
        cable("Câble droit", &[0, 1]), cable("Câble coudé", &[0, 4]), cable("Câble montant", &[0, 2]), cable("Croix de câbles", &[0, 1, 2, 3, 4, 5]), pile_volta(),
        ampoule("Ampoule 120 V", 8, 45), ampoule("Petite ampoule", 2, 60), interrupteur(true), interrupteur(false), rechaud(), diode(), induit(), collecteur(), balai(), bloc_aimant(), rotor_aimante(),
        bobine_fixe(1000), helice(), support(),
        tuyau("Tuyau droit", &[0, 1]), tuyau("Tuyau coudé", &[0, 2]), tuyau("Té", &[0, 2, 3]), tuyau("Croix de tuyaux", &[0, 1, 2, 3, 4, 5]), cuve("Cuve", false), cuve("Cuve à sortie", true), robinet(), clapet(),
        foyer(), chaudiere(), cylindre(), tiroir(), came(), volant(), arbre(), palier(), moyeu(), voile(), turbine(),
    ];
    l.extend(fours());
    l.extend(electronique());
    l.push(puce_a_clignoter());
    l.extend(ordinateur());
    l.extend(vehicules().into_iter().filter(|p| !l.contains(p)).collect::<Vec<_>>());
    l
}

#[cfg(test)]
mod tests {
    #[test]
    fn chaque_plan_peut_exister() {
        for p in super::tous() {
            let a = crate::analyse::Analyse::de(&p).unwrap_or_else(|e| panic!("{} : {e}", p.nom));
            assert!(a.avis.is_empty(), "{} : {:?}", p.nom, a.avis);
            // (Un bout de toile ne pese presque rien.)
            let leger = if p.corps.iter().all(|c| c.toile()) { 0.002 } else { 0.1 };
            assert!(a.masse > leger && a.masse < 9000.0, "{} : {} kg", p.nom, a.masse);
        }
    }
}
