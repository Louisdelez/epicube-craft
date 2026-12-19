//! L8 : decrit en texte un monde enregistre, pour le comparer d'une version du jeu a l'autre. Se lance sur une copie :
//! `EPICUBE_TEMOIN=<dossier du monde> EPICUBE_TEMOIN_SORTIE=<fichier> cargo test -p server --lib -- --ignored temoin`
//! (et `EPICUBE_TEMOIN_SAUVER=1` pour ouvrir le monde et le sauver d'abord).
use super::*;
use std::fmt::Write;

const MONDES: [shared::terre::Terre; 3] = [shared::terre::JAPON, shared::terre::YOMI, shared::terre::TAKAMA];

fn decrire(dir: &std::path::Path) -> String {
    let mut out = String::new();
    for dim in MONDES {
        let mut w = World::open(11, Some(dir.to_path_buf()), dim);
        let _ = writeln!(out, "monde {dim} graine {} generation {} heure {:?}", w.seed, w.gen, w.time);
        let mut list: Vec<(i32, i32)> = w.saved_chunks().iter().copied().collect();
        list.sort_unstable();
        let mut coffres: Vec<_> = w.chests.iter().map(|(p, s)| format!("coffre {p:?} {s:?}")).collect();
        coffres.sort();
        let mut betes: Vec<_> = w.saved_mobs.iter().map(|m| format!("creature {:?} {:?} vie {:?} age {:?} maitre {:?} porte {:?} {:?} robe {} nom {:?}", m.kind, m.pos, m.hp, m.age, m.owner, m.gear, m.cargo, m.variant, m.name)).collect();
        betes.sort();
        for l in coffres.into_iter().chain(betes) {
            let _ = writeln!(out, "{l}");
        }
        for (cx, cz) in list {
            w.ensure((cx, cz));
            let (mut h, mut g) = (0xcbf2_9ce4_8422_2325u64, 0xcbf2_9ce4_8422_2325u64);
            let mut compte: std::collections::BTreeMap<u32, u32> = Default::default();
            for y in 0..H as i32 {
                for z in 0..16 {
                    for x in 0..16 {
                        let p = [cx * 16 + x, y, cz * 16 + z];
                        let (b, m) = w.get(p).unwrap_or((0, 0));
                        let mix = |h: u64, v: u64| (h ^ v).wrapping_mul(0x100_0000_01b3);
                        h = mix(mix(h, b as u64), m as u64);
                        g = mix(g, w.art(p));
                        *compte.entry(b as u32).or_default() += 1;
                    }
                }
            }
            let _ = writeln!(out, "chunk {cx} {cz} {h:016x} parures {g:016x} {compte:?}");
        }
    }
    let mut joueurs: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    if let Ok(d) = std::fs::read_dir(dir.join("joueurs")) {
        joueurs.extend(d.flatten().map(|e| e.path()));
    }
    joueurs.sort();
    for p in joueurs.into_iter().filter(|p| p.is_file()) {
        if let Some(s) = std::fs::read(&p).ok().and_then(|b| read_player(&b)) {
            let _ = writeln!(out, "joueur {:?} {:?} vie {:?} faim {:?} monde {} xp {} futon {:?} ({}) mort {:?}\n  sac {:?}\n  shinbitsu {:?}", p.file_name(), s.pos, s.hp, s.hunger, s.dim, s.xp, s.home, s.home_dim, s.death, s.inv, s.ender);
        }
    }
    out
}

#[test]
#[ignore = "a lancer sur une copie d'un monde"]
fn temoin() {
    let dir = PathBuf::from(std::env::var("EPICUBE_TEMOIN").expect("EPICUBE_TEMOIN"));
    assert!(!dir.ends_with("saves/monde"), "jamais sur le vrai monde : une copie");
    if std::env::var("EPICUBE_TEMOIN_SAUVER").is_ok() {
        let mut srv = Server::new(11, Some(dir.clone()));
        for dim in MONDES {
            srv.enter(dim);
        }
        srv.enter(shared::terre::JAPON);
        srv.save_all();
    }
    std::fs::write(std::env::var("EPICUBE_TEMOIN_SORTIE").expect("EPICUBE_TEMOIN_SORTIE"), decrire(&dir)).unwrap();
}
