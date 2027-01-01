//! Durer d'une version de la recette a l'autre (lot J5 de `docs/plan-terre/07-jeu-et-service.md`). Une partie se souvient
//! des versions de la Terre qu'elle a connues (`<prefixe>editions.json`). Quand une nouvelle arrive :
//! - la ou personne n'a rien change, le nouveau terrain parait tout seul ;
//! - autour des colonnes changees, et des joueurs qui dorment la, l'ancien reste, avec une marge de trois chunks ;
//! - entre les deux, une bande de 64 m passe de l'un a l'autre, sans marche.
//!
//! Les versions s'empilent : la troisieme garde de meme le terrain des deux premieres, deja melange.
use super::*;
use std::collections::BTreeMap;

/// Les regles qui font le terrain a partir de la recette. Les changer (relief, sols, grottes, arbres) demande de monter ce
/// numero **et** de garder l'ancien chemin pour les parties qui l'ont encore.
/// 1 : les arbres et les minerais selon le milieu et la roche (etape 5) ; 2 : les vrais arbres de chaque ecoregion et les
/// vrais gisements (`docs/plan-terre/08-richesses-et-vie.md`) ; 3 : les villes, les villages et les lieux du Japon, des
/// Etats-Unis et de la Suisse (`docs/plan-terre/09-pays-et-astral.md`) ; 4 : leurs vrais chemins de fer
/// (`docs/plan-terre/10-trains.md`) ; 5 : les poches de cristaux dans la roche (`docs/plan-terre/11-tout-sur-terre.md`) ;
/// 6 : les eaux qui se tiennent (`docs/plan-realisme.md`) : un seul niveau pour une meme eau, des rivieres en pente douce,
/// de vraies chutes, une digue entre deux eaux inegales.
pub(crate) const REGLES: u16 = 6;
/// Celles a partir desquelles les eaux se tiennent.
pub(super) const TENUES: u16 = 6;
/// L'ancien terrain, entier, jusqu'a cette distance d'une colonne changee ; puis la bande ou il passe au nouveau.
pub(super) const MARGE: f64 = 48.0;
pub(super) const BANDE: f64 = 64.0;
/// En chunks, jusqu'ou une colonne gardee se fait sentir.
const PORTEE: i32 = 8;
const FICHIER: &str = "editions.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub(crate) struct Version {
    pub recette: u16,
    pub regles: u16,
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}.{}", self.recette, self.regles)
    }
}

/// Une version de la Terre dans une partie, et les colonnes (cx, cz) qui gardent ce qu'il y avait avant elle.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Strate {
    pub version: Version,
    #[serde(default)]
    pub gardees: Vec<(i32, i32)>,
}

/// Les versions qu'une partie a connues, la plus vieille d'abord.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Editions(pub Vec<Strate>);

impl Editions {
    pub fn neuve(version: Version) -> Editions {
        Editions(vec![Strate { version, gardees: Vec::new() }])
    }

    /// Son nom, tire de ce qu'elle contient : la version seule (« 1.1 »), ou une empreinte.
    pub fn nom(&self) -> String {
        match &self.0[..] {
            [s] => s.version.to_string(),
            _ => shared::mods::empreinte_de(&serde_json::to_vec(self).unwrap_or_default()),
        }
    }

    /// Ce que cette partie devient avec la version `v` : la ou elle a change des colonnes, l'ancien terrain reste.
    pub fn monter(mut self, v: Version, mut changees: Vec<(i32, i32)>) -> Editions {
        if self.0.last().is_none_or(|s| s.version >= v) {
            return self;
        }
        changees.sort_unstable();
        changees.dedup();
        if changees.is_empty() {
            return Editions::neuve(v);
        }
        self.0.push(Strate { version: v, gardees: changees });
        self
    }

    pub fn valable(&self) -> bool {
        !self.0.is_empty() && self.0.len() <= 64 && self.0.windows(2).all(|w| w[0].version < w[1].version)
    }
}

/// Les colonnes gardees d'une strate, pretes a etre cherchees : avec leurs reflets au-dela des aretes, et de quoi savoir
/// vite qu'il n'y en a aucune autour.
pub(super) struct Gardees {
    colonnes: rustc_hash::FxHashSet<(i32, i32)>,
    autour: rustc_hash::FxHashSet<(i32, i32)>,
}

impl Gardees {
    pub fn new(liste: &[(i32, i32)]) -> Gardees {
        let mut g = Gardees { colonnes: Default::default(), autour: Default::default() };
        for &(cx, cz) in liste {
            g.colonnes.insert((cx, cz));
            for r in globe::reflets([cx * 16 + 8, 0, cz * 16 + 8]) {
                g.colonnes.insert((r[0] >> 4, r[2] >> 4));
            }
        }
        for &(cx, cz) in &g.colonnes {
            for i in -1..=1 {
                for j in -1..=1 {
                    g.autour.insert(((cx >> 3) + i, (cz >> 3) + j));
                }
            }
        }
        g
    }

    /// La part de l'ancien terrain en (x, z) : 1 autour des colonnes gardees, 0 au-dela de la bande.
    pub fn part(&self, x: f64, z: f64) -> f64 {
        let (cx, cz) = ((x.floor() as i32) >> 4, (z.floor() as i32) >> 4);
        if !self.autour.contains(&(cx >> 3, cz >> 3)) {
            return 0.0;
        }
        let mut d2 = f64::MAX;
        for i in -PORTEE..=PORTEE {
            for j in -PORTEE..=PORTEE {
                if self.colonnes.contains(&(cx + i, cz + j)) {
                    let (x0, z0) = (((cx + i) * 16) as f64, ((cz + j) * 16) as f64);
                    let (dx, dz) = ((x0 - x).max(x - x0 - 16.0).max(0.0), (z0 - z).max(z - z0 - 16.0).max(0.0));
                    d2 = d2.min(dx * dx + dz * dz);
                }
            }
        }
        let t = ((d2.sqrt() - MARGE) / BANDE).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }

    /// Y a-t-il une colonne gardee qui se fait sentir dans ce rectangle ?
    pub fn touche(&self, x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
        let m = MARGE + BANDE;
        self.colonnes.iter().any(|&(cx, cz)| {
            let (x, z) = ((cx * 16) as f64, (cz * 16) as f64);
            x + 16.0 + m > x0 && x - m < x1 && z + 16.0 + m > z0 && z - m < z1
        })
    }
}

/// D'ou viennent les editions de la Terre : ce programme (la recette sur le disque), ou le service (`distant`).
pub(crate) trait Fabrique: Send + Sync {
    /// La plus recente version qu'elle sait faire.
    fn derniere(&self) -> Version;
    fn edition(&self, e: &Editions) -> Result<Arc<dyn Source>, String>;
}

static FABRIQUE: OnceLock<Arc<dyn Fabrique>> = OnceLock::new();

pub(super) fn installer(f: Arc<dyn Fabrique>) -> Result<(), String> {
    source::brancher(f.edition(&Editions::neuve(f.derniere()))?);
    let _ = FABRIQUE.set(f);
    Ok(())
}

pub(crate) fn fabrique() -> Option<&'static Arc<dyn Fabrique>> {
    FABRIQUE.get()
}

/// Les versions de la recette sur ce disque (les dossiers `v1`, `v2`... finis, a cote de celui qu'on a dit), et leurs
/// editions deja ouvertes.
pub(crate) struct Locale {
    dossiers: BTreeMap<u16, PathBuf>,
    derniere: Version,
    avance: PathBuf,
    terrains: Mutex<BTreeMap<u16, Arc<Terrain>>>,
    ouvertes: Mutex<HashMap<String, std::sync::Weak<Service>>>,
}

impl Locale {
    /// `racine` : la version la plus recente a utiliser ; `horizon` : ses niveaux calcules d'avance.
    pub fn ouvrir(racine: &std::path::Path, horizon: PathBuf) -> std::io::Result<Locale> {
        let numero = |p: &std::path::Path| p.file_name()?.to_str()?.strip_prefix('v')?.parse::<u16>().ok();
        let n = numero(racine).unwrap_or(1);
        let mut dossiers = BTreeMap::from([(n, racine.to_path_buf())]);
        for d in racine.parent().and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten() {
            if let Some(k) = numero(&d.path()).filter(|k| *k < n && d.path().join("manifeste.json").exists()) {
                dossiers.insert(k, d.path());
            }
        }
        let t = Terrain::ouvrir(racine)?;
        Ok(Locale { dossiers, derniere: Version { recette: n, regles: REGLES }, avance: horizon, terrains: Mutex::new(BTreeMap::from([(n, Arc::new(t))])), ouvertes: Default::default() })
    }

    fn terrain(&self, v: Version) -> Result<Arc<Terrain>, String> {
        if !(1..=REGLES).contains(&v.regles) {
            return Err(format!("les règles {} de la Terre ne sont plus dans ce programme", v.regles));
        }
        let mut t = self.terrains.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = t.get(&v.recette) {
            return Ok(t.clone());
        }
        let d = self.dossiers.get(&v.recette).ok_or_else(|| format!("la version {} de la recette de la Terre manque", v.recette))?;
        let n = Arc::new(Terrain::ouvrir(d).map_err(|e| format!("la version {} de la recette de la Terre : {e}", v.recette))?);
        t.insert(v.recette, n.clone());
        Ok(n)
    }

    pub fn versions(&self) -> Vec<Version> {
        self.dossiers.keys().map(|n| Version { recette: *n, regles: REGLES }).collect()
    }

    pub fn derniere(&self) -> Version {
        self.derniere
    }

    /// La derniere version de l'edition ouverte sous ce nom.
    pub fn derniere_de(&self, nom: &str) -> Option<String> {
        self.ouvertes.lock().unwrap_or_else(|e| e.into_inner()).get(nom).and_then(|w| w.upgrade())?.derniere.map(|v| v.to_string())
    }

    /// Les sources et les credits que demandent les licences (`sources` du manifeste).
    pub fn credits(&self) -> Option<serde_json::Value> {
        let t = std::fs::read(self.dossiers.get(&self.derniere.recette)?.join("manifeste.json")).ok()?;
        serde_json::from_slice::<serde_json::Value>(&t).ok()?.get_mut("sources").map(serde_json::Value::take)
    }

    pub fn service(&self, e: &Editions) -> Result<Arc<Service>, String> {
        if !e.valable() {
            return Err("ces versions de la Terre n'ont pas de sens".into());
        }
        let mut o = self.ouvertes.lock().unwrap_or_else(|e| e.into_inner());
        let nom = e.nom();
        if let Some(s) = o.get(&nom).and_then(|w| w.upgrade()) {
            return Ok(s);
        }
        let mut etages = Vec::new();
        for s in &e.0 {
            etages.push(Etage::new(self.terrain(s.version)?, s.version.regles, &s.gardees));
        }
        // Les niveaux calcules d'avance ne valent que pour la version la plus recente ; de si loin, les villes gardees d'une
        // ancienne ne se voient pas.
        let avance = (e.0.last().map(|s| s.version) == Some(self.derniere)).then(|| Avance::ouvrir(&self.avance).map_err(|e| eprintln!("l'horizon de la Terre sera fait a la demande : {e}")).ok()).flatten();
        let mut s = Service::new(etages, avance, nom.clone());
        s.derniere = e.0.last().map(|s| s.version);
        let s = Arc::new(s);
        o.retain(|_, w| w.strong_count() > 0);
        o.insert(nom, Arc::downgrade(&s));
        Ok(s)
    }
}

impl Fabrique for Locale {
    fn derniere(&self) -> Version {
        self.derniere
    }
    fn edition(&self, e: &Editions) -> Result<Arc<dyn Source>, String> {
        Ok(self.service(e)?)
    }
}

/// La Terre d'une partie : celle de ses versions. Si une nouvelle est arrivee depuis sa derniere ouverture, elle y monte
/// d'abord. Sans dossier, la plus recente.
pub(crate) fn source_de(dossier: Option<&std::path::Path>) -> Result<Arc<dyn Source>, String> {
    if !prete() {
        return Err("La Terre n'est pas là : ses données (la recette) ne sont pas branchées".into());
    }
    let f = fabrique().ok_or("la Terre n'est pas là")?;
    source_avec(f.as_ref(), dossier)
}

pub(super) fn source_avec(f: &dyn Fabrique, dossier: Option<&std::path::Path>) -> Result<Arc<dyn Source>, String> {
    let derniere = f.derniere();
    let Some(d) = dossier else { return f.edition(&Editions::neuve(derniere)) };
    let prefixe = shared::terre::prefixe(shared::terre::GLOBE);
    let (fichier, base) = (d.join(format!("{prefixe}{FICHIER}")), d.join(format!("{prefixe}cubes.base")));
    let avant = match std::fs::read(&fichier) {
        Ok(b) => serde_json::from_slice::<Editions>(&b).ok().filter(|e| e.valable()).ok_or_else(|| format!("{} est abîmé : la Terre de cette partie reste fermée pour ne rien perdre", fichier.display()))?,
        // Une partie d'avant ce fichier a connu la premiere version ; une neuve, aucune.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && base.exists() => Editions::neuve(Version { recette: 1, regles: 1 }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Editions::neuve(derniere),
        Err(e) => return Err(format!("{} : {e}", fichier.display())),
    };
    let ici = avant.0.last().map(|s| s.version);
    let apres = if ici < Some(derniere) {
        let changees = if base.exists() { crate::cubes::Base::ouvrir(&base).map_err(|e| e.to_string())?.colonnes().filter(|(_, cz)| globe::couche_de_z(*cz as f64 * 16.0 + 8.0) == 0).chain(crate::gens_de_la_terre(d)).collect() } else { crate::gens_de_la_terre(d) };
        println!("la Terre de cette partie passe de la version {} a la {derniere}", ici.map_or_else(String::new, |v| v.to_string()));
        avant.clone().monter(derniere, changees)
    } else {
        avant.clone()
    };
    let s = f.edition(&apres)?;
    if apres != avant || !fichier.exists() {
        let _ = std::fs::create_dir_all(d);
        crate::disque::ecrire(&fichier, &serde_json::to_vec(&apres).map_err(|e| e.to_string())?).map_err(|e| format!("{} : {e}", fichier.display()))?;
    }
    Ok(s)
}
