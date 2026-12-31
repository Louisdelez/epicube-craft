//! Menus : ecran-titre, multijoueur, parametres et pause.
use crate::ui::Ui;
use crate::{Input, Screen, Shell};
use shared::blocks::t;

pub(crate) const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub(crate) const GREY: [f32; 4] = [0.72, 0.74, 0.8, 1.0];

/// Ce que le joueur vient de demander dans un menu.
#[derive(PartialEq)]
pub enum Action {
    None,
    Quit,
    /// Quitter la partie et revenir a l'ecran-titre.
    Leave,
    Export,
    Reload,
    /// Creer une partie du mode choisi, publique ou privee selon l'interrupteur.
    Host,
    /// Rejoindre la partie a cette adresse.
    JoinAt(String),
    /// Demander a entrer dans une partie privee d'un ami (son identifiant a l'annuaire, son hote).
    AskToJoin(String, String),
    /// Vague 6 : regarder cette relecture.
    Replay(std::path::PathBuf),
}

pub(crate) struct W<'a> {
    pub(crate) ui: &'a mut Ui,
    pub(crate) mouse: (f32, f32),
    pub(crate) click: bool,
    pub(crate) down: bool,
    pub(crate) s: f32,
}

impl W<'_> {
    pub(crate) fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= y && self.mouse.1 < y + h
    }

    fn label(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, color: [f32; 4]) {
        let tw = Ui::text_width(text, self.s);
        self.ui.text((x + (w - tw) / 2.0).floor(), (y + (h - 8.0 * self.s) / 2.0).floor(), self.s, text, color);
    }

    pub(crate) fn button(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str) -> bool {
        let hot = self.over(x, y, w, h);
        let (fill, light) = if hot {
            // Survol : plaque doree. Au repos : laque vermillon.
            ([0.85, 0.65, 0.16, 1.0], [1.0, 0.89, 0.54, 1.0])
        } else {
            ([0.72, 0.2, 0.165, 1.0], [0.91, 0.42, 0.29, 1.0])
        };
        let (fill, light) = if crate::ui::contrast() {
            // G21 : le contraste eleve : noir, liseré blanc, survol jaune.
            if hot {
                ([0.95, 0.85, 0.1, 1.0], [1.0, 1.0, 1.0, 1.0])
            } else {
                ([0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0])
            }
        } else {
            (fill, light)
        };
        self.ui.bevel(x, y, w, h, self.s, fill, light, [0.3, 0.07, 0.07, 1.0]);
        self.label(x, y, w, h, text, if crate::ui::contrast() && hot { [0.0, 0.0, 0.0, 1.0] } else { WHITE });
        if hot {
            crate::narrateur::hover(text);
        }
        if hot && self.click {
            crate::audio::play("clic", 0.6);
        }
        hot && self.click
    }

    /// Petit cadenas : une partie privee.
    fn lock(&mut self, x: f32, y: f32) {
        let (s, gold, dark) = (self.s, [0.95, 0.76, 0.26, 1.0], [0.35, 0.24, 0.05, 1.0]);
        // L'anse, puis le corps et son trou de serrure.
        self.ui.rect(x + s, y, 4.0 * s, s, gold);
        self.ui.rect(x + s, y, s, 3.0 * s, gold);
        self.ui.rect(x + 4.0 * s, y, s, 3.0 * s, gold);
        self.ui.rect(x, y + 3.0 * s, 6.0 * s, 5.0 * s, gold);
        self.ui.rect(x + 2.5 * s, y + 4.5 * s, s, 2.0 * s, dark);
    }

    fn toggle(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, value: &mut bool) {
        let label = format!("{text} : {}", if *value { "oui" } else { "non" });
        if self.button(x, y, w, h, &label) {
            *value = !*value;
        }
    }

    /// Interrupteur : une glissiere verte allumee, grise eteinte. Rend vrai quand on l'a bascule.
    fn switch(&mut self, x: f32, y: f32, value: &mut bool) -> bool {
        let s = self.s;
        let (w, h) = (30.0 * s, 14.0 * s);
        let hot = self.over(x, y, w, h);
        let track = match (*value, hot) {
            (true, false) => [0.22, 0.62, 0.3, 1.0],
            (true, true) => [0.3, 0.75, 0.38, 1.0],
            (false, false) => [0.22, 0.22, 0.27, 1.0],
            (false, true) => [0.32, 0.32, 0.38, 1.0],
        };
        self.ui.bevel(x, y, w, h, s, track, [0.06, 0.06, 0.08, 1.0], [0.45, 0.46, 0.52, 1.0]);
        let kx = if *value { x + w - h + s } else { x + s };
        self.ui.bevel(kx, y + s, h - 2.0 * s, h - 2.0 * s, s, [0.92, 0.9, 0.86, 1.0], [1.0, 1.0, 1.0, 1.0], [0.45, 0.42, 0.4, 1.0]);
        if hot && self.click {
            *value = !*value;
            return true;
        }
        false
    }

    /// Curseur horizontal ; `v` va de 0 a 1. `drag` retient le curseur en cours de deplacement.
    #[allow(clippy::too_many_arguments)]
    fn slider(&mut self, id: u8, x: f32, y: f32, w: f32, h: f32, text: &str, v: &mut f32, drag: &mut Option<u8>) {
        let s = self.s;
        if self.click && self.over(x, y, w, h) {
            *drag = Some(id);
        }
        if !self.down && *drag == Some(id) {
            *drag = None;
        }
        if *drag == Some(id) {
            *v = ((self.mouse.0 - x - 4.0 * s) / (w - 8.0 * s)).clamp(0.0, 1.0);
        }
        self.ui.bevel(x, y, w, h, s, [0.12, 0.12, 0.15, 1.0], [0.06, 0.06, 0.08, 1.0], [0.36, 0.37, 0.44, 1.0]);
        self.ui.rect(x + s, y + s, (w - 2.0 * s) * *v, h - 2.0 * s, [0.2, 0.3, 0.46, 1.0]);
        // Poignee fine, sous le texte, pour ne pas le masquer.
        let kx = x + 4.0 * s + (w - 8.0 * s) * *v - 1.5 * s;
        self.ui.rect(kx, y + s, 3.0 * s, h - 2.0 * s, [0.62, 0.74, 0.95, 1.0]);
        self.label(x, y, w, h, text, WHITE);
        if self.over(x, y, w, h) {
            crate::narrateur::hover(text);
        }
    }

    /// Champ de saisie ; renvoie vrai si on vient de cliquer dedans.
    #[allow(clippy::too_many_arguments)]
    fn field(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, value: &str, focused: bool, blink: bool) -> bool {
        let s = self.s;
        self.ui.text(x, y - 10.0 * s, s, title, GREY);
        let edge = if focused { [0.55, 0.68, 0.9, 1.0] } else { [0.36, 0.37, 0.44, 1.0] };
        self.ui.bevel(x, y, w, h, s, [0.05, 0.05, 0.07, 1.0], [0.02, 0.02, 0.03, 1.0], edge);
        if focused {
            crate::osk::want(value);
        }
        let cursor = if focused && blink { "_" } else { "" };
        self.ui.text(x + 5.0 * s, (y + (h - 8.0 * s) / 2.0).floor(), s, &format!("{value}{cursor}"), WHITE);
        let hit = self.click && self.over(x, y, w, h);
        if hit {
            crate::osk::open(true);
        }
        hit
    }
}

/// Un texte trop long, coupe a la largeur donnee (trois points a la fin : la police n'a pas de points de suspension).
pub(crate) fn coupe(text: &str, width: f32, s: f32) -> String {
    if Ui::text_width(text, s) <= width {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && Ui::text_width(&format!("{out}..."), s) > width {
        out.pop();
    }
    format!("{}...", out.trim_end())
}

/// Vague 6 : l'ecran « Relectures » : enregistrer ses parties ou non, puis la liste des enregistrements (nom, date,
/// duree, taille), avec Regarder, Renommer et Supprimer.
fn relectures_page(sh: &mut Shell, wd: &mut W, inp: &Input, blink: bool, (w, h): (f32, f32)) -> Action {
    use crate::relecture as rel;
    use winit::keyboard::KeyCode;
    let s = wd.s;
    let mut action = Action::None;
    let bh = 20.0 * s;
    let (pw, top) = ((w - 24.0 * s).min(460.0 * s), (h * 0.04).floor() + 32.0 * s);
    let px = ((w - pw) / 2.0).floor();
    let bottom = h - 30.0 * s;
    // Enregistrer ses parties : un interrupteur, et ce qu'il fait.
    let label = "Enregistrer mes parties";
    wd.ui.text(px, top + 3.0 * s, s, label, WHITE);
    let sx = px + Ui::text_width(label, s) + 8.0 * s;
    if wd.switch(sx, top, &mut sh.settings.record) {
        crate::audio::play("clic", 0.6);
        sh.settings.save();
    }
    let note = if sh.settings.record { "Chaque partie s'enregistre dès son début (voyant REC)." } else { "Les parties ne s'enregistrent pas." };
    wd.ui.text(sx + 36.0 * s, top + 3.0 * s, s, note, GREY);
    let Some(l) = sh.relectures.as_mut() else { return action };
    let y0 = top + 22.0 * s;
    if let Some(m) = &l.message {
        let lines = crate::chatbox::wrap(m, s, pw - 8.0 * s);
        for (k, line) in lines.iter().enumerate() {
            wd.ui.text(px, y0 + k as f32 * 10.0 * s, s, line, [1.0, 0.45, 0.4, 1.0]);
        }
    }
    let list_top = y0 + 24.0 * s;
    wd.ui.bevel(px, list_top, pw, bottom - 8.0 * s - list_top, s, [0.07, 0.07, 0.1, 0.9], [0.04, 0.04, 0.06, 1.0], [0.3, 0.31, 0.38, 1.0]);
    let (lx, lw) = (px + 6.0 * s, pw - 12.0 * s);
    let rh = 26.0 * s;
    let room = (((bottom - 14.0 * s - list_top - 6.0 * s) / (rh + 2.0 * s)).floor().max(1.0)) as usize;
    let most = l.fiches.len().saturating_sub(room);
    if inp.scroll != 0.0 && wd.over(px, list_top, pw, bottom - list_top) {
        l.scroll = (l.scroll as i32 - inp.scroll.signum() as i32).clamp(0, most as i32) as usize;
    }
    l.scroll = l.scroll.min(most);
    if l.fiches.is_empty() {
        let text = if sh.settings.record { "Aucune relecture pour l'instant : jouez une partie." } else { "Aucune relecture. Allumez « Enregistrer mes parties », puis jouez." };
        wd.ui.text((px + (pw - Ui::text_width(text, s)) / 2.0).floor(), list_top + 30.0 * s, s, text, GREY);
    }
    let now = crate::saves::now();
    let mut refresh = false;
    let fiches = l.fiches.clone();
    for (k, f) in fiches.iter().enumerate().skip(l.scroll).take(room) {
        let y = list_top + 6.0 * s + (k - l.scroll) as f32 * (rh + 2.0 * s);
        let hot = wd.over(lx, y, lw, rh);
        wd.ui.rect(lx, y, lw, rh, if hot { [0.2, 0.2, 0.28, 1.0] } else { [0.12, 0.12, 0.16, 1.0] });
        let editing = l.renommer.as_ref().filter(|r| r.0 == f.chemin).map(|r| r.1.clone());
        let name_w = lw - 250.0 * s;
        match &editing {
            Some(text) => {
                wd.field(lx + 4.0 * s, y + 3.0 * s, name_w, bh, "", text, true, blink);
            }
            None => {
                wd.ui.text(lx + 6.0 * s, y + 4.0 * s, s, &coupe(&f.nom, name_w - 4.0 * s, s), WHITE);
                let info = match (&f.entete, &f.erreur) {
                    (Some(e), _) => {
                        let mut t = format!("{} - {} - {}", crate::saves::ago(e.debut, now), rel::temps(e.duree_ms), rel::taille(f.taille));
                        if !e.joueur.is_empty() {
                            t += &format!(" - {}", e.joueur);
                        }
                        t
                    }
                    (None, Some(err)) => err.clone(),
                    (None, None) => String::new(),
                };
                let color = if f.erreur.is_some() { [1.0, 0.45, 0.4, 1.0] } else { GREY };
                wd.ui.text(lx + 6.0 * s, y + 15.0 * s, s, &coupe(&info, name_w - 4.0 * s, s), color);
            }
        }
        let rx = lx + lw - 240.0 * s;
        if editing.is_some() {
            if wd.button(rx, y + 3.0 * s, 80.0 * s, bh, "OK") {
                if let Some((p, text)) = l.renommer.take() {
                    l.message = rel::renommer(&p, &text).err();
                    refresh = true;
                }
            }
        } else if wd.button(rx, y + 3.0 * s, 80.0 * s, bh, "Renommer") {
            l.renommer = Some((f.chemin.clone(), f.nom.clone()));
            l.condamnee = None;
        }
        // Supprimer demande deux clics : le second confirme.
        let sure = l.condamnee.as_ref() == Some(&f.chemin);
        if wd.button(lx + lw - 156.0 * s, y + 3.0 * s, 76.0 * s, bh, if sure { "Confirmer ?" } else { "Supprimer" }) {
            if sure {
                if !rel::supprimer(&f.chemin) {
                    l.message = Some(format!("Impossible de supprimer « {} »", f.nom));
                }
                l.condamnee = None;
                refresh = true;
            } else {
                l.condamnee = Some(f.chemin.clone());
            }
        }
        if wd.button(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, "Regarder") {
            match &f.erreur {
                Some(err) => l.message = Some(err.clone()),
                None => action = Action::Replay(f.chemin.clone()),
            }
        }
    }
    if most > 0 {
        let track = room as f32 * (rh + 2.0 * s) - 2.0 * s;
        let knob = (track * room as f32 / l.fiches.len() as f32).max(8.0 * s);
        let ty = list_top + 6.0 * s;
        wd.ui.rect(px + pw - 4.0 * s, ty, 2.0 * s, track, [0.1, 0.1, 0.14, 1.0]);
        wd.ui.rect(px + pw - 4.0 * s, ty + (track - knob) * l.scroll as f32 / most as f32, 2.0 * s, knob, [0.85, 0.65, 0.16, 1.0]);
    }
    if let Some((p, mut text)) = l.renommer.take() {
        type_into(&mut text, inp, rel::NOM_MAX, seed_char);
        if inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter) {
            l.message = rel::renommer(&p, &text).err();
            refresh = true;
        } else {
            l.renommer = Some((p, text));
        }
    }
    if refresh {
        l.relire();
    }
    let half = ((200.0 * s - 4.0 * s) / 2.0).floor();
    let bx = ((w - 200.0 * s) / 2.0).floor();
    if wd.button(bx, bottom, half, bh, "Actualiser") {
        l.relire();
        l.message = None;
    }
    if wd.button(bx + half + 4.0 * s, bottom, half, bh, "Retour") {
        sh.relectures = None;
        sh.screen = Screen::Title;
    }
    action
}

/// Saisie clavier dans le champ actif : lettres, chiffres, ponctuation simple, retour arriere.
pub(crate) fn type_into(value: &mut String, inp: &Input, max: usize, allow: fn(char) -> bool) {
    for _ in 0..inp.backspace {
        value.pop();
    }
    for ch in inp.text.chars() {
        if allow(ch) && value.chars().count() < max {
            value.push(ch);
        }
    }
    crate::osk::want(value);
}

fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn seed_char(c: char) -> bool {
    !c.is_control()
}

/// L'interrupteur a glissiere (22 points sur 12) : une pastille arrondie, grise eteinte, verte allumee, et son bouton
/// blanc.
fn switch(ui: &mut Ui, s: f32, x: f32, y: f32, on: bool) {
    let (sw, sh) = (22.0 * s, 12.0 * s);
    let pill = |ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]| {
        ui.rect(x + 2.0 * s, y, w - 4.0 * s, h, col);
        ui.rect(x + s, y + s, w - 2.0 * s, h - 2.0 * s, col);
        ui.rect(x, y + 2.0 * s, w, h - 4.0 * s, col);
    };
    let track = if on { [0.2, 0.78, 0.35, 1.0] } else { [0.34, 0.34, 0.4, 1.0] };
    pill(ui, x, y, sw, sh, track);
    let kx = if on { x + sw - sh + s } else { x + s };
    pill(ui, kx, y + s, sh - 2.0 * s, sh - 2.0 * s, WHITE);
}

/// La roue dentee, dix points sur dix, dans un bouton carre (des reglages ; `tip` pour le narrateur) ; vrai au clic.
fn gear(wd: &mut W, x: f32, y: f32, size: f32, tip: &str) -> bool {
    const COG: [&str; 10] = ["....##....", ".#.####.#.", "..######..", ".###..###.", "###....###", "###....###", ".###..###.", "..######..", ".#.####.#.", "....##...."];
    let s = wd.s;
    let hot = wd.over(x, y, size, size);
    wd.ui.bevel(x, y, size, size, s, if hot { [0.85, 0.65, 0.16, 1.0] } else { [0.16, 0.16, 0.22, 1.0] }, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
    let (dx, dy) = (x + ((size - 10.0 * s) / 2.0).floor(), y + ((size - 10.0 * s) / 2.0).floor());
    for (r, line) in COG.iter().enumerate() {
        for (c, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                wd.ui.rect(dx + c as f32 * s, dy + r as f32 * s, s, s, [0.86, 0.88, 0.94, 1.0]);
            }
        }
    }
    if hot {
        crate::narrateur::hover(tip);
    }
    if hot && wd.click {
        crate::audio::play("clic", 0.6);
    }
    hot && wd.click
}

/// Un texte raccourci (avec « … ») pour tenir dans `width`.
fn fit(text: &str, width: f32, s: f32) -> String {
    if Ui::text_width(text, s) <= width {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && Ui::text_width(&format!("{out}…"), s) > width {
        out.pop();
    }
    format!("{}…", out.trim_end())
}

/// Ce qu'affiche un nombre des reglages : ses valeurs speciales en mots, sinon le nombre et son unite.
fn number_text(key: &crate::reglages::Key, v: i64, unit: &str) -> String {
    use crate::reglages::Key;
    match (key, v) {
        (Key::Border, 0) => "sans limite".into(),
        (Key::Idle, 0) => "jamais".into(),
        (Key::Protection, 0) => "aucune".into(),
        (Key::Game(r), -1) if *r == shared::gamerules::find("rayon_du_feu").unwrap_or(usize::MAX) => "partout".into(),
        _ if unit.is_empty() => v.to_string(),
        _ => format!("{v} {unit}"),
    }
}

/// La page « Reglages de la partie » : a gauche les rubriques, a droite leurs reglages en interrupteurs, nombres
/// (- et +, ou taper la valeur), choix (< et >) et textes, comme les reglages d'un serveur Discord. Une recherche
/// parcourt toutes les rubriques ; « Par defaut » remet la rubrique comme a l'origine. Chaque changement se garde.
fn reglages_page(sh: &mut Shell, wd: &mut W, inp: &Input, blink: bool, (w, h): (f32, f32), gold: [f32; 4]) -> Action {
    use crate::reglages::{Ctl, Key};
    use winit::keyboard::KeyCode;
    let s = wd.s;
    let bh = 20.0 * s;
    let Some(mut page) = sh.reglages.take() else {
        sh.screen = Screen::Multi;
        return Action::None;
    };
    let Some(mode) = sh.modes.get(page.mode).cloned() else {
        sh.screen = Screen::Multi;
        return Action::None;
    };
    let heading = "Réglages de la partie";
    let tw = Ui::text_width(heading, 3.0 * s);
    wd.ui.title(((w - tw) / 2.0).floor(), (h * 0.03).floor(), 3.0 * s, s, heading, gold);
    let (sw, mw, top) = (150.0 * s, 440.0 * s, (h * 0.03).floor() + 40.0 * s);
    let sx = ((w - sw - mw - 8.0 * s) / 2.0).floor();
    let mx = sx + sw + 8.0 * s;
    let bottom = h - 22.0 * s;
    let frame = ([0.07, 0.07, 0.1, 0.9], [0.04, 0.04, 0.06, 1.0], [0.3, 0.31, 0.38, 1.0]);
    wd.ui.bevel(sx, top, sw, bottom - top, s, frame.0, frame.1, frame.2);
    wd.ui.bevel(mx, top, mw, bottom - top, s, frame.0, frame.1, frame.2);
    // A gauche : le mode, puis les rubriques.
    let (ix, iw) = (sx + 6.0 * s, sw - 12.0 * s);
    wd.ui.text(ix, top + 8.0 * s, s, &fit(&mode.name, iw, s), gold);
    let mut y = top + 22.0 * s;
    let searching = !page.query.trim().is_empty();
    // Les rubriques du mode de jeu (et des mods) d'abord, puis un trait, puis celles de toute partie.
    let base = crate::reglages::CATS.len();
    let order: Vec<usize> = (base..page.cats.len()).chain(0..base).collect();
    let ch = 18.0 * s;
    for k in order {
        let name = page.cats[k].clone();
        if y + ch > bottom - 30.0 * s {
            break;
        }
        if k == 0 && page.cats.len() > base {
            wd.ui.rect(ix, y + s, iw, s, [0.3, 0.31, 0.38, 1.0]);
            y += 4.0 * s;
        }
        let picked = page.cat == k && !searching;
        let hot = wd.over(ix, y, iw, ch);
        let fill = match (picked, hot) {
            (true, _) => [0.85, 0.65, 0.16, 1.0],
            (false, true) => [0.3, 0.3, 0.4, 1.0],
            (false, false) => [0.14, 0.14, 0.19, 1.0],
        };
        wd.ui.rect(ix, y, iw, ch, fill);
        wd.ui.text(ix + 5.0 * s, y + 5.0 * s, s, &fit(&name, iw - 10.0 * s, s), WHITE);
        if hot {
            crate::narrateur::hover(&name);
        }
        if hot && wd.click {
            crate::audio::play("clic", 0.6);
            page.cat = k;
            page.scroll = 0;
            page.query.clear();
            sh.field = 0;
        }
        y += ch + s;
    }
    if wd.button(ix, bottom - 26.0 * s, iw, bh, "Terminé") {
        page.r.save(&mode);
        sh.screen = Screen::Multi;
        return Action::None;
    }
    // A droite : la rubrique, « Par defaut », la recherche.
    let (lx, lw) = (mx + 6.0 * s, mw - 12.0 * s);
    let head = top + 6.0 * s;
    let cat_name = if searching { "Recherche".to_string() } else { page.cats.get(page.cat).cloned().unwrap_or_default() };
    wd.ui.text(lx, head + 6.0 * s, s, &cat_name, gold);
    let search_w = 130.0 * s;
    let search_x = lx + lw - search_w;
    if wd.field(search_x, head, search_w, bh, "", &page.query, sh.field == 6, blink) {
        sh.field = 6;
        page.edit = None;
    }
    if page.query.is_empty() && sh.field != 6 {
        wd.ui.text(search_x + 5.0 * s, head + 6.0 * s, s, "Rechercher", GREY);
    }
    let reset_w = 80.0 * s;
    if !searching && wd.button(search_x - 6.0 * s - reset_w, head, reset_w, bh, "Par défaut") {
        page.r.reset(&mode, &page.packs, Some(page.cat));
        page.edit = None;
        page.r.save(&mode);
    }
    // Une ligne d'aide sous l'en-tete, selon la rubrique.
    let mut y0 = head + bh + 6.0 * s;
    let note = match page.cat {
        _ if searching => None,
        3 if page.r.rules.cheats => Some("La triche est permise : tout le monde a déjà toutes les commandes."),
        3 => Some("Les commandes allumées sont permises à tous, même sans triche."),
        0 if !mode.keep_world => Some("Chaque partie de ce mode se joue dans un monde neuf."),
        _ => None,
    };
    if let Some(n) = note {
        wd.ui.text(lx, y0, s, &fit(n, lw, s), GREY);
        y0 += 12.0 * s;
    }
    let foot = if mode.keep_world { "Pour les mondes neufs de ce mode ; un monde déjà créé garde les siens." } else { "Pour les prochaines parties de ce mode." };
    wd.ui.text(lx, bottom - 13.0 * s, s, &fit(foot, lw, s), GREY);
    // Les rangees.
    let all = page.r.rows(&mode, &page.packs, sh.host.visibility);
    let wanted = shared::commands::plain(page.query.trim());
    let rows: Vec<&crate::reglages::Row> = if searching {
        all.iter().filter(|r| shared::commands::plain(&r.label).contains(&wanted) || shared::commands::plain(&r.help).contains(&wanted)).collect()
    } else {
        all.iter().filter(|r| r.cat == page.cat).collect()
    };
    let rh = 30.0 * s;
    let list_h = bottom - 18.0 * s - y0;
    let room = ((list_h / rh).floor() as usize).max(1);
    let most = rows.len().saturating_sub(room);
    if wd.over(lx, y0, lw, list_h) && inp.scroll != 0.0 {
        page.scroll = (page.scroll as i32 - inp.scroll.signum() as i32 * 2).clamp(0, most as i32) as usize;
    }
    page.scroll = page.scroll.min(most);
    if most > 0 {
        let track = room as f32 * rh - 2.0 * s;
        let knob = (track * room as f32 / rows.len() as f32).max(8.0 * s);
        wd.ui.rect(lx + lw + s, y0, 2.0 * s, track, [0.1, 0.1, 0.14, 1.0]);
        wd.ui.rect(lx + lw + s, y0 + (track - knob) * page.scroll as f32 / most as f32, 2.0 * s, knob, [0.85, 0.65, 0.16, 1.0]);
    }
    if rows.is_empty() {
        wd.label(lx, y0, lw, rh, "Aucun réglage ne correspond.", GREY);
    }
    let mut change: Option<(Key, Ctl)> = None;
    let mut edit_hit = false;
    let small = 16.0 * s;
    let mut y = y0;
    for row in rows.iter().skip(page.scroll).take(room) {
        let hot = wd.over(lx, y, lw, rh - 2.0 * s);
        wd.ui.rect(lx, y, lw, rh - 2.0 * s, if hot { [0.16, 0.16, 0.22, 1.0] } else { [0.1, 0.1, 0.14, 1.0] });
        if row.changed {
            wd.ui.rect(lx, y, 2.0 * s, rh - 2.0 * s, [0.85, 0.65, 0.16, 1.0]);
        }
        let cy = y + ((rh - 2.0 * s - bh) / 2.0).floor();
        let ctl_w = match &row.ctl {
            Ctl::Switch(_) => 22.0 * s,
            Ctl::Number { .. } => 2.0 * small + 74.0 * s,
            Ctl::Choice { .. } => 2.0 * small + 104.0 * s,
            Ctl::Text { .. } => 150.0 * s,
        };
        let cx = lx + lw - 6.0 * s - ctl_w;
        let text_w = cx - lx - 16.0 * s;
        wd.ui.text(lx + 8.0 * s, y + 5.0 * s, s, &fit(&row.label, text_w, s), WHITE);
        let help = if searching { format!("{} · {}", page.cats.get(row.cat).map_or("", |c| c.as_str()), row.help) } else { row.help.clone() };
        wd.ui.text(lx + 8.0 * s, y + 16.0 * s, s, &fit(&help, text_w, s), GREY);
        if hot {
            crate::narrateur::hover(&row.label);
        }
        let editing = page.edit.as_ref().filter(|(k, _)| *k == row.key).map(|(_, t)| t.clone());
        match &row.ctl {
            Ctl::Switch(on) => {
                switch(wd.ui, s, cx, y + ((rh - 2.0 * s - 12.0 * s) / 2.0).floor(), *on);
                if hot && wd.click {
                    crate::audio::play("clic", 0.6);
                    change = Some((row.key.clone(), Ctl::Switch(!on)));
                }
            }
            Ctl::Number { v, min, max, step, unit } => {
                let st = Ctl::step(*v, *step);
                if wd.button(cx, cy, small, bh, "-") {
                    change = Some((row.key.clone(), Ctl::Number { v: (*v - st).max(*min), min: *min, max: *max, step: *step, unit: unit.clone() }));
                }
                let vx = cx + small + 2.0 * s;
                let vw = ctl_w - 2.0 * small - 4.0 * s;
                match &editing {
                    Some(t) => {
                        wd.field(vx, cy, vw, bh, "", t, true, blink);
                        if wd.over(vx, cy, vw, bh) && wd.click {
                            edit_hit = true;
                        }
                    }
                    None => {
                        let vhot = wd.over(vx, cy, vw, bh);
                        wd.ui.bevel(vx, cy, vw, bh, s, if vhot { [0.12, 0.12, 0.17, 1.0] } else { [0.05, 0.05, 0.07, 1.0] }, [0.02, 0.02, 0.03, 1.0], [0.36, 0.37, 0.44, 1.0]);
                        wd.label(vx, cy, vw, bh, &number_text(&row.key, *v, unit), WHITE);
                        if vhot && wd.click {
                            page.edit = Some((row.key.clone(), v.to_string()));
                            sh.field = 0;
                            edit_hit = true;
                        }
                    }
                }
                if wd.button(cx + ctl_w - small, cy, small, bh, "+") {
                    change = Some((row.key.clone(), Ctl::Number { v: (*v + st).min(*max), min: *min, max: *max, step: *step, unit: unit.clone() }));
                }
            }
            Ctl::Choice { v, names } => {
                let n = names.len().max(1);
                if wd.button(cx, cy, small, bh, "<") {
                    change = Some((row.key.clone(), Ctl::Choice { v: (v + n - 1) % n, names: names.clone() }));
                }
                let vx = cx + small + 2.0 * s;
                let vw = ctl_w - 2.0 * small - 4.0 * s;
                let vhot = wd.over(vx, cy, vw, bh);
                wd.ui.bevel(vx, cy, vw, bh, s, if vhot { [0.12, 0.12, 0.17, 1.0] } else { [0.05, 0.05, 0.07, 1.0] }, [0.02, 0.02, 0.03, 1.0], [0.36, 0.37, 0.44, 1.0]);
                let name = names.get(*v).map_or("", |x| x.as_str());
                wd.label(vx, cy, vw, bh, &fit(name, vw - 6.0 * s, s), WHITE);
                if vhot && wd.click {
                    crate::audio::play("clic", 0.6);
                    change = Some((row.key.clone(), Ctl::Choice { v: (v + 1) % n, names: names.clone() }));
                }
                if wd.button(cx + ctl_w - small, cy, small, bh, ">") {
                    change = Some((row.key.clone(), Ctl::Choice { v: (v + 1) % n, names: names.clone() }));
                }
            }
            Ctl::Text { v, hint, .. } => {
                let shown = editing.clone().unwrap_or_else(|| v.clone());
                // On voit la fin d'un long texte.
                let mut tail = shown.as_str();
                while Ui::text_width(tail, s) > ctl_w - 14.0 * s && !tail.is_empty() {
                    let cut = tail.char_indices().nth(1).map_or(tail.len(), |(k, _)| k);
                    tail = &tail[cut..];
                }
                if wd.field(cx, cy, ctl_w, bh, "", tail, editing.is_some(), blink) {
                    if editing.is_none() {
                        page.edit = Some((row.key.clone(), v.clone()));
                    }
                    sh.field = 0;
                    edit_hit = true;
                }
                if shown.is_empty() && editing.is_none() {
                    wd.ui.text(cx + 5.0 * s, cy + 6.0 * s, s, &fit(hint, ctl_w - 10.0 * s, s), GREY);
                }
            }
        }
        y += rh;
    }
    // La saisie : la recherche, ou le texte de la rangee qu'on modifie (un texte se garde a chaque lettre, un nombre a
    // Entree ou quand on clique ailleurs).
    let enter = inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter);
    if sh.field == 6 {
        let before = page.query.clone();
        type_into(&mut page.query, inp, 30, seed_char);
        if page.query != before {
            page.scroll = 0;
        }
    } else if let Some((key, mut t)) = page.edit.take() {
        let row = all.iter().find(|r| r.key == key).cloned();
        match row.map(|r| r.ctl) {
            Some(Ctl::Text { max, hint, .. }) => {
                type_into(&mut t, inp, max, seed_char);
                change = change.or(Some((key.clone(), Ctl::Text { v: t.clone(), hint, max })));
                if !(enter || (wd.click && !edit_hit)) {
                    page.edit = Some((key, t));
                }
            }
            Some(Ctl::Number { min, max, step, unit, .. }) => {
                type_into(&mut t, inp, 9, |c| c.is_ascii_digit() || c == '-');
                if enter || (wd.click && !edit_hit) {
                    if let Ok(v) = t.trim().parse::<i64>() {
                        change = change.or(Some((key, Ctl::Number { v: v.clamp(min, max), min, max, step, unit })));
                    }
                } else {
                    page.edit = Some((key, t));
                }
            }
            _ => {}
        }
    }
    if let Some((key, ctl)) = change {
        if let Some(v) = page.r.set(&mode, &page.packs, &key, &ctl) {
            sh.host.visibility = v;
        }
        page.r.save(&mode);
    }
    sh.reglages = Some(page);
    Action::None
}

/// G21 : les phrases du titre, a nous (theme japonais), dont une est tiree a chaque lancement ; certains jours ont
/// la leur.
const SPLASHES: [&str; 32] = [
    "Itadakimasu !",
    "Cent pour cent cubique !",
    "Ganbatte !",
    "Les kitsune ont neuf queues !",
    "Fait de blocs et de thé vert !",
    "Sakura en pleine floraison !",
    "Attention aux oni !",
    "Un bento par jour !",
    "Le torii vous attend !",
    "Plus de mochi !",
    "Kawaii et carré !",
    "Écrit à l'encre de sumi !",
    "Le kappa veut un concombre !",
    "Takamagahara est là-haut !",
    "Nouveau : des daruma !",
    "Shinkansen en blocs !",
    "Chaque bloc a son kami !",
    "Hanami entre amis !",
    "Ne réveillez pas le tengu !",
    "Ramen à la lanterne !",
    "Origami en trois dimensions !",
    "Les yōkai sortent la nuit !",
    "Sugoi !",
    "Pierre, bois et bambou !",
    "Le chat porte-bonheur salue !",
    "Haïku en pixels !",
    "Tatami sous les pieds !",
    "Le soleil se lève à l'est !",
    "Le shamisen joue au loin !",
    "Un onsen derrière la colline !",
    "Plus mignon qu'un tanuki !",
    "Konnichiwa !",
];

fn splash() -> &'static str {
    use std::sync::OnceLock;
    static PICK: OnceLock<&'static str> = OnceLock::new();
    PICK.get_or_init(|| {
        let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default();
        let (_, month, day) = civil(now.as_secs() as i64 / 86400);
        match (month, day) {
            (1, 1) => "Bonne année ! Akemashite omedetō !",
            (12, 24) | (12, 25) => "Joyeux Noël !",
            (10, 31) => "Gare aux yōkai cette nuit !",
            (3, 3) => "Hina matsuri !",
            (5, 5) => "Kodomo no hi : les carpes volent !",
            (7, 7) => "Tanabata : faites un vœu !",
            _ => SPLASHES[(now.subsec_nanos() as usize ^ now.as_secs() as usize) % SPLASHES.len()],
        }
    })
}

/// La date (annee, mois, jour) du jour `days` compte depuis le 1er janvier 1970.
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

#[cfg(test)]
mod tests {
    /// G21 : la date des phrases du titre (les jours qui ont la leur).
    #[test]
    fn splash_dates() {
        assert_eq!(super::civil(0), (1970, 1, 1));
        assert_eq!(super::civil(20_446), (2025, 12, 24));
        assert_eq!(super::civil(11_017), (2000, 3, 1));
        assert!(!super::splash().is_empty());
    }
}

/// Dessine le menu courant et renvoie l'action demandee.
pub fn draw(sh: &mut Shell, ui: &mut Ui, inp: &Input, s: f32) -> Action {
    let (w, h) = (ui.w, ui.h);
    let in_game = sh.game.is_some();
    // Hors partie, derriere, le panorama du titre (`panorama.rs`, G110), dessine avec la scene.
    if in_game && !(sh.screen == Screen::Carte && sh.game.as_ref().is_some_and(|g| g.globe.is_some())) {
        ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.02, 0.62]);
    }
    let blink = (sh.t * 2.0) as i32 % 2 == 0;
    let mut wd = W { ui, mouse: inp.mouse, click: inp.lmb_click, down: inp.lmb, s };
    let (bw, bh, gap) = (200.0 * s, 20.0 * s, 4.0 * s);
    let x = ((w - bw) / 2.0).floor();
    let mut action = Action::None;

    // G21 : le logo monochrome (blanc) des options d'accessibilite.
    let gold = if sh.settings.mono_logo { [1.0, 1.0, 1.0, 1.0] } else { [1.0, 0.86, 0.36, 1.0] };
    let title = |wd: &mut W, text: &str, y: f32, scale: f32| {
        let tw = Ui::text_width(text, scale);
        // Une ombre fine : a cette taille, l'ombre d'un point entier empaterait le titre.
        wd.ui.title(((w - tw) / 2.0).floor(), y, scale, scale / 3.0, text, gold);
    };

    match sh.screen {
        Screen::Title => {
            title(&mut wd, "EPICUBE CRAFT", (h * 0.16).floor(), 5.0 * s);
            // G21 : la phrase du titre (le splash de Minecraft) : jaune, penchee, qui bat doucement.
            if !sh.settings.hide_splash {
                let text = splash();
                let tw = Ui::text_width("EPICUBE CRAFT", 5.0 * s);
                let (cx, cy) = ((w / 2.0 + tw / 2.0 - 10.0 * s).floor(), (h * 0.16).floor() + 38.0 * s);
                let pulse = 1.8 - ((sh.t * std::f32::consts::TAU).sin().abs()) * 0.1;
                let fit = (100.0 / (Ui::text_width(text, 1.0) + 32.0)).min(1.0);
                let mark = wd.ui.v.len();
                let sw = Ui::text_width(text, s);
                wd.ui.text(cx - sw / 2.0, cy - 4.0 * s, s, text, [1.0, 1.0, 0.0, 1.0]);
                wd.ui.transform_since(mark, cx, cy, -20f32.to_radians(), pulse * fit);
            }
            // Un seul bouton « Jouer », choix d'Epicube : il ouvre l'ecran Jouer entier, ou sont reunis ce que Minecraft
            // separe en Solo, Multijoueur et Realms (les modes qu'on heberge, le reseau local, les parties en ligne).
            // Puis Parametres et Quitter cote a cote.
            let mut y = (h * 0.44).floor();
            if wd.button(x, y, bw, bh, "Jouer") {
                sh.open_play();
            }
            y += bh + gap + (4.0 * s).floor();
            let half = ((bw - gap) / 2.0).floor();
            if wd.button(x, y, half, bh, "Paramètres") {
                sh.screen = Screen::Settings;
            }
            if wd.button(x + bw - half, y, half, bh, "Quitter") {
                action = Action::Quit;
            }
            y += bh + gap;
            // G31 : la langue et l'accessibilite, des l'ecran titre (comme les deux petits boutons de Minecraft).
            let lang = crate::langue::LANGS[(sh.settings.lang as usize).min(crate::langue::LANGS.len() - 1)].1;
            if wd.button(x, y, half, bh, &format!("Langue : {lang}")) {
                sh.settings.lang = (sh.settings.lang + 1) % crate::langue::LANGS.len() as u8;
                sh.settings.save();
            }
            if wd.button(x + bw - half, y, half, bh, "Accessibilité") {
                sh.access_page = true;
                sh.screen = Screen::Settings;
            }
            y += bh + gap;
            // C18 : la galerie des captures (Screenshot Viewer) ; vague 6 : les parties enregistrees, a revoir d'une
            // camera libre.
            if wd.button(x, y, half, bh, "Captures") {
                sh.galerie = Some(crate::shashin::Galerie::open(Screen::Title));
                sh.screen = Screen::Captures;
            }
            if wd.button(x + bw - half, y, half, bh, "Relectures") {
                sh.open_relectures();
            }
            // Sous quel nom on joue : le compte du launcher, ou hors ligne.
            let who = match &sh.account {
                Some(a) if a.expired => format!("Compte : {} (session expirée, solo seulement)", a.name),
                Some(a) => format!("Compte : {}", a.name),
                None => format!("Hors ligne : {}", sh.settings.name),
            };
            wd.ui.text(w - Ui::text_width(&who, s) - 4.0 * s, h - 12.0 * s, s, &who, GREY);
            wd.ui.text(4.0 * s, h - 12.0 * s, s, "Epicube Craft 0.22.1", GREY);
        }
        Screen::Multi => {
            let heading = "Jouer";
            title(&mut wd, heading, (h * 0.03).floor(), 3.0 * s);
            let Some(b) = sh.browser.as_mut() else { return action };
            b.poll();
            // A gauche les modes de jeu, a droite les parties du mode choisi.
            let (sw, mw, top) = (150.0 * s, 440.0 * s, (h * 0.03).floor() + 40.0 * s);
            let sx = ((w - sw - mw - 8.0 * s) / 2.0).floor();
            let mx = sx + sw + 8.0 * s;
            let bottom = h - 22.0 * s;
            wd.ui.bevel(sx, top, sw, bottom - top, s, [0.07, 0.07, 0.1, 0.9], [0.04, 0.04, 0.06, 1.0], [0.3, 0.31, 0.38, 1.0]);
            wd.ui.bevel(mx, top, mw, bottom - top, s, [0.07, 0.07, 0.1, 0.9], [0.04, 0.04, 0.06, 1.0], [0.3, 0.31, 0.38, 1.0]);
            let (ix, iw) = (sx + 6.0 * s, sw - 12.0 * s);
            // Les modes que l'on peut heberger, puis ceux que d'autres hebergent.
            let online = b.categories();
            let mut modes: Vec<(String, String, usize)> = sh.modes.iter().map(|m| (m.id.clone(), m.name.clone(), online.iter().find(|c| c.0 == m.id).map_or(0, |c| c.2))).collect();
            for c in &online {
                if !modes.iter().any(|k| k.0 == c.0) {
                    modes.push(c.clone());
                }
            }

            if !modes.iter().any(|m| m.0 == b.mode) {
                b.mode = modes.first().map(|m| m.0.clone()).unwrap_or_default();
            }
            // Recherche parmi les modes de jeu.
            if wd.field(ix, top + 6.0 * s, iw, bh, "", &b.mode_query, sh.field == 1, blink) {
                sh.field = 1;
            }
            if b.mode_query.is_empty() && sh.field != 1 {
                wd.ui.text(ix + 5.0 * s, top + 12.0 * s, s, "Rechercher un mode", GREY);
            }
            let wanted = shared::commands::plain(b.mode_query.trim());
            let picked_name = modes.iter().find(|c| c.0 == b.mode).map_or(String::new(), |c| c.1.clone());
            modes.retain(|m| wanted.is_empty() || shared::commands::plain(&m.1).contains(&wanted));
            let mut y = top + 12.0 * s + bh;
            // La liste s'arrete au-dessus de « Retour » (le type de monde et le reste sont sous la roue dentee).
            let list_bottom = bottom - 32.0 * s;
            let room = ((list_bottom - y) / (bh + 2.0 * s)).floor().max(1.0) as usize;
            // La liste defile a la molette quand elle depasse ; un repere a droite dit ou l'on en est.
            let most = modes.len().saturating_sub(room);
            if wd.over(ix, y, iw, room as f32 * (bh + 2.0 * s)) && inp.scroll != 0.0 {
                b.mode_scroll = (b.mode_scroll as i32 - inp.scroll.signum() as i32 * 2).clamp(0, most as i32) as usize;
            }
            b.mode_scroll = b.mode_scroll.min(most);
            if most > 0 {
                let track = room as f32 * (bh + 2.0 * s) - 2.0 * s;
                let knob = (track * room as f32 / modes.len() as f32).max(8.0 * s);
                wd.ui.rect(ix + iw + s, y, 2.0 * s, track, [0.1, 0.1, 0.14, 1.0]);
                wd.ui.rect(ix + iw + s, y + (track - knob) * b.mode_scroll as f32 / most as f32, 2.0 * s, knob, [0.85, 0.65, 0.16, 1.0]);
            }
            for (id, name, n) in modes.iter().skip(b.mode_scroll).take(room) {
                let picked = b.mode == *id;
                let hot = wd.over(ix, y, iw, bh);
                let fill = match (picked, hot) {
                    (true, _) => [0.85, 0.65, 0.16, 1.0],
                    (false, true) => [0.3, 0.3, 0.4, 1.0],
                    (false, false) => [0.14, 0.14, 0.19, 1.0],
                };
                wd.ui.rect(ix, y, iw, bh, fill);
                wd.ui.text(ix + 5.0 * s, y + 6.0 * s, s, name, WHITE);
                let count = n.to_string();
                wd.ui.text(ix + iw - 5.0 * s - Ui::text_width(&count, s), y + 6.0 * s, s, &count, if picked { WHITE } else { GREY });
                if hot && wd.click {
                    crate::audio::play("clic", 0.6);
                    b.mode = id.clone();
                    b.page = 0;
                }
                y += bh + 2.0 * s;
            }
            if wd.button(ix, bottom - 26.0 * s, iw, bh, "Retour") {
                sh.screen = Screen::Title;
                sh.browser = None;
                return action;
            }
            // Les parties du mode choisi, publiques ou privees.
            let (lx, lw) = (mx + 6.0 * s, mw - 12.0 * s);
            let head = top + 6.0 * s;
            let rows = b.shown();
            wd.ui.text(lx, head + 6.0 * s, s, &format!("{picked_name} : {} partie{}", rows.len(), if rows.len() > 1 { "s" } else { "" }), [1.0, 0.86, 0.36, 1.0]);
            // Recherche parmi les parties, puis le petit « + » : creer sa propre partie de ce mode.
            let hostable = sh.modes.iter().position(|m| m.id == b.mode);
            // A cote du « + », un interrupteur a glissiere : allume, la partie que l'on cree est privee (reservee aux amis).
            let label = "Privée";
            let (sw, sh_) = (22.0 * s, 12.0 * s);
            let tw = Ui::text_width(label, s) + 5.0 * s + sw;
            let endless = hostable.is_some_and(|k| sh.modes[k].keep_world);
            // De droite a gauche : le « + », la roue dentee des reglages, la disquette (modes sans fin), l'interrupteur.
            let plus_x = lx + lw - bh;
            let gear_x = plus_x - bh - 4.0 * s;
            let disk_x = gear_x - bh - 4.0 * s;
            let toggle_x = if endless { disk_x } else { gear_x } - 8.0 * s - tw;
            if !endless {
                sh.saves_open = false;
            }
            let search_x = toggle_x - 8.0 * s - 150.0 * s;
            if wd.field(search_x, head, 150.0 * s, bh, "", &b.query, sh.field == 2, blink) {
                sh.field = 2;
            }
            if b.query.is_empty() && sh.field != 2 {
                wd.ui.text(search_x + 5.0 * s, head + 6.0 * s, s, "Rechercher une partie", GREY);
            }
            if hostable.is_some() {
                let private = sh.host.visibility == 1;
                wd.ui.text(toggle_x, head + 6.0 * s, s, label, if private { WHITE } else { GREY });
                switch(wd.ui, s, toggle_x + tw - sw, head + ((bh - sh_) / 2.0).floor(), private);
                if wd.over(toggle_x, head, tw, bh) && wd.click {
                    crate::audio::play("clic", 0.6);
                    sh.host.visibility = if private { 0 } else { 1 };
                }
                // La disquette : les parties sauvegardees de ce mode, a reprendre.
                if endless {
                    let hot = wd.over(disk_x, head, bh, bh);
                    let on = sh.saves_open;
                    wd.ui.bevel(disk_x, head, bh, bh, s, if on || hot { [0.85, 0.65, 0.16, 1.0] } else { [0.16, 0.16, 0.22, 1.0] }, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
                    let (dx, dy, u) = (disk_x + ((bh - 10.0 * s) / 2.0).floor(), head + ((bh - 10.0 * s) / 2.0).floor(), s);
                    wd.ui.rect(dx, dy, 10.0 * u, 10.0 * u, [0.22, 0.32, 0.62, 1.0]);
                    wd.ui.rect(dx + 8.0 * u, dy, 2.0 * u, 2.0 * u, if on || hot { [0.85, 0.65, 0.16, 1.0] } else { [0.16, 0.16, 0.22, 1.0] });
                    wd.ui.rect(dx + 2.0 * u, dy, 5.0 * u, 3.0 * u, [0.82, 0.84, 0.9, 1.0]);
                    wd.ui.rect(dx + 5.0 * u, dy + u * 0.5, u, 2.0 * u, [0.22, 0.32, 0.62, 1.0]);
                    wd.ui.rect(dx + 2.0 * u, dy + 5.0 * u, 6.0 * u, 5.0 * u, [0.95, 0.95, 0.97, 1.0]);
                    wd.ui.rect(dx + 3.0 * u, dy + 7.0 * u, 4.0 * u, u * 0.6, [0.5, 0.52, 0.6, 1.0]);
                    if hot && wd.click {
                        crate::audio::play("clic", 0.6);
                        sh.saves_open = !sh.saves_open;
                        sh.doomed = None;
                    }
                }
                // La roue dentee : les reglages des parties de ce mode (monde, regles, permissions, mods).
                if gear(&mut wd, gear_x, head, bh, "Réglages de la partie") {
                    sh.open_reglages(hostable.unwrap_or(0));
                    return action;
                }
                // Le « + » cree aussitot une partie du mode choisi. Dans un mode sans fin, c'est une partie
                // neuve, sauvegardee toute seule.
                if wd.button(plus_x, head, bh, bh, "+") {
                    sh.host.pick = hostable.unwrap_or(0);
                    sh.host.world.clear();
                    action = Action::Host;
                }
            }
            let (y3, rh) = (head + bh + 6.0 * s, 26.0 * s);
            if sh.saves_open {
                let mode = hostable.map(|k| (sh.modes[k].id.clone(), sh.modes[k].name.clone())).unwrap_or_default();
                let list = crate::saves::list(&mode.0, &mode.1);
                let now = crate::saves::now();
                // Par-dessus le compte des parties en ligne : celui des parties sauvegardees.
                wd.ui.rect(lx - s, head, search_x - lx - 4.0 * s, bh, [0.09, 0.09, 0.13, 1.0]);
                wd.ui.text(lx, head + 6.0 * s, s, &format!("{} : {} sauvegarde{}", mode.1, list.len(), if list.len() > 1 { "s" } else { "" }), [1.0, 0.86, 0.36, 1.0]);
                if list.is_empty() {
                    let text = "Aucune partie sauvegardée. Le « + » en crée une.";
                    wd.ui.text((mx + (mw - Ui::text_width(text, s)) / 2.0).floor(), y3 + 40.0 * s, s, text, GREY);
                }
                let room = (((bottom - 8.0 * s - y3) / (rh + 2.0 * s)).floor().max(1.0)) as usize;
                // n° 140 : la partie que survole la souris, sinon la plus recente, se prepare deja (voir
                // `server::preparer`) : le clic sur « Reprendre » la trouvera prete.
                let mut wanted: Option<String> = None;
                for (k, save) in list.iter().take(room).enumerate() {
                    let y = y3 + k as f32 * (rh + 2.0 * s);
                    let hot = wd.over(lx, y, lw, rh);
                    wd.ui.rect(lx, y, lw, rh, if hot { [0.2, 0.2, 0.28, 1.0] } else { [0.12, 0.12, 0.16, 1.0] });
                    // Renommer : le nom devient un champ ; Entree (ou « OK ») le garde, Echap ou un clic ailleurs l'oublie.
                    let editing = sh.renaming.as_ref().filter(|r| r.0 == save.world).map(|r| r.1.clone());
                    let name_w = lw - 254.0 * s;
                    match &editing {
                        Some(text) => {
                            wd.field(lx + 4.0 * s, y + 3.0 * s, name_w, bh, "", text, true, blink);
                        }
                        None => {
                            wd.ui.text(lx + 6.0 * s, y + 4.0 * s, s, &save.name, WHITE);
                            wd.ui.text(lx + 6.0 * s, y + 15.0 * s, s, &crate::saves::ago(save.played, now), GREY);
                        }
                    }
                    let rx = lx + lw - 244.0 * s;
                    if editing.is_some() {
                        if wd.button(rx, y + 3.0 * s, 84.0 * s, bh, "OK") {
                            if let Some((world, text)) = sh.renaming.take() {
                                crate::saves::rename(&world, &mode.0, &text);
                            }
                        }
                    } else if wd.button(rx, y + 3.0 * s, 84.0 * s, bh, "Renommer") {
                        sh.renaming = Some((save.world.clone(), save.name.clone()));
                        sh.doomed = None;
                        sh.field = 0;
                    }
                    if hot {
                        wanted = Some(save.world.clone());
                    }
                    if wd.button(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, "Reprendre") {
                        sh.host.pick = hostable.unwrap_or(0);
                        sh.host.world = save.world.clone();
                        sh.saves_open = false;
                        action = Action::Host;
                    }
                    // Supprimer demande deux clics : le second confirme.
                    let sure = sh.doomed.as_deref() == Some(save.world.as_str());
                    if wd.button(lx + lw - 156.0 * s, y + 3.0 * s, 76.0 * s, bh, if sure { "Confirmer ?" } else { "Supprimer" }) {
                        if sure {
                            // Un monde prepare d'avance (n° 140) est oublie avec lui.
                            server::oublier_prepare();
                            crate::saves::delete(&save.world);
                            sh.doomed = None;
                        } else {
                            sh.doomed = Some(save.world.clone());
                        }
                    }
                }
                if let (Some(i), Some(w)) = (hostable, wanted.or_else(|| list.first().map(|s| s.world.clone()))) {
                    crate::prepare_world(&w, || {
                        let pack = sh.modes[i].pack.clone();
                        move || match pack {
                            Some(p) => vec![p],
                            None => crate::modes::extras(),
                        }
                    });
                }
                if let Some((world, mut text)) = sh.renaming.take() {
                    use winit::keyboard::KeyCode;
                    type_into(&mut text, inp, crate::saves::NAME_MAX, seed_char);
                    let enter = inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter);
                    if enter {
                        crate::saves::rename(&world, &mode.0, &text);
                    } else if !inp.pressed.contains(&KeyCode::Escape) && sh.field == 0 {
                        sh.renaming = Some((world, text));
                    }
                    return action;
                }
                match sh.field {
                    1 => type_into(&mut b.mode_query, inp, 16, seed_char),
                    _ => type_into(&mut b.query, inp, 20, seed_char),
                }
                return action;
            }
            let per_page = (((bottom - 28.0 * s - y3) / (rh + 2.0 * s)).floor().max(1.0)) as usize;
            let pages = rows.len().div_ceil(per_page).max(1);
            b.page = b.page.min(pages - 1);
            let state = match &b.list {
                None => Some("Recherche des parties en ligne...".to_string()),
                Some(Err(e)) => Some(format!("Parties indisponibles : {e}. Le « + » crée la vôtre.")),
                Some(Ok(_)) if rows.is_empty() => Some("Aucune partie pour le moment. Le « + » crée la vôtre.".to_string()),
                _ => None,
            };
            if let Some(text) = state {
                wd.ui.text((mx + (mw - Ui::text_width(&text, s)) / 2.0).floor(), y3 + 40.0 * s, s, &text, GREY);
            }
            for (k, row) in rows.iter().skip(b.page * per_page).take(per_page).enumerate() {
                let y = y3 + k as f32 * (rh + 2.0 * s);
                let hot = wd.over(lx, y, lw, rh);
                wd.ui.rect(lx, y, lw, rh, if hot { [0.2, 0.2, 0.28, 1.0] } else { [0.12, 0.12, 0.16, 1.0] });
                // Une partie privee porte un cadenas.
                let nx = if row.private {
                    wd.lock(lx + 6.0 * s, y + 4.0 * s);
                    lx + 16.0 * s
                } else {
                    lx + 6.0 * s
                };
                wd.ui.text(nx, y + 4.0 * s, s, &row.name, WHITE);
                let mut about: Vec<String> = Vec::new();
                if !row.host_name.is_empty() {
                    about.push(format!("chez {}", row.host_name));
                }
                about.extend(row.tags.iter().map(|t| format!("#{t}")));
                if row.mods > 0 {
                    about.push(format!("{} mod{}", row.mods, if row.mods > 1 { "s" } else { "" }));
                }
                wd.ui.text(lx + 6.0 * s, y + 15.0 * s, s, &about.join("  "), GREY);
                let count = format!("{} / {}", row.players, row.max_players);
                wd.ui.text(lx + lw - 84.0 * s - Ui::text_width(&count, s), y + 9.0 * s, s, &count, if row.full() { [1.0, 0.5, 0.5, 1.0] } else { WHITE });
                // Le ping : quatre barres, vertes selon sa qualite, et les millisecondes.
                // (Une partie privee qui ne nous est pas ouverte ne donne pas son adresse : pas de ping.)
                if !row.address.is_empty() {
                    let ping = b.ping(&row.address);
                    let lit = ping.flatten().map_or(0, crate::browser::bars);
                    let px = lx + lw - 190.0 * s;
                    for i in 0..4 {
                        let h = (3.0 + 3.0 * i as f32) * s;
                        wd.ui.rect(px + i as f32 * 4.0 * s, y + 19.0 * s - h, 3.0 * s, h, if i < lit { [0.3, 0.86, 0.36, 1.0] } else { [0.26, 0.26, 0.32, 1.0] });
                    }
                    let ms = match ping {
                        None => "...".to_string(),
                        Some(None) => "- ms".to_string(),
                        Some(Some(ms)) => format!("{ms} ms"),
                    };
                    wd.ui.text(px + 19.0 * s, y + 9.0 * s, s, &ms, if lit > 0 { WHITE } else { GREY });
                }
                if row.locked() {
                    // Privee, chez un ami : comme sur Fortnite, on demande a la rejoindre ; il accepte ou refuse.
                    if b.asked.contains(&row.id) {
                        wd.ui.bevel(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, s, [0.2, 0.2, 0.24, 1.0], [0.3, 0.3, 0.36, 1.0], [0.1, 0.1, 0.12, 1.0]);
                        wd.label(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, "Demandé", GREY);
                    } else if wd.button(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, "Demander") {
                        b.asked.insert(row.id.clone());
                        action = Action::AskToJoin(row.id.clone(), row.host_name.clone());
                    }
                } else if wd.button(lx + lw - 76.0 * s, y + 3.0 * s, 72.0 * s, bh, if row.full() { "Complet" } else { "Rejoindre" }) && !row.full() {
                    action = Action::JoinAt(row.address.clone());
                }
            }
            if pages > 1 {
                let by = bottom - 24.0 * s;
                if wd.button(lx, by, 80.0 * s, bh, "Précédent") {
                    b.page = b.page.saturating_sub(1);
                }
                if wd.button(lx + lw - 80.0 * s, by, 80.0 * s, bh, "Suivant") {
                    b.page = (b.page + 1).min(pages - 1);
                }
                wd.label(lx, by, lw, bh, &format!("{} / {pages}", b.page + 1), GREY);
            }
            match sh.field {
                1 => type_into(&mut b.mode_query, inp, 16, seed_char),
                _ => {
                    let before = b.query.clone();
                    type_into(&mut b.query, inp, 20, seed_char);
                    if b.query != before {
                        b.page = 0;
                    }
                }
            }
        }
        Screen::Settings | Screen::PauseSettings => {
            if sh.skin.is_none() {
                let name = if sh.ext_page.is_some() {
                    "Extensions"
                } else if sh.packs_page.is_some() {
                    "Packs de ressources"
                } else if sh.terre_page.is_some() {
                    "Données de la Terre"
                } else if sh.tex_page {
                    "Textures"
                } else if sh.keys_page && sh.pad_page {
                    "Manette"
                } else if sh.keys_page {
                    "Contrôles"
                } else {
                    "Paramètres"
                };
                title(&mut wd, name, (h * 0.06).floor(), 3.0 * s);
            }
            // Deux colonnes.
            let cw = 190.0 * s;
            let (x1, x2) = ((w / 2.0 - cw - 3.0 * s).floor(), (w / 2.0 + 3.0 * s).floor());
            let y0 = (h * 0.06).floor() + 40.0 * s;
            let row = |k: f32| y0 + k * (bh + gap);
            if sh.skin.is_some() {
                // L'editeur de skin : il occupe tout l'ecran des parametres.
                title(&mut wd, "Skin", (h * 0.03).floor(), 3.0 * s);
                let pw = (w - 24.0 * s).min(440.0 * s);
                let (px, py) = (((w - pw) / 2.0).floor(), (h * 0.03).floor() + 34.0 * s);
                let ph = h - py - 6.0 * s;
                wd.ui.rect(px - 6.0 * s, py - 6.0 * s, pw + 12.0 * s, ph + 6.0 * s, [0.07, 0.07, 0.1, 0.93]);
                // Deux onglets : dessiner son skin, ou feuilleter ceux que les joueurs ont publies.
                let tab = sh.skin.as_ref().map_or(0, |e| e.tab);
                for (k, name) in ["Éditeur", "Bibliothèque"].into_iter().enumerate() {
                    let (tx, tw) = (px + k as f32 * 92.0 * s, 90.0 * s);
                    let hot = wd.over(tx, py, tw, bh);
                    wd.ui.bevel(tx, py, tw, bh, s, if tab == k { [0.85, 0.65, 0.16, 1.0] } else if hot { [0.3, 0.3, 0.4, 1.0] } else { [0.14, 0.14, 0.19, 1.0] }, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
                    wd.label(tx, py, tw, bh, name, WHITE);
                    if hot && wd.click && tab != k {
                        if let Some(ed) = sh.skin.as_mut() {
                            ed.tab = k;
                        }
                        if k == 1 && sh.shelf.is_none() {
                            sh.shelf = Some(crate::skinlib::Shelf::open(sh.account.as_ref().map(|a| a.token.clone())));
                        }
                        sh.field = if k == 1 { 1 } else { 0 };
                    }
                }
                let (cy, chh) = (py + bh + 6.0 * s, ph - bh - 6.0 * s);
                let model = sh.models[crate::models::PLAYER].clone();
                let mut ask = crate::skin::Ask::Nothing;
                let tab = sh.skin.as_ref().map_or(0, |e| e.tab);
                if tab == 1 {
                    let mine = sh.skins[crate::skin::OWN].clone().unwrap_or_else(crate::skin::default_skin);
                    let mut field = sh.field as u8;
                    let mut wear = None;
                    if let Some(shelf) = sh.shelf.as_mut() {
                        shelf.poll();
                        match shelf.draw(wd.ui, &mine, wd.mouse, wd.click, px, cy, pw, chh, s, sh.t, &mut field) {
                            crate::skinlib::Ask::Wear(skin) => wear = Some(skin),
                            crate::skinlib::Ask::Close => ask = crate::skin::Ask::Close,
                            crate::skinlib::Ask::Nothing => {}
                        }
                        match field {
                            1 => type_into(&mut shelf.query, inp, 24, seed_char),
                            2 => type_into(&mut shelf.name, inp, 24, seed_char),
                            _ => {}
                        }
                        // Les skins de la page rejoignent l'atlas, chacun dans sa case.
                        for (slot, skin) in shelf.fresh.drain(..) {
                            sh.skins[slot] = Some(skin);
                            sh.skin_dirty.push(slot);
                        }
                    }
                    sh.field = field as _;
                    if let (Some(skin), Some(ed)) = (wear, sh.skin.as_mut()) {
                        // Le skin choisi devient celui que l'on dessine : on revient a l'editeur pour l'enregistrer.
                        ed.take(skin);
                        ed.tab = 0;
                        ed.note = "Skin de la bibliothèque : enregistrez pour le garder.".into();
                    }
                } else if let Some(ed) = sh.skin.as_mut() {
                    ask = ed.draw(wd.ui, &model, wd.mouse, wd.click, wd.down, px, cy, pw, chh, s, 1.0 / 60.0);
                }
                if let Some(ed) = sh.skin.as_mut() {
                    if ed.dirty {
                        // Le dessin en cours se voit aussitot sur le personnage.
                        ed.dirty = false;
                        sh.skins[crate::skin::OWN] = Some(ed.px.clone());
                        sh.skin_dirty.push(crate::skin::OWN);
                    }
                }
                match ask {
                    crate::skin::Ask::Close => sh.close_skin(),
                    crate::skin::Ask::Saved => sh.skin_saved(),
                    crate::skin::Ask::Nothing => {}
                }
                return action;
            }
            if let Some(pg) = sh.packs_page.as_mut() {
                // Les packs de ressources : d'autres textures et modeles, allumes par un interrupteur, le plus haut de la
                // liste l'emportant (voir `packs`).
                let lw = (w - 24.0 * s).min(440.0 * s);
                let lx = ((w - lw) / 2.0).floor();
                let ry = y0 - 8.0 * s;
                const PER_PAGE: usize = 6;
                let rh = 27.0 * s;
                let on = sh.settings.packs.clone();
                let list = pg.ordered(&on);
                if list.is_empty() {
                    let msg = "Aucun pack : créez-en un, ou déposez-en dans le dossier des packs.";
                    wd.ui.text(((w - Ui::text_width(msg, s)) / 2.0).floor(), ry + 4.0 * s, s, msg, GREY);
                }
                let pages = list.len().div_ceil(PER_PAGE).max(1);
                pg.page = pg.page.min(pages - 1);
                let mut packs = on.clone();
                for (k, p) in list.iter().enumerate().skip(pg.page * PER_PAGE).take(PER_PAGE) {
                    let y = ry + (k - pg.page * PER_PAGE) as f32 * (rh + 2.0 * s);
                    let lit = on.contains(&p.id);
                    wd.ui.bevel(lx, y, lw, rh, s, [0.09, 0.09, 0.12, 0.92], [0.05, 0.05, 0.07, 1.0], [0.3, 0.31, 0.38, 1.0]);
                    let by = if p.author.is_empty() { String::new() } else { format!(" - {}", p.author) };
                    let rank = if lit { format!("{}. ", k + 1) } else { String::new() };
                    wd.ui.text(lx + 6.0 * s, y + 4.0 * s, s, &format!("{rank}{} {}{by}", p.name, p.version), if lit { WHITE } else { GREY });
                    let lines = crate::chatbox::wrap(&p.description, s, lw - 130.0 * s);
                    if let Some(first) = lines.first() {
                        let line = if lines.len() > 1 { format!("{first}...") } else { first.clone() };
                        wd.ui.text(lx + 6.0 * s, y + 15.0 * s, s, &line, GREY);
                    }
                    let mut v = lit;
                    if wd.switch(lx + lw - 36.0 * s, y + 6.5 * s, &mut v) {
                        if v {
                            // Un pack qu'on allume passe en tete : il l'emporte sur les autres.
                            packs.insert(0, p.id.clone());
                        } else {
                            packs.retain(|id| id != &p.id);
                        }
                    }
                    if lit {
                        // Monter ou descendre dans l'ordre des packs allumes.
                        let i = on.iter().position(|id| id == &p.id).unwrap_or(0);
                        let bw2 = 34.0 * s;
                        if i > 0 && wd.button(lx + lw - 118.0 * s, y + 3.5 * s, bw2, bh, "Haut") {
                            packs.swap(i, i - 1);
                        }
                        if i + 1 < on.len() && wd.button(lx + lw - 80.0 * s, y + 3.5 * s, bw2 + 4.0 * s, bh, "Bas") {
                            packs.swap(i, i + 1);
                        }
                    }
                }
                if packs != on {
                    sh.settings.packs = packs;
                }
                let by = ry + PER_PAGE as f32 * (rh + 2.0 * s) + 2.0 * s;
                if pages > 1 {
                    if wd.button(lx, by, 80.0 * s, bh, "Précédent") {
                        pg.page = pg.page.saturating_sub(1);
                    }
                    if wd.button(lx + lw - 80.0 * s, by, 80.0 * s, bh, "Suivant") {
                        pg.page = (pg.page + 1).min(pages - 1);
                    }
                    wd.label(lx, by, lw, bh, &format!("{} / {pages}", pg.page + 1), GREY);
                }
                let ay = if pages > 1 { by + bh + 4.0 * s } else { by };
                let third = ((lw - 4.0 * s) / 3.0).floor();
                if wd.button(lx, ay, third, bh, "Créer") {
                    let (img, models, _, _) = crate::build_raw();
                    pg.create(&img, &models);
                }
                if wd.button(lx + third + 2.0 * s, ay, third, bh, "Ouvrir le dossier") {
                    pg.open_dir();
                }
                if wd.button(lx + 2.0 * (third + 2.0 * s), ay, lw - 2.0 * (third + 2.0 * s), bh, "Recharger") {
                    pg.rescan();
                    pg.note = Some("Packs relus.".into());
                    action = Action::Reload;
                }
                let note = pg.note.clone().unwrap_or_else(|| "Le pack le plus haut l'emporte ; le dossier assets passe encore par-dessus.".into());
                let lines = crate::chatbox::wrap(&note, s, lw);
                for (k, l) in lines.iter().take(2).enumerate() {
                    let col = if pg.note.is_some() { [0.6, 1.0, 0.6, 1.0] } else { GREY };
                    wd.ui.text(((w - Ui::text_width(l, s)) / 2.0).floor(), ay + bh + 5.0 * s + k as f32 * 10.0 * s, s, l, col);
                }
                if wd.button(x, ay + bh + 26.0 * s, bw, bh, "Retour") {
                    sh.packs_page = None;
                }
                return action;
            }
            if let Some(defile) = sh.terre_page.as_mut() {
                if crate::carte::credits(&mut wd, inp, (w, h), y0, defile) {
                    sh.terre_page = None;
                }
                return action;
            }
            if sh.tex_page {
                // Deux onglets : les textures (resolution, variantes, relief, aretes, ombres des coins, aplats, touffes
                // d'herbe, vitres raccordees, packs), puis la lumiere et l'eau (ombres du soleil, halo, rayons, nuages en
                // volume, eau, ambiance des contrees).
                for (k, name) in ["Textures", "Lumière et eau"].iter().enumerate() {
                    let tx = if k == 0 { x1 } else { x2 };
                    let on = sh.tex_tab == k as u8;
                    let label = if on { format!("> {name} <") } else { name.to_string() };
                    if wd.button(tx, row(0.0), cw, bh, &label) {
                        sh.tex_tab = k as u8;
                    }
                }
                let st = &mut sh.settings;
                let pct = |v: f32, zero: &str| if v <= 0.0 { zero.to_string() } else { format!("{:.0} %", v * 100.0) };
                let mut note: Vec<(String, [f32; 4])> = Vec::new();
                if sh.tex_tab == 0 {
                    if wd.button(x1, row(1.0), cw, bh, &format!("Résolution : {}", crate::texres::LEVELS[st.tex_res.min(3) as usize])) {
                        st.tex_res = (st.tex_res + 1) % 4;
                    }
                    wd.toggle(x1, row(2.0), cw, bh, "Variantes des blocs", &mut st.variants);
                    let mut v = st.relief;
                    wd.slider(70, x1, row(3.0), cw, bh, &format!("Relief des blocs : {}", pct(v, "non")), &mut v, &mut sh.drag);
                    st.relief = (v * 20.0).round() / 20.0;
                    let modes = ["simple", "profond", "profond + ombres"];
                    if wd.button(x1, row(4.0), cw, bh, &format!("Relief : {}", modes[st.relief_mode.min(2) as usize])) {
                        st.relief_mode = (st.relief_mode + 1) % 3;
                    }
                    let mut v = st.corner_shadows;
                    wd.slider(71, x2, row(1.0), cw, bh, &format!("Ombres des coins : {}", pct(v, "non")), &mut v, &mut sh.drag);
                    st.corner_shadows = (v * 20.0).round() / 20.0;
                    let mut v = st.light_steps;
                    wd.slider(72, x2, row(2.0), cw, bh, &format!("Aplats de lumière : {}", pct(v, "lumière continue")), &mut v, &mut sh.drag);
                    st.light_steps = (v * 20.0).round() / 20.0;
                    wd.toggle(x2, row(3.0), cw, bh, "Touffes d'herbe", &mut st.tufts);
                    wd.toggle(x2, row(4.0), cw, bh, "Vitres raccordées", &mut st.connected_glass);
                    if wd.button(x2, row(5.0), cw, bh, "Packs de ressources") {
                        sh.packs_page = Some(crate::packs::Page::open());
                    }
                    // Ce que fait la resolution choisie, et s'il faut relancer.
                    let about = match st.tex_res {
                        0 => "16 x 16 : le dessin réduit de moitié, de gros pixels nets.",
                        1 => "32 x 32 : le dessin du jeu, tel quel.",
                        2 => "64 x 64 : herbe, pierre, bois, minerais... redessinés en 64, avec plus de détails ; les autres blocs prennent un liseré de relief.",
                        _ => "128 x 128 : les blocs redessinés en 128, plus fins encore. Environ 800 Mo de mémoire graphique.",
                    };
                    note.push((about.to_string(), GREY));
                    match (st.tex_res == crate::texres::HD, crate::texres::scale() == 2) {
                        (true, false) => note.push(("Relancez le jeu pour passer en 128 x 128 (en attendant : 64 x 64).".into(), [1.0, 0.85, 0.4, 1.0])),
                        (false, true) => note.push(("Relancez le jeu pour libérer la mémoire du 128 x 128.".into(), [1.0, 0.85, 0.4, 1.0])),
                        _ => {}
                    }
                    note.push(("Relief profond : la texture se creuse vue de biais ; avec ses ombres, les bosses ombrent les creux.".into(), GREY));
                } else {
                    let shadows = ["non", "fines", "très fines"];
                    if wd.button(x1, row(1.0), cw, bh, &format!("Ombres du soleil : {}", shadows[st.sun_shadows.min(2) as usize])) {
                        st.sun_shadows = (st.sun_shadows + 1) % 3;
                    }
                    let mut v = st.bloom;
                    wd.slider(74, x1, row(2.0), cw, bh, &format!("Halo des lumières : {}", pct(v, "non")), &mut v, &mut sh.drag);
                    st.bloom = (v * 20.0).round() / 20.0;
                    wd.toggle(x1, row(3.0), cw, bh, "Rayons du soleil", &mut st.god_rays);
                    wd.toggle(x1, row(4.0), cw, bh, "Nuages en volume", &mut st.vol_clouds);
                    let water = ["simple", "vagues et reflets", "profonde"];
                    if wd.button(x2, row(1.0), cw, bh, &format!("Eau : {}", water[st.water.min(2) as usize])) {
                        st.water = (st.water + 1) % 3;
                    }
                    wd.toggle(x2, row(2.0), cw, bh, "Ambiance des contrées", &mut st.grading);
                    wd.toggle(x2, row(3.0), cw, bh, "Anticrénelage (FXAA)", &mut st.fxaa);
                    wd.toggle(x2, row(4.0), cw, bh, "Arêtes lissées (MSAA 4×)", &mut st.msaa);
                    note.push(("Ombres du soleil : les arbres, les maisons et les falaises font de l'ombre, qui tourne avec le soleil.".into(), GREY));
                    note.push(("Halo : la lave, les lanternes et les torches rayonnent. Rayons : le soleil perce les feuillages.".into(), GREY));
                }
                let mut ty = row(6.0) - 4.0 * s;
                let nw = 2.0 * cw + 6.0 * s;
                for (text, col) in note {
                    for l in crate::chatbox::wrap(&text, s, nw) {
                        wd.ui.text(x1, ty, s, &l, col);
                        ty += 10.0 * s;
                    }
                }
                if wd.button(x, ty.max(row(6.0) + 12.0 * s) + 4.0 * s, bw, bh, "Retour") {
                    sh.tex_page = false;
                }
                return action;
            }
            if let Some(pg) = sh.ext_page.as_mut() {
                // Les extensions : ce qui ne change que l'experience du joueur. Celles du jeu et celles du dossier
                // `extensions`, chacune avec son interrupteur ; la bibliotheque d'Epicube Hub dans un second onglet.
                pg.poll();
                let lw = (w - 24.0 * s).min(440.0 * s);
                let lx = ((w - lw) / 2.0).floor();
                let ty = y0 - 8.0 * s;
                let tabs: &[&str] = &["Mes extensions", "Bibliothèque"];
                for (k, name) in tabs.iter().enumerate() {
                    let (tx, tw) = (lx + k as f32 * 112.0 * s, 110.0 * s);
                    let hot = wd.over(tx, ty, tw, bh);
                    let on = pg.tab as usize == k;
                    wd.ui.bevel(tx, ty, tw, bh, s, if on { [0.85, 0.65, 0.16, 1.0] } else if hot { [0.3, 0.3, 0.4, 1.0] } else { [0.14, 0.14, 0.19, 1.0] }, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
                    wd.label(tx, ty, tw, bh, name, WHITE);
                    if hot && wd.click && (!on || pg.settings.is_some()) {
                        pg.settings = None;
                        if k == 1 {
                            pg.show_hub();
                        } else {
                            pg.tab = 0;
                            pg.page = 0;
                        }
                    }
                }
                if let Some(id) = pg.settings.clone() {
                    // Les reglages d'une extension (sa roue) : un curseur ou un interrupteur par reglage.
                    use crate::extensions::{self as ex, Knob};
                    let name = ex::builtins().into_iter().find(|b| b.id == id).map(|b| b.name).or_else(|| pg.installed(&id).map(|i| i.name.clone())).unwrap_or_else(|| id.clone());
                    let mut y = ty + bh + 8.0 * s;
                    let title = format!("Réglages : {name}");
                    wd.ui.text(((w - Ui::text_width(&title, s)) / 2.0).floor(), y, s, &title, [1.0, 0.86, 0.36, 1.0]);
                    y += 14.0 * s;
                    for (k, p) in ex::params(&id).iter().enumerate() {
                        let v = ex::param(&sh.settings, &id, &p.key);
                        match p.kind {
                            Knob::Range { min, max, step, .. } => {
                                let mut t = (v - min) / (max - min);
                                wd.slider(k as u8, lx, y, lw, bh, &format!("{} : {}", p.name, ex::shown(&p.kind, v)), &mut t, &mut pg.drag);
                                let nv = (min + ((t * (max - min)) / step).round() * step).clamp(min, max);
                                if (nv - v).abs() > 1e-4 {
                                    ex::set_param(&mut sh.settings, &id, &p.key, nv);
                                }
                            }
                            Knob::Key { .. } => {
                                // C12 : la touche d'une action de l'extension ; un clic, puis la nouvelle touche.
                                let waiting = pg.key_wait.as_deref() == Some(p.key.as_str());
                                if waiting {
                                    if let Some(key) = inp.pressed.iter().copied().find(|k| crate::controls::bindable(*k)) {
                                        ex::set_param(&mut sh.settings, &id, &p.key, ex::key_index(&format!("{key:?}")));
                                        pg.key_wait = None;
                                    }
                                }
                                wd.ui.bevel(lx, y, lw, bh, s, [0.09, 0.09, 0.12, 0.92], [0.05, 0.05, 0.07, 1.0], [0.3, 0.31, 0.38, 1.0]);
                                wd.ui.text(lx + 6.0 * s, y + 5.0 * s, s, &p.name, WHITE);
                                let kw = 90.0 * s;
                                let kx = lx + lw - kw - 2.0 * s;
                                let hot = wd.over(kx, y + s, kw, bh - 2.0 * s);
                                let fill = if waiting { [0.85, 0.65, 0.16, 1.0] } else if hot { [0.36, 0.37, 0.48, 1.0] } else { [0.2, 0.2, 0.27, 1.0] };
                                wd.ui.rect(kx, y + s, kw, bh - 2.0 * s, fill);
                                let shown = if waiting { "> ? <".to_string() } else { ex::shown(&p.kind, v) };
                                wd.label(kx, y + s, kw, bh - 2.0 * s, &shown, WHITE);
                                if hot && wd.click {
                                    crate::audio::play("clic", 0.6);
                                    pg.key_wait = if waiting { None } else { Some(p.key.clone()) };
                                }
                            }
                            Knob::Flag { .. } => {
                                let row_h = bh;
                                wd.ui.bevel(lx, y, lw, row_h, s, [0.09, 0.09, 0.12, 0.92], [0.05, 0.05, 0.07, 1.0], [0.3, 0.31, 0.38, 1.0]);
                                wd.ui.text(lx + 6.0 * s, y + 5.0 * s, s, &p.name, WHITE);
                                let mut b = v >= 0.5;
                                if wd.switch(lx + lw - 36.0 * s, y + 2.0 * s, &mut b) {
                                    ex::set_param(&mut sh.settings, &id, &p.key, b as u8 as f32);
                                }
                            }
                        }
                        y += bh + 4.0 * s;
                    }
                    y += 6.0 * s;
                    let half = ((lw - 4.0 * s) / 2.0).floor();
                    if wd.button(lx, y, half, bh, "Par défaut") {
                        ex::reset_params(&mut sh.settings, &id);
                    }
                    if wd.button(lx + lw - half, y, half, bh, "Retour") {
                        pg.settings = None;
                        pg.drag = None;
                    }
                    return action;
                }
                const PER_PAGE: usize = 6;
                let rh = 27.0 * s;
                let ry = ty + bh + 6.0 * s;
                // (id, titre, description, interrupteur, bouton a droite de l'interrupteur)
                enum Btn {
                    None,
                    Remove,
                    Install(crate::extensions::Entry),
                    Busy,
                }
                let mut rows: Vec<(String, String, String, Option<bool>, Btn)> = Vec::new();
                if pg.tab == 0 {
                    for b in crate::extensions::builtins() {
                        let on = crate::extensions::on(&sh.settings, &b.id);
                        let tags = crate::extensions::tags(&b);
                        rows.push((b.id, format!("{}  (du jeu){tags}", b.name), b.description, Some(on), Btn::None));
                    }
                    for i in &pg.installed {
                        let by = if i.author.is_empty() { String::new() } else { format!(" - {}", i.author) };
                        let kind = if i.file.is_some() { "" } else { "  (dossier)" };
                        let tags = crate::extensions::tags(i);
                        rows.push((i.id.clone(), format!("{} {}{by}{kind}{tags}", i.name, i.version), i.description.clone(), Some(crate::extensions::on(&sh.settings, &i.id)), if i.file.is_some() { Btn::Remove } else { Btn::None }));
                    }
                } else {
                    let state = match &pg.hub {
                        None => "Chargement de la bibliothèque...".to_string(),
                        Some(Err(e)) => format!("Bibliothèque indisponible : {e}."),
                        Some(Ok(l)) if l.is_empty() => "Aucune extension dans la bibliothèque pour le moment.".to_string(),
                        Some(Ok(_)) => String::new(),
                    };
                    wd.ui.text(((w - Ui::text_width(&state, s)) / 2.0).floor(), ry + 4.0 * s, s, &state, GREY);
                    for e in pg.hub.as_ref().and_then(|l| l.as_ref().ok()).cloned().unwrap_or_default() {
                        let by = if e.author.is_empty() { String::new() } else { format!(" - {}", e.author) };
                        let have = pg.installed(&e.id).map(|i| i.version.clone());
                        let btn = if pg.busy.as_deref() == Some(e.id.as_str()) {
                            Btn::Busy
                        } else if have.as_ref().is_some_and(|v| *v == e.version) {
                            Btn::None
                        } else {
                            Btn::Install(e.clone())
                        };
                        let switch = have.is_some().then(|| crate::extensions::on(&sh.settings, &e.id));
                        rows.push((e.id.clone(), format!("{} {}{by} ({} ko)", e.name, e.version, e.size.div_ceil(1024)), e.description.clone(), switch, btn));
                    }
                }
                let pages = rows.len().div_ceil(PER_PAGE).max(1);
                pg.page = pg.page.min(pages - 1);
                let mut toggled: Option<(String, bool)> = None;
                let (mut remove, mut install, mut settings) = (None, None, None);
                for (k, (id, head, about, switch, btn)) in rows.iter().skip(pg.page * PER_PAGE).take(PER_PAGE).enumerate() {
                    let y = ry + k as f32 * (rh + 2.0 * s);
                    wd.ui.bevel(lx, y, lw, rh, s, [0.09, 0.09, 0.12, 0.92], [0.05, 0.05, 0.07, 1.0], [0.3, 0.31, 0.38, 1.0]);
                    wd.ui.text(lx + 6.0 * s, y + 4.0 * s, s, head, if switch == &Some(false) { GREY } else { WHITE });
                    // La roue des reglages, a gauche de l'interrupteur (pour une extension que l'on a).
                    let cog = if switch.is_some() { 20.0 * s } else { 0.0 };
                    let right = match btn {
                        Btn::None => 40.0 * s,
                        _ => 120.0 * s,
                    } + cog;
                    let lines = crate::chatbox::wrap(about, s, lw - right - 10.0 * s);
                    if let Some(first) = lines.first() {
                        let line = if lines.len() > 1 { format!("{first}...") } else { first.clone() };
                        wd.ui.text(lx + 6.0 * s, y + 15.0 * s, s, &line, GREY);
                    }
                    if let Some(mut v) = *switch {
                        if wd.switch(lx + lw - 36.0 * s, y + 6.5 * s, &mut v) {
                            toggled = Some((id.clone(), v));
                        }
                        if gear(&mut wd, lx + lw - 56.0 * s, y + 5.5 * s, 16.0 * s, "Réglages de l'extension") {
                            settings = Some(id.clone());
                        }
                    }
                    let (bx, bw2) = (lx + lw - 122.0 * s - cog, 80.0 * s);
                    match btn {
                        Btn::Remove => {
                            if wd.button(bx, y + 3.5 * s, bw2, bh, "Supprimer") {
                                remove = Some(id.clone());
                            }
                        }
                        Btn::Install(e) => {
                            let label = if pg.installed(id).is_some() { "Mettre à jour" } else { "Installer" };
                            if wd.button(bx, y + 3.5 * s, bw2, bh, label) {
                                install = Some(e.clone());
                            }
                        }
                        Btn::Busy => wd.label(bx, y + 3.5 * s, bw2, bh, "Installation...", GREY),
                        Btn::None => {}
                    }
                }
                if let Some((id, v)) = toggled {
                    crate::extensions::set(&mut sh.settings, &id, v);
                }
                if settings.is_some() {
                    pg.settings = settings;
                    pg.drag = None;
                }
                if let Some(id) = remove {
                    pg.remove(&id);
                }
                if let Some(e) = install {
                    pg.install(&e);
                }
                let by = ry + PER_PAGE as f32 * (rh + 2.0 * s) + 2.0 * s;
                if pages > 1 {
                    if wd.button(lx, by, 80.0 * s, bh, "Précédent") {
                        pg.page = pg.page.saturating_sub(1);
                    }
                    if wd.button(lx + lw - 80.0 * s, by, 80.0 * s, bh, "Suivant") {
                        pg.page = (pg.page + 1).min(pages - 1);
                    }
                    wd.label(lx, by, lw, bh, &format!("{} / {pages}", pg.page + 1), GREY);
                }
                let ay = if pages > 1 { by + bh + 4.0 * s } else { by };
                {
                    // Creer une extension, ouvrir son dossier, relire ce qui y a change.
                    let third = ((lw - 4.0 * s) / 3.0).floor();
                    if wd.button(lx, ay, third, bh, "Créer") {
                        pg.create();
                    }
                    if wd.button(lx + third + 2.0 * s, ay, third, bh, "Ouvrir le dossier") {
                        pg.open_dir();
                    }
                    if wd.button(lx + 2.0 * (third + 2.0 * s), ay, lw - 2.0 * (third + 2.0 * s), bh, "Recharger") {
                        pg.rescan();
                        pg.note = Some("Extensions relues.".into());
                    }
                }
                if let Some(note) = &pg.note {
                    let lines = crate::chatbox::wrap(note, s, lw);
                    for (k, l) in lines.iter().take(2).enumerate() {
                        wd.ui.text(((w - Ui::text_width(l, s)) / 2.0).floor(), ay + bh + 5.0 * s + k as f32 * 10.0 * s, s, l, [0.6, 1.0, 0.6, 1.0]);
                    }
                }
                if wd.button(x, ay + bh + 26.0 * s, bw, bh, "Retour") {
                    sh.ext_page = None;
                }
                return action;
            }
            if let Some(lib) = sh.library.as_mut() {
                // Page des mods : la bibliotheque d'Epicube Hub et ce qui est installe.
                lib.poll();
                let lw = 420.0 * s;
                let lx = ((w - lw) / 2.0).floor();
                let state = match &lib.list {
                    None => "Chargement de la bibliothèque...".to_string(),
                    Some(Err(e)) => format!("Bibliothèque indisponible : {e}."),
                    Some(Ok(l)) if l.is_empty() && lib.installed.is_empty() => "Aucun mod dans la bibliothèque pour le moment.".to_string(),
                    Some(Ok(_)) => String::new(),
                };
                wd.ui.text(((w - Ui::text_width(&state, s)) / 2.0).floor(), y0 - 12.0 * s, s, &state, GREY);
                // Les mods de la bibliotheque, puis ceux qui ne sont que dans le dossier du joueur.
                let listed: Vec<crate::library::Entry> = lib.list.as_ref().and_then(|l| l.as_ref().ok()).cloned().unwrap_or_default();
                let mut rows: Vec<(String, String, String, Option<crate::library::Entry>)> = listed
                    .iter()
                    .map(|e| {
                        let by = if e.author.is_empty() { String::new() } else { format!(" - {}", e.author) };
                        (e.id.clone(), format!("{} {}{by} ({} ko)", e.name, e.version, e.size.div_ceil(1024)), e.description.clone(), Some(e.clone()))
                    })
                    .collect();
                for i in lib.installed.iter().filter(|i| !listed.iter().any(|e| e.id == i.id)) {
                    rows.push((i.id.clone(), format!("{} {} (hors bibliothèque)", i.name, i.version), i.description.clone(), None));
                }
                const PER_PAGE: usize = 6;
                let pages = rows.len().div_ceil(PER_PAGE).max(1);
                lib.page = lib.page.min(pages - 1);
                let rh = 30.0 * s;
                let mut clicked: Option<(String, Option<crate::library::Entry>, bool)> = None;
                for (k, (id, head, about, entry)) in rows.iter().skip(lib.page * PER_PAGE).take(PER_PAGE).enumerate() {
                    let y = y0 + k as f32 * (rh + 2.0 * s);
                    wd.ui.bevel(lx, y, lw, rh, s, [0.09, 0.09, 0.12, 0.92], [0.05, 0.05, 0.07, 1.0], [0.3, 0.31, 0.38, 1.0]);
                    wd.ui.text(lx + 6.0 * s, y + 5.0 * s, s, head, WHITE);
                    let lines = crate::chatbox::wrap(about, s, lw - 104.0 * s);
                    if let Some(first) = lines.first() {
                        let line = if lines.len() > 1 { format!("{first}...") } else { first.clone() };
                        wd.ui.text(lx + 6.0 * s, y + 17.0 * s, s, &line, GREY);
                    }
                    let have = lib.installed(id).map(|i| i.version.clone());
                    let update = matches!((&have, entry), (Some(v), Some(e)) if *v != e.version);
                    let label = if lib.busy.as_deref() == Some(id.as_str()) {
                        "Installation..."
                    } else if update {
                        "Mettre à jour"
                    } else if have.is_some() && lib.removable(id) {
                        "Supprimer"
                    } else if have.is_some() {
                        "Dossier"
                    } else {
                        "Installer"
                    };
                    if wd.button(lx + lw - 92.0 * s, y + 5.0 * s, 86.0 * s, bh, label) {
                        clicked = Some((id.clone(), entry.clone(), have.is_some() && !update));
                    }
                }
                if let Some((id, entry, installed)) = clicked {
                    match entry {
                        _ if installed => {
                            if lib.removable(&id) {
                                lib.remove(&id);
                            }
                        }
                        Some(e) => lib.install(&e),
                        None => {}
                    }
                }
                let by = y0 + PER_PAGE as f32 * (rh + 2.0 * s) + 2.0 * s;
                if pages > 1 {
                    if wd.button(lx, by, 80.0 * s, bh, "Précédent") {
                        lib.page = lib.page.saturating_sub(1);
                    }
                    if wd.button(lx + lw - 80.0 * s, by, 80.0 * s, bh, "Suivant") {
                        lib.page = (lib.page + 1).min(pages - 1);
                    }
                    wd.label(lx, by, lw, bh, &format!("{} / {pages}", lib.page + 1), GREY);
                }
                if let Some(note) = &lib.note {
                    wd.ui.text(((w - Ui::text_width(note, s)) / 2.0).floor(), by + bh + 5.0 * s, s, note, [0.6, 1.0, 0.6, 1.0]);
                }
                if wd.button(x, by + bh + 18.0 * s, bw, bh, "Retour") {
                    sh.library = None;
                }
                return action;
            }
            let st = &mut sh.settings;
            if sh.sound_page {
                // Page du son, comme celle de Minecraft : le volume general, la musique, les sept categories de
                // bruitages, l'ambiance et les voix, sur deux colonnes.
                let mut rows: Vec<(u8, &str, &mut f32)> = vec![(5, "Volume général", &mut st.vol_master), (6, "Musique", &mut st.vol_music)];
                for (i, v) in st.vol_cats.iter_mut().enumerate() {
                    rows.push((30 + i as u8, crate::audio::CATS[i].2, v));
                }
                rows.push((8, "Ambiance", &mut st.vol_ambience));
                rows.push((10, "Voix des joueurs", &mut st.vol_voice));
                for (k, (id, label, value)) in rows.into_iter().enumerate() {
                    let (cx, cy) = (if k % 2 == 0 { x1 } else { x2 }, row((k / 2) as f32));
                    let mut v = *value;
                    wd.slider(id, cx, cy, cw, bh, &format!("{label} : {:.0} %", v * 100.0), &mut v, &mut sh.drag);
                    *value = (v * 20.0).round() / 20.0;
                }
                wd.toggle(x2, row(5.0), cw, bh, "Sous-titres", &mut st.subtitles);
                let freq = ["ordinaire", "fréquente", "continue"][st.music_freq.min(2) as usize];
                if wd.button(x1, row(6.0), cw, bh, &format!("Musique : {freq}")) {
                    st.music_freq = (st.music_freq + 1) % 3;
                }
                let toast = ["jamais", "au menu de pause", "au menu et en jeu"][st.music_toast.min(2) as usize];
                if wd.button(x2, row(6.0), cw, bh, &format!("Annonce : {toast}")) {
                    st.music_toast = (st.music_toast + 1) % 3;
                }
                // Chat vocal : micro, sensibilite et test.
                let mode = ["coupé", "appuyer sur V pour parler", "se déclenche à la voix", "ouvert en permanence"][st.mic.min(3) as usize];
                if wd.button(x1, row(7.0), cw, bh, &format!("Micro : {mode}")) {
                    // Dans l'ordre : coupe, appuyer pour parler, ouvert en permanence, declenchement a la voix.
                    st.mic = match st.mic {
                        0 => 1,
                        1 => 3,
                        3 => 2,
                        _ => 0,
                    };
                    sh.mic_error = None;
                }
                if st.mic == 2 {
                    let mut v = ((st.mic_gate - 0.002) / 0.098).clamp(0.0, 1.0);
                    wd.slider(11, x2, row(7.0), cw, bh, &format!("Seuil de la voix : {:.0} %", v * 100.0), &mut v, &mut sh.drag);
                    st.mic_gate = 0.002 + v * 0.098;
                }
                if st.mic != 0 {
                    wd.toggle(x1, row(8.0), cw, bh, "S'entendre (test du micro)", &mut sh.mic_echo);
                    // Niveau capte : une barre, verte quand la voix passe.
                    let (bx, by) = (x2, row(8.0) + 4.0 * s);
                    let (level, live) = sh.mic.as_ref().map_or((0.0, false), |m| ((m.level() * 6.0).min(1.0), m.talking()));
                    wd.ui.rect(bx, by, cw, 5.0 * s, [0.05, 0.06, 0.12, 1.0]);
                    wd.ui.rect(bx, by, (cw * level).floor(), 5.0 * s, if live { [0.3, 0.85, 0.4, 1.0] } else { [0.6, 0.62, 0.7, 1.0] });
                    let note = match (&sh.mic_error, &sh.mic) {
                        (Some(e), _) => format!("Micro indisponible : {e}"),
                        (None, Some(m)) => format!("Micro : {}", m.device),
                        _ => "Ouverture du micro...".to_string(),
                    };
                    wd.ui.text(bx, by + 8.0 * s, s, &note, GREY);
                } else {
                    sh.mic_echo = false;
                }
                // G21 : la sortie du son (SoundDevice) : celle du systeme, ou l'une des sorties de la machine.
                let out = if st.sound_device.is_empty() { "par défaut".to_string() } else { st.sound_device.clone() };
                // G104 : l'audio directionnel (Directional Audio), a cote de la sortie.
                wd.toggle(x2, row(9.0), cw, bh, "Audio directionnel", &mut st.directional);
                if wd.button(x1, row(9.0), cw, bh, &format!("Sortie : {out}")) {
                    let mut all = vec![String::new()];
                    all.extend(crate::audio::devices());
                    let at = all.iter().position(|d| *d == st.sound_device).unwrap_or(0);
                    st.sound_device = all[(at + 1) % all.len()].clone();
                }
                if wd.button(x, row(10.0) + 8.0 * s, bw, bh, "Retour") {
                    sh.sound_page = false;
                }
                return action;
            }
            if sh.keys_page && sh.pad_page {
                // Page de la manette, comme Controlify : un bouton par action, que l'on change d'un clic puis d'un
                // bouton de la manette ; et la force des vibrations.
                use crate::pad::{Binds, PAD_COUNT};
                let kw = 78.0 * s;
                let colw = 232.0 * s;
                let cols = [(w / 2.0 - colw - 6.0 * s).floor(), (w / 2.0 + 6.0 * s).floor()];
                let per_col = PAD_COUNT.div_ceil(2);
                let top = y0 - 8.0 * s;
                let step = ((h - top - 44.0 * s - 2.0 * bh) / per_col as f32).clamp(12.0 * s, 19.0 * s).floor();
                let rh = step - 2.0 * s;
                // Le bouton enfonce va a l'action qui l'attend ; au clavier, Suppr la laisse sans bouton.
                if let Some(index) = sh.pad_rebinding {
                    if let Some(b) = sh.pad.caught.take() {
                        st.pad.set(index, Some(b));
                        sh.pad_rebinding = None;
                    } else if inp.pressed.contains(&winit::keyboard::KeyCode::Delete) || inp.backspace > 0 {
                        st.pad.set(index, None);
                        sh.pad_rebinding = None;
                    }
                }
                for index in 0..PAD_COUNT {
                    let (cx, y) = (cols[index / per_col], top + (index % per_col) as f32 * step);
                    wd.ui.rect(cx, y, colw, rh, [0.07, 0.07, 0.1, 0.85]);
                    wd.ui.text(cx + 5.0 * s, (y + (rh - 8.0 * s) / 2.0).floor(), s, Binds::title(index), WHITE);
                    let waiting = sh.pad_rebinding == Some(index);
                    let (kx, hot) = (cx + colw - kw - 2.0 * s, wd.over(cx + colw - kw - 2.0 * s, y + s, kw, rh - 2.0 * s));
                    let fill = match (waiting, hot) {
                        (true, _) => [0.85, 0.65, 0.16, 1.0],
                        (false, true) => [0.36, 0.37, 0.48, 1.0],
                        (false, false) => [0.2, 0.2, 0.27, 1.0],
                    };
                    wd.ui.rect(kx, y + s, kw, rh - 2.0 * s, fill);
                    // Un bouton donne a deux actions est ecrit en rouge.
                    let (text, color) = if waiting {
                        ("> ? <", WHITE)
                    } else if st.pad.clash(index) {
                        (st.pad.shown(index), [1.0, 0.45, 0.45, 1.0])
                    } else {
                        (st.pad.shown(index), WHITE)
                    };
                    wd.label(kx, y + s, kw, rh - 2.0 * s, text, color);
                    if hot && wd.click {
                        crate::audio::play("clic", 0.6);
                        sh.pad_rebinding = if waiting { None } else { Some(index) };
                    }
                }
                let by = top + per_col as f32 * step + 2.0 * s;
                // La force des vibrations (sans effet sur les manettes et les systemes qui ne vibrent pas, comme macOS).
                let mut v = st.vibrations;
                let shown = if v <= 0.0 { "non".to_string() } else { format!("{:.0} %", v * 100.0) };
                wd.slider(90, x, by, bw, bh, &format!("Vibrations : {shown}"), &mut v, &mut sh.drag);
                st.vibrations = (v * 20.0).round() / 20.0;
                let note = if sh.pad_rebinding.is_some() { "Appuyez sur un bouton de la manette (Échap : annuler, Suppr : aucun)" } else { "" };
                wd.ui.text(((w - Ui::text_width(note, s)) / 2.0).floor(), by + bh + 3.0 * s, s, note, GREY);
                let half = (bw / 2.0 - 2.0 * s).floor();
                let by = by + bh + 14.0 * s;
                if wd.button(x, by, half, bh, "Réinitialiser") {
                    st.pad.reset();
                    st.vibrations = 1.0;
                    sh.pad_rebinding = None;
                }
                if wd.button(x + bw - half, by, half, bh, "Retour") {
                    sh.pad_page = false;
                    sh.pad_rebinding = None;
                }
                return action;
            }
            if sh.keys_page {
                // Page des controles : une touche par action, que l'on change d'un clic puis d'une touche ; Ctrl,
                // Maj ou Alt tenus avec elle en font une touche combinee. Vague 6 : une recherche, et les touches des
                // extensions allumees.
                use crate::controls::{self, Controls};
                #[derive(Clone, PartialEq)]
                enum Row {
                    Game(usize),
                    Ext(String, String, String),
                }
                let kw = 92.0 * s;
                let colw = 240.0 * s;
                let cols = [(w / 2.0 - colw - 6.0 * s).floor(), (w / 2.0 + 6.0 * s).floor()];
                let top = y0 + 8.0 * s;
                let waiting_any = sh.rebinding.is_some() || sh.rebinding_ext.is_some();
                // La recherche : le nom de l'action ou sa touche, sans les accents ni les majuscules.
                if !waiting_any {
                    type_into(&mut sh.keys_query, inp, 24, name_char);
                }
                let plain = |t: &str| shared::commands::plain(t);
                let q = plain(&sh.keys_query);
                let ext_rows = crate::extensions::key_rows(&st);
                let ext_shown = |st: &crate::Settings, id: &str, key: &str| crate::extensions::ext_key(st, id, key).map_or_else(|| "aucune".to_string(), controls::place_name);
                let mut rows: Vec<Row> = (0..controls::COUNT).map(Row::Game).collect();
                rows.extend(ext_rows.iter().map(|(id, key, t)| Row::Ext(id.clone(), key.clone(), t.clone())));
                rows.retain(|r| {
                    q.is_empty()
                        || match r {
                            Row::Game(i) => plain(Controls::title(*i)).contains(&q) || plain(&st.controls.shown(*i)).contains(&q),
                            Row::Ext(id, key, t) => plain(t).contains(&q) || plain(&ext_shown(st, id, key)).contains(&q),
                        }
                });
                // La touche enfoncee va a l'action qui l'attend ; un modificateur seul attend d'etre lache.
                if waiting_any {
                    let mods = controls::held_mods(&inp.keys);
                    let chosen = if let Some(key) = inp.pressed.iter().copied().find(|k| controls::bindable(*k) && !controls::is_modifier(*k)) {
                        Some((key, mods))
                    } else if let Some(m) = inp.pressed.iter().copied().find(|k| controls::is_modifier(*k)) {
                        sh.rebind_mod = Some(m);
                        None
                    } else if let Some(m) = sh.rebind_mod.filter(|m| !inp.keys.contains(m)) {
                        Some((m, 0))
                    } else {
                        None
                    };
                    if let Some((key, mods)) = chosen {
                        let label = inp.typed.iter().find(|t| t.0 == key).map(|t| t.1.as_str());
                        if let Some(index) = sh.rebinding {
                            st.controls.set_combo(index, key, mods, label);
                        } else if let Some((id, k)) = sh.rebinding_ext.clone() {
                            crate::extensions::set_ext_key(st, &id, &k, Some(key));
                        }
                        (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
                    }
                }
                // Le champ de recherche.
                let fw = (colw * 2.0 + 12.0 * s).floor();
                let fx = cols[0];
                wd.ui.rect(fx, top - 16.0 * s, fw, 13.0 * s, [0.05, 0.05, 0.08, 0.9]);
                let shown_q = if sh.keys_query.is_empty() { "Rechercher une action ou une touche".to_string() } else { format!("{}_", sh.keys_query) };
                wd.ui.text(fx + 4.0 * s, top - 13.5 * s, s, &shown_q, if sh.keys_query.is_empty() { GREY } else { WHITE });
                // Les rangees : deux colonnes, qui defilent a la molette quand elles ne tiennent pas.
                let step = 17.0 * s;
                let rh = step - 2.0 * s;
                let per_col = (((h - top - 34.0 * s - bh) / step).floor() as usize).max(4);
                let page = per_col * 2;
                let max_scroll = rows.len().saturating_sub(page).div_ceil(2);
                if inp.scroll != 0.0 && !waiting_any {
                    sh.keys_scroll = if inp.scroll > 0.0 { sh.keys_scroll.saturating_sub(1) } else { sh.keys_scroll + 1 };
                }
                sh.keys_scroll = sh.keys_scroll.min(max_scroll);
                let first = sh.keys_scroll * 2;
                // Une touche donnee a deux choses est ecrite en rouge (les extensions comprises).
                let ext_keys: Vec<winit::keyboard::KeyCode> = ext_rows.iter().filter_map(|(id, key, _)| crate::extensions::ext_key(&st, id, key)).collect();
                let game_plain: Vec<winit::keyboard::KeyCode> = (0..controls::COUNT).filter(|i| st.controls.mods_of(*i) == 0).map(|i| st.controls.raw(i)).collect();
                for (n, r) in rows.iter().skip(first).take(page).enumerate() {
                    let (col, line) = (n / per_col, n % per_col);
                    let (cx, y) = (cols[col], top + line as f32 * step);
                    let (title, waiting, text, clash) = match r {
                        Row::Game(i) => {
                            let k = st.controls.raw(*i);
                            let clash = st.controls.clash(*i) || (st.controls.mods_of(*i) == 0 && ext_keys.iter().filter(|e| **e == k).count() > 0);
                            (Controls::title(*i).to_string(), sh.rebinding == Some(*i), st.controls.shown(*i), clash)
                        }
                        Row::Ext(id, key, t) => {
                            let k = crate::extensions::ext_key(&st, id, key);
                            let clash = k.is_some_and(|k| game_plain.contains(&k) || ext_keys.iter().filter(|e| **e == k).count() > 1);
                            (t.clone(), sh.rebinding_ext.as_ref().is_some_and(|(a, b)| a == id && b == key), ext_shown(st, id, key), clash)
                        }
                    };
                    let ext = matches!(r, Row::Ext(..));
                    wd.ui.rect(cx, y, colw, rh, if ext { [0.07, 0.09, 0.08, 0.85] } else { [0.07, 0.07, 0.1, 0.85] });
                    let tmax = colw - kw - 10.0 * s;
                    let mut title: String = title.to_string();
                    while Ui::text_width(&title, s) > tmax && title.chars().count() > 4 {
                        title.pop();
                    }
                    wd.ui.text(cx + 5.0 * s, (y + (rh - 8.0 * s) / 2.0).floor(), s, &title, if ext { [0.75, 0.9, 0.78, 1.0] } else { WHITE });
                    let (kx, hot) = (cx + colw - kw - 2.0 * s, wd.over(cx + colw - kw - 2.0 * s, y + s, kw, rh - 2.0 * s));
                    let fill = match (waiting, hot) {
                        (true, _) => [0.85, 0.65, 0.16, 1.0],
                        (false, true) => [0.36, 0.37, 0.48, 1.0],
                        (false, false) => [0.2, 0.2, 0.27, 1.0],
                    };
                    wd.ui.rect(kx, y + s, kw, rh - 2.0 * s, fill);
                    let (text, color) = if waiting { ("> ? <".to_string(), WHITE) } else if clash { (text, [1.0, 0.45, 0.45, 1.0]) } else { (text, WHITE) };
                    wd.label(kx, y + s, kw, rh - 2.0 * s, &text, color);
                    if hot && wd.click {
                        crate::audio::play("clic", 0.6);
                        sh.rebind_mod = None;
                        match r {
                            Row::Game(i) => {
                                sh.rebinding_ext = None;
                                sh.rebinding = if waiting { None } else { Some(*i) };
                            }
                            Row::Ext(id, key, _) => {
                                sh.rebinding = None;
                                sh.rebinding_ext = if waiting { None } else { Some((id.clone(), key.clone())) };
                            }
                        }
                    }
                }
                let by = top + per_col as f32 * step + 2.0 * s;
                let note = if waiting_any {
                    "Appuyez sur la nouvelle touche (avec Ctrl, Maj ou Alt pour une touche combinée)".to_string()
                } else if rows.is_empty() {
                    "Aucune action ne correspond".to_string()
                } else if max_scroll > 0 {
                    format!("Molette : la suite ({} sur {})", (first + page).min(rows.len()), rows.len())
                } else {
                    String::new()
                };
                wd.ui.text(((w - Ui::text_width(&note, s)) / 2.0).floor(), by, s, &note, GREY);
                // Trois boutons : remettre les touches, la page de la manette, revenir.
                let third = 96.0 * s;
                let bx = ((w - 3.0 * third - 8.0 * s) / 2.0).floor();
                if wd.button(bx, by + 12.0 * s, third, bh, "Réinitialiser") {
                    st.controls.reset();
                    (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
                }
                if wd.button(bx + third + 4.0 * s, by + 12.0 * s, third, bh, "Manette") {
                    sh.pad_page = true;
                    (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
                }
                if wd.button(bx + 2.0 * third + 8.0 * s, by + 12.0 * s, third, bh, "Retour") {
                    sh.keys_page = false;
                    (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
                    sh.keys_query.clear();
                    sh.keys_scroll = 0;
                }
                return action;
            }
            if sh.chat_page {
                // G21 : les options du chat de Minecraft (ChatOptionsScreen), deux colonnes.
                let pct = |v: f32| format!("{:.0} %", v * 100.0);
                let shown = ["montré", "commandes seulement", "caché"][st.chat_shown.min(2) as usize];
                if wd.button(x1, row(0.0), cw, bh, &format!("Chat : {shown}")) {
                    st.chat_shown = (st.chat_shown + 1) % 3;
                }
                wd.toggle(x1, row(1.0), cw, bh, "Couleurs du chat", &mut st.chat_colors);
                wd.toggle(x1, row(2.0), cw, bh, "Liens", &mut st.chat_links);
                wd.toggle(x1, row(3.0), cw, bh, "Confirmer les liens", &mut st.chat_link_prompt);
                let mut v = st.chat_opacity;
                wd.slider(30, x1, row(4.0), cw, bh, &format!("Opacité du chat : {}", pct(v * 0.9 + 0.1)), &mut v, &mut sh.drag);
                st.chat_opacity = (v * 20.0).round() / 20.0;
                let mut v = st.text_bg;
                wd.slider(31, x1, row(5.0), cw, bh, &format!("Fond des lignes : {}", pct(v)), &mut v, &mut sh.drag);
                st.text_bg = (v * 20.0).round() / 20.0;
                wd.toggle(x1, row(6.0), cw, bh, "Masquer les noms correspondants", &mut st.hide_matched);
                wd.toggle(x1, row(7.0), cw, bh, "Seulement le chat signé", &mut st.secure_only);
                wd.toggle(x1, row(8.0), cw, bh, "Brouillon du chat", &mut st.chat_drafts);
                let mut v = st.chat_scale;
                let size = if v <= 0.0 { "non".to_string() } else { pct(v) };
                wd.slider(32, x2, row(0.0), cw, bh, &format!("Taille du texte : {size}"), &mut v, &mut sh.drag);
                st.chat_scale = (v * 20.0).round() / 20.0;
                let mut v = st.chat_width;
                wd.slider(33, x2, row(1.0), cw, bh, &format!("Largeur : {} px", (v * 280.0 + 40.0).floor()), &mut v, &mut sh.drag);
                st.chat_width = v;
                let mut v = st.chat_focused;
                wd.slider(34, x2, row(2.0), cw, bh, &format!("Hauteur (ouvert) : {} px", (v * 160.0 + 20.0).floor()), &mut v, &mut sh.drag);
                st.chat_focused = v;
                let mut v = st.chat_unfocused;
                wd.slider(35, x2, row(3.0), cw, bh, &format!("Hauteur (fermé) : {} px", (v * 160.0 + 20.0).floor()), &mut v, &mut sh.drag);
                st.chat_unfocused = v;
                let mut v = st.chat_spacing;
                wd.slider(36, x2, row(4.0), cw, bh, &format!("Interligne : {}", pct(v)), &mut v, &mut sh.drag);
                st.chat_spacing = (v * 20.0).round() / 20.0;
                let mut v = st.chat_delay / 6.0;
                let delay = if st.chat_delay <= 0.0 { "aucun".to_string() } else { format!("{:.1} s", st.chat_delay) };
                wd.slider(37, x2, row(5.0), cw, bh, &format!("Délai du chat : {delay}"), &mut v, &mut sh.drag);
                st.chat_delay = (v * 60.0).round() / 10.0;
                let narr = crate::narrateur::MODES[st.narrator.min(3) as usize];
                if wd.button(x2, row(6.0), cw, bh, &format!("Narrateur : {narr}")) {
                    st.narrator = (st.narrator + 1) % crate::narrateur::MODES.len() as u8;
                }
                if wd.button(x, row(9.0) + 12.0 * s, bw, bh, "Retour") {
                    sh.chat_page = false;
                }
                return action;
            }
            if sh.access_more {
                // G21 : la suite de l'accessibilite et des commandes de Minecraft : raccourci du narrateur, contraste
                // eleve, flou des menus, lueur des enchantements, decor du titre, logo, phrases, wagonnet, onglet des
                // operateurs, Ctrl + clic, molette.
                let pct = |v: f32| format!("{:.0} %", v * 100.0);
                wd.toggle(x1, row(0.0), cw, bh, "Raccourci du narrateur (Ctrl + B)", &mut st.narrator_hotkey);
                wd.toggle(x1, row(1.0), cw, bh, "Contraste élevé", &mut st.high_contrast);
                let mut v = st.menu_blur as f32 / 10.0;
                wd.slider(40, x1, row(2.0), cw, bh, &format!("Flou des menus : {}", st.menu_blur), &mut v, &mut sh.drag);
                st.menu_blur = (v * 10.0).round() as u8;
                let mut v = st.glint_speed;
                wd.slider(41, x1, row(3.0), cw, bh, &format!("Vitesse de la lueur : {}", pct(v)), &mut v, &mut sh.drag);
                st.glint_speed = (v * 20.0).round() / 20.0;
                let mut v = st.glint_strength;
                wd.slider(42, x1, row(4.0), cw, bh, &format!("Force de la lueur : {}", pct(v)), &mut v, &mut sh.drag);
                st.glint_strength = (v * 20.0).round() / 20.0;
                let mut v = st.panorama_speed;
                wd.slider(43, x1, row(5.0), cw, bh, &format!("Vitesse du décor du titre : {}", pct(v)), &mut v, &mut sh.drag);
                st.panorama_speed = (v * 20.0).round() / 20.0;
                // La molette : de 0,01 a 10, sur une echelle logarithmique.
                let mut v = (st.wheel_sens.max(0.01).log10() + 2.0) / 3.0;
                wd.slider(44, x1, row(6.0), cw, bh, &format!("Sensibilité de la molette : {:.2}", st.wheel_sens), &mut v, &mut sh.drag);
                st.wheel_sens = 10f32.powf((v * 300.0).round() / 100.0 - 2.0);
                wd.toggle(x2, row(0.0), cw, bh, "Logo monochrome", &mut st.mono_logo);
                wd.toggle(x2, row(1.0), cw, bh, "Masquer les phrases du titre", &mut st.hide_splash);
                wd.toggle(x2, row(2.0), cw, bh, "Tourner avec le wagonnet", &mut st.rotate_cart);
                wd.toggle(x2, row(3.0), cw, bh, "Onglet des objets d'opérateur", &mut st.op_tab);
                if cfg!(target_os = "macos") {
                    wd.toggle(x2, row(4.0), cw, bh, "Ctrl + clic = clic droit", &mut st.ctrl_click);
                }
                wd.toggle(x2, row(5.0), cw, bh, "Défilement par crans", &mut st.discrete_scroll);
                // G75 : comme l'option de l'ecran « Langue » de Minecraft.
                wd.toggle(x2, row(6.0), cw, bh, "Police Unicode forcée", &mut st.unicode_font);
                if wd.button(x, row(9.0) + 12.0 * s, bw, bh, "Retour") {
                    sh.access_more = false;
                }
                return action;
            }
            if sh.access_page {
                // Page de l'accessibilite (et des commandes de confort) : deux colonnes de reglages.
                let pct = |v: f32| format!("{:.0} %", v * 100.0);
                let mut v = st.distortion;
                wd.slider(20, x1, row(0.0), cw, bh, &format!("Distorsions : {}", pct(v)), &mut v, &mut sh.drag);
                st.distortion = (v * 20.0).round() / 20.0;
                let mut v = st.fov_effects;
                wd.slider(21, x1, row(1.0), cw, bh, &format!("Effets sur le champ : {}", pct(v)), &mut v, &mut sh.drag);
                st.fov_effects = (v * 20.0).round() / 20.0;
                let mut v = st.damage_tilt;
                wd.slider(22, x1, row(2.0), cw, bh, &format!("Inclinaison au coup : {}", pct(v)), &mut v, &mut sh.drag);
                st.damage_tilt = (v * 20.0).round() / 20.0;
                let mut v = st.darkness_pulse;
                wd.slider(23, x1, row(3.0), cw, bh, &format!("Pulsation de l'obscurité : {}", pct(v)), &mut v, &mut sh.drag);
                st.darkness_pulse = (v * 20.0).round() / 20.0;
                let mut v = st.text_bg;
                wd.slider(24, x1, row(4.0), cw, bh, &format!("Fond des textes : {}", pct(v)), &mut v, &mut sh.drag);
                st.text_bg = (v * 20.0).round() / 20.0;
                wd.toggle(x1, row(5.0), cw, bh, "Masquer l'éclat des éclairs", &mut st.hide_lightning);
                wd.toggle(x2, row(0.0), cw, bh, "Contour du bloc contrasté", &mut st.outline);
                wd.toggle(x2, row(1.0), cw, bh, "Souris inversée (haut-bas)", &mut st.invert_y);
                wd.toggle(x2, row(2.0), cw, bh, "Saut automatique", &mut st.auto_jump);
                wd.toggle(x2, row(3.0), cw, bh, "S'accroupir : bascule", &mut st.toggle_sneak);
                wd.toggle(x2, row(4.0), cw, bh, "Courir : bascule", &mut st.toggle_sprint);
                let ind = ["sous le viseur", "à côté de la barre", "aucun"][st.attack_indicator.min(2) as usize];
                if wd.button(x2, row(5.0), cw, bh, &format!("Indicateur d'attaque : {ind}")) {
                    st.attack_indicator = (st.attack_indicator + 1) % 3;
                }
                // G16 : la fenetre du double appui, la duree des notifications, les bascules d'attaque et d'utilisation,
                // l'inversion de gauche a droite, les infos reduites.
                let mut v = st.sprint_window as f32 / 10.0;
                wd.slider(26, x1, row(6.0), cw, bh, &format!("Double appui pour courir : {} ticks", st.sprint_window), &mut v, &mut sh.drag);
                st.sprint_window = (v * 10.0).round() as u8;
                let mut v = (st.toast_time - 0.5) / 9.5;
                wd.slider(27, x1, row(7.0), cw, bh, &format!("Durée des notifications : {:.1} s", 5.0 * st.toast_time), &mut v, &mut sh.drag);
                st.toast_time = (0.5 + v * 9.5).clamp(0.5, 10.0);
                st.toast_time = (st.toast_time * 10.0).round() / 10.0;
                wd.toggle(x1, row(8.0), cw, bh, "Infos de débogage réduites", &mut st.reduced_info);
                wd.toggle(x2, row(6.0), cw, bh, "Souris inversée (gauche-droite)", &mut st.invert_x);
                wd.toggle(x2, row(7.0), cw, bh, "Attaquer : bascule", &mut st.toggle_attack);
                wd.toggle(x2, row(8.0), cw, bh, "Utiliser : bascule", &mut st.toggle_use);
                let half = (cw / 2.0 - 2.0 * s).floor();
                if wd.button(x1 + cw - half, row(9.0) + 12.0 * s, half, bh, "Retour") {
                    sh.access_page = false;
                }
                if wd.button(x2, row(9.0) + 12.0 * s, half, bh, "Plus d'options") {
                    sh.access_page = false;
                    sh.access_more = true;
                }
                return action;
            }
            if sh.perf_page {
                // Page des performances : resolution, limite d'images, synchro ; G21 : a droite, la qualite (distance
                // de simulation et des entites, ombres, mipmaps, filtrage, fondu des chunks, feuilles, transparence).
                let xm = x1;
                let mut v = (st.sim_distance - 5) as f32 / 27.0;
                wd.slider(45, x2, row(0.0), cw, bh, &format!("Distance de simulation : {} chunks", st.sim_distance), &mut v, &mut sh.drag);
                st.sim_distance = 5 + (v * 27.0).round() as i32;
                let mut v = (st.entity_distance - 0.5) / 4.5;
                wd.slider(46, x2, row(1.0), cw, bh, &format!("Distance des entités : {:.0} %", st.entity_distance * 100.0), &mut v, &mut sh.drag);
                st.entity_distance = 0.5 + (v * 18.0).round() / 4.0;
                wd.toggle(x2, row(2.0), cw, bh, "Ombres des créatures", &mut st.entity_shadows);
                if wd.button(x2, row(3.0), cw, bh, &format!("Niveaux de mipmap : {}", st.mipmaps)) {
                    st.mipmaps = (st.mipmaps + 1) % 5;
                }
                let filt = ["aucun", "RGSS", "anisotrope"][st.filtering.min(2) as usize];
                if wd.button(x2, row(4.0), cw, bh, &format!("Filtrage des textures : {filt}")) {
                    st.filtering = (st.filtering + 1) % 3;
                }
                if st.filtering == 2 && wd.button(x2, row(5.0), cw, bh, &format!("Anisotropie : {}x", 1u32 << st.aniso)) {
                    st.aniso = st.aniso % 3 + 1;
                }
                let mut v = st.chunk_fade / 1.5;
                let fade = if st.chunk_fade <= 0.0 { "aucun".to_string() } else { format!("{:.2} s", st.chunk_fade) };
                wd.slider(47, x2, row(6.0), cw, bh, &format!("Fondu des chunks : {fade}"), &mut v, &mut sh.drag);
                st.chunk_fade = (v * 6.0).round() / 4.0;
                // Comme le « leafCulling » d'Horizon : les faces entre deux feuilles découpées.
                let hl = (cw / 2.0 - 2.0 * s).floor();
                wd.toggle(x2, row(7.0), if st.cutout_leaves { hl } else { cw }, bh, "Feuilles découpées", &mut st.cutout_leaves);
                if st.cutout_leaves {
                    let faces = ["toutes", "cachées", "creux"][st.leaf_faces.min(2) as usize];
                    if wd.button(x2 + cw - hl, row(7.0), hl, bh, &format!("Faces : {faces}")) {
                        st.leaf_faces = (st.leaf_faces + 1) % 3;
                    }
                }
                wd.toggle(x2, row(8.0), cw, bh, "Transparence améliorée", &mut st.improved_transparency);
                // n° 45 : le terrain lointain, au-dela de la distance de vue (0 : sans).
                // Comme Horizon : de 64 chunks au monde entier (4 194 304), chaque cran double la portee.
                const STEPS: f32 = 17.0;
                let mut v = if st.far_view < 64 { 0.0 } else { ((st.far_view as f32 / 64.0).log2() + 1.0) / STEPS };
                let far = match st.far_view {
                    f if f <= st.view => "non".to_string(),
                    f if f as i64 >= crate::lointain::MAX_CHUNKS => "le monde entier".to_string(),
                    f => format!("{f} chunks"),
                };
                wd.slider(48, x2, row(9.0), cw, bh, &format!("Terrain lointain : {far}"), &mut v, &mut sh.drag);
                let step = (v * STEPS).round() as i32;
                st.far_view = if step <= 0 { 0 } else { 64 << (step - 1).min(16) };
                let res = match st.res {
                    0 => "auto".to_string(),
                    1 => "dynamique".to_string(),
                    r => format!("{r} %"),
                };
                if wd.button(xm, row(0.0), cw, bh, &format!("Résolution : {res}")) {
                    st.res = match st.res {
                        0 => 1,
                        1 => 100,
                        100 => 75,
                        75 => 50,
                        _ => 0,
                    };
                }
                let cap = if st.fps_max == 0 { "aucune".to_string() } else { format!("{} i/s", st.fps_max) };
                // n° 76 et 77 de l'audit Horizon : le rythme des images sous une limite, et le mode batterie.
                let hw = (cw / 2.0 - 2.0 * s).floor();
                let pace = if st.precise_pacing { "précis" } else { "efficace" };
                if wd.button(xm + cw - hw, row(1.0), hw, bh, &format!("Rythme : {pace}")) {
                    st.precise_pacing = !st.precise_pacing;
                }
                if wd.button(xm, row(1.0), hw, bh, &format!("Limite : {cap}")) {
                    st.fps_max = match st.fps_max {
                        0 => 30,
                        30 => 60,
                        60 => 120,
                        120 => 144,
                        144 => 240,
                        _ => 0,
                    };
                }
                wd.toggle(xm, row(2.0), hw, bh, "VSync", &mut st.vsync);
                wd.toggle(xm + cw - hw, row(2.0), hw, bh, "Batterie", &mut st.battery);
                let mut v = (st.view - 2) as f32 / 126.0;
                wd.slider(9, xm, row(3.0), cw, bh, &format!("Distance de vue : {} chunks", st.view), &mut v, &mut sh.drag);
                st.view = 2 + (v * 126.0).round() as i32;
                let parts = ["toutes", "réduites", "minimales"][st.particles.min(2) as usize];
                if wd.button(xm, row(4.0), hw, bh, &format!("Particules : {parts}")) {
                    st.particles = (st.particles + 1) % 3;
                }
                // n° 120 : comme le « Parallel Tick » d'Horizon, le tick des creatures sur plusieurs fils.
                let shared = ["non", "auto", "oui"][st.tick_shared.min(2) as usize];
                if wd.button(xm + cw - hw, row(4.0), hw, bh, &format!("Tick partagé : {shared}")) {
                    st.tick_shared = (st.tick_shared + 1) % 3;
                }
                let lines_at = if cfg!(target_os = "macos") {
                    wd.toggle(xm, row(5.0), cw, bh, "Interface basse résolution", &mut st.lowres);
                    6.0
                } else {
                    5.0
                };
                // G16 : la limite d'images quand on ne joue plus (InactivityFpsLimit : reduite, ou absent).
                let idle = if st.idle_afk { "30 puis 10 i/s" } else { "10 i/s si cachée" };
                if wd.button(xm, row(lines_at), cw, bh, &format!("Inactivité : {idle}")) {
                    st.idle_afk = !st.idle_afk;
                }
                // G29 : le lissage de la lumiere et le melange des biomes (remaillent les chunks).
                wd.toggle(xm, row(7.0), cw, bh, "Lissage de la lumière", &mut st.smooth_light);
                let mut v = st.biome_blend as f32 / 7.0;
                let blend = if st.biome_blend == 0 { "non".to_string() } else { format!("{0} x {0}", 2 * st.biome_blend as u32 + 1) };
                wd.slider(61, xm, row(8.0), cw, bh, &format!("Mélange des biomes : {blend}"), &mut v, &mut sh.drag);
                st.biome_blend = (v * 7.0).round() as u8;
                // G33 : le prereglage graphique (rapide, detaille, fabuleux) ; « personnalise » des qu'un reglage s'en ecarte.
                let preset = st.preset();
                if wd.button(xm, row(9.0), cw, bh, &format!("Préréglage graphique : {}", crate::settings::PRESETS[preset as usize])) {
                    st.apply_preset((preset + 1) % 3);
                }
                let lines_at = (lines_at + 1.0).max(10.0);
                if wd.button(x, row(lines_at) + 12.0 * s, bw, bh, "Retour") {
                    sh.perf_page = false;
                }
                return action;
            }
            let half = (cw / 2.0 - 2.0 * s).floor();
            if wd.button(x1, row(4.0), half, bh, "Accessibilité") {
                sh.access_page = true;
            }
            if wd.button(x1 + cw - half, row(4.0), half, bh, "Options du chat") {
                sh.chat_page = true;
            }
            if wd.button(x2, row(6.0) + 12.0 * s, half, bh, "Son") {
                sh.sound_page = true;
            }
            if wd.button(x2 + cw - half, row(6.0) + 12.0 * s, half, bh, "Performances") {
                sh.perf_page = true;
            }

            let mut v = (st.view - 2) as f32 / 126.0;
            wd.slider(1, x1, row(0.0), cw, bh, &format!("Distance de vue : {} chunks", st.view), &mut v, &mut sh.drag);
            st.view = 2 + (v * 126.0).round() as i32;

            let mut v = (st.fov - 30.0) / 80.0;
            wd.slider(2, x1, row(1.0), cw, bh, &format!("Champ de vision : {:.0}", st.fov), &mut v, &mut sh.drag);
            st.fov = (30.0 + v * 80.0).round();

            let mut v = st.sens / 2.0;
            wd.slider(3, x1, row(2.0), cw, bh, &format!("Sensibilité : {:.0} %", st.sens * 100.0), &mut v, &mut sh.drag);
            st.sens = ((v * 2.0) * 20.0).round() / 20.0;

            // La luminosite : de « sombre » a « lumineuse ».
            let mut v = st.brightness;
            let mood = if v <= 0.0 { "sombre".to_string() } else if v >= 1.0 { "lumineuse".to_string() } else { format!("{:.0} %", v * 100.0) };
            wd.slider(25, x2, row(5.0), cw, bh, &format!("Luminosité : {mood}"), &mut v, &mut sh.drag);
            st.brightness = (v * 20.0).round() / 20.0;

            let mut v = st.gui as f32 / 4.0;
            let size = if st.gui == 0 { "auto".to_string() } else { format!("x{}", st.gui) };
            wd.slider(4, x1, row(3.0), cw, bh, &format!("Taille de l'interface : {size}"), &mut v, &mut sh.drag);
            st.gui = (v * 4.0).round() as u32;

            let half_w = (cw / 2.0 - 2.0 * s).floor();
            wd.toggle(x2, row(0.0), cw, bh, "Synchro verticale", &mut st.vsync);
            wd.toggle(x2, row(1.0), half_w, bh, "Plein écran", &mut st.fullscreen);
            // G34 : la definition du plein ecran, parmi celles de l'ecran (VideoSettingsScreen, « Fullscreen
            // Resolution ») ; tout a gauche, l'actuelle.
            {
                let modes = crate::video_modes();
                let n = modes.len() as i32;
                let mut v = if n == 0 { 0.0 } else { (st.fs_mode.clamp(-1, n - 1) + 1) as f32 / n as f32 };
                let name = match modes.get(st.fs_mode.max(0) as usize) {
                    Some(m) if st.fs_mode >= 0 => format!("{}x{}@{}", m[0], m[1], (m[2] + 500) / 1000),
                    _ => "actuelle".to_string(),
                };
                wd.slider(62, x2 + cw - half_w, row(1.0), half_w, bh, &format!("Définition : {name}"), &mut v, &mut sh.drag);
                st.fs_mode = if n == 0 { -1 } else { (v * n as f32).round() as i32 - 1 };
            }
            // G29 : les nuages detailles, rapides (a plat) ou absents, et leur distance.
            let clouds = if !st.clouds { "non" } else if st.cloud_fast { "rapides" } else { "détaillés" };
            if wd.button(x2, row(2.0), half_w, bh, &format!("Nuages : {clouds}")) {
                (st.clouds, st.cloud_fast) = match (st.clouds, st.cloud_fast) {
                    (true, false) => (true, true),
                    (true, true) => (false, false),
                    _ => (true, false),
                };
            }
            let mut v = (st.cloud_dist - 2) as f32 / 126.0;
            wd.slider(60, x2 + cw - half_w, row(2.0), half_w, bh, &format!("Distance : {}", st.cloud_dist), &mut v, &mut sh.drag);
            st.cloud_dist = 2 + (v * 126.0).round() as i32;
            wd.toggle(x2, row(3.0), cw, bh, "Balancement de la caméra", &mut st.bobbing);

            wd.toggle(x2, row(4.0), cw, bh, "Contours à l'encre", &mut st.ink);
            // G29 : la difficulte se regle aussi dans les options, en jeu (OptionsScreen).
            if let Some(g) = sh.game.as_mut() {
                let diff = shared::rules::difficulty_name(g.rules.difficulty);
                if wd.button(x1, row(5.0) + 12.0 * s, cw, bh, &format!("Difficulté : {diff}")) {
                    g.cycle_difficulty();
                }
            }
            if !in_game {
                if let Some(a) = &sh.account {
                    wd.field(x1, row(5.0) + 12.0 * s, cw, bh, "Compte", &a.name, false, false);
                    sh.field = 0;
                } else if wd.field(x1, row(5.0) + 12.0 * s, cw, bh, "Pseudo", &st.name.clone(), sh.field == 2, blink) {
                    sh.field = 2;
                }
                if sh.field == 2 {
                    type_into(&mut st.name, inp, 16, name_char);
                }
            }
            if wd.button(x1, row(6.0) + 12.0 * s, cw, bh, "Contrôles") {
                sh.keys_page = true;
            }
            if wd.button(x1, row(7.0) + 12.0 * s, half, bh, "Skin") {
                sh.skin = Some(crate::skin::Editor::open());
            }
            // Les extensions : ce qui ne change que l'experience du joueur (a ne pas confondre avec les mods).
            if wd.button(x1 + cw - half, row(7.0) + 12.0 * s, half, bh, "Extensions") {
                sh.ext_page = Some(crate::extensions::Page::open());
            }
            if !in_game && wd.button(x2, row(7.0) + 12.0 * s, half, bh, "Mods") {
                sh.library = Some(crate::library::Library::open());
            }
            // G21 : la langue de l'interface.
            let lang = crate::langue::LANGS[(st.lang as usize).min(crate::langue::LANGS.len() - 1)].1;
            if wd.button(x2 + cw - half, row(7.0) + 12.0 * s, half, bh, &format!("Langue : {lang}")) {
                st.lang = (st.lang + 1) % crate::langue::LANGS.len() as u8;
            }
            // Textures et ressources modifiables.
            let ry = row(8.0) + 14.0 * s;
            if wd.button(x1, ry, half, bh, "Textures") {
                sh.tex_page = true;
            }
            if wd.button(x1 + cw - half, ry, half, bh, "Packs") {
                sh.packs_page = Some(crate::packs::Page::open());
            }
            if wd.button(x2, ry, half, bh, "Exporter") {
                action = Action::Export;
            }
            if wd.button(x2 + cw - half, ry, half, bh, "Recharger") {
                action = Action::Reload;
            }
            if let Some(msg) = &sh.status {
                wd.ui.text(x1, ry + bh + 4.0 * s, s, msg, [0.6, 1.0, 0.6, 1.0]);
            }
            if wd.button(x1, ry + bh + 18.0 * s, cw, bh, "Données de la Terre") {
                sh.terre_page = Some(0);
            }
            if wd.button(x2, ry + bh + 18.0 * s, cw, bh, "Retour") {
                sh.field = 0;
                sh.screen = if sh.screen == Screen::PauseSettings { Screen::Pause } else { Screen::Title };
            }
        }
        Screen::Pause => {
            title(&mut wd, "Pause", (h * 0.14).floor(), 3.0 * s);
            // Le morceau qui joue, en bas a gauche (l'annonce de la musique, si on la veut).
            if sh.settings.music_toast >= 1 {
                if let Some((track, _)) = crate::audio::now_playing() {
                    wd.ui.text(6.0 * s, h - 14.0 * s, s, &format!("♪ {track}"), [1.0, 0.92, 0.7, 1.0]);
                }
            }
            let mut y = (h * 0.34).floor();
            let half = ((bw - gap) / 2.0).floor();
            if wd.button(x, y, half, bh, "Reprendre") {
                sh.screen = Screen::Game;
            }
            if wd.button(x + half + gap, y, bw - half - gap, bh, "Encyclopédie") {
                crate::encyclopedie::basculer(sh);
            }
            y += bh + gap;
            if wd.button(x, y, half, bh, "Paramètres") {
                sh.screen = Screen::PauseSettings;
            }
            // C18 : la galerie des captures.
            if wd.button(x + half + gap, y, bw - half - gap, bh, "Captures") {
                sh.galerie = Some(crate::shashin::Galerie::open(Screen::Pause));
                sh.screen = Screen::Captures;
            }
            y += bh + gap;
            // Vague 6 : une relecture n'a ni exploits ni regles : on la quitte, et l'on revient a la liste.
            if sh.game.as_ref().is_some_and(|g| g.relecture.is_some()) {
                if wd.button(x, y, bw, bh, "Quitter la relecture") {
                    action = Action::Leave;
                }
                return action;
            }
            // L'emaki des exploits et le carnet du pelerin (AdvancementsScreen, StatsScreen) : le serveur les envoie a
            // l'ouverture.
            if let Some(g) = sh.game.as_mut() {
                let half = ((bw - gap) / 2.0).floor();
                if wd.button(x, y, half, bh, "Exploits") {
                    g.ask_emaki();
                    sh.screen = Screen::Emaki;
                }
                if wd.button(x + half + gap, y, bw - half - gap, bh, "Statistiques") {
                    g.kiroku = None;
                    g.ask_stats();
                    sh.stats_scroll = 0;
                    sh.screen = Screen::Stats;
                }
                y += bh + gap;
            }
            // Regles de la partie : la difficulte et l'allure du temps se changent ici ; le mode de jeu, si le monde l'autorise.
            let mut drag = sh.drag;
            if let Some(g) = sh.game.as_mut() {
                if wd.button(x, y, bw, bh, &format!("Mode de jeu : {}", shared::rules::mode_name(g.mode))) {
                    g.cycle_mode();
                }
                y += bh + gap;
                let diff = shared::rules::difficulty_name(g.rules.difficulty);
                if wd.button(x, y, bw, bh, &format!("Difficulté : {diff}")) {
                    g.cycle_difficulty();
                }
                y += bh + gap;
                // L'allure du temps : le temps reel, ou plus vite.
                use shared::temps;
                let c = g.echelle_voulue.unwrap_or((g.echelle * 100.0).round() as i32);
                let haut = (temps::CRANS.len() - 1) as f32;
                let mut v = temps::CRANS.iter().position(|k| *k >= c).unwrap_or(temps::CRANS.len() - 1) as f32 / haut;
                let avant = v;
                let mot = if c == temps::REEL { "Temps : ×1, réel".to_string() } else { format!("Temps : {}, jour de {}", temps::ecrire(c), temps::jour_dure(c)) };
                wd.slider(63, x, y, bw, bh, &mot, &mut v, &mut drag);
                if v != avant {
                    g.echelle_voulue = Some(temps::CRANS[(v * haut).round() as usize]);
                }
                g.choisir_l_echelle(drag == Some(63));
                y += bh + gap;
            }
            sh.drag = drag;
            let hosting = sh.party_lines();
            let leave = match (&hosting, sh.is_local()) {
                (Some(_), _) => "Arrêter la partie",
                (None, true) => "Sauvegarder et quitter",
                (None, false) => "Se déconnecter",
            };
            // Vague 6 : la partie s'enregistre : on peut arreter (le fichier est termine aussitot).
            if let Some(g) = sh.game.as_mut().filter(|g| g.rec.is_some()) {
                if wd.button(x, y, bw, bh, "Arrêter l'enregistrement") {
                    g.rec = None;
                }
                y += bh + gap;
            }
            if wd.button(x, y, bw, bh, leave) {
                action = Action::Leave;
            }
            // La partie que l'on heberge : ou en est sa mise en ligne.
            if let Some(lines) = hosting {
                let (px, py, pw) = (8.0 * s, 8.0 * s, 270.0 * s);
                let pw = lines.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max).min(pw) + 12.0 * s;
                wd.ui.rect(px, py, pw, (8.0 + 11.0 * lines.len() as f32) * s, [0.0, 0.0, 0.02, 0.7]);
                for (k, line) in lines.iter().enumerate() {
                    wd.ui.text(px + 6.0 * s, py + 6.0 * s + k as f32 * 11.0 * s, s, line, if k == 0 { [1.0, 0.86, 0.36, 1.0] } else { WHITE });
                }
            }
        }
        Screen::Reglages => {
            let size = (w, h);
            return reglages_page(sh, &mut wd, inp, blink, size, gold);
        }
        Screen::Captures => {
            title(&mut wd, "Captures", (h * 0.04).floor(), 2.0 * s);
            captures_screen(sh, &mut wd, inp, (w, h), (h * 0.04 + 24.0 * s).floor());
        }
        Screen::Stats => {
            title(&mut wd, "Carnet du pèlerin", (h * 0.06).floor(), 2.0 * s);
            let (pw, ty) = ((w * 0.7).clamp(300.0 * s, 520.0 * s).floor(), (h * 0.06 + 24.0 * s).floor());
            let px = ((w - pw) / 2.0).floor();
            let tw = ((pw - 2.0 * gap) / 3.0).floor();
            for (k, name) in ["Général", "Objets", "Créatures"].iter().enumerate() {
                let tx = px + k as f32 * (tw + gap);
                if sh.stats_tab == k as u8 {
                    wd.ui.bevel(tx, ty, tw, bh, s, [0.85, 0.65, 0.16, 1.0], [1.0, 0.89, 0.54, 1.0], [0.3, 0.07, 0.07, 1.0]);
                    wd.label(tx, ty, tw, bh, name, WHITE);
                } else if wd.button(tx, ty, tw, bh, name) {
                    sh.stats_tab = k as u8;
                    sh.stats_scroll = 0;
                }
            }
            let (ly, lh) = (ty + bh + 6.0 * s, 11.0 * s);
            let bottom = h - bh - 14.0 * s;
            wd.ui.rect(px, ly, pw, bottom - ly - 4.0 * s, [0.0, 0.0, 0.02, 0.55]);
            let room = (((bottom - ly - 8.0 * s) / lh).floor() as usize).max(2);
            let stats = sh.game.as_ref().and_then(|g| g.kiroku.clone());
            match stats {
                None => wd.label(px, ly, pw, 30.0 * s, "Le carnet arrive...", [0.8, 0.8, 0.85, 1.0]),
                Some(st) => {
                    use shared::kiroku as k;
                    // Chaque ligne : un nom, puis ses colonnes, alignees a droite.
                    let (rows, heads): (Vec<(String, Vec<String>)>, Vec<&str>) = match sh.stats_tab {
                        0 => (k::CUSTOM.iter().map(|(id, _, label, unit)| (label.to_string(), vec![k::format(*unit, st.get(*id))])).collect(), vec![]),
                        1 => {
                            let mut v: Vec<_> = st.items.iter().map(|(id, c)| (shared::items::name(*id), c.iter().map(|n| if *n == 0 { "-".into() } else { n.to_string() }).collect())).collect();
                            v.sort_by(|a: &(String, Vec<String>), b| a.0.cmp(&b.0));
                            (v, k::ITEM_COLUMNS.to_vec())
                        }
                        _ => {
                            let mut v: Vec<_> = st.mobs.iter().map(|(id, c)| (bare(&shared::mobs::label(*id)), vec![c[0].to_string(), c[1].to_string()])).collect();
                            v.sort_by(|a: &(String, Vec<String>), b| a.0.cmp(&b.0));
                            (v, vec!["Tuées", "Nous ont tués"])
                        }
                    };
                    let shown = room - (!heads.is_empty()) as usize;
                    let most = rows.len().saturating_sub(shown);
                    if wd.over(px, ly, pw, bottom - ly) && inp.scroll != 0.0 {
                        sh.stats_scroll = (sh.stats_scroll as i32 - inp.scroll.signum() as i32 * 2).clamp(0, most as i32) as usize;
                    }
                    sh.stats_scroll = sh.stats_scroll.min(most);
                    let cols = heads.len().max(1);
                    let cw = if heads.is_empty() { 90.0 * s } else { ((pw * 0.7) / cols as f32).floor() };
                    let col_x = |i: usize| px + pw - 6.0 * s - (cols - i) as f32 * cw;
                    let mut y = ly + 4.0 * s;
                    if !heads.is_empty() {
                        for (i, hname) in heads.iter().enumerate() {
                            let t = Ui::text_width(hname, s);
                            wd.ui.text((col_x(i) + cw - t).floor(), y, s, hname, [1.0, 0.86, 0.36, 1.0]);
                        }
                        y += lh;
                    }
                    if rows.is_empty() {
                        wd.ui.text(px + 6.0 * s, y, s, "Rien encore.", [0.7, 0.7, 0.75, 1.0]);
                    }
                    for (n, (name, vals)) in rows.iter().enumerate().skip(sh.stats_scroll).take(shown) {
                        if n % 2 == 1 {
                            wd.ui.rect(px + 2.0 * s, y - 1.5 * s, pw - 4.0 * s, lh, [1.0, 1.0, 1.0, 0.04]);
                        }
                        wd.ui.text(px + 6.0 * s, y, s, name, WHITE);
                        for (i, v) in vals.iter().enumerate() {
                            let t = Ui::text_width(v, s);
                            wd.ui.text((col_x(i) + cw - t).floor(), y, s, v, [0.85, 0.9, 1.0, 1.0]);
                        }
                        y += lh;
                    }
                    if most > 0 {
                        let track = bottom - ly - 8.0 * s;
                        let knob = (track * shown as f32 / rows.len() as f32).max(6.0 * s);
                        wd.ui.rect(px + pw - 3.0 * s, ly + 4.0 * s + (track - knob) * sh.stats_scroll as f32 / most as f32, 2.0 * s, knob, [0.85, 0.65, 0.16, 1.0]);
                    }
                }
            }
            if wd.button(x, bottom, bw, bh, "Retour") {
                sh.screen = Screen::Pause;
            }
        }
        Screen::Emaki => {
            title(&mut wd, "Emaki des exploits", (h * 0.05).floor(), 2.0 * s);
            emaki_screen(&mut wd, sh, inp, (h * 0.05 + 22.0 * s).floor(), bh);
            if wd.button(x, h - bh - 8.0 * s, bw, bh, "Retour") {
                sh.screen = Screen::Game;
            }
        }
        Screen::Relectures => {
            title(&mut wd, "Relectures", (h * 0.04).floor(), 3.0 * s);
            return relectures_page(sh, &mut wd, inp, blink, (w, h));
        }
        Screen::Carte => {
            title(&mut wd, "Carte du monde", (h * 0.03).floor(), 2.0 * s);
            crate::carte::dessiner(sh, &mut wd, inp, (w, h), (h * 0.03 + 20.0 * s).floor());
        }
        Screen::Encyclopedie => {
            title(&mut wd, "Encyclopédie", (h * 0.02).floor(), 2.0 * s);
            crate::encyclopedie::dessiner(sh, &mut wd, inp, (w, h), (h * 0.02 + 19.0 * s).floor());
        }
        Screen::Game => {}
    }
    if let Some(err) = &sh.error {
        // Un motif long tient sur plusieurs lignes, la derniere au meme endroit qu'une ligne seule.
        let lines = crate::chatbox::wrap(err, s, w - 40.0 * s);
        let tw = lines.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max);
        let top = h - 30.0 * s - 11.0 * s * (lines.len() as f32 - 1.0);
        wd.ui.rect((w - tw) / 2.0 - 4.0 * s, top, tw + 8.0 * s, 3.0 * s + 11.0 * s * lines.len() as f32, [0.4, 0.0, 0.0, 0.85]);
        for (k, line) in lines.iter().enumerate() {
            wd.ui.text((w - Ui::text_width(line, s)) / 2.0, top + 3.0 * s + 11.0 * s * k as f32, s, line, WHITE);
        }
    }
    action
}

/// Un texte raccourci (« ... ») pour tenir dans `width`.
fn clip(text: &str, width: f32, s: f32) -> String {
    if Ui::text_width(text, s) <= width {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && Ui::text_width(&format!("{out}..."), s) > width {
        out.pop();
    }
    format!("{out}...")
}

/// C18 : la galerie des captures (Screenshot Viewer). Les vignettes de la page, quatre sur trois, de la plus
/// recente a la plus ancienne ; un clic en ouvre une en grand, avec son nom, sa taille, son poids et sa date, et de
/// quoi l'ouvrir, ouvrir le dossier, la supprimer (apres confirmation) ou passer a la voisine. En haut, la taille
/// des prochaines captures F2 (Fabrishot) et l'interface qu'on y laisse ou non.
fn captures_screen(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), top: f32) {
    use crate::shashin::{self as sn, State};
    use winit::keyboard::KeyCode;
    let s = wd.s;
    let (bh, gap) = (20.0 * s, 4.0 * s);
    let Some(g) = sh.galerie.as_mut() else {
        sh.screen = Screen::Title;
        return;
    };
    g.refresh(false);
    g.poll();
    let pw = (w - 24.0 * s).min(560.0 * s).floor();
    let px = ((w - pw) / 2.0).floor();
    let bottom = h - bh - 8.0 * s;
    let back = |wd: &mut W| wd.button(((w - 200.0 * s) / 2.0).floor(), bottom, 200.0 * s, bh, "Retour");
    // Ouvre le dossier avec le systeme (cree s'il n'existe pas).
    fn open_dir() -> bool {
        let _ = std::fs::create_dir_all(crate::shashin::DIR);
        crate::plat::open_path(crate::shashin::DIR)
    }

    if let Some(index) = g.open {
        // L'image en grand.
        if !g.confirm {
            if inp.pressed.contains(&KeyCode::ArrowLeft) {
                g.step(-1);
            } else if inp.pressed.contains(&KeyCode::ArrowRight) {
                g.step(1);
            } else if inp.pressed.contains(&KeyCode::Delete) {
                g.confirm = true;
            }
        }
        let Some(e) = g.items.get(index).cloned() else {
            g.open = None;
            return;
        };
        let nav = bottom - bh - gap;
        let info = nav - 26.0 * s;
        let (ax, ay, aw, ah) = (12.0 * s, top, w - 24.0 * s, info - top - 4.0 * s);
        wd.ui.rect(ax, ay, aw, ah, [0.0, 0.0, 0.02, 0.55]);
        let full = match g.view((aw.max(1.0) as u32, ah.max(1.0) as u32)) {
            State::Ready(img) => {
                let (dw, dh) = (img.size.0 as f32, img.size.1 as f32);
                wd.ui.photo((ax + (aw - dw) / 2.0).floor(), (ay + (ah - dh) / 2.0).floor(), dw, dh, img.uv);
                Some(img.full)
            }
            State::Loading => {
                wd.label(ax, ay, aw, ah, "Chargement...", GREY);
                None
            }
            State::Broken => {
                wd.label(ax, ay, aw, ah, "Image illisible.", [1.0, 0.5, 0.45, 1.0]);
                None
            }
        };
        // Son nom, puis sa taille, son poids, sa date et sa place dans la galerie.
        let name = clip(&e.name, aw, s);
        wd.ui.text(((w - Ui::text_width(&name, s)) / 2.0).floor(), info, s, &name, WHITE);
        let dims = full.map_or(String::new(), |(fw, fh)| format!("{fw} x {fh} pixels - "));
        let line = format!("{dims}{} - {} - {} / {}", sn::weight(e.bytes), sn::date(e.secs), index + 1, g.items.len());
        let line = clip(&line, aw, s);
        wd.ui.text(((w - Ui::text_width(&line, s)) / 2.0).floor(), info + 12.0 * s, s, &line, GREY);
        // Precedente, ouvrir, le dossier, supprimer, suivante.
        let bw = ((pw - 4.0 * gap) / 5.0).floor();
        let labels = ["< Précédente", "Ouvrir", "Dossier", "Supprimer", "Suivante >"];
        for (k, label) in labels.iter().enumerate() {
            if !wd.button(px + k as f32 * (bw + gap), nav, bw, bh, label) || g.confirm {
                continue;
            }
            g.note = None;
            match k {
                0 => g.step(-1),
                1 => {
                    if !crate::plat::open_path(&format!("{}/{}", sn::DIR, e.name)) {
                        g.note = Some("Impossible d'ouvrir la capture.".into());
                    }
                }
                2 => {
                    if !open_dir() {
                        g.note = Some("Impossible d'ouvrir le dossier.".into());
                    }
                }
                3 => g.confirm = true,
                _ => g.step(1),
            }
        }
        if g.confirm {
            // La confirmation, par-dessus : la suppression est definitive.
            wd.ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.02, 0.6]);
            let (cw, ch) = (pw.min(320.0 * s), 70.0 * s);
            let (cx, cy) = (((w - cw) / 2.0).floor(), ((h - ch) / 2.0).floor());
            wd.ui.bevel(cx, cy, cw, ch, s, [0.09, 0.09, 0.12, 0.97], [0.3, 0.31, 0.38, 1.0], [0.04, 0.04, 0.06, 1.0]);
            let ask = clip(&format!("Supprimer {} ?", e.name), cw - 12.0 * s, s);
            wd.ui.text(((w - Ui::text_width(&ask, s)) / 2.0).floor(), cy + 8.0 * s, s, &ask, WHITE);
            let warn = "Elle ne pourra pas être récupérée.";
            wd.ui.text(((w - Ui::text_width(warn, s)) / 2.0).floor(), cy + 20.0 * s, s, warn, [1.0, 0.6, 0.5, 1.0]);
            let half = ((cw - 3.0 * gap) / 2.0).floor();
            if wd.button(cx + gap, cy + ch - bh - gap, half, bh, "Supprimer") {
                g.delete_current();
            }
            if wd.button(cx + cw - gap - half, cy + ch - bh - gap, half, bh, "Annuler") {
                g.confirm = false;
            }
        } else if back(wd) {
            g.open = None;
        }
        if let Some(note) = &g.note {
            wd.ui.text(12.0 * s, bottom + 6.0 * s, s, note, [0.6, 1.0, 0.6, 1.0]);
        }
        return;
    }

    // Les reglages des captures F2, puis le dossier.
    let st = &mut sh.settings;
    let third = ((pw - 2.0 * gap) / 3.0).floor();
    let size = sn::SIZES[(st.shot_size as usize).min(sn::SIZES.len() - 1)];
    if wd.button(px, top, third, bh, &format!("Taille des captures : {size}")) {
        st.shot_size = (st.shot_size + 1) % sn::SIZES.len() as u8;
    }
    let mut bare = st.shot_bare;
    wd.toggle(px + third + gap, top, third, bh, "Capture sans interface", &mut bare);
    st.shot_bare = bare;
    if wd.button(px + pw - third, top, pw - 2.0 * (third + gap), bh, "Ouvrir le dossier") && !open_dir() {
        g.note = Some("Impossible d'ouvrir le dossier.".into());
    }
    // La taille de la prochaine capture, telle que la carte la permet.
    let shot = sn::shot_size((w as u32, h as u32), st.shot_size, sh.shot_limits.0, sh.shot_limits.1);
    let key = st.controls.shown_for(crate::controls::Act::Screenshot);
    let hint = format!("{key} : capture de {} x {} pixels{}", shot.0, shot.1, if st.shot_bare { ", sans l'interface" } else { "" });
    wd.ui.text(((w - Ui::text_width(&hint, s)) / 2.0).floor(), top + bh + 5.0 * s, s, &hint, GREY);

    // Les vignettes de la page : la grille tient entre les reglages et les boutons du bas.
    let (gy, gb) = (top + bh + 20.0 * s, bottom - bh - 2.0 * gap);
    let label_h = 11.0 * s;
    let cols = sn::COLS as f32;
    let rows = sn::ROWS as f32;
    let mut tw = ((pw - (cols - 1.0) * gap) / cols).floor();
    let mut th = (tw * 9.0 / 16.0).floor();
    let room = gb - gy - (rows - 1.0) * gap - rows * label_h;
    if th * rows > room {
        th = (room / rows).floor().max(9.0);
        tw = (th * 16.0 / 9.0).floor();
    }
    let gw = cols * tw + (cols - 1.0) * gap;
    let gx = ((w - gw) / 2.0).floor();
    let gh = rows * (th + label_h) + (rows - 1.0) * gap;
    wd.ui.rect(gx - 4.0 * s, gy - 4.0 * s, gw + 8.0 * s, gh + 6.0 * s, [0.0, 0.0, 0.02, 0.55]);
    if g.items.is_empty() {
        let msg = format!("Aucune capture pour l'instant : {key} en prend une.");
        wd.ui.text(((w - Ui::text_width(&msg, s)) / 2.0).floor(), gy + 30.0 * s, s, &msg, GREY);
    }
    if wd.over(gx, gy, gw, gh) && inp.scroll != 0.0 {
        let page = if inp.scroll > 0.0 { g.page.saturating_sub(1) } else { g.page + 1 };
        g.set_page(page);
    }
    let range = sn::page_range(g.page, g.items.len());
    for (slot, index) in range.enumerate() {
        let (c, r) = ((slot % sn::COLS) as f32, (slot / sn::COLS) as f32);
        let (x, y) = (gx + c * (tw + gap), gy + r * (th + label_h + gap));
        let hot = wd.over(x, y, tw, th + label_h);
        let edge = if hot { [0.85, 0.65, 0.16, 1.0] } else { [0.3, 0.31, 0.38, 1.0] };
        wd.ui.bevel(x, y, tw, th, s, [0.04, 0.04, 0.06, 0.95], edge, edge);
        let (iw, ih) = (tw - 2.0 * s, th - 2.0 * s);
        match g.thumb(slot, (iw.max(1.0) as u32, ih.max(1.0) as u32)) {
            State::Ready(img) => {
                let (dw, dh) = (img.size.0 as f32, img.size.1 as f32);
                wd.ui.photo((x + (tw - dw) / 2.0).floor(), (y + (th - dh) / 2.0).floor(), dw, dh, img.uv);
            }
            State::Loading => wd.label(x, y, tw, th, "...", GREY),
            State::Broken => wd.label(x, y, tw, th, "?", [1.0, 0.5, 0.45, 1.0]),
        }
        // Le nom, sans l'extension : la date et l'heure de la capture.
        let e = &g.items[index];
        let stem = e.name.strip_suffix(".png").or_else(|| e.name.strip_suffix(".PNG")).unwrap_or(&e.name);
        let name = clip(stem, tw, s);
        wd.ui.text((x + (tw - Ui::text_width(&name, s)) / 2.0).floor(), y + th + 2.0 * s, s, &name, if hot { WHITE } else { GREY });
        if hot && wd.click {
            crate::audio::play("clic", 0.6);
            g.note = None;
            g.show(index);
        }
    }
    // Les pages.
    let nav = bottom - bh - gap;
    let n = g.items.len();
    if g.pages() > 1 {
        if wd.button(px, nav, 90.0 * s, bh, "Précédente") {
            g.set_page(g.page.saturating_sub(1));
        }
        if wd.button(px + pw - 90.0 * s, nav, 90.0 * s, bh, "Suivante") {
            g.set_page(g.page + 1);
        }
    }
    let count = format!("Page {} / {} - {n} capture{}", g.page + 1, g.pages(), if n > 1 { "s" } else { "" });
    wd.ui.text(((w - Ui::text_width(&count, s)) / 2.0).floor(), nav + 6.0 * s, s, &count, GREY);
    if let Some(note) = &g.note {
        wd.ui.text(12.0 * s, bottom + 6.0 * s, s, note, [0.6, 1.0, 0.6, 1.0]);
    }
    let to = g.back;
    if back(wd) {
        sh.screen = to;
    }
}

/// La place de chaque exploit d'un rouleau : (colonne, rangee), l'arbre couche de gauche a droite ; un parent
/// se tient a la hauteur de son premier enfant (comme l'arbre des progres de Minecraft).
fn emaki_layout(tab: u8) -> Vec<(&'static shared::emaki::Exploit, f32, f32)> {
    use shared::emaki as em;
    let list: Vec<&'static em::Exploit> = em::ALL.iter().filter(|e| e.tab == tab).collect();
    let mut out = Vec::new();
    let mut row = 0.0;
    fn walk(e: &'static em::Exploit, depth: f32, list: &[&'static em::Exploit], row: &mut f32, out: &mut Vec<(&'static em::Exploit, f32, f32)>) {
        let kids: Vec<&'static em::Exploit> = list.iter().copied().filter(|k| k.parent == Some(e.key)).collect();
        let here = *row;
        out.push((e, depth, here));
        if kids.is_empty() {
            *row += 1.0;
        }
        for k in kids {
            walk(k, depth + 1.0, list, row, out);
        }
    }
    for root in list.iter().copied().filter(|e| e.parent.is_none()) {
        walk(root, 0.0, &list, &mut row, &mut out);
    }
    out
}

/// L'ecran de l'emaki : les onglets des rouleaux ouverts, l'arbre (qu'on fait glisser a la souris), et la bulle de
/// l'exploit survole.
fn emaki_screen(wd: &mut W, sh: &mut Shell, inp: &Input, top: f32, bh: f32) {
    use shared::emaki::{self as em, Frame};
    let (w, h, s) = (wd.ui.w, wd.ui.h, wd.s);
    let (pw, ph) = ((w * 0.8).clamp(320.0 * s, 560.0 * s).floor(), (h - top - bh * 2.0 - 30.0 * s).max(120.0 * s).floor());
    let (px, py) = (((w - pw) / 2.0).floor(), top + bh + 6.0 * s);
    let Some(prog) = sh.game.as_ref().and_then(|g| g.emaki.clone()) else {
        wd.label(px, py, pw, 30.0 * s, "Le rouleau se déroule...", [0.8, 0.8, 0.85, 1.0]);
        return;
    };
    // Les rouleaux dont la racine est tombee.
    let open: Vec<u8> = (0..5u8).filter(|t| em::ALL.iter().any(|e| e.tab == *t && e.parent.is_none() && prog.has(e.key))).collect();
    if open.is_empty() {
        wd.ui.rect(px, py, pw, ph, [0.06, 0.05, 0.09, 0.92]);
        wd.label(px, py, pw, ph, "Rien encore : tout commence avec un établi.", [0.8, 0.8, 0.85, 1.0]);
        return;
    }
    if !open.contains(&sh.emaki_tab) {
        sh.emaki_tab = open[0];
        sh.emaki_pan = (0.0, 0.0);
    }
    // Les onglets : l'objet de la racine et le nom du rouleau.
    let tw = ((pw - 4.0 * s * 4.0) / 5.0).floor();
    for (k, t) in open.iter().enumerate() {
        let tx = px + k as f32 * (tw + 4.0 * s);
        let root = em::ALL.iter().find(|e| e.tab == *t && e.parent.is_none());
        let on = sh.emaki_tab == *t;
        let hot = wd.over(tx, top, tw, bh);
        let (fill, light) = if on || hot { ([0.85, 0.65, 0.16, 1.0], [1.0, 0.89, 0.54, 1.0]) } else { ([0.72, 0.2, 0.165, 1.0], [0.91, 0.42, 0.29, 1.0]) };
        wd.ui.bevel(tx, top, tw, bh, s, fill, light, [0.3, 0.07, 0.07, 1.0]);
        if let Some(r) = root {
            wd.ui.icon(tx + 3.0 * s, top + (bh - 14.0 * s) / 2.0, 14.0 * s, r.icon, WHITE);
        }
        let name = em::TABS[*t as usize];
        wd.ui.text(tx + 20.0 * s, top + (bh - 8.0 * s) / 2.0, s, name, WHITE);
        if hot && wd.click && !on {
            sh.emaki_tab = *t;
            sh.emaki_pan = (0.0, 0.0);
            crate::audio::play("clic", 0.6);
        }
    }
    // Le fond du rouleau : papier sombre et vagues seigaiha a peine visibles.
    wd.ui.bevel(px - 2.0 * s, py - 2.0 * s, pw + 4.0 * s, ph + 4.0 * s, 2.0 * s, [0.07, 0.06, 0.1, 0.96], [0.55, 0.42, 0.2, 1.0], [0.25, 0.16, 0.08, 1.0]);
    let size = 32.0 * s;
    let (nx, ny) = ((pw / size).floor() as i32, (ph / size).floor() as i32);
    for j in 0..ny {
        for i in 0..nx {
            wd.ui.tile(px + i as f32 * size, py + j as f32 * size, size, t::SEIGAIHA, 1.0, [1.0, 1.0, 1.0, 0.05]);
        }
    }
    let nodes = emaki_layout(sh.emaki_tab);
    let (colw, rowh, box_) = (34.0 * s, 27.0 * s, 22.0 * s);
    let (cols, rows) = nodes.iter().fold((0.0f32, 0.0f32), |a, n| (a.0.max(n.1), a.1.max(n.2)));
    let (cw, ch) = ((cols + 1.0) * colw + 16.0 * s, (rows + 1.0) * rowh + 16.0 * s);
    // On fait glisser le rouleau en tenant le clic.
    if inp.lmb && (wd.over(px, py, pw, ph) || sh.emaki_drag.is_some()) {
        if let Some((mx, my)) = sh.emaki_drag {
            sh.emaki_pan.0 += inp.mouse.0 - mx;
            sh.emaki_pan.1 += inp.mouse.1 - my;
        }
        sh.emaki_drag = Some(inp.mouse);
    } else {
        sh.emaki_drag = None;
    }
    sh.emaki_pan.0 = sh.emaki_pan.0.clamp(-(cw - pw).max(0.0), 0.0);
    sh.emaki_pan.1 = sh.emaki_pan.1.clamp(-(ch - ph).max(0.0), 0.0);
    let at = |col: f32, row: f32| (px + 8.0 * s + col * colw + box_ / 2.0 + sh.emaki_pan.0, py + 8.0 * s + row * rowh + box_ / 2.0 + sh.emaki_pan.1);
    let shown = |e: &em::Exploit| prog.has(e.key) || (!e.hidden && e.parent.is_none_or(|p| prog.has(p)));
    // Un trait coupe au bord du rouleau.
    let clip = |ui: &mut crate::ui::Ui, x: f32, y: f32, w0: f32, h0: f32, c: [f32; 4]| {
        let (x0, y0, x1, y1) = (x.max(px), y.max(py), (x + w0).min(px + pw), (y + h0).min(py + ph));
        if x1 > x0 && y1 > y0 {
            ui.rect(x0, y0, x1 - x0, y1 - y0, c);
        }
    };
    // Les liens, en coude, d'abord : sombres sous clairs.
    for (e, col, row) in &nodes {
        let Some(p) = e.parent.and_then(|k| nodes.iter().find(|n| n.0.key == k)) else { continue };
        if !shown(e) || !shown(p.0) {
            continue;
        }
        let (a, b) = (at(p.1, p.2), at(*col, *row));
        let mid = a.0 + colw / 2.0;
        let c = if prog.has(e.key) { [0.95, 0.85, 0.6, 1.0] } else { [0.45, 0.43, 0.52, 1.0] };
        let t = 2.0 * s;
        clip(wd.ui, a.0, a.1 - t / 2.0, mid - a.0, t, c);
        clip(wd.ui, mid - t / 2.0, a.1.min(b.1) - t / 2.0, t, (b.1 - a.1).abs() + t, c);
        clip(wd.ui, mid, b.1 - t / 2.0, b.0 - mid, t, c);
    }
    // Les cadres : carre (ouvrage), arrondi (but), a pointes (epreuve) ; dores une fois tombes.
    let mut hover = None;
    for (e, col, row) in &nodes {
        if !shown(e) {
            continue;
        }
        let (cx, cy) = at(*col, *row);
        let (x0, y0) = ((cx - box_ / 2.0).floor(), (cy - box_ / 2.0).floor());
        if x0 < px || y0 < py || x0 + box_ > px + pw || y0 + box_ > py + ph {
            continue;
        }
        let done = prog.has(e.key);
        let (fill, light, dark) = if done {
            ([0.85, 0.62, 0.16, 1.0], [1.0, 0.88, 0.5, 1.0], [0.45, 0.25, 0.05, 1.0])
        } else {
            ([0.3, 0.29, 0.38, 1.0], [0.5, 0.49, 0.6, 1.0], [0.12, 0.11, 0.17, 1.0])
        };
        match e.frame {
            Frame::Task => wd.ui.bevel(x0, y0, box_, box_, s, fill, light, dark),
            Frame::Goal => {
                // Les coins arrondis : deux bandes croisees.
                wd.ui.rect(x0 + 3.0 * s, y0, box_ - 6.0 * s, box_, dark);
                wd.ui.rect(x0, y0 + 3.0 * s, box_, box_ - 6.0 * s, dark);
                wd.ui.rect(x0 + 3.0 * s, y0 + s, box_ - 6.0 * s, box_ - 2.0 * s, fill);
                wd.ui.rect(x0 + s, y0 + 3.0 * s, box_ - 2.0 * s, box_ - 6.0 * s, fill);
                wd.ui.rect(x0 + 3.0 * s, y0 + s, box_ - 6.0 * s, s, light);
            }
            Frame::Challenge => {
                // Quatre pointes aux coins, comme un sceau etoile.
                for (dx, dy) in [(-2.0, -2.0), (box_ - 2.0 * s, -2.0), (-2.0, box_ - 2.0 * s), (box_ - 2.0 * s, box_ - 2.0 * s)] {
                    let (qx, qy) = (x0 + if dx < 0.0 { -2.0 * s } else { dx }, y0 + if dy < 0.0 { -2.0 * s } else { dy });
                    wd.ui.rect(qx, qy, 4.0 * s, 4.0 * s, dark);
                    wd.ui.rect(qx + s, qy + s, 2.0 * s, 2.0 * s, light);
                }
                wd.ui.bevel(x0, y0, box_, box_, s, fill, light, dark);
            }
        }
        wd.ui.icon(x0 + 3.0 * s, y0 + 3.0 * s, 16.0 * s, e.icon, if done { WHITE } else { [0.62, 0.62, 0.68, 1.0] });
        if wd.over(x0, y0, box_, box_) && sh.emaki_drag.is_none_or(|_| !inp.lmb) {
            hover = Some((*e, x0, y0));
        }
    }
    // La bulle : le titre, ce qu'il faut faire, ou l'on en est.
    if let Some((e, x0, y0)) = hover {
        let done = prog.has(e.key);
        let need = em::needed(&e.crit);
        let have = if done { need } else { prog.bits.get(e.key).map_or(0, |b| b.count_ones() as usize) };
        let mut lines = vec![(e.title.to_string(), if e.frame == Frame::Challenge { [0.85, 0.55, 1.0, 1.0] } else { [1.0, 0.86, 0.36, 1.0] })];
        lines.push((e.desc.to_string(), [0.85, 0.85, 0.9, 1.0]));
        if need > 1 {
            lines.push((format!("{have} / {need}"), [0.7, 0.9, 0.7, 1.0]));
        }
        if done {
            lines.push(("Accompli".to_string(), [0.6, 1.0, 0.6, 1.0]));
        }
        let tw = lines.iter().map(|l| Ui::text_width(&l.0, s)).fold(0.0, f32::max) + 10.0 * s;
        let th = lines.len() as f32 * 11.0 * s + 6.0 * s;
        let bx = (x0 + box_ + 4.0 * s).min(w - tw - 4.0 * s);
        let by = y0.min(h - th - 4.0 * s);
        wd.ui.rect(bx, by, tw, th, [0.05, 0.03, 0.09, 0.96]);
        wd.ui.rect(bx, by, tw, s, [0.55, 0.42, 0.2, 1.0]);
        for (k, (l, c)) in lines.iter().enumerate() {
            wd.ui.text(bx + 5.0 * s, by + 4.0 * s + k as f32 * 11.0 * s, s, l, *c);
        }
    }
    // Ou l'on en est de ce rouleau.
    let tab_all: Vec<_> = em::ALL.iter().filter(|e| e.tab == sh.emaki_tab).collect();
    let got = tab_all.iter().filter(|e| prog.has(e.key)).count();
    let line = format!("{got} / {} exploits", tab_all.len());
    wd.ui.text(px + pw - Ui::text_width(&line, s) - 4.0 * s, py + ph + 6.0 * s, s, &line, [0.8, 0.8, 0.85, 1.0]);
}

/// Le nom d'une creature sans son article, avec sa majuscule : « un oni » donne « Oni ».
fn bare(label: &str) -> String {
    let t = ["un ", "une ", "des ", "le ", "la ", "l'"].iter().find_map(|a| label.strip_prefix(a)).unwrap_or(label);
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Largeur de la barre des amis, en points d'interface.
pub const FRIENDS_W: f32 = 176.0;

/// La barre des amis, a droite de tous les ecrans : repliee, une languette avec le nombre de messages
/// et de demandes en attente ; depliee, la liste des amis ou la conversation ouverte.
/// `free` : le curseur est libre (on n'est pas en train de jouer, souris capturee).
pub fn draw_friends(f: &mut crate::friends::Friends, ui: &mut Ui, inp: &Input, s: f32, t: f32, free: bool) {
    use winit::keyboard::KeyCode;
    let (w, h) = (ui.w, ui.h);
    let mut wd = W { ui, mouse: inp.mouse, click: inp.lmb_click && free, down: inp.lmb, s };
    let bh = 18.0 * s;
    if !f.open {
        // Repliee : une languette en haut a droite. En jeu, elle ne se montre que s'il y a du nouveau.
        let n = f.waiting();
        if !free && n == 0 {
            return;
        }
        let label = if n > 0 { format!("Amis ({n})") } else { "Amis".to_string() };
        let tw = Ui::text_width(&label, s) + 14.0 * s;
        if free {
            if wd.button(w - tw - 4.0 * s, 4.0 * s, tw, bh, &label) {
                f.toggle();
            }
        } else {
            wd.ui.rect(w - tw - 4.0 * s, 4.0 * s, tw, bh, [0.0, 0.0, 0.02, 0.6]);
            wd.label(w - tw - 4.0 * s, 4.0 * s, tw, bh, &label, [1.0, 0.86, 0.36, 1.0]);
        }
        return;
    }
    let pw = FRIENDS_W * s;
    let (px, ix, iw) = (w - pw, w - pw + 6.0 * s, pw - 12.0 * s);
    wd.ui.rect(px, 0.0, pw, h, [0.05, 0.05, 0.08, 0.96]);
    wd.ui.rect(px, 0.0, s, h, [0.3, 0.31, 0.38, 1.0]);
    let blink = (t * 2.0) as i32 % 2 == 0;
    let enter = inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter);
    let small = |wd: &mut W, x: f32, y: f32, bw: f32, text: &str| -> bool { wd.button(x, y, bw, 16.0 * s, text) };
    if small(&mut wd, px + pw - 22.0 * s, 4.0 * s, 16.0 * s, ">") {
        f.toggle();
        return;
    }
    if !f.has_account() {
        wd.ui.text(ix, 8.0 * s, s, "Amis", [1.0, 0.86, 0.36, 1.0]);
        for (k, line) in crate::chatbox::wrap("Lancez le jeu depuis Epicube Hub, connecté à votre compte, pour retrouver vos amis.", s, iw).iter().enumerate() {
            wd.ui.text(ix, 30.0 * s + k as f32 * 10.0 * s, s, line, GREY);
        }
        return;
    }
    if let Some(buddy) = f.chat_with.clone() {
        // Conversation : l'ami et ce qu'il fait, les messages, la saisie en bas.
        let status = match &f.list {
            Some(Ok(l)) => l.friends.iter().find(|x| x.id == buddy.id).map_or(buddy.status.clone(), |x| x.status.clone()),
            _ => buddy.status.clone(),
        };
        if small(&mut wd, ix, 4.0 * s, 16.0 * s, "<") {
            f.close_chat();
            return;
        }
        wd.ui.text(ix + 22.0 * s, 8.0 * s, s, &buddy.name, [1.0, 0.86, 0.36, 1.0]);
        wd.ui.text(ix, 24.0 * s, s, &status, GREY);
        if small(&mut wd, ix + iw - 44.0 * s, 20.0 * s, 44.0 * s, "Retirer") {
            f.remove(&buddy);
            f.close_chat();
            return;
        }
        let iy = h - bh - 6.0 * s;
        wd.field(ix, iy, iw - 22.0 * s, bh, "", &f.input, true, blink);
        if small(&mut wd, ix + iw - 18.0 * s, iy + s, 18.0 * s, ">") || enter {
            f.send();
        }
        type_into(&mut f.input, inp, 200, seed_char);
        let (mut y, top) = (iy - 6.0 * s, 42.0 * s);
        if f.chat.is_empty() {
            wd.ui.text(ix, top, s, "Aucun message.", GREY);
        }
        for m in f.chat.iter().rev() {
            let lines = crate::chatbox::wrap(&m.body, s, iw * 0.82);
            let width = lines.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max) + 8.0 * s;
            let height = lines.len() as f32 * 10.0 * s + 5.0 * s;
            y -= height + 3.0 * s;
            if y < top {
                break;
            }
            // Les notres a droite, les siens a gauche.
            let x0 = if m.mine { ix + iw - width } else { ix };
            wd.ui.rect(x0, y, width, height, if m.mine { [0.72, 0.2, 0.165, 1.0] } else { [0.18, 0.18, 0.24, 1.0] });
            for (k, line) in lines.iter().enumerate() {
                wd.ui.text(x0 + 4.0 * s, y + 3.0 * s + k as f32 * 10.0 * s, s, line, WHITE);
            }
        }
        return;
    }
    // La liste : ajouter un ami, les demandes recues, les amis, les demandes envoyees.
    wd.ui.text(ix, 8.0 * s, s, "Amis", [1.0, 0.86, 0.36, 1.0]);
    let mut y = 36.0 * s;
    wd.field(ix, y, iw - 22.0 * s, bh, "Ajouter un ami : son pseudo", &f.name, true, blink);
    if small(&mut wd, ix + iw - 18.0 * s, y + s, 18.0 * s, "+") || enter {
        f.ask();
    }
    type_into(&mut f.name, inp, 16, name_char);
    y += bh + 4.0 * s;
    if let Some(note) = f.note.clone() {
        for line in crate::chatbox::wrap(&note, s, iw).iter().take(2) {
            wd.ui.text(ix, y, s, line, [0.6, 1.0, 0.6, 1.0]);
            y += 10.0 * s;
        }
    }
    y += 4.0 * s;
    let list = match &f.list {
        None => {
            wd.ui.text(ix, y, s, "Chargement...", GREY);
            return;
        }
        Some(Err(e)) => {
            for (k, line) in crate::chatbox::wrap(e, s, iw).iter().enumerate() {
                wd.ui.text(ix, y + k as f32 * 10.0 * s, s, line, GREY);
            }
            return;
        }
        Some(Ok(l)) => l.clone(),
    };
    let heading = |wd: &mut W, y: &mut f32, text: String| {
        wd.ui.text(ix, *y, s, &text, GREY);
        *y += 11.0 * s;
    };
    // Les parties privees, comme sur Fortnite : un ami nous invite, ou demande a entrer chez nous.
    let gold = [1.0, 0.86, 0.36, 1.0];
    for inv in f.parties.inbox.invitations.clone() {
        wd.ui.rect(ix, y, iw, 30.0 * s, [0.2, 0.17, 0.08, 1.0]);
        wd.ui.text(ix + 4.0 * s, y + 3.0 * s, s, &fit(&format!("{} vous invite", inv.host_name), iw - 66.0 * s, s), gold);
        wd.ui.text(ix + 4.0 * s, y + 15.0 * s, s, &fit(&format!("{} - {} / {}", inv.mode_name, inv.players, inv.max_players), iw - 66.0 * s, s), GREY);
        if small(&mut wd, ix + iw - 62.0 * s, y + 7.0 * s, 34.0 * s, "Entrer") {
            f.parties.answer_invitation(&inv, true);
        }
        if small(&mut wd, ix + iw - 26.0 * s, y + 7.0 * s, 26.0 * s, "Non") {
            f.parties.answer_invitation(&inv, false);
        }
        y += 32.0 * s;
    }
    let requests = f.parties.inbox.requests.clone();
    if !requests.is_empty() {
        heading(&mut wd, &mut y, format!("Demandent à rejoindre ({})", requests.len()));
        for r in &requests {
            wd.ui.rect(ix, y, iw, 18.0 * s, [0.2, 0.17, 0.08, 1.0]);
            wd.ui.text(ix + 4.0 * s, y + 5.0 * s, s, &fit(&r.username, iw - 66.0 * s, s), WHITE);
            if small(&mut wd, ix + iw - 58.0 * s, y + s, 30.0 * s, "Oui") {
                f.parties.answer_request(r, true);
            }
            if small(&mut wd, ix + iw - 26.0 * s, y + s, 26.0 * s, "Non") {
                f.parties.answer_request(r, false);
            }
            y += 20.0 * s;
        }
        y += 4.0 * s;
    }
    let hosting = f.parties.hosting.is_some();
    if !list.received.is_empty() {
        heading(&mut wd, &mut y, format!("Demandes reçues ({})", list.received.len()));
        for b in &list.received {
            wd.ui.rect(ix, y, iw, 18.0 * s, [0.12, 0.12, 0.16, 1.0]);
            wd.ui.text(ix + 4.0 * s, y + 5.0 * s, s, &b.name, WHITE);
            if small(&mut wd, ix + iw - 58.0 * s, y + s, 30.0 * s, "Oui") {
                f.accept(b);
            }
            if small(&mut wd, ix + iw - 26.0 * s, y + s, 26.0 * s, "Non") {
                f.remove(b);
            }
            y += 20.0 * s;
        }
        y += 4.0 * s;
    }
    let online = list.friends.iter().filter(|b| b.online).count();
    heading(&mut wd, &mut y, format!("Mes amis ({online} en ligne sur {})", list.friends.len()));
    if list.friends.is_empty() {
        wd.ui.text(ix, y, s, "Personne pour le moment.", GREY);
        y += 12.0 * s;
    }
    for b in &list.friends {
        if y + 24.0 * s > h - 4.0 * s {
            break;
        }
        // Un clic sur un ami ouvre la conversation ; « Inviter » l'appelle dans la partie qu'on heberge.
        let invite_w = 40.0 * s;
        let on_invite = hosting && b.online && wd.over(ix + iw - invite_w - 2.0 * s, y + 3.0 * s, invite_w, 16.0 * s);
        let hot = wd.over(ix, y, iw, 22.0 * s) && !on_invite;
        wd.ui.rect(ix, y, iw, 22.0 * s, if hot { [0.22, 0.22, 0.3, 1.0] } else { [0.12, 0.12, 0.16, 1.0] });
        wd.ui.rect(ix + 4.0 * s, y + 5.0 * s, 4.0 * s, 4.0 * s, if b.online { [0.4, 0.9, 0.5, 1.0] } else { [0.35, 0.36, 0.42, 1.0] });
        wd.ui.text(ix + 12.0 * s, y + 3.0 * s, s, &b.name, WHITE);
        wd.ui.text(ix + 12.0 * s, y + 12.0 * s, s, &b.status, GREY);
        if b.unread > 0 {
            let n = b.unread.min(99).to_string();
            let nw = Ui::text_width(&n, s) + 8.0 * s;
            wd.ui.rect(ix + iw - nw - 3.0 * s, y + 5.0 * s, nw, 12.0 * s, [0.85, 0.65, 0.16, 1.0]);
            wd.ui.text(ix + iw - nw + s, y + 7.0 * s, s, &n, WHITE);
        }
        if hosting && b.online {
            let done = f.parties.invited.contains(&b.id);
            if done {
                wd.label(ix + iw - invite_w - 2.0 * s, y + 3.0 * s, invite_w, 16.0 * s, "Invité", GREY);
            } else if small(&mut wd, ix + iw - invite_w - 2.0 * s, y + 3.0 * s, invite_w, "Inviter") {
                f.parties.invite(&b.id, &b.name);
            }
        }
        if hot && wd.click {
            crate::audio::play("clic", 0.6);
            f.open_chat(b);
        }
        y += 24.0 * s;
    }
    if !list.sent.is_empty() {
        y += 4.0 * s;
        heading(&mut wd, &mut y, format!("Demandes envoyées ({})", list.sent.len()));
        for b in &list.sent {
            if y + 20.0 * s > h - 4.0 * s {
                break;
            }
            wd.ui.rect(ix, y, iw, 18.0 * s, [0.12, 0.12, 0.16, 1.0]);
            wd.ui.text(ix + 4.0 * s, y + 5.0 * s, s, &b.name, GREY);
            if small(&mut wd, ix + iw - 46.0 * s, y + s, 46.0 * s, "Annuler") {
                f.remove(b);
            }
            y += 20.0 * s;
        }
    }
}
