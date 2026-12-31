//! Le kinchaku, la bourse a cordon :
//! - nu ou de l'une des seize couleurs (une bourse et une teinture, son contenu garde) ;
//! - il tient ce qui y entre vraiment (`rangement::BOURSE`) : cinq litres et demi, douze kilos ; le sac de guide, quatre-vingts litres et
//!   trente-cinq kilos. Une bourse entre dans un sac de guide, pas l'inverse ;
//! - le dernier objet mis est en tete ; un objet pareil a un autre le rejoint, et repasse en tete ; on reprend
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
use crate::items::{self, Id, Slot, Stack};
use crate::rangement::{self as rg, Dedans};

/// La bourse nue, puis les seize teintes dans l'ordre des couleurs (`dyes`).
pub const KINCHAKU: Id = items::KINCHAKU;
/// Fin (exclue).
pub const END: Id = KINCHAKU + 17;
/// Une bourse, nue ou teinte, l'atlas, qui range des cartes comme une bourse ses objets, ou le sac de guide.
pub fn is(id: Id) -> bool {
    (KINCHAKU..END).contains(&id) || matches!(id, ATLAS | SAC_GUIDE)
}

/// Les cartes que range l'atlas.
pub const CARTES: usize = 27;

/// Ce que tient ce sac.
pub fn dedans(sac: Id) -> Dedans {
    if sac == SAC_GUIDE { rg::SAC_A_DOS } else { rg::BOURSE }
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

/// Range ce qu'on peut de `st` dans le contenu ; rend le nombre range.
fn insert(d: &Dedans, list: &mut Vec<Stack>, st: &mut Stack) -> u8 {
    if !fits(st) {
        return 0;
    }
    let l: Vec<Slot> = list.iter().map(|s| Some(*s)).collect();
    let n = rg::combien(d, &l, st);
    let mut reste = n;
    // Les pareils se retrouvent, et repassent en tete.
    if let Some(k) = list.iter().position(|s| items::same(s, st) && s.n < items::max_stack(s.id)).filter(|_| n > 0) {
        let had = list.remove(k);
        let m = reste.min(items::max_stack(had.id) - had.n);
        list.insert(0, Stack { n: had.n + m, ..had });
        reste -= m;
    }
    if reste > 0 {
        list.insert(0, Stack { n: reste, ..*st });
    }
    st.n -= n;
    n
}

/// Range `st` dans le contenu de `sac` : l'atlas ne prend que les ezu dessines, vingt-sept au plus, un par page ; la
/// bourse et le sac de guide, tout ce qui y tient.
pub fn range(sac: Id, list: &mut Vec<Stack>, st: &mut Stack) -> u8 {
    if sac != ATLAS {
        return insert(&dedans(sac), list, st);
    }
    if st.id != items::EZU || st.n == 0 || list.len() >= CARTES || list.iter().any(|s| s.art == st.art) {
        return 0;
    }
    list.insert(0, Stack { n: 1, ..*st });
    st.n -= 1;
    1
}

/// A quel point ce sac est plein (0 a 1), de place ou de poids.
pub fn plein(sac: Id, list: &[Stack]) -> f64 {
    if sac == ATLAS {
        return list.len() as f64 / CARTES as f64;
    }
    rg::plein(&dedans(sac), &list.iter().map(|s| Some(*s)).collect::<Vec<_>>())
}

/// Reprend un objet (BundleContents.Mutable.removeOne) : le choisi s'il y en a un, sinon celui de tete.
pub fn remove(list: &mut Vec<Stack>, chosen: Option<usize>) -> Option<Stack> {
    if list.is_empty() {
        return None;
    }
    let k = chosen.filter(|k| *k < list.len()).unwrap_or(0);
    Some(list.remove(k))
}

/// La barre de la bourse (sur 13) : sa largeur, et si elle est pleine (rouge, sinon bleue).
pub fn bar(plein: f64) -> Option<(u32, bool)> {
    (plein > 0.0).then(|| ((1.0 + plein * 12.0).round() as u32, plein > 0.96)).map(|(l, p)| (l.min(13), p))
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
    fn une_bourse_tient_ce_qui_y_entre() {
        let mut list = Vec::new();
        let mets = |list: &mut Vec<Stack>, id: Id, n: u8| {
            let mut st = Stack::new(id, n);
            range(KINCHAKU, list, &mut st)
        };
        // Un bloc d'un metre, un katana : non ; des perles, des lingots : jusqu'a douze kilos.
        assert_eq!((mets(&mut list, crate::blocks::STONE as Id, 1), mets(&mut list, items::tool_id(items::SWORD, 2), 1)), (0, 0));
        assert_eq!(mets(&mut list, items::DIAMOND, 3), 3);
        let n = mets(&mut list, items::IRON_INGOT, 64);
        assert!((5..20).contains(&n), "{n} lingots");
        assert_eq!(list[0].id, items::IRON_INGOT, "le dernier mis est en tete");
        assert_eq!(mets(&mut list, items::IRON_INGOT, 1), 0);
        assert_eq!(bar(plein(KINCHAKU, &list)), Some((13, true)));
        // Reprendre : celui de tete, ou le choisi.
        assert_eq!(remove(&mut list, Some(1)).map(|s| s.id), Some(items::DIAMOND));
        assert_eq!(remove(&mut list, None).map(|s| (s.id, s.n)), Some((items::IRON_INGOT, n)));
        assert!(list.is_empty() && key(&list) == 0);
        // Les pareils se reunissent en tete.
        for (id, n) in [(items::APPLE, 2), (items::DIAMOND, 1), (items::APPLE, 1)] {
            assert_eq!(mets(&mut list, id, n), n);
        }
        assert_eq!(list.iter().map(|s| (s.id, s.n)).collect::<Vec<_>>(), vec![(items::APPLE, 3), (items::DIAMOND, 1)]);
        // Une bourse n'entre pas dans une bourse, mais dans un sac de guide, ou elle pese ce qu'elle tient.
        rg::retenir(key(&list), list.clone());
        let pleine = Stack { art: key(&list), ..Stack::new(KINCHAKU, 1) };
        assert!(crate::pesee::kilos(&pleine) > crate::pesee::kilos(&Stack::new(KINCHAKU, 1)) + 0.8);
        assert_eq!((range(KINCHAKU, &mut Vec::new(), &mut { pleine }), range(SAC_GUIDE, &mut Vec::new(), &mut { pleine })), (0, 1));
        assert!(!fits(&Stack::new(crate::jubako::START as Id, 1)));
        assert_eq!((color(KINCHAKU), color(of_color(14)), is(END)), (None, Some(14), false));
        assert_eq!((shown(3), shown(12), shown(13), shown(15)), (3, 12, 8, 10));
    }
}
