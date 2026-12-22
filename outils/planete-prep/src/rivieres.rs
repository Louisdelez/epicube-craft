// planete-prep rivieres : HydroRIVERS en troncons ranges par case de 1 degre (lot D8).

use crate::relief::poser;
use crate::shp::{Formes, Table};
use crate::Dossiers;
use planete_recette::rivieres::{ecrire, Troncon};
use rayon::prelude::*;
use std::collections::BTreeMap;

pub fn lance(d: &Dossiers) -> Result<(), String> {
    let depart = std::time::Instant::now();
    let base = d.travail.join("hydrorivers").join("HydroRIVERS_v10");
    let (f, t) = (Formes::ouvrir(&base)?, Table::ouvrir(&base)?);
    if f.nombre() != t.nombre {
        return Err("HydroRIVERS : la table et les formes ne vont pas ensemble".into());
    }
    let (id, aval, debit, ordre) = (t.champ("HYRIV_ID")?, t.champ("NEXT_DOWN")?, t.champ("DIS_AV_CMS")?, t.champ("ORD_STRA")?);
    let mut cases: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for k in 0..f.nombre() {
        let [o, s, e, n] = f.cadre(k);
        for la in s.floor() as i32..=n.floor() as i32 {
            for lo in o.floor() as i32..=e.floor() as i32 {
                cases.entry((la, lo)).or_default().push(k as u32);
            }
        }
    }
    let octets: usize = cases
        .par_iter()
        .map(|(&(la, lo), v)| {
            let r: Vec<Troncon> = v
                .iter()
                .map(|&k| {
                    let k = k as usize;
                    let mut points = Vec::new();
                    f.parties(k, |p| points.extend(p.map(|(x, y)| ((x * 1e6).round() as i32, (y * 1e6).round() as i32))));
                    Troncon {
                        id: t.nombre(k, id) as u32,
                        aval: t.nombre(k, aval) as u32,
                        debit: (t.nombre(k, debit) * 1000.0).round() as u32,
                        ordre: t.nombre(k, ordre) as u8,
                        points,
                    }
                })
                .collect();
            let o = ecrire(&r);
            let c = d.recette.join("rivieres").join(planete_recette::nom(la, lo)).with_extension("epr");
            poser(&c, &o).map(|_| o.len())
        })
        .collect::<Result<Vec<usize>, String>>()?
        .iter()
        .sum();
    println!("{} troncons dans {} cases, {:.0} Mo, en {:.0?}", f.nombre(), cases.len(), octets as f64 / 1e6, depart.elapsed());
    Ok(())
}
