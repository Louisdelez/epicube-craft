//! Lot C1 du plan de la Terre : un vieux monde de chaque pays (Japon, USA, Suisse), enregistre au format des colonnes
//! de 384 blocs le 21 decembre 2026, avant les chunks cubiques. L'essai le rouvre avec le moteur d'aujourd'hui et
//! compare chaque bloc des chunks sauves a l'empreinte relevee a l'ecriture : un vieux monde doit toujours s'ouvrir
//! identique, quel que soit le format du moteur.
use super::*;
use std::fs;

/// Ou dort le vieux monde : dans le depot, petit (seuls les chunks changes sont sauves).
fn modele() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vieux-mondes"))
}

/// Les pays, la graine du monde, et le chunk autour duquel on a bati.
const PAYS: [(shared::terre::Terre, &str, (i32, i32)); 3] = [(shared::terre::JAPON, "japon", (0, 0)), (shared::terre::USA, "usa", (-300, 4)), (shared::terre::SUISSE, "suisse", (3, -4))];
const GRAINE: u32 = 20_261_221;

/// L'empreinte d'un chunk tel que le monde le lit, case par case.
fn hache(w: &World, (cx, cz): (i32, i32)) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mix = |h: u64, v: u64| (h ^ v).wrapping_mul(0x100_0000_01b3);
    for y in 0..H as i32 {
        for z in 0..16 {
            for x in 0..16 {
                let p = [cx * 16 + x, y, cz * 16 + z];
                let (b, m) = w.get(p).unwrap_or((u32::MAX as blocks::B, 0));
                h = mix(mix(mix(h, b as u64), m as u64), w.art(p));
            }
        }
    }
    h
}

/// Les empreintes de tous les chunks sauves de chaque pays, une ligne par chunk.
fn relever(dir: &std::path::Path) -> String {
    let mut out = String::new();
    for (dim, nom, _) in PAYS {
        let mut w = World::open(GRAINE, Some(dir.to_path_buf()), dim);
        let mut list: Vec<(i32, i32)> = w.saved_chunks().iter().copied().collect();
        list.sort_unstable();
        assert!(!list.is_empty(), "{nom} : aucun chunk sauve");
        for k in list {
            w.ensure(k);
            out.push_str(&format!("{nom} {} {} {:016x}\n", k.0, k.1, hache(&w, k)));
        }
    }
    out
}

/// Une copie du vieux monde dans `target` (jamais le modele lui-meme : l'ouvrir pourrait le reecrire).
fn copie(nom: &str) -> PathBuf {
    let d = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-vieux-mondes")).join(nom);
    let _ = fs::remove_dir_all(&d);
    fn copier(de: &std::path::Path, vers: &std::path::Path) {
        fs::create_dir_all(vers).unwrap();
        for e in fs::read_dir(de).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                copier(&p, &vers.join(e.file_name()));
            } else {
                fs::copy(&p, vers.join(e.file_name())).unwrap();
            }
        }
    }
    copier(&modele(), &d);
    d
}

#[test]
fn les_vieux_mondes_s_ouvrent_identiques() {
    let d = copie("ouvrir");
    let voulu = fs::read_to_string(modele().join("empreintes.txt")).unwrap();
    let ici = relever(&d);
    let faux: Vec<(&str, &str)> = voulu.lines().zip(ici.lines()).filter(|(a, b)| a != b).collect();
    assert!(faux.is_empty() && voulu.lines().count() == ici.lines().count(), "des chunks des vieux mondes ont change : {faux:?}");
    // Rouvert une seconde fois apres l'avoir sauve : toujours le meme.
    for (dim, _, _) in PAYS {
        let mut w = World::open(GRAINE, Some(d.clone()), dim);
        let list: Vec<(i32, i32)> = w.saved_chunks().iter().copied().collect();
        for k in list {
            w.ensure(k);
            w.chunks.get_mut(&k).unwrap().modified = true;
        }
        w.save(Vec::new());
    }
    disque::attendre();
    assert_eq!(relever(&d), voulu, "un vieux monde sauve puis rouvert a change");
    let _ = fs::remove_dir_all(&d);
}

/// L'essai voit un seul bloc change, dans chacun des trois pays.
#[test]
fn un_seul_bloc_change_se_voit_dans_chaque_pays() {
    let d = copie("un-bloc");
    for (dim, nom, (cx, cz)) in PAYS {
        let mut w = World::open(GRAINE, Some(d.clone()), dim);
        w.ensure((cx, cz));
        let avant = hache(&w, (cx, cz));
        let p = [cx * 16 + 5, 60, cz * 16 + 5];
        let b = w.bloc_de(p);
        assert!(w.set(p, if b == blocks::STONE { blocks::DIRT } else { blocks::STONE }, 0), "{nom}");
        assert_ne!(avant, hache(&w, (cx, cz)), "{nom} : un bloc change ne se voit pas");
    }
    let _ = fs::remove_dir_all(&d);
}

/// Ecrit les vieux mondes et leurs empreintes, avec le moteur des colonnes. Deja fait le 21 decembre 2026 ; a ne
/// jamais relancer apres le passage aux cubes (le but est justement d'avoir l'ancien format) :
/// `EPICUBE_VIEUX_MONDES=ecrire cargo test -p server --lib -- --ignored ecrire_les_vieux_mondes (dans vieux_mondes_essais)`.
#[test]
#[ignore = "deja ecrit : le vieux format ne se refait pas"]
fn ecrire_les_vieux_mondes() {
    // Garde : un `--ignored` lance pour autre chose ne doit pas refaire le modele au nouveau format.
    assert_eq!(std::env::var("EPICUBE_VIEUX_MONDES").as_deref(), Ok("ecrire"), "EPICUBE_VIEUX_MONDES=ecrire pour le refaire");
    let d = modele();
    let _ = fs::remove_dir_all(&d);
    for (dim, _, (cx, cz)) in PAYS {
        let mut w = World::open(GRAINE, Some(d.clone()), dim);
        for a in -1..=1 {
            for b in -1..=1 {
                w.ensure((cx + a, cz + b));
            }
        }
        let (x0, z0) = (cx * 16, cz * 16);
        let sol = w.column_find(x0 + 8, z0 + 8, |b, _| b != blocks::AIR && b != blocks::WATER).unwrap_or(100);
        // Une tour de pierre et de bois a cheval sur quatre chunks, un puits creuse, une lanterne au sommet.
        for y in sol + 1..sol + 12 {
            for (dx, dz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                w.set([x0 + dx, y, z0 + dz], if y % 3 == 0 { blocks::PLANKS } else { blocks::STONE }, 0);
            }
        }
        for y in sol - 20..=sol {
            w.set([x0 + 8, y, z0 + 8], blocks::AIR, 0);
        }
        w.set([x0, sol + 12, z0], blocks::GOLD_BLOCK, 0);
        w.save(Vec::new());
    }
    disque::attendre();
    let e = relever(&d);
    fs::write(d.join("empreintes.txt"), e).unwrap();
}
