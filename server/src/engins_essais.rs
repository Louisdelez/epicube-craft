//! Les engins dans le monde : detaches, conduits, reposes, gardes.
use super::*;
use sc::exemples as ex;
use std::sync::mpsc;

/// Un sol de pierre nu et sec, de soixante metres sur soixante, et l'air au-dessus.
fn plaine() -> (Server, P3) {
    let mut srv = Server::new(7, None);
    for cx in -2..=2 {
        for cz in -2..=2 {
            srv.world.ensure((cx, cz));
        }
    }
    for x in -30..=30 {
        for z in -30..=30 {
            srv.world.set([x, 299, z], blocks::STONE, 0);
            for y in 300..=312 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
    }
    srv.world.updates.clear();
    srv.weather.rain = false;
    (srv, [0, 300, 0])
}
fn quelqu_un(srv: &mut Server, id: u32, pos: V3, tenu: Option<Stack>) -> mpsc::Receiver<ServerMsg> {
    let (tx, rx) = mpsc::channel();
    let mut c = Client::new(tx, pos);
    (c.ready, c.on_ground, c.dim, c.mode) = (true, true, srv.dim, shared::rules::SURVIVAL);
    c.inv[0] = tenu;
    srv.clients.insert(id, c);
    rx
}
fn tours(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_engins();
        if srv.tick % 2 == 0 {
            srv.tick_signal();
        }
    }
}
fn cle_() -> Option<Stack> {
    Some(Stack::new(ap::CLE_MECANICIEN, 1))
}
fn arts(srv: &Server, o: P3) -> BTreeMap<P3, u64> {
    let mut l = BTreeMap::new();
    for x in -8..=8 {
        for y in -3..=9 {
            for z in -8..=8 {
                let p = add(o, [x, y, z]);
                if srv.world.get(p).is_some_and(|b| b.0 == ap::PIECE) {
                    l.insert(p, srv.world.art(p));
                }
            }
        }
    }
    l
}

#[test]
fn une_charrette_se_detache_et_se_repose() {
    let (mut srv, o) = plaine();
    srv.poser_montage(add(o, [0, 0, 0]), ex::charrette(4, ex::roue_de_bois()));
    let avant = arts(&srv, o);
    let _rx = quelqu_un(&mut srv, 1, [2.0, 302.0, 4.0], cle_());
    let p = *avant.keys().next().unwrap();
    assert!(srv.piece_use(1, p, [0, 1, 0]));
    assert!(arts(&srv, o).is_empty(), "elle a quitte le monde");
    let v = &srv.world.science.engins[0];
    assert_eq!(v.arts.len(), avant.len());
    let (id, debut) = (v.id, v.ou());
    tours(&mut srv, 100);
    let v = srv.engin(id).unwrap();
    // Elle se pose de quelques centimetres, et s'endort.
    assert!(norme(moins(v.ou(), debut)) < 0.2, "{:?} {:?}", v.ou(), debut);
    assert!(v.sommeil > 3 && !v.bouge, "{:?} {:?}", v.sommeil, v.engin.vie.corps.v);
    // On la repose : les memes pieces, aux memes places.
    let piece = *v.arts.keys().next().unwrap();
    srv.engin_use(1, id, piece, [0, 1, 0], [0.5; 3], false);
    assert!(srv.world.science.engins.is_empty());
    assert_eq!(arts(&srv, o), avant);
    // On la detache de nouveau, on la pousse de l'epaule : elle roule.
    assert!(srv.piece_use(1, p, [0, 1, 0]));
    let c = srv.clients.get_mut(&1).unwrap();
    (c.inv[0], c.sneaking, c.yaw) = (None, true, std::f64::consts::FRAC_PI_2);
    let (id, debut) = (srv.world.science.engins[0].id, srv.world.science.engins[0].ou());
    for _ in 0..12 {
        srv.engin_use(1, id, piece, [-1, 0, 0], [0.5; 3], false);
        tours(&mut srv, 5);
    }
    let v = srv.engin(id).unwrap();
    let fait = moins(v.ou(), debut);
    assert!(fait[0] > 0.5 && fait[2].abs() < 0.3, "{fait:?}");
}

#[test]
fn on_conduit_une_voiture_electrique() {
    let (mut srv, o) = plaine();
    let base = add(o, [-20, 0, 0]);
    let c = ex::voiture_electrique(12.0);
    srv.poser_cablage(base, &c);
    let rx = quelqu_un(&mut srv, 1, [-17.0, 303.0, 3.0], cle_());
    tours(&mut srv, 4);
    let n = srv.world.science.courroies.len();
    assert_eq!(n, 1);
    let id = srv.detacher(1, add(base, [0, 1, 0])).unwrap();
    assert!(srv.world.science.courroies.is_empty());
    let v = srv.engin(id).unwrap();
    assert_eq!((v.engin.machine.courroies.len(), v.blocs.len()), (1, 3), "{:?}", v.blocs);
    // On s'assied, on prend la barre de l'essieu avant, on ferme le levier.
    srv.clients.get_mut(&1).unwrap().inv[0] = None;
    srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
    let min = [0, 0, -1];
    let ici = |p: P3| [p[0] - min[0], p[1] - min[1], p[2] - min[2]];
    srv.engin_use(1, id, ici([4, 1, 0]), [0, 1, 0], [4.5, 2.0, 1.5], false);
    assert_eq!(srv.clients[&1].riding, Some(id));
    srv.engin_use(1, id, ici([5, 0, 0]), [0, 1, 0], [5.5, 0.5, 1.5], false);
    let v = srv.engin(id).unwrap();
    assert_eq!(v.commandes.len(), 1, "l'essieu tourne sous le plancher");
    let levier = *v.blocs.iter().find(|b| b.1 .0 == blocks::LEVER).unwrap().0;
    srv.engin_use(1, id, levier, [0, 1, 0], [2.5, 4.5, 2.5], false);
    let (debut, energie) = (srv.engin(id).unwrap().ou(), |srv: &Server| srv.engin(id).unwrap().engin.machine.blocs.values().map(|b| b.energie).filter(|e| e.is_finite()).sum::<f64>());
    let plein = energie(&srv);
    tours(&mut srv, 200);
    let v = srv.engin(id).unwrap();
    let fait = moins(v.ou(), debut);
    assert!(fait[0].hypot(fait[2]) > 3.0, "elle avance : {fait:?}");
    assert!(energie(&srv) < plein - 1000.0, "ses batteries se vident");
    // Le pilote est emporte, et la mesure se lit sur ses pieces.
    let c = &srv.clients[&1];
    assert!(norme(moins(c.pos, srv.engin(id).unwrap().ou())) < 4.0);
    while rx.try_recv().is_ok() {}
    srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::MULTIMETRE, 1));
    srv.mesurer(1, sc::case_d_engin(id, ici([1, 2, 1])));
    assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Mesures { lignes, .. } if !lignes.is_empty())));
    // La barre a gauche : elle tourne a gauche (vers -Z quand on regarde +X).
    srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::LEFT;
    let cap = |srv: &Server| { let q = srv.engin(id).unwrap().engin.vie.corps.q; let d = par(&matrice(q), [1.0, 0.0, 0.0]); d[2].atan2(d[0]) };
    let a = cap(&srv);
    tours(&mut srv, 60);
    assert!(cap(&srv) < a - 0.05, "{a} {}", cap(&srv));
    eprintln!("une voiture coute {:.2} ms par battement", srv.engin(id).unwrap().cout);
    // Il descend.
    srv.quitter_engin(1, id);
    assert_eq!(srv.clients[&1].riding, None);
    assert!(srv.engin(id).unwrap().gens.is_empty());
}

#[test]
fn les_commandes_obeissent() {
    let f = [1.0, 0.0, 0.0];
    let (haut, z) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    // Une roue qui avance vers +X tourne autour de -Z.
    assert_eq!(sens(cd::PEDALES, z, f, [0.0; 3]), -1.0);
    assert_eq!(sens(cd::PEDALES, fois(z, -1.0), f, [0.0; 3]), 1.0);
    // A gauche (-Z quand on va vers +X), l'avant tourne autour de +Y ; un gouvernail de derriere, autour de -Y.
    assert_eq!(sens(cd::BARRE, haut, f, [2.0, 0.0, 0.0]), 1.0);
    assert_eq!(sens(cd::BARRE, haut, f, [-2.0, 0.0, 0.0]), -1.0);
}

#[test]
fn il_se_garde_et_revient() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-engins-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (ou, arts_, energie, courroies) = {
        let (mut srv, o) = plaine();
        srv.world.dir = Some(dir.clone());
        srv.poser_cablage(o, &ex::voiture_electrique(12.0));
        srv.relier_circuits();
        let _rx = quelqu_un(&mut srv, 1, [0.0, 303.0, 3.0], None);
        let id = srv.detacher(1, add(o, [0, 1, 0])).unwrap();
        tours(&mut srv, 20);
        srv.save_science();
        crate::disque::attendre();
        let v = srv.engin(id).unwrap();
        (v.ou(), v.arts.clone(), v.engin.machine.blocs.values().map(|b| b.energie).filter(|e| e.is_finite()).sum::<f64>(), v.engin.machine.courroies.clone())
    };
    let (mut srv, _) = plaine();
    srv.world.dir = Some(dir.clone());
    srv.poser_cablage([12, 300, 12], &ex::voiture_electrique(12.0));
    srv.world.science.lu = false;
    srv.relier_circuits();
    let v = &srv.world.science.engins[0];
    assert!(norme(moins(v.ou(), ou)) < 1e-6);
    assert_eq!((&v.arts, &v.engin.machine.courroies), (&arts_, &courroies));
    let e = v.engin.machine.blocs.values().map(|b| b.energie).filter(|e| e.is_finite()).sum::<f64>();
    assert!((e / energie - 1.0).abs() < 1e-9, "{e} {energie}");
    tours(&mut srv, 20);
    assert!(norme(moins(srv.world.science.engins[0].ou(), ou)) < 0.05);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn un_voilier_flotte_sur_un_vrai_bassin() {
    let (mut srv, o) = plaine();
    for x in -12..=12 {
        for z in -12..=12 {
            let bord = x == -12 || x == 12 || z == -12 || z == 12;
            for y in 0..5 {
                srv.world.set(add(o, [x, y, z]), if bord { blocks::STONE } else { blocks::WATER }, 0);
            }
        }
    }
    srv.world.updates.clear();
    // La coque pres de la surface, comme posee a la main dans l'eau.
    srv.poser_montage(add(o, [-3, 4, 0]), ex::voilier(true));
    let _rx = quelqu_un(&mut srv, 1, [0.0, 306.0, 4.0], cle_());
    let id = srv.detacher(1, add(o, [-1, 4, 0])).unwrap();
    // L'eau a repris sa place.
    assert_eq!(srv.world.get(add(o, [-1, 2, 0])).unwrap().0, blocks::WATER);
    tours(&mut srv, 200);
    let v = srv.engin(id).unwrap();
    let r = matrice(v.engin.vie.corps.q);
    assert!(par(&r, [0.0, 1.0, 0.0])[1] > 0.9, "il reste droit");
    assert!((v.ou()[1] - 304.5).abs() < 1.5, "{:?}", v.ou());
    assert!(!v.vue().seches.is_empty());
    eprintln!("un voilier coute {:.2} ms par battement", v.cout);
}

#[test]
fn autour_de_la_terre() {
    if !crate::planete::prete() {
        return;
    }
    // Une orbite basse, dans le jeu : le monde plat, ses bords et ses faces n'y changent rien.
    let (mut srv, _) = plaine();
    srv.enter(shared::terre::GLOBE);
    let ici = globe::a_plat(glam::DVec3::new(0.35, 0.8, 0.2).normalize() * (globe::RAYON + 300_000.0));
    let mut m = Machine::default();
    m.a_part = true;
    let plan = ex::caisson();
    m.pieces.insert([0; 3], sc::Posee::neuve(std::sync::Arc::new(sc::analyse::Analyse::de(&plan).unwrap()), 0, 288.0));
    let mut e = Engin::neuf(m, BTreeMap::new(), None, ici.to_array(), [1.0, 0.0, 0.0, 0.0]);
    // La vitesse du cercle, dans un repere qui tourne avec la Terre : vers son est.
    let w = globe::monde(ici);
    let r = w.length();
    let est = glam::DVec3::Z.cross(w).normalize();
    let rho = (w.x * w.x + w.y * w.y).sqrt();
    let v = (GM / r).sqrt();
    let u = (repere(ici).transpose() * est * (v - OMEGA * rho)).to_array();
    let (ou, q, _) = e.grille();
    e.refaire(ou, q, [0.0, 0.0, 0.0, u[0], u[1], u[2]]);
    let v0 = Vehicule::neuf(e, BTreeMap::from([([0; 3], sc::parure(sc::cle(&plan), 0))]), BTreeMap::new());
    srv.world.science.engins.push(v0);
    let faces = std::cell::RefCell::new(BTreeSet::new());
    // Un quart de tour : vingt-deux minutes et demie.
    let (mut bas, mut haut) = (f64::MAX, f64::MIN);
    let n = (0.25 * std::f64::consts::TAU * r / v / DT) as usize;
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_engins();
        let p = Vec3::from(srv.world.science.engins[0].ou());
        faces.borrow_mut().insert(globe::piece(p));
        let h = globe::monde(p).length() - r;
        (bas, haut) = (bas.min(h), haut.max(h));
    }
    let p = globe::monde(Vec3::from(srv.world.science.engins[0].ou()));
    // L'angle parcouru, la rotation de la Terre remise.
    let q = glam::DMat3::from_rotation_z(OMEGA * n as f64 * DT) * p;
    let angle = q.normalize().dot(w.normalize()).clamp(-1.0, 1.0).acos().to_degrees();
    eprintln!("un quart d'orbite : {angle:.3} degres, altitude {bas:.0} a {haut:.0} m, faces {:?}", faces.borrow());
    assert!((angle - 90.0).abs() < 0.3, "{angle}");
    assert!(bas > -2000.0 && haut < 2000.0, "{bas} {haut}");
}

/// `cargo test -p server ce_que_coute_un_engin -- --ignored --nocapture` : ou passe le temps d'un battement.
#[test]
#[ignore]
fn ce_que_coute_un_engin() {
    let secondes = 8;
    for quoi in ["voiture", "voilier", "ballon"] {
        let (mut srv, o) = plaine();
        let _rx = quelqu_un(&mut srv, 1, [0.0, 306.0, 4.0], None);
        let id = if quoi == "voiture" {
            srv.poser_cablage(add(o, [-20, 0, 0]), &ex::voiture_electrique(12.0));
            let id = srv.detacher(1, add(o, [-20, 1, 0])).unwrap();
            srv.world.science.engins[0].actionner([2, 4, 2], 1);
            // (Elle tourne en rond : la plaine est petite.)
            id
        } else if quoi == "ballon" {
            // Une clairiere : des feuillages tout autour, a sa portee.
            for x in -14i32..=14 {
                for z in -14i32..=14 {
                    if x.abs().max(z.abs()) > 9 {
                        (3..9).filter(|y| (x + y + z) % 3 != 0).for_each(|y| { srv.world.set(add(o, [x, y, z]), blocks::LEAVES, 0); });
                    }
                }
            }
            srv.poser_montage(add(o, [-6, 0, -6]), ex::montgolfiere(13));
            srv.detacher(1, add(o, [0, 1, 0])).unwrap()
        } else {
            for x in -12..=12 {
                for z in -12..=12 {
                    for y in 0..5 {
                        srv.world.set(add(o, [x, y, z]), blocks::WATER, 0);
                    }
                }
            }
            srv.poser_montage(add(o, [-3, 4, 0]), ex::voilier(true));
            srv.detacher(1, add(o, [-1, 4, 0])).unwrap()
        };
        let t = Instant::now();
        let mut n = 0;
        // (Une montgolfiere froide : le vent l'emmenerait hors de la plaine.)
        while t.elapsed().as_secs() < secondes && !(quoi == "ballon" && n == 100) {
            srv.world.science.engins[0].sommeil = 0;
            srv.tick += 1;
            srv.tick_engins();
            n += 1;
        }
        let v = srv.engin(id).unwrap();
        eprintln!("{quoi} : {:.2} ms par battement, {} pieces, {} rotors, {:?}", t.elapsed().as_secs_f64() * 1e3 / n as f64, v.arts.len(), v.engin.machine.rotors.len(), v.ou());
    }
}

/// La vitrine : chacun se tient, et la montgolfiere finit par quitter le sol.
#[test]
fn la_vitrine_des_engins() {
    let (mut srv, o) = plaine();
    let _rx = quelqu_un(&mut srv, 1, [0.5, 300.0, -3.5], None);
    (-2..=3).for_each(|cx| { srv.world.ensure((cx, 3)); });
    srv.batir_vitrine_engins(o, 1.0);
    assert_eq!(srv.world.science.engins.len(), 5);
    let combien: Vec<usize> = srv.world.science.engins.iter().map(|v| v.engin.machine.pieces.len()).collect();
    tours(&mut srv, 400);
    // Ce qui est a l'arret dort : une voiture garee ne coute rien.
    let garee = srv.world.science.engins.iter().find(|v| v.engin.machine.pieces.len() == combien[1]).unwrap();
    assert!(garee.sommeil > 40 && garee.engin.machine.calme);
    let l = &srv.world.science.engins;
    assert_eq!(l.iter().map(|v| v.engin.machine.pieces.len()).collect::<Vec<_>>(), combien, "rien ne s'est casse");
    let b = l.iter().find(|v| !v.engin.vie.coque.poches.is_empty()).unwrap();
    assert!(b.ou()[1] > 310.0, "{:?} {:?} {:?} {:.0} kg", b.ou(), b.engin.vie.coque.poches.iter().map(|p| (p.temperature, p.plein, p.volume, p.etoffe)).collect::<Vec<_>>(), b.engin.vie.corps.v, b.engin.masse());
}

/// Une grande enveloppe a demi pleine, que le vent traine : le sol la porte, et on la montre ou elle est.
#[test]
fn il_se_montre_ou_il_est() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, 1, [0.5, 300.0, -12.5], None);
    srv.poser_montage(add(o, [-6, 0, -6]), ex::montgolfiere(13));
    let id = srv.detacher(1, add(o, [0, 1, 0])).unwrap();
    tours(&mut srv, 5);
    let mut centre = None;
    let mut pose = None;
    let lire = |centre: &mut Option<[f32; 3]>, pose: &mut Option<PoseVue>| {
        for m in rx.try_iter() {
            match m {
                ServerMsg::Engin(v) => (*centre, *pose) = (Some(v.centre), Some(v.pose.clone())),
                ServerMsg::EnginPos { id: i, pose: p } if i == id => *pose = Some(p),
                _ => {}
            }
        }
    };
    lire(&mut centre, &mut pose);
    srv.world.science.engins[0].engin.vie.coque.poches.iter_mut().for_each(|p| (p.temperature, p.plein) = (340.0, 0.5 * p.volume));
    // (Une piece qui se consume refait ses comptes : ainsi font-ils quand le feu prend.)
    srv.world.science.engins[0].engin.machine.secouer();
    srv.world.science.engins[0].sommeil = 0;
    tours(&mut srv, 5);
    lire(&mut centre, &mut pose);
    let c = &srv.engin(id).unwrap().engin.vie.corps;
    let (centre, pose) = (centre.unwrap(), pose.unwrap());
    // Un coin de sa nacelle, tel qu'on le montre et tel qu'il est.
    let coin = [0.0, 0.0, 6.0];
    let montre = plus(pose.ou, par(&matrice(pose.q.map(|x| x as f64)), moins(coin, centre.map(|x| x as f64))));
    let vrai = plus(c.ou, par(&matrice(c.q), moins(coin, c.origine)));
    println!("montre en {montre:.3?}, il est en {vrai:.3?}");
    assert!(norme(moins(montre, vrai)) < 0.02 && (vrai[1] - 300.0).abs() < 0.1);
}
