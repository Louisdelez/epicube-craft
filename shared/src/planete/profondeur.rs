//! Ce qu'il y a sous les pieds, jusqu'au centre de la Terre (lots I1, I2 et I4 du plan,
//! `docs/plan-terre/06-interieur-ciel.md`) : les couches de la croute et du manteau, le fer du noyau, la chaleur, la
//! gravite. Les profondeurs et les densites sont celles du modele PREM (Dziewonski et Anderson, 1981), les epaisseurs de
//! la croute celles de CRUST1.0.
//!
//! Le manteau est de la roche solide, pas de la lave : le seul vrai liquide des profondeurs est le fer du noyau externe.
use super::globe;
use crate::blocks::{B, BASALT, LAVA, STONE};
use crate::cube::Cube;
use crate::ishi;

/// Le bas de chaque couche, en metres sous le niveau de la mer.
pub const MANTEAU_SUPERIEUR: i32 = 410_000;
pub const TRANSITION: i32 = 660_000;
pub const MANTEAU_INFERIEUR: i32 = 2_891_000;
pub const NOYAU_EXTERNE: i32 = 5_149_500;

/// Les limites de la croute sous un point : le bas des sediments, des croutes superieure, moyenne et inferieure, en
/// metres au-dessus de la mer.
pub type Croute = [f64; 4];

/// Celles des neuf limites de la recette qu'on garde (`Recette::croute`).
pub fn croute(l: &[f64; 9]) -> Croute {
    [l[5], l[6], l[7], l[8]]
}

/// La croute des oceans : bien plus mince, et faite de basalte puis de gabbro.
pub fn oceanique(c: &Croute) -> bool {
    c[0] - c[3] < 12_000.0
}

/// La roche a l'altitude `y`, sous les roches nommees de la surface.
pub fn roche(y: i32, c: &Croute) -> B {
    let h = y as f64;
    if h >= c[3] {
        return if h >= c[0] {
            // Des bancs de sediments, de cent metres chacun.
            [STONE, ishi::block(ishi::CALCAIRE), ishi::block(ishi::ARDOISE_NOIRE), ishi::block(ishi::GRES_CREME)][y.div_euclid(100).rem_euclid(4) as usize]
        } else if oceanique(c) {
            if h >= c[1] { BASALT } else { ishi::block(ishi::GABBRO) }
        } else if h >= c[1] {
            ishi::block(ishi::GRANITE_GRIS)
        } else if h >= c[2] {
            ishi::block(ishi::GNEISS)
        } else {
            ishi::block(ishi::GABBRO)
        };
    }
    sous_la_croute(y)
}

/// La roche a l'altitude `y`, sous toute croute.
pub fn sous_la_croute(y: i32) -> B {
    if y >= -MANTEAU_SUPERIEUR {
        ishi::block(ishi::PERIDOTITE)
    } else if y >= -TRANSITION {
        ishi::block(ishi::RINGWOODITE)
    } else if y >= -MANTEAU_INFERIEUR {
        ishi::block(ishi::BRIDGMANITE)
    } else if y >= -NOYAU_EXTERNE {
        LAVA
    } else {
        ishi::block(ishi::FER_DU_NOYAU)
    }
}

/// Sous cette altitude, plus aucune croute : la roche ne depend que de la profondeur.
pub const SOUS_TOUT: i32 = -100_000;

/// Un cube sous toute croute (`SOUS_TOUT`), ou qu'il soit dans le monde plat.
pub fn cube([cx, cy, cz]: [i32; 3]) -> Cube {
    let (o, c) = ([cx * 16, cy * 16, cz * 16], globe::CENTRE);
    let (bas, haut) = (sous_la_croute(o[1]), sous_la_croute(o[1] + 15));
    if globe::au_coeur(o[2] as f64) {
        let fer = ishi::block(ishi::FER_DU_NOYAU);
        if (0..3).all(|k| c[k] >> 4 == [cx, cy, cz][k]) {
            return Cube::de(|x, y, z| (if [o[0] + x as i32, o[1] + y as i32, o[2] + z as i32] == c { ishi::block(ishi::CENTRE_DE_LA_TERRE) } else { fer }, 0));
        }
        return Cube::Uniforme { b: fer, m: 0 };
    }
    if bas == haut {
        return Cube::Uniforme { b: bas, m: 0 };
    }
    Cube::de(|_, y, _| (sous_la_croute(o[1] + y as i32), 0))
}

/// La lave de la Terre est du fer en fusion sous cette altitude.
pub fn fer_liquide(y: f64) -> bool {
    y < -(MANTEAU_INFERIEUR as f64) + 1000.0
}

/// Le nom de la couche a l'altitude `y` (`sol` : celle du terrain au-dessus) ; None en plein air.
pub fn nom(y: f64, sol: f64) -> Option<&'static str> {
    let p = -y;
    Some(if y >= sol {
        return None;
    } else if p < 60_000.0 {
        "croûte ou haut du manteau"
    } else if p < MANTEAU_SUPERIEUR as f64 {
        "manteau supérieur"
    } else if p < TRANSITION as f64 {
        "zone de transition"
    } else if p < MANTEAU_INFERIEUR as f64 {
        "manteau inférieur"
    } else if p < NOYAU_EXTERNE as f64 {
        "noyau externe, de fer liquide"
    } else {
        "graine, de fer solide"
    })
}

/// Une valeur lue entre les lignes d'une table rangee.
fn lire(t: &[(f64, f64)], x: f64) -> f64 {
    let k = t.partition_point(|l| l.0 <= x).clamp(1, t.len() - 1);
    let (a, b) = (t[k - 1], t[k]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// La temperature de la roche a cette profondeur sous le sol (en metres), en degres : 27 degres par kilometre dans la
/// croute, puis de plus en plus lentement.
pub fn degres(profondeur: f64) -> f64 {
    const T: [(f64, f64); 9] = [(0.0, 12.0), (35_000.0, 957.0), (100_000.0, 1_330.0), (410_000.0, 1_480.0), (660_000.0, 1_600.0), (2_700_000.0, 2_500.0), (2_891_000.0, 4_000.0), (5_149_500.0, 5_200.0), (6_371_000.0, 5_400.0)];
    lire(&T, profondeur)
}

/// Les points de vie que cette chaleur prend par seconde (decision 13) : rien au-dessus de cinq kilometres, puis de plus en
/// plus.
pub fn brulure(profondeur: f64) -> f64 {
    let t = degres(profondeur);
    if profondeur < 5_000.0 { 0.0 } else { (1.0 + (t - degres(5_000.0)) / 40.0).min(40.0) }
}

/// La force de la gravite a cette altitude, celle de la surface valant 1 : plus faible en montant, un peu plus forte en
/// descendant jusqu'au bord du noyau, puis de moins en moins jusqu'au centre, ou l'on flotte.
pub fn gravite(y: f64) -> f64 {
    if y >= 0.0 {
        return (globe::RAYON / (globe::RAYON + y)).powi(2);
    }
    // PREM : la masse sous chaque rayon (en kilometres), en m/s2.
    const G: [(f64, f64); 15] = [
        (0.0, 0.0),
        (611.0, 2.227),
        (1221.5, 4.402),
        (1800.0, 6.179),
        (2400.0, 7.952),
        (3000.0, 9.566),
        (3480.0, 10.548),
        (3900.0, 10.129),
        (4500.0, 9.891),
        (5100.0, 9.883),
        (5701.0, 9.969),
        (5961.0, 9.931),
        (6271.0, 9.826),
        (6346.6, 9.805),
        (6371.007, 9.782),
    ];
    lire(&G, (globe::RAYON + y).max(0.0) / 1000.0) / 9.782
}

/// A quelle altitude est ce point : au coeur, `y` n'est plus que la hauteur dans une grille droite.
pub fn altitude(p: glam::DVec3) -> f64 {
    if globe::au_coeur(p.z) { globe::monde(p).length() - globe::RAYON } else { p.y }
}

/// La force de la gravite en un point du monde plat : son altitude, et sa latitude (un peu plus forte aux poles).
pub fn gravite_en(p: glam::DVec3) -> f64 {
    let w = globe::monde(p);
    let r = w.length();
    if r < 1.0 {
        return 0.0;
    }
    let s = w.z / r;
    gravite(altitude(p)) * (1.0 + 0.0053 * (s * s - 0.5))
}

/// La force de la gravite pour qui tombe dans ce monde : 1 partout ailleurs que sur la Terre.
pub fn pesanteur(dim: crate::terre::Terre, p: glam::DVec3) -> f64 {
    if crate::terre::globe(dim) { gravite_en(p) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// I2 : chaque couche est a sa profondeur, le manteau est solide, le noyau externe liquide et la graine solide.
    #[test]
    fn les_couches_sont_a_leur_profondeur() {
        // Sous les Alpes et sous le Pacifique (CRUST1.0, arrondi).
        let (alpes, pacifique): (Croute, Croute) = ([-3_000.0, -20_000.0, -35_000.0, -48_000.0], [-5_500.0, -6_200.0, -8_000.0, -12_000.0]);
        let n = |f| ishi::block(f);
        assert_eq!((roche(-10_000, &alpes), roche(-30_000, &alpes), roche(-40_000, &alpes), roche(-48_001, &alpes)), (n(ishi::GRANITE_GRIS), n(ishi::GNEISS), n(ishi::GABBRO), n(ishi::PERIDOTITE)));
        assert_eq!((roche(-6_000, &pacifique), roche(-9_000, &pacifique), roche(-13_000, &pacifique)), (BASALT, n(ishi::GABBRO), n(ishi::PERIDOTITE)));
        for (y, b) in [(-409_999, ishi::PERIDOTITE), (-410_001, ishi::RINGWOODITE), (-659_999, ishi::RINGWOODITE), (-660_001, ishi::BRIDGMANITE), (-2_890_999, ishi::BRIDGMANITE), (-5_149_501, ishi::FER_DU_NOYAU), (-6_371_000, ishi::FER_DU_NOYAU)] {
            assert_eq!(roche(y, &alpes), n(b), "{y}");
        }
        assert_eq!((roche(-2_891_001, &alpes), roche(-5_149_499, &alpes)), (LAVA, LAVA));
        // Le manteau : aucune lave.
        assert!((13_000..2_891_000).step_by(777).all(|p| roche(-p, &pacifique) != LAVA));
    }

    /// I4 : un peu plus fort au bord du noyau, rien au centre, plus faible en orbite.
    #[test]
    fn la_gravite_suit_la_profondeur() {
        assert_eq!(gravite(0.0), 1.0);
        assert!((gravite(-2_891_000.0) - 1.078).abs() < 0.005, "{}", gravite(-2_891_000.0));
        assert!((0.99..1.05).contains(&gravite(-600_000.0)));
        assert!((gravite(400_000.0) - 0.885).abs() < 0.005);
        assert!((gravite(-5_149_500.0) - 0.45).abs() < 0.01);
        assert_eq!(gravite(-globe::RAYON), 0.0);
        assert!((-6_371_000..0).step_by(10_000).all(|y| (gravite(y as f64) - gravite(y as f64 + 100.0)).abs() < 0.001));
    }

    /// La chaleur : rien a quatre kilometres, une gene a six, la mort en quelques secondes a vingt.
    #[test]
    fn la_chaleur_monte_avec_la_profondeur() {
        assert_eq!((brulure(0.0), brulure(4_900.0)), (0.0, 0.0));
        assert!((1.0..2.0).contains(&brulure(6_000.0)) && brulure(20_000.0) > 8.0 && brulure(3_000_000.0) == 40.0);
        assert!((degres(1_000.0) - 39.0).abs() < 1.0 && (degres(5_149_500.0) - 5_200.0).abs() < 1.0);
    }
}
