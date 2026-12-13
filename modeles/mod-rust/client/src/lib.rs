//! Mon mod, côté écran : le compte des minerais d'ambre cassés, en haut à gauche.
use epicube_mod::client::*;
use std::cell::Cell;

epicube_mod::start!(init);

thread_local! {
    static MINED: Cell<u32> = const { Cell::new(0) };
}

fn init() {
    // Les messages du côté serveur (Player::send).
    on_message(|name, data| {
        if name == "mines" {
            MINED.with(|m| m.set(data.parse().unwrap_or(0)));
        }
    });

    // À chaque image : l'icône de l'ambre et le compte, sous le compteur d'images.
    on_hud(|| {
        let n = MINED.with(|m| m.get());
        if n == 0 {
            return;
        }
        let text = n.to_string();
        draw::rect(2.0, 18.0, draw::text_width(&text) + 22.0, 14.0, [0.0, 0.0, 0.0, 0.45]);
        draw::icon(4.0, 19.0, 12.0, "mon-mod-rust:ambre");
        draw::text(19.0, 21.0, &text, [0.95, 0.75, 0.2, 1.0]);
    });
}
