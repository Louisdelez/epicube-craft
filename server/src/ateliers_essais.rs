//! Les machines, la pose des ouvrages a leur vraie taille, la bibliotheque.
use super::*;
use sc::geometrie::norme;
use std::sync::mpsc;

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
fn quelqu_un(srv: &mut Server, id: u32, nom: &str, pos: V3) -> mpsc::Receiver<ServerMsg> {
    let (tx, rx) = mpsc::channel();
    let mut c = Client::new(tx, pos);
    (c.ready, c.on_ground, c.dim, c.mode, c.name) = (true, true, srv.dim, shared::rules::SURVIVAL, nom.into());
    srv.clients.insert(id, c);
    rx
}
fn tours(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_engins();
        srv.tick_machines();
        if srv.tick % 2 == 0 {
            srv.tick_signal();
        }
    }
}
fn dits(rx: &mpsc::Receiver<ServerMsg>) -> Vec<String> {
    rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect()
}
fn depart(nom: &str) -> Ouvrage {
    at::departs().into_iter().find(|d| d.ouvrage.nom == nom).unwrap_or_else(|| panic!("{nom}")).ouvrage
}
/// Dans le sac, de quoi payer cela.
fn matiere(srv: &mut Server, id: u32, l: &[(u8, f64)]) {
    for (m, kg) in l {
        // Ce qui se compte en objets entiers : un de plus.
        for s in sc::morceaux(*m, if sc::alliage(*m).is_some() { *kg } else { kg + 60.0 }) {
            let c = srv.clients.get_mut(&id).unwrap();
            *c.inv.iter_mut().find(|s| s.is_none()).unwrap() = Some(s);
        }
    }
}
fn a(srv: &Server, id: u32, quoi: items::Id) -> Option<Stack> {
    srv.clients[&id].inv.iter().flatten().find(|s| s.id == quoi).copied()
}

/// Un tour d'horloger sous 240 volts prend ses quatre-vingt-dix watts, et rend la roue quand il a eu ses joules ; sans courant, rien.
#[test]
fn une_machine_travaille_au_courant() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 2.5]);
    srv.world.set(o, ap::TOUR_HORLOGER, 0);
    let roue = depart("Roue d'horloge à trente dents");
    let tour = at::machine(ap::TOUR_HORLOGER).unwrap();
    srv.ouvrage_msg(1, o, Ordre::Fabriquer { ouvrage: roue.ecrire(), n: 2 });
    let l = dits(&rx);
    assert!(l.iter().any(|t| t.starts_with("Il manque")), "{l:?}");
    let cout: Vec<(u8, f64)> = at::cout(&roue, 2).into_iter().map(|(m, kg)| (m, kg + 0.05)).collect();
    matiere(&mut srv, 1, &cout);
    srv.ouvrage_msg(1, o, Ordre::Fabriquer { ouvrage: roue.ecrire(), n: 2 });
    assert!(srv.world.science.travaux.contains_key(&o), "{:?}", dits(&rx));
    tours(&mut srv, 40);
    assert!(srv.world.science.travaux.contains_key(&o), "{:?} ; {:?} ; {:?}", srv.world.get(o), srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>(), dits(&rx));
    assert_eq!(srv.world.science.travaux[&o].fait, 0.0, "sans courant, elle attend");
    // Vingt batteries de douze volts a la suite, et le retour.
    let n = (at::VOLTS / sc::BATTERIE_VOLTS).round() as i32;
    for k in 1..=n {
        srv.world.set([o[0] + k, o[1], o[2]], blocks::VOLT_BLOCK, 0);
    }
    for (x, z) in (0..=n + 1).map(|x| (x, -1)).chain([(n + 1, 0)]) {
        srv.world.set([o[0] + x, o[1], o[2] + z], blocks::WIRE, 0);
    }
    srv.relier_circuits();
    // Son horloge est celle du soleil : cent quarante-quatre fois plus vite que la notre.
    tours(&mut srv, 8);
    let w = srv.world.science.watts(o);
    println!("{w:.1} W pour {} W", tour.watts);
    assert!((0.7..1.1).contains(&(w / tour.watts)), "{w} W");
    let EtatMachine { travail: Some((nom, fait, faut, 2)), .. } = srv.etat_machine(o).unwrap() else { panic!() };
    assert!(nom == roue.nom && fait > 0.0 && faut > tour.prepare, "{nom} {fait} {faut}");
    let avant = srv.drops.len();
    tours(&mut srv, 200);
    assert!(srv.world.science.travaux.is_empty(), "{:?}", srv.etat_machine(o));
    let d = srv.drops.iter().find(|d| d.stack.id == ap::OUVRAGE).expect("la roue tombe").stack;
    assert!(srv.drops.len() == avant + 1 && d.n == 2 && at::connu(d.art).unwrap().nom == roue.nom);
    tours(&mut srv, 20);
    assert!(srv.world.science.watts(o) < 1.0, "elle ne prend plus rien");
    assert!(dits(&rx).iter().any(|t| t.contains("c'est fini")));
}

/// Chaque machine a sa finesse et sa place : un scanner sans ses chassis ne fait rien, l'etabli ne grave pas ; il assemble la puce gravee ailleurs.
#[test]
fn les_puces_viennent_d_une_autre_machine() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 2.5]);
    srv.world.set(o, ap::ATELIER, 0);
    srv.world.set([2, 300, 0], ap::SCANNER_EUV, 0);
    let (puce, carte) = (depart("Puce Clignotant"), depart("Carte Clignotant"));
    srv.ouvrage_msg(1, o, Ordre::Fabriquer { ouvrage: puce.ecrire(), n: 1 });
    assert!(!dits(&rx).is_empty() && a(&srv, 1, ap::OUVRAGE).is_none(), "l'établi ne grave pas");
    srv.ouvrage_msg(1, [2, 300, 0], Ordre::Fabriquer { ouvrage: depart("Puce Compteur en treize nanomètres").ecrire(), n: 1 });
    let l = dits(&rx);
    assert!(l.iter().any(|t| t.contains("24 châssis")), "{l:?}");
    let cout: Vec<(u8, f64)> = at::cout(&carte, 1).into_iter().map(|(m, kg)| (m, kg + 0.05)).collect();
    assert!(cout.iter().all(|x| !matieres::matiere(x.0).mot.starts_with("silicium")), "le silicium est dans la puce");
    matiere(&mut srv, 1, &cout);
    srv.ouvrage_msg(1, o, Ordre::Fabriquer { ouvrage: carte.ecrire(), n: 1 });
    let l = dits(&rx);
    assert!(l.iter().any(|t| t.contains("1 × puce « Clignotant »")), "{l:?}");
    let s = srv.ouvrage_fait(puce, 1);
    assert_eq!(s.id, ap::OUVRAGE);
    srv.give(1, s);
    srv.ouvrage_msg(1, o, Ordre::Fabriquer { ouvrage: carte.ecrire(), n: 1 });
    // Un seul module d'un metre : une piece comme les autres, qui se pose et se cable.
    let l = dits(&rx);
    assert!(a(&srv, 1, ap::PIECE).is_some() && a(&srv, 1, ap::OUVRAGE).is_none(), "{l:?}");
}

/// De gros cubes deviennent des blocs du monde, ou rien s'il n'y a pas la place.
#[test]
fn un_pneu_geant_se_pose() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 3.5]);
    let pneu = depart("Pneu de tombereau de mine");
    let (attendus, kg) = (pneu.en_blocs().unwrap().len(), at::masse(&pneu));
    let s = srv.ouvrage_fait(pneu, 1);
    let poser = |srv: &mut Server| {
        let c = srv.clients.get_mut(&1).unwrap();
        (c.inv[0], c.sel, c.hit, c.yaw) = (Some(s), 0, [0.5, 1.0, 0.5], std::f64::consts::PI);
        assert!(srv.ouvrage_use(1, Some(([0, 299, 0], o))));
    };
    srv.world.set([0, 303, 0], blocks::STONE, 0);
    poser(&mut srv);
    let l = dits(&rx);
    assert!(l.iter().any(|t| t.contains("pas la place")) && srv.clients[&1].inv[0].is_some(), "{l:?}");
    srv.world.set([0, 303, 0], AIR, 0);
    poser(&mut srv);
    let mut poses = Vec::new();
    for x in -10..=10 {
        for y in 300..=306 {
            for z in -10..=10 {
                if srv.world.get([x, y, z]).is_some_and(|b| b.0 == ap::PIECE) {
                    poses.push([x, y, z]);
                }
            }
        }
    }
    assert_eq!(poses.len(), attendus, "{:?}", dits(&rx));
    assert!(srv.clients[&1].inv[0].is_none());
    // Il pese ce que pesent ses cubes, et il a grandi loin de qui le pose.
    let pese: f64 = poses.iter().map(|p| sc::volumes(&srv.plans[&sc::cle_de(srv.world.art(*p))].plan).iter().map(|(m, v)| v * matieres::matiere(*m).densite).sum::<f64>()).sum();
    assert!((pese / kg - 1.0).abs() < 1e-3, "{pese} {kg}");
    assert!(poses.iter().all(|p| p[2] <= 0) || poses.iter().all(|p| p[0].abs() <= 4 && p[2] <= 3), "{poses:?}");
}

/// Des cubes d'un centimetre : un objet libre, a sa taille, que la mecanique porte ; il se garde, se reprend, et casse il rend sa matiere.
#[test]
fn un_petit_objet_se_pose_et_se_reprend() {
    let (mut srv, o) = plaine();
    let rx = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 2.5]);
    let jouet = depart("Charrette de poupée");
    let kg = at::masse(&jouet);
    let s = srv.ouvrage_fait(jouet.clone(), 1);
    let poser = |srv: &mut Server, s: Stack| {
        let c = srv.clients.get_mut(&1).unwrap();
        (c.inv[0], c.sel, c.hit) = (Some(s), 0, [0.5, 1.0, 0.5]);
        assert!(srv.ouvrage_use(1, Some(([0, 299, 0], o))));
    };
    poser(&mut srv, s);
    assert_eq!(srv.world.science.engins.len(), 1, "{:?}", dits(&rx));
    let depart_ = srv.world.science.engins[0].ou();
    tours(&mut srv, 100);
    let v = &srv.world.science.engins[0];
    let (ou, masse) = (v.ou(), v.engin.vie.masses.iter().map(|m| m.masse).sum::<f64>());
    println!("{kg:.2} kg, {masse:.2} kg ; de {depart_:?} a {ou:?} ; cote {}", v.cote());
    assert!((masse / kg - 1.0).abs() < 0.02 && (v.cote() - 0.16).abs() < 1e-6);
    // Elle tient debout sur ses roues, a quelques centimetres du sol, la ou on l'a mise.
    assert!(ou[1] > 300.02 && ou[1] < 300.3 && norme(moins(ou, depart_)) < 0.1, "{ou:?}");
    // Reprise, reposee, cassee.
    srv.clients.get_mut(&1).unwrap().inv[0] = None;
    srv.reprendre_ouvrage(1, 0);
    assert!(srv.world.science.engins.is_empty());
    assert_eq!(a(&srv, 1, ap::OUVRAGE).map(|s| (s.art, s.n)), Some((s.art, 1)));
    srv.clients.get_mut(&1).unwrap().inv.iter_mut().for_each(|s| *s = None);
    poser(&mut srv, s);
    let v = &mut srv.world.science.engins[0];
    v.engin.machine.pieces.values_mut().next().unwrap().casse[0] = true;
    srv.clients.get_mut(&1).unwrap().inv[0] = None;
    srv.reprendre_ouvrage(1, 0);
    let rendu: f64 = srv.clients[&1].inv.iter().flatten().filter(|s| s.id == ap::LOT).map(|s| lots::masse(s.art)).sum();
    println!("casse : {rendu:.2} kg rendus de {kg:.2}");
    assert!(a(&srv, 1, ap::OUVRAGE).is_none() && rendu > 0.05 * kg && rendu < kg);
    // Une puce d'un millimetre ne tient pas toute seule.
    let grain = srv.ouvrage_fait(depart("Puce Clignotant"), 1);
    poser(&mut srv, grain);
    assert!(srv.world.science.engins.is_empty() && srv.clients[&1].inv[0].is_some());
}

/// Publier, lire, aimer, commenter, monter, refaire : et tout est la le lendemain.
#[test]
fn la_bibliotheque_se_garde() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-ateliers-{}", std::process::id()));
    let monde = dir.join("monde");
    std::fs::create_dir_all(&monde).unwrap();
    let mut a_moi = depart("Pile de Volta");
    a_moi.nom = "Ma pile".into();
    let publier = |o: &Ouvrage, de: Option<u32>| Demande::Publier { ouvrage: o.ecrire(), genre: 1, categorie: 1, description: "Elle fuit, pourquoi ?".into(), de };
    let n;
    {
        let (mut srv, _) = plaine();
        srv.save_dir = Some(monde.clone());
        let lea = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 2.5]);
        let _tom = quelqu_un(&mut srv, 2, "Tom", [0.5, 300.0, 2.5]);
        srv.schema_msg(1, Demande::Liste);
        let liste = lea.try_iter().find_map(|m| if let ServerMsg::Schemas { list } = m { Some(list) } else { None }).unwrap();
        assert_eq!(liste.len(), at::departs().len());
        assert!(liste.iter().all(|f| f.auteur == "EpicubeCraft" && !f.mien && f.id <= A_NOUS));
        srv.schema_msg(1, publier(&a_moi, None));
        n = *srv.biblio.l.keys().next_back().unwrap();
        assert!(n > A_NOUS);
        // Tom aime, conseille, publie sa version ; il ne peut ni la retirer ni la marquer.
        srv.schema_msg(2, Demande::Aimer { id: n });
        srv.schema_msg(2, Demande::Dire { id: n, genre: 2, texte: "Ferme le bac.\u{7}".into() });
        srv.schema_msg(2, Demande::Monter { id: n });
        srv.schema_msg(2, Demande::Retirer { id: n });
        srv.schema_msg(2, Demande::Marquer { id: n, genre: 0 });
        srv.schema_msg(2, publier(&a_moi, Some(n)));
        assert_eq!(srv.biblio.l.len(), at::departs().len() + 2);
        // La nouvelle version de Lea garde ce qu'on en a dit.
        srv.schema_msg(1, publier(&a_moi, None));
        assert_eq!(srv.biblio.l.len(), at::departs().len() + 2);
        srv.schema_msg(1, Demande::Marquer { id: n, genre: 0 });
        srv.schema_msg(1, Demande::Aimer { id: 1 });
        crate::disque::attendre();
        assert!(dits(&lea).iter().any(|t| t.contains("Tom a écrit")));
    }
    let (mut srv, _) = plaine();
    srv.save_dir = Some(monde);
    let _lea = quelqu_un(&mut srv, 1, "Léa", [0.5, 300.0, 2.5]);
    srv.schema_msg(1, Demande::Liste);
    let l = srv.fiches("Léa");
    assert_eq!(l.len(), at::departs().len() + 2);
    let f = l.iter().find(|f| f.id == n).unwrap();
    assert!(f.mien && f.genre == 0 && (f.aiment, f.montages, f.propos) == (1, 1, 1), "{f:?}");
    assert_eq!(srv.biblio.l[&n].propos[0].texte, "Ferme le bac.");
    assert!(l.iter().any(|f| f.auteur == "Tom" && f.de == Some(n)) && l.iter().find(|f| f.id == 1).unwrap().jaime);
    srv.schema_msg(1, Demande::Retirer { id: n });
    assert_eq!(srv.biblio.l.len(), at::departs().len() + 1);
    crate::disque::attendre();
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Ce que tous les joueurs peuvent poser en entier ne fige pas le serveur.
#[test]
fn les_schemas_du_jeu_se_posent() {
    let (mut srv, _) = plaine();
    let mut k = 0;
    for d in at::departs() {
        let o = &d.ouvrage;
        let place = [-24 + 12 * (k % 5), 300, -20 + 10 * (k / 5)];
        if place[2] > 20 {
            break;
        }
        let t = std::time::Instant::now();
        let r = if o.pas >= sc::plan::PAS {
            srv.poser_en_blocs(o, place, 0)
        } else {
            let cle = at::apprendre(o.clone());
            srv.poser_objet(o, cle, [place[0] as f64 + 0.5, 300.0, place[2] as f64 + 0.5], place, 0)
        };
        println!("{} : {:.0} ms ; {r:?}", o.nom, t.elapsed().as_secs_f64() * 1e3);
        let grand = at::taille(o).iter().fold(0.0f64, |a, b| a.max(*b));
        assert!(r.is_ok() || grand < PETIT || grand > 12.0, "{} : {r:?}", o.nom);
        assert!(t.elapsed().as_secs_f64() < 3.0);
        k += 1;
    }
}
