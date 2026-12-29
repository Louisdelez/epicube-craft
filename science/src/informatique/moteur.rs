//! Des puces reliees, qui vivent. Le temps saute d'un battement d'horloge au suivant ; a chaque battement, seules les operations dont une
//! entree a change se refont, dans l'ordre ou le signal les traverse. Un registre prend ce qu'il voit au moment ou son horloge monte : si
//! le signal n'est pas encore arrive, il prend n'importe quoi. Une machine qui attend en rond ne coute rien : le moteur reconnait la
//! ronde, et saute par-dessus les tours.
use super::procede::{Bilan, Procede, OHMS, PREPARE, REPOND};
use super::puce::*;
use std::collections::HashMap;
use std::sync::Arc;

mod vite;

/// Une puce et ce que sa gravure lui donne.
#[derive(Debug)]
pub struct Dessin {
    pub puce: Puce,
    pub procede: Procede,
    pub bilan: Bilan,
}
impl Dessin {
    pub fn neuf(puce: Puce, procede: Procede) -> Dessin {
        let bilan = super::procede::bilan(&puce, &procede);
        Dessin { puce, procede, bilan }
    }
}

/// Un fil du dehors, et toutes les broches qu'il touche : (puce, numero). `dehors` : autre chose qu'une puce y touche aussi.
#[derive(Clone, Debug, Default)]
pub struct Ligne {
    pub broches: Vec<(usize, u16)>,
    pub dehors: bool,
}

/// Ce qu'un fil du dehors charge : le bout de piste et l'entree d'en face (F).
pub const PISTE: f64 = 1.5e-11;
/// Le temps qu'une memoire a grilles flottantes met a piquer ses electrons (ps).
const PIQUE: u64 = 5_000_000_000;
/// Le temps que l'alimentation met a se poser, vu par `eveil` (ps).
const EVEIL: u64 = 1_000_000_000;

/// Quelques bits d'un fil : lire une tranche ne coute qu'un decalage, ce n'est que du cablage. Le fil zero vaut toujours zero.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Bout {
    n: Net,
    d: u8,
    l: u8,
    /// Le masque de ses `l` bits.
    m: u64,
}
const NUL: Bout = Bout { n: 0, d: 0, l: 1, m: 1 };
impl Bout {
    fn neuf(n: Net, d: u8, l: u8) -> Bout {
        Bout { n, d, l, m: masque_de(l) }
    }
    #[inline(always)]
    fn lit(&self, v: &[u64]) -> u64 {
        v[self.n as usize] >> (self.d & 63) & self.m
    }
}

#[derive(Clone, Copy, Debug)]
struct Pas {
    a: Bout,
    b: Bout,
    c: Bout,
    s: Net,
    /// Selon l'operation : un decalage, une table, une memoire ; pour un bus, sa premiere source.
    k: u32,
    q: Quoi,
    ls: u8,
    puce: u16,
    /// Un bus : combien de sources parlent fort, et combien en tout.
    fortes: u16,
    toutes: u16,
    /// Son rang parmi les operations de sa puce.
    rang: u32,
    /// Les blocs a refaire quand il change.
    vers: u64,
}
const VIDE: Pas = Pas { a: NUL, b: NUL, c: NUL, s: RIEN, k: 0, q: Quoi::Non, ls: 1, puce: u16::MAX, fortes: 0, toutes: 0, rang: 0, vers: 0 };

/// Celui qui parle sur un fil : sa valeur, le bit qui ouvre le passage, sa puce qui marche ou non, son decalage et les bits qu'il pousse.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Source {
    val: Bout,
    si: Bout,
    marche: Net,
    dec: i8,
    m: u64,
    /// Une memoire que l'on ne lit que si elle parle (son rang, plus un) : `val` est alors l'adresse.
    case: u32,
}
impl Source {
    #[inline(always)]
    fn parle(&self, v: &[u64]) -> bool {
        v[self.marche as usize] & self.si.lit(v) & 1 != 0
    }
    #[inline(always)]
    fn lit(&self, v: &[u64], cases: &[Case]) -> u64 {
        let mut x = self.val.lit(v);
        if self.case != 0 {
            x = cases[self.case as usize - 1].lire(x);
        }
        (if self.dec >= 0 { x << self.dec } else { x >> -self.dec }) & self.m
    }
}

#[derive(Clone, Copy, Debug)]
struct Bascule {
    q: Net,
    d: Bout,
    /// Un, si rien ne la retient.
    si: Bout,
    puce: u16,
}

#[derive(Clone, Debug)]
struct Case {
    genre: Genre,
    puce: u16,
    largeur: u8,
    contenu: Vec<u64>,
    /// Les blocs qui la lisent, dans l'une et l'autre version.
    vers: [u64; 2],
    /// Ce qui est en train de se piquer : l'adresse, la valeur, et quand ce sera fait.
    pique: Option<(u32, u64, u64)>,
    /// Change a chaque ecriture, pour qui la regarde.
    version: u64,
}

#[derive(Clone, Default, Debug)]
struct Groupe {
    bascules: Vec<Bascule>,
    /// (memoire, adresse, valeur, si)
    ecrits: Vec<(u32, Bout, Bout, Bout)>,
}

/// Des pas ranges dans l'ordre ou le signal les traverse, par blocs de `bloc` : on refait un bloc entier des qu'un fil qu'il lit a change.
#[derive(Default)]
struct Suite {
    pas: Vec<Pas>,
    sources: Vec<Source>,
    tables: Vec<Vec<Bout>>,
    bloc: usize,
    /// Les blocs qui menent a une horloge : ils viennent d'abord. Et ceux qui sont a refaire.
    cone: u64,
    sale: u64,
    /// Pour chaque fil, les blocs qui le lisent.
    vers: Vec<u64>,
}
impl Suite {
    fn blocs(&self) -> u64 {
        let n = self.pas.len().div_ceil(self.bloc.max(1));
        if n >= 64 { u64::MAX } else { (1 << n) - 1 }
    }
}

#[derive(Clone, Copy, Debug)]
struct Bat {
    net: Net,
    puce: u16,
    voulu: f64,
    demi: u64,
    prochain: u64,
}

/// Ce que l'on voit d'une ligne depuis dehors, depuis la derniere lecture.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Vu {
    /// Le temps passe en haut, en bas (s) ; le reste, personne n'y parlait.
    pub haut: f64,
    pub bas: f64,
    /// Combien de fois elle a change.
    pub fronts: u64,
    /// Le premier et le dernier de ces changements (s).
    pub entre: (f64, f64),
    /// Ou elle en est : Some(true) en haut, None si personne ne parle.
    pub etat: Option<bool>,
    /// La resistance de celui qui parle (ohms).
    pub ohms: f64,
}
#[derive(Clone, Copy, Default, Debug)]
struct Sonde {
    /// 0 bas, 1 haut, 2 personne.
    etat: u8,
    depuis: u64,
    haut: u64,
    bas: u64,
    fronts: u64,
    premier: u64,
    dernier: u64,
    ohms: f64,
}

/// Ou en est une puce.
#[derive(Clone, Debug)]
pub struct Marche {
    pub volts: f64,
    pub kelvins: f64,
    pub va: bool,
    /// Le retard d'un inverseur (s).
    pub porte: f64,
    /// Ce que ses fils ont change depuis la derniere lecture, compte en portes ; et en broches.
    agite: f64,
    pistes: f64,
}

/// Ce qu'une puce garde quand on la demonte : ses registres, ses memoires.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Souvenir {
    pub registres: Vec<u64>,
    pub memoires: Vec<Vec<u64>>,
}

struct Tortue {
    h: u64,
    v: Vec<u64>,
    tours: u64,
    alea: u64,
    agite: Vec<(f64, f64)>,
    sondes: Vec<Sonde>,
}

pub struct Moteur {
    pub dessins: Vec<Arc<Dessin>>,
    pub marche: Vec<Marche>,
    /// L'heure (ps).
    pub t: u64,
    /// Vrai si l'horloge laisse le temps a tout signal d'arriver.
    pub sur: bool,
    /// Le plus long chemin de toutes les puces ensemble (ps).
    pub pire: u64,
    /// Combien de pas ont ete refaits, et combien de battements ont ete sautes.
    pub pas_faits: u64,
    pub sautes: u64,
    /// Suivre chaque signal a chaque battement, meme quand rien ne presse.
    pub detaille: bool,
    /// Combien de fois un registre a pris un signal pas encore arrive.
    pub rates: u64,
    v: Vec<u64>,
    avant: Vec<u64>,
    arrive: Vec<u64>,
    /// Tout ce que les puces savent faire ; et ce que font celles qui marchent : la version detaillee, puis la condensee.
    tous: Vec<Pas>,
    lent: Suite,
    vite: Suite,
    choix: Vec<Vec<u8>>,
    /// La version condensee n'est pas encore faite.
    a_condenser: bool,
    retards: Vec<u64>,
    charges: Vec<f32>,
    sondes: Vec<Sonde>,
    /// Pour chaque ligne du dehors : ce qu'on y pousse, le bit qui dit qu'on pousse, et sa sonde.
    dehors: Vec<Option<(Net, Net, usize)>>,
    horloge_de: Vec<u32>,
    groupes: Vec<Groupe>,
    monte: Vec<u32>,
    pris: Vec<(Net, u64)>,
    ecris: Vec<(u32, u32, u64)>,
    cases: Vec<Case>,
    bats: Vec<Bat>,
    /// Quand chaque eveil retombe : le fil, la puce, l'heure.
    eveils: Vec<(Net, u16, u64)>,
    /// Le rang du premier fil de chaque puce, et celui de sa premiere memoire.
    base: Vec<Net>,
    base_case: Vec<usize>,
    /// Ou se lit chaque fil de chaque puce.
    bouts: Vec<Bout>,
    /// Le fil qui dit qu'une puce marche.
    en_marche: Vec<Net>,
    h: u64,
    alea: u64,
    tours: u64,
    tortue: Option<Tortue>,
    puissance: u64,
}

fn melange(a: u64, b: u64) -> u64 {
    let x = (a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    (x ^ x >> 32).wrapping_mul(0xD6E8_FEB8_6659_FD93)
}
fn hasard(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    s.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

impl Moteur {
    pub fn neuf(dessins: Vec<Arc<Dessin>>, lignes: &[Ligne], graine: u64) -> Moteur {
        // Un fil toujours a zero, un toujours a un ; les fils de toutes les puces, bout a bout ; puis un fil par puce, qui dit si elle marche.
        let mut base = Vec::new();
        let mut largeurs: Vec<u8> = vec![1, 1];
        let un = Bout::neuf(1, 0, 1);
        for d in &dessins {
            base.push(largeurs.len() as Net);
            largeurs.extend(&d.puce.largeurs);
        }
        let net = |l: u8, largeurs: &mut Vec<u8>| {
            largeurs.push(l);
            largeurs.len() as Net - 1
        };
        let en_marche: Vec<Net> = dessins.iter().map(|_| net(1, &mut largeurs)).collect();
        let dehors_nets: Vec<Option<(Net, Net)>> = lignes.iter().map(|l| l.dehors.then(|| (net(1, &mut largeurs), net(1, &mut largeurs)))).collect();
        let sur_broche: HashMap<(usize, u16), usize> = lignes.iter().enumerate().flat_map(|(k, l)| l.broches.iter().map(move |b| (*b, k))).collect();
        // Ce qui parle sur chaque ligne : la puce, le port, la sortie, le bit.
        let mut parlent: Vec<Vec<(usize, usize, usize, u8)>> = vec![Vec::new(); lignes.len()];
        for (c, d) in dessins.iter().enumerate() {
            for (p, q) in d.puce.ports.iter().enumerate() {
                for (k, b) in q.broches.iter().enumerate() {
                    if let Some(l) = sur_broche.get(&(c, *b)) {
                        parlent[*l].extend((0..q.sorties.len()).map(|s| (c, p, s, k as u8)));
                    }
                }
            }
        }
        // Ou se lit chaque fil : deux ports sur les memes lignes voient la meme chose, et une tranche n'est qu'un bout d'un autre fil.
        let mut bouts: Vec<Bout> = largeurs.iter().enumerate().map(|(n, l)| Bout::neuf(n as Net, 0, *l)).collect();
        let mut faits: HashMap<Vec<Option<usize>>, Net> = HashMap::new();
        let mut entrees = Vec::new();
        for (c, d) in dessins.iter().enumerate() {
            for q in d.puce.ports.iter().filter(|q| q.entree != RIEN) {
                let n = base[c] + q.entree;
                let cle: Vec<Option<usize>> = q.broches.iter().map(|b| sur_broche.get(&(c, *b)).copied()).collect();
                if cle.iter().all(|x| x.is_some()) {
                    if let Some(vrai) = faits.get(&cle) {
                        bouts[n as usize].n = *vrai;
                        continue;
                    }
                    faits.insert(cle.clone(), n);
                }
                entrees.push((n, q.largeur, cle));
            }
        }
        for (c, d) in dessins.iter().enumerate() {
            let tranches: HashMap<Net, &Op> = d.puce.ops.iter().filter(|o| o.q == Quoi::Tranche).map(|o| (o.s, o)).collect();
            for (s, _) in &tranches {
                let (mut n, mut k, mut tours) = (*s, 0, 0);
                while let Some(o) = tranches.get(&n).filter(|_| tours < 99) {
                    (n, k, tours) = (o.a, k + o.k, tours + 1);
                }
                let b = bouts[(base[c] + n) as usize];
                bouts[(base[c] + s) as usize] = Bout::neuf(b.n, b.d + k as u8, d.puce.largeur(*s));
            }
        }
        let bout = |c: usize, n: Net| if n == RIEN { NUL } else { bouts[(base[c] + n) as usize] };
        let mut sources: Vec<Source> = Vec::new();
        let mut pas: Vec<Pas> = Vec::new();
        let source = |c: usize, p: usize, s: usize, dec: i8, m: u64| {
            let (val, si) = dessins[c].puce.ports[p].sorties[s];
            Source { val: bout(c, val), si: if si == RIEN { un } else { bout(c, si) }, marche: en_marche[c], dec, m, case: 0 }
        };
        for (n, large, cle) in entrees {
            let k0 = sources.len();
            let mut l: Vec<((usize, usize, usize, i8), u64)> = Vec::new();
            for (k, x) in cle.iter().enumerate() {
                for (c2, p, s, j) in x.iter().flat_map(|x| &parlent[*x]) {
                    let id = (*c2, *p, *s, k as i8 - *j as i8);
                    match l.iter_mut().find(|x| x.0 == id) {
                        Some(x) => x.1 |= 1 << k,
                        None => l.push((id, 1 << k)),
                    }
                }
            }
            sources.extend(l.into_iter().map(|((c, p, s, dec), m)| source(c, p, s, dec, m)));
            let fortes = (sources.len() - k0) as u16;
            for (k, x) in cle.iter().enumerate() {
                if let Some((val, si)) = x.and_then(|x| dehors_nets[x]) {
                    sources.push(Source { val: Bout { n: val, ..un }, si: Bout { n: si, ..un }, marche: 1, dec: k as i8, m: 1 << k, case: 0 });
                }
            }
            pas.push(Pas { s: n, k: k0 as u32, q: Quoi::Bus, ls: large, fortes, toutes: (sources.len() - k0) as u16, ..VIDE });
        }
        let mut sondes = Vec::new();
        let mut dehors = Vec::new();
        for k in 0..lignes.len() {
            let Some((val, si)) = dehors_nets[k] else {
                dehors.push(None);
                continue;
            };
            let k0 = sources.len();
            let mut ohms = 1e12f64;
            for (c, p, s, j) in &parlent[k] {
                sources.push(source(*c, *p, *s, -(*j as i8), 1));
                ohms = ohms.min(dessins[*c].puce.ports[*p].ohms.unwrap_or(OHMS));
            }
            let n = (sources.len() - k0) as u16;
            pas.push(Pas { k: k0 as u32, q: Quoi::Sonde, fortes: n, toutes: n, rang: sondes.len() as u32, ..VIDE });
            dehors.push(Some((val, si, sondes.len())));
            sondes.push(Sonde { etat: 2, ohms, ..Default::default() });
        }
        // Les memoires, les registres et les operations de chacune.
        let mut tables: Vec<Vec<Bout>> = Vec::new();
        let (mut cases, mut base_case) = (Vec::new(), Vec::new());
        let mut groupes: Vec<Groupe> = Vec::new();
        let mut horloge_de = vec![RIEN; largeurs.len()];
        let mut v = vec![0u64; largeurs.len()];
        v[1] = 1;
        let mut bats = Vec::new();
        let mut eveils = Vec::new();
        for (c, d) in dessins.iter().enumerate() {
            let p = &d.puce;
            base_case.push(cases.len());
            for (n, x) in &p.fixes {
                v[(base[c] + *n) as usize] = *x;
            }
            // Une horloge est un fil a elle : la tranche qui la donne reste une operation.
            let horloges: Vec<Net> = p.registres.iter().map(|r| r.horloge).chain(p.memoires.iter().filter(|m| m.horloge != RIEN).map(|m| m.horloge)).collect();
            let horloge = |n: Net| if p.ops.iter().any(|o| o.s == n && o.q == Quoi::Tranche) { base[c] + n } else { bout(c, n).n };
            for r in &p.registres {
                let k = groupe(&mut horloge_de, &mut groupes, horloge(r.horloge));
                groupes[k].bascules.push(Bascule { q: base[c] + r.q, d: bout(c, r.d), si: if r.si == RIEN { un } else { bout(c, r.si) }, puce: c as u16 });
            }
            let case0 = cases.len() as u32;
            for m in &p.memoires {
                let mut contenu = m.contenu.clone();
                contenu.resize(m.mots as usize, 0);
                for [a, x, si] in &m.ecrit {
                    let k = groupe(&mut horloge_de, &mut groupes, horloge(m.horloge));
                    groupes[k].ecrits.push((cases.len() as u32, bout(c, *a), bout(c, *x), if *si == RIEN { un } else { bout(c, *si) }));
                }
                cases.push(Case { genre: m.genre, puce: c as u16, largeur: m.largeur, contenu, vers: [0; 2], pique: None, version: 0 });
            }
            let table0 = tables.len() as u32;
            // Une voie absente lit l'autre valeur, que l'operation porte en `b` : elle se note par le fil RIEN.
            tables.extend(p.tables.iter().map(|t| t.iter().map(|n| if *n == RIEN { Bout::neuf(RIEN, 0, 1) } else { bout(c, *n) }).collect::<Vec<_>>()));
            for (rang, o) in p.ops.iter().enumerate() {
                if o.q == Quoi::Tranche && !horloges.contains(&o.s) {
                    continue;
                }
                let k = match o.q {
                    Quoi::Lit => o.k + case0,
                    Quoi::Selon => o.k + table0,
                    _ => o.k,
                };
                pas.push(Pas { a: bout(c, o.a), b: bout(c, o.b), c: bout(c, o.c), s: base[c] + o.s, k, q: o.q, ls: p.largeur(o.s), puce: c as u16, rang: rang as u32, ..VIDE });
            }
            bats.extend(p.oscillateurs.iter().map(|(n, f)| Bat { net: base[c] + n, puce: c as u16, voulu: *f, demi: 1, prochain: u64::MAX }));
            eveils.extend(p.eveils.iter().map(|n| (base[c] + n, c as u16, u64::MAX)));
        }
        let mut m = Moteur {
            marche: dessins.iter().map(|_| Marche { volts: 0.0, kelvins: 293.0, va: false, porte: f64::INFINITY, agite: 0.0, pistes: 0.0 }).collect(),
            t: 0, sur: true, pire: 0, pas_faits: 0, sautes: 0, rates: 0, detaille: false,
            avant: v.clone(), arrive: vec![0; v.len()], v,
            tous: pas, lent: Suite { sources, tables, ..Default::default() }, vite: Suite::default(), choix: Vec::new(), a_condenser: true,
            retards: Vec::new(), charges: Vec::new(), sondes, dehors, horloge_de, groupes,
            monte: Vec::new(), pris: Vec::new(), ecris: Vec::new(), cases, bats, eveils, base, base_case, bouts, en_marche,
            h: 0, alea: graine | 1, tours: 0, tortue: None, puissance: 1, dessins,
        };
        m.ranger();
        (0..m.dessins.len()).for_each(|c| m.oublier(c));
        m
    }

    // ---- Le courant ----

    /// La tension et la temperature d'une puce. Sans tension, elle oublie tout ce qui n'est pas grave ou pique.
    pub fn alimenter(&mut self, c: usize, volts: f64, kelvins: f64) {
        let pr = self.dessins[c].procede;
        let m = &self.marche[c];
        if (m.volts - volts).abs() < 0.01 * volts.abs().max(0.1) && (m.kelvins - kelvins).abs() < 1.0 {
            return;
        }
        let porte = if kelvins > Procede::CHAUD { f64::INFINITY } else { pr.porte(volts, kelvins) };
        let (va, avait) = (porte.is_finite(), m.va);
        let garde = volts > pr.seuil() && kelvins <= Procede::CHAUD;
        self.marche[c] = Marche { volts, kelvins, va, porte, ..self.marche[c].clone() };
        self.tortue = None;
        self.puissance = 1;
        if va != avait {
            self.allumer(c, va);
        }
        // Une memoire vive tient encore un peu en dessous de la tension ou la puce s'arrete ; plus bas, elle perd tout.
        if !garde {
            self.oublier(c);
        }
        self.chronometrer();
    }
    fn oublier(&mut self, c: usize) {
        let mut r = self.alea;
        for g in &self.groupes {
            for b in g.bascules.iter().filter(|b| b.puce as usize == c) {
                self.v[b.q as usize] = hasard(&mut r) & masque_de(self.dessins[c].puce.largeur(b.q - self.base[c]));
            }
        }
        for m in self.cases.iter_mut().filter(|m| m.puce as usize == c) {
            m.pique = None;
            if matches!(m.genre, Genre::Vive | Genre::Ecran { .. }) {
                let l = masque_de(m.largeur);
                m.contenu.iter_mut().for_each(|x| *x = hasard(&mut r) & l);
                m.version += 1;
            }
        }
        self.alea = r;
    }
    fn allumer(&mut self, c: usize, va: bool) {
        for b in self.bats.iter_mut().filter(|b| b.puce as usize == c) {
            b.prochain = if va { self.t + 1000 } else { u64::MAX };
        }
        for e in 0..self.eveils.len() {
            if self.eveils[e].1 as usize == c {
                self.eveils[e].2 = if va { self.t + EVEIL } else { u64::MAX };
                self.v[self.eveils[e].0 as usize] = va as u64;
            }
        }
        self.v[self.en_marche[c] as usize] = va as u64;
        self.ranger();
        self.vague::<true>();
        self.monte.clear();
    }
    /// Refait les retards, d'apres la tension et la chaleur de chaque puce, et cherche le plus long chemin.
    fn chronometrer(&mut self) {
        let porte = |c: u16| self.marche.get(c as usize).filter(|m| m.va).map_or(0.0, |m| m.porte * 1e12);
        let mut quand = vec![0u64; self.v.len()];
        for g in &self.groupes {
            for b in &g.bascules {
                quand[b.q as usize] = (REPOND as f64 * porte(b.puce)) as u64;
            }
        }
        for i in 0..self.lent.pas.len() {
            let x = self.lent.pas[i];
            self.retards[i] = match x.q {
                Quoi::Bus => {
                    // Pousser la piste au-dehors : trois portes de plus en plus larges, puis la charge.
                    let lent = self.lent.sources[x.k as usize..][..x.fortes as usize].iter().map(|s| porte((s.marche - self.en_marche[0]) as u16)).fold(0.0, f64::max);
                    (3.0 * lent + 0.7 * OHMS * PISTE * 1e12) as u64
                }
                Quoi::Sonde => 0,
                _ => self.dessins.get(x.puce as usize).map_or(0, |d| (d.bilan.retards[x.rang as usize] as f64 * porte(x.puce)) as u64),
            };
            if x.s != RIEN {
                let t = lus(&x, &self.lent.tables, &self.lent.sources).iter().map(|b| quand[b.n as usize]).max().unwrap_or(0) + self.retards[i];
                let q = &mut quand[x.s as usize];
                *q = (*q).max(t);
            }
        }
        self.pire = 0;
        for g in &self.groupes {
            for b in &g.bascules {
                let t = quand[b.d.n as usize].max(quand[b.si.n as usize]);
                self.pire = self.pire.max(t + (PREPARE as f64 * porte(b.puce)) as u64);
            }
            for (m, a, x, si) in &g.ecrits {
                let t = quand[a.n as usize].max(quand[x.n as usize]).max(quand[si.n as usize]);
                self.pire = self.pire.max(t + (PREPARE as f64 * porte(self.cases[*m as usize].puce)) as u64);
            }
        }
        // Un oscillateur est lui-meme fait de portes : il ne bat pas plus vite qu'elles.
        for b in &mut self.bats {
            let m = &self.marche[b.puce as usize];
            let f = b.voulu.min(1.0 / (20.0 * m.porte));
            b.demi = if m.va { (0.5e12 / f).max(1.0) as u64 } else { u64::MAX / 4 };
        }
        self.sur = self.bats.iter().filter(|b| b.prochain != u64::MAX).all(|b| 2 * b.demi >= self.pire);
    }
    fn puce_de(&self, n: Net) -> Option<usize> {
        let k = self.base.partition_point(|b| *b <= n);
        (k > 0 && n < self.en_marche[0]).then(|| k - 1)
    }

    // ---- Le temps ----

    /// Fait passer `dt` secondes, ou s'arrete quand il a refait plus de `pas` pas. Rend le temps passe.
    pub fn avancer(&mut self, dt: f64, pas: u64) -> f64 {
        let depart = self.t;
        let fin = self.t + (dt * 1e12) as u64;
        let limite = self.pas_faits.saturating_add(pas);
        loop {
            let autre = self.eveils.iter().map(|e| e.2).chain(self.cases.iter().filter_map(|m| m.pique.map(|p| p.2))).min().unwrap_or(u64::MAX);
            let borne = fin.min(autre);
            match self.bats.len() {
                0 => {}
                1 => {
                    // Une seule horloge : le cas ordinaire, sans detour.
                    while self.bats[0].prochain <= borne {
                        self.battre(0, borne);
                        if self.pas_faits > limite {
                            self.poser_tout();
                            return (self.t - depart) as f64 * 1e-12;
                        }
                        if self.cases_piquent(borne) {
                            break;
                        }
                    }
                    if self.cases_piquent(borne) {
                        continue;
                    }
                }
                _ => loop {
                    let (k, t) = self.bats.iter().enumerate().map(|(k, b)| (k, b.prochain)).min_by_key(|x| x.1).unwrap();
                    if t > borne {
                        break;
                    }
                    self.battre(k, borne);
                    if self.pas_faits > limite {
                        self.poser_tout();
                        return (self.t - depart) as f64 * 1e-12;
                    }
                    if self.cases_piquent(borne) {
                        break;
                    }
                },
            }
            if self.cases_piquent(borne) {
                continue;
            }
            if autre > fin {
                break;
            }
            self.t = autre;
            for e in 0..self.eveils.len() {
                if self.eveils[e].2 <= autre {
                    self.eveils[e].2 = u64::MAX;
                    self.poser(self.eveils[e].0, 0);
                }
            }
            for k in 0..self.cases.len() {
                if let Some((a, x, t)) = self.cases[k].pique {
                    if t <= autre {
                        let m = &mut self.cases[k];
                        m.pique = None;
                        m.contenu[a as usize] = x;
                        m.version += 1;
                        self.lent.sale |= m.vers[0];
                        self.vite.sale |= m.vers[1];
                    }
                }
            }
            self.reveiller();
            self.vague::<true>();
        }
        self.t = fin;
        self.poser_tout();
        dt
    }
    /// Une memoire s'est-elle mise a piquer, a finir avant la borne ?
    fn cases_piquent(&self, borne: u64) -> bool {
        self.cases.iter().any(|m| m.pique.is_some_and(|p| p.2 < borne))
    }
    fn reveiller(&mut self) {
        self.tortue = None;
        self.puissance = 1;
        self.tours = 0;
    }
    fn battre(&mut self, k: usize, borne: u64) {
        let b = self.bats[k];
        self.t = b.prochain;
        let haut = self.v[b.net as usize] ^ 1;
        self.bats[k].prochain = b.prochain.saturating_add(b.demi);
        self.poser(b.net, haut);
        if haut == 0 {
            // L'horloge redescend : presque rien ne l'ecoute, sauf ceux qui battent a contretemps.
            if self.sur && !self.detaille { self.vague::<false>() } else { self.vague::<true>() }
            return;
        }
        self.tours += 1;
        // Tant que tout arrive a temps, on ne pese qu'un battement sur soixante-quatre, jamais deux fois de suite au meme endroit d'une
        // ronde ; les autres se font avec la version condensee.
        if !self.sur || self.detaille || self.tours.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58 == 0 { self.vague::<true>() } else { self.vague::<false>() }
        if self.bats.len() == 1 {
            self.tourner_en_rond(borne);
        }
    }
    /// Si tout est revenu comme il y a quelques tours, et que rien n'arrive du dehors, tout recommencera : on saute les tours d'avance.
    fn tourner_en_rond(&mut self, borne: u64) {
        // Mille battements au moins : assez pour peser ce que coute un tour.
        let meme = self.tortue.as_ref().is_some_and(|t| t.h == self.h && self.tours >= t.tours + 1024 && t.alea == self.alea && t.v == self.v);
        if meme {
            self.regler_sondes();
            let t = self.tortue.as_mut().unwrap();
            let lam = self.tours - t.tours;
            let ronde = 2 * self.bats[0].demi * lam;
            let k = borne.saturating_sub(self.bats[0].prochain) / ronde.max(1);
            for (m, (a, p)) in self.marche.iter_mut().zip(&mut t.agite) {
                m.agite += (m.agite - *a) * k as f64;
                m.pistes += (m.pistes - *p) * k as f64;
            }
            for (s, z) in self.sondes.iter_mut().zip(&mut t.sondes) {
                // (Les sondes viennent d'etre arretees a cette heure : `depuis` glisse avec elle.)
                s.haut += (s.haut - z.haut) * k;
                s.bas += (s.bas - z.bas) * k;
                if s.fronts > z.fronts {
                    s.fronts += (s.fronts - z.fronts) * k;
                    s.dernier += k * ronde;
                }
                s.depuis += k * ronde;
            }
            self.t += k * ronde;
            self.bats[0].prochain += k * ronde;
            self.sautes += k * lam;
            self.arrive.iter_mut().for_each(|x| *x += k * ronde);
            for (m, (a, p)) in self.marche.iter().zip(&mut t.agite) {
                (*a, *p) = (m.agite, m.pistes);
            }
            t.sondes.clone_from(&self.sondes);
            self.tours += k * lam;
            t.tours = self.tours;
            return;
        }
        if self.tours >= self.puissance {
            self.puissance = (self.tours * 2).max(4096);
            let mut t = self.tortue.take().unwrap_or(Tortue { h: 0, v: Vec::new(), tours: 0, alea: 0, agite: Vec::new(), sondes: Vec::new() });
            t.v.clone_from(&self.v);
            self.regler_sondes();
            t.sondes.clone_from(&self.sondes);
            (t.h, t.tours, t.alea) = (self.h, self.tours, self.alea);
            t.agite.clear();
            t.agite.extend(self.marche.iter().map(|m| (m.agite, m.pistes)));
            self.tortue = Some(t);
        }
    }

    /// Un fil prend cette valeur : ceux qui le lisent se referont.
    fn poser(&mut self, n: Net, x: u64) {
        let i = n as usize;
        let vieux = std::mem::replace(&mut self.v[i], x);
        if vieux == x {
            return;
        }
        (self.avant[i], self.arrive[i]) = (vieux, self.t);
        self.lent.sale |= self.lent.vers[i];
        self.vite.sale |= self.vite.vers[i];
        if vieux & 1 == 0 && x & 1 == 1 && self.horloge_de[i] != RIEN {
            self.monte.push(self.horloge_de[i]);
        }
    }

    /// Le signal traverse tout ce qu'il doit traverser. D'abord ce qui mene a une horloge ; les registres dont l'horloge monte prennent
    /// ce qu'ils voyaient ; puis le reste.
    fn vague<const S: bool>(&mut self) {
        if !S && self.a_condenser {
            self.condenser();
        }
        for tour in 0.. {
            self.passe::<S, true>();
            if self.monte.is_empty() {
                break;
            }
            if tour > 256 {
                self.monte.clear();
                break;
            }
            self.prendre::<S>();
        }
        self.passe::<S, false>();
        // La version condensee ne tient pas a jour les fils du dedans ; la detaillee les tient tous.
        if S { self.vite.sale = 0 } else { self.lent.sale = self.lent.blocs() }
    }

    /// Refait les blocs a refaire, dans l'ordre. `S` : la version detaillee, ou l'on suit le temps et la peine de chaque signal ; `C` : ceux
    /// qui menent aux horloges.
    fn passe<const S: bool, const C: bool>(&mut self) {
        let Moteur { v, lent, vite, choix, cases, sondes, horloge_de, monte, marche, arrive, avant, charges, retards, .. } = self;
        let Suite { pas, sources, tables, bloc, cone, sale: reste, .. } = if S { lent } else { vite };
        let (poids, bloc) = (if self.sur { 64.0 } else { 1.0 }, *bloc);
        let miens = if C { *cone } else { !*cone };
        let mut sale = *reste;
        let mut blocs = 0u64;
        while sale & miens != 0 {
            let b = (sale & miens).trailing_zeros() as usize;
            sale &= !(1u64 << b);
            blocs += 1;
            if blocs > 20_000 {
                // Une boucle qui ne se pose pas : elle bat trop vite pour nous.
                sale &= !miens;
                break;
            }
            let de = b * bloc;
            for (i, p) in pas[de..].iter().take(bloc).enumerate() {
                let neuf = match p.q {
                    Quoi::Selon => {
                        let b = tables[p.k as usize][p.a.lit(v) as usize];
                        if b.n == RIEN { p.b.lit(v) } else { b.lit(v) }
                    }
                    Quoi::Lit => cases[p.k as usize].lire(p.a.lit(v)),
                    Quoi::Table => choix[p.k as usize][(p.a.lit(v) | p.b.lit(v) << (p.fortes & 63) | p.c.lit(v) << (p.toutes & 63)) as usize] as u64,
                    Quoi::Bus => {
                        let (mut h, mut b) = (0, 0);
                        let l = &sources[p.k as usize..][..p.toutes as usize];
                        for s in &l[..p.fortes as usize] {
                            if s.parle(v) {
                                let x = s.lit(v, cases);
                                h |= x;
                                b |= !x & s.m;
                            }
                        }
                        // Deux qui se contredisent : le transistor N, plus fort, tire le fil en bas. Personne : le fil garde sa charge.
                        let mut pose = h | b;
                        h &= !b;
                        for s in &l[p.fortes as usize..] {
                            if pose & s.m == 0 && s.parle(v) {
                                h |= s.lit(v, cases);
                                pose |= s.m;
                            }
                        }
                        h | v[p.s as usize] & !pose
                    }
                    Quoi::Sonde => {
                        let (mut h, mut b) = (false, false);
                        for s in &sources[p.k as usize..][..p.fortes as usize] {
                            if s.parle(v) {
                                let x = s.lit(v, cases) != 0;
                                h |= x;
                                b |= !x;
                            }
                        }
                        let etat = if b { 0 } else if h { 1 } else { 2 };
                        let s = &mut sondes[p.rang as usize];
                        if s.etat != etat {
                            s.passer(self.t);
                            s.etat = etat;
                            s.fronts += 1;
                            s.dernier = self.t;
                            if s.fronts == 1 {
                                s.premier = self.t;
                            }
                        }
                        continue;
                    }
                    // Les plus courantes d'abord, chacune ne lisant que ce qu'il lui faut.
                    Quoi::Choix => if p.c.lit(v) != 0 { p.a.lit(v) } else { p.b.lit(v) },
                    Quoi::Et => p.a.lit(v) & p.b.lit(v),
                    Quoi::Ou => p.a.lit(v) | p.b.lit(v),
                    Quoi::Oux => p.a.lit(v) ^ p.b.lit(v),
                    Quoi::Egal => (p.a.lit(v) == p.b.lit(v)) as u64,
                    Quoi::Colle => p.a.lit(v) << (p.k & 63) | p.b.lit(v),
                    q => faire(q, p.a.lit(v), p.b.lit(v), p.c.lit(v), p.k, p.a.l, p.ls),
                };
                let s = p.s as usize;
                let vieux = v[s];
                let change = vieux ^ neuf;
                v[s] = neuf;
                sale |= if change != 0 { p.vers } else { 0 };
                if C && !vieux & neuf & 1 != 0 && horloge_de[s] != RIEN {
                    monte.push(horloge_de[s]);
                }
                if S && change != 0 {
                    let mut t = 0;
                    if p.q == Quoi::Bus {
                        for s in &sources[p.k as usize..][..p.toutes as usize] {
                            if s.parle(v) {
                                t = t.max(arrive[s.val.n as usize]).max(arrive[s.si.n as usize]);
                                if let Some(m) = marche.get_mut(s.marche.wrapping_sub(self.en_marche[0]) as usize) {
                                    m.pistes += (change & s.m).count_ones() as f64 * poids;
                                }
                            }
                        }
                    } else {
                        t = [p.a, p.b, p.c].iter().map(|b| arrive[b.n as usize]).max().unwrap_or(0);
                        if p.q == Quoi::Selon {
                            let b = tables[p.k as usize][p.a.lit(v) as usize];
                            t = t.max(if b.n == RIEN { 0 } else { arrive[b.n as usize] });
                        }
                        marche[p.puce as usize].agite += change.count_ones() as f64 * poids * charges[de + i] as f64;
                    }
                    avant[s] = vieux;
                    arrive[s] = t.max(self.t.saturating_sub(self.pire)) + retards[de + i];
                }
            }
        }
        *reste = sale;
        self.pas_faits += blocs * bloc as u64;
    }

    /// Les registres dont l'horloge vient de monter prennent ce qu'ils voient, tous ensemble.
    fn prendre<const S: bool>(&mut self) {
        let monte = std::mem::take(&mut self.monte);
        let presse = S && !self.sur;
        for g in &monte {
            let g = &self.groupes[*g as usize];
            let mut lire = |b: Bout, puce: u16| {
                let i = b.n as usize;
                if presse && self.arrive[i] + (PREPARE as f64 * self.marche[puce as usize].porte * 1e12) as u64 > self.t && self.avant[i] != self.v[i] {
                    // Trop tot : chaque bit qui changeait tombe d'un cote ou de l'autre.
                    let r = hasard(&mut self.alea);
                    self.rates += 1;
                    return (self.avant[i] & r | self.v[i] & !r) >> b.d & masque_de(b.l);
                }
                b.lit(&self.v)
            };
            for b in &g.bascules {
                if lire(b.si, b.puce) & 1 != 0 {
                    let x = lire(b.d, b.puce);
                    if x != self.v[b.q as usize] {
                        self.pris.push((b.q, x));
                    }
                }
            }
            for (m, a, x, si) in &g.ecrits {
                let puce = self.cases[*m as usize].puce;
                if lire(*si, puce) & 1 != 0 {
                    let (a, x) = (lire(*a, puce), lire(*x, puce));
                    self.ecris.push((*m, a as u32, x));
                }
            }
        }
        let mut monte = monte;
        monte.clear();
        self.monte = monte;
        let mut pris = std::mem::take(&mut self.pris);
        for (q, x) in pris.drain(..) {
            let i = q as usize;
            let vieux = std::mem::replace(&mut self.v[i], x);
            self.h ^= melange(q as u64, vieux) ^ melange(q as u64, x);
            if S {
                self.avant[i] = vieux;
                let c = self.puce_de(q).unwrap_or(0);
                let m = &mut self.marche[c];
                self.arrive[i] = self.t + (REPOND as f64 * m.porte * 1e12) as u64;
                m.agite += (vieux ^ x).count_ones() as f64 * 6.0 * if self.sur { 64.0 } else { 1.0 };
            }
            self.lent.sale |= self.lent.vers[i];
            self.vite.sale |= self.vite.vers[i];
            if vieux & 1 == 0 && x & 1 == 1 && self.horloge_de[i] != RIEN {
                self.monte.push(self.horloge_de[i]);
            }
        }
        self.pris = pris;
        let mut ecris = std::mem::take(&mut self.ecris);
        for (k, a, x) in ecris.drain(..) {
            let m = &mut self.cases[k as usize];
            let Some(case) = m.contenu.get_mut(a as usize) else { continue };
            if m.genre == Genre::Durable {
                // Tant qu'elle pique, elle n'entend rien d'autre ; et ce qu'on lit la-bas a son premier bit a l'envers.
                if m.pique.is_none() && *case != x {
                    m.pique = Some((a, x, self.t + PIQUE));
                    (self.tortue, self.puissance, self.tours) = (None, 1, 0);
                    self.lent.sale |= m.vers[0];
                    self.vite.sale |= m.vers[1];
                }
                continue;
            }
            let vieux = std::mem::replace(case, x);
            if vieux == x {
                continue;
            }
            m.version += 1;
            let la = (k as u64) << 40 | a as u64 | 1 << 63;
            self.h ^= melange(la, vieux) ^ melange(la, x);
            self.lent.sale |= m.vers[0];
            self.vite.sale |= m.vers[1];
        }
        self.ecris = ecris;
    }

    // ---- Le dehors ----

    /// Le monde pousse cette ligne en haut ou en bas ; None : il n'y touche plus.
    pub fn pousser(&mut self, ligne: usize, haut: Option<bool>) {
        let Some(Some((val, si, _))) = self.dehors.get(ligne).copied() else { return };
        let (x, s) = (haut.unwrap_or(self.v[val as usize] != 0) as u64, haut.is_some() as u64);
        if self.v[val as usize] != x || self.v[si as usize] != s {
            self.reveiller();
            self.poser(val, x);
            self.poser(si, s);
            self.vague::<true>();
        }
    }
    /// La fin d'un moment : tous les fils disent vrai, meme ceux que la version condensee n'a pas suivis.
    fn poser_tout(&mut self) {
        self.regler_sondes();
        if self.lent.sale != 0 {
            let garde: Vec<(f64, f64)> = self.marche.iter().map(|m| (m.agite, m.pistes)).collect();
            self.vague::<true>();
            for (m, (a, p)) in self.marche.iter_mut().zip(garde) {
                (m.agite, m.pistes) = (a, p);
            }
        }
    }
    fn regler_sondes(&mut self) {
        let t = self.t;
        self.sondes.iter_mut().for_each(|s| s.passer(t));
    }
    /// Ce qu'une ligne du dehors a fait depuis qu'on l'a regardee.
    pub fn voir(&mut self, ligne: usize) -> Vu {
        let Some(Some((_, _, k))) = self.dehors.get(ligne).copied() else { return Vu::default() };
        let t = self.t;
        let s = &mut self.sondes[k];
        s.passer(t);
        let vu = Vu { haut: s.haut as f64 * 1e-12, bas: s.bas as f64 * 1e-12, fronts: s.fronts, entre: (s.premier as f64 * 1e-12, s.dernier as f64 * 1e-12), etat: [Some(false), Some(true), None][s.etat as usize], ohms: s.ohms };
        (s.haut, s.bas, s.fronts) = (0, 0, 0);
        self.tortue = None;
        (self.tours, self.puissance) = (0, 1);
        vu
    }
    /// Les touches enfoncees d'une puce : un bit chacune.
    pub fn toucher(&mut self, c: usize, touches: u64) {
        let Some(t) = self.dessins[c].puce.touches.first() else { return };
        let (n, l) = (self.base[c] + t.net, self.dessins[c].puce.largeur(t.net));
        if self.v[n as usize] != touches & masque_de(l) {
            self.reveiller();
            self.poser(n, touches & masque_de(l));
            self.vague::<true>();
        }
    }
    /// La valeur d'un fil nomme.
    pub fn valeur(&self, c: usize, nom: &str) -> Option<u64> {
        let p = &self.dessins[c].puce;
        let n = p.noms.iter().find(|x| x.0 == nom).map(|x| x.1).or_else(|| p.ports.iter().find(|q| q.nom == nom).and_then(|q| q.sorties.first()).map(|s| s.0))?;
        Some(self.bouts[(self.base[c] + n) as usize].lit(&self.v))
    }
    /// Le niveau de cette broche, comme la puce le lit ou le pousse.
    pub fn niveau(&self, c: usize, broche: u16) -> bool {
        self.dessins[c].puce.ports.iter().find_map(|p| {
            let k = p.broches.iter().position(|b| *b == broche)?;
            let n = if p.entree != RIEN { p.entree } else { p.sorties.first()?.0 };
            Some(self.bouts[(self.base[c] + n) as usize].lit(&self.v) >> k & 1 != 0)
        }).unwrap_or(false)
    }
    /// Une memoire d'une puce : ses mots, et un nombre qui change quand ils changent.
    pub fn memoire(&self, c: usize, k: usize) -> (&[u64], u64) {
        let m = &self.cases[self.base_case[c] + k];
        (&m.contenu, m.version)
    }
    /// La puissance qu'une puce a depensee pendant `dt` secondes (W) : chaque porte qui change remplit et vide sa grille ; l'horloge remplit
    /// celles de toutes les bascules, meme si rien ne change.
    pub fn puissance(&mut self, c: usize, dt: f64) -> f64 {
        if !self.marche[c].va || dt <= 0.0 {
            return 0.0;
        }
        let pr = self.dessins[c].procede;
        let puce = &self.dessins[c].puce;
        let bits: f64 = puce.registres.iter().map(|r| puce.largeur(r.q) as f64).sum();
        let f = self.bats.iter().filter(|b| b.prochain != u64::MAX).map(|b| 0.5e12 / b.demi as f64).fold(0.0, f64::max);
        let v = self.marche[c].volts;
        // Une fuite d'un milliardieme d'ampere par transistor, cent fois plus dans du silicium en grains.
        let fuite = self.dessins[c].bilan.transistors as f64 * if pr.verre { 1e-9 } else { 1e-11 } * v;
        let m = &mut self.marche[c];
        let e = 0.5 * v * v * (m.agite * pr.farads() + m.pistes * PISTE);
        (m.agite, m.pistes) = (0.0, 0.0);
        self.tortue = None;
        (self.tours, self.puissance) = (0, 1);
        e / dt + bits * 4.0 * pr.farads() / 3.0 * v * v * f + fuite
    }
    /// Les battements par seconde de son horloge la plus vive.
    pub fn frequence(&self) -> f64 {
        self.bats.iter().filter(|b| b.prochain != u64::MAX).map(|b| 0.5e12 / b.demi as f64).fold(0.0, f64::max)
    }

    // ---- Garder ----

    pub fn souvenir(&self, c: usize) -> Souvenir {
        let p = &self.dessins[c].puce;
        let k = self.base_case[c];
        Souvenir {
            registres: if self.marche[c].va { p.registres.iter().map(|r| self.v[(self.base[c] + r.q) as usize]).collect() } else { Vec::new() },
            memoires: self.cases[k..k + p.memoires.len()].iter().map(|m| if m.genre == Genre::Durable || self.marche[c].va && m.genre != Genre::Morte { m.contenu.clone() } else { Vec::new() }).collect(),
        }
    }
    /// Rend a une puce ce qu'elle savait. A faire une fois qu'elle a son courant, sans quoi il ne lui reste que ce qui est pique.
    pub fn rappeler(&mut self, c: usize, s: &Souvenir) {
        let d = self.dessins[c].clone();
        let k = self.base_case[c];
        for (m, x) in self.cases[k..].iter_mut().zip(&s.memoires).take(d.puce.memoires.len()) {
            if x.len() == m.contenu.len() && (m.genre == Genre::Durable || self.marche[c].va) {
                m.contenu.clone_from(x);
                m.version += 1;
            }
        }
        if self.marche[c].va && s.registres.len() == d.puce.registres.len() {
            for (r, x) in d.puce.registres.iter().zip(&s.registres) {
                self.v[(self.base[c] + r.q) as usize] = x & masque_de(d.puce.largeur(r.q));
            }
            for e in 0..self.eveils.len() {
                if self.eveils[e].1 as usize == c {
                    self.eveils[e].2 = u64::MAX;
                    self.v[self.eveils[e].0 as usize] = 0;
                }
            }
        }
        self.reveiller();
        self.lent.sale = self.lent.blocs();
        self.vague::<true>();
        self.monte.clear();
    }
}

impl Sonde {
    fn passer(&mut self, t: u64) {
        let d = t.saturating_sub(self.depuis);
        match self.etat {
            0 => self.bas += d,
            1 => self.haut += d,
            _ => {}
        }
        self.depuis = t;
    }
}
impl Case {
    fn lire(&self, a: u64) -> u64 {
        let x = self.contenu.get(a as usize).copied().unwrap_or(0);
        match self.pique {
            Some((b, y, _)) if b as u64 == a => y ^ 1 << (self.largeur - 1),
            _ => x,
        }
    }
}

fn groupe(de: &mut [u32], groupes: &mut Vec<Groupe>, h: Net) -> usize {
    let h = &mut de[h as usize];
    if *h == RIEN {
        *h = groupes.len() as u32;
        groupes.push(Groupe::default());
    }
    *h as usize
}

/// Ce que lit un pas.
fn lus(p: &Pas, tables: &[Vec<Bout>], sources: &[Source]) -> Vec<Bout> {
    let mut l = vec![p.a, p.b, p.c];
    match p.q {
        Quoi::Selon => l.extend(&tables[p.k as usize]),
        Quoi::Bus | Quoi::Sonde => l.extend(sources[p.k as usize..][..p.toutes as usize].iter().flat_map(|s| [s.val, s.si, Bout::neuf(s.marche, 0, 1)])),
        _ => {}
    }
    l.retain(|b| b.n > 1 && b.n != RIEN);
    l
}

impl Moteur {
    /// Range ce que les puces en marche ont a faire.
    fn ranger(&mut self) {
        let l: Vec<Pas> = self.tous.iter().filter(|p| self.marche.get(p.puce as usize).is_none_or(|m| m.va)).copied().collect();
        self.lent.ranger(l, &self.horloge_de);
        let Moteur { lent, cases, .. } = self;
        lent.relier(self.v.len(), cases, 0);
        self.charges = self.lent.pas.iter().map(|p| self.dessins.get(p.puce as usize).map_or(0.0, |d| d.bilan.charge[(p.s - self.base[p.puce as usize]) as usize])).collect();
        self.retards = vec![0; self.lent.pas.len()];
        self.vite.vers = vec![0; self.v.len()];
        self.a_condenser = true;
    }
    fn condenser(&mut self) {
        self.a_condenser = false;
        let mut fixes = vec![false; self.v.len()];
        (fixes[0], fixes[1]) = (true, true);
        for (c, d) in self.dessins.iter().enumerate() {
            d.puce.fixes.iter().for_each(|(n, _)| fixes[(self.base[c] + n) as usize] = true);
        }
        let mut racines: Vec<Net> = self.horloge_de.iter().enumerate().filter(|x| *x.1 != RIEN).map(|x| x.0 as Net).collect();
        for g in &self.groupes {
            racines.extend(g.bascules.iter().flat_map(|b| [b.d.n, b.si.n]));
            racines.extend(g.ecrits.iter().flat_map(|e| [e.1.n, e.2.n, e.3.n]));
        }
        let c = vite::condenser(&self.lent.pas, &self.lent.tables, &self.lent.sources, &self.v, &fixes, &racines);
        self.choix = c.choix;
        self.vite = Suite { sources: c.sources, tables: c.tables, ..Default::default() };
        self.vite.ranger(c.pas, &self.horloge_de);
        let Moteur { vite, cases, .. } = self;
        vite.relier(self.v.len(), cases, 1);
        self.vite.sale = self.vite.blocs();
    }
}

impl Suite {
    /// Dans l'ordre ou le signal les traverse : d'abord ce qui mene a une horloge, puis le reste, une puce apres l'autre autant qu'on
    /// peut. Une boucle s'ouvre ou elle peut.
    fn ranger(&mut self, l: Vec<Pas>, horloge_de: &[u32]) {
        let fait: HashMap<Net, usize> = l.iter().enumerate().filter(|x| x.1.s != RIEN && x.1.s != 0).map(|(k, p)| (p.s, k)).collect();
        let avant: Vec<Vec<usize>> = l.iter().map(|p| {
            let mut a: Vec<usize> = lus(p, &self.tables, &self.sources).iter().filter_map(|b| fait.get(&b.n).copied()).collect();
            a.sort_unstable();
            a.dedup();
            a
        }).collect();
        let mut cone = vec![false; l.len()];
        let mut file: Vec<usize> = l.iter().enumerate().filter(|x| x.1.s != RIEN && horloge_de[x.1.s as usize] != RIEN).map(|x| x.0).collect();
        while let Some(k) = file.pop() {
            if !std::mem::replace(&mut cone[k], true) {
                file.extend(&avant[k]);
            }
        }
        let mut suivants: Vec<Vec<usize>> = vec![Vec::new(); l.len()];
        for (k, a) in avant.iter().enumerate() {
            for j in a {
                suivants[*j].push(k);
            }
        }
        self.bloc = (l.len() + 64).div_ceil(60).max(8);
        self.pas.clear();
        for tour in [true, false] {
            let mut attend: Vec<usize> = avant.iter().map(|a| a.iter().filter(|j| cone[**j] == tour).count()).collect();
            let miens: Vec<usize> = (0..l.len()).filter(|k| cone[*k] == tour).collect();
            let mut mis = vec![false; l.len()];
            let mut pret: Vec<usize> = miens.iter().copied().filter(|k| attend[*k] == 0).collect();
            let (mut n, mut puce) = (0, 0);
            while n < miens.len() {
                let i = pret.iter().position(|k| l[*k].puce == puce).unwrap_or(0);
                let k = if pret.is_empty() { *miens.iter().find(|k| !mis[**k]).unwrap() } else { pret.remove(i) };
                if std::mem::replace(&mut mis[k], true) {
                    continue;
                }
                (n, puce) = (n + 1, l[k].puce);
                self.pas.push(l[k]);
                for j in suivants[k].iter().filter(|j| cone[**j] == tour) {
                    attend[*j] = attend[*j].saturating_sub(1);
                    if attend[*j] == 0 && !mis[*j] {
                        pret.push(*j);
                    }
                }
            }
            if tour {
                self.pas.resize(self.pas.len().next_multiple_of(self.bloc), Pas { q: Quoi::Et, s: 0, ..VIDE });
                self.cone = (1u64 << (self.pas.len() / self.bloc)) - 1;
            }
        }
    }
    /// Qui se refait quand un fil change. Dans un meme bloc, ce qui vient apres se refait de toute facon.
    fn relier(&mut self, fils: usize, cases: &mut [Case], version: usize) {
        self.vers = vec![0; fils];
        cases.iter_mut().for_each(|m| m.vers[version] = 0);
        let rang: HashMap<Net, usize> = self.pas.iter().enumerate().filter(|x| x.1.s != RIEN).map(|(k, p)| (p.s, k)).collect();
        let mut vers = vec![0u64; self.pas.len()];
        for (i, p) in self.pas.iter().enumerate() {
            let b = i / self.bloc;
            for x in lus(p, &self.tables, &self.sources) {
                self.vers[x.n as usize] |= 1 << b;
                if let Some(j) = rang.get(&x.n) {
                    if j / self.bloc != b || *j >= i {
                        vers[*j] |= 1 << b;
                    }
                }
            }
            match p.q {
                Quoi::Lit => cases[p.k as usize].vers[version] |= 1 << b,
                Quoi::Bus => self.sources[p.k as usize..][..p.toutes as usize].iter().filter(|s| s.case != 0).for_each(|s| cases[s.case as usize - 1].vers[version] |= 1 << b),
                _ => {}
            }
        }
        for (p, x) in self.pas.iter_mut().zip(vers) {
            p.vers = x;
        }
        self.sale = self.blocs();
    }
}
