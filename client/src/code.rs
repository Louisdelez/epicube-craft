//! L'application « Code » : on y ecrit les puces. A gauche, l'explorateur, la recherche, les modeles et l'aide des langages ; au milieu,
//! les onglets et le texte, avec ses couleurs, ses mots proposes et ses fautes soulignees ; en bas, les problemes et ce que la gravure
//! donnerait ; F1 ouvre la palette de commandes. Le texte se copie et se colle : on peut l'ecrire ailleurs.
use crate::bureau::{Commun, Genre as App};
use crate::editeur::{couleurs, nombre_de, redite, Lieu, Texte, MOTS};
use crate::fenetres::{self as fe, dedans, ligne, mot, mots, num, teintes::*, Appli, Dessin, Genre, Gui, Ligne, Rect};
use crate::kanban::width;
use shared::science::informatique::{self as info, exemples, moteur::Dessin as Puce, procede::{self, Procede}};
use shared::science::plan::{Gravure, CIRCUIT_MAX, PROGRAMME_MAX};
use shared::usa::dits::dit;
use std::sync::Arc;
use winit::keyboard::KeyCode;

/// La largeur d'une lettre, la hauteur d'une ligne (points de police).
const LETTRE: f32 = 6.0;
const HAUTE: f32 = 11.0;
/// Le dossier des puces gardees, et ce qui y separe le circuit de son programme.
const DOSSIER: &str = if cfg!(test) { "../target/essai-bureau/puces" } else { "puces" };
const COUPE: &str = "\n//// programme ////\n";
/// Le dernier texte copie, si l'ordinateur n'a pas de presse-papiers.
static COPIE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Un circuit et son programme.
struct Projet {
    id: usize,
    nom: String,
    textes: [Texte; 2],
    procede: Procede,
    /// Le module de l'atelier dont c'est la puce.
    module: Option<[u8; 3]>,
    change: [bool; 2],
    fait: Result<Arc<Puce>, String>,
    /// Depuis quand le texte n'a pas change (s) ; negatif, il est deja relu.
    attend: f32,
}
impl Projet {
    fn neuf(id: usize, nom: &str, g: Gravure, procede: Procede, module: Option<[u8; 3]>) -> Projet {
        let mut p = Projet { id, nom: nom.into(), textes: [Texte::de(&g.circuit), Texte::de(&g.programme)], procede, module, change: [false; 2], fait: Err(String::new()), attend: -1.0 };
        p.relire();
        p
    }
    fn gravure(&self) -> Gravure {
        Gravure { circuit: self.textes[0].dit(), programme: self.textes[1].dit() }
    }
    fn relire(&mut self) {
        self.attend = -1.0;
        let g = self.gravure();
        self.fait = if g.circuit.len() > CIRCUIT_MAX || g.programme.len() > PROGRAMME_MAX { Err(dit("Le texte est trop long.", &[])) } else { info::graver(&g, self.procede) };
    }
    /// Le texte et la ligne de ce qui ne va pas.
    fn faute(&self) -> Option<(usize, usize)> {
        let e = self.fait.as_ref().err()?;
        let (ou, reste) = e.split_once(", Ligne ")?;
        Some(((ou == "Programme") as usize, reste.split(' ').next()?.parse::<usize>().ok()?.saturating_sub(1)))
    }
    /// Ce que la gravure donne, ligne par ligne : ce que c'est, combien.
    fn rapport(&self) -> Vec<String> {
        let Ok(d) = &self.fait else { return Vec::new() };
        let g = shared::science::grandeur;
        let (b, pr) = (&d.bilan, &self.procede);
        let v = pr.tient().min(12.0);
        let porte = pr.porte(v, 300.0);
        let (part, nombre) = procede::rendement(b, pr, PLAQUE);
        let mut l = vec![
            dit("{} transistors", &[&b.transistors.to_string()]),
            dit("{} mm², trait de {} µm", &[&if b.aire < 1e-8 { format!("{:.6}", b.aire * 1e6).replace('.', ",") } else { nombre_de(b.aire * 1e6) }, &if pr.trait_ < 1e-7 { format!("{:.3}", pr.trait_ * 1e6).replace('.', ",") } else { nombre_de(pr.trait_ * 1e6) }]),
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
}
/// Une plaquette de cent millimetres de cote a cote (m2).
const PLAQUE: f64 = 0.0078;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cote {
    Explorateur,
    Recherche,
    Modeles,
    Aide,
}
#[derive(Default)]
struct Recherche {
    ouverte: bool,
    texte: String,
    par: String,
    rang: usize,
}
/// Les mots proposes : ou commence celui qu'on ecrit, lesquels, lequel est choisi.
struct Propose {
    de: Lieu,
    l: Vec<String>,
    rang: usize,
}

pub struct Code {
    projets: Vec<Projet>,
    /// Chaque onglet : le projet, le texte (0, le circuit ; 1, le programme).
    onglets: Vec<(usize, usize)>,
    ici: usize,
    suivant: usize,
    cote: Option<Cote>,
    bas: usize,
    en_bas: bool,
    zoom: f32,
    plan: bool,
    cherche: Recherche,
    propose: Option<Propose>,
    /// La palette de commandes : ce qu'on y ecrit, le rang choisi.
    palette: Option<(String, usize)>,
    tient: bool,
    repete: Option<(KeyCode, f32)>,
    message: (String, f32),
    clignote: f32,
    fichiers: Vec<(String, String)>,
    /// La puce que l'atelier attend : son module, son trait (nm), si elle est sur du verre.
    cible: Option<([u8; 3], u16, bool)>,
}

const C_GARDER: u32 = 1;
const C_GRAVER: u32 = 2;
const C_FERMER: u32 = 3;
const C_NEUF: u32 = 4;
const C_ANNULER: u32 = 10;
const C_REFAIRE: u32 = 11;
const C_COUPER: u32 = 12;
const C_COPIER: u32 = 13;
const C_COLLER: u32 = 14;
const C_TOUT: u32 = 15;
const C_COMMENTER: u32 = 16;
const C_DOUBLER: u32 = 17;
const C_MONTER: u32 = 18;
const C_DESCENDRE: u32 = 19;
const C_CHERCHER: u32 = 20;
const C_COTE: u32 = 30;
const C_BAS: u32 = 31;
const C_PLAN: u32 = 32;
const C_GRAND: u32 = 33;
const C_PETIT: u32 = 34;
const C_PALETTE: u32 = 35;
const C_AIDE: u32 = 36;
const C_FAUTE: u32 = 37;
/// Toutes les commandes, comme la palette les montre.
const COMMANDES: [(u32, &str, &str); 23] = [
    (C_GRAVER, "Graver dans la pièce", "Ctrl Entrée"),
    (C_GARDER, "Enregistrer la puce", "Ctrl S"),
    (C_NEUF, "Nouvelle puce", "Ctrl N"),
    (C_FERMER, "Fermer l'onglet", "Ctrl W"),
    (C_ANNULER, "Annuler", "Ctrl Z"),
    (C_REFAIRE, "Rétablir", "Ctrl Y"),
    (C_COUPER, "Couper", "Ctrl X"),
    (C_COPIER, "Copier", "Ctrl C"),
    (C_COLLER, "Coller", "Ctrl V"),
    (C_TOUT, "Tout choisir", "Ctrl A"),
    (C_CHERCHER, "Chercher et remplacer", "Ctrl F"),
    (C_COMMENTER, "Mettre en commentaire", "Ctrl /"),
    (C_DOUBLER, "Doubler la ligne", "Ctrl D"),
    (C_MONTER, "Monter la ligne", "Alt Haut"),
    (C_DESCENDRE, "Descendre la ligne", "Alt Bas"),
    (C_FAUTE, "Aller à la faute", "F8"),
    (C_COTE, "Montrer le panneau de gauche", "Ctrl B"),
    (C_BAS, "Montrer le panneau du bas", "Ctrl J"),
    (C_PLAN, "Montrer le plan du texte", ""),
    (C_GRAND, "Agrandir le texte", "Ctrl +"),
    (C_PETIT, "Réduire le texte", "Ctrl -"),
    (C_PALETTE, "Palette de commandes", "F1"),
    (C_AIDE, "Aide des langages", ""),
];

/// L'aide : le langage du circuit, puis Plume et l'assembleur.
const AIDE: [(&str, &str); 16] = [
    ("puce Nom", "La première ligne d'un circuit : son nom."),
    ("plus @ 1", "La broche du plus ; « moins @ 2 », celle du moins."),
    ("entrée a @ 3, b", "Des broches que la puce lit."),
    ("sortie s[4] @ 5", "Quatre broches qu'elle tient. « bus » : les deux à la fois."),
    ("fil f[8] = a + b", "Un fil de huit bits, et ce qu'il vaut toujours."),
    ("registre n[8] à h", "Il retient, et change quand h monte."),
    ("n <- n + 1", "Ce que le registre vaudra au prochain battement."),
    ("a & b, a | b, a ^ b, ~a", "Et, ou, ou bien l'un ou bien l'autre, non."),
    ("s = a si c sinon b", "L'un ou l'autre, selon c."),
    ("oscillateur h 1 kHz", "Une horloge gravée dans la puce."),
    ("mémoire m[256] de 8 à h", "Une mémoire vive. « rom » : morte, « durable » : qui tient sans courant."),
    ("rom m[256] de 8 = programme", "Elle contient le texte de l'onglet programme."),
    ("plume", "La première ligne d'un programme en Plume."),
    ("fonction f(x) { }", "Plume : une fonction. « retourne » rend une valeur."),
    ("tant que x { }", "Plume : recommence tant que c'est vrai. « boucle » : toujours."),
    ("mem[0xFF10] = 1", "Plume : écrit dans la mémoire, ou dans ce qui y est branché."),
];

/// Combien de cases prend cette lettre.
fn cases(c: char) -> usize {
    if width(c.encode_utf8(&mut [0; 4])) > LETTRE + 0.5 { 2 } else { 1 }
}

impl Code {
    pub fn neuf() -> Code {
        let mut c = Code {
            projets: Vec::new(), onglets: Vec::new(), ici: 0, suivant: 0, cote: Some(Cote::Explorateur), bas: 0, en_bas: true, zoom: 0.0, plan: true, cherche: Recherche::default(), propose: None, palette: None, tient: false, repete: None,
            message: Default::default(), clignote: 0.0, fichiers: gardees(), cible: None,
        };
        c.ouvrir("Clignotant", Gravure { circuit: exemples::CLIGNOTANT.into(), programme: String::new() }, 4000, false, None);
        c
    }
    fn ouvrir(&mut self, nom: &str, g: Gravure, trait_: u16, verre: bool, module: Option<[u8; 3]>) {
        // Le meme module, le meme fichier : on y revient.
        if let Some(p) = self.projets.iter().position(|p| if module.is_some() { p.module == module } else { p.module.is_none() && p.nom == nom && p.change == [false; 2] }) {
            let id = self.projets[p].id;
            if module.is_some() && self.projets[p].gravure() != g && self.projets[p].change == [false; 2] {
                self.projets[p] = Projet::neuf(id, nom, g, Procede { trait_: trait_ as f64 * 1e-9, verre }, module);
            }
            self.montrer(id, 0);
            return;
        }
        self.suivant += 1;
        let id = self.suivant;
        let programme = !g.programme.trim().is_empty();
        self.projets.push(Projet::neuf(id, nom, g, Procede { trait_: trait_ as f64 * 1e-9, verre }, module));
        if programme {
            self.montrer(id, 1);
        }
        self.montrer(id, 0);
    }
    fn montrer(&mut self, id: usize, k: usize) {
        self.ici = self.onglets.iter().position(|o| *o == (id, k)).unwrap_or_else(|| {
            self.onglets.push((id, k));
            self.onglets.len() - 1
        });
        self.propose = None;
    }
    fn projet(&self) -> Option<(&Projet, usize)> {
        let (id, k) = *self.onglets.get(self.ici)?;
        self.projets.iter().find(|p| p.id == id).map(|p| (p, k))
    }
    fn projet_mut(&mut self) -> Option<(&mut Projet, usize)> {
        let (id, k) = *self.onglets.get(self.ici)?;
        self.projets.iter_mut().find(|p| p.id == id).map(|p| (p, k))
    }
    fn texte(&mut self) -> Option<&mut Texte> {
        self.projet_mut().map(|(p, k)| &mut p.textes[k])
    }
    fn change(&mut self, lettre: bool, f: impl FnOnce(&mut Texte)) {
        let Some((p, k)) = self.projet_mut() else { return };
        let t = &mut p.textes[k];
        t.retenir(lettre);
        f(t);
        (p.attend, p.change[k]) = (0.0, true);
        self.clignote = 0.0;
    }
    fn dire(&mut self, t: String) {
        self.message = (t, 5.0);
    }
    fn fermer(&mut self, k: usize) {
        if k < self.onglets.len() {
            let (id, _) = self.onglets.remove(k);
            if !self.onglets.iter().any(|o| o.0 == id) {
                self.projets.retain(|p| p.id != id);
            }
            if self.ici >= k && self.ici > 0 {
                self.ici -= 1;
            }
        }
    }
    fn copier(&mut self) {
        // Sans rien de choisi : la ligne entiere.
        let Some(t) = self.texte() else { return };
        let t = t.choisi().unwrap_or_else(|| t.lignes[t.ici.0].iter().collect::<String>() + "\n");
        crate::plat::copy(&t);
        *COPIE.lock().unwrap() = t;
    }

    fn faire(&mut self, c: u32, b: &mut Commun) {
        match c {
            C_GARDER => {
                let Some((p, _)) = self.projet_mut() else { return };
                let g = p.gravure();
                let nom = p.fait.as_ref().map_or(p.nom.clone(), |d| d.puce.nom.clone());
                let f = format!("{DOSSIER}/{}.puce", nom.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '-' }).collect::<String>().trim());
                let bon = std::fs::create_dir_all(DOSSIER).is_ok() && std::fs::write(&f, if g.programme.trim().is_empty() { g.circuit } else { g.circuit + COUPE + &g.programme }).is_ok();
                if bon {
                    p.change = [false; 2];
                    if p.module.is_none() {
                        p.nom = nom;
                    }
                }
                self.fichiers = gardees();
                self.dire(if bon { mots("Gardé dans {}", &[&f]) } else { mot("La puce n'a pas pu être gardée.") });
            }
            C_GRAVER => {
                let cible = self.cible;
                let Some((p, _)) = self.projet_mut() else { return };
                let Some(m) = p.module.or(cible.map(|c| c.0)) else {
                    self.dire(mot("Ouvre d'abord un module de silicium à l'atelier : onglet Module, « Écrire son circuit »."));
                    return;
                };
                p.relire();
                p.change = [false; 2];
                b.ecrite = Some((m, p.gravure()));
            }
            C_FERMER => self.fermer(self.ici),
            C_NEUF => {
                let n = self.suivant + 1;
                self.ouvrir(&mots("Puce {}", &[&n.to_string()]), Gravure { circuit: format!("puce Puce{n}\nplus @ 1\nmoins @ 2\nentrée a @ 3\nsortie s @ 4\ns = ~a\n"), programme: String::new() }, 4000, false, None);
            }
            C_ANNULER | C_REFAIRE => {
                if let Some((p, k)) = self.projet_mut() {
                    p.textes[k].defaire(c == C_REFAIRE);
                    (p.attend, p.change[k]) = (0.0, true);
                }
            }
            C_COPIER => self.copier(),
            C_COUPER => {
                self.copier();
                self.change(false, |t| {
                    if !t.oter() {
                        let l = t.ici.0;
                        t.lignes.remove(l);
                        if t.lignes.is_empty() {
                            t.lignes.push(Vec::new());
                        }
                        t.ici = (l.min(t.lignes.len() - 1), 0);
                    }
                });
            }
            C_COLLER => {
                let t = crate::plat::paste().unwrap_or_else(|| COPIE.lock().unwrap().clone()).replace("\r\n", "\n").replace('\r', "\n");
                if !t.is_empty() {
                    self.change(false, |x| x.ecrire(&t));
                }
            }
            C_TOUT => {
                if let Some(t) = self.texte() {
                    let n = t.lignes.len() - 1;
                    (t.ancre, t.ici) = (Some((0, 0)), (n, t.lignes[n].len()));
                }
            }
            C_COMMENTER => self.change(false, |t| t.commenter()),
            C_DOUBLER => self.change(false, |t| t.doubler()),
            C_MONTER => self.change(false, |t| t.deplacer(-1)),
            C_DESCENDRE => self.change(false, |t| t.deplacer(1)),
            C_CHERCHER => {
                self.cherche.ouverte = !self.cherche.ouverte;
                if let Some(c) = self.texte().and_then(|t| t.choisi()).filter(|c| !c.contains('\n')) {
                    self.cherche.texte = c;
                }
            }
            C_COTE => self.cote = if self.cote.is_some() { None } else { Some(Cote::Explorateur) },
            C_BAS => self.en_bas = !self.en_bas,
            C_PLAN => self.plan = !self.plan,
            C_GRAND => self.zoom = (self.zoom + 0.5).min(3.0),
            C_PETIT => self.zoom = (self.zoom - 0.5).max(-1.0),
            C_PALETTE => self.palette = Some(Default::default()),
            C_AIDE => self.cote = Some(Cote::Aide),
            C_FAUTE => {
                let f = self.projet().and_then(|(p, _)| Some((p.id, p.faute()?)));
                if let Some((id, (k, l))) = f {
                    self.montrer(id, k);
                    self.aller(l);
                }
            }
            _ => {}
        }
    }
    fn aller(&mut self, l: usize) {
        if let Some(t) = self.texte() {
            let l = l.min(t.lignes.len() - 1);
            (t.ici, t.ancre, t.haut) = ((l, 0), None, l.saturating_sub(8));
        }
    }

    // ---- Le clavier ----

    fn proposer(&mut self) {
        self.propose = None;
        let Some((p, k)) = self.projet() else { return };
        let t = &p.textes[k];
        let l = &t.lignes[t.ici.0];
        let bon = |c: &char| c.is_alphanumeric() || *c == '_';
        let n = l[..t.ici.1].iter().rev().take_while(|c| bon(c)).count();
        let de = (t.ici.0, t.ici.1 - n);
        if n < 2 || l[de.1].is_ascii_digit() || l[..de.1].windows(2).any(|w| w == ['/', '/']) {
            return;
        }
        let debut = info::masque::nu(&l[de.1..t.ici.1].iter().collect::<String>());
        // Les noms des deux textes, puis les mots du langage.
        let mut noms: Vec<String> = Vec::new();
        for x in &p.textes {
            for l in &x.lignes {
                for m in l.split(|c| !bon(c)).filter(|m| m.len() > n) {
                    let m: String = m.iter().collect();
                    if !m.starts_with(|c: char| c.is_ascii_digit()) && info::masque::nu(&m).starts_with(&debut) && !noms.contains(&m) {
                        noms.push(m);
                    }
                }
            }
        }
        noms.sort();
        for m in MOTS.split_whitespace().filter(|m| m.starts_with(&debut) && m.len() > debut.len()) {
            if !noms.iter().any(|x| info::masque::nu(x) == m) {
                noms.push(m.into());
            }
        }
        noms.truncate(8);
        if !noms.is_empty() {
            self.propose = Some(Propose { de, l: noms, rang: 0 });
        }
    }
    fn accepter(&mut self) {
        let Some(p) = self.propose.take() else { return };
        let m = p.l[p.rang].clone();
        self.change(false, |t| {
            t.ancre = Some(p.de);
            t.ecrire(&m);
        });
    }

    fn clavier(&mut self, g: &mut Gui, rangs: usize, b: &mut Commun) {
        if !g.clavier || g.menu_ouvert().is_some() {
            return;
        }
        let inp = g.inp;
        let appuie = |k: KeyCode| inp.pressed.contains(&k);
        let commande = inp.ctrl() || inp.down(KeyCode::SuperRight);
        let alt = inp.down(KeyCode::AltLeft);
        if appuie(KeyCode::Escape) {
            if self.palette.take().is_some() || self.propose.take().is_some() || std::mem::take(&mut self.cherche.ouverte) {
                g.mem.focus = 0;
                b.echap = true;
            }
            return;
        }
        if appuie(KeyCode::F1) || commande && inp.shift() && inp.typed.iter().any(|t| t.1.eq_ignore_ascii_case("p")) {
            self.palette = Some(Default::default());
            return;
        }
        if commande {
            if appuie(KeyCode::Enter) {
                self.faire(C_GRAVER, b);
                return;
            }
            for (_, l) in &inp.typed {
                let c = match l.to_uppercase().as_str() {
                    "S" => C_GARDER,
                    "N" => C_NEUF,
                    "W" => C_FERMER,
                    "F" | "H" => C_CHERCHER,
                    "B" => C_COTE,
                    "J" => C_BAS,
                    "+" | "=" => C_GRAND,
                    "-" => C_PETIT,
                    _ if g.mem.focus != 0 => continue,
                    "Z" if inp.shift() => C_REFAIRE,
                    "Z" => C_ANNULER,
                    "Y" => C_REFAIRE,
                    "A" => C_TOUT,
                    "C" => C_COPIER,
                    "X" => C_COUPER,
                    "V" => C_COLLER,
                    "D" => C_DOUBLER,
                    "/" | ":" => C_COMMENTER,
                    _ => continue,
                };
                self.faire(c, b);
            }
        }
        if appuie(KeyCode::F8) {
            self.faire(C_FAUTE, b);
        }
        if g.mem.focus != 0 || self.palette.is_some() || self.onglets.is_empty() {
            return;
        }
        if !commande {
            let mut ecrit = false;
            for _ in 0..inp.backspace {
                self.change(true, |t| t.effacer(true));
                ecrit = true;
            }
            for c in inp.text.chars() {
                match c {
                    '\r' | '\n' | '\t' if self.propose.is_some() => self.accepter(),
                    '\t' if inp.shift() => self.change(false, |t| t.decaler(false)),
                    '\t' if self.texte().is_some_and(|t| t.choix().is_some()) => self.change(false, |t| t.decaler(true)),
                    '\r' | '\n' => self.change(false, |t| t.a_la_ligne()),
                    c if c == '\t' || !c.is_control() => {
                        // Ce qui s'ouvre se ferme.
                        let paire = match c { '(' => ")", '{' => "}", '[' => "]", '"' => "\"", _ => "" };
                        self.change(true, |t| {
                            let suite = t.lignes[t.ici.0].get(t.ici.1).copied();
                            if t.choix().is_none() && suite == Some(c) && matches!(c, ')' | '}' | ']' | '"') {
                                t.ici.1 += 1;
                                return;
                            }
                            let seul = suite.is_none_or(|c| c == ' ' || c == ')');
                            t.ecrire(c.encode_utf8(&mut [0; 4]));
                            if !paire.is_empty() && seul {
                                t.ecrire(paire);
                                t.ici.1 -= 1;
                            }
                        });
                        ecrit = true;
                    }
                    _ => {}
                }
            }
            if ecrit {
                self.proposer();
                if let Some(t) = self.texte() {
                    t.montrer(rangs);
                }
            }
        }
        // Les fleches se repetent quand on les tient.
        const FLECHES: [KeyCode; 9] = [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::Home, KeyCode::End, KeyCode::PageUp, KeyCode::PageDown, KeyCode::Delete];
        let mut coups: Vec<KeyCode> = inp.pressed.iter().copied().filter(|k| FLECHES.contains(k)).collect();
        if let Some(k) = coups.last() {
            self.repete = Some((*k, 0.4));
        } else if let Some((k, reste)) = self.repete.filter(|r| inp.down(r.0)) {
            self.repete = Some((k, reste - g.dt));
            if reste - g.dt <= 0.0 {
                self.repete = Some((k, 0.035));
                coups.push(k);
            }
        } else {
            self.repete = None;
        }
        for k in &coups {
            if let Some(p) = self.propose.as_mut().filter(|_| matches!(k, KeyCode::ArrowUp | KeyCode::ArrowDown)) {
                p.rang = (p.rang as i32 + if *k == KeyCode::ArrowDown { 1 } else { -1 }).rem_euclid(p.l.len() as i32) as usize;
                continue;
            }
            self.propose = None;
            if *k == KeyCode::Delete {
                self.change(true, |t| t.effacer(false));
                continue;
            }
            if alt && matches!(k, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                self.faire(if *k == KeyCode::ArrowUp { C_MONTER } else { C_DESCENDRE }, b);
                continue;
            }
            self.clignote = 0.0;
            let Some(t) = self.texte() else { return };
            t.lancee = false;
            t.ancre = if inp.shift() { t.ancre.or(Some(t.ici)) } else { None };
            match k {
                KeyCode::ArrowLeft if commande || alt => t.sauter(-1),
                KeyCode::ArrowRight if commande || alt => t.sauter(1),
                KeyCode::ArrowLeft => t.bouger(-1, 0),
                KeyCode::ArrowRight => t.bouger(1, 0),
                KeyCode::ArrowUp => t.bouger(0, -1),
                KeyCode::ArrowDown => t.bouger(0, 1),
                KeyCode::Home if commande => t.ici = (0, 0),
                KeyCode::End if commande => t.ici = (t.lignes.len() - 1, t.lignes.last().map_or(0, |l| l.len())),
                // Debut : la premiere lettre, puis la marge.
                KeyCode::Home => {
                    let k = t.lignes[t.ici.0].iter().take_while(|c| **c == ' ').count();
                    t.ici.1 = if t.ici.1 == k { 0 } else { k };
                }
                KeyCode::End => t.ici.1 = t.lignes[t.ici.0].len(),
                KeyCode::PageUp => t.bouger(0, 1 - rangs as i32),
                _ => t.bouger(0, rangs as i32 - 1),
            }
            t.montrer(rangs);
        }
    }

    // ---- L'image ----

    fn cote(&mut self, g: &mut Gui, r: Rect, c: Cote, b: &mut Commun) {
        g.plein(r, PANNEAU);
        let (h, ma) = (g.p(fe::LIGNE), g.p(5.0));
        let titre = match c { Cote::Explorateur => "Explorateur", Cote::Recherche => "Rechercher", Cote::Modeles => "Modèles", Cote::Aide => "Aide des langages" };
        g.dans([r[0] + ma, r[1], r[2] - 2.0 * ma, h], &mot(titre).to_uppercase(), DOUX, false);
        let zone = [r[0], r[1] + h, r[2], r[3] - h];
        let hl = g.p(12.0);
        match c {
            Cote::Explorateur | Cote::Modeles => {
                // Un arbre : des titres, des lignes.
                enum Va {
                    Rien,
                    Onglet(usize, usize),
                    Fichier(String),
                    Modele(usize, usize),
                }
                let mut l: Vec<(Va, String, bool, usize)> = Vec::new();
                if c == Cote::Explorateur {
                    for p in &self.projets {
                        l.push((Va::Rien, p.nom.clone(), false, 0));
                        for (k, n) in ["circuit.puce", "programme.plume"].iter().enumerate() {
                            l.push((Va::Onglet(p.id, k), format!("{}{}", n, if p.change[k] { " •" } else { "" }), self.onglets.get(self.ici) == Some(&(p.id, k)), 1));
                        }
                    }
                    l.push((Va::Rien, mot("Puces gardées"), false, 0));
                    l.extend(self.fichiers.iter().map(|f| (Va::Fichier(f.1.clone()), f.0.clone(), false, 1)));
                } else {
                    for (k, (t, m)) in [("Circuits", &exemples::CIRCUITS[..]), ("Programmes", &exemples::PROGRAMMES[..])].into_iter().enumerate() {
                        l.push((Va::Rien, mot(t), false, 0));
                        l.extend(m.iter().enumerate().map(|(i, m)| (Va::Modele(k, i), mot(m.0), false, 1)));
                    }
                }
                let d = g.defiler(num("arbre", c as usize), zone, l.len() as f32 * hl + g.p(4.0));
                g.debut(zone);
                let mut va = None;
                for (i, (v, n, ici, marge)) in l.into_iter().enumerate() {
                    let q = [zone[0], zone[1] + i as f32 * hl - d, zone[2] - g.p(4.0), hl];
                    let titre = marge == 0;
                    if ici {
                        g.plein(q, NUANCE);
                    } else if !titre && g.sur(q) {
                        g.plein(q, SURVOL);
                    }
                    let x = q[0] + ma + g.p(8.0 * marge as f32);
                    if !titre {
                        g.dessin(x, q[1] + g.p(1.5), if matches!(v, Va::Onglet(_, 1) | Va::Modele(1, _)) { &fe::PAGE } else { &fe::CODE }, if ici { JAUNE } else { DOUX });
                    }
                    let x = x + if titre { 0.0 } else { g.p(12.0) };
                    g.dans([x, q[1], q[0] + q[2] - x, hl], &n, if titre { DOUX } else { TEXTE }, false);
                    if !titre && g.clic(q) {
                        va = Some(v);
                    }
                }
                g.fin();
                match va {
                    Some(Va::Onglet(id, k)) => self.montrer(id, k),
                    Some(Va::Fichier(f)) => {
                        if let Ok(t) = std::fs::read_to_string(&f) {
                            let (c, p) = t.split_once(COUPE).unwrap_or((&t, ""));
                            let nom = std::path::Path::new(&f).file_stem().and_then(|n| n.to_str()).unwrap_or("puce").to_string();
                            self.ouvrir(&nom, Gravure { circuit: c.into(), programme: p.into() }, 4000, false, None);
                        }
                    }
                    Some(Va::Modele(0, i)) => {
                        let m = exemples::CIRCUITS[i];
                        self.ouvrir(m.0, Gravure { circuit: m.1.into(), programme: String::new() }, 4000, false, None);
                    }
                    Some(Va::Modele(_, i)) => {
                        // Un programme va dans la puce ouverte.
                        if let Some(id) = self.projet().map(|(p, _)| p.id) {
                            self.montrer(id, 1);
                            self.change(false, |t| {
                                t.lignes = Texte::de(exemples::PROGRAMMES[i].1).lignes;
                                (t.ici, t.ancre, t.haut) = ((0, 0), None, 0);
                            });
                        }
                    }
                    _ => {}
                }
            }
            Cote::Recherche => {
                let q = [r[0] + ma, zone[1] + g.p(2.0), r[2] - 2.0 * ma, h];
                g.champ(num("code cherche", 0), q, &mut self.cherche.texte, &mot("Chercher partout"), 60);
                let zone = [zone[0], q[1] + h + g.p(4.0), zone[2], zone[3] - h - g.p(6.0)];
                let mut l = Vec::new();
                for p in &self.projets {
                    for k in 0..2 {
                        for (a, _) in p.textes[k].chercher(&self.cherche.texte).into_iter().take(200) {
                            l.push((p.id, k, a, p.textes[k].lignes[a.0].iter().collect::<String>().trim().to_string()));
                        }
                    }
                }
                let d = g.defiler(num("trouves", 0), zone, l.len() as f32 * hl);
                g.debut(zone);
                for (i, (id, k, a, t)) in l.into_iter().enumerate() {
                    let q = [zone[0], zone[1] + i as f32 * hl - d, zone[2] - g.p(4.0), hl];
                    if g.sur(q) {
                        g.plein(q, SURVOL);
                    }
                    let n = format!("{}", a.0 + 1);
                    g.dans([q[0] + ma, q[1], g.p(20.0), hl], &n, PALE, false);
                    g.dans([q[0] + ma + g.p(22.0), q[1], q[2] - g.p(30.0), hl], &t, TEXTE, false);
                    if g.clic(q) {
                        self.montrer(id, k);
                        self.aller(a.0);
                    }
                }
                g.fin();
            }
            Cote::Aide => {
                let haut = AIDE.len() as f32 * g.p(36.0);
                let d = g.defiler(num("aide", 0), zone, haut);
                g.debut(zone);
                let mut y = zone[1] - d + g.p(2.0);
                for (c, t) in AIDE {
                    g.txt(zone[0] + ma, y, c, JAUNE);
                    y += g.p(10.0);
                    y += g.long([zone[0] + ma, y, zone[2] - 2.0 * ma - g.p(4.0), 0.0], &mot(t), DOUX) + g.p(5.0);
                }
                g.fin();
            }
        }
        let _ = b;
    }

    /// Le texte ; rend le nombre de lignes qui se voient.
    fn page(&mut self, g: &mut Gui, r: Rect) -> usize {
        let k = (g.k * 0.75 + self.zoom).round().max(1.0);
        let (lw, lh) = (LETTRE * k, HAUTE * k);
        let rangs = ((r[3] - 2.0 * k) / lh).max(1.0) as usize;
        g.plein(r, FOND);
        let plan = if self.plan && r[2] > g.p(260.0) { g.p(44.0) } else { 0.0 };
        let (t0, dt) = (self.clignote, g.dt);
        self.clignote += dt;
        let cherche = if self.cherche.ouverte || self.cote == Some(Cote::Recherche) { self.cherche.texte.clone() } else { String::new() };
        let tient = self.tient;
        let Some((p, kt)) = self.projet_mut() else {
            g.long([r[0] + g.p(20.0), r[1] + g.p(20.0), r[2] - g.p(40.0), 0.0], &mot("Rien d'ouvert. Choisis une puce à gauche, ou « Nouvelle puce »."), PALE);
            return rangs;
        };
        let faute = p.faute().filter(|f| f.0 == kt).map(|f| f.1);
        let erreur = p.fait.as_ref().err().map(|e| redite(e)).unwrap_or_default();
        let t = &mut p.textes[kt];
        let marge = lw * (t.lignes.len().to_string().len().max(3) as f32 + 2.0);
        let debut = r[0] + marge;
        let fin = r[0] + r[2] - plan;
        let colonnes = ((fin - debut) / lw).max(8.0) as usize;
        // La colonne d'une lettre, en cases.
        let place = |l: &[char], n: usize| l[..n.min(l.len())].iter().map(|c| cases(*c)).sum::<usize>();
        let sous = |t: &Texte, m: (f32, f32)| -> Lieu {
            let l = (((m.1 - r[1] - k) / lh).max(0.0) as usize + t.haut).min(t.lignes.len() - 1);
            let voulu = ((m.0 - debut) / lw + 0.5).max(0.0) as usize + t.gauche;
            let mut x = 0;
            for (n, c) in t.lignes[l].iter().enumerate() {
                if x + cases(*c) > voulu {
                    return (l, n);
                }
                x += cases(*c);
            }
            (l, t.lignes[l].len())
        };
        // La souris.
        let zone = [r[0], r[1], r[2] - plan, r[3]];
        let mut tient = tient;
        if g.sur(r) {
            if dedans(g.inp.mouse, zone) {
                g.curseur = 3;
            }
            if g.inp.scroll != 0.0 {
                if g.inp.shift() {
                    t.gauche = (t.gauche as i32 - g.inp.scroll.signum() as i32 * 4).max(0) as usize;
                } else {
                    t.haut = (t.haut as i32 - g.inp.scroll.signum() as i32 * 3).clamp(0, (t.lignes.len() as i32 - 3).max(0)) as usize;
                }
            }
        }
        if g.sur(zone) && g.inp.lmb_click {
            g.mem.focus = 0;
            let ici = sous(t, g.inp.mouse);
            if g.double(zone) {
                let (a, b) = t.mot_en(ici);
                (t.ancre, t.ici) = (Some(a), b);
            } else {
                t.ancre = if g.inp.shift() { t.ancre.or(Some(t.ici)) } else { Some(ici) };
                (t.ici, t.lancee) = (ici, false);
                tient = true;
            }
        } else if tient && g.inp.lmb {
            t.ici = sous(t, g.inp.mouse);
            if g.inp.mouse.1 < r[1] {
                t.haut = t.haut.saturating_sub(1);
            } else if g.inp.mouse.1 > r[1] + r[3] && t.haut + 1 < t.lignes.len() {
                t.haut += 1;
            }
        } else {
            tient = false;
        }
        // Une ligne trop longue glisse pour montrer le curseur.
        if g.clavier && !g.sur(r) || g.inp.scroll == 0.0 {
            let x = place(&t.lignes[t.ici.0], t.ici.1);
            if (t.haut..t.haut + rangs).contains(&t.ici.0) && t0 == 0.0 {
                t.gauche = t.gauche.clamp((x + 4).saturating_sub(colonnes), x);
            }
        }
        let trouves = t.chercher(&cherche);
        let choix = t.choix();
        // Le mot sous le curseur se montre partout ou il est.
        let (a, b) = t.mot_en(t.ici);
        let meme: Vec<char> = t.lignes[a.0][a.1..b.1].to_vec();
        let meme = if meme.len() > 1 && meme.iter().all(|c| c.is_alphanumeric() || *c == '_') { meme } else { Vec::new() };
        let clair = [0.92, 0.93, 0.96, 1.0];
        g.debut(r);
        for l in t.haut..(t.haut + rangs + 1).min(t.lignes.len()) {
            let y = r[1] + k + lh * (l - t.haut) as f32;
            let li = &t.lignes[l];
            if faute == Some(l) {
                g.plein([r[0], y - k, fin - r[0], lh], [0.32, 0.12, 0.12, 1.0]);
            } else if l == t.ici.0 {
                g.plein([r[0], y - k, fin - r[0], lh], [0.155, 0.17, 0.205, 1.0]);
            }
            let n = (l + 1).to_string();
            g.ui.ink(debut - lw * 1.4 - width(&n) * k, y, k, &n, if l == t.ici.0 { [0.78, 0.82, 0.9, 1.0] } else { [0.36, 0.4, 0.48, 1.0] });
            let x_de = |c: usize| debut + (c as f32 - t.gauche as f32) * lw;
            // Les retraits.
            let blancs = li.iter().take_while(|c| **c == ' ').count();
            for c in (2..blancs).step_by(2) {
                if c >= t.gauche {
                    g.plein([x_de(c), y - k, (k * 0.5).max(1.0), lh], [0.24, 0.26, 0.32, 1.0]);
                }
            }
            let bande = |g: &mut Gui, a: usize, b: usize, c: fe::Coul| {
                let (x0, x1) = (x_de(place(li, a)).max(debut), x_de(place(li, b)).min(fin));
                if x1 > x0 {
                    g.plein([x0, y - k, x1 - x0, lh], c);
                }
            };
            if !meme.is_empty() {
                for c in 0..li.len().saturating_sub(meme.len() - 1) {
                    let borne = |c: Option<&char>| c.is_none_or(|c| !(c.is_alphanumeric() || *c == '_'));
                    if li[c..c + meme.len()] == meme[..] && borne(c.checked_sub(1).map(|k| &li[k])) && borne(li.get(c + meme.len())) {
                        bande(g, c, c + meme.len(), [0.23, 0.27, 0.34, 1.0]);
                    }
                }
            }
            for (a, b) in trouves.iter().filter(|x| x.0 .0 == l) {
                bande(g, a.1, b.1, [0.45, 0.36, 0.1, 1.0]);
            }
            if let Some((a, b)) = choix.filter(|(a, b)| l >= a.0 && l <= b.0) {
                let (de, a_) = (if l == a.0 { a.1 } else { 0 }, if l == b.0 { b.1 } else { li.len() });
                bande(g, de, a_, [0.17, 0.33, 0.56, 1.0]);
                if l < b.0 {
                    let x = x_de(place(li, li.len()));
                    if x >= debut && x < fin {
                        g.plein([x, y - k, lw * 0.6, lh], [0.17, 0.33, 0.56, 1.0]);
                    }
                }
            }
            let (mut c, mut col) = (0, 0);
            for (long, rgb) in couleurs(li) {
                for z in &li[c..c + long] {
                    let n = cases(*z);
                    if *z != ' ' && col >= t.gauche && x_de(col + n) <= fin {
                        let mut o = [0; 4];
                        let z = z.encode_utf8(&mut o);
                        let e = ((n as f32 * LETTRE - width(z)) / 2.0).round().max(0.0);
                        g.ui.ink(x_de(col) + e * k, y, k, z, rgb);
                    }
                    col += n;
                }
                c += long;
            }
            if faute == Some(l) {
                // La faute, dite au bout de sa ligne.
                let x = x_de(place(li, li.len()) + 3).max(debut);
                for c in 0..(col.max(1)) {
                    if c >= t.gauche && c % 2 == 0 && x_de(c) < fin {
                        g.plein([x_de(c), y + 8.0 * k, lw, (k * 0.7).max(1.0)], ROUGE);
                    }
                }
                let m = erreur.split_once(" : ").map_or(erreur.as_str(), |e| e.1);
                let mut coupe = m.to_string();
                while x + width(&coupe) * k > fin && coupe.pop().is_some() {}
                g.ui.ink(x, y, k, &coupe, [0.95, 0.5, 0.45, 1.0]);
            }
            if l == t.ici.0 && g.clavier && g.mem.focus == 0 && (t0 * 1.9) as i32 % 2 == 0 {
                let x = x_de(place(li, t.ici.1));
                if x >= debut - 1.0 && x < fin {
                    g.plein([x - (k * 0.5).floor(), y - k, k.max(1.0), lh], clair);
                }
            }
        }
        // Le plan du texte : chaque lettre un point.
        if plan > 0.0 {
            let q = [fin, r[1], plan, r[3]];
            g.plein(q, [0.105, 0.115, 0.14, 1.0]);
            let e = (g.k * 0.5).max(1.0);
            let n = (r[3] / (e * 2.0)) as usize;
            let total = t.lignes.len();
            let de = if total > n { ((t.haut as f32 / total as f32) * (total - n) as f32) as usize } else { 0 };
            if g.tirer(num("plan", 0), q).is_some() {
                let l = ((g.inp.mouse.1 - q[1]) / (e * 2.0)).max(0.0) as usize + de;
                t.haut = l.saturating_sub(rangs / 2).min(total.saturating_sub(3));
            }
            g.plein([q[0], q[1] + (t.haut.saturating_sub(de)) as f32 * e * 2.0, plan, rangs as f32 * e * 2.0], [1.0, 1.0, 1.0, 0.06]);
            for (i, li) in t.lignes.iter().skip(de).take(n).enumerate() {
                let y = q[1] + i as f32 * e * 2.0;
                if faute == Some(de + i) {
                    g.plein([q[0], y, plan, e * 2.0], [0.7, 0.2, 0.2, 0.7]);
                }
                let mut c = 0;
                for (long, rgb) in couleurs(li) {
                    if li[c] != ' ' && c as f32 * e < plan - g.p(4.0) {
                        g.plein([q[0] + g.p(2.0) + c as f32 * e, y, (long as f32 * e).min(plan - g.p(4.0) - c as f32 * e), e], [rgb[0] * 0.8, rgb[1] * 0.8, rgb[2] * 0.8, 0.8]);
                    }
                    c += long;
                }
            }
        }
        // Les mots proposes, sous celui qu'on ecrit.
        let ou = (t.haut, t.gauche);
        let de = self.propose.as_ref().map(|p| p.de);
        let col = de.and_then(|d| self.projet().map(|(p, k)| place(&p.textes[k].lignes[d.0], d.1)));
        if let (Some(p), Some(col)) = (&mut self.propose, col) {
            let (x, y) = (debut + (col as f32 - ou.1 as f32) * lw, r[1] + k + lh * (p.de.0 + 1 - ou.0.min(p.de.0)) as f32);
            let large = p.l.iter().map(|m| m.chars().count()).max().unwrap_or(4) as f32 * lw + 14.0 * k;
            let haut = p.l.len() as f32 * lh + 2.0 * k;
            let y = if y + haut > r[1] + r[3] { y - lh - haut } else { y };
            g.plein([x, y, large, haut], PANNEAU);
            g.cadre([x, y, large, haut], FILET);
            for (i, m) in p.l.iter().enumerate() {
                let yy = y + k + i as f32 * lh;
                if i == p.rang {
                    g.plein([x + k, yy, large - 2.0 * k, lh], NUANCE);
                }
                g.ui.ink(x + 6.0 * k, yy + k, k, m, if MOTS.contains(&format!(" {m} ")) { [1.0, 0.78, 0.42, 1.0] } else { TEXTE });
            }
        }
        g.fin();
        self.tient = tient;
        rangs
    }

    /// La recherche dans le texte : en haut a droite, comme partout.
    fn barre_de_recherche(&mut self, g: &mut Gui, r: Rect) {
        let h = g.p(fe::LIGNE);
        let l = g.p(210.0).min(r[2]);
        let q = [r[0] + r[2] - l - g.p(4.0), r[1], l, 2.0 * h + g.p(7.0)];
        g.plein(q, PANNEAU);
        g.cadre(q, FILET);
        let n = self.projet().map_or(Vec::new(), |(p, k)| p.textes[k].chercher(&self.cherche.texte));
        let x = q[0] + g.p(3.0);
        let lc = l - g.p(82.0);
        let valide = g.champ(num("cherche", 0), [x, q[1] + g.p(2.0), lc, h], &mut self.cherche.texte, &mot("Chercher"), 60);
        let t = if n.is_empty() { mot("rien") } else { format!("{}/{}", self.cherche.rang.min(n.len() - 1) + 1, n.len()) };
        g.dans([x + lc + g.p(3.0), q[1] + g.p(2.0), g.p(30.0), h], &t, DOUX, false);
        let mut va = valide as i32;
        for (k, (d, s)) in [(&fe::ANNULER, -1), (&fe::REFAIRE, 1)].into_iter().enumerate() {
            if g.outil([x + lc + g.p(34.0) + k as f32 * g.p(14.0), q[1] + g.p(2.0), h, h], d, &mot(if s < 0 { "Le précédent" } else { "Le suivant" }), false) {
                va = s;
            }
        }
        if g.outil([q[0] + l - h - g.p(1.0), q[1] + g.p(2.0), h, h], &fe::CROIX, &mot("Fermer"), false) {
            self.cherche.ouverte = false;
            g.mem.focus = 0;
        }
        if va != 0 && !n.is_empty() {
            self.cherche.rang = (self.cherche.rang as i32 + va).rem_euclid(n.len() as i32) as usize;
            let (a, b) = n[self.cherche.rang];
            if let Some(t) = self.texte() {
                (t.ancre, t.ici) = (Some(a), b);
                t.haut = a.0.saturating_sub(8);
            }
        }
        let y = q[1] + h + g.p(4.0);
        g.champ(num("cherche", 1), [x, y, lc, h], &mut self.cherche.par, &mot("Remplacer par"), 60);
        let t = mot("Tout remplacer");
        if g.bouton([x + lc + g.p(3.0), y, l - lc - g.p(8.0), h], &t, if n.is_empty() { Genre::Eteint } else { Genre::Simple }) {
            let par = self.cherche.par.clone();
            self.change(false, |t| {
                for (a, b) in n.iter().rev() {
                    (t.ancre, t.ici) = (Some(*a), *b);
                    t.ecrire(&par);
                }
            });
        }
    }

    fn en_bas(&mut self, g: &mut Gui, r: Rect) {
        g.plein(r, PANNEAU);
        g.plein([r[0], r[1], r[2], g.k * 0.5], BORD);
        let h = g.p(fe::LIGNE);
        let fautes = self.projets.iter().filter(|p| p.fait.is_err()).count();
        let noms = [format!("{} ({fautes})", mot("Problèmes")), mot("Gravure")];
        g.onglets([r[0], r[1], r[2], h], &noms, &mut self.bas);
        let zone = [r[0] + g.p(5.0), r[1] + h + g.p(3.0), r[2] - g.p(8.0), r[3] - h - g.p(4.0)];
        let hl = g.p(11.0);
        if self.bas == 0 {
            let l: Vec<(usize, Option<(usize, usize)>, String)> = self.projets.iter().filter_map(|p| p.fait.as_ref().err().map(|e| (p.id, p.faute(), format!("{}  —  {}", p.nom, redite(e))))).collect();
            if l.is_empty() {
                g.dans([zone[0], zone[1], zone[2], hl], &mot("Aucun problème : tout se grave."), VERT, false);
            }
            for (i, (id, f, t)) in l.into_iter().enumerate() {
                let q = [zone[0], zone[1] + i as f32 * hl, zone[2], hl];
                if q[1] + hl > zone[1] + zone[3] {
                    break;
                }
                if g.sur(q) {
                    g.plein(q, SURVOL);
                }
                g.dessin(q[0], q[1] + g.k, &fe::CROIX, ROUGE);
                g.dans([q[0] + g.p(12.0), q[1], q[2] - g.p(12.0), hl], &t, TEXTE, false);
                if g.clic(q) {
                    if let Some((k, l)) = f {
                        self.montrer(id, k);
                        self.aller(l);
                    }
                }
            }
            return;
        }
        let Some((p, _)) = self.projet() else { return };
        let l = p.rapport();
        // Deux colonnes : tout se lit d'un coup.
        let demi = zone[2] / 2.0;
        let par = (zone[3] / hl).max(1.0) as usize;
        if l.is_empty() {
            g.dans([zone[0], zone[1], zone[2], hl], &mot("Corrige d'abord la faute."), ORANGE, false);
        }
        for (i, t) in l.iter().enumerate().take(2 * par) {
            g.dans([zone[0] + demi * (i / par) as f32, zone[1] + (i % par) as f32 * hl, demi - g.p(4.0), hl], &crate::redire(t.clone()), TEXTE, false);
        }
    }

    /// La palette : on ecrit trois lettres, on valide.
    fn palette(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let Some((mut t, mut rang)) = self.palette.take() else { return };
        let l = g.p(240.0).min(r[2]);
        let h = g.p(fe::LIGNE);
        let n = crate::batir::bureau_nu(&t);
        let trouves: Vec<&(u32, &str, &str)> = COMMANDES.iter().filter(|c| n.split(' ').all(|m| crate::batir::bureau_nu(&mot(c.1)).contains(m))).collect();
        let q = [(r[0] + (r[2] - l) / 2.0).floor(), r[1] + g.p(4.0), l, h + g.p(8.0) + trouves.len() as f32 * h];
        g.plein([q[0] - g.k * 2.0, q[1] + g.k * 2.0, q[2] + g.k * 4.0, q[3] + g.k * 2.0], [0.0, 0.0, 0.0, 0.4]);
        g.plein(q, PANNEAU);
        g.cadre(q, BLEU);
        let id = num("palette", 0);
        g.mem.focus = id;
        let valide = g.champ(id, [q[0] + g.p(4.0), q[1] + g.p(3.0), l - g.p(8.0), h], &mut t, &mot("Une commande"), 40);
        let dy = g.inp.pressed.iter().map(|k| match k { KeyCode::ArrowDown => 1, KeyCode::ArrowUp => -1, _ => 0 }).sum::<i32>();
        rang = (rang as i32 + dy).clamp(0, trouves.len().saturating_sub(1) as i32) as usize;
        let mut choisi = valide.then(|| trouves.get(rang).map(|c| c.0)).flatten();
        for (i, c) in trouves.iter().enumerate() {
            let z = [q[0] + g.k, q[1] + h + g.p(6.0) + i as f32 * h, l - 2.0 * g.k, h];
            if i == rang {
                g.plein(z, NUANCE);
            } else if g.sur(z) {
                g.plein(z, SURVOL);
            }
            g.dans([z[0] + g.p(5.0), z[1], z[2] * 0.7, h], &mot(c.1), TEXTE, false);
            let lt = g.large(c.2);
            g.txt(z[0] + z[2] - lt - g.p(5.0), z[1] + g.p(2.5), c.2, DOUX);
            if g.clic(z) {
                choisi = Some(c.0);
            }
        }
        let dehors = g.inp.lmb_click && !dedans(g.inp.mouse, q);
        if let Some(c) = choisi {
            g.mem.focus = 0;
            self.faire(c, b);
        } else if dehors || valide {
            g.mem.focus = 0;
        } else {
            self.palette = Some((t, rang));
        }
    }
}

fn gardees() -> Vec<(String, String)> {
    let Ok(d) = std::fs::read_dir(DOSSIER) else { return Vec::new() };
    let mut l: Vec<(String, String)> = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "puce") && p.metadata().is_ok_and(|m| m.len() < 1 << 20)).filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p.to_str()?.to_string()))).collect();
    l.sort();
    l
}

impl Appli for Code {
    fn titre(&self) -> String {
        self.projet().map_or_else(|| mot("Code"), |(p, _)| format!("{} — {}", p.nom, mot("Code")))
    }
    fn icone(&self) -> &'static Dessin {
        &fe::CODE
    }
    fn genre(&self) -> App {
        App::Code
    }
    fn en_code(&mut self) -> Option<&mut Code> {
        Some(self)
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        if let Some((m, gr, trait_, verre)) = b.a_ecrire.take() {
            self.cible = Some((m, trait_, verre));
            let nom = mots("Module {}", &[&format!("{}-{}-{}", m[0] + 1, m[1] + 1, m[2] + 1)]);
            self.ouvrir(&nom, gr, trait_, verre, Some(m));
        }
        for p in &mut self.projets {
            if p.attend >= 0.0 {
                p.attend += g.dt;
                if p.attend > 0.35 {
                    p.relire();
                }
            }
        }
        self.message.1 -= g.dt;
        let ht = g.p(fe::LIGNE);
        let l = |c: &[u32]| -> Vec<Ligne> { c.iter().map(|c| COMMANDES.iter().find(|x| x.0 == *c).map(|x| ligne(x.0, x.1).touche(x.2)).unwrap()).collect() };
        let fichier = || l(&[C_NEUF, C_GARDER, C_GRAVER, C_FERMER]);
        let edition = || l(&[C_ANNULER, C_REFAIRE, C_COUPER, C_COPIER, C_COLLER, C_TOUT, C_CHERCHER, C_COMMENTER, C_DOUBLER, C_MONTER, C_DESCENDRE]);
        let affichage = || l(&[C_PALETTE, C_COTE, C_BAS, C_PLAN, C_GRAND, C_PETIT]);
        let aller = || l(&[C_FAUTE, C_AIDE]);
        if let Some(c) = g.barre([r[0], r[1], r[2], ht], &[("Fichier", &fichier), ("Édition", &edition), ("Affichage", &affichage), ("Aide", &aller)]) {
            self.faire(c, b);
        }
        // Le bouton que l'on cherche : graver.
        let t = mot("Graver dans la pièce");
        let q = [r[0] + r[2] - g.large(&t) - g.p(14.0), r[1] + g.k, g.large(&t) + g.p(10.0), ht - 2.0 * g.k];
        let bon = self.projet().is_some_and(|(p, _)| p.fait.is_ok() && (p.module.is_some() || self.cible.is_some()));
        if g.bouton(q, &t, if bon { Genre::Fort } else { Genre::Simple }) {
            self.faire(C_GRAVER, b);
        }
        let statut = g.p(11.0);
        let corps = [r[0], r[1] + ht, r[2], r[3] - ht - statut];
        // La barre des activites.
        let la = g.p(17.0);
        g.plein([corps[0], corps[1], la, corps[3]], NUIT);
        for (k, (c, d, a)) in [(Cote::Explorateur, &fe::PAGE, "Explorateur"), (Cote::Recherche, &fe::LOUPE, "Rechercher"), (Cote::Modeles, &fe::LIVRE, "Modèles"), (Cote::Aide, &fe::AIDE, "Aide des langages")].into_iter().enumerate() {
            let q = [corps[0] + g.k, corps[1] + g.p(2.0) + k as f32 * g.p(17.0), la - 2.0 * g.k, g.p(15.0)];
            if g.outil(q, d, &mot(a), self.cote == Some(c)) {
                self.cote = if self.cote == Some(c) { None } else { Some(c) };
            }
        }
        let mut x = corps[0] + la;
        if let Some(c) = self.cote {
            let l = g.p(116.0).min(corps[2] * 0.4);
            self.cote(g, [x, corps[1], l, corps[3]], c, b);
            x += l;
        }
        let droite = corps[0] + corps[2] - x;
        let bas = if self.en_bas { g.p(62.0).min(corps[3] * 0.4) } else { 0.0 };
        // Les onglets.
        let tabs = [x, corps[1], droite, ht];
        g.plein(tabs, NUIT);
        let mut tx = x;
        let mut fermer = None;
        for (i, (id, k)) in self.onglets.clone().into_iter().enumerate() {
            let Some(p) = self.projets.iter().find(|p| p.id == id) else { continue };
            let nom = format!("{}{}", if k == 0 { p.nom.clone() } else { format!("{} · {}", p.nom, mot("programme")) }, if p.change[k] { " •" } else { "" });
            let q = [tx, tabs[1], g.large(&nom) + g.p(32.0), ht];
            if q[0] + q[2] > x + droite {
                break;
            }
            if i == self.ici {
                g.plein(q, FOND);
                g.plein([q[0], q[1], q[2], g.k], BLEU);
            }
            let c = if p.faute().is_some_and(|f| f.0 == k) { ROUGE } else if i == self.ici { TEXTE } else { DOUX };
            g.dessin(q[0] + g.p(4.0), q[1] + g.p(2.0), if k == 0 { &fe::CODE } else { &fe::PAGE }, if i == self.ici { JAUNE } else { PALE });
            g.dans([q[0] + g.p(16.0), q[1], q[2] - g.p(28.0), ht], &nom, c, false);
            let f = [q[0] + q[2] - g.p(12.0), q[1] + g.p(2.0), g.p(9.0), g.p(9.0)];
            if g.sur(q) || i == self.ici {
                if g.sur(f) {
                    g.plein(f, SURVOL);
                }
                g.dessin(f[0], f[1], &fe::CROIX, DOUX);
            }
            if g.clic(f) {
                fermer = Some(i);
            } else if g.clic(q) {
                self.ici = i;
                self.propose = None;
            }
            tx += q[2] + g.k;
        }
        if let Some(i) = fermer {
            self.fermer(i);
        }
        let page = [x, corps[1] + ht, droite, corps[3] - ht - bas];
        let couverte = self.cherche.ouverte && dedans(g.inp.mouse, [page[0] + page[2] - g.p(214.0), page[1], g.p(214.0), g.p(34.0)]) || self.palette.is_some();
        let souris = g.souris;
        g.souris &= !couverte;
        let rangs = self.page(g, page);
        g.souris = souris;
        if self.cherche.ouverte {
            self.barre_de_recherche(g, page);
        }
        if self.en_bas {
            self.en_bas(g, [x, corps[1] + corps[3] - bas, droite, bas]);
        }
        // La barre d'etat.
        let s = [r[0], r[1] + r[3] - statut, r[2], statut];
        let fautes = self.projets.iter().filter(|p| p.fait.is_err()).count();
        g.plein(s, if fautes > 0 { [0.42, 0.17, 0.15, 1.0] } else { [0.13, 0.33, 0.56, 1.0] });
        if let Some((p, k)) = self.projet() {
            let t = &p.textes[k];
            let langue = if k == 0 { mot("Circuit") } else if p.textes[1].dit().trim_start().starts_with("plume") { "Plume".into() } else { mot("Assembleur") };
            let d = format!("{}   {}   {}", mots("Ligne {}, colonne {}", &[&(t.ici.0 + 1).to_string(), &(t.ici.1 + 1).to_string()]), langue, crate::scene::longueur(p.procede.trait_));
            let ld = g.large(&d);
            let gauche = if self.message.1 > 0.0 { self.message.0.clone() } else if fautes > 0 { mots("{} problèmes", &[&fautes.to_string()]) } else { mot("Aucun problème : tout se grave.") };
            g.dans([s[0] + g.p(5.0), s[1], s[2] - ld - g.p(16.0), statut], &gauche, TEXTE, false);
            g.txt(s[0] + s[2] - ld - g.p(5.0), s[1] + g.p(1.5), &d, TEXTE);
        }
        if self.palette.is_some() {
            self.palette(g, page, b);
        }
        self.clavier(g, rangs, b);
    }
}
