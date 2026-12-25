//! Les betes sauvages de la Suisse (lots B7 a B10 de son plan) : la montagne, la foret, les lacs et les torrents.
//! Elles ouvrent leur tranche a elles (`FAUNE`), loin de celles des USA et de la ferme suisse ; chacune prete les
//! gestes d'une creature du Japon (`base`) et garde son numero, son modele et son caractere, comme celles des USA
//! (`usa::faune`). Leur conduite est dans `server::mobs::suisse_faune`.
//!
//! - La harde : une seule harde de bouquetins vit au plus haut d'un massif perdu (`harde`). Ailleurs, aucun bouquetin
//!   ne nait tant qu'on n'en a pas relache trois, eleves, dans ce massif (le serveur le garde avec le monde).
//! - Le parc (`parc`) : une zone tiree de la graine, au sud des Alpes. Rien ne s'y chasse ni ne s'y coupe.
use super::regions::{BANDES, DEPART, Region};
use crate::apport::*;
use crate::betes::Bete;
use crate::gen::Seed;
use crate::items;
use crate::mobs::{self as mk, Espece};
use crate::registre::PAYS;
use crate::usa::faune::{Caractere, Niveau};
use crate::util::hash;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Le debut de la tranche des betes sauvages suisses : apres la ferme (`FERME`, a `PAYS + 0x1000`), la place de deux
/// cent cinquante-six betes de ferme.
pub const FAUNE: Espece = PAYS + 0x1100;

// La montagne (B8), et le bouquetin a sauver (B7).
pub const BOUQUETIN: Espece = FAUNE;
pub const CHAMOIS: Espece = FAUNE + 1;
pub const MARMOTTE: Espece = FAUNE + 2;
pub const LIEVRE_VARIABLE: Espece = FAUNE + 3;
pub const HERMINE: Espece = FAUNE + 4;
pub const LAGOPEDE: Espece = FAUNE + 5;
pub const AIGLE_ROYAL: Espece = FAUNE + 6;
pub const GYPAETE: Espece = FAUNE + 7;
// La foret (B9), la vipere et l'apollon.
pub const CERF_ELAPHE: Espece = FAUNE + 8;
pub const CHEVREUIL: Espece = FAUNE + 9;
pub const LYNX: Espece = FAUNE + 10;
pub const OURS_BRUN: Espece = FAUNE + 11;
pub const ECUREUIL: Espece = FAUNE + 12;
pub const BLAIREAU: Espece = FAUNE + 13;
pub const GRAND_TETRAS: Espece = FAUNE + 14;
pub const CASSENOIX: Espece = FAUNE + 15;
pub const SALAMANDRE: Espece = FAUNE + 16;
pub const VIPERE: Espece = FAUNE + 17;
pub const APOLLON: Espece = FAUNE + 18;
pub const SANGLIER: Espece = FAUNE + 19;
// Les lacs et les torrents (B10), et la cigogne.
pub const TRUITE: Espece = FAUNE + 20;
pub const OMBLE: Espece = FAUNE + 21;
pub const FERA: Espece = FAUNE + 22;
pub const BROCHET: Espece = FAUNE + 23;
pub const CYGNE: Espece = FAUNE + 24;
pub const GREBE: Espece = FAUNE + 25;
pub const ECREVISSE: Espece = FAUNE + 26;
pub const CIGOGNE: Espece = FAUNE + 27;

/// La table ne fait que s'allonger : le rang d'une ligne est son numero, a partir de `FAUNE`.
pub static SAUVAGES: &[Bete] = &[
    Bete { mot: "bouquetin_des_alpes", nom: "un bouquetin des Alpes", base: mk::KAMOSHIKA, hp: 16.0, degats: 4.0, pas: 1.0, taille: (0.42, 1.35), butin: &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], mange: &[GRAINS_SEIGLE, CHOU, GRAINS_ORGE] },
    Bete { mot: "chamois", nom: "un chamois", base: mk::KAMOSHIKA, hp: 12.0, degats: 0.0, pas: 1.3, taille: (0.36, 1.2), butin: &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], mange: &[GRAINS_SEIGLE, CHOU] },
    Bete { mot: "marmotte", nom: "une marmotte", base: mk::COW, hp: 6.0, degats: 0.0, pas: 0.9, taille: (0.25, 0.5), butin: &[(FOURRURE, 0, 1)], mange: &[CHOU, POIREAU] },
    Bete { mot: "lievre_variable", nom: "un lièvre variable", base: mk::USAGI, hp: 4.0, degats: 0.0, pas: 1.2, taille: (0.22, 0.5), butin: &[(FOURRURE, 0, 1)], mange: &[CHOU, BETTERAVE] },
    Bete { mot: "hermine", nom: "une hermine", base: mk::COW, hp: 4.0, degats: 0.0, pas: 1.3, taille: (0.15, 0.3), butin: &[(FOURRURE, 0, 1)], mange: &[items::RAW_BIRD] },
    Bete { mot: "lagopede", nom: "un lagopède", base: mk::CHICKEN, hp: 4.0, degats: 0.0, pas: 1.0, taille: (0.22, 0.55), butin: &[(items::RAW_BIRD, 1, 1), (items::FEATHER, 0, 2)], mange: &[GRAINS_SEIGLE, GRAINS_ORGE] },
    Bete { mot: "aigle_royal", nom: "un aigle royal", base: mk::KOMORI, hp: 14.0, degats: 4.0, pas: 1.0, taille: (0.4, 0.8), butin: &[(items::FEATHER, 0, 2)], mange: &[GIBIER_CRU] },
    Bete { mot: "gypaete_barbu", nom: "un gypaète barbu", base: mk::KOMORI, hp: 18.0, degats: 0.0, pas: 1.0, taille: (0.5, 0.9), butin: &[(items::FEATHER, 0, 2)], mange: &[items::BONE] },
    Bete { mot: "cerf_des_alpes", nom: "un cerf des Alpes", base: mk::COW, hp: 16.0, degats: 0.0, pas: 1.25, taille: (0.48, 1.7), butin: &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], mange: &[items::APPLE, BETTERAVE] },
    Bete { mot: "chevreuil", nom: "un chevreuil", base: mk::COW, hp: 10.0, degats: 0.0, pas: 1.35, taille: (0.34, 1.2), butin: &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], mange: &[items::APPLE, CHOU] },
    Bete { mot: "lynx", nom: "un lynx", base: mk::COW, hp: 18.0, degats: 5.0, pas: 1.35, taille: (0.36, 0.9), butin: &[(FOURRURE, 1, 1)], mange: &[GIBIER_CRU] },
    // Rare, et il fuit : le dernier ours sauvage du pays a ete tue en 1904.
    Bete { mot: "ours_brun", nom: "un ours brun", base: mk::COW, hp: 34.0, degats: 7.0, pas: 1.1, taille: (0.7, 1.5), butin: &[(FOURRURE, 1, 2)], mange: &[MYRTILLES, items::RAW_SAKE] },
    Bete { mot: "ecureuil_roux", nom: "un écureuil roux", base: mk::COW, hp: 3.0, degats: 0.0, pas: 1.3, taille: (0.15, 0.4), butin: &[], mange: &[NOIX_PECAN] },
    Bete { mot: "blaireau", nom: "un blaireau", base: mk::COW, hp: 10.0, degats: 3.0, pas: 0.9, taille: (0.3, 0.55), butin: &[(FOURRURE, 0, 1)], mange: &[POMME_DE_TERRE, items::APPLE] },
    Bete { mot: "grand_tetras", nom: "un grand tétras", base: mk::CHICKEN, hp: 8.0, degats: 0.0, pas: 1.0, taille: (0.3, 0.9), butin: &[(items::RAW_BIRD, 1, 2), (items::FEATHER, 1, 3)], mange: &[MYRTILLES, GRAINS_SEIGLE] },
    // Il cache des graines d'arole ; celles qu'il oublie deviennent des arbres.
    Bete { mot: "cassenoix", nom: "un cassenoix", base: mk::CHICKEN, hp: 4.0, degats: 0.0, pas: 1.1, taille: (0.2, 0.5), butin: &[(items::FEATHER, 0, 1)], mange: &[NOIX_PECAN] },
    Bete { mot: "salamandre_tachetee", nom: "une salamandre tachetée", base: mk::COW, hp: 4.0, degats: 0.0, pas: 0.5, taille: (0.16, 0.2), butin: &[], mange: &[items::SPIDER_EYE] },
    Bete { mot: "vipere_aspic", nom: "une vipère aspic", base: mk::COW, hp: 6.0, degats: 3.0, pas: 0.6, taille: (0.25, 0.3), butin: &[], mange: &[] },
    Bete { mot: "apollon", nom: "un papillon apollon", base: mk::KOMORI, hp: 1.0, degats: 0.0, pas: 1.0, taille: (0.13, 0.25), butin: &[], mange: &[] },
    Bete { mot: "sanglier_d_europe", nom: "un sanglier d'Europe", base: mk::COW, hp: 20.0, degats: 5.0, pas: 1.15, taille: (0.45, 1.0), butin: &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 1)], mange: &[POMME_DE_TERRE, NOIX_PECAN, BETTERAVE] },
    Bete { mot: "truite", nom: "une truite", base: mk::SAKE, hp: 3.0, degats: 0.0, pas: 1.2, taille: (0.25, 0.3), butin: &[(items::RAW_SAKE, 1, 1)], mange: &[] },
    Bete { mot: "omble_chevalier", nom: "un omble chevalier", base: mk::SAKE, hp: 3.0, degats: 0.0, pas: 1.1, taille: (0.25, 0.3), butin: &[(items::RAW_SAKE, 1, 1)], mange: &[] },
    Bete { mot: "fera", nom: "une féra", base: mk::SABA, hp: 3.0, degats: 0.0, pas: 1.0, taille: (0.25, 0.3), butin: &[(items::RAW_FISH, 1, 1)], mange: &[] },
    Bete { mot: "brochet", nom: "un brochet", base: mk::SAKE, hp: 6.0, degats: 0.0, pas: 1.3, taille: (0.3, 0.35), butin: &[(items::RAW_FISH, 1, 2)], mange: &[] },
    Bete { mot: "cygne", nom: "un cygne", base: mk::IRUKA, hp: 10.0, degats: 3.0, pas: 1.0, taille: (0.35, 0.8), butin: &[(items::FEATHER, 1, 3)], mange: &[GRAINS_ORGE, GRAINS_SEIGLE] },
    Bete { mot: "grebe_huppe", nom: "un grèbe huppé", base: mk::IRUKA, hp: 6.0, degats: 0.0, pas: 1.0, taille: (0.22, 0.45), butin: &[(items::FEATHER, 0, 2)], mange: &[items::RAW_FISH] },
    Bete { mot: "ecrevisse", nom: "une écrevisse", base: mk::IRUKA, hp: 4.0, degats: 2.0, pas: 1.0, taille: (0.18, 0.2), butin: &[(CRABE_CRU, 1, 1)], mange: &[items::RAW_FISH] },
    Bete { mot: "cigogne", nom: "une cigogne blanche", base: mk::KOMORI, hp: 10.0, degats: 0.0, pas: 1.0, taille: (0.4, 1.0), butin: &[(items::FEATHER, 0, 2)], mange: &[] },
];

const CALME: Caractere = Caractere { fuite: 0.0, approche: 0.0, nuit: false, riposte: false, une_fois: false, recul: 6.0, charge: 1.6, chasse: &[], allure: (0.0, 0.0), fond: false, rive: 0.3, loin: 10, niveau: Niveau::Entre };

/// Une bete sauvage de Suisse.
pub fn sauvage(e: Espece) -> bool {
    (FAUNE..FAUNE + SAUVAGES.len() as Espece).contains(&e)
}

/// Son caractere, si c'est une bete sauvage de Suisse.
pub fn de(e: Espece) -> Option<Caractere> {
    let fuit = |fuite| Caractere { fuite, ..CALME };
    Some(match e {
        BOUQUETIN => Caractere { riposte: true, une_fois: true, recul: 10.0, charge: 1.8, ..fuit(5.0) },
        CHAMOIS => fuit(14.0),
        MARMOTTE => fuit(5.0),
        LIEVRE_VARIABLE => fuit(9.0),
        HERMINE => fuit(5.0),
        LAGOPEDE => fuit(4.0),
        AIGLE_ROYAL => Caractere { chasse: &[MARMOTTE, LIEVRE_VARIABLE, LAGOPEDE], ..CALME },
        GYPAETE => CALME,
        CERF_ELAPHE => Caractere { riposte: true, une_fois: true, recul: 11.0, charge: 1.8, ..fuit(12.0) },
        CHEVREUIL => fuit(13.0),
        LYNX => Caractere { chasse: &[CHEVREUIL, LIEVRE_VARIABLE, CHAMOIS, MARMOTTE], riposte: true, une_fois: true, ..fuit(10.0) },
        // L'ours brun fuit de loin ; frappe, il se retourne.
        OURS_BRUN => Caractere { riposte: true, une_fois: true, charge: 1.7, recul: 9.0, ..fuit(18.0) },
        ECUREUIL => fuit(6.0),
        BLAIREAU => Caractere { riposte: true, une_fois: true, recul: 4.0, ..fuit(4.0) },
        GRAND_TETRAS => fuit(8.0),
        CASSENOIX => fuit(6.0),
        SALAMANDRE => CALME,
        VIPERE => Caractere { recul: 2.0, ..CALME },
        APOLLON => CALME,
        SANGLIER => Caractere { riposte: true, charge: 1.9, recul: 9.0, ..fuit(8.0) },
        CYGNE => Caractere { approche: 2.2, riposte: true, une_fois: true, recul: 4.0, allure: (1.8, 0.8), rive: 0.15, niveau: Niveau::Surface, ..CALME },
        GREBE => Caractere { allure: (2.4, 0.5), rive: 0.05, niveau: Niveau::Surface, loin: 14, ..CALME },
        ECREVISSE => Caractere { riposte: true, une_fois: true, recul: 2.0, allure: (1.0, 0.6), fond: true, rive: 0.2, niveau: Niveau::Fond, loin: 6, ..CALME },
        CIGOGNE => CALME,
        TRUITE | OMBLE | FERA | BROCHET => CALME,
        _ => return None,
    })
}

/// Celles qui nagent (le serveur les mene comme le castor).
pub fn nageuse(e: Espece) -> bool {
    matches!(e, CYGNE | GREBE | ECREVISSE)
}

/// Celles qui volent.
pub fn volante(e: Espece) -> bool {
    matches!(e, AIGLE_ROYAL | GYPAETE | APOLLON | CIGOGNE)
}

/// Celles qui vont de fleur en fleur.
pub fn butineuse(e: Espece) -> bool {
    e == APOLLON
}

/// Les poissons.
pub fn poisson(e: Espece) -> bool {
    matches!(e, TRUITE | OMBLE | FERA | BROCHET)
}

/// Le climat ou elle fait des petits : temperatures, puis humidite. Rien : partout.
pub fn climat(e: Espece) -> Option<((f32, f32), (f32, f32))> {
    Some(match e {
        BOUQUETIN | CHAMOIS | MARMOTTE | LIEVRE_VARIABLE | LAGOPEDE | HERMINE => ((-1.0, 0.5), (0.0, 1.0)),
        CERF_ELAPHE | CHEVREUIL | SANGLIER | BLAIREAU | ECUREUIL | OURS_BRUN | LYNX => ((-0.2, 1.0), (0.2, 1.0)),
        GRAND_TETRAS | CASSENOIX => ((-0.6, 0.6), (0.2, 1.0)),
        VIPERE => ((0.1, 1.5), (0.0, 0.8)),
        _ => return None,
    })
}

// ------------------------------------------------------------------ la harde (B7) et le parc

/// Le debut d'une region, en blocs vers le sud depuis le depart.
fn bande(r: Region) -> (i32, i32) {
    let mut z = -(DEPART as i32);
    for (x, l) in BANDES {
        if x == r {
            return (z, z + l);
        }
        z += l;
    }
    (0, 0)
}

fn cache(table: &'static OnceLock<Mutex<HashMap<u64, [i32; 3]>>>, seed: Seed, f: impl FnOnce() -> [i32; 3]) -> [i32; 3] {
    let t = table.get_or_init(Default::default);
    if let Some(p) = t.lock().unwrap().get(&seed.full) {
        return *p;
    }
    let p = f();
    t.lock().unwrap().insert(seed.full, p);
    p
}

/// La seule harde de bouquetins : le plus haut sommet d'un massif des Hautes Alpes tire de la graine ; ou elle se
/// tient (le sol du sommet, plus un).
pub fn harde(seed: Seed) -> [i32; 3] {
    static H: OnceLock<Mutex<HashMap<u64, [i32; 3]>>> = OnceLock::new();
    cache(&H, seed, || {
        let (nord, sud) = bande(Region::HautesAlpes);
        let x0 = (hash(11, 0xB0C, 7, seed.n) % 4000) as i32 - 2000;
        let z0 = (nord + sud) / 2;
        let mut haut = (i32::MIN, 0, 0);
        for i in -6..=6 {
            for k in -4..=4 {
                let (x, z) = (x0 + i * 80, z0 + k * 80);
                let (h, _) = super::colonne(seed, x, z);
                if h > haut.0 {
                    haut = (h, x, z);
                }
            }
        }
        // Le sommet a pres, autour du meilleur point.
        let (_, cx, cz) = haut;
        for i in -5..=5 {
            for k in -5..=5 {
                let (x, z) = (cx + i * 8, cz + k * 8);
                let (h, _) = super::colonne(seed, x, z);
                if h > haut.0 {
                    haut = (h, x, z);
                }
            }
        }
        [haut.1, haut.0 + 1, haut.2]
    })
}

/// Le cote d'un massif : on y repeuple les bouquetins d'un coup.
pub const MASSIF: i32 = 512;

/// Le massif d'un point.
pub fn massif(x: i32, z: i32) -> (i32, i32) {
    (x.div_euclid(MASSIF), z.div_euclid(MASSIF))
}

/// Le parc : son centre et son rayon. Au sud des Alpes, comme le vrai, ne au-dessus de l'Engadine en 1914.
pub fn parc(seed: Seed) -> [i32; 3] {
    static P: OnceLock<Mutex<HashMap<u64, [i32; 3]>>> = OnceLock::new();
    cache(&P, seed, || {
        let (nord, sud) = bande(Region::AlpesDuSud);
        let x = (hash(3, 0x9A2C, 5, seed.n) % 3000) as i32 - 1500;
        let z = nord + 200 + (hash(5, 0x9A2C, 3, seed.n) % (sud - nord - 400).max(1) as u32) as i32;
        [x, z, 160]
    })
}

/// Ce point est-il dans le parc ?
pub fn dans_le_parc(seed: Seed, x: i32, z: i32) -> bool {
    let [cx, cz, r] = parc(seed);
    let (dx, dz) = ((x - cx) as i64, (z - cz) as i64);
    dx * dx + dz * dz <= (r as i64) * (r as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::betes::fiche;

    /// B8 a B10 : vingt-huit betes, dans leur tranche, chacune de la Suisse et a son caractere ; celles de l'eau et
    /// de l'air sont a part.
    #[test]
    fn les_betes_sauvages_ont_leur_tranche() {
        assert_eq!(SAUVAGES.len(), 28);
        for k in 0..SAUVAGES.len() as Espece {
            let e = FAUNE + k;
            let b = fiche(e).expect("une fiche");
            assert!(sauvage(e) && de(e).is_some(), "{}", b.mot);
            assert!(crate::betes::nation(e).is_some_and(|n| n.terre == crate::terre::SUISSE));
            assert!(!mk::hostile(e) && crate::usa::faune::sauvage(e) != poisson(e), "{}", b.mot);
            assert_eq!(crate::commands::mob_from(b.mot), Some(e));
            assert_eq!(crate::usa::faune::nageuse(e), nageuse(e));
            assert_eq!(crate::usa::faune::volante(e), volante(e));
            if nageuse(e) {
                assert!(de(e).unwrap().allure.0 > 0.0);
            }
            assert!(de(e).unwrap().chasse.iter().all(|x| fiche(*x).is_some()));
        }
        assert!(!sauvage(FAUNE - 1) && !sauvage(FAUNE + SAUVAGES.len() as Espece));
        assert!(fiche(super::super::betes::FERME + 8).is_none(), "la ferme ne deborde pas sur la faune");
    }

    /// B7 : la harde est au plus haut ; le parc est au sud des Alpes, toujours le meme pour une graine.
    #[test]
    fn la_harde_et_le_parc() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        let h = harde(seed);
        assert_eq!(h, harde(seed));
        let (_, sud) = bande(Region::HautesAlpes);
        assert!(h[2] < sud + 200 && h[1] > seed.sea() + 120, "{h:?} au-dessus de {}", seed.sea());
        let [x, z, r] = parc(seed);
        assert!(dans_le_parc(seed, x, z) && dans_le_parc(seed, x + r - 1, z) && !dans_le_parc(seed, x + r + 1, z));
        let autre = crate::terre::graine(Seed::current(8), crate::terre::SUISSE);
        assert_ne!(parc(seed), parc(autre));
        assert_eq!(massif(-1, 511), (-1, 0));
    }
}
