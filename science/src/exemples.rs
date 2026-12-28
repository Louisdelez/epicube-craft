//! Des plans tout faits, pour commencer. Le noyau ne les connait pas : un joueur peut dessiner les memes, case par case.
use crate::matieres::rang as mat;
use crate::plan::*;

fn m(mot: &str) -> u8 {
    mat(mot).unwrap_or_else(|| panic!("matiere inconnue : {mot}"))
}
pub fn massif(mot: &str) -> Corps {
    Corps::massif(m(mot))
}
/// Un fil de `um` micrometres.
pub fn fil(mot: &str, um: u16) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Fil, mesure: um, axe: 0 }
}
/// Un bobinage autour de l'axe de cette face.
pub fn bobinage(mot: &str, um: u16, face: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Bobine, mesure: um, axe: face }
}
/// Un aimant, le nord vers cette face.
pub fn aimant(mot: &str, face: u8) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Aimant, mesure: 0, axe: face }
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
    p.remplir(massif("silicium_n"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && dans(q[0], 8, 10));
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

pub fn tous() -> Vec<Plan> {
    vec![
        cable("Câble droit", &[0, 1]), cable("Câble coudé", &[0, 4]), cable("Câble montant", &[0, 2]), cable("Croix de câbles", &[0, 1, 2, 3, 4, 5]), pile_volta(),
        ampoule("Ampoule 120 V", 8, 45), ampoule("Petite ampoule", 2, 60), interrupteur(true), interrupteur(false), rechaud(), diode(), induit(), collecteur(), balai(), bloc_aimant(), rotor_aimante(),
        bobine_fixe(1000), helice(), support(),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn chaque_plan_peut_exister() {
        for p in super::tous() {
            let a = crate::analyse::Analyse::de(&p).unwrap_or_else(|e| panic!("{} : {e}", p.nom));
            assert!(a.avis.is_empty(), "{} : {:?}", p.nom, a.avis);
            assert!(a.masse > 0.1 && a.masse < 9000.0, "{} : {} kg", p.nom, a.masse);
        }
    }
}
