//! La cuisine de la Suisse (lot M11) et son chocolat (M7).
//!
//! Le chocolat : les feves viennent d'ailleurs (le kakao du Japon, ou l'epicier). On les torrefie, on les broie, puis
//! la **conche** petrit la pate longtemps ; du lait en fait du chocolat au lait. Il donne de l'elan plus qu'il ne
//! nourrit : c'est la ration du marcheur.
//!
//! Trente-six plats, par region ; aucun n'est le meilleur en tout. Deux se mangent ensemble (`server::table`) : la
//! **fondue**, au caquelon, faite au jus de raisin ; la **raclette**, a la demi-meule posee face au feu.
use crate::apport::*;
use crate::craft::{add, add_any, Recipe};
use crate::items::*;
use crate::temps::{HEURE, JOUR, MINUTE};
use crate::usa::machines::Recette;

const fn r(machine: crate::blocks::B, entre: Id, sort: Id, n: u8, temps: f64) -> Recette {
    Recette { machine, entre, sort, n, temps }
}

/// Ce que font les machines de la cuisine suisse. Conche : c'est le plus long, comme en vrai.
pub static RECETTES: &[Recette] = &[
    r(TORREFACTEUR, KAKAO_MAME, FEVES_TORREFIEES, 1, 25.0 * MINUTE),
    r(BROYEUR, FEVES_TORREFIEES, PATE_CACAO, 1, 8.0),
    r(CONCHE, PATE_CACAO, CHOCOLAT_NOIR, 2, 24.0 * HEURE),
    // Le poele chauffe la piece, et cuit doucement.
    r(POELE, CHATAIGNE, CHATAIGNES_GRILLEES, 1, 25.0 * MINUTE),
    r(POELE, POMME_DE_TERRE, POMME_DE_TERRE_CUITE, 1, 45.0 * MINUTE),
    r(POELE, PRESURE, SERAC_GRILLE, 1, 10.0 * MINUTE),
    // La viande sechee des vallees et des Grisons, a la claie : dix semaines.
    r(SECHOIR, RAW_MEAT, VIANDE_GRISONS, 1, 70.0 * JOUR),
    r(SECHOIR, BOEUF_CRU, VIANDE_GRISONS, 2, 70.0 * JOUR),
];

/// Le broyeur et la conche se tournent a la main ou a la roue.
pub fn sans_feu(machine: crate::blocks::B) -> bool {
    matches!(machine, BROYEUR | CONCHE)
}

/// Les trente-six plats, du Plateau aux jours de fete.
pub static PLATS: [Id; 36] = [
    ROSTI, EMINCE, TRESSE, MUESLI, SOUPE_ORGE, CHOUCROUTE, // le Plateau
    PAPET, FILETS_PERCHE, GATEAU_FROMAGE, TAILLE, MALAKOFF, SOUPE_LEGUMES, // l'Ouest
    MACARONIS, CAQUELON as Id, RACLETTE, MERINGUES, SERAC_GRILLE, // les alpages
    PAIN_SEIGLE, ASSIETTE_SECHEE, CHOLERA, TARTE_ABRICOTS, RISOTTO_SAFRAN, // les grandes vallees
    CAPUNS, SOUPE_GRISONS, VIANDE_GRISONS, PIZOKEL, TOURTE_NOIX, // l'Est
    POLENTA, BRASATO, PAIN_CHATAIGNES, MINESTRONE, TOURTE_PAIN, // le Tessin
    BISCOME, PAIN_ANIS, SOUPE_AOUT, GATEAU_ROIS, // les fetes
];

/// Ces plats se servent au bol, et le rendent.
pub fn au_bol(id: Id) -> bool {
    matches!(id, EMINCE | MUESLI | SOUPE_ORGE | CHOUCROUTE | PAPET | SOUPE_LEGUMES | MACARONIS | RISOTTO_SAFRAN | SOUPE_GRISONS | PIZOKEL | POLENTA | BRASATO | MINESTRONE | SOUPE_AOUT)
}

/// Le pain qu'on trempe dans la fondue.
pub fn pain(id: Id) -> bool {
    matches!(id, BREAD | PAIN | PAIN_SEIGLE | TRESSE | LEVAIN | PAIN_CHATAIGNES)
}

/// Le fromage qui fond bien : jeune ou mi-vieux.
pub fn fond(id: Id) -> bool {
    matches!(id, PATE_MOLLE_JEUNE | RACLER_JEUNE | RACLER_MI_VIEUX | ALPAGE_JEUNE | ALPAGE_MI_VIEILLE)
}

/// Les parts d'une fondue, et ceux qui peuvent y tremper leur pain.
pub const PARTS: u8 = 6;
/// Le bon moment pour remonter le pain, en ticks apres l'avoir plonge.
pub const FIL: std::ops::RangeInclusive<u64> = 24..=60;

/// Ce que tient chaud une fondue, en ticks, selon combien l'on est autour.
pub fn chaleur(convives: usize) -> u32 {
    1200 * convives.clamp(1, 6) as u32
}

/// L'elan que donne le chocolat, en ticks : court, mais il compte dans une montee.
pub fn elan(id: Id) -> Option<u32> {
    match id {
        CHOCOLAT_NOIR => Some(30 * 20),
        CHOCOLAT_LAIT => Some(45 * 20),
        // Au the vert, l'elan tient deux minutes.
        CHOCOLAT_THE => Some(120 * 20),
        _ => None,
    }
}

pub fn recettes(v: &mut Vec<Recipe>) {
    let farine = FARINE;
    // Le moulin a mais rend la farine et la semoule ; le grain d'ici s'y moud aussi, a l'etabli.
    add_any(v, &[GRAINS_SEIGLE, GRAINS_SEIGLE, GRAINS_EPEAUTRE], FARINE, 2);
    add_any(v, &[CHOCOLAT_NOIR, LAIT_ALPAGE], CHOCOLAT_LAIT, 2);
    add_any(v, &[CHOCOLAT_NOIR, LAIT_MONTAGNE], CHOCOLAT_LAIT, 2);
    add_any(v, &[CHOCOLAT_NOIR, LAIT_PLAINE], CHOCOLAT_LAIT, 2);
    add_any(v, &[CHOCOLAT_NOIR, MILK_BUCKET], CHOCOLAT_LAIT, 2);
    // Le Plateau.
    add_any(v, &[POMME_DE_TERRE_CUITE, POMME_DE_TERRE_CUITE, OIGNON], ROSTI, 1);
    add_any(v, &[COOKED_MEAT, LAIT_PLAINE, OIGNON, BOWL], EMINCE, 1);
    add_any(v, &[GRAINS_ORGE, NOIX, APPLE, LAIT_PLAINE, BOWL], MUESLI, 1);
    add_any(v, &[GRAINS_ORGE, GRAINS_ORGE, POIREAU, OIGNON, BOWL], SOUPE_ORGE, 1);
    add_any(v, &[CHOU, CHOU, SEL, COOKED_MEAT, POMME_DE_TERRE_CUITE, BOWL], CHOUCROUTE, 1);
    // L'Ouest.
    add_any(v, &[POIREAU, POIREAU, POMME_DE_TERRE_CUITE, LAIT_PLAINE, BOWL], PAPET, 1);
    add_any(v, &[COOKED_FISH, farine, SEL], FILETS_PERCHE, 1);
    add_any(v, &[farine, EGG, PATE_MOLLE_JEUNE], GATEAU_FROMAGE, 2);
    add_any(v, &[farine, farine, COOKED_MEAT, SEL], TAILLE, 3);
    add_any(v, &[farine, EGG, RACLER_JEUNE], MALAKOFF, 3);
    add_any(v, &[POIREAU, CHOU, POMME_DE_TERRE, BETTERAVE, BOWL], SOUPE_LEGUMES, 1);
    // Les alpages.
    add_any(v, &[farine, POMME_DE_TERRE_CUITE, ALPAGE_JEUNE, OIGNON, BOWL], MACARONIS, 1);
    add_any(v, &[EGG, EGG, HACHIMITSU, LAIT_ALPAGE], MERINGUES, 4);
    // Les grandes vallees.
    add_any(v, &[VIANDE_GRISONS, RACLER_JEUNE, PAIN_SEIGLE], ASSIETTE_SECHEE, 1);
    add_any(v, &[farine, POMME_DE_TERRE_CUITE, POIREAU, RACLER_JEUNE, APPLE], CHOLERA, 1);
    add_any(v, &[ABRICOT, ABRICOT, ABRICOT, farine, HACHIMITSU], TARTE_ABRICOTS, 2);
    add_any(v, &[COOKED_RICE, SAFRAN, ALPAGE_JEUNE, BOWL], RISOTTO_SAFRAN, 1);
    // L'Est.
    add_any(v, &[CHOU, farine, EGG, VIANDE_GRISONS], CAPUNS, 2);
    add_any(v, &[GRAINS_ORGE, GRAINS_ORGE, VIANDE_GRISONS, POIREAU, BOWL], SOUPE_GRISONS, 1);
    add_any(v, &[farine, farine, EGG, CHOU, ALPAGE_JEUNE, BOWL], PIZOKEL, 1);
    add_any(v, &[NOIX, NOIX, NOIX, farine, HACHIMITSU], TOURTE_NOIX, 2);
    // Le Tessin.
    add_any(v, &[SEMOULE, SEMOULE, PATE_MOLLE_JEUNE, BOWL], POLENTA, 1);
    add_any(v, &[BOEUF_GRILLE, OIGNON, JUS_RAISIN, BOWL], BRASATO, 1);
    add_any(v, &[COOKED_MEAT, OIGNON, JUS_RAISIN, BOWL], BRASATO, 1);
    add_any(v, &[CHATAIGNES_GRILLEES, CHATAIGNES_GRILLEES, farine], PAIN_CHATAIGNES, 2);
    add_any(v, &[HARICOTS, CHOU, OIGNON, POMME_DE_TERRE, BOWL], MINESTRONE, 1);
    add_any(v, &[POIREAU, CHOU, OIGNON, GRAINS_ORGE, BOWL], MINESTRONE, 1);
    add_any(v, &[PAIN_SEIGLE, LAIT_PLAINE, CHOCOLAT_NOIR, RAISIN], TOURTE_PAIN, 2);
    // Les fetes.
    add_any(v, &[farine, EGG, HACHIMITSU, HACHIMITSU], PAIN_ANIS, 4);
    add_any(v, &[POMME_DE_TERRE, POIREAU, COOKED_MEAT, HARICOTS, BOWL], SOUPE_AOUT, 1);
    add_any(v, &[POMME_DE_TERRE, POIREAU, COOKED_MEAT, GRAINS_ORGE, BOWL], SOUPE_AOUT, 1);
    add(v, &["FFF", "FRF", "FFF"], &[('F', farine), ('R', RAISIN)], GATEAU_ROIS, 4);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items;

    /// M11 : trente-six plats ; chacun se mange (la fondue au caquelon) et s'obtient ; aucun n'est le meilleur en tout.
    #[test]
    fn trente_six_plats_et_aucun_le_meilleur() {
        let uniques: std::collections::HashSet<Id> = PLATS.into_iter().collect();
        assert_eq!(uniques.len(), 36);
        let repas: Vec<(Id, (f64, f64))> = PLATS.into_iter().filter(|p| *p != CAQUELON as Id).map(|p| (p, items::meal(p).unwrap_or_else(|| panic!("{} ne se mange pas", items::name(p))))).collect();
        for (p, m) in &repas {
            assert!(repas.iter().any(|(q, o)| q != p && (o.0 > m.0 || o.1 > m.1)), "{} bat tous les autres", items::name(*p));
            let fait = crate::craft::recipes().iter().any(|r| r.out == *p) || crate::usa::machines::sort(*p) || *p == RACLETTE;
            assert!(fait, "{} ne se fait pas", items::name(*p));
        }
    }

    /// M7 : du kakao du Japon au chocolat au lait, et la conche est la plus longue des etapes.
    #[test]
    fn du_kakao_au_chocolat() {
        let pas = |m, e| crate::ro::donne(m, e).unwrap();
        let (feve, _, t1) = pas(TORREFACTEUR, KAKAO_MAME);
        let (pate, _, t2) = pas(BROYEUR, feve);
        let (noir, n, t3) = pas(CONCHE, pate);
        assert_eq!((noir, n), (CHOCOLAT_NOIR, 2));
        assert!(t3 > 3.0 * (t1 + t2));
        assert!(crate::usa::machines::sans_feu(CONCHE) && !crate::usa::machines::sans_feu(TORREFACTEUR));
        assert!(elan(CHOCOLAT_LAIT) > elan(CHOCOLAT_NOIR) && items::meal(CHOCOLAT_LAIT).unwrap().0 < items::meal(ROSTI).unwrap().0);
    }

    #[test]
    fn plus_on_est_plus_elle_rechauffe() {
        assert!((1..6).all(|n| chaleur(n) < chaleur(n + 1)) && chaleur(9) == chaleur(6));
        assert!(pain(PAIN_SEIGLE) && fond(RACLER_JEUNE) && !fond(ALPAGE_VIEILLE));
    }
}
