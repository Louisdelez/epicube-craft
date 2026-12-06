//! Les commandes ajoutees pour la parite avec Minecraft 26.3 : les selecteurs (@p, @a, @r, @s, @e), les
//! regles de jeu (/regle), /titre, /poser, /remplir, /cloner, /pointmonde et le tableau des scores.
use super::*;
use shared::commands as cmd;
use shared::gamerules as gr;
use std::collections::BTreeMap;

/// Le tableau des scores : des objectifs, chacun avec le score de chaque joueur, et celui qu'on affiche.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Scoreboard {
    pub objectives: BTreeMap<String, BTreeMap<String, i32>>,
    pub shown: Option<String>,
}

impl Scoreboard {
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if let Some(s) = &self.shown {
            out += &format!("affiche={s}\n");
        }
        for (name, scores) in &self.objectives {
            out += &format!("objectif={name}\n");
            for (who, n) in scores {
                out += &format!("score={name}|{who}|{n}\n");
            }
        }
        out
    }

    pub fn from_text(text: &str) -> Scoreboard {
        let mut sb = Scoreboard::default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("affiche", v)) => sb.shown = Some(v.to_string()),
                Some(("objectif", v)) => {
                    sb.objectives.entry(v.to_string()).or_default();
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
}

impl Server {
    /// Les joueurs designes par un mot : un nom, ou un selecteur (@p le plus proche, @a tous, @r un au hasard,
    /// @s soi-meme, @e tous les joueurs aussi). Sans mot : soi-meme.
    pub(crate) fn targets(&mut self, id: u32, word: Option<&&str>) -> Result<Vec<u32>, String> {
        let Some(w) = word else { return Ok(vec![id]) };
        let all: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready).map(|(i, _)| *i).collect();
        match *w {
            "@s" => Ok(vec![id]),
            "@a" | "@e" => Ok(all),
            "@p" => {
                let me = self.clients.get(&id).map(|c| (Vec3::from(c.pos), c.dim));
                let best = me.and_then(|(p, d)| {
                    all.iter().filter(|o| self.clients[*o].dim == d).min_by(|a, b| Vec3::from(self.clients[*a].pos).distance(p).total_cmp(&Vec3::from(self.clients[*b].pos).distance(p))).copied()
                });
                best.map(|b| vec![b]).ok_or_else(|| "Aucun joueur".to_string())
            }
            "@r" => {
                if all.is_empty() {
                    return Err("Aucun joueur".into());
                }
                Ok(vec![all[self.rng.range(0, all.len() as i32) as usize]])
            }
            name => {
                let plain = cmd::plain(name);
                self.clients.iter().find(|(_, c)| c.ready && cmd::plain(&c.name) == plain).map(|(i, _)| vec![*i]).ok_or_else(|| format!("Aucun joueur ne s'appelle « {name} »"))
            }
        }
    }

    /// Des coordonnees de bloc : des nombres, ou « ~ » (« ~5 ») relatifs a la position du joueur.
    pub(crate) fn coords(&self, id: u32, words: &[&str]) -> Result<[i32; 3], String> {
        let here = self.clients.get(&id).map(|c| c.pos).unwrap_or_default();
        let mut p = [0i32; 3];
        for k in 0..3 {
            let w = words.get(k).ok_or("Il manque une coordonnée")?;
            let v = match w.strip_prefix('~') {
                Some("") => here[k],
                Some(d) => here[k] + d.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
                None => w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
            };
            p[k] = v.floor() as i32;
        }
        if !(0..H as i32).contains(&p[1]) {
            return Err("Hors de la hauteur du monde".into());
        }
        Ok(p)
    }

    fn block_from(word: &str) -> Result<blocks::B, String> {
        if cmd::plain(word) == "air" {
            return Ok(AIR);
        }
        // Un objet qui se pose, ou un bloc par son nom (l'eau et la lave, qui ne sont pas des objets, comme dans
        // Minecraft).
        cmd::item_from(word).and_then(items::place_block).or_else(|| shared::props::by_key(&cmd::plain(word))).ok_or_else(|| format!("Bloc inconnu : {word}"))
    }

    /// /regle [nom] [valeur]
    pub(crate) fn cmd_rule(&mut self, args: &[&str]) -> Result<String, String> {
        let Some(word) = args.first() else {
            let list: Vec<String> = (0..gr::COUNT).map(|i| format!("{}={}", gr::DEFS[i].key, self.game.show(i))).collect();
            return Ok(format!("Règles : {}", list.join(", ")));
        };
        let i = gr::find(word).ok_or_else(|| format!("Règle inconnue : {word}"))?;
        let d = &gr::DEFS[i];
        let Some(v) = args.get(1) else { return Ok(format!("{} = {} ({})", d.key, self.game.show(i), d.help)) };
        if !self.rules.cheats {
            return Err("Changer une règle est réservé aux mondes où la triche est autorisée".into());
        }
        self.game.set(i, v)?;
        self.game_rules_changed();
        Ok(format!("{} = {}", d.key, self.game.show(i)))
    }

    /// Les regles de jeu ont change : on les note dans la sauvegarde, et on applique celles qu'on garde ailleurs.
    pub(crate) fn game_rules_changed(&mut self) {
        if let Some(dir) = &self.save_dir {
            let _ = disque::ecrire(&dir.join("regles_du_jeu.txt"), self.game.to_text().as_bytes());
        }
        // L'ecran F3 de chacun suit la regle `informations_reduites`.
        self.broadcast_all(ServerMsg::DebugInfo { reduced: self.game.on(shared::gamerules::REDUCED_DEBUG_INFO) }, None);
    }

    /// /titre <joueurs> <texte>
    /// /titre <joueurs> titre|soustitre|barre <texte> ; effacer ; reinitialiser ; delais <apparition> <maintien>
    /// <depart> (en ticks) ; ou /titre <joueurs> <texte> : le titre seul.
    pub(crate) fn cmd_title(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        use shared::proto::titles as t;
        let who = self.targets(id, args.first())?;
        let rest = &args[1.min(args.len())..];
        let (kind, text, times) = match rest.first().map(|w| cmd::plain(w)).as_deref() {
            Some("titre" | "title") => (t::TITLE, rest[1..].join(" "), [0; 3]),
            Some("soustitre" | "subtitle") => (t::SUBTITLE, rest[1..].join(" "), [0; 3]),
            Some("barre" | "actionbar") => (t::ACTIONBAR, rest[1..].join(" "), [0; 3]),
            Some("effacer" | "clear") => (t::CLEAR, String::new(), [0; 3]),
            Some("reinitialiser" | "reset") => (t::RESET, String::new(), [0; 3]),
            Some("delais" | "times") => {
                let n = |k: usize| rest.get(k).and_then(|w| w.parse::<u16>().ok()).ok_or_else(|| "/titre <joueurs> delais <apparition> <maintien> <depart> (en ticks)".to_string());
                (t::TIMES, String::new(), [n(1)?, n(2)?, n(3)?])
            }
            _ => (t::TITLE, rest.join(" "), [0; 3]),
        };
        if matches!(kind, t::TITLE | t::SUBTITLE | t::ACTIONBAR) && text.is_empty() {
            return Err("Il manque le texte".into());
        }
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::Titles { kind, text: text.clone(), times });
            }
        }
        Ok(String::new())
    }

    /// /particule <nom> [x y z] [dx dy dz] [vitesse] [nombre] [force] : des tsubu, que voient les joueurs a 32 blocs
    /// (a 512 avec « force »), comme /particle.
    pub(crate) fn cmd_particle(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = || format!("/particule <nom> [x y z] [dx dy dz] [vitesse] [nombre] [force] ; noms : {}", shared::proto::particle::NAMES.join(", "));
        let name = args.first().ok_or_else(usage)?;
        let kind = shared::proto::particle::NAMES.iter().position(|n| *n == cmd::plain(name)).ok_or_else(|| format!("Particule inconnue : {name}. {}", usage()))? as u8;
        let (here, dim) = self.clients.get(&id).map_or(([0.0; 3], 0), |c| (c.pos, c.dim));
        let mut pos = [here[0], here[1] + 1.6, here[2]];
        if args.len() >= 4 {
            for k in 0..3 {
                let w = args[k + 1];
                pos[k] = match w.strip_prefix('~') {
                    Some("") => here[k],
                    Some(d) => here[k] + d.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
                    None => w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
                };
            }
        }
        let num = |k: usize, d: f64| -> Result<f64, String> { args.get(k).filter(|w| **w != "force").map_or(Ok(d), |w| w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))) };
        let delta = [num(4, 0.0)? as f32, num(5, 0.0)? as f32, num(6, 0.0)? as f32];
        let speed = num(7, 0.0)? as f32;
        let count = num(8, 1.0)?.clamp(0.0, 1000.0) as u16;
        let reach = if args.last() == Some(&"force") { 512.0 } else { 32.0 };
        let mut seen = 0;
        for c in self.clients.values().filter(|c| c.ready && c.dim == dim) {
            let d = ((c.pos[0] - pos[0]).powi(2) + (c.pos[1] - pos[1]).powi(2) + (c.pos[2] - pos[2]).powi(2)).sqrt();
            if d <= reach {
                c.send(ServerMsg::Particles { kind, pos, delta, speed, count });
                seen += 1;
            }
        }
        Ok(format!("Particule « {} » montrée à {seen} joueur(s)", shared::proto::particle::NAMES[kind as usize]))
    }

    /// Le pouls de chacun toutes les cinq secondes, et la liste des joueurs (`Tab`) toutes les deux.
    pub(crate) fn tab_tick(&mut self) {
        if self.tick % 100 == 0 {
            let n = (self.tick / 100) as u32;
            for c in self.clients.values_mut().filter(|c| c.ready) {
                // Un pouls reste sans reponse : on en relance un.
                c.ping_sent = Some((n, Instant::now()));
                c.send(ServerMsg::Ping { n });
            }
        }
        if self.tick % 40 == 0 {
            let mut players: Vec<(String, u8, i32, u8)> = self.clients.values().filter(|c| c.ready && !c.name.is_empty()).map(|c| (c.name.clone(), c.platform, c.ping_ms, c.mode)).collect();
            // Comme le tableau de Minecraft : les spectateurs a la fin, puis par nom.
            players.sort_by(|a, b| (a.3 == shared::rules::SPECTATOR).cmp(&(b.3 == shared::rules::SPECTATOR)).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
            for c in self.clients.values().filter(|c| c.ready) {
                c.send(ServerMsg::Tab { players: players.clone() });
            }
        }
    }

    /// /poser x y z bloc [remplacer|garder|detruire]
    pub(crate) fn cmd_setblock(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let p = self.coords(id, args)?;
        let b = Self::block_from(args[3])?;
        let mode = args.get(4).map(|w| cmd::plain(w)).unwrap_or_default();
        let dim = self.clients.get(&id).map_or(0, |c| c.dim);
        self.enter(dim);
        self.world.ensure((p[0] >> 4, p[2] >> 4));
        let here = self.world.get(p).map_or(AIR, |x| x.0);
        match mode.as_str() {
            "garder" | "keep" if here != AIR => return Err("Il y a déjà un bloc".into()),
            "detruire" | "destroy" if here != AIR => self.break_block(p, true),
            _ => {}
        }
        self.world.set(p, b, 0);
        Ok(format!("Bloc posé en {} {} {}", p[0], p[1], p[2]))
    }

    /// /remplir x1 y1 z1 x2 y2 z2 bloc [remplacer|creux|contour|garder|detruire]
    pub(crate) fn cmd_fill(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let a = self.coords(id, &args[0..3])?;
        let b = self.coords(id, &args[3..6])?;
        let block = Self::block_from(args[6])?;
        let mode = args.get(7).map(|w| cmd::plain(w)).unwrap_or_default();
        let (lo, hi) = ([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
        let volume = (hi[0] - lo[0] + 1) as i64 * (hi[1] - lo[1] + 1) as i64 * (hi[2] - lo[2] + 1) as i64;
        let limit = self.game.get(gr::MAX_BLOCK_MODIFICATIONS) as i64;
        if volume > limit {
            return Err(format!("Trop de blocs : {volume} (au plus {limit}, la règle blocs_par_commande)"));
        }
        let dim = self.clients.get(&id).map_or(0, |c| c.dim);
        self.enter(dim);
        let mut n = 0;
        for x in lo[0]..=hi[0] {
            for z in lo[2]..=hi[2] {
                self.world.ensure((x >> 4, z >> 4));
                for y in lo[1]..=hi[1] {
                    let edge = x == lo[0] || x == hi[0] || y == lo[1] || y == hi[1] || z == lo[2] || z == hi[2];
                    let p = [x, y, z];
                    let here = self.world.get(p).map_or(AIR, |c| c.0);
                    let put = match mode.as_str() {
                        // Creux : le bord, l'interieur vide ; contour : le bord seulement.
                        "creux" | "hollow" => Some(if edge { block } else { AIR }),
                        "contour" | "outline" => edge.then_some(block),
                        "garder" | "keep" => (here == AIR).then_some(block),
                        "detruire" | "destroy" => {
                            if here != AIR {
                                self.break_block(p, true);
                            }
                            Some(block)
                        }
                        _ => Some(block),
                    };
                    if let Some(nb) = put {
                        if here != nb || nb != AIR {
                            self.world.set(p, nb, 0);
                            n += 1;
                        }
                    }
                }
            }
        }
        Ok(format!("{n} blocs remplis"))
    }

    /// /cloner x1 y1 z1 x2 y2 z2 x y z [masque]
    pub(crate) fn cmd_clone(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let a = self.coords(id, &args[0..3])?;
        let b = self.coords(id, &args[3..6])?;
        let to = self.coords(id, &args[6..9])?;
        let masked = args.get(9).is_some_and(|w| matches!(cmd::plain(w).as_str(), "masque" | "masked"));
        let (lo, hi) = ([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
        let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1];
        let volume = size[0] as i64 * size[1] as i64 * size[2] as i64;
        let limit = self.game.get(gr::MAX_BLOCK_MODIFICATIONS) as i64;
        if volume > limit {
            return Err(format!("Trop de blocs : {volume} (au plus {limit})"));
        }
        let dim = self.clients.get(&id).map_or(0, |c| c.dim);
        self.enter(dim);
        // On copie d'abord, pour que la source et la destination puissent se chevaucher.
        let mut copy = Vec::with_capacity(volume as usize);
        for dx in 0..size[0] {
            for dz in 0..size[2] {
                self.world.ensure(((lo[0] + dx) >> 4, (lo[2] + dz) >> 4));
                for dy in 0..size[1] {
                    let c = self.world.get([lo[0] + dx, lo[1] + dy, lo[2] + dz]).unwrap_or((AIR, 0));
                    copy.push(([dx, dy, dz], c));
                }
            }
        }
        let mut n = 0;
        for (d, (b, m)) in copy {
            if masked && b == AIR {
                continue;
            }
            let p = [to[0] + d[0], to[1] + d[1], to[2] + d[2]];
            self.world.ensure((p[0] >> 4, p[2] >> 4));
            self.world.set(p, b, m);
            n += 1;
        }
        Ok(format!("{n} blocs copiés"))
    }

    /// /pointmonde [x y z]
    pub(crate) fn cmd_world_spawn(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let p = if args.len() >= 3 {
            let c = self.coords(id, args)?;
            [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]
        } else {
            self.clients.get(&id).map(|c| c.pos).ok_or("Joueur introuvable")?
        };
        self.spawn = p;
        Ok(format!("Point d'apparition du monde : {:.0} {:.0} {:.0}", p[0], p[1], p[2]))
    }

    /// /tableau objectif ajouter|retirer|afficher <nom> ; /tableau score fixer|ajouter|retirer <joueur> <nom> <n> ;
    /// /tableau liste
    pub(crate) fn cmd_scoreboard(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let words: Vec<String> = args.iter().map(|w| cmd::plain(w)).collect();
        let w = |k: usize| words.get(k).map(String::as_str).unwrap_or("");
        let out = match (w(0), w(1)) {
            ("liste", _) | ("list", _) => {
                let list: Vec<String> = self.scores.objectives.iter().map(|(n, s)| format!("{n} ({} scores)", s.len())).collect();
                return Ok(if list.is_empty() { "Aucun objectif".into() } else { format!("Objectifs : {}", list.join(", ")) });
            }
            ("objectif", "ajouter") | ("objectives", "add") => {
                let name = args.get(2).ok_or("Il manque le nom de l'objectif")?.to_string();
                self.scores.objectives.entry(name.clone()).or_default();
                format!("Objectif {name} créé")
            }
            ("objectif", "retirer") | ("objectives", "remove") => {
                let name = args.get(2).ok_or("Il manque le nom de l'objectif")?.to_string();
                self.scores.objectives.remove(&name).ok_or_else(|| format!("Pas d'objectif {name}"))?;
                if self.scores.shown.as_deref() == Some(name.as_str()) {
                    self.scores.shown = None;
                }
                format!("Objectif {name} retiré")
            }
            ("objectif", "afficher") | ("objectives", "setdisplay") => {
                let name = args.get(2).map(|s| s.to_string());
                if let Some(n) = &name {
                    if !self.scores.objectives.contains_key(n) {
                        return Err(format!("Pas d'objectif {n}"));
                    }
                }
                self.scores.shown = name;
                "Affichage du tableau changé".into()
            }
            ("score", op) | ("players", op) => {
                let who = self.targets(id, args.get(2))?;
                let name = args.get(3).ok_or("Il manque le nom de l'objectif")?.to_string();
                let n: i32 = args.get(4).ok_or("Il manque le nombre")?.parse().map_err(|_| "Nombre invalide".to_string())?;
                let names: Vec<String> = who.iter().filter_map(|i| self.clients.get(i).map(|c| c.name.clone())).collect();
                let obj = self.scores.objectives.get_mut(&name).ok_or_else(|| format!("Pas d'objectif {name}"))?;
                for p in &names {
                    let s = obj.entry(p.clone()).or_insert(0);
                    match op {
                        "fixer" | "set" => *s = n,
                        "ajouter" | "add" => *s += n,
                        "retirer" | "remove" => *s -= n,
                        _ => return Err("fixer, ajouter ou retirer".into()),
                    }
                }
                format!("Score {name} de {} : {op} {n}", names.join(", "))
            }
            _ => return Err("objectif, score ou liste".into()),
        };
        self.scores_changed();
        Ok(out)
    }

    /// Le tableau a change : on le note, et on montre l'objectif affiche a tout le monde.
    pub(crate) fn scores_changed(&mut self) {
        if let Some(dir) = &self.save_dir {
            let _ = disque::ecrire(&dir.join("tableau.txt"), self.scores.to_text().as_bytes());
        }
        let msg = self.sidebar_msg();
        self.broadcast_all(msg, None);
    }

    pub(crate) fn sidebar_msg(&self) -> ServerMsg {
        match self.scores.shown.as_ref().and_then(|n| self.scores.objectives.get(n).map(|s| (n, s))) {
            Some((name, scores)) => {
                let mut lines: Vec<(String, i32)> = scores.iter().map(|(k, v)| (k.clone(), *v)).collect();
                lines.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                lines.truncate(15);
                ServerMsg::Sidebar { title: name.clone(), lines }
            }
            None => ServerMsg::Sidebar { title: String::new(), lines: Vec::new() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> Server {
        let mut srv = Server::new(7, None);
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

    /// F1 : /titre et ses genres, la liste des joueurs et leur latence, la cause et le score a la mort.
    #[test]
    fn titles_tab_list_and_death_screen() {
        use shared::proto::titles as t;
        let mut srv = lab();
        let a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/titre @a soustitre Le pont".into());
        srv.chat(1, "/titre @s delais 5 40 5".into());
        srv.chat(1, "/titre @s Bonjour".into());
        srv.chat(1, "/titre @s barre Bon vent".into());
        let got: Vec<(u8, String, [u16; 3])> = a.try_iter().filter_map(|m| if let ServerMsg::Titles { kind, text, times } = m { Some((kind, text, times)) } else { None }).collect();
        assert_eq!(got, vec![(t::SUBTITLE, "Le pont".into(), [0; 3]), (t::TIMES, String::new(), [5, 40, 5]), (t::TITLE, "Bonjour".into(), [0; 3]), (t::ACTIONBAR, "Bon vent".into(), [0; 3])]);
        // Le pouls, sa reponse, la liste.
        srv.tick = 100;
        srv.tab_tick();
        let n = a.try_iter().find_map(|m| if let ServerMsg::Ping { n } = m { Some(n) } else { None }).expect("un pouls");
        srv.on_msg(1, ClientMsg::Pong { n });
        assert!(srv.clients[&1].ping_ms >= 0);
        srv.tick = 120;
        srv.tab_tick();
        let list = a.try_iter().find_map(|m| if let ServerMsg::Tab { players } = m { Some(players) } else { None }).expect("la liste");
        assert_eq!(list.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["Aiko", "Ren"]);
        assert!(list[0].2 >= 0 && list[1].2 == -1);
        // La mort : la cause et le score.
        srv.clients.get_mut(&1).unwrap().score = 37;
        srv.kill(1);
        let died = a.try_iter().find_map(|m| if let ServerMsg::Died { message, score } = m { Some((message, score)) } else { None }).expect("l'ecran de mort");
        assert_eq!(died.1, 37);
        assert!(died.0.contains("Aiko"));
        assert_eq!(srv.clients[&1].score, 0);
    }

    /// F4 : /particule montre des tsubu aux joueurs a 32 blocs (a 512 avec « force »).
    #[test]
    fn the_particle_command() {
        let mut srv = lab();
        let a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let b = player(&mut srv, 2, [102.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/particule flamme ~ ~1 ~ 0.2 0.2 0.2 0.01 20".into());
        let got = a.try_iter().find_map(|m| if let ServerMsg::Particles { kind, pos, delta, speed, count } = m { Some((kind, pos, delta, speed, count)) } else { None });
        assert_eq!(got, Some((2, [2.5, 302.0, 2.5], [0.2, 0.2, 0.2], 0.01, 20)));
        assert!(!b.try_iter().any(|m| matches!(m, ServerMsg::Particles { .. })), "trop loin");
        srv.chat(1, "/particule nuage 50 300 0 1 1 1 0 5 force".into());
        assert!(b.try_iter().any(|m| matches!(m, ServerMsg::Particles { kind: 14, count: 5, .. })));
        a.try_iter().for_each(drop);
        srv.chat(1, "/particule licorne".into());
        assert!(!a.try_iter().any(|m| matches!(m, ServerMsg::Particles { .. })));
    }

    #[test]
    fn selectors_reach_the_right_players() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        let _c = player(&mut srv, 3, [14.5, 301.0, 14.5], "Kai");
        assert_eq!(srv.targets(1, Some(&"@s")).unwrap(), vec![1]);
        assert_eq!(srv.targets(1, Some(&"@a")).unwrap().len(), 3);
        assert_eq!(srv.targets(3, Some(&"@p")).unwrap(), vec![3], "le plus proche de Kai, c'est Kai");
        assert_eq!(srv.targets(1, Some(&"ren")).unwrap(), vec![2]);
        assert!(srv.targets(1, Some(&"Personne")).is_err());
        srv.chat(1, "/donner diamant 2 @a".into());
        for id in [1, 2, 3] {
            assert_eq!(items::count(&srv.clients[&id].inv, items::DIAMOND), 2);
        }
        srv.chat(1, "/tp @a 8 305 8".into());
        assert!([1, 2, 3].iter().all(|id| srv.clients[id].pos == [8.0, 305.0, 8.0]));
    }

    #[test]
    fn fill_set_and_clone_blocks() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        srv.chat(1, "/poser 3 302 3 pierre".into());
        assert_eq!(srv.world.get([3, 302, 3]).map(|x| x.0), Some(STONE));
        srv.chat(1, "/poser 3 302 3 planches_de_hinoki garder".into());
        assert_eq!(srv.world.get([3, 302, 3]).map(|x| x.0), Some(STONE), "garder : rien ne change");
        // Un pave creux de 5 x 4 x 5 : les bords pleins, le dedans vide.
        srv.chat(1, "/remplir 5 301 5 9 304 9 pierre creux".into());
        assert_eq!(srv.world.get([5, 301, 5]).map(|x| x.0), Some(STONE));
        assert_eq!(srv.world.get([7, 302, 7]).map(|x| x.0), Some(AIR));
        // On le copie ailleurs, a l'identique.
        srv.chat(1, "/cloner 5 301 5 9 304 9 0 305 0".into());
        assert_eq!(srv.world.get([0, 305, 0]).map(|x| x.0), Some(STONE));
        assert_eq!(srv.world.get([2, 306, 2]).map(|x| x.0), Some(AIR));
        // Trop de blocs pour la regle blocs_par_commande.
        srv.game.0[gr::MAX_BLOCK_MODIFICATIONS] = 10;
        assert!(srv.cmd_fill(1, &["0", "301", "0", "15", "305", "15", "pierre"]).is_err());
    }

    #[test]
    fn game_rules_change_the_game() {
        let mut srv = lab();
        let rx = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        srv.chat(1, "/regle garder_inventaire vrai".into());
        assert!(srv.game.on(gr::KEEP_INVENTORY));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::DIAMOND, 3));
        srv.clients.get_mut(&1).unwrap().xp = 500;
        srv.kill(1);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(3), "on garde ses objets");
        assert_eq!(srv.clients[&1].xp, 500, "et son experience");
        assert!(srv.drops.is_empty());
        srv.respawn(1);
        // Plus de degats de chute, plus de soleil qui avance.
        srv.chat(1, "/regle degats_de_chute faux".into());
        assert_eq!(srv.hurt(1, 5.0, blessure::Dmg::Fall, Vec3::ZERO, false, 0), Struck::Missed);
        srv.chat(1, "/regle advance_time false".into());
        let t = srv.time;
        srv.tick();
        assert_eq!(srv.time, t);
        // Une regle se lit, et son nom anglais marche aussi ; une valeur hors bornes est refusee.
        srv.chat(1, "/regle keepInventory".into());
        srv.chat(1, "/regle pourcentage_dormeurs 150".into());
        let said: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect();
        assert!(said.iter().any(|t| t.starts_with("garder_inventaire = vrai")), "{said:?}");
        assert!(said.iter().any(|t| t.contains("de 0 a 100")), "{said:?}");
        // Sans triche, on ne change pas les regles (on les lit).
        srv.rules.cheats = false;
        srv.chat(1, "/regle garder_inventaire faux".into());
        assert!(srv.game.on(gr::KEEP_INVENTORY));
    }

    #[test]
    fn the_scoreboard_counts_and_shows() {
        let mut srv = lab();
        let rx = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/tableau objectif ajouter kills".into());
        srv.chat(1, "/tableau score ajouter @a kills 2".into());
        srv.chat(1, "/tableau score ajouter Ren kills 3".into());
        srv.chat(1, "/tableau objectif afficher kills".into());
        let side = rx.try_iter().filter_map(|m| if let ServerMsg::Sidebar { title, lines } = m { Some((title, lines)) } else { None }).last().unwrap();
        assert_eq!(side, ("kills".to_string(), vec![("Ren".to_string(), 5), ("Aiko".to_string(), 2)]));
        assert_eq!(Scoreboard::from_text(&srv.scores.to_text()), srv.scores);
    }
}
