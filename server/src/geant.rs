//! L'essai geant (L11) : un pays factice de cent mille blocs, cent mille objets, cent mille recettes, dix mille
//! creatures et mille mondes. Il se charge, se joue, s'enregistre et se relit. Le contenu d'une partie vaut pour tout
//! le programme : l'essai se lance donc dans un programme a lui, pour ne pas gener les autres.
use super::*;
use shared::blocks::B;
use shared::mods::{BlockDef, Content, ItemDef, MobDef, RecipeDef};
use shared::registre::{BLOCS_END, PAYS};
use shared::terre::{TerreDef, LIBRES};

const BLOCS: u32 = 100_000;
const OBJETS: u32 = 100_000;
const CREATURES: u32 = 10_000;
const MONDES: u32 = 1_000;
/// Deux numeros hors de la suite : le million de blocs, et la creature cent mille.
const MILLION: B = 1_000_000;
const CENT_MILLE: u32 = 100_000;

fn contenu() -> Content {
    let bloc = |id: B| BlockDef { id, key: format!("geant:bloc_{id}"), name: format!("Bloc geant {id}"), tiles: [id; 3], hardness: 1.0, light: 0, tool: 0, clear: false, drop: 0, shape: 0 };
    let bete = |id: u32| MobDef { id, key: format!("geant:bete_{id}"), name: format!("Bête géante {id}"), base: shared::mobs::COW, hp: 25.0, scale: 1.0, color: [255; 3], ..Default::default() };
    let objet = |k: u32| BLOCS_END + k;
    // Chaque recette a son dessin a elle : deux objets du pays cote a cote.
    let recette = |k: u32| RecipeDef { w: 2, h: 1, cells: vec![objet(k), objet((k * 7 + 1) % OBJETS)], out: PAYS + k % BLOCS, n: 1 };
    Content {
        blocks: (0..BLOCS).map(|k| bloc(PAYS + k)).chain([bloc(MILLION)]).collect(),
        items: (0..OBJETS).map(|k| ItemDef { id: objet(k), key: format!("geant:objet_{k}"), name: format!("Objet geant {k}"), tile: 1 << 24 | k, stack: 64, ..Default::default() }).collect(),
        mobs: (0..CREATURES).map(|k| bete(PAYS + k)).chain([bete(CENT_MILLE)]).collect(),
        recipes: (0..OBJETS).map(recette).collect(),
        terres: (0..MONDES).map(|k| TerreDef { id: LIBRES + k, key: format!("geant:monde_{k}"), name: format!("Monde {k}"), couches: vec![(shared::blocks::BEDROCK, 1), (PAYS + k, 10)], ..Default::default() }).collect(),
        ..Default::default()
    }
}

/// Le meilleur temps de dix essais : celui que la machine n'a pas derange.
fn temps(mut f: impl FnMut()) -> f64 {
    (0..10).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min)
}

fn joueur(srv: &mut Server) {
    let (tx, rx) = mpsc::channel();
    // Personne n'ecoute : les messages s'en vont.
    std::mem::forget(rx);
    let mut c = Client::new(tx, [8.5, 201.0, 8.5]);
    (c.name, c.ready, c.mode) = ("Geant".into(), true, shared::rules::CREATIVE);
    srv.clients.insert(1, c);
}

#[test]
fn cent_mille_blocs_et_mille_mondes() {
    let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", "--nocapture", "geant::seul"]).output().unwrap();
    let texte = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    println!("{texte}");
    assert!(out.status.success() && texte.contains("1 passed"), "{texte}");
}

#[test]
#[ignore = "lance par cent_mille_blocs_et_mille_mondes, dans son propre programme"]
fn seul() {
    let dir = std::env::temp_dir().join(format!("epicube-geant-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let t = Instant::now();
    shared::mods::set_content(contenu());
    println!("contenu charge en {:.0} ms", t.elapsed().as_secs_f64() * 1e3);

    let objet = |k: u32| Stack::new(BLOCS_END + k, 64);
    let (premier, dernier) = (PAYS, PAYS + BLOCS - 1);
    let pose = [([8, 200, 8], MILLION, 3u8), ([9, 200, 8], premier, 0), ([10, 200, 8], dernier, 7)];
    let autre = LIBRES + 500;
    {
        let mut srv = Server::new(7, Some(dir.clone()));
        joueur(&mut srv);
        srv.world.ensure((0, 0));
        for (p, b, m) in pose {
            srv.world.set(p, b, m);
        }
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(objet(99_999));
        srv.spawn_skin(shared::mobs::COW, CENT_MILLE, Vec3::new(8.5, 201.0, 8.5), 0.0, 25.0);
        // Mille mondes declares ; un seul visite, un seul de plus en memoire.
        assert_eq!(shared::terre::toutes().len(), shared::terre::NATIONS.len() + 2 + MONDES as usize, "les pays, Yomi, Takamagahara, et les mille");
        let avant = srv.opened().len();
        srv.travel(1, autre);
        assert_eq!((srv.clients[&1].dim, srv.opened().len()), (autre, avant + 1));
        assert_eq!(srv.world.get([0, 5, 0]).map(|c| c.0), Some(PAYS + 500), "le monde a ses couches");
        srv.world.set([3, 50, 3], MILLION, 1);
        assert_eq!(srv.clients[&1].inv[0], Some(objet(99_999)), "on voyage avec ce que l'on porte");
        srv.travel(1, JAPON);
        for _ in 0..EMPTY_TICKS * 3 {
            srv.tick();
        }
        assert!(!srv.opened().contains(&autre), "un monde vide se referme : {:?}", srv.opened());
        srv.save_all();
    }
    {
        let mut srv = Server::new(7, Some(dir.clone()));
        srv.world.ensure((0, 0));
        srv.tick();
        for (p, b, m) in pose {
            assert_eq!(srv.world.get(p), Some((b, m)));
        }
        let bete = srv.mobs.iter().find(|m| m.skin == CENT_MILLE).expect("la creature cent mille est revenue");
        assert_eq!((bete.kind, shared::mods::with_mob(bete.skin, |d| d.name.clone())), (shared::mobs::COW, Some("Bête géante 100000".into())));
        srv.enter(autre);
        srv.world.ensure((0, 0));
        assert_eq!(srv.world.get([3, 50, 3]), Some((MILLION, 1)));
    }

    // Ce qui se demande pendant l'image tient dans l'image (16 ms a soixante images par seconde).
    let k = 77_777;
    let mut grille = vec![None; 9];
    (grille[4], grille[5]) = (Some(objet(k)), Some(objet((k * 7 + 1) % OBJETS)));
    assert_eq!(shared::craft::result(&grille).map(|s| s.id), Some(PAYS + k));
    assert_eq!(shared::commands::item_from("objet_geant_77777"), Some(BLOCS_END + k));
    // Les longues listes se cherchent hors de l'image (`client/src/fond.rs`) : la reponse doit seulement venir vite, la
    // premiere (qui range le catalogue) comme la pire (tout repond).
    for mots in ["geant 4242", "geant 4242", "geant", "g"] {
        let t = Instant::now();
        let n = shared::creatif::catalogue().cherche(&shared::creatif::mots(mots)).len();
        println!("recherche « {mots} » : {n} objets en {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
        assert!(n > 10 && t.elapsed().as_secs() < 5);
    }
    let t = Instant::now();
    assert!(shared::commands::suggest("/donner objet_geant_7777", &[], true).len() > 10);
    println!("mots proposes au chat en {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    assert!(t.elapsed().as_secs() < 5);
    let mesures = [
        ("recette de la grille", temps(|| { std::hint::black_box(shared::craft::result(&grille)); })),
        ("objet par son mot", temps(|| { std::hint::black_box(shared::commands::item_from("objet_geant_77777")); })),
        ("recettes qu'un objet apprend", temps(|| { std::hint::black_box(shared::craft::avec(BLOCS_END + k)); })),
    ];
    for (quoi, ms) in mesures {
        println!("{quoi} : {ms:.3} ms");
        assert!(ms < 16.0, "{quoi} : {ms:.1} ms");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
