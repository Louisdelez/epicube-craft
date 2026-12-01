//! Manette : pour jouer sur une television, ou sur un ordinateur, un telephone, une tablette quand on en
//! branche une. En jeu, le manche gauche deplace et le droit tourne le regard ; dans les menus, le manche
//! gauche (ou la croix d'une telecommande) pousse un curseur, et A clique.
//!
//! Comme le tactile, tout se traduit dans le meme `Input` que le clavier et la souris.
use crate::controls::{Act, Controls};
use crate::osk::Osk;
use crate::ui::Ui;
use crate::Input;
use std::collections::HashSet;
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

/// En deca, un manche est au repos.
const DEAD: f32 = 0.18;

#[derive(Default)]
pub struct Pad {
    /// Vrai tant que la manette est le dernier appareil utilise : son curseur s'affiche dans les menus.
    pub on: bool,
    /// Manche gauche (droite, avant) et manche droit (droite, bas), de -1 a 1.
    pub left: (f32, f32),
    pub right: (f32, f32),
    held: HashSet<B>,
    pressed: Vec<B>,
    released: Vec<B>,
    sneak: bool,
    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
    gil: Option<gilrs::Gilrs>,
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

impl Pad {
    pub fn new() -> Pad {
        Pad {
            #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
            gil: gilrs::Gilrs::new().ok(),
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

    /// Un axe d'Android : 0 et 1 le manche gauche, 11 et 14 le droit, 15 et 16 la croix, 17 et 18 les gachettes.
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

    /// Un bouton d'Android (KEYCODE_BUTTON_*, et le centre de la croix d'une telecommande).
    pub fn android_key(&mut self, code: u32, down: bool) -> bool {
        let b = match code {
            96 | 23 => B::A,
            97 => B::B,
            99 => B::X,
            100 => B::Y,
            102 => B::L1,
            103 => B::R1,
            104 => B::L2,
            105 => B::R2,
            106 => B::L3,
            107 => B::R3,
            108 => B::Start,
            109 => B::Select,
            _ => return false,
        };
        self.press(b, down);
        true
    }

    /// Releve la manette de l'ordinateur ou du navigateur.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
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
        self.gil = Some(gil);
    }

    /// Android : la manette arrive par les evenements de la fenetre, rien a relever ici.
    #[cfg(target_os = "android")]
    pub fn poll(&mut self) {}

    /// iPhone, iPad, Apple TV : le systeme tient la liste des manettes ; on lit leur etat a chaque image.
    /// La telecommande de l'Apple TV en est une petite : sa surface tactile sert de manche, son clic de
    /// bouton A, lecture/pause de retour.
    #[cfg(any(target_os = "ios", target_os = "tvos"))]
    pub fn poll(&mut self) {
        use objc::runtime::{Object, BOOL, NO};
        use objc::{class, msg_send, sel, sel_impl};
        #[link(name = "GameController", kind = "framework")]
        extern "C" {}
        let nil: *mut Object = std::ptr::null_mut();
        let (mut left, mut right) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
        let mut down: Vec<B> = Vec::new();
        unsafe {
            let pressed = |input: *mut Object| -> bool {
                if input.is_null() {
                    return false;
                }
                let on: BOOL = msg_send![input, isPressed];
                on != NO
            };
            let stick = |pad: *mut Object| -> (f32, f32) {
                if pad.is_null() {
                    return (0.0, 0.0);
                }
                let (x, y): (*mut Object, *mut Object) = (msg_send![pad, xAxis], msg_send![pad, yAxis]);
                (msg_send![x, value], msg_send![y, value])
            };
            let strongest = |a: (f32, f32), b: (f32, f32)| if b.0 * b.0 + b.1 * b.1 > a.0 * a.0 + a.1 * a.1 { b } else { a };
            let all: *mut Object = msg_send![class!(GCController), controllers];
            let count: usize = if all.is_null() { 0 } else { msg_send![all, count] };
            for i in 0..count {
                let pad: *mut Object = msg_send![all, objectAtIndex: i];
                let full: *mut Object = msg_send![pad, extendedGamepad];
                if full != nil {
                    left = strongest(left, stick(msg_send![full, leftThumbstick]));
                    let r = stick(msg_send![full, rightThumbstick]);
                    right = strongest(right, (r.0, -r.1));
                    let cross: *mut Object = msg_send![full, dpad];
                    let buttons: [(B, *mut Object); 16] = [
                        (B::A, msg_send![full, buttonA]),
                        (B::B, msg_send![full, buttonB]),
                        (B::X, msg_send![full, buttonX]),
                        (B::Y, msg_send![full, buttonY]),
                        (B::L1, msg_send![full, leftShoulder]),
                        (B::R1, msg_send![full, rightShoulder]),
                        (B::L2, msg_send![full, leftTrigger]),
                        (B::R2, msg_send![full, rightTrigger]),
                        (B::L3, msg_send![full, leftThumbstickButton]),
                        (B::R3, msg_send![full, rightThumbstickButton]),
                        (B::Start, msg_send![full, buttonMenu]),
                        (B::Select, msg_send![full, buttonOptions]),
                        (B::Up, msg_send![cross, up]),
                        (B::Down, msg_send![cross, down]),
                        (B::Left, msg_send![cross, left]),
                        (B::Right, msg_send![cross, right]),
                    ];
                    down.extend(buttons.into_iter().filter(|(_, input)| pressed(*input)).map(|(b, _)| b));
                    continue;
                }
                let small: *mut Object = msg_send![pad, microGamepad];
                if small != nil {
                    left = strongest(left, stick(msg_send![small, dpad]));
                    if pressed(msg_send![small, buttonA]) {
                        down.push(B::A);
                    }
                    if pressed(msg_send![small, buttonX]) {
                        down.push(B::Start);
                    }
                }
            }
        }
        (self.left, self.right) = (left, right);
        for b in [B::A, B::B, B::X, B::Y, B::L1, B::R1, B::L2, B::R2, B::L3, B::R3, B::Start, B::Select, B::Up, B::Down, B::Left, B::Right] {
            self.press(b, down.contains(&b));
        }
        if left.0.abs() > 0.5 || left.1.abs() > 0.5 || right.0.abs() > 0.5 || right.1.abs() > 0.5 {
            self.on = true;
        }
        // L'Apple TV n'a ni souris ni ecran tactile : la manette est toujours l'appareil en main.
        if cfg!(target_os = "tvos") {
            self.on = true;
        }
    }

    fn holds(&self, b: B) -> bool {
        self.held.contains(&b)
    }

    /// A chaque image : la manette devient des touches, un manche, un curseur. `playing` : en jeu.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(&mut self, inp: &mut Input, keys: &Controls, playing: bool, dt: f32, w: f32, h: f32, s: f32, osk: &mut Osk) {
        let (pressed, released) = (std::mem::take(&mut self.pressed), std::mem::take(&mut self.released));
        if !self.on && pressed.is_empty() && released.is_empty() {
            return;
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
            // Le regard : plus on pousse, plus il tourne vite.
            let turn = |v: f32| v * v.abs().sqrt() * 760.0 * dt;
            inp.dx += turn(right.0);
            inp.dy += turn(right.1) * 0.75;
            for b in &pressed {
                match b {
                    B::B | B::R3 => self.sneak = !self.sneak,
                    B::Y => inp.pressed.push(keys.key(Act::Inventory)),
                    B::X | B::Up => inp.pressed.push(keys.key(Act::Camera)),
                    // La croix vers le bas : les deux mains echangent ce qu'elles tiennent.
                    B::Down => inp.pressed.push(keys.key(Act::SwapHands)),
                    B::Select => inp.pressed.push(keys.key(Act::Chat)),
                    B::Start => inp.pressed.push(KeyCode::Escape),
                    B::R1 | B::Right => inp.scroll -= 1.0,
                    B::L1 | B::Left => inp.scroll += 1.0,
                    B::R2 => {
                        inp.lmb = true;
                        inp.lmb_click = true;
                    }
                    B::L2 => {
                        inp.rmb = true;
                        inp.rmb_click = true;
                    }
                    _ => {}
                }
            }
            for b in &released {
                match b {
                    B::R2 => inp.lmb = false,
                    B::L2 => inp.rmb = false,
                    _ => {}
                }
            }
            hold(inp, keys.key(Act::Jump), self.holds(B::A));
            hold(inp, keys.key(Act::Down), self.sneak);
            hold(inp, keys.key(Act::Sprint), self.holds(B::L3) || (left.1 > 0.92 && left.0.abs() < 0.5));
        } else {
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
                    B::Y => inp.pressed.push(keys.key(Act::Inventory)),
                    B::R1 => inp.scroll -= 1.0,
                    B::L1 => inp.scroll += 1.0,
                    _ => {}
                }
            }
            for b in &released {
                match b {
                    B::A | B::R2 => inp.lmb = false,
                    B::X | B::L2 => inp.rmb = false,
                    _ => {}
                }
            }
        }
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
        p.apply(&mut inp, &keys, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.stick.is_none() && inp.keys.is_empty());
        p.axis(1, -1.0);
        p.axis(11, 0.8);
        p.press(B::A, true);
        p.press(B::R2, true);
        p.press(B::R1, true);
        p.apply(&mut inp, &keys, true, 0.016, W, H, 1.0, &mut osk);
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
        p.apply(&mut inp, &keys, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.stick.is_none() && !inp.lmb && !inp.keys.contains(&keys.key(Act::Jump)));
        // B s'accroupit et le reste ; un menu s'ouvre : on se releve.
        p.press(B::B, true);
        p.apply(&mut inp, &keys, true, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.keys.contains(&keys.key(Act::Down)));
        p.apply(&mut inp, &keys, false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.keys.contains(&keys.key(Act::Down)));
    }

    #[test]
    fn in_menus_the_stick_pushes_a_cursor_and_a_clicks() {
        let (mut p, mut inp, keys, mut osk) = world();
        inp.mouse = (100.0, 100.0);
        // La croix d'une telecommande pousse le curseur ; il ne sort pas de l'ecran.
        p.press(B::Right, true);
        p.apply(&mut inp, &keys, false, 0.1, W, H, 1.0, &mut osk);
        assert!(inp.mouse.0 > 120.0 && inp.mouse.1 == 100.0, "{:?}", inp.mouse);
        p.press(B::Right, false);
        p.axis(0, -1.0);
        p.apply(&mut inp, &keys, false, 10.0, W, H, 1.0, &mut osk);
        assert_eq!(inp.mouse.0, 0.0);
        p.axis(0, 0.0);
        p.press(B::A, true);
        p.apply(&mut inp, &keys, false, 0.016, W, H, 1.0, &mut osk);
        assert!(inp.lmb && inp.lmb_click);
        p.press(B::A, false);
        p.press(B::B, true);
        p.apply(&mut inp, &keys, false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.lmb && inp.pressed.contains(&KeyCode::Escape));
        // Un champ attend du texte : A, sur le clavier a l'ecran, tape la lettre au lieu de cliquer.
        crate::osk::want("");
        crate::osk::open(true);
        osk.frame(true);
        inp.mouse = (W / 2.0, H - 5.0);
        inp.lmb_click = false;
        p.press(B::A, true);
        p.apply(&mut inp, &keys, false, 0.016, W, H, 1.0, &mut osk);
        assert!(!inp.lmb_click && inp.text == " ", "{:?}", inp.text);
    }
}
