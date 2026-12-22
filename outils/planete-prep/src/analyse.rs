// planete-prep analyse : un tour de GEDTM30 a 4 secondes (l'apercu 2 du fichier), avant la conversion, pour savoir a
// quelle hauteur il met chaque lac : l'eau et ses rives se posent alors au meme niveau.
//
// Sortie : travail/niveaux.bin (pour chaque lac : son niveau, et ce qu'il faut ajouter au relief de ses rives).
//
// Un essai a compare GEDTM30 a GEBCO sur toute la Terre, pour le corriger la ou ils s'ecartent sur de grandes etendues.
// Les altitudes d'HydroLAKES ont tranche : c'est GEBCO qui se trompe (fiche 03, section 7). On ne corrige donc rien,
// sauf ce que GEDTM30 ecrete (`redresser`).

use crate::gebco::Gebco;
use crate::lacs::{Fenetre, Lac, Lacs};
use crate::sonde::GEDTM30;
use crate::tiff::{reels, Tiff};
use crate::Dossiers;
use rayon::prelude::*;
use std::path::Path;
use std::sync::Mutex;

/// GEDTM30 ne descend jamais sous -320 m : la mer Morte et ses rives y sont a plat, cent metres trop haut. En approchant
/// de cette borne, on passe a GEBCO, qui descend jusqu'au bout.
pub fn redresser(h: f32, gebco: impl FnOnce() -> f32) -> f32 {
    if h > -315.0 {
        return h;
    }
    let t = ((-315.0 - h) / 4.0).min(1.0);
    h + (gebco().min(h) - h) * t
}

/// Les niveaux officiels des lacs connus, en metres : (nom HydroLAKES, aire minimale, niveau).
/// Les autres lacs prennent la hauteur que GEDTM30 leur donne, une fois corrige.
const NIVEAUX: &[(&str, f32, f32)] = &[
    ("Caspian Sea", 1e5, -29.0),
    ("Superior", 5e4, 183.0),
    ("Michigan", 5e4, 176.0),
    ("Huron", 5e4, 176.0),
    ("Erie", 2e4, 174.0),
    ("Ontario", 1e4, 75.0),
    ("Victoria", 5e4, 1134.0),
    ("Tanganyika", 2e4, 773.0),
    ("Malawi", 2e4, 474.0),
    ("Baikal", 2e4, 456.0),
    ("Great Bear", 2e4, 156.0),
    ("Great Slave", 2e4, 156.0),
    ("Winnipeg", 2e4, 217.0),
    ("Ladoga", 1e4, 5.0),
    ("Onega", 8e3, 33.0),
    ("Titicaca", 5e3, 3812.0),
    ("Issyk Kul", 5e3, 1607.0),
    // Deux bras de la Caspienne, qu'HydroLAKES compte a part.
    ("Kara-Bogaz-Gol", 1e4, -29.0),
    ("Kaydak", 3e3, -29.0),
    ("Van", 3e3, 1640.0),
    ("Dead Sea", 500.0, -430.0),
    ("Geneva", 500.0, 372.0),
    ("Constance", 400.0, 395.0),
    ("Neuchatel", 200.0, 429.0),
    ("Tahoe", 400.0, 1897.0),
];

/// Le niveau de chaque lac, et ce qu'il faut ajouter au relief de ses rives pour qu'elles le rejoignent.
pub fn niveaux(travail: &Path, lacs: &Lacs) -> Result<Vec<(f32, f32)>, String> {
    let b = std::fs::read(travail.join("niveaux.bin")).map_err(|e| format!("niveaux.bin : {e} (lancer `analyse`)"))?;
    let n: Vec<(f32, f32)> = reels(&b).chunks_exact(2).map(|c| (c[0], c[1])).collect();
    if n.len() != lacs.lacs.len() {
        return Err("niveaux.bin ne va pas avec HydroLAKES".into());
    }
    // La table des niveaux officiels peut avoir change depuis l'analyse : elle s'applique ici.
    Ok(n.into_iter().zip(&lacs.lacs).map(|((n, d), l)| officiel(l).map_or((n, d), |o| (o, o - (n - d)))).collect())
}

fn officiel(l: &Lac) -> Option<f32> {
    NIVEAUX.iter().find(|o| l.nom.eq_ignore_ascii_case(o.0) && l.aire >= o.1).map(|o| o.2)
}

fn mediane(v: &mut [f32]) -> f32 {
    let m = v.len() / 2;
    *v.select_nth_unstable_by(m, f32::total_cmp).1
}

pub fn lance(d: &Dossiers) -> Result<(), String> {
    let depart = std::time::Instant::now();
    let t = Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?;
    let g = Gebco::ouvrir(&d.travail)?;
    let lacs = Lacs::ouvrir(&d.travail)?;
    println!("{} lacs lus en {:.0?}", lacs.lacs.len(), depart.elapsed());
    let n = 2;
    let im = &t.images[n];
    let pas = 1_296_009.0 / 3600.0 / im.largeur as f64;
    let mut blocs: Vec<(usize, usize)> = (0..im.rangees())
        .flat_map(|y| (0..im.colonnes()).map(move |x| (x, y)))
        .filter(|&(x, y)| im.place(x, y).1 != 21_607) // les tuiles vides
        .collect();
    blocs.sort_by_key(|&(x, y)| im.place(x, y).0);
    // Par lac : la hauteur de quelques points de sa surface.
    let points: Mutex<Vec<(u32, f32)>> = Mutex::new(Vec::new());
    // Le disque se lit dans l'ordre, par un seul fil a la fois ; le calcul se fait en parallele.
    let suite = Mutex::new(blocs.iter());
    rayon::scope(|s| {
        for _ in 0..rayon::current_num_threads() {
            s.spawn(|_| loop {
                let (tx, ty, brut) = {
                    let mut suite = suite.lock().unwrap();
                    let Some(&(tx, ty)) = suite.next() else { break };
                    (tx, ty, t.brute(n, tx, ty).expect("lecture de GEDTM30"))
                };
                let f = Fenetre {
                    lat: 85.00125 - ((ty * im.th) as f64 + 0.5) * pas,
                    lon: -180.00125 + ((tx * im.tl) as f64 + 0.5) * pas,
                    py: pas,
                    px: pas,
                    l: im.tl,
                    h: im.th,
                };
                let mut eau = vec![0u32; f.l * f.h];
                if !lacs.peindre(&f, &mut eau) {
                    continue;
                }
                let v = reels(&im.decoder(&brut, ty).expect("tuile de GEDTM30"));
                let mut p = Vec::new();
                for (k, &e) in eau.iter().enumerate().filter(|(k, e)| **e > 0 && v[*k].abs() < 1e30) {
                    // Environ 300 points par lac suffisent, meme pour les plus grands.
                    let un_sur = (lacs.lacs[e as usize - 1].aire as f64 / 0.015 / 300.0).max(1.0) as u64;
                    if ((k as u64 * 2_654_435_761 + tx as u64 * 7919) >> 7) % un_sur == 0 {
                        let (lat, lon) = (f.lat - (k / f.l) as f64 * pas, f.lon + (k % f.l) as f64 * pas);
                        p.push((e - 1, redresser(v[k], || g.a(lat, lon))));
                    }
                }
                points.lock().unwrap().extend(p);
            });
        }
    });
    println!("lecture finie en {:.0?}", depart.elapsed());

    let mut points = points.into_inner().unwrap();
    println!("{} points de lacs", points.len());
    points.par_sort_unstable_by_key(|p| p.0);
    let mut niveaux = vec![(f32::NAN, 0f32); lacs.lacs.len()];
    let mut v = Vec::new();
    for g in points.chunk_by(|a, b| a.0 == b.0) {
        let m = mediane(&mut g.iter().map(|p| p.1).collect::<Vec<_>>());
        let lac = &lacs.lacs[g[0].0 as usize];
        let niveau = officiel(lac).unwrap_or((m * 2.0).round() / 2.0);
        niveaux[g[0].0 as usize] = (niveau, niveau - m);
        if let Some(o) = officiel(lac) {
            println!("{:<14} officiel {o:>6} ; GEDTM30 {m:>7.1} ; HydroLAKES {:>5}", lac.nom, lac.altitude);
        }
        if lac.aire >= 1.0 {
            v.push(m - lac.altitude);
        }
    }
    // Les lacs que GEDTM30 ne connait pas (il y voit la mer) gardent l'altitude d'HydroLAKES.
    println!("{} lacs sans point dans GEDTM30", niveaux.iter().filter(|n| n.0.is_nan()).count());
    v.sort_by(f32::total_cmp);
    let q = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
    println!(
        "lacs de plus de 1 km2, GEDTM30 moins HydroLAKES : 1 % {:.1} ; 10 % {:.1} ; milieu {:.1} ; 90 % {:.1} ; 99 % {:.1}",
        q(0.01),
        q(0.1),
        q(0.5),
        q(0.9),
        q(0.99)
    );
    let b: Vec<u8> = niveaux.iter().flat_map(|n| [n.0, n.1]).flat_map(f32::to_le_bytes).collect();
    std::fs::write(d.travail.join("niveaux.bin"), b).map_err(|e| format!("niveaux.bin : {e}"))?;
    println!("fini en {:.0?}", depart.elapsed());
    Ok(())
}
