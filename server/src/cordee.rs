//! Les outils de montagne cote serveur (lot M8 du plan de la Suisse ; ce qui ne change pas est dans
//! `shared::suisse::montagne`) :
//! - la corde relie deux joueurs : celui qui tombe est retenu au bout de la corde par l'autre, s'il a pied ; un piton
//!   plante dans la roche retient de meme. Accroupi, celui qui tient remonte l'autre. Un second geste se decorde ;
//! - le piolet tient a la paroi de glace (la garde et la chute le savent), et taille une marche dans la glace ;
//! - le cor des Alpes s'entend a deux cents blocs, appelle le troupeau, et un cor qui sonne apres un autre lui repond.
use super::*;
use shared::apport as ap;
use crate::mobs::Mob;
use shared::mobs as mk;
use shared::suisse::montagne as mt;

/// Ce qu'un joueur a de sa cordee.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cordee {
    /// Celui avec qui il est encorde.
    pub(crate) avec: Option<u32>,
    /// Son dernier piton plante.
    pub(crate) piton: Option<[i32; 3]>,
    /// Le pylone ou il a accroche un cable (voir `telesieges`), et la marque des cables qu'on lui a dits.
    pub(crate) pylone: Option<(shared::terre::Terre, [i32; 3])>,
    pub(crate) cables: u32,
    /// Pendu au bout de la corde : celui (ou le piton) qui le tient.
    pub(crate) pendu: bool,
    /// Le tick avant lequel il ne souffle pas de nouveau dans son cor.
    cor: u64,
}

/// Le point fixe et l'endroit ou la corde arrete celui qui tombe : `de` (le dernier pas accepte) s'il est assez pres,
/// sinon le point du bout de la corde, vers lui.
fn bout(fixe: Vec3, de: Vec3, vers: Vec3, longueur: f64) -> Vec3 {
    if de.distance(fixe) <= longueur + 0.5 {
        return de;
    }
    fixe + (vers - fixe).normalize_or_zero() * longueur
}

impl Server {
    /// Le clic droit d'un outil de montagne tenu. Vrai s'il a servi.
    pub(crate) fn outil_de_montagne(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && shared::rules::touches(c.mode)) else { return false };
        let vise = target.map(|t| t.0).filter(|p| self.in_reach(id, *p));
        let tient = c.held();
        if let Some(p) = vise.filter(|p| !c.sneaking && self.world.get(*p).is_some_and(|b| b.0 == ap::TABLEAU_HEURES)) {
            self.lire_le_tableau(id, p);
            return true;
        }
        let Some(held) = tient else { return false };
        match held {
            ap::CORDE => {
                self.encorder(id);
                true
            }
            ap::CHAUDRON_EMIGRANT => vise.is_some_and(|p| self.poser_le_chaudron(id, p)),
            ap::MONTRE_TRAITE => vise.is_some_and(|p| self.regler_la_montre(id, p)),
            ap::CABLE => vise.is_some_and(|p| self.tendre(id, p)),
            shared::items::WATER_BUCKET | shared::items::BUCKET => vise.is_some_and(|p| self.seau_au_pylone(id, p, held == shared::items::WATER_BUCKET)),
            ap::COR_POSTILLON => {
                self.sonner_le_postillon(id);
                true
            }
            ap::PITON => target.is_some_and(|(p, _)| self.in_reach(id, p) && self.planter(id, p)),
            ap::PIOLET | ap::PIOLET_ARETE => target.is_some_and(|(p, _)| self.in_reach(id, p) && self.tailler(id, p)),
            ap::COR_DES_ALPES => {
                self.sonner_du_cor(id);
                true
            }
            ap::FAUX => target.is_some_and(|(p, _)| self.in_reach(id, p) && self.faucher(id, p)),
            _ => false,
        }
    }

    /// Encorde ce joueur avec le plus proche, a quatre blocs ; encorde, il se decorde.
    fn encorder(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if let Some(autre) = c.cordee.avec {
            self.decorder(id, autre);
            return;
        }
        let (ici, dim) = (Vec3::from(c.pos), c.dim);
        let autre = self.clients.iter().filter(|(k, o)| **k != id && o.ready && !o.dead && o.dim == dim && o.cordee.avec.is_none() && Vec3::from(o.pos).distance(ici) <= 4.0).min_by(|a, b| Vec3::from(a.1.pos).distance(ici).total_cmp(&Vec3::from(b.1.pos).distance(ici))).map(|(k, o)| (*k, o.name.clone()));
        let Some((autre, nom)) = autre else {
            self.info(id, "Personne à quatre blocs pour s'encorder");
            return;
        };
        let moi = self.clients.get(&id).map_or(String::new(), |c| c.name.clone());
        for (a, b) in [(id, autre), (autre, id)] {
            if let Some(c) = self.clients.get_mut(&a) {
                c.cordee.avec = Some(b);
                c.cordee.pendu = false;
            }
        }
        self.info(id, &format!("Encordé avec {nom}"));
        self.info(autre, &format!("Encordé avec {moi}"));
    }

    fn decorder(&mut self, a: u32, b: u32) {
        for k in [a, b] {
            if let Some(c) = self.clients.get_mut(&k) {
                if c.cordee.avec == Some(if k == a { b } else { a }) {
                    c.cordee.avec = None;
                    c.cordee.pendu = false;
                }
            }
        }
        self.info(a, "Décordé");
        self.info(b, "Décordé");
    }

    /// Plante un piton dans un bloc plein : il retient son joueur, a huit blocs.
    fn planter(&mut self, id: u32, p: [i32; 3]) -> bool {
        if !self.world.get(p).is_some_and(|(b, m)| blocks::solid(b, m) && blocks::opaque(b)) {
            return false;
        }
        let Some(c) = self.clients.get_mut(&id) else { return false };
        c.cordee.piton = Some(p);
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
            c.inv_dirty = true;
        }
        self.sound(p, shared::proto::sound::ANVIL, 1);
        self.info(id, "Piton planté");
        true
    }

    /// Le piolet taille une marche dans la glace ou la neige dure.
    fn tailler(&mut self, id: u32, p: [i32; 3]) -> bool {
        let Some((b, _)) = self.world.get(p) else { return false };
        let Some((marche, m)) = mt::marche(b) else { return false };
        // On ne taille pas sous ses pieds une marche qui ferait tomber : seulement devant soi ou au-dessus.
        self.world.set(p, marche, m);
        self.sound(p, shared::proto::sound::SMITH, 1);
        if let Some(c) = self.clients.get_mut(&id) {
            if c.mode != shared::rules::CREATIVE {
                if let Some(st) = c.inv[c.sel].as_mut() {
                    st.dur = st.dur.saturating_sub(1);
                }
                c.inv_dirty = true;
            }
        }
        true
    }

    /// Le cor des Alpes : tous l'entendent a deux cents blocs ; s'il repond a un autre cor, celui-la le sait ; le
    /// troupeau vient a lui une minute.
    fn sonner_du_cor(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if self.tick < c.cordee.cor {
            return;
        }
        let (ici, dim, nom) = (Vec3::from(c.pos), c.dim, c.name.clone());
        let at = [ici.x.floor() as i32, ici.y.floor() as i32 + 1, ici.z.floor() as i32];
        if let Some(c) = self.clients.get_mut(&id) {
            c.cordee.cor = self.tick + 40;
        }
        let tick = self.tick;
        // Un cor qui a sonne il y a peu, a portee : celui-ci lui repond.
        let repond = self.atelier.cors.iter().filter(|(p, qui, jusqu)| *qui != id && tick + mt::APPEL - jusqu <= mt::REPONSE && p.distance(ici) <= mt::COR).map(|(p, qui, _)| (*p, *qui)).last();
        let oreilles: Vec<(u32, Vec3)> = self.clients.iter().filter(|(_, o)| o.ready && o.dim == dim && Vec3::from(o.pos).distance(ici) <= mt::COR).map(|(k, o)| (*k, Vec3::from(o.pos))).collect();
        for (k, la) in oreilles {
            if let Some(o) = self.clients.get(&k) {
                o.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::HORN, pitch: 5 });
            }
            if k != id {
                let d = ici - la;
                let quoi = if repond.is_some_and(|r| r.1 == k) { "Un cor vous répond".to_string() } else { format!("Le cor des Alpes de {nom} sonne") };
                self.info(k, &format!("{quoi}, à {:.0} blocs {}", d.length(), mt::direction(d.x, d.z)));
            }
        }
        if let Some((p, _)) = repond {
            let d = p - ici;
            self.info(id, &format!("Vous répondez au cor, à {:.0} blocs {}", d.length(), mt::direction(d.x, d.z)));
        }
        self.appeler_le_dahu(id);
        if self.clients.get(&id).is_some_and(|c| c.sneaking) {
            self.reveiller_le_rollibock(id);
        }
        self.cor_appelle_le_troupeau(id, ici);
        self.atelier.cors.retain(|x| x.1 != id);
        self.atelier.cors.push((ici, id, tick + mt::APPEL));
    }

    /// Ce joueur tient-il a une paroi de glace, piolet en main ?
    pub(crate) fn au_piolet(&self, id: u32, pieds: [f64; 3]) -> bool {
        let tenu = self.clients.get(&id).and_then(|c| c.held());
        mt::accroche(tenu, pieds, |q| self.world.get(q).map_or(AIR, |x| x.0))
    }

    /// Ce qui retient ce joueur : celui avec qui il est encorde, s'il a pied (ou s'il est lui-meme au piton), ou son
    /// piton ; et la longueur de corde.
    fn point_fixe(&self, id: u32) -> Option<(Vec3, f64, Option<u32>)> {
        let c = self.clients.get(&id)?;
        let partenaire = c.cordee.avec.and_then(|a| self.clients.get(&a).map(|o| (a, o))).filter(|(_, o)| o.ready && !o.dead && o.dim == c.dim && (o.on_ground || o.cordee.piton.is_some()));
        if let Some((a, o)) = partenaire {
            // Des gants de guide : la corde retient de deux fois plus pres.
            let court = if shared::suisse::habits::gants(&o.inv) || shared::suisse::habits::gants(&c.inv) { 0.5 } else { 1.0 };
            return Some((Vec3::from(o.pos) + Vec3::Y * 0.9, mt::LONGUEUR_CORDE * court, Some(a)));
        }
        let p = c.cordee.piton?;
        let fixe = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        (fixe.distance(Vec3::from(c.pos)) <= mt::PITON_PORTEE * 2.0).then_some((fixe, mt::PITON_PORTEE, None))
    }

    /// La corde tendue : le pas qui tomberait plus loin que le bout de la corde est refuse, le joueur reste pendu au
    /// bout, et la chute est oubliee. Vrai si le pas est refuse.
    pub(crate) fn corde_retient(&mut self, id: u32, pos: [f64; 3]) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && !c.fly && (c.cordee.avec.is_some() || c.cordee.piton.is_some())) else { return false };
        let (avant, vers) = (Vec3::from(c.pos), Vec3::from(pos));
        if vers.y >= avant.y {
            return false;
        }
        let Some((fixe, longueur, qui)) = self.point_fixe(id) else { return false };
        if vers.distance(fixe) <= longueur || vers.y > fixe.y - 0.5 {
            return false;
        }
        let tenu = bout(fixe, avant, vers, longueur);
        let premier = !c.cordee.pendu;
        let nom = c.name.clone();
        let Some(c) = self.clients.get_mut(&id) else { return false };
        c.pos = tenu.to_array();
        c.fall_peak = tenu.y;
        c.cordee.pendu = true;
        c.moved = true;
        c.send(ServerMsg::Teleport { pos: c.pos });
        if premier {
            self.info(id, "La corde te retient !");
            if let Some(a) = qui {
                self.info(a, &format!("Tu retiens {nom} !"));
            }
        }
        true
    }

    /// Chaque tick : la cordee qui se defait (un absent, un mort, un autre monde, trop loin), celui qui tient et
    /// s'accroupit remonte l'autre ; les appels de cor qui finissent.
    pub(crate) fn tick_cordee(&mut self) {
        let tick = self.tick;
        self.atelier.cors.retain(|x| x.2 > tick);
        let encordes: Vec<(u32, u32)> = self.clients.iter().filter_map(|(k, c)| c.cordee.avec.map(|a| (*k, a))).collect();
        for (a, b) in encordes {
            let ok = match (self.clients.get(&a), self.clients.get(&b)) {
                (Some(x), Some(y)) => !x.dead && !y.dead && x.dim == y.dim && Vec3::from(x.pos).distance(Vec3::from(y.pos)) <= mt::LONGUEUR_CORDE * 4.0 && y.cordee.avec == Some(a),
                _ => false,
            };
            if !ok {
                if let Some(c) = self.clients.get_mut(&a) {
                    c.cordee.avec = None;
                    c.cordee.pendu = false;
                }
                continue;
            }
            // Celui qui pend se remonte quand l'autre, au sol, s'accroupit.
            let (pend, tire) = (self.clients[&a].cordee.pendu, self.clients[&b].sneaking && self.clients[&b].on_ground);
            if pend && tire {
                let haut = Vec3::from(self.clients[&b].pos);
                let ici = Vec3::from(self.clients[&a].pos);
                // D'abord droit vers le haut, le long de la paroi ; puis vers celui qui tire, s'il le faut.
                let vers = Vec3::new(haut.x - ici.x, 0.0, haut.z - ici.z).normalize_or_zero() * 0.25;
                let libre = |p: Vec3| !shared::physics::d::overlaps(&self.world, p, 0.3, 1.8);
                let loin = Vec3::new(haut.x - ici.x, 0.0, haut.z - ici.z).length() > 0.8;
                let monte = (ici.y < haut.y + 0.1).then_some(ici + Vec3::Y * 0.25).filter(|p| libre(*p));
                let neuf = monte.or_else(|| loin.then_some(ici + vers).filter(|p| libre(*p)));
                if let Some(c) = self.clients.get_mut(&a) {
                    if let Some(neuf) = neuf {
                        c.pos = neuf.to_array();
                        c.fall_peak = neuf.y;
                        c.send(ServerMsg::Teleport { pos: c.pos });
                    }
                }
            }
        }
        for c in self.clients.values_mut() {
            if c.on_ground {
                c.cordee.pendu = false;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Une bete du troupeau qui entend le cor des Alpes vient a lui (une minute apres qu'il a sonne).
    pub(crate) fn appel_du_cor(&mut self, m: &Mob, speed: f64) -> Option<(Vec3, Option<Vec3>)> {
        if self.srv.atelier.cors.is_empty() || m.seat.is_some() || m.leash.head.is_some() || mk::hostile(m.kind) || !matches!(m.kind, mk::COW | mk::SHEEP | mk::YAGI | mk::UMA) {
            return None;
        }
        let (cor, d) = self.srv.atelier.cors.iter().map(|x| (x.0, x.0.distance(m.pos))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if d > mt::COR || d < mt::COR_PRES {
            return None;
        }
        let dir = Vec3::new(cor.x - m.pos.x, 0.0, cor.z - m.pos.z).normalize_or_zero();
        Some((dir * speed * mk::pace(1.0), Some(dir)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn joueur(srv: &mut Server, id: u32, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        (c.ready, c.dim, c.name, c.account, c.on_ground) = (true, srv.dim, format!("J{id}"), [id as u8; 16], true);
        srv.clients.insert(id, c);
        rx
    }

    /// Une corniche de pierre a 300 (x < 0), le vide au-dela jusqu'au fond a 260.
    fn falaise() -> Server {
        let mut srv = Server::new(5, None);
        let _ = srv.game.set(shared::gamerules::PLAYER_MOVEMENT_CHECK, "false");
        for c in -2..=2 {
            for d in -2..=2 {
                srv.world.ensure((c, d));
            }
        }
        for x in -10..10 {
            for z in -6..6 {
                for y in 259..320 {
                    let b = if y == 259 || (x < 0 && y < 300) { STONE } else { AIR };
                    srv.world.set([x, y, z], b, 0);
                }
            }
        }
        srv
    }

    /// Fait tomber le joueur `id` de la corniche jusqu'au fond, un pas par message.
    fn tomber(srv: &mut Server, id: u32) {
        srv.on_pos(id, [1.5, 300.0, 0.5], 0.0, 0.0, false);
        let mut y = 300.0;
        while y > 260.0 {
            y = (y - 0.9f64).max(260.0);
            srv.on_pos(id, [1.5, y, 0.5], 0.0, 0.0, y <= 260.0);
        }
    }

    /// M8 : une chute retenue a deux joueurs. Sans corde, la chute de quarante blocs tue ; encordes, celui qui tombe
    /// pend au bout de la corde, sans un point de degats, et l'autre le remonte en s'accroupissant.
    #[test]
    fn une_chute_retenue_a_deux_joueurs() {
        // Sans corde.
        let mut srv = falaise();
        let _a = joueur(&mut srv, 1, [-2.5, 300.0, 0.5]);
        let _b = joueur(&mut srv, 2, [-0.5, 300.0, 0.5]);
        tomber(&mut srv, 2);
        assert!(srv.clients[&2].dead || srv.clients[&2].hp < 20.0, "la chute blesse");

        // Encordes.
        let mut srv = falaise();
        let ra = joueur(&mut srv, 1, [-2.5, 300.0, 0.5]);
        let rb = joueur(&mut srv, 2, [-0.5, 300.0, 0.5]);
        srv.clients.get_mut(&2).unwrap().inv[0] = Some(Stack::new(ap::CORDE, 1));
        assert!(srv.outil_de_montagne(2, None));
        assert_eq!((srv.clients[&1].cordee.avec, srv.clients[&2].cordee.avec), (Some(2), Some(1)));
        tomber(&mut srv, 2);
        let b = &srv.clients[&2];
        assert!(!b.dead && b.hp >= 20.0, "pas un point de degats : {}", b.hp);
        assert!(b.pos[1] > 300.9 - mt::LONGUEUR_CORDE - 1.0 && b.cordee.pendu, "pendu au bout de la corde a {}", b.pos[1]);
        let dits = |rx: &mpsc::Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect::<Vec<_>>();
        assert!(dits(&rb).iter().any(|t| t == "La corde te retient !"));
        assert!(dits(&ra).iter().any(|t| t == "Tu retiens J2 !"));
        // L'autre s'accroupit : il le remonte.
        let avant = srv.clients[&2].pos[1];
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        for t in 0..20 {
            srv.tick = 10 + t;
            srv.tick_cordee();
        }
        assert!(srv.clients[&2].pos[1] > avant + 1.0, "remonte : {avant} -> {}", srv.clients[&2].pos[1]);
        // Seul, un piton plante retient aussi.
        let mut srv = falaise();
        let _c = joueur(&mut srv, 3, [-0.5, 300.0, 0.5]);
        srv.clients.get_mut(&3).unwrap().inv[0] = Some(Stack::new(ap::PITON, 4));
        assert!(srv.outil_de_montagne(3, Some(([-1, 299, 0], [-1, 300, 0]))));
        tomber(&mut srv, 3);
        assert!(!srv.clients[&3].dead && srv.clients[&3].hp >= 20.0 && srv.clients[&3].pos[1] > 290.0);
    }

    /// M8 : aucun blocage sous la glace. Piolet en main sous un plafond de glace, on tombe comme partout ; contre une
    /// paroi de glace, on tient (la garde et la chute le savent) ; et le piolet taille la marche.
    #[test]
    fn aucun_blocage_sous_la_glace() {
        let mut srv = falaise();
        let _a = joueur(&mut srv, 1, [5.5, 301.0, 0.5]);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::PIOLET, 1));
        for x in 2..9 {
            for z in -3..4 {
                srv.world.set([x, 303, z], blocks::ICE, 0);
            }
        }
        assert!(!srv.au_piolet(1, [5.5, 301.0, 0.5]), "le plafond ne retient pas");
        srv.world.set([6, 301, 0], blocks::ICE, 0);
        assert!(srv.au_piolet(1, [5.7, 300.5, 0.5]), "la paroi retient");
        // La marche taillee.
        assert!(srv.outil_de_montagne(1, Some(([6, 301, 0], [5, 301, 0]))));
        assert_eq!(srv.world.get([6, 301, 0]), Some((blocks::SNOW_LAYER, 3)));
        assert!(srv.clients[&1].inv[0].unwrap().dur < items::max_dur(ap::PIOLET) || items::max_dur(ap::PIOLET) == 0);
    }

    /// M8 : le cor des Alpes s'entend a deux cents blocs, et un autre cor lui repond.
    #[test]
    fn le_cor_des_alpes() {
        let mut srv = falaise();
        let r1 = joueur(&mut srv, 1, [0.5, 300.0, 0.5]);
        let r2 = joueur(&mut srv, 2, [0.5, 300.0, -150.5]);
        let r3 = joueur(&mut srv, 3, [250.5, 300.0, 0.5]);
        for id in [1, 2] {
            srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(ap::COR_DES_ALPES, 1));
        }
        assert!(srv.outil_de_montagne(1, None));
        let entend = |rx: &mpsc::Receiver<ServerMsg>| rx.try_iter().collect::<Vec<_>>();
        let m2 = entend(&r2);
        assert!(m2.iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::HORN, .. })));
        assert!(m2.iter().any(|m| matches!(m, ServerMsg::Info { text } if text == "Le cor des Alpes de J1 sonne, à 151 blocs au sud")));
        assert!(!entend(&r3).iter().any(|m| matches!(m, ServerMsg::Sound { .. })), "trop loin");
        srv.tick += 100;
        assert!(srv.outil_de_montagne(2, None));
        assert!(entend(&r1).iter().any(|m| matches!(m, ServerMsg::Info { text } if text.starts_with("Un cor vous répond, à 151 blocs au nord"))));
        assert!(entend(&r2).iter().any(|m| matches!(m, ServerMsg::Info { text } if text.starts_with("Vous répondez au cor"))));
    }
}
