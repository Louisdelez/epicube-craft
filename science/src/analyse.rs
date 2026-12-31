//! Ce que la forme et les matieres d'une piece donnent d'elles-memes. Rien ici ne regarde a quoi la piece « sert ».
//!
//! - les morceaux : les cases voisines d'un meme corps ; chacun a sa masse, sa chaleur, ses aires a l'air ;
//! - les prises : la ou un morceau touche une face de la piece ou un autre morceau. Entre ses prises, la resistance d'un
//!   morceau vient de l'equation de Laplace, resolue case par case ;
//! - les bobinages : leurs spires, leur fil, leur inductance (formule de Neumann), leur noyau ;
//! - les aimants : des dipoles ; la prise au vent : des bouts de surface et leur normale.
use crate::taille;
use crate::electronique::composants::{self, Composants};
use crate::geometrie::*;
use crate::informatique::montage::{self, Puce};
use crate::matieres::{polarisation, Matiere, Nature, MATIERES};
use crate::plan::*;
use crate::unites::MU0;

/// Au-dela, une piece est trop hachee pour qu'on la suive.
pub const MORCEAUX_MAX: usize = 120;
const RIEN: u16 = u16::MAX;

#[derive(Clone, Debug)]
pub struct Morceau {
    pub corps: Corps,
    pub cases: Vec<u16>,
    /// Ce que ses tailles (dalles, pentes...) laissent de ses cubes : 1, s'ils sont entiers.
    pub part: f64,
    pub volume: f64,
    pub masse: f64,
    /// Ce qu'il faut de chaleur pour un kelvin (J/K).
    pub capacite: f64,
    /// Les aires a l'air libre, contre de l'air enferme, contre le vide, et sur chaque face de la piece (m2).
    pub a_l_air: f64,
    pub enfermee: f64,
    pub au_vide: f64,
    pub au_bord: [f64; 6],
    /// Les prises de ce morceau, et la conductance entre elles a 20 degres (une matrice, en lignes).
    pub prises: Vec<usize>,
    pub y: Vec<f64>,
    /// Pour un liquide : les cotes par ou rien ne le retient (un bit par face).
    pub fuit: u8,
    /// D'une couche mince et plate : l'axe qui la traverse.
    pub normale: Option<u8>,
}

impl Morceau {
    pub fn conduit(&self) -> bool {
        // Une plaquette gravee est couverte de son isolant : on ne la touche que par ses broches.
        self.corps.m().conduit() && self.corps.forme != Forme::Grave
    }
    pub fn bobine(&self) -> bool {
        self.corps.forme == Forme::Bobine
    }
    /// L'aire que chacune de ses cases offre a une voisine, le long de cet axe (m2). Une couche mince se montre en entier de face,
    /// et par sa seule tranche de cote.
    pub fn montre(&self, axe: usize) -> f64 {
        match self.normale {
            Some(n) if n as usize == axe => cube() * cube(),
            _ => cube() * cube() * self.corps.section() * self.part,
        }
    }
    /// De son milieu a ce bord, le long de cet axe (m).
    pub fn demi(&self, axe: usize) -> f64 {
        0.5 * if self.normale == Some(axe as u8) { self.corps.d() } else { cube() }
    }
    /// La chaleur qui passe d'une de ses cases a une case voisine de `b`, le long de cet axe (W/K).
    pub fn chaleur_vers(&self, axe: usize, b: &Morceau, axe_b: usize) -> f64 {
        self.montre(axe).min(b.montre(axe_b)) / (self.demi(axe) / self.corps.m().conduction.max(1e-3) + b.demi(axe_b) / b.corps.m().conduction.max(1e-3))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ou {
    Face(u8),
    Contre(u16),
    /// Un morceau qui ne touche rien garde une prise, pour les frottements et les instruments.
    Dedans,
}

#[derive(Clone, Copy, Debug)]
pub struct Prise {
    pub morceau: usize,
    pub ou: Ou,
    pub milieu: V3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jonction {
    /// Deux conducteurs qui se touchent.
    Franche,
    /// Un metal (`a`) dans un bain (`b`) : la tension que le metal y prend, et la resistance de la surface.
    Bain { tension: f64, resistance: f64 },
    /// Du silicium P (`a`) contre du N (`b`) ; l'aire (m2).
    Diode { aire: f64 },
    /// Un metal contre un semi-conducteur peu dope : le courant passe de `a` vers `b`.
    Barriere { aire: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: usize,
    pub b: usize,
    pub genre: Jonction,
}

/// Un bout de courant : son milieu, sa direction fois sa longueur (m, pour un ampere dans le fil), son cote.
#[derive(Clone, Copy, Debug)]
pub struct Bout {
    pub ou: V3,
    pub dl: V3,
    pub cote: f64,
}

#[derive(Clone, Debug)]
pub struct Bobine {
    pub morceau: usize,
    pub axe: V3,
    pub centre: V3,
    pub tours: f64,
    /// La longueur et la section du fil (m, m2).
    pub longueur: f64,
    pub section: f64,
    pub bouts: Vec<Bout>,
    /// Sans son noyau (H).
    pub inductance: f64,
    /// Combien de fois le noyau de fer renforce le champ, son champ au milieu pour un ampere, et la ou il sature (T).
    pub noyau: f64,
    pub champ: f64,
    pub saturation: f64,
    /// Le debut et la fin du fil.
    pub prises: [usize; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Dipole {
    pub ou: V3,
    /// A m2
    pub moment: V3,
    pub morceau: usize,
}

/// Un bout de surface : son milieu, et sa normale vers l'air fois son aire.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    pub ou: V3,
    pub aire: V3,
}

/// Ce qui coulisse d'une seule piece : des morceaux qui se touchent, le long du meme axe.
#[derive(Clone, Debug)]
pub struct Coulisse {
    /// 0, 1, 2 : l'axe de la piece.
    pub axe: usize,
    pub morceaux: Vec<usize>,
    pub masse: f64,
    /// Le jeu autour (m).
    pub jeu: f64,
}

#[derive(Clone, Debug)]
pub struct Analyse {
    pub plan: Plan,
    pub cle: u64,
    /// Le morceau de chaque case, plus un ; 0 : de l'air ou du vide.
    pub cases: Vec<u16>,
    pub morceaux: Vec<Morceau>,
    pub prises: Vec<Prise>,
    pub contacts: Vec<Contact>,
    /// La chaleur qui passe d'un morceau a l'autre (W/K).
    pub chaleurs: Vec<(usize, usize, f64)>,
    pub bobines: Vec<Bobine>,
    pub dipoles: Vec<Dipole>,
    pub surfaces: Vec<Surface>,
    pub coulisses: Vec<Coulisse>,
    /// Les cases dessinees pleines d'eau douce : un creux, et l'eau qu'on y verse en posant la piece.
    pub eau: Vec<u16>,
    /// Les cases d'un vide bien ferme.
    pub pompe: Vec<u16>,
    pub masse: f64,
    pub centre: V3,
    /// L'inertie autour des trois axes qui passent au milieu du bloc (kg m2).
    pub inertie: V3,
    /// Le plus loin que la matiere va de chacun de ces axes (m).
    pub rayon: V3,
    /// La plus faible resistance a la traction de ce qui la tient (Pa).
    pub traction: f64,
    pub transparente: bool,
    /// Ce qu'elle a d'electronique : ce qui garde des charges, les transistors, les lampes.
    pub composants: Composants,
    pub puces: Vec<Puce>,
    /// Ce que l'atelier fait remarquer.
    pub avis: Vec<String>,
}

/// La place d'une case sur une face : 0 a 255.
pub fn a_plat(face: usize, p: [usize; 3]) -> usize {
    let a = face / 2;
    p[(a + 1) % 3] + N * p[(a + 2) % 3]
}
/// La case de la piece qui affleure cette face a cette place.
pub fn du_plat(face: usize, k: usize) -> [usize; 3] {
    let a = face / 2;
    let mut p = [0; 3];
    p[a] = if face % 2 == 0 { N - 1 } else { 0 };
    p[(a + 1) % 3] = k % N;
    p[(a + 2) % 3] = k / N;
    p
}

impl Analyse {
    /// Ce morceau, a cette place d'une face ; None : de l'air.
    pub fn sur_face(&self, face: usize, k: usize) -> Option<usize> {
        self.cases[rang(du_plat(face, k))].checked_sub(1).map(|m| m as usize)
    }
    /// La prise de ce morceau sur cette face, ou celle qui le represente.
    pub fn prise(&self, morceau: usize, face: Option<usize>) -> Option<usize> {
        let l = &self.morceaux[morceau].prises;
        face.and_then(|f| l.iter().copied().find(|p| self.prises[*p].ou == Ou::Face(f as u8))).or_else(|| l.first().copied())
    }

    /// La taille de ce qui est dans cette case (un cube, le plus souvent).
    pub fn taille(&self, i: usize) -> (u8, u8) {
        self.plan.corps_de(i).map_or((0, 0), |c| c.taille)
    }
    /// Etudie un plan ; en erreur, pourquoi il ne peut pas exister.
    pub fn de(plan: &Plan) -> Result<Analyse, String> {
        let _e = plan.echelle();
        let mut plan = plan.clone();
        plan.ranger();
        if plan.vide() {
            return Err("La pièce est vide.".into());
        }
        let mut avis: Vec<String> = Vec::new();
        let est_vide = |i: usize| plan.corps_de(i).is_some_and(|c| c.m().nature == Nature::Vide);
        let est_eau = |i: usize| plan.corps_de(i).is_some_and(|c| c.m().mot == "eau");
        // Une dalle, une pente : l'air entre dans ce qu'elle laisse de sa case.
        let creuse = |i: usize| plan.corps_de(i).filter(|c| taille::aeree(c.taille.0)).map(|c| c.taille);
        let taille_de = |i: usize| plan.corps_de(i).map_or((0, 0), |c| c.taille);
        let matiere = |i: usize| plan.cases[i] != 0 && !est_vide(i) && !est_eau(i);
        let plein = |i: usize| matiere(i) && creuse(i).is_none();
        // L'air libre : ce qui communique avec le dehors. Le vide mal ferme s'emplit d'air.
        let mut libre = vec![false; CASES];
        let mut pile: Vec<usize> = (0..CASES).filter(|i| !plein(*i) && place(*i).iter().any(|k| *k == 0 || *k == N - 1)).collect();
        while let Some(i) = pile.pop() {
            if std::mem::replace(&mut libre[i], true) {
                continue;
            }
            pile.extend((0..6).filter_map(|f| Some((f, voisine(i, f)?))).filter(|(f, j)| !plein(*j) && !libre[*j] && taille::passe(creuse(i), *f, creuse(*j))).map(|x| x.1));
        }
        if (0..CASES).any(|i| est_vide(i) && libre[i]) {
            avis.push("Le vide n'est pas fermé : l'air y rentre.".into());
        }
        let pompe = |i: usize| est_vide(i) && !libre[i];

        // Les morceaux.
        let mut cases = vec![0u16; CASES];
        let mut morceaux: Vec<Morceau> = Vec::new();
        for i in 0..CASES {
            if !matiere(i) || cases[i] != 0 {
                continue;
            }
            if morceaux.len() == MORCEAUX_MAX {
                return Err(format!("La pièce a trop de morceaux séparés ({MORCEAUX_MAX} au plus)."));
            }
            let (n, corps) = (morceaux.len() as u16 + 1, plan.corps_de(i).unwrap().en((0, 0)));
            let (mut lot, mut k, mut part) = (vec![i as u16], 0, 0.0);
            cases[i] = n;
            while k < lot.len() {
                let c = lot[k] as usize;
                k += 1;
                part += taille::TAILLES[taille_de(c).0 as usize].volume;
                for (f, j) in (0..6).filter_map(|f| Some((f, voisine(c, f)?))) {
                    if cases[j] == 0 && (plan.cases[j] == plan.cases[c] || matiere(j) && plan.corps_de(j).is_some_and(|x| x.en((0, 0)) == corps)) && taille::touche(taille_de(c), f, taille_de(j)) > 0.0 {
                        cases[j] = n;
                        lot.push(j as u16);
                    }
                }
            }
            let volume = part * cube().powi(3) * corps.volume();
            let part = part / lot.len() as f64;
            let masse = volume * corps.m().densite;
            morceaux.push(Morceau { corps, cases: lot, part, volume, masse, capacite: masse * corps.m().chaleur, a_l_air: 0.0, enfermee: 0.0, au_vide: 0.0, au_bord: [0.0; 6], prises: Vec::new(), y: Vec::new(), fuit: 0, normale: None });
        }
        if morceaux.is_empty() {
            return Err("La pièce est vide.".into());
        }
        let eau: Vec<u16> = (0..CASES).filter(|i| est_eau(*i)).map(|i| i as u16).collect();
        for n in 0..morceaux.len() {
            morceaux[n].normale = normale_de(n, &morceaux, &cases);
        }

        // Ce que chaque case touche.
        let mut chaleurs: std::collections::BTreeMap<(usize, usize), f64> = Default::default();
        let mut touches: std::collections::BTreeMap<(usize, usize), Vec<(usize, usize)>> = Default::default();
        for n in 0..morceaux.len() {
            for k in 0..morceaux[n].cases.len() {
                let i = morceaux[n].cases[k] as usize;
                let corps = morceaux[n].corps;
                let (mut air, mut clos, mut vide, mut bord) = (0usize, 0usize, 0usize, [0usize; 6]);
                let ici = taille_de(i);
                if creuse(i).is_some() {
                    // Ce qu'elle montre au-dedans de sa propre case.
                    let a = taille::aire(ici.0) * cube() * cube();
                    if libre[i] { morceaux[n].a_l_air += a } else { morceaux[n].enfermee += a }
                }
                for f in 0..6 {
                    if ici.0 != 0 && taille::montre(ici, f) == 0 {
                        continue;
                    }
                    match voisine(i, f) {
                        None => bord[f] += 1,
                        Some(j) if cases[j] == 0 && pompe(j) => vide += 1,
                        Some(j) if cases[j] == 0 && libre[j] => {
                            air += 1;
                            morceaux[n].fuit |= 1 << f;
                        }
                        Some(j) if cases[j] == 0 => clos += 1,
                        Some(j) if taille::touche(ici, f, taille_de(j)) == 0.0 => if libre[j] { air += 1 } else { clos += 1 },
                        Some(j) if cases[j] as usize != n + 1 => {
                            let m = cases[j] as usize - 1;
                            touches.entry((n, m)).or_default().push((i, f));
                            if n < m {
                                *chaleurs.entry((n, m)).or_default() += morceaux[n].chaleur_vers(f / 2, &morceaux[m], f / 2) * if ici.0 | taille_de(j).0 == 0 { 1.0 } else { taille::touche(ici, f, taille_de(j)) };
                            }
                        }
                        _ => {}
                    }
                    if bord[f] > 0 {
                        morceaux[n].fuit |= 1 << f;
                    }
                }
                let total = air + clos + vide + bord.iter().sum::<usize>();
                if total > 0 {
                    let part = corps.aire(total) / total as f64;
                    let m = &mut morceaux[n];
                    m.a_l_air += air as f64 * part;
                    m.enfermee += clos as f64 * part;
                    m.au_vide += vide as f64 * part;
                    for f in 0..6 {
                        m.au_bord[f] += bord[f] as f64 * part;
                    }
                }
            }
        }
        tient(&morceaux, &touches)?;
        let puces = montage::lire(&plan, &morceaux, &touches)?;
        let coulisses = coulisses(&morceaux, &touches);

        // Les prises, et la resistance entre elles.
        let mut prises: Vec<Prise> = Vec::new();
        let mut contre: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
        for n in 0..morceaux.len() {
            if !morceaux[n].conduit() {
                continue;
            }
            // De chaque prise : ses cases, et l'axe par ou elle y entre.
            let mut surfaces: Vec<(Ou, Vec<(usize, usize)>)> = Vec::new();
            for f in 0..6 {
                let l: Vec<(usize, usize)> = morceaux[n].cases.iter().map(|c| (*c as usize, f / 2)).filter(|i| voisine(i.0, f).is_none()).collect();
                if !l.is_empty() {
                    surfaces.push((Ou::Face(f as u8), l));
                }
            }
            for ((a, b), l) in touches.range((n, 0)..(n + 1, 0)) {
                debug_assert_eq!(*a, n);
                if morceaux[*b].conduit() {
                    surfaces.push((Ou::Contre(*b as u16), l.iter().map(|x| (x.0, x.1 / 2)).collect()));
                }
            }
            if surfaces.is_empty() {
                surfaces.push((Ou::Dedans, vec![(morceaux[n].cases[0] as usize, 0)]));
            }
            let debut = prises.len();
            for (ou, l) in &surfaces {
                let c = l.iter().fold([0.0; 3], |a, i| plus(a, milieu(i.0)));
                if let Ou::Contre(b) = ou {
                    contre.insert((n, *b as usize), prises.len());
                }
                prises.push(Prise { morceau: n, ou: *ou, milieu: fois(c, 1.0 / l.len() as f64) });
            }
            morceaux[n].prises = (debut..prises.len()).collect();
            if !morceaux[n].bobine() {
                let l: Vec<Vec<(usize, usize)>> = surfaces.into_iter().map(|s| s.1).collect();
                morceaux[n].y = laplace(&morceaux[n], &l);
            }
        }
        let mut contacts = Vec::new();
        for ((a, b), l) in &touches {
            let (Some(&pa), Some(&pb)) = (contre.get(&(*a, *b)), contre.get(&(*b, *a))) else { continue };
            let aire = l.iter().map(|x| morceaux[*a].montre(x.1 / 2).min(morceaux[*b].montre(x.1 / 2))).sum();
            // Le vernis d'un bobinage l'isole de son noyau.
            let verni = |x: usize, y: usize| morceaux[x].bobine() && morceaux[y].corps.m().mu > 1.5;
            if a < b && !verni(*a, *b) && !verni(*b, *a) {
                contacts.extend(jonction(pa, morceaux[*a].corps.m(), pb, morceaux[*b].corps.m(), aire));
            }
        }

        // La masse et ce qui en vient.
        let (mut masse, mut centre, mut inertie, mut rayon) = (0.0, [0.0; 3], [0.0; 3], [0.0f64; 3]);
        for m in &morceaux {
            let par = m.masse / m.cases.len() as f64;
            for c in &m.cases {
                let p = milieu(*c as usize);
                masse += par;
                centre = plus(centre, fois(p, par));
                for k in 0..3 {
                    let r2 = p[(k + 1) % 3].powi(2) + p[(k + 2) % 3].powi(2);
                    inertie[k] += par * (r2 + cube() * cube() / 6.0);
                    rayon[k] = rayon[k].max(r2.sqrt() + 0.35 * cube());
                }
            }
        }
        let volume: f64 = morceaux.iter().map(|m| m.volume).sum();
        let traction = morceaux.iter().filter(|m| m.volume > 0.05 * volume && m.corps.m().traction > 0.0).map(|m| m.corps.m().traction).fold(f64::INFINITY, f64::min);

        let mut bobines = Vec::new();
        for (n, m) in morceaux.iter().enumerate().filter(|(_, m)| m.bobine()) {
            let bouts = bouts_du_fil(n, m, &prises, &morceaux);
            match bobiner(n, m, &bouts, &prises, &plan) {
                Ok(b) => bobines.push(b),
                Err(e) => avis.push(e),
            }
        }
        let mut dipoles = Vec::new();
        for (n, m) in morceaux.iter().enumerate().filter(|(_, m)| m.corps.forme == Forme::Aimant) {
            if m.corps.m().remanence <= 0.0 {
                avis.push(format!("{} ne garde pas l'aimantation.", m.corps.m().nom));
                continue;
            }
            let sens = FACES[m.corps.axe as usize % 6].map(|x| x as f64);
            for (ou, k) in grouper(&m.cases, 2) {
                dipoles.push(Dipole { ou, moment: fois(sens, m.corps.m().remanence / MU0 * k * cube().powi(3)), morceau: n });
            }
        }
        for m in &morceaux {
            if m.corps.m().nature == Nature::Electrolyte && m.fuit & !(1 << 2) != 0 {
                avis.push(format!("{} : rien ne retient ce liquide d'un côté.", m.corps.m().nom));
            }
        }
        let transparente = (0..CASES).any(|i| plan.corps_de(i).is_some_and(|c| c.m().transparente));
        let surfaces = surfaces(&plan, &cases, &libre);
        let mut a = Analyse {
            composants: Composants::default(),
            puces: Vec::new(),
            cle: plan.cle(), cases, prises, contacts, chaleurs: chaleurs.into_iter().map(|((a, b), g)| (a, b, g)).collect(), bobines, dipoles, surfaces, coulisses, eau, pompe: (0..CASES).filter(|i| pompe(*i)).map(|i| i as u16).collect(), masse,
            centre: fois(centre, 1.0 / masse.max(1e-12 * pave3())), inertie, rayon, traction, transparente, avis, morceaux, plan,
        };
        a.composants = composants::lire(&a);
        a.puces = puces.into_iter().map(|(morceau, dessin, broches, rendement)| {
            let vitre = Some(&dessin.puce).filter(|p| p.ecran().is_some() || !p.touches.is_empty()).and_then(|_| montage::vitre(&a, morceau));
            Puce { morceau, broches: broches.iter().map(|m| a.morceaux[*m].prises[0]).collect(), dessin, rendement, vitre }
        }).collect();
        Ok(a)
    }

    pub fn pompe(&self, i: usize) -> bool {
        self.pompe.binary_search(&(i as u16)).is_ok()
    }

    /// Combien de chaque matiere il faut (m3).
    pub fn matieres(&self) -> Vec<(u8, f64)> {
        let mut v = vec![0.0; MATIERES.len()];
        for m in &self.morceaux {
            v[m.corps.matiere as usize] += m.volume;
        }
        for i in &self.eau {
            v[self.plan.corps_de(*i as usize).unwrap().matiere as usize] += cube().powi(3);
        }
        v.into_iter().enumerate().filter(|x| x.1 > 0.0).map(|(k, x)| (k as u8, x)).collect()
    }
}

/// Ce que fait le contact de deux conducteurs, sur cette aire (m2).
pub fn jonction(a: usize, ma: &Matiere, b: usize, mb: &Matiere, aire: f64) -> Option<Contact> {
    let bain = |m: &Matiere| m.nature == Nature::Electrolyte;
    Some(match (ma.nature, mb.nature) {
        (_, Nature::Electrolyte) if !bain(ma) => {
            // Un metal noble laisse au bain le soin de se reduire ; un autre s'y dissout, a son propre potentiel.
            let r = mb.potentiel.unwrap_or(0.0);
            Contact { a, b, genre: Jonction::Bain { tension: ma.potentiel.unwrap_or(r).min(r), resistance: polarisation(mb) / aire.max(1e-9 * pave() * pave()) } }
        }
        (Nature::Electrolyte, _) if !bain(mb) => return jonction(b, mb, a, ma, aire),
        (Nature::SemiP, Nature::SemiN) => Contact { a, b, genre: Jonction::Diode { aire } },
        (Nature::SemiN, Nature::SemiP) => return jonction(b, mb, a, ma, aire),
        // L'aluminium s'allie au silicium P, l'etain au N : leur contact ne redresse pas.
        (Nature::Metal, Nature::SemiN | Nature::SemiP) if mb.semi.is_some_and(|s| !s.fort()) => match (mb.nature, ma.mot) {
            (Nature::SemiP, "aluminium") | (Nature::SemiN, "etain" | "soudure") if mb.mot != "galene" => Contact { a, b, genre: Jonction::Franche },
            (Nature::SemiN, _) => Contact { a, b, genre: Jonction::Barriere { aire } },
            _ => Contact { a: b, b: a, genre: Jonction::Barriere { aire } },
        },
        (Nature::SemiN | Nature::SemiP, Nature::Metal) => return jonction(b, mb, a, ma, aire),
        _ => Contact { a, b, genre: Jonction::Franche },
    })
}

/// L'axe qui traverse une couche mince et plate : celui ou elle n'a jamais deux cases de suite, et ou elle touche le plus de choses.
fn normale_de(n: usize, morceaux: &[Morceau], cases: &[u16]) -> Option<u8> {
    let m = &morceaux[n];
    if !m.corps.plate() {
        return None;
    }
    let en = |c: &u16, f: usize| voisine(*c as usize, f).map_or(0, |j| cases[j] as usize);
    let plate = |axe: usize| m.cases.iter().all(|c| en(c, 2 * axe) != n + 1);
    let touche = |axe: usize| m.cases.iter().flat_map(|c| [en(c, 2 * axe), en(c, 2 * axe + 1)]).filter(|x| *x != 0).count();
    (0..3).filter(|a| plate(*a)).max_by_key(|a| (touche(*a), 3 - a)).map(|a| a as u8)
}

/// Les morceaux qui coulissent ensemble.
fn coulisses(morceaux: &[Morceau], touches: &std::collections::BTreeMap<(usize, usize), Vec<(usize, usize)>>) -> Vec<Coulisse> {
    let axe = |k: usize| (morceaux[k].corps.forme == Forme::Coulisse).then_some(morceaux[k].corps.axe as usize / 2);
    let mut pris = vec![false; morceaux.len()];
    let mut l = Vec::new();
    for k in 0..morceaux.len() {
        let (Some(a), false) = (axe(k), pris[k]) else { continue };
        pris[k] = true;
        let (mut lot, mut i) = (vec![k], 0);
        while i < lot.len() {
            let x = lot[i];
            for (_, y) in touches.keys().filter(|t| t.0 == x) {
                if axe(*y) == Some(a) && !std::mem::replace(&mut pris[*y], true) {
                    lot.push(*y);
                }
            }
            i += 1;
        }
        let jeu = lot.iter().map(|m| morceaux[*m].corps.mesure.max(1) as f64 * 1e-6).fold(f64::INFINITY, f64::min);
        l.push(Coulisse { axe: a, masse: lot.iter().map(|m| morceaux[*m].masse).sum(), morceaux: lot, jeu });
    }
    l
}

/// Une partie qui ne touche ni le reste ni une face de la piece tomberait.
fn tient(morceaux: &[Morceau], touches: &std::collections::BTreeMap<(usize, usize), Vec<(usize, usize)>>) -> Result<(), String> {
    // Ce qui coulisse ne tient rien, et se guide seul.
    let libre = |k: usize| morceaux[k].corps.forme == Forme::Coulisse;
    let mut groupe: Vec<usize> = (0..morceaux.len()).collect();
    for (a, b) in touches.keys().filter(|t| !libre(t.0) && !libre(t.1)) {
        let (x, y) = (groupe[*a], groupe[*b]);
        if x != y {
            groupe.iter_mut().filter(|g| **g == x).for_each(|g| *g = y);
        }
    }
    let fixes: Vec<usize> = (0..morceaux.len()).filter(|k| !libre(*k)).collect();
    if fixes.iter().all(|k| groupe[*k] == groupe[fixes[0]]) {
        return Ok(());
    }
    for (n, m) in fixes.iter().map(|k| (*k, &morceaux[*k])) {
        let bord = morceaux.iter().zip(&groupe).filter(|x| *x.1 == groupe[n]).any(|x| x.0.au_bord.iter().any(|a| *a > 0.0));
        if !bord {
            return Err(format!("Une partie de la pièce ({}) ne tient à rien.", m.corps.m().nom));
        }
    }
    Ok(())
}

/// Des cases groupees par cubes de `k` de cote : leur milieu et leur nombre.
fn grouper(cases: &[u16], k: usize) -> Vec<(V3, f64)> {
    let mut g: std::collections::BTreeMap<[usize; 3], (V3, f64)> = Default::default();
    for c in cases {
        let e = g.entry(place(*c as usize).map(|x| x / k)).or_insert(([0.0; 3], 0.0));
        e.0 = plus(e.0, milieu(*c as usize));
        e.1 += 1.0;
    }
    g.into_values().map(|(p, n)| (fois(p, 1.0 / n), n)).collect()
}

/// La matrice des conductances entre les prises d'un morceau, a 20 degres : chaque case est un noeud, une prise est tenue
/// a un volt et les autres a zero, et le courant qui en sort se lit.
fn laplace(m: &Morceau, prises: &[Vec<(usize, usize)>]) -> Vec<f64> {
    laplace_vu(m, prises, &mut |_| ())
}
/// Le chemin d'un ampere qui entre par la premiere de deux prises et sort par la seconde : ce qui passe dans chaque case (A).
pub fn filets(a: &Analyse, morceau: usize) -> Vec<V3> {
    let m = &a.morceaux[morceau];
    let l: Vec<Vec<(usize, usize)>> = m.prises.iter().map(|p| {
        let contre = |i: usize, f: usize| match a.prises[*p].ou {
            Ou::Face(g) => g as usize == f && voisine(i, f).is_none(),
            Ou::Contre(b) => voisine(i, f).is_some_and(|j| a.cases[j] == b + 1),
            Ou::Dedans => false,
        };
        m.cases.iter().flat_map(|c| (0..6).map(move |f| (*c as usize, f))).filter(|x| contre(x.0, x.1)).map(|x| (x.0, x.1 / 2)).collect()
    }).collect();
    let g = m.corps.section() * m.part * cube() / m.corps.m().resistivite;
    let mut v = Vec::new();
    let y = laplace_vu(m, &l, &mut |x| v = x.to_vec());
    let place_de: std::collections::BTreeMap<u16, usize> = m.cases.iter().enumerate().map(|(k, c)| (*c, k)).collect();
    m.cases.iter().enumerate().map(|(k, c)| {
        std::array::from_fn(|axe| {
            // Ce qui entre d'un cote et sort de l'autre, en moyenne.
            let vers = |f: usize| voisine(*c as usize, f).and_then(|j| place_de.get(&(j as u16))).map_or(0.0, |j| g * (v[k] - v[*j]));
            0.5 * (vers(2 * axe) - vers(2 * axe + 1)) / y[0].max(1e-30)
        })
    }).collect()
}
fn laplace_vu(m: &Morceau, prises: &[Vec<(usize, usize)>], vu: &mut dyn FnMut(&[f64])) -> Vec<f64> {
    let p = prises.len();
    let mut y = vec![0.0; p * p];
    if p < 2 {
        return y;
    }
    let mut place_de = vec![RIEN; CASES];
    for (k, c) in m.cases.iter().enumerate() {
        place_de[*c as usize] = k as u16;
    }
    let n = m.cases.len();
    let g = m.corps.section() * m.part * cube() / m.corps.m().resistivite;
    let voisins: Vec<[u16; 6]> = m.cases.iter().map(|c| std::array::from_fn(|f| voisine(*c as usize, f).map_or(RIEN, |j| place_de[j]))).collect();
    // Une prise touche le milieu d'une case par une demi-case, ou par la moitie d'une couche mince prise de face.
    let entre = |axe: usize| m.montre(axe) / (m.demi(axe) * m.corps.m().resistivite);
    let bords: Vec<Vec<(usize, f64)>> = prises.iter().map(|l| l.iter().map(|(c, axe)| (place_de[*c] as usize, entre(*axe))).collect()).collect();
    let mut diag = vec![0.0; n];
    for (k, v) in voisins.iter().enumerate() {
        diag[k] = v.iter().filter(|j| **j != RIEN).count() as f64 * g;
    }
    for (c, gb) in bords.iter().flatten() {
        diag[*c] += gb;
    }
    let produit = |x: &[f64], r: &mut [f64]| {
        for k in 0..n {
            let mut s = diag[k] * x[k];
            for j in voisins[k] {
                if j != RIEN {
                    s -= g * x[j as usize];
                }
            }
            r[k] = s;
        }
    };
    for a in 0..p - 1 {
        // Gradient conjugue.
        let mut b = vec![0.0; n];
        for (c, gb) in &bords[a] {
            b[*c] += gb;
        }
        let mut x = vec![0.0; n];
        let mut r = b;
        let mut z: Vec<f64> = r.iter().zip(&diag).map(|(r, d)| r / d).collect();
        let mut d = z.clone();
        let mut rz: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
        let (fin, mut q) = (rz * 1e-20, vec![0.0; n]);
        for _ in 0..4 * n + 50 {
            if rz <= fin {
                break;
            }
            produit(&d, &mut q);
            let pas = rz / d.iter().zip(&q).map(|(a, b)| a * b).sum::<f64>();
            for k in 0..n {
                x[k] += pas * d[k];
                r[k] -= pas * q[k];
                z[k] = r[k] / diag[k];
            }
            let neuf: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
            let beta = neuf / rz;
            rz = neuf;
            for k in 0..n {
                d[k] = z[k] + beta * d[k];
            }
        }
        vu(&x);
        for c in 0..p {
            // Le courant qui entre par la prise c.
            y[c * p + a] = bords[c].iter().map(|(k, gb)| gb * (if c == a { 1.0 } else { 0.0 } - x[*k])).sum();
        }
    }
    // Symetrique, et chaque ligne fait zero : la derniere colonne s'en deduit.
    for i in 0..p {
        for j in 0..i.min(p - 1) {
            if i < p - 1 {
                let v = 0.5 * (y[i * p + j] + y[j * p + i]);
                (y[i * p + j], y[j * p + i]) = (v, v);
            }
        }
    }
    for i in 0..p - 1 {
        let s: f64 = (0..p - 1).map(|j| y[i * p + j]).sum();
        (y[i * p + p - 1], y[(p - 1) * p + i]) = (-s, -s);
    }
    y[p * p - 1] = -(0..p - 1).map(|j| y[(p - 1) * p + j]).sum::<f64>();
    y
}

/// Le facteur demagnetisant d'un ellipsoide le long de son axe ; `p` : sa longueur sur sa largeur.
pub fn demagnetisant(p: f64) -> f64 {
    if (p - 1.0).abs() < 1e-3 {
        1.0 / 3.0
    } else if p > 1.0 {
        let q = (p * p - 1.0).sqrt();
        (p / q * (p + q).ln() - 1.0) / (p * p - 1.0)
    } else {
        let q = (1.0 - p * p).sqrt();
        (1.0 - p / q * p.acos()) / (1.0 - p * p)
    }
}

/// La formule de Neumann : l'inductance mutuelle de deux suites de bouts de courant (H).
pub fn mutuelle(a: &[Bout], b: &[Bout], meme: bool) -> f64 {
    let mut s = 0.0;
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let d = moins(x.ou, y.ou);
            // Dans une meme case, la distance moyenne d'un cube a lui-meme.
            s += scalaire(x.dl, y.dl) * if meme && i == j { 1.8823 / x.cote } else { 1.0 / (scalaire(d, d) + 0.03 * x.cote * y.cote).sqrt() };
        }
    }
    MU0 / (4.0 * std::f64::consts::PI) * s
}

/// Le champ de ces bouts de courant en un point, pour un ampere (T).
pub fn champ(bouts: &[Bout], p: V3) -> V3 {
    let mut b = [0.0; 3];
    for x in bouts {
        let r = moins(p, x.ou);
        let d2 = scalaire(r, r) + 0.1 * x.cote * x.cote;
        b = plus(b, fois(vectoriel(x.dl, r), 1.0 / (d2 * d2.sqrt())));
    }
    fois(b, MU0 / (4.0 * std::f64::consts::PI))
}

/// Les bouts d'un bobinage : les conducteurs qu'il touche dans la piece, sauf son noyau, de fer ou d'aimant (le fil est verni) ;
/// a defaut, les faces de la piece.
fn bouts_du_fil(_n: usize, m: &Morceau, prises: &[Prise], morceaux: &[Morceau]) -> Vec<usize> {
    let dedans: Vec<usize> = m.prises.iter().copied().filter(|p| matches!(prises[*p].ou, Ou::Contre(x) if morceaux[x as usize].corps.m().mu < 1.5 && morceaux[x as usize].corps.forme != Forme::Aimant)).collect();
    if dedans.len() >= 2 {
        return dedans;
    }
    m.prises.iter().copied().filter(|p| dedans.contains(p) || matches!(prises[*p].ou, Ou::Face(_))).collect()
}

fn bobiner(n: usize, m: &Morceau, bouts_du_fil: &[usize], prises: &[Prise], plan: &Plan) -> Result<Bobine, String> {
    let k = m.corps.axe as usize / 2;
    let (u, v) = ((k + 1) % 3, (k + 2) % 3);
    let nb = m.cases.len() as f64;
    let centre = fois(m.cases.iter().fold([0.0; 3], |a, c| plus(a, milieu(*c as usize))), 1.0 / nb);
    let axe_v = fois(axe(k), if m.corps.axe % 2 == 0 { 1.0 } else { -1.0 });
    let spires = m.corps.spires();
    let (mut tours, mut octants, mut rmoy) = (0.0, 0u8, 0.0);
    let mut groupes: std::collections::BTreeMap<[usize; 3], (V3, V3, f64)> = Default::default();
    let gros = if m.cases.len() > 700 { 2 } else { 1 };
    for c in &m.cases {
        let p = milieu(*c as usize);
        let r = moins(p, centre);
        let (x, y) = (r[u], r[v]);
        let d = (x * x + y * y).sqrt();
        if d < 0.3 * cube() {
            continue;
        }
        octants |= 1 << ((x > 0.0) as u8 + 2 * (y > 0.0) as u8 + 4 * (x.abs() > y.abs()) as u8);
        tours += spires * cube().powi(3) / (std::f64::consts::TAU * d);
        rmoy += d / nb;
        let mut radial = [0.0; 3];
        (radial[u], radial[v]) = (x / d, y / d);
        let e = groupes.entry(place(*c as usize).map(|x| x / gros)).or_insert(([0.0; 3], [0.0; 3], 0.0));
        e.0 = plus(e.0, p);
        e.1 = plus(e.1, fois(vectoriel(axe_v, radial), spires * cube().powi(3)));
        e.2 += 1.0;
    }
    let nom = m.corps.m().nom;
    if octants != 255 {
        return Err(format!("Bobinage ({nom}) : il ne fait pas le tour de son axe, il ne donne rien."));
    }
    let [p, q] = bouts_du_fil[..] else {
        return Err(format!("Bobinage ({nom}) : il touche {} conducteur(s), il lui en faut exactement deux, un par bout du fil.", bouts_du_fil.len()));
    };
    let ordre = |a: usize| {
        let x = prises[a].milieu;
        [(scalaire(x, axe_v) * 1e6).round(), (x[u] * 1e6).round(), (x[v] * 1e6).round()]
    };
    let prises = if ordre(p) <= ordre(q) { [p, q] } else { [q, p] };
    let bouts: Vec<Bout> = groupes.into_values().map(|(p, dl, n)| Bout { ou: fois(p, 1.0 / n), dl, cote: cube() * n.cbrt() }).collect();
    let inductance = mutuelle(&bouts, &bouts, true);
    // Le noyau : le fer au milieu des spires.
    let (mut fer, mut bas, mut haut, mut mu, mut saturation, mut dans) = (0.0, f64::MAX, f64::MIN, 1.0, 0.0, 0.0);
    let (cb, ch) = m.cases.iter().map(|c| milieu(*c as usize)[k]).fold((f64::MAX, f64::MIN), |a, z| (a.0.min(z), a.1.max(z)));
    for i in 0..CASES {
        let p = milieu(i);
        let r = moins(p, centre);
        if (r[u].powi(2) + r[v].powi(2)).sqrt() > rmoy {
            continue;
        }
        if let Some(c) = plan.corps_de(i).filter(|c| c.m().mu > 1.5) {
            fer += c.volume();
            (bas, haut) = (bas.min(p[k]), haut.max(p[k]));
            if p[k] >= cb && p[k] <= ch {
                dans += c.volume();
            }
            (mu, saturation) = (c.m().mu, c.m().saturation);
        }
    }
    let mut noyau = 1.0;
    if fer > 0.0 && dans > 0.0 {
        let longueur = haut - bas + cube();
        let aire = fer * cube().powi(3) / longueur;
        let p = longueur / (4.0 * aire / std::f64::consts::PI).sqrt();
        let apparente = mu / (1.0 + demagnetisant(p) * (mu - 1.0));
        noyau = 1.0 + (aire / (std::f64::consts::PI * rmoy * rmoy)).min(1.0) * (apparente - 1.0) * (dans * cube().powi(3) / aire / (ch - cb + cube())).min(1.0);
    }
    let au_centre = norme(champ(&bouts, centre));
    let section = std::f64::consts::FRAC_PI_4 * (m.corps.mesure.max(1) as f64 * 1e-6).powi(2);
    Ok(Bobine { morceau: n, axe: axe_v, centre, tours, longueur: spires * nb * cube().powi(3), section, bouts, inductance, noyau, champ: au_centre * noyau, saturation, prises })
}

/// Les bouts de surface a l'air : la vraie pente se lit dans les cases d'alentour, pas dans l'escalier qu'elles font.
fn surfaces(plan: &Plan, cases: &[u16], libre: &[bool]) -> Vec<Surface> {
    let mut g: std::collections::BTreeMap<([usize; 3], [bool; 3], u8), (V3, V3, f64)> = Default::default();
    let mut autour: Vec<V3> = Vec::new();
    for i in 0..CASES {
        if cases[i] == 0 || plan.corps_de(i).is_none_or(|c| c.forme == Forme::Fil) {
            continue;
        }
        let montre: Vec<usize> = (0..6).filter(|f| voisine(i, *f).is_none_or(|j| cases[j] == 0 && libre[j])).collect();
        if montre.is_empty() {
            continue;
        }
        let p = place(i);
        autour.clear();
        for d in 0..125i32 {
            let q = [p[0] as i32 + d % 5 - 2, p[1] as i32 + d / 25 - 2, p[2] as i32 + d / 5 % 5 - 2];
            if q.iter().all(|x| (0..N as i32).contains(x)) && cases[rang(q.map(|x| x as usize))] != 0 {
                autour.push(q.map(|x| x as f64));
            }
        }
        let n = normale(&autour);
        for f in montre {
            let e = FACES[f].map(|x| x as f64);
            let c = scalaire(e, n);
            // Une face que la pente ne regarde pas garde sa propre normale, pour ce qu'elle depasse.
            let (dir, aire) = if c.abs() < 0.2 { (e, 0.0) } else { (fois(n, c.signum()), cube() * cube() * c.abs()) };
            if aire <= 0.0 {
                continue;
            }
            let ou = plus(milieu(i), fois(e, cube() / 2.0));
            let gros = (0..3).max_by(|a, b| dir[*a].abs().total_cmp(&dir[*b].abs())).unwrap() as u8;
            let e = g.entry((p.map(|x| x / 4), dir.map(|x| x > 0.05), gros)).or_insert(([0.0; 3], [0.0; 3], 0.0));
            e.0 = plus(e.0, fois(ou, aire));
            e.1 = plus(e.1, fois(dir, aire));
            e.2 += aire;
        }
    }
    g.into_values().filter(|x| norme(x.1) > 1e-6 * pave() * pave()).map(|(p, a, s)| Surface { ou: fois(p, 1.0 / s), aire: a }).collect()
}
