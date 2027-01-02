//! Les tas, et ce qu'un corps porte.
use super::*;
use shared::blocks::{CHEST, DIRT, STONE};
use shared::items::{self as it, Id};
use std::sync::mpsc;

fn plaine() -> (Server, P3) {
    let mut srv = Server::new(7, None);
    for k in 0..25 {
        srv.world.ensure((k % 5 - 2, k / 5 - 2));
    }
    for x in -20..=20 {
        for z in -20..=20 {
            srv.world.set([x, 299, z], STONE, 0);
            for y in 300..=312 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
    }
    srv.world.updates.clear();
    (srv, [0, 300, 0])
}
fn quelqu_un(srv: &mut Server, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
    let (tx, rx) = mpsc::channel();
    let mut c = Client::new(tx, pos);
    (c.ready, c.on_ground, c.dim, c.mode) = (true, true, srv.dim, shared::rules::SURVIVAL);
    srv.clients.insert(1, c);
    rx
}
fn tour(srv: &mut Server) {
    srv.tick += 1;
    srv.tick_drops();
    srv.tick_tas();
    srv.regler_le_corps(1);
}
fn geste(srv: &mut Server, p: P3, geste: u8) {
    srv.on_msg(1, ClientMsg::Tas { target: ([p[0], p[1] - 1, p[2]], p), hit: [128, 255, 128], geste });
    srv.regler_le_corps(1);
}
fn total(srv: &Server) -> f64 {
    srv.world.tas.l.values().map(|t| t.kg).sum()
}
fn st(b: u32, n: u8) -> Stack {
    Stack::new(b as Id, n)
}

/// Un bloc de pierre se casse, se porte par morceaux, se verse plus loin, et s'y reforme : pas un gramme de perdu.
#[test]
fn un_bloc_de_pierre_voyage_par_morceaux() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    srv.world.set(o, STONE, 0);
    srv.break_block(o, true);
    let casse = shared::pesee::kilos(&srv.world.tas.l[&o].de);
    assert!((total(&srv) - casse).abs() < 1e-6 && srv.drops.is_empty(), "un tas, pas un objet");
    let but = [2, 300, 0];
    let mut voyages = 0;
    while srv.world.get(but).unwrap().0 == AIR && voyages < 100 {
        geste(&mut srv, o, pt::PRENDRE);
        let c = &srv.clients[&1];
        assert!(pt::va(&c.corps()) && (pt::kilos(&c.corps()) > 20.0 || !srv.world.tas.l.contains_key(&o)), "{:?}", pt::kilos(&c.corps()));
        geste(&mut srv, but, pt::VERSER);
        voyages += 1;
    }
    println!("{voyages} voyages pour {casse:.0} kg");
    assert!((44..60).contains(&voyages), "{voyages}");
    assert_eq!(srv.world.get(but).unwrap().0, srv.world.tas.l.get(&o).map_or(shared::blocks::COBBLE, |t| t.de.id as u32));
    let reste = total(&srv) + pt::kilos(&srv.clients[&1].corps());
    assert!(reste < 0.2, "{reste} kg restent");
}

/// Sept pommes oubliees cinq minutes dans l'herbe de la Terre font un tas de sept pommes, pas d'une.
#[test]
fn rien_ne_se_perd_de_ce_qu_on_oublie() {
    let (mut srv, _) = plaine();
    srv.dim = shared::terre::GLOBE;
    let pommes = Stack::new(it::APPLE, 7);
    srv.spawn_drop(Vec3::new(0.5, 300.0, 0.5), Vec3::ZERO, pommes, 0.5);
    srv.drops[0].age = 299.9;
    for _ in 0..8 {
        srv.tick_drops();
    }
    assert!(srv.drops.is_empty() && (total(&srv) - 7.0 * shared::pesee::kilos(&pommes)).abs() < 1e-6, "{} kg, {:?}", total(&srv), srv.drops.len());
}

/// Des pommes qui se touchent ne font qu'un tas, et les joueurs savent combien elles sont ; deux matelas restent deux.
#[test]
fn ce_qui_est_petit_se_tasse_et_se_compte() {
    let (mut srv, _) = plaine();
    let rx = quelqu_un(&mut srv, [9.5, 300.0, 0.5]);
    let grand = (256..it::APPLE + 400).map(|id| st(id, 1)).find(|s| !shared::taille::ensemble(s, 2) && shared::items::max_stack(s.id) > 1 && !pt::lourd(s));
    for k in 0..4 {
        srv.spawn_drop(Vec3::new(0.3 + k as f64 * 0.1, 300.0, 0.5), Vec3::ZERO, Stack::new(it::APPLE, 1), 0.0);
        if let Some(g) = grand {
            srv.spawn_drop(Vec3::new(4.3 + k as f64 * 0.1, 300.0, 0.5), Vec3::ZERO, g, 0.0);
        }
    }
    for _ in 0..6 {
        tour(&mut srv);
    }
    let pommes: Vec<u8> = srv.drops.iter().filter(|d| d.stack.id == it::APPLE).map(|d| d.stack.n).collect();
    assert_eq!(pommes, [4]);
    let dit = rx.try_iter().filter_map(|m| if let ServerMsg::DropSpawn { item: it::APPLE, n, .. } = m { Some(n) } else { None }).last();
    assert_eq!(dit, Some(4), "on a redit combien elles sont");
    if let Some(g) = grand {
        println!("grand : {} {:?}", it::name(g.id), shared::taille::boite(&g));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == g.id).count(), 4);
    }
}

/// Un bloc que l'on vient de casser se redresse sur place ; deux tas ne se melent pas ; un tas tombe si son sol s'en va.
#[test]
fn un_tas_se_dresse_tombe_et_ne_se_mele_pas() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    srv.mettre_en_tas(o, st(DIRT, 1), 1600.0);
    geste(&mut srv, o, pt::DRESSER);
    assert!(srv.world.get(o).unwrap().0 == DIRT && srv.world.tas.l.is_empty(), "{:?}", srv.world.tas.l);
    srv.world.set(o, AIR, 0);
    srv.mettre_en_tas(o, st(DIRT, 1), 300.0);
    srv.mettre_en_tas(o, st(STONE, 1), 5300.0);
    assert_eq!(srv.world.tas.l.len(), 3, "{:?}", srv.world.tas.l);
    assert!((total(&srv) - 5600.0).abs() < 1e-6);
    geste(&mut srv, o, pt::DRESSER);
    assert!(srv.world.get(o).unwrap().0 == AIR, "il en manque");
    srv.world.set([0, 299, 0], AIR, 0);
    srv.world.set([0, 298, 0], AIR, 0);
    (0..21).for_each(|_| tour(&mut srv));
    assert!(!srv.world.tas.l.contains_key(&o) && srv.world.tas.l.keys().any(|p| p[1] < 299), "{:?}", srv.world.tas.l);
    assert!((total(&srv) - 5600.0).abs() < 1e-6);
}

/// Ce que l'on donne de trop lourd tombe en tas ; ce que l'on ramasse s'arrete quand le corps est charge ; rien ne se perd.
#[test]
fn le_corps_ne_prend_que_ce_qu_il_porte() {
    let (mut srv, _) = plaine();
    let rx = quelqu_un(&mut srv, [0.5, 300.0, 0.5]);
    srv.give(1, st(STONE, 2));
    assert!(srv.world.tas.l.len() == 2 && srv.clients[&1].inv.iter().all(|s| s.is_none()));
    srv.give(1, st(it::IRON_INGOT, 64));
    srv.give(1, st(it::IRON_INGOT, 64));
    let porte = |srv: &Server| srv.clients[&1].inv.iter().flatten().filter(|s| s.id == it::IRON_INGOT).map(|s| s.n as u32).sum::<u32>();
    let par_terre: u32 = srv.drops.iter().map(|d| d.stack.n as u32).sum();
    assert_eq!(porte(&srv) + par_terre, 128);
    (0..60).for_each(|_| tour(&mut srv));
    assert!((30..62).contains(&porte(&srv)), "{} lingots", porte(&srv));
    assert_eq!(porte(&srv) + srv.drops.iter().map(|d| d.stack.n as u32).sum::<u32>(), 128, "rien de perdu");
    // Ce qu'un ordre lui met de force dans le sac, et qu'il ne porte pas, en retombe.
    srv.clients.get_mut(&1).unwrap().inv[20] = Some(st(DIRT, 3));
    tour(&mut srv);
    assert!(srv.clients[&1].inv[20].is_none() && (total(&srv) - 2.0 * 2650.0 - 4800.0).abs() < 1.0, "{}", total(&srv));
    // Chacun voit les tas autour de lui.
    (0..5).for_each(|_| tour(&mut srv));
    let vus: usize = rx.try_iter().map(|m| if let ServerMsg::Tas { list } = m { list.iter().filter(|x| x.1.is_some()).count() } else { 0 }).sum();
    assert!(vus >= srv.world.tas.l.len(), "{vus}");
}

/// Un sac d'avant, plein de montagnes : il ne perd rien, se vide encore, mais ne se remplit plus. Le createur, lui, porte ce qu'il veut.
#[test]
fn un_sac_d_avant_ne_perd_rien() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    srv.clients.get_mut(&1).unwrap().inv[0] = Some(st(STONE, 64));
    srv.regler_le_corps(1);
    srv.clients.get_mut(&1).unwrap().inv_dirty = true;
    tour(&mut srv);
    assert_eq!(srv.clients[&1].inv[0], Some(st(STONE, 64)));
    assert!(srv.place(1, [0, 299, 0], o), "et il se pose encore");
    tour(&mut srv);
    assert_eq!(srv.clients[&1].inv[0], Some(st(STONE, 63)));
    srv.give(1, st(it::APPLE, 3));
    assert_eq!(srv.drops.len(), 1, "mais rien n'y entre plus");
    srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
    srv.give(1, st(DIRT, 64));
    tour(&mut srv);
    assert!(srv.clients[&1].inv.iter().flatten().any(|s| *s == st(DIRT, 64)));
}

/// De la fenetre : un coffre rend ce que l'on peut porter, le reste y demeure ; du vrac s'y verse au kilo ; les outils vont a la ceinture.
#[test]
fn les_fenetres_respectent_le_corps() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    srv.world.set(o, CHEST, 0);
    srv.world.chests.insert(o, vec![None; 27]);
    srv.world.chests.get_mut(&o).unwrap()[0] = Some(st(it::IRON_INGOT, 64));
    srv.world.chests.get_mut(&o).unwrap()[1] = Some(st(it::IRON_INGOT, 64));
    srv.open_store(1, o);
    let n_de = |l: &[Slot]| l.iter().flatten().filter(|s| s.id == it::IRON_INGOT).map(|s| s.n as u32).sum::<u32>();
    for k in [0, 1] {
        srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Cont(k), vers: None, n: 255 });
        srv.regler_le_corps(1);
    }
    let (sac, coffre) = (n_de(&srv.clients[&1].inv), n_de(&srv.world.chests[&o]));
    assert!(sac + coffre == 128 && srv.drops.is_empty() && (30..62).contains(&sac) && pt::va(&srv.clients[&1].corps()), "{sac} {coffre} {}", srv.drops.len());
    // Des cailloux, au kilo : ceux du sac rejoignent ceux du coffre.
    let de = st(STONE, 1);
    srv.clients.get_mut(&1).unwrap().inv = [None; 36];
    srv.regler_le_corps(1);
    srv.world.chests.insert(o, vec![None; 27]);
    for _ in 0..3 {
        srv.clients.get_mut(&1).unwrap().inv[3] = pt::morceau(&de, 20.0);
        srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Inv(3), vers: None, n: 1 });
        srv.regler_le_corps(1);
    }
    let l = &srv.world.chests[&o];
    assert!(l.iter().flatten().count() == 1 && (pt::porte(l, &de) - 60.0).abs() < 0.01, "{l:?}");
    srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Cont(0), vers: None, n: 1 });
    let (sac, coffre) = (pt::porte(&srv.clients[&1].inv, &de), pt::porte(&srv.world.chests[&o], &de));
    assert!((sac + coffre - 60.0).abs() < 0.01 && sac > 30.0 && pt::va(&srv.clients[&1].corps()), "{sac} {coffre}");
    // Sur soi : du sac a la ceinture, ce qui y va.
    srv.close_window(1);
    srv.open_window(1, Win::Inventory);
    let pic = Stack::new(it::tool_id(it::PICK, 2), 1);
    let c = srv.clients.get_mut(&1).unwrap();
    c.inv = [None; 36];
    c.inv[20] = Some(pic);
    srv.regler_le_corps(1);
    srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Inv(20), vers: None, n: 1 });
    assert_eq!(srv.clients[&1].inv[0], Some(pic));
    srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Inv(0), vers: Some(SlotRef::Inv(4)), n: 1 });
    assert_eq!((srv.clients[&1].inv[0], srv.clients[&1].inv[4]), (None, Some(pic)));
}

/// Les tas se gardent avec le monde, et une chose a sa facon se refait telle qu'elle etait.
#[test]
fn les_tas_se_gardent() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-tas")).join(format!("tas-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    srv.world.dir = Some(dir.clone());
    let boite = Stack { name: 41, ..st(shared::blocks::KAJIBA, 1) };
    let un = shared::pesee::kilos(&boite);
    srv.mettre_en_tas(o, boite, un);
    geste(&mut srv, o, pt::PRENDRE);
    srv.save_tas();
    crate::disque::attendre();
    let (l, k) = (std::mem::take(&mut srv.world.tas).l, [2, 300, 0]);
    srv.load_tas();
    assert_eq!(srv.world.tas.l, l);
    for _ in 0..60 {
        geste(&mut srv, k, pt::VERSER);
        geste(&mut srv, o, pt::PRENDRE);
    }
    assert_eq!(srv.world.get(k).unwrap().0, shared::blocks::KAJIBA, "{:?}", srv.world.tas.l);
    let _ = std::fs::remove_dir_all(&dir);
}

/// L'atelier prend la matiere autour de lui : un tas, un coffre, une charrette ; le sac peut etre vide.
#[test]
fn l_atelier_prend_la_matiere_autour() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, [0.5, 300.0, -1.5]);
    srv.world.set(o, shared::blocks::CRAFT, 0);
    let m = shared::modeles::de(CHEST as Id).unwrap();
    let kg: f64 = m.cout.iter().map(|c| c.1).sum();
    let planche = shared::sortes::fournisseurs(m.cout[0].0)[0].0;
    let un = shared::pesee::kilos(&Stack::new(planche, 1));
    println!("un coffre : {kg:.1} kg de {} ({un:.0} kg l'un)", it::name(planche));
    // Un tiers dans un tas, un tiers dans un coffre, le reste dans la charrette.
    let part = pt::morceau(&Stack::new(planche, 1), kg / 3.0 + 0.5).unwrap();
    srv.mettre_en_tas([2, 300, 0], Stack::new(planche, 1), kg / 3.0 + 0.5);
    srv.world.set([-2, 300, 0], CHEST, 0);
    srv.world.chests.insert([-2, 300, 0], vec![Some(part)]);
    let v = srv.spawn_vehicle(shared::mobs::CHARRETTE, Vec3::new(0.5, 300.0, 2.5), 0.0).unwrap();
    assert_eq!(srv.mettre_dedans(v, part), None);
    let ordre = shared::ateliers::Ordre::Fabriquer { ouvrage: m.ouvrage().ecrire(), n: 1 };
    srv.ouvrage_msg(1, o, ordre);
    let dit: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect();
    let coffre = srv.clients[&1].inv.iter().flatten().any(|s| s.id == CHEST as Id) || srv.world.tas.l.values().any(|t| t.de.id == CHEST as Id);
    assert!(coffre, "{dit:?} {:?}", srv.world.tas.l);
    let reste = |l: &[Slot]| l.iter().flatten().map(|s| pt::matiere(s).1).sum::<f64>();
    let l = [srv.world.tas.l.values().filter(|t| t.de.id == planche).map(|t| t.kg).sum::<f64>(), reste(&srv.world.chests[&[-2, 300, 0]]), reste(&srv.world.cargo[&v])];
    assert!((l.iter().sum::<f64>() - 1.5).abs() < 0.6, "{l:?}");
}

/// La charrette suit celui qui la tire, passe les six voyages d'un bloc de pierre, et le bloc se forme ; un mur la retient, s'accroupir la lache.
#[test]
fn la_charrette_porte_une_demi_tonne() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, 1.5]);
    srv.mettre_en_tas(o, st(STONE, 1), 2650.0);
    let v = srv.spawn_vehicle(shared::mobs::CHARRETTE, Vec3::new(0.5, 300.0, 3.4), 0.0).unwrap();
    srv.vehicle_use(1, v);
    assert_eq!(srv.clients[&1].brancards, Some(v));
    let but = [0, 300, 12];
    let ou = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).unwrap().pos;
    // Pas a pas, d'un bout a l'autre.
    let marche = |srv: &mut Server, z: f64| {
        while (srv.clients[&1].pos[2] - z).abs() > 0.1 {
            let c = srv.clients.get_mut(&1).unwrap();
            c.pos[2] += (z - c.pos[2]).clamp(-0.2, 0.2);
            srv.tick_mobs();
            srv.tick_brancards();
            tour(srv);
        }
    };
    let mut voyages = 0;
    while srv.world.get(but).unwrap().0 == AIR && voyages < 20 {
        marche(&mut srv, 1.5);
        for _ in 0..30 {
            geste(&mut srv, o, pt::CHARGER);
        }
        let porte = shared::rangement::kilos(&srv.world.cargo[&v]);
        assert!(porte <= 500.01 && (porte > 499.0 || !srv.world.tas.l.contains_key(&o)), "{porte}");
        marche(&mut srv, 10.5);
        assert!((ou(&srv).z - 10.5).abs() < 2.1 && ou(&srv).distance(Vec3::from(srv.clients[&1].pos)) < 2.2, "{:?}", ou(&srv));
        geste(&mut srv, but, pt::BASCULER);
        assert!(srv.world.cargo[&v].iter().all(|s| s.is_none()));
        voyages += 1;
    }
    assert_eq!((voyages, srv.world.get(but).unwrap().0), (6, STONE), "{:?}", srv.world.tas.l);
    assert!(total(&srv) < 0.1);
    // Ce que l'on a dans les bras y va d'un clic droit, une fois les brancards laches.
    srv.clients.get_mut(&1).unwrap().sneaking = true;
    srv.tick_brancards();
    assert_eq!(srv.clients[&1].brancards, None);
    srv.clients.get_mut(&1).unwrap().sneaking = false;
    srv.clients.get_mut(&1).unwrap().inv[0] = pt::morceau(&st(DIRT, 1), 40.0);
    srv.vehicle_use(1, v);
    assert!(srv.clients[&1].inv[0].is_none() && (shared::rangement::kilos(&srv.world.cargo[&v]) - 40.0).abs() < 0.01);
    // Brisee, elle rend ce qu'elle portait et elle-meme, trop lourde pour etre un objet que l'on ramasse.
    srv.hurt_vehicle(v, 50.0, false, false);
    (0..3).for_each(|_| {
        srv.tick_mobs();
        tour(&mut srv);
    });
    assert!(!srv.mobs.iter().any(|m| m.id == v) && srv.world.tas.l.values().any(|t| t.de.id == DIRT as Id && (t.kg - 40.0).abs() < 0.01), "{:?}", srv.world.tas.l);
    assert!(srv.world.tas.l.values().any(|t| t.de.id == shared::apport::CHARRETTE), "{:?}", srv.world.tas.l);
}

/// La brouette va devant, porte cent vingt kilos, et un mur l'arrete.
#[test]
fn la_brouette_va_devant() {
    let (mut srv, _) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, 0.5]);
    let v = srv.spawn_vehicle(shared::mobs::BROUETTE, Vec3::new(0.5, 300.0, 1.8), 0.0).unwrap();
    srv.vehicle_use(1, v);
    let ou = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).unwrap().pos;
    let reste = srv.mettre_dedans(v, pt::morceau(&st(STONE, 1), 200.0).unwrap()).unwrap();
    assert!((pt::matiere(&reste).1 - 80.0).abs() < 0.01, "{reste:?}");
    for k in 0..40 {
        srv.clients.get_mut(&1).unwrap().yaw = k as f64 * 0.05;
        srv.tick_mobs();
        srv.tick_brancards();
    }
    let (p, yaw) = (ou(&srv), 39.0 * 0.05f64);
    assert!((p.x - 0.5 - yaw.sin() * 1.15).abs() < 0.05 && (p.z - 0.5 - yaw.cos() * 1.15).abs() < 0.05, "{p:?}");
    for (y, z) in (300..303).flat_map(|y| (-3..=3).map(move |z| (y, z))) {
        srv.world.set([4, y, z], STONE, 0);
    }
    srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
    for _ in 0..40 {
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos[0] = (c.pos[0] + 0.2).min(3.7);
        srv.tick_mobs();
        srv.tick_brancards();
    }
    assert!(ou(&srv).x < 3.66, "dans le mur : {:?}", ou(&srv));
}

/// Un marchand prend ce qui est verse devant l'etal, morceaux compris, et jamais plus d'une charretee.
#[test]
fn un_marchand_se_paie_du_tas() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, 0.5]);
    let charbon = Stack::new(it::COAL, 1);
    let un = shared::pesee::kilos(&charbon);
    srv.mettre_en_tas([1, 300, 0], charbon, un * 2.0 - 20.0);
    srv.clients.get_mut(&1).unwrap().inv[0] = pt::morceau(&charbon, 20.0);
    assert!(!srv.payer_autour(1, o, &[(it::COAL, 3)]), "il en manque un");
    assert!((total(&srv) - (un * 2.0 - 20.0)).abs() < 1e-6 && srv.clients[&1].inv[0].is_some(), "rien n'a bouge");
    assert!(!srv.payer_autour(1, o, &[(it::COAL, 1), (it::APPLE, 1)]), "la pomme manque");
    assert!(srv.payer_autour(1, o, &[(it::COAL, 2)]));
    assert!(total(&srv) < 0.01 && srv.clients[&1].inv[0].is_none(), "{} kg de trop", total(&srv));
    // Un coffre d'autrui, a cote, ne paie pas.
    let mut offre = shared::trade::trader_offers(7)[0];
    (offre.cost, offre.cost2) = (Stack::new(it::COAL, 15), Some(st(STONE, 20)));
    shared::trade::par_charretee(&mut offre);
    assert!(offre.cost.n as f64 * un <= 500.0 && offre.cost.n >= 1 && offre.cost2.unwrap().n == 1, "{offre:?}");
}

/// Un coffre trop lourd pour des bras se monte quand meme sur un ane : ses morceaux, main et tas reunis, le font.
#[test]
fn ce_qui_est_a_cote_compte_comme_en_main() {
    let (mut srv, _) = plaine();
    let _rx = quelqu_un(&mut srv, [0.5, 300.0, 0.5]);
    let malle = st(CHEST, 1);
    let un = shared::pesee::kilos(&malle);
    assert!(pt::lourd(&malle), "{un} kg");
    let v = srv.next_drop;
    srv.spawn_mob(shared::mobs::ROBA, Vec3::new(2.5, 300.0, 0.5), 0.0, 20.0);
    srv.mobs.iter_mut().find(|m| m.id == v).unwrap().pet.owner = Some(crate::mobs::compagnons::owner_key(&srv.clients[&1].account));
    let coffre = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).unwrap().steed.chest;
    srv.clients.get_mut(&1).unwrap().inv[0] = pt::morceau(&malle, 20.0);
    srv.avec_l_entier(1, |s| s.interact(1, v));
    assert!(!coffre(&srv), "vingt kilos de planches ne sont pas une malle");
    srv.close_window(1);
    srv.clients.get_mut(&1).unwrap().riding = None;
    srv.mobs.iter_mut().find(|m| m.id == v).unwrap().ride.seats.clear();
    srv.clients.get_mut(&1).unwrap().pos = [0.5, 300.0, 0.5];
    srv.mettre_en_tas([0, 300, 1], malle, un - 15.0);
    srv.avec_l_entier(1, |s| s.interact(1, v));
    assert!(coffre(&srv));
    let reste = total(&srv) + srv.clients[&1].inv.iter().flatten().filter_map(pt::divise).map(|x| x.1).sum::<f64>();
    assert!((reste - 5.0).abs() < 0.01, "{reste}");
}

/// La regle eteinte, tout tient dans la poche, comme dans les mini-jeux.
#[test]
fn sans_la_regle_le_sac_est_libre() {
    let (mut srv, _) = plaine();
    let rx = quelqu_un(&mut srv, [0.5, 300.0, 0.5]);
    srv.game.0[shared::gamerules::VRAI_SAC] = 0;
    srv.regler_les_sacs(None);
    assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::SacLibre { on: true })));
    srv.give(1, st(STONE, 40));
    tour(&mut srv);
    assert_eq!(it::count(&srv.clients[&1].inv, STONE as Id), 40);
    // Rallumee, on garde ce que l'on a, et rien de plus n'entre.
    srv.game.0[shared::gamerules::VRAI_SAC] = 1;
    tour(&mut srv);
    tour(&mut srv);
    assert_eq!(it::count(&srv.clients[&1].inv, STONE as Id), 40);
    srv.give(1, st(STONE, 1));
    tour(&mut srv);
    assert_eq!((it::count(&srv.clients[&1].inv, STONE as Id), srv.tombes(STONE as Id)), (40, 1));
}
