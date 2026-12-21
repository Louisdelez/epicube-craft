//! Les douze premieres recettes croisees de la Suisse (lot M14) : chacune demande une matiere de la Suisse et une
//! d'un autre pays, du Japon ou des USA. Elles se font sur n'importe quel etabli ; ce qu'elles font est dans le
//! serveur (les montres et l'horloge de gare dans `horlogerie`, la couverture avec le sac de couchage).
use crate::apport::*;
use crate::craft::{add, add_any, Recipe};
use crate::items::{self, Id, COOKED_RICE, PEARL, STRING, TAMAHAGANE, WASHI};
use crate::woods;

/// Un pays dont une recette demande une matiere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum De {
    Japon,
    Usa,
}

/// Les douze : l'objet, sa matiere de l'autre pays (et lequel), sa matiere de la Suisse.
pub fn liste_croisee() -> [(Id, De, Id, Id); 12] {
    let (arole, hinoki) = (woods::log(woods::AROLE) as Id, woods::planks(woods::HINOKI) as Id);
    [
        (MONTRE_LAQUEE, De::Japon, crate::blocks::URUSHI_KAI as Id, MOUVEMENT),
        (PIOLET_ARETE, De::Japon, TAMAHAGANE, arole),
        (CLOCHETTE_CIMES, De::Japon, PEARL, CRISTAL_ROCHE),
        (LANTERNE_NEIGE as Id, De::Japon, WASHI, CRISTAL_ROCHE),
        (BOITE_SECRET as Id, De::Japon, hinoki, MOUVEMENT),
        (RIZ_GRATINE, De::Japon, COOKED_RICE, ALPAGE_JEUNE),
        (MONTRE_CHEMINOT, De::Usa, CUIR_BISON, MOUVEMENT),
        (HORLOGE_GARE as Id, De::Usa, BORAX, MOUVEMENT),
        (SAC_GUIDE, De::Usa, CUIR_BISON, LAINE_NEZ_NOIR),
        (LUNETTES_NEIGE, De::Usa, TURQUOISE, CRISTAL_ROCHE),
        (COUVERTURE_REFUGE, De::Usa, COTON_FIL, LAINE_NEZ_NOIR),
        (BURGER_ALPAGE, De::Usa, BISON_GRILLE, ALPAGE_JEUNE),
    ]
}

pub fn recettes(v: &mut Vec<Recipe>) {
    let (arole, hinoki) = (woods::log(woods::AROLE) as Id, woods::planks(woods::HINOKI) as Id);
    let urushi = crate::blocks::URUSHI_KAI as Id;
    add_any(v, &[urushi, MOUVEMENT, items::GOLD_INGOT], MONTRE_LAQUEE, 1);
    add(v, &["TTT", " A ", " A "], &[('T', TAMAHAGANE), ('A', arole)], PIOLET_ARETE, 1);
    add(v, &[" C ", "CPC"], &[('C', CRISTAL_ROCHE), ('P', PEARL)], CLOCHETTE_CIMES, 1);
    add(v, &["WWW", "WCW", "WWW"], &[('W', WASHI), ('C', CRISTAL_ROCHE)], LANTERNE_NEIGE as Id, 2);
    add(v, &["HHH", "HMH", "HHH"], &[('H', hinoki), ('M', MOUVEMENT)], BOITE_SECRET as Id, 1);
    add_any(v, &[COOKED_RICE, ALPAGE_JEUNE, crate::items::BOWL], RIZ_GRATINE, 1);
    add_any(v, &[CUIR_BISON, MOUVEMENT, items::IRON_INGOT], MONTRE_CHEMINOT, 1);
    add(v, &["GBG", "GMG", "GBG"], &[('G', crate::blocks::GLASS as Id), ('B', BORAX), ('M', MOUVEMENT)], HORLOGE_GARE as Id, 1);
    add(v, &["CLC", "C C", "CCC"], &[('C', CUIR_BISON), ('L', LAINE_NEZ_NOIR)], SAC_GUIDE, 1);
    add(v, &["K K", "TST"], &[('K', CRISTAL_ROCHE), ('T', TURQUOISE), ('S', STRING)], LUNETTES_NEIGE, 1);
    add(v, &["LLL", "CCC"], &[('L', LAINE_NEZ_NOIR), ('C', COTON_FIL)], COUVERTURE_REFUGE, 1);
    add_any(v, &[BISON_GRILLE, ALPAGE_JEUNE, PAIN_SEIGLE], BURGER_ALPAGE, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::recipes;

    /// M14 : chacune des douze a une seule recette, qui demande sa matiere de la Suisse et celle de l'autre pays ; la matiere
    /// suisse vient de Suisse, l'autre du Japon ou des USA.
    #[test]
    fn chacune_demande_ses_pays() {
        let pays = |id: Id| pays_de(id).unwrap_or("japon");
        for (sortie, de, autre, suisse) in liste_croisee() {
            let l: Vec<&Recipe> = recipes().iter().filter(|r| r.out == sortie).collect();
            assert_eq!(l.len(), 1, "{}", items::name(sortie));
            assert!(l[0].cells.contains(&autre) && l[0].cells.contains(&suisse), "{}", items::name(sortie));
            assert_eq!(pays(suisse), "suisse", "{}", items::name(suisse));
            assert_eq!(pays(autre), if de == De::Japon { "japon" } else { "usa" }, "{}", items::name(autre));
            assert_eq!(pays(sortie), "suisse");
        }
        // Six avec le Japon, six avec les USA.
        assert_eq!(liste_croisee().iter().filter(|x| x.1 == De::Japon).count(), 6);
    }
}
