//! Les tailles d'un cube : dalle, planche, escalier, pente, rondin, tube, arche... Chacune tient dans la case d'un cube et se tourne dans
//! les vingt-quatre sens. Sa matiere se paie a son vrai volume, elle ne touche ses voisines que par ce qu'elle montre a leur face, et
//! l'air passe la ou elle le laisse passer.
//!
//! Dans son sens de depart, une taille est posee sur son dessous, et son plus haut est au fond (-Z), loin de celui qui la pose.
use crate::geometrie::{face_de, tour, tourne_i, FACES};
use std::f64::consts::PI;
use std::sync::LazyLock;

pub struct Taille {
    pub nom: &'static str,
    /// La part de la case qu'elle remplit.
    pub volume: f64,
    /// Ce point (de 0 a 1) est-il dedans ?
    pub dedans: fn(f64, f64, f64) -> bool,
}
/// Le carre de la distance a un axe au milieu.
fn d2(a: f64, b: f64) -> f64 {
    (a - 0.5) * (a - 0.5) + (b - 0.5) * (b - 0.5)
}
const fn t(nom: &'static str, volume: f64, dedans: fn(f64, f64, f64) -> bool) -> Taille {
    Taille { nom, volume, dedans }
}
const E: f64 = 1e-9;

/// Le rang d'une taille ne change jamais : les plans l'ecrivent. Une nouvelle se met a la fin.
pub const TAILLES: [Taille; 34] = [
    t("Cube", 1.0, |_, _, _| true),
    t("Dalle", 0.5, |_, y, _| y < 0.5),
    t("Planche", 0.25, |_, y, _| y < 0.25),
    t("Planche fine", 0.125, |_, y, _| y < 0.125),
    t("Cloison", 0.25, |_, _, z| (z - 0.5).abs() < 0.125),
    t("Escalier", 0.75, |_, y, z| y < 0.5 || z < 0.5),
    t("Angle d'escalier", 0.625, |x, y, z| y < 0.5 || (z < 0.5 && x < 0.5)),
    t("Creux d'escalier", 0.875, |x, y, z| y < 0.5 || z < 0.5 || x < 0.5),
    t("Pente", 0.5, |_, y, z| y + z < 1.0 + E),
    t("Angle de pente", 1.0 / 3.0, |x, y, z| y + z < 1.0 + E && y + x < 1.0 + E),
    t("Creux de pente", 2.0 / 3.0, |x, y, z| y + z < 1.0 + E || y + x < 1.0 + E),
    t("Pente douce, bas", 0.25, |_, y, z| 2.0 * y + z < 1.0 + E),
    t("Pente douce, haut", 0.75, |_, y, z| 2.0 * y + z < 2.0 + E),
    t("Pointe", 1.0 / 6.0, |x, y, z| x + y + z < 1.0 + E),
    t("Coin coupé", 5.0 / 6.0, |x, y, z| x + y + z < 2.0 + E),
    t("Pyramide", 1.0 / 3.0, |x, y, z| (x - 0.5).abs().max((z - 0.5).abs()) < (1.0 - y) / 2.0 + E),
    t("Poteau", 0.25, |x, _, z| (x - 0.5).abs().max((z - 0.5).abs()) < 0.25),
    t("Barre", 0.0625, |x, _, z| (x - 0.5).abs().max((z - 0.5).abs()) < 0.125),
    t("Tasseau", 0.25, |_, y, z| y < 0.5 && z < 0.5),
    t("Baguette", 0.0625, |_, y, z| y < 0.25 && z < 0.25),
    t("Petit cube", 0.125, |x, y, z| x < 0.5 && y < 0.5 && z < 0.5),
    t("Rondin", PI / 4.0, |x, _, z| d2(x, z) < 0.25),
    t("Rond", PI / 16.0, |x, _, z| d2(x, z) < 0.0625),
    t("Tube", 3.0 * PI / 16.0, |x, _, z| (0.0625..0.25).contains(&d2(x, z))),
    t("Demi-rondin", PI / 8.0, |_, y, z| y * y + (z - 0.5) * (z - 0.5) < 0.25),
    t("Quart de rond", PI / 4.0, |_, y, z| y * y + z * z < 1.0),
    t("Congé", 1.0 - PI / 4.0, |_, y, z| (1.0 - y) * (1.0 - y) + (1.0 - z) * (1.0 - z) > 1.0),
    t("Arche", 1.0 - PI * 0.0703125, |_, y, z| y * y + (z - 0.5) * (z - 0.5) > 0.140625),
    t("Cône", PI / 12.0, |x, y, z| d2(x, z) < (1.0 - y) * (1.0 - y) / 4.0),
    t("Boule", PI / 6.0, |x, y, z| d2(x, z) + (y - 0.5) * (y - 0.5) < 0.25),
    t("Dôme", PI / 12.0, |x, y, z| d2(x, z) + y * y < 0.25),
    t("Coin arrondi", PI / 6.0, |x, y, z| x * x + y * y + z * z < 1.0),
    t("Croisillon", 0.21875, |x, y, z| [x, y, z].iter().filter(|v| (**v - 0.5).abs() < 0.25).count() == 3 || (y - 0.5).abs() < 0.125 && (z - 0.5).abs() < 0.125 || (y - 0.5).abs() < 0.125 && (x - 0.5).abs() < 0.125 || (x - 0.5).abs() < 0.125 && (z - 0.5).abs() < 0.125),
    t("Marches", 0.625, |_, y, z| (y * 4.0).floor() + (z * 4.0).floor() < 4.0),
];
pub const CUBE: u8 = 0;

/// Le grain ou l'on compare les tailles : huit points par cote. Une couche (y) par nombre, un bit par (x + 8 z).
const G: usize = 8;
type Masque = [u64; G];

struct Table {
    /// Pour chaque taille et chaque sens : ses points, et ce qu'elle montre a chacune des six faces.
    masques: Vec<[Masque; 24]>,
    faces: Vec<[[u64; 6]; 24]>,
    /// Le premier sens qui donne la meme forme.
    vrais: Vec<[u8; 24]>,
    /// L'aire qu'elle montre a l'air au-dedans de sa case (en faces de cube), et si son creux est d'un seul tenant.
    aires: Vec<f64>,
    aerees: Vec<bool>,
}
fn plein(m: &Masque, p: [usize; 3]) -> bool {
    m[p[1]] >> (p[0] + G * p[2]) & 1 == 1
}
/// Les points que montre ce masque sur la face `f` : dans l'ordre des deux autres axes.
fn face(m: &Masque, f: usize) -> u64 {
    let (a, (b, c)) = (f / 2, [(1, 2), (0, 2), (0, 1)][f / 2]);
    let mut v = 0;
    for k in 0..G * G {
        let mut p = [0; 3];
        (p[a], p[b], p[c]) = (if f % 2 == 0 { G - 1 } else { 0 }, k % G, k / G);
        v |= (plein(m, p) as u64) << k;
    }
    v
}
static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let mut l = Table { masques: Vec::new(), faces: Vec::new(), vrais: Vec::new(), aires: Vec::new(), aerees: Vec::new() };
    for t in &TAILLES {
        let m: [Masque; 24] = std::array::from_fn(|k| {
            let r = tour(k as u8);
            let mut m = [0; G];
            for i in 0..G * G * G {
                let p = [i % G, i / (G * G), i / G % G];
                // Le point d'ou il vient, avant qu'on ne la tourne.
                let v = p.map(|x| (x as f64 + 0.5) / G as f64 - 0.5);
                let d = [0, 1, 2].map(|c| (0..3).map(|a| r[a][c] as f64 * v[a]).sum::<f64>() + 0.5);
                m[p[1]] |= ((t.dedans)(d[0], d[1], d[2]) as u64) << (p[0] + G * p[2]);
            }
            m
        });
        l.vrais.push(std::array::from_fn(|k| (0..=k).find(|j| m[*j] == m[k]).unwrap() as u8));
        l.faces.push(std::array::from_fn(|k| std::array::from_fn(|f| face(&m[k], f))));
        let (mut aire, mut creux, mut vus) = (0, 0, vec![false; G * G * G]);
        for i in 0..G * G * G {
            let p = [i % G, i / (G * G), i / G % G];
            for a in 0..3 {
                let mut q = p;
                q[a] += 1;
                aire += (q[a] < G && plein(&m[0], p) != plein(&m[0], q)) as usize;
            }
            if plein(&m[0], p) || vus[i] {
                continue;
            }
            creux += 1;
            let mut pile = vec![p];
            while let Some(p) = pile.pop() {
                if std::mem::replace(&mut vus[p[0] + G * p[2] + G * G * p[1]], true) {
                    continue;
                }
                for f in FACES {
                    let q: [i32; 3] = std::array::from_fn(|a| p[a] as i32 + f[a]);
                    if q.iter().all(|x| (0..G as i32).contains(x)) && !plein(&m[0], q.map(|x| x as usize)) {
                        pile.push(q.map(|x| x as usize));
                    }
                }
            }
        }
        l.aires.push(aire as f64 / (G * G) as f64);
        l.aerees.push(creux == 1);
        l.masques.push(m);
    }
    l
});

/// Une taille et son sens, tels qu'on les compare : deux sens qui donnent la meme forme ont le meme numero.
pub fn vraie((t, s): (u8, u8)) -> (u8, u8) {
    (t, TABLE.vrais[t as usize][s as usize % 24])
}
/// Les sens qui changent vraiment cette taille.
pub fn sens(t: u8) -> Vec<u8> {
    let v = &TABLE.vrais[t as usize];
    (0..24).filter(|k| v[*k as usize] == *k).collect()
}
/// Ce qu'une taille montre a une face : un bit par point, huit sur huit.
pub fn montre((t, s): (u8, u8), f: usize) -> u64 {
    TABLE.faces[t as usize][s as usize % 24][f]
}
/// La part d'une face par ou deux voisines se touchent (`f` : de la premiere vers la seconde).
pub fn touche(a: (u8, u8), f: usize, b: (u8, u8)) -> f64 {
    (montre(a, f) & montre(b, f ^ 1)).count_ones() as f64 / 64.0
}
/// L'air passe-t-il d'une case a l'autre par cette face ? (Une case vide : None.)
pub fn passe(a: Option<(u8, u8)>, f: usize, b: Option<(u8, u8)>) -> bool {
    let m = |x: Option<(u8, u8)>, f: usize| x.map_or(0, |x| montre(x, f));
    m(a, f) | m(b, f ^ 1) != u64::MAX
}
/// Ce point de sa case (de 0 a 1) est-il dans cette taille, ainsi tournee ?
pub fn dedans((t, s): (u8, u8), p: [f64; 3]) -> bool {
    let r = tour(s);
    let d = [0, 1, 2].map(|c| (0..3).map(|a| r[a][c] as f64 * (p[a] - 0.5)).sum::<f64>() + 0.5);
    t == CUBE || (TAILLES[t as usize].dedans)(d[0], d[1], d[2])
}
/// L'air entre-t-il dans cette case ? Pas dans un cube, ni la ou la matiere coupe la case en deux : un mur de rondins est etanche. Un tube,
/// lui, laisse passer dans sa longueur.
pub fn aeree(t: u8) -> bool {
    TABLE.aerees[t as usize] || TAILLES[t as usize].nom == "Tube"
}
/// L'aire que montre cette taille au-dedans de sa case, en faces de cube.
pub fn aire(t: u8) -> f64 {
    // Les biais et les ronds s'y comptent en marches : leur vraie peau est plus courte.
    TABLE.aires[t as usize] * if matches!(t, 8..=15 | 21..=31) { 0.75 } else { 1.0 }
}

/// Le sens d'une taille que l'on tourne encore : de l'orientation `k` de `geometrie::tour`.
pub fn tournee((t, s): (u8, u8), k: u8) -> (u8, u8) {
    apres((t, s), |f| face_de(tourne_i(&tour(k), FACES[f])))
}
/// Le meme, dans un miroir en travers de l'axe `a`.
pub fn miroir((t, s): (u8, u8), a: usize) -> (u8, u8) {
    let m = &TABLE.masques[t as usize];
    let vu: Masque = std::array::from_fn(|y| {
        (0..G * G).fold(0, |v, i| {
            let mut p = [i % G, y, i / G];
            p[a] = G - 1 - p[a];
            v | (plein(&m[s as usize % 24], p) as u64) << i
        })
    });
    (t, m.iter().position(|x| *x == vu).unwrap_or(s as usize) as u8)
}
/// Le sens d'une taille dont chaque face `f` va en `ou(f)`.
pub fn apres((t, s): (u8, u8), ou: impl Fn(usize) -> usize) -> (u8, u8) {
    if t == CUBE {
        return (t, 0);
    }
    let r = tour(s);
    let but = [0, 2, 4].map(|f| ou(face_de(tourne_i(&r, FACES[f]))));
    let k = (0..24).find(|k| { let r = tour(*k); [0, 2, 4].iter().zip(but).all(|(f, b)| face_de(tourne_i(&r, FACES[*f])) == b) }).unwrap_or(s);
    vraie((t, k))
}
/// Le sens ou le dessous de la taille va vers `bas`, et son fond vers `fond` (deux faces en travers l'une de l'autre).
pub fn pose(t: u8, bas: usize, fond: usize) -> (u8, u8) {
    let k = (0..24).find(|k| { let r = tour(*k); face_de(tourne_i(&r, FACES[3])) == bas && face_de(tourne_i(&r, FACES[5])) == fond }).unwrap_or(0);
    vraie((t, k))
}

/// Une taille agrandie `n` fois : ce que devient chacune des `n`³ cases (x + n z + n² y) ; None : de l'air.
pub fn agrandie((t, s): (u8, u8), n: usize) -> Vec<Option<(u8, u8)>> {
    if t == CUBE || n <= 1 {
        return vec![Some((t, s)); n.max(1).pow(3)];
    }
    let r = tour(s);
    (0..n * n * n).map(|i| {
        let p = [i % n, i / (n * n), i / n % n];
        let m: Masque = std::array::from_fn(|y| (0..G * G).fold(0, |v, j| {
            let c = [j % G, y, j / G];
            let q: [f64; 3] = std::array::from_fn(|a| (p[a] as f64 + (c[a] as f64 + 0.5) / G as f64) / n as f64 - 0.5);
            let d = [0, 1, 2].map(|c| (0..3).map(|a| r[a][c] as f64 * q[a]).sum::<f64>() + 0.5);
            v | ((TAILLES[t as usize].dedans)(d[0], d[1], d[2]) as u64) << j
        }));
        let n = m.iter().map(|x| x.count_ones()).sum::<u32>() as usize;
        match n {
            0 => None,
            512 => Some((CUBE, 0)),
            // La taille qui lui ressemble le plus, ou un cube, ou rien.
            _ => {
                let ecart = |x: &Masque| (0..G).map(|y| (x[y] ^ m[y]).count_ones() as usize).sum::<usize>();
                let mut mieux = (n.min(512 - n), if n >= 256 { Some((CUBE, 0)) } else { None });
                for (t, l) in TABLE.masques.iter().enumerate().skip(1) {
                    for (s, x) in l.iter().enumerate() {
                        let e = ecart(x);
                        if e < mieux.0 {
                            mieux = (e, Some((t as u8, s as u8)));
                        }
                    }
                }
                mieux.1
            }
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_volume_est_le_vrai() {
        // Compte sur un grain fin : quarante-huit points par cote.
        for t in &TAILLES {
            let n = 48;
            let c = |k: usize| (k as f64 + 0.5) / n as f64;
            let v = (0..n * n * n).filter(|i| (t.dedans)(c(i % n), c(i / n / n), c(i / n % n))).count() as f64 / (n * n * n) as f64;
            assert!((v - t.volume).abs() < 0.013, "{} : {v} au lieu de {}", t.nom, t.volume);
        }
    }

    #[test]
    fn chaque_taille_a_ses_sens() {
        for (n, l) in [("Cube", 1), ("Dalle", 6), ("Cloison", 3), ("Escalier", 12), ("Pente", 12), ("Angle de pente", 24), ("Pointe", 8), ("Rondin", 3), ("Tube", 3), ("Boule", 1), ("Cône", 6), ("Pente douce, bas", 24)] {
            let t = TAILLES.iter().position(|t| t.nom == n).unwrap() as u8;
            assert_eq!(sens(t).len(), l, "{n}");
        }
        for t in 0..TAILLES.len() as u8 {
            for s in sens(t) {
                // Quatre quarts de tour, ou deux miroirs, ramenent au depart.
                let q = (0..4).fold((t, s), |x, _| tournee(x, 1));
                assert_eq!(q, (t, s));
                for a in 0..3 {
                    assert_eq!(miroir(miroir((t, s), a), a), (t, s), "{}", TAILLES[t as usize].nom);
                }
            }
        }
    }

    #[test]
    fn une_dalle_ne_touche_que_ce_qu_elle_montre() {
        let (dessous, dessus) = (pose(1, 3, 5), pose(1, 2, 5));
        // Cote a cote ; l'une en bas et l'autre en haut ; l'une sur l'autre.
        assert_eq!(touche(dessous, 0, dessous), 0.5);
        assert_eq!(touche(dessous, 0, dessus), 0.0);
        assert_eq!((touche(dessous, 2, (0, 0)), touche(dessous, 3, (0, 0))), (0.0, 1.0));
        // L'air passe au-dessus d'elle, mais pas au travers.
        assert!(passe(Some(dessous), 0, None) && passe(None, 3, Some(dessous)) && !passe(Some(dessous), 3, None));
        // Un tube laisse passer dans sa longueur, une cloison coupe sa case en deux.
        assert!(passe(Some((23, 0)), 2, Some((23, 0))) && aeree(23) && !aeree(4) && !aeree(0));
    }

    #[test]
    fn une_pente_agrandie_reste_une_pente() {
        for n in [2, 3, 4] {
            let l = agrandie((8, 0), n);
            for (i, x) in l.iter().enumerate() {
                let (y, z) = (i / n / n, i / n % n);
                let voulu = match (y + z + 1).cmp(&n) { std::cmp::Ordering::Less => Some((0, 0)), std::cmp::Ordering::Equal => Some((8, 0)), _ => None };
                assert_eq!(*x, voulu, "{n} : {y} {z}");
            }
        }
        // Une planche agrandie quatre fois : une couche de cubes. Deux fois : une couche de dalles.
        assert_eq!(agrandie((2, 0), 4).iter().filter(|x| **x == Some((0, 0))).count(), 16);
        assert!(agrandie((2, 0), 2)[..4].iter().all(|x| *x == Some((1, 0))) && agrandie((2, 0), 2)[4..].iter().all(|x| x.is_none()));
    }
}
