//! Chat et commandes.
//!
//! Une ligne recue d'un joueur est soit un message, diffuse a tous, soit une commande (elle commence
//! par « / »), executee ici. La table des commandes et l'analyse des mots sont dans `shared::commands`,
//! pour que le client propose exactement ce que le serveur comprend.
use super::*;
use shared::commands::{self as cmd, Arg};
use shared::proto::chat;
use shared::rules;
use shared::usa::dits::dit;

/// La date et l'heure (UTC) d'un signalement : « 2026-12-08 12:34:56 ».
fn date_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, s) = ((secs / 86400) as i64, secs % 86400);
    // Le jour civil d'un nombre de jours depuis 1970 (l'algorithme de Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

impl Server {
    /// G107 : un joueur en signale un autre (AbuseReportScreen) : le signalement, avec ses derniers messages, va au
    /// journal du serveur et à `signalements.txt`, et les opérateurs présents en sont avertis ; un par minute.
    pub(crate) fn report(&mut self, id: u32, name: &str, reason: u8) {
        use shared::signalement as sg;
        let Some(c) = self.clients.get(&id) else { return };
        let who = c.name.clone();
        if c.reported.is_some_and(|t| t.elapsed().as_secs() < sg::COOLDOWN) {
            return self.tell(id, "Un signalement par minute, au plus.", chat::ERROR);
        }
        if name == who {
            return self.tell(id, "On ne se signale pas soi-même.", chat::ERROR);
        }
        let Some(said) = self.clients.values().find(|o| o.name == name).map(|o| o.said.clone()) else {
            return self.tell(id, &format!("{name} n'est plus là."), chat::ERROR);
        };
        if let Some(c) = self.clients.get_mut(&id) {
            c.reported = Some(Instant::now());
        }
        let proof = if said.is_empty() { "(aucun)".to_string() } else { said.iter().map(|m| format!("« {m} »")).collect::<Vec<_>>().join(" ; ") };
        let line = format!("{} : {who} signale {name} ({}) ; ses derniers messages : {proof}", date_now(), sg::reason(reason));
        println!("Signalement : {line}");
        if let Some(dir) = self.world.dir.clone() {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("signalements.txt")) {
                let _ = writeln!(f, "{line}");
            }
        }
        self.reports.push(line);
        let ops: Vec<u32> = self.clients.keys().copied().filter(|k| *k != id && self.is_op(*k)).collect();
        for k in ops {
            self.tell(k, &format!("[Signalement] {who} a signalé {name} : {}", sg::reason(reason)), chat::INFO);
        }
        self.tell(id, "Signalement envoyé aux gardiens du serveur. Merci.", chat::INFO);
    }

    /// Ecrit une ligne dans le chat d'un joueur.
    pub(crate) fn tell(&self, id: u32, text: &str, kind: u8) {
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Chat { text: text.to_string(), kind });
        }
    }

    /// Ecrit une ligne dans le chat de tout le monde, quelle que soit la dimension.
    pub(crate) fn announce(&self, text: &str, kind: u8) {
        self.broadcast_all(ServerMsg::Chat { text: text.to_string(), kind }, None);
    }

    fn player_named(&self, name: &str) -> Option<u32> {
        let name = cmd::plain(name);
        self.clients.iter().find(|(_, c)| c.ready && cmd::plain(&c.name) == name).map(|(id, _)| *id)
    }


    /// Voix d'un joueur : relayee a ceux qui sont assez pres pour l'entendre, dans le meme monde.
    /// Un spectateur ne se fait entendre que des autres spectateurs.
    pub(crate) fn voice(&mut self, id: u32, data: Vec<u8>) {
        use shared::voice;
        let Some(c) = self.clients.get_mut(&id) else { return };
        if data.is_empty() || data.len() > voice::MAX_PACKET || c.dead {
            return;
        }
        // Debit borne : un client ne peut pas noyer les autres sous les envois.
        let now = Instant::now();
        if now.duration_since(c.voice_t).as_secs_f64() >= 1.0 {
            (c.voice_t, c.voice_n) = (now, 0);
        }
        c.voice_n += 1;
        if c.voice_n > voice::MAX_RATE {
            return;
        }
        let (pos, dim, ghost) = (c.pos, c.dim, c.mode == rules::SPECTATOR);
        for (oid, o) in &self.clients {
            if *oid != id && o.ready && o.dim == dim && voice::hears(o.chez_lui(Vec3::from(pos)).to_array(), o.pos) && (!ghost || o.mode == rules::SPECTATOR) {
                o.send(ServerMsg::Voice { id, data: data.clone() });
            }
        }
        self.voix_relayee(id, &data);
    }

    /// G111 : une ligne du chat signee de la cle de session (ServerGamePacketListenerImpl.handleChat) : une signature
    /// qui ne tient pas renvoie le joueur (chat_validation_failed), un rang qui recule aussi (out_of_order_chat) ; un
    /// message de plus de cinq minutes est note au journal ; sinon le message part, signature comprise.
    pub(crate) fn signed_chat(&mut self, id: u32, text: String, time: u64, salt: u64, index: u32, sig: Vec<u8>) {
        let Some(c) = self.clients.get(&id) else { return };
        let Some((key, _)) = c.chat_session.clone() else { return self.chat(id, text) };
        if text.starts_with('/') {
            return self.chat(id, text);
        }
        let (account, name) = (c.account, c.name.clone());
        if !shared::shuin::check(&key, &shared::shuin::body(&account, &key, index, time, salt, &text), &sig) {
            return self.kick(id, "Échec de la validation du message de chat");
        }
        if c.chat_index.is_some_and(|last| index <= last) {
            return self.kick(id, "Message de chat hors d'ordre reçu");
        }
        if shared::shuin::now_ms() > time.saturating_add(shared::shuin::EXPIRES_SERVER) {
            eprintln!("{name} a envoyé un message de chat expiré");
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.chat_index = Some(index);
        }
        let clean = shared::shuin::clean(&text);
        if clean.is_empty() {
            return;
        }
        self.say(id, &name, &clean, Some((text, time, salt, index, sig)));
    }

    /// Ce qu'un joueur dit (pas une commande) : aux mods, au journal, a sa preuve, puis a tous ; signe ou non.
    fn say(&mut self, id: u32, name: &str, text: &str, signed: Option<(String, u64, u64, u32, Vec<u8>)>) {
        if !self.mod_event("chat", Some(id), &[crate::mods::Arg::S(text.to_string())]) {
            return;
        }
        println!("<{name}> {text}");
        // G107 : ses derniers messages, la preuve d'un signalement.
        if let Some(c) = self.clients.get_mut(&id) {
            c.said.push(text.to_string());
            if c.said.len() > shared::signalement::EVIDENCE {
                c.said.remove(0);
            }
        }
        // Le nom pare de son equipe (G12).
        let shown = self.team_name(name);
        let line = format!("<{shown}> {text}");
        match signed {
            Some((text, time, salt, index, sig)) => {
                self.broadcast_all(ServerMsg::PlayerChat { line, name: name.to_string(), text, time, salt, index, sig }, None);
            }
            None => self.announce(&line, chat::SAY),
        }
        if let Some(v) = self.clients.get(&id).and_then(|c| crate::pays::vivant(c.dim)) {
            (v.ecouter)(self, id, text);
        }
    }

    /// Une ligne tapee dans le chat.
    pub(crate) fn chat(&mut self, id: u32, text: String) {
        // Le signe des couleurs (`§`) n'est pas permis aux joueurs : seul le texte des commandes en porte.
        let text = shared::shuin::clean(&text);
        let text = text.as_str();
        let Some(name) = self.clients.get(&id).map(|c| c.name.clone()) else { return };
        if text.is_empty() {
            return;
        }
        let Some(line) = text.strip_prefix('/') else {
            return self.say(id, &name, text, None);
        };
        // Une commande que le jeu ne connait pas peut etre celle d'un mod.
        let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        if cmd::find(first).is_none() {
            if let Some(out) = self.mod_command(id, first, rest.trim()) {
                return match out {
                    Ok(reply) if reply.is_empty() => {}
                    Ok(reply) => self.tell(id, &reply, chat::INFO),
                    Err(why) => self.tell(id, &why, chat::ERROR),
                };
            }
            // `/plugins` et `/mods` : ce qui tourne sur ce serveur (comme les serveurs Minecraft).
            if let w @ ("plugins" | "mods") = cmd::plain(first).as_str() {
                let list = self.mod_list(w == "plugins");
                return self.tell(id, &list, chat::INFO);
            }
        }
        let result = self.command(id, &name, line);
        // Ce qu'une commande de triche a fait, les autres joueurs qui peuvent tricher le lisent entre crochets (si les
        // commandes font leur retour), et le journal du serveur le garde sous la regle `journal_des_commandes`
        // (CommandSourceStack.broadcastToAdmins).
        if let Some(reply) = result.as_ref().ok().filter(|r| !r.is_empty() && cmd::find(first).is_some_and(|s| s.cheat)) {
            let note = format!("[{name} : {reply}]");
            if self.game.on(shared::gamerules::SEND_COMMAND_FEEDBACK) {
                for (oid, o) in &self.clients {
                    if *oid != id && o.ready {
                        o.send(ServerMsg::Chat { text: note.clone(), kind: chat::INFO });
                    }
                }
            }
            if self.game.on(shared::gamerules::LOG_ADMIN_COMMANDS) {
                println!("{note}");
            }
        }
        match result {
            Ok(reply) if reply.is_empty() => {}
            // La regle retour_des_commandes tait ce que les commandes ont fait (pas leurs erreurs).
            Ok(_) if !self.game.on(shared::gamerules::SEND_COMMAND_FEEDBACK) => {}
            Ok(reply) => self.tell(id, &reply, chat::INFO),
            Err(why) => self.tell(id, &why, chat::ERROR),
        }
    }

    /// Execute une commande (sans son « / »). Renvoie ce qu'il faut repondre a son auteur.
    pub(crate) fn command(&mut self, id: u32, name: &str, line: &str) -> Result<String, String> {
        // Ce qui est entre crochets, accolades ou guillemets reste un seul mot (G12).
        let owned = shared::selecteur::tokens(line);
        let words: Vec<&str> = owned.iter().map(|s| s.as_str()).collect();
        let Some(first) = words.first() else { return Err("Commande vide. Tapez /aide.".into()) };
        let Some(spec) = cmd::find(first) else {
            return Err(format!("Commande inconnue : /{first}. Tapez /aide."));
        };
        if spec.cheat && !self.may_run(id, spec.name) {
            return Err(format!("/{} est réservée aux mondes où la triche est autorisée", spec.name));
        }
        let args = &words[1..];
        let required = spec.args.iter().filter(|a| a.1).count();
        // Un lieu se donne en un mot (un joueur) ou en trois (des coordonnees).
        if args.len() < required {
            return Err(format!("Il manque quelque chose : {}", cmd::usage(spec)));
        }
        let rest = |from: usize| -> String {
            line.split_whitespace().skip(1 + from).collect::<Vec<_>>().join(" ")
        };
        self.commande_figee(self.source(id).dim, spec.name)?;
        match spec.name {
            "aide" => match args.first() {
                Some(w) => cmd::find(w).map(|s| format!("{} - {}", cmd::usage(s), s.help)).ok_or_else(|| format!("Commande inconnue : /{w}")),
                None => {
                    let mut list: Vec<String> = cmd::COMMANDS.iter().filter(|c| self.rules.cheats || !c.cheat).map(|c| format!("/{}", c.name)).collect();
                    list.extend(self.mods.iter().flat_map(|h| h.commands()).map(|c| format!("/{}", c.0)));
                    Ok(format!("Commandes : {}. /aide <commande> pour le détail.", list.join(" ")))
                }
            },
            "mode" => {
                let mode = cmd::index_of(&cmd::MODES, args[0]).ok_or_else(|| format!("Mode inconnu : {}. Choix : {}", args[0], cmd::MODES.join(", ")))?;
                if self.rules.hardcore {
                    return Err("Mode extrême : on ne change pas de mode de jeu".into());
                }
                let who = self.targets(id, args.get(1))?;
                for w in &who {
                    self.set_mode(*w, mode);
                }
                let whom: Vec<String> = who.iter().filter(|w| **w != id).filter_map(|w| self.clients.get(w).map(|c| c.name.clone())).collect();
                Ok(if whom.is_empty() { String::new() } else { format!("{} passe en mode {}", whom.join(", "), rules::mode_name(mode).to_lowercase()) })
            }
            "difficulte" => {
                if self.rules.hardcore {
                    return Err("Mode extrême : la difficulté est verrouillée".into());
                }
                if self.rules.locked {
                    return Err("La difficulté est verrouillée".into());
                }
                // Le cadenas (G11) : une fois verrouillee, la difficulte ne change plus.
                if matches!(cmd::plain(args[0]).as_str(), "verrouiller" | "lock") {
                    self.rules.locked = true;
                    self.rules_changed();
                    self.announce(&format!("Difficulté verrouillée : {}", rules::difficulty_name(self.rules.difficulty).to_lowercase()), chat::INFO);
                    return Ok(String::new());
                }
                let d = cmd::index_of(&cmd::DIFFICULTIES, args[0]).ok_or_else(|| format!("Difficulté inconnue : {}. Choix : {}, verrouiller", args[0], cmd::DIFFICULTIES.join(", ")))?;
                self.rules.difficulty = d;
                self.rules_changed();
                self.announce(&format!("Difficulté : {}", rules::difficulty_name(d).to_lowercase()), chat::INFO);
                Ok(String::new())
            }
            "heure" => {
                // Sur la Terre, l'heure est celle du lieu : « midi », c'est midi ici.
                let src = self.source(id);
                let avance = if shared::terre::globe(src.dim) { shared::planete::globe::latlon_de(src.pos[0], src.pos[2]).1 / 360.0 } else { 0.0 };
                self.cmd_time(args, avance)
            }
            "echelle" => {
                if let Some(mot) = args.first() {
                    let c = shared::temps::lire(mot).ok_or("De ×1, le temps réel, à ×1440 : /echelle 2")?;
                    if !self.choisir_l_echelle(id, c) {
                        return Err("Seul l'hôte ou un opérateur règle l'allure du temps".into());
                    }
                    return Ok(String::new());
                }
                let c = self.game.get(shared::gamerules::ECHELLE_DU_TEMPS);
                Ok(dit("Échelle du temps : {}. Un jour dure {}.", &[&shared::temps::ecrire(c), &shared::temps::jour_dure(c)]))
            }
            "tp" => self.cmd_tp(id, args),
            "terre" => self.aller_sur_terre(id).map(|_| String::new()),
            "astral" => self.passer_l_astral(id).map(|_| String::new()),
            "corps" => match self.clients.get(&id).and_then(|c| c.organisme.as_deref()).map(|o| o.fiche()) {
                Some(l) => {
                    for ligne in l {
                        self.tell(id, &ligne, shared::proto::chat::INFO);
                    }
                    Ok(String::new())
                }
                None => Err("Ici, les corps ne suivent pas les vraies lois".to_string()),
            },
            "carte" => self.ouvrir_la_carte(id).map(|_| String::new()),
            "donner" => self.cmd_give(id, args),
            "enchanter" => self.cmd_enchant(id, args),
            "xp" => {
                use shared::ench::{level_of, points_for};
                // Comme /experience de Minecraft : ajouter, fixer ou voir, en points ou en niveaux ; « /xp 5 » ajoute
                // cinq niveaux.
                let (op, who_word, n_word, unit) = match cmd::plain(args[0]).as_str() {
                    "ajouter" | "add" | "fixer" | "set" | "voir" | "query" => (cmd::plain(args[0]), args.get(1), args.get(2), args.get(3).map(|w| cmd::plain(w))),
                    _ => ("ajouter".to_string(), args.get(1), args.first(), Some("niveaux".to_string())),
                };
                let who = self.targets(id, who_word)?;
                let levels = unit.as_deref().is_none_or(|u| u.starts_with("niv") || u.starts_with("level"));
                let mut out = Vec::new();
                for w in who {
                    let Some(c) = self.clients.get_mut(&w) else { continue };
                    if op == "voir" || op == "query" {
                        let (l, f) = level_of(c.xp);
                        out.push(format!("{} : niveau {l} ({} points, {:.0} %)", c.name, c.xp, f * 100.0));
                        continue;
                    }
                    let n: i64 = n_word.ok_or("Il manque le nombre")?.parse().map_err(|_| "Nombre invalide".to_string())?;
                    let (level, _) = level_of(c.xp);
                    let points = match (op.as_str(), levels) {
                        ("ajouter" | "add", true) => points_for((level as i64 + n).clamp(0, 21863) as u32) as i64,
                        ("ajouter" | "add", false) => c.xp as i64 + n,
                        (_, true) => points_for(n.clamp(0, 21863) as u32) as i64,
                        (_, false) => n,
                    };
                    (c.xp, c.xp_dirty) = (points.clamp(0, i32::MAX as i64) as u32, true);
                    out.push(format!("{} est au niveau {}", c.name, level_of(c.xp).0));
                }
                Ok(out.join(" ; "))
            }
            "meteo" => {
                let kind = cmd::index_of(&cmd::WEATHERS, args[0]).ok_or_else(|| format!("Meteo inconnue : {}. Choix : {}", args[0], cmd::WEATHERS.join(", ")))?;
                // Une duree a la montre du joueur (des ticks, ou 300s, 1d), sinon celle du cycle, en temps du monde (pluie de trois
                // a douze heures, orage d'une a quatre, ciel clair de douze heures a six jours).
                let grains = |ticks: i64| ((ticks as f64 * DT * self.echelle() / crate::temps::GRAIN).ceil() as i64).max(1);
                let ticks = match args.get(1) {
                    Some(w) => shared::selecteur::ticks(w).filter(|n| (1..=20_000_000).contains(n)).map(grains).ok_or_else(|| format!("Duree invalide : {w} (des ticks, ou 300s, 1d)"))?,
                    None if kind == 2 => self.rng.range(1000, 4001) as i64,
                    None if kind == 1 => self.rng.range(3000, 12001) as i64,
                    None => self.rng.range(12000, 144001) as i64,
                };
                self.set_weather(kind as u8, ticks);
                Ok(format!("Meteo : {}", cmd::WEATHERS[kind as usize]))
            }
            "effet" => self.cmd_effect(id, args),
            "vider" => self.cmd_clear(id, args),
            "tuer" => self.cmd_kill(id, args),
            "regle" => self.cmd_rule(args),
            "titre" => self.cmd_title(id, args),
            "particule" => self.cmd_particle(id, args),
            "exploit" => self.cmd_exploit(id, args),
            "poser" => self.cmd_setblock(id, args),
            "remplir" => self.cmd_fill(id, args),
            "cloner" => self.cmd_clone(id, args),
            "pointmonde" => self.cmd_world_spawn(id, args),
            "bordure" => self.cmd_border(args),
            "tableau" => self.cmd_scoreboard(id, args),
            "fonction" => self.cmd_function(id, args),
            "retour" => self.cmd_return(id, args),
            "planifier" => self.cmd_schedule(args),
            "executer" => self.cmd_execute(id, name, args),
            "equipe" => self.cmd_team(id, args),
            "equipe_msg" => self.cmd_team_msg(id, &rest(0)),
            // Sans reunion, la reponse le dit : ce n'est pas une commande fausse.
            "voter" => Ok(self.voter(id, args.first().and_then(|n| n.parse().ok()).unwrap_or(0)).unwrap_or_else(|e| e)),
            "quete" => self.cmd_quete(id, args),
            "jeu" => self.cmd_jeu(id, args),
            "carnet" => {
                self.ouvrir_le_carnet(id);
                Ok(String::new())
            }
            "barre" => self.cmd_bossbar(id, args),
            "texte" => self.cmd_tellraw(id, args),
            "son" => self.cmd_playsound(id, args),
            "arreter_son" => self.cmd_stopsound(id, args),
            "declencher" => self.cmd_trigger(id, args),
            "donnees" => self.cmd_data(id, args),
            "objet" => self.cmd_item(id, args),
            "butin" => self.cmd_loot(id, args),
            "sagasu" => self.cmd_locate(id, args),
            "batir" => self.cmd_place(id, args),
            "garder_charge" => self.cmd_forceload(id, args),
            "rythme" => self.cmd_tick(args),
            "remplir_biome" => self.cmd_fillbiome(id, args),
            "disperser" => self.cmd_spread(id, args),
            "monter" => self.cmd_ride(id, args),
            "tourner" => self.cmd_rotate(id, args),
            "blesser" => self.cmd_damage(id, args),
            "posseder" => self.cmd_spectate(id, args),
            "omikuji" => self.cmd_random(name, args),
            "recette" => self.cmd_recipe(id, args),
            "chrono" => self.cmd_stopwatch(args),
            "calcul" => self.cmd_compute(args),
            "geste" => self.cmd_swing(id, args),
            "dialogue" => self.cmd_dialog(id, args),
            "filtre" => self.cmd_filter(id, args),
            "repere" => self.cmd_waypoint(id, args),
            "attribut" => self.cmd_attribute(id, args),
            "expulser" => self.cmd_kick(id, args),
            "bannir" => self.cmd_ban(args),
            "bannir_ip" => self.cmd_ban_ip(args),
            "bannis" => self.cmd_banlist(args),
            "gracier" => self.cmd_pardon(args, false),
            "gracier_ip" => self.cmd_pardon(args, true),
            "operateur" => self.cmd_op(args, true),
            "destituer" => self.cmd_op(args, false),
            "liste_blanche" => self.cmd_whitelist(args),
            "sauver" => self.cmd_save(args),
            "arreter" => self.cmd_stop(),
            "inactivite" => self.cmd_idle(args),
            "transferer" => self.cmd_transfer(id, args),
            "version" => self.cmd_version(),
            "epreuve" => self.cmd_test(id, args),
            "paquet" => self.cmd_datapack(args),
            "recharger" => self.cmd_reload(),
            "mesure" => self.cmd_measure(args),
            "etiquette" => self.cmd_tag(id, args),
            "invoquer" => self.cmd_summon(id, args),
            "apparition" => self.cmd_spawnpoint(id, args),
            "mode_defaut" => self.cmd_default_mode(args),
            "graine" => Ok(format!("Graine du monde : {}", crate::outils::copy_link(&self.world.full.to_string()))),
            "profil" => self.cmd_fetchprofile(id, args),
            "liste" => {
                let mut names: Vec<&str> = self.clients.values().filter(|c| c.ready).map(|c| c.name.as_str()).collect();
                names.sort_unstable();
                Ok(format!("{} joueur(s) : {}", names.len(), names.join(", ")))
            }
            "dire" => {
                self.announce(&format!("[{name}] {}", rest(0)), chat::INFO);
                Ok(String::new())
            }
            "moi" => {
                self.announce(&format!("* {name} {}", rest(0)), chat::SAY);
                Ok(String::new())
            }
            "msg" => {
                let who = self.player_named(args[0]).ok_or_else(|| format!("Aucun joueur ne s'appelle « {} »", args[0]))?;
                let text = rest(1);
                let whom = self.clients[&who].name.clone();
                self.tell(who, &format!("{name} vous chuchote : {text}"), chat::WHISPER);
                self.tell(id, &format!("Vous chuchotez à {whom} : {text}"), chat::WHISPER);
                Ok(String::new())
            }
            _ => {
                // Une commande de la table sans code ici : le test `every_command_runs` l'interdit.
                let _ = Arg::Text;
                Err(format!("/{} n'est pas encore disponible", spec.name))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (Server, Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 300.0, 8.5]);
        c.ready = true;
        c.name = "Aiko".into();
        srv.clients.insert(1, c);
        let (tx2, _rx2) = mpsc::channel();
        let mut c = Client::new(tx2, [20.5, 310.0, 4.5]);
        c.ready = true;
        c.name = "Ren".into();
        srv.clients.insert(2, c);
        std::mem::forget(_rx2);
        (srv, rx)
    }

    /// G107 : le signalement part aux gardiens avec les derniers messages ; pas soi-même, un par minute.
    #[test]
    fn players_report_to_the_server_keepers() {
        let (mut srv, rx) = server();
        let (tx3, rx3) = mpsc::channel();
        let mut c = Client::new(tx3, [8.5, 300.0, 9.5]);
        c.ready = true;
        c.name = "Kuro".into();
        srv.clients.insert(3, c);
        srv.ordres.ops.insert("Kuro".into());
        for k in 0..12 {
            srv.chat(2, format!("message {k}"));
        }
        assert_eq!(srv.clients[&2].said.len(), shared::signalement::EVIDENCE);
        lines(&rx);
        srv.report(1, "Aiko", 0);
        assert!(lines(&rx).iter().any(|l| l.0.contains("soi-même")));
        srv.report(1, "Ren", 1);
        assert!(lines(&rx).iter().any(|l| l.0.contains("envoyé aux gardiens")));
        assert!(rx3.try_iter().any(|m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("Aiko a signalé Ren : Harcèlement"))));
        let r = srv.reports.last().unwrap();
        assert!(r.contains("Aiko signale Ren (Harcèlement ou intimidation)") && r.contains("« message 11 »") && !r.contains("« message 1 »"), "{r}");
        srv.report(1, "Ren", 2);
        assert!(lines(&rx).iter().any(|l| l.0.contains("par minute")));
        assert_eq!(srv.reports.len(), 1);
    }

    /// Lignes de chat recues depuis le dernier appel.
    fn lines(rx: &Receiver<ServerMsg>) -> Vec<(String, u8)> {
        rx.try_iter()
            .filter_map(|m| match m {
                ServerMsg::Chat { text, kind } => Some((text, kind)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn messages_reach_everyone_and_whispers_only_one() {
        let (mut srv, rx) = server();
        srv.chat(1, "  bonjour tout le monde  ".into());
        assert_eq!(lines(&rx), [("<Aiko> bonjour tout le monde".to_string(), chat::SAY)]);
        srv.chat(1, "   ".into());
        assert!(lines(&rx).is_empty(), "une ligne vide ne s'envoie pas");
        srv.chat(1, "/moi salue".into());
        assert_eq!(lines(&rx)[0].0, "* Aiko salue");
        srv.chat(1, "/msg ren tu es la ?".into());
        assert_eq!(lines(&rx), [("Vous chuchotez à Ren : tu es la ?".to_string(), chat::WHISPER)]);
        srv.chat(1, "/msg personne coucou".into());
        assert_eq!(lines(&rx)[0].1, chat::ERROR);
        // Un message trop long est coupe, les caracteres de controle retires.
        srv.chat(1, format!("a\u{7}{}", "b".repeat(400)));
        assert_eq!(lines(&rx)[0].0.chars().count(), "<Aiko> ".len() + cmd::MAX_LEN);
    }

    #[test]
    fn voice_reaches_only_those_nearby() {
        let mut srv = Server::new(7, None);
        let mut ears = Vec::new();
        // Aiko parle ; Ren est a 20 blocs, Sora a 60, Yui tout pres mais dans un autre monde.
        for (id, pos, dim) in [(1, [0.0, 100.0, 0.0], 0), (2, [20.0, 100.0, 0.0], 0), (3, [60.0, 100.0, 0.0], 0), (4, [1.0, 100.0, 0.0], 1)] {
            let (tx, rx) = mpsc::channel();
            let mut c = Client::new(tx, pos);
            (c.ready, c.dim, c.name) = (true, dim, format!("J{id}"));
            srv.clients.insert(id, c);
            ears.push(rx);
        }
        let heard = |ears: &[Receiver<ServerMsg>]| -> Vec<usize> {
            ears.iter().map(|rx| rx.try_iter().filter(|m| matches!(m, ServerMsg::Voice { id: 1, .. })).count()).collect()
        };
        let frame = vec![128u8; shared::voice::FRAME];
        srv.voice(1, frame.clone());
        assert_eq!(heard(&ears), [0, 1, 0, 0], "seul le voisin entend, et l'on ne s'entend pas soi-meme");
        // Envois vides ou trop gros : ignores.
        srv.voice(1, Vec::new());
        srv.voice(1, vec![0; shared::voice::MAX_PACKET + 1]);
        assert_eq!(heard(&ears), [0, 0, 0, 0]);
        // Un spectateur ne trouble pas les vivants.
        srv.clients.get_mut(&1).unwrap().mode = rules::SPECTATOR;
        srv.voice(1, frame.clone());
        assert_eq!(heard(&ears), [0, 0, 0, 0]);
        srv.clients.get_mut(&2).unwrap().mode = rules::SPECTATOR;
        srv.voice(1, frame.clone());
        assert_eq!(heard(&ears), [0, 1, 0, 0]);
        // Debit : au-dela de la limite par seconde, le surplus est jete.
        for _ in 0..200 {
            srv.voice(1, frame.clone());
        }
        let n = heard(&ears)[1];
        assert!(n < shared::voice::MAX_RATE as usize && n > 40, "{n} envois relayes");
    }

    #[test]
    fn cheat_commands_need_permission() {
        let (mut srv, rx) = server();
        srv.chat(1, "/mode creatif".into());
        assert_eq!(lines(&rx)[0].1, chat::ERROR);
        assert_eq!(srv.clients[&1].mode, rules::SURVIVAL);
        // Les commandes libres passent, et l'aide ne montre que celles-la.
        srv.chat(1, "/liste".into());
        assert_eq!(lines(&rx), [("2 joueur(s) : Aiko, Ren".to_string(), chat::INFO)]);
        srv.chat(1, "/aide".into());
        let help = &lines(&rx)[0].0;
        assert!(help.contains("/graine") && !help.contains("/donner"));
        srv.chat(1, "/abracadabra".into());
        assert!(lines(&rx)[0].0.contains("inconnue"));
    }

    #[test]
    fn commands_do_what_they_say() {
        let (mut srv, rx) = server();
        srv.rules.cheats = true;
        // Mode de jeu, par nom, par alias anglais ou par debut de mot.
        srv.chat(1, "/gamemode creatif".into());
        assert_eq!(srv.clients[&1].mode, rules::CREATIVE);
        srv.chat(1, "/mode spec Ren".into());
        assert_eq!(srv.clients[&2].mode, rules::SPECTATOR);
        srv.chat(1, "/mode volant".into());
        assert_eq!(srv.clients[&1].mode, rules::CREATIVE, "un mode inconnu ne change rien");
        srv.chat(1, "/mode survie".into());
        let _ = lines(&rx);
        // Difficulte et heure.
        srv.chat(1, "/difficulte difficile".into());
        assert_eq!(srv.rules.difficulty, rules::HARD);
        srv.chat(1, "/heure midi".into());
        assert!((srv.time - 0.25).abs() < 1e-9);
        srv.chat(1, "/heure 6000".into());
        assert!((srv.time - 0.25).abs() < 1e-9, "des ticks, comme /time set");
        srv.chat(1, "/heure demain".into());
        assert!((srv.time - 0.25).abs() < 1e-9);
        let _ = lines(&rx);
        // Donner : par nom, avec quantite decoupee en piles, pour soi ou pour un autre.
        srv.chat(1, "/donner diamant 70".into());
        assert_eq!(items::count(&srv.clients[&1].inv, items::DIAMOND), 70);
        srv.chat(1, "/donner katana_en_fer 1 Ren".into());
        assert_eq!(items::count(&srv.clients[&2].inv, items::tool_id(items::SWORD, 2)), 1);
        srv.chat(1, "/donner licorne".into());
        srv.chat(1, "/donner diamant beaucoup".into());
        assert!(lines(&rx).iter().filter(|l| l.1 == chat::ERROR).count() == 2);
        srv.chat(1, "/vider".into());
        assert!(srv.clients[&1].inv.iter().all(|s| s.is_none()));
        // Teleportation : coordonnees, relatives ou non, ou vers un joueur.
        srv.chat(1, "/tp 100 200 -50".into());
        assert_eq!(srv.clients[&1].pos, [100.5, 200.0, -49.5]);
        srv.chat(1, "/tp ~ ~10 ~-5".into());
        assert_eq!(srv.clients[&1].pos, [100.5, 210.0, -54.5]);
        srv.chat(1, "/tp Ren".into());
        assert_eq!(srv.clients[&1].pos, srv.clients[&2].pos);
        srv.chat(1, "/tp 1e99 0 0".into());
        assert_eq!(srv.clients[&1].pos, srv.clients[&2].pos, "hors du monde : refuse");
        // Creature, point de reapparition, mort.
        let n = srv.mobs.len();
        srv.chat(1, "/invoquer tanuki".into());
        assert_eq!(srv.mobs.len(), n + 1);
        srv.chat(1, "/apparition".into());
        assert_eq!(srv.forced_spawn(1).map(|f| f.0), Some(srv.clients[&1].pos));
        srv.chat(1, "/tuer".into());
        assert!(srv.clients[&1].dead);
        // Argument manquant : le mode d'emploi est rappele.
        let _ = lines(&rx);
        srv.chat(1, "/donner".into());
        assert!(lines(&rx)[0].0.contains("/donner <objet>"));
    }

    /// Chaque commande de la table est executee par le serveur.
    #[test]
    fn every_command_runs() {
        for spec in cmd::COMMANDS {
            let (mut srv, rx) = server();
            srv.rules.cheats = true;
            let args = match spec.name {
                "mode" => " survie",
                "difficulte" => " facile",
                "heure" => " jour",
                "tp" => " 0 300 0",
                "donner" => " diamant",
                "enchanter" => " solidite 2",
                "xp" => " 5",
                "titre" => " @s Bonjour",
                "particule" => " flamme ~ ~1 ~ 0.2 0.2 0.2 0.01 20",
                "exploit" => " donner @s story/mine_stone",
                "poser" => " ~ ~2 ~ pierre",
                "remplir" => " ~ ~2 ~ ~1 ~3 ~1 pierre",
                "cloner" => " ~ ~ ~ ~1 ~1 ~1 ~3 ~ ~",
                "tableau" => " liste",
                "fonction" => " essai",
                "retour" => " 1",
                "planifier" => " fonction essai 5s",
                "effet" => " vitesse 30 2",
                "meteo" => " pluie",
                "invoquer" => " cerf",
                "dire" | "moi" => " bonjour",
                "msg" => " Ren bonjour",
                "mode_defaut" => " creatif",
                "executer" => " as @s at @s run dire bonjour",
                "etiquette" => " @s ajouter garde",
                "equipe" => " ajouter aka",
                "equipe_msg" => " bonjour",
                "voter" => " 1",
                "barre" => " ajouter oni Oni",
                "texte" => " @s \"bonjour\"",
                "son" => " taiko",
                "arreter_son" => " @s",
                "declencher" => " vote",
                "donnees" => " lire entite @s",
                "objet" => " remplacer entite @s main_gauche avec diamant",
                "butin" => " donner @s table maison",
                "sagasu" => " structure village",
                "batir" => " arbre sakura",
                "garder_charge" => " ajouter ~ ~",
                "rythme" => " lire",
                "disperser" => " ~ ~ 1 5 faux @s",
                "tourner" => " @s 90 0",
                "blesser" => " @s 1",
                "omikuji" => " valeur 1..6",
                "recette" => " donner @s *",
                "chrono" => " creer c",
                "calcul" => " 1+1",
                "geste" => " @s",
                "dialogue" => " montrer @s Bonjour",
                "filtre" => " @s kappa",
                "repere" => " liste",
                "attribut" => " @s vitesse base lire",
                "expulser" => " Ren",
                "bannir" | "operateur" => " Ren",
                "bannir_ip" => " 1.2.3.4",
                "gracier" | "destituer" => " Ren",
                "gracier_ip" => " 1.2.3.4",
                "liste_blanche" => " liste",
                "inactivite" => " 5",
                "transferer" => " exemple.org",
                "profil" => " entite @s",
                "epreuve" => " arreter",
                "paquet" => " liste",
                _ => "",
            };
            // Ce qui demande un decor : une equipe, un objectif permis.
            let me = srv.clients[&1].name.clone();
            match spec.name {
                "equipe_msg" => {
                    srv.command(1, &me, "equipe ajouter aka").unwrap();
                    srv.command(1, &me, "equipe rejoindre aka @s").unwrap();
                }
                "declencher" => {
                    srv.command(1, &me, "tableau objectif ajouter vote trigger").unwrap();
                    srv.command(1, &me, "tableau score permettre @s vote").unwrap();
                }
                "gracier" => srv.command(1, &me, "bannir Ren").map(|_| ()).unwrap(),
                "gracier_ip" => srv.command(1, &me, "bannir_ip 1.2.3.4").map(|_| ()).unwrap(),
                "destituer" => srv.command(1, &me, "op Ren").map(|_| ()).unwrap(),
                // De la Terre seulement ; sans la recette, personne n'y va.
                "astral" if !crate::planete::prete() => continue,
                "astral" => srv.command(1, &me, "terre").map(|_| ()).unwrap(),
                // Un corps de chair, qui a vecu une seconde.
                "corps" => {
                    let mode = std::mem::replace(&mut srv.clients.get_mut(&1).unwrap().mode, shared::rules::SURVIVAL);
                    let tick = std::mem::replace(&mut srv.tick, 13);
                    srv.tick_corps();
                    srv.tick = tick;
                    srv.clients.get_mut(&1).unwrap().mode = mode;
                }
                "posseder" => srv.clients.get_mut(&1).unwrap().mode = shared::rules::SPECTATOR,
                // Teste a part : les pays changes se partagent entre les parties d'une meme graine, et il faut une
                // monture.
                "remplir_biome" | "monter" => continue,
                _ => {}
            }
            // Une fonction a lancer et a planifier.
            srv.fonctions.insert("minecraft:essai".into(), vec!["dire bonjour".into()]);
            // On n'enchante que ce que l'on tient.
            if let Some(c) = srv.clients.get_mut(&1) {
                c.inv[c.sel] = Some(Stack::new(items::tool_id(items::PICK, 2), 1));
            }
            srv.chat(1, format!("/{}{args}", spec.name));
            let out = lines(&rx);
            assert!(out.iter().all(|l| l.1 != chat::ERROR && !l.0.contains("pas encore disponible")), "/{} : {out:?}", spec.name);
            // L'alias anglais mene a la meme commande.
            assert_eq!(cmd::find(spec.alias).map(|s| s.name), Some(spec.name));
        }
    }
}
