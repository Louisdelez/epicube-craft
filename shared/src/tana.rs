//! Les etageres tana, comme les etageres de Minecraft 26.3 (ShelfBlock, ShelfBlockEntity, SideChainPart) :
//! - un dos de bois ecorce et deux planches, tourne vers qui le pose ; trois places en facade, de gauche a droite
//!   pour qui le regarde ;
//! - sans ki, viser une place echange ce que l'on tient avec ce qu'elle porte ;
//! - avec du ki, le tana se lie a ses voisins charges qui regardent du meme cote (trois au plus, la gauche
//!   d'abord) ; viser alors l'un d'eux echange toute la rangee avec la barre d'objets, alignee a droite ;
//! - une balance onmyo posee derriere lit ses places : 1 la gauche, 2 le milieu, 4 la droite.
//!
//! Le contenu est un conteneur de trois cases (`World::chests` au serveur) ; ce qui s'y voit voyage avec le chunk
//! dans la parure du bloc (`Chunk::art`, voir `art`). Les regles de jeu sont au serveur (`server::tana`).
use crate::blocks::{Box6, B};
use crate::items::Id;
use crate::signal::DIRS4;

/// Places d'un tana.
pub const SLOTS: usize = 3;
/// Tanas d'une rangee liee, au plus.
pub const CHAIN: usize = 3;

/// Meta : bits 0 et 1, le sens de sa facade (`DIRS4`) ; bit 2, charge ; bits 3 et 4, lie a son voisin de gauche,
/// de droite (vus de face).
pub const POWERED: u8 = 4;
pub const LINK_LEFT: u8 = 8;
pub const LINK_RIGHT: u8 = 16;

/// La normale de sa facade.
pub fn front(m: u8) -> [i32; 3] {
    DIRS4[(m & 3) as usize]
}

/// Le cote gauche de qui regarde sa facade (la droite est a l'oppose).
pub fn left(m: u8) -> [i32; 3] {
    let f = front(m);
    [-f[2], 0, f[0]]
}

pub fn right(m: u8) -> [i32; 3] {
    let f = front(m);
    [f[2], 0, -f[0]]
}

/// La place visee en `local` (le point touche, en blocs depuis le coin de la case) : un tiers de la largeur
/// chacune, de gauche a droite.
pub fn slot_at(m: u8, local: [f64; 3]) -> usize {
    let r = right(m);
    let along = 0.5 + (local[0] - 0.5) * r[0] as f64 + (local[2] - 0.5) * r[2] as f64;
    ((along * 3.0).floor().max(0.0) as usize).min(SLOTS - 1)
}

/// Les boites du tana dessine facade vers +z, en seiziemes : le dos, la planche du haut, celle du bas.
const FRAME: [Box6; 3] = [[0.0, 0.0, 0.0, 16.0, 16.0, 3.0], [0.0, 12.0, 3.0, 16.0, 16.0, 5.0], [0.0, 0.0, 3.0, 16.0, 4.0, 5.0]];
/// Le dessus de la planche du bas (m) : ce que l'on y pose est dessus.
pub const PLANCHE: f32 = 0.25;
/// Les deux cloisons qui separent les places quand le tana n'est pas lie.
const WALLS: [Box6; 2] = [[5.0, 4.0, 3.0, 6.0, 12.0, 4.0], [10.0, 4.0, 3.0, 11.0, 12.0, 4.0]];

fn turned(b: Box6, m: u8) -> Box6 {
    crate::copper::facing(b.map(|v| v / 16.0), m & 3)
}

/// Ce qui arrete les corps et ce que l'on vise : le dos et les deux planches.
pub fn boxes(m: u8) -> Vec<Box6> {
    FRAME.iter().map(|b| turned(*b, m)).collect()
}

/// Le dessin : le dos (sa face avant en planches), les planches et, sans lien, les cloisons. Chaque boite porte
/// sa tuile par face (+x, -x, +y, -y, +z, -z une fois tournee) : `bare` le bois ecorce, `planks` les planches.
pub fn parts(m: u8, bare: crate::blocks::Tile, planks: crate::blocks::Tile) -> Vec<(Box6, [crate::blocks::Tile; 6], bool)> {
    let mut v: Vec<(Box6, [crate::blocks::Tile; 6], bool)> = FRAME.iter().map(|b| (turned(*b, m), [bare; 6], false)).collect();
    // La face avant du dos, sous les objets, montre les planches.
    let face = match m & 3 {
        0 => 0,
        1 => 1,
        2 => 4,
        _ => 5,
    };
    v[0].1[face] = planks;
    if m & (LINK_LEFT | LINK_RIGHT) == 0 {
        v.extend(WALLS.iter().map(|b| (turned(*b, m), [bare; 6], false)));
    }
    v
}

/// Ou se tient l'objet de la place `k`, en blocs depuis le coin de la case : au milieu de sa place, devant le dos.
pub fn slot_center(m: u8, k: usize) -> [f64; 3] {
    let x = (k as f32 + 0.5) * 16.0 / 3.0;
    let b = turned([x, 8.0, 4.5, x, 8.0, 4.5], m);
    [b[0] as f64, b[1] as f64, b[2] as f64]
}

/// Ce que lit une balance onmyo posee derriere : 1, 2 et 4 pour les places de gauche, du milieu, de droite.
pub fn signal<T>(slots: &[Option<T>]) -> u8 {
    slots.iter().take(SLOTS).enumerate().filter(|(_, s)| s.is_some()).map(|(k, _)| 1u8 << k).sum()
}

/// La case de la barre d'objets (0 a 8) qu'echange la place `j` du tana `i` (de gauche a droite) d'une rangee de
/// `n` : la rangee s'aligne a droite de la barre.
pub fn hotbar_slot(n: usize, i: usize, j: usize) -> usize {
    9 - (n - i) * SLOTS + j
}

/// La parure du tana : le numero de l'objet de chaque place, seize bits chacun. Un numero plus grand ne s'y loge pas :
/// la place y porte `AILLEURS`, et l'ecrit de la case (voir `ecrit`) donne les trois numeros.
pub fn art(ids: [Id; SLOTS]) -> u64 {
    ids.iter().enumerate().map(|(k, id)| ((*id).min(AILLEURS) as u64) << (16 * k)).sum()
}

const AILLEURS: Id = 0xFFFF;

/// L'ecrit de la case : les trois numeros, si l'un d'eux ne tient pas dans la parure ; vide sinon.
pub fn ecrit(ids: [Id; SLOTS]) -> String {
    if ids.iter().all(|id| *id < AILLEURS) { String::new() } else { ids.map(|id| id.to_string()).join(",") }
}

/// Les objets d'un tana, d'apres sa parure et l'ecrit de sa case.
pub fn ids(art: u64, ecrit: Option<&str>) -> [Id; SLOTS] {
    let mut grands = ecrit.unwrap_or("").split(',');
    std::array::from_fn(|k| {
        let grand = grands.next().and_then(|n| n.parse().ok());
        match (art >> (16 * k)) as u16 as Id {
            AILLEURS => grand.unwrap_or(0),
            id => id,
        }
    })
}

/// La rangee liee qui passe par le tana en `p`, de gauche a droite (lui seul s'il n'est pas lie). `get` donne le
/// bloc et la meta d'une case.
pub fn chain(get: impl Fn([i32; 3]) -> (B, u8), p: [i32; 3]) -> Vec<[i32; 3]> {
    let (b, m) = get(p);
    if !crate::woods::is_shelf(b) {
        return vec![];
    }
    let step = |q: [i32; 3], d: [i32; 3]| [q[0] + d[0], q[1], q[2] + d[2]];
    let (l, r) = (left(m), right(m));
    let mut row = vec![p];
    let mut q = p;
    while row.len() < CHAIN && get(q).1 & LINK_LEFT != 0 {
        q = step(q, l);
        row.insert(0, q);
    }
    q = p;
    while row.len() < CHAIN && get(q).1 & LINK_RIGHT != 0 {
        q = step(q, r);
        row.push(q);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::woods;

    #[test]
    fn slots_go_left_to_right_for_who_looks() {
        // Facade vers +z : on regarde vers -z, la gauche est a -x.
        assert_eq!((left(2), right(2), front(2)), ([-1, 0, 0], [1, 0, 0], [0, 0, 1]));
        assert_eq!((slot_at(2, [0.1, 0.5, 0.4]), slot_at(2, [0.5, 0.5, 0.4]), slot_at(2, [0.9, 0.5, 0.4]), slot_at(2, [1.0, 0.5, 0.4])), (0, 1, 2, 2));
        // Facade vers +x : la gauche est a +z.
        assert_eq!(left(0), [0, 0, 1]);
        assert_eq!((slot_at(0, [0.4, 0.5, 0.9]), slot_at(0, [0.4, 0.5, 0.1])), (0, 2));
        // Facade vers -z : la gauche est a +x.
        assert_eq!((slot_at(3, [0.9, 0.5, 0.6]), slot_at(3, [0.1, 0.5, 0.6])), (0, 2));
        // L'objet de la place de gauche d'un tana vers +x : devant le dos (x plus grand), cote +z.
        let c = slot_center(0, 0);
        assert!(c[0] > 0.25 && c[0] < 0.3 && c[2] > 0.8 && (c[1] - 0.5).abs() < 1e-6, "{c:?}");
        let c = slot_center(2, 1);
        assert!((c[0] - 0.5).abs() < 1e-6 && c[2] > 0.25 && c[2] < 0.3);
    }

    #[test]
    fn a_shelf_and_its_drawing() {
        // Dos de trois seiziemes, planches de deux en saillie ; vers +x le dos est a l'ouest.
        assert_eq!(boxes(2)[0], [0.0, 0.0, 0.0, 1.0, 1.0, 0.1875]);
        assert_eq!(boxes(0)[0], [0.0, 0.0, 0.0, 0.1875, 1.0, 1.0]);
        assert_eq!(boxes(2)[2], [0.0, 0.0, 0.1875, 1.0, 0.25, 0.3125]);
        // Sans lien, deux cloisons ; la face avant du dos montre les planches.
        let p = parts(2, 7, 9);
        assert_eq!((p.len(), p[0].1[4], p[0].1[5], p[1].1[4]), (5, 9, 7, 7));
        assert_eq!(parts(1 | POWERED | LINK_LEFT, 7, 9).len(), 3);
        assert_eq!(parts(1, 7, 9)[0].1[1], 9);
    }

    #[test]
    fn what_a_comparator_and_the_hotbar_see() {
        assert_eq!((signal::<u8>(&[None, None, None]), signal(&[Some(1), None, None]), signal(&[None, Some(1), None]), signal(&[Some(1), Some(1), Some(1)])), (0, 1, 2, 7));
        // Un tana seul : les cases 7 a 9 ; deux : 4 a 9 ; trois : toute la barre.
        assert_eq!((hotbar_slot(1, 0, 0), hotbar_slot(1, 0, 2), hotbar_slot(2, 0, 0), hotbar_slot(2, 1, 2), hotbar_slot(3, 0, 0), hotbar_slot(3, 2, 2)), (6, 8, 3, 8, 0, 8));
        let a = art([5, 0, 65534]);
        assert_eq!((ids(a, None), ids(0, None), ecrit([5, 0, 65534])), ([5, 0, 65534], [0, 0, 0], String::new()));
        // Un objet d'un pays ne tient pas dans la parure : l'ecrit de la case le donne.
        let grands = [5, crate::registre::PAYS + 7, crate::mods::MORE_ITEMS];
        assert_eq!(ids(art(grands), Some(&ecrit(grands))), grands);
    }

    #[test]
    fn a_chain_reads_left_to_right() {
        let shelf = woods::shelf(woods::SUGI);
        // Trois tanas vers +z le long de x : la gauche est a -x.
        let m = 2 | POWERED;
        let row = [(0, m | LINK_RIGHT), (1, m | LINK_LEFT | LINK_RIGHT), (2, m | LINK_LEFT), (3, m)];
        let get = |q: [i32; 3]| row.iter().find(|r| r.0 == q[0] && q[2] == 0).map_or((crate::blocks::AIR, 0), |r| (shelf, r.1));
        assert_eq!(chain(get, [1, 0, 0]), vec![[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
        assert_eq!(chain(get, [2, 0, 0]), vec![[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
        assert_eq!(chain(get, [3, 0, 0]), vec![[3, 0, 0]]);
        assert_eq!(chain(get, [5, 0, 0]), Vec::<[i32; 3]>::new());
    }
}
