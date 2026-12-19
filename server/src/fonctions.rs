//! G26 : les fonctions de commandes (/fonction, /planifier, /retour), comme les fonctions des packs de donnees de
//! Minecraft. Une fonction est un fichier de commandes, `fonctions/<espace>/<chemin>.mcfunction` dans le dossier du
//! monde (une commande par ligne, `#` pour une note, `\` en fin de ligne pour continuer, `$` pour une ligne a
//! arguments `$(cle)`) ; une etiquette, `fonctions/<espace>/tags/<chemin>.json` ({"values": [...]}) en reunit
//! plusieurs. `#minecraft:load` part au chargement du monde, `#minecraft:tick` a chaque tick.
use super::*;
use crate::ordres::Source;
use serde_json::Value;
use shared::commands as cmd;
use shared::gamerules as gr;
use shared::snbt;

/// Le nom complet d'une fonction ou d'une etiquette : « minecraft: » si l'espace manque, comme Minecraft.
pub fn full(name: &str) -> String {
    let n = name.trim().trim_start_matches('#');
    if n.contains(':') {
        n.to_string()
    } else {
        format!("minecraft:{n}")
    }
}

/// Les lignes d'un fichier de fonction : sans les notes ni les lignes vides, les lignes continuees (`\`) reunies.
pub fn parse(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for raw in text.lines() {
        let l = raw.trim();
        if cur.is_empty() && (l.is_empty() || l.starts_with('#')) {
            continue;
        }
        match l.strip_suffix('\\') {
            Some(head) => {
                cur.push_str(head.trim_end());
                cur.push(' ');
            }
            None => {
                cur.push_str(l);
                out.push(std::mem::take(&mut cur).trim_start_matches('/').to_string());
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().trim_start_matches('/').to_string());
    }
    out
}

/// Une ligne a arguments (`$`) : chaque `$(cle)` prend la valeur donnee, comme MacroFunction ; une cle qui manque, et
/// la ligne ne part pas.
pub fn substitute(line: &str, args: Option<&Value>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = line;
    while let Some(i) = rest.find("$(") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let j = after.find(')').ok_or_else(|| format!("Argument mal fermé : {line}"))?;
        let key = &after[..j];
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("Nom d'argument invalide : {key}"));
        }
        let v = args.and_then(|a| a.get(key)).ok_or_else(|| format!("Il manque l'argument « {key} »"))?;
        match v {
            Value::String(s) => out.push_str(s),
            other => out.push_str(&other.to_string()),
        }
        rest = &after[j + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

impl Server {
    /// Les lignes d'une fonction : en memoire, sinon lues sur le disque.
    pub(crate) fn fonction_lines(&mut self, name: &str) -> Option<Vec<String>> {
        let full = full(name);
        if let Some(l) = self.fonctions.get(&full) {
            return Some(l.clone());
        }
        let (ns, path) = full.split_once(':')?;
        if !shared::hinagata::valid_name(&full) {
            return None;
        }
        // G101 : du paquet actif le plus prioritaire qui l'a.
        let text = self.function_dirs().iter().rev().find_map(|d| std::fs::read_to_string(d.join(ns).join(format!("{path}.mcfunction"))).ok())?;
        let lines = parse(&text);
        self.fonctions.insert(full, lines.clone());
        Some(lines)
    }

    /// Les fonctions d'une etiquette, etiquettes incluses comprises (`#...` dans « values »), chacune une fois ; None
    /// si l'etiquette n'existe pas.
    pub(crate) fn fonction_tag(&mut self, name: &str) -> Option<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        // Une pile de (nom, profondeur, etiquette ?) : les valeurs sortent dans leur ordre, celles d'une etiquette
        // incluse a sa place.
        let mut todo = vec![(full(name), 0, true)];
        let mut found = false;
        while let Some((tag, depth, is_tag)) = todo.pop() {
            if !is_tag {
                if !out.contains(&tag) {
                    out.push(tag);
                }
                continue;
            }
            if depth > 16 {
                continue;
            }
            let values = match self.fonction_tags.get(&tag) {
                Some(v) => v.clone(),
                None if self.fonction_tags_absentes.contains(&tag) => continue,
                None => {
                    let Some((ns, path)) = tag.split_once(':') else { continue };
                    // G101 : les valeurs de tous les paquets actifs, du moins prioritaire au plus prioritaire ;
                    // « replace » efface celles d'avant (TagLoader).
                    let mut list: Vec<String> = Vec::new();
                    let mut any = false;
                    for d in self.function_dirs() {
                        let Ok(text) = std::fs::read_to_string(d.join(ns).join("tags").join(format!("{path}.json"))) else { continue };
                        any = true;
                        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                        if v.get("replace").and_then(|x| x.as_bool()) == Some(true) {
                            list.clear();
                        }
                        list.extend(v.get("values").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|e| e.as_str().or_else(|| e.get("id").and_then(|i| i.as_str())).map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default());
                    }
                    if !any {
                        self.fonction_tags_absentes.insert(tag);
                        continue;
                    }
                    self.fonction_tags.insert(tag.clone(), list.clone());
                    list
                }
            };
            found = true;
            for v in values.iter().rev() {
                match v.strip_prefix('#') {
                    Some(inner) => todo.push((full(inner), depth + 1, true)),
                    None => todo.push((full(v), depth, false)),
                }
            }
        }
        found.then_some(out)
    }

    /// Lance une fonction depuis `src` (ServerFunctionManager.execute) : ses lignes l'une apres l'autre, jusqu'a la
    /// regle longueur_max_commandes pour tout l'appel ; `/retour` l'arrete. Rend le nombre de commandes lancees et
    /// la valeur rendue, s'il y en a une (Err si `/retour echec`).
    pub(crate) fn run_function(&mut self, src: &Source, lines: &[String], args: Option<&Value>) -> (u32, Option<Result<i32, ()>>) {
        let top = self.fn_depth == 0;
        if top {
            self.fn_budget = self.game.get(gr::MAX_COMMAND_SEQUENCE).max(0) as u32;
        }
        self.fn_depth += 1;
        let saved = self.fn_ret.take();
        let mut n = 0;
        let mut ret = None;
        for line in lines {
            if self.fn_budget == 0 {
                break;
            }
            let line = match line.strip_prefix('$') {
                Some(m) => match substitute(m, args) {
                    Ok(l) => l,
                    Err(e) => {
                        self.meirei_feedback(&e);
                        break;
                    }
                },
                None => line.clone(),
            };
            self.fn_budget -= 1;
            n += 1;
            let _ = self.run_trusted(src, &line);
            if let Some(r) = self.fn_ret.take() {
                ret = Some(r);
                break;
            }
        }
        self.fn_ret = saved;
        self.fn_depth -= 1;
        (n, ret)
    }

    /// /fonction <nom|#etiquette> [{arguments} | avec bloc <x y z> | avec entite <cible> | avec stockage <nom>
    /// [chemin]] (FunctionCommand).
    pub(crate) fn cmd_function(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/fonction <nom|#étiquette> [{arguments} | avec bloc <x y z>|entite <cible>|stockage <nom> [chemin]]";
        let name = *args.first().ok_or(usage)?;
        let rest = &args[1..];
        let macro_args: Option<Value> = match rest.first().map(|w| cmd::plain(w)).as_deref() {
            None => None,
            Some(w) if w.starts_with('{') => Some(snbt::parse(&rest.join(" "))?),
            Some("avec" | "with") => {
                let (t, used) = self.data_target(id, &rest[1..])?;
                let v = self.data_read(&t)?;
                let v = match rest.get(1 + used) {
                    Some(p) => snbt::get(&v, &snbt::path(p)?).cloned().ok_or_else(|| format!("Rien en {p}"))?,
                    None => v,
                };
                if !v.is_object() {
                    return Err("Les arguments d'une fonction sont un composé".into());
                }
                Some(v)
            }
            Some(w) => return Err(format!("Je ne comprends pas « {w} ». {usage}")),
        };
        let list = match name.strip_prefix('#') {
            Some(tag) => self.fonction_tag(tag).ok_or_else(|| format!("Étiquette de fonctions inconnue : #{}", full(tag)))?,
            None => vec![full(name)],
        };
        let src = self.source(id);
        let (mut total, mut value, mut returned) = (0u32, 0i64, false);
        for f in &list {
            let lines = self.fonction_lines(f).ok_or_else(|| format!("Fonction inconnue : {f}"))?;
            let (n, ret) = self.run_function(&src, &lines, macro_args.as_ref());
            total += n;
            match ret {
                Some(Ok(v)) => {
                    returned = true;
                    value += v as i64;
                }
                Some(Err(())) if list.len() == 1 => return Err(format!("La fonction {f} a échoué")),
                _ => {}
            }
        }
        // Ce que rend la commande : la valeur de /retour, sinon le nombre de commandes lancees.
        self.ordres.value = Some(if returned { value.clamp(i32::MIN as i64, i32::MAX as i64) as i32 } else { total as i32 });
        Ok(match (list.len(), returned) {
            (1, true) => format!("La fonction {} a rendu {value}", list[0]),
            (1, false) => format!("{total} commande(s) lancée(s) depuis la fonction {}", list[0]),
            (k, true) => format!("{k} fonctions lancées"),
            (k, false) => format!("{total} commande(s) lancée(s) depuis {k} fonctions"),
        })
    }

    /// /retour <valeur> | echec | run <commande> (ReturnCommand) : la fonction en cours s'arrete et rend cette valeur.
    pub(crate) fn cmd_return(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/retour <valeur> | echec | run <commande>";
        let w = cmd::plain(args.first().ok_or(usage)?);
        let r = match w.as_str() {
            "echec" | "fail" => Err(()),
            "run" | "lancer" => {
                let line = args[1..].join(" ");
                if line.is_empty() {
                    return Err(usage.into());
                }
                let src = self.source(id);
                let saved = self.fn_ret.take();
                let out = self.run_trusted(&src, &line);
                // Une fonction lancee par la commande a pu rendre sa valeur ; sinon, celle de la commande.
                let v = self.ordres.value.unwrap_or(out.is_ok() as i32);
                self.fn_ret = saved;
                if out.is_err() {
                    Err(())
                } else {
                    Ok(v)
                }
            }
            _ => Ok(w.parse::<i32>().map_err(|_| format!("Nombre invalide : {w}. {usage}"))?),
        };
        if self.fn_depth > 0 {
            self.fn_ret = Some(r);
        }
        match r {
            Ok(v) => {
                self.ordres.value = Some(v);
                Ok(String::new())
            }
            Err(()) => Err("Échec rendu".into()),
        }
    }

    /// /planifier fonction <nom|#etiquette> <temps>[t|s|d] [ajouter|remplacer] | effacer <nom> (ScheduleCommand) :
    /// garde avec le monde, part au tick dit (la source : le monde, au point d'apparition).
    pub(crate) fn cmd_schedule(&mut self, args: &[&str]) -> Result<String, String> {
        let usage = "/planifier fonction <nom|#étiquette> <temps>[t|s|d] [ajouter|remplacer] | effacer <nom>";
        match cmd::plain(args.first().ok_or(usage)?).as_str() {
            "fonction" | "function" => {
                let name = *args.get(1).ok_or(usage)?;
                let w = args.get(2).ok_or(usage)?;
                let ticks = parse_ticks(w).ok_or_else(|| format!("Durée invalide : {w} (20, 20t, 1s, 1d)"))?;
                if ticks == 0 {
                    return Err("On ne planifie pas pour ce tick-ci".into());
                }
                let key = if let Some(t) = name.strip_prefix('#') {
                    self.fonction_tag(t).ok_or_else(|| format!("Étiquette de fonctions inconnue : #{}", full(t)))?;
                    format!("#{}", full(t))
                } else {
                    self.fonction_lines(name).ok_or_else(|| format!("Fonction inconnue : {}", full(name)))?;
                    full(name)
                };
                let at = self.tick + ticks;
                let append = matches!(args.get(3).map(|w| cmd::plain(w)).as_deref(), Some("ajouter" | "append"));
                if !append {
                    self.ordres.planned.retain(|p| p.0 != key);
                }
                self.ordres.planned.push((key.clone(), at));
                self.save_ordres();
                Ok(format!("{key} planifiée au tick {at} (dans {ticks})"))
            }
            "effacer" | "clear" => {
                let name = args.get(1).ok_or(usage)?;
                let key = if let Some(t) = name.strip_prefix('#') { format!("#{}", full(t)) } else { full(name) };
                let before = self.ordres.planned.len();
                self.ordres.planned.retain(|p| p.0 != key);
                let n = before - self.ordres.planned.len();
                if n == 0 {
                    return Err(format!("Rien de planifié sous le nom {key}"));
                }
                self.save_ordres();
                self.ordres.value = Some(n as i32);
                Ok(format!("{n} planification(s) de {key} effacée(s)"))
            }
            _ => Err(usage.into()),
        }
    }

    /// A chaque tick : ce qui est planifie pour maintenant, puis `#minecraft:tick` ; au premier tick,
    /// `#minecraft:load` (ServerFunctionManager.tick).
    pub(crate) fn functions_tick(&mut self) {
        if !self.fn_loaded {
            self.fn_loaded = true;
            self.run_tag_from_world("minecraft:load");
        }
        if self.ordres.planned.iter().any(|p| p.1 <= self.tick) {
            let now = self.tick;
            let due: Vec<String> = self.ordres.planned.iter().filter(|p| p.1 <= now).map(|p| p.0.clone()).collect();
            self.ordres.planned.retain(|p| p.1 > now);
            self.save_ordres();
            for key in due {
                match key.strip_prefix('#') {
                    Some(t) => self.run_tag_from_world(t),
                    None => {
                        if let Some(lines) = self.fonction_lines(&key) {
                            let src = self.world_source();
                            self.run_function(&src, &lines, None);
                        }
                    }
                }
            }
        }
        self.run_tag_from_world("minecraft:tick");
    }

    fn world_source(&self) -> Source {
        Source { who: None, pos: self.spawn, rot: [0.0; 2], dim: self.naissance, eyes: false }
    }

    fn run_tag_from_world(&mut self, tag: &str) {
        let Some(list) = self.fonction_tag(tag) else { return };
        let src = self.world_source();
        for f in list {
            if let Some(lines) = self.fonction_lines(&f) {
                self.run_function(&src, &lines, None);
            }
        }
    }
}

/// Une duree de /planifier : un nombre de ticks, ou suivi de t (ticks), s (secondes), d (jours de 24 000 ticks).
pub fn parse_ticks(w: &str) -> Option<u64> {
    let w = w.trim();
    let (num, k) = match w.chars().last()? {
        't' => (&w[..w.len() - 1], 1.0),
        's' => (&w[..w.len() - 1], 20.0),
        'd' => (&w[..w.len() - 1], 24_000.0),
        _ => (w, 1.0),
    };
    let v = num.parse::<f64>().ok().filter(|v| *v >= 0.0)?;
    Some((v * k).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> (Server, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.rules.cheats = true;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 300.0, 8.5]);
        c.ready = true;
        c.name = "Aiko".into();
        srv.clients.insert(1, c);
        (srv, rx)
    }

    /// G26 : /fonction, ses arguments, /retour, les etiquettes, /planifier, #minecraft:tick et load.
    #[test]
    fn functions_run_return_and_schedule() {
        assert_eq!(parse("# note\n\nsay a\n/say b \\\n  et c\n$say $(x)\n"), vec!["say a", "say b et c", "$say $(x)"]);
        assert_eq!(substitute("tp @s $(x) 300 $(z)", Some(&serde_json::json!({"x": 3, "z": "4"}))), Ok("tp @s 3 300 4".into()));
        assert!(substitute("say $(y)", Some(&serde_json::json!({}))).is_err());
        assert_eq!(parse_ticks("3s"), Some(60));
        assert_eq!(parse_ticks("1d"), Some(24_000));
        let (mut srv, _rx) = lab();
        srv.command(1, "Aiko", "tableau objectif ajouter n dummy").unwrap();
        srv.fonctions.insert("minecraft:compte".into(), parse("tableau score ajouter Aiko n 1\ntableau score ajouter Aiko n 1"));
        srv.fonctions.insert("epicube:arret".into(), parse("tableau score ajouter Aiko n 10\nretour 7\ntableau score ajouter Aiko n 100"));
        srv.fonctions.insert("epicube:args".into(), parse("$tableau score ajouter Aiko n $(k)"));
        let score = |srv: &mut Server| srv.command(1, "Aiko", "tableau score lire Aiko n").unwrap();
        assert_eq!(srv.command(1, "Aiko", "fonction compte").unwrap(), "2 commande(s) lancée(s) depuis la fonction minecraft:compte");
        assert!(score(&mut srv).contains('2'), "{}", score(&mut srv));
        // /retour arrete la fonction et rend sa valeur.
        assert_eq!(srv.command(1, "Aiko", "fonction epicube:arret").unwrap(), "La fonction epicube:arret a rendu 7");
        assert!(score(&mut srv).contains("12"), "{}", score(&mut srv));
        // Les arguments : en SNBT, ou tires d'un stockage.
        srv.command(1, "Aiko", "fonction epicube:args {k:5}").unwrap();
        assert!(score(&mut srv).contains("17"), "{}", score(&mut srv));
        assert!(srv.command(1, "Aiko", "fonction epicube:args").is_err() || score(&mut srv).contains("17"), "il manque k : rien ne part");
        srv.command(1, "Aiko", "donnees fusionner stockage epicube:x {k:3}").unwrap();
        srv.command(1, "Aiko", "fonction epicube:args avec stockage epicube:x").unwrap();
        assert!(score(&mut srv).contains("20"), "{}", score(&mut srv));
        assert!(srv.command(1, "Aiko", "fonction rien").is_err());
        // Une etiquette reunit des fonctions ; /planifier les lance plus tard, une fois.
        srv.fonction_tags.insert("epicube:tout".into(), vec!["compte".into(), "#epicube:vide".into()]);
        srv.fonction_tags.insert("epicube:vide".into(), vec![]);
        srv.command(1, "Aiko", "fonction #epicube:tout").unwrap();
        assert!(score(&mut srv).contains("22"), "{}", score(&mut srv));
        srv.command(1, "Aiko", "planifier fonction compte 2t").unwrap();
        srv.command(1, "Aiko", "planifier fonction compte 1t").unwrap();
        assert_eq!(srv.ordres.planned.len(), 1, "remplacer : une seule");
        for _ in 0..3 {
            srv.tick += 1;
            srv.functions_tick();
        }
        assert!(score(&mut srv).contains("24"), "{}", score(&mut srv));
        srv.command(1, "Aiko", "planifier fonction compte 5s").unwrap();
        assert!(srv.command(1, "Aiko", "planifier effacer compte").is_ok());
        assert!(srv.ordres.planned.is_empty());
        // #minecraft:tick a chaque tick, #minecraft:load une fois.
        srv.fonction_tags.insert("minecraft:tick".into(), vec!["compte".into()]);
        srv.fonction_tags.insert("minecraft:load".into(), vec!["epicube:args".into()]);
        srv.fn_loaded = false;
        srv.functions_tick();
        assert!(score(&mut srv).contains("26"), "{}", score(&mut srv));
        // La regle longueur_max_commandes borne tout l'appel.
        srv.fonction_tags.clear();
        srv.game.0[gr::MAX_COMMAND_SEQUENCE] = 1;
        srv.command(1, "Aiko", "fonction compte").unwrap();
        assert!(score(&mut srv).contains("27"), "{}", score(&mut srv));
        // /retour hors d'une fonction rend sa valeur ; echec echoue.
        assert!(srv.command(1, "Aiko", "retour 3").is_ok());
        assert!(srv.command(1, "Aiko", "retour echec").is_err());
    }
}
