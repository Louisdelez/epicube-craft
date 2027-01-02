//! Les huit jeux des bergers (lot G13), a deux ou plus ; seul, les gens du lieu completent. `/jeu` en donne la liste et
//! les regles, d'un clic on entre dans la partie.
//!
//! - la **lutte** : dans la sciure, trois prises, chacune en bat une autre ; deux passes gagnees font la victoire, et
//!   le vainqueur epoussette le dos du vaincu ;
//! - le **hornuss** : on frappe le palet pose sur sa rampe au bon moment ; ceux d'en face l'arretent a la planchette ;
//! - la **pierre** et l'**arbalete** : un concours de trois essais ;
//! - le **jass**, a la table (voir `shared::suisse::jass`) ;
//! - la **luge** et le **slalom** : entre des poteaux coiffes de laine, vert au depart, rouge et bleu en alternance,
//!   blanc a l'arrivee ;
//! - le **curling** : quatre pierres chacun, sur la glace, vers la laine rouge.
use super::*;
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::mobs as mk;
use shared::proto::chat::INFO;
use shared::suisse::jass::{self, Carte, Donne};
use shared::usa::dits::dit;

/// La derniere fois que quelqu'un a joue ; passe ce temps, la partie est abandonnee (ticks).
const OUBLI: u64 = 2400;
/// On est encore de la partie a cette distance du terrain.
const LOIN: f64 = 100.0;
/// Le temps laisse aux autres pour entrer.
const ATTENTE: u64 = 200;
const VOISINS: [&str; 4] = ["Ueli", "Nadja", "Marco", "Flurina"];

#[derive(Default)]
pub(crate) struct Jeux {
    pub luttes: Vec<Lutte>,
    pub concours: Vec<Concours>,
    pub hornuss: Vec<Hornuss>,
    pub curlings: Vec<Curling>,
    pub tables: Vec<Table>,
    pub glisses: HashMap<u32, Glisse>,
    /// Ce qui vole et que l'on suit : le lancer, qui, d'ou, ou il est, s'il a fait mouche.
    vols: Vec<Vol>,
    /// Les pommes a remettre sur leur poteau.
    pommes: Vec<(Terre, [i32; 3], u64)>,
    /// La fete du jour (voir `fetes_alpes`).
    pub fete: crate::fetes_alpes::EnFete,
    /// Les tables ou l'on partage un plat (voir `table`).
    pub plats: Vec<crate::table::Plat>,
    /// Ce que font les quetes entre deux ticks (voir `passeurs`).
    pub compagnons: HashMap<u32, crate::passeurs::Compagnon>,
}

struct Vol {
    id: u32,
    qui: u32,
    de: Vec3,
    ou: Vec3,
    mouche: bool,
}

/// Une lutte : les deux lutteurs (personne : un berger), leur prise du moment, les passes gagnees.
pub(crate) struct Lutte {
    pub dim: Terre,
    pub gens: [Option<u32>; 2],
    pub berger: Option<u32>,
    pub lieu: Vec3,
    pub prises: [Option<u8>; 2],
    pub passes: [u8; 2],
    /// L'heure de la prochaine etape : on attend un adversaire, puis les prises.
    pub quand: u64,
    pub commencee: bool,
}

pub(crate) const PRISES: [&str; 3] = ["la hanche", "le crochet", "le pont"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Epreuve {
    Pierre,
    Arbalete,
}

/// Un concours de trois essais ; les scores sont en centimetres, ou en points.
pub(crate) struct Concours {
    pub dim: Terre,
    pub quoi: Epreuve,
    pub lieu: Vec3,
    pub inscrits: Vec<(u32, Vec<u32>)>,
    pub vu: u64,
}

pub(crate) struct Hornuss {
    pub dim: Terre,
    pub rampe: [i32; 3],
    /// Qui joue, ses points, ses coups.
    pub gens: Vec<(u32, u32, u8)>,
    pub tour: usize,
    pub jauge: Option<u64>,
    /// Le palet : son vol, d'ou il est parti, ou il est.
    pub vol: Option<(u32, Vec3, Vec3)>,
    pub vu: u64,
}

pub(crate) struct Curling {
    pub dim: Terre,
    pub maison: Vec3,
    /// Personne : un voisin.
    pub gens: Vec<Option<u32>>,
    pub tour: usize,
    /// Les pierres : l'objet au sol, a qui.
    pub pierres: Vec<(u32, usize)>,
    pub glisse: Option<u64>,
    pub quand: u64,
    pub commencee: bool,
}

pub(crate) struct Table {
    pub dim: Terre,
    pub pos: [i32; 3],
    pub places: [Option<u32>; 4],
    pub donne: Option<Donne>,
    pub score: [u32; 2],
    pub manche: u32,
    pub quand: u64,
    /// La main montree a celui qui doit jouer.
    pub montree: bool,
}

/// Une descente contre la montre.
pub(crate) struct Glisse {
    pub depart: u64,
    pub cle: String,
    pub luge: bool,
    pub portes: u32,
    pub manquees: u32,
    pub derniere: ([i32; 3], u8),
}

/// Manches de jass, coups de hornuss, pierres de curling par joueur.
const DONNES: u32 = 3;
const COUPS: u8 = 3;
const PIERRES: usize = 4;
/// La jauge du hornuss va et vient en deux secondes.
const JAUGE: u64 = 40;
/// Les laines des poteaux d'une piste.
const VERT: u8 = 13;
const ROUGE: u8 = 14;
const BLEU: u8 = 11;
const BLANC: u8 = 0;
const FAUTE: u64 = 100;

const LISTE: [(&str, &str, &str); 8] = [
    ("lutte", "La lutte", "à deux dans la sciure. La hanche bat le crochet, le crochet bat le pont, le pont bat la hanche ; deux passes gagnées suffisent."),
    ("hornuss", "Le hornuss", "cliquez la rampe pour lancer la jauge, recliquez quand elle est pleine. En face, arrêtez le palet avec une planchette."),
    ("pierre", "La pierre", "trois jets de la pierre de berger. Visez à mi-hauteur, et courez."),
    ("jass", "Le jass", "cliquez une table à jass. Quatre joueurs, deux équipes face à face, trois donnes."),
    ("luge", "La luge", "du poteau vert au poteau blanc, le plus vite possible."),
    ("slalom", "Le slalom", "à skis, du vert au blanc, en passant tour à tour les poteaux rouges et bleus. Un poteau sauté coûte cinq secondes."),
    ("arbalete", "L'arbalète", "trois traits sur une pomme posée sur son poteau. Plus on est loin, plus elle rapporte."),
    ("curling", "Le curling", "quatre pierres chacun, sur la glace. La plus proche de la laine rouge gagne. Regardez loin pour lancer fort."),
];

/// La pierre `a` bat-elle la prise `b` ?
fn bat(a: u8, b: u8) -> bool {
    (a + 1) % 3 == b
}

fn regard(c: &Client) -> Vec3 {
    Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos())
}

fn centre(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5)
}

fn plat(a: Vec3, b: Vec3) -> f64 {
    (a.x - b.x).hypot(a.z - b.z)
}

fn metres(cm: u32) -> String {
    format!("{},{:02}", cm / 100, cm % 100)
}

fn secondes(ticks: u64) -> String {
    format!("{},{}", ticks / 20, ticks % 20 / 2)
}

impl Server {
    pub(crate) fn tick_jeux_alpes(&mut self) {
        self.suivre_les_vols();
        self.lutter();
        self.finir_les_concours();
        self.jouer_au_hornuss();
        self.jouer_au_curling();
        self.jouer_au_jass();
        self.descendre();
        let (dim, tick) = (self.dim, self.tick);
        let a_remettre: Vec<[i32; 3]> = self.alpes.pommes.iter().filter(|p| p.0 == dim && p.2 <= tick).map(|p| p.1).collect();
        self.alpes.pommes.retain(|p| p.0 != dim || p.2 > tick);
        for p in a_remettre {
            self.pomme(p, true);
        }
    }

    /// Est-ce que ce joueur est encore la, dans ce monde et pas trop loin ?
    fn du_jeu(&self, id: u32, dim: Terre, lieu: Vec3) -> bool {
        self.clients.get(&id).is_some_and(|c| c.ready && !c.dead && c.dim == dim && c.loin_de(lieu) < LOIN)
    }

    fn nom_du_joueur(&self, id: Option<u32>, k: usize) -> String {
        id.and_then(|id| self.clients.get(&id)).map_or(VOISINS[k % 4].to_string(), |c| c.name.clone())
    }

    /// `/jeu` : la liste ; `/jeu lutte` : on s'y met ; `/jeu prise 2`, `/jeu carte 14` : ce que l'on joue.
    pub(crate) fn cmd_jeu(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let n = args.get(1).and_then(|n| n.parse::<usize>().ok()).unwrap_or(99);
        match args.first().copied() {
            Some("prise" | "hold") => self.prendre(id, n),
            Some("carte" | "card") => self.jouer_la_carte(id, n),
            Some("lutte") => self.entrer_dans_le_rond(id),
            Some("pierre") => self.s_inscrire(id, Epreuve::Pierre),
            Some("arbalete") => self.s_inscrire(id, Epreuve::Arbalete),
            Some("curling") => return self.entrer_au_curling(id).map(|_| String::new()),
            Some(m) if LISTE.iter().any(|j| j.0 == m) => {
                let j = LISTE.iter().find(|j| j.0 == m).unwrap();
                return Ok(dit("{} : {}", &[j.1, j.2]));
            }
            _ => {
                self.tell(id, &dit("Les huit jeux des bergers. Cliquez pour jouer :", &[]), INFO);
                for (mot, nom, regle) in LISTE {
                    let bulle = shared::texte::event(shared::texte::EV_HOVER, &dit(regle, &[]), &format!("[ {} ]", dit(nom, &[])));
                    self.tell(id, &shared::texte::event(shared::texte::EV_RUN, &format!("/jeu {mot}"), &bulle), INFO);
                }
            }
        }
        Ok(String::new())
    }

    /// Le prix d'une victoire : une fois par jour et par jeu ; a la fete des bergers, la coupe en plus.
    fn gagner_au_jeu(&mut self, id: u32, jeu: &str) {
        let Some(qui) = self.compte_de(id) else { return };
        let (ticket, jour) = (format!("{qui} jeu {jeu}"), self.jour_ici());
        if let Some(p) = self.clients.get(&id).map(|c| c.pos) {
            self.sound([p[0] as i32, p[1] as i32, p[2] as i32], shared::proto::sound::NOTE + shared::fetes::CUIVRE, 17);
        }
        if self.vie.cadeaux.insert(ticket, jour) == Some(jour) {
            return;
        }
        let prix = self.commune().map_or(ap::DOLLAR, |c| c.prix.first().map_or(ap::DOLLAR, |p| p.0));
        self.give(id, Stack::new(prix, 5));
        self.give_xp(id, 15);
        if self.fete(jour).is_some_and(|f| f.jeu == shared::fetes::Jeu::Bergers) {
            self.give(id, Stack::new(ap::COUPE as shared::items::Id, 1));
        }
    }

    /// Garde le record de ce joueur a ce jeu ; vrai s'il vient de le battre. `haut` : le plus grand est le meilleur.
    fn record(&mut self, id: u32, jeu: &str, valeur: u32, haut: bool) -> bool {
        let Some(qui) = self.compte_de(id) else { return false };
        let cle = format!("{qui} {jeu}");
        let mieux = self.vie.records.get(&cle).is_none_or(|r| if haut { valeur > *r } else { valeur < *r });
        if mieux {
            self.vie.records.insert(cle, valeur);
        }
        mieux
    }

    // ------------------------------------------------------------------------------------------------- la lutte

    fn entrer_dans_le_rond(&mut self, id: u32) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        if self.alpes.luttes.iter().any(|l| l.gens.contains(&Some(id))) {
            return;
        }
        let dim = self.dim;
        if let Some(l) = self.alpes.luttes.iter_mut().find(|l| l.dim == dim && !l.commencee && l.gens[1].is_none() && l.lieu.distance(p) < 12.0) {
            l.gens[1] = Some(id);
            l.quand = self.tick;
            return;
        }
        self.alpes.luttes.push(Lutte { dim, gens: [Some(id), None], berger: None, lieu: p, prises: [None; 2], passes: [0; 2], quand: self.tick + ATTENTE, commencee: false });
        self.dire_au_bourg(p, &dit("{} entre dans la sciure et attend un adversaire : tapez /jeu lutte à côté.", &[&self.nom_du_joueur(Some(id), 0)]));
    }

    fn prendre(&mut self, id: u32, n: usize) {
        if let Some((l, k)) = self.alpes.luttes.iter_mut().find_map(|l| l.gens.iter().position(|g| *g == Some(id)).map(|k| (l, k))).filter(|(l, _)| l.commencee) {
            if (1..=3).contains(&n) {
                l.prises[k] = Some(n as u8 - 1);
            }
        }
    }

    fn lutter(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        let mut tous = std::mem::take(&mut self.alpes.luttes);
        tous.retain_mut(|l| {
            if l.dim != dim {
                return true;
            }
            if l.gens.iter().flatten().any(|id| !self.du_jeu(*id, dim, l.lieu)) {
                return false;
            }
            let noms = [self.nom_du_joueur(l.gens[0], 0), self.nom_du_joueur(l.gens[1], 1)];
            let choix = |s: &Server, l: &Lutte| {
                for id in l.gens.iter().flatten() {
                    s.tell(*id, &dit("Quelle prise ?", &[]), INFO);
                    for (k, p) in PRISES.iter().enumerate() {
                        s.tell(*id, &shared::texte::event(shared::texte::EV_RUN, &format!("/jeu prise {}", k + 1), &format!("[ {} ]", dit(p, &[]))), INFO);
                    }
                }
            };
            if !l.commencee {
                if tick < l.quand {
                    return true;
                }
                if l.gens[1].is_none() {
                    // Le plus proche habitant entre dans la sciure.
                    let b = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.pos.distance(l.lieu) < 24.0).min_by(|a, b| a.pos.distance(l.lieu).total_cmp(&b.pos.distance(l.lieu))).map(|m| m.id);
                    if b.is_none() {
                        l.gens.iter().flatten().for_each(|id| self.info(*id, &dit("Personne pour lutter ici.", &[])));
                        return false;
                    }
                    l.berger = b;
                }
                l.commencee = true;
                l.quand = tick + 200;
                self.dire_au_bourg(l.lieu, &dit("{} contre {} : ils se serrent la main, et empoignent la culotte.", &[&noms[0], &noms[1]]));
                choix(self, l);
                return true;
            }
            for k in 0..2 {
                // Un berger se decide tout seul ; un joueur qui tarde aussi.
                if l.prises[k].is_none() && (l.gens[k].is_none() || tick >= l.quand) {
                    l.prises[k] = Some(self.rng.range(0, 3) as u8);
                }
            }
            let [Some(a), Some(b)] = l.prises else { return true };
            l.prises = [None; 2];
            l.quand = tick + 200;
            self.sound([l.lieu.x as i32, l.lieu.y as i32, l.lieu.z as i32], shared::proto::sound::FOLK, 2);
            if a == b {
                self.dire_au_bourg(l.lieu, &dit("Même prise : personne ne tombe.", &[]));
                choix(self, l);
                return true;
            }
            let g = bat(b, a) as usize;
            l.passes[g] += 1;
            self.tomber(l, 1 - g);
            self.dire_au_bourg(l.lieu, &dit("{} passe {} : {} a les deux épaules dans la sciure.", &[&noms[g], PRISES[[a, b][g] as usize], &noms[1 - g]]));
            if l.passes[g] < 2 {
                choix(self, l);
                return true;
            }
            self.dire_au_bourg(l.lieu, &dit("{} gagne, puis brosse la sciure sur le dos de {}.", &[&noms[g], &noms[1 - g]]));
            if let Some(id) = l.gens[g] {
                self.gagner_au_jeu(id, "lutte");
            }
            false
        });
        tous.append(&mut self.alpes.luttes);
        self.alpes.luttes = tous;
    }

    /// Le vaincu de la passe part en arriere ; personne n'a mal.
    fn tomber(&mut self, l: &Lutte, k: usize) {
        let ou = |s: &Server, k: usize| l.gens[k].and_then(|id| s.clients.get(&id)).map(|c| Vec3::from(c.pos)).or_else(|| s.mobs.iter().find(|m| Some(m.id) == l.berger).map(|m| m.pos));
        let (Some(lui), Some(autre)) = (ou(self, k), ou(self, 1 - k)) else { return };
        let vel = Vec3::new(lui.x - autre.x, 0.0, lui.z - autre.z).normalize_or(Vec3::X) * 2.2 + Vec3::Y * 2.2;
        if let Some(id) = l.gens[k] {
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Knock { vel: vel.to_array() });
            }
        } else if let Some(m) = self.mobs.iter_mut().find(|m| Some(m.id) == l.berger) {
            m.vel += vel;
        }
        self.broadcast(ServerMsg::Particles { kind: 14, pos: (lui + Vec3::Y * 0.4).to_array(), delta: [0.6, 0.2, 0.6], speed: 0.05, count: 14 }, None);
    }

    // ------------------------------------------------------------------------------- la pierre et l'arbalete

    fn s_inscrire(&mut self, id: u32, quoi: Epreuve) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        let (dim, tick) = (self.dim, self.tick);
        if self.alpes.concours.iter().any(|c| c.inscrits.iter().any(|i| i.0 == id)) {
            return;
        }
        let nom = self.nom_du_joueur(Some(id), 0);
        match self.alpes.concours.iter_mut().find(|c| c.dim == dim && c.quoi == quoi && c.lieu.distance(p) < 48.0) {
            Some(c) => {
                c.inscrits.push((id, vec![]));
                c.vu = tick;
            }
            None => self.alpes.concours.push(Concours { dim, quoi, lieu: p, inscrits: vec![(id, vec![])], vu: tick }),
        }
        let phrase = if quoi == Epreuve::Pierre { "{} s'inscrit au jet de la pierre : trois essais." } else { "{} s'inscrit au tir de la pomme : trois essais." };
        self.dire_au_bourg(p, &dit(phrase, &[&nom]));
        self.tell(id, &dit("Trois essais. Un autre joueur peut s'inscrire tant que vous n'avez pas fini.", &[]), INFO);
    }

    /// Le clic droit, la pierre de berger en main : on la jette, d'autant plus loin que l'on court.
    pub(crate) fn jeter_la_pierre(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == ap::PIERRE_BERGER) else { return };
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        // (Une pierre de vingt kilos : ce qu'un homme a d'elan en courant y passe.)
        let elan = shared::jet::bras(shared::pesee::kilos(&Stack { n: 1, ..st })) + if c.sprinting { 1.5 } else { 0.0 };
        let (de, vel, pied) = (c.eye(), regard(c) * elan, Vec3::from(c.pos));
        let balle = self.next_drop;
        self.spawn_shot(de, vel, ap::PIERRE_BERGER, 0.0, Some(id), Some(Stack { n: 1, ..st }));
        self.act(id, shared::proto::act::SWING);
        self.alpes.vols.push(Vol { id: balle, qui: id, de: pied, ou: de, mouche: false });
    }

    /// Suit les traits et les pierres : quand l'un s'arrete, il a compte ou il a manque.
    fn suivre_les_vols(&mut self) {
        // Un trait neuf de quelqu'un qui tire a la pomme.
        let tireurs: HashSet<u32> = self.alpes.concours.iter().filter(|c| c.quoi == Epreuve::Arbalete).flat_map(|c| c.inscrits.iter().map(|i| i.0)).chain(self.clients.keys().copied().filter(|id| self.quete_en_cours(*id, crate::contes::POMME))).collect();
        if !tireurs.is_empty() {
            for p in self.projs.iter().filter(|p| p.kind == 0 && p.planted.is_none()) {
                let Some(qui) = p.owner.filter(|o| tireurs.contains(o)) else { continue };
                if self.alpes.vols.iter().all(|v| v.id != p.id) {
                    let Some(de) = self.clients.get(&qui).map(|c| Vec3::from(c.pos)) else { continue };
                    self.alpes.vols.push(Vol { id: p.id, qui, de, ou: p.pos, mouche: false });
                }
            }
        }
        let mut finis = Vec::new();
        let projs = &self.projs;
        self.alpes.vols.retain_mut(|v| match projs.iter().find(|p| p.id == v.id && p.planted.is_none()) {
            Some(p) => {
                v.ou = p.pos;
                true
            }
            None => {
                finis.push((v.id, v.qui, v.de, v.ou, v.mouche));
                false
            }
        });
        for (_, qui, de, ou, mouche) in finis {
            let pierre = self.alpes.concours.iter().any(|c| c.quoi == Epreuve::Pierre && c.inscrits.iter().any(|i| i.0 == qui && i.1.len() < 3));
            let trait_ = self.alpes.concours.iter().any(|c| c.quoi == Epreuve::Arbalete && c.inscrits.iter().any(|i| i.0 == qui && i.1.len() < 3));
            let cm = (plat(de, ou) * 100.0) as u32;
            if mouche {
                continue;
            }
            if trait_ {
                self.noter(qui, Epreuve::Arbalete, 0);
            } else if pierre {
                self.noter(qui, Epreuve::Pierre, cm);
            }
            self.pomme_manquee(qui, de, ou);
        }
    }

    /// Un trait touche un bloc : la pomme du poteau tombe.
    pub(crate) fn trait_sur_la_pomme(&mut self, p: [i32; 3], qui: Option<u32>) {
        let Some((b, m)) = self.world.get(p).filter(|x| x.0 == ap::POTEAU_POMME) else { return };
        let _ = b;
        if m >> 2 & 1 == 1 {
            return;
        }
        self.pomme(p, false);
        self.alpes.pommes.push((self.dim, p, self.tick + 60));
        let pos = centre(p) + Vec3::Y * 0.8;
        self.broadcast(ServerMsg::Particles { kind: 34, pos: pos.to_array(), delta: [0.2, 0.2, 0.2], speed: 0.1, count: 12 }, None);
        let Some(id) = qui else { return };
        let Some(d) = self.clients.get(&id).map(|c| plat(Vec3::from(c.pos), pos)) else { return };
        self.alpes.vols.iter_mut().filter(|v| v.qui == id).for_each(|v| v.mouche = true);
        self.info(id, &dit("En plein dans la pomme, à {} blocs !", &[&(d as u32).to_string()]));
        self.noter(id, Epreuve::Arbalete, d as u32);
        self.pomme_touchee(id, d);
    }

    /// Remet la pomme, ou la fait tomber.
    fn pomme(&mut self, p: [i32; 3], la: bool) {
        if let Some((b, m)) = self.world.get(p).filter(|x| x.0 == ap::POTEAU_POMME) {
            self.world.set(p, b, if la { m & !4 } else { m | 4 });
        }
    }

    fn noter(&mut self, id: u32, quoi: Epreuve, score: u32) {
        let tick = self.tick;
        let Some(c) = self.alpes.concours.iter_mut().find(|c| c.quoi == quoi && c.inscrits.iter().any(|i| i.0 == id && i.1.len() < 3)) else { return };
        c.vu = tick;
        let lieu = c.lieu;
        let Some(i) = c.inscrits.iter_mut().find(|i| i.0 == id) else { return };
        i.1.push(score);
        let essai = i.1.len().to_string();
        let nom = self.nom_du_joueur(Some(id), 0);
        let t = match quoi {
            Epreuve::Pierre => dit("{}, essai {} : {} m", &[&nom, &essai, &metres(score)]),
            Epreuve::Arbalete => dit("{}, essai {} : {} points", &[&nom, &essai, &score.to_string()]),
        };
        self.dire_au_bourg(lieu, &t);
    }

    fn finir_les_concours(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        let mut tous = std::mem::take(&mut self.alpes.concours);
        tous.retain_mut(|c| {
            if c.dim != dim {
                return true;
            }
            c.inscrits.retain(|i| self.du_jeu(i.0, dim, c.lieu));
            if c.inscrits.is_empty() || tick > c.vu + OUBLI {
                return false;
            }
            if c.inscrits.iter().any(|i| i.1.len() < 3) {
                return true;
            }
            // La pierre : le plus long jet ; la pomme : la somme des trois.
            let note = |l: &[u32]| if c.quoi == Epreuve::Pierre { l.iter().copied().max().unwrap_or(0) } else { l.iter().sum() };
            let mut rang: Vec<(Option<u32>, u32)> = c.inscrits.iter().map(|i| (Some(i.0), note(&i.1))).collect();
            if rang.len() == 1 {
                // Seul, on joue contre un voisin.
                let n = if c.quoi == Epreuve::Pierre { 400 + self.rng.range(0, 400) as u32 } else { 20 + self.rng.range(0, 45) as u32 };
                rang.push((None, n));
            }
            rang.sort_by_key(|r| std::cmp::Reverse(r.1));
            let ecrire = |n: u32| if c.quoi == Epreuve::Pierre { format!("{} m", metres(n)) } else { n.to_string() };
            for (k, (id, n)) in rang.iter().enumerate() {
                self.dire_au_bourg(c.lieu, &format!("{}. {} : {}", k + 1, self.nom_du_joueur(*id, 0), ecrire(*n)));
                let jeu = if c.quoi == Epreuve::Pierre { "pierre" } else { "arbalete" };
                if let Some(id) = *id {
                    if self.record(id, jeu, *n, true) {
                        self.info(id, &dit("C'est votre record : {}", &[&ecrire(*n)]));
                    }
                    if k == 0 && *n > 0 {
                        self.gagner_au_jeu(id, jeu);
                    }
                }
            }
            false
        });
        tous.append(&mut self.alpes.concours);
        self.alpes.concours = tous;
    }

    // ----------------------------------------------------------------------------------------------- le hornuss

    /// Un clic sur la rampe : on entre dans la partie, on lance la jauge, on frappe.
    pub(crate) fn a_la_rampe(&mut self, id: u32, p: [i32; 3]) -> bool {
        let (dim, tick) = (self.dim, self.tick);
        let nom = self.nom_du_joueur(Some(id), 0);
        let k = match self.alpes.hornuss.iter().position(|h| h.dim == dim && h.rampe == p) {
            Some(k) => k,
            None => {
                self.alpes.hornuss.push(Hornuss { dim, rampe: p, gens: vec![], tour: 0, jauge: None, vol: None, vu: tick });
                self.alpes.hornuss.len() - 1
            }
        };
        let h = &mut self.alpes.hornuss[k];
        h.vu = tick;
        if !h.gens.iter().any(|g| g.0 == id) {
            h.gens.push((id, 0, 0));
            self.dire_au_bourg(centre(p), &dit("{} joue au hornuss : trois coups chacun. Les autres, dans le champ, planchette en main !", &[&nom]));
            if self.alpes.hornuss[k].gens.len() > 1 {
                return true;
            }
        }
        let h = &mut self.alpes.hornuss[k];
        let au_coup = h.gens[h.tour % h.gens.len()].0;
        if au_coup != id || h.vol.is_some() {
            let qui = self.nom_du_joueur(Some(au_coup), 0);
            self.info(id, &dit("C'est à {} de frapper.", &[&qui]));
            return true;
        }
        let Some(t0) = h.jauge else {
            h.jauge = Some(tick);
            self.info(id, &dit("La jauge monte et descend : recliquez la rampe quand elle est pleine.", &[]));
            return true;
        };
        if tick < t0 + 4 {
            return true;
        }
        h.jauge = None;
        let force = puissance(tick - t0);
        let Some(yaw) = self.clients.get(&id).map(|c| c.yaw) else { return true };
        let v = 14.0 + 20.0 * force;
        // (Au ras du bout de la rampe : dedans, il la heurterait.)
        let de = centre(p) + Vec3::Y * 1.05;
        let vel = Vec3::new(yaw.sin() * 0.8, 0.6, yaw.cos() * 0.8) * v;
        let palet = self.next_drop;
        self.spawn_shot(de, vel, ap::PALET, 0.0, Some(id), None);
        self.act(id, shared::proto::act::SWING);
        self.sound(p, shared::proto::sound::PARRY, 1);
        self.alpes.hornuss[k].vol = Some((palet, de, de));
        true
    }

    fn jouer_au_hornuss(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        let mut tous = std::mem::take(&mut self.alpes.hornuss);
        tous.retain_mut(|h| {
            if h.dim != dim {
                return true;
            }
            let lieu = centre(h.rampe);
            let avant = h.gens.len();
            h.gens.retain(|g| self.du_jeu(g.0, dim, lieu));
            if avant != h.gens.len() {
                h.tour = 0;
                h.jauge = None;
            }
            if h.gens.is_empty() || tick > h.vu + OUBLI {
                return false;
            }
            let qui = h.gens[h.tour % h.gens.len()].0;
            if let Some(t0) = h.jauge.filter(|t| (tick - t) % 2 == 0) {
                let n = (puissance(tick - t0) * 10.0).round() as usize;
                self.info(qui, &format!("{}{}", "▮".repeat(n), "▯".repeat(10 - n)));
            }
            let Some((id, de, ou)) = h.vol else { return true };
            let la = self.projs.iter().find(|p| p.id == id && p.planted.is_none()).map(|p| p.pos);
            if let Some(p) = la {
                h.vol = Some((id, de, p));
                // Une planchette sur sa route.
                let arret = h.gens.iter().map(|g| g.0).filter(|g| *g != qui).find(|g| self.clients.get(g).is_some_and(|c| c.held() == Some(ap::PLANCHETTE) && (Vec3::from(c.pos) + Vec3::Y * 1.6).distance(p) < 3.0));
                let Some(a) = arret else { return true };
                self.projs.retain(|x| x.id != id);
                self.broadcast(ServerMsg::ProjRemove { id }, None);
                self.sound([p.x as i32, p.y as i32, p.z as i32], shared::proto::sound::PARRY, 0);
                self.act(a, shared::proto::act::SWING);
                self.dire_au_bourg(lieu, &dit("{} arrête le palet à la planchette : dix points !", &[&self.nom_du_joueur(Some(a), 0)]));
                if let Some(g) = h.gens.iter_mut().find(|g| g.0 == a) {
                    g.1 += 10;
                }
            } else {
                let d = plat(de, ou) as u32;
                // Seul, on frappe contre les voisins : ils arretent un palet sur quatre.
                if h.gens.len() == 1 && self.rng.d() < 0.25 {
                    self.dire_au_bourg(lieu, &dit("Un voisin arrête le palet, à {} blocs.", &[&d.to_string()]));
                } else {
                    self.dire_au_bourg(lieu, &dit("Le palet tombe à {} blocs.", &[&d.to_string()]));
                    let n = h.tour % h.gens.len();
                    h.gens[n].1 += d;
                }
            }
            h.vol = None;
            h.vu = tick;
            let n = h.tour % h.gens.len();
            h.gens[n].2 += 1;
            h.tour = (n + 1) % h.gens.len();
            if h.gens.iter().any(|g| g.2 < COUPS) {
                // Qui a fini ses coups passe son tour.
                while h.gens[h.tour].2 >= COUPS {
                    h.tour = (h.tour + 1) % h.gens.len();
                }
                self.info(h.gens[h.tour].0, &dit("À vous de frapper !", &[]));
                return true;
            }
            let mut rang: Vec<(Option<u32>, u32)> = h.gens.iter().map(|g| (Some(g.0), g.1)).collect();
            if rang.len() == 1 {
                rang.push((None, 60 + self.rng.range(0, 60) as u32));
            }
            rang.sort_by_key(|r| std::cmp::Reverse(r.1));
            for (k, (id, n)) in rang.iter().enumerate() {
                self.dire_au_bourg(lieu, &dit("{}. {} : {} points", &[&(k + 1).to_string(), &self.nom_du_joueur(*id, 0), &n.to_string()]));
            }
            if let Some(id) = rang[0].0 {
                self.gagner_au_jeu(id, "hornuss");
            }
            false
        });
        tous.append(&mut self.alpes.hornuss);
        self.alpes.hornuss = tous;
    }

    // ----------------------------------------------------------------------------------------------- le curling

    /// La maison : la laine rouge la plus proche prise dans la glace.
    fn maison(&self, p: Vec3) -> Option<Vec3> {
        let (x0, y0, z0) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        let glace = |q: [i32; 3]| self.world.get(q).is_some_and(|b| shared::suisse::montagne::glace(b.0));
        let mut l = Vec::new();
        for y in -3..=1 {
            for z in -32..=32 {
                for x in -32..=32 {
                    let q = [x0 + x, y0 + y, z0 + z];
                    if self.world.get(q).is_some_and(|b| b.0 == shared::dyes::wool(ROUGE)) && shared::signal::DIRS4.iter().filter(|d| glace([q[0] + d[0], q[1], q[2] + d[2]])).count() >= 3 {
                        l.push(centre(q) + Vec3::Y);
                    }
                }
            }
        }
        l.into_iter().min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
    }

    fn entrer_au_curling(&mut self, id: u32) -> Result<(), String> {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return Ok(()) };
        let (dim, tick) = (self.dim, self.tick);
        let maison = self.maison(p).ok_or_else(|| dit("Il faut une laine rouge prise dans la glace : c'est la maison.", &[]))?;
        let nom = self.nom_du_joueur(Some(id), 0);
        match self.alpes.curlings.iter_mut().find(|c| c.dim == dim && c.maison == maison) {
            Some(c) if c.gens.contains(&Some(id)) => return Ok(()),
            Some(c) if c.commencee => return Err(dit("La partie est commencée : attendez la suivante.", &[])),
            Some(c) => {
                c.gens.push(Some(id));
                c.quand = tick + 40;
            }
            None => self.alpes.curlings.push(Curling { dim, maison, gens: vec![Some(id)], tour: 0, pierres: vec![], glisse: None, quand: tick + ATTENTE, commencee: false }),
        }
        self.dire_au_bourg(maison, &dit("{} joue au curling : quatre pierres chacun. Les pierres sont prêtées.", &[&nom]));
        if !self.clients.get(&id).is_some_and(|c| c.inv.iter().flatten().any(|s| s.id == ap::PIERRE_CURLING)) {
            self.give(id, Stack::new(ap::PIERRE_CURLING, 1));
        }
        Ok(())
    }

    /// Le clic droit, la pierre de curling en main : plus on regarde loin, plus elle va vite.
    pub(crate) fn glisser_la_pierre(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let (p, look) = (Vec3::from(c.pos), regard(c));
        let vers = Vec3::new(look.x, 0.0, look.z).normalize_or(Vec3::X);
        // De quatre blocs par seconde, les yeux au sol, a seize, les yeux a l'horizon.
        let force = 4.0 + 12.0 * (1.0 + c.pitch.min(0.0) / 1.0).clamp(0.0, 1.0);
        let de = p + vers * 0.8 + Vec3::Y * 0.1;
        let en_jeu = self.alpes.curlings.iter().position(|k| k.dim == self.dim && k.gens.contains(&Some(id)) && k.commencee);
        if let Some(k) = en_jeu {
            let g = &self.alpes.curlings[k];
            if g.gens[g.tour % g.gens.len()] != Some(id) || g.glisse.is_some() || plat(p, g.maison) < 6.0 {
                self.info(id, &dit("Ce n'est pas à vous, ou vous êtes trop près de la maison.", &[]));
                return;
            }
            self.act(id, shared::proto::act::SWING);
            return self.lancer_la_pierre(k, de, vers * force);
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == ap::PIERRE_CURLING) else { return };
        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        c.inv_dirty = true;
        self.act(id, shared::proto::act::SWING);
        self.spawn_drop(de, vers * force, Stack { n: 1, ..st }, 2.0);
    }

    fn lancer_la_pierre(&mut self, k: usize, de: Vec3, vel: Vec3) {
        let (d, tick) = (self.next_drop, self.tick);
        self.spawn_drop(de, vel, Stack::new(ap::PIERRE_CURLING, 1), f64::MAX);
        self.sound([de.x as i32, de.y as i32, de.z as i32], shared::proto::sound::PISTON, 1);
        let g = &mut self.alpes.curlings[k];
        let qui = g.tour % g.gens.len();
        g.pierres.push((d, qui));
        g.glisse = Some(tick);
    }

    fn jouer_au_curling(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        for k in (0..self.alpes.curlings.len()).rev() {
            if self.alpes.curlings[k].dim != dim {
                continue;
            }
            let maison = self.alpes.curlings[k].maison;
            let partis = self.alpes.curlings[k].gens.iter().flatten().any(|id| !self.du_jeu(*id, dim, maison));
            let g = &mut self.alpes.curlings[k];
            if partis || tick > g.quand + OUBLI {
                let g = self.alpes.curlings.remove(k);
                self.ranger_les_pierres(&g);
                continue;
            }
            if !g.commencee {
                if tick >= g.quand {
                    if g.gens.len() == 1 {
                        g.gens.push(None);
                    }
                    g.commencee = true;
                    let premier = g.gens[0];
                    self.dire_au_bourg(maison, &dit("Première pierre : {}.", &[&self.nom_du_joueur(premier, 0)]));
                }
                continue;
            }
            // Les pierres se poussent l'une l'autre, et ne vieillissent pas.
            let ids: Vec<u32> = g.pierres.iter().map(|p| p.0).collect();
            self.pousser_les_pierres(&ids);
            let g = &self.alpes.curlings[k];
            if let Some(t) = g.glisse {
                let bouge = self.drops.iter().any(|d| ids.contains(&d.id) && d.vel.length() > 0.15);
                if tick < t + 10 || bouge && tick < t + 400 {
                    continue;
                }
                let g = &mut self.alpes.curlings[k];
                (g.glisse, g.quand) = (None, tick);
                g.tour += 1;
                if let Some((d, _)) = ids.last().and_then(|p| self.drops.iter().find(|d| d.id == *p)).map(|d| (plat(d.pos, maison), ())) {
                    self.dire_au_bourg(maison, &dit("La pierre s'arrête à {} m de la maison.", &[&metres((d * 100.0) as u32)]));
                }
                let g = &self.alpes.curlings[k];
                if g.pierres.len() < PIERRES * g.gens.len() {
                    if let Some(id) = g.gens[g.tour % g.gens.len()] {
                        self.info(id, &dit("À vous : visez la laine rouge.", &[]));
                    }
                    continue;
                }
                let g = self.alpes.curlings.remove(k);
                self.compter_la_maison(&g);
                self.ranger_les_pierres(&g);
                continue;
            }
            // Un voisin joue a son tour, d'ou se tient le premier joueur.
            if g.gens[g.tour % g.gens.len()].is_none() && tick > g.quand + 30 {
                let Some(p) = g.gens.iter().flatten().next().and_then(|id| self.clients.get(id)).map(|c| Vec3::from(c.pos)) else { continue };
                let vers = Vec3::new(maison.x - p.x, 0.0, maison.z - p.z);
                let biais = Vec3::new(self.rng.d() - 0.5, 0.0, self.rng.d() - 0.5) * 3.0;
                let but = vers + biais;
                self.lancer_la_pierre(k, p + but.normalize_or(Vec3::X) * 1.2 + Vec3::Y * 0.1, but.normalize_or(Vec3::X) * ((but.length() - 1.2) * shared::physics::FROTTE_GLACE).clamp(3.0, 18.0));
            }
        }
    }

    fn pousser_les_pierres(&mut self, ids: &[u32]) {
        let mut l: Vec<usize> = (0..self.drops.len()).filter(|i| ids.contains(&self.drops[*i].id)).collect();
        l.iter().for_each(|i| self.drops[*i].age = 1.0);
        let mut touchees = Vec::new();
        for a in 0..l.len() {
            for b in 0..l.len() {
                let (i, j) = (l[a], l[b]);
                if i == j {
                    continue;
                }
                let entre = Vec3::new(self.drops[j].pos.x - self.drops[i].pos.x, 0.0, self.drops[j].pos.z - self.drops[i].pos.z);
                let n = entre.normalize_or(Vec3::X);
                let vers = self.drops[i].vel.dot(n) - self.drops[j].vel.dot(n);
                if entre.length() < 0.55 && vers > 0.3 {
                    self.drops[i].vel -= n * vers * 0.95;
                    self.drops[j].vel += n * vers * 0.95;
                    touchees.extend([i, j]);
                }
            }
        }
        l.retain(|i| touchees.contains(i));
        for i in l {
            // Les clients rejouent le mouvement : on leur redit ou elle est et ou elle va.
            let d = &self.drops[i];
            let (pos, m) = (d.pos.to_array(), d.dit());
            self.broadcast(m, None);
            self.sound([pos[0] as i32, pos[1] as i32, pos[2] as i32], shared::proto::sound::PARRY, 1);
        }
    }

    fn compter_la_maison(&mut self, g: &Curling) {
        let mut l: Vec<(f64, usize)> = g.pierres.iter().filter_map(|(d, qui)| self.drops.iter().find(|x| x.id == *d).map(|x| (plat(x.pos, g.maison), *qui))).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(&(d, qui)) = l.first() else { return };
        let points = l.iter().take_while(|x| x.1 == qui).count();
        self.dire_au_bourg(g.maison, &dit("{} gagne avec {} pierre(s) dans la maison ; la meilleure est à {} m.", &[&self.nom_du_joueur(g.gens[qui], qui), &points.to_string(), &metres((d * 100.0) as u32)]));
        if let Some(id) = g.gens[qui] {
            self.gagner_au_jeu(id, "curling");
        }
    }

    fn ranger_les_pierres(&mut self, g: &Curling) {
        for (id, _) in &g.pierres {
            self.drops.retain(|d| d.id != *id);
            self.broadcast(ServerMsg::DropRemove { id: *id }, None);
        }
    }

    // --------------------------------------------------------------------------------------------------- le jass

    /// On s'assied a la table a jass.
    pub(crate) fn a_la_table_de_jass(&mut self, id: u32, p: [i32; 3]) -> bool {
        let (dim, tick) = (self.dim, self.tick);
        if self.alpes.tables.iter().any(|t| t.places.contains(&Some(id))) {
            return true;
        }
        let nom = self.nom_du_joueur(Some(id), 0);
        match self.alpes.tables.iter_mut().find(|t| t.dim == dim && t.pos == p) {
            Some(t) if t.donne.is_some() => {
                // En cours de partie, on prend la place d'un voisin.
                let Some(k) = t.places.iter().position(|x| x.is_none()) else {
                    self.info(id, &dit("La table est pleine.", &[]));
                    return true;
                };
                (t.places[k], t.montree) = (Some(id), false);
            }
            Some(t) => {
                if let Some(k) = t.places.iter().position(|x| x.is_none()) {
                    t.places[k] = Some(id);
                }
            }
            None => self.alpes.tables.push(Table { dim, pos: p, places: [Some(id), None, None, None], donne: None, score: [0; 2], manche: 0, quand: tick + ATTENTE, montree: false }),
        }
        self.dire_au_bourg(centre(p), &dit("{} s'assied à la table de jass. Il reste dix secondes pour prendre une place.", &[&nom]));
        true
    }

    fn a_table(&self, t: &Table, texte: &str) {
        t.places.iter().flatten().for_each(|id| self.tell(*id, texte, INFO));
    }

    fn jouer_la_carte(&mut self, id: u32, n: usize) {
        let mut tables = std::mem::take(&mut self.alpes.tables);
        if let Some(t) = tables.iter_mut().find(|t| t.places.contains(&Some(id))) {
            let place = t.places.iter().position(|x| *x == Some(id)).unwrap_or(0);
            let carte = Carte(n as u8);
            let ok = t.donne.as_ref().is_some_and(|d| d.tour() == Some(place) && d.permises(place).contains(&carte));
            if ok {
                self.poser_la_carte(t, place, carte);
            }
        }
        tables.append(&mut self.alpes.tables);
        self.alpes.tables = tables;
    }

    fn poser_la_carte(&mut self, t: &mut Table, place: usize, carte: Carte) {
        let Some(d) = t.donne.as_mut() else { return };
        let pli = d.poser(carte);
        let nom = |s: &Server, k: usize| s.nom_du_joueur(t.places[k], k);
        self.a_table(t, &dit("{} pose : {}", &[&nom(self, place), &carte.nom()]));
        self.sound(t.pos, shared::proto::sound::BUTTON, 1);
        (t.montree, t.quand) = (false, self.tick + 15);
        let Some((qui, points)) = pli else { return };
        self.a_table(t, &dit("{} prend la levée : {} points.", &[&nom(self, qui), &points.to_string()]));
        t.quand = self.tick + 40;
        let Some(d) = t.donne.as_ref().filter(|d| d.tour().is_none()) else { return };
        t.score[0] += d.points[0];
        t.score[1] += d.points[1];
        t.manche += 1;
        t.donne = None;
        self.a_table(t, &dit("Donne {} sur {} : {} à {}.", &[&t.manche.to_string(), &DONNES.to_string(), &t.score[0].to_string(), &t.score[1].to_string()]));
    }

    fn jouer_au_jass(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        let mut tous = std::mem::take(&mut self.alpes.tables);
        tous.retain_mut(|t| {
            if t.dim != dim {
                return true;
            }
            for k in 0..4 {
                // Qui se leve laisse son jeu a un voisin.
                if t.places[k].is_some_and(|id| !self.clients.get(&id).is_some_and(|c| c.ready && c.dim == dim && c.loin_de(centre(t.pos)) < 12.0)) {
                    (t.places[k], t.montree) = (None, false);
                }
            }
            if t.places.iter().all(|p| p.is_none()) {
                return false;
            }
            if tick < t.quand && !(t.donne.is_none() && t.manche == 0 && t.places.iter().all(|p| p.is_some())) {
                return true;
            }
            if t.donne.is_none() {
                if t.manche >= DONNES {
                    let g = (t.score[1] > t.score[0]) as usize;
                    let noms = [self.nom_du_joueur(t.places[g], g), self.nom_du_joueur(t.places[g + 2], g + 2)];
                    self.a_table(t, &dit("{} et {} gagnent, {} à {}. On se serre la main.", &[&noms[0], &noms[1], &t.score[g].to_string(), &t.score[1 - g].to_string()]));
                    for id in [t.places[g], t.places[g + 2]].into_iter().flatten() {
                        self.gagner_au_jeu(id, "jass");
                    }
                    return false;
                }
                let graine = shared::util::hash(t.pos[0], tick as i32, t.pos[2], t.manche);
                let d = Donne::donner(graine, t.manche as usize % 4);
                let nom = self.nom_du_joueur(t.places[d.ouvre], d.ouvre);
                self.a_table(t, &dit("Atout : {}. {} ouvre.", &[jass::COULEURS[d.atout as usize], &nom]));
                (t.donne, t.montree, t.quand) = (Some(d), false, tick + 20);
                return true;
            }
            let Some(d) = t.donne.as_ref() else { return true };
            let Some(place) = d.tour() else { return true };
            match t.places[place] {
                Some(id) if !t.montree => {
                    let permises = d.permises(place);
                    let mut ligne = String::new();
                    for c in &d.mains[place] {
                        let mot = format!("[{}]", c.nom());
                        ligne += &if permises.contains(c) { shared::texte::event(shared::texte::EV_RUN, &format!("/jeu carte {}", c.0), &mot) } else { format!("§8{mot}§r") };
                        ligne.push(' ');
                    }
                    self.tell(id, &dit("À vous (atout {}). Cliquez une carte :", &[jass::COULEURS[d.atout as usize]]), INFO);
                    self.tell(id, ligne.trim_end(), INFO);
                    (t.montree, t.quand) = (true, tick + 1200);
                }
                _ => {
                    // Un voisin joue ; un joueur qui s'endort aussi.
                    if let Some(c) = d.conseil(place) {
                        self.poser_la_carte(t, place, c);
                    }
                }
            }
            true
        });
        tous.append(&mut self.alpes.tables);
        self.alpes.tables = tous;
    }

    // ---------------------------------------------------------------------------------------- la luge, le slalom

    /// Le poteau de piste le plus proche : sa case, la couleur de sa laine.
    fn poteau(&self, p: Vec3) -> Option<([i32; 3], u8)> {
        let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        let mut mieux: Option<([i32; 3], u8, f64)> = None;
        for z in -4..=4 {
            for x in -4..=4 {
                for y in -2..=4 {
                    let q = [c[0] + x, c[1] + y, c[2] + z];
                    let Some(coul) = self.world.get(q).and_then(|b| shared::dyes::wool_color(b.0)).filter(|k| matches!(*k, VERT | ROUGE | BLEU | BLANC)) else { continue };
                    if !self.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|b| blocks::shape(b.0) == blocks::Shape::Fence) {
                        continue;
                    }
                    let d = plat(centre(q), p);
                    if d <= 4.0 && mieux.is_none_or(|m| d < m.2) {
                        mieux = Some((q, coul, d));
                    }
                }
            }
        }
        mieux.map(|m| (m.0, m.1))
    }

    fn descendre(&mut self) {
        if self.tick % 2 != 0 {
            return;
        }
        let tick = self.tick;
        let glissent: Vec<(u32, Vec3, bool)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim).filter_map(|(id, c)| {
            let luge = c.riding.is_some_and(|r| self.mobs.iter().any(|m| m.id == r && matches!(m.kind, mk::LUGE | mk::BOB)));
            (luge || matches!(shared::suisse::ski::aux_pieds(&c.armor), Some(ap::SKIS | ap::SKIS_LAQUES))).then(|| (*id, Vec3::from(c.pos), luge))
        }).collect();
        for (id, p, luge) in glissent {
            let Some((q, coul)) = self.poteau(p) else { continue };
            let depart = coul == VERT;
            if depart {
                // On part quand on quitte le vert : tant qu'on y est, le temps se remet a zero.
                let cle = format!("{} {} {}", if luge { "luge" } else { "slalom" }, q[0] >> 3, q[2] >> 3);
                if self.alpes.glisses.insert(id, Glisse { depart: tick, cle, luge, portes: 0, manquees: 0, derniere: (q, VERT) }).is_none_or(|g| g.derniere.1 != VERT) {
                    self.info(id, &dit("Au départ… Quand vous quittez le vert, le temps court !", &[]));
                }
                continue;
            }
            let Some(g) = self.alpes.glisses.get_mut(&id) else { continue };
            if g.luge != luge || g.derniere.0 == q {
                continue;
            }
            // Le meme couple de poteaux : rien de neuf.
            let voisin = g.derniere.1 == coul && plat(centre(g.derniere.0), centre(q)) < 9.0;
            if voisin {
                continue;
            }
            if coul != BLANC {
                g.portes += 1;
                g.manquees += (g.derniere.1 == coul) as u32;
                let faute = g.derniere.1 == coul;
                g.derniere = (q, coul);
                let n = g.portes.to_string();
                self.info(id, &if faute { dit("Porte manquée : cinq secondes de plus !", &[]) } else { dit("Porte {}", &[&n]) });
                continue;
            }
            let Some(g) = self.alpes.glisses.remove(&id) else { continue };
            let temps = tick - g.depart + if g.luge { 0 } else { g.manquees as u64 * FAUTE };
            let nom = self.nom_du_joueur(Some(id), 0);
            self.dire_au_bourg(p, &dit("{} passe l'arrivée en {} s, {} porte(s), {} manquée(s).", &[&nom, &secondes(temps), &g.portes.to_string(), &g.manquees.to_string()]));
            // Le meilleur temps de la piste, tous joueurs ensemble.
            if self.vie.records.get(&g.cle).is_none_or(|r| temps < *r as u64) {
                self.vie.records.insert(g.cle.clone(), temps as u32);
                self.dire_au_bourg(p, &dit("C'est le meilleur temps de la piste !", &[]));
                self.gagner_au_jeu(id, if g.luge { "luge" } else { "slalom" });
            }
        }
        // Une descente oubliee ne court plus apres dix minutes.
        self.alpes.glisses.retain(|id, g| self.clients.contains_key(id) && tick < g.depart + 12_000);
    }
}

/// Ce que vaut la jauge apres `t` ticks : de zero a un, et retour.
fn puissance(t: u64) -> f64 {
    let k = (t % JAUGE) as f64 / (JAUGE / 2) as f64;
    1.0 - (k - 1.0).abs()
}
