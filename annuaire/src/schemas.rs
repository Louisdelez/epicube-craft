//! La bibliotheque mondiale de schemas : une seule pour tout le jeu, la meme pour chaque joueur, ou qu'il joue. Un schema n'est pas
//! l'objet : c'est de quoi le refaire (ses cubes, ses etapes, ses matieres). Chacun peut publier, demander de l'aide, commenter,
//! aimer et ameliorer (docs/plan-ateliers.md).
//!
//! Lire est ouvert a tous ; le reste demande un compte (le jeton du launcher). Un schema tient dans deux fichiers du dossier de
//! donnees : `schemas/<numero>.json` (sa fiche et ce qu'on en dit) et `schemas/<numero>.ouvrage` (ses cubes). Ceux du jeu lui-meme
//! (`shared::departs`) n'ont que le premier, et seulement si l'on en a dit quelque chose.
//!
//! Tout ce que les joueurs envoient est relu ici par le meme code que dans le jeu. Un schema que cinq comptes signalent se cache en
//! attendant qu'un moderateur le relise.
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path as Chemin, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::ateliers::{self as at, Detail, Fiche, Page, Propos, A_NOUS, CATEGORIES, GENRES, PROPOS, RAYONS, RAYON_SIGNALES};
use shared::science::informatique::masque::nu;
use shared::science::ouvrage::{Ouvrage, OCTETS_MAX};

use crate::compte::{Joueur, PeutEtreJoueur};
use crate::erreur::{Erreur, Resultat};
use crate::{stockage, Etat};

const PAR_PAGE: usize = 60;
/// Schemas par compte, et en tout ; ce que l'on garde de propos sous chacun.
const PAR_AUTEUR: usize = 200;
const CAPACITE: usize = 200_000;
const PROPOS_GARDES: usize = 500;
const NOM_MAX: usize = 40;
const RAISON_MAX: usize = 200;
/// Tant de comptes differents le signalent : il se cache. Un propos, un peu plus vite.
const CACHE_A: usize = 5;
const PROPOS_CACHE_A: usize = 3;
/// Taille du corps d'une publication : l'ouvrage en base64, et le texte.
pub const CORPS_MAX: usize = OCTETS_MAX * 4 / 3 + (16 << 10);

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Dit {
    #[serde(flatten)]
    propos: Propos,
    compte: String,
    /// Les comptes qui l'ont signale.
    signalent: BTreeSet<String>,
}
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Garde {
    fiche: Fiche,
    /// Le compte de l'auteur ; vide pour ceux du jeu.
    compte: String,
    aiment: BTreeSet<String>,
    montes: BTreeSet<String>,
    propos: Vec<Dit>,
    /// Le numero du prochain propos.
    suite: u32,
    /// Qui l'a signale, et pourquoi.
    signalent: BTreeMap<String, String>,
}

impl Garde {
    /// La fiche, telle que la voit ce compte.
    fn pour(&self, compte: Option<&str>, moderateur: bool) -> Fiche {
        let moi = |c: &str| compte.is_some_and(|m| m == c);
        Fiche {
            aiment: self.aiment.len() as u32,
            montages: self.montes.len() as u32,
            propos: self.propos.iter().filter(|p| p.signalent.len() < PROPOS_CACHE_A).count() as u32,
            dernier: self.propos.iter().filter(|p| p.compte != self.compte).map(|p| p.propos.quand).max().unwrap_or(0),
            mien: moi(&self.compte),
            jaime: compte.is_some_and(|c| self.aiment.contains(c)),
            cache: self.cache(),
            signalements: if moderateur { self.signalent.values().cloned().chain(self.propos.iter().filter(|p| !p.signalent.is_empty()).map(|p| format!("« {} »", p.propos.texte))).collect() } else { Vec::new() },
            ..self.fiche.clone()
        }
    }
    fn cache(&self) -> bool {
        self.signalent.len() >= CACHE_A
    }
    fn signale(&self) -> bool {
        !self.signalent.is_empty() || self.propos.iter().any(|p| !p.signalent.is_empty())
    }
    /// Ce compte peut-il le voir ?
    fn visible(&self, compte: Option<&str>, moderateur: bool) -> bool {
        !self.cache() || moderateur || compte.is_some_and(|c| c == self.compte)
    }
}

/// Ce que chaque compte a fait dernierement : personne ne remplit la bibliotheque a la machine.
#[derive(Default)]
struct Cadence(HashMap<(String, u8), VecDeque<Instant>>);
impl Cadence {
    fn va(&mut self, compte: &str, quoi: u8, n: usize, duree: Duration) -> Resultat<()> {
        if self.0.len() > 10_000 {
            self.0.retain(|_, l| l.back().is_some_and(|t| t.elapsed() < Duration::from_secs(3600)));
        }
        let l = self.0.entry((compte.to_string(), quoi)).or_default();
        while l.front().is_some_and(|t| t.elapsed() > duree) {
            l.pop_front();
        }
        if l.len() >= n {
            return Err(Erreur::trop_vite("Trop d'un coup : patiente un peu."));
        }
        l.push_back(Instant::now());
        Ok(())
    }
}
const PUBLIER: u8 = 0;
const DIRE: u8 = 1;
const GESTE: u8 = 2;

#[derive(Default)]
struct Rayonnage {
    l: BTreeMap<u32, Garde>,
    cadence: Cadence,
    /// Le plus grand numero jamais donne : un schema retire ne laisse pas le sien a un autre.
    dernier: u32,
}

pub struct Schemas {
    dossier: PathBuf,
    moderateurs: BTreeSet<String>,
    r: Mutex<Rayonnage>,
}

const NUMERO: &str = "dernier.json";

impl Schemas {
    pub fn charger(donnees: &Chemin, moderateurs: &[String]) -> std::io::Result<Schemas> {
        let dossier = donnees.join("schemas");
        std::fs::create_dir_all(&dossier)?;
        let mut l: BTreeMap<u32, Garde> = BTreeMap::new();
        for (k, d) in shared::departs::departs().into_iter().enumerate() {
            let id = k as u32 + 1;
            l.insert(id, Garde { fiche: Fiche { id, version: 1, auteur: "EpicubeCraft".into(), quand: shared::departs::DEPART, categorie: d.categorie, description: d.description.into(), ..at::fiche(&d.ouvrage) }, ..Default::default() });
        }
        for f in std::fs::read_dir(&dossier)? {
            let f = f?.path();
            let Some(id) = f.file_stem().and_then(|n| n.to_str()?.parse::<u32>().ok()).filter(|_| f.extension().is_some_and(|e| e == "json")) else { continue };
            let g: Garde = stockage::lire_json(&f)?;
            if id > A_NOUS {
                l.insert(id, g);
            } else if let Some(x) = l.get_mut(&id).filter(|x| x.fiche.nom == g.fiche.nom) {
                // Un des notres : sa fiche est celle du jeu, on n'a garde que ce qu'on en dit.
                *x = Garde { fiche: x.fiche.clone(), ..g };
            }
        }
        let dernier = stockage::lire_json::<u32>(&dossier.join(NUMERO))?.max(l.keys().next_back().copied().unwrap_or(0)).max(A_NOUS);
        tracing::info!("bibliothèque de schémas : {} schémas", l.len());
        Ok(Schemas { dossier, moderateurs: moderateurs.iter().cloned().collect(), r: Mutex::new(Rayonnage { l, cadence: Cadence::default(), dernier }) })
    }
    fn tenir(&self) -> MutexGuard<'_, Rayonnage> {
        self.r.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn moderateur(&self, compte: Option<&str>) -> bool {
        compte.is_some_and(|c| self.moderateurs.contains(c))
    }
    fn fichier(&self, id: u32, e: &str) -> PathBuf {
        self.dossier.join(format!("{id}.{e}"))
    }
    /// Change un schema, sur le disque d'abord : si l'ecriture echoue, rien n'a change.
    fn changer(&self, r: &mut Rayonnage, id: u32, f: impl FnOnce(&mut Garde)) -> Resultat<()> {
        let mut g = r.l.get(&id).ok_or_else(absent)?.clone();
        f(&mut g);
        stockage::ecrire_json(&self.fichier(id, "json"), &g)?;
        r.l.insert(id, g);
        Ok(())
    }
}

fn absent() -> Erreur {
    Erreur::introuvable("Ce schéma n'existe plus.")
}
/// Un texte de joueur : pas de caractere de controle, pas trop long.
fn propre(t: &str, max: usize) -> String {
    t.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect()
}
fn chercher(t: &str) -> String {
    nu(&t.to_lowercase())
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Recherche {
    q: String,
    /// Tout, « a l'aide », les siens, ceux que l'on aime, puis les categories, puis les signales.
    rayon: usize,
    /// Les plus recents, les plus aimes, les plus montes, par nom.
    tri: u8,
    page: usize,
    par: usize,
}

/// GET /api/schemas?q=&rayon=&tri=&page=&par= : une page de la bibliotheque, et combien il y en a dans chaque rayon.
pub async fn lister(State(etat): State<Arc<Etat>>, PeutEtreJoueur(moi): PeutEtreJoueur, Query(s): Query<Recherche>) -> Json<Page> {
    let moi = moi.as_ref().map(|m| m.id.as_str());
    let moderateur = etat.schemas.moderateur(moi);
    let q = chercher(&s.q.chars().take(60).collect::<String>());
    let r = etat.schemas.tenir();
    let mut comptes = vec![0; RAYON_SIGNALES + 1];
    let mut choisis: Vec<&Garde> = Vec::new();
    for g in r.l.values().filter(|g| g.visible(moi, moderateur)) {
        let dans = |k: usize| match k {
            0 => true,
            1 => g.fiche.genre == 1,
            2 => moi.is_some_and(|m| m == g.compte),
            3 => moi.is_some_and(|m| g.aiment.contains(m)),
            RAYON_SIGNALES => moderateur && g.signale(),
            k => g.fiche.categorie as usize + RAYONS == k,
        };
        comptes.iter_mut().enumerate().filter(|(k, _)| dans(*k)).for_each(|(_, n)| *n += 1);
        if dans(s.rayon) && (q.is_empty() || [&g.fiche.nom, &g.fiche.auteur, &g.fiche.description].iter().any(|t| chercher(t).contains(&q))) {
            choisis.push(g);
        }
    }
    let f = |g: &Garde| (g.fiche.quand, g.fiche.id);
    match s.tri {
        1 => choisis.sort_by_key(|g| std::cmp::Reverse((g.aiment.len(), f(g)))),
        2 => choisis.sort_by_key(|g| std::cmp::Reverse((g.montes.len(), f(g)))),
        3 => choisis.sort_by_cached_key(|g| (chercher(&g.fiche.nom), g.fiche.id)),
        _ => choisis.sort_by_key(|g| std::cmp::Reverse(f(g))),
    }
    let par = if s.par == 0 { PAR_PAGE } else { s.par.min(PAR_PAGE) };
    let total = choisis.len();
    let fiches = choisis.into_iter().skip(s.page.min(100_000) * par).take(par).map(|g| g.pour(moi, moderateur)).collect();
    Json(Page { fiches, total, comptes, moderateur })
}

/// GET /api/schemas/{id} : un schema, ce qu'on en dit, et ses autres versions.
pub async fn lire(State(etat): State<Arc<Etat>>, PeutEtreJoueur(moi): PeutEtreJoueur, Path(id): Path<u32>) -> Resultat<Json<Detail>> {
    let moi = moi.as_ref().map(|m| m.id.as_str());
    let moderateur = etat.schemas.moderateur(moi);
    let r = etat.schemas.tenir();
    let g = r.l.get(&id).filter(|g| g.visible(moi, moderateur)).ok_or_else(absent)?;
    let propos = g.propos.iter().filter(|p| moderateur || p.signalent.len() < PROPOS_CACHE_A).map(|p| Propos { mien: moi.is_some_and(|m| m == p.compte), ..p.propos.clone() }).collect();
    let versions = r.l.values().filter(|x| x.fiche.id != id && (x.fiche.de == Some(id) || g.fiche.de == Some(x.fiche.id)) && x.visible(moi, moderateur)).take(40).map(|x| x.pour(moi, moderateur)).collect();
    Ok(Json(Detail { fiche: g.pour(moi, moderateur), propos, versions }))
}

/// GET /api/schemas/{id}/ouvrage : ses cubes (`Ouvrage::ecrire`). Ceux du jeu sont deja dans le jeu.
pub async fn ouvrage(State(etat): State<Arc<Etat>>, PeutEtreJoueur(moi): PeutEtreJoueur, Path(id): Path<u32>) -> Resultat<Response> {
    let moi = moi.as_ref().map(|m| m.id.as_str());
    if !etat.schemas.tenir().l.get(&id).is_some_and(|g| g.visible(moi, etat.schemas.moderateur(moi))) {
        return Err(absent());
    }
    let o = tokio::fs::read(etat.schemas.fichier(id, "ouvrage")).await.map_err(|_| absent())?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], o).into_response())
}

#[derive(Deserialize)]
pub struct Publication {
    /// `Ouvrage::ecrire`, en base64url.
    ouvrage: String,
    #[serde(default)]
    genre: u8,
    #[serde(default)]
    categorie: u8,
    #[serde(default)]
    description: String,
    #[serde(default)]
    de: Option<u32>,
}

/// POST /api/schemas : publie un schema. Le meme nom, du meme auteur : c'est sa nouvelle version, et ce qu'on en a dit reste.
pub async fn publier(State(etat): State<Arc<Etat>>, moi: Joueur, Json(p): Json<Publication>) -> Resultat<Json<Value>> {
    etat.schemas.tenir().cadence.va(&moi.id, PUBLIER, 20, Duration::from_secs(3600))?;
    let octets = shared::account::en_octets(&p.ouvrage).unwrap_or_default();
    // Le relire, le mesurer : du calcul, loin des autres demandes.
    let lu = tokio::task::spawn_blocking(move || {
        let mut o = Ouvrage::lire(&octets)?;
        o.nom = propre(&o.nom, NOM_MAX);
        o.ranger();
        Some((at::fiche(&o), o.ecrire()))
    })
    .await
    .map_err(|e| Erreur::Interne(e.to_string()))?;
    let (fiche, octets) = lu.ok_or_else(|| Erreur::invalide("Ce schéma ne se lit pas : ton jeu est peut-être plus ancien ou plus récent que la bibliothèque."))?;
    if fiche.cubes == 0 || fiche.nom.is_empty() {
        return Err(Erreur::invalide("Donne-lui un nom et au moins un cube."));
    }
    let s = &etat.schemas;
    let mut r = s.tenir();
    let vieux = r.l.values().find(|g| g.compte == moi.id && g.fiche.nom == fiche.nom).map(|g| g.fiche.id);
    if vieux.is_none() && (r.l.values().filter(|g| g.compte == moi.id).count() >= PAR_AUTEUR || r.l.len() >= CAPACITE) {
        return Err(Erreur::invalide(format!("Tu as déjà publié {PAR_AUTEUR} schémas : retires-en un d'abord.")));
    }
    let id = match vieux {
        Some(id) => id,
        None => {
            stockage::ecrire_json(&s.dossier.join(NUMERO), &(r.dernier + 1))?;
            r.dernier += 1;
            r.dernier
        }
    };
    let mut g = vieux.and_then(|id| r.l.get(&id).cloned()).unwrap_or_default();
    let de = p.de.filter(|k| *k != id && r.l.contains_key(k)).or(g.fiche.de);
    g.compte = moi.id.clone();
    g.fiche = Fiche {
        id,
        version: g.fiche.version + 1,
        auteur: moi.nom.clone(),
        quand: shared::account::now(),
        genre: p.genre.min(GENRES.len() as u8 - 1),
        categorie: p.categorie.min(CATEGORIES.len() as u8 - 1),
        description: propre(&p.description, at::DESCRIPTION_MAX),
        de,
        ..fiche
    };
    stockage::ecrire(&s.fichier(id, "ouvrage"), &octets)?;
    stockage::ecrire_json(&s.fichier(id, "json"), &g)?;
    r.l.insert(id, g);
    Ok(Json(json!({ "id": id })))
}

/// DELETE /api/schemas/{id} : son auteur le retire (ou un moderateur).
pub async fn retirer(State(etat): State<Arc<Etat>>, moi: Joueur, Path(id): Path<u32>) -> Resultat<Json<Value>> {
    let s = &etat.schemas;
    let mut r = s.tenir();
    let g = r.l.get(&id).filter(|_| id > A_NOUS).ok_or_else(absent)?;
    if g.compte != moi.id && !s.moderateur(Some(&moi.id)) {
        return Err(Erreur::interdit("Ce schéma n'est pas à toi."));
    }
    std::fs::remove_file(s.fichier(id, "json"))?;
    let _ = std::fs::remove_file(s.fichier(id, "ouvrage"));
    r.l.remove(&id);
    Ok(Json(json!({ "ok": true })))
}

/// Ce que l'on change a un schema.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Geste {
    aime: bool,
    genre: u8,
    texte: String,
    raison: String,
    /// Le propos dont on parle.
    n: Option<u32>,
}

/// POST /api/schemas/{id}/{geste} : aimer, monter, marquer, dire, taire, signaler, blanchir.
pub async fn agir(State(etat): State<Arc<Etat>>, moi: Joueur, Path((id, geste)): Path<(u32, String)>, Json(d): Json<Geste>) -> Resultat<Json<Value>> {
    let s = &etat.schemas;
    let moderateur = s.moderateur(Some(&moi.id));
    let mut r = s.tenir();
    let g = r.l.get(&id).filter(|g| g.visible(Some(&moi.id), moderateur)).ok_or_else(absent)?;
    let a_moi = g.compte == moi.id;
    // Le propos dont on parle : est-ce le sien ?
    let dit = g.propos.iter().find(|p| Some(p.propos.n) == d.n).map(|p| p.compte == moi.id);
    let interdit = || Erreur::interdit("Ce schéma n'est pas à toi.");
    let compte = moi.id.clone();
    match geste.as_str() {
        "dire" => r.cadence.va(&compte, DIRE, 10, Duration::from_secs(60))?,
        _ => r.cadence.va(&compte, GESTE, 60, Duration::from_secs(60))?,
    }
    match geste.as_str() {
        "aimer" => s.changer(&mut r, id, |g| { if d.aime { g.aiment.insert(compte); } else { g.aiment.remove(&compte); } })?,
        // Son auteur l'a deja monte.
        "monter" if a_moi => {}
        "monter" => s.changer(&mut r, id, |g| { g.montes.insert(compte); })?,
        "marquer" if !a_moi => return Err(interdit()),
        "marquer" => s.changer(&mut r, id, |g| g.fiche.genre = d.genre.min(GENRES.len() as u8 - 1))?,
        "dire" => {
            let texte = propre(&d.texte, at::PROPOS_MAX);
            if texte.is_empty() {
                return Err(Erreur::invalide("Il n'y a rien d'écrit."));
            }
            s.changer(&mut r, id, |g| {
                g.suite += 1;
                g.propos.push(Dit { propos: Propos { n: g.suite, auteur: moi.nom.clone(), quand: shared::account::now(), genre: d.genre.min(PROPOS.len() as u8 - 1), texte, mien: false }, compte, signalent: BTreeSet::new() });
                // Les plus vieux s'effacent.
                let trop = g.propos.len().saturating_sub(PROPOS_GARDES);
                g.propos.drain(..trop);
            })?
        }
        "taire" => {
            let a_lui = dit.ok_or_else(|| Erreur::introuvable("Ce message n'existe plus."))?;
            if !a_lui && !a_moi && !moderateur {
                return Err(Erreur::interdit("Ce message n'est pas à toi."));
            }
            s.changer(&mut r, id, |g| g.propos.retain(|p| Some(p.propos.n) != d.n))?
        }
        "signaler" => match d.n {
            // Les notres et les siens ne se signalent pas.
            None if a_moi || id <= A_NOUS => {}
            None => s.changer(&mut r, id, |g| { g.signalent.insert(compte, propre(&d.raison, RAISON_MAX)); })?,
            Some(n) => s.changer(&mut r, id, |g| g.propos.iter_mut().filter(|p| p.propos.n == n && p.compte != compte).for_each(|p| { p.signalent.insert(compte.clone()); }))?,
        },
        "blanchir" if !moderateur => return Err(Erreur::interdit("Seul un modérateur peut le faire.")),
        "blanchir" => s.changer(&mut r, id, |g| {
            g.signalent.clear();
            g.propos.iter_mut().for_each(|p| p.signalent.clear());
        })?,
        _ => return Err(Erreur::introuvable("Rien de ce nom.")),
    }
    Ok(Json(json!({ "ok": true })))
}
