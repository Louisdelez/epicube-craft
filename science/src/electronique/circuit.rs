//! Un circuit qui vit vite : ses charges, ses bobines et ses composants, du milliardieme de seconde a la seconde.
//!
//! Les noeuds qui ne touchent que des resistances s'eliminent une fois pour toutes ; restent les autres, les vifs. Le temps avance
//! par la methode des trapezes, d'un pas que l'erreur commande ; a chaque pas les composants se linearisent jusqu'a ce que tout
//! s'accorde (Newton). Quand le circuit se repete, un tour suffit a savoir ce qu'il fera : il se fige, et ses puissances moyennes
//! servent tant que rien ne change.
use super::ondes::{self, Cx, TON};
use super::Genre;
use crate::systeme::{resoudre, Creux};

/// L'erreur admise a chaque pas, sur l'amplitude de chaque inconnue.
const FIN: f64 = 5e-4;
/// Et sous quoi rien ne compte (V ou A).
const RIEN: f64 = 1e-5;
/// Le premier pas apres un changement (s), et le plus long.
const DEPART: f64 = 1e-8;
const LONG: f64 = 0.05;
/// Une oscillation plus petite (V efficaces) n'est pas entretenue.
const TINTE: f64 = 0.005;
/// Les passages sur lesquels on juge une derive lente.
const DERIVE: usize = 13;
/// Ceux qu'on laisse passer apres un bond, le temps que ses remous s'eteignent.
const REMOUS: usize = 8;
/// Les pas (s) ou l'on demande a un circuit qui se calme s'il tient vraiment.
const CALMES: [f64; 3] = [2e-4, 2e-3, 2e-2];
/// Ce que chaque conducteur garde face a la terre (F) : quelques picofarads, comme tout objet.
pub const TERRE: f64 = 2e-12;
/// Les tours que l'on compare pour savoir si le circuit se repete.
const TOURS: usize = 8;

/// Ce qu'un circuit a de lineaire : des noeuds (0..n), puis des bobines (n..n + nb).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lineaire {
    pub n: usize,
    pub nb: usize,
    /// Les conductances, et ou les bobines se branchent : (ligne, colonne, valeur).
    pub a: Vec<(usize, usize, f64)>,
    pub b: Vec<f64>,
    /// Les inductances, propres et mutuelles, dans les deux sens (H).
    pub m: Vec<(usize, usize, f64)>,
    /// Les condensateurs entre deux noeuds (F).
    pub c: Vec<(usize, usize, f64)>,
}

#[derive(Clone, Debug)]
pub struct Composant {
    pub genre: Genre,
    pub noeuds: Vec<usize>,
    pub t: f64,
}

#[derive(Clone)]
struct Vif {
    genre: Genre,
    t: f64,
    /// Le rang de ses bornes parmi les noeuds vifs, et la place de chaque terme.
    noeuds: Vec<usize>,
    places: Vec<usize>,
    /// Ses tensions au dernier essai ; ses charges et leurs courants au dernier pas : (borne, borne, C, A).
    v: Vec<f64>,
    q: Vec<(f64, f64)>,
    /// Ce qu'il a recu depuis le debut de la mesure (J).
    energie: f64,
    charge: f64,
}

/// Le courant d'un cote a l'autre d'un condensateur.
#[derive(Clone)]
struct Capa {
    a: usize,
    b: usize,
    c: f64,
    places: [usize; 4],
    q: (f64, f64),
}

/// Ce que fait le circuit quand il se repete.
#[derive(Clone, Debug, Default)]
pub struct Regime {
    /// Zero : rien ne bouge.
    pub periode: f64,
    /// Un tour : l'instant (s), et les inconnues vives.
    pub trace: Vec<(f64, Vec<f64>)>,
}

/// Ce qu'une bobine devient a une frequence : ce que son fil perd de plus (ohms), et ce qui reste de son inductance, a deux parts (le
/// fer de son noyau ne suit pas, et chauffe).
pub type Freine = (f64, Cx);

/// Ce que donnent les moyennes, inconnue par inconnue. Elles se comptent autour d'un instant (`base`) : la difference de deux
/// tensions voisines s'y garde entiere.
#[derive(Clone, Debug, Default)]
pub struct Bilan {
    /// Le temps que cela couvre (s).
    pub duree: f64,
    base: Vec<f64>,
    /// La part de chaque inconnue vive (et d'un, en dernier) dans chaque inconnue du circuit, et cela fois les moyennes croisees.
    parts: Vec<Vec<(usize, f64)>>,
    moments: Vec<Vec<f64>>,
    /// La puissance que recoit chaque composant (W), et son courant (A).
    pub puissances: Vec<f64>,
    pub courants: Vec<f64>,
}

impl Bilan {
    fn croise(&self, i: usize, j: usize) -> f64 {
        self.parts[j].iter().map(|(k, p)| p * self.moments[i][*k]).sum()
    }
    fn ecart(&self, i: usize) -> f64 {
        self.moments[i].last().copied().unwrap_or(0.0)
    }
    /// La moyenne d'une inconnue, et celle de son carre.
    pub fn moyenne(&self, i: usize) -> f64 {
        self.base[i] + self.ecart(i)
    }
    pub fn carre(&self, i: usize) -> f64 {
        (self.base[i] * (self.base[i] + 2.0 * self.ecart(i)) + self.croise(i, i)).max(0.0)
    }
    /// La moyenne du carre de l'ecart de deux noeuds.
    pub fn ecart2(&self, i: usize, j: usize) -> f64 {
        let d = self.base[i] - self.base[j];
        (d * (d + 2.0 * (self.ecart(i) - self.ecart(j))) + self.croise(i, i) + self.croise(j, j) - 2.0 * self.croise(i, j)).max(0.0)
    }
}

/// Un passage du circuit par le meme point de son tour.
#[derive(Clone)]
struct Passage {
    t: f64,
    /// Ce que valaient les sommes de chaque inconnue et de son carre.
    sommes: Vec<(f64, f64)>,
    /// L'ecart entre le tour qui finit la et celui d'avant, s'il compte un passage, deux, trois...
    ecarts: [f64; TOURS],
}

#[derive(Clone)]
pub struct Circuit {
    n: usize,
    nb: usize,
    entier: Creux,
    a_entier: Vec<f64>,
    b_entier: Vec<f64>,
    vif: Creux,
    /// Du systeme entier au petit : (place, place).
    passe: Vec<(usize, usize)>,
    a: Vec<f64>,
    b: Vec<f64>,
    /// La somme de chaque ligne de `a` : presque rien, ou les grosses conductances se compensent.
    fuites: Vec<f64>,
    vifs: Vec<usize>,
    rang: Vec<usize>,
    poses: Vec<Vif>,
    capas: Vec<Capa>,
    /// (bobine, bobine, henrys, place), et de chaque bobine la derivee de son flux.
    m: Vec<(usize, usize, f64, usize)>,
    flux: Vec<f64>,
    /// Ce qu'on lui a donne en dernier.
    recu: (Lineaire, Vec<f64>),
    pub x: Vec<f64>,
    pub temps: f64,
    h: f64,
    /// Les pas depuis le dernier sursaut.
    lances: usize,
    calmes: usize,
    avant: Vec<(f64, Vec<f64>)>,
    haut: Vec<f64>,
    bas: Vec<f64>,
    /// La mesure en cours : son debut, et les moments croises des inconnues vives et d'un.
    debut: f64,
    base: Vec<f64>,
    moments: Vec<f64>,
    /// L'integrale de chaque inconnue, et de son carre.
    sommes: Vec<(f64, f64)>,
    guide: usize,
    passages: Vec<Passage>,
    /// Un tour entier se mesure : combien de passages il compte, combien il en reste, et sa trace.
    mesure: Option<(usize, usize, Vec<(f64, Vec<f64>)>)>,
    pub regime: Option<Regime>,
    /// Le dernier tour mesure, avant un petit changement.
    ancien: Option<Regime>,
    /// Combien de pas il a faits sans jamais couvrir le temps demande.
    peine: usize,
    tours: usize,
    /// Le dernier bond : de combien de tours, et la derive par tour de chaque inconnue ; et l'instant a ne pas passer.
    bond: (f64, Vec<f64>),
    bonds: usize,
    /// Combien de fois un changement brusque l'a reveille.
    pub brusques: usize,
    /// Pas de bond : chaque tour se calcule.
    pub franc: bool,
    borne: f64,
    fige: Bilan,
    /// Les derniers instants, pour l'oscilloscope.
    pub trace: std::collections::VecDeque<(f64, Vec<f64>)>,
    /// Combien de fois le bruit a cherche a le deloger de ce repos.
    secousses: usize,
    coups: usize,
    sonne: Vec<(f64, Vec<f64>)>,
    /// Les pas faits, et ceux qu'il a fallu reprendre : pour suivre le cout.
    pub pas: usize,
    pub repris: usize,
}

/// Une exponentielle ne se franchit qu'a petits pas (Nagel).
pub fn retient(neuf: f64, vieux: f64, vt: f64, seuil: f64) -> f64 {
    if neuf > seuil && (neuf - vieux).abs() > 2.0 * vt {
        if vieux > 0.0 {
            let a = 1.0 + (neuf - vieux) / vt;
            if a > 0.0 { vieux + vt * a.ln() } else { seuil }
        } else {
            vt * (neuf / vt).ln()
        }
    } else {
        neuf
    }
}

impl Circuit {
    /// `x` : les tensions des noeuds et les courants des bobines, d'ou il repart.
    /// `liens` : les inconnues qui peuvent se melanger, meme si rien ne les joint a cet instant.
    pub fn nouveau(l: &Lineaire, liens_: Vec<(usize, usize)>, poses: &[Composant], x: &[f64]) -> Circuit {
        let taille = l.n + l.nb;
        // Vifs : ce que touche une charge, une bobine ou un composant.
        let mut reste = vec![false; taille];
        reste[l.n..].fill(true);
        for (i, j) in l.a.iter().map(|a| (a.0, a.1)).chain(liens_.iter().copied()) {
            if i >= l.n || j >= l.n {
                (reste[i], reste[j]) = (true, true);
            }
        }
        l.c.iter().for_each(|c| (reste[c.0], reste[c.1]) = (true, true));
        poses.iter().flat_map(|p| &p.noeuds).for_each(|k| reste[*k] = true);
        let entier = Creux::sans(taille, l.a.iter().map(|x| (x.0, x.1)).chain(liens_.iter().copied()), &reste);
        let vifs: Vec<usize> = (0..taille).filter(|k| reste[*k]).collect();
        let mut rang = vec![usize::MAX; taille];
        vifs.iter().enumerate().for_each(|(k, v)| rang[*v] = k);
        let mut liens: Vec<(usize, usize)> = vifs.iter().flat_map(|v| entier.ligne(*v).filter(|c| rang[c.0] != usize::MAX).map(|c| (rang[*v], rang[c.0])).collect::<Vec<_>>()).collect();
        liens.extend(l.c.iter().map(|c| (rang[c.0], rang[c.1])));
        liens.extend(l.m.iter().map(|m| (rang[l.n + m.0], rang[l.n + m.1])));
        for p in poses {
            liens.extend(p.noeuds.iter().flat_map(|a| p.noeuds.iter().map(|b| (rang[*a], rang[*b]))));
        }
        let vif = Creux::nouveau(vifs.len(), liens);
        let passe = vifs.iter().flat_map(|v| entier.ligne(*v).filter(|c| rang[c.0] != usize::MAX).map(|(c, p)| (p, vif.place(rang[*v], rang[c]))).collect::<Vec<_>>()).collect();
        let v = |k: usize| x.get(k).copied().unwrap_or(0.0);
        let place = |a: usize, b: usize| vif.place(a, b);
        let mut capas: Vec<Capa> = l.c.iter().map(|(a, b, c)| {
            let (i, j) = (rang[*a], rang[*b]);
            Capa { a: i, b: j, c: *c, places: [place(i, i), place(i, j), place(j, i), place(j, j)], q: (c * (v(*a) - v(*b)), 0.0) }
        }).collect();
        for (k, q) in vifs.iter().enumerate().filter(|q| *q.1 < l.n) {
            capas.push(Capa { a: k, b: k, c: TERRE, places: [place(k, k); 4], q: (TERRE * v(*q), 0.0) });
        }
        let poses = poses.iter().map(|p| {
            let noeuds: Vec<usize> = p.noeuds.iter().map(|k| rang[*k]).collect();
            let u: Vec<f64> = p.noeuds.iter().map(|k| v(*k)).collect();
            let mut q = Vec::new();
            p.genre.charges(&u, p.t, |_, _, c, _| q.push((c, 0.0)));
            Vif { places: noeuds.iter().flat_map(|a| noeuds.iter().map(|b| place(*a, *b)).collect::<Vec<_>>()).collect(), genre: p.genre.clone(), t: p.t, noeuds, v: u, q, energie: 0.0, charge: 0.0 }
        }).collect();
        let m = l.m.iter().map(|(i, j, h)| (*i, *j, *h, place(rang[l.n + i], rang[l.n + j]))).collect();
        let nv = vifs.len();
        let x: Vec<f64> = vifs.iter().map(|k| v(*k)).collect();
        let mut c = Circuit {
            n: l.n, nb: l.nb, a_entier: vec![0.0; entier.termes()], b_entier: vec![0.0; taille], entier, a: vec![0.0; vif.termes()], vif, passe, b: vec![0.0; nv], fuites: vec![0.0; nv], rang, poses, capas, m, flux: vec![0.0; l.nb],
            recu: (Lineaire::default(), Vec::new()), haut: x.clone(), bas: x.clone(), avant: Vec::new(), temps: 0.0, h: DEPART, lances: 0, calmes: 0, debut: 0.0, base: x.clone(), x, moments: vec![0.0; (nv + 1) * (nv + 1)], sommes: vec![(0.0, 0.0); nv], guide: 0, passages: Vec::new(), mesure: None,
            regime: None, ancien: None, peine: 0, tours: 0, bond: (0.0, Vec::new()), bonds: 0, franc: false, brusques: 0, borne: 0.0, fige: Bilan::default(), trace: Default::default(), secousses: 0, coups: 0, sonne: Vec::new(), vifs, pas: 0, repris: 0,
        };
        c.poser(l);
        c
    }

    /// Change les valeurs du circuit : le meme dessin, d'autres resistances, tensions, inductances, temperatures. Un changement
    /// leger ne reveille pas un circuit fige.
    pub fn regler(&mut self, l: &Lineaire, temperatures: &[f64]) {
        let pres = |a: f64, b: f64, fort: f64| (a - b).abs() <= 2e-3 * a.abs().max(b.abs()).max(fort);
        let (v, t) = &self.recu;
        let fort = l.b.iter().fold(0.0f64, |m, x| m.max(x.abs())) * 1e-3;
        let dessin = v.a.len() == l.a.len() && v.a.iter().zip(&l.a).all(|(x, y)| (x.0, x.1) == (y.0, y.1));
        let pareil = dessin && v.a.iter().zip(&l.a).all(|(x, y)| pres(x.2, y.2, 1e-9)) && v.b.iter().zip(&l.b).all(|(x, y)| pres(*x, *y, fort)) && v.m.iter().zip(&l.m).all(|(x, y)| pres(x.2, y.2, 0.0))
            && v.c.iter().zip(&l.c).all(|(x, y)| pres(x.2, y.2, 0.0)) && t.len() == temperatures.len() && t.iter().zip(temperatures).all(|(x, y)| (x - y).abs() < 0.3);
        if pareil {
            return;
        }
        // Un contact qui s'ouvre, une source qui change : le temps repart a petits pas.
        let brusque = !dessin || v.a.iter().zip(&l.a).any(|(x, y)| (x.2 - y.2).abs() > 0.05 * x.2.abs().max(y.2.abs())) || v.b.iter().zip(&l.b).any(|(x, y)| (x - y).abs() > 0.05 * x.abs().max(y.abs()).max(fort));
        for (p, t) in self.poses.iter_mut().zip(temperatures) {
            p.t = *t;
        }
        self.poser(l);
        self.recu.1 = temperatures.to_vec();
        self.reveiller(brusque);
    }
    fn poser(&mut self, l: &Lineaire) {
        self.a_entier.fill(0.0);
        for (i, j, v) in &l.a {
            self.a_entier[self.entier.place(*i, *j)] += v;
        }
        for k in 0..self.n {
            self.a_entier[self.entier.place(k, k)] += 1e-12;
        }
        self.b_entier.copy_from_slice(&l.b);
        self.entier.eliminer(&mut self.a_entier, &mut self.b_entier);
        self.a.fill(0.0);
        for (p, q) in &self.passe {
            self.a[*q] = self.a_entier[*p];
        }
        for k in 0..self.x.len() {
            self.fuites[k] = self.vif.ligne(k).map(|(_, p)| self.a[p]).sum();
        }
        self.b = self.vifs.iter().map(|k| self.b_entier[*k]).collect();
        for (m, n) in self.m.iter_mut().zip(&l.m) {
            m.2 = n.2;
        }
        for (c, n) in self.capas.iter_mut().zip(&l.c) {
            // Une charge ne change pas d'un coup ; c'est la tension qui suit.
            c.c = n.2;
        }
        self.recu.0 = l.clone();
    }
    /// Ce qui dormait repart.
    pub fn reveiller(&mut self, brusque: bool) {
        // Ce qui bat encore bat a peu pres comme avant, le temps qu'on le remesure.
        self.ancien = self.regime.take().or(self.ancien.take()).filter(|r| r.periode > 0.0);
        self.mesure = None;
        self.secousses = 0;
        self.passages.clear();
        if brusque {
            self.brusques += 1;
            self.sursaut();
            (self.peine, self.tours) = (0, 0);
            self.bond = (0.0, Vec::new());
            self.bonds = 0;
        }
        // Ce qui n'a pas de charge change d'un coup : l'elan des derniers pas ne vaut plus rien.
        self.lances = 0;
        self.avant.clear();
    }
    /// Le tour qu'il repete, meme s'il vient a peine de changer.
    pub fn chante(&self) -> Option<&Regime> {
        match &self.regime {
            Some(r) => (r.periode > 0.0).then_some(r),
            None => self.ancien.as_ref().filter(|r| {
                let g = self.guide;
                let (b, h) = r.trace.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, (_, x)| (a.0.min(x[g]), a.1.max(x[g])));
                self.ampli(g) > 0.2 * (h - b)
            }),
        }
    }
    /// Est-il au repos, ou si lent que c'est tout comme ?
    pub fn calme(&self) -> bool {
        self.regime.as_ref().map_or(self.chante().is_none() && self.h > 1e-3, |r| r.periode == 0.0)
    }
    fn sursaut(&mut self) {
        self.h = self.h.min(DEPART);
        self.lances = 0;
        self.avant.clear();
    }
    pub fn genre(&self, k: usize) -> &Genre {
        &self.poses[k].genre
    }
    /// L'amplitude d'une inconnue vive.
    fn ampli(&self, k: usize) -> f64 {
        0.5 * (self.haut[k] - self.bas[k])
    }

    /// Un pas de `h` secondes : la nouvelle solution, ou rien si elle ne vient pas.
    fn essai(&mut self, h: f64) -> Option<Vec<f64>> {
        let nv = self.x.len();
        let euler = self.lances < 2;
        let k = if euler { 1.0 / h } else { 2.0 / h };
        let vieux = |d: f64| if euler { 0.0 } else { d };
        let mut a0 = self.a.clone();
        let debut_b = self.rang[self.n..].first().copied().unwrap_or(nv);
        self.m.iter().for_each(|(_, _, m, p)| a0[*p] -= k * m);
        for c in &self.capas {
            let g = k * c.c;
            a0[c.places[0]] += g;
            if c.a != c.b {
                a0[c.places[1]] -= g;
                a0[c.places[2]] -= g;
                a0[c.places[3]] += g;
            }
        }
        let mut x = self.x.clone();
        // Un premier essai dans l'elan du dernier pas.
        if let [.., (t1, x1)] = &self.avant[..] {
            let f = h / (self.temps - t1).max(1e-30);
            if f < 3.0 {
                x.iter_mut().zip(x1).for_each(|(x, a)| *x += f * (*x - a));
            }
        }
        let (mut i, mut j) = ([0.0; super::BORNES], [0.0; super::BORNES * super::BORNES]);
        for p in &mut self.poses {
            for (v, n) in p.v.iter_mut().zip(&p.noeuds) {
                *v = self.x[*n];
            }
        }
        for tour in 0..40 {
            // Ce qui manque a l'equilibre de chaque noeud, par les ecarts de ses voisins : un cable de cuivre a cote d'une base qui
            // prend des microamperes n'y laisse pas son arrondi.
            let mut a = a0.clone();
            let mut b: Vec<f64> = (0..nv).map(|l| self.b[l] - self.fuites[l] * x[l] - self.vif.ligne(l).map(|(c, p)| self.a[p] * (x[c] - x[l])).sum::<f64>()).collect();
            for (i, j, m, _) in &self.m {
                b[debut_b + i] += k * m * (x[debut_b + j] - self.x[debut_b + j]);
            }
            for (i, f) in self.flux.iter().enumerate() {
                b[debut_b + i] -= vieux(*f);
            }
            for c in &self.capas {
                let i = k * (c.c * if c.a == c.b { x[c.a] } else { x[c.a] - x[c.b] } - c.q.0) - vieux(c.q.1);
                b[c.a] -= i;
                if c.a != c.b {
                    b[c.b] += i;
                }
            }
            let mut tenu = false;
            for p in &mut self.poses {
                let n = p.noeuds.len();
                let mut u = [0.0; super::BORNES];
                p.noeuds.iter().zip(&mut u).for_each(|(k, u)| *u = x[*k]);
                tenu |= p.genre.retenir(&p.v, &mut u[..n], p.t, retient);
                p.v.copy_from_slice(&u[..n]);
                p.genre.courants(&u[..n], p.t, &mut i[..n], &mut j[..n * n]);
                for l in 0..n {
                    let mut c = i[l];
                    for m in 0..n {
                        a[p.places[l * n + m]] += j[l * n + m];
                        c += j[l * n + m] * (x[p.noeuds[m]] - u[m]);
                    }
                    b[p.noeuds[l]] -= c;
                }
                let (mut r, q, places, noeuds) = (0, &p.q, &p.places, &p.noeuds);
                p.genre.charges(&u[..n], p.t, |s, e, charge, c| {
                    let g = k * c;
                    let cst = k * (charge + c * ((x[noeuds[s]] - x[noeuds[e]]) - (u[s] - u[e])) - q[r].0) - vieux(q[r].1);
                    a[places[s * n + s]] += g;
                    a[places[e * n + e]] += g;
                    a[places[s * n + e]] -= g;
                    a[places[e * n + s]] -= g;
                    b[noeuds[s]] -= cst;
                    b[noeuds[e]] += cst;
                    r += 1;
                });
            }
            let intact = b.clone();
            let gardee = a.clone();
            if !self.vif.resoudre(&mut a, &mut b) {
                let mut p = self.vif.pleine(&gardee);
                b = intact;
                if !resoudre(&mut p, &mut b) {
                    return None;
                }
            }
            let mut ecart = 0.0f64;
            for (n, (x, d)) in x.iter_mut().zip(&b).enumerate() {
                *x += d;
                ecart = ecart.max(d.abs() / (1e-6 * x.abs() + 1e-3 * FIN * (self.haut[n] - self.bas[n]).max(x.abs()) + 0.02 * RIEN));
            }
            if self.poses.is_empty() || (!tenu && ecart < 1.0) {
                return x.iter().all(|x| x.is_finite()).then_some(x);
            }
            if tour > 12 && self.h > 1e-12 {
                return None;
            }
        }
        None
    }

    /// L'erreur de ce pas, sur ce qui est admis : ce qui le separe de l'elan des trois derniers.
    fn erreur(&self, x: &[f64], h: f64) -> f64 {
        let [.., (t2, x2), (t1, x1)] = &self.avant[..] else { return 0.0 };
        let (h1, h2) = (self.temps - t1, t1 - t2);
        let p = h * (h + h1) * (h + h1 + h2) / 6.0;
        let part = h * h * h / 12.0 / (p + h * h * h / 12.0);
        let mut pire = 0.0f64;
        for k in 0..x.len() {
            let x0 = self.x[k];
            let d1 = (x0 - x1[k]) / h1;
            let d2 = ((x0 - x1[k]) / h1 - (x1[k] - x2[k]) / h2) / (h1 + h2);
            let prevu = x0 + h * d1 + h * (h + h1) * d2;
            let admis = FIN * self.ampli(k).max((x[k] - x0).abs()) + 1e-6 * x[k].abs() + if self.vifs[k] < self.n { RIEN } else { 1e-3 * RIEN };
            pire = pire.max(part * (x[k] - prevu).abs() / admis);
        }
        pire
    }

    /// Un pas accepte ; rend sa duree.
    fn avance(&mut self, reste: f64) -> f64 {
        loop {
            let mut h = self.h.min(reste).min(LONG);
            if self.poses.iter().any(|p| matches!(&p.genre, Genre::Eclateur(e) if e.vif())) {
                h = h.min(1.5e-7);
            }
            let Some(x) = self.essai(h) else {
                self.repris += 1;
                if h < 1e-14 {
                    // Rien n'y fait : le circuit reste la ou il est.
                    self.temps += h;
                    self.pas += 1;
                    self.h = DEPART;
                    return h;
                }
                self.h = h / 8.0;
                self.lances = 0;
                self.avant.clear();
                continue;
            };
            let e = self.erreur(&x, h);
            // Une etincelle part a sa tension, pas bien au-dela.
            let trop = self.poses.iter().any(|p| matches!(&p.genre, Genre::Eclateur(e) if !e.vif() && (x[p.noeuds[0]] - x[p.noeuds[1]]).abs() > 1.05 * e.amorce));
            if (e > 3.0 || trop) && h > 1e-13 {
                self.repris += 1;
                self.h = h * if trop { 0.4 } else { (0.85 * e.powf(-1.0 / 3.0)).clamp(0.1, 0.7) };
                continue;
            }
            self.accepter(x, h);
            if h < 1e-13 && e > 3.0 {
                self.sursaut();
                return h;
            }
            if h >= self.h * 0.999 || e > 1.0 {
                self.h = h * if e > 0.0 { (0.9 * e.powf(-1.0 / 3.0)).clamp(0.4, 2.0) } else { 2.0 };
            }
            return h;
        }
    }

    fn accepter(&mut self, x: Vec<f64>, h: f64) {
        self.pas += 1;
        let euler = self.lances < 2;
        let k = if euler { 1.0 / h } else { 2.0 / h };
        let suite = |neuf: f64, (q, d): (f64, f64)| (neuf, k * (neuf - q) - if euler { 0.0 } else { d });
        let debut_b = self.rang[self.n..].first().copied().unwrap_or(x.len());
        let mut neufs = vec![0.0; self.nb];
        for (i, j, m, _) in &self.m {
            neufs[*i] += m * (x[debut_b + j] - self.x[debut_b + j]);
        }
        for (f, d) in self.flux.iter_mut().zip(&neufs) {
            *f = k * d - if euler { 0.0 } else { *f };
        }
        for c in &mut self.capas {
            let u = x[c.a] - if c.a == c.b { 0.0 } else { x[c.b] };
            c.q = suite(c.c * u, c.q);
        }
        let (mut i, mut j) = ([0.0; super::BORNES], [0.0; super::BORNES * super::BORNES]);
        let (mut choc, mut parti) = (false, false);
        for p in &mut self.poses {
            let n = p.noeuds.len();
            p.noeuds.iter().zip(&mut p.v).for_each(|(k, v)| *v = x[*k]);
            p.genre.courants(&p.v, p.t, &mut i[..n], &mut j[..n * n]);
            p.energie += h * i[..n].iter().zip(&p.v).map(|(i, v)| i * v).sum::<f64>();
            p.charge += h * i[..n].iter().fold(0.0f64, |m, i| m.max(i.abs()));
            let (mut r, q) = (0, &mut p.q);
            p.genre.charges(&p.v, p.t, |_, _, c, _| {
                q[r] = suite(c, q[r]);
                r += 1;
            });
            if let Genre::Eclateur(e) = &mut p.genre {
                let vif = e.vif();
                e.vieillir(p.v[0] - p.v[1], h);
                choc |= vif != e.vif();
                parti |= !vif && e.vif();
            }
        }
        // Les moments, par la meme methode des trapezes.
        let nv = x.len();
        let un = nv;
        let v = |x: &[f64], k: usize| if k == un { 1.0 } else { x[k] - self.base[k] };
        for i in 0..=nv {
            let (a, b) = (0.5 * h * v(&self.x, i), 0.5 * h * v(&x, i));
            let l = &mut self.moments[i * (nv + 1)..];
            for j in 0..=i {
                l[j] += a * v(&self.x, j) + b * v(&x, j);
            }
        }
        for k in 0..nv {
            // Les extremes s'oublient en deux mille pas.
            self.haut[k] = x[k].max(self.haut[k] - (self.haut[k] - x[k]) * 5e-4);
            self.bas[k] = x[k].min(self.bas[k] + (x[k] - self.bas[k]) * 5e-4);
        }
        // Des pas longs ou rien ne bouge plus que le calcul n'est fin.
        let calme = h > 1e-3 && self.x.iter().zip(&x).all(|(a, b)| (a - b).abs() < 3e-6 * a.abs() + 0.1 * RIEN);
        self.calmes = if calme { self.calmes + 1 } else { 0 };
        // La methode des trapezes laisse trembler ce qui va plus vite que ses pas : un pas d'Euler l'eteint.
        let tremble = matches!(&self.avant[..], [(_, x2), (_, x1)] if (0..nv).any(|k| {
            let (a, b, c) = (x[k] - self.x[k], self.x[k] - x1[k], x1[k] - x2[k]);
            a.abs() > 0.01 * RIEN && a * b < 0.0 && b * c < 0.0 && (a + b).abs() < 0.5 * a.abs()
        }));
        for (k, (s, q)) in self.sommes.iter_mut().enumerate() {
            let (a, b) = (self.x[k], x[k]);
            *s += 0.5 * h * (a + b);
            *q += 0.5 * h * (a * a + b * b);
        }
        self.avant.push((self.temps, std::mem::replace(&mut self.x, x)));
        if self.avant.len() > 2 {
            self.avant.remove(0);
        }
        self.temps += h;
        self.lances = if tremble { 1 } else { self.lances + 1 };
        if self.trace.len() >= 600 {
            self.trace.pop_front();
        }
        self.trace.push_back((self.temps, self.x.clone()));
        if parti {
            self.coups += 1;
            self.sonne.clear();
        }
        if self.coups > 0 && self.sonne.len() < 3000 {
            self.sonne.push((self.temps, self.x.clone()));
        }
        if choc {
            self.sursaut();
        }
    }

    /// Le circuit repasse-t-il par ou il est deja passe ? Rend vrai quand un tour entier est mesure.
    fn repete(&mut self) -> bool {
        if self.pas % 400 == 0 && self.mesure.is_none() {
            let g = (0..self.x.len()).filter(|k| self.vifs[*k] < self.n).max_by(|a, b| self.ampli(*a).total_cmp(&self.ampli(*b))).unwrap_or(0);
            if self.ampli(g) > 1.2 * self.ampli(self.guide) {
                self.guide = g;
                self.passages.clear();
            }
        }
        if let Some(m) = &mut self.mesure {
            m.2.push((self.temps, self.x.clone()));
        }
        // Une etincelle marque le tour, s'il y en a ; sinon, le passage du guide par son milieu.
        let passe = if self.coups > 0 { (self.sonne.len() == 1).then(|| (self.temps, self.sommes.clone())) } else { self.au_milieu() };
        let Some((t, sommes)) = passe else { return false };
        if let Some((tours, reste, trace)) = &mut self.mesure {
            *reste -= 1;
            if *reste > 0 {
                return false;
            }
            // Le tour est fait : il se referme sur son premier instant.
            let (t0, trace) = (trace[0].0, std::mem::take(trace));
            let _ = tours;
            self.regime = Some(Regime { periode: self.temps - t0, trace });
            self.mesure = None;
            return true;
        }
        let mut ecarts = [f64::INFINITY; TOURS];
        let l: Vec<&Passage> = self.passages.iter().rev().collect();
        for (k, e) in ecarts.iter_mut().enumerate() {
            let (Some(p), Some(q)) = (l.get(k), l.get(2 * k + 1)) else { break };
            let (d1, d2) = (t - p.t, p.t - q.t);
            *e = (d1 / d2 - 1.0).abs();
            for (i, x) in sommes.iter().enumerate() {
                let (m1, m2) = ((x.0 - p.sommes[i].0) / d1, (p.sommes[i].0 - q.sommes[i].0) / d2);
                let (r1, r2) = ((x.1 - p.sommes[i].1) / d1 - m1 * m1, (p.sommes[i].1 - q.sommes[i].1) / d2 - m2 * m2);
                let fort = 2.0 * self.ampli(i) + if self.vifs[i] < self.n { 50.0 * RIEN } else { RIEN };
                *e = e.max(((m1 - m2).abs() + (r1.max(0.0).sqrt() - r2.max(0.0).sqrt()).abs()) / fort);
            }
        }
        // Un tour vaut `k` passages si l'ecart est petit, et si ce qui reste a parcourir l'est aussi. Ce qui bat de lui-meme grandit
        // jusqu'a ce que ses transistors le bornent, a des dizaines de millivolts : moins que cela, c'est un tintement qui s'eteint.
        let efficace = self.passages.last().map_or(0.0, |p| {
            let ((s0, q0), (s1, q1)) = (p.sommes[self.guide], sommes[self.guide]);
            ((q1 - q0) / (t - p.t) - ((s1 - s0) / (t - p.t)).powi(2)).max(0.0).sqrt()
        });
        let tinte = self.coups == 0 && efficace < TINTE.max(0.02 * self.ampli(self.guide));
        let derniers = |k: usize| self.passages.iter().rev().step_by(k + 1).take(3).map(move |p| p.ecarts[k]);
        let tours = (0..TOURS).filter(|_| !tinte && !self.meurt(t, sommes[self.guide])).find(|k| {
            let l: Vec<f64> = derniers(*k).collect();
            if ecarts[*k] > 3e-3 || l.len() < 3 || l.iter().any(|e| *e > 1e-2) {
                return false;
            }
            let r = (ecarts[*k] / l[2].max(1e-12)).cbrt();
            l.iter().all(|e| *e < 3e-4) || r < 0.995 && ecarts[*k] * r / (1.0 - r) < 0.02
        });
        // Le grain des pas fait trembler un tour d'un ou deux pour cent, et s'efface sur plusieurs : deux tours se ressemblent parfois
        // mieux qu'un seul. Le vrai tour est le plus court qui se repete, a quatre pour cent pres.
        let tours = tours.map(|k| (0..k).find(|d| (k + 1) % (d + 1) == 0 && ecarts[*d] < 0.04 && derniers(*d).all(|e| e < 0.04)).unwrap_or(k));
        self.tours += 1;
        self.passages.push(Passage { t, sommes, ecarts });
        if self.passages.len() > (2 * TOURS).max(DERIVE + REMOUS) {
            self.passages.remove(0);
        }
        if tours.is_none() && self.coups == 0 && self.mesure.is_none() && !self.franc && self.passages.len() >= DERIVE + REMOUS {
            self.bondir();
            // Au bout de soixante bonds, ce qui reste a venir ne compte plus : il bat ainsi.
            if self.bonds > 60 && self.ancien.is_some() {
                self.bonds = 50;
                self.regime = self.ancien.take();
                return true;
            }
        } else if let Some(k) = tours {
            self.mesurer();
            self.mesure = Some((k + 1, k + 1, vec![(self.temps, self.x.clone())]));
        }
        false
    }
    /// Son amplitude va-t-elle vers rien ? Ses trois dernieres mesures disent ou elle s'arretera (Aitken).
    fn meurt(&self, t: f64, sommes: (f64, f64)) -> bool {
        let n = (self.passages.len() / 3).min(4);
        if self.coups > 0 || n == 0 {
            return false;
        }
        let l = &self.passages;
        let bouts: Vec<(f64, (f64, f64))> = (0..4).map(|k| if k == 0 { (t, sommes) } else { (l[l.len() - k * n].t, l[l.len() - k * n].sommes[self.guide]) }).collect();
        let e: Vec<f64> = bouts.windows(2).map(|b| {
            let d = b[0].0 - b[1].0;
            ((b[0].1.1 - b[1].1.1) / d - ((b[0].1.0 - b[1].1.0) / d).powi(2)).max(0.0).sqrt()
        }).collect();
        let (d1, d2) = (e[1] - e[2], e[0] - e[1]);
        d2 < -3e-5 * n as f64 * e[0] && d1 < 0.0 && (d2 <= d1 || e[0] - d2 * d2 / (d2 - d1) < 0.5 * e[0])
    }
    /// Ce qui bat vite et derive lentement : quand la derive est reguliere, on avance de beaucoup de tours d'un coup.
    fn bondir(&mut self) {
        let l = &self.passages[self.passages.len() - DERIVE..];
        let (a, m, b) = (&l[0], &l[DERIVE / 2], &l[DERIVE - 1]);
        let (d1, d2) = (m.t - a.t, b.t - m.t);
        let tour = (b.t - a.t) / (DERIVE - 1) as f64;
        let moyenne = |p: &Passage, q: &Passage, d: f64, i: usize| (q.sommes[i].0 - p.sommes[i].0) / d;
        // (De milieu a milieu, il y a la moitie de ces tours.)
        let derive: Vec<f64> = (0..self.x.len()).map(|i| (moyenne(m, b, d2, i) - moyenne(a, m, d1, i)) / (0.5 * (b.t - a.t)) * tour).collect();
        let fort = |volts: bool| (0..self.x.len()).filter(|k| (self.vifs[*k] < self.n) == volts).map(|k| self.ampli(k)).fold(0.0, f64::max);
        let forts = [fort(false), fort(true)];
        let part = |i: usize| derive[i].abs() / (self.ampli(i).max(0.1 * forts[(self.vifs[i] < self.n) as usize]) + RIEN);
        let Some(pire) = (0..self.x.len()).max_by(|i, j| part(*i).total_cmp(&part(*j))) else { return };
        // Une vraie derive va du meme pas d'un tiers a l'autre ; sinon, ce n'est que le grain du calcul.
        let tiers: Vec<f64> = (0..3).map(|k| (&l[k * (DERIVE / 3)], &l[(k + 1) * (DERIVE / 3)])).map(|(p, q)| moyenne(p, q, q.t - p.t, pire)).collect();
        let (e1, e2) = (tiers[1] - tiers[0], tiers[2] - tiers[1]);
        if (e1 - e2).abs() > 0.3 * (e1 + e2).abs() {
            return;
        }
        // Ce qui grandit ou s'eteint suit sa pente, d'un sixieme au plus par bond.
        let g = self.guide;
        let ampleur = |p: &Passage, q: &Passage, d: f64| ((q.sommes[g].1 - p.sommes[g].1) / d - moyenne(p, q, d, g).powi(2)).max(0.0).sqrt();
        let (r1, r2) = (ampleur(a, m, m.t - a.t), ampleur(m, b, b.t - m.t));
        let change = (r2 / r1.max(1e-30)).ln() / (0.5 * (DERIVE - 1) as f64);
        if !change.is_finite() {
            return;
        }
        if change < 0.0 && r2 < TINTE {
            // Un tintement qui s'eteint n'apprend rien : on le coupe, et le circuit reprend ses grands pas.
            for i in 0..self.x.len() {
                self.x[i] = moyenne(m, b, d2, i);
            }
            self.repartir_de_la();
            return;
        }
        // En attendant qu'il se fixe, voila deja comment il bat.
        let mut provisoire = None;
        if change.abs() < 5e-3 {
            let debut = l[DERIVE - 2].t;
            let periode = b.t - debut;
            let trace = self.trace.iter().filter(|p| p.0 >= debut && p.0 <= b.t).cloned().collect::<Vec<_>>();
            if trace.len() > 8 {
                provisoire = Some(Regime { periode, trace });
            }
        }
        // Le bond grandit tant que la derive faiblit sans se retourner.
        let (avant, vieille) = &self.bond;
        let elan = match vieille.get(pire) {
            Some(d) if *avant > 0.0 => if d * derive[pire] < 0.0 || derive[pire].abs() > 1.2 * d.abs() { (avant / 3.0).max(10.0) } else { avant * 2.0 },
            _ => 20.0,
        };
        let douceur = 0.05 / part(pire).max(1e-30);
        self.ancien = provisoire.or(self.ancien.take());
        let n = elan.min(douceur).min(0.15 / change.abs().max(1e-30)).min((self.borne - self.temps) / tour - 1.0).floor();
        if n < 8.0 {
            return;
        }
        for (i, d) in derive.iter().enumerate() {
            let milieu = moyenne(m, b, d2, i);
            self.x[i] = milieu + (self.x[i] - milieu) * (n * change).exp() + n * d;
        }
        let (haut, bas) = (self.haut.clone(), self.bas.clone());
        self.repartir_de_la();
        for (i, d) in derive.iter().enumerate() {
            (self.haut[i], self.bas[i]) = (haut[i] + n * d, bas[i] + n * d);
        }
        self.temps += n * tour;
        self.debut += n * tour;
        self.bond = (n, derive);
        self.bonds += 1;
    }
    /// Le guide vient-il de passer par son milieu, en montant ? L'instant, et ce que valaient les sommes.
    fn au_milieu(&self) -> Option<(f64, Vec<(f64, f64)>)> {
        let [.., (t2, x2), (t1, x1)] = &self.avant[..] else { return None };
        let g = self.guide;
        let niveau = 0.5 * (self.haut[g] + self.bas[g]);
        if self.ampli(g) < 20.0 * RIEN || !(x1[g] < niveau && self.x[g] >= niveau) {
            return None;
        }
        // Sur la parabole des trois derniers points.
        let (h, h2) = (self.temps - t1, t1 - t2);
        let en = |k: usize, s: f64| {
            let d1 = (self.x[k] - x1[k]) / h;
            let d2 = (d1 - (x1[k] - x2[k]) / h2) / (h + h2);
            x1[k] + s * d1 + s * (s - h) * d2
        };
        let (mut a, mut b) = (0.0, h);
        for _ in 0..40 {
            let m = 0.5 * (a + b);
            if en(g, m) < niveau { a = m } else { b = m }
        }
        // Le bout de pas qui suit cet instant se retire des sommes.
        let reste = self.temps - t1 - a;
        let sommes = self.sommes.iter().enumerate().map(|(k, (s, q))| {
            let (u, v) = (en(k, a), self.x[k]);
            (s - 0.5 * reste * (u + v), q - 0.5 * reste * (u * u + v * v))
        }).collect();
        Some((t1 + a, sommes))
    }
    fn mesurer(&mut self) {
        self.debut = self.temps;
        self.base.clone_from(&self.x);
        self.moments.fill(0.0);
        self.poses.iter_mut().for_each(|p| (p.energie, p.charge) = (0.0, 0.0));
    }

    /// Fait passer `dt` secondes, en `max` pas au plus. Un circuit trop vif pour les faire tous vit plus lentement que le monde,
    /// jusqu'a ce qu'il se repete ; ses puissances sont celles du temps qu'il a vecu.
    pub fn avancer(&mut self, dt: f64, max: usize) -> Bilan {
        if self.regime.is_some() {
            return self.fige.clone();
        }
        if self.mesure.is_none() {
            self.mesurer();
        }
        let (fin, depart) = (self.temps + dt, self.pas);
        self.borne = fin;
        let mut fige = false;
        while self.temps < fin * (1.0 - 1e-14) - 1e-15 && self.pas - depart < max {
            self.avance(fin - self.temps);
            if self.repete() {
                fige = true;
                break;
            }
            // Le calme s'installe : est-ce un vrai repos ?
            if CALMES.get(self.secousses).is_some_and(|h| self.h > *h) {
                self.secousses += 1;
                self.deloge();
            }
        }
        let b = self.bilan();
        if !fige && self.pas - depart >= max {
            // Il bat si vite que ses grosses charges mettraient des heures a se faire : on l'y mene tout droit.
            // (Une seule fois, et seulement s'il en repart : un oscillateur lent peut avoir un repos qui tient.)
            self.peine += self.pas - depart;
            if self.peine >= 3000 && (40..1_000_000).contains(&self.tours) {
                self.tours = 1_000_000;
                let garde = self.clone();
                if !self.au_repos() {
                    *self = garde;
                }
            }
        }
        if fige {
            self.fige = b.clone();
        } else if self.immobile() {
            if self.secousses < 2 * CALMES.len() {
                self.secousses += 1;
                if self.deloge() {
                    return b;
                }
            }
            self.regime = Some(Regime { periode: 0.0, trace: vec![(self.temps, self.x.clone())] });
            self.mesurer();
            self.avance(1e-3);
            self.fige = self.bilan();
            return self.fige.clone();
        }
        b
    }
    /// Plus rien ne bouge, et rien ne bougera d'ici dix secondes.
    fn immobile(&self) -> bool {
        let [.., (t1, x1)] = &self.avant[..] else { return false };
        let h = self.temps - t1;
        h > 1e-4 && (self.calmes > 20 || self.x.iter().zip(x1).enumerate().all(|(k, (a, b))| (a - b).abs() / h * 10.0 < 1e-3 * a.abs() + if self.vifs[k] < self.n { 20.0 * RIEN } else { RIEN }))
    }

    /// La part de chaque inconnue vive dans toutes les autres.
    fn parts(&self) -> Vec<Vec<(usize, f64)>> {
        let nv = self.x.len();
        let taille = self.n + self.nb;
        let mut l = vec![Vec::new(); taille];
        let mut colonne = |k: usize, mut b: Vec<f64>| {
            self.entier.remonter(&self.a_entier, &mut b);
            for (i, x) in b.into_iter().enumerate().filter(|x| x.1 != 0.0) {
                l[i].push((k, x));
            }
        };
        if nv < taille {
            for (k, q) in self.vifs.iter().enumerate() {
                let mut b = vec![0.0; taille];
                b[*q] = 1.0;
                colonne(k, b);
            }
        } else {
            (0..nv).for_each(|k| l[k].push((k, 1.0)));
        }
        l
    }
    /// Ses puissances, sur ce qu'il vient de vivre.
    pub fn bilan(&self) -> Bilan {
        let duree = (self.temps - self.debut).max(1e-30);
        let nv = self.x.len();
        let parts = self.parts();
        let m = |i: usize, j: usize| self.moments[i.max(j) * (nv + 1) + i.min(j)] / duree;
        let moments = parts.iter().map(|l| (0..=nv).map(|j| l.iter().map(|(i, p)| p * m(*i, j)).sum()).collect()).collect();
        Bilan { duree, base: self.toutes(&self.base), parts, moments, puissances: self.poses.iter().map(|p| p.energie / duree).collect(), courants: self.poses.iter().map(|p| p.charge / duree).collect() }
    }
    /// Toutes les inconnues du circuit, quand les vives valent `x`.
    pub fn toutes(&self, x: &[f64]) -> Vec<f64> {
        let mut b = self.b_entier.clone();
        self.vifs.iter().zip(x).for_each(|(k, x)| b[*k] = *x);
        self.entier.remonter(&self.a_entier, &mut b);
        b
    }
    /// Ce que ses composants font en moyenne quand une onde les secoue autour de ces tensions : de chacun, ses courants moyens, sa
    /// pente moyenne, et son courant au rythme de l'onde.
    fn secoues(&self, x: &[f64], u: &[Cx], part: f64) -> Vec<(Vec<f64>, Vec<f64>, Vec<Cx>)> {
        const TOUR: usize = 16;
        self.poses.iter().map(|p| {
            let n = p.noeuds.len();
            let (mut im, mut jm, mut i1) = (vec![0.0; n], vec![0.0; n * n], vec![Cx::default(); n]);
            let (mut i, mut j, mut v) = (vec![0.0; n], vec![0.0; n * n], vec![0.0; n]);
            for k in 0..TOUR {
                let (s, c) = (k as f64 / TOUR as f64 * std::f64::consts::TAU).sin_cos();
                for (v, q) in v.iter_mut().zip(&p.noeuds) {
                    *v = x[*q] + part * (u[*q].0 * c - u[*q].1 * s);
                }
                p.genre.courants(&v, p.t, &mut i, &mut j);
                for a in 0..n {
                    im[a] += i[a] / TOUR as f64;
                    i1[a] = i1[a].plus(Cx(2.0 * i[a] * c / TOUR as f64, -2.0 * i[a] * s / TOUR as f64));
                }
                jm.iter_mut().zip(&j).for_each(|(m, j)| *m += j / TOUR as f64);
            }
            (im, jm, i1)
        }).collect()
    }
    /// Le circuit autour de `x`, pour un petit signal : G + s C, s'il varie comme e^(s t).
    fn deux(&self, x: &[f64], pentes: &[(Vec<f64>, Vec<f64>, Vec<Cx>)]) -> (Vec<f64>, Vec<f64>) {
        let nv = x.len();
        let (mut g, mut c) = (self.vif.pleine(&self.a), vec![0.0; nv * nv]);
        let debut_b = self.rang[self.n..].first().copied().unwrap_or(nv);
        let mut charge = |a: usize, b: usize, f: f64| {
            c[a * nv + a] += f;
            if a != b {
                c[b * nv + b] += f;
                c[a * nv + b] -= f;
                c[b * nv + a] -= f;
            }
        };
        self.capas.iter().for_each(|c| charge(c.a, c.b, c.c));
        for p in &self.poses {
            let v: Vec<f64> = p.noeuds.iter().map(|k| x[*k]).collect();
            p.genre.charges(&v, p.t, |a, b, _, c| charge(p.noeuds[a], p.noeuds[b], c));
        }
        for (i, j, h, _) in &self.m {
            c[(debut_b + i) * nv + debut_b + j] -= h;
        }
        for (p, (_, j, _)) in self.poses.iter().zip(pentes) {
            let n = p.noeuds.len();
            for a in 0..n {
                for b in 0..n {
                    g[p.noeuds[a] * nv + p.noeuds[b]] += j[a * n + b];
                }
            }
        }
        (g, c)
    }
    /// Les equations d'un petit signal a cette frequence, autour de `x`. `pertes` : ce qu'y devient chaque bobine.
    fn matrice(&self, x: &[f64], f: f64, pentes: &[(Vec<f64>, Vec<f64>, Vec<Cx>)], pertes: &[Freine]) -> Vec<Cx> {
        let nv = x.len();
        let w = std::f64::consts::TAU * f;
        let (g, c) = self.deux(x, pentes);
        let mut m: Vec<Cx> = g.into_iter().zip(c).map(|(g, c)| Cx(g, w * c)).collect();
        let debut_b = self.rang[self.n..].first().copied().unwrap_or(nv);
        for (i, j, h, _) in &self.m {
            // Deux bobines d'un meme noyau en souffrent ensemble.
            let part = |k: &usize| pertes.get(*k).map_or(Cx(1.0, 0.0), |p| p.1);
            let q = if i == j { part(i) } else { part(i).fois(part(j)).racine() };
            let p = &mut m[(debut_b + i) * nv + debut_b + j];
            *p = p.moins(q.moins(Cx(1.0, 0.0)).fois(Cx(0.0, w * h)));
        }
        for (k, (r, _)) in pertes.iter().enumerate() {
            m[(debut_b + k) * nv + debut_b + k].0 -= r;
        }
        m
    }
    /// Au repos, ce circuit tient-il vraiment ? Sinon, le plus petit bruit l'en deloge : le mouvement qui grandit le plus vite recoit
    /// quelques centiemes de volt.
    fn deloge(&mut self) -> bool {
        let nv = self.x.len();
        if self.poses.is_empty() || nv > 220 {
            return false;
        }
        let rien = vec![Cx::default(); nv];
        let (g, c) = self.deux(&self.x, &self.secoues(&self.x, &rien, 0.0));
        // C s x = - G x : les valeurs propres de G^-1 C sont les - 1/s.
        let mut m = c.clone();
        if !crate::systeme::diviser(&mut g.clone(), &mut m, nv) {
            return false;
        }
        let Some(l) = crate::systeme::valeurs_propres(&mut m, nv) else { return false };
        // Celui qui grandit le plus vite, s'il compte : plus d'un centieme par tour, ou d'un par seconde.
        // (Les plus rapides ne sont que le bruit du calcul : aucun de ces circuits ne bat a dix milliards de tours.)
        let fort = l.iter().fold(0.0f64, |m, x| m.max(x.0.hypot(x.1)));
        let pire = l.iter().filter(|m| m.0 < 0.0 && m.0.hypot(m.1) > (1e-13 * fort).max(1e-11)).map(|(a, b)| {
            let q = a * a + b * b;
            (-a / q, b / q)
        }).filter(|s| s.0 > 1.0 && s.0 > 1e-4 * s.1.abs()).max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((croit, tourne)) = pire else { return false };
        // Sa forme : l'iteration inverse, tout pres de lui.
        let s = Cx(croit * 1.0001, tourne);
        let mut v: Vec<Cx> = (0..nv).map(|k| Cx(1.0 + 0.3 * (k as f64 * 1.7).sin(), 0.0)).collect();
        for _ in 0..3 {
            let mut m: Vec<Cx> = g.iter().zip(&c).map(|(g, c)| Cx(g + s.0 * c, s.1 * c)).collect();
            if !ondes::resoudre(&mut m, &mut v) {
                return false;
            }
            let grand = v.iter().take(nv).fold(0.0f64, |m, x| m.max(x.grand())).max(1e-300);
            v.iter_mut().for_each(|x| *x = Cx(x.0 / grand, x.1 / grand));
        }
        let volts = (0..nv).filter(|k| self.vifs[*k] < self.n).fold(1e-12f64, |m, k| m.max(v[k].grand()));
        for (x, v) in self.x.iter_mut().zip(&v) {
            *x += 0.03 * v.0 / volts;
        }
        self.repartir_de_la();
        self.h = (0.02 / croit.hypot(tourne)).min(1e-3);
        true
    }
    /// L'equilibre le plus proche, meme s'il ne tient pas : de grands pas d'Euler, qui etouffent tout ce qui bat.
    fn au_repos(&mut self) -> bool {
        let (mut h, mut rates) = (1e-5, 0);
        // (Sans pas a tenir, chaque essai prend tous les tours qu'il lui faut.)
        self.h = 0.0;
        while h < 30.0 {
            self.lances = 0;
            self.avant.clear();
            match self.essai(h) {
                Some(x) => {
                    self.x = x;
                    self.repartir_de_la();
                    h *= 2.0;
                }
                None if rates < 60 => {
                    rates += 1;
                    h /= 4.0;
                }
                None => return false,
            }
        }
        self.sursaut();
        self.deloge()
    }
    /// Les charges et les flux suivent des tensions que l'on vient de changer.
    fn repartir_de_la(&mut self) {
        for c in &mut self.capas {
            c.q = (c.c * (self.x[c.a] - if c.a == c.b { 0.0 } else { self.x[c.b] }), 0.0);
        }
        for p in &mut self.poses {
            p.noeuds.iter().zip(&mut p.v).for_each(|(k, v)| *v = self.x[*k]);
            let (mut r, q) = (0, &mut p.q);
            p.genre.charges(&p.v, p.t, |_, _, c, _| {
                q[r] = (c, 0.0);
                r += 1;
            });
        }
        self.haut.clone_from(&self.x);
        self.bas.clone_from(&self.x);
        self.passages.clear();
        (self.lances, self.calmes) = (0, 0);
        self.avant.clear();
    }
    /// Ce second membre dans le grand systeme (parts reelle et imaginaire), et dans le petit.
    fn exciter(&self, exc: &[(usize, Cx)]) -> ([Vec<f64>; 2], Vec<Cx>) {
        let l = [|c: &Cx| c.0, |c: &Cx| c.1].map(|part| {
            let mut b = vec![0.0; self.n + self.nb];
            exc.iter().for_each(|(k, e)| b[*k] += part(e));
            self.entier.reduire(&self.a_entier, &mut b);
            b
        });
        let vif = self.vifs.iter().map(|k| Cx(l[0][*k], l[1][*k])).collect();
        (l, vif)
    }
    /// Du petit systeme au grand, sous ce second membre.
    fn etendre(&self, mut l: [Vec<f64>; 2], u: &[Cx]) -> Vec<Cx> {
        for (k, x) in self.vifs.iter().zip(u) {
            (l[0][*k], l[1][*k]) = (x.0, x.1);
        }
        l.iter_mut().for_each(|b| self.entier.remonter(&self.a_entier, b));
        let [a, b] = l;
        a.into_iter().zip(b).map(|(a, b)| Cx(a, b)).collect()
    }
    /// Un petit signal de cette frequence, quand le circuit est au repos : `exc`, des tensions dans le fil d'une bobine (n + son
    /// rang) ou des courants dans un noeud. Rend l'amplitude de toutes ses inconnues.
    pub fn petit(&self, f: f64, exc: &[(usize, Cx)], pertes: &[Freine]) -> Option<Vec<Cx>> {
        let rien = vec![Cx::default(); self.x.len()];
        let mut m = self.matrice(&self.x, f, &self.secoues(&self.x, &rien, 0.0), pertes);
        let (plein, mut b) = self.exciter(exc);
        ondes::resoudre(&mut m, &mut b).then(|| self.etendre(plein, &b))
    }
    /// Ce qu'une onde fait a un circuit au repos : l'amplitude de ses inconnues au rythme de l'onde, et au rythme d'une voix qui la
    /// moderait tout entiere. L'onde et ce qu'elle deplace se cherchent ensemble : ses composants, secoues, redressent une part
    /// de ce qu'ils recoivent, et cette part change leur repos.
    pub fn detecter(&self, f: f64, exc: &[(usize, Cx)], pertes: &[Freine], voix: &[Freine]) -> Option<(Vec<Cx>, Vec<Cx>)> {
        let nv = self.x.len();
        let (plein, e) = self.exciter(exc);
        let (mut x, mut u) = (self.x.clone(), vec![Cx::default(); nv]);
        for tour in 0..200 {
            let s = self.secoues(&x, &u, 1.0);
            // L'onde : chaque composant y repond par sa pente moyenne, et par ce que sa courbe y ajoute.
            let mut m = self.matrice(&x, f, &s, pertes);
            let mut b = e.clone();
            for (p, (_, j, i1)) in self.poses.iter().zip(&s) {
                let n = p.noeuds.len();
                for a in 0..n {
                    let droit = (0..n).fold(Cx::default(), |c, k| c.plus(Cx(j[a * n + k] * u[p.noeuds[k]].0, j[a * n + k] * u[p.noeuds[k]].1)));
                    b[p.noeuds[a]] = b[p.noeuds[a]].plus(droit).moins(i1[a]);
                }
            }
            if !ondes::resoudre(&mut m, &mut b) {
                return None;
            }
            // Le repos, une fois secoue : ses charges et ses bobines y vont a pas de plus en plus longs.
            let mut a0 = self.a.clone();
            let mut b0 = self.b.clone();
            let lent = 10.0 * 0.85f64.powi(tour);
            for c in &self.capas {
                let (g, i) = (lent * c.c, lent * c.c * (x[c.a] - if c.a == c.b { 0.0 } else { x[c.b] }));
                a0[c.places[0]] += g;
                b0[c.a] += i;
                if c.a != c.b {
                    a0[c.places[1]] -= g;
                    a0[c.places[2]] -= g;
                    a0[c.places[3]] += g;
                    b0[c.b] -= i;
                }
            }
            let debut_b = self.rang[self.n..].first().copied().unwrap_or(nv);
            for (i, j, m, p) in &self.m {
                a0[*p] -= lent * m;
                b0[debut_b + i] -= lent * m * x[debut_b + j];
            }
            for (p, (i, j, _)) in self.poses.iter().zip(&s) {
                let n = p.noeuds.len();
                for a in 0..n {
                    let mut c = i[a];
                    for k in 0..n {
                        a0[p.places[a * n + k]] += j[a * n + k];
                        c -= j[a * n + k] * x[p.noeuds[k]];
                    }
                    b0[p.noeuds[a]] -= c;
                }
            }
            if !self.vif.resoudre(&mut a0, &mut b0) {
                return None;
            }
            // Vers la solution, sans enjamber une exponentielle : le pas se compte sur ce que voit chaque composant.
            let (mut bond, mut crete) = (0.0f64, 0.0f64);
            for p in &self.poses {
                let z = p.noeuds[0];
                for q in &p.noeuds[1..] {
                    crete = crete.max(u[*q].moins(u[z]).grand() + (x[*q] - x[z]).abs());
                    bond = bond.max(b[*q].moins(u[*q]).moins(b[z].moins(u[z])).grand() + (b0[*q] - x[*q] - b0[z] + x[z]).abs());
                }
            }
            let k = ((0.02 + 0.15 * crete) / bond.max(1e-30)).min(0.7 * 0.985f64.powi(tour));
            for q in 0..nv {
                let d = b[q].moins(u[q]);
                u[q] = u[q].plus(Cx(k * d.0, k * d.1));
                x[q] += (b0[q] - x[q]) * k;
            }
            if bond < 1e-4 * crete + 1e-9 && lent < 0.1 {
                break;
            }
        }
        // La voix : ce que les composants redressent de plus quand l'onde grandit.
        let (plus, moins, s) = (self.secoues(&x, &u, 1.02), self.secoues(&x, &u, 0.98), self.secoues(&x, &u, 1.0));
        let mut m = self.matrice(&x, TON, &s, voix);
        let mut b = vec![Cx::default(); nv];
        for (p, (a, c)) in self.poses.iter().zip(plus.iter().zip(&moins)) {
            for (k, q) in p.noeuds.iter().enumerate() {
                b[*q].0 -= (a.0[k] - c.0[k]) / 0.04;
            }
        }
        ondes::resoudre(&mut m, &mut b).then(|| (self.etendre(plein, &u), self.etendre([vec![0.0; self.n + self.nb], vec![0.0; self.n + self.nb]], &b)))
    }
    /// L'amplitude de cette onde sur le composant qui en voit le plus (V).
    pub fn sur_les_composants(&self, u: &[Cx]) -> f64 {
        self.poses.iter().filter(|p| !matches!(p.genre, Genre::Eclateur(_))).flat_map(|p| p.noeuds.iter().map(|k| u[self.vifs[*k]].moins(u[self.vifs[p.noeuds[0]]]).grand())).fold(0.0, f64::max)
    }
    /// Change la conductance d'un fil, entre deux noeuds deja relies, et repart.
    pub fn serrer(&mut self, a: usize, b: usize, dg: f64) {
        let mut l = self.recu.0.clone();
        for (x, y, g) in [(a, a, dg), (b, b, dg), (a, b, -dg), (b, a, -dg)] {
            if let Some(e) = l.a.iter_mut().find(|e| (e.0, e.1) == (x, y)) {
                e.2 += g;
            }
        }
        self.poser(&l);
        self.reveiller(false);
    }
    /// Ajoute une tension dans le fil de ces bobines (n + leur rang), ou un courant dans ces noeuds, et repart.
    pub fn pousser(&mut self, l: &[(usize, f64)]) {
        let mut b = vec![0.0; self.n + self.nb];
        l.iter().for_each(|(k, v)| b[*k] += v);
        self.entier.reduire(&self.a_entier, &mut b);
        self.b_entier.iter_mut().zip(&b).for_each(|(x, y)| *x += y);
        self.b = self.vifs.iter().map(|k| self.b_entier[*k]).collect();
        self.reveiller(false);
    }
    /// Combien d'etincelles sont parties depuis le debut, et ce que valait chaque inconnue vive depuis la derniere.
    pub fn etincelles(&self) -> (usize, &[(f64, Vec<f64>)]) {
        (self.coups, &self.sonne)
    }
    /// Le rang vif d'une inconnue du circuit.
    pub fn vive(&self, k: usize) -> Option<usize> {
        Some(self.rang[k]).filter(|r| *r != usize::MAX)
    }
    /// De combien cette inconnue bouge en un tour, a l'instant (de creux a crete).
    pub fn bouge(&self, v: usize) -> f64 {
        let l: Box<dyn Iterator<Item = &(f64, Vec<f64>)>> = match (&self.regime, self.chante()) {
            (Some(r), _) => Box::new(r.trace.iter()),
            (None, Some(r)) => Box::new(self.trace.iter().filter(move |p| p.0 >= self.temps - 1.05 * r.periode)),
            _ => Box::new(self.trace.iter()),
        };
        let (b, h) = l.fold((f64::INFINITY, f64::NEG_INFINITY), |a, (_, x)| (a.0.min(x[v]), a.1.max(x[v])));
        h - b
    }
    /// Les derniers instants, ou un tour du regime.
    pub fn onde(&self) -> Vec<(f64, Vec<f64>)> {
        self.chante().map_or_else(|| self.trace.iter().cloned().collect(), |r| r.trace.clone())
    }
}
