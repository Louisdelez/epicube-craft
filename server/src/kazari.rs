//! G17 : les entités techniques sur le serveur (les règles dans `shared::kazari`) :
//! - elles ne vivent pas : pas de pas, de chute, de coup, d'explosion ni de départ (voir `mobs`, la boucle des
//!   créatures) ; seuls /tuer et /donnees les changent ;
//! - le sawari retient qui le frappe et qui le touche (Interaction.skipAttackInteraction, interact), sans dégâts ;
//! - ce qu'un kazari montre part vers les clients à leur arrivée et à chaque changement ; le shirushi ne part pas.
use crate::Server;
use shared::kazari::{self as kz, Data};
use shared::proto::ServerMsg;

impl Server {
    /// G23 : la vitrine des kazari de texte (EPICUBE_DEMO=kazari) : un texte fixe tourné vers le joueur, un autre
    /// face à la caméra, avec ombre et sans fond, un troisième tourné et grandi, aligné à gauche sur un fond rouge,
    /// et un dernier derrière un mur, qu'on voit à travers.
    pub(crate) fn demo_kazari(&mut self) {
        use shared::blocks;
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -7..=7 {
            for dz in -2..=8 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::PLANKS, 0);
                for y in 0..5 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
            }
        }
        for dx in 3..=7 {
            for y in 0..4 {
                self.world.set([o[0] + dx, o[1] + y, o[2] + 6], blocks::STONE, 0);
            }
        }
        let shows: [(f64, f64, Data); 4] = [
            (0.5, 1.0, Data { text: "Bienvenue à Edo\nLe marché ouvre à l'aube".into(), ..Data::default() }),
            (0.0, 2.6, Data { text: "Kazari face à soi".into(), billboard: kz::CENTER, shadow: true, background: 0, scale: [1.5; 3], ..Data::default() }),
            (4.5, 0.5, Data { text: "un deux trois quatre cinq six".into(), line_width: 60, align: 1, background: 0xC080_2020, left_rotation: [0.0, 0.3826834, 0.0, 0.9238795], scale: [2.0; 3], ..Data::default() }),
            (-5.0, 1.0, Data { text: "Vu à travers le mur".into(), see_through: true, shadow: true, background: 0x8000_0040, left_rotation: [0.0, 0.0, 0.0, 1.0], ..Data::default() }),
        ];
        for (k, (dx, y, d)) in shows.into_iter().enumerate() {
            let at = glam::DVec3::new(o[0] as f64 + 0.5 - dx, o[1] as f64 + y, o[2] as f64 + if k == 3 { 8.0 } else { 5.5 });
            let id = self.next_drop;
            self.spawn_mob(kz::KAZARI_MOJI, at, 1.0, shared::mobs::max_hp(kz::KAZARI_MOJI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                // Tourné vers le nord, face au joueur.
                m.yaw = std::f64::consts::PI;
                m.kazari = Some(Box::new(d));
            }
        }
        self.time = 6000.0 / 24000.0;
    }

    /// Le message de ce qu'une entité technique montre (rien pour le shirushi, que les joueurs ne voient pas).
    pub(crate) fn kazari_msg(m: &crate::mobs::Mob) -> Option<ServerMsg> {
        (kz::carries(m.kind) && m.kind != kz::SHIRUSHI).then(|| ServerMsg::Kazari { id: m.id, data: m.kazari.as_deref().cloned().unwrap_or_default().encode() })
    }

    /// Envoie à tous ce que montre cette entité.
    pub(crate) fn kazari_send(&self, mob: u32) {
        if let Some(msg) = self.mobs.iter().find(|m| m.id == mob).and_then(Self::kazari_msg) {
            self.broadcast(msg, None);
        }
    }

    /// Un coup (`attack`) ou un clic droit sur une entité technique : le sawari le retient, les autres l'ignorent.
    /// Vrai si l'entité est technique (le coup s'arrête là).
    pub(crate) fn kazari_touch(&mut self, id: u32, mob: u32, attack: bool) -> bool {
        // G105 : les entités accrochées se frappent et se touchent (voir `kakeru`).
        if self.mobs.iter().any(|m| m.id == mob && shared::kakeru::is(m.kind)) {
            if attack {
                self.hang_hit(id, mob);
            } else {
                self.hang_use(id, mob);
            }
            return true;
        }
        let Some(name) = self.clients.get(&id).map(|c| c.name.clone()) else { return false };
        let tick = self.tick;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && kz::is(m.kind)) else { return false };
        if m.kind == kz::SAWARI {
            let d = m.kazari.get_or_insert_with(Default::default);
            let at = Some((name, tick));
            if attack {
                d.attack = at;
            } else {
                d.interaction = at;
                if d.response {
                    self.act(id, shared::proto::act::SWING);
                }
            }
        }
        true
    }

    /// Les données d'une entité technique, pour /donnees.
    pub(crate) fn kazari_read(m: &crate::mobs::Mob, v: &mut serde_json::Value) {
        if kz::carries(m.kind) {
            m.kazari.as_deref().cloned().unwrap_or_default().write(m.kind, v);
        }
        // G19 : ce que fait naitre le noroi-guruma.
        if m.kind == shared::mobs::NOROI_GURUMA && m.pet.variant != 0 {
            v["SpawnData"] = serde_json::json!({"entity": {"id": shared::commands::mob_word(m.pet.variant as shared::mobs::Espece)}});
        }
    }

    /// Écrit des données sur une entité technique, puis dit aux clients ce qu'elle montre.
    pub(crate) fn kazari_write(&mut self, mob: u32, v: &serde_json::Value) -> Result<(), String> {
        if let Some(w) = v.pointer("/SpawnData/entity/id").and_then(|x| x.as_str()) {
            let kind = shared::commands::mob_from(shared::selecteur::bare(w)).ok_or_else(|| format!("Créature inconnue : {w}"))?;
            let kind = u8::try_from(kind).map_err(|_| format!("Un noroi-guruma ne peut pas faire naître {w}"))?;
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.kind == shared::mobs::NOROI_GURUMA) {
                m.pet.variant = kind;
            }
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && kz::carries(m.kind)) else { return Ok(()) };
        let mut d: Data = m.kazari.as_deref().cloned().unwrap_or_default();
        d.apply(v)?;
        m.kazari = Some(Box::new(d));
        self.kazari_send(mob);
        // G105 : une entité accrochée suit sa case, son sens et son objet.
        self.hang_written(mob, v.get("Item").is_some());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Client;
    use shared::blocks::{AIR, STONE};
    use shared::proto::ClientMsg;
    use std::sync::mpsc;

    #[test]
    fn technical_entities_stay_still_and_remember_who_touched_them() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.rules.cheats = true;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 8.5]);
        cl.ready = true;
        cl.name = "Hana".into();
        cl.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, cl);
        let run = |srv: &mut Server, line: &str| srv.command(1, "Hana", line);
        run(&mut srv, "invoquer sawari 10.5 301 8.5 {width:2f,height:3f,response:1b}").unwrap();
        let saw = srv.mobs.iter().find(|m| m.kind == kz::SAWARI).map(|m| (m.id, m.pos)).expect("le sawari apparaît");
        run(&mut srv, r#"invoquer text_display 8.5 303 8.5 {text:'{"text":"Edo"}',billboard:"center"}"#).unwrap();
        run(&mut srv, "invoquer marker 8.5 330 8.5 {data:{tour:1}}").unwrap();
        let moji = srv.mobs.iter().find(|m| m.kind == kz::KAZARI_MOJI).expect("le texte apparaît");
        assert_eq!(moji.kazari.as_ref().unwrap().text, "Edo");
        let marker = srv.mobs.iter().find(|m| m.kind == kz::SHIRUSHI).map(|m| m.pos).expect("le repère apparaît");
        // Ils ne tombent pas, même en l'air, et rien ne les blesse.
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.kind == kz::SHIRUSHI).unwrap().pos, marker);
        srv.explode(saw.1, 4.0);
        srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.on_msg(1, ClientMsg::Attack { id: saw.0, sprint: false });
        srv.on_msg(1, ClientMsg::Interact { id: saw.0 });
        srv.tick_mobs();
        let m = srv.mobs.iter().find(|m| m.id == saw.0).expect("le sawari reste");
        assert_eq!(m.pos, saw.1);
        let d = m.kazari.as_ref().unwrap();
        assert_eq!((d.width, d.height, d.response), (2.0, 3.0, true));
        assert_eq!(d.attack.as_ref().map(|a| a.0.as_str()), Some("Hana"));
        assert_eq!(d.interaction.as_ref().map(|a| a.0.as_str()), Some("Hana"));
        // /donnees les lit et les change ; les nouveaux venus reçoivent ce qu'ils montrent, pas le repère.
        run(&mut srv, r#"donnees fusionner entite @e[type=text_display,limit=1] {text:"Kyo"}"#).unwrap();
        assert_eq!(srv.mobs.iter().find(|m| m.kind == kz::KAZARI_MOJI).unwrap().kazari.as_ref().unwrap().text, "Kyo");
        let got = run(&mut srv, "donnees lire entite @e[type=sawari,limit=1] attack.player").unwrap();
        assert!(got.contains("Hana"), "{got}");
        let msgs = srv.mob_msgs();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Kazari { data, .. } if data.contains("Kyo"))));
        assert_eq!(msgs.iter().filter(|m| matches!(m, ServerMsg::Kazari { .. })).count(), 2);
        // Ils se gardent avec le monde.
        let saves = srv.mob_saves();
        assert!(saves.iter().any(|s| s.kind == kz::SHIRUSHI && s.owner.as_deref().is_some_and(|o| o.contains("tour"))));
    }
}
