//! Les kakejiku, les rouleaux peints que l'on accroche (D16e : Painting et PaintingVariant de Minecraft 26.3) :
//! - huit baguettes autour d'une fourrure (de toute couleur) font un kakejiku ;
//! - il s'accroche contre le flanc d'un bloc (pas au sol ni au plafond) ; parmi les cinquante et une peintures
//!   que l'on peut accrocher, il prend au hasard l'une des plus grandes qui tiennent la : chacune de ses cases
//!   doit etre libre, devant un bloc plein ; il n'y en a aucune, il ne se pose pas ;
//! - une peinture paire s'etend d'une case vers la droite (de qui la regarde) ou vers le haut ; une impaire est
//!   centree sur la case visee ;
//! - frappe, il se decroche tout entier et rend un kakejiku (rien en creatif) ; il se decroche aussi s'il perd un
//!   seul de ses appuis, ou dans une explosion ; il ne retient pas les corps ;
//! - les quatre elements (Chi, Kaze, Mizu, Hi) ne s'accrochent pas au hasard.
//!
//! G105 : le kakejiku est une entite accrochee (voir `kakeru`) : sa case visee, son sens (`DIRS4`) et sa peinture
//! sont dans ses donnees. Les anciens mondes en avaient fait des blocs `KAKEJIKU` (meta, le sens ; parure, la
//! peinture et la place de la case, `art`) : ils y deviennent des entites.
use crate::blocks::{Box6, B};
use crate::signal::DIRS4;

/// Le kakejiku, apres la tokonoma.
pub const KAKEJIKU: B = crate::tokonoma::END;
/// Fin (exclue).
pub const END: B = KAKEJIKU + 1;

/// Une peinture : son nom, sa largeur et sa hauteur (en blocs), si elle s'accroche au hasard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    pub name: &'static str,
    pub w: u8,
    pub h: u8,
    pub placeable: bool,
}

const fn v(name: &'static str, w: u8, h: u8) -> Variant {
    Variant { name, w, h, placeable: true }
}

const fn element(name: &'static str) -> Variant {
    Variant { name, w: 2, h: 2, placeable: false }
}

/// Les peintures, dans l'ordre de leurs numeros (on n'ajoute qu'a la fin).
pub const VARIANTS: [Variant; 51] = [
    // Un bloc.
    v("Hinode", 1, 1),
    v("Tsuru", 1, 1),
    v("Koi", 1, 1),
    v("Daruma", 1, 1),
    v("Kitsune", 1, 1),
    v("Momiji", 1, 1),
    v("Ume", 1, 1),
    v("Ensō", 1, 1),
    // Deux de large.
    v("Nami", 2, 1),
    v("Hashi", 2, 1),
    v("Fune", 2, 1),
    v("Yūhi", 2, 1),
    v("Tanbo", 2, 1),
    // Deux de haut.
    v("Take", 1, 2),
    v("Tabibito", 1, 2),
    v("Taki", 1, 2),
    // Deux sur deux.
    v("Fuji", 2, 2),
    v("Sakura", 2, 2),
    v("Tōrō", 2, 2),
    v("Neko", 2, 2),
    v("Tora", 2, 2),
    v("Kumadori", 2, 2),
    v("Shiro", 2, 2),
    v("Tsukimi", 2, 2),
    element("Chi"),
    element("Kaze"),
    element("Mizu"),
    element("Hi"),
    // Quatre sur deux.
    v("Ōnami", 4, 2),
    v("Kaidō", 4, 2),
    v("Matsuri", 4, 2),
    v("Kiri", 4, 2),
    v("Kawa", 4, 2),
    // Quatre sur trois.
    v("Gashadokuro", 4, 3),
    v("Ryūjin", 4, 3),
    // Quatre sur quatre.
    v("Hōō", 4, 4),
    v("Gojūnotō", 4, 4),
    v("Raijin", 4, 4),
    v("Hoshi", 4, 4),
    v("Karesansui", 4, 4),
    // Trois sur trois.
    v("Ikebana", 3, 3),
    v("Hotaru", 3, 3),
    v("Kuma", 3, 3),
    v("Orochi", 3, 3),
    v("Shida", 3, 3),
    v("Fukurō", 3, 3),
    v("Himawari", 3, 3),
    v("Shio", 3, 3),
    v("Tanuki", 3, 3),
    // Trois sur quatre.
    v("Uraniwa", 3, 4),
    v("Ike", 3, 4),
];

/// La premiere image de chaque peinture, comptee depuis la premiere de toutes : ligne par ligne.
pub fn first_tile(k: usize) -> u16 {
    VARIANTS[..k].iter().map(|v| v.w as u16 * v.h as u16).sum()
}

/// Toutes les images des peintures.
pub fn tiles() -> u16 {
    first_tile(VARIANTS.len())
}

/// La tuile d'une case de peinture et son quart (0 en haut a gauche, 1 en haut a droite, 2 en bas a gauche, 3 en
/// bas a droite) : les cases se suivent, quatre par tuile.
pub fn cell(variant: usize, col: u8, row: u8) -> (crate::blocks::Tile, u8) {
    let i = first_tile(variant) + row as u16 * VARIANTS[variant].w as u16 + col as u16;
    let q = (i / 4) as crate::blocks::Tile;
    (if q < 64 { crate::blocks::t::PAINTINGS + q } else { crate::blocks::t::PAINTINGS2 + q - 64 }, (i % 4) as u8)
}

/// La case de peinture de rang `i` (dans l'ordre de `first_tile`) : (peinture, colonne, rangee).
pub fn cell_at(i: u16) -> Option<(usize, u8, u8)> {
    let k = (0..VARIANTS.len()).rev().find(|k| first_tile(*k) <= i)?;
    let j = i - first_tile(k);
    let w = VARIANTS[k].w as u16;
    (j < w * VARIANTS[k].h as u16).then(|| (k, (j % w) as u8, (j / w) as u8))
}

/// La parure d'une case : sa peinture, sa colonne (0 a gauche de qui la regarde), sa rangee (0 en haut). Plus un,
/// pour qu'une parure ne soit jamais nulle.
pub fn art(variant: usize, col: u8, row: u8) -> u64 {
    1 + (variant as u64 | (col as u64) << 8 | (row as u64) << 12)
}

/// Ce que dit la parure d'une case.
pub fn read(art: u64) -> Option<(usize, u8, u8)> {
    let a = art.checked_sub(1)?;
    let k = (a & 255) as usize;
    (k < VARIANTS.len()).then(|| (k, ((a >> 8) & 15) as u8, ((a >> 12) & 15) as u8))
}

/// Le sens ou il regarde.
pub fn face(m: u8) -> [i32; 3] {
    DIRS4[(m & 3) as usize]
}

/// La droite de qui le regarde (la gauche du tableau vu de dos).
pub fn right(m: u8) -> [i32; 3] {
    let d = face(m);
    [d[2], 0, -d[0]]
}

/// Les cases d'une peinture accrochee en `at` (la case visee), qui regarde vers `d` : (case, colonne, rangee).
pub fn cells(at: [i32; 3], d: [i32; 3], w: u8, h: u8) -> Vec<([i32; 3], u8, u8)> {
    let r = [d[2], 0, -d[0]];
    let (w, h) = (w as i32, h as i32);
    let mut out = Vec::new();
    for row in 0..h {
        for col in 0..w {
            let (dx, dy) = (col - (w - 1) / 2, h / 2 - row);
            out.push(([at[0] + r[0] * dx, at[1] + dy, at[2] + r[2] * dx], col as u8, row as u8));
        }
    }
    out
}

/// La case visee d'une peinture dont on connait une case : celle qui a servi a l'accrocher.
pub fn anchor(p: [i32; 3], m: u8, variant: usize, col: u8, row: u8) -> [i32; 3] {
    let (w, h) = (VARIANTS[variant].w as i32, VARIANTS[variant].h as i32);
    let r = right(m);
    let (dx, dy) = (col as i32 - (w - 1) / 2, h / 2 - row as i32);
    [p[0] - r[0] * dx, p[1] - dy, p[2] - r[2] * dx]
}

/// Les peintures qui tiennent en `at` vers `d` (`fits` : la case est libre et son appui plein) : les plus grandes
/// de celles que l'on peut accrocher (Painting.create).
pub fn candidates(at: [i32; 3], d: [i32; 3], fits: impl Fn([i32; 3]) -> bool) -> Vec<usize> {
    let ok: Vec<usize> = (0..VARIANTS.len()).filter(|k| VARIANTS[*k].placeable && cells(at, d, VARIANTS[*k].w, VARIANTS[*k].h).iter().all(|c| fits(c.0))).collect();
    let best = ok.iter().map(|k| VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32).max().unwrap_or(0);
    ok.into_iter().filter(|k| VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32 == best).collect()
}

/// La boite que l'on vise : un seizieme d'epaisseur contre son appui.
pub fn plate(m: u8) -> Box6 {
    crate::copper::pointing([0.0, 0.0, 0.0, 1.0, 1.0 / 16.0, 1.0], face(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16e : les tailles de Minecraft ; la parure se relit ; les cases d'une peinture et son ancre ; le choix des
    /// plus grandes ; la recette, le nom.
    #[test]
    fn the_kakejiku_fit_the_wall() {
        let count = |w: u8, h: u8| VARIANTS.iter().filter(|v| v.w == w && v.h == h && v.placeable).count();
        assert_eq!([count(1, 1), count(2, 1), count(1, 2), count(2, 2), count(4, 2), count(4, 3), count(4, 4), count(3, 3), count(3, 4)], [8, 5, 3, 8, 5, 2, 5, 9, 2]);
        assert_eq!(VARIANTS.iter().filter(|v| !v.placeable).count(), 4);
        assert_eq!(tiles(), 321);
        // Quatre cases par tuile : 81 tuiles, 64 dans la place des pierres, 17 apres le dos.
        assert_eq!(cell(0, 0, 0), (crate::blocks::t::PAINTINGS, 0));
        assert_eq!(cell(50, 2, 3), (crate::blocks::t::PAINTINGS2 + 16, 0));
        for i in 0..tiles() {
            let (k, c, r) = cell_at(i).unwrap();
            assert_eq!(first_tile(k) + r as u16 * VARIANTS[k].w as u16 + c as u16, i);
        }
        assert_eq!(cell_at(tiles()), None);
        for k in 0..VARIANTS.len() {
            assert_eq!(read(art(k, 3, 2)), Some((k, 3, 2)));
        }
        assert_eq!(read(0), None);
        // Face au sud (+z) : la droite de qui regarde est l'est (+x) ; deux de large : la case visee et celle de
        // droite ; quatre de haut : une sous la case visee, deux au-dessus.
        let s = crate::signal::index4([0.0, 0.0, 1.0]);
        assert_eq!(right(s), [1, 0, 0]);
        let c = cells([0, 10, 0], face(s), 2, 1);
        assert_eq!(c, vec![([0, 10, 0], 0, 0), ([1, 10, 0], 1, 0)]);
        let c = cells([0, 10, 0], face(s), 4, 4);
        assert_eq!(c.iter().map(|x| x.0[1]).max(), Some(12));
        assert_eq!(c.iter().map(|x| x.0[1]).min(), Some(9));
        assert_eq!(c[0], ([-1, 12, 0], 0, 0));
        for (p, col, row) in cells([5, 10, 3], face(s), 3, 4) {
            assert_eq!(anchor(p, s, 49, col, row), [5, 10, 3]);
        }
        // Un mur de deux sur deux : les huit deux-sur-deux ; une case : les huit d'un bloc.
        let wall = |q: [i32; 3]| (0..=1).contains(&q[0]) && (10..=11).contains(&q[1]);
        let k = candidates([0, 10, 0], face(s), wall);
        assert_eq!(k.len(), 8);
        assert!(k.iter().all(|k| (VARIANTS[*k].w, VARIANTS[*k].h) == (2, 2) && VARIANTS[*k].placeable));
        assert_eq!(candidates([0, 10, 0], face(s), |q| q == [0, 10, 0]).len(), 8);
        assert!(candidates([0, 10, 0], face(s), |_| false).is_empty());
        let p = plate(s);
        assert!(p[2] == 0.0 && p[5] <= 0.07);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(KAKEJIKU as Id), "Kakejiku");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (st, w) = (it::STICK, crate::dyes::wool(crate::dyes::RED) as Id);
        assert_eq!(crate::craft::result(&grid([st, st, st, st, w, st, st, st, st])).map(|s| s.id), Some(KAKEJIKU as Id));
        assert!(!crate::blocks::solid(KAKEJIKU, 0) && crate::items::needs_support(KAKEJIKU));
        assert_eq!(crate::items::support_dir(KAKEJIKU, s), [0, 0, -1]);
    }
}
