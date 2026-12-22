// planete-prep fautes : les cases fausses de GEBCO, a lancer avant `relief`. Une ou quelques cases de mer tres loin de
// toutes leurs voisines, qui sont d'accord entre elles, sont des sondes ratees : un puits de 8 km au bord des iles Vierges.
// Elles prennent la mediane de leurs voisines. La liste va dans travail/gebco-fautes.csv, que `Gebco::ouvrir` applique ;
// les tuiles de relief deja faites qui les contiennent sont effacees, pour que `relief` les refasse.

use crate::gebco::{Gebco, H, L};
use crate::Dossiers;
use rayon::prelude::*;
use std::collections::BTreeSet;

/// De combien une case s'ecarte de la mediane de ses voisines pour etre fausse, en metres.
const ECART: i32 = 500;

/// La valeur juste d'une case fausse : la mediane des 24 cases autour d'elle.
fn juste(g: &Gebco, i: i64, j: i64) -> Option<i16> {
    let c = g.case(i, j) as i32;
    // Un coup d'oeil a quatre cases d'abord : la plupart s'arretent la.
    if c >= 0 || [(-2, 0), (2, 0), (0, -2), (0, 2)].iter().filter(|(a, b)| (c - g.case(i + a, j + b) as i32).abs() > ECART / 2).count() < 3 {
        return None;
    }
    let mut v: Vec<i16> = (-2..=2).flat_map(|b| (-2..=2).map(move |a| (a, b))).filter(|q| *q != (0, 0)).map(|(a, b)| g.case(i + a, j + b)).collect();
    v.sort_unstable();
    let m = (v[11] as i32 + v[12] as i32) / 2;
    // Sans les trois plus basses ni les trois plus hautes : les voisines aussi fausses ne comptent pas.
    let etendue = v[20] as i32 - v[3] as i32;
    ((c - m).abs() > ECART.max(3 * etendue) && m < 0).then_some(m as i16)
}

pub fn lance(d: &Dossiers) -> Result<(), String> {
    let liste = d.travail.join("gebco-fautes.csv");
    if liste.exists() {
        return Err(format!("{} existe deja", liste.display()));
    }
    let g = Gebco::ouvrir(&d.travail)?;
    let f: Vec<(i64, i64, i16, i16)> = (2..H as i64 - 2)
        .into_par_iter()
        .flat_map_iter(|j| {
            let g = &g;
            (0..L as i64).filter_map(move |i| juste(g, i, j).map(|m| (i, j, g.case(i, j), m)))
        })
        .collect();
    let mut tuiles = BTreeSet::new();
    let mut t = String::new();
    for &(i, j, c, m) in &f {
        t += &format!("{i};{j};{m};{c}\n");
        let (la, lo) = (90.0 - (j as f64 + 0.5) / 240.0, (i as f64 + 0.5) / 240.0 - 180.0);
        // Une fenetre deborde de 2 km : 0,02 degre en latitude, davantage en longitude vers les poles.
        let e = 0.03 / la.to_radians().cos().max(0.02);
        for a in [-0.03, 0.03] {
            for o in [-e, e] {
                tuiles.insert(((la + a).floor() as i32, ((lo + o).floor() as i32 + 180).rem_euclid(360) - 180));
            }
        }
    }
    println!("{} cases fausses, dont {} trop creuses ; {} tuiles a refaire", f.len(), f.iter().filter(|f| f.2 < f.3).count(), tuiles.len());
    let mut pires = f.clone();
    pires.sort_unstable_by_key(|f| -(f.2 as i32 - f.3 as i32).abs());
    for (i, j, c, m) in pires.iter().take(8).chain(pires.iter().rev().take(8)) {
        println!("   {:.4} {:.4} : {c} m devient {m} m", 90.0 - (*j as f64 + 0.5) / 240.0, (*i as f64 + 0.5) / 240.0 - 180.0);
    }
    for (la, lo) in tuiles {
        for calque in ["relief", "eau"] {
            let c = d.recette.join(calque).join(planete_recette::nom(la, lo));
            match std::fs::remove_file(&c) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{} : {e}", c.display())),
                _ => {}
            }
        }
    }
    crate::relief::poser(&liste, t.as_bytes())
}
