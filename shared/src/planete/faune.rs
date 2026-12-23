//! Les betes de la Terre (lot J1 de `docs/plan-terre/07-jeu-et-service.md`) : celles que les pays du jeu n'avaient pas, et
//! ou vit chacune, d'apres sa vraie region. Celles du Japon vivent au Japon, celles des USA en Amerique du Nord, celles
//! de la Suisse dans les Alpes ; leurs gestes sont dans `server::mobs::faune`, leurs modeles dans `client::betes_monde`.
use super::milieu::{self as m, region, Milieu, Region};
use crate::apport::*;
use crate::betes::Bete;
use crate::items;
use crate::mobs::{self as mk, Espece};
use crate::registre::PAYS;
use crate::suisse::betes::{CHEVRE_COL_NOIR, NEZ_NOIR, VACHE_BRUNE, VACHE_D_HERENS, VACHE_TACHETEE};
use crate::usa::betes as us;
use crate::usa::faune::{Caractere, Niveau, CALME};

/// Le debut de leur tranche : loin apres les USA et la Suisse.
pub const DEBUT: Espece = PAYS + 0x2000;

macro_rules! especes {
    ($($nom:ident)*) => { especes!(@ 0u32; $($nom)*); };
    (@ $k:expr; $nom:ident $($reste:ident)*) => { pub const $nom: Espece = DEBUT + $k; especes!(@ $k + 1; $($reste)*); };
    (@ $k:expr;) => { const COMBIEN: usize = $k as usize; };
}
especes! {
    LION ELEPHANT GIRAFE ZEBRE GNOU GAZELLE HIPPOPOTAME AUTRUCHE RHINOCEROS GORILLE
    TIGRE YACK CHAMEAU BOUQUETIN CERF_ELAPHE RENNE OURS_BLANC
    JAGUAR VIGOGNE CAPYBARA TAPIR NANDOU ARA
    KANGOUROU EMEU KOALA KIWI MANCHOT PHOQUE CROCODILE
}

const fn t(mot: &'static str, nom: &'static str, hp: f64, degats: f64, pas: f64, taille: (f64, f64), butin: &'static [(items::Id, u8, u8)], mange: &'static [items::Id]) -> Bete {
    Bete { mot, nom, base: mk::COW, hp, degats, pas, taille, butin, mange }
}

/// La table ne fait que s'allonger : le rang d'une ligne est son numero, a partir de `DEBUT`.
pub static BETES: &[Bete; COMBIEN] = &[
    t("lion", "un lion", 30.0, 7.0, 1.3, (0.5, 1.35), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("elephant", "un éléphant", 80.0, 12.0, 0.9, (1.15, 3.3), &[], &[items::APPLE, GERBE_BLE]),
    t("girafe", "une girafe", 40.0, 6.0, 1.15, (0.6, 4.7), &[(items::LEATHER, 1, 2)], &[items::APPLE]),
    t("zebre", "un zèbre", 20.0, 0.0, 1.35, (0.5, 1.6), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[GERBE_BLE]),
    t("gnou", "un gnou", 22.0, 4.0, 1.25, (0.5, 1.6), &[(GIBIER_CRU, 2, 4), (items::LEATHER, 1, 2)], &[GERBE_BLE]),
    t("gazelle", "une gazelle", 10.0, 0.0, 1.5, (0.35, 1.3), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    Bete { base: mk::IRUKA, ..t("hippopotame", "un hippopotame", 60.0, 10.0, 1.0, (0.95, 1.7), &[(items::LEATHER, 1, 3)], &[GERBE_BLE]) },
    t("autruche", "une autruche", 16.0, 4.0, 1.7, (0.45, 2.3), &[(GIBIER_CRU, 1, 3), (items::FEATHER, 2, 4)], &[GRAINS_BLE, GRAINS_MAIS]),
    t("rhinoceros", "un rhinocéros", 60.0, 11.0, 1.0, (0.95, 1.9), &[], &[GERBE_BLE]),
    t("gorille", "un gorille", 40.0, 8.0, 0.95, (0.6, 1.6), &[], &[items::APPLE]),
    t("tigre", "un tigre", 36.0, 8.0, 1.35, (0.5, 1.2), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("yack", "un yack", 32.0, 6.0, 0.9, (0.65, 1.8), &[(items::RAW_MEAT, 2, 4), (FOURRURE, 1, 2)], &[GERBE_BLE]),
    t("chameau", "un chameau", 30.0, 0.0, 0.95, (0.6, 2.4), &[(items::LEATHER, 1, 2)], &[GERBE_BLE, FIGUE_BARBARIE]),
    t("bouquetin", "un bouquetin", 14.0, 4.0, 1.2, (0.42, 1.4), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("cerf_elaphe", "un cerf élaphe", 18.0, 0.0, 1.25, (0.5, 1.8), &[(GIBIER_CRU, 2, 4), (items::LEATHER, 1, 2)], &[items::APPLE, GERBE_BLE]),
    t("renne", "un renne", 18.0, 0.0, 1.15, (0.48, 1.6), &[(GIBIER_CRU, 2, 3), (items::LEATHER, 1, 2)], &[GERBE_BLE]),
    t("ours_blanc", "un ours blanc", 44.0, 9.0, 1.15, (0.75, 1.6), &[(FOURRURE, 1, 2)], &[items::RAW_SAKE, items::RAW_FISH]),
    t("jaguar", "un jaguar", 26.0, 7.0, 1.35, (0.45, 1.05), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("vigogne", "une vigogne", 12.0, 0.0, 1.25, (0.38, 1.65), &[(FOURRURE, 0, 1), (GIBIER_CRU, 0, 1)], &[GERBE_BLE]),
    t("capybara", "un capybara", 14.0, 0.0, 0.95, (0.35, 0.8), &[(GIBIER_CRU, 1, 2)], &[items::APPLE, COURGE_FRUIT]),
    t("tapir", "un tapir", 22.0, 0.0, 1.0, (0.45, 1.15), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 1)], &[items::APPLE]),
    t("nandou", "un nandou", 12.0, 2.0, 1.55, (0.38, 1.6), &[(GIBIER_CRU, 1, 2), (items::FEATHER, 1, 3)], &[GRAINS_BLE, GRAINS_MAIS]),
    Bete { base: mk::KOMORI, ..t("ara", "un ara", 6.0, 0.0, 1.0, (0.2, 0.5), &[(items::FEATHER, 1, 2)], &[GRAINES_TOURNESOL]) },
    t("kangourou", "un kangourou", 18.0, 4.0, 1.4, (0.42, 1.6), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("emeu", "un émeu", 14.0, 3.0, 1.6, (0.4, 1.8), &[(GIBIER_CRU, 1, 2), (items::FEATHER, 1, 3)], &[GRAINS_BLE, GRAINS_MAIS]),
    t("koala", "un koala", 10.0, 0.0, 0.5, (0.28, 0.65), &[], &[]),
    t("kiwi", "un kiwi", 6.0, 0.0, 1.0, (0.18, 0.45), &[(items::FEATHER, 0, 1)], &[items::SPIDER_EYE]),
    t("manchot", "un manchot", 12.0, 0.0, 0.55, (0.25, 1.0), &[(items::FEATHER, 0, 1)], &[items::RAW_FISH]),
    Bete { base: mk::IRUKA, ..t("phoque", "un phoque", 18.0, 0.0, 1.0, (0.45, 0.65), &[(FOURRURE, 0, 1)], &[items::RAW_FISH, items::RAW_SAKE]) },
    Bete { base: mk::IRUKA, ..t("crocodile", "un crocodile", 34.0, 8.0, 1.0, (0.65, 0.6), &[(items::LEATHER, 1, 3)], &[items::RAW_BIRD]) },
];

/// Le caractere de celles-ci (voir `usa::faune::de`) : qui fuit, qui charge, qui chasse qui.
pub fn de(e: Espece) -> Caractere {
    let fuit = |fuite| Caractere { fuite, ..CALME };
    match e {
        LION => Caractere { approche: 8.0, riposte: true, charge: 2.0, recul: 8.0, chasse: &[GNOU, ZEBRE, GAZELLE], ..CALME },
        ELEPHANT => Caractere { approche: 4.0, riposte: true, charge: 1.8, recul: 16.0, une_fois: true, ..CALME },
        GIRAFE => Caractere { riposte: true, une_fois: true, recul: 12.0, ..fuit(7.0) },
        ZEBRE => fuit(11.0),
        GNOU => Caractere { riposte: true, une_fois: true, recul: 9.0, ..fuit(8.0) },
        GAZELLE => fuit(14.0),
        HIPPOPOTAME => Caractere { approche: 6.0, riposte: true, recul: 14.0, charge: 1.7, allure: (2.2, 1.9), rive: 0.35, niveau: Niveau::Surface, ..CALME },
        AUTRUCHE => Caractere { riposte: true, une_fois: true, recul: 9.0, ..fuit(10.0) },
        RHINOCEROS => Caractere { approche: 7.0, riposte: true, charge: 2.3, recul: 16.0, une_fois: true, ..CALME },
        GORILLE => Caractere { approche: 3.0, riposte: true, charge: 1.8, recul: 12.0, une_fois: true, ..CALME },
        TIGRE => Caractere { approche: 9.0, riposte: true, charge: 2.1, recul: 8.0, chasse: &[CERF_ELAPHE, GAZELLE, TAPIR], ..CALME },
        YACK => Caractere { riposte: true, une_fois: true, recul: 11.0, charge: 1.6, ..CALME },
        BOUQUETIN => Caractere { riposte: true, une_fois: true, recul: 10.0, ..fuit(8.0) },
        CERF_ELAPHE => fuit(12.0),
        RENNE => fuit(8.0),
        OURS_BLANC => Caractere { approche: 11.0, riposte: true, charge: 2.0, recul: 10.0, chasse: &[PHOQUE], ..CALME },
        JAGUAR => Caractere { approche: 12.0, nuit: true, riposte: true, charge: 2.1, chasse: &[CAPYBARA, TAPIR], ..fuit(8.0) },
        VIGOGNE => fuit(11.0),
        CAPYBARA => fuit(3.0),
        TAPIR => fuit(8.0),
        NANDOU | EMEU => fuit(9.0),
        KANGOUROU => Caractere { riposte: true, une_fois: true, recul: 11.0, ..fuit(9.0) },
        KIWI => fuit(5.0),
        PHOQUE => Caractere { allure: (4.0, 0.6), rive: 0.45, niveau: Niveau::Entre, loin: 14, ..CALME },
        CROCODILE => Caractere { approche: 8.0, riposte: true, recul: 5.0, charge: 1.9, allure: (2.6, 1.7), rive: 0.35, niveau: Niveau::Surface, ..CALME },
        _ => CALME,
    }
}

/// Celles qui nagent.
pub fn nageuse(e: Espece) -> bool {
    matches!(e, HIPPOPOTAME | PHOQUE | CROCODILE)
}

/// Une naissance : l'espece, son poids, le plus petit et le plus grand groupe.
pub type Naissance = (Espece, u32, u32, u32);

/// Les grandes regions ou vit une espece ; rien : partout ou le jeu la met.
fn chez(e: Espece) -> &'static [Region] {
    use Region::*;
    match e {
        LION | GIRAFE | ZEBRE | GNOU | HIPPOPOTAME | AUTRUCHE | GORILLE => &[Afrique],
        ELEPHANT | RHINOCEROS | GAZELLE => &[Afrique, AsieSud, AsieNord],
        TIGRE => &[AsieSud, AsieNord],
        YACK | CHAMEAU | mk::PANDA => &[AsieNord, AsieSud],
        BOUQUETIN => &[Europe, AsieNord, AsieSud],
        CERF_ELAPHE => &[Europe, AsieNord],
        RENNE => &[Europe, AsieNord, AmeriqueNord, Islande],
        OURS_BLANC => &[Europe, AsieNord, AmeriqueNord],
        JAGUAR | CAPYBARA | NANDOU | ARA | VIGOGNE => &[AmeriqueSud],
        TAPIR => &[AmeriqueSud, AsieSud],
        KANGOUROU | EMEU | KOALA | KIWI => &[Oceanie],
        MANCHOT => &[Austral],
        PHOQUE => &[Europe, AsieNord, AmeriqueNord, Islande, Austral, Japon],
        CROCODILE => &[Afrique, AsieSud, AmeriqueSud, Oceanie],
        // Le Japon chez lui ; ses renards, ses loups, ses sangliers et ses lievres vivent aussi en Eurasie.
        mk::COW | mk::SHEEP | mk::KAMOSHIKA | mk::OSANSHOUO => &[Japon],
        mk::CHICKEN | mk::MEJIRO => &[Japon, AsieSud],
        mk::PIG => &[Japon, Europe, AsieNord, AsieSud, Afrique],
        mk::KITSUNE | mk::OKAMI | mk::USAGI => &[Japon, Europe, AsieNord, AsieSud, AmeriqueNord, Afrique, Islande],
        mk::HIGUMA => &[Japon, Europe, AsieNord],
        mk::SENZANKO => &[Afrique, AsieSud],
        mk::RAKUDA => &[Afrique, AsieSud, AsieNord, Oceanie],
        VACHE_BRUNE | VACHE_TACHETEE | VACHE_D_HERENS | CHEVRE_COL_NOIR | NEZ_NOIR => &[Europe],
        // L'elan et le castor vivent des deux cotes du nord ; le tatou et le puma descendent jusqu'en Patagonie.
        us::ORIGNAL | us::CASTOR => &[AmeriqueNord, Europe, AsieNord],
        us::TATOU | us::PUMA | us::CONDOR | us::COLIBRI | us::LAMANTIN => &[AmeriqueNord, AmeriqueSud],
        us::SILURE | us::SAUMON_DES_LACS | us::BALEINE | us::LUCIOLE => &[],
        us::OTARIE => &[AmeriqueNord, AmeriqueSud, Oceanie, Austral, Afrique],
        e if (PAYS..PAYS + 0x600).contains(&e) => &[AmeriqueNord],
        _ => &[],
    }
}

pub fn y_vit(e: Espece, r: Region) -> bool {
    let c = chez(e);
    c.is_empty() || c.contains(&r)
}

/// Les Alpes : la ou montent les troupeaux de la Suisse.
pub fn alpes(lat: f64, lon: f64) -> bool {
    (44.0..48.2).contains(&lat) && (5.5..15.0).contains(&lon)
}

/// Le pays du jeu ou l'on est, a cet endroit de la Terre : ses betes y vivent, son carnet s'y ouvre.
pub fn pays(lat: f64, lon: f64) -> Option<crate::terre::Terre> {
    match region(lat, lon) {
        Region::Japon => Some(crate::terre::JAPON),
        Region::AmeriqueNord => Some(crate::terre::USA),
        _ if alpes(lat, lon) => Some(crate::terre::SUISSE),
        _ => None,
    }
}

/// Ce qui marche sur la terre, dans ce milieu, a cet endroit et a cette hauteur au-dessus de la mer.
pub fn betes_de(milieu: Milieu, lat: f64, lon: f64, haut: i32) -> Vec<Naissance> {
    use mk::*;
    let r = region(lat, lon);
    let mut v: Vec<Naissance> = match milieu {
        m::AMAZONIE => vec![(CAPYBARA, 10, 3, 6), (TAPIR, 8, 1, 2), (JAGUAR, 3, 1, 1), (us::TATOU, 5, 1, 1)],
        m::MATA => vec![(CAPYBARA, 8, 3, 6), (TAPIR, 7, 1, 2), (JAGUAR, 3, 1, 1), (us::TATOU, 7, 1, 2)],
        m::CERRADO => vec![(NANDOU, 9, 2, 5), (CAPYBARA, 7, 3, 6), (us::TATOU, 8, 1, 2), (TAPIR, 4, 1, 2), (JAGUAR, 2, 1, 1)],
        m::PAMPA => vec![(NANDOU, 12, 3, 6), (CAPYBARA, 6, 3, 5), (us::TATOU, 8, 1, 2), (UMA, 4, 3, 6)],
        m::VALDIVIE => vec![(us::PUMA, 3, 1, 1), (us::TATOU, 4, 1, 1)],
        m::PATAGONIE => vec![(VIGOGNE, 12, 4, 8), (NANDOU, 9, 2, 5), (us::TATOU, 6, 1, 2), (us::PUMA, 3, 1, 1)],
        m::PUNA | m::ATACAMA => vec![(VIGOGNE, 14, 3, 7), (us::PUMA, 2, 1, 1)],
        m::CONGO => vec![(GORILLE, 8, 2, 5), (ELEPHANT, 5, 2, 4), (SENZANKO, 5, 1, 1), (PIG, 6, 2, 4)],
        m::SAVANE | m::HAUTS_PLATEAUX => vec![(GNOU, 14, 4, 8), (ZEBRE, 12, 4, 7), (GAZELLE, 14, 4, 8), (GIRAFE, 6, 2, 4), (ELEPHANT, 5, 2, 5), (AUTRUCHE, 5, 1, 3), (LION, 4, 2, 4), (RHINOCEROS, 2, 1, 2), (KANGOUROU, 10, 3, 6)],
        m::KALAHARI => vec![(GAZELLE, 14, 4, 8), (ZEBRE, 5, 3, 5), (AUTRUCHE, 7, 1, 4), (LION, 3, 1, 3), (RHINOCEROS, 2, 1, 1), (ELEPHANT, 2, 2, 4), (SENZANKO, 3, 1, 1)],
        m::SAHEL => vec![(GAZELLE, 12, 3, 6), (RAKUDA, 6, 1, 3), (AUTRUCHE, 5, 1, 3), (GIRAFE, 3, 1, 3), (LION, 1, 1, 2)],
        m::SAHARA => vec![(RAKUDA, 8, 1, 4), (GAZELLE, 6, 2, 4), (USAGI, 3, 1, 2), (KITSUNE, 2, 1, 1)],
        m::JUNGLE_ASIE => vec![(TIGRE, 3, 1, 1), (ELEPHANT, 5, 2, 4), (TAPIR, 6, 1, 2), (PIG, 8, 2, 4), (SENZANKO, 5, 1, 1), (MEJIRO, 8, 1, 2), (EMEU, 4, 1, 1), (KANGOUROU, 5, 1, 3)],
        m::MOUSSON => vec![(ELEPHANT, 6, 2, 5), (TIGRE, 3, 1, 1), (GAZELLE, 10, 3, 6), (PIG, 8, 2, 4), (SENZANKO, 4, 1, 1), (KANGOUROU, 12, 3, 6), (EMEU, 5, 1, 2), (LION, 2, 1, 3), (us::TATOU, 6, 1, 1)],
        m::DECCAN => vec![(GAZELLE, 14, 3, 7), (TIGRE, 3, 1, 1), (ELEPHANT, 4, 2, 4), (PIG, 7, 2, 4), (RHINOCEROS, 1, 1, 1)],
        m::SAVANE_AUSTRALE | m::BUSH => vec![(KANGOUROU, 14, 3, 7), (EMEU, 8, 1, 3), (GAZELLE, 10, 3, 6), (AUTRUCHE, 5, 1, 2)],
        m::OUTBACK => vec![(KANGOUROU, 14, 3, 7), (EMEU, 7, 1, 3), (RAKUDA, 2, 2, 4)],
        m::EUCALYPTUS => vec![(KOALA, 12, 1, 2), (KANGOUROU, 10, 2, 5), (EMEU, 3, 1, 2)],
        m::NOUVELLE_ZELANDE => vec![(KIWI, 14, 1, 2)],
        m::SONORA => vec![(us::CROTALE, 10, 1, 1), (us::TORTUE_DU_DESERT, 8, 1, 2), (us::GEOCOUCOU, 9, 1, 2), (us::COYOTE, 8, 1, 2), (us::TATOU, 5, 1, 2), (us::MOUFLON, 3, 2, 3)],
        m::GRAND_BASSIN => vec![(us::ANTILOPE, 10, 3, 6), (us::MOUFLON, 6, 3, 5), (us::COYOTE, 7, 1, 2), (UMA, 6, 3, 6), (us::CROTALE, 4, 1, 1)],
        m::PLATEAU_ROUGE => vec![(us::MOUFLON, 12, 3, 5), (us::COYOTE, 8, 1, 2), (us::CROTALE, 7, 1, 1), (us::GEOCOUCOU, 5, 1, 1), (us::PUMA, 3, 1, 1), (UMA, 4, 3, 6)],
        m::GRANDES_PLAINES => vec![(us::BISON, 14, 6, 10), (us::ANTILOPE, 14, 4, 8), (us::CHIEN_DE_PRAIRIE, 12, 4, 7), (us::COYOTE, 6, 1, 2), (UMA, 5, 3, 6)],
        m::CALIFORNIE => vec![(us::CERF_DE_VIRGINIE, 10, 2, 5), (us::COYOTE, 8, 1, 2), (us::PUMA, 3, 1, 1), (us::CROTALE, 4, 1, 1), (us::RATON, 5, 1, 2), (us::MOUFETTE, 5, 1, 2)],
        m::AMERIQUE_EST => vec![(us::CERF_DE_VIRGINIE, 14, 2, 5), (us::RATON, 7, 1, 2), (us::OPOSSUM, 5, 1, 1), (us::MOUFETTE, 5, 1, 2), (us::DINDON_SAUVAGE, 8, 3, 6), (us::OURS_NOIR, 6, 1, 2)],
        m::SUD_ETATS_UNIS => vec![(us::CERF_DE_VIRGINIE, 12, 2, 4), (us::RATON, 9, 1, 3), (us::OPOSSUM, 8, 1, 1), (us::TATOU, 6, 1, 1), (us::DINDON_SAUVAGE, 6, 3, 5), (us::OURS_NOIR, 3, 1, 1)],
        m::COTE_PACIFIQUE => vec![(us::WAPITI, 10, 3, 6), (us::OURS_NOIR, 8, 1, 2), (us::CERF_DE_VIRGINIE, 8, 2, 4), (us::PUMA, 3, 1, 1), (us::RATON, 5, 1, 2)],
        m::ROCHEUSES => vec![(us::WAPITI, 12, 4, 8), (us::GRIZZLY, 4, 1, 2), (us::ORIGNAL, 5, 1, 2), (us::OURS_NOIR, 5, 1, 1), (us::PUMA, 3, 1, 1), (us::COYOTE, 4, 1, 2)],
        m::ALPINE_ROCHEUSES => vec![(us::MOUFLON, 14, 3, 6), (us::WAPITI, 8, 3, 6), (us::GRIZZLY, 3, 1, 2)],
        m::TAIGA_CANADA => vec![(us::ORIGNAL, 10, 1, 2), (us::OURS_NOIR, 7, 1, 2), (RENNE, 8, 3, 7), (OKAMI, 5, 2, 5), (USAGI, 6, 1, 3)],
        m::MEDITERRANEE => vec![(PIG, 8, 2, 4), (KITSUNE, 5, 1, 2), (USAGI, 9, 2, 3), (CERF_ELAPHE, 6, 2, 4), (GAZELLE, 4, 2, 4)],
        m::EUROPE_OUEST => vec![(CERF_ELAPHE, 12, 2, 5), (PIG, 9, 2, 4), (KITSUNE, 7, 1, 2), (USAGI, 9, 2, 3)],
        m::EUROPE_EST => vec![(CERF_ELAPHE, 12, 2, 5), (PIG, 9, 2, 4), (KITSUNE, 6, 1, 2), (USAGI, 7, 2, 3), (OKAMI, 4, 2, 5), (us::ORIGNAL, 3, 1, 1)],
        m::ALPES_MONTAGNE => vec![(CERF_ELAPHE, 10, 2, 4), (PIG, 6, 2, 3), (KITSUNE, 6, 1, 2), (USAGI, 6, 1, 3), (OKAMI, 3, 2, 4), (HIGUMA, 1, 1, 1)],
        m::ALPES_SUBALPINES => vec![(CERF_ELAPHE, 8, 2, 4), (BOUQUETIN, 6, 2, 5), (USAGI, 6, 1, 3), (KITSUNE, 4, 1, 2), (OKAMI, 3, 2, 4)],
        m::ALPAGE => vec![(BOUQUETIN, 12, 3, 7), (USAGI, 4, 1, 2)],
        m::JAPON_SUD => vec![(COW, 12, 2, 5), (SHEEP, 12, 2, 4), (PIG, 9, 2, 4), (KITSUNE, 7, 1, 3), (USAGI, 6, 1, 3), (CHICKEN, 6, 2, 4), (KAMOSHIKA, 4, 1, 3), (MEJIRO, 6, 1, 2)],
        m::JAPON_NORD => vec![(COW, 12, 2, 5), (CHICKEN, 8, 2, 4), (KITSUNE, 8, 1, 3), (HIGUMA, 4, 1, 2), (SHEEP, 6, 1, 3), (USAGI, 6, 1, 3), (KAMOSHIKA, 4, 1, 3), (OKAMI, 3, 2, 4)],
        m::CHINE => {
            // Le panda : le Sichuan et ses montagnes.
            let mut v = vec![(PIG, 9, 2, 4), (CERF_ELAPHE, 8, 2, 4), (SENZANKO, 5, 1, 1), (USAGI, 6, 1, 3), (CHICKEN, 5, 2, 4), (TIGRE, 1, 1, 1)];
            if (27.5..34.5).contains(&lat) && (101.0..109.0).contains(&lon) {
                v.push((PANDA, 14, 1, 2));
            }
            v
        }
        m::MANDCHOURIE => vec![(CERF_ELAPHE, 12, 2, 4), (PIG, 9, 2, 4), (TIGRE, 3, 1, 1), (HIGUMA, 4, 1, 2), (OKAMI, 4, 2, 4), (KITSUNE, 5, 1, 2)],
        m::STEPPE => vec![(GAZELLE, 12, 5, 9), (UMA, 7, 3, 6), (OKAMI, 3, 2, 4), (KITSUNE, 4, 1, 2), (USAGI, 7, 1, 3)],
        m::GOBI => vec![(CHAMEAU, 9, 2, 5), (GAZELLE, 9, 3, 7), (USAGI, 4, 1, 2), (UMA, 2, 2, 4)],
        m::TIBET => vec![(YACK, 14, 3, 7), (GAZELLE, 8, 3, 6), (BOUQUETIN, 6, 2, 5), (OKAMI, 3, 1, 3), (KITSUNE, 3, 1, 1)],
        m::TAIGA_SIBERIE => vec![(RENNE, 10, 3, 7), (us::ORIGNAL, 6, 1, 2), (HIGUMA, 5, 1, 2), (OKAMI, 5, 2, 5), (KITSUNE, 5, 1, 2), (USAGI, 6, 1, 3)],
        m::TAIGA_EUROPE => vec![(us::ORIGNAL, 9, 1, 2), (RENNE, 8, 3, 7), (HIGUMA, 4, 1, 2), (OKAMI, 4, 2, 5), (KITSUNE, 5, 1, 2), (USAGI, 6, 1, 3)],
        m::TOUNDRA => vec![(RENNE, 14, 5, 9), (OKAMI, 4, 2, 5), (USAGI, 7, 1, 3), (KITSUNE, 4, 1, 1)],
        m::ISLANDE => vec![(RENNE, 8, 2, 5), (KITSUNE, 6, 1, 2), (UMA, 7, 2, 5)],
        m::ILES_AUSTRALES => vec![(MANCHOT, 14, 6, 10)],
        // Au milieu des glaces, personne : les manchots et l'ours blanc ne quittent pas la mer.
        m::GLACES if haut < 120 && lat < 0.0 => vec![(MANCHOT, 14, 6, 10)],
        _ => vec![],
    };
    if matches!(milieu, m::GLACES | m::TOUNDRA) && lat > 66.0 && haut < 120 {
        v.push((OURS_BLANC, 5, 1, 2));
    }
    if alpes(lat, lon) {
        match milieu {
            m::EUROPE_OUEST | m::EUROPE_EST => v.extend([(VACHE_BRUNE, 8, 2, 4), (VACHE_TACHETEE, 8, 2, 4)]),
            m::ALPES_MONTAGNE => v.extend([(VACHE_TACHETEE, 6, 2, 4), (VACHE_D_HERENS, 6, 2, 4), (CHEVRE_COL_NOIR, 5, 2, 4)]),
            m::ALPES_SUBALPINES | m::ALPAGE => v.extend([(VACHE_D_HERENS, 8, 2, 5), (NEZ_NOIR, 8, 2, 5), (CHEVRE_COL_NOIR, 7, 2, 4), (VACHE_BRUNE, 5, 2, 4)]),
            _ => {}
        }
    }
    v.retain(|n| y_vit(n.0, r));
    v
}

/// Ce qui vit dans l'eau : les nageuses, puis les poissons. `mer` : l'eau est celle d'un ocean.
pub fn eaux_de(milieu: Milieu, lat: f64, lon: f64, mer: bool) -> (Vec<Naissance>, Vec<Naissance>) {
    use mk::*;
    let r = region(lat, lon);
    let doux = super::contrees::CONTREES[(milieu as usize).min(m::MILIEUX - 1)].temperature;
    let (mut n, mut p) = if mer {
        match milieu {
            m::MER_POLAIRE | m::GLACES => (vec![(PHOQUE, 12, 2, 5), (us::BALEINE, 2, 1, 2)], vec![(SABA, 8, 3, 6), (SAKE, 8, 1, 5)]),
            m::MER_CHAUDE => (vec![(IRUKA, 6, 1, 3), (IKA, 6, 1, 4), (us::LAMANTIN, 2, 1, 2)], vec![(SABA, 10, 3, 6), (FUGU, 5, 1, 3), (NETTAIGYO, 25, 8, 8)]),
            m::MER_FROIDE | m::ISLANDE | m::TOUNDRA | m::ILES_AUSTRALES => (vec![(PHOQUE, 8, 1, 4), (us::BALEINE, 2, 1, 2), (us::OTARIE, 6, 2, 5), (us::HOMARD, 4, 1, 3), (IKA, 5, 1, 4)], vec![(SABA, 12, 3, 6), (SAKE, 10, 1, 5)]),
            _ => (vec![(IRUKA, 5, 1, 3), (IKA, 7, 1, 4), (us::BALEINE, 1, 1, 1), (us::OTARIE, 4, 2, 4), (us::LOUTRE, 4, 1, 3), (us::CRABE_BLEU, 5, 1, 3)], vec![(SABA, 14, 3, 6), (SAKE, 4, 1, 3)]),
        }
    } else if doux >= 0.9 {
        (vec![(HIPPOPOTAME, 12, 2, 5), (CROCODILE, 8, 1, 2), (us::LAMANTIN, 2, 1, 1), (us::TORTUE_HAPPEUSE, 4, 1, 1)], vec![(us::SILURE, 12, 1, 3), (us::PERCHE_NOIRE, 8, 2, 4)])
    } else if doux >= 0.7 {
        (vec![(us::ALLIGATOR, 10, 1, 2), (us::TORTUE_HAPPEUSE, 6, 1, 1), (OSANSHOUO, 3, 1, 1)], vec![(us::SILURE, 12, 1, 3), (us::PERCHE_NOIRE, 10, 2, 4)])
    } else if doux >= 0.15 {
        (vec![(us::CASTOR, 10, 2, 4), (OSANSHOUO, 3, 1, 1)], vec![(SAKE, 10, 1, 5), (us::SAUMON_DES_LACS, 6, 2, 4), (us::PERCHE_NOIRE, 6, 2, 3)])
    } else {
        (vec![], vec![(SAKE, 10, 1, 4)])
    };
    // La loutre de mer et l'otarie : la cote du Pacifique ; le homard et le crabe bleu : celle de l'Atlantique.
    let ouest = lon < -100.0;
    n.retain(|x| y_vit(x.0, r) && (r != Region::AmeriqueNord || !matches!(x.0, us::LOUTRE | us::OTARIE) || ouest) && (!matches!(x.0, us::HOMARD | us::CRABE_BLEU) || !ouest));
    p.retain(|x| y_vit(x.0, r));
    (n, p)
}

/// Ce qui vole, le jour ou la nuit : l'espece, la part des essais, son groupe, sa hauteur.
pub fn volantes_de(milieu: Milieu, lat: f64, lon: f64, jour: bool) -> Vec<(Espece, f64, i32, f64)> {
    let r = region(lat, lon);
    let c = &super::contrees::CONTREES[(milieu as usize).min(m::MILIEUX - 1)];
    let mut v = Vec::new();
    if jour {
        match milieu {
            m::AMAZONIE | m::MATA => v.extend([(ARA, 0.12, 3, 11.0), (us::COLIBRI, 0.05, 1, 2.0)]),
            m::PUNA | m::PATAGONIE | m::ATACAMA | m::PLATEAU_ROUGE => v.push((us::CONDOR, 0.03, 1, 34.0)),
            m::MER_FROIDE | m::COTE_PACIFIQUE | m::ROCHEUSES | m::TAIGA_CANADA => v.push((us::PYGARGUE, 0.03, 1, 18.0)),
            m::GRANDES_PLAINES | m::AMERIQUE_EST | m::SUD_ETATS_UNIS | m::CALIFORNIE => v.extend([(us::MONARQUE, 0.05, 4, 2.0), (us::COLIBRI, 0.03, 1, 2.0)]),
            _ => {}
        }
    } else if !c.mer && (0.4..1.2).contains(&c.temperature) && c.humidite >= 0.6 {
        v.push((us::LUCIOLE, 0.12, 6, 1.4));
    }
    v.retain(|x| y_vit(x.0, r));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIEUX: &[(&str, Milieu, f64, f64)] = &[
        ("le Serengeti", m::SAVANE, -2.3, 34.8), ("le Congo", m::CONGO, 0.5, 22.0), ("le Sahara", m::SAHARA, 24.0, 5.0),
        ("l'Amazonie", m::AMAZONIE, -4.0, -62.0), ("l'Outback", m::OUTBACK, -25.0, 133.0), ("le Tibet", m::TIBET, 32.0, 90.0),
        ("la foret de Kyoto", m::JAPON_SUD, 35.1, 135.8), ("Hokkaido", m::JAPON_NORD, 43.5, 143.0), ("les Plaines", m::GRANDES_PLAINES, 41.0, -100.0),
        ("Zermatt", m::ALPAGE, 46.0, 7.75), ("le Spitzberg", m::TOUNDRA, 78.5, 16.0), ("la Nouvelle-Zelande", m::NOUVELLE_ZELANDE, -42.0, 172.0),
    ];

    /// J1 : les betes japonaises au Japon, les americaines dans la prairie, les suisses dans les Alpes, et chaque grande
    /// region a les siennes.
    #[test]
    fn chaque_region_a_ses_betes() {
        let la = |mil, lat, lon| betes_de(mil, lat, lon, 20).into_iter().map(|n| n.0).collect::<Vec<_>>();
        for (nom, mil, lat, lon) in LIEUX {
            assert!(!la(*mil, *lat, *lon).is_empty(), "{nom} est vide");
        }
        let kyoto = la(m::JAPON_SUD, 35.1, 135.8);
        assert!([mk::COW, mk::SHEEP, mk::PIG, mk::KITSUNE].iter().all(|e| kyoto.contains(e)) && kyoto.iter().all(|e| *e < PAYS));
        let prairie = la(m::GRANDES_PLAINES, 41.0, -100.0);
        assert!([us::BISON, us::ANTILOPE, us::CHIEN_DE_PRAIRIE].iter().all(|e| prairie.contains(e)));
        assert!(la(m::ALPAGE, 46.0, 7.75).contains(&VACHE_D_HERENS) && !la(m::ALPAGE, 43.0, 43.0).contains(&VACHE_D_HERENS), "le Caucase n'a pas de vaches d'Herens");
        assert!(la(m::SAVANE, -2.3, 34.8).contains(&LION) && !la(m::SAVANE, -2.3, 34.8).contains(&KANGOUROU));
        assert!(la(m::MOUSSON, -13.0, 131.0).contains(&KANGOUROU) && !la(m::MOUSSON, -13.0, 131.0).contains(&TIGRE));
        assert!(la(m::GLACES, 80.0, 30.0) == [OURS_BLANC] && la(m::GLACES, -70.0, 0.0) == [MANCHOT]);
        assert!(betes_de(m::GLACES, -75.0, 123.0, 3200).is_empty(), "au Dome C, personne");
        assert!(la(m::CHINE, 31.0, 103.0).contains(&mk::PANDA) && !la(m::CHINE, 24.0, 114.0).contains(&mk::PANDA));
    }

    /// Toutes les especes nouvelles naissent quelque part, et leur caractere va avec leur corps.
    #[test]
    fn chaque_bete_du_monde_nait_quelque_part() {
        let mut vues = std::collections::HashSet::new();
        for mil in 0..m::MILIEUX as u8 {
            for lat in (-85..=85).step_by(5) {
                for lon in (-180..180).step_by(10) {
                    let (lat, lon) = (lat as f64, lon as f64);
                    vues.extend(betes_de(mil, lat, lon, 20).into_iter().map(|n| n.0));
                    for mer in [true, false] {
                        let (n, p) = eaux_de(mil, lat, lon, mer);
                        vues.extend(n.into_iter().chain(p).map(|n| n.0));
                    }
                    vues.extend(volantes_de(mil, lat, lon, true).into_iter().map(|n| n.0));
                }
            }
        }
        for (k, b) in BETES.iter().enumerate() {
            let e = DEBUT + k as u32;
            assert!(vues.contains(&e), "{} ne nait nulle part", b.mot);
            assert!(crate::usa::faune::sauvage(e) && crate::betes::fiche(e).is_some_and(|x| x.mot == b.mot));
            assert_eq!(nageuse(e), b.base == mk::IRUKA, "{}", b.mot);
            assert_eq!(de(e).allure.0 > 0.0, nageuse(e), "{}", b.mot);
            assert!(de(e).approche == 0.0 && !de(e).riposte || b.degats > 0.0, "{} mord sans dents", b.mot);
        }
        for e in [us::BISON, us::ALLIGATOR, us::BALEINE, us::LOUTRE, mk::OSANSHOUO] {
            assert!(vues.contains(&e), "{} manque", mk::label(e));
        }
    }
}
