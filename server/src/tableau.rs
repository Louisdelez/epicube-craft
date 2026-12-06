//! Le tableau des scores, comme celui de Minecraft 26.3 (ScoreboardCommand, TriggerCommand, ObjectiveCriteria) :
//! - des objectifs, chacun avec son critere et son nom montre ; un score par nom (joueur, entite ou faux joueur
//!   « #total ») ;
//! - les criteres : `dummy` (libre), `trigger` (le joueur le change avec `/declencher`), ceux qui comptent
//!   (`deathCount`, `playerKillCount`, `totalKillCount`, et les statistiques du carnet `minecraft.custom:minecraft.<cle>`),
//!   et ceux qui suivent un etat sans qu'on puisse les changer (`health`, `food`, `level`, `xp`, `air`, `armor`) ;
//! - trois emplacements : sur le cote, dans la liste des joueurs, sous le nom ;
//! - les operations `+= -= *= /= %= = < > ><`.
use super::*;
use shared::commands as cmd;
use std::collections::{BTreeMap, BTreeSet};

/// Le tableau des scores.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Scoreboard {
    pub objectives: BTreeMap<String, BTreeMap<String, i32>>,
    /// L'objectif affiche sur le cote.
    pub shown: Option<String>,
    /// Les criteres (absent : `dummy`).
    pub criteria: BTreeMap<String, String>,
    /// Les noms montres (absent : le nom de l'objectif).
    pub names: BTreeMap<String, String>,
    /// L'objectif de la liste des joueurs, et celui qui s'ecrit sous leur nom.
    pub list: Option<String>,
    pub below: Option<String>,
    /// Qui peut se servir de `/declencher` sur quel objectif (une fois).
    pub enabled: BTreeSet<(String, String)>,
}

/// Les criteres en lecture seule (ils suivent l'etat du joueur).
pub const READ_ONLY: [&str; 6] = ["health", "food", "level", "xp", "air", "armor"];

/// Le critere tient-il a une statistique du carnet ? Laquelle.
pub fn stat_of(criterion: &str) -> Option<Vec<u16>> {
    use shared::kiroku as k;
    match criterion {
        "deathCount" => Some(vec![k::DEATHS]),
        "playerKillCount" => Some(vec![k::PLAYER_KILLS]),
        "totalKillCount" => Some(vec![k::PLAYER_KILLS, k::MOB_KILLS]),
        c => {
            let key = c.strip_prefix("minecraft.custom:")?;
            let key = shared::selecteur::bare(key);
            k::CUSTOM.iter().find(|s| s.1 == key).map(|s| vec![s.0])
        }
    }
}

/// Un critere connu ?
pub fn valid_criterion(c: &str) -> bool {
    c == "dummy" || c == "trigger" || READ_ONLY.contains(&c) || stat_of(c).is_some()
}

impl Scoreboard {
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if let Some(s) = &self.shown {
            out += &format!("affiche={s}\n");
        }
        if let Some(s) = &self.list {
            out += &format!("liste={s}\n");
        }
        if let Some(s) = &self.below {
            out += &format!("dessous={s}\n");
        }
        for (name, scores) in &self.objectives {
            out += &format!("objectif={name}\n");
            if let Some(c) = self.criteria.get(name) {
                out += &format!("critere={name}|{c}\n");
            }
            if let Some(n) = self.names.get(name) {
                out += &format!("nom={name}|{n}\n");
            }
            for (who, n) in scores {
                out += &format!("score={name}|{who}|{n}\n");
            }
        }
        for (who, obj) in &self.enabled {
            out += &format!("permis={obj}|{who}\n");
        }
        out
    }

    pub fn from_text(text: &str) -> Scoreboard {
        let mut sb = Scoreboard::default();
        for line in text.lines() {
            let pair = |v: &str| v.split_once('|').map(|(a, b)| (a.to_string(), b.to_string()));
            match line.split_once('=') {
                Some(("affiche", v)) => sb.shown = Some(v.to_string()),
                Some(("liste", v)) => sb.list = Some(v.to_string()),
                Some(("dessous", v)) => sb.below = Some(v.to_string()),
                Some(("objectif", v)) => {
                    sb.objectives.entry(v.to_string()).or_default();
                }
                Some(("critere", v)) => {
                    if let Some((o, c)) = pair(v) {
                        sb.criteria.insert(o, c);
                    }
                }
                Some(("nom", v)) => {
                    if let Some((o, n)) = pair(v) {
                        sb.names.insert(o, n);
                    }
                }
                Some(("permis", v)) => {
                    if let Some((o, w)) = pair(v) {
                        sb.enabled.insert((w, o));
                    }
                }
                Some(("score", v)) => {
                    let parts: Vec<&str> = v.split('|').collect();
                    if let [name, who, n] = parts[..] {
                        if let Ok(n) = n.parse() {
                            sb.objectives.entry(name.to_string()).or_default().insert(who.to_string(), n);
                        }
                    }
                }
                _ => {}
            }
        }
        sb
    }

    pub fn criterion(&self, obj: &str) -> &str {
        self.criteria.get(obj).map_or("dummy", String::as_str)
    }

    pub fn display(&self, obj: &str) -> String {
        self.names.get(obj).cloned().unwrap_or_else(|| obj.to_string())
    }

    fn remove(&mut self, obj: &str) {
        self.objectives.remove(obj);
        self.criteria.remove(obj);
        self.names.remove(obj);
        for slot in [&mut self.shown, &mut self.list, &mut self.below] {
            if slot.as_deref() == Some(obj) {
                *slot = None;
            }
        }
        self.enabled.retain(|e| e.1 != obj);
    }
}

/// Une operation entre deux scores (ScoreboardCommand.performOperation) ; Err pour une division par zero.
pub fn operate(op: &str, a: i32, b: i32) -> Result<(i32, i32), String> {
    Ok(match op {
        "+=" => (a.wrapping_add(b), b),
        "-=" => (a.wrapping_sub(b), b),
        "*=" => (a.wrapping_mul(b), b),
        "/=" if b == 0 => return Err("Division par zéro".into()),
        "/=" => (a.div_euclid(b), b),
        "%=" if b == 0 => return Err("Division par zéro".into()),
        "%=" => (a.rem_euclid(b), b),
        "=" => (b, b),
        "<" => (a.min(b), b),
        ">" => (a.max(b), b),
        "><" => (b, a),
        _ => return Err(format!("Opération inconnue : {op} (+= -= *= /= %= = < > ><)")),
    })
}

impl Server {
    /// /tableau ... (voir le haut du fichier ; les mots anglais de Minecraft valent aussi).
    pub(crate) fn cmd_scoreboard(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let words: Vec<String> = args.iter().map(|w| cmd::plain(w)).collect();
        let w = |k: usize| words.get(k).map(String::as_str).unwrap_or("");
        let src = self.source(id);
        let out = match (w(0), w(1)) {
            ("liste", _) | ("list", _) | ("objectif", "liste") | ("objectives", "list") => {
                let list: Vec<String> = self.scores.objectives.iter().map(|(n, s)| format!("{n} [{}] ({} scores)", self.scores.criterion(n), s.len())).collect();
                self.ordres.value = Some(list.len() as i32);
                return Ok(if list.is_empty() { "Aucun objectif".into() } else { format!("Objectifs : {}", list.join(", ")) });
            }
            ("objectif", "ajouter") | ("objectives", "add") => {
                let name = args.get(2).ok_or("Il manque le nom de l'objectif")?.to_string();
                if self.scores.objectives.contains_key(&name) {
                    return Err(format!("L'objectif {name} existe déjà"));
                }
                let crit = args.get(3).map(|c| c.to_string()).unwrap_or_else(|| "dummy".into());
                if !valid_criterion(&crit) {
                    return Err(format!("Critère inconnu : {crit} (dummy, trigger, deathCount, playerKillCount, totalKillCount, health, food, level, xp, air, armor, minecraft.custom:minecraft.<statistique>)"));
                }
                self.scores.objectives.entry(name.clone()).or_default();
                if crit != "dummy" {
                    self.scores.criteria.insert(name.clone(), crit);
                }
                if args.len() > 4 {
                    let shown = self.rich(id, &args[4..].join(" "));
                    self.scores.names.insert(name.clone(), shown);
                }
                format!("Objectif {name} créé")
            }
            ("objectif", "retirer") | ("objectives", "remove") => {
                let name = args.get(2).ok_or("Il manque le nom de l'objectif")?.to_string();
                if !self.scores.objectives.contains_key(&name) {
                    return Err(format!("Pas d'objectif {name}"));
                }
                self.scores.remove(&name);
                format!("Objectif {name} retiré")
            }
            ("objectif", "modifier") | ("objectives", "modify") => {
                let name = args.get(2).ok_or("Il manque le nom de l'objectif")?.to_string();
                if !self.scores.objectives.contains_key(&name) {
                    return Err(format!("Pas d'objectif {name}"));
                }
                match w(3) {
                    "nom" | "displayname" => {
                        let shown = self.rich(id, &args.get(4..).ok_or("Il manque le nom")?.join(" "));
                        self.scores.names.insert(name.clone(), shown);
                    }
                    _ => return Err("/tableau objectif modifier <objectif> nom <texte>".into()),
                }
                format!("Objectif {name} modifié")
            }
            ("objectif", "afficher") | ("objectives", "setdisplay") => {
                // /tableau objectif afficher [cote|liste|dessous] [objectif] ; sans emplacement : sur le cote.
                let (slot, name) = match w(2) {
                    "cote" | "sidebar" => (0, args.get(3)),
                    "liste" | "list" => (1, args.get(3)),
                    "dessous" | "below_name" | "belowname" => (2, args.get(3)),
                    _ => (0, args.get(2)),
                };
                let name = name.map(|s| s.to_string());
                if let Some(n) = &name {
                    if !self.scores.objectives.contains_key(n) {
                        return Err(format!("Pas d'objectif {n}"));
                    }
                }
                match slot {
                    0 => self.scores.shown = name,
                    1 => self.scores.list = name,
                    _ => self.scores.below = name,
                }
                "Affichage du tableau changé".into()
            }
            ("score", op) | ("players", op) => return self.cmd_scores(id, &src, op, args),
            _ => return Err("/tableau objectif ajouter|retirer|modifier|afficher|liste ... ; /tableau score fixer|ajouter|retirer|lire|effacer|permettre|operation|liste ...".into()),
        };
        self.scores_changed();
        Ok(out)
    }

    fn cmd_scores(&mut self, id: u32, src: &crate::ordres::Source, op: &str, args: &[&str]) -> Result<String, String> {
        let obj_of = |srv: &Server, k: usize| -> Result<String, String> {
            let name = args.get(k).ok_or("Il manque le nom de l'objectif")?.to_string();
            if !srv.scores.objectives.contains_key(&name) {
                return Err(format!("Pas d'objectif {name}"));
            }
            Ok(name)
        };
        let out = match op {
            "liste" | "list" => {
                match args.get(2) {
                    Some(w) => {
                        let who = self.holders(id, src, w)?;
                        let h = who.first().ok_or("Personne")?;
                        let list: Vec<String> = self.scores.objectives.iter().filter_map(|(o, s)| s.get(h).map(|v| format!("{o} : {v}"))).collect();
                        self.ordres.value = Some(list.len() as i32);
                        return Ok(format!("{h} : {}", if list.is_empty() { "aucun score".into() } else { list.join(", ") }));
                    }
                    None => {
                        let mut all: Vec<String> = self.scores.objectives.values().flat_map(|m| m.keys().cloned()).collect();
                        all.sort();
                        all.dedup();
                        self.ordres.value = Some(all.len() as i32);
                        return Ok(if all.is_empty() { "Personne n'a de score".into() } else { format!("Scores de : {}", all.join(", ")) });
                    }
                }
            }
            "lire" | "get" => {
                let who = self.holders(id, src, args.get(2).copied().ok_or("Il manque à qui")?)?;
                let obj = obj_of(self, 3)?;
                let h = who.first().ok_or("Personne")?;
                let v = *self.scores.objectives[&obj].get(h).ok_or_else(|| format!("{h} n'a pas de score {obj}"))?;
                self.ordres.value = Some(v);
                return Ok(format!("{h} a {v} [{}]", self.scores.display(&obj)));
            }
            "effacer" | "reset" => {
                let who = self.holders(id, src, args.get(2).copied().ok_or("Il manque à qui")?)?;
                let only = args.get(3).map(|s| s.to_string());
                for table in self.scores.objectives.iter_mut().filter(|(o, _)| only.as_ref().is_none_or(|x| x == *o)).map(|(_, t)| t) {
                    for h in &who {
                        table.remove(h);
                    }
                }
                self.scores.enabled.retain(|e| !who.contains(&e.0) || only.as_ref().is_some_and(|x| *x != e.1));
                format!("Scores effacés pour {}", who.join(", "))
            }
            "permettre" | "enable" => {
                let who = self.holders(id, src, args.get(2).copied().ok_or("Il manque à qui")?)?;
                let obj = obj_of(self, 3)?;
                if self.scores.criterion(&obj) != "trigger" {
                    return Err(format!("{obj} n'est pas un objectif à déclencher"));
                }
                for h in &who {
                    self.scores.enabled.insert((h.clone(), obj.clone()));
                }
                format!("{} peut déclencher {obj}", who.join(", "))
            }
            "operation" => {
                let who = self.holders(id, src, args.get(2).copied().ok_or("Il manque à qui")?)?;
                let obj = obj_of(self, 3)?;
                let opw = *args.get(4).ok_or("Il manque l'opération")?;
                let from = self.holders(id, src, args.get(5).copied().ok_or("Il manque la source")?)?;
                let sobj = obj_of(self, 6)?;
                if READ_ONLY.contains(&self.scores.criterion(&obj)) {
                    return Err(format!("{obj} se lit seulement"));
                }
                let mut last = 0;
                for h in &who {
                    for f in &from {
                        let a = self.scores.objectives[&obj].get(h).copied().unwrap_or(0);
                        let Some(b) = self.scores.objectives[&sobj].get(f).copied() else { continue };
                        let (na, nb) = operate(opw, a, b)?;
                        self.scores.objectives.get_mut(&obj).unwrap().insert(h.clone(), na);
                        if opw == "><" {
                            self.scores.objectives.get_mut(&sobj).unwrap().insert(f.clone(), nb);
                        }
                        last = na;
                    }
                }
                self.ordres.value = Some(last);
                format!("Opération {opw} faite sur {obj}")
            }
            "fixer" | "set" | "ajouter" | "add" | "retirer" | "remove" => {
                // Un selecteur (joueurs ou creatures), un nom, ou un faux joueur (« #total »).
                let names = self.holders(id, src, args.get(2).copied().ok_or("Il manque à qui")?)?;
                let name = obj_of(self, 3)?;
                let n: i32 = args.get(4).ok_or("Il manque le nombre")?.parse().map_err(|_| "Nombre invalide".to_string())?;
                if READ_ONLY.contains(&self.scores.criterion(&name)) {
                    return Err(format!("{name} se lit seulement"));
                }
                let obj = self.scores.objectives.get_mut(&name).unwrap();
                let mut last = 0;
                for p in &names {
                    let s = obj.entry(p.clone()).or_insert(0);
                    match op {
                        "fixer" | "set" => *s = n,
                        "ajouter" | "add" => *s = s.wrapping_add(n),
                        _ => *s = s.wrapping_sub(n),
                    }
                    last = *s;
                }
                self.ordres.value = Some(last);
                format!("Score {name} de {} : {op} {n}", names.join(", "))
            }
            _ => return Err("fixer, ajouter, retirer, lire, effacer, permettre, operation ou liste".into()),
        };
        self.scores_changed();
        Ok(out)
    }

    /// /declencher <objectif> [ajouter|fixer <n>] (TriggerCommand) : seulement si le tableau l'a permis, une fois.
    pub(crate) fn cmd_trigger(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let name = self.clients.get(&id).map(|c| c.name.clone()).ok_or("Seul un joueur déclenche")?;
        let obj = args[0].to_string();
        if self.scores.criterion(&obj) != "trigger" {
            return Err(format!("{obj} n'est pas un objectif à déclencher"));
        }
        if !self.scores.enabled.remove(&(name.clone(), obj.clone())) {
            return Err(format!("Vous ne pouvez pas déclencher {obj} pour l'instant"));
        }
        let (set, n) = match args.get(1).map(|w| cmd::plain(w)).as_deref() {
            Some("fixer" | "set") => (true, args.get(2).and_then(|w| w.parse::<i32>().ok()).ok_or("Il manque le nombre")?),
            Some("ajouter" | "add") => (false, args.get(2).and_then(|w| w.parse::<i32>().ok()).ok_or("Il manque le nombre")?),
            _ => (false, 1),
        };
        let s = self.scores.objectives.get_mut(&obj).unwrap().entry(name).or_insert(0);
        *s = if set { n } else { s.wrapping_add(n) };
        self.scores_changed();
        Ok(format!("{obj} déclenché"))
    }

    pub(crate) fn scores_changed(&mut self) {
        if let Some(dir) = &self.save_dir {
            let _ = disque::ecrire(&dir.join("tableau.txt"), self.scores.to_text().as_bytes());
        }
        let msg = self.sidebar_msg();
        self.broadcast_all(msg, None);
        self.ordres.decor_dirty = true;
    }

    pub(crate) fn sidebar_msg(&self) -> ServerMsg {
        match self.scores.shown.as_ref().and_then(|n| self.scores.objectives.get(n).map(|s| (n, s))) {
            Some((name, scores)) => {
                let mut lines: Vec<(String, i32)> = scores.iter().map(|(k, v)| (k.clone(), *v)).collect();
                lines.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                lines.truncate(15);
                ServerMsg::Sidebar { title: self.scores.display(name), lines }
            }
            None => ServerMsg::Sidebar { title: String::new(), lines: Vec::new() },
        }
    }

    /// Une fois par seconde : les criteres qui comptent (morts, victimes, statistiques) et ceux qui suivent un etat
    /// (vie, faim, niveau, experience, souffle, armure).
    pub(crate) fn scores_tick(&mut self) {
        if self.scores.criteria.is_empty() {
            return;
        }
        let crits: Vec<(String, String)> = self.scores.criteria.iter().map(|(o, c)| (o.clone(), c.clone())).collect();
        let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.name.is_empty()).map(|(i, _)| *i).collect();
        let mut changed = false;
        for pid in players {
            let c = &self.clients[&pid];
            let name = c.name.clone();
            for (obj, crit) in &crits {
                if let Some(stats) = stat_of(crit) {
                    let now: u64 = stats.iter().map(|k| c.kiroku.get(*k)).sum();
                    let key = (name.clone(), obj.clone());
                    let before = *self.ordres.seen.entry(key.clone()).or_insert(now);
                    if now > before {
                        let s = self.scores.objectives.entry(obj.clone()).or_default().entry(name.clone()).or_insert(0);
                        *s = s.wrapping_add((now - before).min(i32::MAX as u64) as i32);
                        changed = true;
                    }
                    self.ordres.seen.insert(key, now);
                    continue;
                }
                let v = match crit.as_str() {
                    "health" => c.hp.ceil() as i32,
                    "food" => c.hunger.round() as i32,
                    "level" => shared::ench::level_of(c.xp).0 as i32,
                    "xp" => c.xp as i32,
                    "air" => (c.air * 30.0).round() as i32,
                    "armor" => c.armor.iter().flatten().map(|s| items::armor_points(s.id)).sum::<f64>() as i32,
                    _ => continue,
                };
                let table = self.scores.objectives.entry(obj.clone()).or_default();
                if table.get(&name) != Some(&v) {
                    table.insert(name.clone(), v);
                    changed = true;
                }
            }
        }
        if changed {
            self.scores_changed();
        }
    }
}
