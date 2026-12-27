// Les pays : `planete-prep pays sortie.bin`. Deux sources dans brut/frontieres/ : les traces du departement d'Etat des
// Etats-Unis (LSIB, a cent metres pres), qui disent quels pays une ligne separe mais pas de quel cote est chacun ; et
// Natural Earth, moins juste, qui a tous les pays, toutes les iles et les noms en francais. On oriente chaque trace, on
// remplit la grille avec Natural Earth corrige par les traces, et on l'etend de vingt-deux kilometres (douze milles) au
// large. Le fichier se lit avec `nations.rs`. sqlite3 (celui du systeme) lit le GeoPackage.

use crate::planete::nations::{simplifier, Nations, Reseau, Trait, COLONNES, DEGRE, FIN, LIGNES};
use crate::shp::{Formes, Table};
use crate::Dossiers;
use rayon::prelude::*;
use std::collections::HashMap;

/// Les eaux d'un pays : douze milles marins.
const LARGE: f64 = 22_224.0;
/// Jusqu'ou les traces corrigent Natural Earth.
const CORRIGE: f64 = 40_000.0;

/// Les endroits que LSIB met a part : le pays qui les tient, ou un nom a eux.
const A_PART: [(&str, Result<&str, &str>); 21] = [
    ("Mont Blanc Summit", Err("France ou Italie (sommet contesté)")),
    ("Germany-Luxembourg Condominium", Err("Allemagne et Luxembourg (en commun)")),
    ("Han R. Estuary DMZ", Err("Zone démilitarisée de Corée")),
    ("Vorukh NW-Ak Sai", Err("Kirghizistan ou Tadjikistan (contesté)")),
    ("Leilek", Err("Kirghizistan ou Tadjikistan (contesté)")),
    ("Koktash-Khoji Alo", Err("Kirghizistan ou Tadjikistan (contesté)")),
    ("No Man's Land", Err("Israël ou Palestine (no man's land)")),
    ("Abyei", Err("Soudan ou Soudan du Sud (Abyei, contesté)")),
    ("Dramana and Shakhatoe", Err("Bhoutan ou Chine (contesté)")),
    ("Koalou / Kourou", Err("Bénin ou Burkina Faso (contesté)")),
    ("Siachen", Ok("IN")),
    ("Kalapani", Err("Inde (Kalapani, contesté par le Népal)")),
    ("Aksai Chin", Ok("CN")),
    ("Congo River Islands", Err("Congo ou RD Congo (îles du fleuve)")),
    ("Brazilian Island", Ok("BR")),
    ("Shipki Pass", Ok("IN")),
    ("Chumar", Ok("IN")),
    ("Chumar East", Ok("IN")),
    ("Demchok", Ok("IN")),
    ("Kauirik", Ok("IN")),
    ("Jadh-Nelang", Ok("IN")),
];
/// Les noms de Natural Earth a dire autrement (son nom anglais, le notre).
const NOMS: [(&str, &str); 13] = [
    // La police du jeu n'a pas le rond du A.
    ("Aland", "Aland (Finlande)"),
    ("China", "Chine"),
    ("Democratic Republic of the Congo", "République démocratique du Congo"),
    ("US Naval Base Guantanamo Bay", "Guantanamo (base des États-Unis)"),
    ("Spratly Islands", "Îles Spratleys"),
    ("Brazilian Island", "Brésil"),
    ("Indian Ocean Territories", "Îles Cocos et Christmas (Australie)"),
    ("British Indian Ocean Territory", "Territoire de l'océan Indien (Royaume-Uni)"),
    ("South Georgia and the Islands", "Géorgie du Sud et Sandwich du Sud (Royaume-Uni)"),
    ("Antarctica", "Antarctique (à aucun pays)"),
    ("Bir Tawil", "Bir Tawil (à aucun pays)"),
    ("Palestine", "Palestine"),
    ("United States Minor Outlying Islands", "Îles mineures des États-Unis"),
];

/// Les anneaux de Natural Earth : pour chaque ligne de la grille, ses cotes (longitude, latitude des deux bouts, pays).
struct Terres {
    cotes: Vec<Vec<([f32; 4], u16)>>,
}

impl Terres {
    /// Ou cette latitude coupe chaque pays, d'ouest en est.
    fn coupe(&self, lat: f64) -> Vec<(u16, f64, f64)> {
        let l = (((90.0 - lat) * 120.0) as usize).min(LIGNES - 1);
        let mut x: Vec<(u16, f64)> = self.cotes[l]
            .iter()
            .filter(|(c, _)| (c[1] as f64 > lat) != (c[3] as f64 > lat))
            .map(|(c, p)| (*p, c[0] as f64 + (lat - c[1] as f64) / (c[3] as f64 - c[1] as f64) * (c[2] as f64 - c[0] as f64)))
            .collect();
        x.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        x.chunks(2).filter(|c| c.len() == 2 && c[0].0 == c[1].0).map(|c| (c[0].0, c[0].1, c[1].1)).collect()
    }
    fn pays(&self, lat: f64, lon: f64) -> u16 {
        self.coupe(lat).iter().find(|c| (c.1..c.2).contains(&lon)).map_or(0, |c| c.0)
    }
}

/// Un trace de LSIB : les pays qu'il separe, sans dire de quel cote.
struct Trace {
    pays: [u16; 2],
    /// Celui de gauche, puis celui de droite, une fois trouves.
    cotes: [u16; 2],
    points: Vec<[i32; 2]>,
}

impl Trace {
    fn ferme(&self) -> bool {
        self.points[0] == *self.points.last().unwrap()
    }
    fn autre(&self, p: u16) -> Option<u16> {
        if self.pays[0] == p { Some(self.pays[1]) } else if self.pays[1] == p { Some(self.pays[0]) } else { None }
    }
    /// Le long du trace, des points a `d` metres a gauche (ou a droite, `d` negatif) : (latitude, longitude).
    fn a_cote(&self, d: f64) -> Vec<(f64, f64)> {
        let n = self.points.len() - 1;
        (0..n.min(60))
            .filter_map(|k| {
                let s = k * n / n.min(60);
                let (a, b) = (self.points[s].map(|v| v as f64 / FIN), self.points[s + 1].map(|v| v as f64 / FIN));
                let kx = DEGRE * a[1].to_radians().cos();
                let (dx, dy) = ((b[0] - a[0]) * kx, (b[1] - a[1]) * DEGRE);
                let l = dx.hypot(dy);
                (l > 0.0).then(|| ((a[1] + b[1]) / 2.0 + dx / l * d / DEGRE, (a[0] + b[0]) / 2.0 - dy / l * d / kx))
            })
            .collect()
    }
}

/// Les lignes d'une geometrie de GeoPackage.
fn lignes_de(g: &[u8]) -> Option<Vec<Vec<[f64; 2]>>> {
    let u = |k: usize| Some(u32::from_le_bytes(g.get(k..k + 4)?.try_into().ok()?));
    let f = |k: usize| Some(f64::from_le_bytes(g.get(k..k + 8)?.try_into().ok()?));
    let mut k = 8 + [0, 32, 48, 48, 64].get((g.get(3)? >> 1 & 7) as usize)?;
    let mut o = Vec::new();
    let n = u(k + 5)?;
    k += 9;
    for _ in 0..n {
        let (genre, m) = (u(k + 1)?, u(k + 5)? as usize);
        k += 9;
        let d = 2 + matches!(genre / 1000, 1 | 2) as usize + 2 * (genre / 1000 == 3) as usize;
        o.push((0..m).map(|i| Some([f(k + i * d * 8)?, f(k + (i * d + 1) * 8)?])).collect::<Option<Vec<_>>>()?);
        k += m * d * 8;
    }
    Some(o)
}

fn traces(fichier: &std::path::Path, codes: &HashMap<String, u16>, noms: &mut Vec<String>) -> Result<Vec<Trace>, String> {
    let sortie = std::process::Command::new("sqlite3")
        .arg("-readonly")
        .arg(fichier)
        .arg("select CC1,COUNTRY1,CC2,COUNTRY2,hex(geom) from \"Department of State LSIB v11.4 24Feb2025\" order by fid")
        .output()
        .map_err(|e| format!("sqlite3 : {e}"))?;
    if !sortie.status.success() {
        return Err(String::from_utf8_lossy(&sortie.stderr).into());
    }
    let mut a_part = HashMap::new();
    for (n, q) in A_PART {
        let k = match q {
            Ok(c) => codes[c],
            Err(n) => noms.iter().position(|x| x == n).unwrap_or_else(|| {
                noms.push(n.into());
                noms.len() - 1
            }) as u16,
        };
        a_part.insert(n, k);
    }
    a_part.insert("Lapthal-Bara Hoti", codes["IN"]);
    let pays = |code: &str, nom: &str| -> Result<u16, String> {
        let code = match code {
            "GF" => "FR",
            "XW" | "XG" => "PS",
            c => c,
        };
        a_part.get(nom).or_else(|| codes.get(code)).copied().ok_or_else(|| format!("pays inconnu : {code} {nom}"))
    };
    let mut o = Vec::new();
    for l in String::from_utf8_lossy(&sortie.stdout).lines() {
        let c: Vec<&str> = l.split('|').collect();
        let p = [pays(c[0], c[1])?, pays(c[2], c[3])?];
        if p[0] == p[1] {
            continue;
        }
        let g: Vec<u8> = c[4].as_bytes().chunks_exact(2).map(|h| u8::from_str_radix(std::str::from_utf8(h).unwrap(), 16).unwrap()).collect();
        for ligne in lignes_de(&g).ok_or("geometrie illisible")? {
            let mut points: Vec<[i32; 2]> = ligne.iter().map(|p| p.map(|v| (v * FIN).round() as i32)).collect();
            points.dedup();
            if points.len() > 1 {
                o.push(Trace { pays: p, cotes: [0; 2], points });
            }
        }
    }
    Ok(o)
}

/// Trouve de quel cote de chaque trace est chaque pays. Les traces qui se rejoignent en un point partagent leurs cotes :
/// entre deux voisins, c'est le meme pays. Souvent cela suffit ; sinon Natural Earth depart.
fn orienter(tr: &mut [Trace], terres: &Terres, noms: &[String]) -> Result<(), String> {
    // Chaque cote de chaque trace (2 t : la gauche, 2 t + 1 : la droite), relie a ceux de ses voisins.
    let mut chef: Vec<usize> = (0..tr.len() * 2).collect();
    fn tete(c: &mut [usize], mut k: usize) -> usize {
        while c[k] != k {
            c[k] = c[c[k]];
            k = c[k];
        }
        k
    }
    let mut noeuds: HashMap<[i32; 2], Vec<(f64, usize, usize, [u16; 2])>> = HashMap::new();
    for (t, x) in tr.iter().enumerate().filter(|x| !x.1.ferme()) {
        let n = x.points.len();
        for (a, b, sur_ma_gauche, sur_ma_droite) in [(0, 1, 2 * t, 2 * t + 1), (n - 1, n - 2, 2 * t + 1, 2 * t)] {
            let (p, q) = (x.points[a], x.points[b]);
            let angle = ((q[1] - p[1]) as f64).atan2((q[0] - p[0]) as f64 * (p[1] as f64 / FIN).to_radians().cos());
            noeuds.entry(p).or_default().push((angle, sur_ma_gauche, sur_ma_droite, [x.pays[0].min(x.pays[1]), x.pays[0].max(x.pays[1])]));
        }
    }
    // Deux traces de pays differents qui se touchent seuls : il en manque un troisieme (la mer, ou une ligne jamais
    // convenue, comme au Siachen) ; on ne relie rien.
    for v in noeuds.values_mut().filter(|v| v.len() > 2 || v.len() == 2 && v[0].3 == v[1].3) {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for k in 0..v.len() {
            // En tournant vers la gauche : la gauche de l'un touche la droite du suivant.
            let (a, b) = (tete(&mut chef, v[k].1), tete(&mut chef, v[(k + 1) % v.len()].2));
            chef[a] = b;
        }
    }
    let faces: Vec<usize> = (0..tr.len() * 2).map(|k| tete(&mut chef, k)).collect();
    let mut choix: HashMap<usize, Vec<u16>> = HashMap::new();
    for (t, x) in tr.iter().enumerate().filter(|x| !x.1.ferme()) {
        for c in 0..2 {
            choix.entry(faces[2 * t + c]).and_modify(|v| v.retain(|p| x.pays.contains(p))).or_insert_with(|| x.pays.to_vec());
        }
    }
    let mut su: HashMap<usize, u16> = choix.iter().filter(|c| c.1.len() == 1).map(|c| (*c.0, c.1[0])).collect();
    let vides: Vec<usize> = choix.iter().filter(|c| c.1.is_empty()).map(|c| *c.0).collect();
    for v in &vides {
        println!("  un cote sans pays :");
        for k in (0..tr.len() * 2).filter(|&k| faces[k] == *v) {
            let x = &tr[k / 2];
            println!("    {} / {}, {:?} a {:?}, {} points", noms[x.pays[0] as usize], noms[x.pays[1] as usize], x.points[0], x.points.last().unwrap(), x.points.len());
        }
    }
    if !vides.is_empty() {
        return Err("des traces ne se rejoignent pas bien".into());
    }
    // Ce que dit Natural Earth : positif, le premier pays est a gauche.
    let vote = |x: &Trace| -> i32 {
        let mut v = 0i32;
        // Plus loin seulement si l'on ne sait pas : un trace en pleine mer n'a rien a ses cotes.
        for d in [150.0, 500.0, 1500.0, 4000.0, 15_000.0, 40_000.0] {
            if d > 5000.0 && v.abs() > 5 {
                break;
            }
            for (s, d) in [(1, d), (-1, -d)] {
                for (lat, lon) in x.a_cote(d) {
                    let p = terres.pays(lat, lon);
                    v += s * ((p == x.pays[0]) as i32 - (p == x.pays[1]) as i32);
                }
            }
        }
        v
    };
    let votes: Vec<i32> = tr.par_iter().map(|x| if x.ferme() { 0 } else { vote(x) }).collect();
    let mut ordre: Vec<usize> = (0..tr.len()).filter(|&t| !tr[t].ferme()).collect();
    ordre.sort_by_key(|&t| -votes[t].abs());
    loop {
        // De proche en proche : un cote connu donne l'autre.
        let mut change = true;
        while change {
            change = false;
            for &t in &ordre {
                for c in 0..2 {
                    if let Some(&p) = su.get(&faces[2 * t + c]) {
                        let q = tr[t].autre(p).ok_or_else(|| format!("{} n'a rien a faire ici : {:?}", noms[p as usize], tr[t].points[0]))?;
                        match su.insert(faces[2 * t + 1 - c], q) {
                            None => change = true,
                            Some(r) if r != q => return Err(format!("{} ou {} ? {:?}", noms[q as usize], noms[r as usize], tr[t].points[0])),
                            _ => {}
                        }
                    }
                }
            }
        }
        let Some(&t) = ordre.iter().find(|&&t| !su.contains_key(&faces[2 * t])) else { break };
        if votes[t].abs() < 5 {
            println!("  peu sur : {} / {} vers {:?} ({})", noms[tr[t].pays[0] as usize], noms[tr[t].pays[1] as usize], tr[t].points[0], votes[t]);
        }
        su.insert(faces[2 * t], tr[t].pays[(votes[t] < 0) as usize]);
    }
    let mut contre = 0;
    for &t in &ordre {
        tr[t].cotes = [su[&faces[2 * t]], su[&faces[2 * t + 1]]];
        if (votes[t] > 20 && tr[t].cotes[0] != tr[t].pays[0]) || (votes[t] < -20 && tr[t].cotes[0] == tr[t].pays[0]) {
            println!("  Natural Earth dit le contraire : {} / {} vers {:?} ({})", noms[tr[t].pays[0] as usize], noms[tr[t].pays[1] as usize], tr[t].points[0], votes[t]);
            contre += 1;
        }
    }
    println!("{} traces ouverts orientes, {contre} contre Natural Earth", ordre.len());
    // Les anneaux, du plus grand au plus petit : dehors, c'est le pays deja connu a cet endroit ; dedans, l'autre.
    let aire = |x: &Trace| x.points.windows(2).map(|p| (p[0][0] - x.points[0][0]) as f64 * (p[1][1] - x.points[0][1]) as f64 - (p[1][0] - x.points[0][0]) as f64 * (p[0][1] - x.points[0][1]) as f64).sum::<f64>();
    let mut anneaux: Vec<(usize, f64)> = tr.iter().enumerate().filter(|x| x.1.ferme()).map(|(t, x)| (t, aire(x))).collect();
    anneaux.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    let mut connus: Vec<Trait> = ordre.iter().map(|&t| Trait { gauche: tr[t].cotes[0], droite: tr[t].cotes[1], points: simplifier(&tr[t].points, 5.0) }).collect();
    for (t, a) in anneaux {
        let reseau = Reseau::ranger(std::mem::take(&mut connus), 0.05);
        let mut v = 0;
        for (lat, lon) in tr[t].a_cote(if a > 0.0 { -30.0 } else { 30.0 }) {
            let p = match reseau.cote(lat, lon, CORRIGE) {
                Some(c) if !c.bout => c.pays,
                _ => terres.pays(lat, lon),
            };
            v += (p == tr[t].pays[0]) as i32 - (p == tr[t].pays[1]) as i32;
        }
        let dehors = (v < 0) as usize;
        let x = &mut tr[t];
        x.cotes = [x.pays[1 - dehors], x.pays[dehors]];
        if a < 0.0 {
            x.cotes.swap(0, 1);
        }
        println!("  enclave : {} dans {} vers {:.3} {:.3} ({v})", noms[x.pays[1 - dehors] as usize], noms[x.pays[dehors] as usize], x.points[0][1] as f64 / FIN, x.points[0][0] as f64 / FIN);
        connus = reseau.traits;
        connus.push(Trait { gauche: x.cotes[0], droite: x.cotes[1], points: simplifier(&x.points, 5.0) });
    }
    Ok(())
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let sortie = args.first().ok_or("planete-prep pays sortie.bin [metres]")?;
    let ecart: f64 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(10.0);
    let brut = d.archive_brut.join("frontieres");
    let base = brut.join("ne/v/ne_10m_admin_0_countries_fra");
    let (formes, table) = (Formes::ouvrir(&base)?, Table::ouvrir(&base)?);
    let champ = |n: &str| table.champ(n);
    let (admin, nom, sov, iso) = (champ("ADMIN")?, champ("NAME_FR")?, champ("SOVEREIGNT")?, champ("ISO_A2_EH")?);
    // Les noms, et le numero de chaque code de deux lettres.
    let texte = |k: usize, c| table.texte(k, c).trim_matches('\0').trim().to_string();
    let francais: HashMap<String, String> = (0..table.nombre).map(|k| (texte(k, admin), texte(k, nom))).collect();
    let (mut noms, mut codes, mut numeros) = (vec![String::new()], HashMap::new(), Vec::new());
    for k in 0..table.nombre {
        let (a, s) = (texte(k, admin), texte(k, sov));
        let n = NOMS.iter().find(|n| n.0 == a).map(|n| n.1.to_string()).unwrap_or_else(|| {
            let mut n = texte(k, nom).replace('’', "'").replace("Iles ", "Îles ");
            if let Some(r) = n.strip_prefix('î') {
                n = format!("Î{r}");
            }
            let deja = ["des États-Unis", "française", "britannique"].iter().any(|m| n.contains(m));
            if a != s && !deja { format!("{n} ({})", francais.get(&s).map_or(s.as_str(), |f| if s == "China" { "Chine" } else { f.as_str() })) } else { n }
        });
        let i = noms.iter().position(|x| *x == n).unwrap_or_else(|| {
            noms.push(n);
            noms.len() - 1
        }) as u16;
        numeros.push(i);
        codes.entry(texte(k, iso)).or_insert(i);
        match a.as_str() {
            "Akrotiri Sovereign Base Area" => codes.insert("QZ".into(), i),
            "Dhekelia Sovereign Base Area" => codes.insert("XD".into(), i),
            _ => None,
        };
    }
    let mut terres = Terres { cotes: vec![Vec::new(); LIGNES] };
    for (k, &p) in numeros.iter().enumerate() {
        formes.parties(k, |pts| {
            let mut avant: Option<(f64, f64)> = None;
            for q in pts {
                if let Some(a) = avant {
                    let l = |lat: f64| (((90.0 - lat) * 120.0) as usize).min(LIGNES - 1);
                    for c in &mut terres.cotes[l(a.1.max(q.1))..=l(a.1.min(q.1))] {
                        c.push(([a.0 as f32, a.1 as f32, q.0 as f32, q.1 as f32], p));
                    }
                }
                avant = Some(q);
            }
        });
    }
    let mut tr = traces(&brut.join("lsib/LSIB.gpkg"), &codes, &mut noms)?;
    println!("{} pays et endroits a part, {} traces, {} points", noms.len() - 1, tr.len(), tr.iter().map(|t| t.points.len()).sum::<usize>());
    orienter(&mut tr, &terres, &noms)?;
    let traits = |e: f64| -> Vec<Trait> { tr.par_iter().map(|t| Trait { gauche: t.cotes[0], droite: t.cotes[1], points: simplifier(&t.points, e) }).collect() };
    let gros = Reseau::ranger(traits(200.0), 0.1);
    let premier_a_part = *codes.values().max().unwrap().max(numeros.iter().max().unwrap());

    // Les cases d'un demi-degre ou un trace peut etre a moins de quarante kilometres.
    let mut proche = vec![false; 720 * 360];
    for p in gros.traits.iter().flat_map(|t| t.points.windows(2)) {
        let q = p.iter().copied().map(|q| ((q[0] as f64 / FIN + 180.0) * 2.0, (90.0 - q[1] as f64 / FIN) * 2.0)).collect::<Vec<_>>();
        let n = ((q[1].0 - q[0].0).abs().max((q[1].1 - q[0].1).abs()) * 2.0).ceil().max(1.0) as usize;
        for f in (0..=n).map(|k| k as f64 / n as f64) {
            let (x, y) = ((q[0].0 + (q[1].0 - q[0].0) * f) as i64, (q[0].1 + (q[1].1 - q[0].1) * f) as i64);
            let dx = (CORRIGE / DEGRE * 2.0 / (90.0 - y as f64 / 2.0).abs().min(85.0).to_radians().cos()).ceil() as i64 + 1;
            for l in (y - 2).max(0)..=(y + 2).min(359) {
                (-dx..=dx).for_each(|k| proche[(l * 720 + (x + k).rem_euclid(720)) as usize] = true);
            }
        }
    }

    // La grille, par bandes : Natural Earth, corrige par les traces, puis etendu au large.
    let marge = (LARGE / DEGRE * 120.0).ceil() as usize;
    let lignes: Vec<Vec<(u16, u16)>> = (0..LIGNES / 240)
        .into_par_iter()
        .flat_map_iter(|b| {
            let (l0, l1) = ((b * 240).saturating_sub(marge), ((b + 1) * 240 + marge).min(LIGNES));
            let lat = |l: usize| 90.0 - (l as f64 + 0.5) / 120.0;
            let mut cases = vec![0u16; (l1 - l0) * COLONNES];
            // Pour chaque case de mer, a combien de cases est la terre la plus proche de sa ligne, et son pays.
            let mut pres = vec![(u16::MAX, 0u16); cases.len()];
            for l in l0..l1 {
                let c = &mut cases[(l - l0) * COLONNES..][..COLONNES];
                for (p, a, b) in terres.coupe(lat(l)) {
                    let k = |x: f64| ((x + 180.0) * 120.0 - 0.5).ceil().clamp(0.0, COLONNES as f64) as usize;
                    c[k(a)..k(b)].fill(p);
                }
                for (k, c) in c.iter_mut().enumerate().filter(|c| *c.1 != 0 && proche[l / 60 * 720 + c.0 / 60]) {
                    if let Some(x) = gros.cote(lat(l), (k as f64 + 0.5) / 120.0 - 180.0, CORRIGE) {
                        let connu = |p: u16| p == *c || p > premier_a_part;
                        if !x.bout && x.pays != *c && (connu(x.autre) || x.pays > premier_a_part) {
                            *c = x.pays;
                        }
                    }
                }
                let h = &mut pres[(l - l0) * COLONNES..][..COLONNES];
                let mut va = |k: usize, d: &mut (u16, u16)| {
                    *d = if c[k] != 0 { (0, c[k]) } else { (d.0.saturating_add(1), d.1) };
                    if d.0 < h[k].0 {
                        h[k] = *d;
                    }
                };
                let mut e = (u16::MAX, 0);
                (0..2 * COLONNES).for_each(|k| va(k % COLONNES, &mut e));
                e = (u16::MAX, 0);
                (0..2 * COLONNES).rev().for_each(|k| va(k % COLONNES, &mut e));
            }
            (b * 240..(b + 1) * 240)
                .map(|l| {
                    let mut o: Vec<(u16, u16)> = Vec::new();
                    let voisines: Vec<(usize, f64, f64)> = (l.saturating_sub(marge).max(l0)..(l + marge + 1).min(l1))
                        .map(|m| (m - l0, (m as f64 - l as f64) / 120.0 * DEGRE, DEGRE / 120.0 * lat(m).to_radians().cos()))
                        .collect();
                    for k in 0..COLONNES {
                        let mut p = cases[(l - l0) * COLONNES + k];
                        if p == 0 {
                            let mut mieux = LARGE * LARGE;
                            for &(m, dy, kx) in &voisines {
                                let (n, q) = pres[m * COLONNES + k];
                                if n < u16::MAX {
                                    let e = dy * dy + (n as f64 * kx).powi(2);
                                    if e < mieux {
                                        (mieux, p) = (e, q);
                                    }
                                }
                            }
                        }
                        if o.last().map(|x| x.1) != Some(p) {
                            o.push((k as u16, p));
                        }
                    }
                    o
                })
                .collect::<Vec<_>>()
        })
        .collect();
    println!("grille : {} changements", lignes.iter().map(Vec::len).sum::<usize>());
    let fins = traits(ecart);
    println!("frontieres a {ecart} m pres : {} points", fins.iter().map(|t| t.points.len()).sum::<usize>());
    let o = Nations::ecrire(&noms, &fins, &lignes);
    let z = miniz_oxide::deflate::compress_to_vec(&o, 9);
    println!("{} octets, {} serres", o.len(), z.len());
    std::fs::write(sortie, z).map_err(|e| format!("{sortie} : {e}"))?;
    let n = Nations::lire(&o).ok_or("le fichier ne se relit pas")?;
    for (k, l) in args.iter().skip(2).collect::<Vec<_>>().chunks(2).enumerate() {
        let (la, lo) = (l[0].parse().unwrap_or(0.0), l.get(1).and_then(|v| v.parse().ok()).unwrap_or(0.0));
        println!("{k} : {la} {lo} : {}", n.pays(la, lo).unwrap_or("-"));
    }
    Ok(())
}
