//! Les listes hors du monde : l'ecran Jouer (les modes a gauche, leurs parties a droite), les reglages de la partie a creer, les parties
//! enregistrees a revoir, et les statistiques.
use crate::accueil::{entete, icone, ENTETE};
use crate::lettres::Icone;
use crate::menu::{coupe, number_text, seed_char, type_into, Action, W};
use crate::parametres::{onglets, Liste};
use crate::theme::*;
use crate::ui::Ui;
use crate::{Input, Screen, Shell};
use winit::keyboard::KeyCode;

fn entre(inp: &Input) -> bool {
    inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter)
}

/// Une entree d'une liste de gauche : son nom, un nombre au bout ; bleue si c'est la.
fn choix(l: &mut Liste, nom: &str, n: usize, ici: bool) -> bool {
    let Some(r) = l.place(nom, 22.0) else { return false };
    let s = l.wd.s;
    let sur = l.wd.over(r[0], r[1], r[2], r[3]);
    if ici || sur {
        l.wd.ui.rond(r[0], r[1], r[2], r[3], 5.0 * s, if ici { BLEU } else { voile(BOUTON, 0.9) });
    }
    let c = if ici || sur { TEXTE } else { DOUX };
    let t = if n > 0 { n.to_string() } else { String::new() };
    let lt = Ui::text_width(&t, s);
    l.wd.ui.gras(r[0] + 8.0 * s, r[1] + 7.0 * s, s, &coupe(&crate::langue::tr(nom), r[2] - lt - 24.0 * s, s), c);
    l.wd.ui.text(r[0] + r[2] - lt - 8.0 * s, r[1] + 7.0 * s, s, &t, c);
    if sur {
        crate::narrateur::hover(nom);
        if l.wd.click {
            crate::audio::play("clic", 0.6);
        }
    }
    sur && l.wd.click
}

/// Les deux colonnes d'un ecran : celle de gauche et son panneau, celle de droite et le sien. Rend l'interieur de chacune.
fn colonnes(wd: &mut W, (w, h): (f32, f32), gauche: f32) -> ([f32; 4], [f32; 4]) {
    let s = wd.s;
    let tout = (w - 32.0 * s).min(860.0 * s).floor();
    let x = ((w - tout) / 2.0).floor();
    let (y, hh, g) = (ENTETE * s, h - (ENTETE + 14.0) * s, gauche * s);
    let d = [x + g + 8.0 * s, y, tout - g - 8.0 * s, hh];
    for r in [[x, y, g, hh], d] {
        wd.ui.rond(r[0], r[1], r[2], r[3], 8.0 * s, voile(NUIT, 0.86));
    }
    let m = 8.0 * s;
    ([x + m, y + m, g - 2.0 * m - 5.0 * s, hh - 2.0 * m], [d[0] + m, y + m, d[2] - 2.0 * m - 5.0 * s, hh - 2.0 * m])
}

/// L'ecran Jouer.
pub(crate) fn jouer(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), clin: bool) -> Action {
    let s = wd.s;
    let mut action = Action::None;
    if entete(wd, "Jouer") {
        sh.screen = Screen::Title;
        sh.browser = None;
        return action;
    }
    let Some(mut b) = sh.browser.take() else {
        sh.screen = Screen::Title;
        return action;
    };
    b.poll();
    let (g, d) = colonnes(wd, (w, h), 150.0);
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
    let mut tenu = sh.reglage_tenu.take();
    let (mut haut_modes, mut haut_parties) = (sh.defile_modes, sh.reglage_defile);
    {
        let mut l = Liste::neuve(wd, inp, g, &mut haut_modes, &mut tenu, "");
        for (id, nom, n) in &modes {
            if choix(&mut l, nom, *n, b.mode == *id) {
                b.mode = id.clone();
                haut_parties = Default::default();
                (sh.renaming, sh.doomed) = (None, None);
            }
        }
        l.fin();
    }
    let nom = modes.iter().find(|c| c.0 == b.mode).map_or(String::new(), |c| c.1.clone());
    let hote = sh.modes.iter().position(|m| m.id == b.mode);
    // Un mode sans fin garde ses parties ; les autres recommencent a neuf.
    let garde = hote.is_some_and(|k| sh.modes[k].keep_world);
    if !garde {
        sh.saves_open = false;
    }
    let droite = d[0] + d[2] + 5.0 * s;
    if garde {
        let l = Ui::large(&crate::langue::tr("Mes parties"), s, 1) + Ui::large(&crate::langue::tr("En ligne"), s, 1) + 44.0 * s;
        wd.ui.gras(d[0] + 2.0 * s, d[1] + 5.0 * s, 1.3 * s, &coupe(&crate::langue::tr(&nom), d[2] - l, 1.35 * s), TEXTE);
        if let Some(k) = onglets(wd, droite, d[1], &["Mes parties", "En ligne"], if sh.saves_open { 0 } else { 1 }) {
            sh.saves_open = k == 0;
            haut_parties = Default::default();
            (sh.renaming, sh.doomed) = (None, None);
        }
    } else {
        wd.ui.gras(d[0] + 2.0 * s, d[1] + 5.0 * s, 1.3 * s, &coupe(&crate::langue::tr(&nom), d[2], 1.35 * s), TEXTE);
    }
    let zone = [d[0], d[1] + 28.0 * s, d[2], d[3] - 28.0 * s - if hote.is_some() { 32.0 * s } else { 0.0 }];
    if sh.saves_open {
        let k = hote.unwrap_or(0);
        sauvegardes(sh, wd, inp, zone, k, &mut haut_parties, &mut tenu, clin, &mut action);
    } else {
        en_ligne(&mut b, wd, inp, zone, &mut haut_parties, &mut tenu, &mut action);
    }
    // En bas : creer sa partie, la garder pour ses amis, et la regler.
    if let Some(k) = hote {
        let y = d[1] + d[3] - 24.0 * s;
        let bw = 130.0 * s;
        if wd.fort(droite - bw, y, bw, 24.0 * s, 1.0, "Nouvelle partie") {
            (sh.host.pick, sh.host.world) = (k, String::new());
            action = Action::Host;
        }
        let r = 24.0 * s;
        if icone(wd, droite - bw - 6.0 * s - r, y, r, Icone::Reglages, "Réglages de la partie") {
            sh.open_reglages(k);
        }
        let mut prive = sh.host.visibility == 1;
        let t = "Réservée à mes amis";
        let sur = wd.over(d[0], y, 34.0 * s + Ui::text_width(t, s), r);
        wd.switch(d[0] + 2.0 * s, y + 6.0 * s, &mut { prive });
        wd.ui.text(d[0] + 33.0 * s, y + 8.0 * s, s, t, if prive { TEXTE } else { DOUX });
        if sur && wd.click {
            crate::audio::play("clic", 0.6);
            prive = !prive;
            sh.host.visibility = prive as _;
        }
    }
    (sh.defile_modes, sh.reglage_defile, sh.reglage_tenu) = (haut_modes, haut_parties, tenu);
    if sh.screen == Screen::Multi || sh.screen == Screen::Reglages {
        sh.browser = Some(b);
    }
    action
}

/// Les parties gardees d'un mode sans fin : reprendre, renommer, supprimer.
#[allow(clippy::too_many_arguments)]
fn sauvegardes(sh: &mut Shell, wd: &mut W, inp: &Input, zone: [f32; 4], k: usize, defile: &mut crate::parametres::Defile, tenu: &mut Option<String>, clin: bool, action: &mut Action) {
    let s = wd.s;
    let mode = (sh.modes[k].id.clone(), sh.modes[k].name.clone());
    let liste = crate::saves::list(&mode.0, &mode.1);
    let now = crate::saves::now();
    // n° 140 : la partie que survole la souris, sinon la plus recente, se prepare deja (`server::preparer`).
    let mut voulue: Option<String> = None;
    let mut garder = false;
    let mut l = Liste::neuve(wd, inp, zone, defile, tenu, "");
    if liste.is_empty() {
        l.note("Aucune partie pour le moment.", DOUX);
    }
    for save in &liste {
        let texte = sh.renaming.as_ref().filter(|r| r.0 == save.world).map(|r| r.1.clone());
        let Some(r) = l.carte(if texte.is_some() { "" } else { &save.name }, if texte.is_some() { "" } else { "" }, 150.0 * s, true) else { continue };
        let wd = &mut *l.wd;
        let c = 18.0 * s;
        let (y, mut x) = (r[1] + 8.0 * s, r[0] + r[2] - 8.0 * s - 86.0 * s);
        if let Some(t) = &texte {
            wd.field(r[0] + 6.0 * s, y, r[2] - 160.0 * s, c, "", t, true, clin);
            garder |= wd.button(x, y, 86.0 * s, c, "Garder");
            continue;
        }
        wd.ui.text(r[0] + 10.0 * s, r[1] + 19.0 * s, s, &crate::saves::ago(save.played, now), DOUX);
        if wd.over(r[0], r[1], r[2], r[3]) {
            voulue = Some(save.world.clone());
        }
        if wd.button(x, y, 86.0 * s, c, "Reprendre") {
            (sh.host.pick, sh.host.world, sh.saves_open) = (k, save.world.clone(), false);
            *action = Action::Host;
        }
        // Supprimer demande deux clics.
        let sure = sh.doomed.as_deref() == Some(save.world.as_str());
        x -= 24.0 * s;
        if icone(wd, x, y, c, if sure { Icone::Coche } else { Icone::Corbeille }, if sure { "Confirmer la suppression" } else { "Supprimer" }) {
            if sure {
                // Un monde prepare d'avance (n° 140) est oublie avec lui.
                server::oublier_prepare();
                crate::saves::delete(&save.world);
                (sh.doomed, sh.derniere) = (None, None);
            } else {
                sh.doomed = Some(save.world.clone());
            }
        }
        if sure {
            let t = "Supprimer ?";
            wd.ui.text(x - 6.0 * s - Ui::text_width(t, s), y + 5.0 * s, s, t, ROUGE);
        } else if icone(wd, x - 22.0 * s, y, c, Icone::Crayon, "Renommer") {
            sh.renaming = Some((save.world.clone(), save.name.clone()));
            sh.doomed = None;
        }
    }
    l.fin();
    if let Some(w) = voulue.or_else(|| liste.first().map(|s| s.world.clone())) {
        let pack = sh.modes[k].pack.clone();
        crate::prepare_world(&w, || move || pack.map_or_else(crate::modes::extras, |p| vec![p]));
    }
    if let Some((world, mut texte)) = sh.renaming.take() {
        type_into(&mut texte, inp, crate::saves::NAME_MAX, seed_char);
        if garder || entre(inp) {
            crate::saves::rename(&world, &mode.0, &texte);
            sh.derniere = None;
        } else {
            sh.renaming = Some((world, texte));
        }
    }
}

/// Les parties des autres, publiques ou privees.
fn en_ligne(b: &mut crate::browser::Browser, wd: &mut W, inp: &Input, zone: [f32; 4], defile: &mut crate::parametres::Defile, tenu: &mut Option<String>, action: &mut Action) {
    let s = wd.s;
    let rows = b.shown();
    let mut l = Liste::neuve(wd, inp, zone, defile, tenu, "");
    match &b.list {
        None => l.note("Chargement...", DOUX),
        Some(Err(e)) => l.note(&format!("Parties en ligne indisponibles : {e}."), DOUX),
        Some(Ok(_)) if rows.is_empty() => l.note("Aucune partie en ligne pour le moment.", DOUX),
        _ => {}
    }
    for row in &rows {
        let mut dit: Vec<String> = Vec::new();
        if !row.host_name.is_empty() {
            dit.push(format!("chez {}", row.host_name));
        }
        dit.extend(row.tags.iter().map(|t| format!("#{t}")));
        if row.mods > 0 {
            dit.push(format!("{} mod{}", row.mods, if row.mods > 1 { "s" } else { "" }));
        }
        let Some(r) = l.carte(&row.name, &dit.join("  "), 200.0 * s, true) else { continue };
        let wd = &mut *l.wd;
        let (y, x) = (r[1] + 8.0 * s, r[0] + r[2] - 94.0 * s);
        if row.private {
            wd.ui.icone(x - 104.0 * s, y + 4.0 * s, 10.0 * s, Icone::Cadenas, DOUX);
        }
        let n = format!("{}/{}", row.players, row.max_players);
        wd.ui.text(x - 10.0 * s - Ui::text_width(&n, s), y + 5.0 * s, s, &n, if row.full() { ROUGE } else { TEXTE });
        // Le ping : quatre barres. (Une partie privee qui ne nous est pas ouverte ne donne pas son adresse.)
        if !row.address.is_empty() {
            let ping = b.ping(&row.address);
            let lit = ping.flatten().map_or(0, crate::browser::bars);
            for i in 0..4 {
                let hh = (3.0 + 2.5 * i as f32) * s;
                wd.ui.rond(x - 80.0 * s + i as f32 * 4.0 * s, y + 14.0 * s - hh, 3.0 * s, hh, s, if i < lit { VERT } else { BOUTON });
            }
        }
        let (bw, bh) = (86.0 * s, 18.0 * s);
        if row.locked() {
            // Privee, chez un ami : comme sur Fortnite, on demande a la rejoindre ; il accepte ou refuse.
            if b.asked.contains(&row.id) {
                wd.label(x, y, bw, bh, "Demandé", DOUX);
            } else if wd.button(x, y, bw, bh, "Demander") {
                b.asked.insert(row.id.clone());
                *action = Action::AskToJoin(row.id.clone(), row.host_name.clone());
            }
        } else if row.full() {
            wd.label(x, y, bw, bh, "Complet", DOUX);
        } else if wd.button(x, y, bw, bh, "Rejoindre") {
            *action = Action::JoinAt(row.address.clone());
        }
    }
    l.fin();
}

/// Les reglages de la partie a creer : les rubriques a gauche, celles du mode d'abord.
pub(crate) fn reglages(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), clin: bool) {
    use crate::reglages::{Ctl, Key};
    let s = wd.s;
    let Some(mut page) = sh.reglages.take() else {
        sh.screen = Screen::Multi;
        return;
    };
    let Some(mode) = sh.modes.get(page.mode).cloned() else {
        sh.screen = Screen::Multi;
        return;
    };
    if entete(wd, "Réglages de la partie") {
        page.r.save(&mode);
        sh.screen = Screen::Multi;
        return;
    }
    let (g, d) = colonnes(wd, (w, h), 150.0);
    let mut tenu = sh.reglage_tenu.take();
    let (mut haut_modes, mut haut) = (sh.defile_modes, sh.reglage_defile);
    let base = crate::reglages::CATS.len();
    {
        let mut l = Liste::neuve(wd, inp, g, &mut haut_modes, &mut tenu, "");
        l.titre(&mode.name);
        for k in (base..page.cats.len()).chain(0..base) {
            if k == 0 && page.cats.len() > base {
                l.titre("Toutes les parties");
            }
            if choix(&mut l, &page.cats[k].clone(), 0, page.cat == k && page.query.is_empty()) {
                page.cat = k;
                page.query.clear();
                (sh.field, haut) = (0, Default::default());
            }
        }
        l.fin();
    }
    let cherche = !page.query.trim().is_empty();
    let nom = if cherche { "Recherche".to_string() } else { page.cats.get(page.cat).cloned().unwrap_or_default() };
    wd.ui.gras(d[0] + 2.0 * s, d[1] + 5.0 * s, 1.3 * s, &nom, TEXTE);
    let lc = 130.0 * s;
    let droite = d[0] + d[2] + 5.0 * s;
    if wd.field(droite - lc, d[1], lc, 20.0 * s, "", &page.query, sh.field == 6, clin) {
        sh.field = 6;
        page.edit = None;
    }
    if page.query.is_empty() && sh.field != 6 {
        wd.ui.icone(droite - lc + 5.0 * s, d[1] + 5.0 * s, 10.0 * s, Icone::Loupe, PALE);
        wd.ui.text(droite - lc + 19.0 * s, d[1] + 6.0 * s, s, "Rechercher", PALE);
    }
    if !cherche && icone(wd, droite - lc - 26.0 * s, d[1], 20.0 * s, Icone::Recharger, "Remettre cette rubrique d'origine") {
        page.r.reset(&mode, &page.packs, Some(page.cat));
        page.edit = None;
        page.r.save(&mode);
    }
    let all = page.r.rows(&mode, &page.packs, sh.host.visibility);
    let voulu = shared::commands::plain(page.query.trim());
    let mut change: Option<(Key, Ctl)> = None;
    let mut touche = false;
    {
        let mut l = Liste::neuve(wd, inp, [d[0], d[1] + 28.0 * s, d[2], d[3] - 28.0 * s], &mut haut, &mut tenu, "");
        let mut vues = 0;
        for row in &all {
            if if cherche { !(shared::commands::plain(&row.label).contains(&voulu) || shared::commands::plain(&row.help).contains(&voulu)) } else { row.cat != page.cat } {
                continue;
            }
            vues += 1;
            let c = 18.0 * s;
            let place = match &row.ctl {
                Ctl::Switch(_) => 30.0 * s,
                _ => 150.0 * s,
            };
            let Some(r) = l.carte(&row.label, &row.help, place + 10.0 * s, true) else { continue };
            let wd = &mut *l.wd;
            if row.changed {
                wd.ui.rond(r[0] + 2.5 * s, r[1] + 9.0 * s, 3.0 * s, 3.0 * s, 1.5 * s, BLEU);
            }
            let (x, y) = (r[0] + r[2] - 8.0 * s - place, r[1] + 8.0 * s);
            let ecrit = page.edit.as_ref().filter(|(k, _)| *k == row.key).map(|(_, t)| t.clone());
            let milieu = [x + c + 2.0 * s, y, place - 2.0 * c - 4.0 * s, c];
            let sur = wd.over(milieu[0], y, milieu[2], c);
            match &row.ctl {
                Ctl::Switch(on) => {
                    wd.switch(x + 6.0 * s, y + 3.0 * s, &mut { *on });
                    if wd.click && wd.over(r[0], r[1], r[2], r[3]) {
                        crate::audio::play("clic", 0.6);
                        change = Some((row.key.clone(), Ctl::Switch(!on)));
                    }
                }
                Ctl::Number { v, min, max, step, unit } => {
                    let st = Ctl::step(*v, *step);
                    let neuf = |v: i64| Some((row.key.clone(), Ctl::Number { v: v.clamp(*min, *max), min: *min, max: *max, step: *step, unit: unit.clone() }));
                    if icone(wd, x, y, c, Icone::Moins, "Moins") {
                        change = neuf(*v - st);
                    }
                    if icone(wd, x + place - c, y, c, Icone::Plus, "Plus") {
                        change = neuf(*v + st);
                    }
                    if let Some(t) = &ecrit {
                        wd.field(milieu[0], y, milieu[2], c, "", t, true, clin);
                        touche |= sur && wd.click;
                    } else {
                        wd.ui.rond(milieu[0], y, milieu[2], c, 5.0 * s, voile(CREUX, if sur { 1.0 } else { 0.6 }));
                        wd.label(milieu[0], y, milieu[2], c, &number_text(&row.key, *v, unit), TEXTE);
                        if sur && wd.click {
                            page.edit = Some((row.key.clone(), v.to_string()));
                            (sh.field, touche) = (0, true);
                        }
                    }
                }
                Ctl::Choice { v, names } => {
                    let n = names.len().max(1);
                    let mut pas = 0;
                    if icone(wd, x, y, c, Icone::Gauche, "Précédent") {
                        pas = n - 1;
                    }
                    if icone(wd, x + place - c, y, c, Icone::Droite, "Suivant") || sur && wd.click {
                        pas = 1;
                    }
                    wd.label(milieu[0], y, milieu[2], c, &coupe(&crate::langue::tr(names.get(*v).map_or("", |x| x.as_str())), milieu[2] - 4.0 * s, s), TEXTE);
                    if pas > 0 {
                        change = Some((row.key.clone(), Ctl::Choice { v: (v + pas) % n, names: names.clone() }));
                    }
                }
                Ctl::Text { v, hint, .. } => {
                    let t = ecrit.clone().unwrap_or_else(|| v.clone());
                    // On voit la fin d'un long texte.
                    let mut fin = t.as_str();
                    while Ui::text_width(fin, s) > place - 14.0 * s && !fin.is_empty() {
                        fin = &fin[fin.char_indices().nth(1).map_or(fin.len(), |(k, _)| k)..];
                    }
                    if wd.field(x, y, place, c, "", fin, ecrit.is_some(), clin) {
                        if ecrit.is_none() {
                            page.edit = Some((row.key.clone(), v.clone()));
                        }
                        (sh.field, touche) = (0, true);
                    }
                    if t.is_empty() && ecrit.is_none() {
                        wd.ui.text(x + 6.0 * s, y + 5.0 * s, s, &coupe(&crate::langue::tr(hint), place - 10.0 * s, s), PALE);
                    }
                }
            }
        }
        if vues == 0 {
            l.note("Aucun réglage ne correspond.", DOUX);
        }
        l.fin();
    }
    // La saisie : la recherche, ou la ligne que l'on modifie (un texte se garde a chaque lettre, un nombre a Entree ou au clic ailleurs).
    let fini = entre(inp) || (wd.click && !touche);
    if sh.field == 6 {
        let avant = page.query.clone();
        type_into(&mut page.query, inp, 30, seed_char);
        if page.query != avant {
            haut = Default::default();
        }
    } else if let Some((key, mut t)) = page.edit.take() {
        match all.iter().find(|r| r.key == key).map(|r| r.ctl.clone()) {
            Some(Ctl::Text { max, hint, .. }) => {
                type_into(&mut t, inp, max, seed_char);
                change = change.or(Some((key.clone(), Ctl::Text { v: t.clone(), hint, max })));
                if !fini {
                    page.edit = Some((key, t));
                }
            }
            Some(Ctl::Number { min, max, step, unit, .. }) => {
                type_into(&mut t, inp, 9, |c| c.is_ascii_digit() || c == '-');
                if !fini {
                    page.edit = Some((key, t));
                } else if let Ok(v) = t.trim().parse::<i64>() {
                    change = change.or(Some((key, Ctl::Number { v: v.clamp(min, max), min, max, step, unit })));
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
    (sh.defile_modes, sh.reglage_defile, sh.reglage_tenu) = (haut_modes, haut, tenu);
    sh.reglages = Some(page);
}

/// Une seule colonne au milieu de l'ecran, et son panneau.
fn colonne(wd: &mut W, (w, h): (f32, f32), large: f32) -> [f32; 4] {
    let s = wd.s;
    let l = (w - 32.0 * s).min(large * s).floor();
    let r = [((w - l) / 2.0).floor(), ENTETE * s, l, h - (ENTETE + 14.0) * s];
    wd.ui.rond(r[0], r[1], r[2], r[3], 8.0 * s, voile(NUIT, 0.86));
    [r[0] + 8.0 * s, r[1] + 8.0 * s, r[2] - 21.0 * s, r[3] - 16.0 * s]
}

/// Vague 6 : les parties enregistrees, a revoir d'une camera libre.
pub(crate) fn relectures(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), clin: bool) -> Action {
    use crate::relecture as rel;
    let s = wd.s;
    let mut action = Action::None;
    if entete(wd, "Relectures") {
        sh.relectures = None;
        sh.screen = Screen::Title;
        return action;
    }
    let zone = colonne(wd, (w, h), 560.0);
    let Some(l) = sh.relectures.as_mut() else { return action };
    let mut tenu = sh.reglage_tenu.take();
    let mut haut = sh.reglage_defile;
    let now = crate::saves::now();
    let mut relire = false;
    let mut garder = false;
    let fiches = l.fiches.clone();
    {
        let mut li = Liste::neuve(wd, inp, zone, &mut haut, &mut tenu, "");
        if li.oui("Enregistrer mes parties", &mut sh.settings.record) {
            sh.settings.save();
        }
        if let Some(m) = &l.message {
            li.note(m, ROUGE);
        }
        if fiches.is_empty() {
            li.note("Aucune relecture pour l'instant.", DOUX);
        }
        for f in &fiches {
            let texte = l.renommer.as_ref().filter(|r| r.0 == f.chemin).map(|r| r.1.clone());
            let dit = match (&f.entete, &f.erreur) {
                (Some(e), _) => format!("{} · {} · {}", crate::saves::ago(e.debut, now), rel::temps(e.duree_ms), rel::taille(f.taille)),
                (None, Some(e)) => e.clone(),
                _ => String::new(),
            };
            let Some(r) = li.carte(if texte.is_some() { "" } else { &f.nom }, if texte.is_some() { "" } else { &dit }, 150.0 * s, f.erreur.is_none()) else { continue };
            let wd = &mut *li.wd;
            let c = 18.0 * s;
            let (y, mut x) = (r[1] + 8.0 * s, r[0] + r[2] - 94.0 * s);
            if let Some(t) = &texte {
                wd.field(r[0] + 6.0 * s, y, r[2] - 160.0 * s, c, "", t, true, clin);
                garder |= wd.button(x, y, 86.0 * s, c, "Garder");
                continue;
            }
            if wd.button(x, y, 86.0 * s, c, "Regarder") {
                match &f.erreur {
                    Some(e) => l.message = Some(e.clone()),
                    None => action = Action::Replay(f.chemin.clone()),
                }
            }
            let sure = l.condamnee.as_ref() == Some(&f.chemin);
            x -= 24.0 * s;
            if icone(wd, x, y, c, if sure { Icone::Coche } else { Icone::Corbeille }, if sure { "Confirmer la suppression" } else { "Supprimer" }) {
                if sure {
                    if !rel::supprimer(&f.chemin) {
                        l.message = Some(format!("Impossible de supprimer « {} »", f.nom));
                    }
                    (l.condamnee, relire) = (None, true);
                } else {
                    l.condamnee = Some(f.chemin.clone());
                }
            }
            if !sure && icone(wd, x - 22.0 * s, y, c, Icone::Crayon, "Renommer") {
                (l.renommer, l.condamnee) = (Some((f.chemin.clone(), f.nom.clone())), None);
            }
        }
        li.fin();
    }
    if let Some((p, mut t)) = l.renommer.take() {
        type_into(&mut t, inp, rel::NOM_MAX, seed_char);
        if garder || entre(inp) {
            l.message = rel::renommer(&p, &t).err();
            relire = true;
        } else {
            l.renommer = Some((p, t));
        }
    }
    if relire {
        l.relire();
    }
    (sh.reglage_defile, sh.reglage_tenu) = (haut, tenu);
    action
}

/// Les statistiques de cette partie.
pub(crate) fn statistiques(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32)) {
    use shared::kiroku as k;
    let s = wd.s;
    if entete(wd, "Statistiques") {
        sh.screen = Screen::Pause;
        return;
    }
    let mut haut = sh.reglage_defile;
    let mut tenu = sh.reglage_tenu.take();
    let zone = colonne(wd, (w, h), 560.0);
    if let Some(n) = onglets(wd, zone[0] + zone[2] + 13.0 * s, 10.0 * s, &["Général", "Objets", "Créatures"], sh.stats_tab as usize) {
        sh.stats_tab = n as u8;
        haut = Default::default();
    }
    let stats = sh.game.as_ref().and_then(|g| g.kiroku.clone());
    let mut l = Liste::neuve(wd, inp, zone, &mut haut, &mut tenu, "");
    if let Some(st) = stats {
        // Chaque ligne : un nom, puis ses colonnes, alignees a droite.
        let (mut rows, heads): (Vec<(String, Vec<String>)>, Vec<&str>) = match sh.stats_tab {
            0 => (k::CUSTOM.iter().map(|(id, _, label, unit)| (label.to_string(), vec![k::format(*unit, st.get(*id))])).collect(), vec![]),
            1 => (st.items.iter().map(|(id, c)| (shared::items::name(*id), c.iter().map(|n| if *n == 0 { "-".into() } else { n.to_string() }).collect())).collect(), k::ITEM_COLUMNS.to_vec()),
            _ => (st.mobs.iter().map(|(id, c)| (crate::menu::bare(&shared::mobs::label(*id)), vec![c[0].to_string(), c[1].to_string()])).collect(), vec!["Tuées", "Nous ont tués"]),
        };
        if !heads.is_empty() {
            rows.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let cw = if heads.is_empty() { zone[2] * 0.4 } else { (zone[2] * 0.7 / heads.len() as f32).floor() };
        let droite = |i: usize, n: usize| zone[0] + zone[2] - 8.0 * s - (n - 1 - i) as f32 * cw;
        if rows.is_empty() {
            l.note("Rien encore.", DOUX);
        } else if let Some(r) = (!heads.is_empty()).then(|| l.place("", 14.0)).flatten() {
            for (i, t) in heads.iter().enumerate() {
                let t = coupe(&crate::langue::tr(t), cw - 4.0 * s, 0.9 * s);
                l.wd.ui.gras(droite(i, heads.len()) - Ui::large(&t, 0.9 * s, 1), r[1] + 3.0 * s, 0.9 * s, &t, DOUX);
            }
        }
        for (n, (nom, vals)) in rows.iter().enumerate() {
            let Some(r) = l.place("", 14.0) else { continue };
            if n % 2 == 0 {
                l.wd.ui.rond(r[0], r[1], r[2], r[3], 3.0 * s, voile(PANNEAU, 0.55));
            }
            l.wd.ui.text(r[0] + 8.0 * s, r[1] + 3.0 * s, s, &coupe(&crate::langue::tr(nom), zone[2] - vals.len() as f32 * cw, s), TEXTE);
            for (i, v) in vals.iter().enumerate() {
                l.wd.ui.text(droite(i, vals.len()) - Ui::text_width(v, s), r[1] + 3.0 * s, s, v, DOUX);
            }
        }
    } else {
        l.note("Chargement...", DOUX);
    }
    l.fin();
    (sh.reglage_defile, sh.reglage_tenu) = (haut, tenu);
}
