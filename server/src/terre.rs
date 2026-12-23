//! Le service Terre, a part (lot J7 du plan Terre) : voir `server::planete::service` et `docs/plan-terre/service.md`.
//! Usage : epicube-craft-terre [--port 25680] [--ecoute 127.0.0.1] [--recette <dossier>/v1] [--horizon <dossier>/v1]
//!         [--fils 8]
//! La cle que donnent les serveurs de partie se lit dans `EPICUBE_TERRE_CLE`. Ctrl+C l'arrete : il n'a rien a sauver.
use std::net::TcpListener;
use std::path::PathBuf;

/// mimalloc : un allocateur plus rapide que celui du systeme.
#[global_allocator]
static ALLOCATEUR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--aide" || a == "--help") {
        println!("epicube-craft-terre [--port 25680] [--ecoute 127.0.0.1] [--recette <dossier>/v1] [--horizon <dossier>/v1] [--fils 8]");
        return;
    }
    let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let var = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
    let finir = |m: String| -> ! {
        eprintln!("{m}");
        std::process::exit(1);
    };
    let port: u16 = arg("--port").and_then(|p| p.parse().ok()).unwrap_or(25680);
    let ecoute = arg("--ecoute").unwrap_or_else(|| "127.0.0.1".into());
    let fils = arg("--fils").and_then(|f| f.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    let Some(recette) = arg("--recette").or_else(|| var("EPICUBE_RECETTE")).map(PathBuf::from) else { finir("Où est la recette ? --recette <dossier>/v1".into()) };
    let horizon = arg("--horizon").or_else(|| var("EPICUBE_HORIZON")).map(PathBuf::from).unwrap_or_default();
    let cle = var("EPICUBE_TERRE_CLE");
    if cle.is_none() && ecoute != "127.0.0.1" {
        eprintln!("Attention : sans EPICUBE_TERRE_CLE, n'importe qui peut faire calculer des cubes a ce service.");
    }
    let service = server::planete::service::ServiceTerre::ouvrir(&recette, horizon, cle, fils).unwrap_or_else(|e| finir(format!("{} : {e}", recette.display())));
    let l = TcpListener::bind((ecoute.as_str(), port)).unwrap_or_else(|e| finir(format!("Impossible d'ouvrir {ecoute}:{port} : {e}")));
    println!("Le service Terre ecoute sur {ecoute}:{port} ({fils} calculs a la fois), recette {}", recette.display());
    service.servir(l);
}
