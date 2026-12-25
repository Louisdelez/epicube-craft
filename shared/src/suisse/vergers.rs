//! Les vignes, les vergers et les plantes d'altitude de la Suisse (lot B2 de son plan) : la vigne, le safran, la
//! gentiane jaune, les cerises, les abricots, les noix et les chataignes.
//!
//! La vigne, le safran et la gentiane sont des cultures des champs, comme celles du lot B1 : chacune a sa plage de
//! climat (`plage`), et `suisse::cultures` leur passe la main pour ce qu'il ne connait pas. Le safran ne voyage
//! presque pas, et rend trois brins par fleur, ni plus ni moins. La gentiane ne pousse qu'au froid de l'altitude.
//!
//! Les fruits pendent sous le feuillage de leur arbre, comme les pommes des USA (`usa::arbres::fruit`) : la cerise
//! sous le cerisier, l'abricot sous l'abricotier, la noix sous le noyer, la chataigne sous le chataignier.
//!
//! Le mur de vigne : une vigne contre un mur de pierres seches, face au sud (le mur au nord d'elle), murit deux fois
//! plus vite, la pierre garde la chaleur. Pas de vin : le vigneron fait du jus de raisin.
use super::contrees as c;
use crate::apport::*;
use crate::blocks::*;
use crate::gen::Pays;
use crate::items::{Id, Stack};
use crate::util::Rng;
use crate::woods::{self as w, Essence};

/// Les brins d'une fleur de safran : trois, toujours.
pub const BRINS: u8 = 3;
/// Le pas vers le nord, ou doit etre le mur d'une vigne tournee au sud.
pub const NORD: [i32; 3] = [0, 0, -1];
/// Ce que gagne une vigne contre son mur.
pub const MUR: f64 = 2.0;
/// Une touffe d'herbe sur dix cache une graine de sa contree.
pub const HERBE: f64 = 0.1;

/// La plage d'une culture ou d'un fruit de ce lot.
pub fn plage(b: B) -> Option<super::cultures::Plage> {
    Some(match b {
        VIGNE => ((0.65, 1.0, 0.2), (0.55, 1.2, 0.1), "Aime les coteaux secs et chauds ; contre un mur de pierres sèches, face au sud, deux fois plus vite"),
        CROCUS_SAFRAN => ((0.8, 1.0, 0.0), (0.78, 1.05, 0.0), "Ne pousse presque qu'en steppe rocheuse"),
        GENTIANE => ((0.2, 0.42, 0.5), (0.1, 0.46, 0.4), "Ne pousse qu'en altitude"),
        CERISES_BRANCHE => ((0.4, 0.8, 0.4), (0.3, 0.95, 0.3), "Aime les climats tempérés"),
        ABRICOTS_BRANCHE => ((0.7, 1.0, 0.2), (0.55, 1.1, 0.1), "Aime les vallées sèches"),
        NOIX_BRANCHE => ((0.45, 0.85, 0.4), (0.3, 1.0, 0.3), "Aime les climats tempérés"),
        CHATAIGNES_BRANCHE => ((0.7, 1.0, 0.6), (0.5, 1.1, 0.4), "Aime la douceur et la pluie"),
        _ => return None,
    })
}

/// La culture que seme un objet de ce lot.
pub fn plant(id: Id) -> Option<B> {
    Some(match id {
        SARMENT => VIGNE,
        BULBE_SAFRAN => CROCUS_SAFRAN,
        GRAINES_GENTIANE => GENTIANE,
        _ => return None,
    })
}

pub const GRAINES: [Id; 3] = [SARMENT, BULBE_SAFRAN, GRAINES_GENTIANE];

/// Ce qu'on seme pour cette culture.
pub fn graine(b: B) -> Option<Id> {
    GRAINES.into_iter().find(|g| plant(*g) == Some(b))
}

/// Ce que rend une de ces cultures cassee : verte, de quoi la resemer ; mure, sa recolte.
pub fn recolte(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Option<Vec<Stack>> {
    let g = graine(b)?;
    if crop_stage(m) != CROP_RIPE {
        return Some(vec![Stack::new(g, 1)]);
    }
    let plus = (0..3 + fortune.max(0)).filter(|_| rng.chance(0.5714286)).count() as u8;
    Some(match b {
        VIGNE => vec![Stack::new(RAISIN, 2 + plus), Stack::new(SARMENT, 1)],
        // Trois brins par fleur : la fortune n'y change rien.
        CROCUS_SAFRAN => vec![Stack::new(SAFRAN, BRINS), Stack::new(BULBE_SAFRAN, 1 + plus / 3)],
        _ => vec![Stack::new(RACINE_GENTIANE, 1), Stack::new(GRAINES_GENTIANE, 1 + plus / 2)],
    })
}

/// Le fruit qui pend sous le feuillage de cette essence suisse.
pub fn fruit(e: Essence) -> Option<B> {
    Some(match e {
        w::CERISIER => CERISES_BRANCHE,
        w::ABRICOTIER => ABRICOTS_BRANCHE,
        w::NOYER => NOIX_BRANCHE,
        w::CHATAIGNIER => CHATAIGNES_BRANCHE,
        _ => return None,
    })
}

/// Ce qu'on cueille a la main sur un fruit mur : l'objet, combien, et l'age ou il revient (aucun : il tombe).
pub fn cueillette(b: B, rng: &mut Rng) -> Option<(Id, u8, Option<u8>)> {
    let mut n = |a, z| rng.range(a, z + 1) as u8;
    Some(match b {
        CERISES_BRANCHE => (CERISES, n(1, 3), None),
        ABRICOTS_BRANCHE => (ABRICOT, n(1, 2), None),
        NOIX_BRANCHE => (NOIX, n(1, 3), None),
        CHATAIGNES_BRANCHE => (CHATAIGNE, n(1, 3), None),
        _ => return None,
    })
}

/// Le four : la chataigne grillee.
pub fn cuit(id: Id) -> Option<Id> {
    (id == CHATAIGNE).then_some(CHATAIGNES_GRILLEES)
}

/// Le composteur.
pub fn compost(id: Id) -> Option<f64> {
    Some(match id {
        SARMENT | BULBE_SAFRAN | GRAINES_GENTIANE => 0.3,
        RAISIN | CERISES | ABRICOT | NOIX | CHATAIGNE | RACINE_GENTIANE | FOIN => 0.65,
        CHATAIGNES_GRILLEES => 0.85,
        _ => return None,
    })
}

/// Une vigne en `p` contre un mur de pierres seches au nord d'elle (`nord` : le bloc en `p + NORD`).
pub fn mur_de_vigne(b: B, nord: B) -> bool {
    b == VIGNE && crate::ishi::of(nord).is_some_and(|(f, _)| f == crate::ishi::PIERRE_SECHE)
}

/// Les graines que cachent les herbes d'une contree de Suisse : les champs viennent de la ou ils poussent.
pub fn graines_de_l_herbe(p: Pays) -> &'static [Id] {
    match p {
        c::COLLINES_CULTIVEES | c::VERGERS | c::PLAINE_NOIRE | c::EMMENTAL | c::HETRAIE => &[POMME_DE_TERRE, GRAINS_EPEAUTRE, GRAINES_CHOU, GRAINES_POIREAU, OIGNON, GRAINES_BETTERAVE],
        c::COTEAU_VIGNES | c::VIGNES_MURS => &[SARMENT, GRAINS_SEIGLE, OIGNON],
        c::STEPPE_ROCHEUSE => &[BULBE_SAFRAN, GRAINS_SEIGLE],
        c::PLAINE_FLEUVE | c::ABRICOTIERS | c::PINEDE_CLAIRE => &[GRAINS_SEIGLE, POMME_DE_TERRE, OIGNON],
        c::PATURAGE_BOISE | c::COMBE | c::PRES_NARCISSES | c::CRETES_SAPINS | c::SAPINS_EPICEAS => &[GRAINS_ORGE, GRAINES_LIN, POMME_DE_TERRE],
        c::ALPAGE | c::LANDE_RHODODENDRONS | c::CRETES_CALCAIRES => &[GRAINES_GENTIANE, GRAINS_ORGE],
        c::VALLEE_GLACIAIRE | c::HAUTE_VALLEE_LACS | c::MELEZIN | c::VALLEE_GRANIT | c::PESSIERE | c::AROLES => &[GRAINS_SEIGLE, GRAINS_ORGE, POMME_DE_TERRE],
        c::CHATAIGNERAIE | c::CAMELIAS | c::PLAINE_DU_SUD => &[POMME_DE_TERRE, OIGNON, GRAINES_CHOU],
        _ => &[POMME_DE_TERRE, GRAINS_ORGE],
    }
}

/// Une touffe d'herbe cassee en Suisse : une graine de sa contree, une fois sur dix.
pub fn herbe(p: Pays, rng: &mut Rng) -> Option<Stack> {
    let l = graines_de_l_herbe(p);
    (rng.chance(HERBE) && !l.is_empty()).then(|| Stack::new(l[rng.range(0, l.len() as i32) as usize], 1))
}

pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::craft::add_any;
    // Pas de vin : le raisin se presse en jus.
    add_any(v, &[RAISIN, RAISIN, RAISIN, RAISIN], JUS_RAISIN, 1);
    // La racine amere fait un remede ; le safran, une teinture jaune ; le vert du poireau, une verte (ici, pas de cactus) ;
    // la betterave, une rouge.
    add_any(v, &[RACINE_GENTIANE, RACINE_GENTIANE], REMEDE_GENTIANE, 1);
    add_any(v, &[SAFRAN, SAFRAN, SAFRAN], crate::dyes::dye(4), 2);
    add_any(v, &[POIREAU, POIREAU], crate::dyes::dye(crate::dyes::GREEN), 1);
    add_any(v, &[BETTERAVE, BETTERAVE], crate::dyes::dye(crate::dyes::RED), 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{self, SUISSE};
    use crate::usa::cultures::{reponse, Reponse::*};

    /// B2 : chaque culture se seme, rend sa recolte mure et de quoi resemer ; le safran, trois brins ; chacune pousse
    /// chez elle et la gentiane ne descend pas.
    #[test]
    fn les_cultures_du_lot_b2() {
        let mut rng = Rng::new(5);
        for g in GRAINES {
            let b = plant(g).unwrap();
            assert_eq!((crate::items::place_block(g), crate::usa::cultures::graine(b)), (Some(b), Some(g)));
            assert!(crate::usa::cultures::conseil(g).is_some() && crate::items::compost_chance(g) > 0.0);
            assert_eq!(crate::usa::mines::rend(b, crop_meta(2), &mut rng, 0), vec![Stack::new(g, 1)]);
            let v = crate::usa::mines::rend(b, crop_meta(CROP_RIPE), &mut rng, 3);
            assert!(v.iter().any(|s| s.id == g), "{v:?}");
        }
        for f in 0..4 {
            let v = crate::usa::mines::rend(CROCUS_SAFRAN, crop_meta(CROP_RIPE), &mut rng, f);
            assert_eq!(v.iter().filter(|s| s.id == SAFRAN).map(|s| s.n).sum::<u8>(), BRINS);
        }
        assert_eq!(reponse(SUISSE, c::COTEAU_VIGNES, VIGNE), Pousse);
        assert_eq!(reponse(SUISSE, c::STEPPE_ROCHEUSE, CROCUS_SAFRAN), Pousse);
        assert!(matches!(reponse(SUISSE, c::COLLINES_CULTIVEES, CROCUS_SAFRAN), Refus(_)));
        assert_eq!(reponse(SUISSE, c::ALPAGE, GENTIANE), Pousse);
        for bas in [c::COLLINES_CULTIVEES, c::PLAINE_FLEUVE, c::CHATAIGNERAIE] {
            assert_eq!(reponse(SUISSE, bas, GENTIANE), Refus("La terre est trop chaude"), "la gentiane reste en altitude");
        }
        assert!(matches!(reponse(terre::USA, crate::gen::Pays::Plains, GENTIANE), Refus(_)));
    }

    /// B2 : les quatre fruits pendent sous leur arbre, poussent chez eux, se cueillent ; la chataigne se grille.
    #[test]
    fn les_fruits_des_vergers() {
        let mut rng = Rng::new(9);
        for (e, f, chez) in [(w::CERISIER, CERISES_BRANCHE, c::VERGERS), (w::ABRICOTIER, ABRICOTS_BRANCHE, c::ABRICOTIERS), (w::NOYER, NOIX_BRANCHE, c::COLLINES_CULTIVEES), (w::CHATAIGNIER, CHATAIGNES_BRANCHE, c::CHATAIGNERAIE)] {
            assert_eq!(crate::usa::arbres::fruit(e), Some(f));
            assert_eq!(genre(f), Some(Genre::Fruit));
            assert_eq!(reponse(SUISSE, chez, f), Pousse, "{}", crate::props::props(f).unwrap().key);
            let (id, n, suite) = crate::usa::plantes::cueillette(f, &mut rng).unwrap();
            assert!(n >= 1 && suite.is_none() && crate::items::meal(id).is_some());
            assert!(crate::usa::mines::rend(f, crate::usa::plantes::MUR, &mut rng, 0).iter().any(|s| s.id == id));
            assert!(crate::usa::mines::rend(f, 0, &mut rng, 0).is_empty(), "un fruit vert ne rend rien");
        }
        assert_eq!(crate::usa::arbres::fruit(w::POMMIER), Some(POMMES_BRANCHE));
        assert_eq!(crate::craft::smelt(CHATAIGNE), Some(CHATAIGNES_GRILLEES));
        // L'abricotier pousse dans ses vergers.
        assert!(c::terrain(c::ABRICOTIERS).arbres.1.iter().any(|(f, _)| *f == crate::trees::ailleurs(w::ABRICOTIER, 0)));
    }

    /// Le mur de vigne : de la pierre seche au nord, pas autre chose.
    #[test]
    fn le_mur_de_vigne() {
        let seche = crate::ishi::block(crate::ishi::PIERRE_SECHE);
        assert!(mur_de_vigne(VIGNE, seche));
        assert!(!mur_de_vigne(VIGNE, STONE) && !mur_de_vigne(VIGNE, AIR) && !mur_de_vigne(SEIGLE, seche));
        assert_eq!(MUR, 2.0);
    }

    /// Les graines de Suisse viennent des herbes de leurs contrees : chacune a au moins une contree qui la cache.
    #[test]
    fn les_graines_sont_dans_les_herbes() {
        let toutes: Vec<Id> = CONTREES_SUISSES.iter().flat_map(|p| graines_de_l_herbe(*p).iter().copied()).collect();
        for g in super::super::cultures::GRAINES.into_iter().chain(GRAINES) {
            assert!(toutes.contains(&g), "{}", crate::items::name(g));
        }
        for g in toutes {
            assert!(crate::usa::cultures::plant(g).is_some(), "{}", crate::items::name(g));
        }
        let mut rng = Rng::new(1);
        let n = (0..2000).filter(|_| herbe(c::ALPAGE, &mut rng).is_some()).count();
        assert!((120..300).contains(&n), "{n}");
    }

    const CONTREES_SUISSES: [Pays; 9] = [c::COLLINES_CULTIVEES, c::COTEAU_VIGNES, c::STEPPE_ROCHEUSE, c::PLAINE_FLEUVE, c::PATURAGE_BOISE, c::ALPAGE, c::VALLEE_GLACIAIRE, c::CHATAIGNERAIE, c::GRAND_GLACIER];
}
