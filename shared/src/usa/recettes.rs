//! Les recettes des USA : la maconnerie et les toits (lot O2), la cuisine des champs et des betes (V3, V8), les outils
//! (O6), les postes des metiers (H5) et les six premieres recettes croisees (O10). Elles se font partout ; seules les
//! matieres viennent d'ailleurs.
use crate::apport::*;
use crate::blocks::*;
use crate::craft::{add, add_any, logs_of, Recipe, ANY_PLANKS, ANY_WOOD_SLAB};
use crate::ishi::{self, *};
use crate::items::{self, Id, *};
use crate::woods;

/// Les roches d'Amerique qui valent la pierre de muraille pour les outils et le four.
pub const ROCHES: [usize; 5] = [GRANITE_GRIS, GRES_ROUGE, GRES_CREME, CALCAIRE, ARDOISE_BLEUE];

/// Les trente recettes croisees (lots O10 a O12) : l'objet, sa matiere du Japon, sa matiere des USA. L'email est la
/// pour ses seize couleurs.
pub fn liste_croisee() -> [(Id, Id, Id); 30] {
    [
        (BOUSSOLE_RIVES, items::PEARL, TURQUOISE),
        (ATLAS, items::WASHI, CUIR_BISON),
        (SAC_COUCHAGE, GOZA as Id, COTON_FIL),
        (BATTE_LAQUEE, URUSHI_KAI as Id, BATTE),
        (SOUDURE, items::TAMAHAGANE, BORAX),
        (POP_CORN, items::SOY_BEANS, GRAINS_MAIS),
        (TELEGRAPHE_PORTAILS as Id, BAMBOO as Id, PETROLE),
        (MALLE_JUMELLE as Id, URUSHI_KAI as Id, woods::log(woods::HICKORY) as Id),
        (MONTGOLFIERE, items::WASHI, COTON_FIL),
        (CANOE_LAQUE, URUSHI_KAI as Id, ECORCE_BOULEAU),
        (WAGON_SALON, woods::planks(woods::SUGI) as Id, TOILE_CIREE),
        (LOCO_PACIFIQUE, items::TAMAHAGANE, PETROLE),
        (SELLE_ETRIERS, URUSHI_KAI as Id, CUIR_BISON),
        (MANTEAU_PLUIE, WARA as Id, TOILE_CIREE),
        (EMAIL as Id, ishi::block(ishi::SEKIEI) as Id, BORAX),
        (SHOJI_VERRE as Id, woods::planks(woods::SUGI) as Id, BORAX),
        (PANNEAU_SERRE as Id, BAMBOO as Id, BORAX),
        (VASE_TURQUOISE as Id, URUSHI_KAI as Id, TURQUOISE),
        (BAIN_BOIS as Id, woods::planks(woods::HINOKI) as Id, woods::planks(woods::SEQUOIA_COTIER) as Id),
        (LAMPE_TEMPETE as Id, items::WASHI, PETROLE),
        (HANABI_VERT, items::IO, BORAX),
        (CERF_VOLANT as Id, BAMBOO as Id, COTON_FIL),
        (COURTEPOINTE as Id, SATSUKI as Id, COTON_FIL),
        (COMPOST, HAIGOKE as Id, GYPSE as Id),
        (BOITE_MUSIQUE as Id, BAMBOO as Id, woods::planks(woods::ERABLE) as Id),
        (TABLE_BILLES as Id, BAMBOO as Id, woods::planks(woods::ERABLE) as Id),
        (BENTO_VOYAGEUR, items::COOKED_RICE, DINDE_ROTIE),
        (ROULEAU_AVOCAT, items::NORI, AVOCAT),
        (DAIFUKU, items::MOCHI, BAIES_CANNEBERGE),
        (CREPES_THE, items::DRIED_TEA, SIROP_ERABLE),
    ]
}

pub fn toutes(v: &mut Vec<Recipe>) {
    maconnerie(v);
    cuisine(v);
    outils(v);
    postes(v);
    croisees(v);
    meubles(v);
    ville(v);
    machines(v);
    plats(v);
    habits(v);
    fetes(v);
    // Les villages (H2) : le lit a courtepointe, la cloche d'ecole.
    add(v, &["CCC", "PPP"], &[('C', COTON_FIL), ('P', ANY_PLANKS)], LIT as Id, 1);
    add(v, &["PPP", " C ", "CCC"], &[('P', ANY_PLANKS), ('C', COPPER_INGOT)], CLOCHE as Id, 1);
}

fn carre(v: &mut Vec<Recipe>, de: Id, vers: Id, n: u8) {
    add(v, &["MM", "MM"], &[('M', de)], vers, n);
}

/// Neuf pour un bloc, et retour.
fn botte(v: &mut Vec<Recipe>, objet: Id, bloc: Id) {
    add(v, &["XXX", "XXX", "XXX"], &[('X', objet)], bloc, 1);
    add(v, &["X"], &[('X', bloc)], objet, 9);
}

fn maconnerie(v: &mut Vec<Recipe>) {
    let b = |k: usize| ishi::block(k) as Id;
    carre(v, b(GRANITE_GRIS), b(GRANITE_GRIS_TAILLE), 4);
    carre(v, b(GRES_ROUGE), b(GRES_ROUGE_TAILLE), 4);
    carre(v, b(CALCAIRE), b(CALCAIRE_TAILLE), 4);
    carre(v, b(ARDOISE_BLEUE), b(TOIT_ARDOISE), 4);
    // L'adobe : argile, sable et paille ; le stuc : platre et sable.
    add_any(v, &[NENDO as Id, SAND as Id, GERBE_BLE], b(ADOBE), 4);
    add_any(v, &[TERRE_ROUGE as Id, SAND as Id, GERBE_BLE], b(ADOBE), 4);
    add_any(v, &[b(PLATRE), SAND as Id], b(STUC), 2);
    add(v, &["NNN", "NNN"], &[('N', IRON_NUGGET)], b(TOLE_ONDULEE), 4);
    add(v, &["S S", " S "], &[('S', SUYAKI as Id)], b(TUILE_RONDE), 4);
    carre(v, ANY_WOOD_SLAB, b(BARDEAUX), 4);
    // Le clin : huit planches autour d'une teinture.
    for c in 0..16u8 {
        add(v, &["PPP", "PDP", "PPP"], &[('P', ANY_PLANKS), ('D', crate::dyes::dye(c))], b(CLIN + c as usize), 8);
    }
    for e in woods::neuves() {
        add(v, &["LLL"], &[('L', woods::log(e) as Id)], RONDINS as Id, 6);
    }
    botte(v, TURQUOISE, BLOC_TURQUOISE as Id);
    botte(v, BORAX, BLOC_BORAX as Id);
    botte(v, COTON_FIL, BALLE_COTON as Id);
    botte(v, GERBE_BLE, BOTTE_BLE as Id);
    add(v, &["O", "S"], &[('O', PETROLE), ('S', STICK)], TORCH as Id, 4);
}

fn cuisine(v: &mut Vec<Recipe>) {
    add_any(v, &[EPI_MAIS], GRAINS_MAIS, 2);
    add_any(v, &[COURGE_FRUIT], GRAINES_COURGE, 2);
    add(v, &["GGG"], &[('G', GERBE_BLE)], PAIN, 1);
    add(v, &["GGG"], &[('G', GRAINS_MAIS)], PAIN_MAIS, 1);
    add_any(v, &[EPI_MAIS, HARICOTS, COURGE_FRUIT, BOWL], SOUPE_TROIS_SOEURS, 1);
    add_any(v, &[BISON_GRILLE, BAIES_CANNEBERGE, SEL], PEMMICAN, 2);
    // Les vergers et les cultures du sud (V4, V5), le manoomin et l'erable (V6).
    add_any(v, &[GOMBO, TOMATE, PIMENT, ALLIGATOR_GRILLE, BOWL], GUMBO, 1);
    add_any(v, &[GOMBO, TOMATE, PIMENT, CRABE_CUIT, BOWL], GUMBO, 1);
    add_any(v, &[AVOCAT, TOMATE, PIMENT], GUACAMOLE, 1);
    add(v, &["NNN", " S ", " G "], &[('N', NOIX_PECAN), ('S', SIROP_ERABLE), ('G', GERBE_BLE)], TARTE_PECANS, 2);
    add(v, &["MMM", " S ", " G "], &[('M', MYRTILLES), ('S', SIROP_ERABLE), ('G', GERBE_BLE)], TARTE_MYRTILLES, 1);
    add(v, &["GSG"], &[('G', GERBE_BLE), ('S', SIROP_ERABLE)], CREPES, 2);
    add_any(v, &[MANOOMIN, MANOOMIN, MANOOMIN, BOWL], BOL_MANOOMIN, 1);
    // La fourrure tient lieu de cuir ; quatre barrages de castor se redressent en batons.
    add_any(v, &[FOURRURE, FOURRURE], LEATHER, 1);
    carre(v, STICK, BARRAGE as Id, 1);
    // Le coton file : de la ficelle ; quatre, une etoffe blanche.
    add_any(v, &[COTON_FIL], STRING, 2);
    carre(v, COTON_FIL, crate::dyes::wool(crate::dyes::WHITE) as Id, 1);
}

fn outils(v: &mut Vec<Recipe>) {
    let hickory = logs_of(woods::HICKORY);
    add(v, &["SS ", "SL ", "  S"], &[('S', STRING), ('L', LEATHER)], LASSO, 1);
    add(v, &["C C", " C "], &[('C', COPPER_INGOT)], BATEE, 1);
    add(v, &["III", "IH ", " H "], &[('I', IRON_INGOT), ('H', hickory)], HACHE_BUCHERON, 1);
    add(v, &["IL", " S"], &[('I', IRON_INGOT), ('L', LEATHER), ('S', STICK)], TOMAHAWK, 1);
    add(v, &["I", "L"], &[('I', IRON_INGOT), ('L', LEATHER)], COUTEAU, 1);
    add(v, &["  I", " SF", "S F"], &[('I', IRON_INGOT), ('S', STICK), ('F', STRING)], HARPON, 1);
    add(v, &["H", "H", "S"], &[('H', hickory), ('S', STICK)], BATTE, 1);
}

/// Chaque poste : deux matieres du metier sur quatre planches.
fn postes(v: &mut Vec<Recipe>) {
    let g = ishi::block(GRANITE_GRIS) as Id;
    for (poste, a, b) in [
        (POSTE_FERMIER, GRAINES_TOURNESOL, GRAINES_TOURNESOL),
        (POSTE_FORGERON, IRON_INGOT, BORAX),
        (POSTE_MARCHAND, COTON_FIL, COPPER_INGOT),
        (POSTE_MENUISIER, IRON_INGOT, logs_of(woods::HICKORY)),
        (POSTE_ELEVEUR, LEATHER, GERBE_BLE),
        (POSTE_MEUNIER, g, g),
        (POSTE_TISSERAND, COTON_FIL, COTON_FIL),
        (POSTE_TRAPPEUR, CUIR_BISON, STICK),
        (POSTE_ORPAILLEUR, COPPER_INGOT, GRAVEL as Id),
        (POSTE_DOCTEUR, ECHINACEE as Id, GLASS as Id),
        (POSTE_INSTITUTRICE, BOOK, ishi::block(ARDOISE_BLEUE) as Id),
        (POSTE_TELEGRAPHISTE, COPPER_INGOT, VOLT_DUST),
        (POSTE_CUISINIER, IRON_INGOT, FURNACE as Id),
        (CASIER_HOMARDS, STRING, STRING),
        (PIANO, GOLD_INGOT, STRING),
        (SIGNAL, IRON_INGOT, crate::dyes::dye(crate::dyes::RED)),
    ] {
        add(v, &["AB", "PP", "PP"], &[('A', a), ('B', b), ('P', ANY_PLANKS)], poste as Id, 1);
    }
}

/// La maison et la campagne (O3).
fn meubles(v: &mut Vec<Recipe>) {
    let hickory = logs_of(woods::HICKORY);
    let rouge = crate::dyes::dye(crate::dyes::RED);
    add(v, &["P P", "PPP", "S S"], &[('P', ANY_PLANKS), ('S', hickory)], FAUTEUIL_BASCULE as Id, 1);
    add(v, &["W", "I", "I"], &[('W', crate::dyes::wool(crate::dyes::RED) as Id), ('I', IRON_INGOT)], TABOURET as Id, 2);
    add(v, &["S  ", "PP ", "SS "], &[('P', ANY_PLANKS), ('S', STICK)], CHAISE as Id, 2);
    add(v, &["PPP", "PPP", "I I"], &[('P', ANY_PLANKS), ('I', IRON_INGOT)], BANC as Id, 2);
    add(v, &["PPP", "SSS", "S S"], &[('P', ANY_PLANKS), ('S', STICK)], TABLE_FERME as Id, 2);
    add(v, &["BBB", "PPP"], &[('B', ishi::block(PLATRE) as Id), ('P', ANY_PLANKS)], PLAN_CUISINE as Id, 3);
    add(v, &["PGP", "PRP", "PGP"], &[('P', ANY_PLANKS), ('G', GOLD_INGOT), ('R', items::WADOKEI)], HORLOGE_HAUTE as Id, 1);
    add(v, &["P P", "PPP", "G G"], &[('P', ishi::block(PLATRE) as Id), ('G', GOLD_INGOT)], BAIGNOIRE as Id, 1);
    add(v, &["G", "O", "C"], &[('G', GLASS as Id), ('O', PETROLE), ('C', COPPER_INGOT)], LAMPE_PETROLE as Id, 2);
    add(v, &["III", "IRI", " S "], &[('I', IRON_NUGGET), ('R', rouge), ('S', STICK)], BOITE_LETTRES as Id, 1);
    add(v, &[" I ", "INI", " N "], &[('I', IRON_INGOT), ('N', IRON_NUGGET)], GIROUETTE as Id, 1);
    add(v, &["P P", "PPP"], &[('P', hickory)], ABREUVOIR as Id, 1);
    add(v, &["II ", "IB ", "I  "], &[('I', IRON_INGOT), ('B', BUCKET)], POMPE as Id, 1);
    add(v, &[" K ", "GCG", " S "], &[('K', KABOCHA as Id), ('G', GERBE_BLE), ('C', crate::dyes::wool(crate::dyes::RED) as Id), ('S', STICK)], EPOUVANTAIL as Id, 1);
    add(v, &["SSS", "SIS", "SSS"], &[('S', STICK), ('I', IRON_INGOT)], ROUE_CHARIOT as Id, 1);
    add(v, &["LSL", "LSL"], &[('L', hickory), ('S', STICK)], CLOTURE_RANCH as Id, 6);
    add(v, &["NSN", "NSN"], &[('N', IRON_NUGGET), ('S', STRING)], BARBELE as Id, 8);
}

/// La ville (O4) : le beton, le chrome, la fonte, les vitraux et les enseignes.
fn ville(v: &mut Vec<Recipe>) {
    let b = |k: usize| ishi::block(k) as Id;
    let pierre = |k: usize| ishi::block(k) as Id;
    add_any(v, &[pierre(CALCAIRE), GRAVEL as Id, SAND as Id, NENDO as Id], b(BETON), 8);
    add_any(v, &[b(BRIQUE_ROUGE), COAL], b(BRIQUE_BRUNE), 1);
    add(v, &["GKG", "KGK", "GKG"], &[('G', pierre(GRANITE_GRIS)), ('K', COAL)], b(GRANITE_NOIR), 5);
    add_any(v, &[b(PLATRE), GLASS as Id], b(CARREAUX_METRO), 2);
    add(v, &["SSS", "SBS", "SSS"], &[('S', SUYAKI as Id), ('B', BORAX)], b(TERRE_CUITE), 8);
    // O15 : ce qu'il faut pour aller loin sans quitter les USA. Le papier de chiffon fait des livres et des cartes, pas
    // les objets des deux rives : ceux-la veulent du vrai washi.
    add(v, &["CCC"], &[('C', COTON_FIL)], PAPIER_CHIFFON, 3);
    add_any(v, &[PAPIER_CHIFFON, PAPIER_CHIFFON, PAPIER_CHIFFON, LEATHER], BOOK, 1);
    add(v, &["PPP", "PCP", "PPP"], &[('P', PAPIER_CHIFFON), ('C', HOIBAN)], EZU_SHIRO, 1);
    // Le noir de fumee fait l'encre ; la cochenille des figuiers, le rouge ; le brou des noix de pecan, le brun.
    add_any(v, &[crate::craft::ANY_COAL, PETROLE], INK_SAC, 2);
    add_any(v, &[FIGUE_BARBARIE], crate::dyes::dye(crate::dyes::RED), 1);
    add_any(v, &[GRAINES_TOURNESOL], crate::dyes::dye(crate::dyes::YELLOW), 1);
    add_any(v, &[NOIX_PECAN], crate::dyes::dye(crate::dyes::BROWN), 1);
    // Le goudron colle : une corde de marin, un poussoir.
    add(v, &["TT ", "TG ", "  T"], &[('T', COTON_FIL), ('G', PETROLE)], TSUNA, 2);
    add(v, &["O", "K"], &[('O', PETROLE), ('K', PISTON as Id)], STICKY_PISTON as Id, 1);
    add_any(v, &[IRON_INGOT, IRON_INGOT, BORAX], CHROME as Id, 4);
    // Les cabines se posent l'une au-dessus de l'autre, a quarante-huit blocs au plus.
    add(v, &["CCC", "CVC", "CCC"], &[('C', CHROME as Id), ('V', VOLT_DUST)], ASCENSEUR as Id, 2);
    add(v, &["INI", "N N", "INI"], &[('I', IRON_INGOT), ('N', COAL)], FONTE_OUVRAGEE as Id, 8);
    add(v, &["OOO", "GGG"], &[('O', GOLD_NUGGET), ('G', b(GRANITE_NOIR))], FRISE_DECO as Id, 3);
    add_any(v, &[PETROLE, GRAVEL as Id, SAND as Id], BITUME as Id, 8);
    // L'asphalte du Jura fait la meme route lisse que le petrole (A5) ; le cristal de roche se met en bloc.
    add_any(v, &[ASPHALTE, GRAVEL as Id, SAND as Id], BITUME as Id, 8);
    // Et comme le petrole, il fait l'encre et la colle : une partie suisse ne doit rien aux autres pays (M18).
    add_any(v, &[crate::craft::ANY_COAL, ASPHALTE], INK_SAC, 2);
    add(v, &["O", "K"], &[('O', ASPHALTE), ('K', PISTON as Id)], STICKY_PISTON as Id, 1);
    add(v, &["CC", "CC"], &[('C', CRISTAL_ROCHE)], BLOC_CRISTAL as Id, 1);
    add_any(v, &[BLOC_CRISTAL as Id], CRISTAL_ROCHE, 4);
    for (e, c) in [(ENSEIGNE_ROUGE, crate::dyes::RED), (ENSEIGNE_BLEUE, crate::dyes::BLUE), (ENSEIGNE_DOREE, crate::dyes::YELLOW)] {
        add(v, &["GGG", "GDG", "VVV"], &[('G', GLASS as Id), ('D', crate::dyes::dye(c)), ('V', VOLT_DUST)], e as Id, 4);
    }
    add(v, &["NNN", "INI"], &[('N', IRON_NUGGET), ('I', IRON_INGOT)], GRILLE_FONTE as Id, 8);
    for (e, c) in [(VITRAIL_ROSE, crate::dyes::PINK), (VITRAIL_BLEU, crate::dyes::BLUE), (VITRAIL_DORE, crate::dyes::YELLOW)] {
        add(v, &["GNG", "NDN", "GNG"], &[('G', GLASS as Id), ('N', IRON_NUGGET), ('D', crate::dyes::dye(c))], e as Id, 8);
    }
    add(v, &["L", "F", "F"], &[('L', LAMPE_PETROLE as Id), ('F', FONTE_OUVRAGEE as Id)], REVERBERE as Id, 1);
    add(v, &[" O ", "GVG"], &[('O', GOLD_INGOT), ('G', GLASS as Id), ('V', VOLT_DUST)], PLAFONNIER as Id, 2);
    add(v, &[" N ", "IBI", " I "], &[('N', IRON_NUGGET), ('I', IRON_INGOT), ('B', WATER_BUCKET)], BOUCHE_INCENDIE as Id, 2);
}

fn machines(v: &mut Vec<Recipe>) {
    let hickory = logs_of(woods::HICKORY);
    let granit = ishi::block(GRANITE_GRIS) as Id;
    add(v, &["HIH", "HBH", "HPH"], &[('H', hickory), ('I', IRON_INGOT), ('B', BUCKET), ('P', ANY_PLANKS)], PRESSE_POMMES as Id, 1);
    add(v, &["III", "BBB", "BFB"], &[('I', IRON_INGOT), ('B', ishi::block(BRIQUE_ROUGE) as Id), ('F', FURNACE as Id)], EVAPORATEUR as Id, 1);
    add(v, &["GIG", "G G", "HHH"], &[('G', granit), ('I', IRON_INGOT), ('H', hickory)], MOULIN_MAIS as Id, 1);
    add(v, &["III", "IFI", "H H"], &[('I', IRON_INGOT), ('F', FURNACE as Id), ('H', hickory)], FUMOIR as Id, 1);
    add(v, &["I I", "III", "GFG"], &[('I', IRON_INGOT), ('F', FURNACE as Id), ('G', granit)], FRITEUSE as Id, 1);
    add(v, &["SSS", "FFF", "SSS"], &[('S', STICK), ('F', STRING)], SECHOIR as Id, 1);
    add(v, &["II ", "IC ", "PPP"], &[('I', IRON_INGOT), ('C', COTON_FIL), ('P', ANY_PLANKS)], MACHINE_COUDRE as Id, 1);
    add(v, &["HIH", "HIH", "HBH"], &[('H', hickory), ('I', IRON_INGOT), ('B', BUCKET)], DERRICK as Id, 1);
}

/// Les plats (O8) : fumes, frits ou seches par les machines, ou montes a l'etabli.
fn plats(v: &mut Vec<Recipe>) {
    add_any(v, &[PALOURDES, PALOURDES, PATATE_DOUCE, MILK_BUCKET, BOWL], CHAUDREE, 1);
    add_any(v, &[HOMARD_CUIT, MILK_BUCKET, SEL], HOMARD_BEURRE, 1);
    add(v, &["PPP", " S ", " F "], &[('P', APPLE), ('S', SIROP_ERABLE), ('F', FARINE)], TARTE_POMMES, 2);
    add(v, &["CCC", " S ", " F "], &[('C', COURGE_ROTIE), ('S', SIROP_ERABLE), ('F', FARINE)], TARTE_COURGE, 2);
    add_any(v, &[BAIES_CANNEBERGE, BAIES_CANNEBERGE, SIROP_ERABLE, BOWL], SAUCE_CANNEBERGES, 1);
    add_any(v, &[FARINE, FARINE, SAUCISSE, MILK_BUCKET], BISCUITS, 3);
    add_any(v, &[HARICOTS, HARICOTS, SAUCISSE, BOWL], YEUX_NOIRS, 1);
    add_any(v, &[COOKED_RICE, SAUCISSE, CRABE_CUIT, TOMATE, PIMENT, BOWL], JAMBALAYA, 1);
    add_any(v, &[BOL_MANOOMIN, SAUCISSE, CRABE_CUIT, TOMATE, PIMENT], JAMBALAYA, 1);
    add_any(v, &[BOEUF_GRILLE, HARICOTS, TOMATE, PIMENT, BOWL], CHILI, 1);
    add_any(v, &[BISON_GRILLE, HARICOTS, TOMATE, PIMENT, BOWL], CHILI, 1);
    add_any(v, &[HARICOTS, HARICOTS, BOEUF_SECHE, SIROP_ERABLE, BOWL], HARICOTS_COWBOY, 1);
    add(v, &["SS"], &[('S', SEMOULE)], GALETTE, 2);
    add_any(v, &[SEMOULE, SEMOULE, PORC_GRILLE, PIMENT], TAMALES, 2);
    add_any(v, &[PIMENT, PIMENT, PORC_GRILLE, PATATE_DOUCE, BOWL], RAGOUT_PIMENT, 1);
    add_any(v, &[MANOOMIN, MANOOMIN, MYRTILLES, BAIES_CANNEBERGE, BOWL], MANOOMIN_BAIES, 1);
    add(v, &["S", "P"], &[('S', RAW_SAKE), ('P', woods::planks(woods::SEQUOIA) as Id)], SAUMON_PLANCHE, 1);
    add(v, &[" F ", "TBT", " F "], &[('F', FARINE), ('T', TOMATE), ('B', BOEUF_GRILLE)], HAMBURGER, 2);
    add(v, &["FSF"], &[('F', FARINE), ('S', SAUCISSE)], HOT_DOG, 1);
    add(v, &[" F ", "F F", " F "], &[('F', FARINE)], BAGEL, 3);
    add(v, &["MTM", "FFF"], &[('M', FROMAGE), ('T', TOMATE), ('F', FARINE)], PIZZA, 2);
    add(v, &["FFF"], &[('F', FARINE)], LEVAIN, 2);
    add_any(v, &[MIKAN, MIKAN, AVOCAT, BOWL], SALADE_AGRUMES, 1);
    add_any(v, &[MILK_BUCKET, MYRTILLES, SIROP_ERABLE, TOKKURI], MILK_SHAKE, 1);
    add_any(v, &[SIROP_ERABLE, WATER_BUCKET, TOKKURI, TOKKURI, TOKKURI], SODA, 3);
    add(v, &["S", "A", "B"], &[('S', SIROP_ERABLE), ('A', APPLE), ('B', STICK)], POMME_AMOUR, 1);
    add_any(v, &[SIROP_ERABLE, SIROP_ERABLE, BAIES_CANNEBERGE, MYRTILLES], BONBONS, 8);
    // Le plat de fete, a partager : la dinde, la sauce, le pain, les tartes.
    add(v, &["SDS", "PTP", "CCC"], &[('S', SAUCE_CANNEBERGES), ('D', DINDE_ROTIE), ('P', PATATE_DOUCE_ROTIE), ('T', TARTE_COURGE), ('C', PAIN_MAIS)], FESTIN as Id, 1);
}

/// Les vetements et les vehicules (O7).
fn habits(v: &mut Vec<Recipe>) {
    add(v, &[" L ", "LLL"], &[('L', LEATHER)], CHAPEAU, 1);
    add(v, &["B B", "BBB", "BBB"], &[('B', CUIR_BISON)], MANTEAU_BISON, 1);
    let bleu = crate::dyes::wool(crate::dyes::BLUE) as Id;
    add(v, &["BBB", "BNB", "B B"], &[('B', bleu), ('N', COPPER_INGOT)], SALOPETTE, 1);
    add(v, &["L L", "LNL"], &[('L', LEATHER), ('N', COPPER_INGOT)], SANTIAGS, 1);
    add_any(v, &[crate::dyes::wool(crate::dyes::YELLOW) as Id, HUILE], TOILE_CIREE, 2);
    add(v, &["T T", "TTT", "TTT"], &[('T', TOILE_CIREE)], IMPERMEABLE, 1);
    add(v, &["E E", "EEE"], &[('E', ECORCE_BOULEAU)], CANOE_ECORCE, 1);
    let blanc = crate::dyes::wool(crate::dyes::WHITE) as Id;
    add(v, &["WWW", "PCP", "R R"], &[('W', blanc), ('P', ANY_PLANKS), ('C', CHEST as Id), ('R', ROUE_CHARIOT as Id)], CHARIOT_BACHE, 1);
}

/// Les jeux, les fetes et le carnet (H14 a H17).
fn fetes(v: &mut Vec<Recipe>) {
    add(v, &[" L ", "LSL", " L "], &[('L', LEATHER), ('S', STRING)], BALLE, 2);
    add(v, &["P P", "PPP"], &[('P', crate::dyes::carpet(crate::dyes::WHITE) as Id)], BASE_BASEBALL as Id, 4);
    add(v, &["  S", " F ", "L  "], &[('S', STICK), ('F', STRING), ('L', LEATHER)], BANJO, 1);
    add(v, &["VGY"], &[('V', crate::dyes::dye(crate::dyes::PURPLE)), ('G', crate::dyes::dye(crate::dyes::GREEN)), ('Y', crate::dyes::dye(crate::dyes::YELLOW))], COLLIER_PERLES, 4);
    add(v, &["I I", "I I", "NIN"], &[('I', IRON_INGOT), ('N', IRON_NUGGET)], FER_LANCER, 4);
    add(v, &["G G", "GGG", " G "], &[('G', GOLD_INGOT)], COUPE as Id, 1);
    add_any(v, &[BOOK, TURQUOISE], CARNET, 1);
}

fn croisees(v: &mut Vec<Recipe>) {
    add(v, &[" T ", "TPT", " T "], &[('T', TURQUOISE), ('P', PEARL)], BOUSSOLE_RIVES, 1);
    add(v, &["CWC", "WWW", "CWC"], &[('C', CUIR_BISON), ('W', WASHI)], ATLAS, 1);
    add(v, &["CCC", "GGG"], &[('C', COTON_FIL), ('G', GOZA as Id)], SAC_COUCHAGE, 1);
    add_any(v, &[BATTE, URUSHI_KAI as Id], BATTE_LAQUEE, 1);
    add_any(v, &[TAMAHAGANE, BORAX, BORAX], SOUDURE, 2);
    add_any(v, &[SOY_BEANS, GRAINS_MAIS, GRAINS_MAIS], POP_CORN, 2);
    let (bambou, urushi) = (BAMBOO as Id, URUSHI_KAI as Id);
    let (sugi, hinoki, erable) = (woods::planks(woods::SUGI) as Id, woods::planks(woods::HINOKI) as Id, woods::planks(woods::ERABLE) as Id);
    let (hickory, sequoia) = (woods::log(woods::HICKORY) as Id, woods::planks(woods::SEQUOIA_COTIER) as Id);
    // Le voyage et le lien (O12). Le telegraphe et la malle naissent par paires.
    add(v, &["BCB", "VPV", "BCB"], &[('B', bambou), ('C', COPPER_INGOT), ('V', VOLT_DUST), ('P', PETROLE)], TELEGRAPHE_PORTAILS as Id, 2);
    add(v, &["UHU", "HEH", "UHU"], &[('U', urushi), ('H', hickory), ('E', PEARL)], MALLE_JUMELLE as Id, 2);
    add(v, &["WCW", "CSC", "BFB"], &[('W', WASHI), ('C', COTON_FIL), ('S', STRING), ('B', bambou), ('F', IRORI as Id)], MONTGOLFIERE, 1);
    add(v, &["EUE", "EEE"], &[('E', ECORCE_BOULEAU), ('U', urushi)], CANOE_LAQUE, 1);
    add(v, &["TTT", "SSS", " C "], &[('T', TOILE_CIREE), ('S', sugi), ('C', CART)], WAGON_SALON, 1);
    add(v, &["TPT", "HKH"], &[('T', TAMAHAGANE), ('P', PETROLE), ('H', hickory), ('K', items::FURNACE_CART)], LOCO_PACIFIQUE, 1);
    add(v, &["BBB", "USU", "I I"], &[('B', CUIR_BISON), ('U', urushi), ('S', SADDLE), ('I', IRON_INGOT)], SELLE_ETRIERS, 1);
    add_any(v, &[items::IO, BORAX, SPORE, WASHI], HANABI_VERT, 3);
    add(v, &["WBW", "CBC", " C "], &[('W', WASHI), ('B', bambou), ('C', COTON_FIL)], CERF_VOLANT as Id, 1);
    // Le decor et la maison (O11).
    add(v, &["P P", "PTP", "PTP"], &[('P', WARA as Id), ('T', TOILE_CIREE)], MANTEAU_PLUIE, 1);
    for c in 0..16u8 {
        add(v, &["SBS", "SDS", "SBS"], &[('S', ishi::block(ishi::SEKIEI) as Id), ('B', BORAX), ('D', crate::dyes::dye(c))], (EMAIL + c as B) as Id, 8);
    }
    add(v, &["SBS", "SGS", "SGS"], &[('S', sugi), ('B', BORAX), ('G', GLASS as Id)], SHOJI_VERRE as Id, 2);
    add(v, &["GGG", "BXB", "GGG"], &[('G', GLASS as Id), ('B', bambou), ('X', BORAX)], PANNEAU_SERRE as Id, 8);
    add_any(v, &[crate::haniwa::HANIWA as Id, urushi, TURQUOISE], VASE_TURQUOISE as Id, 1);
    add(v, &["H H", "S S", "HSH"], &[('H', hinoki), ('S', sequoia)], BAIN_BOIS as Id, 1);
    add(v, &[" I ", "WOW", " I "], &[('I', IRON_NUGGET), ('W', WASHI), ('O', PETROLE)], LAMPE_TEMPETE as Id, 2);
    add(v, &["CSC", "SCS", "CSC"], &[('C', COTON_FIL), ('S', SATSUKI as Id)], COURTEPOINTE as Id, 2);
    add_any(v, &[HAIGOKE as Id, GYPSE as Id, FERTILIZER], COMPOST, 4);
    add(v, &["EBE", "EGE", "EEE"], &[('E', erable), ('B', bambou), ('G', GOLD_INGOT)], BOITE_MUSIQUE as Id, 1);
    add(v, &["BNB", "EEE", "S S"], &[('B', bambou), ('N', IRON_NUGGET), ('E', erable), ('S', STICK)], TABLE_BILLES as Id, 1);
    // La cuisine.
    add_any(v, &[COOKED_RICE, COOKED_RICE, DINDE_ROTIE, NOIX_PECAN, bambou], BENTO_VOYAGEUR, 1);
    add_any(v, &[COOKED_RICE, NORI, AVOCAT], ROULEAU_AVOCAT, 2);
    add_any(v, &[MOCHI, BAIES_CANNEBERGE, BAIES_CANNEBERGE], DAIFUKU, 2);
    add_any(v, &[DRIED_TEA, GERBE_BLE, GERBE_BLE, SIROP_ERABLE], CREPES_THE, 2);
}

/// Ce que donne le four.
pub fn cuit(id: Id) -> Option<Id> {
    Some(match id {
        EPI_MAIS => MAIS_GRILLE,
        COURGE_FRUIT => COURGE_ROTIE,
        TOPINAMBOUR_TUBERCULE => TOPINAMBOUR_CUIT,
        BOEUF_CRU => BOEUF_GRILLE,
        PORC_CRU => PORC_GRILLE,
        DINDE_CRUE => DINDE_ROTIE,
        BISON_CRU => BISON_GRILLE,
        GIBIER_CRU => GIBIER_GRILLE,
        ALLIGATOR_CRU => ALLIGATOR_GRILLE,
        HOMARD_CRU => HOMARD_CUIT,
        CRABE_CRU => CRABE_CUIT,
        POISSON_CHAT => POISSON_CHAT_GRILLE,
        ACHIGAN => ACHIGAN_GRILLE,
        PATATE_DOUCE => PATATE_DOUCE_ROTIE,
        COEUR_AGAVE => AGAVE_CONFIT,
        SEAU_SEVE => SIROP_ERABLE,
        x if x == MINERAI_TURQUOISE as Id => TURQUOISE,
        x if x == MINERAI_BORAX as Id => BORAX,
        x if x == CUIVRE_NATIF as Id => COPPER_INGOT,
        x if x == OR_FILON as Id => items::GOLD_INGOT,
        x if x == GYPSE as Id || x == SABLE_GYPSE as Id => ishi::block(PLATRE) as Id,
        x if x == TERRE_ROUGE as Id => ishi::block(BRIQUE_ROUGE) as Id,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::{fits, recipes, smelt};

    /// O10 a O12 : chacune des trente demande au moins une matiere de chaque pays, et aucune autre recette ne s'en passe.
    #[test]
    fn les_recettes_croisees_demandent_les_deux_pays() {
        let du_japon = |id: Id| id < crate::registre::PAYS;
        for (sortie, japon, usa) in liste_croisee() {
            let l: Vec<&Recipe> = recipes().iter().filter(|r| r.out == sortie).collect();
            assert_eq!(l.len(), 1, "{}", items::name(sortie));
            assert!(l[0].cells.contains(&japon) && l[0].cells.contains(&usa), "{}", items::name(sortie));
            assert!(du_japon(japon) && !du_japon(usa));
            // La matiere des USA ne se fait pas avec ce que le Japon a chez lui.
            for r in recipes().iter().filter(|r| r.out == usa) {
                assert!(r.cells.iter().any(|c| *c != 0 && !du_japon(*c)), "{} se fait au Japon", items::name(usa));
            }
        }
    }

    /// Chaque objet neuf s'obtient : d'une recette, du four, d'une bete, d'un bloc, d'un marchand ; chaque famille de
    /// pierre et chaque poste a sa recette.
    /// O8 : quarante plats au moins, et aucun n'est meilleur que tous les autres : le plus nourrissant ne rassasie pas
    /// le plus longtemps, et le Japon garde les siens.
    #[test]
    fn aucun_plat_n_est_le_meilleur() {
        let plats: Vec<(Id, (f64, f64))> = crate::apport::objets().filter_map(|id| Some((id, items::meal(id)?))).collect();
        assert!(plats.len() >= 40, "{} plats", plats.len());
        let japon = [items::NABE, items::COOKED_MEAT, items::GOLDEN_DAIKON].map(|id| (id, items::meal(id).unwrap()));
        for (id, (faim, sat)) in &plats {
            assert!(*faim <= 12.0 && *sat <= 14.4, "{} : {faim} et {sat}", items::name(*id));
            assert!(plats.iter().chain(&japon).any(|(o, m)| o != id && (m.0 > *faim || m.1 > *sat)), "{} bat tout", items::name(*id));
            assert!(japon.iter().any(|(_, m)| m.0 > *faim || m.1 > *sat), "{} efface les plats du Japon", items::name(*id));
        }
    }

    #[test]
    fn rien_n_est_introuvable() {
        let fait = |id: Id| recipes().iter().any(|r| r.out == id);
        let four: std::collections::HashSet<Id> = all_blocks().chain(objets()).filter_map(smelt).collect();
        let betes: std::collections::HashSet<Id> = crate::usa::betes::BETES.iter().flat_map(|b| b.butin.iter().map(|x| x.0)).collect();
        // Ce que rendent les champs et les roches, et la monnaie des marchands.
        let sol = [TURQUOISE, BORAX, SEL, PETROLE, DOLLAR, FRANC, GRAINS_MAIS, EPI_MAIS, HARICOTS, GRAINES_COURGE, COURGE_FRUIT, GRAINS_BLE, GERBE_BLE, GRAINES_COTON, COTON_FIL, GRAINES_TOURNESOL, TOPINAMBOUR_TUBERCULE, BAIES_CANNEBERGE, CRISTAL_ROCHE, QUARTZ_FUME, FLUORITE, ASPHALTE];
        // Ce qu'on cueille, ce qu'on entaille, ce que donnent la chasse et la peche (lots V4 a V7, V10 a V12).
        let cueilli = [MARTEAU_HENRY, HACHE_BUNYAN, LASSO_PECOS, BESACE_JOHNNY, FER_BALEINE, PALOURDES, ECORCE_BOULEAU, PLAN_TELEGRAPHE, BILLET, FIGUE_BARBARIE, COEUR_AGAVE, NOIX_PECAN, AVOCAT, MYRTILLES, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MANOOMIN, SEAU_SEVE, MIKAN, GRAINES_KUZU];
        let machine: std::collections::HashSet<Id> = crate::usa::machines::RECETTES.iter().map(|r| r.sort).collect();
        let d_amerique = |id: Id| crate::apport::pays_de(id).is_none_or(|p| p == "usa");
        for id in (OBJETS..OBJETS_END).filter(|id| d_amerique(*id)) {
            assert!(machine.contains(&id) || fait(id) || four.contains(&id) || betes.contains(&id) || sol.contains(&id) || cueilli.contains(&id), "{} est introuvable", items::name(id));
        }
        for b in (FAUTEUIL_BASCULE..BLOCS_END).filter(|b| *b != EMPREINTE && d_amerique(*b as Id)) {
            assert!(fait(b as Id), "{}", items::name(b as Id));
        }
        for k in GRANITE_GRIS_TAILLE..=TERRE_CUITE {
            let b = ishi::block(k) as Id;
            let roche = ROCHES.contains(&k);
            assert!(fait(b) || four.contains(&b) || roche, "{}", items::name(b));
        }
        for p in POSTE_FERMIER..=POSTE_CUISINIER {
            assert!(fait(p as Id), "{}", items::name(p as Id));
        }
    }

    /// Aucune recette des USA n'en cache une autre : deux recettes de meme forme ne prennent jamais les memes objets.
    #[test]
    fn aucune_recette_n_en_cache_une_autre() {
        let mut neuves = Vec::new();
        toutes(&mut neuves);
        let proche = |a: Id, b: Id| a == b || a != 0 && b != 0 && (crate::craft::members(a).iter().any(|x| fits(b, *x)) || crate::craft::members(b).iter().any(|x| fits(a, *x)));
        for n in &neuves {
            for r in recipes().iter().filter(|r| r.out != n.out) {
                let meme = !n.shapeless && !r.shapeless && (n.w, n.h) == (r.w, r.h) && n.cells.iter().zip(&r.cells).all(|(a, b)| proche(*a, *b));
                let libre = (n.shapeless || r.shapeless) && {
                    let (mut a, mut b): (Vec<Id>, Vec<Id>) = (n.cells.iter().copied().filter(|c| *c != 0).collect(), r.cells.iter().copied().filter(|c| *c != 0).collect());
                    a.sort_unstable();
                    b.sort_unstable();
                    a == b
                };
                assert!(!meme && !libre, "{} et {}", items::name(n.out), items::name(r.out));
            }
        }
    }

    fn all_blocks() -> impl Iterator<Item = Id> {
        crate::blocks::all_ids()
    }
}
