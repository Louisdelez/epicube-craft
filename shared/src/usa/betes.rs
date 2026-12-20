//! Les betes et les creatures des USA (lots V8 a V13, et V15).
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
// Les betes sauvages (V10 a V13) : leur caractere et leur climat sont dans `faune`.
pub const ANTILOPE: Espece = PAYS + 11;
pub const CHIEN_DE_PRAIRIE: Espece = PAYS + 12;
pub const COYOTE: Espece = PAYS + 13;
pub const CERF_DE_VIRGINIE: Espece = PAYS + 14;
pub const OURS_NOIR: Espece = PAYS + 15;
pub const RATON: Espece = PAYS + 16;
pub const OPOSSUM: Espece = PAYS + 17;
pub const MOUFETTE: Espece = PAYS + 18;
pub const DINDON_SAUVAGE: Espece = PAYS + 19;
pub const GRIZZLY: Espece = PAYS + 20;
pub const WAPITI: Espece = PAYS + 21;
pub const ORIGNAL: Espece = PAYS + 22;
pub const MOUFLON: Espece = PAYS + 23;
pub const PUMA: Espece = PAYS + 24;
pub const PYGARGUE: Espece = PAYS + 25;
pub const CONDOR: Espece = PAYS + 26;
pub const CROTALE: Espece = PAYS + 27;
pub const TATOU: Espece = PAYS + 28;
pub const GEOCOUCOU: Espece = PAYS + 29;
pub const TORTUE_DU_DESERT: Espece = PAYS + 30;
pub const CASTOR: Espece = PAYS + 31;
pub const ALLIGATOR: Espece = PAYS + 32;
pub const TORTUE_HAPPEUSE: Espece = PAYS + 33;
pub const SILURE: Espece = PAYS + 34;
pub const PERCHE_NOIRE: Espece = PAYS + 35;
pub const SAUMON_DES_LACS: Espece = PAYS + 36;
pub const HOMARD: Espece = PAYS + 37;
pub const CRABE_BLEU: Espece = PAYS + 38;
pub const LOUTRE: Espece = PAYS + 39;
pub const LAMANTIN: Espece = PAYS + 40;
pub const BALEINE: Espece = PAYS + 41;
pub const OTARIE: Espece = PAYS + 42;
pub const LUCIOLE: Espece = PAYS + 43;
pub const MONARQUE: Espece = PAYS + 44;
pub const COLIBRI: Espece = PAYS + 45;
// Les creatures de legende (V16 a V19) : leur conduite est dans `server::mobs::legendes` et ses voisins.
pub const JACKALOPE: Espece = PAYS + 46;
pub const SQUONK: Espece = PAYS + 47;
pub const HIDEBEHIND: Espece = PAYS + 48;
pub const SPLINTERCAT: Espece = PAYS + 49;
pub const CHAT_CACTUS: Espece = PAYS + 50;
pub const HUGAG: Espece = PAYS + 51;
pub const WAMPUS: Espece = PAYS + 52;
pub const CAVALIER: Espece = PAYS + 53;
pub const DIABLE_JERSEY: Espece = PAYS + 54;
pub const BIGFOOT: Espece = PAYS + 55;
pub const SNALLYGASTER: Espece = PAYS + 56;
pub const AUTOMATE: Espece = PAYS + 57;
pub const HOMME_PAPILLON: Espece = PAYS + 58;
pub const BALEINE_BLANCHE: Espece = PAYS + 59;
pub const MARTEAU_VAPEUR: Espece = PAYS + 60;
pub const PIRATE: Espece = PAYS + 61;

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
    // Les betes sauvages.
    Bete { mot: "antilope_pronghorn", nom: "une antilope pronghorn", base: mk::COW, hp: 12.0, degats: 0.0, pas: 1.45, taille: (0.4, 1.4), butin: &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], mange: &[GERBE_BLE, HARICOTS] },
    Bete { mot: "chien_de_prairie", nom: "un chien de prairie", base: mk::COW, hp: 4.0, degats: 0.0, pas: 1.1, taille: (0.2, 0.5), butin: &[], mange: &[GRAINES_TOURNESOL, GRAINS_BLE] },
    Bete { mot: "coyote", nom: "un coyote", base: mk::COW, hp: 10.0, degats: 3.0, pas: 1.3, taille: (0.32, 0.85), butin: &[(FOURRURE, 0, 1)], mange: &[GIBIER_CRU, items::RAW_BIRD] },
    Bete { mot: "cerf_de_virginie", nom: "un cerf de Virginie", base: mk::COW, hp: 12.0, degats: 0.0, pas: 1.25, taille: (0.42, 1.5), butin: &[(GIBIER_CRU, 1, 3), (items::LEATHER, 0, 2)], mange: &[EPI_MAIS, items::APPLE] },
    Bete { mot: "ours_noir", nom: "un ours noir", base: mk::COW, hp: 26.0, degats: 5.0, pas: 1.1, taille: (0.6, 1.3), butin: &[(FOURRURE, 1, 2)], mange: &[MYRTILLES, items::RAW_SAKE] },
    Bete { mot: "raton_laveur", nom: "un raton laveur", base: mk::COW, hp: 8.0, degats: 2.0, pas: 1.1, taille: (0.3, 0.6), butin: &[(FOURRURE, 0, 1)], mange: &[EPI_MAIS, items::RAW_FISH] },
    Bete { mot: "opossum", nom: "un opossum", base: mk::COW, hp: 7.0, degats: 0.0, pas: 0.9, taille: (0.28, 0.5), butin: &[(FOURRURE, 0, 1)], mange: &[items::APPLE, FIGUE_BARBARIE] },
    Bete { mot: "moufette", nom: "une moufette", base: mk::COW, hp: 7.0, degats: 0.0, pas: 0.85, taille: (0.28, 0.55), butin: &[(FOURRURE, 0, 1)], mange: &[MYRTILLES, items::RAW_BIRD] },
    Bete { mot: "dindon_sauvage", nom: "un dindon sauvage", base: mk::CHICKEN, hp: 8.0, degats: 0.0, pas: 1.3, taille: (0.32, 1.0), butin: &[(DINDE_CRUE, 1, 2), (items::FEATHER, 1, 3)], mange: &[GRAINS_MAIS, GRAINS_BLE] },
    Bete { mot: "grizzly", nom: "un grizzly", base: mk::COW, hp: 40.0, degats: 8.0, pas: 1.2, taille: (0.75, 1.6), butin: &[(FOURRURE, 2, 3)], mange: &[items::RAW_SAKE, MYRTILLES] },
    Bete { mot: "wapiti", nom: "un wapiti", base: mk::COW, hp: 20.0, degats: 0.0, pas: 1.2, taille: (0.55, 1.8), butin: &[(GIBIER_CRU, 2, 4), (items::LEATHER, 1, 2)], mange: &[GERBE_BLE, items::APPLE] },
    Bete { mot: "orignal", nom: "un orignal", base: mk::COW, hp: 36.0, degats: 8.0, pas: 1.1, taille: (0.75, 2.3), butin: &[(GIBIER_CRU, 3, 5), (items::LEATHER, 1, 3)], mange: &[items::APPLE, crate::blocks::LOTUS as Id] },
    Bete { mot: "mouflon", nom: "un mouflon", base: mk::COW, hp: 14.0, degats: 4.0, pas: 1.15, taille: (0.45, 1.3), butin: &[(GIBIER_CRU, 1, 2), (items::LEATHER, 0, 1)], mange: &[GERBE_BLE] },
    Bete { mot: "puma", nom: "un puma", base: mk::COW, hp: 22.0, degats: 6.0, pas: 1.4, taille: (0.45, 1.0), butin: &[(FOURRURE, 1, 1)], mange: &[GIBIER_CRU] },
    Bete { mot: "pygargue", nom: "un pygargue à tête blanche", base: mk::KOMORI, hp: 12.0, degats: 4.0, pas: 1.0, taille: (0.4, 0.8), butin: &[], mange: &[POISSON_CHAT, items::RAW_FISH] },
    Bete { mot: "condor", nom: "un condor de Californie", base: mk::KOMORI, hp: 16.0, degats: 0.0, pas: 1.0, taille: (0.5, 0.9), butin: &[(items::FEATHER, 0, 2)], mange: &[] },
    Bete { mot: "crotale", nom: "un crotale", base: mk::COW, hp: 8.0, degats: 3.0, pas: 0.7, taille: (0.3, 0.4), butin: &[(SONNETTE, 0, 1)], mange: &[] },
    Bete { mot: "tatou", nom: "un tatou", base: mk::COW, hp: 8.0, degats: 0.0, pas: 0.95, taille: (0.25, 0.45), butin: &[], mange: &[items::SPIDER_EYE] },
    Bete { mot: "geocoucou", nom: "un grand géocoucou", base: mk::COW, hp: 5.0, degats: 4.0, pas: 1.7, taille: (0.2, 0.6), butin: &[(items::FEATHER, 0, 2)], mange: &[items::SPIDER_EYE, GRAINES_TOURNESOL] },
    Bete { mot: "tortue_du_desert", nom: "une tortue du désert", base: mk::COW, hp: 20.0, degats: 0.0, pas: 0.3, taille: (0.35, 0.5), butin: &[], mange: &[FIGUE_BARBARIE, PIMENT] },
    Bete { mot: "castor", nom: "un castor", base: mk::IRUKA, hp: 12.0, degats: 0.0, pas: 1.0, taille: (0.35, 0.6), butin: &[(FOURRURE, 1, 2)], mange: &[items::STICK] },
    Bete { mot: "alligator", nom: "un alligator", base: mk::IRUKA, hp: 26.0, degats: 6.0, pas: 1.0, taille: (0.6, 0.6), butin: &[(ALLIGATOR_CRU, 1, 3), (items::LEATHER, 1, 2)], mange: &[items::RAW_BIRD] },
    Bete { mot: "tortue_happeuse", nom: "une tortue happeuse", base: mk::IRUKA, hp: 16.0, degats: 3.0, pas: 1.0, taille: (0.4, 0.5), butin: &[], mange: &[items::RAW_FISH] },
    Bete { mot: "poisson_chat_vivant", nom: "un poisson-chat", base: mk::SAKE, hp: 6.0, degats: 0.0, pas: 0.8, taille: (0.35, 0.4), butin: &[(POISSON_CHAT, 1, 1)], mange: &[] },
    Bete { mot: "achigan_vivant", nom: "un achigan", base: mk::SABA, hp: 4.0, degats: 0.0, pas: 1.1, taille: (0.25, 0.35), butin: &[(ACHIGAN, 1, 1)], mange: &[] },
    Bete { mot: "saumon_des_lacs", nom: "un saumon", base: mk::SAKE, hp: 3.0, degats: 0.0, pas: 1.1, taille: (0.3, 0.4), butin: &[(items::RAW_SAKE, 1, 1)], mange: &[] },
    Bete { mot: "homard", nom: "un homard", base: mk::IRUKA, hp: 6.0, degats: 2.0, pas: 1.0, taille: (0.25, 0.3), butin: &[(HOMARD_CRU, 1, 1)], mange: &[items::RAW_FISH] },
    Bete { mot: "crabe_bleu", nom: "un crabe bleu", base: mk::IRUKA, hp: 5.0, degats: 1.0, pas: 1.0, taille: (0.25, 0.3), butin: &[(CRABE_CRU, 1, 2)], mange: &[items::RAW_FISH] },
    Bete { mot: "loutre_de_mer", nom: "une loutre de mer", base: mk::IRUKA, hp: 12.0, degats: 0.0, pas: 1.0, taille: (0.35, 0.5), butin: &[], mange: &[CRABE_CRU, items::RAW_FISH] },
    Bete { mot: "lamantin", nom: "un lamantin", base: mk::IRUKA, hp: 30.0, degats: 0.0, pas: 1.0, taille: (0.75, 1.1), butin: &[], mange: &[crate::blocks::LOTUS as Id, crate::blocks::KOMBU as Id] },
    Bete { mot: "baleine", nom: "une baleine à bosse", base: mk::IRUKA, hp: 120.0, degats: 0.0, pas: 1.0, taille: (1.5, 2.6), butin: &[], mange: &[] },
    Bete { mot: "otarie", nom: "une otarie", base: mk::IRUKA, hp: 18.0, degats: 0.0, pas: 1.0, taille: (0.5, 1.1), butin: &[], mange: &[items::RAW_FISH, items::RAW_SAKE] },
    Bete { mot: "luciole", nom: "une luciole", base: mk::KOMORI, hp: 1.0, degats: 0.0, pas: 1.0, taille: (0.08, 0.12), butin: &[], mange: &[] },
    Bete { mot: "monarque", nom: "un papillon monarque", base: mk::KOMORI, hp: 1.0, degats: 0.0, pas: 1.0, taille: (0.12, 0.25), butin: &[], mange: &[] },
    Bete { mot: "colibri", nom: "un colibri", base: mk::KOMORI, hp: 2.0, degats: 0.0, pas: 1.0, taille: (0.1, 0.22), butin: &[], mange: &[items::KUROMITSU] },
    // Les betes des bucherons (V16).
    Bete { mot: "jackalope", nom: "un jackalope", base: mk::COW, hp: 6.0, degats: 2.0, pas: 1.6, taille: (0.25, 0.6), butin: &[(GIBIER_CRU, 0, 1)], mange: &[items::APPLE, GRAINES_TOURNESOL] },
    Bete { mot: "squonk", nom: "un squonk", base: mk::COW, hp: 8.0, degats: 0.0, pas: 0.7, taille: (0.35, 0.7), butin: &[(LARMES_SQUONK, 1, 1)], mange: &[items::BREAD] },
    Bete { mot: "hidebehind", nom: "un hidebehind", base: mk::ZOMBIE, hp: 26.0, degats: 5.0, pas: 1.5, taille: (0.35, 2.3), butin: &[(FOURRURE, 1, 2)], mange: &[] },
    Bete { mot: "splintercat", nom: "un splintercat", base: mk::COW, hp: 18.0, degats: 4.0, pas: 1.3, taille: (0.4, 0.9), butin: &[(items::STICK, 1, 4), (FOURRURE, 0, 1)], mange: &[items::MITSURO] },
    Bete { mot: "chat_cactus", nom: "un chat-cactus", base: mk::COW, hp: 14.0, degats: 3.0, pas: 1.2, taille: (0.32, 0.75), butin: &[(FIGUE_BARBARIE, 0, 2)], mange: &[COEUR_AGAVE, FIGUE_BARBARIE] },
    Bete { mot: "hugag", nom: "un hugag", base: mk::COW, hp: 44.0, degats: 0.0, pas: 0.9, taille: (0.8, 2.2), butin: &[(items::LEATHER, 2, 4)], mange: &[ECORCE_BOULEAU, items::APPLE] },
    Bete { mot: "wampus", nom: "un wampus", base: mk::ZOMBIE, hp: 30.0, degats: 5.0, pas: 1.4, taille: (0.45, 1.05), butin: &[(FOURRURE, 1, 2)], mange: &[] },
    // Les rares (V17).
    Bete { mot: "cavalier_sans_tete", nom: "le Cavalier sans tête", base: mk::ZOMBIE, hp: 70.0, degats: 7.0, pas: 1.8, taille: (0.7, 2.6), butin: &[(crate::blocks::KABOCHA_LANTERN as Id, 1, 1), (items::GOLD_INGOT, 1, 4)], mange: &[] },
    Bete { mot: "diable_du_new_jersey", nom: "le Diable du New Jersey", base: mk::KOMORI, hp: 26.0, degats: 3.0, pas: 1.0, taille: (0.4, 1.4), butin: &[(items::LEATHER, 1, 2), (items::FEATHER, 0, 2)], mange: &[] },
    Bete { mot: "bigfoot", nom: "le Bigfoot", base: mk::COW, hp: 80.0, degats: 6.0, pas: 1.9, taille: (0.5, 2.4), butin: &[(FOURRURE, 2, 4)], mange: &[MYRTILLES] },
    Bete { mot: "snallygaster", nom: "un snallygaster", base: mk::KOMORI, hp: 46.0, degats: 6.0, pas: 1.0, taille: (0.7, 1.3), butin: &[(items::IRON_INGOT, 1, 3), (items::FEATHER, 1, 3)], mange: &[] },
    Bete { mot: "automate_d_acier", nom: "un automate d'acier", base: mk::ZOMBIE, hp: 60.0, degats: 8.0, pas: 0.85, taille: (0.45, 2.3), butin: &[(items::IRON_INGOT, 2, 4), (items::VOLT_DUST, 1, 3)], mange: &[] },
    Bete { mot: "homme_papillon", nom: "l'homme-papillon", base: mk::KOMORI, hp: 40.0, degats: 0.0, pas: 1.0, taille: (0.4, 2.0), butin: &[], mange: &[] },
    // Les boss (V18, V19), et les gardiens de l'epave (H10).
    Bete { mot: "baleine_blanche", nom: "la Baleine blanche", base: mk::IRUKA, hp: 320.0, degats: 10.0, pas: 1.0, taille: (1.9, 3.0), butin: &[], mange: &[] },
    Bete { mot: "marteau_a_vapeur", nom: "le Marteau à vapeur", base: mk::ZOMBIE, hp: 300.0, degats: 9.0, pas: 1.0, taille: (1.1, 3.0), butin: &[(items::IRON_INGOT, 8, 16), (items::COAL, 4, 12)], mange: &[] },
    Bete { mot: "pirate_noye", nom: "un pirate noyé", base: mk::FUNAYUREI, hp: 24.0, degats: 4.0, pas: 1.05, taille: (0.3, 1.95), butin: &[(items::GOLD_NUGGET, 0, 4), (items::ROTTEN, 0, 1)], mange: &[] },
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
