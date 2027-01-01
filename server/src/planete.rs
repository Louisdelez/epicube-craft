//! Le service Terre (lots S4 a S7 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : il lit la recette, la Terre en
//! donnees, et en fait les cubes et les tuiles d'horizon que le jeu demande. Pour l'instant, un module du serveur.
//!
//! La recette pese 175 Go : elle n'est pas dans le jeu. `EPICUBE_RECETTE` dit ou elle est (le dossier qui contient
//! `relief`, `eau`...), et `EPICUBE_HORIZON` ou sont les niveaux calcules d'avance ; a defaut, le SSD de Louis. Sans
//! elle, on ne va pas sur la Terre.
use super::*;
use planete_recette::milieu::{self, Couvert, Matiere};
use planete_recette::terrain::{Colonne, Loupe, Terrain, ROCHES};
use shared::blocks;
use shared::cube::Cube;
use shared::planete::{globe, profondeur};
use shared::planete::horizon::{self, Avance, Donnees, Tuile};
use shared::planete::source::{self, Source};
use std::sync::{Arc, Mutex, OnceLock};

use profondeur::Croute;

#[path = "planete_vie.rs"]
mod vie;
#[path = "planete_bourgs.rs"]
mod villes;
#[path = "planete_editions.rs"]
pub(crate) mod editions;
#[path = "planete_service.rs"]
pub mod service;
#[path = "planete_distant.rs"]
mod distant;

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
    /// Ce qui est bati la ou tout pres.
    bourgs: Vec<Arc<shared::planete::bourgs::Bourg>>,
    /// Les chemins de fer qui y passent.
    rails: Option<shared::planete::rails_pose::Pose>,
}

/// Une version de la Terre : son terrain, et les colonnes qui gardent celui de l'etage d'en dessous (voir `editions`).
pub(crate) struct Etage {
    terrain: Arc<Terrain>,
    /// Les regles qui en font ce qui vit et ce qui se mine (`editions::REGLES`).
    regles: u16,
    gardees: Option<editions::Gardees>,
    /// Les essais n'ont qu'une recette : de quoi en faire une autre version.
    #[cfg(test)]
    pub hausse: Option<fn(f64, f64) -> i32>,
}

impl Etage {
    fn new(terrain: Arc<Terrain>, regles: u16, gardees: &[(i32, i32)]) -> Etage {
        Etage {
            terrain,
            regles,
            gardees: (!gardees.is_empty()).then(|| editions::Gardees::new(gardees)),
            #[cfg(test)]
            hausse: None,
        }
    }
}

pub(crate) struct Service {
    /// Les versions de la partie, la plus vieille d'abord ; une seule, le plus souvent.
    etages: Vec<Etage>,
    /// Le nom de ces versions (`Editions::nom`).
    nom: String,
    derniere: Option<editions::Version>,
    avance: Option<Avance>,
    carres: Garde<(i32, i32), Carre>,
    /// Les memes, avant qu'on y batisse : gardes la ou quelque chose est bati.
    nus: Garde<(i32, i32), Carre>,
    bourgs: villes::Bourgs,
    pousses: Garde<(i32, i32), Vec<vie::Case>>,
    verts: Garde<(i32, i32), vie::Vert>,
    depots: Garde<(i32, i32), vie::Depots>,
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
    fn new(etages: Vec<Etage>, avance: Option<Avance>, nom: String) -> Service {
        Service { etages, avance, nom, derniere: None, carres: Garde::new(CARRES), nus: Garde::new(CARRES / 4), bourgs: Default::default(), pousses: Garde::new(CARRES), verts: Garde::new(CARRES), depots: Garde::new(CARRES), tuiles: Garde::new(TUILES), croutes: Garde::new(CARRES / 4) }
    }

    /// Cette tuile montre-t-elle un peu de ce qu'une partie a garde d'une ancienne version ?
    fn garde_ici(&self, t: Tuile) -> bool {
        let ((x0, z0), (x1, z1)) = (t.point(-1, -1), t.point(horizon::N as i32 + 1, horizon::N as i32 + 1));
        t.niveau > horizon::AVANCE && self.etages.iter().filter_map(|e| e.gardees.as_ref()).any(|g| g.touche(x0, z0, x1, z1))
    }

    fn loupes(&self) -> Vec<Loupe<'_>> {
        self.etages.iter().map(|e| if e.regles >= editions::TENUES { e.terrain.loupe() } else { e.terrain.loupe_d_avant() }).collect()
    }

    /// La version la plus recente, et sa recette.
    fn recette(&self) -> &planete_recette::Recette {
        &self.etages[self.etages.len() - 1].terrain.recette
    }

    fn colonne(&self, l: &mut [Loupe], x: f64, z: f64) -> Colonne {
        self.colonne_a(self.etages.len() - 1, l, x, z)
    }

    /// La part du terrain d'avant l'etage `k` en (x, z).
    fn ancien(&self, k: usize, x: f64, z: f64) -> f64 {
        if k == 0 { 0.0 } else { self.etages[k].gardees.as_ref().map_or(0.0, |g| g.part(x, z)) }
    }

    /// Les regles qui valent en (x, z) : celles de la version qui y pese le plus.
    fn regles(&self, x: f64, z: f64) -> u16 {
        let k = (1..self.etages.len()).rev().find(|k| self.ancien(*k, x, z) < 0.5).unwrap_or(0);
        self.etages[k].regles
    }

    /// Le terrain tel qu'il etait a l'etage `k` : deja melange a celui d'en dessous, autour de ce qu'il gardait.
    fn colonne_a(&self, k: usize, l: &mut [Loupe], x: f64, z: f64) -> Colonne {
        let part = self.ancien(k, x, z);
        if part >= 1.0 {
            return self.colonne_a(k - 1, l, x, z);
        }
        let neuve = self.colonne_de(k, l, x, z);
        if part <= 0.0 { neuve } else { Colonne::fondue(&self.colonne_a(k - 1, l, x, z), &neuve, part) }
    }

    fn colonne_de(&self, k: usize, l: &mut [Loupe], x: f64, z: f64) -> Colonne {
        let c = Self::lire(&mut l[k], x, z);
        #[cfg(test)]
        if let Some(f) = self.etages[k].hausse {
            return c.decalee(f(x, z));
        }
        c
    }

    fn lire(l: &mut Loupe, x: f64, z: f64) -> Colonne {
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
        let mut l = self.loupes();
        let c: [Colonne; 256] = std::array::from_fn(|k| {
            // Au-dela d'une arete, la colonne de la face voisine, telle qu'elle est la-bas.
            match globe::bloc([cx * 16 + (k % 16) as i32, 0, cz * 16 + (k / 16) as i32]) {
                Some([x, _, z]) => self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5),
                None => Colonne::mer(),
            }
        });
        let eau = |c: &[Colonne; 256]| c.iter().flat_map(|c| c.couches()).filter(|c| c.0.eau()).map(|c| c.1).min().unwrap_or(i32::MAX);
        let vraie = globe::sur_face(cx * 16, cz * 16);
        let bourgs = if vraie { self.bourgs_du_carre(cx, cz) } else { vec![] };
        let rails = if vraie { self.rails_du_carre(cx, cz) } else { None };
        if bourgs.is_empty() && rails.is_none() {
            return self.carres.garder((cx, cz), Carre { eau: eau(&c), c, bourgs, rails });
        }
        let mut d = c;
        if !bourgs.is_empty() {
            self.nus.garder((cx, cz), Carre { eau: eau(&c), c, bourgs: vec![], rails: None });
            villes::dresser(&mut d, (cx, cz), &bourgs, &|x, z| self.colonne(&mut self.loupes(), x as f64 + 0.5, z as f64 + 0.5));
        }
        // La voie passe apres les villages : ils se sont ecartes d'elle.
        if let Some(r) = &rails {
            villes::terrasser(&mut d, r);
        }
        self.carres.garder((cx, cz), Carre { eau: eau(&d), c: d, bourgs, rails })
    }

    /// Les limites de la croute sous chaque colonne d'un carre (CRUST1.0, une valeur par degre, adoucie entre), avec un pli
    /// leger pour qu'elles ne soient pas planes.
    fn croute(&self, cx: i32, cz: i32) -> Arc<[Croute; 256]> {
        if let Some(c) = self.croutes.lire(&(cx, cz)) {
            return c;
        }
        // Une par version : autour de ce qu'une partie a garde, la croute aussi reste la sienne.
        let toutes: Vec<[Croute; 256]> = self.etages.iter().map(|e| Self::croute_de(&e.terrain.recette, cx, cz)).collect();
        self.croutes.garder((cx, cz), std::array::from_fn(|c| {
            let (x, z) = ((cx * 16 + (c % 16) as i32) as f64 + 0.5, (cz * 16 + (c / 16) as i32) as f64 + 0.5);
            (1..toutes.len()).fold(toutes[0][c], |sous, k| {
                let w = self.ancien(k, x, z);
                std::array::from_fn(|n| sous[n] * w + toutes[k][c][n] * (1.0 - w))
            })
        }))
    }

    fn croute_de(r: &planete_recette::Recette, cx: i32, cz: i32) -> [Croute; 256] {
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
        std::array::from_fn(|k| {
            let (u, v) = (((k % 16) as f64 + 0.5) / 16.0, ((k / 16) as f64 + 0.5) / 16.0);
            std::array::from_fn(|n| (coins[0][n] * (1.0 - u) + coins[1][n] * u) * (1.0 - v) + (coins[2][n] * (1.0 - u) + coins[3][n] * u) * v)
        })
    }

    fn tuile(&self, t: Tuile) -> Vec<u8> {
        let mut l = self.loupes();
        let bourgs = self.toits_de_loin(t);
        let rails = self.rails_de_loin(t);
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
                // L'eau dit sa profondeur (au demi-metre) a la place de son second aspect : de loin aussi, on devine le fond.
                // (254 : ce fond est de sable de corail.)
                let fond = 255 - c.couches().get(1).is_some_and(|k| k.0 == Matiere::SableCorail) as u8;
                let m = if m[0] < 2 && c.haut > c.sol() { [m[0], (2 + (c.haut - c.sol()) * 2).min(255) as u8, fond] } else { m };
                let (mut haut, mut m) = (c.haut + h, m);
                for b in &bourgs {
                    match b.de_loin(x, z) {
                        Some((y, a)) if a != 0 => (haut, m) = (y, [a, a, 255]),
                        // Une eau comblee est devenue la terre du village (voir `villes::dresser`) ; une autre reste ce qu'elle est.
                        Some((de, _)) if c.haut > c.sol() => {
                            let [x, _, z] = b.resume.site;
                            let s = self.colonne(&mut l, x as f64 + 0.5, z as f64 + 0.5);
                            if de != 0 && s.haut == s.sol() {
                                (haut, m) = (c.sol() + de, [s.aspect(), s.aspect(), 255]);
                            }
                        }
                        Some((de, _)) => (haut, m) = (c.haut + de, [sol, sol, 255]),
                        None => {}
                    }
                }
                // Le talus d'un chemin de fer, son ballast, ses ponts.
                if let Some((s, voie)) = rails.as_ref().map(|r| r.voir(x, z)) {
                    use shared::planete::rails_pose::Sol;
                    match s {
                        Some(Sol::Entre(a, b)) if c.haut == c.sol() && !(a..=b).contains(&c.haut) => (haut, m) = (c.haut.clamp(a, b), [sol, sol, 255]),
                        _ => {}
                    }
                    if let Some(y) = voie {
                        let a = shared::planete::bourgs::TOITS[3];
                        (haut, m) = (y, [a, a, 255]);
                    }
                }
                d.h[horizon::pi(i, j)] = haut as i16;
                d.m[horizon::pi(i, j)] = m;
            }
        }
        d.emballer()
    }
}

/// Le cube, si l'on peut le dire sans lire les donnees : plus bas que toute croute, plus haut que l'Everest.
fn sans_recette(cx: i32, cy: i32, cz: i32) -> Option<Cube> {
    let (y0, y1) = (cy as i64 * 16, cy as i64 * 16 + 16);
    if y1 <= profondeur::SOUS_TOUT as i64 {
        return Some(profondeur::cube([cx, cy, cz]));
    }
    (y0 > 9000 || globe::couche_de_z(cz as f64 * 16.0) > 0).then_some(Cube::AIR)
}

impl Source for Service {
    fn edition(&self) -> String {
        self.nom.clone()
    }

    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        sans_recette(cx, cy, cz).unwrap_or_else(|| self.cube_vivant(cx, cy, cz))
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

    fn bourg(&self, i: usize) -> Option<shared::planete::bourgs::Resume> {
        self.bourg(i).map(|b| villes::resume(&b))
    }

    fn naissance(&self, n: u64) -> (f64, f64) {
        let r = self.recette();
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

/// Ouvre la recette (ou le lien avec le service a part) et la branche, une fois. Vrai si la Terre est la.
pub fn prete() -> bool {
    static OUVERTE: OnceLock<bool> = OnceLock::new();
    let lire = |nom: &str, defaut: &str| PathBuf::from(std::env::var_os(nom).filter(|v| !v.is_empty()).unwrap_or_else(|| defaut.into()));
    if let Some(adresse) = std::env::var("EPICUBE_TERRE").ok().filter(|a| !a.is_empty()) {
        // Un service absent au demarrage peut arriver plus tard : on redemande, pas plus d'une fois toutes les trois secondes.
        static DERNIER: Mutex<Option<Instant>> = Mutex::new(None);
        let mut dernier = DERNIER.lock().unwrap_or_else(|e| e.into_inner());
        if editions::fabrique().is_some() {
            return true;
        }
        if dernier.is_some_and(|d| d.elapsed() < Duration::from_secs(3)) {
            return false;
        }
        let cle = std::env::var("EPICUBE_TERRE_CLE").ok().filter(|c| !c.is_empty());
        let r = distant::Distant::ouvrir(&adresse, cle).and_then(|d| editions::installer(Arc::new(d)));
        *dernier = Some(Instant::now());
        return r.map_err(|e| eprintln!("la Terre n'est pas la : {e}")).is_ok();
    }
    *OUVERTE.get_or_init(|| {
        let racine = lire("EPICUBE_RECETTE", RECETTE);
        match editions::Locale::ouvrir(&racine, lire("EPICUBE_HORIZON", HORIZON)).map_err(|e| e.to_string()).and_then(|l| editions::installer(Arc::new(l))) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("la Terre n'est pas la : {} : {e}", racine.display());
                false
            }
        }
    })
}

/// Comme `prete`, pour une partie qui commence sur la Terre : si elle vient d'un service qui ne repond pas encore, on
/// l'attend plutot que de faire naitre les gens ailleurs.
pub(crate) fn attendre() -> bool {
    while !prete() {
        if std::env::var("EPICUBE_TERRE").map_or(true, |a| a.is_empty()) {
            return false;
        }
        std::thread::sleep(Duration::from_secs(4));
    }
    true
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
        // Sur la Terre, ou devant le globe de la carte du monde, ouverte d'un autre monde.
        if !self.clients.get(&id).is_some_and(|c| shared::terre::globe(c.dim) || c.carte != Choix::Ferme) {
            return;
        }
        let Some(terre) = self.terre() else { return };
        // La premiere fois, on lui dit ou les prendre lui-meme (`EPICUBE_HORIZON_URL`, l'adresse publique du service ou du
        // cache devant lui) ; ce lot-ci vient encore d'ici.
        if let (Some(c), Some(url)) = (self.clients.get_mut(&id).filter(|c| !c.horizon_dit), std::env::var("EPICUBE_HORIZON_URL").ok().filter(|u| !u.is_empty())) {
            c.horizon_dit = true;
            c.send(ServerMsg::AdresseHorizon { url: format!("{}/{}", url.trim_end_matches('/'), terre.edition()) });
        }
        for t in list.into_iter().take(64).filter(|t| t.existe()) {
            let (retour, source) = (self.horizon.retour.clone(), terre.clone());
            shared::fils::confier(shared::fils::Urgence::Lointain, move || {
                if let Some(b) = source.horizon(t) {
                    let _ = retour.send((id, t, b));
                }
            });
        }
    }

    /// La chaleur des profondeurs, pour ceux qui la sentent : les points qu'elle prend en une demi-seconde.
    pub(crate) fn chaleur(&self) -> HashMap<u32, f64> {
        let Some(s) = self.terre().filter(|_| shared::terre::globe(self.dim)) else { return HashMap::new() };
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

    /// La Terre de cette partie, dans ses versions a elle.
    pub(crate) fn terre(&self) -> Option<Arc<dyn Source>> {
        self.terre.get_or_init(|| editions::source_de(self.save_dir.as_deref()).map_err(|e| eprintln!("la Terre reste fermee : {e}")).ok()).clone()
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
        let s = self.terre().ok_or("La Terre n'est pas là")?;
        // De l'Astral, on reste dans l'Astral.
        let ou = self.clients.get(&id).map(|c| c.dim).filter(|d| shared::terre::fige(*d)).unwrap_or(shared::terre::GLOBE);
        if let Some(y) = altitude {
            if !(-globe::RAYON..=20_000_000.0).contains(&y) {
                return Err("Cette altitude est hors du monde".into());
            }
            let d = globe::direction_latlon(lat, lon);
            let pos = globe::a_plat(d * globe::rayon(y, globe::mer(d, 0.0)).max(0.5));
            let y = if globe::au_coeur(pos.z) { pos.y } else { y };
            return self.poser_en(id, ou, [pos.x, y, pos.z]);
        }
        self.poser_en(id, ou, debout(s.as_ref(), lat, lon))
    }

    fn poser_sur_terre(&mut self, id: u32, pos: [f64; 3]) -> Result<[f64; 3], String> {
        self.poser_en(id, shared::terre::GLOBE, pos)
    }

    fn poser_en(&mut self, id: u32, dim: shared::terre::Terre, pos: [f64; 3]) -> Result<[f64; 3], String> {
        self.enter(dim);
        if self.dim != dim {
            return Err("La Terre ne s'ouvre pas".into());
        }
        // Meme deja sur la Terre, on recommence son entree : tout est ailleurs.
        self.move_to_dim(id, dim, pos);
        Ok(pos)
    }

    /// Ou nait ce joueur (`compte`, voir `compte_de` ; vide : personne en particulier) : le lieu qu'il a choisi sur la carte,
    /// sinon une terre temperee tiree pour lui, toujours la meme.
    pub(crate) fn berceau(&mut self, compte: &str) -> Option<[f64; 3]> {
        if !prete() {
            return None;
        }
        let s = self.terre()?;
        let [lat, lon] = self.vie.berceaux.get(compte).copied().unwrap_or_else(|| {
            let h = compte.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
            let g = self.world.full as u64 ^ if compte.is_empty() { 0 } else { h };
            let (a, b) = self.village_natal(s.as_ref(), g).unwrap_or_else(|| s.naissance(g));
            [a, b]
        });
        // Tant qu'il peut encore choisir sur la carte, rien n'est ecrit.
        if !compte.is_empty() && !self.naissance_choisie() {
            self.vie.berceaux.insert(compte.to_string(), [lat, lon]);
        }
        Some(debout(s.as_ref(), lat, lon))
    }

    /// Ou la partie fait naitre (`terre::NAISSANCE_CHOISIE`) ; vide : n'importe ou en terre temperee.
    fn naissance_voulue(&self) -> String {
        let f = self.save_dir.as_ref().filter(|_| shared::terre::globe(self.naissance)).and_then(|d| std::fs::read_to_string(d.join(shared::terre::NAISSANCE_CHOISIE)).ok());
        f.map(|t| t.trim().to_string()).unwrap_or_default()
    }
    /// La partie laisse-t-elle chacun choisir son lieu de naissance ?
    fn naissance_choisie(&self) -> bool {
        self.naissance_voulue() == shared::terre::NAITRE_CARTE
    }

    /// La rue d'un vrai village tire pour ce joueur, dans le pays que veut la partie.
    fn village_natal(&self, s: &dyn Source, g: u64) -> Option<(f64, f64)> {
        use shared::planete::lieux::{self, Genre};
        let voulu = self.naissance_voulue();
        let pays: Vec<shared::terre::Terre> = shared::terre::NATIONS.iter().filter(|n| voulu == shared::terre::NAITRE_VILLAGE || n.mot == voulu).map(|n| n.terre).collect();
        let h = |k: i32, sel: u32| shared::util::hash(g as i32, (g >> 32) as i32, k, 0x0be5 + sel) as usize;
        let p = *pays.get(h(0, 0).checked_rem(pays.len())?)?;
        let t = lieux::table();
        let choix: Vec<usize> = (0..t.lieux.len()).filter(|i| t.lieux[*i].genre == Genre::Village && t.lieux[*i].gens >= 500 && shared::planete::bourgs::pays_de(&t.lieux[*i]) == p).collect();
        (0..12).find_map(|k| {
            let b = s.bourg(*choix.get(h(k, 1).checked_rem(choix.len())?)?).filter(|b| b.habite)?;
            let r = b.rues.iter().max_by_key(|r| (r[2] - r[0]) + (r[3] - r[1]))?;
            Some(globe::latlon_de((r[0] + r[2]) as f64 / 2.0 + 0.5, (r[1] + r[3]) as f64 / 2.0 + 0.5))
        })
    }

    /// Qui arrive pour la premiere fois dans une telle partie recoit la carte du monde ; sans reponse, il reste ou le hasard
    /// l'a pose.
    pub(crate) fn proposer_la_carte(&mut self, id: u32) {
        let neuf = self.compte_de(id).is_some_and(|q| !self.vie.berceaux.contains_key(&q));
        if neuf && self.naissance_choisie() {
            self.montrer_la_carte(id, Choix::Naissance);
        }
    }

    /// `/carte` : la carte du monde, pour s'y teleporter.
    pub(crate) fn ouvrir_la_carte(&mut self, id: u32) -> Result<(), String> {
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        self.montrer_la_carte(id, Choix::Voyage);
        Ok(())
    }

    fn montrer_la_carte(&mut self, id: u32, choix: Choix) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let (la, lo) = if shared::terre::globe(c.dim) && !globe::au_coeur(c.pos[2]) { globe::latlon_de(c.pos[0], c.pos[2]) } else { (46.2, 6.1) };
        c.carte = choix;
        c.send(ServerMsg::CarteDuMonde { ici: [la, lo] });
    }

    /// Le lieu choisi sur la carte : la terre ferme la plus proche, a une centaine de kilometres au plus. En pleine mer, la
    /// carte reste ouverte.
    pub(crate) fn choisir_le_lieu(&mut self, id: u32, lieu: Option<[f64; 2]>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let choix = std::mem::replace(&mut c.carte, Choix::Ferme);
        if choix == Choix::Ferme || !prete() {
            return;
        }
        let Some(s) = self.terre() else { return };
        let lieu = match lieu {
            Some([a, b]) if a.is_finite() && b.is_finite() && a.abs() <= 90.0 && b.abs() <= 180.0 => match terre_ferme(s.as_ref(), a, b) {
                Some(l) => l,
                None => {
                    self.info(id, "C'est la pleine mer : choisissez un point plus près des terres");
                    return self.montrer_la_carte(id, choix);
                }
            },
            Some(_) => return,
            None => s.naissance(self.rng.next() as u64 ^ (self.tick as u64) << 32),
        };
        if choix == Choix::Naissance {
            if let Some(q) = self.compte_de(id) {
                self.vie.berceaux.insert(q, [lieu.0, lieu.1]);
            }
        }
        if let Err(e) = self.sur_terre(id, lieu.0, lieu.1, None) {
            self.info(id, &e);
        }
    }

    /// `/terre` : la ou l'on a quitte la Terre, sinon la ou l'on y nait.
    pub(crate) fn aller_sur_terre(&mut self, id: u32) -> Result<(), String> {
        let c = self.clients.get(&id).ok_or("Personne")?;
        if c.dim == shared::terre::GLOBE {
            return Err("Vous êtes déjà sur la Terre".into());
        }
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        let qui = self.compte_de(id).unwrap_or_default();
        match self.vie.adieux.get(&qui).copied() {
            Some(p) => self.poser_sur_terre(id, p).map(|_| ()),
            None => self.naitre_sur_terre(id).map(|_| ()),
        }
    }

    /// L'arrivee sans destination : une terre temperee, a chacun la sienne, toujours la meme.
    pub(crate) fn naitre_sur_terre(&mut self, id: u32) -> Result<[f64; 3], String> {
        if !prete() {
            return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
        }
        let qui = self.compte_de(id).unwrap_or_default();
        let pos = self.berceau(&qui).ok_or("La Terre n'est pas là")?;
        self.poser_sur_terre(id, pos)
    }
}

/// Ce que fera le lieu choisi sur la carte du monde.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Choix {
    /// La carte n'est pas ouverte : rien.
    Ferme,
    /// Il y nait, et y renaitra.
    Naissance,
    /// Il s'y teleporte (`/carte`).
    Voyage,
}

/// Les pieds de qui arrive a cet endroit : sur le sol, ou sur l'eau.
fn debout(s: &dyn Source, lat: f64, lon: f64) -> [f64; 3] {
    let (x, z) = globe::colonne_de(lat, lon);
    let (x, z) = place_libre(s, x.floor() as i32, z.floor() as i32);
    [x as f64 + 0.5, s.sol(x, z).0 as f64 + 0.05, z as f64 + 0.5]
}

/// La terre ferme la plus proche, en cercles de plus en plus larges.
fn terre_ferme(s: &dyn Source, lat: f64, lon: f64) -> Option<(f64, f64)> {
    let sec = |la: f64, lo: f64| {
        let (x, z) = globe::colonne_de(la, lo);
        !s.sol(x.floor() as i32, z.floor() as i32).1
    };
    let k = lat.to_radians().cos().max(0.02);
    std::iter::once((lat, lon))
        .chain([0.3, 1.0, 2.5, 5.0, 10.0, 20.0, 40.0, 70.0, 110.0].into_iter().flat_map(move |km| {
            (0..12).map(move |i| {
                let a = i as f64 * std::f64::consts::TAU / 12.0;
                ((lat + a.cos() * km / 111.2).clamp(-90.0, 90.0), (lon + a.sin() * km / (111.2 * k) + 180.0).rem_euclid(360.0) - 180.0)
            })
        }))
        .find(|(la, lo)| sec(*la, *lo))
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
