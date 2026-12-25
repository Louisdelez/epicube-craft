//! Les essais des portails entre pays : chaque cas de « La paire », et tout ce qui passe.
use super::*;
use shared::terre::{SUISSE, USA};
use std::sync::mpsc::{channel, Receiver};

/// Le Japon, et une dalle de pierre dans le ciel ou dresser des portails.
fn lab() -> Server {
    let mut srv = Server::new(7, None);
    dalle(&mut srv);
    srv
}

fn dalle(srv: &mut Server) {
    for x in -12..=28 {
        for z in -12..=28 {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 300, z], STONE, 0);
        }
    }
    srv.world.updates.clear();
}

const O: [i32; 3] = [8, 302, 8];

fn ici() -> Bout {
    Bout { terre: JAPON, o: O, axe: 0, w: 2, h: 3 }
}

/// Dresse le cadre de `b` dans le monde actif, sans ses coins.
fn cadre(srv: &mut Server, b: &Bout) {
    for c in b.ouverture() {
        srv.world.set(c, AIR, 0);
    }
    for i in -1..=b.w {
        for j in -1..=b.h {
            if (i == -1 || i == b.w) != (j == -1 || j == b.h) {
                srv.world.set(b.case(i, j, 0), PASSAGE, 0);
            }
        }
    }
}

fn joueur(srv: &mut Server, id: u32, pos: [f64; 3]) -> Receiver<ServerMsg> {
    let (tx, rx) = channel();
    let mut c = Client::new(tx, pos);
    c.ready = true;
    c.name = format!("J{id}");
    c.account = [id as u8; 16];
    c.dim = srv.dim;
    srv.clients.insert(id, c);
    rx
}

fn sceau(srv: &mut Server, id: u32, sceau: shared::items::Id, b: &Bout) -> bool {
    let c = srv.clients.get_mut(&id).unwrap();
    c.inv[c.sel] = Some(Stack::new(sceau, 1));
    srv.sceller(id, b.case(0, -1, 0), b.case(0, 0, 0))
}

/// Un portail du Japon vers les USA, allume, et un joueur dedans.
fn ouvert() -> (Server, Receiver<ServerMsg>) {
    let mut srv = lab();
    let b = ici();
    cadre(&mut srv, &b);
    let rx = joueur(&mut srv, 1, dedans(&b));
    assert!(sceau(&mut srv, 1, pt::SCEAU_USA, &b));
    (srv, rx)
}

fn dedans(b: &Bout) -> [f64; 3] {
    let (d, n) = b.sens();
    [b.o[0] as f64 + 0.3 + d[0] as f64 * 0.5 + n[0] as f64 * 0.2, b.o[1] as f64, b.o[2] as f64 + 0.3 + d[2] as f64 * 0.5 + n[2] as f64 * 0.2]
}

fn voiles(srv: &Server, b: &Bout) -> Vec<Option<Terre>> {
    b.ouverture().map(|c| pt::mene(srv.bloc(c))).collect()
}

fn bete(srv: &mut Server, kind: shared::mobs::Espece, pos: Vec3) -> u32 {
    srv.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
    srv.mobs.last().unwrap().id
}

fn mob(srv: &mut Server, id: u32) -> &mut mobs::Mob {
    srv.mobs.iter_mut().find(|m| m.id == id).unwrap()
}

/// Combien de fois la creature `id` existe, tous mondes confondus.
fn combien(srv: &Server, id: u32) -> usize {
    srv.mobs.iter().chain(srv.parked.values().flat_map(|r| &r.mobs)).filter(|m| m.id == id).count()
}

#[test]
fn le_sceau_allume_un_cadre_complet() {
    let mut srv = lab();
    let b = ici();
    let _rx = joueur(&mut srv, 1, dedans(&b));
    cadre(&mut srv, &b);
    srv.world.set(b.case(-1, 1, 0), AIR, 0);
    assert!(sceau(&mut srv, 1, pt::SCEAU_USA, &b));
    assert!(voiles(&srv, &b).iter().all(|v| v.is_none()), "un bloc manque : rien ne s'allume");
    srv.world.set(b.case(-1, 1, 0), PASSAGE, 0);
    assert!(sceau(&mut srv, 1, pt::SCEAU_JAPON, &b));
    assert!(voiles(&srv, &b).iter().all(|v| v.is_none()), "le sceau du pays ou l'on est n'ouvre rien");
    // D'ou que l'on touche la pierre, coin bas, montant ou linteau.
    for (i, j) in [(0, -1), (-1, 2), (2, 0), (1, 3)] {
        let mut srv = lab();
        let _rx = joueur(&mut srv, 1, dedans(&b));
        cadre(&mut srv, &b);
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack::new(pt::SCEAU_USA, 1));
        assert!(srv.sceller(1, b.case(i, j, 0), b.case(i, j, 1)));
        assert_eq!(voiles(&srv, &b), vec![Some(USA); 6], "touche en ({i}, {j})");
        assert_eq!(srv.clients[&1].held(), Some(pt::SCEAU_USA), "le sceau ne s'use pas");
    }
    // Trop petit, trop grand, et les deux sens.
    for (w, h, bon) in [(1, 3, false), (2, 2, false), (2, 3, true), (21, 21, true), (22, 3, false)] {
        for axe in 0..2 {
            let mut srv = lab();
            let b = Bout { w, h, axe, o: [2, 302, 2], terre: JAPON };
            let _rx = joueur(&mut srv, 1, [0.0; 3]);
            cadre(&mut srv, &b);
            sceau(&mut srv, 1, pt::SCEAU_USA, &b);
            assert_eq!(voiles(&srv, &b).iter().all(|v| *v == Some(USA)), bon, "{w} x {h}, axe {axe}");
        }
    }
}

#[test]
fn cadre_brise_le_voile_tombe() {
    let (mut srv, _rx) = ouvert();
    let b = ici();
    srv.run_updates(60);
    assert_eq!(voiles(&srv, &b), vec![Some(USA); 6], "il tient tout seul");
    srv.world.set(b.case(2, 1, 0), AIR, 0);
    srv.run_updates(60);
    assert_eq!(voiles(&srv, &b), vec![None; 6]);
}

#[test]
fn aucun_portail_hors_des_pays_ni_torii_aux_usa() {
    let mut srv = lab();
    srv.enter(YOMI);
    let b = Bout { terre: YOMI, ..ici() };
    for k in b.chunks(3) {
        srv.world.ensure(k);
    }
    cadre(&mut srv, &b);
    let _rx = joueur(&mut srv, 1, [0.0; 3]);
    assert!(sceau(&mut srv, 1, pt::SCEAU_USA, &b));
    assert_eq!(voiles(&srv, &b), vec![None; 6]);
    srv.enter(USA);
    for k in b.chunks(3) {
        srv.world.ensure(k);
    }
    for c in b.cadre() {
        srv.world.set(c, OBSIDIAN, 0);
    }
    assert!(!srv.light_torii(b.o), "le torii d'obsidienne ne s'allume pas aux USA");
    assert_eq!(terre::jumeau(USA), None);
}

/// Cent allers-retours : le meme sac, la meme place, la meme paire.
#[test]
fn cent_allers_retours() {
    let (mut srv, _rx) = ouvert();
    let b = ici();
    {
        let c = srv.clients.get_mut(&1).unwrap();
        for (k, s) in c.inv.iter_mut().enumerate() {
            *s = Some(Stack::new(1 + k as shared::items::Id, 1 + k as u8));
        }
        c.armor[0] = Some(Stack::new(items::armor_id(0, 2), 1));
        c.offhand = Some(Stack::new(items::SHIELD, 1));
        (c.hp, c.hunger, c.xp) = (13.0, 11.0, 777);
    }
    let sac = |srv: &Server| {
        let c = &srv.clients[&1];
        (c.inv.to_vec(), c.armor.to_vec(), c.offhand, c.hp.to_bits(), c.hunger.to_bits(), c.xp)
    };
    let (avant, place) = (sac(&srv), srv.clients[&1].pos);
    let mut la_bas = None;
    for tour in 0..100 {
        srv.enter(JAPON);
        srv.franchir(1);
        assert_eq!(srv.clients[&1].dim, USA, "tour {tour}");
        assert_eq!(*la_bas.get_or_insert(srv.clients[&1].pos), srv.clients[&1].pos, "tour {tour}");
        assert!(srv.clients[&1].veil_t < 0.0, "on n'est pas repris aussitot");
        srv.enter(USA);
        srv.franchir(1);
        assert_eq!((srv.clients[&1].dim, srv.clients[&1].pos), (JAPON, place), "tour {tour}");
        assert_eq!(sac(&srv), avant, "tour {tour}");
    }
    assert_eq!(srv.portails.len(), 1, "une seule paire");
    let j = srv.portails.jumeau(&b).unwrap();
    assert_eq!((j.terre, j.axe, j.w, j.h), (USA, b.axe, b.w, b.h));
    // L'attente du voile, en vrai : quatre secondes en survie.
    for _ in 0..(3.0 / DT) as usize {
        srv.tick_veils();
    }
    assert_eq!(srv.clients[&1].dim, JAPON, "arrive dans le voile, on n'est pas remporte");
    srv.clients.get_mut(&1).unwrap().pos = [0.5, 301.0, 0.5];
    srv.tick_veils();
    srv.clients.get_mut(&1).unwrap().pos = place;
    for _ in 0..(3.0 / DT) as usize {
        srv.tick_veils();
    }
    assert_eq!(srv.clients[&1].dim, JAPON);
    for _ in 0..(1.2 / DT) as usize {
        srv.tick_veils();
    }
    assert_eq!(srv.clients[&1].dim, USA);
}

/// Le jumeau se pose sur le sol, son voile leve, et l'on peut en sortir a pied des deux cotes.
#[test]
fn le_jumeau_est_pareil_et_l_on_en_sort() {
    for (axe, w, h) in [(0, 2, 3), (1, 2, 3), (0, 5, 7), (1, 21, 21)] {
        let mut srv = lab();
        let b = Bout { terre: JAPON, o: [4, 302, 4], axe, w, h };
        let _rx = joueur(&mut srv, 1, [0.0; 3]);
        cadre(&mut srv, &b);
        sceau(&mut srv, 1, pt::SCEAU_USA, &b);
        let j = srv.jumeau(&b, USA).unwrap();
        assert_eq!((j.axe, j.w, j.h), (axe, w, h));
        assert!(srv.debout(&j, JAPON));
        assert!((j.o[0] - b.o[0]).abs() <= RAYON && (j.o[2] - b.o[2]).abs() <= RAYON);
        for k in [-1, 1] {
            for i in 0..w {
                assert!(blocks::solid(srv.bloc(j.case(i, -1, k)), 0), "un sol devant");
                assert!((0..2).all(|y| !blocks::solid(srv.bloc(j.case(i, y, k)), 0)), "la place de passer");
            }
        }
        srv.run_updates(200);
        assert!(srv.debout(&j, JAPON));
    }
}

#[test]
fn le_jumeau_en_pleine_roche_en_mer_et_chez_quelqu_un() {
    // Parti de sous terre : une salle creusee a la meme hauteur.
    let mut srv = lab();
    let fond = Bout { o: [8, 20, 8], ..ici() };
    cadre(&mut srv, &fond);
    let j = srv.jumeau(&fond, USA).unwrap();
    assert_eq!(j.o[1], 20);
    assert!(srv.debout(&j, JAPON));
    assert!((0..3).all(|y| srv.bloc(j.case(0, y, 1)) == AIR && srv.bloc(j.case(1, y, -1)) == AIR), "la salle");
    assert!(blocks::solid(srv.bloc(j.case(0, 5, 0)), 0), "la roche au-dessus");

    // En pleine mer : un ponton, au ras de l'eau.
    let g = srv.world.graine();
    let mer = (0..400).map(|k| (k * 16, 24)).find(|&(x, z)| [-40, 0, 40].iter().all(|a| [-40, 0, 40].iter().all(|c| gen::column_pays(g, x + a, z + c).0 < g.sea() - 4))).expect("une mer");
    let ciel = Bout { o: [mer.0, 302, mer.1], ..ici() };
    srv.enter(JAPON);
    let j = srv.jumeau(&ciel, USA).unwrap();
    assert!(srv.debout(&j, JAPON));
    assert_eq!(j.o[1], g.sea() + 1);
    for k in [-2, -1, 1, 2] {
        assert_eq!(srv.bloc(j.case(0, -1, k)), PLANKS);
    }
    srv.run_updates(400);
    assert!(b_sec(&srv, &j), "le voile et le passage restent au sec");

    // Chez quelqu'un : rien n'est touche, le portail se pose a cote.
    let mut srv = lab();
    srv.enter(USA);
    let g = srv.world.graine();
    let mut maison = Vec::new();
    for x in -2..20 {
        for z in -2..20 {
            srv.world.ensure((x >> 4, z >> 4));
            let y = gen::column_pays(g, x, z).0;
            srv.world.set([x, y, z], COBBLE, 0);
            srv.world.set([x, y + 1, z], CHEST, 0);
            maison.push(([x, y, z], COBBLE));
            maison.push(([x, y + 1, z], CHEST));
        }
    }
    srv.enter(JAPON);
    let j = srv.jumeau(&ici(), USA).unwrap();
    assert!(srv.debout(&j, JAPON));
    assert!(maison.iter().all(|(p, b)| srv.bloc(*p) == *b), "rien n'est ecrase");
    assert!((j.o[0] - O[0]).pow(2) + (j.o[2] - O[2]).pow(2) <= RAYON * RAYON);

    // Tout est bati sur trente-deux blocs : au-dessus, sur sa dalle.
    let mut srv = lab();
    srv.enter(USA);
    let mut ville = Vec::new();
    for x in -40..60 {
        for z in -40..60 {
            srv.world.ensure((x >> 4, z >> 4));
            let y = gen::column_pays(g, x, z).0.max(g.sea());
            srv.world.set([x, y, z], COBBLE, 0);
            ville.push([x, y, z]);
        }
    }
    srv.enter(JAPON);
    let j = srv.jumeau(&ici(), USA).unwrap();
    assert!(srv.debout(&j, JAPON));
    assert!(ville.iter().all(|p| srv.bloc(*p) == COBBLE));
    assert!(blocks::solid(srv.bloc(j.case(0, -1, 1)), 0), "une dalle ou poser le pied");
}

fn b_sec(srv: &Server, j: &Bout) -> bool {
    srv.portails.jumeau(j).is_some() && j.ouverture().all(|c| pt::mene(srv.bloc(c)).is_some()) && (0..j.w).all(|i| [-1, 1].iter().all(|k| srv.bloc(j.case(i, 0, *k)) != WATER))
}

#[test]
fn un_jumeau_brise_se_refait_deux_s_oublient() {
    let (mut srv, _rx) = ouvert();
    let b = ici();
    srv.franchir(1);
    let j = srv.portails.jumeau(&b).unwrap();
    // L'un brise : l'autre reste allume, et le refait au passage suivant, a la meme place.
    srv.enter(USA);
    srv.world.set(j.case(-1, 1, 0), AIR, 0);
    srv.run_updates(80);
    assert_eq!(voiles(&srv, &j), vec![None; 6]);
    srv.tick_portails();
    assert_eq!(srv.portails.len(), 1);
    srv.enter(JAPON);
    assert!(srv.debout(&b, USA));
    assert_eq!(srv.jumeau(&b, USA), Some(j));
    assert!(srv.debout(&j, JAPON));
    // Quelqu'un a bati a sa place : il se refait a cote, et n'ecrase rien.
    srv.enter(USA);
    for c in j.ouverture() {
        srv.world.set(c, COBBLE, 0);
    }
    srv.tick_portails();
    srv.enter(JAPON);
    let j2 = srv.jumeau(&b, USA).unwrap();
    assert_ne!(j2.o, j.o);
    assert!(j.ouverture().all(|c| srv.bloc(c) == COBBLE));
    // Les deux brises : la paire s'oublie.
    srv.world.set(j2.case(-1, 1, 0), AIR, 0);
    srv.run_updates(80);
    srv.enter(JAPON);
    srv.world.set(b.case(-1, 1, 0), AIR, 0);
    srv.run_updates(80);
    srv.tick_portails();
    assert_eq!(srv.portails.len(), 0);
}

/// Un autre sceau : l'ancien jumeau s'eteint, et la paire change. (Le tiers pays est ici Yomi, faute d'un troisieme.)
#[test]
fn changer_de_sceau_change_de_paire() {
    let mut srv = lab();
    let b = ici();
    cadre(&mut srv, &b);
    let _rx = joueur(&mut srv, 1, [0.0; 3]);
    let vieux = Bout { terre: YOMI, o: [8, 100, 8], ..b };
    srv.enter(YOMI);
    for k in vieux.chunks(3) {
        srv.world.ensure(k);
    }
    cadre(&mut srv, &vieux);
    srv.lever(&vieux, JAPON);
    srv.portails.lier(b, vieux);
    srv.enter(JAPON);
    sceau(&mut srv, 1, pt::SCEAU_USA, &b);
    assert_eq!(srv.portails.len(), 0);
    srv.enter(YOMI);
    assert_eq!(voiles(&srv, &vieux), vec![None; 6], "l'ancien jumeau s'eteint");
    srv.enter(JAPON);
    assert_eq!(srv.jumeau(&b, USA).map(|j| j.terre), Some(USA));
}

/// Deux portails cote a cote ont chacun leur jumeau.
#[test]
fn chaque_portail_a_son_jumeau() {
    let mut srv = lab();
    let _rx = joueur(&mut srv, 1, [0.0; 3]);
    let tous: Vec<Bout> = (0..3).map(|k| Bout { o: [4, 302, 4 + 3 * k], ..ici() }).collect();
    let mut jumeaux = Vec::new();
    for b in &tous {
        srv.enter(JAPON);
        cadre(&mut srv, b);
        sceau(&mut srv, 1, pt::SCEAU_USA, b);
        jumeaux.push(srv.jumeau(b, USA).unwrap());
    }
    assert_eq!(srv.portails.len(), 3);
    for (b, j) in tous.iter().zip(&jumeaux) {
        srv.enter(USA);
        assert!(srv.debout(j, JAPON), "{j:?}");
        assert_eq!(srv.jumeau(j, JAPON), Some(*b));
    }
    // Le registre s'ecrit et se relit.
    let texte = srv.portails.texte();
    let d = std::env::temp_dir().join(format!("epicube-portails-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(FICHIER), &texte).unwrap();
    let lu = Paires::lire(&Some(d.clone()));
    assert_eq!((lu.texte(), lu.len()), (texte, 3));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn les_betes_passent_avec_leur_maitre() {
    let (mut srv, _rx) = ouvert();
    let p = Vec3::from(dedans(&ici()));
    let la = |dx: f64, dz: f64| p + Vec3::new(dx, 0.0, dz);
    let vache = bete(&mut srv, mk::COW, la(3.0, 2.0));
    mob(&mut srv, vache).leash.to = Some(Tether::Player(1));
    mob(&mut srv, vache).name = Some("Hana".into());
    // Une chevre tenue par la vache, un okami debout, un assis, un trop loin, un sauvage, un oni.
    // Une longhorn des USA, en laisse elle aussi.
    let longhorn = bete(&mut srv, shared::usa::betes::VACHE, la(3.5, 1.0));
    mob(&mut srv, longhorn).leash.to = Some(Tether::Player(1));
    let chevre = bete(&mut srv, mk::YAGI, la(4.0, 2.0));
    mob(&mut srv, chevre).leash.to = Some(Tether::Mob(vache));
    let cle = mobs::compagnons::owner_key(&[1; 16]);
    let chien = |srv: &mut Server, pos: Vec3, assis: bool, maitre: bool| {
        let id = bete(srv, mk::OKAMI, pos);
        let m = mob(srv, id);
        (m.pet.owner, m.pet.sitting) = (maitre.then(|| cle.clone()), assis);
        id
    };
    let debout = chien(&mut srv, la(-2.0, 3.0), false, true);
    let assis = chien(&mut srv, la(-3.0, 3.0), true, true);
    let loin = chien(&mut srv, la(12.0, 3.0), false, true);
    let sauvage = chien(&mut srv, la(1.0, 3.0), false, false);
    let oni = bete(&mut srv, mk::ZOMBIE, la(2.0, 3.0));
    // Le joueur va a cheval, un second le suit a pied.
    let cheval = bete(&mut srv, mk::UMA, p);
    srv.set_ride(1, Some(cheval));
    let _rx2 = joueur(&mut srv, 2, la(1.0, 4.0).to_array());
    let total = srv.mobs.len();
    for tour in 0..20 {
        let d = srv.dim;
        srv.franchir(1);
        let vers = if d == JAPON { USA } else { JAPON };
        assert_eq!(srv.clients[&1].dim, vers, "tour {tour}");
        srv.enter(vers);
        for id in [vache, chevre, debout, cheval, longhorn] {
            assert!(srv.mobs.iter().any(|m| m.id == id), "tour {tour} : {id} est passe");
            assert_eq!(combien(&srv, id), 1);
        }
        for id in [assis, loin, sauvage, oni] {
            assert_eq!(srv.mobs.iter().any(|m| m.id == id), vers == JAPON, "tour {tour} : {id} reste au Japon");
            assert_eq!(combien(&srv, id), 1);
        }
        assert_eq!(srv.clients[&1].riding, Some(cheval), "toujours en selle");
        assert_eq!(mob(&mut srv, cheval).ride.seats, vec![Seat::Player(1)]);
        assert_eq!(mob(&mut srv, vache).leash.to, Some(Tether::Player(1)), "toujours en laisse");
        assert_eq!(mob(&mut srv, vache).name.as_deref(), Some("Hana"));
    }
    assert_eq!(srv.clients[&2].dim, JAPON, "l'autre joueur n'a pas bouge");
    let partout = srv.mobs.len() + srv.parked.values().map(|r| r.mobs.len()).sum::<usize>();
    assert_eq!(partout, total, "ni perdu, ni double");
}

#[test]
fn le_chariot_passe_avec_sa_charge_et_l_objet_jete_aussi() {
    let (mut srv, _rx) = ouvert();
    srv.clients.get_mut(&1).unwrap().pos = [0.5, 301.0, 0.5];
    srv.tick_portails();
    let milieu = Vec3::new(O[0] as f64 + 1.0, O[1] as f64, O[2] as f64 + 0.5);
    let chariot = bete(&mut srv, mk::CHEST_CART, milieu);
    let mut caisse: Vec<Slot> = vec![None; 27];
    caisse[3] = Some(Stack::new(items::KOBAN, 12));
    srv.world.cargo.insert(chariot, caisse.clone());
    // Une barque : une poule devant, un oni derriere ; l'oni reste.
    let barque = bete(&mut srv, mk::BOAT, milieu);
    let (poule, oni) = (bete(&mut srv, mk::CHICKEN, milieu), bete(&mut srv, mk::ZOMBIE, milieu));
    mob(&mut srv, barque).ride.seats = vec![Seat::Mob(poule), Seat::Mob(oni)];
    mob(&mut srv, poule).seat = Some(barque);
    mob(&mut srv, oni).seat = Some(barque);
    let pile = Stack::new(items::KOBAN, 7);
    srv.spawn_drop(milieu + Vec3::Y * 0.5, Vec3::new(0.0, 0.0, 3.0), pile, 0.5);
    // Une fleche ne passe pas.
    let fleches = srv.projs.len();
    srv.tick_portails();
    srv.enter(USA);
    assert_eq!(srv.world.cargo.get(&chariot), Some(&caisse));
    for id in [chariot, barque, poule] {
        assert!(srv.mobs.iter().any(|m| m.id == id));
        assert_eq!(combien(&srv, id), 1);
    }
    assert!(!srv.mobs.iter().any(|m| m.id == oni));
    assert_eq!(mob(&mut srv, barque).ride.seats, vec![Seat::Mob(poule)]);
    assert_eq!(srv.drops.len(), 1);
    assert_eq!((srv.drops[0].stack.id, srv.drops[0].stack.n, srv.drops[0].vel.z), (pile.id, 7, 3.0), "avec son elan");
    // Arrive dans le voile, rien ne repart tant que rien n'en est sorti.
    for _ in 0..5 {
        srv.tick_portails();
    }
    srv.enter(USA);
    assert_eq!((srv.drops.len(), srv.projs.len()), (1, fleches));
    let dehors = mob(&mut srv, chariot).pos + Vec3::Z * 3.0;
    let dans = std::mem::replace(&mut mob(&mut srv, chariot).pos, dehors);
    srv.tick_portails();
    srv.enter(USA);
    mob(&mut srv, chariot).pos = dans;
    srv.tick_portails();
    srv.enter(JAPON);
    assert!(srv.mobs.iter().any(|m| m.id == chariot), "ressorti puis rentre, il revient");
    assert_eq!(srv.world.cargo.get(&chariot), Some(&caisse));
    assert_eq!(mob(&mut srv, oni).seat, None);
}

/// La partie sauvee apres un passage, puis rouverte : la vache est une fois, du bon cote, et le portail ramene chez soi.
#[test]
fn sauve_puis_rouvert() {
    let d = std::env::temp_dir().join(format!("epicube-passage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(terre::PAYS_DEPART), "japon").unwrap();
    let b = ici();
    {
        let mut srv = Server::new(7, Some(d.clone()));
        dalle(&mut srv);
        cadre(&mut srv, &b);
        let _rx = joueur(&mut srv, 1, dedans(&b));
        sceau(&mut srv, 1, pt::SCEAU_USA, &b);
        let vache = bete(&mut srv, mk::COW, Vec3::from(dedans(&b)) + Vec3::X * 2.0);
        mob(&mut srv, vache).leash.to = Some(Tether::Player(1));
        mob(&mut srv, vache).name = Some("Hana".into());
        srv.save_all();
        srv.enter(JAPON);
        srv.franchir(1);
        assert!(srv.traverse);
        srv.save_all();
        assert!(!srv.traverse);
        disque::attendre();
    }
    assert!(!std::fs::read_dir(&d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".journal")));
    let mut srv = Server::new(7, Some(d.clone()));
    let hana = |srv: &Server| srv.mobs.iter().filter(|m| m.name.as_deref() == Some("Hana")).count();
    assert_eq!(hana(&srv), 0);
    srv.enter(USA);
    assert_eq!(hana(&srv), 1);
    let j = srv.portails.jumeau(&b).unwrap();
    assert!(srv.debout(&j, JAPON));
    assert_eq!(srv.jumeau(&j, JAPON), Some(b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_chaque_pays_son_heure_sa_meteo_et_sa_nuit() {
    let mut srv = lab();
    (srv.time, srv.day) = (0.2, 3);
    let rx1 = joueur(&mut srv, 1, [0.5, 301.0, 0.5]);
    srv.enter(USA);
    assert!((srv.time - 0.7).abs() < 1e-9 && srv.day == 3, "midi ici, minuit la-bas");
    let rx2 = joueur(&mut srv, 2, [0.5, 200.0, 0.5]);
    srv.enter(JAPON);
    assert!((srv.time - 0.2).abs() < 1e-9 && srv.day == 3);
    // Aller et revenir mille fois ne decale rien.
    for _ in 0..1000 {
        srv.enter(USA);
        srv.enter(YOMI);
        srv.enter(JAPON);
    }
    assert!((srv.time - 0.2).abs() < 1e-9 && srv.day == 3);
    srv.dire_l_heure();
    let heure = |rx: &Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::Time { time, .. } = m { Some(time) } else { None }).last().unwrap();
    assert!((heure(&rx1) - 0.2).abs() < 1e-9);
    assert!((heure(&rx2) - 0.7).abs() < 1e-9);
    // Il pleut au Japon seulement ; Yomi et le Japon partagent le ciel.
    srv.set_weather(1, 10_000);
    let pluie = |rx: &Receiver<ServerMsg>| rx.try_iter().any(|m| matches!(m, ServerMsg::Weather { rain: true, .. }));
    assert!(pluie(&rx1) && !pluie(&rx2));
    srv.enter(USA);
    assert!(!srv.weather.rain);
    srv.enter(YOMI);
    assert!(srv.weather.rain);
    // Chaque ciel avance, meme celui que personne n'a active.
    srv.enter(USA);
    let avant = srv.ciels[&JAPON].rain_t;
    srv.tick_weather();
    assert_eq!(srv.ciels[&JAPON].rain_t, avant - 1);
    // Le seul joueur des USA dort : la nuit y passe, sans demander l'avis de celui du Japon.
    for dz in 0..2 {
        srv.world.ensure((0, 0));
        srv.world.set([4, 200, 4 + dz], STONE, 0);
    }
    srv.world.set([4, 201, 4], BED, 0);
    srv.clients.get_mut(&2).unwrap().pos = [4.5, 201.6, 4.5];
    srv.sleep(2, [4, 201, 4]);
    assert!(srv.clients[&2].sleeping.is_some(), "il fait nuit aux USA : on s'y couche");
    assert_eq!((srv.clients[&2].home.is_some(), srv.clients[&2].home_dim), (true, USA));
    for _ in 0..200 {
        srv.tick_sleep();
    }
    srv.enter(USA);
    assert!(srv.time < 0.01 && srv.clients[&2].sleeping.is_none(), "l'aube aux USA");
    srv.enter(JAPON);
    assert!((srv.time - 0.5).abs() < 0.01, "le soir au Japon");
    assert!(srv.weather.rain, "la pluie du Japon ne s'en va pas");
    // Mort la-bas, il renait a son futon de la-bas ; l'autre, au Japon.
    for id in [1, 2] {
        srv.clients.get_mut(&id).unwrap().dead = true;
        srv.respawn(id);
    }
    assert_eq!(srv.clients[&2].dim, USA);
    let p = srv.clients[&2].pos;
    assert!((p[0] - 4.5).abs() < 3.0 && (p[2] - 4.5).abs() < 3.0, "{p:?}");
    assert_eq!(srv.clients[&1].dim, JAPON);
}

#[test]
fn naitre_aux_usa_et_y_renaitre() {
    let dossier = |nom: &str| {
        let d = std::env::temp_dir().join(format!("epicube-naitre-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    };
    let d = dossier("usa");
    std::fs::write(d.join(terre::PAYS_DEPART), "usa").unwrap();
    let mut srv = Server::new(7, Some(d.clone()));
    assert_eq!(srv.naissance, USA);
    let (tx, rx) = channel();
    srv.clients.insert(5, Client::new(tx, srv.spawn));
    srv.admit(5, [5; 16], false, "Ana".into(), 8);
    assert_eq!(srv.clients[&5].dim, USA, "un nouveau venu nait aux USA");
    assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Welcome { dim: USA, .. })));
    let p = srv.clients[&5].pos;
    srv.enter(USA);
    assert!(blocks::solid(srv.bloc([p[0].floor() as i32, (p[1] - 0.5).floor() as i32, p[2].floor() as i32]), 0), "les pieds sur terre : {p:?}");
    // Mort sans futon, meme au Japon : on renait aux USA.
    srv.enter(JAPON);
    srv.move_to_dim(5, JAPON, [0.5, 200.0, 0.5]);
    srv.clients.get_mut(&5).unwrap().dead = true;
    srv.respawn(5);
    assert_eq!(srv.clients[&5].dim, USA);
    let _ = std::fs::remove_dir_all(&d);
    // Un monde d'avant les pays : le Japon, pour toujours.
    let d = dossier("vieux");
    std::fs::write(d.join("monde.bin"), b"un monde d'avant").unwrap();
    assert_eq!(pays_de_naissance(Some(&d), 1, true), JAPON);
    assert_eq!(std::fs::read_to_string(d.join(terre::PAYS_DEPART)).unwrap(), "japon");
    let _ = std::fs::remove_dir_all(&d);
    // Un monde neuf : le sort, ecrit, et qui ne change plus.
    let d = dossier("neuf");
    let t = pays_de_naissance(Some(&d), 99, false);
    assert!(terre::nation(t).is_some_and(|n| n.pret));
    assert_eq!(pays_de_naissance(Some(&d), 12345, false), t);
    let _ = std::fs::remove_dir_all(&d);
    // La ligne `pays=` des regles, puis l'option `--pays` du serveur : le pays choisi sort toujours.
    let d = dossier("regles");
    std::fs::write(d.join("regles.txt"), "mode=0\npays = usa\n").unwrap();
    assert_eq!(pays_de_naissance(Some(&d), 99, false), USA);
    let _ = std::fs::remove_dir_all(&d);
    let d = dossier("option");
    assert!(demander_pays(&d, "atlantide").is_err_and(|e| e.contains("usa") && e.contains("japon")));
    assert_eq!(demander_pays(&d, "hasard"), Ok(None));
    assert!(!d.join(terre::PAYS_DEPART).exists());
    assert_eq!(demander_pays(&d, "USA"), Ok(None));
    assert_eq!(pays_de_naissance(Some(&d), 99, false), USA);
    assert!(demander_pays(&d, "japon").is_ok_and(|m| m.is_some_and(|m| m.contains("USA"))), "un monde commence garde son pays");
    assert_eq!(pays_de_naissance(Some(&d), 99, false), USA);
    let _ = std::fs::remove_dir_all(&d);
}

/// Une commande d'operateur mene dans n'importe quel pays, sans portail.
#[test]
fn une_commande_mene_aux_usa() {
    let mut srv = lab();
    srv.rules.cheats = true;
    let _rx = joueur(&mut srv, 1, [0.5, 301.0, 0.5]);
    srv.command(1, "J1", "executer dans usa lancer tp 10 200 10").expect("la commande");
    assert_eq!(srv.clients[&1].dim, USA);
    assert!((srv.clients[&1].pos[0] - 10.0).abs() < 1.0);
    srv.command(1, "J1", "executer dans japon lancer tp 10 301 10").expect("le retour");
    assert_eq!(srv.clients[&1].dim, JAPON);
    assert!(srv.command(1, "J1", "executer dans atlantide lancer tp 0 0 0").is_err_and(|e| e.contains("usa")));
}

/// O7 : le chariot bache et le canoe passent le portail, chargement et passager compris.
#[test]
fn le_chariot_bache_et_le_canoe_passent_charges() {
    for kind in [mk::CHARIOT, mk::CANOE] {
        let (mut srv, _rx) = ouvert();
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 301.0, 0.5];
        srv.tick_portails();
        let milieu = Vec3::new(O[0] as f64 + 1.0, O[1] as f64, O[2] as f64 + 0.5);
        let v = bete(&mut srv, kind, milieu);
        let poule = bete(&mut srv, mk::CHICKEN, milieu);
        mob(&mut srv, v).ride.seats = vec![Seat::Mob(poule)];
        mob(&mut srv, poule).seat = Some(v);
        let mut caisse: Vec<Slot> = vec![None; 54];
        caisse[40] = Some(Stack::new(items::KOBAN, 12));
        if kind == mk::CHARIOT {
            srv.world.cargo.insert(v, caisse.clone());
        }
        srv.tick_portails();
        srv.enter(USA);
        assert_eq!((combien(&srv, v), combien(&srv, poule)), (1, 1));
        assert!(srv.mobs.iter().any(|m| m.id == v), "espece {kind} : de l'autre cote");
        assert_eq!(mob(&mut srv, v).ride.seats, vec![Seat::Mob(poule)]);
        if kind == mk::CHARIOT {
            assert_eq!(srv.world.cargo.get(&v), Some(&caisse));
        }
    }
}

/// F6 : un troisieme pays. On y va du Japon et des USA par deux portails, et de chacun l'on revient au sien ; du Japon,
/// changer de sceau mene ailleurs sans rien casser.
#[test]
fn en_suisse_depuis_le_japon_et_depuis_les_usa() {
    let mut srv = lab();
    let b = ici();
    let passer = |srv: &mut Server, de: &Bout, vers: Terre| {
        srv.enter(de.terre);
        srv.move_to_dim(1, de.terre, dedans(de));
        srv.franchir(1);
        assert_eq!(srv.clients[&1].dim, vers, "{} -> {}", terre::nom(de.terre), terre::nom(vers));
    };
    let _rx = joueur(&mut srv, 1, dedans(&b));
    cadre(&mut srv, &b);
    assert!(sceau(&mut srv, 1, pt::SCEAU_SUISSE, &b));
    assert_eq!(voiles(&srv, &b), vec![Some(SUISSE); 6]);
    passer(&mut srv, &b, SUISSE);
    let du_japon = srv.jumeau(&b, SUISSE).unwrap();

    // Aux USA, plus loin, un autre cadre.
    let a = Bout { terre: USA, o: [2000, 302, 2000], ..b };
    srv.enter(USA);
    for k in a.chunks(3) {
        srv.world.ensure(k);
    }
    cadre(&mut srv, &a);
    srv.move_to_dim(1, USA, dedans(&a));
    assert!(sceau(&mut srv, 1, pt::SCEAU_SUISSE, &a));
    passer(&mut srv, &a, SUISSE);
    let des_usa = srv.jumeau(&a, SUISSE).unwrap();
    assert!(du_japon != des_usa && srv.portails.len() == 2);
    srv.enter(SUISSE);
    assert!(srv.debout(&du_japon, JAPON) && srv.debout(&des_usa, USA));

    // Chacun ramene chez lui, a son portail.
    for (j, chez) in [(du_japon, &b), (des_usa, &a), (du_japon, &b)] {
        passer(&mut srv, &j, chez.terre);
        let p = srv.clients[&1].pos;
        assert!((p[0] - chez.o[0] as f64).abs() < 4.0 && (p[2] - chez.o[2] as f64).abs() < 4.0, "{p:?} pour {:?}", chez.o);
    }
    // Elle a son heure ; ses betes et ses creatures de la nuit sont les siennes.
    srv.enter(JAPON);
    let ici = srv.time;
    srv.enter(SUISSE);
    assert!((srv.time - (ici + 16.0 / 24.0).rem_euclid(1.0)).abs() < 1e-9);
    let v = crate::pays::vivant(SUISSE).unwrap();
    // Ou des betes du Japon (l'okami, le kitsune), qui sont de partout.
    let a_elle = |l: Vec<crate::mobs::amerique::Naissance>| !l.is_empty() && l.iter().all(|n| shared::betes::de(SUISSE).any(|e| e == n.0) || shared::betes::fiche(n.0).is_none());
    let ici = shared::suisse::COLLINES_CULTIVEES;
    assert!(a_elle((v.betes)(ici)) && a_elle((v.monstres)(ici)) && srv.commune().is_some_and(|c| c.main_levee));

    // Un sceau des USA sur le portail du Japon : la paire change, celle des USA avec la Suisse reste.
    srv.enter(JAPON);
    srv.move_to_dim(1, JAPON, dedans(&b));
    assert!(sceau(&mut srv, 1, pt::SCEAU_USA, &b));
    assert_eq!(voiles(&srv, &b), vec![Some(USA); 6]);
    srv.enter(SUISSE);
    assert_eq!(voiles(&srv, &du_japon), vec![None; 6], "l'ancien jumeau s'eteint");
    assert!(srv.debout(&des_usa, USA));
}

/// B4 du plan de la Suisse : les cinq betes de ferme suisses passent ses deux portails, du Japon et des USA, en laisse,
/// et en reviennent.
#[test]
fn les_betes_suisses_passent_les_deux_portails() {
    use shared::suisse::betes::*;
    let cinq = [VACHE_BRUNE, VACHE_TACHETEE, VACHE_D_HERENS, CHEVRE_COL_NOIR, NEZ_NOIR];
    for debut in [JAPON, USA] {
        let mut srv = lab();
        if debut != JAPON {
            srv.enter(debut);
            dalle(&mut srv);
        }
        let b = Bout { terre: debut, ..ici() };
        cadre(&mut srv, &b);
        let _rx = joueur(&mut srv, 1, dedans(&b));
        assert!(sceau(&mut srv, 1, pt::SCEAU_SUISSE, &b));
        let p = Vec3::from(dedans(&b));
        let ids: Vec<u32> = cinq.iter().enumerate().map(|(k, e)| bete(&mut srv, *e, p + Vec3::new(2.0 + k as f64 * 0.4, 0.0, 1.5))).collect();
        for id in &ids {
            mob(&mut srv, *id).leash.to = Some(Tether::Player(1));
        }
        for tour in 0..4 {
            let d = srv.dim;
            srv.franchir(1);
            let vers = if d == debut { SUISSE } else { debut };
            assert_eq!(srv.clients[&1].dim, vers, "depuis {debut}, tour {tour}");
            srv.enter(vers);
            for (id, e) in ids.iter().zip(cinq) {
                assert!(srv.mobs.iter().any(|m| m.id == *id && m.espece() == e), "depuis {debut}, tour {tour} : {} est passee", mk::label(e));
                assert_eq!(combien(&srv, *id), 1);
            }
        }
    }
}

/// Lot S7 du plan de la Terre : le portail d'un pays mene a ce pays sur la Terre, sur son vrai sol, et ramene ; le sceau
/// d'un autre pays, pose la-bas, mene a cet autre pays. Sans la recette, l'essai ne dit rien.
#[test]
fn le_portail_de_la_terre_mene_au_pays_et_ramene() {
    use shared::planete::{globe, source};
    use shared::terre::GLOBE;
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    let b = ici();
    let _rx = joueur(&mut srv, 1, dedans(&b));
    cadre(&mut srv, &b);
    assert!(sceau(&mut srv, 1, pt::SCEAU_TERRE, &b));
    assert_eq!(voiles(&srv, &b), vec![Some(GLOBE); 6]);
    srv.preparer_passage(dedans(&b));
    assert_eq!(srv.dim, JAPON);
    srv.franchir(1);
    assert_eq!(srv.clients[&1].dim, GLOBE);
    let j = srv.portails.jumeau(&b).unwrap();
    srv.enter(GLOBE);
    assert!(srv.debout(&j, JAPON));
    // Au Japon de la Terre, pose sur le vrai sol.
    let (lat, lon) = globe::latlon_de(j.o[0] as f64, j.o[2] as f64);
    let foyer = terre::nation(JAPON).unwrap().foyer;
    assert!((lat - foyer.0).abs() < 0.02 && (lon - foyer.1).abs() < 0.02, "{lat} {lon}");
    let sol = source::source().unwrap().sol(j.case(1, 0, 0)[0], j.case(1, 0, 0)[2]).0;
    assert!((j.o[1] - sol).abs() <= 1 && sol > 400, "le seuil en {}, le sol en {sol}", j.o[1]);
    let p = srv.clients[&1].pos;
    assert!((0..3).all(|k| (p[k] - j.o[k] as f64).abs() < 4.0), "{p:?} pres de {:?}", j.o);
    // Le retour ramene au meme portail.
    srv.franchir(1);
    assert_eq!(srv.clients[&1].dim, JAPON);
    srv.enter(JAPON);
    assert!(srv.debout(&b, GLOBE));
    assert_eq!((srv.portails.len(), srv.portails.jumeau(&j)), (1, Some(b)));
    // Les paires de la Terre se relisent : ses adresses sont grandes.
    let mut relues = Paires::default();
    for l in srv.portails.texte().lines() {
        assert_eq!(l.split_whitespace().count(), 14);
        relues.lier(b, j);
    }
    assert_eq!(relues.texte(), srv.portails.texte());
    // Sur la Terre, le meme cadre s'ouvre vers les USA, et mene chez eux.
    srv.franchir(1);
    srv.enter(GLOBE);
    assert!(sceau(&mut srv, 1, pt::SCEAU_TERRE, &j), "le sceau de la Terre, sur la Terre, ne fait rien");
    assert!(srv.debout(&j, JAPON));
    assert!(sceau(&mut srv, 1, pt::SCEAU_USA, &j));
    srv.clients.get_mut(&1).unwrap().pos = dedans(&j);
    srv.franchir(1);
    assert_eq!(srv.clients[&1].dim, USA);
    let u = srv.portails.jumeau(&j).unwrap();
    srv.enter(USA);
    assert!(srv.debout(&u, GLOBE));
    srv.enter(JAPON);
    assert!(voiles(&srv, &b).iter().all(|v| v.is_none()), "l'ancien jumeau s'est eteint");
    // Des USA vers la Terre : au Grand Canyon, a soixante millions de blocs, bien au-dela de la bordure des pays.
    srv.enter(USA);
    srv.eteindre(&u, GLOBE);
    // Un portail neuf : celui-ci garderait son jumeau.
    srv.portails = Paires::default();
    assert!(sceau(&mut srv, 1, pt::SCEAU_TERRE, &u));
    srv.clients.get_mut(&1).unwrap().pos = dedans(&u);
    srv.franchir(1);
    assert_eq!(srv.clients[&1].dim, GLOBE);
    let c = srv.portails.jumeau(&u).unwrap();
    let (lat, lon) = globe::latlon_de(c.o[0] as f64, c.o[2] as f64);
    let foyer = terre::nation(USA).unwrap().foyer;
    assert!((lat - foyer.0).abs() < 0.2 && (lon - foyer.1).abs() < 0.2, "{lat} {lon}");
    assert!(c.o[0] as f64 > shared::WORLD_BORDER);
}

/// En survie, on vit partout sur la Terre : au-dela de la bordure des pays, et bien plus bas que leur vide.
#[test]
fn la_terre_ne_tue_pas() {
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    let _rx = joueur(&mut srv, 1, dedans(&ici()));
    // Les naissances permises : des betes viennent, jamais un monstre.
    (srv.spawning, srv.time) = (true, 0.75);
    let c = srv.clients.get_mut(&1).unwrap();
    (c.mode, c.ready) = (shared::rules::SURVIVAL, true);
    for (nom, lat, lon) in [("le Cervin", 45.9763, 7.7086), ("la mer Morte", 31.5000, 35.4300), ("la vallee de la Mort", 36.2300, -116.8300), ("Tokyo", 35.6900, 139.7500), ("le Dome C", -75.1000, 123.3500)] {
        srv.sur_terre(1, lat, lon, None).unwrap();
        for _ in 0..60 {
            srv.tick();
        }
        let c = &srv.clients[&1];
        assert_eq!(c.dim, terre::GLOBE);
        assert!(srv.mobs.iter().all(|m| m.dead || !shared::mobs::hostile(m.kind)), "{nom} : la Terre n'a pas de monstres");
        assert!(!c.dead && c.hp >= 19.0, "{nom} : {} points, cause {:?}", c.hp, c.pos);
        srv.clients.get_mut(&1).unwrap().hp = 20.0;
    }
}

/// J1 : chaque region se peuple de ses betes, au sol et dans l'eau, et les betes de passage s'en vont avec le joueur.
#[test]
fn chaque_region_de_la_terre_se_peuple() {
    use shared::planete::{faune as f, milieu, source};
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    let _rx = joueur(&mut srv, 1, dedans(&ici()));
    srv.spawning = true;
    let c = srv.clients.get_mut(&1).unwrap();
    (c.mode, c.ready) = (shared::rules::CREATIVE, true);
    for (nom, lat, lon) in [("le Serengeti", -2.33, 34.83), ("Kyoto", 35.12, 135.78), ("les Grandes Plaines", 41.6, -101.5), ("Zermatt", 46.02, 7.75), ("l'Outback", -25.3, 131.0), ("l'Amazonie", -3.2, -60.3)] {
        srv.sur_terre(1, lat, lon, None).unwrap();
        for _ in 0..40 {
            srv.tick();
        }
        // Les alentours, charges d'un coup : sinon il faudrait attendre l'envoi des cubes.
        let p = srv.clients[&1].pos.map(|v| v.floor() as i32);
        for (dx, dz) in (-7..=7).flat_map(|a| (-7..=7).map(move |b| (a, b))) {
            let (x, z) = (p[0] + dx * 16, p[2] + dz * 16);
            let sol = source::source().unwrap().sol(x, z).0;
            for dy in -1..=1 {
                srv.world.charger_cube([x >> 4, (sol >> 4) + dy, z >> 4]);
            }
        }
        for _ in 0..500 {
            srv.tick += 1;
            srv.naissances_de_la_terre();
        }
        let mil = source::milieu_de(p[0], p[2]);
        let r = milieu::region(lat, lon);
        let mut n: std::collections::BTreeMap<String, usize> = Default::default();
        for m in srv.mobs.iter().filter(|m| !m.dead) {
            *n.entry(shared::mobs::label(m.espece())).or_default() += 1;
            assert!(f::y_vit(m.espece(), r), "{nom} : {} n'est pas d'ici", shared::mobs::label(m.espece()));
            assert!((m.pos - glam::DVec3::from(srv.clients[&1].pos)).length() < 250.0, "{nom} : les betes de l'autre bout du monde sont parties");
        }
        println!("{nom} (milieu {mil}) : {n:?}");
        let sol = srv.mobs.iter().filter(|m| !m.dead && f::betes_de(mil, lat, lon, p[1]).iter().any(|b| b.0 == m.espece())).count();
        assert!(sol >= 4, "{nom} : {n:?}");
    }
    // Rien de tout cela ne s'enregistre, sauf ce qu'un joueur a garde.
    assert!(srv.mob_saves().iter().all(|m| m.kind != f::CAPYBARA));
}

/// J4 : cent naissances au hasard, toutes sur la terre ferme, basses, et loin des poles ; chacun la sienne, toujours la meme.
#[test]
fn cent_naissances_sur_la_terre_ferme() {
    if !crate::planete::prete() {
        return;
    }
    let s = shared::planete::source::source().unwrap();
    let mut srv = lab();
    srv.naissance = shared::terre::GLOBE;
    let mut lieux = Vec::new();
    for k in 0..100 {
        let p = srv.berceau(&format!("joueur{k}")).unwrap();
        let (la, lo) = shared::planete::globe::latlon_de(p[0], p[2]);
        let (y, eau) = s.sol(p[0].floor() as i32, p[2].floor() as i32);
        assert!(!eau && (-55.5..60.5).contains(&la) && (0..1500).contains(&y) && (p[1] - y as f64).abs() < 0.1, "{la} {lo} : {y} m, eau {eau}");
        lieux.push((la, lo));
    }
    assert_eq!(srv.berceau("joueur7"), srv.berceau("joueur7"));
    // Reparties sur plusieurs continents.
    let nord_ouest = lieux.iter().filter(|l| l.1 < -30.0).count();
    let sud = lieux.iter().filter(|l| l.0 < 0.0).count();
    assert!((5..80).contains(&nord_ouest) && sud >= 5, "{nord_ouest} en Amerique, {sud} au sud");
}

/// J4 : le lieu choisi sur la carte devient celui ou l'on nait et renait ; en pleine mer, la carte reste ouverte ; sans
/// carte ouverte, rien ne bouge.
#[test]
fn choisir_son_lieu_sur_la_carte() {
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    srv.naissance = shared::terre::GLOBE;
    let rx = joueur(&mut srv, 1, dedans(&ici()));
    srv.clients.get_mut(&1).unwrap().ready = true;
    let avant = srv.clients[&1].pos;
    srv.choisir_le_lieu(1, Some([46.2, 6.15]));
    assert_eq!(srv.clients[&1].pos, avant, "la carte n'est pas ouverte");
    srv.clients.get_mut(&1).unwrap().carte = crate::planete::Choix::Naissance;
    srv.choisir_le_lieu(1, Some([30.0, -40.0]));
    assert_eq!(srv.clients[&1].pos, avant, "en plein Atlantique");
    assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::CarteDuMonde { .. })), "la carte revient");
    srv.choisir_le_lieu(1, Some([46.45, 6.6]));
    let p = srv.clients[&1].pos;
    let (la, lo) = shared::planete::globe::latlon_de(p[0], p[2]);
    assert!((la - 46.45).abs() < 0.3 && (lo - 6.6).abs() < 0.4, "au bord du Leman : {la} {lo}");
    assert!(!shared::planete::source::source().unwrap().sol(p[0].floor() as i32, p[2].floor() as i32).1, "au sec");
    let (q, d) = srv.respawn_point(1);
    assert!(d == shared::terre::GLOBE && (q[0] - p[0]).abs() < 8.0 && (q[2] - p[2]).abs() < 8.0, "il y renait");
}

/// J3 : une carte faite au Cervin porte ses coordonnees, et se dessine.
#[test]
fn une_carte_faite_au_cervin_porte_ses_coordonnees() {
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    let rx = joueur(&mut srv, 1, dedans(&ici()));
    let c = srv.clients.get_mut(&1).unwrap();
    (c.mode, c.ready) = (shared::rules::CREATIVE, true);
    srv.sur_terre(1, 45.9763, 7.6586, None).unwrap();
    let c = srv.clients.get_mut(&1).unwrap();
    c.inv[c.sel] = Some(shared::items::Stack::new(shared::items::EZU_SHIRO, 1));
    for _ in 0..30 {
        srv.tick();
    }
    srv.enter(shared::terre::GLOBE);
    let p = srv.clients[&1].pos.map(|v| v.floor() as i32);
    for (dx, dz) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))) {
        let sol = shared::planete::source::source().unwrap().sol(p[0] + dx * 16, p[2] + dz * 16).0;
        for dy in -3..=3 {
            srv.world.charger_cube([(p[0] >> 4) + dx, (sol >> 4) + dy, (p[2] >> 4) + dz]);
        }
    }
    assert!(srv.ezu_use(1));
    let c = srv.clients.get_mut(&1).unwrap();
    let dessine = c.inv.iter().flatten().find(|s| s.id == shared::items::EZU).copied().expect("la carte dans le sac");
    c.inv[c.sel] = Some(dessine);
    rx.try_iter().count();
    for _ in 0..40 {
        srv.tick();
    }
    let lieu = rx.try_iter().find_map(|m| if let ServerMsg::Ezu { lieu, .. } = m { lieu } else { None }).expect("la carte part");
    assert!((lieu[0] - 45.9763).abs() < 0.001 && (lieu[1] - 7.6586).abs() < 0.0015, "{lieu:?}");
    let m = &srv.maps.all[&(dessine.art as u32)].data;
    let vus = m.px.iter().filter(|p| **p != 0).count();
    assert!(vus > 4000, "{vus} points");
}

/// I4 : au centre de la Terre, un objet lache flotte ; au bord du noyau, il tombe un peu plus vite qu'en surface. Et la
/// chaleur y tue vite qui n'est pas en mode creatif (decision 13).
#[test]
fn au_centre_de_la_terre_on_flotte() {
    use shared::planete::globe;
    if !crate::planete::prete() {
        return;
    }
    let mut srv = lab();
    let _rx = joueur(&mut srv, 1, dedans(&ici()));
    srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
    srv.sur_terre(1, 46.3, 8.0, Some(-6_371_000.0)).unwrap();
    srv.enter(terre::GLOBE);
    let c = globe::CENTRE;
    let chute = |srv: &mut Server, p: [i32; 3]| {
        for i in 0..7 * 7 * 14 {
            let q = [p[0] + i % 7 - 3, p[1] + i / 49 - 12, p[2] + i / 7 % 7 - 3];
            srv.world.charger_cube(crate::cubes::cle_de(q));
            srv.world.set(q, AIR, 0);
        }
        srv.drops.clear();
        srv.spawn_drop(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5), Vec3::ZERO, Stack::new(STONE as shared::items::Id, 1), 100.0);
        for _ in 0..12 {
            srv.enter(terre::GLOBE);
            srv.tick_drops();
            srv.planete_tick();
        }
        p[1] as f64 + 0.5 - srv.drops[0].pos.y
    };
    let (x, z) = globe::colonne_de(46.3, 8.0);
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    let centre = chute(&mut srv, [c[0], c[1] + 10, c[2]]);
    let noyau = chute(&mut srv, [x, -2_890_900, z]);
    let croute = chute(&mut srv, [x, -20_000, z]);
    assert!(centre.abs() < 0.8, "au centre : {centre}");
    assert!(noyau > croute * 1.03 && croute > 3.0, "au bord du noyau {noyau}, dans la croute {croute}");
    // La chaleur.
    srv.sur_terre(1, 46.3, 8.0, Some(-20_000.0)).unwrap();
    assert!(srv.chaleur().is_empty(), "rien en mode creatif");
    srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
    assert!(srv.chaleur()[&1] > 4.0);
    srv.sur_terre(1, 46.3, 8.0, Some(-1_000.0)).unwrap();
    assert!(srv.chaleur().is_empty(), "rien a mille metres");
}
