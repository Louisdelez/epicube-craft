//! L'ecran des livres (BookEditScreen, BookViewScreen, LecternScreen ; les regles dans `shared::soshi`) : une page
//! de parchemin, ses quatorze lignes de 114 points, les fleches pour tourner les pages ;
//! - le cahier s'ecrit au clavier (Entree passe a la ligne), une page s'ajoute quand on tourne la derniere ;
//!   « Signer » demande un titre, puis « Signer et fermer » le change en soshi ;
//! - le soshi se lit ; celui d'un pupitre se lit aussi, et se prend.
use crate::kanban::width;
use crate::ui::Ui;
use crate::Input;
use shared::soshi::{self, Book, MAX_PAGES, PAGE_CHARS, PAGE_LINES, PAGE_WIDTH, TITLE_CHARS};
use winit::keyboard::KeyCode;

/// La hauteur d'une ligne de page, en points de police.
const LINE: f32 = 9.0;
/// Le parchemin, en points : sa taille, et ou commence le texte.
const PAPER: (f32, f32) = (150.0, 178.0);
const TEXT: (f32, f32) = (18.0, 26.0);

/// Ce qu'on peut toucher sur l'ecran.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn {
    Prev,
    Next,
    Sign,
    Done,
    Finalize,
    Cancel,
    Take,
}

/// Ce que l'ecran demande au jeu.
#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    /// Rien a faire.
    Stay,
    /// Fermer sans rien envoyer (un livre qu'on lit).
    Close,
    /// Fermer en envoyant les pages (et le titre, si on signe).
    Save { pages: Vec<String>, title: Option<String> },
    /// La page du pupitre a change.
    Turn(u16),
    /// Prendre le livre du pupitre.
    Take,
}

pub struct BookScreen {
    pub pages: Vec<String>,
    pub page: usize,
    /// Un cahier, qu'on ecrit.
    pub editable: bool,
    /// Qui l'a ecrit (pour un cahier : qui le signerait).
    pub author: String,
    /// La signature en cours, et le titre qu'on tape.
    pub signing: bool,
    pub sign_title: String,
    /// Le pupitre d'ou vient le livre (dans le repere du client).
    pub lectern: Option<[i32; 3]>,
}

/// Le froissement d'une page qu'on tourne (BookViewScreen : SoundEvents.BOOK_PAGE_TURN).
pub fn page_sound() {
    crate::audio::play_tuned("coup_tissu", None, 0.45, 1.8, crate::audio::RANGE);
}

/// Les lignes d'une page : coupees a ses retours, puis entre les mots quand elles depassent la largeur (un mot
/// trop long se coupe ou il deborde).
pub fn wrap(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_inclusive(' ') {
            if width(&line) + width(word.trim_end()) <= PAGE_WIDTH {
                line.push_str(word);
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            for ch in word.chars() {
                if ch != ' ' && width(&line) + width(&ch.to_string()) > PAGE_WIDTH {
                    out.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        out.push(line);
    }
    out
}

/// La page tient-elle (ses lignes, et ses 1024 lettres) ?
pub fn fits(text: &str) -> bool {
    text.chars().count() <= PAGE_CHARS && wrap(text).len() <= PAGE_LINES
}

/// Le carnet de route du monde `dim`, mis en pages : un feuillet de garde, puis les lignes, qui ne se coupent jamais.
pub fn carnet(dim: shared::terre::Terre, lignes: &[u16], lang: u8) -> Book {
    let toutes = shared::carnet::ouvert(dim).map_or(&[][..], |c| c.1.lignes);
    let l = (lang as usize).min(2);
    let garde = ["Carnet de route", "Road journal", "旅の手帳"][l];
    let mut pages = vec![format!("{garde}\n\n{} / {}", lignes.len(), toutes.iter().filter(|x| !x.relire).count())];
    let mut page = String::new();
    for t in lignes.iter().filter_map(|k| toutes.get(*k as usize)).map(|x| x.texte[l]) {
        let suite = if page.is_empty() { t.to_string() } else { format!("{page}\n\n{t}") };
        if page.is_empty() || fits(&suite) {
            page = suite;
        } else {
            pages.push(std::mem::replace(&mut page, t.to_string()));
        }
    }
    if !page.is_empty() {
        pages.push(page);
    }
    Book { title: garde.into(), author: String::new(), pages }
}

impl BookScreen {
    pub fn open(book: Book, written: bool, lectern: Option<[i32; 3]>, page: u16) -> BookScreen {
        let mut pages = book.pages;
        if pages.is_empty() {
            pages.push(String::new());
        }
        let page = (page as usize).min(pages.len() - 1);
        BookScreen { pages, page, editable: !written && lectern.is_none(), author: book.author, signing: false, sign_title: String::new(), lectern }
    }

    /// Les pages a envoyer : sans les pages vides du bout (BookEditScreen.eraseEmptyTrailingPages).
    fn kept_pages(&self) -> Vec<String> {
        let mut pages = self.pages.clone();
        while pages.last().is_some_and(String::is_empty) {
            pages.pop();
        }
        pages
    }

    fn close(&self) -> Outcome {
        if self.editable {
            Outcome::Save { pages: self.kept_pages(), title: None }
        } else {
            Outcome::Close
        }
    }

    fn turn(&mut self, by: i32) -> Outcome {
        let before = self.page;
        if by < 0 {
            self.page = self.page.saturating_sub(1);
        } else if self.page + 1 < self.pages.len() {
            self.page += 1;
        } else if self.editable && self.pages.len() < MAX_PAGES {
            self.pages.push(String::new());
            self.page += 1;
        }
        match self.lectern {
            Some(_) if self.page != before => Outcome::Turn(self.page as u16),
            _ => Outcome::Stay,
        }
    }

    fn finalize(&self) -> Outcome {
        match soshi::clean_title(&self.sign_title) {
            Some(t) => Outcome::Save { pages: self.kept_pages(), title: Some(t) },
            None => Outcome::Stay,
        }
    }

    /// Le clavier : on ecrit la page (ou le titre), puis Entree, Page precedente et suivante, Echap.
    pub fn keys(&mut self, inp: &Input) -> Outcome {
        if self.signing {
            for _ in 0..inp.backspace {
                self.sign_title.pop();
            }
            for ch in inp.text.chars().filter(|c| !c.is_control()) {
                if self.sign_title.chars().count() < TITLE_CHARS {
                    self.sign_title.push(ch);
                }
            }
        } else if self.editable {
            for _ in 0..inp.backspace {
                self.pages[self.page].pop();
            }
            let typed: String = inp.text.chars().filter(|c| !c.is_control()).collect();
            self.push_text(&typed);
        }
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return self.close(),
                KeyCode::Enter | KeyCode::NumpadEnter if self.signing => {
                    let out = self.finalize();
                    if out != Outcome::Stay {
                        return out;
                    }
                }
                KeyCode::Enter | KeyCode::NumpadEnter if self.editable => self.push_text("\n"),
                KeyCode::PageUp if !self.signing => return self.turn(-1),
                KeyCode::PageDown if !self.signing => return self.turn(1),
                _ => {}
            }
        }
        Outcome::Stay
    }

    /// Ajoute a la page ce qui y tient, lettre a lettre.
    fn push_text(&mut self, text: &str) {
        let page = &mut self.pages[self.page];
        for ch in text.chars() {
            page.push(ch);
            if !fits(page) {
                page.pop();
                break;
            }
        }
    }

    /// L'echelle du parchemin : deux points d'ecran par point de police, moins s'il ne tient pas.
    fn scale(w: f32, h: f32, s: f32) -> f32 {
        let mut k = (2.0 * s).round().max(1.0);
        while k > 1.0 && ((PAPER.1 + 40.0) * k > h || PAPER.0 * k > w) {
            k -= 1.0;
        }
        k
    }

    /// Le coin du parchemin et son echelle.
    fn paper(w: f32, h: f32, s: f32) -> (f32, f32, f32) {
        let k = Self::scale(w, h, s);
        (((w - PAPER.0 * k) / 2.0).floor(), ((h - PAPER.1 * k - 30.0 * s) / 2.0).floor().max(0.0), k)
    }

    /// Les boutons de l'ecran tel qu'il est : ce qu'ils font, leur rectangle, s'ils servent.
    pub fn buttons(&self, w: f32, h: f32, s: f32) -> Vec<(Btn, [f32; 4], bool)> {
        let (x, y, k) = Self::paper(w, h, s);
        let mut out = Vec::new();
        if !self.signing {
            let (aw, ah) = (14.0 * k, 9.0 * k);
            let ay = y + (PAPER.1 - 15.0) * k;
            out.push((Btn::Prev, [x + 18.0 * k, ay, aw, ah], self.page > 0));
            let next = self.page + 1 < self.pages.len() || (self.editable && self.pages.len() < MAX_PAGES);
            out.push((Btn::Next, [x + (PAPER.0 - 32.0) * k, ay, aw, ah], next));
        }
        let (bw, bh) = (98.0 * s, 20.0 * s);
        let by = y + PAPER.1 * k + 6.0 * s;
        let pair = |a: Btn, a_on: bool, b: Btn| {
            let gap = 4.0 * s;
            let x0 = ((w - 2.0 * bw - gap) / 2.0).floor();
            [(a, [x0, by, bw, bh], a_on), (b, [x0 + bw + gap, by, bw, bh], true)]
        };
        let single = |b: Btn| (b, [((w - bw) / 2.0).floor(), by, bw, bh], true);
        match (self.signing, self.editable, self.lectern.is_some()) {
            (true, _, _) => out.extend(pair(Btn::Finalize, soshi::clean_title(&self.sign_title).is_some(), Btn::Cancel)),
            (false, true, _) => out.extend(pair(Btn::Sign, true, Btn::Done)),
            (false, false, true) => out.extend(pair(Btn::Take, true, Btn::Done)),
            (false, false, false) => out.push(single(Btn::Done)),
        }
        out
    }

    /// Un clic gauche a l'ecran.
    pub fn click(&mut self, mouse: (f32, f32), w: f32, h: f32, s: f32) -> Outcome {
        let hit = self.buttons(w, h, s).into_iter().find(|(_, r, on)| *on && mouse.0 >= r[0] && mouse.0 < r[0] + r[2] && mouse.1 >= r[1] && mouse.1 < r[1] + r[3]);
        match hit.map(|(b, _, _)| b) {
            Some(Btn::Prev) => self.turn(-1),
            Some(Btn::Next) => self.turn(1),
            Some(Btn::Sign) => {
                self.signing = true;
                Outcome::Stay
            }
            Some(Btn::Cancel) => {
                self.signing = false;
                Outcome::Stay
            }
            Some(Btn::Finalize) => self.finalize(),
            Some(Btn::Done) => self.close(),
            Some(Btn::Take) => Outcome::Take,
            None => Outcome::Stay,
        }
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        if self.editable {
            crate::osk::want(if self.signing { &self.sign_title } else { &self.pages[self.page] });
            crate::osk::open(false);
        }
        ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.03, 0.55]);
        let (x, y, k) = Self::paper(w, h, s);
        let ink = [0.12, 0.09, 0.07, 1.0];
        let soft = [0.42, 0.34, 0.26, 1.0];
        // Le parchemin : washi creme, borde de la reliure indigo.
        ui.rect(x - 3.0 * k, y - 3.0 * k, (PAPER.0 + 6.0) * k, (PAPER.1 + 6.0) * k, [0.18, 0.25, 0.48, 1.0]);
        ui.rect(x, y, PAPER.0 * k, PAPER.1 * k, [0.95, 0.92, 0.84, 1.0]);
        ui.rect(x + 6.0 * k, y + 4.0 * k, k, (PAPER.1 - 8.0) * k, [0.86, 0.8, 0.68, 1.0]);
        let blink = (clock * 2.0) as i32 % 2 == 0;
        if self.signing {
            // La signature : le titre qu'on tape, l'auteur, et l'avertissement.
            let center = |ui: &mut Ui, ty: f32, text: &str, color: [f32; 4]| {
                ui.ink(x + ((PAPER.0 * k - width(text) * k) / 2.0).floor(), y + ty * k, k, text, color);
            };
            center(ui, 24.0, "Titre du livre :", ink);
            let shown = if blink { format!("{}_", self.sign_title) } else { self.sign_title.clone() };
            center(ui, 40.0, &shown, ink);
            center(ui, 54.0, &format!("par {}", self.author), soft);
            for (i, line) in wrap("Une fois signé, ce livre ne pourra plus être modifié.").iter().enumerate() {
                center(ui, 80.0 + i as f32 * LINE, line, ink);
            }
        } else {
            // La page : son numero en haut a droite, ses lignes, le curseur au bout du texte.
            let label = format!("Page {} sur {}", self.page + 1, self.pages.len());
            ui.ink(x + (PAPER.0 - 14.0) * k - width(&label) * k, y + 10.0 * k, k, &label, soft);
            let lines = wrap(&self.pages[self.page]);
            for (i, line) in lines.iter().enumerate() {
                ui.ink(x + TEXT.0 * k, y + (TEXT.1 + i as f32 * LINE) * k, k, line, ink);
            }
            if self.editable && blink {
                let last = lines.last().map_or("", String::as_str);
                let (cx, cy) = (x + (TEXT.0 + width(last)) * k, y + (TEXT.1 + (lines.len().max(1) - 1) as f32 * LINE + 7.0) * k);
                ui.rect(cx, cy, 5.0 * k, k, ink);
            }
        }
        for (b, [bx, by, bw, bh], on) in self.buttons(w, h, s) {
            let over = on && mouse.0 >= bx && mouse.0 < bx + bw && mouse.1 >= by && mouse.1 < by + bh;
            let label = match b {
                Btn::Prev => "<",
                Btn::Next => ">",
                Btn::Sign => "Signer",
                Btn::Done => "Terminé",
                Btn::Finalize => "Signer et fermer",
                Btn::Cancel => "Annuler",
                Btn::Take => "Prendre le livre",
            };
            if matches!(b, Btn::Prev | Btn::Next) {
                if on {
                    let c = if over { [0.78, 0.22, 0.2, 1.0] } else { soft };
                    ui.ink(bx + ((bw - width(label) * k) / 2.0).floor(), by, k, label, c);
                }
                continue;
            }
            let fill = match (on, over) {
                (false, _) => [0.3, 0.3, 0.34, 1.0],
                (true, true) => [0.93, 0.36, 0.32, 1.0],
                (true, false) => [0.78, 0.22, 0.2, 1.0],
            };
            ui.rect(bx - s, by - s, bw + 2.0 * s, bh + 2.0 * s, crate::ui::INK);
            ui.rect(bx, by, bw, bh, fill);
            let tc = if on { [1.0; 4] } else { [0.65, 0.65, 0.7, 1.0] };
            ui.text((bx + (bw - Ui::text_width(label, s)) / 2.0).floor(), by + 6.0 * s, s, label, tc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(pressed: Vec<KeyCode>, text: &str, backspace: u32) -> Input {
        Input { pressed, text: text.to_string(), backspace, ..Default::default() }
    }

    /// H17 : le carnet tient dans ses pages, et chaque signe des lignes et des phrases d'Amerique a son dessin.
    #[test]
    fn le_carnet_de_route_tient_dans_ses_pages() {
        let _ = crate::atlas::build();
        use shared::usa::{carnet::LIGNES, dits::DITS};
        let toutes: Vec<u16> = (0..LIGNES.len() as u16).collect();
        for lang in 0..3 {
            let b = carnet(shared::terre::USA, &toutes, lang);
            for (k, p) in b.pages.iter().enumerate() {
                assert!(fits(p), "langue {lang}, page {k} : {p}");
            }
            assert_eq!(b.pages.iter().skip(1).map(|p| p.split("\n\n").count()).sum::<usize>(), LIGNES.len());
        }
        let mut sans = std::collections::BTreeSet::new();
        for t in LIGNES.iter().flat_map(|l| l.texte).chain(DITS.iter().flatten().copied()) {
            sans.extend(t.chars().filter(|c| !c.is_whitespace() && crate::font::shape(*c).is_none()));
        }
        assert!(sans.is_empty(), "sans dessin : {sans:?}");
    }

    #[test]
    fn pages_wrap_fill_and_turn() {
        let _ = crate::atlas::build();
        // Les mots passent a la ligne entiers ; un mot trop long se coupe ; les retours comptent.
        let lines = wrap(&"aaaa ".repeat(10));
        assert!(lines.len() > 1 && lines.iter().all(|l| width(l.trim_end()) <= PAGE_WIDTH));
        assert!(wrap(&"M".repeat(40)).len() >= 2);
        assert_eq!(wrap("a\n\nb").len(), 3);
        assert!(fits(&"\n".repeat(13)) && !fits(&"\n".repeat(14)));
        // Un cahier vide s'ouvre sur une page blanche ; ce qu'on tape s'y ecrit, jusqu'a ce qu'elle soit pleine.
        let mut b = BookScreen::open(Book::default(), false, None, 0);
        assert_eq!((b.pages.len(), b.editable), (1, true));
        b.keys(&key(vec![], "haru", 0));
        b.keys(&key(vec![KeyCode::Enter], "", 1));
        assert_eq!(b.pages[0], "har\n");
        b.keys(&key(vec![], &"M".repeat(500), 0));
        assert!(fits(&b.pages[0]) && b.pages[0].len() < 300);
        // Tourner la derniere page en ajoute une ; Echap envoie les pages, sans la page vide du bout.
        b.keys(&key(vec![KeyCode::PageDown], "", 0));
        assert_eq!((b.page, b.pages.len()), (1, 2));
        assert_eq!(b.keys(&key(vec![KeyCode::Escape], "", 0)), Outcome::Save { pages: vec![b.pages[0].clone()], title: None });
        // La signature : un titre vide ne signe pas ; un vrai titre, si.
        b.signing = true;
        assert_eq!(b.keys(&key(vec![KeyCode::Enter], "  ", 0)), Outcome::Stay);
        assert!(matches!(b.keys(&key(vec![KeyCode::Enter], "Shiki", 2)), Outcome::Save { title: Some(ref t), .. } if t == "Shiki"));
        // Un soshi se lit : rien ne s'y ecrit, Echap ferme sans rien envoyer.
        let book = Book { title: "T".into(), author: "A".into(), pages: vec!["un".into(), "deux".into()] };
        let mut r = BookScreen::open(book.clone(), true, None, 0);
        r.keys(&key(vec![KeyCode::PageDown, KeyCode::PageDown], "x", 0));
        assert_eq!((r.page, r.pages[1].as_str()), (1, "deux"));
        assert_eq!(r.keys(&key(vec![KeyCode::PageDown], "", 0)), Outcome::Stay);
        assert_eq!(r.page, 1);
        assert_eq!(r.keys(&key(vec![KeyCode::Escape], "", 0)), Outcome::Close);
        // Au pupitre, tourner la page le dit au serveur ; on peut prendre le livre.
        let mut l = BookScreen::open(book, true, Some([0, 0, 0]), 1);
        assert_eq!(l.keys(&key(vec![KeyCode::PageUp], "", 0)), Outcome::Turn(0));
        let (w, h, s) = (1280.0, 720.0, 1.0);
        let take = l.buttons(w, h, s).into_iter().find(|b| b.0 == Btn::Take).unwrap().1;
        assert_eq!(l.click((take[0] + 2.0, take[1] + 2.0), w, h, s), Outcome::Take);
    }
}
