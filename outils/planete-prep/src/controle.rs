// planete-prep point lat lon ... : ce que la recette dit d'un point.
// planete-prep controle [terres fonds lacs cotes geoide glace fleuves sommets sol] : les points de controle (lots D4 a D8 et D10) : des lieux dont on connait la reponse.

use crate::gebco::Gebco;
use crate::Dossiers;
use planete_recette::{rivieres, Recette};

pub fn point(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let r = Recette::ouvrir(&d.recette);
    let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    for p in v.chunks_exact(2) {
        let q = r.point(p[0], p[1]).map_err(|e| e.to_string())?;
        println!(
            "{} {} : relief {:.1}, eau {}, niveau {:?}, couverture {}, climat {:?}, roche {:?}, geoide {:.2}, glace {:?}",
            p[0], p[1], q.relief, q.eau, r.niveau(p[0], p[1]).ok().flatten(), q.couverture, r.climat(p[0], p[1]).ok(), r.roche(p[0], p[1]).ok(),
            r.geoide(p[0], p[1]).unwrap_or(f64::NAN), r.glace(p[0], p[1]).ok().flatten()
        );
    }
    Ok(())
}

/// Des terrains plats et connus. Pour un aeroport, l'altitude publiee est celle du point le plus haut de ses pistes : le
/// point peut etre plus bas, et c'est GEBCO, une source independante, qui dit de combien.
pub const TERRES: &[(&str, f64, f64, f64)] = &[
    ("Geneve", 46.2381, 6.1090, 430.0),
    ("Zurich", 47.4647, 8.5492, 432.0),
    ("Paris-Charles-de-Gaulle", 49.0097, 2.5479, 119.0),
    ("Madrid", 40.4722, -3.5609, 609.0),
    ("Munich", 48.3538, 11.7861, 453.0),
    ("Vienne", 48.1103, 16.5697, 183.0),
    ("Ankara", 40.1281, 32.9951, 953.0),
    ("Moscou-Cheremetievo", 55.9726, 37.4146, 190.0),
    ("Novossibirsk", 55.0126, 82.6507, 111.0),
    ("Iakoutsk", 62.0933, 129.7706, 99.0),
    ("Oulan-Bator", 47.8431, 106.7666, 1330.0),
    ("Ouroumtsi", 43.9071, 87.4742, 648.0),
    ("Lhassa", 29.2978, 90.9119, 3570.0),
    ("Katmandou", 27.6966, 85.3591, 1338.0),
    ("Kaboul", 34.5659, 69.2124, 1791.0),
    ("Teheran", 35.4161, 51.1522, 1007.0),
    ("Riyad", 24.9576, 46.6988, 625.0),
    ("Delhi", 28.5665, 77.1031, 237.0),
    ("Tamanrasset", 22.8115, 5.4511, 1377.0),
    ("Bamako", 12.5335, -7.9499, 380.0),
    ("Khartoum", 15.5895, 32.5532, 382.0),
    ("Addis-Abeba", 8.9779, 38.7993, 2334.0),
    ("Nairobi", -1.3192, 36.9278, 1624.0),
    ("Lusaka", -15.3308, 28.4526, 1152.0),
    ("Harare", -17.9318, 31.0928, 1490.0),
    ("Johannesbourg", -26.1392, 28.2460, 1694.0),
    ("Windhoek", -22.4799, 17.4709, 1719.0),
    ("Alice Springs", -23.8067, 133.9022, 545.0),
    ("Denver", 39.8617, -104.6731, 1655.0),
    ("Salt Lake City", 40.7884, -111.9778, 1288.0),
    ("Phoenix", 33.4343, -112.0116, 346.0),
    ("Atlanta", 33.6367, -84.4281, 313.0),
    ("Chicago", 41.9786, -87.9048, 204.0),
    ("Calgary", 51.1139, -114.0203, 1084.0),
    ("Edmonton", 53.3097, -113.5797, 723.0),
    ("Winnipeg", 49.9100, -97.2399, 239.0),
    ("Fairbanks", 64.8151, -147.8661, 134.0),
    ("Mexico", 19.4363, -99.0721, 2230.0),
    ("Bogota", 4.7016, -74.1469, 2548.0),
    ("El Alto", -16.5133, -68.1923, 4061.0),
    ("Brasilia", -15.8711, -47.9186, 1066.0),
    ("Cordoba", -31.3236, -64.2080, 489.0),
    // Sous le niveau de la mer.
    ("Badwater, Vallee de la Mort", 36.2300, -116.7700, -86.0),
    ("Jericho", 31.8560, 35.4600, -258.0),
    ("Tourfan", 42.6500, 89.3000, -150.0),
    // Sur la glace.
    ("Pole Sud", -89.9900, 0.0, 2835.0),
    ("Vostok", -78.4645, 106.8373, 3488.0),
    // La surface de BedMachine et l'air de sa neige tassee ; les 3233 m souvent cites sont au-dessus de l'ellipsoide.
    ("Dome C", -75.1000, 123.3500, 3272.0),
    ("Summit, Groenland", 72.5796, -38.4592, 3210.0),
];

/// Les fonds : le plus profond a 0,15 degre a la ronde.
pub const FONDS: &[(&str, f64, f64, f64)] = &[
    ("Challenger Deep, Mariannes", 11.373, 142.592, -10_935.0),
    ("Horizon Deep, Tonga", -23.258, -174.727, -10_800.0),
    ("Fosse de Porto Rico", 19.710, -67.310, -8_376.0),
    ("Fosse des Kermadec", -31.930, -177.310, -10_047.0),
    ("Calypso Deep, Mediterranee", 36.567, 21.133, -5_267.0),
    ("Molloy Deep, Arctique", 79.137, 2.817, -5_550.0),
];

/// Le niveau des lacs.
pub const LACS: &[(&str, f64, f64, f64)] = &[
    ("Leman", 46.45, 6.55, 372.0),
    ("Mer Morte", 31.50, 35.48, -430.0),
    ("Constance", 47.60, 9.45, 395.0),
    ("Neuchatel", 46.90, 6.85, 429.0),
    ("Mer Caspienne", 42.00, 51.00, -29.0),
    ("Baikal", 53.50, 108.00, 456.0),
    ("Titicaca", -15.80, -69.40, 3812.0),
    ("Victoria", -1.00, 33.00, 1134.0),
    ("Tanganyika", -6.50, 29.80, 773.0),
    ("Superieur", 47.70, -87.50, 183.0),
    ("Michigan", 43.50, -87.00, 176.0),
    ("Tahoe", 39.10, -120.04, 1897.0),
    ("Van", 38.60, 42.90, 1640.0),
];

/// Des points dont on sait s'ils sont dans la mer.
pub const COTES: &[(&str, f64, f64, bool)] = &[
    ("detroit de Gibraltar", 35.95, -5.60, true),
    ("rocher de Gibraltar", 36.13, -5.345, false),
    ("Sognefjord", 61.10, 5.35, true),
    ("Pas de Calais", 51.00, 1.45, true),
    ("Manche, large de Brest", 48.35, -5.50, true),
    ("rade de Brest", 48.33, -4.45, true),
    ("Amsterdam", 52.37, 4.89, false),
    ("polder du Flevoland", 52.45, 5.50, false),
    ("baie de Naples", 40.75, 14.20, true),
    ("golfe du Saint-Laurent", 48.50, -62.00, true),
    ("baie de San Francisco", 37.70, -122.30, true),
    ("Manhattan", 40.78, -73.97, false),
    ("Viti Levu, Fidji", -17.80, 178.00, false),
    ("Guadalcanal", -9.60, 160.15, false),
    ("Bougainville", -6.20, 155.30, false),
    ("detroit de Magellan", -52.65, -69.60, true),
    ("fond de la mer d'Aral", 45.00, 60.20, false),
    ("Singapour", 1.36, 103.82, false),
    ("detroit du Bosphore", 41.195, 29.095, true),
    ("pole Nord", 89.90, 0.0, true),
];

/// Le geoide EGM2008 aux points d'essai publies par la NGA avec son programme de calcul.
const GEOIDE: &[(f64, f64, f64)] = &[(37.0, 241.0, -26.151), (36.0, 242.983333, -29.171), (90.0, 0.0, 14.899), (-90.0, 0.0, -30.150)];

/// Les fleuves suivis d'une source a la mer.
const FLEUVES: &[(&str, f64, f64, f64)] = &[
    ("Rhone", 46.55, 8.37, 500.0),
    ("Nil, depuis le lac Victoria", 0.45, 33.19, 5000.0),
    ("Amazone, depuis l'Apurimac", -15.40, -71.75, 5000.0),
    ("Danube", 47.98, 8.82, 2200.0),
    ("Mississippi", 46.90, -94.40, 3000.0),
    ("Yangtse", 30.00, 99.05, 3500.0),
];

fn km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let m = ((a.1 + b.1) / 2.0).to_radians().cos();
    ((a.0 - b.0) * m).hypot(a.1 - b.1) * 111.2
}

/// Suit une riviere de troncon en troncon : sa longueur, son plus grand saut et ou elle finit.
fn suivre(racine: &std::path::Path, lat: f64, lon: f64) -> Result<(f64, f64, (f64, f64)), String> {
    let case = |la: f64, lo: f64| racine.join("rivieres").join(planete_recette::nom(la.floor() as i32, lo.floor() as i32)).with_extension("epr");
    let deg = |p: &(i32, i32)| (p.0 as f64 / 1e6, p.1 as f64 / 1e6);
    let mut cache: std::collections::HashMap<std::path::PathBuf, std::collections::HashMap<u32, rivieres::Troncon>> = Default::default();
    let mut ouvrir = |c: std::path::PathBuf| -> Result<std::collections::HashMap<u32, rivieres::Troncon>, String> {
        if !cache.contains_key(&c) {
            let t = rivieres::lire(&c).map_err(|e| format!("{} : {e}", c.display()))?;
            cache.insert(c.clone(), t.into_iter().map(|t| (t.id, t)).collect());
        }
        Ok(cache[&c].clone())
    };
    // Le troncon le plus gros a 10 km du depart.
    let t = ouvrir(case(lat, lon))?;
    let mut ici = t
        .values()
        .filter(|t| t.points.iter().any(|p| km(deg(p), (lon, lat)) < 10.0))
        .max_by_key(|t| t.debit)
        .cloned()
        .ok_or("aucune riviere au depart")?;
    let (mut long, mut saut) = (0.0, 0f64);
    loop {
        long += ici.points.windows(2).map(|w| km(deg(&w[0]), deg(&w[1]))).sum::<f64>();
        let fin = deg(ici.points.last().unwrap());
        if ici.aval == 0 {
            return Ok((long, saut, fin));
        }
        // Le suivant touche la fin de celui-ci : il est dans sa case, ou dans une voisine.
        let mut suivant = None;
        for (a, b) in [(0.0, 0.0), (0.01, 0.0), (-0.01, 0.0), (0.0, 0.01), (0.0, -0.01)] {
            if let Ok(t) = ouvrir(case(fin.1 + a, fin.0 + b)) {
                if let Some(t) = t.get(&ici.aval) {
                    suivant = Some(t.clone());
                    break;
                }
            }
        }
        let s = suivant.ok_or_else(|| format!("le troncon {} manque apres {fin:?}", ici.aval))?;
        saut = saut.max(km(fin, deg(&s.points[0])));
        ici = s;
    }
}

/// Relit toute la couverture : chaque classe a, tuile par tuile, le nombre de cases compte dans la source (lot D7).
/// Rend les tuiles relues, les surfaces par classe en km2 et les tuiles qui different.
fn sol(d: &Dossiers) -> Result<(usize, [f64; 11], Vec<String>), String> {
    use rayon::prelude::*;
    const CLASSES: [u8; 11] = [10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 100];
    let bilan = std::fs::read_to_string(d.travail.join("bilan-couverture.csv")).map_err(|e| e.to_string())?;
    // Une tuile refaite apres une coupure a deux lignes : la derniere compte.
    let mut source: std::collections::HashMap<(i32, i32), [u64; 11]> = Default::default();
    for l in bilan.lines().filter(|l| !l.ends_with(";fin")) {
        let c: Vec<i64> = l.split(';').skip(1).map(|c| c.parse().map_err(|_| format!("bilan : {l}"))).collect::<Result<_, _>>()?;
        if c.len() != 13 {
            return Err(format!("bilan : {l}"));
        }
        source.insert((c[0] as i32, c[1] as i32), std::array::from_fn(|k| c[k + 2] as u64));
    }
    let tuiles: Vec<_> = source.into_iter().collect();
    let lues: Vec<(f64, [u64; 11], Option<String>)> = tuiles
        .par_iter()
        .with_max_len(1)
        .map(|&((la, lo), voulu)| {
            let c = d.recette.join("couverture").join(planete_recette::nom(la, lo));
            let mut h = [0u64; 256];
            match planete_recette::Tuile::ouvrir(&c).and_then(|t| t.tout::<u8>()) {
                Ok(v) => v.iter().for_each(|&c| h[c as usize] += 1),
                // Une tuile sans donnee n'a pas de fichier.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && voulu == [0; 11] => {}
                Err(e) => return (0.0, [0; 11], Some(format!("{} : {e}", c.display()))),
            }
            let lu = CLASSES.map(|c| h[c as usize]);
            let km2 = (111.195 / 12_000.0f64).powi(2) * (la as f64 + 0.5).to_radians().cos();
            (km2, lu, (lu != voulu).then(|| format!("{la} {lo} : {lu:?} au lieu de {voulu:?}")))
        })
        .collect();
    let mut km2 = [0.0; 11];
    lues.iter().for_each(|(a, n, _)| (0..11).for_each(|k| km2[k] += a * n[k] as f64));
    Ok((lues.len(), km2, lues.into_iter().filter_map(|l| l.2).collect()))
}

/// Les marches de plus de 20 m entre deux points voisins des cotes, dans les tuiles que le bilan du relief signale
/// (lot D6) : entre deux points de mer (le raccord y est pour quelque chose), et entre la terre et la mer.
fn marches(d: &Dossiers) -> Result<Vec<(i32, i32, [usize; 2], [f32; 2])>, String> {
    use planete_recette::{nom, Tuile};
    use rayon::prelude::*;
    let bilan = std::fs::read_to_string(d.travail.join("bilan-relief.csv")).map_err(|e| e.to_string())?;
    let vues: std::collections::BTreeSet<(i32, i32)> = bilan
        .lines()
        .map(|l| l.split(';').collect::<Vec<_>>())
        .filter(|c| c.len() == 8 && c[5] != "0")
        .filter_map(|c| Some((c[0].parse().ok()?, c[1].parse().ok()?)))
        .collect();
    vues.into_par_iter()
        .map(|(la, lo)| {
            let lire = |calque: &str| Tuile::ouvrir(&d.recette.join(calque).join(nom(la, lo)));
            let (r, e) = (lire("relief").map_err(|e| e.to_string())?, lire("eau").map_err(|e| e.to_string())?);
            let l = r.largeur;
            let (h, eau) = (r.tout::<i16>().map_err(|e| e.to_string())?, e.tout::<u32>().map_err(|e| e.to_string())?);
            let (mut n, mut pire) = ([0; 2], [0f32; 2]);
            for k in 0..h.len() - l {
                for v in [k + 1, k + l] {
                    if (v == k + 1 && v % l == 0) || eau[k] > 1 || eau[v] > 1 || eau[k] + eau[v] == 0 {
                        continue;
                    }
                    let m = (h[k] as f32 - h[v] as f32).abs() / 2.0;
                    if m > 20.0 {
                        let q = (eau[k] != eau[v]) as usize;
                        n[q] += 1;
                        pire[q] = pire[q].max(m);
                    }
                }
            }
            Ok((la, lo, n, pire))
        })
        .collect()
}

pub fn raccords(d: &Dossiers) -> Result<(), String> {
    let mut m = marches(d)?;
    for (q, quoi) in ["entre deux points de mer", "entre terre et mer"].iter().enumerate() {
        println!("{quoi} : {} marches de plus de 20 m, dans {} tuiles", m.iter().map(|t| t.2[q]).sum::<usize>(), m.iter().filter(|t| t.2[q] > 0).count());
        m.sort_by(|a, b| b.3[q].total_cmp(&a.3[q]));
        for t in m.iter().take(6) {
            println!("   {} {} : {} marches, la pire {:.0} m", t.0, t.1, t.2[q], t.3[q]);
        }
    }
    Ok(())
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let veut = |n: &str| args.is_empty() || args.iter().any(|a| a == n);
    let r = Recette::ouvrir(&d.recette);
    let (mut bons, mut faux) = (0, 0);
    let mut dire = |bon: bool, quoi: String| {
        if bon {
            bons += 1;
        } else {
            faux += 1;
        }
        println!("{} {quoi}", if bon { "  bon " } else { "* FAUX" });
    };
    let e = |e: std::io::Error| e.to_string();
    if veut("terres") {
        println!("Terres (a 15 m de l'altitude publiee ou, si le lieu est en pente, de GEBCO)");
        let g = Gebco::ouvrir(&d.travail)?;
        for &(n, la, lo, z) in TERRES {
            let h = r.relief(la, lo).map_err(e)?;
            let sec = r.eau(la, lo).map_err(e)? == 0;
            let q = g.a(la, lo) as f64;
            // Plus bas que le point le plus haut, jamais plus haut.
            let bon = (h - z).abs() <= 15.0 || (h < z && h > z - 40.0 && (h - q).abs() <= 15.0);
            dire(bon && sec, format!("{n:<28} {z:>7.0} m ; recette {h:>7.1} m ({:+.1}) ; GEBCO {q:.0} m{}", h - z, if sec { "" } else { " SOUS L'EAU" }));
        }
    }
    if veut("fonds") {
        println!("Fonds (200 m pres)");
        for &(n, la, lo, z) in FONDS {
            let mut h = f64::MAX;
            for j in -36..=36 {
                for i in -36..=36 {
                    h = h.min(r.relief(la + j as f64 / 240.0, lo + i as f64 / 240.0).map_err(e)?);
                }
            }
            dire((h - z).abs() <= 200.0, format!("{n:<28} {z:>7.0} m ; recette {h:>7.0} m ({:+.0})", h - z));
        }
    }
    if veut("lacs") {
        println!("Lacs (niveau exact, fond sous la surface)");
        for &(n, la, lo, z) in LACS {
            let v = r.niveau(la, lo).map_err(e)?;
            let h = r.relief(la, lo).map_err(e)?;
            dire(v == Some(z) && h < z, format!("{n:<28} {z:>7.0} m ; recette {v:?}, fond a {h:.0} m"));
        }
    }
    if veut("cotes") {
        println!("Cotes");
        for &(n, la, lo, mer) in COTES {
            let v = r.eau(la, lo).map_err(e)?;
            dire((v == 1) == mer, format!("{n:<28} {} ; recette : eau {v}, relief {:.1}", if mer { "mer" } else { "terre" }, r.relief(la, lo).map_err(e)?));
        }
    }
    if veut("geoide") {
        println!("Geoide (5 cm pres)");
        for &(la, lo, z) in GEOIDE {
            let h = r.geoide(la, lo).map_err(e)?;
            dire((h - z).abs() <= 0.05, format!("{la} {lo} : {z:.3} m ; recette {h:.3} m"));
        }
    }
    if veut("glace") {
        println!("Glace");
        for (n, la, lo, z, tol) in [("Pole Sud", -90.0, 0.0, 2800.0, 150.0), ("Summit, Groenland", 72.58, -38.46, 3050.0, 100.0), ("lac Vostok", -78.4645, 106.8373, 3750.0, 200.0)] {
            let g = r.glace(la, lo).map_err(e)?;
            dire(g.is_some_and(|g| (g.epaisseur - z).abs() <= tol), format!("{n:<28} environ {z} m de glace ; recette {g:?}"));
        }
    }
    if veut("fleuves") {
        println!("Fleuves (continus jusqu'a la mer)");
        for &(n, la, lo, mini) in FLEUVES {
            match suivre(&d.recette, la, lo) {
                Ok((long, saut, fin)) => {
                    let mut mer = false;
                    for j in -20..=20 {
                        for i in -20..=20 {
                            mer |= r.eau(fin.1 + j as f64 * 0.005, fin.0 + i as f64 * 0.005).map_err(e)? == 1;
                        }
                    }
                    dire(mer && saut < 1.0 && long > mini, format!("{n:<28} {long:.0} km, plus grand saut {:.0} m, finit en {:.2} {:.2}, mer a 10 km : {mer}", saut * 1000.0, fin.1, fin.0));
                }
                Err(e) => dire(false, format!("{n} : {e}")),
            }
        }
    }
    if veut("sommets") {
        println!("Sommets (altitude officielle presente, et ce qu'en dit le relief)");
        let s = std::fs::read_to_string(d.recette.join("sommets.tsv")).map_err(e)?;
        let sommets: Vec<Vec<&str>> = s.lines().skip(1).map(|l| l.split('\t').collect()).collect();
        for (n, la, lo, z) in [
            ("Everest", 27.9881, 86.9250, 8849.0),
            ("K2", 35.8825, 76.5133, 8611.0),
            ("Aconcagua", -32.6532, -70.0109, 6961.0),
            ("Denali", 63.0695, -151.0074, 6190.0),
            ("Kilimandjaro", -3.0758, 37.3533, 5895.0),
            ("Mont Blanc", 45.8326, 6.8652, 4806.0),
            ("Cervin", 45.9763, 7.6586, 4478.0),
            ("Fuji", 35.3606, 138.7274, 3776.0),
            ("Mont Rainier", 46.8529, -121.7604, 4392.0),
            ("Teide", 28.2723, -16.6423, 3715.0),
            ("Aoraki", -43.5950, 170.1418, 3724.0),
            ("Mauna Kea", 19.8207, -155.4681, 4207.0),
            ("Elbrouz", 43.3499, 42.4453, 5642.0),
                ("Massif Vinson", -78.5254, -85.6172, 4892.0),
        ] {
            let pres = sommets
                .iter()
                .filter_map(|c| Some((c[1].parse::<f64>().ok()?, c[2].parse::<f64>().ok()?, c[3].parse::<f64>().ok()?, c[4])))
                .filter(|c| km((c.1, c.0), (lo, la)) < 2.5)
                .min_by(|a, b| (a.2 - z).abs().total_cmp(&(b.2 - z).abs()));
            let mut h = f64::MIN;
            for j in -36..=36 {
                for i in -36..=36 {
                    h = h.max(r.relief(la + j as f64 / 3600.0, lo + i as f64 / 3600.0).map_err(e)?);
                }
            }
            dire(pres.is_some_and(|p| (p.2 - z).abs() <= 50.0), format!("{n:<28} {z:>5.0} m ; liste {:?} ; relief {h:.0} m ({:+.0})", pres.map(|p| (p.2, p.3)), h - z));
        }
    }
    // Longue (toute la couverture est relue) : seulement si on la demande.
    if args.iter().any(|a| a == "sol") {
        println!("Couverture du sol (memes surfaces que la source)");
        let (n, km2, fautes) = sol(d)?;
        for (c, a) in ["arbres", "buissons", "herbe", "champs", "bati", "sol nu", "neige et glace", "eau", "marais", "mangroves", "mousses"].iter().zip(km2) {
            println!("       {c:<16} {:>8.2} millions de km2", a / 1e6);
        }
        dire(fautes.is_empty(), format!("{n} tuiles relues, {} differentes {:?}", fautes.len(), &fautes[..fautes.len().min(5)]));
    }
    println!("{bons} bons, {faux} faux");
    if faux > 0 {
        return Err(format!("{faux} points de controle hors tolerance"));
    }
    Ok(())
}
