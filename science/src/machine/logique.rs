//! Les puces d'une machine. Ce qui n'est fait que de cuivre entre des broches n'a que deux niveaux : le moteur logique (`informatique`)
//! le suit, battement par battement, et le circuit ordinaire n'en sait rien. Il voit les puces par leur alimentation, ou elles tirent ce
//! qu'elles depensent, et par les broches qui touchent autre chose : la, une sortie compte pour sa moyenne, derriere la resistance de ses
//! transistors, et une entree se lit a la moitie de la tension.
//!
//! Le moteur tourne sur son propre fil de calcul : la machine lui dit au debut du pas ce que le monde y met, et relit au pas suivant ce
//! qu'il en a fait. S'il n'a pas fini, l'ordinateur prend du retard, pas le monde.
use super::*;
use crate::informatique::moteur::{Dessin, Ligne, Moteur, Souvenir, Vu};
use crate::informatique::procede::Procede;
use std::sync::{mpsc, Condvar, Mutex};
use std::time::Instant;

/// Un ecran d'ambre (du sulfure de zinc au manganese) : ce que depense un metre carre allume (W), et ce qu'il rend de lumiere (lm/W).
const AMBRE: f64 = 125.0;
const RENDU: f64 = 2.5;
/// Combien de moteurs calculent en meme temps, toutes machines confondues.
const PERMIS: usize = 3;
/// Ce qu'un moteur peut rattraper (s).
const RATTRAPE: f64 = 0.25;
/// Ce qui relie deux broches comme un simple fil (S) : moins d'un demi-ohm. Un filament, un ruban, une resistance n'en sont pas.
const FRANC: f64 = 2.0;
/// Les changements de touches qu'il voit dans un pas ; les autres attendent le suivant.
const FRAPPES: usize = 8;

pub(super) struct PuceLa {
    pub ou: P3,
    pub piece: usize,
    pub morceau: usize,
    pub plus: usize,
    pub moins: usize,
    /// Ce qu'elle tire de son alimentation (S), et le meme en watts.
    pub g: f64,
    pub watts: f64,
    pub volts: f64,
    pub kelvins: f64,
    touches: u64,
    file: Vec<u64>,
    /// Son ecran : ses mots, et un nombre qui change avec eux. Vide s'il est eteint.
    pub ecran: Vec<u64>,
    pub version: u64,
}
/// Une broche, ou plusieurs sur le meme fil, qui touche autre chose qu'une puce.
pub(super) struct Sortie {
    ligne: usize,
    puce: usize,
    pub noeud: usize,
    pub moins: usize,
    /// Sa conductance quand elle parle, sa moyenne (de 0 a 1), et combien de fois elle change par seconde.
    pub g: f64,
    pub part: f64,
    pub note: f64,
    pousse: Option<bool>,
}
impl Sortie {
    pub fn puce(&self) -> usize {
        self.puce
    }
}

/// Ce que le monde met dans les puces pour ce pas.
struct Ordre {
    dt: f64,
    /// Le temps qu'il peut y passer (s, a l'horloge) : au-dela, il s'arrete ou il en est.
    temps: f64,
    alim: Vec<(f64, f64)>,
    touches: Vec<(usize, Vec<u64>)>,
    dehors: Vec<(usize, Option<bool>)>,
    versions: Vec<u64>,
}
/// Ce qu'elles en ont fait.
struct Rendu {
    fait: f64,
    watts: Vec<f64>,
    vus: Vec<Vu>,
    ecrans: Vec<Option<(u64, Vec<u64>)>>,
    calme: bool,
}

pub(super) struct Logique {
    cles: Vec<(P3, u64, usize)>,
    dessins: Vec<Arc<Dessin>>,
    lignes: Vec<Ligne>,
    /// Les noeuds de chaque ligne que le circuit ordinaire ne suit pas.
    pub noeuds: Vec<Vec<usize>>,
    pub puces: Vec<PuceLa>,
    pub sorties: Vec<Sortie>,
    ici: Option<Box<Moteur>>,
    ailleurs: Option<(mpsc::Sender<(Box<Moteur>, Ordre)>, mpsc::Receiver<(Box<Moteur>, Rendu)>)>,
    du: f64,
    /// Ce qu'il a fait du dernier pas, sur ce qu'on lui demandait.
    pub suit: f64,
    calme: bool,
    /// Son rythme et s'il le tient, au dernier pas fini : le moteur est presque toujours ailleurs quand on le demande.
    allure: Option<(f64, (bool, f64, u64))>,
}

/// Une place parmi les calculs en cours.
struct Place;
static EN_COURS: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());
impl Place {
    fn prendre() -> Place {
        let mut n = EN_COURS.0.lock().unwrap();
        while *n >= PERMIS {
            n = EN_COURS.1.wait(n).unwrap();
        }
        *n += 1;
        Place
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        if let Ok(mut n) = EN_COURS.0.lock() {
            *n -= 1;
        }
        EN_COURS.1.notify_one();
    }
}

fn executer(m: &mut Moteur, o: Ordre) -> Rendu {
    for (c, (v, t)) in o.alim.iter().enumerate() {
        m.alimenter(c, *v, *t);
    }
    for (l, x) in &o.dehors {
        m.pousser(*l, *x);
    }
    let depart = Instant::now();
    let fil: Vec<(usize, u64)> = o.touches.iter().flat_map(|(c, l)| l.iter().map(|b| (*c, *b))).collect();
    let (sautes, part) = (m.sautes, o.dt / (fil.len() + 1) as f64);
    // Si son temps est compte, il regarde l'heure toutes les quatre millisecondes.
    let petit = if o.temps.is_finite() { 0.004 } else { f64::INFINITY };
    let mut fait = 0.0;
    for k in 0..=fil.len() {
        let mut reste = part;
        while reste > 1e-9 {
            let pas = reste.min(petit);
            m.avancer(pas, u64::MAX);
            (reste, fait) = (reste - pas, fait + pas);
            // En retard, il s'arrete la, mais pas avant d'avoir vu chaque touche : enfoncee et relachee d'un coup, elle serait perdue.
            if k == fil.len() && depart.elapsed().as_secs_f64() > o.temps {
                break;
            }
        }
        if let Some((c, b)) = fil.get(k) {
            m.toucher(*c, *b);
        }
    }
    let n = m.dessins.len();
    let f = m.frequence();
    Rendu {
        fait,
        // Il tourne en rond si presque tout ce temps s'est saute ; sans horloge, plus rien n'y bouge.
        calme: fil.is_empty() && (f == 0.0 || (m.sautes - sautes) as f64 > 0.5 * f * fait),
        watts: (0..n).map(|c| m.puissance(c, fait)).collect(),
        vus: o.dehors.iter().map(|(l, _)| m.voir(*l)).collect(),
        ecrans: (0..n).map(|c| {
            let (k, ..) = m.dessins[c].puce.ecran()?;
            let (mots, version) = m.memoire(c, k);
            let version = if m.marche[c].va { version + 1 } else { 0 };
            (version != o.versions[c]).then(|| (version, if version == 0 { Vec::new() } else { mots.to_vec() }))
        }).collect(),
    }
}

/// Ce que chaque ligne touche : ses broches, ses noeuds, et si le circuit ordinaire y a affaire.
pub(super) struct Trace {
    cles: Vec<(P3, u64, usize)>,
    dessins: Vec<Arc<Dessin>>,
    puces: Vec<PuceLa>,
    lignes: Vec<(Ligne, Vec<usize>)>,
}

impl Trace {
    /// Trouve les puces, les fils qui ne vont que de l'une a l'autre, et les retire du circuit ; y met leur alimentation et leurs sorties.
    pub fn suivre(vue: &Vue, debut: &[usize], numero: &[usize], n: usize, elements: &mut Vec<Element>, bobines: &[Bob]) -> Option<Trace> {
        let mut t = Trace { cles: Vec::new(), dessins: Vec::new(), puces: Vec::new(), lignes: Vec::new() };
        let mut broches: Vec<Vec<usize>> = Vec::new();
        for (k, p) in vue.pieces.iter().enumerate() {
            for (r, x) in p.analyse.puces.iter().enumerate() {
                let l: Vec<usize> = x.broches.iter().map(|b| numero[debut[k] + b]).collect();
                let en = |l_: &[u16]| l_.iter().map(|b| l[*b as usize - 1]).collect::<Vec<usize>>();
                let (plus, moins) = (en(&x.dessin.puce.plus), en(&x.dessin.puce.moins));
                // Ses bornes de meme signe se rejoignent dans la puce.
                for l in [&plus, &moins] {
                    elements.extend(l.windows(2).filter(|w| w[0] != w[1]).map(|w| Element::Ohm { a: w[0], b: w[1], g: 10.0, fils: [None; 2] }));
                }
                let (Some(&plus), Some(&moins)) = (plus.first(), moins.first()) else { continue };
                t.cles.push((vue.ordre[k], p.analyse.cle, r));
                t.dessins.push(x.dessin.clone());
                t.puces.push(PuceLa { ou: vue.ordre[k], piece: k, morceau: x.morceau, plus, moins, g: 1e-9, watts: 0.0, volts: 0.0, kelvins: T20, touches: 0, file: Vec::new(), ecran: Vec::new(), version: 0 });
                broches.push(l);
            }
        }
        if t.puces.is_empty() {
            return None;
        }
        let mut metal = Union((0..n).collect());
        let mut autre: Vec<usize> = Vec::new();
        for e in elements.iter() {
            match e {
                Element::Morceau { piece, morceau, noeuds } if noeuds.len() > 1 && { let m = &vue.pieces[*piece].analyse.morceaux[*morceau]; (0..noeuds.len()).all(|i| m.y[i * (noeuds.len() + 1)] > FRANC) } => noeuds.windows(2).for_each(|w| metal.unir(w[0], w[1])),
                Element::Ohm { a, b, g, .. } if *g > FRANC => metal.unir(*a, *b),
                Element::Ohm { a, b, .. } => autre.extend([a, b]),
                Element::Morceau { noeuds, .. } | Element::Pose { noeuds, .. } => autre.extend(noeuds),
                Element::Garde { piece, k, a, b } => {
                    if vue.pieces[*piece].analyse.composants.gardes[*k].farads > 1e-10 {
                        autre.extend([a, b]);
                    }
                }
                Element::Etoile { centre, bouts, .. } => autre.extend(bouts.iter().chain([centre])),
                Element::Bain { a, b, .. } | Element::Jonction { a, b, .. } | Element::Trempe { a, b, .. } | Element::Canal { a, b, .. } | Element::Source { plus: a, moins: b, .. } => autre.extend([a, b]),
                Element::Relais { contact, bobine, .. } => autre.extend(contact.iter().chain(bobine)),
                Element::Bobine(k) => autre.extend([&bobines[*k].a, &bobines[*k].b]),
                Element::Frotte { table, .. } => autre.extend(table.iter().flatten().flat_map(|(a, b)| [a, b])),
                Element::Antenne { .. } | Element::Puce { .. } | Element::Broche { .. } => {}
            }
        }
        let mut mele: std::collections::BTreeSet<usize> = autre.into_iter().map(|x| metal.racine(x)).collect();
        mele.extend(t.puces.iter().flat_map(|p| [p.plus, p.moins]).map(|x| metal.racine(x)).collect::<Vec<_>>());
        let mut lignes: BTreeMap<usize, Vec<(usize, u16)>> = BTreeMap::new();
        for (c, l) in broches.iter().enumerate() {
            let p = &t.dessins[c].puce;
            for b in p.ports.iter().flat_map(|q| &q.broches) {
                lignes.entry(metal.racine(l[*b as usize - 1])).or_default().push((c, *b));
            }
        }
        let logiques: std::collections::BTreeSet<usize> = lignes.keys().copied().filter(|r| !mele.contains(r)).collect();
        let racines: Vec<usize> = (0..n).map(|x| metal.racine(x)).collect();
        elements.retain(|e| match e {
            Element::Morceau { noeuds, .. } => !logiques.contains(&racines[noeuds[0]]),
            Element::Ohm { a, .. } => !logiques.contains(&racines[*a]),
            Element::Garde { a, b, .. } => !logiques.contains(&racines[*a]) && !logiques.contains(&racines[*b]),
            _ => true,
        });
        let mut noeuds: BTreeMap<usize, Vec<usize>> = logiques.iter().map(|r| (*r, Vec::new())).collect();
        for (x, r) in racines.iter().enumerate() {
            if let Some(l) = noeuds.get_mut(r) {
                l.push(x);
            }
        }
        elements.extend(t.puces.iter().enumerate().map(|(k, p)| Element::Puce { k, plus: p.plus, moins: p.moins }));
        t.lignes = lignes.into_iter().map(|(r, l)| {
            let seule = noeuds.remove(&r);
            // Une ligne melee se branche la ou une puce peut parler.
            let qui = l.iter().find(|(c, b)| t.dessins[*c].puce.ports.iter().any(|p| !p.sorties.is_empty() && p.broches.contains(b))).unwrap_or(&l[0]);
            let noeuds = seule.clone().unwrap_or_else(|| vec![qui.0, broches[qui.0][qui.1 as usize - 1]]);
            (Ligne { broches: l, dehors: seule.is_none() }, noeuds)
        }).collect();
        t.lignes.sort_by_key(|l| l.0.broches[0]);
        for (j, (_, x)) in t.lignes.iter().filter(|l| l.0.dehors).enumerate() {
            elements.push(Element::Broche { k: j, a: x[1], plus: t.puces[x[0]].plus, moins: t.puces[x[0]].moins });
        }
        Some(t)
    }

    /// Met le moteur en route : celui d'avant s'il n'a pas change, sinon un neuf ou chaque puce retrouve ce qu'elle savait.
    pub fn demarrer(self, vieux: Option<Logique>, tension: &[f64], garde: impl Fn(P3, usize) -> Option<Souvenir>) -> Logique {
        let Trace { cles, dessins, mut puces, lignes } = self;
        let mut sorties: Vec<Sortie> = lignes.iter().enumerate().filter(|l| l.1 .0.dehors).map(|(ligne, (_, x))| Sortie { ligne, puce: x[0], noeud: x[1], moins: puces[x[0]].moins, g: 0.0, part: 0.0, note: 0.0, pousse: None }).collect();
        let (lignes, noeuds): (Vec<Ligne>, Vec<Vec<usize>>) = lignes.into_iter().map(|(l, x)| { let x = if l.dehors { Vec::new() } else { x }; (l, x) }).unzip();
        let mut anciens: Vec<((P3, u64, usize), Souvenir)> = Vec::new();
        let mut ici = None;
        if let Some(mut v) = vieux {
            v.attendre();
            for (c, p) in cles.iter().zip(&mut puces) {
                if let Some(q) = v.cles.iter().position(|x| x == c).map(|k| &mut v.puces[k]) {
                    (p.g, p.watts, p.volts, p.kelvins, p.touches, p.file, p.ecran, p.version) = (q.g, q.watts, q.volts, q.kelvins, q.touches, std::mem::take(&mut q.file), std::mem::take(&mut q.ecran), q.version);
                }
            }
            let pareil = v.cles == cles && v.lignes.len() == lignes.len() && v.lignes.iter().zip(&lignes).all(|(a, b)| a.broches == b.broches && a.dehors == b.dehors);
            if pareil {
                for (a, b) in sorties.iter_mut().zip(&v.sorties) {
                    (a.g, a.part, a.note, a.pousse) = (b.g, b.part, b.note, b.pousse);
                }
                ici = v.ici.take();
            } else {
                let l = v.souvenirs();
                anciens = v.cles.iter().copied().zip(l).collect();
            }
        }
        let ici = ici.unwrap_or_else(|| {
            let graine = cles.iter().fold(0x9E37u64, |g, c| c.0.iter().fold(g ^ c.1, |g, x| (g ^ *x as u32 as u64).wrapping_mul(0x100_0000_01b3)));
            let mut m = Box::new(Moteur::neuf(dessins.clone(), &lignes, graine));
            for (c, p) in puces.iter_mut().enumerate() {
                p.volts = tension[p.plus] - tension[p.moins];
                m.alimenter(c, p.volts, p.kelvins);
                p.version = u64::MAX;
            }
            for (c, cle) in cles.iter().enumerate() {
                if let Some(s) = anciens.iter().find(|a| a.0 == *cle).map(|a| a.1.clone()).or_else(|| garde(cle.0, cle.2)) {
                    m.rappeler(c, &s);
                }
            }
            m
        });
        Logique { cles, dessins, lignes, noeuds, puces, sorties, ici: Some(ici), ailleurs: None, du: 0.0, suit: 1.0, calme: false, allure: None }
    }
}

impl Logique {
    /// Ce que sait chaque puce, piece par piece.
    pub fn gardes(&mut self) -> Vec<(P3, Souvenir)> {
        let l = self.souvenirs();
        self.puces.iter().map(|p| p.ou).zip(l).collect()
    }
    fn rentrer(&mut self, m: Box<Moteur>) {
        self.allure = Some((m.frequence(), (m.sur, m.pire as f64 * 1e-12, m.rates)));
        self.ici = Some(m);
    }
    /// Attend que le moteur rentre.
    fn attendre(&mut self) {
        if self.ici.is_none() {
            if let Some((m, r)) = self.ailleurs.as_ref().and_then(|a| a.1.recv().ok()) {
                self.rentrer(m);
                self.prendre(r);
            }
        }
    }
    pub fn souvenirs(&mut self) -> Vec<Souvenir> {
        self.attendre();
        self.ici.as_ref().map_or(Vec::new(), |m| (0..self.puces.len()).map(|c| m.souvenir(c)).collect())
    }
    fn prendre(&mut self, r: Rendu) {
        let mut calme = r.calme;
        let duree = r.fait.max(1e-9);
        for (p, w) in self.puces.iter_mut().zip(&r.watts) {
            p.watts += if calme { 0.1 } else { 1.0 } * (*w - p.watts);
        }
        for (k, e) in r.ecrans.into_iter().enumerate() {
            if let Some((version, mots)) = e {
                (self.puces[k].version, self.puces[k].ecran) = (version, mots);
                calme = false;
            }
        }
        for (s, v) in self.sorties.iter_mut().zip(&r.vus) {
            let parle = (v.haut + v.bas) / duree;
            let g = if parle > 1e-6 { parle.min(1.0) / v.ohms.max(0.1) } else { 0.0 };
            let part = if parle > 1e-6 { v.haut / (v.haut + v.bas) } else { 0.0 };
            // Un regard tombe rarement juste sur un nombre entier de tours : on ne bouge que si cela compte.
            if (g - s.g).abs() > 1e-3 * s.g || (part - s.part).abs() > 2e-3 {
                (s.g, s.part) = (g, part);
                calme = false;
            }
            // Trois changements font un tour : sa hauteur se mesure du premier au dernier.
            let note = if v.fronts > 2 { (v.fronts - 1) as f64 / 2.0 / (v.entre.1 - v.entre.0).max(1e-9) } else { 0.0 };
            if (note - s.note).abs() > 5e-3 * s.note {
                s.note = note;
                calme = false;
            }
        }
        self.calme = calme;
    }
    /// Les broches qui battent assez vite pour qu'une oreille les entende, et la tension de leur puce.
    pub fn notes(&self) -> impl Iterator<Item = (&Sortie, f64)> {
        self.sorties.iter().filter(|s| (20.0..16e3).contains(&s.note) && s.g > 0.0).map(|s| (s, self.puces[s.puce].volts))
    }
    /// Relit ce que le moteur a fait, s'il a fini. Rend vrai si rien n'y bouge plus.
    pub fn recolter(&mut self, tension: &mut [f64]) -> bool {
        if self.ici.is_none() {
            match self.ailleurs.as_ref().map(|a| a.1.try_recv()) {
                Some(Ok((m, r))) => {
                    self.rentrer(m);
                    self.suit = r.fait / self.du.max(1e-9);
                    self.du = 0.0;
                    self.prendre(r);
                }
                _ => return false,
            }
        }
        // Pour les instruments : ou en est chaque fil, en gros.
        if let (Some(m), Some(p)) = (&self.ici, self.puces.first()) {
            let bas = tension[p.moins];
            for (l, x) in self.lignes.iter().zip(&self.noeuds).filter(|x| !x.1.is_empty()) {
                let (c, b) = l.broches[0];
                let v = if m.niveau(c, b) { self.puces[c].volts } else { 0.0 };
                x.iter().for_each(|k| tension[*k] = bas + v);
            }
        }
        self.calme && self.puces.iter().all(|p| p.file.is_empty())
    }
    /// Relit les tensions, casse ce qui en recoit trop, et lance le moteur pour la suite.
    pub fn partir(&mut self, dt: f64, tension: &[f64], pieces: &mut [Posee], ordre: &[P3], evenements: &mut Vec<Evenement>, a_part: bool) -> bool {
        let mut calme = true;
        // Quand il tourne en rond, un milliwatt de plus ou de moins n'est que l'instant ou on l'a pese.
        let gros = if self.calme { 1e-3 } else { 0.0 };
        for (k, p) in self.puces.iter_mut().enumerate() {
            let pr: Procede = self.dessins[k].procede;
            let x = &mut pieces[p.piece];
            let mut v = tension[p.plus] - tension[p.moins];
            // Trop de volts percent l'isolant de ses grilles ; a l'envers, le courant passe tout droit et la brule.
            if !x.casse[p.morceau] && (v > pr.tient() || v < -1.0) {
                x.casse[p.morceau] = true;
                evenements.push(Evenement::Perce { ou: ordre[p.piece], matiere: x.analyse.morceaux[p.morceau].corps.matiere });
            }
            if x.casse[p.morceau] {
                v = 0.0;
            }
            (p.volts, p.kelvins) = (v, x.temperature[p.morceau]);
            let allume = if p.ecran.is_empty() { 0.0 } else {
                let points = p.ecran.len() as f64 * 16.0;
                p.ecran.iter().map(|m| m.count_ones() as f64).sum::<f64>() / points * x.analyse.morceaux[p.morceau].cases.len() as f64 * cube() * cube()
            };
            x.lueur = AMBRE * RENDU * allume;
            let g = if v > 0.5 { ((p.watts + AMBRE * allume) / (v * v)).max(1e-9) } else { 1e-9 };
            if (g - p.g).abs() > 0.03 * p.g + gros / (v * v).max(0.25) {
                p.g = g;
                calme = false;
            }
        }
        for s in &mut self.sorties {
            // Personne n'y parle : c'est le monde qui dit le niveau. Un fil que rien ne tient garde le sien.
            if s.g == 0.0 {
                let v = self.puces[s.puce].volts;
                s.pousse = (v > 0.5).then(|| tension[s.noeud] - tension[s.moins] > 0.5 * v);
            }
        }
        self.du = (self.du + dt).min(RATTRAPE.max(dt));
        let Some(mut m) = self.ici.take() else { return false };
        let ordre = Ordre {
            dt: self.du,
            temps: if a_part { 0.9 * self.du.max(0.1) } else { f64::INFINITY },
            alim: self.puces.iter().map(|p| (p.volts, p.kelvins)).collect(),
            touches: self.puces.iter_mut().enumerate().filter(|p| !p.1.file.is_empty()).map(|(k, p)| (k, p.file.drain(..p.file.len().min(FRAPPES)).collect())).collect(),
            dehors: self.sorties.iter().map(|s| (s.ligne, s.pousse)).collect(),
            versions: self.puces.iter().map(|p| p.version).collect(),
        };
        if !a_part {
            let r = executer(&mut m, ordre);
            self.rentrer(m);
            self.du = 0.0;
            self.prendre(r);
            return calme;
        }
        let atelier = self.ailleurs.get_or_insert_with(|| {
            let (envoie, recoit) = mpsc::channel::<(Box<Moteur>, Ordre)>();
            let (rend, relit) = mpsc::channel();
            // (Sans fil de calcul, tout s'arrete la : la machine n'a plus d'ordinateur, le monde continue.)
            let _ = std::thread::Builder::new().name("puces".into()).spawn(move || {
                while let Ok((mut m, o)) = recoit.recv() {
                    let r = {
                        let _place = Place::prendre();
                        executer(&mut m, o)
                    };
                    if rend.send((m, r)).is_err() {
                        return;
                    }
                }
            });
            (envoie, relit)
        });
        if let Err(e) = atelier.0.send((m, ordre)) {
            self.ici = Some(e.0 .0);
        }
        calme
    }
    pub fn toucher(&mut self, ou: P3, touches: u64) -> bool {
        let mut vu = false;
        for (p, _) in self.puces.iter_mut().zip(&self.dessins).filter(|(p, d)| p.ou == ou && !d.puce.touches.is_empty()) {
            if p.touches != touches && p.file.len() < 64 {
                p.touches = touches;
                p.file.push(touches);
                vu = true;
            }
        }
        vu
    }
    pub fn vue(&self, k: usize) -> PuceVue<'_> {
        let p = &self.puces[k];
        PuceVue { ou: p.ou, morceau: p.morceau, dessin: &self.dessins[k], volts: p.volts, watts: p.watts, version: p.version, ecran: &p.ecran, suit: self.suit, hertz: self.allure.map(|a| a.0), sur: self.allure.map(|a| a.1) }
    }
}

/// Ce qu'on voit d'une puce posee.
pub struct PuceVue<'a> {
    pub ou: P3,
    pub morceau: usize,
    pub dessin: &'a Dessin,
    pub volts: f64,
    pub watts: f64,
    /// Son ecran, vide s'il est eteint ; la version change avec lui.
    pub version: u64,
    pub ecran: &'a [u64],
    /// La part du temps du monde que son moteur arrive a suivre.
    pub suit: f64,
    /// L'horloge la plus vive ; tous les signaux arrivent-ils a temps, le plus long chemin (s), et combien ont ete rates. Rien tant que le
    /// moteur est au travail.
    pub hertz: Option<f64>,
    pub sur: Option<(bool, f64, u64)>,
}

impl Machine {
    /// Les touches d'un clavier, une par bit : ce qu'une main y tient enfonce.
    pub fn toucher(&mut self, ou: P3, touches: u64) -> bool {
        let vu = self.topo.as_mut().and_then(|t| t.logique.as_mut()).is_some_and(|l| l.toucher(ou, touches));
        self.calme &= !vu;
        vu
    }
    /// Les broches qui touchent autre chose qu'une puce : sa conductance (S), la part du temps en haut, et ce qu'elle bat (Hz).
    pub fn sorties(&self) -> Vec<(f64, f64, f64)> {
        self.topo.iter().filter_map(|t| t.logique.as_ref()).flat_map(|l| l.sorties.iter().map(|s| (s.g, s.part, s.note))).collect()
    }
    pub fn puces(&self) -> impl Iterator<Item = PuceVue<'_>> {
        self.topo.iter().filter_map(|t| t.logique.as_ref()).flat_map(|l| (0..l.puces.len()).map(|k| l.vue(k)))
    }
    /// Attend que les puces aient fini leur pas : pour les essais, et pour sauver le monde.
    pub fn attendre_les_puces(&mut self) {
        if let Some(l) = self.topo.as_mut().and_then(|t| t.logique.as_mut()) {
            l.attendre();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::informatique::exemples::lire;

    /// Une machine si chargee que le temps du pas est toujours deja passe : l'ordinateur prend du retard, et ne perd aucune touche.
    #[test]
    fn une_machine_en_retard_ne_perd_pas_de_touche() {
        let b = crate::exemples::bureau();
        let mut m = Machine::default();
        for (p, plan, t) in b.montage() {
            m.poser(p, Arc::new(Analyse::de(&plan).unwrap()), t);
        }
        for (p, plus, tension) in b.piles {
            m.blocs.insert(p, Bloc::neuf(Role::Source { plus, tension, resistance: 0.05 }));
        }
        (0..12).for_each(|_| m.avancer(0.1, &Calme));
        let l = m.topo.as_mut().unwrap().logique.as_mut().unwrap();
        let clavier = l.dessins.iter().position(|d| !d.puce.touches.is_empty()).unwrap();
        let ecran = l.dessins.iter().position(|d| d.puce.ecran().is_some()).unwrap();
        let noms = l.dessins[clavier].puce.touches[0].noms.clone();
        let mut moteur = l.ici.take().unwrap();
        let mut pas = |dt: f64, temps: f64, touches: Vec<u64>| executer(&mut moteur, Ordre {
            dt,
            temps,
            alim: l.puces.iter().map(|p| (p.volts, p.kelvins)).collect(),
            touches: vec![(clavier, touches)],
            dehors: l.sorties.iter().map(|s| (s.ligne, s.pousse)).collect(),
            versions: vec![0; l.puces.len()],
        });
        for c in "AFFICHE 6*7\n".chars() {
            let n = match c { '\n' => "Ent".into(), ' ' => "Esp".into(), c => c.to_string() };
            let r = pas(0.1, 0.0, vec![1 << noms.iter().position(|x| *x == n).unwrap(), 0]);
            assert!(r.fait > 0.05 && r.fait < 0.09, "il prend du retard : {} s", r.fait);
        }
        let r = pas(1.0, f64::INFINITY, Vec::new());
        let vu = lire(&r.ecrans[ecran].as_ref().unwrap().1);
        assert!(vu.iter().any(|l| l == "42"), "{vu:?}");
    }
}
