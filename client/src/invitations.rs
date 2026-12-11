//! Les parties privees, comme sur Fortnite : un ami demande a rejoindre la partie de l'hote, ou l'hote
//! l'invite ; l'autre accepte ou refuse. Tout passe par l'annuaire d'Epicube Craft, relu toutes les
//! quelques secondes ; une demande ou une invitation acceptee y laisse l'adresse de la partie, et le jeu
//! y entre tout seul.
use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use crate::plat::{Fail, Req};
use web_time::{Duration, Instant};

/// Une invitation recue : la partie d'un ami.
#[derive(Clone, Debug, PartialEq)]
pub struct Invitation {
    pub id: String,
    pub host_name: String,
    pub name: String,
    pub mode_name: String,
    pub players: u32,
    pub max_players: u32,
}

/// Un ami qui demande a rejoindre notre partie.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: String,
    pub username: String,
}

/// Une demande ou une invitation acceptee : on peut entrer.
#[derive(Clone, Debug, PartialEq)]
pub struct Accepted {
    pub id: String,
    pub address: String,
    pub host_name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inbox {
    pub invitations: Vec<Invitation>,
    pub requests: Vec<Request>,
    pub accepted: Vec<Accepted>,
}

/// Lit la reponse de l'annuaire.
pub fn parse(v: &serde_json::Value) -> Inbox {
    let text = |o: &serde_json::Value, k: &str| o[k].as_str().unwrap_or_default().to_string();
    let each = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    Inbox {
        invitations: each("invitations")
            .iter()
            .map(|o| Invitation {
                id: text(o, "id"),
                host_name: text(o, "host_name"),
                name: text(o, "name"),
                mode_name: text(o, "mode_name"),
                players: o["players"].as_u64().unwrap_or(0) as u32,
                max_players: o["max_players"].as_u64().unwrap_or(0) as u32,
            })
            .collect(),
        requests: each("requests").iter().map(|o| Request { id: text(o, "id"), username: text(o, "username") }).collect(),
        accepted: each("accepted")
            .iter()
            .map(|o| Accepted { id: text(o, "id"), address: text(o, "address"), host_name: text(o, "host_name") })
            .filter(|a| !a.address.is_empty())
            .collect(),
    }
}

enum Reply {
    Inbox(Inbox),
    Done(Result<String, String>),
}

/// Combien de temps on laisse a la partie pour apprendre qu'on est admis, avant d'y entrer.
const SETTLE: Duration = Duration::from_millis(3500);

pub struct Parties {
    pub inbox: Inbox,
    /// Ce qu'il faut dire au joueur apres une demande (envoyee, refusee...).
    pub note: Option<String>,
    /// Parties a qui l'on a deja demande d'entrer, amis deja invites : pour le montrer.
    pub asked: HashSet<String>,
    pub invited: HashSet<String>,
    /// La partie qu'on heberge (son identifiant a l'annuaire), pour y inviter ses amis.
    pub hosting: Option<String>,
    /// Les acceptations deja suivies : on n'entre qu'une fois.
    done: HashSet<String>,
    /// L'hote vient d'admettre quelqu'un : sa partie doit relire l'annuaire tout de suite.
    pub poked: bool,
    /// L'entree en attente : l'adresse, l'hote, et depuis quand.
    going: Option<(String, String, Instant)>,
    token: Option<String>,
    /// Derniere lecture de la boite (None : a lire tout de suite). Pas d'instant recule : dans un navigateur,
    /// l'horloge part de zero au chargement de la page.
    read: Option<Instant>,
    rx: Receiver<Reply>,
    tx: Sender<Reply>,
}

fn url(path: &str) -> String {
    format!("{}/api/parties{path}", crate::plat::annuaire())
}

fn said(e: Fail) -> String {
    e.said("demande refusée", "Le service d'Epicube Craft est injoignable.")
}

impl Parties {
    pub fn new(token: Option<String>) -> Parties {
        let (tx, rx) = mpsc::channel();
        Parties {
            inbox: Inbox::default(),
            note: None,
            asked: HashSet::new(),
            invited: HashSet::new(),
            hosting: None,
            poked: false,
            done: HashSet::new(),
            going: None,
            token,
            read: None,
            rx,
            tx,
        }
    }

    /// Ce qui attend une reponse du joueur.
    pub fn waiting(&self) -> u32 {
        (self.inbox.invitations.len() + self.inbox.requests.len()) as u32
    }

    /// Prend les reponses, relit la boite toutes les 4 secondes, et rend l'adresse ou entrer quand une
    /// demande ou une invitation vient d'etre acceptee (une seule fois chacune).
    pub fn poll(&mut self) -> Option<String> {
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::Inbox(inbox) => {
                    for a in &inbox.accepted {
                        // On n'entre pas dans sa propre partie, ni deux fois pour la meme acceptation.
                        if self.done.insert(a.id.clone()) && self.going.is_none() {
                            self.note = Some(format!("Entrée dans la partie de {}...", a.host_name));
                            self.going = Some((a.address.clone(), a.host_name.clone(), Instant::now()));
                        }
                    }
                    self.inbox = inbox;
                }
                Reply::Done(r) => {
                    self.note = Some(r.unwrap_or_else(|e| e));
                    self.read = None;
                }
            }
        }
        if self.token.is_some() && self.read.is_none_or(|r| r.elapsed() >= Duration::from_secs(4)) {
            self.read = Some(Instant::now());
            let (tx, token) = (self.tx.clone(), self.token.clone());
            crate::plat::spawn(async move {
                if let Ok(v) = Req::get(&url("/inbox")).signed(&token).call().await {
                    if let Some(json) = v.json() {
                        let _ = tx.send(Reply::Inbox(parse(&json)));
                    }
                }
            });
        }
        // On laisse a la partie le temps d'apprendre qu'on est admis.
        if self.going.as_ref().is_some_and(|g| g.2.elapsed() >= SETTLE) {
            return self.going.take().map(|g| g.0);
        }
        None
    }

    fn post(&self, path: String, body: serde_json::Value, done: String) {
        let (tx, token) = (self.tx.clone(), self.token.clone());
        crate::plat::spawn(async move {
            let sent = Req::post(&url(&path)).signed(&token).json(body).call().await;
            let _ = tx.send(Reply::Done(sent.map(|_| done).map_err(said)));
        });
    }

    /// Demande a rejoindre une partie privee.
    pub fn request(&mut self, server: &str, host: &str) {
        self.asked.insert(server.to_string());
        self.post("/requests".into(), serde_json::json!({ "server": server }), format!("Demande envoyée à {host}."));
    }

    /// Invite un ami dans la partie qu'on heberge.
    pub fn invite(&mut self, friend: &str, name: &str) {
        let Some(server) = self.hosting.clone() else { return };
        self.invited.insert(friend.to_string());
        self.post("/invitations".into(), serde_json::json!({ "to": friend, "server": server }), format!("{name} est invité."));
    }

    /// Repond a une invitation : l'accepter fait entrer dans la partie.
    pub fn answer_invitation(&mut self, inv: &Invitation, accept: bool) {
        self.inbox.invitations.retain(|i| i.id != inv.id);
        let done = if accept { format!("Invitation de {} acceptée.", inv.host_name) } else { "Invitation refusée.".to_string() };
        self.post(format!("/invitations/{}/answer", inv.id), serde_json::json!({ "accept": accept }), done);
    }

    /// Repond a un ami qui demande a entrer dans notre partie.
    pub fn answer_request(&mut self, req: &Request, accept: bool) {
        self.inbox.requests.retain(|r| r.id != req.id);
        let done = if accept { format!("{} peut entrer.", req.username) } else { format!("Demande de {} refusée.", req.username) };
        self.post(format!("/requests/{}/answer", req.id), serde_json::json!({ "accept": accept }), done);
        self.poked |= accept;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inbox_reads_the_service_reply() {
        let v = serde_json::json!({
            "invitations": [{"id": "i1", "server": "s1", "host": "h", "host_name": "Ren", "name": "Base", "mode": "survie", "mode_name": "Survie", "private": true, "players": 2, "max_players": 8, "expires_in": 280}],
            "requests": [{"id": "r1", "server": "s2", "name": "Ma partie", "from": "a", "username": "Kai", "expires_in": 100}],
            "accepted": [{"id": "r9", "kind": "request", "server": "s3", "address": "relais.example:25601#abc", "host_name": "Mio"}, {"id": "r8", "address": ""}],
        });
        let inbox = parse(&v);
        assert_eq!(inbox.invitations[0].host_name, "Ren");
        assert_eq!((inbox.invitations[0].players, inbox.invitations[0].max_players), (2, 8));
        assert_eq!(inbox.requests, vec![Request { id: "r1".into(), username: "Kai".into() }]);
        // Une acceptation sans adresse (partie qui vient de partir) ne mene nulle part.
        assert_eq!(inbox.accepted.len(), 1);
        assert_eq!(inbox.accepted[0].address, "relais.example:25601#abc");
    }

    #[test]
    fn an_accepted_entry_is_followed_once_after_a_short_wait() {
        let mut p = Parties::new(None);
        let inbox = Inbox { accepted: vec![Accepted { id: "r9".into(), address: "x#y".into(), host_name: "Mio".into() }], ..Default::default() };
        p.tx.send(Reply::Inbox(inbox.clone())).unwrap();
        assert_eq!(p.poll(), None);
        assert!(p.going.is_some());
        std::thread::sleep(SETTLE);
        assert_eq!(p.poll().as_deref(), Some("x#y"));
        // La meme acceptation relue ne fait pas entrer une seconde fois.
        p.tx.send(Reply::Inbox(inbox)).unwrap();
        assert_eq!(p.poll(), None);
        assert!(p.going.is_none());
    }
}
