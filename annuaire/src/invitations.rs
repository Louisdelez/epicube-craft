//! Entrer dans une partie privee, comme dans Fortnite : la voir ne suffit pas. Un ami de l'hote
//! demande a rejoindre, et l'hote accepte ou refuse ; ou bien l'hote invite un ami, qui accepte ou
//! refuse. Personne d'autre n'entre. Une partie publique se rejoint directement, sans demande (on
//! peut tout de meme y inviter un ami).
//!
//! Une reponse positive admet le compte dans la partie : son serveur l'apprend par le champ
//! `allowed` de la reponse a ses nouvelles, et le joueur trouve l'adresse ou se connecter dans
//! `accepted` de sa boite de reception, que le jeu relit toutes les quelques secondes.
//!
//! Tout vit en memoire, rattache a la partie : quand elle quitte l'annuaire, ses demandes, ses
//! invitations et ses admis s'en vont avec elle. Sans reponse, une demande tombe au bout de 5 minutes.
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::compte::{identifiant, Joueur};
use crate::erreur::{Erreur, Resultat};
use crate::parties::Interne;
use crate::Etat;

/// Demandes et invitations qu'un compte peut envoyer par minute, et en attente a la fois.
const PAR_MINUTE: usize = 10;
const EN_ATTENTE: usize = 20;
/// Demandes et invitations en attente pour une meme partie.
const PAR_PARTIE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sorte {
    /// L'hote invite un ami.
    Invitation,
    /// Un ami de l'hote demande a entrer.
    Demande,
}

impl Sorte {
    fn nom(self) -> &'static str {
        match self {
            Sorte::Invitation => "invitation",
            Sorte::Demande => "request",
        }
    }
}

pub struct Ticket {
    pub sorte: Sorte,
    /// Identifiant de la partie dans l'annuaire.
    pub partie: String,
    /// Compte de l'hote, et compte de l'invite ou de celui qui demande (« l'invite » dans les deux cas).
    pub hote: String,
    pub invite: String,
    /// Pseudo de celui qui demande, lu dans son jeton.
    pub invite_nom: String,
    cree: Instant,
    /// Moment de la reponse positive ; None : en attente.
    accepte: Option<Instant>,
}

impl Ticket {
    /// En attente depuis moins que le delai, ou accepte depuis moins que le delai (il reste alors
    /// dans `accepted` le temps que le jeu le voie ; l'admission, elle, dure autant que la partie).
    pub fn vivant(&self, delai: Duration) -> bool {
        self.accepte.unwrap_or(self.cree).elapsed() < delai
    }

    fn reste(&self, delai: Duration) -> u64 {
        delai.saturating_sub(self.accepte.unwrap_or(self.cree).elapsed()).as_secs()
    }
}

/// Une demande de plus pour ce compte, s'il n'en envoie pas trop.
fn compter(d: &mut Interne, qui: &str) -> Resultat<()> {
    let en_attente = d.tickets.values().filter(|t| t.accepte.is_none() && ((t.sorte == Sorte::Demande && t.invite == qui) || (t.sorte == Sorte::Invitation && t.hote == qui))).count();
    let recents = d.envois.entry(qui.to_string()).or_default();
    if recents.len() >= PAR_MINUTE || en_attente >= EN_ATTENTE {
        return Err(Erreur::trop_vite("Trop de demandes d'un coup : patientez un instant."));
    }
    recents.push_back(Instant::now());
    Ok(())
}

/// Le ticket deja ouvert pour ce joueur dans cette partie (en attente ou accepte), s'il y en a un.
fn existant(d: &Interne, partie: &str, invite: &str) -> Option<String> {
    d.tickets.iter().find(|(_, t)| t.partie == partie && t.invite == invite).map(|(id, _)| id.clone())
}

fn nouveau(d: &mut Interne, sorte: Sorte, partie: &str, hote: &str, invite: &str, invite_nom: &str, accepte: bool) -> Resultat<String> {
    if d.tickets.values().filter(|t| t.partie == partie && t.accepte.is_none()).count() >= PAR_PARTIE {
        return Err(Erreur::trop_vite("Cette partie a trop de demandes en attente."));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let maintenant = Instant::now();
    let ticket = Ticket { sorte, partie: partie.into(), hote: hote.into(), invite: invite.into(), invite_nom: invite_nom.into(), cree: maintenant, accepte: accepte.then_some(maintenant) };
    d.tickets.insert(id.clone(), ticket);
    Ok(id)
}

fn hub_muet() -> Erreur {
    Erreur::Indisponible("Epicube Hub ne répond pas : impossible de vérifier vos amis.".into())
}

fn inconnue() -> Erreur {
    Erreur::introuvable("Partie inconnue de l'annuaire.")
}

#[derive(Deserialize)]
pub struct Inviter {
    /// Compte de l'ami invite.
    to: String,
    /// Identifiant de la partie dans l'annuaire.
    server: String,
}

/// POST /api/parties/invitations {"to": compte, "server": partie} : l'hote invite un ami.
pub async fn inviter(State(etat): State<Arc<Etat>>, moi: Joueur, Json(corps): Json<Inviter>) -> Resultat<Json<Value>> {
    let ami = identifiant(&corps.to).ok_or_else(|| Erreur::invalide("Identifiant de compte invalide."))?;
    {
        let d = etat.annuaire.ouvrir();
        let p = d.parties.get(&corps.server).ok_or_else(inconnue)?;
        if p.proprio.as_deref() != Some(moi.id.as_str()) {
            return Err(Erreur::interdit("Seul l'hôte invite dans sa partie."));
        }
    }
    if ami == moi.id {
        return Err(Erreur::invalide("C'est vous."));
    }
    let amis = etat.amis.de(&moi).await.ok_or_else(hub_muet)?;
    if !amis.contains(&ami) {
        return Err(Erreur::interdit("On n'invite que ses amis."));
    }
    let mut d = etat.annuaire.ouvrir();
    if !d.parties.contains_key(&corps.server) {
        return Err(inconnue());
    }
    if let Some(id) = existant(&d, &corps.server, &ami) {
        return Ok(Json(json!({ "id": id })));
    }
    compter(&mut d, &moi.id)?;
    let id = nouveau(&mut d, Sorte::Invitation, &corps.server, &moi.id, &ami, "", false)?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct Demander {
    server: String,
}

/// POST /api/parties/requests {"server": partie} : un ami de l'hote demande a entrer dans sa partie privee.
pub async fn demander(State(etat): State<Arc<Etat>>, moi: Joueur, Json(corps): Json<Demander>) -> Resultat<Json<Value>> {
    let hote = {
        let d = etat.annuaire.ouvrir();
        let p = d.parties.get(&corps.server).ok_or_else(inconnue)?;
        if !p.info.private {
            return Err(Erreur::invalide("Partie publique : rejoignez-la directement."));
        }
        let hote = p.proprio.clone().ok_or_else(|| Erreur::interdit("Seuls les amis de l'hôte peuvent demander à entrer."))?;
        if hote == moi.id {
            return Err(Erreur::invalide("C'est votre partie."));
        }
        hote
    };
    let amis = etat.amis.de(&moi).await.ok_or_else(hub_muet)?;
    if !amis.contains(&hote) {
        return Err(Erreur::interdit("Seuls les amis de l'hôte peuvent demander à entrer."));
    }
    let mut d = etat.annuaire.ouvrir();
    let deja_admis = d.parties.get(&corps.server).ok_or_else(inconnue)?.admis.contains(&moi.id);
    if let Some(id) = existant(&d, &corps.server, &moi.id) {
        return Ok(Json(json!({ "id": id })));
    }
    compter(&mut d, &moi.id)?;
    // Deja admis (sa reponse a quitte la boite de reception) : il retrouve l'adresse dans `accepted`.
    let id = nouveau(&mut d, Sorte::Demande, &corps.server, &hote, &moi.id, &moi.nom, deja_admis)?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct Reponse {
    accept: bool,
}

/// Repond a un ticket en attente : `qui` doit etre celui a qui il s'adresse.
fn repondre(etat: &Etat, id: &str, sorte: Sorte, qui: &str, oui: bool) -> Resultat<Json<Value>> {
    let mut d = etat.annuaire.ouvrir();
    let a_moi = d.tickets.get(id).is_some_and(|t| {
        t.sorte == sorte
            && t.accepte.is_none()
            && match sorte {
                Sorte::Invitation => t.invite == qui,
                Sorte::Demande => t.hote == qui,
            }
    });
    if !a_moi {
        return Err(Erreur::introuvable(match sorte {
            Sorte::Invitation => "Cette invitation n'existe plus.",
            Sorte::Demande => "Cette demande n'existe plus.",
        }));
    }
    if oui {
        let Interne { parties, tickets, .. } = &mut *d;
        if let Some(t) = tickets.get_mut(id) {
            t.accepte = Some(Instant::now());
            if let Some(p) = parties.get_mut(&t.partie) {
                p.admis.insert(t.invite.clone());
            }
        }
    } else {
        d.tickets.remove(id);
    }
    Ok(Json(json!({ "ok": true })))
}

/// POST /api/parties/invitations/{id}/answer {"accept": bool} : l'invite repond.
pub async fn repondre_invitation(State(etat): State<Arc<Etat>>, moi: Joueur, Path(id): Path<String>, Json(r): Json<Reponse>) -> Resultat<Json<Value>> {
    repondre(&etat, &id, Sorte::Invitation, &moi.id, r.accept)
}

/// POST /api/parties/requests/{id}/answer {"accept": bool} : l'hote repond.
pub async fn repondre_demande(State(etat): State<Arc<Etat>>, moi: Joueur, Path(id): Path<String>, Json(r): Json<Reponse>) -> Resultat<Json<Value>> {
    repondre(&etat, &id, Sorte::Demande, &moi.id, r.accept)
}

/// GET /api/parties/inbox : invitations recues, demandes recues pour ses parties (en attente), et
/// ce qui a ete accepte pour soi, avec l'adresse ou se connecter.
pub async fn boite(State(etat): State<Arc<Etat>>, moi: Joueur) -> Json<Value> {
    let d = etat.annuaire.ouvrir();
    let delai = etat.annuaire.expiration_tickets;
    let mut tickets: Vec<(&String, &Ticket)> = d.tickets.iter().collect();
    tickets.sort_by_key(|(_, t)| t.cree);
    let (mut invitations, mut demandes, mut acceptes) = (Vec::new(), Vec::new(), Vec::new());
    for (id, t) in tickets {
        let Some(p) = d.parties.get(&t.partie) else { continue };
        let i = &p.info;
        match (t.accepte, t.sorte) {
            (None, Sorte::Invitation) if t.invite == moi.id => invitations.push(json!({
                "id": id, "server": t.partie, "host": t.hote, "host_name": i.host_name,
                "name": i.name, "mode": i.mode, "mode_name": i.mode_name, "private": i.private,
                "players": i.players, "max_players": i.max_players, "expires_in": t.reste(delai),
            })),
            (None, Sorte::Demande) if t.hote == moi.id => demandes.push(json!({
                "id": id, "server": t.partie, "name": i.name,
                "from": t.invite, "username": t.invite_nom, "expires_in": t.reste(delai),
            })),
            (Some(_), sorte) if t.invite == moi.id => acceptes.push(json!({
                "id": id, "kind": sorte.nom(), "server": t.partie, "name": i.name, "mode": i.mode,
                "mode_name": i.mode_name, "host": t.hote, "host_name": i.host_name,
                "address": p.adresse(), "expires_in": t.reste(delai),
            })),
            _ => {}
        }
    }
    Json(json!({ "invitations": invitations, "requests": demandes, "accepted": acceptes }))
}
