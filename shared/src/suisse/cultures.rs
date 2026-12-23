//! Les cultures des champs de la Suisse (lot B1 de son plan) : la pomme de terre, le seigle, l'orge, l'epeautre, le
//! lin, le chou, le poireau, l'oignon, la betterave. Chacune a sa plage de climat, comme celles d'Amerique
//! (`usa::cultures`) : elle s'y plait, elle survit (quatre fois plus lent), ou elle ne prend pas. La plage se lit sur la
//! temperature et l'humidite de la contree : chaque contree a venir y repond d'elle-meme.
use crate::apport::*;
use crate::blocks::*;
use crate::items::{Id, Stack};
use crate::util::Rng;

/// La plage d'une culture : (temperature basse, haute, humidite minimale) ou elle se plait, celle ou elle survit, et
/// ce que dit sa graine au survol.
pub type Plage = ((f32, f32, f32), (f32, f32, f32), &'static str);

pub fn plage(b: B) -> Option<Plage> {
    Some(match b {
        // Presque partout, jusqu'a la montagne ; elle voyage partout sauf dans les terres brulantes.
        POMMES_DE_TERRE => ((0.1, 1.0, 0.2), (-0.3, 1.45, 0.0), "Pousse presque partout ; craint les terres brûlantes"),
        // Les grandes vallees et l'altitude : il tient meme au froid.
        SEIGLE => ((0.1, 0.85, 0.0), (-0.5, 1.2, 0.0), "Tient même au froid ; craint la chaleur"),
        ORGE => ((0.1, 0.7, 0.2), (-0.2, 1.0, 0.1), "Aime la montagne"),
        EPEAUTRE => ((0.4, 0.9, 0.3), (0.2, 1.2, 0.15), "Aime les plaines au climat doux"),
        // Les collines fraiches et humides.
        LIN => ((0.3, 0.7, 0.5), (0.15, 0.9, 0.35), "Aime les collines fraîches et la pluie"),
        CHOUX => ((0.2, 0.9, 0.3), (0.0, 1.3, 0.15), "Aime la fraîcheur"),
        POIREAUX => ((0.2, 0.9, 0.35), (0.0, 1.3, 0.2), "Aime la fraîcheur et la pluie"),
        OIGNONS => ((0.3, 1.0, 0.2), (0.1, 1.5, 0.05), "Pousse presque partout"),
        // La terre noire des plaines tempérees.
        BETTERAVES => ((0.4, 0.9, 0.4), (0.25, 1.1, 0.25), "Aime les terres noires et tempérées"),
        _ => return super::vergers::plage(b),
    })
}

/// La culture que seme un objet de Suisse.
pub fn plant(id: Id) -> Option<B> {
    Some(match id {
        POMME_DE_TERRE => POMMES_DE_TERRE,
        GRAINS_SEIGLE => SEIGLE,
        GRAINS_ORGE => ORGE,
        GRAINS_EPEAUTRE => EPEAUTRE,
        GRAINES_LIN => LIN,
        GRAINES_CHOU => CHOUX,
        GRAINES_POIREAU => POIREAUX,
        OIGNON => OIGNONS,
        GRAINES_BETTERAVE => BETTERAVES,
        _ => return super::vergers::plant(id),
    })
}

pub const GRAINES: [Id; 9] = [POMME_DE_TERRE, GRAINS_SEIGLE, GRAINS_ORGE, GRAINS_EPEAUTRE, GRAINES_LIN, GRAINES_CHOU, GRAINES_POIREAU, OIGNON, GRAINES_BETTERAVE];

/// La graine d'une culture de Suisse.
pub fn graine(b: B) -> Option<Id> {
    GRAINES.into_iter().find(|g| plant(*g) == Some(b)).or_else(|| super::vergers::graine(b))
}

/// Ce que rend une culture de Suisse cassee : sa graine si elle est verte ; mure, sa recolte et de quoi resemer.
pub fn recolte(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Option<Vec<Stack>> {
    if let Some(v) = super::vergers::recolte(b, m, rng, fortune) {
        return Some(v);
    }
    let g = graine(b)?;
    if crop_stage(m) != CROP_RIPE {
        return Some(vec![Stack::new(g, 1)]);
    }
    let plus = (0..3 + fortune.max(0)).filter(|_| rng.chance(0.5714286)).count() as u8;
    Some(match b {
        LIN => vec![Stack::new(FIBRE_LIN, 1 + plus / 2), Stack::new(GRAINES_LIN, 1 + plus / 2)],
        CHOUX => vec![Stack::new(CHOU, 1), Stack::new(GRAINES_CHOU, 1 + plus / 2)],
        POIREAUX => vec![Stack::new(POIREAU, 1 + plus / 3), Stack::new(GRAINES_POIREAU, 1 + plus / 2)],
        BETTERAVES => vec![Stack::new(BETTERAVE, 1 + plus / 3), Stack::new(GRAINES_BETTERAVE, 1 + plus / 2)],
        // Les tubercules, les bulbes et les grains se ressement d'eux-memes.
        _ => vec![Stack::new(g, 2 + plus)],
    })
}

/// Le composteur : les graines, les legumes et les plats des champs de Suisse.
pub fn compost(id: Id) -> Option<f64> {
    Some(match id {
        GRAINS_SEIGLE | GRAINS_ORGE | GRAINS_EPEAUTRE | GRAINES_LIN | GRAINES_CHOU | GRAINES_POIREAU | GRAINES_BETTERAVE => 0.3,
        POMME_DE_TERRE | FIBRE_LIN | CHOU | POIREAU | OIGNON | BETTERAVE => 0.65,
        POMME_DE_TERRE_CUITE => 0.85,
        _ => return super::vergers::compost(id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Pays;
    use crate::terre::{self, SUISSE};
    use crate::usa::cultures::{reponse, Reponse::*};

    /// Toutes les contrees du jeu : celles du Japon, des USA et de la Suisse.
    fn contrees() -> Vec<Pays> {
        let mut v: Vec<Pays> = crate::pays::ALL.to_vec();
        for n in terre::NATIONS {
            v.extend(n.contrees.iter().map(|c| Pays::Autre(c.numero)));
        }
        v
    }

    /// B1 : un essai par reponse du climat, pour chacune ; rien ne change pour les cultures des autres pays.
    #[test]
    fn les_trois_reponses() {
        let toutes = contrees();
        let ici = crate::suisse::COLLINES_CULTIVEES;
        for g in GRAINES {
            let b = plant(g).unwrap();
            let nom = crate::props::props(b).unwrap().key;
            let r: Vec<_> = toutes.iter().map(|p| reponse(SUISSE, *p, b)).collect();
            assert!(r.contains(&Pousse), "{nom} ne se plait nulle part");
            assert!(r.contains(&Lente), "{nom} ne survit nulle part");
            assert!(r.iter().any(|x| matches!(x, Refus(_))), "{nom} prend partout");
            // Les collines cultivees les portent toutes ; ailleurs, elles suivent leur plage, au Japon comme aux USA.
            assert_eq!(reponse(SUISSE, ici, b), Pousse, "{nom}");
            assert_eq!(reponse(terre::JAPON, Pays::Plains, b), reponse(SUISSE, Pays::Plains, b));
            assert!(crate::usa::cultures::conseil(g).is_some());
        }
        // La pomme de terre voyage partout sauf au desert ; le seigle tient dans la neige, pas l'epautre.
        assert_eq!(reponse(SUISSE, Pays::Desert, POMMES_DE_TERRE), Refus("La terre est trop chaude"));
        assert_eq!(reponse(terre::JAPON, Pays::SnowyPlains, POMMES_DE_TERRE), Lente);
        assert_eq!(reponse(SUISSE, Pays::SnowyPlains, SEIGLE), Lente);
        assert!(matches!(reponse(SUISSE, Pays::SnowyPlains, EPEAUTRE), Refus(_)));
        // Le riz du Japon reste tel quel au Japon.
        assert_eq!(reponse(terre::JAPON, Pays::SnowyPlains, WHEAT), Pousse);
    }

    #[test]
    fn la_recolte_rend_de_quoi_resemer() {
        let mut rng = Rng::new(5);
        for g in GRAINES {
            let b = plant(g).unwrap();
            assert_eq!((crate::items::place_block(g), crate::items::pick(b), graine(b)), (Some(b), Some(g), Some(g)));
            assert_eq!(crate::usa::mines::rend(b, crop_meta(3), &mut rng, 0), vec![Stack::new(g, 1)]);
            let v = crate::usa::mines::rend(b, crop_meta(CROP_RIPE), &mut rng, 0);
            assert!(v.iter().any(|s| s.id == g) && v.iter().map(|s| s.n as u32).sum::<u32>() >= 2, "{v:?}");
            assert!(crate::items::compost_chance(g) > 0.0);
        }
    }
}
