//! Epicube Craft sur ordinateur : tout le jeu est dans la bibliotheque, que les versions pour
//! telephone et tablette lancent elles aussi.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// mimalloc : un allocateur plus rapide que celui du systeme pour les nombreuses petites allocations du jeu.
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
    client::run();
}
