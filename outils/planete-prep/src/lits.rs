// planete-prep lits : l'altitude de l'eau a chaque bout des 8,5 millions de troncons d'HydroRIVERS (lot V4), pour que
// l'eau ne remonte jamais. Chaque bout est cale au fond de sa vallee ; l'eau y est au plus bas de ce qu'elle a deja
// traverse, et exactement au niveau des lacs et de la mer.

use crate::relief::poser;
use crate::shp::{Formes, Table};
use crate::Dossiers;
use planete_recette::lits::{caler, ecrire, Bout, Lit};
use planete_recette::Recette;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Les troncons qu'on regarde en aval d'un creux.
const AVAL: usize = 5;

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let depart = std::time::Instant::now();
    // `lits sud nord ouest est` : une region, pour essayer (les troncons qui y finissent) ; rien n'est ecrit.
    let region: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let base = d.travail.join("hydrorivers").join("HydroRIVERS_v10");
    let (f, t) = (Formes::ouvrir(&base)?, Table::ouvrir(&base)?);
    let (id, aval, debit) = (t.champ("HYRIV_ID")?, t.champ("NEXT_DOWN")?, t.champ("DIS_AV_CMS")?);
    let choisis: Vec<u32> = (0..f.nombre() as u32)
        .filter(|&k| match region[..] {
            [s, n, o, e] => {
                let c = f.cadre(k as usize);
                c[0] >= o && c[2] <= e && c[1] >= s && c[3] <= n
            }
            _ => true,
        })
        .collect();
    let ligne = |k: u32| {
        let mut v = Vec::new();
        f.parties(k as usize, |p| v.extend(p.map(|(x, y)| ((x * 1e6).round() as i32, (y * 1e6).round() as i32))));
        v
    };
    let mut rang: Vec<(u32, u32)> = choisis.iter().enumerate().map(|(k, &l)| (t.nombre(l as usize, id) as u32, k as u32)).collect();
    rang.par_sort_unstable();
    let suite: Vec<u32> = choisis
        .iter()
        .map(|&l| {
            let v = t.nombre(l as usize, aval) as u32;
            if v == 0 { u32::MAX } else { rang.binary_search_by_key(&v, |r| r.0).map_or(u32::MAX, |i| rang[i].1) }
        })
        .collect();
    let n = choisis.len();
    println!("{n} troncons, {:.0?}", depart.elapsed());

    let eaux: Vec<f64> = choisis.par_iter().map(|&l| t.nombre(l as usize, debit)).collect();

    // Les bouts cales, ranges par case pour relire les memes blocs.
    let r = Recette::ouvrir_avec(&d.recette, 3 << 30);
    let mut ordre: Vec<(i32, i32, u32)> = choisis
        .par_iter()
        .enumerate()
        .map(|(k, &l)| {
            let c = f.cadre(l as usize);
            ((c[1] * 4.0).floor() as i32, (c[0] * 4.0).floor() as i32, k as u32)
        })
        .collect();
    ordre.par_sort_unstable();
    let fait = std::sync::atomic::AtomicUsize::new(0);
    let vus: Vec<(u32, Bout, Bout)> = ordre
        .par_chunks(400)
        .map(|c| {
            let r = c
                .iter()
                .map(|&(_, _, k)| {
                    let v = ligne(choisis[k as usize]);
                    let (a, b) = (v.first().ok_or("ligne vide")?, v.last().unwrap());
                    // Un confluent se cale comme la riviere qui en sort, pour tous ceux qui y arrivent.
                    let q = |k: u32| (eaux[k as usize] * 1000.0) as u32;
                    let s = suite[k as usize];
                    let bas = q(if s == u32::MAX { k } else { s });
                    Ok((k, caler(&r, a.0, a.1, q(k)).map_err(|e| e.to_string())?, caler(&r, b.0, b.1, bas).map_err(|e| e.to_string())?))
                })
                .collect::<Result<Vec<_>, String>>();
            let q = fait.fetch_add(c.len(), std::sync::atomic::Ordering::Relaxed);
            if q / 500_000 != (q + c.len()) / 500_000 {
                println!("{} sur {n}, {:.0?}", q + c.len(), depart.elapsed());
            }
            r
        })
        .collect::<Result<Vec<_>, String>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut bouts = vec![(Bout { lon: 0, lat: 0, h: 0.0, fixe: false }, Bout { lon: 0, lat: 0, h: 0.0, fixe: false }); n];
    vus.into_iter().for_each(|(k, a, b)| bouts[k as usize] = (a, b));
    println!("bouts cales, {:.0?}", depart.elapsed());

    // Un creux isole (une ombre du radar, une carriere, une mine) n'est pas le fond de la riviere : si elle coule plus haut
    // sur tous les troncons qui suivent, il est comble. Le debut d'un troncon et la fin du precedent sont au meme endroit.
    let comble = |h: f32, mut k: u32| {
        let mut bas = f32::MAX;
        for _ in 0..AVAL {
            if k == u32::MAX {
                break;
            }
            bas = bas.min(bouts[k as usize].1.h);
            k = suite[k as usize];
        }
        if bas == f32::MAX { h } else { h.max(bas) }
    };
    let combles: Vec<(f32, f32)> = (0..n).into_par_iter().map(|k| (comble(bouts[k].0.h, k as u32), comble(bouts[k].1.h, suite[k]))).collect();
    let mut bouts = bouts;
    for (b, c) in bouts.iter_mut().zip(combles) {
        if !b.0.fixe {
            b.0.h = c.0;
        }
        if !b.1.fixe {
            b.1.h = c.1;
        }
    }
    let mut plus = vec![0f64; n];
    (0..n).filter(|k| suite[*k] != u32::MAX).for_each(|k| plus[suite[k] as usize] = plus[suite[k] as usize].max(eaux[k]));

    // De l'amont vers l'aval : `s`, l'eau au debut de chaque troncon ; `e`, a sa fin.
    let mut amonts = vec![0u32; n];
    suite.iter().filter(|s| **s != u32::MAX).for_each(|s| amonts[*s as usize] += 1);
    let mut reste = amonts.clone();
    let mut file: Vec<u32> = (0..n as u32).filter(|k| amonts[*k as usize] == 0).collect();
    let mut s: Vec<f32> = bouts.iter().map(|b| b.0.h).collect();
    let mut e = vec![0f32; n];
    let mut i = 0;
    while i < file.len() {
        let k = file[i] as usize;
        i += 1;
        if bouts[k].0.fixe {
            s[k] = bouts[k].0.h;
        }
        e[k] = if bouts[k].1.fixe { bouts[k].1.h } else { bouts[k].1.h.min(s[k]) };
        if suite[k] != u32::MAX {
            let v = suite[k] as usize;
            // Un petit affluent ne fait pas baisser une grande riviere : c'est lui qui sera releve.
            if eaux[k] >= plus[v] * 0.2 {
                s[v] = s[v].min(e[k]);
            }
            reste[v] -= 1;
            if reste[v] == 0 {
                file.push(v as u32);
            }
        }
    }
    if i != n {
        return Err(format!("{} troncons tournent en rond", n - i));
    }
    // Puis de l'aval vers l'amont : tous les affluents arrivent au meme niveau, jamais plus bas que ce qui suit.
    let mut remontes = 0usize;
    for &k in file.iter().rev() {
        let k = k as usize;
        if suite[k] != u32::MAX {
            e[k] = s[suite[k] as usize];
        }
        if s[k] < e[k] {
            // Un lac plus haut que sa riviere : elle est relevee, sauf si elle sort elle-meme d'un lac.
            remontes += 1;
            if bouts[k].0.fixe {
                e[k] = s[k];
            } else {
                s[k] = e[k];
            }
        }
    }
    // Ce que l'eau creuse sous le fond de la vallee.
    let mut creuse: Vec<f32> = (0..n).map(|k| bouts[k].1.h - e[k]).collect();
    creuse.par_sort_unstable_by(f32::total_cmp);
    let q = |p: f64| creuse[((n - 1) as f64 * p) as usize];
    println!("releves a cause d'un lac : {remontes} ; l'eau sous le fond de la vallee, en metres : 1 % {:.1}, 50 % {:.1}, 90 % {:.1}, 97 % {:.1}, 99 % {:.1}, 99,9 % {:.1}, au plus {:.1}", q(0.01), q(0.5), q(0.9), q(0.97), q(0.99), q(0.999), q(1.0));
    if (0..n).any(|k| s[k] < e[k]) {
        return Err("une riviere remonte".into());
    }
    let mut cases: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for k in 0..n {
        let c = f.cadre(choisis[k] as usize);
        // Le couloir ou l'eau peut passer deborde de la ligne.
        let m = if eaux[k] >= 60.0 { 0.03 } else { 0.007 };
        let mx = m / c[1].abs().max(c[3].abs()).to_radians().cos().max(0.05);
        for la in (c[1] - m).floor() as i32..=(c[3] + m).floor() as i32 {
            for lo in (c[0] - mx).floor() as i32..=(c[2] + mx).floor() as i32 {
                cases.entry((la.clamp(-90, 89), (lo + 180).rem_euclid(360) - 180)).or_default().push(k as u32);
            }
        }
    }
    let ici = if region.is_empty() { d.lits.clone() } else { d.travail.join("lits-essai") };
    let octets: usize = cases
        .par_iter()
        .map(|(&(la, lo), v)| {
            let l: Vec<Lit> = v
                .iter()
                .map(|&k| {
                    let k = k as usize;
                    let (a, b) = bouts[k];
                    let dm = |v: f32| (v * 10.0).round() as i32;
                    Lit { id: t.nombre(choisis[k] as usize, id) as u32, debit: (t.nombre(choisis[k] as usize, debit) * 1000.0).round() as u32, haut: dm(s[k]), bas: dm(e[k]), de: (a.lon, a.lat), a: (b.lon, b.lat), guide: ligne(choisis[k]) }
                })
                .collect();
            let o = ecrire(&l);
            poser(&ici.join(planete_recette::nom(la, lo)).with_extension("epl"), &o).map(|_| o.len())
        })
        .collect::<Result<Vec<usize>, String>>()?
        .iter()
        .sum();
    println!("{n} troncons dans {} cases, {:.0} Mo, en {:.0?}", cases.len(), octets as f64 / 1e6, depart.elapsed());
    Ok(())
}
