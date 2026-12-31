//! Menus : ecran-titre, multijoueur, parametres et pause.
use crate::theme;
use crate::ui::Ui;
use crate::{Input, Screen, Shell};

pub(crate) const WHITE: [f32; 4] = crate::theme::TEXTE;
pub(crate) const GREY: [f32; 4] = crate::theme::DOUX;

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

    pub(crate) fn label(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, color: [f32; 4]) {
        let tw = Ui::text_width(text, self.s);
        self.ui.text((x + (w - tw) / 2.0).floor(), (y + (h - 8.0 * self.s) / 2.0).floor(), self.s, text, color);
    }

    /// Un bouton ordinaire.
    pub(crate) fn button(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str) -> bool {
        self.presser(x, y, w, h, 1.0, text, [theme::BOUTON, theme::SURVOL, theme::TEXTE])
    }
    /// Le bouton que l'on attend : un seul par ecran. `k` : la taille de ses lettres.
    pub(crate) fn fort(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32, text: &str) -> bool {
        self.presser(x, y, w, h, k, text, [theme::JAUNE, theme::JAUNE_VIF, theme::ENCRE])
    }
    #[allow(clippy::too_many_arguments)]
    fn presser(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32, text: &str, [fond, survol, encre]: [[f32; 4]; 3]) -> bool {
        let s = self.s;
        let hot = self.over(x, y, w, h);
        // G21 : le contraste eleve : noir, liseré blanc, survol jaune.
        let fort = crate::ui::contrast();
        let (fond, encre) = match (fort, hot) {
            (true, true) => ([0.95, 0.85, 0.1, 1.0], [0.0, 0.0, 0.0, 1.0]),
            (true, false) => ([0.0, 0.0, 0.0, 1.0], [1.0; 4]),
            (false, true) => (survol, encre),
            (false, false) => (fond, encre),
        };
        // Enfonce, il descend d'un rien.
        let bas = if hot && self.down { (s * 0.5).round().max(1.0) } else { 0.0 };
        let r = (h * 0.24).min(8.0 * s);
        self.ui.rond(x, y + bas, w, h, r, fond);
        if fort {
            self.ui.contour(x, y + bas, w, h, r, s, [1.0; 4]);
        }
        // Un texte trop long se serre plutot que de deborder.
        let mut t = k * s;
        let large = Ui::large(text, t, 1);
        if large > w - 6.0 * s {
            t = (t * (w - 6.0 * s) / large).max(0.7 * s);
        }
        self.ui.gras((x + (w - Ui::large(text, t, 1)) / 2.0).floor(), (y + bas + (h - 8.0 * t) / 2.0).floor(), t, text, encre);
        if hot {
            crate::narrateur::hover(text);
            if self.click {
                crate::audio::play("clic", 0.6);
            }
        }
        hot && self.click
    }

    /// Interrupteur : bleu allume, gris eteint. Rend vrai quand on l'a bascule.
    pub(crate) fn switch(&mut self, x: f32, y: f32, value: &mut bool) -> bool {
        let s = self.s;
        let (w, h) = (24.0 * s, 12.0 * s);
        let hot = self.over(x - 2.0 * s, y - 3.0 * s, w + 4.0 * s, h + 6.0 * s);
        self.ui.rond(x, y, w, h, h / 2.0, if *value { theme::BLEU } else if hot { theme::SURVOL } else { theme::BOUTON });
        let d = h - 4.0 * s;
        self.ui.rond(if *value { x + w - d - 2.0 * s } else { x + 2.0 * s }, y + 2.0 * s, d, d, d / 2.0, if *value { theme::TEXTE } else { theme::DOUX });
        if hot && self.click {
            *value = !*value;
            return true;
        }
        false
    }

    /// Champ de saisie ; renvoie vrai si on vient de cliquer dedans.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn field(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, value: &str, focused: bool, blink: bool) -> bool {
        let s = self.s;
        self.ui.text(x, y - 10.0 * s, s, title, GREY);
        self.ui.rond(x, y, w, h, 5.0 * s, theme::voile(theme::CREUX, 0.95));
        self.ui.contour(x, y, w, h, 5.0 * s, (s * 0.5).round(), if focused { theme::BLEU } else { theme::FILET });
        if focused {
            crate::osk::want(value);
        }
        let ty = (y + (h - 8.0 * s) / 2.0).floor();
        self.ui.text(x + 6.0 * s, ty, s, value, WHITE);
        if focused && blink {
            let fin = x + 6.0 * s + Ui::text_width(value, s);
            self.ui.rect(fin.floor() + s, ty - s, s.max(1.0), 10.0 * s, WHITE);
        }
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

pub(crate) fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

pub(crate) fn seed_char(c: char) -> bool {
    !c.is_control()
}

/// Ce qu'affiche un nombre des reglages : ses valeurs speciales en mots, sinon le nombre et son unite.
pub(crate) fn number_text(key: &crate::reglages::Key, v: i64, unit: &str) -> String {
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
/// Dessine le menu courant et renvoie l'action demandee.
pub fn draw(sh: &mut Shell, ui: &mut Ui, inp: &Input, s: f32) -> Action {
    let (w, h) = (ui.w, ui.h);
    let in_game = sh.game.is_some();
    // Hors partie, derriere, le panorama du titre (`panorama.rs`, G110), dessine avec la scene.
    if in_game && !(sh.screen == Screen::Carte && sh.game.as_ref().is_some_and(|g| g.globe.is_some())) {
        ui.rect(0.0, 0.0, w, h, theme::voile(theme::NUIT, 0.55));
    }
    let blink = (sh.t * 2.0) as i32 % 2 == 0;
    let mut wd = W { ui, mouse: inp.mouse, click: inp.lmb_click, down: inp.lmb, s };
    let mut action = Action::None;

    match sh.screen {
        Screen::Title => action = crate::accueil::titre(sh, &mut wd, h),
        Screen::Multi => action = crate::jouer::jouer(sh, &mut wd, inp, (w, h), blink),
        Screen::Settings | Screen::PauseSettings => action = crate::parametres::dessiner(sh, &mut wd, inp, (w - theme::BARRE * s, h), blink),
        Screen::Pause => action = crate::accueil::pause(sh, &mut wd, inp, h),
        Screen::Reglages => crate::jouer::reglages(sh, &mut wd, inp, (w, h), blink),
        Screen::Captures => captures_screen(sh, &mut wd, inp, (w, h), crate::accueil::ENTETE * s),
        Screen::Stats => crate::jouer::statistiques(sh, &mut wd, inp, (w, h)),
        Screen::Emaki => {
            if crate::accueil::entete(&mut wd, "Exploits") {
                sh.screen = Screen::Game;
            }
            emaki_screen(&mut wd, sh, inp, crate::accueil::ENTETE * s, 20.0 * s);
        }
        Screen::Relectures => action = crate::jouer::relectures(sh, &mut wd, inp, (w, h), blink),
        Screen::Carte => {
            if crate::accueil::entete(&mut wd, "Carte du monde") {
                sh.screen = Screen::Game;
            }
            crate::carte::dessiner(sh, &mut wd, inp, (w, h), crate::accueil::ENTETE * s);
        }
        Screen::Plan => crate::minimap::dessiner(sh, &mut wd, inp, (w, h), blink),
        Screen::Encyclopedie => {
            if crate::accueil::entete(&mut wd, "Encyclopédie") {
                crate::encyclopedie::quitter(sh);
            }
            crate::encyclopedie::dessiner(sh, &mut wd, inp, (w, h), crate::accueil::ENTETE * s);
        }
        Screen::Game => {}
    }
    if let Some(err) = &sh.error {
        // Un motif long tient sur plusieurs lignes, la derniere au meme endroit qu'une ligne seule.
        let lines = crate::chatbox::wrap(err, s, w - 40.0 * s);
        let tw = lines.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max);
        let top = h - 30.0 * s - 11.0 * s * (lines.len() as f32 - 1.0);
        wd.ui.rond((w - tw) / 2.0 - 10.0 * s, top - 3.0 * s, tw + 20.0 * s, 9.0 * s + 11.0 * s * lines.len() as f32, 6.0 * s, [0.55, 0.13, 0.12, 0.95]);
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
    let bottom = h + bh - 8.0 * s - bh;
    let revient = crate::accueil::entete(wd, "Captures");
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
        wd.ui.rect(ax, ay, aw, ah, crate::theme::voile(crate::theme::NUIT, 0.55));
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
                wd.label(ax, ay, aw, ah, "Image illisible.", crate::theme::ROUGE);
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
            wd.ui.rect(0.0, 0.0, w, h, crate::theme::voile(crate::theme::NUIT, 0.6));
            let (cw, ch) = (pw.min(320.0 * s), 70.0 * s);
            let (cx, cy) = (((w - cw) / 2.0).floor(), ((h - ch) / 2.0).floor());
            wd.ui.bevel(cx, cy, cw, ch, s, crate::theme::voile(crate::theme::FOND, 0.97), crate::theme::FILET, crate::theme::CREUX);
            let ask = clip(&format!("Supprimer {} ?", e.name), cw - 12.0 * s, s);
            wd.ui.text(((w - Ui::text_width(&ask, s)) / 2.0).floor(), cy + 8.0 * s, s, &ask, WHITE);
            let warn = "Elle ne pourra pas être récupérée.";
            wd.ui.text(((w - Ui::text_width(warn, s)) / 2.0).floor(), cy + 20.0 * s, s, warn, crate::theme::ROUGE);
            let half = ((cw - 3.0 * gap) / 2.0).floor();
            if wd.button(cx + gap, cy + ch - bh - gap, half, bh, "Supprimer") {
                g.delete_current();
            }
            if wd.button(cx + cw - gap - half, cy + ch - bh - gap, half, bh, "Annuler") {
                g.confirm = false;
            }
        } else if revient {
            g.open = None;
        }
        if let Some(note) = &g.note {
            wd.ui.text(12.0 * s, bottom + 6.0 * s, s, note, crate::theme::VERT);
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
    let (bx, dit) = (px + third + gap, "Sans l'interface");
    let sur = wd.over(bx, top, third, bh);
    wd.ui.rond(bx, top, third, bh, 5.0 * s, if sur { theme::BOUTON } else { theme::PANNEAU });
    wd.ui.text(bx + 10.0 * s, top + 6.0 * s, s, dit, WHITE);
    wd.switch(bx + third - 30.0 * s, top + 4.0 * s, &mut { bare });
    if sur && wd.click {
        crate::audio::play("clic", 0.6);
        bare = !bare;
    }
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
    wd.ui.rect(gx - 4.0 * s, gy - 4.0 * s, gw + 8.0 * s, gh + 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.55));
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
        let edge = if hot { crate::theme::BLEU } else { crate::theme::FILET };
        wd.ui.bevel(x, y, tw, th, s, [0.04, 0.04, 0.06, 0.95], edge, edge);
        let (iw, ih) = (tw - 2.0 * s, th - 2.0 * s);
        match g.thumb(slot, (iw.max(1.0) as u32, ih.max(1.0) as u32)) {
            State::Ready(img) => {
                let (dw, dh) = (img.size.0 as f32, img.size.1 as f32);
                wd.ui.photo((x + (tw - dw) / 2.0).floor(), (y + (th - dh) / 2.0).floor(), dw, dh, img.uv);
            }
            State::Loading => wd.label(x, y, tw, th, "...", GREY),
            State::Broken => wd.label(x, y, tw, th, "?", crate::theme::ROUGE),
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
    if g.pages() > 1 {
        if wd.button(px, nav, 90.0 * s, bh, "Précédente") {
            g.set_page(g.page.saturating_sub(1));
        }
        if wd.button(px + pw - 90.0 * s, nav, 90.0 * s, bh, "Suivante") {
            g.set_page(g.page + 1);
        }
    }
    let count = if g.pages() > 1 { format!("Page {} / {}", g.page + 1, g.pages()) } else { String::new() };
    wd.ui.text(((w - Ui::text_width(&count, s)) / 2.0).floor(), nav + 6.0 * s, s, &count, GREY);
    if let Some(note) = &g.note {
        wd.ui.text(12.0 * s, bottom + 6.0 * s, s, note, crate::theme::VERT);
    }
    let to = g.back;
    if revient {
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
        wd.label(px, py, pw, 30.0 * s, "Chargement...", crate::theme::DOUX);
        return;
    };
    // Les rouleaux dont la racine est tombee.
    let open: Vec<u8> = (0..5u8).filter(|t| em::ALL.iter().any(|e| e.tab == *t && e.parent.is_none() && prog.has(e.key))).collect();
    if open.is_empty() {
        wd.ui.rect(px, py, pw, ph, crate::theme::voile(crate::theme::NUIT, 0.92));
        wd.label(px, py, pw, ph, "Rien encore : tout commence avec un établi.", crate::theme::DOUX);
        return;
    }
    if !open.contains(&sh.emaki_tab) {
        sh.emaki_tab = open[0];
        sh.emaki_pan = (0.0, 0.0);
    }
    // Les onglets : l'objet de la racine et le nom du rouleau.
    let noms: Vec<&str> = open.iter().map(|t| em::TABS[*t as usize]).collect();
    let ici = open.iter().position(|t| *t == sh.emaki_tab).unwrap_or(0);
    if let Some(k) = crate::parametres::onglets(wd, px + pw, top - 2.0 * s, &noms, ici) {
        sh.emaki_tab = open[k];
        sh.emaki_pan = (0.0, 0.0);
    }
    wd.ui.rond(px, py, pw, ph, 8.0 * s, theme::voile(theme::NUIT, 0.86));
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
        let c = if prog.has(e.key) { theme::BLEU } else { theme::FILET };
        let t = s;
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
        // Un but est rond, une epreuve porte un double cadre.
        let r = if e.frame == Frame::Goal { box_ / 2.0 } else { 6.0 * s };
        if e.frame == Frame::Challenge {
            wd.ui.contour(x0 - 2.0 * s, y0 - 2.0 * s, box_ + 4.0 * s, box_ + 4.0 * s, 8.0 * s, s, if done { theme::JAUNE } else { theme::FILET });
        }
        wd.ui.rond(x0, y0, box_, box_, r, if done { theme::BLEU } else { theme::BOUTON });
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
        let mut lines = vec![(e.title.to_string(), theme::TEXTE)];
        lines.push((e.desc.to_string(), crate::theme::DOUX));
        if need > 1 {
            lines.push((format!("{have} / {need}"), crate::theme::VERT));
        }
        if done {
            lines.push(("Accompli".to_string(), crate::theme::VERT));
        }
        let tw = lines.iter().map(|l| Ui::text_width(&l.0, s)).fold(0.0, f32::max) + 10.0 * s;
        let th = lines.len() as f32 * 11.0 * s + 6.0 * s;
        let bx = (x0 + box_ + 4.0 * s).min(w - tw - 4.0 * s);
        let by = y0.min(h - th - 4.0 * s);
        wd.ui.ombre(bx, by, tw, th, 6.0 * s, 0.5);
        wd.ui.rond(bx, by, tw, th, 6.0 * s, theme::TITRE);
        for (k, (l, c)) in lines.iter().enumerate() {
            wd.ui.text(bx + 5.0 * s, by + 4.0 * s + k as f32 * 11.0 * s, s, l, *c);
        }
    }
    // Ou l'on en est de ce rouleau.
    let tab_all: Vec<_> = em::ALL.iter().filter(|e| e.tab == sh.emaki_tab).collect();
    let got = tab_all.iter().filter(|e| prog.has(e.key)).count();
    let line = format!("{got} / {} exploits", tab_all.len());
    wd.ui.text(px + pw - Ui::text_width(&line, s) - 4.0 * s, py + ph + 6.0 * s, s, &line, crate::theme::DOUX);
}

/// Le nom d'une creature sans son article, avec sa majuscule : « un oni » donne « Oni ».
pub(crate) fn bare(label: &str) -> String {
    let t = ["un ", "une ", "des ", "le ", "la ", "l'"].iter().find_map(|a| label.strip_prefix(a)).unwrap_or(label);
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
