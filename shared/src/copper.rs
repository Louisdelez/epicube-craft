//! L'akagane ouvrage, qui verdit avec le temps comme le cuivre de Minecraft (WeatheringCopper, ChangeOverTimeBlock,
//! HoneycombItem, CopperBulbBlock, l'eclair qui le nettoie) : sept formes, chacune en quatre etats de patine
//! (neuf, terni, patine, rokusho, le vert-de-gris des toits de temples), cirees ou non.
//!
//! - A chaque tick au hasard, un bloc non cire tente sa chance une fois sur 17,6 (0,05688889). Il regarde les
//!   blocs d'akagane non cires a 4 pas au plus (distance de Manhattan) : un seul plus jeune que lui et il attend ;
//!   sinon sa chance vaut ((plus vieux + 1) / (plus vieux + meme age + 1))², fois 0,75 s'il est encore neuf.
//! - Le rayon de miel (mitsuro) le cire : il ne bouge plus. La hache retire la cire, ou sinon gratte un etat.
//! - La foudre qui le frappe le remet a neuf, puis fait reculer d'un etat 3 a 5 chemins de 1 a 8 pas autour.
//! - L'ampoule bascule a chaque front montant du ki ; allumee, elle donne 15, 12, 8 ou 4 de lumiere selon sa
//!   patine, et 15 a la balance qui la lit.
use crate::blocks::*;

/// Les formes, dans l'ordre des numeros.
pub const BLOCK: u8 = 0;
pub const CUT: u8 = 1;
pub const CHISELED: u8 = 2;
pub const GRATE: u8 = 3;
pub const SLAB: u8 = 4;
pub const STAIRS: u8 = 5;
pub const BULB: u8 = 6;
pub const FORMS: u8 = 7;
/// Etats de patine : 0 neuf, 1 terni, 2 patine, 3 rokusho.
pub const AGES: u8 = 4;
/// Fin (exclue) des numeros de l'akagane ouvrage.
pub const END: B = HIGH.start + FORMS as B * 8;

/// Chance, a chaque tick au hasard, qu'un bloc non cire essaie de vieillir (une fois par jour en moyenne).
pub const TICK_CHANCE: f32 = 0.056_888_89;
/// Distance (de Manhattan) a laquelle un bloc regarde ses voisins avant de vieillir.
pub const SCAN: i32 = 4;
/// Lumiere de l'ampoule allumee, selon sa patine.
pub const BULB_LIGHT: [u8; 4] = [15, 12, 8, 4];

/// Une variante d'akagane ouvrage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Copper {
    pub form: u8,
    pub age: u8,
    pub waxed: bool,
}

/// Forme, patine et cire d'un bloc d'akagane ouvrage (None pour un autre bloc).
pub fn of(b: B) -> Option<Copper> {
    if !(COPPER_BLOCK..END).contains(&b) {
        return None;
    }
    let k = b - COPPER_BLOCK;
    Some(Copper { form: (k / 8) as u8, age: (k % 4) as u8, waxed: k % 8 >= 4 })
}

/// Le numero d'une variante.
pub fn id(form: u8, age: u8, waxed: bool) -> B {
    COPPER_BLOCK + form.min(FORMS - 1) as B * 8 + if waxed { 4 } else { 0 } + age.min(AGES - 1) as B
}

pub fn is_bulb(b: B) -> bool {
    of(b).is_some_and(|c| c.form == BULB)
}

pub fn is_grate(b: B) -> bool {
    of(b).is_some_and(|c| c.form == GRATE)
}

/// L'age d'un bloc qui vieillit encore ou a fini de vieillir (non cire) : c'est lui que ses voisins comptent.
pub fn weathering(b: B) -> Option<u8> {
    of(b).filter(|c| !c.waxed).map(|c| c.age)
}

/// L'etat suivant d'un bloc non cire, s'il n'est pas deja rokusho.
pub fn next(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed && c.age + 1 < AGES)?;
    Some(id(c.form, c.age + 1, false))
}

/// L'etat precedent d'un bloc non cire (ce que gratte la hache), s'il n'est pas neuf.
pub fn previous(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed && c.age > 0)?;
    Some(id(c.form, c.age - 1, false))
}

/// Le bloc remis a neuf (non cire seulement).
pub fn first(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed)?;
    Some(id(c.form, 0, false))
}

/// Le meme bloc, cire (None s'il l'est deja).
pub fn waxed(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed)?;
    Some(id(c.form, c.age, true))
}

/// Le meme bloc sans sa cire (None s'il n'en a pas).
pub fn unwaxed(b: B) -> Option<B> {
    let c = of(b).filter(|c| c.waxed)?;
    Some(id(c.form, c.age, false))
}

/// La chance qu'un bloc d'age `own` passe a l'etat suivant, vu les ages des blocs non cires autour de lui
/// (None : l'un d'eux est plus jeune, il le retient).
pub fn chance(own: u8, neighbours: impl IntoIterator<Item = u8>) -> Option<f32> {
    let (mut older, mut same) = (0u32, 0u32);
    for a in neighbours {
        if a < own {
            return None;
        }
        if a > own {
            older += 1;
        } else {
            same += 1;
        }
    }
    let c = (older + 1) as f32 / (older + same + 1) as f32;
    Some(c * c * if own == 0 { 0.75 } else { 1.0 })
}

/// Les cases a 4 pas au plus (distance de Manhattan) de la case du bloc, sans elle.
pub fn scan_offsets() -> impl Iterator<Item = [i32; 3]> {
    (-SCAN..=SCAN).flat_map(|dx| {
        (-SCAN..=SCAN).flat_map(move |dy| {
            (-SCAN..=SCAN).filter_map(move |dz| (dx.abs() + dy.abs() + dz.abs() <= SCAN && (dx, dy, dz) != (0, 0, 0)).then_some([dx, dy, dz]))
        })
    })
}

/// Tuile d'une variante (toutes ses faces sont pareilles) ; pour l'ampoule, `m` dit si elle est allumee
/// (bit 0) et alimentee (bit 1).
pub fn tile(b: B, m: u8) -> u16 {
    let Some(c) = of(b) else { return 0 };
    let base = t::COPPER0 + c.age as u16 * 8;
    match c.form {
        BLOCK => base,
        CUT | SLAB | STAIRS => base + 1,
        CHISELED => base + 2,
        GRATE => base + 3,
        _ => base + 4 + (m & 3) as u16,
    }
}

/// Nom affiche d'une variante : sa forme, sa patine, sa cire.
pub fn name(b: B) -> Option<String> {
    let c = of(b)?;
    let form = ["Bloc d'akagane", "Akagane taille", "Akagane cisele", "Grille d'akagane", "Demi-bloc d'akagane taille", "Marches d'akagane taille", "Ampoule d'akagane"][c.form as usize];
    let age = ["", " terni", " patine", " rokusho"][c.age as usize];
    Some(format!("{form}{age}{}", if c.waxed { " cire" } else { "" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_round_trip_and_chain() {
        let mut seen = std::collections::HashSet::new();
        for form in 0..FORMS {
            for age in 0..AGES {
                for waxed in [false, true] {
                    let b = id(form, age, waxed);
                    assert!(seen.insert(b));
                    assert_eq!(of(b), Some(Copper { form, age, waxed }));
                }
            }
        }
        assert_eq!(seen.len(), 56);
        assert_eq!((id(0, 0, false), END), (COPPER_BLOCK, HIGH.start + 56));
        assert!(of(COPPER_BLOCK - 1).is_none() && of(END).is_none());
        // Le chemin de la patine, la cire, la hache.
        assert_eq!(next(COPPER_BLOCK), Some(COPPER_BLOCK + 1));
        assert_eq!(next(COPPER_BLOCK + 3), None);
        assert_eq!(next(waxed(COPPER_BLOCK).unwrap()), None);
        assert_eq!(previous(COPPER_BLOCK + 2), Some(COPPER_BLOCK + 1));
        assert_eq!(previous(COPPER_BLOCK), None);
        assert_eq!(waxed(CUT_COPPER + 2), Some(CUT_COPPER + 6));
        assert_eq!(unwaxed(CUT_COPPER + 6), Some(CUT_COPPER + 2));
        assert_eq!(first(COPPER_BULB + 3), Some(COPPER_BULB));
        assert_eq!(first(COPPER_BULB + 7), None);
        assert_eq!(weathering(COPPER_GRATE + 3), Some(3));
        assert_eq!(weathering(COPPER_GRATE + 7), None);
        assert_eq!(name(CUT_COPPER_SLAB + 6).as_deref(), Some("Demi-bloc d'akagane taille patine cire"));
        assert_eq!(name(COPPER_BLOCK).as_deref(), Some("Bloc d'akagane"));
    }

    #[test]
    fn weathering_chance_like_minecraft() {
        // Seul, un bloc neuf a 0,75 ; un bloc terni, 1.
        assert_eq!(chance(0, []), Some(0.75));
        assert_eq!(chance(1, []), Some(1.0));
        // Un voisin plus jeune le retient.
        assert_eq!(chance(1, [2, 0]), None);
        // Entoure de blocs du meme age, il vieillit lentement ; de plus vieux, vite.
        assert_eq!(chance(1, [1, 1, 1]), Some(1.0 / 16.0));
        assert_eq!(chance(1, [2, 2, 1]), Some((3.0f32 / 4.0).powi(2)));
        // La boule de distance 4 compte 128 cases autour du bloc.
        assert_eq!(scan_offsets().count(), 128);
    }

    #[test]
    fn tiles_and_shapes() {
        assert_eq!(tile(COPPER_BLOCK, 0), t::COPPER0);
        assert_eq!(tile(CUT_COPPER_STAIRS + 1, 5), t::COPPER0 + 9);
        assert_eq!(tile(COPPER_BULB + 7, 3), t::COPPER0 + 3 * 8 + 7);
        assert_eq!(shape(CUT_COPPER_SLAB + 5), Shape::Slab);
        assert_eq!(shape(CUT_COPPER_STAIRS + 7), Shape::Stairs);
        assert_eq!(shape(COPPER_BULB), Shape::Cube);
        assert_eq!(material(CUT_COPPER_SLAB + 6), CUT_COPPER + 6);
        assert!(opaque(COPPER_BLOCK) && !opaque(COPPER_GRATE + 2));
        assert_eq!((emit(COPPER_BULB + 1, 0), emit(COPPER_BULB + 1, 1), emit(COPPER_BULB + 7, 3)), (0, 12, 4));
        assert!(is_signal(COPPER_BULB + 5) && !is_signal(COPPER_BLOCK));
    }
}
