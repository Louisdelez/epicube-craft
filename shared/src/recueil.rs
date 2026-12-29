//! Le recueil de recettes (le livre de recettes de Minecraft : `RecipeBook`, `ServerRecipeBook`,
//! `RecipeBookComponent`, `ServerPlaceRecipe`). Chacun n'y voit que les recettes qu'il a apprises : tenir l'un
//! des ingredients d'une recette l'y inscrit (les progres `recipes/*`, qui tous attendent « avoir tel objet »),
//! la fabriquer aussi, et la commande `/recette` en donne ou en retire. La regle `fabrication_limitee` ne laisse
//! fabriquer que les recettes du recueil. Un clic sur une recette **remplit la grille** avec ce que l'on porte ;
//! Maj remplit autant de jeux que possible ; s'il manque de quoi, la grille se vide et le client dessine la
//! recette en filigrane (la « recette fantome »).
use crate::craft::{self, Recipe};
use crate::items::{self, Id, Slot, Stack};
use std::collections::HashMap;
use std::sync::Mutex;

/// La cle d'une recette : stable d'une partie et d'une version a l'autre tant que la recette ne change pas (son
/// rang, lui, bouge quand on en ajoute). FNV-1a sur le resultat, la forme et les cases.
pub fn key(r: &Recipe) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: u64| {
        for b in v.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(r.out as u64);
    eat(r.n as u64 | (r.w as u64) << 8 | (r.h as u64) << 16 | (r.shapeless as u64) << 24);
    for c in &r.cells {
        eat(*c as u64);
    }
    h
}

/// La cle d'une cuisson, rangee au recueil avec les recettes : celle de l'objet que l'on cuit.
pub fn smelt_key(input: Id) -> u64 {
    let mut h: u64 = 0x84222325_cbf29ce4;
    for b in (0x5345_4c54_0000_0000u64 | input as u64).to_le_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Tout ce qui se cuit (au four, au gril ou au tatara).
pub fn smelt_inputs() -> Vec<Id> {
    crate::commands::all_items().into_iter().filter(|i| craft::smelt(*i).is_some()).collect()
}

/// Les onglets du recueil des fours (la recherche, la nourriture, les blocs, le divers).
pub const OVEN_TABS: [&str; 4] = ["Toutes", "Cuisine", "Blocs", "Divers"];

/// L'onglet d'une cuisson d'apres ce qu'elle donne.
pub fn oven_tab(input: Id) -> u8 {
    match craft::smelt(input) {
        Some(out) if items::meal(out).is_some() => 1,
        Some(out) if items::place_block(out) == Some(out as crate::blocks::B) => 2,
        _ => 3,
    }
}

pub fn oven_icon(tab: u8) -> Id {
    match tab {
        1 => items::COOKED_MEAT,
        2 => crate::blocks::STONE as Id,
        3 => items::IRON_INGOT,
        _ => crate::blocks::FURNACE as Id,
    }
}

/// Les tables tirees de la liste des recettes, refaites quand elle change (les mods).
struct Tables {
    of: usize,
    len: usize,
    keys: HashMap<u64, usize>,
    taught: HashMap<Id, Vec<usize>>,
}

static TABLES: Mutex<Option<Tables>> = Mutex::new(None);

fn with_tables<T>(f: impl FnOnce(&mut Tables, &'static [Recipe]) -> T) -> T {
    let all = craft::recipes();
    let mut guard = TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let stale = guard.as_ref().is_none_or(|t| t.of != all.as_ptr() as usize || t.len != all.len());
    if stale {
        let mut keys = HashMap::new();
        for (i, r) in all.iter().enumerate() {
            keys.entry(key(r)).or_insert(i);
        }
        *guard = Some(Tables { of: all.as_ptr() as usize, len: all.len(), keys, taught: HashMap::new() });
    }
    let t = guard.as_mut().expect("tables du recueil");
    f(t, all)
}

/// Le rang de la recette qui porte cette cle dans la liste d'aujourd'hui.
pub fn index_of(k: u64) -> Option<usize> {
    with_tables(|t, _| t.keys.get(&k).copied())
}

/// Le rang d'une recette de la liste.
pub fn index(r: &Recipe) -> Option<usize> {
    let all = craft::recipes();
    let k = (r as *const Recipe as usize).checked_sub(all.as_ptr() as usize)? / std::mem::size_of::<Recipe>();
    all.get(k).filter(|x| std::ptr::eq(*x, r)).map(|_| k)
}

/// Les recettes qu'apprend qui tient l'objet `id` : toutes celles dont il est l'un des ingredients (un membre
/// d'une famille compte pour elle). Les ya enduites, qui se font a part, n'y sont pas.
pub fn taught_by(id: Id) -> Vec<usize> {
    if id == 0 {
        return Vec::new();
    }
    with_tables(|t, all| {
        t.taught
            .entry(id)
            .or_insert_with(|| craft::avec(id).into_iter().filter(|i| shown(&all[*i])).collect())
            .clone()
    })
}

/// La recette figure-t-elle au recueil ? Les ya enduites et l'ayashii-jiru se font dans la grille seulement.
pub fn shown(r: &Recipe) -> bool {
    r.out != items::TIPPED_ARROW && r.out != items::AYASHI_JIRU
}

/// Les onglets du recueil a l'etabli (RecipeBookCategories : la recherche, l'equipement, la construction, le
/// divers, le karakuri).
pub const TABS: [&str; 5] = ["Toutes", "Équipement", "Construction", "Divers", "Karakuri"];
pub const ALL: u8 = 0;
pub const EQUIPMENT: u8 = 1;
pub const BUILDING: u8 = 2;
pub const MISC: u8 = 3;
pub const KARAKURI: u8 = 4;

/// L'icone d'un onglet (la boussole, l'epee et la hache de fer, les briques, la lave et la pomme, la poudre).
pub fn tab_icon(tab: u8) -> Id {
    use crate::blocks::*;
    match tab {
        EQUIPMENT => items::tool_id(items::SWORD, 2),
        BUILDING => BRICK as Id,
        MISC => items::APPLE,
        KARAKURI => items::VOLT_DUST,
        _ => CRAFT as Id,
    }
}

/// L'onglet d'une recette d'apres son resultat (la `category` des recettes de Minecraft) : les outils, armes et
/// armures a l'equipement ; ce qui fait circuit aux karakuri ; les blocs que l'on bati a la construction ; les
/// ateliers, la cuisine et les objets au divers.
pub fn tab(out: Id) -> u8 {
    use crate::blocks::*;
    if items::armor(out).is_some() || items::hoko(out).is_some() || items::tool(out).is_some() || matches!(out, items::YUMI | items::ARROW | items::SHIELD | items::SHEARS | items::FISHING_ROD) {
        return EQUIPMENT;
    }
    match items::place_block(out) {
        Some(b) if is_signal(b) || matches!(b, RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL) => KARAKURI,
        Some(b) if out == b as Id && matches!(shape(b), Shape::Cube | Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Pane | Shape::Wall) && !functional(b) => BUILDING,
        _ if matches!(out, items::VOLT_DUST | items::CART | items::CHEST_CART | items::HOPPER_CART | items::TNT_CART | items::FURNACE_CART) => KARAKURI,
        _ => MISC,
    }
}

/// Les blocs pleins qui servent a quelque chose (atelier, coffre, four...), rangés au divers.
fn functional(b: crate::blocks::B) -> bool {
    use crate::blocks::*;
    crate::ro::is_oven(b) || matches!(b, CRAFT | CHEST | TRAPPED_CHEST | TARU | BOOKSHELF | COMPOSTER | NOTE) || crate::woods::is_shelf(b)
}

/// La grille ou l'on pose : ses cases libres, dans l'ordre (le carre de deux de l'inventaire est fait des cases
/// 0, 1, 3 et 4 de la grille de trois).
pub fn cells(table: bool) -> &'static [usize] {
    if table {
        &[0, 1, 2, 3, 4, 5, 6, 7, 8]
    } else {
        &[0, 1, 3, 4]
    }
}

/// Le nombre de jeux qu'une grille porte d'une recette (le plus petit tas de ses cases pleines), 0 si elle ne
/// la donne pas.
pub fn sets_in(r: &Recipe, grid: &[Slot]) -> u8 {
    match craft::match_grid(grid) {
        Some(m) if std::ptr::eq(m, r) => grid.iter().flatten().map(|s| s.n).min().unwrap_or(0),
        _ => 0,
    }
}

/// Les cases ou va chaque ingredient d'une recette : (case de la grille, ingredient demande). Avec forme, la
/// recette se cale en haut a gauche ; sans forme, ses ingredients prennent les cases dans l'ordre.
pub fn layout(r: &Recipe, table: bool) -> Option<Vec<(usize, Id)>> {
    let free = cells(table);
    if r.shapeless {
        let need: Vec<Id> = r.cells.iter().copied().filter(|&c| c != 0).collect();
        return (need.len() <= free.len()).then(|| free.iter().copied().zip(need).collect());
    }
    let side = if table { 3 } else { 2 };
    if r.w > side || r.h > side {
        return None;
    }
    let mut out = Vec::new();
    for y in 0..r.h {
        for x in 0..r.w {
            let c = r.cells[y * r.w + x];
            if c != 0 {
                out.push((y * 3 + x, c));
            }
        }
    }
    Some(out)
}

/// Pose `sets` jeux de la recette, pris dans `inv`, sur une grille vide : chaque case recoit des objets tous
/// semblables (le membre d'une famille que l'on porte le plus), au plus une pile. None s'il en manque ; `inv`
/// n'est alors pas touche.
pub fn place(r: &Recipe, inv: &mut [Slot], table: bool, sets: u8) -> Option<[Slot; 9]> {
    let spots = layout(r, table)?;
    if sets == 0 {
        return None;
    }
    let mut left = inv.to_vec();
    let mut grid: [Slot; 9] = [None; 9];
    for (cell, need) in spots {
        // Les sortes d'objets que l'on porte et qui conviennent, de la plus abondante a la moins.
        let mut kinds: Vec<(Stack, u32)> = Vec::new();
        for st in left.iter().flatten().filter(|s| craft::fits(need, s.id)) {
            match kinds.iter_mut().find(|(k, _)| items::same(k, st)) {
                Some(k) => k.1 += st.n as u32,
                None => kinds.push((*st, st.n as u32)),
            }
        }
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
        let (kind, _) = kinds.into_iter().find(|(k, n)| *n >= sets as u32 && items::max_stack(k.id) >= sets)?;
        let mut want = sets;
        for slot in left.iter_mut() {
            let Some(st) = slot.as_mut().filter(|s| want > 0 && items::same(s, &kind)) else { continue };
            let moved = st.n.min(want);
            st.n -= moved;
            want -= moved;
            if st.n == 0 {
                *slot = None;
            }
        }
        grid[cell] = Some(Stack { n: sets, ..kind });
    }
    inv.copy_from_slice(&left);
    Some(grid)
}

/// Le plus de jeux que l'on peut poser, `cap` au plus.
pub fn most(r: &Recipe, inv: &[Slot], table: bool, cap: u8) -> u8 {
    (1..=cap).rev().find(|&k| place(r, &mut inv.to_vec(), table, k).is_some()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::*;

    fn find(out: Id) -> &'static Recipe {
        craft::recipes().iter().find(|r| r.out == out).expect("recette")
    }

    #[test]
    fn keys_are_stable_and_unique_enough() {
        let all = craft::recipes();
        let mut seen = HashMap::new();
        for r in all {
            seen.entry(key(r)).or_insert(0u32);
        }
        assert!(seen.len() * 100 >= all.len() * 95, "{} cles pour {} recettes", seen.len(), all.len());
        let r = find(CRAFT as Id);
        assert_eq!(index_of(key(r)).map(|i| &all[i] as *const Recipe), Some(r as *const Recipe));
    }

    #[test]
    fn holding_planks_teaches_the_workbench() {
        let planks = crate::woods::planks(0) as Id;
        let taught = taught_by(planks);
        let all = craft::recipes();
        assert!(taught.iter().any(|&i| all[i].out == CRAFT as Id));
        assert!(taught.iter().any(|&i| all[i].out == items::STICK));
        assert!(taught.iter().all(|&i| all[i].cells.iter().any(|&c| craft::fits(c, planks))));
    }

    #[test]
    fn the_grid_fills_from_the_inventory() {
        let planks = crate::woods::planks(0) as Id;
        let r = find(CRAFT as Id);
        let mut inv: Vec<Slot> = vec![None; 36];
        inv[3] = Some(Stack::new(planks, 9));
        let grid = place(r, &mut inv, false, 2).expect("deux etablis");
        assert_eq!([0, 1, 3, 4].map(|k| grid[k].map(|s| (s.id, s.n))), [Some((planks, 2)); 4]);
        assert_eq!(inv[3].map(|s| s.n), Some(1));
        assert_eq!(most(r, &inv, false, 64), 0);
        assert_eq!(sets_in(r, &grid), 2);
        let mut more: Vec<Slot> = vec![None; 36];
        more[0] = Some(Stack::new(planks, 64));
        more[1] = Some(Stack::new(planks, 64));
        assert_eq!(most(r, &more, true, 64), 32);
        assert_eq!(tab(CRAFT as Id), MISC);
        assert_eq!(tab(items::tool_id(items::PICK, 0)), EQUIPMENT);
        assert_eq!(tab(LEVER as Id), KARAKURI);
        assert_eq!(tab(BRICK as Id), BUILDING);
        let inputs = smelt_inputs();
        assert!(!inputs.contains(&items::RAW_IRON) && inputs.contains(&(crate::blocks::NENDO as Id)) && inputs.contains(&items::NENDO_BALL));
        assert_eq!(oven_tab(items::RAW_MEAT), 1);
        assert_eq!(oven_tab(crate::blocks::NENDO as Id), 2);
        assert_eq!(oven_tab(items::NENDO_BALL), 3);
        assert_ne!(smelt_key(items::RAW_MEAT), smelt_key(items::NENDO_BALL));
    }
}
