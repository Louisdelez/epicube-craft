// planete-prep manifeste : ferme la recette (lot D9). Il ecrit l'empreinte de chaque fichier (empreintes.txt), les credits
// a afficher (credits.txt) et le manifeste (manifeste.json), puis met tout en lecture seule.
// planete-prep verifie-recette : relit tout et compare.

use crate::relief::poser;
use crate::{aujourdhui, octets, Dossiers};
use md5::{Digest, Md5};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const VERSION: &str = "v1";

/// Une source : son nom, sa version, sa licence, les calques qu'elle nourrit, et le texte a afficher.
const SOURCES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "GEDTM30",
        "v1.2.0",
        "CC BY 4.0",
        "relief",
        "Ho, Y., Hengl, T. (2026). Global Ensemble Digital Terrain Model 30m (GEDTM30), v1.2.0. https://doi.org/10.5281/zenodo.18887460. Modified.",
    ),
    (
        "Copernicus DEM GLO-30",
        "2021",
        "licence Copernicus DEM GLO-30 Public",
        "relief",
        "Produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved.",
    ),
    (
        "GEBCO_2026 Grid",
        "2026",
        "domaine public, avec conditions d'usage",
        "relief",
        "GEBCO Bathymetric Compilation Group 2026 (2026). The GEBCO_2026 Grid - a continuous terrain model for oceans and land at 15 arc-second intervals. https://doi.org/10.5285/4f68d5c7-45eb-f999-e063-7086abc036fa. Not to be used for navigation or for any purpose relating to safety at sea.",
    ),
    (
        "ESA WorldCover",
        "2021 v200",
        "CC BY 4.0",
        "couverture, eau",
        "© ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium. https://doi.org/10.5281/zenodo.7254221",
    ),
    (
        "HydroLAKES",
        "v1.0",
        "CC BY 4.0",
        "eau, lacs, relief",
        "Messager, M.L., Lehner, B., Grill, G., Nedeva, I., Schmitt, O. (2016). Estimating the volume and age of water stored in global lakes using a geo-statistical approach. Nature Communications, 7: 13603. https://doi.org/10.1038/ncomms13603. Modified.",
    ),
    (
        "HydroRIVERS",
        "v1.0",
        "licence HydroSHEDS : integree a un produit, jamais redistribuee seule",
        "rivieres",
        "This product EpicubeCraft incorporates data from the HydroSHEDS version 1 database which is © World Wildlife Fund, Inc. (2006-2022) and has been used herein under license. WWF has not evaluated the data as altered and incorporated within EpicubeCraft, and therefore gives no warranty regarding its accuracy, completeness, currency or suitability for any particular purpose. Portions of the HydroSHEDS v1 database incorporate data which are the intellectual property rights of © USGS (2006-2008), NASA (2000-2005), ESRI (1992-1998), CIAT (2004-2006), UNEP-WCMC (1993), WWF (2004), Commonwealth of Australia (2007), and Her Royal Majesty and the British Crown and are used under license. The HydroSHEDS v1 database and more information are available at https://www.hydrosheds.org.\nLehner, B., Grill, G. (2013). Global river hydrography and network routing: baseline data and new approaches to study the world's large river systems. Hydrological Processes, 27(15): 2171-2186. https://doi.org/10.1002/hyp.9740",
    ),
    (
        "BedMachine Antarctica",
        "v4",
        "NASA, citation demandee",
        "glace",
        "MEaSUREs BedMachine Antarctica, Version 4 [Data set]. NASA National Snow and Ice Data Center Distributed Active Archive Center. https://doi.org/10.5067/POJQI54A45HX",
    ),
    (
        "BedMachine Greenland",
        "v7",
        "NASA, citation demandee",
        "glace",
        "IceBridge BedMachine Greenland, Version 7 [Data set]. NASA National Snow and Ice Data Center Distributed Active Archive Center. https://doi.org/10.5067/7U2049INNRMP",
    ),
    (
        "EGM2008",
        "2,5 minutes (GeographicLib)",
        "domaine public (NGA)",
        "geoide",
        "Earth Gravitational Model 2008 (EGM2008), National Geospatial-Intelligence Agency; grid by GeographicLib.",
    ),
    (
        "Koppen-Geiger",
        "V3, 1991-2020",
        "CC BY 4.0 selon la page GloH2O ; confirmation demandee aux auteurs",
        "climat",
        "Beck, H.E., McVicar, T.R., Vergopolan, N., Berg, A., Lutsko, N.J., Dufour, A., Zeng, Z., Jiang, X., van Dijk, A.I.J.M., Miralles, D.G. (2023). High-resolution (1 km) Koppen-Geiger maps for 1901-2099 based on constrained CMIP6 projections. Scientific Data, 10, 724.",
    ),
    (
        "GLiM",
        "v1.0, 0,5 degre",
        "CC BY 3.0",
        "roches",
        "Hartmann, J., Moosdorf, N. (2012). Global Lithological Map Database v1.0 (gridded to 0.5° spatial resolution). PANGAEA. https://doi.org/10.1594/PANGAEA.788537",
    ),
    (
        "CRUST1.0",
        "1.0",
        "NON PRECISEE : a confirmer aux auteurs avant toute mise en vente",
        "croute",
        "Laske, G., Masters, G., Ma, Z., Pasyanos, M. (2013). Update on CRUST1.0 - A 1-degree Global Model of Earth's Crust. Geophys. Res. Abstracts, 15, EGU2013-2658.",
    ),
    (
        "PREM",
        "1981",
        "table scientifique publiee",
        "prem",
        "Dziewonski, A.M., Anderson, D.L. (1981). Preliminary reference Earth model. Physics of the Earth and Planetary Interiors, 25, 297-356.",
    ),
    ("Wikidata", "21 decembre 2026", "CC0", "sommets", "Wikidata contributors, CC0."),
];

/// Les fichiers qui decrivent la recette n'ont pas d'empreinte dans la liste : elle ne peut pas se contenir.
const HORS: [&str; 3] = ["manifeste.json", "empreintes.txt", ".DS_Store"];

fn fichiers(racine: &Path) -> Result<Vec<PathBuf>, String> {
    let (mut r, mut pile) = (Vec::new(), vec![racine.to_path_buf()]);
    while let Some(d) = pile.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{} : {e}", d.display()))? {
            let c = e.map_err(|e| e.to_string())?.path();
            let nom = c.file_name().unwrap().to_string_lossy().to_string();
            if c.is_dir() {
                pile.push(c);
            } else if nom.ends_with(".part") {
                return Err(format!("{} : ecriture coupee", c.display()));
            } else if !HORS.contains(&nom.as_str()) && !nom.starts_with("._") {
                r.push(c);
            }
        }
    }
    r.sort();
    Ok(r)
}

fn empreinte(c: &Path) -> Result<(String, u64), String> {
    let b = std::fs::read(c).map_err(|e| format!("{} : {e}", c.display()))?;
    Ok((Md5::digest(&b).iter().map(|o| format!("{o:02x}")).collect(), b.len() as u64))
}

pub fn fermer(d: &Dossiers) -> Result<(), String> {
    let r = &d.recette;
    // La recette est complete, ou elle ne se ferme pas.
    for calque in ["relief", "eau"] {
        let n = (-90..90).flat_map(|la| (-180..180).map(move |lo| (la, lo))).filter(|c| !r.join(calque).join(planete_recette::nom(c.0, c.1)).exists()).count();
        if n > 0 {
            return Err(format!("{calque} : {n} tuiles manquent"));
        }
    }
    for f in ["geoide.ept", "climat.ept", "roches.ept", "croute.ept", "prem.csv", "lacs.bin", "lacs-noms.tsv", "sommets.tsv", "rivieres", "couverture", "glace"] {
        if !r.join(f).exists() {
            return Err(format!("{f} manque"));
        }
    }
    let credits: String = SOURCES.iter().map(|s| format!("{} ({})\n{}\n\n", s.0, s.1, s.4)).collect();
    poser(&r.join("credits.txt"), format!("Donnees de la Terre\n\n{credits}").as_bytes())?;
    let liste = fichiers(r)?;
    let e: Vec<(String, u64)> = liste.par_iter().map(|c| empreinte(c)).collect::<Result<_, _>>()?;
    let mut calques: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut texte = String::new();
    for (c, (m, n)) in liste.iter().zip(&e) {
        let nom = c.strip_prefix(r).unwrap().to_string_lossy().to_string();
        let calque = nom.split(['/', '.']).next().unwrap().to_string();
        let q = calques.entry(calque).or_default();
        q.0 += 1;
        q.1 += n;
        texte += &format!("{m} {n} {nom}\n");
    }
    poser(&r.join("empreintes.txt"), texte.as_bytes())?;
    let total: u64 = e.iter().map(|e| e.1).sum();
    let j = serde_json::json!({
        "version": VERSION,
        "date": aujourdhui(),
        "octets": total,
        "fichiers": liste.len(),
        "empreintes": empreinte(&r.join("empreintes.txt"))?.0,
        "calques": calques.iter().map(|(n, c)| (n.clone(), serde_json::json!({"fichiers": c.0, "octets": c.1}))).collect::<serde_json::Map<_, _>>(),
        "sources": SOURCES.iter().map(|s| serde_json::json!({"nom": s.0, "version": s.1, "licence": s.2, "calques": s.3, "credit": s.4})).collect::<Vec<_>>(),
    });
    poser(&r.join("manifeste.json"), serde_json::to_string_pretty(&j).map_err(|e| e.to_string())?.as_bytes())?;
    for c in liste.iter().chain([&r.join("manifeste.json"), &r.join("empreintes.txt")]) {
        std::fs::set_permissions(c, std::fs::Permissions::from_mode(0o444)).map_err(|e| format!("{} : {e}", c.display()))?;
    }
    for (n, c) in &calques {
        println!("{n:<12} {:>6} fichiers, {}", c.0, octets(c.1));
    }
    println!("recette {VERSION} fermee : {} fichiers, {}", liste.len(), octets(total));
    Ok(())
}

pub fn verifier(d: &Dossiers) -> Result<(), String> {
    let r = &d.recette;
    let lire = |n: &str| std::fs::read_to_string(r.join(n)).map_err(|e| format!("{n} : {e}"));
    let j: serde_json::Value = serde_json::from_str(&lire("manifeste.json")?).map_err(|e| e.to_string())?;
    if j["empreintes"].as_str() != Some(&empreinte(&r.join("empreintes.txt"))?.0) {
        return Err("empreintes.txt n'est pas celui du manifeste".into());
    }
    let texte = lire("empreintes.txt")?;
    let voulus: BTreeMap<&str, &str> = texte.lines().filter_map(|l| l.splitn(3, ' ').nth(2).map(|n| (n, &l[..32]))).collect();
    let presents = fichiers(r)?;
    let fautes: Vec<String> = presents
        .par_iter()
        .filter_map(|c| {
            let n = c.strip_prefix(r).unwrap().to_string_lossy().to_string();
            match (voulus.get(n.as_str()), empreinte(c)) {
                (None, _) => Some(format!("{n} : en trop")),
                (Some(v), Ok(e)) if e.0 == **v => None,
                (_, Ok(_)) => Some(format!("{n} : change")),
                (_, Err(e)) => Some(e),
            }
        })
        .collect();
    if voulus.len() != presents.len() || !fautes.is_empty() {
        return Err(format!("{} fichiers attendus, {} presents ; {} fautes : {:?}", voulus.len(), presents.len(), fautes.len(), &fautes[..fautes.len().min(10)]));
    }
    println!("recette {} : {} fichiers verifies", j["version"].as_str().unwrap_or("?"), presents.len());
    Ok(())
}
