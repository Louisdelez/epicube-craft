//! Touches du jeu : chaque action a sa touche, que le joueur change dans Parametres -> Controles.
//!
//! Une touche est designee par sa place sur le clavier, pas par la lettre qu'elle porte : « avancer »
//! reste au meme endroit sur un clavier AZERTY (Z) comme QWERTY (W). La lettre affichee est celle que
//! la touche a donnee la derniere fois qu'on l'a enfoncee.
use winit::keyboard::KeyCode;

/// Nombre d'actions.
pub const COUNT: usize = 40;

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
    /// L'encyclopedie de la Terre : elements, mineraux, especes.
    Encyclopedie,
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
    /// La carte de ce que l'on a parcouru, et un repere la ou l'on est (`minimap`).
    Plan,
    Repere,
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
    ("exploits", "Exploits", KeyCode::KeyL),
    ("encyclopedie", "Encyclopédie", KeyCode::KeyJ),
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
    ("carte", "Carte", KeyCode::KeyM),
    ("repere", "Poser un repère", KeyCode::KeyB),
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
    /// Vague 6 : les touches combinees (Amecs) : Ctrl, Maj, Alt a tenir avec la touche (`CTRL`, `SHIFT`, `ALT`).
    mods: [u8; COUNT],
}

pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;

/// Les touches que prend une action combinee : absentes des claviers, le jeu les enfonce lui-meme quand la
/// combinaison l'est (`combine`). Onze au plus.
const VIRTUAL: [KeyCode; 11] = [
    KeyCode::F13,
    KeyCode::F14,
    KeyCode::F15,
    KeyCode::F16,
    KeyCode::F17,
    KeyCode::F18,
    KeyCode::F19,
    KeyCode::F20,
    KeyCode::F21,
    KeyCode::F22,
    KeyCode::F23,
];

/// Les modificateurs tenus.
pub fn held_mods(keys: &std::collections::HashSet<KeyCode>) -> u8 {
    let on = |a: KeyCode, b: KeyCode| keys.contains(&a) || keys.contains(&b);
    (on(KeyCode::ControlLeft, KeyCode::ControlRight) as u8 * CTRL)
        | (on(KeyCode::ShiftLeft, KeyCode::ShiftRight) as u8 * SHIFT)
        | (on(KeyCode::AltLeft, KeyCode::AltRight) as u8 * ALT)
}

pub fn is_modifier(k: KeyCode) -> bool {
    matches!(k, KeyCode::ControlLeft | KeyCode::ControlRight | KeyCode::ShiftLeft | KeyCode::ShiftRight | KeyCode::AltLeft | KeyCode::AltRight)
}

fn mods_name(m: u8) -> String {
    [(CTRL, "Ctrl + "), (SHIFT, "Maj + "), (ALT, "Alt + ")].iter().filter(|(b, _)| m & b != 0).map(|(_, n)| *n).collect()
}

impl Default for Controls {
    fn default() -> Self {
        Controls { keys: TABLE.map(|t| t.2), labels: std::array::from_fn(|_| String::new()), mods: [0; COUNT] }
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

/// Les touches de signes : leur nom de place ne dit rien a personne, mais elles portent souvent une lettre.
const SIGNES: [KeyCode; 12] = [KeyCode::Backquote, KeyCode::Minus, KeyCode::Equal, KeyCode::BracketLeft, KeyCode::BracketRight, KeyCode::Semicolon, KeyCode::Quote, KeyCode::Comma, KeyCode::Period, KeyCode::Slash, KeyCode::Backslash, KeyCode::IntlBackslash];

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
        self.bound(act as usize)
    }

    /// La touche qu'attend le jeu pour une action : la sienne, ou celle que `combine` enfonce pour sa combinaison.
    fn bound(&self, i: usize) -> KeyCode {
        if self.mods[i] == 0 {
            return self.keys[i];
        }
        let n = (0..i).filter(|j| self.mods[*j] != 0).count();
        VIRTUAL.get(n).copied().unwrap_or(UNBOUND)
    }

    /// Y a-t-il des touches combinees ?
    pub fn has_combos(&self) -> bool {
        self.mods.iter().any(|m| *m != 0)
    }

    /// Les combinaisons tenues ou enfoncees deviennent les touches que le jeu attend pour leurs actions ; la
    /// touche enfoncee seule ne compte plus (Ctrl + Q n'est pas aussi Q).
    pub fn combine(&self, keys: &mut std::collections::HashSet<KeyCode>, pressed: &mut Vec<KeyCode>) {
        let held = held_mods(keys);
        let mut taken = Vec::new();
        for i in (0..COUNT).filter(|i| self.mods[*i] != 0) {
            let (k, m, v) = (self.keys[i], self.mods[i], self.bound(i));
            if v == UNBOUND || held & m != m {
                continue;
            }
            if keys.contains(&k) {
                keys.insert(v);
            }
            if pressed.contains(&k) {
                pressed.push(v);
                taken.push(k);
            }
        }
        pressed.retain(|k| !taken.contains(k));
    }

    /// Touche de la case `n` de la barre rapide (0 a 8).
    pub fn slot(&self, n: usize) -> KeyCode {
        self.bound(Act::Slot1 as usize + n.min(8))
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
        let mods = mods_name(self.mods[index]);
        if !label.is_empty() && (place_name(self.keys[index]).chars().count() <= 2 || SIGNES.contains(&self.keys[index])) {
            return format!("{mods}{label}");
        }
        format!("{mods}{}", place_name(self.keys[index]))
    }

    pub fn shown_for(&self, act: Act) -> String {
        self.shown(act as usize)
    }

    /// Donne une touche a une action. `label` : la lettre qu'elle a produite, si elle en produit une.
    pub fn set(&mut self, index: usize, key: KeyCode, label: Option<&str>) {
        self.set_combo(index, key, 0, label);
    }

    /// Donne une touche combinee (Ctrl, Maj, Alt a tenir avec elle) a une action. Onze au plus : au-dela, elle
    /// garde la touche seule.
    pub fn set_combo(&mut self, index: usize, key: KeyCode, mods: u8, label: Option<&str>) {
        self.keys[index] = key;
        self.labels[index] = label.unwrap_or("").to_string();
        let others = (0..COUNT).filter(|i| *i != index && self.mods[*i] != 0).count();
        self.mods[index] = if is_modifier(key) || others >= VIRTUAL.len() { 0 } else { mods & (CTRL | SHIFT | ALT) };
    }

    /// Les touches tenues avec celle d'une action.
    pub fn mods_of(&self, index: usize) -> u8 {
        self.mods[index]
    }

    /// La touche d'une action, sans ses modificateurs.
    pub fn raw(&self, index: usize) -> KeyCode {
        self.keys[index]
    }

    /// Retient la lettre que porte une touche, quand le joueur vient de l'enfoncer.
    pub fn learn(&mut self, key: KeyCode, label: &str) {
        // La carte s'ouvre sur la touche qui porte un M : sur un clavier AZERTY, elle n'est pas a la place de celle d'un QWERTY.
        let carte = Act::Plan as usize;
        if label == "M" && key != KeyCode::KeyM && self.keys[carte] == TABLE[carte].2 && self.mods[carte] == 0 && !self.keys.contains(&key) {
            self.keys[carte] = key;
        }
        for i in 0..COUNT {
            if self.keys[i] == key && self.labels[i] != label {
                self.labels[i] = label.to_string();
            }
        }
    }

    /// Deux actions partagent-elles cette touche ?
    pub fn clash(&self, index: usize) -> bool {
        self.keys[index] != UNBOUND && (0..COUNT).any(|i| i != index && self.keys[i] == self.keys[index] && self.mods[i] == self.mods[index])
    }

    pub fn is_default(&self) -> bool {
        (0..COUNT).all(|i| self.keys[i] == TABLE[i].2 && self.mods[i] == 0)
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
        // Vague 6 : un troisieme champ, les modificateurs d'une touche combinee (« KeyQ|Q|1 » : Ctrl + Q).
        let mut parts = value.splitn(3, '|');
        let (code, label, mods) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().and_then(|m| m.parse::<u8>().ok()).unwrap_or(0));
        if let Some(key) = candidates().into_iter().find(|k| format!("{k:?}") == code) {
            let label: String = label.chars().filter(|c| !c.is_control()).take(3).collect();
            self.set_combo(index, key, mods, Some(&label));
        }
        true
    }

    /// Lignes a ecrire dans le fichier de reglages (avec la version des touches par defaut).
    pub fn to_text(&self) -> String {
        let keys: String = (0..COUNT)
            .map(|i| if self.mods[i] == 0 { format!("touche_{}={:?}|{}\n", TABLE[i].0, self.keys[i], self.labels[i]) } else { format!("touche_{}={:?}|{}|{}\n", TABLE[i].0, self.keys[i], self.labels[i], self.mods[i]) })
            .collect();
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
            self.mods.swap(run, down);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touches_combinees() {
        let mut c = Controls::default();
        c.set_combo(Act::Drop as usize, KeyCode::KeyQ, CTRL, Some("Q"));
        assert_eq!(c.shown_for(Act::Drop), "Ctrl + Q");
        let v = c.key(Act::Drop);
        assert_eq!(v, KeyCode::F13);
        // Q seule ne jette plus ; Ctrl + Q enfonce la touche du jeu, et Q seule disparait des touches enfoncees.
        let mut keys: std::collections::HashSet<KeyCode> = [KeyCode::KeyQ].into();
        let mut pressed = vec![KeyCode::KeyQ];
        c.combine(&mut keys, &mut pressed);
        assert_eq!(pressed, vec![KeyCode::KeyQ]);
        keys.insert(KeyCode::ControlLeft);
        c.combine(&mut keys, &mut pressed);
        assert_eq!(pressed, vec![v]);
        assert!(keys.contains(&v));
        // Elle passe par le fichier de reglages ; une autre touche seule ne la heurte pas.
        let mut again = Controls::default();
        for line in c.to_text().lines() {
            let (n, v) = line.split_once('=').unwrap();
            again.parse(n, v);
        }
        assert!(again == c && !again.clash(Act::Drop as usize) && !again.is_default());
        // Un modificateur seul ne se combine pas.
        c.set_combo(Act::Sprint as usize, KeyCode::ControlLeft, CTRL, None);
        assert_eq!(c.mods_of(Act::Sprint as usize), 0);
    }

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
        // Et la carte suit la lettre M, ou qu'elle soit.
        let mut azerty = Controls::default();
        azerty.learn(KeyCode::Semicolon, "M");
        assert_eq!((azerty.key(Act::Plan), azerty.shown_for(Act::Plan)), (KeyCode::Semicolon, "M".into()));
        assert_eq!(place_name(KeyCode::Semicolon), "Semicolon");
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
