// GEBCO 2026 : 86 400 x 43 200 cases de 15 secondes, hauteurs en metres (`i16`), huit fichiers non compresses
// decompactes dans travail/gebco. Le centre de la case (i, j) est a -180 + (i + 0,5) / 240 de longitude et
// 90 - (j + 0,5) / 240 de latitude.

use memmap2::{MmapMut, MmapOptions};
use std::path::Path;

pub const L: usize = 86_400;
pub const H: usize = 43_200;
const F: usize = 21_600;

pub struct Gebco {
    /// Rangee du nord puis du sud, d'ouest en est ; avec le debut des donnees dans le fichier.
    f: Vec<(MmapMut, usize)>,
}

impl Gebco {
    pub fn ouvrir(travail: &Path) -> Result<Gebco, String> {
        let mut f = Vec::new();
        for (n, s) in [("90.0", "0.0"), ("0.0", "-90.0")] {
            for o in [-180, -90, 0, 90] {
                let c = travail.join("gebco").join(format!("gebco_2026_n{n}_s{s}_w{o}.0_e{}.0_geotiff.tif", o + 90));
                let t = crate::tiff::Tiff::ouvrir(&c)?;
                let im = &t.images[0];
                let debut = im.place(0, 0).0;
                let suite = (0..F).all(|j| im.place(0, j).0 == debut + (j * F * 2) as u64);
                if (im.largeur, im.hauteur, im.bits, im.sorte, suite) != (F, F, 16, 2, true) {
                    return Err(format!("{} : forme inattendue", c.display()));
                }
                let fichier = std::fs::File::open(&c).map_err(|e| e.to_string())?;
                // Une copie privee, page par page, d'un fichier que nous seuls ecrivons, avant ce programme : le disque ne change pas.
                f.push((unsafe { MmapOptions::new().map_copy(&fichier) }.map_err(|e| e.to_string())?, debut as usize));
            }
        }
        // Les cases fausses, trouvees par `planete-prep fautes`.
        let fautes = std::fs::read_to_string(travail.join("gebco-fautes.csv")).unwrap_or_default();
        for l in fautes.lines() {
            let v: Vec<i64> = l.split(';').filter_map(|c| c.parse().ok()).collect();
            let &[i, j, juste, _] = &v[..] else { return Err(format!("gebco-fautes.csv : {l}")) };
            let (i, j) = (i as usize, j as usize);
            let (m, d) = &mut f[(j / F) * 4 + i / F];
            let k = *d + ((j % F) * F + i % F) * 2;
            m[k..k + 2].copy_from_slice(&(juste as i16).to_le_bytes());
        }
        Ok(Gebco { f })
    }

    /// La case (i, j) ; la longitude fait le tour, la latitude s'arrete aux poles.
    pub fn case(&self, i: i64, j: i64) -> i16 {
        let i = i.rem_euclid(L as i64) as usize;
        let j = j.clamp(0, H as i64 - 1) as usize;
        let (m, d) = &self.f[(j / F) * 4 + i / F];
        let k = d + ((j % F) * F + i % F) * 2;
        i16::from_le_bytes([m[k], m[k + 1]])
    }

    /// La hauteur entre quatre cases, a une latitude et une longitude.
    pub fn a(&self, lat: f64, lon: f64) -> f32 {
        let (x, y) = ((lon + 180.0) * 240.0 - 0.5, (90.0 - lat) * 240.0 - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (fx, fy) = ((x - i) as f32, (y - j) as f32);
        let (i, j) = (i as i64, j as i64);
        let c = |a, b| self.case(i + a, j + b) as f32;
        (c(0, 0) * (1.0 - fx) + c(1, 0) * fx) * (1.0 - fy) + (c(0, 1) * (1.0 - fx) + c(1, 1) * fx) * fy
    }
}
