//! Les ecrans du kensa et du shiken (TestBlockEditScreen, TestInstanceBlockEditScreen ; les regles dans
//! `shared::kensa`) : un formulaire de champs et de boutons. Tab passe d'un champ a l'autre, Entree vaut « Terminé »,
//! Echap « Annuler ».
use crate::ui::Ui;
use crate::Input;
use shared::kensa::{self as ks, Trial};
use winit::keyboard::KeyCode;

type Rect = [f32; 4];

fn inside(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}

/// Ce que l'ecran demande au jeu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    Close,
    /// Envoyer les champs, avec ce qu'on demande (shiken : 0 rien de plus, 1 remettre, 2 lancer).
    Send(u8),
}

/// Un formulaire : un titre, des champs (legende, texte, nombre ?), des boutons (cle, legende), le champ actif.
struct Form {
    title: &'static str,
    fields: Vec<(&'static str, String, bool)>,
    buttons: Vec<(u8, String)>,
    focus: usize,
}

/// Les cles des boutons communs.
const DONE: u8 = 100;
const CANCEL: u8 = 101;

/// Ce qu'un formulaire a vu : rien, un bouton.
enum Hit {
    None,
    Button(u8),
}

impl Form {
    fn keys(&mut self, inp: &Input) -> Option<Outcome> {
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return Some(Outcome::Close),
                KeyCode::Enter | KeyCode::NumpadEnter => return Some(Outcome::Send(0)),
                KeyCode::Tab if !self.fields.is_empty() => self.focus = (self.focus + 1) % self.fields.len(),
                _ => {}
            }
        }
        if let Some((_, t, number)) = self.fields.get_mut(self.focus) {
            for _ in 0..inp.backspace {
                t.pop();
            }
            for c in inp.text.chars() {
                let ok = if *number { c.is_ascii_digit() } else { !c.is_control() };
                if ok && t.chars().count() < if *number { 6 } else { shared::hinagata::MAX_NAME } {
                    t.push(c);
                }
            }
        }
        None
    }

    fn layout(&self, w: f32, h: f32, s: f32) -> (Vec<Rect>, Vec<Rect>) {
        let pw = 300.0 * s;
        let x = ((w - pw) / 2.0).floor();
        let y = ((h - 200.0 * s) / 2.0).floor().max(0.0);
        let fields = (0..self.fields.len()).map(|k| [x, y + 30.0 * s + k as f32 * 28.0 * s, pw, 14.0 * s]).collect();
        let row = y + 30.0 * s + self.fields.len() as f32 * 28.0 * s;
        let extra: Vec<&(u8, String)> = self.buttons.iter().filter(|b| b.0 < DONE).collect();
        let bw = if extra.is_empty() { 0.0 } else { (pw - 4.0 * s * (extra.len() as f32 - 1.0)) / extra.len() as f32 };
        let mut buttons = Vec::new();
        let mut k = 0;
        for b in &self.buttons {
            buttons.push(match b.0 {
                DONE => [x + pw / 2.0 - 104.0 * s, y + 180.0 * s, 100.0 * s, 20.0 * s],
                CANCEL => [x + pw / 2.0 + 4.0 * s, y + 180.0 * s, 100.0 * s, 20.0 * s],
                _ => {
                    k += 1;
                    [x + (k - 1) as f32 * (bw + 4.0 * s), row, bw, 16.0 * s]
                }
            });
        }
        (fields, buttons)
    }

    fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Hit {
        let (fields, buttons) = self.layout(w, h, s);
        if let Some(k) = fields.iter().position(|r| inside(mouse, *r)) {
            self.focus = k;
            return Hit::None;
        }
        buttons.iter().position(|r| inside(mouse, *r)).map_or(Hit::None, |k| Hit::Button(self.buttons[k].0))
    }

    fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32), status: &str) {
        let (w, h) = (ui.w, ui.h);
        if let Some(f) = self.fields.get(self.focus) {
            crate::osk::want(&f.1);
            crate::osk::open(false);
        }
        ui.rect(0.0, 0.0, w, h, [0.02, 0.02, 0.06, 0.78]);
        let (fields, buttons) = self.layout(w, h, s);
        let x0 = ((w - 300.0 * s) / 2.0).floor();
        let y0 = ((h - 200.0 * s) / 2.0).floor().max(0.0);
        ui.text(x0, y0 + 4.0 * s, s, self.title, [1.0, 0.86, 0.5, 1.0]);
        if !status.is_empty() {
            ui.text(x0 + 300.0 * s - Ui::text_width(status, s), y0 + 4.0 * s, s, status, [0.75, 0.9, 0.75, 1.0]);
        }
        let blink = (clock * 2.0) as i32 % 2 == 0;
        for (k, r) in fields.iter().enumerate() {
            let (cap, t, _) = &self.fields[k];
            ui.text(r[0], r[1] - 10.0 * s, s, cap, [0.7, 0.72, 0.8, 1.0]);
            let on = self.focus == k;
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, if on { [1.0; 4] } else { [0.45, 0.45, 0.5, 1.0] });
            ui.rect(r[0], r[1], r[2], r[3], [0.0, 0.0, 0.0, 1.0]);
            let shown = if on && blink { format!("{t}_") } else { t.clone() };
            ui.text(r[0] + 3.0 * s, r[1] + 3.0 * s, s, &shown, [0.88, 0.88, 0.88, 1.0]);
        }
        for (k, r) in buttons.iter().enumerate() {
            let label = &self.buttons[k].1;
            let fill = if inside(mouse, *r) { [0.93, 0.36, 0.32, 1.0] } else { [0.78, 0.22, 0.2, 1.0] };
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, crate::ui::INK);
            ui.rect(r[0], r[1], r[2], r[3], fill);
            ui.text((r[0] + (r[2] - Ui::text_width(label, s)) / 2.0).floor(), r[1] + (r[3] - 8.0 * s) / 2.0, s, label, [1.0; 4]);
        }
    }
}

/// L'ecran d'un kensa : son mode, son message.
pub struct KensaScreen {
    pub pos: [i32; 3],
    pub mode: u8,
    form: Form,
}

impl KensaScreen {
    pub fn open(pos: [i32; 3], m: u8, message: &str) -> KensaScreen {
        let mut s = KensaScreen { pos, mode: ks::mode(m), form: Form { title: "Kensa", fields: vec![("Message", message.to_string(), false)], buttons: Vec::new(), focus: 0 } };
        s.relabel();
        s
    }

    fn relabel(&mut self) {
        self.form.buttons = vec![(0, format!("Mode : {}", ks::MODES[self.mode as usize])), (DONE, "Terminé".into()), (CANCEL, "Annuler".into())];
    }

    pub fn message(&self) -> String {
        self.form.fields[0].1.clone()
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        self.form.keys(inp).unwrap_or(Outcome::Stay)
    }

    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        match self.form.click(mouse, w, h, s) {
            Hit::Button(0) => {
                self.mode = (self.mode + 1) & 3;
                self.relabel();
                Outcome::Stay
            }
            Hit::Button(DONE) => Outcome::Send(0),
            Hit::Button(CANCEL) => Outcome::Close,
            _ => Outcome::Stay,
        }
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        self.form.draw(ui, s, clock, mouse, "");
    }
}

/// L'ecran d'un shiken : le modele, la duree, la mise en place, la rotation ; « Remettre », « Lancer ».
pub struct ShikenScreen {
    pub pos: [i32; 3],
    pub trial: Trial,
    state: u8,
    form: Form,
}

impl ShikenScreen {
    pub fn open(pos: [i32; 3], m: u8, trial: Trial) -> ShikenScreen {
        let fields = vec![("Modèle", trial.model.clone(), false), ("Durée (ticks)", trial.max_ticks.to_string(), true), ("Mise en place (ticks)", trial.setup_ticks.to_string(), true)];
        let mut s = ShikenScreen { pos, trial, state: m & 3, form: Form { title: "Shiken", fields, buttons: Vec::new(), focus: 0 } };
        s.relabel();
        s
    }

    fn relabel(&mut self) {
        self.form.buttons = vec![(0, shared::hinagata::ROTATIONS[(self.trial.rotation & 3) as usize].to_string()), (1, "Remettre".into()), (2, "Lancer".into()), (DONE, "Terminé".into()), (CANCEL, "Annuler".into())];
    }

    pub fn collect(&self) -> Trial {
        let mut t = self.trial.clone();
        t.model = self.form.fields[0].1.trim().to_lowercase();
        t.max_ticks = self.form.fields[1].1.parse().unwrap_or(t.max_ticks);
        t.setup_ticks = self.form.fields[2].1.parse().unwrap_or(t.setup_ticks);
        Trial::decode(&t.encode())
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        self.form.keys(inp).unwrap_or(Outcome::Stay)
    }

    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        match self.form.click(mouse, w, h, s) {
            Hit::Button(0) => {
                self.trial.rotation = (self.trial.rotation + 1) & 3;
                self.relabel();
                Outcome::Stay
            }
            Hit::Button(1) => Outcome::Send(1),
            Hit::Button(2) => Outcome::Send(2),
            Hit::Button(DONE) => Outcome::Send(0),
            Hit::Button(CANCEL) => Outcome::Close,
            _ => Outcome::Stay,
        }
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let mut status = format!("Épreuve {}", ks::STATES[self.state as usize]);
        if !self.trial.status.is_empty() && self.state >= ks::PASSED {
            status = format!("{status} : {}", self.trial.status);
        }
        self.form.draw(ui, s, clock, mouse, &status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(pressed: Vec<KeyCode>, text: &str, backspace: u32) -> Input {
        Input { pressed, text: text.to_string(), backspace, ..Default::default() }
    }

    /// D17e : le mode du kensa, son message ; l'epreuve du shiken, sa rotation, « Lancer ».
    #[test]
    fn the_trial_screens_edit_their_fields() {
        let (w, h, s) = (1280.0, 720.0, 1.0);
        let mut k = KensaScreen::open([0, 0, 0], ks::LOG, "a");
        k.keys(&key(vec![], "bc", 1));
        assert_eq!(k.message(), "bc");
        let r = k.form.layout(w, h, s).1[0];
        k.click((r[0] + 2.0, r[1] + 2.0), w, h, s);
        assert_eq!(k.mode, ks::FAIL);
        assert_eq!(k.keys(&key(vec![KeyCode::Enter], "", 0)), Outcome::Send(0));
        let mut sh = ShikenScreen::open([0, 0, 0], ks::IDLE, Trial::default());
        sh.keys(&key(vec![], "Essai/OK", 0));
        sh.keys(&key(vec![KeyCode::Tab], "x5", 2));
        let b = sh.form.layout(w, h, s).1;
        sh.click((b[0][0] + 2.0, b[0][1] + 2.0), w, h, s);
        let t = sh.collect();
        assert_eq!((t.model.as_str(), t.max_ticks, t.rotation), ("essai/ok", 15, 1));
        assert_eq!(sh.click((b[2][0] + 2.0, b[2][1] + 2.0), w, h, s), Outcome::Send(2));
        // Les huit faces sont peintes dans l'atlas, et ni les modeles ni les objets ne les effacent.
        let mut img = crate::atlas::build();
        let _ = crate::models::build(&mut img);
        let _ = crate::items3d::build(&mut img);
        let at = crate::atlas::AT;
        let tl = crate::atlas::TILE;
        for tile in shared::blocks::t::KENSA as usize..shared::blocks::t::SHIKEN as usize + 4 {
            let (page, k) = (tile / 1024, tile % 1024);
            let (ox, oy) = ((k % 32) * tl, (k / 32) * tl);
            assert!(img.0[((page * at + oy + tl / 2) * at + ox + tl / 2) * 4 + 3] > 0, "tuile {tile} vide");
        }
    }
}
