//! Les parametres : la barre de droite donne les rubriques, la page de gauche les lignes de celle que l'on a choisie. Une ligne dit ce
//! qu'elle regle et porte sa commande : un interrupteur, une glissiere, deux fleches ou un bouton. La recherche fouille toutes les rubriques.
use crate::lettres::Icone;
use crate::menu::{coupe, name_char, seed_char, type_into, Action, W};
use crate::theme::*;
use crate::ui::Ui;
use crate::{Input, Screen, Shell};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Jeu,
    Image,
    Rendu,
    Performances,
    Son,
    Commandes,
    Manette,
    Chat,
    Accessibilite,
    Extensions,
    Mods,
    Packs,
    Skin,
    Terre,
}

pub const PAGES: [(Page, &str, Icone); 14] = [
    (Page::Jeu, "Jeu", Icone::Cube),
    (Page::Image, "Image", Icone::Ecran),
    (Page::Rendu, "Lumière et textures", Icone::Etincelle),
    (Page::Performances, "Performances", Icone::Courbe),
    (Page::Son, "Son", Icone::Son),
    (Page::Commandes, "Clavier et souris", Icone::Clavier),
    (Page::Manette, "Manette", Icone::Manette),
    (Page::Chat, "Chat", Icone::Bulle),
    (Page::Accessibilite, "Accessibilité", Icone::Oeil),
    (Page::Skin, "Personnage", Icone::Joueur),
    (Page::Extensions, "Extensions", Icone::Extensions),
    (Page::Mods, "Mods", Icone::Atelier),
    (Page::Packs, "Packs de ressources", Icone::Palette),
    (Page::Terre, "Données de la Terre", Icone::Globe),
];

/// Ou en est une liste qui defile : de combien elle est descendue, et la hauteur de ce qu'elle contient (pixels).
#[derive(Clone, Copy, Default, Debug)]
pub struct Defile {
    pub y: f32,
    pub haut: f32,
}

/// La hauteur d'une ligne (points).
pub const RANG: f32 = 22.0;

/// Une liste de lignes qui defile.
pub(crate) struct Liste<'l, 'u> {
    pub(crate) wd: &'l mut W<'u>,
    pub(crate) x: f32,
    pub(crate) w: f32,
    haut: f32,
    bas: f32,
    y: f32,
    depart: f32,
    marque: usize,
    souris: (f32, f32),
    cherche: String,
    titre: Option<String>,
    tenu: &'l mut Option<String>,
    defile: &'l mut Defile,
    /// Combien de lignes repondent a la recherche.
    pub(crate) vues: usize,
}

impl<'l, 'u> Liste<'l, 'u> {
    pub(crate) fn neuve(wd: &'l mut W<'u>, inp: &Input, [x, y, w, h]: [f32; 4], defile: &'l mut Defile, tenu: &'l mut Option<String>, cherche: &str) -> Liste<'l, 'u> {
        let souris = wd.mouse;
        let dedans = wd.over(x, y, w + 12.0 * wd.s, h);
        if dedans && inp.scroll != 0.0 {
            defile.y -= inp.scroll * 3.0 * RANG * wd.s;
        }
        defile.y = defile.y.clamp(0.0, (defile.haut - h).max(0.0)).round();
        if !wd.down {
            *tenu = None;
        }
        // Hors de la liste, rien ne repond.
        if !dedans {
            wd.mouse = (-1e6, -1e6);
        }
        let marque = wd.ui.v.len();
        Liste { x, w, haut: y, bas: y + h, y: y - defile.y, depart: y - defile.y, marque, souris, cherche: shared::commands::plain(cherche.trim()), titre: None, tenu, defile, vues: 0, wd }
    }
    /// Le titre des lignes qui suivent ; il ne se montre que si l'une d'elles se montre.
    pub(crate) fn titre(&mut self, t: &str) {
        self.titre = Some(t.into());
    }
    fn garde(&self, nom: &str) -> bool {
        self.cherche.is_empty() || shared::commands::plain(&crate::langue::tr(nom)).contains(&self.cherche)
    }
    /// La place d'une ligne haute de `h` points ; rien si elle ne se voit pas.
    pub(crate) fn place(&mut self, nom: &str, h: f32) -> Option<[f32; 4]> {
        if !self.garde(nom) {
            return None;
        }
        let s = self.wd.s;
        if let Some(t) = self.titre.take() {
            if self.y > self.depart {
                self.y += 10.0 * s;
            }
            if self.y + 12.0 * s > self.haut && self.y < self.bas {
                self.wd.ui.gras(self.x + 2.0 * s, self.y, s, &t, DOUX);
            }
            self.y += 14.0 * s;
        }
        self.vues += 1;
        let r = [self.x, self.y, self.w, h * s];
        self.y += (h + 2.0) * s;
        (r[1] + r[3] > self.haut && r[1] < self.bas).then_some(r)
    }
    /// Le fond d'une ligne et son nom ; rend ou commence sa commande.
    fn rang(&mut self, nom: &str, dit: &str) -> Option<([f32; 4], f32)> {
        let r = self.place(nom, RANG)?;
        let s = self.wd.s;
        let sur = self.wd.over(r[0], r[1], r[2], r[3]);
        self.wd.ui.rond(r[0], r[1], r[2], r[3], 5.0 * s, voile(if sur { TITRE } else { PANNEAU }, 0.92));
        let droite = (r[2] * 0.45).max(150.0 * s).min(r[2] * 0.6);
        let t = coupe(&crate::langue::tr(nom), r[2] - droite - 16.0 * s, s);
        self.wd.ui.text(r[0] + 10.0 * s, r[1] + 7.0 * s, s, &t, TEXTE);
        if sur {
            crate::narrateur::hover(&if dit.is_empty() { nom.to_string() } else { format!("{nom} : {dit}") });
        }
        Some((r, r[0] + r[2] - droite))
    }
    fn a_droite(&mut self, x: f32, y: f32, t: &str, c: Coul) {
        let t = crate::langue::valeur(t);
        self.wd.ui.text(x - Ui::text_width(&t, self.wd.s), y, self.wd.s, &t, c);
    }

    pub(crate) fn oui(&mut self, nom: &str, v: &mut bool) -> bool {
        let Some((r, _)) = self.rang(nom, if *v { "oui" } else { "non" }) else { return false };
        let s = self.wd.s;
        let mut a = *v;
        // Toute la ligne repond.
        let clic = self.wd.click && self.wd.over(r[0], r[1], r[2], r[3]);
        self.wd.switch(r[0] + r[2] - 34.0 * s, r[1] + 5.0 * s, &mut a);
        if clic {
            *v = !*v;
            crate::audio::play("clic", 0.6);
        }
        clic
    }
    /// Une glissiere de `min` a `max`, par pas de `pas` ; `dit` : la valeur en mots.
    pub(crate) fn glisse(&mut self, nom: &str, dit: &str, v: &mut f32, [min, max, pas]: [f32; 3]) -> bool {
        let Some((r, x0)) = self.rang(nom, dit) else { return false };
        let s = self.wd.s;
        let place = 62.0 * s;
        let (x, w) = (x0, r[0] + r[2] - x0 - place - 10.0 * s);
        let milieu = r[1] + r[3] / 2.0;
        if self.wd.click && self.wd.over(x - 6.0 * s, r[1], w + 12.0 * s, r[3]) {
            *self.tenu = Some(nom.into());
        }
        let avant = *v;
        if self.tenu.as_deref() == Some(nom) {
            let t = ((self.souris.0 - x) / w).clamp(0.0, 1.0);
            *v = (((min + t * (max - min)) / pas).round() * pas).clamp(min, max);
        }
        let t = ((*v - min) / (max - min)).clamp(0.0, 1.0);
        let e = 3.0 * s;
        self.wd.ui.rond(x, milieu - e / 2.0, w, e, e / 2.0, CREUX);
        self.wd.ui.rond(x, milieu - e / 2.0, (w * t).max(e), e, e / 2.0, BLEU);
        let d = 10.0 * s;
        self.wd.ui.rond(x + (w - d) * t, milieu - d / 2.0, d, d, d / 2.0, TEXTE);
        self.a_droite(r[0] + r[2] - 10.0 * s, r[1] + 7.0 * s, dit, DOUX);
        (*v - avant).abs() > 1e-6
    }
    /// Une part, de rien a tout, par pas de cinq pour cent ; `rien` : le mot du zero.
    pub(crate) fn part(&mut self, nom: &str, rien: &str, v: &mut f32) -> bool {
        let dit = if *v <= 0.0 && !rien.is_empty() { rien.to_string() } else { format!("{:.0} %", *v * 100.0) };
        self.glisse(nom, &dit, v, [0.0, 1.0, 0.05])
    }
    pub(crate) fn entier(&mut self, nom: &str, dit: &str, v: &mut i32, min: i32, max: i32) -> bool {
        let mut f = *v as f32;
        let c = self.glisse(nom, dit, &mut f, [min as f32, max as f32, 1.0]);
        *v = f.round() as i32;
        c
    }
    /// Deux fleches autour d'une valeur : -1, 0 ou 1.
    pub(crate) fn fleches(&mut self, nom: &str, dit: &str) -> i32 {
        let Some((r, x)) = self.rang(nom, dit) else { return 0 };
        let s = self.wd.s;
        let (w, b) = (r[0] + r[2] - x - 4.0 * s, 18.0 * s);
        let y = r[1] + 2.0 * s;
        let mut n = 0;
        for (q, icone, sens) in [(x, Icone::Gauche, -1), (x + w - b, Icone::Droite, 1)] {
            let sur = self.wd.over(q, y, b, b);
            self.wd.ui.rond(q, y, b, b, 5.0 * s, if sur { SURVOL } else { BOUTON });
            self.wd.ui.icone(q + 4.0 * s, y + 4.0 * s, 10.0 * s, icone, TEXTE);
            if sur && self.wd.click {
                n = sens;
            }
        }
        let t = coupe(&crate::langue::valeur(dit), w - 2.0 * b - 4.0 * s, s);
        self.wd.ui.text((x + (w - Ui::text_width(&t, s)) / 2.0).floor(), r[1] + 7.0 * s, s, &t, TEXTE);
        if n == 0 && self.wd.click && self.wd.over(x + b, y, w - 2.0 * b, b) {
            n = 1;
        }
        if n != 0 {
            crate::audio::play("clic", 0.6);
        }
        n
    }
    /// Une valeur parmi quelques-unes.
    pub(crate) fn parmi(&mut self, nom: &str, noms: &[&str], v: &mut u8) -> bool {
        let n = noms.len() as i32;
        let ici = (*v as i32).min(n - 1);
        let pas = self.fleches(nom, noms[ici as usize]);
        *v = (ici + pas).rem_euclid(n) as u8;
        pas != 0
    }
    /// Un bouton au bout de la ligne.
    pub(crate) fn bouton(&mut self, nom: &str, texte: &str) -> bool {
        let Some((r, _)) = self.rang(nom, "") else { return false };
        let s = self.wd.s;
        let w = (Ui::text_width(texte, s) + 20.0 * s).max(70.0 * s);
        self.wd.button(r[0] + r[2] - w - 3.0 * s, r[1] + 3.0 * s, w, 16.0 * s, texte)
    }
    /// Une touche a choisir : vrai quand on clique dessus.
    pub(crate) fn touche(&mut self, nom: &str, texte: &str, attend: bool, conflit: bool) -> bool {
        let Some((r, _)) = self.rang(nom, texte) else { return false };
        let s = self.wd.s;
        let w = 100.0 * s;
        let q = [r[0] + r[2] - w - 3.0 * s, r[1] + 3.0 * s, w, 16.0 * s];
        let sur = self.wd.over(q[0], q[1], q[2], q[3]);
        self.wd.ui.rond(q[0], q[1], q[2], q[3], 4.0 * s, if attend { BLEU } else if sur { SURVOL } else { CREUX });
        self.wd.ui.contour(q[0], q[1], q[2], q[3], 4.0 * s, (s * 0.5).max(1.0), if attend { BLEU } else { FILET });
        self.wd.label(q[0], q[1], q[2], q[3], if attend { "Appuyez..." } else { texte }, if conflit && !attend { ROUGE } else { TEXTE });
        let clic = sur && self.wd.click;
        if clic {
            crate::audio::play("clic", 0.6);
        }
        clic
    }
    /// Un champ a remplir ; vrai si l'on vient de cliquer dedans.
    pub(crate) fn champ(&mut self, nom: &str, v: &str, ici: bool, clin: bool) -> bool {
        let Some((r, x)) = self.rang(nom, v) else { return false };
        let s = self.wd.s;
        self.wd.field(x, r[1] + 3.0 * s, r[0] + r[2] - x - 3.0 * s, 16.0 * s, "", v, ici, clin)
    }
    /// Ce que l'on a, en clair.
    pub(crate) fn dit(&mut self, nom: &str, v: &str) {
        if let Some((r, _)) = self.rang(nom, v) {
            let s = self.wd.s;
            self.a_droite(r[0] + r[2] - 10.0 * s, r[1] + 7.0 * s, v, DOUX);
        }
    }
    /// Une phrase, sur ce qu'il faut de lignes ; elle ne se cherche pas.
    pub(crate) fn note(&mut self, t: &str, c: Coul) {
        if !self.cherche.is_empty() {
            return;
        }
        let s = self.wd.s;
        self.y += 3.0 * s;
        for l in crate::chatbox::wrap(&crate::langue::tr(t), s, self.w - 8.0 * s) {
            if self.y + 10.0 * s > self.haut && self.y < self.bas {
                self.wd.ui.text(self.x + 2.0 * s, self.y, s, &l, c);
            }
            self.y += 11.0 * s;
        }
        self.y += 3.0 * s;
    }
    /// Une carte haute : un nom, une phrase, et de la place a droite. Rend la carte.
    pub(crate) fn carte(&mut self, nom: &str, texte: &str, place: f32, vif: bool) -> Option<[f32; 4]> {
        let r = self.place(nom, 34.0)?;
        let s = self.wd.s;
        let sur = self.wd.over(r[0], r[1], r[2], r[3]);
        self.wd.ui.rond(r[0], r[1], r[2], r[3], 6.0 * s, voile(if sur { TITRE } else { PANNEAU }, 0.92));
        let large = r[2] - place - 20.0 * s;
        self.wd.ui.gras(r[0] + 10.0 * s, r[1] + 6.0 * s, s, &coupe(&crate::langue::tr(nom), large * 0.94, s), if vif { TEXTE } else { DOUX });
        self.wd.ui.text(r[0] + 10.0 * s, r[1] + 19.0 * s, s, &coupe(&crate::langue::tr(texte), large, s), DOUX);
        Some(r)
    }
    /// La fin de la liste : ce qui deborde se coupe, et la barre dit ou l'on en est.
    pub(crate) fn fin(self) {
        let (s, h) = (self.wd.s, self.bas - self.haut);
        self.wd.ui.rogner(self.marque, [self.x - 2.0 * s, self.haut - 3.0 * s, self.w + 4.0 * s, h + 3.0 * s]);
        self.wd.mouse = self.souris;
        self.defile.haut = self.y - self.depart + 4.0 * s;
        if self.defile.haut > h + 1.0 {
            let max = self.defile.haut - h;
            let (x, w) = (self.x + self.w + 6.0 * s, 3.0 * s);
            let l = (h * h / self.defile.haut).max(16.0 * s);
            if self.wd.click && self.wd.over(x - 3.0 * s, self.haut, w + 6.0 * s, h) {
                *self.tenu = Some("defile".into());
            }
            let tenu = self.tenu.as_deref() == Some("defile");
            if tenu {
                self.defile.y = (max * ((self.souris.1 - self.haut - l / 2.0) / (h - l)).clamp(0.0, 1.0)).round();
            }
            self.wd.ui.rond(x, self.haut, w, h, w / 2.0, voile(CREUX, 0.6));
            self.wd.ui.rond(x, self.haut + (h - l) * (self.defile.y / max).min(1.0), w, l, w / 2.0, if tenu { TEXTE } else { PALE });
        }
    }
}

/// Va a cette rubrique.
pub fn aller(sh: &mut Shell, p: Page) {
    if sh.rubrique == Page::Skin && p != Page::Skin {
        sh.close_skin();
    }
    (sh.library, sh.ext_page, sh.packs_page) = (None, None, None);
    (sh.rebinding, sh.rebinding_ext, sh.rebind_mod, sh.pad_rebinding) = (None, None, None, None);
    sh.rubrique = p;
    sh.reglage_defile = Defile::default();
    sh.reglage_cherche.clear();
    sh.field = 0;
    sh.status = None;
    match p {
        Page::Skin => sh.skin = Some(crate::skin::Editor::open()),
        Page::Extensions => sh.ext_page = Some(crate::extensions::Page::open()),
        Page::Mods => sh.library = Some(crate::library::Library::open()),
        Page::Packs => sh.packs_page = Some(crate::packs::Page::open()),
        _ => {}
    }
}

/// La barre des rubriques, a droite.
pub(crate) fn rubriques(sh: &mut Shell, wd: &mut W, w: f32, h: f32) {
    let s = wd.s;
    let x = w - BARRE * s;
    crate::accueil::fond_de_barre(wd, x, w, h);
    if crate::accueil::retour(wd, x + 8.0 * s, 10.0 * s) {
        quitter(sh);
        return;
    }
    wd.ui.gras(x + 34.0 * s, 15.0 * s, 1.2 * s, "Paramètres", TEXTE);
    let en_jeu = sh.game.is_some();
    let l: Vec<_> = PAGES.iter().filter(|p| !(en_jeu && p.0 == Page::Mods)).collect();
    let y0 = 38.0 * s;
    let pas = ((h - y0 - 6.0 * s) / l.len() as f32).min(24.0 * s).floor();
    for (k, (p, nom, icone)) in l.into_iter().enumerate() {
        let ici = sh.rubrique == *p && sh.reglage_cherche.is_empty();
        if crate::accueil::entree(wd, x + 8.0 * s, y0 + k as f32 * pas, (BARRE - 16.0) * s, pas - 2.0 * s, *icone, nom, ici) {
            aller(sh, *p);
        }
    }
}

pub fn quitter(sh: &mut Shell) {
    let p = Page::Jeu;
    aller(sh, p);
    sh.screen = if sh.screen == Screen::PauseSettings { Screen::Pause } else { Screen::Title };
}

/// La page de la rubrique, dans les `w` pixels a gauche de la barre.
pub(crate) fn dessiner(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), clin: bool) -> Action {
    let s = wd.s;
    let marge = 20.0 * s;
    let zone = [marge, 44.0 * s, w - 2.0 * marge, h - 52.0 * s];
    let nom = PAGES.iter().find(|p| p.0 == sh.rubrique).map_or("", |p| p.1);
    let cherche = !sh.reglage_cherche.is_empty();
    wd.ui.title(marge, 14.0 * s, 1.8 * s, if cherche { "Recherche" } else { nom }, TEXTE);
    // Ce qui a son propre ecran.
    match sh.rubrique {
        Page::Skin if !cherche => return skin(sh, wd, inp, zone),
        Page::Terre if !cherche => {
            crate::carte::credits(wd, inp, zone, &mut sh.reglage_defile, &mut sh.reglage_tenu);
            return Action::None;
        }
        Page::Extensions if !cherche => return extensions(sh, wd, inp, zone),
        Page::Mods if !cherche => return mods(sh, wd, inp, zone),
        Page::Packs if !cherche => return packs(sh, wd, inp, zone),
        _ => {}
    }
    // La recherche, en haut a droite : elle prend le clavier des que l'on y clique.
    let lc = 150.0 * s;
    let cx = marge + zone[2] - lc;
    if wd.field(cx, 16.0 * s, lc, 18.0 * s, "", &sh.reglage_cherche, sh.field == 7, clin) {
        sh.field = 7;
    } else if wd.click && sh.field == 7 {
        sh.field = 0;
    }
    if sh.reglage_cherche.is_empty() && sh.field != 7 {
        wd.ui.icone(cx + 5.0 * s, 20.0 * s, 10.0 * s, Icone::Loupe, PALE);
        wd.ui.text(cx + 19.0 * s, 21.0 * s, s, "Rechercher", PALE);
    }
    if sh.field == 7 && sh.rebinding.is_none() && sh.rebinding_ext.is_none() {
        let avant = sh.reglage_cherche.clone();
        type_into(&mut sh.reglage_cherche, inp, 24, seed_char);
        if avant != sh.reglage_cherche {
            sh.reglage_defile = Defile::default();
        }
    }
    choisir_une_touche(sh, inp);
    let mots = sh.reglage_cherche.clone();
    let mut defile = sh.reglage_defile;
    let mut tenu = sh.reglage_tenu.take();
    let mut action = Action::None;
    {
        let mut l = Liste::neuve(wd, inp, zone, &mut defile, &mut tenu, &mots);
        let pages: Vec<Page> = if cherche { vec![Page::Jeu, Page::Image, Page::Rendu, Page::Performances, Page::Son, Page::Commandes, Page::Manette, Page::Chat, Page::Accessibilite] } else { vec![sh.rubrique] };
        for p in pages {
            match p {
                Page::Jeu => jeu(sh, &mut l, inp, clin, &mut action),
                Page::Image => image(sh, &mut l),
                Page::Rendu => rendu(sh, &mut l),
                Page::Performances => performances(sh, &mut l),
                Page::Son => son(sh, &mut l),
                Page::Commandes => commandes(sh, &mut l),
                Page::Manette => manette(sh, &mut l),
                Page::Chat => chat(sh, &mut l),
                Page::Accessibilite => accessibilite(sh, &mut l),
                _ => {}
            }
        }
        if l.vues == 0 {
            l.cherche.clear();
            l.note("Aucun réglage ne correspond.", DOUX);
        }
        l.fin();
    }
    (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
    action
}

fn jeu(sh: &mut Shell, l: &mut Liste, inp: &Input, clin: bool, action: &mut Action) {
    let en_jeu = sh.game.is_some();
    l.titre("Joueur");
    if let Some(a) = &sh.account {
        l.dit("Compte", &a.name);
    } else if !en_jeu {
        if l.champ("Pseudo", &sh.settings.name.clone(), sh.field == 2, clin) {
            sh.field = 2;
        }
        if sh.field == 2 {
            type_into(&mut sh.settings.name, inp, 16, name_char);
        }
    }
    let st = &mut sh.settings;
    let langues: Vec<&str> = crate::langue::LANGS.iter().map(|x| x.1).collect();
    l.parmi("Langue", &langues, &mut st.lang);
    l.titre("Partie");
    if let Some(g) = sh.game.as_mut() {
        if l.fleches("Difficulté", shared::rules::difficulty_name(g.rules.difficulty)) != 0 {
            g.cycle_difficulty();
        }
    }
    l.oui("Saut automatique", &mut st.auto_jump);
    l.oui("Tourner avec le wagonnet", &mut st.rotate_cart);
    l.oui("Onglet des objets d'opérateur", &mut st.op_tab);
    l.oui("Enregistrer mes parties", &mut st.record);
    l.titre("Affichage en jeu");
    l.oui("Mini-carte", &mut st.minicarte);
    if st.minicarte {
        l.parmi("Portée de la mini-carte", &["64 blocs", "128 blocs", "256 blocs"], &mut st.minicarte_portee);
        l.oui("Coordonnées sous la mini-carte", &mut st.minicarte_lieu);
    }
    l.parmi("Indicateur d'attaque", &["sous le viseur", "à côté de la barre", "aucun"], &mut st.attack_indicator);
    l.oui("Infos de débogage réduites", &mut st.reduced_info);
    let dit = format!("{:.1} s", 5.0 * st.toast_time);
    l.glisse("Durée des notifications", &dit, &mut st.toast_time, [0.5, 10.0, 0.1]);
    l.titre("Ressources");
    if l.bouton("Exporter les images et les sons du jeu", "Exporter") {
        *action = Action::Export;
    }
    if l.bouton("Relire les images et les sons", "Recharger") {
        *action = Action::Reload;
    }
    if let Some(m) = &sh.status {
        l.note(m, VERT);
    }
}

fn image(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Écran");
    l.oui("Plein écran", &mut st.fullscreen);
    let modes = crate::video_modes();
    let n = modes.len() as i32;
    let nom = match modes.get(st.fs_mode.max(0) as usize) {
        Some(m) if st.fs_mode >= 0 => format!("{} × {}, {} Hz", m[0], m[1], (m[2] + 500) / 1000),
        _ => "actuelle".to_string(),
    };
    let pas = l.fleches("Définition en plein écran", &nom);
    st.fs_mode = (st.fs_mode.clamp(-1, n - 1) + 1 + pas).rem_euclid(n + 1) - 1;
    l.oui("Synchro verticale", &mut st.vsync);
    let mut gui = st.gui as i32;
    let dit = if gui == 0 { "auto".to_string() } else { format!("× {gui}") };
    l.entier("Taille de l'interface", &dit, &mut gui, 0, 4);
    st.gui = gui as u32;
    l.titre("Vue");
    let dit = format!("{:.0}°", st.fov);
    l.glisse("Champ de vision", &dit, &mut st.fov, [30.0, 110.0, 1.0]);
    let dit = if st.brightness <= 0.0 { "sombre".to_string() } else if st.brightness >= 1.0 { "lumineuse".to_string() } else { format!("{:.0} %", st.brightness * 100.0) };
    l.glisse("Luminosité", &dit, &mut st.brightness, [0.0, 1.0, 0.05]);
    l.oui("Balancement de la caméra", &mut st.bobbing);
    l.titre("Distance");
    let dit = format!("{} chunks", st.view);
    l.entier("Distance de vue", &dit, &mut st.view, 2, 128);
    // De 64 chunks au monde entier, chaque cran double la portee.
    let mut cran = if st.far_view < 64 { 0 } else { (st.far_view as f32 / 64.0).log2().round() as i32 + 1 };
    let dit = match st.far_view {
        f if f <= st.view => "non".to_string(),
        f if f as i64 >= crate::lointain::MAX_CHUNKS => "le monde entier".to_string(),
        f => format!("{f} chunks"),
    };
    if l.entier("Terrain lointain", &dit, &mut cran, 0, 17) {
        st.far_view = if cran <= 0 { 0 } else { 64 << (cran - 1).min(16) };
    }
    let dit = format!("{:.0} %", st.entity_distance * 100.0);
    l.glisse("Distance des entités", &dit, &mut st.entity_distance, [0.5, 5.0, 0.25]);
    l.titre("Ciel");
    let mut nuages = if !st.clouds { 0 } else if st.cloud_fast { 1 } else if st.vol_clouds { 3 } else { 2 };
    if l.parmi("Nuages", &["non", "rapides", "détaillés", "en volume"], &mut nuages) {
        (st.clouds, st.cloud_fast, st.vol_clouds) = (nuages > 0, nuages == 1, nuages == 3);
    }
    if st.clouds {
        let dit = format!("{} chunks", st.cloud_dist);
        l.entier("Distance des nuages", &dit, &mut st.cloud_dist, 2, 128);
    }
}

fn rendu(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Lumière");
    l.parmi("Ombres du soleil", &["non", "fines", "très fines"], &mut st.sun_shadows);
    l.oui("Rayons du soleil", &mut st.god_rays);
    l.part("Halo des lumières", "non", &mut st.bloom);
    l.oui("Lissage de la lumière", &mut st.smooth_light);
    l.part("Aplats de lumière", "non", &mut st.light_steps);
    l.part("Ombres des coins", "non", &mut st.corner_shadows);
    l.oui("Ombres des créatures", &mut st.entity_shadows);
    l.oui("Ambiance des régions", &mut st.grading);
    l.titre("Textures");
    let avant = st.tex_res.min(3);
    let mut r = avant;
    l.parmi("Résolution des textures", &["16 × 16", "32 × 32", "64 × 64", "128 × 128"], &mut r);
    st.tex_res = r;
    if (st.tex_res == crate::texres::HD) != (crate::texres::scale() == 2) {
        l.note("Relancez le jeu pour appliquer cette résolution.", JAUNE);
    }
    l.oui("Variantes des blocs", &mut st.variants);
    l.part("Relief des blocs", "non", &mut st.relief);
    if st.relief > 0.0 {
        l.parmi("Forme du relief", &["simple", "profond", "profond, avec ombres"], &mut st.relief_mode);
    }
    l.part("Arêtes adoucies", "non", &mut st.bevel);
    l.oui("Vitres raccordées", &mut st.connected_glass);
    l.oui("Contours à l'encre", &mut st.ink);
    l.titre("Nature");
    l.parmi("Eau", &["simple", "vagues et reflets", "profonde"], &mut st.water);
    l.oui("Touffes d'herbe", &mut st.tufts);
    l.oui("Feuilles découpées", &mut st.cutout_leaves);
    if st.cutout_leaves {
        l.parmi("Faces entre les feuilles", &["toutes", "cachées", "creux"], &mut st.leaf_faces);
    }
    let mut b = st.biome_blend as i32;
    let dit = if b == 0 { "non".to_string() } else { format!("{0} × {0}", 2 * b + 1) };
    l.entier("Mélange des biomes", &dit, &mut b, 0, 7);
    st.biome_blend = b as u8;
    l.titre("Netteté");
    l.oui("Anticrénelage (FXAA)", &mut st.fxaa);
    l.oui("Arêtes lissées (MSAA 4×)", &mut st.msaa);
    l.parmi("Filtrage des textures", &["aucun", "RGSS", "anisotrope"], &mut st.filtering);
    if st.filtering == 2 {
        let mut a = st.aniso as i32;
        let dit = format!("× {}", 1u32 << st.aniso);
        l.entier("Anisotropie", &dit, &mut a, 1, 3);
        st.aniso = a as u8;
    }
    let mut m = st.mipmaps as i32;
    let dit = m.to_string();
    l.entier("Niveaux de mipmap", &dit, &mut m, 0, 4);
    st.mipmaps = m as u8;
    l.oui("Transparence améliorée", &mut st.improved_transparency);
}

fn performances(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Qualité");
    let p = st.preset();
    let pas = l.fleches("Préréglage graphique", crate::settings::PRESETS[p as usize]);
    if pas != 0 {
        st.apply_preset(((p.min(2) as i32 + pas).rem_euclid(3)) as u8);
    }
    const RES: [u32; 5] = [0, 1, 100, 75, 50];
    let i = RES.iter().position(|r| *r == st.res as u32).unwrap_or(0) as i32;
    let dit = match st.res {
        0 => "auto".to_string(),
        1 => "dynamique".to_string(),
        r => format!("{r} %"),
    };
    let pas = l.fleches("Résolution du rendu", &dit);
    st.res = RES[(i + pas).rem_euclid(5) as usize] as _;
    if cfg!(target_os = "macos") {
        l.oui("Interface basse résolution", &mut st.lowres);
    }
    l.parmi("Particules", &["toutes", "réduites", "minimales"], &mut st.particles);
    let dit = if st.chunk_fade <= 0.0 { "aucun".to_string() } else { format!("{:.2} s", st.chunk_fade) };
    l.glisse("Fondu des chunks", &dit, &mut st.chunk_fade, [0.0, 1.5, 0.25]);
    l.titre("Images par seconde");
    const CAPS: [u32; 6] = [30, 60, 120, 144, 240, 0];
    let i = CAPS.iter().position(|r| *r == st.fps_max as u32).unwrap_or(5) as i32;
    let dit = if st.fps_max == 0 { "aucune".to_string() } else { format!("{} i/s", st.fps_max) };
    let pas = l.fleches("Limite", &dit);
    st.fps_max = CAPS[(i + pas).rem_euclid(6) as usize] as _;
    let mut v = st.precise_pacing as u8;
    if l.parmi("Rythme des images", &["efficace", "précis"], &mut v) {
        st.precise_pacing = v == 1;
    }
    let mut v = st.idle_afk as u8;
    if l.parmi("Sans activité", &["10 i/s si cachée", "30 puis 10 i/s"], &mut v) {
        st.idle_afk = v == 1;
    }
    l.oui("Économie de batterie", &mut st.battery);
    l.titre("Monde");
    let dit = format!("{} chunks", st.sim_distance);
    l.entier("Distance de simulation", &dit, &mut st.sim_distance, 5, 32);
    l.parmi("Créatures sur plusieurs cœurs", &["non", "auto", "oui"], &mut st.tick_shared);
}

fn son(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Volumes");
    l.part("Volume général", "", &mut st.vol_master);
    l.part("Musique", "", &mut st.vol_music);
    for (i, v) in st.vol_cats.iter_mut().enumerate() {
        l.part(crate::audio::CATS[i].2, "", v);
    }
    l.part("Ambiance", "", &mut st.vol_ambience);
    l.part("Voix des joueurs", "", &mut st.vol_voice);
    l.titre("Écoute");
    let mut all = vec![String::new()];
    if !st.sound_device.is_empty() {
        all.push(st.sound_device.clone());
    }
    let dit = if st.sound_device.is_empty() { "par défaut".to_string() } else { st.sound_device.clone() };
    let pas = l.fleches("Sortie du son", &dit);
    if pas != 0 {
        all.truncate(1);
        all.extend(crate::audio::devices());
        let at = all.iter().position(|d| *d == st.sound_device).unwrap_or(0) as i32;
        st.sound_device = all[(at + pas).rem_euclid(all.len() as i32) as usize].clone();
    }
    l.oui("Audio directionnel", &mut st.directional);
    l.oui("Sous-titres", &mut st.subtitles);
    l.parmi("Fréquence de la musique", &["ordinaire", "fréquente", "continue"], &mut st.music_freq);
    l.parmi("Nom du morceau", &["jamais", "au menu de pause", "au menu et en jeu"], &mut st.music_toast);
    l.titre("Micro");
    // Dans l'ordre : coupe, appuyer pour parler, declenchement a la voix, ouvert en permanence.
    let ordre = [0u8, 1, 2, 3];
    let mut m = ordre.iter().position(|x| *x == st.mic).unwrap_or(0) as u8;
    if l.parmi("Micro", &["coupé", "touche pour parler", "à la voix", "toujours ouvert"], &mut m) {
        st.mic = ordre[m as usize];
        sh.mic_error = None;
    }
    if st.mic == 2 {
        let mut v = ((st.mic_gate - 0.002) / 0.098).clamp(0.0, 1.0);
        l.part("Seuil de la voix", "", &mut v);
        st.mic_gate = 0.002 + v * 0.098;
    }
    if st.mic != 0 {
        l.oui("S'entendre (test du micro)", &mut sh.mic_echo);
        let (level, live) = sh.mic.as_ref().map_or((0.0, false), |m| ((m.level() * 6.0).min(1.0), m.talking()));
        if let Some((r, x)) = l.rang("Niveau", "") {
            let s = l.wd.s;
            let (w, e) = (r[0] + r[2] - x - 10.0 * s, 4.0 * s);
            l.wd.ui.rond(x, r[1] + 9.0 * s, w, e, e / 2.0, CREUX);
            l.wd.ui.rond(x, r[1] + 9.0 * s, (w * level).max(e), e, e / 2.0, if live { VERT } else { PALE });
        }
        match (&sh.mic_error, &sh.mic) {
            (Some(e), _) => l.note(&format!("Micro indisponible : {e}"), ROUGE),
            (None, Some(m)) => l.dit("Appareil", &m.device.clone()),
            _ => {}
        }
    } else {
        sh.mic_echo = false;
    }
}

/// La touche enfoncee va a l'action qui l'attend ; un modificateur seul attend d'etre lache.
fn choisir_une_touche(sh: &mut Shell, inp: &Input) {
    use crate::controls;
    if let Some(index) = sh.pad_rebinding {
        if let Some(b) = sh.pad.caught.take() {
            sh.settings.pad.set(index, Some(b));
            sh.pad_rebinding = None;
        } else if inp.pressed.contains(&winit::keyboard::KeyCode::Delete) || inp.backspace > 0 {
            sh.settings.pad.set(index, None);
            sh.pad_rebinding = None;
        }
    }
    if sh.rebinding.is_none() && sh.rebinding_ext.is_none() {
        return;
    }
    let mods = controls::held_mods(&inp.keys);
    let choisie = if let Some(key) = inp.pressed.iter().copied().find(|k| controls::bindable(*k) && !controls::is_modifier(*k)) {
        Some((key, mods))
    } else if let Some(m) = inp.pressed.iter().copied().find(|k| controls::is_modifier(*k)) {
        sh.rebind_mod = Some(m);
        None
    } else {
        sh.rebind_mod.filter(|m| !inp.keys.contains(m)).map(|m| (m, 0))
    };
    let Some((key, mods)) = choisie else { return };
    let lettre = inp.typed.iter().find(|t| t.0 == key).map(|t| t.1.as_str());
    if let Some(index) = sh.rebinding {
        sh.settings.controls.set_combo(index, key, mods, lettre);
    } else if let Some((id, k)) = sh.rebinding_ext.clone() {
        crate::extensions::set_ext_key(&mut sh.settings, &id, &k, Some(key));
    }
    (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
}

fn commandes(sh: &mut Shell, l: &mut Liste) {
    use crate::controls::{self, Controls};
    let st = &mut sh.settings;
    l.titre("Souris");
    let dit = format!("{:.0} %", st.sens * 100.0);
    l.glisse("Sensibilité", &dit, &mut st.sens, [0.0, 2.0, 0.05]);
    l.oui("Souris inversée (haut-bas)", &mut st.invert_y);
    l.oui("Souris inversée (gauche-droite)", &mut st.invert_x);
    // La molette : de 0,01 a 10, sur une echelle logarithmique.
    let mut v = st.wheel_sens.max(0.01).log10();
    let dit = format!("{:.2}", st.wheel_sens);
    l.glisse("Sensibilité de la molette", &dit, &mut v, [-2.0, 1.0, 0.01]);
    st.wheel_sens = 10f32.powf(v);
    l.oui("Défilement par crans", &mut st.discrete_scroll);
    if cfg!(target_os = "macos") {
        l.oui("Ctrl + clic = clic droit", &mut st.ctrl_click);
    }
    l.titre("Tenir ou basculer");
    l.oui("S'accroupir : bascule", &mut st.toggle_sneak);
    l.oui("Courir : bascule", &mut st.toggle_sprint);
    l.oui("Attaquer : bascule", &mut st.toggle_attack);
    l.oui("Utiliser : bascule", &mut st.toggle_use);
    let mut n = st.sprint_window as i32;
    let dit = format!("{:.2} s", n as f32 / 20.0);
    l.entier("Double appui pour courir", &dit, &mut n, 0, 10);
    st.sprint_window = n as u8;
    l.titre("Touches");
    let ext_rows = crate::extensions::key_rows(st);
    let ext_keys: Vec<_> = ext_rows.iter().filter_map(|(id, key, _)| crate::extensions::ext_key(st, id, key)).collect();
    for i in 0..controls::COUNT {
        let k = st.controls.raw(i);
        // Une touche donnee a deux choses est ecrite en rouge (les extensions comprises).
        let conflit = st.controls.clash(i) || (st.controls.mods_of(i) == 0 && ext_keys.contains(&k));
        let attend = sh.rebinding == Some(i);
        if l.touche(Controls::title(i), &st.controls.shown(i), attend, conflit) {
            (sh.rebind_mod, sh.rebinding_ext) = (None, None);
            sh.rebinding = if attend { None } else { Some(i) };
        }
    }
    if !ext_rows.is_empty() {
        l.titre("Touches des extensions");
    }
    for (id, key, t) in &ext_rows {
        let k = crate::extensions::ext_key(st, id, key);
        let conflit = k.is_some_and(|k| (0..controls::COUNT).any(|i| st.controls.mods_of(i) == 0 && st.controls.raw(i) == k) || ext_keys.iter().filter(|e| **e == k).count() > 1);
        let attend = sh.rebinding_ext.as_ref().is_some_and(|(a, b)| a == id && b == key);
        let dit = k.map_or_else(|| "aucune".to_string(), controls::place_name);
        if l.touche(t, &dit, attend, conflit) {
            (sh.rebind_mod, sh.rebinding) = (None, None);
            sh.rebinding_ext = if attend { None } else { Some((id.clone(), key.clone())) };
        }
    }
    l.titre("");
    if l.bouton("Remettre les touches d'origine", "Réinitialiser") {
        st.controls.reset();
        (sh.rebinding, sh.rebinding_ext, sh.rebind_mod) = (None, None, None);
    }
}

fn manette(sh: &mut Shell, l: &mut Liste) {
    use crate::pad::{Binds, PAD_COUNT};
    let st = &mut sh.settings;
    l.titre("Manette");
    l.part("Vibrations", "non", &mut st.vibrations);
    l.titre("Boutons");
    for i in 0..PAD_COUNT {
        let attend = sh.pad_rebinding == Some(i);
        if l.touche(Binds::title(i), st.pad.shown(i), attend, st.pad.clash(i)) {
            sh.pad_rebinding = if attend { None } else { Some(i) };
        }
    }
    l.titre("");
    if l.bouton("Remettre les boutons d'origine", "Réinitialiser") {
        st.pad.reset();
        st.vibrations = 1.0;
        sh.pad_rebinding = None;
    }
}

fn chat(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Messages");
    l.parmi("Chat", &["montré", "commandes seulement", "caché"], &mut st.chat_shown);
    l.oui("Couleurs du chat", &mut st.chat_colors);
    l.oui("Liens", &mut st.chat_links);
    l.oui("Confirmer les liens", &mut st.chat_link_prompt);
    l.oui("Masquer les noms correspondants", &mut st.hide_matched);
    l.oui("Seulement le chat signé", &mut st.secure_only);
    l.oui("Brouillon du chat", &mut st.chat_drafts);
    l.titre("Apparence");
    l.part("Taille du texte", "non", &mut st.chat_scale);
    let mut v = st.chat_opacity * 0.9 + 0.1;
    let dit = format!("{:.0} %", v * 100.0);
    if l.glisse("Opacité du chat", &dit, &mut v, [0.1, 1.0, 0.045]) {
        st.chat_opacity = (v - 0.1) / 0.9;
    }
    l.part("Fond des lignes", "non", &mut st.text_bg);
    let px = |v: f32, k: f32, b: f32| format!("{} px", (v * k + b).floor());
    let dit = px(st.chat_width, 280.0, 40.0);
    l.glisse("Largeur", &dit, &mut st.chat_width, [0.0, 1.0, 0.01]);
    let dit = px(st.chat_focused, 160.0, 20.0);
    l.glisse("Hauteur, ouvert", &dit, &mut st.chat_focused, [0.0, 1.0, 0.0125]);
    let dit = px(st.chat_unfocused, 160.0, 20.0);
    l.glisse("Hauteur, fermé", &dit, &mut st.chat_unfocused, [0.0, 1.0, 0.0125]);
    l.part("Interligne", "", &mut st.chat_spacing);
    let dit = if st.chat_delay <= 0.0 { "aucun".to_string() } else { format!("{:.1} s", st.chat_delay) };
    l.glisse("Délai du chat", &dit, &mut st.chat_delay, [0.0, 6.0, 0.1]);
}

fn accessibilite(sh: &mut Shell, l: &mut Liste) {
    let st = &mut sh.settings;
    l.titre("Lecture");
    l.parmi("Narrateur", &crate::narrateur::MODES, &mut st.narrator);
    l.oui("Raccourci du narrateur (Ctrl + B)", &mut st.narrator_hotkey);
    l.oui("Contraste élevé", &mut st.high_contrast);
    l.oui("Contour du bloc contrasté", &mut st.outline);
    let mut v = st.menu_blur as i32;
    let dit = v.to_string();
    l.entier("Flou des menus", &dit, &mut v, 0, 10);
    st.menu_blur = v as u8;
    l.titre("Mouvement");
    l.part("Distorsions", "", &mut st.distortion);
    l.part("Effets sur le champ", "", &mut st.fov_effects);
    l.part("Inclinaison au coup", "", &mut st.damage_tilt);
    l.part("Pulsation de l'obscurité", "", &mut st.darkness_pulse);
    l.oui("Masquer l'éclat des éclairs", &mut st.hide_lightning);
    l.part("Vitesse de la lueur", "", &mut st.glint_speed);
    l.part("Force de la lueur", "", &mut st.glint_strength);
    l.part("Vitesse du décor du titre", "", &mut st.panorama_speed);
}

/// L'editeur de skin et la bibliotheque des skins publies.
fn skin(sh: &mut Shell, wd: &mut W, inp: &Input, [x, y, w, h]: [f32; 4]) -> Action {
    let s = wd.s;
    if sh.skin.is_none() {
        sh.skin = Some(crate::skin::Editor::open());
    }
    let tab = sh.skin.as_ref().map_or(0, |e| e.tab);
    if let Some(k) = onglets(wd, x + w, 14.0 * s, &["Éditeur", "Bibliothèque"], tab) {
        if let Some(ed) = sh.skin.as_mut() {
            ed.tab = k;
        }
        if k == 1 && sh.shelf.is_none() {
            sh.shelf = Some(crate::skinlib::Shelf::open(sh.account.as_ref().map(|a| a.token.clone())));
        }
        sh.field = if k == 1 { 1 } else { 0 };
    }
    wd.ui.rond(x - 6.0 * s, y - 6.0 * s, w + 12.0 * s, h + 10.0 * s, 8.0 * s, voile(FOND, 0.92));
    let model = sh.models[crate::models::PLAYER].clone();
    let mut ask = crate::skin::Ask::Nothing;
    let tab = sh.skin.as_ref().map_or(0, |e| e.tab);
    if tab == 1 {
        let mine = sh.skins[crate::skin::OWN].clone().unwrap_or_else(crate::skin::default_skin);
        let mut field = sh.field as u8;
        let mut wear = None;
        if let Some(shelf) = sh.shelf.as_mut() {
            shelf.poll();
            match shelf.draw(wd.ui, &mine, wd.mouse, wd.click, x, y, w, h, s, sh.t, &mut field) {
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
        ask = ed.draw(wd.ui, &model, wd.mouse, wd.click, wd.down, x, y, w, h, s, 1.0 / 60.0);
    }
    if let Some(ed) = sh.skin.as_mut().filter(|e| e.dirty) {
        // Le dessin en cours se voit aussitot sur le personnage.
        ed.dirty = false;
        sh.skins[crate::skin::OWN] = Some(ed.px.clone());
        sh.skin_dirty.push(crate::skin::OWN);
    }
    match ask {
        crate::skin::Ask::Close => aller(sh, Page::Jeu),
        crate::skin::Ask::Saved => sh.skin_saved(),
        crate::skin::Ask::Nothing => {}
    }
    Action::None
}

/// Des onglets, serres contre ce bord droit : celui que l'on vient de choisir.
pub(crate) fn onglets(wd: &mut W, droite: f32, y: f32, noms: &[&str], ici: usize) -> Option<usize> {
    let s = wd.s;
    let l: Vec<f32> = noms.iter().map(|n| Ui::large(n, s, 1) + 20.0 * s).collect();
    let tout: f32 = l.iter().sum::<f32>() + 4.0 * s;
    let mut x = droite - tout;
    wd.ui.rond(x, y, tout, 22.0 * s, 7.0 * s, voile(CREUX, 0.85));
    x += 2.0 * s;
    let mut pris = None;
    for (k, n) in noms.iter().enumerate() {
        let sur = wd.over(x, y + 2.0 * s, l[k], 18.0 * s);
        if k == ici || sur {
            wd.ui.rond(x, y + 2.0 * s, l[k], 18.0 * s, 5.0 * s, if k == ici { BLEU } else { BOUTON });
        }
        wd.ui.gras(x + 10.0 * s, y + 7.0 * s, s, n, if k == ici || sur { TEXTE } else { DOUX });
        if sur {
            crate::narrateur::hover(n);
            if wd.click && k != ici {
                crate::audio::play("clic", 0.6);
                pris = Some(k);
            }
        }
        x += l[k];
    }
    pris
}

/// Les boutons du bas d'une page : celui que l'on touche.
fn pied(wd: &mut W, [x, y, w, h]: [f32; 4], noms: &[&str]) -> Option<usize> {
    let s = wd.s;
    let (n, e) = (noms.len() as f32, 4.0 * s);
    let l = ((w - e * (n - 1.0)) / n).floor();
    let mut pris = None;
    for (k, nom) in noms.iter().enumerate() {
        if wd.button(x + k as f32 * (l + e), y + h - 20.0 * s, l, 20.0 * s, nom) {
            pris = Some(k);
        }
    }
    pris
}

/// Les extensions : ce qui ne change que l'experience du joueur. Toutes sont eteintes tant qu'on ne les allume pas.
fn extensions(sh: &mut Shell, wd: &mut W, inp: &Input, zone: [f32; 4]) -> Action {
    use crate::extensions::{self as ex, Knob};
    let s = wd.s;
    let mut tenu = sh.reglage_tenu.take();
    let mut defile = sh.reglage_defile;
    let Some(pg) = sh.ext_page.as_mut() else { return Action::None };
    pg.poll();
    if let Some(id) = pg.settings.clone() {
        // Les reglages d'une extension.
        let nom = ex::builtins().into_iter().find(|b| b.id == id).map(|b| b.name).or_else(|| pg.installed(&id).map(|i| i.name.clone())).unwrap_or_else(|| id.clone());
        let mut fermer = false;
        {
            let mut l = Liste::neuve(wd, inp, zone, &mut defile, &mut tenu, "");
            l.titre(&nom);
            for p in ex::params(&id) {
                let v = ex::param(&sh.settings, &id, &p.key);
                match p.kind {
                    Knob::Range { min, max, step, .. } => {
                        let mut n = v;
                        if l.glisse(&p.name, &ex::shown(&p.kind, v), &mut n, [min, max, step]) {
                            ex::set_param(&mut sh.settings, &id, &p.key, n);
                        }
                    }
                    Knob::Key { .. } => {
                        // C12 : un clic, puis la nouvelle touche.
                        let attend = pg.key_wait.as_deref() == Some(p.key.as_str());
                        if attend {
                            if let Some(key) = inp.pressed.iter().copied().find(|k| crate::controls::bindable(*k)) {
                                ex::set_param(&mut sh.settings, &id, &p.key, ex::key_index(&format!("{key:?}")));
                                pg.key_wait = None;
                            }
                        }
                        if l.touche(&p.name, &ex::shown(&p.kind, v), attend, false) {
                            pg.key_wait = if attend { None } else { Some(p.key.clone()) };
                        }
                    }
                    Knob::Flag { .. } => {
                        let mut b = v >= 0.5;
                        if l.oui(&p.name, &mut b) {
                            ex::set_param(&mut sh.settings, &id, &p.key, b as u8 as f32);
                        }
                    }
                }
            }
            l.titre("");
            if l.bouton("Remettre les réglages d'origine", "Réinitialiser") {
                ex::reset_params(&mut sh.settings, &id);
            }
            l.fin();
        }
        if crate::accueil::retour(wd, zone[0] + zone[2] - 20.0 * s, 14.0 * s) {
            fermer = true;
        }
        if fermer {
            pg.settings = None;
            defile = Defile::default();
        }
        (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
        return Action::None;
    }
    let (sur_le_disque, au_magasin) = ("Mes extensions", "Magasin");
    if let Some(k) = onglets(wd, zone[0] + zone[2], 12.0 * s, &[sur_le_disque, au_magasin], pg.tab as usize) {
        defile = Defile::default();
        if k == 1 {
            pg.show_hub();
        } else {
            pg.tab = 0;
        }
    }
    enum Bouton {
        Rien,
        Oter,
        Prendre(ex::Entry),
        Attend,
    }
    let mut rows: Vec<(String, String, String, Option<bool>, Bouton)> = Vec::new();
    let par = |a: &str| if a.is_empty() { String::new() } else { format!(" · {a}") };
    let mut etat = String::new();
    if pg.tab == 0 {
        // Celles que l'on a allumees ou installees ; les autres attendent au magasin.
        for b in ex::builtins().into_iter().filter(|b| ex::on(&sh.settings, &b.id)) {
            rows.push((b.id.clone(), format!("{}{}", b.name, ex::tags(&b)), b.description, Some(true), Bouton::Rien));
        }
        for i in &pg.installed {
            rows.push((i.id.clone(), format!("{} {}{}{}", i.name, i.version, par(&i.author), ex::tags(i)), i.description.clone(), Some(ex::on(&sh.settings, &i.id)), if i.file.is_some() { Bouton::Oter } else { Bouton::Rien }));
        }
        if rows.is_empty() {
            etat = "Aucune extension allumée. Le magasin en propose.".into();
        }
    } else {
        for b in ex::builtins() {
            let on = ex::on(&sh.settings, &b.id);
            rows.push((b.id.clone(), format!("{}{}", b.name, ex::tags(&b)), b.description, Some(on), Bouton::Rien));
        }
        match &pg.hub {
            None => {}
            // Sans le magasin en ligne, celles du jeu suffisent : rien a en dire.
            Some(Err(_)) => {}
            Some(Ok(_)) => {}
        }
        for e in pg.hub.as_ref().and_then(|l| l.as_ref().ok()).cloned().unwrap_or_default() {
            let a = pg.installed(&e.id).map(|i| i.version.clone());
            let b = if pg.busy.as_deref() == Some(e.id.as_str()) {
                Bouton::Attend
            } else if a.as_ref() == Some(&e.version) {
                Bouton::Rien
            } else {
                Bouton::Prendre(e.clone())
            };
            let i = a.is_some().then(|| ex::on(&sh.settings, &e.id));
            rows.push((e.id.clone(), format!("{} {}{}", e.name, e.version, par(&e.author)), e.description.clone(), i, b));
        }
    }
    let (mut bascule, mut oter, mut prendre, mut regler) = (None, None, None, None);
    let liste = [zone[0], zone[1], zone[2], zone[3] - 26.0 * s];
    {
        let mut l = Liste::neuve(wd, inp, liste, &mut defile, &mut tenu, "");
        if !etat.is_empty() {
            l.note(&etat, DOUX);
        }
        for (id, nom, texte, inter, b) in &rows {
            let place = 40.0 + if matches!(b, Bouton::Rien) { 0.0 } else { 84.0 } + if inter == &Some(true) { 22.0 } else { 0.0 };
            let Some(r) = l.carte(nom, texte, place * s, inter != &Some(false)) else { continue };
            let mut x = r[0] + r[2] - 8.0 * s;
            if let Some(mut v) = *inter {
                x -= 26.0 * s;
                if l.wd.switch(x, r[1] + 11.0 * s, &mut v) {
                    bascule = Some((id.clone(), v));
                }
                if v && !ex::params(id).is_empty() {
                    x -= 22.0 * s;
                    if crate::accueil::icone(l.wd, x, r[1] + 8.0 * s, 18.0 * s, Icone::Reglages, "Réglages de l'extension") {
                        regler = Some(id.clone());
                    }
                }
            }
            x -= 82.0 * s;
            match b {
                Bouton::Oter => {
                    if l.wd.button(x, r[1] + 8.0 * s, 78.0 * s, 18.0 * s, "Supprimer") {
                        oter = Some(id.clone());
                    }
                }
                Bouton::Prendre(e) => {
                    if l.wd.button(x, r[1] + 8.0 * s, 78.0 * s, 18.0 * s, if inter.is_some() { "Mettre à jour" } else { "Installer" }) {
                        prendre = Some(e.clone());
                    }
                }
                Bouton::Attend => l.wd.label(x, r[1] + 8.0 * s, 78.0 * s, 18.0 * s, "Installation...", DOUX),
                Bouton::Rien => {}
            }
        }
        if let Some(n) = &pg.note {
            l.note(n, VERT);
        }
        l.fin();
    }
    if let Some((id, v)) = bascule {
        crate::audio::play("clic", 0.6);
        ex::set(&mut sh.settings, &id, v);
    }
    if regler.is_some() {
        pg.settings = regler;
        defile = Defile::default();
    }
    if let Some(id) = oter {
        pg.remove(&id);
    }
    if let Some(e) = prendre {
        pg.install(&e);
    }
    match pied(wd, zone, &["Créer une extension", "Ouvrir le dossier", "Recharger"]) {
        Some(0) => pg.create(),
        Some(1) => pg.open_dir(),
        Some(_) => {
            pg.rescan();
            pg.note = Some("Extensions relues.".into());
        }
        None => {}
    }
    (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
    Action::None
}

/// Les mods : la bibliotheque d'Epicube Hub et ce qui est installe.
fn mods(sh: &mut Shell, wd: &mut W, inp: &Input, zone: [f32; 4]) -> Action {
    let s = wd.s;
    let mut tenu = sh.reglage_tenu.take();
    let mut defile = sh.reglage_defile;
    let Some(lib) = sh.library.as_mut() else { return Action::None };
    lib.poll();
    let etat = match &lib.list {
        None => "Chargement...".to_string(),
        Some(Err(e)) => format!("Bibliothèque indisponible : {e}."),
        Some(Ok(l)) if l.is_empty() && lib.installed.is_empty() => "Aucun mod pour le moment.".to_string(),
        Some(Ok(_)) => String::new(),
    };
    let listed: Vec<crate::library::Entry> = lib.list.as_ref().and_then(|l| l.as_ref().ok()).cloned().unwrap_or_default();
    let par = |a: &str| if a.is_empty() { String::new() } else { format!(" · {a}") };
    let mut rows: Vec<(String, String, String, Option<crate::library::Entry>)> = listed.iter().map(|e| (e.id.clone(), format!("{} {}{}", e.name, e.version, par(&e.author)), e.description.clone(), Some(e.clone()))).collect();
    // Puis ceux qui ne sont que dans le dossier du joueur.
    rows.extend(lib.installed.iter().filter(|i| !listed.iter().any(|e| e.id == i.id)).map(|i| (i.id.clone(), format!("{} {}", i.name, i.version), i.description.clone(), None)));
    let mut choisi = None;
    {
        let mut l = Liste::neuve(wd, inp, zone, &mut defile, &mut tenu, "");
        if !etat.is_empty() {
            l.note(&etat, DOUX);
        }
        if let Some(n) = &lib.note {
            l.note(n, VERT);
        }
        for (id, nom, texte, entry) in &rows {
            let a = lib.installed(id).map(|i| i.version.clone());
            let Some(r) = l.carte(nom, texte, 96.0 * s, true) else { continue };
            let vieux = matches!((&a, entry), (Some(v), Some(e)) if *v != e.version);
            let mot = if lib.busy.as_deref() == Some(id.as_str()) {
                "Installation..."
            } else if vieux {
                "Mettre à jour"
            } else if a.is_some() && lib.removable(id) {
                "Supprimer"
            } else if a.is_some() {
                "Dossier"
            } else {
                "Installer"
            };
            if l.wd.button(r[0] + r[2] - 94.0 * s, r[1] + 8.0 * s, 86.0 * s, 18.0 * s, mot) {
                choisi = Some((id.clone(), entry.clone(), a.is_some() && !vieux));
            }
        }
        l.fin();
    }
    match choisi {
        Some((id, _, true)) if lib.removable(&id) => lib.remove(&id),
        Some((_, Some(e), false)) => lib.install(&e),
        _ => {}
    }
    (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
    Action::None
}

/// Les packs de ressources : d'autres textures et modeles ; le plus haut de la liste l'emporte.
fn packs(sh: &mut Shell, wd: &mut W, inp: &Input, zone: [f32; 4]) -> Action {
    let s = wd.s;
    let mut action = Action::None;
    let mut tenu = sh.reglage_tenu.take();
    let mut defile = sh.reglage_defile;
    let Some(pg) = sh.packs_page.as_mut() else { return action };
    let on = sh.settings.packs.clone();
    let mut packs = on.clone();
    let liste = pg.ordered(&on);
    {
        let mut l = Liste::neuve(wd, inp, [zone[0], zone[1], zone[2], zone[3] - 26.0 * s], &mut defile, &mut tenu, "");
        if liste.is_empty() {
            l.note("Aucun pack : créez-en un, ou déposez-en dans le dossier des packs.", DOUX);
        }
        for p in &liste {
            let i = on.iter().position(|id| id == &p.id);
            let par = if p.author.is_empty() { String::new() } else { format!(" · {}", p.author) };
            let Some(r) = l.carte(&format!("{} {}{par}", p.name, p.version), &p.description, 90.0 * s, i.is_some()) else { continue };
            let mut v = i.is_some();
            if l.wd.switch(r[0] + r[2] - 34.0 * s, r[1] + 11.0 * s, &mut v) {
                packs.retain(|id| id != &p.id);
                if v {
                    // Un pack qu'on allume passe en tete.
                    packs.insert(0, p.id.clone());
                }
            }
            if let Some(i) = i {
                let x = r[0] + r[2] - 78.0 * s;
                if i > 0 && crate::accueil::icone(l.wd, x, r[1] + 8.0 * s, 18.0 * s, Icone::Haut, "Monter") {
                    packs.swap(i, i - 1);
                }
                if i + 1 < on.len() && crate::accueil::icone(l.wd, x + 20.0 * s, r[1] + 8.0 * s, 18.0 * s, Icone::Bas, "Descendre") {
                    packs.swap(i, i + 1);
                }
            }
        }
        if let Some(n) = &pg.note {
            l.note(n, VERT);
        }
        l.fin();
    }
    if packs != on {
        sh.settings.packs = packs;
    }
    match pied(wd, zone, &["Créer un pack", "Ouvrir le dossier", "Recharger"]) {
        Some(0) => {
            let (img, models, _, _) = crate::build_raw();
            pg.create(&img, &models);
        }
        Some(1) => pg.open_dir(),
        Some(_) => {
            pg.rescan();
            pg.note = Some("Packs relus.".into());
            action = Action::Reload;
        }
        None => {}
    }
    (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
    action
}
