//! Serveur dedie Epicube Craft.
//! Usage : epicube-craft-server [--port 25600] [--seed 1337] [--world monde] [--comptes obligatoires|facultatifs]
//!         [--nom "Mon serveur"] [--mode survie] [--etiquettes pvp,francais] [--joueurs 20] [--prive] [--sans-annuaire]
//! Le serveur s'inscrit a l'annuaire d'Epicube Hub : les joueurs le trouvent dans l'ecran Multijoueur.
//! Les regles d'entree (comptes des joueurs) sont lues dans comptes.txt, a cote du serveur.
//! Ctrl+C sauvegarde le monde puis arrete le serveur.
use std::net::TcpListener;
use std::path::PathBuf;

/// mimalloc : un allocateur plus rapide que celui du systeme.
#[global_allocator]
static ALLOCATEUR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// n° 106 a 108 de l'audit Horizon : les reglages de mimalloc. La memoire liberee est rendue au systeme tout de
/// suite et n'est engagee qu'a l'usage (moins de memoire au repos, meme vitesse) ; `EPICUBE_MEMOIRE_MAX` (en Mo)
/// plafonne la memoire du programme, comme `-Xmx`. Voir aussi `shared::memoire`.
mod reglages_memoire {
    use std::os::raw::{c_int, c_long};

    extern "C" {
        fn mi_option_get(option: c_int) -> c_long;
        fn mi_option_set(option: c_int, value: c_long);
        fn mi_collect(force: bool);
        fn mi_reserve_os_memory(size: usize, commit: bool, allow_large: bool) -> c_int;
    }

    // Les numeros des reglages de mimalloc 3 (`mi_option_e` dans mimalloc.h).
    const ARENA_EAGER_COMMIT: c_int = 4;
    const PURGE_DELAY: c_int = 15;
    const DISALLOW_OS_ALLOC: c_int = 17;
    const PAGE_COMMIT_ON_DEMAND: c_int = 40;

    pub fn regler() {
        // SAFETY : fonctions de mimalloc, l'allocateur de ce programme ; les reglages se changent a tout moment.
        unsafe {
            // Un autre mimalloc (numeros changes) : on garde ses reglages. Par defaut, 10 ms avant de rendre.
            if mi_option_get(PURGE_DELAY) == 10 {
                mi_option_set(PURGE_DELAY, 0);
                mi_option_set(ARENA_EAGER_COMMIT, 0);
                mi_option_set(PAGE_COMMIT_ON_DEMAND, 1);
            }
            if let Some(mo) = std::env::var("EPICUBE_MEMOIRE_MAX").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&m| m >= 256) {
                if mi_reserve_os_memory(mo << 20, false, false) == 0 {
                    mi_option_set(DISALLOW_OS_ALLOC, 1);
                }
            }
        }
        shared::memoire::brancher(|| unsafe { mi_collect(true) });
        // n° 107 : un fil au repos rend ce qu'il garde de libre (son seul tas, sans forcer).
        shared::memoire::brancher_fil(|| unsafe { mi_collect(false) });
    }
}

fn main() {
    reglages_memoire::regler();
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let port: u16 = arg("--port").and_then(|s| s.parse().ok()).unwrap_or(shared::DEFAULT_PORT);
    let seed: u32 = arg("--seed").and_then(|s| s.parse().ok()).unwrap_or(1337);
    let dir = PathBuf::from("saves").join(arg("--world").unwrap_or_else(|| "serveur".to_string()));

    // Comptes : le fichier a cote du serveur, cree avec ses explications s'il manque.
    let mut accounts = match std::fs::read_to_string(server::accounts::FILE) {
        Ok(text) => server::accounts::Accounts::parse(&text),
        Err(_) => {
            let _ = std::fs::write(server::accounts::FILE, server::accounts::Accounts::template());
            server::accounts::Accounts::open()
        }
    };
    if let Some(v) = arg("--comptes") {
        accounts.required = v.starts_with("oblig");
    }
    if let Some(problem) = accounts.problem() {
        eprintln!("Reglages des comptes ({}) : {problem}.", server::accounts::FILE);
        std::process::exit(1);
    }
    let entry = match (accounts.required, accounts.key.is_some()) {
        (true, _) => "comptes obligatoires",
        (false, true) => "comptes facultatifs",
        (false, false) => "sans verification des comptes (aucune cle du service de comptes)",
    };

    // Le pays de depart d'un monde neuf (a defaut, la ligne `pays=` de ses regles, sinon le hasard).
    if let Some(mot) = arg("--pays") {
        match server::demander_pays(&dir, &mot) {
            Ok(dire) => dire.into_iter().for_each(|d| eprintln!("--pays : {d}.")),
            Err(e) => {
                eprintln!("--pays : {e}.");
                std::process::exit(1);
            }
        }
    }

    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Impossible d'ouvrir le port {port} : {e}");
            std::process::exit(1);
        }
    };
    // Mods : tout ce qui se trouve dans le dossier mods, a cote du serveur.
    let (mut mods, problems) = shared::mods::load_mods(std::path::Path::new(shared::mods::DIR));
    for p in problems {
        eprintln!("Mod ignoré - {p}");
    }
    // Plugins : le dossier plugins, a cote du serveur. Ils ne tournent qu'ici et ne partent jamais chez les joueurs.
    let (plugins, problems) = shared::mods::load_plugins(std::path::Path::new(shared::mods::PLUGINS));
    for p in problems {
        eprintln!("Plugin ignoré - {p}");
    }
    mods.extend(plugins);
    let flag = |name: &str| args.iter().any(|a| a == name);
    let mode = arg("--mode").unwrap_or_else(|| "survie".to_string());
    let party = server::party::Party {
        name: arg("--nom").unwrap_or_else(|| "Serveur Epicube Craft".to_string()),
        mode_name: arg("--nom-du-mode").unwrap_or_else(|| {
            let mut c = mode.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }),
        mode,
        tags: arg("--etiquettes").map(|t| t.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default(),
        max_players: arg("--joueurs").and_then(|s| s.parse().ok()).unwrap_or(20),
        host_name: String::new(),
        // Un serveur dedie prive figure dans l'annuaire avec son cadenas ; « --sans-annuaire » l'en retire.
        private: flag("--prive"),
        host: None,
        token: None,
        annuaire: if flag("--sans-annuaire") { String::new() } else { server::party::annuaire() },
        relay: None,
    };
    let mut handle = match server::start_party(listener, seed, Some(dir.clone()), accounts, mods, party) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Impossible de demarrer le serveur : {e}");
            std::process::exit(1);
        }
    };
    println!("Serveur Epicube Craft en ecoute sur le port {port} - monde : {} - {entry}", dir.display());
    let stop = handle.stopper();
    if let Err(e) = ctrlc::set_handler(move || {
        println!("Arret demande, sauvegarde...");
        stop();
    }) {
        eprintln!("Ctrl+C ne sauvegardera pas le monde : {e}");
    }
    handle.wait();
    println!("Monde sauvegarde. Au revoir.");
}
