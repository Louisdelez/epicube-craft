//! Les objets croises de la Suisse : les douze premieres (lot M14), les douze autres et les six luxes a trois pays
//! (lot M15). Chacune demande une matiere de la Suisse et une
//! d'un autre pays, du Japon ou des USA ; un luxe demande les trois. Leur schema est dans la bibliotheque ; ce qu'ils font est dans le
//! serveur (les montres et l'horloge de gare dans `horlogerie`, la couverture avec le sac de couchage, le reste dans
//! `suisse_objets`).
use crate::apport::*;
use crate::blocks;
use crate::ishi;
use crate::items::{self, Id, COOKED_RICE, PEARL, TAMAHAGANE, WASHI};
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

/// Les douze de l'etape 5 : comme les premieres.
pub fn liste_seconde() -> [(Id, De, Id, Id); 12] {
    let p = |e| woods::planks(e) as Id;
    [
        (SERVANTE_THE, De::Japon, blocks::BAMBOO as Id, MOUVEMENT),
        (SKIS_LAQUES, De::Japon, blocks::URUSHI_KAI as Id, p(woods::FRENE)),
        (TABLE_CAQUELON as Id, De::Japon, blocks::GOZA as Id, CATELLES as Id),
        (PARAVENT as Id, De::Japon, WASHI, ishi::block(ishi::SGRAFFITO) as Id),
        (CHOCOLAT_THE, De::Japon, blocks::TEA as Id, CHOCOLAT_LAIT),
        (JARDIN_POCHE as Id, De::Japon, blocks::HAIGOKE as Id, EDELWEISS as Id),
        (BOB, De::Usa, p(woods::HICKORY), p(woods::FRENE)),
        (GRANDE_CABINE, De::Usa, TOILE_CIREE, PYLONE as Id),
        (PONT_SUSPENDU, De::Usa, p(woods::HICKORY), PYLONE as Id),
        (ACCORDEON, De::Usa, p(woods::ERABLE), p(woods::AROLE)),
        (TABLETTE_PACANES, De::Usa, NOIX_PECAN, CHOCOLAT_LAIT),
        (CHOCOLAT_ERABLE, De::Usa, SIROP_ERABLE, CHOCOLAT_LAIT),
    ]
}

/// Les six luxes : l'objet, sa matiere du Japon, celle des USA, celle de la Suisse.
pub fn trois_pays() -> [(Id, Id, Id, Id); 6] {
    [
        (PLANETAIRE as Id, PEARL, TURQUOISE, MOUVEMENT),
        (POSTE_MONDES as Id, WASHI, CUIR_BISON, COR_POSTILLON),
        // Le petrole, et pas l'asphalte du Jura : sans les USA, pas d'Express.
        (EXPRESS_CIMES, TAMAHAGANE, PETROLE, ROUAGE),
        (VITRAIL_HEURES as Id, crate::yomi::SEKIEI, BORAX, CRISTAL_ROCHE),
        (BANQUET as Id, COOKED_RICE, GRAINS_MAIS, ALPAGE_MI_VIEILLE),
        (BOUQUET_FINAL, items::IO, BORAX, CRISTAL_ROCHE),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M14 : chacune des douze a une seule recette, qui demande sa matiere de la Suisse et celle de l'autre pays ; la matiere
    /// suisse vient de Suisse, l'autre du Japon ou des USA.
    #[test]
    fn chacune_demande_ses_pays() {
        let pays = |id: Id| pays_de(id).unwrap_or("japon");
        let mut sans = Vec::new();
        for (sortie, de, autre, suisse) in liste_croisee().into_iter().chain(liste_seconde()) {
            sans.extend([autre, suisse].into_iter().filter(|m| !crate::modeles::demande(sortie, *m)).map(|m| format!("{} : {}", items::name(sortie), items::name(m))));
            assert_eq!(pays(suisse), "suisse", "{}", items::name(suisse));
            assert_eq!(pays(autre), if de == De::Japon { "japon" } else { "usa" }, "{}", items::name(autre));
            assert_eq!(pays(sortie), "suisse");
        }
        assert!(sans.is_empty(), "{sans:?}");
        // Six avec le Japon, six avec les USA.
        assert_eq!(liste_croisee().iter().filter(|x| x.1 == De::Japon).count(), 6);
    }

    /// M15 : chaque luxe a une recette, et elle demande les trois pays. L'Express ne se fait pas a l'asphalte du Jura.
    #[test]
    fn un_luxe_demande_trois_pays() {
        let mut sans = Vec::new();
        for (sortie, japon, usa, suisse) in trois_pays() {
            for (m, pays) in [(japon, None), (usa, Some("usa")), (suisse, Some("suisse"))] {
                if !crate::modeles::demande(sortie, m) {
                    sans.push(format!("{} : {}", items::name(sortie), items::name(m)));
                }
                assert_eq!(pays_de(m), pays, "{}", items::name(m));
            }
        }
        assert!(sans.is_empty(), "{sans:?}");
        assert!(!crate::modeles::demande(EXPRESS_CIMES, ASPHALTE));
        assert_eq!(liste_croisee().len() + liste_seconde().len() + trois_pays().len(), 30, "X31 a X60");
        // Un objet croise n'est jamais le plus fort au combat.
        let fort = |id: Id| objet_de(id).map_or(0.0, |o| o.arme.0);
        for id in liste_seconde().iter().map(|x| x.0).chain(trois_pays().iter().map(|x| x.0)) {
            assert!(fort(id) < 6.0, "{}", items::name(id));
        }
    }
}
