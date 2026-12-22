// Le lot D3 : le telechargement du brut, qu'on peut couper et reprendre, verifie fichier par fichier.
//
// La liste vient de l'inventaire (inventaire-v1.json, lot D2) : seuls les jeux requis, sans compte a ouvrir. Chaque
// fichier va dans EPICUBE_PLANETE_ARCHIVE/brut/<dossier du jeu>/<nom> (le disque Dev : la seule copie du brut).
//
// - Un fichier s'ecrit d'abord en `<nom>.part`. Coupe, il reprend ou il s'etait arrete (requete de plage).
// - Un tres gros fichier (GEDTM30, 432 Go) se telecharge en morceaux de 256 Mio, huit a la fois, ecrits a leur place
//   dans le `.part` ; les morceaux finis sont notes dans `<nom>.morceaux`, et seuls les autres reprennent.
// - A la fin, la taille doit etre celle de l'inventaire, et la somme MD5 aussi quand le serveur la donne (MD5 publiee,
//   ou ETag d'un envoi S3 en un seul morceau). Le fichier verifie est alors renomme, et note dans `verifies.txt`.
// - Le journal va dans EPICUBE_PLANETE_ARCHIVE/journal-telechargement.txt.

use crate::{octets, Dossiers};
use md5::{Digest, Md5};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Au-dessus de cette taille, sans somme a verifier, un fichier se telecharge en morceaux paralleles.
const GROS: u64 = 16_000_000_000;
const MORCEAU: u64 = 256 * 1024 * 1024;
/// Les telechargements en meme temps. Le brut va sur un disque dur USB : a 8, leurs ecritures et leurs
/// synchronisations le saturaient (4,5 Mo/s, puis plus rien) ; 3 suffisent a remplir la ligne. `EPICUBE_OUVRIERS`
/// le change.
const OUVRIERS: usize = 3;
const ESSAIS: u32 = 12;

struct Fichier {
    jeu: String,
    url: String,
    dest: PathBuf,
    taille: u64,
    md5: Option<String>,
    /// Derriere une connexion NASA Earthdata : demande avec le jeton (`earthdata-jeton.txt`).
    connexion: bool,
}

enum Tache {
    Entier(usize),
    Morceau(usize, u64),
}

struct Etat {
    fichiers: Vec<Fichier>,
    taches: Mutex<Vec<Tache>>,
    /// Pour chaque gros fichier : les morceaux deja ecrits, et combien restent.
    morceaux: Mutex<Vec<(HashSet<u64>, u64)>>,
    faits: AtomicU64,
    total: u64,
    journal: Mutex<File>,
    echecs: Mutex<Vec<String>>,
    verifies: Mutex<File>,
    fini: AtomicBool,
    agent: ureq::Agent,
    /// Sans redirection : celles des jeux NASA Earthdata se suivent a la main (`demande`).
    direct: ureq::Agent,
    /// Le jeton NASA Earthdata (une ligne dans l'archive, jamais affiche).
    jeton: Option<String>,
}

impl Etat {
    fn note(&self, ligne: &str) {
        let l = format!("[{}] {ligne}", heure());
        println!("{l}");
        if let Ok(mut j) = self.journal.lock() {
            let _ = writeln!(j, "{l}");
        }
    }
}

fn heure() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) % 86_400;
    format!("{:02}:{:02}:{:02} UTC", s / 3600, s / 60 % 60, s % 60)
}

fn part(dest: &Path) -> PathBuf {
    let mut p = dest.as_os_str().to_owned();
    p.push(".part");
    PathBuf::from(p)
}

fn liste_morceaux(dest: &Path) -> PathBuf {
    let mut p = dest.as_os_str().to_owned();
    p.push(".morceaux");
    PathBuf::from(p)
}

/// `seulement` : les jeux a telecharger, par leur id ; vide : tous les jeux requis.
pub fn lance(dossiers: &Dossiers, seulement: &[String]) -> Result<(), String> {
    let inv_chemin = dossiers.racine.join("inventaire-v1.json");
    let inv: serde_json::Value = serde_json::from_str(&fs::read_to_string(&inv_chemin).map_err(|e| format!("{}: {e}", inv_chemin.display()))?).map_err(|e| e.to_string())?;
    fs::create_dir_all(&dossiers.archive_brut).map_err(|e| e.to_string())?;
    let journal = OpenOptions::new().create(true).append(true).open(dossiers.archive.join("journal-telechargement.txt")).map_err(|e| e.to_string())?;
    let verifies_chemin = dossiers.archive_brut.join("verifies.txt");
    let deja: HashSet<String> = fs::read_to_string(&verifies_chemin).unwrap_or_default().lines().map(str::to_string).collect();
    let verifies = OpenOptions::new().create(true).append(true).open(&verifies_chemin).map_err(|e| e.to_string())?;

    // Le jeton NASA Earthdata, s'il est la : les jeux qui demandent cette connexion ne sont alors plus sautes.
    let jeton = fs::read_to_string(dossiers.archive.join("earthdata-jeton.txt")).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
    let mut fichiers = Vec::new();
    let mut sautes = Vec::new();
    let mut requetes = Vec::new();
    for j in inv["jeux"].as_array().ok_or("inventaire sans jeux")? {
        if j["requis"] != serde_json::Value::Bool(true) {
            continue;
        }
        let id = j["id"].as_str().unwrap_or("?").to_string();
        if !seulement.is_empty() && !seulement.contains(&id) {
            continue;
        }
        let connexion = match j["connexion"].as_str() {
            Some(c) if !c.contains("Earthdata") || jeton.is_none() => {
                sautes.push(format!("{id} ({c})"));
                continue;
            }
            c => c.is_some(),
        };
        let dossier = dossiers.archive_brut.join(j["dossier_brut"].as_str().unwrap_or(&id));
        if let Some(q) = j["requete_sparql"].as_str() {
            requetes.push((id, dossier, q.to_string()));
            continue;
        }
        for f in j["fichiers"].as_array().into_iter().flatten() {
            let (Some(url), Some(nom), Some(taille)) = (f["url"].as_str(), f["nom"].as_str(), f["taille"].as_u64()) else { continue };
            let md5 = f["md5"].as_str().map(str::to_lowercase).or_else(|| f["etag"].as_str().filter(|e| !e.contains('-') && e.len() == 32).map(str::to_lowercase));
            fichiers.push(Fichier { jeu: id.clone(), url: url.to_string(), dest: dossier.join(nom), taille, md5, connexion });
        }
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(90))
        .redirects(8)
        .user_agent("planete-prep/0.1 (telechargement)")
        .build();
    let direct = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(90))
        .redirects(0)
        .user_agent("planete-prep/0.1 (telechargement)")
        .build();
    let total: u64 = fichiers.iter().map(|f| f.taille).sum();
    let mut taches = Vec::new();
    let mut morceaux = Vec::new();
    let mut faits = 0u64;
    for (i, f) in fichiers.iter().enumerate() {
        let cle = f.dest.display().to_string();
        if deja.contains(&cle) && fs::metadata(&f.dest).map(|m| m.len()).ok() == Some(f.taille) {
            faits += f.taille;
            morceaux.push((HashSet::new(), 0));
            continue;
        }
        fs::create_dir_all(f.dest.parent().unwrap()).map_err(|e| e.to_string())?;
        if f.taille > GROS && f.md5.is_none() {
            let n = f.taille.div_ceil(MORCEAU);
            let finis: HashSet<u64> = if part(&f.dest).exists() {
                fs::read_to_string(liste_morceaux(&f.dest)).unwrap_or_default().lines().filter_map(|l| l.trim().parse().ok()).collect()
            } else {
                let _ = fs::remove_file(liste_morceaux(&f.dest));
                File::create(part(&f.dest)).and_then(|p| p.set_len(f.taille)).map_err(|e| e.to_string())?;
                HashSet::new()
            };
            for k in 0..n {
                if finis.contains(&k) {
                    faits += MORCEAU.min(f.taille - k * MORCEAU);
                } else {
                    taches.push(Tache::Morceau(i, k));
                }
            }
            let reste = n - finis.len() as u64;
            morceaux.push((finis, reste));
            if reste == 0 {
                taches.push(Tache::Entier(i));
            }
        } else {
            morceaux.push((HashSet::new(), 0));
            if let Ok(m) = fs::metadata(part(&f.dest)) {
                faits += m.len().min(f.taille);
            }
            taches.push(Tache::Entier(i));
        }
    }
    // Les plus gros d'abord : les morceaux de GEDTM30 occupent tous les ouvriers, puis les petits fichiers suivent.
    taches.reverse();

    let etat = Arc::new(Etat {
        fichiers,
        taches: Mutex::new(taches),
        morceaux: Mutex::new(morceaux),
        faits: AtomicU64::new(faits),
        total,
        journal: Mutex::new(journal),
        echecs: Mutex::new(Vec::new()),
        verifies: Mutex::new(verifies),
        fini: AtomicBool::new(false),
        agent,
        direct,
        jeton,
    });
    etat.note(&format!("debut : {} fichiers, {} ; deja la : {}", etat.fichiers.len(), octets(total), octets(faits)));
    for s in &sautes {
        etat.note(&format!("saute, compte necessaire : {s}"));
    }

    // Les sommets : une requete par classe (le service coupe a 60 s).
    for (id, dossier, _) in &requetes {
        if let Err(e) = sommets(&etat, dossier) {
            etat.note(&format!("{id} : {e}"));
            etat.echecs.lock().unwrap().push(format!("{id} : {e}"));
        }
    }

    let progres = {
        let etat = etat.clone();
        std::thread::spawn(move || {
            let debut = Instant::now();
            let depart = etat.faits.load(Ordering::Relaxed);
            while !etat.fini.load(Ordering::Relaxed) {
                for _ in 0..60 {
                    std::thread::sleep(Duration::from_secs(1));
                    if etat.fini.load(Ordering::Relaxed) {
                        return;
                    }
                }
                let f = etat.faits.load(Ordering::Relaxed);
                let debit = (f - depart) as f64 / debut.elapsed().as_secs_f64();
                let reste = if debit > 0.0 { (etat.total.saturating_sub(f)) as f64 / debit } else { f64::INFINITY };
                etat.note(&format!(
                    "{:.1} % : {} sur {} ; {:.1} Mo/s ; encore environ {:.1} h",
                    f as f64 / etat.total as f64 * 100.0,
                    octets(f),
                    octets(etat.total),
                    debit / 1e6,
                    reste / 3600.0
                ));
            }
        })
    };

    let n = std::env::var("EPICUBE_OUVRIERS").ok().and_then(|v| v.parse().ok()).filter(|n| (1..=32).contains(n)).unwrap_or(OUVRIERS);
    etat.note(&format!("{n} ouvriers"));
    let ouvriers: Vec<_> = (0..n)
        .map(|_| {
            let etat = etat.clone();
            std::thread::spawn(move || loop {
                let t = etat.taches.lock().unwrap().pop();
                let Some(t) = t else { break };
                let (i, nom) = match &t {
                    Tache::Entier(i) => (*i, etat.fichiers[*i].dest.display().to_string()),
                    Tache::Morceau(i, k) => (*i, format!("{} morceau {k}", etat.fichiers[*i].dest.display())),
                };
                let mut essai = 0;
                loop {
                    let r = match t {
                        Tache::Entier(i) => entier(&etat, i),
                        Tache::Morceau(i, k) => morceau(&etat, i, k),
                    };
                    match r {
                        Ok(()) => break,
                        Err(e) => {
                            essai += 1;
                            etat.note(&format!("{nom} : {e} (essai {essai})"));
                            if essai >= ESSAIS {
                                etat.echecs.lock().unwrap().push(format!("{} : {e}", etat.fichiers[i].jeu));
                                break;
                            }
                            std::thread::sleep(Duration::from_secs(5 * essai as u64));
                        }
                    }
                }
            })
        })
        .collect();
    for o in ouvriers {
        let _ = o.join();
    }
    etat.fini.store(true, Ordering::Relaxed);
    let _ = progres.join();

    let echecs = etat.echecs.lock().unwrap().clone();
    if echecs.is_empty() {
        etat.note(&format!("fini : {} verifies", octets(etat.faits.load(Ordering::Relaxed))));
        Ok(())
    } else {
        etat.note(&format!("fini avec {} echecs ; relancer `planete-prep telecharge` reprend ou l'on en est", echecs.len()));
        for e in &echecs {
            etat.note(&format!("  echec : {e}"));
        }
        Err(format!("{} echecs", echecs.len()))
    }
}

/// Un fichier entier : reprend son `.part`, puis le verifie et le renomme. Un gros fichier en morceaux arrive ici
/// une fois tous ses morceaux ecrits, pour la verification seulement.
/// L'hote d'une adresse (sans le port).
fn hote(url: &str) -> &str {
    let reste = url.split_once("://").map_or(url, |r| r.1);
    reste.split(['/', '?', '#']).next().unwrap_or("").split(':').next().unwrap_or("")
}

/// Demande le fichier `f` (sa plage `plage`, s'il y en a une). Un jeu NASA Earthdata envoie le jeton et suit lui-meme
/// ses redirections : la plage est redemandee a chaque saut, et le jeton ne part qu'aux hotes d'Earthdata, jamais a
/// l'adresse S3 signee ou il mene (qui refuserait deux autorisations).
fn demande(etat: &Etat, f: &Fichier, plage: Option<String>) -> Result<ureq::Response, String> {
    if !f.connexion {
        let mut req = etat.agent.get(&f.url);
        if let Some(p) = &plage {
            req = req.set("Range", p);
        }
        return req.call().map_err(|e| e.to_string());
    }
    let jeton = etat.jeton.as_deref().ok_or("pas de jeton NASA Earthdata")?;
    let mut url = f.url.clone();
    for _ in 0..10 {
        let h = hote(&url);
        let mut req = etat.direct.get(&url);
        if h.ends_with(".earthdata.nasa.gov") || h.ends_with(".earthdatacloud.nasa.gov") {
            req = req.set("Authorization", &format!("Bearer {jeton}"));
        }
        if let Some(p) = &plage {
            req = req.set("Range", p);
        }
        let rep = req.call().map_err(|e| match e {
            // Le message d'erreur ne doit pas montrer l'adresse signee ni rien du jeton : le statut suffit.
            ureq::Error::Status(c, _) => format!("statut {c} de {h}"),
            ureq::Error::Transport(t) => format!("transport vers {h} : {}", t.kind()),
        })?;
        if !(300..400).contains(&rep.status()) {
            return Ok(rep);
        }
        let suite = rep.header("Location").ok_or("redirection sans adresse")?.to_string();
        url = if suite.starts_with("http") {
            suite
        } else {
            let base = &url[..url.find("://").map_or(0, |i| i + 3) + hote(&url).len()];
            format!("{base}{suite}")
        };
    }
    Err("trop de redirections".into())
}

fn entier(etat: &Etat, i: usize) -> Result<(), String> {
    let f = &etat.fichiers[i];
    let p = part(&f.dest);
    let en_morceaux = f.taille > GROS && f.md5.is_none();
    if !en_morceaux {
        let mut deja = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        if deja > f.taille {
            fs::remove_file(&p).map_err(|e| e.to_string())?;
            deja = 0;
        }
        if deja < f.taille {
            let rep = demande(etat, f, (deja > 0).then(|| format!("bytes={deja}-")))?;
            // Un serveur qui ignore la plage renvoie tout : on repart de zero.
            if deja > 0 && rep.status() != 206 {
                etat.faits.fetch_sub(deja, Ordering::Relaxed);
                deja = 0;
            }
            let mut sortie = OpenOptions::new().create(true).write(true).open(&p).map_err(|e| e.to_string())?;
            sortie.set_len(deja).map_err(|e| e.to_string())?;
            sortie.seek(SeekFrom::Start(deja)).map_err(|e| e.to_string())?;
            let mut lecteur = rep.into_reader();
            let mut tampon = vec![0u8; 1 << 20];
            loop {
                let n = lecteur.read(&mut tampon).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                sortie.write_all(&tampon[..n]).map_err(|e| e.to_string())?;
                etat.faits.fetch_add(n as u64, Ordering::Relaxed);
            }
            sortie.sync_all().map_err(|e| e.to_string())?;
        }
    }
    let taille = fs::metadata(&p).map(|m| m.len()).map_err(|e| e.to_string())?;
    if taille != f.taille {
        return Err(format!("taille {taille} au lieu de {}", f.taille));
    }
    if let Some(attendu) = &f.md5 {
        let mut h = Md5::new();
        let mut lecteur = File::open(&p).map_err(|e| e.to_string())?;
        let mut tampon = vec![0u8; 1 << 20];
        loop {
            let n = lecteur.read(&mut tampon).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            h.update(&tampon[..n]);
        }
        let lu: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if &lu != attendu {
            etat.faits.fetch_sub(f.taille, Ordering::Relaxed);
            fs::remove_file(&p).map_err(|e| e.to_string())?;
            return Err(format!("MD5 {lu} au lieu de {attendu} : fichier efface, il repart de zero"));
        }
    }
    fs::rename(&p, &f.dest).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(liste_morceaux(&f.dest));
    let _ = writeln!(etat.verifies.lock().unwrap(), "{}", f.dest.display());
    if f.md5.is_some() {
        if f.taille > 1_000_000_000 {
            etat.note(&format!("verifie (taille et MD5) : {}", f.dest.display()));
        }
    } else {
        etat.note(&format!("verifie (taille ; pas de somme publiee) : {}", f.dest.display()));
    }
    Ok(())
}

/// Un morceau d'un gros fichier, ecrit a sa place dans le `.part`.
fn morceau(etat: &Etat, i: usize, k: u64) -> Result<(), String> {
    let f = &etat.fichiers[i];
    let debut = k * MORCEAU;
    let fin = (debut + MORCEAU).min(f.taille) - 1;
    let rep = demande(etat, f, Some(format!("bytes={debut}-{fin}")))?;
    if rep.status() != 206 {
        return Err(format!("le serveur ne sert pas la plage (statut {})", rep.status()));
    }
    let sortie = OpenOptions::new().write(true).open(part(&f.dest)).map_err(|e| e.to_string())?;
    let mut lecteur = rep.into_reader();
    let mut tampon = vec![0u8; 1 << 20];
    let mut pos = debut;
    while pos <= fin {
        let n = lecteur.read(&mut tampon).map_err(|e| {
            etat.faits.fetch_sub(pos - debut, Ordering::Relaxed);
            e.to_string()
        })?;
        if n == 0 {
            break;
        }
        sortie.write_all_at(&tampon[..n], pos).map_err(|e| e.to_string())?;
        pos += n as u64;
        etat.faits.fetch_add(n as u64, Ordering::Relaxed);
    }
    if pos != fin + 1 {
        etat.faits.fetch_sub(pos - debut, Ordering::Relaxed);
        return Err(format!("morceau coupe a {} sur {}", pos - debut, fin + 1 - debut));
    }
    sortie.sync_data().map_err(|e| e.to_string())?;
    let mut m = etat.morceaux.lock().unwrap();
    let (finis, reste) = &mut m[i];
    finis.insert(k);
    *reste -= 1;
    let mut liste = OpenOptions::new().create(true).append(true).open(liste_morceaux(&f.dest)).map_err(|e| e.to_string())?;
    writeln!(liste, "{k}").map_err(|e| e.to_string())?;
    liste.sync_data().map_err(|e| e.to_string())?;
    if *reste == 0 {
        // Le dernier morceau : la verification passe en tache.
        etat.taches.lock().unwrap().push(Tache::Entier(i));
    }
    Ok(())
}

/// Les sommets de Wikidata : une requete par classe, chacune gardee telle quelle en JSON.
fn sommets(etat: &Etat, dossier: &Path) -> Result<(), String> {
    fs::create_dir_all(dossier).map_err(|e| e.to_string())?;
    for (classe, nom) in [("Q8502", "montagnes"), ("Q207326", "sommets"), ("Q8072", "volcans")] {
        let dest = dossier.join(format!("{nom}-{classe}.json"));
        if dest.exists() {
            continue;
        }
        let q = format!(
            "SELECT ?s ?nom ?coord ?alt WHERE {{ ?s wdt:P31 wd:{classe} ; wdt:P625 ?coord ; p:P2044/psv:P2044 ?v . \
             ?v wikibase:quantityAmount ?alt ; wikibase:quantityUnit wd:Q11573 . \
             OPTIONAL {{ ?s rdfs:label ?nom . FILTER(LANG(?nom) = \"fr\") }} }}"
        );
        let url = format!("https://query.wikidata.org/sparql?format=json&query={}", crate::reseau::encode(&q));
        let mut corps = String::new();
        etat.agent
            .get(&url)
            .set("Accept", "application/sparql-results+json")
            .call()
            .map_err(|e| format!("{nom} : {e}"))?
            .into_reader()
            .take(2_000_000_000)
            .read_to_string(&mut corps)
            .map_err(|e| e.to_string())?;
        let v: serde_json::Value = serde_json::from_str(&corps).map_err(|e| format!("{nom} : reponse illisible ({e})"))?;
        let n = v["results"]["bindings"].as_array().map_or(0, |a| a.len());
        let tmp = dossier.join(format!("{nom}-{classe}.json.part"));
        fs::write(&tmp, &corps).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
        etat.note(&format!("sommets : {n} {nom} ({classe})"));
    }
    Ok(())
}
