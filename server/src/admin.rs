//! G12 : l'administration d'un serveur, comme les commandes de Minecraft 26.3 : expulser, bannir (un nom ou une
//! adresse), gracier, operateurs, liste blanche, sauvegarde, arret, inactivite, transfert vers un autre serveur,
//! version, rechargement, mesures. Tout se garde dans `ordres.json`.
use super::*;
use shared::commands as cmd;

/// Les commandes qu'un operateur (ou l'hote de la partie) peut lancer meme sans triche.
pub const ADMIN: [&str; 16] = ["expulser", "bannir", "bannir_ip", "bannis", "gracier", "gracier_ip", "operateur", "destituer", "liste_blanche", "sauver", "arreter", "inactivite", "transferer", "recharger", "mesure", "version"];

impl Server {
    /// Un operateur : nomme par `/op`.
    pub(crate) fn is_op(&self, id: u32) -> bool {
        self.clients.get(&id).is_some_and(|c| self.ordres.ops.contains(&c.name))
    }

    /// L'hote de la partie (celui qui l'a ouverte).
    pub(crate) fn is_host(&self, id: u32) -> bool {
        self.clients.get(&id).is_some_and(|c| self.host_account == Some(c.account))
    }

    /// Ce joueur peut-il lancer cette commande de triche ?
    pub(crate) fn may_run(&self, id: u32, name: &str) -> bool {
        // G97 : une partie publiee avec les commandes les donne aux invites, sauf celles de l'administration.
        self.rules.cheats
            || self.ordres.trusted
            || self.is_op(id)
            || (ADMIN.contains(&name) && self.is_host(id))
            // Les commandes que l'hote a donnees a tous (Reglages de la partie, « Commandes pour tous »).
            || (!ADMIN.contains(&name) && self.perms.commands.contains(name))
    }

    /// Ce joueur peut-il casser ou poser un bloc ici ? L'hote et les operateurs toujours ; les autres si la partie
    /// laisse construire, hors du rayon protege autour du point d'apparition (spawn-protection, qui ne vaut, comme
    /// dans Minecraft, que s'il y a un operateur ou un hote pour construire a leur place).
    pub(crate) fn may_build(&self, id: u32, pos: [i32; 3]) -> bool {
        if self.is_host(id) || self.is_op(id) {
            return true;
        }
        if !self.perms.guests_build {
            return false;
        }
        let r = self.perms.spawn_protection as i32;
        let in_overworld = self.clients.get(&id).is_some_and(|c| c.dim == shared::terre::JAPON);
        if r == 0 || !in_overworld || (self.ordres.ops.is_empty() && self.host_account.is_none()) {
            return true;
        }
        let (sx, sz) = (self.spawn[0].floor() as i32, self.spawn[2].floor() as i32);
        (pos[0] - sx).abs().max((pos[2] - sz).abs()) > r
    }

    /// A l'entree : banni, adresse bannie, ou absent de la liste blanche ?
    pub(crate) fn gate(&self, id: u32, account: &shared::account::Id, name: &str) -> Option<String> {
        if self.host_account == Some(*account) {
            return None;
        }
        let by_account = self.ordres.banned_accounts.contains(&shared::account::format_id(account)).then(String::new);
        if let Some(r) = self.ordres.bans.get(name).or(by_account.as_ref()) {
            return Some(if r.is_empty() { "vous êtes banni de ce serveur".into() } else { format!("vous êtes banni de ce serveur : {r}") });
        }
        if let Some(r) = self.ordres.ips.get(&id).and_then(|ip| self.ordres.ip_bans.get(ip)) {
            return Some(if r.is_empty() { "votre adresse est bannie de ce serveur".into() } else { format!("votre adresse est bannie de ce serveur : {r}") });
        }
        if self.ordres.whitelist_on && !self.ordres.whitelist.contains(name) && !self.ordres.ops.contains(name) {
            return Some("vous n'êtes pas sur la liste blanche de ce serveur".into());
        }
        None
    }

    fn online(&self, name: &str) -> Option<u32> {
        self.clients.iter().find(|(_, c)| c.ready && c.name == name).map(|(i, _)| *i)
    }

    /// /expulser <cibles> [raison]
    pub(crate) fn cmd_kick(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.targets(id, args.first())?;
        let reason = args.get(1..).map(|v| v.join(" ")).filter(|r| !r.is_empty()).unwrap_or_else(|| "expulsé par un opérateur".into());
        let mut names = Vec::new();
        for w in who {
            if self.is_host(w) {
                return Err("On n'expulse pas l'hôte de la partie".into());
            }
            names.push(self.clients[&w].name.clone());
            self.kick(w, &reason);
        }
        self.ordres.value = Some(names.len() as i32);
        Ok(format!("{} expulsé(s) : {reason}", names.join(", ")))
    }

    /// /bannir <nom> [raison]
    pub(crate) fn cmd_ban(&mut self, args: &[&str]) -> Result<String, String> {
        let name = args.first().ok_or("/bannir <nom> [raison]")?.to_string();
        let reason = args.get(1..).map(|v| v.join(" ")).unwrap_or_default();
        if let Some(w) = self.online(&name) {
            if self.is_host(w) {
                return Err("On ne bannit pas l'hôte de la partie".into());
            }
        }
        if self.ordres.bans.insert(name.clone(), reason.clone()).is_some() {
            return Err(format!("{name} est déjà banni"));
        }
        // Le compte derriere ce pseudo (connecte, ou deja venu ici) : le bannissement le suit.
        let account = self.online(&name).and_then(|w| self.clients.get(&w)).filter(|c| c.verified).map(|c| shared::account::format_id(&c.account)).or_else(|| self.ordres.owners.get(&name).cloned());
        if let Some(a) = account {
            self.ordres.banned_accounts.insert(a);
        }
        self.save_ordres();
        if let Some(w) = self.online(&name) {
            self.kick(w, &if reason.is_empty() { "vous êtes banni de ce serveur".into() } else { format!("vous êtes banni de ce serveur : {reason}") });
        }
        Ok(format!("{name} est banni"))
    }

    /// Les adresses que partagent plusieurs joueurs : cette machine, et le relais par lequel passe la partie.
    fn shared_ips(&self) -> Vec<String> {
        use std::net::ToSocketAddrs;
        let mut ips = vec!["127.0.0.1".to_string(), "::1".to_string()];
        let address = self.status.address();
        if let Some((host, _room)) = address.split_once('#') {
            if let Ok(found) = host.to_socket_addrs() {
                ips.extend(found.map(|a| a.ip().to_string()));
            }
        }
        ips
    }

    /// /bannir_ip <adresse|joueur> [raison]
    pub(crate) fn cmd_ban_ip(&mut self, args: &[&str]) -> Result<String, String> {
        let w = args.first().ok_or("/bannir_ip <adresse|joueur> [raison]")?;
        let ip = match w.parse::<std::net::IpAddr>() {
            Ok(ip) => ip.to_string(),
            Err(_) => {
                let p = self.online(w).ok_or_else(|| format!("{w} n'est ni une adresse ni un joueur en ligne"))?;
                self.ordres.ips.get(&p).cloned().ok_or("Son adresse est inconnue")?
            }
        };
        // L'adresse du relais (ou de cette machine) est celle de tous les joueurs qui passent par lui : la bannir
        // fermerait la partie a tous.
        if self.shared_ips().contains(&ip) {
            return Err(format!("{ip} est l'adresse du relais (ou de cette machine), partagée par tous les joueurs qui passent par lui : bannissez le joueur par son nom (/bannir)"));
        }
        let reason = args.get(1..).map(|v| v.join(" ")).unwrap_or_default();
        let hit: Vec<u32> = self.ordres.ips.iter().filter(|(_, a)| **a == ip).map(|(i, _)| *i).filter(|i| self.clients.get(i).is_some_and(|c| c.ready)).collect();
        if hit.iter().any(|i| self.is_host(*i)) {
            return Err("C'est l'adresse de l'hôte de la partie".into());
        }
        if self.ordres.ip_bans.insert(ip.clone(), reason.clone()).is_some() {
            return Err(format!("L'adresse {ip} est déjà bannie"));
        }
        self.save_ordres();
        for i in &hit {
            self.kick(*i, "votre adresse est bannie de ce serveur");
        }
        Ok(format!("Adresse {ip} bannie ({} joueur(s) dehors)", hit.len()))
    }

    /// /bannis [joueurs|ips]
    pub(crate) fn cmd_banlist(&mut self, args: &[&str]) -> Result<String, String> {
        let what = args.first().map(|w| cmd::plain(w)).unwrap_or_default();
        let mut out = Vec::new();
        if what != "ips" {
            out.extend(self.ordres.bans.iter().map(|(n, r)| if r.is_empty() { n.clone() } else { format!("{n} ({r})") }));
        }
        if !matches!(what.as_str(), "joueurs" | "players") {
            out.extend(self.ordres.ip_bans.iter().map(|(n, r)| if r.is_empty() { n.clone() } else { format!("{n} ({r})") }));
        }
        self.ordres.value = Some(out.len() as i32);
        Ok(if out.is_empty() { "Personne n'est banni".into() } else { format!("{} banni(s) : {}", out.len(), out.join(", ")) })
    }

    /// /gracier <nom>, /gracier_ip <adresse>
    pub(crate) fn cmd_pardon(&mut self, args: &[&str], ip: bool) -> Result<String, String> {
        let w = args.first().ok_or(if ip { "/gracier_ip <adresse>" } else { "/gracier <nom>" })?.to_string();
        let gone = if ip {
            self.ordres.ip_bans.remove(&w).is_some()
        } else {
            if let Some(a) = self.ordres.owners.get(&w) {
                self.ordres.banned_accounts.remove(a);
            }
            self.ordres.bans.remove(&w).is_some()
        };
        if !gone {
            return Err(format!("{w} n'est pas banni"));
        }
        self.save_ordres();
        Ok(format!("{w} est gracié"))
    }

    /// /op <nom>, /deop <nom>
    pub(crate) fn cmd_op(&mut self, args: &[&str], on: bool) -> Result<String, String> {
        let name = args.first().ok_or(if on { "/operateur <nom>" } else { "/destituer <nom>" })?.to_string();
        let changed = if on { self.ordres.ops.insert(name.clone()) } else { self.ordres.ops.remove(&name) };
        if !changed {
            return Err(if on { format!("{name} est déjà opérateur") } else { format!("{name} n'est pas opérateur") });
        }
        self.save_ordres();
        if let Some(c) = self.online(&name).and_then(|w| self.clients.get(&w)) {
            let text = if on { "Vous êtes maintenant opérateur" } else { "Vous n'êtes plus opérateur" };
            c.send(ServerMsg::Chat { text: text.into(), kind: shared::proto::chat::INFO });
        }
        Ok(if on { format!("{name} est opérateur") } else { format!("{name} n'est plus opérateur") })
    }

    /// /liste_blanche ajouter|retirer <nom> | liste | activer | desactiver | recharger
    pub(crate) fn cmd_whitelist(&mut self, args: &[&str]) -> Result<String, String> {
        let usage = "/liste_blanche ajouter|retirer <nom> | liste | activer | désactiver | recharger";
        let out = match cmd::plain(args.first().ok_or(usage)?).as_str() {
            "ajouter" | "add" => {
                let n = args.get(1).ok_or(usage)?.to_string();
                if !self.ordres.whitelist.insert(n.clone()) {
                    return Err(format!("{n} est déjà sur la liste blanche"));
                }
                format!("{n} ajouté à la liste blanche")
            }
            "retirer" | "remove" => {
                let n = args.get(1).ok_or(usage)?.to_string();
                if !self.ordres.whitelist.remove(&n) {
                    return Err(format!("{n} n'est pas sur la liste blanche"));
                }
                self.whitelist_sweep();
                format!("{n} retiré de la liste blanche")
            }
            "liste" | "list" => {
                let l: Vec<String> = self.ordres.whitelist.iter().cloned().collect();
                self.ordres.value = Some(l.len() as i32);
                return Ok(format!("Liste blanche ({}, {}) : {}", l.len(), if self.ordres.whitelist_on { "active" } else { "inactive" }, if l.is_empty() { "personne".into() } else { l.join(", ") }));
            }
            "activer" | "on" => {
                if self.ordres.whitelist_on {
                    return Err("La liste blanche est déjà active".into());
                }
                self.ordres.whitelist_on = true;
                self.whitelist_sweep();
                "Liste blanche active".into()
            }
            "desactiver" | "off" => {
                if !self.ordres.whitelist_on {
                    return Err("La liste blanche est déjà inactive".into());
                }
                self.ordres.whitelist_on = false;
                "Liste blanche inactive".into()
            }
            "recharger" | "reload" => {
                let fresh = crate::ordres::State::load(&self.save_dir);
                self.ordres.whitelist = fresh.whitelist;
                self.ordres.whitelist_on = fresh.whitelist_on;
                self.whitelist_sweep();
                return Ok("Liste blanche rechargée".into());
            }
            _ => return Err(usage.into()),
        };
        self.save_ordres();
        Ok(out)
    }

    /// Met dehors ceux que la liste blanche (active) ne porte pas (la regle `enforce-whitelist`).
    fn whitelist_sweep(&mut self) {
        if !self.ordres.whitelist_on {
            return;
        }
        let out: Vec<u32> = self.clients.iter().filter(|(i, c)| c.ready && !self.ordres.whitelist.contains(&c.name) && !self.ordres.ops.contains(&c.name) && !self.is_host(**i)).map(|(i, _)| *i).collect();
        for i in out {
            self.kick(i, "vous n'êtes pas sur la liste blanche de ce serveur");
        }
    }

    /// /sauver [tout|activer|desactiver]
    pub(crate) fn cmd_save(&mut self, args: &[&str]) -> Result<String, String> {
        match args.first().map(|w| cmd::plain(w)).as_deref() {
            None | Some("tout" | "all" | "flush") => {
                self.save_all();
                crate::disque::attendre();
                Ok("Monde sauvegardé".into())
            }
            Some("activer" | "on") => {
                self.ordres.autosave_off = false;
                Ok("Sauvegarde automatique reprise".into())
            }
            Some("desactiver" | "off") => {
                self.ordres.autosave_off = true;
                Ok("Sauvegarde automatique suspendue (jusqu'à /sauver activer)".into())
            }
            Some(w) => Err(format!("{w} ? /sauver [tout|activer|désactiver]")),
        }
    }

    /// /arreter : sauve et arrete le serveur.
    pub(crate) fn cmd_stop(&mut self) -> Result<String, String> {
        self.ordres.stop = true;
        Ok("Le serveur s'arrête…".into())
    }

    /// Fin de partie demandee par `/arreter`.
    pub(crate) fn stop_now(&mut self) {
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        self.close_all_windows();
        self.save_all();
        crate::disque::attendre();
        for i in ids {
            self.kick(i, "le serveur s'est arrêté");
        }
        self.flush();
    }

    /// /inactivite <minutes> (0 : jamais)
    pub(crate) fn cmd_idle(&mut self, args: &[&str]) -> Result<String, String> {
        let m: u32 = args.first().ok_or("/inactivite <minutes>")?.parse().map_err(|_| "Un nombre de minutes".to_string())?;
        self.ordres.idle_minutes = m;
        self.save_ordres();
        Ok(if m == 0 { "Plus personne n'est expulsé pour inactivité".into() } else { format!("Les inactifs sortent au bout de {m} minute(s)") })
    }

    /// Une fois par seconde : la derniere activite de chacun (bouger, tourner la tete), et l'expulsion des inactifs.
    pub(crate) fn idle_tick(&mut self) {
        let now = std::time::Instant::now();
        let limit = self.ordres.idle_minutes;
        let mut out = Vec::new();
        for (i, c) in self.clients.iter().filter(|(_, c)| c.ready) {
            let e = self.ordres.active.entry(*i).or_insert((c.pos, c.yaw, now));
            if e.0 != c.pos || e.1 != c.yaw {
                *e = (c.pos, c.yaw, now);
            } else if limit > 0 && now.duration_since(e.2).as_secs() >= limit as u64 * 60 && self.host_account != Some(c.account) {
                out.push(*i);
            }
        }
        self.ordres.active.retain(|i, _| self.clients.contains_key(i));
        for i in out {
            self.kick(i, "vous êtes resté inactif trop longtemps");
        }
    }

    /// /transferer <hote> [port] [cibles] : vers un autre serveur.
    pub(crate) fn cmd_transfer(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let host = args.first().ok_or("/transferer <hôte> [port] [cibles]")?.to_string();
        let (port, k) = match args.get(1).and_then(|p| p.parse::<u16>().ok()) {
            Some(p) => (p, 2),
            None => (shared::DEFAULT_PORT, 1),
        };
        let who = self.targets(id, args.get(k))?;
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::Transfer { host: host.clone(), port });
            }
        }
        Ok(format!("{} joueur(s) envoyé(s) vers {host}:{port}", who.len()))
    }

    /// /version
    pub(crate) fn cmd_version(&self) -> Result<String, String> {
        Ok(format!("Epicube Craft {} — protocole {}", env!("CARGO_PKG_VERSION"), shared::proto::PROTOCOL_VERSION))
    }

    /// /recharger : relit ce qui se garde a part (`ordres.json`, le tableau) ; les mods se choisissent avant la partie.
    pub(crate) fn cmd_reload(&mut self) -> Result<String, String> {
        // G101 : les paquets de donnees se relisent, leurs fonctions et etiquettes aussi.
        self.packs.scanned = false;
        self.packs_reload();
        let Some(dir) = self.save_dir.clone() else { return Ok("Rien à relire : ce monde n'est pas sauvegardé".into()) };
        let fresh = crate::ordres::State::load(&Some(dir.clone()));
        let o = &mut self.ordres;
        (o.tags, o.spawns, o.teams, o.bars, o.storage, o.forced, o.sequences, o.watches) = (fresh.tags, fresh.spawns, fresh.teams, fresh.bars, fresh.storage, fresh.forced, fresh.sequences, fresh.watches);
        (o.bans, o.ip_bans, o.ops, o.whitelist, o.whitelist_on, o.idle_minutes) = (fresh.bans, fresh.ip_bans, fresh.ops, fresh.whitelist, fresh.whitelist_on, fresh.idle_minutes);
        if let Ok(t) = std::fs::read_to_string(dir.join("tableau.txt")) {
            self.scores = crate::tableau::Scoreboard::from_text(&t);
        }
        self.whitelist_sweep();
        self.scores_changed();
        self.send_bars();
        Ok("Données rechargées".into())
    }

    /// /mesure [demarrer|arreter] (debug start/stop, perf) : ticks par seconde et temps d'un tick sur la periode.
    pub(crate) fn cmd_measure(&mut self, args: &[&str]) -> Result<String, String> {
        match args.first().map(|w| cmd::plain(w)).as_deref() {
            None => Ok(format!("{:.1} ticks par seconde ({:.1} voulus), {:.2} ms par tick, {} créature(s), {} chunk(s) ici", self.tps, self.ordres.pace.tps(), self.mspt, self.mobs.len(), self.world.chunks.len())),
            Some("demarrer" | "start") => {
                if self.ordres.measure.is_some() {
                    return Err("Une mesure est déjà en cours".into());
                }
                self.ordres.measure = Some((self.tick, std::time::Instant::now()));
                Ok("Mesure lancée".into())
            }
            Some("arreter" | "stop") => {
                let (k0, t0) = self.ordres.measure.take().ok_or("Aucune mesure en cours")?;
                let (n, s) = (self.tick - k0, t0.elapsed().as_secs_f64().max(1e-6));
                self.ordres.value = Some((n as f64 / s) as i32);
                Ok(format!("Mesure : {n} ticks en {s:.2} s, soit {:.2} ticks par seconde", n as f64 / s))
            }
            Some(w) => Err(format!("{w} ? /mesure [démarrer|arrêter]")),
        }
    }
}
