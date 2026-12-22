//! La vraie Terre (lots S1 a S3 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : la meme grille que la mini-planete, a
//! 6 371 km de rayon. Pour le jeu, c'est un monde plat de six carres poses cote a cote, comme `mini` ; mais `y` y est
//! l'altitude en metres au-dessus du niveau de la mer, pas la distance au centre.
//!
//! Trois reperes :
//! - le **monde plat** du jeu : `x` (la face, puis la colonne), `y` (l'altitude), `z` ;
//! - l'**espace** : le centre de la Terre a l'origine, `z` vers le pole nord, `x` vers le meridien de Greenwich ;
//! - la **latitude et la longitude** du GPS (WGS84), en degres. Une colonne a celles de son pied, au niveau de la mer.
use super::grille::{Passage, PROJECTION};
use glam::{DMat3, DVec3};

/// Le rayon de la boule qui a la surface de la Terre, en metres.
pub const RAYON: f64 = 6_371_007.0;
/// Le cote d'une face, en blocs (576 288 chunks) : un bloc fait en moyenne un metre carre.
pub const COTE: i32 = 9_220_608;
/// D'une face a la suivante, dans le monde plat : la face, puis autant de vide.
pub const PAS: i32 = 2 * COTE;
/// Le demi-grand axe et l'aplatissement de l'ellipsoide WGS84.
pub const GRAND_AXE: f64 = 6_378_137.0;
pub const APLATISSEMENT: f64 = 1.0 / 298.257_223_563;
/// Entre moins et plus cette altitude, un bloc fait exactement un metre de haut. Plus bas, les colonnes s'etirent d'un
/// rien pour arriver ensemble au centre.
pub const METRES: f64 = 100_000.0;
/// Au-dela d'une arete, jusqu'ou le monde plat continue avec les colonnes de la face voisine.
pub const MARGE: i32 = 2048;
/// Un joueur change de face quand il a depasse l'arete de tant de blocs : il ne saute pas sans cesse d'une a l'autre.
pub const JEU: f64 = 32.0;

/// Le cube tourne avant d'etre gonfle : ses axes, dans l'espace. Ses huit coins tombent en pleine mer, loin de toute
/// terre (`planete-prep coins`). Figee : la changer deplacerait toute la planete.
pub const ROTATION: DMat3 = DMat3::from_cols_array(&[
    -0.522147930984916,
    0.6132262132505553,
    0.5927184403665503,
    -0.10007197036775278,
    0.6461275785532434,
    -0.7566404383719111,
    -0.8469634814529413,
    -0.45439274159619536,
    -0.27600742285273117,
]);

/// La face la plus proche d'un `x` du monde plat.
pub fn face_de_x(x: f64) -> usize {
    ((x - COTE as f64 * 0.5) / PAS as f64).round().clamp(0.0, 5.0) as usize
}

/// La face et les parametres (a, b) d'un point du monde plat ; hors de la face, (a, b) sortent de [-1, 1].
pub fn parametres(x: f64, z: f64) -> (usize, f64, f64) {
    let f = face_de_x(x);
    let a = (x - f as f64 * PAS as f64) / COTE as f64 * 2.0 - 1.0;
    (f, a, z / COTE as f64 * 2.0 - 1.0)
}

/// La direction, dans l'espace, du point (a, b) de la face `f`.
pub fn direction_de(f: usize, a: f64, b: f64) -> DVec3 {
    ROTATION * PROJECTION.direction(f, a, b)
}

/// La direction d'une colonne du monde plat.
pub fn direction(x: f64, z: f64) -> DVec3 {
    let (f, a, b) = parametres(x, z);
    direction_de(f, a, b)
}

/// L'inverse : la colonne (x, z) d'une direction, sur la face ou elle tombe.
pub fn colonne(d: DVec3) -> (f64, f64) {
    let (f, a, b) = PROJECTION.case(ROTATION.transpose() * d);
    (f as f64 * PAS as f64 + (a + 1.0) * 0.5 * COTE as f64, (b + 1.0) * 0.5 * COTE as f64)
}

/// La latitude et la longitude GPS, en degres, d'une direction : celles de son pied sur l'ellipsoide.
pub fn latlon(d: DVec3) -> (f64, f64) {
    let e = (1.0 - APLATISSEMENT) * (1.0 - APLATISSEMENT);
    let r = (d.x * d.x + d.y * d.y).sqrt();
    (libm::atan2(d.z, r * e).to_degrees(), if r == 0.0 { 0.0 } else { libm::atan2(d.y, d.x).to_degrees() })
}

/// L'inverse : la direction du point de l'ellipsoide a cette latitude et cette longitude.
pub fn direction_latlon(lat: f64, lon: f64) -> DVec3 {
    let e = (1.0 - APLATISSEMENT) * (1.0 - APLATISSEMENT);
    let (la, lo) = (lat.to_radians(), lon.to_radians());
    let c = libm::cos(la);
    DVec3::new(c * libm::cos(lo), c * libm::sin(lo), e * libm::sin(la)).normalize()
}

/// La latitude et la longitude d'une colonne du monde plat.
pub fn latlon_de(x: f64, z: f64) -> (f64, f64) {
    latlon(direction(x, z))
}

/// Une latitude et une longitude a lire : « 45.97630° N, 7.65860° E ».
pub fn ecrit(lat: f64, lon: f64) -> String {
    format!("{:.5}° {}, {:.5}° {}", lat.abs(), if lat < 0.0 { "S" } else { "N" }, lon.abs(), if lon < 0.0 { "O" } else { "E" })
}

/// La colonne (x, z) d'une latitude et d'une longitude.
pub fn colonne_de(lat: f64, lon: f64) -> (f64, f64) {
    colonne(direction_latlon(lat, lon))
}

/// La distance du centre au niveau de la mer dans cette direction. `geoide` : la hauteur du niveau de la mer au-dessus de
/// l'ellipsoide (de -107 a 86 m) ; 0 quand on ne la connait pas (le client).
pub fn mer(d: DVec3, geoide: f64) -> f64 {
    let p = 1.0 - APLATISSEMENT;
    GRAND_AXE * p / (p * p * (1.0 - d.z * d.z) + d.z * d.z).sqrt() + geoide
}

/// La distance au centre du point d'altitude `y`, la ou le niveau de la mer est a `mer` du centre.
pub fn rayon(y: f64, mer: f64) -> f64 {
    if y >= -METRES {
        mer + y
    } else {
        ((mer - METRES) * (RAYON + y) / (RAYON - METRES)).max(0.0)
    }
}

/// L'inverse : l'altitude d'un point a la distance `r` du centre.
pub fn altitude(r: f64, mer: f64) -> f64 {
    if r >= mer - METRES {
        r - mer
    } else {
        r * (RAYON - METRES) / (mer - METRES) - RAYON
    }
}

/// Un point du monde plat a sa vraie place dans l'espace (sans le geoide : a cent metres pres sur la planete, mais
/// d'un point a son voisin, juste).
pub fn monde(p: DVec3) -> DVec3 {
    let d = direction(p.x, p.z);
    d * rayon(p.y, mer(d, 0.0))
}

/// L'inverse : un point de l'espace dans le monde plat, sur la face ou il tombe.
pub fn a_plat(w: DVec3) -> DVec3 {
    let r = w.length();
    let d = w / r;
    let (x, z) = colonne(d);
    DVec3::new(x, altitude(r, mer(d, 0.0)), z)
}

/// Le repere du monde plat en ce point, dans l'espace : ce que deviennent un pas en X, en Y et en Z.
pub fn repere(p: DVec3) -> DMat3 {
    // Un pas de 32 m : assez grand pour que les arrondis (un nanometre) ne comptent pas, assez petit devant la planete.
    let h = 32.0;
    let d = |e: DVec3| (monde(p + e * h) - monde(p - e * h)) / (2.0 * h);
    DMat3::from_cols(d(DVec3::X), direction(p.x, p.z), d(DVec3::Z))
}

/// Le lacet (0 vers +Z, un quart de tour vers +X) qui regarde le nord depuis cette colonne.
pub fn nord(x: f64, z: f64) -> f64 {
    let p = DVec3::new(x, 0.0, z);
    let d = direction(x, z);
    let n = DVec3::Z - d * d.z;
    if n.length_squared() < 1e-18 {
        return 0.0;
    }
    let v = repere(p).inverse() * n;
    libm::atan2(v.x, v.z)
}

/// Cette case du monde plat est-elle sur une face ?
pub fn sur_face(x: i32, z: i32) -> bool {
    let i = x.rem_euclid(PAS);
    (0..COTE).contains(&z) && i < COTE && (0..6 * PAS).contains(&x)
}

/// Un chunk du monde plat est-il pres d'une arete, d'un cote ou de l'autre (a `n` chunks au plus) ?
pub fn pres_du_bord(cx: i32, cz: i32, n: i32) -> bool {
    let (f, c) = (face_de_x(cx as f64 * 16.0 + 8.0) as i32, COTE / 16);
    let i = cx - f * (PAS / 16);
    i < n || cz < n || i >= c - n || cz >= c - n
}

/// La colonne qu'on lit vraiment a cette place du monde plat : elle-meme sur une face ; au-dela d'une arete, la colonne
/// de la face voisine qui est a cet endroit de la Terre ; None loin de toute face.
pub fn bloc(x: i32, z: i32) -> Option<(i32, i32)> {
    if sur_face(x, z) {
        return Some((x, z));
    }
    let f = face_de_x(x as f64) as i32;
    let i = x - f * PAS;
    if i < -MARGE || i >= COTE + MARGE || z < -MARGE || z >= COTE + MARGE {
        return None;
    }
    let (qx, qz) = colonne(direction(x as f64 + 0.5, z as f64 + 0.5));
    let g = face_de_x(qx) as i32;
    Some((g * PAS + (qx.floor() as i32 - g * PAS).clamp(0, COTE - 1), (qz.floor() as i32).clamp(0, COTE - 1)))
}

/// Les cases du monde plat, au-dela des aretes, ou la colonne (x, z) d'une face se lit aussi (`bloc`) : aucune loin des
/// bords.
pub fn reflets(x: i32, z: i32) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    let (i, b) = (x.rem_euclid(PAS), MARGE);
    if !sur_face(x, z) || (i >= b && z >= b && i < COTE - b && z < COTE - b) {
        return v;
    }
    let d = ROTATION.transpose() * direction(x as f64 + 0.5, z as f64 + 0.5);
    let ici = x.div_euclid(PAS) as usize;
    for g in (0..6).filter(|g| *g != ici) {
        // Cette colonne, vue de la face `g` prolongee au-dela de ses aretes.
        let Some((a, b)) = PROJECTION.case_sur(g, d) else { continue };
        let (px, pz) = (g as f64 * PAS as f64 + (a + 1.0) * 0.5 * COTE as f64, (b + 1.0) * 0.5 * COTE as f64);
        let (px, pz) = (px.floor() as i32, pz.floor() as i32);
        // Les deux grilles ne tombent pas case sur case : une colonne se lit en une case, plusieurs ou aucune.
        for dz in -1..=1 {
            for dx in -1..=1 {
                let q = (px + dx, pz + dz);
                if face_de_x(q.0 as f64) == g && !sur_face(q.0, q.1) && bloc(q.0, q.1) == Some((x, z)) {
                    v.push(q);
                }
            }
        }
    }
    v
}

/// Le passage d'une face a l'autre d'un corps sorti de la sienne de plus de `jeu` blocs : sa place sur la voisine, et de
/// quoi tourner ses vecteurs.
pub fn traverser(p: DVec3, jeu: f64) -> Option<Passage> {
    let f = face_de_x(p.x) as f64;
    let i = p.x - f * PAS as f64;
    let c = COTE as f64 + jeu;
    if (-jeu..=c).contains(&i) && (-jeu..=c).contains(&p.z) {
        return None;
    }
    let (x, z) = colonne(direction(p.x, p.z));
    let q = DVec3::new(x, p.y, z);
    Some(Passage { pos: q, m: repere(q).inverse() * repere(p) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metres(a: (f64, f64), b: (f64, f64)) -> f64 {
        (direction_latlon(a.0, a.1) - direction_latlon(b.0, b.1)).length() * RAYON
    }

    /// S1 : la rotation est figee. Ses huit coins sont a plus de cent kilometres de toute terre (mesure sur les tuiles
    /// d'eau de la recette, `planete-prep coins verifie` : de 148 km, au large de l'Antarctique et de la mer de Barents, a
    /// plus de 400) ; s'ils bougent, toute la planete a bouge.
    #[test]
    fn les_coins_du_cube_ne_bougent_plus() {
        let r = ROTATION.transpose() * ROTATION;
        assert!((r - DMat3::IDENTITY).to_cols_array().iter().all(|v| v.abs() < 1e-12) && (ROTATION.determinant() - 1.0).abs() < 1e-12);
        let coins = [
            (-14.809, 151.282),
            (-69.910, -135.230),
            (38.482, -158.994),
            (-3.735, -97.471),
            (3.735, 82.529),
            (-38.482, 21.006),
            (69.910, 44.770),
            (14.809, -28.718),
        ];
        for c in coins {
            let trouve = (0..6).flat_map(|f| [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(a, b)| latlon(direction_de(f, a, b)))).filter(|p| metres(*p, c) < 100.0).count();
            assert_eq!(trouve, 3, "{c:?}");
        }
    }

    /// S2 : la mer est plate en blocs, et un bloc fait un metre de haut a un millimetre pres, en cent endroits, de
    /// -100 km a +100 km ; toutes les colonnes arrivent au centre ensemble.
    #[test]
    fn un_bloc_fait_un_metre_de_haut() {
        let mut rng = crate::util::Rng::new(7);
        for _ in 0..100 {
            let (lat, lon, geoide) = (rng.d() * 180.0 - 90.0, rng.d() * 360.0 - 180.0, rng.d() * 190.0 - 106.0);
            let mer = mer(direction_latlon(lat, lon), geoide);
            assert!((6_356_600.0..6_378_300.0).contains(&mer), "{lat} {lon} : {mer}");
            assert_eq!(rayon(0.0, mer), mer);
            for y in [-100_000.0, -11_000.0, -431.0, -1.0, 0.0, 8_848.0, 99_999.0] {
                assert!((rayon(y + 1.0, mer) - rayon(y, mer) - 1.0).abs() < 0.001, "{lat} {lon} {y}");
            }
            for y in [-6_000_000.0, -2_900_000.0, -100_001.0] {
                let h = rayon(y + 1.0, mer) - rayon(y, mer);
                assert!((h - 1.0).abs() < 0.0025, "{lat} {lon} {y} : {h}");
            }
            assert!(rayon(-RAYON, mer).abs() < 1e-6);
            for y in [-6_000_000.0, -100_000.0, 0.0, 400_000.0] {
                assert!((altitude(rayon(y, mer), mer) - y).abs() < 1e-6);
            }
        }
    }

    /// S3 : latitude, longitude -> colonne -> latitude, longitude, a dix centimetres pres (et bien mieux) ; Geneve, le
    /// Cervin et Tokyo sont ou ils doivent etre l'un par rapport a l'autre.
    #[test]
    fn aller_retour_gps() {
        let mut rng = crate::util::Rng::new(3);
        for _ in 0..200_000 {
            let p = (libm::asin(rng.d() * 2.0 - 1.0).to_degrees(), rng.d() * 360.0 - 180.0);
            let (x, z) = colonne_de(p.0, p.1);
            assert!(sur_face(x.floor() as i32, z.floor() as i32) || x.fract() == 0.0 || z.fract() == 0.0, "{p:?} -> {x} {z}");
            assert!(metres(latlon_de(x, z), p) < 0.001, "{p:?}");
        }
        // Les distances sur l'ellipsoide (formules de Vincenty, calculees a part), a trois pour mille pres : l'arc est mesure
        // sur une boule.
        let l = |a: f64, b: f64| { let (x, z) = colonne_de(a, b); monde(DVec3::new(x, 0.0, z)) };
        let (geneve, cervin, tokyo) = (l(46.2044, 6.1432), l(45.9763, 7.6586), l(35.6812, 139.7671));
        let arc = |a: DVec3, b: DVec3| a.angle_between(b) * RAYON / 1000.0;
        assert!((arc(geneve, cervin) / 119.91 - 1.0).abs() < 0.003, "{}", arc(geneve, cervin));
        assert!((arc(geneve, tokyo) / 9819.6 - 1.0).abs() < 0.003, "{}", arc(geneve, tokyo));
    }

    /// Le nord d'une colonne : un pas dans ce sens fait monter la latitude sans changer la longitude.
    #[test]
    fn le_nord_monte_en_latitude() {
        for (lat, lon) in [(46.2, 6.1), (-33.0, 151.0), (35.7, 139.8), (70.0, -40.0), (-75.0, 100.0), (0.1, -60.0)] {
            let (x, z) = colonne_de(lat, lon);
            let n = nord(x, z);
            let (la, lo) = latlon_de(x + n.sin() * 1000.0, z + n.cos() * 1000.0);
            assert!((0.005..0.014).contains(&(la - lat)) && (lo - lon).abs() < 0.0005, "{lat} {lon} -> {la} {lo}");
        }
    }

    /// Au-dela d'une arete, on lit la colonne voisine, a moins d'un bloc et demi de la ; et cette colonne sait ou elle
    /// se reflete.
    #[test]
    fn au_dela_d_une_arete_on_lit_la_face_voisine() {
        let mut vus = 0;
        for f in 0..6 {
            for (i, j) in [(COTE, 1_200_000), (-1, 7_000_123), (5_000_005, -1), (4_321_000, COTE), (COTE + 130, 2_300_000), (3_000_000, -300)] {
                let (x, z) = (f * PAS + i, j);
                let (qx, qz) = bloc(x, z).unwrap();
                assert!(sur_face(qx, qz) && face_de_x(qx as f64) != f as usize);
                let c = |x: i32, z: i32| monde(DVec3::new(x as f64 + 0.5, 0.0, z as f64 + 0.5));
                assert!((c(x, z) - c(qx, qz)).length() < 1.5, "{x} {z} -> {qx} {qz}");
                assert!(reflets(qx, qz).contains(&(x, z)), "{x} {z} -> {qx} {qz} -> {:?}", reflets(qx, qz));
                vus += 1;
            }
        }
        assert_eq!(vus, 36);
        assert!(reflets(COTE / 2, COTE / 2).is_empty());
        assert_eq!(bloc(PAS - COTE / 2, 4), None);
    }

    /// Passer une arete ne bouge pas le corps dans l'espace et ne tourne pas son regard.
    #[test]
    fn passer_une_arete_garde_le_regard() {
        for f in 0..6 {
            let p = DVec3::new((f * PAS + COTE) as f64 + 30.0, 12.0, 3_000_000.5);
            assert!(traverser(p, 40.0).is_none());
            let t = traverser(p, 24.0).unwrap();
            assert!((monde(t.pos) - monde(p)).length() < 1e-3);
            let d0 = repere(p) * DVec3::new(0.6, 0.0, 0.8);
            let y = t.lacet(0.6f64.atan2(0.8));
            let d1 = repere(t.pos) * DVec3::new(y.sin(), 0.0, y.cos());
            assert!(d0.normalize().angle_between(d1.normalize()) < 1e-5);
        }
    }
}
