//! L'echelle du temps, et les vraies durees des choses (`docs/plan-temps.md`, avec leurs sources).
//!
//! - Le monde va au temps reel : une seconde du monde dure une seconde. La regle `echelle_du_temps` l'accelere, de ×1 a
//!   ×1440 (un jour par minute) ; ×144 est l'ancien rythme du jeu, un jour en dix minutes.
//! - Tout ce que fait la **nature**, le **feu des fours** et ce qui **murit** compte en secondes du monde : le soleil, la
//!   pluie, les plantes, les betes, le corps, la cuisson, le sechage, l'affinage, la rouille.
//! - Ce que fait le **joueur** reste a la seconde de sa montre, quelle que soit l'echelle : marcher, tomber, miner, se battre,
//!   tourner une manivelle ; et ce a quoi il doit reagir : une fleche, une meche, une flamme qui court, une tornade.
//!
//! Toutes les durees d'ici sont en secondes du monde.
use crate::blocks::{self, B};
use crate::items::{self, Id};
use crate::mobs::Espece;
use crate::woods as w;

pub const MINUTE: f64 = 60.0;
pub const HEURE: f64 = 3600.0;
pub const JOUR: f64 = 86_400.0;
pub const MOIS: f64 = AN / 12.0;
pub const AN: f64 = 365.25 * JOUR;

// ---------------------------------------------------------------- l'echelle

/// L'echelle s'ecrit en centiemes : 100, le temps reel.
pub const REEL: i32 = 100;
pub const PLUS_VITE: i32 = 144_000;
/// L'ancien rythme du jeu : un jour en dix minutes.
pub const ANCIEN: i32 = 14_400;
/// Les echelles proposees.
pub const CRANS: [i32; 16] = [100, 150, 200, 300, 400, 500, 600, 800, 1000, 1200, 2400, 4800, 7200, 14_400, 28_800, 144_000];

/// « 2 », « x1.5 », « ×1,5 », « 4x » : une echelle, en centiemes.
pub fn lire(mot: &str) -> Option<i32> {
    let m = mot.trim().to_lowercase().replace(',', ".");
    let m = m.trim_matches(|c| matches!(c, 'x' | '×' | '*' | ' '));
    let v = (m.parse::<f64>().ok()? * 100.0).round();
    (REEL as f64..=PLUS_VITE as f64).contains(&v).then_some(v as i32)
}

/// 150 : « 1.5 » (sans le signe, comme `lire` la relit).
pub fn nombre(c: i32) -> String {
    let s = format!("{:.2}", c as f64 / 100.0);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// 150 : « ×1,5 ».
pub fn ecrire(c: i32) -> String {
    format!("×{}", nombre(c).replace('.', ","))
}

/// Ce que dure un jour du monde a cette echelle : « 24 h », « 6 h », « 10 min », « 1 h 30 ».
pub fn jour_dure(c: i32) -> String {
    let m = (JOUR / MINUTE / (c.max(1) as f64 / 100.0)).round() as i32;
    match (m / 60, m % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m:02}"),
    }
}

/// Une duree en mots courts, pour les fiches et la guide : « 25 min », « 5 jours », « 4 mois », « 15 ans ».
pub fn dire(s: f64) -> String {
    let n = |v: f64| if v < 9.5 && (v - v.round()).abs() > 0.15 { format!("{v:.1}").replace('.', ",") } else { format!("{:.0}", v) };
    let des = |v: f64, un: &str| format!("{} {un}{}", n(v), if v >= 1.95 { "s" } else { "" });
    match s {
        s if s < 90.0 => format!("{} s", n(s)),
        s if s < 90.0 * MINUTE => format!("{} min", n(s / MINUTE)),
        s if s < 2.0 * JOUR => format!("{} h", n(s / HEURE)),
        s if s < 2.5 * MOIS => des(s / JOUR, "jour"),
        s if s < 1.95 * AN => format!("{} mois", n(s / MOIS)),
        s => des(s / AN, "an"),
    }
}

// ---------------------------------------------------------------- les tirages au hasard

/// Le temps moyen entre deux tirages d'un meme bloc, a la vitesse ordinaire : trois blocs par cube de 16 x 16 x 16 et par
/// vingtieme de seconde.
pub const COUP: f64 = 4096.0 / 3.0 / 20.0;

/// La chance qu'une chose qui met `duree` en moyenne arrive pendant `pas`.
pub fn chance(pas: f64, duree: f64) -> f64 {
    if duree <= 0.0 { 1.0 } else { 1.0 - (-pas / duree).exp() }
}

/// Une chose des contes (les Yomi, les œufs de baku) qui n'a pas de vraie duree : ce qu'elle prenait dans un jour de vingt minutes,
/// elle le prend dans un vrai jour.
pub const fn conte(secondes: f64) -> f64 {
    secondes * 72.0
}

// ---------------------------------------------------------------- les plantes : un bloc fait un metre

/// Ce qu'un arbre de cette essence gagne en hauteur, en metres par an, dans ses premieres decennies (ordres de grandeur des
/// forestiers).
pub fn croissance_d_arbre(essence: w::Essence) -> f64 {
    match essence {
        w::EUCALYPTUS | w::FROMAGER => 1.5,
        w::YANAGI | w::TECK | w::SEQUOIA_COTIER => 1.0,
        w::AULNE | w::MERANTI | w::ACAJOU => 0.8,
        w::TREMBLE | w::ACACIA => 0.7,
        w::SUGI | w::DOUGLAS | w::SEQUOIA | w::JACARANDA => 0.6,
        w::KEYAKI | w::PIN_LONG | w::PIN_SYLVESTRE | w::MELEZE | w::TAMARIS | w::FRENE | w::CERISIER | w::SAKURA => 0.5,
        w::CHENE_BLANC | w::HETRE | w::SAPIN_BLANC | w::HICKORY | w::CYPRES | w::KAURI | w::BAOBAB | w::ARAUCARIA | w::CEDRE | w::SAXAOUL => 0.33,
        w::OLIVIER | w::EBENIER | w::GENEVRIER | w::LENGA => 0.2,
        w::AROLE | w::DRAGONNIER | w::FOUGERE_ARBORESCENTE => 0.1,
        // Le bouleau, l'epicea, l'erable, les pins, les fruitiers : quarante centimetres.
        _ => 0.4,
    }
}

/// D'une pousse d'arbre a l'arbre fait : six metres, vingt-cinq pour ceux qui sortent de terre deja geants, a sa vitesse.
pub fn arbre(essence: w::Essence) -> f64 {
    let haut = if matches!(essence, w::SEQUOIA | w::SEQUOIA_COTIER | w::DOUGLAS | w::KAURI | w::FROMAGER) { 25.0 } else { 6.0 };
    haut / croissance_d_arbre(essence) * AN
}

/// Un metre de canne a sucre : un centimetre et quart par jour au chaud.
pub const CANNE: f64 = 80.0 * JOUR;
/// Un metre de chaume de bambou : treize metres en trente-huit jours ; la pousse sort en une semaine.
pub const BAMBOU: f64 = 2.9 * JOUR;
pub const TAKENOKO: f64 = 7.0 * JOUR;
/// Un metre de lame de kombu (Saccharina japonica : 1,6 a 1,8 metre par an).
pub const KOMBU: f64 = AN / 1.7;
/// Un metre de cactus colonne : le saguaro fait deux metres a soixante-dix ans, puis presse le pas : quinze ans le metre.
pub const CACTUS: f64 = 15.0 * AN;
/// Un metre d'arbre de Josue : quatre a sept centimetres par an.
pub const JOSUE: f64 = 20.0 * AN;
/// Un metre de lierre, de liane : un demi-metre par an.
pub const LIERRE: f64 = 2.0 * AN;
/// Un metre de kuzu en ete : trente centimetres par jour.
pub const KUZU: f64 = 3.3 * JOUR;
/// Coupe de sa racine, il seche en un mois.
pub const KUZU_SECHE: f64 = 30.0 * JOUR;
/// Un metre de glycine : un a trois metres par an.
pub const GLYCINE: f64 = 0.5 * AN;
/// L'herbe gagne la terre nue d'a cote par ses rhizomes et ses graines : un an le metre ; a l'ombre d'un bloc, elle meurt en
/// trois semaines.
pub const HERBE: f64 = AN;
pub const HERBE_ETOUFFEE: f64 = 20.0 * JOUR;
/// Un nouveau champignon : le mycelium met six a dix-huit mois a prendre le bois.
pub const CHAMPIGNON: f64 = AN;
/// Un age de reishi : trois ages en trois mois.
pub const REISHI: f64 = 30.0 * JOUR;
/// Un age de cabosse : six mois de la fleur a la cabosse mure, en deux ages.
pub const CABOSSE: f64 = 90.0 * JOUR;
/// Un age de theier : six semaines entre deux cueillettes, en deux ages.
pub const THE: f64 = 21.0 * JOUR;
/// Un age d'airelle : de la fleur au fruit, trois mois, en trois ages.
pub const AIRELLE: f64 = 30.0 * JOUR;
/// Un metre de coqueret : une saison.
pub const HOZUKI: f64 = 120.0 * JOUR;
/// Un fruit se noue sous une feuille d'arbre fruitier : une fois l'an.
pub const FRUIT: f64 = AN;
/// La pousse pendue du paletuvier : un an de la fleur a la propagule mure, en quatre ages.
pub const HIRUGI: f64 = 0.25 * AN;
/// Une plante de saison (culture qu'aucune loi ne suit, kagaribibana, utsubokazura) : un de ses stades.
pub const STADE: f64 = 15.0 * JOUR;

/// Un age d'une plante d'Amerique ou de Suisse qui en a quatre (`usa::plantes`), selon son genre : le fruit fait sa saison,
/// l'agave met sept ans et plus.
pub fn age_de_plante(b: B) -> f64 {
    use crate::apport::{genre, Genre};
    match genre(b) {
        _ if b == crate::apport::AGAVE => 7.0 * AN / 3.0,
        Some(Genre::Fruit) => 35.0 * JOUR,
        Some(Genre::Lacustre) => 35.0 * JOUR,
        _ => 30.0 * JOUR,
    }
}

// ---------------------------------------------------------------- la terre, l'eau, la pierre, le metal

/// La terre labouree perd un cran d'eau par jour sans pluie.
pub const TERRE_SECHE: f64 = JOUR;
/// Un andain seche en trois jours et demi de beau temps, de quatre-vingts a vingt pour cent d'eau.
pub const FOIN: f64 = 3.5 * JOUR;
/// Un metre de stalactite : 0,13 millimetre par an.
pub const STALACTITE: f64 = 7_700.0 * AN;
/// Un cran d'eau dans la marmite sous une stalactite : une goutte toutes les cinq secondes, un litre et demi par jour. La lave :
/// elle ne goutte que dans les contes.
pub const GOUTTE: f64 = 30.0 * JOUR;
pub const GOUTTE_DE_LAVE: f64 = conte(1165.0);
/// La boue posee sur une stalactite s'egoutte en argile.
pub const BOUE: f64 = 10.0 * JOUR;
/// Une empreinte dans la terre s'efface en quelques heures.
pub const EMPREINTE: f64 = 6.0 * HEURE;
/// Un bloc de glace de glacier qu'on tient au chaud : un metre de glace.
pub const GLACE_DE_GLACIER: f64 = 20.0 * JOUR;
/// Un cran de cristal dans une geode : des milliers d'annees.
pub const CRISTAL: f64 = 5_000.0 * AN;
/// Un cran de concretion de soufre au bord d'une fumerolle.
pub const SOUFRE: f64 = AN;

/// Le cuivre a l'air : brun en un an, sombre en huit, vert en vingt-cinq de plus (six a cinquante ans selon le lieu).
pub fn patine(age: u8) -> f64 {
    match age {
        0 => AN,
        1 => 8.0 * AN,
        _ => 25.0 * AN,
    }
}

/// La neige fond de quatre millimetres d'eau par jour et par degre ; une couche d'un huitieme de bloc en a douze.
pub fn fonte_de_neige(degres: f64) -> f64 {
    12.0 / (4.0 * degres.max(0.25)) * JOUR
}
/// Une couche de neige fraiche tombe en dix heures, a un centimetre et quart par heure.
pub const COUCHE_DE_NEIGE: f64 = 10.0 * HEURE;
/// L'eau prend en glace qui porte : dix centimetres veulent vingt-cinq degres-jours de gel (Stefan) ; elle en fond autant.
pub fn prise_de_glace(degres_sous_zero: f64) -> f64 {
    25.0 / degres_sous_zero.max(0.5) * JOUR
}
/// Un cran d'une marmite sous la pluie : dix centimetres d'eau, a cinq millimetres par heure.
pub const MARMITE_SOUS_LA_PLUIE: f64 = 20.0 * HEURE;
/// Neige et glace pres d'une lampe, d'un feu.
pub const FONTE_PRES_DU_FEU: f64 = 6.0 * HEURE;

/// La pousse que fait gagner une dose d'engrais.
pub const DOSE: f64 = 10.0 * JOUR;

/// Ce que le feu met a manger un bloc, au regard de ce qu'il y mettait (`feu`) : le bois se consume de 0,65 millimetre par minute.
/// Le reste (feuilles, laine, foin) flambe aussi vite qu'avant.
pub fn lenteur_du_feu(b: B) -> f64 {
    if w::is_log(b) {
        30.0
    } else if w::of(b).is_some() && !w::is_leaves(b) && !w::is_sapling(b) {
        25.0
    } else {
        1.0
    }
}

// ---------------------------------------------------------------- les betes

/// Ce qu'une bete porte son petit ou le couve ; None : elle ne le fait que dans les contes (un jour du monde).
pub fn gestation(e: Espece) -> f64 {
    betes(e).map_or(JOUR, |x| x.0 * JOUR)
}

/// De la naissance a l'age adulte.
pub fn enfance(e: Espece) -> f64 {
    betes(e).map_or(conte(1200.0), |x| x.1 * JOUR)
}

/// Une bete du vrai monde, qui a ses vraies durees.
pub fn vraie(e: Espece) -> bool {
    betes(e).is_some()
}

/// (jours de gestation ou d'incubation, jours jusqu'a l'age adulte)
fn betes(e: Espece) -> Option<(f64, f64)> {
    use crate::mobs as mk;
    Some(match mk::base(e) {
        mk::VILLAGER => (280.0, 16.0 * 365.0),
        mk::OKAMI => (63.0, 365.0),
        mk::NEKO | mk::YAMANEKO => (65.0, 300.0),
        mk::KITSUNE => (52.0, 300.0),
        mk::YAMA_INOSHISHI => (115.0, 365.0),
        mk::UMA => (340.0, 4.0 * 365.0),
        mk::ROBA | mk::RABA => (365.0, 4.0 * 365.0),
        mk::RAKUDA => (400.0, 4.0 * 365.0),
        mk::BEE => (21.0, 21.0),
        mk::KOKE_SHIKA => (225.0, 500.0),
        mk::OMUGAI => (300.0, 12.0 * 365.0),
        mk::KOMORI => (60.0, 60.0),
        mk::USAGI => (31.0, 150.0),
        mk::YAGI | mk::KAMOSHIKA => (150.0, 365.0),
        mk::SHEEP => (60.0, 300.0),
        mk::PANDA => (135.0, 6.0 * 365.0),
        mk::HIGUMA => (210.0, 5.0 * 365.0),
        mk::IRUKA => (365.0, 8.0 * 365.0),
        mk::UMIGAME => (55.0, 30.0 * 365.0),
        mk::GAMA | mk::OTAMA => (20.0, 14.0 * 7.0),
        mk::OSANSHOUO => (45.0, 5.0 * 365.0),
        mk::MEJIRO => (12.0, 60.0),
        mk::SENZANKO => (120.0, 365.0),
        mk::CHICKEN => (30.0, 300.0),
        mk::COW => (283.0, 450.0),
        mk::PIG => (115.0, 200.0),
        _ => return None,
    })
}

/// Les œufs d'umigame passent par trois ages avant d'eclore.
pub const OEUF_DE_TORTUE: f64 = 55.0 * JOUR / 3.0;
/// Le frai de grenouille eclot en trois semaines.
pub const FRAI: f64 = 20.0 * JOUR;
/// Un rayon plein de miel (un cran sur cinq d'une ruche) : vingt kilos par an, presque tous en trois mois de fleurs.
pub const RAYON_DE_MIEL: f64 = 12.0 * JOUR;
/// Un poisson mord, en moyenne : un et demi par heure de peche en bonne eau.
pub const TOUCHE: f64 = 42.0 * MINUTE;

// ---------------------------------------------------------------- la cuisine et les fours

/// Ce qu'un four ou une machine travaille d'un coup : la fournee cuit ensemble, dans le temps d'un seul.
pub fn fournee(b: B) -> u8 {
    use crate::usa::machines as ma;
    match b {
        _ if ma::a_la_main(b) || b == crate::apport::DERRICK => 1,
        crate::apport::SECHOIR => 16,
        _ => 8,
    }
}

/// Ce que met un four a cuire cet objet.
pub fn cuisson(id: Id) -> f64 {
    let b = id as B;
    match id {
        items::RAW_MEAT | items::RAW_MUTTON => 25.0 * MINUTE,
        items::RAW_BIRD => 45.0 * MINUTE,
        items::RAW_FISH | items::RAW_SAKE => 15.0 * MINUTE,
        items::RAW_USAGI => 50.0 * MINUTE,
        items::EGG | items::AO_TAMAGO | items::CHA_TAMAGO => 8.0 * MINUTE,
        items::SOY_BEANS => 10.0 * MINUTE,
        // Le riz : le laver ne compte pas ; vingt-cinq minutes de feu, quinze de repos.
        items::WHEAT_ITEM => 40.0 * MINUTE,
        items::KABOCHA_SLICE => 40.0 * MINUTE,
        items::TEA_LEAF => 30.0 * MINUTE,
        items::NENDO_BALL => 9.0 * HEURE,
        _ if w::is_log(b) => 12.0 * HEURE,
        _ if w::is_leaves(b) => 2.0 * HEURE,
        _ if b == blocks::NENDO || crate::dyes::terracotta_color(b).is_some() || crate::ishi::smelt(b).is_some() => 10.0 * HEURE,
        _ if b == crate::kaimen::NURE || b == blocks::KOMBU => 3.0 * HEURE,
        _ if crate::craft::smelt(id).is_some_and(|r| crate::items::meal(r).is_some()) => 25.0 * MINUTE,
        _ => 2.0 * HEURE,
    }
}

/// Un remede qui infuse dans l'alambic.
pub const INFUSION: f64 = 40.0 * MINUTE;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_echelle_se_lit_et_s_ecrit() {
        for (mot, c) in [("1", 100), ("x1.5", 150), ("×1,5", 150), ("2x", 200), (" x 4 ", 400), ("144", 14_400), ("1440", 144_000)] {
            assert_eq!(lire(mot), Some(c), "{mot}");
        }
        for mot in ["0.5", "0", "-2", "1441", "vite", "", "x"] {
            assert_eq!(lire(mot), None, "{mot}");
        }
        for c in CRANS {
            assert_eq!(lire(&nombre(c)), Some(c));
            assert_eq!(lire(&ecrire(c)), Some(c));
        }
        assert_eq!((ecrire(150), ecrire(200), ecrire(14_400)), ("×1,5".into(), "×2".into(), "×144".into()));
        assert_eq!((jour_dure(100), jour_dure(150), jour_dure(400), jour_dure(14_400), jour_dure(144_000)), ("24 h".into(), "16 h".into(), "6 h".into(), "10 min".into(), "1 min".into()));
        assert_eq!((dire(25.0 * MINUTE), dire(CANNE), dire(5.0 * JOUR), dire(15.0 * AN)), ("25 min".into(), "2,6 mois".into(), "5 jours".into(), "15 ans".into()));
    }

    /// Un tirage sur un temps court est rare, sur un temps long presque sur ; et dix petits pas valent un grand.
    #[test]
    fn les_tirages_suivent_le_temps() {
        assert!((chance(COUP, CANNE) - COUP / CANNE).abs() < 1e-8);
        assert!(chance(20.0 * CANNE, CANNE) > 0.999_999);
        let dix = 1.0 - (1.0 - chance(JOUR, BAMBOU)).powi(10);
        assert!((dix - chance(10.0 * JOUR, BAMBOU)).abs() < 1e-12);
    }

    /// L'ordre des choses : ce qui presse et ce qui traine, comme dehors.
    #[test]
    fn les_durees_sont_vraies() {
        let chene = arbre(w::CHENE_BLANC) / AN;
        assert!((15.0..30.0).contains(&chene), "{chene}");
        assert!(BAMBOU < CANNE && CANNE < KOMBU && KOMBU < LIERRE && LIERRE < CACTUS && CACTUS < STALACTITE);
        assert!(cuisson(items::RAW_FISH) < cuisson(items::RAW_MEAT) && cuisson(items::RAW_BIRD) < cuisson(items::NENDO_BALL));
        assert!(gestation(crate::mobs::OKAMI) == 63.0 * JOUR && enfance(crate::mobs::UMIGAME) > 29.0 * AN);
        assert!(fonte_de_neige(3.0) == JOUR && prise_de_glace(5.0) == 5.0 * JOUR);
    }
}
