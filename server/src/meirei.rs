//! G17 : les blocs de commande et le shirabe-bō côté serveur (les règles dans `shared::meirei`) :
//! - l'écran (créatif, et qui peut lancer les commandes), le ki qui arrive, le tick prévu, la chaîne ;
//! - la commande part du milieu du bloc, sans joueur (`ordres::Source`), et passe même sans triche ;
//! - le shirabe-bō : clic gauche, la propriété suivante ; clic droit, la valeur suivante (Maj : à rebours).
use super::*;
use crate::ordres::Source;
use shared::gamerules as gr;
use shared::meirei::{self as mr, Data};
use shared::proto::{chat, titles};

/// L'heure du jour (UTC) d'une réponse gardée : « [12:34:56] ».
fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) % 86400;
    format!("[{:02}:{:02}:{:02}]", secs / 3600, secs / 60 % 60, secs % 60)
}

impl Server {
    pub(crate) fn meirei_data(&self, p: [i32; 3]) -> Data {
        Data::decode(self.world.text(p).unwrap_or(""))
    }

    fn meirei_store(&mut self, p: [i32; 3], d: &Data) {
        self.world.set_text(p, &d.encode());
    }

    /// Qui les pose, les ouvre et les casse : un créatif qui peut lancer les commandes (GameMasterBlockItem,
    /// canUseGameMasterBlocks).
    pub(crate) fn meirei_allowed(&self, id: u32) -> bool {
        self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) && self.may_run(id, "meirei")
    }

    /// Un clic droit sur un bloc de commande : son écran.
    pub(crate) fn meirei_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        if !self.meirei_allowed(id) {
            return false;
        }
        let Some((b, m)) = self.world.get(pos).filter(|(b, _)| mr::is(*b)) else { return false };
        let data = self.meirei_data(pos).encode();
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::EditMeirei { pos: Some(pos), cart: None, data, mode: mr::mode(b), cond: mr::conditional(m) });
        }
        true
    }

    /// Ce que l'écran renvoie : le mode (qui change le bloc), conditionnel, toujours actif, suivre la réponse, la
    /// commande.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn meirei_msg(&mut self, id: u32, pos: Option<[i32; 3]>, cart: Option<u32>, mode: u8, cond: bool, auto: bool, track: bool, command: &str) {
        if !self.meirei_allowed(id) {
            return;
        }
        let command: String = command.chars().filter(|c| !c.is_control()).take(mr::MAX_LEN).collect();
        if let Some(cart) = cart {
            self.guruma_edit(cart, &command, track);
            return;
        }
        let Some(pos) = pos else { return };
        let Some((b, m)) = self.world.get(pos).filter(|(b, _)| mr::is(*b)) else { return };
        let mut d = self.meirei_data(pos);
        let was_auto = d.auto;
        d.command = command;
        d.track = track;
        if !track {
            d.last.clear();
        }
        d.auto = auto;
        let nb = mr::block(mode);
        let nm = (m & !mr::CONDITIONAL) | if cond { mr::CONDITIONAL } else { 0 };
        if (nb, nm) != (b, m) {
            self.world.set(pos, nb, nm);
        }
        self.meirei_store(pos, &d);
        // Devenu toujours actif, un bloc qui n'est pas une chaîne agit au tick suivant (CommandBlockEntity.setAutomatic).
        if auto && !was_auto && mr::mode(nb) != mr::CHAIN && nm & mr::POWERED == 0 {
            self.world.schedule(pos, nb, 1, 0);
        }
        // Une répétition qu'on vient de choisir alors qu'elle est déjà active repart.
        if mr::mode(nb) == mr::REPEAT && (auto || nm & mr::POWERED != 0) {
            self.world.schedule(pos, nb, 1, 0);
        }
    }

    /// EPICUBE_DEMO=tsubu : une rangee de blocs de commande en repetition, chacun lance une tsubu de /particule (G25) :
    /// coeurs, notes, poussiere bleue, eclats de pierre, effet dore, ames, cire, etincelles, omamori, poussiere qui
    /// passe du rouge au jaune.
    pub(crate) fn demo_tsubu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -11..=11 {
            for dz in -2..=8 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::PLANKS, 0);
                for y in 0..6 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        let lines = [
            "coeur",
            "note",
            "poussiere{color:[0.1,0.6,1.0],scale:3}",
            "bloc pierre",
            "effet_colore{color:[1.0,0.8,0.1,1.0]}",
            "ame",
            "cire",
            "etincelle_electrique",
            "omamori",
            "poussiere_changeante{from_color:[1,0,0],to_color:[1,1,0],scale:3}",
        ];
        for (k, l) in lines.iter().enumerate() {
            let (x, z) = (o[0] + 9 - k as i32 * 2, o[2] + 6);
            let p = [x, o[1] - 2, z];
            self.world.set(p, mr::MEIREI_KURI, mr::meta(1, false));
            let d = Data { command: format!("/particule {l} {x}.5 {} {z}.5 0.3 0.4 0.3 0.02 2", o[1] + 1), auto: true, ..Default::default() };
            self.meirei_store(p, &d);
            self.world.schedule(p, mr::MEIREI_KURI, 1, 0);
        }
    }

    /// Le ki vient d'arriver (voir `signal`) : un bloc qui n'est pas une chaîne et qui attend le ki agit au tick
    /// suivant (CommandBlock.setPoweredAndUpdate).
    pub(crate) fn meirei_powered(&mut self, p: [i32; 3], on: bool) {
        let Some((b, _)) = self.world.get(p).filter(|(b, _)| mr::is(*b)) else { return };
        if on && mr::mode(b) != mr::CHAIN && !self.meirei_data(p).auto {
            self.world.schedule(p, b, 1, 0);
        }
    }

    /// Le bloc dans son dos a-t-il réussi ? (CommandBlockEntity.markConditionMet). Vrai s'il n'est pas conditionnel.
    fn meirei_condition(&self, p: [i32; 3], m: u8) -> bool {
        if !mr::conditional(m) {
            return true;
        }
        let d = shared::signal::DIRS6[mr::facing(m) as usize];
        let back = [p[0] - d[0], p[1] - d[1], p[2] - d[2]];
        self.world.get(back).is_some_and(|(b, _)| mr::is(b)) && self.meirei_data(back).success > 0
    }

    /// Le tick prévu (CommandBlock.tick) : l'impulsion et la répétition agissent, puis la chaîne qui suit.
    pub(crate) fn meirei_tick(&mut self, p: [i32; 3], b: blocks::B, m: u8) {
        let mode = mr::mode(b);
        if mode == mr::CHAIN {
            return;
        }
        let d = self.meirei_data(p);
        let active = d.auto || m & mr::POWERED != 0;
        if active {
            if self.meirei_condition(p, m) {
                self.meirei_run(p);
            } else if mr::conditional(m) {
                self.meirei_set_success(p, 0);
            }
            self.meirei_chain(p, mr::facing(m));
        }
        if mode == mr::REPEAT && active {
            self.world.schedule(p, b, 1, 0);
        }
    }

    fn meirei_set_success(&mut self, p: [i32; 3], n: i32) {
        let mut d = self.meirei_data(p);
        if d.success != n {
            d.success = n;
            self.meirei_store(p, &d);
            self.world.signal_dirty = true;
        }
    }

    /// Les blocs de chaîne vers lesquels il pointe, l'un après l'autre (CommandBlock.executeChain), au plus
    /// `longueur_max_commandes`.
    fn meirei_chain(&mut self, start: [i32; 3], facing: u8) {
        let max = self.game.get(gr::MAX_COMMAND_SEQUENCE).max(1) as usize;
        let (mut p, mut dir) = (start, facing);
        for _ in 0..max {
            let d = shared::signal::DIRS6[dir as usize];
            p = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            let Some((mr::MEIREI_RENSA, m)) = self.world.get(p) else { return };
            let data = self.meirei_data(p);
            if data.auto || m & mr::POWERED != 0 {
                if self.meirei_condition(p, m) {
                    self.meirei_run(p);
                } else if mr::conditional(m) {
                    self.meirei_set_success(p, 0);
                }
            }
            dir = mr::facing(m);
        }
    }

    /// Lance la commande d'un bloc (BaseCommandBlock.performCommand) : une fois par tick, si la règle le permet ;
    /// garde la réussite et, si on la suit, la réponse. Vrai si elle a réussi.
    pub(crate) fn meirei_run(&mut self, p: [i32; 3]) -> bool {
        let mut d = self.meirei_data(p);
        if d.ran == self.tick && d.ran != 0 {
            return d.success > 0;
        }
        d.ran = self.tick;
        let line = d.command.trim().trim_start_matches('/').to_string();
        if line.is_empty() || !self.game.on(gr::COMMAND_BLOCKS_WORK) {
            d.success = 0;
            self.meirei_store(p, &d);
            self.world.signal_dirty = true;
            return false;
        }
        let src = Source { who: None, pos: [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5], rot: [0.0; 2], dim: self.dim, eyes: false };
        let out = self.run_trusted(&src, &line);
        // La commande a pu remplacer le bloc lui-même.
        if !self.world.get(p).is_some_and(|(b, _)| mr::is(b)) {
            return out.is_ok();
        }
        let mut d = self.meirei_data(p);
        d.ran = self.tick;
        d.success = out.is_ok() as i32;
        let said = match &out {
            Ok(r) => r.clone(),
            Err(e) => e.clone(),
        };
        if d.track {
            d.last = if said.is_empty() { String::new() } else { format!("{} {said}", stamp()) };
        }
        self.meirei_store(p, &d);
        self.world.signal_dirty = true;
        self.meirei_feedback(&said);
        out.is_ok()
    }

    /// Une commande lancée par un bloc ou un meirei-guruma : sans joueur, d'une source donnée, et même sans triche.
    pub(crate) fn run_trusted(&mut self, src: &Source, line: &str) -> Result<String, String> {
        let saved = std::mem::replace(&mut self.ordres.trusted, true);
        self.ordres.value = None;
        let out = self.with_src(src, |srv| srv.command(0, "@", line));
        self.ordres.trusted = saved;
        out
    }

    /// La règle `sortie_blocs_de_commande` : ce qu'ils font, dit aux opérateurs (« [@ : …] »).
    pub(crate) fn meirei_feedback(&self, said: &str) {
        if said.is_empty() || !self.game.on(gr::COMMAND_BLOCK_OUTPUT) {
            return;
        }
        for (cid, _) in self.clients.iter().filter(|(cid, _)| self.is_op(**cid) || self.is_host(**cid)) {
            self.tell(*cid, &format!("[@ : {said}]"), chat::INFO);
        }
    }

    /// Le shirabe-bō tenu, en créatif, sur un bloc : clic gauche (`use_it` faux), la propriété suivante ; clic droit,
    /// sa valeur suivante, Maj à rebours (DebugStickItem.handleInteraction). Vrai s'il a servi.
    pub(crate) fn shirabe(&mut self, id: u32, pos: [i32; 3], use_it: bool) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.mode != shared::rules::CREATIVE || c.inv[c.sel].map(|s| s.id) != Some(mr::SHIRABE_BO) {
            return false;
        }
        let back = c.sneaking;
        let Some((b, m)) = self.world.get(pos) else { return true };
        let states = mr::states(b);
        let name = items::name(b as shared::items::Id);
        let say = |srv: &Server, text: String| {
            if let Some(c) = srv.clients.get(&id) {
                c.send(ServerMsg::Titles { kind: titles::ACTIONBAR, text, times: [0; 3] });
            }
        };
        if states.is_empty() {
            say(self, format!("{name} n'a pas de propriétés"));
            return true;
        }
        let picked = self.clients.get(&id).and_then(|c| c.shirabe.get(&b).copied()).unwrap_or(0) as usize % states.len();
        if !use_it {
            let k = (picked + 1) % states.len();
            if let Some(c) = self.clients.get_mut(&id) {
                c.shirabe.insert(b, k as u8);
            }
            let (prop, mask, _) = states[k];
            say(self, format!("Choisi « {prop} » ({})", mr::get(m, mask)));
        } else {
            let (prop, mask, count) = states[picked];
            let nm = mr::cycle(m, mask, count, back);
            self.world.set(pos, b, nm);
            say(self, format!("« {prop} » à {}", mr::get(nm, mask)));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{DIRT, STONE};
    use std::sync::mpsc::{self, Receiver};

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> (u32, Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (1, rx)
    }

    #[test]
    fn command_blocks_run_chain_and_obey_their_rules() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let base = [c[0] + 3, c[1] + 2, c[2]];
        let east = 0u8;
        let next = |p: [i32; 3]| [p[0] + 1, p[1], p[2]];
        // Une impulsion qui pose de la pierre, suivie d'une chaîne conditionnelle toujours active qui pose de la terre,
        // puis d'une chaîne qui échoue.
        srv.world.set(base, mr::MEIREI, mr::meta(east, false));
        srv.world.set_text(base, &Data { command: format!("/poser {} {} {} pierre", base[0], base[1] + 3, base[2]), track: true, ..Default::default() }.encode());
        let chain = next(base);
        srv.world.set(chain, mr::MEIREI_RENSA, mr::meta(east, true));
        srv.world.set_text(chain, &Data { command: format!("poser {} {} {} terre", chain[0], chain[1] + 3, chain[2]), auto: true, ..Default::default() }.encode());
        let bad = next(chain);
        srv.world.set(bad, mr::MEIREI_RENSA, mr::meta(east, false));
        srv.world.set_text(bad, &Data { command: "commande_inconnue".into(), auto: true, track: true, ..Default::default() }.encode());
        // Pas de triche, ni d'opérateur : le bloc obéit quand même.
        srv.rules.cheats = false;
        srv.tick = 10;
        srv.meirei_tick(base, mr::MEIREI, mr::meta(east, false) | mr::POWERED);
        assert_eq!(srv.world.get([base[0], base[1] + 3, base[2]]).map(|x| x.0), Some(STONE));
        assert_eq!(srv.world.get([chain[0], chain[1] + 3, chain[2]]).map(|x| x.0), Some(DIRT), "la chaîne suit, sa condition remplie");
        assert_eq!(srv.meirei_data(base).success, 1);
        assert!(srv.meirei_data(base).last.contains(']'), "la réponse est gardée");
        assert_eq!(srv.meirei_data(bad).success, 0);
        assert!(srv.meirei_data(bad).last.contains("inconnue"));
        // Une fois par tick seulement.
        srv.world.set([base[0], base[1] + 3, base[2]], AIR, 0);
        srv.meirei_tick(base, mr::MEIREI, mr::meta(east, false) | mr::POWERED);
        assert_eq!(srv.world.get([base[0], base[1] + 3, base[2]]).map(|x| x.0), Some(AIR));
        // Le comparateur lit les réussites.
        assert_eq!(srv.meirei_data(chain).signal(), 1);
        // Sans ki ni « toujours actif », rien.
        srv.tick = 11;
        srv.meirei_tick(base, mr::MEIREI, mr::meta(east, false));
        assert_eq!(srv.world.get([base[0], base[1] + 3, base[2]]).map(|x| x.0), Some(AIR));
        // La règle les arrête.
        srv.tick = 12;
        let k = gr::find("blocs_de_commande_actifs").unwrap();
        let _ = srv.game.set(k, "faux");
        srv.meirei_tick(base, mr::MEIREI, mr::meta(east, false) | mr::POWERED);
        assert_eq!(srv.world.get([base[0], base[1] + 3, base[2]]).map(|x| x.0), Some(AIR));
        assert_eq!(srv.meirei_data(base).success, 0);
        let _ = srv.game.set(k, "vrai");

        // L'écran : seulement en créatif, pour qui peut lancer les commandes ; le mode change le bloc.
        let _ = rx.try_iter().count();
        assert!(!srv.meirei_use(id, base), "pas en survie");
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::CREATIVE;
        srv.rules.cheats = true;
        assert!(srv.meirei_use(id, base));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::EditMeirei { mode: mr::IMPULSE, .. })));
        srv.meirei_msg(id, Some(base), None, mr::REPEAT, true, false, false, "dire bonjour");
        assert_eq!(srv.world.get(base), Some((mr::MEIREI_KURI, mr::meta(east, true))));
        assert_eq!(srv.meirei_data(base).command, "dire bonjour");
        assert!(!srv.meirei_data(base).track);
    }

    #[test]
    fn the_debug_stick_turns_a_command_block() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let p = [c[0] + 2, c[1] + 1, c[2]];
        srv.world.set(p, mr::MEIREI, mr::meta(0, false));
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(mr::SHIRABE_BO, 1));
        assert!(!srv.shirabe(id, p, true), "pas en survie");
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::CREATIVE;
        assert!(srv.shirabe(id, p, true));
        assert_eq!(srv.world.get(p), Some((mr::MEIREI, mr::meta(1, false))), "le regard tourne");
        assert!(srv.shirabe(id, p, false), "clic gauche : la propriété suivante");
        assert!(srv.shirabe(id, p, true));
        assert_eq!(srv.world.get(p), Some((mr::MEIREI, mr::meta(1, true))), "devenu conditionnel");
        srv.clients.get_mut(&id).unwrap().sneaking = true;
        assert!(srv.shirabe(id, p, true));
        assert_eq!(srv.world.get(p), Some((mr::MEIREI, mr::meta(1, false))), "Maj : à rebours");
    }
}

impl Server {
    /// L'écran du meirei-guruma renvoie sa commande (et s'il suit sa réponse).
    fn guruma_edit(&mut self, cart: u32, command: &str, track: bool) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == cart && m.kind == shared::mobs::GURUMA) {
            let d = m.meirei.get_or_insert_with(Default::default);
            d.command = command.to_string();
            d.track = track;
            if !track {
                d.last.clear();
            }
        }
    }

    /// Le meirei-guruma sur un rail d'éveil alimenté : sa commande, au plus tous les 4 ticks
    /// (MinecartCommandBlock.activateMinecart).
    pub(crate) fn guruma_fire(&mut self, cart: u32) {
        let tick = self.tick;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == cart && m.kind == shared::mobs::GURUMA) else { return };
        let d = m.meirei.get_or_insert_with(Default::default);
        if d.ran != 0 && tick < d.ran + mr::CART_DELAY {
            return;
        }
        d.ran = tick;
        let line = d.command.trim().trim_start_matches('/').to_string();
        let src = Source { who: Some(crate::ordres::Ent::Mob(cart)), pos: m.pos.to_array(), rot: [0.0; 2], dim: self.dim, eyes: false };
        if line.is_empty() || !self.game.on(gr::COMMAND_BLOCKS_WORK) {
            d.success = 0;
            return;
        }
        let out = self.run_trusted(&src, &line);
        let said = match &out {
            Ok(r) => r.clone(),
            Err(e) => e.clone(),
        };
        if let Some(d) = self.mobs.iter_mut().find(|m| m.id == cart).and_then(|m| m.meirei.as_mut()) {
            d.success = out.is_ok() as i32;
            if d.track {
                d.last = if said.is_empty() { String::new() } else { format!("{} {said}", stamp()) };
            }
        }
        self.meirei_feedback(&said);
    }
}
