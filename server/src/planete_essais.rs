//! Les essais de la Terre en jeu. Ils lisent la vraie recette : sans elle (une autre machine), ils ne disent rien.
use super::*;
use shared::terre::GLOBE;

fn monde(dir: Option<PathBuf>) -> Option<World> {
    prete().then(|| World::open(7, dir, GLOBE))
}

/// Les points de controle, dans les blocs : le dessus de la colonne est a l'altitude connue.
#[test]
fn les_sommets_sont_a_leur_altitude_en_blocs() {
    let Some(mut w) = monde(None) else { return };
    // (nom, latitude, longitude, altitude, a tant de metres pres)
    for (nom, lat, lon, alt, tol) in [
        ("Cervin", 45.9763, 7.6586, 4478, 3),
        ("Mont Blanc", 45.8326, 6.8652, 4806, 6),
        ("Everest", 27.9881, 86.9250, 8849, 3),
        ("Fuji", 35.3606, 138.7274, 3776, 6),
        ("le lac Leman", 46.4500, 6.6000, 372, 2),
        ("la mer Morte", 31.5000, 35.4800, -435, 12),
        ("le Pacifique", 0.0, -140.0, 0, 0),
    ] {
        let (x, z) = globe::colonne_de(lat, lon);
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        // Une cime : le plus haut a deux cents metres autour (sa place connue l'est a une seconde d'arc pres).
        let cime = alt > 1000;
        let r = if cime { 200 } else { 0 };
        let s = source::source().unwrap();
        let (haut, x, z) = (-r..=r).flat_map(|i| (-r..=r).map(move |j| (x + i, z + j))).map(|(x, z)| (s.sol(x, z).0, x, z)).max().unwrap();
        assert_eq!(haut, w.toit(x >> 4, z >> 4)[((z & 15) * 16 + (x & 15)) as usize] + 1, "{nom}");
        assert!((haut - alt).abs() <= tol, "{nom} : {haut} pour {alt}");
        // Le bloc du dessus est la ; au-dessus, de l'air.
        w.charger_cube(crate::cubes::cle_de([x, haut - 1, z]));
        w.charger_cube(crate::cubes::cle_de([x, haut, z]));
        assert_ne!(w.get([x, haut - 1, z]).unwrap().0, AIR, "{nom}");
        assert_eq!(w.get([x, haut, z]).unwrap().0, AIR, "{nom}");
    }
}

/// Un bloc pose de part et d'autre d'une arete se lit sur les deux faces, et se retrouve apres une sauvegarde.
#[test]
fn un_bloc_pose_passe_l_arete() {
    if !prete() {
        return;
    }
    // Dans le dossier de construction du depot, sur le meme disque que lui.
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essais/terre-arete-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let mut w = monde(Some(d.clone())).unwrap();
    // Juste au-dela du bord droit de la premiere face, a une hauteur ou il n'y a que de l'air.
    let ailleurs = (0..64).map(|i| [globe::COTE + 40, 9100, 3_000_000 + i]).find(|p| globe::bloc(*p).is_some_and(|q| globe::reflets(q).contains(p))).unwrap();
    let vrai = globe::bloc(ailleurs).unwrap();
    assert_ne!(vrai, ailleurs);
    w.charger_cube(crate::cubes::cle_de(ailleurs));
    assert!(w.set(ailleurs, blocks::STONE, 0));
    assert_eq!(w.get(ailleurs).unwrap().0, blocks::STONE);
    assert_eq!(w.get(vrai).unwrap().0, blocks::STONE);
    // Casse depuis l'autre face, puis repose.
    assert!(w.set(vrai, AIR, 0));
    assert_eq!(w.get(ailleurs).unwrap().0, AIR);
    assert!(w.set(vrai, blocks::DIRT, 0));
    w.sauver_cubes();
    drop(w);
    let mut w = monde(Some(d.clone())).unwrap();
    w.charger_cube(crate::cubes::cle_de(ailleurs));
    assert_eq!(w.get(ailleurs).unwrap().0, blocks::DIRT, "la copie montre ce qui est sauve sur l'autre face");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn les_coordonnees_gps_se_lisent() {
    assert_eq!(lire_gps("45.9763,", "7.6586"), Some((45.9763, 7.6586)));
    assert_eq!(lire_gps("-33.85", "151.21"), Some((-33.85, 151.21)));
    assert_eq!(lire_gps("95", "7"), None);
    assert_eq!(lire_gps("~", "7"), None);
}

/// Le meme nombre donne le meme endroit, et cet endroit est une terre seche, ni polaire ni en haute montagne.
#[test]
fn on_nait_en_terre_temperee() {
    if !prete() {
        return;
    }
    let s = source::source().unwrap();
    for n in 0..40 {
        let (lat, lon) = s.naissance(n);
        assert_eq!((lat, lon), s.naissance(n));
        let (x, z) = globe::colonne_de(lat, lon);
        let (y, eau) = s.sol(x.floor() as i32, z.floor() as i32);
        assert!(!eau && (1..1000).contains(&y) && (-55.0..60.0).contains(&lat), "{} : {y}", globe::ecrit(lat, lon));
    }
}

/// L'empreinte de mille cubes, a comparer d'un systeme a l'autre, et le temps d'un cube (`--ignored --nocapture`).
#[test]
#[ignore]
fn empreinte_et_temps() {
    assert!(prete(), "il faut la recette");
    let t = editions::Locale::ouvrir(std::path::Path::new(&std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into())), HORIZON.into()).unwrap();
    // Celles du Mac, avec la recette v1. Un autre systeme, ou une regle changee par megarde, en donnerait une autre : une partie d'avant
    // (regles 1, 5) retrouve son terrain au bloc pres.
    let mut faux = Vec::new();
    for (regles, attendue) in [(1, 0x0f81_c5d2_bf65_11a4u64), (5, 0x7acd_3dbe_bdbf_ac5a), (editions::REGLES, 0x9189_ac53_b278_9c9b)] {
        let s = t.service(&editions::Editions::neuve(editions::Version { recette: 1, regles })).unwrap();
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut temps = std::time::Duration::ZERO;
        let mut dits = String::new();
        for n in 0..1000u64 {
            let hz = |k: i32| shared::util::hash(n as i32, k, 3, 99) as f64 / u32::MAX as f64;
            let (x, z) = globe::colonne_de(hz(0) * 170.0 - 85.0, hz(1) * 360.0 - 180.0);
            let (x, z) = (x.floor() as i32, z.floor() as i32);
            let y = s.sol(x, z).0;
            let t = std::time::Instant::now();
            let c = s.cube(x >> 4, y.div_euclid(16) - (n % 2) as i32, z >> 4);
            temps += t.elapsed();
            for b in shared::cube::emballer(&c) {
                h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
            }
            for t in s.toit(x >> 4, z >> 4) {
                h = (h ^ t as u32 as u64).wrapping_mul(0x0100_0000_01b3);
            }
            let g = globe::latlon_de(x as f64 + 0.5, z as f64 + 0.5);
            dits += &format!("{n} {:.5} {:.5} {y} {h:016x}\n", g.0, g.1);
        }
        // (`EPICUBE_DIRE=dossier` : l'empreinte apres chaque cube, pour trouver lequel a change.)
        if let Ok(d) = std::env::var("EPICUBE_DIRE") {
            std::fs::write(std::path::Path::new(&d).join(format!("cubes-{regles}.txt")), dits).unwrap();
        }
        println!("regles {regles} : empreinte {h:016x} ; un cube : {:.3} ms, tuiles en memoire", temps.as_secs_f64());
        if h != attendue {
            faux.push(regles);
        }
    }
    assert!(faux.is_empty(), "le terrain des regles {faux:?} a change");
}

/// Le terrain ne se calcule qu'avec des operations exactes d'un systeme a l'autre : les fonctions (sinus, racine
/// cubique...) viennent de `libm`, jamais du systeme, dont chacun arrondit a sa facon.
#[test]
fn le_terrain_ne_prend_aucune_fonction_du_systeme() {
    let fichiers = [
        ("terrain", include_str!("../../outils/planete-recette/src/terrain.rs")),
        ("lecture", include_str!("../../outils/planete-recette/src/lecture.rs")),
        ("rivieres", include_str!("../../outils/planete-recette/src/rivieres.rs")),
        ("lib", include_str!("../../outils/planete-recette/src/lib.rs")),
        ("globe", include_str!("../../shared/src/planete/globe.rs")),
        ("horizon", include_str!("../../shared/src/planete/horizon.rs")),
        ("milieu", include_str!("../../shared/src/planete/milieu.rs")),
        ("contrees", include_str!("../../shared/src/planete/contrees.rs")),
        ("cours", include_str!("../../outils/planete-recette/src/cours.rs")),
        ("lits", include_str!("../../outils/planete-recette/src/lits.rs")),
        ("planete", include_str!("planete.rs")),
        ("planete_vie", include_str!("planete_vie.rs")),
        ("planete_bourgs", include_str!("planete_bourgs.rs")),
        ("lieux", include_str!("../../shared/src/planete/lieux.rs")),
        ("bourgs", include_str!("../../shared/src/planete/bourgs.rs")),
    ];
    for (nom, texte) in fichiers {
        let jeu = texte.split("#[cfg(test)]").next().unwrap();
        for f in ["sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "exp2", "ln", "log2", "log10", "powf", "powi", "cbrt", "hypot"] {
            assert!(!jeu.contains(&format!(".{f}(")), "{nom} : `.{f}()` vient du systeme, prendre `libm::{f}`");
        }
    }
}

/// Ce qu'on trouve sous un carre de 5 x 5 chunks, de `bas` a `haut` metres sous et sur le sol : chaque bloc et son nombre.
fn compter(lat: f64, lon: f64, bas: i32, haut: i32) -> HashMap<shared::blocks::B, usize> {
    let s = source::source().unwrap();
    let (x, z) = globe::colonne_de(lat, lon);
    let (cx, cz) = (x.floor() as i32 >> 4, z.floor() as i32 >> 4);
    let y = s.sol(x.floor() as i32, z.floor() as i32).0;
    let mut n = HashMap::new();
    for (i, j) in (0..25).map(|k| (cx + k % 5, cz + k / 5)) {
        for cy in (y - bas).div_euclid(16)..=(y + haut).div_euclid(16) {
            let c = s.cube(i, cy, j);
            for k in 0..4096 {
                *n.entry(c.get(k & 15, k >> 8, k >> 4 & 15).0).or_default() += 1;
            }
        }
    }
    n
}

/// Les gisements celebres sont dans les blocs, la ou ils sont en vrai ; et pas sous Paris.
#[test]
fn les_vrais_gisements_sont_sous_les_pieds() {
    if !prete() {
        return;
    }
    use shared::apport as ap;
    use shared::blocks::*;
    let peridotite = shared::ishi::block(shared::ishi::PERIDOTITE);
    let mut faux = Vec::new();
    for (nom, lat, lon, bas, b, moins) in [
        ("Kimberley, son tuyau", -28.74, 24.76, 200, peridotite, 20_000),
        ("Kimberley, ses diamants", -28.74, 24.76, 200, DIAMOND_ORE, 50),
        ("Chuquicamata", -22.29, -68.9, 300, COPPER_ORE, 2_000),
        ("Bayan Obo", 41.8, 109.97, 200, ap::MINERAI_TERRES_RARES, 300),
        ("Muzo", 5.53, -74.1, 200, ap::GANGUE_EMERAUDE, 30),
        ("Mogok", 22.92, 96.5, 60, ap::GANGUE_RUBIS, 10),
        ("Coober Pedy", -29.01, 134.75, 200, ap::GANGUE_OPALE, 30),
    ] {
        let n = compter(lat, lon, bas, 0).get(&b).copied().unwrap_or(0);
        println!("{nom} : {n}");
        if n < moins {
            faux.push(format!("{nom} : {n} blocs, il en faut {moins}"));
        }
    }
    let paris = compter(48.857, 2.352, 200, 0);
    for b in [peridotite, ap::MINERAI_TERRES_RARES, ap::GANGUE_EMERAUDE, ap::GANGUE_RUBIS, ap::GANGUE_OPALE] {
        if let Some(n) = paris.get(&b) {
            faux.push(format!("Paris a {n} blocs de {}", shared::items::name(b)));
        }
    }
    assert!(faux.is_empty(), "{}", faux.join("\n"));
}

/// A La Brea, le petrole affleure dans sa croute de bitume ; le Pitch Lake est noir, et rien n'y pousse. Une partie d'avant n'en sait rien.
#[test]
fn le_petrole_affleure_ou_il_affleure() {
    if !prete() {
        return;
    }
    use shared::apport as ap;
    let t = editions::Locale::ouvrir(std::path::Path::new(&std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into())), HORIZON.into()).unwrap();
    for (regles, sait) in [(5, false), (editions::REGLES, true)] {
        let s = t.service(&editions::Editions::neuve(editions::Version { recette: 1, regles })).unwrap();
        for (nom, lat, lon, b) in [("La Brea", 34.0628, -118.356, ap::SUINTEMENT), ("le Pitch Lake", 10.2325, -61.6281, ap::ROCHE_ASPHALTE), ("Guanoco", 10.1967, -62.8706, ap::ROCHE_ASPHALTE)] {
            let (x, z) = globe::colonne_de(lat, lon);
            let (x, z) = (x.floor() as i32, z.floor() as i32);
            let y = s.sol(x, z).0;
            let lire = |y: i32| s.cube(x >> 4, y >> 4, z >> 4).get((x & 15) as usize, (y & 15) as usize, (z & 15) as usize).0;
            let dessus = [0, 1].map(|k| lire(y + k));
            println!("regles {regles}, {nom} : {} sous {:?}", shared::items::name(lire(y - 1)), dessus.map(shared::items::name));
            assert_eq!(lire(y - 1) == b && lire(y - 2) == b, sait, "{nom}, regles {regles}");
            assert!(!sait || dessus == [AIR; 2], "{nom} : {dessus:?}");
        }
    }
}

/// V6 et V7 : la bonne roche sous le Jura et sous l'Islande, et les arbres du pays ou l'on est.
#[test]
fn chaque_pays_a_ses_roches_et_ses_arbres() {
    if !prete() {
        return;
    }
    use shared::woods::{self as w, log};
    let part = |n: &HashMap<shared::blocks::B, usize>, b: &[shared::blocks::B]| b.iter().map(|b| n.get(b).copied().unwrap_or(0)).sum::<usize>();
    let calcaires = [shared::ishi::CALCAIRE, shared::ishi::CALCAIRE_JAUNE].map(shared::ishi::block);
    let jura = compter(46.9, 6.7, 200, 0);
    let islande = compter(64.3, -20.2, 200, 0);
    let roches = |n: &HashMap<shared::blocks::B, usize>| n.values().sum::<usize>() - part(n, &[AIR]);
    assert!(part(&jura, &calcaires) * 10 > roches(&jura) * 7, "le Jura : {jura:?}");
    assert!(part(&islande, &[blocks::BASALT]) * 10 > roches(&islande) * 7, "l'Islande : {islande:?}");
    for (nom, lat, lon, siens, jamais) in [
        ("Amazonie", -3.1, -60.05, vec![w::KUSU, w::FROMAGER], vec![w::EPICEA, w::MELEZE, w::ACACIA]),
        ("Siberie", 62.0, 100.0, vec![w::MELEZE], vec![w::KUSU, w::PALMIER, w::ACACIA, w::CHENE_BLANC]),
        ("Foret Noire", 48.55, 8.22, vec![w::EPICEA, w::SAPIN_BLANC], vec![w::KUSU, w::PALMIER, w::SUGI, w::DOUGLAS]),
        ("Serengeti", -2.33, 34.83, vec![w::ACACIA], vec![w::EPICEA, w::HETRE, w::EUCALYPTUS]),
        ("Olympic", 47.86, -123.9, vec![w::DOUGLAS], vec![w::PALMIER, w::KUSU, w::ACACIA]),
    ] {
        let n = compter(lat, lon, 4, 60);
        let troncs = |v: &[w::Essence]| v.iter().map(|e| part(&n, &[log(*e)])).sum::<usize>();
        assert!(troncs(&siens) > 20, "{nom} : {} troncs", troncs(&siens));
        assert_eq!(troncs(&jamais), 0, "{nom}");
    }
}

/// La vie sous l'eau : des coraux dans les mers chaudes, pas le long des cotes froides ; du varech en Californie.
#[test]
fn les_recifs_et_le_varech() {
    if !prete() {
        return;
    }
    use shared::sango::{block, Form};
    let (mut coraux, mut froids) = (Vec::new(), 0);
    let compte = |lat: f64, lon: f64| {
        let n = compter(lat, lon, 4, 30);
        [Form::Block, Form::Plant, Form::Fan].iter().flat_map(|f| (0..5).map(|c| block(*f, c, false))).map(|b| n.get(&b).copied().unwrap_or(0)).sum::<usize>()
    };
    for (lat, lon) in [(-16.40, 145.80), (-16.38, 145.57), (24.7, -80.95)] {
        coraux.push(compte(lat, lon));
    }
    for (lat, lon) in [(-13.83, -76.26), (-12.07, -77.17)] {
        froids += compte(lat, lon);
    }
    println!("coraux : {coraux:?} ; cotes froides : {froids}");
    assert!(coraux.iter().all(|n| *n > 100), "{coraux:?}");
    assert_eq!(froids, 0);
    let varech: usize = [(36.60, -121.97), (36.62, -121.90), (34.0, -118.82)]
        .iter()
        .map(|p| {
            let s = source::source().unwrap();
            let (x, z) = globe::colonne_de(p.0, p.1);
            let (cx, cz) = (x.floor() as i32 >> 4, z.floor() as i32 >> 4);
            (0..25).flat_map(|k| (-3..1).map(move |cy| (cx + k % 5, cy, cz + k / 5))).map(|(i, cy, j)| {
                let c = s.cube(i, cy, j);
                (0..4096).filter(|k| { let (b, m) = c.get(k & 15, k >> 8, k >> 4 & 15); b == blocks::WATER && m >= blocks::KELP }).count()
            }).sum::<usize>()
        })
        .sum();
    println!("varech : {varech}");
    assert!(varech > 200, "{varech}");
}

/// Les forets de laminaires bordent les mers fraiches ; la Mediterranee et la mer Noire, trop chaudes l'ete, n'en ont pas.
#[test]
fn les_laminaires_veulent_une_eau_fraiche() {
    for (nom, lat, lon, oui) in [
        ("Brest", 48.3, -5.0, true), ("Bergen", 60.3, 4.6, true), ("Monterey", 36.6, -122.2, true), ("Le Cap", -34.2, 18.0, true), ("Hobart", -43.2, 147.6, true),
        ("Nice", 43.6, 7.3, false), ("Athenes", 37.7, 23.6, false), ("Odessa", 46.3, 31.0, false), ("Shanghai", 31.0, 123.0, false),
    ] {
        assert_eq!(vie::eau_a_laminaires(lat, lon), oui, "{nom}");
    }
}

/// Le meme cube demande par morceaux ou dans un autre ordre est le meme : aucun arbre ne depend de qui le demande.
#[test]
fn un_arbre_est_entier_d_un_cube_a_l_autre() {
    if !prete() {
        return;
    }
    let s = source::source().unwrap();
    let (x, z) = globe::colonne_de(-3.1, -60.05);
    let (cx, cz) = (x.floor() as i32 >> 4, z.floor() as i32 >> 4);
    let y = s.sol(x.floor() as i32, z.floor() as i32).0;
    // Chaque feuille a, a six pas au plus, un tronc : dans ce chunk ou dans le voisin.
    let mut troncs = std::collections::HashSet::new();
    let mut feuilles = Vec::new();
    for (i, j) in (0..9).map(|k| (cx - 1 + k % 3, cz - 1 + k / 3)) {
        for cy in y.div_euclid(16) - 1..=y.div_euclid(16) + 5 {
            let c = s.cube(i, cy, j);
            for k in 0..4096usize {
                let p = [i * 16 + (k & 15) as i32, cy * 16 + (k >> 8) as i32, j * 16 + (k >> 4 & 15) as i32];
                let b = c.get(k & 15, k >> 8, k >> 4 & 15).0;
                if shared::woods::is_leaves(b) && (i, j) == (cx, cz) {
                    feuilles.push(p);
                } else if shared::woods::of(b).is_some() && !shared::woods::is_leaves(b) {
                    troncs.insert(p);
                }
            }
        }
    }
    assert!(feuilles.len() > 100, "{} feuilles", feuilles.len());
    let seules = feuilles.iter().filter(|f| !troncs.iter().any(|t| (0..3).map(|k| (f[k] - t[k]).abs()).sum::<i32>() <= 8)).count();
    assert!(seules * 100 <= feuilles.len(), "{seules} feuilles sans tronc sur {}", feuilles.len());
}

/// V4 et V5 : les lacs a leur niveau, et la glace de l'Antarctique, bloc par bloc, de sa neige a sa roche.
#[test]
fn les_lacs_et_les_glaces_ont_leur_taille() {
    if !prete() {
        return;
    }
    let s = source::source().unwrap();
    for (nom, lat, lon, niveau, tol) in [("Leman", 46.45, 6.6, 372, 1), ("Titicaca", -15.8, -69.4, 3812, 5), ("Caspienne", 41.0, 51.0, -28, 3), ("Baikal", 53.5, 108.2, 456, 3), ("Superieur", 47.7, -87.5, 183, 3)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let (y, eau) = s.sol(x.floor() as i32, z.floor() as i32);
        assert!(eau && (y - niveau).abs() <= tol, "{nom} : {y} pour {niveau}");
    }
    // Le bassin de l'Astrolabe, la ou elle est la plus epaisse : on cherche le plus profond des environs.
    let glace = |lat: f64, lon: f64| {
        let (x, z) = globe::colonne_de(lat, lon);
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        let y = s.sol(x, z).0;
        let en = |y: i32| s.cube(x >> 4, y >> 4, z >> 4).get((x & 15) as usize, (y & 15) as usize, (z & 15) as usize).0;
        (4..).step_by(16).take_while(|d| [shared::kori::ASSHUKU, shared::kori::AOGORI].contains(&en(y - d))).last().unwrap_or(0)
    };
    let (mut mieux, mut ou) = (0, (0.0, 0.0));
    for (pas, n) in [(0.5, 8), (0.1, 5), (0.02, 5)] {
        let (la, lo) = if mieux == 0 { (-69.5, 137.0) } else { ou };
        for i in -n..=n {
            for j in -n..=n {
                let p = (la + i as f64 * pas, lo + j as f64 * pas * 2.0);
                let g = glace(p.0, p.1);
                if g > mieux {
                    (mieux, ou) = (g, p);
                }
            }
        }
    }
    assert!(mieux > 4000, "{mieux} blocs de glace a {ou:?}");
}

/// Le temps d'un cube quand on avance (`--ignored --nocapture`), et la part de creux dans chaque roche.
#[test]
#[ignore]
fn temps_d_un_paysage() {
    assert!(prete(), "il faut la recette");
    let s = source::source().unwrap();
    for (nom, lat, lon) in [("Amazonie", -3.4, -61.2), ("Jura", 46.9, 6.7), ("Islande", 64.3, -20.2), ("Bretagne", 48.3, -4.6), ("Grand Canyon", 36.1, -112.1), ("Sahara", 25.5, 9.0), ("Ardennes", 50.0, 5.5)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let (cx, cz) = (x.floor() as i32 >> 4, z.floor() as i32 >> 4);
        let y = s.sol(x.floor() as i32, z.floor() as i32).0.div_euclid(16);
        let t = std::time::Instant::now();
        let (mut n, mut creux, mut sous) = (0, 0, 0);
        for (i, j) in (0..400).map(|k| (cx + k % 20, cz + k / 20)) {
            let sol: [i32; 256] = std::array::from_fn(|k| s.sol(i * 16 + k as i32 % 16, j * 16 + k as i32 / 16).0);
            for cy in y - 5..y + 5 {
                let c = s.cube(i, cy, j);
                n += 1;
                if cy < y - 1 {
                    for k in 0..4096usize {
                        if cy * 16 + ((k >> 8) as i32) < sol[k & 255] - 14 {
                            sous += 1;
                            creux += (c.get(k & 15, k >> 8, k >> 4 & 15).0 == AIR) as usize;
                        }
                    }
                }
            }
        }
        println!("{nom} : {:.3} ms par cube ; {:.2} % de creux", t.elapsed().as_secs_f64() * 1000.0 / n as f64, creux as f64 * 100.0 / sous.max(1) as f64);
    }
}

/// Le temps d'une tuile d'horizon faite a la demande, a froid puis a chaud (`--ignored --nocapture`).
#[test]
#[ignore]
fn temps_d_une_tuile() {
    assert!(prete(), "il faut la recette");
    let s = source::source().unwrap();
    for (nom, lat, lon) in [("Congo", 0.5, 22.3), ("Vosges", 48.05, 7.0), ("Grand Canyon", 36.2, -112.3), ("Atacama", -23.5, -68.5)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let f = globe::face_de_x(x);
        print!("{nom} :");
        for niveau in 9..=16u8 {
            let c = globe::COTE as f64 / (1u64 << niveau) as f64;
            let (i, j) = (((x - f as f64 * globe::PAS as f64) / c) as u32, (z / c) as u32);
            let t = std::time::Instant::now();
            for k in 0..4 {
                s.horizon(Tuile { face: f as u8, niveau, x: i ^ (k & 1), z: j ^ (k >> 1) }).unwrap();
            }
            print!(" {niveau}={:.0}", t.elapsed().as_secs_f64() * 250.0);
        }
        println!(" ms par tuile");
    }
    // Quatorze fils ensemble, comme en jeu, autour d'un lieu jamais lu.
    for (nom, lat, lon, niveau) in [("Oural", 60.2, 59.3, 9), ("Oural", 60.2, 59.3, 10), ("Oural", 60.2, 59.3, 12), ("Rocheuses", 51.4, -116.4, 9), ("Rocheuses", 51.4, -116.4, 10)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let f = globe::face_de_x(x);
        let c = globe::COTE as f64 / (1u64 << niveau) as f64;
        let (i, j) = (((x - f as f64 * globe::PAS as f64) / c) as u32, (z / c) as u32);
        let suivante = std::sync::atomic::AtomicU32::new(0);
        let t = std::time::Instant::now();
        std::thread::scope(|e| {
            for _ in 0..14 {
                e.spawn(|| loop {
                    let k = suivante.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if k >= 64 {
                        break;
                    }
                    s.horizon(Tuile { face: f as u8, niveau, x: i.saturating_sub(4) + k % 8, z: j.saturating_sub(4) + k / 8 });
                });
            }
        });
        println!("{nom}, niveau {niveau} : 64 tuiles en {:.1} s", t.elapsed().as_secs_f64());
    }
}

/// Les blocs d'une colonne, de cette altitude a celle-la, par bandes : (altitude du haut, bloc).
fn bandes(lat: f64, lon: f64, de: i32, a: i32, pas: i32) -> Vec<(i32, blocks::B)> {
    let s = source::source().unwrap();
    let mut v: Vec<(i32, blocks::B)> = Vec::new();
    let mut y = de;
    while y > a {
        let d = globe::direction_latlon(lat, lon);
        let p = globe::a_plat(d * globe::rayon(y as f64 + 0.5, globe::mer(d, 0.0))).floor().as_ivec3();
        let c = s.cube(p.x >> 4, p.y >> 4, p.z >> 4);
        let b = c.get((p.x & 15) as usize, (p.y & 15) as usize, (p.z & 15) as usize).0;
        if v.last().is_none_or(|l| l.1 != b) {
            v.push((y, b));
        }
        y -= pas;
    }
    v
}

/// I1 et I2 : la croute des Alpes est bien plus epaisse que celle du Pacifique ; dessous, le manteau, le fer liquide et la
/// graine sont a leur profondeur.
#[test]
fn la_coupe_de_la_terre() {
    if !prete() {
        return;
    }
    use shared::ishi::{self, block};
    let haut_de = |v: &[(i32, blocks::B)], f: usize| v.iter().find(|l| l.1 == block(f)).map(|l| l.0).unwrap_or_else(|| panic!("{f} : {v:?}"));
    let (alpes, pacifique) = (bandes(46.3, 8.0, -5_000, -90_000, 50), bandes(0.0, -140.0, -5_000, -90_000, 50));
    let (a, p) = (haut_de(&alpes, ishi::PERIDOTITE), haut_de(&pacifique, ishi::PERIDOTITE));
    println!("le manteau : sous les Alpes a {a} m, sous le Pacifique a {p} m");
    assert!((-60_000..-35_000).contains(&a) && (-16_000..-9_000).contains(&p));
    assert!([ishi::GRANITE_GRIS, ishi::GNEISS, ishi::GABBRO].iter().all(|f| alpes.iter().any(|l| l.1 == block(*f))), "{alpes:?}");
    assert!(pacifique.iter().any(|l| l.1 == blocks::BASALT));
    let v = bandes(46.3, 8.0, -90_000, -6_371_000, 500);
    let attendu = [(-90_000, block(ishi::PERIDOTITE)), (-410_000, block(ishi::RINGWOODITE)), (-660_000, block(ishi::BRIDGMANITE)), (-2_891_000, blocks::LAVA), (-5_149_500, block(ishi::FER_DU_NOYAU))];
    assert_eq!(v.len(), attendu.len(), "{v:?}");
    for (x, y) in v.iter().zip(attendu) {
        assert!(x.1 == y.1 && (x.0 - y.0).abs() <= 1000, "{v:?}");
    }
    let c = globe::CENTRE;
    let b = source::source().unwrap().cube(c[0] >> 4, c[1] >> 4, c[2] >> 4).get((c[0] & 15) as usize, (c[1] & 15) as usize, (c[2] & 15) as usize).0;
    assert_eq!(b, block(ishi::CENTRE_DE_LA_TERRE));
}

/// I3 : un puits creuse a travers le bord d'une couche se voit des deux cotes, sans bloc oublie.
#[test]
fn un_puits_creuse_passe_le_bord_d_une_couche() {
    let Some(mut w) = monde(None) else { return };
    for couche in [1, 5, globe::COEUR] {
        let bord = globe::PLAFONDS[couche];
        let d = globe::direction_latlon(46.3, 8.0);
        let (x, z) = globe::colonne_en(d, couche - 1);
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        let places: Vec<[i32; 3]> = (-20..20).map(|n| [x, bord - n, z]).collect();
        for p in &places {
            w.charger_cube(crate::cubes::cle_de(*p));
        }
        for p in &places {
            assert!(w.set(*p, AIR, 0) || w.get(*p).unwrap().0 == AIR, "couche {couche} : {p:?}");
        }
        for p in &places {
            assert_eq!(w.get(*p).unwrap().0, AIR, "vu d'en haut, couche {couche}");
            let q = globe::bloc(*p).unwrap();
            assert_eq!(w.get(q).unwrap().0, AIR, "la vraie case, couche {couche}");
            // De l'autre couche, on voit le meme trou.
            for r in globe::reflets(q) {
                w.charger_cube(crate::cubes::cle_de(r));
                assert_eq!(w.get(r).unwrap().0, AIR, "vu d'ailleurs, couche {couche} : {q:?} en {r:?}");
            }
        }
    }
}

/// J5 : une ville batie en v1 reste entiere quand la Terre passe en v2, sans marche autour ; ailleurs, le nouveau terrain ;
/// puis en v3, tout ce qui etait garde le reste.
#[test]
fn une_ville_passe_d_une_version_a_l_autre() {
    use editions::{Editions, Fabrique, Locale, Strate, Version};
    if !prete() {
        return;
    }
    /// La recette du disque, et d'autres versions qu'on en tire : quarante metres plus haut, puis trente plus bas.
    struct Deux(Locale, std::sync::atomic::AtomicU16);
    impl Fabrique for Deux {
        fn derniere(&self) -> Version {
            Version { recette: self.1.load(std::sync::atomic::Ordering::Relaxed), regles: 1 }
        }
        fn edition(&self, e: &Editions) -> Result<Arc<dyn Source>, String> {
            let t = self.0.service(&Editions::neuve(Version { recette: 1, regles: 1 }))?.etages[0].terrain.clone();
            let etages = e.0.iter().map(|s| Etage { hausse: match s.version.recette { 1 => None, 2 => Some(|_, _| 40), _ => Some(|_, _| -30) }, ..Etage::new(t.clone(), s.version.regles, &s.gardees) }).collect();
            Ok(Arc::new(Service::new(etages, None, e.nom())))
        }
    }
    let racine = std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into());
    let f = Deux(Locale::ouvrir(std::path::Path::new(&racine), HORIZON.into()).unwrap(), 1.into());
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essais/terre-editions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let ouvrir = || {
        let mut w = World::open(7, None, GLOBE);
        w.dir = Some(d.clone());
        w.terre = Some(editions::source_avec(&f, Some(&d)).unwrap());
        w
    };
    // Dans la plaine, une tour de pierre, une cave, sur trois chunks.
    let (x, z) = globe::colonne_de(47.1, 7.1);
    let (x, z) = (x.floor() as i32 & !15, z.floor() as i32 & !15);
    let mut w = ouvrir();
    let v1 = w.terre.clone().unwrap();
    let sol = v1.sol(x, z).0;
    let mut mis = Vec::new();
    for i in 0..40 {
        for y in [-12, -11, 0, 1, 2, 30] {
            let p = [x + i, v1.sol(x + i, z + 4).0 + y, z + 4];
            w.charger_cube(crate::cubes::cle_de(p));
            let b = if y < 0 { AIR } else { blocks::STONE };
            assert!(w.set(p, b, 0));
            mis.push((p, b));
        }
    }
    w.sauver_cubes();
    drop(w);
    let ici = |s: &dyn Source, k: i32| s.sol(x + k, z + 8).0;
    for (recette, ecart) in [(2, 40), (3, -30)] {
        f.1.store(recette, std::sync::atomic::Ordering::Relaxed);
        let mut w = ouvrir();
        let s = w.terre.clone().unwrap();
        // Les memes blocs, le meme terrain tout autour, jusqu'aux arbres.
        for (p, b) in &mis {
            w.charger_cube(crate::cubes::cle_de(*p));
            assert_eq!(w.get(*p).unwrap().0, *b, "v{recette} {p:?}");
        }
        for k in -40..80 {
            assert_eq!(ici(s.as_ref(), k), ici(v1.as_ref(), k), "v{recette}, a {k} m de la ville");
        }
        for (cx, cz) in [(0, 0), (1, -1), (2, 1), (-1, 0)] {
            for cy in (sol - 20) / 16..=(sol + 30) / 16 {
                let k = [(x >> 4) + cx, cy, (z >> 4) + cz];
                assert!(s.cube(k[0], k[1], k[2]) == v1.cube(k[0], k[1], k[2]), "v{recette}, cube {k:?}");
            }
        }
        // Au loin, le nouveau.
        for k in [-400, -150, 200, 500] {
            assert_eq!(ici(s.as_ref(), k), ici(v1.as_ref(), k) + ecart, "v{recette}, a {k} m");
        }
        // Entre les deux, pas de marche : le terrain ne monte pas de plus d'un metre et demi par metre au-dela de sa pente.
        for k in -200..260 {
            let marche = |s: &dyn Source| ici(s, k + 1) - ici(s, k);
            assert!((marche(s.as_ref()) - marche(v1.as_ref())).abs() <= 2, "v{recette}, une marche de {} a {k} m", marche(s.as_ref()));
        }
        // Rouverte, rien ne bouge plus.
        let e: Editions = serde_json::from_slice(&std::fs::read(d.join(format!("{}editions.json", shared::terre::prefixe(GLOBE)))).unwrap()).unwrap();
        assert_eq!((e.0.len(), e.0.last().unwrap().version.recette), (recette as usize, recette));
        assert_eq!(e.0[1].gardees.len(), 3);
        drop(w);
        assert_eq!(ici(ouvrir().terre.unwrap().as_ref(), 100), ici(s.as_ref(), 100));
    }
    // Une partie ou rien n'a change passe simplement a la nouvelle.
    let e = Editions::neuve(Version { recette: 1, regles: 1 }).monter(Version { recette: 2, regles: 1 }, vec![]);
    assert_eq!(e, Editions(vec![Strate { version: Version { recette: 2, regles: 1 }, gardees: vec![] }]));
    assert_eq!(e.nom(), "2.1");
    let _ = std::fs::remove_dir_all(&d);
}

/// Les eaux se tiennent (regles 6) : nulle part un mur d'eau. Entre deux colonnes voisines, l'eau a nu n'a jamais plus de
/// deux metres d'epaisseur, sauf au seuil des grandes chutes ; et les parties d'avant gardent leur terrain.
#[test]
fn aucun_mur_d_eau() {
    let Some(w) = monde(None) else { return };
    drop(w);
    let t = editions::Locale::ouvrir(std::path::Path::new(&std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into())), HORIZON.into()).unwrap();
    let murs = |regles: u16, lat: f64, lon: f64| {
        let s = t.service(&editions::Editions::neuve(editions::Version { recette: 1, regles })).unwrap();
        let (x, z) = globe::colonne_de(lat, lon);
        let mut l = s.loupes();
        const N: usize = 200;
        let c: Vec<(i32, i32)> = (0..N * N).map(|k| { let c = s.colonne(&mut l, x.floor() + (k % N) as f64 - 99.5, z.floor() + (k / N) as f64 - 99.5); (c.haut, c.sol()) }).collect();
        (N..N * N - N).filter(|k| (1..N - 1).contains(&(k % N))).filter(|&k| c[k].0 - [k - 1, k + 1, k - N, k + N].map(|v| c[v].0).into_iter().min().unwrap().max(c[k].1) > 2).count()
    };
    // La rive de Montreux, le Rhone a Geneve, la Limmat a Zurich, l'Aar a Berne, un lac de barrage, la Loire.
    for (lat, lon) in [(46.4298, 6.9098), (46.2051, 6.1509), (47.3673, 8.5430), (46.9502, 7.4563), (46.1967, 8.8486), (47.4002, 0.6996)] {
        assert_eq!(murs(editions::REGLES, lat, lon), 0, "{lat} {lon}");
    }
    assert!(murs(editions::REGLES, -17.9245, 25.8555) < 120, "le seuil des chutes Victoria");
    assert!(murs(5, 46.4298, 6.9098) > 50, "l'ancien terrain est garde tel quel");
}

/// Une partie d'avant garde son terrain autour de ce qu'on y a bati ; de la au nouveau, l'eau descend sans faire de mur.
#[test]
fn les_eaux_de_la_bande_se_tiennent() {
    use editions::{Editions, Locale, Strate, Version};
    if !prete() {
        return;
    }
    let t = Locale::ouvrir(std::path::Path::new(&std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into())), HORIZON.into()).unwrap();
    for (lat, lon) in [(46.4298, 6.9098), (46.2051, 6.1509), (47.3673, 8.5430)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let garde = vec![((x.floor() as i32) >> 4, (z.floor() as i32) >> 4)];
        let v = |regles| Version { recette: 1, regles };
        let s = t.service(&Editions(vec![Strate { version: v(5), gardees: vec![] }, Strate { version: v(6), gardees: garde }])).unwrap();
        let mut l = s.loupes();
        const N: usize = 260;
        let au = |k: usize| (x.floor() + (k % N) as f64 - 129.5, z.floor() + (k / N) as f64 - 129.5);
        let c: Vec<(i32, i32, f64)> = (0..N * N).map(|k| { let (x, z) = au(k); let c = s.colonne(&mut l, x, z); (c.haut, c.sol(), s.ancien(1, x, z)) }).collect();
        let mut murs = 0;
        for k in (N..N * N - N).filter(|k| (1..N - 1).contains(&(k % N))) {
            let bas = [k - 1, k + 1, k - N, k + N].map(|v| c[v].0).into_iter().min().unwrap().max(c[k].1);
            // (Le terrain garde est celui d'avant, avec ses murs.)
            if c[k].2 < 0.9 && c[k].0 - bas > 2 {
                murs += 1;
            }
        }
        println!("{lat} {lon} : {murs} murs d'eau dans la bande");
        // (Un mur de l'ancien terrain qui traverse la bande s'y abaisse peu a peu.)
        assert!(murs <= 24, "{lat} {lon} : {murs}");
    }
}

/// Ce qu'il y a dans une partie qui existe, le long d'une ligne (`EPICUBE_VOIR=dossier,lat,lon,bas,haut,dx,dz` : une copie du dossier).
#[test]
#[ignore]
fn voir_la_partie() {
    let Some(v) = std::env::var("EPICUBE_VOIR").ok() else { return };
    let p: Vec<&str> = v.split(',').collect();
    let f = |k: usize| p[k].parse::<f64>().unwrap();
    let mut w = monde(Some(PathBuf::from(p[0]))).unwrap();
    let (x, z) = globe::colonne_de(f(1), f(2));
    for i in -24..=24 {
        let (x, z) = ((x.floor() + i as f64 * f(5)) as i32, (z.floor() + i as f64 * f(6)) as i32);
        let mut c = Vec::new();
        for y in f(3) as i32..=f(4) as i32 {
            w.charger_cube(crate::cubes::cle_de([x, y, z]));
            let (b, m) = w.get([x, y, z]).unwrap();
            let g = w.cube_genere(crate::cubes::cle_de([x, y, z])).get((x & 15) as usize, (y & 15) as usize, (z & 15) as usize);
            let nom = |(b, m): (shared::blocks::B, u8)| -> String { if b == AIR { ".".into() } else if b == WATER { if m == 0 { "N".into() } else { format!("e{m}") } } else { format!("{b}") } };
            c.push(if g == (b, m) { nom((b, m)) } else { format!("{}<{}", nom((b, m)), nom(g)) });
        }
        println!("{i:4} {}", c.iter().map(|s| format!("{s:>8}")).collect::<Vec<_>>().join(" "));
    }
    // Tout l'endroit, pour le rejouer dans `science/tests/nappe.rs` : chaque colonne, ses cases d'eau (`N` naturelle, sinon des
    // centimetres) depuis la premiere case ouverte.
    let Some(carte) = std::env::var("EPICUBE_VOIR_CARTE").ok() else { return };
    let mut s = String::new();
    for i in -48..48 {
        for j in -48..48 {
            let (x, z) = (x.floor() as i32 + i, z.floor() as i32 + j);
            let case = |w: &mut World, y: i32| {
                w.charger_cube(crate::cubes::cle_de([x, y, z]));
                w.get([x, y, z]).unwrap()
            };
            let passe = |b: shared::blocks::B| b == WATER || shared::blocks::holds_fluid(b);
            let bas = (f(3) as i32..=f(4) as i32 + 16).find(|y| passe(case(&mut w, *y).0)).unwrap_or(f(4) as i32 + 17);
            let eau: Vec<String> = (bas..=f(4) as i32 + 16).map(|y| case(&mut w, y)).take_while(|c| c.0 == WATER).map(|c| if c.1 == 0 { "N".into() } else { format!("{:.0}", shared::liquide::hauteur(WATER, c.1) * 100.0) }).collect();
            s += &format!("{i} {j} {bas} {}\n", eau.join(" "));
        }
    }
    std::fs::write(carte, s).unwrap();
}

/// Le terrain d'une partie qui existe, autour d'un endroit (`EPICUBE_BANDE=fichier,lat,lon,pas`).
#[test]
#[ignore]
fn voir_la_bande() {
    use editions::{Editions, Locale, Strate};
    let Some(v) = std::env::var("EPICUBE_BANDE").ok() else { return };
    let p: Vec<&str> = v.split(',').collect();
    let (lat, lon, pas) = (p[1].parse::<f64>().unwrap(), p[2].parse::<f64>().unwrap(), p[3].parse::<f64>().unwrap());
    let l: Vec<Strate> = serde_json::from_slice(&std::fs::read(p[0]).unwrap()).unwrap();
    let t = Locale::ouvrir(std::path::Path::new(RECETTE), HORIZON.into()).unwrap();
    let s = t.service(&Editions(l)).unwrap();
    let (x, z) = globe::colonne_de(lat, lon);
    let mut l = s.loupes();
    for j in -20..=20 {
        let c: Vec<String> = (-20..=20).map(|i| {
            let (x, z) = (x.floor() + 0.5 + i as f64 * pas, z.floor() + 0.5 + j as f64 * pas);
            let c = s.colonne(&mut l, x, z);
            format!("{}{}{}", c.haut, if c.dessus().eau() { '~' } else { ' ' }, (s.ancien(1, x, z) * 9.0).round())
        }).collect();
        println!("{}", c.join(" "));
    }
}

/// J5 : les eaux de deux versions qui se rejoignent : jamais un sol a sec sous un plan d'eau voisin.
#[test]
fn les_eaux_de_deux_versions_se_rejoignent() {
    let Some(w) = monde(None) else { return };
    drop(w);
    let t = editions::Locale::ouvrir(std::path::Path::new(&std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into())), HORIZON.into()).unwrap();
    let s = t.service(&editions::Editions::neuve(editions::Version { recette: 1, regles: 1 })).unwrap();
    let au = |lat: f64, lon: f64| { let (x, z) = globe::colonne_de(lat, lon); s.colonne(&mut s.loupes(), x.floor() + 0.5, z.floor() + 0.5) };
    let (lac, terre) = (au(46.45, 6.6), au(46.55, 6.75));
    assert!(lac.dessus().eau() && !terre.dessus().eau());
    for k in 0..=20 {
        let w = k as f64 / 20.0;
        for (a, b) in [(&lac, &terre), (&terre, &lac), (&lac, &lac), (&terre, &terre)] {
            let c = Colonne::fondue(a, b, w);
            let sol = (a.sol() as f64 * w + b.sol() as f64 * (1.0 - w)).round() as i32;
            assert_eq!(c.sol(), sol);
            assert!(!c.dessus().eau() || c.haut == lac.haut && sol < lac.haut);
            assert!(c.dessus().eau() || a.haut == terre.haut && b.haut == terre.haut || sol >= lac.haut, "{w}");
            assert!(c.couches().windows(2).all(|p| p[0].1 > p[1].1) && c.haut > c.couches()[0].1);
        }
        assert_eq!(Colonne::fondue(&terre, &terre, w).couches(), terre.couches());
    }
}

/// J7 : une Terre qui vient du service est la meme, au bloc pres, que celle du disque ; sa cle ferme les cubes, pas
/// l'horizon ; un service qui a redemarre reapprend les versions d'une partie ; le cache peut tout garder.
#[test]
fn le_service_a_part_donne_la_meme_terre() {
    use editions::{Editions, Fabrique, Strate, Version};
    if !prete() {
        return;
    }
    let racine = PathBuf::from(std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| RECETTE.into()));
    let lancer = |port: u16| {
        let s = service::ServiceTerre::ouvrir(&racine, HORIZON.into(), Some("sesame".into()), 4).unwrap();
        let l = TcpListener::bind(("127.0.0.1", port)).unwrap();
        let port = l.local_addr().unwrap().port();
        let moi = s.clone();
        std::thread::spawn(move || moi.servir(l));
        (s, format!("http://127.0.0.1:{port}"))
    };
    let (s, url) = lancer(0);
    assert!(distant::Distant::ouvrir("http://127.0.0.1:1", None).is_err());
    assert!(distant::Distant::ouvrir(&url, None).unwrap().edition(&Editions::neuve(Version { recette: 1, regles: 1 })).is_err(), "sans la cle");
    let d = distant::Distant::ouvrir(&url, Some("sesame".into())).unwrap();
    let v = d.derniere();
    let (loin, ici) = (d.edition(&Editions::neuve(v)).unwrap(), source::source().unwrap());
    for (lat, lon) in [(45.9763, 7.6586), (46.45, 6.6), (0.0, -140.0), (35.0, 135.7)] {
        let (x, z) = globe::colonne_de(lat, lon);
        let (cx, cz) = (x.floor() as i32 >> 4, z.floor() as i32 >> 4);
        assert_eq!(loin.toit(cx, cz), ici.toit(cx, cz));
        assert_eq!(loin.milieux(cx, cz), ici.milieux(cx, cz));
        assert_eq!(loin.sol(x as i32, z as i32), ici.sol(x as i32, z as i32));
        let cy = ici.sol(x as i32, z as i32).0 >> 4;
        for cy in [cy - 40, cy - 1, cy, cy + 1, cy + 6, -2_000, 700] {
            assert!(loin.cube(cx, cy, cz) == ici.cube(cx, cy, cz), "{lat} {lon} {cy}");
        }
    }
    // Au-dela d'une arete, et dans les profondeurs.
    for k in [[(globe::COTE >> 4) + 2, 0, 60_000], [100, 3, (globe::PAS >> 4) + 100]] {
        assert!(loin.cube(k[0], k[1], k[2]) == ici.cube(k[0], k[1], k[2]) && loin.toit(k[0], k[2]) == ici.toit(k[0], k[2]));
    }
    assert_eq!(loin.naissance(42), ici.naissance(42));
    let t = Tuile { face: 1, niveau: 6, x: 20, z: 30 };
    assert_eq!(loin.horizon(t), ici.horizon(t));
    // En HTTP, sans cle : l'horizon s'ouvre et se garde pour toujours ; les cubes non.
    let r = ureq::get(&format!("{url}/{v}/horizon/6/1/20/30")).call().unwrap();
    assert!(r.header("Cache-Control").unwrap().contains("immutable"));
    let code = |c: &str| match ureq::get(&format!("{url}/{c}")).call() { Ok(r) => r.status(), Err(ureq::Error::Status(c, _)) => c, Err(e) => panic!("{e}") };
    assert_eq!((code("sante"), code("versions"), code("credits"), code("chiffres")), (200, 200, 200, 403));
    assert_eq!((code(&format!("{v}/cube/0/0/0")), code(&format!("{v}/horizon/6/9/0/0")), code("9.9/horizon/0/0/0/0"), code("n/importe/quoi"), code(&format!("{v}/horizon/a/b/c/d"))), (403, 404, 404, 404, 400));
    // Une partie qui garde une ville d'avant : pres d'elle ses tuiles a elle, ailleurs celles de tous.
    let (x, z) = globe::colonne_de(47.1, 7.1);
    let e = Editions(vec![Strate { version: Version { recette: 0, regles: 1 }, gardees: vec![] }, Strate { version: v, gardees: vec![(x as i32 >> 4, z as i32 >> 4)] }]);
    assert!(d.edition(&e).is_err(), "la version 0 n'existe pas");
    assert!(s.chiffres().contains("terre_demandes{sorte=\"cube\"}"));
}

/// Combien de lieux de chaque genre trouvent leur terrain, et le temps de les batir (`--ignored --nocapture`).
#[test]
#[ignore]
fn les_lieux_trouvent_leur_terrain() {
    use shared::planete::{bourgs, lieux};
    assert!(prete(), "il faut la recette");
    let s = source::source().unwrap();
    let t = lieux::table();
    let par: usize = std::env::var("PAR").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
    let mut choix: Vec<(String, usize)> = Vec::new();
    for pays in [b"JP", b"CH", b"US"] {
        for g in lieux::Genre::TOUS {
            let v: Vec<usize> = (0..t.lieux.len()).filter(|i| t.lieux[*i].pays == *pays && t.lieux[*i].genre == *g).collect();
            for k in 0..par.min(v.len()) {
                choix.push((format!("{} {g:?}", std::str::from_utf8(pays).unwrap()), v[shared::util::hash(k as i32, *g as i32, 7, 3) as usize % v.len()]));
            }
        }
    }
    let (suivant, sorties) = (std::sync::atomic::AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|e| {
        for _ in 0..8 {
            e.spawn(|| loop {
                let k = suivant.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((genre, i)) = choix.get(k) else { break };
                let t0 = std::time::Instant::now();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.bourg(*i)));
                sorties.lock().unwrap().push((genre.clone(), *i, t0.elapsed().as_secs_f64(), r.map_err(|_| ())));
            });
        }
    });
    let v = sorties.into_inner().unwrap();
    let mut genres: std::collections::BTreeMap<String, (usize, usize, usize, f64, f64, std::collections::BTreeMap<String, usize>)> = Default::default();
    for (g, i, temps, r) in &v {
        let e = genres.entry(g.clone()).or_default();
        e.0 += 1;
        e.3 += temps;
        e.4 = e.4.max(*temps);
        match r {
            Ok(Some(b)) => {
                e.1 += 1;
                *e.5.entry(b.sorte.clone()).or_default() += 1;
            }
            Ok(None) => {}
            Err(()) => { e.2 += 1; println!("PANIQUE {g} {}", t.lieux[*i].nom) }
        }
    }
    for (g, (n, ok, pan, temps, pire, sortes)) in genres {
        println!("{g:18} {ok:3}/{n:3} paniques {pan} {:5.0} ms, au pire {:5.0} ; {sortes:?}", temps * 1000.0 / n as f64, pire * 1000.0);
    }
    let _ = bourgs::PORTEE;
}

/// Les villes connues, baties (`--ignored --nocapture`) : ou aller les voir.
#[test]
#[ignore]
fn ou_voir_les_villes() {
    use shared::planete::lieux;
    assert!(prete(), "il faut la recette");
    let s = source::source().unwrap();
    let t = lieux::table();
    for nom in std::env::var("NOMS").unwrap_or_else(|_| "Zermatt,Gruyères,Kawagoe,Dodge City,Murten".into()).split(',') {
        for i in (0..t.lieux.len()).filter(|i| t.lieux[*i].nom == nom).take(4) {
            let l = &t.lieux[i];
            match s.bourg(i) {
                Some(b) => {
                    let (lat, lon) = globe::latlon_de(b.site[0] as f64, b.site[2] as f64);
                    println!("{nom} ({:?}, {}) : {} a {lat:.5} {lon:.5}, y {} ; {} lits, {} coffres, {} betes", l.genre, l.gens, b.sorte, b.site[1], b.lits.len(), b.coffres.len(), b.betes.len());
                }
                None => println!("{nom} ({:?}, {}) : rien", l.genre, l.gens),
            }
        }
    }
}
