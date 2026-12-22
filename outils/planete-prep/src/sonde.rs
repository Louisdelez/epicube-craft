// planete-prep sonde lat lon [lat lon ...] : les valeurs brutes du relief autour d'un point (pour comprendre une source).

use crate::tiff::{reels, Tiff};
use crate::Dossiers;

pub const GEDTM30: &str = "gedtm30/v1.2/gedtm_rf_m_30m_s_20060101_20151231_go_epsg.4326.3855_v1.2.tif";

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let t = Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?;
    let im = &t.images[0];
    println!("{} x {}, origine {:?}, pas {:?}, point {}", im.largeur, im.hauteur, im.origine, im.pas, im.point);
    let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    for p in v.chunks_exact(2) {
        let (i, j) = (((p[1] + 180.0) * 3600.0).round() as usize + 4, ((85.0 - p[0]) * 3600.0).round() as usize + 4);
        let (tx, ty) = (i / im.tl, j / im.th);
        let b = reels(&t.tuile(0, tx, ty)?);
        let (x, y) = (i % im.tl, j % im.th);
        let nombre = b.iter().filter(|v| v.is_finite() && v.abs() < 1e30).count();
        let (mut mn, mut mx) = (f32::MAX, f32::MIN);
        for &q in b.iter().filter(|v| v.abs() < 1e30) {
            mn = mn.min(q);
            mx = mx.max(q);
        }
        let entiers = b.iter().filter(|v| v.fract() == 0.0).count();
        println!("{} {} : {} ; tuile {tx},{ty} : {nombre} valeurs sur {}, de {mn} a {mx}, {entiers} entieres", p[0], p[1], b[y * im.tl + x], b.len());
        for dy in [-1i64, 0, 1] {
            let l: Vec<String> = (-3i64..=3)
                .filter_map(|dx| b.get(((y as i64 + dy) * im.tl as i64 + x as i64 + dx) as usize).map(|v| format!("{v}")))
                .collect();
            println!("   {}", l.join(" "));
        }
    }
    Ok(())
}

/// GEDTM30 (apercu a 16 secondes) contre GEBCO, case de 1 degre par case de 1 degre : ou le relief nu se trompe-t-il ?
pub fn compare(d: &Dossiers) -> Result<(), String> {
    use rayon::prelude::*;
    let t = Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?;
    let g = crate::gebco::Gebco::ouvrir(&d.travail)?;
    let n = 4;
    let im = &t.images[n];
    let pas = t.images[0].pas.0 * t.images[0].largeur as f64 / im.largeur as f64;
    let blocs: Vec<(usize, usize)> = (0..im.rangees()).flat_map(|y| (0..im.colonnes()).map(move |x| (x, y))).collect();
    let ecarts: Vec<Vec<(u32, f32, f32)>> = blocs
        .par_iter()
        .map(|&(tx, ty)| {
            let b = reels(&t.tuile(n, tx, ty).unwrap());
            let mut r = Vec::new();
            for y in 0..im.th {
                for x in 0..im.tl {
                    let v = b[y * im.tl + x];
                    let (i, j) = (tx * im.tl + x, ty * im.th + y);
                    if v.abs() > 1e30 || i >= im.largeur || j >= im.hauteur {
                        continue;
                    }
                    let lon = -180.00125 + (i as f64 + 0.5) * pas;
                    let lat = 85.00125 - (j as f64 + 0.5) * pas;
                    let e = g.a(lat, lon);
                    let c = ((90.0 - lat) as u32).min(179) * 360 + ((lon + 180.0).max(0.0) as u32).min(359);
                    r.push((c, v - e, e));
                }
            }
            r
        })
        .collect();
    let mut cases: Vec<Vec<(f32, f32)>> = vec![Vec::new(); 360 * 180];
    let (mut h, mut total) = (std::collections::BTreeMap::new(), 0u64);
    // Par tranche d'altitude : le biais et l'ecart typique.
    let mut tranches: Vec<Vec<f32>> = vec![Vec::new(); 20];
    for (c, e, z) in ecarts.into_iter().flatten() {
        cases[c as usize].push((e, z));
        *h.entry((e.abs() as i32).min(400) / 10).or_insert(0u64) += 1;
        total += 1;
        tranches[(((z + 500.0) / 500.0).max(0.0) as usize).min(19)].push(e);
    }
    let mut cumul = 0;
    for (k, v) in h {
        cumul += v;
        if k < 12 || k % 10 == 0 {
            println!("ecart sous {:>4} m : {:.3} %", (k + 1) * 10, cumul as f64 / total as f64 * 100.0);
        }
    }
    for (k, v) in tranches.iter_mut().enumerate().filter(|(_, v)| !v.is_empty()) {
        v.sort_by(f32::total_cmp);
        let q = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
        println!("altitude {:>5} : {:>9} cases ; 1 % {:>7.1} ; 10 % {:>6.1} ; milieu {:>6.1} ; 90 % {:>6.1} ; 99 % {:>7.1}", k as i32 * 500 - 500, v.len(), q(0.01), q(0.1), q(0.5), q(0.9), q(0.99));
    }
    let mut pires: Vec<(f32, usize, f32, usize)> = cases
        .iter_mut()
        .enumerate()
        .filter(|(_, v)| v.len() > 500)
        .map(|(c, v)| {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            (v[v.len() / 2].0, c, v[v.len() / 2].1, v.len())
        })
        .collect();
    let n20 = pires.iter().filter(|p| p.0.abs() > 20.0).count();
    println!("{} cases de 1 degre, dont {n20} a plus de 20 m de decalage median", pires.len());
    pires.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    for (e, c, z, n) in pires.iter().take(45) {
        println!("lat {} lon {} : decalage median {e:.0} m (GEBCO vers {z:.0} m, {n} cases)", 89 - (c / 360) as i32, (c % 360) as i32 - 180);
    }
    Ok(())
}

/// planete-prep entete fichier.tif : ce que le lecteur en comprend.
pub fn entete(args: &[String]) -> Result<(), String> {
    for a in args {
        let t = Tiff::ouvrir(std::path::Path::new(a))?;
        for im in &t.images {
            println!("{} x {}, tuiles {} x {}, {} bits, sorte {}, origine {:?}, pas {:?}, point {}", im.largeur, im.hauteur, im.tl, im.th, im.bits, im.sorte, im.origine, im.pas, im.point);
        }
    }
    Ok(())
}

/// planete-prep coupe lat ouest est pas : GEDTM30 et GEBCO le long d'un parallele.
pub fn coupe(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let [lat, ouest, est, pas] = v[..] else { return Err("coupe lat ouest est pas".into()) };
    let t = Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?;
    let g = crate::gebco::Gebco::ouvrir(&d.travail)?;
    let im = &t.images[0];
    let mut tenue = (usize::MAX, Vec::new());
    let mut lon = ouest;
    while lon <= est {
        let (i, j) = (((lon + 180.0) * 3600.0).round() as usize + 4, ((85.0 - lat) * 3600.0).round() as usize + 4);
        if tenue.0 != i / im.tl {
            tenue = (i / im.tl, reels(&t.tuile(0, i / im.tl, j / im.th)?));
        }
        println!("{lon:.4} : GEDTM30 {:>7.1} ; GEBCO {:>7.1}", tenue.1[(j % im.th) * im.tl + i % im.tl], g.a(lat, lon));
        lon += pas;
    }
    Ok(())
}

/// planete-prep cotes lat lon [lat lon ...] : ce que GEDTM30 met dans l'eau de WorldCover, case de 1 degre par case.
pub fn cotes(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let t = Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?;
    let im = &t.images[0];
    let v: Vec<i32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    for p in v.chunks_exact(2) {
        let (la, lo) = (p[0].div_euclid(3) * 3, p[1].div_euclid(3) * 3);
        let (n, e) = (if la < 0 { 'S' } else { 'N' }, if lo < 0 { 'W' } else { 'E' });
        let c = d.archive_brut.join(format!("worldcover/v200-2021/ESA_WorldCover_10m_2021_v200_{n}{:02}{e}{:03}_Map.tif", la.abs(), lo.abs()));
        let w = Tiff::ouvrir(&c)?;
        let iw = &w.images[2]; // 9000 x 9000 : 40 m
        let mut carte = vec![0u8; iw.largeur * iw.hauteur];
        for ty in 0..iw.rangees() {
            for tx in 0..iw.colonnes() {
                let b = w.tuile(2, tx, ty)?;
                for y in 0..iw.th.min(iw.hauteur - ty * iw.th) {
                    let l = iw.tl.min(iw.largeur - tx * iw.tl);
                    let a = (ty * iw.th + y) * iw.largeur + tx * iw.tl;
                    carte[a..a + l].copy_from_slice(&b[y * iw.tl..y * iw.tl + l]);
                }
            }
        }
        let mut tuiles = std::collections::HashMap::new();
        // Par classe : vide, zero exact, moins de -0,5, -0,5 a 0,5, 0,5 a 2, 2 a 5, plus.
        let mut h: std::collections::BTreeMap<u8, [u32; 7]> = Default::default();
        for y in 0..1200 {
            for x in 0..1200 {
                let (lat, lon) = ((p[0] + 1) as f64 - (y as f64 + 0.5) / 1200.0, p[1] as f64 + (x as f64 + 0.5) / 1200.0);
                let (i, j) = (((lon + 180.0) * 3600.0).round() as usize + 4, ((85.0 - lat) * 3600.0).round() as usize + 4);
                let k = (i / im.tl, j / im.th);
                let b = tuiles.entry(k).or_insert_with(|| reels(&t.tuile(0, k.0, k.1).unwrap()));
                let q = b[(j % im.th) * im.tl + i % im.tl];
                let c = carte[(((la + 3) as f64 - lat) * 3000.0) as usize * 9000 + ((lon - lo as f64) * 3000.0) as usize];
                let r = match q {
                    q if q.abs() > 1e30 => 0,
                    0.0 => 1,
                    q if q < -0.5 => 2,
                    q if q < 0.5 => 3,
                    q if q < 2.0 => 4,
                    q if q < 5.0 => 5,
                    _ => 6,
                };
                h.entry(c).or_default()[r] += 1;
            }
        }
        println!("{} {} : classe -> vide, zero, sous -0,5, vers 0, sous 2, sous 5, plus", p[0], p[1]);
        for (c, v) in h {
            println!("   {c:>3} : {v:?}");
        }
    }
    Ok(())
}
