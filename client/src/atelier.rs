//! L'atelier de montage (ServerMsg::Atelier) : on y dessine une piece case par case, dans de vraies matieres, on lit ce que
//! le noyau en calcule, on l'essaie au banc, on la fabrique. Rien ici ne dit a quoi une piece sert : le banc fait passer du
//! courant et montre ce qui arrive (docs/plan-science/01-noyau.md).
//! - la piece en relief (a gauche) se tourne a la souris ; la couche (au milieu) se peint du clic gauche, se gomme du droit,
//!   se pipette du milieu ; la molette change de couche, ou fait defiler la liste ;
//! - « Garder » range le plan dans le dossier `plans/`, un fichier par plan, qu'on peut donner a un ami ; ouvrir l'atelier
//!   une piece a la main reprend son plan.
use crate::editeur::{self, Editeur};
use crate::pieces::{self, Vue};
use crate::ui::{Ui, INK};
use crate::Input;
use glam::{Mat3, Vec3};
use shared::science::machine::{Bloc, Calme, Machine, Role};
use shared::science::{self as sc, analyse::Ou, geometrie, matieres, plan::*, Analyse, Plan};
use shared::usa::dits::dit;
use std::sync::Arc;
use winit::keyboard::KeyCode;

/// Le dossier des plans gardes.
pub const DOSSIER: &str = "plans";
const EXTENSION: &str = "plan";
const L: f32 = 408.0;
const HAUT: f32 = 232.0;
/// Les diametres et les epaisseurs que l'on choisit (micrometres).
const MESURES: [u16; 17] = [20, 50, 100, 200, 300, 500, 800, 1000, 1500, 2000, 3000, 5000, 8000, 10000, 20000, 40000, 62500];
/// Celles d'un film, en nanometres : de l'oxyde d'une grille a la base d'un transistor.
const FILMS: [u16; 14] = [10, 20, 50, 100, 200, 300, 500, 800, 1000, 2000, 5000, 10000, 20000, 50000];
const TENSIONS: [f64; 9] = [0.0, 1.5, 4.5, 12.0, 24.0, 48.0, 120.0, 240.0, 1000.0];
pub const FACES: [&str; 6] = ["Est", "Ouest", "Haut", "Bas", "Sud", "Nord"];
/// Les traits qu'on grave (nm), et l'epaisseur du cuivre d'une carte (um).
const TRAITS: [u16; 11] = [1000, 1500, 2000, 3000, 4000, 5000, 6000, 8000, 10_000, 20_000, 40_000];
const CUIVRES: [u16; 4] = [18, 35, 70, 105];
const RANGS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outil {
    Pinceau,
    Rectangle,
    Remplir,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    Vue(u8),
    Couche(i8),
    Epaisseur(i8),
    Outil(Outil),
    Miroir,
    Annuler,
    Retablir,
    Matieres,
    Plans,
    Rang(usize),
    Forme(usize),
    Mesure(i8),
    Axe,
    Circuit,
    Liaison(usize),
    Tension,
    Bornes,
    Essayer,
    Fabriquer(u8),
    Garder,
    Neuf,
    Fermer,
    Nom,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    Stay,
    Close,
    Fabriquer(Vec<u8>, u8),
}

type Rect = [f32; 4];

fn inside(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}

/// Ce que le banc a vu.
#[derive(Clone, Debug, Default)]
pub struct Banc {
    pub volts: f64,
    pub courant: f64,
    pub chaud: f64,
    pub lumens: f64,
    /// La temperature de chaque morceau (K), 0 s'il a cede ; les matieres qui ont cede.
    pub chaleurs: Vec<u16>,
    pub cedes: Vec<&'static str>,
}

/// Met la piece au banc : une source de `volts` entre ses faces `a` (le plus) et `b`, `secondes` durant, dans l'air calme.
pub fn banc(a: &Arc<Analyse>, volts: f64, bornes: (usize, usize), secondes: f64) -> Banc {
    let mut m = Machine::default();
    let c = [0, 8, 0];
    m.poser(c, a.clone(), 0);
    let f = |k: usize, n: i32| geometrie::ajoute(c, geometrie::FACES[k].map(|v| v * n));
    let source = f(bornes.0, 1);
    m.blocs.insert(source, Bloc::neuf(Role::Source { plus: bornes.0 ^ 1, tension: volts, resistance: 0.01 }));
    m.blocs.insert(f(bornes.1, 1), Bloc::neuf(Role::Masse));
    // Le retour, par une barre de metal a deux cases de la piece : le plus court chemin de la coquille.
    let (de, a_) = (f(bornes.0, 2), f(bornes.1, 2));
    let mut avant = std::collections::HashMap::from([(de, de)]);
    let mut file = std::collections::VecDeque::from([de]);
    while let Some(p) = file.pop_front() {
        for d in geometrie::FACES {
            let q = geometrie::ajoute(p, d);
            if (0..3).map(|k| (q[k] - c[k]).abs()).max() == Some(2) && !avant.contains_key(&q) {
                avant.insert(q, p);
                file.push_back(q);
            }
        }
    }
    let mut p = a_;
    loop {
        m.blocs.insert(p, Bloc::neuf(Role::Masse));
        if p == de {
            break;
        }
        p = avant[&p];
    }
    let mut r = Banc { volts, ..Default::default() };
    for _ in 0..(secondes / 0.05) as usize {
        m.avancer(0.05, &Calme);
        r.courant = r.courant.max(m.blocs[&source].courant.abs());
        r.lumens = r.lumens.max(m.pieces[&c].lumens());
        r.chaud = r.chaud.max(m.pieces[&c].plus_chaud());
        m.evenements.clear();
    }
    let x = &m.pieces[&c];
    // Le courant que l'on retient est celui de la fin, s'il en passe encore.
    if m.blocs[&source].courant.abs() > 1e-9 && x.casse.iter().all(|c| !c) {
        r.courant = m.blocs[&source].courant.abs();
        r.lumens = x.lumens();
        r.chaud = x.plus_chaud();
    }
    r.chaleurs = x.temperature.iter().zip(&x.casse).map(|(t, c)| if *c { 0 } else { t.clamp(1.0, 60000.0) as u16 }).collect();
    r.cedes = x.casse.iter().zip(&a.morceaux).filter(|c| *c.0).map(|(_, m)| m.corps.m().nom).collect();
    r.cedes.sort_unstable();
    r.cedes.dedup();
    r
}

pub struct Screen {
    pub pos: [i32; 3],
    pub plan: Plan,
    vue: Vue,
    analyse: Option<Arc<Analyse>>,
    avis: Vec<String>,
    /// Ce qu'elle fait posee sur l'eau.
    flotte: Option<sc::flotte::Flottaison>,
    pub corps: Corps,
    /// L'axe que regarde la couche (0 : est, 1 : haut, 2 : sud), sa place, et combien de couches on peint d'un coup.
    pub axe: usize,
    pub couche: usize,
    pub epaisseur: usize,
    pub outil: Outil,
    pub miroir: bool,
    depart: Option<([usize; 2], bool)>,
    trait_: bool,
    passe: Vec<Plan>,
    futur: Vec<Plan>,
    lacet: f32,
    tangage: f32,
    glisse: Option<(f32, f32)>,
    ecrit: bool,
    plans: Option<Vec<Plan>>,
    defile: usize,
    /// Ce qu'on vient de taper pour trouver un plan, et quand.
    cherche: (String, std::time::Instant),
    volts: usize,
    bornes: usize,
    pub essai: Option<Banc>,
    message: String,
    /// Le circuit de sa puce, quand on l'ecrit.
    pub circuit: Option<Box<Editeur>>,
}

/// Les plans gardes dans le dossier du jeu.
fn gardes() -> Vec<Plan> {
    let Ok(d) = std::fs::read_dir(DOSSIER) else { return Vec::new() };
    let mut l: Vec<Plan> = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == EXTENSION)).filter(|p| p.metadata().is_ok_and(|m| m.len() < 512 << 10)).filter_map(|p| Plan::lire(&std::fs::read(p).ok()?)).collect();
    l.sort_by(|a, b| a.nom.cmp(&b.nom));
    l
}

/// Le fichier d'un plan : son nom, sans rien qu'un systeme de fichiers refuse, et le debut de sa cle.
fn fichier(p: &Plan) -> String {
    let nom: String = p.nom.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    format!("{DOSSIER}/{}-{:08x}.{EXTENSION}", nom.trim_matches('-'), p.cle() >> 32)
}

impl Screen {
    pub fn open(pos: [i32; 3], plan: Option<Plan>) -> Screen {
        let corps = plan.as_ref().and_then(|p| p.corps.first().copied()).unwrap_or(Corps::massif(matieres::rang("cuivre").unwrap_or(2)));
        let mut s = Screen {
            pos,
            plan: Plan::default(),
            vue: Vue::neuve(Plan::default()),
            analyse: None,
            avis: Vec::new(),
            flotte: None,
            corps,
            axe: 1,
            couche: 8,
            epaisseur: 1,
            outil: Outil::Pinceau,
            miroir: false,
            depart: None,
            trait_: false,
            passe: Vec::new(),
            futur: Vec::new(),
            lacet: 0.7,
            tangage: 0.5,
            glisse: None,
            ecrit: false,
            plans: None,
            defile: 0,
            cherche: (String::new(), std::time::Instant::now()),
            volts: 3,
            bornes: 0,
            essai: None,
            message: String::new(),
            circuit: None,
        };
        s.charger(plan.unwrap_or_default());
        s
    }

    fn charger(&mut self, p: Plan) {
        self.plan = p;
        self.change();
    }

    /// Le plan a change : sa forme et ses avis se refont.
    fn change(&mut self) {
        self.vue = Vue::neuve(self.plan.clone());
        self.essai = None;
        match Analyse::de(&self.plan) {
            Ok(a) => {
                self.avis = a.avis.clone();
                self.flotte = sc::flotte::flottaison(&[([0; 3], &a, 0)], 998.0);
                self.analyse = Some(Arc::new(a));
            }
            Err(e) => {
                self.avis = vec![e];
                (self.analyse, self.flotte) = (None, None);
            }
        }
    }

    fn retenir(&mut self) {
        self.passe.push(self.plan.clone());
        if self.passe.len() > 64 {
            self.passe.remove(0);
        }
        self.futur.clear();
    }

    /// Les paires de faces ou le courant peut entrer et sortir.
    pub fn bornes(&self) -> Vec<(usize, usize)> {
        let Some(a) = &self.analyse else { return Vec::new() };
        let f: Vec<usize> = (0..6).filter(|f| a.prises.iter().any(|p| p.ou == Ou::Face(*f as u8) && a.morceaux[p.morceau].conduit())).collect();
        f.iter().flat_map(|a| f.iter().filter(move |b| *b > a).map(move |b| (*a, *b))).collect()
    }

    /// La case du plan sous la colonne `u` et la ligne `v` de la couche, `n` couches plus loin.
    fn case(&self, u: usize, v: usize, n: usize) -> Option<usize> {
        (self.couche + n < 16).then(|| self.a_la_couche(u, v, self.couche + n))
    }
    fn a_la_couche(&self, u: usize, v: usize, k: usize) -> usize {
        rang(match self.axe {
            0 => [k, 15 - v, 15 - u],
            1 => [u, k, v],
            _ => [u, 15 - v, k],
        })
    }

    fn peindre(&mut self, [a, b]: [[usize; 2]; 2], gomme: bool) {
        let num = if gomme { 0 } else {
            match self.plan.numero(self.corps) {
                Some(n) => n,
                None => {
                    self.message = dit("Ce plan a trop de matières différentes.", &[]);
                    return;
                }
            }
        };
        for v in a[1].min(b[1])..=a[1].max(b[1]) {
            for u in a[0].min(b[0])..=a[0].max(b[0]) {
                let lieux = if self.miroir { vec![(u, v), (15 - u, v), (u, 15 - v), (15 - u, 15 - v)] } else { vec![(u, v)] };
                for (u, v) in lieux {
                    for n in 0..self.epaisseur {
                        if let Some(i) = self.case(u, v, n) {
                            self.plan.cases[i] = num;
                        }
                    }
                }
            }
        }
    }

    /// Remplit la tache de la couche ou l'on a clique.
    fn remplir(&mut self, u: usize, v: usize, gomme: bool) {
        let Some(i) = self.case(u, v, 0) else { return };
        let avant = self.plan.cases[i];
        let mut vus = vec![(u, v)];
        let mut k = 0;
        while k < vus.len() {
            let (x, y) = vus[k];
            for (a, b) in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
                if a < 16 && b < 16 && !vus.contains(&(a, b)) && self.case(a, b, 0).is_some_and(|i| self.plan.cases[i] == avant) {
                    vus.push((a, b));
                }
            }
            k += 1;
        }
        for (a, b) in vus {
            self.peindre([[a, b], [a, b]], gomme);
        }
    }

    /// Le circuit est ecrit : il entre dans le plan.
    fn ecrire(&mut self, s: editeur::Suite) {
        let editeur::Suite::Finir(g) = s else { return };
        self.circuit = None;
        if self.plan.gravure.as_ref() != Some(&g) {
            self.retenir();
            self.plan.gravure = Some(g);
            self.change();
        }
    }

    pub fn keys(&mut self, inp: &Input) -> Outcome {
        if let Some(e) = &mut self.circuit {
            let s = e.clavier(inp);
            self.ecrire(s);
            return Outcome::Stay;
        }
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return Outcome::Close,
                KeyCode::Enter | KeyCode::NumpadEnter => self.ecrit = false,
                _ if self.ecrit || self.plans.is_some() && !matches!(k, KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::PageUp | KeyCode::PageDown) => {}
                KeyCode::ArrowUp | KeyCode::PageUp => self.couche = (self.couche + 1).min(15),
                KeyCode::ArrowDown | KeyCode::PageDown => self.couche = self.couche.saturating_sub(1),
                KeyCode::KeyZ => self.faire(Btn::Annuler),
                KeyCode::KeyY => self.faire(Btn::Retablir),
                _ => {}
            }
        }
        if self.ecrit {
            for _ in 0..inp.backspace {
                self.plan.nom.pop();
            }
            for c in inp.text.chars().filter(|c| !c.is_control()) {
                if self.plan.nom.chars().count() < NOM_MAX {
                    self.plan.nom.push(c);
                }
            }
        } else if self.plans.is_some() {
            self.chercher(&inp.text);
        }
        Outcome::Stay
    }

    /// Quelques lettres au clavier, et la liste des plans va au premier qui commence ainsi, ou qui les contient.
    fn chercher(&mut self, lettres: &str) {
        let nu = shared::science::informatique::masque::nu;
        let neuves: String = lettres.chars().filter(|c| !c.is_control()).collect();
        let Some(l) = self.plans.as_ref().filter(|_| !neuves.is_empty()) else { return };
        if self.cherche.1.elapsed().as_secs_f32() > 1.2 {
            self.cherche.0.clear();
        }
        self.cherche = (self.cherche.0.clone() + &nu(&neuves), std::time::Instant::now());
        let noms: Vec<String> = l.iter().map(|p| nu(&crate::redire(dit(&p.nom, &[])))).collect();
        let t = &self.cherche.0;
        if let Some(k) = noms.iter().position(|n| n.starts_with(t)).or_else(|| noms.iter().position(|n| n.contains(t))) {
            self.defile = k.min(noms.len().saturating_sub(RANGS));
        }
    }

    fn echelle(w: f32, h: f32, s: f32) -> f32 {
        let k = s.min((w / L).min(h / HAUT)).max(0.5);
        // Les lettres se dessinent a une taille entiere : les boutons aussi.
        if k >= 1.0 { k.floor() } else { k }
    }

    fn coin(w: f32, h: f32, s: f32) -> (f32, f32) {
        (((w - L * s) / 2.0).max(0.0).floor(), ((h - HAUT * s) / 2.0).max(0.0).floor())
    }

    fn grille(w: f32, h: f32, s: f32) -> Rect {
        let (x, y) = Self::coin(w, h, s);
        [x + 148.0 * s, y + 28.0 * s, 128.0 * s, 128.0 * s]
    }
    fn relief(w: f32, h: f32, s: f32) -> Rect {
        let (x, y) = Self::coin(w, h, s);
        [x, y + 16.0 * s, 140.0 * s, 118.0 * s]
    }

    /// Combien de lignes a la liste de droite.
    fn lignes(&self) -> usize {
        self.plans.as_ref().map_or(matieres::MATIERES.len() - 1, |l| l.len())
    }

    pub fn boutons(&self, w: f32, h: f32, s: f32) -> Vec<(Btn, Rect)> {
        let (x0, y0) = Self::coin(w, h, s);
        let r = |x: f32, y: f32, l: f32, h: f32| [x0 + x * s, y0 + y * s, l * s, h * s];
        let mut v = vec![(Btn::Nom, r(112.0, 0.0, 164.0, 12.0))];
        for k in 0..3 {
            v.push((Btn::Vue(k), r(148.0 + 43.0 * k as f32, 16.0, 42.0, 10.0)));
        }
        for (k, b) in [Btn::Couche(-1), Btn::Couche(1)].into_iter().enumerate() {
            v.push((b, r(148.0 + 52.0 * k as f32, 159.0, 10.0, 10.0)));
        }
        for (k, b) in [Btn::Epaisseur(-1), Btn::Epaisseur(1)].into_iter().enumerate() {
            v.push((b, r(214.0 + 52.0 * k as f32, 159.0, 10.0, 10.0)));
        }
        for (k, o) in [Outil::Pinceau, Outil::Rectangle, Outil::Remplir].into_iter().enumerate() {
            v.push((Btn::Outil(o), r(148.0 + 43.0 * k as f32, 171.0, 42.0, 10.0)));
        }
        for (k, b) in [Btn::Miroir, Btn::Annuler, Btn::Retablir].into_iter().enumerate() {
            v.push((b, r(148.0 + 43.0 * k as f32, 183.0, 42.0, 10.0)));
        }
        for k in 0..6 {
            v.push((Btn::Liaison(k), r(148.0 + 64.5 * (k % 2) as f32, 197.0 + 11.5 * (k / 2) as f32, 63.5, 10.0)));
        }
        v.push((Btn::Matieres, r(284.0, 16.0, 61.0, 10.0)));
        v.push((Btn::Plans, r(347.0, 16.0, 61.0, 10.0)));
        for k in 0..RANGS.min(self.lignes()) {
            v.push((Btn::Rang(k), r(284.0, 28.0 + 10.0 * k as f32, 124.0, 10.0)));
        }
        for k in 0..FORMES.len() {
            let (c, l) = (k % 3, k / 3);
            v.push((Btn::Forme(k), r(284.0 + 41.5 * c as f32, 109.0 + 11.2 * l as f32, 40.5, 10.0)));
        }
        v.push((Btn::Circuit, r(325.5, 142.6, 82.0, 10.0)));
        if self.corps.forme != Forme::Massif && self.corps.forme != Forme::Aimant {
            v.push((Btn::Mesure(-1), r(284.0, 154.0, 10.0, 10.0)));
            v.push((Btn::Mesure(1), r(336.0, 154.0, 10.0, 10.0)));
        }
        if matches!(self.corps.forme, Forme::Bobine | Forme::Aimant | Forme::Coulisse | Forme::Perce) {
            v.push((Btn::Axe, r(350.0, 154.0, 58.0, 10.0)));
        }
        v.push((Btn::Tension, r(0.0, 183.0, 34.5, 10.0)));
        v.push((Btn::Bornes, r(35.5, 183.0, 62.5, 10.0)));
        v.push((Btn::Essayer, r(99.0, 183.0, 41.0, 10.0)));
        for (k, b) in [Btn::Fabriquer(1), Btn::Fabriquer(8), Btn::Garder, Btn::Neuf].into_iter().enumerate() {
            v.push((b, r(284.0 + 62.5 * (k % 2) as f32, 193.0 + 13.0 * (k / 2) as f32, 61.5, 12.0)));
        }
        v.push((Btn::Fermer, r(284.0, 219.0, 124.0, 12.0)));
        v
    }

    fn faire(&mut self, b: Btn) {
        let pas = |v: usize, d: i8, min: usize, max: usize| (v as i32 + d as i32).clamp(min as i32, max as i32) as usize;
        match b {
            Btn::Vue(k) => self.axe = [1, 2, 0][k as usize],
            Btn::Couche(d) => self.couche = pas(self.couche, d, 0, 15),
            Btn::Epaisseur(d) => self.epaisseur = pas(self.epaisseur, d, 1, 16),
            Btn::Outil(o) => self.outil = o,
            Btn::Miroir => self.miroir = !self.miroir,
            Btn::Annuler => {
                if let Some(p) = self.passe.pop() {
                    self.futur.push(std::mem::replace(&mut self.plan, p));
                    self.change();
                }
            }
            Btn::Retablir => {
                if let Some(p) = self.futur.pop() {
                    self.passe.push(std::mem::replace(&mut self.plan, p));
                    self.change();
                }
            }
            Btn::Matieres => (self.plans, self.defile) = (None, 0),
            Btn::Plans => {
                let mut l = gardes();
                l.extend(sc::modeles().iter().map(|m| m.1.clone()));
                (self.plans, self.defile) = (Some(l), 0);
                self.message = dit("Tapez un nom : la liste y va.", &[]);
            }
            Btn::Rang(k) => {
                let k = k + self.defile;
                if let Some(p) = self.plans.as_ref().map(|l| l.get(k).cloned()) {
                    if let Some(p) = p {
                        self.retenir();
                        self.charger(p);
                    }
                } else if k + 1 < matieres::MATIERES.len() {
                    self.corps.matiere = k as u8 + 1;
                }
            }
            Btn::Forme(k) => {
                self.corps.forme = FORMES[k].0;
                self.corps.mesure = match self.corps.forme {
                    Forme::Fil | Forme::Feuille => 1000,
                    Forme::Bobine => 500,
                    // Le jeu d'un piston bien ajuste ; un trou d'un centimetre.
                    Forme::Coulisse => 50,
                    Forme::Perce => 10_000,
                    Forme::Film => 1000,
                    Forme::Grave => 4000,
                    Forme::Imprime => 35,
                    _ => 0,
                };
                self.corps.axe = if matches!(self.corps.forme, Forme::Coulisse | Forme::Perce) { 2 } else { 0 };
                // On ne grave que du silicium ou du verre, on n'imprime que sur un isolant : la matiere suit.
                let m = self.corps.m();
                let autre = match self.corps.forme {
                    Forme::Grave if m.mot != "verre" && !m.mot.starts_with("silicium") => "silicium_p_leger",
                    Forme::Imprime if m.conduit() => "porcelaine",
                    _ => "",
                };
                if let Some(k) = matieres::rang(autre) {
                    self.corps.matiere = k;
                }
            }
            Btn::Mesure(d) => {
                let l: &[u16] = match self.corps.forme { Forme::Film => &FILMS, Forme::Grave => &TRAITS, Forme::Imprime => &CUIVRES, _ => &MESURES };
                let k = l.iter().position(|m| *m >= self.corps.mesure).unwrap_or(0);
                self.corps.mesure = l[pas(k, d, 0, l.len() - 1)];
            }
            Btn::Axe => self.corps.axe = (self.corps.axe + if self.corps.forme == Forme::Aimant { 1 } else { 2 }) % 6,
            Btn::Circuit => {
                // La plaquette dessinee, ou celle que l'on tient.
                let grave = self.plan.corps.iter().enumerate().find(|c| c.1.forme == Forme::Grave);
                let c = grave.map(|c| *c.1).or(Some(self.corps).filter(|c| c.forme == Forme::Grave)).unwrap_or(Corps { mesure: 4000, ..Corps::massif(matieres::rang("silicium_p_leger").unwrap_or(2)) });
                let cases = grave.map_or(1, |g| self.plan.cases.iter().filter(|c| **c as usize == g.0 + 1).count()).max(1);
                let p = sc::informatique::procede::Procede { trait_: c.mesure as f64 * 1e-9, verre: c.m().mot == "verre" };
                self.circuit = Some(Box::new(Editeur::neuf(self.plan.gravure.clone(), p, cases as f64 / 256.0)));
            }
            Btn::Liaison(f) => {
                self.retenir();
                let k = LIAISONS.iter().position(|l| l.0 == self.plan.liaisons[f]).unwrap_or(0);
                self.plan.liaisons[f] = LIAISONS[(k + 1) % LIAISONS.len()].0;
                self.change();
            }
            Btn::Tension => (self.volts, self.essai) = ((self.volts + 1) % TENSIONS.len(), None),
            Btn::Bornes => (self.bornes, self.essai) = ((self.bornes + 1) % self.bornes().len().max(1), None),
            Btn::Essayer => {
                let l = self.bornes();
                self.essai = match (&self.analyse, l.get(self.bornes % l.len().max(1))) {
                    (Some(a), Some(b)) => Some(banc(a, TENSIONS[self.volts], *b, 6.0)),
                    _ => {
                        self.message = dit("Il faut du métal sur deux faces au moins pour l'essayer.", &[]);
                        None
                    }
                };
            }
            Btn::Garder => {
                if self.plan.vide() {
                    self.message = dit("La pièce est vide.", &[]);
                } else if self.plan.nom.trim().is_empty() {
                    self.message = dit("Donne d'abord un nom à ce plan.", &[]);
                } else {
                    let mut p = self.plan.clone();
                    p.ranger();
                    let f = fichier(&p);
                    self.message = match crate::plat::store(&f, &p.ecrire()) {
                        Ok(()) => dit("Plan gardé : {}", &[&f]),
                        Err(e) => dit("Le plan ne s'écrit pas : {}", &[&e]),
                    };
                }
            }
            Btn::Neuf => {
                self.retenir();
                self.charger(Plan::default());
            }
            Btn::Nom => self.ecrit = true,
            Btn::Fabriquer(_) | Btn::Fermer => {}
        }
    }

    /// La souris, a chaque image.
    pub fn souris(&mut self, inp: &Input, w: f32, h: f32, s: f32) -> Outcome {
        let s = Self::echelle(w, h, s);
        if let Some(e) = &mut self.circuit {
            let x = e.souris(inp, editeur::Cadre::dans(w, h, s), s);
            self.ecrire(x);
            return Outcome::Stay;
        }
        let m = inp.mouse;
        let (g, d3) = (Self::grille(w, h, s), Self::relief(w, h, s));
        let en_case = |m: (f32, f32)| [((m.0 - g[0]) / (8.0 * s)).clamp(0.0, 15.0) as usize, ((m.1 - g[1]) / (8.0 * s)).clamp(0.0, 15.0) as usize];
        if inp.scroll != 0.0 {
            let d = if inp.scroll > 0.0 { 1 } else { -1 };
            if m.0 > g[0] + g[2] {
                self.defile = (self.defile as i32 - d * 3).clamp(0, self.lignes().saturating_sub(RANGS) as i32) as usize;
            } else {
                self.couche = (self.couche as i32 + d).clamp(0, 15) as usize;
            }
        }
        if inp.lmb_click || inp.rmb_click {
            self.message.clear();
            self.ecrit = false;
            if inside(m, g) {
                let gomme = inp.rmb_click;
                let c = en_case(m);
                self.retenir();
                match self.outil {
                    Outil::Remplir => {
                        self.remplir(c[0], c[1], gomme);
                        self.change();
                    }
                    Outil::Rectangle => self.depart = Some((c, gomme)),
                    Outil::Pinceau => {
                        self.trait_ = true;
                        self.depart = Some((c, gomme));
                    }
                }
            } else if inside(m, d3) {
                self.glisse = Some(m);
            } else if inp.lmb_click {
                match self.boutons(w, h, s).into_iter().find(|b| inside(m, b.1)).map(|b| b.0) {
                    Some(Btn::Fermer) => return Outcome::Close,
                    Some(Btn::Fabriquer(n)) if self.plan.vide() || n == 0 => self.message = dit("La pièce est vide.", &[]),
                    Some(Btn::Fabriquer(n)) => {
                        let mut p = self.plan.clone();
                        if p.nom.trim().is_empty() {
                            p.nom = "Pièce".into();
                        }
                        p.ranger();
                        pieces::apprendre(p.clone());
                        return Outcome::Fabriquer(p.ecrire(), n);
                    }
                    Some(b) => self.faire(b),
                    None => {}
                }
            }
        }
        if inp.mmb_click && inside(m, g) {
            let c = en_case(m);
            if let Some(x) = self.case(c[0], c[1], 0).and_then(|i| self.plan.corps_de(i)) {
                self.corps = *x;
            }
        }
        let tient = inp.lmb || inp.rmb;
        if let Some((a, gomme)) = self.depart {
            let c = en_case(m);
            if self.trait_ && tient {
                // Le pinceau suit la souris, sans trou quand elle va vite.
                let n = a[0].abs_diff(c[0]).max(a[1].abs_diff(c[1])).max(1);
                for k in 0..=n {
                    let q = [0, 1].map(|z| (a[z] as f32 + (c[z] as f32 - a[z] as f32) * k as f32 / n as f32).round() as usize);
                    self.peindre([q, q], gomme);
                }
                self.depart = Some((c, gomme));
            }
            if !tient {
                if !self.trait_ {
                    self.peindre([a, c], gomme);
                }
                (self.depart, self.trait_) = (None, false);
                self.change();
            }
        }
        if let Some(a) = self.glisse {
            self.lacet += (m.0 - a.0) * 0.01;
            self.tangage = (self.tangage + (m.1 - a.1) * 0.01).clamp(-1.4, 1.4);
            self.glisse = tient.then_some(m);
        }
        Outcome::Stay
    }

    /// La piece en relief, les cases du fond d'abord : sur une grille, chacune couvre celles de derriere.
    fn dessiner(&self, ui: &mut Ui, r: Rect) {
        let m = Mat3::from_rotation_x(self.tangage) * Mat3::from_rotation_y(self.lacet);
        let k = r[3] * 0.58;
        let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let ecran = |p: Vec3| {
            let q = m * (p - 0.5);
            [cx + q.x * k, cy - q.y * k]
        };
        // Vers l'oeil, dans le repere de la piece.
        let oeil = m.transpose() * Vec3::Z;
        let sens = [oeil.x, oeil.y, oeil.z].map(|v| v < 0.0);
        let ordre = |k: usize, a: usize| if sens[a] { 15 - k } else { k };
        let blanc = [Ui::white(); 4];
        // Le bloc : ses douze aretes ; celles de derriere d'abord.
        let aretes = |ui: &mut Ui, devant: bool| {
            for a in 0..3 {
                for z in 0..4 {
                    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
                    let mut p = [0.0f32; 3];
                    (p[b], p[c]) = ((z & 1) as f32, (z >> 1) as f32);
                    let proche = (p[b] > 0.5) != sens[b] && (p[c] > 0.5) != sens[c];
                    if proche != devant {
                        continue;
                    }
                    let mut q = p;
                    q[a] = 1.0;
                    let (p, q) = (ecran(Vec3::from(p)), ecran(Vec3::from(q)));
                    let d = [q[0] - p[0], q[1] - p[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
                    let e = [-d[1] / l * 0.6, d[0] / l * 0.6];
                    ui.quad4([[p[0] - e[0], p[1] - e[1]], [q[0] - e[0], q[1] - e[1]], [q[0] + e[0], q[1] + e[1]], [p[0] + e[0], p[1] + e[1]]], blanc, [[0.5, 0.55, 0.65, 0.5]; 4]);
                }
            }
        };
        aretes(ui, false);
        let chaud = self.essai.as_ref().map_or(&[][..], |e| &e.chaleurs);
        for y in 0..16 {
            for z in 0..16 {
                for x in 0..16 {
                    let p = [ordre(x, 0), ordre(y, 1), ordre(z, 2)];
                    let i = rang(p);
                    let Some(c) = self.plan.corps_de(i).filter(|c| !pieces::invisible(c)) else { continue };
                    let t = self.analyse.as_ref().and_then(|a| a.cases.get(i)?.checked_sub(1)).and_then(|k| chaud.get(k as usize)).copied().unwrap_or(293);
                    if t == 0 {
                        continue;
                    }
                    let base = Vec3::from(p.map(|v| v as f32)) / 16.0;
                    let r = if c.forme == Forme::Fil { 0.006 } else { 0.0 };
                    for f in 0..6 {
                        let n = Vec3::from(crate::mesh::FACES[f].0.map(|v| v as f32));
                        if n.dot(oeil) <= 0.0 || voisine(i, f).and_then(|q| self.plan.corps_de(q)).is_some_and(|q| !q.m().transparente || q.matiere == c.matiere) && c.forme != Forme::Fil {
                            continue;
                        }
                        let coins = crate::mesh::FACES[f].1.map(|q| ecran(base + Vec3::splat(r) + Vec3::from(q) * (1.0 / 16.0 - 2.0 * r)));
                        let o = crate::mesh::SHADE[f] as f32 / 255.0;
                        let rgb = couleur(c, f).map(|v| v as f32 / 255.0 * o);
                        let rgb = pieces::lueur(t).map_or(rgb, |(g, k)| [0, 1, 2].map(|z| rgb[z] + (g[z] as f32 / 255.0 - rgb[z]) * k.sqrt()));
                        let raye = if c.forme == Forme::Bobine && (p[0] + p[1] + p[2]) % 2 == 0 { 0.78 } else { 1.0 };
                        ui.quad4(coins, blanc, [[rgb[0] * raye, rgb[1] * raye, rgb[2] * raye, if c.m().transparente { 0.35 } else { 1.0 }]; 4]);
                    }
                }
            }
        }
        aretes(ui, true);
        // Le nom des faces que l'on voit.
        for (f, n) in FACES.iter().enumerate() {
            let d = Vec3::from(crate::mesh::FACES[f].0.map(|v| v as f32));
            if d.dot(oeil) > 0.15 {
                let p = ecran(Vec3::splat(0.5) + d * 0.72);
                let n = crate::redire(dit(n, &[]));
                ui.ink((p[0] - Ui::text_width(&n, 1.0) / 2.0).floor(), (p[1] - 4.0).floor(), 1.0, &n, [0.75, 0.8, 0.9, 0.9]);
            }
        }
    }

    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        let s = Self::echelle(w, h, s);
        let t = |x: &str| crate::redire(dit(x, &[]));
        if self.ecrit {
            crate::osk::want(&self.plan.nom);
        }
        crate::osk::open(false);
        ui.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.06, 0.9]);
        let (x0, y0) = Self::coin(w, h, s);
        let (or, gris, blanc) = ([1.0, 0.86, 0.5, 1.0], [0.7, 0.72, 0.8, 1.0], [0.92, 0.93, 0.96, 1.0]);
        if let Some(e) = &self.circuit {
            return e.dessiner(ui, editeur::Cadre::dans(w, h, s), s, clock, mouse);
        }
        ui.text(x0, y0 + 2.0 * s, s, &t("Atelier de montage"), or);
        // La piece en relief.
        let d3 = Self::relief(w, h, s);
        ui.rect(d3[0], d3[1], d3[2], d3[3], [0.07, 0.08, 0.12, 1.0]);
        self.dessiner(ui, d3);
        // La couche.
        let g = Self::grille(w, h, s);
        ui.rect(g[0] - s, g[1] - s, g[2] + 2.0 * s, g[3] + 2.0 * s, [0.35, 0.38, 0.45, 1.0]);
        ui.rect(g[0], g[1], g[2], g[3], [0.1, 0.11, 0.15, 1.0]);
        let vise = inside(mouse, g).then(|| [((mouse.0 - g[0]) / (8.0 * s)) as usize, ((mouse.1 - g[1]) / (8.0 * s)) as usize]);
        for v in 0..16 {
            for u in 0..16 {
                let (x, y, c) = (g[0] + u as f32 * 8.0 * s, g[1] + v as f32 * 8.0 * s, 8.0 * s);
                if (u + v) % 2 == 0 {
                    ui.rect(x, y, c, c, [0.13, 0.14, 0.19, 1.0]);
                }
                let i = self.case(u, v, 0).unwrap_or(0);
                if let Some(q) = self.plan.corps_de(i) {
                    let [r, g, b] = couleur(q, 6).map(|v| v as f32 / 255.0);
                    let e = match q.forme {
                        Forme::Fil => 2.5 * s,
                        Forme::Feuille => s,
                        Forme::Film => 0.5 * s,
                        _ => 0.0,
                    };
                    ui.rect(x + e, y + e, c - 2.0 * e, c - 2.0 * e, [r, g, b, 1.0]);
                    if q.forme == Forme::Film {
                        // Trop mince pour se voir : des hachures.
                        for k in 0..4 {
                            ui.rect(x + (0.5 + 2.0 * k as f32) * s, y + (6.5 - 2.0 * k as f32) * s, s, s, [r * 0.55, g * 0.55, b * 0.55, 1.0]);
                        }
                    }
                    if q.forme == Forme::Grave {
                        // Une puce : son carre, et ses fils tout autour.
                        ui.rect(x + 1.5 * s, y + 1.5 * s, 5.0 * s, 5.0 * s, [0.16, 0.18, 0.26, 1.0]);
                        for (a, b) in [(2.5, 2.5), (4.5, 2.5), (2.5, 4.5), (4.5, 4.5)] {
                            ui.rect(x + a * s, y + b * s, s, s, [0.85, 0.7, 0.35, 1.0]);
                        }
                    }
                    if q.forme == Forme::Imprime {
                        // Des pistes de cuivre.
                        for (a, b, l, h) in [(1.0, 0.0, 1.0, 5.0), (1.0, 4.0, 5.0, 1.0), (5.0, 4.0, 1.0, 4.0), (4.0, 1.0, 4.0, 1.0)] {
                            ui.rect(x + a * s, y + b * s, l * s, h * s, [0.78, 0.45, 0.22, 1.0]);
                        }
                    }
                    if q.forme == Forme::Perce {
                        ui.rect(x + 2.5 * s, y + 2.5 * s, 3.0 * s, 3.0 * s, [0.06, 0.06, 0.08, 1.0]);
                    }
                    if q.forme == Forme::Coulisse {
                        // Un lisere clair : ce qui peut bouger.
                        for (a, b, l, h) in [(0.0, 0.0, 8.0, 0.8), (0.0, 7.2, 8.0, 0.8), (0.0, 0.0, 0.8, 8.0), (7.2, 0.0, 0.8, 8.0)] {
                            ui.rect(x + a * s, y + b * s, l * s, h * s, [1.0, 1.0, 1.0, 0.45]);
                        }
                    }
                    if q.forme == Forme::Bobine {
                        for k in 0..3 {
                            ui.rect(x, y + (k as f32 * 3.0 + 1.0) * s, c, s, [r * 0.6, g * 0.6, b * 0.6, 1.0]);
                        }
                    }
                } else if let Some(q) = self.couche.checked_sub(1).and_then(|c| self.plan.corps_de(self.a_la_couche(u, v, c))) {
                    // La couche du dessous, en ombre.
                    let [r, g, b] = couleur(q, 6).map(|v| v as f32 / 255.0);
                    ui.rect(x + 3.0 * s, y + 3.0 * s, 2.0 * s, 2.0 * s, [r, g, b, 0.55]);
                }
                let sous = vise.is_some_and(|c| {
                    let a = self.depart.filter(|_| !self.trait_).map_or(c, |d| d.0);
                    (a[0].min(c[0])..=a[0].max(c[0])).contains(&u) && (a[1].min(c[1])..=a[1].max(c[1])).contains(&v)
                });
                if sous {
                    ui.rect(x, y, c, c, [1.0, 1.0, 1.0, 0.3]);
                }
            }
        }
        // Les boutons.
        for (b, r) in self.boutons(w, h, s) {
            self.bouton(ui, b, r, s, clock, mouse);
        }
        let x = |v: f32| x0 + v * s;
        let y = |v: f32| y0 + v * s;
        let centre = |ui: &mut Ui, a: f32, b: f32, yy: f32, txt: &str, c| ui.text((x((a + b) / 2.0) - Ui::text_width(txt, s) / 2.0).floor(), y(yy), s, txt, c);
        centre(ui, 158.0, 200.0, 160.0, &format!("{}/16", self.couche + 1), blanc);
        centre(ui, 224.0, 266.0, 160.0, &format!("×{}", self.epaisseur), blanc);
        // La matiere choisie, en deux lignes.
        if self.corps.forme != Forme::Massif && self.corps.forme != Forme::Aimant {
            centre(ui, 294.0, 336.0, 155.0, &mesure(&self.corps), blanc);
        }
        let m = self.corps.m();
        let l1 = format!("{} g/cm³", nombre(m.densite / 1000.0));
        let l2 = if m.conduit() { format!("{} Ω·m", exposant(m.rho(293.15))) } else { t("isolant") };
        let l = format!("{l1}  {l2}");
        mesurer(&l, s, 124.0 * s);
        ui.text(x(284.0), y(168.0), s, &l, gris);
        if m.fusion.is_finite() {
            ui.text(x(284.0), y(178.0), s, &crate::redire(dit("Fond à {} °C", &[&nombre(m.fusion - 273.15)])), gris);
        } else if m.ignition.is_finite() {
            ui.text(x(284.0), y(178.0), s, &crate::redire(dit("Prend feu à {} °C", &[&nombre(m.ignition - 273.15)])), gris);
        }
        // Ce que le noyau en dit.
        let mut yy = 137.0;
        let mut ligne = |ui: &mut Ui, txt: &str, c| {
            for l in couper(txt, 140.0 * s, s) {
                if yy < 180.0 {
                    ui.text(x(0.0), y(yy), s, &l, c);
                }
                yy += 9.0;
            }
        };
        if let Some(a) = &self.analyse {
            ligne(ui, &crate::redire(dit("{} kg, {} morceaux", &[&nombre(a.masse), &a.morceaux.len().to_string()])), blanc);
        }
        for a in &self.avis {
            ligne(ui, &editeur::redite(a), [1.0, 0.62, 0.45, 1.0]);
        }
        // Ce que des appareils y mesureraient.
        let mesures = self.analyse.as_ref().map_or(Vec::new(), |a| sc::mesures(a));
        for l in mesures.iter().take(2) {
            ligne(ui, &crate::redire(l.clone()), [0.62, 0.9, 0.68, 1.0]);
        }
        if self.analyse.is_some() {
            let c: Vec<String> = sc::cout(&self.plan, 1).iter().map(|(m, kg)| format!("{} {}", shared::lots::kilos(*kg), t(sc::matieres::matiere(*m).nom))).collect();
            ligne(ui, &c.join(", "), gris);
        }
        if let Some(f) = self.flotte.as_ref().filter(|_| mesures.is_empty()) {
            let l = match f.tirant {
                None => dit("Dans l'eau, elle coule.", &[]),
                Some(_) if f.metacentre < 0.0 => dit("Dans l'eau, elle flotte, mais se couche.", &[]),
                Some(t) => dit("Dans l'eau, elle flotte, enfoncée de {} cm.", &[&nombre(t * 100.0)]),
            };
            ligne(ui, &crate::redire(l), gris);
        }
        // Le banc.
        if let Some(e) = &self.essai {
            let puissance = e.volts * e.courant;
            ui.text(x(0.0), y(196.0), s, &format!("{} A   {} W{}", nombre(e.courant), nombre(puissance), if e.lumens > 0.5 { format!("   {} lm", nombre(e.lumens)) } else { String::new() }), blanc);
            ui.text(x(0.0), y(206.0), s, &crate::redire(dit("Au plus chaud : {} °C", &[&nombre(e.chaud - 273.15)])), blanc);
            if !e.cedes.is_empty() {
                let l: Vec<String> = e.cedes.iter().map(|n| t(n)).collect();
                ui.text(x(0.0), y(216.0), s, &crate::redire(dit("Hors d'usage : {}", &[&l.join(", ")])), [1.0, 0.5, 0.4, 1.0]);
            }
        } else if self.message.is_empty() {
            for (k, l) in couper(&t("Le banc fait passer du courant six secondes entre deux faces."), 140.0 * s, s).iter().take(3).enumerate() {
                ui.text(x(0.0), y(196.0 + 9.0 * k as f32), s, l, [0.5, 0.53, 0.6, 1.0]);
            }
        }
        if !self.message.is_empty() {
            for (k, l) in couper(&crate::redire(self.message.clone()), 140.0 * s, s).iter().take(3).enumerate() {
                ui.text(x(0.0), y(if self.essai.is_some() { 226.0 } else { 196.0 + 9.0 * k as f32 }), s, l, or);
            }
        }
    }

    fn bouton(&self, ui: &mut Ui, b: Btn, r: Rect, s: f32, clock: f32, mouse: (f32, f32)) {
        let t = |x: &str| crate::redire(dit(x, &[]));
        let dessus = inside(mouse, r);
        let (mut choisi, mut gauche, mut pastille) = (false, false, None);
        let txt = match b {
            Btn::Nom => {
                let on = self.ecrit;
                ui.rect(r[0] - s, r[1] - s, r[2] + 2.0 * s, r[3] + 2.0 * s, if on { [1.0; 4] } else { [0.45, 0.45, 0.5, 1.0] });
                ui.rect(r[0], r[1], r[2], r[3], [0.0, 0.0, 0.0, 1.0]);
                let blink = on && (clock * 2.0) as i32 % 2 == 0;
                let (n, c) = if self.plan.nom.is_empty() && !on { (t("Nom du plan"), [0.5, 0.5, 0.55, 1.0]) } else { (format!("{}{}", if on { self.plan.nom.clone() } else { crate::redire(self.plan.nom.clone()) }, if blink { "_" } else { "" }), [0.9, 0.9, 0.9, 1.0]) };
                ui.text(r[0] + 3.0 * s, r[1] + 2.0 * s, s, &n, c);
                return;
            }
            Btn::Vue(k) => {
                choisi = self.axe == [1, 2, 0][k as usize];
                t(["Dessus", "Face", "Côté"][k as usize])
            }
            Btn::Couche(d) | Btn::Epaisseur(d) | Btn::Mesure(d) => if d < 0 { "-".into() } else { "+".into() },
            Btn::Outil(o) => {
                choisi = self.outil == o;
                t(match o {
                    Outil::Pinceau => "Pinceau",
                    Outil::Rectangle => "Zone",
                    Outil::Remplir => "Remplir",
                })
            }
            Btn::Miroir => {
                choisi = self.miroir;
                t("Miroir")
            }
            Btn::Annuler => t("Annuler"),
            Btn::Retablir => t("Rétablir"),
            Btn::Matieres => {
                choisi = self.plans.is_none();
                t("Matières")
            }
            Btn::Plans => {
                choisi = self.plans.is_some();
                t("Plans")
            }
            Btn::Rang(k) => {
                let k = k + self.defile;
                gauche = true;
                match &self.plans {
                    Some(l) => l.get(k).map_or(String::new(), |p| crate::redire(p.nom.clone())),
                    None => {
                        let k = (k + 1).min(matieres::MATIERES.len() - 1);
                        choisi = self.corps.matiere as usize == k;
                        let m = matieres::matiere(k as u8);
                        pastille = Some(m.couleur);
                        t(m.nom)
                    }
                }
            }
            Btn::Forme(k) => {
                choisi = self.corps.forme == FORMES[k].0;
                t(FORMES[k].1)
            }
            Btn::Axe => t(FACES[self.corps.axe as usize % 6]),
            Btn::Circuit => {
                choisi = self.plan.gravure.is_some();
                t("Écrire le circuit")
            }
            Btn::Liaison(f) => {
                let l = LIAISONS.iter().find(|l| l.0 == self.plan.liaisons[f]).map_or("", |l| l.1);
                choisi = self.plan.liaisons[f] != Liaison::Soudee;
                format!("{} {}", t(FACES[f]), t(l).to_lowercase())
            }
            Btn::Tension => format!("{} V", nombre(TENSIONS[self.volts])),
            Btn::Bornes => {
                let l = self.bornes();
                l.get(self.bornes % l.len().max(1)).map_or("-".into(), |(a, b)| format!("{}-{}", t(FACES[*a]), t(FACES[*b])))
            }
            Btn::Essayer => t("Essayer"),
            Btn::Fabriquer(n) => crate::redire(dit("Fabriquer {}", &[&n.to_string()])),
            Btn::Garder => t("Garder"),
            Btn::Neuf => t("Vider"),
            Btn::Fermer => t("Fermer"),
        };
        let fort = matches!(b, Btn::Fabriquer(_) | Btn::Essayer);
        let fond = if choisi { [0.24, 0.42, 0.62, 1.0] } else if fort { [0.62, 0.3, 0.14, 1.0] } else { [0.18, 0.2, 0.27, 1.0] };
        let fond = if dessus { fond.map(|v: f32| (v * 1.35).min(1.0)) } else { fond };
        ui.rect(r[0], r[1], r[2], r[3] - s * 0.5, INK);
        ui.rect(r[0], r[1], r[2] - s * 0.5, r[3] - s, fond);
        let mut x = r[0] + 3.0 * s;
        if let Some(c) = pastille {
            let [a, b, c] = c.map(|v| v as f32 / 255.0);
            ui.rect(r[0] + 2.0 * s, r[1] + 2.0 * s, 6.0 * s, 6.0 * s, [a, b, c, 1.0]);
            x += 8.0 * s;
        }
        mesurer(&txt, s, r[2] - if gauche { x - r[0] } else { 0.0 });
        if !gauche {
            x = (r[0] + (r[2] - Ui::text_width(&txt, s)) / 2.0).floor();
        }
        ui.text(x, r[1] + (r[3] - 9.0 * s) / 2.0, s, &txt, [1.0; 4]);
    }
}

/// Aux essais : retient les textes qui sortent de leur place.
#[cfg(test)]
static DEBORDE: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

fn mesurer(_txt: &str, _s: f32, _place: f32) {
    #[cfg(test)]
    if _s >= 1.0 && Ui::text_width(_txt, _s) > _place {
        DEBORDE.lock().unwrap().insert(format!("« {_txt} » : {} pour {}", Ui::text_width(_txt, _s) / _s, _place / _s));
    }
}

/// La couleur d'un corps ; les poles d'un aimant (`f` : la face regardee, 6 pour toutes).
fn couleur(c: &Corps, f: usize) -> [u8; 3] {
    match c.forme {
        Forme::Aimant if c.axe as usize == f => [226, 66, 52],
        Forme::Aimant if c.axe as usize ^ 1 == f => [58, 104, 214],
        _ => c.m().couleur,
    }
}

/// Une phrase coupee a la largeur donnee ; sans espaces (en japonais), a la lettre.
pub fn couper(txt: &str, large: f32, s: f32) -> Vec<String> {
    let mut l: Vec<String> = vec![String::new()];
    let long = |t: &str| t.chars().map(|c| crate::atlas::glyph(c).adv).sum::<f32>() * s.round().max(1.0);
    for mot in txt.split_inclusive(' ') {
        if long(&format!("{}{}", l[l.len() - 1], mot.trim_end())) > large && !l[l.len() - 1].is_empty() {
            l.push(String::new());
        }
        for c in mot.chars() {
            let n = l.len() - 1;
            if long(&l[n]) + long(&c.to_string()) > large && c != ' ' {
                l.push(String::new());
            }
            l.last_mut().unwrap().push(c);
        }
    }
    l.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

/// Un nombre a trois chiffres.
pub fn nombre(x: f64) -> String {
    let a = x.abs();
    let t = if a < 5e-4 { "0".into() } else if a >= 100.0 { format!("{x:.0}") } else if a >= 10.0 { format!("{x:.1}") } else if a >= 1.0 { format!("{x:.2}") } else { format!("{x:.3}") };
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    if crate::langue::get() == 0 { t.replace('.', ",") } else { t }
}

fn exposant(x: f64) -> String {
    if (0.01..10000.0).contains(&x) {
        return nombre(x);
    }
    let e = x.abs().log10().floor() as i32;
    format!("{}e{e}", nombre(x / 10f64.powi(e)))
}

fn mesure(c: &Corps) -> String {
    match (c.forme, c.mesure) {
        (Forme::Film, n) if n < 1000 => format!("{n} nm"),
        (Forme::Film | Forme::Grave, n) => format!("{} µm", nombre(n as f64 / 1000.0)),
        (_, um) if um < 1000 => format!("{um} µm"),
        (_, um) => format!("{} mm", nombre(um as f64 / 1000.0)),
    }
}

/// L'ecran de l'oscilloscope, a droite du viseur : deux tours de ce qui se repete, sur dix carreaux ; ou, sinon, la tension des
/// trente dernieres secondes, comme sur un papier qui defile.
pub fn oscilloscope(ui: &mut Ui, s: f32, m: &crate::Oscillo) {
    let mut lignes: Vec<String> = m.lignes.iter().map(|l| crate::redire(l.clone())).collect();
    let trace: Vec<[f32; 2]> = if m.periode > 0.0 {
        m.points.iter().map(|p| *p).chain(m.points.iter().map(|p| [p[0] + m.periode, p[1]])).map(|p| [p[0] / (2.0 * m.periode), p[1]]).collect()
    } else {
        m.histoire.iter().enumerate().map(|(k, v)| [k as f32 / 119.0, *v]).collect()
    };
    let (bas, haut) = trace.iter().fold((0.0f32, 0.0f32), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    // Un nombre rond de volts par carreau, pour que tout tienne dans six.
    let carreau = [1.0f32, 2.0, 5.0].iter().flat_map(|x| (-5..7).map(move |e| x * 10f32.powi(e))).filter(|c| (haut / c).ceil() - (bas / c).floor() <= 6.0).fold(1e7, f32::min);
    let milieu = 0.5 * ((haut / carreau).ceil() + (bas / carreau).floor()) * carreau;
    let temps = if m.periode > 0.0 { 0.2 * m.periode as f64 } else { 3.0 };
    if !trace.is_empty() {
        lignes.push(crate::redire(dit("Un carreau : {}, {}", &[&sc::grandeur(carreau as f64, "V"), &sc::grandeur(temps, "s")])));
    }
    let large = lignes.iter().map(|l| Ui::text_width(l, s)).fold(150.0 * s, f32::max) + 8.0 * s;
    let gh = 72.0 * s;
    let haute = lignes.len() as f32 * 10.0 * s + gh + 10.0 * s;
    let (x, y) = ((ui.w / 2.0 + 24.0 * s).min(ui.w - large - 4.0 * s).max(0.0).floor(), (ui.h / 2.0 - 50.0 * s).max(4.0 * s).floor());
    ui.rect(x, y, large, haute, [0.05, 0.06, 0.08, 0.9]);
    ui.rect(x, y, s, haute, [0.35, 0.95, 0.5, 1.0]);
    let (gx, gy, gl) = (x + 5.0 * s, y + 4.0 * s, large - 9.0 * s);
    ui.rect(gx, gy, gl, gh, [0.03, 0.12, 0.08, 1.0]);
    for k in 1..10 {
        ui.rect(gx + gl * k as f32 / 10.0, gy, s * 0.5, gh, [0.12, 0.3, 0.2, 1.0]);
    }
    for k in 1..6 {
        ui.rect(gx, gy + gh * k as f32 / 6.0, gl, s * 0.5, [0.12, 0.3, 0.2, 1.0]);
    }
    let vers = |v: f32| gy + gh * (0.5 - (v - milieu) / (6.0 * carreau)).clamp(0.0, 1.0);
    // Le zero.
    ui.rect(gx, vers(0.0), gl, s * 0.5, [0.3, 0.6, 0.42, 1.0]);
    let blanc = [Ui::white(); 4];
    for w in trace.windows(2) {
        let (a, b) = ([gx + gl * w[0][0], vers(w[0][1])], [gx + gl * w[1][0], vers(w[1][1])]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let e = [-d[1] / l * 0.6 * s, d[0] / l * 0.6 * s];
        ui.quad4([[a[0] - e[0], a[1] - e[1]], [b[0] - e[0], b[1] - e[1]], [b[0] + e[0], b[1] + e[1]], [a[0] + e[0], a[1] + e[1]]], blanc, [[0.5, 1.0, 0.62, 1.0]; 4]);
    }
    if let (true, Some(p)) = (trace.len() == 1, trace.first()) {
        ui.rect(gx, vers(p[1]), gl, s, [0.5, 1.0, 0.62, 1.0]);
    }
    for (k, l) in lignes.iter().enumerate() {
        ui.text(x + 5.0 * s, gy + gh + (3.0 + 10.0 * k as f32) * s, s, l, if k == 0 { [0.62, 1.0, 0.72, 1.0] } else { [0.92, 0.94, 0.96, 1.0] });
    }
}

/// L'ecran du multimetre, a droite du viseur : ce que mesure le bloc vise, et la courbe des trente dernieres secondes (la
/// tension en jaune, le courant en bleu, chacun a son echelle).
pub fn multimetre(ui: &mut Ui, s: f32, m: &crate::Mesure) {
    let lignes: Vec<String> = m.lignes.iter().map(|l| crate::redire(l.clone())).collect();
    let large = lignes.iter().map(|l| Ui::text_width(l, s)).fold(120.0 * s, f32::max) + 8.0 * s;
    // Une longue ligne pousse le cadre vers la gauche plutot que hors de l'ecran.
    let (x, y) = ((ui.w / 2.0 + 24.0 * s).min(ui.w - large - 4.0 * s).max(0.0).floor(), (ui.h / 2.0 - 30.0 * s).floor());
    let graphe = m.courbe.iter().any(|c| c[0] != 0.0 || c[1] != 0.0);
    let haut = lignes.len() as f32 * 10.0 * s + 6.0 * s + if graphe { 34.0 * s } else { 0.0 };
    ui.rect(x, y, large, haut, [0.05, 0.06, 0.08, 0.86]);
    ui.rect(x, y, s, haut, [0.94, 0.72, 0.16, 1.0]);
    for (k, l) in lignes.iter().enumerate() {
        ui.text(x + 5.0 * s, y + (4.0 + 10.0 * k as f32) * s, s, l, if k == 0 { [1.0, 0.86, 0.5, 1.0] } else { [0.92, 0.94, 0.96, 1.0] });
    }
    if !graphe {
        return;
    }
    let (gx, gy, gl, gh) = (x + 5.0 * s, y + haut - 32.0 * s, large - 9.0 * s, 28.0 * s);
    ui.rect(gx, gy, gl, gh, [0.1, 0.14, 0.12, 1.0]);
    ui.rect(gx, gy + gh / 2.0, gl, s * 0.5, [0.25, 0.32, 0.28, 1.0]);
    for (z, c) in [(0, [0.98, 0.8, 0.25, 1.0]), (1, [0.4, 0.75, 1.0, 1.0])] {
        let max = m.courbe.iter().map(|v| v[z].abs()).fold(1e-6, f32::max);
        let bas = m.courbe.iter().any(|v| v[z] < 0.0);
        let mut avant: Option<f32> = None;
        for (k, v) in m.courbe.iter().enumerate() {
            let t = if bas { 0.5 - v[z] / max * 0.46 } else { 0.96 - v[z] / max * 0.9 };
            let (px, py) = (gx + gl * k as f32 / 120.0, gy + gh * t);
            let a = avant.unwrap_or(py);
            ui.rect(px, a.min(py), (gl / 120.0).max(1.0), (a - py).abs().max(s * 0.8), c);
            avant = Some(py);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::science::exemples;

    /// Quelques lettres, meme sans accents : la liste des plans y va, et le dessin n'en sait rien.
    #[test]
    fn un_plan_se_trouve_a_son_nom() {
        let mut sc = Screen::open([0; 3], None);
        sc.faire(Btn::Plans);
        for (t, nom) in [("memoire mo", "Mémoire morte"), ("cart", "Cartouche"), ("d'ambre", "Écran d'ambre")] {
            sc.cherche.0.clear();
            for c in t.chars() {
                sc.keys(&Input { text: c.to_string(), ..Default::default() });
            }
            let l = sc.plans.as_ref().unwrap();
            assert!((sc.defile..sc.defile + RANGS).any(|k| l[k].nom == nom), "{t}");
        }
        assert!(sc.plan.vide() && sc.plan.nom.is_empty());
    }

    fn souris(sc: &mut Screen, m: (f32, f32), clic: bool, tient: bool) -> Outcome {
        sc.souris(&Input { mouse: m, lmb_click: clic, lmb: tient, ..Default::default() }, 1280.0, 720.0, 2.0)
    }
    fn sur(sc: &Screen, b: Btn) -> (f32, f32) {
        let r = sc.boutons(1280.0, 720.0, 2.0).into_iter().find(|x| x.0 == b).unwrap_or_else(|| panic!("{b:?}")).1;
        (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    }
    fn clic(sc: &mut Screen, b: Btn) -> Outcome {
        let m = sur(sc, b);
        souris(sc, m, true, false)
    }
    fn en(u: usize, v: usize) -> (f32, f32) {
        let g = Screen::grille(1280.0, 720.0, 2.0);
        (g[0] + (u as f32 + 0.5) * 16.0, g[1] + (v as f32 + 0.5) * 16.0)
    }

    /// On peint une barre de cuivre a la souris, on l'essaie au banc, on la fabrique : le plan envoye est celui du dessin.
    #[test]
    fn une_barre_se_dessine_s_essaie_et_se_fabrique() {
        let mut sc = Screen::open([0; 3], None);
        assert_eq!(clic(&mut sc, Btn::Fabriquer(1)), Outcome::Stay, "rien a fabriquer");
        clic(&mut sc, Btn::Outil(Outil::Rectangle));
        souris(&mut sc, en(0, 7), true, true);
        souris(&mut sc, en(15, 8), false, true);
        souris(&mut sc, en(15, 8), false, false);
        assert_eq!(sc.plan.cases.iter().filter(|c| **c != 0).count(), 32);
        assert_eq!(sc.bornes(), vec![(0, 1)], "elle touche l'est et l'ouest");
        clic(&mut sc, Btn::Essayer);
        let e = sc.essai.clone().unwrap();
        // Douze volts, presque rien pour les arreter : la source en donne tout ce qu'elle peut.
        assert!(e.courant > 500.0, "{e:?}");
        clic(&mut sc, Btn::Annuler);
        assert!(sc.plan.vide());
        clic(&mut sc, Btn::Retablir);
        let Outcome::Fabriquer(o, 8) = clic(&mut sc, Btn::Fabriquer(8)) else { panic!() };
        let p = Plan::lire(&o).unwrap();
        assert_eq!((p.cases.iter().filter(|c| **c != 0).count(), p.nom.as_str()), (32, "Pièce"));
        assert_eq!(clic(&mut sc, Btn::Fermer), Outcome::Close);
    }

    /// Le banc dit ce qui est vrai : l'ampoule eclaire sous 120 V et claque sous 1 000, le bois ne laisse rien passer.
    #[test]
    fn le_banc_dit_vrai() {
        let a = Arc::new(Analyse::de(&exemples::tous().into_iter().find(|p| p.nom == "Ampoule 120 V").unwrap()).unwrap());
        let mut sc = Screen::open([0; 3], Some(a.plan.clone()));
        let b = sc.bornes()[0];
        let e = banc(&a, 120.0, b, 4.0);
        assert!(e.lumens > 300.0 && e.cedes.is_empty() && e.courant < 3.0, "{e:?}");
        let e = banc(&a, 1000.0, b, 4.0);
        assert_eq!(e.cedes, vec!["Tungstène"]);
        sc.charger({
            let mut p = Plan::nouveau("bois");
            p.remplir(Corps::massif(matieres::rang("chene").unwrap()), |_| true);
            p
        });
        assert!(sc.bornes().is_empty());
    }

    /// Tous les boutons sont dans la fenetre et aucun n'en couvre un autre ; tous les textes ont leurs trois langues.
    #[test]
    fn les_boutons_tiennent_a_l_ecran() {
        for (w, h, s) in [(1280.0, 720.0, 2.0), (1280.0, 720.0, 3.0), (1920.0, 1080.0, 3.0), (854.0, 480.0, 1.0)] {
            let mut sc = Screen::open([0; 3], Some(exemples::induit()));
            sc.corps.forme = Forme::Bobine;
            let k = Screen::echelle(w, h, s);
            let l = sc.boutons(w, h, k);
            for (i, (a, r)) in l.iter().enumerate() {
                assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= w + 0.5 && r[1] + r[3] <= h + 0.5, "{a:?} {r:?}");
                for (b, q) in &l[i + 1..] {
                    assert!(r[0] + r[2] <= q[0] + 0.01 || q[0] + q[2] <= r[0] + 0.01 || r[1] + r[3] <= q[1] + 0.01 || q[1] + q[3] <= r[1] + 0.01, "{a:?} sur {b:?}");
                }
            }
            let mut ui = Ui::new(w, h);
            sc.draw(&mut ui, s, 0.0, (0.0, 0.0));
            sc.faire(Btn::Plans);
            sc.draw(&mut ui, s, 0.0, (0.0, 0.0));
            assert!(ui.v.len() > 1000);
        }
        // Les lettres n'ont leur largeur qu'une fois l'atlas fait.
        crate::atlas::build();
        assert!(Ui::text_width("Bobine", 1.0) > 20.0);
        for lang in 0..crate::langue::LANGS.len() as u8 {
            crate::langue::set(lang);
            for (_, plan) in sc::modeles() {
                let mut sc = Screen::open([0; 3], Some(plan.clone()));
                for (f, l) in LIAISONS.iter().enumerate() {
                    sc.plan.liaisons = [l.0; 6];
                    sc.corps.forme = FORMES[f + 2].0;
                    sc.draw(&mut Ui::new(1280.0, 720.0), 3.0, 0.0, (0.0, 0.0));
                }
                sc.faire(Btn::Plans);
                for d in 0..sc.lignes() {
                    sc.defile = d;
                    sc.draw(&mut Ui::new(1280.0, 720.0), 3.0, 0.0, (0.0, 0.0));
                }
            }
            let mut sc = Screen::open([0; 3], None);
            for d in 0..sc.lignes() {
                sc.defile = d;
                sc.corps.matiere = d as u8 + 1;
                sc.draw(&mut Ui::new(1280.0, 720.0), 3.0, 0.0, (0.0, 0.0));
            }
        }
        crate::langue::set(0);
        let l = DEBORDE.lock().unwrap();
        assert!(l.is_empty(), "{l:#?}");
        assert_eq!(couper("un deux trois", 30.0, 1.0).concat().replace(' ', ""), "undeuxtrois");
    }
}
