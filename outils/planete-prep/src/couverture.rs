// planete-prep couverture [N60E003 ...] : la couverture du sol (lot D7), ESA WorldCover 2021 a 10 m, en tuiles de 1 degre.
//
// Les classes ne changent pas : les champs (40) et le bati (50) gardent leur numero, et c'est lui qui dira au jeu de les
// remplacer par la nature (fiche 05). Une tuile sans aucune donnee (pleine mer) n'est pas ecrite. Les tuiles nommees passent
// en premier.

use crate::relief::poser;
use crate::tiff::Tiff;
use crate::Dossiers;
use planete_recette as recette;
use rayon::prelude::*;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::sync_channel;
use std::sync::Mutex;

/// Une tuile de la source couvre 3 degres, a 12 000 cases par degre.
const N: usize = 12_000;
const BLOC: usize = 300;
/// Le niveau de zstd : 9 gagne 6 % de place et met 1,7 fois plus de temps.
const NIVEAU: i32 = 6;

/// Le coin sud-ouest d'une tuile de la source, lu dans son nom : `ESA_WorldCover_10m_2021_v200_S06W084_Map.tif`.
fn coin(nom: &str) -> Option<(i32, i32)> {
    let c = nom.split('_').nth(5)?;
    let v = |s: &str, moins: &str| s[1..].parse::<i32>().ok().map(|v| if s.starts_with(moins) { -v } else { v });
    Some((v(c.get(..3)?, "S")?, v(c.get(3..)?, "W")?))
}

pub fn lance(d: &Dossiers, avant: &[String]) -> Result<(), String> {
    let depart = std::time::Instant::now();
    let source = d.archive_brut.join("worldcover").join("v200-2021");
    let bilan = d.travail.join("bilan-couverture.csv");
    let faites: Vec<String> = std::fs::read_to_string(&bilan)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.ends_with(";fin"))
        .filter_map(|l| l.split(';').next().map(String::from))
        .collect();
    let mut noms: Vec<String> = std::fs::read_dir(&source)
        .map_err(|e| format!("{} : {e}", source.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| coin(n).is_some() && !faites.contains(n))
        .collect();
    noms.sort_by_key(|n| (!avant.iter().any(|a| n.contains(a.as_str())), n.clone()));
    println!("{} tuiles a faire, {} deja faites", noms.len(), faites.len());
    let total = noms.len();
    let journal = Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&bilan).map_err(|e| e.to_string())?);
    type Lu = (String, Tiff, Vec<Vec<u8>>);
    let (tx, rx) = sync_channel::<Result<Lu, String>>(2);
    let rx = Mutex::new(rx);
    let compte = Mutex::new((0usize, 0usize));
    let echec: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|s| {
        // Un seul fil lit le disque, dans l'ordre du fichier.
        s.spawn(move || {
            for nom in noms {
                let c: PathBuf = source.join(&nom);
                let lu = Tiff::ouvrir(&c).and_then(|t| {
                    let im = &t.images[0];
                    if (im.largeur, im.hauteur, im.bits) != (3 * N, 3 * N, 8) {
                        return Err(format!("{nom} : forme inattendue"));
                    }
                    let b = (0..im.rangees() * im.colonnes()).map(|k| t.brute(0, k % im.colonnes(), k / im.colonnes())).collect::<Result<_, _>>()?;
                    Ok((nom, t, b))
                });
                if tx.send(lu).is_err() {
                    return;
                }
            }
        });
        for _ in 0..2 {
            s.spawn(|| loop {
                let lu = rx.lock().unwrap().recv();
                let Ok(lu) = lu else { break };
                let r = lu.and_then(|(nom, t, brutes)| {
                    let (lat, lon) = coin(&nom).unwrap();
                    let im = &t.images[0];
                    let sorties: Vec<([u64; 11], usize)> = (0..9usize)
                        .into_par_iter()
                        .map(|k| {
                            let (qx, qy) = (k % 3, k / 3);
                            let mut v = vec![0u8; N * N];
                            for ty in qy * N / im.th..=((qy + 1) * N - 1) / im.th {
                                for tx in qx * N / im.tl..=((qx + 1) * N - 1) / im.tl {
                                    let b = im.decoder(&brutes[ty * im.colonnes() + tx], ty)?;
                                    let (x0, x1) = ((tx * im.tl).max(qx * N), ((tx + 1) * im.tl).min((qx + 1) * N));
                                    let (y0, y1) = ((ty * im.th).max(qy * N), ((ty + 1) * im.th).min((qy + 1) * N));
                                    for y in y0..y1 {
                                        let de = (y - ty * im.th) * im.tl + x0 - tx * im.tl;
                                        let a = (y - qy * N) * N + x0 - qx * N;
                                        v[a..a + x1 - x0].copy_from_slice(&b[de..de + x1 - x0]);
                                    }
                                }
                            }
                            let mut h = [0u64; 256];
                            v.iter().for_each(|&c| h[c as usize] += 1);
                            // Classe 95 (mangroves) a part des dizaines.
                            let mut classes = [0u64; 11];
                            for (c, n) in h.iter().enumerate().filter(|(_, n)| **n > 0) {
                                let q = match c {
                                    0 => continue,
                                    95 => 9,
                                    100 => 10,
                                    10..=90 if c % 10 == 0 => c / 10 - 1,
                                    _ => return Err(format!("{nom} : classe {c} inconnue")),
                                };
                                classes[q] += n;
                            }
                            if h[0] == (N * N) as u64 {
                                return Ok((classes, 0));
                            }
                            let o = recette::ecrire(&v, N, N, BLOC, NIVEAU);
                            let c = d.recette.join("couverture").join(recette::nom(lat + 2 - qy as i32, lon + qx as i32));
                            poser(&c, &o)?;
                            // Une tuile sur neuf est relue en entier.
                            if k == 4 && recette::Tuile::ouvrir(&c).and_then(|t| t.tout::<u8>()).map_err(|e| e.to_string())? != v {
                                return Err(format!("{} : relue differente", c.display()));
                            }
                            Ok((classes, o.len()))
                        })
                        .collect::<Result<_, String>>()?;
                    let mut l = String::new();
                    for (k, (c, _)) in sorties.iter().enumerate() {
                        let c: Vec<String> = c.iter().map(u64::to_string).collect();
                        l += &format!("{nom};{};{};{}\n", lat + 2 - (k / 3) as i32, lon + (k % 3) as i32, c.join(";"));
                    }
                    l += &format!("{nom};fin\n");
                    journal.lock().unwrap().write_all(l.as_bytes()).map_err(|e| e.to_string())?;
                    let mut c = compte.lock().unwrap();
                    c.0 += 1;
                    c.1 += sorties.iter().map(|s| s.1).sum::<usize>();
                    if c.0 % 25 == 0 || c.0 == total {
                        println!("{:>6.0?} : {} tuiles sur {total}, {:.1} Go ecrits", depart.elapsed(), c.0, c.1 as f64 / 1e9);
                    }
                    Ok(())
                });
                if let Err(e) = r {
                    *echec.lock().unwrap() = Some(e);
                    break;
                }
            });
        }
    });
    match echec.into_inner().unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
