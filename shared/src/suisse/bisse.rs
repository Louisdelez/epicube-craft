//! Le bisse (lot B2 de son plan) : un canal de bois qui amene l'eau du torrent aux champs secs des Grandes vallees.
//!
//! Le Valais en compte plus de six cents. Ici, un bisse est une suite de blocs `BISSE` qui se touchent par un cote ;
//! il est en eau s'il touche l'eau par un bout (de cote, ou l'eau juste au-dessus de lui) et si, depuis l'eau, il ne
//! remonte jamais : l'eau descend d'un bloc au plus a chaque pas, ou reste a niveau. Un champ a quatre blocs d'un
//! bisse en eau, au niveau de sa terre ou un au-dessus, est arrose comme pres d'une mare.
//!
//! Dans les Grandes vallees (`seche`), les cultures attendent l'eau : sur une terre labouree seche, elles ne poussent
//! pas du tout. Ailleurs, rien ne change.
use super::contrees as c;
use crate::apport::BISSE;
use crate::blocks::*;
use crate::gen::Pays;
use std::collections::{HashSet, VecDeque};

pub type P3 = [i32; 3];

/// Jusqu'ou un bisse arrose, comme l'eau d'une mare (FarmBlock.isNearWater).
pub const PORTEE: i32 = 4;
/// Le plus long bisse qu'on suit jusqu'a son torrent, en blocs.
pub const LONGUEUR: usize = 1024;

const COTES: [P3; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

fn plus(p: P3, d: P3) -> P3 {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

/// Ce bloc de bisse touche-t-il le torrent ?
fn a_la_prise(p: P3, get: &dyn Fn(P3) -> B) -> bool {
    get(plus(p, [0, 1, 0])) == WATER || COTES.iter().any(|d| get(plus(p, *d)) == WATER)
}

/// Le bisse en `p` porte-t-il l'eau ? On le remonte vers l'amont (a niveau ou d'un bloc plus haut a chaque pas)
/// jusqu'a sa prise d'eau.
pub fn en_eau(p: P3, get: &dyn Fn(P3) -> B) -> bool {
    if get(p) != BISSE {
        return false;
    }
    let mut vus: HashSet<P3> = HashSet::from([p]);
    let mut file = VecDeque::from([p]);
    while let Some(q) = file.pop_front() {
        if a_la_prise(q, get) {
            return true;
        }
        for d in COTES {
            for dy in [0, 1] {
                let r = plus(q, [d[0], dy, d[2]]);
                if vus.len() < LONGUEUR && !vus.contains(&r) && get(r) == BISSE {
                    vus.insert(r);
                    file.push_back(r);
                }
            }
        }
    }
    false
}

/// La terre labouree en `p` est-elle arrosee par un bisse en eau ?
pub fn arrose(p: P3, get: &dyn Fn(P3) -> B) -> bool {
    let mut vus = Vec::new();
    for dy in 0..=1 {
        for dz in -PORTEE..=PORTEE {
            for dx in -PORTEE..=PORTEE {
                let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                if get(q) == BISSE && !vus.iter().any(|v: &P3| (v[0] - q[0]).abs() + (v[2] - q[2]).abs() <= 1 && (v[1] - q[1]).abs() <= 1) {
                    if en_eau(q, get) {
                        return true;
                    }
                    vus.push(q);
                }
            }
        }
    }
    false
}

/// Les Grandes vallees, ou les cultures attendent l'eau.
pub fn seche(p: Pays) -> bool {
    matches!(p, c::PLAINE_FLEUVE | c::STEPPE_ROCHEUSE | c::VIGNES_MURS | c::PINEDE_CLAIRE | c::ABRICOTIERS)
}

pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::items::Id;
    // Le canal de meleze, comme ceux du Valais.
    let dalle = crate::woods::slab(crate::woods::MELEZE) as Id;
    crate::craft::add(v, &["D D", " D "], &[('D', dalle)], BISSE as Id, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Un torrent en x = 0, un bisse qui en part, un champ a soixante blocs.
    fn vallee(bisse: impl Iterator<Item = P3>) -> HashMap<P3, B> {
        let mut m: HashMap<P3, B> = bisse.map(|p| (p, BISSE)).collect();
        m.insert([0, 10, 0], WATER);
        m.insert([60, 0, 0], FARMLAND);
        m
    }

    /// Le bisse descend la pente du torrent au champ : il l'arrose ; coupe, ou remontant, il ne l'arrose plus.
    #[test]
    fn un_bisse_arrose_un_champ_a_soixante_blocs() {
        // Il part du torrent a dix blocs de haut et descend d'un bloc tous les six.
        let pente = |x: i32| [x, 10 - x / 6, 0];
        let v = vallee((1..=57).map(pente));
        let get = |p: P3| v.get(&p).copied().unwrap_or(AIR);
        assert!(en_eau(pente(57), &get));
        assert!(arrose([60, 0, 0], &get));
        // Sans bisse, le champ est sec.
        let rien = vallee(std::iter::empty());
        assert!(!arrose([60, 0, 0], &|p| rien.get(&p).copied().unwrap_or(AIR)));
        // Coupe au milieu, le bout d'aval est sec.
        let coupe = vallee((1..=57).filter(|x| *x != 30).map(pente));
        assert!(!arrose([60, 0, 0], &|p| coupe.get(&p).copied().unwrap_or(AIR)));
        // L'eau ne remonte pas : un bisse qui monte vers le champ reste sec a son bout.
        let monte = vallee((1..=57).map(|x| [x, 10 + x / 6, 0]));
        let get = |p: P3| monte.get(&p).copied().unwrap_or(AIR);
        assert!(en_eau([1, 10, 0], &get) && !en_eau([57, 19, 0], &get));
    }

    #[test]
    fn les_grandes_vallees_sont_seches() {
        assert!(seche(c::STEPPE_ROCHEUSE) && seche(c::VIGNES_MURS) && !seche(c::COLLINES_CULTIVEES) && !seche(c::ALPAGE));
    }
}
