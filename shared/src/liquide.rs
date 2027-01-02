//! L'eau, la lave et le petrole dans les cases du monde : ce que dit leur meta, leur vraie hauteur, leur courant.
//!
//! - `0`, les plantes et les bulles : une eau **naturelle** (la mer, un lac, une mare), ou la lave d'un lac ;
//! - `1..=7`, `8` : l'eau qui coulait avant le vrai moteur des liquides (voir `science::nappe`) ; elle se lit encore ;
//! - `CM + 1..=CM + 100` : tant de centimetres. Un centimetre sur un metre carre, c'est dix litres : un seau. La lave s'y lit de
//!   cinq en cinq centimetres, avec cinq etats de croute ;
//! - `FILET..FILET + 8` : un filet qui tombe, plus ou moins gros. On passe au travers ;
//! - `CHUTE` : le rideau d'une chute naturelle, que sa riviere nourrit toujours. Il tient tant que l'eau arrive au-dessus de lui.
//!
//! Une case ne tient qu'un liquide : le plus lourd est dessous, le plus leger dans la case du dessus. Le petrole flotte donc dans la premiere
//! case que l'eau ne touche pas ; sa vraie place est plus bas, posee sur la surface de l'eau (`creux`).
use crate::blocks::{self, B, LAVA, WATER};
use crate::physics::BlockSource;
use glam::DVec3;
/// Le petrole brut, hors de ses roches.
pub use crate::apport::NAPPE_PETROLE as BRUT;

pub const CM: u8 = 129;
pub const FILET: u8 = 230;
pub const FILETS: u8 = 8;
pub const CHUTE: u8 = FILET + FILETS;
/// La surface d'une eau naturelle est un peu plus basse que ses berges (comme `science::nappe::RASE`).
pub const RASE: f64 = 0.875;
/// Un seau : dix litres (m3).
pub const SEAU: f64 = 0.01;

pub fn liquide(b: B) -> bool {
    matches!(b, WATER | LAVA | BRUT)
}
/// Ce que pese un metre cube (kg).
pub fn densite(b: B) -> f64 {
    match b {
        LAVA => 2400.0,
        BRUT => 870.0,
        _ => 1000.0,
    }
}
/// Ce liquide entre-t-il dans une case qui tient `x` : de l'air, ce qu'il emporte, ou un liquide plus leger, sous lequel il passe ?
pub fn entre(b: B, x: B) -> bool {
    if liquide(x) { densite(b) > densite(x) } else { blocks::holds_fluid(x) }
}
/// Une eau (ou une lave) naturelle, qui n'a pas ete mesuree.
pub fn naturel(b: B, m: u8) -> bool {
    liquide(b) && blocks::fluid_source(b, m)
}
/// Un liquide mesure.
pub fn mesure(b: B, m: u8) -> bool {
    liquide(b) && (CM + 1..=CM + 100).contains(&m)
}
/// La grosseur d'un filet qui tombe (0 a 7).
pub fn filet(b: B, m: u8) -> Option<u8> {
    if liquide(b) && (FILET..FILET + FILETS).contains(&m) {
        Some(m - FILET)
    } else if liquide(b) && (m == 8 || m == CHUTE) {
        Some(FILETS - 1)
    } else {
        None
    }
}
/// La meta de tant de centimetres d'eau, ou de petrole.
pub fn eau(cm: i32) -> u8 {
    CM + cm.clamp(1, 100) as u8
}
/// La meta de tant de centimetres de lave, dont il reste cette part liquide.
pub fn lave(cm: i32, liquide: f64) -> u8 {
    let cinq = ((cm + 4) / 5).clamp(1, 20) as u8;
    CM + 1 + (cinq - 1) * 5 + croute_de(liquide)
}
fn croute_de(liquide: f64) -> u8 {
    ((1.0 - liquide) * 6.0).clamp(0.0, 4.0) as u8
}
/// La croute d'une lave : 0 (vive) a 4 (presque figee).
pub fn croute(b: B, m: u8) -> u8 {
    if b == LAVA && mesure(b, m) {
        (m - CM - 1) % 5
    } else {
        0
    }
}
/// Une case pleine d'eau douce ou salee, sans plante : de quoi planter dedans, ou geler.
pub fn pleine((b, m): (B, u8)) -> bool {
    b == WATER && (m == 0 || mesure(b, m) && hauteur(b, m) >= RASE)
}
/// La hauteur du liquide dans sa case (m), s'il n'y en a pas d'autre au-dessus. Un filet n'en a pas.
pub fn hauteur(b: B, m: u8) -> f64 {
    if !liquide(b) || filet(b, m).is_some() {
        0.0
    } else if mesure(b, m) {
        if b == LAVA {
            ((m - CM - 1) / 5 + 1) as f64 / 20.0
        } else {
            (m - CM) as f64 / 100.0
        }
    } else if blocks::fluid_source(b, m) {
        RASE
    } else if b == WATER {
        RASE * (8 - m.min(7)) as f64 / 8.0
    } else {
        RASE * (8 - 2 * m as i32).max(1) as f64 / 8.0
    }
}
/// La hauteur du liquide `b` dans la case, celle du dessus comprise ; None s'il n'y en a pas.
pub fn haut_en(w: &impl BlockSource, x: i32, y: i32, z: i32) -> Option<(B, f64)> {
    let (b, m) = w.cell(x, y, z)?;
    if !liquide(b) {
        return None;
    }
    let dessus = w.cell(x, y + 1, z).is_some_and(|(a, am)| a == b && filet(a, am).is_none());
    Some((b, if dessus { 1.0 } else { hauteur(b, m) }))
}

/// De combien ce qui commence dans la case (x, y, z) descend dans celle d'en dessous, ou un liquide plus lourd le porte sans l'emplir (m).
pub fn creux(w: &impl BlockSource, x: i32, y: i32, z: i32) -> f64 {
    let Some((ici, _)) = w.cell(x, y, z) else { return 0.0 };
    w.cell(x, y - 1, z).filter(|(b, m)| liquide(*b) && entre(*b, ici) && filet(*b, *m).is_none()).map_or(0.0, |(b, m)| 1.0 - hauteur(b, m))
}
/// Le petrole qui passe par cette case, a sa vraie place : son fond et sa surface (m). Il peut n'y etre que parce qu'il descend de celle du
/// dessus.
pub fn brut_en(w: &impl BlockSource, x: i32, y: i32, z: i32) -> Option<(f64, f64)> {
    let brut = |y: i32| w.cell(x, y, z).filter(|(b, m)| *b == BRUT && filet(*b, *m).is_none());
    let mut fond = if brut(y).is_some() { y } else if brut(y + 1).is_some() { y + 1 } else { return None };
    while brut(fond - 1).is_some() && y - fond < 64 {
        fond -= 1;
    }
    let bas = fond as f64 - creux(w, x, fond, z);
    let v: f64 = (0..128).map_while(|k| brut(fond + k)).map(|(b, m)| hauteur(b, m)).sum();
    Some((bas, bas + v))
}
/// Le liquide ou trempe un point, d'apres la vraie hauteur de chacun.
pub fn au_point(w: &impl BlockSource, p: DVec3) -> Option<B> {
    let [x, y, z] = p.to_array().map(|v| v.floor() as i32);
    if brut_en(w, x, y, z).is_some_and(|(bas, haut)| (bas..haut).contains(&p.y)) {
        return Some(BRUT);
    }
    haut_en(w, x, y, z).filter(|(b, h)| *b != BRUT && p.y - (y as f64) < *h).map(|x| x.0)
}

/// La vitesse du courant dans cette case (m/s) : l'eau court vers le plus bas, a ce que donne la pente de sa surface.
pub fn courant(w: &impl BlockSource, x: i32, y: i32, z: i32) -> DVec3 {
    let Some((b, m)) = w.cell(x, y, z) else { return DVec3::ZERO };
    if !liquide(b) {
        return DVec3::ZERO;
    }
    if filet(b, m).is_some() {
        return DVec3::new(0.0, -6.0, 0.0);
    }
    let Some((_, ici)) = haut_en(w, x, y, z) else { return DVec3::ZERO };
    let mut pente = DVec3::ZERO;
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (nx, nz) = (x + dx, z + dz);
        let Some((nb, nm)) = w.cell(nx, y, nz) else { continue };
        let chute = if nb == b && filet(nb, nm).is_none() {
            ici - haut_en(w, nx, y, nz).map_or(ici, |h| h.1)
        } else if nb != b && blocks::solid(nb, nm) || !blocks::holds_fluid(nb) {
            0.0
        } else {
            // Un vide : la surface d'en dessous, ou le saut.
            match haut_en(w, nx, y - 1, nz) {
                Some((c, h)) if c == b => ici + 1.0 - h,
                _ if w.cell(nx, y - 1, nz).is_some_and(|(c, cm)| blocks::solid(c, cm)) => ici,
                _ => ici + 0.3,
            }
        };
        pente += DVec3::new(dx as f64, 0.0, dz as f64) * chute;
    }
    let d = pente.length();
    if d < 0.015 {
        return DVec3::ZERO;
    }
    // Bernoulli, moins ce que le fond et les remous en prennent.
    let v = 0.6 * (2.0 * 9.81 * d).sqrt();
    pente / d * match b {
        LAVA => (v * 0.25).min(1.0),
        BRUT => (v * 0.6).min(2.0),
        _ => v.min(4.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{AIR, STONE};

    #[test]
    fn les_metas_ne_se_marchent_pas_dessus() {
        for cm in 1..=100 {
            let m = eau(cm);
            assert!(mesure(WATER, m) && !naturel(WATER, m) && filet(WATER, m).is_none(), "{cm}");
            assert!((hauteur(WATER, m) - cm as f64 / 100.0).abs() < 1e-9);
            assert!(!blocks::is_kelp(WATER, m) && !blocks::is_amamo(WATER, m) && crate::awa::column(WATER, m).is_none());
            assert!(crate::sango::of(WATER, m).is_none() && crate::umihotaru::of(WATER, m).is_none());
            for l in [1.0, 0.5, 0.05] {
                let m = lave(cm, l);
                assert!(mesure(LAVA, m) && (hauteur(LAVA, m) * 100.0 - cm as f64).abs() < 5.0);
            }
        }
        assert_eq!((croute(LAVA, lave(100, 1.0)), croute(LAVA, lave(100, 0.0)), lave(100, 0.0)), (0, 4, CM + 100));
        assert!((0..FILETS).all(|f| filet(WATER, FILET + f) == Some(f) && hauteur(WATER, FILET + f) == 0.0));
    }

    /// Trente centimetres d'eau, un demi-metre de petrole par-dessus : il est dans la case du dessus, mais commence a la surface de l'eau.
    #[test]
    fn le_petrole_flotte_sur_l_eau() {
        struct Cuve;
        impl BlockSource for Cuve {
            fn cell(&self, x: i32, y: i32, _z: i32) -> Option<(B, u8)> {
                Some(match (x, y) {
                    (_, ..0) => (STONE, 0),
                    (0, 0) => (WATER, eau(30)),
                    (0, 1) => (BRUT, eau(50)),
                    // A cote, il est par terre, sur un metre vingt.
                    (1, 0) => (BRUT, eau(100)),
                    (1, 1) => (BRUT, eau(20)),
                    _ => (AIR, 0),
                })
            }
        }
        let la = |x: f64, y: f64| au_point(&Cuve, DVec3::new(x + 0.5, y, 0.5));
        assert_eq!([0.1, 0.29, 0.31, 0.79, 0.81, 1.1].map(|y| la(0.0, y)), [Some(WATER), Some(WATER), Some(BRUT), Some(BRUT), None, None]);
        assert_eq!([0.01, 1.19, 1.21].map(|y| la(1.0, y)), [Some(BRUT), Some(BRUT), None]);
        assert!((creux(&Cuve, 0, 1, 0) - 0.7).abs() < 1e-9 && creux(&Cuve, 1, 0, 0) == 0.0);
        // Chacun passe sous les plus legers.
        for (lourd, leger) in [(WATER, BRUT), (LAVA, BRUT), (LAVA, WATER)] {
            assert!(entre(lourd, leger) && !entre(leger, lourd) && !entre(lourd, lourd) && entre(leger, AIR));
        }
        assert!((1..=100).all(|cm| (hauteur(BRUT, eau(cm)) * 100.0 - cm as f64).abs() < 1e-9 && mesure(BRUT, eau(cm)) && croute(BRUT, eau(cm)) == 0));
    }

    struct Canal;
    impl BlockSource for Canal {
        fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
            Some(match (x, y, z) {
                (0..=9, 0, 0) => (WATER, eau(60 - 4 * x)),
                (10, 0, 0) | (20, 0, 0) => (AIR, 0),
                (11..=19, 0, 0) => (WATER, 0),
                (_, 1, _) => (AIR, 0),
                _ => (STONE, 0),
            })
        }
    }
    #[test]
    fn le_courant_suit_la_pente() {
        // Huit centimetres de chute d'un cote a l'autre de la case : trois quarts de metre par seconde.
        let v = courant(&Canal, 4, 0, 0);
        assert!((v.x - 0.6 * (2.0f64 * 9.81 * 0.08).sqrt()).abs() < 1e-6 && v.z == 0.0);
        assert_eq!(courant(&Canal, 15, 0, 0), DVec3::ZERO);
        assert!(courant(&Canal, 9, 0, 0).x > 1.0 && courant(&Canal, 19, 0, 0).x > 1.0);
    }
}
