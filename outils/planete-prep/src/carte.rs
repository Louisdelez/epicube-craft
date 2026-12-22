// planete-prep carte sud nord ouest est largeur sortie.png [couverture|climat|roches] : une image de la recette.

use crate::Dossiers;
use planete_recette::Recette;
use rayon::prelude::*;

fn melange(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// La couleur d'une altitude : des paliers relies.
fn teinte(h: f64) -> [f64; 3] {
    const T: [(f64, [f64; 3]); 7] = [
        (-450.0, [70.0, 95.0, 70.0]),
        (0.0, [96.0, 140.0, 84.0]),
        (300.0, [160.0, 178.0, 110.0]),
        (1000.0, [196.0, 172.0, 118.0]),
        (2500.0, [150.0, 118.0, 92.0]),
        (4000.0, [205.0, 200.0, 198.0]),
        (6000.0, [250.0, 250.0, 252.0]),
    ];
    let k = T.iter().rposition(|t| h >= t.0).unwrap_or(0).min(T.len() - 2);
    melange(T[k].1, T[k + 1].1, (h - T[k].0) / (T[k + 1].0 - T[k].0))
}

/// Les couleurs de la legende de WorldCover.
fn classe(c: u8) -> [f64; 3] {
    match c {
        10 => [0.0, 100.0, 0.0],
        20 => [255.0, 187.0, 34.0],
        30 => [255.0, 255.0, 76.0],
        40 => [240.0, 150.0, 255.0],
        50 => [250.0, 0.0, 0.0],
        60 => [180.0, 180.0, 180.0],
        70 => [240.0, 240.0, 240.0],
        80 => [0.0, 100.0, 200.0],
        90 => [0.0, 150.0, 160.0],
        95 => [0.0, 207.0, 117.0],
        100 => [250.0, 230.0, 160.0],
        _ => [20.0, 30.0, 60.0],
    }
}

/// Une couleur par numero, assez differente de ses voisines.
fn palette(c: u8) -> [f64; 3] {
    if c == 0 {
        return [20.0, 30.0, 60.0];
    }
    let a = c as f64 * 2.399;
    [0.0, 2.1, 4.2].map(|d| 140.0 + 100.0 * (a + d).sin())
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let v: Vec<f64> = args.iter().take(5).filter_map(|a| a.parse().ok()).collect();
    let ([sud, nord, ouest, est, largeur], Some(sortie)) = (&v[..], args.get(5)) else {
        return Err("carte sud nord ouest est largeur sortie.png [couverture|climat|roches]".into());
    };
    let quoi = args.get(6).map_or("relief", String::as_str);
    let r = Recette::ouvrir(&d.recette);
    let l = *largeur as usize;
    let pas = (est - ouest) / l as f64;
    let h = ((nord - sud) / pas).round() as usize;
    let mut b = vec![0u8; l * h * 3];
    b.par_chunks_mut(l * 3).enumerate().for_each(|(j, ligne)| {
        let lat = nord - (j as f64 + 0.5) * pas;
        for i in 0..l {
            let lon = ouest + (i as f64 + 0.5) * pas;
            let couleur = || -> std::io::Result<[f64; 3]> {
                Ok(match quoi {
                    "couverture" => classe(r.couverture(lat, lon)?),
                    "climat" => palette(r.climat(lat, lon)?),
                    "roches" => palette(r.roche(lat, lon)?),
                    _ => {
                        let z = r.relief(lat, lon)?;
                        let e = r.eau(lat, lon)?;
                        // L'ombre d'une lumiere du nord-ouest, plus forte vue de loin.
                        let p = pas.min(0.05);
                        let pente = (r.relief(lat - p, lon + p)? - z) / (p * 111_000.0) * (pas * 900.0).clamp(1.5, 12.0);
                        let ombre = (1.0 - pente).clamp(0.45, 1.35);
                        let c = match e {
                            0 => teinte(z),
                            1 => melange([96.0, 160.0, 205.0], [12.0, 30.0, 92.0], (-z / 6000.0).max(0.0).sqrt()),
                            _ => [40.0, 120.0, 230.0],
                        };
                        c.map(|v| v * ombre)
                    }
                })
            };
            // Ce qui manque se voit : rose vif.
            let c = couleur().unwrap_or([255.0, 0.0, 200.0]);
            (0..3).for_each(|k| ligne[i * 3 + k] = c[k].clamp(0.0, 255.0) as u8);
        }
    });
    let f = std::fs::File::create(sortie).map_err(|e| format!("{sortie} : {e}"))?;
    let mut p = png::Encoder::new(std::io::BufWriter::new(f), l as u32, h as u32);
    p.set_color(png::ColorType::Rgb);
    p.write_header().and_then(|mut w| w.write_image_data(&b)).map_err(|e| e.to_string())?;
    println!("{sortie} : {l} x {h}");
    Ok(())
}
