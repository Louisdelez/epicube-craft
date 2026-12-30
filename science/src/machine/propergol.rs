//! Les moteurs a propergol solide : un bloc qui brule par toutes les surfaces que son dessin laisse libres, une chambre qui tient
//! la pression ou qui creve, et ce qui l'etrangle avant la sortie. Rien n'est regle : la poussee vient de la forme.
//!
//! La surface recule d'autant plus vite que la pression est haute (Vieille) ; la pression est celle ou le col laisse passer tout ce
//! qui brule ; la detente dans l'evasement fait le reste (Sutton, *Rocket Propulsion Elements*). Au-dela du col les gaz vont plus
//! vite que le son : le dehors ne remonte pas jusqu'a la chambre.
use super::*;
use crate::grille::Grille;
use crate::matieres::Propulsif;
use std::collections::{BinaryHeap, HashMap};

/// Ce qui se perd dans une vraie tuyere, et dans une vraie combustion.
const PERTES: f64 = 0.95;

/// Des gaz qui sortent d'une machine : d'ou, vers ou (dans sa grille), et la force qu'ils lui rendent, a l'oppose (N).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    pub ou: V3,
    pub bloc: P3,
    pub vers: V3,
    pub force: f64,
    /// Kilos par seconde, metres par seconde, kelvins, et la largeur de la sortie (m).
    pub debit: f64,
    pub vitesse: f64,
    pub chaud: f64,
    pub large: f64,
}

struct Case {
    /// Sa distance a la premiere surface qui brule (m).
    fond: f64,
    piece: P3,
    morceau: usize,
    tranche: usize,
}

struct Tuyere {
    sens: f64,
    ou: V3,
    bloc: P3,
    /// La plus petite section apres le bloc de propergol, et celle de la sortie (m2) ; l'angle dont elle s'ouvre.
    col: f64,
    sortie: f64,
    angle: f64,
}

pub struct Moteur {
    axe: usize,
    loi: Propulsif,
    densite: f64,
    cases: Vec<Case>,
    /// La section libre de chaque tranche avant le feu (m2).
    tranches: Vec<f64>,
    tuyeres: Vec<Tuyere>,
    /// Les pieces dont il est, et leur morceau de propergol.
    grains: Vec<(P3, usize)>,
    /// Ce que ses gaz lechent : la piece, le morceau, l'aire (m2), et ce qui y passe sur ce qui passe au col.
    parois: Vec<(P3, usize, f64, f64)>,
    /// Ce que la chambre tient avant de crever (Pa), et la piece qui cedera ; son volume (m3).
    pub tient: f64,
    faible: P3,
    libre: f64,
    /// De combien la surface a recule (m) ; zero : il attend. Et de combien elle peut reculer.
    pub recul: f64,
    epais: f64,
    /// Ce qui lui reste a bruler (kg).
    pub reste: f64,
    pub pression: f64,
    pub poussee: f64,
}

/// L'ordre d'une file de priorite sur des distances.
#[derive(PartialEq)]
struct Pres(f64, u32, u32);
impl Eq for Pres {}
impl PartialOrd for Pres {
    fn partial_cmp(&self, o: &Pres) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Pres {
    fn cmp(&self, o: &Pres) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

/// Le nombre de Mach ou une section vaut `e` fois le col, au-dela du son.
fn mach(e: f64, g: f64) -> f64 {
    let aire = |m: f64| (2.0 / (g + 1.0) * (1.0 + 0.5 * (g - 1.0) * m * m)).powf((g + 1.0) / (2.0 * (g - 1.0))) / m;
    let (mut a, mut b) = (1.0, 12.0);
    for _ in 0..50 {
        let m = 0.5 * (a + b);
        if aire(m) < e { a = m } else { b = m }
    }
    0.5 * (a + b)
}

/// Le coefficient de poussee d'une tuyere qui s'ouvre `e` fois, sous `p` dedans et `pa` dehors, et la pression a sa sortie.
pub fn poussee(e: f64, g: f64, p: f64, pa: f64) -> (f64, f64) {
    let detente = |e: f64| (1.0 + 0.5 * (g - 1.0) * mach(e, g).powi(2)).powf(-g / (g - 1.0));
    let mut e = e.max(1.0);
    // Une tuyere trop ouverte pour le dehors : le jet s'en decolle la ou il tombe aux deux cinquiemes de sa pression (Summerfield).
    if detente(e) * p < 0.4 * pa {
        let (mut bas, mut haut) = (1.0, e);
        for _ in 0..40 {
            let m = 0.5 * (bas + haut);
            if detente(m) * p < 0.4 * pa { haut = m } else { bas = m }
        }
        e = bas;
    }
    let r = detente(e);
    let k = 2.0 * g * g / (g - 1.0) * (2.0 / (g + 1.0)).powf((g + 1.0) / (g - 1.0));
    ((k * (1.0 - r.powf((g - 1.0) / g))).sqrt() + (r - pa / p) * e, r * p)
}

impl Moteur {
    /// Lit les moteurs de ces pieces.
    pub(super) fn lire(pieces: &BTreeMap<P3, Posee>) -> Vec<Moteur> {
        let grains: Vec<(P3, usize)> = pieces.iter().flat_map(|(p, q)| q.analyse.morceaux.iter().enumerate().filter(|(k, m)| m.corps.m().propulse.is_some() && !q.casse[*k]).map(|(k, _)| (*p, k))).collect();
        if grains.is_empty() {
            return Vec::new();
        }
        // Les pieces qui se touchent, de proche en proche ; un creux d'un bloc entier peut les separer.
        let mut vus: BTreeMap<P3, ()> = BTreeMap::new();
        let mut l = Vec::new();
        for (p, _) in &grains {
            if vus.insert(*p, ()).is_some() {
                continue;
            }
            let mut lot = vec![*p];
            let mut i = 0;
            while i < lot.len() && lot.len() < 600 {
                for d in 0..27 {
                    let q = ajoute(lot[i], [d % 3 - 1, d / 3 % 3 - 1, d / 9 - 1]);
                    if pieces.contains_key(&q) && vus.insert(q, ()).is_none() {
                        lot.push(q);
                    }
                }
                i += 1;
            }
            lire_un_lot(pieces, &lot, &mut l);
        }
        l
    }

    pub fn pieces(&self) -> impl Iterator<Item = P3> + '_ {
        self.grains.iter().map(|g| g.0)
    }
    /// Son col et sa sortie, tuyere par tuyere (m2).
    pub fn cols(&self) -> Vec<(f64, f64)> {
        self.tuyeres.iter().map(|t| (t.col, t.sortie)).collect()
    }
    fn est_allume(&self) -> bool {
        self.recul > 0.0
    }
}

fn lire_un_lot(pieces: &BTreeMap<P3, Posee>, lot: &[P3], sortie: &mut Vec<Moteur>) {
    let mut plein = Grille::autour(lot);
    let n: usize = plein.dim.iter().product();
    if n > 40_000_000 {
        return;
    }
    // De quoi est chaque case : rien, une paroi, du propergol (son rang dans `cases`), un trou perce.
    let mut de: Vec<u32> = vec![0; n];
    let mut matiere: Vec<(P3, usize, [i32; 3])> = Vec::new();
    let mut trous: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
    for p in lot {
        let q = &pieces[p];
        let inv = inverse(&tour(q.tour));
        for i in 0..CASES {
            let c = place(i);
            let Some(m) = (q.analyse.cases[vers_piece(&inv, c)] as usize).checked_sub(1).filter(|m| !q.casse[*m]) else { continue };
            let g: [i32; 3] = std::array::from_fn(|k| p[k] * N as i32 + c[k] as i32);
            let corps = q.analyse.morceaux[m].corps;
            let r = plein.rang(g).unwrap();
            plein.remplir(g);
            de[r] = 1;
            if corps.forme == Forme::Perce {
                let mut u = [0i32; 3];
                u[corps.axe as usize] = 1;
                let u = tourne_i(&tour(q.tour), u);
                trous.insert(r, ((0..3).position(|k| u[k] != 0).unwrap(), std::f64::consts::FRAC_PI_4 * corps.d().powi(2)));
            }
            if corps.m().propulse.is_some() {
                matiere.push((*p, m, g));
                de[r] = matiere.len() as u32 + 1;
            }
        }
    }
    let bouts = plein.bouts();
    let (dx, dz) = (plein.dim[0], plein.dim[2]);
    let pas = [1usize, dx * dz, dx];
    let case = |i: usize| [i % dx, i / (dx * dz), i / dx % dz];
    let au_bord = |i: usize| { let c = case(i); (0..3).any(|k| c[k] == 0 || c[k] + 1 == plein.dim[k]) };
    // Entre des parois de quatre cotes : dans un conduit d'axe `k`.
    let conduit = |i: usize, k: usize| {
        let c = case(i);
        (0..3).filter(|a| *a != k).all(|a| {
            let b = bouts[a][c[(a + 1) % 3] * plein.dim[(a + 2) % 3] + c[(a + 2) % 3]];
            let x = c[a] as i32 + plein.min[a];
            b.0 < x && x < b.1
        })
    };
    let mut pris = vec![false; matiere.len()];
    for depart in 0..matiere.len() {
        if pris[depart] {
            continue;
        }
        // Tout le propergol d'un tenant, ou qui donne sur la meme chambre : pour chaque sens possible, puis pour le meilleur.
        let mut mieux: Option<(usize, Vec<usize>, Vec<usize>)> = None;
        for k in 0..3 {
            let (mut grains, mut chambre) = (vec![plein.rang(matiere[depart].2).unwrap()], Vec::new());
            let mut vus: HashMap<usize, ()> = HashMap::from([(grains[0], ())]);
            let (mut a, mut b) = (0, 0);
            while a < grains.len() || b < chambre.len() {
                let (i, vide) = if a < grains.len() { a += 1; (grains[a - 1], false) } else { b += 1; (chambre[b - 1], true) };
                if au_bord(i) {
                    continue;
                }
                for (e, p) in pas.iter().enumerate() {
                    for j in [i - p, i + p] {
                        let perce = |x: usize| trous.get(&x).is_some_and(|t| t.0 == k);
                        if de[j] >= 2 {
                            if vus.insert(j, ()).is_none() {
                                grains.push(j);
                            }
                        } else if (de[j] == 0 && conduit(j, k) && !(vide && perce(i) && e != k) || perce(j) && e == k) && vus.insert(j, ()).is_none() {
                            chambre.push(j);
                        }
                    }
                }
            }
            if mieux.as_ref().is_none_or(|m| chambre.len() > m.2.len()) {
                mieux = Some((k, grains, chambre));
            }
        }
        let (k, grains, chambre) = mieux.unwrap();
        for i in &grains {
            pris[de[*i] as usize - 2] = true;
        }
        let bas = grains.iter().chain(&chambre).map(|i| case(*i)[k]).min().unwrap();
        let haut = grains.iter().chain(&chambre).map(|i| case(*i)[k]).max().unwrap();
        let dedans: HashMap<usize, ()> = chambre.iter().map(|i| (*i, ())).collect();
        // La distance de chaque case a la surface qui s'allume : la source la plus proche se passe de voisine en voisine.
        let mut source: HashMap<usize, (V3, f64)> = HashMap::new();
        let mut file = BinaryHeap::new();
        let point = |i: usize| case(i).map(|x| x as f64);
        for i in &grains {
            for (e, p) in pas.iter().enumerate() {
                for (s, j) in [(-0.5, i - p), (0.5, i + p)] {
                    if de[j] == 0 && !source.contains_key(i) {
                        let mut q = point(*i);
                        q[e] += s;
                        source.insert(*i, (q, 0.5));
                        file.push(Pres(0.5, *i as u32, 0));
                    }
                }
            }
        }
        while let Some(Pres(d, i, _)) = file.pop() {
            let i = i as usize;
            let (q, connu) = source[&i];
            if d > connu + 1e-9 {
                continue;
            }
            for a in 0..27usize {
                let j = i + a % 3 + (a / 3 % 3) * pas[1] + (a / 9) * pas[2] - 1 - pas[1] - pas[2];
                if de[j] < 2 {
                    continue;
                }
                let e = norme(moins(point(j), q));
                if source.get(&j).is_none_or(|s| e < s.1 - 1e-9) {
                    source.insert(j, (q, e));
                    file.push(Pres(e, j as u32, 0));
                }
            }
        }
        let aire = |i: usize| trous.get(&i).map_or(cube() * cube(), |t| t.1);
        let mut tranches = vec![0.0; haut - bas + 1];
        for i in &chambre {
            tranches[case(*i)[k] - bas] += aire(*i);
        }
        let milieu = (grains.iter().map(|i| case(*i)[k] as f64).sum::<f64>() / grains.len() as f64 - bas as f64).round() as usize;
        let (fin_bas, fin_haut) = grains.iter().map(|i| case(*i)[k] - bas).fold((usize::MAX, 0), |a, x| (a.0.min(x), a.1.max(x)));
        // Par ou les gaz sortent, d'un cote et de l'autre.
        let mut tuyeres = Vec::new();
        for (sens, p) in [(1.0, pas[k] as i64), (-1.0, -(pas[k] as i64))] {
            let l: Vec<usize> = chambre.iter().copied().filter(|i| { let j = (*i as i64 + p) as usize; de[j] == 0 && !dedans.contains_key(&j) }).collect();
            if l.is_empty() {
                continue;
            }
            let s: f64 = l.iter().map(|i| aire(*i)).sum();
            let ou = fois(l.iter().fold([0.0; 3], |a, i| plus(a, point(*i))), 1.0 / l.len() as f64);
            let bout = (ou[k] - bas as f64).round() as usize;
            let entre: Vec<usize> = if sens > 0.0 { (milieu..=bout.max(milieu)).collect() } else { (bout.min(milieu)..=milieu).collect() };
            // Le col : apres le propergol, ou dans son canal s'il est encore plus etroit (on l'y relit a chaque instant).
            let (mut col, mut la) = (s, bout);
            for t in entre {
                if (t < fin_bas || t > fin_haut) && tranches[t] > 0.0 && tranches[t] < col - 1e-9 {
                    (col, la) = (tranches[t], t);
                }
            }
            let long = (bout as f64 - la as f64).abs().max(1.0) * cube();
            let angle = (((s / std::f64::consts::PI).sqrt() - (col / std::f64::consts::PI).sqrt()) / long).atan();
            let ou: V3 = std::array::from_fn(|a| (ou[a] + plein.min[a] as f64 + 0.5 + if a == k { 0.5 * sens } else { 0.0 }) * cube());
            let dernier = case(l[0]);
            let bloc = (0..3).map(|a| (dernier[a] as i32 + plein.min[a]).div_euclid(N as i32)).collect::<Vec<_>>();
            // Le bloc qui borde la sortie : c'est lui que la poussee tient.
            let bloc = [bloc[0], bloc[1], bloc[2]];
            let bloc = if pieces.contains_key(&bloc) { bloc } else { *lot.iter().min_by(|a, b| { let d = |p: &P3| norme(moins(au_milieu(p), ou)); d(a).total_cmp(&d(b)) }).unwrap() };
            tuyeres.push(Tuyere { sens, ou, bloc, col, sortie: s, angle });
        }
        // Ce que tient la chambre : on la coupe par son milieu, dans les trois sens.
        let chaude = |t: usize| t >= fin_bas && t <= fin_haut;
        let tout: Vec<usize> = grains.iter().chain(chambre.iter().filter(|i| chaude(case(**i)[k] - bas))).copied().collect();
        let (mut tient, mut faible) = (f64::INFINITY, matiere[de[grains[0]] as usize - 2].0);
        for a in 0..3 {
            let m = (tout.iter().map(|i| case(*i)[a] as f64).sum::<f64>() / tout.len() as f64).round() as usize;
            let pousse = tout.iter().filter(|i| case(**i)[a] == m).count() as f64 * cube() * cube();
            let mut force = 0.0;
            let mut fragile = (f64::INFINITY, faible);
            for p in lot.iter().filter(|p| (p[a] * N as i32..(p[a] + 1) * N as i32).contains(&(m as i32 + plein.min[a]))) {
                let q = &pieces[p];
                let inv = inverse(&tour(q.tour));
                let l = (m as i32 + plein.min[a]).rem_euclid(N as i32) as usize;
                let mut ici = 0.0;
                for i in (0..CASES).map(place).filter(|c| c[a] == l) {
                    let t = p[k] * N as i32 + i[k] as i32 - plein.min[k] - bas as i32;
                    if a != k && (t < 0 || !chaude(t as usize)) {
                        continue;
                    }
                    let Some(n) = (q.analyse.cases[vers_piece(&inv, i)] as usize).checked_sub(1).filter(|n| !q.casse[*n]) else { continue };
                    let c = q.analyse.morceaux[n].corps;
                    if c.m().propulse.is_none() {
                        ici += c.m().traction * if c.plate() { c.d() * cube() } else if c.forme == Forme::Massif { cube() * cube() } else { 0.5 * cube() * cube() };
                    }
                }
                force += ici;
                if ici > 0.0 && ici < fragile.0 {
                    fragile = (ici, *p);
                }
            }
            if pousse > 0.0 && force / pousse < tient {
                (tient, faible) = (force / pousse, fragile.1);
            }
        }
        // Les parois que les gaz lechent.
        let mut parois: BTreeMap<(P3, usize), (f64, f64)> = BTreeMap::new();
        let col = tuyeres.iter().map(|t| t.col).sum::<f64>();
        for i in &chambre {
            let t = case(*i)[k] - bas;
            for (e, p) in pas.iter().enumerate() {
                for (s, j) in [(-1i32, i - p), (1, i + p)] {
                    if de[j] != 1 || trous.contains_key(&j) {
                        continue;
                    }
                    let mut c: [i32; 3] = std::array::from_fn(|a| case(*i)[a] as i32 + plein.min[a]);
                    c[e] += s;
                    let b = c.map(|x| x.div_euclid(N as i32));
                    let q = &pieces[&b];
                    let m = q.analyse.cases[vers_piece(&inverse(&tour(q.tour)), c.map(|x| x.rem_euclid(N as i32) as usize))] as usize - 1;
                    let w = parois.entry((b, m)).or_default();
                    // La chaleur passe comme le debit par metre carre, a la puissance neuf dixiemes (Bartz).
                    w.0 += cube() * cube() * (col / tranches[t].max(col)).powf(0.9);
                    w.1 += cube() * cube();
                }
            }
        }
        let l: Vec<Case> = grains.iter().filter_map(|i| {
            let (p, m, _) = matiere[de[*i] as usize - 2];
            Some(Case { fond: source.get(i)?.1 * cube(), piece: p, morceau: m, tranche: case(*i)[k] - bas })
        }).collect();
        if l.is_empty() {
            continue;
        }
        let mut noms: Vec<(P3, usize)> = l.iter().map(|c| (c.piece, c.morceau)).collect();
        noms.sort();
        noms.dedup();
        let m = pieces[&noms[0].0].analyse.morceaux[noms[0].1].corps.m();
        let recul = noms.iter().map(|(p, _)| pieces[p].recul).fold(0.0, f64::max);
        let epais = l.iter().map(|c| c.fond).fold(0.0, f64::max) + 0.5 * cube();
        let reste = m.densite * cube().powi(3) * l.iter().map(|c| ((c.fond - recul) / cube() + 0.5).clamp(0.0, 1.0)).sum::<f64>();
        sortie.push(Moteur {
            axe: k, loi: m.propulse.unwrap(), densite: m.densite, cases: l, tranches, tuyeres, grains: noms, parois: parois.into_iter().map(|((p, m), (g, a))| (p, m, a, g / a)).collect(), tient, faible,
            libre: chambre.len() as f64 * cube().powi(3), recul, epais, reste, pression: 0.0, poussee: 0.0,
        });
    }
}

impl Machine {
    /// Fait bruler les moteurs pendant `dt` secondes : leurs jets, et ce que la pression creve.
    pub(super) fn bruler(&mut self, dt: f64, dehors: &dyn Dehors) {
        self.jets.clear();
        let mut fini = false;
        for m in &mut self.moteurs {
            if !m.est_allume() {
                // Ce qui le touche est-il assez chaud pour l'allumer ?
                let feu = m.grains.iter().any(|(p, k)| {
                    let q = &self.pieces[p];
                    let i = q.analyse.morceaux[*k].corps.m().ignition;
                    q.temperature[*k] > i || q.analyse.chaleurs.iter().any(|(a, b, _)| {
                        let autre = if a == k { *b } else if b == k { *a } else { return false };
                        !q.casse[autre] && q.temperature[autre] > i + 60.0
                    })
                });
                if !feu {
                    (m.pression, m.poussee) = (0.0, 0.0);
                    continue;
                }
                m.recul = 1e-6;
            }
            self.calme = false;
            let ici = m.tuyeres.first().map_or(m.grains[0].0, |t| t.bloc);
            let air = dehors.milieu(ici);
            let Propulsif { a, n, cstar, gamma, flamme } = m.loi;
            // Ce qui brule en ce moment, et la place que laisse deja ce qui a brule.
            // (La surface se lit sur deux cases de part et d'autre du front : une case ne prend pas feu d'un coup.)
            let mut surface = 0.0;
            let mut libre = m.tranches.clone();
            for c in &m.cases {
                let d = c.fond - m.recul;
                surface += cube() * cube() * 0.5 * (1.0 - (d / (2.0 * cube())).abs()).max(0.0);
                libre[c.tranche] += cube() * cube() * (0.5 - d / cube()).clamp(0.0, 1.0);
            }
            // Pres du canal ou de l'enveloppe, il n'y a du propergol que d'un cote du front.
            let cumul = |x: f64| { let x = (x / (2.0 * cube())).clamp(-1.0, 1.0); 0.5 + x - 0.5 * x * x.abs() };
            surface /= (cumul(m.epais - m.recul) - cumul(-m.recul)).max(0.05);
            let milieu = m.cases.iter().map(|c| c.tranche).sum::<usize>() / m.cases.len();
            // Le col de chaque tuyere : le canal du propergol peut etre plus etroit qu'elle au debut.
            let cols: Vec<f64> = m.tuyeres.iter().map(|t| {
                let bout = if t.sens > 0.0 { m.cases.iter().map(|c| c.tranche).max().unwrap() } else { m.cases.iter().map(|c| c.tranche).min().unwrap() };
                let (x, y) = (milieu.min(bout), milieu.max(bout));
                libre[x..=y].iter().copied().filter(|s| *s > 0.0).fold(t.col, f64::min)
            }).collect();
            let col: f64 = cols.iter().sum();
            let p = if col > 0.0 { (a * m.densite * cstar * PERTES * surface / col).powf(1.0 / (1.0 - n)) } else { f64::INFINITY };
            // Une chambre ne s'emplit pas d'un coup, et un propergol ne brule pas au-dela de ce que l'acier tient.
            let p = p.max(air.pression.max(100.0)).min(1e9);
            m.pression = p;
            // Un acier rouge ne tient plus grand-chose.
            let mou = m.parois.iter().filter(|w| !self.pieces[&w.0].casse[w.1]).map(|(q, k, _, _)| {
                let c = self.pieces[q].analyse.morceaux[*k].corps.m();
                if c.nature == Nature::Metal { (1.0 - (self.pieces[q].temperature[*k] / c.fusion - 0.35) / 0.26).clamp(0.02, 1.0) } else { 1.0 }
            }).fold(1.0, f64::min);
            if p - air.pression > mou * m.tient {
                self.evenements.push(Evenement::Creve { ou: m.faible, pression: p.min(m.tient), energie: 2.5 * m.tient.min(5e7) * (m.libre + m.cases.len() as f64 * cube().powi(3) * 0.1) });
                fini = true;
                m.recul = 0.0;
                for (q, _) in &m.grains {
                    self.pieces.get_mut(q).unwrap().recul = 0.0;
                }
                continue;
            }
            let r = a * p.powf(n);
            m.recul += r * dt;
            let debit = (m.densite * surface * r).min(m.reste / dt);
            m.reste -= debit * dt;
            // Ce qui reste, piece par piece.
            let mut reste: BTreeMap<(P3, usize), (f64, f64)> = m.grains.iter().map(|g| (*g, (0.0, 0.0))).collect();
            for c in &m.cases {
                let part = |recul: f64| ((c.fond - recul) / cube() + 0.5).clamp(0.0, 1.0);
                let e = reste.get_mut(&(c.piece, c.morceau)).unwrap();
                e.0 += part(m.recul);
                e.1 += 1.0;
            }
            let dessine = reste.values().map(|x| x.0).sum::<f64>() * cube().powi(3) * m.densite;
            // Les cases disent ou il en reste, la surface dit combien.
            let juste = (m.reste / dessine.max(1e-9)).min(2.0);
            let mut vit = false;
            for ((q, k), (x, sur)) in reste {
                let q = self.pieces.get_mut(&q).unwrap();
                q.reste[k] = q.reste[k].min((juste * x / sur).clamp(1e-3, 1.0));
                q.recul = m.recul;
                if x / sur < 2e-3 || m.reste < 1e-3 {
                    q.casse[k] = true;
                    q.reste[k] = 0.0;
                } else {
                    vit = true;
                }
            }
            if !vit {
                fini = true;
                for (q, _) in &m.grains {
                    self.pieces.get_mut(q).unwrap().recul = 0.0;
                }
            }
            // Une paroi fondue : la chambre n'est plus la meme.
            fini |= m.parois.iter().any(|w| self.pieces[&w.0].casse[w.1]);
            m.poussee = 0.0;
            for (t, col) in m.tuyeres.iter().zip(&cols) {
                let part = debit * col / col.max(1e-9).max(cols.iter().sum());
                let sonne = p > 1.9 * air.pression;
                let (force, vitesse) = if sonne {
                    let (c, _) = poussee(t.sortie / col, gamma, p, air.pression);
                    // Ce qui part de travers ne pousse pas.
                    let f = PERTES * c * p * col * 0.5 * (1.0 + t.angle.max(0.0).cos());
                    (f.max(0.0), f.max(0.0) / part.max(1e-9))
                } else {
                    let v = part / (air.pression.max(100.0) / (cstar * cstar * 0.4) * t.sortie).max(1e-9);
                    (part * v, v)
                };
                m.poussee += force;
                self.jets.push(Jet { ou: t.ou, bloc: t.bloc, vers: fois(axe(m.axe), t.sens), force, debit: part, vitesse, chaud: 0.6 * flamme, large: (4.0 * t.sortie / std::f64::consts::PI).sqrt() });
            }
            // La chaleur que prennent les parois : celle d'un col d'un decimetre sous soixante-dix bars passe quinze megawatts par metre carre.
            let h = 5600.0 * (p / 7e6).powf(0.8) * (0.1 / (col * 4.0 / std::f64::consts::PI).sqrt().max(0.01)).powf(0.2);
            for (q, k, aire, part) in &m.parois {
                let q = self.pieces.get_mut(q).unwrap();
                if !q.casse[*k] {
                    let c = (q.analyse.morceaux[*k].capacite * q.reste[*k]).max(1e-3);
                    q.temperature[*k] += (flamme - q.temperature[*k]) * (1.0 - (-h * aire * part * dt / c).exp());
                }
            }
        }
        // Ce qui a fini de bruler laisse sa place vide.
        self.change |= fini;
    }
}
