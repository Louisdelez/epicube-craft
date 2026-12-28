//! G12 : les commandes de Minecraft 26.3 qui visent des entites (EntitySelector, CommandSourceStack) :
//! - les entites visees : joueurs, creatures et objets au sol (`Ent`), par un nom ou un selecteur a arguments
//!   (`shared::selecteur`) ;
//! - la source d'une commande (`Source`) : qui l'execute, d'ou, tourne comment, dans quel monde ; `/executer` la
//!   change (voir `executer`) ;
//! - les coordonnees `~` (relatives) et `^` (locales : gauche, haut, devant) ;
//! - les etiquettes (`/etiquette`, la commande /tag), gardees avec le monde.
use super::*;
use shared::commands as cmd;
use shared::mobs as mk;
use shared::selecteur::{self as sel, Kind, Sort};
use std::collections::{BTreeMap, BTreeSet};

/// Une entite visee par une commande.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Ent {
    Player(u32),
    Mob(u32),
    /// Un objet pose au sol.
    Drop(u32),
}

/// D'ou part une commande : qui l'execute, sa position, son regard (en degres, a la maniere de Minecraft : lacet 0
/// vers +Z, 90 vers -X ; tangage positif vers le bas), son monde, et si `^` part des yeux.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub who: Option<Ent>,
    pub pos: [f64; 3],
    pub rot: [f64; 2],
    pub dim: shared::terre::Terre,
    pub eyes: bool,
}

/// L'etat des commandes de G12, garde a cote du monde (`ordres.json`).
#[derive(Default, Serialize, Deserialize)]
pub struct State {
    /// La source qu'impose `/executer` a la commande en cours.
    #[serde(skip)]
    pub src: Option<Source>,
    /// G17 : la commande en cours vient d'un bloc de commande ou d'un meirei-guruma (elle passe sans triche).
    #[serde(skip)]
    pub trusted: bool,
    /// La valeur rendue par la derniere commande (pour `/executer stocker resultat`).
    #[serde(skip)]
    pub value: Option<i32>,
    /// Les etiquettes des joueurs, par nom (celles des creatures sont sur elles).
    #[serde(default)]
    pub tags: BTreeMap<String, BTreeSet<String>>,
    /// Les points d'apparition fixes par commande.
    #[serde(default)]
    pub spawns: Spawns,
    /// Les equipes (`/equipe`) et les barres de boss (`/barre`).
    #[serde(default)]
    pub teams: BTreeMap<String, crate::equipes::Team>,
    #[serde(default)]
    pub bars: BTreeMap<String, crate::equipes::Bar>,
    /// Les donnees libres de `/donnees ... stockage`.
    #[serde(default)]
    pub storage: BTreeMap<String, serde_json::Value>,
    /// Le decor des noms est a renvoyer ; ce qu'on a vu des statistiques (pour les criteres qui comptent).
    #[serde(skip)]
    pub decor_dirty: bool,
    #[serde(skip)]
    pub seen: HashMap<(String, String), u64>,
    #[serde(skip)]
    pub decor_sent: HashMap<u32, Vec<(String, String, String, String)>>,
    /// G34 : les equipes envoyees a chacun (voir `ServerMsg::Teams`).
    #[serde(skip)]
    pub teams_sent: HashMap<u32, Vec<(String, String, Vec<String>)>>,
    /// Les chunks gardes charges (`/garder_charge`) : (monde, cx, cz).
    #[serde(default)]
    pub forced: BTreeSet<(shared::terre::Terre, i32, i32)>,
    /// Les cases de pays changees par `/remplir_biome` (voir `gen::pays_cells`).
    #[serde(default)]
    pub pays: Vec<(i32, i32, u32)>,
    /// L'etat des suites de tirages de `/omikuji`, et le depart des chronos de `/chrono` (ms depuis 1970).
    #[serde(default)]
    pub sequences: BTreeMap<String, u64>,
    /// G26 : les fonctions planifiees (`/planifier`) : nom (ou « #etiquette »), tick ou elles partent.
    #[serde(default)]
    pub planned: Vec<(String, u64)>,
    #[serde(default)]
    pub watches: BTreeMap<String, u64>,
    /// G12 : l'administration : bannis (nom -> raison), adresses bannies, operateurs, liste blanche, inactivite.
    #[serde(default)]
    pub bans: BTreeMap<String, String>,
    #[serde(default)]
    pub ip_bans: BTreeMap<String, String>,
    #[serde(default)]
    pub ops: BTreeSet<String>,
    /// Les pseudos deja portes ici par un compte verifie (pseudo -> compte) : un joueur sans compte ne peut plus
    /// les prendre, et donc pas les droits d'operateur ou la place sur la liste blanche qui vont avec.
    #[serde(default)]
    pub owners: BTreeMap<String, String>,
    /// Les comptes bannis : changer de pseudo n'y echappe pas.
    #[serde(default)]
    pub banned_accounts: BTreeSet<String>,
    #[serde(default)]
    pub whitelist: BTreeSet<String>,
    #[serde(default)]
    pub whitelist_on: bool,
    #[serde(default)]
    pub idle_minutes: u32,
    /// G21 : la boite des actions rapides (touche G), en JSON comme `/dialogue montrer`.
    #[serde(default)]
    pub quick_actions: Option<String>,
    /// Le rythme du serveur (`/rythme`), les possessions (`/posseder`), les commandes des boutons des boites
    /// ouvertes (`/dialogue`), les adresses des joueurs, la derniere activite de chacun.
    #[serde(skip)]
    pub pace: crate::outils::Pace,
    #[serde(skip)]
    pub spectating: HashMap<u32, Ent>,
    #[serde(skip)]
    pub dialogs: HashMap<u32, Vec<String>>,
    #[serde(skip)]
    pub ips: HashMap<u32, String>,
    #[serde(skip)]
    pub active: HashMap<u32, ([f64; 3], f64, std::time::Instant)>,
    /// `/sauver desactiver` ; `/mesure` en cours (tick et instant du depart) ; `/arreter` demande.
    #[serde(skip)]
    pub autosave_off: bool,
    #[serde(skip)]
    pub measure: Option<(u64, std::time::Instant)>,
    #[serde(skip)]
    pub stop: bool,
}

/// Le nombre d'etiquettes d'une entite (Entity.MAX_ENTITY_TAG_COUNT).
pub const MAX_TAGS: usize = 1024;

impl State {
    pub fn load(dir: &Option<PathBuf>) -> State {
        dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("ordres.json")).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
}

/// Les directions d'un regard (degres a la Minecraft) : devant, gauche, haut.
pub fn axes(rot: [f64; 2]) -> (Vec3, Vec3, Vec3) {
    let (y, p) = (rot[0].to_radians(), rot[1].to_radians());
    let fwd = Vec3::new(-y.sin() * p.cos(), -p.sin(), y.cos() * p.cos());
    let left = Vec3::new(y.cos(), 0.0, y.sin());
    (fwd, left, fwd.cross(left))
}

/// Le regard (degres a la Minecraft) qui va d'un point a un autre.
pub fn look_at(from: Vec3, to: Vec3) -> [f64; 2] {
    let d = to - from;
    let flat = (d.x * d.x + d.z * d.z).sqrt();
    [(-d.x).atan2(d.z).to_degrees(), (-d.y).atan2(flat).to_degrees()]
}

/// Un regard du jeu (radians, lacet 0 vers +Z et un quart de tour vers +X ; tangage positif vers le haut) en degres
/// a la Minecraft, et l'inverse.
pub fn to_mc(yaw: f64, pitch: f64) -> [f64; 2] {
    [sel::wrap_deg(-yaw.to_degrees()), -pitch.to_degrees()]
}
pub fn from_mc(rot: [f64; 2]) -> (f64, f64) {
    (-rot[0].to_radians(), -rot[1].to_radians())
}

/// Le nom d'un monde dans les commandes (`/executer dans`).
pub fn dim_from(word: &str) -> Option<shared::terre::Terre> {
    let mot = cmd::plain(sel::bare(word));
    match mot.as_str() {
        "surface" | "overworld" | "0" => Some(gen::SURFACE),
        "yomi" | "abime" | "the_nether" | "nether" | "1" => Some(gen::ABYSS),
        "takama" | "zenith" | "the_end" | "end" | "2" => Some(gen::ZENITH),
        // Un monde ajoute : son nom complet (« mod:monde »), ou son numero.
        _ => shared::terre::du_mot(word).or_else(|| shared::terre::du_mot(&mot)).or_else(|| mot.parse().ok().filter(|d| shared::terre::existe(*d))),
    }
}

impl Server {
    /// La source de la commande en cours : celle qu'impose `/executer`, sinon le joueur qui l'a tapee.
    pub(crate) fn source(&self, id: u32) -> Source {
        if let Some(s) = &self.ordres.src {
            return s.clone();
        }
        match self.clients.get(&id) {
            Some(c) => Source { who: Some(Ent::Player(id)), pos: c.pos, rot: to_mc(c.yaw, c.pitch), dim: c.dim, eyes: false },
            None => Source { who: None, pos: self.spawn, rot: [0.0; 2], dim: self.naissance, eyes: false },
        }
    }

    /// Une position de commande : des nombres, `~` (relatif a la source) ou `^` (local : gauche, haut, devant).
    pub(crate) fn pos3(&self, src: &Source, words: &[&str]) -> Result<[f64; 3], String> {
        let w: Vec<&str> = (0..3).map(|k| words.get(k).copied().ok_or("Il manque une coordonnée")).collect::<Result<_, _>>()?;
        let local = w.iter().filter(|s| s.starts_with('^')).count();
        if local != 0 && local != 3 {
            return Err("Les coordonnées ^ vont par trois".into());
        }
        let num = |s: &str| -> Result<f64, String> { if s.is_empty() { Ok(0.0) } else { s.parse::<f64>().map_err(|_| format!("Nombre invalide : {s}")) } };
        if local == 3 {
            let (fwd, left, up) = axes(src.rot);
            let base = Vec3::from(src.pos) + Vec3::Y * if src.eyes { self.src_eye(src) } else { 0.0 };
            let p = base + left * num(&w[0][1..])? + up * num(&w[1][1..])? + fwd * num(&w[2][1..])?;
            return Ok(p.to_array());
        }
        let mut p = [0.0; 3];
        for k in 0..3 {
            p[k] = match w[k].strip_prefix('~') {
                Some(d) => src.pos[k] + num(d)?,
                // Un nombre entier vise le milieu du bloc en x et z (Vec3Argument, centerCorrect).
                None if k != 1 && !w[k].contains('.') => num(w[k])? + 0.5,
                None => num(w[k])?,
            };
        }
        if !p.iter().all(|v| v.is_finite()) {
            return Err("Coordonnées invalides".into());
        }
        Ok(p)
    }

    /// La hauteur des yeux de qui execute.
    fn src_eye(&self, src: &Source) -> f64 {
        src.who.map_or(0.0, |e| self.ent_eye(e))
    }

    pub(crate) fn ent_pos(&self, e: Ent) -> Option<[f64; 3]> {
        match e {
            Ent::Player(id) => self.clients.get(&id).map(|c| c.pos),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map(|m| m.pos.to_array()),
            Ent::Drop(id) => self.drops.iter().find(|d| d.id == id).map(|d| d.pos.to_array()),
        }
    }

    pub(crate) fn ent_dim(&self, e: Ent) -> shared::terre::Terre {
        match e {
            Ent::Player(id) => self.clients.get(&id).map_or(self.dim, |c| c.dim),
            _ => self.dim,
        }
    }

    pub(crate) fn ent_rot(&self, e: Ent) -> [f64; 2] {
        match e {
            Ent::Player(id) => self.clients.get(&id).map_or([0.0; 2], |c| to_mc(c.yaw, c.pitch)),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map_or([0.0; 2], |m| to_mc(m.yaw, 0.0)),
            Ent::Drop(_) => [0.0; 2],
        }
    }

    pub(crate) fn ent_eye(&self, e: Ent) -> f64 {
        match e {
            Ent::Player(id) => self.clients.get(&id).map_or(1.62, |c| (if c.sneaking { 1.27 } else { 1.62 }) * c.scale()),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map_or(0.0, |m| m.dims().1 * 0.85),
            Ent::Drop(_) => 0.2125,
        }
    }

    /// Largeur et hauteur.
    fn ent_size(&self, e: Ent) -> (f64, f64) {
        match e {
            Ent::Player(id) => self.clients.get(&id).map_or((0.6, 1.8), |c| (2.0 * c.hw(), c.h())),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map_or((0.0, 0.0), |m| m.dims()),
            Ent::Drop(_) => (0.25, 0.25),
        }
    }

    /// Le nom d'une entite : celui du joueur, le nom donne a la creature, ou son genre.
    pub(crate) fn ent_name(&self, e: Ent) -> String {
        match e {
            Ent::Player(id) => self.clients.get(&id).map(|c| c.name.clone()).unwrap_or_default(),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map(|m| m.name.clone().unwrap_or_else(|| cmd::mob_word(m.espece()).to_string())).unwrap_or_default(),
            Ent::Drop(id) => self.drops.iter().find(|d| d.id == id).map(|d| self.shown_name(&d.stack)).unwrap_or_default(),
        }
    }

    fn ent_kind(&self, e: Ent) -> Option<Kind> {
        match e {
            Ent::Player(_) => Some(Kind::Player),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map(|m| Kind::Mob(m.espece())),
            Ent::Drop(_) => Some(Kind::Item),
        }
    }

    /// Le nom sous lequel une entite tient ses scores (le nom d'un joueur ; pour une autre entite, son numero).
    pub(crate) fn holder(&self, e: Ent) -> String {
        match e {
            Ent::Player(id) => self.clients.get(&id).map(|c| c.name.clone()).unwrap_or_default(),
            Ent::Mob(id) | Ent::Drop(id) => format!("entite-{id}"),
        }
    }

    pub(crate) fn ent_tags(&self, e: Ent) -> BTreeSet<String> {
        match e {
            Ent::Player(id) => self.clients.get(&id).and_then(|c| self.ordres.tags.get(&c.name)).cloned().unwrap_or_default(),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map(|m| m.tags.iter().cloned().collect()).unwrap_or_default(),
            Ent::Drop(_) => BTreeSet::new(),
        }
    }

    /// L'equipe d'une entite (voir `/equipe`).
    pub(crate) fn ent_team(&self, e: Ent) -> Option<String> {
        match e {
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).and_then(|m| m.team.clone()),
            Ent::Player(id) => self.clients.get(&id).and_then(|c| self.team_of(&c.name)),
            Ent::Drop(_) => None,
        }
    }

    /// Le monde d'une commande est-il celui qui est charge ? Sinon on le charge.
    fn enter_src(&mut self, dim: shared::terre::Terre) {
        if self.dim != dim {
            self.enter(dim);
        }
    }

    /// Les entites designees par un mot : un nom de joueur, ou un selecteur. Sans mot : qui execute.
    pub(crate) fn entities(&mut self, id: u32, word: Option<&str>) -> Result<Vec<Ent>, String> {
        let src = self.source(id);
        let Some(w) = word else { return src.who.map(|e| vec![e]).ok_or_else(|| "Aucune entité n'exécute cette commande".to_string()) };
        let Some(s) = sel::parse(w)? else {
            let plain = cmd::plain(w);
            return self.clients.iter().find(|(_, c)| c.ready && cmd::plain(&c.name) == plain).map(|(i, _)| vec![Ent::Player(*i)]).ok_or_else(|| format!("Aucun joueur ne s'appelle « {w} »"));
        };
        let o = &s.opts;
        // Les creatures et les objets au sol sont ceux du monde charge : celui de la source.
        let players_only = s.players_only();
        if !players_only {
            self.enter_src(src.dim);
        }
        let mut list: Vec<Ent> = if s.base == 's' {
            src.who.into_iter().collect()
        } else {
            let mut ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && (s.base == 'a' || !c.dead)).map(|(i, _)| *i).collect();
            ids.sort();
            let mut v: Vec<Ent> = ids.into_iter().map(Ent::Player).collect();
            if !players_only {
                v.extend(self.mobs.iter().filter(|m| m.hp > 0.0 && !m.dead).map(|m| Ent::Mob(m.id)));
                v.extend(self.drops.iter().map(|d| Ent::Drop(d.id)));
            }
            v
        };
        let origin = [o.at[0].unwrap_or(src.pos[0]), o.at[1].unwrap_or(src.pos[1]), o.at[2].unwrap_or(src.pos[2])];
        let same_world = o.places() || matches!(s.base, 'p' | 'n');
        let dist = |srv: &Server, e: Ent| srv.ent_pos(e).map_or(f64::INFINITY, |p| Vec3::from(p).distance(Vec3::from(origin)));
        let volume = o.delta.iter().any(|d| d.is_some()).then(|| {
            let d = o.delta.map(|v| v.unwrap_or(0.0));
            let lo = [origin[0].min(origin[0] + d[0]), origin[1].min(origin[1] + d[1]), origin[2].min(origin[2] + d[2])];
            let hi = [origin[0].max(origin[0] + d[0]) + 1.0, origin[1].max(origin[1] + d[1]) + 1.0, origin[2].max(origin[2] + d[2]) + 1.0];
            (lo, hi)
        });
        let scores = &self.scores;
        list.retain(|&e| {
            let Some(p) = self.ent_pos(e) else { return false };
            if same_world && self.ent_dim(e) != src.dim {
                return false;
            }
            let kind = self.ent_kind(e);
            for (neg, k) in &o.kinds {
                if (kind == Some(*k)) == *neg {
                    return false;
                }
            }
            if !o.names.is_empty() {
                let name = self.ent_name(e);
                if o.names.iter().any(|(neg, n)| (name == *n) == *neg) {
                    return false;
                }
            }
            if o.distance.is_some_and(|r| !r.contains(dist(self, e))) {
                return false;
            }
            if let Some((lo, hi)) = volume {
                let (w, h) = self.ent_size(e);
                let (a, b) = ([p[0] - w / 2.0, p[1], p[2] - w / 2.0], [p[0] + w / 2.0, p[1] + h, p[2] + w / 2.0]);
                if (0..3).any(|k| b[k] < lo[k] || a[k] > hi[k]) {
                    return false;
                }
            }
            if !o.tags.is_empty() {
                let tags = self.ent_tags(e);
                for (neg, t) in &o.tags {
                    let has = if t.is_empty() { !tags.is_empty() } else { tags.contains(t) };
                    // `tag=` : sans etiquette ; `tag=!` : avec au moins une.
                    let want = if t.is_empty() { *neg } else { !*neg };
                    if has != want {
                        return false;
                    }
                }
            }
            if !o.teams.is_empty() {
                let team = self.ent_team(e).unwrap_or_default();
                for (neg, t) in &o.teams {
                    let has = if t.is_empty() { !team.is_empty() } else { team == *t };
                    let want = if t.is_empty() { *neg } else { !*neg };
                    if has != want {
                        return false;
                    }
                }
            }
            let player = match e {
                Ent::Player(i) => self.clients.get(&i),
                _ => None,
            };
            if !o.modes.is_empty() {
                let Some(c) = player else { return false };
                if o.modes.iter().any(|(neg, m)| (c.mode == *m) == *neg) {
                    return false;
                }
            }
            if let Some(r) = o.level {
                let Some(c) = player else { return false };
                if !r.contains(shared::ench::level_of(c.xp).0 as f64) {
                    return false;
                }
            }
            if !o.scores.is_empty() {
                let who = self.holder(e);
                for (obj, r) in &o.scores {
                    let Some(v) = scores.objectives.get(obj).and_then(|s| s.get(&who)) else { return false };
                    if !r.contains(*v as f64) {
                        return false;
                    }
                }
            }
            let rot = self.ent_rot(e);
            if o.x_rot.is_some_and(|r| !r.contains(rot[1])) || o.y_rot.is_some_and(|r| !r.contains(sel::wrap_deg(rot[0]))) {
                return false;
            }
            true
        });
        match s.sort() {
            Sort::Nearest => list.sort_by(|a, b| dist(self, *a).total_cmp(&dist(self, *b))),
            Sort::Furthest => list.sort_by(|a, b| dist(self, *b).total_cmp(&dist(self, *a))),
            Sort::Random => {
                for i in (1..list.len()).rev() {
                    let j = self.rng.range(0, i as i32 + 1) as usize;
                    list.swap(i, j);
                }
            }
            Sort::Arbitrary => {}
        }
        if let Some(n) = s.limit() {
            list.truncate(n);
        }
        if list.is_empty() {
            return Err(if players_only { "Aucun joueur trouvé".into() } else { "Aucune entité trouvée".into() });
        }
        Ok(list)
    }

    /// Les noms d'une liste d'entites, pour les reponses.
    pub(crate) fn ent_names(&self, list: &[Ent]) -> String {
        if list.len() == 1 {
            return self.ent_name(list[0]);
        }
        format!("{} entités", list.len())
    }

    /// Ecrit l'etat des commandes a cote du monde.
    pub(crate) fn save_ordres(&self) {
        let Some(dir) = &self.save_dir else { return };
        if let Ok(body) = serde_json::to_string(&self.ordres) {
            let _ = disque::ecrire(&dir.join("ordres.json"), body.as_bytes());
        }
    }

    /// /etiquette <cibles> ajouter|retirer <nom> ; /etiquette <cibles> liste
    pub(crate) fn cmd_tag(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/etiquette <cibles> ajouter|retirer <nom> ; /etiquette <cibles> liste";
        let who = self.entities(id, args.first().copied())?;
        let op = args.get(1).map(|w| cmd::plain(w)).ok_or(usage)?;
        let valid = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || "_-.+".contains(c));
        match op.as_str() {
            "liste" | "list" => {
                let all: Vec<String> = who.iter().map(|e| format!("{} : {}", self.ent_name(*e), self.ent_tags(*e).into_iter().collect::<Vec<_>>().join(", "))).collect();
                self.ordres.value = Some(who.iter().map(|e| self.ent_tags(*e).len() as i32).sum());
                Ok(all.join(" ; "))
            }
            "ajouter" | "add" | "retirer" | "remove" => {
                let tag = args.get(2).ok_or(usage)?.to_string();
                if !valid(&tag) {
                    return Err(format!("Étiquette invalide : {tag}"));
                }
                let add = matches!(op.as_str(), "ajouter" | "add");
                let mut done = 0;
                for e in &who {
                    let changed = match *e {
                        Ent::Player(pid) => {
                            let Some(name) = self.clients.get(&pid).map(|c| c.name.clone()) else { continue };
                            let set = self.ordres.tags.entry(name).or_default();
                            if add { set.len() < MAX_TAGS && set.insert(tag.clone()) } else { set.remove(&tag) }
                        }
                        Ent::Mob(mid) => {
                            let Some(m) = self.mobs.iter_mut().find(|m| m.id == mid) else { continue };
                            let has = m.tags.contains(&tag);
                            if add && !has && m.tags.len() < MAX_TAGS {
                                m.tags.push(tag.clone());
                                true
                            } else if !add && has {
                                m.tags.retain(|t| *t != tag);
                                true
                            } else {
                                false
                            }
                        }
                        Ent::Drop(_) => false,
                    };
                    done += changed as i32;
                }
                self.ordres.tags.retain(|_, s| !s.is_empty());
                self.save_ordres();
                if done == 0 {
                    return Err(if add { "Rien n'a changé : elles portent déjà cette étiquette".into() } else { "Rien n'a changé : aucune ne porte cette étiquette".into() });
                }
                self.ordres.value = Some(done);
                Ok(format!("Étiquette « {tag} » {} {}", if add { "ajoutée à" } else { "retirée à" }, self.ent_names(&who)))
            }
            _ => Err(usage.into()),
        }
    }
}

/// Le mode de jeu des nouveaux joueurs, et les points de reapparition fixes par commande.
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Spawns {
    /// `/apparition` : par joueur, le lieu, son monde et le regard (lacet, tangage a la Minecraft).
    pub forced: BTreeMap<String, ([f64; 3], shared::terre::Terre, [f64; 2])>,
    /// `/pointmonde ... <angle>` : le regard au point d'apparition du monde.
    pub world_rot: Option<[f64; 2]>,
}

impl Server {
    /// /tuer [cibles] : joueurs, creatures et objets au sol (KillCommand, dommage generic_kill).
    pub(crate) fn cmd_kill(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.entities(id, args.first().copied())?;
        let names = self.ent_names(&who);
        for e in &who {
            match *e {
                Ent::Player(p) => {
                    // G24 : /tuer est un degat (generic_kill) que retient le suivi des combats.
                    let now = self.tick;
                    if let Some(c) = self.clients.get_mut(&p) {
                        c.combat.record(crate::sommeil::Cause { msg: Some("genericKill"), ..Default::default() }, false, now);
                    }
                    self.kill(p)
                }
                Ent::Mob(m) => {
                    if let Some(m) = self.mobs.iter_mut().find(|x| x.id == m) {
                        (m.hp, m.shaken) = (0.0, true);
                    }
                }
                Ent::Drop(d) => {
                    self.drops.retain(|x| x.id != d);
                    self.broadcast(ServerMsg::DropRemove { id: d }, None);
                }
            }
        }
        self.ordres.value = Some(who.len() as i32);
        Ok(if who.iter().all(|e| matches!(e, Ent::Player(p) if *p == id)) { String::new() } else { format!("{names} tué(s)") })
    }

    /// Deplace une entite (et la tourne si `rot`).
    pub(crate) fn move_ent(&mut self, e: Ent, to: [f64; 3], dim: shared::terre::Terre, rot: Option<[f64; 2]>) -> bool {
        match e {
            Ent::Player(p) => {
                let Some(c) = self.clients.get(&p) else { return false };
                if c.dim != dim {
                    self.enter(dim);
                    self.move_to_dim(p, dim, to);
                } else {
                    let c = self.clients.get_mut(&p).unwrap();
                    (c.pos, c.prev, c.fall_peak, c.moved) = (to, to, to[1], true);
                    c.send(ServerMsg::Teleport { pos: to });
                }
                if let (Some(r), Some(c)) = (rot, self.clients.get_mut(&p)) {
                    let (yaw, pitch) = from_mc(r);
                    (c.yaw, c.pitch) = (yaw, pitch);
                    c.send(ServerMsg::Look { yaw, pitch });
                }
                true
            }
            Ent::Mob(m) => {
                if dim != self.dim {
                    return false;
                }
                let Some(mob) = self.mobs.iter_mut().find(|x| x.id == m) else { return false };
                mob.pos = Vec3::from(to);
                mob.vel = Vec3::ZERO;
                if let Some(r) = rot {
                    mob.yaw = from_mc(r).0;
                }
                let (pos, yaw) = (mob.pos.to_array(), mob.yaw);
                self.broadcast(ServerMsg::MobPos { id: m, pos, yaw }, None);
                true
            }
            Ent::Drop(d) => {
                if dim != self.dim {
                    return false;
                }
                let Some(drop) = self.drops.iter_mut().find(|x| x.id == d) else { return false };
                (drop.pos, drop.vel) = (Vec3::from(to), Vec3::ZERO);
                let (pos, item, art) = (drop.pos.to_array(), drop.stack.id, drop.stack.art);
                self.broadcast(ServerMsg::DropRemove { id: d }, None);
                self.broadcast(ServerMsg::DropSpawn { id: d, pos, vel: [0.0; 3], item, art }, None);
                true
            }
        }
    }

    /// /tp <lieu|entite> ; /tp <cibles> <entite> ; /tp <cibles> <x y z> [<lacet> <tangage> | facing <x y z> |
    /// facing entity <cible> [eyes|feet]] (TeleportCommand).
    pub(crate) fn cmd_tp(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let coordish = |w: &str| w.starts_with('~') || w.starts_with('^') || w.parse::<f64>().is_ok();
        let src = self.source(id);
        // Lot S3 du plan de la Terre : /tp <latitude> <longitude>, d'ou que l'on soit, pose sur la Terre.
        let gps = match args {
            [a, b] => crate::planete::lire_gps(a, b).map(|g| (None, g, None)),
            [q, a, b] if !coordish(q) => crate::planete::lire_gps(a, b).map(|g| (Some(*q), g, None)),
            // Avec une altitude en metres (« 46.2 6.1 -3000m »), du centre de la Terre a l'espace.
            [a, b, h] if h.ends_with('m') => crate::planete::lire_gps(a, b).zip(h[..h.len() - 1].parse::<f64>().ok()).map(|(g, h)| (None, g, Some(h))),
            _ => None,
        };
        if let Some((qui, (lat, lon), altitude)) = gps {
            let qui = self.entities(id, qui)?;
            let mut n = 0;
            for e in &qui {
                if let Ent::Player(p) = e {
                    self.sur_terre(*p, lat, lon, altitude)?;
                    n += 1;
                }
            }
            if n == 0 {
                return Err("Seul un joueur va sur la Terre par ses coordonnées GPS".into());
            }
            self.ordres.value = Some(n);
            return Ok(format!("{} : {}", self.ent_names(&qui), shared::planete::globe::ecrit(lat, lon)));
        }
        let (who, rest): (Vec<Ent>, &[&str]) = match args.len() {
            1 => (self.entities(id, None)?, args),
            3 if args.iter().all(|w| coordish(w)) => (self.entities(id, None)?, args),
            _ => (self.entities(id, args.first().copied())?, &args[1..]),
        };
        // Vers une entite : son lieu, son regard, son monde.
        if rest.len() == 1 {
            let dest = *self.entities(id, Some(rest[0]))?.first().ok_or("Aucune entité")?;
            let (to, dim, rot) = (self.ent_pos(dest).ok_or("Entité introuvable")?, self.ent_dim(dest), self.ent_rot(dest));
            let moved = who.iter().filter(|e| self.move_ent(**e, to, dim, Some(rot))).count();
            self.ordres.value = Some(moved as i32);
            return Ok(format!("{} téléporté(s) vers {}", self.ent_names(&who), self.ent_name(dest)));
        }
        let to = self.pos3(&src, rest.get(..3).ok_or("/tp <cibles> <x y z> [lacet tangage]")?)?;
        let b = shared::terre::bord(src.dim) - 1.0;
        if to[0].abs() > b || to[2].abs() > b || !(-20_000_000.0..=20_000_000.0).contains(&to[1]) {
            return Err("Ces coordonnées sont hors du monde".into());
        }
        let after = &rest[3..];
        let mut moved = 0;
        for e in who.clone() {
            let now = self.ent_rot(e);
            let rot = match after.first().map(|w| cmd::plain(w)).as_deref() {
                None => None,
                Some("facing" | "face") => {
                    let from = Vec3::from(to) + Vec3::Y * self.ent_eye(e);
                    if matches!(after.get(1).map(|w| cmd::plain(w)).as_deref(), Some("entity" | "entite")) {
                        let t = *self.entities(id, after.get(2).copied())?.first().ok_or("Aucune entité")?;
                        let lift = if matches!(after.get(3).map(|w| cmd::plain(w)).as_deref(), Some("eyes" | "yeux")) { self.ent_eye(t) } else { 0.0 };
                        Some(look_at(from, Vec3::from(self.ent_pos(t).ok_or("Entité introuvable")?) + Vec3::Y * lift))
                    } else {
                        Some(look_at(from, Vec3::from(self.pos3(&src, after.get(1..4).ok_or("/tp ... facing <x y z>")?)?)))
                    }
                }
                Some(_) => Some(crate::executer::rotation(now, after[0], after.get(1).copied().unwrap_or("~"))?),
            };
            moved += self.move_ent(e, to, src.dim, rot) as i32;
        }
        if moved == 0 {
            return Err("Personne à téléporter dans ce monde".into());
        }
        self.ordres.value = Some(moved);
        Ok(format!("{} téléporté(s) en {:.1} {:.1} {:.1}", self.ent_names(&who), to[0], to[1], to[2]))
    }

    /// /effet <effet>|donner <cibles> <effet> [s|infini] [niveau] [cacher] ; /effet retirer [effet] [cibles]
    /// (EffectCommand : 30 s et niveau I par defaut ; aussi sur les creatures).
    pub(crate) fn cmd_effect(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        use shared::effects as fx;
        let all = || fx::DEFS.iter().map(|d| d.key).collect::<Vec<_>>().join(", ");
        let first = cmd::plain(args[0]);
        if matches!(first.as_str(), "retirer" | "clear") {
            // /effet retirer [effet] [cibles], ou a la Minecraft : /effet clear [cibles] [effet].
            let (mut kind, mut who_w) = (None, None);
            for w in &args[1..] {
                match fx::by_key(w) {
                    Some(k) if kind.is_none() => kind = Some(k),
                    _ => who_w = Some(*w),
                }
            }
            let who = self.entities(id, who_w)?;
            for e in &who {
                match *e {
                    Ent::Player(p) => self.clear_effects(p, kind),
                    Ent::Mob(m) => {
                        if let Some(m) = self.mobs.iter_mut().find(|x| x.id == m) {
                            match kind {
                                Some(k) => m.fx.remove(k),
                                None => m.fx.clear(),
                            };
                        }
                    }
                    Ent::Drop(_) => {}
                }
            }
            let whom = self.ent_names(&who);
            return Ok(match kind {
                Some(k) => format!("{} retiré à {whom}", fx::DEFS[k as usize].name),
                None => format!("Effets retirés à {whom}"),
            });
        }
        // /effet donner <cibles> <effet> ... (Minecraft) ou /effet <effet> [s] [niveau] [cibles].
        let (who_w, kind_w, nums): (Option<&str>, &str, &[&str]) = if matches!(first.as_str(), "donner" | "give") {
            (args.get(1).copied(), args.get(2).copied().ok_or("/effet donner <cibles> <effet> [s] [niveau]")?, args.get(3..).unwrap_or(&[]))
        } else {
            let n = args.len();
            // Le dernier mot vise des cibles s'il n'est ni un nombre ni « infini » ni « cacher ».
            let last_target = n > 1 && !matches!(cmd::plain(args[n - 1]).as_str(), "infini" | "infinite" | "cacher" | "true" | "vrai") && args[n - 1].parse::<f64>().is_err();
            (if last_target { Some(args[n - 1]) } else { None }, args[0], &args[1..if last_target { n - 1 } else { n }])
        };
        let kind = fx::by_key(kind_w).ok_or_else(|| format!("Effet inconnu : {kind_w}. Choix : {}", all()))?;
        let ticks = match nums.first().map(|w| cmd::plain(w)).as_deref() {
            Some("infini" | "infinite") => -1,
            Some(w) => w.parse::<u32>().ok().filter(|n| (1..=1_000_000).contains(n)).ok_or_else(|| format!("Durée invalide : {w} (en secondes, ou infini)"))? as i32 * 20,
            None => 600,
        };
        let level = match nums.get(1) {
            Some(w) => w.parse::<u16>().ok().filter(|n| (1..=256).contains(n)).ok_or_else(|| format!("Niveau invalide : {w} (de 1 à 256)"))?,
            None => 1,
        };
        let who = self.entities(id, who_w)?;
        for e in &who {
            let eff = fx::Effect::new(kind, (level - 1) as u8, ticks);
            match *e {
                Ent::Player(p) => self.give_effect(p, eff),
                Ent::Mob(m) => self.mob_take_effect(m, eff),
                Ent::Drop(_) => {}
            }
        }
        let whom = self.ent_names(&who);
        let span = if ticks < 0 { "sans fin".to_string() } else { format!("{} s", ticks / 20) };
        self.ordres.value = Some(who.len() as i32);
        Ok(format!("{} {} pour {whom}, {span}", fx::DEFS[kind as usize].name, fx::roman((level - 1) as u8)))
    }

    /// /invoquer <creature> [x y z] (SummonCommand ; sans lieu : deux blocs devant soi).
    pub(crate) fn cmd_summon(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let kind = cmd::mob_from(sel::bare(args[0])).ok_or_else(|| format!("Créature inconnue : {}. Choix : {}", args[0], cmd::MOBS.map(|m| m.0).join(", ")))?;
        if self.rules.difficulty == shared::rules::PEACEFUL && mk::hostile(kind) && kind != mk::WYRM {
            return Err("En paisible, les créatures hostiles ne viennent pas".into());
        }
        let src = self.source(id);
        let at = if args.len() >= 4 {
            Vec3::from(self.pos3(&src, &args[1..4])?)
        } else {
            let (yaw, _) = from_mc(src.rot);
            Vec3::from(src.pos) + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 2.0 + Vec3::Y * 0.2
        };
        if !shared::terre::hauteurs(src.dim, 2047.0).contains(&at.y) {
            return Err("Hors de la hauteur du monde".into());
        }
        self.enter_src(src.dim);
        let mob = self.next_drop;
        self.spawn_mob(kind, at, 1.0, mk::max_hp(kind));
        if !self.mobs.iter().any(|m| m.id == mob) {
            return Err("Elle n'a pas pu apparaître".into());
        }
        self.monster_finalize(mob);
        // Ses donnees (`{CustomName:"Hana",Health:4,Tags:["garde"]}`), comme /donnees fusionner.
        if let Some(raw) = args.get(4..).map(|v| v.join(" ")).filter(|t| !t.trim().is_empty()) {
            let v = shared::snbt::parse(&raw)?;
            self.ent_write_pub(Ent::Mob(mob), &v)?;
        }
        Ok(match shared::betes::fiche(kind) {
            Some(f) => {
                let mut c = f.nom.chars();
                format!("{}{} apparaît", c.next().map(|p| p.to_uppercase().to_string()).unwrap_or_default(), c.as_str())
            }
            None => format!("Un(e) {} apparaît", cmd::mob_word(kind)),
        })
    }

    /// `/heure date` : la date de la Terre ; `/heure date 2026-12-21` : ce jour-la, a la meme heure. Elle fait les saisons, la
    /// lune et les etoiles ; le premier jour d'une partie est le 20 mars 2026.
    fn fixer_la_date(&mut self, w: Option<&str>) -> Result<String, String> {
        use shared::planete::astres;
        let ici = self.dim;
        self.enter(shared::terre::GLOBE);
        let r = (|| {
            if let Some(w) = w {
                let v: Vec<u32> = w.split(['-', '/']).filter_map(|m| m.parse().ok()).collect();
                let [a, m, j] = v[..] else { return Err(format!("Date inconnue : {w} (année-mois-jour, comme 2026-12-21)")) };
                let jd = astres::julien(a as i32, m, j, 6.0);
                if !(2026..=9999).contains(&a) || !matches!(astres::date(jd), (x, y, z, _) if (x as u32, y, z) == (a, m, j)) {
                    return Err(format!("Cette date n'existe pas : {w}"));
                }
                if jd < astres::EPOQUE {
                    return Err("Le premier jour est le 20 mars 2026".into());
                }
                self.day = (jd - astres::EPOQUE).round() as u64;
                // L'apres-minuit de Greenwich est deja le lendemain.
                if self.time >= 0.75 && self.day > 0 {
                    self.day -= 1;
                }
            }
            let (a, m, j, h) = astres::date(astres::instant(self.day, self.time));
            Ok(format!("Date : {j:02}/{m:02}/{a}, {:02}h{:02} à Greenwich", h as u32, (h.fract() * 60.0) as u32))
        })();
        self.enter(ici);
        self.dire_l_heure();
        r
    }

    /// /heure [fixer] <moment|duree> ; /heure ajouter <duree> ; /heure lire journee|temps|jour (TimeCommand) : un jour
    /// dure 24 000 ticks et commence a 6 h ; les durees s'ecrivent `20`, `20t`, `5s`, `2d`, ou `12h` (une heure du
    /// jour).
    pub(crate) fn cmd_time(&mut self, args: &[&str], avance: f64) -> Result<String, String> {
        let day_ticks = 24000.0;
        // `avance` : de combien l'heure du lieu devance celle du serveur, en jours (0 dans un pays).
        let daytime = ((self.time + avance).rem_euclid(1.0) * day_ticks).round() as i64;
        let op = cmd::plain(args[0]);
        let (op, w) = match op.as_str() {
            "date" => return self.fixer_la_date(args.get(1).copied()),
            "fixer" | "set" | "ajouter" | "add" | "lire" | "query" => (op, args.get(1).copied()),
            _ => ("fixer".to_string(), Some(args[0])),
        };
        if matches!(op.as_str(), "lire" | "query") {
            let (v, what) = match w.map(cmd::plain).as_deref() {
                Some("temps" | "gametime") => (self.tick as i64, "temps de jeu"),
                Some("jour" | "day") => (self.day as i64, "jour"),
                _ => (daytime, "heure"),
            };
            self.ordres.value = Some(v.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
            return Ok(format!("{what} : {v}"));
        }
        let w = w.ok_or("/heure fixer|ajouter <durée>")?;
        let amount = |w: &str| -> Option<i64> {
            if let Some(h) = w.strip_suffix('h') {
                return h.parse::<f64>().ok().filter(|h| (0.0..=24.0).contains(h)).map(|h| (((h - 6.0) / 24.0).rem_euclid(1.0) * day_ticks).round() as i64);
            }
            shared::selecteur::ticks(w)
        };
        let target = if matches!(op.as_str(), "ajouter" | "add") {
            daytime + amount(w).ok_or_else(|| format!("Durée invalide : {w}"))?
        } else {
            match cmd::plain(w).as_str() {
                "jour" | "day" => 1000,
                "midi" | "noon" => 6000,
                "nuit" | "night" => 13000,
                "minuit" | "midnight" => 18000,
                "aube" | "sunrise" => 23000,
                "crepuscule" | "sunset" => 12000,
                _ => amount(w).ok_or_else(|| format!("Heure inconnue : {w}. Un moment (jour, midi, nuit, minuit, aube, crepuscule), des ticks (6000, 5s, 1d) ou une heure (12h)."))?,
            }
        };
        // Les jours passent avec l'heure qu'on ajoute.
        if target >= day_ticks as i64 {
            self.day += (target / day_ticks as i64) as u64;
        }
        self.time = (target as f64 / day_ticks - avance).rem_euclid(1.0);
        self.world.time = self.time;
        self.dire_l_heure();
        let ici = (self.time + avance).rem_euclid(1.0);
        let t = (ici * day_ticks).round() as i64;
        self.ordres.value = Some(t as i32);
        let hour = (ici * 24.0 + 6.0) % 24.0;
        Ok(format!("Heure : {t} ({:02}h{:02})", hour.floor() as u32, ((hour.fract() * 60.0) as u32).min(59)))
    }

    /// /donner [cibles] <objet>[composants] [n] (GiveCommand ; aussi /donner <objet> [n] [cibles]).
    pub(crate) fn cmd_give(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let first_is_item = cmd::item_from(shared::composants::split(args[0]).0).is_some();
        let (who_w, item_w, n_w) = if first_is_item { (args.get(2).copied(), args[0], args.get(1).copied()) } else { (Some(args[0]), *args.get(1).ok_or("/donner <cibles> <objet> [n]")?, args.get(2).copied()) };
        let (word, comps) = shared::composants::split(item_w);
        let item = cmd::item_from(sel::bare(word)).ok_or_else(|| format!("Objet inconnu : {word}"))?;
        let comps = comps.map(shared::composants::parse).transpose()?.unwrap_or_default();
        let n = match n_w {
            Some(w) => w.parse::<u32>().ok().filter(|n| (1..=2304).contains(n)).ok_or_else(|| format!("Quantité invalide : {w} (de 1 à 2304)"))?,
            None => 1,
        };
        let who = self.targets(id, who_w.as_ref())?;
        let mut proto = self.with_rights(Stack::new(item, 1), &comps.rights);
        for (e, l) in &comps.ench {
            proto.ench = proto.ench.with(*e, *l);
        }
        if let Some(d) = comps.damage {
            proto.dur = items::max_dur(item).saturating_sub(d);
        }
        if let Some(name) = &comps.name {
            let name = shared::nafuda::clean(name);
            let key = shared::nafuda::key(&name);
            if self.names.insert(key, name).is_none() {
                self.save_names();
            }
            proto.name = key;
        }
        // G49 : le joueur d'une tete de joueur, garde avec les noms sous sa cle.
        if let Some(who) = comps.profile.as_ref().filter(|_| item == shared::dokuro::HITO as items::Id) {
            let (text, key) = (shared::dokuro::profile_text(who), shared::dokuro::profile_key(who));
            if self.names.insert(key, text).is_none() {
                self.save_names();
            }
            proto.art = key;
        }
        // G18 : les recettes d'un densho, gardees avec les noms sous leur cle.
        if !comps.recipes.is_empty() {
            let text = format!("densho:{}", comps.recipes.join("|"));
            let key = shared::nafuda::key(&text);
            if self.names.insert(key, text).is_none() {
                self.save_names();
            }
            proto.art = key;
        }
        let per = items::max_stack(item) as u32;
        for w in &who {
            let mut left = n;
            while left > 0 {
                let take = left.min(per);
                self.give(*w, Stack { n: take as u8, ..proto });
                left -= take;
            }
        }
        let whom: Vec<String> = who.iter().filter_map(|w| self.clients.get(w).map(|c| c.name.clone())).collect();
        self.ordres.value = Some(n as i32);
        Ok(format!("{n} x {} pour {}", items::name(item), whom.join(", ")))
    }

    /// /vider [cibles] [objet] [n] (ClearCommand ; n = 0 compte sans retirer).
    pub(crate) fn cmd_clear(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.targets(id, args.first())?;
        let filter = match args.get(1) {
            Some(w) => Some(cmd::item_from(sel::bare(shared::composants::split(w).0)).ok_or_else(|| format!("Objet inconnu : {w}"))?),
            None => None,
        };
        let max = match args.get(2) {
            Some(w) => Some(w.parse::<u32>().map_err(|_| format!("Nombre invalide : {w}"))?),
            None => None,
        };
        let mut total = 0u32;
        let mut out = Vec::new();
        for w in who {
            let Some(c) = self.clients.get_mut(&w) else { continue };
            let mut left = max.unwrap_or(u32::MAX);
            let mut found = 0u32;
            for slot in c.inv.iter_mut().chain(c.armor.iter_mut()).chain(std::iter::once(&mut c.offhand)) {
                let Some(st) = slot.as_mut() else { continue };
                if filter.is_some_and(|f| f != st.id) {
                    continue;
                }
                if max == Some(0) {
                    found += st.n as u32;
                    continue;
                }
                let take = (st.n as u32).min(left);
                found += take;
                left -= take;
                st.n -= take as u8;
                if st.n == 0 {
                    *slot = None;
                }
                if left == 0 {
                    break;
                }
            }
            c.inv_dirty = true;
            total += found;
            out.push(format!("{} : {found}", c.name));
        }
        self.ordres.value = Some(total as i32);
        if total == 0 {
            return Err("Rien à retirer".into());
        }
        Ok(if max == Some(0) { format!("Trouvé(s) : {}", out.join(", ")) } else { format!("Retiré(s) : {}", out.join(", ")) })
    }

    /// /enchanter [cibles] <enchantement> [niveau] (EnchantCommand : l'objet tenu, son genre, le niveau maximal et
    /// les enchantements incompatibles verifies).
    pub(crate) fn cmd_enchant(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        use shared::ench as e;
        let all = || (0..e::COUNT).map(cmd::ench_word).collect::<Vec<_>>().join(", ");
        let ench_first = cmd::ench_from(sel::bare(args[0])).is_some();
        let (who_w, which_w, level_w) = if ench_first { (None, args[0], args.get(1)) } else { (Some(args[0]), *args.get(1).ok_or("/enchanter <cibles> <enchantement> [niveau]")?, args.get(2)) };
        let which = cmd::ench_from(sel::bare(which_w)).ok_or_else(|| format!("Enchantement inconnu : {which_w}. Choix : {}", all()))?;
        let max = e::DEFS[which as usize].max;
        let level = match level_w {
            Some(w) => w.parse::<u8>().ok().filter(|l| (1..=max).contains(l)).ok_or_else(|| format!("Niveau invalide : {w} (de 1 à {max})"))?,
            None => 1,
        };
        let who = self.targets(id, who_w.as_ref())?;
        let mut done = Vec::new();
        let mut why = String::new();
        for w in who {
            let Some(c) = self.clients.get_mut(&w) else { continue };
            let Some(st) = c.inv[c.sel].as_mut() else {
                why = format!("{} ne tient rien", c.name);
                continue;
            };
            if !e::fits(which, st.id) {
                why = format!("« {} » ne va pas sur {}", e::DEFS[which as usize].name, items::name(st.id));
                continue;
            }
            if let Some(o) = (0..e::COUNT as u8).find(|o| *o != which && st.ench.level(*o) > 0 && e::clash(which, *o)) {
                why = format!("« {} » ne va pas avec « {} »", e::DEFS[which as usize].name, e::DEFS[o as usize].name);
                continue;
            }
            st.ench = st.ench.with(which, level);
            c.inv_dirty = true;
            done.push(format!("{} : {}", items::name(st.id), e::label(which, level)));
        }
        if done.is_empty() {
            return Err(why);
        }
        self.ordres.value = Some(done.len() as i32);
        Ok(done.join(" ; "))
    }

    /// /apparition [cibles] [x y z] [angle] (SpawnPointCommand) : la reapparition se fait la, quoi qu'il y ait, jusqu'au
    /// prochain futon ou toro de rappel.
    pub(crate) fn cmd_spawnpoint(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let src = self.source(id);
        let who = self.targets(id, args.first())?;
        let pos = if args.len() >= 4 { self.coords(id, &args[1..4]).map(|p| [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5])? } else { src.pos };
        let rot = match args.get(4) {
            Some(y) => [y.parse::<f64>().map_err(|_| format!("Angle invalide : {y}"))?, args.get(5).and_then(|p| p.parse().ok()).unwrap_or(0.0)],
            None => src.rot,
        };
        let mut names = Vec::new();
        for w in who {
            let Some(c) = self.clients.get(&w) else { continue };
            self.ordres.spawns.forced.insert(c.name.clone(), (pos, src.dim, rot));
            names.push(c.name.clone());
        }
        self.save_ordres();
        Ok(format!("Point de réapparition de {} : {:.0} {:.0} {:.0}", names.join(", "), pos[0], pos[1], pos[2]))
    }

    /// Le point de reapparition fixe par `/apparition`, s'il y en a un.
    pub(crate) fn forced_spawn(&self, id: u32) -> Option<([f64; 3], shared::terre::Terre, [f64; 2])> {
        let name = &self.clients.get(&id)?.name;
        self.ordres.spawns.forced.get(name).copied()
    }

    /// Un futon ou un toro remplace le point fixe par commande.
    pub(crate) fn forget_forced_spawn(&mut self, id: u32) {
        let Some(name) = self.clients.get(&id).map(|c| c.name.clone()) else { return };
        if self.ordres.spawns.forced.remove(&name).is_some() {
            self.save_ordres();
        }
    }

    /// /mode_defaut <mode> (DefaultGameModeCommands) : le mode des joueurs qui arrivent pour la premiere fois.
    pub(crate) fn cmd_default_mode(&mut self, args: &[&str]) -> Result<String, String> {
        let mode = cmd::index_of(&cmd::MODES, args[0]).ok_or_else(|| format!("Mode inconnu : {}. Choix : {}", args[0], cmd::MODES.join(", ")))?;
        if self.rules.hardcore {
            return Err("Mode extrême : le mode ne change pas".into());
        }
        self.rules.mode = mode;
        self.rules_changed();
        Ok(format!("Mode par défaut : {}", shared::rules::mode_name(mode).to_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> Server {
        lab_at(7)
    }

    fn lab_at(seed: u32) -> Server {
        let mut srv = Server::new(seed, None);
        srv.world.ensure((0, 0));
        for dz in 0..16 {
            for dx in 0..16 {
                srv.world.set([dx, 300, dz], STONE, 0);
                for dy in 1..=10 {
                    srv.world.set([dx, 300 + dy, dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.rules.cheats = true;
        srv
    }

    fn player(srv: &mut Server, id: u32, at: [f64; 3], name: &str) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.name = name.into();
        srv.clients.insert(id, cl);
        rx
    }

    fn mob(srv: &mut Server, kind: shared::mobs::Espece, at: [f64; 3]) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(kind, Vec3::from(at), 1.0, mk::max_hp(kind));
        id
    }

    fn run(srv: &mut Server, line: &str) -> Result<String, String> {
        let name = srv.clients[&1].name.clone();
        srv.command(1, &name, line.trim_start_matches('/'))
    }

    /// G12 : les selecteurs visent aussi les creatures, avec leurs arguments.
    #[test]
    fn selectors_reach_creatures_with_arguments() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [12.5, 301.0, 12.5], "Ren");
        let near = mob(&mut srv, mk::COW, [4.5, 301.0, 4.5]);
        let far = mob(&mut srv, mk::COW, [8.5, 301.0, 4.5]);
        let sheep = mob(&mut srv, mk::SHEEP, [6.5, 301.0, 8.5]);
        let n = |srv: &mut Server, w: &str| srv.entities(1, Some(w)).map(|l| l.len()).unwrap_or(0);
        assert_eq!(n(&mut srv, "@e"), 2 + srv.mobs.len());
        assert_eq!(n(&mut srv, "@e[type=cerf]"), 2);
        assert_eq!(srv.entities(1, Some("@e[type=!cerf,type=!joueur]")).unwrap(), vec![Ent::Mob(sheep)]);
        assert_eq!(srv.entities(1, Some("@e[type=cerf,sort=nearest,limit=1]")).unwrap(), vec![Ent::Mob(near)]);
        assert_eq!(srv.entities(1, Some("@e[type=cerf,sort=furthest,limit=1]")).unwrap(), vec![Ent::Mob(far)]);
        assert_eq!(srv.entities(1, Some("@n[type=!joueur]")).unwrap(), vec![Ent::Mob(near)]);
        assert_eq!(n(&mut srv, "@e[distance=..3]"), 2, "Aiko et le cerf le plus proche");
        assert_eq!(srv.entities(1, Some("@a[x=10,y=300,z=10,dx=5,dy=3,dz=5]")).unwrap(), vec![Ent::Player(2)]);
        assert!(srv.entities(1, Some("@a[gamemode=creatif]")).is_err());
        assert_eq!(srv.targets(1, Some(&"@e[type=cerf]")).unwrap_err(), "Cette commande ne vise que des joueurs");
        // /tuer vise les creatures ; les etiquettes trient.
        assert!(run(&mut srv, "/etiquette @e[type=cerf] ajouter garde").is_ok());
        assert!(run(&mut srv, "/etiquette @e[type=cerf] ajouter garde").is_err(), "deja la");
        assert!(run(&mut srv, "/etiquette @s ajouter chef").is_ok());
        assert!(srv.ordres.tags["Aiko"].contains("chef"));
        assert_eq!(n(&mut srv, "@e[tag=garde]"), 2);
        assert_eq!(n(&mut srv, "@a[tag=]"), 1, "Ren n'a pas d'etiquette");
        assert!(run(&mut srv, "/etiquette @e[type=cerf,sort=nearest,limit=1] retirer garde").is_ok());
        assert!(run(&mut srv, "/tuer @e[type=cerf,tag=!garde]").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == near).map(|m| m.hp), Some(0.0));
        assert!(srv.mobs.iter().find(|m| m.id == far).is_some_and(|m| m.hp > 0.0));
        // L'effet va aussi aux creatures.
        assert!(run(&mut srv, "/effet donner @e[type=tanuki] lenteur infini 2").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == sheep).and_then(|m| m.fx.amp(shared::effects::SLOWNESS)), Some(1));
        // Leurs etiquettes se gardent avec le monde.
        let (saves, marks) = (srv.mob_saves(), srv.mob_marks());
        let mut other = lab();
        for s in saves {
            other.restore_mob(s);
        }
        other.world.mob_marks = marks;
        other.restore_marks();
        assert_eq!(other.mobs.iter().filter(|m| m.tags == vec!["garde".to_string()]).count(), 1);
    }

    /// G12 : /executer change la source, teste, stocke et lance.
    #[test]
    fn execute_changes_the_source_tests_and_stores() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [12.5, 301.0, 12.5], "Ren");
        mob(&mut srv, mk::COW, [4.5, 301.0, 4.5]);
        mob(&mut srv, mk::COW, [8.5, 301.0, 4.5]);
        let sheep = mob(&mut srv, mk::SHEEP, [6.5, 301.0, 8.5]);
        assert_eq!(run(&mut srv, "/executer if entity @e[type=cerf]"), Ok("Test réussi : 2".into()));
        assert!(run(&mut srv, "/executer unless entity @e[type=cerf]").is_err());
        assert!(run(&mut srv, "/executer if block 2 300 2 pierre").is_ok());
        assert!(run(&mut srv, "/executer unless block 2 300 2 pierre run tuer").is_err());
        // G17 : l'air du vide hors du monde ; l'air des grottes, sous un toit.
        assert!(run(&mut srv, "/executer if block 2 -80 2 void_air").is_ok());
        assert!(run(&mut srv, "/executer if block 2 301 2 void_air").is_err());
        assert!(run(&mut srv, "/executer if block 2 299 2 air_de_grotte").is_ok());
        assert!(run(&mut srv, "/executer if block 2 320 2 cave_air").is_err());
        assert!(!srv.clients[&1].dead);
        // A la place de la creature : un bloc deux crans au-dessus d'elle.
        assert!(run(&mut srv, "/executer at @e[type=tanuki] run poser ~ ~2 ~ pierre").is_ok());
        assert_eq!(srv.world.get([6, 303, 8]).map(|b| b.0), Some(STONE));
        // En tant que Ren, a sa place.
        assert!(run(&mut srv, "/executer as @a[name=Ren] at @s run tp @s ~ ~5 ~").is_ok());
        assert_eq!(srv.clients[&2].pos, [12.5, 306.0, 12.5]);
        // Positionne, et coordonnees locales (Aiko regarde vers +Z).
        assert!(run(&mut srv, "/executer positioned 10 301 10 run invoquer tanuki ~ ~ ~").is_ok());
        assert!(srv.mobs.iter().any(|m| m.kind == mk::SHEEP && m.id != sheep && (m.pos.x - 10.5).abs() < 1e-9));
        assert!(run(&mut srv, "/executer as Aiko at @s run poser ^ ^ ^3 pierre").is_ok());
        assert_eq!(srv.world.get([2, 301, 5]).map(|b| b.0), Some(STONE));
        // Stocker : le nombre de cerfs, puis la reussite.
        assert!(run(&mut srv, "/tableau objectif ajouter compte").is_ok());
        assert!(run(&mut srv, "/executer store result score Aiko compte run executer if entity @e[type=cerf]").is_ok());
        assert_eq!(srv.scores.objectives["compte"]["Aiko"], 2);
        assert!(run(&mut srv, "/executer store success score #ok compte run tuer @e[type=uma]").is_err());
        assert_eq!(srv.scores.objectives["compte"]["#ok"], 0);
        assert!(run(&mut srv, "/executer if score Aiko compte matches 2.. run tableau score fixer #ok compte 7").is_ok());
        assert_eq!(srv.scores.objectives["compte"]["#ok"], 7);
        assert!(run(&mut srv, "/executer if score #ok compte > Aiko compte").is_ok());
        // Tourne vers un point : /tp facing.
        assert!(run(&mut srv, "/tp Aiko ~ ~ ~ facing 12.5 302.62 2.5").is_ok());
        assert!((srv.clients[&1].yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-6, "vers +X");
        assert!(run(&mut srv, "/tp Aiko ~ ~ ~ 180 0").is_ok());
        assert!((srv.clients[&1].yaw.abs() - std::f64::consts::PI).abs() < 1e-6, "vers -Z");
        // Une creature se teleporte vers un joueur.
        assert!(run(&mut srv, "/tp @e[type=cerf,sort=nearest,limit=1] Ren").is_ok());
        assert!(srv.mobs.iter().any(|m| m.kind == mk::COW && m.pos == Vec3::new(12.5, 306.0, 12.5)));
        // La regle embranchements_max borne les sources.
        srv.game.set(shared::gamerules::MAX_COMMAND_FORKS, "2").unwrap();
        assert!(run(&mut srv, "/executer as @e run dire bonjour").is_err());
    }

    /// G12 : /heure, /donner a composants, /vider filtre, /enchanter et ses incompatibilites, /apparition.
    #[test]
    fn time_give_clear_enchant_and_spawnpoint() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        assert!(run(&mut srv, "/heure fixer 1000").is_ok());
        assert!((srv.time - 1000.0 / 24000.0).abs() < 1e-9);
        let day = srv.day;
        assert!(run(&mut srv, "/heure ajouter 1d").is_ok());
        assert_eq!(srv.day, day + 1);
        assert!(run(&mut srv, "/heure lire journee").unwrap().contains("1000"));
        assert!(run(&mut srv, "/heure 12h").is_ok());
        assert!((srv.time - 0.25).abs() < 1e-9);
        assert!(run(&mut srv, "/heure nuit").is_ok());
        assert!((srv.time - 13000.0 / 24000.0).abs() < 1e-9);
        // Un katana nomme, enchante et deja use.
        assert!(run(&mut srv, "/donner Aiko katana_en_fer[nom=\"Kusanagi\",enchantements={tranchant:3},usure=10]").is_ok());
        let st = srv.clients[&1].inv.iter().flatten().next().copied().unwrap();
        assert_eq!(srv.names.get(&st.name).map(String::as_str), Some("Kusanagi"));
        assert_eq!(st.ench.level(shared::ench::SHARPNESS), 3);
        assert_eq!(st.dur, items::max_dur(st.id) - 10);
        assert!(run(&mut srv, "/enchanter @s chatiment").is_err(), "le chatiment ne va pas avec le tranchant");
        assert!(run(&mut srv, "/enchanter solidite 2").is_ok());
        // Vider : seulement des diamants, et compter sans retirer.
        assert!(run(&mut srv, "/donner diamant 10").is_ok());
        assert!(run(&mut srv, "/vider Aiko diamant 4").is_ok());
        assert_eq!(items::count(&srv.clients[&1].inv, items::DIAMOND), 6);
        assert!(run(&mut srv, "/vider Aiko diamant 0").unwrap().contains('6'));
        assert_eq!(items::count(&srv.clients[&1].inv, items::DIAMOND), 6);
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == st.id), "le katana reste");
        // Le point de reapparition fixe par commande, avec son regard.
        assert!(run(&mut srv, "/apparition Aiko 5 301 5 90").is_ok());
        srv.kill(1);
        srv.respawn(1);
        assert_eq!(srv.clients[&1].pos, [5.5, 301.0, 5.5]);
        assert!((srv.clients[&1].yaw + std::f64::consts::FRAC_PI_2).abs() < 1e-6, "90 a la Minecraft : vers -X");
        assert!(run(&mut srv, "/mode_defaut creatif").is_ok());
        assert_eq!(srv.rules.mode, shared::rules::CREATIVE);
    }

    fn drain(rx: &mpsc::Receiver<ServerMsg>) -> Vec<ServerMsg> {
        rx.try_iter().collect()
    }

    /// G12 : le tableau (criteres, operations, declencheurs), les equipes, les barres, le texte riche et les sons.
    #[test]
    fn scoreboard_teams_bars_text_and_sounds() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let rb = player(&mut srv, 2, [12.5, 301.0, 12.5], "Ren");
        mob(&mut srv, mk::COW, [4.5, 301.0, 4.5]);
        mob(&mut srv, mk::COW, [8.5, 301.0, 4.5]);
        // Operations entre scores.
        assert!(run(&mut srv, "/tableau objectif ajouter pts dummy Points").is_ok());
        assert!(run(&mut srv, "/tableau score fixer Aiko pts 5").is_ok());
        assert!(run(&mut srv, "/tableau score fixer Ren pts 3").is_ok());
        assert!(run(&mut srv, "/tableau score operation Aiko pts += Ren pts").is_ok());
        assert_eq!(srv.scores.objectives["pts"]["Aiko"], 8);
        assert!(run(&mut srv, "/tableau score operation Aiko pts >< Ren pts").is_ok());
        assert_eq!((srv.scores.objectives["pts"]["Aiko"], srv.scores.objectives["pts"]["Ren"]), (3, 8));
        assert!(run(&mut srv, "/tableau score operation Aiko pts /= #zero pts").is_ok(), "un score absent ne compte pas");
        assert!(run(&mut srv, "/tableau score fixer #zero pts 0").is_ok());
        assert!(run(&mut srv, "/tableau score operation Aiko pts /= #zero pts").is_err());
        // Un critere qui compte les morts, et qui se lit seulement.
        assert!(run(&mut srv, "/tableau objectif ajouter morts deathCount").is_ok());
        assert!(run(&mut srv, "/tableau objectif ajouter faux_critere nimporte").is_err());
        srv.scores_tick();
        srv.kill(1);
        srv.respawn(1);
        srv.scores_tick();
        assert_eq!(srv.scores.objectives["morts"].get("Aiko"), Some(&1));
        assert!(run(&mut srv, "/tableau objectif ajouter vie health").is_ok());
        assert!(run(&mut srv, "/tableau score fixer Aiko vie 3").is_err(), "se lit seulement");
        // Declencher : une fois, apres permission.
        assert!(run(&mut srv, "/tableau objectif ajouter vote trigger").is_ok());
        assert!(run(&mut srv, "/declencher vote").is_err());
        assert!(run(&mut srv, "/tableau score permettre Aiko vote").is_ok());
        assert!(run(&mut srv, "/declencher vote ajouter 4").is_ok());
        assert_eq!(srv.scores.objectives["vote"]["Aiko"], 4);
        assert!(run(&mut srv, "/declencher vote").is_err(), "une seule fois");
        // Equipes : pas de tir ami, couleur, message d'equipe, decor des noms.
        assert!(run(&mut srv, "/equipe ajouter aka Les Rouges").is_ok());
        assert!(run(&mut srv, "/equipe modifier aka tir_ami faux").is_ok());
        assert!(run(&mut srv, "/equipe modifier aka couleur rouge").is_ok());
        assert!(run(&mut srv, "/equipe rejoindre aka @a").is_ok());
        assert!(srv.friendly_spared(1, 2));
        assert!(srv.team_name("Ren").starts_with("§c") && srv.team_name("Ren").contains("Ren"));
        drain(&rb);
        assert!(run(&mut srv, "/equipe_msg on avance").is_ok());
        assert!(drain(&rb).iter().any(|m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("on avance"))));
        assert!(run(&mut srv, "/tableau objectif afficher dessous pts").is_ok());
        srv.tick = 0;
        srv.decor_tick();
        let decor = drain(&rb).into_iter().find_map(|m| if let ServerMsg::Decor { names } = m { Some(names) } else { None }).expect("decor");
        assert!(decor.iter().any(|d| d.0 == "Aiko" && d.2.starts_with("§c") && d.3.starts_with("3 ")));
        assert!(run(&mut srv, "/equipe quitter Ren").is_ok());
        assert!(!srv.friendly_spared(1, 2));
        // Barre : creee, montree, remplie par /executer stocker.
        assert!(run(&mut srv, "/barre ajouter oni Le grand oni").is_ok());
        assert!(run(&mut srv, "/barre fixer oni joueurs @a").is_ok());
        assert!(run(&mut srv, "/barre fixer oni max 10").is_ok());
        assert!(run(&mut srv, "/barre fixer oni couleur rouge").is_ok());
        assert!(run(&mut srv, "/executer store result bossbar oni valeur run executer if entity @e[type=cerf]").is_ok());
        assert_eq!(srv.ordres.bars["oni"].value, 2);
        assert_eq!(srv.bars_for("Ren"), vec![("Le grand oni".to_string(), 0.2, 2, 0)]);
        assert!(run(&mut srv, "/barre lire oni valeur").unwrap().contains('2'));
        // Texte riche.
        drain(&rb);
        assert!(run(&mut srv, r#"/texte @a {"text":"Hajime","color":"red"}"#).is_ok());
        assert!(drain(&rb).iter().any(|m| matches!(m, ServerMsg::Chat { text, kind } if *kind == shared::proto::chat::RAW && text == "§cHajime§r")));
        assert!(run(&mut srv, "/texte @a {pas du json").is_err());
        // Sons : la portee, puis le volume minimal de loin.
        // (Aiko est reparue au point d'apparition, que le relief place ou il veut : on la ramene, et l'on donne la
        // source du son plutot que celle de la console.)
        srv.clients.get_mut(&1).unwrap().pos = [2.5, 301.0, 2.5];
        assert_eq!(run(&mut srv, "/son taiko master @a 7 301 7"), Ok("Son « taiko » joué pour 2 joueur(s)".into()));
        srv.clients.get_mut(&2).unwrap().pos = [60.5, 301.0, 2.5];
        drain(&rb);
        assert!(run(&mut srv, "/son taiko master @a ~ ~ ~ 1 1 0.5").is_ok());
        let far = drain(&rb).into_iter().find_map(|m| if let ServerMsg::PlaySound { pos, volume, .. } = m { Some((pos, volume)) } else { None }).unwrap();
        assert_eq!(far.1, 0.5);
        assert!((Vec3::from(far.0).distance(Vec3::new(60.5, 301.0, 2.5)) - 2.0).abs() < 1e-6, "a deux blocs de Ren");
        assert!(run(&mut srv, "/son taiko master Ren").is_err(), "trop loin, sans volume minimal");
        assert!(run(&mut srv, "/arreter_son @a musique").is_ok());
        assert!(drain(&rb).iter().any(|m| matches!(m, ServerMsg::StopSound { cat, .. } if *cat == 1)));
    }

    /// G12 : /donnees, /objet et /butin.
    #[test]
    fn data_item_and_loot() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let cow = mob(&mut srv, mk::COW, [4.5, 301.0, 4.5]);
        let chest = [3, 301, 3];
        srv.world.chests.insert(chest, vec![None; 27]);
        // Lire un joueur, ne pas le changer.
        assert_eq!(run(&mut srv, "/donnees lire entite @s Health").map(|v| v.parse::<f64>().ok()), Ok(Some(20.0)));
        assert_eq!(srv.ordres.value, Some(20));
        assert!(run(&mut srv, "/donnees fusionner entite @s {Health:1}").is_err());
        // Une creature se renomme, se soigne, s'etiquette.
        assert!(run(&mut srv, r#"/donnees fusionner entite @e[type=cerf,limit=1] {CustomName:"Hana",Health:3,Tags:["doux"]}"#).is_ok());
        let m = srv.mobs.iter().find(|m| m.id == cow).unwrap();
        assert_eq!((m.name.as_deref(), m.hp, m.tags.clone()), (Some("Hana"), 3.0, vec!["doux".to_string()]));
        assert!(run(&mut srv, "/donnees modifier entite @e[type=cerf,limit=1] Tags append value \"calme\"").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == cow).unwrap().tags.len(), 2);
        assert!(run(&mut srv, "/donnees retirer entite @e[type=cerf,limit=1] CustomName").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == cow).unwrap().name, None);
        // Le stockage libre.
        assert!(run(&mut srv, "/donnees modifier stockage s a.b set value 3").is_ok());
        assert_eq!(run(&mut srv, "/donnees lire stockage s a.b"), Ok("3".into()));
        assert!(run(&mut srv, "/donnees modifier stockage s liste append value \"x\"").is_ok());
        assert!(run(&mut srv, "/donnees modifier stockage s liste insert 0 value \"w\"").is_ok());
        assert_eq!(run(&mut srv, "/donnees lire stockage s liste"), Ok(r#"["w","x"]"#.into()));
        assert!(run(&mut srv, "/donnees modifier stockage s vie set from entite @s Health").is_ok());
        assert_eq!(run(&mut srv, "/donnees lire stockage s vie 10"), Ok("20.0".into()));
        assert_eq!(srv.ordres.value, Some(200));
        // Un coffre.
        assert!(run(&mut srv, "/donnees fusionner bloc 3 301 3 {Items:[{Slot:0,id:diamant,count:5}]}").is_ok());
        assert_eq!(srv.world.chests[&chest][0].map(|s| (s.id, s.n)), Some((items::DIAMOND, 5)));
        assert!(run(&mut srv, "/donnees lire bloc 2 300 2").is_err(), "la pierre n'a pas de donnees");
        // /objet : remplacer, copier, modifier.
        assert!(run(&mut srv, "/objet remplacer entite @s main_gauche avec diamant 3").is_ok());
        assert_eq!(srv.clients[&1].offhand.map(|s| s.n), Some(3));
        assert!(run(&mut srv, "/objet remplacer bloc 3 301 3 conteneur.1 depuis entite @s main_gauche").is_ok());
        assert_eq!(srv.world.chests[&chest][1].map(|s| (s.id, s.n)), Some((items::DIAMOND, 3)));
        assert!(run(&mut srv, "/objet modifier entite @s main_gauche {function:set_count,count:7}").is_ok());
        assert_eq!(srv.clients[&1].offhand.map(|s| s.n), Some(7));
        assert!(run(&mut srv, "/objet remplacer entite @s barre.0 avec katana_en_fer").is_ok());
        assert!(run(&mut srv, r#"/objet modifier entite @s barre.0 [{function:"minecraft:set_damage",damage:0.5},{function:set_name,name:"Murasame"}]"#).is_ok());
        let k = srv.clients[&1].inv[0].unwrap();
        assert_eq!(k.dur, (items::max_dur(k.id) as f64 * 0.5).round() as u16);
        assert_eq!(srv.names.get(&k.name).map(String::as_str), Some("Murasame"));
        assert!(run(&mut srv, "/objet remplacer entite @e[type=cerf] main avec diamant").is_ok());
        assert!(srv.mobs.iter().find(|m| m.id == cow).unwrap().hand.is_some());
        assert!(run(&mut srv, "/objet remplacer entite @s nulle_part avec diamant").is_err());
        // /butin : une table dans le coffre, une mort dans l'inventaire, un bloc mine au sol.
        let before = srv.world.chests[&chest].iter().flatten().count();
        assert!(run(&mut srv, "/butin inserer 3 301 3 table maison").is_ok());
        assert!(srv.world.chests[&chest].iter().flatten().count() > before);
        assert!(run(&mut srv, "/butin inserer 3 301 3 table nulle_part").is_err());
        srv.clients.get_mut(&1).unwrap().inv = [None; 36];
        assert!(run(&mut srv, "/butin donner @s tuer @e[type=cerf,limit=1]").is_ok());
        assert!(srv.clients[&1].inv.iter().flatten().count() > 0);
        assert!(srv.mobs.iter().any(|m| m.id == cow && m.hp > 0.0), "la creature reste en vie");
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::PICK, 2), 1));
        let drops = srv.drops.len();
        assert!(run(&mut srv, "/butin poser 5 301 5 miner 2 300 2").is_ok());
        assert!(srv.drops.len() > drops);
        assert!(run(&mut srv, "/butin donner @s peche ~ ~ ~").is_ok());
    }

    /// G12 : /sagasu, /garder_charge, /rythme, /remplir_biome, /disperser, /monter, /tourner, /blesser, /batir.
    #[test]
    fn locate_forceload_tick_biomes_and_moves() {
        let mut srv = lab_at(424_242);
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [12.5, 301.0, 12.5], "Ren");
        let seed = srv.world.graine();
        // Chercher : une structure, le pays ou l'on est (a 0 bloc).
        assert!(run(&mut srv, "/sagasu structure village").unwrap().contains("blocs"));
        assert!(run(&mut srv, "/sagasu structure forteresse").is_err(), "pas dans ce monde");
        let here = crate::outils::snake(&format!("{:?}", shared::gen::pays_at(seed, 2, 2)));
        assert!(run(&mut srv, &format!("/sagasu biome {here}")).is_ok());
        assert_eq!(srv.ordres.value, Some(0));
        // Garder charge.
        assert!(run(&mut srv, "/garder_charge ajouter 40 40").is_ok());
        assert!(srv.ordres.forced.contains(&(0, 2, 2)));
        assert!(run(&mut srv, "/garder_charge lire 40 40").is_ok());
        assert!(run(&mut srv, "/garder_charge ajouter 0 0 400 400").is_err(), "plus de 256 chunks");
        assert!(run(&mut srv, "/garder_charge retirer tout").is_ok());
        assert!(run(&mut srv, "/garder_charge lire 40 40").is_err());
        // Le rythme : gele, puis deux pas.
        assert!(run(&mut srv, "/rythme rythme 40").is_ok());
        assert_eq!(srv.ordres.pace.tps(), 40.0);
        assert!(run(&mut srv, "/rythme pas").is_err(), "seulement gele");
        assert!(run(&mut srv, "/rythme geler").is_ok());
        let t = srv.time;
        srv.tick();
        assert_eq!(srv.time, t, "le temps est gele");
        assert!(run(&mut srv, "/rythme pas 2").is_ok());
        srv.tick();
        srv.tick();
        let t2 = srv.time;
        assert!(t2 > t);
        srv.tick();
        assert_eq!(srv.time, t2);
        assert!(run(&mut srv, "/rythme reprendre").is_ok());
        assert!(run(&mut srv, "/rythme lire").unwrap().contains("en marche"));
        // Remplir un pays (des cases de 4 x 4).
        let target = if shared::gen::pays_at(seed, 0, 0) == shared::pays::Pays::Desert { "plaine_de_susuki" } else { "dunes" };
        assert!(run(&mut srv, &format!("/remplir_biome 0 300 0 7 300 7 {target}")).is_ok());
        let want = crate::outils::pays_from(target).unwrap();
        assert!((0..8).all(|x| (0..8).all(|z| shared::gen::pays_at(seed, x, z) == want)));
        assert_eq!(srv.ordres.pays.len(), 4);
        assert!(run(&mut srv, &format!("/remplir_biome 0 300 0 7 300 7 {target}")).is_err(), "deja fait");
        shared::gen::clear_pays(seed);
        // Disperser : deux joueurs a plus de 2 blocs l'un de l'autre.
        assert!(run(&mut srv, "/disperser 8 8 2 6 faux @a").is_ok());
        let (a, b) = (srv.clients[&1].pos, srv.clients[&2].pos);
        assert!(((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() >= 2.0);
        assert!((a[0] - 8.0).abs() <= 6.5 && (b[2] - 8.0).abs() <= 6.5);
        // Monter, tourner, blesser.
        // Les ticks plus haut ont pu faire naitre des betes : seules celles de l'essai restent, pour que `limit=1` les trouve.
        srv.mobs.retain(|m| m.kind != mk::UMA && m.kind != mk::COW);
        let horse = mob(&mut srv, mk::UMA, [6.5, 301.0, 6.5]);
        let cow = mob(&mut srv, mk::COW, [3.5, 301.0, 6.5]);
        assert!(run(&mut srv, "/monter @s monter @e[type=uma,limit=1]").is_ok());
        assert_eq!(srv.clients[&1].riding, Some(horse));
        assert!(run(&mut srv, "/monter @s monter @e[type=uma,limit=1]").is_err(), "deja monte");
        assert!(run(&mut srv, "/monter @s descendre").is_ok());
        assert_eq!(srv.clients[&1].riding, None);
        assert!(run(&mut srv, "/monter @e[type=cerf,limit=1] monter @e[type=uma,limit=1]").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == cow).unwrap().seat, Some(horse));
        assert!(run(&mut srv, "/monter @e[type=uma,limit=1] monter @e[type=cerf,limit=1]").is_err(), "une boucle");
        assert!(run(&mut srv, "/monter @e[type=cerf,limit=1] descendre").is_ok());
        assert!(run(&mut srv, "/tourner @e[type=cerf,limit=1] 90 0").is_ok());
        assert!((srv.mobs.iter().find(|m| m.id == cow).unwrap().yaw - from_mc([90.0, 0.0]).0).abs() < 1e-9);
        let hp = srv.mobs.iter().find(|m| m.id == cow).unwrap().hp;
        assert!(run(&mut srv, "/blesser @e[type=cerf,limit=1] 3").is_ok());
        assert!((srv.mobs.iter().find(|m| m.id == cow).unwrap().hp - (hp - 3.0)).abs() < 1e-9);
        assert!(run(&mut srv, "/blesser @s 4 chute").is_ok());
        assert!((srv.clients[&1].hp - 16.0).abs() < 1e-6);
        assert!(run(&mut srv, "/blesser @s 1 nimporte").is_err());
        // Batir un arbre.
        srv.world.set([4, 300, 12], shared::blocks::GRASS, 0);
        assert!(run(&mut srv, "/batir arbre hinoki 4 301 12").is_ok());
        assert!(srv.world.get([4, 301, 12]).is_some_and(|(b, _)| b != AIR));
        assert!(run(&mut srv, "/batir arbre nimporte").is_err());
    }

    /// G12 : /omikuji, /chrono, /calcul, /geste, /dialogue, /filtre, /posseder, et l'administration.
    #[test]
    fn random_watch_compute_dialog_and_admin() {
        let mut srv = lab();
        let ra = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [12.5, 301.0, 12.5], "Ren");
        let cow = mob(&mut srv, mk::COW, [4.5, 301.0, 4.5]);
        for _ in 0..20 {
            assert!(run(&mut srv, "/omikuji valeur 1..6").is_ok());
            assert!((1..=6).contains(&srv.ordres.value.unwrap()));
        }
        assert!(run(&mut srv, "/omikuji valeur 3..3").is_err());
        assert!(run(&mut srv, "/omikuji valeur 1..1000 kuji").is_ok());
        let v = srv.ordres.value;
        assert!(run(&mut srv, "/omikuji reinit kuji").is_ok());
        assert!(run(&mut srv, "/omikuji valeur 1..1000 kuji").is_ok());
        let v1 = srv.ordres.value;
        assert!(run(&mut srv, "/omikuji reinit kuji").is_ok());
        assert!(run(&mut srv, "/omikuji valeur 1..1000 kuji").is_ok());
        assert_eq!(srv.ordres.value, v1, "une suite remise a zero redonne les memes tirages");
        let _ = v;
        assert!(run(&mut srv, "/chrono creer c").is_ok());
        assert!(run(&mut srv, "/chrono creer c").is_err());
        assert!(run(&mut srv, "/chrono interroger c 1000").is_ok());
        assert!(run(&mut srv, "/chrono retirer c").is_ok());
        assert!(run(&mut srv, "/chrono interroger c").is_err());
        assert_eq!(run(&mut srv, "/calcul (2 + 3) * 4"), Ok("(2 + 3) * 4 = 20".into()));
        assert_eq!(srv.ordres.value, Some(20));
        assert!(run(&mut srv, "/tableau objectif ajouter pts").is_ok());
        assert!(run(&mut srv, "/tableau score fixer Aiko pts 7").is_ok());
        assert!(run(&mut srv, "/calcul max($Aiko:pts, 2) ^ 2 % 10").is_ok());
        assert_eq!(srv.ordres.value, Some(9));
        assert!(run(&mut srv, "/calcul 1 / 0").is_err());
        assert!(run(&mut srv, "/calcul $Ren:pts").is_err());
        assert!(run(&mut srv, "/geste @s").is_ok());
        assert!(run(&mut srv, "/geste @e[type=cerf]").is_err());
        // Une boite, et son bouton qui lance une commande.
        drain(&ra);
        assert!(run(&mut srv, r#"/dialogue montrer @s {titre:"Kami",texte:["Choisis"],boutons:[{texte:"Oui",commande:"/tableau objectif ajouter dlg"}]}"#).is_ok());
        assert!(drain(&ra).iter().any(|m| matches!(m, ServerMsg::Dialog { title, buttons, .. } if title == "Kami" && buttons == &vec!["Oui".to_string()])));
        srv.dialog_choice(1, 0);
        assert!(srv.scores.objectives.contains_key("dlg"));
        srv.dialog_choice(1, 0);
        // G21 : les actions rapides (touche G) : rien d'abord, puis la boite choisie par /dialogue actions_rapides.
        srv.quick_actions(1);
        assert!(!drain(&ra).iter().any(|m| matches!(m, ServerMsg::Dialog { .. })));
        assert!(run(&mut srv, r#"/dialogue actions_rapides {titre:"Raccourcis",boutons:[{texte:"Base",commande:"/tableau objectif ajouter qa"}]}"#).is_ok());
        srv.quick_actions(1);
        assert!(drain(&ra).iter().any(|m| matches!(m, ServerMsg::Dialog { title, .. } if title == "Raccourcis")));
        srv.dialog_choice(1, 0);
        assert!(srv.scores.objectives.contains_key("qa"));
        assert!(run(&mut srv, "/dialogue actions_rapides effacer").is_ok());
        assert!(srv.ordres.quick_actions.is_none());
        assert!(run(&mut srv, "/filtre @s kappa").is_ok());
        assert!(drain(&ra).iter().any(|m| matches!(m, ServerMsg::PostEffect { kind: 2 })));
        assert!(run(&mut srv, "/filtre @s nimporte").is_err());
        // Posseder : seulement en spectateur.
        assert!(run(&mut srv, "/posseder @e[type=cerf,limit=1]").is_err());
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SPECTATOR;
        assert!(run(&mut srv, "/posseder @e[type=cerf,limit=1]").is_ok());
        assert!(drain(&ra).iter().any(|m| matches!(m, ServerMsg::Spectate { target: Some((true, id)) } if *id == cow)));
        assert!(run(&mut srv, "/tuer @e[type=cerf]").is_ok());
        srv.spectate_tick();
        assert!(srv.ordres.spectating.is_empty(), "la cible morte, on revient a soi");
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        // L'administration : un operateur lance la triche meme sans triche.
        srv.rules.cheats = false;
        assert!(!srv.may_run(2, "tuer"));
        srv.rules.cheats = true;
        assert!(run(&mut srv, "/op Ren").is_ok());
        srv.rules.cheats = false;
        assert!(srv.may_run(2, "tuer"));
        srv.rules.cheats = true;
        assert!(run(&mut srv, "/deop Ren").is_ok());
        let ren = srv.clients[&2].account;
        assert!(run(&mut srv, "/bannir Ren triche").is_ok());
        assert!(!srv.clients.contains_key(&2), "dehors");
        assert_eq!(srv.gate(9, &ren, "Ren").as_deref(), Some("vous êtes banni de ce serveur : triche"));
        assert!(run(&mut srv, "/bannis").unwrap().contains("Ren"));
        assert!(run(&mut srv, "/gracier Ren").is_ok());
        assert_eq!(srv.gate(9, &ren, "Ren"), None);
        srv.ordres.ips.insert(9, "10.0.0.9".into());
        assert!(run(&mut srv, "/bannir_ip 10.0.0.9").is_ok());
        assert!(srv.gate(9, &ren, "Ren").is_some());
        assert!(run(&mut srv, "/gracier_ip 10.0.0.9").is_ok());
        assert!(run(&mut srv, "/liste_blanche activer").is_ok());
        assert!(!srv.clients.contains_key(&1), "Aiko n'est pas sur la liste : dehors");
        let _c = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        srv.ordres.whitelist_on = false;
        assert!(run(&mut srv, "/liste_blanche ajouter Ren").is_ok());
        srv.ordres.whitelist_on = true;
        assert_eq!(srv.gate(9, &ren, "Ren"), None);
        assert!(srv.gate(9, &ren, "Kai").is_some());
        srv.ordres.whitelist_on = false;
        assert!(run(&mut srv, "/version").unwrap().contains("protocole"));
        assert!(run(&mut srv, "/mesure demarrer").is_ok());
        srv.tick();
        assert!(run(&mut srv, "/mesure arreter").unwrap().contains("1 ticks"));
        assert!(run(&mut srv, "/sauver desactiver").is_ok());
        assert!(srv.ordres.autosave_off);
        let rc = player(&mut srv, 3, [5.5, 301.0, 5.5], "Kai");
        assert!(run(&mut srv, "/transferer exemple.org 25565 Kai").is_ok());
        assert!(drain(&rc).iter().any(|m| matches!(m, ServerMsg::Transfer { host, port: 25565 } if host == "exemple.org")));
        assert!(run(&mut srv, "/inactivite 1").is_ok());
        assert!(run(&mut srv, "/arreter").is_ok());
        assert!(srv.ordres.stop);
    }

    /// G12 : /executer invoquer, on, si pays|donnees|objets, stocker dans des donnees.
    #[test]
    fn execute_summon_relations_data_and_items() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        assert!(run(&mut srv, "/executer positioned 6 301 6 summon cerf run etiquette @s ajouter neuf").is_ok());
        assert!(run(&mut srv, r#"/invoquer tanuki 9 301 9 {CustomName:"Pon",Tags:["rond"]}"#).is_ok());
        assert!(srv.mobs.iter().any(|m| m.name.as_deref() == Some("Pon") && m.tags == vec!["rond".to_string()]));
        let cow = srv.mobs.iter().find(|m| m.tags.contains(&"neuf".to_string())).map(|m| m.id).expect("invoque et etiquete");
        let here = crate::outils::snake(&format!("{:?}", shared::gen::pays_at(srv.world.graine(), 2, 2)));
        assert!(run(&mut srv, &format!("/executer if biome ~ ~ ~ {here}")).is_ok());
        assert!(run(&mut srv, "/executer if data entity @s Health").is_ok());
        assert!(run(&mut srv, "/executer unless data storage s x").is_ok());
        assert!(run(&mut srv, "/donner diamant 5").is_ok());
        assert_eq!(run(&mut srv, "/executer if items entity @s conteneur.* diamant"), Ok("Test réussi : 5".into()));
        assert!(run(&mut srv, "/executer if items entity @s armure.tete diamant").is_err());
        assert!(run(&mut srv, "/executer store result storage s n int 1 run calcul 6*7").is_ok());
        assert_eq!(run(&mut srv, "/donnees lire stockage s n"), Ok("42".into()));
        assert!(run(&mut srv, "/executer store result entity @e[type=cerf,limit=1] Health float 0.5 run calcul 8").is_ok());
        assert_eq!(srv.mobs.iter().find(|m| m.id == cow).map(|m| m.hp), Some(4.0));
        let horse = mob(&mut srv, mk::UMA, [8.5, 301.0, 8.5]);
        assert!(run(&mut srv, "/monter @e[type=cerf,limit=1] monter @e[type=uma,limit=1]").is_ok());
        assert!(run(&mut srv, "/executer as @e[type=uma] on passengers run etiquette @s ajouter assis").is_ok());
        assert!(srv.mobs.iter().find(|m| m.id == cow).unwrap().tags.contains(&"assis".to_string()));
        assert!(run(&mut srv, "/executer as @e[type=cerf] on vehicle run etiquette @s ajouter porteur").is_ok());
        assert!(srv.mobs.iter().find(|m| m.id == horse).unwrap().tags.contains(&"porteur".to_string()));
    }
}
