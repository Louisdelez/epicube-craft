//! Epicube Craft pour Android : l'activite native charge cette bibliotheque et appelle `android_main`.
//! Tout le jeu est dans le paquet `client`, le meme que sur ordinateur.
#![cfg(target_os = "android")]

use winit::platform::android::activity::AndroidApp;

#[no_mangle]
fn android_main(app: AndroidApp) {
    client::run_android(app);
}
