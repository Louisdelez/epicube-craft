//! Tout ce qui entoure la vue de l'atelier : les menus, la barre d'outils, la palette, les onglets de droite, la barre d'etat et les
//! dialogues.
use super::*;
use shared::science as sc;

const GAUCHE: f32 = 118.0;
const DROITE: f32 = 172.0;
const OUTIL: f32 = 15.0;

impl Atelier {
    pub(super) fn panneaux(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let ht = g.p(fe::LIGNE);
        let menus = [r[0], r[1], r[2], ht];
        let (annule, refait, couche, jusqua, mir, colle) = (self.passe.is_empty(), self.futur.is_empty(), self.couche.is_some(), self.jusqua, self.miroir, self.copie.is_empty());
        let fichier = || vec![
            ligne(C_NEUF, "Nouveau…").touche("Ctrl N"), ligne(C_OUVRIR, "Ouvrir…").touche("Ctrl O"), ligne(C_INSERER, "Insérer…"), ligne(C_GARDER, "Enregistrer").touche("Ctrl S"),
            ligne(C_PUBLIER, "Publier dans la bibliothèque…").filet(), ligne(C_BIBLI, "Ouvrir la bibliothèque"),
        ];
        let edition = || vec![
            ligne(C_ANNULER, "Annuler").touche("Ctrl Z").eteinte(annule), ligne(C_REFAIRE, "Rétablir").touche("Ctrl Y").eteinte(refait),
            ligne(C_TOUT, "Tout choisir").touche("Ctrl A").filet(), ligne(C_COPIER, "Copier").touche("Ctrl C"), ligne(C_COUPER, "Couper").touche("Ctrl X"), ligne(C_COLLER, "Coller").touche("Ctrl V").eteinte(colle), ligne(C_EFFACER, "Effacer le choix").touche("Suppr"),
            ligne(C_TOURNER_X, "Tourner autour de l'axe est-ouest").filet(), ligne(C_TOURNER_X + 1, "Tourner autour de l'axe debout"), ligne(C_TOURNER_X + 2, "Tourner autour de l'axe nord-sud"),
            ligne(C_RENVERSER_X, "Retourner d'est en ouest"), ligne(C_RENVERSER_X + 1, "Retourner de haut en bas"), ligne(C_RENVERSER_Z, "Retourner du nord au sud"),
            ligne(C_MIROIR_X, "Miroir est-ouest").coche(mir[0]).filet(), ligne(C_MIROIR_X + 1, "Miroir haut-bas").coche(mir[1]), ligne(C_MIROIR_Z, "Miroir nord-sud").coche(mir[2]),
            ligne(C_TAILLE, "Taille du terrain…").filet(),
        ];
        let affichage = || {
            let mut l = vec![ligne(C_VOLER, "Bâtir en volant").touche("Tab"), ligne(C_CENTRER, "Voir tout")];
            l.extend(["Vue de l'est", "Vue de l'ouest", "Vue de dessus", "Vue de dessous", "Vue du sud", "Vue du nord"].iter().enumerate().map(|(k, n)| ligne(C_FACE + k as u32, n)));
            l.push(ligne(C_COUCHE, "Travailler couche par couche").coche(couche).filet());
            l.push(ligne(C_LISSE, "Montrer l'ouvrage fini, lisse").touche("L").coche(self.lisse));
            l.push(ligne(C_JUSQUA, "Montrer jusqu'à l'étape en cours").coche(jusqua));
            l
        };
        let schema = || vec![ligne(C_COUCHES, "Faire une étape par couche"), ligne(C_PUBLIER, "Publier dans la bibliothèque…"), ligne(C_BIBLI, "Ouvrir la bibliothèque")];
        let aide = || vec![ligne(C_TOUCHES, "Touches et gestes")];
        let pris = g.barre(menus, &[("Fichier", &fichier), ("Édition", &edition), ("Affichage", &affichage), ("Schéma", &schema), ("Aide", &aide)]);
        if let Some(c) = pris {
            self.faire(c, g, b);
        }
        let outils = [r[0], menus[1] + ht, r[2], g.p(OUTIL + 3.0)];
        self.outils(g, outils, b);
        let bas = g.p(12.0);
        let y = outils[1] + outils[3];
        let h = r[1] + r[3] - y - bas;
        let etroit = r[2] < g.p(480.0);
        let (lg, ld) = (g.p(GAUCHE), g.p(if etroit { 150.0 } else { DROITE }));
        let centre = [r[0] + lg, y, r[2] - lg - ld, h];
        // La vue d'abord : les panneaux passent devant.
        let souris = g.souris;
        g.souris &= self.modale.is_none();
        self.scene(g, centre);
        self.palette(g, [r[0], y, lg, h], b);
        self.cote(g, [r[0] + r[2] - ld, y, ld, h], b);
        self.statut(g, [r[0], r[1] + r[3] - bas, r[2], bas], b);
        g.souris = souris;
        if let Some(m) = self.modale {
            self.dialogue(g, r, m, b);
        }
    }

    fn outils(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        g.plein(r, PANNEAU);
        g.plein([r[0], r[1] + r[3] - g.k * 0.5, r[2], g.k * 0.5], BORD);
        let c = g.p(OUTIL);
        let y = r[1] + (r[3] - c) / 2.0;
        let mut x = r[0] + g.p(3.0);
        for (nom, on, vole) in [("Souris", !self.vole, false), ("Bâtir", self.vole, true)] {
            let t = mot(nom);
            let q = [x, y, g.large(&t) + g.p(10.0), c];
            if g.bouton(q, &t, if on { Genre::Choisi } else { Genre::Simple }) {
                self.voler(vole);
            }
            g.aide(num(nom, 1), q, &mot(if vole { "Voler au-dessus du terrain et bâtir comme dans le monde (Tab)" } else { "Tourner autour, et se servir des outils (Tab)" }));
            x += q[2] + g.p(1.0);
        }
        x += g.p(5.0);
        for (o, d, a, _) in OUTILS {
            if g.outil([x, y, c, c], d, &mot(a), self.outil == o && !self.vole) {
                self.voler(false);
                self.outil = o;
            }
            x += c + g.p(1.0);
        }
        x += g.p(5.0);
        let mut faire = None;
        for (d, a, code, on) in [
            (&fe::ANNULER, "Annuler", C_ANNULER, false),
            (&fe::REFAIRE, "Rétablir", C_REFAIRE, false),
            (&fe::MIROIR, "Miroir : bâtir des deux côtés à la fois", C_MIROIR_X, self.miroir[0]),
            (&fe::ETAGES, "Travailler couche par couche", C_COUCHE, self.couche.is_some()),
            (&fe::OEIL, "Voir tout", C_CENTRER, false),
            (&fe::DISQUE, "Enregistrer", C_GARDER, false),
        ] {
            if g.outil([x, y, c, c], d, &mot(a), on) {
                faire = Some(code);
            }
            x += c + g.p(1.0);
        }
        if let Some(c) = self.couche {
            let mut v = c as i32 + 1;
            x += g.p(4.0);
            if g.compteur(num("couche", 0), [x, y, g.p(58.0), c.max(1) as f32 * 0.0 + g.p(OUTIL)], &mut v, 1, self.o.dims[1] as i32, &format!(" / {}", self.o.dims[1])) {
                self.couche = Some(v as usize - 1);
                self.mailles.tout(&self.o);
            }
            x += g.p(62.0);
        }
        // A droite : la taille d'un cube.
        let t = mots("1 cube = {}", &[&longueur(self.o.pas as f64 * 1e-9)]);
        let l = g.large(&t) + g.p(20.0);
        let q = [r[0] + r[2] - l - g.p(4.0), y, l, c];
        if q[0] > x {
            if g.bouton(q, &t, Genre::Simple) {
                faire = Some(C_TAILLE);
            }
            g.aide(num("cube", 0), q, &mot("La vraie taille d'un cube. Clique pour la changer."));
        }
        if let Some(c) = faire {
            self.faire(c, g, b);
        }
    }

    /// A gauche : les matieres, la forme du cube, sa mesure, son sens.
    fn palette(&mut self, g: &mut Gui, r: Rect, b: &Commun) {
        g.plein(r, PANNEAU);
        let m = b.machine();
        let ma = g.p(4.0);
        let l = r[2] - 2.0 * ma;
        let x = r[0] + ma;
        let mut y = r[1] + g.p(4.0);
        // La barre des neuf corps.
        let c = ((l - g.p(8.0)) / 9.0).floor();
        for k in 0..9 {
            let q = [x + k as f32 * (c + g.p(1.0)), y, c, c];
            g.plein(q, if k == self.case { BLEU } else { CREUX });
            self.pastille(g, [q[0] + g.k, q[1] + g.k, c - 2.0 * g.k, c - 2.0 * g.k], &self.barre[k].clone());
            g.aide(num("barre", k), q, &format!("{} : {}", k + 1, dit_corps(&self.barre[k])));
            if g.clic(q) {
                self.case = k;
            }
        }
        y += c + g.p(4.0);
        // La forme du cube.
        let pas = self.o.pas;
        let mut c = self.corps();
        let nom = |f: Forme| FORMES.iter().find(|x| x.0 == f).map_or("", |x| x.1);
        let demi = ((l - g.p(2.0)) / 2.0).floor();
        let h = g.p(fe::LIGNE);
        let choisies = formes(pas);
        let refus = |f: Forme| m.accepte(&Corps { forme: f, mesure: mesures(f, pas).last().copied().unwrap_or(0), ..c }).is_err();
        if let Some(k) = g.deroulante(num("forme", 0), [x, y, demi, h], &mot(nom(c.forme)), &|| choisies.iter().enumerate().map(|(k, f)| ligne(k as u32, f.1).coche(f.0 == c.forme).eteinte(refus(f.0))).collect()) {
            let f = choisies[k as usize].0;
            let l = mesures(f, pas);
            c = Corps { taille: if matches!(f, Forme::Massif | Forme::Aimant | Forme::Coulisse) { c.taille } else { (0, 0) }, forme: f, mesure: l.iter().copied().find(|x| *x as u32 >= if f == Forme::Grave { m.fin } else { 0 }).max(l.get(l.len() / 2).copied().filter(|_| f != Forme::Grave)).unwrap_or(0), axe: if matches!(f, Forme::Bobine | Forme::Aimant | Forme::Coulisse | Forme::Perce) { c.axe.max(2) } else { 0 }, ..c };
        }
        let l_ = mesures(c.forme, pas);
        if !l_.is_empty() {
            if let Some(k) = g.deroulante(num("mesure", 0), [x + demi + g.p(2.0), y, demi, h], &mesure(&c), &|| l_.iter().enumerate().map(|(k, v)| Ligne { code: k as u32, nom: mesure(&Corps { mesure: *v, ..c }), coche: *v == c.mesure, eteinte: c.forme == Forme::Grave && (*v as u32) < m.fin, ..Default::default() }).collect()) {
                c.mesure = l_[k as usize];
            }
        }
        y += h + g.p(2.0);
        if matches!(c.forme, Forme::Bobine | Forme::Aimant | Forme::Coulisse | Forme::Perce) {
            let aimant = c.forme == Forme::Aimant;
            let t = if aimant { mots("Nord vers : {}", &[&mot(FACES_DITES[c.axe as usize % 6])]) } else { mots("Axe : {}", &[&mot(["est-ouest", "debout", "nord-sud"][c.axe as usize / 2 % 3])]) };
            if g.bouton([x, y, l, h], &t, Genre::Simple) {
                c.axe = if aimant { (c.axe + 1) % 6 } else { (c.axe / 2 * 2 + 2) % 6 };
            }
            y += h + g.p(2.0);
        }
        // Sa taille : cube, dalle, escalier, pente, rondin... et le sens ou elle se pose.
        if c.se_taille() {
            const PAR: usize = 9;
            let cote = ((l - g.p(8.0)) / PAR as f32).floor();
            for (t, x_) in taille::TAILLES.iter().enumerate() {
                let q = [x + (t % PAR) as f32 * (cote + g.p(1.0)), y + (t / PAR) as f32 * (cote + g.p(1.0)), cote, cote];
                g.plein(q, if t as u8 == c.taille.0 { BLEU } else if g.sur(q) { SURVOL } else { CREUX });
                g.ui.tile(q[0] + g.k, q[1] + g.k, cote - 2.0 * g.k, crate::pieces::tuile_de_taille(t as u8), 1.0, [1.0; 4]);
                g.aide(num("taille", t), q, &mot(x_.nom));
                if g.clic(q) {
                    c = c.en((t as u8, 0));
                    self.sens_libre = true;
                }
            }
            y += taille::TAILLES.len().div_ceil(PAR) as f32 * (cote + g.p(1.0)) + g.p(1.0);
            if !c.entier() {
                let t = if self.sens_libre { mot("Sens : face visée") } else { mots("Sens : {} sur {}", &[&(taille::sens(c.taille.0).iter().position(|s| *s == c.taille.1).unwrap_or(0) + 1).to_string(), &taille::sens(c.taille.0).len().to_string()]) };
                let q = [x, y, l, h];
                self.barre[self.case] = c;
                if g.bouton(q, &t, Genre::Simple) {
                    self.tourner_la_forme();
                    c = self.corps();
                }
                g.aide(num("sens", 0), q, &mot("Tourner cette forme (X)"));
                y += h + g.p(2.0);
            }
        }
        self.barre[self.case] = c;
        // Les matieres.
        let _ = g.champ(num("chercher", 0), [x, y, l, h], &mut self.cherche, &mot("Chercher une matière"), 24);
        y += h + g.p(2.0);
        let fam = ["Toutes", "Mon sac", "Métaux", "Isolants", "Semi-conducteurs", "Liquides et vide"];
        if let Some(k) = g.deroulante(num("famille", 0), [x, y, l, h], &mot(fam[self.famille]), &|| fam.iter().enumerate().map(|(k, f)| ligne(k as u32, f)).collect()) {
            self.famille = k as usize;
        }
        y += h + g.p(3.0);
        let zone = [r[0], y, r[2], r[1] + r[3] - y];
        let cherche = bureau_nu(&self.cherche);
        // D'abord ce que l'on a dans son sac : la planche de cerisier, la perle, la laine teinte ; puis toutes les matieres.
        let mut liste: Vec<(Corps, String)> = Vec::new();
        if self.famille == 0 || self.famille == 1 {
            for c in b.matieres().iter().flatten().filter_map(sortes::du_stack) {
                if !liste.iter().any(|x| x.0 == c) {
                    liste.push((c, dit_corps(&c)));
                }
            }
        }
        if self.famille == 0 && b.creatif && cherche.len() >= 3 {
            // En creation, tout objet qui porte ce nom.
            for c in shared::commands::all_items().into_iter().filter(|id| bureau_nu(&shared::items::name(*id)).contains(&cherche)).take(60).filter_map(|id| sortes::du_stack(&shared::items::Stack::new(id, 1))) {
                if !liste.iter().any(|x| x.0 == c) {
                    liste.push((c, dit_corps(&c)));
                }
            }
        }
        if self.famille != 1 {
            liste.extend(sortes::matieres_du_choix().filter(|k| famille(matieres::matiere(*k).nature, self.famille)).map(Corps::massif).filter(|c| c.m().mot != "piece").map(|c| (c, dit_corps(&c))));
        }
        liste.retain(|x| cherche.is_empty() || bureau_nu(&x.1).contains(&cherche));
        let hl = g.p(13.0);
        let d = g.defiler(num("matieres", 0), zone, liste.len() as f32 * hl);
        g.debut(zone);
        for (i, (essai, n)) in liste.iter().enumerate() {
            let q = [zone[0], zone[1] + i as f32 * hl - d, zone[2] - g.p(5.0), hl];
            if q[1] + hl < zone[1] || q[1] > zone[1] + zone[3] {
                continue;
            }
            let (k, essai) = (&essai.matiere, *essai);
            let non = m.accepte(&essai).err();
            let essai = essai.en(c.taille);
            if *k == c.matiere && essai.sorte() == c.sorte() {
                g.plein(q, NUANCE);
            } else if g.sur(q) {
                g.plein(q, SURVOL);
            }
            self.pastille(g, [q[0] + ma, q[1] + g.k * 1.5, g.p(10.0), g.p(10.0)], &essai.en(Default::default()));
            g.dans([q[0] + g.p(18.0), q[1], q[2] - g.p(20.0), hl], n, if non.is_some() { PALE } else { TEXTE }, false);
            if let Some(e) = non {
                g.aide(num("refus", i), q, &mot(e.dit()));
            } else {
                let x = matieres::matiere(*k);
                g.aide(num("matiere", i), q, &format!("{} · {} kg/m³ · {} °C", n, x.densite.round(), (x.fusion - 273.0).round()));
            }
            if g.clic(q) {
                let avant = self.barre[self.case];
                // Une matiere pure garde la forme choisie ; une nuance est toujours pleine.
                self.barre[self.case] = if essai.sorte() != 0 || avant.sorte() != 0 { essai } else { Corps { matiere: *k, ..avant } };
            }
        }
        g.fin();
    }
    /// Le petit carre d'un corps : la texture de sa matiere.
    fn pastille(&self, g: &mut Gui, r: Rect, c: &Corps) {
        let (t, teinte) = scene::tuile(c, 2);
        if !c.entier() {
            let k = crate::pieces::teinte(c).map(|v| (v as f32 / 200.0).min(1.0));
            return g.ui.tile(r[0], r[1], r[2], crate::pieces::tuile_de_taille(c.taille.0), 1.0, [k[0], k[1], k[2], 1.0]);
        }
        g.ui.tile(r[0], r[1], r[2], t, 1.0, [teinte[0] as f32 / 255.0, teinte[1] as f32 / 255.0, teinte[2] as f32 / 255.0, 1.0]);
    }

    /// A droite : l'ouvrage, ses etapes, ses modules, le banc, la fabrication.
    fn cote(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        g.plein(r, PANNEAU);
        let h = g.p(fe::LIGNE);
        let noms: Vec<String> = ["Plan", "Étapes", "Module", "Banc", "Faire"].iter().map(|n| mot(n)).collect();
        g.onglets([r[0], r[1], r[2], h], &noms, &mut self.onglet);
        let c = [r[0] + g.p(5.0), r[1] + h + g.p(4.0), r[2] - g.p(10.0), r[3] - h - g.p(6.0)];
        g.debut([r[0], r[1] + h, r[2], r[3] - h]);
        match self.onglet {
            0 => self.fiche(g, c),
            1 => self.etapes(g, c),
            2 => self.module(g, c, b),
            3 => self.banc(g, c),
            _ => self.fabrique(g, c, b),
        }
        g.fin();
    }

    fn fiche(&mut self, g: &mut Gui, r: Rect) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        let mut nom = std::mem::take(&mut self.o.nom);
        let avant = nom.clone();
        g.champ(num("nom", 0), [r[0], y, r[2], h], &mut nom, &mot("Nom de l'ouvrage"), 40);
        self.change |= nom != avant;
        self.o.nom = nom;
        y += h + g.p(5.0);
        let d = at::taille(&self.o);
        let l = [
            (mot("Terrain"), format!("{} × {} × {}", self.o.dims[0], self.o.dims[1], self.o.dims[2])),
            (mot("Un cube"), longueur(self.o.pas as f64 * 1e-9)),
            (mot("Vraie taille"), format!("{} × {} × {}", longueur(d[0]), longueur(d[1]), longueur(d[2]))),
            (mot("Cubes"), self.bilan.cubes.to_string()),
            (mot("Masse"), kilos(self.bilan.masse)),
            (mot("Dans l'eau"), match self.bilan.flotte { Some(true) => mot("il flotte"), Some(false) => mot("il coule"), None => "—".into() }),
        ];
        for (n, v) in l {
            g.dans([r[0], y, r[2], g.p(10.0)], &n, DOUX, false);
            let x = g.large(&n) + g.p(6.0);
            let v = g.court(&v, r[2] - x);
            g.txt(r[0] + r[2] - g.large(&v), y + g.k, &v, TEXTE);
            y += g.p(10.5);
        }
        y += g.p(4.0);
        // De quoi il est fait.
        g.plein([r[0], y, r[2], g.k * 0.5], FILET);
        y += g.p(3.0);
        let l = compte(&self.o, None);
        let zone = [r[0], y, r[2], (r[1] + r[3] - y) * if self.bilan.avis.is_empty() && self.bilan.mesures.is_empty() { 1.0 } else { 0.5 }];
        self.liste(g, "faits", zone, &l);
        y += zone[3] + g.p(3.0);
        // Ce que le noyau remarque.
        let mut t: Vec<(String, fe::Coul)> = self.bilan.avis.iter().map(|a| (crate::redire(a.clone()), ORANGE)).collect();
        t.extend(self.bilan.mesures.iter().map(|a| (crate::redire(a.clone()), VERT)));
        self.phrases(g, "avis", [r[0], y, r[2], r[1] + r[3] - y], &t);
    }
    /// Des corps et leur nombre de cubes ; un clic prend ce corps en main.
    fn liste(&mut self, g: &mut Gui, id: &str, zone: Rect, l: &[(Corps, u32)]) {
        let hl = g.p(12.0);
        let d = g.defiler(num(id, 0), zone, l.len() as f32 * hl);
        g.debut(zone);
        for (i, (c, n)) in l.iter().enumerate() {
            let q = [zone[0], zone[1] + i as f32 * hl - d, zone[2] - g.p(5.0), hl];
            if g.sur(q) {
                g.plein(q, SURVOL);
            }
            self.pastille(g, [q[0] + g.k, q[1] + g.k, g.p(10.0), g.p(10.0)], c);
            let n = n.to_string();
            let ln = g.large(&n);
            g.dans([q[0] + g.p(14.0), q[1], q[2] - g.p(18.0) - ln, hl], &dit_corps(c), TEXTE, false);
            g.txt(q[0] + q[2] - ln - g.k, q[1] + g.p(2.0), &n, DOUX);
            if g.clic(q) {
                self.barre[self.case] = *c;
            }
        }
        g.fin();
    }
    fn phrases(&self, g: &mut Gui, id: &str, zone: Rect, l: &[(String, fe::Coul)]) {
        if zone[3] < g.p(8.0) {
            return;
        }
        let large = zone[2] - g.p(7.0);
        let l: Vec<(String, fe::Coul)> = l.iter().flat_map(|(t, c)| crate::atelier::couper(t, large, g.k).into_iter().map(|t| (t, *c))).collect();
        let d = g.defiler(num(id, 1), zone, l.len() as f32 * g.p(10.0));
        g.debut(zone);
        for (i, (t, c)) in l.iter().enumerate() {
            g.txt(zone[0], zone[1] + i as f32 * g.p(10.0) - d, t, *c);
        }
        g.fin();
    }

    fn etapes(&mut self, g: &mut Gui, r: Rect) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        if let Some(gu) = &self.guide {
            // On monte un schema : ou l'on en est, ce qui manque, et si l'on a de quoi.
            let n = gu.s.etapes.len();
            let part = 1.0 - gu.reste as f32 / gu.s.pleins().max(1) as f32;
            g.dans([r[0], y, r[2], g.p(10.0)], &mots("Étape {} sur {}", &[&(gu.etape + 1).min(n).to_string(), &n.to_string()]), JAUNE, false);
            y += g.p(11.0);
            g.plein([r[0], y, r[2], g.p(4.0)], CREUX);
            g.plein([r[0], y, r[2] * part, g.p(4.0)], BLEU);
            y += g.p(7.0);
            if let Some(et) = gu.s.etapes.get(gu.etape) {
                y += g.long([r[0], y, r[2], 0.0], &crate::redire(et.nom.clone()), TEXTE) + g.k;
                y += g.long([r[0], y, r[2], 0.0], &crate::redire(et.note.clone()), DOUX) + g.k;
            }
            y += g.long([r[0], y, r[2], 0.0], &mots("Couche {} : {} cubes. Étape : {}. En tout : {}.", &[&(gu.couche + 1).to_string(), &gu.ici.to_string(), &gu.manque.to_string(), &gu.reste.to_string()]), TEXTE) + g.p(3.0);
            // Les corps de cette etape : ce qu'il en reste a poser, ce que le sac permet.
            let mut l: std::collections::BTreeMap<u8, u32> = Default::default();
            for i in (0..gu.s.cases.len()).filter(|i| gu.s.cases[*i] != 0 && gu.s.quand[*i] as usize == gu.etape && self.o.corps_de(*i) != gu.s.corps_de(*i)) {
                *l.entry(gu.s.cases[i]).or_default() += 1;
            }
            let l: Vec<(Corps, u32, Option<u32>)> = l.into_iter().map(|(k, n)| { let c = gu.s.corps[k as usize - 1]; (c, n, gu.reserve.as_ref().and_then(|r| r.assez(&c))) }).collect();
            for (c, n, assez) in l {
                let bon = assez.is_none_or(|a| a >= n);
                self.pastille(g, [r[0] + g.k, y + g.k, g.p(10.0), g.p(10.0)], &c);
                let t = match assez { None => n.to_string(), Some(a) => mots("{}, dans ton sac {}", &[&n.to_string(), &a.min(n).to_string()]) };
                g.dans([r[0] + g.p(14.0), y, r[2] - g.p(14.0), g.p(12.0)], &dit_corps(&c), TEXTE, false);
                y += g.p(11.0);
                g.dans([r[0] + g.p(14.0), y, r[2] - g.p(14.0), g.p(12.0)], &t, if bon { DOUX } else { ORANGE }, false);
                y += g.p(13.0);
            }
            y += g.long([r[0], y, r[2], 0.0], &mot(if self.vole { "Comme dans le monde : clic droit pour poser le cube que tu vises, clic gauche pour le casser. Garde le clic et avance." } else { "Clique sur un cube en transparence, ou Tab pour voler et bâtir comme dans le monde." }), PALE) + g.p(4.0);
            if g.bouton([r[0], y, r[2], h], &mot("Ne plus suivre le schéma"), Genre::Simple) {
                self.guide = None;
                self.couche = None;
                self.mailles.tout(&self.o);
            }
            return;
        }
        if self.plan {
            y += g.long([r[0], y, r[2], 0.0], &mot("C'est un schéma, pas encore un objet."), JAUNE) + g.k;
            if g.bouton([r[0], y, r[2], h], &mot("Le monter cube par cube"), Genre::Fort) {
                self.monter_ce_plan();
                return;
            }
            y += h + g.p(5.0);
        }
        // On ecrit ses propres etapes : ce qu'on pose va a l'etape choisie.
        let bas = g.p(84.0);
        let zone = [r[0], y, r[2], r[1] + r[3] - y - bas - h - g.p(8.0)];
        let mut n = vec![0u32; self.o.etapes.len()];
        for ((e, _), k) in self.o.compte() {
            if let Some(x) = n.get_mut(e as usize) {
                *x += k;
            }
        }
        g.plein(zone, CREUX);
        let hl = g.p(12.0);
        let d = g.defiler(num("etapes", 0), zone, n.len() as f32 * hl);
        g.debut(zone);
        for (k, n) in n.iter().enumerate() {
            let q = [zone[0], zone[1] + k as f32 * hl - d, zone[2] - g.p(5.0), hl];
            if k == self.etape {
                g.plein(q, NUANCE);
            } else if g.sur(q) {
                g.plein(q, SURVOL);
            }
            let nom = &self.o.etapes[k].nom;
            let nom = if nom.is_empty() { mots("Étape {}", &[&(k + 1).to_string()]) } else { crate::redire(nom.clone()) };
            let t = n.to_string();
            let lt = g.large(&t);
            g.dans([q[0] + g.p(3.0), q[1], q[2] - lt - g.p(8.0), hl], &format!("{}. {nom}", k + 1), TEXTE, false);
            g.txt(q[0] + q[2] - lt - g.p(2.0), q[1] + g.p(2.0), &t, DOUX);
            if g.clic(q) {
                self.etape = k;
                if self.jusqua {
                    self.mailles.tout(&self.o);
                }
            }
        }
        g.fin();
        y = zone[1] + zone[3] + g.p(3.0);
        let t = h;
        let mut ordre = 0;
        for (k, (d, a)) in [(&fe::PLUS, "Ajouter une étape"), (&fe::CORBEILLE, "Enlever cette étape : ses cubes vont à la précédente"), (&fe::ANNULER, "La faire plus tôt"), (&fe::REFAIRE, "La faire plus tard"), (&fe::ETAGES, "Une étape par couche"), (&fe::OEIL, "Montrer jusqu'à l'étape en cours")].into_iter().enumerate() {
            if g.outil([r[0] + k as f32 * (t + g.p(2.0)), y, t, t], d, &mot(a), k == 5 && self.jusqua) {
                ordre = k + 1;
            }
        }
        let e = self.etape;
        match ordre {
            1 if self.o.etapes.len() < ETAPES_MAX => {
                self.tout_retenir();
                self.o.etapes.insert(e + 1, Etape::default());
                self.o.quand.iter_mut().filter(|q| **q as usize > e).for_each(|q| *q += 1);
                self.etape = e + 1;
            }
            2 if self.o.etapes.len() > 1 => {
                self.tout_retenir();
                self.o.etapes.remove(e);
                self.o.quand.iter_mut().filter(|q| **q as usize >= e && **q > 0).for_each(|q| *q -= 1);
                self.etape = e.saturating_sub(1);
            }
            3 | 4 => {
                let o = if ordre == 3 { e.wrapping_sub(1) } else { e + 1 };
                if o < self.o.etapes.len() {
                    self.tout_retenir();
                    self.o.etapes.swap(e, o);
                    self.o.quand.iter_mut().for_each(|q| *q = if *q as usize == e { o as u8 } else if *q as usize == o { e as u8 } else { *q });
                    self.etape = o;
                }
            }
            5 => {
                self.tout_retenir();
                self.o.par_couches();
                self.tout_refaire();
            }
            6 => {
                self.jusqua = !self.jusqua;
                self.mailles.tout(&self.o);
            }
            _ => {}
        }
        y += t + g.p(4.0);
        let e = self.etape.min(self.o.etapes.len() - 1);
        let mut x = std::mem::take(&mut self.o.etapes[e]);
        let avant = x.clone();
        g.champ(num("etape nom", e), [r[0], y, r[2], h], &mut x.nom, &mot("Ce que l'on fait à cette étape"), 60);
        y += h + g.p(2.0);
        g.champ(num("etape note", e), [r[0], y, r[2], h], &mut x.note, &mot("Un conseil à qui la refera"), 300);
        y += h + g.p(4.0);
        self.change |= x != avant;
        self.o.etapes[e] = x;
        g.long([r[0], y, r[2], 0.0], &mot("Ce que tu poses va à l'étape choisie. Celui qui suivra ton schéma la refera dans cet ordre."), PALE);
    }

    /// Un module de seize cubes : comment ses faces tiennent, et la puce qu'il porte.
    fn module(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        y += g.long([r[0], y, r[2], 0.0], &mot("Seize cubes font un module, entre les traits orange. Une face « Pivot » tourne, une face « Libre » touche sans tenir."), PALE) + g.p(4.0);
        let gr = self.o.grille();
        let mut m = self.module.unwrap_or_default().map(|x| x as i32);
        let tiers = ((r[2] - g.p(4.0)) / 3.0).floor();
        let mut change = false;
        for k in 0..3 {
            let q = [r[0] + k as f32 * (tiers + g.p(2.0)), y, tiers, h];
            m[k] = m[k].min(gr[k] as i32 - 1) + 1;
            change |= g.compteur(num("module", k), q, &mut m[k], 1, gr[k] as i32, "");
            m[k] -= 1;
        }
        let m = m.map(|x| x as u8);
        if change || self.module.is_none() {
            self.module = Some(m);
        }
        y += h + g.p(4.0);
        for f in 0..6u8 {
            let li = self.o.liaisons.get(&(m, f)).copied().unwrap_or_default();
            let k = LIAISONS.iter().position(|l| l.0 == li).unwrap_or(0);
            let q = [r[0], y, r[2], h];
            g.dans([q[0], y, g.p(50.0), h], &mot(FACES_DITES[f as usize]), DOUX, false);
            if let Some(n) = g.deroulante(num("liaison", f as usize), [q[0] + g.p(50.0), y, r[2] - g.p(50.0), h], &mot(LIAISONS[k].1), &|| LIAISONS.iter().enumerate().map(|(k, l)| ligne(k as u32, l.1).coche(l.0 == li)).collect()) {
                self.tout_retenir();
                self.o.liaisons.insert((m, f), LIAISONS[n as usize].0);
            }
            y += h + g.p(1.0);
        }
        y += g.p(5.0);
        // Sa puce : le trait le plus fin de ce qui y est grave.
        let grave = self.o.module(m).corps.iter().filter(|c| c.forme == Forme::Grave).map(|c| (c.mesure, c.m().transparente)).min();
        match grave {
            Some((trait_, verre)) => {
                let gravure = self.o.gravures.get(&m).cloned();
                let t = mot(if gravure.is_some() { "Ouvrir son circuit" } else { "Écrire son circuit" });
                if g.bouton([r[0], y, r[2], h], &t, Genre::Fort) {
                    b.a_ecrire = Some((m, gravure.unwrap_or_else(|| Gravure { circuit: sc::informatique::exemples::CLIGNOTANT.into(), programme: String::new() }), trait_, verre));
                }
            }
            None => {
                g.long([r[0], y, r[2], 0.0], &mot("Pour écrire une puce, pose ici du silicium « Gravé », ou du verre « Gravé » pour un écran."), PALE);
            }
        }
    }

    /// Le banc d'essai : l'ouvrage tourne vraiment, sous la tension que l'on regle.
    fn banc(&mut self, g: &mut Gui, r: Rect) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        let n = self.bilan.bornes.len();
        if self.bilan.pieces.is_empty() {
            g.long([r[0], y, r[2], 0.0], &mot("Rien à essayer pour l'instant."), PALE);
            return;
        }
        let dit = |b: &Borne| {
            let (m, f) = b;
            let ou = if self.bilan.pieces.len() > 1 { format!(" {}-{}-{}", m[0] + 1, m[1] + 1, m[2] + 1) } else { String::new() };
            format!("{}{ou}", mot(FACES_DITES[*f]))
        };
        let noms: Vec<String> = self.bilan.bornes.iter().map(dit).collect();
        let marche = self.essai.is_some();
        if n >= 2 {
            for (k, t, c) in [(0, "Borne +", ROUGE), (1, "Borne −", BLEU)] {
                g.dans([r[0], y, g.p(50.0), h], &mot(t), c, false);
                let ici = self.entre[k];
                if let Some(x) = g.deroulante(num("borne", k), [r[0] + g.p(50.0), y, r[2] - g.p(50.0), h], &noms[ici.min(n - 1)], &|| lignes(noms.iter().cloned(), ici)) {
                    if self.entre[1 - k] == x as usize {
                        self.entre[1 - k] = ici;
                    }
                    self.entre[k] = x as usize;
                    self.essai = None;
                }
                y += h + g.p(1.0);
            }
            y += g.p(3.0);
            let v = self.tension();
            g.dans([r[0], y, r[2], g.p(10.0)], &mots("Tension : {}", &[&sc::grandeur(v, "V")]), TEXTE, false);
            y += g.p(11.0);
            g.glissiere(num("volts", 0), [r[0], y, r[2], g.p(11.0)], &mut self.volts);
            y += g.p(15.0);
        } else {
            y += g.long([r[0], y, r[2], 0.0], &mot("Aucun conducteur n'arrive au bord de deux modules : le banc ne peut pas y brancher de courant."), PALE) + g.p(4.0);
        }
        if g.bouton([r[0], y, r[2], h], &mot(if marche { "Arrêter le banc" } else { "Mettre au banc" }), if marche { Genre::Vif } else { Genre::Fort }) {
            self.essai = if marche { None } else {
                let e = (n >= 2).then(|| (self.bilan.bornes[self.entre[0]], self.bilan.bornes[self.entre[1]]));
                Some(Essai::neuf(&self.bilan, e, self.tension()))
            };
            self.mailles.tout(&self.o);
        }
        y += h + g.p(4.0);
        let Some(e) = &mut self.essai else { return };
        let demi = ((r[2] - g.p(2.0)) / 2.0).floor();
        if g.bouton([r[0], y, demi, h], &mot("Lancer à la main"), Genre::Simple) {
            e.lancer();
        }
        if g.bouton([r[0] + demi + g.p(2.0), y, demi, h], &mot("Mettre le feu"), Genre::Simple) {
            e.allumer();
        }
        y += h + g.p(4.0);
        // L'ecran du banc.
        let ec = [r[0], y, r[2], g.p(46.0)];
        g.plein(ec, [0.03, 0.09, 0.07, 1.0]);
        for k in 1..8 {
            g.plein([ec[0] + ec[2] * k as f32 / 8.0, ec[1], g.k * 0.5, ec[3]], [0.1, 0.24, 0.18, 1.0]);
        }
        for k in 1..4 {
            g.plein([ec[0], ec[1] + ec[3] * k as f32 / 4.0, ec[2], g.k * 0.5], [0.1, 0.24, 0.18, 1.0]);
        }
        for (z, c) in [(0, JAUNE), (1, [0.4, 0.78, 1.0, 1.0])] {
            let max = e.courbe.iter().map(|v| v[z]).fold(1e-9, f32::max) * 1.1;
            let mut avant: Option<f32> = None;
            for (k, v) in e.courbe.iter().enumerate() {
                let (px, py) = (ec[0] + ec[2] * k as f32 / 200.0, ec[1] + ec[3] * (1.0 - v[z] / max) - g.k);
                let a = avant.unwrap_or(py);
                g.plein([px, a.min(py), (ec[2] / 200.0).max(1.0), (a - py).abs().max(g.k)], c);
                avant = Some(py);
            }
        }
        y += ec[3] + g.p(4.0);
        let mut l: Vec<(String, fe::Coul)> = Vec::new();
        if e.branche() {
            l.push((mots("Courant : {}", &[&sc::grandeur(e.amperes(), "A")]), [0.4, 0.78, 1.0, 1.0]));
        }
        for t in e.tours().iter().take(4) {
            l.push((mots("Tourne à {} tours par minute", &[&crate::atelier::nombre(*t)]), VERT));
        }
        l.push((mots("Le plus chaud : {} °C", &[&format!("{:.0}", e.chaud() - 273.15)]), TEXTE));
        if e.lumens() > 0.5 {
            l.push((mots("Lumière : {} lumens", &[&format!("{:.0}", e.lumens())]), JAUNE));
        }
        for c in &e.cede {
            l.push((mots("A cédé : {}", &[&mot(c)]), ROUGE));
        }
        l.push((mots("{} secondes au banc", &[&format!("{:.0}", e.temps)]), DOUX));
        if e.lent < 0.9 {
            l.push((mots("Le calcul va {} fois moins vite que le vrai temps.", &[&format!("{:.0}", 1.0 / e.lent.max(0.001))]), PALE));
        }
        self.phrases(g, "banc", [r[0], y, r[2], r[1] + r[3] - y], &l);
    }

    /// Faire l'ouvrage dans la machine devant laquelle on est.
    fn fabrique(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let h = g.p(fe::LIGNE);
        let m = b.machine();
        let mut y = r[1];
        g.dessin(r[0], y, &fe::MARTEAU, JAUNE);
        g.dans([r[0] + g.p(13.0), y, r[2] - g.p(13.0), g.p(10.0)], &mot(m.nom), TEXTE, false);
        y += g.p(12.0);
        y += g.long([r[0], y, r[2], 0.0], &mots("Cubes de {} au moins, ouvrage de {} au plus.", &[&longueur(m.fin as f64 * 1e-9), &longueur(m.grand as f64 * 1e-9)]), DOUX) + g.p(4.0);
        // Ce qu'elle est en train de faire.
        if let Some((nom, fait, faut, n)) = b.machine.travail.clone() {
            y += g.long([r[0], y, r[2], 0.0], &mots("En cours : {} × {}", &[&nom, &n.to_string()]), JAUNE) + g.k;
            g.plein([r[0], y, r[2], g.p(6.0)], CREUX);
            g.plein([r[0], y, r[2] * (fait / faut.max(1.0)).clamp(0.0, 1.0) as f32, g.p(6.0)], VERT);
            y += g.p(8.0);
            let w = b.machine.watts as f64;
            let t = if w < 1.0 { mot("Elle ne reçoit pas de courant : 240 volts entre deux de ses faces.") } else if b.machine.vite > 1.5 { mots("Reçoit {}, encore {} à l'heure du soleil, soit {} pour toi", &[&sc::grandeur(w, "W"), &duree((faut - fait) / w), &duree((faut - fait) / w / b.machine.vite as f64)]) } else { mots("Reçoit {}, encore {}", &[&sc::grandeur(w, "W"), &duree((faut - fait) / w)]) };
            y += g.long([r[0], y, r[2], 0.0], &t, if w < 1.0 { ORANGE } else { DOUX }) + g.p(3.0);
            if g.bouton([r[0], y, r[2], h], &mot("Arrêter la fabrication"), Genre::Vif) {
                b.envois.push(shared::proto::ClientMsg::Ouvrage { pos: b.machine.pos, ordre: at::Ordre::Arreter });
            }
            y += h + g.p(5.0);
        }
        if self.o.vide() {
            g.long([r[0], y, r[2], 0.0], &mot("Bâtis d'abord quelque chose sur le terrain."), PALE);
            return;
        }
        if let Some(gu) = &self.guide {
            g.long([r[0], y, r[2], 0.0], &mots("Le montage n'est pas fini : il reste {} cubes à poser.", &[&gu.reste.to_string()]), ORANGE);
            return;
        }
        if self.plan {
            // La bibliotheque ne donne qu'un schema : la machine ne le refait qu'une fois monte de ses mains.
            y += g.long([r[0], y, r[2], 0.0], &mot("C'est un schéma, pas encore un objet. Monte-le une fois toi-même, cube par cube, avec tes matériaux : la machine saura ensuite le refaire."), ORANGE) + g.p(4.0);
            if g.bouton([r[0], y, r[2], h], &mot("Le monter cube par cube"), Genre::Fort) {
                self.monter_ce_plan();
            }
            return;
        }
        let sait = m.sait(&self.o);
        let mut pret = true;
        if let Err((e, c)) = &sait {
            let c = c.map(|c| format!(" ({})", dit_corps(&c))).unwrap_or_default();
            y += g.long([r[0], y, r[2], 0.0], &format!("{}{c}", mot(e.dit())), ROUGE) + g.k;
            y += g.long([r[0], y, r[2], 0.0], &match self.bilan.pour { Some(k) => mots("Il faut : {}", &[&mot(at::MACHINES[k].nom)]), None => mot("Aucune machine ne sait le faire tel quel.") }, ORANGE) + g.p(4.0);
            pret = false;
        }
        if m.chassis > 0 && !b.creatif {
            let a = b.machine.chassis as usize;
            let bon = a >= m.chassis;
            g.dans([r[0], y, r[2], g.p(10.0)], &mots("Châssis autour : {} sur {}", &[&a.to_string(), &m.chassis.to_string()]), if bon { VERT } else { ORANGE }, false);
            y += g.p(11.0);
            pret &= bon;
        }
        if m.watts > 0.0 && !b.creatif {
            let e = m.energie(&self.o) * self.exemplaires as f64;
            y += g.long([r[0], y, r[2], 0.0], &mots("Énergie : {}, soit {} à pleine puissance", &[&sc::grandeur(e, "J"), &duree(e / m.watts)]), DOUX) + g.k;
        }
        y += g.p(3.0);
        // La matiere : ce qu'il faut, ce qu'on a.
        let bas = r[1] + r[3] - h - g.p(4.0);
        let l = at::cout(&self.o, self.exemplaires as u32);
        let zone = [r[0], y, r[2], bas - y - g.p(3.0)];
        let mut t: Vec<(String, fe::Coul)> = Vec::new();
        let sous_la_main = b.matieres();
        for (k, kg) in &l {
            let a = sortes::dans_le_sac(&sous_la_main, *k);
            let bon = a >= *kg || b.creatif;
            t.push((if b.creatif { format!("{} : {}", fe::nom_sorte(*k), kilos(*kg)) } else { mots("{} : {}, tu en as {}", &[&k.nom(), &kilos(*kg), &kilos(a)]) }, if bon { VERT } else { ORANGE }));
            pret &= bon;
        }
        // Les puces a souder : une autre machine les grave d'abord.
        for c in m.composants(&self.o) {
            let mut sac = sous_la_main.clone();
            let bon = b.creatif || at::prendre_puces(&mut sac, std::slice::from_ref(&c), self.exemplaires as u32).is_ok();
            t.push((format!("{} × {}", c.n * self.exemplaires as u32, crate::redire(c.nom())), if bon { VERT } else { ORANGE }));
            if !bon {
                t.push((mot("À graver d'abord, dans une autre machine."), ORANGE));
            }
            pret &= bon;
        }
        t.push((String::new(), DOUX));
        t.push((mot("Procédé"), TEXTE));
        for (i, p) in m.procede.iter().enumerate() {
            t.push((format!("{}. {}", i + 1, mot(p)), DOUX));
        }
        self.phrases(g, "faire", zone, &t);
        let lc = g.p(44.0);
        g.compteur(num("combien", 0), [r[0], bas, lc, h], &mut self.exemplaires, 1, 64, "");
        let occupe = b.machine.travail.is_some();
        let t = mot(if sait.is_err() { "Impossible ici" } else if occupe { "Occupée" } else { "Fabriquer" });
        if g.bouton([r[0] + lc + g.p(3.0), bas, r[2] - lc - g.p(3.0), h], &t, if pret && !occupe { Genre::Fort } else if sait.is_err() || occupe { Genre::Eteint } else { Genre::Simple }) {
            let mut o = self.o.clone();
            if o.nom.trim().is_empty() {
                o.nom = mot("Ouvrage");
            }
            o.ranger();
            bureau::retenir_monte(&o);
            b.envois.push(shared::proto::ClientMsg::Ouvrage { pos: b.machine.pos, ordre: at::Ordre::Fabriquer { ouvrage: o.ecrire(), n: self.exemplaires as u8 } });
        }
    }

    /// Au-dessus de la vue : la barre des neuf corps quand on vole, et ce que l'on vise.
    pub(super) fn etat_de_la_vue(&mut self, g: &mut Gui, r: Rect, vise: Option<Vise>) {
        if self.vole {
            let c = g.p(16.0);
            let x = (r[0] + (r[2] - 9.0 * (c + g.p(1.0))) / 2.0).floor();
            let y = r[1] + r[3] - c - g.p(6.0);
            for k in 0..9 {
                let q = [x + k as f32 * (c + g.p(1.0)), y, c, c];
                g.plein(q, [0.0, 0.0, 0.0, 0.55]);
                self.pastille(g, [q[0] + g.p(2.0), q[1] + g.p(2.0), g.p(12.0), g.p(12.0)], &self.barre[k].clone());
                if k == self.case {
                    g.cadre(q, [1.0; 4]);
                }
            }
            let t = dit_corps(&self.corps());
            g.txt((r[0] + (r[2] - g.large(&t)) / 2.0).floor(), y - g.p(11.0), &t, TEXTE);
            let t = mot("ZQSD ou WASD : voler · Espace, Maj : monter, descendre · Tab : rendre la souris");
            g.txt(r[0] + g.p(5.0), r[1] + g.p(5.0), &g.court(&t, r[2] - g.p(10.0)), [0.8, 0.85, 0.95, 0.75]);
        }
        if let Some(v) = vise {
            let p = v.cube;
            let mut t = format!("x {}  y {}  z {}", p[0] + 1, p[1] + 1, p[2] + 1);
            if let Some(c) = self.o.corps_en(p) {
                t = format!("{t}   {}", dit_corps(c));
            }
            g.txt(r[0] + g.p(5.0), r[1] + g.p(if self.vole { 16.0 } else { 5.0 }), &t, [0.75, 0.8, 0.9, 0.9]);
        }
        if self.message.1 > 0.0 {
            let t = g.court(&self.message.0, r[2] - g.p(30.0));
            let l = g.large(&t) + g.p(12.0);
            let q = [(r[0] + (r[2] - l) / 2.0).floor(), r[1] + g.p(18.0), l, g.p(14.0)];
            g.plein(q, [0.05, 0.07, 0.1, 0.92 * self.message.1.min(1.0)]);
            g.dans(q, &t, JAUNE, true);
        }
    }

    fn statut(&mut self, g: &mut Gui, r: Rect, b: &Commun) {
        g.plein(r, NUIT);
        let aide = if self.vole {
            "Clic gauche : casser · clic droit : poser · molette ou 1 à 9 : changer de matière"
        } else if self.essai.is_some() {
            "Au banc : l'ouvrage ne se change pas tant qu'il tourne"
        } else if self.depart.is_some() {
            "Clique où cela finit · Échap pour laisser"
        } else {
            match self.outil {
                Outil::Boite | Outil::Trait | Outil::Cylindre | Outil::Boule => "Clique où cela commence · Ctrl au deuxième clic pour creuser",
                Outil::Choix => "Clique un coin, puis l'autre",
                _ => "Clic droit : tourner · Maj + clic droit : glisser · molette : approcher",
            }
        };
        let droite = format!("{}  ·  {}", mots("{} cubes", &[&self.bilan.cubes.to_string()]), b.machine_dite());
        let l = g.large(&droite);
        g.dans([r[0] + g.p(5.0), r[1], r[2] - l - g.p(16.0), r[3]], &mot(aide), DOUX, false);
        g.txt(r[0] + r[2] - l - g.p(5.0), r[1] + g.p(2.0), &droite, DOUX);
    }

    // ---- Les dialogues ----

    fn dialogue(&mut self, g: &mut Gui, r: Rect, m: Modale, b: &mut Commun) {
        g.plein(r, [0.0, 0.0, 0.0, 0.45]);
        let (l, ha) = match m {
            Modale::Neuf => (250.0, 172.0),
            Modale::Taille => (250.0, 150.0),
            Modale::Ouvrir => (270.0, 230.0),
            Modale::Publier => (270.0, 214.0),
            Modale::Touches => (300.0, 252.0),
        };
        let (l, ha) = (g.p(l).min(r[2]), g.p(ha).min(r[3]));
        let q = [(r[0] + (r[2] - l) / 2.0).floor(), (r[1] + (r[3] - ha) / 2.0).floor(), l, ha];
        g.plein(q, PANNEAU);
        g.cadre(q, BLEU);
        let ht = g.p(15.0);
        g.plein([q[0], q[1], l, ht], TITRE);
        let titre = match m { Modale::Neuf => "Nouvel ouvrage", Modale::Ouvrir if self.saisie.genre == 1 => "Insérer un ouvrage", Modale::Ouvrir => "Ouvrir un ouvrage", Modale::Taille => "Taille du terrain", Modale::Publier => "Publier un schéma", Modale::Touches => "Touches et gestes" };
        g.dans([q[0] + g.p(6.0), q[1], l, ht], &mot(titre), TEXTE, false);
        let x = [q[0] + l - ht, q[1], ht, ht];
        if g.outil(x, &fe::CROIX, &mot("Fermer"), false) {
            self.modale = None;
            return;
        }
        let c = [q[0] + g.p(8.0), q[1] + ht + g.p(6.0), l - g.p(16.0), ha - ht - g.p(12.0)];
        g.debut(q);
        match m {
            Modale::Neuf | Modale::Taille => self.dialogue_taille(g, c, m, b),
            Modale::Ouvrir => self.dialogue_ouvrir(g, c),
            Modale::Publier => self.dialogue_publier(g, c, b),
            Modale::Touches => {
                let mut y = c[1];
                for (t, a) in [
                    ("Tab", "passer de la souris au vol, et revenir"), ("WASD, Espace, Maj", "voler ; Ctrl pour aller plus vite"), ("Clic gauche, droit", "en vol : casser, poser"), ("Clic du milieu", "en vol : prendre la même matière"),
                    ("1 à 9, molette", "changer de matière"), ("F", "changer de forme : dalle, escalier, pente…"), ("X", "tourner cette forme"), ("L", "voir l'ouvrage fini, lisse"), ("Clic droit tiré", "tourner autour de l'ouvrage"), ("Maj + clic droit", "glisser"), ("Molette", "approcher, éloigner"), ("Ctrl + molette", "changer de couche"),
                    ("P G B T C O R I S", "les outils"), ("Ctrl + deuxième clic", "creuser au lieu de remplir"), ("Ctrl Z, Ctrl Y", "annuler, rétablir"), ("Ctrl C, X, V", "copier, couper, coller le choix"),
                ] {
                    g.dans([c[0], y, g.p(100.0), g.p(11.0)], &mot(t), JAUNE, false);
                    g.dans([c[0] + g.p(104.0), y, c[2] - g.p(104.0), g.p(11.0)], &mot(a), TEXTE, false);
                    y += g.p(12.5);
                }
            }
        }
        g.fin();
    }

    /// L'echelle et le terrain : la taille d'un cube, combien de cubes, et la machine qu'il y faut.
    fn dialogue_taille(&mut self, g: &mut Gui, r: Rect, m: Modale, b: &Commun) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        if m == Modale::Neuf {
            g.champ(num("neuf", 0), [r[0], y, r[2], h], &mut self.saisie.nom, &mot("Nom de l'ouvrage"), 40);
            y += h + g.p(5.0);
        }
        let l1 = g.p(80.0);
        g.dans([r[0], y, l1, h], &mot("Un cube mesure"), DOUX, false);
        let cotes = sc::ouvrage::cotes();
        let pas = self.saisie.pas;
        let ma = b.machine();
        if let Some(k) = g.deroulante(num("pas", 0), [r[0] + l1, y, r[2] - l1, h], &longueur(pas as f64 * 1e-9), &|| cotes.iter().enumerate().map(|(k, c)| Ligne { code: k as u32, nom: format!("{}{}", longueur(*c as f64 * 1e-9), if *c < ma.fin { "  ·" } else { "" }), coche: *c == pas, ..Default::default() }).collect()) {
            self.saisie.pas = cotes[k as usize];
        }
        y += h + g.p(4.0);
        for (k, n) in ["Largeur, d'est en ouest", "Hauteur", "Longueur, du nord au sud"].iter().enumerate() {
            g.dans([r[0], y, g.p(110.0), h], &mot(n), DOUX, false);
            g.compteur(num("dims", k), [r[0] + g.p(112.0), y, g.p(56.0), h], &mut self.saisie.dims[k], 1, COTE_MAX as i32, "");
            let t = longueur(self.saisie.dims[k] as f64 * self.saisie.pas as f64 * 1e-9);
            g.dans([r[0] + g.p(174.0), y, r[2] - g.p(174.0), h], &t, TEXTE, false);
            y += h + g.p(2.0);
        }
        y += g.p(4.0);
        let grand = self.saisie.dims.iter().max().copied().unwrap_or(1) as u64 * self.saisie.pas as u64;
        let ici = self.saisie.pas >= ma.fin && grand <= ma.grand;
        let t = if ici { mots("{} : elle sait le faire.", &[&mot(ma.nom)]) } else {
            match at::pour_taille(self.saisie.pas, grand) {
                Some(k) => mots("Ici, c'est : {}. Il faudra : {}.", &[&mot(ma.nom), &mot(at::MACHINES[k].nom)]),
                None => mot("Aucune machine ne fait si fin et si grand à la fois."),
            }
        };
        g.long([r[0], y, r[2], 0.0], &t, if ici { VERT } else { ORANGE });
        let bas = r[1] + r[3] - h;
        let moitie = ((r[2] - g.p(4.0)) / 2.0).floor();
        if g.bouton([r[0], bas, moitie, h], &mot("Laisser"), Genre::Simple) {
            self.modale = None;
        }
        if g.bouton([r[0] + moitie + g.p(4.0), bas, moitie, h], &mot(if m == Modale::Neuf { "Créer" } else { "Changer" }), Genre::Fort) {
            let dims = self.saisie.dims.map(|d| d as usize);
            if m == Modale::Neuf {
                self.garder_avant();
                let nom = std::mem::take(&mut self.saisie.nom);
                self.charger(Ouvrage::neuf(&nom, self.saisie.pas, dims));
            } else {
                self.tout_retenir();
                self.guide = None;
                self.o = self.o.retaille(dims);
                self.o.pas = self.saisie.pas;
                self.barre.iter_mut().for_each(|c| {
                    let l = mesures(c.forme, self.saisie.pas);
                    if !l.is_empty() && !l.contains(&c.mesure) {
                        c.mesure = l[l.len() / 2];
                    }
                });
                self.oeil = Oeil::devant(dims);
                self.tout_refaire();
                self.modale = None;
            }
        }
    }

    fn dialogue_ouvrir(&mut self, g: &mut Gui, r: Rect) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        let noms = [mot("Les miens"), mot("Pièces du jeu")];
        let mut k = self.saisie.modeles as usize;
        g.onglets([r[0], y, r[2], h], &noms, &mut k);
        self.saisie.modeles = k == 1;
        y += h + g.p(3.0);
        g.champ(num("ouvrir", 0), [r[0], y, r[2], h], &mut self.saisie.cherche, &mot("Chercher"), 30);
        y += h + g.p(3.0);
        let cherche = bureau_nu(&self.saisie.cherche);
        let l: Vec<(String, String)> = if k == 1 { sc::modeles().iter().enumerate().map(|(k, p)| (crate::redire(p.1.nom.clone()), k.to_string())).collect() } else { self.saisie.fichiers.clone() };
        let l: Vec<(String, String)> = l.into_iter().filter(|x| cherche.is_empty() || bureau_nu(&x.0).contains(&cherche)).collect();
        let zone = [r[0], y, r[2], r[1] + r[3] - y];
        g.plein(zone, CREUX);
        if l.is_empty() {
            g.long([zone[0] + g.p(5.0), zone[1] + g.p(5.0), zone[2] - g.p(10.0), 0.0], &mot("Rien ici. « Enregistrer » garde tes ouvrages dans le dossier « ouvrages » du jeu."), PALE);
            return;
        }
        let hl = g.p(12.0);
        let d = g.defiler(num("ouvrir", 1 + k), zone, l.len() as f32 * hl);
        g.debut(zone);
        for (i, (n, f)) in l.iter().enumerate() {
            let q = [zone[0], zone[1] + i as f32 * hl - d, zone[2] - g.p(5.0), hl];
            if g.sur(q) {
                g.plein(q, SURVOL);
            }
            g.dessin(q[0] + g.p(2.0), q[1] + g.p(1.5), if k == 1 { &fe::CUBE } else { &fe::PAGE }, DOUX);
            g.dans([q[0] + g.p(14.0), q[1], q[2] - g.p(16.0), hl], n, TEXTE, false);
            if g.clic(q) {
                // Une piece du jeu est un schema comme un autre.
                let o = if k == 1 { f.parse().ok().and_then(|k: usize| sc::modeles().get(k)).map(|p| bureau::Fichier::Schema(Ouvrage::de_plan(&p.1))) } else { bureau::lire_fichier(f) };
                match o {
                    None => self.dire(mot("Ce fichier ne se lit pas.")),
                    Some(f) if self.saisie.genre == 1 => {
                        self.modale = None;
                        let (o, plan) = match f {
                            bureau::Fichier::Ouvrage(o) | bureau::Fichier::Montage(_, _, o) => (o, false),
                            bureau::Fichier::Schema(o) => { let p = !bureau::deja_monte(&o); (o, p) }
                        };
                        self.inserer(&o);
                        self.plan |= plan;
                    }
                    Some(f) => {
                        self.garder_avant();
                        self.ouvrir_fichier(f);
                    }
                }
                break;
            }
        }
        g.fin();
    }

    fn dialogue_publier(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let h = g.p(fe::LIGNE);
        let mut y = r[1];
        g.champ(num("publier", 0), [r[0], y, r[2], h], &mut self.saisie.nom, &mot("Nom du schéma"), 40);
        y += h + g.p(4.0);
        let demi = ((r[2] - g.p(4.0)) / 2.0).floor();
        let (ca, ge) = (self.saisie.categorie, self.saisie.genre);
        if let Some(k) = g.deroulante(num("categorie", 0), [r[0], y, demi, h], &mot(at::CATEGORIES[ca]), &|| at::CATEGORIES.iter().enumerate().map(|(k, n)| ligne(k as u32, n).coche(k == ca)).collect()) {
            self.saisie.categorie = k as usize;
        }
        if let Some(k) = g.deroulante(num("genre", 0), [r[0] + demi + g.p(4.0), y, demi, h], &mot(at::GENRES[ge]), &|| at::GENRES.iter().enumerate().map(|(k, n)| ligne(k as u32, n).coche(k == ge)).collect()) {
            self.saisie.genre = k as usize;
        }
        y += h + g.p(4.0);
        g.champ(num("publier", 1), [r[0], y, r[2], h], &mut self.saisie.texte, &mot("À quoi il sert, comment l'utiliser, ce qui te bloque"), at::DESCRIPTION_MAX);
        y += h + g.p(3.0);
        y += g.long([r[0], y, r[2], 0.0], &g.court(&self.saisie.texte, r[2] * 3.0), DOUX).max(g.p(20.0)) + g.p(3.0);
        let n = [self.o.etapes.len(), self.o.pleins()].map(|x| x.to_string());
        y += g.long([r[0], y, r[2], 0.0], &mots("Tous les joueurs du jeu, partout, verront ce schéma et ton nom. On publie le plan, pas l'objet : ses {} cubes, ses {} étapes, ses matières et sa machine. Chacun pourra le monter, le commenter et l'améliorer.", &[&n[1], &n[0]]), PALE) + g.p(3.0);
        if let Some(k) = self.bilan.pour {
            y += g.long([r[0], y, r[2], 0.0], &mots("Machine : {}", &[&mot(at::MACHINES[k].nom)]), VERT);
        } else {
            y += g.long([r[0], y, r[2], 0.0], &mot("Aucune machine ne sait le faire tel quel."), ORANGE);
        }
        if let Some(f) = self.de.and_then(|id| b.fiche(id)) {
            g.long([r[0], y, r[2], 0.0], &mots("Version améliorée de « {} »", &[&f.nom]), JAUNE);
        }
        let bas = r[1] + r[3] - h;
        if g.bouton([r[0], bas, demi, h], &mot("Laisser"), Genre::Simple) {
            self.modale = None;
        }
        let bon = !self.saisie.nom.trim().is_empty();
        if g.bouton([r[0] + demi + g.p(4.0), bas, demi, h], &mot("Publier"), if bon { Genre::Fort } else { Genre::Eteint }) {
            self.o.nom = self.saisie.nom.trim().to_string();
            let mut o = self.o.clone();
            o.ranger();
            b.demander(at::Demande::Publier { ouvrage: o.ecrire(), genre: self.saisie.genre as u8, categorie: self.saisie.categorie as u8, description: self.saisie.texte.trim().to_string(), de: self.de });
            self.modale = None;
            if !self.plan && self.guide.is_none() {
                bureau::retenir_monte(&self.o);
            }
            bureau::garder_fichier(&self.nom(), &self.fichier());
            self.change = false;
            b.lancer = Some(App::Bibli);
        }
    }
}

/// Un texte sans accents ni majuscules, pour chercher.
pub fn bureau_nu(t: &str) -> String {
    sc::informatique::masque::nu(&t.to_lowercase())
}
/// Un poids, dans l'unite qui se lit.
pub fn kilos(kg: f64) -> String {
    if kg >= 1000.0 { format!("{} t", crate::atelier::nombre(kg / 1000.0)) } else if kg >= 1.0 || kg == 0.0 { format!("{} kg", crate::atelier::nombre(kg)) } else { sc::grandeur(kg * 1000.0, "g") }
}
/// Une duree, dite.
pub fn duree(s: f64) -> String {
    if !s.is_finite() || s > 3.6e6 { "—".into() } else if s >= 7200.0 { format!("{:.0} h", s / 3600.0) } else if s >= 120.0 { format!("{:.0} min", s / 60.0) } else { format!("{:.0} s", s.max(0.0)) }
}
