// planete-prep : la preparation de la recette de la Terre (docs/plan-terre/03-recette.md).
//
//   planete-prep verifie      dit quels dossiers existent, la place libre, et quels jeux sont deja dans brut/
//   planete-prep inventaire   lit sur les serveurs la liste exacte des fichiers et leur taille, sans rien telecharger
//   planete-prep telecharge   telecharge le brut requis dans l'archive (lot D3) ; coupe, il reprend ou il en etait ;
//                             suivi d'ids de jeux, seulement ceux-la (les jeux NASA Earthdata lisent le jeton
//                             EPICUBE_PLANETE_ARCHIVE/earthdata-jeton.txt)
//
// Puis la recette, dans cet ordre (lots D4 a D10) :
//
//   planete-prep analyse          la hauteur de chaque lac dans GEDTM30
//   planete-prep couverture       la couverture du sol
//   planete-prep fautes           les cases fausses de GEBCO
//   planete-prep relief [s n o e] le relief fusionne et l'eau, partout ou dans une region
//   planete-prep rivieres         les rivieres
//   planete-prep petits [nom]     geoide, climat, roches, interieur, glace, lacs, sommets
//   planete-prep controle         les points de controle
//   planete-prep manifeste        empreintes, credits, lecture seule ; verifie-recette relit tout
//
// Et l'horizon du jeu (docs/plan-terre/04-terre-nue.md) :
//
//   planete-prep lits [s n o e]   l'altitude de l'eau de chaque riviere, dans lits/v1 (lot V4 ; un essai sur une region)
//   planete-prep coins            la rotation du cube qui met ses coins en mer (lot S1 ; deja figee dans globe.rs)
//   planete-prep horizon          les niveaux grossiers de l'horizon (lot D11), dans horizon/v1
//   planete-prep cours lat lon    les rivieres de l'endroit : debit, niveaux, trace
//   planete-prep vue lat lon metres image.png [coupe]    le terrain du jeu vu du ciel, ou en coupe d'ouest en est
//   planete-prep espace lat lon km image.png    la Terre vue de l'espace, faite de ces niveaux seuls
//   planete-prep colonnes         le terrain du jeu : points de controle, et temps
//
//   planete-prep pays sortie.bin   les pays et leurs frontieres, pour client/carte/pays.bin
//   planete-prep lieux sortie.bin  les vrais lieux de GeoNames, pour shared/donnees/lieux.bin
//   planete-prep rails sortie.bin  les vraies lignes de chemin de fer, pour shared/donnees/rails.bin (d'abord rails.py)
//
// Pour regarder : point, carte, raccords, coupe, sonde, cotes, compare, entete.
//
// Les donnees vivent sous EPICUBE_PLANETE (par defaut "/Volumes/Gdisk 500to/planete") et la copie de securite
// du brut sous EPICUBE_PLANETE_ARCHIVE (par defaut "/Volumes/Dev/PlaneteArchive"). Le programme n'ecrit nulle
// part ailleurs.

mod analyse;
mod carte;
mod coins;
mod controle;
mod couverture;
mod distance;
mod fautes;
mod gebco;
mod horizon;
mod inventaire;
mod jeux;
mod lacs;
mod lieux;
mod lits;
mod manifeste;
mod pays;
mod petits;
mod rails;
mod relief;
mod reseau;
mod rivieres;
mod shp;
mod sonde;
mod telecharge;
mod tiff;
mod verifie;

#[allow(dead_code)]
mod planete;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const RACINE_DEFAUT: &str = "/Volumes/Gdisk 500to/planete";
const ARCHIVE_DEFAUT: &str = "/Volumes/Dev/PlaneteArchive";

pub struct Dossiers {
    pub racine: PathBuf,
    pub brut: PathBuf,
    pub recette: PathBuf,
    pub horizon: PathBuf,
    pub lits: PathBuf,
    pub travail: PathBuf,
    pub archive: PathBuf,
    pub archive_brut: PathBuf,
}

impl Dossiers {
    fn depuis_env() -> Self {
        let lire = |nom: &str, defaut: &str| {
            std::env::var_os(nom).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| defaut.into())
        };
        let racine = lire("EPICUBE_PLANETE", RACINE_DEFAUT);
        let archive = lire("EPICUBE_PLANETE_ARCHIVE", ARCHIVE_DEFAUT);
        Dossiers {
            brut: racine.join("brut"),
            recette: racine.join("recette").join("v1"),
            horizon: racine.join("horizon").join("v1"),
            lits: racine.join("lits").join("v1"),
            travail: racine.join("travail"),
            archive_brut: archive.join("brut"),
            racine,
            archive,
        }
    }
}

/// Une taille lisible : les octets exacts, groupes par trois, puis en Go (10^9 octets).
pub fn octets(n: u64) -> String {
    let brut = n.to_string();
    let mut groupes = String::new();
    for (i, c) in brut.chars().enumerate() {
        if i > 0 && (brut.len() - i) % 3 == 0 {
            groupes.push(' ');
        }
        groupes.push(c);
    }
    format!("{groupes} o ({} Go)", format!("{:.2}", n as f64 / 1e9).replace('.', ","))
}

/// La date du jour en UTC, AAAA-MM-JJ, sans bibliotheque de dates.
pub fn aujourdhui() -> String {
    let secondes = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let jours = (secondes / 86_400) as i64;
    // Algorithme des jours civils (H. Hinnant).
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let jde = z - ere * 146_097;
    let an_de_ere = (jde - jde / 1460 + jde / 36_524 - jde / 146_096) / 365;
    let jda = jde - (365 * an_de_ere + an_de_ere / 4 - an_de_ere / 100);
    let mp = (5 * jda + 2) / 153;
    let jour = jda - (153 * mp + 2) / 5 + 1;
    let mois = if mp < 10 { mp + 3 } else { mp - 9 };
    let an = an_de_ere + ere * 400 + if mois <= 2 { 1 } else { 0 };
    format!("{an:04}-{mois:02}-{jour:02}")
}

fn aide() {
    eprintln!(
        "planete-prep : la preparation de la recette de la Terre\n\n\
         usage :\n  \
         planete-prep verifie      dossiers, place libre, jeux presents dans brut/ (n'ecrit rien)\n  \
         planete-prep inventaire   taille exacte de chaque fichier, lue sur les serveurs sans telecharger\n  \
         planete-prep telecharge   le brut requis vers l'archive, reprenable, verifie (lot D3)\n  \
         planete-prep analyse, couverture, fautes, relief, rivieres, petits, controle, manifeste, verifie-recette\n                            \
         la recette, dans cet ordre (lots D4 a D10)\n  \
         planete-prep point, carte, raccords, coupe, sonde, cotes, compare, entete   pour regarder les donnees\n\n\
         EPICUBE_PLANETE         racine des donnees (defaut : \"{RACINE_DEFAUT}\")\n\
         EPICUBE_PLANETE_ARCHIVE copie de securite du brut (defaut : \"{ARCHIVE_DEFAUT}\")"
    );
}

fn main() {
    let dossiers = Dossiers::depuis_env();
    let commande = std::env::args().nth(1).unwrap_or_default();
    let r = match commande.as_str() {
        "verifie" => verifie::lance(&dossiers),
        "inventaire" => inventaire::lance(&dossiers),
        "telecharge" => telecharge::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "analyse" => analyse::lance(&dossiers),
        "compare" => sonde::compare(&dossiers),
        "relief" => relief::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "couverture" => couverture::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "rivieres" => rivieres::lance(&dossiers),
        "lits" => lits::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "entete" => sonde::entete(&std::env::args().skip(2).collect::<Vec<_>>()),
        "cotes" => sonde::cotes(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "coupe" => sonde::coupe(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "pays" => pays::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "rails" => rails::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "lieux" => lieux::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "petits" => petits::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "horizon" => horizon::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "cours" => horizon::cours(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "vue" => horizon::vue(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "espace" => horizon::espace(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "colonnes" => horizon::colonnes(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "point" => controle::point(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "carte" => carte::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "coins" => coins::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "controle" => controle::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        "fautes" => fautes::lance(&dossiers),
        "raccords" => controle::raccords(&dossiers),
        "manifeste" => manifeste::fermer(&dossiers),
        "verifie-recette" => manifeste::verifier(&dossiers),
        "sonde" => sonde::lance(&dossiers, &std::env::args().skip(2).collect::<Vec<_>>()),
        _ => {
            aide();
            std::process::exit(2);
        }
    };
    if let Err(e) = r {
        eprintln!("erreur : {e}");
        std::process::exit(1);
    }
}
