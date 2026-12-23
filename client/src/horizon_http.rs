//! L'horizon pris en HTTP (lot J7 de `docs/plan-terre/07-jeu-et-service.md`) : quand le serveur de partie donne une
//! adresse (`ServerMsg::AdresseHorizon`), les tuiles viennent de la, d'un cache si possible, sans passer par lui. Elles
//! se gardent aussi sur le disque du joueur, `PLACE` au plus. Une tuile qui ne vient pas se redemande au serveur.
use shared::planete::horizon::{Donnees, Tuile};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Le dossier des tuiles gardees, a cote des captures.
const DOSSIER: &str = "cache/horizon";
/// Sa taille au plus, en octets.
const PLACE: u64 = 400 << 20;
const FILS: usize = 6;

pub struct Adresse {
    vers: Sender<Tuile>,
    faites: Receiver<(Tuile, Option<Vec<u8>>)>,
}

/// Une adresse que l'on accepte : du HTTP, sans mot de passe ni rien de cache.
fn valable(url: &str) -> bool {
    let reste = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    reste.is_some_and(|r| !r.is_empty() && url.len() < 300 && r.chars().all(|c| c.is_ascii_alphanumeric() || "-._:/[]".contains(c)))
}

impl Adresse {
    pub fn ouvrir(url: &str) -> Option<Adresse> {
        Adresse::ouvrir_dans(url, Path::new(DOSSIER))
    }

    fn ouvrir_dans(url: &str, dossier: &Path) -> Option<Adresse> {
        if !valable(url) {
            return None;
        }
        // Un dossier par adresse : deux versions de la Terre ne se melangent pas.
        let mien = dossier.join(&shared::mods::empreinte_de(url.as_bytes())[..12]);
        let _ = std::fs::create_dir_all(&mien);
        let (vers, a_faire) = channel::<Tuile>();
        let (retour, faites) = channel();
        let a_faire = Arc::new(Mutex::new(a_faire));
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(5)).timeout(Duration::from_secs(12)).redirects(3).max_idle_connections_per_host(FILS).build();
        let tout = dossier.to_path_buf();
        std::thread::spawn(move || purger(&tout, PLACE));
        for _ in 0..FILS {
            let (a_faire, retour, agent, url, mien) = (a_faire.clone(), retour.clone(), agent.clone(), url.to_string(), mien.clone());
            std::thread::spawn(move || loop {
                let t = a_faire.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok(t) = t else { return };
                if retour.send((t, prendre(&agent, &url, &mien, t))).is_err() {
                    return;
                }
            });
        }
        Some(Adresse { vers, faites })
    }

    pub fn demander(&self, list: Vec<Tuile>) {
        for t in list {
            let _ = self.vers.send(t);
        }
    }

    /// Les tuiles arrivees, et celles qui ne viendront pas d'ici.
    pub fn arrivees(&self) -> (Vec<(Tuile, Vec<u8>)>, Vec<Tuile>) {
        let (mut la, mut non) = (Vec::new(), Vec::new());
        for (t, b) in self.faites.try_iter() {
            match b {
                Some(b) => la.push((t, b)),
                None => non.push(t),
            }
        }
        (la, non)
    }
}

fn prendre(agent: &ureq::Agent, url: &str, dossier: &Path, t: Tuile) -> Option<Vec<u8>> {
    use std::io::Read;
    let f = dossier.join(format!("{}-{}-{}-{}", t.niveau, t.face, t.x, t.z));
    if let Some(b) = std::fs::read(&f).ok().filter(|b| Donnees::deballer(b).is_some()) {
        return Some(b);
    }
    let r = agent.get(&format!("{url}/horizon/{}/{}/{}/{}", t.niveau, t.face, t.x, t.z)).call().ok()?;
    let mut b = Vec::new();
    r.into_reader().take(1 << 20).read_to_end(&mut b).ok()?;
    Donnees::deballer(&b)?;
    let _ = std::fs::write(&f, &b);
    Some(b)
}

/// Ote les tuiles les plus vieilles tant que le dossier depasse `place`.
fn purger(dossier: &Path, place: u64) {
    let mut tout: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
    for d in std::fs::read_dir(dossier).into_iter().flatten().flatten().filter(|d| d.path().is_dir()) {
        for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
            if let Ok(m) = f.metadata() {
                tout.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), f.path()));
            }
        }
    }
    let mut taille: u64 = tout.iter().map(|f| f.1).sum();
    if taille <= place {
        return;
    }
    tout.sort();
    // Un quart de moins que la limite, pour ne pas recommencer a chaque partie.
    for (_, n, f) in tout {
        if taille <= place / 4 * 3 {
            break;
        }
        if std::fs::remove_file(&f).is_ok() {
            taille -= n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    #[test]
    fn les_tuiles_viennent_en_http_puis_du_disque() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essais/horizon-http-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let n = shared::planete::horizon::L.pow(2);
        let b = Donnees { h: vec![7; n], m: vec![[1, 2, 3]; n] }.emballer();
        let corps = b.clone();
        // Un petit service : une bonne tuile, et rien au niveau 9.
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut ligne = String::new();
                BufReader::new(s.try_clone().unwrap()).read_line(&mut ligne).unwrap();
                let r = if ligne.starts_with("GET /1.1/horizon/3/2/1/0 ") { corps.clone() } else { Vec::new() };
                let _ = write!(s, "HTTP/1.1 {}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", if r.is_empty() { "404 Non" } else { "200 OK" }, r.len());
                let _ = s.write_all(&r);
            }
        });
        let (la, pas) = (Tuile { face: 2, niveau: 3, x: 1, z: 0 }, Tuile { face: 2, niveau: 9, x: 1, z: 0 });
        let url = format!("http://127.0.0.1:{port}/1.1");
        let a = Adresse::ouvrir_dans(&url, &d).unwrap();
        a.demander(vec![la, pas]);
        let (mut oui, mut non) = (Vec::new(), Vec::new());
        for _ in 0..100 {
            let (x, y) = a.arrivees();
            oui.extend(x);
            non.extend(y);
            if oui.len() + non.len() == 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!((oui, non), (vec![(la, b.clone())], vec![pas]));
        // Le service parti, le disque la rend.
        let sourd = ureq::AgentBuilder::new().timeout(Duration::from_millis(200)).build();
        let mien = d.join(&shared::mods::empreinte_de(url.as_bytes())[..12]);
        assert_eq!(prendre(&sourd, "http://127.0.0.1:1", &mien, la), Some(b));
        purger(&d, 0);
        assert_eq!(prendre(&sourd, "http://127.0.0.1:1", &mien, la), None);
        for u in ["ftp://a/b", "http://", "https://moi:secret@a/b", "https://a/b?c=d", "file:///etc"] {
            assert!(Adresse::ouvrir_dans(u, &d).is_none(), "{u}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
