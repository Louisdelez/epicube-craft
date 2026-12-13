//! Mon extension : un modèle d'extension en Rust. Elle dessine par-dessus le jeu, chez vous seulement. Le
//! serveur n'en sait rien ; elle marche dans toutes les parties, en solo comme en ligne.
//!
//! Pour la plupart des extensions, Go suffit et se construit plus simplement (voir modeles/extension-go) ; Rust
//! sert quand il faut beaucoup de calcul à chaque image.
//!
//! Modifiez ce fichier, lancez construire.sh (ou construire.bat sous Windows) pour refaire extension.wasm, copiez
//! le dossier dans extensions, puis Paramètres -> Extensions -> Recharger. Tout ce que l'on peut appeler est décrit
//! dans docs/extensions.md.
use epicube_mod::client::extension::*;
use epicube_mod::client::*;

epicube_mod::start!(init);

fn two(v: u32) -> String {
    format!("{v:02}")
}

fn init() {
    // L'événement « hud » arrive à chaque image : on y dessine.
    on_hud(|| {
        let (_, h) = draw::screen();
        // L'heure du jeu, en bas à gauche, au-dessus du chat.
        let t = game_time();
        let mut text = format!("{}:{}", two(t as u32), two((t.fract() * 60.0) as u32));
        // Un réglage de l'extension (la roue à côté de son interrupteur), déclaré dans extension.json.
        if flag("secondes") {
            text += &format!(":{}", two(((t * 3600.0) % 60.0) as u32));
        }
        draw::rect(2.0, h - 44.0, draw::text_width(&text) + 6.0, 11.0, [0.0, 0.0, 0.0, 0.45]);
        draw::text(5.0, h - 42.0, &text, [1.0, 0.92, 0.7, 1.0]);
    });

    // Une touche enfoncée en jeu : son nom (« KeyK », « Digit1 », « F7 »...).
    on_key(|key| {
        if key == "KeyK" {
            let (hp, max) = health();
            chat(&format!("Il me reste {} points de vie sur {}.", hp as u32, max as u32));
        }
    });
}
