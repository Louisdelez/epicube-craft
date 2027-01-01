//! Une partie entière de Fallen Kingdoms contre le vrai serveur et le vrai mode (modes/fallenkingdoms), avec deux
//! joueurs : la salle d'attente et le choix du royaume, les bases, les règles avant les assauts, le cœur frappé
//! puis détruit, la déconnexion d'un joueur qui garde sa place, la victoire, et le retour en salle d'attente.
use commun::Ligne;
use shared::chunk::{idx, Chunk};
use shared::mods::Pack;
use shared::proto::{ClientMsg, ServerMsg, PROTOCOL_VERSION};
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::Path;
use std::time::{Duration, Instant};

mod commun;

/// Les attentes sont écrites pour un serveur qui tient ses vingt tours par seconde. Sur les Mac de GitHub, le temps du jeu
/// passe deux à trois fois moins vite (leurs programmes se réveillent en retard) : chacune dure jusqu'à six fois plus.
const PATIENCE: u64 = 6;

struct Bot {
    ligne: Ligne,
    name: &'static str,
    /// Tout ce que le joueur a lu dans son chat et au centre de son écran.
    said: Vec<String>,
    pos: [f64; 3],
    /// Les téléportations reçues, pas encore attendues.
    jumps: Vec<[f64; 3]>,
    /// Blocs changés autour de lui depuis son arrivée.
    changes: HashMap<[i32; 3], u16>,
    chunks: HashMap<(i32, i32), Chunk>,
}

impl Bot {
    fn join(port: u16, name: &'static str) -> Bot {
        let mut bot = Bot { ligne: Ligne::ouvrir(port), name, said: Vec::new(), pos: [0.0; 3], jumps: Vec::new(), changes: HashMap::new(), chunks: HashMap::new() };
        bot.send(ClientMsg::Hello { version: PROTOCOL_VERSION, name: name.into(), view: 2, account: None, platform: 0 });
        bot.wait(&format!("{name} : liste des mods"), 30, |m| matches!(m, ServerMsg::Mods { .. }).then_some(()));
        bot.send(ClientMsg::ModsReady);
        bot.pos = bot.wait(&format!("{name} : entree"), 30, |m| match m {
            ServerMsg::Welcome { spawn, .. } => Some(*spawn),
            _ => None,
        });
        bot
    }

    /// Retient ce qu'un message apprend au joueur.
    fn note(&mut self, msg: &ServerMsg) {
        match msg {
            ServerMsg::Chat { text, .. } | ServerMsg::Info { text } => self.said.push(text.clone()),
            ServerMsg::Teleport { pos } => {
                self.pos = *pos;
                self.jumps.push(*pos);
            }
            ServerMsg::BlockChange { pos, b, .. } => {
                self.changes.insert(*pos, *b as u16);
                if let Some(c) = self.chunks.get_mut(&(pos[0] >> 4, pos[2] >> 4)) {
                    c.b[idx((pos[0] & 15) as usize, pos[1] as usize, (pos[2] & 15) as usize)] = *b;
                }
            }
            ServerMsg::Chunk { cx, cz, data } => {
                if let Some(c) = Chunk::decode(data) {
                    self.chunks.insert((*cx, *cz), c);
                }
            }
            _ => {}
        }
    }

    /// Le bloc à cet endroit, si son tronçon est arrivé.
    fn block(&self, p: [i32; 3]) -> Option<u16> {
        let c = self.chunks.get(&(p[0] >> 4, p[2] >> 4))?;
        Some(c.b[idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize)] as u16)
    }

    fn send(&mut self, msg: ClientMsg) {
        self.ligne.dire(&msg);
    }

    fn say(&mut self, text: &str) {
        self.send(ClientMsg::Chat { text: text.into() });
    }

    /// Lit les messages jusqu'à ce que `pick` rende quelque chose (`secs` secondes du jeu au plus).
    fn wait<T>(&mut self, what: &str, secs: u64, mut pick: impl FnMut(&ServerMsg) -> Option<T>) -> T {
        let end = Instant::now() + Duration::from_secs(secs * PATIENCE);
        while Instant::now() < end {
            let Some(msg) = self.ligne.lire() else { continue };
            self.note(&msg);
            if let Some(v) = pick(&msg) {
                return v;
            }
        }
        panic!("{} n'a jamais recu : {what}\nderniers messages : {:#?}", self.name, &self.said[self.said.len().saturating_sub(15)..]);
    }

    /// Attend une ligne de chat ou d'écran qui contient `part` (y compris parmi celles déjà lues).
    fn hear(&mut self, part: &str, secs: u64) -> String {
        if let Some(line) = self.said.iter().find(|l| l.contains(part)) {
            let line = line.clone();
            self.said.retain(|l| *l != line);
            return line;
        }
        let line = self.wait(&format!("« {part} »"), secs, |m| match m {
            ServerMsg::Chat { text, .. } | ServerMsg::Info { text } if text.contains(part) => Some(text.clone()),
            _ => None,
        });
        self.said.retain(|l| *l != line);
        line
    }

    /// Attend la prochaine téléportation (celles déjà reçues d'abord).
    fn moved(&mut self, what: &str, secs: u64) -> [f64; 3] {
        let end = Instant::now() + Duration::from_secs(secs * PATIENCE);
        while Instant::now() < end {
            if !self.jumps.is_empty() {
                return self.jumps.remove(0);
            }
            self.idle(50);
        }
        panic!("{} n'a jamais ete teleporte : {what}", self.name);
    }

    /// Lit ce qui arrive pendant `ms` millisecondes.
    fn idle(&mut self, ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            if let Some(msg) = self.ligne.lire() {
                self.note(&msg);
            }
        }
    }

    fn at(&mut self, pos: [f64; 3]) {
        self.pos = pos;
        self.send(ClientMsg::Pos { pos, yaw: 0.0, pitch: 0.0, on_ground: true });
    }

    /// Frappe un bloc jusqu'à ce que le serveur le casse ou le refuse : rend vrai s'il est parti.
    fn dig(&mut self, pos: [i32; 3], secs: u64) -> bool {
        self.changes.remove(&pos);
        self.send(ClientMsg::Dig { pos });
        let end = Instant::now() + Duration::from_secs(secs * PATIENCE);
        while Instant::now() < end {
            self.idle(400);
            if let Some(b) = self.changes.remove(&pos) {
                return b == 0;
            }
            self.send(ClientMsg::Dig { pos });
        }
        panic!("{} : le serveur n'a jamais repondu au minage de {pos:?}", self.name);
    }
}

/// Le bloc du cœur, tel que le serveur l'a enregistré pour le mode.
fn heart_id() -> u16 {
    shared::mods::block_by_key("fallenkingdoms:coeur").expect("le mode declare son coeur") as u16
}

#[test]
fn une_partie_de_fallen_kingdoms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // Le monde d'essai va sur le disque de travail (target), pas dans le dossier temporaire du système.
    let dir = root.join("target").join(format!("essai_fallenkingdoms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("mods")).unwrap();
    // Les réglages de l'hôte, raccourcis : trois secondes d'attente, les assauts à vingt-cinq secondes, un cœur de deux
    // coups, deux royaumes proches.
    let reglages = serde_json::json!({
        "reglage.compte_a_rebours": "3", "reglage.grace": "2", "reglage.autres_mondes": "2", "reglage.assauts": "25",
        "reglage.coeur": "2", "reglage.duree": "0", "reglage.distance": "40", "reglage.taille_base": "8",
        "reglage.taille_carte": "80", "reglage.equipes": "2", "reglage.mobs": "non",
    });
    std::fs::write(dir.join("mods").join("fallenkingdoms.json"), reglages.to_string()).unwrap();
    std::fs::write(dir.join("ordres.json"), serde_json::json!({ "ops": ["Bravo"] }).to_string()).unwrap();
    let pack = Pack::from_dir(&root.join("modes").join("fallenkingdoms")).expect("le mode se charge");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut srv = server::start_with_mods(listener, 4242, Some(dir.clone()), server::accounts::Accounts::default(), vec![pack]).unwrap();

    // La salle d'attente : le premier venu y est monté, sans rien en main.
    let mut a = Bot::join(port, "Alpha");
    let spawn = a.pos;
    let lobby = a.moved("Alpha : salle d'attente", 20);
    assert!(lobby[1] > spawn[1] + 20.0, "la salle d'attente est en hauteur : {lobby:?} / {spawn:?}");
    a.hear("Bienvenue dans Fallen Kingdoms", 10);
    // Alpha marche jusqu'au tapis bleu (le deuxième royaume, à l'ouest).
    for k in 1..=12 {
        a.at([lobby[0] - k as f64 * 0.5, lobby[1], lobby[2]]);
        a.idle(60);
    }
    a.hear("Vous rejoindrez le royaume Bleue", 5);

    let mut b = Bot::join(port, "Bravo");
    let lobby_b = b.moved("Bravo : salle d'attente", 20);
    assert!((lobby_b[1] - lobby[1]).abs() < 0.01, "les deux joueurs attendent au même endroit");
    let line = {
        b.say("/royaume rouge");
        b.hear("royaume Rouge", 5)
    };
    assert!(line.contains("Vous rejoindrez"), "{line}");
    // Personne ne casse la salle d'attente.
    a.idle(200);

    // Le départ : chacun dans le royaume qu'il a choisi, posé dans sa base.
    a.hear("c'est parti", 20);
    a.hear("Vous etes dans l'equipe Bleue", 5);
    b.hear("Vous etes dans l'equipe Rouge", 10);
    let home_a = a.moved("Alpha : sa base", 10);
    let home_b = b.moved("Bravo : sa base", 10);
    assert!(home_a[1] < lobby[1] - 10.0, "on descend de la salle d'attente");
    let gap = ((home_a[0] - home_b[0]).powi(2) + (home_a[2] - home_b[2]).powi(2)).sqrt();
    assert!(gap > 60.0, "les deux bases sont loin l'une de l'autre : {gap}");
    a.at(home_a);
    b.at(home_b);

    // La base d'Alpha est bâtie : son cœur est à trois blocs de son point d'apparition, un bloc au-dessus du sol. (Le
    // terrain arrive quand il peut.)
    let ground = home_a[1].floor() as i32;
    let (ax, az) = (home_a[0].floor() as i32, home_a[2].floor() as i32);
    let end = Instant::now() + Duration::from_secs(10 * PATIENCE);
    let heart = loop {
        a.idle(500);
        b.idle(500);
        let vu = [[3, 0], [-3, 0], [0, 3], [0, -3]].map(|d| [ax + d[0], ground, az + d[1]]).into_iter().find(|p| a.block(*p) == Some(heart_id()));
        if let Some(p) = vu {
            break p;
        }
        assert!(Instant::now() < end, "pas de coeur autour de {home_a:?}");
    };
    assert_ne!(a.block([heart[0], ground - 1, heart[2]]), Some(0), "le coeur repose sur le sol");

    // Le chat va au royaume ; « ! » le donne à tous.
    a.say("on garde le coeur");
    a.hear("[Bleue] Alpha : on garde le coeur", 5);
    a.say("!bonne chance");
    b.hear("[Tous] Alpha (Bleue) : bonne chance", 5);
    assert!(!b.said.iter().any(|l| l.contains("on garde le coeur")), "Bravo n'entend pas le chat du royaume Bleue");

    // Avant les assauts, la base d'Alpha est intouchable pour Bravo : son cœur ne bouge pas.
    let near = [heart[0] as f64 + 0.5, heart[1] as f64, heart[2] as f64 + 1.5];
    b.say(&format!("/tp Bravo {} {} {}", near[0], near[1], near[2]));
    b.moved("Bravo : /tp pres du coeur d'Alpha", 10);
    b.at(near);
    b.idle(500);
    assert_ne!(b.block([heart[0], ground + 1, heart[2] + 1]), Some(shared::blocks::WATER as u16), "la base d'Alpha est au fond de l'eau");
    assert!(!b.dig(heart, 15), "le coeur tient avant les assauts");
    b.hear("Les assauts ne sont pas encore ouverts", 5);

    // Alpha se déconnecte avant les assauts : il garde sa place.
    drop(a);
    b.hear("s'est deconnecte : il garde sa place", 10);
    let mut a = Bot::join(port, "Alpha");
    b.hear("Alpha revient dans la partie", 10);
    a.idle(300);

    // Les assauts : deux coups, et le cœur d'Alpha tombe.
    b.hear("Les assauts sont ouverts", 30);
    b.at(near);
    let first = b.dig(heart, 15);
    assert!(!first, "un premier coup ne suffit pas");
    b.hear("Le coeur du royaume Bleue est attaque ! (1 / 2)", 10);
    a.hear("Votre coeur est attaque", 10);
    // Comme un joueur qui garde le clic enfoncé : le serveur veut le temps de casse du bloc entre deux coups.
    b.idle(3000);
    let second = b.dig(heart, 15);
    assert!(second, "le second coup abat le coeur ; derniers messages : {:#?}", &b.said[b.said.len().saturating_sub(15)..]);
    b.hear("est tombe : ses joueurs n'ont plus qu'une vie", 10);

    // Son cœur tombé, Alpha qui part est éliminé : le royaume Rouge gagne.
    drop(a);
    b.hear("Alpha est elimine", 10);
    b.hear("L'equipe Rouge remporte la partie de Fallen Kingdoms", 10);

    // Vingt secondes plus tard, retour en salle d'attente pour la partie suivante.
    b.hear("Retour en salle d'attente", 30);
    let back = b.moved("Bravo : retour en salle d'attente", 10);
    assert!((back[1] - lobby[1]).abs() < 0.01 && (back[0] - lobby[0]).abs() < 0.01, "retour au même endroit : {back:?} / {lobby:?}");

    drop(b);
    srv.stop();
    shared::mods::clear_content();
    let _ = std::fs::remove_dir_all(&dir);
}

/// Chaque bloc que le mode pose et chaque objet qu'il donne existe sous ce nom (un nom inconnu ferait échouer la
/// construction de la carte).
#[test]
fn les_mots_du_mode_existent() {
    use shared::commands::{block_from, item_from, item_word};
    let blocs = [
        "paroi_shoji", "pierre_de_muraille", "planches_de_hinoki", "tatami", "bois_laque_vermillon", "lanterne_andon", "terre", "herbe", "pierre",
        "minerai_de_charbon", "minerai_de_fer", "minerai_d_or", "minerai_de_diamant", "feuillage_de_sakura", "tronc_de_sakura", "etabli",
        "fourneau_kamado", "lanterne_de_papier", "fourrure_rouge", "fourrure_bleue", "fourrure_verte", "fourrure_jaune", "fourrure_orange",
        "fourrure_magenta", "coffre_tansu",
    ];
    let manquants: Vec<_> = blocs.iter().filter(|w| block_from(w).is_none()).collect();
    assert!(manquants.is_empty(), "blocs inconnus : {manquants:?}");
    let objets = [
        "katana_en_pierre", "pioche_en_pierre", "hache_ono_en_pierre", "onigiri", "planches_de_hinoki", "pomme", "lanterne_de_papier",
        "echelle_de_corde", "pelle_en_fer", "katana_en_diamant", "cuirasse_do_de_fer", "casque_kabuto_de_fer", "lingot_d_or", "arc_yumi",
        "fleche", "feux_d_artifice", "diamant",
    ];
    let manquants: Vec<_> = objets.iter().filter(|w| item_from(w).is_none()).collect();
    assert!(manquants.is_empty(), "objets inconnus : {manquants:?}");
    // Les mots que le mode compare à ce qu'il lit dans le monde.
    assert_eq!(item_word(shared::blocks::CHEST as shared::items::Id), "coffre_tansu");
    assert_eq!(item_word(shared::blocks::EXPLOSIVE as shared::items::Id), "feux_d_artifice");
    assert!(item_word(shared::blocks::ROPE_LADDER as shared::items::Id).starts_with("echelle"));
    assert!(item_word(shared::blocks::TORCH as shared::items::Id).starts_with("lanterne"));
}
