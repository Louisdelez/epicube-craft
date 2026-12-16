//! Le demarrage surveille (ordinateurs) : de quoi savoir ou le jeu s'arrete quand sa fenetre reste blanche,
//! et repartir sans ce qui l'a bloque.
//!
//! - Au lancement, le jeu ecrit `demarrage.txt` a cote de ses sauvegardes ; il l'efface a sa premiere image.
//!   S'il le trouve deja la, le lancement precedent n'a jamais rien montre (bloque, ferme de force) : on
//!   repart en fenetre, sans le plein ecran.
//! - Chaque etape du demarrage, puis chaque etape de la premiere image (`prof::mark`), est retenue ; tant
//!   qu'aucune image n'est montree, un fil de garde dit apres 10, 30 et 60 secondes ou l'on en est. Ces lignes
//!   partent dans le rapport qu'envoie Epicube Hub. `EPICUBE_DEMARRAGE=1` affiche chaque etape et son heure.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const FILE: &str = "demarrage.txt";

static STEP: Mutex<&'static str> = Mutex::new("lancement");
static SHOWN: AtomicBool = AtomicBool::new(false);
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Le temps depuis le debut du demarrage.
fn since() -> Duration {
    START.get_or_init(Instant::now).elapsed()
}

/// L'etape en cours, tant que la premiere image n'est pas montree.
pub fn step(name: &'static str) {
    if SHOWN.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(mut s) = STEP.lock() {
        if *s != name && std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
            println!("Démarrage : {name} à {:.2} s", since().as_secs_f32());
        }
        *s = name;
    }
}

fn current() -> &'static str {
    STEP.lock().map(|s| *s).unwrap_or("?")
}

/// Le debut du demarrage : vrai si le lancement precedent n'a montre aucune image.
pub fn begin() -> bool {
    let stuck = std::path::Path::new(FILE).exists();
    let _ = std::fs::write(FILE, "Epicube Craft démarre ; ce fichier disparaît dès sa première image.\n");
    let _ = since();
    std::thread::Builder::new()
        .name("garde du demarrage".into())
        .spawn(move || {
            for after in [10u64, 30, 60] {
                if let Some(rest) = Duration::from_secs(after).checked_sub(since()) {
                    std::thread::sleep(rest);
                }
                if SHOWN.load(Ordering::Relaxed) {
                    return;
                }
                println!("Démarrage : toujours aucune image après {after} s (étape : {})", current());
            }
        })
        .ok();
    stuck
}

/// La premiere image est montree : le demarrage est reussi.
/// n° 140 : les etapes de l'entree en partie (connexion, accueil, premiers chunks), avec `EPICUBE_DEMARRAGE=1`.
/// Les mesures du demarrage sont-elles demandees (`EPICUBE_DEMARRAGE`) ?
pub fn on() -> bool {
    std::env::var_os("EPICUBE_DEMARRAGE").is_some()
}

pub fn note(what: &str) {
    if std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
        println!("Partie : {what} à {:.2} s", since().as_secs_f32());
    }
}

pub fn shown() {
    if !SHOWN.swap(true, Ordering::Relaxed) {
        let _ = std::fs::remove_file(FILE);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn steps_stop_at_the_first_image() {
        super::step("fenetre");
        assert_eq!(super::current(), "fenetre");
        super::SHOWN.store(true, std::sync::atomic::Ordering::Relaxed);
        super::step("plus tard");
        assert_eq!(super::current(), "fenetre");
    }
}
