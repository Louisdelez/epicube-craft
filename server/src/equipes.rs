//! G12 : les equipes, les barres de boss, le texte riche et les sons des commandes de Minecraft 26.3 :
//! - `/equipe` (TeamCommand) : nom montre, couleur, prefixe et suffixe, tir ami, noms visibles ou caches, messages
//!   de mort ; les membres sont des joueurs (par nom) ou des creatures ; `/equipe_msg` (TeamMsgCommand) ;
//! - le decor des noms (`ServerMsg::Decor`) : equipe, score de la liste des joueurs, score sous le nom ;
//! - `/barre` (BossBarCommands) : nom, couleur, style, valeur, maximum, visibilite, joueurs qui la voient ;
//! - `/texte` (TellRawCommand) et les composants JSON (voir `shared::texte`) ;
//! - `/son` et `/arreter_son` (PlaySoundCommand, StopSoundCommand).
use super::*;
use crate::ordres::Ent;
use shared::commands as cmd;
use std::collections::BTreeSet;

fn yes() -> bool {
    true
}

/// Une equipe.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Team {
    pub display: String,
    /// Le code de sa couleur (voir `shared::texte`), vide : aucune.
    pub color: String,
    pub prefix: String,
    pub suffix: String,
    #[serde(default = "yes")]
    pub friendly_fire: bool,
    #[serde(default = "yes")]
    pub see_invisibles: bool,
    /// Noms au-dessus des tetes et messages de mort : 0 toujours, 1 jamais, 2 caches aux autres equipes, 3 caches a
    /// la sienne.
    pub nametag: u8,
    pub death_messages: u8,
    /// Les poussees entre corps : 0 toujours, 1 jamais, 2 pas avec les autres equipes, 3 pas avec la sienne.
    pub collision: u8,
    /// Ses joueurs, par nom.
    pub members: BTreeSet<String>,
}

/// Les quatre reglages de visibilite, en francais et en anglais.
fn visibility(word: &str) -> Option<u8> {
    match cmd::plain(word).as_str() {
        "toujours" | "always" => Some(0),
        "jamais" | "never" => Some(1),
        "cacher_aux_autres" | "hideforotherteams" | "pas_les_autres" | "pushotherteams" => Some(2),
        "cacher_aux_siens" | "hideforownteam" | "pas_les_siens" | "pushownteam" => Some(3),
        _ => None,
    }
}

/// Une barre de boss.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Bar {
    pub name: String,
    /// 0 rose, 1 bleu, 2 rouge, 3 vert, 4 jaune, 5 violet, 6 blanc.
    pub color: u8,
    /// 0 pleine, 1 a 4 : 6, 10, 12, 20 crans.
    pub style: u8,
    pub value: i32,
    pub max: i32,
    pub visible: bool,
    pub players: BTreeSet<String>,
}

impl Default for Bar {
    fn default() -> Bar {
        Bar { name: String::new(), color: 6, style: 0, value: 0, max: 100, visible: true, players: BTreeSet::new() }
    }
}

const BAR_COLORS: [(&str, &str); 7] = [("pink", "rose"), ("blue", "bleu"), ("red", "rouge"), ("green", "vert"), ("yellow", "jaune"), ("purple", "violet"), ("white", "blanc")];
const BAR_STYLES: [(&str, &str); 5] = [("progress", "pleine"), ("notched_6", "crans_6"), ("notched_10", "crans_10"), ("notched_12", "crans_12"), ("notched_20", "crans_20")];

fn pick(list: &[(&str, &str)], word: &str) -> Option<u8> {
    let w = cmd::plain(word);
    list.iter().position(|(a, b)| *a == w || *b == w).map(|i| i as u8)
}

/// Ce que resout un composant de texte, pour une commande.
struct Resolve<'a> {
    srv: &'a mut Server,
    id: u32,
}

impl shared::texte::Resolver for Resolve<'_> {
    fn selector(&mut self, sel: &str) -> String {
        match self.srv.entities(self.id, Some(sel)) {
            Ok(list) => list.iter().map(|e| self.srv.ent_name(*e)).collect::<Vec<_>>().join(", "),
            Err(_) => String::new(),
        }
    }
    fn score(&mut self, name: &str, objective: &str) -> String {
        let src = self.srv.source(self.id);
        let who = if name == "*" { self.srv.source(self.id).who.map(|e| vec![self.srv.holder(e)]).unwrap_or_default() } else { self.srv.holders(self.id, &src, name).unwrap_or_default() };
        who.first().and_then(|h| self.srv.scores.objectives.get(objective).and_then(|t| t.get(h))).map(|v| v.to_string()).unwrap_or_default()
    }
}

impl Server {
    /// Un texte de commande : un composant JSON rendu en ligne riche, ou le texte tel quel.
    pub(crate) fn rich(&mut self, id: u32, text: &str) -> String {
        shared::texte::render_text(text, &mut Resolve { srv: self, id })
    }

    /// L'equipe d'un joueur, par son nom.
    pub(crate) fn team_of(&self, name: &str) -> Option<String> {
        self.ordres.teams.iter().find(|(_, t)| t.members.contains(name)).map(|(n, _)| n.clone())
    }

    /// Deux joueurs de la meme equipe sans tir ami ne se blessent pas.
    pub(crate) fn friendly_spared(&self, a: u32, b: u32) -> bool {
        let (Some(x), Some(y)) = (self.clients.get(&a), self.clients.get(&b)) else { return false };
        match (self.team_of(&x.name), self.team_of(&y.name)) {
            (Some(t), Some(u)) if t == u => !self.ordres.teams[&t].friendly_fire,
            _ => false,
        }
    }

    /// Le nom d'un joueur paré de son equipe (prefixe, couleur, suffixe).
    pub(crate) fn team_name(&self, name: &str) -> String {
        match self.team_of(name).and_then(|t| self.ordres.teams.get(&t)) {
            Some(t) if !t.color.is_empty() || !t.prefix.is_empty() || !t.suffix.is_empty() => format!("{}{}{name}§r{}§r", t.prefix, t.color, t.suffix),
            _ => name.to_string(),
        }
    }

    /// Le message de mort d'un joueur, a qui le voit selon son equipe (deathMessageVisibility).
    pub(crate) fn announce_death(&mut self, id: u32, message: &str) {
        let Some(name) = self.clients.get(&id).map(|c| c.name.clone()) else { return };
        let team = self.team_of(&name);
        let rule = team.as_ref().and_then(|t| self.ordres.teams.get(t)).map_or(0, |t| t.death_messages);
        if rule == 0 {
            return self.announce(message, shared::proto::chat::INFO);
        }
        println!("{message}");
        for c in self.clients.values().filter(|c| c.ready) {
            let same = self.team_of(&c.name) == team;
            let sees = match rule {
                1 => false,
                2 => same,
                _ => !same,
            };
            if sees || c.name == name {
                c.send(ServerMsg::Chat { text: message.to_string(), kind: shared::proto::chat::INFO });
            }
        }
    }

    /// /equipe liste|ajouter|retirer|vider|rejoindre|quitter|modifier ...
    pub(crate) fn cmd_team(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/equipe liste [equipe] | ajouter <nom> [nom montré] | retirer <nom> | vider <nom> | rejoindre <nom> [membres] | quitter <membres> | modifier <nom> <option> <valeur>";
        let op = cmd::plain(args[0]);
        let team_arg = |k: usize| args.get(k).map(|s| s.to_string()).ok_or_else(|| usage.to_string());
        let out = match op.as_str() {
            "liste" | "list" => match args.get(1) {
                Some(t) => {
                    let team = self.ordres.teams.get(*t).ok_or_else(|| format!("Pas d'équipe {t}"))?;
                    let mobs: Vec<String> = self.mobs.iter().filter(|m| m.team.as_deref() == Some(*t)).map(|m| self.ent_name(Ent::Mob(m.id))).collect();
                    let all: Vec<String> = team.members.iter().cloned().chain(mobs).collect();
                    self.ordres.value = Some(all.len() as i32);
                    return Ok(format!("{t} : {}", if all.is_empty() { "personne".into() } else { all.join(", ") }));
                }
                None => {
                    let list: Vec<String> = self.ordres.teams.keys().cloned().collect();
                    self.ordres.value = Some(list.len() as i32);
                    return Ok(if list.is_empty() { "Aucune équipe".into() } else { format!("Équipes : {}", list.join(", ")) });
                }
            },
            "ajouter" | "add" => {
                let name = team_arg(1)?;
                if self.ordres.teams.contains_key(&name) {
                    return Err(format!("L'équipe {name} existe déjà"));
                }
                let display = if args.len() > 2 { self.rich(id, &args[2..].join(" ")) } else { name.clone() };
                self.ordres.teams.insert(name.clone(), Team { display, friendly_fire: true, see_invisibles: true, ..Default::default() });
                format!("Équipe {name} créée")
            }
            "retirer" | "remove" => {
                let name = team_arg(1)?;
                self.ordres.teams.remove(&name).ok_or_else(|| format!("Pas d'équipe {name}"))?;
                for m in self.mobs.iter_mut().filter(|m| m.team.as_deref() == Some(name.as_str())) {
                    m.team = None;
                }
                format!("Équipe {name} retirée")
            }
            "vider" | "empty" => {
                let name = team_arg(1)?;
                let t = self.ordres.teams.get_mut(&name).ok_or_else(|| format!("Pas d'équipe {name}"))?;
                let n = t.members.len();
                t.members.clear();
                let mut m_n = 0;
                for m in self.mobs.iter_mut().filter(|m| m.team.as_deref() == Some(name.as_str())) {
                    m.team = None;
                    m_n += 1;
                }
                if n + m_n == 0 {
                    return Err(format!("L'équipe {name} est déjà vide"));
                }
                format!("Équipe {name} vidée ({} membres)", n + m_n)
            }
            "rejoindre" | "join" => {
                let name = team_arg(1)?;
                if !self.ordres.teams.contains_key(&name) {
                    return Err(format!("Pas d'équipe {name}"));
                }
                let who = self.entities(id, args.get(2).copied())?;
                self.set_team(&who, Some(&name));
                format!("{} rejoint {name}", self.ent_names(&who))
            }
            "quitter" | "leave" => {
                let who = self.entities(id, args.get(1).copied())?;
                self.set_team(&who, None);
                format!("{} quitte son équipe", self.ent_names(&who))
            }
            "modifier" | "modify" => {
                let name = team_arg(1)?;
                if !self.ordres.teams.contains_key(&name) {
                    return Err(format!("Pas d'équipe {name}"));
                }
                let opt = cmd::plain(args.get(2).ok_or(usage)?);
                let raw = args.get(3..).map(|v| v.join(" ")).unwrap_or_default();
                let flag = |w: &str| -> Result<bool, String> {
                    match cmd::plain(w).as_str() {
                        "vrai" | "true" | "oui" => Ok(true),
                        "faux" | "false" | "non" => Ok(false),
                        _ => Err(format!("vrai ou faux : {w}")),
                    }
                };
                let rich = self.rich(id, &raw);
                let t = self.ordres.teams.get_mut(&name).unwrap();
                match opt.as_str() {
                    "couleur" | "color" => t.color = if matches!(cmd::plain(&raw).as_str(), "reset" | "aucune") { String::new() } else { shared::texte::color_code(&raw).ok_or_else(|| format!("Couleur inconnue : {raw}"))? },
                    "nom" | "displayname" => t.display = rich,
                    "prefixe" | "prefix" => t.prefix = rich,
                    "suffixe" | "suffix" => t.suffix = rich,
                    "tir_ami" | "friendlyfire" => t.friendly_fire = flag(&raw)?,
                    "voir_invisibles" | "seefriendlyinvisibles" => t.see_invisibles = flag(&raw)?,
                    "nom_visible" | "nametagvisibility" => t.nametag = visibility(&raw).ok_or("toujours, jamais, cacher_aux_autres ou cacher_aux_siens")?,
                    "messages_de_mort" | "deathmessagevisibility" => t.death_messages = visibility(&raw).ok_or("toujours, jamais, cacher_aux_autres ou cacher_aux_siens")?,
                    "collisions" | "collisionrule" => t.collision = visibility(&raw).ok_or("toujours, jamais, pas_les_autres ou pas_les_siens")?,
                    _ => return Err("couleur, nom, prefixe, suffixe, tir_ami, voir_invisibles, nom_visible, messages_de_mort ou collisions".into()),
                }
                format!("Équipe {name} modifiée")
            }
            _ => return Err(usage.into()),
        };
        self.save_ordres();
        self.ordres.decor_dirty = true;
        Ok(out)
    }

    /// Met des entites dans une equipe (ou hors de toute equipe).
    fn set_team(&mut self, who: &[Ent], team: Option<&str>) {
        for e in who {
            match *e {
                Ent::Player(p) => {
                    let Some(name) = self.clients.get(&p).map(|c| c.name.clone()) else { continue };
                    for t in self.ordres.teams.values_mut() {
                        t.members.remove(&name);
                    }
                    if let Some(t) = team.and_then(|t| self.ordres.teams.get_mut(t)) {
                        t.members.insert(name);
                    }
                }
                Ent::Mob(m) => {
                    if let Some(m) = self.mobs.iter_mut().find(|x| x.id == m) {
                        m.team = team.map(str::to_string);
                    }
                }
                Ent::Drop(_) => {}
            }
        }
    }

    /// /equipe_msg <message> : a son equipe seulement.
    pub(crate) fn cmd_team_msg(&mut self, id: u32, text: &str) -> Result<String, String> {
        let name = self.clients.get(&id).map(|c| c.name.clone()).ok_or("Joueur introuvable")?;
        let team = self.team_of(&name).ok_or("Vous n'êtes dans aucune équipe")?;
        let t = &self.ordres.teams[&team];
        let line = format!("-> [{}§r] <{}> {text}", t.display, self.team_name(&name));
        for c in self.clients.values().filter(|c| c.ready && t.members.contains(&c.name)) {
            c.send(ServerMsg::Chat { text: line.clone(), kind: shared::proto::chat::WHISPER });
        }
        Ok(String::new())
    }

    /// Renvoie a chacun le decor des noms, s'il a change (toutes les demi-secondes au plus).
    pub(crate) fn decor_tick(&mut self) {
        if self.tick % 10 != 0 {
            return;
        }
        let players: Vec<(u32, String)> = self.clients.iter().filter(|(_, c)| c.ready && !c.name.is_empty()).map(|(i, c)| (*i, c.name.clone())).collect();
        let list = self.scores.list.clone().and_then(|o| self.scores.objectives.get(&o).cloned());
        let below = self.scores.below.clone().and_then(|o| Some((self.scores.display(&o), self.scores.objectives.get(&o)?.clone())));
        for (viewer, vname) in &players {
            let vteam = self.team_of(vname);
            let mut out = Vec::new();
            for (_, name) in &players {
                let team = self.team_of(name);
                let shown = self.team_name(name);
                let tab = match list.as_ref().and_then(|l| l.get(name)) {
                    Some(v) => format!("{shown} §e{v}"),
                    None => shown.clone(),
                };
                let rule = team.as_ref().and_then(|t| self.ordres.teams.get(t)).map_or(0, |t| t.nametag);
                let same = vteam.is_some() && vteam == team;
                let head = match rule {
                    1 => String::new(),
                    2 if !same => String::new(),
                    3 if same => String::new(),
                    _ => shown.clone(),
                };
                let under = below.as_ref().and_then(|(d, t)| t.get(name).map(|v| format!("{v} {d}"))).unwrap_or_default();
                if tab != *name || head != *name || !under.is_empty() {
                    out.push((name.clone(), tab, head, under));
                }
            }
            if self.ordres.decor_sent.get(viewer) != Some(&out) {
                if let Some(c) = self.clients.get(viewer) {
                    c.send(ServerMsg::Decor { names: out.clone() });
                }
                self.ordres.decor_sent.insert(*viewer, out);
            }
        }
        self.ordres.decor_sent.retain(|v, _| players.iter().any(|p| p.0 == *v));
        // G34 : les equipes et leurs membres en ligne, pour la barre du spectateur.
        let teams: Vec<(String, String, Vec<String>, u8)> = self
            .ordres
            .teams
            .iter()
            .filter_map(|(n, t)| {
                let on: Vec<String> = players.iter().filter(|p| t.members.contains(&p.1)).map(|p| p.1.clone()).collect();
                let shown = if t.display.is_empty() { n.clone() } else { shared::texte::strip(&t.display) };
                (!on.is_empty()).then(|| (n.clone(), shown, on, t.collision))
            })
            .collect();
        for (viewer, _) in &players {
            if self.ordres.teams_sent.get(viewer) != Some(&teams) {
                if let Some(c) = self.clients.get(viewer) {
                    c.send(ServerMsg::Teams { list: teams.clone() });
                }
                self.ordres.teams_sent.insert(*viewer, teams.clone());
            }
        }
        self.ordres.teams_sent.retain(|v, _| players.iter().any(|p| p.0 == *v));
        self.ordres.decor_dirty = false;
    }

    /// Renvoie a chacun les barres qu'il voit.
    pub(crate) fn send_bars(&self) {
        for c in self.clients.values().filter(|c| c.ready) {
            c.send(ServerMsg::BossBars { bars: self.bars_for(&c.name) });
        }
    }

    pub(crate) fn bars_for(&self, name: &str) -> Vec<(String, f32, u8, u8)> {
        self.ordres.bars.values().filter(|b| b.visible && b.players.contains(name)).map(|b| (b.name.clone(), if b.max > 0 { b.value as f32 / b.max as f32 } else { 0.0 }, b.color, b.style)).collect()
    }

    /// /barre ajouter <id> <nom> | retirer <id> | liste | lire <id> valeur|max|visible|joueurs |
    /// fixer <id> nom|couleur|style|valeur|max|visible|joueurs <...>
    pub(crate) fn cmd_bossbar(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/barre ajouter <id> <nom> | retirer <id> | liste | lire <id> valeur|max|visible|joueurs | fixer <id> nom|couleur|style|valeur|max|visible|joueurs <valeur>";
        let op = cmd::plain(args[0]);
        let key = |k: usize| args.get(k).map(|s| s.to_string()).ok_or_else(|| usage.to_string());
        let out = match op.as_str() {
            "liste" | "list" => {
                let list: Vec<String> = self.ordres.bars.iter().map(|(k, b)| format!("{k} ({})", shared::texte::strip(&b.name))).collect();
                self.ordres.value = Some(list.len() as i32);
                return Ok(if list.is_empty() { "Aucune barre".into() } else { format!("Barres : {}", list.join(", ")) });
            }
            "ajouter" | "add" => {
                let k = key(1)?;
                if self.ordres.bars.contains_key(&k) {
                    return Err(format!("La barre {k} existe déjà"));
                }
                let name = self.rich(id, &args.get(2..).ok_or(usage)?.join(" "));
                self.ordres.bars.insert(k.clone(), Bar { name, ..Default::default() });
                format!("Barre {k} créée")
            }
            "retirer" | "remove" => {
                let k = key(1)?;
                self.ordres.bars.remove(&k).ok_or_else(|| format!("Pas de barre {k}"))?;
                format!("Barre {k} retirée")
            }
            "lire" | "get" => {
                let k = key(1)?;
                let b = self.ordres.bars.get(&k).ok_or_else(|| format!("Pas de barre {k}"))?;
                let (v, text) = match cmd::plain(args.get(2).ok_or(usage)?).as_str() {
                    "valeur" | "value" => (b.value, format!("valeur {}", b.value)),
                    "max" => (b.max, format!("maximum {}", b.max)),
                    "visible" => (b.visible as i32, format!("visible : {}", if b.visible { "oui" } else { "non" })),
                    "joueurs" | "players" => (b.players.len() as i32, format!("joueurs : {}", b.players.iter().cloned().collect::<Vec<_>>().join(", "))),
                    _ => return Err(usage.into()),
                };
                self.ordres.value = Some(v);
                return Ok(format!("{k} : {text}"));
            }
            "fixer" | "set" => {
                let k = key(1)?;
                if !self.ordres.bars.contains_key(&k) {
                    return Err(format!("Pas de barre {k}"));
                }
                let what = cmd::plain(args.get(2).ok_or(usage)?);
                let raw = args.get(3..).map(|v| v.join(" ")).unwrap_or_default();
                let players = if matches!(what.as_str(), "joueurs" | "players") && !raw.is_empty() { Some(self.targets(id, args.get(3))?) } else { None };
                let rich = self.rich(id, &raw);
                let names: Option<BTreeSet<String>> = players.map(|p| p.iter().filter_map(|i| self.clients.get(i).map(|c| c.name.clone())).collect());
                let b = self.ordres.bars.get_mut(&k).unwrap();
                let num = |w: &str| w.trim().parse::<i32>().map_err(|_| format!("Nombre invalide : {w}"));
                match what.as_str() {
                    "nom" | "name" => b.name = rich,
                    "couleur" | "color" => b.color = pick(&BAR_COLORS, &raw).ok_or("rose, bleu, rouge, vert, jaune, violet ou blanc")?,
                    "style" => b.style = pick(&BAR_STYLES, &raw).ok_or("pleine, crans_6, crans_10, crans_12 ou crans_20")?,
                    "valeur" | "value" => b.value = num(&raw)?.max(0),
                    "max" => b.max = num(&raw)?.max(1),
                    "visible" => b.visible = matches!(cmd::plain(&raw).as_str(), "vrai" | "true" | "oui"),
                    "joueurs" | "players" => b.players = names.unwrap_or_default(),
                    _ => return Err(usage.into()),
                }
                format!("Barre {k} modifiée")
            }
            _ => return Err(usage.into()),
        };
        self.save_ordres();
        self.send_bars();
        Ok(out)
    }

    /// Range une valeur dans une barre (`/executer stocker ... barre <id> valeur|max`).
    pub(crate) fn store_bar(&mut self, key: &str, max: bool, v: i32) {
        if let Some(b) = self.ordres.bars.get_mut(key) {
            if max {
                b.max = v.max(1);
            } else {
                b.value = v.max(0);
            }
            self.send_bars();
        }
    }

    /// /texte <cibles> <composant JSON>
    pub(crate) fn cmd_tellraw(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.targets(id, args.first())?;
        let raw = args.get(1..).map(|v| v.join(" ")).filter(|t| !t.is_empty()).ok_or("/texte <cibles> <texte JSON>")?;
        if serde_json::from_str::<serde_json::Value>(raw.trim()).is_err() {
            return Err(format!("Texte JSON invalide : {raw}"));
        }
        let text = self.rich(id, &raw);
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::Chat { text: text.clone(), kind: shared::proto::chat::RAW });
            }
        }
        Ok(String::new())
    }

    /// /son <son> [categorie] [cibles] [x y z] [volume] [hauteur] [volume_min]
    pub(crate) fn cmd_playsound(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let name = shared::selecteur::bare(args[0]).replace('.', "_");
        let mut k = 1;
        let cat = match args.get(k).and_then(|w| sound_cat(w)) {
            Some(c) => {
                k += 1;
                c
            }
            None => 0,
        };
        let who = match args.get(k) {
            Some(w) if !w.starts_with('~') && !w.starts_with('^') && w.parse::<f64>().is_err() => {
                k += 1;
                self.targets(id, Some(w))?
            }
            _ => self.targets(id, None)?,
        };
        let src = self.source(id);
        let pos = if args.len() >= k + 3 {
            let p = self.pos3(&src, &args[k..k + 3])?;
            k += 3;
            p
        } else {
            src.pos
        };
        let num = |w: Option<&&str>, d: f32, lo: f32, hi: f32| -> Result<f32, String> { w.map_or(Ok(d), |w| w.parse::<f32>().map(|v| v.clamp(lo, hi)).map_err(|_| format!("Nombre invalide : {w}"))) };
        let volume = num(args.get(k), 1.0, 0.0, f32::MAX)?;
        let pitch = num(args.get(k + 1), 1.0, 0.5, 2.0)?;
        let min_volume = num(args.get(k + 2), 0.0, 0.0, 1.0)?;
        // La portee : 16 blocs, multipliee par un volume au-dessus de 1 (Minecraft).
        let range = 16.0 * volume.max(1.0);
        let mut heard = 0;
        for w in &who {
            let Some(c) = self.clients.get(w) else { continue };
            if c.dim != src.dim {
                continue;
            }
            let d = Vec3::from(c.pos).distance(Vec3::from(pos)) as f32;
            if d <= range {
                c.send(ServerMsg::PlaySound { name: name.clone(), pos, volume: volume.min(1.0), pitch, cat, range });
            } else if min_volume > 0.0 {
                // Trop loin : a deux blocs de lui, du cote du son, au volume minimal.
                let to = Vec3::from(c.pos) + (Vec3::from(pos) - Vec3::from(c.pos)).normalize_or_zero() * 2.0;
                c.send(ServerMsg::PlaySound { name: name.clone(), pos: to.to_array(), volume: min_volume, pitch, cat, range: 16.0 });
            } else {
                continue;
            }
            heard += 1;
        }
        if heard == 0 {
            return Err("Personne ne l'entend".into());
        }
        self.ordres.value = Some(heard);
        Ok(format!("Son « {name} » joué pour {heard} joueur(s)"))
    }

    /// /arreter_son [cibles] [categorie|*] [son]
    pub(crate) fn cmd_stopsound(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.targets(id, args.first())?;
        let cat = match args.get(1) {
            Some(&"*") | None => 255,
            Some(w) => sound_cat(w).ok_or_else(|| format!("Catégorie inconnue : {w}"))?,
        };
        let name = args.get(2).map(|w| shared::selecteur::bare(w).replace('.', "_")).unwrap_or_default();
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::StopSound { cat, name: name.clone() });
            }
        }
        Ok(format!("Sons arrêtés pour {} joueur(s)", who.len()))
    }
}

/// Une categorie de son de `/son` (en anglais ou en francais).
pub fn sound_cat(word: &str) -> Option<u8> {
    let w = cmd::plain(word);
    shared::proto::SOUND_CATS.iter().position(|(a, b)| *a == w || *b == w).map(|i| i as u8)
}
