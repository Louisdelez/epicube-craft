//! Des plans d'electronique : rien que du silicium, des feuilles et des fils. Le noyau y lit seul ce qui amplifie, redresse ou garde
//! des charges.
use super::*;

/// Une couche mince : `um` micrometres.
pub fn feuille(mot: &str, um: u16) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Feuille, mesure: um, axe: 0, taille: (0, 0) }
}
/// Un film depose : `nm` nanometres.
pub fn film(mot: &str, nm: u16) -> Corps {
    Corps { matiere: m(mot), forme: Forme::Film, mesure: nm, axe: 0, taille: (0, 0) }
}
/// Le milieu d'une face, la ou arrivent les cables.
fn mi(a: usize, b: usize) -> bool {
    dans(a, 7, 9) && dans(b, 7, 9)
}

/// Un condensateur entre -X et +X : deux armatures de cuivre, et entre elles une feuille de ce dielectrique.
pub fn condensateur(nom: &str, dielectrique: Corps) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif("cuivre"), |q| mi(q[1], q[2]));
    p.remplir(massif("cuivre"), |q| (q[0] == 6 || q[0] == 8) && dans(q[1], 2, 14) && dans(q[2], 2, 14));
    p.remplir(dielectrique, |q| q[0] == 7);
    p
}
/// Le meme, a sept lames : une sur deux tient a chaque cote, l'une par le bas, l'autre par le haut.
pub fn condensateur_feuillete(nom: &str, dielectrique: Option<Corps>) -> Plan {
    let mut p = Plan::nouveau(nom);
    let large = |z: usize| dans(z, 1, 15);
    if let Some(c) = dielectrique {
        p.remplir(c, |q| dans(q[0], 1, 15) && dans(q[1], 2, 14) && large(q[2]));
    }
    p.remplir(massif("cuivre"), |q| large(q[2]) && (q[0] % 4 == 1 && dans(q[1], 1, 13) || q[0] % 4 == 3 && q[0] < 15 && dans(q[1], 3, 15)));
    p.remplir(massif("cuivre"), |q| large(q[2]) && (q[1] == 1 && dans(q[0], 1, 14) || q[1] == 14 && dans(q[0], 3, 15)));
    p.remplir(massif("cuivre"), |q| dans(q[2], 7, 9) && (q[0] == 0 && dans(q[1], 1, 9) || q[0] == 15 && dans(q[1], 7, 15)));
    p
}

/// Une resistance entre -X et +X : dix cases d'un fil de nichrome de `um` micrometres.
pub fn resistance(nom: &str, um: u16) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif("porcelaine"), |q| dans(q[1], 5, 11) && dans(q[2], 5, 11) && dans(q[0], 2, 14));
    p.remplir(massif("cuivre"), |q| mi(q[1], q[2]) && (q[0] < 3 || q[0] > 12));
    p.vider(|q| mi(q[1], q[2]) && dans(q[0], 3, 13));
    p.remplir(fil("nichrome", um), |q| q[1] == 7 && q[2] == 7 && dans(q[0], 3, 13));
    p
}

/// Un petit transistor : deux fils de silicium de part et d'autre d'une base de quatre microns. Collecteur en -X, moins dope pour tenir
/// dix-huit volts ; emetteur en +X ; base en +Y.
pub fn transistor(npn: bool) -> Plan {
    let mut p = Plan::nouveau(if npn { "Transistor NPN" } else { "Transistor PNP" });
    let (collecteur, base, prise, emetteur) = if npn { ("silicium_n_moyen", "silicium_p_moyen", "silicium_p", "silicium_n") } else { ("silicium_p_moyen", "silicium_n_moyen", "silicium_n", "silicium_p") };
    p.remplir(massif("porcelaine"), |q| dans(q[0], 4, 12) && dans(q[1], 5, 12) && dans(q[2], 5, 11));
    p.vider(|q| dans(q[0], 6, 9) && dans(q[1], 7, 11) && mi(7, q[2]));
    p.remplir(massif("cuivre"), |q| mi(q[1], q[2]) && (q[0] < 6 || q[0] > 8));
    p.remplir(massif("cuivre"), |q| mi(q[0], q[2]) && q[1] > 9);
    p.remplir(fil(collecteur, 500), |q| q[0] == 6 && q[1] == 7 && q[2] == 7);
    p.remplir(fil(emetteur, 500), |q| q[0] == 8 && q[1] == 7 && q[2] == 7);
    p.remplir(feuille(base, 4), |q| q[0] == 7 && dans(q[1], 7, 9) && q[2] == 7);
    p.remplir(massif(prise), |q| q[0] == 7 && q[1] == 9 && q[2] == 7);
    p
}

/// Un transistor pour les ondes : une base de deux microns et demi, que sa prise entoure de tous cotes. Le courant de la base n'a plus
/// a la traverser en long : elle suit des millions de tours par seconde.
pub fn transistor_rapide() -> Plan {
    let mut p = Plan::nouveau("Transistor rapide");
    p.remplir(massif("porcelaine"), |q| dans(q[0], 4, 12) && dans(q[1], 4, 12) && dans(q[2], 5, 11));
    p.vider(|q| (q[0] == 6 || q[0] == 8) && dans(q[1], 6, 9) && dans(q[2], 6, 9));
    p.remplir(massif("cuivre"), |q| mi(q[1], q[2]) && (q[0] < 6 || q[0] > 8));
    p.remplir(massif("cuivre"), |q| mi(q[0], q[2]) && q[1] > 9);
    p.remplir(fil("silicium_n_moyen", 500), |q| q == [6, 7, 7]);
    p.remplir(fil("silicium_n", 500), |q| q == [8, 7, 7]);
    p.remplir(massif("silicium_p"), |q| q[0] == 7 && dans(q[1], 6, 9) && dans(q[2], 6, 9) || q == [7, 9, 7]);
    p.remplir(Corps { matiere: m("silicium_p_moyen"), forme: Forme::Film, mesure: 2500, axe: 0, taille: (0, 0) }, |q| q == [7, 7, 7]);
    p
}

/// Un gros transistor NPN, pour des amperes : un collecteur peu dope qui tient la tension, une base de cinq microns, et un long
/// emetteur borde de deux prises de base.
pub fn transistor_de_puissance() -> Plan {
    let mut p = Plan::nouveau("Gros transistor");
    p.remplir(massif("porcelaine"), |q| dans(q[0], 7, 12) && dans(q[1], 1, 15) && dans(q[2], 4, 12));
    p.remplir(massif("cuivre"), |q| q[0] < 5 && mi(q[1], q[2]) || q[0] == 4 && dans(q[1], 2, 14) && dans(q[2], 5, 11));
    p.remplir(massif("silicium_n"), |q| q[0] == 5 && dans(q[1], 2, 14) && dans(q[2], 5, 11));
    p.remplir(massif("silicium_n_leger"), |q| q[0] == 6 && dans(q[1], 2, 14) && dans(q[2], 5, 11));
    p.remplir(feuille("silicium_p_moyen", 5), |q| q[0] == 7 && dans(q[1], 2, 14) && dans(q[2], 5, 11));
    p.remplir(massif("silicium_n"), |q| q[0] == 8 && dans(q[1], 2, 13) && dans(q[2], 7, 9));
    p.remplir(massif("silicium_p"), |q| q[0] == 8 && dans(q[1], 2, 14) && (q[2] == 5 || q[2] == 10));
    p.remplir(massif("cuivre"), |q| q[0] == 9 && dans(q[1], 2, 13) && dans(q[2], 7, 9) || q[0] > 9 && mi(q[1], q[2]));
    p.remplir(massif("cuivre"), |q| q[0] == 9 && dans(q[1], 2, 15) && (q[2] == 5 || q[2] == 10) || q[0] == 9 && q[1] == 14 && dans(q[2], 5, 11));
    p.remplir(massif("cuivre"), |q| q[1] == 14 && dans(q[0], 7, 10) && dans(q[2], 7, 9) || q[1] == 15 && mi(q[0], q[2]));
    p
}

/// Un transistor a grille : une lame de silicium peu dope entre deux zones de l'autre type, et une grille de cuivre au-dessus de
/// cinquante nanometres de silice. Drain en -X, source en +X (le corps y tient), grille en +Y.
pub fn transistor_a_grille(n: bool) -> Plan {
    let mut p = Plan::nouveau(if n { "Transistor à grille N" } else { "Transistor à grille P" });
    let (zone, corps, prise) = if n { ("silicium_n", "silicium_p_leger", "silicium_p") } else { ("silicium_p", "silicium_n_leger", "silicium_n") };
    p.remplir(massif("porcelaine"), |q| dans(q[0], 4, 12) && dans(q[1], 4, 12) && dans(q[2], 1, 15));
    let large = |z: usize| dans(z, 2, 14);
    p.remplir(massif("cuivre"), |q| q[0] < 7 && mi(q[1], q[2]) || q[0] == 6 && q[1] == 7 && large(q[2]));
    p.remplir(massif(zone), |q| (q[0] == 7 || q[0] == 9) && q[1] == 7 && large(q[2]));
    p.remplir(massif(corps), |q| q[0] == 8 && q[1] == 7 && large(q[2]));
    p.remplir(massif(prise), |q| q[0] == 8 && q[1] == 6 && large(q[2]));
    p.remplir(massif("cuivre"), |q| q[0] == 10 && dans(q[1], 5, 8) && large(q[2]) || dans(q[0], 8, 11) && q[1] == 5 && large(q[2]) || q[0] > 10 && mi(q[1], q[2]));
    p.remplir(film("silice", 50), |q| q[0] == 8 && q[1] == 8 && large(q[2]));
    p.remplir(massif("cuivre"), |q| q[0] == 8 && q[1] == 9 && large(q[2]) || q[1] > 9 && mi(q[0], q[2]));
    p
}

/// Une porte NON-OU dans un bloc : deux transistors qui tirent la meme sortie vers le bas. Entrees en -X et +X, sortie en +Z,
/// alimentation en +Y, masse en -Y.
pub fn porte_non_ou() -> Plan {
    let mut p = Plan::nouveau("Porte NON-OU");
    p.remplir(massif("porcelaine"), |q| dans(q[1], 1, 13) && dans(q[2], 5, 10) && dans(q[0], 1, 15));
    p.vider(|q| q[2] == 7 && dans(q[1], 3, 10));
    p.remplir(massif("cuivre"), |q| q[1] == 2 && dans(q[0], 2, 14) && dans(q[2], 6, 9) || q[1] < 2 && mi(q[0], q[2]));
    for (x, cote) in [(4usize, -1i32), (11, 1)] {
        let en = |q: [usize; 3], k: i32| q[0] as i32 == x as i32 + cote * k && q[2] == 7;
        p.remplir(fil("silicium_n", 500), |q| en(q, 0) && (q[1] == 3 || q[1] == 5));
        p.remplir(feuille("silicium_p_leger", 10), |q| (en(q, 0) || en(q, 1)) && q[1] == 4);
        p.remplir(massif("silicium_p"), |q| en(q, 2) && q[1] == 4);
        // Sept mille ohms devant chaque base.
        p.remplir(fil("nichrome", 5), |q| en(q, 2) && dans(q[1], 5, 7));
        p.remplir(massif("cuivre"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && (if cote < 0 { q[0] < 3 } else { q[0] > 12 }));
    }
    p.remplir(massif("cuivre"), |q| q[1] == 6 && q[2] == 7 && dans(q[0], 4, 12));
    // La charge : dix-huit cents ohms jusqu'a l'alimentation.
    p.remplir(fil("nichrome", 12), |q| q[0] == 7 && q[2] == 7 && dans(q[1], 7, 10));
    p.remplir(massif("cuivre"), |q| q[1] > 9 && mi(q[0], q[2]));
    p.remplir(massif("cuivre"), |q| dans(q[0], 7, 9) && (q[1] == 6 && dans(q[2], 8, 14) || dans(q[1], 6, 9) && q[2] > 12));
    p
}

/// Une triode : un filament de tungstene (-Z, +Z), une cage de fils autour (-X), une plaque de nickel (+X), dans le vide.
pub fn triode() -> Plan {
    let mut p = Plan::nouveau("Triode");
    let r = |q: [usize; 3]| q.iter().map(|x| (*x as f64 - 7.5).powi(2)).sum::<f64>().sqrt();
    // La distance au filament, qui passe dans la case du milieu.
    let e = |q: [usize; 3]| (q[0] as f64 - 7.0).hypot(q[1] as f64 - 7.0);
    p.remplir(massif("verre"), |q| r(q) < 7.9);
    p.remplir(massif("vide"), |q| r(q) < 6.7);
    p.remplir(massif("nickel"), |q| dans(q[2], 6, 10) && (4.9..6.0).contains(&e(q)) && q[0] > 4);
    p.remplir(massif("nickel"), |q| q[0] > 11 && mi(q[1], q[2]));
    p.remplir(fil("tungstene", 3000), |q| dans(q[2], 5, 11) && (2.0..2.9).contains(&e(q)));
    p.remplir(massif("cuivre"), |q| q[0] < 2 && mi(q[1], q[2]));
    p.remplir(fil("tungstene", 3000), |q| q[1] == 7 && q[2] == 7 && dans(q[0], 2, 6));
    p.remplir(massif("cuivre"), |q| q[0] == 7 && q[1] == 7 && (q[2] < 7 || q[2] > 8) || mi(q[0], q[1]) && (q[2] < 2 || q[2] > 13));
    p.remplir(fil("tungstene", 160), |q| q[0] == 7 && q[1] == 7 && dans(q[2], 7, 9));
    p
}

/// Un detecteur a galene : un cristal, et un fil fin qui le touche a peine. Le courant passe du fil (+X) vers le cristal (-X).
pub fn galene() -> Plan {
    let mut p = Plan::nouveau("Détecteur à galène");
    p.remplir(massif("chene"), |q| q[1] < 4);
    p.remplir(massif("cuivre"), |q| mi(q[1], q[2]) && (q[0] < 5 || q[0] > 9) || q[0] == 4 && dans(q[1], 4, 11) && dans(q[2], 5, 11));
    p.remplir(massif("cuivre"), |q| q[0] == 12 && dans(q[1], 4, 9) && mi(7, q[2]));
    p.remplir(massif("galene"), |q| dans(q[0], 5, 8) && dans(q[1], 6, 10) && dans(q[2], 6, 10));
    p.remplir(fil("cuivre", 100), |q| dans(q[0], 8, 10) && q[1] == 7 && q[2] == 7);
    p
}

/// Un eclateur : deux electrodes de cuivre, et entre elles une lame d'air de `um` micrometres.
pub fn eclateur(um: u16) -> Plan {
    let mut p = Plan::nouveau("Éclateur");
    p.remplir(massif("porcelaine"), |q| q[1] < 5 && dans(q[2], 4, 12));
    p.remplir(massif("cuivre"), |q| (q[0] < 6 || q[0] > 8) && mi(q[1], q[2]) || (q[0] == 3 || q[0] == 11) && dans(q[1], 5, 8) && mi(7, q[2]));
    // Deux pointes, et l'air entre elles.
    p.remplir(massif("cuivre"), |q| dans(q[0], 6, 9) && q[1] == 7 && q[2] == 7);
    p.remplir(feuille("lame_d_air", um), |q| q == [7, 7, 7]);
    p
}

/// Un micro a charbon, entre -X et +X : des grains entre un bloc de cuivre et une lame que la voix pousse. Une cinquantaine d'ohms.
pub fn micro_a_charbon() -> Plan {
    let mut p = Plan::nouveau("Micro à charbon");
    p.remplir(massif("porcelaine"), |q| dans(q[0], 2, 8) && dans(q[1], 1, 15) && dans(q[2], 1, 15));
    p.remplir(massif("charbon_grains"), |q| dans(q[0], 3, 8) && dans(q[1], 7, 9) && dans(q[2], 6, 10));
    p.remplir(massif("cuivre"), |q| q[0] < 2 && mi(q[1], q[2]) || q[0] == 2 && dans(q[1], 7, 9) && dans(q[2], 6, 10));
    p.remplir(film("aluminium", 30_000), |q| q[0] == 8 && dans(q[1], 1, 15) && dans(q[2], 1, 15));
    // Le retour, du bord de la lame a l'autre face.
    p.remplir(massif("cuivre"), |q| q[0] > 8 && q[1] == 1 && dans(q[2], 7, 9) || q[0] == 15 && dans(q[1], 1, 9) && dans(q[2], 7, 9));
    p
}

/// Une bobine d'accord sans fer, entre -Z et +Z, en fil de `um` micrometres.
pub fn bobine_d_accord(um: u16) -> Plan {
    solenoide("Bobine d'accord", um, 8)
}
/// Un solenoide sans fer de `long` cases, entre -Z et +Z.
pub fn solenoide(nom: &str, um: u16, long: usize) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(massif("porcelaine"), |q| d(q, 0) < 4.4 && dans(q[0], 2, 14));
    p.remplir(bobinage("cuivre", um, 0), |q| dans(q[0], 8 - long / 2, 8 - long / 2 + long) && (4.4..5.8).contains(&d(q, 0)));
    p.remplir(massif("cuivre"), |q| mi(q[0], q[1]) && (q[2] < 2 || q[2] > 13));
    p
}

/// Un haut-parleur a ruban : un film d'aluminium de `nm` nanometres qui serpente devant des barres aimantees tour a tour vers le haut et
/// vers le bas, entre -Z et +Z. Une voix qui fait trembler le film y met un courant : c'est aussi un microphone.
pub fn haut_parleur(nm: u16) -> Plan {
    let mut p = Plan::nouveau("Haut-parleur à ruban");
    p.remplir(massif("chene"), |q| q[1] < 14);
    p.vider(|q| q[1] > 7 && dans(q[0], 1, 15) && dans(q[2], 2, 14));
    // Six barres, un jour entre elles ; le ruban passe au-dessus des jours.
    p.remplir(aimant("neodyme", 2), |q| dans(q[1], 8, 12) && dans(q[2], 3, 13) && q[0] < 14 && q[0] % 4 == 2);
    p.remplir(aimant("neodyme", 3), |q| dans(q[1], 8, 12) && dans(q[2], 3, 13) && q[0] < 14 && q[0] % 4 == 0 && q[0] > 0);
    p.remplir(film("aluminium", nm), |q| q[1] == 12 && dans(q[2], 2, 14) && (dans(q[0], 3, 12) && q[0] % 2 == 1 || q[2] == 13 && (q[0] == 4 || q[0] == 8) || q[2] == 2 && (q[0] == 6 || q[0] == 10)));
    // Les deux bouts : l'un a l'entree de la premiere passe, l'autre a la sortie de la derniere.
    p.remplir(massif("cuivre"), |q| q[2] < 2 && (q[0] == 3 && dans(q[1], 7, 13) || dans(q[0], 3, 9) && dans(q[1], 7, 9)));
    p.remplir(massif("cuivre"), |q| q[2] > 13 && (q[0] == 11 && dans(q[1], 7, 13) || dans(q[0], 7, 12) && dans(q[1], 7, 9)));
    p
}

/// Deux bobinages sur un meme noyau de fer : le gros fil en -X (-Z, +Z), le fin en +X (-Y, +Y).
pub fn deux_bobinages(nom: &str, gros: u16, fin: u16) -> Plan {
    let mut p = Plan::nouveau(nom);
    p.remplir(bobinage("cuivre", gros, 0), |q| dans(q[0], 1, 6) && d(q, 0) < 6.6);
    p.remplir(bobinage("cuivre", fin, 0), |q| dans(q[0], 9, 15) && d(q, 0) < 6.6);
    p.remplir(massif("fer"), |q| dans(q[0], 1, 15) && d(q, 0) < 3.6);
    p.remplir(massif("cuivre"), |q| q[0] == 4 && dans(q[1], 7, 9) && (q[2] < 2 || q[2] > 13) || dans(q[0], 4, 8) && dans(q[1], 7, 9) && (q[2] == 0 || q[2] == 15));
    p.remplir(massif("cuivre"), |q| q[0] == 10 && dans(q[2], 7, 9) && (q[1] < 2 || q[1] > 13) || dans(q[0], 8, 11) && dans(q[2], 7, 9) && (q[1] == 0 || q[1] == 15));
    p
}

/// Un cable qui va vers ces faces, sous l'un des dessins de la liste, et son orientation.
pub fn cable_vers(faces: &[usize]) -> (Plan, u8) {
    const L: [(&str, &[usize]); 9] = [("Bout de câble", &[0]), ("Câble droit", &[0, 1]), ("Câble coudé", &[0, 4]), ("Câble en té", &[0, 1, 4]), ("Câble en coin", &[0, 2, 4]), ("Câble en croix", &[0, 1, 4, 5]), ("Câble à quatre bras", &[0, 1, 2, 4]), ("Câble à cinq bras", &[0, 1, 2, 4, 5]), ("Croix de câbles", &[0, 1, 2, 3, 4, 5])];
    L.iter().filter(|l| l.1.len() == faces.len()).find_map(|(nom, l)| {
        let t = (0..24).find(|t| l.iter().all(|f| faces.iter().any(|g| tourne_i(&tour(*t), FACES[*f]) == FACES[*g])))?;
        Some((cable(nom, l), t))
    }).unwrap_or_else(|| (cable("Croix de câbles", L[8].1), 0))
}

/// Le meme cable, en quatre brins nus d'un centimetre : trois kilos au lieu de cent quatre-vingts.
pub fn allege(lourd: Plan) -> Plan {
    let mut p = Plan::nouveau(&lourd.nom.replacen("âble", "âble fin", 1).replacen("Croix de câble fins", "Croix de câbles fins", 1));
    p.remplir(fil("cuivre", 10_000), |q| lourd.corps_de(rang(q)).is_some_and(|c| c.m().mot == "cuivre"));
    p
}

/// Des pieces, des cables, des blocs de metal et des piles, relies : de quoi monter tout un appareil.
#[derive(Clone, Default)]
pub struct Cablage {
    pub pieces: Montage,
    /// Ou passent les cables : deux cases voisines se touchent.
    pub fils: Vec<P3>,
    /// Les mats, et ce qui s'enterre a leur pied.
    pub metal: Vec<P3>,
    /// Ou, la face du plus, et la tension (V).
    pub piles: Vec<(P3, usize, f64)>,
    /// Ou l'on met une lampe, un bouton, un levier : chacun sur un bloc de metal.
    pub lampes: Vec<P3>,
    pub boutons: Vec<P3>,
    pub leviers: Vec<P3>,
    /// D'une poulie a l'autre ; croisee, elle les fait tourner a l'envers l'une de l'autre.
    pub courroies: Vec<(P3, P3, bool)>,
    /// Des cables de quatre brins d'un centimetre, pour ce qui doit rouler ou voler.
    pub leger: bool,
}
fn chemin(l: &[P3], dans: &mut Vec<P3>) {
    dans.extend(l.first());
    for w in l.windows(2) {
        let mut p = w[0];
        while p != w[1] {
            let k = (0..3).find(|k| p[*k] != w[1][*k]).unwrap();
            p[k] += (w[1][k] - p[k]).signum();
            dans.push(p);
        }
    }
}
impl Cablage {
    pub fn pose(&mut self, p: P3, plan: Plan, tour: u8) -> &mut Self {
        self.pieces.push((p, plan, tour));
        self
    }
    /// Un cable, de coin en coin.
    pub fn fil(&mut self, l: &[P3]) -> &mut Self {
        chemin(l, &mut self.fils);
        self
    }
    /// Un mat, de `haut` blocs au-dessus de ce point ; ou, couche, ce qu'on enterre.
    pub fn mat(&mut self, p: P3, haut: i32) -> &mut Self {
        chemin(&[p, [p[0], p[1] + haut, p[2]]], &mut self.metal);
        self
    }
    pub fn terre(&mut self, a: P3, b: P3) -> &mut Self {
        chemin(&[a, b], &mut self.metal);
        self
    }
    pub fn pile(&mut self, p: P3, plus: usize, tension: f64) -> &mut Self {
        self.piles.push((p, plus, tension));
        self
    }
    /// Toutes ses pieces, cables compris : chacun va vers ce qui l'attend.
    pub fn montage(&self) -> Montage {
        use std::collections::{BTreeSet, HashMap};
        let fils: BTreeSet<P3> = self.fils.iter().copied().filter(|p| !self.metal.contains(p)).collect();
        let pieces: HashMap<P3, (&Plan, u8)> = self.pieces.iter().map(|(p, plan, t)| (*p, (plan, *t))).collect();
        let prend = |q: P3, vers_nous: [i32; 3]| {
            let bloc = fils.contains(&q) || [&self.metal, &self.lampes, &self.boutons, &self.leviers].iter().any(|l| l.contains(&q)) || self.piles.iter().any(|p| p.0 == q && (FACES[p.1] == vers_nous || FACES[p.1 ^ 1] == vers_nous));
            // Une piece tend du cuivre au milieu de la face qui nous regarde.
            bloc || pieces.get(&q).is_some_and(|(plan, t)| {
                let f = (0..6).find(|f| tourne_i(&tour(*t), FACES[*f]) == vers_nous).unwrap();
                let k = f / 2;
                [(7, 7), (7, 8), (8, 7), (8, 8)].iter().any(|(i, j)| {
                    let mut c = [if f % 2 == 0 { 15 } else { 0 }; 3];
                    (c[(k + 1) % 3], c[(k + 2) % 3]) = (*i, *j);
                    plan.corps_de(rang(c)).is_some_and(|x| x.m().mot == "cuivre")
                })
            })
        };
        let mut l = self.pieces.clone();
        for p in &fils {
            let faces: Vec<usize> = (0..6).filter(|f| prend([p[0] + FACES[*f][0], p[1] + FACES[*f][1], p[2] + FACES[*f][2]], FACES[*f].map(|x| -x))).collect();
            let (plan, t) = cable_vers(&faces);
            l.push((*p, if self.leger { allege(plan) } else { plan }, t));
        }
        l
    }
}

/// Un emetteur en ondes courtes : un oscillateur de Colpitts autour d'une bobine de quelques tours, que son mat accorde avec elle.
/// `micro` : un micro a charbon au pied du mat, dans le chemin de l'onde.
pub fn emetteur_court(haut: i32, micro: bool) -> Cablage {
    let mut m = Cablage::default();
    let debout = vers(&[(0, 2)]);
    // Le transistor debout : le collecteur en haut, l'emetteur en bas, la base vers -X.
    m.pose([0, 0, 0], transistor_rapide(), vers(&[(1, 2), (0, 3), (2, 1)]));
    m.fil(&[[0, 1, 0], [2, 1, 0]]).fil(&[[0, -1, 0], [2, -1, 0]]).pose([2, 0, 0], condensateur_feuillete("Condensateur à air", None), debout);
    m.pose([2, -2, 0], condensateur_feuillete("Condensateur à air", None), debout).pose([0, -2, 0], ohms(80), debout);
    m.terre([-6, -3, 0], [2, -3, 0]);
    m.fil(&[[-1, 0, 0], [-4, 0, 0]]).pose([-1, -1, 0], ohms(9), debout).fil(&[[-1, -2, 0], [-1, -3, 0]]);
    m.pose([-3, -1, 0], mica_epais(), debout).fil(&[[-3, -2, 0], [-3, -3, 0]]);
    m.pose([-4, 1, 0], ohms(5), debout).fil(&[[-4, 2, 0], [-6, 2, 0]]);
    m.fil(&[[-4, 2, 0], [-4, 3, 0], [-1, 3, 0]]).pose([0, 3, 0], bobine_courte(), vers(&[(4, 1), (5, 0)])).fil(&[[1, 3, 0], [2, 3, 0], [2, 1, 0]]);
    m.fil(&[[-6, 2, 0], [-6, 0, 0]]).pile([-6, -1, 0], 2, 12.0).fil(&[[-6, -2, 0], [-6, -3, 0]]);
    if micro {
        m.pose([2, 4, 0], micro_a_charbon(), debout).mat([2, 5, 0], haut);
    } else {
        m.mat([2, 4, 0], haut);
    }
    m
}

/// Un poste a galene pour ces ondes-la : aucune pile, l'onde seule le fait parler.
pub fn poste_court(haut: i32) -> Cablage {
    let mut m = Cablage::default();
    let debout = vers(&[(0, 2)]);
    m.mat([0, 1, 0], haut).terre([-4, -3, 0], [2, -3, 0]);
    m.pose([0, -1, 0], bobine_courte(), vers(&[(4, 2), (0, 0)])).fil(&[[0, -2, 0], [0, -3, 0]]);
    m.fil(&[[0, 0, 0], [2, 0, 0]]).pose([2, -1, 0], condensateur_feuillete("Condensateur à air", None), debout).fil(&[[2, -2, 0], [2, -3, 0]]);
    m.pose([-1, 0, 0], galene(), 0).fil(&[[-2, 0, 0], [-4, 0, 0]]);
    m.pose([-2, -1, 0], deux_bobinages("Transformateur audio", 38_000, 14_000), 0).fil(&[[-2, -2, 0], [-2, -3, 0]]);
    m.pose([-4, -1, 0], condensateur_feuillete("Condensateur à air", None), debout).fil(&[[-4, -2, 0], [-4, -3, 0]]);
    m.pose([-3, -1, 0], haut_parleur(1000), 0);
    for z in [-1, 1] {
        m.fil(&[[-3, -1, z], [-2, -1, z]]);
    }
    m
}

fn mica_epais() -> Plan {
    condensateur("Condensateur 60 nF", feuille("mica", 500))
}
fn ceramique_epaisse() -> Plan {
    condensateur_feuillete("Condensateur 320 µF", Some(feuille("titanate", 150)))
}
fn bobine_courte() -> Plan {
    solenoide("Bobine courte", 50_000, 2)
}

/// Un transistor debout : le collecteur en haut, l'emetteur en bas, la base vers cette face.
fn debout(base: usize) -> u8 {
    vers(&[(1, 2), (0, 3), (2, base)])
}
/// Une piece entre -X et +X, dressee : -X en bas.
fn dresse() -> u8 {
    vers(&[(0, 2)])
}
/// Un ruban couche entre -X et +X, ouvert vers le haut.
fn couche() -> u8 {
    vers(&[(4, 0), (2, 2)])
}
/// Une resistance, que l'on nomme par le diametre de son fil (um).
fn ohms(um: u16) -> Plan {
    resistance(&format!("Résistance {}", match um { 80 => "140 Ω", 30 => "1 kΩ", 9 => "10 kΩ", 5 => "36 kΩ", 3 => "100 kΩ", 2 => "220 kΩ", _ => "?" }), um)
}

/// Du mica fendu a vingt microns : un microfarad et demi.
fn mica_mince() -> Plan {
    condensateur("Condensateur 1,5 µF", feuille("mica", 20))
}

/// Le meme poste, et derriere le cristal deux transistors en cascade : le petit commande le gros, et le gros le haut-parleur.
pub fn poste_amplifie(haut: i32) -> Cablage {
    let mut m = Cablage::default();
    m.mat([0, 1, 0], haut).terre([-11, -3, 0], [2, -3, 0]);
    m.pose([0, -1, 0], bobine_courte(), vers(&[(4, 2), (0, 0)])).fil(&[[0, -2, 0], [0, -3, 0]]);
    m.fil(&[[0, 0, 0], [2, 0, 0]]).pose([2, -1, 0], condensateur_feuillete("Condensateur à air", None), dresse()).fil(&[[2, -2, 0], [2, -3, 0]]);
    m.pose([-1, 0, 0], galene(), 0).fil(&[[-2, 0, 0], [-4, 0, 0]]);
    m.pose([-2, -1, 0], ohms(9), dresse()).fil(&[[-2, -2, 0], [-2, -3, 0]]);
    m.pose([-4, -1, 0], condensateur_feuillete("Condensateur à air", None), dresse()).fil(&[[-4, -2, 0], [-4, -3, 0]]);
    etage_final(&mut m);
    m
}

/// Ce qui arrive en [-4, 0, 0] sort du haut-parleur : deux transistors en cascade, le petit commande le gros. La masse passe en
/// y = -3, le plus en y = 4.
fn etage_final(m: &mut Cablage) {
    m.pose([-5, 0, 0], mica_mince(), 0).fil(&[[-6, 0, 0], [-6, 0, 0]]);
    m.pose([-6, 1, 0], ohms(2), dresse()).fil(&[[-6, 2, 0], [-7, 2, 0]]);
    m.pose([-7, 0, 0], transistor(true), debout(0)).pose([-7, 1, 0], ohms(30), dresse()).fil(&[[-7, -1, 0], [-8, -1, 0]]);
    m.pose([-9, -1, 0], transistor_de_puissance(), debout(0)).fil(&[[-9, -2, 0], [-9, -3, 0]]).fil(&[[-9, 0, 0], [-9, 2, 0]]);
    m.pose([-8, 2, 0], haut_parleur(1000), couche()).fil(&[[-7, 2, 0], [-7, 4, 0], [-11, 4, 0], [-11, 0, 0]]).pile([-11, -1, 0], 2, 12.0).fil(&[[-11, -2, 0], [-11, -3, 0]]);
}

/// Un micro a charbon dans un fil qui prend du courant, et l'etage qui fait parler le haut-parleur : le telephone d'autrefois.
pub fn sono() -> Cablage {
    let mut m = Cablage::default();
    m.pose([-4, -1, 0], micro_a_charbon(), dresse()).fil(&[[-4, -2, 0], [-4, -3, 0], [-11, -3, 0]]).fil(&[[-4, 0, 0], [-4, 0, 0]]);
    m.pose([-4, 1, 0], ohms(80), dresse()).fil(&[[-4, 2, 0], [-4, 4, 0], [-7, 4, 0]]);
    etage_final(&mut m);
    m
}

/// Deux transistors qui se coupent l'un l'autre la parole, chacun son tour. `charge`, `base` : les fils de leurs resistances ; `c` :
/// les deux condensateurs. Ce que commande le second se met entre [7, 1, 0] et [7, 3, 0].
fn chacun_son_tour(charge: u16, base: u16, c: fn() -> Plan, [premier, second]: [Plan; 2]) -> Cablage {
    let mut m = Cablage::default();
    m.pose([0, 0, 0], premier, debout(0)).pose([6, 0, 0], second, debout(1));
    for (x, b, z) in [(0, 5, 1), (6, 1, -1)] {
        // Du collecteur de l'un, par-devant ou par-derriere, a la base de l'autre.
        let s = (b - x) / 5;
        m.fil(&[[x, 1, 0], [x, 1, 2 * z], [x + s, 1, 2 * z]]).pose([x + 2 * s, 1, 2 * z], c(), if s > 0 { 0 } else { vers(&[(0, 1), (2, 2)]) });
        m.fil(&[[x + 3 * s, 1, 2 * z], [b, 1, 2 * z], [b, 0, 2 * z], [b, 0, 0]]);
        m.pose([b, 1, 0], ohms(base), dresse()).fil(&[[b, 2, 0], [b, 3, 0]]);
        m.fil(&[[x, -1, 0], [x, -2, 0]]);
    }
    m.pose([0, 2, 0], ohms(charge), dresse());
    m.fil(&[[0, 3, 0], [11, 3, 0], [11, 1, 0]]).pile([11, 0, 0], 2, 12.0).fil(&[[11, -1, 0], [11, -2, 0], [0, -2, 0]]);
    m
}
/// Une sirene : quatre cents fois par seconde, le courant du ruban s'etablit et se coupe. Son levier est en [11, 1, 0].
pub fn sirene() -> Cablage {
    let mut m = chacun_son_tour(80, 3, mica_epais, [transistor_rapide(), transistor_rapide()]);
    m.fil(&[[6, 1, 0], [7, 1, 0]]).pose([8, 1, 0], haut_parleur(1000), couche()).fil(&[[9, 1, 0], [9, 1, 0]]).pose([9, 2, 0], ohms(80), dresse());
    m.fils.retain(|p| *p != [11, 1, 0]);
    m.leviers.push([11, 1, 0]);
    m
}
/// Un clignotant : le meme montage, mille fois plus lent, et un gros transistor pour la lampe, que l'on met en [7, 2, 0].
pub fn clignotant() -> Cablage {
    let mut m = chacun_son_tour(30, 9, ceramique_epaisse, [transistor(true), transistor_de_puissance()]);
    m.terre([7, 1, 0], [7, 1, 0]);
    m.lampes.push([7, 2, 0]);
    m
}

/// Une memoire d'un bit : deux portes NON-OU qui s'ecoutent. On la pousse d'un cote ou de l'autre en touchant [-1, 1, 0] ou
/// [5, 1, 0] ; un gros transistor montre le bit sur une lampe, en [10, 1, 0].
pub fn bascule() -> Cablage {
    let mut m = Cablage::default();
    m.pose([0, 0, 0], porte_non_ou(), 0).pose([4, 0, 0], porte_non_ou(), vers(&[(0, 1), (2, 2)]));
    m.fil(&[[0, 0, 1], [0, 0, 2], [3, 0, 2], [3, 0, 0]]).fil(&[[4, 0, -1], [4, 0, -2], [1, 0, -2], [1, 0, 0]]);
    m.fil(&[[0, 1, 0], [0, 2, 0], [12, 2, 0], [12, 1, 0]]).fil(&[[4, 1, 0], [4, 2, 0]]).pile([12, 0, 0], 2, 12.0).fil(&[[12, -1, 0], [12, -2, 0], [0, -2, 0], [0, -1, 0]]).fil(&[[4, -2, 0], [4, -1, 0]]);
    m.terre([-1, 0, 0], [-1, 0, 0]).terre([5, 0, 0], [5, 0, 0]);
    // De la premiere sortie a la base, par mille ohms.
    m.fil(&[[3, 0, 2], [6, 0, 2]]).pose([7, 0, 2], ohms(30), 0).fil(&[[8, 0, 2], [8, 0, 0], [9, 0, 0]]);
    m.pose([10, 0, 0], transistor_de_puissance(), debout(1)).fil(&[[10, -1, 0], [10, -2, 0]]);
    m.lampes.push([10, 1, 0]);
    m.boutons.extend([[-1, 1, 0], [5, 1, 0]]);
    m
}

/// Ce que ce fichier propose tout fait.
pub fn electronique() -> Vec<Plan> {
    vec![
        cable_vers(&[0, 1, 4]).0, cable_vers(&[0, 2, 4]).0,
        ohms(80), ohms(30), ohms(9), ohms(5), ohms(3), ohms(2),
        condensateur_feuillete("Condensateur à air", None), condensateur("Condensateur 600 nF", feuille("mica", 50)), mica_mince(), mica_epais(), condensateur_feuillete("Condensateur 970 µF", Some(feuille("titanate", 50))), ceramique_epaisse(),
        transistor(true), transistor(false), transistor_rapide(), transistor_de_puissance(), transistor_a_grille(true), transistor_a_grille(false), porte_non_ou(), triode(), galene(), eclateur(300), bobine_d_accord(25_000), bobine_courte(), micro_a_charbon(), haut_parleur(1000), deux_bobinages("Bobine d'induction", 10_000, 1000), deux_bobinages("Transformateur audio", 38_000, 14_000),
    ]
}
