//! Mon plugin : un modèle de plugin en Rust. Un plugin ne vit que sur le serveur : les joueurs n'ont rien à
//! installer et ne le reçoivent pas. Il change les règles et le déroulement (accueil, chat, commandes,
//! événements), mais n'ajoute ni bloc, ni objet, ni écran : c'est le rôle d'un mod.
//!
//! Pour la plupart des plugins, Go suffit et se construit plus simplement (voir modeles/plugin-go) ; Rust sert
//! quand il faut beaucoup de calcul ou reprendre du code Rust existant.
//!
//! Il se range dans le dossier plugins du serveur (le dossier, ou son archive .zip). Sa configuration,
//! config.json, est recopiée au premier lancement dans plugins/config/mon-plugin-rust.json, où l'administrateur
//! la change sans toucher au plugin. Construire : ./construire.sh (ou construire.bat sous Windows), qui fait
//! plugin.wasm. Tout ce que l'on peut appeler est décrit dans docs/plugins.md.
use epicube_mod::server::*;

epicube_mod::start!(init);

fn init() {
    // La configuration se lit au démarrage (et se relit à chaque lancement du serveur).
    let accueil = config::text("accueil", "Bienvenue, {joueur} !");
    let interdits: Vec<String> = config::list("mots_interdits").iter().map(|m| m.to_lowercase()).filter(|m| !m.is_empty()).collect();
    let ops_seulement = config::bool("annonce_ops_seulement", true);

    on_join(move |p| p.tell(&accueil.replace("{joueur}", &p.name)));

    // Rendre false : le message n'est pas diffusé.
    on_chat(move |p, text| {
        let low = text.to_lowercase();
        if interdits.iter().any(|m| low.contains(m.as_str())) {
            p.tell("Ce mot n'est pas permis ici.");
            return false;
        }
        true
    });

    command("annonce", "Affiche un message au centre de l'écran de tous", move |p, args| {
        if ops_seulement && !p.is_op() {
            return Some("Réservé aux opérateurs.".into());
        }
        if args.trim().is_empty() {
            return Some("Usage : /annonce <message>".into());
        }
        announce(args);
        // Les autres mods et plugins peuvent l'écouter (on_event).
        emit("mon-plugin-rust:annonce", args);
        None
    });
}
