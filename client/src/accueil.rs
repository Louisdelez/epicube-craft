//! L'ecran-titre, la pause et la barre de droite. Le titre montre la Terre, qui tourne ; la barre dit qui l'on est, mene aux autres ecrans
//! et garde les amis sous la main. En partie, les amis s'ouvrent seuls, par leur touche.
use crate::friends::{Buddy, Friends};
use crate::lettres::Icone;
use crate::menu::{coupe, name_char, seed_char, type_into, Action, W};
use crate::parametres::{Defile, Liste, Page};
use crate::theme::*;
use crate::ui::Ui;
use crate::{Input, Screen, Shell};
use winit::keyboard::KeyCode;

const ENTREE: f32 = 22.0;

/// Le fond de la barre, du bord `x` au bord droit de l'ecran.
pub(crate) fn fond_de_barre(wd: &mut W, x: f32, w: f32, h: f32) {
    let s = wd.s;
    wd.ui.rect(x, 0.0, w - x, h, NUIT);
    wd.ui.rect(x, 0.0, (s * 0.5).round().max(1.0), h, voile(FILET, 0.7));
    let (a, z) = ([0.0, 0.0, 0.0, 0.35], [0.0, 0.0, 0.0, 0.0]);
    wd.ui.gradient(x - 8.0 * s, 0.0, 8.0 * s, h, [z, a, a, z]);
}

/// Un bouton carre qui ne porte qu'une icone.
pub(crate) fn icone(wd: &mut W, x: f32, y: f32, cote: f32, i: Icone, dit: &str) -> bool {
    let s = wd.s;
    let sur = wd.over(x, y, cote, cote);
    wd.ui.rond(x, y, cote, cote, 5.0 * s, voile(if sur { SURVOL } else { BOUTON }, 0.95));
    let d = (cote * 0.58).round();
    wd.ui.icone(x + (cote - d) / 2.0, y + (cote - d) / 2.0, d, i, TEXTE);
    if sur {
        crate::narrateur::hover(dit);
        if wd.click {
            crate::audio::play("clic", 0.6);
        }
    }
    sur && wd.click
}
pub(crate) fn retour(wd: &mut W, x: f32, y: f32) -> bool {
    let c = 20.0 * wd.s;
    icone(wd, x, y, c, Icone::Gauche, "Retour")
}
/// Le haut d'un ecran : la fleche du retour et son nom. Vrai si l'on revient en arriere.
pub(crate) fn entete(wd: &mut W, nom: &str) -> bool {
    let s = wd.s;
    wd.ui.title(44.0 * s, 13.0 * s, 1.8 * s, nom, TEXTE);
    retour(wd, 16.0 * s, 11.0 * s)
}
/// Ce que prend le haut d'un ecran (points).
pub(crate) const ENTETE: f32 = 42.0;

/// Une entree de la barre : son icone et son nom.
#[allow(clippy::too_many_arguments)]
pub(crate) fn entree(wd: &mut W, x: f32, y: f32, w: f32, h: f32, i: Icone, nom: &str, ici: bool) -> bool {
    let s = wd.s;
    let sur = wd.over(x, y, w, h);
    if ici || sur {
        wd.ui.rond(x, y, w, h, 5.0 * s, if ici { BLEU } else { voile(BOUTON, 0.9) });
    }
    let (d, c) = (12.0 * s, if ici || sur { TEXTE } else { DOUX });
    wd.ui.icone(x + 8.0 * s, y + (h - d) / 2.0, d, i, c);
    wd.ui.gras(x + 27.0 * s, y + (h - 8.0 * s) / 2.0, s, &coupe(&crate::langue::tr(nom), w - 34.0 * s, s), c);
    if sur {
        crate::narrateur::hover(nom);
        if wd.click {
            crate::audio::play("clic", 0.6);
        }
    }
    sur && wd.click
}

// ---- La Terre ----

/// La Terre vue de l'espace, l'image du monde enroulee sur une boule ; `tour` : de combien elle a tourne (degres).
pub fn terre(ui: &mut Ui, (cx, cy): (f32, f32), r: f32, tour: f32, t: f32, posee: bool) {
    let (w, h) = (ui.w, ui.h);
    ui.gradient(0.0, 0.0, w, h, [[0.020, 0.030, 0.062, 1.0], [0.012, 0.018, 0.040, 1.0], [0.030, 0.050, 0.100, 1.0], [0.036, 0.062, 0.120, 1.0]]);
    // Les etoiles, toujours les memes.
    let mut g = 0x2545_f491u32;
    let mut hasard = || {
        g ^= g << 13;
        g ^= g >> 17;
        g ^= g << 5;
        g as f32 / u32::MAX as f32
    };
    let point = (h / 720.0).max(1.0);
    for _ in 0..260 {
        let (x, y, e, p) = (hasard() * w, hasard() * h, hasard(), hasard());
        let a = (0.12 + 0.6 * e * e) * (0.8 + 0.2 * (t * (0.5 + p) + p * 40.0).sin());
        let c = if e > 0.93 { 2.0 * point } else { point };
        ui.rect(x.floor(), y.floor(), c.round(), c.round(), [0.86, 0.92, 1.0, a]);
    }
    let anneau = |ui: &mut Ui, r0: f32, r1: f32, c: &dyn Fn(f32, bool) -> [f32; 4]| {
        const N: usize = 96;
        let p = |k: usize, r: f32| {
            let (s, c) = (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
            [cx + c * r, cy + s * r]
        };
        // La lumiere vient d'en haut a gauche.
        let jour = |k: usize| {
            let (s, c) = (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
            (0.5 - 0.5 * (c * 0.70 + s * 0.55)).clamp(0.0, 1.0)
        };
        for k in 0..N {
            let (a, b) = (jour(k), jour(k + 1));
            ui.quad4([p(k, r0), p(k + 1, r0), p(k + 1, r1), p(k, r1)], [Ui::white(); 4], [c(a, false), c(b, false), c(b, true), c(a, true)]);
        }
    };
    let air = [0.36, 0.66, 1.0];
    let air = |a: f32| [air[0], air[1], air[2], a];
    anneau(ui, r * 0.99, r * 1.16, &|j, dehors| air(if dehors { 0.0 } else { 0.05 + 0.42 * j * j }));
    if !posee {
        return;
    }
    // La boule : l'image du monde, morceau par morceau.
    const PAS: usize = 6;
    let penche = 14f32.to_radians();
    let soleil = glam::Vec3::new(-0.62, 0.50, 0.60).normalize();
    let point = |la: i32, lo: i32| {
        let (sl, cl) = (la as f32).to_radians().sin_cos();
        let (so, co) = (lo as f32 + tour).to_radians().sin_cos();
        glam::Quat::from_rotation_x(penche) * glam::Vec3::new(cl * so, sl, cl * co)
    };
    let a_l_ecran = |v: glam::Vec3| {
        let (mut x, mut y) = (v.x, v.y);
        if v.z < 0.0 {
            let l = (x * x + y * y).sqrt().max(1e-4);
            (x, y) = (x / l, y / l);
        }
        [cx + x * r, cy - y * r]
    };
    let teinte = |v: glam::Vec3| {
        let l = (0.06 + 1.02 * v.dot(soleil).max(0.0)).min(1.0);
        [l, l, (l * 1.02 + 0.015).min(1.0), 1.0]
    };
    for la in (-90..90).step_by(PAS) {
        for lo in (-180..180).step_by(PAS) {
            let (a, b) = (la + PAS as i32, lo + PAS as i32);
            let v = [point(a, lo), point(a, b), point(la, b), point(la, lo)];
            if v.iter().all(|v| v.z <= 0.0) {
                continue;
            }
            let uv = |la: i32, lo: i32| [(lo + 180) as f32 / 360.0, (90 - la) as f32 / 180.0 * 0.5];
            ui.photo4(v.map(a_l_ecran), [uv(a, lo), uv(a, b), uv(la, b), uv(la, lo)], v.map(teinte));
        }
    }
    // L'air, plus epais vers le bord, et le bord lui-meme, adouci.
    anneau(ui, r * 0.72, r * 1.002, &|j, dehors| air(if dehors { 0.10 + 0.40 * j } else { 0.0 }));
}

/// Ce qu'il faut au dessin quand il n'y a pas de monde.
pub fn vide((w, h): (f32, f32), t: f32) -> crate::gfx::Uniforms {
    let view = glam::Mat4::look_to_rh(glam::Vec3::ZERO, glam::Vec3::Z, glam::Vec3::Y);
    let proj = glam::Mat4::perspective_rh(1.2, w / h.max(1.0), 10.0, 0.05);
    crate::gfx::Uniforms { view_proj: (proj * view).to_cols_array_2d(), cam: [0.0, 0.0, 0.0, t], fog: [0.0, 0.0, 0.0, 100.0], params: [1.0, 200.0, 0.5, 0.0], sun: [1.0; 4], opts: [0.0, 1.0, (crate::gfx::MIPS - 1) as f32, 1.0], look: [0.75, 0.0, 0.0, 0.0], ..Default::default() }
}

// ---- Le titre ----

/// La derniere partie jouee, a reprendre d'un clic : le rang de son mode, et sa sauvegarde.
fn derniere(sh: &mut Shell) -> Option<(usize, crate::saves::Saved)> {
    if sh.derniere.is_none() {
        if sh.modes.is_empty() {
            sh.modes = crate::modes::available();
        }
        let l = sh.modes.iter().enumerate().filter(|(_, m)| m.keep_world).filter_map(|(k, m)| crate::saves::list(&m.id, &m.name).into_iter().next().map(|s| (k, s)));
        sh.derniere = Some(l.max_by_key(|(_, s)| s.played));
    }
    sh.derniere.clone().flatten()
}

pub(crate) fn titre(sh: &mut Shell, wd: &mut W, h: f32) -> Action {
    let s = wd.s;
    let mut action = Action::None;
    let m = 24.0 * s;
    let droite = wd.ui.w - BARRE * s - m;
    wd.ui.title(m, 20.0 * s, 3.4 * s, "EPICUBE", TEXTE);
    wd.ui.title(m, 50.0 * s, 3.4 * s, "CRAFT", JAUNE);
    wd.ui.text(m + s, 84.0 * s, s, &format!("Version {}", crate::VERSION), DOUX);
    // Jouer, et la derniere partie, a cote.
    let (bw, bh) = (150.0 * s, 42.0 * s);
    let y = h - m - bh;
    if wd.fort(droite - bw, y, bw, bh, 2.0, "Jouer") {
        sh.open_play();
        return action;
    }
    if let Some((k, save)) = derniere(sh) {
        let (cw, x) = (190.0 * s, droite - bw - 8.0 * s - 190.0 * s);
        let sur = wd.over(x, y, cw, bh);
        wd.ui.rond(x, y, cw, bh, 8.0 * s, voile(if sur { SURVOL } else { PANNEAU }, 0.92));
        wd.ui.icone(x + 12.0 * s, y + 13.0 * s, 16.0 * s, Icone::Recharger, if sur { TEXTE } else { DOUX });
        wd.ui.text(x + 38.0 * s, y + 9.0 * s, s, "Reprendre", DOUX);
        wd.ui.gras(x + 38.0 * s, y + 23.0 * s, 1.1 * s, &coupe(&save.name, cw - 50.0 * s, 1.15 * s), TEXTE);
        if sur {
            crate::narrateur::hover(&format!("Reprendre : {}", save.name));
            // n° 140 : la partie se prepare des que la souris est dessus.
            let pack = sh.modes[k].pack.clone();
            crate::prepare_world(&save.world, || move || pack.map_or_else(crate::modes::extras, |p| vec![p]));
            if wd.click {
                crate::audio::play("clic", 0.6);
                (sh.host.pick, sh.host.world) = (k, save.world.clone());
                action = Action::Host;
            }
        }
    }
    action
}

// ---- La pause ----

pub(crate) fn pause(sh: &mut Shell, wd: &mut W, inp: &Input, h: f32) -> Action {
    let s = wd.s;
    let m = 24.0 * s;
    let large = (wd.ui.w - BARRE * s - 2.0 * m).min(330.0 * s);
    wd.ui.title(m, 20.0 * s, 2.6 * s, "Pause", TEXTE);
    if wd.fort(m, 54.0 * s, 150.0 * s, 34.0 * s, 1.5, "Reprendre") {
        sh.screen = Screen::Game;
    }
    // Vague 6 : une relecture n'a ni exploits ni regles.
    let relecture = sh.game.as_ref().is_some_and(|g| g.relecture.is_some());
    let mut defile = sh.reglage_defile;
    let mut tenu = sh.reglage_tenu.take();
    if !relecture {
        let mut l = Liste::neuve(wd, inp, [m, 102.0 * s, large, h - 130.0 * s], &mut defile, &mut tenu, "");
        if let Some(lignes) = sh.party_lines() {
            l.titre("Partie en ligne");
            for t in &lignes {
                l.note(t, DOUX);
            }
        }
        if let Some(g) = sh.game.as_mut() {
            l.titre("Partie");
            if l.fleches("Mode de jeu", shared::rules::mode_name(g.mode)) != 0 {
                g.cycle_mode();
            }
            if l.fleches("Difficulté", shared::rules::difficulty_name(g.rules.difficulty)) != 0 {
                g.cycle_difficulty();
            }
            // L'allure du temps : le temps reel, ou plus vite.
            use shared::temps;
            let c = g.echelle_voulue.unwrap_or((g.echelle * 100.0).round() as i32);
            let mut v = temps::CRANS.iter().position(|k| *k >= c).unwrap_or(temps::CRANS.len() - 1) as i32;
            let dit = if c == temps::REEL { "réel".to_string() } else { temps::ecrire(c) };
            if l.entier("Allure du temps", &dit, &mut v, 0, temps::CRANS.len() as i32 - 1) {
                g.echelle_voulue = Some(temps::CRANS[v as usize]);
            }
            if c != temps::REEL {
                l.dit("Durée d'un jour", &temps::jour_dure(c));
            }
            if g.rec.is_some() && l.bouton("La partie s'enregistre", "Arrêter") {
                g.rec = None;
            }
        }
        l.fin();
        if let Some(g) = sh.game.as_mut() {
            g.choisir_l_echelle(tenu.as_deref() == Some("Allure du temps"));
        }
    }
    (sh.reglage_defile, sh.reglage_tenu) = (defile, tenu);
    // Le morceau qui joue (l'annonce de la musique, si on la veut).
    if sh.settings.music_toast >= 1 {
        if let Some((track, _)) = crate::audio::now_playing() {
            wd.ui.text(m, h - 20.0 * s, s, &format!("♪ {track}"), DOUX);
        }
    }
    Action::None
}

// ---- La barre de droite ----

/// La barre de droite de l'ecran ou l'on est. `libre` : la souris n'est pas prise par le jeu.
pub fn barre(sh: &mut Shell, ui: &mut Ui, inp: &Input, s: f32, libre: bool) -> Action {
    let (w, h) = (ui.w, ui.h);
    let mut wd = W { ui, mouse: inp.mouse, click: inp.lmb_click && libre, down: inp.lmb, s };
    let x = w - BARRE * s;
    match sh.screen {
        Screen::Settings | Screen::PauseSettings => {
            crate::parametres::rubriques(sh, &mut wd, w, h);
            Action::None
        }
        Screen::Title | Screen::Pause => accueil(sh, &mut wd, inp, (w, h)),
        _ if sh.friends.open => {
            fond_de_barre(&mut wd, x, w, h);
            let c = 20.0 * s;
            if icone(&mut wd, w - 8.0 * s - c, 10.0 * s, c, Icone::Croix, "Fermer") {
                sh.friends.toggle();
                return Action::None;
            }
            qui(sh, &mut wd, x + 10.0 * s, 9.0 * s, BARRE * s - 48.0 * s);
            amis(&mut sh.friends, &mut wd, inp, [x + 10.0 * s, 42.0 * s, (BARRE - 20.0) * s, h - 50.0 * s], sh.t);
            Action::None
        }
        Screen::Game => {
            // En jeu, la barre fermee ne se rappelle que s'il y a du nouveau.
            let n = sh.friends.waiting();
            if n > 0 {
                let t = format!("Amis ({n})");
                let l = Ui::text_width(&t, s) + 30.0 * s;
                let w = w - sh.game.as_ref().map_or(0.0, |g| g.mini_place.get().0);
                wd.ui.rond(w - l - 6.0 * s, 6.0 * s, l, 18.0 * s, 9.0 * s, voile(NUIT, 0.8));
                wd.ui.icone(w - l + 2.0 * s, 9.0 * s, 12.0 * s, Icone::Amis, JAUNE);
                wd.ui.text(w - l + 18.0 * s, 11.0 * s, s, &t, TEXTE);
            }
            Action::None
        }
        _ => {
            let c = 20.0 * s;
            if icone(&mut wd, w - 16.0 * s - c, 11.0 * s, c, Icone::Amis, "Amis") {
                sh.friends.toggle();
            }
            pastille(&mut wd, w - 16.0 * s, 11.0 * s, sh.friends.waiting());
            Action::None
        }
    }
}

/// Un nombre dans un rond jaune, accroche a ce coin.
fn pastille(wd: &mut W, x: f32, y: f32, n: u32) {
    if n == 0 {
        return;
    }
    let s = wd.s;
    let t = n.min(99).to_string();
    let l = (Ui::large(&t, 0.85 * s, 1) + 6.0 * s).max(11.0 * s);
    wd.ui.rond(x - l * 0.6, y - 4.0 * s, l, 11.0 * s, 5.5 * s, JAUNE);
    wd.ui.gras(x - l * 0.6 + (l - Ui::large(&t, 0.85 * s, 1)) / 2.0, y - 2.0 * s, 0.85 * s, &t, ENCRE);
}

/// Qui l'on est : son visage, son nom, et s'il est connecte.
fn qui(sh: &Shell, wd: &mut W, x: f32, y: f32, large: f32) {
    let s = wd.s;
    let c = 22.0 * s;
    for dessus in [false, true] {
        wd.ui.image(x, y, c, c, crate::skin::head_rects(crate::skin::OWN, dessus)[4], [1.0; 4]);
    }
    let (nom, etat, point) = match &sh.account {
        Some(a) if a.expired => (a.name.clone(), "Session expirée", ORANGE),
        Some(a) => (a.name.clone(), "En ligne", VERT),
        None => (sh.settings.name.clone(), "Hors ligne", PALE),
    };
    let x = x + c + 8.0 * s;
    wd.ui.gras(x, y + 2.0 * s, 1.1 * s, &coupe(&nom, large - c - 8.0 * s, 1.15 * s), TEXTE);
    wd.ui.rond(x, y + 15.0 * s, 5.0 * s, 5.0 * s, 2.5 * s, point);
    wd.ui.text(x + 8.0 * s, y + 13.5 * s, s, etat, DOUX);
}

fn accueil(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32)) -> Action {
    let s = wd.s;
    let x = w - BARRE * s;
    let pause = sh.screen == Screen::Pause;
    let relecture = sh.game.as_ref().is_some_and(|g| g.relecture.is_some());
    fond_de_barre(wd, x, w, h);
    qui(sh, wd, x + 14.0 * s, 12.0 * s, BARRE * s - 28.0 * s);
    let mut action = Action::None;
    let l: &[(Icone, &str)] = if relecture {
        &[(Icone::Reglages, "Paramètres"), (Icone::Image, "Captures")]
    } else if pause {
        &[(Icone::Reglages, "Paramètres"), (Icone::Livre, "Encyclopédie"), (Icone::Coupe, "Exploits"), (Icone::Courbe, "Statistiques"), (Icone::Image, "Captures")]
    } else {
        &[(Icone::Reglages, "Paramètres"), (Icone::Joueur, "Personnage"), (Icone::Extensions, "Extensions"), (Icone::Image, "Captures"), (Icone::Film, "Relectures")]
    };
    let (ex, el) = (x + 8.0 * s, (BARRE - 16.0) * s);
    let mut y = 44.0 * s;
    let mut va = None;
    for (i, nom) in l {
        if entree(wd, ex, y, el, (ENTREE - 2.0) * s, *i, nom, false) {
            va = Some(*nom);
        }
        y += ENTREE * s;
    }
    let bas = h - 30.0 * s;
    let depart = match (pause, relecture, sh.party.is_some(), sh.is_local()) {
        (false, ..) => "Quitter le jeu",
        (_, true, ..) => "Quitter la relecture",
        (_, _, true, _) => "Arrêter la partie",
        (_, _, _, true) => "Sauvegarder et quitter",
        _ => "Se déconnecter",
    };
    if entree(wd, ex, bas, el, 22.0 * s, Icone::Sortie, depart, false) {
        action = if pause { Action::Leave } else { Action::Quit };
    }
    let trait_ = |wd: &mut W, y: f32| wd.ui.rect(x + 14.0 * s, y, (BARRE - 28.0) * s, (s * 0.5).round().max(1.0), voile(FILET, 0.6));
    trait_(wd, y + 3.0 * s);
    trait_(wd, bas - 5.0 * s);
    amis(&mut sh.friends, wd, inp, [x + 10.0 * s, y + 11.0 * s, (BARRE - 20.0) * s, bas - y - 20.0 * s], sh.t);
    let ecran = sh.screen;
    let reglage = |sh: &mut Shell, p: Page| {
        crate::parametres::aller(sh, p);
        sh.screen = if pause { Screen::PauseSettings } else { Screen::Settings };
    };
    match va {
        Some("Paramètres") => reglage(sh, Page::Jeu),
        Some("Personnage") => reglage(sh, Page::Skin),
        Some("Extensions") => reglage(sh, Page::Extensions),
        Some("Encyclopédie") => crate::encyclopedie::basculer(sh),
        // C18 : la galerie des captures.
        Some("Captures") => {
            sh.galerie = Some(crate::shashin::Galerie::open(ecran));
            sh.screen = Screen::Captures;
        }
        Some("Relectures") => sh.open_relectures(),
        // Les exploits et les statistiques : le serveur les envoie a l'ouverture.
        Some("Exploits") => {
            if let Some(g) = sh.game.as_mut() {
                g.ask_emaki();
                sh.screen = Screen::Emaki;
            }
        }
        Some("Statistiques") => {
            if let Some(g) = sh.game.as_mut() {
                g.kiroku = None;
                g.ask_stats();
                sh.reglage_defile = Defile::default();
                sh.screen = Screen::Stats;
            }
        }
        _ => {}
    }
    action
}

// ---- Les amis ----

/// Le bout de la liste des amis : les invitations d'abord, les demandes, puis les amis, ceux qui sont la en tete.
fn amis(f: &mut Friends, wd: &mut W, inp: &Input, zone: [f32; 4], t: f32) {
    let s = wd.s;
    let [x, y, w, h] = zone;
    let clin = (t * 2.0) as i32 % 2 == 0;
    let entre = inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter);
    if !f.has_account() {
        wd.ui.gras(x + 2.0 * s, y + 4.0 * s, 1.1 * s, "Amis", TEXTE);
        for (k, l) in crate::chatbox::wrap(&crate::langue::tr("Lancez le jeu depuis Epicube Hub pour retrouver vos amis."), s, w - 4.0 * s).iter().enumerate() {
            wd.ui.text(x + 2.0 * s, y + (20.0 + 11.0 * k as f32) * s, s, l.trim(), PALE);
        }
        return;
    }
    if let Some(ami) = f.chat_with.clone() {
        return conversation(f, wd, inp, zone, &ami, clin, entre);
    }
    let c = 18.0 * s;
    let en_ligne = f.list.as_ref().and_then(|l| l.as_ref().ok()).map_or(0, |l| l.friends.iter().filter(|b| b.online).count());
    wd.ui.gras(x + 2.0 * s, y + 4.0 * s, 1.1 * s, "Amis", TEXTE);
    if en_ligne > 0 {
        let d = x + 8.0 * s + Ui::large(&crate::langue::tr("Amis"), 1.1 * s, 1);
        wd.ui.text(d, y + 5.0 * s, s, &en_ligne.to_string(), VERT);
    }
    if icone(wd, x + w - c, y, c, if f.ajout { Icone::Croix } else { Icone::Plus }, "Ajouter un ami") {
        f.ajout = !f.ajout;
        f.name.clear();
        f.note = None;
    }
    let mut haut = y + 23.0 * s;
    if f.ajout {
        wd.field(x, haut, w - 22.0 * s, 18.0 * s, "", &f.name, true, clin);
        if f.name.is_empty() {
            wd.ui.text(x + 9.0 * s, haut + 5.0 * s, s, "Son pseudo", PALE);
        }
        if icone(wd, x + w - c, haut, c, Icone::Coche, "Envoyer la demande") || entre {
            f.ask();
            f.ajout = false;
        }
        type_into(&mut f.name, inp, 16, name_char);
        haut += 22.0 * s;
    }
    let (mut defile, mut tenu) = (f.defile, f.tenu.take());
    let mut l = Liste::neuve(wd, inp, [x, haut, w, y + h - haut], &mut defile, &mut tenu, "");
    if let Some(n) = &f.note {
        l.note(n, VERT);
    }
    let liste = match &f.list {
        None => {
            l.note("Chargement...", PALE);
            Default::default()
        }
        Some(Err(e)) => {
            l.note(e, PALE);
            Default::default()
        }
        Some(Ok(l)) => l.clone(),
    };
    // Les parties privees, comme sur Fortnite : un ami nous invite, ou demande a entrer chez nous.
    let (mut repond, mut demande, mut accepte, mut retire, mut ouvre, mut invite) = (None, None, None, None, None, None);
    for inv in f.parties.inbox.invitations.clone() {
        if let Some(r) = l.place("", 32.0) {
            if let Some(oui) = question(l.wd, r, &format!("{} vous invite", inv.host_name), &format!("{} · {}/{}", inv.mode_name, inv.players, inv.max_players), true) {
                repond = Some((inv.clone(), oui));
            }
        }
    }
    for q in f.parties.inbox.requests.clone() {
        if let Some(r) = l.place("", 32.0) {
            if let Some(oui) = question(l.wd, r, &q.username, "veut vous rejoindre", true) {
                demande = Some((q.clone(), oui));
            }
        }
    }
    for b in &liste.received {
        if let Some(r) = l.place("", 32.0) {
            match question(l.wd, r, &b.name, "veut être votre ami", true) {
                Some(true) => accepte = Some(b.clone()),
                Some(false) => retire = Some(b.clone()),
                None => {}
            }
        }
    }
    let heberge = f.parties.hosting.is_some();
    let mut tous: Vec<&Buddy> = liste.friends.iter().collect();
    tous.sort_by_key(|b| !b.online);
    if tous.is_empty() && liste.received.is_empty() && matches!(f.list, Some(Ok(_))) {
        l.note("Personne pour le moment.", PALE);
    }
    for b in tous {
        let Some(r) = l.place("", 28.0) else { continue };
        let wd = &mut *l.wd;
        let peut = heberge && b.online;
        let bouton = [r[0] + r[2] - 24.0 * s, r[1] + 4.0 * s, 20.0 * s];
        let sur_le_bouton = peut && wd.over(bouton[0], bouton[1], bouton[2], bouton[2]);
        let sur = wd.over(r[0], r[1], r[2], r[3]) && !sur_le_bouton;
        wd.ui.rond(r[0], r[1], r[2], r[3], 6.0 * s, voile(if sur { TITRE } else { FOND }, 0.95));
        // Son initiale, et la pastille de sa presence.
        let d = 18.0 * s;
        wd.ui.rond(r[0] + 5.0 * s, r[1] + 5.0 * s, d, d, d / 2.0, if b.online { NUANCE } else { BOUTON });
        let i: String = b.name.chars().take(1).flat_map(|c| c.to_uppercase()).collect();
        wd.ui.gras(r[0] + 5.0 * s + (d - Ui::large(&i, s, 1)) / 2.0, r[1] + 10.0 * s, s, &i, if b.online { TEXTE } else { DOUX });
        if b.online {
            wd.ui.rond(r[0] + 17.0 * s, r[1] + 16.0 * s, 7.0 * s, 7.0 * s, 3.5 * s, voile(FOND, 1.0));
            wd.ui.rond(r[0] + 18.0 * s, r[1] + 17.0 * s, 5.0 * s, 5.0 * s, 2.5 * s, VERT);
        }
        let place = r[2] - 30.0 * s - if peut || b.unread > 0 { 28.0 * s } else { 6.0 * s };
        wd.ui.gras(r[0] + 29.0 * s, r[1] + 4.0 * s, s, &coupe(&b.name, place * 0.94, s), if b.online { TEXTE } else { DOUX });
        wd.ui.text(r[0] + 29.0 * s, r[1] + 15.0 * s, s, &coupe(&crate::langue::tr(&b.status), place, s), PALE);
        if peut {
            let fait = f.parties.invited.contains(&b.id);
            if icone(wd, bouton[0], bouton[1], bouton[2], if fait { Icone::Coche } else { Icone::Plus }, "Inviter") && !fait {
                invite = Some(b.clone());
            }
        }
        pastille(wd, r[0] + 24.0 * s, r[1] + 5.0 * s, b.unread);
        if sur {
            crate::narrateur::hover(&b.name);
            if wd.click {
                crate::audio::play("clic", 0.6);
                ouvre = Some(b.clone());
            }
        }
    }
    for b in &liste.sent {
        if let Some(r) = l.place("", 32.0) {
            if question(l.wd, r, &b.name, "demande envoyée", false).is_some() {
                retire = Some(b.clone());
            }
        }
    }
    l.fin();
    (f.defile, f.tenu) = (defile, tenu);
    if let Some((i, oui)) = repond {
        f.parties.answer_invitation(&i, oui);
    }
    if let Some((q, oui)) = demande {
        f.parties.answer_request(&q, oui);
    }
    if let Some(b) = accepte {
        f.accept(&b);
    }
    if let Some(b) = retire {
        f.remove(&b);
    }
    if let Some(b) = invite {
        f.parties.invite(&b.id, &b.name);
    }
    if let Some(b) = ouvre {
        f.open_chat(&b);
    }
}

/// Une question a un ami : oui, non, ou rien encore. Sans `oui`, on ne peut que dire non.
fn question(wd: &mut W, r: [f32; 4], nom: &str, texte: &str, oui: bool) -> Option<bool> {
    let s = wd.s;
    wd.ui.rond(r[0], r[1], r[2], r[3], 6.0 * s, voile(if oui { NUANCE } else { FOND }, 0.95));
    let place = r[2] - if oui { 54.0 } else { 32.0 } * s;
    wd.ui.gras(r[0] + 8.0 * s, r[1] + 6.0 * s, s, &coupe(nom, place * 0.94, s), TEXTE);
    wd.ui.text(r[0] + 8.0 * s, r[1] + 17.0 * s, s, &coupe(&crate::langue::tr(texte), place, s), DOUX);
    let (c, y) = (18.0 * s, r[1] + 7.0 * s);
    if icone(wd, r[0] + r[2] - 24.0 * s, y, c, Icone::Croix, "Non") {
        return Some(false);
    }
    (oui && icone(wd, r[0] + r[2] - 45.0 * s, y, c, Icone::Coche, "Oui")).then_some(true)
}

/// Une conversation : l'ami et ce qu'il fait, les messages, la saisie en bas.
fn conversation(f: &mut Friends, wd: &mut W, inp: &Input, [x, y, w, h]: [f32; 4], ami: &Buddy, clin: bool, entre: bool) {
    let s = wd.s;
    let c = 18.0 * s;
    if icone(wd, x, y, c, Icone::Gauche, "Retour") {
        f.close_chat();
        return;
    }
    let etat = f.list.as_ref().and_then(|l| l.as_ref().ok()).and_then(|l| l.friends.iter().find(|b| b.id == ami.id)).map_or(ami.status.clone(), |b| b.status.clone());
    wd.ui.gras(x + 24.0 * s, y, s, &coupe(&ami.name, w - 50.0 * s, s), TEXTE);
    wd.ui.text(x + 24.0 * s, y + 10.0 * s, s, &coupe(&crate::langue::tr(&etat), w - 48.0 * s, s), PALE);
    // Retirer un ami demande deux clics.
    let sur = f.condamne.as_deref() == Some(ami.id.as_str());
    if icone(wd, x + w - c, y, c, if sur { Icone::Coche } else { Icone::Corbeille }, if sur { "Confirmer" } else { "Retirer cet ami" }) {
        if sur {
            f.condamne = None;
            f.remove(ami);
            f.close_chat();
            return;
        }
        f.condamne = Some(ami.id.clone());
    }
    let bas = y + h - 18.0 * s;
    wd.field(x, bas, w - 22.0 * s, 18.0 * s, "", &f.input, true, clin);
    if icone(wd, x + w - c, bas, c, Icone::Droite, "Envoyer") || entre {
        f.send();
    }
    type_into(&mut f.input, inp, 200, seed_char);
    let (mut yy, haut) = (bas - 5.0 * s, y + 26.0 * s);
    if f.chat.is_empty() {
        wd.ui.text(x + 2.0 * s, haut, s, "Aucun message.", PALE);
    }
    for m in f.chat.iter().rev() {
        let l = crate::chatbox::wrap(&m.body, s, w * 0.8);
        let lw = l.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max) + 12.0 * s;
        let lh = (l.len() as f32 * 10.0 + 7.0) * s;
        yy -= lh + 3.0 * s;
        if yy < haut {
            break;
        }
        // Les notres a droite, les siens a gauche.
        let x0 = if m.mine { x + w - lw } else { x };
        wd.ui.rond(x0, yy, lw, lh, 6.0 * s, if m.mine { BLEU } else { BOUTON });
        for (k, l) in l.iter().enumerate() {
            wd.ui.text(x0 + 6.0 * s, yy + (4.0 + 10.0 * k as f32) * s, s, l, TEXTE);
        }
    }
}

impl Friends {
    /// Le clavier lui appartient : la barre est ouverte par-dessus un autre ecran, ou l'on y ecrit.
    pub fn ecrit(&self, ecran: Screen) -> bool {
        self.open || matches!(ecran, Screen::Title | Screen::Pause) && (self.ajout || self.chat_with.is_some())
    }
    /// Echap : la conversation se ferme, puis la barre.
    pub fn fermer(&mut self) {
        if self.chat_with.is_some() {
            self.close_chat();
        } else if self.ajout {
            self.ajout = false;
        } else {
            self.open = false;
        }
        self.condamne = None;
        self.defile = Defile::default();
    }
}
