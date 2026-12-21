//! La mini-planete (lots P2 et P3 du plan Terre) : une boule de 150 m de rayon, faite des colonnes de 384 blocs
//! d'aujourd'hui. Pour le serveur, c'est un monde plat de six carres poses cote a cote : la face `f` occupe les `x` de
//! `f * PAS` a `f * PAS + COTE`, et les `z` de 0 a `COTE`. Entre deux carres, une bande d'air que personne ne visite :
//! elle dit seulement de quel cote d'une arete on lit.
//!
//! Dans ce monde plat, `y` est la distance au centre de la planete. Le jeu y marche, saute, creuse et coule comme
//! partout ; seuls l'image (`monde`), le repere du joueur (`repere`) et le passage d'une face a l'autre
//! (`traverser`, `bloc`) savent que c'est une boule.
use super::grille::PROJECTION;
use crate::blocks::*;
use crate::chunk::Chunk;
use glam::{DMat3, DVec3};

/// Le cote d'une face, en blocs : 15 chunks. Au sol (150 m du centre), une case fait environ un metre.
pub const COTE: i32 = 240;
/// D'une face a la suivante, dans le monde plat : la face, puis autant d'air.
pub const PAS: i32 = 2 * COTE;
/// Le niveau de la mer : sa distance au centre.
pub const MER: i32 = 150;
/// Sous cette distance du centre, le coeur : un bloc incassable. Les colonnes y deviendraient trop fines.
pub const COEUR: i32 = 48;
/// Jusqu'ou, au-dela d'une arete, on sait encore dire quelle case de la face voisine on lit.
const MARGE: i32 = 64;

/// La face la plus proche d'un `x` du monde plat.
pub fn face_de_x(x: f64) -> usize {
    ((x - COTE as f64 * 0.5) / PAS as f64).round().clamp(0.0, 5.0) as usize
}

/// La face et les parametres (a, b) d'un point du monde plat ; hors de la face, (a, b) sortent de [-1, 1].
pub fn parametres(x: f64, z: f64) -> (usize, f64, f64) {
    let f = face_de_x(x);
    let a = (x - (f as i32 * PAS) as f64) / COTE as f64 * 2.0 - 1.0;
    (f, a, z / COTE as f64 * 2.0 - 1.0)
}

/// Le point du monde plat (x, y, z) a sa vraie place : le centre de la planete est a l'origine.
pub fn monde(p: DVec3) -> DVec3 {
    let (f, a, b) = parametres(p.x, p.z);
    PROJECTION.direction(f, a, b) * p.y
}

/// L'inverse : un point de l'espace, dans le monde plat (sur la face ou il tombe).
pub fn a_plat(w: DVec3) -> DVec3 {
    let (f, a, b) = PROJECTION.case(w);
    DVec3::new((f as i32 * PAS) as f64 + (a + 1.0) * 0.5 * COTE as f64, w.length(), (b + 1.0) * 0.5 * COTE as f64)
}

/// Le repere du monde plat en ce point, une fois courbe : ce que deviennent un pas en X, en Y et en Z (les colonnes du
/// jacobien de `monde`). Ni unitaires ni tout a fait perpendiculaires : la grille est un peu deformee.
pub fn repere(p: DVec3) -> DMat3 {
    let h = 1e-3;
    let d = |e: DVec3| (monde(p + e * h) - monde(p - e * h)) / (2.0 * h);
    DMat3::from_cols(d(DVec3::X), d(DVec3::Y), d(DVec3::Z))
}

/// Cette case du monde plat est-elle sur une face ?
pub fn sur_face(x: i32, z: i32) -> bool {
    let f = face_de_x(x as f64) as i32;
    (0..COTE).contains(&(x - f * PAS)) && (0..COTE).contains(&z)
}

/// La case qu'on lit vraiment a cette place du monde plat : elle-meme sur une face ; juste au-dela d'une arete, la case
/// de la face voisine qui est a cet endroit de la boule ; None loin de toute face.
pub fn bloc(p: [i32; 3]) -> Option<[i32; 3]> {
    if sur_face(p[0], p[2]) {
        return Some(p);
    }
    let f = face_de_x(p[0] as f64) as i32;
    let (i, j) = (p[0] - f * PAS, p[2]);
    if i < -MARGE || i >= COTE + MARGE || j < -MARGE || j >= COTE + MARGE {
        return None;
    }
    let q = a_plat(monde(DVec3::new(p[0] as f64 + 0.5, 1.0, p[2] as f64 + 0.5)));
    let g = face_de_x(q.x) as i32;
    let i = (q.x.floor() as i32 - g * PAS).clamp(0, COTE - 1);
    let j = (q.z.floor() as i32).clamp(0, COTE - 1);
    Some([g * PAS + i, p[1], j])
}

/// Ce chunk du monde plat est-il sur une face (et non dans la bande d'air qui l'entoure) ?
pub fn chunk_sur_face(cx: i32, cz: i32) -> bool {
    sur_face(cx * 16, cz * 16)
}

/// Un chunk de la bande d'air au bord d'une face reflete la face voisine : pour chacune de ses 256 colonnes (dans
/// l'ordre z * 16 + x), la colonne de face qu'on y lit vraiment, s'il y en a une. Le jeu le remplit de ces colonnes pour
/// dessiner et eclairer le bord d'une face comme si la voisine continuait sans couture.
pub fn reflet(cx: i32, cz: i32) -> Vec<Option<(i32, i32)>> {
    (0..256)
        .map(|k| {
            let (x, z) = (cx * 16 + k % 16, cz * 16 + k / 16);
            bloc([x, 0, z]).filter(|q| sur_face(q[0], q[2])).map(|q| (q[0], q[2]))
        })
        .collect()
}

/// Pour chaque chunk de face, les chunks de la bande d'air qui en refletent des colonnes : a refaire quand il change.
pub fn refletes_par() -> &'static std::collections::HashMap<(i32, i32), Vec<(i32, i32)>> {
    static T: std::sync::OnceLock<std::collections::HashMap<(i32, i32), Vec<(i32, i32)>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t: std::collections::HashMap<(i32, i32), Vec<(i32, i32)>> = std::collections::HashMap::new();
        for (cx, cz) in chunks() {
            if chunk_sur_face(cx, cz) {
                continue;
            }
            let mut sources: Vec<(i32, i32)> = reflet(cx, cz).into_iter().flatten().map(|(x, z)| (x >> 4, z >> 4)).collect();
            sources.sort_unstable();
            sources.dedup();
            for s in sources {
                t.entry(s).or_default().push((cx, cz));
            }
        }
        t
    })
}

/// Le passage d'une face a l'autre d'un corps (joueur, bete, objet) sorti de la sienne.
#[derive(Clone, Copy, Debug)]
pub struct Passage {
    /// Sa place sur la face ou il entre.
    pub pos: DVec3,
    /// Ce que deviennent ses vecteurs (vitesse, regard) d'un monde plat a l'autre.
    pub m: DMat3,
}

impl Passage {
    /// Le lacet (0 vers +Z, un quart de tour vers +X) une fois passe : le regard garde sa direction dans l'espace.
    pub fn lacet(&self, yaw: f64) -> f64 {
        let v = self.m * DVec3::new(yaw.sin(), 0.0, yaw.cos());
        v.x.atan2(v.z)
    }
}

/// Si ce corps est sorti de sa face, ou il entre : sa place sur la face voisine, et de quoi tourner ses vecteurs.
pub fn traverser(p: DVec3) -> Option<Passage> {
    let (_, a, b) = parametres(p.x, p.z);
    if a.abs() <= 1.0 && b.abs() <= 1.0 {
        return None;
    }
    let q = a_plat(monde(p));
    // Un pas du monde plat d'ici, dans l'espace, puis dans le monde plat de l'autre face.
    let m = repere(q).inverse() * repere(p);
    Some(Passage { pos: q, m })
}

/// Le relief : la distance au centre du sol dans cette direction.
pub fn sol(seed: u32, d: DVec3) -> i32 {
    let n = |k: f64, s: u32| crate::util::noise3(d.x * k + 40.0, d.y * k + 40.0, d.z * k + 40.0, seed ^ s) as f64;
    let h = MER as f64 + 2.0 + 9.0 * n(5.0, 0x51) + 4.0 * n(13.0, 0x52) + 1.5 * n(31.0, 0x53);
    h.round() as i32
}

/// Un chunk de la mini-planete. Hors des faces, de l'air.
pub fn chunk(seed: crate::gen::Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    for lz in 0..16 {
        for lx in 0..16 {
            let (x, z) = (cx * 16 + lx, cz * 16 + lz);
            if !sur_face(x, z) {
                continue;
            }
            let (f, a, b) = parametres(x as f64 + 0.5, z as f64 + 0.5);
            let h = sol(seed.n, PROJECTION.direction(f, a, b));
            let (lx, lz) = (lx as usize, lz as usize);
            for y in 0..=h {
                let bloc = if y < COEUR {
                    BEDROCK
                } else if y < h - 3 {
                    STONE
                } else if h <= MER + 1 {
                    SAND
                } else if y < h {
                    DIRT
                } else {
                    GRASS
                };
                c.set(lx, y as usize, lz, bloc);
            }
            for y in h + 1..=MER {
                c.set(lx, y as usize, lz, WATER);
            }
        }
    }
    c
}

/// La hauteur du sol d'une colonne du monde plat (sa distance au centre), et sa contree.
pub fn colonne(seed: crate::gen::Seed, x: i32, z: i32) -> (i32, crate::pays::Pays) {
    if !sur_face(x, z) {
        return (0, crate::pays::Pays::Plains);
    }
    let (f, a, b) = parametres(x as f64 + 0.5, z as f64 + 0.5);
    (sol(seed.n, PROJECTION.direction(f, a, b)), crate::pays::Pays::Plains)
}

/// Le sol de la mini-planete, pour la fiche des mondes.
pub const SOL: crate::terre::Sol = crate::terre::Sol {
    chunk,
    colonne,
    dessus: |_, _, _, h, _, _| if h <= MER + 1 { (SAND, SAND, 3) } else { (GRASS, DIRT, 3) },
    arbres: |_| (0, &[]),
    habitant: crate::mobs::VILLAGER,
    villages: None,
    lieux: Vec::new,
    chercher: |_, _, _, _| None,
    village: |_, _, _, _| None,
    boites: |_, _| Vec::new(),
    betes: |_, _, _| Vec::new(),
};

/// Les chunks de la planete : ceux des six faces, et l'anneau d'air qui les borde (le maillage du bord en a besoin).
pub fn chunks() -> Vec<(i32, i32)> {
    let n = COTE / 16;
    let mut v = Vec::new();
    for f in 0..6 {
        let x0 = f * PAS / 16;
        for cz in -1..=n {
            for cx in -1..=n {
                v.push((x0 + cx, cz));
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'image et son inverse se repondent sur toutes les faces.
    #[test]
    fn monde_et_a_plat_se_repondent() {
        for f in 0..6 {
            for (i, j) in [(0.5, 0.5), (120.0, 7.25), (239.5, 239.5), (3.0, 200.0)] {
                let p = DVec3::new((f * PAS) as f64 + i, 160.0, j);
                let q = a_plat(monde(p));
                assert!((q - p).length() < 1e-6, "{p} -> {q}");
            }
        }
    }

    /// P2 : un corps qui avance tout droit (dans l'espace, le long d'un grand cercle) fait le tour de la planete en
    /// passant quatre aretes, et revient a son point de depart dans la meme direction.
    #[test]
    fn le_tour_de_la_planete_revient_au_depart() {
        let depart = DVec3::new(PAS as f64 * 2.0 + 120.0, 152.0, 120.0);
        let (mut p, mut yaw) = (depart, 0.3f64);
        let (mut passages, mut parcouru) = (0, 0.0);
        let pas = 0.25;
        let tour = std::f64::consts::TAU * 152.0;
        while parcouru < tour {
            // Un pas devant soi, dans le monde plat de sa face, ramene a la meme distance du centre.
            let avant = monde(p);
            let r = repere(p);
            let devant = DVec3::new(yaw.sin(), 0.0, yaw.cos());
            let dw = r * devant;
            let dw = (dw - avant.normalize() * dw.dot(avant.normalize())).normalize() * pas;
            let apres = (avant + dw).normalize() * 152.0;
            let q = a_plat(apres);
            // Le regard suit le grand cercle : il garde sa direction dans l'espace, transportee au nouveau point.
            let axe = avant.cross(apres).normalize();
            let tourne = glam::DQuat::from_axis_angle(axe, avant.angle_between(apres));
            let neuf = tourne * dw;
            let rq = repere(q);
            let f = rq.inverse() * neuf;
            if face_de_x(q.x) != face_de_x(p.x) {
                passages += 1;
            }
            yaw = f.x.atan2(f.z);
            p = q;
            parcouru += pas;
        }
        assert!(passages >= 4, "{passages} aretes");
        let ecart = (monde(p) - monde(depart)).length();
        assert!(ecart < 1.0, "revenu a {ecart} m du depart");
    }

    /// Passer une arete ne fait pas tourner le regard dans l'espace : avant et apres, la meme direction.
    #[test]
    fn passer_une_arete_garde_le_regard() {
        for f in 0..6 {
            for (i, j, yaw) in [(240.3, 120.0, 1.5), (-0.4, 30.0, -1.5), (100.0, -0.2, 3.1), (17.0, 240.6, 0.2), (240.2, 240.3, 0.9)] {
                let p = DVec3::new((f * PAS) as f64 + i, 155.0, j);
                let Some(t) = traverser(p) else { panic!("{p} est sur sa face") };
                assert!(sur_face(t.pos.x.floor() as i32, t.pos.z.floor() as i32), "{p} -> {}", t.pos);
                assert!((monde(t.pos) - monde(p)).length() < 1e-6);
                let d0 = repere(p) * DVec3::new(f64::sin(yaw), 0.0, f64::cos(yaw));
                let y1 = t.lacet(yaw);
                let d1 = repere(t.pos) * DVec3::new(y1.sin(), 0.0, y1.cos());
                assert!(d0.normalize().angle_between(d1.normalize()) < 1e-6, "face {f} ({i}, {j})");
            }
        }
    }

    /// La bande d'air au bord d'une face reflete la voisine : sa premiere rangee est la rangee du bord de la face
    /// voisine, et chaque chunk de face au bord a des reflets.
    #[test]
    fn la_bande_reflete_la_face_voisine() {
        // Face 2 (le haut), juste au-dela de son bord a = +1 : la face 0, sur son bord.
        let r = reflet(2 * PAS / 16 + COTE / 16, 7);
        let (x, _) = r[0].expect("un reflet");
        assert_eq!(face_de_x(x as f64), 0);
        assert!(x == 0 || x == COTE - 1 || r[0].unwrap().1 == 0 || r[0].unwrap().1 == COTE - 1, "{:?}", r[0]);
        let t = refletes_par();
        for f in 0..6 {
            let x0 = f * PAS / 16;
            for k in 0..COTE / 16 {
                for c in [(x0, k), (x0 + COTE / 16 - 1, k), (x0 + k, 0), (x0 + k, COTE / 16 - 1)] {
                    assert!(t.get(&c).is_some_and(|v| !v.is_empty()), "{c:?}");
                }
            }
        }
    }

    /// Lire au-dela d'une arete donne la case voisine sur la boule, a moins d'un bloc et demi de la, a la meme hauteur.
    #[test]
    fn au_dela_d_une_arete_on_lit_la_face_voisine() {
        for f in 0..6 {
            for (i, j) in [(240, 120), (-1, 77), (5, -1), (130, 240), (241, 3)] {
                let p = [f * PAS + i, 170, j];
                let q = bloc(p).unwrap();
                assert!(sur_face(q[0], q[2]) && q[1] == 170);
                let ecart = (monde(DVec3::new(p[0] as f64 + 0.5, 170.0, p[2] as f64 + 0.5)) - monde(DVec3::new(q[0] as f64 + 0.5, 170.0, q[2] as f64 + 0.5))).length();
                assert!(ecart < 1.5, "{p:?} -> {q:?} : {ecart}");
            }
        }
        assert_eq!(bloc([3, 10, 4]), Some([3, 10, 4]));
        assert_eq!(bloc([PAS - COTE / 2, 10, 4]), None);
    }

    #[test]
    fn une_vraie_boule() {
        let seed = crate::gen::Seed::current(7);
        let c = chunk(seed, 3, 3);
        assert_eq!(c.get(0, 0, 0), BEDROCK);
        assert!(c.get(0, 140, 0) != AIR && c.get(0, 200, 0) == AIR);
        // L'air entre les faces.
        assert_eq!(chunk(seed, COTE / 16 + 1, 3).get(0, 10, 0), AIR);
        assert_eq!(chunks().len(), 6 * 17 * 17);
    }
}
