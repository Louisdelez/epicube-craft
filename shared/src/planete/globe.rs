//! La vraie Terre (lots S1 a S3 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : la meme grille que la mini-planete, a
//! 6 371 km de rayon. Pour le jeu, c'est un monde plat de six carres poses cote a cote, comme `mini` ; mais `y` y est
//! l'altitude en metres au-dessus du niveau de la mer, pas la distance au centre.
//!
//! Trois reperes :
//! - le **monde plat** du jeu : `x` (la face, puis la colonne), `y` (l'altitude), `z` ;
//! - l'**espace** : le centre de la Terre a l'origine, `z` vers le pole nord, `x` vers le meridien de Greenwich ;
//! - la **latitude et la longitude** du GPS (WGS84), en degres. Une colonne a celles de son pied, au niveau de la mer.
pub use super::grille::Passage;
use super::grille::PROJECTION;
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

// ---- Les couches de colonnes (lot I3, `docs/plan-terre/06-interieur-ciel.md`). Les colonnes convergent vers le centre :
// chaque fois que le rayon est divise par deux, quatre colonnes deviennent une, et les blocs gardent entre un demi-metre et
// un metre de large. Chaque couche a sa place dans le monde plat, plus loin en `z` ; `y` reste l'altitude. Au bord d'une
// couche, le monde plat continue un peu avec les cases de la suivante, comme au-dela d'une arete.

/// Les couches de colonnes : la derniere s'arrete a une douzaine de kilometres du centre.
pub const COUCHES: usize = 9;
/// Plus bas, le coeur : une grille droite de cubes d'un metre, autour du bloc du centre. Il n'y a presque plus de gravite.
pub const COEUR: usize = COUCHES;
/// D'une couche a la suivante, en `z`.
pub const PAS_COUCHE: i32 = PAS;
/// Le demi-cote du coeur, en blocs, et la case du centre de la Terre.
pub const DEMI_COEUR: i32 = 16_384;
pub const CENTRE: [i32; 3] = [DEMI_COEUR, -6_371_007, COEUR as i32 * PAS_COUCHE + DEMI_COEUR];
/// Le haut de chaque couche (exclu), en altitude : la ou le rayon est divise par deux, au cube pres. Celui du coeur est le
/// dernier.
pub const PLAFONDS: [i32; COUCHES + 1] = {
    let mut t = [i32::MAX; COUCHES + 1];
    let mut k = 1;
    while k <= COUCHES {
        t[k] = -(6_371_007 - (6_371_007 >> k)) / 16 * 16;
        k += 1;
    }
    t
};

/// Le cote d'une face dans cette couche, en blocs.
pub const fn cote(couche: usize) -> i32 {
    COTE >> couche
}

/// La couche d'un `z` du monde plat (`COEUR` : le coeur).
pub fn couche_de_z(z: f64) -> usize {
    ((z + PAS_COUCHE as f64 * 0.25) / PAS_COUCHE as f64).floor().clamp(0.0, COEUR as f64) as usize
}

/// La couche ou sont vraiment les blocs de cette altitude.
pub fn couche_de_y(y: f64) -> usize {
    PLAFONDS.iter().rposition(|p| y < *p as f64).unwrap_or(0)
}

/// Ce `z` est-il dans le coeur ?
pub fn au_coeur(z: f64) -> bool {
    couche_de_z(z) == COEUR
}

/// La piece du monde plat ou se trouve ce point : sa face et sa couche.
pub fn piece(p: DVec3) -> (usize, usize) {
    (face_de_x(p.x), couche_de_z(p.z))
}

fn centre() -> DVec3 {
    DVec3::new(CENTRE[0] as f64, CENTRE[1] as f64, CENTRE[2] as f64) + 0.5
}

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
    let (f, k) = (face_de_x(x), couche_de_z(z).min(COUCHES - 1));
    let c = cote(k) as f64;
    (f, (x - f as f64 * PAS as f64) / c * 2.0 - 1.0, (z - k as f64 * PAS_COUCHE as f64) / c * 2.0 - 1.0)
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
    colonne_en(d, 0)
}

/// La colonne d'une direction dans cette couche.
pub fn colonne_en(d: DVec3, couche: usize) -> (f64, f64) {
    let (f, a, b) = PROJECTION.case(ROTATION.transpose() * d);
    plat(f, couche, a, b)
}

/// La place, dans le monde plat, des parametres (a, b) de cette face et de cette couche.
fn plat(f: usize, couche: usize, a: f64, b: f64) -> (f64, f64) {
    let c = cote(couche) as f64;
    (f as f64 * PAS as f64 + (a + 1.0) * 0.5 * c, couche as f64 * PAS_COUCHE as f64 + (b + 1.0) * 0.5 * c)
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
    if au_coeur(p.z) {
        return ROTATION * (p - centre());
    }
    let d = direction(p.x, p.z);
    d * rayon(p.y, mer(d, 0.0))
}

/// L'inverse : un point de l'espace dans le monde plat, sur la face ou il tombe.
pub fn a_plat(w: DVec3) -> DVec3 {
    a_plat_en(w, couche_de(w))
}

/// La couche ou est vraiment un point de l'espace.
fn couche_de(w: DVec3) -> usize {
    let r = w.length();
    if r < 1.0 { COEUR } else { couche_de_y(altitude(r, mer(w / r, 0.0))) }
}

/// Un point de l'espace dans cette couche du monde plat, meme s'il n'y est pas.
fn a_plat_en(w: DVec3, couche: usize) -> DVec3 {
    if couche == COEUR {
        return ROTATION.transpose() * w + centre();
    }
    let r = w.length();
    let d = w / r;
    let (x, z) = colonne_en(d, couche);
    DVec3::new(x, altitude(r, mer(d, 0.0)), z)
}

/// Le repere du monde plat en ce point, dans l'espace : ce que deviennent un pas en X, en Y et en Z.
pub fn repere(p: DVec3) -> DMat3 {
    if au_coeur(p.z) {
        return ROTATION;
    }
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

/// L'est et le sud, dans l'espace, vus du point de la surface dans cette direction ; au pole, l'est de Greenwich.
pub fn est_sud(d: DVec3) -> [DVec3; 2] {
    let est = DVec3::Z.cross(d).try_normalize().unwrap_or(DVec3::Y);
    [est, est.cross(d)]
}

/// Le vecteur, dans la grille de `p`, qui mene a `q` par le plus court chemin, meme s'il est sur une autre face.
pub fn vers(p: DVec3, q: DVec3) -> DVec3 {
    repere(p).inverse() * (monde(q) - monde(p))
}

/// De combien de quarts de tour (vers la droite, vu d'en haut) tourne un bloc de la case `p` quand on le lit en `q`, la
/// meme place vue d'une autre face : la grille de l'une n'est pas celle de l'autre.
pub fn quarts(p: [i32; 3], q: [i32; 3]) -> u8 {
    if au_coeur(p[2] as f64) || au_coeur(q[2] as f64) || face_de_x(p[0] as f64) == face_de_x(q[0] as f64) {
        return 0;
    }
    let milieu = |c: [i32; 3]| DVec3::new(c[0] as f64, c[1] as f64, c[2] as f64) + 0.5;
    let v = repere(milieu(q)).inverse() * repere(milieu(p)).x_axis;
    match (v.x.abs() >= v.z.abs(), v.x > 0.0, v.z > 0.0) {
        (true, true, _) => 0,
        (true, false, _) => 2,
        (false, _, true) => 1,
        (false, _, false) => 3,
    }
}

/// Cette case du monde plat est-elle sur une face, dans une couche ?
pub fn sur_face(x: i32, z: i32) -> bool {
    let (i, k) = (x.rem_euclid(PAS), couche_de_z(z as f64));
    if k == COEUR {
        return (0..2 * DEMI_COEUR).contains(&x) && (0..2 * DEMI_COEUR).contains(&(z - k as i32 * PAS_COUCHE));
    }
    (0..cote(k)).contains(&(z - k as i32 * PAS_COUCHE)) && i < cote(k) && (0..6 * PAS).contains(&x)
}

/// Un cube du monde plat a-t-il des cases qui se lisent ailleurs, ou qu'on lit d'ailleurs : pres d'une arete ou du bord
/// d'une couche ?
pub fn pres_du_bord([cx, cy, cz]: [i32; 3]) -> bool {
    let n = MARGE / 16;
    let k = couche_de_z(cz as f64 * 16.0 + 8.0);
    if k == COEUR || cy <= PLAFONDS[k + 1] / 16 + n || k > 0 && cy >= PLAFONDS[k] / 16 - n {
        return true;
    }
    let (f, c) = (face_de_x(cx as f64 * 16.0 + 8.0) as i32, cote(k) / 16);
    let (i, j) = (cx - f * (PAS / 16), cz - k as i32 * (PAS_COUCHE / 16));
    i < n || j < n || i >= c - n || j >= c - n
}

/// Toutes les cases de ce cube sont-elles a elles : sur une face, et dans la couche de leur altitude ?
pub fn cube_vrai([cx, cy, cz]: [i32; 3]) -> bool {
    let k = couche_de_z(cz as f64 * 16.0 + 8.0);
    if k == COEUR {
        // Les coins du cube, tous sous la derniere couche.
        return (0..8).all(|c| {
            let q = DVec3::new((cx * 16 + (c & 1) * 16) as f64, (cy * 16 + (c >> 1 & 1) * 16) as f64, (cz * 16 + (c >> 2) * 16) as f64);
            couche_de(monde(q)) == COEUR
        });
    }
    sur_face(cx * 16, cz * 16) && sur_face(cx * 16 + 15, cz * 16 + 15) && couche_de_y(cy as f64 * 16.0) == k
}

/// La case qu'on lit vraiment a cette place du monde plat : elle-meme si elle est sur une face et dans sa couche ; au-dela
/// d'une arete ou du bord d'une couche, celle qui est a cet endroit de la Terre ; None loin de tout.
pub fn bloc([x, y, z]: [i32; 3]) -> Option<[i32; 3]> {
    let k = couche_de_z(z as f64);
    let milieu = DVec3::new(x as f64, y as f64, z as f64) + 0.5;
    if k == COEUR {
        if !sur_face(x, z) || (y - CENTRE[1]).abs() > DEMI_COEUR {
            return None;
        }
        let w = monde(milieu);
        if couche_de(w) == COEUR {
            return Some([x, y, z]);
        }
        return Some(case(a_plat_en(w, COUCHES - 1), COUCHES - 1));
    }
    let (vraie, c) = (couche_de_y(y as f64), cote(k));
    if vraie == k && sur_face(x, z) {
        return Some([x, y, z]);
    }
    // Le monde plat ne continue pas loin.
    let (i, j) = (x - face_de_x(x as f64) as i32 * PAS, z - k as i32 * PAS_COUCHE);
    let loin = |v: i32| v < -MARGE || v >= c + MARGE;
    if loin(i) || loin(j) || vraie > k && y < PLAFONDS[k + 1] - MARGE || vraie < k && y >= PLAFONDS[k].saturating_add(MARGE) {
        return None;
    }
    if vraie == COEUR {
        return Some(case(a_plat_en(monde(milieu), COEUR), COEUR));
    }
    let (qx, qz) = colonne_en(direction(milieu.x, milieu.z), vraie);
    let q = case(DVec3::new(qx, 0.0, qz), vraie);
    Some([q[0], y, q[2]])
}

/// Les cases vraies d'un cube, dans l'ordre y, z, x (`bloc` de chacune).
pub fn vraies([cx, cy, cz]: [i32; 3]) -> Vec<Option<[i32; 3]>> {
    let (o, k) = ([cx * 16, cy * 16, cz * 16], couche_de_z(cz as f64 * 16.0));
    let lire = |i: i32| bloc([o[0] + i % 16, o[1] + i / 256, o[2] + i / 16 % 16]);
    if k == COEUR || couche_de_y(o[1] as f64) == COEUR {
        return (0..4096).map(lire).collect();
    }
    // Un cube est tout entier dans une couche : ses seize etages se lisent aux memes colonnes.
    let bas: Vec<_> = (0..256).map(lire).collect();
    (0..4096).map(|i| bas[i % 256].map(|q| [q[0], q[1] + i as i32 / 256, q[2]])).collect()
}

/// La place, dans cette piece du monde plat, d'un point lu dans une autre ; None s'il n'est pas dans cette piece.
pub fn dans_piece(p: DVec3, (f, k): (usize, usize)) -> Option<DVec3> {
    let q = if k == COEUR || au_coeur(p.z) {
        a_plat_en(monde(p), k)
    } else {
        let (x, z) = colonne_en(direction(p.x, p.z), k);
        DVec3::new(x, p.y, z)
    };
    (piece(q) == (f, k)).then_some(q)
}

/// La case d'un point de cette couche ; jamais hors de sa face.
fn case(p: DVec3, couche: usize) -> [i32; 3] {
    let q = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    if couche == COEUR {
        return q;
    }
    let (f, o, c) = (face_de_x(p.x) as i32 * PAS, couche as i32 * PAS_COUCHE, cote(couche) - 1);
    [f + (q[0] - f).clamp(0, c), q[1], o + (q[2] - o).clamp(0, c)]
}

/// Toutes les cases vraies que montre une case du monde plat : `bloc`, mais quatre quand on voit, d'une couche, celles de la
/// couche du dessus, deux fois plus serrees. C'est la que s'ecrit un bloc pose ou casse.
pub fn cases([x, y, z]: [i32; 3]) -> Vec<[i32; 3]> {
    let Some(q) = bloc([x, y, z]) else { return Vec::new() };
    let k = couche_de_z(z as f64);
    if k == COEUR || k == 0 || couche_de_y(y as f64) + 1 != k || !sur_face(x, z) {
        return vec![q];
    }
    let f = face_de_x(x as f64) as i32 * PAS;
    let (i, j, o) = ((x - f) * 2, (z - k as i32 * PAS_COUCHE) * 2, (k as i32 - 1) * PAS_COUCHE);
    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| [f + i + a, y, o + j + b]).to_vec()
}

/// Les cases du monde plat, au-dela des aretes et des bords de couche, ou cette case vraie se lit aussi (`bloc`) : aucune
/// loin des bords.
pub fn reflets(p: [i32; 3]) -> Vec<[i32; 3]> {
    let mut v = Vec::new();
    let [x, y, z] = p;
    if !pres_du_bord([x >> 4, y >> 4, z >> 4]) || bloc(p) != Some(p) {
        return v;
    }
    let (ici, k) = piece(DVec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5));
    let w = monde(DVec3::new(x as f64, y as f64, z as f64) + 0.5);
    if w == DVec3::ZERO {
        return v;
    }
    let d = ROTATION.transpose() * w.normalize();
    let mut voir = |q: [i32; 3]| {
        if q != p && !v.contains(&q) && bloc(q) == Some(p) {
            v.push(q);
        }
    };
    for l in k.saturating_sub(1)..=(k + 1).min(COEUR) {
        // Les deux grilles ne tombent pas toujours case sur case : une colonne se lit en une case, plusieurs ou aucune.
        if l == COEUR || k == COEUR && l == k - 1 {
            if l == k || l == COEUR && y >= PLAFONDS[COEUR] + 2 * MARGE {
                continue;
            }
            let faces: &[usize] = if l == COEUR { &[0] } else { &[0, 1, 2, 3, 4, 5] };
            for &g in faces {
                let q = if l == COEUR {
                    a_plat_en(w, COEUR)
                } else {
                    let Some((a, b)) = PROJECTION.case_sur(g, d) else { continue };
                    let (qx, qz) = plat(g, l, a, b);
                    let r = w.length();
                    DVec3::new(qx, altitude(r, mer(w / r, 0.0)), qz)
                };
                let q = [q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32];
                for i in 0..27 {
                    voir([q[0] + i % 3 - 1, q[1] + i / 3 % 3 - 1, q[2] + i / 9 - 1]);
                }
            }
            continue;
        }
        if k == COEUR || l > k && y >= PLAFONDS[l].saturating_add(MARGE) || l < k && y < PLAFONDS[k] - MARGE {
            continue;
        }
        for g in (0..6).filter(|g| l != k || *g != ici) {
            // Cette colonne, vue de la face `g` prolongee au-dela de ses aretes.
            let Some((a, b)) = PROJECTION.case_sur(g, d) else { continue };
            let (qx, qz) = plat(g, l, a, b);
            for i in 0..9 {
                let q = [qx.floor() as i32 + i % 3 - 1, y, qz.floor() as i32 + i / 3 - 1];
                if face_de_x(q[0] as f64) == g {
                    voir(q);
                }
            }
        }
    }
    v
}

/// Le passage d'une piece a l'autre d'un corps sorti de la sienne (sa face, sa couche) de plus de `jeu` blocs : sa place
/// dans la nouvelle, et de quoi tourner ses vecteurs.
pub fn traverser(p: DVec3, jeu: f64) -> Option<Passage> {
    let (f, k) = piece(p);
    let q = if k == COEUR {
        let w = monde(p);
        let r = w.length();
        if r < 1000.0 || altitude(r, mer(w / r, 0.0)) < PLAFONDS[COEUR] as f64 + jeu {
            return None;
        }
        a_plat_en(w, COUCHES - 1)
    } else {
        let (i, j) = (p.x - f as f64 * PAS as f64, p.z - k as f64 * PAS_COUCHE as f64);
        let c = cote(k) as f64 + jeu;
        let l = if p.y < PLAFONDS[k + 1] as f64 - jeu {
            k + 1
        } else if k > 0 && p.y >= PLAFONDS[k] as f64 + jeu {
            k - 1
        } else {
            k
        };
        if l == k && (-jeu..=c).contains(&i) && (-jeu..=c).contains(&j) {
            return None;
        }
        if l == COEUR {
            a_plat_en(monde(p), COEUR)
        } else {
            let (x, z) = colonne_en(direction(p.x, p.z), l);
            if l > k {
                // Deux fois moins de colonnes : le puits s'est elargi, mais on tombait peut-etre le long d'un de ses murs.
                let large = |v: f64| v.floor() + v.rem_euclid(1.0).clamp(0.32, 0.68);
                DVec3::new(large(x), p.y, large(z))
            } else {
                DVec3::new(x, p.y, z)
            }
        }
    };
    Some(Passage { pos: q, m: repere(q).inverse() * repere(p) })
}

/// Un corps lu dans la grille d'une autre piece, meme au-dela de ses aretes et du bord de sa couche, jusqu'a `MARGE` : de
/// quoi mettre dans la meme grille deux corps que separe une couture. None s'il en est loin.
pub fn vers_piece(p: DVec3, (f, k): (usize, usize)) -> Option<Passage> {
    if piece(p) == (f, k) {
        return Some(Passage { pos: p, m: DMat3::IDENTITY });
    }
    let q = if k == COEUR {
        let q = a_plat_en(monde(p), COEUR);
        let d = q - centre();
        if d.abs().max_element() > (DEMI_COEUR + MARGE) as f64 {
            return None;
        }
        q
    } else {
        let (d, y) = if au_coeur(p.z) {
            let w = monde(p);
            let r = w.length();
            if r < 1000.0 {
                return None;
            }
            (w / r, altitude(r, mer(w / r, 0.0)))
        } else {
            (direction(p.x, p.z), p.y)
        };
        let m = MARGE as f64;
        if y < PLAFONDS[k + 1] as f64 - m || k > 0 && y > PLAFONDS[k] as f64 + m {
            return None;
        }
        let (a, b) = PROJECTION.case_sur(f, ROTATION.transpose() * d)?;
        let (x, z) = plat(f, k, a, b);
        let (i, j, c) = (x - f as f64 * PAS as f64, z - k as f64 * PAS_COUCHE as f64, cote(k) as f64 + m);
        if i < -m || j < -m || i > c || j > c {
            return None;
        }
        DVec3::new(x, y, z)
    };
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
                let [qx, _, qz] = bloc([x, 5, z]).unwrap();
                assert!(sur_face(qx, qz) && face_de_x(qx as f64) != f as usize);
                let c = |x: i32, z: i32| monde(DVec3::new(x as f64 + 0.5, 0.0, z as f64 + 0.5));
                assert!((c(x, z) - c(qx, qz)).length() < 1.5, "{x} {z} -> {qx} {qz}");
                assert!(reflets([qx, 5, qz]).contains(&[x, 5, z]), "{x} {z} -> {qx} {qz} -> {:?}", reflets([qx, 5, qz]));
                vus += 1;
            }
        }
        assert_eq!(vus, 36);
        assert!(reflets([COTE / 2, 5, COTE / 2]).is_empty());
        assert_eq!(bloc([PAS - COTE / 2, 5, 4]), None);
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

    /// I3 : les couches s'arretent ou le rayon est divise par deux, et les blocs gardent entre la moitie et
    /// toute leur largeur de la surface, jusqu'au coeur.
    #[test]
    fn les_blocs_ne_retrecissent_pas() {
        assert_eq!((PLAFONDS[1], PLAFONDS[COEUR], cote(8)), (-3_185_504, -6_358_560, 36_018));
        assert_eq!((couche_de_y(0.0), couche_de_y(PLAFONDS[1] as f64), couche_de_y(PLAFONDS[1] as f64 - 1.0), couche_de_y(-6_371_007.0)), (0, 0, 1, COEUR));
        let mut rng = crate::util::Rng::new(11);
        for _ in 0..2000 {
            let d = direction_latlon(libm::asin(rng.d() * 2.0 - 1.0).to_degrees(), rng.d() * 360.0);
            let y = -rng.d() * -(PLAFONDS[COEUR] as f64) - 1.0;
            let (x, z) = colonne_en(d, couche_de_y(y));
            let r = repere(DVec3::new(x, y, z));
            // La meme colonne a la surface.
            let (a, b) = colonne(d);
            let h = repere(DVec3::new(a, 0.0, b));
            for (c, h) in [(r.x_axis, h.x_axis), (r.z_axis, h.z_axis)] {
                assert!((0.498..1.001).contains(&(c.length() / h.length())), "{y} : {} pour {}", c.length(), h.length());
            }
        }
    }

    /// I3 : un puits droit de la surface au centre passe par toutes les couches, sans trou ni bloc en double.
    #[test]
    fn un_puits_droit_mene_au_centre() {
        for (lat, lon) in [(46.2, 6.14), (-3.0, -60.0), (89.0, 10.0), (35.0, 139.0), (-14.8, 151.0)] {
            let (x, z) = colonne_de(lat, lon);
            let d = direction(x, z);
            let mut p = DVec3::new(x.floor() + 0.5, 0.0, z.floor() + 0.5);
            let mut couches = vec![0];
            while !au_coeur(p.z) {
                let k = couche_de_z(p.z);
                let bord = PLAFONDS[k + 1] as f64;
                // Autour du bord, chaque metre du puits est une case, vraie, qui touche la precedente.
                let mut avant: Option<([i32; 3], DVec3)> = None;
                let mut vues = std::collections::HashSet::new();
                for n in -40..40 {
                    let c = [p.x.floor() as i32, bord as i32 - n, p.z.floor() as i32];
                    let q = bloc(c).unwrap_or_else(|| panic!("{lat} {lon} : un trou en {c:?}"));
                    assert_eq!(bloc(q), Some(q), "une vraie case");
                    let w = monde(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) + 0.5);
                    if let Some((a, wa)) = avant {
                        // Dans la grille droite du coeur, un metre en biais reste parfois dans le meme cube.
                        assert!((q != a || k + 1 == COEUR) && (w - wa).length() < 2.0, "{lat} {lon}, couche {k}, {n} : {a:?} -> {q:?}, {}", (w - wa).length());
                    }
                    assert!(vues.insert(q) || avant.is_some_and(|a| a.0 == q), "en double : {q:?}");
                    assert!(q == c || reflets(q).contains(&c), "{c:?} -> {q:?} -> {:?}", reflets(q));
                    avant = Some((q, w));
                }
                p.y = bord - 33.0;
                let t = traverser(p, 32.0).unwrap();
                assert!((monde(t.pos) - monde(p)).length() < 0.6, "on ne bouge pas : {}", (monde(t.pos) - monde(p)).length());
                assert_eq!(couche_de_z(t.pos.z), k + 1);
                // Et l'on remonte par le meme chemin.
                let haut = DVec3::new(0.0, 1.0, 0.0);
                let r = traverser(t.pos + t.m * haut * 70.0, 32.0).unwrap();
                assert_eq!(couche_de_z(r.pos.z), k);
                assert!((monde(r.pos) - monde(p + haut * 70.0)).length() < 1.5);
                p = t.pos;
                couches.push(k + 1);
            }
            assert_eq!(couches, (0..=COEUR).collect::<Vec<_>>());
            // Dans le coeur, la meme direction mene au bloc du centre.
            let w = monde(p);
            assert!(w.normalize().dot(d) > 0.9999, "{w}");
            assert_eq!(bloc(CENTRE), Some(CENTRE));
            assert!(monde(DVec3::new(CENTRE[0] as f64, CENTRE[1] as f64, CENTRE[2] as f64) + 0.5).length() < 1e-9);
        }
    }

    /// I3 : d'une couche, un bloc casse au-dessus de soi en est quatre ; ailleurs, un seul.
    #[test]
    fn quatre_blocs_reposent_sur_un() {
        let o = PAS_COUCHE;
        let c = [2 * PAS + 1_000_001, PLAFONDS[1] + 3, o + 2_000_001];
        let l = cases(c);
        assert_eq!(l, vec![[2 * PAS + 2_000_002, c[1], 4_000_002], [2 * PAS + 2_000_003, c[1], 4_000_002], [2 * PAS + 2_000_002, c[1], 4_000_003], [2 * PAS + 2_000_003, c[1], 4_000_003]]);
        assert!(l.contains(&bloc(c).unwrap()));
        let c = [c[0], PLAFONDS[1] - 3, c[2]];
        assert_eq!(cases(c), vec![c]);
        // Et de la couche du dessus, quatre cases montrent le meme.
        let r = reflets(c);
        assert!((0..4).all(|k| r.contains(&[2 * PAS + 2_000_002 + k % 2, c[1], 4_000_002 + k / 2])), "{r:?}");
    }

    /// J1 : lus dans la meme grille, deux corps de part et d'autre d'une couture sont a leur vraie distance ; et le
    /// chemin inverse les ramene.
    #[test]
    fn deux_corps_dans_la_meme_grille() {
        let c = COTE as f64;
        let mut n = 0;
        // Les quatre aretes de chaque face, puis le bord de deux couches.
        let mut lieux = Vec::new();
        for f in 0..6 {
            for t in [0.2, 0.5, 0.71] {
                let o = f as f64 * PAS as f64;
                for (x, z) in [(3.0, t * c), (c - 3.0, t * c), (t * c, 3.0), (t * c, c - 3.0)] {
                    lieux.push(DVec3::new(o + x, 120.0, z));
                }
            }
        }
        for k in [1usize, 4] {
            lieux.push(DVec3::new(0.3 * cote(k) as f64, PLAFONDS[k] as f64 - 3.0, k as f64 * PAS_COUCHE as f64 + 0.4 * cote(k) as f64));
        }
        for p in lieux {
            for d in [DVec3::X, -DVec3::X, DVec3::Z, -DVec3::Z, DVec3::Y] {
                let q = p + d * 9.0;
                let Some(t) = traverser(q, 0.0) else { continue };
                n += 1;
                // `q`, passe chez le voisin, puis relu dans la grille de `p`.
                let r = vers_piece(t.pos, piece(p)).unwrap();
                assert!((r.pos - q).length() < 0.8, "{q} -> {} -> {}", t.pos, r.pos);
                let v = DVec3::new(0.6, 0.0, 0.8);
                assert!((r.m * (t.m * v) - v).length() < 0.02);
            }
        }
        assert!(n >= 74, "{n}");
        // Loin de toute couture, rien.
        assert!(vers_piece(DVec3::new(0.5 * c, 10.0, 0.5 * c), (1, 0)).is_none());
    }
}
