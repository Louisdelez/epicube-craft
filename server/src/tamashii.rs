//! Les blocs des âmes côté serveur (G4 ; les règles dans `shared::tamashii`) :
//! - le foyer irori, ordinaire ou d'onibi, se pose allumé ; la pelle ou l'eau jetée l'éteignent (ce qui cuisait
//!   tombe), le briquet, le hidama ou une flèche enflammée le rallument (CampfireBlock) ;
//! - le tōrō de rappel se charge d'un bloc de braise (quatre fois au plus) ; chargé, il garde le point de
//!   réapparition dans Yomi et y ramène, une charge par retour ; ailleurs qu'à Yomi, il explose (RespawnAnchorBlock).
use super::*;
use shared::proto::sound;
use shared::tamashii::{self as tm, ANCHOR};

/// Le monde ou le tōrō de rappel sert : Yomi.
pub(crate) const ANCHOR_DIM: shared::terre::Terre = shared::terre::YOMI;

/// Ce que brule un petit feu de foyer (W) : un kilo et demi de bois par heure.
const FEU: f64 = 6000.0;
/// Ce qu'un foyer tient de bois (J) : six kilos.
const PLEIN: f64 = 96e6;

fn fichier(dir: &std::path::Path, quoi: &str, dim: shared::terre::Terre) -> std::path::PathBuf {
    dir.join(format!("{quoi}-{dim}.txt"))
}
/// Un nombre par case du monde : le bois des `foyers`, la date des `composts`.
pub(crate) fn ecrire_des_cases(dir: &std::path::Path, quoi: &str, dim: shared::terre::Terre, l: &HashMap<[i32; 3], f64>) {
    let mut v: Vec<_> = l.iter().collect();
    v.sort_unstable_by_key(|x| *x.0);
    let t: String = v.iter().map(|(p, j)| format!("{} {} {} {j:.2}\n", p[0], p[1], p[2])).collect();
    crate::disque::ecrire_en_gardant_plus_tard(fichier(dir, quoi, dim), t.into_bytes());
}
pub(crate) fn lire_des_cases(dir: &std::path::Path, quoi: &str, dim: shared::terre::Terre) -> HashMap<[i32; 3], f64> {
    let lu = crate::disque::lire(&fichier(dir, quoi, dim), |octets| {
        let mut v = HashMap::new();
        for l in std::str::from_utf8(octets).ok()?.lines().filter(|l| !l.trim().is_empty()) {
            let n: Vec<f64> = l.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
            let [x, y, z, j] = n[..] else { return None };
            v.insert([x as i32, y as i32, z as i32], j);
        }
        Some(v)
    });
    if let crate::disque::Lu::Bon(v) = lu { v } else { HashMap::new() }
}

impl Server {
    /// Une fois par seconde, chaque foyer allume mange son bois, au temps du monde ; le dernier brule, il s'eteint.
    pub(crate) fn tick_foyers(&mut self) {
        if self.tick % TPS as u64 != 7 || self.world.foyers.is_empty() {
            return;
        }
        let j = FEU * self.echelle();
        for p in self.world.foyers.keys().copied().collect::<Vec<_>>() {
            match self.world.get(p) {
                Some((b, m)) if tm::is_irori(b) => {
                    let reste = self.world.foyers.get_mut(&p).expect("un foyer");
                    if m & 1 == 1 {
                        *reste = (*reste - j).max(0.0);
                        if *reste == 0.0 {
                            self.douse_irori(p);
                        }
                    }
                }
                Some(_) => {
                    self.world.foyers.remove(&p);
                }
                None => {}
            }
        }
    }
    /// Allume ce foyer avec la flamme que l'on porte : un briquet, un silex ou une torche.
    pub(crate) fn allumer_le_foyer(&mut self, id: u32, p: [i32; 3]) -> bool {
        let Some(la) = self.world.foyers.get(&p).copied() else { return false };
        let dit = shared::usa::dits::dit;
        if la <= 0.0 {
            self.info(id, &dit("Rien n'y brûle : mets du charbon ou du bois dans son foyer.", &[]));
            return true;
        }
        let Some(flamme) = self.une_flamme(id) else {
            self.info(id, &dit("Il faut une flamme : un briquet, un silex ou une torche.", &[]));
            return true;
        };
        if self.light_candle(p) {
            if let Some(k) = flamme {
                self.main_a(id, k, |srv, st| if st.id == shared::items::LIGHTER { srv.wear_held(id) });
            }
        }
        true
    }
    /// Met ce que l'on tient dans ce foyer, s'il brule. Vrai si l'on y a mis quelque chose, ou si le foyer est plein.
    pub(crate) fn nourrir_le_foyer(&mut self, id: u32, p: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let j = shared::craft::fuel(st.id) * shared::craft::FOYER;
        let Some(la) = self.world.foyers.get(&p).copied().filter(|_| j > 0.0 && !shared::craft::grills(st.id)) else { return false };
        // (Un gros tronc ne se met pas dans un foyer : on y met ce qu'il en tient.)
        if la >= PLEIN * 0.95 {
            self.info(id, &shared::usa::dits::dit("Le foyer est plein : il brûlera encore {} h.", &[&format!("{:.0}", la / FEU / 3600.0)]));
            return true;
        }
        let neuf = (la + j).min(PLEIN);
        self.world.foyers.insert(p, neuf);
        if self.clients[&id].mode != shared::rules::CREATIVE {
            self.consume_held(id);
        }
        self.info(id, &shared::usa::dits::dit("Du bois pour {} h de feu.", &[&format!("{:.1}", neuf / FEU / 3600.0)]));
        self.sound(p, sound::BLOC, sound::BLOC_COMPOST_COUCHE);
        true
    }

    /// Rallume un foyer irori eteint. Vrai s'il s'est allume.
    pub(crate) fn light_irori(&mut self, p: [i32; 3]) -> bool {
        match self.world.get(p) {
            // Sans bois, rien a allumer.
            Some((b, m)) if tm::is_irori(b) && m & 1 == 0 && !self.world.wet(p) && self.world.foyers.get(&p).is_none_or(|j| *j > 0.0) => {
                self.world.set(p, b, m | 1);
                self.sound(p, sound::TAMASHII, 0);
                true
            }
            _ => false,
        }
    }

    /// Eteint un foyer irori allume (CampfireBlock.dowse) : ce qui cuisait tombe. Vrai s'il s'est eteint.
    pub(crate) fn douse_irori(&mut self, p: [i32; 3]) -> bool {
        match self.world.get(p) {
            Some((b, m)) if tm::is_irori(b) && m & 1 == 1 => {
                self.world.set(p, b, m & !1);
                if let Some(grid) = self.world.irori.remove(&p) {
                    for (st, _) in grid {
                        self.drop_at_block(p, st);
                    }
                }
                self.sound(p, sound::TAMASHII, 1);
                true
            }
            _ => false,
        }
    }

    /// Un clic droit sur le tōrō de rappel (RespawnAnchorBlock.useItemOn et useWithoutItem) : faux s'il ne fait rien
    /// (vide, sans braise en main).
    pub(crate) fn anchor_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (held, creative) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE);
        let charge = tm::charge(m);
        // Le bloc de braise le charge, jusqu'a quatre.
        if held.is_some_and(|s| s.id == blocks::EMBER as items::Id) && charge < tm::MAX_CHARGE {
            self.world.set(pos, ANCHOR, charge + 1);
            if !creative {
                self.consume_held(id);
            }
            self.sound(pos, sound::TAMASHII, 2);
            if charge + 1 == tm::MAX_CHARGE {
                self.emaki_event(id, shared::emaki::ev::CHARGE_ANCHOR);
            }
            return true;
        }
        if charge == 0 {
            return false;
        }
        if self.dim != ANCHOR_DIM {
            self.anchor_blow(pos);
            return true;
        }
        let spot = anchor_spot(pos);
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let fresh = c.home != Some(spot) || c.home_dim != ANCHOR_DIM;
        c.home = Some(spot);
        c.home_dim = ANCHOR_DIM;
        let fresh = fresh || self.forced_spawn(id).is_some();
        self.forget_forced_spawn(id);
        if fresh {
            self.info(id, "Point de réapparition défini");
            self.sound(pos, sound::TAMASHII, 3);
        }
        true
    }

    /// Le tōrō de rappel ailleurs qu'a Yomi : il part et explose, puissance 5, avec le feu ; de l'eau a cote, le
    /// souffle n'abime rien autour (RespawnAnchorBlock.explode).
    pub(crate) fn anchor_blow(&mut self, pos: [i32; 3]) {
        self.world.set(pos, AIR, 0);
        let wet = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| self.world.get(shared::signal::add(pos, *d)).is_some_and(|(b, _)| b == WATER));
        self.blast = if wet { 3 } else { 0 };
        self.explode_with(Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5), 5.0, !wet);
    }

    /// Ou reapparaitre au tōrō de rappel (ServerPlayer.findRespawnAndUseSpawnBlock) : a cote de lui s'il est charge,
    /// et il perd une charge ; sinon, rien (et le joueur oublie ce point).
    pub(crate) fn anchor_respawn(&mut self, id: u32) -> Option<[f64; 3]> {
        let c = self.clients.get(&id)?;
        let home = c.home.filter(|_| c.home_dim == ANCHOR_DIM)?;
        self.enter(ANCHOR_DIM);
        let a = [home[0].floor() as i32, home[1].floor() as i32, home[2].floor() as i32];
        self.world.ensure((a[0] >> 4, a[2] >> 4));
        let found = match self.world.get(a) {
            Some((ANCHOR, m)) if tm::charge(m) > 0 => anchor_stand(self, a).map(|at| (at, m)),
            _ => None,
        };
        if let Some((at, m)) = found {
            self.world.set(a, ANCHOR, tm::charge(m) - 1);
            self.sound(a, sound::TAMASHII, 4);
            return Some(at);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.home = None;
            c.home_dim = self.naissance;
        }
        self.info(id, "Votre tōrō de rappel est vide, ou il a disparu");
        None
    }
}

/// Le point garde pour un tōrō de rappel : le milieu de son bloc.
pub(crate) fn anchor_spot(pos: [i32; 3]) -> [f64; 3] {
    [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]
}

/// Ou se tenir pres du tōrō (RespawnAnchorBlock.findStandUpPosition) : les huit cases autour, a sa hauteur, puis
/// un cran plus bas, puis un plus haut, enfin dessus ; les endroits surs d'abord.
fn anchor_stand(srv: &Server, a: [i32; 3]) -> Option<[f64; 3]> {
    const AROUND: [[i32; 2]; 8] = [[0, -1], [-1, 0], [0, 1], [1, 0], [-1, -1], [1, -1], [-1, 1], [1, 1]];
    let spots: Vec<[i32; 3]> = [0, -1, 1].iter().flat_map(|dy| AROUND.iter().map(move |o| [a[0] + o[0], a[1] + dy, a[2] + o[1]])).chain(std::iter::once([a[0], a[1] + 1, a[2]])).collect();
    [true, false].into_iter().find_map(|safe| spots.iter().find_map(|p| srv.stand_in(*p, safe)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un sol de pierre sous `y`, de l'air au-dessus, dans le monde actif.
    fn floor(srv: &mut Server, y: i32) {
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
                for dy in 0..4 {
                    srv.world.set([x, y + dy, z], AIR, 0);
                }
            }
        }
    }

    fn player(srv: &mut Server, pos: [f64; 3], dim: shared::terre::Terre, held: Option<Stack>) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, pos);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.dim = dim;
        c.inv[0] = held;
        srv.clients.insert(1, c);
    }

    /// Un vrai foyer se pose vide : il veut du bois, puis une flamme, et s'eteint quand il a tout mange.
    #[test]
    fn un_foyer_mange_son_bois() {
        let mut srv = Server::new(7, None);
        floor(&mut srv, 200);
        let (sol, p) = ([4, 199, 4], [4, 200, 4]);
        player(&mut srv, [6.5, 200.0, 4.5], 0, Some(Stack::new(blocks::IRORI as items::Id, 1)));
        assert!(srv.place(1, sol, p));
        assert_eq!(srv.world.get(p), Some((blocks::IRORI, 0)));
        let main = |srv: &mut Server, st: Option<Stack>| srv.clients.get_mut(&1).unwrap().inv[0] = st;
        main(&mut srv, Some(Stack::new(items::LIGHTER, 1)));
        assert!(srv.allumer_le_foyer(1, p));
        assert_eq!(srv.world.get(p).unwrap().1 & 1, 0, "sans bois, rien ne prend");
        main(&mut srv, Some(Stack::new(items::STICK, 1)));
        assert!(srv.nourrir_le_foyer(1, p));
        let bois = srv.world.foyers[&p];
        assert!(bois > 1e6, "{bois}");
        main(&mut srv, Some(Stack::new(items::LIGHTER, 1)));
        assert!(srv.allumer_le_foyer(1, p));
        assert_eq!(srv.world.get(p).unwrap().1 & 1, 1);
        let secondes = (bois / FEU).ceil() as u64;
        for k in 0..secondes + 1 {
            srv.tick = k * TPS as u64 + 7;
            srv.tick_foyers();
        }
        assert_eq!(srv.world.get(p).unwrap().1 & 1, 0, "il s'eteint apres {secondes} s");
    }

    /// G4 : le foyer irori ; le briquet le rallume, la pelle et l'eau l'eteignent et ce qui cuisait tombe ; allume, il
    /// brule qui marche dessus, deux points celui d'onibi.
    #[test]
    fn the_irori_is_lit_doused_and_burns() {
        let mut srv = Server::new(7, None);
        let y = 200;
        floor(&mut srv, y);
        let p = [4, y, 4];
        srv.world.set(p, tm::IRORI, 0);
        assert_eq!(blocks::emit(tm::IRORI, 0), 0);
        assert!(srv.light_candle(p), "le briquet le rallume");
        assert_eq!(srv.world.get(p), Some((tm::IRORI, 1)));
        assert_eq!(blocks::emit(tm::IRORI, 1), 10);
        srv.world.irori.insert(p, vec![(Stack::new(items::RAW_BIRD, 1), 3.0)]);
        // La pelle l'eteint : le poulet tombe.
        player(&mut srv, [8.5, y as f64, 8.5], 0, Some(Stack::new(items::TOOL_BASE + items::SHOVEL as items::Id * 4, 1)));
        assert!(srv.use_tool(1, p, [4, y + 1, 4]));
        assert_eq!(srv.world.get(p), Some((tm::IRORI, 0)));
        assert!(srv.world.irori.is_empty() && srv.drops.iter().any(|d| d.stack.id == items::RAW_BIRD));
        assert!(!srv.douse_irori(p), "deja eteint");
        // Allume, il brule qui marche dessus : deux points pour celui d'onibi.
        srv.world.set(p, tm::IRORI, 1);
        if let Some(c) = srv.clients.get_mut(&1) {
            c.pos = [4.5, y as f64 + 1.0, 4.5];
            c.on_ground = true;
        }
        srv.tick_survival();
        assert_eq!(srv.clients[&1].hp, 18.0);
        assert_eq!(srv.clients[&1].fire, 0, "il ne met pas le feu");
        // L'irori ordinaire se pose avec ses deux charbons ; au Toucher de soie, lui-meme.
        let mut rng = shared::util::Rng::new(1);
        assert_eq!(items::drops(blocks::IRORI, 1, &mut rng), vec![Stack::new(items::COAL, 2)]);
        assert_eq!(items::drops(tm::IRORI, 1, &mut rng), vec![Stack::new(shared::yomi::TAMA_TSUCHI as items::Id, 1)]);
    }

    /// G4 : le tōrō de rappel se charge de braise (quatre fois) ; a Yomi, il garde le point et y ramene, une charge
    /// par retour ; vide, il ne ramene plus ; a la surface, il explose.
    #[test]
    fn the_respawn_anchor_charges_holds_and_blows() {
        let mut srv = Server::new(7, None);
        let y = 100;
        srv.enter(ANCHOR_DIM);
        floor(&mut srv, y);
        let a = [8, y, 8];
        srv.world.set(a, ANCHOR, 0);
        player(&mut srv, [4.5, y as f64, 4.5], ANCHOR_DIM, Some(Stack::new(blocks::EMBER as items::Id, 6)));
        for k in 1..=5u8 {
            let m = srv.world.get(a).map_or(0, |x| x.1);
            assert!(srv.anchor_use(1, a, m));
            assert_eq!(srv.world.get(a), Some((ANCHOR, k.min(tm::MAX_CHARGE))));
        }
        // Quatre braises seulement : la cinquieme fois, il garde le point.
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        assert_eq!((srv.clients[&1].home, srv.clients[&1].home_dim), (Some(anchor_spot(a)), ANCHOR_DIM));
        assert_eq!(blocks::emit(ANCHOR, 4), 15);
        // Mort a la surface : on revient a Yomi, pres de lui, et il perd une charge.
        if let Some(c) = srv.clients.get_mut(&1) {
            c.dim = 0;
            c.dead = true;
        }
        srv.respawn(1);
        let c = &srv.clients[&1];
        assert_eq!(c.dim, ANCHOR_DIM);
        assert!((c.pos[0] - 8.5).abs() <= 1.0 && (c.pos[2] - 8.5).abs() <= 1.0 && (c.pos[1] - y as f64).abs() < 1.1, "{:?}", c.pos);
        srv.enter(ANCHOR_DIM);
        assert_eq!(srv.world.get(a), Some((ANCHOR, 3)));
        // Vide : on oublie le point, retour a la surface.
        srv.world.set(a, ANCHOR, 0);
        if let Some(c) = srv.clients.get_mut(&1) {
            c.dead = true;
        }
        srv.respawn(1);
        assert_eq!((srv.clients[&1].dim, srv.clients[&1].home), (0, None));
        // A la surface, il explose.
        srv.enter(0);
        floor(&mut srv, 200);
        let b = [8, 200, 8];
        srv.world.set(b, ANCHOR, 1);
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        assert!(srv.anchor_use(1, b, 1));
        assert_ne!(srv.world.get(b).map(|x| x.0), Some(ANCHOR));
        assert!(srv.clients[&1].home.is_none());
    }
}
