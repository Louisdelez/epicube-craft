//! Bibliotheque de skins : les joueurs y publient l'apparence qu'ils ont dessinee, tout le monde peut
//! la feuilleter et s'en servir. Un skin est une image PNG de 128 × 128 pixels (ou de 64 × 64, l'ancien
//! format, toujours accepte), de 256 Kio au plus.
//!
//! Lire est ouvert a tous ; publier et retirer demandent un compte (le jeton du launcher).
//! Les fiches sont dans `skins.json`, les images dans `skins/<id>.png`, au dossier de donnees.
use std::path::{Path as Chemin, PathBuf};
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::compte::{identifiant, Joueur};
use crate::erreur::{Erreur, Resultat};
use crate::{stockage, Etat};

/// Skins montres par page, skins qu'un compte peut publier, taille d'une image, longueur d'un nom.
const PAR_PAGE: usize = 24;
const PAR_AUTEUR: usize = 30;
pub const OCTETS_MAX: usize = 256 << 10;
const NOM_MAX: usize = 24;

#[derive(Serialize, Deserialize, Clone)]
struct Fiche {
    id: String,
    /// Compte qui l'a publie, et son pseudo (celui de son jeton a sa derniere publication).
    owner: String,
    author: String,
    name: String,
    /// Secondes depuis 1970.
    created: u64,
}

pub struct Skins {
    dossier: PathBuf,
    fiches: Mutex<Vec<Fiche>>,
}

const FICHES: &str = "skins.json";

impl Skins {
    pub fn charger(dossier: &Chemin) -> std::io::Result<Skins> {
        std::fs::create_dir_all(dossier.join("skins"))?;
        Ok(Skins { dossier: dossier.to_path_buf(), fiches: Mutex::new(stockage::lire_json(&dossier.join(FICHES))?) })
    }

    fn image(&self, id: &str) -> PathBuf {
        self.dossier.join("skins").join(format!("{id}.png"))
    }
}

/// Une image PNG de 64 × 64 ou de 128 × 128 : la signature, puis l'en-tete qui dit sa taille.
pub fn est_un_skin(png: &[u8]) -> bool {
    let cote = |k: usize| u32::from_be_bytes([png[k], png[k + 1], png[k + 2], png[k + 3]]);
    png.len() <= OCTETS_MAX
        && png.len() > 33
        && png.starts_with(b"\x89PNG\r\n\x1a\n")
        && &png[12..16] == b"IHDR"
        && cote(16) == cote(20)
        && matches!(cote(16), 64 | 128)
}

/// Un identifiant de skin tel qu'on l'a donne (UUID) : rien d'autre ne touche au disque.
fn id_de_skin(texte: &str) -> Option<String> {
    uuid::Uuid::parse_str(texte.trim()).ok().map(|u| u.to_string())
}

#[derive(Deserialize)]
pub struct Recherche {
    #[serde(default)]
    q: String,
    #[serde(default)]
    page: i64,
    /// Skins par page (24 si l'on ne dit rien, 48 au plus).
    #[serde(default)]
    per: i64,
    /// Un compte : seulement ses skins.
    #[serde(default)]
    mine: Option<String>,
}

/// GET /api/skins?q=...&page=...&per=...&mine=... : les skins publies, les plus recents d'abord.
pub async fn lister(State(etat): State<Arc<Etat>>, Query(s): Query<Recherche>) -> Json<Value> {
    let q = s.q.trim().to_lowercase();
    let page = s.page.clamp(0, 10_000) as usize;
    let par = if s.per <= 0 { PAR_PAGE } else { (s.per as usize).min(48) };
    let mien = s.mine.as_deref().map(|m| identifiant(m).unwrap_or_default());
    let fiches = etat.skins.fiches.lock().unwrap_or_else(|e| e.into_inner());
    let choisis: Vec<&Fiche> =
        fiches.iter().rev().filter(|f| mien.as_ref().is_none_or(|m| &f.owner == m)).filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q) || f.author.to_lowercase().contains(&q)).collect();
    let total = choisis.len();
    let skins: Vec<Value> = choisis.iter().skip(page * par).take(par).map(|f| json!({ "id": f.id, "name": f.name, "author": f.author, "owner": f.owner })).collect();
    Json(json!({ "skins": skins, "pages": total.div_ceil(par).max(1), "total": total }))
}

/// GET /api/skins/{id}/png : l'image.
pub async fn image(State(etat): State<Arc<Etat>>, Path(id): Path<String>) -> Resultat<Response> {
    let absent = || Erreur::introuvable("Ce skin n'existe plus.");
    let id = id_de_skin(&id).ok_or_else(absent)?;
    let png = tokio::fs::read(etat.skins.image(&id)).await.map_err(|_| absent())?;
    Ok(([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], png).into_response())
}

#[derive(Deserialize)]
pub struct Nomme {
    #[serde(default)]
    name: String,
}

/// POST /api/skins?name=... (le corps est l'image PNG) : publie un skin. Reponse : {"id": ...}.
pub async fn publier(State(etat): State<Arc<Etat>>, moi: Joueur, Query(n): Query<Nomme>, corps: Bytes) -> Resultat<Json<Value>> {
    let nom = n.name.trim();
    if nom.is_empty() || nom.chars().count() > NOM_MAX || nom.chars().any(char::is_control) {
        return Err(Erreur::invalide(format!("Un nom de 1 à {NOM_MAX} caractères.")));
    }
    if !est_un_skin(&corps) {
        return Err(Erreur::invalide("Un skin est une image PNG de 128 × 128 pixels (ou de 64 × 64), de 256 Kio au plus."));
    }
    let mut fiches = etat.skins.fiches.lock().unwrap_or_else(|e| e.into_inner());
    if fiches.iter().filter(|f| f.owner == moi.id).count() >= PAR_AUTEUR {
        return Err(Erreur::invalide(format!("Vous avez déjà publié {PAR_AUTEUR} skins : retirez-en un d'abord.")));
    }
    let id = uuid::Uuid::new_v4().to_string();
    stockage::ecrire(&etat.skins.image(&id), &corps)?;
    // Le pseudo a pu changer depuis ses skins precedents : tous prennent le nouveau.
    for f in fiches.iter_mut().filter(|f| f.owner == moi.id) {
        f.author = moi.nom.clone();
    }
    fiches.push(Fiche { id: id.clone(), owner: moi.id.clone(), author: moi.nom.clone(), name: nom.to_string(), created: shared::account::now() });
    if let Err(e) = stockage::ecrire_json(&etat.skins.dossier.join(FICHES), &*fiches) {
        fiches.pop();
        let _ = std::fs::remove_file(etat.skins.image(&id));
        return Err(e.into());
    }
    Ok(Json(json!({ "id": id })))
}

/// DELETE /api/skins/{id} : retire un de ses skins.
pub async fn retirer(State(etat): State<Arc<Etat>>, moi: Joueur, Path(id): Path<String>) -> Resultat<Json<Value>> {
    let absent = || Erreur::introuvable("Ce skin n'est pas à vous, ou n'existe plus.");
    let id = id_de_skin(&id).ok_or_else(absent)?;
    let mut fiches = etat.skins.fiches.lock().unwrap_or_else(|e| e.into_inner());
    let rang = fiches.iter().position(|f| f.id == id && f.owner == moi.id).ok_or_else(absent)?;
    let fiche = fiches.remove(rang);
    if let Err(e) = stockage::ecrire_json(&etat.skins.dossier.join(FICHES), &*fiches) {
        fiches.insert(rang, fiche);
        return Err(e.into());
    }
    let _ = std::fs::remove_file(etat.skins.image(&id));
    Ok(Json(json!({ "ok": true })))
}

/// GET /api/skins/me : le compte qui demande (pour reconnaitre ses propres skins dans la liste).
pub async fn moi(moi: Joueur) -> Json<Value> {
    Json(json!({ "id": moi.id }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(cote: u32) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(cote.to_be_bytes());
        png.extend(cote.to_be_bytes());
        png.extend([8, 6, 0, 0, 0, 0, 0, 0, 0, 0]);
        png
    }

    #[test]
    fn seuls_les_png_de_64_ou_128_sont_des_skins() {
        assert!(est_un_skin(&png(64)));
        assert!(est_un_skin(&png(128)));
        assert!(!est_un_skin(&png(32)));
        let mut large = png(64);
        large[19] = 128;
        assert!(!est_un_skin(&large), "128 de large sur 64 de haut");
        assert!(!est_un_skin(b"pas une image"));
        let mut enorme = png(128);
        enorme.resize(OCTETS_MAX + 1, 0);
        assert!(!est_un_skin(&enorme));
    }
}
