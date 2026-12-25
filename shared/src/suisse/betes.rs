//! Les betes de la Suisse : les cinq de ferme, a lait et a laine (lot B4), et les quatre creatures de la nuit (B11). Elles ouvrent une tranche a
//! elles, loin de celle des USA (`terre::Tranches`) : un pays qui grandit ne pousse jamais les numeros d'un autre.
//!
//! Comme celles des USA, chacune a son numero, son nom, ses chiffres et son modele, et prete les gestes de sa `base` :
//! la vache, la chevre (le yagi), le mouton. Le lait garde l'etage ou on l'a trait (`lait`), la laine du nez-noir est
//! un objet a elle.
use crate::apport::*;
use crate::betes::Bete;
use crate::ferme::Ferme;
use crate::items::{self, Id};
use crate::mobs::{self as mk, Espece};
use crate::registre::PAYS;

/// Le debut de la tranche des betes de ferme suisses. Les USA prennent `PAYS` et ce qui suit : la Suisse commence
/// quatre mille plus loin, la place de cent pays comme eux.
pub const FERME: Espece = PAYS + 0x1000;

pub const VACHE_BRUNE: Espece = FERME;
pub const VACHE_TACHETEE: Espece = FERME + 1;
pub const VACHE_D_HERENS: Espece = FERME + 2;
pub const CHEVRE_COL_NOIR: Espece = FERME + 3;
pub const NEZ_NOIR: Espece = FERME + 4;
/// Les chiens (lot B6) : le saint-bernard retrouve qui est enseveli et le rechauffe ; le bouvier ramene les vaches
/// egarees. Ils s'apprivoisent comme l'okami, d'un os.
pub const SAINT_BERNARD: Espece = FERME + 5;
pub const BOUVIER: Espece = FERME + 6;
/// Les gens des villages suisses : le corps d'un habitant, dans leurs habits.
pub const HABITANT: Espece = FERME + 7;

/// La table ne fait que s'allonger : le rang d'une ligne est son numero, a partir de `FERME`.
pub static BETES_DE_FERME: &[Bete] = &[
    Bete { mot: "vache_brune", nom: "une vache brune", base: mk::COW, hp: 10.0, degats: 0.0, pas: 0.95, taille: (0.45, 1.4), butin: &[(items::RAW_MEAT, 1, 3), (items::LEATHER, 0, 2)], mange: &[GRAINS_ORGE, BETTERAVE, CHOU] },
    Bete { mot: "vache_tachetee", nom: "une vache tachetée", base: mk::COW, hp: 10.0, degats: 0.0, pas: 0.95, taille: (0.47, 1.42), butin: &[(items::RAW_MEAT, 1, 3), (items::LEATHER, 0, 2)], mange: &[GRAINS_ORGE, BETTERAVE, CHOU] },
    // La reine des Alpes : petite, noire, et forte.
    Bete { mot: "vache_d_herens", nom: "une vache d'Hérens", base: mk::COW, hp: 14.0, degats: 0.0, pas: 1.0, taille: (0.42, 1.3), butin: &[(items::RAW_MEAT, 1, 3), (items::LEATHER, 1, 2)], mange: &[GRAINS_ORGE, GRAINS_SEIGLE, BETTERAVE] },
    Bete { mot: "chevre_a_col_noir", nom: "une chèvre à col noir", base: mk::YAGI, hp: 10.0, degats: 0.0, pas: 1.05, taille: (0.35, 1.2), butin: &[(items::RAW_MUTTON, 1, 2)], mange: &[CHOU, POIREAU, GRAINS_SEIGLE] },
    Bete { mot: "mouton_nez_noir", nom: "un mouton nez-noir", base: mk::SHEEP, hp: 8.0, degats: 0.0, pas: 0.95, taille: (0.47, 1.3), butin: &[(items::RAW_MUTTON, 1, 2)], mange: &[GRAINS_SEIGLE, GRAINS_ORGE] },
    // Sans tonnelet : le tonnelet vient d'un tableau de Landseer, pas du col.
    Bete { mot: "saint_bernard", nom: "un saint-bernard", base: mk::OKAMI, hp: 20.0, degats: 4.0, pas: 0.95, taille: (0.42, 1.0), butin: &[], mange: &[items::RAW_MEAT, items::RAW_MUTTON] },
    Bete { mot: "bouvier", nom: "un bouvier bernois", base: mk::OKAMI, hp: 14.0, degats: 4.0, pas: 1.05, taille: (0.36, 0.9), butin: &[], mange: &[items::RAW_MEAT, items::RAW_MUTTON] },
    Bete { mot: "montagnard", nom: "un montagnard", base: mk::VILLAGER, hp: 20.0, degats: 0.0, pas: 1.0, taille: (0.3, 1.95), butin: &[], mange: &[] },
];

/// Les chiens de la ferme.
pub fn chien(e: Espece) -> bool {
    matches!(e, SAINT_BERNARD | BOUVIER)
}

/// Les etages du lait, en blocs au-dessus des lacs : les collines (la plaine) jusqu'a trente, la montagne jusqu'a
/// cent vingt-cinq, l'alpage au-dessus (`docs/plan-suisse/02-terre.md`).
pub const MONTAGNE: i32 = 30;
pub const ALPAGE: i32 = 125;

/// Le lait d'une bete traite a `hauteur` blocs au-dessus des eaux : celui de son etage, ou qu'elle soit. Une vache
/// d'ici emmenee au Japon donne encore son lait de plaine.
pub fn lait(_: Espece, hauteur: i32) -> Option<Id> {
    Some(if hauteur >= ALPAGE {
        LAIT_ALPAGE
    } else if hauteur >= MONTAGNE {
        LAIT_MONTAGNE
    } else {
        LAIT_PLAINE
    })
}

pub const FERME_SUISSE: Ferme = Ferme { traite: &[VACHE_BRUNE, VACHE_TACHETEE, VACHE_D_HERENS, CHEVRE_COL_NOIR], lait, toison: &[(NEZ_NOIR, LAINE_NEZ_NOIR)] };

// ------------------------------------------------------------------ les creatures de la nuit (lot B11)

/// La tranche des creatures de la nuit : loin apres celles des USA et des betes de la ferme suisse.
pub const NUITS_DEBUT: Espece = PAYS + 0x600;
/// Le porteur de borne : il porte la pierre brulante qu'il a deplacee de son vivant ; son coup creuse le sol.
pub const PORTEUR_DE_BORNE: Espece = NUITS_DEBUT;
/// Le reitre de fer : une bande de trois, hallebarde au poing, lents et cuirasses.
pub const REITRE_DE_FER: Espece = NUITS_DEBUT + 1;
/// Le cristallier de glace : il vit dans les grottes, casse les lampes, craint le feu.
pub const CRISTALLIER: Espece = NUITS_DEBUT + 2;
/// Le bonhomme d'hiver : immobile tant qu'on le regarde, il fond au feu.
pub const BONHOMME_HIVER: Espece = NUITS_DEBUT + 3;

pub static NUITS: &[Bete] = &[
    Bete { mot: "porteur_de_borne", nom: "un porteur de borne", base: mk::ZOMBIE, hp: 30.0, degats: 5.0, pas: 0.8, taille: (0.35, 2.0), butin: &[(BORNE as items::Id, 0, 1), (items::COAL, 0, 2), (items::SPORE, 0, 2)], mange: &[] },
    Bete { mot: "reitre_de_fer", nom: "un reître de fer", base: mk::ZOMBIE, hp: 24.0, degats: 4.0, pas: 0.7, taille: (0.3, 1.95), butin: &[(items::IRON_NUGGET, 1, 3)], mange: &[] },
    Bete { mot: "cristallier_de_glace", nom: "un cristallier de glace", base: mk::ZOMBIE, hp: 18.0, degats: 4.0, pas: 1.05, taille: (0.3, 1.7), butin: &[(CRISTAL_ROCHE, 0, 2)], mange: &[] },
    Bete { mot: "bonhomme_d_hiver", nom: "un bonhomme d'hiver", base: mk::ZOMBIE, hp: 20.0, degats: 4.0, pas: 1.1, taille: (0.4, 1.9), butin: &[(items::SNOWBALL, 1, 4), (items::STICK, 0, 2)], mange: &[] },
];

/// Les creatures de la nuit de Suisse.
pub fn de_la_nuit(e: Espece) -> bool {
    (NUITS_DEBUT..NUITS_DEBUT + NUITS.len() as Espece).contains(&e)
}

// ------------------------------------------------------------------ les creatures de legende (lots B12 a B14)

/// La tranche des creatures de legende : apres celles de la nuit. Leur conduite est dans `server::mobs::suisse_legendes`
/// et `server::mobs::boss_suisse`.
pub const LEGENDES_DEBUT: Espece = PAYS + 0x700;
/// La vouivre du Jura : elle pose son escarboucle pour se baigner.
pub const VOUIVRE: Espece = LEGENDES_DEBUT;
/// Le basilic : son regard fige ; un miroir le lui rend.
pub const BASILIC: Espece = LEGENDES_DEBUT + 1;
/// Le dahu : deux pattes plus courtes, un seul sens de marche.
pub const DAHU: Espece = LEGENDES_DEBUT + 2;
/// Le diable du pont : il batit en une nuit, et prend le premier qui passe.
pub const DIABLE_DU_PONT: Espece = LEGENDES_DEBUT + 3;
/// Le nain de montagne : il repare un outil contre du lait.
pub const NAIN: Espece = LEGENDES_DEBUT + 4;
/// Le servan : l'esprit de la ferme, qui range ou derange.
pub const SERVAN: Espece = LEGENDES_DEBUT + 5;
/// L'automate horloger : il garde la manufacture ; remonte, il obeit.
pub const AUTOMATE_HORLOGER: Espece = LEGENDES_DEBUT + 6;
/// La Creature du glacier : elle fuit, observe, et aide qui se perd.
pub const CREATURE_DU_GLACIER: Espece = LEGENDES_DEBUT + 7;
/// Un marcheur de la procession du glacier.
pub const PROCESSION: Espece = LEGENDES_DEBUT + 8;
/// Les deux boss : le belier de glace, et le dragon du Pilate.
pub const ROLLIBOCK: Espece = LEGENDES_DEBUT + 9;
pub const DRAGON_DU_PILATE: Espece = LEGENDES_DEBUT + 10;

pub static LEGENDES: &[Bete] = &[
    Bete { mot: "vouivre", nom: "la vouivre", base: mk::KOMORI, hp: 60.0, degats: 6.0, pas: 1.0, taille: (0.6, 1.2), butin: &[(items::LEATHER, 1, 3)], mange: &[] },
    Bete { mot: "basilic", nom: "un basilic", base: mk::ZOMBIE, hp: 30.0, degats: 4.0, pas: 0.9, taille: (0.4, 1.1), butin: &[(items::FEATHER, 1, 3), (crate::blocks::STONE as Id, 1, 3)], mange: &[] },
    Bete { mot: "dahu", nom: "un dahu", base: mk::COW, hp: 12.0, degats: 0.0, pas: 1.2, taille: (0.36, 1.2), butin: &[(FOURRURE, 0, 1)], mange: &[GRAINS_SEIGLE, CHOU] },
    Bete { mot: "diable_du_pont", nom: "le diable du pont", base: mk::COW, hp: 40.0, degats: 0.0, pas: 1.0, taille: (0.3, 1.95), butin: &[], mange: &[] },
    Bete { mot: "nain_de_montagne", nom: "un nain de montagne", base: mk::COW, hp: 20.0, degats: 0.0, pas: 1.0, taille: (0.25, 1.0), butin: &[], mange: &[] },
    Bete { mot: "servan", nom: "un servan", base: mk::COW, hp: 10.0, degats: 0.0, pas: 1.5, taille: (0.22, 0.8), butin: &[], mange: &[] },
    Bete { mot: "automate_horloger", nom: "un automate horloger", base: mk::ZOMBIE, hp: 50.0, degats: 7.0, pas: 0.85, taille: (0.4, 1.95), butin: &[(ROUAGE, 1, 3), (RESSORT, 0, 1)], mange: &[] },
    Bete { mot: "creature_du_glacier", nom: "la Créature du glacier", base: mk::COW, hp: 80.0, degats: 6.0, pas: 1.8, taille: (0.45, 2.4), butin: &[], mange: &[] },
    Bete { mot: "marcheur_du_glacier", nom: "un marcheur de la procession", base: mk::COW, hp: 20.0, degats: 0.0, pas: 0.8, taille: (0.3, 1.9), butin: &[], mange: &[] },
    Bete { mot: "rollibock", nom: "le Rollibock", base: mk::ZOMBIE, hp: 300.0, degats: 9.0, pas: 1.1, taille: (0.95, 2.5), butin: &[(CRISTAL_ROCHE, 6, 12)], mange: &[] },
    Bete { mot: "dragon_du_pilate", nom: "le dragon du Pilate", base: mk::KOMORI, hp: 300.0, degats: 9.0, pas: 1.0, taille: (1.5, 2.2), butin: &[(items::LEATHER, 4, 8), (items::GOLD_INGOT, 4, 10)], mange: &[] },
];

// ------------------------------------------------------------------ les aides (lot M15)

/// La tranche de ce que l'on fabrique et qui marche : la servante a the.
pub const AIDES_DEBUT: Espece = PAYS + 0x780;
/// La servante a the : un corps de karakuri sur un mouvement d'horloger ; elle porte la tasse a qui n'est pas son maitre,
/// salue, et revient.
pub const SERVANTE: Espece = AIDES_DEBUT;

pub static AIDES: &[Bete] = &[Bete { mot: "servante_a_the", nom: "une servante à thé", base: mk::COW, hp: 12.0, degats: 0.0, pas: 0.8, taille: (0.25, 0.95), butin: &[(SERVANTE_THE, 1, 1)], mange: &[] }];

/// Une bete de la ferme.
pub fn de_la_ferme(e: Espece) -> bool {
    (FERME..FERME + BETES_DE_FERME.len() as Espece).contains(&e)
}

/// Une creature de legende de la Suisse.
pub fn de_legende(e: Espece) -> bool {
    (LEGENDES_DEBUT..LEGENDES_DEBUT + LEGENDES.len() as Espece).contains(&e)
}

/// Celles qui volent.
pub fn legende_ailee(e: Espece) -> bool {
    matches!(e, VOUIVRE | DRAGON_DU_PILATE)
}

/// Les deux boss.
pub fn boss(e: Espece) -> bool {
    matches!(e, ROLLIBOCK | DRAGON_DU_PILATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B4 et B6 : cinq betes et deux chiens, dans leur tranche, qui ne croise ni les USA ni rien d'autre ; le lait
    /// suit l'etage.
    #[test]
    fn les_cinq_betes_de_ferme() {
        assert_eq!(BETES_DE_FERME.len(), 8);
        let suisse = crate::terre::nation(crate::terre::SUISSE).unwrap();
        for (k, b) in BETES_DE_FERME.iter().enumerate() {
            let e = FERME + k as u32;
            assert_eq!(crate::betes::fiche(e).map(|f| f.mot), Some(b.mot));
            assert_eq!(crate::betes::nation(e).map(|n| n.terre), Some(suisse.terre));
            assert!(!mk::hostile(e) && (e == HABITANT || !b.mange.is_empty()));
        }
        assert!(crate::betes::fiche(crate::usa::betes::PIRATE + 1).is_none(), "la tranche des USA reste la leur");
        assert!(crate::betes::de(crate::terre::SUISSE).filter(|e| (FERME..super::super::faune::FAUNE).contains(e)).eq(FERME..FERME + 8));
        assert!(chien(SAINT_BERNARD) && chien(BOUVIER) && !chien(NEZ_NOIR) && !ferme::traite(SAINT_BERNARD));
        assert_eq!(mk::base(SAINT_BERNARD), mk::OKAMI);
        // Le lait, le seau du jeu, la laine.
        use crate::ferme;
        assert_eq!([0, 29, 30, 124, 125, 200].map(|h| ferme::lait(VACHE_BRUNE, h)), [LAIT_PLAINE, LAIT_PLAINE, LAIT_MONTAGNE, LAIT_MONTAGNE, LAIT_ALPAGE, LAIT_ALPAGE]);
        assert_eq!(ferme::lait(crate::usa::betes::VACHE, 200), items::MILK_BUCKET);
        assert!(ferme::traite(CHEVRE_COL_NOIR) && ferme::traite(crate::usa::betes::VACHE) && !ferme::traite(NEZ_NOIR) && !ferme::traite(crate::usa::betes::BISON));
        assert_eq!((ferme::toison(NEZ_NOIR), ferme::toison(crate::usa::betes::MOUTON)), (Some(LAINE_NEZ_NOIR), None));
    }

    /// B11 : quatre creatures de la nuit, a leur tranche, chacune a sa fiche et de la Suisse ; aucune ne prend le
    /// numero d'une autre.
    #[test]
    fn les_creatures_de_la_nuit_ont_leur_tranche() {
        assert_eq!(NUITS.len(), 4);
        for e in [PORTEUR_DE_BORNE, REITRE_DE_FER, CRISTALLIER, BONHOMME_HIVER] {
            let b = crate::betes::fiche(e).expect("une fiche");
            assert!(de_la_nuit(e) && mk::hostile(e) && crate::betes::nation(e).is_some_and(|n| n.terre == crate::terre::SUISSE), "{}", b.mot);
            assert_eq!(crate::commands::mob_from(b.mot), Some(e));
        }
        assert!(crate::usa::betes::BETES.len() < 0x600);
    }

    /// B12 a B14 : neuf rares et deux boss, dans leur tranche, apres toutes les autres dans la fiche du pays (le rang d'une
    /// stele maudite deja posee ne change pas).
    #[test]
    fn les_legendes_ont_leur_tranche() {
        assert_eq!(LEGENDES.len(), 11);
        for (k, b) in LEGENDES.iter().enumerate() {
            let e = LEGENDES_DEBUT + k as Espece;
            assert_eq!(crate::commands::mob_from(b.mot), Some(e), "{}", b.mot);
            assert!(de_legende(e) && !de_la_nuit(e) && crate::usa::faune::legende(e), "{}", b.mot);
            assert_eq!(crate::usa::faune::boss(e), k >= 9);
            assert_eq!(crate::usa::faune::volante(e), matches!(e, VOUIVRE | DRAGON_DU_PILATE));
            // Les douces ne sont pas des monstres.
            assert_eq!(mk::hostile(e), matches!(e, BASILIC | AUTOMATE_HORLOGER | ROLLIBOCK) || mk::hostile(mk::KOMORI) && legende_ailee(e), "{}", b.mot);
        }
        let n = crate::betes::de(crate::terre::SUISSE).collect::<Vec<_>>();
        assert_eq!(n[n.len() - 2..], [DRAGON_DU_PILATE, SERVANTE]);
        assert!(!mk::hostile(SERVANTE) && crate::usa::faune::legende(SERVANTE) && !de_legende(SERVANTE));
    }
}
