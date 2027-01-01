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
    // Celles de la vie sauvage du monde entier (docs/plan-terre/08-richesses-et-vie.md).
    GUEPARD LEOPARD HYENE LYCAON BUFFLE PHACOCHERE SURICATE BABOUIN SPRINGBOK ORYX FENNEC ADDAX GELADA OKAPI
    CHIMPANZE MANDRILL MAKI SIFAKA FOSSA CAMELEON BEC_EN_SABOT FLAMANT VAUTOUR SERPENTAIRE MANCHOT_DU_CAP MAMBA
    ELEPHANT_D_ASIE RHINOCEROS_INDIEN ORANG_OUTAN MACAQUE ENTELLE GIBBON PAON NILGAUT AXIS OURS_LIPPU COBRA
    DRAGON_DE_KOMODO GAVIAL PANTHERE_DES_NEIGES PANDA_ROUX SAIGA CHEVAL_DE_PRZEWALSKI ONAGRE RHINOPITHEQUE
    PHOQUE_DU_BAIKAL CALAO ORYX_D_ARABIE BISON_D_EUROPE RENARD_POLAIRE HARFANG MACAREUX HERISSON BOEUF_MUSQUE
    MORSE GLOUTON MONSTRE_DE_GILA TAMANOIR PARESSEUX TOUCAN SINGE_HURLEUR ANACONDA DENDROBATE LOUP_A_CRINIERE
    GUANACO OURS_A_LUNETTES CONDOR_DES_ANDES MANCHOT_DE_MAGELLAN TORTUE_GEANTE IGUANE_MARIN MORPHO PIRANHA BOTO
    MARA WOMBAT DIABLE_DE_TASMANIE ORNITHORYNQUE ECHIDNE CASOAR KOOKABURRA CACATOES MOLOCH PARADISIER KEA
    TUATARA MANCHOT_ADELIE ORQUE BALEINE_BLEUE CACHALOT REQUIN_BLANC REQUIN_BALEINE RAIE_MANTA NARVAL
    ELEPHANT_DE_MER ALBATROS DUGONG PIEUVRE IGUANE_VERT GOELAND CORBEAU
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
    t("guepard", "un guépard", 20.0, 5.0, 1.7, (0.4, 1.05), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("leopard", "un léopard", 24.0, 6.0, 1.35, (0.42, 1.0), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("hyene", "une hyène tachetée", 24.0, 6.0, 1.2, (0.45, 1.1), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("lycaon", "un lycaon", 16.0, 5.0, 1.4, (0.35, 0.95), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("buffle", "un buffle d'Afrique", 40.0, 9.0, 1.0, (0.75, 1.7), &[(GIBIER_CRU, 2, 4), (items::LEATHER, 1, 3)], &[GERBE_BLE]),
    t("phacochere", "un phacochère", 18.0, 5.0, 1.15, (0.4, 0.95), &[(GIBIER_CRU, 1, 2)], &[POMME_DE_TERRE, items::APPLE]),
    t("suricate", "un suricate", 4.0, 0.0, 1.1, (0.15, 0.5), &[], &[items::SPIDER_EYE]),
    t("babouin", "un babouin", 18.0, 5.0, 1.1, (0.35, 0.95), &[], &[items::APPLE]),
    t("springbok", "un springbok", 10.0, 0.0, 1.5, (0.34, 1.3), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("oryx", "un oryx gazelle", 20.0, 5.0, 1.25, (0.48, 1.7), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[GERBE_BLE]),
    t("fennec", "un fennec", 5.0, 0.0, 1.3, (0.2, 0.55), &[(FOURRURE, 0, 1)], &[items::SPIDER_EYE]),
    t("addax", "un addax", 20.0, 4.0, 1.1, (0.45, 1.5), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[GERBE_BLE]),
    t("gelada", "un gélada", 18.0, 4.0, 1.0, (0.35, 0.95), &[], &[GERBE_BLE]),
    t("okapi", "un okapi", 26.0, 4.0, 1.1, (0.5, 2.0), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[items::APPLE]),
    t("chimpanze", "un chimpanzé", 24.0, 6.0, 1.0, (0.4, 1.15), &[], &[items::APPLE]),
    t("mandrill", "un mandrill", 20.0, 5.0, 1.1, (0.36, 0.95), &[], &[items::APPLE]),
    t("maki_catta", "un maki catta", 6.0, 0.0, 1.2, (0.22, 0.75), &[], &[items::APPLE]),
    t("sifaka", "un sifaka", 8.0, 0.0, 1.2, (0.24, 0.9), &[], &[items::APPLE]),
    t("fossa", "un fossa", 12.0, 4.0, 1.3, (0.28, 0.65), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("cameleon", "un caméléon", 3.0, 0.0, 0.4, (0.14, 0.3), &[], &[items::SPIDER_EYE]),
    t("bec_en_sabot", "un bec-en-sabot", 12.0, 0.0, 0.8, (0.3, 1.35), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    t("flamant", "un flamant rose", 8.0, 0.0, 0.9, (0.25, 1.45), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    Bete { base: mk::KOMORI, ..t("vautour", "un vautour", 12.0, 0.0, 1.0, (0.45, 0.85), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]) },
    t("serpentaire", "un serpentaire", 10.0, 3.0, 1.3, (0.28, 1.35), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]),
    t("manchot_du_cap", "un manchot du Cap", 8.0, 0.0, 0.6, (0.2, 0.7), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    t("mamba_noir", "un mamba noir", 8.0, 6.0, 1.2, (0.25, 0.35), &[], &[]),
    t("elephant_d_asie", "un éléphant d'Asie", 70.0, 10.0, 0.9, (1.05, 2.9), &[], &[items::APPLE]),
    t("rhinoceros_indien", "un rhinocéros indien", 60.0, 11.0, 1.0, (0.95, 1.85), &[], &[GERBE_BLE]),
    t("orang_outan", "un orang-outan", 30.0, 5.0, 0.8, (0.45, 1.3), &[], &[items::APPLE]),
    t("macaque", "un macaque", 12.0, 3.0, 1.1, (0.3, 0.75), &[], &[items::APPLE]),
    t("entelle", "un entelle", 12.0, 0.0, 1.2, (0.3, 0.85), &[], &[items::APPLE]),
    t("gibbon", "un gibbon", 10.0, 0.0, 1.1, (0.25, 0.85), &[], &[items::APPLE]),
    t("paon", "un paon", 8.0, 0.0, 1.0, (0.28, 1.0), &[(items::FEATHER, 0, 2)], &[GRAINS_BLE, items::APPLE]),
    t("nilgaut", "un nilgaut", 28.0, 4.0, 1.2, (0.5, 1.9), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[GERBE_BLE]),
    t("cerf_axis", "un cerf axis", 14.0, 0.0, 1.3, (0.4, 1.45), &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], &[GERBE_BLE]),
    t("ours_lippu", "un ours lippu", 30.0, 7.0, 1.0, (0.6, 1.2), &[(FOURRURE, 0, 1)], &[items::SPIDER_EYE]),
    t("cobra", "un cobra", 8.0, 5.0, 0.8, (0.22, 0.6), &[], &[]),
    t("dragon_de_komodo", "un dragon de Komodo", 36.0, 8.0, 1.0, (0.5, 0.55), &[(items::LEATHER, 1, 2)], &[GIBIER_CRU]),
    Bete { base: mk::IRUKA, ..t("gavial", "un gavial", 30.0, 5.0, 1.0, (0.6, 0.5), &[(items::LEATHER, 1, 2)], &[items::RAW_FISH]) },
    t("panthere_des_neiges", "une panthère des neiges", 24.0, 6.0, 1.3, (0.42, 0.95), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("panda_roux", "un panda roux", 10.0, 0.0, 0.9, (0.25, 0.6), &[(FOURRURE, 0, 1)], &[items::APPLE]),
    t("saiga", "une saïga", 12.0, 0.0, 1.45, (0.36, 1.2), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("cheval_de_przewalski", "un cheval de Przewalski", 26.0, 3.0, 1.35, (0.5, 1.6), &[], &[GERBE_BLE]),
    t("onagre", "un onagre", 22.0, 3.0, 1.4, (0.46, 1.5), &[], &[GERBE_BLE]),
    t("rhinopitheque", "un rhinopithèque", 14.0, 0.0, 1.1, (0.32, 0.9), &[], &[items::APPLE]),
    Bete { base: mk::IRUKA, ..t("phoque_du_baikal", "un phoque du Baïkal", 14.0, 0.0, 1.0, (0.4, 0.6), &[(FOURRURE, 0, 1)], &[items::RAW_FISH]) },
    Bete { base: mk::KOMORI, ..t("calao", "un calao", 8.0, 0.0, 1.0, (0.35, 0.7), &[(items::FEATHER, 0, 2)], &[items::APPLE]) },
    t("oryx_d_arabie", "un oryx d'Arabie", 18.0, 5.0, 1.2, (0.44, 1.4), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("bison_d_europe", "un bison d'Europe", 42.0, 8.0, 1.0, (0.72, 1.9), &[(items::RAW_MEAT, 2, 4), (items::LEATHER, 1, 2)], &[GERBE_BLE]),
    t("renard_polaire", "un renard polaire", 8.0, 0.0, 1.25, (0.25, 0.6), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    Bete { base: mk::KOMORI, ..t("harfang", "un harfang des neiges", 8.0, 0.0, 1.0, (0.3, 0.6), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]) },
    t("macareux", "un macareux", 5.0, 0.0, 0.7, (0.17, 0.4), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    t("herisson", "un hérisson", 4.0, 0.0, 0.7, (0.16, 0.3), &[], &[items::SPIDER_EYE]),
    t("boeuf_musque", "un bœuf musqué", 36.0, 8.0, 0.95, (0.65, 1.5), &[(items::RAW_MEAT, 2, 4), (FOURRURE, 1, 2)], &[GERBE_BLE]),
    Bete { base: mk::IRUKA, ..t("morse", "un morse", 50.0, 8.0, 1.0, (0.85, 1.2), &[(items::LEATHER, 1, 2)], &[items::RAW_FISH]) },
    t("glouton", "un glouton", 16.0, 5.0, 1.05, (0.35, 0.6), &[(FOURRURE, 0, 1)], &[GIBIER_CRU]),
    t("monstre_de_gila", "un monstre de Gila", 6.0, 3.0, 0.5, (0.25, 0.25), &[], &[items::SPIDER_EYE]),
    t("tamanoir", "un tamanoir", 22.0, 6.0, 0.95, (0.42, 1.05), &[], &[items::SPIDER_EYE]),
    t("paresseux", "un paresseux", 10.0, 0.0, 0.2, (0.28, 0.6), &[], &[items::APPLE]),
    Bete { base: mk::KOMORI, ..t("toucan", "un toucan", 5.0, 0.0, 1.0, (0.2, 0.5), &[(items::FEATHER, 0, 2)], &[items::APPLE]) },
    t("singe_hurleur", "un singe hurleur", 10.0, 0.0, 1.0, (0.28, 0.75), &[], &[items::APPLE]),
    Bete { base: mk::IRUKA, ..t("anaconda", "un anaconda", 26.0, 6.0, 1.0, (0.6, 0.4), &[(items::LEATHER, 1, 2)], &[GIBIER_CRU]) },
    t("dendrobate", "une dendrobate", 2.0, 0.0, 0.6, (0.09, 0.14), &[], &[items::SPIDER_EYE]),
    t("loup_a_criniere", "un loup à crinière", 14.0, 0.0, 1.35, (0.35, 1.3), &[(FOURRURE, 0, 1)], &[items::APPLE]),
    t("guanaco", "un guanaco", 16.0, 0.0, 1.3, (0.42, 1.75), &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], &[GERBE_BLE]),
    t("ours_a_lunettes", "un ours à lunettes", 28.0, 6.0, 1.0, (0.58, 1.2), &[(FOURRURE, 0, 1)], &[items::APPLE]),
    Bete { base: mk::KOMORI, ..t("condor_des_andes", "un condor des Andes", 16.0, 0.0, 1.0, (0.5, 0.9), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]) },
    t("manchot_de_magellan", "un manchot de Magellan", 8.0, 0.0, 0.6, (0.2, 0.72), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    t("tortue_geante", "une tortue géante", 40.0, 0.0, 0.25, (0.65, 0.95), &[], &[GRAINS_BLE, items::APPLE]),
    t("iguane_marin", "un iguane marin", 8.0, 0.0, 0.7, (0.3, 0.35), &[], &[GRAINS_BLE, items::APPLE]),
    Bete { base: mk::KOMORI, ..t("morpho", "un morpho bleu", 1.0, 0.0, 1.0, (0.14, 0.25), &[], &[]) },
    Bete { base: mk::SABA, ..t("piranha", "un piranha", 4.0, 0.0, 1.2, (0.2, 0.25), &[(items::RAW_FISH, 1, 1)], &[]) },
    Bete { base: mk::IRUKA, ..t("boto", "un boto", 24.0, 0.0, 1.0, (0.5, 0.75), &[], &[items::RAW_FISH]) },
    t("mara", "un mara", 8.0, 0.0, 1.4, (0.25, 0.65), &[(GIBIER_CRU, 1, 1)], &[GRAINS_BLE, items::APPLE]),
    t("wombat", "un wombat", 18.0, 3.0, 0.8, (0.35, 0.6), &[], &[GRAINS_BLE, items::APPLE]),
    t("diable_de_tasmanie", "un diable de Tasmanie", 12.0, 5.0, 1.0, (0.3, 0.5), &[], &[GIBIER_CRU]),
    Bete { base: mk::IRUKA, ..t("ornithorynque", "un ornithorynque", 6.0, 0.0, 1.0, (0.2, 0.2), &[(FOURRURE, 0, 1)], &[items::SPIDER_EYE]) },
    t("echidne", "un échidné", 8.0, 0.0, 0.6, (0.24, 0.35), &[], &[items::SPIDER_EYE]),
    t("casoar", "un casoar", 24.0, 7.0, 1.4, (0.42, 1.75), &[(GIBIER_CRU, 1, 2), (items::FEATHER, 1, 3)], &[items::APPLE]),
    t("kookaburra", "un kookaburra", 5.0, 0.0, 1.0, (0.2, 0.45), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]),
    Bete { base: mk::KOMORI, ..t("cacatoes", "un cacatoès", 6.0, 0.0, 1.0, (0.22, 0.5), &[(items::FEATHER, 0, 2)], &[GRAINS_BLE, items::APPLE]) },
    t("moloch", "un moloch", 4.0, 0.0, 0.4, (0.14, 0.18), &[], &[items::SPIDER_EYE]),
    Bete { base: mk::KOMORI, ..t("paradisier", "un paradisier", 5.0, 0.0, 1.0, (0.2, 0.5), &[(items::FEATHER, 0, 2)], &[items::APPLE]) },
    Bete { base: mk::KOMORI, ..t("kea", "un kéa", 6.0, 0.0, 1.0, (0.22, 0.5), &[(items::FEATHER, 0, 2)], &[items::APPLE]) },
    t("tuatara", "un tuatara", 6.0, 0.0, 0.5, (0.2, 0.3), &[], &[items::SPIDER_EYE]),
    t("manchot_adelie", "un manchot Adélie", 8.0, 0.0, 0.6, (0.2, 0.7), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]),
    Bete { base: mk::IRUKA, ..t("orque", "une orque", 60.0, 10.0, 1.0, (1.0, 2.0), &[], &[items::RAW_FISH]) },
    Bete { base: mk::IRUKA, ..t("baleine_bleue", "une baleine bleue", 150.0, 0.0, 1.0, (1.6, 2.6), &[], &[]) },
    Bete { base: mk::IRUKA, ..t("cachalot", "un cachalot", 110.0, 12.0, 1.0, (1.4, 2.6), &[], &[items::RAW_FISH]) },
    Bete { base: mk::IRUKA, ..t("requin_blanc", "un grand requin blanc", 40.0, 9.0, 1.0, (0.7, 1.3), &[(items::RAW_FISH, 1, 1)], &[GIBIER_CRU]) },
    Bete { base: mk::IRUKA, ..t("requin_baleine", "un requin-baleine", 80.0, 0.0, 1.0, (1.1, 1.8), &[], &[]) },
    Bete { base: mk::IRUKA, ..t("raie_manta", "une raie manta", 30.0, 0.0, 1.0, (0.9, 0.5), &[], &[]) },
    Bete { base: mk::IRUKA, ..t("narval", "un narval", 30.0, 5.0, 1.0, (0.6, 1.0), &[], &[items::RAW_FISH]) },
    Bete { base: mk::IRUKA, ..t("elephant_de_mer", "un éléphant de mer", 50.0, 8.0, 1.0, (0.8, 1.2), &[(items::LEATHER, 1, 2)], &[items::RAW_FISH]) },
    Bete { base: mk::KOMORI, ..t("albatros", "un albatros hurleur", 10.0, 0.0, 1.0, (0.4, 0.6), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]) },
    Bete { base: mk::IRUKA, ..t("dugong", "un dugong", 28.0, 0.0, 1.0, (0.6, 1.0), &[], &[]) },
    Bete { base: mk::IRUKA, ..t("pieuvre", "une pieuvre", 8.0, 0.0, 1.0, (0.35, 0.5), &[(items::RAW_FISH, 1, 1)], &[]) },
    t("iguane_vert", "un iguane vert", 8.0, 0.0, 0.8, (0.25, 0.35), &[], &[items::APPLE]),
    Bete { base: mk::KOMORI, ..t("goeland", "un goéland", 5.0, 0.0, 1.0, (0.25, 0.5), &[(items::FEATHER, 0, 2)], &[items::RAW_FISH]) },
    Bete { base: mk::KOMORI, ..t("corbeau", "un corbeau", 5.0, 0.0, 1.0, (0.22, 0.5), &[(items::FEATHER, 0, 2)], &[GIBIER_CRU]) },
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
        GUEPARD => Caractere { chasse: &[GAZELLE, SPRINGBOK], charge: 2.6, riposte: true, une_fois: true, ..fuit(9.0) },
        LEOPARD => Caractere { approche: 11.0, nuit: true, riposte: true, charge: 2.1, chasse: &[GAZELLE, SPRINGBOK, AXIS, BABOUIN], ..fuit(9.0) },
        HYENE => Caractere { approche: 9.0, nuit: true, riposte: true, charge: 2.1, chasse: &[GNOU, ZEBRE, GAZELLE], ..fuit(6.0) },
        LYCAON => Caractere { riposte: true, une_fois: true, chasse: &[GAZELLE, GNOU, SPRINGBOK], ..fuit(7.0) },
        BUFFLE => Caractere { approche: 4.0, riposte: true, une_fois: true, charge: 1.9, recul: 15.0, ..CALME },
        PHACOCHERE => Caractere { riposte: true, une_fois: true, ..fuit(7.0) },
        SURICATE => fuit(6.0),
        BABOUIN => Caractere { approche: 2.5, riposte: true, une_fois: true, charge: 1.9, recul: 5.0, ..CALME },
        SPRINGBOK => fuit(14.0),
        ORYX => Caractere { riposte: true, une_fois: true, ..fuit(9.0) },
        FENNEC => fuit(8.0),
        ADDAX => Caractere { riposte: true, une_fois: true, ..fuit(9.0) },
        GELADA => Caractere { approche: 2.0, riposte: true, une_fois: true, charge: 1.9, recul: 4.0, ..CALME },
        OKAPI => Caractere { riposte: true, une_fois: true, ..fuit(10.0) },
        CHIMPANZE => Caractere { approche: 2.5, riposte: true, une_fois: true, charge: 1.9, recul: 8.0, ..CALME },
        MANDRILL => Caractere { approche: 2.5, riposte: true, une_fois: true, charge: 1.9, recul: 5.0, ..CALME },
        MAKI => fuit(4.0),
        SIFAKA => fuit(6.0),
        FOSSA => Caractere { riposte: true, une_fois: true, chasse: &[MAKI, SIFAKA], ..fuit(8.0) },
        FLAMANT => fuit(7.0),
        SERPENTAIRE => Caractere { chasse: &[COBRA, MAMBA], riposte: true, une_fois: true, ..fuit(8.0) },
        MAMBA => Caractere { approche: 2.5, riposte: true, une_fois: true, charge: 1.9, recul: 2.0, ..CALME },
        ELEPHANT_D_ASIE => Caractere { approche: 3.0, riposte: true, une_fois: true, charge: 1.9, recul: 15.0, ..CALME },
        RHINOCEROS_INDIEN => Caractere { approche: 6.0, riposte: true, une_fois: true, charge: 1.9, recul: 16.0, ..CALME },
        ORANG_OUTAN => Caractere { riposte: true, une_fois: true, ..CALME },
        MACAQUE => Caractere { riposte: true, une_fois: true, ..fuit(3.0) },
        ENTELLE => fuit(4.0),
        GIBBON => fuit(7.0),
        PAON => fuit(6.0),
        NILGAUT => Caractere { riposte: true, une_fois: true, ..fuit(9.0) },
        AXIS => fuit(11.0),
        OURS_LIPPU => Caractere { approche: 5.0, riposte: true, une_fois: true, charge: 1.9, recul: 9.0, ..CALME },
        COBRA => Caractere { approche: 2.5, riposte: true, une_fois: true, charge: 1.9, recul: 2.0, ..CALME },
        DRAGON_DE_KOMODO => Caractere { approche: 6.0, riposte: true, une_fois: true, charge: 1.9, recul: 6.0, ..CALME },
        GAVIAL => Caractere { allure: (2.6, 1.2), rive: 0.35, niveau: Niveau::Surface, riposte: true, une_fois: true, ..CALME },
        PANTHERE_DES_NEIGES => Caractere { riposte: true, une_fois: true, chasse: &[BOUQUETIN], ..fuit(12.0) },
        PANDA_ROUX => fuit(5.0),
        SAIGA => fuit(13.0),
        CHEVAL_DE_PRZEWALSKI => Caractere { riposte: true, une_fois: true, ..fuit(10.0) },
        ONAGRE => Caractere { riposte: true, une_fois: true, ..fuit(12.0) },
        RHINOPITHEQUE => fuit(6.0),
        PHOQUE_DU_BAIKAL => Caractere { allure: (4.0, 0.6), rive: 0.4, niveau: Niveau::Entre, ..CALME },
        ORYX_D_ARABIE => Caractere { riposte: true, une_fois: true, ..fuit(10.0) },
        BISON_D_EUROPE => Caractere { approche: 3.5, riposte: true, une_fois: true, charge: 1.9, recul: 14.0, ..CALME },
        RENARD_POLAIRE => fuit(5.0),
        MACAREUX => fuit(4.0),
        BOEUF_MUSQUE => Caractere { approche: 4.0, riposte: true, une_fois: true, charge: 1.9, recul: 13.0, ..CALME },
        MORSE => Caractere { allure: (3.0, 0.6), rive: 0.45, niveau: Niveau::Entre, approche: 3.0, riposte: true, une_fois: true, charge: 1.9, recul: 9.0, ..CALME },
        GLOUTON => Caractere { riposte: true, une_fois: true, ..fuit(6.0) },
        MONSTRE_DE_GILA => Caractere { riposte: true, une_fois: true, ..CALME },
        TAMANOIR => Caractere { riposte: true, une_fois: true, ..fuit(5.0) },
        SINGE_HURLEUR => fuit(4.0),
        ANACONDA => Caractere { allure: (2.0, 0.9), rive: 0.3, niveau: Niveau::Fond, approche: 3.0, riposte: true, une_fois: true, charge: 1.9, recul: 3.0, ..CALME },
        LOUP_A_CRINIERE => fuit(10.0),
        GUANACO => fuit(11.0),
        OURS_A_LUNETTES => Caractere { riposte: true, une_fois: true, ..fuit(9.0) },
        BOTO => Caractere { allure: (4.0, 0.0), rive: 0.0, niveau: Niveau::Entre, ..CALME },
        MARA => fuit(11.0),
        WOMBAT => Caractere { riposte: true, une_fois: true, ..fuit(3.0) },
        DIABLE_DE_TASMANIE => Caractere { riposte: true, une_fois: true, ..fuit(5.0) },
        ORNITHORYNQUE => Caractere { allure: (2.0, 0.7), rive: 0.2, niveau: Niveau::Fond, ..CALME },
        CASOAR => Caractere { approche: 4.0, riposte: true, une_fois: true, charge: 1.9, recul: 11.0, ..CALME },
        KOOKABURRA => fuit(5.0),
        TUATARA => fuit(2.0),
        ORQUE => Caractere { allure: (6.0, 0.0), rive: 0.0, niveau: Niveau::Entre, riposte: true, une_fois: true, chasse: &[PHOQUE], loin: 26, ..CALME },
        BALEINE_BLEUE => Caractere { allure: (3.0, 0.0), rive: 0.0, niveau: Niveau::Entre, loin: 34, ..CALME },
        CACHALOT => Caractere { allure: (3.0, 0.0), rive: 0.0, niveau: Niveau::Fond, riposte: true, une_fois: true, loin: 32, ..CALME },
        REQUIN_BLANC => Caractere { allure: (5.0, 0.0), rive: 0.0, niveau: Niveau::Entre, approche: 9.0, riposte: true, une_fois: true, charge: 1.9, recul: 7.0, chasse: &[PHOQUE], loin: 22, ..CALME },
        REQUIN_BALEINE => Caractere { allure: (2.0, 0.0), rive: 0.0, niveau: Niveau::Surface, loin: 26, ..CALME },
        RAIE_MANTA => Caractere { allure: (2.8, 0.0), rive: 0.0, niveau: Niveau::Entre, loin: 20, ..CALME },
        NARVAL => Caractere { allure: (3.6, 0.0), rive: 0.0, niveau: Niveau::Entre, riposte: true, une_fois: true, loin: 20, ..CALME },
        ELEPHANT_DE_MER => Caractere { allure: (3.4, 0.6), rive: 0.5, niveau: Niveau::Entre, approche: 3.0, riposte: true, une_fois: true, charge: 1.9, recul: 9.0, ..CALME },
        DUGONG => Caractere { allure: (1.6, 0.0), rive: 0.0, niveau: Niveau::Fond, loin: 14, ..CALME },
        PIEUVRE => Caractere { allure: (2.2, 0.0), rive: 0.0, niveau: Niveau::Fond, loin: 8, ..CALME },
        IGUANE_VERT => fuit(4.0),
        _ => CALME,
    }
}

/// Celles qui nagent.
pub fn nageuse(e: Espece) -> bool {
    matches!(e, HIPPOPOTAME | PHOQUE | CROCODILE | GAVIAL | PHOQUE_DU_BAIKAL | MORSE | ANACONDA | BOTO | ORNITHORYNQUE | ORQUE | BALEINE_BLEUE | CACHALOT | REQUIN_BLANC | REQUIN_BALEINE | RAIE_MANTA | NARVAL | ELEPHANT_DE_MER | DUGONG | PIEUVRE)
}

/// Celles qui volent.
pub fn volante(e: Espece) -> bool {
    matches!(e, ARA | VAUTOUR | CALAO | HARFANG | TOUCAN | CONDOR_DES_ANDES | MORPHO | CACATOES | PARADISIER | KEA | ALBATROS | GOELAND | CORBEAU)
}

/// Celles qui vont de fleur en fleur.
pub fn butineuse(e: Espece) -> bool {
    e == MORPHO
}

/// Les poissons.
pub fn poisson(e: Espece) -> bool {
    e == PIRANHA
}

/// Une naissance : l'espece, son poids, le plus petit et le plus grand groupe.
pub type Naissance = (Espece, u32, u32, u32);

/// Ou une bete se tient (`donnees/betes.txt`, premiere lettre).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sorte {
    Terre,
    Cote,
    EauDouce,
    PoissonDouce,
    Jour,
    Nuit,
    Mer,
    PoissonMer,
    OiseauMer,
}

/// Une ligne de `donnees/betes.txt`.
struct Ligne {
    e: Espece,
    sorte: Sorte,
    poids: u32,
    groupe: (u32, u32),
    haut: (i32, i32),
    /// Les cadres ou elle est sauvage (sud, ouest, nord, est) ; aucun : partout ou on l'a observee.
    cadres: Vec<[f64; 4]>,
}

impl Ligne {
    fn y_est(&self, lat: f64, lon: f64) -> bool {
        self.cadres.is_empty() || self.cadres.iter().any(|c| (c[0]..=c[2]).contains(&lat) && (c[1]..=c[3]).contains(&lon))
    }

    fn naissance(&self, poids: u32) -> Naissance {
        (self.e, poids, self.groupe.0, self.groupe.1)
    }
}

struct Faune {
    lignes: Vec<Ligne>,
    /// Par ecoregion : (la ligne, son poids ici), d'apres les observations de GBIF.
    ici: Vec<Vec<(u16, u32)>>,
}

fn table() -> &'static Faune {
    static T: std::sync::OnceLock<Faune> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        use Sorte::*;
        let mut mots = std::collections::HashMap::new();
        let mut lignes = Vec::new();
        for l in include_str!("../../donnees/betes.txt").lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<&str> = l.split(';').collect();
            let sorte = match v.get(1) {
                Some(&"T") => Terre,
                Some(&"C") => Cote,
                Some(&"E") => EauDouce,
                Some(&"P") => PoissonDouce,
                Some(&"V") => Jour,
                Some(&"N") => Nuit,
                Some(&"M") => Mer,
                Some(&"Q") => PoissonMer,
                Some(&"O") => OiseauMer,
                _ => continue,
            };
            let Some(e) = crate::commands::mob_from(v[0]) else { continue };
            let paire = |t: &str| t.split_once('-').and_then(|(a, b)| Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?)));
            let g = v.get(3).and_then(|t| paire(t)).unwrap_or((1, 1));
            let cadres = v.get(6).map_or(vec![], |t| {
                t.split('|').filter_map(|c| <[f64; 4]>::try_from(c.split(' ').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>()).ok()).collect()
            });
            // La meme bete peut vivre sur terre et en mer : le fichier des ecoregions ne parle que de la terre.
            if !matches!(sorte, Mer | PoissonMer | OiseauMer) {
                mots.insert(v[0], lignes.len() as u16);
            }
            lignes.push(Ligne { e, sorte, poids: v[2].parse().unwrap_or(1), groupe: (g.0 as u32, g.1 as u32), haut: v.get(4).and_then(|t| paire(t)).unwrap_or((-500, 9000)), cadres });
        }
        let mut ici = vec![Vec::new(); super::ecoregions::COMBIEN];
        for l in include_str!("../../donnees/faune.txt").lines() {
            let Some((k, v)) = l.split_once(';') else { continue };
            ici[k.parse::<usize>().unwrap_or(0)] = v.split(',').filter_map(|x| x.split_once(':')).filter_map(|(m, n)| Some((*mots.get(m)?, n.parse().ok()?))).collect();
        }
        Faune { lignes, ici }
    })
}

/// Les betes observees dans l'ecoregion de cet endroit.
fn observees(lat: f64, lon: f64) -> impl Iterator<Item = (&'static Ligne, u32)> {
    let t = table();
    t.ici[super::ecoregions::en(lat, lon) as usize].iter().map(|&(k, n)| (&t.lignes[k as usize], n)).filter(move |x| x.0.y_est(lat, lon))
}

fn marines(lat: f64, lon: f64, sorte: Sorte) -> impl Iterator<Item = &'static Ligne> {
    table().lignes.iter().filter(move |l| l.sorte == sorte && l.y_est(lat, lon))
}

/// Cette bete vit-elle a cet endroit, sur terre, dans l'eau ou dans l'air ?
pub fn vit_ici(e: Espece, lat: f64, lon: f64) -> bool {
    if let Some(s) = super::especes::de(e) {
        let a = super::vivant::atlas();
        return [super::vivant::lieu(lat, lon), super::vivant::carre(lat, lon)].into_iter().any(|l| a.du_lieu(l).iter().any(|x| x.1.contains(&s.rang)));
    }
    observees(lat, lon).any(|x| x.0.e == e)
        || [Sorte::Mer, Sorte::PoissonMer, Sorte::OiseauMer].into_iter().any(|s| marines(lat, lon, s).any(|l| l.e == e))
        || (0..m::MILIEUX as u8).any(|k| fermes(k, lat, lon).iter().any(|n| n.0 == e))
        || matches!(e, MANCHOT | MANCHOT_ADELIE | PHOQUE) && lat < -60.0
        || e == OURS_BLANC && lat > 66.0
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

/// Les betes d'elevage : celles du Japon, et celles des Alpes suisses.
fn fermes(milieu: Milieu, lat: f64, lon: f64) -> Vec<Naissance> {
    if region(lat, lon) == Region::Japon {
        return match milieu {
            m::JAPON_SUD | m::JAPON_NORD | m::EUCALYPTUS | m::CHINE => vec![(mk::COW, 60, 2, 5), (mk::SHEEP, 50, 2, 4), (mk::CHICKEN, 35, 2, 4)],
            _ => vec![],
        };
    }
    if !alpes(lat, lon) {
        return vec![];
    }
    match milieu {
        m::EUROPE_OUEST | m::EUROPE_EST => vec![(VACHE_BRUNE, 50, 2, 4), (VACHE_TACHETEE, 50, 2, 4)],
        m::ALPES_MONTAGNE => vec![(VACHE_TACHETEE, 35, 2, 4), (VACHE_D_HERENS, 35, 2, 4), (CHEVRE_COL_NOIR, 30, 2, 4)],
        m::ALPES_SUBALPINES | m::ALPAGE => vec![(VACHE_D_HERENS, 45, 2, 5), (NEZ_NOIR, 45, 2, 5), (CHEVRE_COL_NOIR, 40, 2, 4), (VACHE_BRUNE, 30, 2, 4)],
        _ => vec![],
    }
}

/// Ce qui marche sur la terre, a cet endroit et a cette hauteur au-dessus de la mer. `rive` : l'eau est a deux pas.
pub fn betes_du_lieu(milieu: Milieu, lat: f64, lon: f64, haut: i32, rive: bool) -> Vec<Naissance> {
    // Au milieu des glaces, personne : les manchots et l'ours blanc ne quittent pas la mer.
    if milieu == m::GLACES || lat < -60.0 {
        return match haut < 120 {
            true if lat < 0.0 => vec![(MANCHOT, 10, 6, 10), (MANCHOT_ADELIE, 14, 6, 12)],
            true if lat > 66.0 => vec![(OURS_BLANC, 5, 1, 2)],
            _ => vec![],
        };
    }
    let mut v = fermes(milieu, lat, lon);
    let au_bord = std::cell::OnceCell::new();
    v.extend(
        observees(lat, lon)
            .filter(|(l, _)| (l.haut.0..=l.haut.1).contains(&haut))
            .filter(|(l, _)| l.sorte == Sorte::Terre || l.sorte == Sorte::Cote && (rive || haut < 150 && *au_bord.get_or_init(|| super::ecoregions::cote(lat, lon))))
            .map(|(l, n)| l.naissance(n)),
    );
    v
}

pub fn betes_de(milieu: Milieu, lat: f64, lon: f64, haut: i32) -> Vec<Naissance> {
    betes_du_lieu(milieu, lat, lon, haut, false)
}

/// Ce qui vit dans l'eau : les nageuses, puis les poissons. `mer` : l'eau est celle d'un ocean.
pub fn eaux_de(_milieu: Milieu, lat: f64, lon: f64, mer: bool) -> (Vec<Naissance>, Vec<Naissance>) {
    use Sorte::*;
    if mer {
        let l = |s| marines(lat, lon, s).map(|l| l.naissance(l.poids)).collect();
        return (l(Mer), l(PoissonMer));
    }
    let l = |s| observees(lat, lon).filter(|x| x.0.sorte == s).map(|(l, n)| l.naissance(n)).collect();
    (l(EauDouce), l(PoissonDouce))
}

/// A quelle hauteur elle vole d'ordinaire, en blocs au-dessus du sol.
pub fn vol(e: Espece) -> f64 {
    let e = super::especes::corps(e);
    match e {
        e if e >= super::especes::DEBUT => super::especes::vol(e),
        CONDOR_DES_ANDES | VAUTOUR | us::CONDOR => 34.0,
        us::PYGARGUE | ALBATROS => 18.0,
        us::COLIBRI | us::MONARQUE | us::LUCIOLE | MORPHO => 2.0,
        mk::MEJIRO | mk::KOMORI => 5.0,
        PARADISIER | KEA | HARFANG => 7.0,
        e if crate::betes::fiche(e).is_some_and(|b| b.mot == "apollon") => 2.0,
        e if crate::betes::fiche(e).is_some_and(|b| matches!(b.mot, "aigle_royal" | "gypaete_barbu" | "cigogne")) => 26.0,
        _ => 11.0,
    }
}

/// Ce qui vole, le jour ou la nuit : l'espece, la part des essais, son groupe, sa hauteur.
pub fn volantes_de(milieu: Milieu, lat: f64, lon: f64, jour: bool) -> Vec<(Espece, f64, i32, f64)> {
    let c = &super::contrees::CONTREES[(milieu as usize).min(m::MILIEUX - 1)];
    let l: Vec<(&Ligne, u32)> = match (c.mer, jour) {
        (true, true) => marines(lat, lon, Sorte::OiseauMer).map(|l| (l, l.poids)).collect(),
        (true, false) => vec![],
        (false, _) => observees(lat, lon).filter(|x| x.0.sorte == if jour { Sorte::Jour } else { Sorte::Nuit }).collect(),
    };
    let total = l.iter().map(|x| x.1).sum::<u32>().max(40) as f64;
    l.into_iter().map(|(l, n)| (l.e, 0.16 * n as f64 / total, l.groupe.1 as i32, vol(l.e))).collect()
}

/// Sous combien de degres dehors une bete ne se montre plus : celle a sang froid s'engourdit, la chauve-souris n'a plus rien a chasser.
/// Rien : le froid ne la cache pas. (Dans la mer et les lacs, l'eau ne gele pas.)
pub fn s_engourdit(e: Espece) -> Option<f32> {
    use super::especes::{self, Forme::*, Vie};
    let corps = especes::corps(e);
    if let Some(s) = especes::de(corps) {
        return match s.famille.forme {
            _ if matches!(s.famille.vie, Vie::Eau | Vie::Poisson) => None,
            Papillon | Libellule | Coleoptere | Mouche | Fourmi | Criquet | Scorpion | Lezard | Serpent | Tortue => Some(12.0),
            ChauveSouris => Some(8.0),
            Grenouille | Salamandre | Escargot | Limace | Ver | MillePattes | Araignee => Some(6.0),
            _ => None,
        };
    }
    match corps {
        us::LUCIOLE => Some(15.0),
        us::CROTALE | us::TORTUE_DU_DESERT | us::MONARQUE | MORPHO | MAMBA | COBRA | CAMELEON | MONSTRE_DE_GILA | DRAGON_DE_KOMODO | MOLOCH | IGUANE_VERT | TORTUE_GEANTE => Some(12.0),
        us::ALLIGATOR | us::TORTUE_HAPPEUSE | CROCODILE | GAVIAL | ANACONDA | DENDROBATE => Some(10.0),
        mk::KOMORI => Some(8.0),
        TUATARA | mk::GAMA => Some(6.0),
        _ => match crate::betes::fiche(corps)?.mot {
            "vipere_aspic" | "apollon" => Some(12.0),
            "salamandre_tachetee" => Some(6.0),
            _ => None,
        },
    }
}

/// Sous combien de degres, un jour ordinaire de la saison, elle dort dans son trou, ou elle est partie au midi. Rien : elle passe l'hiver
/// dehors.
pub fn fuit_l_hiver(e: Espece) -> Option<f32> {
    use super::especes;
    let corps = especes::corps(e);
    if let Some(s) = especes::de(corps) {
        // Les oiseaux qui vivent d'insectes ou de nectar partent ; le loir et la souris sauteuse dorment.
        return match super::vivant::atlas().fiche(s.rang).famille {
            "Hirundinidae" | "Apodidae" | "Meropidae" | "Coraciidae" | "Oriolidae" | "Upupidae" | "Cuculidae" | "Caprimulgidae" | "Ciconiidae" | "Acrocephalidae" | "Phylloscopidae" | "Locustellidae" | "Parulidae" | "Vireonidae" | "Tyrannidae" | "Trochilidae" => Some(7.0),
            "Gliridae" | "Zapodidae" | "Dipodidae" => Some(6.0),
            _ => None,
        };
    }
    match corps {
        us::COLIBRI => Some(7.0),
        HERISSON => Some(5.0),
        us::GRIZZLY | us::OURS_NOIR | mk::HIGUMA => Some(3.0),
        _ => match crate::betes::fiche(corps)?.mot {
            "cigogne" => Some(5.0),
            "marmotte" => Some(4.0),
            "ours_brun" => Some(3.0),
            _ => None,
        },
    }
}

/// Celles que les naissances comptent dans l'air, avec les volantes des pays.
pub fn en_l_air(e: Espece) -> bool {
    crate::usa::faune::volante(e) || matches!(e, mk::MEJIRO | mk::KOMORI)
}

/// Les geantes de la mer : dix blocs d'eau sous elles et autour.
pub fn geante(e: Espece) -> bool {
    matches!(super::especes::corps(e), us::BALEINE | BALEINE_BLEUE | CACHALOT | REQUIN_BALEINE | ORQUE)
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
        assert!([mk::COW, mk::SHEEP, mk::PIG, mk::KITSUNE].iter().all(|e| kyoto.contains(e)) && !kyoto.contains(&LION));
        let prairie = la(m::GRANDES_PLAINES, 41.0, -100.0);
        assert!([us::BISON, us::ANTILOPE, us::COYOTE].iter().all(|e| prairie.contains(e)));
        assert!(la(m::ALPAGE, 46.0, 7.75).contains(&VACHE_D_HERENS) && !la(m::ALPAGE, 43.0, 43.0).contains(&VACHE_D_HERENS), "le Caucase n'a pas de vaches d'Herens");
        assert!(la(m::SAVANE, -2.3, 34.8).contains(&LION) && !la(m::SAVANE, -2.3, 34.8).contains(&KANGOUROU));
        assert!(la(m::MOUSSON, -13.0, 131.0).contains(&KANGOUROU) && !la(m::MOUSSON, -13.0, 131.0).contains(&TIGRE));
        assert!(la(m::CONGO, 0.5, 22.0).iter().any(|e| [GORILLE, ELEPHANT].contains(e)) && la(m::OUTBACK, -25.0, 133.0).contains(&KANGOUROU));
        assert!(la(m::GLACES, 80.0, 30.0) == [OURS_BLANC] && la(m::GLACES, -70.0, 0.0) == [MANCHOT, MANCHOT_ADELIE]);
        assert!(betes_de(m::GLACES, -75.0, 123.0, 3200).is_empty(), "au Dome C, personne");
        assert!(betes_de(m::CHINE, 30.8, 103.2, 2200).iter().any(|n| n.0 == mk::PANDA) && !la(m::CHINE, 24.0, 114.0).contains(&mk::PANDA));
    }

    /// Le papillon, le lezard et la grenouille s'engourdissent au froid, l'herisson et l'ours dorment, l'hirondelle part ; le renard, le
    /// rouge-gorge et les poissons restent.
    #[test]
    fn l_hiver_cache_certaines_betes() {
        use crate::planete::especes::du_nom;
        let e = |n: &str| du_nom(n).unwrap_or_else(|| panic!("{n}"));
        for (nom, froid) in [("papilio_machaon", 12.0), ("lacerta_agilis", 12.0), ("natrix_natrix", 12.0), ("rana_temporaria", 6.0), ("helix_pomatia", 6.0)] {
            assert_eq!(s_engourdit(e(nom)), Some(froid), "{nom}");
        }
        for nom in ["hirundo_rustica", "apus_apus", "cuculus_canorus"] {
            assert_eq!((fuit_l_hiver(e(nom)), s_engourdit(e(nom))), (Some(7.0), None), "{nom}");
        }
        for nom in ["vulpes_vulpes", "erithacus_rubecula", "parus_major", "salmo_trutta", "canis_lupus"] {
            assert_eq!((fuit_l_hiver(e(nom)), s_engourdit(e(nom))), (None, None), "{nom}");
        }
        assert!(fuit_l_hiver(HERISSON).is_some() && fuit_l_hiver(mk::HIGUMA).is_some() && fuit_l_hiver(us::COLIBRI).is_some());
        assert!(s_engourdit(us::CROTALE).is_some() && s_engourdit(mk::KOMORI).is_some() && s_engourdit(mk::COW).is_none() && fuit_l_hiver(LION).is_none());
    }

    /// Toutes les especes nouvelles naissent quelque part, et leur caractere va avec leur corps.
    #[test]
    fn chaque_bete_du_monde_nait_quelque_part() {
        let mut vues = std::collections::HashSet::new();
        // Au centre de chaque suite de la grille, un degre sur deux ; les montagnes ont leurs betes a elles.
        for lat in (-1780..=1780).map(|k| k as f64 / 20.0) {
            for lon in (0..720).map(|k| k as f64 / 2.0 - 180.0) {
                if crate::planete::ecoregions::en(lat, lon) != 0 {
                    vues.extend(observees(lat, lon).map(|x| x.0.e));
                }
            }
        }
        for lat in (-85..=85).step_by(5) {
            for lon in (-180..180).step_by(5) {
                let (lat, lon) = (lat as f64, lon as f64);
                vues.extend([Sorte::Mer, Sorte::PoissonMer, Sorte::OiseauMer].into_iter().flat_map(|s| marines(lat, lon, s)).map(|l| l.e));
            }
        }
        for k in 0..m::MILIEUX as u8 {
            vues.extend(fermes(k, 46.0, 8.0).iter().map(|n| n.0));
        }
        vues.extend(betes_de(m::GLACES, -70.0, 0.0, 20).iter().chain(&betes_de(m::GLACES, 80.0, 30.0, 20)).map(|n| n.0));
        // Chaque ligne nomme une bete du jeu.
        for l in include_str!("../../donnees/betes.txt").lines().filter(|l| !l.starts_with('#')) {
            assert!(crate::commands::mob_from(l.split(';').next().unwrap()).is_some(), "{l}");
        }
        for (k, b) in BETES.iter().enumerate() {
            let e = DEBUT + k as u32;
            assert!(vues.contains(&e), "{} ne nait nulle part", b.mot);
            assert!((poisson(e) || crate::usa::faune::sauvage(e)) && crate::betes::fiche(e).is_some_and(|x| x.mot == b.mot));
            assert_eq!(nageuse(e), b.base == mk::IRUKA, "{}", b.mot);
            assert_eq!(de(e).allure.0 > 0.0, nageuse(e), "{}", b.mot);
            assert!(de(e).approche == 0.0 && !de(e).riposte || b.degats > 0.0, "{} mord sans dents", b.mot);
        }
        for e in [us::BISON, us::ALLIGATOR, us::BALEINE, us::LOUTRE, mk::OSANSHOUO] {
            assert!(vues.contains(&e), "{} manque", mk::label(e));
        }
    }
}
