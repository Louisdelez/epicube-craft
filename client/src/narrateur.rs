//! G21 : le narrateur (le Narrator de Minecraft) : une voix lit l'écran.
//! - quatre modes, que Ctrl + B fait tourner et qu'annonce la voix : désactivé, tout, le chat seulement, le système
//!   seulement (les écrans et ce que la souris survole) ;
//! - « chat » : chaque ligne reçue est lue (« Ren dit bonjour ») ; « système » : le titre d'un écran à son ouverture,
//!   puis le bouton, l'interrupteur ou le curseur que la souris survole, une fois, quand il change ;
//! - une phrase du système coupe la précédente ; celles du chat attendent leur tour.
//!
//! La voix est celle de la machine : `say` sur macOS, la synthèse vocale de Windows (System.Speech), `spd-say` ou
//! `espeak` sous Linux, `speechSynthesis` dans un navigateur.
use std::cell::RefCell;
use std::collections::VecDeque;

/// Les modes, dans l'ordre où Ctrl + B les fait tourner (NarratorStatus).
pub const OFF: u8 = 0;
pub const ALL: u8 = 1;
pub const CHAT: u8 = 2;
pub const SYSTEM: u8 = 3;
pub const MODES: [&str; 4] = ["désactivé", "tout", "chat", "système"];

#[derive(Default)]
struct Voice {
    mode: u8,
    /// La dernière chose survolée, et le dernier écran annoncé, pour ne les lire qu'une fois.
    hovered: String,
    shown: String,
    /// Les lignes du chat qui attendent leur tour.
    queue: VecDeque<String>,
    #[cfg(not(target_arch = "wasm32"))]
    child: Option<std::process::Child>,
}

thread_local! {
    static VOICE: RefCell<Voice> = RefCell::new(Voice::default());
}

/// Le mode suivant (Ctrl + B), annoncé par la voix même quand il la coupe.
pub fn cycle(mode: u8) -> u8 {
    let next = (mode + 1) % MODES.len() as u8;
    set_mode(next);
    speak_now(&format!("Narrateur : {}", MODES[next as usize]));
    next
}

pub fn set_mode(mode: u8) {
    VOICE.with(|v| {
        let mut v = v.borrow_mut();
        v.mode = mode.min(SYSTEM);
        if v.mode == OFF {
            v.queue.clear();
        }
    });
}

pub fn mode() -> u8 {
    VOICE.with(|v| v.borrow().mode)
}

/// Une ligne du chat : lue en mode « tout » ou « chat », après les précédentes.
pub fn chat(line: &str) {
    if matches!(mode(), ALL | CHAT) {
        VOICE.with(|v| {
            let mut v = v.borrow_mut();
            v.queue.push_back(line.to_string());
            while v.queue.len() > 8 {
                v.queue.pop_front();
            }
        });
    }
}

/// Le titre de l'écran ouvert (appelé à chaque image ; vide en jeu) : lu une fois, en mode « tout » ou « système »,
/// à la place de ce qui se disait.
pub fn screen(title: &str) {
    let fresh = VOICE.with(|v| {
        let mut v = v.borrow_mut();
        if v.shown == title {
            false
        } else {
            v.shown = title.to_string();
            v.hovered.clear();
            true
        }
    });
    if fresh && !title.is_empty() && matches!(mode(), ALL | SYSTEM) {
        speak_now(title);
    }
}

/// Ce que la souris survole (un bouton, un interrupteur, un curseur) : lu une fois, quand il change.
pub fn hover(label: &str) {
    if !matches!(mode(), ALL | SYSTEM) {
        return;
    }
    let fresh = VOICE.with(|v| {
        let mut v = v.borrow_mut();
        if v.hovered == label {
            false
        } else {
            v.hovered = label.to_string();
            true
        }
    });
    if fresh {
        speak_now(label);
    }
}

/// À chaque image : la ligne suivante du chat quand la voix s'est tue.
pub fn tick() {
    if mode() == OFF || busy() {
        return;
    }
    if let Some(line) = VOICE.with(|v| v.borrow_mut().queue.pop_front()) {
        start(&line);
    }
}

/// Ce que les lettres de couleur (« § » et un code) deviennent à l'oral : rien.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut skip = false;
    for c in text.chars() {
        if skip {
            skip = false;
        } else if c == '§' {
            skip = true;
        } else {
            out.push(c);
        }
    }
    out
}

fn speak_now(text: &str) {
    stop();
    start(text);
}

#[cfg(not(target_arch = "wasm32"))]
fn busy() -> bool {
    VOICE.with(|v| {
        let mut v = v.borrow_mut();
        match v.child.as_mut() {
            Some(c) => match c.try_wait() {
                Ok(None) => true,
                _ => {
                    v.child = None;
                    false
                }
            },
            None => false,
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn stop() {
    VOICE.with(|v| {
        if let Some(mut c) = v.borrow_mut().child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    });
}

/// Lance la voix de la machine. Le texte passe en argument ou par une variable d'environnement, jamais dans une
/// ligne de commande interprétée.
#[cfg(not(target_arch = "wasm32"))]
fn start(text: &str) {
    use std::process::{Command, Stdio};
    let text = plain(text);
    if text.trim().is_empty() {
        return;
    }
    let mut cmd = if cfg!(target_os = "macos") {
        let mut c = Command::new("say");
        c.arg("--").arg(&text);
        c
    } else if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", "Add-Type -AssemblyName System.Speech; (New-Object System.Speech.Synthesis.SpeechSynthesizer).Speak($env:EPICUBE_NARRATEUR)"]);
        c.env("EPICUBE_NARRATEUR", &text);
        c
    } else {
        let mut c = Command::new("spd-say");
        c.args(["-w", "--"]).arg(&text);
        c
    };
    let child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().or_else(|e| {
        if cfg!(target_os = "linux") {
            Command::new("espeak").arg("--").arg(&text).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        } else {
            Err(e)
        }
    });
    if let Ok(c) = child {
        VOICE.with(|v| v.borrow_mut().child = Some(c));
    }
}

#[cfg(target_arch = "wasm32")]
fn synth() -> Option<wasm_bindgen::JsValue> {
    let global = js_sys::global();
    js_sys::Reflect::get(&global, &"speechSynthesis".into()).ok().filter(|s| !s.is_undefined())
}

#[cfg(target_arch = "wasm32")]
fn busy() -> bool {
    synth().and_then(|s| js_sys::Reflect::get(&s, &"speaking".into()).ok()).and_then(|b| b.as_bool()).unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn call(name: &str, arg: Option<&wasm_bindgen::JsValue>) {
    use wasm_bindgen::JsCast;
    let Some(s) = synth() else { return };
    let Some(f) = js_sys::Reflect::get(&s, &name.into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()) else { return };
    let _ = match arg {
        Some(a) => f.call1(&s, a),
        None => f.call0(&s),
    };
}

#[cfg(target_arch = "wasm32")]
fn stop() {
    call("cancel", None);
}

#[cfg(target_arch = "wasm32")]
fn start(text: &str) {
    use wasm_bindgen::JsCast;
    let text = plain(text);
    if text.trim().is_empty() {
        return;
    }
    let global = js_sys::global();
    let Some(ctor) = js_sys::Reflect::get(&global, &"SpeechSynthesisUtterance".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()) else { return };
    let args = js_sys::Array::of1(&text.into());
    if let Ok(u) = js_sys::Reflect::construct(&ctor, &args) {
        let _ = js_sys::Reflect::set(&u, &"lang".into(), &"fr-FR".into());
        call("speak", Some(&u));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_narrator_cycles_and_filters() {
        assert_eq!(plain("§cRen§r dit bonjour"), "Ren dit bonjour");
        set_mode(OFF);
        chat("personne ne l'entend");
        assert!(VOICE.with(|v| v.borrow().queue.is_empty()));
        set_mode(CHAT);
        chat("Ren dit bonjour");
        assert_eq!(VOICE.with(|v| v.borrow().queue.len()), 1);
        // Le mode « chat » ne lit pas les écrans.
        hover("Retour");
        assert!(VOICE.with(|v| v.borrow().hovered.is_empty()));
        set_mode(OFF);
        assert!(VOICE.with(|v| v.borrow().queue.is_empty()));
        assert_eq!(MODES.len(), 4);
    }
}
