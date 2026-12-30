//! Les onglets de l'inventaire creatif (CreativeModeTabs de Minecraft : blocs de construction, blocs colores,
//! blocs naturels, blocs fonctionnels, karakuri, outils, combat, nourriture et boissons, ingredients, et la
//! recherche par le nom). Minecraft range chaque objet a la main ; ici le classement se deduit de ce que l'objet
//! est : sa forme de bloc, sa teinte, son usage.
use crate::blocks::{self, B};
use crate::items::{self, Id};

pub const TABS: [&str; 15] = ["Construction", "Blocs colorés", "Nature", "Blocs utiles", "Karakuri", "Outils", "Combat", "Cuisine et remèdes", "Ingrédients", "Recherche", "Ema d'invocation", "Barres sauvegardées", "Objets d'opérateur", "Éléments chimiques", "Minéraux"];
pub const BUILDING: u8 = 0;
pub const COLORED: u8 = 1;
pub const NATURAL: u8 = 2;
pub const FUNCTIONAL: u8 = 3;
pub const KARAKURI: u8 = 4;
pub const TOOLS: u8 = 5;
pub const COMBAT: u8 = 6;
pub const FOOD: u8 = 7;
pub const INGREDIENTS: u8 = 8;
pub const SEARCH: u8 = 9;
/// G21 : les objets d'operateur (blocs de commande, gabarits, assembleurs, tests, barriere, lumiere, baton de
/// debogage, wagonnet de commande) : un onglet que l'on ne voit qu'avec le droit aux commandes et l'option.
pub const OPERATOR: u8 = 12;
/// G24 : les ema d'invocation (l'onglet des oeufs d'apparition, spawn_eggs).
pub const EMA: u8 = 10;
/// G24 : les neuf barres gardees (C + chiffre), ligne apres ligne (l'onglet hotbar) ; un clic en prend la pile.
pub const BARS: u8 = 11;

/// Les 118 elements, et tous les mineraux de la Terre.
pub const ELEMENTS: u8 = 13;
pub const MINERAUX: u8 = 14;

/// Les objets de l'onglet des operateurs.
pub fn operator(id: Id) -> bool {
    use crate::{hinagata, kekkai, kensa, kumiki, meirei};
    id == meirei::SHIRABE_BO
        || id == meirei::GURUMA
        || [meirei::MEIREI, meirei::MEIREI_KURI, meirei::MEIREI_RENSA, hinagata::HINAGATA, hinagata::KUHAKU, kumiki::KUMIKI, kensa::KENSA, kensa::SHIKEN, kekkai::KEKKAI, kekkai::AKARI].iter().any(|b| *b as Id == id)
}

/// L'icone d'un onglet (les briques, la laine, l'herbe, l'etabli, la poudre de zinc, la pioche, l'epee, le
/// pomme, le lingot, la nafuda).
pub fn icon(tab: u8) -> Id {
    use blocks::*;
    match tab {
        BUILDING => BRICK as Id,
        COLORED => crate::dyes::wool(crate::dyes::RED) as Id,
        NATURAL => GRASS as Id,
        FUNCTIONAL => CRAFT as Id,
        KARAKURI => WIRE as Id,
        TOOLS => items::tool_id(items::PICK, 2),
        COMBAT => items::tool_id(items::SWORD, 3),
        FOOD => items::APPLE,
        INGREDIENTS => items::IRON_INGOT,
        OPERATOR => crate::meirei::MEIREI as Id,
        EMA => crate::ema::FIRST,
        BARS => BOOKSHELF as Id,
        _ => items::NAFUDA,
    }
}

/// L'onglet d'un objet.
pub fn tab_of(id: Id) -> u8 {
    use blocks::*;
    if operator(id) {
        return OPERATOR;
    }
    if id >= crate::apport::ELEMENTS && crate::apport::est_objet(id) {
        return if crate::apport::element(id).is_some() { ELEMENTS } else { MINERAUX };
    }
    if crate::ema::kind_of(id).is_some() {
        return EMA;
    }
    let sword = items::tool(id).is_some_and(|t| t.0 == items::SWORD);
    if sword || items::armor(id).is_some() || items::hoko(id).is_some() || matches!(id, items::YUMI | items::ARROW | items::TIPPED_ARROW | items::SHIELD | items::SNOWBALL | items::KAZEDAMA) {
        return COMBAT;
    }
    if items::tool(id).is_some() || items::fune_of(id).is_some() || matches!(id, items::SHEARS | items::FISHING_ROD | items::BUCKET | items::WATER_BUCKET | items::LAVA_BUCKET | items::MILK_BUCKET | items::CART | items::CHEST_CART | items::HOPPER_CART | items::TNT_CART | items::FURNACE_CART | items::SADDLE) {
        return TOOLS;
    }
    if items::meal(id).is_some() || matches!(id, items::POTION | items::SPLASH_POTION | items::LINGERING_POTION) {
        return FOOD;
    }
    match items::place_block(id) {
        Some(b) if b as Id == id => {
            if is_signal(b) || matches!(b, WIRE | crate::apport::ATELIER) || (crate::apport::TOUR_HORLOGER..=crate::apport::CHASSIS).contains(&b) || matches!(b, RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL) {
                KARAKURI
            } else if crate::dyes::of(b).is_some() {
                COLORED
            } else if natural(b) {
                NATURAL
            } else if matches!(shape(b), Shape::Cube | Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Pane | Shape::Wall) && !crate::ro::is_oven(b) && !matches!(b, CRAFT | CHEST | TRAPPED_CHEST | TARU | BOOKSHELF | COMPOSTER | NOTE) {
                BUILDING
            } else {
                FUNCTIONAL
            }
        }
        // Les graines et ce qui se plante.
        Some(b) if matches!(shape(b), Shape::Cross | Shape::Flat) => NATURAL,
        _ => INGREDIENTS,
    }
}

/// Les blocs que l'on trouve tels quels dans la nature : terre, roches, minerais, bois, feuillages, plantes.
pub fn natural(b: B) -> bool {
    use blocks::*;
    crate::woods::is_log(b)
        || crate::woods::is_leaves(b)
        || crate::woods::is_sapling(b)
        || crate::woods::is_stem(b)
        || matches!(shape(b), Shape::Cross | Shape::Flat)
        || matches!(b, STONE | GRASS | DIRT | SAND | GRAVEL | SNOW | ICE | CACTUS | OBSIDIAN | BEDROCK | ABYSS_ROCK | ZENITH_STONE | crate::blocks::AKASUNA | crate::blocks::NENDO)
        || crate::planete::mineraux::CRISTAUX.iter().any(|c| c.0 == b)
        || items::name(b as Id).starts_with("Minerai")
}

/// Le nom replie pour la recherche : en minuscules, sans accents.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'ā' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
            'î' | 'ï' | 'ī' => 'i',
            'ô' | 'ö' | 'ō' => 'o',
            'ù' | 'û' | 'ü' | 'ū' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Un objet du catalogue.
pub struct Objet {
    pub id: Id,
    pub onglet: u8,
    pub operateur: bool,
    /// Son mot des commandes.
    pub mot: String,
}

/// Les objets de la partie, et leurs noms replies (sans accents ni majuscules) bout a bout, un par ligne : une recherche
/// lit ce texte d'un trait au lieu d'aller chercher cent mille noms un par un dans la memoire.
pub struct Catalogue {
    objets: Vec<Objet>,
    noms: String,
    /// Ou commence le nom de chaque objet.
    debuts: Vec<usize>,
}

impl std::ops::Deref for Catalogue {
    type Target = [Objet];
    fn deref(&self) -> &[Objet] {
        &self.objets
    }
}

impl Catalogue {
    /// Le rang des objets dont le nom contient ce mot, dans l'ordre.
    fn rangs(&self, mot: &str) -> Vec<usize> {
        let (mut v, mut i) = (Vec::new(), 0);
        for (at, _) in self.noms.match_indices(mot) {
            while self.debuts.get(i + 1).is_some_and(|d| *d <= at) {
                i += 1;
            }
            if v.last() != Some(&i) {
                v.push(i);
            }
        }
        v
    }

    /// Les objets dont le nom contient chaque mot de la recherche (`mots`), dans l'ordre du catalogue.
    pub fn cherche(&self, mots: &[String]) -> Vec<&Objet> {
        let Some((premier, reste)) = mots.split_first() else { return self.objets.iter().collect() };
        let mut gardes = self.rangs(premier);
        for m in reste {
            let mut autres = self.rangs(m).into_iter().peekable();
            gardes.retain(|i| {
                while autres.next_if(|o| o < i).is_some() {}
                autres.peek() == Some(i)
            });
        }
        gardes.into_iter().map(|i| &self.objets[i]).collect()
    }
}

/// Tous les objets de la partie (`commands::all_items`), une fois chacun, gardes tant que le contenu ne change pas :
/// les onglets et la recherche ne relisent pas cent mille fiches a chaque lettre.
pub fn catalogue() -> std::sync::Arc<Catalogue> {
    type Garde = Option<(u32, std::sync::Arc<Catalogue>)>;
    static TOUS: std::sync::RwLock<Garde> = std::sync::RwLock::new(None);
    let edition = crate::mods::edition();
    if let Some((_, v)) = TOUS.read().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(e, _)| *e == edition) {
        return v.clone();
    }
    let mut vus = std::collections::HashSet::new();
    let mut c = Catalogue { objets: Vec::new(), noms: String::new(), debuts: Vec::new() };
    // Le vieux tatara ne se donne plus : il n'en reste que ceux des mondes d'avant, qui redeviennent de vrais fours.
    let ancien = |id: Id| id == crate::apport::LOT || id == crate::blocks::TATARA as Id;
    for id in crate::commands::all_items().into_iter().filter(|id| !ancien(*id) && vus.insert(*id)) {
        let nom = items::name(id);
        c.debuts.push(c.noms.len());
        c.noms.push_str(&fold(&nom));
        c.noms.push('\n');
        c.objets.push(Objet { id, onglet: tab_of(id), operateur: operator(id), mot: crate::commands::mot(&nom) });
    }
    let v = std::sync::Arc::new(c);
    *TOUS.write().unwrap_or_else(|e| e.into_inner()) = Some((edition, v.clone()));
    v
}

/// Les mots d'une recherche, sans accents ni majuscules.
pub fn mots(query: &str) -> Vec<String> {
    fold(query).split_whitespace().map(str::to_string).collect()
}

/// L'objet repond-il a la recherche ? Chaque mot doit se trouver dans son nom.
pub fn found(id: Id, query: &str) -> bool {
    let name = fold(&items::name(id));
    fold(query).split_whitespace().all(|w| name.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_land_in_their_tabs() {
        use blocks::*;
        assert_eq!(tab_of(items::tool_id(items::SWORD, 2)), COMBAT);
        assert_eq!(tab_of(items::tool_id(items::PICK, 2)), TOOLS);
        assert_eq!(tab_of(items::APPLE), FOOD);
        assert_eq!(tab_of(LEVER as Id), KARAKURI);
        assert_eq!(tab_of(crate::dyes::wool(3) as Id), COLORED);
        assert_eq!(tab_of(GRASS as Id), NATURAL);
        assert_eq!(tab_of(BRICK as Id), BUILDING);
        assert_eq!(tab_of(CRAFT as Id), FUNCTIONAL);
        assert_eq!(tab_of(items::IRON_INGOT), INGREDIENTS);
        assert_eq!(tab_of(crate::ema::FIRST + 3), EMA);
        assert!(found(CRAFT as Id, &items::name(CRAFT as Id).to_uppercase()));
        assert!(fold("Épée Ōkami") == "epee okami");
    }

    /// La recherche du catalogue rend exactement ce que rend la question posee objet par objet.
    #[test]
    fn la_recherche_du_catalogue_n_oublie_rien() {
        let c = catalogue();
        for q in ["", "Épée", "de", "a a", "tronc sugi", "sugi tronc", "e de la", "introuvable", "pioche introuvable"] {
            let attendu: Vec<Id> = c.iter().map(|o| o.id).filter(|id| found(*id, q)).collect();
            assert_eq!(c.cherche(&mots(q)).iter().map(|o| o.id).collect::<Vec<_>>(), attendu, "« {q} »");
        }
    }
}
