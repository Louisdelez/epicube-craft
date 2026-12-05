//! L'ecran du kumiki (JigsawBlockEditScreen ; les regles dans `shared::kumiki`) : son nom, sa cible, sa reserve, son
//! bloc de remplacement, ses priorites, sa jointure (tourne vers le haut ou le bas) ; les niveaux et « garder les
//! kumiki » pour « Generer ». Tab passe d'un champ a l'autre, Entree vaut « Terminé », Echap « Annuler ».
use crate::ui::Ui;
use crate::Input;
use shared::kumiki::{self as kk, Joint};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Name,
    Target,
    Pool,
    Final,
    Place,
    Select,
    Levels,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Joint,
    Keep,
    Generate,
    Done,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    Close,
    /// Envoyer les champs ; avec « Generer » : (niveaux, garder les kumiki).
    Send(Option<(u8, bool)>),
}

const FIELDS: [Field; 7] = [Field::Name, Field::Target, Field::Pool, Field::Final, Field::Place, Field::Select, Field::Levels];

pub struct Screen {
    pub pos: [i32; 3],
    /// Tourne vers le haut ou le bas (la jointure compte).
    pub vertical: bool,
    pub joint: Joint,
    pub keep: bool,
    texts: Vec<(Field, String)>,
    pub focus: Field,
}

type Rect = [f32; 4];

fn inside(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}

impl Screen {
    pub fn open(pos: [i32; 3], meta: u8, joint: Joint) -> Screen {
        let j = &joint;
        let texts = vec![
            (Field::Name, j.name.clone()),
            (Field::Target, j.target.clone()),
            (Field::Pool, j.pool.clone()),
            (Field::Final, j.final_state.clone()),
            (Field::Place, j.place_priority.to_string()),
            (Field::Select, j.select_priority.to_string()),
            (Field::Levels, "0".to_string()),
        ];
        Screen { pos, vertical: kk::vertical(meta), joint, keep: false, texts, focus: Field::Name }
    }

    pub fn text(&self, f: Field) -> &str {
        self.texts.iter().find(|t| t.0 == f).map_or("", |t| t.1.as_str())
    }

    pub fn collect(&self) -> Joint {
        let mut j = self.joint.clone();
        j.name = self.text(Field::Name).trim().to_string();
        j.target = self.text(Field::Target).trim().to_string();
        j.pool = self.text(Field::Pool).trim().to_string();
        j.final_state = self.text(Field::Final).trim().to_string();
        j.place_priority = self.text(Field::Place).trim().parse().unwrap_or(j.place_priority);
        j.select_priority = self.text(Field::Select).trim().parse().unwrap_or(j.select_priority);
        j
    }

    pub fn levels(&self) -> u8 {
        self.text(Field::Levels).trim().parse::<u8>().unwrap_or(0).min(kk::MAX_LEVELS)
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return Outcome::Close,
                KeyCode::Enter | KeyCode::NumpadEnter => return Outcome::Send(None),
                KeyCode::Tab => {
                    let k = FIELDS.iter().position(|f| *f == self.focus).unwrap_or(0);
                    self.focus = FIELDS[(k + 1) % FIELDS.len()];
                }
                _ => {}
            }
        }
        let f = self.focus;
        let number = matches!(f, Field::Place | Field::Select | Field::Levels);
        let k = self.texts.iter().position(|t| t.0 == f).unwrap_or(0);
        let t = &mut self.texts[k].1;
        for _ in 0..inp.backspace {
            t.pop();
        }
        for c in inp.text.chars() {
            let ok = if number { c.is_ascii_digit() || (c == '-' && f != Field::Levels) } else { c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':') };
            if ok && t.chars().count() < if number { 6 } else { shared::hinagata::MAX_NAME } {
                t.push(if number { c } else { c.to_ascii_lowercase() });
            }
        }
        Outcome::Stay
    }

    pub fn layout(&self, w: f32, h: f32, s: f32) -> (Vec<(Field, Rect)>, Vec<(Btn, Rect)>) {
        let pw = 320.0 * s;
        let x = ((w - pw) / 2.0).floor();
        let y = ((h - 240.0 * s) / 2.0).floor().max(0.0);
        let (fh, bh) = (14.0 * s, 16.0 * s);
        let row = |k: f32| y + 26.0 * s + k * 28.0 * s;
        let mut f = vec![(Field::Name, [x, row(0.0), pw, fh]), (Field::Target, [x, row(1.0), pw, fh]), (Field::Pool, [x, row(2.0), pw, fh]), (Field::Final, [x, row(3.0), pw, fh])];
        let half = pw / 2.0 - 4.0 * s;
        f.push((Field::Place, [x, row(4.0), half, fh]));
        f.push((Field::Select, [x + pw / 2.0, row(4.0), half, fh]));
        f.push((Field::Levels, [x, row(5.0), 60.0 * s, fh]));
        let mut b = vec![(Btn::Keep, [x + 70.0 * s, row(5.0) - s, 120.0 * s, bh]), (Btn::Generate, [x + 200.0 * s, row(5.0) - s, pw - 200.0 * s, bh])];
        if self.vertical {
            b.push((Btn::Joint, [x + pw - 120.0 * s, y, 120.0 * s, bh]));
        }
        let by = y + 220.0 * s;
        b.push((Btn::Done, [x + pw / 2.0 - 104.0 * s, by, 100.0 * s, bh + 4.0 * s]));
        b.push((Btn::Cancel, [x + pw / 2.0 + 4.0 * s, by, 100.0 * s, bh + 4.0 * s]));
        (f, b)
    }

    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        let (fields, buttons) = self.layout(w, h, s);
        if let Some((f, _)) = fields.iter().find(|(_, r)| inside(mouse, *r)) {
            self.focus = *f;
            return Outcome::Stay;
        }
        match buttons.iter().find(|(_, r)| inside(mouse, *r)).map(|b| b.0) {
            Some(Btn::Joint) => self.joint.rollable = !self.joint.rollable,
            Some(Btn::Keep) => self.keep = !self.keep,
            Some(Btn::Generate) => return Outcome::Send(Some((self.levels(), self.keep))),
            Some(Btn::Done) => return Outcome::Send(None),
            Some(Btn::Cancel) => return Outcome::Close,
            None => {}
        }
        Outcome::Stay
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        crate::osk::want(self.text(self.focus));
        crate::osk::open(false);
        ui.rect(0.0, 0.0, w, h, [0.02, 0.02, 0.06, 0.78]);
        let (fields, buttons) = self.layout(w, h, s);
        let (x0, y0) = (fields[0].1[0], fields[0].1[1] - 26.0 * s);
        ui.text(x0, y0 + 4.0 * s, s, "Kumiki", [1.0, 0.86, 0.5, 1.0]);
        let blink = (clock * 2.0) as i32 % 2 == 0;
        for (f, r) in &fields {
            let cap = match f {
                Field::Name => "Nom",
                Field::Target => "Cible",
                Field::Pool => "Réserve",
                Field::Final => "Devient",
                Field::Place => "Priorité de pose",
                Field::Select => "Priorité de choix",
                Field::Levels => "Niveaux",
            };
            ui.text(r[0], r[1] - 10.0 * s, s, cap, [0.7, 0.72, 0.8, 1.0]);
            let on = self.focus == *f;
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, if on { [1.0; 4] } else { [0.45, 0.45, 0.5, 1.0] });
            ui.rect(r[0], r[1], r[2], r[3], [0.0, 0.0, 0.0, 1.0]);
            let t = self.text(*f);
            let shown = if on && blink { format!("{t}_") } else { t.to_string() };
            ui.text(r[0] + 3.0 * s, r[1] + 3.0 * s, s, &shown, [0.88, 0.88, 0.88, 1.0]);
        }
        for (b, r) in &buttons {
            let label = match b {
                Btn::Joint => format!("Jointure : {}", if self.joint.rollable { "roulante" } else { "alignée" }),
                Btn::Keep => format!("Garder : {}", if self.keep { "oui" } else { "non" }),
                Btn::Generate => "Générer".into(),
                Btn::Done => "Terminé".into(),
                Btn::Cancel => "Annuler".into(),
            };
            let fill = if inside(mouse, *r) { [0.93, 0.36, 0.32, 1.0] } else { [0.78, 0.22, 0.2, 1.0] };
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, crate::ui::INK);
            ui.rect(r[0], r[1], r[2], r[3], fill);
            ui.text((r[0] + (r[2] - Ui::text_width(&label, s)) / 2.0).floor(), r[1] + (r[3] - 8.0 * s) / 2.0, s, &label, [1.0; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(pressed: Vec<KeyCode>, text: &str, backspace: u32) -> Input {
        Input { pressed, text: text.to_string(), backspace, ..Default::default() }
    }

    /// D17d : la saisie, les niveaux bornes, la jointure seulement tourne vers le haut, « Generer ».
    #[test]
    fn the_kumiki_screen_edits_its_joint() {
        let mut sc = Screen::open([0, 0, 0], kk::meta(0, 0), Joint::default());
        sc.keys(&key(vec![], "Porte", 0));
        sc.keys(&key(vec![KeyCode::Tab], "seuil", 0));
        assert_eq!((sc.collect().name.as_str(), sc.collect().target.as_str()), ("porte", "seuil"));
        let (w, h, s) = (1280.0, 720.0, 1.0);
        assert!(!sc.layout(w, h, s).1.iter().any(|b| b.0 == Btn::Joint));
        sc.focus = Field::Levels;
        sc.keys(&key(vec![], "99", 1));
        assert_eq!(sc.levels(), kk::MAX_LEVELS);
        let hit = |sc: &Screen, b: Btn| sc.layout(w, h, s).1.into_iter().find(|x| x.0 == b).map(|x| (x.1[0] + 2.0, x.1[1] + 2.0)).unwrap();
        sc.click(hit(&sc, Btn::Keep), w, h, s);
        assert_eq!(sc.click(hit(&sc, Btn::Generate), w, h, s), Outcome::Send(Some((20, true))));
        let mut up = Screen::open([0, 0, 0], kk::meta(2, 1), Joint::default());
        up.click(hit(&up, Btn::Joint), w, h, s);
        assert!(!up.collect().rollable);
        assert_eq!(up.keys(&key(vec![KeyCode::Escape], "", 0)), Outcome::Close);
    }
}
