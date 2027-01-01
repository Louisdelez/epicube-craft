//! L'emaki des exploits cote serveur (voir `shared::emaki`) : le rouleau de chaque joueur se lit a l'arrivee, s'ecrit
//! avec sa sauvegarde, se coche quand le jeu signale ce qu'il attend, et part au client a l'ouverture de l'ecran.
//! Un exploit qui tombe : le joueur voit glisser son rouleau, tout le monde le lit dans le chat (regle
//! `messages_de_progres`), et l'experience promise est donnee.
use crate::Server;
use shared::emaki::{self as em, Crit, Frame, Progress};
use shared::proto::ServerMsg;
use std::path::PathBuf;

impl Server {
    pub(crate) fn emaki_path(&self, account: &shared::account::Id) -> Option<PathBuf> {
        self.world.dir.as_ref().map(|d| d.join("emaki").join(format!("{}.json", shared::account::format_id(account))))
    }

    pub(crate) fn load_emaki(&mut self, id: u32) {
        let Some(account) = self.clients.get(&id).map(|c| c.account) else { return };
        let p = self.emaki_path(&account).and_then(|p| crate::disque::lire_seulement(&p).and_then(|d| String::from_utf8(d).ok())).map(|t| Progress::from_json(&t)).unwrap_or_default();
        if let Some(c) = self.clients.get_mut(&id) {
            c.emaki = p;
        }
    }

    pub(crate) fn save_emaki(&self, id: u32) {
        let Some(c) = self.clients.get(&id).filter(|c| c.ready) else { return };
        let Some(path) = self.emaki_path(&c.account) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        crate::disque::ecrire_en_gardant_plus_tard(path, c.emaki.to_json().into_bytes());
    }

    /// Le rouleau part au joueur qui l'ouvre.
    pub(crate) fn send_emaki(&self, id: u32) {
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Emaki { progress: c.emaki.clone() });
        }
    }

    /// L'exploit `key` tombe pour ce joueur (rien s'il l'avait deja) : rouleau qui glisse, annonce, experience.
    pub(crate) fn emaki_grant(&mut self, id: u32, key: &str) -> bool {
        let Some(e) = em::find(key) else { return false };
        let announce = self.game.on(shared::gamerules::SHOW_ADVANCEMENT_MESSAGES);
        let Some(c) = self.clients.get_mut(&id).filter(|c| c.ready) else { return false };
        if c.emaki.has(key) {
            return false;
        }
        c.emaki.done.insert(key.to_string(), true);
        c.emaki.bits.remove(key);
        c.send(ServerMsg::Exploit { key: key.to_string() });
        let name = c.name.clone();
        // Les racines s'ouvrent sans bruit (Minecraft ne les annonce pas : elles n'ont pas de parent).
        if announce && e.parent.is_some() {
            let what = match e.frame {
                Frame::Task => "a accompli l'exploit",
                Frame::Goal => "a atteint le but",
                Frame::Challenge => "a relevé l'épreuve",
            };
            self.announce(&format!("{name} {what} [{}]", e.title), shared::proto::chat::INFO);
        }
        self.give_xp(id, e.xp);
        true
    }

    /// `/exploit donner|retirer <cible> tout|<rouleau>|<cle>` (la commande /advancement de Minecraft : everything,
    /// tout un rouleau comme `from` sa racine, ou un seul).
    pub(crate) fn cmd_exploit(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/exploit donner|retirer <cible> tout|<rouleau>|<cle> ; rouleaux : story, adventure, nether, end, husbandry";
        let grant = match args.first().map(|a| shared::commands::plain(a)) {
            Some(w) if w == "donner" || w == "grant" => true,
            Some(w) if w == "retirer" || w == "revoke" => false,
            _ => return Err(usage.into()),
        };
        let who = self.targets(id, args.get(1))?;
        let what = args.get(2).map(|w| w.trim_start_matches("minecraft:").to_lowercase()).ok_or_else(|| usage.to_string())?;
        let keys: Vec<&'static str> = match what.as_str() {
            "tout" | "everything" => em::ALL.iter().map(|e| e.key).collect(),
            k if em::ALL.iter().any(|e| e.key.starts_with(&format!("{k}/"))) => em::ALL.iter().filter(|e| e.key.starts_with(&format!("{k}/"))).map(|e| e.key).collect(),
            k => vec![em::find(k).ok_or_else(|| format!("Exploit inconnu : {k}"))?.key],
        };
        for p in &who {
            for k in &keys {
                if grant {
                    self.emaki_grant(*p, k);
                } else {
                    self.emaki_revoke(*p, k);
                }
            }
        }
        Ok(format!("{} exploit(s) {} a {} joueur(s)", keys.len(), if grant { "donne(s)" } else { "retire(s)" }, who.len()))
    }

    /// Retire un exploit (et ses criteres coches), pour `/exploit retirer`.
    pub(crate) fn emaki_revoke(&mut self, id: u32, key: &str) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.emaki.done.remove(key);
            c.emaki.bits.remove(key);
        }
    }

    /// Coche le critere `bit` d'un exploit a liste ; quand tout est coche, il tombe.
    fn emaki_tick(&mut self, id: u32, key: &'static str, bit: usize, need: usize) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.emaki.has(key) || bit >= 64 {
            return;
        }
        let b = c.emaki.bits.entry(key.to_string()).or_default();
        *b |= 1 << bit;
        if b.count_ones() as usize >= need {
            self.emaki_grant(id, key);
        }
    }

    /// Passe les exploits qui ecoutent ce genre de chose : `hit(crit)` dit, pour chacun, quel critere est rempli
    /// (`Some(bit)`), ou rien.
    fn emaki_each(&mut self, id: u32, hit: impl Fn(&Crit) -> Option<usize>) {
        if !self.clients.get(&id).is_some_and(|c| c.ready) {
            return;
        }
        for e in em::ALL {
            if let Some(bit) = hit(&e.crit) {
                self.emaki_tick(id, e.key, bit, em::needed(&e.crit));
            }
        }
    }

    /// Le joueur a abattu une creature : les exploits de chasse, et ceux du lieu ou de la proie.
    pub(crate) fn emaki_slain(&mut self, id: u32, kind: shared::mobs::Espece, at: glam::DVec3, captain: bool) {
        self.emaki_kill(id, kind);
        if captain {
            self.emaki_event(id, em::ev::VOLUNTARY_EXILE);
        }
        if kind == shared::mobs::OKUBI && self.clients.get(&id).is_some_and(|c| c.dim == shared::gen::SURFACE) {
            self.emaki_event(id, em::ev::UNEASY_ALLIANCE);
        }
        // Une haha-goke a portee recueille la mort (kill_mob_near_sculk_catalyst).
        let here = [at.x.floor() as i32, (at.y + 0.5).floor() as i32, at.z.floor() as i32];
        let r = shared::goke::RANGE as i32;
        let near = (-r..=r).any(|dx| (-r..=r).any(|dy| (-r..=r).any(|dz| self.world.get([here[0] + dx, here[1] + dy, here[2] + dz]).is_some_and(|(b, _)| b == shared::sasayaki::HAHA))));
        if near {
            self.emaki_event(id, em::ev::KILL_NEAR_CATALYST);
        }
    }

    /// Un evenement signale par le jeu (voir `shared::emaki::ev`).
    pub(crate) fn emaki_event(&mut self, id: u32, ev: u16) {
        if ev == em::ev::TAMED {
            self.emaki_each(id, |c| matches!(c, Crit::Tame(l) if l.is_empty()).then_some(0));
            return;
        }
        self.emaki_each(id, |c| matches!(c, Crit::Event(e) if *e == ev).then_some(0));
    }

    pub(crate) fn emaki_kill(&mut self, id: u32, kind: shared::mobs::Espece) {
        self.emaki_each(id, |c| match c {
            Crit::Kill(l) if l.is_empty() || l.contains(&kind) => Some(0),
            Crit::KillAll(l) => l.iter().position(|k| *k == kind),
            _ => None,
        });
        self.emaki_event(id, em::ev::KILL_ANY);
    }

    pub(crate) fn emaki_eat(&mut self, id: u32, item: shared::items::Id) {
        self.emaki_each(id, |c| match c {
            Crit::Eat(l) if l.is_empty() || l.contains(&item) => Some(0),
            Crit::EatAll(l) => l.iter().position(|k| *k == item),
            Crit::Diet => em::foods().iter().position(|k| *k == item),
            _ => None,
        });
    }

    /// Un element d'un ensemble (`Crit::Set`) : une robe de neko apprivoisee, un maki-e rare pose...
    pub(crate) fn emaki_set(&mut self, id: u32, set: u8, bit: usize) {
        self.emaki_each(id, |c| matches!(c, Crit::Set(k) if *k == set).then_some(bit));
    }

    /// La contree ou se tient le joueur (chaque seconde) : `adventuring_time` et `explore_nether`.
    pub(crate) fn emaki_region(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id).filter(|c| c.ready && !c.dead) else { return };
        let (x, y, z) = (c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32);
        let seed = self.world.graine();
        let (realm, bit) = match c.dim {
            shared::gen::SURFACE => {
                let (ground, _) = shared::gen::column_pays(seed, x, z);
                let pays = shared::gen::pays_at(seed, x, z);
                let bit = if y < ground - 8 { em::cavern_bit(shared::gen::cavern_at(seed, x, y, z, ground)) } else { None };
                match bit.or_else(|| em::surface_bit(pays)) {
                    Some(b) => (0, b),
                    None => return,
                }
            }
            shared::gen::ABYSS => (1, em::yomi_bit(shared::gen::yomi_biome(seed, x, z))),
            _ => return,
        };
        self.emaki_each(id, |c| matches!(c, Crit::Biomes(r) if *r == realm).then_some(bit));
    }

    pub(crate) fn emaki_breed(&mut self, id: u32, kind: shared::mobs::Espece) {
        self.emaki_each(id, |c| match c {
            Crit::Breed(l) if l.is_empty() || l.contains(&kind) => Some(0),
            Crit::BreedAll(l) => l.iter().position(|k| *k == kind),
            _ => None,
        });
    }

    pub(crate) fn emaki_tame(&mut self, id: u32, kind: shared::mobs::Espece) {
        self.emaki_each(id, |c| matches!(c, Crit::Tame(l) if l.is_empty() || l.contains(&kind)).then_some(0));
    }

    pub(crate) fn emaki_enter(&mut self, id: u32, dim: shared::terre::Terre) {
        self.emaki_each(id, |c| matches!(c, Crit::Enter(d) if *d == dim).then_some(0));
    }

    pub(crate) fn emaki_place(&mut self, id: u32, block: shared::items::Id) {
        self.emaki_each(id, |c| matches!(c, Crit::Place(l) if l.contains(&block)).then_some(0));
    }

    /// Ce que porte le joueur (sac, armure, main gauche, curseur) : les exploits « avoir ».
    pub(crate) fn emaki_inventory(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let mut held: Vec<shared::items::Id> = c.inv.iter().chain(c.armor.iter()).chain([&c.offhand, &c.cursor]).flatten().map(shared::portage::chose).collect();
        // Toute pierre a pioche compte pour `mine_stone`.
        if held.iter().any(|i| shared::craft::fits(shared::craft::ANY_STONE, *i)) {
            held.push(shared::craft::ANY_STONE);
        }
        for e in em::ALL {
            match e.crit {
                Crit::Have(l) if l.iter().any(|i| held.contains(i)) => {
                    self.emaki_tick(id, e.key, 0, 1);
                }
                Crit::HaveAll(l) => {
                    for (k, i) in l.iter().enumerate() {
                        if held.contains(i) {
                            self.emaki_tick(id, e.key, k, l.len());
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Chaque seconde, pour chaque joueur de cette dimension : la contree, les effets portes, les lieux (forteresses,
    /// cite celeste, dojo des epreuves, Chika-jingu), le yogan-gani promene dans la lave de la surface.
    pub(crate) fn emaki_second(&mut self, dim: shared::terre::Terre) {
        let ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim).map(|(id, _)| *id).collect();
        let seed = self.world.graine();
        for id in ids {
            self.emaki_region(id);
            self.emaki_effects(id);
            let Some(c) = self.clients.get(&id) else { continue };
            let p = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
            let ride = c.riding.and_then(|v| self.mobs.iter().find(|m| m.id == v)).map(|m| m.kind);
            let mut evs = Vec::new();
            match dim {
                shared::gen::ABYSS => {
                    if shared::toride::inside(seed, p) {
                        evs.push(em::ev::FIND_FORTRESS);
                    }
                    if shared::onigashima::inside(seed, p) {
                        evs.push(em::ev::FIND_BASTION);
                    }
                }
                shared::gen::ZENITH => {
                    let (cx, cz) = (p[0].div_euclid(16), p[2].div_euclid(16));
                    let city = (-4..=4).flat_map(|dz| (-4..=4).map(move |dx| (dx, dz))).filter_map(|(dx, dz)| shared::tenku::start(seed, cx + dx, cz + dz)).any(|o| {
                        let (dx, dz) = ((p[0] - o[0]) as f64, (p[2] - o[2]) as f64);
                        (dx * dx + dz * dz).sqrt() < 40.0 && p[1] >= o[1] - 4
                    });
                    if city {
                        evs.push(em::ev::FIND_END_CITY);
                    }
                }
                _ => {
                    use shared::structures as st;
                    if shared::kairo::inside(seed, p) {
                        evs.push(em::ev::FOLLOW_EYE);
                    }
                    for l in st::near_area(seed, p[0], p[2], p[0], p[2]) {
                        for piece in l.pieces.iter().filter(|q| q.covers(p[0], p[2]) && (p[1] - q.origin[1]).abs() < 24) {
                            if piece.t == st::P_JINGU {
                                evs.push(em::ev::FOLLOW_EYE);
                            } else if piece.t == st::P_DOJO || piece.t == st::P_DOJO4 {
                                evs.push(em::ev::TRIALS);
                            }
                        }
                    }
                    let in_lava = self.world.get(p).is_some_and(|(b, _)| b == shared::blocks::LAVA) || self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, _)| b == shared::blocks::LAVA);
                    if ride == Some(shared::mobs::YOGAN_GANI) && in_lava {
                        evs.push(em::ev::STRIDER_OVERWORLD);
                    }
                }
            }
            // L'oeil dans la tōmegane : la creature dans l'axe du regard (UsingItemTrigger, a 256 blocs au plus).
            let held = |c: &crate::Client| c.inv[c.sel].is_some_and(|s| s.id == shared::items::TOMEGANE) || c.offhand.is_some_and(|s| s.id == shared::items::TOMEGANE);
            if c.scoping && held(c) {
                let eye = glam::DVec3::new(c.pos[0], c.pos[1] + 1.62 * c.scale(), c.pos[2]);
                let look = glam::DVec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
                let seen = self.mobs.iter().filter_map(|m| {
                    let (w, h) = shared::mobs::size(m.kind);
                    let to = glam::DVec3::new(m.pos[0], m.pos[1] + h / 2.0, m.pos[2]) - eye;
                    let along = to.dot(look);
                    (along > 0.0 && along < 256.0 && (to - look * along).length() < w.max(h) / 2.0 + 0.3).then_some((along, m.kind, m.skin))
                });
                if let Some((_, kind, peau)) = seen.min_by(|a, b| a.0.total_cmp(&b.0)) {
                    use shared::mobs as k;
                    match kind {
                        k::MEJIRO | k::MEJIRO_FLYING => evs.push(em::ev::SPYGLASS_PARROT),
                        k::OKUBI | k::OKUBI_FIRE => evs.push(em::ev::SPYGLASS_GHAST),
                        k::WYRM => evs.push(em::ev::SPYGLASS_DRAGON),
                        _ if peau == shared::usa::betes::BIGFOOT => evs.push(em::ev::LONGUE_VUE_BIGFOOT),
                        _ => {}
                    }
                }
            }
            for e in evs {
                self.emaki_event(id, e);
            }
        }
    }

    /// Les effets portes : les exploits « porter ».
    pub(crate) fn emaki_effects(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let on: Vec<u8> = (0..shared::effects::COUNT).filter(|k| c.effects.has(*k)).collect();
        if on.is_empty() {
            return;
        }
        for e in em::ALL {
            match e.crit {
                Crit::Effect(l) if l.iter().any(|k| on.contains(k)) => self.emaki_tick(id, e.key, 0, 1),
                // Tous a la fois : on recompte depuis zero a chaque fois (Minecraft verifie l'ensemble porte).
                Crit::Effects(l) if l.iter().all(|k| on.contains(k)) => {
                    self.emaki_grant(id, e.key);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server};
    use shared::items::{self, Stack};
    use shared::proto::ServerMsg;

    fn player(srv: &mut Server, id: u32) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        c.name = "Aiko".into();
        c.account = [5; 16];
        srv.clients.insert(id, c);
        rx
    }

    /// Les derniers exploits a declencheur : la tōmegane sur un mejiro, l'envol au kazedama, le pas accroupi pres de
    /// Kuraoni.
    #[test]
    fn the_last_exploits_trigger() {
        let mut srv = Server::new(7, None);
        let _rx = player(&mut srv, 1);
        // Un mejiro a dix blocs droit devant (lacet 0 : vers +z), dans la tōmegane.
        srv.spawn_mob(shared::mobs::MEJIRO, glam::DVec3::new(0.5, 301.4, 10.5), 0.0, 6.0);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[c.sel] = Some(Stack::new(items::TOMEGANE, 1));
            c.scoping = false;
        }
        srv.emaki_second(0);
        assert!(!srv.clients[&1].emaki.has("adventure/spyglass_at_parrot"), "sans l'oeil dans la lentille, rien");
        srv.on_msg(1, shared::proto::ClientMsg::Scope(true));
        srv.emaki_second(0);
        assert!(srv.clients[&1].emaki.has("adventure/spyglass_at_parrot"));
        // Envole par une rafale a 291 : il retombe depuis 300, neuf blocs plus haut.
        srv.clients.get_mut(&1).unwrap().wind_floor = Some(291.0);
        srv.on_pos(1, [0.5, 299.9, 0.5], 0.0, 0.0, false);
        assert!(srv.clients[&1].emaki.has("adventure/who_needs_rockets"));
        // Accroupi, a pas de loup, a dix blocs de Kuraoni.
        srv.spawn_mob(shared::mobs::KURAONI, glam::DVec3::new(10.5, 300.0, 0.5), 0.0, 500.0);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.sneaking = true;
            c.on_ground = true;
            c.wind_floor = None;
        }
        for k in 1..=8 {
            srv.on_pos(1, [0.5, 300.0, 0.5 + k as f64 * 0.4], 0.0, 0.0, true);
        }
        assert!(srv.clients[&1].emaki.has("adventure/avoid_vibration"));
    }

    /// F5b : les exploits tombent (avoir, tuer toutes les sortes, manger de tout, un evenement), s'annoncent, paient
    /// leur experience, partent au client, se gardent et se relisent ; /exploit les donne et les retire.
    #[test]
    fn the_emaki_unrolls() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-emaki-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut srv = Server::new(7, Some(dir.clone()));
        let rx = player(&mut srv, 1);
        // Un etabli en poche : la racine de l'histoire, sans annonce.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(shared::blocks::CRAFT as shared::items::Id, 1));
        srv.emaki_inventory(1);
        assert!(srv.clients[&1].emaki.has("story/root"));
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Exploit { key } if key == "story/root")));
        assert!(!msgs.iter().any(|m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("exploit"))), "la racine ne s'annonce pas");
        // Un diamant : l'exploit tombe et s'annonce.
        srv.clients.get_mut(&1).unwrap().inv[1] = Some(Stack::new(items::DIAMOND, 1));
        srv.emaki_inventory(1);
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("Aiko a accompli l'exploit [Éclats de diamant]"))));
        // Les monstres un a un : l'epreuve attend la derniere sorte, puis paie ses 100 points.
        let all = shared::emaki::list::MONSTERS;
        for k in &all[..all.len() - 1] {
            srv.emaki_kill(1, *k);
        }
        assert!(srv.clients[&1].emaki.has("adventure/kill_a_mob"));
        assert!(!srv.clients[&1].emaki.has("adventure/kill_all_mobs"));
        let xp = srv.clients[&1].xp;
        srv.emaki_kill(1, all[all.len() - 1]);
        assert!(srv.clients[&1].emaki.has("adventure/kill_all_mobs"));
        assert_eq!(srv.clients[&1].xp, xp + 100);
        // Un evenement : dormir.
        srv.emaki_event(1, shared::emaki::ev::SLEEP);
        assert!(srv.clients[&1].emaki.has("adventure/sleep_in_bed"));
        // Manger une partie des nourritures : coche, garde, relu.
        let foods = shared::emaki::foods();
        srv.emaki_eat(1, foods[0]);
        srv.emaki_eat(1, foods[1]);
        assert!(srv.clients[&1].emaki.has("husbandry/root"));
        assert_eq!(srv.clients[&1].emaki.bits["husbandry/balanced_diet"].count_ones(), 2);
        srv.save_emaki(1);
        srv.clients.get_mut(&1).unwrap().emaki = Default::default();
        srv.load_emaki(1);
        assert!(srv.clients[&1].emaki.has("adventure/kill_all_mobs"));
        assert_eq!(srv.clients[&1].emaki.bits["husbandry/balanced_diet"].count_ones(), 2);
        // Le client le demande : il part.
        rx.try_iter().for_each(drop);
        srv.send_emaki(1);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Emaki { progress } if progress.has("story/mine_diamond"))));
        // /exploit : tout le rouleau de Yomi, puis on retire le diamant.
        srv.rules.cheats = true;
        srv.chat(1, "/exploit donner @s nether".into());
        assert!(srv.clients[&1].emaki.has("nether/all_effects"));
        srv.chat(1, "/exploit retirer @s story/mine_diamond".into());
        assert!(!srv.clients[&1].emaki.has("story/mine_diamond"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
