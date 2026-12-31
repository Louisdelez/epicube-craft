//! Manette : pour jouer sur un ordinateur quand on en branche une. En jeu, le manche gauche deplace et le droit tourne le regard ; dans les menus, le manche
//! gauche (ou la croix d'une telecommande) pousse un curseur, et A clique.
//!
//! Comme le mod Controlify de Minecraft : les boutons des actions se changent (Parametres -> Controles -> Manette), un
//! menu radial (bouton tenu, manche droit pour choisir) tient les actions sans bouton, et la manette vibre aux coups
//! recus, aux blocs casses, aux explosions proches, a l'omamori qui sauve, a l'arc bande et a la touche du poisson.
//!
//! Comme le tactile, tout se traduit dans le meme `Input` que le clavier et la souris.
use crate::controls::{Act, Controls, UNBOUND};
use crate::osk::Osk;
use crate::ui::Ui;
use crate::Input;
use std::collections::HashSet;
use std::f32::consts::TAU;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum B {
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    L3,
    R3,
    Start,
    Select,
    Up,
    Down,
    Left,
    Right,
}

/// Tous les boutons, dans l'ordre de l'enum.
pub const BUTTONS: [B; 16] = [B::A, B::B, B::X, B::Y, B::L1, B::R1, B::L2, B::R2, B::L3, B::R3, B::Start, B::Select, B::Up, B::Down, B::Left, B::Right];

impl B {
    /// Le nom affiche : celui des manettes Xbox, les plus repandues sur ordinateur (A en bas, Y en haut).
    pub fn shown(self) -> &'static str {
        match self {
            B::A => "A",
            B::B => "B",
            B::X => "X",
            B::Y => "Y",
            B::L1 => "LB",
            B::R1 => "RB",
            B::L2 => "LT",
            B::R2 => "RT",
            B::L3 => "Manche gauche",
            B::R3 => "Manche droit",
            B::Start => "Start",
            B::Select => "Select",
            B::Up => "Croix haut",
            B::Down => "Croix bas",
            B::Left => "Croix gauche",
            B::Right => "Croix droite",
        }
    }
}

/// Les actions que l'on donne aux boutons, dans l'ordre de la page « Manette ».
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PadAct {
    Jump,
    Sneak,
    Sprint,
    Attack,
    Use,
    Pick,
    Inventory,
    Drop,
    SwapHands,
    Camera,
    Radial,
    Chat,
    Pause,
    Next,
    Prev,
}

/// Nombre d'actions de la manette.
pub const PAD_COUNT: usize = 15;

const PAD_ACTS: [PadAct; PAD_COUNT] = [
    PadAct::Jump,
    PadAct::Sneak,
    PadAct::Sprint,
    PadAct::Attack,
    PadAct::Use,
    PadAct::Pick,
    PadAct::Inventory,
    PadAct::Drop,
    PadAct::SwapHands,
    PadAct::Camera,
    PadAct::Radial,
    PadAct::Chat,
    PadAct::Pause,
    PadAct::Next,
    PadAct::Prev,
];

/// (nom dans le fichier de reglages, nom affiche, bouton d'origine)
const PAD_TABLE: [(&str, &str, Option<B>); PAD_COUNT] = [
    ("sauter", "Sauter, nager", Some(B::A)),
    ("accroupir", "S'accroupir (bascule)", Some(B::B)),
    ("courir", "Courir", Some(B::L3)),
    ("attaquer", "Attaquer, casser", Some(B::R2)),
    ("utiliser", "Utiliser, poser", Some(B::L2)),
    ("choisir", "Choisir le bloc visé", Some(B::R3)),
    ("inventaire", "Inventaire", Some(B::Y)),
    ("jeter", "Jeter l'objet tenu", Some(B::Right)),
    ("mains", "Échanger les mains", Some(B::Down)),
    ("vue", "Changer de vue", Some(B::X)),
    ("radial", "Menu radial", Some(B::Up)),
    ("chat", "Ouvrir le chat", Some(B::Select)),
    ("pause", "Pause", Some(B::Start)),
    ("suivant", "Case suivante", Some(B::R1)),
    ("precedent", "Case précédente", Some(B::L1)),
];

/// Les boutons des actions de la manette, que le joueur change sur la page « Manette ».
#[derive(Clone, PartialEq, Debug)]
pub struct Binds {
    b: [Option<B>; PAD_COUNT],
}

impl Default for Binds {
    fn default() -> Self {
        Binds { b: PAD_TABLE.map(|t| t.2) }
    }
}

impl Binds {
    pub fn get(&self, a: PadAct) -> Option<B> {
        self.b[a as usize]
    }

    pub fn title(index: usize) -> &'static str {
        PAD_TABLE[index].1
    }

    pub fn shown(&self, index: usize) -> &'static str {
        self.b[index].map_or("aucun", B::shown)
    }

    pub fn set(&mut self, index: usize, b: Option<B>) {
        self.b[index] = b;
    }

    /// Les actions de ce bouton (plusieurs si le joueur lui en a donne plusieurs).
    pub fn acts(&self, b: B) -> impl Iterator<Item = PadAct> + '_ {
        (0..PAD_COUNT).filter(move |i| self.b[*i] == Some(b)).map(|i| PAD_ACTS[i])
    }

    /// Deux actions partagent-elles ce bouton ?
    pub fn clash(&self, index: usize) -> bool {
        self.b[index].is_some() && (0..PAD_COUNT).any(|i| i != index && self.b[i] == self.b[index])
    }

    pub fn is_default(&self) -> bool {
        *self == Binds::default()
    }

    pub fn reset(&mut self) {
        *self = Binds::default();
    }

    /// Lit une ligne du fichier de reglages : « manette_sauter=A » (« aucun » : sans bouton). Faux si ce n'en est pas une.
    pub fn parse(&mut self, name: &str, value: &str) -> bool {
        let Some(index) = name.strip_prefix("manette_").and_then(|n| PAD_TABLE.iter().position(|t| t.0 == n)) else { return false };
        if value == "aucun" {
            self.b[index] = None;
        } else if let Some(b) = BUTTONS.iter().find(|b| format!("{b:?}") == value) {
            self.b[index] = Some(*b);
        }
        true
    }

    /// Lignes a ecrire dans le fichier de reglages.
    pub fn to_text(&self) -> String {
        (0..PAD_COUNT).map(|i| format!("manette_{}={}\n", PAD_TABLE[i].0, self.b[i].map_or("aucun".to_string(), |b| format!("{b:?}")))).collect()
    }
}

/// Le menu radial : huit actions autour du centre de l'ecran, en partant du haut, dans le sens des aiguilles d'une
/// montre. Celles qui n'ont pas de bouton (capture, interface, emaki, amis, actions rapides) et quelques autres.
/// (nom court dans la case, action dont la touche part au lacher)
pub const RADIAL: [(&str, Act); 8] = [
    ("Vue", Act::Camera),
    ("Chat", Act::Chat),
    ("Capture", Act::Screenshot),
    ("Interface", Act::HideHud),
    ("Exploits", Act::Emaki),
    ("Amis", Act::Friends),
    ("Actions", Act::QuickActions),
    ("Jeter", Act::Drop),
];

/// L'entree du menu radial que montre un manche (droite, bas), ou aucune s'il est presque au repos.
pub fn radial_pick(v: (f32, f32)) -> Option<usize> {
    if v.0 * v.0 + v.1 * v.1 < 0.5 * 0.5 {
        return None;
    }
    // L'angle depuis le haut, en tournant vers la droite ; chaque entree tient un huitieme de tour.
    let a = v.0.atan2(-v.1).rem_euclid(TAU);
    Some((a / (TAU / 8.0)).round() as usize % 8)
}

/// Les secousses demandees par le jeu depuis la derniere image : (force de 0 a 1, duree en millisecondes).
static RUMBLE: Mutex<Vec<(f32, u32)>> = Mutex::new(Vec::new());

/// Fait vibrer la manette : `force` de 0 a 1, pendant `ms` millisecondes. Sans manette qui vibre (macOS, une manette
/// sans moteurs, le clavier), rien.
pub fn rumble(force: f32, ms: u32) {
    if let Ok(mut q) = RUMBLE.lock() {
        if q.len() < 16 {
            q.push((force, ms));
        }
    }
}

/// Les secousses d'une image n'en font qu'une : la plus forte, la plus longue, reglee par l'intensite choisie (0 a 1).
/// Rend la force du gros moteur (sourd), celle du petit (aigu) et la duree ; rien si la secousse est nulle.
pub fn mix(queue: &[(f32, u32)], strength: f32) -> Option<(u16, u16, u32)> {
    let force = queue.iter().map(|q| q.0).fold(0.0f32, f32::max).clamp(0.0, 1.0) * strength.clamp(0.0, 1.0);
    let ms = queue.iter().map(|q| q.1).max()?.min(2000);
    if force < 0.01 || ms == 0 {
        return None;
    }
    // Le petit moteur porte les secousses legeres ; le gros s'y ajoute quand elles forcissent.
    Some(((force * force * 65535.0) as u16, (force * 65535.0) as u16, ms))
}

/// Ce que l'on ressent d'un coup : plus il fait mal, plus ca secoue (un coeur entier, deux points de vie, a peine).
pub fn hurt_force(damage: f32) -> f32 {
    (0.3 + damage.max(0.0) * 0.07).min(1.0)
}

/// Une explosion : forte tout pres, plus rien a seize blocs.
pub fn blast_force(dist: f32) -> f32 {
    (1.0 - dist / 16.0).clamp(0.0, 1.0)
}

/// En deca, un manche est au repos.
const DEAD: f32 = 0.18;

/// Les boutons qui ont un role fixe dans les menus (cliquer, revenir, faire defiler).
const MENU_FIXED: [B; 8] = [B::A, B::B, B::X, B::Start, B::L1, B::R1, B::L2, B::R2];

#[derive(Default)]
pub struct Pad {
    /// Vrai tant que la manette est le dernier appareil utilise : son curseur s'affiche dans les menus.
    pub on: bool,
    /// Manche gauche (droite, avant) et manche droit (droite, bas), de -1 a 1.
    pub left: (f32, f32),
    pub right: (f32, f32),
    /// Le menu radial, ouvert tant que son bouton est tenu, et l'entree que le manche droit y montre.
    pub radial: bool,
    pub radial_sel: Option<usize>,
    /// La page « Manette » attend un bouton : le prochain enfonce est retenu dans `caught` au lieu d'agir.
    capture: bool,
    pub caught: Option<B>,
    /// Force des vibrations, de 0 a 1 (le reglage « Vibrations »).
    pub strength: f32,
    held: HashSet<B>,
    pressed: Vec<B>,
    released: Vec<B>,
    sneak: bool,
    gil: Option<gilrs::Gilrs>,
    /// Les secousses en cours, gardees jusqu'a leur fin : lachee, une secousse s'arrete.
    shakes: Vec<(gilrs::ff::Effect, Instant)>,
}

fn dead(v: (f32, f32)) -> (f32, f32) {
    let len = (v.0 * v.0 + v.1 * v.1).sqrt();
    if len < DEAD {
        (0.0, 0.0)
    } else {
        // Passe la zone morte, la course repart de zero : pas d'a-coup.
        let k = ((len - DEAD) / (1.0 - DEAD)).min(1.0) / len;
        (v.0 * k, v.1 * k)
    }
}

/// La touche d'une action du clavier, sauf si elle n'en a pas (une touche absente ne doit rien declencher d'autre).
fn push(inp: &mut Input, keys: &Controls, act: Act) {
    let k = keys.key(act);
    if k != UNBOUND {
        inp.pressed.push(k);
    }
}

impl Pad {
    pub fn new() -> Pad {
        Pad {
            gil: gilrs::Gilrs::new().ok(),
            strength: 1.0,
            ..Default::default()
        }
    }

    pub fn press(&mut self, b: B, down: bool) {
        if down {
            if self.held.insert(b) {
                self.pressed.push(b);
            }
            self.on = true;
        } else if self.held.remove(&b) {
            self.released.push(b);
        }
    }

    /// La page « Manette » attend (ou n'attend plus) un bouton.
    pub fn set_capture(&mut self, on: bool) {
        if !on {
            self.caught = None;
        }
        self.capture = on;
    }

    /// Un axe, numerote comme chez Android (les essais s'en servent) : 0 et 1 le manche gauche, 11 et 14 le droit,
    /// 15 et 16 la croix, 17 et 18 les gachettes.
    pub fn axis(&mut self, axis: u32, v: f32) {
        match axis {
            0 => self.left.0 = v,
            1 => self.left.1 = -v,
            11 => self.right.0 = v,
            14 => self.right.1 = v,
            15 => {
                self.press(B::Left, v < -0.5);
                self.press(B::Right, v > 0.5);
            }
            16 => {
                self.press(B::Up, v < -0.5);
                self.press(B::Down, v > 0.5);
            }
            17 | 23 => self.press(B::L2, v > 0.4),
            18 | 22 => self.press(B::R2, v > 0.4),
            _ => {}
        }
        if v.abs() > 0.5 {
            self.on = true;
        }
    }

    /// Releve la manette, et la fait vibrer si le jeu l'a demande.
    pub fn poll(&mut self) {
        use gilrs::{Axis, Button, EventType};
        let Some(mut gil) = self.gil.take() else { return };
        let button = |b: Button| {
            Some(match b {
                Button::South => B::A,
                Button::East => B::B,
                Button::West => B::X,
                Button::North => B::Y,
                Button::LeftTrigger => B::L1,
                Button::RightTrigger => B::R1,
                Button::LeftTrigger2 => B::L2,
                Button::RightTrigger2 => B::R2,
                Button::LeftThumb => B::L3,
                Button::RightThumb => B::R3,
                Button::Start => B::Start,
                Button::Select => B::Select,
                Button::DPadUp => B::Up,
                Button::DPadDown => B::Down,
                Button::DPadLeft => B::Left,
                Button::DPadRight => B::Right,
                _ => return None,
            })
        };
        while let Some(ev) = gil.next_event() {
            match ev.event {
                EventType::ButtonPressed(b, _) => {
                    if let Some(b) = button(b) {
                        self.press(b, true);
                    }
                }
                EventType::ButtonReleased(b, _) => {
                    if let Some(b) = button(b) {
                        self.press(b, false);
                    }
                }
                EventType::AxisChanged(a, v, _) => {
                    match a {
                        Axis::LeftStickX => self.left.0 = v,
                        Axis::LeftStickY => self.left.1 = v,
                        Axis::RightStickX => self.right.0 = v,
                        Axis::RightStickY => self.right.1 = -v,
                        _ => {}
                    }
                    if v.abs() > 0.5 {
                        self.on = true;
                    }
                }
                EventType::Disconnected => {
                    self.left = (0.0, 0.0);
                    self.right = (0.0, 0.0);
                    for b in self.held.drain() {
                        self.released.push(b);
                    }
                }
                _ => {}
            }
        }
        // Les vibrations : seulement quand on joue a la manette.
        let queue = RUMBLE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        if self.on {
            if let Some(m) = mix(&queue, self.strength) {
                self.shake(&mut gil, m);
            }
        }
        let now = Instant::now();
        self.shakes.retain(|s| s.1 > now);
        self.gil = Some(gil);
    }

    /// Une secousse sur les manettes qui savent vibrer (gilrs::ff) ; les autres n'en font rien.
    fn shake(&mut self, gil: &mut gilrs::Gilrs, (strong, weak, ms): (u16, u16, u32)) {
        use gilrs::ff::{BaseEffect, BaseEffectType, EffectBuilder, Repeat, Replay, Ticks};
        let ids: Vec<_> = gil.gamepads().filter(|(_, g)| g.is_ff_supported()).map(|(id, _)| id).collect();
        if ids.is_empty() {
            return;
        }
        let len = Ticks::from_ms(ms);
        let replay = Replay { play_for: len, ..Default::default() };
        let made = EffectBuilder::new()
            .add_effect(BaseEffect { kind: BaseEffectType::Strong { magnitude: strong }, scheduling: replay, ..Default::default() })
            .add_effect(BaseEffect { kind: BaseEffectType::Weak { magnitude: weak }, scheduling: replay, ..Default::default() })
            .repeat(Repeat::For(len))
            .gamepads(&ids)
            .finish(gil);
        if let Ok(fx) = made {
            if fx.play().is_ok() {
                self.shakes.push((fx, Instant::now() + Duration::from_millis(ms as u64 + 100)));
            }
        }
    }

    fn holds(&self, b: B) -> bool {
        self.held.contains(&b)
    }

    /// Le bouton de cette action est-il tenu ?
    fn holds_act(&self, binds: &Binds, a: PadAct) -> bool {
        binds.get(a).is_some_and(|b| self.holds(b))
    }

    /// A chaque image : la manette devient des touches, un manche, un curseur. `playing` : en jeu.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(&mut self, inp: &mut Input, keys: &Controls, binds: &Binds, playing: bool, dt: f32, w: f32, h: f32, s: f32, osk: &mut Osk) {
        let (mut pressed, released) = (std::mem::take(&mut self.pressed), std::mem::take(&mut self.released));
        if !self.on && pressed.is_empty() && released.is_empty() {
            return;
        }
        // La page « Manette » attend un bouton : il est pris pour la liaison, sans rien faire d'autre.
        if self.capture {
            if let Some(b) = pressed.first() {
                self.caught = Some(*b);
            }
            pressed.clear();
        }
        let (left, right) = (dead(self.left), dead(self.right));
        let cross = (self.holds(B::Right) as i32 as f32 - self.holds(B::Left) as i32 as f32, self.holds(B::Up) as i32 as f32 - self.holds(B::Down) as i32 as f32);
        let hold = |inp: &mut Input, key: KeyCode, on: bool| {
            if on {
                inp.keys.insert(key);
            } else {
                inp.keys.remove(&key);
            }
        };
        if playing {
            if inp.stick.is_none() && left != (0.0, 0.0) {
                inp.stick = Some(left);
            }
            for b in &pressed {
                for a in binds.acts(*b) {
                    match a {
                        PadAct::Sneak => self.sneak = !self.sneak,
                        PadAct::Inventory => push(inp, keys, Act::Inventory),
                        PadAct::Camera => push(inp, keys, Act::Camera),
                        PadAct::SwapHands => push(inp, keys, Act::SwapHands),
                        PadAct::Drop => push(inp, keys, Act::Drop),
                        PadAct::Chat => push(inp, keys, Act::Chat),
                        PadAct::Pause => inp.pressed.push(KeyCode::Escape),
                        PadAct::Next => inp.scroll -= 1.0,
                        PadAct::Prev => inp.scroll += 1.0,
                        PadAct::Attack => {
                            inp.lmb = true;
                            inp.lmb_click = true;
                        }
                        PadAct::Use => {
                            inp.rmb = true;
                            inp.rmb_click = true;
                        }
                        PadAct::Pick => {
                            inp.mmb = true;
                            inp.mmb_click = true;
                        }
                        PadAct::Radial => {
                            self.radial = true;
                            self.radial_sel = None;
                        }
                        PadAct::Jump | PadAct::Sprint => {}
                    }
                }
            }
            if self.radial {
                // Le menu radial ouvert (des l'image ou son bouton s'enfonce) : le manche droit choisit au lieu de tourner le regard ; revenu au centre, il
                // garde son choix.
                if let Some(i) = radial_pick(self.right) {
                    self.radial_sel = Some(i);
                }
            } else {
                // Le regard : plus on pousse, plus il tourne vite.
                let turn = |v: f32| v * v.abs().sqrt() * 760.0 * dt;
                inp.dx += turn(right.0);
                inp.dy += turn(right.1) * 0.75;
            }
            for b in &released {
                for a in binds.acts(*b) {
                    match a {
                        PadAct::Attack => inp.lmb = false,
                        PadAct::Use => inp.rmb = false,
                        PadAct::Pick => inp.mmb = false,
                        // Le bouton lache : l'entree montree agit.
                        PadAct::Radial if self.radial => {
                            self.radial = false;
                            if let Some(i) = self.radial_sel.take() {
                                push(inp, keys, RADIAL[i].1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            hold(inp, keys.key(Act::Jump), self.holds_act(binds, PadAct::Jump));
            hold(inp, keys.key(Act::Down), self.sneak);
            hold(inp, keys.key(Act::Sprint), self.holds_act(binds, PadAct::Sprint) || (left.1 > 0.92 && left.0.abs() < 0.5));
        } else {
            // Un menu s'ouvre : le menu radial se ferme sans agir.
            self.radial = false;
            self.radial_sel = None;
            if self.sneak {
                self.sneak = false;
                hold(inp, keys.key(Act::Down), false);
            }
            // Le curseur : le manche le pousse vite, la croix d'une telecommande aussi.
            let speed = 260.0 * s * dt;
            let (mx, my) = (left.0 + cross.0, left.1 + cross.1);
            if mx != 0.0 || my != 0.0 {
                inp.mouse = ((inp.mouse.0 + mx * speed).clamp(0.0, w - 1.0), (inp.mouse.1 - my * speed).clamp(0.0, h - 1.0));
            }
            inp.scroll -= right.1 * 12.0 * dt;
            for b in &pressed {
                match b {
                    B::A | B::R2 => {
                        if !osk.tap(inp.mouse.0, inp.mouse.1, w, h, s, inp) {
                            inp.lmb = true;
                            inp.lmb_click = true;
                        }
                    }
                    B::X | B::L2 => {
                        inp.rmb = true;
                        inp.rmb_click = true;
                    }
                    B::B | B::Start => inp.pressed.push(KeyCode::Escape),
                    B::R1 => inp.scroll -= 1.0,
                    B::L1 => inp.scroll += 1.0,
                    // Le bouton de l'inventaire le referme (s'il n'a pas deja un role dans les menus).
                    b if binds.get(PadAct::Inventory) == Some(*b) => push(inp, keys, Act::Inventory),
                    _ => {}
                }
            }
            for b in &released {
                match b {
                    B::A | B::R2 => inp.lmb = false,
                    B::X | B::L2 => inp.rmb = false,
                    _ => {}
                }
                // Un bouton d'attaque, d'usage ou de choix tenu quand le menu s'est ouvert ne reste pas enfonce.
                for a in binds.acts(*b) {
                    match a {
                        PadAct::Attack if !MENU_FIXED.contains(b) => inp.lmb = false,
                        PadAct::Use if !MENU_FIXED.contains(b) => inp.rmb = false,
                        PadAct::Pick => inp.mmb = false,
                        _ => {}
                    }
                }
            }
        }
    }

    /// Le menu radial, autour du centre de l'ecran : huit cases sombres, celle que montre le manche en or, et sous
    /// l'anneau le nom entier de l'action.
    pub fn draw_radial(&self, ui: &mut Ui, s: f32, w: f32, h: f32) {
        if !self.radial {
            return;
        }
        let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
        let (r, bw, bh) = (64.0 * s, 60.0 * s, 16.0 * s);
        let white = [1.0, 1.0, 1.0, 1.0];
        for (i, (label, _)) in RADIAL.iter().enumerate() {
            let a = i as f32 * TAU / 8.0;
            let (x, y) = ((cx + a.sin() * r - bw / 2.0).floor(), (cy - a.cos() * r - bh / 2.0).floor());
            if self.radial_sel == Some(i) {
                ui.bevel(x, y, bw, bh, s, crate::theme::BLEU, crate::theme::BLEU, crate::theme::CREUX);
            } else {
                ui.bevel(x, y, bw, bh, s, crate::theme::voile(crate::theme::FOND, 0.85), crate::theme::FILET, crate::theme::CREUX);
            }
            let tw = Ui::text_width(label, s);
            ui.text((x + (bw - tw) / 2.0).floor(), (y + (bh - 8.0 * s) / 2.0).floor(), s, label, white);
        }
        // Au centre, le manche droit : un carre sombre, et un point qui suit sa direction.
        let k = 9.0 * s;
        ui.rect(cx - k - s, cy - k - s, 2.0 * k + 2.0 * s, 2.0 * k + 2.0 * s, crate::theme::voile(crate::theme::FOND, 0.85));
        let (px, py) = (self.right.0.clamp(-1.0, 1.0), self.right.1.clamp(-1.0, 1.0));
        ui.rect((cx + px * (k - 2.0 * s) - 2.0 * s).floor(), (cy + py * (k - 2.0 * s) - 2.0 * s).floor(), 4.0 * s, 4.0 * s, crate::theme::BLEU);
        let name = self.radial_sel.map_or("Manche droit : choisir, relâcher : agir", |i| Controls::title(RADIAL[i].1 as usize));
        let tw = Ui::text_width(name, s);
        let ty = (cy + r + bh / 2.0 + 6.0 * s).floor();
        ui.rect((cx - tw / 2.0 - 4.0 * s).floor(), ty - 3.0 * s, (tw + 8.0 * s).floor(), 14.0 * s, crate::theme::voile(crate::theme::FOND, 0.85));
        ui.text((cx - tw / 2.0).floor(), ty, s, name, white);
    }

    /// Le curseur de la manette, dans les menus : une fleche en pixel art.
    pub fn draw(&self, ui: &mut Ui, s: f32, at: (f32, f32)) {
        let (x, y) = (at.0.floor(), at.1.floor());
        for (j, n) in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 3.0, 2.0].into_iter().enumerate() {
            ui.rect(x - s, y + j as f32 * s - s, (n + 2.0) * s, 3.0 * s, [0.0, 0.0, 0.0, 0.9]);
        }
        for (j, n) in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 3.0, 2.0].into_iter().enumerate() {
            ui.rect(x, y + j as f32 * s, n * s, s, [1.0, 0.92, 0.5, 1.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f32 = 800.0;
    const H: f32 = 400.0;

    fn world() -> (Pad, Input, Controls, Osk) {
        (Pad::default(), Input::default(), Controls::default(), Osk::default())
    }

    #[test]
    fn in_game_the_sticks_move_and_look_and_the_buttons_act() {
        let (mut p, mut inp, keys, mut osk) = world();
        // Rien ne bouge : la manette ne touche a rien.
        p.apply(&mut inp, &keys, &Binds::default(), true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.stick.is_none() && inp.keys.is_empty());
        p.axis(1, -1.0);
        p.axis(11, 0.8);
        p.press(B::A, true);
        p.press(B::R2, true);
        p.press(B::R1, true);
        p.apply(&mut inp, &keys, &Binds::default(), true, 0.016, W, H, 1.0, &mut osk);
        let (x, y) = inp.stick.expect("le manche gauche deplace");
        assert!(x.abs() < 0.01 && y > 0.99, "{x} {y}");
        assert!(inp.dx > 0.0 && inp.dy == 0.0);
        assert!(inp.keys.contains(&keys.key(Act::Jump)) && inp.keys.contains(&keys.key(Act::Sprint)));
        assert!(inp.lmb && inp.lmb_click && inp.scroll < 0.0);
        // On relache : plus rien n'est tenu.
        p.axis(1, 0.05);
        p.press(B::A, false);
        p.press(B::R2, false);
        inp.stick = None;
        p.apply(&mut inp, &keys, &Binds::default(), true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.stick.is_none() && !inp.lmb && !inp.keys.contains(&keys.key(Act::Jump)));
        // B s'accroupit et le reste ; un menu s'ouvre : on se releve.
        p.press(B::B, true);
        p.apply(&mut inp, &keys, &Binds::default(), true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.keys.contains(&keys.key(Act::Down)));
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.keys.contains(&keys.key(Act::Down)));
    }

    #[test]
    fn in_menus_the_stick_pushes_a_cursor_and_a_clicks() {
        let (mut p, mut inp, keys, mut osk) = world();
        inp.mouse = (100.0, 100.0);
        // La croix d'une telecommande pousse le curseur ; il ne sort pas de l'ecran.
        p.press(B::Right, true);
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.1, W, H, 1.0, &mut osk);
        assert!(inp.mouse.0 > 120.0 && inp.mouse.1 == 100.0, "{:?}", inp.mouse);
        p.press(B::Right, false);
        p.axis(0, -1.0);
        p.apply(&mut inp, &keys, &Binds::default(), false, 10.0, W, H, 1.0, &mut osk);
        assert_eq!(inp.mouse.0, 0.0);
        p.axis(0, 0.0);
        p.press(B::A, true);
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.lmb && inp.lmb_click);
        p.press(B::A, false);
        p.press(B::B, true);
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.lmb && inp.pressed.contains(&KeyCode::Escape));
        // Un champ attend du texte : A, sur le clavier a l'ecran, tape la lettre au lieu de cliquer.
        crate::osk::want("");
        crate::osk::open(true);
        osk.frame(true);
        inp.mouse = (W / 2.0, H - 5.0);
        inp.lmb_click = false;
        p.press(B::A, true);
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.lmb_click && inp.text == " ", "{:?}", inp.text);
    }

    #[test]
    fn pad_radial_picks_the_entry_the_stick_points_at() {
        // Au repos ou presque : aucune entree.
        assert_eq!(radial_pick((0.0, 0.0)), None);
        assert_eq!(radial_pick((0.3, -0.3)), None);
        // Le manche droit va (droite, bas) : le haut est la premiere entree, puis on tourne vers la droite.
        assert_eq!(radial_pick((0.0, -1.0)), Some(0));
        assert_eq!(radial_pick((0.7, -0.7)), Some(1));
        assert_eq!(radial_pick((1.0, 0.0)), Some(2));
        assert_eq!(radial_pick((0.7, 0.7)), Some(3));
        assert_eq!(radial_pick((0.0, 1.0)), Some(4));
        assert_eq!(radial_pick((-0.7, 0.7)), Some(5));
        assert_eq!(radial_pick((-1.0, 0.0)), Some(6));
        assert_eq!(radial_pick((-0.7, -0.7)), Some(7));
        // Juste a gauche du haut : toujours la premiere (chaque entree tient un huitieme de tour, centre sur elle).
        assert_eq!(radial_pick((-0.3, -0.95)), Some(0));
        assert_eq!(radial_pick((0.45, -0.9)), Some(1));
    }

    #[test]
    fn pad_radial_opens_while_held_and_acts_on_release() {
        let (mut p, mut inp, keys, mut osk) = world();
        let binds = Binds::default();
        p.press(B::Up, true);
        p.axis(11, 0.4);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(p.radial && p.radial_sel.is_none());
        // Le manche droit choisit sans tourner le regard ; revenu au centre, le choix reste.
        p.axis(11, 1.0);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert_eq!(p.radial_sel, Some(2));
        assert_eq!(inp.dx, 0.0);
        p.axis(11, 0.0);
        p.press(B::Up, false);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(!p.radial);
        assert!(inp.pressed.contains(&keys.key(RADIAL[2].1)), "{:?}", inp.pressed);
        // Lache sans choix : rien ne part.
        inp.pressed.clear();
        p.press(B::Up, true);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        p.press(B::Up, false);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.pressed.is_empty());
    }

    #[test]
    fn pad_binds_follow_the_player_and_are_saved() {
        let (mut p, mut inp, keys, mut osk) = world();
        let mut binds = Binds::default();
        assert!((0..PAD_COUNT).all(|i| !binds.clash(i)), "deux actions par defaut sur le meme bouton");
        // Sauter passe sur RB ; RB ne change plus de case.
        let jump = PadAct::Jump as usize;
        let next = PadAct::Next as usize;
        binds.set(jump, Some(B::R1));
        assert!(binds.clash(jump) && binds.clash(next));
        binds.set(next, None);
        assert!(!binds.clash(jump));
        p.press(B::R1, true);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.keys.contains(&keys.key(Act::Jump)) && inp.scroll == 0.0);
        // Le choix du bloc vise : le bouton du milieu.
        p.press(B::R3, true);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.mmb && inp.mmb_click);
        p.press(B::R3, false);
        p.apply(&mut inp, &keys, &binds, true, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.mmb);
        // Dans le fichier de reglages, et retour.
        let text = binds.to_text();
        assert!(text.contains("manette_sauter=R1\n") && text.contains("manette_suivant=aucun\n"), "{text}");
        let mut back = Binds::default();
        for line in text.lines() {
            let (k, v) = line.split_once('=').unwrap();
            assert!(back.parse(k, v));
        }
        assert_eq!(back, binds);
        assert!(!back.is_default());
        // Une ligne inconnue n'est pas une liaison ; un bouton inconnu garde l'ancien.
        assert!(!back.parse("touche_avancer", "KeyW"));
        assert!(back.parse("manette_sauter", "Z9"));
        assert_eq!(back.get(PadAct::Jump), Some(B::R1));
        back.reset();
        assert!(back.is_default());
    }

    #[test]
    fn pad_capture_takes_the_next_button_without_acting() {
        let (mut p, mut inp, keys, mut osk) = world();
        p.set_capture(true);
        p.press(B::Start, true);
        p.apply(&mut inp, &keys, &Binds::default(), false, 0.016, W, H, 1.0, &mut osk);
        assert_eq!(p.caught, Some(B::Start));
        assert!(inp.pressed.is_empty());
        p.set_capture(false);
        assert_eq!(p.caught, None);
    }

    #[test]
    fn pad_rumbles_mix_and_follow_the_strength() {
        assert_eq!(mix(&[], 1.0), None);
        // La plus forte et la plus longue ; a pleine force, les deux moteurs a fond.
        let (strong, weak, ms) = mix(&[(0.2, 300), (1.0, 80)], 1.0).unwrap();
        assert_eq!((strong, weak, ms), (65535, 65535, 300));
        // Une secousse legere : surtout le petit moteur.
        let (strong, weak, _) = mix(&[(0.3, 60)], 1.0).unwrap();
        assert!(weak > strong * 2, "{strong} {weak}");
        // A moitie, plus faible ; a zero, plus rien.
        assert!(mix(&[(1.0, 100)], 0.5).unwrap().1 < 40000);
        assert_eq!(mix(&[(1.0, 100)], 0.0), None);
        // Plus un coup fait mal, plus il secoue ; une explosion lointaine, rien.
        assert!(hurt_force(1.0) < hurt_force(6.0) && hurt_force(40.0) == 1.0);
        assert_eq!(blast_force(20.0), 0.0);
        assert!(blast_force(2.0) > blast_force(10.0));
    }
}
