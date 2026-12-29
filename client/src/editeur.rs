//! L'editeur de puces de l'atelier : deux textes, le circuit que l'on grave et le programme de ses memoires mortes. A chaque pause
//! le noyau relit tout : ce qui ne va pas, et a quelle ligne ; ou ce que la gravure donnerait. Le texte se copie et se colle : on peut
//! l'ecrire ailleurs, ou le donner a un ami.
use crate::kanban::width;
use crate::ui::{Ui, INK};
use crate::Input;
use shared::science::informatique::{self as info, exemples, moteur::Dessin, procede::{self, Procede}};
use shared::science::plan::{Gravure, CIRCUIT_MAX, PROGRAMME_MAX};
use shared::usa::dits::dit;
use std::sync::Arc;
use winit::keyboard::KeyCode;

type Rect = [f32; 4];
/// Une lettre du texte : sa ligne, son rang.
type Lieu = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Onglet(usize),
    Modeles,
    Copier,
    Coller,
    Finir,
    Rang(usize),
    Erreur,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Suite {
    Rester,
    /// Retour a l'atelier, avec ce qui est ecrit.
    Finir(Gravure),
}

/// Un texte que l'on ecrit : ses lignes, le curseur, l'autre bout du choix, la premiere ligne montree, et ce qu'il fut.
#[derive(Clone, Default)]
pub struct Texte {
    lignes: Vec<Vec<char>>,
    ici: Lieu,
    ancre: Option<Lieu>,
    haut: usize,
    decale: f32,
    passe: Vec<(String, Lieu)>,
    futur: Vec<(String, Lieu)>,
    /// Une suite de lettres se defait d'un coup.
    lancee: bool,
}

impl Texte {
    pub fn de(t: &str) -> Texte {
        Texte { lignes: t.split('\n').map(|l| l.chars().collect()).collect(), ..Default::default() }
    }
    pub fn dit(&self) -> String {
        self.lignes.iter().map(|l| l.iter().collect::<String>()).collect::<Vec<_>>().join("\n")
    }
    fn retenir(&mut self, lettre: bool) {
        if !(lettre && self.lancee) {
            self.passe.push((self.dit(), self.ici));
            if self.passe.len() > 200 {
                self.passe.remove(0);
            }
        }
        self.lancee = lettre;
        self.futur.clear();
    }
    fn defaire(&mut self, refaire: bool) {
        let (de, vers) = if refaire { (&mut self.futur, &mut self.passe) } else { (&mut self.passe, &mut self.futur) };
        let Some((t, ici)) = de.pop() else { return };
        vers.push((self.lignes.iter().map(|l| l.iter().collect::<String>()).collect::<Vec<_>>().join("\n"), self.ici));
        self.lignes = Texte::de(&t).lignes;
        (self.ici, self.ancre, self.lancee) = (ici, None, false);
    }
    /// Ce qui est choisi, du debut a la fin.
    fn choix(&self) -> Option<(Lieu, Lieu)> {
        self.ancre.filter(|a| *a != self.ici).map(|a| (a.min(self.ici), a.max(self.ici)))
    }
    fn choisi(&self) -> Option<String> {
        let (a, b) = self.choix()?;
        Some((a.0..=b.0).map(|l| {
            let x = &self.lignes[l];
            x[if l == a.0 { a.1 } else { 0 }..if l == b.0 { b.1 } else { x.len() }].iter().collect::<String>()
        }).collect::<Vec<_>>().join("\n"))
    }
    /// Efface ce qui est choisi ; faux s'il n'y a rien.
    fn oter(&mut self) -> bool {
        let Some((a, b)) = self.choix() else { return false };
        let reste = self.lignes[b.0].split_off(b.1);
        self.lignes[a.0].truncate(a.1);
        self.lignes[a.0].extend(reste);
        self.lignes.drain(a.0 + 1..b.0 + 1);
        (self.ici, self.ancre) = (a, None);
        true
    }
    pub fn ecrire(&mut self, t: &str) {
        self.oter();
        for c in t.chars() {
            match c {
                '\n' => {
                    let reste = self.lignes[self.ici.0].split_off(self.ici.1);
                    self.lignes.insert(self.ici.0 + 1, reste);
                    self.ici = (self.ici.0 + 1, 0);
                }
                '\t' => {
                    for _ in 0..2 {
                        self.lignes[self.ici.0].insert(self.ici.1, ' ');
                        self.ici.1 += 1;
                    }
                }
                c if c.is_control() => {}
                c => {
                    self.lignes[self.ici.0].insert(self.ici.1, c);
                    self.ici.1 += 1;
                }
            }
        }
        self.ancre = None;
    }
    /// Entree : la ligne d'apres commence sous celle-ci.
    fn a_la_ligne(&mut self) {
        let l = &self.lignes[self.ici.0][..self.ici.1];
        let blancs = l.iter().take_while(|c| **c == ' ').count() + if l.iter().rev().find(|c| **c != ' ') == Some(&'{') { 2 } else { 0 };
        self.ecrire(&format!("\n{}", " ".repeat(blancs)));
    }
    fn effacer(&mut self, avant: bool) {
        if self.oter() {
            return;
        }
        let ici = self.ici;
        self.ancre = Some(ici);
        self.bouger(if avant { -1 } else { 1 }, 0);
        self.oter();
        self.ancre = None;
    }
    fn bouger(&mut self, dx: i32, dy: i32) {
        let (mut l, mut c) = self.ici;
        match dx {
            1 if c < self.lignes[l].len() => c += 1,
            1 if l + 1 < self.lignes.len() => (l, c) = (l + 1, 0),
            -1 if c > 0 => c -= 1,
            -1 if l > 0 => (l, c) = (l - 1, self.lignes[l - 1].len()),
            _ => {}
        }
        if dy != 0 {
            l = (l as i32 + dy).clamp(0, self.lignes.len() as i32 - 1) as usize;
            c = c.min(self.lignes[l].len());
        }
        self.ici = (l, c);
    }
    fn montrer(&mut self, rangs: usize) {
        self.haut = self.haut.min(self.ici.0).max((self.ici.0 + 1).saturating_sub(rangs));
    }
}

pub struct Editeur {
    pub textes: [Texte; 2],
    pub onglet: usize,
    procede: Procede,
    /// L'aire de la plaquette dessinee (m2) : combien de puces elle porte.
    plaque: f64,
    /// Depuis quand le texte n'a pas change (s) ; negatif, il est deja relu.
    attend: f32,
    fait: Result<Arc<Dessin>, String>,
    modeles: bool,
    message: String,
    tient: bool,
    repete: Option<(KeyCode, f32)>,
    /// Combien de lignes se voient ; quand le clavier fut lu.
    rangs: usize,
    quand: std::time::Instant,
}

/// Le dernier texte copie, si l'ordinateur n'a pas de presse-papiers.
static COPIE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// La colonne de droite, et le haut du texte.
const COLONNE: f32 = 116.0;
const HAUT: f32 = 15.0;

/// La place de l'editeur a l'ecran : son coin en pixels, sa taille en points de l'interface.
#[derive(Clone, Copy)]
pub struct Cadre {
    x: f32,
    y: f32,
    l: f32,
    h: f32,
}
impl Cadre {
    /// Presque toute la fenetre : on y lit un programme, pas une etiquette. Le bouton « Amis » garde son coin, en haut a droite.
    pub fn dans(w: f32, h: f32, s: f32) -> Cadre {
        const AMIS: f32 = 24.0;
        let (l, haut) = ((w / s - 12.0).min(760.0).floor(), (h / s - AMIS - 4.0).min(480.0).floor());
        Cadre { x: ((w - l * s) / 2.0).floor(), y: (AMIS * s).max((h - haut * s) / 2.0).floor(), l, h: haut }
    }
    /// Ou commence la colonne de droite, ou finit le texte.
    fn droite(&self) -> f32 {
        self.l - COLONNE
    }
    fn bas(&self) -> f32 {
        self.h - 13.0
    }
}
/// La marge ou se comptent les lignes, en points de police.
const MARGE: f32 = 22.0;
const LIGNE: f32 = 9.0;
/// Les mots des deux langages, sans accents.
const MOTS: &str = " puce bloc plus moins entree sortie bus const constante fil registre memoire rom durable ecran touches oscillateur eveil selon si sinon a de par ohms hz khz mhz programme plume var table fonction retourne tant que pour boucle sors continue mem machine mots registres instruction mot place adresse ";

impl Editeur {
    pub fn neuf(g: Option<Gravure>, procede: Procede, plaque: f64) -> Editeur {
        let g = g.unwrap_or_else(|| Gravure { circuit: exemples::CLIGNOTANT.into(), programme: String::new() });
        let mut e = Editeur { textes: [Texte::de(&g.circuit), Texte::de(&g.programme)], onglet: 0, procede, plaque, attend: -1.0, fait: Err(String::new()), modeles: false, message: String::new(), tient: false, repete: None, rangs: 20, quand: std::time::Instant::now() };
        e.relire();
        e
    }
    fn gravure(&self) -> Gravure {
        Gravure { circuit: self.textes[0].dit(), programme: self.textes[1].dit() }
    }
    fn relire(&mut self) {
        self.attend = -1.0;
        let g = self.gravure();
        self.fait = if g.circuit.len() > CIRCUIT_MAX || g.programme.len() > PROGRAMME_MAX { Err(dit("Le texte est trop long.", &[])) } else { info::graver(&g, self.procede) };
    }
    /// L'onglet et la ligne de ce qui ne va pas.
    fn faute(&self) -> Option<(usize, usize)> {
        let e = self.fait.as_ref().err()?;
        let (ou, reste) = e.split_once(", Ligne ")?;
        Some(((ou == "Programme") as usize, reste.split(' ').next()?.parse::<usize>().ok()?.saturating_sub(1)))
    }

    fn rangs(c: Cadre, s: f32) -> (f32, usize) {
        let k = (s * 0.75).round().max(1.0);
        (k, ((c.bas() - HAUT - 2.0) * s / (LIGNE * k)) as usize)
    }
    fn page(c: Cadre, s: f32) -> Rect {
        [c.x, c.y + HAUT * s, (c.droite() - 4.0) * s, (c.bas() - HAUT) * s]
    }

    pub fn boutons(&self, c: Cadre, s: f32) -> Vec<(Btn, Rect)> {
        let r = |x: f32, y: f32, l: f32, h: f32| [c.x + x * s, c.y + y * s, l * s, h * s];
        let mut v: Vec<(Btn, Rect)> = [(Btn::Onglet(0), 0.0, 60.0), (Btn::Onglet(1), 62.0, 60.0), (Btn::Modeles, 128.0, 52.0), (Btn::Copier, 182.0, 52.0), (Btn::Coller, 236.0, 52.0), (Btn::Finir, c.droite(), COLONNE)].iter().map(|b| (b.0, r(b.1, 1.0, b.2, 11.0))).collect();
        if self.modeles {
            v.extend((0..self.liste().len()).map(|k| (Btn::Rang(k), r(c.droite(), HAUT + 11.0 * k as f32, COLONNE, 10.0))));
        }
        if self.fait.is_err() {
            v.push((Btn::Erreur, r(0.0, c.bas() + 1.0, c.l, 12.0)));
        }
        v
    }
    fn liste(&self) -> &'static [(&'static str, &'static str)] {
        if self.onglet == 0 { &exemples::CIRCUITS } else { &exemples::PROGRAMMES }
    }

    fn change(&mut self, lettre: bool, f: impl FnOnce(&mut Texte)) {
        let t = &mut self.textes[self.onglet];
        t.retenir(lettre);
        f(t);
        self.attend = 0.0;
    }
    fn copier(&mut self) {
        // Sans rien de choisi : tout le texte.
        let t = &self.textes[self.onglet];
        let t = t.choisi().unwrap_or_else(|| t.dit());
        crate::plat::copy(&t);
        *COPIE.lock().unwrap() = t;
        self.message = dit("Copié.", &[]);
    }
    fn coller(&mut self) {
        let t = crate::plat::paste().unwrap_or_else(|| COPIE.lock().unwrap().clone()).replace("\r\n", "\n").replace('\r', "\n");
        if !t.is_empty() {
            self.change(false, |x| x.ecrire(&t));
        }
    }

    pub fn faire(&mut self, b: Btn) -> Suite {
        self.message.clear();
        match b {
            Btn::Onglet(k) => (self.onglet, self.modeles) = (k, false),
            Btn::Modeles => self.modeles = !self.modeles,
            Btn::Copier => self.copier(),
            Btn::Coller => self.coller(),
            Btn::Finir => return Suite::Finir(self.gravure()),
            Btn::Rang(k) => {
                if let Some(m) = self.liste().get(k) {
                    self.change(false, |t| {
                        t.lignes = Texte::de(m.1).lignes;
                        (t.ici, t.ancre, t.haut) = ((0, 0), None, 0);
                    });
                    self.modeles = false;
                    self.relire();
                }
            }
            Btn::Erreur => {
                if let Some((o, l)) = self.faute() {
                    self.onglet = o;
                    let t = &mut self.textes[o];
                    (t.ici, t.ancre) = ((l.min(t.lignes.len() - 1), 0), None);
                    t.haut = l.saturating_sub(8);
                }
            }
        }
        Suite::Rester
    }

    /// Le clavier, a chaque image.
    pub fn clavier(&mut self, inp: &Input) -> Suite {
        let dt = std::mem::replace(&mut self.quand, std::time::Instant::now()).elapsed().as_secs_f32();
        self.touches(inp, dt.min(0.1))
    }
    fn touches(&mut self, inp: &Input, dt: f32) -> Suite {
        let rangs = self.rangs;
        let commande = inp.ctrl() || inp.down(KeyCode::SuperRight);
        if inp.pressed.contains(&KeyCode::Escape) {
            return if std::mem::take(&mut self.modeles) { Suite::Rester } else { Suite::Finir(self.gravure()) };
        }
        if commande {
            for (_, l) in &inp.typed {
                match l.as_str() {
                    "A" => {
                        let t = &mut self.textes[self.onglet];
                        let n = t.lignes.len() - 1;
                        (t.ancre, t.ici) = (Some((0, 0)), (n, t.lignes[n].len()));
                    }
                    "C" => self.copier(),
                    "X" => {
                        if self.textes[self.onglet].choix().is_some() {
                            self.copier();
                            self.change(false, |t| { t.oter(); });
                        }
                    }
                    "V" => self.coller(),
                    "Z" | "Y" => {
                        self.textes[self.onglet].defaire(l == "Y" || inp.shift());
                        self.attend = 0.0;
                    }
                    _ => {}
                }
            }
        } else {
            for _ in 0..inp.backspace {
                self.change(true, |t| t.effacer(true));
            }
            for c in inp.text.chars() {
                match c {
                    '\r' | '\n' => self.change(false, |t| t.a_la_ligne()),
                    c if c == '\t' || !c.is_control() => self.change(true, |t| t.ecrire(c.encode_utf8(&mut [0; 4]))),
                    _ => {}
                }
            }
        }
        // Les fleches se repetent quand on les tient.
        const FLECHES: [KeyCode; 9] = [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::Home, KeyCode::End, KeyCode::PageUp, KeyCode::PageDown, KeyCode::Delete];
        let mut coups: Vec<KeyCode> = inp.pressed.iter().copied().filter(|k| FLECHES.contains(k)).collect();
        if let Some(k) = coups.last() {
            self.repete = Some((*k, 0.4));
        } else if let Some((k, reste)) = self.repete.filter(|r| inp.down(r.0)) {
            self.repete = Some((k, reste - dt));
            if reste - dt <= 0.0 {
                self.repete = Some((k, 0.035));
                coups.push(k);
            }
        } else {
            self.repete = None;
        }
        for k in &coups {
            if *k == KeyCode::Delete {
                self.change(true, |t| t.effacer(false));
                continue;
            }
            let t = &mut self.textes[self.onglet];
            t.lancee = false;
            t.ancre = if inp.shift() { t.ancre.or(Some(t.ici)) } else { None };
            match k {
                KeyCode::ArrowLeft => t.bouger(-1, 0),
                KeyCode::ArrowRight => t.bouger(1, 0),
                KeyCode::ArrowUp => t.bouger(0, -1),
                KeyCode::ArrowDown => t.bouger(0, 1),
                KeyCode::Home => t.ici.1 = 0,
                KeyCode::End => t.ici.1 = t.lignes[t.ici.0].len(),
                KeyCode::PageUp => t.bouger(0, 1 - rangs as i32),
                _ => t.bouger(0, rangs as i32 - 1),
            }
        }
        if !coups.is_empty() || self.attend == 0.0 {
            self.textes[self.onglet].montrer(rangs);
        }
        if self.attend >= 0.0 {
            self.attend += dt;
            if self.attend > 0.35 {
                self.relire();
            }
        }
        Suite::Rester
    }

    /// La lettre sous la souris.
    fn sous(&self, m: (f32, f32), page: Rect, k: f32) -> Lieu {
        let t = &self.textes[self.onglet];
        let l = (((m.1 - page[1] - 2.0 * k) / (LIGNE * k)).max(0.0) as usize + t.haut).min(t.lignes.len() - 1);
        let mut x = page[0] + (MARGE - t.decale) * k;
        for (n, c) in t.lignes[l].iter().enumerate() {
            let w = width(c.encode_utf8(&mut [0; 4])) * k;
            if m.0 < x + w / 2.0 {
                return (l, n);
            }
            x += w;
        }
        (l, t.lignes[l].len())
    }

    pub fn souris(&mut self, inp: &Input, c: Cadre, s: f32) -> Suite {
        let (page, (k, rangs)) = (Self::page(c, s), Self::rangs(c, s));
        self.rangs = rangs;
        let dans = |r: Rect| inp.mouse.0 >= r[0] && inp.mouse.0 < r[0] + r[2] && inp.mouse.1 >= r[1] && inp.mouse.1 < r[1] + r[3];
        if inp.scroll != 0.0 {
            let t = &mut self.textes[self.onglet];
            t.haut = (t.haut as i32 - inp.scroll.signum() as i32 * 3).clamp(0, (t.lignes.len() as i32 - rangs as i32 + 2).max(0)) as usize;
        }
        if inp.lmb_click {
            if let Some((b, _)) = self.boutons(c, s).into_iter().find(|b| dans(b.1)) {
                return self.faire(b);
            }
            self.tient = dans(page);
            if self.tient {
                let ici = self.sous(inp.mouse, page, k);
                let t = &mut self.textes[self.onglet];
                t.ancre = if inp.shift() { t.ancre.or(Some(t.ici)) } else { Some(ici) };
                (t.ici, t.lancee) = (ici, false);
            }
        } else if self.tient && inp.lmb {
            let ici = self.sous(inp.mouse, page, k);
            self.textes[self.onglet].ici = ici;
        } else {
            self.tient = false;
        }
        // Une ligne trop longue glisse pour montrer le curseur.
        let t = &mut self.textes[self.onglet];
        let x = width(&t.lignes[t.ici.0][..t.ici.1].iter().collect::<String>());
        let large = page[2] / k - MARGE - 8.0;
        t.decale = t.decale.clamp((x - large).max(0.0), x);
        if width(&t.lignes[t.ici.0].iter().collect::<String>()) < large {
            t.decale = 0.0;
        }
        Suite::Rester
    }

    /// Ce que la gravure donne, ligne par ligne.
    fn rapport(&self) -> Vec<String> {
        let Ok(d) = &self.fait else { return Vec::new() };
        let g = shared::science::grandeur;
        let (b, pr) = (&d.bilan, &self.procede);
        let v = pr.tient().min(12.0);
        let porte = pr.porte(v, 300.0);
        let (part, nombre) = procede::rendement(b, pr, self.plaque);
        let mut l = vec![
            d.puce.nom.clone(),
            dit("{} transistors", &[&b.transistors.to_string()]),
            dit("{} mm², trait de {} µm", &[&nombre_de(b.aire * 1e6), &nombre_de(pr.trait_ * 1e6)]),
            dit("{} broches", &[&d.puce.broches().to_string()]),
        ];
        if b.chemin > procede::PREPARE {
            l.push(dit("Au plus {} sous {}", &[&g(1.0 / (b.chemin as f64 * porte), "Hz"), &g(v, "V")]));
        }
        if b.acces > 0.0 {
            l.push(dit("Répond en {}", &[&g(b.acces as f64 * porte, "s")]));
        }
        l.push(dit("Supporte de {} à {}", &[&g(pr.depart(), "V"), &g(pr.tient(), "V")]));
        if !pr.verre {
            l.push(if nombre < 1.0 { dit("Trop grand pour sa plaquette", &[]) } else { dit("{} par plaquette, {} % de bonnes", &[&format!("{nombre:.0}"), &nombre_de(part * 100.0)]) });
        }
        l
    }

    pub fn dessiner(&self, ui: &mut Ui, cadre: Cadre, s: f32, clock: f32, mouse: (f32, f32)) {
        let (or, gris, clair) = ([1.0, 0.86, 0.5, 1.0], [0.62, 0.65, 0.72, 1.0], [0.92, 0.93, 0.96, 1.0]);
        let (page, (k, rangs)) = (Self::page(cadre, s), Self::rangs(cadre, s));
        crate::osk::want("");
        ui.rect(page[0], page[1], page[2], page[3], [0.05, 0.055, 0.08, 1.0]);
        ui.rect(page[0], page[1], (MARGE - 3.0) * k, page[3], [0.08, 0.09, 0.13, 1.0]);
        let faute = self.faute().filter(|f| f.0 == self.onglet).map(|f| f.1);
        let t = &self.textes[self.onglet];
        let choix = t.choix();
        let (debut, fin) = (page[0] + MARGE * k, page[0] + page[2]);
        for l in t.haut..(t.haut + rangs).min(t.lignes.len()) {
            let y = page[1] + (2.0 + LIGNE * (l - t.haut) as f32) * k;
            if faute == Some(l) {
                ui.rect(page[0], y - k, page[2], LIGNE * k, [0.42, 0.12, 0.1, 1.0]);
            } else if l == t.ici.0 {
                ui.rect(page[0], y - k, page[2], LIGNE * k, [0.1, 0.11, 0.16, 1.0]);
            }
            let n = (l + 1).to_string();
            ui.ink(page[0] + (MARGE - 5.0 - width(&n)) * k, y, k, &n, [0.4, 0.43, 0.52, 1.0]);
            // Chaque lettre a sa place : la ligne se lit par morceaux d'une meme couleur.
            let ligne = &t.lignes[l];
            let mut x = debut - t.decale * k;
            let mut c = 0;
            for (long, rgb) in couleurs(ligne) {
                let bout: String = ligne[c..c + long].iter().collect();
                for (n, z) in bout.chars().enumerate() {
                    let w = width(z.encode_utf8(&mut [0; 4])) * k;
                    let ici = (l, c + n);
                    if x + w > debut - 0.1 && x + w <= fin {
                        if choix.is_some_and(|(a, b)| ici >= a && ici < b) {
                            ui.rect(x, y - k, w, LIGNE * k, [0.2, 0.34, 0.56, 1.0]);
                        }
                        if z != ' ' {
                            ui.ink(x, y, k, z.encode_utf8(&mut [0; 4]), rgb);
                        }
                    }
                    if ici == t.ici && (clock * 2.0) as i32 % 2 == 0 && x >= debut - 0.1 {
                        ui.rect(x - k, y - k, k, LIGNE * k, clair);
                    }
                    x += w;
                }
                c += long;
            }
            if t.ici == (l, ligne.len()) && (clock * 2.0) as i32 % 2 == 0 {
                ui.rect(x - k, y - k, k, LIGNE * k, clair);
            }
        }
        // A droite : les modeles, ou ce que donne la gravure.
        let dx = cadre.x + cadre.droite() * s;
        if !self.modeles {
            let mut y = cadre.y + (HAUT + 2.0) * s;
            for (n, l) in self.rapport().iter().enumerate() {
                for l in crate::atelier::couper(&crate::redire(l.clone()), COLONNE * s, s) {
                    ui.text(dx, y, s, &l, if n == 0 { or } else { clair });
                    y += 10.0 * s;
                }
                y += 2.0 * s;
            }
            let aide = if self.onglet == 0 { "Le circuit dit ce que vaut chaque fil ; ce que chaque registre retient au prochain battement." } else { "Le programme remplit les mémoires mortes du circuit : en assembleur, ou en Plume si sa première ligne le dit." };
            let l = crate::atelier::couper(&crate::redire(dit(aide, &[])), COLONNE * s, s);
            y = y.max(cadre.y + (cadre.bas() - 10.0 * l.len() as f32) * s);
            for l in l {
                ui.text(dx, y, s, &l, gris);
                y += 10.0 * s;
            }
        }
        for (b, r) in self.boutons(cadre, s) {
            let dessus = mouse.0 >= r[0] && mouse.0 < r[0] + r[2] && mouse.1 >= r[1] && mouse.1 < r[1] + r[3];
            if b == Btn::Erreur {
                let e = redite(self.fait.as_ref().err().map_or("", |e| e));
                ui.text(r[0], r[1] + 2.0 * s, s, &e, if dessus { [1.0, 0.8, 0.7, 1.0] } else { [1.0, 0.55, 0.42, 1.0] });
                continue;
            }
            let (txt, choisi) = match b {
                Btn::Onglet(k) => (dit(["Circuit", "Programme"][k], &[]), self.onglet == k),
                Btn::Modeles => (dit("Modèles", &[]), self.modeles),
                Btn::Copier => (dit("Copier", &[]), false),
                Btn::Coller => (dit("Coller", &[]), false),
                Btn::Finir => (dit("Retour à la pièce", &[]), false),
                Btn::Rang(k) => (dit(self.liste()[k].0, &[]), false),
                Btn::Erreur => unreachable!(),
            };
            let txt = crate::redire(txt);
            let fond = if choisi { [0.24, 0.42, 0.62, 1.0] } else if b == Btn::Finir { [0.62, 0.3, 0.14, 1.0] } else { [0.18, 0.2, 0.27, 1.0] };
            let fond = if dessus { fond.map(|v: f32| (v * 1.35).min(1.0)) } else { fond };
            ui.rect(r[0], r[1], r[2], r[3], INK);
            ui.rect(r[0], r[1], r[2] - s * 0.5, r[3] - s * 0.5, fond);
            let x = if matches!(b, Btn::Rang(_)) { r[0] + 3.0 * s } else { r[0] + (r[2] - Ui::text_width(&txt, s)) / 2.0 };
            ui.text(x.floor(), (r[1] + (r[3] - 8.0 * s) / 2.0).floor(), s, &txt, clair);
        }
        if self.fait.is_ok() && !self.message.is_empty() {
            ui.text(cadre.x, cadre.y + (cadre.bas() + 3.0) * s, s, &crate::redire(self.message.clone()), or);
        }
    }
}

/// Ce qui ne va pas, dans la langue du joueur : la ligne, puis la phrase.
pub fn redite(e: &str) -> String {
    let coupe = e.split_once(", Ligne ").and_then(|(ou, r)| Some((ou, r.split_once(" : ")?)));
    match coupe {
        Some((ou, (n, quoi))) if matches!(ou, "Circuit" | "Programme") => crate::redire(format!("{ou}, Ligne {n} : {}", crate::redire(quoi.into()))),
        _ => crate::redire(e.into()),
    }
}

fn nombre_de(x: f64) -> String {
    if x >= 100.0 { format!("{x:.0}") } else if x >= 10.0 { format!("{x:.1}") } else { format!("{x:.2}") }.replace('.', ",")
}

/// Une ligne, en morceaux d'une couleur : ce qu'on se dit, les mots du langage, les nombres, les textes, le reste.
fn couleurs(l: &[char]) -> Vec<(usize, [f32; 4])> {
    const DIT: [f32; 4] = [0.45, 0.6, 0.45, 1.0];
    const MOT: [f32; 4] = [1.0, 0.78, 0.42, 1.0];
    const NOMBRE: [f32; 4] = [0.5, 0.8, 0.95, 1.0];
    const TEXTE: [f32; 4] = [0.85, 0.62, 0.85, 1.0];
    const NOM: [f32; 4] = [0.9, 0.91, 0.94, 1.0];
    const SIGNE: [f32; 4] = [0.62, 0.66, 0.76, 1.0];
    let mut v = Vec::new();
    let mut i = 0;
    while i < l.len() {
        let c = l[i];
        let (n, rgb) = if c == '/' && l.get(i + 1) == Some(&'/') {
            (l.len() - i, DIT)
        } else if c == '"' {
            (l[i + 1..].iter().position(|x| *x == '"').map_or(l.len() - i, |k| k + 2), TEXTE)
        } else if c.is_alphanumeric() || c == '_' {
            let n = l[i..].iter().take_while(|x| x.is_alphanumeric() || **x == '_').count();
            let mot = info::masque::nu(&l[i..i + n].iter().collect::<String>());
            (n, if c.is_ascii_digit() { NOMBRE } else if MOTS.contains(&format!(" {mot} ")) { MOT } else { NOM })
        } else {
            (1, SIGNE)
        };
        v.push((n, rgb));
        i += n;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editeur() -> Editeur {
        Editeur::neuf(None, Procede { trait_: 4e-6, verre: false }, 0.0039)
    }
    fn frappe(e: &mut Editeur, t: &str) {
        e.touches(&Input { text: t.into(), ..Default::default() }, 0.05);
    }

    /// On ecrit, on se trompe, la ligne fautive se dit ; on corrige, et le rapport revient ; on defait et on refait.
    #[test]
    fn on_ecrit_une_puce() {
        let mut e = editeur();
        assert!(e.fait.is_ok() && e.rapport().len() >= 5, "{:?}", e.rapport());
        println!("{:#?}", e.rapport());
        e.textes[0] = Texte::de("");
        frappe(&mut e, "puce Essai\rplus @ 1\rmoins @ 2\rentrée a @ 3\rsortie s @ 4\rs = ~b");
        e.touches(&Input::default(), 0.5);
        println!("{:?} {:?}", e.fait.as_ref().err(), e.faute());
        assert_eq!(e.faute(), Some((0, 5)));
        e.touches(&Input { backspace: 1, ..Default::default() }, 0.05);
        frappe(&mut e, "a");
        e.touches(&Input::default(), 0.5);
        assert!(e.fait.is_ok(), "{:?}", e.fait.as_ref().err());
        let juste = e.gravure();
        e.textes[0].defaire(false);
        assert_ne!(e.gravure(), juste);
        e.textes[0].defaire(true);
        assert_eq!(e.gravure(), juste);
        // Tout choisir, tout effacer, tout remettre.
        e.textes[0].ancre = Some((0, 0));
        e.touches(&Input { backspace: 1, ..Default::default() }, 0.05);
        assert_eq!(e.gravure().circuit, "");
        e.textes[0].defaire(false);
        assert_eq!(e.gravure(), juste);
        // Entre des accolades, la ligne d'apres rentre de deux cases.
        e.textes[1] = Texte::de("");
        e.onglet = 1;
        frappe(&mut e, "fonction debut() {\rvar é");
        assert_eq!(e.textes[1].dit(), "fonction debut() {\n  var é");
    }

    /// Chaque modele se charge et se grave ; les couleurs couvrent chaque ligne ; le tout se dessine a toutes les tailles.
    #[test]
    fn chaque_modele_se_charge() {
        let mut e = editeur();
        e.textes[1] = Texte::de(exemples::SYSTEME);
        for k in 0..exemples::CIRCUITS.len() {
            e.onglet = 0;
            e.faire(Btn::Rang(k));
            if exemples::CIRCUITS[k].0 == "Guirlande" {
                assert!(e.fait.is_err(), "ce programme n'y tient pas");
                continue;
            }
            assert!(e.fait.is_ok(), "{} : {:?}", exemples::CIRCUITS[k].0, e.fait.as_ref().err());
            for l in &e.textes[0].lignes {
                assert_eq!(couleurs(l).iter().map(|c| c.0).sum::<usize>(), l.len());
            }
        }
        for (w, h, s) in [(640.0, 360.0, 1.0), (1280.0, 720.0, 3.0), (2560.0, 1440.0, 4.0)] {
            let mut ui = Ui::new(w, h);
            let c = Cadre::dans(w, h, s);
            e.dessiner(&mut ui, c, s, 0.0, (100.0, 100.0));
            e.modeles = true;
            assert!(e.boutons(c, s).iter().all(|b| b.1[0] >= 0.0 && b.1[1] >= 23.0 * s && b.1[0] + b.1[2] <= w + 0.5 && b.1[1] + b.1[3] <= h + 0.5));
        }
    }
}
