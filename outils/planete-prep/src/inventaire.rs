// planete-prep inventaire : la liste exacte de chaque fichier a telecharger, sa taille et sa somme de controle,
// lue sur les serveurs sans rien telecharger. Ecrit inventaire-v1.json et inventaire-v1.txt a la racine.

use crate::jeux::{self, Jeu, Mesure};
use crate::reseau::{self, Reseau};
use crate::{aujourdhui, octets, Dossiers};
use serde_json::{json, Value};

pub struct Fichier {
    pub nom: String,
    pub url: String,
    pub taille: u64,
    pub etag: Option<String>,
    pub md5: Option<String>,
    pub modifie: Option<String>,
}

fn nom_de(url: &str) -> String {
    let sans_requete = url.split('?').next().unwrap_or(url);
    sans_requete.rsplit('/').next().unwrap_or(sans_requete).to_string()
}

/// Dans une liste S3 d'AWS, une ETag sans tiret est la somme MD5 du fichier (envoi en une seule partie).
fn md5_de_etag(etag: &str) -> Option<String> {
    (etag.len() == 32 && etag.bytes().all(|b| b.is_ascii_hexdigit())).then(|| etag.to_lowercase())
}

fn mesure(reseau: &Reseau, jeu: &Jeu) -> Result<Vec<Fichier>, String> {
    let mut fichiers = Vec::new();
    match &jeu.mesure {
        Mesure::Head(urls) => {
            for url in urls {
                let e = reseau.head(url)?;
                let taille = e.taille.ok_or_else(|| format!("HEAD {url} : pas de Content-Length"))?;
                fichiers.push(Fichier {
                    nom: nom_de(url),
                    url: url.clone(),
                    taille,
                    // L'ETag d'un serveur web quelconque n'est pas forcement une somme MD5 : on la garde telle quelle.
                    md5: None,
                    etag: e.etag,
                    modifie: e.modifie,
                });
            }
        }
        Mesure::ListeS3 { base, prefixes, garder } => {
            for prefixe in prefixes {
                for o in reseau::liste_s3(reseau, base, prefixe)? {
                    if !garder(&o.cle) {
                        continue;
                    }
                    fichiers.push(Fichier {
                        nom: nom_de(&o.cle),
                        url: format!("{base}/{}", o.cle),
                        taille: o.taille,
                        md5: md5_de_etag(&o.etag),
                        etag: Some(o.etag),
                        modifie: Some(o.modifie),
                    });
                }
            }
        }
        Mesure::Ceda { dossier, noms } => {
            let index = reseau.json(&format!("https://data.ceda.ac.uk{dossier}?json"))?;
            for nom in noms {
                let item = index["items"]
                    .as_array()
                    .and_then(|a| a.iter().find(|i| i["name"] == nom.as_str()))
                    .ok_or_else(|| format!("CEDA : {nom} absent de {dossier}"))?;
                fichiers.push(Fichier {
                    nom: nom.clone(),
                    url: item["download"].as_str().unwrap_or_default().to_string(),
                    taille: item["size"].as_u64().ok_or("CEDA : taille absente")?,
                    etag: None,
                    md5: item["md5"].as_str().map(str::to_string),
                    modifie: item["last_modified"].as_str().map(str::to_string),
                });
            }
        }
        Mesure::Cmr { collection, noms } => {
            let url = format!(
                "https://cmr.earthdata.nasa.gov/search/granules.umm_json?collection_concept_id={collection}&page_size=200"
            );
            let reponse = reseau.json(&url)?;
            let granules = reponse["items"].as_array().cloned().unwrap_or_default();
            for nom in noms {
                let mut trouve = false;
                for g in &granules {
                    let umm = &g["umm"];
                    let Some(lien) = umm["RelatedUrls"].as_array().and_then(|l| {
                        l.iter().find(|r| {
                            r["Type"] == "GET DATA"
                                && r["URL"].as_str().is_some_and(|u| u.starts_with("https://") && nom_de(u) == *nom)
                        })
                    }) else {
                        continue;
                    };
                    let info = &umm["DataGranule"]["ArchiveAndDistributionInformation"][0];
                    let taille = info["SizeInBytes"].as_u64().ok_or("CMR : taille absente")?;
                    let md5 = (info["Checksum"]["Algorithm"] == "MD5")
                        .then(|| info["Checksum"]["Value"].as_str().map(str::to_string))
                        .flatten();
                    fichiers.push(Fichier {
                        nom: nom.clone(),
                        url: lien["URL"].as_str().unwrap_or_default().to_string(),
                        taille,
                        etag: None,
                        md5,
                        modifie: g["meta"]["revision-date"].as_str().map(str::to_string),
                    });
                    trouve = true;
                    break;
                }
                if !trouve {
                    return Err(format!("CMR : {nom} absent de {collection}"));
                }
            }
        }
        Mesure::SourceForgeRss { rss, noms } => {
            let xml = reseau.texte(rss)?;
            for nom in noms {
                // <media:content ... url=".../NOM/download" filesize="N"><media:hash algo="md5">X</media:hash>
                let cle = format!("/{nom}/download\"");
                let i = xml.find(&cle).ok_or_else(|| format!("SourceForge : {nom} absent du fil"))?;
                let debut = xml[..i].rfind("url=\"").ok_or("SourceForge : adresse illisible")? + 5;
                let url = xml[debut..i + cle.len() - 1].to_string();
                let apres = &xml[i..];
                let taille = apres
                    .split("filesize=\"")
                    .nth(1)
                    .and_then(|s| s.split('"').next())
                    .and_then(|s| s.parse().ok())
                    .ok_or("SourceForge : taille illisible")?;
                let md5 = apres
                    .split("<media:hash algo=\"md5\">")
                    .nth(1)
                    .and_then(|s| s.split('<').next())
                    .map(str::to_string);
                fichiers.push(Fichier { nom: nom.clone(), url, taille, etag: None, md5, modifie: None });
            }
        }
        Mesure::Figshare { article, noms } => {
            let a = reseau.json(&format!("https://api.figshare.com/v2/articles/{article}"))?;
            for nom in noms {
                let f = a["files"]
                    .as_array()
                    .and_then(|l| l.iter().find(|f| f["name"] == nom.as_str()))
                    .ok_or_else(|| format!("figshare : {nom} absent de l'article {article}"))?;
                let md5 = f["supplied_md5"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or(f["computed_md5"].as_str())
                    .map(str::to_string);
                fichiers.push(Fichier {
                    nom: nom.clone(),
                    url: f["download_url"].as_str().unwrap_or_default().to_string(),
                    taille: f["size"].as_u64().ok_or("figshare : taille absente")?,
                    etag: None,
                    md5,
                    modifie: a["modified_date"].as_str().map(str::to_string),
                });
            }
        }
        Mesure::Aucune => {}
    }
    Ok(fichiers)
}

pub fn lance(dossiers: &Dossiers) -> Result<(), String> {
    if !dossiers.racine.is_dir() {
        return Err(format!("{} n'existe pas : lancer d'abord planete-prep verifie", dossiers.racine.display()));
    }
    let reseau = Reseau::new();
    let mut liste = Vec::new();
    let mut resume = Vec::new();
    let (mut total, mut total_options, mut erreurs) = (0u64, 0u64, 0);
    for jeu in jeux::tous() {
        eprintln!("mesure : {}", jeu.id);
        let (fichiers, erreur) = match mesure(&reseau, &jeu) {
            Ok(f) => (f, None),
            Err(e) => {
                erreurs += 1;
                (Vec::new(), Some(e))
            }
        };
        let taille: u64 = fichiers.iter().map(|f| f.taille).sum();
        if jeu.requis {
            total += taille;
        }
        total_options += taille;
        let connu = erreur.is_none() && !matches!(jeu.mesure, Mesure::Aucune);
        resume.push(format!(
            "{:<28} {:>6} fichier(s)  {:>34}  {}{}{}",
            jeu.id,
            fichiers.len(),
            if connu { octets(taille) } else { "inconnue".into() },
            if jeu.requis { "requis" } else { "facultatif" },
            jeu.connexion.map(|c| format!(", compte : {c}")).unwrap_or_default(),
            erreur.as_ref().map(|e| format!("\n    ERREUR : {e}")).unwrap_or_default(),
        ));
        liste.push(json!({
            "id": jeu.id,
            "nom": jeu.nom,
            "version": jeu.version,
            "dossier_brut": jeu.dossier,
            "requis": jeu.requis,
            "licence": jeu.licence,
            "page": jeu.page,
            "connexion": jeu.connexion,
            "remarque": jeu.remarque,
            "requete_sparql": jeu.requete,
            "taille_connue": connu,
            "nb_fichiers": fichiers.len(),
            "taille_octets": taille,
            "erreur": erreur,
            "fichiers": fichiers.iter().map(|f| json!({
                "nom": f.nom,
                "url": f.url,
                "taille": f.taille,
                "etag": f.etag,
                "md5": f.md5,
                "modifie": f.modifie,
            })).collect::<Vec<Value>>(),
        }));
    }
    let date = aujourdhui();
    let doc = json!({
        "inventaire": "recette v1 de la Terre",
        "date": date,
        "outil": concat!("planete-prep ", env!("CARGO_PKG_VERSION")),
        "methode": "HEAD, listes S3 et API publiques ; aucun fichier de donnees telecharge",
        "unite": "octets",
        "total_requis_octets": total,
        "total_avec_facultatifs_octets": total_options,
        "erreurs": erreurs,
        "jeux": liste,
    });
    let texte = format!(
        "Inventaire de la recette v1 de la Terre, le {date}\n\
         Lu sur les serveurs (HEAD, listes S3, API) sans rien telecharger. 1 Go = 10^9 octets.\n\n\
         {}\n\n\
         Total requis          : {}\n\
         Total avec facultatifs : {}\n\
         Erreurs : {erreurs}\n",
        resume.join("\n"),
        octets(total),
        octets(total_options),
    );
    let json_final = dossiers.racine.join("inventaire-v1.json");
    let txt_final = dossiers.racine.join("inventaire-v1.txt");
    // Ecrit d'abord dans travail/, puis renomme : jamais un inventaire a moitie ecrit.
    std::fs::create_dir_all(&dossiers.travail).map_err(|e| e.to_string())?;
    let json_tmp = dossiers.travail.join("inventaire-v1.json.part");
    let txt_tmp = dossiers.travail.join("inventaire-v1.txt.part");
    let corps = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    std::fs::write(&json_tmp, corps).map_err(|e| format!("{} : {e}", json_tmp.display()))?;
    std::fs::write(&txt_tmp, &texte).map_err(|e| format!("{} : {e}", txt_tmp.display()))?;
    std::fs::rename(&json_tmp, &json_final).map_err(|e| e.to_string())?;
    std::fs::rename(&txt_tmp, &txt_final).map_err(|e| e.to_string())?;
    print!("{texte}");
    println!("\necrit : {}\necrit : {}", json_final.display(), txt_final.display());
    if erreurs > 0 {
        return Err(format!("{erreurs} jeu(x) non mesure(s)"));
    }
    Ok(())
}
