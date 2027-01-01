//! Le bureau de l'atelier : ses trois applications, et ce qu'elles se passent (l'ouvrage que l'on monte, les schemas de la
//! bibliotheque, les messages au serveur, la machine devant laquelle on est).
use crate::batir::Atelier;
use crate::bibli::Bibli;
use crate::code::Code;
use crate::fenetres::{self as fe, Dessin, Fenetres, Memoire};
use crate::scene::Vignette;
use crate::ui::Ui;
use crate::Input;
use crate::mondiale::Mondiale;
use shared::ateliers::{self as at, Demande, EtatMachine, Fiche};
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
    /// Ce devant quoi l'on travaille de ses mains : un four, une enclume...
    Poste,
}
pub const APPLIS: [(Genre, &Dessin, &str); 3] = [(Genre::Atelier, &fe::CUBE, "Atelier"), (Genre::Code, &fe::CODE, "Code"), (Genre::Bibli, &fe::LIVRE, "Bibliothèque")];

/// Un schema que l'on a lu : ses cubes, sa vignette.
pub struct Schema {
    pub ouvrage: Arc<Ouvrage>,
    pub vignette: Vignette,
}

/// Le dossier des ouvrages gardes, et celui, plus ancien, des plans.
pub const DOSSIER: &str = if cfg!(test) { "../target/essai-bureau/ouvrages" } else { "ouvrages" };

/// Ce que les applications se passent.
#[derive(Default)]
pub struct Commun {
    pub envois: Vec<ClientMsg>,
    /// L'application que l'on veut ouvrir.
    pub lancer: Option<Genre>,
    pub curseur: u8,
    /// Echap a servi a une application.
    pub echap: bool,
    /// La bibliotheque mondiale ; elle s'ouvre avec le bureau.
    pub monde: Option<Mondiale>,
    pub schemas: HashMap<u32, Schema>,
    /// Le jeton du compte du joueur, s'il en a un.
    pub jeton: Option<String>,
    /// La machine devant laquelle on est.
    pub machine: EtatMachine,
    pub creatif: bool,
    pub inv: Vec<Option<Stack>>,
    /// Ce que l'atelier trouve autour : les tas, les coffres, les charrettes.
    pub autour: Vec<Stack>,
    /// Un ouvrage a ouvrir a l'atelier ; un schema a y monter.
    pub ouvrir: Option<Ouvrage>,
    pub monter: Option<(u32, Arc<Ouvrage>)>,
    /// Un schema dont on veut publier une version : son numero.
    pub ameliore: Option<u32>,
    /// La gravure d'un module que l'on ouvre dans Code, et celle qui en revient.
    pub a_ecrire: Option<([u8; 3], Gravure, u16, bool)>,
    pub ecrite: Option<([u8; 3], Gravure)>,
    /// Une phrase de la bibliotheque, a montrer un moment.
    pub avis: (String, f32),
    /// Le poste ouvert, tel que le serveur vient de le dire.
    pub poste: Option<shared::postes::Poste>,
    /// Ce que l'on a ouvert : un coffre, son sac, le comptoir d'un marchand.
    pub cases: Option<crate::postes::cases::Cases>,
    /// Les modeles des choses qu'il montre.
    pub vitrine: crate::postes::chose::Vitrine,
    /// Un objet du jeu dont on veut voir le schema.
    pub objet: Option<shared::items::Id>,
}

impl Commun {
    /// Toute la matiere sous la main : celle du sac, et celle d'autour.
    pub fn matieres(&self) -> Vec<Option<Stack>> {
        self.inv.iter().copied().chain(self.autour.iter().map(|s| Some(*s))).collect()
    }
    pub fn machine(&self) -> &'static at::Machine {
        &at::MACHINES[(self.machine.quoi as usize).min(at::MACHINES.len() - 1)]
    }
    pub fn machine_dite(&self) -> String {
        fe::mot(self.machine().nom)
    }
    /// Demande les cubes d'un schema une seule fois.
    pub fn lire(&mut self, id: u32) {
        if let Some(m) = &mut self.monde {
            m.lire(id);
        }
    }
    pub fn demander(&mut self, d: Demande) {
        if let Some(m) = &mut self.monde {
            m.demander(d);
        }
    }
    pub fn fiche(&self, id: u32) -> Option<&Fiche> {
        self.monde.as_ref()?.fiche(id)
    }
    /// Ce qui est arrive de la bibliotheque.
    fn relever(&mut self, dt: f32) {
        let Some(m) = &mut self.monde else { return };
        m.image(dt);
        if let Some(t) = m.avis.take() {
            self.avis = (t, 6.0);
        }
        // Une vignette ou deux par image : les autres attendent.
        for _ in 0..2 {
            let Some((id, o)) = m.arrives.pop_front() else { break };
            if self.schemas.get(&id).is_none_or(|s| *s.ouvrage != o) {
                let vignette = Vignette::de(&o);
                self.schemas.insert(id, Schema { ouvrage: Arc::new(o), vignette });
            }
        }
        if self.schemas.len() > 400 {
            let ici: HashSet<u32> = m.fiches.iter().map(|f| f.id).collect();
            self.schemas.retain(|id, _| ici.contains(id) || { m.oublier(*id); false });
        }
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
        match &mut self.commun.monde {
            Some(m) => m.reessayer(),
            m => *m = Some(Mondiale::neuve(if cfg!(test) { "http://127.0.0.1:9".into() } else { crate::plat::annuaire() }, self.commun.jeton.clone(), BIBLIOTHEQUE.into())),
        }
        if !self.fen.devant(Genre::Atelier) {
            let mut a = atelier();
            a.pour_machine(self.commun.machine());
            self.fen.ouvrir(Box::new(a), ecran);
        }
        if let Some(o) = en_main {
            self.commun.ouvrir = Some(o);
        }
    }
    /// On se met devant un poste : sa fenetre seule, les autres rangees.
    pub fn ouvrir_poste(&mut self, pos: [i32; 3], p: shared::postes::Poste) {
        let ecran = if self.ecran.0 > 1.0 { self.ecran } else { (1280.0, 720.0) };
        (self.ouvert, self.pos) = (true, pos);
        (self.commun.poste, self.commun.cases) = (Some(p), None);
        self.montrer_l_etal(ecran);
    }
    /// On ouvre un coffre, son sac, l'etal d'un marchand...
    pub fn ouvrir_cases(&mut self, kind: shared::proto::WindowKind, bloc: shared::blocks::B, mob: u32) {
        let ecran = if self.ecran.0 > 1.0 { self.ecran } else { (1280.0, 720.0) };
        self.ouvert = true;
        (self.commun.poste, self.commun.cases) = (None, Some(crate::postes::cases::Cases::neuves(kind, bloc, mob)));
        self.montrer_l_etal(ecran);
    }
    fn montrer_l_etal(&mut self, ecran: (f32, f32)) {
        self.fen.l.retain(|f| f.app.genre() != Genre::Poste);
        self.fen.l.iter_mut().for_each(|f| f.rangee = true);
        self.fen.ouvrir(Box::new(crate::postes::Etal::default()), ecran);
    }
    /// Le serveur, ou le jeu, a referme ce que l'on avait ouvert.
    pub fn oublier_les_cases(&mut self) {
        if self.commun.cases.take().is_some() {
            self.ouvert = false;
            self.fen.l.retain(|f| f.app.genre() != Genre::Poste);
            self.fen.mem = Memoire::default();
            *self.dessin.borrow_mut() = None;
        }
    }
    pub fn fermer(&mut self) {
        if self.commun.cases.is_some() {
            self.oublier_les_cases();
            self.commun.envois.push(ClientMsg::CloseWindow);
            return;
        }
        self.ouvert = false;
        if let Some(p) = self.commun.poste.take() {
            self.fen.l.retain(|f| f.app.genre() != Genre::Poste);
            self.fen.mem = Memoire::default();
            *self.dessin.borrow_mut() = None;
            self.commun.envois.push(ClientMsg::Poste { pos: p.pos(), geste: shared::postes::Geste::Quitter });
            return;
        }
        self.fen.mem = Memoire::default();
        *self.dessin.borrow_mut() = None;
        if let Some(a) = self.fen.app(Genre::Atelier).and_then(|a| a.en_atelier()) {
            a.quitter();
            garder_en_cours(&a.fichier());
        }
        if let Some(m) = &self.commun.monde {
            m.garder();
        }
        self.commun.envois.push(ClientMsg::Ouvrage { pos: self.commun.machine.pos, ordre: shared::ateliers::Ordre::Quitter });
    }
    /// On change de monde : rien ne se dit plus au serveur d'avant.
    pub fn ferme_net(&mut self) {
        if self.ouvert {
            self.fermer();
        }
        let c = &mut self.commun;
        c.machine = Default::default();
        c.envois.clear();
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
        self.commun.relever(dt);
        let (ui, quitter) = self.fen.image(inp, ecran, t, dt, &mut self.commun);
        *self.dessin.borrow_mut() = Some(ui);
        let c = &mut self.commun;
        if c.ouvrir.is_some() || c.monter.is_some() || c.ecrite.is_some() {
            c.lancer = Some(Genre::Atelier);
        }
        if c.objet.is_some() {
            c.lancer = Some(Genre::Bibli);
        }
        if c.a_ecrire.is_some() {
            c.lancer = Some(Genre::Code);
        }
        if let Some(g) = c.lancer.take() {
            if !self.fen.devant(g) {
                let app: Box<dyn fe::Appli> = match g {
                    Genre::Atelier => Box::new(atelier()),
                    Genre::Code => Box::new(Code::neuf()),
                    Genre::Bibli => Box::new(Bibli::default()),
                    Genre::Poste => return,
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
        if let ServerMsg::Machine(e) = m {
            self.commun.machine = e;
        }
    }
}

// ---- Les fichiers ----

fn propre(nom: &str) -> String {
    let n: String = nom.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '-' }).collect();
    let n = n.trim().trim_matches('-').to_string();
    if n.is_empty() { "ouvrage".into() } else { n }
}
/// Ce que l'on garde de l'atelier.
pub enum Fichier {
    /// Son propre ouvrage.
    Ouvrage(Ouvrage),
    /// Un schema : il se monte a la main avant qu'une machine le fasse.
    Schema(Ouvrage),
    /// Un montage en cours : le numero du schema dans la bibliotheque, le schema, ce qui est deja pose.
    Montage(u32, Arc<Ouvrage>, Ouvrage),
}
/// Ce que l'on garde de la bibliotheque mondiale.
const BIBLIOTHEQUE: &str = if cfg!(test) { "../target/essai-bureau/bibliotheque" } else { "bibliotheque" };
const EXTENSIONS: [&str; 3] = ["ouvrage", "schema", "montage"];
/// Garde dans un fichier ; son nom.
pub fn garder_fichier(nom: &str, f: &Fichier) -> Option<String> {
    let octets = |o: &Ouvrage| {
        let mut x = o.clone();
        x.ranger();
        x.ecrire()
    };
    let (e, v) = match f {
        Fichier::Ouvrage(o) => (0, octets(o)),
        Fichier::Schema(o) => (1, octets(o)),
        Fichier::Montage(id, s, o) => {
            let s = octets(s);
            (2, [&id.to_le_bytes()[..], &(s.len() as u32).to_le_bytes(), &s, &octets(o)].concat())
        }
    };
    std::fs::create_dir_all(DOSSIER).ok()?;
    let f = format!("{DOSSIER}/{}.{}", propre(nom), EXTENSIONS[e]);
    std::fs::write(&f, v).ok().map(|_| f)
}
pub fn lire_fichier(f: &str) -> Option<Fichier> {
    if std::fs::metadata(f).ok()?.len() > 1 << 20 {
        return None;
    }
    let b = std::fs::read(f).ok()?;
    match f.rsplit('.').next()? {
        "plan" => shared::science::Plan::lire(&b).map(|p| Fichier::Ouvrage(Ouvrage::de_plan(&p))),
        "schema" => Ouvrage::lire(&b).map(Fichier::Schema),
        "montage" => {
            let n = |k: usize| Some(u32::from_le_bytes(b.get(k..k + 4)?.try_into().ok()?));
            let fin = 8usize.checked_add(n(4)? as usize)?;
            let (s, o) = (Ouvrage::lire(b.get(8..fin)?)?, Ouvrage::lire(b.get(fin..)?)?);
            (s.dims == o.dims && s.pas == o.pas).then(|| Fichier::Montage(n(0).unwrap_or(0), Arc::new(s), o))
        }
        _ => Ouvrage::lire(&b).map(Fichier::Ouvrage),
    }
}
const EN_COURS: &str = "en cours";
fn garder_en_cours(f: &Fichier) {
    if garder_fichier(EN_COURS, f).is_some() {
        // Il n'y en a qu'un a la fois.
        let ici = match f { Fichier::Ouvrage(_) => 0, Fichier::Schema(_) => 1, Fichier::Montage(..) => 2 };
        for (_, e) in EXTENSIONS.iter().enumerate().filter(|x| x.0 != ici) {
            let _ = std::fs::remove_file(format!("{DOSSIER}/{EN_COURS}.{e}"));
        }
    }
}
/// L'atelier, avec ce que l'on y faisait la derniere fois.
fn atelier() -> Atelier {
    let mut a = Atelier::neuf(None);
    if let Some(f) = EXTENSIONS.iter().find_map(|e| lire_fichier(&format!("{DOSSIER}/{EN_COURS}.{e}"))) {
        if !matches!(&f, Fichier::Ouvrage(o) | Fichier::Schema(o) if o.vide()) {
            a.ouvrir_fichier(f);
        }
    }
    a
}
/// Les ouvrages gardes, puis les plans d'avant : leur nom, leur fichier.
pub fn gardes() -> Vec<(String, String)> {
    let mut l = Vec::new();
    for (d, e) in [(DOSSIER, &EXTENSIONS[..]), (crate::atelier::DOSSIER, &["plan"])] {
        let Ok(d) = std::fs::read_dir(d) else { continue };
        let mut x: Vec<(String, String)> = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| e.iter().any(|e| x == *e))).filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p.to_str()?.to_string()))).collect();
        x.sort();
        l.extend(x);
    }
    l
}

// ---- Ce que l'on a monte ou dessine de ses mains : une machine peut le refaire ----

fn cle_de(o: &Ouvrage) -> u64 {
    let mut x = o.clone();
    x.nom.clear();
    x.ranger();
    x.cle()
}
fn fichier_des_montes() -> String {
    format!("{DOSSIER}/montes.txt")
}
fn montes() -> std::sync::MutexGuard<'static, Option<HashSet<u64>>> {
    static MONTES: std::sync::Mutex<Option<HashSet<u64>>> = std::sync::Mutex::new(None);
    let mut m = MONTES.lock().unwrap_or_else(|e| e.into_inner());
    if m.is_none() {
        *m = Some(std::fs::read_to_string(fichier_des_montes()).unwrap_or_default().lines().filter_map(|l| u64::from_str_radix(l.trim(), 16).ok()).collect());
    }
    m
}
pub fn deja_monte(o: &Ouvrage) -> bool {
    let k = cle_de(o);
    montes().as_ref().is_some_and(|m| m.contains(&k))
}
pub fn retenir_monte(o: &Ouvrage) {
    use std::io::Write;
    let k = cle_de(o);
    if montes().as_mut().is_some_and(|m| m.insert(k)) {
        let _ = std::fs::create_dir_all(DOSSIER);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(fichier_des_montes()) {
            let _ = writeln!(f, "{k:016x}");
        }
    }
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
        b.commun.monde = Some(Mondiale::d_essai(BIBLIOTHEQUE.into()));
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
                b.recevoir(ServerMsg::Machine(EtatMachine { pos: [0; 3], quoi: quoi as u8, chassis: 3, watts: 50.0, feu: 0.0, vite: 1.0 + quoi as f32, travail: (quoi % 3 == 1).then(|| ("Roue".into(), 10.0, 100.0, 2)) }));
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
