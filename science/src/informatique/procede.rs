//! Ce que la finesse du trait donne a une puce : l'epaisseur de l'isolant, la tension qu'il tient, la vitesse d'une porte, l'aire d'un
//! transistor. Des transistors complementaires, un N et un P par entree ; les memes lois que ceux qu'on dessine a l'atelier
//! (`electronique::Champ`), a l'echelle du micron.
use super::portes::{self, BASCULE, GARDE};
use super::puce::*;
use crate::electronique::EPS0;

/// Le trait le plus fin et le plus large qu'on sache graver (nm). La lumiere d'une lampe a mercure ne fait pas mieux que le micron ; le
/// laser a 193 nm sous l'eau descend a quarante, la lumiere de 13,5 nm a treize.
pub const FINESSES: (u16, u16) = (13, 40_000);
/// L'aire d'un transistor de logique avec ses fils, en carres d'un trait de cote. Les vraies puces des annees 1970 vont de cinquante
/// (le 4004) a cent trente (le Z80).
const CARRES: f64 = 80.0;
/// Les plots et le tour de la puce (m2).
const PLOT: f64 = 2e-8;
/// Les defauts mortels par metre carre, pour un trait de trois microns : un par centimetre carre, l'ordre de 1980.
const DEFAUTS: f64 = 1e4;

/// La mobilite des electrons et des trous dans le silicium depose sur du verre (m2/V.s).
const VERRE: (f64, f64) = (0.01, 0.006);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Procede {
    /// La largeur du trait (m).
    pub trait_: f64,
    /// Grave dans une couche de silicium posee sur du verre, au lieu d'un cristal.
    pub verre: bool,
}

impl Procede {
    /// L'isolant sous les grilles (m) : 125 nm pour dix microns, 25 pour un.
    pub fn oxyde(&self) -> f64 {
        2.5e-8 * (self.trait_ * 1e6).powf(0.7)
    }
    /// La tension ou ses transistors s'ouvrent (V).
    pub fn seuil(&self) -> f64 {
        let t = self.trait_ * 1e6;
        // Sous le micron, la tension d'une puce baisse avec son trait : 5 V a un micron, 3 a 250 nanometres, 1 a treize.
        if self.verre { 2.0 } else if t < 1.0 { 0.7 * t.powf(0.2) } else { 0.6 + 0.1 * t.min(12.0) }
    }
    /// Au-dela, l'isolant finit par se percer (V).
    pub fn tient(&self) -> f64 {
        // Un isolant de quelques atomes d'epaisseur tient un champ plus fort.
        2e8 * (self.trait_ * 1e6).min(1.0).powf(-0.35) * self.oxyde()
    }
    /// En dessous, plus rien ne bascule (V).
    pub fn depart(&self) -> f64 {
        1.8 * self.seuil()
    }
    pub fn cox(&self) -> f64 {
        3.9 * EPS0 / self.oxyde()
    }
    /// Ce que vaut la sortie d'une porte ordinaire : trois entrees a pousser, ses propres jonctions et un peu de fil (F).
    pub fn farads(&self) -> f64 {
        31.0 * self.cox() * self.trait_ * self.trait_
    }
    /// Le retard d'un inverseur dans un circuit ordinaire (s), sous `v` volts, a `t` kelvins ; infini s'il ne bascule pas.
    pub fn porte(&self, v: f64, t: f64) -> f64 {
        let u = v - self.seuil();
        if v < self.depart() {
            return f64::INFINITY;
        }
        // Les electrons et les trous, dans un cristal ou dans une couche de petits grains refondue au laser ; le chaud les freine.
        let (n, p) = if self.verre { VERRE } else { (0.06, 0.022) };
        let chaud = (t / 300.0).powf(1.5);
        // Le transistor N a deux traits de large, le P quatre. Un champ trop fort ne les accelere plus.
        let sature = 1.0 + u / (4e6 * self.trait_);
        let un = |mu: f64, w: f64| 31.0 * self.trait_ * self.trait_ * v / (mu * w * u * u) * chaud * sature;
        // Le corps retient le canal, et l'entree ne monte pas d'un coup : deux fois ce que donnerait un echelon.
        un(n, 2.0) + un(p, 4.0)
    }
    /// Le silicium tient cent cinquante degres ; plus chaud, tout y conduit.
    pub const CHAUD: f64 = 430.0;
}

/// Ce que pese une puce une fois gravee.
#[derive(Clone, Debug, Default)]
pub struct Bilan {
    pub transistors: u64,
    pub portes: u32,
    /// L'aire gravee (m2), et la part qui ne souffre pas un defaut.
    pub aire: f64,
    pub fragile: f64,
    /// Le plus long chemin entre deux battements, en inverseurs.
    pub chemin: f32,
    /// Le plus long chemin jusqu'a une broche, depuis une autre ou depuis le battement (en inverseurs) : le temps d'acces d'une memoire.
    pub acces: f32,
    /// Le retard de chaque operation, dans l'ordre de `Puce::ops` (en inverseurs).
    pub retards: Vec<f32>,
    /// Combien de portes changent quand un bit de ce fil change.
    pub charge: Vec<f32>,
}

/// La mise au point d'une bascule : ce qu'il faut avant le battement, et ce qu'elle met a repondre (en inverseurs).
pub const PREPARE: f32 = 2.0;
pub const REPOND: f32 = 3.0;

pub fn bilan(p: &Puce, pr: &Procede) -> Bilan {
    let mut b = Bilan { charge: vec![1.0; p.largeurs.len()], ..Default::default() };
    let mut quand = vec![0.0f32; p.largeurs.len()];
    for r in &p.registres {
        quand[r.q as usize] = REPOND;
        let l = p.largeur(r.q) as u64;
        b.transistors += l * (BASCULE + if r.si == RIEN { 0 } else { GARDE }) as u64;
        b.charge[r.q as usize] = 4.0;
    }
    for o in &p.ops {
        let w = portes::peser(p, o);
        let t = p.lus(o).iter().map(|n| quand[*n as usize]).fold(0.0, f32::max) + w.retard;
        quand[o.s as usize] = quand[o.s as usize].max(t);
        b.transistors += w.transistors as u64;
        b.portes += w.portes;
        b.retards.push(w.retard);
        b.charge[o.s as usize] = (w.portes as f32 / p.largeur(o.s) as f32).max(0.2);
    }
    let vers = p.registres.iter().flat_map(|r| [r.d, r.si]).chain(p.memoires.iter().flat_map(|m| m.ecrit.iter().flatten().copied())).filter(|n| *n != RIEN);
    b.chemin = vers.map(|n| quand[n as usize]).fold(0.0, f32::max) + PREPARE;
    b.acces = p.ports.iter().flat_map(|q| &q.sorties).flat_map(|(x, si)| [*x, *si]).filter(|n| *n != RIEN).map(|n| quand[n as usize]).fold(0.0, f32::max);
    let carre = pr.trait_ * pr.trait_;
    b.fragile = b.transistors as f64 * CARRES * carre;
    for m in &p.memoires {
        let (t, cases) = portes::memoire(m);
        b.transistors += t as u64;
        if !matches!(m.genre, Genre::Ecran { .. }) {
            b.fragile += cases * carre + (t as f64 - m.mots as f64 * m.largeur as f64 * if m.genre == Genre::Vive { 6.0 } else { 1.0 }).max(0.0) * CARRES * carre * 0.3;
        }
    }
    // Un oscillateur : une resistance, une capacite et un declencheur ; un transistor de sortie large pour les fortes broches.
    b.transistors += 12 * p.oscillateurs.len() as u64 + 10 * p.eveils.len() as u64;
    for q in &p.ports {
        let w = largeur_de_sortie(pr, q.ohms.unwrap_or(OHMS));
        b.fragile += q.largeur as f64 * (PLOT + if q.sorties.is_empty() { 0.0 } else { 4.0 * w * 4.0 * pr.trait_ });
        b.transistors += q.largeur as u64 * if q.sorties.is_empty() { 2 } else { 8 };
    }
    b.aire = b.fragile;
    b
}

/// Ce qu'une sortie ordinaire oppose au courant (ohms).
pub const OHMS: f64 = 150.0;

/// La largeur du transistor N qui oppose `r` ohms, sous dix volts ou ce que tient ce trait (m).
fn largeur_de_sortie(pr: &Procede, r: f64) -> f64 {
    let v = pr.tient().min(12.0);
    pr.trait_ / (if pr.verre { VERRE.0 } else { 0.06 } * pr.cox() * (v - pr.seuil()).max(0.5) * r)
}

/// La part des puces qui sortent sans defaut (Poisson), et combien on en grave sur `plaque` metres carres. Un trait plus fin craint des
/// poussieres plus petites, donc plus nombreuses.
pub fn rendement(b: &Bilan, pr: &Procede, plaque: f64) -> (f64, f64) {
    // Sous le micron, des salles toujours plus propres ont plus que rattrape cela : un defaut par dix centimetres carres a treize nanometres.
    let fin = (pr.trait_ * 1e6).min(1.0);
    let d = DEFAUTS * (3e-6 / pr.trait_.max(1e-6)).powi(2) * fin.powf(1.04);
    ((-b.fragile * d).exp(), (plaque / b.aire.max(1e-9)).floor())
}
