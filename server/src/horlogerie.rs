//! L'horlogerie cote serveur (lot M6 du plan de la Suisse ; ce qui ne change pas est dans `shared::suisse::horlogerie`) :
//! l'etabli d'horloger ouvre sa grille, ou seules les montres se montent ; le fabricant signe sa montre ; les montres
//! disent l'heure du pays ou l'on est et la lune, celle a repetition sonne dans le noir et avant la nuit ; l'horloge de
//! clocher donne le reiseki a son heure ; l'automate refait son geste.
use super::*;
use shared::apport as ap;
use shared::suisse::horlogerie as hl;

/// Un geste d'automate : deux poses, trois fois.
const GESTE: u32 = 60;
/// Une pose dure un demi-seconde.
const POSE: u32 = 10;

/// L'atelier : les automates en mouvement (le temps qui leur reste), et les montres a repetition (la derniere heure
/// sonnee, le dernier jour ou elle a dit que la nuit venait).
#[derive(Default)]
pub(crate) struct Atelier {
    pub(crate) automates: HashMap<[i32; 3], u32>,
    pub(crate) montres: HashMap<u32, (u32, u64)>,
    /// Les automates deja charges (ils ne repartent qu'au front montant du reiseki).
    charges: HashSet<[i32; 3]>,
    /// Les cors qui ont sonne : ou, par qui, jusqu'a quand l'appel tient (voir `cordee`).
    pub(crate) cors: Vec<(Vec3, u32, u64)>,
}

/// La montre faite sur l'etabli d'horloger porte le nom de son fabricant.
pub(crate) fn signer(names: &mut HashMap<u64, String>, qui: &str, st: Stack) -> Stack {
    if !hl::signee(st.id) || qui.is_empty() || st.name != 0 {
        return st;
    }
    let nom = hl::signature(st.id, qui);
    let cle = shared::nafuda::key(&nom);
    names.entry(cle).or_insert(nom);
    Stack { name: cle, ..st }
}

impl Server {
    /// Un clic droit sur un poste : l'etabli d'horloger, l'horloge de clocher, l'automate. Vrai s'il a servi.
    pub(crate) fn poste_use(&mut self, id: u32, pos: [i32; 3], b: shared::blocks::B) -> bool {
        let Some((_, m)) = self.world.get(pos) else { return false };
        match b {
            ap::ETABLI_HORLOGER => {
                self.open_window(id, Win::Table);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.poste = Some(b);
                }
                true
            }
            // L'horloge : un clic avance l'heure ou elle sonnera, accroupi on la recule.
            ap::HORLOGE_CLOCHER => {
                let recule = self.clients.get(&id).is_some_and(|c| c.sneaking);
                let h = (hl::heure_choisie(m) + if recule { 23 } else { 1 }) % 24;
                self.world.set(pos, b, hl::avec_heure(m, h));
                self.sound(pos, shared::proto::sound::LEVER, 1);
                self.info(id, &format!("L'horloge sonnera à {h} h"));
                true
            }
            ap::AUTOMATE_FIGURE => {
                self.remonter(pos);
                true
            }
            _ => false,
        }
    }

    /// L'automate se remonte et refait son geste.
    fn remonter(&mut self, pos: [i32; 3]) {
        if self.atelier.automates.insert(pos, GESTE).is_none() {
            self.sound(pos, shared::proto::sound::LEVER, 0);
        }
    }

    /// L'heure et le jour du pays ou est ce joueur.
    fn heure_de(&self, id: u32) -> Option<(f64, u64)> {
        let c = self.clients.get(&id)?;
        if shared::terre::globe(c.dim) {
            return Some(self.heure_legale(c.pos));
        }
        Some(self.heure_en(c.dim, self.dim))
    }

    /// Le clic droit d'une montre tenue. Vrai si c'en est une.
    pub(crate) fn montre(&mut self, id: u32) -> bool {
        let Some(held) = self.clients.get(&id).and_then(|c| c.held()) else { return false };
        if !matches!(held, ap::MONTRE_POCHE | ap::MONTRE_LUNE | ap::MONTRE_REPETITION | ap::MONTRE_LAQUEE | ap::MONTRE_CHEMINOT) {
            return false;
        }
        let Some((temps, jour)) = self.heure_de(id) else { return true };
        let (h, mn) = hl::heure(temps);
        let terre = self.clients.get(&id).filter(|c| shared::terre::globe(c.dim)).map(|c| c.pos);
        let pays = match terre {
            Some(p) => self.dire_le_fuseau(p),
            None => self.clients.get(&id).and_then(|c| shared::terre::nation(c.dim)).map_or(String::new(), |n| n.nom.to_string()),
        };
        let dit = match held {
            ap::MONTRE_LUNE => format!("{} ({pays}) — {}", hl::dire(h, mn), hl::dire_la_lune(hl::jours_avant_la_lune(jour, temps))),
            ap::MONTRE_REPETITION => {
                self.sonner(id, hl::coups(h));
                format!("{} ({pays}) — {} coups", hl::dire(h, mn), hl::coups(h))
            }
            // La montre laquee (M14) : l'heure de chaque pays a la fois.
            ap::MONTRE_LAQUEE => {
                let ici = self.dim;
                shared::terre::toutes()
                    .into_iter()
                    .filter_map(|t| {
                        let n = shared::terre::nation(t)?;
                        let (h, mn) = match terre {
                            Some(_) => {
                                let a = shared::planete::fuseaux::fuseau(n.foyer.0, n.foyer.1).heure(self.ciel_terre().jd);
                                (a.h, a.min)
                            }
                            None => hl::heure(self.heure_en(t, ici).0),
                        };
                        Some(format!("{} : {}", n.nom, hl::dire(h, mn)))
                    })
                    .collect::<Vec<_>>()
                    .join(" — ")
            }
            // La montre de cheminot (M14) : le prochain depart, et d'ou.
            ap::MONTRE_CHEMINOT => {
                let ici = self.clients.get(&id).map_or([0; 3], |c| [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32]);
                let departs = self.prochains_departs(ici);
                let suite = if departs.is_empty() { "Aucun départ d'ici".to_string() } else { departs.join(" · ") };
                format!("{} ({pays}) — {suite}", hl::dire(h, mn))
            }
            _ => format!("{} ({pays})", hl::dire(h, mn)),
        };
        self.info(id, &dit);
        true
    }

    /// La clochette des cimes (M14), qu'on la tienne ou qu'elle soit dans le sac : elle tinte une minute avant
    /// l'orage, sous le ciel de celui qui la porte, et une minute avant une avalanche (lot A13).
    fn tick_clochettes(&mut self) {
        let porteurs: Vec<(u32, shared::terre::Terre)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.inv.iter().flatten().any(|s| s.id == ap::CLOCHETTE_CIMES)).map(|(id, c)| (*id, c.dim)).collect();
        for (id, dim) in porteurs {
            let ciel = shared::terre::ciel(dim);
            let w = if ciel == shared::terre::ciel(self.dim) { Some(&self.weather) } else { self.ciels.get(&ciel) };
            if w.is_some_and(|w| w.rain && !w.thunder && (1181..=1200).contains(&w.thunder_t)) {
                self.sonner(id, 3);
                self.info(id, "La clochette tinte : un orage arrive");
            }
            // Une minute avant qu'une coulee parte a deux cents blocs (A13), une fois par coulee.
            if dim == self.dim && shared::ciel::avalanches(dim) && self.tick % 400 == 0 {
                let Some(p) = self.clients.get(&id).map(|c| c.pos) else { continue };
                let bientot = |s| shared::suisse::avalanches::bientot(self.world.graine(), p[0], p[2], 200.0, self.day, self.time, s);
                if bientot(60.0) && !bientot(40.0) {
                    self.sonner(id, 3);
                    self.info(id, "La clochette tinte : une avalanche se prépare");
                }
            }
        }
    }

    /// La repetition : autant de coups que l'heure, pour ce joueur seul.
    fn sonner(&self, id: u32, coups: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
        for _ in 0..coups.min(12) {
            c.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::NOTE + 5, pitch: 18 });
        }
    }

    /// Chaque tick : les automates en mouvement ; chaque seconde, les horloges et les montres a repetition.
    pub(crate) fn tick_horlogerie(&mut self) {
        self.tick_automates();
        if !self.tick.is_multiple_of(20) {
            return;
        }
        self.tick_horloges();
        self.tick_repetitions();
        self.tick_clochettes();
    }

    fn tick_automates(&mut self) {
        if self.atelier.automates.is_empty() && self.tick % 4 != 0 {
            return;
        }
        // Le reiseki qui arrive remonte l'automate (au front montant).
        if self.tick.is_multiple_of(4) {
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            let ici: Vec<([i32; 3], bool)> = self.world.signal.iter().filter(|p| get(**p).0 == ap::AUTOMATE_FIGURE).map(|p| (*p, shared::signal::powered(&get, *p) > 0)).collect();
            for (p, charge) in ici {
                if charge && self.atelier.charges.insert(p) {
                    self.remonter(p);
                } else if !charge {
                    self.atelier.charges.remove(&p);
                }
            }
        }
        let liste: Vec<([i32; 3], u32)> = self.atelier.automates.iter().map(|(p, t)| (*p, *t)).collect();
        for (p, t) in liste {
            let Some((b, m)) = self.world.get(p).filter(|x| x.0 == ap::AUTOMATE_FIGURE) else {
                self.atelier.automates.remove(&p);
                continue;
            };
            let t = t.saturating_sub(1);
            let pose = t > 0 && (t / POSE) % 2 == 1;
            let neuf = if pose { m | ap::GESTE } else { m & !ap::GESTE };
            if neuf != m {
                self.world.set(p, b, neuf);
            }
            if t == 0 {
                self.atelier.automates.remove(&p);
            } else {
                self.atelier.automates.insert(p, t);
            }
        }
    }

    /// L'horloge de clocher donne le reiseki pendant les premieres minutes de son heure, et remonte les automates
    /// voisins quand elle se met a sonner.
    fn tick_horloges(&mut self) {
        let ici = hl::heure(self.time);
        let liste: Vec<([i32; 3], shared::blocks::B, u8)> = self.world.signal.iter().filter_map(|p| self.world.get(*p).filter(|x| matches!(x.0, ap::HORLOGE_CLOCHER | ap::HORLOGE_GARE)).map(|x| (*p, x.0, x.1))).collect();
        for (p, b, m) in liste {
            // Sur la Terre, chaque horloge est a l'heure legale de sa ville.
            let (h, mn) = if shared::terre::globe(self.dim) { hl::heure(self.heure_legale(p.map(|v| v as f64)).0) } else { ici };
            // L'horloge de gare (M14) sonne chaque heure pleine : toutes celles d'un monde a la fois.
            let sonne = if b == ap::HORLOGE_GARE { mn < 2 } else { hl::sonne_a(m, h, mn) };
            if sonne == (m & hl::SONNE != 0) {
                continue;
            }
            self.world.set(p, b, if sonne { m | hl::SONNE } else { m & !hl::SONNE });
            self.world.signal_dirty = true;
            if sonne {
                self.sound(p, shared::proto::sound::BONSHO, 0);
                let voisins: Vec<[i32; 3]> = (-2..=2).flat_map(|x| (-2..=2).flat_map(move |y| (-2..=2).map(move |z| [p[0] + x, p[1] + y, p[2] + z]))).filter(|q| self.world.get(*q).is_some_and(|x| x.0 == ap::AUTOMATE_FIGURE)).collect();
                for q in voisins {
                    self.remonter(q);
                }
            }
        }
    }

    /// La montre a repetition, qu'on la tienne ou qu'elle soit dans le sac : a chaque heure, dans le noir, elle sonne
    /// l'heure ; une heure avant la nuit, elle sonne pour qu'on rentre.
    fn tick_repetitions(&mut self) {
        let porteurs: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.inv.iter().flatten().any(|s| s.id == ap::MONTRE_REPETITION)).map(|(id, _)| *id).collect();
        self.atelier.montres.retain(|id, _| porteurs.contains(id));
        for id in porteurs {
            let Some((temps, jour)) = self.heure_de(id) else { continue };
            let (h, _) = hl::heure(temps);
            let (avant, averti) = self.atelier.montres.get(&id).copied().unwrap_or((h, u64::MAX));
            let Some(c) = self.clients.get(&id) else { continue };
            let pieds = [c.pos[0].floor() as i32, (c.pos[1] + 1.0).floor() as i32, c.pos[2].floor() as i32];
            let jour_du_pays = shared::terre::jour(c.dim);
            if h != avant {
                let (ciel, lampes) = self.light_levels(pieds, true, 0);
                let noir = ciel.saturating_sub(self.sky_darken()).max(lampes) < 5;
                if noir {
                    self.sonner(id, hl::coups(h));
                    self.info(id, &format!("La montre sonne {} coups", hl::coups(h)));
                }
            }
            let mut averti = averti;
            if jour_du_pays && averti != jour && (hl::AVANT_LA_NUIT..0.5).contains(&temps) {
                averti = jour;
                self.sonner(id, 3);
                self.info(id, "La montre sonne : la nuit tombe dans une heure");
            }
            self.atelier.montres.insert(id, (h, averti));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use shared::terre::{JAPON, SUISSE, USA};

    fn joueur(srv: &mut Server, id: u32, dim: shared::terre::Terre, pos: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, pos);
        (c.ready, c.dim, c.name, c.account) = (true, dim, format!("J{id}"), [id as u8; 16]);
        srv.clients.insert(id, c);
        rx
    }

    fn infos(rx: &std::sync::mpsc::Receiver<ServerMsg>) -> Vec<String> {
        rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect()
    }

    fn sol(srv: &mut Server) {
        for c in -1..=1 {
            for d in -1..=1 {
                srv.world.ensure((c, d));
            }
        }
        for x in -8..8 {
            for z in -8..8 {
                srv.world.set([x, 299, z], STONE, 0);
                for y in 300..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
    }

    /// M6 : l'etabli d'horloger monte la montre piece par piece ; elle porte le nom de son fabricant. Un etabli ordinaire
    /// n'en fait rien.
    #[test]
    fn la_montre_se_monte_sur_l_etabli_et_se_signe() {
        let mut srv = Server::new(3, None);
        sol(&mut srv);
        let dim = srv.dim;
        let _rx = joueur(&mut srv, 1, dim, [0.5, 300.0, 0.5]);
        let grille = [Some(Stack::new(ap::VERRE_CRISTAL, 1)), Some(Stack::new(ap::CADRAN, 1)), None, Some(Stack::new(ap::MOUVEMENT, 1)), Some(Stack::new(ap::BOITIER, 1)), None, None, None, None];
        // Sur un etabli ordinaire : rien.
        assert_eq!(shared::craft::result_at(&grille, false, None), None);
        srv.world.set([1, 300, 0], ap::ETABLI_HORLOGER, 0);
        assert!(srv.poste_use(1, [1, 300, 0], ap::ETABLI_HORLOGER));
        let c = srv.clients.get_mut(&1).unwrap();
        assert_eq!((c.window, c.poste), (Win::Table, Some(ap::ETABLI_HORLOGER)));
        c.craft = grille;
        let st = srv.craft_once(1).expect("une montre");
        assert_eq!(st.id, ap::MONTRE_POCHE);
        assert_eq!(srv.shown_name(&st), "Montre de poche signée J1");
        // Le mouvement, piece par piece : l'echappement sur le rouage, sur le ressort.
        let c = srv.clients.get_mut(&1).unwrap();
        c.craft = [Some(Stack::new(ap::ECHAPPEMENT, 1)), None, None, Some(Stack::new(ap::ROUAGE, 1)), None, None, Some(Stack::new(ap::RESSORT, 1)), None, None];
        assert_eq!(srv.craft_once(1).map(|s| (s.id, s.name)), Some((ap::MOUVEMENT, 0)));
    }

    /// M6 : la montre est juste dans les trois pays. Trois joueurs, un par pays, a la meme heure du jeu : chacun lit
    /// l'heure du sien.
    #[test]
    fn la_montre_dit_l_heure_du_pays_ou_l_on_est() {
        let mut srv = Server::new(3, None);
        srv.dim = JAPON;
        srv.time = 0.25;
        let mut rx = Vec::new();
        for (id, dim) in [(1, JAPON), (2, USA), (3, SUISSE)] {
            rx.push(joueur(&mut srv, id, dim, [0.5, 300.0, 0.5]));
            srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(ap::MONTRE_POCHE, 1));
            assert!(srv.montre(id));
        }
        assert_eq!(infos(&rx[0]), vec!["12 h 00 (Japon)".to_string()]);
        assert_eq!(infos(&rx[1]), vec!["0 h 00 (USA)".to_string()]);
        assert_eq!(infos(&rx[2]), vec!["4 h 00 (Suisse)".to_string()]);
        // La montre a lune : la pleine lune est la premiere nuit de chaque cycle de huit jours.
        srv.day = 3;
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::MONTRE_LUNE, 1));
        assert!(srv.montre(1));
        assert_eq!(infos(&rx[0]), vec!["12 h 00 (Japon) — Pleine lune dans 5 jours".to_string()]);
    }

    /// M6 : l'horloge de clocher donne le reiseki a l'heure choisie, et fait refaire son geste a l'automate voisin.
    #[test]
    fn l_horloge_de_clocher_sonne_a_son_heure() {
        let mut srv = Server::new(3, None);
        sol(&mut srv);
        let dim = srv.dim;
        let _rx = joueur(&mut srv, 1, dim, [0.5, 300.0, 0.5]);
        let (h, a) = ([0, 300, 0], [1, 300, 0]);
        srv.world.set(h, ap::HORLOGE_CLOCHER, hl::avec_heure(0, 6));
        srv.world.set(a, ap::AUTOMATE_FIGURE, 0);
        for _ in 0..3 {
            srv.poste_use(1, h, ap::HORLOGE_CLOCHER);
        }
        let m = srv.world.get(h).unwrap().1;
        assert_eq!(hl::heure_choisie(m), 9);
        // 8 h 30 : rien ; 9 h : elle sonne ; 9 h 10 : plus.
        for (temps, sonne) in [(2.5 / 24.0, false), (3.0 / 24.0, true), (3.0 / 24.0 + 0.007, false)] {
            srv.time = temps;
            srv.tick = 20 * (1 + (temps * 1000.0) as u64);
            srv.tick_horlogerie();
            let get = |q: [i32; 3]| srv.world.get(q).unwrap_or((AIR, 0));
            assert_eq!(srv.world.get(h).unwrap().1 & hl::SONNE != 0, sonne, "a {temps}");
            assert_eq!(shared::signal::emit_to(&get, h, [0, 1, 0]) == 15, sonne);
            if sonne {
                assert!(srv.atelier.automates.contains_key(&a), "l'automate se remonte");
            }
        }
        // L'automate change de pose, puis s'arrete.
        let mut poses = HashSet::new();
        for t in 0..GESTE + 5 {
            srv.tick = 1000 + t as u64;
            srv.tick_automates();
            poses.insert(srv.world.get(a).unwrap().1 & ap::GESTE);
        }
        assert_eq!(poses.len(), 2);
        assert_eq!(srv.world.get(a).unwrap().1 & ap::GESTE, 0);
        assert!(srv.atelier.automates.is_empty());
    }
}
