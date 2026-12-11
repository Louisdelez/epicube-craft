//! Qui est ami de qui. La liste d'amis appartient au compte, donc au launcher (Epicube Hub), comme
//! sur Steam : elle est la meme dans le launcher et dans le jeu. L'annuaire la demande a Epicube Hub,
//! comme un serveur de jeu interroge Steam : `GET {hub}/api/friends`, avec le jeton du joueur lui-meme
//! dans l'en-tete `Authorization`. C'est le seul usage qu'il fait d'Epicube Hub.
//!
//! Chaque reponse est gardee une demi-minute. Hub injoignable : on ne sait pas, et l'on refuse
//! (pas de partie privee visible, pas de demande ni d'invitation) ; les parties publiques, elles,
//! continuent de marcher.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::compte::{identifiant, Joueur};

/// Un echec se retient moins longtemps qu'une reponse : on reessaie vite.
const ECHEC: Duration = Duration::from_secs(5);
/// Entrees gardees au plus.
const TAILLE: usize = 20_000;

/// Moment de la reponse, et les amis (None : Epicube Hub n'a pas repondu).
type Reponse = (Instant, Option<Arc<HashSet<String>>>);

pub struct Amis {
    hub: String,
    duree: Duration,
    agent: ureq::Agent,
    /// compte -> sa derniere reponse
    cache: Mutex<HashMap<String, Reponse>>,
}

impl Amis {
    pub fn new(hub: &str, duree: Duration) -> Amis {
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(4)).timeout(Duration::from_secs(6)).build();
        Amis { hub: hub.trim().trim_end_matches('/').to_string(), duree, agent, cache: Mutex::default() }
    }

    /// Les amis de ce joueur, selon Epicube Hub ; None s'il n'a pas pu repondre.
    pub async fn de(&self, joueur: &Joueur) -> Option<Arc<HashSet<String>>> {
        {
            let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((quand, amis)) = cache.get(&joueur.id) {
                let duree = if amis.is_some() { self.duree } else { ECHEC };
                if quand.elapsed() < duree {
                    return amis.clone();
                }
            }
        }
        let (agent, url, jeton) = (self.agent.clone(), format!("{}/api/friends", self.hub), joueur.jeton.clone());
        let lu = tokio::task::spawn_blocking(move || -> Option<HashSet<String>> {
            let v: serde_json::Value = agent.get(&url).set("Authorization", &format!("Bearer {jeton}")).call().ok()?.into_json().ok()?;
            Some(v["friends"].as_array()?.iter().filter_map(|f| identifiant(f["id"].as_str()?)).collect())
        })
        .await
        .ok()
        .flatten()
        .map(Arc::new);
        if lu.is_none() {
            tracing::warn!("Epicube Hub n'a pas donné la liste d'amis de {}", joueur.id);
        }
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= TAILLE {
            let duree = self.duree;
            cache.retain(|_, (quand, _)| quand.elapsed() < duree);
            if cache.len() >= TAILLE {
                cache.clear();
            }
        }
        cache.insert(joueur.id.clone(), (Instant::now(), lu.clone()));
        lu
    }
}
