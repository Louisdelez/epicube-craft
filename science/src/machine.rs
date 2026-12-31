//! Les pieces posees cote a cote vivent ensemble : le courant passe d'une face a l'autre, la chaleur aussi, et ce qui tient
//! par un palier tourne. Tout se calcule des analyses (`analyse`) et du dehors (l'air, le vent, l'eau, les murs).
//!
//! Un pas de temps se coupe en autant de petits pas qu'il en faut pour un filament qui s'allume ou un rotor lance. A chacun :
//! les tensions et les courants (methode des noeuds, avec les inductances), la chaleur (chaque morceau d'un seul
//! tenant), puis les rotors. La force qui tourne un rotor et la tension qu'il fait naitre viennent du meme flux : ce que
//! l'un gagne, l'autre le perd.
use crate::analyse::*;
use crate::eau::ATM;
use crate::chimie::Charge;
use crate::electronique::composants::{Membrane, Moteur};
use crate::electronique::circuit::{Bilan, Circuit, Composant, Lineaire};
use crate::electronique::ondes::{self, Cx, Fouet, Onde, Recue, TON};
use crate::electronique::{self as elec, Genre};
use crate::fluides::{conduit, courant, epaisseur, Contenu, Cuve, Fluides, Refus, Trempe};
use crate::geometrie::*;
use crate::matieres::{lumens_par_watt, Nature};
use crate::plan::*;
use crate::systeme::{resoudre, Creux};
use crate::unites::*;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

mod ailleurs;
pub mod logique;
pub mod propergol;
pub mod radio;

pub use propergol::Jet;

/// En combien d'angles se tabulent les flux et les frottements d'un tour.
pub(crate) const ANGLES: usize = 72;
/// Un frottement (un balai sur son collecteur) : sa conductance (S).
const BALAI: f64 = 2e3;
/// Jusqu'ou deux pieces se sentent par le champ magnetique (blocs).
const PORTEE: f64 = 3.0;
/// Le frottement d'un palier graisse, et le rayon ou il s'exerce (m).
pub(crate) const PALIER: f64 = 0.02;
pub(crate) const TOURILLON: f64 = 0.03;
/// Ce qu'un bois bien parti brule (kg/m2/s), et la part de sa chaleur qu'il garde.
const FLAMME: f64 = 0.013;
const GARDE: f64 = 0.35;
/// Les gaz d'un feu de bois ou de charbon (K).
const T_FLAMME: f64 = 1400.0;

/// Ce qui entoure une piece.
#[derive(Clone, Copy, Debug)]
pub struct Milieu {
    /// La temperature (K), la vitesse (m/s) et la densite (kg/m3) de l'air ou de l'eau qui l'entoure.
    pub temperature: f64,
    pub vitesse: V3,
    pub densite: f64,
    /// Sa pression au milieu du bloc (Pa).
    pub pression: f64,
    /// Y a-t-il de l'oxygene ?
    pub oxygene: bool,
}

impl Default for Milieu {
    fn default() -> Milieu {
        Milieu { temperature: T20, vitesse: [0.0; 3], densite: 1.2, pression: ATM, oxygene: true }
    }
}

/// Le monde autour de la machine.
pub trait Dehors {
    fn milieu(&self, p: P3) -> Milieu;
    /// Ce qui entoure les ouvertures d'une piece : pour un bloc au bord de l'eau, l'air, tant qu'il n'est pas dessous.
    fn bain(&self, p: P3) -> Milieu {
        self.milieu(p)
    }
    /// Un bloc plein du monde, qui tient une piece ou arrete un rotor.
    fn solide(&self, p: P3) -> bool;
    /// Un sol ou de l'eau ou le courant passe : sa resistivite (ohm m).
    fn terre(&self, _: P3) -> Option<f64> {
        None
    }
}

/// Rien autour : de l'air calme, et un sol sous y = 0.
pub struct Calme;
impl Dehors for Calme {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, p: P3) -> bool {
        p[1] < 0
    }
}

/// Ce qui etait sauve d'une piece : ce que tenaient ses creux, et ou en etaient ses coulisseaux (morceau, m, m/s).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reprise {
    pub contenus: Vec<Contenu>,
    pub glisses: Vec<(u16, f64, f64)>,
    /// Ce que le courant avait depose sur ses morceaux.
    pub depots: Vec<(u16, Charge)>,
    /// La tension de chacune de ses prises (V) : la memoire de ses bascules et de ses condensateurs.
    pub tensions: Vec<f32>,
    /// Ce que savait chacune de ses puces, dans l'ordre de `Analyse::puces`.
    pub puces: Vec<crate::informatique::moteur::Souvenir>,
}

#[derive(Clone, Debug)]
pub struct Posee {
    pub analyse: Arc<Analyse>,
    pub tour: u8,
    /// De chaque morceau : sa temperature (K), ce qu'il en reste (de 1 a 0), et s'il a cede.
    pub temperature: Vec<f64>,
    pub reste: Vec<f64>,
    pub casse: Vec<bool>,
    /// La puissance electrique qui le chauffe (W) et le plus fort courant de ses prises (A).
    pub puissance: Vec<f64>,
    pub courant: Vec<f64>,
    /// Ce que le courant a depose sur ses morceaux (`fluides::cuves`).
    pub depots: BTreeMap<usize, Charge>,
    /// L'eau de son dessin y a-t-elle deja ete versee ? Et ce qu'elle retrouve en revenant d'un monde sauve.
    pub pleine: bool,
    pub reprise: Reprise,
    /// La lumiere de ses ecrans (lm).
    pub lueur: f64,
    /// De combien son propergol a deja brule, depuis sa surface (m) ; zero : il n'est pas allume.
    pub recul: f64,
}

impl Posee {
    pub fn neuve(analyse: Arc<Analyse>, tour: u8, temperature: f64) -> Posee {
        let n = analyse.morceaux.len();
        Posee { analyse, tour, temperature: vec![temperature; n], reste: vec![1.0; n], casse: vec![false; n], puissance: vec![0.0; n], courant: vec![0.0; n], depots: BTreeMap::new(), pleine: false, reprise: Reprise::default(), lueur: 0.0, recul: 0.0 }
    }
    /// Les lumens qu'elle jette dehors.
    pub fn lumens(&self) -> f64 {
        self.analyse.morceaux.iter().enumerate().filter(|(k, _)| !self.casse[*k] && self.temperature[*k] > 1000.0).map(|(k, m)| {
            let t = self.temperature[k];
            let vue = m.a_l_air + m.au_bord.iter().sum::<f64>() + if self.analyse.transparente { m.enfermee + m.au_vide } else { 0.0 };
            m.corps.m().emissivite * SIGMA * vue * t.powi(4) * lumens_par_watt(t)
        }).sum::<f64>() + self.lueur
    }
    pub fn plus_chaud(&self) -> f64 {
        self.temperature.iter().zip(&self.casse).filter(|x| !x.1).map(|x| *x.0).fold(0.0, f64::max)
    }
}

/// Ce qu'un bloc du jeu est pour le courant.
#[derive(Clone, Debug, PartialEq)]
pub enum Role {
    /// Un fil de cuivre nu, pose au sol, de dix millimetres carres. `vers` : les fils une marche plus haut ou plus bas.
    Fil { vers: Vec<P3> },
    /// Un bloc de metal : il conduit par ses six faces.
    Masse,
    /// Une porte, une lampe, un moteur de piston : une resistance entre tout ce qui touche ces cases.
    Recepteur { resistance: f64, lieux: Vec<P3> },
    /// Un levier, un bouton, une dalle : il relie, ou non, tout ce qui le touche.
    Contact { ferme: bool },
    /// Une batterie, un panneau solaire : le plus sur cette face, le moins sur la face d'en face.
    Source { plus: usize, tension: f64, resistance: f64 },
    /// Un relais : un contact de cette face a celle d'en face, qu'une bobine tient entre ses deux cotes. `repos` : le contact
    /// est ferme sans courant.
    Relais { avant: usize, repos: bool },
}

#[derive(Clone, Debug)]
pub struct Bloc {
    pub role: Role,
    /// Ce qu'il recoit (W), la tension a ses bornes (V) et son courant (A).
    pub puissance: f64,
    pub tension: f64,
    pub courant: f64,
    /// D'un fil : sa temperature (K).
    pub temperature: f64,
    /// D'une source : ce qui lui reste (J).
    pub energie: f64,
    /// D'un relais : sa bobine le tient-elle ?
    pub colle: bool,
}

impl Bloc {
    pub fn neuf(role: Role) -> Bloc {
        Bloc { role, puissance: 0.0, tension: 0.0, courant: 0.0, temperature: T20, energie: f64::INFINITY, colle: false }
    }
    /// La resistance entre son coeur et une de ses faces.
    fn demi(&self) -> f64 {
        match self.role {
            Role::Fil { .. } => 0.5 * RHO_CUIVRE / SECTION_FIL,
            Role::Relais { .. } => 1e-4,
            _ => 1e-6,
        }
    }
}

const RHO_CUIVRE: f64 = 1.68e-8;
/// Le fil nu du jeu : dix millimetres carres.
const SECTION_FIL: f64 = 10e-6;
/// Un contact ferme (S).
const CONTACT: f64 = 1e3;
/// La bobine d'un relais (ohms), le courant qui le colle et celui qui le lache (A).
const BOBINE_RELAIS: f64 = 60.0;
const COLLE: f64 = 0.1;
const LACHE: f64 = 0.04;

#[derive(Clone, Debug, PartialEq)]
pub enum Evenement {
    Fond { ou: P3, matiere: u8 },
    Brule { ou: P3, matiere: u8 },
    Use { ou: P3, matiere: u8 },
    PrendFeu { ou: P3, matiere: u8 },
    /// Un rotor lance trop vite.
    Eclate { ou: P3 },
    /// La pression a dechire une paroi : la pression (Pa), et ce qu'elle libere (J).
    Creve { ou: P3, pression: f64, energie: f64 },
    /// Un fil nu du jeu a fondu, un relais a claque.
    FilFond { ou: P3 },
    Claque { ou: P3, colle: bool },
    /// Une tension trop forte a perce un isolant.
    Perce { ou: P3, matiere: u8 },
}

#[derive(Clone, Debug)]
pub struct Rotor {
    pub pieces: Vec<P3>,
    /// L'axe du monde (0, 1, 2), et un point de l'axe.
    pub axe: usize,
    pub centre: V3,
    pub inertie: f64,
    pub masse: f64,
    pub rayon: f64,
    pub angle: f64,
    pub vitesse: f64,
    /// Ce qui l'empeche de tourner.
    pub bloque: Option<P3>,
    /// Le couple des aimants et celui du vent ou de l'eau (N m).
    pub magnetique: f64,
    pub souffle: f64,
    traction: f64,
    densite: f64,
    /// Son centre de gravite, depuis l'axe, quand il est a l'angle zero (m).
    balourd: V3,
    /// D'un engin (`engin`) : le rotor qui porte son palier (une direction porte sa roue ; rien : le chassis), et jusqu'ou il
    /// tourne dans un sens et dans l'autre avant de buter.
    pub porteur: Option<usize>,
    pub butees: Option<(f64, f64)>,
}

/// Ce qui fait tourner les rotors d'une machine que rien ne fixe (`engin`) : elle bouge toute entiere avec eux.
pub trait Porteur {
    /// `dt` secondes : les aimants et ce qui coule dans les tuyaux poussent chaque rotor (`magnetique`, `souffle`), les cames ont
    /// deja change sa vitesse.
    fn elan(&mut self, rotors: &mut [Rotor], roulements: &[(usize, usize, f64, f64, f64)], jets: &[Jet], dt: f64);
}

struct Bob {
    piece: usize,
    k: usize,
    a: usize,
    b: usize,
    rotor: Option<usize>,
    courant: f64,
    bouts: Vec<Bout>,
}

/// Ce que vaut une grandeur a chaque angle d'un rotor, et sa pente.
pub(crate) struct Table {
    pub valeur: Vec<f64>,
    pub pente: Vec<f64>,
}

impl Table {
    pub fn de(valeur: Vec<f64>) -> Table {
        let n = valeur.len();
        let pente = (0..n).map(|k| (valeur[(k + 1) % n] - valeur[(k + n - 1) % n]) / (2.0 * TAU / n as f64)).collect();
        Table { valeur, pente }
    }
    pub fn lit(v: &[f64], angle: f64) -> f64 {
        let x = angle.rem_euclid(TAU) / TAU * v.len() as f64;
        let (k, f) = (x as usize % v.len(), x.fract());
        v[k] * (1.0 - f) + v[(k + 1) % v.len()] * f
    }
}

enum Couplage {
    /// L'aimant `d` (piece, morceau) et la bobine : le flux qui la traverse.
    Aimant { bobine: usize, piece: usize, morceau: usize, rotor: usize, t: Table },
    /// Deux bobines, dont une tourne.
    Bobines { a: usize, b: usize, rotor: usize, t: Table },
    /// Deux aimants : l'energie qui les tient.
    Aimants { a: (usize, usize), b: (usize, usize), rotor: usize, t: Table },
}

enum Element {
    Morceau { piece: usize, morceau: usize, noeuds: Vec<usize> },
    Bain { a: usize, b: usize, metal: (usize, usize), bain: (usize, usize), tension: f64, resistance: f64 },
    /// Ce qui redresse, de `a` vers `b`, et le morceau qu'il chauffe.
    Jonction { a: usize, b: usize, genre: elec::Jonction, p: (usize, usize) },
    /// Un composant d'une piece, et un condensateur : leur rang dans ses `composants`.
    Pose { piece: usize, k: usize, noeuds: Vec<usize> },
    Garde { piece: usize, k: usize, a: usize, b: usize },
    /// Un grand conducteur face a la terre : son noeud, celui du milieu, la terre, et son rang dans `Topologie::antennes`.
    Antenne { a: usize, milieu: usize, terre: usize, k: usize },
    Bobine(usize),
    Frotte { rotor: usize, table: Vec<Vec<(usize, usize)>> },
    /// Une resistance entre deux noeuds ; celle d'un fil chauffe ces blocs-la.
    Ohm { a: usize, b: usize, g: f64, fils: [Option<P3>; 2] },
    /// Une etoile : un bloc entre tout ce qui le touche (`centre`, `bouts`), d'une branche a `g` siemens.
    Etoile { ou: P3, centre: usize, bouts: Vec<usize> },
    Source { ou: P3, plus: usize, moins: usize },
    Relais { ou: P3, contact: [usize; 2], bobine: [usize; 2] },
    /// La peau d'une electrode, du metal (`a`) au bain (`b`) : la cuve, et laquelle de ses electrodes.
    Trempe { a: usize, b: usize, cuve: usize, qui: usize },
    /// Le bain, d'un noeud a l'autre : son rang dans `Topologie::canaux`.
    Canal { a: usize, b: usize, k: usize },
    /// Ce qu'une puce tire de son alimentation, et une broche qui touche autre chose qu'une puce : leur rang dans `Topologie::logique`.
    Puce { k: usize, plus: usize, moins: usize },
    Broche { k: usize, a: usize, plus: usize, moins: usize },
}

/// Un trajet dans un bain : de la peau d'une electrode a son milieu, ou d'une cuve a sa voisine. Sa conductance (S).
struct Canal {
    quoi: (usize, usize),
    par: Par,
    g: f64,
}
#[derive(Clone, Copy, PartialEq)]
enum Par {
    Peau,
    Tas,
    Bain,
}

struct Ilot {
    elements: Vec<Element>,
    /// Les noeuds de l'ilot, et parmi eux une masse par circuit separe.
    noeuds: Vec<usize>,
    masses: Vec<usize>,
    /// Pour chaque noeud, celui a partir duquel on compte ses volts : le moins de la pile de son circuit.
    reperes: Vec<usize>,
    bobines: Vec<usize>,
    source: bool,
    /// Le motif de ses equations, et le dernier pas : (matrice, second membre, solution). Si rien n'a bouge, elle sert encore.
    creux: Creux,
    dernier: (Vec<f64>, Vec<f64>, Vec<f64>),
    /// Un ilot ou vivent des charges ou des composants : il lui faut des pas bien plus courts.
    vif: Option<Box<Circuit>>,
    /// Ses antennes, et les ondes qu'il lance.
    antennes: Vec<usize>,
    ondes: Vec<Onde>,
    coups: usize,
    /// Trop vif pour suivre le monde : les appels ou il a pris du retard, et le calcul qui le met en route a part.
    retard: usize,
    ailleurs: Option<ailleurs::Ailleurs>,
}

/// Un conducteur assez grand pour lancer des ondes.
struct Antenne {
    fouet: Fouet,
    /// Son courant (A), et sa resistance de rayonnement a la frequence qu'il porte (ohms).
    courant: f64,
    r: f64,
}

impl Ilot {
    fn place(&self, x: usize) -> usize {
        self.noeuds.binary_search(&x).unwrap()
    }
    /// Y vit-il des composants, des charges qui comptent, ou une membrane ?
    fn est_vif(&self, pieces: &[Posee], bobines: &[Bob]) -> bool {
        let sonne = |piece: usize, f: &dyn Fn(&Membrane) -> bool| pieces[piece].analyse.composants.membranes.iter().any(f);
        self.elements.iter().any(|e| match e {
            Element::Morceau { piece, morceau, .. } => sonne(*piece, &|m| m.morceau == *morceau && !matches!(m.moteur, Moteur::Bobine(_))),
            Element::Bobine(k) => sonne(bobines[*k].piece, &|m| m.moteur == Moteur::Bobine(bobines[*k].k)),
            Element::Pose { .. } => true,
            Element::Garde { piece, k, .. } => pieces[*piece].analyse.composants.gardes[*k].farads > 1e-10,
            _ => false,
        })
    }
}

#[derive(Default)]
struct Topologie {
    ordre: Vec<P3>,
    noeud: Vec<Vec<usize>>,
    /// Le noeud du milieu de chaque bloc du jeu qui conduit.
    coeurs: BTreeMap<P3, usize>,
    tension: Vec<f64>,
    ilots: Vec<Ilot>,
    rotor_de: Vec<Option<usize>>,
    bobines: Vec<Bob>,
    mutuelles: BTreeMap<(usize, usize), f64>,
    couplages: Vec<Couplage>,
    chaleurs: Vec<((usize, usize), (usize, usize), f64)>,
    /// Les bains ou trempent des electrodes, et les creux qui conduisaient quand on les a relies.
    cuves: Vec<Cuve>,
    canaux: Vec<Canal>,
    antennes: Vec<Antenne>,
    bains: Vec<(P3, u16)>,
    /// De chaque morceau : l'aire a l'air du dehors, et le morceau qui l'enferme.
    dehors: Vec<Vec<f64>>,
    enferme: Vec<Vec<f64>>,
    enveloppe: Vec<Option<usize>>,
    roulements: Vec<(usize, usize, f64, f64, f64)>,
    logique: Option<logique::Logique>,
}

#[derive(Default)]
pub struct Machine {
    pub pieces: BTreeMap<P3, Posee>,
    pub blocs: BTreeMap<P3, Bloc>,
    pub rotors: Vec<Rotor>,
    pub evenements: Vec<Evenement>,
    /// Ce qui remplit les creux et y coule.
    pub fluides: Fluides,
    /// Les petits pas du dernier pas, pour en suivre le cout.
    pub petits_pas: u32,
    /// Plus rien n'y change : ni courant, ni temperature, ni rotation.
    pub calme: bool,
    /// Les pas que l'electronique peut faire a chaque appel ; zero : le nombre ordinaire.
    pub effort: usize,
    /// Un circuit qui n'arrive pas a suivre se met en route sur un autre fil de calcul.
    pub a_part: bool,
    /// Rien ne la fixe au monde : c'est un engin, et cette piece est de son chassis.
    pub libre: Option<P3>,
    /// Combien de fois elle s'est reliee.
    pub reliee: u32,
    /// Ses moteurs a propergol, et les jets du dernier pas : les leurs, et ce que la pression chasse des creux.
    pub moteurs: Vec<propergol::Moteur>,
    pub jets: Vec<Jet>,
    /// Les courroies : d'une poulie a l'autre, croisee ou non.
    pub courroies: Vec<(P3, P3, bool)>,
    /// Les joints rompus : la piece, et l'axe le long duquel elle ne tient plus a la suivante.
    pub coupes: BTreeSet<(P3, usize)>,
    /// D'un engin : quelle piece tient a laquelle.
    pub attaches: Vec<(P3, P3)>,
    /// Une piece y a perdu un morceau pendant ce pas : tout est a relire au prochain.
    change: bool,
    topo: Option<Topologie>,
    /// Celle d'avant un changement : ses courants et ses tensions passent a la suivante.
    vieux: Option<Topologie>,
}

/// Les pas ordinaires de l'electronique a chaque appel.
const EFFORT: usize = 2500;

/// La prise d'un morceau sur cette face. Un bobinage est verni : il ne touche que par les bouts de son fil.
fn prise_franche(a: &Analyse, m: usize, face: usize) -> Option<usize> {
    let p = a.prise(m, Some(face))?;
    if !a.morceaux[m].bobine() {
        return Some(p);
    }
    a.bobines.iter().any(|b| b.morceau == m && b.prises.contains(&p) && a.prises[p].ou == Ou::Face(face as u8)).then_some(p)
}

struct Union(Vec<usize>);
impl Union {
    fn racine(&mut self, mut a: usize) -> usize {
        while self.0[a] != a {
            self.0[a] = self.0[self.0[a]];
            a = self.0[a];
        }
        a
    }
    fn unir(&mut self, a: usize, b: usize) {
        let (a, b) = (self.racine(a), self.racine(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// La case de la piece ou tombe cette case du bloc, une fois la piece tournee.
pub fn vers_piece(inv: &Tour, p: [usize; 3]) -> usize {
    let q = tourne_i(inv, p.map(|x| 2 * x as i32 - 15));
    rang(q.map(|x| ((x + 15) / 2) as usize))
}

fn k_piece(vue: &Vue, p: P3) -> usize {
    vue.rang[&p]
}

pub(crate) struct Vue<'a> {
    pub pieces: Vec<&'a Posee>,
    pub tours: Vec<Tour>,
    pub inverses: Vec<Tour>,
    pub rang: BTreeMap<P3, usize>,
    pub ordre: &'a [P3],
}

impl Vue<'_> {
    /// Le morceau qui occupe ce point du monde.
    fn en(&self, p: V3) -> Option<(usize, usize)> {
        let b = bloc_en(p);
        let k = *self.rang.get(&b)?;
        let c = [0, 1, 2].map(|i| (((p[i] / pave() - b[i] as f64) * N as f64) as usize).min(N - 1));
        self.pieces[k].analyse.cases[vers_piece(&self.inverses[k], c)].checked_sub(1).map(|m| (k, m as usize))
    }
    /// Un point de la piece, dans le monde.
    fn monde(&self, k: usize, p: V3) -> V3 {
        plus(au_milieu(self.ordre[k]), tourne(&self.tours[k], p))
    }
}

impl Machine {
    pub fn poser(&mut self, ou: P3, analyse: Arc<Analyse>, tour: u8) {
        self.pieces.insert(ou, Posee::neuve(analyse, tour, T20));
        self.defaire();
    }
    pub fn retirer(&mut self, ou: P3) -> Option<Posee> {
        self.defaire();
        self.pieces.remove(&ou)
    }
    /// Tout est a relier, sans oublier les courants et les tensions.
    fn defaire(&mut self) {
        if let Some(t) = self.topo.take() {
            self.vieux = Some(t);
        }
    }
    /// Le monde a change autour : tout se relie de nouveau au prochain pas.
    pub fn secouer(&mut self) {
        self.defaire();
    }
    pub fn rotor(&self, ou: P3) -> Option<&Rotor> {
        self.rotors.iter().find(|r| r.pieces.contains(&ou))
    }
    /// La tension de chaque prise d'une piece (V), depuis la masse de son circuit.
    pub fn tensions(&self, ou: P3) -> Vec<f64> {
        let Some(t) = &self.topo else { return Vec::new() };
        t.ordre.iter().position(|p| *p == ou).map_or(Vec::new(), |k| t.noeud[k].iter().map(|n| t.tension[*n]).collect())
    }

    fn relier(&mut self, dehors: &dyn Dehors) {
        let ordre: Vec<P3> = self.pieces.keys().copied().collect();
        let np = ordre.len();
        let vue = Vue {
            pieces: self.pieces.values().collect(),
            tours: self.pieces.values().map(|p| tour(p.tour)).collect(),
            inverses: self.pieces.values().map(|p| inverse(&tour(p.tour))).collect(),
            rang: ordre.iter().enumerate().map(|(k, p)| (*p, k)).collect(),
            ordre: &ordre,
        };
        let mut debut = vec![0; np + 1];
        for k in 0..np {
            debut[k + 1] = debut[k] + vue.pieces[k].analyse.prises.len();
        }
        // Qui touche qui, et comment.
        struct Touche {
            a: usize,
            b: usize,
            axe: usize,
            paires: Vec<((usize, usize), f64, f64)>,
            faces: (usize, usize),
        }
        let mut touches = Vec::new();
        let (mut soudees, mut pivots, mut ancres) = (Union((0..np).collect()), Vec::new(), vec![false; np]);
        let mut murs = Vec::new();
        let mut couvert = vec![[0.0f64; 6]; np];
        self.attaches.clear();
        for a in 0..np {
            for f in 0..6 {
                let fa = face_de(tourne_i(&vue.inverses[a], FACES[f]));
                let (pa, q) = (vue.pieces[a], ajoute(ordre[a], FACES[f]));
                let la = pa.analyse.plan.liaisons[fa];
                let Some(&b) = vue.rang.get(&q) else {
                    if (0..256).any(|k| pa.analyse.sur_face(fa, k).is_some_and(|m| pa.analyse.morceaux[m].corps.forme != Forme::Coulisse)) && dehors.solide(q) {
                        match la {
                            Liaison::Soudee => ancres[a] = true,
                            Liaison::Pivot => murs.push((a, f / 2)),
                            Liaison::Libre => {}
                        }
                    }
                    continue;
                };
                if !self.coupes.is_empty() && self.coupes.contains(&(if f % 2 == 0 { ordre[a] } else { q }, f / 2)) {
                    continue;
                }
                let pb = vue.pieces[b];
                let fb = face_de(tourne_i(&vue.inverses[b], FACES[f ^ 1]));
                let mut paires: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
                let mut contact = 0;
                for k in 0..256 {
                    let ca = vers_piece(&vue.inverses[a], du_plat(f, k));
                    let cb = vers_piece(&vue.inverses[b], du_plat(f ^ 1, k));
                    if let (Some(ma), Some(mb)) = (pa.analyse.cases[ca].checked_sub(1), pb.analyse.cases[cb].checked_sub(1)) {
                        let (ka, kb) = (&pa.analyse.morceaux[ma as usize].corps, &pb.analyse.morceaux[mb as usize].corps);
                        // Ce qui coulisse ne tient pas a ce qu'il touche.
                        if ka.forme == Forme::Coulisse || kb.forme == Forme::Coulisse {
                            continue;
                        }
                        let (ta, tb) = (pa.analyse.taille(ca), pb.analyse.taille(cb));
                        if ta.0 | tb.0 != 0 && crate::taille::touche(crate::taille::tournee(ta, pa.tour), f, crate::taille::tournee(tb, pb.tour)) == 0.0 {
                            continue;
                        }
                        contact += 1;
                        let (x, y) = (&pa.analyse.morceaux[ma as usize], &pb.analyse.morceaux[mb as usize]);
                        if self.libre.is_some() && (pa.casse[ma as usize] || pb.casse[mb as usize]) {
                            // Un boulon fondu ne tient plus.
                            contact -= 1;
                            continue;
                        }
                        let e = paires.entry((ma as usize, mb as usize)).or_default();
                        e.0 += x.montre(fa / 2).min(y.montre(fb / 2));
                        e.1 += x.chaleur_vers(fa / 2, y, fb / 2);
                    }
                }
                couvert[a][fa] = contact as f64 / 256.0;
                if contact == 0 || a > b {
                    continue;
                }
                let lb = pb.analyse.plan.liaisons[fb];
                if self.libre.is_some() && la != Liaison::Libre && lb != Liaison::Libre {
                    self.attaches.push((ordre[a], q));
                }
                if la == Liaison::Pivot || lb == Liaison::Pivot {
                    pivots.push((a, b, f / 2));
                } else if la == Liaison::Soudee && lb == Liaison::Soudee {
                    soudees.unir(a, b);
                }
                touches.push(Touche { a, b, axe: f / 2, paires: paires.into_iter().map(|(k, v)| (k, v.0, v.1)).collect(), faces: (fa, fb) });
            }
        }

        // Ce qui tourne : un groupe que rien n'ancre, tenu par des paliers tous sur le meme axe.
        let groupe: Vec<usize> = (0..np).map(|k| soudees.racine(k)).collect();
        let mut ancre = vec![false; np];
        let mut masse = vec![0.0; np];
        for k in 0..np {
            ancre[groupe[k]] |= ancres[k];
            masse[groupe[k]] += vue.pieces[k].analyse.masse;
        }
        let mut paliers: BTreeMap<usize, Vec<(usize, V3)>> = BTreeMap::new();
        let mut membre: Vec<Option<usize>> = Vec::new();
        let mut porteurs: Vec<(usize, Option<usize>)> = Vec::new();
        let ligne = |k: usize, axe: usize| {
            let mut c = au_milieu(ordre[k]);
            c[axe] = 0.0;
            (axe, c)
        };
        if let Some(p) = self.libre {
            // Un engin : de son chassis, on suit les paliers de proche en proche. Un groupe que tiennent des paliers d'axes
            // differents ne tourne pas : il est du meme bloc que ce qui le porte.
            let racine = vue.rang.get(&p).map_or_else(|| (0..np).max_by(|a, b| masse[*a].total_cmp(&masse[*b]).then(b.cmp(a))).unwrap_or(0), |k| groupe[*k]);
            membre = vec![None; np];
            let (mut vus, mut file, mut i) = (BTreeMap::from([(racine, usize::MAX)]), vec![racine], 0);
            while i < file.len() {
                let g = file[i];
                i += 1;
                let mut voisins: BTreeMap<usize, Vec<(usize, V3)>> = BTreeMap::new();
                for (a, b, axe) in &pivots {
                    let (ga, gb) = (groupe[*a], groupe[*b]);
                    if ga != gb && (ga == g || gb == g) {
                        voisins.entry(if ga == g { gb } else { ga }).or_default().push(ligne(if ga == g { *b } else { *a }, *axe));
                    }
                }
                for (h, l) in voisins {
                    if vus.contains_key(&h) {
                        continue;
                    }
                    let moi = vus[&g];
                    let droit = l.iter().all(|x| x.0 == l[0].0 && norme(moins(x.1, l[0].1)) < 1e-6 * pave());
                    vus.insert(h, if droit { porteurs.push((h, (moi != usize::MAX).then_some(moi))); porteurs.len() - 1 } else { moi });
                    if droit {
                        paliers.insert(h, vec![l[0]]);
                    }
                    file.push(h);
                }
            }
            for k in 0..np {
                membre[k] = vus.get(&groupe[k]).copied().filter(|m| *m != usize::MAX);
            }
            pivots.clear();
            murs.clear();
        }
        for (a, b, axe) in pivots {
            let (ga, gb) = (groupe[a], groupe[b]);
            if ga == gb || (ancre[ga] && ancre[gb]) {
                continue;
            }
            let libre = if ancre[ga] || (!ancre[gb] && masse[gb] < masse[ga]) { b } else { a };
            paliers.entry(groupe[libre]).or_default().push(ligne(libre, axe));
        }
        for (a, axe) in murs {
            if !ancre[groupe[a]] {
                paliers.entry(groupe[a]).or_default().push(ligne(a, axe));
            }
        }
        let anciens = std::mem::take(&mut self.rotors);
        let mut rotor_de = vec![None; np];
        let mut rotors: Vec<Rotor> = Vec::new();
        let mut paliers: Vec<(usize, Vec<(usize, V3)>, Option<usize>)> = paliers.into_iter().map(|(g, l)| (g, l, None)).collect();
        if self.libre.is_some() {
            // Un porteur vient avant ce qu'il porte.
            paliers = porteurs.iter().map(|(g, p)| (*g, paliers.iter().find(|x| x.0 == *g).unwrap().1.clone(), *p)).collect();
        }
        for (g, l, porteur) in paliers {
            let (axe, centre) = l[0];
            if l.iter().any(|x| x.0 != axe || norme(moins(x.1, centre)) > 1e-6 * pave()) {
                continue;
            }
            let membres: Vec<usize> = if self.libre.is_some() { (0..np).filter(|k| membre[*k] == Some(rotors.len())).collect() } else { (0..np).filter(|k| groupe[*k] == g).collect() };
            let (mut inertie, mut m, mut rayon, mut traction, mut volume, mut balourd) = (0.0, 0.0, 0.0f64, f64::INFINITY, 0.0, [0.0; 3]);
            for &k in &membres {
                let an = &vue.pieces[k].analyse;
                let axe_l = tourne_i(&vue.inverses[k], FACES[2 * axe]).iter().position(|x| *x != 0).unwrap();
                let mut r = moins(au_milieu(ordre[k]), centre);
                r[axe] = 0.0;
                let c = tourne(&vue.tours[k], an.centre);
                inertie += an.inertie[axe_l] + 2.0 * an.masse * scalaire(r, c) + an.masse * scalaire(r, r);
                m += an.masse;
                balourd = plus(balourd, fois(plus(r, c), an.masse));
                volume += an.morceaux.iter().map(|x| x.volume).sum::<f64>();
                rayon = rayon.max(norme(r) + an.rayon[axe_l]);
                traction = traction.min(an.traction);
            }
            // Un rotor garde son elan quand on change une autre piece.
            let vieux = anciens.iter().find(|r| r.axe == axe && r.centre == centre && r.pieces.iter().any(|p| membres.iter().any(|k| ordre[*k] == *p)));
            let (angle, vitesse) = vieux.map_or((0.0, 0.0), |r| (r.angle, r.vitesse * if self.libre.is_some() { 1.0 } else { (r.inertie / inertie.max(1e-9 * pave3() * pave() * pave())).min(1.0) }));
            let butees = vieux.filter(|r| r.pieces.len() == membres.len()).and_then(|r| r.butees);
            for &k in &membres {
                rotor_de[k] = Some(rotors.len());
            }
            rotors.push(Rotor { pieces: membres.iter().map(|k| ordre[*k]).collect(), axe, centre, inertie: inertie.max(1e-6 * pave3() * pave() * pave()), masse: m, rayon, angle, vitesse, bloque: None, magnetique: 0.0, souffle: 0.0, traction, densite: m / volume.max(1e-9), balourd: fois(balourd, 1.0 / m.max(1e-9)), porteur, butees });
        }
        let portes: Vec<Option<usize>> = rotors.iter().map(|r| r.porteur).collect();
        for (n, r) in rotors.iter_mut().enumerate() {
            if self.libre.is_some() {
                let connu = anciens.iter().any(|a| a.axe == r.axe && a.centre == r.centre && a.pieces == r.pieces);
                if !connu {
                    r.butees = course(&vue, r, n, &rotor_de, &portes);
                }
                continue;
            }
            r.bloque = obstacle(&vue, r, n, &rotor_de, dehors);
            if r.bloque.is_some() {
                r.vitesse = 0.0;
            }
        }

        let fluides = Fluides::relier(std::mem::take(&mut self.fluides), &vue, &rotor_de, &rotors, dehors);
        let mut fluides = fluides;
        fluides.electrifier(|k, m| conduit(vue.pieces[k].analyse.morceaux[m].corps.m()));
        // Les noeuds : les prises que des contacts francs reunissent.
        let total = debut[np];
        let mut u = Union((0..total).collect());
        let mut elements: Vec<Element> = Vec::new();
        let semi = |p: (usize, usize)| vue.pieces[p.0].analyse.morceaux[p.1].corps.m().semi.as_ref();
        let relie = |u: &mut Union, elements: &mut Vec<Element>, pa: (usize, usize), pb: (usize, usize), genre: Jonction, a: usize, b: usize| match genre {
            Jonction::Franche => u.unir(a, b),
            Jonction::Bain { tension, resistance } => elements.push(Element::Bain { a, b, metal: pa, bain: pb, tension, resistance }),
            Jonction::Diode { aire } | Jonction::Barriere { aire } => {
                let genre = elec::Jonction::entre(semi(pa), semi(pb), aire, [0.0; 2]);
                elements.push(Element::Jonction { a, b, genre, p: if semi(pa).is_some() { pa } else { pb } });
            }
        };
        for k in 0..np {
            let an = &vue.pieces[k].analyse;
            for (n, c) in an.contacts.iter().enumerate() {
                let (pa, pb) = ((k, an.prises[c.a].morceau), (k, an.prises[c.b].morceau));
                if let (Jonction::Diode { aire }, Some(part)) = (c.genre, an.composants.partages.get(&n)) {
                    elements.push(Element::Jonction { a: debut[k] + c.a, b: debut[k] + c.b, genre: elec::Jonction::entre(semi(pa), semi(pb), aire, *part), p: pa });
                    continue;
                }
                relie(&mut u, &mut elements, pa, pb, c.genre, debut[k] + c.a, debut[k] + c.b);
            }
            for (n, g) in an.composants.gardes.iter().enumerate() {
                elements.push(Element::Garde { piece: k, k: n, a: debut[k] + g.a, b: debut[k] + g.b });
            }
            for (n, p) in an.composants.poses.iter().enumerate() {
                elements.push(Element::Pose { piece: k, k: n, noeuds: p.bornes.iter().map(|b| debut[k] + b).collect() });
            }
        }
        let mut chaleurs = Vec::new();
        for t in &touches {
            let (pa, pb) = (&vue.pieces[t.a].analyse, &vue.pieces[t.b].analyse);
            let tourne = rotor_de[t.a] != rotor_de[t.b];
            for ((ma, mb), aire, g) in &t.paires {
                // Un palier ou un balai passe la chaleur dix fois moins bien.
                chaleurs.push(((t.a, *ma), (t.b, *mb), if tourne { g * 0.1 } else { *g }));
                if tourne {
                    continue;
                }
                let (Some(x), Some(y)) = (prise_franche(pa, *ma, t.faces.0), prise_franche(pb, *mb, t.faces.1)) else { continue };
                if let Some(c) = jonction(0, pa.morceaux[*ma].corps.m(), 1, pb.morceaux[*mb].corps.m(), *aire) {
                    let bouts = [((t.a, *ma), debut[t.a] + x), ((t.b, *mb), debut[t.b] + y)];
                    relie(&mut u, &mut elements, bouts[c.a].0, bouts[c.b].0, c.genre, bouts[c.a].1, bouts[c.b].1);
                }
            }
            let _ = t.axe;
        }
        let mut bobines: Vec<Bob> = Vec::new();
        for k in 0..np {
            let an = &vue.pieces[k].analyse;
            for (n, m) in an.morceaux.iter().enumerate() {
                if m.conduit() && !m.bobine() && m.prises.len() > 1 {
                    elements.push(Element::Morceau { piece: k, morceau: n, noeuds: m.prises.iter().map(|p| debut[k] + p).collect() });
                }
            }
            for (n, b) in an.bobines.iter().enumerate() {
                let bouts = b.bouts.iter().map(|x| Bout { ou: vue.monde(k, x.ou), dl: tourne(&vue.tours[k], x.dl), cote: x.cote }).collect();
                elements.push(Element::Bobine(bobines.len()));
                bobines.push(Bob { piece: k, k: n, a: debut[k] + b.prises[0], b: debut[k] + b.prises[1], rotor: rotor_de[k], courant: 0.0, bouts });
            }
        }
        for (n, r) in rotors.iter().enumerate() {
            let table = frottements(&vue, r, n, &rotor_de, &debut, self.libre.is_some());
            if table.iter().any(|t| !t.is_empty()) {
                elements.push(Element::Frotte { rotor: n, table });
            }
        }
        let mut total = total;
        // Les blocs du jeu : leurs noeuds, puis ce qui les touche.
        let mut coeurs: BTreeMap<P3, Vec<usize>> = BTreeMap::new();
        for (p, b) in &self.blocs {
            let n = match b.role {
                Role::Source { .. } => 2,
                Role::Relais { .. } => 4,
                _ => 1,
            };
            coeurs.insert(*p, (total..total + n).collect());
            u.0.extend(total..total + n);
            total += n;
        }
        // Ce que montre la face `f` de cette case : des noeuds, et la resistance qui y mene.
        let blocs = &self.blocs;
        let montre = |p: P3, f: usize, fil: bool| -> (Vec<usize>, f64) {
            if let Some(&k) = vue.rang.get(&p) {
                let an = &vue.pieces[k].analyse;
                let fl = face_de(tourne_i(&vue.inverses[k], FACES[f]));
                let mut l: Vec<(usize, usize)> = (0..an.morceaux.len()).filter(|m| an.morceaux[*m].conduit() && an.morceaux[*m].au_bord[fl] > 0.0).filter_map(|m| Some((m, prise_franche(an, m, fl)?))).collect();
                if fil && l.len() > 1 {
                    // Un fil pose au sol touche le conducteur le plus proche du bas de la face.
                    let bas = |m: usize| (0..256).filter(|k| {
                        let c = vers_piece(&vue.inverses[k_piece(&vue, p)], du_plat(f, *k));
                        an.cases[c] as usize == m + 1
                    }).map(|k| {
                        let c = du_plat(f, k);
                        let cote = [0, 2].into_iter().filter(|a| *a != f / 2).map(|a| (c[a] as f64 - 7.5).abs()).sum::<f64>();
                        c[1] as f64 + 0.1 * cote
                    }).fold(f64::INFINITY, f64::min);
                    let choix = l.iter().copied().min_by(|a, b| bas(a.0).total_cmp(&bas(b.0))).unwrap();
                    l = vec![choix];
                }
                return (l.into_iter().map(|x| debut[k] + x.1).collect(), 0.0);
            }
            let Some(b) = blocs.get(&p) else { return (Vec::new(), 0.0) };
            let c = &coeurs[&p];
            let n = match b.role {
                Role::Fil { .. } if f != 2 => vec![c[0]],
                Role::Masse => vec![c[0]],
                Role::Source { plus, .. } if f == plus => vec![c[0]],
                Role::Source { plus, .. } if f == plus ^ 1 => vec![c[1]],
                Role::Relais { avant, .. } if f / 2 != 1 => vec![c[if f == avant { 0 } else if f == avant ^ 1 { 1 } else { 2 + f % 2 }]],
                _ => Vec::new(),
            };
            (n, b.demi())
        };
        let est_fil = |p: &P3| matches!(blocs.get(p).map(|b| &b.role), Some(Role::Fil { .. }));
        let fil_ou_rien = |p: P3| est_fil(&p).then_some(p);
        for (p, b) in blocs {
            match &b.role {
                Role::Recepteur { lieux, .. } => {
                    let mut bouts = Vec::new();
                    for l in lieux {
                        for f in 0..6 {
                            let q = ajoute(*l, FACES[f]);
                            if !lieux.contains(&q) {
                                bouts.extend(montre(q, f ^ 1, false).0);
                            }
                        }
                    }
                    if bouts.len() > 1 {
                        elements.push(Element::Etoile { ou: *p, centre: coeurs[p][0], bouts });
                    }
                }
                Role::Contact { .. } => {
                    let bouts: Vec<usize> = (0..6).flat_map(|f| montre(ajoute(*p, FACES[f]), f ^ 1, false).0).collect();
                    if bouts.len() > 1 {
                        elements.push(Element::Etoile { ou: *p, centre: coeurs[p][0], bouts });
                    }
                }
                _ => {
                    for f in 0..6 {
                        let q = ajoute(*p, FACES[f]);
                        // Deux blocs du jeu ne se comptent qu'une fois.
                        if blocs.contains_key(&q) && q < *p {
                            continue;
                        }
                        let ((mine, ra), (autre, rb)) = (montre(*p, f, est_fil(&q)), montre(q, f ^ 1, est_fil(p)));
                        for x in &mine {
                            for y in &autre {
                                elements.push(Element::Ohm { a: *x, b: *y, g: 1.0 / (ra + rb), fils: [fil_ou_rien(*p), fil_ou_rien(q)] });
                            }
                        }
                    }
                    if let Role::Fil { vers } = &b.role {
                        for q in vers.iter().filter(|q| **q > *p && est_fil(q)) {
                            elements.push(Element::Ohm { a: coeurs[p][0], b: coeurs[q][0], g: SECTION_FIL / RHO_CUIVRE, fils: [Some(*p), Some(*q)] });
                        }
                    }
                    let c = &coeurs[p];
                    match b.role {
                        Role::Source { .. } => elements.push(Element::Source { ou: *p, plus: c[0], moins: c[1] }),
                        Role::Relais { .. } => elements.push(Element::Relais { ou: *p, contact: [c[0], c[1]], bobine: [c[2], c[3]] }),
                        _ => {}
                    }
                }
            }
        }
        // Les bains qui conduisent : tout ce qui conduit et y trempe est une electrode, et deux bains qui se touchent se parlent.
        let bains = fluides.conducteurs();
        let mut cuves: Vec<Cuve> = Vec::new();
        let mut canaux: Vec<Canal> = Vec::new();
        let mut milieux_ = Vec::new();
        for (c, (ou, graine)) in bains.iter().enumerate() {
            let milieu = total;
            total += 2;
            let mut trempes: Vec<Trempe> = Vec::new();
            let mut racines = Vec::new();
            for (k, m) in fluides.mouilles(*ou, *graine) {
                let mo = &vue.pieces[k].analyse.morceaux[m];
                let Some(prise) = mo.prises.first().filter(|_| conduit(mo.corps.m()) && !mo.bobine() && rotor_de[k].is_none()) else { continue };
                elements.push(Element::Trempe { a: debut[k] + prise, b: total, cuve: c, qui: trempes.len() });
                elements.push(Element::Canal { a: total, b: milieu, k: canaux.len() });
                canaux.push(Canal { quoi: (c, trempes.len()), par: Par::Peau, g: 0.0 });
                trempes.push(Trempe { piece: k, morceau: m, voies: Vec::new(), courants: Vec::new(), ecart: cube(), bas: 0.0, tas: 0.0, g: 0.0, u: 0.0 });
                // Le tas de metal du fond les relie, s'il les touche.
                elements.push(Element::Canal { a: debut[k] + prise, b: milieu + 1, k: canaux.len() });
                canaux.push(Canal { quoi: (c, trempes.len() - 1), par: Par::Tas, g: 0.0 });
                racines.push((k, m, u.racine(debut[k] + prise)));
                total += 1;
            }
            for (e, x) in trempes.iter_mut().zip(fluides.ecarts(*ou, *graine, &racines)) {
                (e.ecart, e.bas) = x;
            }
            cuves.push(Cuve { ou: *ou, graine: *graine, trempes });
            milieux_.push(milieu);
        }
        for a in 0..cuves.len() {
            for b in 0..a {
                if fluides.canal(&cuves[a], &cuves[b]) > 0.0 {
                    elements.push(Element::Canal { a: milieux_[a], b: milieux_[b], k: canaux.len() });
                    canaux.push(Canal { quoi: (a, b), par: Par::Bain, g: 0.0 });
                }
            }
        }
        u.0.extend(u.0.len()..total);
        // Une racine, un noeud.
        let mut numero = vec![usize::MAX; total];
        let mut n = 0;
        for x in 0..total {
            let r = u.racine(x);
            if numero[r] == usize::MAX {
                numero[r] = n;
                n += 1;
            }
            numero[x] = numero[r];
        }
        let f = |x: &mut usize| *x = numero[*x];
        for e in &mut elements {
            match e {
                Element::Morceau { noeuds, .. } | Element::Pose { noeuds, .. } => noeuds.iter_mut().for_each(f),
                Element::Etoile { centre, bouts, .. } => {
                    f(centre);
                    bouts.iter_mut().for_each(f);
                    bouts.sort();
                    bouts.dedup();
                }
                Element::Relais { contact, bobine, .. } => contact.iter_mut().chain(bobine).for_each(f),
                Element::Bain { a, b, .. } | Element::Jonction { a, b, .. } | Element::Garde { a, b, .. } | Element::Ohm { a, b, .. } | Element::Trempe { a, b, .. } | Element::Canal { a, b, .. } | Element::Source { plus: a, moins: b, .. } => {
                    f(a);
                    f(b);
                }
                Element::Bobine(_) | Element::Antenne { .. } | Element::Puce { .. } | Element::Broche { .. } => {}
                Element::Frotte { table, .. } => {
                    for t in table {
                        t.iter_mut().for_each(|(a, b)| {
                            f(a);
                            f(b);
                        });
                        t.sort();
                        t.dedup();
                    }
                }
            }
        }
        for b in &mut bobines {
            f(&mut b.a);
            f(&mut b.b);
        }
        let trace = logique::Trace::suivre(&vue, &debut, &numero, n, &mut elements, &bobines);

        // Le magnetisme.
        let mut mutuelles = BTreeMap::new();
        let mut couplages = Vec::new();
        let loin = |a: usize, b: usize| norme(moins(ordre[a].map(|x| x as f64), ordre[b].map(|x| x as f64))) > PORTEE;
        let bob = |b: &Bob| &vue.pieces[b.piece].analyse.bobines[b.k];
        // De deux groupes, le rotor que l'autre porte.
        let porte = |a: Option<usize>, b: Option<usize>| match (a, b) {
            (Some(r), b) if a != b && rotors[r].porteur == b => Some(r),
            (a, Some(r)) if a != b && rotors[r].porteur == a => Some(r),
            _ => None,
        };
        for i in 0..bobines.len() {
            let (x, bx) = (&bobines[i], bob(&bobines[i]));
            mutuelles.insert((i, i), bx.inductance * bx.noyau);
            for j in i + 1..bobines.len() {
                let (y, by) = (&bobines[j], bob(&bobines[j]));
                if loin(x.piece, y.piece) {
                    continue;
                }
                let k = (bx.noyau * by.noyau).sqrt();
                let max = 0.98 * (bx.inductance * by.inductance).sqrt() * k;
                if x.rotor == y.rotor {
                    let m = (mutuelle(&x.bouts, &y.bouts, false) * k).clamp(-max, max);
                    if m.abs() > 1e-3 * max {
                        mutuelles.insert((i, j), m);
                    }
                } else if let Some(r) = porte(x.rotor, y.rotor) {
                    let (mobile, fixe) = if x.rotor == Some(r) { (&x.bouts, &y.bouts) } else { (&y.bouts, &x.bouts) };
                    let t = Table::de((0..ANGLES).map(|a| (mutuelle(&tournes(mobile, &rotors[r], a), fixe, false) * k).clamp(-max, max)).collect());
                    couplages.push(Couplage::Bobines { a: i, b: j, rotor: r, t });
                }
            }
        }
        let mut aimants: Vec<((usize, usize), Vec<Dipole>)> = Vec::new();
        for k in 0..np {
            for d in &vue.pieces[k].analyse.dipoles {
                let v = Dipole { ou: vue.monde(k, d.ou), moment: tourne(&vue.tours[k], d.moment), morceau: d.morceau };
                match aimants.last_mut() {
                    Some((q, l)) if *q == (k, d.morceau) => l.push(v),
                    _ => aimants.push(((k, d.morceau), vec![v])),
                }
            }
        }
        for (i, b) in bobines.iter().enumerate() {
            for ((k, m), l) in &aimants {
                let (Some(r), true) = (porte(b.rotor, rotor_de[*k]), !loin(b.piece, *k)) else { continue };
                let noyau = bob(b).noyau;
                // Le flux d'un aimant dans la bobine : son moment dans le champ que ferait un ampere.
                let valeur = (0..ANGLES).map(|a| {
                    let sens = if b.rotor == Some(r) { -1.0 } else { 1.0 };
                    let angle = sens * a as f64 / ANGLES as f64 * TAU;
                    let u = axe(rotors[r].axe);
                    l.iter().map(|d| scalaire(pivote(d.moment, u, angle), champ(&b.bouts, plus(rotors[r].centre, pivote(moins(d.ou, rotors[r].centre), u, angle))))).sum::<f64>() * noyau
                }).collect();
                couplages.push(Couplage::Aimant { bobine: i, piece: *k, morceau: *m, rotor: r, t: Table::de(valeur) });
            }
        }
        for i in 0..aimants.len() {
            for j in 0..i {
                let ((ka, ma), la) = &aimants[i];
                let ((kb, mb), lb) = &aimants[j];
                let Some(r) = porte(rotor_de[*ka], rotor_de[*kb]) else { continue };
                let (mobile, fixe) = if rotor_de[*ka] == Some(r) { (la, lb) } else { (lb, la) };
                if loin(*ka, *kb) {
                    continue;
                }
                let u = axe(rotors[r].axe);
                let valeur = (0..ANGLES).map(|a| {
                    let angle = a as f64 / ANGLES as f64 * TAU;
                    let tournes: Vec<(V3, V3)> = mobile.iter().map(|d| (plus(rotors[r].centre, pivote(moins(d.ou, rotors[r].centre), u, angle)), pivote(d.moment, u, angle))).collect();
                    -MU0 / (4.0 * PI) * tournes.iter().map(|(p, m)| fixe.iter().map(|d| {
                        let v = moins(*p, d.ou);
                        let r2 = scalaire(v, v).max(cube() * cube());
                        let r1 = r2.sqrt();
                        (3.0 * scalaire(*m, v) * scalaire(d.moment, v) / r2 - scalaire(*m, d.moment)) / (r2 * r1)
                    }).sum::<f64>()).sum::<f64>()
                }).collect();
                couplages.push(Couplage::Aimants { a: (*ka, *ma), b: (*kb, *mb), rotor: r, t: Table::de(valeur) });
            }
        }

        // La terre, et les grands conducteurs des circuits vifs, qui lui parlent de loin.
        let mut antennes = Vec::new();
        {
            let positions = |f: &mut dyn FnMut(P3, usize, f64)| {
                for k in 0..np {
                    for m in vue.pieces[k].analyse.morceaux.iter().filter(|m| m.corps.m().nature == Nature::Metal && !m.bobine()) {
                        if let Some(p) = m.prises.first() {
                            f(ordre[k], numero[debut[k] + p], if m.corps.forme == Forme::Fil { 0.5 * m.corps.d() } else { 0.05 });
                        }
                    }
                }
                for (p, c) in &coeurs {
                    if matches!(self.blocs[p].role, Role::Fil { .. } | Role::Masse) {
                        f(*p, numero[c[0]], if self.blocs[p].role == Role::Masse { 0.3 } else { 0.002 });
                    }
                }
            };
            let terre = n;
            let mut prend: Vec<Element> = Vec::new();
            for k in 0..np {
                for f in 0..6 {
                    let q = ajoute(ordre[k], FACES[f]);
                    if vue.rang.contains_key(&q) || self.blocs.contains_key(&q) {
                        continue;
                    }
                    let Some(rho) = dehors.terre(q) else { continue };
                    let fa = face_de(tourne_i(&vue.inverses[k], FACES[f]));
                    let an = &vue.pieces[k].analyse;
                    for (m, x) in an.morceaux.iter().enumerate().filter(|x| x.1.conduit() && x.1.au_bord[fa] > 0.0) {
                        if let Some(p) = prise_franche(an, m, fa) {
                            prend.push(Element::Ohm { a: numero[debut[k] + p], b: terre, g: 4.0 * (x.au_bord[fa] / PI).sqrt() / rho, fils: [None; 2] });
                        }
                    }
                }
            }
            for (p, c) in coeurs.iter().filter(|c| self.blocs[c.0].role == Role::Masse) {
                for rho in FACES.iter().filter_map(|f| dehors.terre(ajoute(*p, *f))) {
                    prend.push(Element::Ohm { a: numero[c[0]], b: terre, g: 4.0 * (1.0 / PI).sqrt() / rho, fils: [None; 2] });
                }
            }
            // Ce que du metal relie ne fait qu'un conducteur ; et les circuits ou vivent des composants.
            let (mut metal, mut tout) = (Union((0..n).collect()), Union((0..n).collect()));
            for e in &elements {
                match e {
                    Element::Morceau { piece, morceau, noeuds } => {
                        let fil = vue.pieces[*piece].analyse.morceaux[*morceau].corps.m().resistivite < 1e-5;
                        for w in noeuds.windows(2) {
                            tout.unir(w[0], w[1]);
                            if fil {
                                metal.unir(w[0], w[1]);
                            }
                        }
                    }
                    Element::Ohm { a, b, .. } => {
                        metal.unir(*a, *b);
                        tout.unir(*a, *b);
                    }
                    Element::Pose { noeuds, .. } => noeuds.windows(2).for_each(|w| tout.unir(w[0], w[1])),
                    Element::Etoile { centre, bouts, .. } => bouts.iter().for_each(|b| tout.unir(*centre, *b)),
                    Element::Jonction { a, b, .. } | Element::Garde { a, b, .. } | Element::Bain { a, b, .. } | Element::Source { plus: a, moins: b, .. } => tout.unir(*a, *b),
                    Element::Bobine(k) => tout.unir(bobines[*k].a, bobines[*k].b),
                    Element::Broche { a, plus, moins, .. } => {
                        tout.unir(*a, *plus);
                        tout.unir(*a, *moins);
                    }
                    Element::Puce { plus, moins, .. } => tout.unir(*plus, *moins),
                    _ => {}
                }
            }
            let mut vifs = std::collections::BTreeSet::new();
            for e in &elements {
                match e {
                    Element::Pose { noeuds, .. } => {
                        vifs.insert(tout.racine(noeuds[0]));
                    }
                    Element::Jonction { a, .. } | Element::Garde { a, .. } => {
                        vifs.insert(tout.racine(*a));
                    }
                    _ => {}
                }
            }
            let mut reseaux: BTreeMap<usize, (f64, std::collections::BTreeSet<P3>)> = BTreeMap::new();
            positions(&mut |p, x, rayon| {
                if vifs.contains(&tout.racine(x)) {
                    let e = reseaux.entry(metal.racine(x)).or_insert((rayon, Default::default()));
                    e.0 = e.0.min(rayon);
                    e.1.insert(p);
                }
            });
            let sol = ordre.iter().chain(self.blocs.keys()).map(|p| p[1]).min().unwrap_or(0) as f64 * pave();
            for (noeud, (rayon, l)) in reseaux {
                let pied = *l.iter().min_by_key(|p| p[1]).unwrap();
                let chemin = l.iter().map(|p| (0..3).map(|k| (p[k] - pied[k]).abs()).sum::<i32>()).max().unwrap();
                if chemin < 2 {
                    continue;
                }
                let hauteurs: Vec<f64> = l.iter().map(|p| (p[1] as f64 + 0.5) * pave()).collect();
                let fouet = Fouet::de(&hauteurs, sol, (chemin as f64 + 1.0) * pave(), rayon);
                prend.push(Element::Antenne { a: noeud, milieu: n + 1 + antennes.len(), terre, k: antennes.len() });
                // Rien n'isole tout a fait : un milliard d'ohms, sans quoi ce qui ne touche pas la terre mettrait des heures a s'y faire.
                prend.push(Element::Ohm { a: noeud, b: terre, g: 1e-9, fils: [None; 2] });
                antennes.push(Antenne { r: fouet.rayonne(fouet.resonance()), fouet, courant: 0.0 });
            }
            if !prend.is_empty() {
                n += 1 + antennes.len();
                elements.extend(prend);
            }
        }

        // Les ilots : ce que des conducteurs ou un champ relient.
        let mut circuit = Union((0..n).collect());
        for e in &elements {
            match e {
                Element::Antenne { a, milieu, terre, .. } => {
                    circuit.unir(*a, *milieu);
                    circuit.unir(*a, *terre);
                }
                Element::Morceau { noeuds, .. } | Element::Pose { noeuds, .. } => noeuds.windows(2).for_each(|w| circuit.unir(w[0], w[1])),
                Element::Etoile { centre, bouts, .. } => bouts.iter().for_each(|b| circuit.unir(*centre, *b)),
                Element::Bain { a, b, .. } | Element::Jonction { a, b, .. } | Element::Garde { a, b, .. } | Element::Ohm { a, b, .. } | Element::Trempe { a, b, .. } | Element::Canal { a, b, .. } | Element::Source { plus: a, moins: b, .. } => circuit.unir(*a, *b),
                Element::Relais { contact, bobine, .. } => {
                    circuit.unir(contact[0], contact[1]);
                    circuit.unir(bobine[0], bobine[1]);
                }
                Element::Bobine(k) => circuit.unir(bobines[*k].a, bobines[*k].b),
                Element::Puce { plus, moins, .. } => circuit.unir(*plus, *moins),
                Element::Broche { a, plus, moins, .. } => {
                    circuit.unir(*a, *plus);
                    circuit.unir(*a, *moins);
                }
                Element::Frotte { table, .. } => table.iter().flatten().for_each(|(a, b)| circuit.unir(*a, *b)),
            }
        }
        let mut ilot = Union(circuit.0.clone());
        let liens = mutuelles.keys().copied().chain(couplages.iter().filter_map(|c| if let Couplage::Bobines { a, b, .. } = c { Some((*a, *b)) } else { None }));
        for (a, b) in liens {
            ilot.unir(bobines[a].a, bobines[b].a);
        }
        let mut lots: BTreeMap<usize, Ilot> = BTreeMap::new();
        for e in elements {
            let x = match &e {
                Element::Morceau { noeuds, .. } | Element::Pose { noeuds, .. } => noeuds[0],
                Element::Etoile { centre, .. } => *centre,
                Element::Relais { contact, bobine, .. } => {
                    ilot.unir(contact[0], bobine[0]);
                    contact[0]
                }
                Element::Bain { a, .. } | Element::Jonction { a, .. } | Element::Garde { a, .. } | Element::Ohm { a, .. } | Element::Trempe { a, .. } | Element::Canal { a, .. } | Element::Source { plus: a, .. } => *a,
                Element::Bobine(k) => bobines[*k].a,
                Element::Antenne { a, .. } | Element::Broche { a, .. } | Element::Puce { plus: a, .. } => *a,
                Element::Frotte { table, .. } => table.iter().flatten().next().unwrap().0,
            };
            // Un frottement sert plusieurs circuits : il les reunit.
            if let Element::Frotte { table, .. } = &e {
                let l: Vec<usize> = table.iter().flatten().map(|p| p.0).collect();
                l.iter().for_each(|y| ilot.unir(x, *y));
            }
            lots.entry(x).or_insert_with(|| Ilot { elements: Vec::new(), noeuds: Vec::new(), masses: Vec::new(), reperes: Vec::new(), bobines: Vec::new(), source: false, creux: Creux::default(), dernier: Default::default(), vif: None, antennes: Vec::new(), ondes: Vec::new(), coups: 0, retard: 0, ailleurs: None }).elements.push(e);
        }
        let mut ilots: BTreeMap<usize, Ilot> = BTreeMap::new();
        for (x, l) in lots {
            let r = ilot.racine(x);
            match ilots.get_mut(&r) {
                Some(i) => i.elements.extend(l.elements),
                None => {
                    ilots.insert(r, l);
                }
            }
        }
        for x in 0..n {
            if let Some(i) = ilots.get_mut(&ilot.racine(x)) {
                i.noeuds.push(x);
                if circuit.racine(x) == x {
                    i.masses.push(x);
                }
            }
        }
        for i in ilots.values_mut() {
            i.bobines = i.elements.iter().filter_map(|e| if let Element::Bobine(k) = e { Some(*k) } else { None }).collect();
            i.bobines.sort();
            i.antennes = i.elements.iter().filter_map(|e| if let Element::Antenne { k, .. } = e { Some(*k) } else { None }).collect();
            let moins: Vec<(usize, usize)> = i.elements.iter().filter_map(|e| if let Element::Source { moins, .. } = e { Some((circuit.racine(*moins), *moins)) } else { None }).collect();
            i.reperes = i.noeuds.iter().map(|x| circuit.racine(*x)).map(|r| moins.iter().find(|m| m.0 == r).map_or(r, |m| m.1)).collect();
            i.source = !i.bobines.is_empty() || i.elements.iter().any(|e| matches!(e, Element::Bain { .. } | Element::Source { .. } | Element::Trempe { .. }));
        }

        // Des roues qui se touchent roulent l'une sur l'autre.
        let mut roulements = Vec::new();
        for (a, b, croisee) in &self.courroies {
            // Une courroie de cuir de dix centimetres tire un quintal et demi avant de patiner.
            let bout = |p: &P3| { let k = *vue.rang.get(p)?; let r = rotor_de[k]?; let c = moins(au_milieu(ordre[k]), rotors[r].centre); let x = rotors[r].axe; Some((r, x, (0..3).filter(|i| *i != x).map(|i| c[i].abs()).fold(0.0, f64::max), vue.pieces[k].analyse.rayon[tourne_i(&vue.inverses[k], FACES[2 * x]).iter().position(|v| *v != 0).unwrap()])) };
            if let (Some(a), Some(b)) = (bout(a), bout(b)) {
                if a.0 != b.0 && a.1 == b.1 && a.2 < 0.01 && b.2 < 0.01 {
                    roulements.push((a.0, b.0, a.3, if *croisee { b.3 } else { -b.3 }, 1500.0));
                }
            }
        }
        for i in 0..rotors.len() {
            for j in 0..i {
                let (a, b) = (&rotors[i], &rotors[j]);
                if a.axe != b.axe || !a.pieces.iter().any(|p| b.pieces.iter().any(|q| p[a.axe] == q[a.axe])) {
                    continue;
                }
                let d = norme(moins(a.centre, b.centre));
                if (a.rayon + b.rayon - d).abs() < 1.2 * cube() {
                    // Des roues lisses glissent ; des dents tiennent (`dents`).
                    let prise = if dents(&vue, a) && dents(&vue, b) { 2e4 } else { 300.0 };
                    let k = d / (a.rayon + b.rayon);
                    roulements.push((i, j, a.rayon * k, b.rayon * k, prise));
                }
            }
        }

        let occupees = fluides.occupees();
        let mut dehors_ = Vec::new();
        let mut enferme = Vec::new();
        let mut enveloppe = Vec::new();
        for k in 0..np {
            let an = &vue.pieces[k].analyse;
            // Ce que baigne un creux qui vit (`fluides`) n'est plus a l'air du dehors.
            let (mut l, mut clos) = (Vec::new(), Vec::new());
            for (n, m) in an.morceaux.iter().enumerate() {
                let air = m.a_l_air + (0..6).map(|f| m.au_bord[f] * (1.0 - couvert[k][f])).sum::<f64>();
                let pris = occupees.get(&(k, n)).copied().unwrap_or(0.0);
                l.push((air - pris).max(0.0));
                clos.push((m.enfermee - (pris - air).max(0.0)).max(0.0));
            }
            dehors_.push(l);
            enferme.push(clos);
            enveloppe.push((0..an.morceaux.len()).filter(|m| an.morceaux[*m].enfermee + an.morceaux[*m].au_vide > 0.0 && !an.morceaux[*m].conduit()).max_by(|a, b| an.morceaux[*a].capacite.total_cmp(&an.morceaux[*b].capacite)));
        }
        let noeud = (0..np).map(|k| (debut[k]..debut[k + 1]).map(|x| numero[x]).collect()).collect();
        // Les courants des bobines survivent a un changement ailleurs.
        if let Some(v) = self.topo.as_ref().or(self.vieux.as_ref()) {
            for b in &mut bobines {
                if let Some(x) = v.bobines.iter().find(|x| v.ordre[x.piece] == ordre[b.piece] && x.k == b.k) {
                    b.courant = x.courant;
                }
            }
        }
        // Et les tensions : celles d'avant, ou celles d'un monde sauve.
        let noeud: Vec<Vec<usize>> = noeud;
        let mut tension = vec![(0.0, 0.0); n];
        for (k, p) in ordre.iter().enumerate() {
            let piece = &self.pieces[p];
            let vieux = self.topo.as_ref().or(self.vieux.as_ref()).and_then(|v| v.ordre.iter().position(|q| q == p).map(|q| v.noeud[q].iter().map(|x| v.tension[*x]).collect::<Vec<f64>>()));
            let vieux = vieux.unwrap_or_else(|| piece.reprise.tensions.iter().map(|x| *x as f64).collect());
            if vieux.len() == noeud[k].len() {
                for (x, v) in noeud[k].iter().zip(vieux) {
                    tension[*x] = (tension[*x].0 + v, tension[*x].1 + 1.0);
                }
            }
        }
        let tension: Vec<f64> = tension.into_iter().map(|(v, n): (f64, f64)| v / n.max(1.0)).collect();
        let vieille = self.topo.as_mut().or(self.vieux.as_mut()).and_then(|v| v.logique.take());
        let pieces_ = &self.pieces;
        let logique = trace.map(|x| x.demarrer(vieille, &tension, |p, k| pieces_.get(&p)?.reprise.puces.get(k).cloned()));
        self.vieux = None;
        self.reliee += 1;
        for p in self.pieces.values_mut() {
            p.pleine = true;
            let r = std::mem::take(&mut p.reprise);
            p.depots.extend(r.depots.into_iter().map(|(k, c)| (k as usize, c)));
        }
        self.fluides = fluides;
        self.rotors = rotors;
        self.moteurs = propergol::Moteur::lire(&self.pieces);
        self.topo = Some(Topologie { logique, tension, noeud, coeurs: coeurs.iter().map(|(p, c)| (*p, c[0])).collect(), ilots: ilots.into_values().collect(), rotor_de, bobines, mutuelles, couplages, chaleurs, cuves, canaux, antennes, bains, dehors: dehors_, enferme, enveloppe, roulements, ordre });
    }

    /// Les pas que l'electronique peut faire a chaque appel.
    /// Le cote d'une case de ses pieces (nm) : elles ont toutes le meme.
    pub fn pas(&self) -> u32 {
        self.pieces.values().next().map_or(PAS, |p| p.analyse.plan.pas)
    }
    /// Compter a son echelle, tant que la garde vit.
    pub fn echelle(&self) -> Echelle {
        Echelle::de(self.pas())
    }
    pub fn effort_max(&self) -> usize {
        if self.effort == 0 { EFFORT } else { self.effort.min(EFFORT) }
    }
    /// Relie ses pieces si quelque chose y a change ; un engin veut connaitre ses rotors avant de bouger.
    pub fn prete(&mut self, dehors: &dyn Dehors) {
        let _e = self.echelle();
        if self.topo.is_none() && !(self.pieces.is_empty() && self.blocs.is_empty()) {
            self.relier(dehors);
        }
    }
    /// De chaque piece, dans leur ordre : le rotor dont elle est.
    pub fn rotor_de(&self) -> &[Option<usize>] {
        self.topo.as_ref().map_or(&[], |t| &t.rotor_de)
    }
    /// Fait passer `dt` secondes.
    pub fn avancer(&mut self, dt: f64, dehors: &dyn Dehors) {
        self.avancer_avec(dt, dehors, None);
    }
    /// De meme ; d'un engin, `porteur` fait tourner les rotors et le bouge.
    pub fn avancer_avec(&mut self, dt: f64, dehors: &dyn Dehors, mut porteur: Option<&mut dyn Porteur>) {
        let _e = self.echelle();
        self.calme = true;
        if self.pieces.is_empty() && self.blocs.is_empty() {
            self.rotors.clear();
            return;
        }
        if self.topo.as_ref().is_none_or(|t| t.bains != self.fluides.conducteurs()) {
            self.defaire();
            self.relier(dehors);
        }
        let mut t = self.topo.take().unwrap();
        let pieces: Vec<Posee> = std::mem::take(&mut self.pieces).into_values().collect();
        let milieux: Vec<Milieu> = t.ordre.iter().map(|p| dehors.milieu(*p)).collect();
        self.fluides.dehors(dehors);
        if let Some(l) = &mut t.logique {
            self.calme &= l.recolter(&mut t.tension);
        }
        for (k, r) in self.rotors.iter_mut().enumerate() {
            // D'un engin, le vent pousse tout, et pas seulement ce qui tourne (`engin::flot`).
            r.souffle = if porteur.is_some() { 0.0 } else { souffle(r, k, &t, &pieces, &milieux, None) };
        }
        let mut passe = 0.0;
        self.petits_pas = 0;
        // Les circuits vifs se partagent les pas.
        let vifs = t.ilots.iter().filter(|i| i.est_vif(&pieces, &t.bobines)).count();
        let effort = self.effort_max() / vifs.max(1);
        self.pieces = t.ordre.iter().copied().zip(pieces).collect();
        self.bruler(dt, dehors);
        self.fluides.jaillir(&mut self.jets);
        let mut pieces: Vec<Posee> = std::mem::take(&mut self.pieces).into_values().collect();
        while passe < dt - 1e-12 && self.petits_pas < 600 {
            self.petits_pas += 1;
            let mut pas = dt - passe;
            // Un rotor ne saute pas plus de sept degres.
            for r in &self.rotors {
                pas = pas.min((0.12 / r.vitesse.abs().max(1e-9)).max(dt / 64.0));
            }
            pas = pas.min(self.fluides.pas().max(dt / 100.0));
            self.fluides.sonder(&mut t.cuves, &pieces, pas);
            for c in &mut t.canaux {
                c.g = match c.par {
                    Par::Peau => t.cuves[c.quoi.0].trempes[c.quoi.1].g,
                    Par::Tas => t.cuves[c.quoi.0].trempes[c.quoi.1].tas,
                    Par::Bain => self.fluides.canal(&t.cuves[c.quoi.0], &t.cuves[c.quoi.1]),
                };
            }
            for n in 0..t.ilots.len() {
                self.calme &= if t.ilots[n].est_vif(&pieces, &t.bobines) {
                    vivre(&mut t, n, &mut pieces, &mut self.blocs, &self.rotors, &mut self.fluides, &mut self.evenements, pas, ((effort as f64 * pas / dt) as usize).max(40), self.a_part)
                } else {
                    courants(&mut t, n, &mut pieces, &mut self.blocs, &self.rotors, &mut self.fluides, pas)
                };
            }
            // Un fil fin s'echauffe en quelques milliemes de seconde : le pas se raccourcit, et les courants se relisent.
            let presse = pieces.iter().flat_map(|p| (0..p.temperature.len()).filter(|m| !p.casse[*m]).map(|m| p.puissance[m] / (p.analyse.morceaux[m].capacite * p.reste[m]).max(1e-9 * pave3()) / p.temperature[m])).fold(0.0, f64::max);
            let court = pas.min((0.10 / presse.max(1e-9)).max(2e-4));
            let stationnaire = pieces.iter().all(|p| p.temperature.iter().all(|t| *t < 700.0)) && presse * pas < 0.1;
            let pas = if stationnaire { pas } else { court.max(pas / 200.0) };
            self.calme &= chaleur(&mut t, &mut pieces, &milieux, pas, &mut self.evenements);
            // Une turbine dans son tuyau : ce qui la traverse la pousse, et elle le freine d'autant.
            if !self.fluides.courants.is_empty() {
                self.fluides.poussees.clear();
                for (k, r) in self.rotors.iter_mut().enumerate() {
                    if (0..t.ordre.len()).any(|p| t.rotor_de[p] == Some(k) && self.fluides.courants.contains_key(&p)) {
                        r.souffle = souffle(r, k, &t, &pieces, &milieux, Some(&mut self.fluides));
                    }
                }
            }
            self.calme &= self.fluides.avancer(&mut pieces, &mut self.rotors, pas, &mut self.evenements);
            if !t.cuves.is_empty() {
                self.calme &= self.fluides.deposer(&mut t.cuves, &mut pieces, pas);
                self.calme &= self.fluides.lessiver(pas);
            }
            aimanter(&mut self.rotors, &t, &pieces);
            match &mut porteur {
                Some(p) => p.elan(&mut self.rotors, &t.roulements, &self.jets, pas),
                None => elan(&mut self.rotors, &t, pas),
            }
            eclater(&mut self.rotors, &mut self.evenements);
            passe += pas;
        }
        if let Some(l) = &mut t.logique {
            self.calme &= l.partir(dt, &t.tension, &mut pieces, &t.ordre, &mut self.evenements, self.a_part);
        }
        self.pieces = t.ordre.iter().copied().zip(pieces).collect();
        self.topo = Some(t);
        if std::mem::take(&mut self.change) {
            self.defaire();
        }
        self.calme &= self.rotors.iter().all(|r| r.vitesse.abs() < 1e-3 && (r.magnetique + r.souffle).abs() < PALIER * r.masse * G * TOURILLON * pave());
        for (p, b) in &mut self.blocs {
            match b.role {
                Role::Relais { .. } => {
                    let colle = b.courant > if b.colle { LACHE } else { COLLE };
                    if colle != b.colle {
                        b.colle = colle;
                        self.calme = false;
                        self.evenements.push(Evenement::Claque { ou: *p, colle });
                    }
                }
                Role::Fil { .. } => {
                    // Un metre de fil : 34 J/K, 0,011 m2 a l'air, et ce qu'il rayonne.
                    let (chauffe, ta) = (b.courant * b.courant * RHO_CUIVRE / SECTION_FIL * (1.0 + 0.0039 * (b.temperature - T20)), T20);
                    if chauffe < 0.01 && b.temperature < ta + 0.5 {
                        continue;
                    }
                    let perte = 0.0112 * (12.0 + 0.6 * SIGMA * (b.temperature.powi(2) + ta * ta) * (b.temperature + ta));
                    let c = 34.5 / dt;
                    let neuf = (c * b.temperature + chauffe + perte * ta) / (c + perte);
                    self.calme &= (neuf - b.temperature).abs() < 0.05 * dt;
                    b.temperature = neuf;
                    if neuf > 1358.0 {
                        self.evenements.push(Evenement::FilFond { ou: *p });
                    }
                }
                _ => {}
            }
        }
        self.calme &= self.evenements.is_empty();
    }

    /// Une main tourne ce rotor d'un angle, et le lache la.
    pub fn tourner(&mut self, ou: P3, angle: f64) -> bool {
        let Some(r) = self.rotors.iter_mut().find(|r| r.pieces.contains(&ou) && r.bloque.is_none()) else { return false };
        r.angle = (r.angle + angle).rem_euclid(TAU);
        r.vitesse = 0.0;
        true
    }
    /// Une main lance ce rotor : une impulsion (N m s).
    pub fn lancer(&mut self, ou: P3, impulsion: f64) -> bool {
        let Some(r) = self.rotors.iter_mut().find(|r| r.pieces.contains(&ou) && r.bloque.is_none()) else { return false };
        r.vitesse += impulsion / r.inertie;
        true
    }

    /// Une main pousse ce qui coulisse dans cette piece, vers `sens` : un metre par seconde au plus, moins si c'est lourd.
    pub fn pousser(&mut self, ou: P3, sens: V3, impulsion: f64) -> bool {
        let _e = self.echelle();
        let Some(c) = self.fluides.coulisseau_mut(ou) else { return false };
        let k = if sens[c.axe] == 0.0 { 1.0 } else { sens[c.axe].signum() };
        c.v = k * (impulsion / c.masse).min(1.0);
        self.calme = false;
        true
    }
    /// Une main mene ce coulisseau (son rang dans `fluides.coulisseaux`) jusque-la (m, depuis sa place dessinee).
    pub fn mener(&mut self, n: usize, cible: f64) -> bool {
        let Some(c) = self.fluides.coulisseaux.get_mut(n) else { return false };
        c.main = Some(cible.clamp(c.bornes.0, c.bornes.1));
        self.calme = false;
        true
    }
    /// Un coup de soufflet dans cette piece (kg d'air).
    pub fn souffler(&mut self, ou: P3, kg: f64) -> bool {
        let _e = self.echelle();
        self.calme = false;
        self.fluides.souffler(ou, kg)
    }
    /// Ce qu'il faut garder de chaque piece, dans leur ordre, pour que ses creux et ses coulisseaux se retrouvent.
    pub fn reprises(&mut self) -> Vec<Reprise> {
        let _e = self.echelle();
        let mut puces = self.topo.as_mut().or(self.vieux.as_mut()).and_then(|t| t.logique.as_mut()).map_or(Vec::new(), |l| l.gardes());
        let mut l: Vec<Reprise> = self.pieces.keys().map(|p| Reprise { puces: puces.iter_mut().filter(|x| x.0 == *p).map(|x| std::mem::take(&mut x.1)).collect(), tensions: self.tensions(*p).iter().map(|x| *x as f32).collect(), contenus: self.fluides.contenus(*p), glisses: Vec::new(), depots: self.pieces[p].depots.iter().map(|(k, c)| (*k as u16, c.clone())).collect() }).collect();
        for c in &self.fluides.coulisseaux {
            for (k, m) in &c.membres {
                if let Some(r) = l.get_mut(*k) {
                    r.glisses.push((*m as u16, c.s, c.v));
                }
            }
        }
        l
    }
    /// Verse de l'eau (kg, K) par une ouverture de cette piece ; rend ce qui n'entre pas.
    pub fn verser(&mut self, ou: P3, kg: f64, t: f64, dehors: &dyn Dehors) -> f64 {
        let _e = self.echelle();
        if !self.pieces.contains_key(&ou) {
            return kg;
        }
        if self.topo.is_none() || !self.fluides.suit(ou) {
            self.fluides.voulus.insert(ou);
            self.defaire();
            self.relier(dehors);
        }
        self.calme = false;
        self.fluides.verser(ou, kg, t)
    }
    /// Ce qu'une main sort de cette case, `max` kilos au plus : ce que le courant a depose sur ses electrodes, puis son tas.
    pub fn ramasser(&mut self, ou: P3, max: f64) -> Result<Charge, Refus> {
        let _e = self.echelle();
        let p = self.pieces.get_mut(&ou).ok_or(Refus::Rien)?;
        self.calme = false;
        if let Some((k, c)) = p.depots.iter_mut().max_by(|a, b| a.1.masse().total_cmp(&b.1.masse())).filter(|d| d.1.masse() > 0.01 * pave3()) {
            let f = (max / c.masse()).min(1.0);
            let (k, pris) = (*k, c.prend(|_| f));
            if c.vide() {
                p.depots.remove(&k);
            }
            return Ok(pris);
        }
        self.fluides.ramasser(ou, max)
    }
    /// Les electrodes qui trempent dans un bain de cette case, et ce que chacune y fait.
    pub fn electrodes(&self, ou: P3) -> Vec<&Trempe> {
        self.topo.iter().flat_map(|t| &t.cuves).filter(|c| c.ou == ou).flat_map(|c| &c.trempes).collect()
    }
    /// S'y fait-il un travail lent : un feu, une cuisson, un bain que le courant decompose ?
    pub fn procede(&self) -> bool {
        self.fluides.volumes.iter().filter_map(|v| v.charge.as_deref()).any(|c| c.braise > 0.0 || c.t > 373.0)
            || self.topo.iter().flat_map(|t| &t.cuves).flat_map(|c| &c.trempes).any(|t| t.courants.iter().map(|i| i.abs()).sum::<f64>() > 1e-2)
    }
    /// Les ondes qu'elle lance.
    pub fn ondes(&self) -> impl Iterator<Item = &Onde> {
        self.topo.iter().flat_map(|t| &t.ilots).flat_map(|i| &i.ondes)
    }
    /// Combien de secondes elle avance d'un seul appel sans que ses petits pas s'allongent : une came et ses clapets, un rotor, en
    /// demandent de courts.
    pub fn foulee(&self) -> f64 {
        let w = self.rotors.iter().filter(|r| r.bloque.is_none()).map(|r| r.vitesse.abs()).fold(0.0, f64::max);
        let bat = self.fluides.coulisseaux.iter().any(|c| c.v.abs() > 1e-3);
        (7.0 / w.max(1e-9)).min(if bat || w > 1e-3 && !self.fluides.coulisseaux.is_empty() { 1.0 } else { f64::INFINITY })
    }
    /// Met le feu a une piece (une torche, un briquet) : ce qui peut bruler prend.
    pub fn allumer(&mut self, ou: P3) -> bool {
        let _e = self.echelle();
        let Some(p) = self.pieces.get_mut(&ou) else { return false };
        let mut pris = false;
        for (k, m) in p.analyse.morceaux.iter().enumerate() {
            let i = m.corps.m().ignition;
            if i.is_finite() && !p.casse[k] && m.a_l_air + m.au_bord.iter().sum::<f64>() > 0.0 {
                p.temperature[k] = p.temperature[k].max(i + 60.0);
                pris = true;
            }
        }
        // Et le tas que tiennent ses creux.
        if self.fluides.allumer(ou) {
            self.calme = false;
            pris = true;
        }
        pris
    }
    /// Se met a suivre l'air d'une piece creuse, ou rien n'etait encore entre. Faux s'il n'y en a pas la.
    pub fn eveiller(&mut self, ou: P3, dehors: &dyn Dehors) -> bool {
        if !self.pieces.contains_key(&ou) {
            return false;
        }
        if self.topo.is_none() || !self.fluides.suit(ou) {
            self.fluides.voulus.insert(ou);
            self.defaire();
            self.relier(dehors);
        }
        true
    }
    /// Jette un tas dans une piece ouverte ; rend ce qui n'y entre pas.
    pub fn charger(&mut self, ou: P3, c: Charge, dehors: &dyn Dehors) -> Charge {
        let _e = self.echelle();
        if !self.eveiller(ou, dehors) {
            return c;
        }
        self.calme = false;
        self.fluides.charger(ou, c)
    }
    /// Ce que verse une tremie, que la porte soit ouverte ou fermee ; rend ce qui n'y entre pas.
    pub fn verser_dedans(&mut self, ou: P3, c: Charge, dehors: &dyn Dehors) -> Charge {
        let _e = self.echelle();
        if !self.eveiller(ou, dehors) {
            return c;
        }
        self.calme = false;
        self.fluides.verser_dedans(ou, c)
    }
}

fn tournes(bouts: &[Bout], r: &Rotor, a: usize) -> Vec<Bout> {
    let (u, angle) = (axe(r.axe), a as f64 / ANGLES as f64 * TAU);
    bouts.iter().map(|b| Bout { ou: plus(r.centre, pivote(moins(b.ou, r.centre), u, angle)), dl: pivote(b.dl, u, angle), cote: b.cote }).collect()
}

/// Les cases pleines d'une piece posee, dans le monde : (morceau, milieu).
pub(crate) fn cases_du_monde<'a>(vue: &'a Vue, k: usize) -> impl Iterator<Item = (usize, V3)> + 'a {
    let an = &vue.pieces[k].analyse;
    an.cases.iter().enumerate().filter(|c| *c.1 != 0).map(move |(i, m)| (*m as usize - 1, vue.monde(k, milieu(i))))
}

/// Ce que le rotor heurterait en tournant : un bloc du monde ou une piece qui ne tourne pas avec lui.
fn obstacle(vue: &Vue, r: &Rotor, n: usize, rotor_de: &[Option<usize>], dehors: &dyn Dehors) -> Option<P3> {
    let (u, v) = ((r.axe + 1) % 3, (r.axe + 2) % 3);
    // Par tranche d'une case le long de l'axe, les anneaux balayes, en quarts de case.
    let mut balaye: BTreeMap<i64, Vec<bool>> = BTreeMap::new();
    let large = (r.rayon / cube() * 4.0) as usize + 8;
    let anneau = |p: V3| {
        let q = moins(p, r.centre);
        let d = (q[u] * q[u] + q[v] * q[v]).sqrt() / cube();
        (((d - 0.35).max(0.0) * 4.0) as usize, ((d + 0.35) * 4.0) as usize)
    };
    for k in (0..rotor_de.len()).filter(|k| rotor_de[*k] == Some(n)) {
        for (_, p) in cases_du_monde(vue, k) {
            let l = balaye.entry((p[r.axe] / cube()).floor() as i64).or_insert_with(|| vec![false; large]);
            let (a, b) = anneau(p);
            l[a..=b.min(large - 1)].fill(true);
        }
    }
    let heurte = |p: V3| balaye.get(&((p[r.axe] / cube()).floor() as i64)).is_some_and(|l| {
        let (a, b) = anneau(p);
        a < large && l[a..=b.min(large - 1)].iter().any(|x| *x)
    });
    let portee = r.rayon.ceil() as i32;
    let c = bloc_en(r.centre);
    let mut couches: Vec<i32> = r.pieces.iter().map(|p| p[r.axe]).collect();
    couches.dedup();
    for w in couches {
        for a in -portee..=portee {
            for b in -portee..=portee {
                let mut q = [0; 3];
                (q[r.axe], q[u], q[v]) = (w, c[u] + a, c[v] + b);
                match vue.rang.get(&q) {
                    Some(k) if rotor_de[*k] == Some(n) => {}
                    Some(k) => {
                        if cases_du_monde(vue, *k).any(|(_, p)| heurte(p)) {
                            return Some(q);
                        }
                    }
                    None if dehors.solide(q) => {
                        if (0..CASES).any(|i| heurte(plus(au_milieu(q), milieu(i)))) {
                            return Some(q);
                        }
                    }
                    None => {}
                }
            }
        }
    }
    None
}

/// D'un engin : jusqu'ou ce rotor tourne, dans un sens et dans l'autre, avant de heurter ce qui ne tourne pas avec lui. Rien : il
/// fait le tour.
fn course(vue: &Vue, r: &Rotor, n: usize, rotor_de: &[Option<usize>], porteurs: &[Option<usize>]) -> Option<(f64, f64)> {
    let (u, v) = ((r.axe + 1) % 3, (r.axe + 2) % 3);
    let porte = |k: usize| rotor_de[k].is_some_and(|mut m| loop {
        if m == n {
            return true;
        }
        // (Ce qu'il porte tourne avec lui ; les rotors sont ranges porteur d'abord.)
        match porteurs[m] {
            Some(q) => m = q,
            None => return false,
        }
    });
    // Ce qui ne tourne pas avec lui, tranche par tranche.
    let mut fixe: std::collections::HashSet<(i32, i32, i32)> = Default::default();
    let (mut miens, mut tranches): (Vec<(i32, f64, f64)>, Vec<i32>) = (Vec::new(), Vec::new());
    for k in (0..rotor_de.len()).filter(|k| porte(*k)) {
        for (_, p) in cases_du_monde(vue, k) {
            miens.push(((p[r.axe] / cube()).floor() as i32, p[u] - r.centre[u], p[v] - r.centre[v]));
        }
    }
    tranches.extend(miens.iter().map(|m| m.0));
    tranches.sort();
    tranches.dedup();
    let loin = r.rayon + 3.0;
    for k in (0..rotor_de.len()).filter(|k| !porte(*k)) {
        let c = moins(au_milieu(vue.ordre[k]), r.centre);
        if c[u].hypot(c[v]) > loin {
            continue;
        }
        for (_, p) in cases_du_monde(vue, k) {
            let t = (p[r.axe] / cube()).floor() as i32;
            if tranches.binary_search(&t).is_ok() {
                fixe.insert((t, (p[u] / cube()).floor() as i32, (p[v] / cube()).floor() as i32));
            }
        }
    }
    // Seules comptent les tranches ou quelque chose est a cote, et les anneaux ou il y a quelque chose.
    let mut anneaux: BTreeMap<i32, Vec<(f64, f64)>> = BTreeMap::new();
    for (t, a, b) in &fixe {
        let d = ((*a as f64 + 0.5) * cube() - r.centre[u]).hypot((*b as f64 + 0.5) * cube() - r.centre[v]);
        anneaux.entry(*t).or_default().push((d - 0.75 * cube(), d + 0.75 * cube()));
    }
    for l in anneaux.values_mut() {
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut m: Vec<(f64, f64)> = Vec::new();
        for x in l.iter() {
            match m.last_mut() {
                Some(y) if x.0 <= y.1 => y.1 = y.1.max(x.1),
                _ => m.push(*x),
            }
        }
        *l = m;
    }
    miens.retain(|(t, a, b)| anneaux.get(t).is_some_and(|l| {
        let d = a.hypot(*b);
        l.iter().any(|x| x.0 <= d && d <= x.1)
    }));
    if miens.is_empty() {
        return None;
    }
    let portee = miens.iter().map(|m| m.1.hypot(m.2)).fold(0.0, f64::max);
    let heurte = |angle: f64| {
        let (s, c) = angle.sin_cos();
        miens.iter().any(|(t, a, b)| {
            let (x, y) = (r.centre[u] + a * c - b * s, r.centre[v] + a * s + b * c);
            let (i, j) = ((x / cube() - 0.5).floor() as i32, (y / cube() - 0.5).floor() as i32);
            (0..4).any(|k| {
                let q = (i + k % 2, j + k / 2);
                ((q.0 as f64 + 0.5) * cube() - x).hypot((q.1 as f64 + 0.5) * cube() - y) < 0.68 * cube() && fixe.contains(&(*t, q.0, q.1))
            })
        })
    };
    let pas = (0.5 * cube() / portee.max(cube())).min(0.1);
    let va = |sens: f64| (1..=(TAU / pas) as usize).map(|k| sens * k as f64 * pas).find(|a| heurte(*a)).map(|a| a - sens * pas);
    match (va(-1.0), va(1.0)) {
        (Some(a), Some(b)) => Some((a, b)),
        _ => None,
    }
}

/// Le bord d'une roue porte-t-il des dents ? Six creux au moins en un tour.
fn dents(vue: &Vue, r: &Rotor) -> bool {
    let (u, v) = ((r.axe + 1) % 3, (r.axe + 2) % 3);
    let mut z = au_milieu(r.pieces[0]);
    let plein: Vec<bool> = (0..360).map(|a| {
        let (s, c) = (a as f64).to_radians().sin_cos();
        let d = r.rayon - 0.6 * cube();
        (z[u], z[v]) = (r.centre[u] + d * c, r.centre[v] + d * s);
        vue.en(z).is_some()
    }).collect();
    (0..360).filter(|a| plein[*a] && !plein[(a + 1) % 360]).count() >= 6
}

/// A chaque angle, quels conducteurs du rotor touchent quels conducteurs fixes : le long de l'axe, ou par le bord.
fn frottements(vue: &Vue, r: &Rotor, n: usize, rotor_de: &[Option<usize>], debut: &[usize], engin: bool) -> Vec<Vec<(usize, usize)>> {
    let mut table = vec![Vec::new(); ANGLES];
    let u = axe(r.axe);
    let prise = |k: usize, m: usize| vue.pieces[k].analyse.prise(m, None).map(|p| debut[k] + p);
    for k in (0..rotor_de.len()).filter(|k| rotor_de[*k] != Some(n) && (!engin || rotor_de[*k] == r.porteur)) {
        let c = moins(au_milieu(vue.ordre[k]), r.centre);
        let plat = norme(moins(c, fois(u, scalaire(c, u))));
        if plat > r.rayon + 1.5 || !r.pieces.iter().any(|p| (p[r.axe] - vue.ordre[k][r.axe]).abs() <= 1) {
            continue;
        }
        for (m, p) in cases_du_monde(vue, k) {
            let mo = &vue.pieces[k].analyse.morceaux[m];
            if !mo.conduit() || mo.bobine() {
                continue;
            }
            let d = moins(p, r.centre);
            let long = fois(u, scalaire(d, u));
            let radial = moins(d, long);
            let l = norme(radial);
            if l > r.rayon + 1.1 * cube() {
                continue;
            }
            // Les points juste a cote de cette case : au bout de l'axe, et vers le centre. Un balai appuie : il suit une
            // piste un peu creuse.
            let mut pres = vec![vec![plus(d, fois(u, cube()))], vec![moins(d, fois(u, cube()))]];
            if l > 2.0 * cube() {
                pres.push([0.8, 1.2, 1.6].map(|k| plus(long, fois(radial, (l - k * cube()) / l))).to_vec());
            }
            for q in pres {
                if vue.en(plus(r.centre, *q.last().unwrap())).is_some_and(|x| rotor_de[x.0] != Some(n)) && l <= r.rayon {
                    continue;
                }
                for (a, t) in table.iter_mut().enumerate() {
                    let touche = q.iter().find_map(|q| {
                        let w = plus(r.centre, pivote(*q, u, -(a as f64) / ANGLES as f64 * TAU));
                        vue.en(w).filter(|x| rotor_de[x.0] == Some(n))
                    });
                    if let Some((kr, mr)) = touche {
                        let mo = &vue.pieces[kr].analyse.morceaux[mr];
                        if mo.conduit() && !mo.bobine() {
                            if let (Some(x), Some(y)) = (prise(kr, mr), prise(k, m)) {
                                if !t.contains(&(x, y)) {
                                    t.push((x, y));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    table
}

/// Le couple du vent ou de l'eau sur un rotor : la pression sur chaque bout de surface, qui fuit ou vient a sa rencontre.
fn souffle(r: &Rotor, n: usize, t: &Topologie, pieces: &[Posee], milieux: &[Milieu], mut conduite: Option<&mut Fluides>) -> f64 {
    if r.bloque.is_some() {
        return 0.0;
    }
    let (u, mut couple, mut fort, mut dense) = (axe(r.axe), 0.0, 0.0f64, 0.0f64);
    for k in (0..pieces.len()).filter(|k| t.rotor_de[*k] == Some(n)) {
        let mut m = milieux[k];
        let dedans = conduite.as_ref().and_then(|f| f.courants.get(&k).copied());
        if let Some((v, rho)) = dedans {
            (m.vitesse, m.densite) = (v, rho);
        }
        let mut poussee = [0.0; 3];
        (fort, dense) = (fort.max(norme(m.vitesse)), dense.max(m.densite));
        if norme(m.vitesse) < 0.2 && r.vitesse.abs() < 0.01 {
            continue;
        }
        let tr = tour(pieces[k].tour);
        let base = moins(au_milieu(t.ordre[k]), r.centre);
        // Dans un tuyau, les pales ne guident pas deux fois la meme eau.
        let couvre = pieces[k].analyse.surfaces.iter().map(|s| scalaire(tourne(&tr, s.aire), u).max(0.0)).sum::<f64>();
        let (passe, part) = (scalaire(m.vitesse, u), (0.8 / couvre.max(1e-6 * pave() * pave())).min(1.0));
        for s in &pieces[k].analyse.surfaces {
            let ou = pivote(plus(base, tourne(&tr, s.ou)), u, r.angle);
            let aire = pivote(tourne(&tr, s.aire), u, r.angle);
            let a = norme(aire);
            let v = moins(m.vitesse, fois(vectoriel(u, ou), r.vitesse));
            let vn = scalaire(v, aire) / a;
            // Le vent pousse la face qui le recoit, et tire un peu celle qui lui tourne le dos. De biais, une plaque porte comme le
            // sinus de l'angle, et non comme son carre (Rayleigh) : c'est ce qui fait marcher une voile.
            let mut p = 0.5 * m.densite * vn * norme(v) * if vn < 0.0 { 1.0 } else { 0.35 };
            if dedans.is_some() && vn < 0.0 {
                // Rien ne contourne la roue : ce qui passe repart le long des pales, et pousse d'autant (Euler).
                let autour = vectoriel(u, ou);
                let travers = scalaire(aire, autour) / a / norme(autour).max(1e-6 * pave());
                let guide = m.densite * passe.abs() * (scalaire(aire, u) / a).abs() * vn / travers.powi(2).max(0.15) * part;
                p = p.min(guide);
            }
            couple += scalaire(u, vectoriel(ou, fois(aire, p)));
            poussee = plus(poussee, fois(aire, p));
        }
        if let (Some(_), Some(f)) = (dedans, conduite.as_mut()) {
            f.poussees.insert(k, poussee);
        }
    }
    // Dans un tuyau, rien ne contourne la roue : la limite de Betz ne vaut pas.
    if conduite.is_some() {
        return couple;
    }
    // La limite de Betz : nul rotor ne prend plus de seize vingt-septiemes de ce qui le traverse.
    let max = 16.0 / 27.0 * 0.5 * dense * PI * r.rayon * r.rayon * fort.powi(3);
    if couple * r.vitesse > max {
        couple = max / r.vitesse;
    }
    couple
}

/// La conductance d'une branche d'un bloc : d'un recepteur, d'un contact, du contact d'un relais.
fn branche(b: &Bloc) -> f64 {
    let ferme = match b.role {
        Role::Recepteur { resistance, .. } => return 2.0 / resistance,
        Role::Contact { ferme } => ferme,
        Role::Relais { repos, .. } => b.colle != repos,
        _ => true,
    };
    if ferme { CONTACT } else { 1e-9 }
}

/// Quelles inconnues d'un ilot se melangent : les tensions de ses noeuds, puis les courants de ses bobines.
fn liens(i: &Ilot, bobines: &[Bob], mutuelles: &BTreeMap<(usize, usize), f64>, couplages: &[Couplage]) -> Vec<(usize, usize)> {
    let nn = i.noeuds.len();
    let place = |x: &usize| i.noeuds.binary_search(x).unwrap();
    let place_b = |x: &usize| i.bobines.binary_search(x).ok().map(|k| nn + k);
    let mut l: Vec<(usize, usize)> = Vec::new();
    for e in &i.elements {
        match e {
            Element::Etoile { centre, bouts, .. } => l.extend(bouts.iter().map(|b| (place(centre), place(b)))),
            Element::Relais { contact, bobine, .. } => l.extend([contact, bobine].map(|c| (place(&c[0]), place(&c[1])))),
            Element::Morceau { noeuds, .. } | Element::Pose { noeuds, .. } => {
                for (k, a) in noeuds.iter().enumerate() {
                    l.extend(noeuds[..k].iter().map(|b| (place(a), place(b))));
                }
            }
            Element::Bain { a, b, .. } | Element::Jonction { a, b, .. } | Element::Garde { a, b, .. } | Element::Ohm { a, b, .. } | Element::Trempe { a, b, .. } | Element::Canal { a, b, .. } | Element::Source { plus: a, moins: b, .. } => l.push((place(a), place(b))),
            Element::Bobine(k) => l.extend([bobines[*k].a, bobines[*k].b].map(|x| (place_b(k).unwrap(), place(&x)))),
            Element::Antenne { .. } => {}
            Element::Puce { plus, moins, .. } => l.push((place(plus), place(moins))),
            Element::Broche { a, plus, moins, .. } => l.extend([(place(a), place(plus)), (place(a), place(moins)), (place(plus), place(moins))]),
            Element::Frotte { table, .. } => l.extend(table.iter().flatten().map(|(a, b)| (place(a), place(b)))),
        }
    }
    let paires = mutuelles.keys().copied().chain(couplages.iter().filter_map(|c| if let Couplage::Bobines { a, b, .. } = c { Some((*a, *b)) } else { None }));
    l.extend(paires.filter_map(|(a, b)| Some((place_b(&a)?, place_b(&b)?))));
    l
}

/// Ce qui ne se calcule pas a la regle, dans un ilot : ce qui redresse, et la peau des electrodes.
struct Courbes {
    /// (de, vers, quoi, temperature)
    diodes: Vec<(usize, usize, elec::Jonction, f64)>,
    trempes: Vec<(usize, usize, usize, usize)>,
}

/// Les equations droites d'un ilot, comme il est a cet instant.
fn droites(t: &Topologie, n: usize, pieces: &[Posee], blocs: &BTreeMap<P3, Bloc>, rotors: &[Rotor], dt: f64) -> (Lineaire, Courbes) {
    let ilot = &t.ilots[n];
    let (nn, nb) = (ilot.noeuds.len(), ilot.bobines.len());
    let place = |x: usize| ilot.noeuds.binary_search(&x).unwrap();
    let place_b = |k: usize| ilot.bobines.binary_search(&k).ok();
    let mut l = Lineaire { n: nn, nb, a: Vec::new(), b: vec![0.0; nn + nb], m: Vec::new(), c: Vec::new() };
    let ohm = |l: &mut Lineaire, x: usize, y: usize, g: f64| l.a.extend([(x, x, g), (y, y, g), (x, y, -g), (y, x, -g)]);
    let mut c = Courbes { diodes: Vec::new(), trempes: Vec::new() };
    for e in &ilot.elements {
        match e {
            Element::Morceau { piece, morceau, noeuds } => {
                let p = &pieces[*piece];
                let m = &p.analyse.morceaux[*morceau];
                let k = if p.casse[*morceau] { 0.0 } else { m.corps.m().resistivite / m.corps.m().rho(p.temperature[*morceau]) * p.reste[*morceau] };
                let q = noeuds.len();
                for i in 0..q {
                    for j in 0..q {
                        l.a.push((place(noeuds[i]), place(noeuds[j]), m.y[i * q + j] * k));
                    }
                }
            }
            Element::Bain { a, b, metal, bain, tension, resistance } => {
                let vit = !pieces[metal.0].casse[metal.1] && !pieces[bain.0].casse[bain.1];
                let (x, y, g) = (place(*a), place(*b), if vit { 1.0 / resistance } else { 0.0 });
                ohm(&mut l, x, y, g);
                // Le metal se tient `tension` volts au-dessus du bain.
                let v = if pieces[bain.0].reste[bain.1] > 0.02 { *tension } else { 0.0 };
                l.b[x] += g * v;
                l.b[y] -= g * v;
            }
            Element::Jonction { a, b, genre, p } => {
                let mut j = *genre;
                if pieces[p.0].casse[p.1] {
                    (j.is, j.ir, j.claque) = (1e-30, 0.0, 1e9);
                }
                c.diodes.push((place(*a), place(*b), j, pieces[p.0].temperature[p.1]));
            }
            Element::Pose { .. } | Element::Antenne { .. } => {}
            Element::Garde { piece, k, a, b } => {
                let g = &pieces[*piece].analyse.composants.gardes[*k];
                // Un isolant perce ne garde plus rien : le courant y passe.
                let perce = g.isolant.is_some_and(|m| pieces[*piece].casse[m]);
                ohm(&mut l, place(*a), place(*b), if perce { 1.0 } else { g.fuite });
                l.c.push((place(*a), place(*b), if perce { 1e-15 } else { g.farads }));
            }
            Element::Trempe { a, b, cuve, qui } => c.trempes.push((place(*a), place(*b), *cuve, *qui)),
            Element::Canal { a, b, k } => ohm(&mut l, place(*a), place(*b), t.canaux[*k].g.max(1e-7)),
            Element::Bobine(k) => {
                let (bob, i) = (&t.bobines[*k], nn + place_b(*k).unwrap());
                let (x, y) = (place(bob.a), place(bob.b));
                let (p, an) = (&pieces[bob.piece], &pieces[bob.piece].analyse.bobines[bob.k]);
                // Un fil fondu : un courant nul.
                let vit = if p.casse[an.morceau] { 0.0 } else { 1.0 };
                let r = p.analyse.morceaux[an.morceau].corps.m().rho(p.temperature[an.morceau]) * an.longueur / an.section;
                l.a.extend([(x, i, vit), (y, i, -vit), (i, x, vit), (i, y, -vit), (i, i, if vit > 0.0 { -r } else { -1.0 })]);
            }
            Element::Frotte { rotor, table } => {
                let k = (rotors[*rotor].angle.rem_euclid(TAU) / TAU * ANGLES as f64).round() as usize % ANGLES;
                for (x, y) in &table[k] {
                    // Un balai peut toucher un circuit d'un autre ilot : `relier` les a reunis.
                    if x != y {
                        ohm(&mut l, place(*x), place(*y), BALAI);
                    }
                }
            }
            Element::Ohm { a, b, g, .. } => {
                if a != b {
                    ohm(&mut l, place(*a), place(*b), *g);
                }
            }
            Element::Etoile { ou: p, centre, bouts } => {
                let g = branche(&blocs[p]);
                for b in bouts {
                    ohm(&mut l, place(*centre), place(*b), g);
                }
            }
            Element::Source { ou: p, plus, moins } => {
                if let Role::Source { tension, resistance, .. } = blocs[p].role {
                    let (x, y, g) = (place(*plus), place(*moins), 1.0 / resistance);
                    let v = if blocs[p].energie > 0.0 { tension } else { 0.0 };
                    if x != y {
                        ohm(&mut l, x, y, g);
                        l.b[x] += g * v;
                        l.b[y] -= g * v;
                    }
                }
            }
            Element::Puce { k, plus, moins } => {
                if plus != moins {
                    ohm(&mut l, place(*plus), place(*moins), t.logique.as_ref().map_or(0.0, |x| x.puces[*k].g));
                }
            }
            // Une sortie qui bat : sa moyenne, prise sur le plus et sur le moins dans la meme proportion, derriere sa resistance.
            Element::Broche { k, a, plus, moins } => {
                let (g, part) = t.logique.as_ref().map_or((0.0, 0.0), |x| (x.sorties[*k].g, x.sorties[*k].part));
                let w = [(place(*a), 1.0), (place(*plus), -part), (place(*moins), part - 1.0)];
                l.a.extend(w.iter().flat_map(|(i, x)| w.iter().map(move |(j, y)| (*i, *j, g * x * y))));
            }
            Element::Relais { ou: p, contact, bobine } => {
                for (c, g) in [(contact, branche(&blocs[p])), (bobine, 1.0 / BOBINE_RELAIS)] {
                    if c[0] != c[1] {
                        ohm(&mut l, place(c[0]), place(c[1]), g);
                    }
                }
            }
        }
    }
    // Les inductances, et ce que le mouvement fait naitre.
    let affaibli = |k: usize| {
        let (b, an) = (&t.bobines[k], &pieces[t.bobines[k].piece].analyse.bobines[t.bobines[k].k]);
        if an.noyau <= 1.0 {
            return 1.0;
        }
        let x = an.champ * b.courant.abs() / an.saturation.max(0.1);
        1.0 / an.noyau + (1.0 - 1.0 / an.noyau) / (1.0 + x.powi(4)).powf(0.25)
    };
    let coupee = |k: usize| {
        let b = &t.bobines[k];
        pieces[b.piece].casse[pieces[b.piece].analyse.bobines[b.k].morceau]
    };
    let lie = |l: &mut Lineaire, i: usize, j: usize, m: f64, e: f64| {
        let (Some(x), Some(y)) = (place_b(i), place_b(j)) else { return };
        let k = if coupee(i) || coupee(j) { 0.0 } else { (affaibli(i) * affaibli(j)).sqrt() };
        l.m.push((x, y, k * m));
        if e != 0.0 {
            l.a.push((nn + x, nn + y, -k * e));
        }
    };
    for k in &ilot.bobines {
        for ((i, j), m) in t.mutuelles.range((*k, 0)..(*k + 1, 0)) {
            lie(&mut l, *i, *j, *m, 0.0);
            if i != j {
                lie(&mut l, *j, *i, *m, 0.0);
            }
        }
    }
    let aimante = |k: (usize, usize)| {
        let (p, m) = (&pieces[k.0], &pieces[k.0].analyse.morceaux[k.1]);
        // Un aimant s'affaiblit en chauffant, et perd tout a sa temperature de Curie.
        let x = (p.temperature[k.1] / m.corps.m().curie).min(1.0);
        if p.casse[k.1] { 0.0 } else { (1.0 - x.powi(6)).max(0.0).sqrt() }
    };
    for c in &t.couplages {
        match c {
            Couplage::Bobines { a, b, rotor, t: tab } if place_b(*a).is_some() => {
                let r = &rotors[*rotor];
                let (m, e) = (Table::lit(&tab.valeur, r.angle), Table::lit(&tab.pente, r.angle) * r.vitesse);
                lie(&mut l, *a, *b, m, e);
                lie(&mut l, *b, *a, m, e);
            }
            Couplage::Aimant { bobine, piece, morceau, rotor, t: tab } => {
                if let Some(x) = place_b(*bobine).filter(|_| !coupee(*bobine)) {
                    let r = &rotors[*rotor];
                    let k = Table::lit(&tab.pente, r.angle) * aimante((*piece, *morceau)) * affaibli(*bobine);
                    l.b[nn + x] += k * r.vitesse;
                    // Le courant de ce pas freine ou pousse le rotor des ce pas : le calcul reste stable.
                    l.a.push((nn + x, nn + x, -k * k * dt / r.inertie));
                }
            }
            _ => {}
        }
    }
    // Chaque circuit separe a sa masse.
    l.a.extend(ilot.masses.iter().map(|m| (place(*m), place(*m), 1.0)));
    (l, c)
}

/// Ce que valent les tensions et les courants d'un ilot : un instant, ou la moyenne de ce qu'il vient de vivre.
enum Lu<'a> {
    Un(&'a [f64]),
    Moyen(&'a Bilan),
}
impl Lu<'_> {
    /// La moyenne du carre d'une inconnue.
    fn seul(&self, i: usize) -> f64 {
        match self {
            Lu::Un(x) => x[i] * x[i],
            Lu::Moyen(b) => b.carre(i),
        }
    }
    fn moyenne(&self, i: usize) -> f64 {
        match self {
            Lu::Un(x) => x[i],
            Lu::Moyen(b) => b.moyenne(i),
        }
    }
    /// La tension entre deux noeuds : moyenne, et efficace.
    fn entre(&self, i: usize, j: usize) -> f64 {
        self.moyenne(i) - self.moyenne(j)
    }
    fn carre(&self, i: usize, j: usize) -> f64 {
        match self {
            Lu::Un(x) => (x[i] - x[j]).powi(2),
            Lu::Moyen(b) => b.ecart2(i, j),
        }
    }
}

/// Un ilot vif : son circuit avance a petits pas, ou reste fige s'il se repete.
fn vivre(t: &mut Topologie, n: usize, pieces: &mut [Posee], blocs: &mut BTreeMap<P3, Bloc>, rotors: &[Rotor], fluides: &mut Fluides, evenements: &mut Vec<Evenement>, dt: f64, pas: usize, a_part: bool) -> bool {
    let (mut l, c) = droites(t, n, pieces, blocs, rotors, dt);
    // La peau d'une electrode, vue de l'electronique : une tension et une resistance, celles du dernier pas.
    for (x, y, cuve, qui) in &c.trempes {
        let e = &t.cuves[*cuve].trempes[*qui];
        let (i, g) = courant(&e.voies, e.u, None);
        let g = g.max(1e-9);
        l.a.extend([(*x, *x, g), (*y, *y, g), (*x, *y, -g), (*y, *x, -g)]);
        l.b[*x] -= i - g * e.u;
        l.b[*y] += i - g * e.u;
    }
    let vieux = t.ilots[n].vif.take();
    let mut ailleurs = t.ilots[n].ailleurs.take();
    let ilot = &t.ilots[n];
    // Les antennes : une bobine, sa resistance et une capacite en serie, du conducteur a la terre. Leurs courants suivent ceux des
    // vraies bobines.
    let vraies = ilot.bobines.len();
    for e in &ilot.elements {
        if let Element::Antenne { a, milieu, terre, k } = e {
            let (x, q, s, f) = (ilot.place(*a), ilot.place(*milieu), ilot.place(*terre), &t.antennes[*k]);
            let i = l.n + l.nb;
            l.a.extend([(x, i, 1.0), (q, i, -1.0), (i, x, 1.0), (i, q, -1.0), (i, i, -f.r - 0.5)]);
            l.b.push(0.0);
            l.m.push((l.nb, l.nb, f.fouet.l));
            l.c.push((q, s, f.fouet.c));
            l.nb += 1;
        }
    }
    let place = |x: usize| ilot.place(x);
    let mut poses: Vec<Composant> = c.diodes.iter().map(|(a, b, j, t)| Composant { genre: Genre::Jonction(*j), noeuds: vec![*a, *b], t: *t }).collect();
    let mut qui: Vec<(usize, usize)> = ilot.elements.iter().filter_map(|e| if let Element::Jonction { p, .. } = e { Some(*p) } else { None }).collect();
    for e in &ilot.elements {
        if let Element::Pose { piece, k, noeuds } = e {
            let (p, x) = (&pieces[*piece], &pieces[*piece].analyse.composants.poses[*k]);
            // Une lampe travaille a la temperature de son filament ; un transistor, a la sienne.
            let chaud = match &x.genre {
                Genre::Lampe(_) => p.analyse.prises[x.bornes[0]].morceau,
                _ => x.morceau,
            };
            poses.push(Composant { genre: x.genre.clone(), noeuds: noeuds.iter().map(|k| place(*k)).collect(), t: if p.casse[chaud] { 1.0 } else { p.temperature[chaud] } });
            qui.push((*piece, x.morceau));
        }
    }
    let temperatures: Vec<f64> = poses.iter().map(|p| p.t).collect();
    let mut circuit = match vieux {
        Some(c) => c,
        None => {
            let x: Vec<f64> = ilot.noeuds.iter().map(|k| t.tension[*k])
                .chain(ilot.bobines.iter().map(|k| t.bobines[*k].courant)).chain(ilot.antennes.iter().map(|k| t.antennes[*k].courant)).collect();
            Box::new(Circuit::nouveau(&l, liens(ilot, &t.bobines, &t.mutuelles, &t.couplages), &poses, &x))
        }
    };
    circuit.regler(&l, &temperatures);
    let avant = circuit.temps;
    let mut retard = ilot.retard;
    // Ce qu'on calcule a part ne vaut plus rien si le circuit a change entre-temps.
    ailleurs = ailleurs.filter(|a| a.brusques == circuit.brusques);
    if let Some((neuf, fini)) = ailleurs.as_ref().map(|a| a.rendu()) {
        if let Some(neuf) = neuf {
            circuit = neuf;
            circuit.regler(&l, &temperatures);
        }
        ailleurs = ailleurs.filter(|a| a.brusques == circuit.brusques && !fini);
    }
    let bilan = if ailleurs.is_some() {
        circuit.bilan()
    } else {
        let b = circuit.avancer(dt, pas);
        retard = if circuit.regime.is_none() && circuit.temps - avant < 0.5 * dt { retard + 1 } else { 0 };
        if a_part && retard >= 3 {
            ailleurs = ailleurs::Ailleurs::partir(&circuit);
        }
        b
    };
    let passe = (circuit.temps - avant).max(1e-12);
    let x = circuit.toutes(&circuit.x);
    // Un isolant que sa tension depasse se perce.
    let mut perces = Vec::new();
    for e in &ilot.elements {
        if let Element::Garde { piece, k, a, b } = e {
            let g = &pieces[*piece].analyse.composants.gardes[*k];
            if let Some(m) = g.isolant.filter(|m| !pieces[*piece].casse[*m] && (x[place(*a)] - x[place(*b)]).abs() > g.claque) {
                perces.push((*piece, m));
            }
        }
    }
    for (p, m) in &perces {
        pieces[*p].casse[*m] = true;
        evenements.push(Evenement::Perce { ou: t.ordre[*p], matiere: pieces[*p].analyse.morceaux[*m].corps.matiere });
    }
    let recus: Vec<((usize, usize), f64, f64)> = qui.into_iter().zip(bilan.puissances.iter().zip(&bilan.courants)).map(|(q, (w, i))| (q, w.max(0.0), *i)).collect();
    repartir(t, n, pieces, blocs, fluides, dt, Lu::Moyen(&bilan), recus);
    retenir(t, n, &x);
    let fige = circuit.regime.is_some();
    let mut juste = true;
    let nn = t.ilots[n].noeuds.len();
    let mut lances: Vec<Onde> = Vec::new();
    for (j, k) in t.ilots[n].antennes.clone().into_iter().enumerate() {
        let rang = nn + vraies + j;
        t.antennes[k].courant = x[rang];
        let Some(vif) = circuit.vive(rang) else { continue };
        let courant = |l: &[(f64, Vec<f64>)]| -> Vec<(f64, f64)> { l.iter().map(|(t, x)| (*t, x[vif])).collect() };
        let a = &mut t.antennes[k];
        let (coups, sonne) = circuit.etincelles();
        let mut vu = None;
        match circuit.chante() {
            // Une etincelle par tour : l'antenne sonne, puis se tait.
            Some(r) if coups > 0 => {
                if let Some((f, largeur, i2)) = ondes::sonnerie(&courant(&r.trace)) {
                    vu = Some(f);
                    lances.push(Onde { f, largeur, puissance: i2 * a.fouet.rayonne(f) / r.periode, ton: 1.0 / r.periode, voix: 0.0 });
                }
            }
            Some(r) => {
                let f = 1.0 / r.periode;
                let l = ondes::harmoniques(&courant(&r.trace), 12);
                let fort = (0..l.len()).max_by(|a, b| l[*a].total_cmp(&l[*b])).unwrap();
                vu = Some(f * (fort + 1) as f64);
                lances.extend(l.iter().enumerate().map(|(h, i)| {
                    let f = f * (h + 1) as f64;
                    Onde { f, largeur: 0.0, puissance: i * i * a.fouet.rayonne(f), ton: 0.0, voix: 0.0 }
                }));
            }
            // Des etincelles qui ne se repetent pas encore : des claquements.
            None if coups != t.ilots[n].coups => {
                let ton = coups.saturating_sub(t.ilots[n].coups).max(1) as f64 / passe;
                if let Some((f, largeur, i2)) = ondes::sonnerie(&courant(sonne)) {
                    vu = Some(f);
                    lances.push(Onde { f, largeur, puissance: i2 * a.fouet.rayonne(f) * ton, ton, voix: 0.0 });
                }
            }
            None => {}
        }
        // La resistance de rayonnement depend de la frequence : le circuit la ressent des le pas suivant.
        if let Some(r) = vu.map(|f| a.fouet.rayonne(f)).filter(|r| (r - a.r).abs() > 0.05 * a.r) {
            a.r = r;
            juste = false;
        }
    }
    // Un circuit a plusieurs antennes ne lance qu'une onde a chaque hauteur : elles s'ajoutent. La plus forte d'abord.
    lances.sort_by(|a, b| a.f.total_cmp(&b.f));
    lances.dedup_by(|b, a| {
        let meme = (b.f / a.f - 1.0).abs() < 1e-6 && a.ton == b.ton;
        a.puissance += if meme { b.puissance } else { 0.0 };
        meme
    });
    lances.retain(|o| o.puissance > 1e-9 && o.f > 1e4);
    lances.sort_by(|a, b| b.puissance.total_cmp(&a.puissance));
    let i = &mut t.ilots[n];
    i.coups = circuit.etincelles().0;
    i.ondes = lances;
    i.vif = Some(circuit);
    (i.retard, i.ailleurs) = (retard, ailleurs);
    fige && juste && perces.is_empty()
}

/// Les tensions et les courants d'un ilot, apres un petit pas.
fn courants(t: &mut Topologie, n: usize, pieces: &mut [Posee], blocs: &mut BTreeMap<P3, Bloc>, rotors: &[Rotor], fluides: &mut Fluides, dt: f64) -> bool {
    if !t.ilots[n].source && !t.ilots[n].est_vif(pieces, &t.bobines) {
        return true;
    }
    let (l, Courbes { diodes, trempes }) = droites(t, n, pieces, blocs, rotors, dt);
    if t.ilots[n].creux.termes() == 0 {
        t.ilots[n].creux = Creux::nouveau(l.n + l.nb, liens(&t.ilots[n], &t.bobines, &t.mutuelles, &t.couplages));
    }
    let ilot = &t.ilots[n];
    let (nn, taille) = (l.n, l.n + l.nb);
    let ou = |l: usize, c: usize| ilot.creux.place(l, c);
    let mut a0 = vec![0.0; ilot.creux.termes()];
    let mut b0 = l.b;
    let ohm = |m: &mut [f64], x: usize, y: usize, g: f64| {
        m[ou(x, x)] += g;
        m[ou(y, y)] += g;
        m[ou(x, y)] -= g;
        m[ou(y, x)] -= g;
    };
    for (i, j, v) in l.a {
        a0[ou(i, j)] += v;
    }
    for (i, j, m) in l.m {
        a0[ou(nn + i, nn + j)] -= m / dt;
        b0[nn + i] -= m / dt * t.bobines[ilot.bobines[j]].courant;
    }
    // Un balai entre deux lames laisse un bout de circuit en l'air : une fuite infime le tient.
    for k in 0..nn {
        a0[ou(k, k)] += 1e-8;
    }
    // Les diodes ne sont pas droites : on s'en approche.
    let mut x: Vec<f64> = ilot.noeuds.iter().map(|k| t.tension[*k]).chain(ilot.bobines.iter().map(|k| t.bobines[*k].courant)).collect();
    let mut juste = false;
    let mut vd: Vec<f64> = diodes.iter().map(|d| (x[d.0] - x[d.1]).min(0.6)).collect();
    let mut vt: Vec<f64> = trempes.iter().map(|d| x[d.0] - x[d.1]).collect();
    // Rien n'a bouge depuis le dernier pas : la solution non plus.
    // (Un milliardieme de volt ou d'ampere n'est que du bruit : sans quoi un moteur arrete ne se tairait jamais.)
    let pareil = |a: &[f64], b: &[f64], rien: f64| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= rien + 1e-5 * x.abs().max(y.abs()));
    let (vieux_a, vieux_b, vieux_x) = &ilot.dernier;
    let repos = pareil(vieux_a, &a0, 1e-12) && pareil(vieux_b, &b0, 1e-9) && diodes.is_empty() && trempes.is_empty();
    if repos {
        x.clone_from(vieux_x);
        juste = true;
    }
    for _ in 0..if repos { 0 } else if diodes.is_empty() && trempes.is_empty() { 1 } else { 60 } {
        let (mut a, mut b) = (a0.clone(), b0.clone());
        for (d, v) in diodes.iter().zip(&vd) {
            let (i, g) = d.2.courant(*v, d.3);
            let i = i - g * v;
            ohm(&mut a, d.0, d.1, g);
            b[d.0] -= i;
            b[d.1] += i;
        }
        for (d, v) in trempes.iter().zip(&vt) {
            let (i, g) = courant(&t.cuves[d.2].trempes[d.3].voies, *v, None);
            ohm(&mut a, d.0, d.1, g);
            b[d.0] -= i - g * v;
            b[d.1] += i - g * v;
        }
        let intact = (a.clone(), b.clone());
        if !ilot.creux.resoudre(&mut a, &mut b) {
            // Un pivot nul : la matrice pleine sait en choisir un autre.
            (a, b) = (ilot.creux.pleine(&intact.0), intact.1);
            if !resoudre(&mut a, &mut b) {
                break;
            }
        }
        juste = true;
        if !trempes.is_empty() {
            // Des seuils s'ouvrent et se ferment en chemin : on va droit vers cette solution, et l'on s'arrete la ou les courants
            // s'equilibrent le mieux. Leur energie n'a qu'un creux, et chaque pas y descend.
            let d: Vec<f64> = b.iter().zip(&x).map(|(b, x)| b - x).collect();
            let signe = |k: usize| if k < nn { d[k] } else { -d[k] };
            let (ax, ad) = (ilot.creux.fois(&a0, &x), ilot.creux.fois(&a0, &d));
            let (c0, c1) = (0..taille).fold((0.0, 0.0), |c, k| (c.0 + signe(k) * (ax[k] - b0[k]), c.1 + signe(k) * ad[k]));
            let pousse = |s: f64| {
                let ici = |p: usize, q: usize| (x[p] - x[q] + s * (d[p] - d[q]), d[p] - d[q]);
                c0 + s * c1 + trempes.iter().map(|e| {
                    let (v, dv) = ici(e.0, e.1);
                    dv * courant(&t.cuves[e.2].trempes[e.3].voies, v, None).0
                }).sum::<f64>() + diodes.iter().map(|e| {
                    let (v, dv) = ici(e.0, e.1);
                    dv * e.2.courant(v, e.3).0
                }).sum::<f64>()
            };
            let mut s = (0.0, 1.0);
            if pousse(1.0) > 0.0 {
                for _ in 0..40 {
                    let m = 0.5 * (s.0 + s.1);
                    if pousse(m) > 0.0 { s.1 = m } else { s.0 = m }
                }
            }
            let ecart = d.iter().take(nn).fold(0.0f64, |m, d| m.max(d.abs())) * s.1;
            x.iter_mut().zip(&d).for_each(|(x, d)| *x += s.1 * d);
            for (d, v) in diodes.iter().zip(&mut vd) {
                *v = x[d.0] - x[d.1];
            }
            for (d, v) in trempes.iter().zip(&mut vt) {
                *v = x[d.0] - x[d.1];
            }
            if ecart < 1e-8 {
                break;
            }
            continue;
        }
        let mut ecart = 0.0f64;
        for (d, v) in diodes.iter().zip(&mut vd) {
            let mut neuf = [b[d.0] - b[d.1], 0.0];
            ecart = ecart.max((neuf[0] - *v).abs());
            Genre::Jonction(d.2).retenir(&[*v, 0.0], &mut neuf, d.3, elec::circuit::retient);
            *v = neuf[0];
        }
        x = b;
        if ecart < 1e-6 {
            break;
        }
    }
    if !juste {
        x.fill(0.0);
    }

    let recus = ilot.elements.iter().filter_map(|e| if let Element::Jonction { p, .. } = e { Some(*p) } else { None }).zip(&diodes).map(|(p, d)| {
        let u = x[d.0] - x[d.1];
        let i = d.2.courant(u, d.3).0;
        (p, (i * u).max(0.0), i.abs())
    }).collect();
    repartir(t, n, pieces, blocs, fluides, dt, Lu::Un(&x), recus);
    retenir(t, n, &x);
    if !repos {
        t.ilots[n].dernier = (a0, b0, x);
    }
    repos
}

/// Garde les tensions et les courants d'un ilot, la ou ils sont.
fn retenir(t: &mut Topologie, n: usize, x: &[f64]) {
    let ilot = &t.ilots[n];
    for (q, x) in ilot.noeuds.iter().zip(x) {
        t.tension[*q] = *x;
    }
    for (q, x) in ilot.bobines.iter().zip(&x[ilot.noeuds.len()..]) {
        t.bobines[*q].courant = *x;
    }
}

/// Ce que chacun recoit de ces courants. `recus` : ce que les composants ont deja compte (morceau, W, A).
#[allow(clippy::too_many_arguments)]
fn repartir(t: &mut Topologie, n: usize, pieces: &mut [Posee], blocs: &mut BTreeMap<P3, Bloc>, fluides: &mut Fluides, dt: f64, lu: Lu, recus: Vec<((usize, usize), f64, f64)>) {
    let ilot = &t.ilots[n];
    let nn = ilot.noeuds.len();
    let place = |x: usize| ilot.noeuds.binary_search(&x).unwrap();
    let mut passe: Vec<(P3, f64)> = Vec::new();
    let mut pertes: Vec<(usize, f64)> = Vec::new();
    let mut usures: Vec<((usize, usize), f64)> = Vec::new();
    let mut effets = recus;
    for e in &ilot.elements {
        match e {
            Element::Morceau { piece, morceau, noeuds } => {
                let p = &pieces[*piece];
                let m = &p.analyse.morceaux[*morceau];
                if p.casse[*morceau] {
                    effets.push(((*piece, *morceau), 0.0, 0.0));
                    continue;
                }
                let k = m.corps.m().resistivite / m.corps.m().rho(p.temperature[*morceau]) * p.reste[*morceau];
                let q = noeuds.len();
                let l: Vec<usize> = noeuds.iter().map(|x| place(*x)).collect();
                // Le carre de chaque tension entre deux prises, et ce qu'en font les conductances : la puissance, et le plus fort
                // courant efficace.
                let c: Vec<f64> = (0..q * q).map(|x| if x / q == x % q { 0.0 } else { lu.carre(l[x / q], l[x % q]) }).collect();
                let (mut w, mut fort) = (0.0, 0.0f64);
                for i in 0..q {
                    let y = &m.y[i * q..(i + 1) * q];
                    w -= 0.5 * k * (0..q).map(|j| y[j] * c[i * q + j]).sum::<f64>();
                    let carre: f64 = (0..q).map(|a| y[a] * (0..q).map(|b| y[b] * 0.5 * (c[a * q + i] + c[b * q + i] - c[a * q + b])).sum::<f64>()).sum();
                    fort = fort.max(k * carre.max(0.0).sqrt());
                }
                effets.push(((*piece, *morceau), w.max(0.0), fort));
            }
            Element::Bain { a, b, metal, bain, tension, resistance } => {
                if pieces[metal.0].casse[metal.1] || pieces[bain.0].casse[bain.1] {
                    continue;
                }
                let (x, y) = (place(*a), place(*b));
                let plein = if pieces[bain.0].reste[bain.1] > 0.02 { *tension } else { 0.0 };
                let i = (lu.entre(x, y) - plein) / resistance;
                let i2 = (lu.carre(x, y) - 2.0 * plein * lu.entre(x, y) + plein * plein).max(0.0) / (resistance * resistance);
                let (mm, mb) = (&pieces[metal.0].analyse.morceaux[metal.1], &pieces[bain.0].analyse.morceaux[bain.1]);
                let (cm, cb) = (mm.corps.m(), mb.corps.m());
                if i > 0.0 {
                    // Le courant quitte le metal vers le bain : le metal s'y dissout, s'il n'est pas plus noble.
                    if cm.potentiel.unwrap_or(9.0) < cb.potentiel.unwrap_or(0.0) + 1.1 && cm.molaire > 0.0 && cm.nature == Nature::Metal {
                        usures.push((*metal, i * dt * cm.molaire / (cm.electrons * FARADAY) / mm.masse));
                    }
                } else {
                    usures.push((*bain, -i * dt / (cb.molaire * mb.volume * cb.electrons * FARADAY)));
                }
                effets.push((*bain, i2 * resistance, i.abs()));
                effets.push((*metal, 0.0, i.abs()));
            }
            Element::Jonction { .. } | Element::Pose { .. } | Element::Antenne { .. } => {}
            Element::Garde { piece, k, a, b } => {
                let g = &pieces[*piece].analyse.composants.gardes[*k];
                if let Some(m) = g.isolant {
                    effets.push(((*piece, m), lu.carre(place(*a), place(*b)) * g.fuite, 0.0));
                }
            }
            Element::Trempe { a, b, cuve, qui } => {
                let e = &mut t.cuves[*cuve].trempes[*qui];
                e.u = lu.entre(place(*a), place(*b));
                let (i, _) = courant(&e.voies, e.u, Some(&mut e.courants));
                effets.push(((e.piece, e.morceau), 0.0, i.abs()));
            }
            Element::Canal { a, b, k } => {
                let c = &t.canaux[*k];
                if c.par != Par::Peau {
                    pertes.push((c.quoi.0, lu.carre(place(*a), place(*b)) * c.g));
                }
            }
            Element::Bobine(k) => {
                let bob = &t.bobines[*k];
                let an = &pieces[bob.piece].analyse.bobines[bob.k];
                let i = nn + ilot.bobines.binary_search(k).unwrap();
                let i2 = lu.seul(i);
                let r = pieces[bob.piece].analyse.morceaux[an.morceau].corps.m().rho(pieces[bob.piece].temperature[an.morceau]) * an.longueur / an.section;
                effets.push(((bob.piece, an.morceau), i2 * r, i2.max(0.0).sqrt()));
            }
            Element::Frotte { .. } => {}
            Element::Ohm { a, b, g, fils } => {
                let i = lu.carre(place(*a), place(*b)).sqrt() * g;
                fils.iter().flatten().for_each(|p| passe.push((*p, i)));
            }
            Element::Etoile { ou: p, centre, bouts } => {
                let bl = blocs.get_mut(p).unwrap();
                let (g, vc) = (branche(bl), place(*centre));
                let l: Vec<usize> = bouts.iter().map(|k| place(*k)).collect();
                bl.puissance = l.iter().map(|k| lu.carre(*k, vc) * g).sum();
                bl.courant = l.iter().map(|k| lu.carre(*k, vc).sqrt() * g).sum::<f64>() / 2.0;
                bl.tension = l.iter().flat_map(|a| l.iter().map(|b| lu.carre(*a, *b))).fold(0.0, f64::max).sqrt();
            }
            Element::Source { ou: p, plus, moins } => {
                let bl = blocs.get_mut(p).unwrap();
                if let Role::Source { tension, resistance, .. } = bl.role {
                    let e = if bl.energie > 0.0 { tension } else { 0.0 };
                    let u = lu.entre(place(*plus), place(*moins));
                    let i = (e - u) / resistance;
                    // Elle se vide de ce qu'elle donne ; un courant qui entre par le plus la recharge.
                    bl.energie = (bl.energie - tension * i * dt).max(0.0);
                    (bl.tension, bl.courant, bl.puissance) = (u, i, u * i);
                }
            }
            Element::Puce { k, plus, moins } => {
                if let Some(x) = t.logique.as_ref().map(|x| &x.puces[*k]) {
                    let w = lu.carre(place(*plus), place(*moins)) * x.g;
                    effets.push(((x.piece, x.morceau), w, (w * x.g).sqrt()));
                }
            }
            Element::Broche { k, a, plus, moins } => {
                if let Some((x, l)) = t.logique.as_ref().map(|x| (&x.sorties[*k], x)) {
                    let q = &l.puces[x.puce()];
                    let u = lu.entre(place(*a), place(*moins)) - x.part * lu.entre(place(*plus), place(*moins));
                    effets.push(((q.piece, q.morceau), u * u * x.g, u.abs() * x.g));
                }
            }
            Element::Relais { ou: p, bobine, .. } => {
                let bl = blocs.get_mut(p).unwrap();
                bl.tension = lu.carre(place(bobine[0]), place(bobine[1])).sqrt();
                bl.courant = bl.tension / BOBINE_RELAIS;
                bl.puissance = bl.tension * bl.courant;
            }
        }
    }
    // Ce qui entre dans un fil en ressort : son courant est la moitie de ce que ses bouts voient passer.
    for (p, _) in &passe {
        blocs.get_mut(p).unwrap().courant = 0.0;
    }
    for (p, i) in passe {
        blocs.get_mut(&p).unwrap().courant += i / 2.0;
    }
    for (q, _, _) in &effets {
        (pieces[q.0].puissance[q.1], pieces[q.0].courant[q.1]) = (0.0, 0.0);
    }
    for (q, w, i) in effets {
        pieces[q.0].puissance[q.1] += w;
        pieces[q.0].courant[q.1] = pieces[q.0].courant[q.1].max(i);
    }
    for (c, w) in pertes {
        fluides.chauffer_bain(&t.cuves[c], w * dt);
    }
    for (q, k) in usures {
        let r = &mut pieces[q.0].reste[q.1];
        *r = (*r - k).max(0.0);
    }
}

/// La chaleur : ce que le courant et le feu apportent, ce qui passe aux voisins, a l'air et en lumiere. Implicite : un fil fin
/// ne s'emballe pas.
fn chaleur(t: &mut Topologie, pieces: &mut [Posee], milieux: &[Milieu], dt: f64, evenements: &mut Vec<Evenement>) -> bool {
    let avant: Vec<Vec<f64>> = pieces.iter().map(|p| p.temperature.clone()).collect();
    let mut liens: Vec<Vec<Vec<(usize, usize, f64)>>> = pieces.iter().map(|p| vec![Vec::new(); p.temperature.len()]).collect();
    for (k, p) in pieces.iter().enumerate() {
        for (a, b, g) in &p.analyse.chaleurs {
            liens[k][*a].push((k, *b, *g));
            liens[k][*b].push((k, *a, *g));
        }
    }
    for (a, b, g) in &t.chaleurs {
        liens[a.0][a.1].push((b.0, b.1, *g));
        liens[b.0][b.1].push((a.0, a.1, *g));
    }
    // Rien ne chauffe et tout est a la temperature de l'air : rien a faire.
    let eveille = pieces.iter().zip(milieux).any(|(p, m)| p.puissance.iter().any(|w| *w > 1e-3 * pave()) || p.temperature.iter().any(|x| (x - m.temperature).abs() > 0.3));
    if !eveille {
        return true;
    }
    let mut feu: Vec<Vec<f64>> = pieces.iter().map(|p| vec![0.0; p.temperature.len()]).collect();
    for (k, p) in pieces.iter_mut().enumerate() {
        for m in 0..p.temperature.len() {
            let mo = &p.analyse.morceaux[m];
            let c = mo.corps.m();
            if c.combustion > 0.0 && p.temperature[m] > c.ignition && t.dehors[k][m] > 0.0 && milieux[k].oxygene && !p.casse[m] {
                let kg = (FLAMME * t.dehors[k][m] * dt).min(mo.masse * p.reste[m]);
                feu[k][m] = kg * c.combustion * GARDE / dt;
                p.reste[m] -= kg / mo.masse;
                if p.reste[m] < 0.01 {
                    p.casse[m] = true;
                    evenements.push(Evenement::Brule { ou: t.ordre[k], matiere: mo.corps.matiere });
                }
            }
            if p.temperature[m] > c.oxydation && !p.casse[m] && ((t.dehors[k][m] > 0.0 && milieux[k].oxygene) || mo.enfermee > 0.0) {
                p.reste[m] -= 0.05 * (t.dehors[k][m] + mo.enfermee) * dt / mo.masse;
                if p.reste[m] < 0.3 {
                    p.casse[m] = true;
                    evenements.push(Evenement::Brule { ou: t.ordre[k], matiere: mo.corps.matiere });
                }
            }
        }
    }
    // Les flammes : ce que le feu ne garde pas monte lecher ce qui est au-dessus, et rayonne vers les cotes.
    let mut leche: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (k, f) in feu.iter().enumerate() {
        let reste = f.iter().sum::<f64>() * (1.0 - GARDE) / GARDE;
        if reste <= 0.0 {
            continue;
        }
        let vers = |d: P3| t.ordre.binary_search(&ajoute(t.ordre[k], d)).ok();
        let dessus = vers([0, 1, 0]).or_else(|| vers([0, 2, 0]));
        let cibles = dessus.map(|q| (q, 100.0)).into_iter().chain([[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].into_iter().filter_map(|d| Some((vers(d)?, 25.0))));
        let mut l: Vec<((usize, usize), f64)> = Vec::new();
        for (q, h) in cibles {
            // Un tiers de sa peau est tourne vers le feu.
            l.extend((0..pieces[q].temperature.len()).filter(|m| t.dehors[q][*m] > 0.0 && feu[q][*m] == 0.0).map(|m| ((q, m), h * t.dehors[q][m] / 3.0)));
        }
        let prend: f64 = l.iter().map(|((q, m), g)| g * (T_FLAMME - pieces[*q].temperature[*m]).max(0.0)).sum();
        let part = (reste / prend.max(1e-9)).min(1.0);
        for (qui, g) in l {
            *leche.entry(qui).or_default() += g * part;
        }
    }
    for _ in 0..60 {
        let mut ecart = 0.0f64;
        for k in 0..pieces.len() {
            let mi = &milieux[k];
            let vent = norme(mi.vitesse);
            for m in 0..pieces[k].temperature.len() {
                if pieces[k].casse[m] {
                    continue;
                }
                let mo = &pieces[k].analyse.morceaux[m];
                let (c, x) = (mo.corps.m(), pieces[k].temperature[m]);
                let fin = if mo.corps.forme == Forme::Fil { 0.026 / (mo.corps.mesure.max(1) as f64 * 1e-6) } else { 0.0 };
                let eau = if mi.densite > 100.0 { 80.0 } else { 1.0 };
                // C dT/dt = P + somme g (Tv - T) + h A (Ta - T) + e s A (Ta4 - T4)
                let cap = mo.capacite * pieces[k].reste[m].max(0.01) / dt;
                let (mut g, mut b) = (cap, cap * avant[k][m] + pieces[k].puissance[m] + feu[k][m]);
                if let Some(f) = leche.get(&(k, m)) {
                    g += f;
                    b += f * T_FLAMME;
                }
                for (q, n, gg) in &liens[k][m] {
                    if !pieces[*q].casse[*n] {
                        g += gg;
                        b += gg * pieces[*q].temperature[*n];
                    }
                }
                // Une paroi epaisse de brique a la peau bien plus froide que le coeur.
                let retient = if c.combustion > 0.0 { 0.0 } else { epaisseur(&pieces[k], m) };
                let mut echange = |aire: f64, h: f64, rayon: f64, ta: f64| {
                    let r = c.emissivite * SIGMA * aire * rayon;
                    let part = 1.0 / (1.0 + retient * (h + c.emissivite * SIGMA * rayon * (x * x + ta * ta) * (x + ta)));
                    // T4 se remplace par sa tangente.
                    g += part * (h * aire + 4.0 * r * x.powi(3));
                    b += part * (h * aire * ta + r * (ta.powi(4) + 3.0 * x.powi(4)));
                };
                echange(t.dehors[k][m], ((5.7 + 3.8 * vent) * eau).max(fin), 1.0, mi.temperature);
                if mo.enfermee + mo.au_vide > 0.0 {
                    let te = t.enveloppe[k].filter(|e| *e != m && !pieces[k].casse[*e]).map_or(mi.temperature, |e| pieces[k].temperature[e]);
                    let enferme = t.enferme[k][m];
                    echange(enferme, 4.0f64.max(fin), 0.0, te);
                    // Ce qui rayonne traverse le verre.
                    echange(enferme + mo.au_vide, 0.0, 1.0, if pieces[k].analyse.transparente { mi.temperature } else { te });
                }
                let neuf = (b / g).clamp(20.0, 20_000.0);
                ecart = ecart.max((neuf - x).abs() / x);
                pieces[k].temperature[m] = neuf;
            }
        }
        if ecart < 1e-5 {
            break;
        }
    }
    for (k, p) in pieces.iter_mut().enumerate() {
        for m in 0..p.temperature.len() {
            if p.casse[m] {
                p.temperature[m] = milieux[k].temperature;
                continue;
            }
            let mo = &p.analyse.morceaux[m];
            let c = mo.corps.m();
            if avant[k][m] <= c.ignition && p.temperature[m] > c.ignition && t.dehors[k][m] > 0.0 {
                evenements.push(Evenement::PrendFeu { ou: t.ordre[k], matiere: mo.corps.matiere });
            }
            if p.temperature[m] > c.fusion {
                if c.nature == Nature::Electrolyte {
                    // Il bout : la chaleur en trop s'en va en vapeur.
                    let j = (p.temperature[m] - c.fusion) * mo.capacite * p.reste[m];
                    p.temperature[m] = c.fusion;
                    p.reste[m] -= j / 2.257e6 / mo.masse;
                    if p.reste[m] < 0.02 {
                        p.casse[m] = true;
                        evenements.push(Evenement::Use { ou: t.ordre[k], matiere: mo.corps.matiere });
                    }
                } else {
                    p.casse[m] = true;
                    evenements.push(Evenement::Fond { ou: t.ordre[k], matiere: mo.corps.matiere });
                }
            } else if p.reste[m] <= 0.0 && !p.casse[m] {
                p.casse[m] = true;
                evenements.push(Evenement::Use { ou: t.ordre[k], matiere: mo.corps.matiere });
            }
        }
    }
    // Un centieme de kelvin par seconde : autant dire que rien ne bouge.
    pieces.iter().zip(&avant).all(|(p, a)| p.temperature.iter().zip(a).all(|(x, y)| (x - y).abs() < 0.02 * dt))
}

/// Le couple des aimants et des bobines sur chaque rotor.
fn aimanter(rotors: &mut [Rotor], t: &Topologie, pieces: &[Posee]) {
    for r in rotors.iter_mut() {
        r.magnetique = 0.0;
    }
    let courant = |k: usize| t.bobines[k].courant;
    let affaibli = |k: usize| {
        let an = &pieces[t.bobines[k].piece].analyse.bobines[t.bobines[k].k];
        if an.noyau <= 1.0 {
            return 1.0;
        }
        let x = an.champ * courant(k).abs() / an.saturation.max(0.1);
        1.0 / an.noyau + (1.0 - 1.0 / an.noyau) / (1.0 + x.powi(4)).powf(0.25)
    };
    let aimante = |k: (usize, usize)| {
        let x = (pieces[k.0].temperature[k.1] / pieces[k.0].analyse.morceaux[k.1].corps.m().curie).min(1.0);
        if pieces[k.0].casse[k.1] { 0.0 } else { (1.0 - x.powi(6)).max(0.0).sqrt() }
    };
    for c in &t.couplages {
        match c {
            Couplage::Aimant { bobine, piece, morceau, rotor, t } => {
                let r = &mut rotors[*rotor];
                r.magnetique += courant(*bobine) * Table::lit(&t.pente, r.angle) * aimante((*piece, *morceau)) * affaibli(*bobine);
            }
            Couplage::Bobines { a, b, rotor, t } => {
                let r = &mut rotors[*rotor];
                r.magnetique += courant(*a) * courant(*b) * Table::lit(&t.pente, r.angle) * (affaibli(*a) * affaibli(*b)).sqrt();
            }
            Couplage::Aimants { a, b, rotor, t } => {
                let r = &mut rotors[*rotor];
                r.magnetique -= Table::lit(&t.pente, r.angle) * aimante(*a) * aimante(*b);
            }
        }
    }
}

/// Les rotors d'une machine fixee : les aimants et le vent les poussent, les paliers les freinent, les roues s'entrainent.
fn elan(rotors: &mut [Rotor], t: &Topologie, dt: f64) {
    for r in rotors.iter_mut().filter(|r| r.bloque.is_none()) {
        // Ce qui pend d'un cote de l'axe le tire vers le bas.
        let c = pivote(r.balourd, axe(r.axe), r.angle);
        let poids = scalaire(axe(r.axe), vectoriel(c, [0.0, -r.masse * G, 0.0]));
        r.vitesse += (r.magnetique + r.souffle + poids) * dt / r.inertie;
        let frein = PALIER * r.masse * G * TOURILLON * pave() * dt / r.inertie;
        r.vitesse -= r.vitesse.clamp(-frein, frein);
    }
    for &(i, j, ra, rb, prise) in &t.roulements {
        // Les deux bords vont a la meme vitesse, en sens contraires, tant que la prise tient.
        let (a, b) = (&rotors[i], &rotors[j]);
        let (ia, ib) = (if a.bloque.is_some() { 0.0 } else { 1.0 / a.inertie }, if b.bloque.is_some() { 0.0 } else { 1.0 / b.inertie });
        let glisse = a.vitesse * ra + b.vitesse * rb;
        let k = ra * ra * ia + rb * rb * ib;
        if k > 0.0 {
            let j_ = (glisse / k).clamp(-prise * dt, prise * dt);
            rotors[i].vitesse -= j_ * ra * ia;
            rotors[j].vitesse -= j_ * rb * ib;
        }
    }
    for r in rotors.iter_mut() {
        r.angle = (r.angle + r.vitesse * dt).rem_euclid(TAU);
    }
}

/// La force centrifuge dechire un disque lance trop vite.
fn eclater(rotors: &mut [Rotor], evenements: &mut Vec<Evenement>) {
    for r in rotors {
        if 0.41 * r.densite * (r.vitesse * r.rayon).powi(2) > r.traction {
            evenements.push(Evenement::Eclate { ou: r.pieces[0] });
            r.vitesse = 0.0;
        }
    }
}
