//! Les recettes croisees de la Suisse : les douze premieres (lot M14), les douze autres et les six luxes a trois pays
//! (lot M15). Chacune demande une matiere de la Suisse et une
//! d'un autre pays, du Japon ou des USA ; un luxe demande les trois. Elles se font sur n'importe quel etabli ; ce qu'elles font est dans le
//! serveur (les montres et l'horloge de gare dans `horlogerie`, la couverture avec le sac de couchage, le reste dans
//! `suisse_objets`).
use crate::apport::*;
use crate::craft::{add, add_any, Recipe};
use crate::blocks;
use crate::ishi;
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
    add_any(v, &[urushi, MOUVEMENT, items::GOLD_NUGGET], MONTRE_LAQUEE, 1);
    add(v, &["TTT", " A ", " A "], &[('T', TAMAHAGANE), ('A', arole)], PIOLET_ARETE, 1);
    add(v, &[" C ", "CPC"], &[('C', CRISTAL_ROCHE), ('P', PEARL)], CLOCHETTE_CIMES, 1);
    add(v, &["WWW", "WCW", "WWW"], &[('W', WASHI), ('C', CRISTAL_ROCHE)], LANTERNE_NEIGE as Id, 2);
    add(v, &["HHH", "HMH", "HHH"], &[('H', hinoki), ('M', MOUVEMENT)], BOITE_SECRET as Id, 1);
    add_any(v, &[COOKED_RICE, ALPAGE_JEUNE, crate::items::BOWL], RIZ_GRATINE, 1);
    add_any(v, &[CUIR_BISON, MOUVEMENT, items::IRON_NUGGET], MONTRE_CHEMINOT, 1);
    add(v, &["GBG", "GMG", "GBG"], &[('G', crate::blocks::GLASS as Id), ('B', BORAX), ('M', MOUVEMENT)], HORLOGE_GARE as Id, 1);
    add(v, &["CLC", "C C", "CCC"], &[('C', CUIR_BISON), ('L', LAINE_NEZ_NOIR)], SAC_GUIDE, 1);
    add(v, &["K K", "TST"], &[('K', CRISTAL_ROCHE), ('T', TURQUOISE), ('S', STRING)], LUNETTES_NEIGE, 1);
    add(v, &["LLL", "CCC"], &[('L', LAINE_NEZ_NOIR), ('C', COTON_FIL)], COUVERTURE_REFUGE, 1);
    add_any(v, &[BISON_GRILLE, ALPAGE_JEUNE, PAIN_SEIGLE], BURGER_ALPAGE, 1);
    recettes_secondes(v);
}

/// Les douze de l'etape 5 : comme les premieres.
pub fn liste_seconde() -> [(Id, De, Id, Id); 12] {
    let p = |e| woods::planks(e) as Id;
    [
        (SERVANTE_THE, De::Japon, blocks::BAMBOO as Id, MOUVEMENT),
        (SKIS_LAQUES, De::Japon, blocks::URUSHI_KAI as Id, p(woods::FRENE)),
        (TABLE_CAQUELON as Id, De::Japon, blocks::GOZA as Id, POELE as Id),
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

fn recettes_secondes(v: &mut Vec<Recipe>) {
    let p = |e| woods::planks(e) as Id;
    let (fer, laiton, hickory, frene) = (items::IRON_INGOT, items::COPPER_INGOT, p(woods::HICKORY), p(woods::FRENE));
    add(v, &[" B ", "BMB", "R R"], &[('B', blocks::BAMBOO as Id), ('M', MOUVEMENT), ('R', ROUAGE)], SERVANTE_THE, 1);
    add(v, &["FUF", "F F", "F F"], &[('F', frene), ('U', blocks::URUSHI_KAI as Id)], SKIS_LAQUES, 1);
    add(v, &["GGG", "LPL"], &[('G', blocks::GOZA as Id), ('L', LAINE_NEZ_NOIR), ('P', POELE as Id)], TABLE_CAQUELON as Id, 1);
    add(v, &["WWW", "WCW", "WWW"], &[('W', WASHI), ('C', ishi::block(ishi::SGRAFFITO) as Id)], PARAVENT as Id, 2);
    add_any(v, &[blocks::TEA as Id, CHOCOLAT_LAIT], CHOCOLAT_THE, 1);
    add(v, &["GGG", "GEG", "HHH"], &[('G', blocks::GLASS as Id), ('E', EDELWEISS as Id), ('H', blocks::HAIGOKE as Id)], JARDIN_POCHE as Id, 1);
    add(v, &["H H", "HHH", "FIF"], &[('H', hickory), ('F', frene), ('I', fer)], BOB, 1);
    add(v, &["TTT", "GPG", "CCC"], &[('T', TOILE_CIREE), ('G', blocks::GLASS as Id), ('P', PYLONE as Id), ('C', CABLE)], GRANDE_CABINE, 1);
    add(v, &["CPC", "HHH", "HHH"], &[('C', CABLE), ('P', PYLONE as Id), ('H', hickory)], PONT_SUSPENDU, 1);
    add(v, &["ELA", "ELA", "ELA"], &[('E', p(woods::ERABLE)), ('L', items::LEATHER), ('A', p(woods::AROLE))], ACCORDEON, 1);
    add_any(v, &[NOIX_PECAN, NOIX_PECAN, CHOCOLAT_LAIT], TABLETTE_PACANES, 2);
    add_any(v, &[SIROP_ERABLE, CHOCOLAT_LAIT, items::BOWL], CHOCOLAT_ERABLE, 1);
    // Les six luxes.
    add(v, &["TET", "OMO", "NNN"], &[('T', TURQUOISE), ('E', PEARL), ('O', laiton), ('M', MOUVEMENT), ('N', p(woods::NOYER))], PLANETAIRE as Id, 1);
    add(v, &["WWW", "CPC", "NNN"], &[('W', WASHI), ('C', CUIR_BISON), ('P', COR_POSTILLON), ('N', p(woods::NOYER))], POSTE_MONDES as Id, 1);
    add(v, &["TPT", "RKR"], &[('T', TAMAHAGANE), ('P', PETROLE), ('R', ROUAGE), ('K', items::FURNACE_CART)], EXPRESS_CIMES, 1);
    add(v, &["SBS", "BCB", "SBS"], &[('S', crate::yomi::SEKIEI), ('B', BORAX), ('C', CRISTAL_ROCHE)], VITRAIL_HEURES as Id, 4);
    add(v, &["RMR", "AAA", "LLL"], &[('R', COOKED_RICE), ('M', GRAINS_MAIS), ('A', ALPAGE_MI_VIEILLE), ('L', FIBRE_LIN)], BANQUET as Id, 1);
    add(v, &["IBC", "WWW", "GGG"], &[('I', items::IO), ('B', BORAX), ('C', CRISTAL_ROCHE), ('W', WASHI), ('G', items::SPORE)], BOUQUET_FINAL, 3);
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
        for (sortie, de, autre, suisse) in liste_croisee().into_iter().chain(liste_seconde()) {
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

    /// M15 : chaque luxe a une recette, et elle demande les trois pays. L'Express ne se fait pas a l'asphalte du Jura.
    #[test]
    fn un_luxe_demande_trois_pays() {
        for (sortie, japon, usa, suisse) in trois_pays() {
            let l: Vec<&Recipe> = recipes().iter().filter(|r| r.out == sortie).collect();
            assert_eq!(l.len(), 1, "{}", items::name(sortie));
            for (m, pays) in [(japon, None), (usa, Some("usa")), (suisse, Some("suisse"))] {
                assert!(l[0].cells.contains(&m), "{} : {}", items::name(sortie), items::name(m));
                assert_eq!(pays_de(m), pays, "{}", items::name(m));
            }
        }
        assert!(!recipes().iter().any(|r| r.out == EXPRESS_CIMES && r.cells.contains(&ASPHALTE)));
        assert_eq!(liste_croisee().len() + liste_seconde().len() + trois_pays().len(), 30, "X31 a X60");
        // Un objet croise n'est jamais le plus fort au combat.
        let fort = |id: Id| objet_de(id).map_or(0.0, |o| o.arme.0);
        for id in liste_seconde().iter().map(|x| x.0).chain(trois_pays().iter().map(|x| x.0)) {
            assert!(fort(id) < 6.0, "{}", items::name(id));
        }
    }
}
