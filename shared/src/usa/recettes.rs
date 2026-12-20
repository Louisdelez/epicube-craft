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

/// Les six recettes croisees de l'etape : l'objet, sa matiere du Japon, sa matiere des USA.
pub const CROISEES: [(Id, Id, Id); 6] = [
    (BOUSSOLE_RIVES, items::PEARL, TURQUOISE),
    (ATLAS, items::WASHI, CUIR_BISON),
    (SAC_COUCHAGE, GOZA as Id, COTON_FIL),
    (BATTE_LAQUEE, URUSHI_KAI as Id, BATTE),
    (SOUDURE, items::TAMAHAGANE, BORAX),
    (POP_CORN, items::SOY_BEANS, GRAINS_MAIS),
];

pub fn toutes(v: &mut Vec<Recipe>) {
    maconnerie(v);
    cuisine(v);
    outils(v);
    postes(v);
    croisees(v);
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
    ] {
        add(v, &["AB", "PP", "PP"], &[('A', a), ('B', b), ('P', ANY_PLANKS)], poste as Id, 1);
    }
}

fn croisees(v: &mut Vec<Recipe>) {
    add(v, &[" T ", "TPT", " T "], &[('T', TURQUOISE), ('P', PEARL)], BOUSSOLE_RIVES, 1);
    add(v, &["CWC", "WWW", "CWC"], &[('C', CUIR_BISON), ('W', WASHI)], ATLAS, 1);
    add(v, &["CCC", "GGG"], &[('C', COTON_FIL), ('G', GOZA as Id)], SAC_COUCHAGE, 1);
    add_any(v, &[BATTE, URUSHI_KAI as Id], BATTE_LAQUEE, 1);
    add_any(v, &[TAMAHAGANE, BORAX, BORAX], SOUDURE, 2);
    add_any(v, &[SOY_BEANS, GRAINS_MAIS, GRAINS_MAIS], POP_CORN, 2);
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
        x if x == GYPSE as Id || x == SABLE_GYPSE as Id => ishi::block(PLATRE) as Id,
        x if x == TERRE_ROUGE as Id => ishi::block(BRIQUE_ROUGE) as Id,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::{fits, recipes, smelt};

    /// O10 : chacune des six demande au moins une matiere de chaque pays, et aucune autre recette ne s'en passe.
    #[test]
    fn les_recettes_croisees_demandent_les_deux_pays() {
        let du_japon = |id: Id| id < crate::registre::PAYS;
        for (sortie, japon, usa) in CROISEES {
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
    #[test]
    fn rien_n_est_introuvable() {
        let fait = |id: Id| recipes().iter().any(|r| r.out == id);
        let four: std::collections::HashSet<Id> = all_blocks().chain(objets()).filter_map(smelt).collect();
        let betes: std::collections::HashSet<Id> = crate::usa::betes::BETES.iter().flat_map(|b| b.butin.iter().map(|x| x.0)).collect();
        // Ce que rendent les champs et les roches, et la monnaie des marchands.
        let sol = [TURQUOISE, BORAX, SEL, PETROLE, DOLLAR, GRAINS_MAIS, EPI_MAIS, HARICOTS, GRAINES_COURGE, COURGE_FRUIT, GRAINS_BLE, GERBE_BLE, GRAINES_COTON, COTON_FIL, GRAINES_TOURNESOL, TOPINAMBOUR_TUBERCULE, BAIES_CANNEBERGE];
        // Ce qu'on cueille, ce qu'on entaille, ce que donnent la chasse et la peche (lots V4 a V7, V10 a V12).
        let cueilli = [FIGUE_BARBARIE, COEUR_AGAVE, NOIX_PECAN, AVOCAT, MYRTILLES, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MANOOMIN, SEAU_SEVE, MIKAN, GRAINES_KUZU];
        for id in OBJETS..OBJETS_END {
            assert!(fait(id) || four.contains(&id) || betes.contains(&id) || sol.contains(&id) || cueilli.contains(&id), "{} est introuvable", items::name(id));
        }
        for k in GRANITE_GRIS_TAILLE..CLIN + 16 {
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
