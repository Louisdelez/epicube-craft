//! La memoire des pays : ce que les joueurs y ont fait et que le plan du monde ne sait pas. Un seul fichier, a cote du
//! monde, qui garde son nom du temps ou les USA etaient seuls ; un champ nouveau s'ajoute sans rien casser. Un village
//! s'y trouve sous le nom que lui donne `commune::cle`.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const FICHIER: &str = "gens_usa.json";

/// Le nom d'une voie : la case de sa premiere ville, son sens.
pub(crate) type Nom = shared::voies::Nom;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct Vie {
    /// Les trous des voies deja combles : (la voie, le trou).
    pub trous: BTreeSet<(Nom, usize)>,
    /// Les voies entierement reparees : le train y roule.
    pub lignes: BTreeSet<Nom>,
    /// Le dernier soir ou le train fantome est passe sur une voie.
    pub fantomes: BTreeMap<String, u64>,
    /// Le cirque pose dans chaque ville (H12) ; les villes sans terrain pour lui, retenues le temps d'une partie.
    pub cirques: BTreeMap<String, Pose>,
    #[serde(skip)]
    pub cirques_rates: BTreeSet<String>,
    /// Le vote en cours, le jour de la derniere reunion, le chantier ouvert, ce qui est bati (H13).
    pub scrutins: BTreeMap<String, Scrutin>,
    pub reunions: BTreeMap<String, u64>,
    pub chantiers: BTreeMap<String, Chantier>,
    pub batis: BTreeMap<String, Vec<(usize, [i32; 4])>>,
    /// Le jour de la derniere corvee, et l'ouvrage que chaque village entretient (G10).
    pub corvees: BTreeMap<String, u64>,
    pub ouvrages: BTreeMap<String, Chantier>,
    /// Les lampes eteintes d'un village une nuit de carnaval, a rallumer (G12).
    pub eteintes: BTreeMap<String, Vec<shared::villages::Bloc>>,
    /// Les records aux jeux des bergers, en millimetres ou en ticks : « qui jeu » (G13).
    pub records: BTreeMap<String, u32>,
    /// Ceux qui demandent un service, deja venus (« village nom ») ; le bout du pont d'une nuit de chacun (G14).
    pub passeurs: BTreeSet<String>,
    pub ponts: BTreeMap<String, [i32; 3]>,
    /// Combien de gens sont descendus de chaque alpage pour l'hiver (G4).
    pub estives: BTreeMap<String, u8>,
    /// Les vrais lieux de la Terre deja peuples (voir `bourgs`).
    pub peuples: BTreeSet<String>,
    /// Ce que chacun a de magique, pendant qu'il est sur la Terre (voir `reel`).
    pub besaces: BTreeMap<String, Vec<Stack>>,
    /// Le decor des fetes ; les cadeaux deja recus (qui, le jour) ; la plus belle prise de la foire (H14).
    pub fetes: BTreeMap<String, Pose>,
    pub cadeaux: BTreeMap<String, u64>,
    pub peches: BTreeMap<String, (String, String, u32)>,
    /// Le record de rodeo de chacun, en ticks (H15).
    pub rodeo: BTreeMap<String, u32>,
    /// Le feu du soir, le jour du dernier conte, les ports ou vit Manzo, les quetes de chacun (H16).
    pub veillees: BTreeMap<String, Pose>,
    pub contes: BTreeMap<String, u64>,
    pub manzos: BTreeSet<String>,
    pub quetes: BTreeMap<String, BTreeMap<u8, Quete>>,
    /// Ce que chacun a decouvert (H17) : les cles de `shared::carnet`.
    pub carnets: BTreeMap<String, BTreeSet<String>>,
    /// Les objets de legende deja donnes a chacun (O9), et le jour ou le Marteau de chaque tunnel est tombe (V19).
    pub legendes: BTreeMap<String, BTreeSet<String>>,
    pub tunnels: BTreeMap<String, u64>,
    /// Les paires (O12) : le dernier numero donne, les paires a moitie posees, les bouts de chaque telegraphe, ce que
    /// tiennent les malles jumelles.
    pub paires: u64,
    pub entames: BTreeMap<String, u64>,
    pub telegraphes: BTreeMap<u64, Vec<Bout>>,
    pub malles: BTreeMap<u64, Vec<Slot>>,
    /// Le lieu ou chacun est ne sur la Terre a 1:1 (J4) : il y renait sans futon.
    pub berceaux: BTreeMap<String, [f64; 2]>,
    /// La ou chacun a quitte la Terre.
    pub adieux: BTreeMap<String, [f64; 3]>,
    /// Le tick ou la diligence de chaque col est venue devant quelqu'un (G9).
    #[serde(skip)]
    pub diligences: BTreeMap<i32, u64>,
    /// Les cables tendus, d'un pylone a l'autre ; les pylones dont la ligne porte deux cabines a eau (M10).
    pub cables: BTreeSet<(shared::terre::Terre, [i32; 3], [i32; 3])>,
    pub funiculaires: BTreeSet<(shared::terre::Terre, [i32; 3])>,
    /// Le record de chacun a la table de billes (O11).
    pub billes: BTreeMap<String, u32>,
    /// Le dernier jour ou chacun s'est servi d'un objet d'or : « compte objet » (M13).
    pub usages: BTreeMap<String, u64>,
    /// Les gestes de chaque boite a secret, par son numero ; ce qu'elle tient est dans `malles` (M14).
    pub secrets: BTreeMap<u64, Vec<u8>>,
    /// Le poste des trois mondes (M15) : le plateau de chacun (son numero dans `malles`), le nom des abonnes, a qui
    /// chacun ecrit, et les colis arrives : de qui, et ce qu'il y a dedans.
    pub casiers: BTreeMap<String, u64>,
    pub adresses: BTreeMap<String, String>,
    pub envois: BTreeMap<String, String>,
    pub colis: BTreeMap<String, Vec<(String, Vec<Slot>)>>,
    /// Les ponts suspendus deroules, et leurs planches (M15).
    pub tabliers: BTreeMap<String, Vec<[i32; 3]>>,
    /// Les portees des grandes cabines (M15).
    pub grandes: BTreeSet<(shared::terre::Terre, [i32; 3], [i32; 3])>,
}

/// Un bout de telegraphe : son monde, sa case, s'il emet ; la clef tenue, et le silence qui suit une reception.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub(crate) struct Bout {
    pub dim: shared::terre::Terre,
    pub pos: [i32; 3],
    pub appuye: bool,
    #[serde(skip)]
    pub jusqu: u64,
    #[serde(skip)]
    pub sourd: u64,
}

/// Des blocs poses pour un temps : le jour, l'emprise, le sol, et chacun d'eux.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub(crate) struct Pose {
    pub jour: u64,
    pub rect: [i32; 4],
    pub y: i32,
    pub blocs: Vec<shared::villages::Bloc>,
}

/// Le vote d'un village : les trois projets, la voix de chaque joueur (le projet).
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub(crate) struct Scrutin {
    pub jour: u64,
    pub choix: [usize; 3],
    pub voix: BTreeMap<String, usize>,
    /// A main levee : l'appel en cours, de 1 a 3 (0 : on se met en cercle).
    #[serde(default)]
    pub appel: u8,
}

/// Le batiment que le village monte : lequel, ou, combien de blocs deja passes, qui a aide.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub(crate) struct Chantier {
    pub quoi: usize,
    pub graine: u32,
    pub coin: [i32; 2],
    pub y: i32,
    pub rot: u8,
    pub rect: [i32; 4],
    pub pose: usize,
    pub aide: BTreeMap<String, u32>,
}

/// Une quete commencee : ce qui est fait, quand elle expire (0 : jamais), si elle est finie.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub(crate) struct Quete {
    pub fait: u32,
    pub fin: u64,
    pub fini: bool,
}

impl Vie {
    pub(crate) fn lire(dir: &Option<PathBuf>) -> Vie {
        dir.as_ref().and_then(|d| disque::lire(&d.join(FICHIER), |b| serde_json::from_slice(b).ok()).ok()).unwrap_or_default()
    }
}

impl Server {
    /// Ecrit la memoire du pays avec la partie.
    pub(crate) fn save_vie(&self) {
        let Some(d) = &self.save_dir else { return };
        if self.vie == Vie::default() && !disque::existe(&d.join(FICHIER)) {
            return;
        }
        if let Ok(texte) = serde_json::to_vec(&self.vie) {
            disque::ecrire_en_gardant_plus_tard(d.join(FICHIER), texte);
        }
    }

    /// Le nom sous lequel le pays se souvient d'un joueur.
    pub(crate) fn compte_de(&self, id: u32) -> Option<String> {
        self.clients.get(&id).map(|c| mobs::compagnons::owner_key(&c.account))
    }
}
