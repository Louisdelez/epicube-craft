//! Le service Terre (lots S4 a S7 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : il lit la recette, la Terre en
//! donnees, et en fait les cubes et les tuiles d'horizon que le jeu demande. Pour l'instant, un module du serveur.
//!
//! La recette pese 175 Go : elle n'est pas dans le jeu. `EPICUBE_RECETTE` dit ou elle est (le dossier qui contient
//! `relief`, `eau`...), et `EPICUBE_HORIZON` ou sont les niveaux calcules d'avance ; a defaut, le SSD de Louis. Sans
//! elle, on ne va pas sur la Terre.
use super::*;
use planete_recette::milieu::{self, Couvert, Matiere};
use planete_recette::terrain::{Colonne, Terrain, ROCHES};
use shared::blocks;
use shared::cube::Cube;
use shared::planete::{globe, profondeur};
use shared::planete::horizon::{self, Avance, Donnees, Tuile};
use shared::planete::source::{self, Source};
use std::sync::{Arc, Mutex, OnceLock};

use profondeur::Croute;

#[path = "planete_vie.rs"]
mod vie;

const RECETTE: &str = "/Volumes/Gdisk 500to/planete/recette/v1";
const HORIZON: &str = "/Volumes/Gdisk 500to/planete/horizon/v1";
/// Les carres de 16 x 16 colonnes gardes en memoire, avec ce qui y pousse (une vingtaine de Ko chacun).
const CARRES: usize = 4000;
/// Les tuiles d'horizon fines gardees (quelques Ko chacune).
const TUILES: usize = 6000;

/// Seize colonnes sur seize, et le bas de leur eau (`i32::MAX` : il n'y en a pas).
struct Carre {
    c: [Colonne; 256],
    eau: i32,
}

struct Service {
    terrain: Terrain,
    avance: Option<Avance>,
    carres: Garde<(i32, i32), Carre>,
    pousses: Garde<(i32, i32), Vec<vie::Case>>,
    verts: Garde<(i32, i32), vie::Vert>,
    tuiles: Garde<Tuile, Vec<u8>>,
    croutes: Garde<(i32, i32), [Croute; 256]>,
}

/// Ce qu'on a deja calcule, partage entre les fils ; trop plein, il en oublie la moitie.
struct Garde<K, V> {
    max: usize,
    table: Mutex<HashMap<K, Arc<V>>>,
}

impl<K: std::hash::Hash + Eq, V> Garde<K, V> {
    fn new(max: usize) -> Garde<K, V> {
        Garde { max, table: Default::default() }
    }
    fn lire(&self, k: &K) -> Option<Arc<V>> {
        self.table.lock().unwrap_or_else(|e| e.into_inner()).get(k).cloned()
    }
    fn garder(&self, k: K, v: V) -> Arc<V> {
        let v = Arc::new(v);
        let mut m = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= self.max {
            // Une moitie au hasard s'en va : l'ordre d'une table de hachage.
            let mut un = false;
            m.retain(|_, _| {
                un = !un;
                un
            });
        }
        m.insert(k, v.clone());
        v
    }
}

impl Service {
    fn new(terrain: Terrain, avance: Option<Avance>) -> Service {
        Service { terrain, avance, carres: Garde::new(CARRES), pousses: Garde::new(CARRES), verts: Garde::new(CARRES), tuiles: Garde::new(TUILES), croutes: Garde::new(CARRES / 4) }
    }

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
        if let Some(c) = self.carres.lire(&(cx, cz)) {
            return c;
        }
        let mut l = self.terrain.loupe();
        let c: [Colonne; 256] = std::array::from_fn(|k| {
            // Au-dela d'une arete, la colonne de la face voisine, telle qu'elle est la-bas.
            match globe::bloc([cx * 16 + (k % 16) as i32, 0, cz * 16 + (k / 16) as i32]) {
                Some([x, _, z]) => self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5),
                None => Colonne::mer(),
            }
        });
        let eau = c.iter().flat_map(|c| c.couches()).filter(|c| c.0.eau()).map(|c| c.1).min().unwrap_or(i32::MAX);
        self.carres.garder((cx, cz), Carre { c, eau })
    }

    /// Les limites de la croute sous chaque colonne d'un carre (CRUST1.0, une valeur par degre, adoucie entre), avec un pli
    /// leger pour qu'elles ne soient pas planes.
    fn croute(&self, cx: i32, cz: i32) -> Arc<[Croute; 256]> {
        if let Some(c) = self.croutes.lire(&(cx, cz)) {
            return c;
        }
        let r = &self.terrain.recette;
        // Aux quatre coins du carre : les carres voisins ont les memes, et rien ne casse entre eux.
        let coins: [Croute; 4] = std::array::from_fn(|k| {
            let d = globe::direction((cx * 16 + k as i32 % 2 * 16) as f64, (cz * 16 + k as i32 / 2 * 16) as f64);
            let (lat, lon) = globe::latlon(d);
            let (i, j) = (lon - 0.5, lat - 0.5);
            let (u, v) = (i - i.floor(), j - j.floor());
            let lire = |a: f64, b: f64| {
                let lon = i.floor() + a + 0.5;
                r.croute((j.floor() + b + 0.5).clamp(-89.5, 89.5), (lon + 180.0).rem_euclid(360.0) - 180.0).map_or([-3_000.0, -15_000.0, -25_000.0, -35_000.0], |l| profondeur::croute(&l))
            };
            let l = [lire(0.0, 0.0), lire(1.0, 0.0), lire(0.0, 1.0), lire(1.0, 1.0)];
            let p = d * globe::RAYON;
            std::array::from_fn(|n| {
                let h = (l[0][n] * (1.0 - u) + l[1][n] * u) * (1.0 - v) + (l[2][n] * (1.0 - u) + l[3][n] * u) * v;
                h + 90.0 * planete_recette::terrain::bruit(p.to_array().map(|w| w / 1900.0), 0x91 + n as u64)
            })
        });
        self.croutes.garder((cx, cz), std::array::from_fn(|k| {
            let (u, v) = (((k % 16) as f64 + 0.5) / 16.0, ((k / 16) as f64 + 0.5) / 16.0);
            std::array::from_fn(|n| (coins[0][n] * (1.0 - u) + coins[1][n] * u) * (1.0 - v) + (coins[2][n] * (1.0 - u) + coins[3][n] * u) * v)
        }))
    }

    fn tuile(&self, t: Tuile) -> Vec<u8> {
        let mut l = self.terrain.loupe();
        let mut d = Donnees { h: vec![0; horizon::L * horizon::L], m: vec![[0; 3]; horizon::L * horizon::L] };
        let n = horizon::N as i32;
        for j in -1..=n + 1 {
            for i in -1..=n + 1 {
                let (x, z) = t.point(i, j);
                // La colonne de blocs ou tombe le point, comme les cubes la font.
                let [x, _, z] = globe::bloc([x.floor() as i32, 0, z.floor() as i32]).unwrap_or([x as i32, 0, z as i32]);
                let c = self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5);
                let (part, haut) = c.arbres();
                let (sol, bois) = (c.aspect(), milieu::foret(c.milieu));
                let (h, m) = if part == 0 {
                    (0, [sol, sol, 255])
                } else if t.pas() < 10.0 {
                    // De pres, des houppiers un par un ; de loin, leur part du sol.
                    let r = shared::util::hash(x.div_euclid(6), 0x9a1, z.div_euclid(6), 0x7e44);
                    if r % 100 < part as u32 { (haut as i32 * (75 + (r >> 8) as i32 % 50) / 100, [bois, bois, 255]) } else { (0, [sol, sol, 255]) }
                } else {
                    (haut as i32 * part as i32 / 100, [bois, sol, (part as u32 * 255 / 100) as u8])
                };
                d.h[horizon::pi(i, j)] = (c.haut + h) as i16;
                d.m[horizon::pi(i, j)] = m;
            }
        }
        d.emballer()
    }
}

impl Source for Service {
    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        let (y0, y1) = (cy as i64 * 16, cy as i64 * 16 + 16);
        // Plus bas que toute croute, plus haut que l'Everest : inutile de lire les donnees.
        if y1 <= profondeur::SOUS_TOUT as i64 {
            return profondeur::cube([cx, cy, cz]);
        }
        if y0 > 9000 || globe::couche_de_z(cz as f64 * 16.0) > 0 {
            return Cube::AIR;
        }
        self.cube_vivant(cx, cy, cz)
    }

    fn toit(&self, cx: i32, cz: i32) -> [i32; 256] {
        // Les couches de colonnes des profondeurs : jamais de ciel.
        let couche = globe::couche_de_z(cz as f64 * 16.0);
        if couche > 0 {
            return [globe::PLAFONDS[couche] + globe::MARGE; 256];
        }
        if !globe::sur_face(cx * 16, cz * 16) {
            return std::array::from_fn(|k| {
                let Some([x, _, z]) = globe::bloc([cx * 16 + (k % 16) as i32, 0, cz * 16 + (k / 16) as i32]) else { return i32::MIN };
                self.vert(x >> 4, z >> 4).toit[((z & 15) * 16 + (x & 15)) as usize]
            });
        }
        self.vert(cx, cz).toit
    }

    fn sol(&self, x: i32, z: i32) -> (i32, bool) {
        let c = &self.carre(x >> 4, z >> 4).c[((z & 15) * 16 + (x & 15)) as usize];
        (c.haut, matches!(c.dessus(), Matiere::Mer | Matiere::Lac))
    }

    fn milieux(&self, cx: i32, cz: i32) -> [u8; 16] {
        let c = self.carre(cx, cz);
        std::array::from_fn(|k| c.c[(k / 4 * 4 + 2) * 16 + k % 4 * 4 + 2].milieu)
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
        if let Some(b) = self.tuiles.lire(&t) {
            return Some(b.to_vec());
        }
        Some(self.tuiles.garder(t, self.tuile(t)).to_vec())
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
        source::brancher(Arc::new(Service::new(terrain, avance)));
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

    /// La chaleur des profondeurs, pour ceux qui la sentent : les points qu'elle prend en une demi-seconde.
    pub(crate) fn chaleur(&self) -> HashMap<u32, f64> {
        let Some(s) = source::source().filter(|_| shared::terre::globe(self.dim)) else { return HashMap::new() };
        let dim = self.dim;
        let ici = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode));
        ici.filter_map(|(id, c)| {
            let p = Vec3::from(c.pos);
            let y = profondeur::altitude(p);
            // Le fond des mers est a moins de onze kilometres : au-dessus de cinq, inutile de chercher le sol.
            let sol = if y > 4_000.0 { return None } else if globe::couche_de_z(p.z) == 0 { s.sol(p.x.floor() as i32, p.z.floor() as i32).0 as f64 } else { 0.0 };
            let d = profondeur::brulure(sol - y) / 2.0;
            (d > 0.0).then_some((*id, d))
        })
        .collect()
    }

    /// Cette lave est le fer en fusion du noyau.
    pub(crate) fn fer_liquide(&self, p: [i32; 3]) -> bool {
        shared::terre::globe(self.dim) && profondeur::fer_liquide(p[1] as f64)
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

    /// Pose un joueur sur la Terre a cette latitude et cette longitude : sur le sol ou sur l'eau, ou a cette altitude,
    /// du centre a l'espace.
    pub(crate) fn sur_terre(&mut self, id: u32, lat: f64, lon: f64, altitude: Option<f64>) -> Result<[f64; 3], String> {
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        let s = source::source().ok_or("La Terre n'est pas là")?;
        if let Some(y) = altitude {
            if !(-globe::RAYON..=20_000_000.0).contains(&y) {
                return Err("Cette altitude est hors du monde".into());
            }
            let d = globe::direction_latlon(lat, lon);
            let pos = globe::a_plat(d * globe::rayon(y, globe::mer(d, 0.0)).max(0.5));
            let y = if globe::au_coeur(pos.z) { pos.y } else { y };
            return self.poser_sur_terre(id, [pos.x, y, pos.z]);
        }
        let (x, z) = globe::colonne_de(lat, lon);
        let (x, z) = place_libre(s.as_ref(), x.floor() as i32, z.floor() as i32);
        let y = s.sol(x, z).0;
        self.poser_sur_terre(id, [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5])
    }

    fn poser_sur_terre(&mut self, id: u32, pos: [f64; 3]) -> Result<[f64; 3], String> {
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
        self.sur_terre(id, lat, lon, None)
    }
}

/// La colonne la plus proche ou se tenir debout : ni dans un tronc, ni dans un cactus ; a defaut, celle-ci.
fn place_libre(s: &dyn Source, x: i32, z: i32) -> (i32, i32) {
    let mut autour: Vec<(i32, i32)> = (-6..=6).flat_map(|i| (-6..=6).map(move |j| (i, j))).collect();
    autour.sort_by_key(|(i, j)| i * i + j * j);
    let mut cubes: HashMap<[i32; 3], Cube> = HashMap::new();
    let mut libre = |x: i32, y: i32, z: i32| {
        let c = cubes.entry([x >> 4, y >> 4, z >> 4]).or_insert_with(|| s.cube(x >> 4, y >> 4, z >> 4));
        let (b, m) = c.get((x & 15) as usize, (y & 15) as usize, (z & 15) as usize);
        !blocks::solid(b, m) && b != blocks::CACTUS
    };
    let place = autour.into_iter().map(|(i, j)| (x + i, z + j)).find(|(x, z)| {
        let y = s.sol(*x, *z).0;
        libre(*x, y, *z) && libre(*x, y + 1, *z)
    });
    place.unwrap_or((x, z))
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
