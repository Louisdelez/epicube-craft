//! Ce que le feu fait des choses des USA, ses roches qui valent la pierre de muraille, et les trente objets croises (O10 a O12) dont le
//! schema demande une matiere du Japon et une des USA.
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::items::{self, Id};
use crate::woods;

/// Les roches d'Amerique qui valent la pierre de muraille pour les outils et le four.
pub const ROCHES: [usize; 5] = [GRANITE_GRIS, GRES_ROUGE, GRES_CREME, CALCAIRE, ARDOISE_BLEUE];

/// Les trente recettes croisees (lots O10 a O12) : l'objet, sa matiere du Japon, sa matiere des USA. L'email est la
/// pour ses seize couleurs.
pub fn liste_croisee() -> [(Id, Id, Id); 30] {
    [
        (BOUSSOLE_RIVES, items::PEARL, TURQUOISE),
        (ATLAS, items::WASHI, CUIR_BISON),
        (SAC_COUCHAGE, GOZA as Id, COTON_FIL),
        (BATTE_LAQUEE, URUSHI_KAI as Id, BATTE),
        (SOUDURE, items::TAMAHAGANE, BORAX),
        (POP_CORN, items::SOY_BEANS, GRAINS_MAIS),
        (TELEGRAPHE_PORTAILS as Id, BAMBOO as Id, PETROLE),
        (MALLE_JUMELLE as Id, URUSHI_KAI as Id, woods::log(woods::HICKORY) as Id),
        (MONTGOLFIERE, items::WASHI, COTON_FIL),
        (CANOE_LAQUE, URUSHI_KAI as Id, ECORCE_BOULEAU),
        (WAGON_SALON, woods::planks(woods::SUGI) as Id, TOILE_CIREE),
        (LOCO_PACIFIQUE, items::TAMAHAGANE, PETROLE),
        (SELLE_ETRIERS, URUSHI_KAI as Id, CUIR_BISON),
        (MANTEAU_PLUIE, WARA as Id, TOILE_CIREE),
        (EMAIL as Id, ishi::block(ishi::SEKIEI) as Id, BORAX),
        (SHOJI_VERRE as Id, woods::planks(woods::SUGI) as Id, BORAX),
        (PANNEAU_SERRE as Id, BAMBOO as Id, BORAX),
        (VASE_TURQUOISE as Id, URUSHI_KAI as Id, TURQUOISE),
        (BAIN_BOIS as Id, woods::planks(woods::HINOKI) as Id, woods::planks(woods::SEQUOIA_COTIER) as Id),
        (LAMPE_TEMPETE as Id, items::WASHI, PETROLE),
        (HANABI_VERT, items::IO, BORAX),
        (CERF_VOLANT as Id, BAMBOO as Id, COTON_FIL),
        (COURTEPOINTE as Id, SATSUKI as Id, COTON_FIL),
        (COMPOST, HAIGOKE as Id, GYPSE as Id),
        (BOITE_MUSIQUE as Id, BAMBOO as Id, woods::planks(woods::ERABLE) as Id),
        (TABLE_BILLES as Id, BAMBOO as Id, woods::planks(woods::ERABLE) as Id),
        (BENTO_VOYAGEUR, items::COOKED_RICE, DINDE_ROTIE),
        (ROULEAU_AVOCAT, items::NORI, AVOCAT),
        (DAIFUKU, items::MOCHI, BAIES_CANNEBERGE),
        (CREPES_THE, items::DRIED_TEA, SIROP_ERABLE),
    ]
}

/// Ce que donne le four.
pub fn cuit(id: Id) -> Option<Id> {
    Some(match id {
        EPI_MAIS => MAIS_GRILLE,
        COURGE_FRUIT => COURGE_ROTIE,
        TOPINAMBOUR_TUBERCULE => TOPINAMBOUR_CUIT,
        BOEUF_CRU => BOEUF_GRILLE,
        PORC_CRU => PORC_GRILLE,
        DINDE_CRUE => DINDE_ROTIE,
        BISON_CRU => BISON_GRILLE,
        GIBIER_CRU => GIBIER_GRILLE,
        ALLIGATOR_CRU => ALLIGATOR_GRILLE,
        HOMARD_CRU => HOMARD_CUIT,
        CRABE_CRU => CRABE_CUIT,
        POISSON_CHAT => POISSON_CHAT_GRILLE,
        ACHIGAN => ACHIGAN_GRILLE,
        PATATE_DOUCE => PATATE_DOUCE_ROTIE,
        COEUR_AGAVE => AGAVE_CONFIT,
        SEAU_SEVE => SIROP_ERABLE,
        x if x == MINERAI_BORAX as Id => BORAX,
        x if x == GYPSE as Id || x == SABLE_GYPSE as Id => ishi::block(PLATRE) as Id,
        x if x == TERRE_ROUGE as Id => ishi::block(BRIQUE_ROUGE) as Id,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::smelt;

    /// O10 a O12 : chacune des trente demande au moins une matiere de chaque pays, et aucune autre recette ne s'en passe.
    #[test]
    fn les_recettes_croisees_demandent_les_deux_pays() {
        let du_japon = |id: Id| id < crate::registre::PAYS;
        let mut sans = Vec::new();
        for (sortie, japon, usa) in liste_croisee() {
            sans.extend([japon, usa].into_iter().filter(|m| !crate::modeles::demande(sortie, *m)).map(|m| format!("{} : {}", items::name(sortie), items::name(m))));
            assert!(du_japon(japon) && !du_japon(usa));
        }
        assert!(sans.is_empty(), "{sans:?}");
    }

    /// Chaque objet neuf s'obtient : d'une recette, du four, d'une bete, d'un bloc, d'un marchand ; chaque famille de
    /// pierre et chaque poste a sa recette.
    /// O8 : quarante plats au moins, et aucun n'est meilleur que tous les autres : le plus nourrissant ne rassasie pas
    /// le plus longtemps, et le Japon garde les siens.
    #[test]
    fn aucun_plat_n_est_le_meilleur() {
        let plats: Vec<(Id, (f64, f64))> = crate::apport::objets().filter_map(|id| Some((id, items::meal(id)?))).collect();
        assert!(plats.len() >= 40, "{} plats", plats.len());
        let japon = [items::NABE, items::COOKED_MEAT, items::GOLDEN_DAIKON].map(|id| (id, items::meal(id).unwrap()));
        for (id, (faim, sat)) in &plats {
            assert!(*faim <= 12.0 && *sat <= 14.4, "{} : {faim} et {sat}", items::name(*id));
            assert!(plats.iter().chain(&japon).any(|(o, m)| o != id && (m.0 > *faim || m.1 > *sat)), "{} bat tout", items::name(*id));
            assert!(japon.iter().any(|(_, m)| m.0 > *faim || m.1 > *sat), "{} efface les plats du Japon", items::name(*id));
        }
    }

    #[test]
    fn rien_n_est_introuvable() {
        let fait = |id: Id| crate::modeles::de(id).is_some();
        let four: std::collections::HashSet<Id> = all_blocks().chain(objets()).filter_map(smelt).collect();
        let betes: std::collections::HashSet<Id> = crate::usa::betes::BETES.iter().flat_map(|b| b.butin.iter().map(|x| x.0)).collect();
        // Ce que rendent les champs et les roches, et la monnaie des marchands.
        let sol = [TURQUOISE, BORAX, SEL, PETROLE, DOLLAR, FRANC, GRAINS_MAIS, EPI_MAIS, HARICOTS, GRAINES_COURGE, COURGE_FRUIT, GRAINS_BLE, GERBE_BLE, GRAINES_COTON, COTON_FIL, GRAINES_TOURNESOL, TOPINAMBOUR_TUBERCULE, BAIES_CANNEBERGE, CRISTAL_ROCHE, QUARTZ_FUME, FLUORITE, ASPHALTE];
        // Ce qu'on cueille, ce qu'on entaille, ce que donnent la chasse et la peche (lots V4 a V7, V10 a V12).
        let cueilli = [MARTEAU_HENRY, HACHE_BUNYAN, LASSO_PECOS, BESACE_JOHNNY, FER_BALEINE, PALOURDES, ECORCE_BOULEAU, PLAN_TELEGRAPHE, BILLET, FIGUE_BARBARIE, COEUR_AGAVE, NOIX_PECAN, AVOCAT, MYRTILLES, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MANOOMIN, SEAU_SEVE, MIKAN, GRAINES_KUZU];
        let machine: std::collections::HashSet<Id> = crate::usa::machines::RECETTES.iter().map(|r| r.sort).collect();
        let d_amerique = |id: Id| crate::apport::pays_de(id).is_none_or(|p| p == "usa");
        for id in (OBJETS..OBJETS_END).filter(|id| d_amerique(*id)) {
            assert!(machine.contains(&id) || fait(id) || four.contains(&id) || betes.contains(&id) || sol.contains(&id) || cueilli.contains(&id), "{} est introuvable", items::name(id));
        }
        for b in (FAUTEUIL_BASCULE..BLOCS_END).filter(|b| *b != EMPREINTE && d_amerique(*b as Id)) {
            assert!(fait(b as Id), "{}", items::name(b as Id));
        }
        for k in GRANITE_GRIS_TAILLE..=TERRE_CUITE {
            let b = ishi::block(k) as Id;
            let roche = ROCHES.contains(&k);
            assert!(fait(b) || four.contains(&b) || roche, "{}", items::name(b));
        }
        for p in POSTE_FERMIER..=POSTE_CUISINIER {
            assert!(fait(p as Id), "{}", items::name(p as Id));
        }
    }

    fn all_blocks() -> impl Iterator<Item = Id> {
        crate::blocks::all_ids()
    }
}
