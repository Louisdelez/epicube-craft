//! Les schemas que la bibliotheque a des le premier jour : de quoi apprendre a monter, et de quoi se servir. Chacun est un ouvrage comme
//! ceux des joueurs, avec ses etapes et leurs raisons ; les essais verifient que chaque machine sait le sien et que chaque piece tient.
use crate::science::exemples::{self as ex, massif, Montage};
use crate::science::informatique::exemples as textes;
use crate::science::matieres::rang;
use crate::science::ouvrage::Ouvrage;
use crate::science::plan::{Corps, Forme, Gravure, PAS};

/// Le jour ou ils sont entres dans la bibliotheque.
pub const DEPART: u64 = 1_798_600_000;
const MM: u32 = 1_000_000;

pub struct Depart {
    pub ouvrage: Ouvrage,
    pub categorie: u8,
    pub description: &'static str,
}

/// Une etape : les corps qu'elle pose (`matiere`, ou `matiere:forme`), son nom, ce qu'il faut savoir.
type Pas = (&'static str, &'static str, &'static str);

/// Un plan deja connu, ses cubes ranges en etapes par matiere.
fn range(nom: &str, mut o: Ouvrage, l: &[Pas]) -> Ouvrage {
    o.nom = nom.into();
    o.etapes.clear();
    for (_, n, note) in l {
        o.etapes.push(crate::science::ouvrage::Etape { nom: (*n).into(), note: (*note).into() });
    }
    for i in 0..o.cases.len() {
        let Some(c) = o.corps_de(i) else { continue };
        let forme = match c.forme { Forme::Fil => "fil", Forme::Bobine => "bobine", Forme::Aimant => "aimant", Forme::Feuille => "feuille", Forme::Film => "film", Forme::Grave => "grave", Forme::Imprime => "imprime", _ => "massif" };
        let (mot, entier) = (c.m().mot, format!("{}:{forme}", c.m().mot));
        let k = l.iter().position(|p| p.0.split(' ').any(|m| m == mot || m == entier || m == "*")).unwrap_or(l.len() - 1);
        o.quand[i] = k as u8;
    }
    o
}
fn petit(m: Montage, pas: u32) -> Montage {
    m.into_iter().map(|(p, x, t)| (p, x.reduit(pas), t)).collect()
}
/// Les notes d'un assemblage : une etape par piece, dans l'ordre ou il les pose.
fn notes(mut o: Ouvrage, l: &[(&str, &str)]) -> Ouvrage {
    for e in &mut o.etapes {
        if let Some(n) = l.iter().find(|x| x.0 == e.nom) {
            e.note = n.1.into();
        }
    }
    o
}

/// Une puce nue, prete a souder : la plaquette dessous, une bille de cuivre par broche dessus.
fn a_billes(nom: &str, circuit: &str, trait_: u16, pas: u32, rangs: usize) -> Ouvrage {
    let c = 2 * rangs + 1;
    let mut o = Ouvrage::neuf(nom, pas, [c, 2, c]);
    let e = o.etape("La plaquette", "Un carré de silicium peu dopé. Son circuit s'écrit dans l'application Code : c'est lui qui dit ce que la puce sait faire.");
    o.remplir(Corps { matiere: rang("silicium_p_leger").unwrap(), forme: Forme::Grave, mesure: trait_, axe: 0, taille: (0, 0) }, e, |p| p[1] == 0);
    let e = o.etape("Les billes", "Une bille de cuivre par broche, sans qu'aucune en touche une autre. La première, dans le coin, prend le plus ; les suivantes, dans l'ordre des rangs.");
    o.remplir(massif("cuivre"), e, |p| p[1] == 1 && p[0] % 2 == 1 && p[2] % 2 == 1);
    o.gravures.insert([0; 3], Gravure { circuit: circuit.into(), programme: String::new() });
    o
}

/// Un pignon a developpante simplifiee, d'axe vertical.
fn pignon(nom: &str, pas: u32, dents: usize) -> Ouvrage {
    let mut o = Ouvrage::neuf(nom, pas, [48, 8, 48]);
    let polaire = |p: [usize; 3]| { let (x, z) = (p[0] as f64 - 23.5, p[2] as f64 - 23.5); (x.hypot(z), z.atan2(x)) };
    let e = o.etape("La roue", "Un disque de laiton, évidé entre ses quatre bras : plus il est léger, moins il coûte à lancer et à arrêter à chaque battement.");
    o.remplir(massif("laiton"), e, |p| { let (r, a) = polaire(p); (3..6).contains(&p[1]) && (r < 20.0 && r > 14.5 || r < 7.0 || r < 15.0 && (4.0 * a / 2.0).sin().abs() < 0.32) });
    let e = o.etape("Les dents", "Trente dents égales : la fraise les taille une à une, la roue tournée chaque fois de douze degrés.");
    o.remplir(massif("laiton"), e, |p| { let (r, a) = polaire(p); (3..6).contains(&p[1]) && (20.0..23.6).contains(&r) && (a * dents as f64).cos() > (r - 21.2) * 0.32 });
    let e = o.etape("L'axe", "Un axe d'acier, chassé dans la roue ; ses deux pivots dépassent et se polissent.");
    o.remplir(massif("acier"), e, |p| polaire(p).0 < 2.3);
    o
}

/// Un pneu de tombereau de mine : quatre metres de haut, un metre et demi de large.
fn pneu() -> Ouvrage {
    let mut o = Ouvrage::neuf("Pneu de tombereau de mine", PAS, [64, 64, 24]);
    let r = |p: [usize; 3]| (p[0] as f64 - 31.5).hypot(p[1] as f64 - 31.5);
    let bord = |p: [usize; 3]| p[2].min(23 - p[2]);
    let e = o.etape("Les tringles", "Deux anneaux de câbles d'acier : ils serrent le pneu sur sa jante, et rien d'autre ne le tient.");
    o.remplir(massif("acier"), e, |p| (13.0..14.2).contains(&r(p)) && (1..3).contains(&bord(p)));
    let e = o.etape("La carcasse", "Une nappe de gomme armée passe d'une tringle à l'autre par les flancs : c'est l'air enfermé dedans qui porte la charge.");
    o.remplir(massif("caoutchouc"), e, |p| (13.0..29.0).contains(&r(p)) && bord(p) == 0 || (12.4..15.2).contains(&r(p)) && bord(p) < 4 && !((13.0..14.2).contains(&r(p)) && (1..3).contains(&bord(p))) || (26.6..27.8).contains(&r(p)));
    let e = o.etape("Les ceintures", "Des câbles d'acier sous la bande de roulement : elle reste à plat et ne se perce pas sur les roches.");
    // Des cables noyes dans la gomme, pas une tole : huit cents kilos, comme dans un vrai.
    o.remplir(Corps { matiere: rang("acier").unwrap(), forme: Forme::Fil, mesure: 24_000, axe: 0, taille: (0, 0) }, e, |p| (27.8..28.8).contains(&r(p)) && bord(p) > 1);
    let e = o.etape("La bande de roulement", "Vingt centimètres de gomme, coupés de rainures larges : elles chassent la boue et laissent sortir la chaleur.");
    o.remplir(massif("caoutchouc"), e, |p| {
        let a = (p[1] as f64 - 31.5).atan2(p[0] as f64 - 31.5) + if p[2] < 12 { 0.0 } else { 0.13 };
        r(p) >= 28.8 && r(p) < 30.0 || (30.0..32.1).contains(&r(p)) && ((a * 24.0).sin() > -0.55 && bord(p) < 9 || bord(p) >= 10)
    });
    o
}

/// Une peniche de chene, a fond plat : vingt-quatre metres sur cinq.
fn peniche() -> Ouvrage {
    let mut o = Ouvrage::neuf("Péniche de vingt-quatre mètres", 250 * MM, [96, 12, 20]);
    // La demi-largeur, plus etroite vers l'avant.
    let large = |x: usize| if x < 80 { 10.0 } else { 10.0 - (x as f64 - 79.0) * 0.5 };
    let dedans = move |p: [usize; 3], d: f64| (p[2] as f64 - 9.5).abs() < large(p[0]) - d && p[0] as f64 >= d;
    let e = o.etape("Le fond", "Des madriers de chêne d'un quart de mètre. Un fond plat porte plus et passe sur moins d'eau.");
    o.remplir(massif("chene"), e, move |p| p[1] == 0 && dedans(p, 0.0));
    let e = o.etape("Les bordés", "Les flancs montent à deux mètres et demi. Une coque flotte tant que l'eau qu'elle chasse pèse plus qu'elle : garde-la creuse.");
    o.remplir(massif("chene"), e, move |p| (1..10).contains(&p[1]) && dedans(p, 0.0) && (!dedans(p, 1.0) || !dedans([p[0] + 2, p[1], p[2]], 0.0) || p[0] == 95));
    let e = o.etape("Les cloisons", "Trois cloisons : une voie d'eau n'emplit qu'une cale.");
    o.remplir(massif("chene"), e, move |p| (1..8).contains(&p[1]) && dedans(p, 1.0) && matches!(p[0], 24 | 48 | 72));
    o
}

/// Tous, dans l'ordre ou la bibliotheque les numerote : on n'en ajoute qu'a la fin.
pub fn departs() -> Vec<Depart> {
    let un = Ouvrage::de_plan;
    let d = |ouvrage: Ouvrage, categorie: u8, description: &'static str| Depart { ouvrage, categorie, description };
    vec![
        d(range("Pile de Volta", un(&ex::pile_volta()), &[
            ("verre", "Le bac", "Du verre : l'acide ne l'attaque pas et le courant n'y passe pas."),
            ("zinc", "La lame de zinc", "Le moins de la pile. C'est elle qui s'use : le zinc se dissout et donne le courant."),
            ("cuivre", "La lame de cuivre", "Le plus. Elle ne doit pas toucher le zinc."),
            ("acide", "L'acide", "Il relie les deux lames. Verse-le en dernier."),
        ]), 1, "Un volt environ entre ses deux lames, tant qu'il reste du zinc. Mets-en plusieurs l'une derrière l'autre pour une ampoule."),
        d(range("Ampoule à filament", un(&ex::ampoule("Ampoule à filament", 4, 60)), &[
            ("cuivre", "Les deux plots", "Le courant entre par l'un et sort par l'autre : ils ne se touchent pas."),
            ("tungstene", "Le filament", "Un fil de tungstène de soixante micromètres. Le courant le porte à plus de deux mille degrés."),
            ("verre vide", "Le ballon", "Du verre, et rien dedans : dans l'air, le filament brûlerait en une seconde."),
        ]), 1, "Essaie-la sur le banc : trop peu de volts et elle rougit, trop et le filament fond."),
        d(notes(Ouvrage::de_montage("Moteur à courant continu", &{
            let mut c = ex::Cablage::default();
            ex::moteur_leger(&mut c, [1, 1, 1]);
            c.pose([1, 1, 0], ex::palier_leger(), 0).pose([1, 1, 3], ex::palier_leger(), 0);
            c.montage()
        }), &[
            ("Induit à deux bobines", "Deux bobines en croix sur un noyau de fer : pendant que l'une tire, l'autre passe son point mort."),
            ("Collecteur à 4 lames", "Quatre lames de cuivre qui ne se touchent pas : à chaque quart de tour, elles changent le sens du courant dans les bobines."),
            ("Pôle nord", "Un aimant au néodyme, son nord vers l'induit."),
            ("Pôle sud", "L'autre aimant, son sud vers l'induit."),
            ("Porte-balai", "Le graphite frotte sur les lames ; le courant entre par le balai du haut et sort par celui du bas."),
            ("Palier de bois", "Il tient l'arbre et le laisse tourner."),
        ]), 0, "Le courant entre par le balai du haut et sort par celui du bas. Il tourne dès douze volts, et plus vite avec plus ; tourné à la main, il donne du courant."),
        d(notes(Ouvrage::de_montage("Machine à vapeur de table", &petit(ex::machine_a_vapeur(), 5 * MM)), &[
            ("Palier", "Deux paliers portent l'arbre."),
            ("Came", "Deux cames, un quart de tour entre elles : l'une mène le piston, l'autre le tiroir."),
            ("Volant", "Lourd : c'est son élan qui fait passer les points morts."),
            ("Cylindre et piston", "La vapeur y pousse le piston."),
            ("Tiroir", "Il ouvre l'entrée de la vapeur, puis sa sortie, au bon moment."),
            ("Chaudière", "Remplie d'eau aux deux tiers. Chauffe-la, attends deux bars, puis lance le volant à la main."),
        ]), 4, "La vraie machine d'un mètre par bloc, douze fois plus petite : quarante centimètres de long, et elle marche pareil."),
        d(notes(Ouvrage::de_montage("Charrette de poupée", &petit(ex::charrette(3, ex::roue_de_bois()), 10 * MM)), &[
            ("Essieu", "Un arbre d'acier dans un montant de chêne."),
            ("Roue de charrette", "Du chêne cerclé de fer. Son moyeu tourne librement sur l'essieu."),
            ("Plancher", "Des planches de pin."),
            ("Plancher à pivot", "L'essieu de devant tourne sous lui : la charrette se dirige."),
        ]), 5, "Quarante-huit centimètres de long. Pose-la dans une pente : elle roule. Bâtis la même avec de grands cubes et tu montes dessus."),
        d(notes(Ouvrage::de_montage("Voiture à pédales", &ex::voiture_a_pedales().montage()), &[
            ("Roue à pneu", "Un pneu creux, un disque de tôle, un moyeu qui tourne."),
            ("Essieu", "Celui de devant se dirige."),
            ("Caisson", "Une boîte de planches : légère et raide."),
            ("Manivelle", "Assieds-toi, clique dessus : avancer la fait tourner."),
            ("Palier de bois", "Il tient l'arbre et le laisse tourner."),
            ("Plancher à pivot", "L'essieu de devant tourne dessous : la voiture se dirige."),
            ("Petite poulie", "Sur la manivelle : petite, elle rend le pédalage plus doux, et la voiture plus lente."),
            ("Grande poulie", "Tends une courroie de la manivelle à la roue : c'est elle qui tire."),
        ]), 5, "Grandeur nature. Pose-la, tends sa courroie entre les deux poulies, détache-la avec la clé de mécanicien, puis assieds-toi."),
        d(range("Micro à charbon", un(&ex::micro_a_charbon().reduit(5 * MM)), &[
            ("porcelaine", "Le boîtier", "De la porcelaine : elle ne conduit pas et ne tremble pas."),
            ("charbon_grains", "Les grains de charbon", "Serrés, ils laissent mieux passer le courant : c'est la voix qui les serre."),
            ("aluminium:film", "La membrane", "Une feuille d'aluminium si mince que le son la fait bouger."),
            ("cuivre", "Les deux bornes", "L'une touche le charbon, l'autre le bord de la membrane."),
        ]), 2, "L'oreille du premier téléphone : le courant qui le traverse suit la voix. Mets-le en série avec une pile et un haut-parleur."),
        d(range("Haut-parleur à ruban", un(&ex::haut_parleur(1000)), &[
            ("chene", "La caisse", "Du chêne, creusé pour laisser l'air bouger."),
            ("neodyme", "Les aimants", "Six barres, tournées tour à tour vers le haut et vers le bas."),
            ("cuivre", "Les bornes", "Une à chaque bout du ruban."),
            ("aluminium", "Le ruban", "Un micromètre d'aluminium. Le courant le pousse entre les aimants, et l'air avec."),
        ]), 2, "Il parle quand un courant qui change le traverse ; et si l'on parle devant, il en donne : c'est aussi un micro."),
        d(pignon("Roue d'horloge à trente dents", MM / 5, 30), 0, "Neuf millimètres de laiton, taillés au tour d'horloger. Change le nombre de dents pour changer la vitesse."),
        d(a_billes("Puce Clignotant", textes::CLIGNOTANT, 4000, MM, 2), 3, "La plus simple des puces : un bit qui se retourne une fois par seconde. L'aligneur de masques la grave ; soude-la ensuite sur sa carte."),
        d(range("Carte Clignotant", un(&ex::puce_a_clignoter()), &[
            ("silicium_p_leger", "La puce", "Grave d'abord la « Puce Clignotant » : l'atelier de montage ne sait pas la faire, il la soude."),
            ("cuivre", "Les trois pattes", "Le plus à l'ouest, le moins à l'est, la sortie en haut."),
            ("porcelaine", "Le boîtier", "Il tient les pattes et garde la puce de la poussière."),
        ]), 3, "Douze volts à l'ouest, la masse à l'est, une ampoule en haut : elle clignote toute seule."),
        d(a_billes("Puce Processeur", textes::PROCESSEUR, 4000, 2 * MM, 7), 3, "Seize bits, huit registres, son propre jeu d'instructions. Le même texte se grave en quatre micromètres ou en treize nanomètres : essaie, et regarde la taille et la vitesse dans l'application Code."),
        d(range("Carte du processeur", un(&ex::processeur()), &[
            ("silicium_p_leger", "La puce", "Grave d'abord la « Puce Processeur »."),
            ("porcelaine", "La plaque imprimée", "Ses pistes mènent chaque patte à son fil."),
            ("cuivre", "Le bus", "Quarante-neuf fils : ils traversent toutes les cartes de l'ordinateur."),
        ]), 3, "La deuxième carte de l'ordinateur en cartes. Pose les autres à la suite : horloge, mémoires, écran, clavier, portes."),
        d(a_billes("Puce Compteur en treize nanomètres", textes::COMPTEUR, 13, MM, 3), 3, "Ce que grave la machine la plus fine du monde : un compteur entier sur moins d'un dix-millième de millimètre carré. Le reste de la puce, ce sont ses billes."),
        d(pneu(), 5, "Quatre mètres de haut, près de six tonnes : le pneu d'un tombereau de quatre cents tonnes. Aucune autre machine ne le moule."),
        d(notes(Ouvrage::de_montage("Bas fourneau", &ex::bas_fourneau(3)), &[
            ("Bas de four à évents", "L'air entre par ces trous, tout seul."),
            ("Fût de four", "Plus il est haut, mieux il tire."),
        ]), 4, "Charge-le par le haut de charbon de bois et de minerai, allume-le, attends : une loupe de fer se forme en bas."),
        d(peniche(), 5, "Du chêne, une coque creuse, trois cloisons. Pose-la au bord de l'eau : elle flotte dès qu'on la détache avec la clé."),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ateliers::{self as at, MACHINES};
    use crate::science::Analyse;

    #[test]
    fn chaque_schema_se_fabrique() {
        let l = departs();
        let mut noms = std::collections::BTreeSet::new();
        for d in &l {
            let o = &d.ouvrage;
            assert!(noms.insert(o.nom.clone()), "{}", o.nom);
            let k = at::pour(o).unwrap_or_else(|| panic!("{} : aucune machine ; {:?}", o.nom, MACHINES.iter().map(|m| m.sait(o).unwrap_err().0).collect::<Vec<_>>()));
            let p = o.modules();
            println!("{} : {}, {} cubes de {:.3e} m, {} modules, {:.3} kg, {} etapes, {:.0} J", o.nom, MACHINES[k].nom, o.pleins(), o.pas as f64 * 1e-9, p.len(), at::masse(o), o.etapes.len(), MACHINES[k].energie(o));
            if o.pas <= PAS {
                for (m, p) in &p {
                    if let Err(e) = Analyse::de(p) {
                        panic!("{} {m:?} : {e}", o.nom);
                    }
                }
            } else {
                o.en_blocs().unwrap().iter().for_each(|(_, p)| { Analyse::de(p).unwrap(); });
            }
            // Chaque etape pose quelque chose, chaque cube a la sienne, et tout s'ecrit.
            for (e, x) in o.etapes.iter().enumerate() {
                assert!(o.compte().keys().any(|c| c.0 as usize == e), "{} : l'étape « {} » est vide", o.nom, x.nom);
                assert!(!x.note.is_empty(), "{} : « {} » n'a pas de note", o.nom, x.nom);
            }
            assert_eq!(Ouvrage::lire(&o.ecrire()).as_ref().map(at::cle), Some(at::cle(o)), "{}", o.nom);
        }
        let machine = |nom: &str| MACHINES[at::pour(&l.iter().find(|d| d.ouvrage.nom == nom).unwrap().ouvrage).unwrap()].nom;
        assert_eq!(machine("Pneu de tombereau de mine"), "Presse à pneus géants");
        assert_eq!(machine("Puce Compteur en treize nanomètres"), "Scanner EUV");
        assert_eq!(machine("Péniche de vingt-quatre mètres"), "Chantier naval");
        assert_eq!(machine("Roue d'horloge à trente dents"), "Tour d'horloger");
        // La carte attend la puce que l'aligneur grave ; une puce ne se fait pas d'une puce.
        assert_eq!(machine("Puce Clignotant"), "Aligneur de masques");
        assert_eq!(machine("Puce Processeur"), "Aligneur de masques");
        let de = |nom: &str| at::puces(&l.iter().find(|d| d.ouvrage.nom == nom).unwrap().ouvrage);
        assert_eq!(de("Puce Clignotant"), de("Carte Clignotant"));
        assert_eq!(de("Puce Processeur"), de("Carte du processeur"));
        let pneu = &l.iter().find(|d| d.ouvrage.nom.starts_with("Pneu")).unwrap().ouvrage;
        assert!((4500.0..7000.0).contains(&at::masse(pneu)), "{}", at::masse(pneu));
    }
}
