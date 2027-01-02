//! Les essais des coutures : la vie de part et d'autre d'une arete. Une dalle dans le ciel, a cheval sur deux faces.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;
use shared::terre::GLOBE;

const C: i32 = globe::COTE;
const Y: i32 = 9100;
const Z: i32 = 3_000_000;

fn milieu(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5)
}

/// Un joueur a trois blocs de l'arete, sur une dalle de pierre qui la franchit ; il a recu les cubes autour de lui.
fn arete() -> Option<(Server, std::sync::mpsc::Receiver<ServerMsg>)> {
    if !crate::planete::prete() {
        return None;
    }
    let mut srv = Server::new(7, None);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut c = Client::new(tx, [C as f64 - 3.0, Y as f64 + 1.0, Z as f64 + 0.5]);
    (c.ready, c.dim, c.mode, c.name) = (true, GLOBE, shared::rules::SURVIVAL, "Aiko".into());
    srv.clients.insert(1, c);
    srv.enter(GLOBE);
    assert!(srv.dim == GLOBE);
    srv.time = 0.75;
    srv.spawning = false;
    for x in -4..6 {
        for y in -2..3 {
            for z in -4..5 {
                let k = [(C >> 4) + x, (Y >> 4) + y, (Z >> 4) + z];
                srv.world.charger_cube(k);
                srv.clients.get_mut(&1).unwrap().cubes.insert(k);
            }
        }
    }
    srv.tick_coutures();
    for x in -30..80 {
        for z in -24..24 {
            srv.world.set([C + x, Y, Z + z], STONE, 0);
        }
    }
    // L'eau du dessous ne coule pas : rien ne tombe d'une dalle seche.
    srv.world.updates.clear();
    Some((srv, rx))
}

/// Une bete nee sur l'autre face vient dans la grille du joueur, et l'atteint par-dessus l'arete.
#[test]
fn une_bete_poursuit_sa_proie_par_dessus_une_arete() {
    let Some((mut srv, _rx)) = arete() else { return };
    let la = globe::vers_piece(milieu([C + 2, Y + 1, Z]), globe::piece(globe::traverser(milieu([C + 2, Y + 1, Z]), 0.0).unwrap().pos)).unwrap().pos;
    let id = srv.next_drop;
    // Un grizzly charge qui l'approche ; aucun etre invente ne nait ici.
    srv.spawn_mob(shared::usa::betes::GRIZZLY, la, 0.0, 20.0);
    let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
    // Son foyer, pour l'essai : a cinq blocs de la, sur l'autre face.
    assert_ne!(globe::piece(m.pos), (0, 0));
    srv.tick_coutures();
    let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
    assert_eq!(globe::piece(m.pos), (0, 0));
    assert!(m.pos.distance(milieu([C + 2, Y + 1, Z])) < 1.0, "{}", m.pos);
    let mut pres = f64::MAX;
    for _ in 0..300 {
        srv.tick += 1;
        srv.enter(GLOBE);
        srv.tick_coutures();
        srv.tick_mobs();
        srv.planete_tick();
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(globe::piece(m.pos), (0, 0));
        pres = pres.min(m.pos.distance(Vec3::from(srv.clients[&1].pos)));
    }
    assert!(pres < 2.0, "elle n'est venue qu'a {pres} blocs");
}

/// Un canal creuse d'une face a l'autre : l'eau le suit, puis s'arrete de travailler.
#[test]
fn une_riviere_detournee_coule_d_une_face_a_l_autre() {
    let Some((mut srv, _rx)) = arete() else { return };
    // Le canal, large de deux blocs, entre deux murs, en biais pour croiser les grilles qui ne tombent pas juste.
    for x in -12..14 {
        for z in -24..24 {
            srv.world.set([C + x, Y + 1, Z + z], if (z - x / 3).abs() <= 1 { AIR } else { STONE }, 0);
        }
    }
    for x in [-12, 13] {
        for z in -24..24 {
            srv.world.set([C + x, Y + 1, Z + z], STONE, 0);
        }
    }
    srv.world.updates.clear();
    // Trente metres cubes au bout du canal.
    for k in 0..30 {
        srv.world.verser([C - 11 + k % 6, Y + 1, Z + (k % 6 - 11) / 3], WATER, 1.0);
    }
    for _ in 0..6000 {
        srv.run_updates(1);
        if srv.world.eaux_dorment() {
            break;
        }
    }
    assert!(srv.world.eaux_dorment(), "l'eau travaille encore : {}", srv.world.eaux_actives());
    let eau = |srv: &Server, x: i32| (-24..24).any(|z| srv.world.get([C + x, Y + 1, Z + z]).unwrap().0 == WATER);
    assert!(eau(&srv, -4) && eau(&srv, 0) && eau(&srv, 2), "elle a passe l'arete");
    // La meme eau, lue sur l'autre face.
    let q = (-24..24).map(|z| [C + 1, Y + 1, Z + z]).find(|p| srv.world.get(*p).unwrap().0 == WATER).unwrap();
    let v = globe::bloc(q).unwrap();
    assert_ne!(globe::face_de_x(v[0] as f64), 0);
    srv.world.charger_cube(cle(v));
    assert_eq!(srv.world.get(v), srv.world.get(q));
}

/// Le sable au-dela de l'arete tombe une fois, et une seule, et se repose.
#[test]
fn le_sable_tombe_au_dela_de_l_arete() {
    let Some((mut srv, _rx)) = arete() else { return };
    let n = 6;
    for x in 0..n {
        srv.world.set([C + 4 + x, Y + 5, Z], SAND, 0);
    }
    let mut nes = 0;
    for _ in 0..60 {
        srv.tick += 1;
        srv.enter(GLOBE);
        srv.tick_coutures();
        let avant = srv.next_drop;
        srv.tick_updates();
        nes += srv.next_drop - avant;
        srv.tick_falling();
    }
    assert!((n as u32 - 1..=n as u32 + 1).contains(&nes), "{nes} chutes pour {n} blocs");
    assert!((0..n).all(|x| srv.world.get([C + 4 + x, Y + 5, Z]).unwrap().0 == AIR));
    let poses = (0..n).filter(|x| srv.world.get([C + 4 + x, Y + 1, Z]).unwrap().0 == SAND).count();
    assert!(poses as i32 >= n - 1, "{poses} blocs poses");
}

/// Un coffre pose au-dela de l'arete n'a qu'une adresse : ce qu'on y range s'y retrouve depuis l'autre face.
#[test]
fn un_coffre_au_dela_de_l_arete_garde_ce_qu_on_y_range() {
    let Some((mut srv, _rx)) = arete() else { return };
    srv.clients.get_mut(&1).unwrap().pos = [C as f64 - 1.5, Y as f64 + 1.0, Z as f64 + 0.5];
    let ici = (0..8).map(|i| [C + 1, Y + 1, Z + i - 4]).find(|p| globe::bloc(*p).is_some_and(|q| globe::reflets(q).contains(p))).unwrap();
    srv.world.set(ici, CHEST, 0);
    let v = globe::bloc(ici).unwrap();
    let (p0, y0) = (srv.clients[&1].pos, srv.clients[&1].yaw);
    srv.on_msg(1, ClientMsg::Use { target: Some((ici, [ici[0], ici[1] + 1, ici[2]])), hit: [128, 255, 128] });
    let c = &srv.clients[&1];
    assert_eq!((c.pos, c.yaw), (p0, y0), "il n'a pas bouge");
    assert_eq!(c.window.pos(), Some(v), "le coffre s'ouvre a sa vraie place");
    srv.tick += 1;
    srv.tick_presence();
    assert_eq!(srv.clients[&1].window.pos(), Some(v), "et ne se referme pas de lui-meme");
    srv.world.chests.get_mut(&v).unwrap()[0] = Some(Stack::new(STONE as items::Id, 1));
    srv.close_window(1);
    // Il passe sur l'autre face et le rouvre.
    let t = globe::traverser(Vec3::new(C as f64 + 2.5, Y as f64 + 1.0, ici[2] as f64 + 2.5), 0.0).unwrap();
    srv.clients.get_mut(&1).unwrap().pos = t.pos.to_array();
    srv.on_msg(1, ClientMsg::Use { target: Some((v, [v[0], v[1] + 1, v[2]])), hit: [128, 255, 128] });
    assert_eq!(srv.clients[&1].window.pos(), Some(v));
    assert!(srv.world.chests[&v][0].is_some());
}

/// Deux joueurs de part et d'autre : chacun voit l'autre a sa vraie place dans sa grille.
#[test]
fn chacun_voit_les_autres_dans_sa_grille() {
    let Some((mut srv, rx)) = arete() else { return };
    let ici = Vec3::new(C as f64 + 6.5, Y as f64 + 1.0, Z as f64 + 0.5);
    let t = globe::traverser(ici, 0.0).unwrap();
    let (tx, rx2) = std::sync::mpsc::channel();
    let mut c = Client::new(tx, t.pos.to_array());
    (c.ready, c.dim, c.name) = (true, GLOBE, "Ren".into());
    srv.clients.insert(2, c);
    rx.try_iter().for_each(drop);
    srv.broadcast(ServerMsg::PlayerPos { id: 2, pos: t.pos.to_array(), yaw: 0.0, pitch: 0.0 }, Some(2));
    let vu = rx.try_iter().find_map(|m| if let ServerMsg::PlayerPos { pos, .. } = m { Some(Vec3::from(pos)) } else { None }).unwrap();
    assert!(vu.distance(ici) < 0.5, "{vu} pour {ici}");
    // Il jette un objet : le premier le voit devant lui.
    srv.spawn_drop(t.pos, Vec3::ZERO, Stack::new(items::APPLE, 1), 1.0);
    let vus: Vec<Vec3> = [&rx, &rx2].iter().map(|r| r.try_iter().find_map(|m| if let ServerMsg::DropSpawn { pos, .. } = m { Some(Vec3::from(pos)) } else { None }).unwrap()).collect();
    assert!(vus[0].distance(ici) < 0.5 && vus[1].distance(t.pos) < 0.1);
    // Il l'entend parler, et peut le frapper.
    assert!(srv.clients[&1].chez_lui(t.pos).distance(ici) < 0.5);
}

/// Une breche au bord de la mer : l'eau entre, remplit le trou, et tout s'arrete ; l'ocean ne s'est pas mis a couler.
#[test]
fn une_digue_ouverte_ne_fait_pas_couler_la_mer() {
    let Some((mut srv, _rx)) = arete() else { return };
    // En pleine mer, au large du Portugal : un caisson de pierre vide, dont on casse un mur.
    let (x, z) = globe::colonne_de(39.0, -14.0);
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    let c = srv.clients.get_mut(&1).unwrap();
    c.pos = [x as f64, 3.0, z as f64];
    for i in 0..5 * 5 * 3 {
        srv.world.charger_cube([(x >> 4) + i % 5 - 2, i / 25 - 2, (z >> 4) + i / 5 % 5 - 2]);
    }
    for i in -6..=6i32 {
        for j in -6..=6i32 {
            for y in -8..=0i32 {
                let mur = i.abs() == 6 || j.abs() == 6 || y == -8;
                srv.world.set([x + i, y, z + j], if mur { STONE } else { AIR }, 0);
            }
        }
    }
    // Le toit de la mer est a -1 : le mur depasse d'un bloc.
    srv.run_updates(200);
    assert!(srv.world.get([x, -7, z]).unwrap().0 == AIR, "le caisson est etanche");
    srv.world.set([x + 6, -2, z], AIR, 0);
    let mut secondes = 0;
    while secondes < 900 && !(secondes > 5 && srv.world.eaux_dorment()) {
        srv.run_updates(20);
        secondes += 1;
    }
    println!("le caisson : {secondes} s, {:.2} m d'eau", srv.world.fond_total([x, -7, z]));
    assert!(srv.world.eaux_dorment(), "l'eau travaille encore : {} a {secondes} s", srv.world.eaux_actives());
    // Huit cents metres cubes par un trou d'un metre carre : des minutes, pas un instant.
    assert!((60..800).contains(&secondes), "{secondes} s");
    assert!((srv.world.fond_total([x, -7, z]) - 6.875).abs() < 0.1, "le caisson s'est rempli");
    assert!(srv.world.get([x + 20, -1, z]).unwrap().0 == WATER);
}

/// Une cuve perchee, a cheval sur deux cubes, que l'on perce a son pied : le jet tombe de dix metres.
#[test]
fn une_cuve_perchee_se_vide_sur_la_terre() {
    let Some((mut srv, _rx)) = arete() else { return };
    let (x, z) = globe::colonne_de(-20.3, -67.45);
    let (x, y, z) = (x.floor() as i32, 3653, z.floor() as i32);
    srv.clients.get_mut(&1).unwrap().pos = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
    for i in 0..5 * 5 * 5 {
        srv.world.charger_cube([(x >> 4) + i % 5 - 2, (y >> 4) + i / 25 - 1, (z >> 4) + i / 5 % 5 - 2]);
    }
    let boite = |srv: &mut Server, a: [i32; 3], b: [i32; 3], quoi: B| {
        for i in a[0]..=b[0] {
            for j in a[1]..=b[1] {
                for k in a[2]..=b[2] {
                    srv.world.set([x + i, y + j, z + k], quoi, 0);
                }
            }
        }
    };
    boite(&mut srv, [-14, 0, 2], [14, 20, 24], AIR);
    boite(&mut srv, [-5, -1, 10], [5, 13, 20], STONE);
    boite(&mut srv, [-4, 10, 11], [4, 13, 19], AIR);
    boite(&mut srv, [-4, 10, 11], [4, 12, 19], WATER);
    srv.run_updates(40);
    srv.world.set([x, y + 10, z + 10], AIR, 0);
    for s in 1..=6 {
        srv.run_updates(20);
        // Des cubes de la meme colonne, loin dessous, viennent et s'en vont : l'eau d'en haut n'en sait rien.
        for i in 0..9 {
            srv.world.charger_cube([(x >> 4) + i % 3 - 1, (y >> 4) - 6, (z >> 4) + i / 3]);
        }
        srv.world.decharger_cubes(|k| k[1] >= (y >> 4) - 3);
        let vu = |dy: i32| srv.world.get([x, y + dy, z + 9]);
        println!("a {s} s : le trou {:?}, devant {:?} {:?} {:?}, au sol {:?} ; {} en mouvement", srv.world.get([x, y + 10, z + 10]), vu(10), vu(9), vu(5), vu(0), srv.world.eaux_actives());
    }
    let sol: f64 = (-14..=14).flat_map(|i| (-4..10).map(move |k| [x + i, y, z + k])).map(|p| srv.world.fond_total(p)).sum();
    assert!(sol > 5.0, "{sol} m3 au pied");
}

/// J2 : une explosion a deux pas d'une arete creuse des deux cotes, et souffle qui se tient sur l'autre face.
#[test]
fn une_explosion_passe_l_arete() {
    let Some((mut srv, _rx)) = arete() else { return };
    for x in -4..5 {
        for z in -4..5 {
            srv.world.set([C + x, Y, Z + z], DIRT, 0);
        }
    }
    // Le joueur passe pour de bon sur l'autre face.
    let la = globe::traverser(milieu([C + 2, Y + 1, Z]), 0.0).expect("de l'autre cote").pos;
    srv.clients.get_mut(&1).unwrap().pos = la.to_array();
    let vie = srv.clients[&1].hp;
    srv.explode(milieu([C - 2, Y + 1, Z]), 4.0);
    assert!(srv.world.get([C - 2, Y, Z]).unwrap().0 == AIR && srv.world.get([C + 1, Y, Z]).unwrap().0 == AIR);
    let v = globe::bloc([C + 1, Y, Z]).unwrap();
    assert!(v[0] >= globe::PAS && srv.world.get(v).unwrap().0 == AIR, "la vraie case a saute aussi");
    assert!(srv.clients[&1].hp < vie, "souffle depuis l'autre face");
}

/// J3 : un escalier et un rail se lisent dans la grille d'ou on les regarde.
#[test]
fn un_escalier_tourne_avec_la_grille() {
    let Some((mut srv, _rx)) = arete() else { return };
    let escalier = shared::woods::id(shared::woods::STAIRS, shared::woods::HINOKI);
    let ici = (0..8).map(|i| [C + 1, Y + 1, Z + i - 4]).find(|p| globe::bloc(*p).is_some_and(|q| globe::reflets(q).contains(p))).unwrap();
    let v = globe::bloc(ici).unwrap();
    let q = globe::quarts(ici, v);
    assert_eq!((q + globe::quarts(v, ici)) & 3, 0);
    // Le quart de tour est celui de la grille : un pas en X d'ici, vu de la-bas.
    let pas = globe::vers_piece(milieu(ici), globe::piece(milieu(v))).unwrap().m * Vec3::X;
    let attendu = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z][q as usize];
    assert!(pas.dot(attendu) > 0.8, "{pas:?} {q}");
    for (b, m) in [(escalier, 0), (RAIL, 16), (RAIL, 1)] {
        srv.world.set(ici, b, m);
        assert_eq!(srv.world.get(ici), Some((b, m)));
        assert_eq!(srv.world.get(v), Some((b, shared::hinagata::turn_couture(b, m, q))));
    }
}

/// Le joueur assis suit son vehicule, comme le fait son client.
fn conduire(srv: &mut Server, v: u32, tours: usize) -> (Vec3, usize) {
    let mut passages = 0;
    for _ in 0..tours {
        srv.tick += 1;
        srv.enter(GLOBE);
        srv.tick_coutures();
        srv.tick_seats();
        srv.tick_mobs();
        let (m, c) = (srv.mobs.iter().find(|m| m.id == v).expect("le vehicule"), &srv.clients[&1]);
        assert!(m.ride.seats.first() == Some(&crate::bateau::Seat::Player(1)), "il est toujours assis");
        let avant = globe::piece(Vec3::from(c.pos));
        let (p, yaw) = (c.chez_lui(m.pos), c.yaw);
        srv.on_pos(1, p.to_array(), yaw, 0.0, true);
        passages += (globe::piece(Vec3::from(srv.clients[&1].pos)) != avant) as usize;
    }
    (globe::monde(srv.mobs.iter().find(|m| m.id == v).unwrap().pos), passages)
}

/// J3 : un bateau que l'on pilote passe l'arete avec son pilote, et file droit.
#[test]
fn un_bateau_passe_l_arete() {
    let Some((mut srv, _rx)) = arete() else { return };
    for x in -14..76 {
        for z in -9..10 {
            srv.world.set([C + x, Y, Z + z], STONE, 0);
            let bord = x == -14 || x == 75 || z == -9 || z == 9;
            srv.world.set([C + x, Y + 1, Z + z], if bord { STONE } else { WATER }, 0);
        }
    }
    srv.world.updates.clear();
    let depart = Vec3::new((C - 8) as f64, Y as f64 + 1.9, Z as f64 + 0.5);
    let v = srv.spawn_boat(depart, std::f64::consts::FRAC_PI_2).unwrap();
    srv.set_ride(1, Some(v));
    // (Deux metres par seconde, en forcant sur les rames : trente secondes.)
    srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD | shared::proto::steer::SPRINT;
    let (la, n) = conduire(&mut srv, v, 600);
    let d = la - globe::monde(depart);
    let droit = globe::repere(depart).x_axis.normalize();
    assert!(n == 1 && d.length() > 45.0, "{n} passage, {} m", d.length());
    assert!(d.normalize().dot(droit) > 0.97, "il a devie : {}", d.normalize().dot(droit));
}

/// J3 : un wagonnet lance suit ses rails par-dessus l'arete.
#[test]
fn un_wagonnet_passe_l_arete() {
    let Some((mut srv, _rx)) = arete() else { return };
    for x in -20..78 {
        srv.world.set([C + x, Y + 1, Z], RAIL, 0);
    }
    srv.world.updates.clear();
    let depart = milieu([C - 6, Y + 1, Z]);
    let v = srv.spawn_vehicle(mk::CART, depart, std::f64::consts::FRAC_PI_2).unwrap();
    srv.set_ride(1, Some(v));
    srv.mobs.iter_mut().find(|m| m.id == v).unwrap().vel = Vec3::X * 8.0;
    let (la, n) = conduire(&mut srv, v, 160);
    let d = (la - globe::monde(depart)).length();
    assert!(n == 1 && d > 42.0, "{n} passage, {d} m");
}

/// La place d'un joueur part tout de suite vers ses voisins, meme sur l'autre face, et toutes les cinq secondes au loin.
#[test]
fn les_places_vont_vite_aux_voisins_et_lentement_au_loin() {
    let Some((mut srv, rx)) = arete() else { return };
    let mut gens = vec![rx];
    let la = globe::traverser(milieu([C + 200, Y + 1, Z]), 0.0).unwrap().pos;
    assert_ne!(globe::piece(la), (0, 0));
    for (id, p) in [(2, la), (3, milieu([C - 5000, Y, Z])), (4, milieu([C / 2, Y, Z]))] {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, p.to_array());
        (c.ready, c.dim) = (true, GLOBE);
        srv.clients.insert(id, c);
        gens.push(rx);
    }
    let mut recus = [0; 4];
    for tour in 0..200 {
        srv.tick = tour;
        srv.clients.get_mut(&1).unwrap().moved = true;
        srv.dire_les_places();
        for (k, rx) in gens.iter().enumerate() {
            recus[k] += rx.try_iter().filter(|m| matches!(m, ServerMsg::PlayerPos { id: 1, .. })).count();
        }
    }
    assert_eq!(recus, [0, 200, 2, 2]);
}

/// A beaucoup de joueurs, les colonnes vivent chacune leur tour, au meme rythme : le temps passe dans chacune est le meme.
#[test]
fn la_vie_va_au_meme_rythme_a_beaucoup() {
    let Some((mut srv, _rx)) = arete() else { return };
    let mut boites = Vec::new();
    let temps = |srv: &mut Server| {
        srv.world.inhabited.clear();
        for tour in 0..40 {
            srv.tick = tour;
            srv.random_ticks();
        }
        srv.world.inhabited.iter().map(|(k, t)| (*k, *t)).collect::<std::collections::BTreeMap<_, _>>()
    };
    let seul = temps(&mut srv);
    assert!(!seul.is_empty() && seul.values().all(|t| *t == 40));
    for id in 2..30 {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, srv.clients[&1].pos);
        (c.ready, c.dim) = (true, GLOBE);
        srv.clients.insert(id, c);
        boites.push(rx);
    }
    assert_eq!(temps(&mut srv), seul);
}

/// Sur la Terre, la neige s'epaissit tant qu'il neige, jusqu'au metre d'une case.
#[test]
fn la_neige_s_epaissit() {
    let Some((mut srv, _rx)) = arete() else { return };
    let (x, z) = (C - 5, Z);
    srv.weather.clear_t = 1000;
    srv.precipitate(x, Y, z, 1e9);
    assert_eq!(srv.world.get([x, Y + 1, z]).unwrap().0, AIR, "il fait beau");
    (srv.weather.clear_t, srv.weather.rain) = (0, true);
    srv.precipitate(x, Y, z, 1e9);
    assert_eq!(srv.world.get([x, Y + 1, z]), Some((SNOW_LAYER, 0)), "a neuf kilometres, il neige");
    for _ in 0..12 {
        srv.precipitate(x, Y + 1, z, 1e9);
    }
    assert_eq!(srv.world.get([x, Y + 1, z]), Some((SNOW_LAYER, 7)));
}
