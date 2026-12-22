//! Le service Terre (lots S4 a S7 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : il lit la recette, la Terre en
//! donnees, et en fait les cubes et les tuiles d'horizon que le jeu demande. Pour l'instant, un module du serveur.
//!
//! La recette pese 175 Go : elle n'est pas dans le jeu. `EPICUBE_RECETTE` dit ou elle est (le dossier qui contient
//! `relief`, `eau`...), et `EPICUBE_HORIZON` ou sont les niveaux calcules d'avance ; a defaut, le SSD de Louis. Sans
//! elle, on ne va pas sur la Terre.
use super::*;
use planete_recette::terrain::{Colonne, Matiere, Terrain};
use shared::blocks::{self, B};
use shared::cube::Cube;
use shared::planete::globe;
use shared::planete::horizon::{self, Avance, Donnees, Tuile};
use shared::planete::source::{self, Source};
use std::sync::{Arc, Mutex, OnceLock};

const RECETTE: &str = "/Volumes/Gdisk 500to/planete/recette/v1";
const HORIZON: &str = "/Volumes/Gdisk 500to/planete/horizon/v1";
/// Les carres de 16 x 16 colonnes gardes en memoire (12 Ko chacun).
const CARRES: usize = 3000;
/// Les tuiles d'horizon fines gardees (quelques Ko chacune).
const TUILES: usize = 6000;

type Carre = [Colonne; 256];

struct Service {
    terrain: Terrain,
    avance: Option<Avance>,
    carres: Mutex<HashMap<(i32, i32), Arc<Carre>>>,
    tuiles: Mutex<HashMap<Tuile, Arc<Vec<u8>>>>,
}

fn bloc_de(m: Matiere) -> B {
    match m {
        Matiere::Mer | Matiere::Lac => blocks::WATER,
        Matiere::Roche => blocks::STONE,
        Matiere::Terre => blocks::DIRT,
        Matiere::Sable => blocks::SAND,
        Matiere::Gravier => blocks::GRAVEL,
        Matiere::Neige => blocks::SNOW_BLOCK,
        Matiere::Glace => shared::kori::ASSHUKU,
    }
}

impl Service {
    fn colonne(&self, l: &mut planete_recette::terrain::Loupe, x: f64, z: f64) -> Colonne {
        let d = globe::direction(x, z);
        let (lat, lon) = globe::latlon(d);
        l.colonne(lat, lon, (d * globe::RAYON).to_array()).unwrap_or_else(|e| {
            // Le disque de la recette debranche en pleine partie : dit une fois, et l'on ne voit que de la mer.
            static DIT: std::sync::Once = std::sync::Once::new();
            DIT.call_once(|| eprintln!("la Terre : {e}"));
            Colonne::mer()
        })
    }

    fn carre(&self, cx: i32, cz: i32) -> Arc<Carre> {
        if let Some(c) = self.carres.lock().unwrap_or_else(|e| e.into_inner()).get(&(cx, cz)) {
            return c.clone();
        }
        let mut l = self.terrain.loupe();
        let c: Arc<Carre> = Arc::new(std::array::from_fn(|k| {
            // Au-dela d'une arete, la colonne de la face voisine, telle qu'elle est la-bas.
            match globe::bloc(cx * 16 + (k % 16) as i32, cz * 16 + (k / 16) as i32) {
                Some((x, z)) => self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5),
                None => Colonne::mer(),
            }
        }));
        let mut m = self.carres.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= CARRES {
            // Une moitie au hasard s'en va : l'ordre d'une table de hachage.
            let mut k = false;
            m.retain(|_, _| {
                k = !k;
                k
            });
        }
        m.insert((cx, cz), c.clone());
        c
    }

    fn tuile(&self, t: Tuile) -> Vec<u8> {
        let mut l = self.terrain.loupe();
        let mut d = Donnees { h: vec![0; horizon::L * horizon::L], m: vec![[0; 2]; horizon::L * horizon::L] };
        let n = horizon::N as i32;
        for j in -1..=n + 1 {
            for i in -1..=n + 1 {
                let (x, z) = t.point(i, j);
                // La colonne de blocs ou tombe le point, comme les cubes la font.
                let (x, z) = globe::bloc(x.floor() as i32, z.floor() as i32).unwrap_or((x as i32, z as i32));
                let c = self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5);
                d.h[horizon::pi(i, j)] = c.haut as i16;
                d.m[horizon::pi(i, j)] = [c.dessus() as u8 * 17, 255];
            }
        }
        d.emballer()
    }
}

impl Source for Service {
    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        let (y0, y1) = (cy as i64 * 16, cy as i64 * 16 + 16);
        // Plus haut que l'Everest, plus bas que la fosse des Mariannes : inutile de lire les donnees.
        if y0 > 9000 {
            return Cube::AIR;
        }
        let roche = Cube::Uniforme { b: blocks::STONE, m: 0 };
        if y1 < -11_500 {
            return roche;
        }
        let c = self.carre(cx, cz);
        if c.iter().all(|c| c.haut as i64 <= y0) {
            return Cube::AIR;
        }
        if c.iter().all(|c| c.fond() as i64 >= y1) {
            return roche;
        }
        Cube::de(|x, y, z| {
            let (c, y) = (&c[z * 16 + x], y0 as i32 + y as i32);
            if y >= c.haut {
                return (blocks::AIR, 0);
            }
            (c.couches().iter().find(|k| y >= k.1).map_or(blocks::STONE, |k| bloc_de(k.0)), 0)
        })
    }

    fn toit(&self, cx: i32, cz: i32) -> [i32; 256] {
        let c = self.carre(cx, cz);
        std::array::from_fn(|k| c[k].haut - 1)
    }

    fn sol(&self, x: i32, z: i32) -> (i32, bool) {
        let c = &self.carre(x >> 4, z >> 4)[((z & 15) * 16 + (x & 15)) as usize];
        (c.haut, matches!(c.dessus(), Matiere::Mer | Matiere::Lac))
    }

    fn horizon(&self, t: Tuile) -> Option<Vec<u8>> {
        if !t.existe() {
            return None;
        }
        if t.niveau <= horizon::AVANCE {
            if let Some(b) = self.avance.as_ref().and_then(|a| a.lire(t)) {
                return Some(b);
            }
        }
        if let Some(b) = self.tuiles.lock().unwrap_or_else(|e| e.into_inner()).get(&t) {
            return Some(b.to_vec());
        }
        let b = self.tuile(t);
        let mut m = self.tuiles.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= TUILES {
            let mut k = false;
            m.retain(|_, _| {
                k = !k;
                k
            });
        }
        m.insert(t, Arc::new(b.clone()));
        Some(b)
    }

    fn naissance(&self, n: u64) -> (f64, f64) {
        let r = &self.terrain.recette;
        for k in 0..100_000 {
            let h = |s: i32| shared::util::hash(n as i32, (n >> 32) as i32, k, 0x5a1e + s as u32) as f64 / u32::MAX as f64;
            // Partout avec la meme chance, entre 55 degres sud et 60 degres nord.
            let (bas, haut) = (libm::sin(-55f64.to_radians()), libm::sin(60f64.to_radians()));
            let (lat, lon) = (libm::asin(bas + (haut - bas) * h(0)).to_degrees(), h(1) * 360.0 - 180.0);
            // Un climat tempere (Koppen C, ou D sans ete froid), hors des deserts, des poles et des hautes montagnes.
            if !matches!(r.climat(lat, lon), Ok(8..=18 | 21 | 22 | 25 | 26)) || !matches!(r.eau(lat, lon), Ok(0)) {
                continue;
            }
            let ici = r.relief(lat, lon).unwrap_or(-1.0);
            let pente = [(0.003, 0.0), (-0.003, 0.0), (0.0, 0.003), (0.0, -0.003)].iter().map(|d| (r.relief(lat + d.0, lon + d.1).unwrap_or(1e9) - ici).abs()).fold(0.0, f64::max);
            if (5.0..900.0).contains(&ici) && pente < 40.0 {
                return (lat, lon);
            }
        }
        (46.2044, 6.1432)
    }
}

/// Ouvre la recette et branche le service, une fois. Vrai si la Terre est la.
pub fn prete() -> bool {
    static OUVERTE: OnceLock<bool> = OnceLock::new();
    *OUVERTE.get_or_init(|| {
        let lire = |nom: &str, defaut: &str| PathBuf::from(std::env::var_os(nom).filter(|v| !v.is_empty()).unwrap_or_else(|| defaut.into()));
        let racine = lire("EPICUBE_RECETTE", RECETTE);
        let terrain = match Terrain::ouvrir(&racine) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("la Terre n'est pas la : {} : {e}", racine.display());
                return false;
            }
        };
        let avance = Avance::ouvrir(&lire("EPICUBE_HORIZON", HORIZON)).map_err(|e| eprintln!("l'horizon de la Terre sera fait a la demande : {e}")).ok();
        source::brancher(Arc::new(Service { terrain, avance, carres: Default::default(), tuiles: Default::default() }));
        true
    })
}

/// Les tuiles d'horizon demandees par les joueurs, et celles que la reserve de fils a finies.
pub(crate) struct Demandes {
    retour: std::sync::mpsc::Sender<(u32, Tuile, Vec<u8>)>,
    finies: std::sync::mpsc::Receiver<(u32, Tuile, Vec<u8>)>,
}

impl Default for Demandes {
    fn default() -> Demandes {
        let (retour, finies) = std::sync::mpsc::channel();
        Demandes { retour, finies }
    }
}

impl Server {
    /// Un joueur demande des tuiles d'horizon : la reserve les fait, elles partent quand elles sont pretes.
    pub(crate) fn demander_horizon(&mut self, id: u32, list: Vec<Tuile>) {
        if !self.clients.get(&id).is_some_and(|c| shared::terre::globe(c.dim)) {
            return;
        }
        for t in list.into_iter().take(64).filter(|t| t.existe()) {
            let retour = self.horizon.retour.clone();
            shared::fils::confier(shared::fils::Urgence::Lointain, move || {
                if let Some(b) = source::source().and_then(|s| s.horizon(t)) {
                    let _ = retour.send((id, t, b));
                }
            });
        }
    }

    /// Les tuiles finies partent vers qui les a demandees.
    pub(crate) fn envoyer_horizon(&mut self) {
        let mut lots: HashMap<u32, Vec<(Tuile, Vec<u8>)>> = HashMap::new();
        for (id, t, b) in self.horizon.finies.try_iter() {
            lots.entry(id).or_default().push((t, b));
        }
        for (id, list) in lots {
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Horizon { list });
            }
        }
    }

    /// Pose un joueur sur la Terre, sur le sol ou sur l'eau, a cette latitude et cette longitude.
    pub(crate) fn sur_terre(&mut self, id: u32, lat: f64, lon: f64) -> Result<[f64; 3], String> {
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        let s = source::source().ok_or("La Terre n'est pas là")?;
        let (x, z) = globe::colonne_de(lat, lon);
        let y = s.sol(x.floor() as i32, z.floor() as i32).0;
        let pos = [x, y as f64 + 0.05, z];
        self.enter(shared::terre::GLOBE);
        if self.dim != shared::terre::GLOBE {
            return Err("La Terre ne s'ouvre pas".into());
        }
        // Meme deja sur la Terre, on recommence son entree : tout est ailleurs.
        self.move_to_dim(id, shared::terre::GLOBE, pos);
        Ok(pos)
    }

    /// L'arrivee sans destination : une terre temperee, toujours la meme pour une partie.
    pub(crate) fn naitre_sur_terre(&mut self, id: u32) -> Result<[f64; 3], String> {
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        let (lat, lon) = source::source().ok_or("La Terre n'est pas là")?.naissance(self.world.full as u64);
        self.sur_terre(id, lat, lon)
    }
}

/// `45.9763 7.6586`, tel que Google Maps le donne (la virgule entre les deux ne gene pas) : latitude et longitude.
pub(crate) fn lire_gps(a: &str, b: &str) -> Option<(f64, f64)> {
    let lire = |s: &str| s.trim_matches(|c| c == ',' || c == '(' || c == ')' || c == '°').parse::<f64>().ok();
    let (lat, lon) = (lire(a)?, lire(b)?);
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some((lat, lon))
}

#[cfg(test)]
#[path = "planete_essais.rs"]
mod essais;
