// planete-prep coins : cherche comment tourner le cube de la Terre pour que ses huit coins tombent en pleine mer, loin de
// toute terre, et que ses aretes et ses cases les plus deformees touchent le moins de terres possible (lot S1). Avec
// `verifie`, controle la rotation figee dans `globe.rs`.

use crate::planete::globe;
use crate::Dossiers;
use glam::{DMat3, DQuat, DVec3};
use planete_recette::{nom, Tuile};
use rayon::prelude::*;

/// Points par degre du masque.
const N: usize = 10;
const L: usize = 360 * N;
const H: usize = 180 * N;

/// 1 : de la terre a moins d'un dixieme de degre, 0 : la mer seule. Du nord au sud, depuis 180 deg O.
fn masque(d: &Dossiers) -> Result<Vec<u8>, String> {
    let f = d.travail.join("masque-terre.bin");
    if let Ok(b) = std::fs::read(&f) {
        if b.len() == L * H {
            return Ok(b);
        }
    }
    let cases: Vec<(usize, Vec<u8>)> = (0..180 * 360usize)
        .into_par_iter()
        .map(|k| {
            let (la, lo) = (89 - (k / 360) as i32, (k % 360) as i32 - 180);
            let t = Tuile::ouvrir(&d.recette.join("eau").join(nom(la, lo))).map_err(|e| format!("{} : {e}", nom(la, lo)))?;
            let mut v = vec![0u8; N * N];
            for by in 0..t.hauteur.div_ceil(t.bloc) {
                for bx in 0..t.colonnes() {
                    let b = t.bloc::<u32>(bx, by).map_err(|e| e.to_string())?;
                    let (l, _) = t.taille(bx, by);
                    for (i, e) in b.iter().enumerate() {
                        if *e != 1 {
                            let (x, y) = (bx * t.bloc + i % l, by * t.bloc + i / l);
                            v[y * N / t.hauteur * N + x * N / t.largeur] = 1;
                        }
                    }
                }
            }
            Ok((k, v))
        })
        .collect::<Result<_, String>>()?;
    let mut m = vec![0u8; L * H];
    for (k, v) in cases {
        for (i, e) in v.iter().enumerate() {
            m[(k / 360 * N + i / N) * L + k % 360 * N + i % N] = *e;
        }
    }
    std::fs::write(&f, &m).map_err(|e| e.to_string())?;
    Ok(m)
}

fn dir(k: usize) -> DVec3 {
    globe::direction_latlon(90.0 - (k / L) as f64 / N as f64 - 0.5 / N as f64, (k % L) as f64 / N as f64 - 180.0 + 0.5 / N as f64)
}
fn case(d: DVec3) -> usize {
    let (la, lo) = globe::latlon(d);
    let (x, y) = (((lo + 180.0) * N as f64) as usize % L, (((90.0 - la) * N as f64) as usize).min(H - 1));
    y * L + x
}

/// La distance de chaque case a la terre la plus proche, en km : chaque case prend la meilleure terre de ses voisines, en
/// quelques passages dans les deux sens.
fn distances(m: &[u8]) -> Vec<f32> {
    let dirs: Vec<DVec3> = (0..L * H).into_par_iter().map(dir).collect();
    let mut pres: Vec<u32> = m.iter().enumerate().map(|(k, t)| if *t == 1 { k as u32 } else { u32::MAX }).collect();
    let mieux = |pres: &mut Vec<u32>, k: usize, v: usize| {
        let q = pres[v];
        if q != u32::MAX && (pres[k] == u32::MAX || dirs[k].dot(dirs[q as usize]) > dirs[k].dot(dirs[pres[k] as usize])) {
            pres[k] = q;
        }
    };
    for _ in 0..3 {
        for y in 0..H {
            for x in (0..2 * L).chain((0..2 * L).rev()) {
                let k = y * L + x % L;
                mieux(&mut pres, k, y * L + (x + 1) % L);
                mieux(&mut pres, k, y * L + (x + L - 1) % L);
                if y > 0 {
                    (0..3).for_each(|i| mieux(&mut pres, k, (y - 1) * L + (x + L + i - 1) % L));
                }
            }
        }
        for y in (0..H - 1).rev() {
            for x in 0..L {
                (0..3).for_each(|i| mieux(&mut pres, y * L + x, (y + 1) * L + (x + L + i - 1) % L));
            }
        }
    }
    (0..L * H).map(|k| (dirs[k].dot(dirs[pres[k] as usize]).clamp(-1.0, 1.0).acos() * 6371.0) as f32).collect()
}

/// Des lieux ou l'on ira : aucune arete ne doit y passer.
const LIEUX: [(&str, f64, f64); 18] = [
    ("Cervin", 45.976, 7.659),
    ("Geneve", 46.204, 6.143),
    ("Zurich", 47.377, 8.541),
    ("Paris", 48.857, 2.352),
    ("Fuji", 35.361, 138.728),
    ("Tokyo", 35.681, 139.767),
    ("Kyoto", 35.012, 135.768),
    ("Everest", 27.988, 86.925),
    ("Grand Canyon", 36.107, -112.113),
    ("Yellowstone", 44.6, -110.5),
    ("New York", 40.713, -74.006),
    ("San Francisco", 37.775, -122.419),
    ("Denali", 63.069, -151.007),
    ("Le Caire", 29.977, 31.133),
    ("Kilimandjaro", -3.076, 37.353),
    ("Rio", -22.952, -43.21),
    ("Aconcagua", -32.653, -70.011),
    ("Uluru", -25.344, 131.037),
];

/// La distance d'un lieu a l'arete la plus proche, en km.
fn arete(r: DMat3, la: f64, lo: f64) -> f64 {
    let a = (r.transpose() * globe::direction_latlon(la, lo)).abs();
    // Une arete est dans le plan ou deux coordonnees sont egales, les deux plus grandes.
    let mut v = [a.x, a.y, a.z];
    v.sort_by(f64::total_cmp);
    ((v[2] - v[1]) * std::f64::consts::FRAC_1_SQRT_2).asin() * 6371.0
}

struct Note {
    coin: f64,
    aretes: f64,
    /// La part des terres dans les cases tres deformees (a moins de 1 500 km d'un coin).
    tordu: f64,
    /// Les lieux trop pres d'une arete.
    lieux: f64,
}

fn coins_de(r: DMat3) -> [DVec3; 8] {
    std::array::from_fn(|k| r * DVec3::new(if k & 1 == 0 { 1.0 } else { -1.0 }, if k & 2 == 0 { 1.0 } else { -1.0 }, if k & 4 == 0 { 1.0 } else { -1.0 }).normalize())
}

fn noter(r: DMat3, m: &[u8], dist: &[f32], seuil: f64) -> Option<Note> {
    let mut coin = f64::MAX;
    for c in coins_de(r) {
        coin = coin.min(dist[case(c)] as f64);
        if coin < seuil {
            return None;
        }
    }
    let (mut n, mut t) = (0, 0);
    for axe in 0..3 {
        for s in 0..4 {
            for k in 0..200 {
                let a = libm::tan(((k as f64 + 0.5) / 100.0 - 1.0) * std::f64::consts::FRAC_PI_4);
                let (p, q) = (if s & 1 == 0 { 1.0 } else { -1.0 }, if s & 2 == 0 { 1.0 } else { -1.0 });
                let v = [DVec3::new(a, p, q), DVec3::new(p, a, q), DVec3::new(p, q, a)][axe];
                n += 1;
                t += m[case(r * v.normalize())] as usize;
            }
        }
    }
    // Autour de chaque coin, des anneaux jusqu'a 1 500 km, les plus proches comptant davantage.
    let (mut poids, mut terre) = (0.0, 0.0);
    for c in coins_de(r) {
        let u = c.any_orthonormal_vector();
        let v = c.cross(u);
        for a in 1..=6 {
            let ang = a as f64 * 250.0 / 6371.0;
            for k in 0..24 {
                let (si, co) = (k as f64 / 24.0 * std::f64::consts::TAU).sin_cos();
                let p = 1.0 / a as f64;
                poids += p;
                terre += p * m[case((c * ang.cos() + (u * co + v * si) * ang.sin()).normalize())] as f64;
            }
        }
    }
    Some(Note { coin, aretes: t as f64 / n as f64, tordu: terre / poids, lieux: LIEUX.iter().map(|l| (1.0 - arete(r, l.1, l.2) / 400.0).max(0.0)).sum() })
}

fn total(n: &Note) -> f64 {
    n.aretes + n.tordu + n.lieux * 0.5
}

/// La terre la plus proche d'un point, au point de grille pres (30 m), a `max` km au plus.
fn terre_pres(d: &Dossiers, c: DVec3, max: f64) -> Result<Option<f64>, String> {
    let (la, lo) = globe::latlon(c);
    let dl = max / 111.0 + 0.1;
    let dm = (dl / (la.abs() + dl).min(89.9).to_radians().cos()).min(180.0);
    let tuiles: Vec<(i32, i32)> = ((la - dl).floor() as i32..=(la + dl).floor() as i32)
        .flat_map(|a| ((lo - dm).floor() as i32..=(lo + dm).floor() as i32).map(move |b| (a, (b + 180).rem_euclid(360) - 180)))
        .collect();
    let v: Vec<Option<f64>> = tuiles
        .par_iter()
        .map(|&(a, b)| {
            let t = Tuile::ouvrir(&d.recette.join("eau").join(nom(a, b))).map_err(|e| e.to_string())?;
            let mut pire: Option<f64> = None;
            for (i, e) in t.tout::<u32>().map_err(|e| e.to_string())?.iter().enumerate() {
                if *e != 1 {
                    let (x, y) = (i % t.largeur, i / t.largeur);
                    let p = globe::direction_latlon(a as f64 + 1.0 - y as f64 / t.hauteur as f64, b as f64 + x as f64 / t.largeur as f64);
                    let km = p.dot(c).clamp(-1.0, 1.0).acos() * 6371.0;
                    if pire.is_none_or(|q| km < q) {
                        pire = Some(km);
                    }
                }
            }
            Ok(pire)
        })
        .collect::<Result<_, String>>()?;
    Ok(v.into_iter().flatten().min_by(f64::total_cmp))
}

fn montrer(d: &Dossiers, r: DMat3) -> Result<(), String> {
    for c in coins_de(r) {
        let (la, lo) = globe::latlon(c);
        match terre_pres(d, c, 400.0)? {
            Some(k) => println!("  coin {la:8.3} {lo:9.3} : la terre la plus proche est a {k:.0} km"),
            None => println!("  coin {la:8.3} {lo:9.3} : aucune terre a 400 km"),
        }
    }
    for (n, la, lo) in LIEUX {
        println!("  {n:14} : l'arete la plus proche est a {:.0} km", arete(r, la, lo));
    }
    Ok(())
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    if args.first().is_some_and(|a| a == "verifie") {
        return montrer(d, globe::ROTATION);
    }
    let m = masque(d)?;
    println!("terres : {:.1} % des cases", m.iter().map(|v| *v as usize).sum::<usize>() as f64 / m.len() as f64 * 100.0);
    let dist = distances(&m);
    // Des rotations au hasard, toujours les memes ; puis chacune des meilleures s'ameliore par petits pas.
    let tirage = |k: u64, s: u64| {
        let mut n = k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ s.wrapping_mul(0xd1b5_4a32_d192_ed03);
        n = (n ^ n >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ n >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((n ^ n >> 31) >> 11) as f64 / (1u64 << 53) as f64
    };
    let seuil = 150.0;
    let mut bons: Vec<(f64, DQuat)> = (0..4_000_000u64)
        .into_par_iter()
        .filter_map(|k| {
            let (a, b, c) = (tirage(k, 1), tirage(k, 2) * std::f64::consts::TAU, tirage(k, 3) * std::f64::consts::TAU);
            let q = DQuat::from_xyzw((1.0 - a).sqrt() * b.sin(), (1.0 - a).sqrt() * b.cos(), a.sqrt() * c.sin(), a.sqrt() * c.cos());
            noter(DMat3::from_quat(q), &m, &dist, seuil).map(|n| (total(&n), q))
        })
        .collect();
    println!("{} rotations ont leurs huit coins a plus de {seuil} km de toute terre", bons.len());
    bons.sort_by(|a, b| a.0.total_cmp(&b.0));
    bons.truncate(200);
    let fins: Vec<(f64, DQuat)> = bons
        .into_par_iter()
        .enumerate()
        .map(|(i, (mut n, mut q))| {
            let mut pas = 0.05;
            for k in 0..3000u64 {
                let g = |s| tirage(k + 10_000_000 + i as u64 * 100_000, s) - 0.5;
                let essai = (DQuat::from_scaled_axis(DVec3::new(g(1), g(2), g(3)) * pas) * q).normalize();
                match noter(DMat3::from_quat(essai), &m, &dist, seuil) {
                    Some(e) if total(&e) < n => (n, q) = (total(&e), essai),
                    _ => pas = (pas * 0.998).max(0.002),
                }
            }
            (n, q)
        })
        .collect();
    let (_, q) = fins.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).ok_or("aucune rotation ne convient")?;
    let r = DMat3::from_quat(q);
    let n = noter(r, &m, &dist, seuil).unwrap();
    println!("la meilleure : coins a {:.0} km, {:.1} % des aretes sur terre, {:.1} % de terre pres des coins", n.coin, n.aretes * 100.0, n.tordu * 100.0);
    println!("ROTATION : {:?}", r.to_cols_array());
    montrer(d, r)
}
