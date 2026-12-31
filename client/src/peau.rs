//! Ce que l'on voit d'un ouvrage fini : la peau lisse de ses cubes (`lisse`), et le vrai dessin de ses tailles, une pente, un rondin, un
//! tube (`shared::science::taille`). Le grain de la matiere court d'un bout a l'autre : rien ne dit ou un cube finit.
use crate::lisse::{self, P3};
use crate::mesh::FACES;
use glam::Vec3;
use shared::science::plan::{Corps, Forme};
use shared::science::taille;
use std::sync::LazyLock;

/// Un morceau de surface, pret a dessiner. Sa place est en cubes.
pub struct Pan {
    pub p: [Vec3; 4],
    pub n: [Vec3; 4],
    pub clair: [f32; 4],
    /// La face dont il prend le dessin, et sa place dans ce dessin.
    pub face: usize,
    pub uv: [[f32; 2]; 4],
    pub corps: Corps,
    pub groupe: u16,
}

/// Un morceau d'une taille, dans une case d'un cube ; et la face de la case ou il est couche.
#[derive(Clone)]
pub struct Bout {
    pub p: [Vec3; 4],
    pub n: [Vec3; 4],
    pub bord: Option<usize>,
}
impl Bout {
    fn neuf(p: [Vec3; 4], n: [Vec3; 4]) -> Bout {
        // Il se lit dans le sens ou on le voit du dehors.
        let m = n.iter().fold(Vec3::ZERO, |a, b| a + *b);
        let (p, n) = if (p[2] - p[0]).cross(p[3] - p[1]).dot(m) < 0.0 { ([p[0], p[3], p[2], p[1]], [n[0], n[3], n[2], n[1]]) } else { (p, n) };
        // Un triangle a deux coins pareils : ils se rangent a la fin.
        let k = (0..4).find(|k| p[*k] != p[(k + 1) % 4] && p[(k + 1) % 4] != p[(k + 2) % 4] && p[*k] != p[(k + 2) % 4]).unwrap_or(0);
        let (p, n) = (std::array::from_fn(|i| p[(i + k) % 4]), std::array::from_fn(|i| n[(i + k) % 4]));
        let bord = (0..6).find(|f| p.iter().all(|q| (q[f / 2] - (1 - f % 2) as f32).abs() < 1e-4));
        Bout { p, n, bord }
    }
    fn plat(p: [Vec3; 4], dehors: Vec3) -> Bout {
        let m = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or(dehors);
        Bout::neuf(p, [if m.dot(dehors) < 0.0 { -m } else { m }; 4])
    }
}
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// Un prisme couche le long de x : a chaque z, ou il commence et ou il finit en hauteur ; et la direction de ses deux peaux.
type Tranche = (f32, f32, f32, Vec3, Vec3);
fn prisme(l: &[Tranche]) -> Vec<Bout> {
    let mut out = Vec::new();
    for w in l.windows(2) {
        let ((z0, b0, h0, nb0, nh0), (z1, b1, h1, nb1, nh1)) = (w[0], w[1]);
        out.push(Bout::neuf([v(0.0, h0, z0), v(1.0, h0, z0), v(1.0, h1, z1), v(0.0, h1, z1)], [nh0, nh0, nh1, nh1]));
        out.push(Bout::neuf([v(0.0, b0, z0), v(1.0, b0, z0), v(1.0, b1, z1), v(0.0, b1, z1)], [nb0, nb0, nb1, nb1]));
        for x in [0.0, 1.0] {
            out.push(Bout::plat([v(x, b0, z0), v(x, b1, z1), v(x, h1, z1), v(x, h0, z0)], Vec3::X * (x - 0.5)));
        }
    }
    for (z, b, h, ..) in [l[0], l[l.len() - 1]] {
        if h - b > 1e-4 {
            out.push(Bout::plat([v(0.0, b, z), v(1.0, b, z), v(1.0, h, z), v(0.0, h, z)], Vec3::Z * if z == l[0].0 { -1.0 } else { 1.0 }));
        }
    }
    out
}
/// Un corps tourne autour de l'axe debout : son profil (le rayon, la hauteur), ligne par ligne, avec ses directions.
fn tourne(profil: &[[(f32, f32, [f32; 2]); 2]]) -> Vec<Bout> {
    const TOUR: usize = 16;
    let mut out = Vec::new();
    for [(r0, y0, n0), (r1, y1, n1)] in profil {
        for k in 0..TOUR {
            let a = |k: usize| (k % TOUR) as f32 / TOUR as f32 * std::f32::consts::TAU;
            let ((s0, c0), (s1, c1)) = (a(k).sin_cos(), a(k + 1).sin_cos());
            let p = |r: f32, y: f32, s: f32, c: f32| v(0.5 + r * c, y, 0.5 + r * s);
            let n = |n: [f32; 2], s: f32, c: f32| v(n[0] * c, n[1], n[0] * s).normalize();
            out.push(Bout::neuf([p(*r0, *y0, s0, c0), p(*r0, *y0, s1, c1), p(*r1, *y1, s1, c1), p(*r1, *y1, s0, c0)], [n(*n0, s0, c0), n(*n0, s1, c1), n(*n1, s1, c1), n(*n1, s0, c0)]));
        }
    }
    out
}
fn tri(a: [f32; 3], b: [f32; 3], c: [f32; 3], dehors: [f32; 3]) -> Bout {
    let c = Vec3::from(c);
    Bout::plat([Vec3::from(a), Vec3::from(b), c, c], Vec3::from(dehors))
}
fn quatre(a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], dehors: [f32; 3]) -> Bout {
    Bout::plat([a, b, c, d].map(Vec3::from), Vec3::from(dehors))
}
/// Une taille aux aretes droites : les rectangles de ses points, huit par cote.
fn droite(t: u8) -> Vec<Bout> {
    const G: usize = 8;
    let dans = |p: [i32; 3]| p.iter().all(|x| (0..G as i32).contains(x)) && { let q = p.map(|x| (x as f64 + 0.5) / G as f64); (taille::TAILLES[t as usize].dedans)(q[0], q[1], q[2]) };
    let mut out = Vec::new();
    for f in 0..6 {
        let (a, (b, c)) = (f / 2, [(1, 2), (0, 2), (0, 1)][f / 2]);
        for couche in 0..G as i32 {
            let mut vu: [[bool; G]; G] = std::array::from_fn(|j| std::array::from_fn(|i| {
                let mut p = [0; 3];
                (p[a], p[b], p[c]) = (couche, j as i32, i as i32);
                dans(p) && !dans(std::array::from_fn(|k| p[k] + FACES[f].0[k]))
            }));
            for j in 0..G {
                for i in 0..G {
                    if !vu[j][i] {
                        continue;
                    }
                    let l = (i..G).take_while(|x| vu[j][*x]).count();
                    let h = (j..G).take_while(|y| vu[*y][i..i + l].iter().all(|x| *x)).count();
                    vu[j..j + h].iter_mut().for_each(|r| r[i..i + l].fill(false));
                    let (mut mn, mut mx) = (Vec3::ZERO, Vec3::ZERO);
                    (mn[a], mx[a]) = (couche as f32, couche as f32 + 1.0);
                    (mn[b], mx[b]) = (j as f32, (j + h) as f32);
                    (mn[c], mx[c]) = (i as f32, (i + l) as f32);
                    out.push(Bout::neuf(FACES[f].1.map(|q| (mn + Vec3::from(q) * (mx - mn)) / G as f32), [Vec3::from(FACES[f].0.map(|x| x as f32)); 4]));
                }
            }
        }
    }
    out
}
/// Le dessin d'une taille, dans son sens de depart.
fn depart(t: u8) -> Vec<Bout> {
    let bas = Vec3::NEG_Y;
    let arc = |n: usize, de: f32, a: f32| (0..=n).map(|k| de + (a - de) * k as f32 / n as f32).collect::<Vec<f32>>();
    let (pi, haut) = (std::f32::consts::PI, Vec3::Y);
    let plan = |l: &[(f32, f32)]| {
        let n = v(0.0, l[1].0 - l[0].0, l[0].1 - l[1].1).normalize();
        prisme(&l.iter().map(|(z, h)| (*z, 0.0, *h, bas, n)).collect::<Vec<_>>())
    };
    let base = |b: &mut Vec<Bout>| b.push(quatre([0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.], [0., -1., 0.]));
    match t {
        8 => plan(&[(0.0, 1.0), (1.0, 0.0)]),
        11 => plan(&[(0.0, 0.5), (1.0, 0.0)]),
        12 => plan(&[(0.0, 1.0), (1.0, 0.5)]),
        9 => {
            let a = [0., 1., 0.];
            let mut l = vec![tri([0., 0., 0.], [0., 0., 1.], a, [-1., 0., 0.]), tri([0., 0., 0.], [1., 0., 0.], a, [0., 0., -1.]), tri([0., 0., 1.], [1., 0., 1.], a, [0., 1., 1.]), tri([1., 0., 1.], [1., 0., 0.], a, [1., 1., 0.])];
            base(&mut l);
            l
        }
        10 => {
            let mut l = vec![
                quatre([0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.], [-1., 0., 0.]),
                quatre([0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.], [0., 0., -1.]),
                tri([1., 0., 0.], [1., 0., 1.], [1., 1., 0.], [1., 0., 0.]),
                tri([0., 0., 1.], [1., 0., 1.], [0., 1., 1.], [0., 0., 1.]),
                tri([0., 1., 0.], [1., 1., 0.], [1., 0., 1.], [0., 1., 1.]),
                tri([0., 1., 0.], [1., 0., 1.], [0., 1., 1.], [1., 1., 0.]),
            ];
            base(&mut l);
            l
        }
        13 => vec![tri([0., 0., 0.], [1., 0., 0.], [0., 0., 1.], [0., -1., 0.]), tri([0., 0., 0.], [0., 0., 1.], [0., 1., 0.], [-1., 0., 0.]), tri([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., -1.]), tri([1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [1., 1., 1.])],
        14 => {
            let mut l = vec![
                quatre([0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.], [-1., 0., 0.]),
                quatre([0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.], [0., 0., -1.]),
                tri([1., 0., 0.], [1., 0., 1.], [1., 1., 0.], [1., 0., 0.]),
                tri([0., 0., 1.], [1., 0., 1.], [0., 1., 1.], [0., 0., 1.]),
                tri([0., 1., 0.], [1., 1., 0.], [0., 1., 1.], [0., 1., 0.]),
                tri([1., 1., 0.], [1., 0., 1.], [0., 1., 1.], [1., 1., 1.]),
            ];
            base(&mut l);
            l
        }
        15 => {
            let c = [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]];
            let mut l: Vec<Bout> = (0..4).map(|k| { let (a, b) = (c[k], c[(k + 1) % 4]); tri(a, b, [0.5, 1.0, 0.5], [a[0] + b[0] - 1.0, 0.5, a[2] + b[2] - 1.0]) }).collect();
            base(&mut l);
            l
        }
        21 => tourne(&[[(0.0, 0.0, [0., -1.]), (0.5, 0.0, [0., -1.])], [(0.5, 0.0, [1., 0.]), (0.5, 1.0, [1., 0.])], [(0.5, 1.0, [0., 1.]), (0.0, 1.0, [0., 1.])]]),
        22 => tourne(&[[(0.0, 0.0, [0., -1.]), (0.25, 0.0, [0., -1.])], [(0.25, 0.0, [1., 0.]), (0.25, 1.0, [1., 0.])], [(0.25, 1.0, [0., 1.]), (0.0, 1.0, [0., 1.])]]),
        23 => tourne(&[[(0.25, 0.0, [0., -1.]), (0.5, 0.0, [0., -1.])], [(0.5, 0.0, [1., 0.]), (0.5, 1.0, [1., 0.])], [(0.5, 1.0, [0., 1.]), (0.25, 1.0, [0., 1.])], [(0.25, 1.0, [-1., 0.]), (0.25, 0.0, [-1., 0.])]]),
        24 => prisme(&arc(8, pi, 0.0).iter().map(|a| (0.5 + 0.5 * a.cos(), 0.0, 0.5 * a.sin(), bas, v(0.0, a.sin(), a.cos()))).collect::<Vec<_>>()),
        25 => prisme(&arc(6, pi / 2.0, 0.0).iter().map(|a| (a.cos(), 0.0, a.sin(), bas, v(0.0, a.sin(), a.cos()))).collect::<Vec<_>>()),
        26 => prisme(&arc(6, pi, pi / 2.0).iter().map(|a| (1.0 + a.cos(), 0.0, 1.0 - a.sin(), bas, v(0.0, a.sin(), -a.cos()))).collect::<Vec<_>>()),
        27 => {
            let r = 0.375;
            let mut l: Vec<Tranche> = vec![(0.0, 0.0, 1.0, bas, haut), (0.5 - r, 0.0, 1.0, bas, haut)];
            l.extend(arc(8, pi, 0.0).iter().map(|a| (0.5 + r * a.cos(), r * a.sin(), 1.0, v(0.0, -a.sin(), -a.cos()), haut)));
            l.extend([(1.0 - (0.5 - r), 0.0, 1.0, bas, haut), (1.0, 0.0, 1.0, bas, haut)]);
            l.windows(2).filter(|w| w[1].0 - w[0].0 > 1e-5).flat_map(|w| prisme(w).into_iter().filter(|b| b.p.iter().any(|p| (p.z - b.p[0].z).abs() > 1e-5) || b.p[0].z < 1e-4 || b.p[0].z > 0.9999)).collect()
        }
        28 => tourne(&[[(0.0, 0.0, [0., -1.]), (0.5, 0.0, [0., -1.])], [(0.5, 0.0, [2., 1.]), (0.0, 1.0, [2., 1.])]]),
        29 | 30 => {
            let (de, y0) = if t == 29 { (-pi / 2.0, 0.5) } else { (0.0, 0.0) };
            let l = arc(if t == 29 { 10 } else { 5 }, de, pi / 2.0);
            let mut p: Vec<_> = l.windows(2).map(|w| [w[0], w[1]].map(|a| (0.5 * a.cos(), y0 + 0.5 * a.sin(), [a.cos().max(1e-5), a.sin()]))).collect();
            if t == 30 {
                p.push([(0.0, 0.0, [0., -1.]), (0.5, 0.0, [0., -1.])]);
            }
            tourne(&p)
        }
        31 => {
            let (n, a) = (5, |k: usize| k as f32 / 5.0 * pi / 2.0);
            let s = |i: usize, j: usize| v(a(i).cos() * a(j).cos(), a(i).sin(), a(i).cos() * a(j).sin());
            let mut l = Vec::new();
            for i in 0..n {
                for j in 0..n {
                    let q = [s(i, j), s(i, j + 1), s(i + 1, j + 1), s(i + 1, j)];
                    l.push(Bout::neuf(q, q));
                }
                let (x, y) = (a(i).cos(), a(i).sin());
                let (x1, y1) = (a(i + 1).cos(), a(i + 1).sin());
                l.push(tri([0., 0., 0.], [x, y, 0.], [x1, y1, 0.], [0., 0., -1.]));
                l.push(tri([0., 0., 0.], [0., x, y], [0., x1, y1], [-1., 0., 0.]));
                l.push(tri([0., 0., 0.], [x, 0., y], [x1, 0., y1], [0., -1., 0.]));
            }
            l
        }
        _ => droite(t),
    }
}
static BOUTS: LazyLock<Vec<Vec<Vec<Bout>>>> = LazyLock::new(|| {
    (0..taille::TAILLES.len() as u8).map(|t| {
        let l: Vec<Bout> = depart(t).into_iter().filter(|b| (b.p[2] - b.p[0]).cross(b.p[3] - b.p[1]).length() > 1e-6).collect();
        (0..24).map(|s| {
            let m = crate::pieces::tour(s);
            l.iter().map(|b| Bout::neuf(b.p.map(|p| m * (p - 0.5) + 0.5), b.n.map(|n| m * n))).collect()
        }).collect()
    }).collect()
});
/// Le dessin d'une taille, dans ce sens.
pub fn bouts((t, s): (u8, u8)) -> &'static [Bout] {
    &BOUTS[t as usize][s as usize % 24]
}

/// Cette case a-t-elle une peau que l'on lisse ? Un fil, une toile, un piston, de l'eau ont leur propre dessin.
pub fn lissable(c: &Corps) -> bool {
    // (Une plaque qui coulisse a le dessin de sa taille ; entiere, elle reste en retrait de ce qui la guide.)
    !(matches!(c.forme, Forme::Fil | Forme::Perce) || c.forme == Forme::Coulisse && c.entier()) && !c.toile() && !crate::pieces::invisible(c) && !crate::pieces::eau(c)
}
fn opaque(c: &Corps) -> bool {
    !matches!(c.forme, Forme::Fil | Forme::Coulisse) && !c.m().transparente && !crate::pieces::invisible(c)
}
/// Ce que cache une voisine : toute la face, ou ce que montre sa taille.
fn couvre(c: &Corps, x: &Corps, f: usize) -> u64 {
    if opaque(x) || x.matiere == c.matiere && !matches!(x.forme, Forme::Fil | Forme::Coulisse) { taille::montre(x.taille, f ^ 1) } else { 0 }
}
/// La face dont une surface prend le dessin : celle ou elle regarde le plus ; au milieu, toujours la meme.
fn regarde(n: Vec3) -> usize {
    let k = [n.x.abs() * 1.04, n.y.abs() * 1.1, n.z.abs()];
    let a = if k[1] >= k[0] && k[1] >= k[2] { 1 } else if k[0] >= k[2] { 0 } else { 2 };
    2 * a + (n[a] < 0.0) as usize
}
/// Combien de cubes couvre un dessin de matiere.
const GRAIN: f32 = 16.0;

/// La peau d'un volume de cubes : `corps` dit ce qu'il y a dans une case, `groupe` a quel morceau elle est ; `suite`, de quels cotes l'ouvrage
/// continue dans le bloc voisin (dans l'ordre de `FACES`).
pub fn peau(dims: [usize; 3], corps: &dyn Fn(P3) -> Option<Corps>, groupe: &dyn Fn(P3) -> u16, suite: [bool; 6]) -> Vec<Pan> {
    let d = dims.map(|x| x as i32);
    let dedans = |p: P3| (0..3).all(|k| (0..d[k]).contains(&p[k]));
    // Au-dela d'un bord ou l'ouvrage continue, on le suppose pareil.
    let plein = |p: P3| {
        let q: P3 = std::array::from_fn(|k| if p[k] < 0 && suite[2 * k + 1] { 0 } else if p[k] >= d[k] && suite[2 * k] { d[k] - 1 } else { p[k] });
        dedans(q) && corps(q).is_some_and(|c| c.entier() && lissable(&c))
    };
    let mut faces: Vec<lisse::Face> = Vec::new();
    let mut sortes: Vec<(Corps, u16)> = Vec::new();
    let mut rangs: std::collections::HashMap<(Corps, u16), u32> = Default::default();
    let mut raides: std::collections::HashSet<P3> = Default::default();
    let mut out = Vec::new();
    let mut tile = |p: [Vec3; 4], n: [Vec3; 4], clair: [f32; 4], c: Corps, g: u16, case: P3, face: Option<usize>| {
        let f = face.unwrap_or_else(|| regarde(n.iter().fold(Vec3::ZERO, |a, b| a + *b)));
        let o = Vec3::from(case.map(|x| x.div_euclid(16) as f32 * GRAIN));
        out.push(Pan { p, n, clair, face: f, uv: p.map(|q| crate::pieces::sur_tuile(f, (q - o) / GRAIN)), corps: c, groupe: g });
    };
    for y in 0..d[1] {
        for z in 0..d[2] {
            for x in 0..d[0] {
                let p = [x, y, z];
                let Some(c) = corps(p) else { continue };
                if !c.entier() || c.forme == Forme::Perce {
                    for k in 0..8 {
                        raides.insert([x + (k & 1), y + (k >> 1 & 1), z + (k >> 2)]);
                    }
                }
                if !lissable(&c) {
                    continue;
                }
                let cache = |f: usize| {
                    let q: P3 = std::array::from_fn(|k| p[k] + FACES[f].0[k]);
                    if dedans(q) { corps(q).map_or(0, |v| couvre(&c, &v, f)) } else { 0 }
                };
                let g = groupe(p);
                if !c.entier() {
                    let coin = Vec3::from(p.map(|v| v as f32));
                    for b in bouts(c.taille) {
                        if b.bord.is_some_and(|f| taille::montre(c.taille, f) & !cache(f) == 0) {
                            continue;
                        }
                        tile(b.p.map(|q| q + coin), b.n, [1.0; 4], c, g, p, None);
                    }
                    continue;
                }
                for f in 0..6 {
                    if cache(f) != u64::MAX {
                        let r = *rangs.entry((c, g)).or_insert_with(|| { sortes.push((c, g)); sortes.len() as u32 - 1 });
                        faces.push((p, f, r));
                    }
                }
            }
        }
    }
    for q in lisse::lisser(dims, &faces, &plein, &|p| raides.contains(&p)) {
        let (c, g) = sortes[q.groupe as usize];
        // Les poles d'un aimant, les spires, un circuit ont chacun leur face.
        let propre = !matches!(c.forme, Forme::Massif) || q.n.iter().all(|n| n.dot(Vec3::from(FACES[q.face].0.map(|v| v as f32))) > 0.999);
        tile(q.p, q.n, q.clair, c, g, q.case, propre.then_some(q.face));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque taille est un volume bien ferme, au volume dit, dans tous les sens.
    #[test]
    fn chaque_taille_se_ferme() {
        for (t, x) in taille::TAILLES.iter().enumerate() {
            for s in taille::sens(t as u8) {
                let (mut vol, mut somme) = (0.0, Vec3::ZERO);
                for b in bouts((t as u8, s)) {
                    let a = (b.p[2] - b.p[0]).cross(b.p[3] - b.p[1]) / 2.0;
                    somme += a;
                    vol += a.dot(b.p.iter().fold(Vec3::ZERO, |a, b| a + *b) / 4.0 - 0.5) / 3.0;
                    assert!(b.p.iter().all(|p| p.min_element() > -1e-4 && p.max_element() < 1.0001), "{}", x.nom);
                    assert!(b.n.iter().all(|n| (n.length() - 1.0).abs() < 1e-3 && n.dot(a) > -1e-4), "{} : {:?}", x.nom, b.n);
                }
                assert!(somme.length() < 1e-3, "{} n'est pas fermé : {somme}", x.nom);
                assert!((vol as f64 - x.volume).abs() < 0.03, "{} : {vol} au lieu de {}", x.nom, x.volume);
            }
        }
    }

    /// Deux dalles cote a cote ne montrent pas leur joint ; un cube derriere une dalle montre ce qu'elle laisse voir.
    #[test]
    fn deux_tailles_se_rejoignent() {
        let bois = Corps::massif(shared::science::matieres::rang("pin").unwrap());
        let dalle = bois.en((1, 0));
        let l = |c: fn(P3) -> u8| peau([4, 2, 1], &|p| match c(p) { 1 => Some(dalle), 2 => Some(bois), _ => None }, &|_| 0, [false; 6]);
        let deux = l(|p| (p[1] == 0 && p[0] < 2) as u8);
        assert!(!deux.iter().any(|q| q.p.iter().all(|p| p.x == 1.0)), "le joint se voit");
        let mixte = l(|p| match (p[0], p[1]) { (0, 0) => 1, (1, 0) => 2, _ => 0 });
        assert!(mixte.iter().any(|q| q.p.iter().all(|p| p.x == 1.0) && q.corps == bois));
    }
}
