//! Lots C3 et C4 du plan de la Terre : ce qu'un joueur recoit d'un monde cubique. La vue est une sphere autour de lui,
//! pas un cylindre : les cubes les plus proches d'abord, mesures la ou ils sont vraiment (sur la boule pour la planete).
//! Chaque colonne envoie son toit (le plein ciel au-dessus) avant son premier cube.
use super::*;
use shared::cube::CUBES_PAYS;
use shared::fils::Urgence;
use shared::planete::mini;

/// Le temps que le fil du jeu peut passer, par tick, a charger lui-meme ce qui manque tout pres des joueurs : au-dela, ils
/// attendent la reserve plutot que de faire attendre tout le monde.
const SUR_PLACE: std::time::Duration = std::time::Duration::from_millis(3);

/// Le centre d'un cube la ou il est vraiment (en blocs).
fn centre_vrai(dim: shared::terre::Terre, k: [i32; 3]) -> Vec3 {
    let c = Vec3::new(k[0] as f64 * 16.0 + 8.0, k[1] as f64 * 16.0 + 8.0, k[2] as f64 * 16.0 + 8.0);
    if shared::terre::planete(dim) {
        mini::monde(c)
    } else {
        c
    }
}

/// Les milieux de la colonne, sur la Terre : le client en tire ses couleurs.
fn milieux(w: &World, cx: i32, cz: i32) -> Vec<u8> {
    let Some(s) = &w.terre else { return Vec::new() };
    let m = shared::planete::source::milieux_notes(cx, cz).unwrap_or_else(|| {
        let m = s.milieux(cx, cz);
        shared::planete::source::noter_milieux(cx, cz, m);
        m
    });
    m.to_vec()
}

impl Server {
    pub(crate) fn vue_cubique(&mut self, id: u32, view: i32, ghost: bool) {
        let dim = self.dim;
        let Some(c) = self.clients.get(&id) else { return };
        let pos = Vec3::from(c.pos);
        let ici = if shared::terre::planete(dim) { mini::monde(pos) } else { pos };
        let r = view.max(2) as f64 * 16.0;
        // Les toits qui ont change, pour les colonnes qu'il a.
        let changes: Vec<(i32, i32)> = self.world.cubes.toits_changes.iter().filter(|k| c.toits.contains(k)).copied().collect();
        for k in changes {
            let t = self.world.toit(k.0, k.1);
            self.clients[&id].send(ServerMsg::Toit { cx: k.0, cz: k.1, toit: shared::cube::toit_emballer(&t), milieux: milieux(&self.world, k.0, k.1) });
        }
        // La sphere voulue, du plus proche au plus loin : mesuree de nouveau quand il a bouge de plus de quatre blocs.
        let refaire = match &c.sphere {
            Some((at, v, _)) => *v != view || (Vec3::from(*at) - pos).length() > 4.0,
            None => true,
        };
        if refaire {
            let mut sphere: Vec<(i64, [i32; 3])> = Vec::new();
            // Rien hors de sa fenetre en hauteur : il ne saurait pas ou le ranger.
            let fen = c.fenetre.div_euclid(16)..c.fenetre.div_euclid(16) + CUBES_PAYS;
            let mut garder = |k: [i32; 3]| {
                let d = (centre_vrai(dim, k) - ici).length();
                if d <= r && fen.contains(&k[1]) {
                    sphere.push(((d * d) as i64, k));
                }
            };
            if shared::terre::planete(dim) {
                // La mini-planete : ses colonnes sont loin l'une de l'autre a plat, voisines sur la boule.
                for (cx, cz) in mini::chunks() {
                    for cy in 0..CUBES_PAYS {
                        garder([cx, cy, cz]);
                    }
                }
            } else {
                let n = view.max(2);
                let m = [(pos.x.floor() as i32) >> 4, (pos.y.floor() as i32).div_euclid(16), (pos.z.floor() as i32) >> 4];
                for dx in -n..=n {
                    for dy in -n..=n {
                        for dz in -n..=n {
                            garder([m[0] + dx, m[1] + dy, m[2] + dz]);
                        }
                    }
                }
            }
            sphere.sort_unstable();
            let c = self.clients.get_mut(&id).unwrap();
            c.sphere = Some((pos.to_array(), view, sphere.into_iter().map(|e| e.1).collect()));
            // Les cubes sortis de la sphere (avec une marge) s'oublient ; une colonne sans cube aussi.
            let loin = r + 32.0;
            let mut partis = Vec::new();
            let fen = c.fenetre.div_euclid(16)..c.fenetre.div_euclid(16) + CUBES_PAYS;
            c.cubes.retain(|k| {
                let garde = (centre_vrai(dim, *k) - ici).length() <= loin && fen.contains(&k[1]);
                if !garde {
                    partis.push((k[0], k[1], k[2]));
                }
                garde
            });
            if !partis.is_empty() {
                let restent: std::collections::HashSet<(i32, i32)> = c.cubes.iter().map(|k| (k[0], k[2])).collect();
                c.sent.retain(|k| restent.contains(k));
                c.toits.retain(|k| restent.contains(k));
                c.send(ServerMsg::CubesOublies { list: partis });
            }
        }
        let c = &self.clients[&id];
        let voulus: Vec<[i32; 3]> =
            c.sphere.as_ref().map(|s| s.2.iter().filter(|k| !c.cubes.contains(*k) && (!ghost || self.world.cube_charge(**k))).take(64 * CHUNKS_PER_TICK).copied().collect()).unwrap_or_default();
        self.world.ranger_cubes();
        // Le rythme suit ce que sa connexion absorbe, comme pour les colonnes ; un cube pese peu, il en part davantage.
        let budget = match &self.clients[&id] {
            c if c.batches_out >= 2 && c.chunk_rate.is_some() => 0,
            c if c.stream.is_none() => 8 * CHUNKS_PER_TICK,
            c => match c.queued.load(std::sync::atomic::Ordering::Relaxed) {
                q if q < 256 << 10 => 16 * CHUNKS_PER_TICK,
                q if q < 1 << 20 => 4 * CHUNKS_PER_TICK,
                q if q < 4 << 20 => 8,
                _ => 2,
            },
        };
        let mut prets = Vec::new();
        let mut vus = 0;
        // Ce que la reserve peut avoir a faire a la fois : assez pour que chacun avance.
        let file = 16 * CHUNKS_PER_TICK + 24 * self.clients.len().min(64);
        let seul = self.clients[&id].stream.is_none();
        // Tout pres (moins de deux cubes) : charge sur place, tant que ce tick en a le temps ; sinon, la reserve.
        for &k in &voulus {
            if prets.len() >= budget || vus >= 4 * budget {
                break;
            }
            if self.world.cubes.demandes.contains(&k) {
                continue;
            }
            vus += 1;
            let d = (centre_vrai(dim, k) - ici).length();
            if self.world.cube_a_portee(k) {
                prets.push(k);
            } else if d <= 32.0 {
                // Charge plus bas : la reserve commence les lointains pendant ce temps.
                prets.push(k);
            } else if self.world.cubes.demandes.len() < file {
                self.world.demander_cube(k, Urgence::Proche);
            }
        }
        let mut lot = 0;
        for k in prets {
            let col = (k[0], k[2]);
            if !self.world.cube_a_portee(k) {
                if !seul && self.world.cubes.sur_place >= SUR_PLACE {
                    self.world.demander_cube(k, Urgence::Urgent);
                    continue;
                }
                let t = std::time::Instant::now();
                let haut = self.world.toit(col.0, col.1).iter().copied().max().unwrap_or(i32::MIN);
                self.world.charger_cube(k);
                if k[1] * 16 <= haut {
                    self.world.octets_cube(k);
                }
                self.world.cubes.sur_place += t.elapsed();
            }
            lot += 1;
            let t = self.world.toit(col.0, col.1);
            if !self.clients[&id].toits.contains(&col) {
                let c = self.clients.get_mut(&id).unwrap();
                c.toits.insert(col);
                c.send(ServerMsg::Toit { cx: col.0, cz: col.1, toit: shared::cube::toit_emballer(&t), milieux: milieux(&self.world, col.0, col.1) });
            }
            // Lot C8 : un cube tout entier au-dessus du toit n'est que de l'air, ou le client voit deja le plein ciel : il
            // est charge ici (les corps s'y meuvent), compte comme envoye, mais ne part pas.
            let au_ciel = k[1] * 16 > t.iter().copied().max().unwrap_or(i32::MIN);
            let data = if au_ciel {
                self.world.charger_cube(k);
                None
            } else {
                Some(Vec::clone(&self.world.octets_cube(k)))
            };
            let c = self.clients.get_mut(&id).unwrap();
            c.cubes.insert(k);
            let neuve = c.sent.insert(col);
            if let Some(data) = data {
                c.send(ServerMsg::Cube { cx: k[0], cy: k[1], cz: k[2], data });
            }
            // Ses creatures a leur place du moment, quand la colonne arrive.
            if neuve {
                let c = &self.clients[&id];
                // Seule une colonne au-dela d'une arete montre des creatures d'une autre face.
                let couture = shared::terre::globe(dim) && !shared::planete::globe::sur_face(col.0 * 16, col.1 * 16);
                for m in self.mobs.iter().filter(|m| {
                    let p = if couture { c.chez_lui(m.pos) } else { m.pos };
                    (p.x.floor() as i32 >> 4, p.z.floor() as i32 >> 4) == col
                }) {
                    c.send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw });
                }
            }
        }
        let c = self.clients.get_mut(&id).unwrap();
        if lot > 0 {
            c.batches_out += 1;
            c.send(ServerMsg::ChunkBatch { n: lot });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un serveur dont le monde courant est cubique.
    fn serveur(dim: shared::terre::Terre, pos: [f64; 3], view: i32) -> (Server, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.dim = dim;
        srv.world = crate::world::World::open(7, None, dim);
        srv.world.cubique = true;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.view = view;
        c.dim = dim;
        srv.clients.insert(1, c);
        (srv, rx)
    }

    /// Ce qu'il a recu : les cubes, dans l'ordre, et les toits (qu'il garde d'un appel a l'autre).
    fn recu(rx: &std::sync::mpsc::Receiver<ServerMsg>, toits: &mut Vec<(i32, i32)>) -> (Vec<[i32; 3]>, Vec<(i32, i32, i32)>) {
        let (mut cubes, mut oublis) = (Vec::new(), Vec::new());
        for m in rx.try_iter() {
            match m {
                ServerMsg::Cube { cx, cy, cz, data } => {
                    assert!(toits.contains(&(cx, cz)), "le toit de ({cx}, {cz}) arrive avant ses cubes");
                    assert!(shared::cube::deballer(&data).is_some());
                    cubes.push([cx, cy, cz]);
                }
                ServerMsg::Toit { cx, cz, toit, .. } => {
                    assert!(shared::cube::toit_deballer(&toit).is_some());
                    assert!(toit.len() < 300, "le toit voyage emballe : {} octets", toit.len());
                    toits.push((cx, cz));
                }
                ServerMsg::CubesOublies { list } => oublis.extend(list),
                _ => {}
            }
        }
        (cubes, oublis)
    }

    /// Fait tourner le serveur jusqu'a ce que `fini` (trois minutes au plus : sur trois coeurs, la reserve n'a qu'un fil, que les
    /// essais voisins occupent aussi, et une mini-planete y prend une demi-minute).
    fn tourner(srv: &mut Server, rx: &std::sync::mpsc::Receiver<ServerMsg>, toits: &mut Vec<(i32, i32)>, mut fini: impl FnMut(&Server, &[[i32; 3]], &[(i32, i32, i32)]) -> bool) -> (Vec<[i32; 3]>, Vec<(i32, i32, i32)>) {
        let (mut cubes, mut oublis) = (Vec::new(), Vec::new());
        let t = std::time::Instant::now();
        while !fini(srv, &cubes, &oublis) && t.elapsed().as_secs() < 180 {
            srv.tick_presence();
            srv.clients.get_mut(&1).unwrap().batches_out = 0;
            let (c, o) = recu(rx, toits);
            if c.is_empty() && o.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            cubes.extend(c);
            oublis.extend(o);
        }
        (cubes, oublis)
    }

    /// Un monde cubique a plat : une sphere de cubes autour du joueur, au-dessus et au-dessous, les plus proches d'abord ;
    /// loin, ils s'oublient.
    #[test]
    fn un_monde_cubique_part_en_sphere() {
        let (mut srv, rx) = serveur(shared::terre::JAPON, [8.5, 130.0, 8.5], 3);
        let mut toits = Vec::new();
        // Il a tout ce que sa sphere demande : sur une machine lente, un tour peut ne rien apporter avant la fin.
        let (cubes, _) = tourner(&mut srv, &rx, &mut toits, |srv, _, _| {
            let c = &srv.clients[&1];
            c.sphere.as_ref().is_some_and(|s| s.2.iter().all(|k| c.cubes.contains(k)))
        });
        let ici = [0, 130 / 16, 0];
        // Le plus proche qui parte : son cube a lui est au ciel (de l'air au-dessus du toit), compte comme vu sans partir.
        assert!(srv.clients[&1].cubes.contains(&ici));
        assert!((cubes[0][1] - ici[1]).abs() <= 1 && cubes[0][0] == 0 && cubes[0][2] == 0, "le plus proche d'abord : {:?}", cubes[0]);
        let d = |k: &[i32; 3]| (0..3).map(|i| (k[i] - ici[i]).pow(2)).sum::<i32>();
        assert!(cubes.iter().all(|k| d(k) <= 4 * 4), "rien hors de la sphere");
        let vus = &srv.clients[&1].cubes;
        assert!(vus.contains(&[0, ici[1] + 2, 0]) && vus.contains(&[0, ici[1] - 2, 0]), "au-dessus et au-dessous");
        assert!(cubes.iter().all(|k| vus.contains(k)));
        // Les cubes d'air au-dessus du toit comptent comme vus, mais ne partent pas.
        let n_vus = vus.len();
        assert!(n_vus >= cubes.len());
        assert!(!cubes.contains(&[3, ici[1] + 3, 3]), "pas les coins du cube : une sphere");
        let n = cubes.len();
        assert_eq!(n, cubes.iter().collect::<std::collections::HashSet<_>>().len(), "chaque cube une fois");
        assert!(srv.world.get([8, 130, 8]).is_some() && srv.world.get([8, 130 + 80, 8]).is_none(), "le monde ne tient que ce qui est vu");
        // Il s'en va : tout ce qu'il avait s'oublie.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 130.0 + 400.0, 8.5];
        let (_, oublis) = tourner(&mut srv, &rx, &mut toits, |_, _, o| o.len() >= n_vus);
        assert_eq!(oublis.len(), n_vus);
    }

    /// La mini-planete en cubes : tous ses cubes arrivent, chacun une fois, celui du joueur d'abord.
    #[test]
    fn la_mini_planete_part_en_cubes() {
        let (mut srv, rx) = serveur(shared::terre::PLANETE, [1080.5, 165.0, 120.5], 64);
        let tous = shared::planete::mini::chunks().len() * CUBES_PAYS as usize;
        // Ceux qui partent : pas les cubes d'air au-dessus du toit de leur colonne.
        let mut hauts = std::collections::HashMap::new();
        for (cx, cz) in shared::planete::mini::chunks() {
            hauts.insert((cx, cz), srv.world.toit(cx, cz).iter().copied().max().unwrap());
        }
        let mut attendus: std::collections::HashSet<[i32; 3]> = hauts.iter().flat_map(|(&(cx, cz), &h)| (0..CUBES_PAYS).filter(move |cy| cy * 16 <= h).map(move |cy| [cx, cy, cz])).collect();
        let envoyes = attendus.len();
        assert!(envoyes < tous * 3 / 4, "{envoyes} cubes sur {tous} : le ciel ne part pas");
        let mut toits = Vec::new();
        let (cubes, _) = tourner(&mut srv, &rx, &mut toits, |_, c, _| c.len() >= envoyes);
        assert_eq!(cubes[0], [1080 >> 4, 165 / 16, 120 >> 4]);
        assert!(cubes.iter().all(|k| attendus.remove(k)), "chacun une fois, et jamais le ciel");
        assert!(attendus.is_empty(), "jamais venus : {:?}", attendus.iter().map(|k| (*k, srv.world.cubes.demandes.contains(k), srv.world.cube_a_portee(*k))).collect::<Vec<_>>());
        let t = std::time::Instant::now();
        while srv.clients[&1].cubes.len() < tous && t.elapsed().as_secs() < 180 {
            srv.tick_presence();
            srv.clients.get_mut(&1).unwrap().batches_out = 0;
            assert!(recu(&rx, &mut toits).0.is_empty(), "rien de plus ne part");
        }
        assert_eq!(srv.clients[&1].cubes.len(), tous, "tous comptent comme vus");
        assert_eq!(toits.len(), shared::planete::mini::chunks().len());
    }
}
