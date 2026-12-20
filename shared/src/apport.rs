//! Ce que les autres pays que le Japon apportent au jeu : leurs blocs et leurs objets, decrits par des tables. Une
//! ligne de plus a la fin d'une table, c'est un bloc (ou un objet) de plus : sa place est son numero, elle ne change
//! plus jamais. Les tables s'allongent autant qu'on veut.
//!
//! Les numeros, a partir de `registre::PAYS`, un million par sorte :
//! - `BOIS` : les essences (`woods::NEUVES`), 32 formes chacune ;
//! - `PIERRES` : les familles de pierres, de murs et de toits (`ishi::FAMS`, a partir de `ishi::SEVENTH`), 4 formes ;
//! - `BLOCS` : les blocs seuls (`NEUFS`) ;
//! - `OBJETS` : les objets qui ne sont pas des blocs (`OBJETS_NEUFS`) ; `BARQUES` : deux barques par essence.
//!
//! Leurs textures se dessinent a la demande (`client::pixel_pays`) : aucune case d'atlas a reserver.
use crate::blocks::{Shape, Tile, B};
use crate::items::Id;
use crate::props::*;
use crate::registre::PAYS;

pub const BOIS: B = PAYS + 0x1_0000;
pub const PIERRES: B = PAYS + 0x10_0000;
pub const BLOCS: B = PAYS + 0x20_0000;
pub const OBJETS: Id = PAYS + 0x30_0000;
pub const BARQUES: Id = PAYS + 0x40_0000;
/// Les ema d'invocation des creatures de pays, dans l'ordre de `usa::betes`.
pub const EMAS: Id = PAYS + 0x50_0000;

/// Les textures : seize par essence, quatre par famille de pierre, seize par bloc, une par objet.
pub const T_BOIS: Tile = PAYS + 0x1_0000;
pub const T_PIERRES: Tile = PAYS + 0x10_0000;
pub const T_BLOCS: Tile = PAYS + 0x20_0000;
pub const T_OBJETS: Tile = PAYS + 0x30_0000;
pub const T_BARQUES: Tile = PAYS + 0x40_0000;

/// Ce qu'est un bloc seul.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Genre {
    /// Un cube plein.
    Cube,
    /// Un cube plein qui tombe, comme le sable.
    Sable,
    /// De la terre : elle porte les pousses et les fleurs.
    Terre,
    /// Une plante basse ; une plante de deux blocs (la moitie haute porte `flowers::UPPER`).
    Plante,
    Haute,
    /// Une plante des lieux secs, qui tient aussi sur le sable.
    Seche,
    /// Ce qui pend sous un bloc ou sous lui-meme (la mousse espagnole).
    Pendante,
    /// Une culture : sa meta est son stade, de 0 a 7 (voir `usa::cultures`).
    Culture,
    /// Un cube qu'on tourne vers soi en le posant (le poste d'un metier) : le sens de sa face, indice dans
    /// `signal::DIRS4`.
    Poste,
    /// Un lit, deux cases de long (voir `blocks::is_bed`).
    Lit,
    /// Une cloche, qui s'accroche et sonne comme le bonsho (voir `bonsho`).
    Cloche,
    /// Un cactus en colonne, rentre d'un seizieme : il pique et s'allonge (voir `usa::plantes`).
    Cactus,
    /// Un buisson de quatre ages (la meta) : mur, on y cueille a la main et il repousse.
    Baies,
    /// Un fruit pendu sous le feuillage de son arbre, quatre ages.
    Fruit,
    /// Une plante qui sort d'une eau peu profonde, quatre ages (le manoomin).
    Lacustre,
    /// Une liane contre les faces qu'elle couvre (meta : celle de `tsuta`).
    Grimpante,
}

/// Un bloc seul.
pub struct Neuf {
    pub pays: &'static str,
    pub mot: &'static str,
    pub nom: &'static str,
    pub genre: Genre,
    /// Combien de textures : 1 partout la meme ; 2 le dessus (et le dessous), les cotes ; 3 dessus, cotes, dessous ;
    /// 4 dessus, cotes, dessous, face. Une plante de deux blocs : le bas, le haut.
    pub textures: u8,
    pub durete: f32,
    pub resistance: f32,
    pub outil: u8,
    pub palier: u8,
    pub besoin: bool,
    pub lumiere: u8,
    pub feu: (u8, u8),
}

const fn cube(mot: &'static str, nom: &'static str, durete: f32, outil: u8) -> Neuf {
    Neuf { pays: "usa", mot, nom, genre: Genre::Cube, textures: 1, durete, resistance: durete, outil, palier: 0, besoin: false, lumiere: 0, feu: (0, 0) }
}

const fn roche(mot: &'static str, nom: &'static str, durete: f32, resistance: f32, palier: u8) -> Neuf {
    Neuf { resistance, palier, besoin: true, ..cube(mot, nom, durete, T_PIOCHE) }
}

const fn plante(mot: &'static str, nom: &'static str, genre: Genre) -> Neuf {
    Neuf { genre, feu: (60, 100), ..cube(mot, nom, 0.0, T_AUCUN) }
}

const fn culture(mot: &'static str, nom: &'static str) -> Neuf {
    Neuf { genre: Genre::Culture, textures: 8, ..cube(mot, nom, 0.0, T_AUCUN) }
}

const fn baies(mot: &'static str, nom: &'static str, genre: Genre) -> Neuf {
    Neuf { textures: 4, ..plante(mot, nom, genre) }
}

const fn poste(mot: &'static str, nom: &'static str, durete: f32, outil: u8) -> Neuf {
    Neuf { genre: Genre::Poste, textures: 4, ..cube(mot, nom, durete, outil) }
}

/// Les blocs seuls, dans l'ordre de leurs numeros. On ajoute a la fin.
pub static NEUFS: &[Neuf] = &[
    // Les sols (T4, T8).
    Neuf { genre: Genre::Sable, ..cube("sable_de_gypse", "Sable de gypse", 0.5, T_PELLE) },
    roche("gypse", "Gypse", 0.8, 0.8, 1),
    cube("croute_de_sel", "Croûte de sel", 0.6, T_PELLE),
    Neuf { genre: Genre::Terre, feu: (5, 20), ..cube("tourbe", "Tourbe", 0.6, T_PELLE) },
    Neuf { genre: Genre::Terre, ..cube("terre_rouge", "Terre rouge", 0.5, T_PELLE) },
    Neuf { genre: Genre::Sable, ..cube("gravier_aurifere", "Gravier aurifère", 0.6, T_PELLE) },
    // Les minerais (T8).
    roche("minerai_turquoise", "Minerai de turquoise", 3.0, 3.0, 2),
    roche("minerai_borax", "Borax en croûte", 1.5, 1.5, 1),
    roche("cuivre_natif", "Cuivre natif", 3.0, 3.0, 1),
    cube("suintement", "Suintement de pétrole", 0.8, T_PELLE),
    roche("bloc_turquoise", "Bloc de turquoise", 5.0, 6.0, 2),
    roche("bloc_borax", "Bloc de borax", 1.5, 1.5, 1),
    // Les fleurs et les herbes (T4).
    plante("armoise", "Armoise", Genre::Seche),
    plante("herbe_a_bison", "Herbe à bison", Genre::Plante),
    Neuf { textures: 2, ..plante("barbon", "Barbon de Gérard", Genre::Haute) },
    plante("lupin_bleu", "Lupin bleu du Texas", Genre::Plante),
    plante("rudbeckie", "Rudbeckie", Genre::Plante),
    plante("castilleja", "Pinceau des prairies", Genre::Seche),
    plante("echinacee", "Échinacée", Genre::Plante),
    plante("pavot_de_californie", "Pavot de Californie", Genre::Seche),
    plante("trille", "Trille blanc", Genre::Plante),
    plante("canneberge", "Canneberge", Genre::Plante),
    plante("spartine", "Spartine", Genre::Seche),
    plante("sarracenie", "Sarracénie", Genre::Plante),
    plante("yucca", "Yucca", Genre::Seche),
    plante("rhododendron", "Rhododendron", Genre::Plante),
    Neuf { textures: 2, ..plante("quenouille", "Quenouille", Genre::Haute) },
    plante("mousse_espagnole", "Mousse espagnole", Genre::Pendante),
    plante("ancolie", "Ancolie bleue", Genre::Plante),
    plante("fougere_epee", "Fougère-épée", Genre::Plante),
    // Les cultures (V3).
    Neuf { textures: 16, ..culture("plant_de_mais", "Plant de maïs") },
    culture("plant_de_haricot", "Plant de haricot"),
    culture("plant_de_courge", "Plant de courge"),
    culture("plant_de_ble", "Blé"),
    culture("plant_de_coton", "Cotonnier"),
    culture("plant_de_tournesol", "Plant de tournesol"),
    culture("plant_de_topinambour", "Plant de topinambour"),
    // Les postes des metiers (H5).
    poste("poste_fermier", "Pressoir à graines", 2.5, T_HACHE),
    poste("poste_forgeron", "Enclume de forge", 3.5, T_PIOCHE),
    poste("poste_marchand", "Comptoir", 2.5, T_HACHE),
    poste("poste_menuisier", "Établi de menuisier", 2.5, T_HACHE),
    poste("poste_eleveur", "Barre d'attache", 2.5, T_HACHE),
    poste("poste_meunier", "Meule à grains", 3.5, T_PIOCHE),
    poste("poste_tisserand", "Rouet", 2.5, T_HACHE),
    poste("poste_trappeur", "Cadre à peaux", 2.5, T_HACHE),
    poste("poste_orpailleur", "Rampe de lavage", 2.5, T_HACHE),
    poste("poste_docteur", "Trousse du docteur", 2.5, T_HACHE),
    poste("poste_institutrice", "Pupitre d'école", 2.5, T_HACHE),
    poste("poste_telegraphiste", "Table à télégraphe", 2.5, T_HACHE),
    poste("poste_cuisinier", "Poêle à bois", 3.5, T_PIOCHE),
    Neuf { feu: (30, 60), ..cube("balle_de_coton", "Balle de coton", 0.8, T_AUCUN) },
    Neuf { feu: (30, 60), textures: 2, ..cube("botte_de_ble", "Botte de blé", 0.5, T_HOUE) },
    Neuf { feu: (5, 20), textures: 2, ..cube("rondins", "Mur de rondins", 2.0, T_HACHE) },
    // Les villages (H2).
    Neuf { genre: Genre::Lit, textures: 3, ..cube("lit", "Lit à courtepointe", 0.2, T_AUCUN) },
    Neuf { genre: Genre::Cloche, textures: 3, besoin: false, resistance: 5.0, ..cube("cloche", "Cloche d'école", 5.0, T_PIOCHE) },
    // Les plantes du desert (T7).
    Neuf { genre: Genre::Cactus, textures: 2, ..cube("saguaro", "Saguaro", 0.4, T_AUCUN) },
    Neuf { feu: (5, 5), textures: 2, ..cube("tronc_de_josue", "Tronc d'arbre de Josué", 2.0, T_HACHE) },
    plante("tete_de_josue", "Feuilles d'arbre de Josué", Genre::Seche),
    baies("agave", "Agave", Genre::Baies),
    baies("figuier_de_barbarie", "Figuier de Barbarie", Genre::Baies),
    // Les cultures du sud (V5).
    culture("plant_de_tomate", "Plant de tomate"),
    culture("plant_de_piment", "Plant de piment"),
    culture("plant_de_gombo", "Plant de gombo"),
    culture("plant_d_arachide", "Plant d'arachide"),
    culture("plant_de_patate_douce", "Plant de patate douce"),
    // Les baies et les vergers (V4, V7).
    baies("myrtillier", "Myrtillier", Genre::Baies),
    baies("buisson_de_canneberge", "Buisson de canneberge", Genre::Baies),
    baies("pommes_au_verger", "Pommes sur la branche", Genre::Fruit),
    baies("pecans_au_verger", "Noix de pécan sur la branche", Genre::Fruit),
    baies("avocats_au_verger", "Avocats sur la branche", Genre::Fruit),
    Neuf { pays: "japon", ..baies("mikans_au_verger", "Mikans sur la branche", Genre::Fruit) },
    // Le manoomin (V6), le kuzu (V7), le barrage des castors (V12).
    baies("plant_de_manoomin", "Manoomin", Genre::Lacustre),
    Neuf { pays: "japon", durete: 0.2, resistance: 0.2, outil: T_HACHE, feu: (15, 100), ..plante("kuzu", "Kuzu", Genre::Grimpante) },
    Neuf { pays: "japon", genre: Genre::Terre, textures: 3, ..cube("racine_de_kuzu", "Racine de kuzu", 1.0, T_HACHE) },
    Neuf { feu: (5, 20), ..cube("barrage_de_castor", "Branches et boue", 1.0, T_HACHE) },
];

macro_rules! suite {
    ($debut:expr; $($nom:ident)*) => { suite!(@ $debut, 0; $($nom)*); };
    (@ $debut:expr, $k:expr; $nom:ident $($reste:ident)*) => { pub const $nom: u32 = $debut + $k; suite!(@ $debut, $k + 1; $($reste)*); };
    (@ $debut:expr, $k:expr;) => {};
}

suite! { BLOCS; SABLE_GYPSE GYPSE CROUTE_SEL TOURBE TERRE_ROUGE GRAVIER_OR MINERAI_TURQUOISE MINERAI_BORAX CUIVRE_NATIF SUINTEMENT BLOC_TURQUOISE BLOC_BORAX
    ARMOISE HERBE_BISON BARBON LUPIN RUDBECKIE CASTILLEJA ECHINACEE PAVOT TRILLE CANNEBERGE SPARTINE SARRACENIE YUCCA RHODODENDRON QUENOUILLE MOUSSE_ESPAGNOLE ANCOLIE FOUGERE_EPEE
    MAIS HARICOT COURGE BLE COTON TOURNESOL TOPINAMBOUR
    POSTE_FERMIER POSTE_FORGERON POSTE_MARCHAND POSTE_MENUISIER POSTE_ELEVEUR POSTE_MEUNIER POSTE_TISSERAND POSTE_TRAPPEUR POSTE_ORPAILLEUR POSTE_DOCTEUR POSTE_INSTITUTRICE POSTE_TELEGRAPHISTE POSTE_CUISINIER
    BALLE_COTON BOTTE_BLE RONDINS LIT CLOCHE
    SAGUARO JOSUE TETE_JOSUE AGAVE FIGUIER
    TOMATIER PIMENTIER PLANT_GOMBO PLANT_ARACHIDE PLANT_PATATE
    MYRTILLIER CANNEBERGIER POMMES_BRANCHE PECANS_BRANCHE AVOCATS_BRANCHE MIKANS_BRANCHE
    PLANT_MANOOMIN KUZU KUZU_RACINE BARRAGE }

pub const BLOCS_END: B = BLOCS + NEUFS.len() as B;

/// Un objet d'un pays qui n'est pas un bloc.
pub struct Objet {
    pub pays: &'static str,
    pub mot: &'static str,
    pub nom: &'static str,
    /// La taille d'une pile.
    pub pile: u8,
    /// Faim et reserve rendues ; (0, 0) : il ne se mange pas.
    pub repas: (f32, f32),
    /// Nombre d'usages ; 0 : il ne s'use pas.
    pub usure: u16,
    /// Outil (`items::AXE`...) et niveau, s'il en est un.
    pub outil: Option<(u8, u8)>,
    /// Degats et vitesse d'attaque ; (0, 0) : ceux de la main.
    pub arme: (f32, f32),
    /// Secondes de combustion.
    pub feu: f32,
}

const fn objet(mot: &'static str, nom: &'static str) -> Objet {
    Objet { pays: "usa", mot, nom, pile: 64, repas: (0.0, 0.0), usure: 0, outil: None, arme: (0.0, 0.0), feu: 0.0 }
}

const fn mets(mot: &'static str, nom: &'static str, faim: f32, reserve: f32) -> Objet {
    Objet { repas: (faim, reserve), ..objet(mot, nom) }
}

const fn arme(mot: &'static str, nom: &'static str, usure: u16, degats: f32, vitesse: f32) -> Objet {
    Objet { pile: 1, usure, arme: (degats, vitesse), ..objet(mot, nom) }
}

/// Les objets, dans l'ordre de leurs numeros. On ajoute a la fin.
pub static OBJETS_NEUFS: &[Objet] = &[
    objet("turquoise", "Turquoise"),
    objet("borax", "Borax"),
    objet("sel", "Sel"),
    Objet { feu: 160.0, ..objet("petrole", "Pétrole brut") },
    objet("dollar", "Dollar d'argent"),
    objet("grains_de_mais", "Grains de maïs"),
    mets("epi_de_mais", "Épi de maïs", 1.0, 0.6),
    mets("haricots", "Haricots", 1.0, 0.6),
    objet("graines_de_courge", "Graines de courge"),
    mets("courge", "Courge", 2.0, 1.2),
    objet("grains_de_ble", "Grains de blé"),
    objet("gerbe_de_ble", "Gerbe de blé"),
    objet("graines_de_coton", "Graines de coton"),
    objet("coton", "Coton"),
    mets("graines_de_tournesol", "Graines de tournesol", 1.0, 0.6),
    mets("topinambour", "Topinambour", 1.0, 0.6),
    mets("pain", "Pain de froment", 5.0, 6.0),
    mets("mais_grille", "Maïs grillé", 5.0, 6.0),
    mets("topinambour_cuit", "Topinambour cuit", 5.0, 6.0),
    mets("courge_rotie", "Courge rôtie", 5.0, 6.0),
    Objet { pile: 1, ..mets("soupe_des_trois_soeurs", "Soupe des Trois Sœurs", 8.0, 9.6) },
    mets("pain_de_mais", "Pain de maïs", 5.0, 6.0),
    // Les betes (V8, V9).
    mets("boeuf_cru", "Bœuf cru", 3.0, 1.8),
    mets("boeuf_grille", "Bœuf grillé", 8.0, 12.8),
    mets("porc_cru", "Porc cru", 3.0, 1.8),
    mets("porc_grille", "Porc grillé", 8.0, 12.8),
    mets("dinde_crue", "Dinde crue", 2.0, 1.2),
    mets("dinde_rotie", "Dinde rôtie", 7.0, 9.6),
    mets("bison_cru", "Viande de bison", 3.0, 1.8),
    mets("bison_grille", "Bison grillé", 8.0, 12.8),
    objet("cuir_de_bison", "Cuir de bison"),
    // Les outils et les gestes (O6).
    Objet { pile: 1, usure: 64, ..objet("lasso", "Lasso") },
    Objet { pile: 1, usure: 128, ..objet("batee", "Batée") },
    Objet { pile: 1, usure: 500, outil: Some((crate::items::AXE, 2)), arme: (9.0, 0.9), ..objet("hache_de_bucheron", "Hache de bûcheron") },
    arme("tomahawk", "Tomahawk", 250, 7.0, 1.2),
    arme("couteau_de_chasse", "Couteau de chasse", 250, 4.0, 2.0),
    arme("harpon", "Harpon", 200, 7.0, 1.1),
    arme("batte", "Batte de hickory", 300, 5.0, 1.3),
    // Les recettes croisees (O10).
    Objet { pile: 1, ..objet("boussole_des_deux_rives", "Boussole des deux rives") },
    Objet { pile: 1, ..objet("atlas", "Atlas") },
    Objet { pile: 1, usure: 120, ..objet("sac_de_couchage", "Sac de couchage") },
    arme("batte_laquee", "Batte laquée", 900, 5.0, 1.3),
    Objet { pile: 16, ..objet("necessaire_de_soudure", "Nécessaire de soudure") },
    mets("pop_corn_au_soja", "Pop-corn au soja", 3.0, 2.4),
    mets("graisse_de_bison", "Pemmican", 6.0, 9.6),
    Objet { repas: (2.0, 0.4), ..objet("baies_de_canneberge", "Canneberges") },
    // Le desert (T7).
    mets("figue_de_barbarie", "Figue de Barbarie", 2.0, 1.2),
    objet("coeur_d_agave", "Cœur d'agave"),
    mets("agave_confit", "Agave confit", 5.0, 6.0),
    // Les vergers, les baies et les cultures du sud (V4, V5).
    mets("noix_de_pecan", "Noix de pécan", 2.0, 2.4),
    mets("avocat", "Avocat", 4.0, 4.8),
    mets("myrtilles", "Myrtilles", 2.0, 0.4),
    mets("tomate", "Tomate", 2.0, 1.2),
    mets("piment", "Piment", 1.0, 0.6),
    mets("gombo", "Gombo", 1.0, 0.6),
    mets("arachides", "Arachides", 2.0, 1.2),
    mets("patate_douce", "Patate douce", 1.0, 0.6),
    mets("patate_douce_rotie", "Patate douce rôtie", 5.0, 6.0),
    // Le manoomin et l'erable (V6), le mikan et le kuzu (V7).
    objet("manoomin", "Grains de manoomin"),
    Objet { pile: 16, ..mets("bol_de_manoomin", "Bol de manoomin", 6.0, 7.2) },
    Objet { pile: 1, ..objet("seau_de_seve", "Seau de sève d'érable") },
    Objet { pile: 16, ..mets("sirop_d_erable", "Sirop d'érable", 4.0, 1.6) },
    Objet { pays: "japon", ..mets("mikan", "Mikan", 3.0, 1.8) },
    Objet { pays: "japon", ..objet("graines_de_kuzu", "Graines de kuzu") },
    // Les plats.
    Objet { pile: 16, ..mets("gumbo", "Gumbo", 10.0, 12.0) },
    mets("guacamole", "Guacamole", 7.0, 8.4),
    mets("tarte_aux_pecans", "Tarte aux pécans", 8.0, 4.8),
    mets("tarte_aux_myrtilles", "Tarte aux myrtilles", 8.0, 4.8),
    mets("crepes_au_sirop", "Crêpes au sirop", 7.0, 8.4),
    // Les betes de la terre et de l'eau (V10 a V12).
    mets("gibier_cru", "Gibier cru", 3.0, 1.8),
    mets("gibier_grille", "Gibier grillé", 8.0, 12.8),
    mets("alligator_cru", "Alligator cru", 3.0, 1.8),
    mets("alligator_grille", "Alligator grillé", 7.0, 9.6),
    mets("homard_cru", "Homard cru", 2.0, 0.4),
    mets("homard_cuit", "Homard cuit", 8.0, 12.8),
    mets("crabe_cru", "Crabe cru", 2.0, 0.4),
    mets("crabe_cuit", "Crabe cuit", 6.0, 7.2),
    mets("poisson_chat", "Poisson-chat", 2.0, 0.4),
    mets("poisson_chat_grille", "Poisson-chat grillé", 6.0, 9.6),
    mets("achigan", "Achigan", 2.0, 0.4),
    mets("achigan_grille", "Achigan grillé", 6.0, 9.6),
    objet("pelage", "Pelage"),
    objet("sonnette_de_crotale", "Sonnette de crotale"),
];

suite! { OBJETS; TURQUOISE BORAX SEL PETROLE DOLLAR GRAINS_MAIS EPI_MAIS HARICOTS GRAINES_COURGE COURGE_FRUIT GRAINS_BLE GERBE_BLE GRAINES_COTON COTON_FIL GRAINES_TOURNESOL TOPINAMBOUR_TUBERCULE
    PAIN MAIS_GRILLE TOPINAMBOUR_CUIT COURGE_ROTIE SOUPE_TROIS_SOEURS PAIN_MAIS
    BOEUF_CRU BOEUF_GRILLE PORC_CRU PORC_GRILLE DINDE_CRUE DINDE_ROTIE BISON_CRU BISON_GRILLE CUIR_BISON
    LASSO BATEE HACHE_BUCHERON TOMAHAWK COUTEAU HARPON BATTE
    BOUSSOLE_RIVES ATLAS SAC_COUCHAGE BATTE_LAQUEE SOUDURE POP_CORN PEMMICAN BAIES_CANNEBERGE
    FIGUE_BARBARIE COEUR_AGAVE AGAVE_CONFIT
    NOIX_PECAN AVOCAT MYRTILLES TOMATE PIMENT GOMBO ARACHIDES PATATE_DOUCE PATATE_DOUCE_ROTIE
    MANOOMIN BOL_MANOOMIN SEAU_SEVE SIROP_ERABLE MIKAN GRAINES_KUZU
    GUMBO GUACAMOLE TARTE_PECANS TARTE_MYRTILLES CREPES
    GIBIER_CRU GIBIER_GRILLE ALLIGATOR_CRU ALLIGATOR_GRILLE HOMARD_CRU HOMARD_CUIT CRABE_CRU CRABE_CUIT POISSON_CHAT POISSON_CHAT_GRILLE ACHIGAN ACHIGAN_GRILLE FOURRURE SONNETTE }

pub const OBJETS_END: Id = OBJETS + OBJETS_NEUFS.len() as Id;

/// Les trois zones de blocs : leur debut et leur longueur.
const fn zones() -> [(B, u32); 3] {
    [(BOIS, crate::woods::NEUVES_END - BOIS), (PIERRES, crate::ishi::NEUVES_END - PIERRES), (BLOCS, BLOCS_END - BLOCS)]
}

/// Combien de places comptent les zones mises bout a bout (des places restent vides : une essence n'a pas 32 formes).
const PLACES: usize = {
    let z = zones();
    (z[0].1 + z[1].1 + z[2].1) as usize
};

/// La place d'un bloc de pays dans les tables mises bout a bout.
#[inline]
pub fn place(b: B) -> Option<usize> {
    const Z: [(B, u32); 3] = zones();
    if b < BOIS {
        None
    } else if b < PIERRES {
        (b - BOIS < Z[0].1).then_some((b - BOIS) as usize)
    } else if b < BLOCS {
        (b - PIERRES < Z[1].1).then_some((Z[0].1 + b - PIERRES) as usize)
    } else {
        (b - BLOCS < Z[2].1).then_some((Z[0].1 + Z[1].1 + b - BLOCS) as usize)
    }
}

/// Toutes les places, dans l'ordre de `place`.
pub fn places() -> impl Iterator<Item = B> {
    zones().into_iter().flat_map(|(a, n)| a..a + n)
}

/// Les blocs de pays qui existent.
pub fn blocs() -> impl Iterator<Item = B> {
    places().filter(|b| props(*b).is_some())
}

/// Un bloc que le jeu apporte avec un pays (pas celui d'un mod).
#[inline]
pub fn est_bloc(b: B) -> bool {
    place(b).is_some()
}

/// Un objet (ou une barque) que le jeu apporte avec un pays.
#[inline]
pub fn est_objet(id: Id) -> bool {
    id >= OBJETS && (id < OBJETS_END || barque(id).is_some() || ema(id).is_some())
}

/// La creature de pays d'un ema.
#[inline]
pub fn ema(id: Id) -> Option<crate::mobs::Espece> {
    let e = PAYS + id.checked_sub(EMAS)?;
    crate::usa::betes::fiche(e).map(|_| e)
}

#[inline]
pub fn objet_de(id: Id) -> Option<&'static Objet> {
    OBJETS_NEUFS.get(id.checked_sub(OBJETS)? as usize)
}

/// Tous les objets de pays qui ne sont pas des blocs, barques comprises.
pub fn objets() -> impl Iterator<Item = Id> {
    (OBJETS..OBJETS_END).chain(crate::woods::neuves().flat_map(|e| [barque_de(e, false), barque_de(e, true)])).chain(crate::usa::betes::toutes().map(|e| EMAS + e - PAYS))
}

/// La barque d'une essence d'un autre pays, et sa barque a malle.
pub fn barque_de(essence: crate::woods::Essence, malle: bool) -> Id {
    BARQUES + (essence - crate::woods::PREMIERE) * 2 + malle as Id
}

pub fn barque(id: Id) -> Option<(crate::woods::Essence, bool)> {
    let k = id.checked_sub(BARQUES).filter(|k| *k < EMAS - BARQUES)?;
    let e = crate::woods::PREMIERE + k / 2;
    crate::woods::neuve(e).map(|_| (e, k % 2 == 1))
}

/// Le bloc seul de ce numero.
#[inline]
pub fn neuf(b: B) -> Option<&'static Neuf> {
    NEUFS.get(b.checked_sub(BLOCS)? as usize)
}

pub fn genre(b: B) -> Option<Genre> {
    neuf(b).map(|n| n.genre)
}

/// Un nom fabrique, garde pour toujours : les fiches des pays se font une fois.
pub fn mot(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn fiches() -> &'static Vec<Option<Props>> {
    static T: std::sync::OnceLock<Vec<Option<Props>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let v: Vec<Option<Props>> = places().map(|b| crate::woods::fiche(b).or_else(|| crate::ishi::fiche(b)).or_else(|| neuf(b).map(|n| fiche(n)))).collect();
        debug_assert_eq!(v.len(), PLACES);
        v
    })
}

fn fiche(n: &Neuf) -> Props {
    let plante = matches!(n.genre, Genre::Plante | Genre::Haute | Genre::Seche | Genre::Pendante | Genre::Culture | Genre::Cactus | Genre::Baies | Genre::Fruit | Genre::Lacustre | Genre::Grimpante);
    Props {
        key: mot(format!("{}:{}", n.pays, n.mot)),
        hardness: n.durete,
        resistance: n.resistance,
        light: n.lumiere,
        tool: n.outil,
        tier: n.palier,
        needs_tool: n.besoin,
        flame: n.feu,
        replaceable: false,
        piston: if plante || matches!(n.genre, Genre::Lit | Genre::Cloche) { P_DETRUIT } else { P_NORMAL },
    }
}

/// La fiche d'un bloc de pays.
#[inline]
pub fn props(b: B) -> Option<&'static Props> {
    fiches().get(place(b)?)?.as_ref()
}

/// Le bloc de pays de ce nom stable.
pub fn par_mot(cle: &str) -> Option<B> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, B>> = std::sync::OnceLock::new();
    T.get_or_init(|| blocs().filter_map(|b| Some((props(b)?.key, b))).collect()).get(cle).copied()
}

/// Le bloc ou l'objet de pays de ce mot, son pays tu (« poste_marchand ») : pour les commandes.
pub fn par_mot_nu(mot: &str) -> Option<Id> {
    let sans = |c: &'static str| c.split_once(':').map_or(c, |x| x.1);
    blocs().find(|b| props(*b).is_some_and(|p| sans(p.key) == mot)).or_else(|| OBJETS_NEUFS.iter().position(|o| o.mot == mot).map(|k| OBJETS + k as Id))
}

/// L'objet de pays de ce nom stable (« usa:turquoise »).
pub fn objet_par_mot(cle: &str) -> Option<Id> {
    OBJETS_NEUFS.iter().position(|o| cle.strip_prefix(o.pays).and_then(|r| r.strip_prefix(':')) == Some(o.mot)).map(|k| OBJETS + k as Id)
}

/// La forme d'un bloc seul.
pub fn forme(b: B) -> Option<Shape> {
    neuf(b).map(|n| match n.genre {
        Genre::Cube | Genre::Sable | Genre::Terre | Genre::Poste => Shape::Cube,
        Genre::Cactus => Shape::Model,
        Genre::Grimpante => Shape::Vine,
        Genre::Lit => Shape::Bed,
        Genre::Cloche => Shape::Pod,
        _ => Shape::Cross,
    })
}

/// Une plante de deux blocs.
pub fn haute(b: B) -> bool {
    genre(b) == Some(Genre::Haute)
}

/// Une fleur ou une herbe d'un pays (pas une culture).
pub fn plante_de(b: B) -> bool {
    matches!(genre(b), Some(Genre::Plante | Genre::Haute | Genre::Seche | Genre::Pendante))
}

/// Un cactus en colonne.
pub fn cactus_de(b: B) -> bool {
    genre(b) == Some(Genre::Cactus)
}

/// Un buisson, un fruit ou une plante d'eau, de quatre ages.
pub fn agee(b: B) -> bool {
    matches!(genre(b), Some(Genre::Baies | Genre::Fruit | Genre::Lacustre))
}

/// Une liane d'un pays.
pub fn liane_de(b: B) -> bool {
    genre(b) == Some(Genre::Grimpante)
}

pub fn culture_de(b: B) -> bool {
    genre(b) == Some(Genre::Culture)
}

pub fn tombe(b: B) -> bool {
    genre(b) == Some(Genre::Sable)
}

pub fn terre(b: B) -> bool {
    genre(b) == Some(Genre::Terre)
}

/// Un lit d'un pays.
pub fn lit_de(b: B) -> bool {
    genre(b) == Some(Genre::Lit)
}

pub fn poste_de(b: B) -> bool {
    genre(b) == Some(Genre::Poste)
}

/// La texture d'une face d'un bloc seul.
pub fn tile(b: B, m: u8, f: usize) -> Option<Tile> {
    let n = neuf(b)?;
    let base = T_BLOCS + (b - BLOCS) * 16;
    let haut = (m & crate::flowers::UPPER != 0) as Tile;
    Some(base + match n.genre {
        Genre::Haute => haut,
        Genre::Baies | Genre::Fruit | Genre::Lacustre => (m & 3) as Tile,
        // Le mais grandit sur deux blocs : huit dessins en bas, huit en haut.
        Genre::Culture => (m & 7) as Tile + if n.textures > 8 { haut * 8 } else { 0 },
        Genre::Poste => {
            let face = crate::signal::DIRS4[(m & 3) as usize];
            let cote = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]][f.min(5)];
            match f {
                2 => 0,
                3 => 2,
                _ if cote == face => 3,
                _ => 1,
            }
        }
        // Le lit : la courtepointe, le bois, l'icone. La cloche : ses flancs, son dessus, l'icone.
        Genre::Lit => 0,
        Genre::Cloche => matches!(f, 2 | 3) as Tile,
        _ => match (n.textures, f) {
            (1, _) | (_, 2) => 0,
            (2, 3) => 0,
            (_, 3) => 2,
            _ => 1,
        },
    })
}

/// L'image d'un objet de pays.
pub fn icone(id: Id) -> Option<Tile> {
    if ema(id).is_some() {
        return Some(crate::blocks::t::EMA_ICON);
    }
    if id >= BARQUES {
        return barque(id).map(|_| T_BARQUES + id - BARQUES);
    }
    if matches!(genre(id), Some(Genre::Lit | Genre::Cloche)) {
        return Some(T_BLOCS + (id - BLOCS) * 16 + 2);
    }
    // Un buisson se montre mur.
    if agee(id) {
        return Some(T_BLOCS + (id - BLOCS) * 16 + 3);
    }
    objet_de(id).map(|_| T_OBJETS + id - OBJETS)
}

/// Le nom affiche d'un bloc ou d'un objet de pays.
pub fn nom(id: Id) -> Option<String> {
    if let Some((e, malle)) = barque(id) {
        let bois = crate::woods::essence_name(e);
        let de = if bois.starts_with(['a', 'e', 'i', 'o', 'u', 'é']) { "d'" } else { "de " };
        return Some(format!("Barque {de}{bois}{}", if malle { " à malle" } else { "" }));
    }
    objet_de(id).map(|o| o.nom).or_else(|| neuf(id).map(|n| n.nom)).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les constantes suivent les tables, et rien ne se recouvre.
    #[test]
    fn les_tables_et_les_numeros_s_accordent() {
        assert_eq!((neuf(CLOCHE).unwrap().mot, neuf(PLANT_MANOOMIN).unwrap().mot, neuf(BARRAGE).unwrap().mot, BARRAGE + 1), ("cloche", "plant_de_manoomin", "barrage_de_castor", BLOCS_END));
        assert_eq!((objet_de(BAIES_CANNEBERGE).unwrap().mot, objet_de(GUMBO).unwrap().mot, objet_de(SONNETTE).unwrap().mot, SONNETTE + 1), ("baies_de_canneberge", "gumbo", "sonnette_de_crotale", OBJETS_END));
        assert!(places().enumerate().all(|(k, b)| place(b) == Some(k)));
        assert!(place(PAYS).is_none() && place(BLOCS_END).is_none() && place(crate::woods::NEUVES_END).is_none());
        let mots: std::collections::HashSet<_> = blocs().map(|b| props(b).unwrap().key).collect();
        assert_eq!(mots.len(), blocs().count());
        assert!(blocs().all(|b| par_mot(props(b).unwrap().key) == Some(b) && !crate::items::name(b).is_empty()));
        assert!(objets().all(|o| !crate::items::name(o).is_empty() && icone(o).is_some() && crate::props::props(o).is_none()));
    }
}
