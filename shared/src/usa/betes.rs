//! Les betes et les creatures des USA (lots V8, V9 et V15).
//!
//! Chacune a son numero, son nom, ses chiffres et son modele, et se comporte comme une creature du jeu, sa `base`,
//! dont le serveur lui prete les gestes ; ce qui lui est propre est dans `server::mobs::amerique`. C'est le meme
//! mecanisme que les creatures des mods (`mods::MobDef`) : elles passent d'un monde a l'autre comme les autres.
use crate::apport::*;
use crate::items::{self, Id};
use crate::mobs::{self as mk, Espece};
use crate::mods::MobDef;
use crate::registre::PAYS;
use std::sync::OnceLock;

pub const VACHE: Espece = PAYS;
pub const COCHON: Espece = PAYS + 1;
pub const MOUTON: Espece = PAYS + 2;
pub const POULE: Espece = PAYS + 3;
pub const DINDON: Espece = PAYS + 4;
pub const BISON: Espece = PAYS + 5;
pub const EPOUVANTAIL: Espece = PAYS + 6;
pub const HORS_LA_LOI: Espece = PAYS + 7;
pub const FEU_DES_MARAIS: Espece = PAYS + 8;
pub const MINEUR_FANTOME: Espece = PAYS + 9;
pub const HABITANT: Espece = PAYS + 10;

/// Une creature de pays. La table ne fait que s'allonger : son rang est son numero.
pub struct Bete {
    /// Le mot de `/invoquer`.
    pub mot: &'static str,
    /// Son nom, avec son article.
    pub nom: &'static str,
    pub base: Espece,
    pub hp: f64,
    /// Son coup (0 : celui de sa base).
    pub degats: f64,
    /// Son pas par rapport a celui de sa base.
    pub pas: f64,
    /// Demi-largeur et hauteur de son corps.
    pub taille: (f64, f64),
    /// Ce qu'elle laisse : (objet, minimum, maximum).
    pub butin: &'static [(Id, u8, u8)],
    /// Ce qu'elle mange en plus de ce que mange sa base.
    pub mange: &'static [Id],
}

pub static BETES: &[Bete] = &[
    Bete { mot: "vache_longhorn", nom: "une vache longhorn", base: mk::COW, hp: 10.0, degats: 0.0, pas: 0.95, taille: (0.45, 1.4), butin: &[(BOEUF_CRU, 1, 3), (items::LEATHER, 0, 2)], mange: &[GERBE_BLE, EPI_MAIS] },
    Bete { mot: "cochon", nom: "un cochon", base: mk::PIG, hp: 10.0, degats: 0.0, pas: 1.0, taille: (0.45, 0.9), butin: &[(PORC_CRU, 1, 3)], mange: &[TOPINAMBOUR_TUBERCULE, COURGE_FRUIT, EPI_MAIS] },
    Bete { mot: "mouton", nom: "un mouton", base: mk::SHEEP, hp: 8.0, degats: 0.0, pas: 1.0, taille: (0.45, 1.3), butin: &[(items::RAW_MUTTON, 1, 2)], mange: &[GERBE_BLE] },
    Bete { mot: "poule", nom: "une poule", base: mk::CHICKEN, hp: 4.0, degats: 0.0, pas: 1.0, taille: (0.2, 0.7), butin: &[(items::RAW_BIRD, 1, 1), (items::FEATHER, 0, 2)], mange: &[GRAINS_MAIS, GRAINS_BLE, GRAINES_TOURNESOL] },
    Bete { mot: "dindon", nom: "un dindon", base: mk::CHICKEN, hp: 8.0, degats: 0.0, pas: 1.1, taille: (0.32, 1.0), butin: &[(DINDE_CRUE, 1, 2), (items::FEATHER, 1, 3)], mange: &[GRAINS_MAIS, GRAINS_BLE, GRAINES_TOURNESOL] },
    Bete { mot: "bison", nom: "un bison", base: mk::COW, hp: 30.0, degats: 6.0, pas: 1.0, taille: (0.7, 1.9), butin: &[(BISON_CRU, 2, 4), (CUIR_BISON, 1, 2)], mange: &[GERBE_BLE] },
    Bete { mot: "epouvantail", nom: "un épouvantail", base: mk::ZOMBIE, hp: 20.0, degats: 3.0, pas: 0.95, taille: (0.3, 1.95), butin: &[(GERBE_BLE, 0, 2), (items::STICK, 0, 2)], mange: &[] },
    Bete { mot: "hors_la_loi_fantome", nom: "un hors-la-loi fantôme", base: mk::NOBUSHI, hp: 20.0, degats: 4.0, pas: 1.0, taille: (0.3, 1.95), butin: &[(items::ARROW, 0, 2), (DOLLAR, 0, 2)], mange: &[] },
    Bete { mot: "feu_des_marais", nom: "un feu des marais", base: mk::SHIKIGAMI, hp: 6.0, degats: 2.0, pas: 1.0, taille: (0.25, 0.5), butin: &[(items::VOLT_DUST, 0, 2)], mange: &[] },
    Bete { mot: "mineur_fantome", nom: "un mineur fantôme", base: mk::ZOMBIE, hp: 20.0, degats: 4.0, pas: 0.9, taille: (0.3, 1.9), butin: &[(items::COAL, 0, 2), (items::GOLD_NUGGET, 0, 3)], mange: &[] },
    // Les villages (H2) : ses metiers et sa tenue, voir `metiers`.
    Bete { mot: "habitant", nom: "un habitant", base: mk::VILLAGER, hp: 20.0, degats: 0.0, pas: 1.0, taille: (0.3, 1.95), butin: &[], mange: &[] },
];

/// La fiche d'une creature de pays.
pub fn fiche(e: Espece) -> Option<&'static Bete> {
    BETES.get(e.checked_sub(PAYS)? as usize)
}

/// Les numeros des creatures de pays.
pub fn toutes() -> impl Iterator<Item = Espece> {
    (0..BETES.len() as u32).map(|k| PAYS + k)
}

/// La meme, comme une creature de mod : ce que le serveur et l'ecran savent deja faire vivre.
pub fn def(e: Espece) -> Option<&'static MobDef> {
    static DEFS: OnceLock<Vec<MobDef>> = OnceLock::new();
    DEFS.get_or_init(|| {
        toutes()
            .zip(BETES)
            .map(|(id, b)| MobDef {
                id,
                key: b.mot.to_string(),
                name: b.nom.to_string(),
                base: b.base,
                hp: b.hp as f32,
                damage: b.degats as f32,
                scale: 1.0,
                color: [255; 3],
                rarity: 0.0,
                loot: b.butin.to_vec(),
                model: String::new(),
            })
            .collect()
    })
    .get(e.checked_sub(PAYS)? as usize)
}

/// L'espece qu'est une creature : la sienne si c'est une creature de pays, sinon son genre.
pub fn espece(kind: Espece, skin: u32) -> Espece {
    if fiche(skin).is_some() {
        skin
    } else {
        kind
    }
}

/// Ce qu'elle mange (et qui l'attire) en plus de ce que mange sa base.
pub fn mange(e: Espece, id: Id) -> bool {
    fiche(e).is_some_and(|b| b.mange.contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_bete_a_sa_fiche() {
        let mut mots = std::collections::HashSet::new();
        for e in toutes() {
            let (b, d) = (fiche(e).unwrap(), def(e).unwrap());
            assert!(mots.insert(b.mot) && !b.mot.contains(' '));
            assert_eq!((d.id, d.base), (e, b.base));
            assert_eq!((mk::max_hp(e), mk::size(e), mk::label(e).as_str()), (b.hp, b.taille, b.nom));
            assert_eq!(mk::hostile(e), mk::hostile(b.base));
            assert_eq!(crate::commands::mob_from(b.mot), Some(e));
            assert_eq!(crate::commands::mob_word(e), b.mot);
            assert_eq!(crate::mods::with_mob(e, |d| d.base), Some(b.base));
        }
        assert!(fiche(0).is_none() && fiche(PAYS + BETES.len() as u32).is_none() && espece(mk::COW, 0) == mk::COW);
    }
}
