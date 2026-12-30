//! Le bureau de l'atelier : ses trois applications, et ce qu'elles se passent (l'ouvrage que l'on monte, les schemas de la
//! bibliotheque, les messages au serveur, la machine devant laquelle on est).
use crate::batir::Atelier;
use crate::bibli::Bibli;
use crate::code::Code;
use crate::fenetres::{self as fe, Dessin, Fenetres, Memoire};
use crate::scene::Vignette;
use crate::ui::Ui;
use crate::Input;
use shared::ateliers::{self as at, Demande, EtatMachine, Fiche, Propos};
use shared::items::Stack;
use shared::proto::{ClientMsg, ServerMsg};
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::Gravure;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Genre {
    Atelier,
    Code,
    Bibli,
}
pub const APPLIS: [(Genre, &Dessin, &str); 3] = [(Genre::Atelier, &fe::CUBE, "Atelier"), (Genre::Code, &fe::CODE, "Code"), (Genre::Bibli, &fe::LIVRE, "Bibliothèque")];

/// Un schema que l'on a lu : ses cubes, ce qu'on en dit, sa vignette.
pub struct Schema {
    pub ouvrage: Arc<Ouvrage>,
    pub propos: Vec<Propos>,
    pub vignette: Vignette,
}

/// Le dossier des ouvrages gardes, et celui, plus ancien, des plans.
pub const DOSSIER: &str = if cfg!(test) { "../target/essai-bureau/ouvrages" } else { "ouvrages" };
const EXTENSION: &str = "ouvrage";

/// Ce que les applications se passent.
#[derive(Default)]
pub struct Commun {
    pub envois: Vec<ClientMsg>,
    /// L'application que l'on veut ouvrir.
    pub lancer: Option<Genre>,
    pub curseur: u8,
    /// Echap a servi a une application.
    pub echap: bool,
    pub fiches: Vec<Fiche>,
    pub schemas: HashMap<u32, Schema>,
    demandes: HashSet<u32>,
    /// La machine devant laquelle on est.
    pub machine: EtatMachine,
    pub creatif: bool,
    pub moi: String,
    pub inv: Vec<Option<Stack>>,
    /// Un ouvrage a ouvrir a l'atelier ; un schema a y monter.
    pub ouvrir: Option<Ouvrage>,
    pub monter: Option<(u32, Arc<Ouvrage>)>,
    /// Un schema dont on veut publier une version : son numero.
    pub ameliore: Option<u32>,
    /// La gravure d'un module que l'on ouvre dans Code, et celle qui en revient.
    pub a_ecrire: Option<([u8; 3], Gravure, u16, bool)>,
    pub ecrite: Option<([u8; 3], Gravure)>,
    /// Une phrase du serveur, a montrer un moment.
    pub avis: (String, f32),
}

impl Commun {
    pub fn machine(&self) -> &'static at::Machine {
        &at::MACHINES[(self.machine.quoi as usize).min(at::MACHINES.len() - 1)]
    }
    pub fn machine_dite(&self) -> String {
        fe::mot(self.machine().nom)
    }
    /// Demande un schema une seule fois.
    pub fn lire(&mut self, id: u32) {
        if self.demandes.insert(id) {
            self.envois.push(ClientMsg::Schema(Demande::Lire { id }));
        }
    }
    pub fn demander(&mut self, d: Demande) {
        self.envois.push(ClientMsg::Schema(d));
    }
}

#[derive(Default)]
pub struct Bureau {
    pub ouvert: bool,
    pub fen: Fenetres,
    pub commun: Commun,
    /// Ce qu'il a dessine a cette image.
    pub dessin: std::cell::RefCell<Option<Ui>>,
    /// Le bloc devant lequel on l'a ouvert (dans le repere du joueur).
    pub pos: [i32; 3],
    /// La taille de la fenetre du jeu (pixels).
    pub ecran: (f32, f32),
}

impl Bureau {
    /// On ouvre une machine : l'atelier vient devant, avec ce qu'on y faisait.
    pub fn ouvrir(&mut self, pos: [i32; 3], en_main: Option<Ouvrage>) {
        self.ouvert = true;
        self.pos = pos;
        let ecran = if self.ecran.0 > 1.0 { self.ecran } else { (1280.0, 720.0) };
        self.commun.demander(Demande::Liste);
        if !self.fen.devant(Genre::Atelier) {
            let mut a = Atelier::neuf(dernier());
            a.pour_machine(self.commun.machine());
            self.fen.ouvrir(Box::new(a), ecran);
        }
        if let Some(o) = en_main {
            self.commun.ouvrir = Some(o);
        }
    }
    pub fn fermer(&mut self) {
        self.ouvert = false;
        self.fen.mem = Memoire::default();
        *self.dessin.borrow_mut() = None;
        if let Some(a) = self.fen.app(Genre::Atelier).and_then(|a| a.en_atelier()) {
            a.quitter();
            garder("en cours", &a.o);
        }
        self.commun.envois.push(ClientMsg::Ouvrage { pos: self.commun.machine.pos, ordre: shared::ateliers::Ordre::Quitter });
    }
    /// On change de monde : rien ne se dit plus au serveur d'avant.
    pub fn ferme_net(&mut self) {
        if self.ouvert {
            self.fermer();
        }
        let c = &mut self.commun;
        (c.fiches, c.machine) = Default::default();
        c.envois.clear();
        c.schemas.clear();
        c.demandes.clear();
    }
    pub fn tient_la_souris(&self) -> bool {
        self.ouvert && self.fen.tient_la_souris()
    }
    pub fn image(&mut self, inp: &Input, ecran: (f32, f32), t: f32, dt: f32) {
        if !self.ouvert {
            return;
        }
        self.commun.echap = false;
        self.commun.avis.1 -= dt;
        let (ui, quitter) = self.fen.image(inp, ecran, t, dt, &mut self.commun);
        *self.dessin.borrow_mut() = Some(ui);
        let c = &mut self.commun;
        if c.ouvrir.is_some() || c.monter.is_some() || c.ecrite.is_some() {
            c.lancer = Some(Genre::Atelier);
        }
        if c.a_ecrire.is_some() {
            c.lancer = Some(Genre::Code);
        }
        if let Some(g) = c.lancer.take() {
            if !self.fen.devant(g) {
                let app: Box<dyn fe::Appli> = match g {
                    Genre::Atelier => Box::new(Atelier::neuf(dernier())),
                    Genre::Code => Box::new(Code::neuf()),
                    Genre::Bibli => Box::new(Bibli::default()),
                };
                self.fen.ouvrir(app, ecran);
            }
        }
        if quitter {
            self.fermer();
        }
    }
    /// Ce que dit le serveur.
    pub fn recevoir(&mut self, m: ServerMsg) {
        let c = &mut self.commun;
        match m {
            ServerMsg::Machine(e) => {
                c.machine = e;
            }
            ServerMsg::Schemas { list } => {
                // Ce qui a change se relira.
                for f in &list {
                    if c.fiches.iter().any(|v| v.id == f.id && v.propos != f.propos) {
                        c.demandes.remove(&f.id);
                    }
                }
                c.fiches = list;
            }
            ServerMsg::Schema { id, ouvrage, propos } => {
                if let Some(o) = Ouvrage::lire(&ouvrage) {
                    let vignette = match c.schemas.remove(&id) {
                        Some(s) if *s.ouvrage == o => s.vignette,
                        _ => Vignette::de(&o),
                    };
                    c.schemas.insert(id, Schema { ouvrage: Arc::new(o), propos, vignette });
                }
            }
            _ => {}
        }
    }
}

// ---- Les fichiers ----

fn propre(nom: &str) -> String {
    let n: String = nom.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '-' }).collect();
    let n = n.trim().trim_matches('-').to_string();
    if n.is_empty() { "ouvrage".into() } else { n }
}
/// Garde un ouvrage dans son fichier ; son nom de fichier.
pub fn garder(nom: &str, o: &Ouvrage) -> Option<String> {
    let mut x = o.clone();
    x.ranger();
    std::fs::create_dir_all(DOSSIER).ok()?;
    let f = format!("{DOSSIER}/{}.{EXTENSION}", propre(nom));
    std::fs::write(&f, x.ecrire()).ok().map(|_| f)
}
fn dernier() -> Option<Ouvrage> {
    lire_fichier(&format!("{DOSSIER}/en cours.{EXTENSION}")).filter(|o| !o.vide())
}
pub fn lire_fichier(f: &str) -> Option<Ouvrage> {
    let l = std::fs::metadata(f).ok()?.len();
    if l > 1 << 20 {
        return None;
    }
    let b = std::fs::read(f).ok()?;
    if f.ends_with(".plan") { shared::science::Plan::lire(&b).map(|p| Ouvrage::de_plan(&p)) } else { Ouvrage::lire(&b) }
}
/// Les ouvrages gardes, puis les plans d'avant : leur nom, leur fichier.
pub fn gardes() -> Vec<(String, String)> {
    let mut l = Vec::new();
    for (d, e) in [(DOSSIER, EXTENSION), (crate::atelier::DOSSIER, "plan")] {
        let Ok(d) = std::fs::read_dir(d) else { continue };
        let mut x: Vec<(String, String)> = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == e)).filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p.to_str()?.to_string()))).collect();
        x.sort();
        l.extend(x);
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    /// Une main qui clique partout, tape et tire, dans les trois applications et a plusieurs tailles d'ecran : rien ne panique, chaque
    /// phrase est connue (`dit` le verifie), et tout ce qui se dessine a une place.
    #[test]
    fn on_peut_cliquer_partout() {
        let mut b = Bureau::default();
        let departs = at::departs();
        let list = departs.iter().enumerate().map(|(k, d)| Fiche { id: k as u32 + 1, auteur: "Léa".into(), categorie: d.categorie, genre: k as u8 % 3, description: d.description.into(), mien: k % 2 == 0, ..at::fiche(&d.ouvrage) }).collect();
        b.recevoir(ServerMsg::Schemas { list });
        for (k, d) in departs.iter().enumerate() {
            b.recevoir(ServerMsg::Schema { id: k as u32 + 1, ouvrage: d.ouvrage.ecrire(), propos: vec![Propos { auteur: "Tom".into(), quand: 1_700_000_000, genre: 1, texte: "Et sans aimant ?".into() }] });
        }
        let mut alea = 12345u64;
        let mut de = |n: u64| {
            alea = alea.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (alea >> 33) % n
        };
        let touches = [KeyCode::KeyZ, KeyCode::KeyC, KeyCode::KeyV, KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyT, KeyCode::KeyS, KeyCode::Escape, KeyCode::Enter, KeyCode::Tab, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::Delete, KeyCode::F1, KeyCode::Digit2, KeyCode::Space];
        let (mut n, mut t, mut vus) = (0usize, 0.0, HashSet::new());
        let debut = std::time::Instant::now();
        for (tour, ecran) in [(1280.0f32, 720.0f32), (1920.0, 1080.0), (640.0, 400.0), (2560.0, 1440.0)].into_iter().enumerate() {
            b.ecran = ecran;
            for quoi in 0..at::MACHINES.len() {
                b.recevoir(ServerMsg::Machine(EtatMachine { pos: [0; 3], quoi: quoi as u8, chassis: 3, watts: 50.0, vite: 1.0 + quoi as f32, travail: (quoi % 3 == 1).then(|| ("Roue".into(), 10.0, 100.0, 2)) }));
                b.commun.creatif = quoi % 2 == 0;
                b.ouvrir([0; 3], Some(departs[(quoi + 10 * tour) % departs.len()].ouvrage.clone()));
                b.commun.lancer = Some([Genre::Atelier, Genre::Code, Genre::Bibli][quoi % 3]);
                let mut inp = Input { mouse: (ecran.0 / 2.0, ecran.1 / 2.0), ..Default::default() };
                for _ in 0..220 {
                    inp.lmb_click = false;
                    inp.rmb_click = false;
                    (inp.scroll, inp.backspace) = (0.0, 0);
                    inp.pressed.clear();
                    inp.text.clear();
                    inp.keys.clear();
                    match de(12) {
                        0..=5 => {
                            inp.mouse = (de(ecran.0 as u64) as f32, de(ecran.1 as u64) as f32);
                            (inp.lmb, inp.lmb_click) = (true, true);
                        }
                        6 => (inp.rmb, inp.rmb_click) = (true, true),
                        7 => inp.scroll = de(5) as f32 - 2.0,
                        8 => {
                            inp.pressed.push(touches[de(touches.len() as u64) as usize]);
                            if de(2) == 0 {
                                inp.keys.insert(KeyCode::ControlLeft);
                            }
                        }
                        9 => inp.text.push_str(["a", "é(", "\"3 ", "zinc", "plus @ 1"][de(5) as usize]),
                        10 => inp.backspace = 1,
                        _ => inp.mouse = (inp.mouse.0 + de(80) as f32 - 40.0, inp.mouse.1 + de(80) as f32 - 40.0),
                    }
                    if de(3) == 0 {
                        (inp.lmb, inp.rmb) = (false, false);
                    }
                    t += 0.05;
                    b.image(&inp, ecran, t, 0.05);
                    n += 1;
                    if let Some(u) = &*b.dessin.borrow() {
                        assert!(u.v.len() < 3_000_000 && u.v.iter().step_by(7).all(|v| v.pos.iter().all(|x| x.is_finite())));
                    }
                    vus.extend(b.fen.l.last().filter(|_| b.ouvert).map(|f| format!("{:?}", f.app.genre())));
                    b.commun.envois.clear();
                    if !b.ouvert {
                        b.ouvrir([0; 3], None);
                    }
                }
            }
        }
        println!("{n} images en {:.1} s ; {vus:?}", debut.elapsed().as_secs_f64());
        assert_eq!(vus.len(), 3);
        b.fermer();
        let _ = std::fs::remove_dir_all("../target/essai-bureau");
    }
}
