//! G18 : les derniers blocs et objets techniques de Minecraft 26.3 :
//! - le kaseki-ita, l'ancienne dalle de hinoki pétrifiée (petrified_oak_slab) : l'air du demi-plancher de hinoki,
//!   mais de pierre : pioche exigée, dureté 2, résistance 6, ne brûle pas ; on ne l'a que par les commandes ;
//! - le densho, le livre des savoirs (knowledge_book) : il porte une liste de recettes ; l'ouvrir les apprend
//!   au recueil (G13) et le consomme, sauf en créatif ; vide, il ne fait rien ;
//! - le bloc en mouvement (moving_piston) n'a pas de numéro : la case où glisse un bloc poussé le reste deux ticks,
//!   et `/executer si bloc … piston_en_mouvement` le voit (voir `server::signal`).
use crate::blocks::B;
use crate::items::Id;

/// Le kaseki-ita, après les blocs de commande. Meta : celle des demi-blocs (0 bas, 1 haut, 2 double).
pub const KASEKI_ITA: B = crate::meirei::END;
/// Fin (exclue) des blocs.
pub const END: B = KASEKI_ITA + 1;

/// Le densho, après le meirei-guruma.
pub const DENSHO: Id = crate::meirei::ITEMS_END;
/// G47 : le baton de braise (le baton de blaze), que laisse le wanyūdō, et la poudre de braise qu'il donne : le
/// cristal de braise n'est plus que la poudre de pierre lumineuse.
pub const HONOO_BO: Id = DENSHO + 1;
pub const HONOO_KONA: Id = DENSHO + 2;
/// Leurs petites images : la derniere tuile G17, une tuile restee libre de la rangee 30 de la cinquieme page.
const TILE_BO: crate::blocks::Tile = crate::blocks::t::g17(15);
const TILE_KONA: crate::blocks::Tile = crate::blocks::t::ITEM_LATE7 + 30;
/// Fin (exclue) des objets.
pub const ITEMS_END: Id = DENSHO + 3;

/// Les noms que reconnaît `/executer si bloc` pour le bloc en mouvement.
pub const MOVING_WORDS: [&str; 2] = ["piston_en_mouvement", "moving_piston"];
/// Combien de ticks un bloc poussé reste « en mouvement » (PistonMovingBlockEntity : progression en 2 ticks).
pub const MOVING_TICKS: u64 = 2;

pub fn name(id: Id) -> Option<&'static str> {
    Some(match id {
        x if x == KASEKI_ITA as Id => "Kaseki-ita (dalle pétrifiée)",
        DENSHO => "Densho",
        HONOO_BO => "Bâton de braise",
        HONOO_KONA => "Poudre de braise",
        _ => return None,
    })
}

/// La petite image du densho : celle du livre, à couverture de jade (voir `client::pixels`).
pub fn icon(id: Id) -> Option<crate::blocks::Tile> {
    match id {
        DENSHO => Some(crate::blocks::t::g17(14)),
        HONOO_BO => Some(TILE_BO),
        HONOO_KONA => Some(TILE_KONA),
        _ => None,
    }
}

/// Les recettes que porte un densho, écrites en mots d'objets (`*` : toutes), lues de son composant
/// `recettes=a|b` ou `recipes=["minecraft:a","minecraft:b"]`.
pub fn parse_list(v: &str) -> Result<Vec<String>, String> {
    let clean: String = v.chars().map(|c| if "{}[]\"'".contains(c) { ' ' } else { c }).collect();
    let words: Vec<String> = clean.split([',', '|', ' ']).map(str::trim).filter(|w| !w.is_empty()).map(|w| crate::commands::plain(crate::selecteur::bare(w))).collect();
    for w in &words {
        if w != "*" && crate::commands::item_from(w).is_none() {
            return Err(format!("Recette inconnue : {w}"));
        }
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{self, Shape};


    #[test]
    fn the_petrified_slab_and_the_knowledge_book() {
        assert_eq!(blocks::shape(KASEKI_ITA), Shape::Slab);
        assert_eq!(blocks::material(KASEKI_ITA), blocks::PLANKS);
        let p = crate::props::props(KASEKI_ITA).expect("sa fiche");
        assert_eq!((p.hardness, p.resistance), (2.0, 6.0));
        assert_eq!(blocks::tile(KASEKI_ITA, 0, 2), blocks::tile(blocks::PLANKS, 0, 2));
        assert_eq!(crate::items::name(DENSHO), "Densho");
        assert_eq!(crate::items::max_stack(DENSHO), 1);
        let plank = crate::commands::item_word(blocks::PLANKS as Id);
        assert_eq!(parse_list(&format!("[\"minecraft:pierre\",'{plank}']")).unwrap(), vec!["pierre".to_string(), plank]);
        assert!(parse_list("rien_du_tout").is_err());
    }
}
