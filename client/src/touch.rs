//! Commandes tactiles : sur un telephone ou une tablette, pas de clavier ni de souris. Le pouce gauche
//! deplace (un manche qui apparait ou l'on pose le doigt), le reste de l'ecran tourne le regard, et des
//! boutons font sauter, frapper, utiliser, s'accroupir. Dans les menus, le doigt est une souris.
//!
//! Tout cela se traduit dans le meme `Input` que le clavier et la souris : le jeu ne fait pas la difference.
use crate::controls::{Act, Controls};
use crate::ui::Ui;
use crate::Input;
use std::collections::HashMap;
use winit::keyboard::KeyCode;

/// Rayon du manche, en unites d'interface.
const STICK_R: f32 = 34.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Jump,
    Hit,
    Use,
    Sneak,
    Pause,
    Inventory,
    Chat,
    View,
}

#[derive(Clone, Copy)]
enum Role {
    Stick,
    Look,
    Button(Btn),
    /// Dans un menu : le doigt tient lieu de souris.
    Pointer,
}

struct Finger {
    role: Role,
    start: (f32, f32),
    pos: (f32, f32),
}

#[derive(Default)]
pub struct Touch {
    /// Vrai des qu'un doigt a touche l'ecran (ou sur un appareil tactile) : les commandes s'affichent.
    pub on: bool,
    fingers: HashMap<u64, Finger>,
    sneak: bool,
}

/// Marges a laisser a gauche et a droite, en pixels : l'encoche et les coins arrondis d'un telephone tenu
/// en paysage. Le jeu les releve aupres du systeme a chaque image.
static INSETS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_insets(left: f32, right: f32) {
    let pack = ((left.clamp(0.0, 4000.0) as u32) << 16) | right.clamp(0.0, 4000.0) as u32;
    INSETS.store(pack, std::sync::atomic::Ordering::Relaxed);
}

fn insets() -> (f32, f32) {
    let pack = INSETS.load(std::sync::atomic::Ordering::Relaxed);
    ((pack >> 16) as f32, (pack & 0xffff) as f32)
}

/// Place des boutons : (bouton, centre x, centre y, demi-cote, texte), pour un ecran de `w` x `h` pixels.
pub fn buttons(w: f32, h: f32, s: f32) -> Vec<(Btn, f32, f32, f32, &'static str)> {
    let u = |v: f32| v * s;
    // Rien sous l'encoche : tout se joue entre les deux marges.
    let (left, right) = insets();
    let w = w - right;
    // Sur un telephone, le haut de l'ecran porte la barre du systeme : les boutons passent dessous.
    let top = if cfg!(any(target_os = "android", target_os = "ios", target_os = "tvos")) { u(12.0) } else { 0.0 };
    vec![
        (Btn::Jump, w - u(38.0), h - u(62.0), u(19.0), "Saut"),
        (Btn::Hit, w - u(86.0), h - u(44.0), u(19.0), "Frapper"),
        (Btn::Use, w - u(74.0), h - u(96.0), u(19.0), "Utiliser"),
        (Btn::Sneak, w - u(128.0), h - u(34.0), u(13.0), "Bas"),
        (Btn::Pause, left + u(14.0), top + u(14.0), u(10.0), "II"),
        (Btn::Chat, left + u(38.0), top + u(14.0), u(10.0), "..."),
        (Btn::Inventory, w - u(14.0), top + u(40.0), u(10.0), "Sac"),
        (Btn::View, w - u(38.0), top + u(40.0), u(10.0), "Vue"),
    ]
}

/// La barre rapide : case sous le doigt, s'il y en a une.
fn hotbar(x: f32, y: f32, w: f32, h: f32, s: f32) -> Option<usize> {
    let cell = 20.0 * s;
    let (bx, by) = (((w - 9.0 * cell) / 2.0).floor(), h - cell - 3.0 * s);
    (y >= by && y < by + cell && x >= bx && x < bx + 9.0 * cell).then(|| ((x - bx) / cell) as usize)
}

impl Touch {
    /// `on` : l'appareil est tactile, les commandes s'affichent d'entree.
    pub fn new(on: bool) -> Touch {
        Touch { on, ..Default::default() }
    }

    /// Un doigt se pose. `playing` : on est en jeu, sans fenetre ouverte.
    #[allow(clippy::too_many_arguments)]
    pub fn down(&mut self, id: u64, x: f32, y: f32, playing: bool, w: f32, h: f32, s: f32, keys: &Controls, inp: &mut Input) {
        self.on = true;
        let role = if !playing {
            inp.mouse = (x, y);
            inp.lmb = true;
            inp.lmb_click = true;
            Role::Pointer
        } else if let Some((b, ..)) = buttons(w, h, s).into_iter().find(|(_, cx, cy, r, _)| (x - cx).abs() <= *r && (y - cy).abs() <= *r) {
            match b {
                Btn::Hit => {
                    inp.lmb = true;
                    inp.lmb_click = true;
                }
                Btn::Use => {
                    inp.rmb = true;
                    inp.rmb_click = true;
                }
                Btn::Sneak => self.sneak = !self.sneak,
                Btn::Pause => inp.pressed.push(KeyCode::Escape),
                Btn::Inventory => inp.pressed.push(keys.key(Act::Inventory)),
                Btn::Chat => inp.pressed.push(keys.key(Act::Chat)),
                Btn::View => inp.pressed.push(keys.key(Act::Camera)),
                Btn::Jump => {}
            }
            Role::Button(b)
        } else if let Some(slot) = hotbar(x, y, w, h, s) {
            inp.pressed.push(keys.slot(slot));
            Role::Pointer
        } else if x < w * 0.42 && y > h * 0.3 {
            Role::Stick
        } else {
            Role::Look
        };
        self.fingers.insert(id, Finger { role, start: (x, y), pos: (x, y) });
    }

    pub fn moved(&mut self, id: u64, x: f32, y: f32, inp: &mut Input) {
        let Some(f) = self.fingers.get_mut(&id) else { return };
        let (dx, dy) = (x - f.pos.0, y - f.pos.1);
        f.pos = (x, y);
        match f.role {
            // Le regard suit le doigt, un peu plus vite qu'une souris : l'ecran est petit.
            Role::Look => {
                inp.dx += dx * 1.6;
                inp.dy += dy * 1.6;
            }
            Role::Pointer => {
                inp.mouse = (x, y);
                // Glisser fait defiler les listes.
                inp.scroll += dy / 24.0;
            }
            _ => {}
        }
    }

    pub fn up(&mut self, id: u64, inp: &mut Input) {
        let Some(f) = self.fingers.remove(&id) else { return };
        match f.role {
            Role::Button(Btn::Hit) => inp.lmb = false,
            Role::Button(Btn::Use) => inp.rmb = false,
            Role::Pointer => inp.lmb = false,
            _ => {}
        }
    }

    /// Le manche : de combien il est pousse, de -1 a 1 (droite, avant).
    fn stick(&self, s: f32) -> Option<(f32, f32)> {
        let f = self.fingers.values().find(|f| matches!(f.role, Role::Stick))?;
        let (dx, dy) = ((f.pos.0 - f.start.0) / (STICK_R * s), (f.start.1 - f.pos.1) / (STICK_R * s));
        let len = (dx * dx + dy * dy).sqrt();
        Some(if len > 1.0 { (dx / len, dy / len) } else { (dx, dy) })
    }

    fn holds(&self, b: Btn) -> bool {
        self.fingers.values().any(|f| matches!(f.role, Role::Button(x) if x == b))
    }

    /// A chaque image : ce que tiennent les doigts devient des touches tenues. `playing` : en jeu.
    pub fn apply(&mut self, inp: &mut Input, keys: &Controls, playing: bool, s: f32) {
        if !self.on {
            return;
        }
        if !playing {
            // Hors du jeu, plus de manche ni de bouton tenu.
            self.fingers.retain(|_, f| matches!(f.role, Role::Pointer));
            self.sneak = false;
        }
        let stick = if playing { self.stick(s) } else { None };
        inp.stick = stick;
        let mut hold = |key: KeyCode, on: bool| {
            if on {
                inp.keys.insert(key);
            } else {
                inp.keys.remove(&key);
            }
        };
        hold(keys.key(Act::Jump), playing && self.holds(Btn::Jump));
        hold(keys.key(Act::Down), playing && self.sneak);
        // Le manche pousse a fond vers l'avant : on court.
        hold(keys.key(Act::Sprint), stick.is_some_and(|(x, y)| y > 0.9 && x.abs() < 0.5));
    }

    /// Dessine les commandes par-dessus le jeu.
    pub fn draw(&self, ui: &mut Ui, s: f32) {
        let (w, h) = (ui.w, ui.h);
        let pad = |ui: &mut Ui, cx: f32, cy: f32, r: f32, lit: bool| {
            let fill = if lit { [1.0, 0.86, 0.36, 0.55] } else { [0.02, 0.03, 0.06, 0.5] };
            // Un carre aux coins rabattus : un bouton rond, a la maniere du jeu.
            ui.rect(cx - r + 2.0 * s, cy - r, 2.0 * (r - 2.0 * s), 2.0 * r, fill);
            ui.rect(cx - r, cy - r + 2.0 * s, 2.0 * s, 2.0 * (r - 2.0 * s), fill);
            ui.rect(cx + r - 2.0 * s, cy - r + 2.0 * s, 2.0 * s, 2.0 * (r - 2.0 * s), fill);
        };
        for (b, cx, cy, r, text) in buttons(w, h, s) {
            let lit = self.holds(b) || (b == Btn::Sneak && self.sneak);
            pad(ui, cx, cy, r, lit);
            ui.text((cx - Ui::text_width(text, s) / 2.0).floor(), (cy - 4.0 * s).floor(), s, text, [1.0, 1.0, 1.0, 0.85]);
        }
        // Le manche : son socle la ou le pouce s'est pose, et sa tete sous le pouce.
        match self.fingers.values().find(|f| matches!(f.role, Role::Stick)) {
            Some(f) => {
                let (sx, sy) = self.stick(s).unwrap_or((0.0, 0.0));
                pad(ui, f.start.0, f.start.1, STICK_R * s, false);
                pad(ui, f.start.0 + sx * STICK_R * s, f.start.1 - sy * STICK_R * s, 13.0 * s, true);
            }
            None => {
                let (cx, cy) = (insets().0 + 56.0 * s, h - 60.0 * s);
                pad(ui, cx, cy, STICK_R * s, false);
                pad(ui, cx, cy, 13.0 * s, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> (Touch, Input, Controls) {
        (Touch::default(), Input::default(), Controls::default())
    }

    const W: f32 = 800.0;
    const H: f32 = 400.0;

    #[test]
    fn the_left_thumb_moves_and_the_rest_of_the_screen_looks() {
        let (mut t, mut inp, keys) = world();
        // Le pouce gauche se pose, pousse vers l'avant-droite : le manche suit, borne a 1.
        t.down(1, 100.0, 300.0, true, W, H, 1.0, &keys, &mut inp);
        t.moved(1, 117.0, 283.0, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        let (x, y) = inp.stick.expect("le manche est tenu");
        assert!((x - 0.5).abs() < 0.01 && (y - 0.5).abs() < 0.01, "{x} {y}");
        t.moved(1, 100.0, 100.0, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        assert_eq!(inp.stick, Some((0.0, 1.0)));
        assert!(inp.keys.contains(&keys.key(Act::Sprint)), "pousse a fond vers l'avant, on court");
        // Un autre doigt, a droite, tourne le regard sans toucher au manche.
        t.down(2, 500.0, 150.0, true, W, H, 1.0, &keys, &mut inp);
        t.moved(2, 520.0, 140.0, &mut inp);
        assert!(inp.dx > 0.0 && inp.dy < 0.0 && !inp.lmb);
        // Le pouce se leve : on s'arrete.
        t.up(1, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        assert!(inp.stick.is_none() && !inp.keys.contains(&keys.key(Act::Sprint)));
    }

    #[test]
    fn buttons_hold_keys_and_the_finger_is_a_mouse_in_menus() {
        let (mut t, mut inp, keys) = world();
        let at = |b: Btn| buttons(W, H, 1.0).into_iter().find(|x| x.0 == b).map(|x| (x.1, x.2)).unwrap();
        // Sauter se tient ; frapper clique puis tient ; s'accroupir bascule.
        let (jx, jy) = at(Btn::Jump);
        t.down(1, jx, jy, true, W, H, 1.0, &keys, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        assert!(inp.keys.contains(&keys.key(Act::Jump)));
        let (hx, hy) = at(Btn::Hit);
        t.down(2, hx, hy, true, W, H, 1.0, &keys, &mut inp);
        assert!(inp.lmb && inp.lmb_click);
        t.up(2, &mut inp);
        t.up(1, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        assert!(!inp.lmb && !inp.keys.contains(&keys.key(Act::Jump)));
        let (sx, sy) = at(Btn::Sneak);
        t.down(3, sx, sy, true, W, H, 1.0, &keys, &mut inp);
        t.up(3, &mut inp);
        t.apply(&mut inp, &keys, true, 1.0);
        assert!(inp.keys.contains(&keys.key(Act::Down)), "accroupi reste enclenche");
        // Un doigt sur la barre rapide choisit la case.
        t.down(4, W / 2.0 + 25.0, H - 10.0, true, W, H, 1.0, &keys, &mut inp);
        assert!(inp.pressed.contains(&keys.slot(5)), "{:?}", inp.pressed);
        t.up(4, &mut inp);
        // Dans un menu : le doigt clique et deplace le curseur ; plus rien n'est tenu.
        t.apply(&mut inp, &keys, false, 1.0);
        assert!(!inp.keys.contains(&keys.key(Act::Down)));
        t.down(5, 300.0, 200.0, false, W, H, 1.0, &keys, &mut inp);
        assert_eq!((inp.mouse, inp.lmb), ((300.0, 200.0), true));
        t.up(5, &mut inp);
        assert!(!inp.lmb);
    }
}
