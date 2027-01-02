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
/// Les ema d'invocation des creatures de pays, dans l'ordre de `betes`.
pub const EMAS: Id = PAYS + 0x50_0000;
/// Les elements du tableau periodique (`planete::elements`) et tous les mineraux de la Terre (`planete::mineraux`).
pub const ELEMENTS: Id = PAYS + 0x60_0000;
pub const MINERAUX: Id = PAYS + 0x70_0000;

/// Les textures : seize par essence, quatre par famille de pierre, seize par bloc, une par objet.
pub const T_BOIS: Tile = PAYS + 0x1_0000;
pub const T_PIERRES: Tile = PAYS + 0x10_0000;
pub const T_BLOCS: Tile = PAYS + 0x20_0000;
pub const T_OBJETS: Tile = PAYS + 0x30_0000;
pub const T_BARQUES: Tile = PAYS + 0x40_0000;
pub const T_ELEMENTS: Tile = PAYS + 0x60_0000;
pub const T_MINERAUX: Tile = PAYS + 0x70_0000;
/// Les dessins de la science : une matiere par tuile (`science::matieres`), puis ceux des blocs du courant.
pub const T_SCIENCE: Tile = PAYS + 0x80_0000;
pub const S_SPIRES: Tile = 192;
pub const S_SPIRES_DEBOUT: Tile = 193;
pub const S_POLE: Tile = 194;
pub const S_PIECE: Tile = 195;
pub const S_BATTERIE: Tile = 196;
pub const S_PLUS: Tile = 197;
pub const S_MOINS: Tile = 198;
/// Le dessus d'un relais : au repos, colle ; puis celui a contact de repos.
pub const S_RELAIS: Tile = 199;
pub const S_SOLAIRE: Tile = 203;
pub const S_SOLAIRE_BORD: Tile = 204;
pub const S_FIL: Tile = 205;
/// Une loupe de metal, en gris clair : l'icone la teinte (`lots`).
pub const S_LOUPE: Tile = 206;
/// Une plaquette gravee, une vitre gravee, une carte et ses pistes.
pub const S_PUCE: Tile = 207;
pub const S_VITRE: Tile = 208;
pub const S_CARTE: Tile = 209;
/// Un grain blanc, sans bord : ce qui est fait d'un objet entier prend sa couleur par-dessus.
pub const S_NEUTRE: Tile = 210;
/// Des branches nues, en gris clair : l'hiver, chaque arbre les teint de son ecorce (`planete::feuillage`).
pub const S_RAMURE: Tile = 211;
/// L'icone de chaque plan de piece connu, dans l'ordre ou le client les a appris.
pub const T_PLANS: Tile = PAYS + 0x90_0000;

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
    /// Un meuble, tourne vers soi : ses petites boites sont dans `usa::meubles`.
    Meuble,
    /// Une machine : un four d'un autre usage (`usa::machines`), et sa meta (`ro::meta`).
    Machine,
    /// Une cloison mince qui se relie a ses voisines : un vitrail, une grille, du barbele.
    Vitre,
    /// Une cloture a poteaux et traverses.
    Cloture,
    /// Une piece libre : sa forme est celle de son plan (voir `science`).
    Piece,
    /// A plat sur le sol, reliee a ses pareilles.
    Plate,
    /// Ce qui coule : comme l'eau, sa meta dit combien il y en a (voir `liquide`).
    Liquide,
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

/// Un meuble : `textures`, les dessins qui lui sont propres.
const fn meuble(mot: &'static str, nom: &'static str, textures: u8) -> Neuf {
    Neuf { genre: Genre::Meuble, textures, ..cube(mot, nom, 1.5, T_HACHE) }
}

const fn fer(mot: &'static str, nom: &'static str, textures: u8) -> Neuf {
    Neuf { outil: T_PIOCHE, durete: 2.5, resistance: 4.0, ..meuble(mot, nom, textures) }
}

const fn machine(mot: &'static str, nom: &'static str, textures: u8) -> Neuf {
    Neuf { genre: Genre::Machine, ..fer(mot, nom, textures) }
}

const fn vitre(mot: &'static str, nom: &'static str, outil: u8) -> Neuf {
    Neuf { genre: Genre::Vitre, ..cube(mot, nom, 0.8, outil) }
}

/// Un bloc de la Suisse : le meme, sous son pays.
const fn suisse(n: Neuf) -> Neuf {
    Neuf { pays: "suisse", ..n }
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
    // La maison (O3).
    meuble("fauteuil_a_bascule", "Fauteuil à bascule", 0),
    meuble("tabouret", "Tabouret de comptoir", 0),
    meuble("chaise", "Chaise de cuisine", 0),
    meuble("banc", "Banc", 0),
    meuble("table_de_ferme", "Table de ferme", 0),
    meuble("plan_de_cuisine", "Plan de cuisine", 0),
    meuble("horloge_haute", "Horloge haute", 2),
    fer("baignoire", "Baignoire à pieds", 1),
    Neuf { lumiere: 14, ..fer("lampe_a_petrole", "Lampe à pétrole", 1) },
    // La campagne (O3).
    meuble("boite_aux_lettres", "Boîte aux lettres", 1),
    fer("girouette", "Girouette", 1),
    meuble("abreuvoir", "Abreuvoir", 1),
    fer("pompe_a_eau", "Pompe à eau", 0),
    meuble("epouvantail", "Épouvantail", 1),
    meuble("roue_de_chariot", "Roue de chariot", 1),
    Neuf { genre: Genre::Cloture, feu: (5, 20), ..cube("cloture_de_ranch", "Clôture de ranch", 2.0, T_HACHE) },
    vitre("barbele", "Barbelé", T_PIOCHE),
    // La ville (O4).
    Neuf { textures: 1, ..roche("chrome", "Chrome", 3.0, 6.0, 1) },
    Neuf { textures: 1, ..roche("fonte_ouvragee", "Fonte ouvragée", 3.0, 6.0, 1) },
    Neuf { textures: 1, ..roche("frise_art_deco", "Frise art déco", 2.0, 4.0, 1) },
    roche("bitume", "Bitume", 1.5, 4.0, 0),
    Neuf { lumiere: 13, ..roche("enseigne_rouge", "Enseigne lumineuse rouge", 1.0, 1.0, 0) },
    Neuf { lumiere: 13, ..roche("enseigne_bleue", "Enseigne lumineuse bleue", 1.0, 1.0, 0) },
    Neuf { lumiere: 13, ..roche("enseigne_doree", "Enseigne lumineuse dorée", 1.0, 1.0, 0) },
    vitre("grille_de_fonte", "Grille de balcon", T_PIOCHE),
    vitre("vitrail_rose", "Vitrail rose", T_AUCUN),
    vitre("vitrail_bleu", "Vitrail bleu", T_AUCUN),
    vitre("vitrail_dore", "Vitrail doré", T_AUCUN),
    Neuf { lumiere: 15, ..fer("reverbere", "Réverbère de fonte", 1) },
    Neuf { lumiere: 15, ..fer("plafonnier", "Plafonnier art déco", 1) },
    fer("bouche_d_incendie", "Bouche d'incendie", 0),
    // Les postes du pecheur, du musicien et du cheminot (H6, H11).
    meuble("poste_pecheur", "Casier à homards", 1),
    meuble("poste_musicien", "Piano droit", 2),
    fer("poste_cheminot", "Signal de voie", 1),
    // Les machines (O5) et les gestes de la cuisine (O8).
    machine("presse_a_pommes", "Presse à pommes", 1),
    machine("evaporateur", "Évaporateur à sirop", 3),
    machine("moulin_a_mais", "Moulin à maïs", 0),
    machine("fumoir", "Fumoir à barbecue", 2),
    machine("friteuse", "Bassine à frire", 3),
    machine("sechoir", "Claie à sécher", 2),
    machine("machine_a_coudre", "Machine à coudre", 0),
    machine("derrick", "Derrick", 1),
    // Les fetes et les jeux (H14, H15, O8).
    meuble("festin", "Dinde de fête", 1),
    meuble("base_de_baseball", "Base de baseball", 0),
    fer("coupe", "Coupe du comté", 0),
    // Les donjons et les rares (H10, V17).
    Neuf { textures: 3, ..roche("ascenseur", "Cabine d'ascenseur", 3.0, 6.0, 1) },
    Neuf { durete: 0.0, resistance: 0.0, outil: T_AUCUN, ..meuble("empreinte", "Empreinte géante", 1) },
    // Les recettes croisees (O11, O12).
    meuble("telegraphe_des_portails", "Télégraphe des portails", 2),
    meuble("malle_jumelle", "Malle jumelle", 2),
    Neuf { textures: 1, ..roche("email_blanc", "Émail shippō blanc", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_orange", "Émail shippō orange", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_magenta", "Émail shippō magenta", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_bleu_clair", "Émail shippō bleu clair", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_jaune", "Émail shippō jaune", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_vert_clair", "Émail shippō vert clair", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_rose", "Émail shippō rose", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_gris", "Émail shippō gris", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_gris_clair", "Émail shippō gris clair", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_cyan", "Émail shippō cyan", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_violet", "Émail shippō violet", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_bleu", "Émail shippō bleu", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_brun", "Émail shippō brun", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_vert", "Émail shippō vert", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_rouge", "Émail shippō rouge", 2.0, 6.0, 0) },
    Neuf { textures: 1, ..roche("email_noir", "Émail shippō noir", 2.0, 6.0, 0) },
    meuble("shoji_de_verre", "Shōji de verre", 1),
    meuble("panneau_de_serre", "Panneau de serre", 1),
    meuble("vase_a_la_turquoise", "Vase réparé à la turquoise", 2),
    meuble("bain_de_bois", "Bain de bois", 2),
    Neuf { lumiere: 15, ..fer("lampe_tempete", "Lampe-tempête", 1) },
    Neuf { feu: (30, 60), durete: 0.4, outil: T_AUCUN, ..meuble("courtepointe_asanoha", "Courtepointe asanoha", 16) },
    meuble("boite_a_musique", "Boîte à musique", 2),
    meuble("table_de_billes", "Table de billes", 2),
    meuble("cerf_volant_d_orage", "Cerf-volant d'orage", 1),
    // La Suisse : les minerais et les cristaux (A5).
    ch(roche("fente_a_cristaux", "Fente à cristaux", 3.0, 3.0, 2)),
    ch(roche("fente_a_quartz_fume", "Fente à quartz fumé", 3.0, 3.0, 2)),
    ch(roche("fente_a_fluorite", "Fente à fluorite rose", 3.0, 3.0, 2)),
    ch(roche("sel_gemme", "Sel gemme", 1.5, 1.5, 1)),
    ch(roche("roche_asphaltique", "Roche asphaltique", 1.5, 2.0, 1)),
    ch(roche("or_de_filon", "Or de filon", 3.0, 3.0, 2)),
    ch(Neuf { lumiere: 4, ..roche("bloc_de_cristal_de_roche", "Bloc de cristal de roche", 1.5, 1.5, 0) }),
    // Les postes des metiers de la Suisse (G2).
    ch(poste("banc_de_traite", "Banc de traite", 2.0, T_HACHE)),
    ch(poste("pressoir_a_vin", "Pressoir à vin", 2.5, T_HACHE)),
    ch(poste("bureau_des_guides", "Bureau des guides", 2.5, T_HACHE)),
    ch(poste("etau_a_cristaux", "Étau à cristaux", 3.0, T_PIOCHE)),
    ch(machine("conche", "Conche à chocolat", 4)),
    ch(poste("four_a_pain", "Four à pain", 3.0, T_PIOCHE)),
    ch(poste("etabli_a_gouges", "Établi à gouges", 2.5, T_HACHE)),
    ch(poste("metier_a_broder", "Métier à broder", 2.0, T_HACHE)),
    ch(poste("chevalet_de_forestier", "Chevalet de forestier", 2.0, T_HACHE)),
    ch(poste("guichet_postal", "Guichet postal", 2.5, T_HACHE)),
    ch(poste("reception_d_hotel", "Réception d'hôtel", 2.5, T_HACHE)),
    // La Suisse, etape 2 : les cultures des champs (lot B1 de son plan).
    suisse(culture("pommes_de_terre", "Pommes de terre")),
    suisse(culture("seigle", "Seigle")),
    suisse(culture("orge", "Orge")),
    suisse(culture("epeautre", "Épeautre")),
    suisse(culture("lin", "Lin")),
    suisse(culture("choux", "Choux")),
    suisse(culture("poireaux", "Poireaux")),
    suisse(culture("oignons", "Oignons")),
    suisse(culture("betteraves", "Betteraves")),
    // Le fromage (M5) : le chaudron chauffe, la presse serre, la cave affine. Une meule posee est sa propre texture
    // a chaque age (voir `suisse::fromage`).
    suisse(machine("chaudron_de_cuivre", "Chaudron de cuivre", 3)),
    suisse(machine("presse_a_fromage", "Presse à fromage", 2)),
    suisse(meuble("etagere_de_cave", "Étagère de cave", 1)),
    suisse(Neuf { durete: 0.5, outil: T_AUCUN, ..meuble("pate_molle", "Pâte molle fraîche", 5) }),
    suisse(Neuf { durete: 0.5, outil: T_AUCUN, ..meuble("fromage_a_racler", "Fromage à racler frais", 5) }),
    suisse(Neuf { durete: 0.5, outil: T_AUCUN, ..meuble("meule_d_alpage", "Meule d'alpage fraîche", 5) }),
    // La Suisse, l'horlogerie (M6) : l'etabli ou l'on monte les montres, l'horloge de clocher, l'automate. Tournes vers
    // celui qui les pose ; l'automate a un cinquieme dessin, son geste.
    suisse(poste("etabli_d_horloger", "Établi d'horloger", 2.5, T_HACHE)),
    suisse(Neuf { resistance: 6.0, palier: 1, besoin: true, ..poste("horloge_de_clocher", "Horloge de clocher", 3.0, T_PIOCHE) }),
    suisse(Neuf { textures: 5, ..poste("automate_a_figure", "Automate à figure", 1.5, T_HACHE) }),
    // La borne (B11) : posee, elle calme le porteur de borne.
    suisse(Neuf { textures: 2, ..roche("borne", "Borne", 2.0, 6.0, 0) }),
    // Les recettes croisees de la Suisse (M14) : la lanterne de neige, la boite a secret, l'horloge de gare.
    suisse(Neuf { lumiere: 15, ..vitre("lanterne_de_neige", "Lanterne de neige", T_AUCUN) }),
    suisse(cube("boite_a_secret", "Boîte à secret", 1.5, T_HACHE)),
    suisse(Neuf { resistance: 6.0, palier: 1, besoin: true, ..poste("horloge_de_gare", "Horloge de gare", 3.0, T_PIOCHE) }),
    // Etape 3, avalanches et ski (A13) : le ratelier paravalanche, que la coulee ne passe pas.
    suisse(Neuf { genre: Genre::Cloture, feu: (5, 20), ..cube("ratelier_paravalanche", "Râtelier paravalanche", 2.5, T_HACHE) }),
    // Etape 3, alpage : la vigne, le safran, la gentiane et les fruits des vergers (B2), le bisse (B2), le foin (B3).
    suisse(culture("vigne", "Vigne")),
    suisse(culture("crocus_a_safran", "Crocus à safran")),
    suisse(culture("gentiane_jaune", "Gentiane jaune")),
    suisse(baies("cerises_au_verger", "Cerises sur la branche", Genre::Fruit)),
    suisse(baies("abricots_au_verger", "Abricots sur la branche", Genre::Fruit)),
    suisse(baies("noix_au_verger", "Noix sur la branche", Genre::Fruit)),
    suisse(baies("chataignes_au_verger", "Châtaignes sur la branche", Genre::Fruit)),
    suisse(Neuf { feu: (5, 20), ..meuble("bisse", "Bisse", 1) }),
    suisse(Neuf { durete: 0.1, outil: T_AUCUN, feu: (60, 100), ..meuble("andain", "Andain d'herbe fauchée", 1) }),
    suisse(Neuf { durete: 0.1, outil: T_AUCUN, feu: (60, 100), ..meuble("andain_de_foin_sec", "Andain de foin sec", 1) }),
    suisse(Neuf { textures: 2, feu: (60, 20), ..cube("botte_de_foin", "Botte de foin", 0.5, T_AUCUN) }),
    // Etape 3, eaux et glaces (A7, A10) : la glace bleue du coeur des glaciers, qui fond au chaud ; le pont de neige
    // jete sur une crevasse, qui cede sous le pied (`suisse::glaciers`) ; les fleurs des etages et le palmier des
    // jardins du Tessin (`suisse::plantes`).
    suisse(Neuf { resistance: 2.8, ..roche("glace_bleue_de_glacier", "Glace bleue de glacier", 2.8, 2.8, 0) }),
    suisse(Neuf { besoin: false, ..cube("pont_de_neige", "Pont de neige", 0.2, T_PELLE) }),
    suisse(plante("edelweiss", "Edelweiss", Genre::Seche)),
    suisse(plante("gentiane_bleue", "Gentiane bleue", Genre::Plante)),
    suisse(plante("narcisse", "Narcisse", Genre::Plante)),
    suisse(Neuf { textures: 2, ..plante("palmier_du_tessin", "Palmier du Tessin", Genre::Haute) }),
    // Etape 4, la maison et la campagne (M3) : le poele a catelles chauffe la piece ; ses catelles se posent aussi seules.
    suisse(machine("poele_a_catelles", "Poêle à catelles", 3)),
    suisse(roche("catelles_vertes", "Catelles vertes", 1.5, 6.0, 0)),
    suisse(meuble("banc_de_coin", "Banc de coin", 0)),
    suisse(meuble("berceau_sculpte", "Berceau sculpté", 1)),
    suisse(meuble("volet_peint", "Volet peint", 1)),
    suisse(meuble("jardiniere_de_geraniums", "Jardinière de géraniums", 1)),
    suisse(meuble("bassin_de_tronc", "Bassin de tronc", 1)),
    suisse(Neuf { resistance: 6.0, ..meuble("pilotis_a_disque", "Pilotis à disque de pierre", 0) }),
    suisse(meuble("vaisselier", "Vaisselier", 1)),
    suisse(fer("boille_a_lait", "Boille à lait", 0)),
    // La ville et l'hotel vers 1900 (M4).
    suisse(Neuf { lumiere: 15, ..fer("lustre_de_cristal", "Lustre de cristal", 1) }),
    suisse(vitre("balcon_de_fer", "Balcon de fer forgé", T_PIOCHE)),
    suisse(vitre("vitrail_alpestre", "Vitrail alpestre", T_AUCUN)),
    suisse(fer("bitte_d_amarrage", "Bitte d'amarrage", 0)),
    suisse(fer("voie_de_tram", "Voie de tram", 0)),
    suisse(fer("mat_de_tram", "Mât de tram", 0)),
    suisse(meuble("miroir_dore", "Miroir doré", 1)),
    suisse(meuble("fauteuil_de_velours", "Fauteuil de velours", 0)),
    suisse(meuble("gueridon", "Guéridon de marbre", 0)),
    suisse(fer("telescope_de_terrasse", "Télescope de terrasse", 0)),
    suisse(meuble("malles_de_voyage", "Malles de voyage", 1)),
    // Le chocolat (M7), la fondue et la raclette (M11).
    suisse(machine("torrefacteur", "Torréfacteur", 2)),
    suisse(machine("broyeur_a_cacao", "Broyeur à cacao", 1)),
    suisse(meuble("caquelon_a_fondue", "Caquelon à fondue", 2)),
    suisse(meuble("demi_meule_au_feu", "Demi-meule à racler", 2)),
    // La vie ensemble, les fetes et les jeux (G8 a G13), les cables (M10).
    suisse(meuble("tableau_des_heures", "Tableau des heures", 1)),
    suisse(fer("tete_de_pylone", "Tête de pylône", 0)),
    suisse(meuble("table_de_jass", "Table de jass", 1)),
    suisse(Neuf { lumiere: 14, durete: 0.2, outil: T_AUCUN, ..meuble("lampion", "Lampion de papier", 1) }),
    suisse(meuble("poteau_a_la_pomme", "Poteau à la pomme", 1)),
    suisse(meuble("rampe_de_hornuss", "Rampe de hornuss", 0)),
    // Etape 5 : les objets a deux et trois pays (M15), les donjons (G16).
    suisse(Neuf { lumiere: 5, ..meuble("table_a_caquelon", "Table à caquelon", 2) }),
    suisse(meuble("paravent_grave", "Paravent gravé", 16)),
    suisse(Neuf { lumiere: 4, durete: 0.4, outil: T_AUCUN, ..meuble("jardin_de_poche", "Jardin de poche", 2) }),
    suisse(Neuf { lumiere: 9, ..fer("planetaire", "Planétaire", 2) }),
    suisse(meuble("poste_des_trois_mondes", "Poste des trois mondes", 2)),
    suisse(Neuf { lumiere: 10, durete: 0.8, outil: T_AUCUN, ..meuble("vitrail_des_heures", "Vitrail des heures", 8) }),
    suisse(meuble("banquet_des_trois_tables", "Banquet des trois tables", 2)),
    suisse(meuble("tablier_suspendu", "Tablier de pont suspendu", 1)),
    suisse(fer("grande_horloge", "Grande horloge de manufacture", 2)),
    // Les richesses du sous-sol de la vraie Terre (docs/plan-terre/08-richesses-et-vie.md).
    globe(roche("minerai_argent", "Minerai d'argent", 3.0, 3.0, 2)),
    globe(roche("minerai_etain", "Minerai d'étain", 3.0, 3.0, 1)),
    globe(roche("minerai_plomb", "Minerai de plomb", 3.0, 3.0, 1)),
    globe(roche("minerai_zinc", "Minerai de zinc", 3.0, 3.0, 1)),
    globe(roche("minerai_nickel", "Minerai de nickel", 3.0, 3.0, 1)),
    globe(roche("minerai_cobalt", "Minerai de cobalt", 3.0, 3.0, 2)),
    globe(roche("minerai_chrome", "Minerai de chrome", 3.0, 3.0, 2)),
    globe(roche("minerai_platine", "Minerai de platine", 3.0, 3.0, 2)),
    globe(roche("minerai_titane", "Minerai de titane", 3.0, 3.0, 2)),
    globe(roche("minerai_tungstene", "Minerai de tungstène", 3.0, 3.0, 2)),
    globe(roche("minerai_molybdene", "Minerai de molybdène", 3.0, 3.0, 2)),
    globe(roche("minerai_manganese", "Minerai de manganèse", 3.0, 3.0, 1)),
    globe(roche("minerai_vanadium", "Minerai de vanadium", 3.0, 3.0, 2)),
    globe(roche("minerai_niobium", "Minerai de niobium", 3.0, 3.0, 2)),
    globe(roche("minerai_tantale", "Minerai de tantale", 3.0, 3.0, 2)),
    globe(roche("minerai_antimoine", "Minerai d'antimoine", 3.0, 3.0, 1)),
    globe(roche("minerai_lithium", "Minerai de lithium", 3.0, 3.0, 1)),
    globe(roche("minerai_uranium", "Minerai d'uranium", 3.0, 3.0, 2)),
    globe(roche("minerai_terres_rares", "Minerai de terres rares", 3.0, 3.0, 2)),
    globe(roche("bauxite", "Bauxite", 2.0, 2.0, 1)),
    globe(roche("couche_phosphate", "Couche de phosphate", 1.5, 1.5, 1)),
    globe(roche("couche_potasse", "Couche de potasse", 1.5, 1.5, 1)),
    globe(roche("minerai_soufre", "Minerai de soufre", 3.0, 3.0, 1)),
    globe(roche("minerai_graphite", "Minerai de graphite", 3.0, 3.0, 1)),
    globe(roche("minerai_spath_fluor", "Filon de spath fluor", 3.0, 3.0, 1)),
    globe(roche("minerai_barytine", "Minerai de barytine", 3.0, 3.0, 1)),
    globe(roche("minerai_magnesite", "Minerai de magnésite", 3.0, 3.0, 1)),
    globe(roche("minerai_mica", "Minerai de mica", 3.0, 3.0, 1)),
    globe(roche("couche_talc", "Couche de talc", 1.5, 1.5, 1)),
    globe(roche("couche_kaolin", "Couche de kaolin", 1.5, 1.5, 1)),
    globe(roche("minerai_amiante", "Minerai d'amiante", 3.0, 3.0, 1)),
    globe(roche("minerai_zircon", "Minerai de zircon", 3.0, 3.0, 2)),
    globe(roche("minerai_beryl", "Minerai de béryl", 3.0, 3.0, 2)),
    globe(roche("minerai_cinabre", "Minerai de cinabre", 3.0, 3.0, 2)),
    globe(roche("gangue_emeraude", "Gangue d'émeraude", 3.0, 3.0, 2)),
    globe(roche("gangue_rubis", "Gangue de rubis", 3.0, 3.0, 2)),
    globe(roche("gangue_saphir", "Gangue de saphir", 3.0, 3.0, 2)),
    globe(roche("gangue_opale", "Gangue d'opale", 3.0, 3.0, 2)),
    globe(roche("gangue_jade", "Gangue de jade", 3.0, 3.0, 2)),
    globe(roche("gangue_amethyste", "Gangue d'améthyste", 3.0, 3.0, 2)),
    globe(roche("gangue_topaze", "Gangue de topaze", 3.0, 3.0, 2)),
    globe(roche("gangue_grenat", "Gangue de grenat", 3.0, 3.0, 2)),
    globe(roche("gres_petrolifere", "Grès pétrolifère", 1.2, 1.2, 0)),
    globe(roche("gres_gazier", "Grès gazier", 1.2, 1.2, 0)),
    globe(cube("sable_bitumineux", "Sable bitumineux", 0.7, T_PELLE)),
    globe(roche("schiste_bitumineux", "Schiste bitumineux", 1.5, 1.5, 0)),
    globe(cube("hydrate_de_methane", "Hydrate de méthane", 0.6, T_PIOCHE)),
    globe(roche("bloc_argent", "Bloc d'argent", 5.0, 6.0, 1)),
    globe(roche("bloc_etain", "Bloc d'étain", 5.0, 6.0, 1)),
    globe(roche("bloc_plomb", "Bloc de plomb", 5.0, 6.0, 1)),
    globe(roche("bloc_zinc", "Bloc de zinc", 5.0, 6.0, 1)),
    globe(roche("bloc_nickel", "Bloc de nickel", 5.0, 6.0, 1)),
    globe(roche("bloc_cobalt", "Bloc de cobalt", 5.0, 6.0, 1)),
    globe(roche("bloc_chrome", "Bloc de chrome", 5.0, 6.0, 1)),
    globe(roche("bloc_platine", "Bloc de platine", 5.0, 6.0, 1)),
    globe(roche("bloc_titane", "Bloc de titane", 5.0, 6.0, 1)),
    globe(roche("bloc_aluminium", "Bloc d'aluminium", 5.0, 6.0, 1)),
    globe(roche("bloc_tungstene", "Bloc de tungstène", 5.0, 6.0, 1)),
    globe(roche("bloc_molybdene", "Bloc de molybdène", 5.0, 6.0, 1)),
    globe(roche("bloc_manganese", "Bloc de manganèse", 5.0, 6.0, 1)),
    globe(roche("bloc_vanadium", "Bloc de vanadium", 5.0, 6.0, 1)),
    globe(roche("bloc_niobium", "Bloc de niobium", 5.0, 6.0, 1)),
    globe(roche("bloc_tantale", "Bloc de tantale", 5.0, 6.0, 1)),
    globe(roche("bloc_antimoine", "Bloc d'antimoine", 5.0, 6.0, 1)),
    globe(roche("bloc_lithium", "Bloc de lithium", 5.0, 6.0, 1)),
    globe(roche("bloc_uranium", "Bloc d'uranium", 5.0, 6.0, 1)),
    globe(roche("bloc_terres_rares", "Bloc d'alliage de terres rares", 5.0, 6.0, 1)),
    globe(roche("bloc_emeraude", "Bloc d'émeraude", 5.0, 6.0, 2)),
    globe(roche("bloc_rubis", "Bloc de rubis", 5.0, 6.0, 2)),
    globe(roche("bloc_saphir", "Bloc de saphir", 5.0, 6.0, 2)),
    globe(roche("bloc_opale", "Bloc d'opale", 5.0, 6.0, 2)),
    globe(roche("bloc_jade", "Bloc de jade", 5.0, 6.0, 2)),
    globe(roche("bloc_amethyste", "Bloc d'améthyste", 5.0, 6.0, 2)),
    globe(roche("bloc_topaze", "Bloc de topaze", 5.0, 6.0, 2)),
    globe(roche("bloc_grenat", "Bloc de grenat", 5.0, 6.0, 2)),
    // Les plantes de la vraie Terre.
    globe(plante("coquelicot", "Coquelicot", Genre::Plante)),
    globe(plante("bleuet", "Bleuet", Genre::Plante)),
    globe(plante("marguerite", "Grande marguerite", Genre::Plante)),
    globe(plante("trefle", "Trèfle des prés", Genre::Plante)),
    globe(plante("bouton_d_or", "Bouton-d'or", Genre::Plante)),
    globe(plante("bruyere", "Bruyère", Genre::Seche)),
    globe(plante("ajonc", "Ajonc", Genre::Seche)),
    globe(plante("lavande", "Lavande", Genre::Seche)),
    globe(plante("ciste", "Ciste", Genre::Seche)),
    globe(plante("sauge", "Sauge sauvage", Genre::Seche)),
    globe(plante("digitale", "Digitale", Genre::Plante)),
    globe(plante("epilobe", "Épilobe", Genre::Plante)),
    globe(plante("primevere", "Primevère", Genre::Plante)),
    globe(plante("violette", "Violette", Genre::Plante)),
    globe(plante("anemone", "Anémone des bois", Genre::Plante)),
    globe(plante("tulipe_sauvage", "Tulipe sauvage", Genre::Seche)),
    globe(plante("protee", "Protée", Genre::Seche)),
    globe(plante("aloes", "Aloès", Genre::Seche)),
    globe(plante("euphorbe_cierge", "Euphorbe cierge", Genre::Seche)),
    globe(plante("oiseau_de_paradis", "Oiseau de paradis", Genre::Plante)),
    globe(plante("heliconia", "Héliconia", Genre::Plante)),
    globe(plante("bromelia", "Broméliacée", Genre::Seche)),
    globe(plante("orchidee", "Orchidée sauvage", Genre::Plante)),
    globe(plante("philodendron", "Philodendron", Genre::Plante)),
    globe(Neuf { textures: 2, ..plante("bananier", "Bananier sauvage", Genre::Haute) }),
    globe(plante("gingembre", "Gingembre rouge", Genre::Plante)),
    globe(plante("spinifex", "Spinifex", Genre::Seche)),
    globe(plante("banksia", "Banksia", Genre::Seche)),
    globe(plante("grevillee", "Grévillée", Genre::Seche)),
    globe(plante("patte_de_kangourou", "Patte-de-kangourou", Genre::Seche)),
    globe(plante("phormium", "Lin des Maoris", Genre::Seche)),
    globe(plante("stipe", "Stipe plumeuse", Genre::Seche)),
    globe(Neuf { textures: 2, ..plante("herbe_de_la_pampa", "Herbe de la pampa", Genre::Haute) }),
    globe(Neuf { textures: 2, ..plante("lobelie_geante", "Lobélie géante", Genre::Haute) }),
    globe(Neuf { textures: 2, ..plante("puya", "Puya", Genre::Haute) }),
    globe(plante("saxifrage", "Saxifrage", Genre::Seche)),
    globe(plante("linaigrette", "Linaigrette", Genre::Plante)),
    globe(plante("dryade", "Dryade", Genre::Seche)),
    globe(plante("silene", "Silène", Genre::Plante)),
    globe(plante("yareta", "Yareta", Genre::Seche)),
    globe(plante("welwitschia", "Welwitschia", Genre::Seche)),
    globe(plante("rose_du_desert", "Rose du désert", Genre::Seche)),
    globe(Neuf { textures: 2, ..plante("papyrus", "Papyrus", Genre::Haute) }),
    globe(plante("hibiscus", "Hibiscus", Genre::Plante)),
    globe(plante("creosotier", "Créosotier", Genre::Seche)),
    globe(plante("salicorne", "Salicorne", Genre::Seche)),
    globe(plante("oyat", "Oyat", Genre::Seche)),
    globe(plante("asphodele", "Asphodèle", Genre::Seche)),
    globe(plante("verge_d_or", "Verge d'or", Genre::Plante)),
    globe(plante("aster_sauvage", "Aster sauvage", Genre::Plante)),
    globe(plante("asclepiade", "Asclépiade", Genre::Plante)),
    globe(plante("ail_sauvage", "Ail sauvage", Genre::Plante)),
    globe(plante("immortelle", "Immortelle", Genre::Seche)),
    // Les roches a cristaux : leur meta dit dans quelle roche elles sont (`mineraux::Roche`).
    globe(roche("roche_a_cristaux_blancs", "Roche à cristaux blancs", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_jaunes", "Roche à cristaux jaunes", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_rouges", "Roche à cristaux rouges", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_verts", "Roche à cristaux verts", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_bleus", "Roche à cristaux bleus", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_violets", "Roche à cristaux violets", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_sombres", "Roche à cristaux sombres", 2.0, 3.0, 0)),
    globe(roche("roche_a_cristaux_metalliques", "Roche à cristaux métalliques", 2.0, 3.0, 0)),
    globe(fer("laboratoire", "Laboratoire", 3)),
    // La science (docs/plan-science.md) : l'atelier ou l'on dessine les pieces, les pieces, la tringlerie des vieux temples.
    globe(poste("atelier", "Atelier de montage", 2.5, T_HACHE)),
    globe(Neuf { genre: Genre::Piece, ..fer("piece", "Pièce", 1) }),
    globe(Neuf { genre: Genre::Plate, ..cube("tringlerie", "Vieille tringlerie", 0.2, T_AUCUN) }),
    // Les machines de l'atelier (`ateliers`), et le chassis qui leur fait la place qu'elles tiennent en vrai.
    globe(engin("tour_horloger", "Tour d'horloger")),
    globe(engin("centre_usinage", "Centre d'usinage")),
    globe(engin("graveuse_cartes", "Graveuse de cartes")),
    globe(engin("aligneur", "Aligneur de masques")),
    globe(engin("scanner_duv", "Scanner à immersion")),
    globe(engin("scanner_euv", "Scanner EUV")),
    globe(engin("presse_pneus", "Presse à pneus géants")),
    globe(engin("fonderie", "Fonderie")),
    globe(engin("chantier_naval", "Chantier naval")),
    globe(Neuf { textures: 1, genre: Genre::Cube, ..fer("chassis", "Châssis de machine", 1) }),
    // Des debris de coraux et de coquilles : le fond des lagons, les plages des iles chaudes.
    globe(Neuf { genre: Genre::Sable, ..cube("sable_de_corail", "Sable de corail", 0.5, T_PELLE) }),
    // Le petrole hors de ses roches : la flaque d'un suintement, ce qu'on a verse. Il coule, flotte sur l'eau et brule.
    globe(Neuf { genre: Genre::Liquide, resistance: 100.0, ..cube("nappe_de_petrole", "Nappe de pétrole", -1.0, T_AUCUN) }),
    // Ce que le feu laisse d'une prairie, ou (meta 1) de la litiere d'un bois ; elle repart de ses racines.
    globe(Neuf { genre: Genre::Terre, textures: 3, ..cube("herbe_brulee", "Herbe brûlée", 0.6, T_PELLE) }),
];

/// Une machine d'atelier : un bati d'acier, sa facade.
const fn engin(mot: &'static str, nom: &'static str) -> Neuf {
    Neuf { outil: T_PIOCHE, durete: 3.0, resistance: 5.0, ..poste(mot, nom, 3.0, T_PIOCHE) }
}

/// Un bloc de la vraie Terre.
const fn globe(n: Neuf) -> Neuf {
    Neuf { pays: "terre", ..n }
}

/// Un bloc de la Suisse.
const fn ch(n: Neuf) -> Neuf {
    Neuf { pays: "suisse", ..n }
}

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
    PLANT_MANOOMIN KUZU KUZU_RACINE BARRAGE
    FAUTEUIL_BASCULE TABOURET CHAISE BANC TABLE_FERME PLAN_CUISINE HORLOGE_HAUTE BAIGNOIRE LAMPE_PETROLE
    BOITE_LETTRES GIROUETTE ABREUVOIR POMPE EPOUVANTAIL ROUE_CHARIOT CLOTURE_RANCH BARBELE
    CHROME FONTE_OUVRAGEE FRISE_DECO BITUME ENSEIGNE_ROUGE ENSEIGNE_BLEUE ENSEIGNE_DOREE GRILLE_FONTE VITRAIL_ROSE VITRAIL_BLEU VITRAIL_DORE REVERBERE PLAFONNIER BOUCHE_INCENDIE
    CASIER_HOMARDS PIANO SIGNAL
    PRESSE_POMMES EVAPORATEUR MOULIN_MAIS FUMOIR FRITEUSE SECHOIR MACHINE_COUDRE DERRICK
    FESTIN BASE_BASEBALL COUPE
    ASCENSEUR EMPREINTE TELEGRAPHE_PORTAILS MALLE_JUMELLE
    EMAIL EMAIL_1 EMAIL_2 EMAIL_3 EMAIL_4 EMAIL_5 EMAIL_6 EMAIL_7 EMAIL_8 EMAIL_9 EMAIL_10 EMAIL_11 EMAIL_12 EMAIL_13 EMAIL_14 EMAIL_15
    SHOJI_VERRE PANNEAU_SERRE VASE_TURQUOISE BAIN_BOIS LAMPE_TEMPETE COURTEPOINTE BOITE_MUSIQUE TABLE_BILLES CERF_VOLANT
    FENTE_CRISTAL FENTE_FUME FENTE_FLUORITE SEL_GEMME ROCHE_ASPHALTE OR_FILON BLOC_CRISTAL
    BANC_TRAITE PRESSOIR_VIN BUREAU_GUIDES ETAU_CRISTAUX CONCHE FOUR_PAIN ETABLI_GOUGES METIER_BRODER CHEVALET POSTE_GUICHET RECEPTION }

// La Suisse, a la suite.
suite! { RECEPTION + 1; POMMES_DE_TERRE SEIGLE ORGE EPEAUTRE LIN CHOUX POIREAUX OIGNONS BETTERAVES
    CHAUDRON_CUIVRE PRESSE_FROMAGE ETAGERE_CAVE MEULE_PLAINE MEULE_MONTAGNE MEULE_ALPAGE }

// La Suisse (M6, B11).
suite! { MEULE_ALPAGE + 1; ETABLI_HORLOGER HORLOGE_CLOCHER AUTOMATE_FIGURE BORNE LANTERNE_NEIGE BOITE_SECRET HORLOGE_GARE }

// Etape 3, avalanches et ski.
suite! { HORLOGE_GARE + 1; RATELIER }
// Etape 3, alpage.
suite! { RATELIER + 1; VIGNE CROCUS_SAFRAN GENTIANE CERISES_BRANCHE ABRICOTS_BRANCHE NOIX_BRANCHE CHATAIGNES_BRANCHE BISSE ANDAIN FOIN_SEC BOTTE_FOIN }
// Etape 3, eaux et glaces
suite! { BOTTE_FOIN + 1; GLACE_GLACIER PONT_NEIGE EDELWEISS GENTIANE_BLEUE NARCISSE PALMIER }
// Etape 4, les gens.
suite! { PALMIER + 1; POELE CATELLES BANC_COIN BERCEAU VOLET GERANIUMS BASSIN_TRONC DISQUE_PIERRE VAISSELIER BOILLE
    LUSTRE BALCON_FER VITRAIL_ALPESTRE BITTE VOIE_TRAM MAT_TRAM MIROIR FAUTEUIL_VELOURS GUERIDON TELESCOPE BAGAGES
    TORREFACTEUR BROYEUR CAQUELON DEMI_MEULE
    TABLEAU_HEURES PYLONE TABLE_JASS LAMPION POTEAU_POMME RAMPE_HORNUSS }
// Etape 5, legendes et liens.
suite! { RAMPE_HORNUSS + 1; TABLE_CAQUELON PARAVENT JARDIN_POCHE PLANETAIRE POSTE_MONDES VITRAIL_HEURES BANQUET TABLIER GRANDE_HORLOGE }
// Les richesses du sous-sol de la vraie Terre.
suite! { GRANDE_HORLOGE + 1;
    MINERAI_ARGENT MINERAI_ETAIN MINERAI_PLOMB MINERAI_ZINC MINERAI_NICKEL MINERAI_COBALT MINERAI_CHROME MINERAI_PLATINE
    MINERAI_TITANE MINERAI_TUNGSTENE MINERAI_MOLYBDENE MINERAI_MANGANESE MINERAI_VANADIUM MINERAI_NIOBIUM MINERAI_TANTALE
    MINERAI_ANTIMOINE MINERAI_LITHIUM MINERAI_URANIUM MINERAI_TERRES_RARES BAUXITE COUCHE_PHOSPHATE COUCHE_POTASSE MINERAI_SOUFRE
    MINERAI_GRAPHITE MINERAI_SPATH_FLUOR MINERAI_BARYTINE MINERAI_MAGNESITE MINERAI_MICA COUCHE_TALC COUCHE_KAOLIN MINERAI_AMIANTE
    MINERAI_ZIRCON MINERAI_BERYL MINERAI_CINABRE GANGUE_EMERAUDE GANGUE_RUBIS GANGUE_SAPHIR GANGUE_OPALE GANGUE_JADE GANGUE_AMETHYSTE
    GANGUE_TOPAZE GANGUE_GRENAT GRES_PETROLIFERE GRES_GAZIER SABLE_BITUMINEUX SCHISTE_BITUMINEUX HYDRATE_DE_METHANE BLOC_ARGENT
    BLOC_ETAIN BLOC_PLOMB BLOC_ZINC BLOC_NICKEL BLOC_COBALT BLOC_CHROME BLOC_PLATINE BLOC_TITANE BLOC_ALUMINIUM BLOC_TUNGSTENE
    BLOC_MOLYBDENE BLOC_MANGANESE BLOC_VANADIUM BLOC_NIOBIUM BLOC_TANTALE BLOC_ANTIMOINE BLOC_LITHIUM BLOC_URANIUM BLOC_TERRES_RARES
    BLOC_EMERAUDE BLOC_RUBIS BLOC_SAPHIR BLOC_OPALE BLOC_JADE BLOC_AMETHYSTE BLOC_TOPAZE BLOC_GRENAT }
// Les plantes de la vraie Terre.
suite! { BLOC_GRENAT + 1;
    COQUELICOT BLEUET MARGUERITE TREFLE BOUTON_D_OR BRUYERE AJONC LAVANDE CISTE SAUGE DIGITALE EPILOBE PRIMEVERE VIOLETTE ANEMONE
    TULIPE_SAUVAGE PROTEE ALOES EUPHORBE_CIERGE OISEAU_DE_PARADIS HELICONIA BROMELIA ORCHIDEE PHILODENDRON BANANIER GINGEMBRE SPINIFEX
    BANKSIA GREVILLEE PATTE_DE_KANGOUROU PHORMIUM STIPE HERBE_DE_LA_PAMPA LOBELIE_GEANTE PUYA SAXIFRAGE LINAIGRETTE DRYADE SILENE
    YARETA WELWITSCHIA ROSE_DU_DESERT PAPYRUS HIBISCUS CREOSOTIER SALICORNE OYAT ASPHODELE VERGE_D_OR ASTER_SAUVAGE ASCLEPIADE
    AIL_SAUVAGE IMMORTELLE }
// Tout ce que l'on trouve sur Terre : les roches a cristaux, le laboratoire.
suite! { IMMORTELLE + 1; CRISTAUX_BLANCS CRISTAUX_JAUNES CRISTAUX_ROUGES CRISTAUX_VERTS CRISTAUX_BLEUS CRISTAUX_VIOLETS CRISTAUX_SOMBRES CRISTAUX_METALLIQUES LABORATOIRE }
// La science.
suite! { LABORATOIRE + 1; ATELIER PIECE TRINGLERIE }
// Les machines de l'atelier.
suite! { TRINGLERIE + 1; TOUR_HORLOGER CENTRE_USINAGE GRAVEUSE_CARTES ALIGNEUR SCANNER_DUV SCANNER_EUV PRESSE_PNEUS FONDERIE CHANTIER_NAVAL CHASSIS }
// Les sols de la vraie Terre.
suite! { CHASSIS + 1; SABLE_CORAIL NAPPE_PETROLE HERBE_BRULEE }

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

/// Un objet de la vraie Terre.
const fn terre_o(o: Objet) -> Objet {
    Objet { pays: "terre", ..o }
}

/// Un objet de la Suisse.
const fn suisse_o(o: Objet) -> Objet {
    Objet { pays: "suisse", ..o }
}

/// Un objet de la Suisse (l'horlogerie et la montagne).
const fn de_suisse(o: Objet) -> Objet {
    Objet { pays: "suisse", ..o }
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
    // Ce que rendent les machines, et de quoi cuisiner (O5, O8).
    objet("semoule_de_mais", "Semoule de maïs"),
    objet("farine_de_froment", "Farine de froment"),
    objet("huile_de_tournesol", "Huile de tournesol"),
    mets("fromage", "Fromage", 3.0, 3.6),
    mets("palourdes", "Palourdes", 1.0, 0.4),
    Objet { pile: 16, ..mets("cidre", "Cidre de pomme", 4.0, 3.2) },
    mets("saucisse_fumee", "Saucisse fumée", 6.0, 7.2),
    mets("viande_sechee", "Bœuf séché", 5.0, 8.0),
    mets("bison_seche", "Bison séché", 5.0, 9.0),
    mets("saumon_fume", "Saumon fumé", 6.0, 8.4),
    mets("poitrine_fumee", "Poitrine de bœuf fumée", 9.0, 12.0),
    mets("travers_de_porc", "Travers de porc", 9.0, 11.2),
    mets("poulet_frit", "Poulet frit", 7.0, 9.2),
    mets("poisson_frit", "Poisson frit", 6.0, 8.0),
    mets("frites_de_patate_douce", "Frites de patate douce", 6.0, 5.2),
    mets("beignets", "Beignets", 6.0, 3.6),
    // Les plats (O8).
    Objet { pile: 16, ..mets("chaudree_de_palourdes", "Chaudrée de palourdes", 9.0, 10.0) },
    mets("homard_au_beurre", "Homard au beurre", 9.0, 12.8),
    mets("tarte_aux_pommes", "Tarte aux pommes", 8.0, 4.8),
    mets("tarte_a_la_courge", "Tarte à la courge", 8.0, 5.0),
    mets("sauce_aux_canneberges", "Sauce aux canneberges", 4.0, 2.4),
    mets("biscuits_en_sauce", "Biscuits et sauce", 7.0, 7.6),
    Objet { pile: 16, ..mets("haricots_aux_yeux_noirs", "Haricots aux yeux noirs", 7.0, 8.0) },
    Objet { pile: 16, ..mets("jambalaya", "Jambalaya", 10.0, 11.0) },
    Objet { pile: 16, ..mets("chili", "Chili", 9.0, 10.8) },
    Objet { pile: 16, ..mets("haricots_de_cow_boy", "Haricots de cow-boy", 8.0, 9.0) },
    mets("galette_de_mais", "Galette de maïs", 4.0, 4.8),
    mets("tamales", "Tamales", 8.0, 9.2),
    Objet { pile: 16, ..mets("ragout_de_piment_vert", "Ragoût de piment vert", 8.0, 10.0) },
    Objet { pile: 16, ..mets("manoomin_aux_baies", "Manoomin aux baies", 8.0, 8.4) },
    mets("saumon_sur_planche", "Saumon sur planche de cèdre", 8.0, 11.0),
    mets("hamburger", "Hamburger", 10.0, 9.0),
    mets("hot_dog", "Hot-dog", 8.0, 7.0),
    mets("bagel", "Bagel", 6.0, 6.0),
    mets("pizza", "Pizza", 9.0, 9.6),
    mets("pain_au_levain", "Pain au levain", 6.0, 7.2),
    mets("salade_d_agrumes", "Salade d'agrumes", 5.0, 3.0),
    Objet { pile: 16, ..mets("milk_shake", "Milk-shake", 5.0, 2.0) },
    Objet { pile: 16, ..mets("soda", "Soda", 2.0, 0.4) },
    mets("pomme_d_amour", "Pomme d'amour", 4.0, 1.2),
    mets("bonbons", "Bonbons", 1.0, 0.2),
    // Les vetements (O7).
    Objet { pile: 1, usure: 220, ..objet("chapeau_a_large_bord", "Chapeau à large bord") },
    Objet { pile: 1, usure: 320, ..objet("manteau_de_bison", "Manteau de bison") },
    Objet { pile: 1, usure: 300, ..objet("salopette", "Salopette") },
    Objet { pile: 1, usure: 260, ..objet("santiags", "Santiags") },
    Objet { pile: 1, usure: 320, ..objet("impermeable", "Imperméable") },
    objet("toile_ciree", "Toile cirée"),
    objet("ecorce_de_bouleau", "Écorce de bouleau"),
    // Les vehicules (O7).
    Objet { pile: 1, ..objet("canoe_d_ecorce", "Canoë d'écorce") },
    Objet { pile: 1, ..objet("chariot_bache", "Chariot bâché") },
    // Les fetes, les jeux et les quetes (H14 a H17).
    Objet { pile: 16, ..objet("balle_de_baseball", "Balle de baseball") },
    Objet { pile: 1, ..objet("banjo", "Banjo") },
    Objet { pile: 16, ..objet("collier_de_perles", "Collier de Mardi gras") },
    Objet { pile: 16, ..objet("fer_a_lancer", "Fer à cheval") },
    Objet { pile: 1, ..objet("carnet_de_route", "Carnet de route") },
    Objet { pile: 1, ..objet("plan_du_telegraphe", "Plan du télégraphe") },
    Objet { pile: 16, ..objet("ticket_de_bateau", "Billet de bateau") },
    // Les objets de legende (O9), et ce que donnent les betes de legende.
    Objet { pile: 16, ..mets("larmes_de_squonk", "Larmes de squonk", 1.0, 0.0) },
    Objet { pile: 1, outil: Some((crate::items::PICK, 4)), arme: (8.0, 0.8), ..objet("marteau_de_john_henry", "Marteau de John Henry") },
    Objet { pile: 1, outil: Some((crate::items::AXE, 4)), arme: (9.0, 0.9), ..objet("hache_de_paul_bunyan", "Hache de Paul Bunyan") },
    Objet { pile: 1, ..objet("lasso_de_pecos_bill", "Lasso de Pecos Bill") },
    Objet { pile: 1, ..objet("besace_de_johnny_appleseed", "Besace de Johnny Appleseed") },
    arme("fer_de_la_baleine_blanche", "Fer de la Baleine blanche", 0, 8.0, 1.1),
    // Les recettes croisees (O11, O12).
    Objet { pile: 1, ..objet("montgolfiere", "Montgolfière") },
    Objet { pile: 1, ..objet("canoe_laque", "Canoë laqué") },
    Objet { pile: 1, ..objet("wagon_salon", "Wagon-salon") },
    Objet { pile: 1, ..objet("locomotive_du_pacifique", "Locomotive du Pacifique") },
    Objet { pile: 1, ..objet("selle_aux_deux_etriers", "Selle aux deux étriers") },
    Objet { pile: 1, usure: 360, ..objet("manteau_de_pluie", "Manteau de pluie") },
    objet("hanabi_vert", "Hanabi vert"),
    objet("compost_des_deux_terres", "Compost des deux terres"),
    Objet { pile: 1, ..mets("bento_du_voyageur", "Bento du voyageur", 10.0, 11.0) },
    mets("rouleau_a_l_avocat", "Rouleau à l'avocat", 6.0, 6.0),
    mets("daifuku_a_la_canneberge", "Daifuku à la canneberge", 4.0, 2.4),
    mets("crepes_au_the_vert", "Crêpes au thé vert", 7.0, 8.0),
    // L'equilibre (O15) : de quoi ecrire sans papier du Japon.
    objet("papier_de_chiffon", "Papier de chiffon"),
    // La Suisse : ce que rendent ses minerais (A5).
    suisse_o(objet("cristal_de_roche_alpin", "Cristal de roche alpin")),
    suisse_o(objet("quartz_fume", "Quartz fumé")),
    suisse_o(objet("fluorite_rose", "Fluorite rose")),
    suisse_o(objet("asphalte", "Asphalte")),
    // La monnaie (G2), et ce que vendent les metiers sans attendre les autres lots.
    suisse_o(objet("franc", "Franc d'argent")),
    suisse_o(mets("pain_de_seigle", "Pain de seigle", 5.0, 6.0)),
    suisse_o(mets("tresse", "Tresse au beurre", 6.0, 6.4)),
    suisse_o(mets("biscome", "Biscôme", 3.0, 2.4)),
    suisse_o(objet("carte_des_cols", "Carte des cols")),
    suisse_o(objet("dentelle", "Dentelle")),
    suisse_o(objet("masque_de_fete", "Masque de fête sculpté")),
    suisse_o(objet("lentille_de_cristal", "Lentille de cristal")),
    suisse_o(objet("colis", "Colis postal")),
    // La Suisse, etape 2 : le lait de chaque etage, la presure, le caille, les fromages a leurs trois ages (M5).
    suisse_o(Objet { pile: 1, ..objet("seau_de_lait_de_plaine", "Seau de lait de plaine") }),
    suisse_o(Objet { pile: 1, ..objet("seau_de_lait_de_montagne", "Seau de lait de montagne") }),
    suisse_o(Objet { pile: 1, ..objet("seau_de_lait_d_alpage", "Seau de lait d'alpage") }),
    suisse_o(objet("presure", "Présure")),
    suisse_o(Objet { pile: 1, ..objet("lait_empresure_de_plaine", "Lait emprésuré de plaine") }),
    suisse_o(Objet { pile: 1, ..objet("lait_empresure_de_montagne", "Lait emprésuré de montagne") }),
    suisse_o(Objet { pile: 1, ..objet("lait_empresure_d_alpage", "Lait emprésuré d'alpage") }),
    suisse_o(objet("caille_de_plaine", "Caillé de plaine")),
    suisse_o(objet("caille_de_montagne", "Caillé de montagne")),
    suisse_o(objet("caille_d_alpage", "Caillé d'alpage")),
    suisse_o(Objet { pile: 16, ..mets("pate_molle_jeune", "Pâte molle jeune", 6.0, 4.8) }),
    suisse_o(Objet { pile: 16, ..mets("pate_molle_mi_vieille", "Pâte molle mi-vieille", 6.0, 10.0) }),
    suisse_o(Objet { pile: 16, ..mets("pate_molle_vieille", "Pâte molle vieille", 5.0, 7.0) }),
    suisse_o(Objet { pile: 16, ..mets("fromage_a_racler_jeune", "Fromage à racler jeune", 6.0, 5.6) }),
    suisse_o(Objet { pile: 16, ..mets("fromage_a_racler_mi_vieux", "Fromage à racler mi-vieux", 7.0, 11.0) }),
    suisse_o(Objet { pile: 16, ..mets("fromage_a_racler_vieux", "Fromage à racler vieux", 6.0, 8.0) }),
    suisse_o(Objet { pile: 16, ..mets("meule_d_alpage_jeune", "Meule d'alpage jeune", 7.0, 6.4) }),
    suisse_o(Objet { pile: 16, ..mets("meule_d_alpage_mi_vieille", "Meule d'alpage mi-vieille", 8.0, 13.0) }),
    suisse_o(Objet { pile: 16, ..mets("meule_d_alpage_vieille", "Meule d'alpage vieille", 7.0, 9.6) }),
    // La laine des moutons nez-noirs (B4).
    suisse_o(objet("laine_de_nez_noir", "Laine de nez-noir")),
    // Les champs (B1) : ce qu'on seme, ce qu'on recolte.
    suisse_o(mets("pomme_de_terre", "Pomme de terre", 1.0, 0.6)),
    suisse_o(mets("pomme_de_terre_cuite", "Pomme de terre cuite", 5.0, 6.0)),
    suisse_o(objet("grains_de_seigle", "Grains de seigle")),
    suisse_o(objet("grains_d_orge", "Grains d'orge")),
    suisse_o(objet("grains_d_epeautre", "Grains d'épeautre")),
    suisse_o(objet("graines_de_lin", "Graines de lin")),
    suisse_o(objet("fibre_de_lin", "Fibre de lin")),
    suisse_o(objet("graines_de_chou", "Graines de chou")),
    suisse_o(mets("chou", "Chou", 2.0, 2.4)),
    suisse_o(objet("graines_de_poireau", "Graines de poireau")),
    suisse_o(mets("poireau", "Poireau", 2.0, 1.6)),
    suisse_o(mets("oignon", "Oignon", 1.0, 0.8)),
    suisse_o(objet("graines_de_betterave", "Graines de betterave")),
    suisse_o(mets("betterave", "Betterave", 1.0, 1.2)),
    // La Suisse, l'horlogerie (M6) : les pieces, le mouvement que demandent les recettes croisees, les trois montres.
    de_suisse(objet("ressort", "Ressort")),
    de_suisse(objet("rouage", "Rouage")),
    de_suisse(objet("echappement", "Échappement")),
    de_suisse(objet("cadran", "Cadran")),
    de_suisse(objet("boitier_de_montre", "Boîtier de montre")),
    de_suisse(objet("verre_de_cristal", "Verre de cristal")),
    de_suisse(Objet { pile: 16, ..objet("mouvement_d_horlogerie", "Mouvement d'horlogerie") }),
    de_suisse(Objet { pile: 1, ..objet("montre_de_poche", "Montre de poche") }),
    de_suisse(Objet { pile: 1, ..objet("montre_a_lune", "Montre à lune") }),
    de_suisse(Objet { pile: 1, ..objet("montre_a_repetition", "Montre à répétition") }),
    // Les outils de montagne (M8).
    de_suisse(Objet { pile: 1, usure: 250, outil: Some((crate::items::PICK, 2)), arme: (5.0, 1.0), ..objet("piolet", "Piolet") }),
    de_suisse(Objet { pile: 1, usure: 200, ..objet("crampons", "Crampons") }),
    de_suisse(Objet { pile: 1, usure: 64, ..objet("corde_d_alpiniste", "Corde d'alpiniste") }),
    de_suisse(objet("piton", "Piton")),
    de_suisse(Objet { pile: 1, ..objet("cor_des_alpes", "Cor des Alpes") }),
    // Les recettes croisees (M14).
    de_suisse(Objet { pile: 1, ..objet("montre_laquee", "Montre laquée") }),
    de_suisse(Objet { pile: 1, usure: 2500, outil: Some((crate::items::PICK, 3)), arme: (6.0, 1.0), ..objet("piolet_de_l_arete", "Piolet de l'arête") }),
    de_suisse(Objet { pile: 1, ..objet("clochette_des_cimes", "Clochette des cimes") }),
    de_suisse(mets("riz_gratine", "Riz gratiné", 8.0, 9.6)),
    de_suisse(Objet { pile: 1, ..objet("montre_de_cheminot", "Montre de cheminot") }),
    de_suisse(Objet { pile: 1, ..objet("sac_de_guide", "Sac de guide") }),
    de_suisse(Objet { pile: 1, usure: 160, ..objet("lunettes_de_neige", "Lunettes de neige") }),
    de_suisse(Objet { pile: 1, ..objet("couverture_de_refuge", "Couverture de refuge") }),
    de_suisse(mets("burger_au_fromage_d_alpage", "Burger au fromage d'alpage", 9.0, 9.0)),
    // Etape 3, avalanches et ski (M9) : les raquettes et les skis se chaussent, la luge se pose sur la neige.
    de_suisse(Objet { pile: 1, usure: 300, ..objet("raquettes", "Raquettes") }),
    de_suisse(Objet { pile: 1, usure: 400, ..objet("skis", "Skis") }),
    de_suisse(Objet { pile: 1, ..objet("luge", "Luge") }),
    // Etape 3, alpage : la vigne, les vergers, le safran, la gentiane (B2), le foin (B3), la sonnaille (B5).
    suisse_o(mets("raisin", "Raisin", 2.0, 1.2)),
    suisse_o(objet("sarment", "Sarment de vigne")),
    suisse_o(Objet { pile: 16, ..mets("jus_de_raisin", "Jus de raisin", 3.0, 3.6) }),
    suisse_o(mets("cerises", "Cerises", 2.0, 1.2)),
    suisse_o(mets("abricot", "Abricot", 3.0, 2.4)),
    suisse_o(mets("noix", "Noix", 2.0, 1.6)),
    suisse_o(mets("chataigne", "Châtaigne", 1.0, 0.6)),
    suisse_o(mets("chataignes_grillees", "Châtaignes grillées", 5.0, 6.4)),
    suisse_o(objet("bulbe_de_safran", "Bulbe de safran")),
    suisse_o(objet("brins_de_safran", "Brins de safran")),
    suisse_o(objet("graines_de_gentiane", "Graines de gentiane")),
    suisse_o(objet("racine_de_gentiane", "Racine de gentiane")),
    suisse_o(Objet { pile: 16, ..mets("remede_de_gentiane", "Remède de gentiane", 1.0, 0.4) }),
    suisse_o(Objet { pile: 1, usure: 250, ..objet("faux", "Faux") }),
    suisse_o(objet("foin", "Foin")),
    suisse_o(Objet { pile: 16, ..objet("sonnaille", "Sonnaille") }),
    // Etape 4, le chocolat (M7) : la ration du marcheur, qui donne de l'elan plus qu'elle ne nourrit.
    suisse_o(objet("feves_torrefiees", "Fèves torréfiées")),
    suisse_o(objet("pate_de_cacao", "Pâte de cacao")),
    suisse_o(mets("chocolat_noir", "Chocolat noir", 3.0, 1.2)),
    suisse_o(mets("chocolat_au_lait", "Chocolat au lait", 4.0, 2.4)),
    // La cuisine des regions (M11).
    suisse_o(mets("rosti", "Rösti", 6.0, 7.2)),
    suisse_o(mets("emince_a_la_creme", "Émincé à la crème", 9.0, 9.6)),
    suisse_o(mets("muesli", "Müesli", 5.0, 4.8)),
    suisse_o(mets("soupe_a_l_orge", "Soupe à l'orge", 6.0, 8.0)),
    suisse_o(mets("choucroute_garnie", "Choucroute garnie", 10.0, 7.2)),
    suisse_o(mets("papet_aux_poireaux", "Papet aux poireaux", 8.0, 9.6)),
    suisse_o(mets("filets_de_perche", "Filets de perche", 7.0, 8.4)),
    suisse_o(mets("gateau_au_fromage", "Gâteau au fromage", 7.0, 6.0)),
    suisse_o(mets("taille", "Taillé aux greubons", 5.0, 7.2)),
    suisse_o(mets("malakoff", "Malakoff", 5.0, 8.4)),
    suisse_o(mets("soupe_aux_legumes", "Soupe aux légumes", 7.0, 6.0)),
    suisse_o(mets("macaronis_du_vacher", "Macaronis du vacher", 9.0, 8.4)),
    suisse_o(mets("raclette", "Raclette au feu", 8.0, 8.4)),
    suisse_o(mets("meringues_a_la_creme_double", "Meringues à la crème double", 4.0, 2.4)),
    suisse_o(mets("serac_grille", "Sérac grillé", 5.0, 6.0)),
    suisse_o(mets("assiette_de_viande_sechee", "Assiette de viande séchée", 6.0, 10.8)),
    suisse_o(mets("cholera_aux_pommes_de_terre", "Choléra aux pommes de terre", 9.0, 7.2)),
    suisse_o(mets("tarte_aux_abricots", "Tarte aux abricots", 6.0, 3.6)),
    suisse_o(mets("risotto_au_safran", "Risotto au safran", 8.0, 7.2)),
    suisse_o(mets("capuns", "Capuns", 7.0, 9.6)),
    suisse_o(mets("soupe_d_orge_des_grisons", "Soupe d'orge des Grisons", 8.0, 9.0)),
    suisse_o(mets("viande_des_grisons", "Viande des Grisons", 5.0, 9.6)),
    suisse_o(mets("pizokel", "Pizokel", 8.0, 8.0)),
    suisse_o(mets("tourte_aux_noix", "Tourte aux noix", 6.0, 8.4)),
    suisse_o(mets("polenta", "Polenta", 6.0, 6.0)),
    suisse_o(mets("brasato", "Brasato", 10.0, 8.4)),
    suisse_o(mets("pain_de_chataignes", "Pain de châtaignes", 5.0, 6.0)),
    suisse_o(mets("minestrone", "Minestrone", 7.0, 7.2)),
    suisse_o(mets("tourte_au_pain", "Tourte au pain", 5.0, 3.6)),
    suisse_o(mets("pain_d_anis", "Pain d'anis", 3.0, 2.4)),
    suisse_o(mets("soupe_du_premier_aout", "Soupe du premier août", 8.0, 8.4)),
    suisse_o(mets("gateau_des_rois", "Gâteau des Rois", 5.0, 4.8)),
    // Les vetements (M12).
    suisse_o(Objet { pile: 1, usure: 160, ..objet("pelerine_de_loden", "Pèlerine de loden") }),
    suisse_o(Objet { pile: 1, usure: 140, ..objet("bredzon", "Bredzon du vacher") }),
    suisse_o(Objet { pile: 1, usure: 180, ..objet("souliers_cloutes", "Souliers cloutés") }),
    suisse_o(Objet { pile: 1, usure: 120, ..objet("bonnet_de_nez_noir", "Bonnet de laine de nez-noir") }),
    suisse_o(Objet { pile: 1, ..objet("gants_de_guide", "Gants de guide") }),
    // Les transports, les fetes et les jeux (G8 a G14, M10).
    suisse_o(objet("cable_de_montagne", "Câble de montagne")),
    suisse_o(objet("billet_de_montagne", "Billet de montagne")),
    suisse_o(Objet { pile: 1, ..objet("cor_de_postillon", "Cor de postillon") }),
    suisse_o(Objet { pile: 16, ..objet("palet_de_hornuss", "Palet de hornuss") }),
    suisse_o(Objet { pile: 1, ..objet("planchette_de_hornuss", "Planchette de hornuss") }),
    suisse_o(Objet { pile: 1, ..objet("pierre_du_berger", "Pierre du berger") }),
    suisse_o(Objet { pile: 16, ..objet("pierre_de_curling", "Pierre de curling") }),
    suisse_o(Objet { pile: 1, ..objet("carnet_de_suisse", "Carnet de Suisse") }),
    suisse_o(Objet { pile: 1, ..objet("chaudron_de_l_emigrant", "Chaudron de l'émigrant") }),
    suisse_o(Objet { pile: 1, ..objet("montre_du_traite", "Montre du traité") }),
    // Etape 5 : les cinq objets de legende (M13)...
    suisse_o(arme("arbalete_de_tell", "Arbalète de Tell", 0, 3.0, 1.6)),
    suisse_o(Objet { pile: 1, ..objet("escarboucle", "Escarboucle de la vouivre") }),
    suisse_o(Objet { pile: 1, ..objet("pierre_du_dragon", "Pierre du dragon") }),
    suisse_o(Objet { pile: 1, ..objet("corne_du_rollibock", "Corne du Rollibock") }),
    suisse_o(Objet { pile: 1, ..objet("clef_de_l_horloger", "Clef de l'horloger") }),
    // ... et ceux que l'on fait avec deux ou trois pays (M15).
    suisse_o(Objet { pile: 1, ..objet("servante_a_the", "Servante à thé") }),
    suisse_o(Objet { pile: 1, usure: 600, ..objet("skis_laques", "Skis laqués") }),
    suisse_o(mets("chocolat_au_the_vert", "Chocolat au thé vert", 4.0, 2.4)),
    suisse_o(Objet { pile: 1, ..objet("bob_a_quatre", "Bob à quatre") }),
    suisse_o(Objet { pile: 1, ..objet("grande_cabine", "Grande cabine") }),
    suisse_o(Objet { pile: 1, ..objet("pont_suspendu", "Pont suspendu") }),
    suisse_o(Objet { pile: 1, ..objet("accordeon_des_deux_rives", "Accordéon des deux rives") }),
    suisse_o(mets("tablette_aux_pacanes", "Tablette aux pacanes", 5.0, 6.0)),
    suisse_o(Objet { pile: 16, ..mets("chocolat_chaud_a_l_erable", "Chocolat chaud à l'érable", 5.0, 4.8) }),
    suisse_o(Objet { pile: 1, ..objet("express_des_cimes", "Express des cimes") }),
    suisse_o(Objet { pile: 16, ..objet("bouquet_final", "Bouquet final") }),
    // Les richesses du sous-sol de la vraie Terre.
    terre_o(objet("argent_brut", "Argent brut")),
    terre_o(objet("etain_brut", "Étain brut")),
    terre_o(objet("plomb_brut", "Plomb brut")),
    terre_o(objet("zinc_brut", "Zinc brut")),
    terre_o(objet("nickel_brut", "Nickel brut")),
    terre_o(objet("cobalt_brut", "Cobalt brut")),
    terre_o(objet("chrome_brut", "Chrome brut")),
    terre_o(objet("platine_brut", "Platine brut")),
    terre_o(objet("titane_brut", "Titane brut")),
    terre_o(objet("tungstene_brut", "Tungstène brut")),
    terre_o(objet("molybdene_brut", "Molybdène brut")),
    terre_o(objet("manganese_brut", "Manganèse brut")),
    terre_o(objet("vanadium_brut", "Vanadium brut")),
    terre_o(objet("niobium_brut", "Niobium brut")),
    terre_o(objet("tantale_brut", "Tantale brut")),
    terre_o(objet("antimoine_brut", "Antimoine brut")),
    terre_o(objet("lithium_brut", "Lithium brut")),
    terre_o(objet("uranium_brut", "Uranium brut")),
    terre_o(objet("terres_rares_brut", "Terres rares brutes")),
    terre_o(objet("lingot_argent", "Lingot d'argent")),
    terre_o(objet("lingot_etain", "Lingot d'étain")),
    terre_o(objet("lingot_plomb", "Lingot de plomb")),
    terre_o(objet("lingot_zinc", "Lingot de zinc")),
    terre_o(objet("lingot_nickel", "Lingot de nickel")),
    terre_o(objet("lingot_cobalt", "Lingot de cobalt")),
    terre_o(objet("lingot_chrome", "Lingot de chrome")),
    terre_o(objet("lingot_platine", "Lingot de platine")),
    terre_o(objet("lingot_titane", "Lingot de titane")),
    terre_o(objet("lingot_aluminium", "Lingot d'aluminium")),
    terre_o(objet("lingot_tungstene", "Lingot de tungstène")),
    terre_o(objet("lingot_molybdene", "Lingot de molybdène")),
    terre_o(objet("lingot_manganese", "Lingot de manganèse")),
    terre_o(objet("lingot_vanadium", "Lingot de vanadium")),
    terre_o(objet("lingot_niobium", "Lingot de niobium")),
    terre_o(objet("lingot_tantale", "Lingot de tantale")),
    terre_o(objet("lingot_antimoine", "Lingot d'antimoine")),
    terre_o(objet("lingot_lithium", "Lingot de lithium")),
    terre_o(objet("lingot_uranium", "Lingot d'uranium")),
    terre_o(objet("lingot_terres_rares", "Lingot de terres rares")),
    terre_o(objet("phosphate", "Phosphate")),
    terre_o(objet("potasse", "Potasse")),
    terre_o(objet("graphite", "Graphite")),
    terre_o(objet("barytine", "Barytine")),
    terre_o(objet("magnesite", "Magnésite")),
    terre_o(objet("mica", "Mica")),
    terre_o(objet("talc", "Talc")),
    terre_o(objet("kaolin", "Kaolin")),
    terre_o(objet("amiante", "Amiante")),
    terre_o(objet("zircon", "Zircon")),
    terre_o(objet("beryl", "Béryl")),
    terre_o(objet("cinabre", "Cinabre")),
    terre_o(objet("emeraude", "Émeraude")),
    terre_o(objet("rubis", "Rubis")),
    terre_o(objet("saphir", "Saphir")),
    terre_o(objet("opale", "Opale")),
    terre_o(objet("jade", "Jade")),
    terre_o(objet("amethyste", "Améthyste")),
    terre_o(objet("topaze", "Topaze")),
    terre_o(objet("grenat", "Grenat")),
    terre_o(objet("mercure", "Fiole de mercure")),
    terre_o(Objet { feu: 80.0, ..objet("gaz_naturel", "Bonbonne de gaz naturel") }),
    // Les instruments (docs/plan-science.md).
    Objet { pile: 1, ..terre_o(objet("multimetre", "Multimètre")) },
    Objet { pile: 1, ..terre_o(objet("analyseur", "Analyseur")) },
    // Des kilos de matiere : sa parure dit lesquels (`lots`).
    Objet { pile: 1, ..terre_o(objet("lot", "Lot de matière")) },
    Objet { pile: 1, ..terre_o(objet("oscilloscope", "Oscilloscope")) },
    // De quoi faire d'un montage un engin (docs/plan-science/07-vehicules.md).
    Objet { pile: 1, ..terre_o(objet("cle_mecanicien", "Clé de mécanicien")) },
    Objet { pile: 16, ..terre_o(objet("courroie", "Courroie")) },
    // Ce que l'on a bati a l'atelier, a sa vraie taille : sa parure est la cle de l'ouvrage (`science::ouvrage`).
    Objet { pile: 16, ..terre_o(objet("ouvrage", "Ouvrage")) },
    Objet { pile: 1, ..terre_o(objet("chute", "Chute")) },
    // De quoi porter plus que soi (docs/plan-portage.md).
    Objet { pile: 1, ..terre_o(objet("brouette", "Brouette")) },
    Objet { pile: 1, ..terre_o(objet("charrette", "Charrette à bras")) },
    // Une brassee de compost mur : sept kilos (docs/plan-realisme.md).
    terre_o(objet("compost", "Compost")),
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
    GIBIER_CRU GIBIER_GRILLE ALLIGATOR_CRU ALLIGATOR_GRILLE HOMARD_CRU HOMARD_CUIT CRABE_CRU CRABE_CUIT POISSON_CHAT POISSON_CHAT_GRILLE ACHIGAN ACHIGAN_GRILLE FOURRURE SONNETTE
    SEMOULE FARINE HUILE FROMAGE PALOURDES CIDRE SAUCISSE BOEUF_SECHE BISON_SECHE SAUMON_FUME POITRINE TRAVERS POULET_FRIT POISSON_FRIT FRITES BEIGNETS
    CHAUDREE HOMARD_BEURRE TARTE_POMMES TARTE_COURGE SAUCE_CANNEBERGES BISCUITS YEUX_NOIRS JAMBALAYA CHILI HARICOTS_COWBOY GALETTE TAMALES RAGOUT_PIMENT MANOOMIN_BAIES SAUMON_PLANCHE
    HAMBURGER HOT_DOG BAGEL PIZZA LEVAIN SALADE_AGRUMES MILK_SHAKE SODA POMME_AMOUR BONBONS
    CHAPEAU MANTEAU_BISON SALOPETTE SANTIAGS IMPERMEABLE TOILE_CIREE ECORCE_BOULEAU CANOE_ECORCE CHARIOT_BACHE
    BALLE BANJO COLLIER_PERLES FER_LANCER CARNET PLAN_TELEGRAPHE BILLET
    LARMES_SQUONK MARTEAU_HENRY HACHE_BUNYAN LASSO_PECOS BESACE_JOHNNY FER_BALEINE
    MONTGOLFIERE CANOE_LAQUE WAGON_SALON LOCO_PACIFIQUE SELLE_ETRIERS MANTEAU_PLUIE HANABI_VERT COMPOST BENTO_VOYAGEUR ROULEAU_AVOCAT DAIFUKU CREPES_THE
    PAPIER_CHIFFON
    CRISTAL_ROCHE QUARTZ_FUME FLUORITE ASPHALTE
    FRANC PAIN_SEIGLE TRESSE BISCOME CARTE_COLS DENTELLE MASQUE_FETE LENTILLE COLIS }

suite! { COLIS + 1; LAIT_PLAINE LAIT_MONTAGNE LAIT_ALPAGE PRESURE EMPRESURE_PLAINE EMPRESURE_MONTAGNE EMPRESURE_ALPAGE CAILLE_PLAINE CAILLE_MONTAGNE CAILLE_ALPAGE
    PATE_MOLLE_JEUNE PATE_MOLLE_MI_VIEILLE PATE_MOLLE_VIEILLE RACLER_JEUNE RACLER_MI_VIEUX RACLER_VIEUX ALPAGE_JEUNE ALPAGE_MI_VIEILLE ALPAGE_VIEILLE
    LAINE_NEZ_NOIR POMME_DE_TERRE POMME_DE_TERRE_CUITE GRAINS_SEIGLE GRAINS_ORGE GRAINS_EPEAUTRE GRAINES_LIN FIBRE_LIN GRAINES_CHOU CHOU GRAINES_POIREAU POIREAU OIGNON GRAINES_BETTERAVE BETTERAVE }

// La Suisse (M6, M8).
suite! { BETTERAVE + 1; RESSORT ROUAGE ECHAPPEMENT CADRAN BOITIER VERRE_CRISTAL MOUVEMENT MONTRE_POCHE MONTRE_LUNE MONTRE_REPETITION
    PIOLET CRAMPONS CORDE PITON COR_DES_ALPES
    MONTRE_LAQUEE PIOLET_ARETE CLOCHETTE_CIMES RIZ_GRATINE MONTRE_CHEMINOT SAC_GUIDE LUNETTES_NEIGE COUVERTURE_REFUGE BURGER_ALPAGE }

// Etape 3, avalanches et ski.
suite! { BURGER_ALPAGE + 1; RAQUETTES SKIS LUGE }
// Etape 3, alpage.
suite! { LUGE + 1; RAISIN SARMENT JUS_RAISIN CERISES ABRICOT NOIX CHATAIGNE CHATAIGNES_GRILLEES BULBE_SAFRAN SAFRAN GRAINES_GENTIANE RACINE_GENTIANE
    REMEDE_GENTIANE FAUX FOIN SONNAILLE }
// Etape 4, les gens.
suite! { SONNAILLE + 1;
    FEVES_TORREFIEES PATE_CACAO CHOCOLAT_NOIR CHOCOLAT_LAIT ROSTI EMINCE MUESLI SOUPE_ORGE CHOUCROUTE PAPET
    FILETS_PERCHE GATEAU_FROMAGE TAILLE MALAKOFF SOUPE_LEGUMES MACARONIS RACLETTE MERINGUES SERAC_GRILLE
    ASSIETTE_SECHEE CHOLERA TARTE_ABRICOTS RISOTTO_SAFRAN CAPUNS SOUPE_GRISONS VIANDE_GRISONS PIZOKEL TOURTE_NOIX
    POLENTA BRASATO PAIN_CHATAIGNES MINESTRONE TOURTE_PAIN PAIN_ANIS SOUPE_AOUT GATEAU_ROIS PELERINE_LODEN BREDZON
    SOULIERS_CLOUTES BONNET_NEZ_NOIR GANTS_GUIDE CABLE BILLET_MONTAGNE COR_POSTILLON PALET PLANCHETTE PIERRE_BERGER
    PIERRE_CURLING CARNET_SUISSE CHAUDRON_EMIGRANT MONTRE_TRAITE }
// Etape 5, legendes et liens.
suite! { MONTRE_TRAITE + 1; ARBALETE_TELL ESCARBOUCLE PIERRE_DRAGON CORNE_ROLLIBOCK CLEF_HORLOGER
    SERVANTE_THE SKIS_LAQUES CHOCOLAT_THE BOB GRANDE_CABINE PONT_SUSPENDU ACCORDEON TABLETTE_PACANES CHOCOLAT_ERABLE EXPRESS_CIMES BOUQUET_FINAL }
// Les richesses du sous-sol de la vraie Terre.
suite! { BOUQUET_FINAL + 1;
    ARGENT_BRUT ETAIN_BRUT PLOMB_BRUT ZINC_BRUT NICKEL_BRUT COBALT_BRUT CHROME_BRUT PLATINE_BRUT TITANE_BRUT TUNGSTENE_BRUT
    MOLYBDENE_BRUT MANGANESE_BRUT VANADIUM_BRUT NIOBIUM_BRUT TANTALE_BRUT ANTIMOINE_BRUT LITHIUM_BRUT URANIUM_BRUT TERRES_RARES_BRUT
    LINGOT_ARGENT LINGOT_ETAIN LINGOT_PLOMB LINGOT_ZINC LINGOT_NICKEL LINGOT_COBALT LINGOT_CHROME LINGOT_PLATINE LINGOT_TITANE
    LINGOT_ALUMINIUM LINGOT_TUNGSTENE LINGOT_MOLYBDENE LINGOT_MANGANESE LINGOT_VANADIUM LINGOT_NIOBIUM LINGOT_TANTALE LINGOT_ANTIMOINE
    LINGOT_LITHIUM LINGOT_URANIUM LINGOT_TERRES_RARES PHOSPHATE POTASSE GRAPHITE BARYTINE MAGNESITE MICA TALC KAOLIN AMIANTE ZIRCON
    BERYL CINABRE EMERAUDE RUBIS SAPHIR OPALE JADE AMETHYSTE TOPAZE GRENAT MERCURE GAZ_NATUREL }
suite! { GAZ_NATUREL + 1; MULTIMETRE ANALYSEUR LOT OSCILLOSCOPE CLE_MECANICIEN COURROIE OUVRAGE CHUTE BROUETTE CHARRETTE COMPOST_MUR }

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
    id >= OBJETS && (id < OBJETS_END || barque(id).is_some() || ema(id).is_some() || element(id).is_some() || mineral(id).is_some())
}

/// L'element, le mineral que cet objet porte.
#[inline]
pub fn element(id: Id) -> Option<&'static crate::planete::elements::Element> {
    if id < ELEMENTS { None } else { crate::planete::elements::de_objet(id) }
}
#[inline]
pub fn mineral(id: Id) -> Option<&'static crate::planete::mineraux::Mineral> {
    if id < MINERAUX { None } else { crate::planete::mineraux::de_objet(id) }
}

/// La creature de pays d'un ema.
#[inline]
pub fn ema(id: Id) -> Option<crate::mobs::Espece> {
    let e = PAYS + id.checked_sub(EMAS).filter(|k| *k < ELEMENTS - EMAS)?;
    crate::betes::fiche(e).map(|_| e)
}

#[inline]
pub fn objet_de(id: Id) -> Option<&'static Objet> {
    OBJETS_NEUFS.get(id.checked_sub(OBJETS)? as usize)
}

/// Tous les objets de pays qui ne sont pas des blocs, barques comprises.
pub fn objets() -> impl Iterator<Item = Id> {
    (OBJETS..OBJETS_END).chain(crate::woods::neuves().flat_map(|e| [barque_de(e, false), barque_de(e, true)])).chain(crate::betes::toutes().map(|e| EMAS + e - PAYS)).chain((ELEMENTS..).take(crate::planete::elements::COMBIEN)).chain((MINERAUX..).take(crate::planete::mineraux::tous().len()))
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
        replaceable: n.genre == Genre::Liquide,
        piston: if plante || matches!(n.genre, Genre::Lit | Genre::Cloche | Genre::Meuble | Genre::Plate | Genre::Liquide) { P_DETRUIT } else if matches!(n.genre, Genre::Machine | Genre::Piece) { P_BLOQUE } else { P_NORMAL },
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
        // « element_or », « mineral_talc », ou « talc » tout seul.
        .or_else(|| crate::planete::elements::tous().iter().position(|e| e.mot == mot).map(|k| ELEMENTS + k as Id))
        .or_else(|| crate::planete::mineraux::rang(mot.strip_prefix("mineral_").unwrap_or(mot)).map(|k| MINERAUX + k as Id))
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
        Genre::Cloche | Genre::Meuble | Genre::Machine => Shape::Pod,
        Genre::Vitre => Shape::Pane,
        Genre::Cloture => Shape::Fence,
        Genre::Piece => Shape::Pod,
        Genre::Plate => Shape::Flat,
        Genre::Liquide => Shape::Fluid,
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

/// Un meuble ou une machine : ses boites sont dans `usa::meubles`.
pub fn meuble_de(b: B) -> bool {
    matches!(genre(b), Some(Genre::Meuble | Genre::Machine))
}

pub fn machine_de(b: B) -> bool {
    genre(b) == Some(Genre::Machine)
}

/// Un vitrail : translucide, comme une cloison shoji teinte.
pub fn vitrail_de(b: B) -> bool {
    matches!(b, VITRAIL_ROSE | VITRAIL_BLEU | VITRAIL_DORE | VITRAIL_ALPESTRE)
}

/// La meta d'un poste a cinq dessins qui montre le cinquieme (l'automate a figure, en plein geste).
pub const GESTE: u8 = 4;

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
                // Un poste a cinq dessins (l'automate) montre le cinquieme quand sa meta porte `GESTE`.
                _ if cote == face => 3 + (n.textures > 4 && m & GESTE != 0) as Tile,
                _ => 1,
            }
        }
        // Le lit : la courtepointe, le bois, l'icone. La cloche : ses flancs, son dessus, l'icone.
        Genre::Lit | Genre::Vitre | Genre::Cloture | Genre::Piece | Genre::Plate | Genre::Liquide => 0,
        // Un meuble d'un seul morceau de texture : celle de sa plus grande boite (ses eclats, son bruit de pas).
        Genre::Meuble | Genre::Machine => return Some(crate::usa::meubles::teinte(b, f)),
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
    if id >= ELEMENTS {
        return element(id).map(|_| T_ELEMENTS + id - ELEMENTS).or_else(|| mineral(id).map(|_| T_MINERAUX + id - MINERAUX));
    }
    if id >= BARQUES {
        return barque(id).map(|_| T_BARQUES + id - BARQUES);
    }
    if matches!(genre(id), Some(Genre::Lit | Genre::Cloche)) {
        return Some(T_BLOCS + (id - BLOCS) * 16 + 2);
    }
    if meuble_de(id) {
        return Some(crate::usa::meubles::teinte(id, 4));
    }
    // Un buisson se montre mur.
    if agee(id) {
        return Some(T_BLOCS + (id - BLOCS) * 16 + 3);
    }
    objet_de(id).map(|_| T_OBJETS + id - OBJETS)
}

/// Un habit d'un pays (la case ou il se porte, ses points d'armure) : ceux des USA, les crampons de la Suisse.
pub fn habit(id: Id) -> Option<(u8, f64)> {
    crate::usa::habits::habit(id).or_else(|| crate::suisse::montagne::habit(id)).or_else(|| crate::suisse::ski::habit(id)).or_else(|| crate::suisse::habits::habit(id))
}

/// Ce qui raccommode un habit d'un pays a l'enclume.
pub fn raccommode(id: Id) -> Option<Id> {
    crate::usa::habits::raccommode(id).or_else(|| crate::suisse::montagne::raccommode(id)).or_else(|| crate::suisse::habits::raccommode(id))
}

/// Le nom affiche d'un bloc ou d'un objet de pays.
pub fn nom(id: Id) -> Option<String> {
    if let Some(e) = element(id) {
        return Some(format!("Élément : {} ({})", e.noms[0], e.symbole));
    }
    if let Some(m) = mineral(id) {
        return Some(format!("Minéral : {}", m.noms[0]));
    }
    if let Some((e, malle)) = barque(id) {
        let bois = crate::woods::essence_name(e);
        let de = if bois.starts_with(['a', 'e', 'i', 'o', 'u', 'é']) { "d'" } else { "de " };
        return Some(format!("Barque {de}{bois}{}", if malle { " à malle" } else { "" }));
    }
    objet_de(id).map(|o| o.nom).or_else(|| neuf(id).map(|n| n.nom)).map(str::to_string)
}

/// Le pays d'une chose qu'un autre pays que le Japon apporte (« usa », « suisse ») ; None pour les choses du Japon.
pub fn pays_de(id: Id) -> Option<&'static str> {
    if let Some(e) = crate::woods::of(id).map(|x| x.1).filter(|e| *e >= crate::woods::PREMIERE).or_else(|| barque(id).map(|b| b.0)) {
        return crate::woods::neuve(e).map(|n| n.pays);
    }
    if let Some((f, _)) = crate::ishi::of(id).filter(|(f, _)| *f >= crate::ishi::SEVENTH) {
        return Some(crate::ishi::pays_de(f));
    }
    if id >= ELEMENTS && est_objet(id) {
        return Some("terre");
    }
    objet_de(id).map(|o| o.pays).or_else(|| neuf(id).map(|n| n.pays)).or_else(|| ema(id).and_then(crate::betes::nation).map(|n| n.mot))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les constantes suivent les tables, et rien ne se recouvre.
    #[test]
    fn les_tables_et_les_numeros_s_accordent() {
        assert_eq!((neuf(CLOCHE).unwrap().mot, neuf(PLANT_MANOOMIN).unwrap().mot, neuf(BARRAGE).unwrap().mot, neuf(DERRICK).unwrap().mot, neuf(CERF_VOLANT).unwrap().mot, HERBE_BRULEE + 1), ("cloche", "plant_de_manoomin", "barrage_de_castor", "derrick", "cerf_volant_d_orage", BLOCS_END));
        assert_eq!((neuf(POMMES_DE_TERRE).unwrap().pays, neuf(MEULE_ALPAGE).unwrap().mot, objet_de(LAIT_PLAINE).unwrap().mot, objet_de(BETTERAVE).unwrap().pays), ("suisse", "meule_d_alpage", "seau_de_lait_de_plaine", "suisse"));
        assert_eq!((objet_de(BAIES_CANNEBERGE).unwrap().mot, objet_de(GUMBO).unwrap().mot, objet_de(SONNETTE).unwrap().mot, objet_de(IMPERMEABLE).unwrap().mot, objet_de(PAPIER_CHIFFON).unwrap().mot, COMPOST_MUR + 1), ("baies_de_canneberge", "gumbo", "sonnette_de_crotale", "impermeable", "papier_de_chiffon", OBJETS_END));
        assert_eq!((neuf(ETABLI_HORLOGER).unwrap().pays, neuf(BORNE).unwrap().mot, objet_de(MOUVEMENT).unwrap().mot, objet_de(COR_DES_ALPES).unwrap().pays), ("suisse", "borne", "mouvement_d_horlogerie", "suisse"));
        assert!(places().enumerate().all(|(k, b)| place(b) == Some(k)));
        assert!(place(PAYS).is_none() && place(BLOCS_END).is_none() && place(crate::woods::NEUVES_END).is_none());
        let mots: std::collections::HashSet<_> = blocs().map(|b| props(b).unwrap().key).collect();
        assert_eq!(mots.len(), blocs().count());
        assert!(blocs().all(|b| par_mot(props(b).unwrap().key) == Some(b) && !crate::items::name(b).is_empty()));
        assert!(objets().all(|o| !crate::items::name(o).is_empty() && icone(o).is_some() && crate::props::props(o).is_none()));
    }
}
