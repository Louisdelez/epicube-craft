//! Epicube Craft sur ordinateur : tout le jeu est dans la bibliotheque, que les versions pour
//! telephone et tablette lancent elles aussi.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    client::run();
}
