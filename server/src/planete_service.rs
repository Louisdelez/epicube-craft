//! Le service Terre a part (lot J7 de `docs/plan-terre/07-jeu-et-service.md`) : un programme qui lit la recette et repond
//! en HTTP, pour plusieurs serveurs de partie et, l'horizon, pour les joueurs eux-memes. Tout ce qu'il repond ne depend
//! que de l'adresse demandee et ne change jamais : un cache (nginx, un reseau de diffusion) peut tout garder. Il n'ecrit
//! rien et n'a rien a sauver. Le guide : `docs/plan-terre/service.md`.
//!
//! `<nom>` est une version (« 1.1 »), ou l'empreinte des versions melangees d'une partie (voir `editions`), que son serveur
//! depose par `POST /editions`. Les adresses :
//! - `/sante`, `/versions`, `/credits`, `/chiffres` ;
//! - `/<nom>/horizon/<niveau>/<face>/<x>/<z>` : une tuile, ouverte a tous ;
//! - `/<nom>/colonne/<cx>/<cz>`, `/<nom>/cube/<cx>/<cy>/<cz>`, `/<nom>/bourg/<lieu>`, `/<nom>/naissance/<n>` : pour les serveurs de partie, qui
//!   donnent la cle du service s'il en a une.
use super::editions::{Editions, Locale};
use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering::Relaxed};
use std::sync::Condvar;

/// Les connexions gardees ouvertes a la fois, et ce que l'une peut rester sans rien dire.
const CONNEXIONS: i64 = 4096;
const SILENCE: Duration = Duration::from_secs(30);
/// Au-dela de tant de demandes qui attendent un coeur, on renvoie : « plus tard ».
const ATTENTE: usize = 2048;
const CORPS_MAX: usize = 8 << 20;
const EDITIONS_MAX: usize = 64;

const SORTES: [&str; 5] = ["horizon", "colonne", "cube", "naissance", "autre"];

#[derive(Default)]
struct Compte {
    demandes: AtomicU64,
    octets: AtomicU64,
    micros: AtomicU64,
}

pub struct ServiceTerre {
    locale: Locale,
    cle: Option<String>,
    editions: Mutex<Vec<(String, Arc<Service>, Editions)>>,
    comptes: [Compte; SORTES.len()],
    refus: AtomicU64,
    connexions: AtomicI64,
    /// Les coeurs libres, et combien les attendent.
    coeurs: Mutex<(usize, usize)>,
    libre: Condvar,
    depuis: Instant,
}

/// Ce qu'on repond : le code, la sorte de contenu, les octets, et si c'est pour toujours.
struct Reponse {
    code: u16,
    sorte: &'static str,
    corps: Vec<u8>,
    toujours: bool,
    vers: Option<String>,
}

impl Reponse {
    fn octets(corps: Vec<u8>) -> Reponse {
        Reponse { code: 200, sorte: "application/octet-stream", corps, toujours: true, vers: None }
    }
    fn texte(code: u16, t: impl Into<String>) -> Reponse {
        Reponse { code, sorte: "text/plain; charset=utf-8", corps: t.into().into_bytes(), toujours: false, vers: None }
    }
    fn json(v: &serde_json::Value) -> Reponse {
        Reponse { code: 200, sorte: "application/json", corps: v.to_string().into_bytes(), toujours: false, vers: None }
    }
}

/// Une colonne pour un serveur de partie : son toit, son sol, son eau et ses milieux.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ColonneDite {
    pub toit: Vec<i32>,
    pub sol: Vec<i32>,
    pub eau: Vec<bool>,
    pub milieux: [u8; 16],
}

impl ServiceTerre {
    /// `fils` : combien de calculs a la fois.
    pub fn ouvrir(recette: &std::path::Path, horizon: PathBuf, cle: Option<String>, fils: usize) -> std::io::Result<Arc<ServiceTerre>> {
        Ok(Arc::new(ServiceTerre {
            locale: Locale::ouvrir(recette, horizon)?,
            cle,
            editions: Default::default(),
            comptes: Default::default(),
            refus: Default::default(),
            connexions: Default::default(),
            coeurs: Mutex::new((fils.max(1), 0)),
            libre: Condvar::new(),
            depuis: Instant::now(),
        }))
    }

    /// Repond a tous ceux qui se connectent, sans fin.
    pub fn servir(self: Arc<Self>, ecoute: TcpListener) {
        for s in ecoute.incoming().flatten() {
            if self.connexions.load(Relaxed) >= CONNEXIONS {
                self.refus.fetch_add(1, Relaxed);
                continue;
            }
            self.connexions.fetch_add(1, Relaxed);
            let moi = self.clone();
            let fil = std::thread::Builder::new().name("terre-http".into()).stack_size(1 << 20).spawn(move || {
                let _ = moi.converser(s);
                moi.connexions.fetch_sub(1, Relaxed);
            });
            if fil.is_err() {
                self.connexions.fetch_sub(1, Relaxed);
            }
        }
    }

    fn converser(&self, s: TcpStream) -> std::io::Result<()> {
        s.set_nodelay(true)?;
        s.set_read_timeout(Some(SILENCE))?;
        s.set_write_timeout(Some(SILENCE))?;
        let mut sortie = s.try_clone()?;
        let mut entree = BufReader::with_capacity(4096, s);
        loop {
            // La demande et ses en-tetes, huit Ko au plus.
            let mut tete = (&mut entree).take(8192);
            let mut ligne = String::new();
            if tete.read_line(&mut ligne)? == 0 {
                return Ok(());
            }
            let mut mots = ligne.split_whitespace();
            let (methode, chemin) = (mots.next().unwrap_or("").to_string(), mots.next().unwrap_or("").to_string());
            let (mut long, mut ferme, mut cle) = (0usize, false, None);
            loop {
                let mut l = String::new();
                if tete.read_line(&mut l)? == 0 {
                    return Ok(());
                }
                let Some((n, v)) = l.trim_end().split_once(':') else { break };
                let v = v.trim();
                match n.to_ascii_lowercase().as_str() {
                    "content-length" => long = v.parse().unwrap_or(usize::MAX),
                    "connection" => ferme = v.eq_ignore_ascii_case("close"),
                    "x-epicube-cle" => cle = Some(v.to_string()),
                    _ => {}
                }
            }
            if long > CORPS_MAX {
                return self.dire(&mut sortie, &methode, Reponse::texte(413, "trop long"), true);
            }
            let mut corps = vec![0u8; long];
            entree.read_exact(&mut corps)?;
            let admis = self.cle.is_none() || self.cle == cle;
            // Une demande qui fait tomber son calcul ne doit pas emporter le service.
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.repondre(&methode, &chemin, &corps, admis))).unwrap_or_else(|_| Reponse::texte(500, "le calcul a echoue"));
            self.dire(&mut sortie, &methode, r, ferme)?;
            if ferme {
                return Ok(());
            }
        }
    }

    fn dire(&self, s: &mut TcpStream, methode: &str, r: Reponse, ferme: bool) -> std::io::Result<()> {
        let titre = match r.code {
            200 => "OK",
            301 => "Moved Permanently",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            413 => "Content Too Large",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        };
        let mut t = format!("HTTP/1.1 {} {titre}\r\nContent-Type: {}\r\nContent-Length: {}\r\n", r.code, r.sorte, r.corps.len());
        t += if r.toujours { "Cache-Control: public, max-age=31536000, immutable\r\n" } else { "Cache-Control: no-store\r\n" };
        if let Some(v) = r.vers {
            t += &format!("Location: {v}\r\n");
        }
        if r.code == 503 {
            t += "Retry-After: 2\r\n";
        }
        t += if ferme { "Connection: close\r\n\r\n" } else { "\r\n" };
        let mut b = t.into_bytes();
        if methode != "HEAD" {
            b.extend(r.corps);
        }
        s.write_all(&b)
    }

    fn repondre(&self, methode: &str, chemin: &str, corps: &[u8], admis: bool) -> Reponse {
        let chemin = chemin.split('?').next().unwrap_or("");
        let m: Vec<&str> = chemin.trim_matches('/').split('/').collect();
        let debut = Instant::now();
        let (sorte, r) = match (methode, &m[..]) {
            ("POST", ["editions"]) if admis => (4, self.deposer(corps)),
            ("GET" | "HEAD", ["sante"]) => (4, self.sante()),
            ("GET" | "HEAD", ["versions"]) => (4, self.versions()),
            ("GET" | "HEAD", ["credits"]) => (4, self.credits()),
            ("GET" | "HEAD", ["chiffres"]) if admis => (4, Reponse::texte(200, self.chiffres())),
            ("GET" | "HEAD", [nom, "horizon", reste @ ..]) => (0, self.horizon(nom, reste)),
            ("GET" | "HEAD", [nom, "colonne", cx, cz]) if admis => (1, self.pour(nom, [cx, "0", cz], |s, [cx, _, cz]| {
                let (x0, z0) = (cx * 16, cz * 16);
                let sols: Vec<(i32, bool)> = (0..256).map(|k| s.sol(x0 + k % 16, z0 + k / 16)).collect();
                let c = ColonneDite { toit: s.toit(cx, cz).to_vec(), sol: sols.iter().map(|v| v.0).collect(), eau: sols.iter().map(|v| v.1).collect(), milieux: s.milieux(cx, cz) };
                shared::cube::serrer(&bincode::serialize(&c).unwrap_or_default())
            })),
            ("GET" | "HEAD", [nom, "cube", cx, cy, cz]) if admis => (2, self.pour(nom, [cx, cy, cz], |s, [cx, cy, cz]| shared::cube::emballer(&s.cube(cx, cy, cz)))),
            ("GET" | "HEAD", [nom, "bourg", i]) if admis => (1, self.pour(nom, [i, "0", "0"], |s, [i, ..]| shared::cube::serrer(&bincode::serialize(&Source::bourg(s, i.max(0) as usize)).unwrap_or_default()))),
            ("GET" | "HEAD", [nom, "naissance", n]) if admis => (3, match (self.edition(nom), n.parse::<u64>()) {
                (Some(s), Ok(n)) => {
                    let (a, b) = self.calculer(|| s.naissance(n)).unwrap_or((f64::NAN, f64::NAN));
                    if a.is_nan() { Reponse::texte(503, "plus tard") } else { Reponse { toujours: true, ..Reponse::texte(200, format!("{a} {b}")) } }
                }
                (None, _) => Reponse::texte(404, "edition inconnue"),
                _ => Reponse::texte(400, "nombre"),
            }),
            ("GET" | "HEAD", ["chiffres"] | [_, "colonne" | "cube" | "bourg" | "naissance", ..]) | ("POST", ["editions"]) => (4, Reponse::texte(403, "la cle du service manque")),
            ("GET" | "HEAD", _) => (4, Reponse::texte(404, "rien ici")),
            _ => (4, Reponse::texte(405, "GET seulement")),
        };
        let c = &self.comptes[sorte];
        c.demandes.fetch_add(1, Relaxed);
        c.octets.fetch_add(r.corps.len() as u64, Relaxed);
        c.micros.fetch_add(debut.elapsed().as_micros() as u64, Relaxed);
        if r.code >= 400 {
            self.refus.fetch_add(1, Relaxed);
        }
        r
    }

    /// Fait ce calcul des qu'un coeur est libre ; None s'il y a trop de monde.
    fn calculer<T>(&self, f: impl FnOnce() -> T) -> Option<T> {
        {
            let mut c = self.coeurs.lock().unwrap_or_else(|e| e.into_inner());
            if c.1 >= ATTENTE {
                return None;
            }
            c.1 += 1;
            while c.0 == 0 {
                c = self.libre.wait(c).unwrap_or_else(|e| e.into_inner());
            }
            c.0 -= 1;
            c.1 -= 1;
        }
        struct Rendre<'a>(&'a ServiceTerre);
        impl std::ops::Drop for Rendre<'_> {
            fn drop(&mut self) {
                self.0.coeurs.lock().unwrap_or_else(|e| e.into_inner()).0 += 1;
                self.0.libre.notify_one();
            }
        }
        let _r = Rendre(self);
        Some(f())
    }

    fn pour(&self, nom: &str, ou: [&str; 3], f: impl FnOnce(&Service, [i32; 3]) -> Vec<u8>) -> Reponse {
        let ou = ou.map(|v| v.parse::<i32>().ok().filter(|v| v.unsigned_abs() < 1 << 27));
        let [Some(a), Some(b), Some(c)] = ou else { return Reponse::texte(400, "adresse") };
        let Some(s) = self.edition(nom) else { return Reponse::texte(404, "edition inconnue") };
        self.calculer(|| f(&s, [a, b, c])).map_or_else(|| Reponse::texte(503, "plus tard"), Reponse::octets)
    }

    fn horizon(&self, nom: &str, m: &[&str]) -> Reponse {
        let v: Vec<u32> = m.iter().filter_map(|v| v.parse().ok()).collect();
        let t = match (&v[..], m.len()) {
            (&[niveau, face, x, z], 4) if niveau < 256 && face < 256 => Tuile { face: face as u8, niveau: niveau as u8, x, z },
            _ => return Reponse::texte(400, "adresse"),
        };
        if !t.existe() {
            return Reponse::texte(404, "pas de tuile ici");
        }
        let Some(s) = self.edition(nom) else { return Reponse::texte(404, "edition inconnue") };
        // Loin de ce qu'une partie a garde, sa tuile est celle de tout le monde : une seule copie dans le cache.
        if s.etages.len() > 1 && !s.garde_ici(t) {
            let v = self.locale.derniere_de(&s.nom);
            return Reponse { code: 301, toujours: true, vers: Some(format!("/{}/horizon/{}/{}/{}/{}", v.unwrap_or_else(|| self.locale.derniere().to_string()), t.niveau, t.face, t.x, t.z)), ..Reponse::texte(301, "") };
        }
        match self.calculer(|| s.horizon(t)) {
            Some(Some(b)) => Reponse::octets(b),
            Some(None) => Reponse::texte(404, "pas de tuile ici"),
            None => Reponse::texte(503, "plus tard"),
        }
    }

    fn edition(&self, nom: &str) -> Option<Arc<Service>> {
        let mut e = self.editions.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = e.iter().position(|x| x.0 == nom) {
            // La derniere demandee passe devant : la plus oubliee s'en ira la premiere.
            let x = e.remove(k);
            let s = x.1.clone();
            e.push(x);
            return Some(s);
        }
        let v = self.locale.versions().into_iter().find(|v| v.to_string() == nom)?;
        self.garder(&mut e, Editions::neuve(v)).ok()
    }

    fn garder(&self, e: &mut Vec<(String, Arc<Service>, Editions)>, ed: Editions) -> Result<Arc<Service>, String> {
        let s = self.locale.service(&ed)?;
        if e.len() >= EDITIONS_MAX {
            e.remove(0);
        }
        e.push((ed.nom(), s.clone(), ed));
        Ok(s)
    }

    fn deposer(&self, corps: &[u8]) -> Reponse {
        let Some(ed) = serde_json::from_slice::<Editions>(corps).ok().filter(|e| e.valable()) else { return Reponse::texte(400, "editions illisibles") };
        let mut e = self.editions.lock().unwrap_or_else(|e| e.into_inner());
        let nom = ed.nom();
        if !e.iter().any(|x| x.0 == nom) {
            if let Err(m) = self.garder(&mut e, ed) {
                return Reponse::texte(404, m);
            }
        }
        Reponse::texte(200, nom)
    }

    /// Le service va bien s'il lit encore la recette : le niveau du sol au Cervin.
    fn sante(&self) -> Reponse {
        let s = self.locale.service(&Editions::neuve(self.locale.derniere()));
        let (x, z) = globe::colonne_de(45.9763, 7.6586);
        match s.map(|s| s.recette().relief(45.9763, 7.6586).map(|h| h > 4000.0).unwrap_or(false) && globe::sur_face(x as i32, z as i32)) {
            Ok(true) => Reponse::texte(200, "ok"),
            _ => Reponse::texte(503, "la recette ne se lit plus"),
        }
    }

    fn versions(&self) -> Reponse {
        let d = self.locale.derniere();
        Reponse::json(&serde_json::json!({ "derniere": d, "versions": self.locale.versions() }))
    }

    fn credits(&self) -> Reponse {
        match self.locale.credits() {
            Some(v) => Reponse::json(&v),
            None => Reponse::texte(404, "la recette n'a pas de manifeste"),
        }
    }

    /// Les chiffres du service, au format que lit Prometheus.
    pub fn chiffres(&self) -> String {
        let mut t = String::new();
        for (n, c) in SORTES.iter().zip(&self.comptes) {
            t += &format!("terre_demandes{{sorte=\"{n}\"}} {}\nterre_octets{{sorte=\"{n}\"}} {}\nterre_secondes{{sorte=\"{n}\"}} {:.3}\n", c.demandes.load(Relaxed), c.octets.load(Relaxed), c.micros.load(Relaxed) as f64 / 1e6);
        }
        let attente = self.coeurs.lock().unwrap_or_else(|e| e.into_inner()).1;
        t + &format!("terre_refus {}\nterre_connexions {}\nterre_attente {attente}\nterre_editions {}\nterre_ouvert_secondes {}\n", self.refus.load(Relaxed), self.connexions.load(Relaxed), self.editions.lock().unwrap_or_else(|e| e.into_inner()).len(), self.depuis.elapsed().as_secs())
    }
}
