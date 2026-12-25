//! Le kinchaku, la bourse a cordon (G7 : bundle, BundleItem et BundleContents de Minecraft 26.3) :
//! - nu ou de l'une des seize couleurs (une bourse et une teinture, son contenu garde) ; une ficelle au-dessus d'un
//!   cuir le fait ;
//! - il garde 64 parts de poids : un objet en pile de 64 pese une part, de 16 quatre, un objet seul 64 ; une bourse
//!   dedans pese quatre parts plus son contenu ; un jūbako n'y entre pas ;
//! - le dernier objet mis est en tete ; un objet pareil a un autre rejoint sa pile, qui repasse en tete ; on reprend
//!   l'objet choisi (survole dans l'infobulle), sinon celui de tete ;
//! - dans une fenetre : la bourse tenue au curseur, un clic gauche sur une case y range ce qu'elle tient, un clic
//!   droit sur une case vide y pose un objet repris ; l'objet tenu, clic gauche sur la bourse, y entre ; la main vide,
//!   clic droit sur la bourse, on en reprend un ;
//! - tenu en main, clic droit maintenu : il se vide devant soi, un objet de suite, puis un tous les deux ticks passe
//!   dix ticks (dix secondes au plus) ;
//! - brule ou detruit au sol, il repand son contenu.
//! Le serveur garde les contenus sous leur cle (la parure `art` de la bourse, 0 : vide) ; ils ne changent jamais
//! sous une cle, une bourse qui change prend une autre cle.
use crate::apport::{ATLAS, SAC_GUIDE};
use crate::items::{self, Id, Stack};

/// La bourse nue, puis les seize teintes dans l'ordre des couleurs (`dyes`).
pub const KINCHAKU: Id = items::KINCHAKU;
/// Fin (exclue).
pub const END: Id = KINCHAKU + 17;
/// Le poids que garde une bourse, en parts.
pub const CAPACITY: u32 = 64;
/// Ce que pese une bourse vide dans une bourse.
pub const BAG_WEIGHT: u32 = 4;

/// Une bourse, nue ou teinte, l'atlas, qui range des cartes comme une bourse ses objets, ou le sac de guide.
pub fn is(id: Id) -> bool {
    (KINCHAKU..END).contains(&id) || matches!(id, ATLAS | SAC_GUIDE)
}

/// Les cartes que range l'atlas.
pub const CARTES: usize = 27;

/// Les piles entieres que porte le sac de guide.
pub const CASES_DU_GUIDE: usize = 18;

/// Range `st` dans un sac a cases : les piles pareilles se completent, puis une case neuve. Un sac n'entre pas dans un autre.
fn par_cases(list: &mut Vec<Stack>, st: &mut Stack) -> u8 {
    if !fits(st) || is(st.id) {
        return 0;
    }
    let (avant, plein) = (st.n, items::max_stack(st.id).max(1));
    let pareil = *st;
    for s in list.iter_mut().filter(|s| items::same(s, &pareil)) {
        let n = st.n.min(plein.saturating_sub(s.n));
        s.n += n;
        st.n -= n;
    }
    if st.n > 0 && list.len() < CASES_DU_GUIDE {
        list.insert(0, *st);
        st.n = 0;
    }
    avant - st.n
}

/// Sa couleur (None : nue).
pub fn color(id: Id) -> Option<u8> {
    (KINCHAKU + 1..END).contains(&id).then(|| (id - KINCHAKU - 1) as u8)
}

/// La bourse de cette couleur.
pub fn of_color(c: u8) -> Id {
    KINCHAKU + 1 + (c as Id & 15)
}

/// Ce qui ne va pas dans une bourse : le jūbako (Item.canFitInsideContainerItems).
pub fn fits(st: &Stack) -> bool {
    st.n > 0 && !crate::jubako::is_item(st.id)
}

/// Le poids d'un objet, en parts ; `inner` dit le poids du contenu d'une autre bourse, sous sa cle.
pub fn weight(st: &Stack, inner: &dyn Fn(u64) -> u32) -> u32 {
    if is(st.id) {
        BAG_WEIGHT + inner(st.art)
    } else {
        CAPACITY / items::max_stack(st.id).max(1) as u32
    }
}

/// Le poids d'un contenu.
pub fn load(list: &[Stack], inner: &dyn Fn(u64) -> u32) -> u32 {
    list.iter().map(|s| weight(s, inner) * s.n as u32).sum()
}

/// Range ce qu'on peut de `st` dans le contenu (BundleContents.Mutable.tryInsert) ; rend le nombre range.
pub fn insert(list: &mut Vec<Stack>, st: &mut Stack, inner: &dyn Fn(u64) -> u32) -> u8 {
    if !fits(st) {
        return 0;
    }
    let w = weight(st, inner).max(1);
    let room = CAPACITY.saturating_sub(load(list, inner)) / w;
    let n = (st.n as u32).min(room) as u8;
    if n == 0 {
        return 0;
    }
    // Une pile pareille (un objet qui s'empile) se reunit, et repasse en tete.
    let same = (items::max_stack(st.id) > 1).then(|| list.iter().position(|s| items::same(s, st))).flatten();
    let first = match same {
        Some(k) => {
            let had = list.remove(k);
            Stack { n: had.n + n, ..had }
        }
        None => Stack { n, ..*st },
    };
    list.insert(0, first);
    st.n -= n;
    n
}

/// Range `st` dans le contenu de `sac` : l'atlas ne prend que les ezu dessines, vingt-sept au plus, un par page ; la
/// bourse, tout ce qui y tient.
pub fn range(sac: Id, list: &mut Vec<Stack>, st: &mut Stack, inner: &dyn Fn(u64) -> u32) -> u8 {
    if sac == SAC_GUIDE {
        return par_cases(list, st);
    }
    if sac != ATLAS {
        return insert(list, st, inner);
    }
    if st.id != items::EZU || st.n == 0 || list.len() >= CARTES || list.iter().any(|s| s.art == st.art) {
        return 0;
    }
    list.insert(0, Stack { n: 1, ..*st });
    st.n -= 1;
    1
}

/// Reprend un objet (BundleContents.Mutable.removeOne) : le choisi s'il y en a un, sinon celui de tete.
pub fn remove(list: &mut Vec<Stack>, chosen: Option<usize>) -> Option<Stack> {
    if list.is_empty() {
        return None;
    }
    let k = chosen.filter(|k| *k < list.len()).unwrap_or(0);
    Some(list.remove(k))
}

/// La barre de la bourse (getBarWidth sur 13) : sa largeur, et si elle est pleine (rouge, sinon bleue).
pub fn bar(weight: u32) -> Option<(u32, bool)> {
    (weight > 0).then(|| ((1 + weight * 12 / CAPACITY).min(13), weight >= CAPACITY))
}

/// La cle d'un contenu (0 : vide).
pub fn key(list: &[Stack]) -> u64 {
    if list.is_empty() {
        return 0;
    }
    let mut h: u64 = 0x6b69_6e63_6861_6b75;
    for byte in format!("{list:?}").bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h.max(1)
}

/// Combien d'objets l'infobulle montre (BundleContents.getNumberOfItemsToShow) : douze au plus, onze s'il y en a
/// plus, sans rangee entamee.
pub fn shown(len: usize) -> usize {
    let avail = if len > 12 { 11 } else { 12 };
    let rest = len % 4;
    let gap = if rest == 0 { 0 } else { 4 - rest };
    len.min(avail - gap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_and_order() {
        let none = |_: u64| 0;
        let mut list = Vec::new();
        // 64 parts : 32 pierres, puis 8 perles (4 parts chacune, pile de 16) sur les 32 restantes.
        let mut stones = Stack::new(crate::blocks::STONE as Id, 32);
        assert_eq!(insert(&mut list, &mut stones, &none), 32);
        let mut pearls = Stack::new(items::PEARL, 16);
        assert_eq!(insert(&mut list, &mut pearls, &none), 8);
        assert_eq!(pearls.n, 8);
        assert_eq!(list[0].id, items::PEARL, "le dernier mis est en tete");
        assert_eq!(load(&list, &none), CAPACITY);
        assert_eq!(bar(load(&list, &none)), Some((13, true)));
        // Plus rien n'entre.
        assert_eq!(insert(&mut list, &mut Stack::new(crate::blocks::STONE as Id, 1), &none), 0);
        // Reprendre : celui de tete, ou le choisi.
        assert_eq!(remove(&mut list, Some(1)).map(|s| s.id), Some(crate::blocks::STONE as Id));
        assert_eq!(remove(&mut list, None).map(|s| (s.id, s.n)), Some((items::PEARL, 8)));
        assert!(list.is_empty() && key(&list) == 0);
        // Une pile pareille se reunit en tete.
        let mut a = Stack::new(items::STICK, 3);
        insert(&mut list, &mut a, &none);
        insert(&mut list, &mut Stack::new(items::BONE, 1), &none);
        insert(&mut list, &mut Stack::new(items::STICK, 2), &none);
        assert_eq!(list.iter().map(|s| (s.id, s.n)).collect::<Vec<_>>(), vec![(items::STICK, 5), (items::BONE, 1)]);
        // Une bourse dans une bourse : quatre parts plus son contenu ; un jūbako n'y entre pas ; un katana seul pese 64.
        assert_eq!(weight(&Stack::new(KINCHAKU, 1), &|_| 10), 14);
        assert!(!fits(&Stack::new(crate::jubako::START as Id, 1)));
        assert_eq!(weight(&Stack::new(items::tool_id(items::SWORD, 2), 1), &none), 64);
        assert_eq!((color(KINCHAKU), color(of_color(14)), is(END)), (None, Some(14), false));
        assert_eq!((shown(3), shown(12), shown(13), shown(15)), (3, 12, 8, 10));
    }
}
