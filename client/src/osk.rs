//! Clavier a l'ecran : sur un telephone, une tablette ou une television, pas de clavier. Des qu'un champ de
//! saisie attend du texte, ce clavier monte du bas de l'ecran ; on y tape au doigt ou a la manette. Ce qu'il
//! produit passe par le meme `Input` qu'un vrai clavier.
use crate::ui::Ui;
use crate::Input;
use std::cell::RefCell;
use winit::keyboard::KeyCode;

thread_local! {
    /// Le texte du champ actif, depose par ce champ quand il se dessine.
    static WANT: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Demande d'ouverture : 1, le champ vient d'etre ouvert par le jeu (le chat) ; 2, le joueur l'a touche.
    static OPEN: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Le joueur vient de toucher un champ (`touched`), ou le jeu d'en ouvrir un : le clavier monte.
pub fn open(touched: bool) {
    OPEN.with(|o| o.set(o.get().max(if touched { 2 } else { 1 })));
}

/// Un champ de saisie actif s'annonce, a chaque image, avec ce qu'il contient.
pub fn want(value: &str) {
    WANT.with(|w| *w.borrow_mut() = Some(value.to_string()));
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Ch(char),
    Shift,
    Back,
    Page,
    Space,
    Enter,
    Hide,
}

#[derive(Default)]
pub struct Osk {
    /// Ce que contient le champ actif ; None : aucun champ n'attend de texte.
    echo: Option<String>,
    shift: bool,
    symbols: bool,
    /// Le clavier est monte : un champ a ete touche.
    shown: bool,
    /// Le joueur a range le clavier ; il revient quand il touche un champ.
    hidden: bool,
}

const ROWS: [&str; 3] = ["1234567890", "azertyuiop", "qsdfghjklm"];
const SYMBOLS: [&str; 3] = ["1234567890", "@#&_-+()/*", "éèàçùâêîôû"];

impl Osk {
    /// A chaque image, apres le dessin : releve si un champ attend du texte. `device` : l'appareil n'a pas
    /// de clavier (tactile ou manette).
    pub fn frame(&mut self, device: bool) {
        let want = WANT.with(|w| w.borrow_mut().take());
        match OPEN.with(|o| o.replace(0)) {
            2 => (self.shown, self.hidden) = (true, false),
            1 => self.shown = true,
            _ => {}
        }
        if want.is_none() {
            (self.shown, self.hidden) = (false, false);
        }
        self.echo = want.filter(|_| device);
    }

    pub fn visible(&self) -> bool {
        self.echo.is_some() && self.shown && !self.hidden
    }

    fn rows(&self) -> Vec<Vec<(Key, f32)>> {
        let set = if self.symbols { SYMBOLS } else { ROWS };
        let up = |c: char| if self.shift { c.to_uppercase().next().unwrap_or(c) } else { c };
        let mut rows: Vec<Vec<(Key, f32)>> = set.iter().map(|r| r.chars().map(|c| (Key::Ch(up(c)), 1.0)).collect()).collect();
        let fourth = if self.symbols { "\":;!?,'" } else { "wxcvbn'" };
        let mut row = vec![(Key::Shift, 1.5)];
        row.extend(fourth.chars().map(|c| (Key::Ch(up(c)), 1.0)));
        row.push((Key::Back, 1.5));
        rows.push(row);
        rows.push(vec![(Key::Page, 1.5), (Key::Ch('/'), 1.0), (Key::Space, 3.5), (Key::Ch('.'), 1.0), (Key::Enter, 1.5), (Key::Hide, 1.5)]);
        rows
    }

    /// Les touches et leur place : (touche, x, y, largeur, hauteur).
    fn layout(&self, w: f32, h: f32, s: f32) -> Vec<(Key, f32, f32, f32, f32)> {
        let kh = (22.0 * s).min(h * 0.5 / 5.0).floor();
        let kw = (w / 10.0).min(40.0 * s).floor();
        let (x0, y0) = (((w - kw * 10.0) / 2.0).floor(), h - kh * 5.0);
        let mut out = Vec::new();
        for (j, row) in self.rows().into_iter().enumerate() {
            let mut x = x0;
            for (key, weight) in row {
                out.push((key, x, y0 + j as f32 * kh, kw * weight, kh));
                x += kw * weight;
            }
        }
        out
    }

    /// Haut de la zone du clavier (bandeau du texte compris).
    fn top(&self, h: f32, s: f32) -> f32 {
        h - (22.0 * s).min(h * 0.5 / 5.0).floor() * 5.0 - 16.0 * s
    }

    /// Un doigt (ou le curseur de la manette) tape en (x, y). Vrai si le clavier a pris le geste.
    pub fn tap(&mut self, x: f32, y: f32, w: f32, h: f32, s: f32, inp: &mut Input) -> bool {
        if !self.visible() || y < self.top(h, s) {
            return false;
        }
        let Some((key, ..)) = self.layout(w, h, s).into_iter().find(|(_, kx, ky, kw, kh)| x >= *kx && x < kx + kw && y >= *ky && y < ky + kh) else { return true };
        match key {
            Key::Ch(c) => {
                inp.text.push(c);
                self.shift = false;
            }
            Key::Space => inp.text.push(' '),
            Key::Back => inp.backspace += 1,
            Key::Shift => self.shift = !self.shift,
            Key::Page => self.symbols = !self.symbols,
            Key::Enter => inp.pressed.push(KeyCode::Enter),
            Key::Hide => self.hidden = true,
        }
        true
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, pointer: (f32, f32)) {
        if !self.visible() {
            return;
        }
        let (w, h) = (ui.w, ui.h);
        let top = self.top(h, s);
        ui.rect(0.0, top, w, h - top, [0.03, 0.03, 0.05, 0.96]);
        // Le texte en cours : le champ lui-meme est peut-etre sous le clavier.
        let echo = self.echo.as_deref().unwrap_or("");
        let tail: String = {
            let n = echo.chars().count();
            let room = ((w - 24.0 * s) / (6.0 * s)) as usize;
            echo.chars().skip(n.saturating_sub(room)).collect()
        };
        ui.bevel(6.0 * s, top + 2.0 * s, w - 12.0 * s, 12.0 * s, s, [0.05, 0.05, 0.07, 1.0], [0.02, 0.02, 0.03, 1.0], [0.55, 0.68, 0.9, 1.0]);
        ui.text(10.0 * s, top + 4.0 * s, s, &format!("{tail}_"), [1.0; 4]);
        for (key, x, y, kw, kh) in self.layout(w, h, s) {
            let over = pointer.0 >= x && pointer.0 < x + kw && pointer.1 >= y && pointer.1 < y + kh;
            let lit = over || (key == Key::Shift && self.shift) || (key == Key::Page && self.symbols);
            let fill = if lit { [0.3, 0.36, 0.5, 1.0] } else { [0.13, 0.13, 0.17, 1.0] };
            ui.bevel(x + s, y + s, kw - 2.0 * s, kh - 2.0 * s, s, fill, [0.06, 0.06, 0.08, 1.0], [0.36, 0.37, 0.44, 1.0]);
            let label = match key {
                Key::Ch(c) => c.to_string(),
                Key::Shift => "Maj".into(),
                Key::Back => "<-".into(),
                Key::Page => if self.symbols { "abc".into() } else { "#+=".into() },
                Key::Space => "espace".into(),
                Key::Enter => "OK".into(),
                Key::Hide => "Fermer".into(),
            };
            ui.text((x + (kw - Ui::text_width(&label, s)) / 2.0).floor(), (y + (kh - 8.0 * s) / 2.0).floor(), s, &label, [1.0; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f32 = 800.0;
    const H: f32 = 400.0;

    fn at(o: &Osk, key: Key) -> (f32, f32) {
        o.layout(W, H, 1.0).into_iter().find(|k| k.0 == key).map(|(_, x, y, w, h)| (x + w / 2.0, y + h / 2.0)).unwrap_or_else(|| panic!("pas de touche {key:?}"))
    }

    #[test]
    fn the_keyboard_rises_for_a_field_and_types_into_it() {
        let (mut o, mut inp) = (Osk::default(), Input::default());
        // Aucun champ : pas de clavier, les gestes passent.
        o.frame(true);
        assert!(!o.visible() && !o.tap(400.0, 390.0, W, H, 1.0, &mut inp));
        // Un champ actif ne suffit pas : le clavier monte quand on le touche, et seulement sur un appareil
        // sans clavier.
        want("bon");
        o.frame(true);
        assert!(!o.visible());
        want("bon");
        open(true);
        o.frame(false);
        assert!(!o.visible());
        want("bon");
        o.frame(true);
        assert!(o.visible());
        // Au-dessus du clavier, le geste reste au menu.
        assert!(!o.tap(400.0, 100.0, W, H, 1.0, &mut inp));
        for key in [Key::Shift, Key::Ch('J'), Key::Ch('o'), Key::Space, Key::Back, Key::Enter] {
            let (x, y) = at(&o, key);
            assert!(o.tap(x, y, W, H, 1.0, &mut inp), "{key:?}");
        }
        assert_eq!((inp.text.as_str(), inp.backspace), ("Jo ", 1));
        assert!(inp.pressed.contains(&KeyCode::Enter));
        // Les accents et la ponctuation sont sur la seconde page.
        let (x, y) = at(&o, Key::Page);
        o.tap(x, y, W, H, 1.0, &mut inp);
        let (x, y) = at(&o, Key::Ch('é'));
        o.tap(x, y, W, H, 1.0, &mut inp);
        assert!(inp.text.ends_with('é'));
        // Ferme, il reste ferme tant que le champ est actif, et revient au champ suivant.
        let (x, y) = at(&o, Key::Hide);
        o.tap(x, y, W, H, 1.0, &mut inp);
        want("bon");
        open(false);
        o.frame(true);
        assert!(!o.visible());
        want("bon");
        open(true);
        o.frame(true);
        assert!(o.visible());
    }
}
