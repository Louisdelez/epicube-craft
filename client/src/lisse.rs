//! La peau d'un ouvrage fini. On le batit cube par cube, mais fini il n'en reste rien a voir : ses bords en escalier deviennent des
//! courbes et des pentes, ses couleurs se rejoignent sans creneaux, et une arete ne reste vive que la ou l'ouvrage en a vraiment une.
//!
//! La surface part des faces des cubes ; ses sommets glissent vers le milieu de leurs voisins, d'un demi-cube au plus : une epaisseur d'un
//! cube reste une epaisseur. Une marche se reconnait a ce qu'elle monte puis repart (elle tourne d'un cote, puis de l'autre) ; un vrai coin
//! a deux cotes longs, ou qui tournent du meme cote (l'epaisseur d'une plaque).
use crate::mesh::FACES;
use glam::Vec3;

pub type P3 = [i32; 3];

/// Un morceau de la peau : ses coins (en cubes), leur direction, leur part de lumiere, la face d'ou il vient, son groupe, son cube.
pub struct Facette {
    pub p: [Vec3; 4],
    pub n: [Vec3; 4],
    pub clair: [f32; 4],
    pub face: usize,
    pub groupe: u32,
    pub case: P3,
}
/// Une face de cube que l'on voit : son cube, sa direction, ce qui la distingue de ses voisines (sa matiere, son morceau).
pub type Face = (P3, usize, u32);

/// En dessous, un cote est court : c'est peut-etre une marche.
const LONG: usize = 3;
const TOURS: usize = 36;

/// Ce que l'on suit le long d'un bord, depuis un coin : combien de cubes tout droit, et s'il tourne ensuite du meme cote.
fn file(plein: &dyn Fn(i32, i32) -> bool, u: i32, v: i32, (su, sv): (i32, i32), convexe: bool) -> (usize, bool) {
    let autre = -1 - sv;
    for k in 0..40 {
        let x = if su == 0 { u + k } else { u - 1 - k };
        match (plein(x, v + sv) == convexe, plein(x, v + autre) == convexe) {
            (true, false) => {}
            (false, false) => return (k as usize, true),
            _ => return (k as usize, false),
        }
    }
    (40, true)
}
/// Le coin que font quatre cubes autour d'un point : vers dehors ou vers dedans, et son quart.
fn coin(plein: &dyn Fn(i32, i32) -> bool, u: i32, v: i32) -> Option<(bool, (i32, i32))> {
    let q = [(-1, -1), (0, -1), (-1, 0), (0, 0)];
    let l = q.map(|(a, b)| plein(u + a, v + b));
    let n = l.iter().filter(|x| **x).count();
    match n {
        1 => l.iter().position(|x| *x).map(|k| (true, q[k])),
        3 => l.iter().position(|x| !*x).map(|k| (false, q[k])),
        _ => None,
    }
}
/// Le long de u, le bord fait une marche en `u`. L'autre bord de la matiere en fait-il une du meme cote, tout pres ? C'est alors une lame, une
/// anse, un manche qui se courbe : la barre entiere se decale, et rien n'est pose dessus.
fn decale(plein: &dyn Fn(i32, i32) -> bool, u: i32, v: i32, (su, sv): (i32, i32), convexe: bool) -> bool {
    const MINCE: i32 = 16;
    // Vers le dedans, depuis le bord : d'un coin sortant, la matiere est de son cote ; d'un coin rentrant, de l'autre.
    let (cote, dir) = if convexe { (sv, if sv == 0 { 1 } else { -1 }) } else { (-1 - sv, if sv == 0 { -1 } else { 1 }) };
    // Ou la matiere finit, dans cette colonne : on passe d'abord le vide que laisse la marche.
    let fond = |x: i32| -> Option<i32> {
        let entre = (0..4).find(|k| plein(x, v + cote + k * dir))?;
        (entre..=entre + MINCE).find(|k| !plein(x, v + cote + k * dir))
    };
    let (ici, la) = (|k: i32| if su == 0 { u + k } else { u - 1 - k }, |k: i32| if su == 0 { u - 1 - k } else { u + k });
    (0..5).any(|k| {
        let (Some(a), Some(b)) = (fond(ici(k)), fond(la(k))) else { return false };
        // La colonne du bord le plus rentre doit finir plus loin.
        if convexe { b > a } else { a > b }
    })
}
/// Est-ce un vrai coin, ou une marche d'une pente ou d'un rond ?
fn vrai(plein: &dyn Fn(i32, i32) -> bool, u: i32, v: i32) -> bool {
    let Some((convexe, (su, sv))) = coin(plein, u, v) else { return true };
    let tourne = |a: i32, b: i32| plein(b, a);
    let (lu, mu) = file(plein, u, v, (su, sv), convexe);
    let (lv, mv) = file(&tourne, v, u, (sv, su), convexe);
    let (bon_u, bon_v) = (lu >= LONG || mu, lv >= LONG || mv);
    if bon_u && bon_v {
        return true;
    }
    if !bon_u && !bon_v {
        return false;
    }
    if if bon_u { decale(plein, u, v, (su, sv), convexe) } else { decale(&tourne, v, u, (sv, su), convexe) } {
        return false;
    }
    // Une seule petite marche : au bout, l'autre coin et ce qui le suit. Un panneau en relief a un dessus qui redescend ; une pente, non.
    let vers = |s: i32, l: usize| if s == 0 { l as i32 } else { -(l as i32) };
    let (long, plat, suite) = if bon_u {
        let (u2, v2) = (u, v + vers(sv, lv));
        (lu, mu, coin(plein, u2, v2).filter(|c| c.0 != convexe).map(|c| file(plein, u2, v2, c.1, c.0)))
    } else {
        let (u2, v2) = (u + vers(su, lu), v);
        (lv, mv, coin(plein, u2, v2).filter(|c| c.0 != convexe).map(|c| file(&tourne, v2, u2, (c.1 .1, c.1 .0), c.0)))
    };
    let Some((l2, plat2)) = suite else { return false };
    let assis = |p: usize, q: usize| q >= 6 || q >= LONG && q * 5 >= p * 3;
    plat && assis(long, l2) || plat2 && assis(l2, long)
}

#[derive(Clone, Copy, PartialEq)]
enum Bord {
    Plat,
    /// Deux matieres se touchent sur une surface plane.
    Couleur,
    Marche,
    Arete,
}

/// La peau que font ces faces. `plein` dit ou sont les cubes ; `tenu`, quels coins ne bougent pas (contre une taille, un trou). Les surfaces
/// planes reviennent en grands rectangles, coupes tous les seize cubes.
pub fn lisser(dims: [usize; 3], faces: &[Face], plein: &dyn Fn(P3) -> bool, tenu: &dyn Fn(P3) -> bool) -> Vec<Facette> {
    let d1 = dims.map(|d| d + 1);
    let cle = |p: P3| p[0] as usize + d1[0] * (p[2] as usize + d1[2] * p[1] as usize);
    let mut rang = vec![u32::MAX; d1[0] * d1[1] * d1[2]];
    let mut ou: Vec<P3> = Vec::new();
    // Les coins de chaque face.
    let quads: Vec<[u32; 4]> = faces.iter().map(|(c, f, _)| {
        FACES[*f].1.map(|k| {
            let p: P3 = std::array::from_fn(|a| c[a] + (k[a] > 0.5) as i32);
            let r = &mut rang[cle(p)];
            if *r == u32::MAX {
                *r = ou.len() as u32;
                ou.push(p);
            }
            *r
        })
    }).collect();
    // Les cotes de chaque face, ranges : deux faces voisines ont le meme.
    let mut cotes: Vec<(u32, u32, u32)> = Vec::with_capacity(quads.len() * 4);
    for (i, q) in quads.iter().enumerate() {
        for k in 0..4 {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            cotes.push((a.min(b), a.max(b), i as u32));
        }
    }
    cotes.sort_unstable();
    let n = ou.len();
    let mut voisins: Vec<Vec<(u32, Bord)>> = vec![Vec::with_capacity(4); n];
    let mut k = 0;
    while k < cotes.len() {
        let (a, b, _) = cotes[k];
        let fin = k + cotes[k..].iter().take_while(|c| c.0 == a && c.1 == b).count();
        let l = &cotes[k..fin];
        let face = |j: usize| &faces[l[j].2 as usize];
        let bord = match l.len() {
            1 => Bord::Arete,
            2 if face(0).1 == face(1).1 => if face(0).2 == face(1).2 { Bord::Plat } else { Bord::Couleur },
            2 => {
                // La coupe en travers de ce cote.
                let (p, q) = (ou[a as usize], ou[b as usize]);
                let e = (0..3).find(|x| p[*x] != q[*x]).unwrap_or(0);
                let bas = p[e].min(q[e]);
                let (i, j) = [(1, 2), (0, 2), (0, 1)][e];
                let coupe = |x: i32, y: i32| {
                    let mut c = [0; 3];
                    (c[e], c[i], c[j]) = (bas, x, y);
                    plein(c)
                };
                if vrai(&coupe, p[i], p[j]) { Bord::Arete } else { Bord::Marche }
            }
            _ => Bord::Marche,
        };
        voisins[a as usize].push((b, bord));
        voisins[b as usize].push((a, bord));
        k = fin;
    }
    // Ce que suit chaque sommet : la ligne d'arete ou il est, celle ou deux matieres se touchent, ou toute la surface ; et vers ou il va.
    let mut suit: Vec<Vec<u32>> = Vec::with_capacity(n);
    let mut axe: Vec<Option<usize>> = vec![None; n];
    let mut plat = vec![7u8; n];
    for ((_, f, _), q) in faces.iter().zip(&quads) {
        for v in q {
            plat[*v as usize] &= 1 << (f / 2);
        }
    }
    let droite = |v: usize, w: u32| -> usize {
        // Combien de cubes la ligne de couleur va tout droit.
        let (mut avant, mut ici, mut l) = (v as u32, w, 1);
        while l < LONG {
            let d: P3 = std::array::from_fn(|a| ou[ici as usize][a] - ou[avant as usize][a]);
            let Some(s) = voisins[ici as usize].iter().find(|x| x.1 == Bord::Couleur && (0..3).all(|a| ou[x.0 as usize][a] - ou[ici as usize][a] == d[a])) else { break };
            (avant, ici, l) = (ici, s.0, l + 1);
        }
        l
    };
    for v in 0..n {
        let de = |b: Bord| voisins[v].iter().filter(|x| x.1 == b).map(|x| x.0).collect::<Vec<u32>>();
        let aretes = de(Bord::Arete);
        suit.push(if tenu(ou[v]) || aretes.len() > 2 {
            Vec::new()
        } else if aretes.len() == 2 {
            aretes
        } else {
            let c = de(Bord::Couleur);
            match c.len() {
                2 => {
                    let angle = (0..3).any(|a| ou[c[0] as usize][a] + ou[c[1] as usize][a] != 2 * ou[v][a]);
                    if angle && droite(v, c[0]) >= LONG && droite(v, c[1]) >= LONG { Vec::new() } else { c }
                }
                0 | 1 => {
                    if plat[v] != 0 && c.is_empty() {
                        axe[v] = Some(plat[v].trailing_zeros() as usize);
                    }
                    voisins[v].iter().map(|x| x.0).collect()
                }
                _ => Vec::new(),
            }
        });
    }
    let depart: Vec<Vec3> = ou.iter().map(|p| Vec3::from(p.map(|x| x as f32))).collect();
    let mut p = depart.clone();
    let mut q = p.clone();
    for _ in 0..TOURS {
        for v in 0..n {
            let s = &suit[v];
            if s.is_empty() {
                continue;
            }
            let m = s.iter().fold(Vec3::ZERO, |a, w| a + p[*w as usize]) / s.len() as f32;
            let mut d = p[v] + (m - p[v]) * 0.6 - depart[v];
            if let Some(a) = axe[v] {
                d = Vec3::from(std::array::from_fn::<f32, 3, _>(|k| if k == a { d[k] } else { 0.0 }));
            }
            q[v] = depart[v] + d.clamp(Vec3::splat(-0.48), Vec3::splat(0.48));
        }
        std::mem::swap(&mut p, &mut q);
        q.copy_from_slice(&p);
    }
    // L'ombre des creux : combien de cubes l'entourent, adouci pour que les marches n'y paraissent pas.
    let mut creux: Vec<f32> = ou.iter().map(|p| (0..8).filter(|k| plein(std::array::from_fn(|a| p[a] - (k >> a & 1)))).count() as f32).collect();
    for _ in 0..3 {
        let c: Vec<f32> = (0..n).map(|v| if voisins[v].is_empty() { creux[v] } else { creux[v] * 0.4 + 0.6 * voisins[v].iter().map(|w| creux[w.0 as usize]).sum::<f32>() / voisins[v].len() as f32 }).collect();
        creux = c;
    }
    let clair: Vec<f32> = creux.iter().map(|c| 1.0 - 0.13 * (c - 4.2).max(0.0)).collect();
    // La direction de chaque face, puis de chaque coin : celle des faces voisines qui la prolongent.
    let normale = |i: usize| {
        let c = quads[i].map(|v| p[v as usize]);
        let m = (c[2] - c[0]).cross(c[3] - c[1]);
        let f = Vec3::from(FACES[faces[i].1].0.map(|v| v as f32));
        let m = if m.length_squared() < 1e-8 { f } else { m.normalize() };
        if m.dot(f) < 0.0 { -m } else { m }
    };
    let directions: Vec<Vec3> = (0..quads.len()).map(normale).collect();
    let mut autour: Vec<Vec<u32>> = vec![Vec::with_capacity(4); n];
    for (i, q) in quads.iter().enumerate() {
        q.iter().for_each(|v| autour[*v as usize].push(i as u32));
    }
    let mut out = Vec::new();
    let mut plates: Vec<(usize, i32, u32, i32, i32, usize)> = Vec::new();
    for (i, q) in quads.iter().enumerate() {
        let (c, f, g) = faces[i];
        let ns = q.map(|v| autour[v as usize].iter().map(|j| directions[*j as usize]).filter(|m| m.dot(directions[i]) > 0.6).fold(Vec3::ZERO, |a, b| a + b).normalize_or(directions[i]));
        let droit = Vec3::from(FACES[f].0.map(|v| v as f32));
        let cl = q.map(|v| clair[v as usize]);
        if q.iter().all(|v| p[*v as usize].distance_squared(depart[*v as usize]) < 1e-6) && ns.iter().all(|m| m.dot(droit) > 0.9999) && cl.iter().all(|x| *x > 0.995) {
            let (b, d) = [(1, 2), (0, 2), (0, 1)][f / 2];
            plates.push((f, c[f / 2], g, c[b], c[d], i));
            continue;
        }
        out.push(Facette { p: q.map(|v| p[v as usize]), n: ns, clair: cl, face: f, groupe: g, case: c });
    }
    // Les surfaces planes, en grands rectangles.
    plates.sort_unstable();
    let mut k = 0;
    while k < plates.len() {
        let (f, couche, g, ..) = plates[k];
        let fin = k + plates[k..].iter().take_while(|x| (x.0, x.1, x.2) == (f, couche, g)).count();
        let mut reste: std::collections::BTreeSet<(i32, i32)> = plates[k..fin].iter().map(|x| (x.3, x.4)).collect();
        while let Some(&(j, i)) = reste.iter().next() {
            let borne = |x: i32| (x.div_euclid(16) + 1) * 16;
            let l = (i..borne(i)).take_while(|x| reste.contains(&(j, *x))).count() as i32;
            let h = (j..borne(j)).take_while(|y| (i..i + l).all(|x| reste.contains(&(*y, x)))).count() as i32;
            for y in j..j + h {
                for x in i..i + l {
                    reste.remove(&(y, x));
                }
            }
            let (b, d) = [(1, 2), (0, 2), (0, 1)][f / 2];
            let (mut mn, mut mx) = ([0; 3], [0; 3]);
            (mn[f / 2], mx[f / 2]) = (couche, couche + 1);
            (mn[b], mx[b]) = (j, j + h);
            (mn[d], mx[d]) = (i, i + l);
            let (a, z) = (Vec3::from(mn.map(|v| v as f32)), Vec3::from(mx.map(|v| v as f32)));
            out.push(Facette { p: FACES[f].1.map(|v| a + Vec3::from(v) * (z - a)), n: [Vec3::from(FACES[f].0.map(|v| v as f32)); 4], clair: [1.0; 4], face: f, groupe: g, case: mn });
        }
        k = fin;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toutes les faces que l'on voit d'un volume d'une seule matiere.
    fn peau(dims: [usize; 3], plein: &dyn Fn(P3) -> bool) -> Vec<Facette> {
        let mut l = Vec::new();
        for x in 0..dims[0] as i32 {
            for y in 0..dims[1] as i32 {
                for z in 0..dims[2] as i32 {
                    for f in 0..6 {
                        if plein([x, y, z]) && !plein(std::array::from_fn(|k| [x, y, z][k] + FACES[f].0[k])) {
                            l.push(([x, y, z], f, 0));
                        }
                    }
                }
            }
        }
        lisser(dims, &l, plein, &|_| false)
    }

    /// Une boite reste une boite : six rectangles, aux coins exacts.
    #[test]
    fn une_boite_reste_droite() {
        let l = peau([12, 12, 12], &|p| (0..3).all(|k| (2..9 - k as i32).contains(&p[k])));
        assert_eq!(l.len(), 6);
        // Une plaque d'un cube d'epaisseur aussi.
        assert_eq!(peau([12, 12, 3], &|p| p[2] == 1 && (1..11).contains(&p[0]) && (1..11).contains(&p[1])).len(), 6);
    }

    /// Une boule est ronde, un disque aussi, et son bord reste vif : aucune marche ne depasse.
    #[test]
    fn un_rond_est_rond() {
        let boule = |p: P3| p.iter().map(|x| (*x as f32 - 9.5).powi(2)).sum::<f32>() < 64.0;
        for f in peau([20, 20, 20], &boule) {
            for (p, n) in f.p.iter().zip(&f.n) {
                let r = *p - 10.0;
                assert!((r.length() - 7.95).abs() < 0.55 && r.normalize().dot(*n) > 0.93, "{p} : {} {}", r.length(), r.normalize().dot(*n));
            }
        }
        let disque = |p: P3| (3..6).contains(&p[2]) && (p[0] as f32 - 9.5).powi(2) + (p[1] as f32 - 9.5).powi(2) < 64.0;
        for f in peau([20, 20, 9], &disque) {
            for (p, n) in f.p.iter().zip(&f.n) {
                assert!((3.0..=6.0).contains(&p.z));
                if f.face < 4 {
                    let r = Vec3::new(p.x - 10.0, p.y - 10.0, 0.0);
                    assert!((r.length() - 7.95).abs() < 0.4 && r.normalize().dot(*n) > 0.95 && n.z.abs() < 0.05, "{p} {n}");
                } else {
                    assert!(n.z.abs() > 0.99);
                }
            }
        }
    }

    /// Un trait de biais, comme le manche d'une epee en pixels : ses deux bords sont droits.
    #[test]
    fn un_trait_de_biais_est_droit() {
        let l = peau([24, 24, 3], &|p| p[2] == 1 && (p[0] - p[1]).abs() <= 1);
        for f in l.iter().filter(|f| f.face < 4) {
            for p in f.p.iter().filter(|p| (4.0..20.0).contains(&p.x) && (4.0..20.0).contains(&p.y)) {
                assert!(((p.x - p.y).abs() - 1.5).abs() < 0.12, "{p}");
            }
        }
    }

    /// Une lame qui se courbe, decalee d'un cube tous les dix-sept, n'a de crans ni au tranchant ni au dos ; sa garde et sa pointe restent.
    #[test]
    fn une_lame_courbe_n_a_pas_de_crans() {
        let lame = |x: i32, y: i32| (0..54).contains(&y) && (8 + y.max(3) / 18..11 + y.max(3) / 18).contains(&x) || (0..2).contains(&y) && (5..14).contains(&x);
        for (x, y) in [(9, 18), (12, 18), (10, 36), (13, 36)] {
            assert!(!vrai(&lame, x, y), "un cran en {x}, {y}");
        }
        for (x, y) in [(5, 0), (14, 2), (8, 2), (11, 2), (10, 54), (13, 54)] {
            assert!(vrai(&lame, x, y), "un coin en {x}, {y}");
        }
    }

    /// Un panneau en relief d'un cube garde son bord ; une pente douce perd ses marches.
    #[test]
    fn un_relief_reste_une_pente_se_lisse() {
        let relief = |x: i32, y: i32| y < 4 || y == 4 && (6..14).contains(&x);
        assert!(vrai(&|x, y| (0..20).contains(&x) && y >= 0 && relief(x, y), 6, 5) && vrai(&|x, y| (0..20).contains(&x) && y >= 0 && relief(x, y), 6, 4));
        let pente = |x: i32, y: i32| (0..40).contains(&x) && y >= 0 && y < 2 + x / 5;
        assert!(!vrai(&pente, 10, 4) && !vrai(&pente, 10, 3) && vrai(&pente, 0, 0));
    }
}
