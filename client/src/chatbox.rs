//! Le chat : lignes recues, saisie, historique et suggestions de commandes.
//!
//! T ouvre la saisie, « / » l'ouvre avec la barre oblique deja tapee. Entree envoie, Echap ferme.
//! Tab complete avec la suggestion choisie ; les fleches parcourent les suggestions quand il y en a,
//! sinon les lignes deja envoyees.
use crate::ui::Ui;
use crate::{App, Input};
use shared::commands as cmd;
use shared::proto::{chat, ClientMsg};
use winit::keyboard::KeyCode;

/// Secondes pendant lesquelles une ligne reste a l'ecran quand le chat est ferme.
const SHOWN: f32 = 10.0;
/// Lignes gardees en memoire.
const KEPT: usize = 100;

#[derive(Default)]
pub struct Chat {
    pub open: bool,
    pub text: String,
    /// (ligne, nature, secondes depuis sa reception, marque de confiance : `shared::shuin`)
    pub log: Vec<(String, u8, f32, u8)>,
    /// Lignes envoyees, de la plus ancienne a la plus recente, et celle que l'on est en train de revoir.
    sent: Vec<String>,
    recall: Option<usize>,
    /// Suggestion choisie dans la liste.
    pick: usize,
    /// Joueurs connectes, proposes comme arguments.
    pub roster: Vec<String>,
    /// G21 : le brouillon garde a la fermeture (l'option « brouillon du chat »), et si l'option est active.
    pub draft: String,
    pub drafts: bool,
    /// Les suggestions de la ligne en cours (la ligne, les joueurs, la triche, le contenu de la partie).
    propose: std::cell::RefCell<crate::fond::Fond<(String, Vec<String>, bool, u32), Vec<String>>>,
}

/// G21 : une boite propre au client, par-dessus le jeu : un lien du chat a confirmer (ConfirmLinkScreen), les
/// interactions sociales (P, SocialInteractionsScreen).
#[derive(Clone, Debug, PartialEq)]
pub enum Boite {
    Lien(String),
    Social,
    /// G107 : un joueur des interactions sociales : le masquer, le signaler ; puis le motif du signalement.
    Joueur(String),
    Signal(String),
    /// G21 : F3 + F6 : les lignes de l'ecran F3, page par page.
    Debug(u8),
}

/// G21 : le premier lien d'une ligne (http ou https) : sa place (en octets) et son texte.
pub fn find_link(line: &str) -> Option<(usize, &str)> {
    let start = line.find("https://").or_else(|| line.find("http://"))?;
    let end = line[start..].find(|c: char| c.is_whitespace() || c == '§').map_or(line.len(), |e| start + e);
    let url = line[start..end].trim_end_matches(['.', ',', ';', ')', '!', '?']);
    (url.len() > "https://".len()).then_some((start, url))
}

/// G21 : de qui vient une ligne du chat, quand c'est un joueur : « <Ren> … », « * Ren … », « Ren vous chuchote : … ».
pub fn sender(text: &str, kind: u8) -> Option<&str> {
    match kind {
        chat::SAY => {
            if let Some(rest) = text.strip_prefix('<') {
                rest.split_once('>').map(|(n, _)| n)
            } else {
                text.strip_prefix("* ").and_then(|r| r.split(' ').next())
            }
        }
        chat::WHISPER => text.split_once(" vous chuchote : ").map(|(n, _)| n),
        _ => None,
    }
}

impl Chat {
    pub fn push(&mut self, text: String, kind: u8) {
        self.push_tagged(text, kind, shared::shuin::SECURE);
    }

    /// G111 : une ligne et sa marque (GuiMessageTag) : non sure, modifiee, erreur.
    pub fn push_tagged(&mut self, text: String, kind: u8, tag: u8) {
        self.log.push((text, kind, 0.0, tag));
        if self.log.len() > KEPT {
            self.log.remove(0);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        for l in &mut self.log {
            l.2 += dt;
        }
    }

    pub fn show(&mut self, text: &str) {
        self.open = true;
        self.text = text.to_string();
        // G21 : le brouillon revient a la reouverture (sur une commande, s'il en etait une).
        if self.drafts && !self.draft.is_empty() && (text.is_empty() || (text == "/" && self.draft.starts_with('/'))) {
            self.text = std::mem::take(&mut self.draft);
        }
        (self.recall, self.pick) = (None, 0);
    }

    fn close(&mut self) {
        self.open = false;
        self.text.clear();
        (self.recall, self.pick) = (None, 0);
    }

    fn suggestions(&self, cheats: bool) -> Vec<String> {
        // Les noms d'objets peuvent etre cent mille : lus sur un fil a part, une fois par frappe. Rien de propose d'ici la.
        let cle = (self.text.clone(), self.roster.clone(), cheats, shared::mods::edition());
        let (texte, joueurs, ..) = cle.clone();
        match self.propose.borrow_mut().demande(&cle, move || cmd::suggest(&texte, &joueurs, cheats)) {
            (v, true) => v.clone(),
            _ => Vec::new(),
        }
    }

    /// Traite le clavier quand la saisie est ouverte. Renvoie la ligne a envoyer, s'il y en a une.
    pub fn keys(&mut self, inp: &Input, cheats: bool) -> Option<String> {
        let mut out = None;
        for k in &inp.pressed {
            let sug = self.suggestions(cheats);
            match k {
                KeyCode::Escape => {
                    if self.drafts {
                        self.draft = self.text.clone();
                    }
                    self.close();
                }
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    let line = self.text.trim().to_string();
                    self.draft.clear();
                    if !line.is_empty() {
                        // On ne garde pas deux fois de suite la meme ligne.
                        if self.sent.last() != Some(&line) {
                            self.sent.push(line.clone());
                        }
                        out = Some(line);
                    }
                    self.close();
                }
                KeyCode::Tab if !sug.is_empty() => {
                    self.text = cmd::complete(&self.text, &sug[self.pick.min(sug.len() - 1)]);
                    self.pick = 0;
                }
                KeyCode::ArrowUp | KeyCode::ArrowDown if !sug.is_empty() => {
                    let n = sug.len();
                    self.pick = if *k == KeyCode::ArrowDown { (self.pick + 1) % n } else { (self.pick + n - 1) % n };
                }
                KeyCode::ArrowUp if !self.sent.is_empty() => {
                    let i = self.recall.map_or(self.sent.len() - 1, |i| i.saturating_sub(1));
                    self.recall = Some(i);
                    self.text = self.sent[i].clone();
                }
                KeyCode::ArrowDown => match self.recall {
                    Some(i) if i + 1 < self.sent.len() => {
                        self.recall = Some(i + 1);
                        self.text = self.sent[i + 1].clone();
                    }
                    Some(_) => {
                        self.recall = None;
                        self.text.clear();
                    }
                    None => {}
                },
                _ => {}
            }
        }
        if !self.open {
            return out;
        }
        let before = self.text.len();
        for _ in 0..inp.backspace {
            self.text.pop();
        }
        for ch in inp.text.chars().filter(|c| !c.is_control()) {
            if self.text.chars().count() < cmd::MAX_LEN {
                self.text.push(ch);
            }
        }
        if self.text.len() != before {
            self.pick = 0;
        }
        out
    }
}

/// Coupe un texte en lignes qui tiennent dans `width`, aux espaces de preference.
pub fn wrap(text: &str, s: f32, width: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let cur = lines.last_mut().unwrap();
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if Ui::text_width(&candidate, s) <= width || cur.is_empty() {
            *cur = candidate;
        } else {
            // G12 : la couleur en cours passe a la ligne suivante ; G97 : les evenements laisses ouverts aussi.
            let carry = carry(cur);
            lines.push(format!("{carry}  {word}"));
        }
    }
    lines
}

/// Ce qu'une ligne coupee passe a la suivante : ses evenements ouverts et sa couleur.
fn carry(cur: &str) -> String {
    format!("{}{}", shared::texte::open_events(cur), last_code(cur))
}

/// Le dernier code de couleur d'une ligne riche (vide s'il n'y en a pas) ; les marques des evenements n'en sont pas.
fn last_code(line: &str) -> String {
    for (i, _) in line.rmatch_indices('§') {
        let rest = &line[i + '§'.len_utf8()..];
        match rest.chars().next() {
            Some('#') => return format!("§{}", rest.chars().take(7).collect::<String>()),
            Some(c) if c.is_ascii_hexdigit() || c == 'r' => return format!("§{c}"),
            _ => {}
        }
    }
    String::new()
}

impl App {
    /// Clavier du chat ; a appeler quand la saisie est ouverte.
    pub fn chat_keys(&mut self, inp: &Input) {
        // G21 : un lien du chat cliqué : à confirmer, ou ouvert tout de suite.
        if inp.lmb_click {
            let m = inp.mouse;
            let hit = self.links.borrow().iter().find(|(r, _)| m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]).map(|(_, u)| u.clone());
            // G97 : la sorte de l'evenement, puis sa charge.
            let hit = hit.as_deref().and_then(|h| h.split_once(':')).map(|(k, w)| (k.chars().next().unwrap_or('u'), w.to_string()));
            // L'option « Liens » ne coupe que les liens du web.
            if let Some((kind, what)) = hit.filter(|h| h.0 != shared::texte::EV_URL || self.opts.chat_links) {
                crate::audio::play("clic", 0.6);
                match kind {
                    shared::texte::EV_RUN => {
                        let line = if what.starts_with('/') { what } else { format!("/{what}") };
                        self.chat.open = false;
                        self.net.send(ClientMsg::Chat { text: line });
                    }
                    shared::texte::EV_SUGGEST => {
                        self.chat.text = what;
                    }
                    shared::texte::EV_COPY => {
                        crate::plat::copy(&what);
                    }
                    shared::texte::EV_FILE => {
                        crate::plat::open_path(&what);
                    }
                    _ if self.opts.chat_link_prompt => {
                        self.chat.open = false;
                        self.boite = Some(Boite::Lien(what));
                    }
                    _ => {
                        crate::plat::open_url(&what);
                    }
                }
                return;
            }
        }
        if let Some(line) = self.chat.keys(inp, self.rules.cheats) {
            self.send_chat(line);
        }
    }

    pub fn draw_chat(&self, ui: &mut Ui, mouse: (f32, f32), s: f32) {
        let c = &self.chat;
        let o = &self.opts;
        let h = ui.h;
        // G21 : les options du chat (ChatComponent) : taille, largeur (40 a 320 points), hauteur ouverte ou fermee
        // (20 a 180 points), interligne (9 points, jusqu'au double), opacite du texte (10 a 100 %), visibilite.
        let k = s * o.chat_scale;
        let x = 4.0 * s;
        let width = ((o.chat_width * 280.0 + 40.0).floor() * k).min(ui.w - 8.0 * s);
        let lh = (9.0 * (o.chat_spacing + 1.0)).floor();
        let height = ((if c.open { o.chat_focused } else { o.chat_unfocused }) * 160.0 + 20.0).floor();
        let limit = (height / lh) as usize;
        let line_h = lh * k;
        // Le bas du chat : juste au-dessus de la barre rapide et de la vie ; ouvert, au-dessus de la saisie.
        let mut y = if c.open { h - 62.0 * s - line_h - 2.0 * s } else { h - 50.0 * s };
        self.links.borrow_mut().clear();
        let mut drawn = 0;
        // G97 : la bulle du morceau survole.
        let mut bubble: Option<String> = None;
        // Lignes, de la plus recente (en bas) a la plus ancienne ; cache, le chat ne montre rien.
        let heads = self.ext.try_borrow().is_ok_and(|rt| rt.layout.chat_heads);
        let lines = c.log.iter().rev().filter(|l| o.chat_shown == 0 || (o.chat_shown == 1 && !matches!(l.1, chat::SAY | chat::WHISPER)));
        for (text, kind, age, tag) in lines.take_while(|_| o.chat_shown < 2 && k > 0.0) {
            if !c.open && *age > SHOWN {
                break;
            }
            // Fermee, une ligne s'efface pendant sa derniere seconde : (10 × (1 − age / 10 s))², borne a 1.
            let a = if c.open { 1.0 } else { ((1.0 - age / SHOWN) * 10.0).clamp(0.0, 1.0).powi(2) };
            let ta = a * (o.chat_opacity * 0.9 + 0.1);
            let color = match *kind {
                chat::INFO => [1.0, 0.9, 0.5, ta],
                chat::ERROR => [1.0, 0.45, 0.4, ta],
                chat::WHISPER => [0.78, 0.74, 1.0, ta],
                _ => [1.0, 1.0, 1.0, ta],
            };
            let text = if o.chat_colors { text.clone() } else { shared::texte::strip(text) };
            // C16 : « Tetes dans le chat » (une extension le demande) : le visage de qui parle, devant sa ligne.
            let head = heads.then(|| sender(&text, *kind)).flatten().map(|n| {
                if n.eq_ignore_ascii_case(&self.my_name) {
                    crate::skin::OWN
                } else {
                    self.others.values().find(|r| r.name.eq_ignore_ascii_case(n)).map_or(crate::skin::DEFAULT, |r| r.slot)
                }
            });
            let pad = if head.is_some() { 10.0 * k } else { 0.0 };
            let wrapped = wrap(&text, k, width - 6.0 * k - pad);
            for (j, line) in wrapped.iter().enumerate().rev() {
                if drawn >= limit {
                    break;
                }
                ui.rect(x, y, width, line_h, [0.0, 0.0, 0.02, self.text_bg * a]);
                // Le visage (8 x 8) et le chapeau par-dessus, a la premiere ligne du message ; le texte se decale.
                if let (Some(slot), true) = (head, j == 0) {
                    for (over, d) in [(false, 0.5), (true, 0.0)] {
                        let r = crate::skin::head_rects(slot, over)[4];
                        ui.image(x + 3.0 * k + d * k, y + (line_h - 8.0 * k) / 2.0 + d * k, (8.0 - 2.0 * d) * k, (8.0 - 2.0 * d) * k, r, [1.0, 1.0, 1.0, ta]);
                    }
                }
                let x = x + pad;
                // G111 : la barre de la marque, au bord gauche (GuiMessageTag : non sur, modifie, erreur).
                if *tag != shared::shuin::SECURE {
                    let bar = shared::shuin::COLORS[(*tag as usize).min(3)];
                    let rgb = [(bar >> 16) as f32 / 255.0, ((bar >> 8) & 255) as f32 / 255.0, (bar & 255) as f32 / 255.0];
                    ui.rect(x, y, 2.0 * k, line_h, [rgb[0], rgb[1], rgb[2], ta]);
                    if c.open && mouse.0 >= x && mouse.0 < x + 3.0 * k && mouse.1 >= y && mouse.1 < y + line_h {
                        bubble = Some(shared::shuin::LABELS[(*tag as usize).min(3)].to_string());
                    }
                }
                ui.text(x + 3.0 * k, y + (line_h - 8.0 * k) / 2.0, k, line, color);
                // G21 : les liens, soulignes ; le chat ouvert, un clic les ouvre (apres confirmation).
                if o.chat_links {
                    if let Some((at, url)) = find_link(line) {
                        let lx = x + 3.0 * k + Ui::text_width(&line[..at], k);
                        let lw = Ui::text_width(url, k);
                        ui.rect(lx, y + (line_h + 8.0 * k) / 2.0, lw, k.max(1.0), color);
                        if c.open {
                            self.links.borrow_mut().push(([lx, y, lw, line_h], format!("{}:{url}", shared::texte::EV_URL)));
                        }
                    }
                }
                // G97 : les evenements des composants : le chat ouvert, un clic les declenche, le survol montre la bulle.
                if c.open && line.contains("§{") {
                    let plain: Vec<char> = shared::texte::strip(line).chars().collect();
                    for (a, b, kind, payload) in shared::texte::events(line) {
                        let (a, b) = (a.min(plain.len()), b.min(plain.len()));
                        if a >= b {
                            continue;
                        }
                        let lx = x + 3.0 * k + Ui::text_width(&plain[..a].iter().collect::<String>(), k);
                        let lw = Ui::text_width(&plain[a..b].iter().collect::<String>(), k);
                        let r = [lx, y, lw, line_h];
                        if kind == shared::texte::EV_HOVER {
                            if mouse.0 >= r[0] && mouse.0 < r[0] + r[2] && mouse.1 >= r[1] && mouse.1 < r[1] + r[3] {
                                bubble = Some(payload);
                            }
                        } else {
                            self.links.borrow_mut().push((r, format!("{kind}:{payload}")));
                        }
                    }
                }
                y -= line_h;
                drawn += 1;
            }
            if drawn >= limit {
                break;
            }
        }
        if !c.open {
            return;
        }
        if let Some(t) = bubble {
            let lines = wrap(&t, s, 200.0 * s);
            let bw = lines.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max) + 8.0 * s;
            let bh = lines.len() as f32 * 10.0 * s + 4.0 * s;
            let (bx, by) = ((mouse.0 + 10.0 * s).min(ui.w - bw - 2.0 * s), (mouse.1 - bh - 4.0 * s).max(2.0 * s));
            ui.rect(bx - s, by - s, bw + 2.0 * s, bh + 2.0 * s, [0.31, 0.0, 0.62, 1.0]);
            ui.rect(bx, by, bw, bh, [0.06, 0.0, 0.08, 0.94]);
            for (i, l) in lines.iter().enumerate() {
                ui.text(bx + 4.0 * s, by + 2.0 * s + i as f32 * 10.0 * s, s, l, [1.0, 1.0, 1.0, 1.0]);
            }
        }
        if o.chat_shown == 2 {
            let note = "Le chat est caché (Paramètres > Options du chat)";
            ui.rect(x, y, Ui::text_width(note, s) + 6.0 * s, 10.0 * s, crate::theme::voile(crate::theme::NUIT, 0.6));
            ui.text(x + 3.0 * s, y + s, s, note, crate::theme::DOUX);
        }
        // Saisie : la ligne tapee, son curseur clignotant, et en gris la fin de la suggestion.
        crate::osk::want(&c.text);
        crate::osk::open(false);
        let (ix, iy, iw) = (x, h - 62.0 * s, ui.w - 8.0 * s);
        ui.rect(ix, iy, iw, 12.0 * s, crate::theme::voile(crate::theme::NUIT, 0.7));
        let sug = c.suggestions(self.rules.cheats);
        let unknown = c.text.starts_with('/') && c.text.contains(' ') && cmd::find(c.text[1..].split(' ').next().unwrap_or("")).is_none();
        let color = if unknown { crate::theme::ROUGE } else { [1.0, 1.0, 1.0, 1.0] };
        ui.text(ix + 3.0 * s, iy + 2.0 * s, s, &c.text, color);
        let tw = Ui::text_width(&c.text, s);
        let word = c.text.rsplit(' ').next().unwrap_or("").trim_start_matches('/');
        if let Some(choice) = sug.get(c.pick.min(sug.len().saturating_sub(1))) {
            // La suggestion prolonge ce qui est tape quand elle commence pareil.
            if cmd::plain(choice).starts_with(&cmd::plain(word)) {
                let rest: String = choice.chars().skip(word.chars().count()).collect();
                ui.text(ix + 3.0 * s + tw, iy + 2.0 * s, s, &rest, crate::theme::DOUX);
            }
        }
        if (self.clock * 2.0) as i32 % 2 == 0 {
            ui.rect(ix + 3.0 * s + tw, iy + 9.0 * s, 5.0 * s, s, [1.0, 1.0, 1.0, 1.0]);
        }
        // Liste des suggestions, au-dessus de la saisie, alignee sur le mot en cours.
        let mut top = iy;
        if !sug.is_empty() {
            let shown = 8.min(sug.len());
            // La fenetre de la liste suit la suggestion choisie.
            let first = c.pick.saturating_sub(shown - 1).min(sug.len() - shown);
            let bw = sug.iter().map(|w| Ui::text_width(w, s)).fold(0.0, f32::max) + 8.0 * s;
            let bx = (ix + 3.0 * s + tw - Ui::text_width(word, s) - 4.0 * s).clamp(ix, ui.w - bw - 4.0 * s);
            top = iy - shown as f32 * line_h - 2.0 * s;
            ui.rect(bx - s, top - s, bw + 2.0 * s, shown as f32 * line_h + 4.0 * s, [0.36, 0.44, 0.68, 1.0]);
            ui.rect(bx, top, bw, shown as f32 * line_h + 2.0 * s, [0.03, 0.04, 0.1, 1.0]);
            for (k, w) in sug.iter().enumerate().skip(first).take(shown) {
                let ly = top + s + (k - first) as f32 * line_h;
                let chosen = k == c.pick.min(sug.len() - 1);
                if chosen {
                    ui.rect(bx, ly - s, bw, line_h, [0.24, 0.31, 0.53, 1.0]);
                }
                ui.text(bx + 4.0 * s, ly, s, w, if chosen { crate::theme::TEXTE } else { [0.85, 0.87, 0.95, 1.0] });
            }
            if sug.len() > shown {
                let more = format!("{} / {}", c.pick.min(sug.len() - 1) + 1, sug.len());
                ui.text(bx + bw + 4.0 * s, top + s, s, &more, crate::theme::DOUX);
            }
        }
        // Mode d'emploi de la commande reconnue, ou rappel des touches.
        let hint = cmd::hint(&c.text).unwrap_or_else(|| {
            if c.text.starts_with('/') { "Tab : compléter - flèches : choisir - Entrée : exécuter".into() } else { "Entrée : envoyer - / pour une commande - Échap : fermer".into() }
        });
        ui.rect(ix, top - line_h - s, Ui::text_width(&hint, s) + 6.0 * s, line_h, crate::theme::voile(crate::theme::NUIT, 0.6));
        ui.text(ix + 3.0 * s, top - line_h, s, &hint, if unknown { crate::theme::ROUGE } else { crate::theme::DOUX });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(c: &mut Chat, keys: &[KeyCode], text: &str) -> Option<String> {
        let mut inp = Input::default();
        inp.pressed = keys.to_vec();
        inp.text = text.to_string();
        c.keys(&inp, true)
    }

    /// G97 : une ligne coupee garde l'evenement de son morceau sur chacune de ses lignes.
    #[test]
    fn wrapped_events_keep_their_action() {
        let line = format!("voir §a{} fin", shared::texte::event(shared::texte::EV_RUN, "/tp @s 0 0 0", "les trois mots"));
        // Coupee apres « les », la suite reprend l'evenement et la couleur.
        let cut = &line[..line.find(" trois").unwrap()];
        let next = format!("{}  trois mots§}} fin", carry(cut));
        let ev = shared::texte::events(&next);
        assert_eq!(ev, vec![(0, 12, shared::texte::EV_RUN, "/tp @s 0 0 0".to_string())]);
        assert!(next.contains("§a"));
        assert_eq!(shared::texte::strip(&next), "  trois mots fin");
        assert_eq!(last_code("§aab§{r/x§|y"), "§a");
        // Le retour a la ligne garde la ligne entiere quand tout tient.
        assert_eq!(wrap(&line, 1.0, 1000.0).concat(), line);
    }

    #[test]
    fn typing_completing_and_sending() {
        let mut c = Chat { roster: vec!["Aiko".into()], ..Default::default() };
        c.show("/");
        assert_eq!(press(&mut c, &[], "mo"), None);
        // Ce qui commence par « mo », puis ce qui le contient.
        assert_eq!(c.suggestions(true), ["mode", "mode_defaut", "monter", "moi", "pointmonde"]);
        // Tab prend la suggestion choisie ; la fleche du bas passe a la suivante.
        press(&mut c, &[KeyCode::ArrowDown], "");
        press(&mut c, &[KeyCode::ArrowUp], "");
        press(&mut c, &[KeyCode::Tab], "");
        assert_eq!(c.text, "/mode ");
        press(&mut c, &[], "cr");
        press(&mut c, &[KeyCode::Tab], "");
        assert_eq!(c.text, "/mode creatif ");
        // Les selecteurs de Minecraft, puis les joueurs presents.
        assert_eq!(c.suggestions(true), ["@p", "@a", "@r", "@s", "Aiko"]);
        // Entree envoie et ferme.
        assert_eq!(press(&mut c, &[KeyCode::Enter], ""), Some("/mode creatif".to_string()));
        assert!(!c.open && c.text.is_empty());
        // La fleche du haut rappelle la derniere ligne envoyee ; celle du bas revient a une ligne vide.
        c.show("");
        press(&mut c, &[KeyCode::ArrowUp], "");
        assert_eq!(c.text, "/mode creatif");
        press(&mut c, &[KeyCode::ArrowDown], "");
        assert!(c.text.is_empty());
        // Echap ferme sans rien envoyer ; une ligne vide ne s'envoie pas.
        press(&mut c, &[], "salut");
        assert_eq!(press(&mut c, &[KeyCode::Escape], ""), None);
        assert!(!c.open && c.draft.is_empty());
        c.show("");
        assert_eq!(press(&mut c, &[KeyCode::Enter], ""), None);
        // Retour arriere et longueur maximale.
        c.show("abc");
        let mut inp = Input::default();
        inp.backspace = 2;
        c.keys(&inp, true);
        assert_eq!(c.text, "a");
        press(&mut c, &[], &"x".repeat(500));
        assert_eq!(c.text.chars().count(), cmd::MAX_LEN);
    }

    #[test]
    fn drafts_links_and_senders() {
        // G21 : avec l'option, Echap garde le brouillon, qui revient a la reouverture ; Entree l'oublie.
        let mut c = Chat { drafts: true, ..Default::default() };
        c.show("");
        press(&mut c, &[], "a demain");
        press(&mut c, &[KeyCode::Escape], "");
        assert!(!c.open && c.text.is_empty());
        c.show("");
        assert_eq!(c.text, "a demain");
        assert_eq!(press(&mut c, &[KeyCode::Enter], ""), Some("a demain".to_string()));
        c.show("");
        assert!(c.text.is_empty());
        // Un brouillon de commande ne revient que sur « / ».
        press(&mut c, &[], "/heure");
        press(&mut c, &[KeyCode::Escape], "");
        c.show("/");
        assert_eq!(c.text, "/heure");
        assert_eq!(find_link("voir https://epicube.ch/craft. merci"), Some((5, "https://epicube.ch/craft")));
        assert_eq!(find_link("http:// rien"), None);
        assert_eq!(sender("<Ren> bonjour", chat::SAY), Some("Ren"));
        assert_eq!(sender("* Ren salue", chat::SAY), Some("Ren"));
        assert_eq!(sender("Ren vous chuchote : la", chat::WHISPER), Some("Ren"));
        assert_eq!(sender("Ren a rejoint la partie", chat::INFO), None);
    }

    #[test]
    fn log_is_bounded_and_wraps() {
        let mut c = Chat::default();
        for i in 0..150 {
            c.push(format!("ligne {i}"), chat::SAY);
        }
        assert_eq!(c.log.len(), KEPT);
        assert_eq!(c.log.last().unwrap().0, "ligne 149");
        c.tick(3.0);
        assert!(c.log.iter().all(|l| l.2 == 3.0));
        // Le retour a la ligne ne perd aucun mot (la largeur des lettres depend de la police, absente ici).
        let text = "un message assez long pour devoir passer a la ligne plusieurs fois de suite";
        let joined: Vec<String> = wrap(text, 1.0, 120.0).iter().flat_map(|l| l.split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect();
        assert_eq!(joined.join(" "), text);
    }
}
