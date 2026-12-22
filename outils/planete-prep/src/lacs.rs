// HydroLAKES : les lacs, leur forme sur une grille, et leur niveau.

use crate::shp::{Formes, Table};
use std::collections::HashMap;
use std::path::Path;

pub struct Lac {
    pub nom: String,
    /// 1 lac, 2 retenue, 3 lac dont un barrage regle le niveau.
    pub sorte: u8,
    /// Kilometres carres, kilometres, metres.
    pub aire: f32,
    pub rive: f32,
    pub profondeur: f32,
    /// L'altitude d'HydroLAKES : lue sur un relief a 90 m, a quelques metres pres.
    pub altitude: f32,
    pub lat: f32,
    pub lon: f32,
}

pub struct Lacs {
    formes: Formes,
    pub lacs: Vec<Lac>,
    cadres: Vec<[f32; 4]>,
    /// Les lacs qui touchent chaque case de 1 degre.
    cases: HashMap<(i32, i32), Vec<u32>>,
}

/// Une fenetre de points : le coin nord-ouest et le pas, en degres.
#[derive(Clone, Copy, Debug)]
pub struct Fenetre {
    pub lat: f64,
    pub lon: f64,
    pub py: f64,
    pub px: f64,
    pub l: usize,
    pub h: usize,
}

impl Lacs {
    pub fn ouvrir(travail: &Path) -> Result<Lacs, String> {
        let base = travail.join("hydrolakes").join("HydroLAKES_polys_v10");
        let formes = Formes::ouvrir(&base)?;
        let t = Table::ouvrir(&base)?;
        if t.nombre != formes.nombre() {
            return Err("HydroLAKES : la table et les formes ne vont pas ensemble".into());
        }
        let c = |n| t.champ(n);
        let (id, nom, sorte, aire, rive, prof, alt, lon, lat) = (
            c("Hylak_id")?, c("Lake_name")?, c("Lake_type")?, c("Lake_area")?, c("Shore_len")?, c("Depth_avg")?, c("Elevation")?,
            c("Pour_long")?, c("Pour_lat")?,
        );
        let mut lacs = Vec::with_capacity(t.nombre);
        let mut cadres = Vec::with_capacity(t.nombre);
        let mut cases: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for k in 0..t.nombre {
            if t.nombre(k, id) as usize != k + 1 {
                return Err(format!("HydroLAKES : le lac {k} n'a pas le numero {}", k + 1));
            }
            lacs.push(Lac {
                nom: t.texte(k, nom).to_string(),
                sorte: t.nombre(k, sorte) as u8,
                aire: t.nombre(k, aire) as f32,
                rive: t.nombre(k, rive) as f32,
                profondeur: t.nombre(k, prof) as f32,
                altitude: t.nombre(k, alt) as f32,
                lat: t.nombre(k, lat) as f32,
                lon: t.nombre(k, lon) as f32,
            });
            let [o, s, e, n] = formes.cadre(k);
            cadres.push([o as f32, s as f32, e as f32, n as f32]);
            for la in s.floor() as i32..=n.floor() as i32 {
                for lo in o.floor() as i32..=e.floor() as i32 {
                    cases.entry((la, lo)).or_default().push(k as u32);
                }
            }
        }
        Ok(Lacs { formes, lacs, cadres, cases })
    }

    /// Y a-t-il un lac dans cette case de 1 degre ?
    pub fn presents(&self, c: (i32, i32)) -> bool {
        self.cases.contains_key(&c)
    }

    /// Ecrit `1 + rang` du lac dans chaque point de la fenetre couvert par un lac. Rend vrai s'il y en a.
    pub fn peindre(&self, f: &Fenetre, sur: &mut [u32]) -> bool {
        let (sud, est) = (f.lat - f.h as f64 * f.py, f.lon + f.l as f64 * f.px);
        let mut vus: Vec<(u32, i32)> = Vec::new();
        for la in sud.floor() as i32..=f.lat.floor() as i32 {
            for lo in f.lon.floor() as i32..=est.floor() as i32 {
                let tour = (lo + 180).div_euclid(360);
                if let Some(c) = self.cases.get(&(la, lo - tour * 360)) {
                    vus.extend(c.iter().map(|&k| (k, tour)));
                }
            }
        }
        vus.sort_unstable();
        vus.dedup();
        let mut peint = false;
        let mut croix: Vec<Vec<f64>> = Vec::new();
        for (k, tour) in vus {
            let c = self.cadres[k as usize].map(|v| v as f64);
            let d = tour as f64 * 360.0;
            // Les rangees que ce lac peut toucher (un point de marge : le cadre est arrondi).
            let j0 = (((f.lat - c[3]) / f.py).floor() - 1.0).max(0.0) as usize;
            let j1 = (((f.lat - c[1]) / f.py).ceil() + 2.0).clamp(0.0, f.h as f64) as usize;
            if j0 >= j1 || c[2] + d < f.lon || c[0] + d > est {
                continue;
            }
            croix.iter_mut().for_each(Vec::clear);
            croix.resize_with(croix.len().max(j1 - j0), Vec::new);
            self.formes.parties(k as usize, |points| {
                let mut avant: Option<(f64, f64)> = None;
                for (lon, lat) in points {
                    let p = ((lon + d - f.lon) / f.px, (f.lat - lat) / f.py);
                    if let Some(a) = avant {
                        let (haut, bas) = if a.1 < p.1 { (a, p) } else { (p, a) };
                        let (r0, r1) = (haut.1.ceil().max(j0 as f64), bas.1.ceil().min(j1 as f64));
                        let mut j = r0;
                        while j < r1 {
                            croix[j as usize - j0].push(haut.0 + (bas.0 - haut.0) * (j - haut.1) / (bas.1 - haut.1));
                            j += 1.0;
                        }
                    }
                    avant = Some(p);
                }
            });
            for (j, x) in croix[..j1 - j0].iter_mut().enumerate() {
                x.sort_unstable_by(f64::total_cmp);
                for q in x.chunks_exact(2) {
                    let (a, b) = (q[0].ceil().max(0.0) as usize, q[1].ceil().clamp(0.0, f.l as f64) as usize);
                    if a < b {
                        sur[(j0 + j) * f.l + a..(j0 + j) * f.l + b].fill(k + 1);
                        peint = true;
                    }
                }
            }
        }
        peint
    }
}
