//! Un serveur de partie dont la Terre vient du service a part (lot J7, voir `service`) : `EPICUBE_TERRE` dit son adresse
//! (« http://10.0.0.2:25680 »), `EPICUBE_TERRE_CLE` sa cle. Si le service ne repond plus, la partie attend qu'il revienne :
//! rien ne s'invente, donc rien de faux ne se sauve.
use super::editions::{Editions, Fabrique, Version};
use super::service::ColonneDite;
use std::io::Read;
use super::*;

const COLONNES: usize = 8000;
const CUBES: usize = 8000;

struct Lien {
    base: String,
    cle: Option<String>,
    agent: ureq::Agent,
}

enum Raison {
    /// Le service ne repond pas, ou trop de monde.
    Attendre(String),
    /// Il ne connait pas ces versions (il a redemarre).
    Inconnue,
    Non(String),
}

impl Lien {
    fn demander(&self, chemin: &str, corps: Option<&[u8]>) -> Result<Vec<u8>, Raison> {
        let url = format!("{}/{chemin}", self.base);
        let mut r = if corps.is_some() { self.agent.post(&url) } else { self.agent.get(&url) };
        if let Some(c) = &self.cle {
            r = r.set("X-Epicube-Cle", c);
        }
        match corps.map_or_else(|| r.clone().call(), |b| r.clone().send_bytes(b)) {
            Ok(rep) => {
                let mut o = Vec::new();
                rep.into_reader().take(16 << 20).read_to_end(&mut o).map_err(|e| Raison::Attendre(e.to_string()))?;
                Ok(o)
            }
            Err(ureq::Error::Status(404, _)) if corps.is_none() => Err(Raison::Inconnue),
            Err(ureq::Error::Status(c, rep)) if c < 500 => Err(Raison::Non(rep.into_string().unwrap_or_default())),
            Err(e) => Err(Raison::Attendre(e.to_string())),
        }
    }
}

pub(super) struct Distant {
    lien: Arc<Lien>,
    derniere: Version,
}

impl Distant {
    pub fn ouvrir(adresse: &str, cle: Option<String>) -> Result<Distant, String> {
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(4)).timeout(Duration::from_secs(30)).max_idle_connections_per_host(64).build();
        let lien = Lien { base: adresse.trim_end_matches('/').to_string(), cle, agent };
        let b = lien.demander("versions", None).map_err(|e| match e {
            Raison::Attendre(m) | Raison::Non(m) => format!("le service {adresse} : {m}"),
            Raison::Inconnue => format!("{adresse} n'est pas un service Terre"),
        })?;
        let v: serde_json::Value = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
        let derniere = serde_json::from_value(v["derniere"].clone()).map_err(|e| e.to_string())?;
        Ok(Distant { lien: Arc::new(lien), derniere })
    }
}

impl Fabrique for Distant {
    fn derniere(&self) -> Version {
        self.derniere
    }
    fn edition(&self, e: &Editions) -> Result<Arc<dyn Source>, String> {
        let t = TerreDistante { lien: self.lien.clone(), nom: e.nom(), versions: serde_json::to_vec(e).map_err(|e| e.to_string())?, colonnes: Garde::new(COLONNES), cubes: Garde::new(CUBES) };
        match t.lien.demander("editions", Some(&t.versions)) {
            Ok(_) => Ok(Arc::new(t)),
            Err(Raison::Non(m) | Raison::Attendre(m)) => Err(format!("le service Terre : {m}")),
            Err(Raison::Inconnue) => Err("le service Terre ne connaît pas ces versions".into()),
        }
    }
}

struct TerreDistante {
    lien: Arc<Lien>,
    nom: String,
    versions: Vec<u8>,
    colonnes: Garde<(i32, i32), ColonneDite>,
    cubes: Garde<[i32; 3], Cube>,
}

impl TerreDistante {
    /// Demande jusqu'a ce que le service reponde.
    fn lire<T>(&self, chemin: &str, comprendre: impl Fn(&[u8]) -> Option<T>) -> T {
        let mut essai = 0u32;
        loop {
            let probleme = match self.lien.demander(&format!("{}/{chemin}", self.nom), None) {
                Ok(b) => match comprendre(&b) {
                    Some(v) => return v,
                    None => "une réponse illisible".to_string(),
                },
                // Il a redemarre : on lui redit les versions de cette partie.
                Err(Raison::Inconnue) => match self.lien.demander("editions", Some(&self.versions)) {
                    Ok(_) if essai < 3 => { essai += 1; continue }
                    Ok(_) => "une adresse inconnue".into(),
                    Err(Raison::Attendre(m) | Raison::Non(m)) => m,
                    Err(Raison::Inconnue) => "des versions inconnues".into(),
                },
                Err(Raison::Attendre(m) | Raison::Non(m)) => m,
            };
            if essai % 10 == 0 {
                eprintln!("le service Terre ne répond pas ({probleme}) : la partie l'attend");
            }
            essai += 1;
            std::thread::sleep(Duration::from_millis((250 << essai.min(4)).min(4000)));
        }
    }

    fn colonne(&self, cx: i32, cz: i32) -> Arc<ColonneDite> {
        self.colonnes.lire(&(cx, cz)).unwrap_or_else(|| {
            let c = self.lire(&format!("colonne/{cx}/{cz}"), |b| {
                let c: ColonneDite = bincode::deserialize(&shared::cube::desserrer(b, 1 << 16)?).ok()?;
                (c.toit.len() == 256 && c.sol.len() == 256 && c.eau.len() == 256).then_some(c)
            });
            self.colonnes.garder((cx, cz), c)
        })
    }
}

impl Source for TerreDistante {
    fn edition(&self) -> String {
        self.nom.clone()
    }

    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        if let Some(c) = sans_recette(cx, cy, cz) {
            return c;
        }
        // Au-dessus de tout ce qui pousse : le ciel, inutile de demander.
        if self.colonne(cx, cz).toit.iter().all(|t| cy as i64 * 16 > *t as i64) {
            return Cube::AIR;
        }
        if let Some(c) = self.cubes.lire(&[cx, cy, cz]) {
            return (*c).clone();
        }
        let c = self.lire(&format!("cube/{cx}/{cy}/{cz}"), shared::cube::deballer);
        (*self.cubes.garder([cx, cy, cz], c)).clone()
    }

    fn toit(&self, cx: i32, cz: i32) -> [i32; 256] {
        let couche = globe::couche_de_z(cz as f64 * 16.0);
        if couche > 0 {
            return [globe::PLAFONDS[couche] + globe::MARGE; 256];
        }
        let c = self.colonne(cx, cz);
        std::array::from_fn(|k| c.toit[k])
    }

    fn sol(&self, x: i32, z: i32) -> (i32, bool) {
        let (c, k) = (self.colonne(x >> 4, z >> 4), ((z & 15) * 16 + (x & 15)) as usize);
        (c.sol[k], c.eau[k])
    }

    fn milieux(&self, cx: i32, cz: i32) -> [u8; 16] {
        self.colonne(cx, cz).milieux
    }

    /// Une tuile qui ne vient pas se redemandera : le lointain peut attendre.
    fn horizon(&self, t: Tuile) -> Option<Vec<u8>> {
        self.lien.demander(&format!("{}/horizon/{}/{}/{}/{}", self.nom, t.niveau, t.face, t.x, t.z), None).ok()
    }

    fn bourg(&self, i: usize) -> Option<shared::planete::bourgs::Resume> {
        self.lire(&format!("bourg/{i}"), |b| bincode::deserialize(&shared::cube::desserrer(b, 1 << 20)?).ok())
    }

    fn naissance(&self, n: u64) -> (f64, f64) {
        self.lire(&format!("naissance/{n}"), |b| {
            let (a, b) = std::str::from_utf8(b).ok()?.split_once(' ')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
    }
}
