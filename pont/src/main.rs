//! Le pont d'Epicube Craft : il fait entrer dans une partie des joueurs dont la plateforme ne sait parler
//! que le web. Une experience Roblox, par exemple, ne peut ouvrir aucune connexion directe : son serveur
//! envoie ici, quelques fois par seconde, ce que font ses joueurs, et recoit en retour ce qui a change
//! dans le monde. Pour la partie, chaque joueur du pont est un joueur comme un autre.
//!
//! Regles que le pont applique lui-meme, pour proteger les joueurs des deux cotes :
//! - aucun texte libre ne le traverse : seulement des phrases toutes faites, designees par leur numero ;
//! - aucun nom ne le traverse : les joueurs du pont portent un nom neutre dans la partie, et la partie
//!   ne lui donne les autres joueurs que par leur numero ;
//! - aucune voix ne le traverse ;
//! - il n'obeit qu'a qui presente sa cle (variable PONT_CLE).
mod maille;
mod palette;

use base64::Engine;
use maille::{World, SECTIONS};
use serde_json::{json, Value};
use shared::chunk::Chunk;
use shared::proto::{chat, read_msg, write_msg, ClientMsg, ServerMsg, PROTOCOL_VERSION};
use std::collections::{HashMap, HashSet};
use std::io::{BufReader, BufWriter, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Les phrases que les joueurs peuvent echanger a travers le pont. Leur ordre est leur numero : il ne
/// change jamais, on n'ajoute qu'a la fin.
pub const PHRASES: [&str; 12] = [
    "Bonjour !",
    "Suis-moi",
    "J'arrive",
    "Attends-moi",
    "Par ici",
    "Bien joué !",
    "Merci",
    "Oui",
    "Non",
    "À l'aide !",
    "Attention !",
    "Au revoir",
];

/// Les modes de jeu que l'experience sait nommer, par leur identifiant dans l'annuaire. Comme les
/// phrases, ils voyagent par leur numero (leurs noms sont ecrits dans l'experience) ; un mode absent
/// de la liste devient « un autre mode ». L'ordre ne change jamais, on n'ajoute qu'a la fin.
pub const MODES: [&str; 33] = [
    "survie", "creatif", "ageofempire", "arrow", "bedwars", "buildwar", "catchthecow", "chaos", "discosheep", "domination", "epicsmash",
    "faction", "fallenkingdoms", "fightclub", "gladiators", "hungergames", "icerunner", "kingofthehill", "moutron", "payday", "pitchout",
    "pvpswap", "rush", "sheepwars", "skyfall", "skywars", "smp", "survivor", "teamfortress", "totem", "uhc", "uhcrun", "uhctheme",
];

/// Le numero d'un mode de jeu, -1 pour un mode que l'experience ne connait pas.
fn mode_index(mode: &str) -> i64 {
    MODES.iter().position(|m| *m == mode).map_or(-1, |i| i as i64)
}

/// Parties au plus dans la liste donnee a l'experience.
const LIST_MAX: usize = 60;

/// Les parties d'essai (PONT_PARTIE) : « adresse » ou « adresse@mode », separees par des virgules. Elles
/// prennent la place de l'annuaire, sous les noms essai-1, essai-2...
fn test_parties(spec: &str) -> Vec<(String, String)> {
    spec.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| match s.split_once('@') {
            Some((addr, mode)) => (addr.to_string(), mode.to_string()),
            None => (s.to_string(), "survie".to_string()),
        })
        .collect()
}

/// Un joueur du pont que l'on n'entend plus pendant ce delai quitte la partie.
const SILENCE: Duration = Duration::from_secs(20);
/// Tranches du monde donnees par echange, au plus : le reste attend le suivant.
const SECTIONS_PER_TURN: usize = 40;
/// Distance de vue demandee a la partie pour un joueur du pont, en morceaux.
const VIEW: u8 = 4;
/// En hauteur, on ne donne que les tranches a moins de tant de blocs d'un joueur : les grottes profondes
/// et les cimes lointaines feraient des dizaines de milliers de pieces pour rien.
const REACH_UP: f64 = 56.0;

/// La connexion d'un joueur a la partie : un fil qui lit, un fil qui ecrit.
struct Link {
    tx: Sender<ClientMsg>,
    rx: Receiver<ServerMsg>,
}

fn connect(addr: &str) -> std::io::Result<Link> {
    // « adresse#salle » : une partie relayee par Epicube Hub.
    let (host, room) = addr.split_once('#').map_or((addr, None), |(h, r)| (h, Some(r)));
    let mut stream = TcpStream::connect(host)?;
    stream.set_nodelay(true)?;
    if let Some(room) = room {
        stream.write_all(format!("JOIN {room}\n").as_bytes())?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        let mut reply = [0u8; 3];
        if stream.read_exact(&mut reply).is_err() || &reply != b"OK\n" {
            return Err(std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "partie hors ligne"));
        }
        stream.set_read_timeout(None)?;
    }
    let read_half = stream.try_clone()?;
    let (in_tx, in_rx) = mpsc::channel::<ServerMsg>();
    std::thread::spawn(move || {
        let mut r = BufReader::new(read_half);
        while let Ok(msg) = read_msg::<_, ServerMsg>(&mut r) {
            if in_tx.send(msg).is_err() {
                break;
            }
        }
    });
    let (out_tx, out_rx) = mpsc::channel::<ClientMsg>();
    std::thread::spawn(move || {
        let mut w = BufWriter::new(stream);
        while let Ok(msg) = out_rx.recv() {
            if write_msg(&mut w, &msg).is_err() {
                break;
            }
        }
    });
    Ok(Link { tx: out_tx, rx: in_rx })
}

struct Player {
    /// La connexion, une fois etablie ; d'ici la, le resultat de la tentative.
    link: Option<Link>,
    pending: Option<Receiver<Result<Link, String>>>,
    /// Son numero dans la partie, une fois accueilli.
    id: Option<u32>,
    /// Morceaux, joueurs et creatures que la partie lui montre.
    chunks: HashSet<(i32, i32)>,
    players: HashSet<u32>,
    mobs: HashSet<u32>,
    pos: [f64; 3],
    /// Le monde ou il se trouve : 0 la surface, 1 Yomi, 2 Takamagahara.
    dim: u8,
    /// Les modes de la partie livres avec le jeu, reconnus a leur empreinte : seuls leurs ecrans passent.
    livres: HashSet<String>,
    /// Ce qui ne concerne que lui, a rendre au prochain echange.
    out: Vec<Value>,
    seen: Instant,
    gone: bool,
    /// Ou la partie vient de l'envoyer, et quand : les positions d'avant, encore en route depuis Roblox, ne
    /// doivent pas l'y ramener (un mode le croirait tombe dans le vide).
    sent_to: Option<([f64; 3], Instant)>,
    /// Effets montres par Roblox (1 : poison, 2 : faim), tires de la liste que la partie envoie.
    fx: u8,
}

#[derive(Clone, Copy, PartialEq)]
struct Body {
    kind: u8,
    pos: [f64; 3],
    yaw: f64,
    /// Inclinaison du regard (joueurs), et une creature petite (petit d'animal).
    pitch: f64,
    baby: bool,
    /// Le monde ou il se trouve.
    dim: u8,
    /// L'apparence d'une creature de mod (0 : celle de sa creature de base).
    skin: u8,
    /// L'etat visible d'une barque : le bois de son essence.
    state: i16,
}

/// Le serveur d'une experience, relie a une partie : ses joueurs, et le monde tel qu'il lui a ete donne.
struct Session {
    party: String,
    players: HashMap<String, Player>,
    /// Un monde par dimension (surface, Yomi, Takamagahara) : chaque joueur voit celui ou il se trouve.
    worlds: HashMap<u8, World>,
    /// Tranches a redessiner, et empreinte de ce qui a deja ete donne pour chacune : (monde, x, z, tranche).
    dirty: HashSet<(u8, i32, i32, i32)>,
    given: HashMap<(u8, i32, i32, i32), u64>,
    /// Les autres joueurs de la partie et ses creatures : etat courant, et dernier etat donne.
    others: HashMap<u32, Body>,
    others_given: HashMap<u32, Body>,
    mobs: HashMap<u32, Body>,
    mobs_given: HashMap<u32, Body>,
    /// Noms des autres joueurs, pour reconnaitre qui dit une phrase toute faite. Ils ne sortent pas d'ici.
    names: HashMap<String, u32>,
    platforms: HashMap<u32, u8>,
    time: Option<f64>,
    out: Vec<Value>,
    /// Derniere tenue donnee de chaque joueur.
    gear: HashMap<u32, Value>,
    /// Objets au sol et projectiles deja annonces.
    drops: HashSet<u32>,
    projs: HashSet<u32>,
    seen: Instant,
    counter: u32,
}

#[derive(Default)]
struct State {
    /// Chaque session a son propre verrou : un echange (et son maillage) ne bloque plus les autres sessions.
    sessions: HashMap<String, std::sync::Arc<Mutex<Session>>>,
    next: u64,
}

fn hash(data: &[u8]) -> u64 {
    // FNV-1a : il suffit de savoir si une tranche a change.
    data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3)) | 1
}

/// Les modes livres avec le jeu et leur empreinte (fichier ecrit par l'outil `ecrire_les_modes_roblox`).
mod livres;

fn hex(h: &[u8]) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Un texte d'un mode, ou chaque nom de joueur (en mot entier) devient « Explorateur N ».
fn neutral(names: &HashMap<String, u32>, text: &str) -> String {
    let mut list: Vec<(&String, &u32)> = names.iter().filter(|(n, _)| !n.is_empty()).collect();
    list.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    let mut out = text.to_string();
    for (name, id) in list {
        let mut done = String::new();
        let mut rest = out.as_str();
        while let Some(at) = rest.find(name.as_str()) {
            let before = rest[..at].chars().next_back();
            let after = rest[at + name.len()..].chars().next();
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
            done.push_str(&rest[..at]);
            if edge(before) && edge(after) {
                done.push_str(&format!("Explorateur {id}"));
            } else {
                done.push_str(name);
            }
            rest = &rest[at + name.len()..];
        }
        done.push_str(rest);
        out = done;
    }
    out
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

impl Session {
    fn new(party: String) -> Session {
        Session {
            party,
            players: HashMap::new(),
            worlds: HashMap::new(),
            dirty: HashSet::new(),
            given: HashMap::new(),
            others: HashMap::new(),
            others_given: HashMap::new(),
            mobs: HashMap::new(),
            mobs_given: HashMap::new(),
            names: HashMap::new(),
            platforms: HashMap::new(),
            time: None,
            out: Vec::new(),
            gear: HashMap::new(),
            drops: HashSet::new(),
            projs: HashSet::new(),
            seen: Instant::now(),
            counter: 0,
        }
    }

    /// Un joueur de l'experience entre dans la partie, sous un nom neutre.
    fn enter(&mut self, token: &str) {
        if self.players.contains_key(token) || self.players.len() >= 64 {
            return;
        }
        self.counter += 1;
        // Rien de ce que le joueur a choisi ou porte ailleurs : un nom que le pont fabrique.
        let salt = hash(token.as_bytes()) % 9000 + 1000;
        let name = format!("Roblox_{salt}");
        let (tx, rx) = mpsc::channel();
        let addr = self.party.clone();
        std::thread::spawn(move || {
            let made = connect(&addr).map_err(|e| e.to_string()).inspect(|link| {
                let _ = link.tx.send(ClientMsg::Hello { version: PROTOCOL_VERSION, name, view: VIEW, account: None, platform: shared::proto::platform::ROBLOX });
            });
            let _ = tx.send(made);
        });
        self.players.insert(
            token.to_string(),
            Player { link: None, pending: Some(rx), id: None, chunks: HashSet::new(), players: HashSet::new(), mobs: HashSet::new(), pos: [0.0; 3], dim: 0, livres: HashSet::new(), out: Vec::new(), seen: Instant::now(), gone: false, sent_to: None, fx: 0 },
        );
    }

    fn mark(&mut self, dim: u8, cx: i32, cz: i32, sy: i32) {
        if (0..SECTIONS).contains(&sy) && self.worlds.get(&dim).is_some_and(|w| w.contains_key(&(cx, cz))) {
            self.dirty.insert((dim, cx, cz, sy));
        }
    }

    /// Lit ce que la partie a dit a chacun des joueurs du pont, et tient a jour le monde commun.
    fn listen(&mut self) {
        let tokens: Vec<String> = self.players.keys().cloned().collect();
        let own: HashSet<u32> = self.players.values().filter_map(|p| p.id).collect();
        for token in tokens {
            let mut msgs = Vec::new();
            {
                let p = self.players.get_mut(&token).expect("joueur");
                if let Some(rx) = &p.pending {
                    match rx.try_recv() {
                        Ok(Ok(link)) => (p.link, p.pending) = (Some(link), None),
                        Ok(Err(_)) | Err(TryRecvError::Disconnected) => {
                            p.pending = None;
                            p.gone = true;
                            p.out.push(json!(["x", "injoignable"]));
                        }
                        Err(TryRecvError::Empty) => {}
                    }
                }
                if let Some(link) = &p.link {
                    loop {
                        match link.rx.try_recv() {
                            Ok(m) => msgs.push(m),
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => {
                                if !p.gone {
                                    p.gone = true;
                                    p.out.push(json!(["x", "perdue"]));
                                }
                                break;
                            }
                        }
                    }
                }
            }
            for msg in msgs {
                self.hear(&token, msg, &own);
            }
        }
    }

    fn hear(&mut self, token: &str, msg: ServerMsg, own: &HashSet<u32>) {
        // Un message du script d'un mode a son ecran : seulement d'un mode livre avec le jeu (son texte est
        // celui du jeu), et les noms des joueurs y deviennent des noms neutres.
        if let ServerMsg::ModMsg { mod_id, name, data } = &msg {
            let data = neutral(&self.names, data);
            if let Some(p) = self.players.get_mut(token) {
                if p.livres.contains(mod_id) && name.len() <= 32 && data.len() <= 4096 {
                    p.out.push(json!(["mm", mod_id, name, data]));
                }
            }
            return;
        }
        let Some(p) = self.players.get_mut(token) else { return };
        match msg {
            ServerMsg::Welcome { id, spawn, time, dim, .. } => {
                p.id = Some(id);
                p.pos = spawn;
                p.dim = dim;
                p.out.push(json!(["dim", dim]));
                p.out.push(json!(["w", id, round(spawn[0]), round(spawn[1]), round(spawn[2])]));
                self.time = Some(time);
                // Un joueur du pont n'est pas un « autre joueur » pour l'experience : elle a deja son personnage.
                self.others.remove(&id);
            }
            // Les mods de la partie : leurs blocs s'afficheront d'une couleur neutre. On entre sans les telecharger.
            // Ceux qui sont livres avec le jeu, tels quels, ont leur ecran dans l'experience.
            ServerMsg::Mods { mods, content, tiles } => {
                p.livres = mods.iter().filter(|m| livres::LIVRES.iter().any(|(id, h)| *id == m.id && *h == hex(&m.hash))).map(|m| m.id.clone()).collect();
                let mut ids: Vec<&String> = p.livres.iter().collect();
                ids.sort();
                p.out.push(json!(["mods", ids]));
                // L'apparence de leurs blocs (« mode/fichier.png » pour une image du mode, un numero pour une
                // texture du jeu) et de leurs creatures (taille, teinte) : l'experience a les memes images.
                let own = |key: &str| key.split(':').next().is_some_and(|m| p.livres.contains(m));
                let tile = |t: u16| match tiles.iter().find(|d| d.tile == t) {
                    Some(d) if p.livres.contains(&d.mod_id) => json!(format!("{}/{}", d.mod_id, d.file)),
                    Some(_) => json!(0),
                    None => json!(t),
                };
                let blocks: Vec<Value> = content.blocks.iter().filter(|b| own(&b.key)).map(|b| json!([b.id, tile(b.tiles[0]), tile(b.tiles[1]), tile(b.tiles[2])])).collect();
                let mobs: Vec<Value> = content.mobs.iter().filter(|m| own(&m.key)).map(|m| json!([m.id, round(m.scale as f64), m.color[0], m.color[1], m.color[2]])).collect();
                p.out.push(json!(["mb", blocks, mobs]));
                if let Some(link) = &p.link {
                    let _ = link.tx.send(ClientMsg::ModsReady);
                }
            }
            // Le pouls : on repond, le serveur connait ainsi la latence du joueur de l'experience.
            ServerMsg::Ping { n } => {
                if let Some(link) = &p.link {
                    let _ = link.tx.send(ClientMsg::Pong { n });
                }
            }
            ServerMsg::Refused { .. } => {
                p.gone = true;
                // La raison est un texte libre de la partie : elle ne traverse pas.
                p.out.push(json!(["x", "refuse"]));
            }
            ServerMsg::Chunk { cx, cz, data } => {
                p.chunks.insert((cx, cz));
                let dim = p.dim;
                if let Some(c) = Chunk::decode(&data) {
                    self.worlds.entry(dim).or_default().insert((cx, cz), c);
                    for sy in 0..SECTIONS {
                        self.dirty.insert((dim, cx, cz, sy));
                    }
                    // Les voisins montraient peut-etre un flanc que ce morceau vient cacher, ou l'inverse.
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        for sy in 0..SECTIONS {
                            self.mark(dim, cx + dx, cz + dz, sy);
                        }
                    }
                }
            }
            ServerMsg::Unload { cx, cz } => {
                p.chunks.remove(&(cx, cz));
            }
            ServerMsg::BlockChange { pos, b, m } => {
                let (cx, cz) = (pos[0] >> 4, pos[2] >> 4);
                let dim = p.dim;
                if let Some(c) = self.worlds.get_mut(&dim).and_then(|w| w.get_mut(&(cx, cz))) {
                    if (0..shared::chunk::H as i32).contains(&pos[1]) {
                        let i = shared::chunk::idx((pos[0] & 15) as usize, pos[1] as usize, (pos[2] & 15) as usize);
                        // Chaque joueur du pont recoit le meme changement : le son ne part qu'au premier.
                        if c.b[i] != b {
                            self.out.push(json!(["bc", pos[0], pos[1], pos[2], c.b[i], b, dim]));
                        }
                        (c.b[i], c.m[i]) = (b, m);
                    }
                }
                // La tranche du bloc, et celles qu'il touche.
                let sy = pos[1] >> 4;
                self.mark(dim, cx, cz, sy);
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    let (x, y, z) = (pos[0] + dx, pos[1] + dy, pos[2] + dz);
                    self.mark(dim, x >> 4, z >> 4, y >> 4);
                }
            }
            ServerMsg::PlayerJoin { id, name, platform, .. } => {
                self.names.insert(name, id);
                self.platforms.insert(id, platform);
            }
            ServerMsg::PlayerPos { id, pos, yaw, pitch } => {
                if !own.contains(&id) {
                    p.players.insert(id);
                    // Pour un joueur, le « genre » est sa plateforme : l'experience affiche le logo qui convient.
                    let kind = self.platforms.get(&id).copied().unwrap_or(0);
                    self.others.insert(id, Body { kind, pos, yaw, pitch, baby: false, dim: p.dim, skin: 0, state: 0 });
                }
            }
            ServerMsg::PlayerLeave { id } | ServerMsg::PlayerHide { id } => {
                p.players.remove(&id);
            }
            ServerMsg::MobSpawn { id, kind, skin, pos, yaw, baby } => {
                p.mobs.insert(id);
                // Une creature annoncee de nouveau (elle a grandi) garde l'etat deja connu.
                let state = self.mobs.get(&id).map_or(0, |m| m.state);
                self.mobs.insert(id, Body { kind, pos, yaw, pitch: 0.0, baby, dim: p.dim, skin, state });
            }
            // Le bois d'une barque : Roblox teinte son modele. Les autres etats (meche, toison...) s'arretent ici.
            ServerMsg::MobState { id, state } => {
                if let Some(m) = self.mobs.get_mut(&id).filter(|m| shared::mobs::is_boat(m.kind)) {
                    m.state = state;
                }
            }
            ServerMsg::MobPos { id, pos, yaw } => {
                if let Some(m) = self.mobs.get_mut(&id) {
                    (m.pos, m.yaw) = (pos, yaw);
                }
            }
            ServerMsg::MobRemove { id } => {
                p.mobs.remove(&id);
            }
            ServerMsg::Time { time, .. } => self.time = Some(time),
            ServerMsg::Teleport { pos } => {
                p.pos = pos;
                p.sent_to = Some((pos, Instant::now()));
                p.out.push(json!(["tp", round(pos[0]), round(pos[1]), round(pos[2])]));
            }
            // Un autre monde (Yomi, Takamagahara, ou le retour a la surface) : ce joueur n'y voit plus rien
            // de l'ancien ; la partie va lui en donner les morceaux.
            // Le meme monde, renvoye : une nouvelle origine pour le client du jeu, rien a changer ici.
            ServerMsg::Dimension { dim, pos } if dim == p.dim => {
                p.pos = pos;
                p.sent_to = Some((pos, Instant::now()));
                p.out.push(json!(["tp", round(pos[0]), round(pos[1]), round(pos[2])]));
            }
            ServerMsg::Dimension { dim, pos } => {
                p.dim = dim;
                p.chunks.clear();
                p.players.clear();
                p.mobs.clear();
                p.pos = pos;
                p.out.push(json!(["dim", dim]));
                p.sent_to = Some((pos, Instant::now()));
                p.out.push(json!(["tp", round(pos[0]), round(pos[1]), round(pos[2])]));
            }
            // Vie, faim, air (sous l'eau) et effets (1 : poison, 2 : faim). Roblox ne connait que ces deux-la.
            ServerMsg::Stats { hp, hunger, air, .. } => p.out.push(json!(["h", round(hp), round(hunger), round(air), p.fx])),
            ServerMsg::Effects { list } => {
                use shared::effects as fx;
                p.fx = list.iter().any(|e| e.0 == fx::POISON) as u8 | (list.iter().any(|e| e.0 == fx::HUNGER) as u8) << 1;
            }
            ServerMsg::Inventory { inv, cursor, armor, craft, craft_out, .. } => {
                // Le sac (les neuf premieres cases sont la barre rapide), ce que tient le curseur, l'armure
                // portee, la grille de fabrication et ce qu'elle donne. Pour chaque case : l'objet, son nombre,
                // et s'il y a lieu son usure et ses enchantements, en nombres. Les noms sont dans l'experience.
                let bag: Vec<Value> = inv.iter().take(36).map(cell).collect();
                let armor: Vec<Value> = armor.iter().take(4).map(cell).collect();
                // L'enclume : ce que donneraient les deux objets poses, et son prix en niveaux (comme le jeu le
                // calcule de son cote).
                let forge = shared::ench::anvil(craft.first().copied().flatten(), craft.get(1).copied().flatten(), false)
                    .map_or(json!(0), |f| json!([f.cost, f.out.ench.list().iter().map(|(e, l)| json!([e, l])).collect::<Vec<_>>()]));
                let craft: Vec<Value> = craft.iter().take(9).map(cell).collect();
                p.out.push(json!(["i", bag, cell(&cursor), armor, craft, cell(&craft_out), forge]));
            }
            // Une fenetre s'ouvre ou se ferme : 0 aucune, 1 le sac, 2 l'etabli, 3 le four, 4 un coffre, 5 un
            // marchand, 6 l'autel d'enchantement, 7 l'enclume, 8 la meule, 9 l'alambic, 10 le metier a tisser, 11 le
            // tansu double, 12 l'ishikiri-dai.
            ServerMsg::Window { kind } => {
                use shared::proto::WindowKind as W;
                let n = match kind {
                    W::None => 0,
                    W::Inventory => 1,
                    W::Table => 2,
                    W::Furnace => 3,
                    // Distributeurs et tremie : la fenetre du coffre, avec moins de cases.
                    // Le harnachement d'une monture aussi : la selle, le bajo, la malle en sont les premieres cases.
                    W::Chest | W::Dispenser | W::Hopper | W::Crafter | W::Mount | W::Pack | W::Llama | W::Camel => 4,
                    W::Trade => 5,
                    W::Enchant => 6,
                    W::Anvil => 7,
                    W::Grindstone => 8,
                    W::Brewing => 9,
                    W::Loom => 10,
                    W::BigChest => 11,
                    // La tailleuse : Roblox ne la montre pas encore (comme le metier et la meule).
                    W::Stonecutter => 12,
                    W::Smithing => 13,
                    W::Beacon => 14,
                    // L'ezu-dai : Roblox ne la montre pas encore.
                    W::Cartography => 15,
                };
                p.out.push(json!(["f", n]));
            }
            // Le conteneur ouvert (four, coffre) et, pour le four, la flamme et la cuisson.
            ServerMsg::Container { slots, progress } => {
                let slots: Vec<Value> = slots.iter().take(54).map(cell).collect();
                p.out.push(json!(["ct", slots, round(progress[0]), round(progress[1])]));
            }
            // Les offres d'un marchand. Son titre est un texte de la partie : il reste ici.
            ServerMsg::Trades { offers, .. } => {
                // Le prix du jour, ce qu'il donne, le second article demande, et si l'offre est epuisee.
                let offers: Vec<Value> = offers.iter().take(10).map(|o| json!([cell(&Some(o.cost)), cell(&Some(o.out)), cell(&o.cost2), o.sold_out])).collect();
                p.out.push(json!(["tr", offers]));
            }
            // Les trois offres de l'autel : leur prix en niveaux, et l'enchantement montre (numero, niveau).
            ServerMsg::Offers { offers, shelves } => {
                let offers: Vec<Value> = offers.iter().take(3).map(|o| json!([o.cost, o.shown.0, o.shown.1])).collect();
                p.out.push(json!(["of", offers, shelves]));
            }
            ServerMsg::Xp { level, progress } => p.out.push(json!(["xp", level, round(progress as f64)])),
            // La vie du boss (de 0 a 1), ou plus de boss ; le chariot ou l'on monte ; le bouclier brise.
            ServerMsg::Boss { hp, kind } => p.out.push(json!(["bs", hp.map(round), kind])),
            // La barre du raid : son avancement et son titre (rien : plus de barre).
            ServerMsg::RaidBar { bar } => p.out.push(match bar {
                Some((progress, title)) => json!(["rd", round(progress as f64), title]),
                None => json!(["rd", Value::Null, Value::Null]),
            }),
            ServerMsg::Ride { id } => p.out.push(json!(["ri", id])),
            ServerMsg::ShieldDown { secs } => p.out.push(json!(["sd", round(secs as f64)])),
            // Le mode de jeu du joueur : le creatif a sa palette et n'a ni vie ni faim a l'ecran.
            ServerMsg::Rules { mode, rules } => p.out.push(json!(["mo", mode, rules.hardcore, rules.difficulty, rules.cheats])),
            ServerMsg::Knock { vel } => p.out.push(json!(["k", round(vel[0]), round(vel[1]), round(vel[2])])),
            // Une phrase d'un autre joueur ne passe que si c'est, mot pour mot, l'une des phrases toutes faites.
            ServerMsg::Chat { text, kind } if kind == chat::SAY => {
                if let Some((name, said)) = text.strip_prefix('<').and_then(|t| t.split_once("> ")) {
                    if let (Some(id), Some(k)) = (self.names.get(name), PHRASES.iter().position(|p| *p == said)) {
                        if !own.contains(id) {
                            let line = json!(["c", id, k]);
                            if !self.out.contains(&line) {
                                self.out.push(line);
                            }
                        }
                    }
                }
            }
            // Les sons de la partie, pour que l'experience les joue comme le jeu : par leur numero, ou par leur
            // nom de fichier (un identifiant, jamais affiche). Chaque joueur du pont les recoit : une fois suffit.
            ServerMsg::Sound { pos, kind, pitch } => {
                let line = json!(["snd", pos[0], pos[1], pos[2], kind, pitch, p.dim]);
                if !self.out.contains(&line) {
                    self.out.push(line);
                }
            }
            // Les objets poses au sol et les projectiles : chacun une fois, quel que soit le joueur du pont qui le
            // voit. L'experience les fait tomber et voler comme le jeu.
            ServerMsg::DropSpawn { id, pos, vel, item, .. } => {
                if self.drops.insert(id) {
                    self.out.push(json!(["d", id, round(pos[0]), round(pos[1]), round(pos[2]), round(vel[0]), round(vel[1]), round(vel[2]), item, p.dim]));
                }
            }
            ServerMsg::DropRemove { id } => {
                if self.drops.remove(&id) {
                    self.out.push(json!(["dr", id]));
                }
            }
            ServerMsg::ProjSpawn { id, pos, vel, kind } => {
                // La boule de feu d'un okubi renvoyee repart d'ou elle est : elle est relancee.
                // L'Œil de Ryūjin change de course en volant : chaque nouvelle course est relayee.
                if self.projs.insert(id) || kind == 13 || kind == 20 || kind & 0x80 != 0 {
                    self.out.push(json!(["pj", id, round(pos[0]), round(pos[1]), round(pos[2]), round(vel[0]), round(vel[1]), round(vel[2]), kind, p.dim]));
                }
            }
            ServerMsg::ProjRemove { id } => {
                if self.projs.remove(&id) {
                    self.out.push(json!(["pr", id]));
                }
            }
            // La tenue d'un joueur (armure, objet en main), pour qu'on le voie equipe : des numeros d'objets.
            ServerMsg::Gear { id, armor, held, .. } => {
                let line = json!(["g", id, armor[0], armor[1], armor[2], armor[3], held]);
                if self.gear.get(&id) != Some(&line) {
                    self.gear.insert(id, line.clone());
                    self.out.push(line);
                }
            }
            // Les gestes d'un joueur (coup de bras, garde, arc, accroupi), pour que chacun le voie faire.
            ServerMsg::PlayerAct { id, act } => {
                let line = json!(["a", id, act]);
                if !self.out.contains(&line) {
                    self.out.push(line);
                }
            }
            ServerMsg::MobHurt { id } => {
                let line = json!(["mh", id]);
                if !self.out.contains(&line) {
                    self.out.push(line);
                }
            }
            ServerMsg::PlayerHurt { id, kind } if !own.contains(&id) => {
                let line = json!(["ph", id, kind]);
                if !self.out.contains(&line) {
                    self.out.push(line);
                }
            }
            ServerMsg::Play { name, pos, volume } if name.len() <= 40 && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b':') => {
                let line = match pos {
                    Some(at) => json!(["pl", name, round(at[0]), round(at[1]), round(at[2]), round(volume as f64), p.dim]),
                    None => json!(["pl", name, Value::Null, Value::Null, Value::Null, round(volume as f64), p.dim]),
                };
                if !self.out.contains(&line) {
                    self.out.push(line);
                }
            }
            // Tout le reste (voix, textes, skins, fenetres...) s'arrete ici.
            _ => {}
        }
    }

    /// Ce que fait un joueur de l'experience : sa position, puis ses gestes.
    fn act(&mut self, token: &str, said: &Value) {
        let Some(p) = self.players.get_mut(token) else { return };
        p.seen = Instant::now();
        let Some(link) = &p.link else { return };
        if p.id.is_none() || p.gone {
            return;
        }
        let num = |v: &Value| v.as_f64().filter(|n| n.is_finite());
        if let Some(pos) = said["p"].as_array() {
            if let (Some(x), Some(y), Some(z)) = (pos.first().and_then(num), pos.get(1).and_then(num), pos.get(2).and_then(num)) {
                let (yaw, pitch) = (pos.get(3).and_then(num).unwrap_or(0.0), pos.get(4).and_then(num).unwrap_or(0.0));
                // Juste apres un envoi par la partie, une position loin de la destination date d'avant : on
                // l'ignore, jusqu'a ce que Roblox ait deplace le joueur (dix secondes au plus).
                let stale = match p.sent_to {
                    Some((to, at)) if at.elapsed() < Duration::from_secs(10) => (x - to[0]).powi(2) + (y - to[1]).powi(2) + (z - to[2]).powi(2) > 16.0,
                    _ => false,
                };
                if !stale {
                    p.sent_to = None;
                    p.pos = [x, y, z];
                    let _ = link.tx.send(ClientMsg::Pos { pos: [x, y, z], yaw, pitch: pitch.clamp(-1.55, 1.55), on_ground: pos.get(5).and_then(Value::as_bool).unwrap_or(true) });
                }
            }
        }
        let cell = |a: &[Value], at: usize| -> Option<[i32; 3]> {
            let n = |k: usize| a.get(at + k).and_then(Value::as_i64).filter(|v| v.abs() < 30_000_000).map(|v| v as i32);
            Some([n(0)?, n(1)?, n(2)?])
        };
        for a in said["a"].as_array().into_iter().flatten().take(16) {
            let Some(a) = a.as_array() else { continue };
            let msg = match a.first().and_then(Value::as_str) {
                Some("creuse") => cell(a, 1).map(|pos| ClientMsg::Dig { pos }),
                Some("pose") => cell(a, 1).zip(cell(a, 4)).map(|t| ClientMsg::Use { target: Some(t), hit: [128; 3] }),
                Some("case") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 9).map(|n| ClientMsg::Select(n as u8)),
                Some("frappe") => a.get(1).and_then(Value::as_u64).map(|id| ClientMsg::Attack { id: id as u32, sprint: a.get(2).and_then(Value::as_bool).unwrap_or(false) }),
                // Les allures du joueur, que la partie doit connaitre : accroupi, en vol (creatif), en vol plane.
                Some("accroupi") => a.get(1).and_then(Value::as_bool).map(ClientMsg::Sneak),
                Some("vol") => a.get(1).and_then(Value::as_bool).map(ClientMsg::SetFly),
                Some("plane") => a.get(1).and_then(Value::as_bool).map(ClientMsg::Glide),
                Some("renait") => Some(ClientMsg::Respawn),
                Some("tape") => a.get(1).and_then(Value::as_u64).map(|id| ClientMsg::Hit { id: id as u32, sprint: a.get(2).and_then(Value::as_bool).unwrap_or(false) }),
                Some("sac") => Some(ClientMsg::OpenInventory),
                Some("ferme") => Some(ClientMsg::CloseWindow),
                // Un clic dans une fenetre : quelle case (sac, grille, sortie, armure, conteneur), lequel des boutons.
                Some("clic") => {
                    use shared::proto::SlotRef as S;
                    let n = a.get(2).and_then(Value::as_u64).unwrap_or(0);
                    let slot = match a.get(1).and_then(Value::as_str) {
                        Some("sac") if n < 36 => Some(S::Inv(n as u8)),
                        Some("grille") if n < 9 => Some(S::Craft(n as u8)),
                        Some("sortie") => Some(S::CraftOut),
                        Some("armure") if n < 4 => Some(S::Armor(n as u8)),
                        Some("contenu") if n < 27 => Some(S::Cont(n as u8)),
                        _ => None,
                    };
                    slot.map(|slot| ClientMsg::Click {
                        slot,
                        right: a.get(3).and_then(Value::as_bool).unwrap_or(false),
                        shift: a.get(4).and_then(Value::as_bool).unwrap_or(false),
                    })
                }
                Some("enchante") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 3).map(|n| ClientMsg::Enchant { index: n as u8 }),
                Some("forge") => Some(ClientMsg::Forge),
                // Clic droit sur une creature : parler au villageois, monter dans le chariot.
                Some("interagit") => a.get(1).and_then(Value::as_u64).map(|id| ClientMsg::Interact { id: id as u32 }),
                Some("echange") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 6).map(|n| ClientMsg::Trade { index: n as u8 }),
                // Mode creatif : prendre un objet de la palette (la partie verifie le mode), 0 jette le curseur.
                Some("prend") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 65536).map(|n| ClientMsg::Pick { id: n as u16 }),
                Some("fabrique") => a.get(1).and_then(Value::as_u64).filter(|n| (*n as usize) < shared::craft::recipes().len()).map(|n| ClientMsg::Craft { recipe: n as u16 }),
                Some("jette") => Some(ClientMsg::DropItem { all: false }),
                Some("geste") => Some(ClientMsg::Swing { miss: false }),
                // L'ecran d'un mode livre parle a son script : un nom et une donnee courts, sans texte libre.
                Some("mod") => {
                    let word = |k: usize, max: usize| a.get(k).and_then(Value::as_str).filter(|s| s.len() <= max && s.chars().all(|c| c.is_ascii_alphanumeric() || "_/-. ".contains(c)));
                    match (word(1, 32), word(2, 32), word(3, 32)) {
                        (Some(id), Some(name), Some(data)) if p.livres.contains(id) => Some(ClientMsg::ModMsg { mod_id: id.into(), name: name.into(), data: data.into() }),
                        _ => None,
                    }
                }
                // Un coup dans le vide ; le clic droit sans bloc vise (manger, boire, enfiler une armure).
                Some("rate") => Some(ClientMsg::Swing { miss: true }),
                Some("utilise") => Some(ClientMsg::Use { target: None, hit: [128; 3] }),
                // L'arc (la tension, de 0 a 1) et les armes de jet ; viser ; lever le bouclier.
                Some("tire") => a.get(1).and_then(num).map(|c| ClientMsg::Shoot { charge: c.clamp(0.0, 1.0) }),
                Some("vise") => a.get(1).and_then(Value::as_bool).map(ClientMsg::Aim),
                Some("garde") => a.get(1).and_then(Value::as_bool).map(ClientMsg::Block),
                // Le menu pause : changer de mode de jeu et de difficulte (la partie decide si c'est permis).
                // La distance de vue choisie dans les parametres, en morceaux (4 a 12, comme le jeu).
                Some("vue") => a.get(1).and_then(Value::as_u64).filter(|n| (4..=12).contains(n)).map(|n| ClientMsg::SetView(n as u8)),
                Some("modejeu") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 4).map(|n| ClientMsg::SetMode(n as u8)),
                Some("difficulte") => a.get(1).and_then(Value::as_u64).filter(|n| *n < 4).map(|n| ClientMsg::SetDifficulty(n as u8)),
                // Une phrase toute faite, par son numero : jamais de texte venu de l'experience.
                Some("dit") => a.get(1).and_then(Value::as_u64).and_then(|k| PHRASES.get(k as usize)).map(|p| ClientMsg::Chat { text: p.to_string() }),
                _ => None,
            };
            if let Some(msg) = msg {
                let _ = link.tx.send(msg);
            }
        }
    }

    /// Ce qui a change dans les mondes depuis le dernier echange.
    fn tell(&mut self) -> Vec<Value> {
        let mut out = std::mem::take(&mut self.out);
        // Morceaux que plus aucun joueur du pont ne voit, dans chaque monde.
        let dims: Vec<u8> = self.worlds.keys().copied().collect();
        for dim in &dims {
            let seen: HashSet<(i32, i32)> = self.players.values().filter(|p| p.dim == *dim).flat_map(|p| p.chunks.iter().copied()).collect();
            let world = self.worlds.get_mut(dim).expect("monde");
            let lost: HashSet<(i32, i32)> = world.keys().filter(|k| !seen.contains(k)).copied().collect();
            if lost.is_empty() {
                continue;
            }
            for &(cx, cz) in &lost {
                world.remove(&(cx, cz));
                out.push(json!(["u", cx, cz, dim]));
            }
            // Un seul passage sur les listes, quel que soit le nombre de morceaux perdus.
            self.dirty.retain(|k| k.0 != *dim || !lost.contains(&(k.1, k.2)));
            self.given.retain(|k, _| k.0 != *dim || !lost.contains(&(k.1, k.2)));
        }
        // Les tranches a redessiner, les plus proches d'un joueur de leur monde d'abord.
        let spots: Vec<(u8, [f64; 3])> = self.players.values().filter(|p| p.id.is_some()).map(|p| (p.dim, p.pos)).collect();
        let near = |k: &(u8, i32, i32, i32)| -> i64 {
            let c = [k.1 as f64 * 16.0 + 8.0, k.3 as f64 * 16.0 + 8.0, k.2 as f64 * 16.0 + 8.0];
            spots.iter().filter(|(d, _)| *d == k.0).map(|(_, p)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)) as i64).min().unwrap_or(i64::MAX)
        };
        let high = |k: &(u8, i32, i32, i32)| -> bool { spots.iter().any(|(d, p)| *d == k.0 && (p[1] - (k.3 as f64 * 16.0 + 8.0)).abs() <= REACH_UP) };
        // Les tranches donnees dont tous les joueurs se sont eloignes en hauteur sont retirees, et a refaire
        // s'ils reviennent.
        let far: Vec<(u8, i32, i32, i32)> = self.given.iter().filter(|(k, print)| **print != 0 && !high(k)).map(|(k, _)| *k).collect();
        for key in far {
            self.given.remove(&key);
            self.dirty.insert(key);
            out.push(json!(["s", key.1, key.2, key.3, "", key.0]));
        }
        let mut todo: Vec<(u8, i32, i32, i32)> = self.dirty.iter().copied().filter(|k| high(k)).collect();
        todo.sort_by_key(near);
        let mut sent = 0;
        for key in todo {
            if sent >= SECTIONS_PER_TURN {
                break;
            }
            self.dirty.remove(&key);
            let Some(world) = self.worlds.get(&key.0) else { continue };
            let boxes = maille::section(world, key.1, key.2, key.3);
            let print = if boxes.is_empty() { 0 } else { hash(&boxes) };
            if self.given.get(&key).copied().unwrap_or(0) == print {
                continue;
            }
            self.given.insert(key, print);
            out.push(json!(["s", key.1, key.2, key.3, base64::engine::general_purpose::STANDARD.encode(&boxes), key.0]));
            sent += 1;
        }
        // Autres joueurs et creatures : ceux que plus personne ne voit s'en vont, les autres bougent.
        let own: HashSet<u32> = self.players.values().filter_map(|p| p.id).collect();
        let watched: HashSet<u32> = self.players.values().flat_map(|p| p.players.iter().copied()).collect();
        self.others.retain(|id, _| watched.contains(id) && !own.contains(id));
        let watched: HashSet<u32> = self.players.values().flat_map(|p| p.mobs.iter().copied()).collect();
        self.mobs.retain(|id, _| watched.contains(id));
        for (tag, gone, now, given) in [("p", "l", &self.others, &mut self.others_given), ("m", "mr", &self.mobs, &mut self.mobs_given)] {
            let left: Vec<u32> = given.keys().filter(|id| !now.contains_key(id)).copied().collect();
            for id in left {
                given.remove(&id);
                out.push(json!([gone, id]));
            }
            for (id, b) in now {
                if given.get(id) != Some(b) {
                    given.insert(*id, *b);
                    out.push(json!([tag, id, b.kind, round(b.pos[0]), round(b.pos[1]), round(b.pos[2]), round(b.yaw), round(b.pitch), b.baby as u8, b.dim, b.skin, b.state]));
                }
            }
        }
        if let Some(t) = self.time.take() {
            out.push(json!(["t", round(t)]));
        }
        out
    }

    /// Un echange complet : entrees, sorties, gestes, puis ce qui a change.
    fn exchange(&mut self, body: &Value) -> Value {
        self.seen = Instant::now();
        for token in body["entrer"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if token.len() >= 8 && token.len() <= 64 && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                self.enter(token);
            }
        }
        for token in body["sortir"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            self.players.remove(token);
        }
        self.listen();
        if let Some(said) = body["joueurs"].as_object() {
            for (token, v) in said {
                self.act(token, v);
            }
        }
        self.players.retain(|_, p| p.seen.elapsed() < SILENCE);
        let world = self.tell();
        let mut each = serde_json::Map::new();
        for (token, p) in &mut self.players {
            if !p.out.is_empty() {
                each.insert(token.clone(), Value::Array(std::mem::take(&mut p.out)));
            }
        }
        self.players.retain(|_, p| !p.gone);
        json!({ "monde": world, "joueurs": each })
    }
}

/// Une case d'inventaire, en nombres : 0 si elle est vide, sinon [objet, nombre], et [objet, nombre, usure,
/// [[enchantement, niveau]...]] pour un objet qui s'use ou qui est enchante.
fn cell(s: &shared::items::Slot) -> Value {
    match s {
        None => json!(0),
        Some(s) if s.dur == 0 && s.ench.is_empty() => json!([s.id, s.n]),
        Some(s) => json!([s.id, s.n, s.dur, s.ench.list().iter().map(|(e, l)| json!([e, l])).collect::<Vec<_>>()]),
    }
}

/// Les parties publiques de l'annuaire d'Epicube Hub, de notre version du jeu. Les noms des parties et de
/// leurs hotes sont des textes libres : ils restent ici, l'experience ne recoit que le numero du mode et
/// l'affluence.
fn parties(hub: &str, fixed: &[(String, String)]) -> Value {
    if !fixed.is_empty() {
        let out: Vec<Value> = fixed.iter().enumerate().map(|(i, (_, mode))| json!({ "id": format!("essai-{}", i + 1), "mode": mode_index(mode), "joueurs": 0, "places": 0 })).collect();
        return json!(out);
    }
    let list = listed(hub);
    let out: Vec<Value> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["private"].as_bool() != Some(true) && s["address"].as_str().is_some_and(|a| !a.is_empty()))
        .filter(|s| s["id"].as_str().is_some_and(|id| id.len() <= 64))
        .take(LIST_MAX)
        .map(|s| json!({ "id": s["id"], "mode": mode_index(s["mode"].as_str().unwrap_or("")), "joueurs": s["players"].as_u64().unwrap_or(0).min(1000), "places": s["max_players"].as_u64().unwrap_or(0).min(1000) }))
        .collect();
    json!(out)
}

/// La liste de l'annuaire, gardee cinq secondes : chaque demande de Roblox ne refait pas un appel reseau.
fn listed(hub: &str) -> Value {
    static CACHE: Mutex<Option<(Instant, Value)>> = Mutex::new(None);
    if let Some((at, v)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if at.elapsed() < Duration::from_secs(5) {
            return v.clone();
        }
    }
    let url = format!("{hub}/api/games/epicube-craft/servers?protocol={PROTOCOL_VERSION}");
    let list: Value = ureq::get(&url).timeout(Duration::from_secs(8)).call().ok().and_then(|r| r.into_json().ok()).unwrap_or(json!([]));
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), list.clone()));
    list
}

/// L'adresse d'une partie de l'annuaire, par son identifiant : le pont ne se connecte nulle part ailleurs.
fn address(hub: &str, fixed: &[(String, String)], id: &str) -> Option<String> {
    if !fixed.is_empty() {
        let n: usize = id.strip_prefix("essai-")?.parse().ok()?;
        return fixed.get(n.checked_sub(1)?).map(|(addr, _)| addr.clone());
    }
    let list = listed(hub);
    list.as_array()?.iter().find(|s| s["id"].as_str() == Some(id) && s["private"].as_bool() != Some(true))?["address"].as_str().filter(|a| !a.is_empty()).map(str::to_string)
}

fn palette() -> Value {
    json!(palette::PALETTE.iter().map(|(b, shape, c)| json!([b, shape, c[0], c[1], c[2], c[3]])).collect::<Vec<_>>())
}

fn reply(req: tiny_http::Request, code: u16, body: Value) {
    let text = body.to_string();
    let header = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..]).expect("en-tete");
    let _ = req.respond(tiny_http::Response::from_string(text).with_status_code(code).with_header(header));
}

/// Compare deux cles sans s'arreter a la premiere difference.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

fn serve(mut req: tiny_http::Request, state: &Mutex<State>, key: &str, hub: &str, fixed: &[(String, String)]) {
    let path = req.url().split('?').next().unwrap_or("").trim_end_matches('/').to_string();
    if path == "/pont/sante" {
        return reply(req, 200, json!({ "ok": true, "version": PROTOCOL_VERSION }));
    }
    let given = req.headers().iter().find(|h| h.field.equiv("X-Epicube-Pont")).map(|h| h.value.as_str().to_string()).unwrap_or_default();
    if key.is_empty() || !same(&given, key) {
        return reply(req, 401, json!({ "erreur": "cle" }));
    }
    let mut text = String::new();
    if req.as_reader().take(512 << 10).read_to_string(&mut text).is_err() {
        return reply(req, 400, json!({ "erreur": "corps" }));
    }
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let post = *req.method() == tiny_http::Method::Post;
    match (post, path.as_str()) {
        (_, "/pont/parties") => reply(req, 200, json!({ "parties": parties(hub, fixed) })),
        (true, "/pont/session") => {
            // Une partie de l'annuaire, par son identifiant. Sans identifiant, pour les essais : la premiere
            // des parties que le pont sert en propre (PONT_PARTIE).
            let party = match body["partie"].as_str() {
                Some(id) => address(hub, fixed, id),
                None => fixed.first().map(|(addr, _)| addr.clone()),
            };
            let Some(party) = party else { return reply(req, 404, json!({ "erreur": "partie" })) };
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            // Une session occupee (verrou pris) est vivante : elle n'est pas retiree.
            st.sessions.retain(|_, s| s.try_lock().map_or(true, |s| s.seen.elapsed() < SILENCE * 2));
            if st.sessions.len() >= 200 {
                return reply(req, 503, json!({ "erreur": "plein" }));
            }
            st.next += 1;
            let id = format!("{:016x}", hash(format!("{}-{:?}-{}", st.next, Instant::now(), key).as_bytes()));
            st.sessions.insert(id.clone(), std::sync::Arc::new(Mutex::new(Session::new(party))));
            drop(st);
            reply(req, 200, json!({ "session": id, "blocs": palette(), "phrases": PHRASES, "hauteur": shared::chunk::H, "version": PROTOCOL_VERSION }))
        }
        (true, p) if p.starts_with("/pont/session/") => {
            let id = p.trim_start_matches("/pont/session/").trim_end_matches("/echange");
            let session = state.lock().unwrap_or_else(|e| e.into_inner()).sessions.get(id).cloned();
            match session {
                Some(s) => {
                    let out = s.lock().unwrap_or_else(|e| e.into_inner()).exchange(&body);
                    reply(req, 200, out)
                }
                None => reply(req, 410, json!({ "erreur": "session" })),
            }
        }
        _ => reply(req, 404, json!({ "erreur": "chemin" })),
    }
}

fn main() {
    let key = std::env::var("PONT_CLE").unwrap_or_default();
    if key.len() < 24 {
        eprintln!("PONT_CLE manquante ou trop courte (24 caracteres au moins) : le pont ne demarre pas sans cle.");
        std::process::exit(1);
    }
    let bind = std::env::var("PONT_ADRESSE").unwrap_or_else(|_| "0.0.0.0:8090".into());
    // L'annuaire d'Epicube Craft : la liste des parties en ligne.
    let hub = std::env::var("EPICUBE_ANNUAIRE").ok().map(|u| u.trim_end_matches('/').to_string()).filter(|u| u.starts_with("http")).unwrap_or_else(|| "https://craft.epicube.ch".into());
    // Pour les essais : des parties donnees par leur adresse, a la place de l'annuaire.
    let fixed = test_parties(&std::env::var("PONT_PARTIE").unwrap_or_default());
    let server = Arc::new(tiny_http::Server::http(&bind).unwrap_or_else(|e| {
        eprintln!("Impossible d'ecouter sur {bind} : {e}");
        std::process::exit(1);
    }));
    println!("Pont d'Epicube Craft a l'ecoute sur {bind} (protocole {PROTOCOL_VERSION}, annuaire {hub})");
    let state = Arc::new(Mutex::new(State::default()));
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let (server, state, key, hub, fixed) = (server.clone(), state.clone(), key.clone(), hub.clone(), fixed.clone());
            std::thread::spawn(move || {
                while let Ok(req) = server.recv() {
                    serve(req, &state, &key, &hub, &fixed);
                }
            })
        })
        .collect();
    for w in workers {
        let _ = w.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'experience Roblox ecrit les noms des phrases et des modes : les deux listes vont ensemble.
    #[test]
    fn the_experience_knows_the_same_phrases_and_modes() {
        let reglages = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../roblox/src/commun/Reglages.luau")).expect("Reglages.luau");
        let modes: Vec<&str> = reglages.lines().filter_map(|l| l.trim().strip_prefix("{ \"")).filter_map(|l| l.split('"').next()).collect();
        assert_eq!(modes, MODES, "Reglages.Modes");
        let start = reglages.find("Reglages.Phrases = {").expect("phrases");
        let phrases: Vec<&str> = reglages[start..].lines().skip(1).take_while(|l| !l.starts_with('}')).filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\",")).collect();
        assert_eq!(phrases, PHRASES, "Reglages.Phrases");
    }

    /// Ce que l'outil `ecrire_les_modes_roblox` ecrit : la liste des modes livres et de leur empreinte, et
    /// l'ecran de chacun, tel quel, en module de l'experience Roblox.
    fn modes_roblox() -> Vec<(std::path::PathBuf, String)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut dirs: Vec<_> = std::fs::read_dir(root.join("modes")).expect("modes").flatten().map(|e| e.path()).filter(|p| p.join("mod.json").exists()).collect();
        dirs.sort();
        let mut list = String::from("// Fichier ecrit par un outil (pont : test `ecrire_les_modes_roblox`). Ne pas modifier a la main.\n// Les modes livres avec le jeu, et l'empreinte de chacun : un mode modifie n'a pas d'ecran dans Roblox.\npub const LIVRES: &[(&str, &str)] = &[\n");
        let mut files = Vec::new();
        for dir in dirs {
            let pack = shared::mods::Pack::from_dir(&dir).expect("mode");
            let id = pack.manifest.id.clone();
            list += &format!("    (\"{id}\", \"{}\"),\n", hex(&pack.hash));
            if let Some(code) = pack.text("client.lua") {
                let lua = format!(
                    "--!nocheck\n-- Fichier ecrit par un outil (pont : test `ecrire_les_modes_roblox`). Ne pas modifier a la main.\n-- L'ecran du mode « {id} », tel que le jeu l'execute (modes/{id}/client.lua).\nreturn function(on, send, draw, screen, sound, player, chat, print)\n{code}\nend\n"
                );
                files.push((root.join(format!("roblox/src/client/Modes/{id}.luau")), lua));
            }
        }
        list += "];\n";
        files.push((root.join("pont/src/livres.rs"), list));
        files
    }

    #[test]
    #[ignore]
    fn ecrire_les_modes_roblox() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roblox/src/client/Modes");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (path, text) in modes_roblox() {
            std::fs::write(path, text).unwrap();
        }
    }

    /// Les ecrans des modes et leurs empreintes suivent les modes du jeu.
    #[test]
    fn the_bundled_modes_are_up_to_date() {
        for (path, text) in modes_roblox() {
            // Sous Windows, git rend les fins de ligne en CRLF : on les compare sans.
            let on_disk = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
            assert!(on_disk == text.replace("\r\n", "\n"), "{} n'est plus a jour : cargo test -p pont ecrire_les_modes_roblox -- --ignored", path.display());
        }
    }

    #[test]
    fn names_become_neutral_in_mode_texts() {
        let names: HashMap<String, u32> = [("Ren".to_string(), 3), ("Ren2".to_string(), 7)].into();
        assert_eq!(neutral(&names, "Rouge : Ren, Ren2 (Rennes)"), "Rouge : Explorateur 3, Explorateur 7 (Rennes)");
    }

    /// Envoye sur son ile au debut d'une partie de Bed Wars : les positions d'avant, encore en route depuis
    /// Roblox, ne le ramenent pas en bas (le mode le croirait tombe dans le vide).
    #[test]
    fn positions_from_before_a_teleport_are_ignored() {
        let mut s = Session::new("essai".into());
        let own = HashSet::new();
        s.enter("a");
        let (tx, to_game) = mpsc::channel::<ClientMsg>();
        let (_from_game, rx) = mpsc::channel::<ServerMsg>();
        {
            let p = s.players.get_mut("a").unwrap();
            p.link = Some(Link { tx, rx });
            p.id = Some(1);
        }
        s.hear("a", ServerMsg::Teleport { pos: [164.5, 252.0, 16.5] }, &own);
        let moved = |to_game: &Receiver<ClientMsg>| -> Vec<[f64; 3]> { to_game.try_iter().filter_map(|m| if let ClientMsg::Pos { pos, .. } = m { Some(pos) } else { None }).collect() };
        s.act("a", &json!({ "p": [138.5, 127.0, 16.5, 0, 0, true] }));
        assert!(moved(&to_game).is_empty(), "la position d'avant est ignoree");
        s.act("a", &json!({ "p": [164.5, 252.0, 16.5, 0, 0, true] }));
        assert_eq!(moved(&to_game), vec![[164.5, 252.0, 16.5]]);
        // Arrive : il va ou il veut.
        s.act("a", &json!({ "p": [150.0, 240.0, 10.0, 0, 0, false] }));
        assert_eq!(moved(&to_game), vec![[150.0, 240.0, 10.0]]);
    }

    /// Deux joueurs de la meme salle, l'un passe a Yomi : chacun garde son monde, et ce qui arrive dans
    /// l'un porte son numero.
    #[test]
    fn each_player_sees_the_world_they_are_in() {
        let mut s = Session::new("essai".into());
        let own = HashSet::new();
        s.enter("a");
        s.enter("b");
        let chunk = |b: shared::blocks::B| {
            let mut c = Chunk::new();
            c.b[shared::chunk::idx(3, 5, 3)] = b;
            c.encode()
        };
        for (t, id) in [("a", 1), ("b", 2)] {
            s.hear(t, ServerMsg::Welcome { id, seed: 0, spawn: [3.5, 6.0, 3.5], time: 0.0, dim: 0, gen: shared::gen::GEN }, &own);
            s.hear(t, ServerMsg::Chunk { cx: 0, cz: 0, data: chunk(1) }, &own);
        }
        let out = s.tell();
        let sections: Vec<&Value> = out.iter().filter(|e| e[0] == "s").collect();
        assert!(!sections.is_empty() && sections.iter().all(|e| e[5] == 0), "{out:?}");
        assert_eq!(s.players["a"].out[0], json!(["dim", 0]));

        // « a » franchit le torii : la partie lui donne le meme morceau, mais de Yomi.
        s.players.get_mut("a").unwrap().out.clear();
        s.hear("a", ServerMsg::Dimension { dim: 1, pos: [3.5, 6.0, 3.5] }, &own);
        assert_eq!(s.players["a"].out[0], json!(["dim", 1]));
        s.hear("a", ServerMsg::Chunk { cx: 0, cz: 0, data: chunk(4) }, &own);
        let out = s.tell();
        assert!(out.iter().any(|e| e[0] == "s" && e[5] == 1), "{out:?}");
        // « b » voit toujours la surface : elle reste.
        assert!(!out.iter().any(|e| e[0] == "u"), "{out:?}");
        assert_eq!(s.worlds[&0][&(0, 0)].b[shared::chunk::idx(3, 5, 3)], 1);
        assert_eq!(s.worlds[&1][&(0, 0)].b[shared::chunk::idx(3, 5, 3)], 4);

        // Un bloc casse a Yomi ne touche pas la surface, et son bruit dit de quel monde il vient.
        s.hear("a", ServerMsg::BlockChange { pos: [3, 5, 3], b: 0, m: 0 }, &own);
        assert_eq!(s.worlds[&0][&(0, 0)].b[shared::chunk::idx(3, 5, 3)], 1);
        let out = s.tell();
        assert!(out.iter().any(|e| e[0] == "bc" && e[6] == 1), "{out:?}");

        // Le meme monde renvoye (nouvelle origine) : rien ne s'efface.
        s.players.get_mut("a").unwrap().out.clear();
        s.hear("a", ServerMsg::Dimension { dim: 1, pos: [3.5, 6.0, 3.5] }, &own);
        assert_eq!(s.players["a"].out, vec![json!(["tp", 3.5, 6.0, 3.5])]);

        // « b » s'en va : la surface n'a plus de temoin, ses morceaux partent.
        s.players.get_mut("b").unwrap().chunks.clear();
        let out = s.tell();
        assert!(out.iter().any(|e| e[0] == "u" && e[3] == 0), "{out:?}");
        assert!(!out.iter().any(|e| e[0] == "u" && e[3] == 1), "{out:?}");
    }

    #[test]
    fn test_parties_and_mode_numbers() {
        let t = test_parties("127.0.0.1:1@creatif, 127.0.0.1:2");
        assert_eq!(t, [("127.0.0.1:1".to_string(), "creatif".to_string()), ("127.0.0.1:2".to_string(), "survie".to_string())]);
        assert_eq!(address("", &t, "essai-2").as_deref(), Some("127.0.0.1:2"));
        assert_eq!(address("", &t, "essai-0"), None);
        assert_eq!(address("", &t, "essai-3"), None);
        assert_eq!(mode_index("bedwars"), 4);
        assert_eq!(mode_index("Mon mode a moi"), -1);
        let list = parties("", &t);
        assert_eq!(list[0]["mode"], 1);
        assert_eq!(list[1]["id"], "essai-2");
    }
}
