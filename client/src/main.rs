//! Epicube Craft sur ordinateur : tout le jeu est dans la bibliotheque, que les versions pour
//! telephone et tablette lancent elles aussi.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// mimalloc : un allocateur plus rapide que celui du systeme pour les nombreuses petites allocations du jeu.
#[global_allocator]
static ALLOCATEUR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    client::run();
}
