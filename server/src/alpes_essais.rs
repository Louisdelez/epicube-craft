//! Les essais des gens de Suisse : chaque « fini quand » des lots G10 a G14, M3, M7, M11 et M12.
use super::*;
use shared::suisse::betes as sb;
use shared::suisse::ouvrages as alpes;
use std::sync::mpsc::{channel, Receiver};

fn pays() -> (Server, Seed) {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    srv.enter(shared::terre::SUISSE);
    let seed = srv.graine_du_pays().expect("la Suisse");
    (srv, seed)
}

fn ville(seed: Seed, mot: &str) -> Rc<Village> {
    let c = villages::chercher_sorte(seed, 0, 0, 12_000, |s| s.mot() == mot).expect("un village");
    villages::villes(seed, c[0] - 8, c[2] - 8, c[0] + 8, c[2] + 8).into_iter().next().expect("le village")
}

fn joueur(srv: &mut Server, id: u32, at: Vec3) -> Receiver<ServerMsg> {
    let (tx, rx) = channel();
    let mut c = Client::new(tx, at.to_array());
    (c.ready, c.dim, c.name, c.account) = (true, srv.dim, format!("J{id}"), [id as u8; 16]);
    srv.clients.insert(id, c);
    rx
}

fn va(srv: &mut Server, id: u32, at: Vec3) {
    let dim = srv.dim;
    let c = srv.clients.get_mut(&id).unwrap();
    (c.pos, c.prev, c.dim, c.on_ground) = (at.to_array(), at.to_array(), dim, true);
}

fn place(v: &Village) -> Vec3 {
    Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5)
}

fn charge(srv: &mut Server, a: Vec3, r: i32) {
    for x in -r..=r {
        for z in -r..=r {
            srv.world.ensure(((a.x as i32 >> 4) + x, (a.z as i32 >> 4) + z));
        }
    }
}

fn gens(srv: &mut Server, p: Vec3, n: usize) -> Vec<u32> {
    (0..n).map(|k| {
        let id = srv.next_drop;
        let la = srv.se_tenir(p + Vec3::new(k as f64 - n as f64 / 2.0, 0.0, 3.0));
        srv.spawn_mob(sb::HABITANT, la, 0.0, 20.0);
        id
    }).collect()
}

fn heure(srv: &mut Server, t: f64) {
    srv.time = t / 24_000.0;
}

fn tours(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_commune();
        srv.tick_contes();
        srv.tick_jeux_alpes();
        srv.tick_passeurs();
        srv.tick_tables();
    }
}

fn textes(rx: &Receiver<ServerMsg>) -> Vec<String> {
    rx.try_iter().filter_map(|m| match m {
        ServerMsg::Chat { text, .. } | ServerMsg::Info { text } => Some(text),
        _ => None,
    }).collect()
}

fn tient(srv: &mut Server, id: u32, st: Stack) {
    let c = srv.clients.get_mut(&id).unwrap();
    let sel = c.sel;
    c.inv[sel] = Some(st);
}

fn a(srv: &Server, id: u32, o: shared::items::Id) -> usize {
    srv.clients[&id].inv.iter().flatten().filter(|s| s.id == o).map(|s| s.n as usize).sum()
}

/// Un plancher de `b`, haut dans le ciel, loin de tout.
fn plancher(srv: &mut Server, r: i32, b: blocks::B) -> Vec3 {
    for x in -r..=r {
        for z in -r..=r {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 290, z], b, 0);
        }
    }
    Vec3::new(0.5, 291.0, 0.5)
}

/// G10 : le village vote a main levee ; deux joueurs levent la main, le projet se batit.
#[test]
fn on_vote_a_main_levee() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "village_de_chalets");
    let p = place(&v);
    charge(&mut srv, p, 5);
    let (rx, _rx2) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X));
    srv.day = REUNION + 8;
    heure(&mut srv, 9000.0);
    tours(&mut srv, 20);
    let c = cle(srv.dim, &v);
    let s = srv.vie.scrutins.get(&c).expect("la reunion").clone();
    srv.lever_la_main(1);
    assert!(srv.vie.scrutins[&c].voix.is_empty(), "personne n'a encore appele");
    // Trois appels ; tous deux levent la main au deuxieme.
    for k in 0..3 {
        heure(&mut srv, APPELS + APPEL * k as f64 + 20.0);
        tours(&mut srv, 20);
        assert_eq!(srv.vie.scrutins[&c].appel, k + 1);
        if k == 1 {
            srv.lever_la_main(1);
            srv.lever_la_main(2);
        }
    }
    assert!(srv.vie.scrutins[&c].voix.values().all(|x| *x == s.choix[1]) && srv.vie.scrutins[&c].voix.len() == 2);
    let dits = textes(&rx);
    assert!(dits.iter().any(|t| t.contains("Qui veut")) && dits.iter().any(|t| t.contains("main(s) levée(s)") && !t.contains(": 0 main") && !t.contains(": 1 main")), "{dits:?}");
    heure(&mut srv, 11_200.0);
    tours(&mut srv, 20);
    let ch = srv.vie.chantiers.get(&c).expect("le chantier s'ouvre").clone();
    assert_eq!(ch.quoi, s.choix[1], "deux mains contre zero");
    // On apporte sa planche, jusqu'au bout.
    let au = Vec3::new(ch.rect[0] as f64 - 1.5, ch.y as f64 + 1.0, ch.rect[1] as f64 - 1.5);
    let mut n = 0;
    while srv.vie.chantiers.contains_key(&c) {
        for id in [1, 2] {
            va(&mut srv, id, au);
            tient(&mut srv, id, Stack::new(blocks::PLANKS as shared::items::Id, 64));
            assert!(srv.aider_le_chantier(id, [ch.rect[0], ch.y, ch.rect[1]]) || !srv.vie.chantiers.contains_key(&c));
        }
        tours(&mut srv, 5);
        n += 1;
        assert!(n < 3000, "le chantier n'avance plus");
    }
    // (Les bras pleins de planches, on la recoit devant soi.)
    assert!(a(&srv, 1, ap::TOURTE_NOIX) > 0 || a(&srv, 2, ap::TOURTE_NOIX) > 0 || srv.tombes(ap::TOURTE_NOIX) > 0, "le village remercie");
}

/// G10 : le jour de corvee, tout le village batit son bisse ; l'annee suivante, il repare ce que l'hiver a pris.
#[test]
fn la_corvee_batit_puis_repare() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "village_de_chalets");
    let p = place(&v);
    charge(&mut srv, p, 5);
    let _rx = joueur(&mut srv, 1, p);
    let c = cle(srv.dim, &v);
    let finir = |srv: &mut Server, jour: u64| {
        srv.day = jour;
        heure(srv, 2000.0);
        tours(srv, 20);
        let ch = srv.vie.chantiers.get(&c).expect("la corvee").clone();
        let mut n = 0;
        while srv.vie.chantiers.contains_key(&c) {
            va(srv, 1, Vec3::new(ch.rect[0] as f64 - 1.5, ch.y as f64 + 1.0, ch.rect[1] as f64 - 1.5));
            tient(srv, 1, Stack::new(blocks::PLANKS as shared::items::Id, 64));
            srv.aider_le_chantier(1, [ch.rect[0], ch.y, ch.rect[1]]);
            tours(srv, 5);
            n += 1;
            assert!(n < 3000, "la corvee n'avance plus");
        }
        ch
    };
    let premier = finir(&mut srv, 27);
    let bisses = |srv: &Server| srv.plans(&premier).iter().filter(|b| b.1 == ap::BISSE && srv.world.get(b.0).is_some_and(|x| x.0 == ap::BISSE)).count();
    let neuf = bisses(&srv);
    assert!(neuf >= 8, "{neuf} troncons de bisse");
    let second = finir(&mut srv, 27 + 64);
    assert_eq!(second.rect, premier.rect, "le meme ouvrage");
    assert_eq!(bisses(&srv), neuf, "il est repare");
    assert_eq!(srv.vie.batis[&c].iter().filter(|b| b.1 == premier.rect).count(), 1);
}

/// G12 : soixante-quatre jours, huit fetes, chacune avec ce qui la fait ; le lendemain, la place est rendue.
#[test]
fn les_huit_fetes_des_alpes() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "village_de_chalets");
    let p = place(&v);
    charge(&mut srv, p, 7);
    let rx = joueur(&mut srv, 1, p);
    gens(&mut srv, p, 6);
    let c = cle(srv.dim, &v);
    let mut vues = Vec::new();
    for jour in 1..=65u64 {
        srv.day = jour;
        // Les chantiers ont leurs essais a eux.
        srv.vie.corvees.insert(c.clone(), jour);
        srv.vie.reunions.insert(c.clone(), jour);
        heure(&mut srv, 9500.0);
        tours(&mut srv, 12);
        let Some(k) = alpes::COMMUNE.rang_de_la_fete(jour) else {
            assert!(!srv.vie.fetes.contains_key(&c) && srv.vie.eteintes.is_empty(), "jour {jour} : la place est rendue");
            continue;
        };
        vues.push(k);
        let nom = alpes::FETES[k].nom;
        let t = textes(&rx);
        assert!(t.iter().any(|t| t.contains(nom)), "{nom} s'annonce : {t:?}");
        assert!(srv.clients[&1].inv.iter().any(|s| s.is_some()), "{nom} donne quelque chose");
        srv.clients.get_mut(&1).unwrap().inv.fill(None);
        match k {
            alpes::CARNAVAL => {
                let lampes = |srv: &Server| (-20..=20).flat_map(|x| (-20..=20).flat_map(move |z| (-2..=8).map(move |y| [x, y, z]))).filter(|d| srv.world.get([v.site[0] + d[0], v.site[1] + d[1], v.site[2] + d[2]]).is_some_and(|b| matches!(b.0, ap::REVERBERE | ap::LUSTRE | blocks::LANTERN))).count();
                let avant = lampes(&srv);
                assert!(avant >= 4, "{avant} lampes");
                heure(&mut srv, 22_000.0);
                tours(&mut srv, 20);
                assert_eq!(lampes(&srv), 0, "tout s'eteint");
                assert!(srv.mobs.iter().any(|m| m.hand.is_some_and(|s| s.id == ap::LAMPION as shared::items::Id)) && !srv.alpes.fete.buts.is_empty(), "on defile");
                heure(&mut srv, 23_500.0);
                tours(&mut srv, 20);
                assert_eq!(lampes(&srv), avant, "tout se rallume");
                assert!(srv.alpes.fete.buts.is_empty() && srv.mobs.iter().all(|m| m.hand.is_none()));
            }
            alpes::CHALANDAMARZ => {
                let neige = |srv: &Server| srv.vie.fetes[&c].blocs.iter().filter(|b| b.1 == blocks::SNOW_LAYER && srv.world.get(b.0).is_some_and(|x| x.0 == blocks::SNOW_LAYER)).map(|b| b.0).collect::<Vec<_>>();
                assert!(neige(&srv).len() >= 10, "{} plaques", neige(&srv).len());
                let mut n = 0;
                while let Some(q) = neige(&srv).first().copied() {
                    va(&mut srv, 1, Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5));
                    srv.sonner_l_hiver(1);
                    n += 1;
                    assert!(n < 80);
                }
                assert!(a(&srv, 1, ap::MERINGUES) > 0, "l'hiver est parti");
                va(&mut srv, 1, p);
            }
            alpes::BONHOMME => {
                heure(&mut srv, 12_100.0);
                tours(&mut srv, 20);
                assert!(srv.alpes.fete.bonhommes.contains_key(&c), "le bucher est allume");
                let mut n = 0;
                while !textes(&rx).iter().any(|t| t.contains("BOUM")) {
                    tours(&mut srv, 60);
                    n += 1;
                    assert!(n < 60, "la tete ne saute pas");
                }
                assert!(srv.vie.fetes[&c].blocs.iter().filter(|b| b.1 == blocks::SNOW_BLOCK).all(|b| srv.world.get(b.0).is_some_and(|x| x.0 == AIR)));
            }
            alpes::POYA | alpes::DESALPE => {
                let l = srv.alpes.fete.troupeaux.get(&c).expect("le troupeau").clone();
                assert_eq!(l.len(), 7);
                srv.mener_les_corteges();
                assert!(srv.mobs.iter().filter(|m| l.contains(&m.id)).all(|m| m.leash.toward.is_some() && m.head.is_some()), "elles suivent la reine");
                heure(&mut srv, 16_100.0);
                tours(&mut srv, 20);
                assert!(srv.mobs.iter().all(|m| !l.contains(&m.id)), "le troupeau est parti");
            }
            alpes::PREMIER_AOUT => {
                heure(&mut srv, 12_500.0);
                tours(&mut srv, 20);
                let feux = srv.vie.fetes[&c].blocs.iter().filter(|b| b.1 == blocks::IRORI).count();
                assert!(feux >= 3, "{feux} feux sur les hauteurs");
            }
            alpes::VISITEURS => {
                heure(&mut srv, 12_600.0);
                tours(&mut srv, 20);
                let (porte, _) = srv.alpes.fete.masques.get(&c).and_then(|m| m.ici).expect("une porte");
                let la = Vec3::new(porte[0] as f64 + 0.5, porte[1] as f64, porte[2] as f64 + 0.5);
                let masques: Vec<u32> = srv.mobs.iter().filter(|m| m.head.is_some_and(|s| s.id == ap::MASQUE_FETE)).map(|m| m.id).collect();
                assert!(masques.len() >= 3, "{} masques", masques.len());
                srv.mobs.iter_mut().filter(|m| masques.contains(&m.id)).for_each(|m| m.pos = la + Vec3::X * 2.0);
                srv.ouvrir_aux_masques(1, porte);
                assert_eq!(a(&srv, 1, ap::MASQUE_FETE), 1);
                srv.ouvrir_aux_masques(1, porte);
                assert_eq!(a(&srv, 1, ap::MASQUE_FETE), 1, "une fois par nuit");
                heure(&mut srv, 17_100.0);
                tours(&mut srv, 20);
                assert!(srv.mobs.iter().all(|m| m.head.is_none()), "on range les masques");
            }
            alpes::BERGERS => {
                let pose = &srv.vie.fetes[&c].blocs;
                assert!(pose.iter().any(|b| b.1 == ap::RAMPE_HORNUSS) && pose.iter().any(|b| b.1 == ap::POTEAU_POMME) && pose.iter().any(|b| b.1 == ap::TABLE_JASS));
            }
            _ => unreachable!(),
        }
        srv.clients.get_mut(&1).unwrap().inv.fill(None);
        textes(&rx);
    }
    vues.sort();
    assert_eq!(vues, (0..8).collect::<Vec<_>>());
}

/// Fait avancer les projectiles et les objets, avec les jeux.
fn vols(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_projs();
        srv.tick_drops();
        srv.tick_jeux_alpes();
    }
}

/// G13 : la lutte, a deux ; la hanche bat le crochet.
#[test]
fn la_lutte_se_gagne_en_deux_passes() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 12, blocks::STONE);
    let (rx, _r) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X));
    srv.cmd_jeu(1, &["lutte"]).unwrap();
    srv.cmd_jeu(2, &["lutte"]).unwrap();
    vols(&mut srv, 2);
    for passe in 0..2 {
        srv.cmd_jeu(1, &["prise", "1"]).unwrap();
        srv.cmd_jeu(2, &["prise", "2"]).unwrap();
        vols(&mut srv, 2);
        assert_eq!(srv.alpes.luttes.len(), 1 - passe);
    }
    assert!(a(&srv, 1, ap::FRANC) == 5 && a(&srv, 2, ap::FRANC) == 0);
    assert!(textes(&rx).iter().any(|t| t.contains("brosse la sciure")));
}

/// G13 : la pierre et l'arbalete, trois essais chacun.
#[test]
fn la_pierre_et_la_pomme_se_jouent_a_deux() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 40, blocks::STONE);
    let (rx, _r) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X * 3.0));
    for id in [1, 2] {
        srv.cmd_jeu(id, &["pierre"]).unwrap();
        let c = srv.clients.get_mut(&id).unwrap();
        (c.yaw, c.pitch, c.sprinting) = (0.0, 0.7, id == 2);
    }
    for _ in 0..3 {
        for id in [1, 2] {
            tient(&mut srv, id, Stack::new(ap::PIERRE_BERGER, 1));
            // Le bras est repose.
            srv.clients.get_mut(&id).unwrap().last_hit -= std::time::Duration::from_secs(1);
            srv.shoot(id, 1.0);
            vols(&mut srv, 80);
        }
    }
    assert!(srv.alpes.concours.is_empty(), "la pierre est finie : {:?}", textes(&rx));
    assert!(a(&srv, 2, ap::FRANC) == 5 && a(&srv, 1, ap::FRANC) == 0, "qui court jette plus loin");
    // La pomme, a trente blocs : l'un vise juste, l'autre tire en l'air.
    let poteau = [0, 291, 30];
    srv.world.set(poteau, ap::POTEAU_POMME, 0);
    for id in [1, 2] {
        srv.cmd_jeu(id, &["arbalete"]).unwrap();
    }
    for _ in 0..3 {
        for (id, but) in [(1, Vec3::new(0.5, 291.5, 30.5)), (2, Vec3::new(30.5, 291.5, 0.5))] {
            let de = srv.clients[&id].eye();
            srv.spawn_shot(but + (de - but).normalize() * 2.0, (but - de).normalize() * 40.0, 0, 5.0, Some(id), None);
            vols(&mut srv, 100);
        }
    }
    let t = textes(&rx);
    assert!(srv.alpes.concours.is_empty(), "le tir est fini : {t:?}");
    assert!(t.iter().filter(|t| t.contains("En plein dans la pomme")).count() == 3, "{t:?}");
    assert_eq!(a(&srv, 1, ap::FRANC), 5);
}

/// G13 : le hornuss, trois coups chacun, et une planchette qui arrete le palet.
#[test]
fn le_hornuss_va_au_bout() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 60, blocks::STONE);
    let (rx, _r) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X * 2.0));
    let rampe = [0, 291, 2];
    srv.world.set(rampe, ap::RAMPE_HORNUSS, 0);
    assert!(srv.meuble_use(1, rampe, ap::RAMPE_HORNUSS));
    srv.meuble_use(2, rampe, ap::RAMPE_HORNUSS);
    let mut n = 0;
    while !srv.alpes.hornuss.is_empty() {
        let h = &srv.alpes.hornuss[0];
        let qui = h.gens[h.tour].0;
        let autre = 3 - qui;
        if h.vol.is_none() {
            let lance = h.jauge.is_none();
            srv.meuble_use(qui, rampe, ap::RAMPE_HORNUSS);
            vols(&mut srv, if lance { 20 } else { 1 });
            // Au premier coup du premier, l'autre est sur la route du palet.
            if n < 4 && qui == 1 {
                tient(&mut srv, autre, Stack::new(ap::PLANCHETTE, 1));
                let c = srv.clients.get_mut(&autre).unwrap();
                c.pos = [2.5, 291.0, 12.0];
            }
        } else {
            vols(&mut srv, 1);
            let palet = srv.alpes.hornuss.first().and_then(|h| h.vol).map(|v| v.2);
            if let (Some(q), true) = (palet, n < 60 && qui == 1) {
                srv.clients.get_mut(&autre).unwrap().pos = [q.x + 1.6, q.y - 1.6, q.z + 1.2];
            }
        }
        n += 1;
        assert!(n < 2000, "la partie n'en finit pas");
    }
    let t = textes(&rx);
    assert!(t.iter().any(|t| t.contains("à la planchette")) && t.iter().any(|t| t.contains("Le palet tombe")), "{t:?}");
    assert_eq!(a(&srv, 1, ap::FRANC) + a(&srv, 2, ap::FRANC), 5, "un seul gagne");
}

/// G13 : le curling, quatre pierres chacun ; la plus proche gagne.
#[test]
fn le_curling_va_au_bout() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 26, shared::kori::ASSHUKU);
    srv.world.set([0, 290, 20], shared::dyes::wool(14), 0);
    let (rx, _r) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X * 2.0));
    srv.cmd_jeu(1, &["curling"]).unwrap();
    srv.cmd_jeu(2, &["curling"]).unwrap();
    vols(&mut srv, 45);
    let mut n = 0;
    while !srv.alpes.curlings.is_empty() {
        let g = &srv.alpes.curlings[0];
        if g.commencee && g.glisse.is_none() {
            let id = g.gens[g.tour % 2].unwrap();
            let c = srv.clients.get_mut(&id).unwrap();
            // Le premier dose bien, le second lance au bout du monde.
            (c.yaw, c.pitch) = (0.0, if id == 1 { -0.35 } else { 0.0 });
            srv.glisser_la_pierre(id);
        }
        vols(&mut srv, 5);
        n += 1;
        assert!(n < 2000, "la partie n'en finit pas : {:?}", textes(&rx));
    }
    let t = textes(&rx);
    assert!(t.iter().any(|t| t.contains("gagne avec")), "{t:?}");
    assert_eq!(a(&srv, 1, ap::FRANC) + a(&srv, 2, ap::FRANC), 5);
    assert!(srv.drops.iter().all(|d| d.stack.id != ap::PIERRE_CURLING), "les pierres sont rangees");
}

/// G13 : le jass, deux joueurs et deux voisins, trois donnes.
#[test]
fn le_jass_va_au_bout() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 8, blocks::STONE);
    let (rx, rx2) = (joueur(&mut srv, 1, p), joueur(&mut srv, 2, p + Vec3::X));
    let table = [2, 291, 0];
    srv.world.set(table, ap::TABLE_JASS, 0);
    assert!(srv.meuble_use(1, table, ap::TABLE_JASS));
    srv.meuble_use(2, table, ap::TABLE_JASS);
    let (mut n, mut jouees, mut fin) = (0, 0, false);
    while !srv.alpes.tables.is_empty() {
        vols(&mut srv, 1);
        for (id, rx) in [(1, &rx), (2, &rx2)] {
            for t in textes(rx).into_iter().map(|t| t.replace('\u{1F}', " ")) {
                fin |= t.contains("On se serre la main");
                if let Some(c) = t.split("/jeu carte ").nth(1).map(|t| t.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()) {
                    srv.cmd_jeu(id, &["carte", &c]).unwrap();
                    jouees += 1;
                }
            }
        }
        n += 1;
        assert!(n < 20_000, "la partie n'en finit pas");
    }
    for rx in [&rx, &rx2] {
        fin |= textes(rx).iter().any(|t| t.contains("On se serre la main"));
    }
    assert!(jouees == 3 * 9 * 2 && fin, "{jouees} cartes de joueurs");
}

/// G13 : le slalom et la luge, a deux, l'un apres l'autre ; une porte sautee coute cinq secondes.
#[test]
fn les_descentes_sont_chronometrees() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 60, blocks::SNOW_BLOCK);
    let (rx, _r) = (joueur(&mut srv, 1, p + Vec3::Z * 30.0), joueur(&mut srv, 2, p + Vec3::Z * 30.0));
    let portes = [(-40, 13), (-25, 14), (-10, 11), (5, 14), (20, 0)];
    for (x, c) in portes {
        srv.world.set([x, 291, 0], shared::woods::fence(shared::woods::EPICEA), 0);
        srv.world.set([x, 292, 0], shared::dyes::wool(c), 0);
    }
    for (id, saute) in [(1, false), (2, true)] {
        srv.clients.get_mut(&id).unwrap().armor[3] = Some(Stack::new(ap::SKIS, 1));
        srv.clients.get_mut(&id).unwrap().armor[0] = Some(Stack::new(ap::SKIS, 1));
        for x in -41..=20 {
            let ecart = if saute && (-14..=-6).contains(&x) { 9.0 } else { 1.0 };
            va(&mut srv, id, Vec3::new(x as f64 + 0.5, 291.0, ecart));
            vols(&mut srv, 2);
        }
        va(&mut srv, id, p + Vec3::Z * 30.0);
        vols(&mut srv, 2);
    }
    let t = textes(&rx);
    assert!(t.iter().any(|t| t.contains("J1 passe l'arrivée") && t.contains("3 porte(s), 0 manquée(s)")), "{t:?}");
    assert!(t.iter().any(|t| t.contains("J2 passe l'arrivée") && t.contains("2 porte(s), 1 manquée(s)")), "{t:?}");
    assert_eq!((a(&srv, 1, ap::FRANC), a(&srv, 2, ap::FRANC)), (5, 0));
    // La luge : du vert au blanc.
    let luge = srv.next_drop;
    srv.spawn_mob(mk::LUGE, p, 0.0, 6.0);
    srv.set_ride(1, Some(luge));
    for x in [-40, -39, -20, 0, 20] {
        va(&mut srv, 1, Vec3::new(x as f64 + 0.5, 291.0, 1.0));
        vols(&mut srv, 2);
    }
    assert!(textes(&rx).iter().any(|t| t.contains("passe l'arrivée")), "la luge arrive");
}

fn trouver(srv: &Server, nom: &str) -> u32 {
    let l: Vec<u32> = srv.mobs.iter().filter(|m| m.name.as_deref() == Some(nom)).map(|m| m.id).collect();
    assert_eq!(l.len(), 1, "un seul {nom}");
    l[0]
}

fn parler(srv: &mut Server, id: u32, mob: u32) -> bool {
    let p = srv.mobs.iter().find(|m| m.id == mob).expect("il est la").pos;
    va(srv, id, p + Vec3::X);
    srv.parler(id, mob)
}

fn passe(srv: &mut Server, id: u32, d: shared::terre::Terre) {
    srv.enter(d);
    srv.clients.get_mut(&id).unwrap().dim = d;
}

/// G14 : « Le chaudron », puis « Huit vaches », de bout en bout.
#[test]
fn le_chaudron_passe_en_amerique() {
    use alpes::{CHAUDRON, HUIT_VACHES};
    let (mut srv, seed) = pays();
    let v = ville(seed, "bourg_a_arcades");
    charge(&mut srv, place(&v), 4);
    let rx = joueur(&mut srv, 1, place(&v));
    heure(&mut srv, 5000.0);
    tours(&mut srv, 60);
    let anneli = trouver(&srv, "Anneli");
    assert!(parler(&mut srv, 1, anneli));
    assert_eq!(a(&srv, 1, ap::CHAUDRON_EMIGRANT), 1);
    let ici = [8, 200, 8];
    // Pas ici : il faut la prairie.
    srv.world.ensure((0, 0));
    srv.world.set(ici, blocks::GRASS, 0);
    srv.poser_le_chaudron(1, ici);
    assert_eq!(a(&srv, 1, ap::CHAUDRON_EMIGRANT), 1);
    passe(&mut srv, 1, shared::terre::USA);
    va(&mut srv, 1, Vec3::new(8.5, 201.0, 10.5));
    srv.world.ensure((0, 0));
    srv.world.set(ici, blocks::GRASS, 0);
    srv.poser_le_chaudron(1, ici);
    assert_eq!(srv.world.get([8, 201, 8]).unwrap().0, ap::CHAUDRON_CUIVRE, "il reste la-bas");
    assert!(a(&srv, 1, ap::CHAUDRON_EMIGRANT) == 0 && !srv.quete_de(1, CHAUDRON).unwrap().fini, "reste a le dire");
    passe(&mut srv, 1, shared::terre::SUISSE);
    assert!(parler(&mut srv, 1, anneli) && srv.quete_de(1, CHAUDRON).unwrap().fini);
    assert_eq!(a(&srv, 1, ap::BREDZON), 1);
    // Et maintenant, le lait.
    assert!(parler(&mut srv, 1, anneli) && !srv.quete_de(1, HUIT_VACHES).unwrap().fini);
    passe(&mut srv, 1, shared::terre::USA);
    let la = plancher(&mut srv, 8, blocks::GRASS);
    va(&mut srv, 1, la);
    for k in 0..8 {
        if k == 7 {
            tours(&mut srv, 40);
            assert_eq!(srv.quete_de(1, HUIT_VACHES).unwrap().fait, 0, "sept ne suffisent pas");
        }
        srv.spawn_mob(sb::VACHE_BRUNE, la + Vec3::new(k as f64 - 4.0, 0.0, 3.0), 0.0, 10.0);
    }
    tours(&mut srv, 40);
    passe(&mut srv, 1, shared::terre::SUISSE);
    assert!(parler(&mut srv, 1, anneli) && srv.quete_de(1, HUIT_VACHES).unwrap().fini);
    assert!(!parler(&mut srv, 1, anneli), "ensuite, elle vit sa vie");
    assert!(textes(&rx).iter().filter(|t| t.contains("Quête finie")).count() == 2);
}

/// G14 : « L'heure de Yokohama », de bout en bout ; et une montre perdue se redonne.
#[test]
fn l_heure_de_yokohama_se_regle_au_japon() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "village_d_horlogers");
    charge(&mut srv, place(&v), 4);
    let _rx = joueur(&mut srv, 1, place(&v));
    heure(&mut srv, 5000.0);
    tours(&mut srv, 60);
    let aubin = trouver(&srv, "Maître Aubin");
    assert!(parler(&mut srv, 1, aubin) && a(&srv, 1, ap::MONTRE_TRAITE) == 1);
    srv.clients.get_mut(&1).unwrap().inv.fill(None);
    assert!(parler(&mut srv, 1, aubin) && a(&srv, 1, ap::MONTRE_TRAITE) == 1, "il en avait une autre");
    let cloche = [8, 200, 8];
    let bonsho = blocks::BONSHO;
    srv.world.ensure((0, 0));
    srv.world.set(cloche, bonsho, 0);
    assert!(srv.regler_la_montre(1, cloche));
    assert_eq!(srv.quete_de(1, alpes::HEURE).unwrap().fait, 0, "une cloche du Japon");
    passe(&mut srv, 1, shared::terre::JAPON);
    srv.world.ensure((0, 0));
    srv.world.set(cloche, bonsho, 0);
    assert!(srv.regler_la_montre(1, cloche));
    passe(&mut srv, 1, shared::terre::SUISSE);
    assert!(parler(&mut srv, 1, aubin) && srv.quete_de(1, alpes::HEURE).unwrap().fini);
    assert!(a(&srv, 1, ap::MONTRE_TRAITE) == 0 && a(&srv, 1, ap::MONTRE_REPETITION) == 1);
}

/// G14 : la pomme a quarante blocs, le pont d'une nuit et sa chevre, les trois cabris.
#[test]
fn les_contes_de_la_montagne_se_gagnent() {
    use crate::contes::{LONGUEUR_DU_PONT, POMME, PONT_D_UNE_NUIT};
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 50, blocks::STONE);
    let rx = joueur(&mut srv, 1, p);
    srv.world.set([0, 291, 45], ap::POTEAU_POMME, 0);
    srv.cmd_quete(1, &["accepter", "7"]).unwrap();
    let tire = |srv: &mut Server, but: Vec3| {
        let de = srv.clients[&1].eye();
        srv.spawn_shot(but + (de - but).normalize() * 2.0, (but - de).normalize() * 40.0, 0, 5.0, Some(1), None);
        vols(srv, 100);
    };
    tire(&mut srv, Vec3::new(4.5, 291.2, 45.5));
    assert!(srv.quete_de(1, POMME).is_none(), "un seul trait : {:?}", textes(&rx));
    srv.cmd_quete(1, &["accepter", "7"]).unwrap();
    tire(&mut srv, Vec3::new(0.5, 291.5, 45.5));
    assert!(srv.quete_de(1, POMME).is_some_and(|q| q.fini), "{:?}", textes(&rx));
    // Le pont : quarante blocs de pierre, la nuit, au-dessus du vide.
    heure(&mut srv, 14_000.0);
    srv.cmd_quete(1, &["accepter", "8"]).unwrap();
    for k in 0..LONGUEUR_DU_PONT as i32 {
        let q = [60 + k, 320, 0];
        srv.world.ensure((q[0] >> 4, 0));
        srv.world.set(q, blocks::STONE, 0);
        srv.pont_avance(1, q);
    }
    let q = srv.quete_de(1, PONT_D_UNE_NUIT).unwrap();
    assert!(q.fait == LONGUEUR_DU_PONT && !q.fini, "la chevre d'abord");
    tours(&mut srv, 40);
    assert!(!srv.quete_de(1, PONT_D_UNE_NUIT).unwrap().fini);
    srv.spawn_mob(mk::YAGI, Vec3::new(99.5, 321.0, 0.5), 0.0, 10.0);
    tours(&mut srv, 40);
    assert!(srv.quete_de(1, PONT_D_UNE_NUIT).unwrap().fini);
    // Et si l'aube arrive avant : rien.
    srv.cmd_quete(1, &["accepter", "9"]).unwrap();
    for _ in 0..3 {
        srv.cabri_ne(1, shared::suisse::faune::BOUQUETIN);
        srv.cabri_ne(1, mk::YAGI);
    }
    assert!(srv.quete_de(1, 8).unwrap().fini && a(&srv, 1, ap::CLOCHETTE_CIMES) == 1);
}

/// G14 : l'enfant suit jusqu'a l'alpage, la voyageuse jusqu'a l'edelweiss, et le refuge tient sur son arete.
#[test]
fn on_marche_ensemble_jusqu_en_haut() {
    use alpes::{MONTAGNE, REFUGE};
    use crate::contes::PETITE_FILLE;
    let (mut srv, seed) = pays();
    let v = ville(seed, "station_de_montagne");
    let p = place(&v);
    charge(&mut srv, p, 4);
    let _rx = joueur(&mut srv, 1, p);
    heure(&mut srv, 5000.0);
    tours(&mut srv, 60);
    // La voyageuse.
    let hanae = trouver(&srv, "Hanae");
    assert!(parler(&mut srv, 1, hanae));
    let haut = plancher(&mut srv, 20, blocks::GRASS);
    va(&mut srv, 1, haut);
    tours(&mut srv, 40);
    assert!(srv.mobs.iter().find(|m| m.id == hanae).unwrap().pos.distance(haut) < 4.0, "elle suit");
    assert!(!srv.quete_de(1, MONTAGNE).unwrap().fini);
    srv.world.set([4, 291, 2], ap::EDELWEISS, 0);
    tours(&mut srv, 40);
    assert!(srv.quete_de(1, MONTAGNE).unwrap().fini && a(&srv, 1, ap::PELERINE_LODEN) == 1);
    // Le refuge.
    let shin = trouver(&srv, "Shin'ichi");
    assert!(parler(&mut srv, 1, shin));
    let bois = shared::woods::planks(shared::woods::EPICEA);
    for x in -4..=4 {
        for z in 96..=104 {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 290, z], bois, 0);
            srv.world.set([x, 295, z], bois, 0);
        }
    }
    va(&mut srv, 1, Vec3::new(0.5, 291.0, 100.5));
    for z in [84, 116] {
        srv.world.ensure((0, z >> 4));
    }
    srv.world.set([2, 291, 100], blocks::IRORI, 1);
    tours(&mut srv, 40);
    assert_eq!(srv.quete_de(1, REFUGE).unwrap().fait, 0, "il manque un lit");
    let lit = (0..shared::registre::PAYS as blocks::B).find(|b| blocks::is_bed(*b)).unwrap();
    srv.world.set([-2, 291, 100], lit, 0);
    tours(&mut srv, 40);
    assert!(parler(&mut srv, 1, shin) && srv.quete_de(1, REFUGE).unwrap().fini);
    assert_eq!(a(&srv, 1, ap::GANTS_GUIDE), 1);
    // L'enfant : elle sort de chez elle, suit, et reste a l'alpage.
    srv.cmd_quete(1, &["accepter", "10"]).unwrap();
    let lisi = trouver(&srv, "Lisi");
    let al = place(&ville(seed, "alpage"));
    charge(&mut srv, al, 2);
    va(&mut srv, 1, al);
    tours(&mut srv, 60);
    assert!(srv.quete_de(1, PETITE_FILLE).unwrap().fini && a(&srv, 1, ap::BONNET_NEZ_NOIR) == 1);
    let m = srv.mobs.iter().find(|m| m.id == lisi).unwrap();
    assert!(m.age < 0.0 && m.pos.distance(al) < 8.0, "elle est chez elle");
}

/// M11 : la fondue a six, un pain perdu vaut un gage ; la raclette fond, se racle, et la meule s'en va.
#[test]
fn la_fondue_se_partage_a_six() {
    use shared::suisse::cuisine;
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 8, blocks::STONE);
    let rx: Vec<_> = (1..=6).map(|id| joueur(&mut srv, id, p + Vec3::X * (id as f64 - 3.0) * 0.6)).collect();
    let c = [0, 291, 2];
    srv.world.set(c, ap::CAQUELON, 0);
    let parts = |srv: &Server| shared::suisse::meubles::etat(ap::CAQUELON, srv.world.get(c).unwrap().1).unwrap_or(0);
    let fromage = shared::apport::objets().find(|o| cuisine::fond(*o)).unwrap();
    tient(&mut srv, 1, Stack::new(fromage, 1));
    assert!(srv.meuble_use(1, c, ap::CAQUELON) && parts(&srv) == 0, "il faut le jus de raisin");
    srv.give(1, Stack::new(ap::JUS_RAISIN, 1));
    srv.meuble_use(1, c, ap::CAQUELON);
    assert!(parts(&srv) == cuisine::PARTS && srv.clients[&1].inv.iter().all(|s| s.is_none()));
    let pain = shared::apport::objets().find(|o| cuisine::pain(*o)).unwrap();
    for id in 1..=6 {
        srv.clients.get_mut(&id).unwrap().hunger = 5.0;
        tient(&mut srv, id, Stack::new(pain, 2));
        srv.meuble_use(id, c, ap::CAQUELON);
    }
    vide_puis(&mut srv, *cuisine::FIL.start() as usize + 2);
    for id in 1..=5 {
        srv.meuble_use(id, c, ap::CAQUELON);
        assert!(srv.clients[&id].hunger > 9.0 && srv.clients[&id].chaud > srv.tick, "J{id} mange, et se rechauffe");
    }
    assert!(srv.clients[&5].chaud - srv.tick > srv.clients[&1].chaud - srv.tick, "plus on est, plus elle rechauffe");
    // Le sixieme bavarde : son pain est perdu.
    vide_puis(&mut srv, *cuisine::FIL.end() as usize + 5);
    assert!(srv.clients[&6].hunger < 6.0 && textes(&rx[0]).iter().any(|t| t.contains("J6 a perdu son pain")), "un gage");
    assert_eq!(parts(&srv), 1, "il reste la croute");
    srv.meuble_use(6, c, ap::CAQUELON);
    vide_puis(&mut srv, *cuisine::FIL.start() as usize + 2);
    srv.meuble_use(6, c, ap::CAQUELON);
    assert!(parts(&srv) == 0 && textes(&rx[0]).iter().any(|t| t.contains("J6 gratte la croûte")));
    // La raclette.
    let m = [3, 291, 2];
    srv.world.set(m, ap::DEMI_MEULE, 0);
    srv.meuble_use(1, m, ap::DEMI_MEULE);
    vide_puis(&mut srv, 200);
    srv.meuble_use(1, m, ap::DEMI_MEULE);
    assert_eq!(a(&srv, 1, ap::RACLETTE), 0, "sans feu, rien ne fond");
    srv.world.set([4, 291, 3], blocks::IRORI, 1);
    for _ in 0..12 {
        srv.meuble_use(1, m, ap::DEMI_MEULE);
        vide_puis(&mut srv, 170);
    }
    assert!(a(&srv, 1, ap::RACLETTE) == 8 && srv.world.get(m).unwrap().0 == AIR, "{} parts", a(&srv, 1, ap::RACLETTE));
}

fn vide_puis(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_tables();
    }
}

/// M3 : le poele allume chauffe la piece, pas la rue, et pas de l'autre cote du mur.
#[test]
fn le_poele_chauffe_la_piece() {
    let (mut srv, _) = pays();
    let p = plancher(&mut srv, 14, blocks::STONE);
    for x in -5..=5 {
        for z in -5..=5 {
            srv.world.set([x, 295, z], blocks::STONE, 0);
            for y in 291..295 {
                if x == 2 {
                    srv.world.set([x, y, z], blocks::STONE, 0);
                }
            }
        }
    }
    let _rx = joueur(&mut srv, 1, p);
    srv.world.set([-3, 291, 0], ap::POELE, 0);
    vide_puis(&mut srv, 30);
    assert_eq!(srv.clients[&1].chaud, 0, "eteint, il ne chauffe pas");
    srv.world.set([-3, 291, 0], ap::POELE, shared::ro::LIT);
    srv.clients.get_mut(&1).unwrap().frozen = 100;
    vide_puis(&mut srv, 30);
    assert!(srv.clients[&1].chaud > srv.tick && srv.clients[&1].frozen < 100);
    for (ou, quoi) in [(Vec3::new(4.5, 291.0, 0.5), "de l'autre cote du mur"), (Vec3::new(-3.5, 291.0, 7.5), "dehors")] {
        srv.clients.get_mut(&1).unwrap().chaud = 0;
        va(&mut srv, 1, ou);
        vide_puis(&mut srv, 30);
        assert_eq!(srv.clients[&1].chaud, 0, "{quoi}");
    }
}

/// G4 : l'alpage se vide quand le troupeau descend, et se remplit a la poya ; qui connait un joueur garde la cabane.
#[test]
fn l_alpage_n_est_habite_que_l_ete() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "alpage");
    let p = place(&v);
    charge(&mut srv, p, 4);
    let rx = joueur(&mut srv, 1, p);
    srv.mobs.retain(|m| m.kind != mk::VILLAGER);
    let ids = gens(&mut srv, p, 5);
    srv.mobs.iter_mut().find(|m| m.id == ids[0]).unwrap().folk.xp = 4;
    let la = |srv: &Server| srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER).count();
    for (jour, combien) in [(40, 5), (60, 1), (64 + 8, 1), (64 + 32, 5), (64 + 40, 5)] {
        srv.day = jour;
        heure(&mut srv, 9500.0);
        tours(&mut srv, 40);
        assert_eq!(la(&srv), combien, "jour {jour}");
    }
    let t = textes(&rx);
    assert_eq!(t.iter().filter(|t| t.contains("Les cabanes sont fermées")).count(), 1);
    assert_eq!(t.iter().filter(|t| t.contains("L'alpage se réveille")).count(), 1);
}

/// G15 : le carnet de Suisse s'ouvre d'un clic droit, meme rentre au Japon.
#[test]
fn le_carnet_de_suisse_s_ouvre_partout() {
    let (mut srv, seed) = pays();
    let v = ville(seed, "station_de_montagne");
    let rx = joueur(&mut srv, 1, place(&v));
    charge(&mut srv, place(&v), 2);
    heure(&mut srv, 5000.0);
    tours(&mut srv, 45);
    let ouvre = |srv: &mut Server| {
        srv.tick += 20;
        let sel = srv.clients[&1].sel;
        srv.clients.get_mut(&1).unwrap().inv[sel] = Some(Stack::new(ap::CARNET_SUISSE, 1));
        assert!(srv.geste(1, None), "l'objet sert");
        rx.try_iter().find_map(|m| if let ServerMsg::Carnet { pays, lignes } = m { Some((pays, lignes)) } else { None }).expect("le carnet")
    };
    let (la, notes) = ouvre(&mut srv);
    assert_eq!(la, shared::terre::SUISSE);
    assert!(!notes.is_empty(), "la station y est notee");
    srv.enter(shared::terre::JAPON);
    srv.clients.get_mut(&1).unwrap().dim = shared::terre::JAPON;
    assert_eq!(ouvre(&mut srv), (la, notes));
}
