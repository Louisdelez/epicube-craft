//! Touches du jeu : chaque action a sa touche, que le joueur change dans Parametres -> Controles.
//!
//! Une touche est designee par sa place sur le clavier, pas par la lettre qu'elle porte : « avancer »
//! reste au meme endroit sur un clavier AZERTY (Z) comme QWERTY (W). La lettre affichee est celle que
//! la touche a donnee la derniere fois qu'on l'a enfoncee.
use winit::keyboard::KeyCode;

/// Nombre d'actions.
pub const COUNT: usize = 37;

/// Les actions, dans l'ordre de la page des controles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Sprint,
    Down,
    Inventory,
    Drop,
    Chat,
    Voice,
    Info,
    /// G30 : les effets de spectateur (vue verte du bombyx, yeux de l'araignee, couleurs inversees de l'ombre),
    /// sur = comme Minecraft 26.3 ; le mode de jeu se change par F3 + F4.
    SpectatorFx,
    Borders,
    Friends,
    Camera,
    SwapHands,
    Emaki,
    HideHud,
    Screenshot,
    Fullscreen,
    /// G16 : garder la barre rapide (C + chiffre, en creatif), la recharger (X + chiffre), la camera cinematique.
    SaveBar,
    LoadBar,
    Cinematic,
    /// G21 : les interactions sociales (P), les actions rapides du serveur (G), les contours des joueurs pour un
    /// spectateur (sans touche, comme dans Minecraft).
    Social,
    QuickActions,
    Outlines,
    /// L'extension « Vision nocturne » : allume et eteint la vision (sans effet si l'extension est eteinte).
    NightVision,
    Slot1,
}

/// G21 : une action sans touche (F24, absente des claviers) ; on l'affiche « aucune ».
pub const UNBOUND: KeyCode = KeyCode::F24;

/// (nom dans le fichier de reglages, nom affiche, touche d'origine)
const TABLE: [(&str, &str, KeyCode); COUNT] = [
    ("avancer", "Avancer", KeyCode::KeyW),
    ("reculer", "Reculer", KeyCode::KeyS),
    ("gauche", "Aller à gauche", KeyCode::KeyA),
    ("droite", "Aller à droite", KeyCode::KeyD),
    ("sauter", "Sauter, nager, monter en vol", KeyCode::Space),
    // Comme Minecraft : Ctrl pour courir, Maj pour s'accroupir.
    ("courir", "Courir", KeyCode::ControlLeft),
    ("descendre", "S'accroupir, descendre en vol", KeyCode::ShiftLeft),
    ("inventaire", "Inventaire", KeyCode::KeyE),
    ("jeter", "Jeter l'objet tenu", KeyCode::KeyQ),
    ("chat", "Ouvrir le chat", KeyCode::KeyT),
    ("parler", "Parler au micro", KeyCode::KeyV),
    ("informations", "Informations à l'écran", KeyCode::F3),
    ("effets_spectateur", "Effets de spectateur", KeyCode::Equal),
    ("bordures", "Bordures des chunks", KeyCode::F6),
    ("amis", "Barre des amis", KeyCode::KeyO),
    ("vue", "Changer de vue", KeyCode::F5),
    ("mains", "Échanger les mains", KeyCode::KeyF),
    ("exploits", "Emaki des exploits", KeyCode::KeyL),
    ("interface", "Masquer l'interface", KeyCode::F1),
    ("capture", "Capture d'écran", KeyCode::F2),
    ("plein_ecran", "Plein écran", KeyCode::F11),
    ("barre_garder", "Garder la barre (créatif)", KeyCode::KeyC),
    ("barre_charger", "Charger une barre (créatif)", KeyCode::KeyX),
    ("cinematique", "Caméra cinématique", UNBOUND),
    ("interactions", "Interactions sociales", KeyCode::KeyP),
    ("actions_rapides", "Actions rapides", KeyCode::KeyG),
    ("contours_joueurs", "Contours des joueurs (spectateur)", UNBOUND),
    ("vision_nocturne", "Vision nocturne (extension)", KeyCode::KeyN),
    ("case1", "Barre rapide : case 1", KeyCode::Digit1),
    ("case2", "Barre rapide : case 2", KeyCode::Digit2),
    ("case3", "Barre rapide : case 3", KeyCode::Digit3),
    ("case4", "Barre rapide : case 4", KeyCode::Digit4),
    ("case5", "Barre rapide : case 5", KeyCode::Digit5),
    ("case6", "Barre rapide : case 6", KeyCode::Digit6),
    ("case7", "Barre rapide : case 7", KeyCode::Digit7),
    ("case8", "Barre rapide : case 8", KeyCode::Digit8),
    ("case9", "Barre rapide : case 9", KeyCode::Digit9),
];

#[derive(Clone, PartialEq)]
pub struct Controls {
    keys: [KeyCode; COUNT],
    /// Lettre que porte la touche sur le clavier du joueur, quand on la connait.
    labels: [String; COUNT],
}

impl Default for Controls {
    fn default() -> Self {
        Controls { keys: TABLE.map(|t| t.2), labels: std::array::from_fn(|_| String::new()) }
    }
}

/// Touches que l'on peut donner a une action.
pub fn candidates() -> Vec<KeyCode> {
    use KeyCode::*;
    vec![
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
        Space, Tab, CapsLock, ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight,
        ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Insert, Delete, Home, End, PageUp, PageDown,
        Backquote, Minus, Equal, BracketLeft, BracketRight, Semicolon, Quote, Comma, Period, Slash, Backslash, IntlBackslash,
        Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, NumpadAdd, NumpadSubtract, NumpadMultiply, NumpadDivide, NumpadDecimal,
    ]
}

/// Une touche peut-elle servir a une action ? (Echap et Entree gardent leur role dans les menus.)
pub fn bindable(key: KeyCode) -> bool {
    candidates().contains(&key)
}

/// Nom d'une touche d'apres sa place sur le clavier.
pub fn place_name(key: KeyCode) -> String {
    use KeyCode::*;
    let fixed = match key {
        UNBOUND => "aucune",
        Space => "Espace",
        Tab => "Tab",
        CapsLock => "Verr. maj",
        ShiftLeft => "Maj gauche",
        ShiftRight => "Maj droite",
        ControlLeft => "Ctrl gauche",
        ControlRight => "Ctrl droite",
        AltLeft => "Alt gauche",
        AltRight => "Alt droite",
        ArrowUp => "Flèche haut",
        ArrowDown => "Flèche bas",
        ArrowLeft => "Flèche gauche",
        ArrowRight => "Flèche droite",
        Insert => "Inser",
        Delete => "Suppr",
        Home => "Début",
        End => "Fin",
        PageUp => "Page haut",
        PageDown => "Page bas",
        _ => "",
    };
    if !fixed.is_empty() {
        return fixed.to_string();
    }
    let raw = format!("{key:?}");
    for (prefix, shown) in [("Key", ""), ("Digit", ""), ("Numpad", "Pavé ")] {
        if let Some(rest) = raw.strip_prefix(prefix) {
            return format!("{shown}{rest}");
        }
    }
    raw
}

impl Controls {
    pub fn key(&self, act: Act) -> KeyCode {
        self.keys[act as usize]
    }

    /// Touche de la case `n` de la barre rapide (0 a 8).
    pub fn slot(&self, n: usize) -> KeyCode {
        self.keys[Act::Slot1 as usize + n.min(8)]
    }

    /// Case de la barre rapide que cette touche choisit.
    pub fn slot_of(&self, key: KeyCode) -> Option<usize> {
        (0..9).find(|n| self.slot(*n) == key)
    }

    pub fn title(index: usize) -> &'static str {
        TABLE[index].1
    }

    /// Ce qu'on affiche pour la touche d'une action : la lettre du clavier du joueur, sinon sa place.
    pub fn shown(&self, index: usize) -> String {
        let label = &self.labels[index];
        // Une lettre ou un chiffre appris ; les touches sans caractere gardent leur nom.
        if !label.is_empty() && place_name(self.keys[index]).chars().count() <= 2 {
            return label.clone();
        }
        place_name(self.keys[index])
    }

    pub fn shown_for(&self, act: Act) -> String {
        self.shown(act as usize)
    }

    /// Donne une touche a une action. `label` : la lettre qu'elle a produite, si elle en produit une.
    pub fn set(&mut self, index: usize, key: KeyCode, label: Option<&str>) {
        self.keys[index] = key;
        self.labels[index] = label.unwrap_or("").to_string();
    }

    /// Retient la lettre que porte une touche, quand le joueur vient de l'enfoncer.
    pub fn learn(&mut self, key: KeyCode, label: &str) {
        for i in 0..COUNT {
            if self.keys[i] == key && self.labels[i] != label {
                self.labels[i] = label.to_string();
            }
        }
    }

    /// Deux actions partagent-elles cette touche ?
    pub fn clash(&self, index: usize) -> bool {
        self.keys[index] != UNBOUND && (0..COUNT).any(|i| i != index && self.keys[i] == self.keys[index])
    }

    pub fn is_default(&self) -> bool {
        (0..COUNT).all(|i| self.keys[i] == TABLE[i].2)
    }

    pub fn reset(&mut self) {
        *self = Controls::default();
    }

    /// Lit une ligne du fichier de reglages : « touche_avancer=KeyW|Z ». Faux si ce n'en est pas une.
    pub fn parse(&mut self, name: &str, value: &str) -> bool {
        // La version des touches par defaut est lue par les reglages (voir `upgrade`).
        if name == "touches_version" {
            return true;
        }
        let Some(index) = name.strip_prefix("touche_").and_then(|n| TABLE.iter().position(|t| t.0 == n)) else { return false };
        let (code, label) = value.split_once('|').unwrap_or((value, ""));
        if let Some(key) = candidates().into_iter().find(|k| format!("{k:?}") == code) {
            self.keys[index] = key;
            self.labels[index] = label.chars().filter(|c| !c.is_control()).take(3).collect();
        }
        true
    }

    /// Lignes a ecrire dans le fichier de reglages (avec la version des touches par defaut).
    pub fn to_text(&self) -> String {
        let keys: String = (0..COUNT).map(|i| format!("touche_{}={:?}|{}\n", TABLE[i].0, self.keys[i], self.labels[i])).collect();
        format!("touches_version=3\n{keys}")
    }

    /// Un fichier de reglages d'avant la version 2 qui garde les anciennes touches par defaut (Maj pour
    /// courir, Ctrl pour s'accroupir) passe a celles de Minecraft (Ctrl pour courir, Maj pour s'accroupir).
    pub fn upgrade(&mut self, version: u32) {
        // G30 : la camera cinematique n'a plus de touche par defaut (comme Minecraft) ; l'ancienne F8 s'en va.
        let cine = Act::Cinematic as usize;
        if version < 3 && self.keys[cine] == KeyCode::F8 {
            self.keys[cine] = UNBOUND;
            self.labels[cine].clear();
        }
        let (run, down) = (Act::Sprint as usize, Act::Down as usize);
        if version < 2 && self.keys[run] == KeyCode::ShiftLeft && self.keys[down] == KeyCode::ControlLeft {
            self.keys.swap(run, down);
            self.labels.swap(run, down);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_survive_the_settings_file() {
        let mut c = Controls::default();
        assert_eq!((c.key(Act::Forward), c.slot(8), c.slot_of(KeyCode::Digit3)), (KeyCode::KeyW, KeyCode::Digit9, Some(2)));
        assert_eq!((c.shown_for(Act::Forward), c.shown_for(Act::Sprint), c.shown_for(Act::Info)), ("W".to_string(), "Ctrl gauche".to_string(), "F3".to_string()));
        // Comme Minecraft : F1 masque l'interface, F2 prend une capture, F11 passe en plein ecran.
        assert_eq!((c.key(Act::HideHud), c.key(Act::Screenshot), c.key(Act::Fullscreen)), (KeyCode::F1, KeyCode::F2, KeyCode::F11));
        assert!((0..COUNT).all(|i| !c.clash(i)), "deux actions par defaut sur la meme touche");
        // Les anciennes touches par defaut passent a celles de Minecraft, une fois.
        let mut old = Controls::default();
        old.set(Act::Sprint as usize, KeyCode::ShiftLeft, None);
        old.set(Act::Down as usize, KeyCode::ControlLeft, None);
        old.upgrade(1);
        assert_eq!((old.key(Act::Sprint), old.key(Act::Down)), (KeyCode::ControlLeft, KeyCode::ShiftLeft));
        old.set(Act::Sprint as usize, KeyCode::ShiftLeft, None);
        old.set(Act::Down as usize, KeyCode::ControlLeft, None);
        old.upgrade(2);
        assert_eq!(old.key(Act::Sprint), KeyCode::ShiftLeft, "un choix fait apres la version 2 reste");
        // Sur un clavier AZERTY, la touche « avancer » porte un Z : on l'apprend quand elle est enfoncee.
        c.learn(KeyCode::KeyW, "Z");
        assert_eq!(c.shown_for(Act::Forward), "Z");
        c.set(Act::Jump as usize, KeyCode::KeyF, Some("F"));
        c.set(Act::Inventory as usize, KeyCode::KeyF, Some("F"));
        assert!(c.clash(Act::Jump as usize) && !c.clash(Act::Forward as usize) && !c.is_default());
        let mut back = Controls::default();
        for line in c.to_text().lines() {
            let (k, v) = line.split_once('=').unwrap();
            assert!(back.parse(k, v));
        }
        assert!(back == c);
        assert!(!back.parse("volume", "1"));
        // Une ligne illisible laisse la touche d'origine.
        assert!(back.parse("touche_chat", "N'importe quoi"));
        assert_eq!(back.key(Act::Chat), KeyCode::KeyT);
        assert!(!bindable(KeyCode::Escape) && bindable(KeyCode::KeyG));
        back.reset();
        assert!(back.is_default());
    }
}
