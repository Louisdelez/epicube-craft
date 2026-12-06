//! G17 : l'écran d'un bloc de commande ou d'un meirei-guruma (CommandBlockEditScreen, MinecartCommandBlockEditScreen ;
//! les règles dans `shared::meirei`) :
//! - le champ de la commande (on ne voit que sa fin quand elle déborde), la dernière réponse et le bouton qui la suit
//!   ou non ;
//! - pour le bloc : le mode (impulsion, chaîne, répétition), conditionnel ou non, toujours actif ou sous le ki ;
//! - Entrée vaut « Terminé », Échap « Annuler ».
use crate::ui::Ui;
use crate::Input;
use shared::meirei::{self as mr, Data};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Mode,
    Cond,
    Auto,
    Track,
    Done,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    Close,
    Send,
}

pub struct Screen {
    /// La case du bloc (repère du client), ou le meirei-guruma.
    pub pos: Option<[i32; 3]>,
    pub cart: Option<u32>,
    pub mode: u8,
    pub cond: bool,
    pub data: Data,
}

type Rect = [f32; 4];

fn inside(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}

impl Screen {
    pub fn open(pos: Option<[i32; 3]>, cart: Option<u32>, data: Data, mode: u8, cond: bool) -> Screen {
        Screen { pos, cart, mode: mode.min(2), cond, data }
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return Outcome::Close,
                KeyCode::Enter | KeyCode::NumpadEnter => return Outcome::Send,
                _ => {}
            }
        }
        let t = &mut self.data.command;
        for _ in 0..inp.backspace {
            t.pop();
        }
        for c in inp.text.chars().filter(|c| !c.is_control()) {
            if t.chars().count() < mr::MAX_LEN {
                t.push(c);
            }
        }
        Outcome::Stay
    }

    /// Le champ de la commande, celui de la réponse, et les boutons.
    pub fn layout(&self, w: f32, h: f32, s: f32) -> (Rect, Rect, Vec<(Btn, Rect)>) {
        let pw = (w - 24.0 * s).min(356.0 * s);
        let x = ((w - pw) / 2.0).floor();
        let y = ((h - 170.0 * s) / 2.0).floor().max(0.0);
        let (fh, bh) = (16.0 * s, 18.0 * s);
        let cmd = [x, y + 24.0 * s, pw, fh];
        let out = [x, y + 62.0 * s, pw - bh - 4.0 * s, fh];
        let mut b = vec![(Btn::Track, [x + pw - bh, y + 61.0 * s, bh, bh])];
        if self.cart.is_none() {
            let third = (pw - 8.0 * s) / 3.0;
            for (k, btn) in [Btn::Mode, Btn::Cond, Btn::Auto].into_iter().enumerate() {
                b.push((btn, [x + k as f32 * (third + 4.0 * s), y + 96.0 * s, third, bh]));
            }
        }
        let by = y + 136.0 * s;
        b.push((Btn::Done, [x + pw / 2.0 - 104.0 * s, by, 100.0 * s, bh + 2.0 * s]));
        b.push((Btn::Cancel, [x + pw / 2.0 + 4.0 * s, by, 100.0 * s, bh + 2.0 * s]));
        (cmd, out, b)
    }

    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        let (_, _, buttons) = self.layout(w, h, s);
        let Some((b, _)) = buttons.iter().find(|(_, r)| inside(mouse, *r)) else { return Outcome::Stay };
        match b {
            Btn::Mode => self.mode = (self.mode + 1) % 3,
            Btn::Cond => self.cond = !self.cond,
            Btn::Auto => self.data.auto = !self.data.auto,
            Btn::Track => {
                self.data.track = !self.data.track;
                if !self.data.track {
                    self.data.last.clear();
                }
            }
            Btn::Done => return Outcome::Send,
            Btn::Cancel => return Outcome::Close,
        }
        Outcome::Stay
    }

    fn label(&self, b: Btn) -> String {
        match b {
            Btn::Mode => mr::MODES[self.mode as usize].to_string(),
            Btn::Cond => if self.cond { "Conditionnel" } else { "Inconditionnel" }.into(),
            Btn::Auto => if self.data.auto { "Toujours actif" } else { "Sous le ki" }.into(),
            Btn::Track => if self.data.track { "O" } else { "X" }.into(),
            Btn::Done => "Terminé".into(),
            Btn::Cancel => "Annuler".into(),
        }
    }

    /// La fin d'un texte qui tient dans `width`.
    fn tail(text: &str, width: f32, s: f32) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut from = 0;
        while from < chars.len() && Ui::text_width(&chars[from..].iter().collect::<String>(), s) > width {
            from += 1;
        }
        chars[from..].iter().collect()
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        crate::osk::want(&self.data.command);
        crate::osk::open(false);
        ui.rect(0.0, 0.0, w, h, [0.02, 0.02, 0.06, 0.78]);
        let (cmd, out, buttons) = self.layout(w, h, s);
        let title = if self.cart.is_some() { "Meirei-guruma" } else { "Meirei-ban" };
        ui.text(cmd[0], cmd[1] - 22.0 * s, s, title, [1.0, 0.86, 0.5, 1.0]);
        ui.text(cmd[0], cmd[1] - 10.0 * s, s, "Commande", [0.7, 0.72, 0.8, 1.0]);
        ui.rect(cmd[0] - s, cmd[1] - s, cmd[2] + 2.0 * s, cmd[3] + 2.0 * s, [1.0; 4]);
        ui.rect(cmd[0], cmd[1], cmd[2], cmd[3], [0.0, 0.0, 0.0, 1.0]);
        let blink = (clock * 2.0) as i32 % 2 == 0;
        let shown = Self::tail(&format!("{}{}", self.data.command, if blink { "_" } else { "" }), cmd[2] - 6.0 * s, s);
        ui.text(cmd[0] + 3.0 * s, cmd[1] + 4.0 * s, s, &shown, [0.88, 0.88, 0.88, 1.0]);
        ui.text(out[0], out[1] - 10.0 * s, s, "Réponse précédente", [0.7, 0.72, 0.8, 1.0]);
        ui.rect(out[0] - s, out[1] - s, out[2] + 2.0 * s, out[3] + 2.0 * s, [0.45, 0.45, 0.5, 1.0]);
        ui.rect(out[0], out[1], out[2], out[3], [0.0, 0.0, 0.0, 1.0]);
        let last = Self::tail(&self.data.last, out[2] - 6.0 * s, s);
        ui.text(out[0] + 3.0 * s, out[1] + 4.0 * s, s, &last, [0.66, 0.66, 0.7, 1.0]);
        for (b, r) in &buttons {
            let fill = if inside(mouse, *r) { [0.93, 0.36, 0.32, 1.0] } else { [0.78, 0.22, 0.2, 1.0] };
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, crate::ui::INK);
            ui.rect(r[0], r[1], r[2], r[3], fill);
            let label = self.label(*b);
            ui.text((r[0] + (r[2] - Ui::text_width(&label, s)) / 2.0).floor(), r[1] + (r[3] - 8.0 * s) / 2.0, s, &label, [1.0; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_screen_types_and_cycles() {
        let mut sc = Screen::open(Some([1, 2, 3]), None, Data::decode(""), mr::IMPULSE, false);
        let inp = Input { text: "dire salut".into(), ..Default::default() };
        assert_eq!(sc.keys(&inp), Outcome::Stay);
        assert_eq!(sc.data.command, "dire salut");
        let (_, _, b) = sc.layout(800.0, 600.0, 1.0);
        let at = |k: Btn| b.iter().find(|x| x.0 == k).map(|x| (x.1[0] + 1.0, x.1[1] + 1.0)).unwrap();
        sc.click(at(Btn::Mode), 800.0, 600.0, 1.0);
        sc.click(at(Btn::Cond), 800.0, 600.0, 1.0);
        sc.click(at(Btn::Auto), 800.0, 600.0, 1.0);
        assert_eq!((sc.mode, sc.cond, sc.data.auto), (mr::CHAIN, true, true));
        assert_eq!(sc.click(at(Btn::Done), 800.0, 600.0, 1.0), Outcome::Send);
        let enter = Input { pressed: vec![KeyCode::Escape], ..Default::default() };
        assert_eq!(sc.keys(&enter), Outcome::Close);
        // Le meirei-guruma n'a ni mode, ni condition, ni ki.
        let cart = Screen::open(None, Some(9), Data::default(), 0, false);
        assert_eq!(cart.layout(800.0, 600.0, 1.0).2.len(), 3);
    }
}
