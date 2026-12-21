// Le reseau, en lecture seule et sans jamais telecharger un jeu de donnees : des requetes HEAD, et des
// pages courtes (listes S3, API JSON, fil RSS). Une page plus grosse que LIMITE est refusee.

use std::io::Read;
use std::time::Duration;

/// Plus grosse page lue en entier. Une page de liste S3 de 1000 objets fait environ 400 Ko.
const LIMITE: u64 = 16 * 1024 * 1024;

pub struct Reseau {
    agent: ureq::Agent,
}

/// Ce qu'une requete HEAD apprend d'un fichier.
pub struct Entete {
    pub taille: Option<u64>,
    pub etag: Option<String>,
    pub modifie: Option<String>,
}

impl Reseau {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(20))
            .timeout(Duration::from_secs(120))
            .redirects(8)
            .user_agent("planete-prep/0.1 (inventaire sans telechargement)")
            .build();
        Reseau { agent }
    }

    pub fn head(&self, url: &str) -> Result<Entete, String> {
        let rep = self.agent.head(url).call().map_err(|e| format!("HEAD {url} : {e}"))?;
        let entete = |nom: &str| rep.header(nom).map(|s| s.trim().to_string());
        Ok(Entete {
            taille: entete("Content-Length").and_then(|s| s.parse().ok()),
            etag: entete("ETag").map(|s| s.trim_matches('"').to_string()),
            modifie: entete("Last-Modified"),
        })
    }

    /// Lit une page courte. Refuse ce qui depasse LIMITE : on ne lit jamais un fichier de donnees.
    pub fn texte(&self, url: &str) -> Result<String, String> {
        let rep = self.agent.get(url).call().map_err(|e| format!("GET {url} : {e}"))?;
        if let Some(n) = rep.header("Content-Length").and_then(|s| s.trim().parse::<u64>().ok()) {
            if n > LIMITE {
                return Err(format!("GET {url} : {n} octets, trop gros pour une page ; refuse"));
            }
        }
        let mut corps = String::new();
        rep.into_reader()
            .take(LIMITE + 1)
            .read_to_string(&mut corps)
            .map_err(|e| format!("GET {url} : {e}"))?;
        if corps.len() as u64 > LIMITE {
            return Err(format!("GET {url} : page de plus de {LIMITE} octets ; refuse"));
        }
        Ok(corps)
    }

    pub fn json(&self, url: &str) -> Result<serde_json::Value, String> {
        let t = self.texte(url)?;
        serde_json::from_str(&t).map_err(|e| format!("JSON de {url} : {e}"))
    }
}

/// Encode une valeur pour la mettre dans une adresse (RFC 3986 : seuls les caracteres surs restent tels quels).
pub fn encode(s: &str) -> String {
    let mut r = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => r.push(b as char),
            _ => r.push_str(&format!("%{b:02X}")),
        }
    }
    r
}

/// Un objet d'une liste S3.
pub struct ObjetS3 {
    pub cle: String,
    pub taille: u64,
    pub etag: String,
    pub modifie: String,
}

fn deschappe(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// La valeur de la premiere balise <nom>...</nom> du morceau de XML.
fn balise<'a>(xml: &'a str, nom: &str) -> Option<&'a str> {
    let debut = format!("<{nom}>");
    let fin = format!("</{nom}>");
    let i = xml.find(&debut)? + debut.len();
    let j = xml[i..].find(&fin)? + i;
    Some(&xml[i..j])
}

/// Toute la liste d'un prefixe d'un seau S3 public, page par page (ListObjectsV2, 1000 objets par page).
pub fn liste_s3(reseau: &Reseau, base: &str, prefixe: &str) -> Result<Vec<ObjetS3>, String> {
    let mut objets = Vec::new();
    let mut jeton: Option<String> = None;
    loop {
        let mut url = format!("{base}/?list-type=2&max-keys=1000&prefix={}", encode(prefixe));
        if let Some(j) = &jeton {
            url.push_str(&format!("&continuation-token={}", encode(j)));
        }
        let xml = reseau.texte(&url)?;
        if xml.contains("<Error>") {
            return Err(format!("liste S3 {url} : {}", balise(&xml, "Message").unwrap_or("erreur")));
        }
        let mut reste = xml.as_str();
        while let Some(i) = reste.find("<Contents>") {
            let j = reste[i..].find("</Contents>").ok_or("liste S3 : <Contents> sans fin")? + i;
            let bloc = &reste[i..j];
            objets.push(ObjetS3 {
                cle: deschappe(balise(bloc, "Key").unwrap_or("")),
                taille: balise(bloc, "Size").and_then(|s| s.parse().ok()).unwrap_or(0),
                etag: deschappe(balise(bloc, "ETag").unwrap_or("")).trim_matches('"').to_string(),
                modifie: balise(bloc, "LastModified").unwrap_or("").to_string(),
            });
            reste = &reste[j..];
        }
        if balise(&xml, "IsTruncated") == Some("true") {
            jeton = balise(&xml, "NextContinuationToken").map(deschappe);
            if jeton.is_none() {
                return Err("liste S3 tronquee sans jeton de suite".into());
            }
        } else {
            return Ok(objets);
        }
    }
}
