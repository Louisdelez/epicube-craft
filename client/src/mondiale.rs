//! La bibliotheque mondiale de schemas, vue du jeu : la meme pour tous les joueurs, ou qu'ils jouent. Elle vit au service du jeu
//! (`annuaire/src/schemas.rs`) ; les echanges se font sur des fils a part. Ce que l'on a deja vu se garde sur le disque : sans
//! reseau, on retrouve les schemas du jeu et ceux que l'on connait, et l'on monte quand meme.
use crate::fenetres::{mot, mots};
use crate::plat::{escape, Fail, Req};
use shared::ateliers::{self as at, Demande, Detail, Fiche, Page, A_NOUS, RAYONS, RAYON_SIGNALES};
use shared::science::ouvrage::{Ouvrage, OCTETS_MAX};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

/// Ouvrages lus en meme temps, fiches par page, et ce que l'on garde de cubes sur le disque.
const EN_VOL: usize = 5;
const PAR_PAGE: usize = 60;
const GARDES: usize = 400;

/// Ce que l'on regarde : des mots, un rayon, un ordre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Question {
    pub q: String,
    pub rayon: usize,
    pub tri: usize,
}
/// Ou en est la bibliotheque.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Lien {
    #[default]
    Attend,
    La,
    /// Elle ne repond pas, et pourquoi.
    Loin(String),
}
enum Reponse {
    /// Les schemas du jeu.
    Departs(Vec<(Fiche, Ouvrage)>),
    Page(Question, usize, Result<Page, String>),
    Miens(Page),
    /// Ou bien : il n'existe plus.
    Detail(u32, Result<Detail, bool>),
    Ouvrage(u32, u32, Option<Ouvrage>),
    /// Une demande a abouti (ce qu'il faut en dire, le schema a relire), ou non.
    Fait(Result<(String, u32), String>),
}

pub struct Mondiale {
    base: String,
    /// Le jeton du compte ; sans lui, on lit seulement.
    jeton: Option<String>,
    dossier: PathBuf,
    tx: Sender<Reponse>,
    rx: Receiver<Reponse>,
    question: Question,
    /// La question change : on attend que l'on ait fini de taper.
    attend: f32,
    pub lien: Lien,
    pub fiches: Vec<Fiche>,
    pub total: usize,
    pub comptes: Vec<usize>,
    pub moderateur: bool,
    page: usize,
    en_route: bool,
    /// Tout ce que l'on a vu, et ce que l'on a lu sous ses propres schemas.
    connues: BTreeMap<u32, Fiche>,
    vus: BTreeMap<u32, u64>,
    miens: Vec<Fiche>,
    details: HashMap<u32, Detail>,
    departs: HashMap<u32, Ouvrage>,
    /// Les ouvrages arrives, que le bureau prend un a un.
    pub arrives: VecDeque<(u32, Ouvrage)>,
    file: VecDeque<(u32, u32)>,
    en_vol: usize,
    demandes: HashSet<(u32, u32)>,
    /// Une phrase a montrer.
    pub avis: Option<String>,
}

fn refus(e: Fail) -> String {
    match e {
        Fail::Status(r) if r.status == 404 && serde_json::from_slice::<serde_json::Value>(&r.body).is_err() => mot("La bibliothèque mondiale n'est pas encore ouverte."),
        e => crate::redire(e.said("La bibliothèque a refusé.", "La bibliothèque mondiale ne répond pas.")),
    }
}
fn lire_json<T: serde::de::DeserializeOwned + Default>(f: &std::path::Path) -> T {
    std::fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

impl Mondiale {
    pub fn neuve(base: String, jeton: Option<String>, dossier: PathBuf) -> Mondiale {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = std::fs::create_dir_all(&dossier);
        let connues: Vec<Fiche> = lire_json(&dossier.join("connues.json"));
        let mut m = Mondiale {
            base: format!("{base}/api/schemas"),
            jeton,
            vus: lire_json(&dossier.join("vus.json")),
            connues: connues.into_iter().map(|f| (f.id, f)).collect(),
            dossier,
            tx,
            rx,
            question: Question::default(),
            attend: -1.0,
            lien: Lien::Attend,
            fiches: Vec::new(),
            total: 0,
            comptes: Vec::new(),
            moderateur: false,
            page: 0,
            en_route: false,
            miens: Vec::new(),
            details: HashMap::new(),
            departs: HashMap::new(),
            arrives: VecDeque::new(),
            file: VecDeque::new(),
            en_vol: 0,
            demandes: HashSet::new(),
            avis: None,
        };
        let tx = m.tx.clone();
        crate::plat::spawn(async move {
            let l = shared::departs::departs().into_iter().enumerate().map(|(k, d)| (Fiche { id: k as u32 + 1, version: 1, auteur: "EpicubeCraft".into(), quand: shared::departs::DEPART, categorie: d.categorie, description: d.description.into(), ..at::fiche(&d.ouvrage) }, d.ouvrage)).collect();
            let _ = tx.send(Reponse::Departs(l));
        });
        m.chercher_de_pres();
        m.demander_page(0);
        m.demander_miens();
        m
    }
    pub fn a_un_compte(&self) -> bool {
        self.jeton.is_some()
    }

    // ---- Ce que l'on demande ----

    fn demander_page(&mut self, page: usize) {
        self.en_route = true;
        let (tx, jeton, q) = (self.tx.clone(), self.jeton.clone(), self.question.clone());
        let url = format!("{}?q={}&rayon={}&tri={}&page={page}&par={PAR_PAGE}", self.base, escape(q.q.trim()), q.rayon, q.tri);
        crate::plat::spawn(async move {
            let r = Req::get(&url).signed(&jeton).call().await.map_err(refus).and_then(|r| serde_json::from_slice(&r.body).map_err(|_| mot("La bibliothèque mondiale ne répond pas.")));
            let _ = tx.send(Reponse::Page(q, page, r));
        });
    }
    /// Les siens, a part : quelqu'un y a-t-il ecrit ?
    fn demander_miens(&self) {
        let Some(jeton) = self.jeton.clone() else { return };
        let (tx, url) = (self.tx.clone(), format!("{}?rayon=2&par={PAR_PAGE}", self.base));
        crate::plat::spawn(async move {
            if let Some(p) = Req::get(&url).signed(&Some(jeton)).call().await.ok().and_then(|r| serde_json::from_slice(&r.body).ok()) {
                let _ = tx.send(Reponse::Miens(p));
            }
        });
    }
    /// Ce que la bibliotheque doit montrer.
    pub fn montrer(&mut self, q: Question) {
        if q != self.question {
            // Un mot que l'on tape attend un peu ; un rayon, non.
            self.attend = if q.q != self.question.q { 0.35 } else { 0.0 };
            self.question = q;
            self.chercher_de_pres();
            (self.page, self.en_route) = (0, true);
        }
    }
    /// En attendant la reponse, ou sans reseau : ce que l'on connait deja.
    fn chercher_de_pres(&mut self) {
        let c = nu(&self.question.q);
        let dit = |t: &str| nu(&crate::redire(t.to_string()));
        let dans = |f: &Fiche, k: usize| match k {
            0 => true,
            1 => f.genre == 1,
            2 => f.mien,
            3 => f.jaime,
            RAYON_SIGNALES => false,
            k => f.categorie as usize + RAYONS == k,
        };
        if self.lien != Lien::La {
            self.comptes = (0..=RAYON_SIGNALES).map(|k| self.connues.values().filter(|f| dans(f, k)).count()).collect();
        }
        let mut l: Vec<Fiche> = self.connues.values().filter(|f| dans(f, self.question.rayon) && (c.is_empty() || dit(&f.nom).contains(&c) || nu(&f.auteur).contains(&c) || dit(&f.description).contains(&c))).cloned().collect();
        match self.question.tri {
            1 => l.sort_by_key(|f| std::cmp::Reverse((f.aiment, f.quand, f.id))),
            2 => l.sort_by_key(|f| std::cmp::Reverse((f.montages, f.quand, f.id))),
            3 => l.sort_by_cached_key(|f| (dit(&f.nom), f.id)),
            _ => l.sort_by_key(|f| std::cmp::Reverse((f.quand, f.id))),
        }
        (self.total, self.fiches) = (l.len(), l);
    }
    /// On arrive au bout de ce que l'on a : la page d'apres.
    pub fn suite(&mut self) {
        if !self.en_route && self.lien == Lien::La && self.fiches.len() < self.total {
            self.demander_page(self.page + 1);
        }
    }
    pub fn reessayer(&mut self) {
        // Ce qui n'etait pas arrive se redemande.
        (self.lien, self.attend) = (Lien::Attend, -1.0);
        self.demandes.clear();
        self.demander_page(0);
        self.demander_miens();
    }
    /// Un schema que l'on ouvre : ce que l'on en dit se relit.
    pub fn ouvrir(&mut self, id: u32) {
        let (tx, jeton, url) = (self.tx.clone(), self.jeton.clone(), format!("{}/{id}", self.base));
        crate::plat::spawn(async move {
            let r = match Req::get(&url).signed(&jeton).call().await {
                Ok(r) => serde_json::from_slice(&r.body).map_err(|_| false),
                Err(Fail::Status(r)) => Err(r.status == 404 && r.json().is_some_and(|v| v["error"].is_string())),
                Err(Fail::Transport) => Err(false),
            };
            let _ = tx.send(Reponse::Detail(id, r));
        });
    }
    pub fn detail(&self, id: u32) -> Option<&Detail> {
        self.details.get(&id)
    }
    pub fn fiche(&self, id: u32) -> Option<&Fiche> {
        self.fiches.iter().find(|f| f.id == id).or_else(|| self.details.get(&id).map(|d| &d.fiche)).or_else(|| self.connues.get(&id))
    }
    /// Combien de ses schemas ont recu un mot que l'on n'a pas lu.
    pub fn nouvelles(&self) -> usize {
        self.miens.iter().filter(|f| self.nouveau(f)).count()
    }
    pub fn nouveau(&self, f: &Fiche) -> bool {
        f.mien && f.dernier > self.vus.get(&f.id).copied().unwrap_or(0)
    }

    /// Les cubes d'un schema : du jeu, du disque, ou de la bibliotheque.
    pub fn lire(&mut self, id: u32) {
        let v = self.fiche(id).map_or(1, |f| f.version);
        if !self.demandes.insert((id, v)) {
            return;
        }
        if id <= A_NOUS {
            match self.departs.get(&id) {
                Some(o) => self.arrives.push_back((id, o.clone())),
                None => { self.demandes.remove(&(id, v)); }
            }
            return;
        }
        // Le dernier que l'on regarde passe devant.
        self.file.push_front((id, v));
        self.tirer();
    }
    fn tirer(&mut self) {
        while self.en_vol < EN_VOL {
            let Some((id, v)) = self.file.pop_front() else { return };
            self.en_vol += 1;
            let (tx, jeton, url, f) = (self.tx.clone(), self.jeton.clone(), format!("{}/{id}/ouvrage", self.base), self.dossier.join(format!("{id}-{v}.ouvrage")));
            crate::plat::spawn(async move {
                let garde = std::fs::read(&f).ok().and_then(|b| Ouvrage::lire(&b));
                let o = match garde {
                    Some(o) => Some(o),
                    None => {
                        let b = Req::get(&url).signed(&jeton).call().await.ok().map(|r| r.body).filter(|b| b.len() <= OCTETS_MAX);
                        let o = b.as_deref().and_then(Ouvrage::lire);
                        if let (Some(b), Some(_)) = (b, &o) {
                            let _ = std::fs::write(&f, b);
                        }
                        o
                    }
                };
                let _ = tx.send(Reponse::Ouvrage(id, v, o));
            });
        }
    }

    /// Publier, aimer, commenter... : il faut un compte, et le reseau.
    pub fn demander(&mut self, d: Demande) {
        let Some(jeton) = self.jeton.clone() else {
            if !matches!(d, Demande::Monter { .. }) {
                self.avis = Some(mot("Il te faut ton compte Epicube : lance le jeu depuis Epicube Hub."));
            }
            return;
        };
        // Ce que l'on voit change tout de suite ; la reponse le confirmera.
        if let Demande::Aimer { id, aime } = d {
            for f in self.fiches.iter_mut().filter(|f| f.id == id).chain(self.connues.get_mut(&id)) {
                f.aiment = (f.aiment + aime as u32).saturating_sub(!aime as u32);
                f.jaime = aime;
            }
        }
        if let Demande::Retirer { id } = d {
            self.effacer(id);
        }
        let (tx, base) = (self.tx.clone(), self.base.clone());
        crate::plat::spawn(async move {
            let geste = |id: u32, g: &str, v: serde_json::Value| (Req::post(&format!("{base}/{id}/{g}")).json(v), id, String::new());
            let (r, id, dit) = match d {
                Demande::Publier { ouvrage, genre, categorie, description, de } => (Req::post(&base).json(serde_json::json!({ "ouvrage": shared::account::en_texte(&ouvrage), "genre": genre, "categorie": categorie, "description": description, "de": de })).timeout(40), 0, mot("Publié dans la bibliothèque mondiale.")),
                Demande::Dire { id, genre, texte } => geste(id, "dire", serde_json::json!({ "genre": genre, "texte": texte })),
                Demande::Taire { id, n } => geste(id, "taire", serde_json::json!({ "n": n })),
                Demande::Aimer { id, aime } => geste(id, "aimer", serde_json::json!({ "aime": aime })),
                Demande::Marquer { id, genre } => geste(id, "marquer", serde_json::json!({ "genre": genre })),
                Demande::Monter { id } => geste(id, "monter", serde_json::json!({})),
                Demande::Signaler { id, n, raison } => { let (r, id, _) = geste(id, "signaler", serde_json::json!({ "n": n, "raison": raison })); (r, id, mot("Merci : quelqu'un va le relire.")) }
                Demande::Blanchir { id } => geste(id, "blanchir", serde_json::json!({})),
                Demande::Retirer { id } => (Req::delete(&format!("{base}/{id}")), 0, mot("Retiré de la bibliothèque.")),
            };
            let r = r.signed(&Some(jeton)).call().await.map_err(refus);
            let _ = tx.send(Reponse::Fait(r.map(|_| (dit, id))));
        });
    }

    // ---- Ce qui arrive ----

    pub fn image(&mut self, dt: f32) {
        while let Ok(r) = self.rx.try_recv() {
            self.recevoir(r);
        }
        if self.attend >= 0.0 && self.en_route && self.page == 0 {
            self.attend -= dt;
            if self.attend < 0.0 {
                self.demander_page(0);
            }
        }
    }
    fn recevoir(&mut self, r: Reponse) {
        match r {
            Reponse::Departs(l) => {
                for (f, o) in l {
                    // Ce qu'on en a dit, on le tient de la bibliotheque.
                    let v = self.connues.remove(&f.id).unwrap_or_default();
                    self.departs.insert(f.id, o);
                    self.connues.insert(f.id, Fiche { aiment: v.aiment, montages: v.montages, propos: v.propos, jaime: v.jaime, ..f });
                }
                if self.lien != Lien::La {
                    self.chercher_de_pres();
                }
            }
            Reponse::Page(q, page, r) => {
                if q != self.question {
                    return;
                }
                self.en_route = false;
                match r {
                    Ok(p) => {
                        self.lien = Lien::La;
                        (self.total, self.comptes, self.moderateur, self.page) = (p.total, p.comptes, p.moderateur, page);
                        for f in &p.fiches {
                            self.connues.insert(f.id, f.clone());
                        }
                        if page == 0 {
                            self.fiches = p.fiches;
                            // Le jeu peut s'arreter d'un coup : ce que l'on vient d'apprendre est deja sur le disque.
                            if self.question == Question::default() {
                                self.garder_les_fiches();
                            }
                        } else {
                            let deja: HashSet<u32> = self.fiches.iter().map(|f| f.id).collect();
                            self.fiches.extend(p.fiches.into_iter().filter(|f| !deja.contains(&f.id)));
                        }
                    }
                    Err(e) => {
                        self.lien = Lien::Loin(e);
                        if page == 0 {
                            self.chercher_de_pres();
                        }
                    }
                }
            }
            Reponse::Miens(p) => {
                // La premiere fois que l'on voit un des siens, ce qui y est deja dit se compte comme nouveau.
                self.miens = p.fiches;
            }
            Reponse::Detail(id, Ok(d)) => {
                if self.nouveau(&d.fiche) {
                    self.vus.insert(id, d.fiche.dernier);
                    self.ecrire("vus.json", &self.vus);
                }
                for f in self.fiches.iter_mut().chain(&mut self.miens).filter(|f| f.id == id) {
                    *f = d.fiche.clone();
                }
                self.connues.insert(id, d.fiche.clone());
                self.details.insert(id, d);
            }
            Reponse::Detail(id, Err(true)) if id > A_NOUS => self.effacer(id),
            Reponse::Detail(..) => {}
            Reponse::Ouvrage(id, _, o) => {
                self.en_vol = self.en_vol.saturating_sub(1);
                if let Some(o) = o {
                    self.arrives.push_back((id, o));
                }
                self.tirer();
            }
            Reponse::Fait(Ok((dit, id))) => {
                if !dit.is_empty() {
                    self.avis = Some(dit);
                }
                if id > 0 {
                    self.ouvrir(id);
                } else {
                    // Un de plus, ou un de moins.
                    self.demander_page(0);
                    self.demander_miens();
                }
            }
            Reponse::Fait(Err(e)) => self.avis = Some(e),
        }
    }
    fn ecrire(&self, nom: &str, v: &impl serde::Serialize) {
        if let Ok(b) = serde_json::to_vec(v) {
            let _ = std::fs::write(self.dossier.join(nom), b);
        }
    }
    /// En quittant : ce que l'on connait se garde, les cubes les plus vieux s'effacent.
    pub fn garder(&self) {
        self.garder_les_fiches();
        let Ok(d) = std::fs::read_dir(&self.dossier) else { return };
        let mut l: Vec<(std::time::SystemTime, PathBuf)> = d.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "ouvrage")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
        l.sort();
        for (_, f) in l.iter().take(l.len().saturating_sub(GARDES)) {
            let _ = std::fs::remove_file(f);
        }
    }
    fn garder_les_fiches(&self) {
        let mut l: Vec<&Fiche> = self.connues.values().filter(|f| f.id > A_NOUS || f.aiment + f.montages + f.propos > 0).collect();
        l.sort_by_key(|f| std::cmp::Reverse(f.quand));
        l.truncate(1000);
        self.ecrire("connues.json", &l);
    }
    fn effacer(&mut self, id: u32) {
        self.fiches.retain(|f| f.id != id);
        self.connues.remove(&id);
        self.details.remove(&id);
    }
    /// Ses cubes se reliront.
    pub fn oublier(&mut self, id: u32) {
        self.demandes.retain(|d| d.0 != id);
    }
    /// Pour qui n'a pas de compte : ce qu'il faut faire.
    pub fn sans_compte() -> String {
        mots("Pour publier, aimer ou commenter, lance le jeu depuis {}.", &["Epicube Hub"])
    }
}

/// Un texte sans accents ni majuscules, pour chercher.
fn nu(t: &str) -> String {
    crate::batir::nu(t.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::ateliers::Propos;
    use std::time::{Duration, Instant};

    impl Mondiale {
        /// Une bibliotheque pleine, sans personne au bout du fil : pour les essais des fenetres.
        pub fn d_essai(dossier: PathBuf) -> Mondiale {
            let mut m = Mondiale::neuve("http://127.0.0.1:9".into(), Some("x".into()), dossier);
            let l: Vec<(Fiche, Ouvrage)> = shared::departs::departs().into_iter().enumerate().map(|(k, d)| (Fiche { id: k as u32 + if k % 2 == 0 { 1001 } else { 1 }, version: 1, auteur: "Léa".into(), categorie: d.categorie, genre: k as u8 % 3, description: d.description.into(), mien: k % 4 == 0, dernier: 5, cache: k == 8, signalements: vec!["Bof".into(); k % 3], ..at::fiche(&d.ouvrage) }, d.ouvrage)).collect();
            for (f, o) in &l {
                let propos = vec![Propos { n: 1, auteur: "Tom".into(), quand: 1_700_000_000, genre: 1, texte: "Et sans aimant ?".into(), mien: f.id % 2 == 0 }];
                m.details.insert(f.id, Detail { fiche: f.clone(), propos, versions: vec![Fiche { de: Some(f.id), ..l[1].0.clone() }] });
                m.arrives.push_back((f.id, o.clone()));
                m.demandes.insert((f.id, 1));
            }
            let fiches: Vec<Fiche> = l.into_iter().map(|x| x.0).collect();
            m.recevoir(Reponse::Miens(Page { fiches: fiches.clone(), ..Default::default() }));
            m.recevoir(Reponse::Page(Question::default(), 0, Ok(Page { total: fiches.len(), comptes: vec![3; RAYON_SIGNALES + 1], moderateur: true, fiches })));
            m
        }
        /// Laisse arriver les reponses jusqu'a ce que ce soit vrai.
        fn jusqu_a(&mut self, quoi: &str, f: impl Fn(&Mondiale) -> bool) {
            let t = Instant::now();
            while !f(self) {
                self.image(0.05);
                std::thread::sleep(Duration::from_millis(5));
                assert!(t.elapsed() < Duration::from_secs(30), "{quoi} : {:?} {:?} {:?}", self.lien, self.avis, self.fiches.iter().map(|f| &f.nom).collect::<Vec<_>>());
            }
        }
    }

    const SECRET: [u8; 32] = [42; 32];
    fn jeton(nom: &str, k: u8) -> String {
        let claims = shared::account::Claims { id: [k; 16], name: nom.into(), key: shared::account::public_of(&[1; 32]), expires: shared::account::now() + 3600 };
        shared::account::issue(&SECRET, &claims)
    }
    fn question(q: &str, rayon: usize) -> Question {
        Question { q: q.into(), rayon, tri: 0 }
    }

    /// Deux jeux qui ne se connaissent pas, sur deux ordinateurs : ce que l'un publie, l'autre le trouve, le monte et en parle.
    #[test]
    fn deux_jeux_partagent_un_schema() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-mondiale-{}", std::process::id()));
        let (donnees, base) = (dir.join("service"), std::sync::mpsc::channel());
        std::thread::spawn(move || {
            tokio::runtime::Runtime::new().unwrap().block_on(async move {
                let http = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                base.0.send(format!("http://{}", http.local_addr().unwrap())).unwrap();
                annuaire::servir(annuaire::Config::new(donnees, shared::account::public_of(&SECRET), "http://127.0.0.1:9".into()), http, None).await.unwrap();
            })
        });
        let base = base.1.recv().unwrap();
        let jeu = |nom: &str, k: u8| Mondiale::neuve(base.clone(), Some(jeton(nom, k)), dir.join(nom));
        let (mut lea, mut tom) = (jeu("Lea", 1), jeu("Tom", 2));
        let n = shared::departs::departs().len();
        for m in [&mut lea, &mut tom] {
            m.jusqu_a("la premiere page", |m| m.lien == Lien::La && m.fiches.len() == n);
        }
        let mut o = shared::departs::departs()[0].ouvrage.clone();
        o.nom = "Ma pile à moi".into();
        lea.demander(Demande::Publier { ouvrage: o.ecrire(), genre: 1, categorie: 1, description: "Elle fuit, pourquoi ?".into(), de: Some(1) });
        lea.jusqu_a("publier", |m| m.fiches.iter().any(|f| f.mien));

        // Tom la trouve sans accent, lit ses cubes, l'aime, l'a montee, et repond.
        tom.montrer(question("ma pile a", 0));
        tom.jusqu_a("chercher", |m| m.fiches.len() == 1 && m.fiches[0].auteur == "Lea" && m.lien == Lien::La);
        let id = tom.fiches[0].id;
        assert!(id > A_NOUS && !tom.fiches[0].mien && tom.fiches[0].de == Some(1));
        tom.lire(id);
        tom.jusqu_a("ses cubes", |m| !m.arrives.is_empty());
        let lu = tom.arrives.pop_front().unwrap();
        assert_eq!((lu.0, lu.1.pleins(), lu.1.nom.as_str()), (id, o.pleins(), "Ma pile à moi"));
        tom.demander(Demande::Aimer { id, aime: true });
        tom.demander(Demande::Monter { id });
        tom.demander(Demande::Dire { id, genre: 2, texte: "Ferme le bac.".into() });
        tom.jusqu_a("ses gestes", |m| m.detail(id).is_some_and(|d| (d.fiche.aiment, d.fiche.montages, d.propos.len()) == (1, 1, 1) && d.propos[0].mien));

        // Lea voit qu'on lui a repondu ; l'avoir lu suffit.
        lea.demander_miens();
        lea.jusqu_a("la nouvelle", |m| m.nouvelles() == 1);
        lea.ouvrir(id);
        lea.jusqu_a("la reponse", |m| m.nouvelles() == 0 && m.detail(id).is_some_and(|d| d.propos[0].texte == "Ferme le bac."));
        lea.garder();

        // Sans reseau, Tom retrouve ce qu'il a vu, et ses cubes sont sur le disque.
        tom.garder();
        let mut seul = Mondiale::neuve("http://127.0.0.1:9".into(), None, dir.join("Tom"));
        seul.jusqu_a("hors ligne", |m| matches!(m.lien, Lien::Loin(_)) && m.fiches.len() == n + 1);
        seul.lire(id);
        seul.jusqu_a("garde", |m| !m.arrives.is_empty());
        seul.demander(Demande::Aimer { id, aime: false });
        assert!(seul.avis.take().is_some_and(|a| a.contains("compte")));

        // Une nouvelle version : ses cubes se relisent.
        o.nom = "Ma pile à moi".into();
        let vide = o.cases.iter().position(|c| *c != 0).unwrap();
        o.cases[vide] = 0;
        lea.demander(Demande::Publier { ouvrage: o.ecrire(), genre: 0, categorie: 1, description: String::new(), de: None });
        tom.montrer(question("ma pile", 0));
        lea.jusqu_a("version 2", |m| m.fiche(id).is_some_and(|f| f.version == 2 && f.aiment == 1));
        tom.montrer(question("", 3));
        tom.jusqu_a("ceux que j'aime", |m| m.fiches.len() == 1 && m.fiches[0].version == 2);
        tom.lire(id);
        tom.jusqu_a("ses cubes neufs", |m| !m.arrives.is_empty());
        assert_eq!(tom.arrives.pop_front().unwrap().1.pleins(), o.pleins());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
