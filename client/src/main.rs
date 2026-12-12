//! Epicube Craft sur ordinateur : tout le jeu est dans la bibliotheque, que les versions pour
//! telephone et tablette lancent elles aussi.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// mimalloc : un allocateur plus rapide que celui du systeme pour les nombreuses petites allocations du jeu.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[global_allocator]
static ALLOCATEUR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    client::run();
}
