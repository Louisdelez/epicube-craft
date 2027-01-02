//! Ce que les blocs du jeu sont pour le vivant (fiche S8) : quelle culture du noyau chaque plant represente, de quelle terre
//! il sort, et ou se trouvent les mondes qui ne sont pas la Terre.
//!
//! Aucune loi de biologie ici : elles sont toutes dans `science::vivant`. Ce module ne fait que la traduction.
use crate::usa::dits::dit;
use crate::apport as ap;
use crate::blocks::{self, B};
use ::science::vivant::bete::{self, Bete, Fourrage};
use ::science::vivant::plante::Plante;

/// La culture du noyau que ce bloc represente (son mot dans `science::vivant::cultures`).
pub fn mot_de_culture(b: B) -> Option<&'static str> {
    // Les cultures du Japon, par leur numero de bloc.
    let japon = match b {
        blocks::WHEAT => Some("riz"),
        blocks::CARROT => Some("carotte"),
        blocks::SOY => Some("soja"),
        blocks::KABU => Some("navet"),
        blocks::STEM => Some("courge"),
        blocks::SUIKA_STEM => Some("pasteque"),
        blocks::TEA => Some("the"),
        blocks::KOKEMOMO => Some("airelle"),
        blocks::SATOKIBI => Some("canne"),
        _ => None,
    };
    if japon.is_some() {
        return japon;
    }
    // Les cultures des pays, par leur mot.
    let mot = ap::neuf(b)?.mot;
    Some(match mot {
        "plant_de_mais" => "mais",
        "plant_de_haricot" => "haricot",
        "plant_de_courge" => "courge",
        "plant_de_ble" => "ble_printemps",
        "plant_de_coton" => "coton",
        "plant_de_tournesol" => "tournesol",
        "plant_de_topinambour" => "topinambour",
        "plant_de_tomate" => "tomate",
        "plant_de_piment" => "piment",
        "plant_de_gombo" => "gombo",
        "plant_d_arachide" => "arachide",
        "plant_de_patate_douce" => "patate_douce",
        "pommes_de_terre" => "pomme_de_terre",
        "seigle" => "seigle",
        "orge" => "orge",
        "epeautre" => "epeautre",
        "lin" => "lin",
        "choux" => "chou",
        "poireaux" => "poireau",
        "oignons" => "oignon",
        "betteraves" => "betterave",
        "vigne" => "vigne",
        "crocus_a_safran" => "safran",
        "gentiane_jaune" => "gentiane",
        "plant_de_riz" | "plant_manoomin" => "riz",
        "plant_de_daikon" => "daikon",
        _ => return None,
    })
}

/// Les cultures que la vraie terre suit. Le the, l'airelle et la canne sont des plantes qui restent en place : le jeu les
/// garde a son ancienne regle.
pub fn suivie(b: B) -> bool {
    matches!(b, blocks::WHEAT | blocks::CARROT | blocks::SOY | blocks::KABU) || blocks::is_stem(b) || ap::culture_de(b)
}

/// Le dernier stade du bloc : huit stades, mais quatre pour le kabu.
pub fn mur(b: B) -> u8 {
    if b == blocks::KABU { blocks::KABU_RIPE } else { blocks::CROP_RIPE }
}

/// Le stade que ce bloc-la montre pour cette plante.
pub fn stade_du_bloc(b: B, p: &Plante) -> u8 {
    let s = stade(p);
    if b == blocks::KABU { s * blocks::KABU_RIPE / blocks::CROP_RIPE } else { s }
}

/// Le stade de plante (0 a 2) qu'un bloc deja en place represente ; None pour une graine qui vient d'etre mise en terre.
pub fn stade_de_plante(b: B, stade: u8) -> Option<f64> {
    let s = (stade.min(mur(b)) as f64 * blocks::CROP_RIPE as f64 / mur(b) as f64).ceil();
    (s > 0.0).then_some(if s < 5.0 { s / 5.0 } else { 1.0 + (s - 5.0) / 2.0 })
}

/// Le stade qu'un bloc de culture doit montrer (0 a 7) d'apres l'etat de la plante.
pub fn stade(p: &Plante) -> u8 {
    if p.morte.is_some() {
        return 0;
    }
    // De la graine a la fleur, les cinq premiers stades ; de la fleur a la maturite, les trois derniers.
    let x = if p.stade < 1.0 { (p.stade.max(0.0) / 1.0) * 5.0 } else { 5.0 + (p.stade - 1.0).min(1.0) * 2.0 };
    (x.round() as u8).min(blocks::CROP_RIPE)
}

/// Ou en est une plante : une phrase connue, donc traduite chez le joueur.
pub fn fiche_de_la_plante(p: &Plante) -> String {
    let nom = p.culture().nom;
    let (jours, masse) = (format!("{:.0}", p.age), format!("{:.0}", p.masse()));
    if let Some(f) = p.morte {
        dit("{} : la plante est morte. La cause : {}.", &[nom, dit_du_frein(f)])
    } else if p.stade < 0.0 {
        dit("{} : la graine attend depuis {} jours.", &[nom, &jours])
    } else if p.stade < 1.0 {
        dit("{} : elle pousse ({} %), {} jours, {} g par mètre carré.", &[nom, &format!("{:.0}", 100.0 * p.stade), &jours, &masse])
    } else if p.stade < 2.0 {
        dit("{} : elle remplit sa récolte ({} %), {} jours, {} g par mètre carré.", &[nom, &format!("{:.0}", 100.0 * (p.stade - 1.0)), &jours, &masse])
    } else {
        dit("{} : à maturité, {} jours, {} g par mètre carré.", &[nom, &jours, &masse])
    }
}

/// Ce qu'un frein est, en clair.
pub fn dit_du_frein(f: ::science::vivant::plante::Frein) -> &'static str {
    use ::science::vivant::plante::Frein as F;
    match f {
        F::Froid => "le froid",
        F::Chaleur => "la chaleur",
        F::Ombre => "le manque de lumière",
        F::Soif => "la soif",
        F::Noyade => "l'eau qui la noie",
        F::Azote => "le manque d'azote",
        F::Phosphore => "le manque de phosphore",
        F::Potassium => "le manque de potasse",
        F::Acidite => "une terre trop acide ou trop calcaire",
        F::Abeilles => "le manque d'abeilles",
    }
}

/// De quoi la terre est faite sous ce bloc : sa texture (`science::vivant::sol::TEXTURES`), sa part de matiere organique et
/// son pH. Plus il pleut dans l'annee, plus la terre est acide et riche en humus (les sols lessives des pays humides).
pub fn terre_sous(dessous: B, pluie_annuelle: f64) -> (u8, f64, f64) {
    let mot = ap::neuf(dessous).map_or("", |n| n.mot);
    let (sorte, base_org, base_ph) = match dessous {
        blocks::SAND => (1, 0.004, 7.2),
        blocks::GRAVEL => (5, 0.004, 7.0),
        blocks::DIRT | blocks::GRASS | blocks::FARMLAND => (0, 0.022, 6.5),
        _ => match mot {
            "tourbe" => (4, 0.300, 4.6),
            "terre_rouge" => (2, 0.012, 6.0),
            "sable_de_gypse" | "sable_bitumineux" => (1, 0.003, 7.8),
            "sable_de_corail" => (1, 0.003, 8.4),
            "croute_de_sel" => (1, 0.002, 8.2),
            // Les autres terres des pays : une terre ordinaire ; tout le reste (roche, neige) : une terre maigre.
            _ if ap::terre(dessous) => (0, 0.022, 6.5),
            _ => (2, 0.012, 6.8),
        },
    };
    // Mille millimetres de plus dans l'annee : un demi-point de pH en moins, et un cinquieme d'humus en plus.
    let x = (pluie_annuelle / 1000.0).clamp(0.0, 3.0);
    (sorte, base_org * (1.0 + 0.2 * x), (base_ph - 0.5 * (x - 0.8)).clamp(4.2, 8.2))
}

/// Ou se trouve un monde qui n'est pas la Terre : sa latitude et sa longitude, pour en prendre le climat.
pub fn lieu_du_monde(d: crate::terre::Terre) -> (f64, f64) {
    match d {
        crate::terre::USA => (41.0, -93.5),
        crate::terre::SUISSE => (46.8, 8.2),
        // Le Japon et les mondes sans lieu : la plaine du Kanto.
        _ => (36.0, 139.5),
    }
}

#[cfg(test)]
mod essai {
    use super::*;
    use ::science::vivant::cultures;

    /// Chaque mot que ce module rend est bien une culture du noyau.
    #[test]
    fn chaque_culture_du_jeu_existe() {
        let mut vus = 0;
        for b in (0..512).chain(ap::BLOCS..ap::BLOCS_END) {
            if let Some(mot) = mot_de_culture(b) {
                assert!(cultures::culture(mot).is_some(), "{b} : {mot} n'est pas une culture du noyau");
                vus += 1;
            }
        }
        assert!(vus >= 25, "trop peu de cultures reconnues : {vus}");
    }

    /// Toute culture du jeu (un bloc de genre Culture) a sa culture au noyau.
    #[test]
    fn aucune_culture_du_jeu_n_est_oubliee() {
        let manquent: Vec<&str> = (ap::BLOCS..ap::BLOCS_END)
            .filter(|b| ap::culture_de(*b) && mot_de_culture(*b).is_none())
            .filter_map(|b| ap::neuf(b).map(|n| n.mot))
            .collect();
        assert!(manquent.is_empty(), "sans culture au noyau : {manquent:?}");
    }

    /// La terre d'un pays humide est plus acide que celle d'un pays sec.
    #[test]
    fn la_pluie_acidifie() {
        let sec = terre_sous(blocks::DIRT, 300.0);
        let humide = terre_sous(blocks::DIRT, 2500.0);
        assert!(humide.2 < sec.2 - 0.5 && humide.1 > sec.1);
        assert_eq!((sec.0, humide.0), (0, 0));
        assert_eq!(terre_sous(blocks::SAND, 800.0).0, 1);
    }
}

/// L'espece du noyau que cette creature du jeu represente, si c'est une bete de la ferme. (Le cheval, le lapin et les betes
/// sauvages gardent la regle du jeu.)
pub fn bete_de_ferme(e: crate::mobs::Espece) -> Option<u8> {
    use crate::suisse::betes as su;
    use crate::usa::betes as us;
    bete::espece(match e {
        us::VACHE | su::VACHE_BRUNE | su::VACHE_TACHETEE | su::VACHE_D_HERENS => "vache",
        us::MOUTON | su::NEZ_NOIR => "mouton",
        crate::mobs::YAGI | su::CHEVRE_COL_NOIR => "chevre",
        us::COCHON => "cochon",
        us::POULE => "poule",
        _ => return None,
    })
}

/// Ce qu'un objet du jeu est pour une bete : le fourrage, et les kilos de matiere seche d'un seul.
pub fn fourrage(id: crate::items::Id) -> Option<(Fourrage, f64)> {
    let b = id as B;
    let f = match id {
        ap::FOIN => bete::FOIN,
        ap::GERBE_BLE => Fourrage::melange(&[(bete::GRAIN_BLE, 0.45), (bete::PAILLE, 0.55)]),
        ap::EPI_MAIS | ap::GRAINS_MAIS => bete::GRAIN_MAIS,
        ap::GRAINS_BLE | ap::GRAINS_SEIGLE => bete::GRAIN_BLE,
        ap::GRAINS_ORGE => bete::GRAIN_ORGE,
        ap::GRAINES_TOURNESOL => bete::TOURNESOL,
        ap::BETTERAVE | ap::TOPINAMBOUR_TUBERCULE | ap::COURGE_FRUIT => bete::RACINE,
        ap::CHOU | ap::POIREAU => bete::CHOU,
        crate::items::CARROT_ITEM => bete::RACINE,
        _ if b == ap::BOTTE_FOIN => bete::FOIN,
        _ if b == ap::BOTTE_BLE => Fourrage::melange(&[(bete::GRAIN_BLE, 0.45), (bete::PAILLE, 0.55)]),
        _ if b == blocks::WARA => bete::PAILLE,
        _ => return None,
    };
    Some((f, f.ms * crate::pesee::kilos(&crate::items::Stack::new(id, 1))))
}

/// Ce qu'on sait d'une bete en la regardant de pres.
pub struct Vue<'a> {
    pub bete: &'a Bete,
    pub lait: f64,
    pub laine: f64,
    /// La part de ce qu'il lui faut qu'elle a trouvee au dernier jour, et les jours de vivres qui lui restent.
    pub repue: f64,
    pub vivres: f64,
    /// Ce qu'elle donne au regard de sa race.
    pub vaut: f64,
}

/// La fiche d'une bete, en quelques lignes.
pub fn fiche_de_la_bete(nom: &str, v: &Vue) -> Vec<String> {
    let q = v.bete;
    let e = q.espece();
    let sexe = if q.femelle { "femelle" } else { "mâle" };
    let mut l = vec![dit("{} : {}, {} jours, {} kg", &[nom, sexe, &format!("{:.0}", q.age), &format!("{:.*}", if q.masse < 10.0 { 1 } else { 0 }, q.masse)])];
    if let Some(t) = q.pleine {
        l.push(dit("Un petit est en route : encore {} jours.", &[&format!("{:.0}", (e.gestation - t).max(0.0).ceil())]));
    }
    if e.lait > 0.0 && q.femelle && q.age >= e.puberte {
        l.push(if q.traite.is_some() { dit("Au pis : {} L de lait.", &[&format!("{:.1}", v.lait)]) } else { dit("Pas de lait : il lui faut d'abord un petit.", &[]) });
    }
    if e.laine > 0.0 {
        l.push(dit("Sur le dos : {} kg de laine.", &[&format!("{:.1}", v.laine)]));
    }
    if q.age >= e.puberte && (v.vaut - 1.0).abs() >= 0.05 && (e.lait > 0.0 || e.laine > 0.0 || e.oeufs > 0.0) {
        l.push(dit("Elle donne {} % de ce que donne sa race ; une part passera à ses petits.", &[&format!("{:.0}", 100.0 * v.vaut)]));
    }
    l.push(if v.repue >= 0.95 {
        dit("Elle mange à sa faim ; vivres devant elle : {} jours.", &[&format!("{:.0}", v.vivres)])
    } else {
        dit("Elle ne trouve que {} % de ce qu'il lui faut : du foin, du grain ou un pré plus grand.", &[&format!("{:.0}", 100.0 * v.repue)])
    });
    if q.masse < 0.85 * q.plus_lourde {
        l.push(dit("Elle a maigri de {} kg.", &[&format!("{:.0}", q.plus_lourde - q.masse)]));
    }
    l
}
