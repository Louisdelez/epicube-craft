//! G20 : la barre de repérage, `/repere` (/waypoint) et `/attribut` (/attribute) sur le serveur ; les règles sont dans
//! `shared::repere` et `shared::zokusei`.
//! - toutes les 5 ticks, chaque joueur reçoit les points de passage qu'il voit (ServerWaypointManager) ;
//! - `/repere liste` : les points de passage du monde ; `/repere modifier <cible> couleur <nom>|hex <RRGGBB>|reinit`,
//!   `style definir <rond|noeud>|reinit` ;
//! - `/attribut <cible> <attribut> lire [échelle]`, `base lire|definir <v>|reinit`, `modificateur ajouter <nom> <v>
//!   <ajouter|multiplier_la_base|multiplier_le_total>`, `modificateur retirer <nom>`, `modificateur valeur lire <nom>`.
use crate::ordres::Ent;
use crate::Server;
use shared::commands as cmd;
use shared::proto::ServerMsg;
use shared::repere::{self as rp, Icon, Waypoint};
use shared::zokusei::{self as zk, Attrs, Modifier};

/// Un nombre comme Minecraft l'écrit dans ses messages : sans décimales inutiles.
fn num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.5}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Le modificateur passager d'un joueur accroupi, et celui de l'invisibilité, sur la portée d'émission.
const CROUCH: &str = "minecraft:waypoint_transmit_range_crouch";
const HIDE: &str = "minecraft:effect.waypoint_transmit_range_hide";
const HEAD_HIDE: &str = "minecraft:waypoint_transmit_range_hide";

impl Server {
    /// La base de l'espèce d'une entité pour l'attribut `a`.
    pub(crate) fn native_attr(&self, e: Ent, a: usize) -> f64 {
        match e {
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map_or(zk::DEFS[a].default, |m| if a == zk::MAX_HEALTH { m.species_hp() } else if a == zk::KNOCKBACK_RESISTANCE { 1.0 - crate::mobs::higuma::knock_taken(m.kind) } else if a == zk::SPAWN_REINFORCEMENTS { m.horde.reinforce } else { zk::mob_base(m.kind, a) }),
            _ => zk::player_base(a),
        }
    }

    pub(crate) fn attrs_of(&self, e: Ent) -> Option<&Attrs> {
        match e {
            Ent::Player(id) => self.clients.get(&id).map(|c| &c.attrs),
            Ent::Mob(id) => self.mobs.iter().find(|m| m.id == id).map(|m| &m.attrs),
            Ent::Drop(_) => None,
        }
    }

    fn attrs_mut(&mut self, e: Ent) -> Option<&mut Attrs> {
        match e {
            Ent::Player(id) => self.clients.get_mut(&id).map(|c| &mut c.attrs),
            Ent::Mob(id) => self.mobs.iter_mut().find(|m| m.id == id).map(|m| &mut m.attrs),
            Ent::Drop(_) => None,
        }
    }

    /// La valeur d'un attribut d'une entité (celle de son espèce sans écart).
    pub(crate) fn attr(&self, e: Ent, a: usize) -> f64 {
        let native = self.native_attr(e, a);
        self.attrs_of(e).map_or(native, |x| x.value(a, native))
    }

    /// Les attributs d'une entité ont changé : sa vie suit son maximum, les clients apprennent ses valeurs.
    pub(crate) fn attrs_changed(&mut self, e: Ent) {
        let list: Vec<(u8, f64)> = (0..zk::DEFS.len()).filter(|a| self.attrs_of(e).is_some_and(|x| x.touches(*a))).map(|a| (a as u8, self.attr(e, a))).collect();
        match e {
            Ent::Player(id) => {
                let max = self.player_max_hp(id);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.hp = c.hp.min(max);
                    c.stats_dirty = true;
                }
                self.broadcast(ServerMsg::Attributes { id, mob: false, list }, None);
            }
            Ent::Mob(id) => {
                let max = self.attr(e, zk::MAX_HEALTH);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.hp = m.hp.min(max);
                }
                self.broadcast(ServerMsg::Attributes { id, mob: true, list }, None);
            }
            Ent::Drop(_) => {}
        }
    }

    /// La vie maximale d'un joueur : son attribut, plus 4 par niveau de vie renforcée.
    pub(crate) fn player_max_hp(&self, id: u32) -> f64 {
        let Some(c) = self.clients.get(&id) else { return 20.0 };
        c.attrs.value(zk::MAX_HEALTH, 20.0) + c.effects.max_hp() - 20.0
    }

    /// Ce que chaque joueur doit savoir des attributs des autres en arrivant.
    pub(crate) fn attrs_msgs(&self) -> Vec<ServerMsg> {
        let players = self.clients.keys().map(|id| Ent::Player(*id));
        let mobs = self.mobs.iter().map(|m| Ent::Mob(m.id));
        players
            .chain(mobs)
            .filter(|e| self.attrs_of(*e).is_some_and(|x| !x.is_empty()))
            .map(|e| {
                let list = (0..zk::DEFS.len()).filter(|a| self.attrs_of(e).is_some_and(|x| x.touches(*a))).map(|a| (a as u8, self.attr(e, a))).collect();
                match e {
                    Ent::Mob(id) => ServerMsg::Attributes { id, mob: true, list },
                    Ent::Player(id) | Ent::Drop(id) => ServerMsg::Attributes { id, mob: false, list },
                }
            })
            .collect()
    }

    /// La portée d'émission d'un joueur, avec ce qui le cache : accroupi, invisible, une tête ou une kabocha sculptée
    /// sur la tête (Waypoint.addHideAttribute) ; un spectateur n'émet pas.
    fn transmit_of(&self, id: u32) -> f64 {
        let Some(c) = self.clients.get(&id) else { return 0.0 };
        if c.mode == shared::rules::SPECTATOR || c.dead || !c.ready {
            return 0.0;
        }
        let mut a = c.attrs.clone();
        let hide = |a: &mut Attrs, id: &str| a.put(zk::WAYPOINT_TRANSMIT_RANGE, Modifier { id: id.to_string(), amount: -1.0, op: zk::ADD_MULTIPLIED_TOTAL });
        if c.sneaking {
            hide(&mut a, CROUCH);
        }
        if c.effects.has(shared::effects::INVISIBILITY) {
            hide(&mut a, HIDE);
        }
        let head = c.armor[shared::items::HEAD as usize].map(|st| st.id as shared::blocks::B);
        if head.is_some_and(|b| shared::dokuro::is(b) || b == shared::blocks::CARVED_KABOCHA) {
            hide(&mut a, HEAD_HIDE);
        }
        a.value(zk::WAYPOINT_TRANSMIT_RANGE, zk::player_base(zk::WAYPOINT_TRANSMIT_RANGE))
    }

    /// La couleur d'un point de passage : la sienne, sinon celle de son équipe, sinon celle de son nom.
    fn waypoint_color(&self, icon: &Icon, name: &str) -> u32 {
        icon.color.or_else(|| self.team_of(name).and_then(|t| self.ordres.teams.get(&t)).and_then(|t| rp::team_rgb(&t.color))).unwrap_or_else(|| rp::color_of(name))
    }

    /// Les points de passage que voit le joueur `id`.
    pub(crate) fn waypoints_for(&self, id: u32) -> Vec<Waypoint> {
        let Some(me) = self.clients.get(&id) else { return Vec::new() };
        if !self.game.on(shared::gamerules::LOCATOR_BAR) || !me.ready {
            return Vec::new();
        }
        let receive = me.attrs.value(zk::WAYPOINT_RECEIVE_RANGE, zk::player_base(zk::WAYPOINT_RECEIVE_RANGE));
        if receive <= 0.0 {
            return Vec::new();
        }
        let at = glam::DVec3::from(me.pos);
        let spectator = me.mode == shared::rules::SPECTATOR;
        let mut out = Vec::new();
        for (other, c) in self.clients.iter().filter(|(o, c)| **o != id && c.dim == me.dim) {
            let send = self.transmit_of(*other);
            let d = glam::DVec3::from(c.pos).distance(at);
            // Un spectateur voit tout ; les autres, a moins de min(emission, reception), sauf ce qu'ils chevauchent.
            let seen = send > 0.0 && (spectator || (d < send.min(receive) && me.riding != Some(*other)));
            if seen {
                out.push(Waypoint { id: *other, mob: false, pos: [c.pos[0] as f32, c.pos[1] as f32, c.pos[2] as f32], color: self.waypoint_color(&c.icon, &c.name), style: c.icon.style });
            }
        }
        if me.dim == self.dim {
            for m in self.mobs.iter().filter(|m| m.hp > 0.0 && !m.dead && m.attrs.touches(zk::WAYPOINT_TRANSMIT_RANGE)) {
                let mut a = m.attrs.clone();
                if m.fx.has(shared::effects::INVISIBILITY) {
                    a.put(zk::WAYPOINT_TRANSMIT_RANGE, Modifier { id: HIDE.into(), amount: -1.0, op: zk::ADD_MULTIPLIED_TOTAL });
                }
                let send = a.value(zk::WAYPOINT_TRANSMIT_RANGE, 0.0);
                let d = m.pos.distance(at);
                if send > 0.0 && (spectator || d < send.min(receive)) {
                    let name = m.name.clone().unwrap_or_else(|| format!("{}{}", cmd::mob_word(m.kind), m.id));
                    out.push(Waypoint { id: m.id, mob: true, pos: [m.pos.x as f32, m.pos.y as f32, m.pos.z as f32], color: self.waypoint_color(&m.icon, &name), style: m.icon.style });
                }
            }
        }
        out
    }

    /// Toutes les 5 ticks : à chacun ses points de passage (rien de plus si sa barre était déjà vide).
    pub(crate) fn send_waypoints(&mut self) {
        if self.tick % 5 != 0 {
            return;
        }
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            let list = self.waypoints_for(id);
            let Some(c) = self.clients.get_mut(&id) else { continue };
            if list.is_empty() && !c.waypoints_shown {
                continue;
            }
            c.waypoints_shown = !list.is_empty();
            c.send(ServerMsg::Waypoints { list });
        }
    }

    /// /repere : la liste des points de passage, ou la couleur et le style de l'un d'eux.
    pub(crate) fn cmd_waypoint(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        const USAGE: &str = "/repere liste | /repere modifier <cible> couleur <nom>|hex <RRGGBB>|reinit | /repere modifier <cible> style definir <rond|noeud>|reinit";
        let w = |k: usize| args.get(k).map(|x| cmd::plain(shared::selecteur::bare(x))).unwrap_or_default();
        match w(0).as_str() {
            "liste" | "list" => {
                let dim = self.clients.get(&id).map_or(self.dim, |c| c.dim);
                let mut names: Vec<String> = self.clients.iter().filter(|(o, c)| c.dim == dim && self.transmit_of(**o) > 0.0).map(|(_, c)| c.name.clone()).collect();
                if dim == self.dim {
                    names.extend(self.mobs.iter().filter(|m| m.hp > 0.0 && m.attrs.value(zk::WAYPOINT_TRANSMIT_RANGE, 0.0) > 0.0).map(|m| self.ent_name(Ent::Mob(m.id))));
                }
                let world = match dim {
                    0 => "la Surface",
                    1 => "Yomi",
                    2 => "Takamagahara",
                    _ => "ce monde",
                };
                if names.is_empty() {
                    Ok(format!("Aucun point de passage dans {world}"))
                } else {
                    Ok(format!("{} point(s) de passage dans {world} : {}", names.len(), names.join(", ")))
                }
            }
            "modifier" | "modify" => {
                let targets = self.entities(id, args.get(1).copied())?;
                let [e] = targets[..] else { return Err("Il faut une seule entité".into()) };
                if matches!(e, Ent::Drop(_)) {
                    return Err(format!("{} n'est pas un point de passage", self.ent_name(e)));
                }
                let (what, how) = (w(2), w(3));
                let msg = match (what.as_str(), how.as_str()) {
                    ("couleur" | "color", "reinit" | "reset") => {
                        self.icon_mut(e).color = None;
                        "Couleur du point de passage remise".to_string()
                    }
                    ("couleur" | "color", "hex") => {
                        let hex = w(4);
                        let c = u32::from_str_radix(hex.trim_start_matches('#'), 16).ok().filter(|_| hex.trim_start_matches('#').len() == 6).ok_or_else(|| format!("Couleur inconnue : {hex}"))?;
                        self.icon_mut(e).color = Some(c);
                        format!("Couleur du point de passage : #{c:06X}")
                    }
                    ("couleur" | "color", name) => {
                        let c = rp::named_rgb(name).ok_or_else(|| format!("Couleur inconnue : {name}"))?;
                        self.icon_mut(e).color = Some(c);
                        format!("Couleur du point de passage : {name}")
                    }
                    ("style", "reinit" | "reset") => {
                        self.icon_mut(e).style = 0;
                        "Style du point de passage remis".to_string()
                    }
                    ("style", "definir" | "set") => {
                        let s = w(4);
                        self.icon_mut(e).style = rp::style_of(&s).ok_or_else(|| format!("Style inconnu : {s}"))?;
                        "Style du point de passage changé".to_string()
                    }
                    _ => return Err(USAGE.into()),
                };
                Ok(msg)
            }
            _ => Err(USAGE.into()),
        }
    }

    fn icon_mut(&mut self, e: Ent) -> &mut Icon {
        match e {
            Ent::Player(id) => &mut self.clients.get_mut(&id).expect("joueur").icon,
            Ent::Mob(id) | Ent::Drop(id) => &mut self.mobs.iter_mut().find(|m| m.id == id).expect("creature").icon,
        }
    }

    /// /attribut : lire ou changer un attribut d'une entité.
    pub(crate) fn cmd_attribute(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        const USAGE: &str = "/attribut <cible> <attribut> lire [echelle] | base lire|definir <v>|reinit | modificateur ajouter <nom> <v> <ajouter|multiplier_la_base|multiplier_le_total> | modificateur retirer <nom> | modificateur valeur lire <nom>";
        let targets = self.entities(id, args.first().copied())?;
        let [e] = targets[..] else { return Err("Il faut une seule entité".into()) };
        let who = self.ent_name(e);
        if matches!(e, Ent::Drop(_)) {
            return Err(format!("{who} n'est pas un être vivant"));
        }
        let word = args.get(1).ok_or(USAGE)?;
        let a = zk::find(word).ok_or_else(|| format!("Attribut inconnu : {word}"))?;
        if !zk::has(matches!(e, Ent::Player(_)), a) {
            return Err(format!("{who} n'a pas l'attribut {}", zk::DEFS[a].fr));
        }
        let name = zk::DEFS[a].fr;
        let w = |k: usize| args.get(k).map(|x| cmd::plain(x)).unwrap_or_default();
        let number = |k: usize| -> Result<f64, String> { args.get(k).and_then(|x| x.parse::<f64>().ok()).ok_or_else(|| USAGE.to_string()) };
        let native = self.native_attr(e, a);
        let msg = match (w(2).as_str(), w(3).as_str()) {
            ("lire" | "get", _) => format!("{name} de {who} : {}", num(self.attr(e, a) * args.get(3).and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0))),
            ("base", "lire" | "get") => {
                let base = self.attrs_of(e).map_or(native, |x| x.base(a, native));
                format!("Base de {name} de {who} : {}", num(base * args.get(4).and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0)))
            }
            ("base", "definir" | "set") => {
                let v = number(4)?;
                self.attrs_mut(e).ok_or(USAGE)?.set_base(a, v);
                self.attrs_changed(e);
                format!("Base de {name} de {who} : {}", num(v))
            }
            ("base", "reinit" | "reset") => {
                self.attrs_mut(e).ok_or(USAGE)?.reset_base(a);
                self.attrs_changed(e);
                format!("Base de {name} de {who} remise à {}", num(native))
            }
            ("modificateur" | "modifier", "ajouter" | "add") => {
                let mid = zk::modifier_id(args.get(4).ok_or(USAGE)?);
                let amount = number(5)?;
                let op_word = w(6);
                let op = zk::OPS.iter().position(|o| *o == op_word).or_else(|| zk::OPS_FR.iter().position(|o| *o == op_word)).ok_or_else(|| format!("Opération inconnue : {op_word}"))? as u8;
                if !self.attrs_mut(e).ok_or(USAGE)?.add(a, Modifier { id: mid.clone(), amount, op }) {
                    return Err(format!("{who} a déjà le modificateur {mid} sur {name}"));
                }
                self.attrs_changed(e);
                format!("Modificateur {mid} ajouté à {name} de {who}")
            }
            ("modificateur" | "modifier", "retirer" | "remove") => {
                let mid = zk::modifier_id(args.get(4).ok_or(USAGE)?);
                if !self.attrs_mut(e).ok_or(USAGE)?.remove(a, &mid) {
                    return Err(format!("{who} n'a pas de modificateur {mid} sur {name}"));
                }
                self.attrs_changed(e);
                format!("Modificateur {mid} retiré de {name} de {who}")
            }
            ("modificateur" | "modifier", "valeur" | "value") => {
                let mid = zk::modifier_id(args.get(5).ok_or(USAGE)?);
                let m = self.attrs_of(e).and_then(|x| x.modifiers(a).iter().find(|m| m.id == mid).cloned()).ok_or_else(|| format!("{who} n'a pas de modificateur {mid} sur {name}"))?;
                format!("Modificateur {mid} de {name} de {who} : {}", num(m.amount * args.get(6).and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0)))
            }
            _ => return Err(USAGE.into()),
        };
        Ok(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(srv: &mut Server, id: u32, name: &str, pos: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, pos);
        c.ready = true;
        c.name = name.into();
        srv.clients.insert(id, c);
    }

    /// La barre de repérage : un joueur voit l'autre, plus s'il s'accroupit, se cache sous une kabocha, ou si la règle
    /// est coupée ; /repere change sa couleur ; /attribut change ce qu'il émet.
    #[test]
    fn the_locator_bar_and_its_commands() {
        let mut srv = Server::new(53, None);
        player(&mut srv, 1, "Ren", [0.5, 80.0, 0.5]);
        player(&mut srv, 2, "Aki", [40.5, 80.0, 0.5]);
        let list = srv.waypoints_for(1);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id, list[0].color), (2, rp::color_of("Aki")));
        srv.clients.get_mut(&2).unwrap().sneaking = true;
        assert!(srv.waypoints_for(1).is_empty(), "accroupi, il n'emet plus");
        srv.clients.get_mut(&2).unwrap().sneaking = false;
        srv.clients.get_mut(&2).unwrap().armor[shared::items::HEAD as usize] = Some(shared::items::Stack::new(shared::blocks::CARVED_KABOCHA as shared::items::Id, 1));
        assert!(srv.waypoints_for(1).is_empty(), "sous une kabocha, non plus");
        srv.clients.get_mut(&2).unwrap().armor[shared::items::HEAD as usize] = None;
        srv.cmd_waypoint(1, &["modifier", "Aki", "couleur", "hex", "12AB34"]).unwrap();
        assert_eq!(srv.waypoints_for(1)[0].color, 0x12_AB34);
        srv.cmd_waypoint(1, &["modifier", "Aki", "style", "definir", "noeud"]).unwrap();
        assert_eq!(srv.waypoints_for(1)[0].style, 1);
        assert!(srv.cmd_waypoint(1, &["liste"]).unwrap().contains("Aki"));
        // Une portee d'emission de 30 blocs : il est a 40.
        srv.cmd_attribute(1, &["Aki", "minecraft:waypoint_transmit_range", "base", "definir", "30"]).unwrap();
        assert!(srv.waypoints_for(1).is_empty());
        srv.cmd_attribute(1, &["Aki", "waypoint_transmit_range", "base", "reinit"]).unwrap();
        srv.game.set(shared::gamerules::LOCATOR_BAR, "false").unwrap();
        assert!(srv.waypoints_for(1).is_empty(), "la regle coupee, plus de barre");
    }

    /// /attribut : lire, la base, les modificateurs ; la vie maximale suit.
    #[test]
    fn the_attribute_command() {
        let mut srv = Server::new(59, None);
        player(&mut srv, 1, "Ren", [0.5, 80.0, 0.5]);
        assert_eq!(srv.cmd_attribute(1, &["@s", "minecraft:max_health", "get"]).unwrap(), "vie_max de Ren : 20");
        srv.cmd_attribute(1, &["@s", "max_health", "modifier", "add", "bonus", "10", "add_value"]).unwrap();
        assert!(srv.cmd_attribute(1, &["@s", "max_health", "modifier", "add", "bonus", "10", "add_value"]).is_err());
        assert_eq!(srv.player_max_hp(1), 30.0);
        assert_eq!(srv.cmd_attribute(1, &["@s", "max_health", "modifier", "value", "get", "minecraft:bonus"]).unwrap(), "Modificateur minecraft:bonus de vie_max de Ren : 10");
        srv.cmd_attribute(1, &["@s", "max_health", "modificateur", "retirer", "bonus"]).unwrap();
        srv.clients.get_mut(&1).unwrap().hp = 20.0;
        srv.cmd_attribute(1, &["@s", "vie_max", "base", "definir", "8"]).unwrap();
        assert_eq!(srv.clients[&1].hp, 8.0, "la vie suit son maximum");
        assert!(srv.cmd_attribute(1, &["@s", "follow_range", "get"]).is_err(), "un joueur n'a pas de portee de suivi");
        assert!(srv.cmd_attribute(1, &["@s", "rien", "get"]).is_err());
        // G27 : la taille grandit les yeux et le corps du joueur.
        srv.cmd_attribute(1, &["@s", "scale", "base", "set", "2"]).unwrap();
        let c = &srv.clients[&1];
        assert!((c.eye().y - (80.0 + 3.24)).abs() < 1e-9 && (c.h() - 3.6).abs() < 1e-9 && (c.hw() - 0.6).abs() < 1e-9);
        assert_eq!(srv.ent_eye(crate::ordres::Ent::Player(1)), 3.24);
        srv.cmd_attribute(1, &["@s", "scale", "base", "set", "100"]).unwrap();
        assert_eq!(srv.clients[&1].scale(), 16.0, "16 fois au plus, comme Minecraft");
    }
}
