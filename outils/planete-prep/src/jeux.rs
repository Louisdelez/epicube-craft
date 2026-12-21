// Les jeux de donnees de la recette v1 (fiche 03-recette.md, section 1) : d'ou ils viennent et comment
// on mesure leur taille sans les telecharger.

/// La facon de lire la taille exacte d'un jeu sur son serveur, sans rien telecharger.
pub enum Mesure {
    /// Une requete HEAD par adresse : on lit Content-Length et l'ETag.
    Head(Vec<String>),
    /// La liste d'un seau S3 public (ListObjectsV2), page par page. `garder` trie les cles utiles.
    ListeS3 { base: String, prefixes: Vec<String>, garder: fn(&str) -> bool },
    /// L'index JSON d'un dossier des archives du CEDA : taille et somme MD5 de chaque fichier.
    Ceda { dossier: String, noms: Vec<String> },
    /// Les fiches publiques du catalogue CMR de la NASA : la taille est lisible sans compte.
    Cmr { collection: String, noms: Vec<String> },
    /// Le fil RSS de SourceForge : taille et somme MD5 de chaque fichier.
    SourceForgeRss { rss: String, noms: Vec<String> },
    /// L'API de figshare : taille et somme MD5 de chaque fichier d'un article.
    Figshare { article: u64, noms: Vec<String> },
    /// Rien a mesurer d'avance (une requete a lancer au moment du telechargement).
    Aucune,
}

pub struct Jeu {
    /// Nom court, sans espace : sert de cle dans l'inventaire.
    pub id: &'static str,
    pub nom: &'static str,
    pub version: &'static str,
    /// Le dossier du jeu sous brut/, par source et par version.
    pub dossier: &'static str,
    /// Faux pour un fichier utile mais pas indispensable : il n'entre pas dans le total.
    pub requis: bool,
    pub licence: &'static str,
    /// La page officielle d'ou viennent les adresses.
    pub page: &'static str,
    /// Le compte a ouvrir pour telecharger, s'il en faut un.
    pub connexion: Option<&'static str>,
    pub remarque: &'static str,
    /// Une requete a lancer plutot qu'un fichier a telecharger (les sommets).
    pub requete: Option<&'static str>,
    pub mesure: Mesure,
}

fn v(liste: &[&str]) -> Vec<String> {
    liste.iter().map(|s| s.to_string()).collect()
}

const GEDTM30: &str = "https://s3.opengeohub.org/global/dtm/v1.2/";
const GEBCO: &str = "/bodc/gebco/global/gebco_2026/";

/// La requete Wikidata des sommets : coordonnees et altitude en metres (Q8502 montagne, Q207326 sommet,
/// Q8072 volcan). Le service public coupe a 60 s : la recherche par sous-classes (wdt:P279*) n'y tient pas,
/// d'ou une liste fermee de classes. S'il coupe encore, lancer une classe a la fois.
pub const REQUETE_SOMMETS: &str = "SELECT ?s ?nom ?coord ?alt WHERE { \
VALUES ?classe { wd:Q8502 wd:Q207326 wd:Q8072 } \
?s wdt:P31 ?classe ; wdt:P625 ?coord ; p:P2044/psv:P2044 ?v . \
?v wikibase:quantityAmount ?alt ; wikibase:quantityUnit wd:Q11573 . \
OPTIONAL { ?s rdfs:label ?nom . FILTER(LANG(?nom) = \"fr\") } }";

/// Les rangees de tuiles Copernicus : S66 couvre de 66 deg S a 65 deg S, S90 de 90 deg S a 89 deg S.
fn rangees_copernicus(de: u32, a: u32) -> Vec<String> {
    (de..=a).map(|lat| format!("Copernicus_DSM_COG_10_S{lat:02}_00_")).collect()
}

/// Seule la tuile de relief compte ; les fichiers AUXFILES (masques, erreurs) restent sur le serveur.
fn tuile_copernicus(cle: &str) -> bool {
    cle.ends_with("_DEM.tif") && !cle.contains("/AUXFILES/")
}

fn tuile_worldcover(cle: &str) -> bool {
    cle.ends_with("_Map.tif")
}

pub fn tous() -> Vec<Jeu> {
    vec![
        Jeu {
            id: "gedtm30",
            nom: "GEDTM30, relief nu des terres",
            version: "v1.2",
            dossier: "gedtm30/v1.2",
            requis: true,
            licence: "CC BY 4.0",
            page: "https://zenodo.org/records/18887460",
            connexion: None,
            remarque: "un seul COG Float32 a 1 seconde d'arc, de 65 deg S a 85 deg N",
            requete: None,
            mesure: Mesure::Head(vec![format!("{GEDTM30}gedtm_rf_m_30m_s_20060101_20151231_go_epsg.4326.3855_v1.2.tif")]),
        },
        Jeu {
            id: "gedtm30-masque",
            nom: "GEDTM30, masque global ou local et eau libre",
            version: "v1.2",
            dossier: "gedtm30/v1.2",
            requis: false,
            licence: "CC BY 4.0",
            page: "https://zenodo.org/records/18887460",
            connexion: None,
            remarque: "facultatif : la classe 2 dit l'eau libre",
            requete: None,
            mesure: Mesure::Head(vec![format!("{GEDTM30}gedtm_mask_c_30m_s_20060101_20151231_go_epsg.4326.3855_v1.2.tif")]),
        },
        Jeu {
            id: "gedtm30-ecart",
            nom: "GEDTM30, ecart type de la prediction",
            version: "v1.2",
            dossier: "gedtm30/v1.2",
            requis: false,
            licence: "CC BY 4.0",
            page: "https://zenodo.org/records/18887460",
            connexion: None,
            remarque: "facultatif : l'incertitude du relief, inutile au jeu",
            requete: None,
            mesure: Mesure::Head(vec![format!("{GEDTM30}gedtm_rf_std_30m_s_20060101_20151231_go_epsg.4326.3855_v1.2.tif")]),
        },
        Jeu {
            id: "copernicus-antarctique",
            nom: "Copernicus DEM GLO-30, Antarctique (rangees S66 a S90)",
            version: "2021 (seau AWS)",
            dossier: "copernicus-glo30/2021",
            requis: true,
            licence: "licence Copernicus DEM GLO-30 Public, libre avec mention",
            page: "https://registry.opendata.aws/copernicus-dem/",
            connexion: None,
            remarque: "tuiles de 1 deg sous 65 deg S ; le seau public porte la version 2021, pas 2024_1",
            requete: None,
            mesure: Mesure::ListeS3 {
                base: "https://copernicus-dem-30m.s3.amazonaws.com".into(),
                prefixes: rangees_copernicus(66, 90),
                garder: tuile_copernicus,
            },
        },
        Jeu {
            id: "copernicus-raccord",
            nom: "Copernicus DEM GLO-30, peninsule et raccord (rangees S60 a S65)",
            version: "2021 (seau AWS)",
            dossier: "copernicus-glo30/2021",
            requis: true,
            licence: "licence Copernicus DEM GLO-30 Public, libre avec mention",
            page: "https://registry.opendata.aws/copernicus-dem/",
            connexion: None,
            remarque: "de 65 deg S a 59 deg S : la bande de raccord, et la peninsule Antarctique si GEDTM30 la laisse vide",
            requete: None,
            mesure: Mesure::ListeS3 {
                base: "https://copernicus-dem-30m.s3.amazonaws.com".into(),
                prefixes: rangees_copernicus(60, 65),
                garder: tuile_copernicus,
            },
        },
        Jeu {
            id: "gebco",
            nom: "GEBCO 2026, grille (surface des glaces), GeoTIFF",
            version: "2026",
            dossier: "gebco/2026",
            requis: true,
            licence: "Open Government Licence v3 (selon le CEDA), citation obligatoire",
            page: "https://www.gebco.net/data-products/gridded-bathymetry-data",
            connexion: None,
            remarque: "8 GeoTIFF de 90 deg x 90 deg dans un zip",
            requete: None,
            mesure: Mesure::Ceda {
                dossier: format!("{GEBCO}ice_surface_elevation/geotiff"),
                noms: v(&["gebco_2026_geotiff.zip"]),
            },
        },
        Jeu {
            id: "gebco-sous-glace",
            nom: "GEBCO 2026, roche sous les glaces, GeoTIFF",
            version: "2026",
            dossier: "gebco/2026",
            requis: false,
            licence: "Open Government Licence v3 (selon le CEDA), citation obligatoire",
            page: "https://www.gebco.net/data-products/gridded-bathymetry-data",
            connexion: None,
            remarque: "facultatif : BedMachine donne la roche sous les glaces, en mieux",
            requete: None,
            mesure: Mesure::Ceda {
                dossier: format!("{GEBCO}sub_ice_topography_bathymetry/geotiff"),
                noms: v(&["gebco_2026_sub_ice_topo_geotiff.zip"]),
            },
        },
        Jeu {
            id: "gebco-tid",
            nom: "GEBCO 2026, grille des sources (TID), GeoTIFF",
            version: "2026",
            dossier: "gebco/2026",
            requis: false,
            licence: "Open Government Licence v3 (selon le CEDA), citation obligatoire",
            page: "https://www.gebco.net/data-products/gridded-bathymetry-data",
            connexion: None,
            remarque: "facultatif : dit quelles cases sont mesurees et lesquelles sont interpolees",
            requete: None,
            mesure: Mesure::Ceda {
                dossier: format!("{GEBCO}type_identifier_grid/geotiff"),
                noms: v(&["gebco_2026_tid_geotiff.zip"]),
            },
        },
        Jeu {
            id: "bedmachine-antarctique",
            nom: "BedMachine Antarctica (NSIDC-0756)",
            version: "v4 (fichier V04.1)",
            dossier: "bedmachine/antarctique-v4",
            requis: true,
            licence: "NASA, libre, citation demandee",
            page: "https://nsidc.org/data/nsidc-0756/versions/4",
            connexion: Some("NASA Earthdata (compte gratuit)"),
            remarque: "netCDF-4, 500 m ; taille lue au catalogue CMR",
            requete: None,
            mesure: Mesure::Cmr {
                collection: "C3973022985-NSIDC_CPRD".into(),
                noms: v(&["NSIDC-0756_BedMachineAntarctica_19700101-20191001_V04.1.nc"]),
            },
        },
        Jeu {
            id: "bedmachine-groenland",
            nom: "BedMachine Greenland (IDBMG4)",
            version: "v7",
            dossier: "bedmachine/groenland-v7",
            requis: true,
            licence: "NASA, libre, citation demandee",
            page: "https://nsidc.org/data/idbmg4/versions/7",
            connexion: Some("NASA Earthdata (compte gratuit)"),
            remarque: "netCDF-4, 150 m, tous les calques ; taille lue au catalogue CMR",
            requete: None,
            mesure: Mesure::Cmr { collection: "C4297375414-NSIDC_CPRD".into(), noms: v(&["BedMachineGreenland-v7.nc"]) },
        },
        Jeu {
            id: "bedmachine-groenland-roche",
            nom: "BedMachine Greenland (IDBMG4), roche seule en GeoTIFF",
            version: "v7",
            dossier: "bedmachine/groenland-v7",
            requis: false,
            licence: "NASA, libre, citation demandee",
            page: "https://nsidc.org/data/idbmg4/versions/7",
            connexion: Some("NASA Earthdata (compte gratuit)"),
            remarque: "facultatif : deja dans le netCDF",
            requete: None,
            mesure: Mesure::Cmr { collection: "C4297375414-NSIDC_CPRD".into(), noms: v(&["BedMachineGreenland_bed-v7.tif"]) },
        },
        Jeu {
            id: "egm2008",
            nom: "Geoide EGM2008, grille 2,5 minutes (GeographicLib, 16 bits)",
            version: "egm2008-2_5",
            dossier: "egm2008/2_5",
            requis: true,
            licence: "gouvernement des USA (NGA), domaine public",
            page: "https://geographiclib.sourceforge.io/C++/doc/geoid.html",
            connexion: None,
            remarque: "archive bzip2 ; environ 75 Mo une fois decompressee",
            requete: None,
            mesure: Mesure::SourceForgeRss {
                rss: "https://sourceforge.net/projects/geographiclib/rss?path=/geoids-distrib".into(),
                noms: v(&["egm2008-2_5.tar.bz2"]),
            },
        },
        Jeu {
            id: "worldcover",
            nom: "ESA WorldCover 2021, carte des classes",
            version: "v200",
            dossier: "worldcover/v200-2021",
            requis: true,
            licence: "CC BY 4.0",
            page: "https://esa-worldcover.org/en/data-access",
            connexion: None,
            remarque: "tuiles de 3 deg x 3 deg, seau public esa-worldcover",
            requete: None,
            mesure: Mesure::ListeS3 {
                base: "https://esa-worldcover.s3.eu-central-1.amazonaws.com".into(),
                prefixes: v(&["v200/2021/map/"]),
                garder: tuile_worldcover,
            },
        },
        Jeu {
            id: "hydrolakes",
            nom: "HydroLAKES, polygones (shapefile)",
            version: "v1.0",
            dossier: "hydrolakes/v1.0",
            requis: true,
            licence: "CC BY 4.0",
            page: "https://www.hydrosheds.org/products/hydrolakes",
            connexion: None,
            remarque: "1,4 million de lacs",
            requete: None,
            mesure: Mesure::Head(v(&["https://data.hydrosheds.org/file/hydrolakes/HydroLAKES_polys_v10_shp.zip"])),
        },
        Jeu {
            id: "hydrorivers",
            nom: "HydroRIVERS (shapefile)",
            version: "v1.0",
            dossier: "hydrorivers/v1.0",
            requis: true,
            licence: "licence HydroSHEDS : integree a un produit, jamais redistribuee seule",
            page: "https://www.hydrosheds.org/products/hydrorivers",
            connexion: None,
            remarque: "",
            requete: None,
            mesure: Mesure::Head(v(&["https://data.hydrosheds.org/file/HydroRIVERS/HydroRIVERS_v10_shp.zip"])),
        },
        Jeu {
            id: "koppen-geiger",
            nom: "Koppen-Geiger V3 (Beck et al. 2023), GeoTIFF",
            version: "figshare v2 (janvier 2026)",
            dossier: "koppen-geiger/v3-figshare-v2",
            requis: true,
            licence: "CC BY 4.0 selon la page GloH2O ; champ licence vide sur figshare",
            page: "https://www.gloh2o.org/koppen/",
            connexion: None,
            remarque: "toutes les periodes et tous les scenarios ; on garde 1991-2020 a 1 km",
            requete: None,
            mesure: Mesure::Figshare { article: 21789074, noms: v(&["koppen_geiger_tif.zip"]) },
        },
        Jeu {
            id: "glim",
            nom: "GLiM v1.0, grille a 0,5 deg (Hartmann et Moosdorf 2012)",
            version: "v1.0",
            dossier: "glim/v1.0",
            requis: true,
            licence: "CC BY 3.0",
            page: "https://doi.pangaea.de/10.1594/PANGAEA.788537",
            connexion: None,
            remarque: "",
            requete: None,
            mesure: Mesure::Head(v(&["https://epic.awi.de/31092/1/hartmann-moosdorf_2012.zip"])),
        },
        Jeu {
            id: "crust1",
            nom: "CRUST1.0 (Laske et al. 2013)",
            version: "1.0",
            dossier: "crust1/1.0",
            requis: true,
            licence: "non precisee sur la page",
            page: "https://igppweb.ucsd.edu/~gabi/crust1.html",
            connexion: None,
            remarque: "le modele et ses routines Fortran",
            requete: None,
            mesure: Mesure::Head(v(&["https://igppweb.ucsd.edu/~gabi/crust1/crust1.0.tar.gz"])),
        },
        Jeu {
            id: "crust1-types",
            nom: "CRUST1.0, complement des types de croute",
            version: "1.0",
            dossier: "crust1/1.0",
            requis: false,
            licence: "non precisee sur la page",
            page: "https://igppweb.ucsd.edu/~gabi/crust1.html",
            connexion: None,
            remarque: "facultatif",
            requete: None,
            mesure: Mesure::Head(v(&["https://igppweb.ucsd.edu/~gabi/crust1/crust1.0-addon.tar.gz"])),
        },
        Jeu {
            id: "prem",
            nom: "PREM (Dziewonski et Anderson 1981), table a 1 s",
            version: "EMC EarthScope",
            dossier: "prem/1981",
            requis: true,
            licence: "table scientifique publiee",
            page: "https://ds.iris.edu/ds/products/emc-prem/",
            connexion: None,
            remarque: "IRIS est devenu EarthScope : l'ancienne adresse ds.iris.edu/files repond 403",
            requete: None,
            mesure: Mesure::Head(v(&["https://data.earthscope.org/archive/seismology/products/emc/data/PREM/PREM_1s.csv"])),
        },
        Jeu {
            id: "sommets",
            nom: "Sommets de Wikidata (coordonnees et altitude)",
            version: "requete du jour du telechargement",
            dossier: "sommets/wikidata",
            requis: true,
            licence: "CC0",
            page: "https://query.wikidata.org/",
            connexion: None,
            remarque: "pas de fichier : une requete SPARQL ; 94 126 montagnes (Q8502) ont coordonnees et altitude",
            requete: Some(REQUETE_SOMMETS),
            mesure: Mesure::Aucune,
        },
    ]
}
