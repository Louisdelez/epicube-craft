// Les vrais lieux : `planete-prep lieux sortie.bin`. Source : GeoNames (CC BY 4.0), dans brut/lieux/geonames, un fichier
// par pays. On garde les lieux habites et ce que le jeu sait batir ; ni lotissements, ni doublons, ni lieux disparus. Le
// fichier se lit avec `shared/src/planete/lieux.rs`.

use crate::planete::globe;
use crate::planete::lieux::{lire, Genre, FIN};
use crate::Dossiers;
use rayon::prelude::*;
use std::collections::HashMap;

/// Deux villages plus serres se marchent dessus : le plus grand reste.
const ENTRE_VILLAGES: f64 = 420.0;
const ENTRE_LIEUX: f64 = 150.0;

struct Trouve {
    lat: f64,
    lon: f64,
    genre: Genre,
    pays: [u8; 2],
    region: [u8; 2],
    gens: u32,
    /// Ce qui passe d'abord, a habitants egaux.
    rang: u8,
    nom: String,
}

/// Les grands cols de Suisse, qui ont leur hospice.
const COLS: [&str; 18] = ["Sustenpass", "Simplonpass", "Saint Gotthard Pass", "Bernhardinpass", "Pragelpass", "Ofenpass", "Oberalppass", "Nufenenpass", "Passo del Maloja", "Lukmanierpass", "Klausenpass", "Julierpass", "Grimselpass", "Great Saint Bernard Pass", "Furkapass", "Flüelapass", "Passo del Bernina", "Albulapass"];
const REFUGES: [&str; 10] = ["hütte", "cabane", "capanna", "rifugio", "chamanna", "refuge", "biwak", "bivacco", "camona", "berghaus"];
/// Les noms de lotissements des Etats-Unis : pas des villages.
const LOTISSEMENTS: [&str; 14] = ["mobile home", "trailer", "subdivision", "estates", "condominium", "apartment", " acres", " manor", " terrace", " addition", "(historical)", "rv park", " tract", "townhome"];

fn genre(pays: &str, classe: &str, code: &str, nom: &str) -> Option<(Genre, u8)> {
    let bas = nom.to_lowercase();
    let suisse = pays == "CH";
    let usa = pays == "US";
    let japon = pays == "JP";
    Some(match (classe, code) {
        ("P", "PPLC") => (Genre::Village, 9),
        ("P", "PPLA") => (Genre::Village, 8),
        ("P", "PPLA2") => (Genre::Village, 7),
        ("P", "PPLA3" | "PPLA4") => (Genre::Village, 6),
        ("P", "PPL" | "PPLL" | "PPLF" | "PPLS" | "PPLX") => {
            if usa && LOTISSEMENTS.iter().any(|m| bas.contains(m)) {
                return None;
            }
            match code {
                "PPL" => (Genre::Village, 5),
                "PPLX" => (Genre::Quartier, 4),
                _ => (Genre::Village, 3),
            }
        }
        ("P", "PPLQ") if usa => (Genre::VilleMorte, 0),
        ("S", "LTHSE") => (Genre::Phare, 0),
        ("S", "CSTL") if bas.contains("ruin") => (Genre::Ruine, 0),
        ("S", "CSTL") => (Genre::Chateau, 0),
        ("S", "RUIN") if suisse => (Genre::Ruine, 0),
        ("S", "RUIN" | "ANS" | "HSTS") if japon => (Genre::Vestige, 0),
        ("T", "PASS") if suisse && COLS.contains(&nom) => (Genre::Col, 0),
        ("S", "ML" | "MLWTR") if !bas.contains("cotton") && !bas.contains("distillery") => (Genre::Moulin, 0),
        ("S", "FT") if usa => (Genre::Fort, 0),
        ("S", "OBS") => (Genre::Observatoire, 0),
        ("S", "BDG") if usa && bas.contains("covered") || suisse && matches!(nom, "Kapellbrücke") => (Genre::PontCouvert, 0),
        ("S", "BDG") if suisse && nom == "Teufelsbrücke" => (Genre::PontDuDiable, 0),
        ("S", "MN" | "MNAU") if usa && bas.contains("gold") => (Genre::MineDOr, 0),
        ("H", "GYSR") => (Genre::Geyser, 0),
        ("S", "SHRN") if japon => (Genre::Sanctuaire, 0),
        ("S", "TMPL") if japon => (Genre::Temple, 0),
        ("S", "RSTN") if !bas.contains("historical") => (Genre::Gare, 0),
        ("S", "HUT" | "HUTS") if usa || REFUGES.iter().any(|m| bas.contains(m)) => (Genre::Refuge, 0),
        ("S", "HUT" | "HUTS" | "RHSE" | "STBL") if suisse => (Genre::Alpe, 0),
        ("S", "RNCH") if usa => (Genre::Ranch, 0),
        ("S", "FRM" | "FRMS" | "FRMT") if usa => (if bas.contains("ranch") { Genre::Ranch } else { Genre::Ferme }, 0),
        ("S", "MSTY" | "CVNT") if suisse => (Genre::Monastere, 0),
        ("S", "TMB") if japon => (Genre::Kofun, 0),
        ("S", "WRCK") => (Genre::Epave, 0),
        ("T" | "S", "ARCH") if usa => (Genre::Arche, 0),
        _ => return None,
    })
}

/// Un nom que la police du jeu sait ecrire : des lettres latines ; sinon sa version sans accents, si elle en a une.
fn propre(nom: &str, ascii: &str) -> Option<String> {
    let n: String = nom.chars().map(|c| match c { '’' | '‘' | 'ʻ' | '`' => '\'', '–' => '-', c => c }).collect();
    let bon = |t: &str| t.chars().any(|c| c.is_ascii_alphabetic()) && t.chars().all(|c| (' '..='~').contains(&c) || "àáâäæçèéêëìíîïñòóôöùúûüœÀÁÂÄÇÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜāēīōūĀĒĪŌŪ".contains(c));
    let coupe = |t: &str| t.split(" / ").next().unwrap_or(t).trim().trim_end_matches(" (historical)").to_string();
    let t = if bon(&n) { coupe(&n) } else if bon(ascii) { coupe(ascii) } else { return None };
    (t.len() <= 60).then_some(t)
}

fn lire_pays(dossier: &std::path::Path, pays: &str) -> Result<Vec<Trouve>, String> {
    let zip = dossier.join(format!("{pays}.zip"));
    let s = std::process::Command::new("unzip").arg("-p").arg(&zip).arg(format!("{pays}.txt")).output().map_err(|e| e.to_string())?;
    if !s.status.success() {
        return Err(format!("{} ne se lit pas", zip.display()));
    }
    let t = String::from_utf8_lossy(&s.stdout);
    Ok(t.par_lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let (genre, rang) = genre(pays, c.get(6)?, c.get(7)?, c[1])?;
            let nom = propre(c[1], c[2])?;
            let r = c[10].as_bytes();
            let b = pays.as_bytes();
            Some(Trouve { lat: c[4].parse().ok()?, lon: c[5].parse().ok()?, genre, pays: [b[0], b[1]], region: [*r.first().unwrap_or(&b'?'), *r.get(1).unwrap_or(&b'?')], gens: c[14].parse().unwrap_or(0), rang, nom })
        })
        .collect())
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let sortie = args.first().ok_or("planete-prep lieux sortie.bin")?;
    let dossier = d.archive_brut.join("lieux/geonames");
    let mut tous: Vec<Trouve> = ["JP", "CH", "US"].par_iter().map(|p| lire_pays(&dossier, p)).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
    println!("{} lieux lus", tous.len());
    tous.sort_by(|a, b| (b.rang, b.gens).cmp(&(a.rang, a.gens)).then_with(|| (a.genre as u8, &a.nom).cmp(&(b.genre as u8, &b.nom))).then(a.lat.total_cmp(&b.lat)).then(a.lon.total_cmp(&b.lon)));
    // Les plus peuples d'abord : un village connu par ses habitants passe avant un hameau de meme rang.
    tous.sort_by_key(|t| std::cmp::Reverse(if t.gens > 0 { t.gens } else { t.rang as u32 }));
    // Un essai par lieu, du plus grand au plus petit : trop pres d'un autre deja garde, il s'en va.
    let mut garde: Vec<Trouve> = Vec::new();
    let mut cases: HashMap<(i32, i32, i32, bool), Vec<glam::DVec3>> = HashMap::new();
    for t in tous {
        let habite = t.genre.habite();
        let ecart = if habite { ENTRE_VILLAGES } else { ENTRE_LIEUX };
        let p = globe::direction_latlon(t.lat, t.lon) * globe::RAYON;
        let k = (p / 500.0).floor().as_ivec3();
        let pres = (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (-1..=1).map(move |c| (a, b, c)))).any(|(a, b, c)| cases.get(&(k.x + a, k.y + b, k.z + c, habite)).is_some_and(|l| l.iter().any(|q| q.distance(p) < ecart)));
        if !pres {
            cases.entry((k.x, k.y, k.z, habite)).or_default().push(p);
            garde.push(t);
        }
    }
    garde.sort_by(|a, b| {
        let k = |t: &Trouve| (((90.0 - t.lat) * 4.0) as i32, ((t.lon + 180.0) * 4.0) as i32);
        k(a).cmp(&k(b)).then(a.lat.total_cmp(&b.lat)).then(a.lon.total_cmp(&b.lon)).then((a.genre as u8).cmp(&(b.genre as u8)))
    });
    let mut o = Vec::new();
    for t in &garde {
        let trois = |v: f64| ((v * FIN).round() as u32).to_le_bytes();
        o.extend_from_slice(&trois(t.lat + 90.0)[..3]);
        o.extend_from_slice(&trois(t.lon + 180.0)[..3]);
        o.extend_from_slice(&[t.genre as u8, t.pays[0], t.pays[1], t.region[0], t.region[1]]);
        o.push(if t.gens == 0 { 0 } else { ((t.gens as f64).log2() * 8.0).round().clamp(1.0, 255.0) as u8 });
        o.push(t.nom.len() as u8);
        o.extend_from_slice(t.nom.as_bytes());
    }
    let z = miniz_oxide::deflate::compress_to_vec(&o, 9);
    println!("{} lieux gardes ; {} octets, {} serres", garde.len(), o.len(), z.len());
    std::fs::write(sortie, z).map_err(|e| format!("{sortie} : {e}"))?;
    let t = lire(Box::leak(o.into_boxed_slice()), vec![]);
    if t.lieux.len() != garde.len() {
        return Err("le fichier ne se relit pas en entier".into());
    }
    let mut n: HashMap<([u8; 2], u8), usize> = HashMap::new();
    for l in &t.lieux {
        *n.entry((l.pays, l.genre as u8)).or_default() += 1;
    }
    let mut n: Vec<_> = n.into_iter().collect();
    n.sort();
    for ((p, g), c) in n {
        println!("{} {:?} : {c}", String::from_utf8_lossy(&p), Genre::du_numero(g).unwrap());
    }
    Ok(())
}
