//! L'application « Atelier » : un terrain de papier millimetre ou l'on batit cube par cube, comme dans le jeu, quelque chose qui sera
//! tout petit ou tres grand. Deux facons de faire : « Batir », on vole au-dessus du terrain, on pose et l'on casse comme dans le monde ;
//! « Souris », on tourne autour de l'ouvrage et l'on se sert d'outils (boite, trait, cylindre, boule, seau, choix).
use crate::bureau::{self, Commun, Genre as App};
use crate::fenetres::{self as fe, dedans, ligne, mot, mots, num, teintes::*, Appli, Dessin, Genre, Gui, Ligne, Rect};
use crate::scene::{self, longueur, Ebauche, Maillage, Oeil, Vise};
use crate::vues::{Demande, Lot};
use essai::{Bilan, Borne, Essai, P3};
use glam::Vec3;
use shared::ateliers as at;
use shared::science::taille;
use shared::science::geometrie::FACES;
use shared::science::matieres::{self, Nature};
use shared::science::ouvrage::{Etape, Ouvrage, COTE_MAX, ETAPES_MAX};
use shared::science::plan::*;
use shared::sortes;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use winit::keyboard::KeyCode;

pub mod essai;
mod panneaux;
pub use panneaux::{bureau_nu, bureau_nu as nu};
/// Ce que la bibliotheque reprend des panneaux.
pub mod panneaux_utiles {
    pub use super::panneaux::{duree, kilos};
}

/// Les diametres et les epaisseurs que l'on choisit (um), ceux d'un film et d'une gravure (nm), le cuivre d'une carte (um).
const MESURES: [u16; 18] = [20, 50, 100, 200, 300, 500, 800, 1000, 1500, 2000, 3000, 5000, 8000, 10000, 20000, 40000, 50000, 62500];
const FILMS: [u16; 14] = [10, 20, 50, 100, 200, 300, 500, 800, 1000, 2000, 5000, 10000, 20000, 50000];
const TRAITS: [u16; 19] = [13, 20, 28, 40, 65, 90, 130, 250, 1000, 1500, 2000, 3000, 4000, 5000, 6000, 8000, 10_000, 20_000, 40_000];
const CUIVRES: [u16; 4] = [18, 35, 70, 105];
pub const FACES_DITES: [&str; 6] = ["Est", "Ouest", "Haut", "Bas", "Sud", "Nord"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outil {
    Pinceau,
    Gomme,
    Boite,
    Trait,
    Cylindre,
    Boule,
    Seau,
    Pipette,
    Choix,
}
const OUTILS: [(Outil, &Dessin, &str, &str); 9] = [
    (Outil::Pinceau, &fe::CRAYON, "Pinceau (P) : poser un cube", "P"),
    (Outil::Gomme, &fe::GOMME, "Gomme (G) : enlever un cube", "G"),
    (Outil::Boite, &fe::BOITE, "Boîte (B) : d'un coin à l'autre", "B"),
    (Outil::Trait, &fe::TRAIT, "Trait (T) : d'un cube à un autre", "T"),
    (Outil::Cylindre, &fe::PIVOT, "Cylindre (C) : du centre au bord, une roue, un tuyau", "C"),
    (Outil::Boule, &fe::PLUS, "Boule (O) : du centre au bord", "O"),
    (Outil::Seau, &fe::SEAU, "Seau (R) : change la matière de tout ce qui se touche", "R"),
    (Outil::Pipette, &fe::PIPETTE, "Pipette (I) : prend la matière d'un cube", "I"),
    (Outil::Choix, &fe::CHOIX, "Choix (S) : pour copier, déplacer, tourner", "S"),
];

/// Ce qui se defait d'un coup.
enum Geste {
    /// Le rang de chaque cube, ce qu'il etait (corps, etape), ce qu'il est devenu.
    Cubes(Vec<(u32, [u8; 4])>),
    /// Tout l'ouvrage, quand son terrain, ses etapes ou ses liaisons changent.
    Tout(Box<Ouvrage>),
}

/// Un schema que l'on suit : les cubes qui manquent se voient en transparence.
pub struct Guide {
    pub id: u32,
    pub s: Arc<Ouvrage>,
    pub etape: usize,
    fantome: Maillage,
    /// Ce qui viendra apres : les autres couches, les autres etapes.
    suite: Maillage,
    /// La couche ou l'on en est : comme sur une notice, on monte de bas en haut, une couche a la fois.
    couche: usize,
    /// Ce qui manque : dans cette couche, dans cette etape, dans tout.
    ici: usize,
    manque: usize,
    reste: usize,
    /// Ce que le sac permet encore de poser ; None : on cree sans compter.
    reserve: Option<at::Reserve>,
}
impl Guide {
    /// Le corps que cette case attend maintenant ; None s'il n'y a rien a y poser.
    fn attend(&self, o: &Ouvrage, p: P3) -> Option<Corps> {
        let i = o.dedans(p)?;
        (p[1] as usize == self.couche && self.s.quand[i] as usize == self.etape && o.corps_de(i) != self.s.corps_de(i)).then(|| self.s.corps_de(i).copied()).flatten()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Modale {
    Neuf,
    Ouvrir,
    Taille,
    Publier,
    Touches,
}
/// Ce que l'on ecrit dans une fenetre de dialogue.
#[derive(Default)]
struct Saisie {
    nom: String,
    pas: u32,
    dims: [i32; 3],
    texte: String,
    categorie: usize,
    genre: usize,
    fichiers: Vec<(String, String)>,
    cherche: String,
    modeles: bool,
}

pub struct Atelier {
    pub o: Ouvrage,
    oeil: Oeil,
    /// On vole au-dessus du terrain, la souris est a la vue.
    pub vole: bool,
    outil: Outil,
    barre: [Corps; 9],
    case: usize,
    /// Le sens d'une dalle, d'une pente : choisi par le joueur (X), ou donne par la face visee.
    sens_libre: bool,
    /// Montrer l'ouvrage fini, lisse, des qu'on cesse de poser (L) ; et cette peau, calculee a part.
    lisse: bool,
    peau: crate::fond::Fond<(u64, bool, usize, Option<usize>), Vec<Lot>>,
    version: u64,
    calme: f32,
    etape: usize,
    miroir: [bool; 3],
    /// La couche ou l'on travaille : rien ne se voit au-dessus.
    couche: Option<usize>,
    /// Ne montrer que jusqu'a l'etape en cours.
    jusqua: bool,
    depart: Option<Vise>,
    choix: Option<(P3, P3)>,
    copie: Vec<(P3, Corps, u8)>,
    passe: Vec<Geste>,
    futur: Vec<Geste>,
    trait_: Vec<(u32, [u8; 4])>,
    mailles: Maillage,
    sol: Option<Lot>,
    repete: f32,
    onglet: usize,
    cherche: String,
    famille: usize,
    bilan: Bilan,
    attend: f32,
    calcul: Option<Receiver<Bilan>>,
    essai: Option<Essai>,
    volts: f32,
    /// Les deux bornes du banc (rangs dans `bilan.bornes`).
    entre: [usize; 2],
    exemplaires: i32,
    pub guide: Option<Guide>,
    modale: Option<Modale>,
    saisie: Saisie,
    message: (String, f32),
    /// Le schema dont celui-ci est une version amelioree.
    de: Option<u32>,
    /// Ce n'est qu'un schema, venu de la bibliotheque ou d'un fichier : il se monte a la main avant qu'une machine le refasse.
    pub plan: bool,
    copie_plan: bool,
    /// Le schema que l'on vient de finir de monter.
    monte: Option<u32>,
    /// Le sac du joueur, tel qu'on l'a compte.
    sac: Vec<Option<shared::items::Stack>>,
    creatif: bool,
    souris: (f32, f32),
    /// La couche vient de se finir : la main se leve avant de poser la suivante.
    pause: bool,
    /// A-t-il change depuis qu'on l'a garde ?
    change: bool,
    /// Le module choisi : ses liaisons, son circuit.
    module: Option<[u8; 3]>,
    parle: usize,
}

fn corps_de_depart() -> [Corps; 9] {
    ["fer", "cuivre", "acier", "laiton", "caoutchouc", "chene", "verre", "porcelaine", "silicium_p_leger"].map(|m| Corps::massif(matieres::rang(m).unwrap_or(2)))
}

impl Atelier {
    pub fn neuf(o: Option<Ouvrage>) -> Atelier {
        let mut a = Atelier {
            o: Ouvrage::neuf("", PAS, [32, 24, 32]),
            oeil: Oeil::devant([32, 24, 32]),
            vole: false,
            outil: Outil::Pinceau,
            barre: corps_de_depart(),
            case: 0,
            sens_libre: true,
            lisse: true,
            peau: Default::default(),
            version: 0,
            calme: 0.0,
            etape: 0,
            miroir: [false; 3],
            couche: None,
            jusqua: false,
            depart: None,
            choix: None,
            copie: Vec::new(),
            passe: Vec::new(),
            futur: Vec::new(),
            trait_: Vec::new(),
            mailles: Maillage::default(),
            sol: None,
            repete: 0.0,
            onglet: 0,
            cherche: String::new(),
            famille: 0,
            bilan: Bilan::default(),
            attend: 0.0,
            calcul: None,
            essai: None,
            volts: 0.35,
            entre: [0, 1],
            exemplaires: 1,
            guide: None,
            modale: None,
            saisie: Saisie::default(),
            message: Default::default(),
            de: None,
            plan: false,
            copie_plan: false,
            monte: None,
            sac: Vec::new(),
            creatif: false,
            souris: (0.0, 0.0),
            pause: false,
            change: false,
            module: None,
            parle: 0,
        };
        if let Some(o) = o {
            a.charger(o);
        } else {
            a.tout_refaire();
        }
        a
    }
    /// Un terrain vide prend l'echelle de la machine devant laquelle on est.
    pub fn pour_machine(&mut self, m: &at::Machine) {
        if self.o.vide() && self.o.pas < m.fin || self.o.vide() && self.o.pas as u64 * 16 > m.grand {
            let d = m.cote_max(m.defaut).min(32);
            self.charger(Ouvrage::neuf("", m.defaut, [d, d.min(24), d]));
        }
    }
    /// Batir en volant, ou revenir a la souris.
    fn voler(&mut self, vole: bool) {
        self.depart = None;
        if vole != self.vole {
            self.vole = vole;
            if vole { self.oeil.a_pied(self.o.dims, self.guide.as_ref().and_then(|g| g.s.bornes()).or_else(|| self.o.bornes())) } else { self.oeil.se_poser(self.o.dims) }
        }
    }
    pub fn quitter(&mut self) {
        self.voler(false);
        self.essai = None;
    }
    pub fn charger(&mut self, o: Ouvrage) {
        self.voler(false);
        self.o = o;
        self.oeil = Oeil::devant(self.o.dims);
        self.etape = self.o.etapes.len().saturating_sub(1);
        (self.passe, self.futur, self.trait_) = Default::default();
        (self.guide, self.choix, self.depart, self.couche, self.essai, self.de, self.module, self.plan) = Default::default();
        (self.change, self.jusqua, self.modale) = (false, false, None);
        self.tout_refaire();
    }
    /// Les maillages, le sol et le bilan se refont.
    fn tout_refaire(&mut self) {
        (self.version, self.calme) = (self.version + 1, 9.0);
        self.mailles.tout(&self.o);
        self.sol = Some(scene::lot(scene::terrain(self.o.dims, self.o.dims.iter().any(|d| *d > N))));
        if let Some(g) = &mut self.guide {
            g.fantome.tout(&g.s);
            g.suite.tout(&g.s);
        }
        self.etape = self.etape.min(self.o.etapes.len().saturating_sub(1));
        self.attend = 0.01;
        self.compter();
    }
    fn dire(&mut self, t: String) {
        self.message = (t, 6.0);
    }
    pub fn corps(&self) -> Corps {
        self.barre[self.case]
    }

    // ---- Changer l'ouvrage ----

    /// Pose (ou enleve) un corps dans une case ; ce que le miroir ajoute avec.
    fn mettre(&mut self, p: P3, c: Option<Corps>) {
        let d = self.o.dims;
        for m in 0..8usize {
            if (0..3).any(|k| m >> k & 1 == 1 && !self.miroir[k]) {
                continue;
            }
            let q: P3 = std::array::from_fn(|k| if m >> k & 1 == 1 { d[k] as i32 - 1 - p[k] } else { p[k] });
            let c = c.map(|c| (0..3).filter(|k| m >> k & 1 == 1).fold(c, |c, k| c.en(taille::miroir(c.taille, k)))).map(|c| Corps { axe: if c.forme == Forme::Aimant && m >> (c.axe / 2 % 3) & 1 == 1 { c.axe ^ 1 } else { c.axe }, ..c });
            self.une(q, c, self.etape as u8);
        }
    }
    /// Un seul cube. En montant un schema, quel que soit l'outil, seul le cube attendu se pose.
    fn une(&mut self, p: P3, c: Option<Corps>, etape: u8) {
        if self.guide.is_some() && c.is_some() { self.monter(p) } else { self.changer(p, c, etape) }
    }
    fn changer(&mut self, p: P3, c: Option<Corps>, etape: u8) {
        let Some(i) = self.o.dedans(p) else { return };
        let n = match c {
            None => 0,
            Some(c) => match self.o.numero(c) {
                Some(n) => n,
                None => {
                    self.dire(mot("Trop de matières et de formes différentes : au plus 240."));
                    return;
                }
            },
        };
        let etape = if n == 0 { 0 } else { etape };
        let avant = [self.o.cases[i], self.o.quand[i]];
        if avant == [n, etape] || n != 0 && avant[0] == n {
            return;
        }
        (self.o.cases[i], self.o.quand[i]) = (n, etape);
        self.trait_.push((i as u32, [avant[0], avant[1], n, etape]));
        self.touche(i);
    }
    /// Ce cube a change : ce qui le montre se refait.
    fn touche(&mut self, i: usize) {
        let p = self.o.p(i);
        (self.version, self.calme) = (self.version + 1, 0.0);
        self.mailles.change(&self.o, p);
        if let Some(g) = &mut self.guide {
            g.fantome.change(&g.s, p);
        }
        (self.attend, self.change) = (0.35, true);
    }
    /// La fin d'un geste : il se defera d'un coup.
    fn finir(&mut self) {
        if !self.trait_.is_empty() {
            self.plan &= !self.o.vide();
            let t = std::mem::take(&mut self.trait_);
            self.retenir(Geste::Cubes(t));
            self.compter();
        }
    }
    fn retenir(&mut self, g: Geste) {
        self.passe.push(g);
        if self.passe.len() > 200 {
            self.passe.remove(0);
        }
        self.futur.clear();
        self.change = true;
        self.essai = None;
    }
    /// Avant de changer autre chose que des cubes.
    fn tout_retenir(&mut self) {
        self.finir();
        self.retenir(Geste::Tout(Box::new(self.o.clone())));
        self.attend = 0.35;
    }
    fn defaire(&mut self, refaire: bool) {
        self.finir();
        let Some(g) = (if refaire { self.futur.pop() } else { self.passe.pop() }) else { return };
        let envers = match g {
            Geste::Cubes(l) => {
                let voir = |x: &(u32, [u8; 4])| if refaire { (x.0 as usize, [x.1[2], x.1[3]]) } else { (x.0 as usize, [x.1[0], x.1[1]]) };
                let ordre: Vec<(usize, [u8; 2])> = if refaire { l.iter().map(voir).collect() } else { l.iter().rev().map(voir).collect() };
                for (i, v) in ordre {
                    (self.o.cases[i], self.o.quand[i]) = (v[0], v[1]);
                    self.touche(i);
                }
                Geste::Cubes(l)
            }
            Geste::Tout(o) => {
                let v = std::mem::replace(&mut self.o, *o);
                self.tout_refaire();
                Geste::Tout(Box::new(v))
            }
        };
        if refaire { self.passe.push(envers) } else { self.futur.push(envers) }
        (self.essai, self.change) = (None, true);
        self.compter();
    }

    // ---- Les outils ----

    /// Toutes les cases d'une forme entre deux cubes ; `f` : la face d'ou on la tire.
    fn trace(&self, a: P3, b: P3, f: usize) -> Vec<P3> {
        let mut v = Vec::new();
        let boite = |bas: P3, haut: P3, v: &mut Vec<P3>, bon: &dyn Fn(P3) -> bool| {
            for y in bas[1].max(0)..=haut[1].min(self.o.dims[1] as i32 - 1) {
                for z in bas[2].max(0)..=haut[2].min(self.o.dims[2] as i32 - 1) {
                    for x in bas[0].max(0)..=haut[0].min(self.o.dims[0] as i32 - 1) {
                        if bon([x, y, z]) {
                            v.push([x, y, z]);
                        }
                    }
                }
            }
        };
        let (bas, haut): (P3, P3) = (std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k])));
        match self.outil {
            Outil::Trait => {
                let n = (0..3).map(|k| (b[k] - a[k]).abs()).max().unwrap_or(0);
                for t in 0..=n {
                    v.push(std::array::from_fn(|k| a[k] + if n == 0 { 0 } else { ((b[k] - a[k]) as f32 * t as f32 / n as f32).round() as i32 }));
                }
            }
            Outil::Cylindre => {
                // Le rayon, dans le plan de la face ; l'epaisseur, le long de son axe.
                let axe = f / 2;
                let r2 = (0..3).filter(|k| *k != axe).map(|k| (b[k] - a[k]).pow(2)).sum::<i32>() as f32;
                let r = r2.sqrt() + 0.35;
                let e = r.ceil() as i32;
                let (mut bas, mut haut) = (a.map(|x| x - e), a.map(|x| x + e));
                (bas[axe], haut[axe]) = (a[axe].min(b[axe]), a[axe].max(b[axe]));
                boite(bas, haut, &mut v, &|p| (0..3).filter(|k| *k != axe).map(|k| (p[k] - a[k]).pow(2)).sum::<i32>() as f32 <= r * r);
            }
            Outil::Boule => {
                let r = ((0..3).map(|k| (b[k] - a[k]).pow(2)).sum::<i32>() as f32).sqrt() + 0.35;
                let e = r.ceil() as i32;
                boite(a.map(|x| x - e), a.map(|x| x + e), &mut v, &|p| (0..3).map(|k| (p[k] - a[k]).pow(2)).sum::<i32>() as f32 <= r * r);
            }
            _ => boite(bas, haut, &mut v, &|_| true),
        }
        v
    }
    /// Le seau : tout ce qui se touche et qui est du meme corps en change.
    fn seau(&mut self, p: P3) {
        if self.guide.is_some() {
            return self.verser(p);
        }
        let Some(i) = self.o.dedans(p) else { return };
        let avant = self.o.cases[i];
        if avant == 0 || self.o.corps_de(i) == Some(&self.corps()) {
            return;
        }
        let mut vus = vec![false; self.o.cases.len()];
        vus[i] = true;
        let mut file = vec![p];
        let c = self.corps();
        while let Some(p) = file.pop() {
            let quand = self.o.dedans(p).map_or(0, |i| self.o.quand[i]);
            self.une(p, Some(c), quand);
            for d in FACES {
                let q: P3 = std::array::from_fn(|k| p[k] + d[k]);
                if let Some(j) = self.o.dedans(q).filter(|j| !vus[*j] && self.o.cases[*j] == avant) {
                    vus[j] = true;
                    file.push(q);
                }
            }
        }
    }
    /// Le seau, en montant : les cubes attendus qui se touchent dans cette couche et sont du meme corps.
    fn verser(&mut self, p: P3) {
        let attend = |a: &Atelier, p: P3| a.guide.as_ref().and_then(|g| g.attend(&a.o, p));
        let Some(c) = attend(self, p) else { return };
        let mut file = vec![p];
        while let Some(p) = file.pop() {
            if attend(self, p) != Some(c) {
                continue;
            }
            self.monter(p);
            if attend(self, p).is_some() {
                // Plus de quoi en poser.
                return;
            }
            file.extend(FACES.iter().map(|d| std::array::from_fn::<i32, 3, _>(|k| p[k] + d[k])));
        }
    }
    fn bornes_du_choix(&self) -> Option<(P3, P3)> {
        self.choix.map(|(a, b)| (std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k]))))
    }
    fn copier(&mut self, couper: bool) {
        let Some((a, b)) = self.bornes_du_choix() else { return };
        self.copie.clear();
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                for x in a[0]..=b[0] {
                    if let Some((i, c)) = self.o.dedans([x, y, z]).and_then(|i| self.o.corps_de(i).map(|c| (i, *c))) {
                        self.copie.push(([x - a[0], y - a[1], z - a[2]], c, self.o.quand[i]));
                        if couper {
                            self.une([x, y, z], None, 0);
                        }
                    }
                }
            }
        }
        self.finir();
        self.copie_plan = self.plan;
        let n = self.copie.len().to_string();
        self.dire(mots("{} cubes copiés.", &[&n]));
    }
    fn coller(&mut self, ou: P3) {
        let l = self.copie.clone();
        let haut: P3 = std::array::from_fn(|k| l.iter().map(|c| c.0[k]).max().unwrap_or(0));
        for (p, c, _) in l {
            self.une(std::array::from_fn(|k| p[k] + ou[k]), Some(c), self.etape as u8);
        }
        self.plan |= self.copie_plan;
        self.finir();
        self.choix = Some((ou, std::array::from_fn(|k| ou[k] + haut[k])));
    }
    /// Tourne ce qu'on a copie d'un quart de tour autour de l'axe `k`, ou le renverse.
    fn tourner_la_copie(&mut self, k: usize, miroir: bool) {
        let haut: P3 = std::array::from_fn(|k| self.copie.iter().map(|c| c.0[k]).max().unwrap_or(0));
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        for (p, c, _) in &mut self.copie {
            let q = *p;
            if miroir {
                p[k] = haut[k] - q[k];
                *c = c.en(taille::miroir(c.taille, k));
                if c.forme == Forme::Aimant && c.axe as usize / 2 == k {
                    c.axe ^= 1;
                }
                continue;
            }
            (p[i], p[j]) = (haut[j] - q[j], q[i]);
            let tourne = |a: usize| if a / 2 == i { 2 * j + a % 2 } else if a / 2 == j { 2 * i + 1 - a % 2 } else { a };
            *c = c.en(taille::apres(c.taille, tourne));
            // Le sens d'un fil, d'une bobine, d'un aimant tourne avec ; un cube plein n'en a pas : ce champ dit d'ou il vient.
            if c.forme == Forme::Massif {
                continue;
            }
            let a = c.axe as usize;
            c.axe = if a / 2 == i { (2 * j + a % 2) as u8 } else if a / 2 == j { (2 * i + 1 - a % 2) as u8 } else { c.axe };
        }
    }

    // ---- Suivre un schema ----

    pub fn suivre(&mut self, id: u32, s: Arc<Ouvrage>) {
        self.garder_avant();
        let mut o = Ouvrage::neuf(&s.nom, s.pas, s.dims);
        (o.etapes, o.liaisons, o.gravures) = (s.etapes.clone(), s.liaisons.clone(), s.gravures.clone());
        self.charger(o);
        self.reprendre(id, s);
        // On batit comme dans le monde : en volant, clic droit pour poser, clic gauche pour casser.
        self.voler(true);
        self.s_approcher();
        self.dire(mot("Pose toi-même les cubes que tu vois en transparence, couche par couche."));
    }
    /// Devant le premier cube a poser, un peu au-dessus : on le vise deja.
    fn s_approcher(&mut self) {
        let Some(g) = &self.guide else { return };
        let ou = self.oeil.ou;
        let milieu = |i: usize| Vec3::from(g.s.p(i).map(|x| x as f32 + 0.5));
        let Some(p) = (0..g.s.cases.len()).filter(|i| g.attend(&self.o, g.s.p(*i).map(|x| x as i32)).is_some()).map(milieu).min_by(|a, b| a.distance_squared(ou).total_cmp(&b.distance_squared(ou))) else { return };
        let recul = Vec3::new(0.0, 5.0, 7.0);
        self.oeil.ou = p + recul;
        (self.oeil.lacet, self.oeil.tangage) = (0.0, -(recul.y / recul.z).atan());
        self.oeil.cible = p;
    }
    /// Ce que l'on faisait se garde avant que l'on ouvre autre chose.
    pub fn garder_avant(&mut self) {
        if self.change && (!self.o.vide() || self.guide.is_some()) {
            bureau::garder_fichier(&self.nom(), &self.fichier());
        }
    }
    /// Ce qui est sur le terrain, tel qu'il se garde : un ouvrage, un schema a monter, un montage en cours.
    pub fn fichier(&self) -> bureau::Fichier {
        match &self.guide {
            Some(g) => bureau::Fichier::Montage(g.id, g.s.clone(), self.o.clone()),
            None if self.plan => bureau::Fichier::Schema(self.o.clone()),
            None => bureau::Fichier::Ouvrage(self.o.clone()),
        }
    }
    pub fn ouvrir_fichier(&mut self, f: bureau::Fichier) {
        match f {
            bureau::Fichier::Ouvrage(o) => self.charger(o),
            bureau::Fichier::Schema(o) => {
                self.charger(o);
                self.plan = !bureau::deja_monte(&self.o);
            }
            bureau::Fichier::Montage(id, s, o) => {
                self.charger(o);
                self.reprendre(id, s);
            }
        }
    }
    /// Monter soi-meme le schema que l'on a sous les yeux.
    fn monter_ce_plan(&mut self) {
        let mut s = self.o.clone();
        s.ranger();
        let (id, change) = (self.de.unwrap_or(0), self.change);
        self.suivre(if change { 0 } else { id }, Arc::new(s));
    }
    /// Le montage, la ou il en est.
    fn reprendre(&mut self, id: u32, s: Arc<Ouvrage>) {
        self.guide = Some(Guide { id, s, etape: 0, fantome: Maillage::default(), suite: Maillage::default(), couche: 0, ici: 0, manque: 0, reste: 0, reserve: None });
        (self.outil, self.onglet, self.miroir) = (Outil::Pinceau, 1, [false; 3]);
        self.tout_refaire();
        // La vue ne montre que ce qui est deja bati jusqu'a cette couche : on pose toujours par le dessus.
        self.couche = self.guide.as_ref().map(|g| g.couche);
        self.mailles.tout(&self.o);
    }
    /// Ou en est le montage ; la couche finie, on passe a la suivante, puis a l'etape d'apres.
    fn compter(&mut self) {
        let Some(g) = &mut self.guide else { return };
        if g.s.dims != self.o.dims {
            self.guide = None;
            return;
        }
        let n = g.s.cases.len();
        let (mut etape, mut couche, mut ici, mut manque, mut reste) = (usize::MAX, usize::MAX, 0, 0, 0);
        for i in (0..n).filter(|i| g.s.cases[*i] != 0 && self.o.corps_de(*i) != g.s.corps_de(*i)) {
            let (e, y) = (g.s.quand[i] as usize, g.s.p(i)[1]);
            reste += 1;
            if e < etape {
                (etape, couche, manque) = (e, usize::MAX, 0);
            }
            if e > etape {
                continue;
            }
            manque += 1;
            if y < couche {
                (couche, ici) = (y, 0);
            }
            ici += (y == couche) as usize;
        }
        let avant = (g.etape, g.couche);
        (g.manque, g.reste, g.ici) = (manque, reste, ici);
        if reste == 0 {
            // Tout est pose, de ses mains : c'est maintenant son ouvrage.
            self.monte = Some(g.id);
            self.guide = None;
            bureau::retenir_monte(&self.o);
            (self.couche, self.onglet) = (None, ONGLET_FAIRE);
            self.mailles.tout(&self.o);
            self.dire(mot("Le montage est fini : tout est à sa place."));
            return;
        }
        (g.etape, g.couche) = (etape, couche);
        self.etape = etape.min(self.o.etapes.len().saturating_sub(1));
        if avant != (etape, couche) {
            g.fantome.tout(&g.s);
            g.suite.refaire(&g.s);
            if self.couche.is_some() {
                self.couche = Some(couche);
                self.mailles.tout(&self.o);
            }
        }
        self.peser();
    }
    /// Ce que le sac permet encore de poser.
    fn peser(&mut self) {
        let Some(g) = &mut self.guide else { return };
        g.reserve = (!self.creatif).then(|| at::Reserve::du_sac(&self.sac, &self.o, &g.s));
    }
    /// Pose le cube que le schema attend ici, s'il y en a un et si l'on a de quoi.
    fn monter(&mut self, p: P3) {
        let Some(g) = &mut self.guide else { return };
        let Some(c) = g.attend(&self.o, p) else { return };
        if let Some(r) = &mut g.reserve {
            if r.assez(&c) == Some(0) {
                let t = match r.puces.first().filter(|_| c.forme == Forme::Grave) {
                    Some(x) => mots("Il te faut d'abord {} × {}, à graver dans une autre machine.", &[&x.n.to_string(), &crate::redire(x.nom())]),
                    None => mots("Tu n'as plus de quoi poser ce cube : {}.", &[&mot(matieres::matiere(c.matiere).nom)]),
                };
                self.dire(t);
                return;
            }
            r.poser(&c);
        }
        if let Some(k) = self.barre.iter().position(|x| *x == c) {
            self.case = k;
        } else {
            self.barre[self.case] = c;
        }
        g.ici = g.ici.saturating_sub(1);
        // La couche finie, `finir` montrera la suivante.
        self.pause |= g.ici == 0;
        let e = self.etape as u8;
        self.changer(p, Some(c), e);
    }
    /// Ce qu'on vise en montant : le cube attendu, ou celui qui est deja la.
    fn viser_le_schema(&self, g: &Guide, d: Vec3) -> Option<Vise> {
        let haut = self.couche.unwrap_or(COTE_MAX) as i32;
        let forme = |p: P3| g.attend(&self.o, p).or_else(|| self.o.corps_en(p).copied()).map_or((0, 0), |c| c.taille);
        scene::viser(self.o.dims, forme, |p| p[1] <= haut && (g.attend(&self.o, p).is_some() || self.o.dedans(p).is_some_and(|i| self.o.cases[i] != 0)), self.oeil.ou, d).filter(|v| !v.sol)
    }

    // ---- Ce que l'on vise ----

    fn viser(&self, r: Rect, m: (f32, f32)) -> Option<Vise> {
        let d = if self.vole { self.oeil.regard() } else { scene::rayon(&self.oeil, r, m) };
        if let Some(v) = self.guide.as_ref().and_then(|g| self.viser_le_schema(g, d)) {
            return Some(v);
        }
        let haut = self.couche.unwrap_or(COTE_MAX) as i32;
        let forme = |p: P3| self.o.corps_en(p).map_or((0, 0), |c| c.taille);
        let voit = |p: P3| p[1] <= haut && self.o.dedans(p).is_some_and(|i| self.o.cases[i] != 0 && self.se_voit(i));
        let mut dims = self.o.dims;
        if let Some(c) = self.couche {
            // On travaille dans une couche : ce qu'on y touche est la case elle-meme.
            dims[1] = c + 1;
            let v = scene::viser(dims, forme, voit, self.oeil.ou, d);
            let bas = |v: &Vise| if v.sol { v.cube[1] } else { v.devant()[1] };
            return match v {
                Some(v) if !v.sol && v.cube[1] == haut => Some(v),
                Some(v) if bas(&v) == haut && !v.sol => Some(v),
                _ => {
                    // Le plan de la couche, dans le vide.
                    let t = (c as f32 - self.oeil.ou.y) / d.y;
                    let p = self.oeil.ou + d * t;
                    let q: P3 = [p.x.floor() as i32, haut, p.z.floor() as i32];
                    (t > 0.0 && self.o.dedans(q).is_some()).then_some(Vise { cube: q, face: 2, sol: true })
                }
            };
        }
        scene::viser(dims, forme, voit, self.oeil.ou, d)
    }
    /// Ce cube se montre-t-il, avec les etapes et la couche choisies ?
    fn se_voit(&self, i: usize) -> bool {
        !(self.jusqua && self.o.quand[i] as usize > self.etape)
    }

    /// La scene : le terrain, l'ouvrage, ce que l'on vise ; et ce qu'on y fait.
    fn scene(&mut self, g: &mut Gui, r: Rect) {
        let sur = g.sur(r) || self.vole;
        let libre = g.clavier && g.mem.focus == 0 && self.modale.is_none();
        self.bouger(g, r, sur, libre);
        let vise = if sur { self.viser(r, g.inp.mouse) } else { None };
        if sur && libre {
            if self.vole { self.batir(g, vise) } else { self.manier(g, r, vise) }
        }
        if !g.inp.lmb && !g.inp.rmb {
            self.finir();
        }
        // Les maillages.
        let (jusqua, etape, couche) = (self.jusqua, self.etape, self.couche);
        let o = &self.o;
        let tourne = self.essai.as_ref().map(|e| e.rotations()).unwrap_or_default();
        let gros = o.agrandi().filter(|k| *k > 1).is_some();
        let bouge = |i: usize| !gros && !tourne.is_empty() && tourne.contains_key(&o.p(i).map(|x| (x / N) as i32));
        let voir = |i: usize| !(jusqua && o.quand[i] as usize > etape) && couche.is_none_or(|c| o.p(i)[1] <= c) && !bouge(i);
        let mut lots: Vec<Lot> = self.sol.iter().cloned().collect();
        // Des que la main s'arrete, l'ouvrage se montre tel qu'il sera : d'un seul tenant.
        self.calme += g.dt;
        let cle = (self.version, jusqua, if jusqua { etape } else { 0 }, couche);
        let voulu = self.lisse && self.calme > 1.2 && tourne.is_empty();
        if voulu && matches!(self.peau.deja(&cle), Err(false)) {
            let mut o = o.clone();
            (0..o.cases.len()).filter(|i| !voir(*i)).collect::<Vec<_>>().into_iter().for_each(|i| o.cases[i] = 0);
            self.peau.demande(&cle, move || vec![scene::lot(scene::fini(&o, &|_| true))]);
        }
        match self.peau.deja(&cle) {
            Ok(l) if voulu => lots.extend(l.iter().cloned()),
            _ => lots.extend(self.mailles.lots(o, &voir, None)),
        }
        let (mut vif, mut clair, mut dessus) = (Vec::new(), Vec::new(), Vec::new());
        // Au banc : les arbres tournent vraiment.
        if !gros {
            for (m, (axe, centre, angle)) in &tourne {
                let (p, c) = scene::mailler(o, m.map(|x| x as usize), &|i| !(jusqua && o.quand[i] as usize > etape), None);
                let (s, co) = (*angle as f32).sin_cos();
                let (i, j) = ((axe + 1) % 3, (axe + 2) % 3);
                let mi = centre.map(|x| x as f32 * N as f32);
                let tour = |mut v: crate::gfx::Vtx| {
                    let (a, b) = (v.pos[i] - mi[i], v.pos[j] - mi[j]);
                    (v.pos[i], v.pos[j]) = (mi[i] + a * co - b * s, mi[j] + a * s + b * co);
                    v
                };
                vif.extend(p.into_iter().map(tour));
                clair.extend(c.into_iter().map(tour));
            }
        }
        if let Some(gu) = self.guide.as_mut().filter(|gu| gu.s.dims == o.dims) {
            let (s, e) = (gu.s.clone(), gu.etape);
            let y = gu.couche;
            let manque = |i: usize| s.quand[i] as usize == e && s.cases[i] != 0 && s.p(i)[1] == y && o.corps_de(i) != s.corps_de(i);
            lots.extend(gu.suite.lots(&s, &|i| !manque(i) && s.cases[i] != 0 && o.corps_de(i) != s.corps_de(i), Some(Ebauche::PlusTard)));
            lots.extend(gu.fantome.lots(&s, &manque, Some(Ebauche::APoser)));
        }
        let e = (self.oeil.loin * 0.0016).clamp(0.012, 0.12);
        let boite = |p: P3, q: P3| (Vec3::from(p.map(|x| x as f32)), Vec3::from(q.map(|x| x as f32 + 1.0)));
        if let Some(c) = self.couche {
            // Le papier de cette couche.
            let y = c as f32 + 0.004;
            let d = o.dims.map(|x| x as f32);
            scene::boite(&mut clair, Vec3::new(0.0, y - 0.003, 0.0), Vec3::new(d[0], y, d[2]), [0.55, 0.75, 1.0, 0.10]);
            scene::aretes(&mut dessus, Vec3::new(0.0, y, 0.0), Vec3::new(d[0], y, d[2]), e * 0.7, [0.45, 0.7, 1.0, 0.8]);
        }
        let mut dit = None;
        if let Some(v) = vise.filter(|_| self.essai.is_none()) {
            let pose = self.vole || matches!(self.outil, Outil::Pinceau | Outil::Boite | Outil::Trait | Outil::Cylindre | Outil::Boule);
            let q = self.la_case(&v, pose);
            if let (Some(d), false) = (self.depart, self.vole) {
                let a = self.la_case(&d, pose);
                let l = if self.outil == Outil::Choix { Vec::new() } else { self.trace(a, q, d.face) };
                let (bas, haut) = l.iter().fold((a, a), |(b, h), p| (std::array::from_fn(|k| b[k].min(p[k])), std::array::from_fn(|k| h[k].max(p[k]))));
                let (bas, haut) = if l.is_empty() { (std::array::from_fn(|k| a[k].min(q[k])), std::array::from_fn(|k| a[k].max(q[k]))) } else { (bas, haut) };
                if l.len() < 4000 {
                    let x = self.corps_pose(&d);
                    let c = crate::pieces::teinte(&x).map(|x| x as f32 / 255.0);
                    for p in &l {
                        scene::forme(&mut clair, boite(*p, *p).0, x.taille, [c[0], c[1], c[2], 0.55]);
                    }
                }
                let (x, y) = boite(bas, haut);
                scene::aretes(&mut dessus, x, y, e, [1.0, 0.85, 0.3, 1.0]);
                dit = Some((bas, haut));
            } else {
                let (a, b) = boite(q, q);
                let attendu = self.guide.as_ref().map(|g| g.attend(&self.o, q));
                if pose && (self.vole && !v.sol || !self.vole) && self.o.dedans(q).is_some() && attendu != Some(None) {
                    let x = attendu.flatten().unwrap_or(self.corps_pose(&v));
                    let c = crate::pieces::teinte(&x).map(|x| x as f32 / 255.0);
                    scene::forme(&mut clair, a, x.taille, [c[0], c[1], c[2], 0.35]);
                }
                if !v.sol {
                    let (a, b) = boite(v.cube, v.cube);
                    scene::aretes(&mut dessus, a - 0.01, b + 0.01, e, if self.outil == Outil::Gomme && !self.vole { [1.0, 0.35, 0.3, 1.0] } else { [0.05, 0.05, 0.06, 1.0] });
                } else {
                    scene::aretes(&mut dessus, a, b, e, [0.25, 0.5, 0.95, 1.0]);
                }
            }
        }
        if let Some((a, b)) = self.bornes_du_choix() {
            let (a, b) = boite(a, b);
            scene::aretes(&mut dessus, a - 0.03, b + 0.03, e * 1.2, [1.0, 0.75, 0.2, 1.0]);
        }
        if let Some(m) = self.module.filter(|_| self.onglet == 2) {
            let a = Vec3::from(m.map(|x| x as f32 * N as f32));
            scene::aretes(&mut dessus, a, a + N as f32, e * 1.2, [0.95, 0.5, 0.2, 1.0]);
        }
        // Les bornes que le banc relie.
        if self.onglet == 3 {
            for (k, rgb) in [(0, [0.95, 0.3, 0.25, 1.0]), (1, [0.3, 0.55, 1.0, 1.0])] {
                if let Some((m, f)) = self.bilan.bornes.get(self.entre[k]) {
                    let n = (N as f32) * o.agrandi().map_or(1.0, |k| 1.0 / k as f32);
                    let a = Vec3::from(m.map(|x| x as f32)) * n;
                    let d = Vec3::from(FACES[*f].map(|x| x as f32));
                    let mi = a + n / 2.0 + d * (n / 2.0 + 0.6);
                    scene::boite(&mut dessus, mi - 0.55, mi + 0.55, rgb);
                }
            }
        }
        let fond = [0.115, 0.13, 0.16];
        let vp = self.oeil.vp(r[2], r[3]);
        // Les distances, ecrites au bord du terrain.
        let etiquettes = self.etiquettes();
        scene::vue(g, r, Demande { rect: [0; 4], vp, fond, lots, vif, vif_clair: clair, dessus });
        for (p, t, c) in etiquettes {
            if let Some((x, y)) = scene::a_l_ecran(&vp, r, p) {
                let l = g.large(&t);
                if dedans((x, y), [r[0] + l / 2.0, r[1], r[2] - l, r[3] - g.p(10.0)]) {
                    g.txt((x - l / 2.0).floor(), y.floor(), &t, c);
                }
            }
        }
        if let Some((a, b)) = dit {
            let n: [i32; 3] = std::array::from_fn(|k| b[k] - a[k] + 1);
            let t = format!("{} × {} × {}   =   {} × {} × {}", n[0], n[1], n[2], self.long(n[0]), self.long(n[1]), self.long(n[2]));
            let (l, k) = (g.large(&t) + g.p(8.0), g.k);
            let m = g.inp.mouse;
            let x = (m.0 + 10.0 * k).min(r[0] + r[2] - l).max(r[0]).floor();
            let y = (m.1 - 16.0 * k).max(r[1]).floor();
            g.plein([x, y, l, g.p(12.0)], [0.05, 0.06, 0.08, 0.9]);
            g.txt(x + g.p(4.0), y + g.p(2.0), &t, JAUNE);
        }
        if self.vole {
            // Le viseur.
            let (x, y, k) = ((r[0] + r[2] / 2.0).floor(), (r[1] + r[3] / 2.0).floor(), g.k);
            g.plein([x - 4.0 * k, y - k / 2.0, 9.0 * k, k], [1.0, 1.0, 1.0, 0.85]);
            g.plein([x, y - 4.0 * k - k / 2.0, k, 9.0 * k], [1.0, 1.0, 1.0, 0.85]);
        }
        self.etat_de_la_vue(g, r, vise);
    }
    /// La longueur de `n` cubes, dite.
    fn long(&self, n: i32) -> String {
        longueur(n as f64 * self.o.pas as f64 * 1e-9)
    }
    fn etiquettes(&self) -> Vec<(Vec3, String, fe::Coul)> {
        let d = self.o.dims;
        let mut l = Vec::new();
        let bord = (d[0].max(d[2]) as f32 * 0.03).max(0.6) + 0.9;
        let c = [0.62, 0.72, 0.9, 1.0];
        let pas = |n: usize| if n > 80 { 20 } else if n > 16 { 10 } else { 5 };
        for x in (0..=d[0]).step_by(pas(d[0])) {
            l.push((Vec3::new(x as f32, 0.0, d[2] as f32 + bord), self.long(x as i32), c));
        }
        for z in (0..d[2]).step_by(pas(d[2])).skip(1) {
            l.push((Vec3::new(d[0] as f32 + bord, 0.0, z as f32), self.long(z as i32), c));
        }
        for y in (0..=d[1]).step_by(pas(d[1])).skip(1) {
            l.push((Vec3::new(-bord, y as f32, d[2] as f32 + bord * 0.3), self.long(y as i32), [0.75, 0.68, 0.5, 1.0]));
        }
        for (p, f) in [([d[0] as f32 / 2.0, 0.0, -bord * 1.6], 5), ([-bord * 1.6, 0.0, d[2] as f32 / 2.0], 1)] {
            l.push((Vec3::from(p), mot(FACES_DITES[f]), [0.45, 0.5, 0.6, 1.0]));
        }
        l
    }
    /// La case ou agit l'outil.
    fn la_case(&self, v: &Vise, pose: bool) -> P3 {
        if let Some(c) = self.couche {
            return if v.cube[1] == c as i32 { v.cube } else { v.devant() };
        }
        if self.guide.as_ref().is_some_and(|g| g.attend(&self.o, v.cube).is_some()) {
            return v.cube;
        }
        if pose { v.devant() } else { v.cube }
    }

    /// L'oeil : tourner, zoomer, glisser, voler.
    fn bouger(&mut self, g: &mut Gui, r: Rect, sur: bool, libre: bool) {
        let inp = g.inp;
        if self.vole {
            self.oeil.viser(inp.dx * 0.0028, inp.dy * 0.0028);
            if libre {
                let v = |a: KeyCode, b: KeyCode| inp.down(a) as i32 as f32 - inp.down(b) as i32 as f32;
                let (s, c) = self.oeil.lacet.sin_cos();
                let avant = Vec3::new(-s, 0.0, -c);
                let (mut d, mut a) = (v(KeyCode::KeyD, KeyCode::KeyA), v(KeyCode::KeyW, KeyCode::KeyS));
                if let Some(m) = inp.stick {
                    (d, a) = m;
                }
                let haut = v(KeyCode::Space, KeyCode::ShiftLeft);
                let grand = *self.o.dims.iter().max().unwrap() as f32;
                let vite = if inp.ctrl() { 3.0 } else { 1.0 } * (8.0 + grand * 0.12);
                let v = (self.oeil.droite() * d + avant * a + Vec3::Y * haut) * vite * g.dt.min(0.1);
                self.oeil.aller(v);
                let loin = Vec3::splat(grand * 1.5 + 20.0);
                let c = self.oeil.ou.clamp(-loin, Vec3::from(self.o.dims.map(|x| x as f32)) + loin);
                self.oeil.aller(c - self.oeil.ou);
            }
            return;
        }
        let id = num("vue", 0);
        if sur && (inp.rmb_click || inp.mmb_click) && g.mem.tenu == 0 {
            g.mem.tenu = id;
            g.mem.pris = inp.mouse;
        }
        if inp.rmb || inp.mmb {
            // `finir` lache ce que tient le bouton gauche ; ici, ce sont les autres.
            if g.mem.pris != inp.mouse && self.parle == 1 {
                let (dx, dy) = (inp.mouse.0 - g.mem.pris.0, inp.mouse.1 - g.mem.pris.1);
                g.mem.pris = inp.mouse;
                if inp.mmb || inp.shift() {
                    self.oeil.glisser(dx / r[3] * 1.1, dy / r[3] * 1.1);
                } else {
                    self.oeil.tourner(dx * 0.007, dy * 0.007);
                }
            }
            if sur && (inp.rmb_click || inp.mmb_click) {
                self.parle = 1;
            }
        } else {
            self.parle = 0;
        }
        if sur && inp.scroll != 0.0 {
            if inp.ctrl() && self.couche.is_some() {
                self.couche = self.couche.map(|c| (c as i32 + inp.scroll.signum() as i32).clamp(0, self.o.dims[1] as i32 - 1) as usize);
                self.mailles.tout(&self.o);
            } else {
                self.oeil.zoomer(0.88f32.powf(inp.scroll));
            }
        }
        if libre && !inp.ctrl() {
            // Les fleches font aussi tourner, pour qui n'a qu'un pave tactile.
            let v = |a: KeyCode, b: KeyCode| inp.down(a) as i32 as f32 - inp.down(b) as i32 as f32;
            let (x, y) = (v(KeyCode::ArrowRight, KeyCode::ArrowLeft), v(KeyCode::ArrowUp, KeyCode::ArrowDown));
            if x != 0.0 || y != 0.0 {
                self.oeil.tourner(-x * g.dt * 1.8, y * g.dt * 1.2);
            }
        }
    }

    /// « Batir » : comme dans le monde.
    fn batir(&mut self, g: &mut Gui, vise: Option<Vise>) {
        let inp = g.inp;
        if inp.scroll != 0.0 {
            self.case = (self.case as i32 - inp.scroll.signum() as i32).rem_euclid(9) as usize;
        }
        self.repete -= g.dt;
        let coup = inp.lmb_click || inp.rmb_click;
        self.pause &= inp.rmb && !coup;
        if self.pause {
            return;
        }
        if self.essai.is_some() || !(coup || (inp.lmb || inp.rmb) && self.repete <= 0.0) {
            if let (Some(v), true) = (vise, inp.mmb_click) {
                self.pipette(v.cube);
            }
            return;
        }
        self.repete = if coup { 0.28 } else if self.guide.is_some() { 0.05 } else { 0.09 };
        let Some(v) = vise else { return };
        if inp.lmb {
            self.mettre(v.cube, None);
        } else {
            self.poser(self.la_case(&v, true), &v);
        }
        self.finir();
    }
    /// Pose ce que l'on tient ; en montant un schema, ce que la case attend.
    fn poser(&mut self, p: P3, v: &Vise) {
        self.mettre(p, Some(self.corps_pose(v)));
    }
    /// Ce que l'on tient, dans le sens ou on le pose : couche contre la face visee ; une marche ou une pente reste debout, et monte en
    /// s'eloignant de qui la pose.
    fn corps_pose(&self, v: &Vise) -> Corps {
        let c = self.corps();
        let t = c.taille.0;
        if t == taille::CUBE || !self.sens_libre {
            return c;
        }
        let face = if v.sol { 2 } else { v.face };
        let d = self.oeil.regard();
        let devant = if d.x.abs() > d.z.abs() { (d.x < 0.0) as usize } else { 4 + (d.z < 0.0) as usize };
        let monte = matches!(t, 5..=14 | 18..=20 | 25..=27 | 31 | 33);
        c.en(match face / 2 {
            1 => taille::pose(t, face ^ 1, devant),
            _ if monte => taille::pose(t, 3, face ^ 1),
            _ => taille::pose(t, face ^ 1, 3),
        })
    }
    /// Tourne la forme que l'on tient, d'un sens au suivant.
    fn tourner_la_forme(&mut self) {
        let c = self.corps();
        let l = taille::sens(c.taille.0);
        let k = if self.sens_libre { 0 } else { l.iter().position(|s| *s == c.taille.1).map_or(0, |k| k + 1) % l.len() };
        self.sens_libre = false;
        self.barre[self.case] = c.en((c.taille.0, l[k]));
    }
    /// La forme suivante, ou celle d'avant.
    fn changer_de_forme(&mut self, d: i32) {
        let c = self.corps();
        self.sens_libre = true;
        self.barre[self.case] = c.en(((c.taille.0 as i32 + d).rem_euclid(taille::TAILLES.len() as i32) as u8, 0));
    }
    fn pipette(&mut self, p: P3) {
        let Some(c) = self.o.corps_en(p).copied() else { return };
        match self.barre.iter().position(|x| *x == c) {
            Some(k) => self.case = k,
            None => self.barre[self.case] = c,
        }
    }
    /// « Souris » : les outils.
    fn manier(&mut self, g: &mut Gui, r: Rect, vise: Option<Vise>) {
        let inp = g.inp;
        let avant = std::mem::replace(&mut self.souris, inp.mouse);
        if self.essai.is_some() {
            return;
        }
        if self.guide.is_some() && self.outil == Outil::Pinceau {
            // La main passe sur la couche : chaque cube attendu sous son chemin se pose, sans en sauter un.
            self.pause &= inp.lmb && !inp.lmb_click;
            if inp.lmb && !self.pause {
                let (dx, dy) = if inp.lmb_click { (0.0, 0.0) } else { (inp.mouse.0 - avant.0, inp.mouse.1 - avant.1) };
                let n = ((dx.hypot(dy) / 4.0).ceil() as i32).clamp(1, 60);
                for k in 1..=n {
                    let t = k as f32 / n as f32 - 1.0;
                    if let Some(v) = self.viser(r, (inp.mouse.0 + dx * t, inp.mouse.1 + dy * t)) {
                        let p = self.la_case(&v, true);
                        self.poser(p, &v);
                    }
                }
                if self.pause {
                    self.finir();
                }
            }
            return;
        }
        if self.onglet == 2 && inp.lmb_click && self.outil == Outil::Choix {
            self.module = vise.map(|v| v.cube.map(|x| (x / N as i32) as u8));
        }
        match self.outil {
            Outil::Pinceau | Outil::Gomme => {
                // On ne peint qu'une epaisseur par geste : la face visee au depart.
                let pose = self.outil == Outil::Pinceau;
                if inp.lmb_click {
                    self.depart = None;
                    self.repete = 0.0;
                }
                if inp.lmb && vise.is_some() {
                    // Un geste vif ne saute aucun cube : on suit tout le chemin de la souris.
                    let (dx, dy) = if inp.lmb_click { (0.0, 0.0) } else { (inp.mouse.0 - avant.0, inp.mouse.1 - avant.1) };
                    let n = ((dx.hypot(dy) / 4.0).ceil() as i32).clamp(1, 60);
                    for k in 1..=n {
                        let t = k as f32 / n as f32 - 1.0;
                        let Some(v) = (if k == n { vise } else { self.viser(r, (inp.mouse.0 + dx * t, inp.mouse.1 + dy * t)) }) else { continue };
                        let q = self.la_case(&v, pose);
                        // Les cubes que ce geste vient de poser ne servent pas d'appui au suivant ; et il n'en ote qu'une epaisseur.
                        let touche = if pose { v.cube } else { v.devant() };
                        let neuf = self.trait_.iter().any(|t| self.o.p(t.0 as usize).map(|x| x as i32) == touche) && !v.sol;
                        if !neuf || self.couche.is_some() {
                            if pose { self.poser(q, &v) } else { self.mettre(q, None) }
                        }
                    }
                }
            }
            Outil::Seau => {
                if let (true, Some(v)) = (inp.lmb_click, vise) {
                    self.seau(v.cube);
                    self.finir();
                }
            }
            Outil::Pipette => {
                if let (true, Some(v)) = (inp.lmb_click, vise) {
                    self.pipette(v.cube);
                    self.outil = Outil::Pinceau;
                }
            }
            Outil::Choix => {
                if let (true, Some(v)) = (inp.lmb_click, vise) {
                    match self.depart.take() {
                        None if self.onglet != 2 => {
                            self.depart = Some(v);
                            self.choix = None;
                        }
                        Some(d) => self.choix = Some((self.la_case(&d, false), self.la_case(&v, false))),
                        None => {}
                    }
                }
            }
            _ => {
                if let (true, Some(v)) = (inp.lmb_click, vise) {
                    match self.depart.take() {
                        None => self.depart = Some(v),
                        Some(d) => {
                            let gomme = inp.ctrl();
                            let l = self.trace(self.la_case(&d, true), self.la_case(&v, true), d.face);
                            let c = self.corps_pose(&d);
                            for p in l {
                                if gomme { self.mettre(p, None) } else { self.mettre(p, Some(c)) }
                            }
                            self.finir();
                        }
                    }
                }
            }
        }
    }

    // ---- Le clavier et les menus ----

    fn clavier(&mut self, g: &mut Gui, b: &mut Commun) {
        if !g.clavier || g.mem.focus != 0 || g.menu_ouvert().is_some() {
            return;
        }
        let inp = g.inp;
        let ecrit = |k: KeyCode| inp.pressed.contains(&k);
        if ecrit(KeyCode::Escape) {
            // Echap laisse d'abord ce que l'on faisait.
            if self.modale.take().is_some() || self.depart.take().is_some() || self.vole || self.essai.take().is_some() || self.choix.take().is_some() {
                self.voler(false);
                b.echap = true;
            }
            return;
        }
        if self.modale.is_some() {
            return;
        }
        if ecrit(KeyCode::Tab) {
            self.voler(!self.vole);
            return;
        }
        const CHIFFRES: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
        if let Some(k) = CHIFFRES.iter().position(|k| ecrit(*k)) {
            self.case = k;
        }
        if ecrit(KeyCode::Delete) || inp.backspace > 0 {
            self.faire(C_EFFACER, g, b);
        }
        let commande = inp.ctrl() || inp.down(KeyCode::SuperRight);
        if !commande && self.guide.is_none() {
            if ecrit(KeyCode::KeyX) {
                self.tourner_la_forme();
            }
            if ecrit(KeyCode::KeyF) {
                self.changer_de_forme(if inp.shift() { -1 } else { 1 });
            }
        }
        if !commande && ecrit(KeyCode::KeyL) {
            self.faire(C_LISSE, g, b);
        }
        for (_, l) in &inp.typed {
            let l = l.to_uppercase();
            if commande && !self.vole {
                let c = match l.as_str() {
                    "Z" if inp.shift() => C_REFAIRE,
                    "Z" => C_ANNULER,
                    "Y" => C_REFAIRE,
                    "C" => C_COPIER,
                    "X" => C_COUPER,
                    "V" => C_COLLER,
                    "A" => C_TOUT,
                    "S" => C_GARDER,
                    "N" => C_NEUF,
                    "O" => C_OUVRIR,
                    _ => continue,
                };
                self.faire(c, g, b);
            } else if !self.vole && !commande {
                if let Some(o) = OUTILS.iter().find(|o| o.3 == l) {
                    (self.outil, self.depart) = (o.0, None);
                }
            }
        }
    }

    fn nom(&self) -> String {
        if self.o.nom.trim().is_empty() { mot("Sans nom") } else { self.o.nom.trim().to_string() }
    }
    fn faire(&mut self, c: u32, g: &mut Gui, b: &mut Commun) {
        if self.guide.is_some() && matches!(c, C_INSERER | C_TAILLE | C_TOURNER_X..=C_RENVERSER_Z | C_COUCHES) {
            self.dire(mot("Pendant un montage, le terrain et le plan ne changent pas."));
            return;
        }
        match c {
            C_NEUF => {
                let m = b.machine();
                let d = m.cote_max(m.defaut).min(32) as i32;
                self.saisie = Saisie { pas: m.defaut, dims: [d, d.min(24), d], ..Default::default() };
                self.modale = Some(Modale::Neuf);
            }
            C_OUVRIR | C_INSERER => {
                self.saisie = Saisie { fichiers: bureau::gardes(), genre: (c == C_INSERER) as usize, ..Default::default() };
                self.modale = Some(Modale::Ouvrir);
            }
            C_GARDER => {
                let n = self.nom();
                match bureau::garder_fichier(&n, &self.fichier()) {
                    Some(f) => {
                        self.change = false;
                        self.dire(mots("Gardé dans {}", &[&f]));
                    }
                    None => self.dire(mot("L'ouvrage n'a pas pu être gardé.")),
                }
            }
            C_TAILLE => {
                self.saisie = Saisie { pas: self.o.pas, dims: self.o.dims.map(|d| d as i32), ..Default::default() };
                self.modale = Some(Modale::Taille);
            }
            C_PUBLIER => {
                if self.o.vide() {
                    self.dire(mot("Il n'y a rien à publier."));
                    return;
                }
                if self.o.etapes.len() == 1 && self.o.etapes[0] == Etape::default() {
                    self.tout_retenir();
                    self.o.par_couches();
                    self.tout_refaire();
                }
                self.saisie = Saisie { nom: self.o.nom.clone(), categorie: CATEGORIE_AUTRE, ..Default::default() };
                self.modale = Some(Modale::Publier);
            }
            C_BIBLI => b.lancer = Some(App::Bibli),
            C_TOUCHES => self.modale = Some(Modale::Touches),
            C_LISSE => (self.lisse, self.calme) = (!self.lisse, 9.0),
            C_ANNULER => self.defaire(false),
            C_REFAIRE => self.defaire(true),
            C_COPIER => self.copier(false),
            C_COUPER => self.copier(true),
            C_COLLER => {
                if !self.copie.is_empty() {
                    let ou = self.bornes_du_choix().map_or([0; 3], |c| c.0);
                    self.coller(ou);
                }
            }
            C_TOUT => self.choix = self.o.bornes().map(|(a, b)| (a.map(|x| x as i32), b.map(|x| x as i32))),
            C_EFFACER => {
                if let Some((a, b)) = self.bornes_du_choix() {
                    for y in a[1]..=b[1] {
                        for z in a[2]..=b[2] {
                            for x in a[0]..=b[0] {
                                self.une([x, y, z], None, 0);
                            }
                        }
                    }
                    self.finir();
                }
            }
            C_TOURNER_X..=C_RENVERSER_Z => {
                let Some((a, _)) = self.bornes_du_choix() else {
                    self.dire(mot("Choisis d'abord des cubes, avec l'outil Choix."));
                    return;
                };
                let garde = std::mem::take(&mut self.copie);
                self.copier(true);
                self.tourner_la_copie(((c - C_TOURNER_X) % 3) as usize, c >= C_RENVERSER_X);
                self.coller(a);
                self.copie = garde;
                self.message.1 = 0.0;
            }
            C_MIROIR_X..=C_MIROIR_Z => {
                let k = (c - C_MIROIR_X) as usize;
                self.miroir[k] = !self.miroir[k];
            }
            C_CENTRER => self.oeil = Oeil::devant(self.o.dims),
            C_FACE..=C_FACE_FIN => {
                let f = (c - C_FACE) as usize;
                let (l, t) = [(std::f32::consts::FRAC_PI_2, 0.0), (-std::f32::consts::FRAC_PI_2, 0.0), (0.0, -1.55), (0.0, 1.55), (0.0, 0.0), (std::f32::consts::PI, 0.0)][f];
                self.oeil = Oeil::devant(self.o.dims);
                (self.oeil.lacet, self.oeil.tangage) = (l, t);
                self.oeil.cible = Vec3::from(self.o.dims.map(|x| x as f32 / 2.0));
                self.oeil.tourner(0.0, 0.0);
            }
            C_COUCHE => {
                self.couche = if self.couche.is_some() { None } else { Some(self.guide.as_ref().map_or(0, |g| g.couche)) };
                self.mailles.tout(&self.o);
            }
            C_JUSQUA => {
                self.jusqua = !self.jusqua;
                self.mailles.tout(&self.o);
            }
            C_VOLER => self.voler(true),
            C_COUCHES => {
                self.tout_retenir();
                self.o.par_couches();
                self.tout_refaire();
                self.onglet = 1;
            }
            _ => {}
        }
        let _ = g;
    }
    /// Colle un autre ouvrage dans celui-ci, a sa vraie taille : ses cubes, plus gros, en font plusieurs des notres.
    fn inserer(&mut self, x: &Ouvrage) {
        if x.pas % self.o.pas != 0 {
            self.dire(mots("Ses cubes font {} : ils ne tombent pas juste sur ceux d'ici.", &[&longueur(x.pas as f64 * 1e-9)]));
            return;
        }
        let k = (x.pas / self.o.pas) as i32;
        let Some((a, _)) = x.bornes() else { return };
        let ou = self.bornes_du_choix().map_or([0; 3], |c| c.0);
        for i in 0..x.cases.len() {
            let Some(c) = x.corps_de(i).copied() else { continue };
            let p = x.p(i);
            let bas: P3 = std::array::from_fn(|d| ou[d] + (p[d] - a[d]) as i32 * k);
            if (0..3).any(|d| bas[d] >= self.o.dims[d] as i32) {
                continue;
            }
            for n in 0..k * k * k {
                self.une([bas[0] + n % k, bas[1] + n / k % k, bas[2] + n / (k * k)], Some(c), self.etape as u8);
            }
        }
        if k == 1 && a == [0; 3] && ou.iter().all(|v| v % N as i32 == 0) {
            // Pose sur les memes modules, il garde ses liaisons et ses puces.
            let d = ou.map(|v| (v / N as i32) as u8);
            for ((m, f), l) in &x.liaisons {
                self.o.liaisons.insert((std::array::from_fn(|k| m[k] + d[k]), *f), *l);
            }
            for (m, gr) in &x.gravures {
                self.o.gravures.insert(std::array::from_fn(|k| m[k] + d[k]), gr.clone());
            }
        }
        self.finir();
    }

    // ---- Le bilan ----

    fn calculer(&mut self, dt: f32) {
        if let Some(b) = self.calcul.as_ref().and_then(|c| c.try_recv().ok()) {
            self.bilan = b;
            self.calcul = None;
            let n = self.bilan.bornes.len();
            if self.entre[0] >= n || self.entre[1] >= n || self.entre[0] == self.entre[1] {
                self.entre = [0, n.saturating_sub(1).min(1)];
            }
        }
        if self.attend > 0.0 {
            self.attend -= dt;
            if self.attend <= 0.0 {
                if self.calcul.is_some() {
                    self.attend = 0.1;
                    return;
                }
                let (envoi, recu) = std::sync::mpsc::channel();
                let o = self.o.clone();
                self.calcul = Some(recu);
                let _ = std::thread::Builder::new().name("bilan".into()).spawn(move || {
                    let _ = envoi.send(essai::bilan(&o));
                });
            }
        }
    }
    fn tension(&self) -> f64 {
        // La glissiere va de 0 a 1000 V, plus fine en bas.
        let v = 1000.0 * (self.volts as f64).powi(3);
        if v < 10.0 { (v * 10.0).round() / 10.0 } else if v < 100.0 { v.round() } else { (v / 5.0).round() * 5.0 }
    }
}

const ONGLET_FAIRE: usize = 4;
const CATEGORIE_AUTRE: usize = at::CATEGORIES.len() - 1;

// Les lignes des menus.
const C_NEUF: u32 = 1;
const C_OUVRIR: u32 = 2;
const C_INSERER: u32 = 3;
const C_GARDER: u32 = 4;
const C_TAILLE: u32 = 5;
const C_PUBLIER: u32 = 6;
const C_BIBLI: u32 = 7;
const C_TOUCHES: u32 = 8;
const C_LISSE: u32 = 9;
const C_ANNULER: u32 = 10;
const C_REFAIRE: u32 = 11;
const C_COPIER: u32 = 12;
const C_COUPER: u32 = 13;
const C_COLLER: u32 = 14;
const C_TOUT: u32 = 15;
const C_EFFACER: u32 = 16;
const C_TOURNER_X: u32 = 20;
const C_RENVERSER_X: u32 = 23;
const C_RENVERSER_Z: u32 = 25;
const C_MIROIR_X: u32 = 30;
const C_MIROIR_Z: u32 = 32;
const C_CENTRER: u32 = 40;
const C_FACE: u32 = 41;
const C_FACE_FIN: u32 = 46;
const C_COUCHE: u32 = 50;
const C_JUSQUA: u32 = 51;
const C_VOLER: u32 = 52;
const C_COUCHES: u32 = 53;

impl Appli for Atelier {
    fn titre(&self) -> String {
        format!("{}{} — {}", self.nom(), if self.change { " *" } else { "" }, mot("Atelier"))
    }
    fn icone(&self) -> &'static Dessin {
        &fe::CUBE
    }
    fn genre(&self) -> App {
        App::Atelier
    }
    fn tient_la_souris(&self) -> bool {
        self.vole
    }
    fn en_atelier(&mut self) -> Option<&mut Atelier> {
        Some(self)
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let sac = b.matieres();
        if self.sac != sac || self.creatif != b.creatif {
            (self.sac, self.creatif) = (sac, b.creatif);
            self.peser();
        }
        if let Some(o) = b.ouvrir.take() {
            self.garder_avant();
            self.charger(o);
            self.plan = !bureau::deja_monte(&self.o);
            self.de = b.ameliore.take();
        }
        if let Some((id, s)) = b.monter.take() {
            self.suivre(id, s);
        }
        if let Some((m, gr)) = b.ecrite.take() {
            self.tout_retenir();
            self.o.gravures.insert(m, gr);
            (self.module, self.onglet) = (Some(m), 2);
        }
        self.message.1 -= g.dt;
        self.calculer(g.dt);
        let v = self.tension();
        if let Some(e) = &mut self.essai {
            e.regler(v);
            e.avancer(g.dt as f64);
        }
        self.panneaux(g, r, b);
        self.clavier(g, b);
        if let Some(id) = self.monte.take().filter(|id| *id != 0) {
            b.demander(at::Demande::Monter { id });
        }
    }
}

/// Une liste deroulante de noms.
fn lignes(l: impl Iterator<Item = String>, ici: usize) -> Vec<Ligne> {
    l.enumerate().map(|(k, nom)| Ligne { code: k as u32, nom, coche: k == ici, ..Default::default() }).collect()
}
/// La mesure d'un corps, dite.
fn mesure(c: &Corps) -> String {
    match c.forme {
        Forme::Film | Forme::Grave => longueur(c.mesure as f64 * 1e-9),
        _ => longueur(c.mesure as f64 * 1e-6),
    }
}
/// Les mesures que cette forme peut prendre, quand un cube a ce cote.
fn mesures(f: Forme, pas: u32) -> Vec<u16> {
    match f {
        Forme::Massif | Forme::Aimant => Vec::new(),
        Forme::Film => FILMS.iter().copied().filter(|m| *m as u32 <= pas).collect(),
        Forme::Grave => TRAITS.to_vec(),
        Forme::Imprime => CUIVRES.to_vec(),
        _ => MESURES.iter().copied().filter(|m| *m as u32 * 1000 <= pas).collect(),
    }
}
/// Les formes que ces cubes permettent.
fn formes(pas: u32) -> Vec<(Forme, &'static str)> {
    FORMES.iter().copied().filter(|f| matches!(f.0, Forme::Massif | Forme::Aimant) || !mesures(f.0, pas).is_empty() && !(matches!(f.0, Forme::Grave | Forme::Imprime) && pas < 1_000_000)).collect()
}
fn famille(n: Nature, k: usize) -> bool {
    match k {
        0 => true,
        1 => false,
        2 => n == Nature::Metal,
        3 => n == Nature::Isolant,
        4 => matches!(n, Nature::SemiN | Nature::SemiP),
        _ => matches!(n, Nature::Electrolyte | Nature::Vide),
    }
}
/// Un compte par corps, d'une etape ou de tout : combien de cubes.
fn compte(o: &Ouvrage, etape: Option<usize>) -> Vec<(Corps, u32)> {
    let mut m: HashMap<u8, u32> = HashMap::new();
    for ((e, c), n) in o.compte() {
        if etape.is_none_or(|k| k == e as usize) {
            *m.entry(c).or_default() += n;
        }
    }
    let mut l: Vec<(Corps, u32)> = m.into_iter().map(|(c, n)| (o.corps[c as usize - 1], n)).collect();
    l.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0.matiere, x.0.taille, x.0.forme as u8, x.0.mesure, x.0.axe));
    l
}
/// Un corps, dit : sa matiere, sa forme, sa mesure.
pub fn dit_corps(c: &Corps) -> String {
    let mut t = fe::nom_sorte(sortes::Sorte::from(c));
    if !c.entier() {
        t = format!("{t}, {}", mot(taille::TAILLES[c.taille.0 as usize].nom).to_lowercase());
    }
    if c.forme != Forme::Massif {
        if let Some(f) = FORMES.iter().find(|f| f.0 == c.forme) {
            t = format!("{t}, {}", mot(f.1).to_lowercase());
        }
        if c.mesure > 0 {
            t = format!("{t} {}", mesure(c));
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Vise d'en haut, sur le sol.
    const DESSUS: Vise = Vise { cube: [0; 3], face: 2, sol: true };
    use crate::fenetres::Appli;

    fn rempli(kg: &[(u8, f64)]) -> Vec<Option<shared::items::Stack>> {
        kg.iter().map(|(k, x)| shared::lots::objet(shared::lots::apprendre(shared::science::alliage(*k).unwrap()), x * 1.0001)).collect()
    }

    /// Un schema se monte comme dans le monde : chaque cube attendu se vise d'au-dessus, et se pose un a un jusqu'au dernier.
    #[test]
    fn un_schema_se_monte_a_la_main() {
        let l = shared::departs::departs();
        for d in l.iter().filter(|d| d.ouvrage.pleins() < 5000) {
            let s = Arc::new(d.ouvrage.clone());
            let mut a = Atelier::neuf(None);
            a.creatif = true;
            a.suivre(7, s.clone());
            assert!(a.vole && a.o.vide() && !a.plan, "{}", s.nom);
            // On vise deja un cube a poser.
            let g = a.guide.as_ref().unwrap();
            let v = a.viser_le_schema(g, a.oeil.regard()).unwrap_or_else(|| panic!("{} : rien au bout du regard", s.nom));
            assert!(g.attend(&a.o, v.cube).is_some());
            let (mut poses, mut couches) = (0, 0);
            while let Some(g) = &a.guide {
                let (y, e, ici) = (g.couche, g.etape, g.ici);
                assert!(ici > 0 && a.couche == Some(y));
                let l: Vec<P3> = (0..s.cases.len()).map(|i| s.p(i).map(|x| x as i32)).filter(|p| g.attend(&a.o, *p).is_some()).collect();
                assert_eq!(l.len(), ici, "{} couche {y} etape {e}", s.nom);
                // Un cube d'ailleurs ne se pose pas.
                let vide = a.o.pleins();
                a.poser([l[0][0], (y as i32 + 1) % s.dims[1] as i32, l[0][2]], &DESSUS);
                assert!(a.o.pleins() == vide || s.dims[1] == 1);
                for p in l {
                    let g = a.guide.as_ref().unwrap();
                    a.oeil.ou = Vec3::new(p[0] as f32 + 0.45, y as f32 + 9.0, p[2] as f32 + 0.55);
                    let v = a.viser_le_schema(g, Vec3::new(0.0, -1.0, 0.0)).unwrap_or_else(|| panic!("{} {p:?} ne se vise pas", s.nom));
                    assert_eq!(v.cube, p, "{}", s.nom);
                    a.poser(a.la_case(&v, true), &v);
                    poses += 1;
                }
                a.finir();
                couches += 1;
                assert!(couches < 2000);
            }
            assert_eq!(poses, s.pleins(), "{}", s.nom);
            assert_eq!((a.monte, a.onglet, a.couche), (Some(7), ONGLET_FAIRE, None));
            assert!((0..s.cases.len()).all(|i| a.o.corps_de(i) == s.corps_de(i)));
            assert!(bureau::deja_monte(&s), "{} : une machine peut maintenant le refaire", s.nom);
        }
    }

    /// Sans matiere, rien ne se pose ; avec la moitie, la moitie. Et ce qui vient d'ailleurs reste un schema.
    #[test]
    fn on_monte_avec_ce_qu_on_a() {
        let mut s = Ouvrage::neuf("Plaque", 5_000_000, [20, 3, 20]);
        s.remplir(Corps::massif(matieres::rang("acier").unwrap()), 0, |_| true);
        let s = Arc::new(s);
        let mut a = Atelier::neuf(None);
        a.suivre(0, s.clone());
        let tout: Vec<P3> = (0..s.cases.len()).map(|i| s.p(i).map(|x| x as i32)).collect();
        a.peser();
        tout.iter().for_each(|p| a.poser(*p, &DESSUS));
        assert!(a.o.vide());
        a.sac = rempli(&at::cout(&s, 1).iter().map(|x| (x.0.m, x.1 / 2.0)).collect::<Vec<_>>());
        a.peser();
        for _ in 0..40 {
            tout.iter().for_each(|p| a.poser(*p, &DESSUS));
            a.finir();
        }
        let part = a.o.pleins() as f64 / s.pleins() as f64;
        assert!((0.3..0.6).contains(&part), "{part}");
        assert!(a.message.0.contains("Tu n'as plus de quoi"), "{}", a.message.0);
        a.sac = rempli(&at::cout(&s, 1).iter().map(|x| (x.0.m, x.1)).collect::<Vec<_>>());
        a.peser();
        for _ in 0..40 {
            tout.iter().for_each(|p| a.poser(*p, &DESSUS));
            a.finir();
        }
        assert!(a.guide.is_none(), "{:?}", a.guide.as_ref().map(|g| g.reste));

        // Une copie de la bibliotheque, un fichier, un morceau colle : toujours un schema.
        let l = shared::departs::departs();
        let mut autre = l.iter().find(|d| d.ouvrage.nom == "Péniche de vingt-quatre mètres").unwrap().ouvrage.clone();
        // Un cube de moins : celle-la, personne ne l'a jamais montee.
        let k = autre.cases.iter().rposition(|c| *c != 0).unwrap();
        autre.cases[k] = 0;
        let mut a = Atelier::neuf(None);
        a.ouvrir_fichier(bureau::Fichier::Schema(autre.clone()));
        assert!(a.plan && matches!(a.fichier(), bureau::Fichier::Schema(_)));
        a.choix = Some(([0; 3], [90, 9, 19]));
        a.copier(false);
        a.charger(Ouvrage::neuf("à moi", autre.pas, autre.dims));
        a.mettre([0; 3], Some(a.corps()));
        a.finir();
        assert!(!a.plan);
        a.coller([1, 0, 0]);
        assert!(a.plan);
        // Un montage se garde et se reprend ou l'on en etait.
        a.creatif = true;
        a.monter_ce_plan();
        let p = tout_attendu(&a);
        p.iter().take(30).for_each(|p| a.poser(*p, &DESSUS));
        a.finir();
        let n = a.o.pleins();
        assert_eq!(n, 30);
        let f = bureau::garder_fichier("essai montage", &a.fichier()).unwrap();
        let mut b = Atelier::neuf(None);
        b.ouvrir_fichier(bureau::lire_fichier(&f).unwrap());
        assert_eq!((b.o.pleins(), b.guide.as_ref().map(|g| g.reste)), (30, a.guide.as_ref().map(|g| g.reste)));
        assert!(b.titre().contains("à moi"));
        std::fs::remove_file(f).unwrap();
    }
    /// Les outils servent aussi en montant : ils ne posent que ce qui est attendu, une couche a la fois.
    #[test]
    fn les_outils_aident_a_monter() {
        let l = shared::departs::departs();
        let s = Arc::new(l.iter().find(|d| d.ouvrage.nom.starts_with("Pneu")).unwrap().ouvrage.clone());
        let mut a = Atelier::neuf(None);
        a.creatif = true;
        a.suivre(3, s.clone());
        let d = s.dims.map(|x| x as i32);
        let mut gestes = 0;
        while let Some(g) = &a.guide {
            let y = g.couche as i32;
            if gestes % 3 == 2 {
                let p = tout_attendu(&a)[0];
                a.seau(p);
            } else {
                a.outil = if gestes % 3 == 0 { Outil::Boite } else { Outil::Cylindre };
                let (p, q) = if gestes % 3 == 0 { ([0, y, 0], [d[0] - 1, y, d[2] - 1]) } else { ([32, y, 12], [70, y, 12]) };
                for p in a.trace(p, q, 2) {
                    a.mettre(p, Some(a.corps()));
                }
            }
            a.finir();
            gestes += 1;
            assert!(gestes < 5000);
        }
        println!("{gestes} gestes pour {} cubes", s.pleins());
        assert!((0..s.cases.len()).all(|i| a.o.corps_de(i) == s.corps_de(i)));
    }
    fn tout_attendu(a: &Atelier) -> Vec<P3> {
        let g = a.guide.as_ref().unwrap();
        (0..g.s.cases.len()).map(|i| g.s.p(i).map(|x| x as i32)).filter(|p| g.attend(&a.o, *p).is_some()).collect()
    }
}
