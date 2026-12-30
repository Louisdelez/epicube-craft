//! Vecteurs, orientations des pieces posees, et le plan qui passe au mieux par des points.
pub type V3 = [f64; 3];
pub type P3 = [i32; 3];
/// Une orientation : les images des trois axes, en lignes.
pub type Tour = [[i32; 3]; 3];

/// Les six faces d'un cube, dans l'ordre du jeu : +X, -X, +Y, -Y, +Z, -Z.
pub const FACES: [P3; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

#[inline]
pub fn face_de(d: P3) -> usize {
    FACES.iter().position(|f| *f == d).unwrap_or(0)
}

#[inline]
pub fn plus(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
pub fn moins(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
pub fn fois(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
#[inline]
pub fn scalaire(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
pub fn vectoriel(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline]
pub fn norme(a: V3) -> f64 {
    scalaire(a, a).sqrt()
}
#[inline]
pub fn unite(a: V3) -> V3 {
    let n = norme(a);
    if n > 1e-12 { fois(a, 1.0 / n) } else { [0.0; 3] }
}
#[inline]
pub fn axe(k: usize) -> V3 {
    let mut v = [0.0; 3];
    v[k] = 1.0;
    v
}

#[inline]
pub fn ajoute(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Les vingt-quatre orientations : la face que montre le +Y de la piece (dans l'ordre de `FACES`, le +Y d'abord), puis
/// quatre quarts de tour autour.
#[inline]
pub fn tour(k: u8) -> Tour {
    const HAUTS: [P3; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
    let k = (k % 24) as usize;
    let y = HAUTS[k / 4];
    // Un premier axe perpendiculaire, tourne ensuite autour de y.
    let mut x = if y[0] != 0 { [0, 0, 1] } else { [1, 0, 0] };
    let croix = |a: P3, b: P3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    for _ in 0..k % 4 {
        x = croix(y, x);
    }
    let z = croix(x, y);
    // Les colonnes sont les images de x, y, z.
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// Le milieu d'un bloc de la grille (m), a l'echelle du moment (`plan::pave`).
#[inline]
pub fn au_milieu(p: impl std::borrow::Borrow<P3>) -> V3 {
    let c = crate::plan::pave();
    p.borrow().map(|x| (x as f64 + 0.5) * c)
}
/// Le bloc de la grille ou tombe ce point (m).
#[inline]
pub fn bloc_en(p: V3) -> P3 {
    let c = crate::plan::pave();
    p.map(|x| (x / c).floor() as i32)
}

#[inline]
pub fn tourne(t: &Tour, v: V3) -> V3 {
    [0, 1, 2].map(|i| t[i][0] as f64 * v[0] + t[i][1] as f64 * v[1] + t[i][2] as f64 * v[2])
}
#[inline]
pub fn tourne_i(t: &Tour, v: P3) -> P3 {
    [0, 1, 2].map(|i| t[i][0] * v[0] + t[i][1] * v[1] + t[i][2] * v[2])
}
/// L'orientation inverse (la transposee).
#[inline]
pub fn inverse(t: &Tour) -> Tour {
    [0, 1, 2].map(|i| [t[0][i], t[1][i], t[2][i]])
}

/// L'orientation qui suit d'abord `a`, puis un quart de tour autour de l'axe `k` du monde.
#[inline]
pub fn quart(a: u8, k: usize) -> u8 {
    let q: Tour = match k {
        0 => [[1, 0, 0], [0, 0, -1], [0, 1, 0]],
        1 => [[0, 0, 1], [0, 1, 0], [-1, 0, 0]],
        _ => [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
    };
    let t = tour(a);
    let c: Tour = [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|m| q[i][m] * t[m][j]).sum()));
    (0..24).find(|k| tour(*k) == c).unwrap_or(0)
}

/// Tourne `v` d'un angle autour de l'axe unite `u`.
#[inline]
pub fn pivote(v: V3, u: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    plus(plus(fois(v, c), fois(vectoriel(u, v), s)), fois(u, scalaire(u, v) * (1.0 - c)))
}

/// La normale du plan qui passe au mieux par ces points (la direction ou ils s'etalent le moins).
#[inline]
pub fn normale(points: &[V3]) -> V3 {
    let n = points.len().max(1) as f64;
    let c = fois(points.iter().fold([0.0; 3], |a, p| plus(a, *p)), 1.0 / n);
    let mut m = [[0.0; 3]; 3];
    for p in points {
        let d = moins(*p, c);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += d[i] * d[j];
            }
        }
    }
    // Jacobi : la matrice se diagonalise par des rotations.
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0f64]];
    for _ in 0..12 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if m[p][q].abs() < 1e-12 {
                continue;
            }
            let a = 0.5 * (2.0 * m[p][q]).atan2(m[q][q] - m[p][p]);
            let (s, c) = a.sin_cos();
            for k in 0..3 {
                let (x, y) = (m[k][p], m[k][q]);
                (m[k][p], m[k][q]) = (c * x - s * y, s * x + c * y);
            }
            for k in 0..3 {
                let (x, y) = (m[p][k], m[q][k]);
                (m[p][k], m[q][k]) = (c * x - s * y, s * x + c * y);
            }
            for l in &mut v {
                let (x, y) = (l[p], l[q]);
                (l[p], l[q]) = (c * x - s * y, s * x + c * y);
            }
        }
    }
    let k = (0..3).min_by(|a, b| m[*a][*a].total_cmp(&m[*b][*b])).unwrap();
    unite([v[0][k], v[1][k], v[2][k]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vingt_quatre_orientations_differentes() {
        let mut vues = Vec::new();
        for k in 0..24 {
            let t = tour(k);
            let det = t[0][0] * (t[1][1] * t[2][2] - t[1][2] * t[2][1]) - t[0][1] * (t[1][0] * t[2][2] - t[1][2] * t[2][0]) + t[0][2] * (t[1][0] * t[2][1] - t[1][1] * t[2][0]);
            assert_eq!(det, 1, "{k} : pas de miroir");
            assert!(!vues.contains(&t));
            assert_eq!(tourne_i(&inverse(&t), tourne_i(&t, [1, 2, 3])), [1, 2, 3]);
            for a in 0..3 {
                assert_eq!((0..4).fold(k, |r, _| quart(r, a)), k, "quatre quarts font un tour");
            }
            vues.push(t);
        }
        assert_eq!(tour(0), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    }

    #[test]
    fn la_normale_d_une_pente() {
        let p: Vec<V3> = (0..6).flat_map(|i| (0..6).map(move |z| [i as f64, i as f64, z as f64])).collect();
        let n = normale(&p);
        assert!((n[0].abs() - 0.7071).abs() < 1e-3 && (n[0] + n[1]).abs() < 1e-6 && n[2].abs() < 1e-6, "{n:?}");
    }
}
