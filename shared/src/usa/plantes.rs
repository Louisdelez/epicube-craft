//! Les plantes du desert et des vergers (lots T7, V4, V6 et V7) : le saguaro et l'arbre de Josue, qui se batissent et
//! poussent ; l'agave, le figuier de Barbarie et les buissons a baies, qu'on cueille a la main ; les fruits qui pendent
//! sous le feuillage de leur arbre ; le manoomin des lacs et le kuzu.
//!
//! Les ages d'un buisson, d'un fruit ou du manoomin sont dans la meta (0 a 3) ; mur, on le cueille sans le casser.
use super::{contrees as co, Autour};
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::items::{self, Id, Stack};
use crate::util::{hash, Rng};

/// L'age ou l'on cueille.
pub const MUR: u8 = 3;

/// Les boites d'un saguaro : un fut de dix seiziemes, et un coude vers chaque voisin de son espece.
pub fn boites(b: B, near: &dyn Fn(i32, i32) -> B) -> Vec<Box6> {
    let mut v = vec![[0.1875, 0.0, 0.1875, 0.8125, 1.0, 0.8125]];
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if near(dx, dz) == b {
            v.push(match (dx, dz) {
                (1, 0) => [0.8125, 0.125, 0.25, 1.0, 0.75, 0.75],
                (-1, 0) => [0.0, 0.125, 0.25, 0.1875, 0.75, 0.75],
                (0, 1) => [0.25, 0.125, 0.8125, 0.75, 0.75, 1.0],
                _ => [0.25, 0.125, 0.0, 0.75, 0.75, 0.1875],
            });
        }
    }
    v
}

/// Qui s'y frotte s'y pique.
pub fn pique(b: B) -> bool {
    matches!(b, SAGUARO | AGAVE | FIGUIER)
}

/// Ce qu'on cueille sur une plante mure : l'objet, combien, et l'age ou elle repart (None : le fruit quitte la branche).
pub fn cueillette(b: B, rng: &mut Rng) -> Option<(Id, u8, Option<u8>)> {
    let mut n = |a, z| rng.range(a, z + 1) as u8;
    Some(match b {
        AGAVE => (COEUR_AGAVE, 1, Some(0)),
        FIGUIER => (FIGUE_BARBARIE, n(1, 3), Some(1)),
        MYRTILLIER => (MYRTILLES, n(2, 4), Some(1)),
        CANNEBERGIER => (BAIES_CANNEBERGE, n(2, 4), Some(1)),
        POMMES_BRANCHE => (items::APPLE, n(1, 2), None),
        PECANS_BRANCHE => (NOIX_PECAN, n(1, 3), None),
        AVOCATS_BRANCHE => (AVOCAT, n(1, 2), None),
        MIKANS_BRANCHE => (MIKAN, n(1, 3), None),
        PLANT_MANOOMIN => (MANOOMIN, n(2, 4), Some(0)),
        _ => return crate::suisse::vergers::cueillette(b, rng),
    })
}

/// Ce que rend une de ces plantes cassee.
pub fn rend(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Option<Vec<Stack>> {
    let plus = rng.range(0, fortune.max(0) + 1) as u8;
    Some(match b {
        // Le manoomin ne se prend qu'en barque, sans casser la plante.
        PLANT_MANOOMIN => vec![],
        KUZU => vec![],
        KUZU_RACINE => vec![Stack::new(GRAINES_KUZU, 1 + plus)],
        TETE_JOSUE => if rng.chance(0.5) { vec![Stack::new(items::STRING, 1)] } else { vec![] },
        BARRAGE => vec![Stack::new(items::STICK, rng.range(2, 5) as u8)],
        // Un buisson se deplante ; mur, il rend aussi ses fruits. Un fruit vert ne rend rien.
        _ if genre(b) == Some(Genre::Baies) => {
            let mut v = match b {
                MYRTILLIER => vec![Stack::new(MYRTILLES, 1)],
                CANNEBERGIER => vec![Stack::new(BAIES_CANNEBERGE, 1)],
                _ => vec![Stack::new(b, 1)],
            };
            if m & 3 == MUR {
                let (id, n, _) = cueillette(b, rng)?;
                v.push(Stack::new(id, n + plus));
            }
            v
        }
        _ if genre(b) == Some(Genre::Fruit) => {
            if m & 3 < MUR {
                return Some(vec![]);
            }
            let (id, n, _) = cueillette(b, rng)?;
            vec![Stack::new(id, n + plus)]
        }
        _ => return None,
    })
}

/// La plante que pose un objet (les baies se sement, le manoomin se jette dans l'eau).
pub fn plant(id: Id) -> Option<B> {
    Some(match id {
        MYRTILLES => MYRTILLIER,
        BAIES_CANNEBERGE => CANNEBERGIER,
        MANOOMIN => PLANT_MANOOMIN,
        GRAINES_KUZU => KUZU_RACINE,
        _ => return None,
    })
}

/// La chance de gagner un age a chaque tick au hasard, au climat qui lui plait.
pub fn chance(b: B) -> f64 {
    match genre(b) {
        Some(Genre::Fruit) => 1.0 / 6.0,
        Some(Genre::Lacustre) => 1.0 / 5.0,
        _ if b == AGAVE => 1.0 / 12.0,
        _ => 1.0 / 7.0,
    }
}

/// Jusqu'ou il court hors du Japon, ou rien ne le mange.
pub const KUZU_AU_LOIN: i32 = 32;

/// La distance ou le kuzu s'arrete, en blocs depuis sa racine : sage au Japon, chez lui ; envahissant dans le Sud des
/// USA, ou on l'a seme en 1876 et ou rien ne l'arretait.
pub fn portee_du_kuzu(dim: crate::terre::Terre) -> i32 {
    if dim == crate::terre::JAPON { 3 } else { KUZU_AU_LOIN }
}

/// Ce que le kuzu laisse libre : les coffres, les fours, les portes et les panneaux.
pub fn epargne(b: B) -> bool {
    is_chest(b) || crate::ro::is_oven(b) || crate::jubako::is(b) || crate::woods::is_sign(b) || matches!(shape(b), Shape::Door | Shape::Trapdoor | Shape::Gate)
}

/// Les faces que le kuzu couvrirait en `p` (meta : `tsuta::bit`, et 32 pour le sol) ; zero s'il n'y tient pas, ou s'il
/// barrerait une porte.
pub fn faces_du_kuzu(get: crate::signal::Get, p: [i32; 3]) -> u8 {
    let mut m = 0;
    for d in crate::signal::DIRS6 {
        let (b, bm) = get(crate::signal::add(p, d));
        if matches!(shape(b), Shape::Door | Shape::Gate) {
            return 0;
        }
        if !epargne(b) && b != KUZU && crate::tsuta::full_face(b, bm, crate::signal::neg(d)) {
            m |= if d == [0, -1, 0] { 32 } else { crate::tsuta::bit(d) };
        }
    }
    m
}

/// Les cases d'un saguaro, le pied en (0, 0, 0) : un fut, et jusqu'a quatre bras qui se redressent.
pub fn saguaro(r: u32) -> Vec<[i32; 3]> {
    let h = 5 + (r % 5) as i32;
    let mut v: Vec<[i32; 3]> = (0..h).map(|y| [0, y, 0]).collect();
    for (k, d) in [[1, 0], [0, 1], [-1, 0], [0, -1]].into_iter().enumerate() {
        let t = r >> (4 + k * 5) & 31;
        if t % 3 == 0 {
            continue;
        }
        let bas = 2 + (t / 3 % 3) as i32;
        for y in bas..(bas + 2 + (t / 9) as i32).min(h) {
            v.push([d[0], y, d[1]]);
        }
    }
    v
}

/// Les cases d'un arbre de Josue : le tronc fourchu et ses tetes piquantes.
pub fn josue(r: u32) -> (Vec<[i32; 3]>, Vec<[i32; 3]>) {
    let h = 2 + (r % 3) as i32;
    let mut tronc: Vec<[i32; 3]> = (0..h).map(|y| [0, y, 0]).collect();
    let mut tetes = Vec::new();
    let sens = [[1, 0], [0, 1], [-1, 0], [0, -1]];
    for k in 0..2 + (r >> 3) % 2 {
        let d = sens[((r >> 5) + k) as usize % 4];
        let long = 1 + (r >> (8 + k * 2) & 1) as i32;
        let y = h - 1 + (k % 2) as i32;
        for j in 1..=long {
            tronc.push([d[0] * j, y, d[1] * j]);
        }
        let monte = 1 + (r >> (14 + k * 2) & 1) as i32;
        for j in 1..monte {
            tronc.push([d[0] * long, y + j, d[1] * long]);
        }
        tetes.push([d[0] * long, y + monte, d[1] * long]);
    }
    tetes.push([0, h, 0]);
    tetes.retain(|t| !tronc.contains(t));
    (tronc, tetes)
}

/// Combien de colonnes sur cent mille portent un saguaro, un arbre de Josue.
fn part(p: crate::gen::Pays) -> (u32, u32) {
    match p {
        co::SONORA => (560, 0),
        co::VALLEE_BRULANTE => (0, 130),
        co::GRAND_BASSIN => (0, 60),
        co::PLATEAU_ROUGE => (0, 40),
        _ => (0, 0),
    }
}

/// Pose les saguaros et les arbres de Josue du chunk, ceux des colonnes voisines compris.
pub(super) fn semer(c: &mut Chunk, a: &Autour, x0: i32, z0: i32, ville: &dyn Fn(i32, i32) -> bool) {
    const BORD: i32 = 3;
    for (z, x) in (z0 - BORD..z0 + 16 + BORD).flat_map(|z| (x0 - BORD..x0 + 16 + BORD).map(move |x| (z, x))) {
        let r = hash(x, 0x3E1, z, a.seed.n);
        if r % 100_000 >= 600 {
            continue;
        }
        let (h, p) = a.colonne(x, z);
        let (s, j) = part(p);
        if r % 100_000 >= s.max(j) || h <= a.seed.sea() || h as usize + 20 >= H || ville(x, z) {
            continue;
        }
        let t = hash(x, 0x3E2, z, a.seed.n);
        let mut poser = |q: [i32; 3], b: B| {
            let (lx, y, lz) = (x + q[0] - x0, h + 1 + q[1], z + q[2] - z0);
            // Un bras ne se plante pas dans une butte.
            if (0..16).contains(&lx) && (0..16).contains(&lz) && y > a.colonne(x + q[0], z + q[2]).0 {
                let cur = c.get(lx as usize, y as usize, lz as usize);
                if cur == AIR || plante_de(cur) || cur == b || cur == CACTUS {
                    c.set(lx as usize, y as usize, lz as usize, b);
                }
            }
        };
        if s > 0 {
            for q in saguaro(t) {
                poser(q, SAGUARO);
            }
        } else {
            let (tronc, tetes) = josue(t);
            tronc.into_iter().for_each(|q| poser(q, JOSUE));
            tetes.into_iter().for_each(|q| poser(q, TETE_JOSUE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T7 : un bras de saguaro tient toujours au fut, un arbre de Josue a ses tetes sur son bois.
    #[test]
    fn les_bras_tiennent() {
        for k in 0..4000u32 {
            let r = hash(k as i32, 1, 2, 3);
            let s = saguaro(r);
            for p in &s {
                assert!(p[1] == 0 || s.contains(&[p[0], p[1] - 1, p[2]]) || s.contains(&[0, p[1], 0]), "{p:?}");
            }
            let (tronc, tetes) = josue(r);
            assert!(!tetes.is_empty());
            for p in &tetes {
                assert!(tronc.contains(&[p[0], p[1] - 1, p[2]]), "{r} {p:?} {tronc:?}");
            }
            assert!(s.iter().chain(&tronc).chain(&tetes).all(|p| p[0].abs() <= 3 && p[2].abs() <= 3));
        }
    }

    /// V4 : tout ce qui se cueille donne un objet, et repart plus jeune.
    #[test]
    fn chaque_cueillette_donne() {
        let mut rng = Rng::new(4);
        for b in (0..NEUFS.len() as B).map(|k| BLOCS + k).filter(|b| agee(*b)) {
            let (_, n, suite) = cueillette(b, &mut rng).unwrap_or_else(|| panic!("{}", neuf(b).unwrap().mot));
            assert!(n >= 1 && suite.is_none_or(|a| a < MUR));
            assert_eq!(suite.is_none(), genre(b) == Some(Genre::Fruit));
            assert!(rend(b, MUR, &mut rng, 0).is_some());
        }
    }
}
