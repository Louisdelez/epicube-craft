//! La tokonoma, la niche ou l'on expose un objet (D16d : ItemFrame et GlowItemFrame de Minecraft 26.3) :
//! - huit baguettes autour d'un cuir font une tokonoma ; une tokonoma et une encre de hotaru-ika, une
//!   hotaru-tokonoma, dont l'objet luit dans le noir ;
//! - elle se pose contre une face pleine, dans les six sens, et tombe si on lui retire son appui ; elle ne
//!   retient pas les corps ;
//! - vide, un clic droit y pose un exemplaire de l'objet tenu (en creatif, il reste en main) ; garnie, un clic
//!   droit tourne l'objet d'un huitieme de tour ;
//! - frappee garnie, elle laisse tomber son objet (en creatif, il disparait) ; frappee vide, elle se decroche ;
//! - une balance onmyo dont l'entree est un bloc plein lit la tokonoma accrochee de l'autre cote de ce bloc et
//!   tournee dans le meme sens : 0 vide, sinon 1 a 8 selon le tour de l'objet.
//!
//! Meta : bits 0 a 2, le sens ou elle regarde (comme `suisho::dir`) ; bits 3 a 5, le tour de l'objet (0 a 7).
//! G105 : la tokonoma est une entite accrochee (voir `kakeru`), qui garde cette meta dans ses donnees ; le bloc ne
//! sert plus qu'a l'objet, a ses images et aux anciens mondes (ses blocs y deviennent des entites).
use crate::blocks::{t, Box6, Piece, B};

/// La tokonoma, apres les tetes.
pub const TOKONOMA: B = crate::dokuro::HEADS_END;
/// La hotaru-tokonoma.
pub const HOTARU: B = TOKONOMA + 1;
/// Fin (exclue).
pub const END: B = TOKONOMA + 2;

/// Les huit tours de l'objet.
pub const TURNS: u8 = 8;

/// Une tokonoma ?
pub fn is(b: B) -> bool {
    (TOKONOMA..END).contains(&b)
}

/// Le sens ou elle regarde (hors de son appui).
pub fn face(m: u8) -> [i32; 3] {
    crate::suisho::dir(m)
}

/// Le sens de son appui.
pub fn support(m: u8) -> [i32; 3] {
    crate::signal::neg(face(m))
}

/// Le tour de l'objet (0 a 7).
pub fn turn(m: u8) -> u8 {
    (m >> 3) & 7
}

/// La meta d'une tokonoma qui regarde vers `d`, l'objet tourne de `turn` huitiemes.
pub fn meta(d: [i32; 3], turn: u8) -> u8 {
    crate::suisho::facing(d) | (turn % TURNS) << 3
}

/// L'objet tourne d'un huitieme de plus.
pub fn turned(m: u8) -> u8 {
    (m & 7) | ((turn(m) + 1) % TURNS) << 3
}

/// Ce que lit une balance : 0 vide, sinon 1 a 8 selon le tour.
pub fn signal(has_item: bool, m: u8) -> u8 {
    if has_item {
        turn(m) + 1
    } else {
        0
    }
}

/// La boite que l'on vise (seiziemes) : le cadre de douze sur douze, epais d'un, contre son appui.
pub fn frame(m: u8) -> Box6 {
    crate::copper::pointing([2.0, 0.0, 2.0, 14.0, 1.0, 14.0].map(|v| v / 16.0), face(m))
}

/// Le centre de l'objet expose, dans la case.
pub fn item_center(m: u8) -> [f32; 3] {
    let d = face(m);
    std::array::from_fn(|a| 0.5 - d[a] as f32 * (0.5 - 1.0 / 16.0 - 0.01))
}

/// Ses pieces : le fond (de cuir, ou luisant), puis les quatre baguettes du cadre.
pub fn parts(b: B, m: u8) -> Vec<Piece> {
    let d = face(m);
    let s = |v: [f32; 6]| crate::copper::pointing(v.map(|k| k / 16.0), d);
    let (back, wood) = if b == HOTARU { (t::TOKONOMA + 2, t::TOKONOMA + 3) } else { (t::TOKONOMA, t::TOKONOMA + 1) };
    vec![
        (s([3.0, 0.0, 3.0, 13.0, 0.5, 13.0]), [back; 6], false),
        (s([2.0, 0.0, 2.0, 14.0, 1.0, 3.0]), [wood; 6], false),
        (s([2.0, 0.0, 13.0, 14.0, 1.0, 14.0]), [wood; 6], false),
        (s([2.0, 0.0, 3.0, 3.0, 1.0, 13.0]), [wood; 6], false),
        (s([13.0, 0.0, 3.0, 14.0, 1.0, 13.0]), [wood; 6], false),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16d : le sens et le tour se relisent ; huit tours ; ce que lit la balance ; la boite contre l'appui ; les
    /// recettes, les noms, ce qu'elle rend.
    #[test]
    fn the_tokonoma_shows_and_turns() {
        for d in crate::signal::DIRS6 {
            for k in 0..TURNS {
                let m = meta(d, k);
                assert_eq!((face(m), turn(m)), (d, k));
            }
        }
        let mut m = meta([1, 0, 0], 0);
        for k in 1..=8 {
            m = turned(m);
            assert_eq!(turn(m), k % 8);
            assert_eq!(face(m), [1, 0, 0]);
        }
        assert_eq!(signal(false, meta([0, 1, 0], 5)), 0);
        assert_eq!(signal(true, meta([0, 1, 0], 0)), 1);
        assert_eq!(signal(true, meta([0, 1, 0], 7)), 8);
        // Accrochee a l'ouest d'un bloc (elle regarde vers -x) : contre la face x = 1 de sa case.
        let f = frame(meta([-1, 0, 0], 0));
        assert!(f[3] == 1.0 && f[0] > 0.9);
        assert_eq!(support(meta([-1, 0, 0], 0)), [1, 0, 0]);
        assert!(item_center(meta([0, 1, 0], 0))[1] < 0.1);
        assert!(!crate::blocks::solid(TOKONOMA, 0) && !crate::blocks::opaque(TOKONOMA));
        assert!(crate::items::needs_support(HOTARU));
        assert_eq!(crate::items::support_dir(TOKONOMA, meta([0, 0, 1], 3)), [0, 0, -1]);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(TOKONOMA as Id), "Tokonoma");
        assert_eq!(it::name(HOTARU as Id), "Hotaru-tokonoma");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (s, l) = (it::STICK, it::LEATHER);
        assert_eq!(crate::craft::result(&grid([s, s, s, s, l, s, s, s, s])).map(|s| s.id), Some(TOKONOMA as Id));
        assert_eq!(crate::craft::result(&grid([TOKONOMA as Id, 0, 0, 0, it::GLOW_INK, 0, 0, 0, 0])).map(|s| s.id), Some(HOTARU as Id));
        let mut rng = crate::util::Rng::new(5);
        assert_eq!(it::drops_by(HOTARU, 9, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(HOTARU as Id, 1)]);
        assert_eq!(crate::blocks::container_slots(TOKONOMA), 1);
    }
}
