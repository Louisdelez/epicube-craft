//! Un joueur rejoint un serveur qui a des mods : il les recoit par la connexion du jeu, puis il entre.
use commun::Ligne;
use shared::mods::{hash_of, load_dir, Pack};
use shared::proto::{ClientMsg, ServerMsg, PROTOCOL_VERSION};
use std::net::TcpListener;
use std::path::Path;
use std::time::{Duration, Instant};

mod commun;

fn wait<T>(ligne: &mut Ligne, what: &str, mut pick: impl FnMut(ServerMsg) -> Option<T>) -> T {
    // Large : les machines de compilation lentes (Mac Intel de GitHub) chargent les mods en plusieurs secondes.
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        let Some(msg) = ligne.lire() else { continue };
        if let Some(v) = pick(msg) {
            return v;
        }
    }
    panic!("jamais recu : {what}");
}

#[test]
fn mods_are_downloaded_on_join() {
    let (packs, problems) = load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../exemples/mods"));
    assert!(problems.is_empty(), "{problems:?}");
    assert!(packs.iter().any(|p| p.manifest.id == "bienvenue"));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut srv = server::start_with_mods(listener, 1337, None, server::accounts::Accounts::default(), packs.clone()).unwrap();

    let mut ligne = Ligne::ouvrir(port);
    ligne.dire(&ClientMsg::Hello { version: PROTOCOL_VERSION, name: "Aki".into(), view: 2, account: None, platform: 0 });
    // Le serveur annonce ses mods avant de laisser entrer.
    let infos = wait(&mut ligne, "Mods", |m| match m {
        ServerMsg::Mods { mods, .. } => Some(mods),
        ServerMsg::Welcome { .. } => panic!("entre sans avoir recu les mods"),
        _ => None,
    });
    assert_eq!(infos.len(), packs.len());
    // Chaque mod arrive par morceaux ; l'archive recue est exactement celle annoncee.
    for info in &infos {
        let mut bytes: Vec<u8> = Vec::new();
        while bytes.len() < info.size as usize {
            ligne.dire(&ClientMsg::ModWant { hash: info.hash, offset: bytes.len() as u32 });
            let data = wait(&mut ligne, "ModPart", |m| match m {
                ServerMsg::ModPart { hash, offset, total, data } if hash == info.hash && offset as usize == bytes.len() && total == info.size => Some(data),
                _ => None,
            });
            assert!(!data.is_empty());
            bytes.extend(data);
        }
        assert_eq!(hash_of(&bytes), info.hash);
        assert_eq!(Pack::from_zip(bytes).unwrap().manifest.id, info.id);
    }
    ligne.dire(&ClientMsg::ModsReady);
    wait(&mut ligne, "Welcome", |m| matches!(m, ServerMsg::Welcome { .. }).then_some(()));
    // Le mod en Go salue le nouveau venu, et sa commande repond.
    wait(&mut ligne, "salut du mod", |m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("bienvenue")).then_some(()));
    ligne.dire(&ClientMsg::Chat { text: "/soin".into() });
    wait(&mut ligne, "reponse de /soin", |m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("guéri")).then_some(()));
    srv.stop();
    shared::mods::clear_content();
}
