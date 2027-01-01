//! Les essais de la vie des villages d'Amerique : chaque « fini quand » des lots H12 a H17.
use super::*;
use std::collections::BTreeMap;
use std::sync::mpsc::{channel, Receiver};

fn pays() -> (Server, Seed) {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    srv.enter(shared::terre::USA);
    let seed = srv.graine_du_pays().expect("les USA");
    (srv, seed)
}

/// Une ville de cette sorte (toutes si vide), la plus proche du milieu du monde.
fn ville(seed: Seed, mot: &str) -> Rc<Village> {
    let c = villages::chercher_sorte(seed, 0, 0, 12_000, |s| !s.nation() && (mot.is_empty() || s.mot() == mot)).expect("une ville");
    villages::villes(seed, c[0] - 8, c[2] - 8, c[0] + 8, c[2] + 8).into_iter().next().expect("la ville")
}

fn joueur(srv: &mut Server, id: u32, at: Vec3) -> Receiver<ServerMsg> {
    let (tx, rx) = channel();
    let mut c = Client::new(tx, at.to_array());
    (c.ready, c.dim, c.name, c.account) = (true, srv.dim, format!("J{id}"), [id as u8; 16]);
    srv.clients.insert(id, c);
    rx
}

fn va(srv: &mut Server, id: u32, at: Vec3) {
    let c = srv.clients.get_mut(&id).unwrap();
    (c.pos, c.prev) = (at.to_array(), at.to_array());
}

fn place(v: &Village) -> Vec3 {
    Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5)
}

fn charge(srv: &mut Server, v: &Village) {
    for x in -5..=5 {
        for z in -5..=5 {
            srv.world.ensure(((v.site[0] >> 4) + x, (v.site[2] >> 4) + z));
        }
    }
}

/// Des habitants autour de la place.
fn gens(srv: &mut Server, p: Vec3, n: usize) -> Vec<u32> {
    (0..n).map(|k| {
        let id = srv.next_drop;
        let la = srv.se_tenir(p + Vec3::new(k as f64 - n as f64 / 2.0, 0.0, 3.0));
        srv.spawn_mob(shared::terre::sol(srv.dim).unwrap().habitant, la, 0.0, 20.0);
        id
    }).collect()
}

fn heure(srv: &mut Server, t: f64) {
    srv.time = t / 24_000.0;
}

/// Un tour de la vie du village, sans le reste du monde.
fn tours(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_commune();
        srv.tick_contes();
        srv.tick_jeux();
    }
}

fn textes(rx: &Receiver<ServerMsg>) -> Vec<String> {
    rx.try_iter().filter_map(|m| match m {
        ServerMsg::Chat { text, .. } | ServerMsg::Info { text } => Some(text),
        _ => None,
    }).collect()
}

/// Tous les blocs de la ville, sans l'air.
fn photo(srv: &Server, v: &Village, r: i32) -> BTreeMap<[i32; 3], (blocks::B, u8)> {
    let mut l = BTreeMap::new();
    for y in v.site[1] - 12..v.site[1] + 40 {
        for z in v.site[2] - r..=v.site[2] + r {
            for x in v.site[0] - r..=v.site[0] + r {
                if let Some(b) = srv.world.get([x, y, z]).filter(|b| b.0 != AIR) {
                    l.insert([x, y, z], b);
                }
            }
        }
    }
    l
}

/// H12 : le cirque arrive, reste trois jours, repart ; il n'emporte ni un passager, ni un coffre, ni un bloc de joueur.
#[test]
fn le_cirque_passe_et_ne_prend_rien() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "");
    charge(&mut srv, &v);
    let rx = joueur(&mut srv, 1, place(&v));
    let avant = photo(&srv, &v, 70);
    let jour = (0..60).find(|j| cirque_le(&v, *j) && !cirque_le(&v, j + TOURNEE - 1)).unwrap();
    srv.day = jour;
    heure(&mut srv, 5000.0);
    tours(&mut srv, 20);
    let c = cle(srv.dim, &v);
    let pose = srv.vie.cirques.get(&c).expect("le cirque est la").clone();
    assert!(pose.blocs.len() > 300, "{} blocs", pose.blocs.len());
    assert!(textes(&rx).iter().any(|t| t.contains("cirque")));
    let chevaux: Vec<u32> = srv.mobs.iter().filter(|m| m.kind == mk::UMA && m.tags.iter().any(|t| t == CIRQUE)).map(|m| m.id).collect();
    assert_eq!(chevaux.len(), 3);
    // Un joueur monte un cheval, pose un coffre plein sous la toile et range une pomme dans un tonneau du cirque.
    srv.set_ride(1, Some(chevaux[0]));
    let dedans = (pose.rect[0]..=pose.rect[2]).flat_map(|x| (pose.rect[1]..=pose.rect[3]).map(move |z| [x, pose.y + 1, z])).find(|p| srv.world.get(*p).is_some_and(|b| b.0 == AIR)).expect("une case libre");
    srv.world.set(dedans, blocks::CHEST, 0);
    srv.world.chests.insert(dedans, vec![Some(Stack::new(items::APPLE, 7)); 27]);
    let tonneau = pose.blocs.iter().find(|b| b.1 == blocks::TARU).map(|b| b.0);
    if let Some(t) = tonneau {
        srv.world.chests.insert(t, vec![Some(Stack::new(items::APPLE, 1)); 27]);
    }
    for j in 1..TROIS_JOURS {
        srv.day = jour + j;
        tours(&mut srv, 20);
        assert!(srv.vie.cirques.contains_key(&c), "encore la au jour {j}");
    }
    srv.day = jour + TROIS_JOURS;
    tours(&mut srv, 20);
    assert!(!srv.vie.cirques.contains_key(&c));
    assert!(srv.clients[&1].riding.is_none() && !srv.clients[&1].dead, "le cavalier est a pied, et entier");
    assert!(srv.mobs.iter().filter(|m| m.tags.iter().any(|t| t == CIRQUE)).all(|m| m.dead), "la troupe est partie");
    assert_eq!(srv.world.get(dedans).unwrap().0, blocks::CHEST);
    assert_eq!(srv.world.chests[&dedans][0].unwrap().n, 7);
    let mut apres = photo(&srv, &v, 70);
    apres.remove(&dedans);
    if let Some(t) = tonneau {
        assert_eq!(apres.remove(&t).map(|b| b.0), Some(blocks::TARU), "le tonneau plein reste");
    }
    // Le terrain est rendu ; seules des herbes ont pu etre foulees.
    assert!(apres.iter().all(|(p, b)| avant.get(p) == Some(b)), "rien de trop");
    assert!(avant.iter().all(|(p, b)| apres.get(p) == Some(b) || items::replaceable(b.0)), "rien ne manque");
}

/// H13 : on vote, et le batiment se monte, pose par plusieurs, joueurs et habitants.
#[test]
fn le_village_vote_et_batit_ensemble() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "");
    charge(&mut srv, &v);
    let (rx, _rx2) = (joueur(&mut srv, 1, place(&v)), joueur(&mut srv, 2, place(&v) + Vec3::X));
    let habitants = gens(&mut srv, place(&v), 6);
    srv.day = 4;
    // Un jour sans cirque : le terrain est a nous.
    while srv.day % 8 != REUNION || cirque_le(&v, srv.day) {
        srv.day += 1;
    }
    heure(&mut srv, 5000.0);
    tours(&mut srv, 20);
    assert!(srv.voter(1, 1).is_err(), "pas de reunion le matin");
    heure(&mut srv, 9000.0);
    tours(&mut srv, 20);
    let c = cle(srv.dim, &v);
    let s = srv.vie.scrutins.get(&c).expect("la reunion").clone();
    assert!(s.choix[0] != s.choix[1] && s.choix[1] != s.choix[2] && s.choix[0] != s.choix[2]);
    let dits = textes(&rx);
    assert!(dits.iter().filter(|t| t.contains("/voter")).count() == 3, "{dits:?}");
    assert!(srv.voter(1, 4).is_err());
    srv.voter(1, 2).unwrap();
    srv.voter(2, 3).unwrap();
    srv.voter(2, 2).unwrap();
    assert_eq!(srv.vie.scrutins[&c].voix.len(), 2, "une voix chacun");
    heure(&mut srv, 11_200.0);
    tours(&mut srv, 20);
    let ch = srv.vie.chantiers.get(&c).expect("le chantier s'ouvre").clone();
    assert!(s.choix.contains(&ch.quoi));
    tours(&mut srv, 10);
    // Les habitants viennent au chantier ; les joueurs tendent chacun des blocs.
    let au = Vec3::new(ch.rect[0] as f64 - 2.5, ch.y as f64 + 1.0, ch.rect[1] as f64 - 2.5);
    heure(&mut srv, 5000.0);
    srv.day += 1;
    for h in habitants {
        srv.mobs.iter_mut().find(|m| m.id == h).unwrap().pos = au;
    }
    for id in [1, 2] {
        va(&mut srv, id, au);
        let c = srv.clients.get_mut(&id).unwrap();
        c.inv[c.sel] = Some(Stack::new(blocks::PLANKS as shared::items::Id, 9));
    }
    let avant = srv.vie.chantiers[&c].pose;
    tours(&mut srv, CADENCE as usize * 10);
    let seuls = srv.vie.chantiers[&c].pose;
    assert!(seuls >= avant + 8, "les habitants posent : {avant} puis {seuls}");
    for k in 0..6 {
        assert!(srv.aider_le_chantier(1 + k % 2, [ch.rect[0], ch.y, ch.rect[1]]));
    }
    assert_eq!(srv.clients[&1].inv[srv.clients[&1].sel].unwrap().n, 6, "chaque bloc donne sert");
    assert_eq!(srv.vie.chantiers[&c].aide.len(), 2);
    assert!(srv.vie.chantiers[&c].pose > seuls + 12);
    let mut n = 0;
    while srv.vie.chantiers.contains_key(&c) {
        tours(&mut srv, 60);
        n += 1;
        assert!(n < 1000, "le chantier n'avance plus : {:?}", srv.vie.chantiers.get(&c));
    }
    let plans = srv.plans(&ch);
    let poses = plans.iter().filter(|b| srv.world.get(b.0).is_some_and(|x| x.0 == b.1)).count();
    let manque: BTreeMap<_, usize> = plans.iter().filter(|b| srv.world.get(b.0).is_none_or(|x| x.0 != b.1)).fold(BTreeMap::new(), |mut m, b| {
        *m.entry((b.0[1] - ch.y, items::name(b.1 as shared::items::Id), srv.world.get(b.0).map(|x| items::name(x.0 as shared::items::Id)))).or_default() += 1;
        m
    });
    assert!(poses * 100 >= plans.len() * 95, "{poses} blocs sur {} : {manque:?}", plans.len());
    assert_eq!(srv.vie.batis[&c], vec![(ch.quoi, ch.rect)]);
    assert!(srv.clients[&2].inv.iter().flatten().any(|s| s.id == ap::TARTE_POMMES) || srv.tombes(ap::TARTE_POMMES) > 0, "le village remercie");
    // Le monde s'en souvient.
    let garde: crate::vie::Vie = serde_json::from_slice(&serde_json::to_vec(&srv.vie).unwrap()).unwrap();
    assert_eq!(garde.batis, srv.vie.batis);
}

/// H14 : en soixante-quatre jours, les huit fetes arrivent, donnent quelque chose, et rendent la place.
#[test]
fn les_huit_fetes_passent_et_rendent_la_place() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "");
    charge(&mut srv, &v);
    let rx = joueur(&mut srv, 1, place(&v));
    gens(&mut srv, place(&v), 3);
    let avant = photo(&srv, &v, 16);
    let c = cle(srv.dim, &v);
    let mut vues = std::collections::BTreeSet::new();
    for jour in 0..66 {
        srv.day = jour;
        // Le cirque et les chantiers ont leurs essais a eux.
        srv.vie.cirques_rates.insert(c.clone());
        heure(&mut srv, 9500.0);
        tours(&mut srv, 12);
        let Some(f) = ouvrages::fete(jour) else {
            assert!(!srv.vie.fetes.contains_key(&c), "jour {jour} : la place est rendue");
            let la = photo(&srv, &v, 16);
            assert!(la.iter().all(|(p, b)| avant.get(p) == Some(b)) && avant.iter().all(|(p, b)| la.get(p) == Some(b) || items::replaceable(b.0)), "jour {jour} : il reste quelque chose");
            continue;
        };
        vues.insert(f);
        let pose = &srv.vie.fetes[&c];
        assert!(pose.blocs.len() >= 3, "{} : {} blocs de decor", ouvrages::FETES[f].nom, pose.blocs.len());
        assert!(textes(&rx).iter().any(|t| t.contains(ouvrages::FETES[f].nom)), "{} s'annonce", ouvrages::FETES[f].nom);
        let recu: Vec<_> = srv.clients[&1].inv.iter().flatten().map(|s| s.id).collect();
        assert!(!recu.is_empty(), "{} donne quelque chose", ouvrages::FETES[f].nom);
        srv.clients.get_mut(&1).unwrap().inv.fill(None);
        // Une seule fois par joueur, sans compter ce qui tombe du ciel.
        tours(&mut srv, 30);
        assert!(srv.clients[&1].inv.iter().all(|s| s.is_none()), "{} : un cadeau chacun", ouvrages::FETES[f].nom);
        if f == ouvrages::FOIRE {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[c.sel] = Some(Stack::new(ap::TARTE_POMMES, 1));
            assert!(srv.concourir(1));
            assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == ap::DOLLAR));
            srv.peser_la_prise(1, &Stack::new(ap::ACHIGAN, 1));
            assert_eq!(srv.vie.peches.len(), 1);
            srv.clients.get_mut(&1).unwrap().inv.fill(None);
        }
        if f == ouvrages::HALLOWEEN {
            heure(&mut srv, 14_000.0);
            let qui = srv.mobs.iter().find(|m| m.kind == mk::VILLAGER).unwrap().id;
            assert!(srv.quemander(1, qui) && !srv.quemander(1, qui), "un bonbon par porte");
            assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == ap::BONBONS));
            srv.clients.get_mut(&1).unwrap().inv.fill(None);
        }
    }
    assert_eq!(vues.len(), 8);
}

/// H15 : une partie de baseball se joue a deux joueurs jusqu'au bout, au Japon comme ailleurs.
#[test]
fn une_partie_de_baseball_va_au_bout() {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    let y = 300;
    for x in -80..=80 {
        for z in -80..=80 {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, y, z], blocks::STONE, 0);
        }
    }
    for p in [[0, 0], [18, 0], [18, 18], [0, 18]] {
        srv.world.set([p[0], y + 1, p[1]], ap::BASE_BASEBALL, 0);
    }
    let marbre = [0, y + 1, 0];
    let la = |x: f64, z: f64| Vec3::new(x + 0.5, y as f64 + 1.0, z + 0.5);
    let rx = [joueur(&mut srv, 1, la(1.0, 1.0)), joueur(&mut srv, 2, la(1.0, 1.0))];
    for id in [1, 2] {
        let c = srv.clients.get_mut(&id).unwrap();
        c.inv[c.sel] = Some(Stack::new(ap::BATTE, 1));
        assert!(srv.au_marbre(id, marbre));
    }
    assert_eq!(srv.parties.len(), 1, "le second entre dans la meme partie");
    let score = |srv: &Server| srv.parties.first().map(|p| (p.manche, p.score));
    let (mut dernier, mut coups) = (None, 0);
    for k in 0..60_000u32 {
        let Some(p) = srv.parties.first() else { break };
        dernier = score(&srv);
        match p.phase {
            crate::jeux::Phase::Vol { balle, joueur: Some(id), frappee: false, .. } => {
                // Le joueur regarde la balle et frappe quand elle est la : deux fois sur trois.
                va(&mut srv, id, la(1.0, 1.0));
                let oeil = srv.clients[&id].eye();
                let vient = srv.projs.iter().find(|x| x.id == balle).map(|x| x.pos - oeil);
                if let Some(d) = vient.filter(|d| d.length() < 3.0 && (k / 700) % 3 != 2) {
                    // Il vise le champ, un peu en l'air.
                    let _ = d;
                    let c = srv.clients.get_mut(&id).unwrap();
                    (c.yaw, c.pitch) = (std::f64::consts::FRAC_PI_4 as _, 0.45 as _);
                    coups += 1;
                    let r = srv.projs.iter_mut().find(|x| x.id == balle).unwrap();
                    r.vel = Vec3::new(13.0, 12.0, 13.0);
                    r.owner = Some(id);
                }
            }
            crate::jeux::Phase::Course { joueur: id, base, .. } if base < 2 => {
                let b = p.bases[base + 1];
                va(&mut srv, id, b);
            }
            crate::jeux::Phase::Pret(_) => {
                for id in [1, 2] {
                    va(&mut srv, id, la(1.0, 1.0));
                }
            }
            _ => {}
        }
        srv.tick += 1;
        srv.tick_projs();
        srv.tick_jeux();
    }
    assert!(srv.parties.is_empty(), "la partie ne finit pas : {dernier:?}");
    let (manche, points) = dernier.unwrap();
    assert!(manche >= 2 && coups > 3 && points[0] + points[1] > 0, "manche {manche}, {coups} coups, {points:?}");
    for r in rx {
        let t = textes(&r);
        assert!(t.iter().any(|t| t.contains("Au jeu")) && t.iter().any(|t| t.contains("gagnent") || t.contains("égalité")), "{:?}", t.last());
    }
}

/// H16 : le conteur raconte au feu du soir, et un defi releve se gagne.
#[test]
fn le_conteur_raconte_et_le_defi_se_gagne() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "");
    charge(&mut srv, &v);
    let rx = joueur(&mut srv, 1, place(&v));
    gens(&mut srv, place(&v), 2);
    srv.day = 1;
    heure(&mut srv, 13_000.0);
    tours(&mut srv, 25);
    let c = cle(srv.dim, &v);
    let (qui, feu) = srv.conteurs.get(&c).copied().expect("un conteur");
    assert_eq!(srv.world.get([feu.x.floor() as i32, feu.y as i32, feu.z.floor() as i32]).unwrap().0, blocks::IRORI);
    srv.mobs.iter_mut().find(|m| m.id == qui).unwrap().pos = feu + Vec3::new(1.5, 0.0, 0.0);
    va(&mut srv, 1, feu + Vec3::new(-2.0, 0.0, 0.0));
    tours(&mut srv, 900);
    let t = textes(&rx);
    assert!(t.iter().filter(|t| t.starts_with('«')).count() >= 6, "{t:?}");
    let defi = t.iter().find_map(|t| t.split("/quete\u{1F}accepter\u{1F}").nth(1)?.chars().next()).expect("un defi");
    // Le feu s'eteint au matin.
    heure(&mut srv, 20_000.0);
    tours(&mut srv, 25);
    assert_eq!(srv.world.get([feu.x.floor() as i32, feu.y as i32, feu.z.floor() as i32]).unwrap().0, AIR);
    assert!(defi.is_ascii_digit());
    srv.cmd_quete(1, &["accepter", "3"]).unwrap();
    for _ in 0..10 {
        srv.plante_pour_quete(1, shared::woods::sapling(shared::woods::POMMIER));
    }
    assert!(srv.quete_de(1, 2).unwrap().fini);
    assert!(srv.cmd_quete(1, &["accepter", "3"]).is_err());
    assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == ap::DOLLAR));
    // John Henry court contre la montre : le temps passe, la machine gagne.
    srv.cmd_quete(1, &["accepter", "1"]).unwrap();
    srv.casse_pour_quete(1, blocks::STONE);
    assert_eq!(srv.quete_de(1, 0).unwrap().fait, 1);
    srv.day += 1;
    tours(&mut srv, 25);
    assert!(srv.quete_de(1, 0).is_none());
}

/// H16 : « Deux arbres » puis « Le cadeau », de bout en bout, d'une rive a l'autre.
#[test]
fn les_deux_quetes_du_pont_se_font_de_bout_en_bout() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "port_baleinier");
    charge(&mut srv, &v);
    let rx = joueur(&mut srv, 1, place(&v));
    heure(&mut srv, 5000.0);
    tours(&mut srv, 60);
    let manzos: Vec<u32> = srv.mobs.iter().filter(|m| m.name.as_deref() == Some("Manzō")).map(|m| m.id).collect();
    assert_eq!(manzos.len(), 1, "un seul, pour toujours");
    let manzo = manzos[0];
    let parler = |srv: &mut Server| {
        let p = srv.mobs.iter().find(|m| m.id == manzo).unwrap().pos;
        va(srv, 1, p + Vec3::X);
        srv.parler(1, manzo)
    };
    assert!(parler(&mut srv));
    let pousse = shared::woods::sapling(shared::woods::CORNOUILLER);
    assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == pousse as shared::items::Id));
    srv.plante_pour_quete(1, pousse);
    assert_eq!(srv.quete_de(1, crate::contes::DEUX_ARBRES).unwrap().fait, 0, "un cornouiller se plante au Japon");
    srv.plante_pour_quete(1, shared::woods::sapling(shared::woods::SAKURA));
    assert!(parler(&mut srv) && !srv.quete_de(1, crate::contes::DEUX_ARBRES).unwrap().fini);
    srv.enter(shared::terre::JAPON);
    srv.clients.get_mut(&1).unwrap().dim = shared::terre::JAPON;
    srv.plante_pour_quete(1, pousse);
    srv.enter(shared::terre::USA);
    srv.clients.get_mut(&1).unwrap().dim = shared::terre::USA;
    assert!(parler(&mut srv) && srv.quete_de(1, crate::contes::DEUX_ARBRES).unwrap().fini);
    assert!(srv.vie.carnets.values().any(|c| c.contains("manjiro")), "son histoire entre au carnet");
    assert!(parler(&mut srv));
    let plan = srv.clients[&1].inv.iter().position(|s| s.is_some_and(|s| s.id == ap::PLAN_TELEGRAPHE)).expect("le plan");
    srv.enter(shared::terre::JAPON);
    let ici = Vec3::new(8.5, 300.0, 8.5);
    let c = srv.clients.get_mut(&1).unwrap();
    (c.dim, c.sel) = (shared::terre::JAPON, 0);
    c.inv.swap(0, plan);
    va(&mut srv, 1, ici);
    let forgeron = srv.next_drop;
    srv.spawn_mob(mk::VILLAGER, ici + Vec3::X, 0.0, 20.0);
    srv.mobs.iter_mut().find(|m| m.id == forgeron).unwrap().folk = village::Folk::of(shared::trade::TOOLSMITH, 1);
    assert!(srv.parler(1, forgeron));
    assert!(srv.quete_de(1, crate::contes::CADEAU).unwrap().fini);
    assert!(srv.clients[&1].held().is_none(), "le plan est donne");
    assert!(!srv.parler(1, forgeron), "ensuite, il commerce");
    assert!(textes(&rx).iter().any(|t| t.contains("Quête finie")));
}

/// H17 : le carnet note ce que l'on porte et l'endroit ou l'on est, et se rouvre plus tard.
#[test]
fn le_carnet_se_remplit_tout_seul() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "port_baleinier");
    charge(&mut srv, &v);
    let rx = joueur(&mut srv, 1, place(&v));
    srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(ap::HARPON, 1));
    heure(&mut srv, 5000.0);
    tours(&mut srv, 45);
    srv.ouvrir_le_carnet(1);
    let lignes = rx.try_iter().find_map(|m| if let ServerMsg::Carnet { lignes, .. } = m { Some(lignes) } else { None }).expect("le carnet");
    let cles: Vec<&str> = lignes.iter().map(|k| shared::usa::carnet::LIGNES[*k as usize].cle).collect();
    assert!(cles.contains(&"harpon") && cles.contains(&"port_baleinier"), "{cles:?}");
    assert!(cles.len() >= 3, "et la contree : {cles:?}");
}

/// Toute phrase de ces modules se redit en anglais et en japonais.
#[test]
fn chaque_phrase_a_sa_traduction() {
    let connues: std::collections::HashSet<&str> = shared::usa::dits::DITS.iter().chain(shared::suisse::dits::DITS).map(|d| d[0]).collect();
    let mut sans = Vec::new();
    for (f, source) in [("commune", include_str!("commune.rs")), ("fetes", include_str!("fetes.rs")), ("jeux", include_str!("jeux.rs")), ("contes", include_str!("contes.rs")), ("fetes_alpes", include_str!("fetes_alpes.rs")), ("jeux_alpes", include_str!("jeux_alpes.rs")), ("passeurs", include_str!("passeurs.rs")), ("table", include_str!("table.rs")), ("suisse_legendes", include_str!("mobs/suisse_legendes.rs")), ("boss_suisse", include_str!("mobs/boss_suisse.rs")), ("donjons_suisses", include_str!("donjons_suisses.rs")), ("suisse_objets", include_str!("suisse_objets.rs"))] {
        for ligne in source.split("#[cfg(test)]").next().unwrap().lines().map(str::trim).filter(|l| !l.starts_with("//")) {
            if ligne.contains("format!(") {
                continue;
            }
            for t in ligne.split('"').skip(1).step_by(2) {
                // Une phrase : des mots, et pas un nom de code.
                if t.contains(' ') && t.chars().any(char::is_alphabetic) && !connues.contains(t) {
                    sans.push(format!("{f} : {t}"));
                }
            }
        }
    }
    use shared::suisse::ouvrages as alpes;
    let des_alpes = alpes::PROJETS.iter().copied().chain(alpes::FETES.iter().flat_map(|f| [f.nom, f.mot])).chain(alpes::CONTES.iter().flat_map(|c| c.phrases.iter().copied()));
    for t in ouvrages::PROJETS.iter().copied().chain(ouvrages::FETES.iter().map(|f| f.nom)).chain(des_alpes) {
        if !connues.contains(t) {
            sans.push(t.to_string());
        }
    }
    assert!(sans.is_empty(), "sans traduction :\n{}", sans.join("\n"));
}

/// O5 : chaque machine se remplit par une tremie au-dessus, travaille, et se vide par une tremie dessous.
#[test]
fn chaque_machine_tourne_entre_deux_tremies() {
    use shared::usa::machines as mc;
    for m in ap::blocs().filter(|b| ap::machine_de(*b) && *b != ap::DERRICK) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.world.ensure((0, 0));
        let p = [8, 300, 8];
        let (haut, bas) = ([8, 301, 8], [8, 299, 8]);
        srv.world.set(p, m, shared::ro::meta(2, false));
        srv.world.set(haut, blocks::HOPPER, 3);
        srv.world.set(bas, blocks::HOPPER, 3);
        let entre = mc::entrees(m)[0];
        let q = mc::recette(m, entre).unwrap();
        srv.world.chests.insert(haut, vec![Some(Stack::new(entre, 1)), None, None, None, None]);
        let mut feu = crate::world::Furnace::default();
        if !mc::sans_feu(m) {
            feu.fuel = Some(Stack::new(items::COAL, 4));
        }
        srv.world.furnaces.insert(p, feu);
        // Une machine a manivelle veut un bras : quelqu'un devant sa fenetre.
        if mc::a_bras(m) {
            let (tx, _) = std::sync::mpsc::channel();
            let mut cl = Client::new(tx, [p[0] as f64 + 0.5, 300.0, p[2] as f64 - 1.5]);
            cl.ready = true;
            srv.clients.insert(1, cl);
        }
        let (mut fini, mut tire) = (false, 0);
        // Le sechoir va moitie moins vite la nuit.
        for _ in 0..(q.temps * q.n as f64 / 5.0) as usize + 600 {
            srv.tick += 1;
            srv.ecouler(20.0);
            if mc::a_bras(m) {
                srv.geste_a_la_machine(1, p, shared::postes::Geste::Agir { quoi: shared::postes::TOURNER, force: 1.0, x: 0.0, y: 0.0 });
            }
            srv.tick_furnaces();
            srv.tick_hoppers();
            // Celle du dessous se vide a mesure : trois tapis roules n'y tiennent pas ensemble.
            if let Some(c) = srv.world.chests.get_mut(&bas) {
                tire += items::count(c, q.sort);
                c.fill(None);
            }
            fini = tire == q.n as u32;
            if fini {
                break;
            }
        }
        assert!(fini, "{} ne va pas au bout", items::name(m as shared::items::Id));
    }
}

/// Chaque sorte de ville a son feu du soir, son decor pour chacune des huit fetes, et de quoi batir.
#[test]
fn chaque_ville_a_son_feu_et_ses_decors() {
    let mut manque = Vec::new();
    for s in shared::usa::villages::SORTES.iter().filter(|s| !s.nation()) {
        let (mut srv, seed) = pays();
        let v = ville(seed, &s.mot());
        charge(&mut srv, &v);
        let rx = joueur(&mut srv, 1, place(&v));
        gens(&mut srv, place(&v), 2);
        let c = cle(srv.dim, &v);
        srv.day = 1;
        heure(&mut srv, 13_000.0);
        tours(&mut srv, 25);
        if !srv.vie.veillees.contains_key(&c) {
            manque.push(format!("{} : pas de feu", s.mot()));
        }
        for f in 1..=8 {
            srv.day = f * 8;
            heure(&mut srv, 5000.0);
            tours(&mut srv, 12);
            let n = srv.vie.fetes.get(&c).map_or(0, |p| p.blocs.len());
            if n < 6 {
                manque.push(format!("{} : {} n'a que {n} blocs", s.mot(), ouvrages::FETES[f as usize % 8].nom));
            }
        }
        srv.day = 68;
        while srv.day % 8 != REUNION || cirque_le(&v, srv.day) {
            srv.day += 1;
        }
        heure(&mut srv, 9000.0);
        tours(&mut srv, 12);
        heure(&mut srv, 11_200.0);
        tours(&mut srv, 12);
        if !srv.vie.chantiers.contains_key(&c) {
            manque.push(format!("{} : pas de chantier, {:?}", s.mot(), textes(&rx).last()));
        }
    }
    assert!(manque.is_empty(), "{manque:#?}");
}

/// La reunion, le chantier et la fete dans un vrai monde qui tourne : tout le tour de jeu, avec ses habitants.
#[test]
fn trois_jours_de_vie_au_port() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "port_baleinier");
    charge(&mut srv, &v);
    srv.settle_villagers();
    let _rx = joueur(&mut srv, 1, place(&v));
    for (jour, h) in [(1, 5000.0), (4, 9000.0), (4, 11_200.0), (5, 2000.0), (8, 9500.0), (8, 13_000.0)] {
        eprintln!("jour {jour}, {h} : {} habitants", srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER).count());
        srv.day = jour;
        heure(&mut srv, h);
        for _ in 0..240 {
            srv.tick();
        }
    }
    let c = cle(srv.dim, &v);
    assert!(srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER).count() > 8);
    assert!(srv.vie.reunions.contains_key(&c) && srv.vie.fetes.contains_key(&c));
}

/// Ni le cirque ni le chantier ne se posent sur le champ, la voie ou la maison d'un joueur.
#[test]
fn le_village_ne_batit_pas_sur_un_joueur() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "");
    charge(&mut srv, &v);
    for pose in [blocks::RAIL, blocks::FARMLAND, blocks::PLANKS, blocks::CHEST] {
        let (c, y) = srv.lieu_du_village(seed, &v, [9, 9], 8, 3, false).expect("un terrain");
        // Au niveau du sol pour la terre labouree, dessus pour le reste.
        let p = [c[0] + 4, if pose == blocks::FARMLAND { y } else { y + 1 }, c[1] + 4];
        srv.world.set([p[0], p[1] - 1, p[2]], blocks::DIRT, 0);
        srv.world.set(p, pose, 0);
        let (d, _) = srv.lieu_du_village(seed, &v, [9, 9], 8, 3, false).expect("un autre terrain");
        let dedans = (d[0]..d[0] + 9).contains(&p[0]) && (d[1]..d[1] + 9).contains(&p[2]);
        assert!(!dedans, "{} : on batit dessus", items::name(pose as shared::items::Id));
        assert_eq!(srv.world.get(p).unwrap().0, pose);
    }
}

/// H13 : le soir, des habitants vont s'asseoir ; ils se relevent pour la nuit.
#[test]
fn le_soir_on_s_assoit_sous_le_porche() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "ville_de_la_prairie");
    charge(&mut srv, &v);
    srv.settle_villagers();
    let _rx = joueur(&mut srv, 1, place(&v));
    srv.day = 1;
    heure(&mut srv, 10_600.0);
    let mut assis = std::collections::BTreeSet::new();
    for _ in 0..1600 {
        srv.tick();
        let mut sieges = std::collections::BTreeSet::new();
        for m in srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.folk.assis >= srv.tick) {
            if let Some(p) = m.folk.porche {
                assis.insert(m.id);
                assert!(sieges.insert(p), "deux sur le meme siege : {p:?}");
            }
        }
    }
    assert!(assis.len() >= 10, "{} assis", assis.len());
    heure(&mut srv, 14_000.0);
    for _ in 0..40 {
        srv.tick();
    }
    assert!(srv.mobs.iter().all(|m| m.kind != mk::VILLAGER || m.folk.assis < srv.tick), "la nuit, on rentre");
}
