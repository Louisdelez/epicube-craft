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
    let ailleurs = (0..64).map(|i| [globe::COTE + 40, 9100, 3_000_000 + i]).find(|p| globe::bloc(p[0], p[2]).is_some_and(|q| globe::reflets(q.0, q.1).contains(&(p[0], p[2])))).unwrap();
    let q = globe::bloc(ailleurs[0], ailleurs[2]).unwrap();
    let vrai = [q.0, 9100, q.1];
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
    let s = source::source().unwrap();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut temps = std::time::Duration::ZERO;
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
    }
    println!("empreinte {h:016x} ; un cube : {:.3} ms, tuiles en memoire", temps.as_secs_f64());
    // Celle du Mac, avec la recette v1. Un autre systeme, ou une regle changee par megarde, en donnerait une autre.
    assert_eq!(h, 0x7e95_2a5c_e70a_469e);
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
        ("planete", include_str!("planete.rs")),
    ];
    for (nom, texte) in fichiers {
        let jeu = texte.split("#[cfg(test)]").next().unwrap();
        for f in ["sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "exp2", "ln", "log2", "log10", "powf", "powi", "cbrt", "hypot"] {
            assert!(!jeu.contains(&format!(".{f}(")), "{nom} : `.{f}()` vient du systeme, prendre `libm::{f}`");
        }
    }
}
