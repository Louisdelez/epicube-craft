// planete-prep horizon : les niveaux grossiers de l'horizon (lot D11) ; espace : une image de la Terre faite avec eux seuls.
// planete-prep colonnes : mesure le terrain du jeu (`planete_recette::terrain`) et le compare aux points de controle.

use crate::planete::globe;
use crate::{controle, Dossiers};
use crate::planete::horizon::{pi, Avance, Donnees, Tuile, AVANCE, L, MAGIE, N};
use planete_recette::milieu::{self, Matiere};
use planete_recette::terrain::{Colonne, Loupe, Terrain};
use rayon::prelude::*;
use std::io::{Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// Une tuile en cours : ses hauteurs, et la part de chaque aspect (sur 1).
struct Brute {
    h: Vec<f32>,
    /// Les aspects de chaque point et leurs parts, le plus present d'abord.
    p: Vec<Vec<(u8, f32)>>,
}

fn colonne(l: &mut Loupe, t: Tuile, i: i32, j: i32) -> Result<Colonne, String> {
    let (x, z) = t.point(i, j);
    let q = globe::direction(x, z);
    let (la, lo) = globe::latlon(q);
    l.colonne(la, lo, (q * globe::RAYON).to_array()).map_err(|e| e.to_string())
}

fn emballer(b: &Brute) -> Vec<u8> {
    let m = b.p.iter().map(|p| {
        let (a, c) = (p[0], p.get(1).copied().unwrap_or((p[0].0, 0.0)));
        [a.0, c.0, (a.1 / (a.1 + c.1) * 255.0).round() as u8]
    });
    Donnees { h: b.h.iter().map(|h| h.round() as i16).collect(), m: m.collect() }.emballer()
}

/// Un fichier de niveau qui s'ecrit : les tuiles a la suite, leurs places gardees pour la fin.
struct Sortie {
    f: Mutex<(std::fs::File, u64)>,
    places: Vec<std::sync::atomic::AtomicU64>,
}

fn faire(t: Tuile, te: &Terrain, l: &mut Loupe, s: &[Sortie], faites: &AtomicUsize) -> Result<Brute, String> {
    let mut b = Brute { h: vec![0.0; L * L], p: vec![Vec::new(); L * L] };
    if t.niveau == AVANCE {
        for j in -1..=N as i32 + 1 {
            for i in -1..=N as i32 + 1 {
                let c = colonne(l, t, i, j)?;
                let (part, haut) = c.arbres();
                let part = part as f32 / 100.0;
                b.h[pi(i, j)] = c.haut as f32 + part * haut as f32;
                b.p[pi(i, j)] = if part > 0.0 { vec![(milieu::foret(c.milieu), part), (c.aspect(), 1.0 - part)] } else { vec![(c.aspect(), 1.0)] };
            }
        }
        l.vider();
        faites.fetch_add(1, Ordering::Relaxed);
    } else {
        let e = t.enfants();
        let e: Vec<Brute> = if t.niveau < 5 {
            e.par_iter().map(|e| faire(*e, te, &mut te.loupe(), s, faites)).collect::<Result<_, _>>()?
        } else {
            e.iter().map(|e| faire(*e, te, l, s, faites)).collect::<Result<_, _>>()?
        };
        let n = N as i32;
        for j in -1..=n + 1 {
            for i in -1..=n + 1 {
                // Le point des enfants a la meme place, et ses voisins, de moins en moins.
                let (x, z) = (i * 2, j * 2);
                let (a, c) = ((x > n) as i32, (z > n) as i32);
                let q = &e[(a + c * 2) as usize];
                let (x, z) = (x - a * n, z - c * n);
                let mut total = 0.0;
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        let (px, pz) = ((x + dx).clamp(-1, n + 1), (z + dz).clamp(-1, n + 1));
                        let w = [1.0, 2.0, 1.0][(dx + 1) as usize] * [1.0, 2.0, 1.0][(dz + 1) as usize];
                        total += w;
                        b.h[pi(i, j)] += w * q.h[pi(px, pz)];
                        let ici = &mut b.p[pi(i, j)];
                        for &(m, v) in &q.p[pi(px, pz)] {
                            match ici.iter_mut().find(|e| e.0 == m) {
                                Some(e) => e.1 += w * v,
                                None => ici.push((m, w * v)),
                            }
                        }
                    }
                }
                b.h[pi(i, j)] /= total;
                // Les plus presents d'abord ; les autres ne se verraient pas.
                let ici = &mut b.p[pi(i, j)];
                ici.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                ici.truncate(12);
                let total: f32 = ici.iter().map(|e| e.1).sum();
                ici.iter_mut().for_each(|e| e.1 /= total);
            }
        }
    }
    let o = emballer(&b);
    let s = &s[t.niveau as usize];
    let place = {
        let mut f = s.f.lock().unwrap();
        f.0.write_all(&o).map_err(|e| e.to_string())?;
        f.1 += o.len() as u64;
        f.1 - o.len() as u64
    };
    s.places[t.rang()].store(place | (o.len() as u64) << 40, Ordering::Relaxed);
    Ok(b)
}

/// `horizon [face niveau x z]` : tout, ou le temps d'une seule tuile et de ses enfants.
pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string();
    let te = Terrain::ouvrir_avec(&d.recette, 3 << 30, false).map_err(e)?;
    let essai: Vec<u32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let dossier = if essai.is_empty() { d.horizon.clone() } else { d.travail.join("horizon-essai") };
    std::fs::create_dir_all(&dossier).map_err(e)?;
    let sorties: Vec<Sortie> = (0..=AVANCE)
        .map(|l| {
            let n = 6usize << (2 * l);
            let mut f = std::fs::File::create(dossier.join(crate::planete::horizon::nom(l)))?;
            f.write_all(MAGIE)?;
            f.write_all(&(l as u32).to_le_bytes())?;
            f.write_all(&vec![0u8; n * 8])?;
            Ok(Sortie { f: Mutex::new((f, 8 + n as u64 * 8)), places: (0..n).map(|_| Default::default()).collect() })
        })
        .collect::<Result<_, _>>()
        .map_err(e)?;
    let racines: Vec<Tuile> = match essai[..] {
        [f, n, x, z] => vec![Tuile { face: f as u8, niveau: n as u8, x, z }],
        _ => (0..6).map(|face| Tuile { face, niveau: 0, x: 0, z: 0 }).collect(),
    };
    let faites = AtomicUsize::new(0);
    let total: usize = racines.iter().map(|t| 1usize << (2 * (AVANCE - t.niveau))).sum();
    let debut = Instant::now();
    let fini = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| -> Result<(), String> {
        s.spawn(|| {
            let mut k = 0;
            while !fini.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(500));
                k += 1;
                if k % 60 == 0 {
                    let n = faites.load(Ordering::Relaxed);
                    println!("{n} tuiles sur {total}, {:.0} min", debut.elapsed().as_secs_f64() / 60.0);
                }
            }
        });
        let r = racines.par_iter().try_for_each(|t| faire(*t, &te, &mut te.loupe(), &sorties, &faites).map(|_| ()));
        fini.store(true, Ordering::Relaxed);
        r
    })?;
    for s in &sorties {
        let mut f = s.f.lock().unwrap();
        f.0.seek(SeekFrom::Start(8)).map_err(e)?;
        let b: Vec<u8> = s.places.iter().flat_map(|p| p.load(Ordering::Relaxed).to_le_bytes()).collect();
        f.0.write_all(&b).map_err(e)?;
        f.0.sync_all().map_err(e)?;
        println!("{} tuiles, {:.1} Mo", s.places.len(), f.1 as f64 / 1e6);
    }
    println!("fini en {:.1} min", debut.elapsed().as_secs_f64() / 60.0);
    Ok(())
}

/// La couleur d'un aspect, vue de loin : les images de `espace` et de `vue`, pas celles du jeu.
fn couleur(a: u8) -> [f64; 3] {
    use Matiere::*;
    if a >= milieu::ASPECTS {
        let (m, foret) = ((a - milieu::ASPECTS) / 2, a % 2 == 1);
        let v: [f64; 3] = match m {
            _ if milieu::desert(m) => [150.0, 140.0, 80.0],
            milieu::AMAZONIE | milieu::CONGO | milieu::JUNGLE_ASIE | milieu::MATA => [70.0, 145.0, 45.0],
            milieu::SAVANE | milieu::CERRADO | milieu::MOUSSON | milieu::SAVANE_AUSTRALE | milieu::DECCAN => [160.0, 155.0, 70.0],
            milieu::SAHEL | milieu::BUSH | milieu::STEPPE | milieu::GRANDES_PLAINES | milieu::PATAGONIE => [165.0, 155.0, 85.0],
            milieu::MEDITERRANEE | milieu::CALIFORNIE => [135.0, 145.0, 75.0],
            _ if milieu::froid(m) => [115.0, 135.0, 85.0],
            _ => [95.0, 150.0, 65.0],
        };
        return if foret { v.map(|c| c * 0.55) } else { v };
    }
    match milieu::MATIERES[a as usize] {
        Mer => [22.0, 52.0, 110.0],
        Lac => [38.0, 80.0, 130.0],
        Terre | Humus => [112.0, 84.0, 56.0],
        Sable | GresCreme => [214.0, 198.0, 146.0],
        SableCorail => [234.0, 229.0, 216.0],
        Gravier => [136.0, 128.0, 122.0],
        Neige => [240.0, 244.0, 250.0],
        Glace => [176.0, 206.0, 240.0],
        GlaceBleue => [130.0, 175.0, 235.0],
        Mousse => [100.0, 122.0, 52.0],
        Vase | Tourbe => [70.0, 60.0, 54.0],
        Argile => [150.0, 156.0, 168.0],
        TerreRouge | SableRouge | GresRouge => [186.0, 98.0, 50.0],
        TerreAride => [156.0, 126.0, 88.0],
        Sel | Gypse | Marbre => [232.0, 230.0, 224.0],
        Calcaire | CalcaireJaune | Molasse => [186.0, 180.0, 160.0],
        Basalte | ArdoiseNoire => [70.0, 70.0, 76.0],
        _ => [128.0, 124.0, 120.0],
    }
}

fn image(sortie: &str, l: usize, h: usize, pixels: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(sortie).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), l as u32, h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut w| w.write_image_data(pixels)).map_err(|e| e.to_string())
}

/// `vue lat lon metres image.png [coupe]` : le terrain du jeu vu du ciel, ou sa coupe d'ouest en est.
pub fn vue(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let v: Vec<f64> = args.iter().take(3).filter_map(|a| a.parse().ok()).collect();
    let ([lat, lon, metres], Some(sortie)) = (&v[..], args.get(3)) else { return Err("vue lat lon metres image.png [coupe]".into()) };
    let t = Terrain::ouvrir(&d.recette).map_err(|e| e.to_string())?;
    let n = 900usize;
    let c = globe::direction_latlon(*lat, *lon);
    let est = glam::DVec3::Z.cross(c).normalize();
    let nord = c.cross(est);
    let pas = metres / n as f64;
    let col = |l: &mut Loupe, x: f64, y: f64| -> Colonne {
        let q = (c * globe::RAYON + est * x + nord * y).normalize();
        let (la, lo) = globe::latlon(q);
        l.colonne(la, lo, (q * globe::RAYON).to_array()).expect("recette illisible")
    };
    let debut = Instant::now();
    if args.get(4).is_some() {
        let mut l = t.loupe();
        let cols: Vec<Colonne> = (0..n).map(|x| col(&mut l, (x as f64 - n as f64 / 2.0) * pas, 0.0)).collect();
        let haut = cols.iter().map(|c| c.haut).max().unwrap() as f64 + 8.0 * pas;
        let pixels: Vec<u8> = (0..600 * n).flat_map(|k| cols[k % n].matiere((haut - (k / n) as f64 * pas).floor() as i32).map_or([170, 205, 240], |m| couleur(m as u8).map(|c| c as u8))).collect();
        return image(sortie, n, 600, &pixels);
    }
    let lignes: Vec<Vec<Colonne>> = (0..n).into_par_iter().map(|y| { let mut l = t.loupe(); (0..n).map(|x| col(&mut l, (x as f64 - n as f64 / 2.0) * pas, (n as f64 / 2.0 - y as f64) * pas)).collect() }).collect();
    let mut compte: std::collections::BTreeMap<(u8, u8), usize> = Default::default();
    let pixels: Vec<u8> = (0..n * n)
        .flat_map(|k| {
            let (x, y) = (k % n, k / n);
            let c = &lignes[y][x];
            *compte.entry((c.milieu, c.dessus() as u8)).or_default() += 1;
            let h = |x: usize, y: usize| lignes[y.min(n - 1)][x.min(n - 1)].haut as f64;
            let ombre = (1.0 + ((h(x + 1, y) - h(x.max(1) - 1, y)) - (h(x, y + 1) - h(x, y.max(1) - 1))) / (4.0 * pas.max(1.0))).clamp(0.45, 1.5);
            let (part, _) = c.arbres();
            let (a, f) = (couleur(c.aspect()), couleur(milieu::foret(c.milieu)));
            let arbre = (x * 7919 + y * 104_729 + x * y * 31) % 100 < part as usize;
            std::array::from_fn::<u8, 3, _>(|i| (if arbre { f[i] } else { a[i] } * ombre).clamp(0.0, 255.0) as u8)
        })
        .collect();
    let mut compte: Vec<_> = compte.into_iter().collect();
    compte.sort_by_key(|c| std::cmp::Reverse(c.1));
    println!("{lat} {lon} : {:.1} s ; {}", debut.elapsed().as_secs_f64(), compte.iter().take(9).map(|((m, d), k)| format!("milieu {m} {:?} {} %", milieu::MATIERES[*d as usize], k * 100 / (n * n))).collect::<Vec<_>>().join(", "));
    let hauts = lignes.iter().flatten().map(|c| c.haut);
    println!("hauteurs de {} a {}", hauts.clone().min().unwrap(), hauts.max().unwrap());
    image(sortie, n, n, &pixels)
}

/// `espace lat lon km image.png` : la Terre vue de cette hauteur au-dessus de ce point, avec les seules tuiles de
/// l'horizon calculees d'avance.
pub fn espace(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let v: Vec<f64> = args.iter().take(3).filter_map(|a| a.parse().ok()).collect();
    let ([lat, lon, km], Some(sortie)) = (&v[..], args.get(3)) else { return Err("espace lat lon km image.png".into()) };
    let a = Avance::ouvrir(&d.horizon).map_err(|e| e.to_string())?;
    let n = 1000usize;
    let c = globe::direction_latlon(*lat, *lon);
    let oeil = c * (globe::RAYON + km * 1000.0);
    let est = glam::DVec3::Z.cross(c).normalize();
    let nord = c.cross(est);
    // La planete remplit l'image.
    let champ = (globe::RAYON / oeil.length()).asin().tan() * 1.04;
    let soleil = (c + est * 0.7 + nord * 0.35).normalize();
    let garde: Mutex<std::collections::HashMap<Tuile, std::sync::Arc<Donnees>>> = Default::default();
    let pixels: Vec<u8> = (0..n * n)
        .into_par_iter()
        .flat_map_iter(|k| {
            let (x, y) = ((k % n) as f64 / n as f64 * 2.0 - 1.0, 1.0 - (k / n) as f64 / n as f64 * 2.0);
            let r = (-c + est * x * champ + nord * y * champ).normalize();
            let b = oeil.dot(r);
            let q = b * b - (oeil.length_squared() - globe::RAYON * globe::RAYON);
            if q < 0.0 {
                return [4u8, 5, 10];
            }
            let loin = -b - q.sqrt();
            let p = (oeil + r * loin).normalize();
            // Le niveau dont une case fait un pixel.
            let pixel = loin * champ * 2.0 / n as f64;
            let l = ((globe::COTE as f64 / N as f64 / pixel).log2().ceil().clamp(0.0, AVANCE as f64)) as u8;
            let (gx, gz) = globe::colonne(p);
            let f = globe::face_de_x(gx);
            let cases = (N as f64) * (1u64 << l) as f64;
            let (u, w) = ((gx - f as f64 * globe::PAS as f64) / globe::COTE as f64 * cases, gz / globe::COTE as f64 * cases);
            let (u, w) = (u.clamp(0.0, cases - 1.0) as u32, w.clamp(0.0, cases - 1.0) as u32);
            let t = Tuile { face: f as u8, niveau: l, x: u / N as u32, z: w / N as u32 };
            let pris = garde.lock().unwrap().get(&t).cloned();
            let dn = pris.unwrap_or_else(|| {
                let dn = std::sync::Arc::new(a.lire(t).and_then(|b| Donnees::deballer(&b)).expect("tuile illisible"));
                garde.lock().unwrap().insert(t, dn.clone());
                dn
            });
            let (i, j) = ((u % N as u32) as i32, (w % N as u32) as i32);
            let m = dn.m[pi(i, j)];
            let part = m[2] as f64 / 255.0;
            let (ca, cb) = (couleur(m[0]), couleur(m[1]));
            // La pente eclaire le relief, comme le jeu le fera.
            let h = |i, j| dn.h[pi(i, j)] as f64;
            let (gx, gz) = ((h(i + 1, j) - h(i - 1, j)) / (2.0 * t.pas()), (h(i, j + 1) - h(i, j - 1)) / (2.0 * t.pas()));
            let rep = globe::repere(glam::DVec3::new(t.point(i, j).0, 0.0, t.point(i, j).1));
            let nn = (p - rep.x_axis.normalize() * gx * 3.0 - rep.z_axis.normalize() * gz * 3.0).normalize();
            let jour = (nn.dot(soleil) * 1.25).clamp(0.03, 1.1);
            let air = (1.0 - p.dot(-r)).powi(3) * 0.75;
            let mut o = [0u8; 3];
            for k in 0..3 {
                let base = ca[k] * part + cb[k] * (1.0 - part);
                let bleu = [120.0, 170.0, 235.0][k] * p.dot(soleil).clamp(0.0, 1.0);
                o[k] = ((base * jour) * (1.0 - air) + bleu * air).clamp(0.0, 255.0) as u8;
            }
            o
        })
        .collect();
    image(sortie, n, n, &pixels)
}

/// `cours lat lon` : les lits qui passent a moins d'un kilometre et demi, et le relief sous leur trace.
pub fn cours(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let [lat, lon] = v[..] else { return Err("cours lat lon".into()) };
    let r = planete_recette::Recette::ouvrir(&d.recette);
    let racine = std::env::var_os("EPICUBE_LITS").map_or(d.lits.clone(), Into::into);
    let nom = planete_recette::nom(lat.floor() as i32, lon.floor() as i32).replace(".ept", ".epl");
    for l in planete_recette::lits::lire(&racine.join(nom)).map_err(|e| e.to_string())? {
        if !l.guide.iter().any(|p| (p.1 as f64 * 1e-6 - lat).abs() < 0.013 && (p.0 as f64 * 1e-6 - lon).abs() < 0.016) {
            continue;
        }
        let h = Instant::now();
        let t = planete_recette::lits::tracer(&r, &l).map_err(|e| e.to_string())?;
        let ms = h.elapsed().as_secs_f64() * 1000.0;
        let pts: Vec<String> = t.iter().step_by((t.len() / 8).max(1)).map(|p| format!("{:.0}/{:.0}", p.eau, r.relief(p.lat, p.lon).unwrap())).collect();
        println!("{} : {:.1} m3/s, {:?} (ligne {:?}) {} -> {}, {} points en {ms:.1} ms, eau/sol {}", l.id, l.debit as f64 / 1000.0, l.de, l.guide[0], l.haut as f64 / 10.0, l.bas as f64 / 10.0, t.len(), pts.join(" "));
    }
    Ok(())
}

pub fn colonnes(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let t = Terrain::ouvrir(&d.recette).map_err(|e| e.to_string())?;
    let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    for p in v.chunks_exact(2) {
        let q = globe::direction_latlon(p[0], p[1]) * globe::RAYON;
        let c = t.loupe().colonne(p[0], p[1], q.to_array()).map_err(|e| e.to_string())?;
        println!("{} {} : colonne {:.0?}, haut {}, {:?}, pics {:?}", p[0], p[1], globe::colonne_de(p[0], p[1]), c.haut, c.couches(), t.pics_pres(p[0], p[1], 600.0).map_err(|e| e.to_string())?);
    }
    if !v.is_empty() {
        return Ok(());
    }
    // S5 : les points de controle de la recette (D10), dans le terrain du jeu.
    let (mut bons, mut faux) = (0, 0);
    let mut dire = |ok: bool, m: String| {
        if ok {
            bons += 1
        } else {
            faux += 1;
            println!("FAUX {m}")
        }
    };
    let col = |lat: f64, lon: f64| t.loupe().colonne(lat, lon, (globe::direction_latlon(lat, lon) * globe::RAYON).to_array()).map_err(|e| e.to_string());
    for (n, la, lo, h) in controle::TERRES {
        let c = col(*la, *lo)?;
        let r = t.recette.relief(*la, *lo).map_err(|e| e.to_string())?;
        // Aussi juste que la recette (elle-meme controlee contre l'altitude publiee, `controle`), a trois metres pres.
        dire((c.haut as f64 - r).abs() <= 3.0 && (c.haut as f64 - h).abs() < 40.0, format!("{n} : {} au lieu de {h} (recette {r})", c.haut));
    }
    for (n, la, lo, h) in controle::FONDS {
        let mut bas = 0;
        let mut l = t.loupe();
        for k in 0..301 * 301 {
            let (a, o) = (la + (k / 301 - 150) as f64 / 1000.0, lo + (k % 301 - 150) as f64 / 1000.0);
            bas = bas.min(l.colonne(a, o, [0.0; 3]).map_err(|e| e.to_string())?.sol());
        }
        dire((bas as f64 - h).abs() < 150.0, format!("{n} : {bas} au lieu de {h}"));
    }
    for (n, la, lo, h) in controle::LACS {
        let c = col(*la, *lo)?;
        dire(c.dessus() == Matiere::Lac && (c.haut as f64 - h).abs() <= 3.0, format!("{n} : {c:?} au lieu de {h}"));
    }
    for (n, la, lo, mer) in controle::COTES {
        let c = col(*la, *lo)?;
        dire((c.dessus() == Matiere::Mer) == *mer, format!("{n} : {c:?}"));
    }
    for (n, la, lo, h) in [("Everest", 27.988056, 86.925, 8850), ("Cervin", 45.976389, 7.658611, 4478), ("mont Blanc", 45.832778, 6.865, 4810), ("Fuji", 35.360556, 138.7275, 3777), ("K2", 35.881111, 76.513333, 8611), ("Denali", 63.069103, -151.006261, 6190), ("Eiger", 46.577608, 8.005287, 3967)] {
        let c = col(la, lo)?;
        dire((c.haut - h).abs() <= 1, format!("{n} : {} au lieu de {h}", c.haut));
    }
    println!("points de controle dans le terrain du jeu : {bons} bons, {faux} faux");
    // Le temps d'un carre de 16 x 16 colonnes, les tuiles deja en memoire : 64 carres voisins, deux fois.
    for (nom, lat, lon) in [("Cervin", 45.9763, 7.6586), ("Sahara", 25.0, 10.0), ("Pacifique", 0.0, -140.0), ("Antarctique", -80.0, 40.0), ("Amazonie", -3.0, -62.0)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let passe = || -> Result<f64, String> {
            let h = Instant::now();
            let mut l = t.loupe();
            for k in 0..64 * 256 {
                let (px, pz) = (x + (k % 128) as f64, z + (k / 128) as f64);
                let q = globe::direction(px, pz);
                let (la, lo) = globe::latlon(q);
                l.colonne(la, lo, (q * globe::RAYON).to_array()).map_err(|e| e.to_string())?;
            }
            Ok(h.elapsed().as_secs_f64() * 1000.0 / 64.0)
        };
        println!("{nom:12} : {:.2} ms par carre de 16 x 16 la premiere fois, {:.2} ms ensuite", passe()?, passe()?);
    }
    Ok(())
}
