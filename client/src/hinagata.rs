//! L'ecran du hinagata (StructureBlockEditScreen ; les regles dans `shared::hinagata`) et sa boite dans le monde :
//! - le bouton du mode passe de Garder a Charger, Coin, Donnee ;
//! - Garder : le nom, le decalage, la taille, « Detecter », « Garder », les creatures, les blocs invisibles, la boite ;
//! - Charger : le nom, le decalage, l'integrite, la graine, le miroir, la rotation, les creatures, « strict », la boite,
//!   « Charger » ;
//! - Coin : le nom ; Donnee : le texte ;
//! - Tab passe d'un champ a l'autre, Entree vaut « Terminé », Echap « Annuler » ; « Garder », « Charger » et « Detecter »
//!   envoient aussi les champs, et ferment l'ecran.
use crate::ui::Ui;
use crate::Input;
use shared::hinagata::{self as hg, Data};
use winit::keyboard::KeyCode;

/// Les champs ou l'on ecrit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Name,
    Data,
    Ox,
    Oy,
    Oz,
    Sx,
    Sy,
    Sz,
    Integrity,
    Seed,
}

/// Les boutons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Mode,
    Mirror,
    Rot(u8),
    Entities,
    Air,
    Box,
    Strict,
    Detect,
    Save,
    Load,
    Done,
    Cancel,
}

/// Ce que l'ecran demande au jeu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    /// Fermer sans rien envoyer.
    Close,
    /// Envoyer le mode et les champs, avec ce qu'on demande (voir `ClientMsg::Hinagata`), et fermer.
    Send(u8),
}

pub struct Screen {
    /// La case du hinagata (repere du client).
    pub pos: [i32; 3],
    pub mode: u8,
    pub data: Data,
    texts: Vec<(Field, String)>,
    pub focus: Option<Field>,
}

type Rect = [f32; 4];

fn inside(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}

impl Screen {
    pub fn open(pos: [i32; 3], mode: u8, data: Data) -> Screen {
        let d = &data;
        let texts = vec![
            (Field::Name, d.name.clone()),
            (Field::Data, d.data.clone()),
            (Field::Ox, d.offset[0].to_string()),
            (Field::Oy, d.offset[1].to_string()),
            (Field::Oz, d.offset[2].to_string()),
            (Field::Sx, d.size[0].to_string()),
            (Field::Sy, d.size[1].to_string()),
            (Field::Sz, d.size[2].to_string()),
            (Field::Integrity, d.integrity.to_string()),
            (Field::Seed, d.seed.to_string()),
        ];
        let mut s = Screen { pos, mode: mode & 3, data, texts, focus: None };
        s.focus = s.fields().first().copied();
        s
    }

    pub fn text(&self, f: Field) -> &str {
        self.texts.iter().find(|t| t.0 == f).map_or("", |t| t.1.as_str())
    }

    fn text_mut(&mut self, f: Field) -> &mut String {
        let k = self.texts.iter().position(|t| t.0 == f).unwrap_or(0);
        &mut self.texts[k].1
    }

    /// Les champs du mode, dans l'ordre de Tab.
    pub fn fields(&self) -> Vec<Field> {
        use Field::*;
        match self.mode {
            hg::SAVE => vec![Name, Ox, Oy, Oz, Sx, Sy, Sz],
            hg::LOAD => vec![Name, Ox, Oy, Oz, Integrity, Seed],
            hg::CORNER => vec![Name],
            _ => vec![Data],
        }
    }

    /// Les donnees telles qu'on les a ecrites (ce qui ne se lit pas garde sa valeur).
    pub fn collect(&self) -> Data {
        let mut d = self.data.clone();
        let int = |f: Field, old: i32| self.text(f).trim().parse::<i32>().unwrap_or(old);
        d.name = self.text(Field::Name).trim().to_string();
        d.data = self.text(Field::Data).to_string();
        d.offset = [int(Field::Ox, d.offset[0]), int(Field::Oy, d.offset[1]), int(Field::Oz, d.offset[2])];
        d.size = [int(Field::Sx, d.size[0]), int(Field::Sy, d.size[1]), int(Field::Sz, d.size[2])];
        d.integrity = self.text(Field::Integrity).trim().parse().unwrap_or(d.integrity);
        d.seed = self.text(Field::Seed).trim().parse().unwrap_or(d.seed);
        d.clamped()
    }

    /// Les lettres qu'accepte un champ.
    fn accepts(f: Field, c: char) -> bool {
        match f {
            Field::Name => c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':'),
            Field::Data => !c.is_control(),
            Field::Integrity => c.is_ascii_digit() || c == '.',
            _ => c.is_ascii_digit() || c == '-',
        }
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return Outcome::Close,
                KeyCode::Enter | KeyCode::NumpadEnter => return Outcome::Send(0),
                KeyCode::Tab => {
                    let fs = self.fields();
                    let k = self.focus.and_then(|f| fs.iter().position(|x| *x == f)).map_or(0, |k| (k + 1) % fs.len());
                    self.focus = fs.get(k).copied();
                }
                _ => {}
            }
        }
        if let Some(f) = self.focus {
            let max = if matches!(f, Field::Name | Field::Data) { hg::MAX_NAME } else { 12 };
            let t = self.text_mut(f);
            for _ in 0..inp.backspace {
                t.pop();
            }
            for c in inp.text.chars().filter(|c| Self::accepts(f, *c)) {
                if t.chars().count() < max {
                    t.push(if f == Field::Name { c.to_ascii_lowercase() } else { c });
                }
            }
        }
        Outcome::Stay
    }

    /// Les rectangles des champs et des boutons (ceux-ci : s'ils servent).
    pub fn layout(&self, w: f32, h: f32, s: f32) -> (Vec<(Field, Rect)>, Vec<(Btn, Rect)>) {
        let pw = 320.0 * s;
        let x = ((w - pw) / 2.0).floor();
        let y = ((h - 230.0 * s) / 2.0).floor().max(0.0);
        let (fh, bh) = (14.0 * s, 16.0 * s);
        let third = |k: usize, row: f32| (x + k as f32 * (pw / 3.0)).floor() + 0.0 * row;
        let mut f = Vec::new();
        let mut b = vec![(Btn::Mode, [x + pw - 90.0 * s, y, 90.0 * s, bh])];
        let row = |k: f32| y + 30.0 * s + k * 34.0 * s;
        match self.mode {
            hg::DATA => f.push((Field::Data, [x, row(0.0), pw, fh])),
            _ => f.push((Field::Name, [x, row(0.0), pw, fh])),
        }
        if matches!(self.mode, hg::SAVE | hg::LOAD) {
            for (k, fl) in [Field::Ox, Field::Oy, Field::Oz].into_iter().enumerate() {
                f.push((fl, [third(k, 1.0), row(1.0), pw / 3.0 - 4.0 * s, fh]));
            }
        }
        let toggle_w = (pw - 3.0 * 4.0 * s) / 4.0;
        let toggles = |list: &[Btn], yy: f32| list.iter().enumerate().map(|(k, t)| (*t, [x + k as f32 * (toggle_w + 4.0 * s), yy, toggle_w, bh])).collect::<Vec<_>>();
        match self.mode {
            hg::SAVE => {
                for (k, fl) in [Field::Sx, Field::Sy, Field::Sz].into_iter().enumerate() {
                    f.push((fl, [third(k, 2.0), row(2.0), pw / 3.0 - 4.0 * s, fh]));
                }
                b.extend(toggles(&[Btn::Entities, Btn::Air, Btn::Box], row(3.0) - 10.0 * s));
                b.extend(toggles(&[Btn::Detect, Btn::Save], row(3.0) + 12.0 * s));
            }
            hg::LOAD => {
                f.push((Field::Integrity, [x, row(2.0), pw / 2.0 - 4.0 * s, fh]));
                f.push((Field::Seed, [x + pw / 2.0, row(2.0), pw / 2.0, fh]));
                b.extend(toggles(&[Btn::Rot(0), Btn::Rot(1), Btn::Rot(2), Btn::Rot(3)], row(3.0) - 10.0 * s));
                b.extend(toggles(&[Btn::Mirror, Btn::Entities, Btn::Strict, Btn::Box], row(3.0) + 12.0 * s));
                b.push((Btn::Load, [x, row(3.0) + 34.0 * s, toggle_w, bh]));
            }
            _ => {}
        }
        let by = y + 210.0 * s;
        b.push((Btn::Done, [x + pw / 2.0 - 104.0 * s, by, 100.0 * s, bh + 4.0 * s]));
        b.push((Btn::Cancel, [x + pw / 2.0 + 4.0 * s, by, 100.0 * s, bh + 4.0 * s]));
        (f, b)
    }

    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        let (fields, buttons) = self.layout(w, h, s);
        if let Some((f, _)) = fields.iter().find(|(_, r)| inside(mouse, *r)) {
            self.focus = Some(*f);
            return Outcome::Stay;
        }
        let Some((b, _)) = buttons.iter().find(|(_, r)| inside(mouse, *r)) else { return Outcome::Stay };
        match b {
            Btn::Mode => {
                self.mode = (self.mode + 1) & 3;
                self.focus = self.fields().first().copied();
            }
            Btn::Mirror => self.data.mirror = (self.data.mirror + 1) % 3,
            Btn::Rot(r) => self.data.rotation = *r,
            Btn::Entities => self.data.entities = !self.data.entities,
            Btn::Air => self.data.show_air = !self.data.show_air,
            Btn::Box => self.data.show_box = !self.data.show_box,
            Btn::Strict => self.data.strict = !self.data.strict,
            Btn::Detect => return Outcome::Send(3),
            Btn::Save => return Outcome::Send(1),
            Btn::Load => return Outcome::Send(2),
            Btn::Done => return Outcome::Send(0),
            Btn::Cancel => return Outcome::Close,
        }
        Outcome::Stay
    }

    fn label(&self, b: Btn) -> String {
        let yes = |v: bool| if v { "oui" } else { "non" };
        match b {
            Btn::Mode => format!("Mode : {}", hg::MODES[self.mode as usize]),
            Btn::Mirror => hg::MIRRORS[self.data.mirror.min(2) as usize].to_string(),
            Btn::Rot(r) => hg::ROTATIONS[r as usize].to_string(),
            Btn::Entities => format!("Créatures : {}", yes(self.data.entities)),
            Btn::Air => format!("Invisibles : {}", yes(self.data.show_air)),
            Btn::Box => format!("Boîte : {}", yes(self.data.show_box)),
            Btn::Strict => format!("Strict : {}", yes(self.data.strict)),
            Btn::Detect => "Détecter".into(),
            Btn::Save => "Garder".into(),
            Btn::Load => "Charger".into(),
            Btn::Done => "Terminé".into(),
            Btn::Cancel => "Annuler".into(),
        }
    }

    fn caption(f: Field) -> &'static str {
        match f {
            Field::Name => "Nom du modèle",
            Field::Data => "Donnée",
            Field::Ox => "Position relative",
            Field::Sx => "Taille",
            Field::Integrity => "Intégrité",
            Field::Seed => "Graine",
            _ => "",
        }
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        if let Some(f) = self.focus {
            crate::osk::want(self.text(f));
            crate::osk::open(false);
        }
        ui.rect(0.0, 0.0, w, h, [0.02, 0.02, 0.06, 0.78]);
        let (fields, buttons) = self.layout(w, h, s);
        let x0 = fields.first().map_or(0.0, |f| f.1[0]);
        let y0 = buttons[0].1[1];
        ui.text(x0, y0 + 4.0 * s, s, "Hinagata", [1.0, 0.86, 0.5, 1.0]);
        let blink = (clock * 2.0) as i32 % 2 == 0;
        for (f, r) in &fields {
            let cap = Self::caption(*f);
            if !cap.is_empty() {
                ui.text(r[0], r[1] - 10.0 * s, s, cap, [0.7, 0.72, 0.8, 1.0]);
            }
            let on = self.focus == Some(*f);
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, if on { [1.0, 1.0, 1.0, 1.0] } else { [0.45, 0.45, 0.5, 1.0] });
            ui.rect(r[0], r[1], r[2], r[3], [0.0, 0.0, 0.0, 1.0]);
            let t = self.text(*f);
            let shown = if on && blink { format!("{t}_") } else { t.to_string() };
            ui.text(r[0] + 3.0 * s, r[1] + 3.0 * s, s, &shown, [0.88, 0.88, 0.88, 1.0]);
        }
        for (b, r) in &buttons {
            let picked = matches!(b, Btn::Rot(k) if *k == self.data.rotation);
            let over = inside(mouse, *r);
            let fill = match (picked, over) {
                (true, _) => [0.85, 0.65, 0.16, 1.0],
                (false, true) => [0.93, 0.36, 0.32, 1.0],
                (false, false) => [0.78, 0.22, 0.2, 1.0],
            };
            ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, crate::ui::INK);
            ui.rect(r[0], r[1], r[2], r[3], fill);
            let label = self.label(*b);
            ui.text((r[0] + (r[2] - Ui::text_width(&label, s)) / 2.0).floor(), r[1] + (r[3] - 8.0 * s) / 2.0, s, &label, [1.0; 4]);
        }
    }
}

/// Les aretes d'une boite (coin bas, coin haut exclu) : douze segments (debut, fin).
pub fn edges(lo: [i32; 3], hi: [i32; 3]) -> Vec<([f32; 3], [f32; 3])> {
    let (a, b) = (lo.map(|v| v as f32), hi.map(|v| v as f32));
    let c = |i: usize| [if i & 1 == 0 { a[0] } else { b[0] }, if i & 2 == 0 { a[1] } else { b[1] }, if i & 4 == 0 { a[2] } else { b[2] }];
    let mut out = Vec::new();
    for i in 0..8usize {
        for bit in [1usize, 2, 4] {
            if i & bit == 0 {
                out.push((c(i), c(i | bit)));
            }
        }
    }
    out
}

/// La boite qu'un hinagata montre (StructureBlockRenderer) : en mode Garder, sa region ; en mode Charger, la region
/// transformee ; rien sinon, ni si la boite est cachee ou vide.
pub fn shown_box(pos: [i32; 3], mode: u8, d: &Data) -> Option<([i32; 3], [i32; 3])> {
    if !d.show_box || d.size.iter().any(|v| *v <= 0) {
        return None;
    }
    match mode {
        hg::SAVE => Some(hg::placed_box(d.origin(pos), d.size, 0, 0)),
        hg::LOAD => Some(hg::placed_box(d.origin(pos), d.size, d.mirror, d.rotation)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(pressed: Vec<KeyCode>, text: &str, backspace: u32) -> Input {
        Input { pressed, text: text.to_string(), backspace, ..Default::default() }
    }

    /// D17c : les champs du mode, la saisie, les boutons, la boite montree.
    #[test]
    fn the_hinagata_screen_edits_its_fields() {
        let mut sc = Screen::open([0, 0, 0], hg::SAVE, Data::default());
        assert_eq!(sc.focus, Some(Field::Name));
        sc.keys(&key(vec![], "Jardin/Torii!", 0));
        assert_eq!(sc.text(Field::Name), "jardin/torii");
        sc.keys(&key(vec![KeyCode::Tab, KeyCode::Tab, KeyCode::Tab, KeyCode::Tab], "", 0));
        assert_eq!(sc.focus, Some(Field::Sx));
        sc.keys(&key(vec![], "1a2", 1));
        let d = sc.collect();
        assert_eq!((d.name.as_str(), d.size), ("jardin/torii", [12, 0, 0]));
        let (w, h, s) = (1280.0, 720.0, 1.0);
        let hit = |sc: &Screen, b: Btn| sc.layout(w, h, s).1.into_iter().find(|x| x.0 == b).map(|x| (x.1[0] + 2.0, x.1[1] + 2.0)).unwrap();
        assert_eq!(sc.click(hit(&sc, Btn::Save), w, h, s), Outcome::Send(1));
        sc.click(hit(&sc, Btn::Air), w, h, s);
        assert!(sc.data.show_air);
        // Le mode suivant : Charger, ses champs et sa rotation.
        sc.click(hit(&sc, Btn::Mode), w, h, s);
        assert_eq!((sc.mode, sc.fields().len()), (hg::LOAD, 6));
        sc.click(hit(&sc, Btn::Rot(3)), w, h, s);
        sc.click(hit(&sc, Btn::Mirror), w, h, s);
        assert_eq!((sc.collect().rotation, sc.collect().mirror), (3, 1));
        assert_eq!(sc.click(hit(&sc, Btn::Load), w, h, s), Outcome::Send(2));
        assert_eq!(sc.keys(&key(vec![KeyCode::Escape], "", 0)), Outcome::Close);
        assert_eq!(sc.keys(&key(vec![KeyCode::Enter], "", 0)), Outcome::Send(0));
        // La boite montree, et ses douze aretes.
        let d = Data { size: [2, 3, 4], ..Default::default() };
        assert_eq!(shown_box([0, 0, 0], hg::SAVE, &d), Some(([0, 1, 0], [2, 4, 4])));
        assert_eq!(shown_box([0, 0, 0], hg::CORNER, &d), None);
        assert_eq!(edges([0, 0, 0], [1, 1, 1]).len(), 12);
    }
}
