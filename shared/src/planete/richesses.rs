//! Les richesses du sous-sol de la vraie Terre (docs/plan-terre/08-richesses-et-vie.md) : ce que rend chaque minerai,
//! ce qu'il devient au four, et ses recettes. Les blocs et les objets sont a la fin des tables d'`apport` ; ou ils se
//! trouvent : `gisements`.
use crate::apport::*;
use crate::blocks::B;
use crate::items::{Id, Stack};
use crate::util::Rng;

pub struct Richesse {
    pub bloc: B,
    /// Ce qu'il rend, et combien.
    pub rend: Id,
    pub n: (i32, i32),
    /// Ce qu'il donne au four, lui ou ce qu'il rend ; 0 : rien.
    pub cuit: Id,
    /// Neuf lingots, ou neuf pierres, en un bloc ; 0 : aucun.
    pub entier: B,
}

pub static RICHESSES: &[Richesse] = &[
    Richesse { bloc: MINERAI_ARGENT, rend: ARGENT_BRUT, n: (1, 1), cuit: LINGOT_ARGENT, entier: BLOC_ARGENT },
    Richesse { bloc: MINERAI_ETAIN, rend: ETAIN_BRUT, n: (1, 1), cuit: LINGOT_ETAIN, entier: BLOC_ETAIN },
    Richesse { bloc: MINERAI_PLOMB, rend: PLOMB_BRUT, n: (1, 1), cuit: LINGOT_PLOMB, entier: BLOC_PLOMB },
    Richesse { bloc: MINERAI_ZINC, rend: ZINC_BRUT, n: (1, 1), cuit: LINGOT_ZINC, entier: BLOC_ZINC },
    Richesse { bloc: MINERAI_NICKEL, rend: NICKEL_BRUT, n: (1, 1), cuit: LINGOT_NICKEL, entier: BLOC_NICKEL },
    Richesse { bloc: MINERAI_COBALT, rend: COBALT_BRUT, n: (1, 1), cuit: LINGOT_COBALT, entier: BLOC_COBALT },
    Richesse { bloc: MINERAI_CHROME, rend: CHROME_BRUT, n: (1, 1), cuit: LINGOT_CHROME, entier: BLOC_CHROME },
    Richesse { bloc: MINERAI_PLATINE, rend: PLATINE_BRUT, n: (1, 1), cuit: LINGOT_PLATINE, entier: BLOC_PLATINE },
    Richesse { bloc: MINERAI_TITANE, rend: TITANE_BRUT, n: (1, 1), cuit: LINGOT_TITANE, entier: BLOC_TITANE },
    Richesse { bloc: MINERAI_TUNGSTENE, rend: TUNGSTENE_BRUT, n: (1, 1), cuit: LINGOT_TUNGSTENE, entier: BLOC_TUNGSTENE },
    Richesse { bloc: MINERAI_MOLYBDENE, rend: MOLYBDENE_BRUT, n: (1, 1), cuit: LINGOT_MOLYBDENE, entier: BLOC_MOLYBDENE },
    Richesse { bloc: MINERAI_MANGANESE, rend: MANGANESE_BRUT, n: (1, 1), cuit: LINGOT_MANGANESE, entier: BLOC_MANGANESE },
    Richesse { bloc: MINERAI_VANADIUM, rend: VANADIUM_BRUT, n: (1, 1), cuit: LINGOT_VANADIUM, entier: BLOC_VANADIUM },
    Richesse { bloc: MINERAI_NIOBIUM, rend: NIOBIUM_BRUT, n: (1, 1), cuit: LINGOT_NIOBIUM, entier: BLOC_NIOBIUM },
    Richesse { bloc: MINERAI_TANTALE, rend: TANTALE_BRUT, n: (1, 1), cuit: LINGOT_TANTALE, entier: BLOC_TANTALE },
    Richesse { bloc: MINERAI_ANTIMOINE, rend: ANTIMOINE_BRUT, n: (1, 1), cuit: LINGOT_ANTIMOINE, entier: BLOC_ANTIMOINE },
    Richesse { bloc: MINERAI_LITHIUM, rend: LITHIUM_BRUT, n: (1, 1), cuit: LINGOT_LITHIUM, entier: BLOC_LITHIUM },
    Richesse { bloc: MINERAI_URANIUM, rend: URANIUM_BRUT, n: (1, 1), cuit: LINGOT_URANIUM, entier: BLOC_URANIUM },
    Richesse { bloc: MINERAI_TERRES_RARES, rend: TERRES_RARES_BRUT, n: (1, 1), cuit: LINGOT_TERRES_RARES, entier: BLOC_TERRES_RARES },
    Richesse { bloc: BAUXITE, rend: BAUXITE as Id, n: (1, 1), cuit: LINGOT_ALUMINIUM, entier: BLOC_ALUMINIUM },
    Richesse { bloc: COUCHE_PHOSPHATE, rend: PHOSPHATE, n: (2, 4), cuit: 0, entier: 0 },
    Richesse { bloc: COUCHE_POTASSE, rend: POTASSE, n: (2, 4), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_SOUFRE, rend: crate::items::IO, n: (2, 3), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_GRAPHITE, rend: GRAPHITE, n: (2, 4), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_SPATH_FLUOR, rend: crate::apport::FLUORITE, n: (1, 3), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_BARYTINE, rend: BARYTINE, n: (2, 3), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_MAGNESITE, rend: MAGNESITE, n: (2, 3), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_MICA, rend: MICA, n: (2, 5), cuit: 0, entier: 0 },
    Richesse { bloc: COUCHE_TALC, rend: TALC, n: (2, 4), cuit: 0, entier: 0 },
    Richesse { bloc: COUCHE_KAOLIN, rend: KAOLIN, n: (2, 4), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_AMIANTE, rend: AMIANTE, n: (1, 3), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_ZIRCON, rend: ZIRCON, n: (1, 2), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_BERYL, rend: BERYL, n: (1, 2), cuit: 0, entier: 0 },
    Richesse { bloc: MINERAI_CINABRE, rend: CINABRE, n: (1, 3), cuit: MERCURE, entier: 0 },
    Richesse { bloc: GANGUE_EMERAUDE, rend: EMERAUDE, n: (1, 1), cuit: 0, entier: BLOC_EMERAUDE },
    Richesse { bloc: GANGUE_RUBIS, rend: RUBIS, n: (1, 1), cuit: 0, entier: BLOC_RUBIS },
    Richesse { bloc: GANGUE_SAPHIR, rend: SAPHIR, n: (1, 1), cuit: 0, entier: BLOC_SAPHIR },
    Richesse { bloc: GANGUE_OPALE, rend: OPALE, n: (1, 1), cuit: 0, entier: BLOC_OPALE },
    Richesse { bloc: GANGUE_JADE, rend: JADE, n: (1, 1), cuit: 0, entier: BLOC_JADE },
    Richesse { bloc: GANGUE_AMETHYSTE, rend: AMETHYSTE, n: (1, 1), cuit: 0, entier: BLOC_AMETHYSTE },
    Richesse { bloc: GANGUE_TOPAZE, rend: TOPAZE, n: (1, 1), cuit: 0, entier: BLOC_TOPAZE },
    Richesse { bloc: GANGUE_GRENAT, rend: GRENAT, n: (1, 1), cuit: 0, entier: BLOC_GRENAT },
    Richesse { bloc: GRES_PETROLIFERE, rend: PETROLE, n: (1, 2), cuit: PETROLE, entier: 0 },
    Richesse { bloc: GRES_GAZIER, rend: GAZ_NATUREL, n: (1, 2), cuit: GAZ_NATUREL, entier: 0 },
    Richesse { bloc: SABLE_BITUMINEUX, rend: SABLE_BITUMINEUX as Id, n: (1, 1), cuit: PETROLE, entier: 0 },
    Richesse { bloc: SCHISTE_BITUMINEUX, rend: SCHISTE_BITUMINEUX as Id, n: (1, 1), cuit: PETROLE, entier: 0 },
    Richesse { bloc: HYDRATE_DE_METHANE, rend: GAZ_NATUREL, n: (1, 3), cuit: GAZ_NATUREL, entier: 0 },
];

/// Ce que rend un bloc de la vraie Terre ; None : ce n'est pas un minerai d'ici.
pub fn rend(b: B, rng: &mut Rng, fortune: i32) -> Option<Vec<Stack>> {
    let r = RICHESSES.iter().find(|r| r.bloc == b)?;
    let de_soi = r.rend == b as Id;
    let n = rng.range(r.n.0, r.n.1 + 1) * if de_soi { 1 } else { (rng.range(0, fortune.max(0) + 2) - 1).max(0) + 1 };
    Some(vec![Stack::new(r.rend, n.min(64) as u8)])
}

/// Ce que le feu en tire : le petrole d'un schiste, le gaz d'un hydrate, le mercure d'un cinabre dans sa cornue. Un minerai de
/// metal, lui, va au vrai four (voir `lots`).
pub fn cuit(id: Id) -> Option<Id> {
    let r = RICHESSES.iter().find(|r| r.cuit != 0 && r.entier == 0 && (r.bloc as Id == id || r.rend == id && r.rend != r.cuit))?;
    Some(r.cuit)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque chose de la vraie Terre se trouve : dans la roche, au four ou a l'etabli.
    #[test]
    fn chaque_richesse_se_trouve() {
        let d_ici = |id: Id| neuf(id).is_some_and(|n| n.pays == "terre") || objet_de(id).is_some_and(|o| o.pays == "terre");
        let trouve = |id: Id| RICHESSES.iter().any(|x| x.bloc as Id == id || x.rend == id || x.cuit == id) || crate::modeles::de(id).is_some();
        // Les roches a cristaux, les elements et les mineraux ont leurs propres essais (`mineraux`, `elements`).
        // Une piece se fait a l'atelier, un lot au four, une chute reste d'un ouvrage ; la tringlerie est celle des vieux temples ; le
        // sable de corail fait les plages des iles chaudes ; une nappe de petrole sort d'un suintement ; l'herbe brulee suit le feu ; le
        // compost murit dans son bac.
        let a_part = |id: Id| id >= ELEMENTS || [PIECE as Id, TRINGLERIE as Id, SABLE_CORAIL as Id, NAPPE_PETROLE as Id, HERBE_BRULEE as Id, LOT, OUVRAGE, CHUTE, COMPOST_MUR].contains(&id) || crate::planete::mineraux::CRISTAUX.iter().any(|c| c.0 as Id == id);
        for id in blocs().chain(objets()).filter(|id| d_ici(*id) && !plante_de(*id) && !a_part(*id)) {
            assert!(trouve(id), "{} est introuvable", crate::items::name(id));
        }
        // Sans les monstres, l'arc, la poudre et les signaux se font quand meme.
        for id in [crate::items::STRING, crate::items::SPORE, crate::items::VOLT_DUST, crate::blocks::LAMP as Id] {
            assert!(trouve(id), "{}", crate::items::name(id));
        }
        let mut rng = Rng::new(7);
        for x in RICHESSES {
            assert_eq!(crate::usa::mines::rend(x.bloc, 0, &mut rng, 0)[0].id, x.rend, "{}", crate::items::name(x.bloc as Id));
            // Le feu ne tire rien d'un minerai de metal ; le vrai four, si : on en connait la matiere.
            let cuit = (x.cuit != 0 && x.entier == 0).then_some(x.cuit);
            assert!(crate::craft::smelt(x.bloc as Id) == cuit && (x.rend == x.cuit || crate::craft::smelt(x.rend) == cuit), "{}", crate::items::name(x.bloc as Id));
            assert!(x.cuit == 0 || x.entier == 0 || crate::lots::brut(x.rend).is_some(), "{}", crate::items::name(x.rend));
        }
    }
}
