//! Ce qu'un engin ne tient pas. Un choc ecrase la piece qui le prend ; un effort trop fort l'ouvre la ou sa section est la plus
//! faible ; et ce qui ne tient plus a rien s'en va de son cote, avec l'elan qu'il avait.
use super::corps::*;
use super::*;
use std::collections::{BTreeSet, HashMap};

/// L'energie qu'un kilo de cette matiere mange en se rompant (J/kg). Une carcasse ne plie que par endroits : elle prend cent fois
/// moins que l'eprouvette d'un laboratoire, un kilojoule par kilo a peu pres, comme l'avant d'une voiture. Le verre, presque rien.
pub fn ecrasement(m: &Matiere) -> f64 {
    let k = match m.mot {
        // Ce qui est souple se plie, et ne casse pas.
        _ if m.souple() => 1.0,
        "fonte" => 0.002,
        _ if m.nature == Nature::Metal || m.combustion > 0.0 => 0.01,
        _ => 0.0005,
    };
    m.traction * k / m.densite
}

/// Une coupe a travers le chassis : ce qu'elle porte avant de s'ouvrir.
#[derive(Clone, Copy, Debug, Default)]
struct Section {
    /// La force qu'elle tient (N) ; ses moments, chaque case comptant pour ce qu'elle tient (N m2, autour de son milieu).
    n: f64,
    centre: V3,
    i: [f64; 3],
    /// Ce qui s'ecarte le plus du milieu, dans les deux sens (m).
    bord: V3,
    /// Une pierre, une brique, un verre tiennent dix fois mieux serres que tires.
    serre: f64,
    /// Rien que des cordes et de la toile : elles plient et se detendent, seul ce qui les tire les rompt.
    souple: bool,
}

#[derive(Default)]
pub struct Carcasse {
    /// Par axe, puis par joint de blocs (son rang, ses seize coupes).
    joints: Vec<(usize, i32, Vec<Section>)>,
    /// Ce que chaque bloc mange avant de ceder (J).
    pub tient: Vec<f64>,
    /// Ou est chaque bloc, le long de chaque axe : ce qui tourne compte d'un seul tenant.
    cotes: Vec<V3>,
}

impl Carcasse {
    pub(super) fn lire(machine: &Machine, m: &Mouvement) -> Carcasse {
        let mut c = Carcasse::default();
        let centres: Vec<V3> = m.corps.membres.iter().map(|x| x.inertie.centre).collect();
        for (k, p) in m.ordre.iter().enumerate() {
            c.cotes.push(if m.membre[k] == 0 { au_milieu(p) } else { centres[m.membre[k]] });
            c.tient.push(machine.pieces.get(p).map_or(20.0 * 640.0, |q| q.analyse.morceaux.iter().enumerate().filter(|(n, _)| !q.casse[*n]).map(|(n, x)| x.masse * q.reste[n] * ecrasement(x.corps.m())).sum()));
        }
        // De chaque piece du chassis, ce que tient chacune de ses cases ; puis chaque joint entre deux couches de cases.
        let n = N as i32;
        let mut sections: BTreeMap<(usize, i32), Vec<(V3, f64, f64, bool)>> = BTreeMap::new();
        let mut tient: HashMap<P3, Vec<(f32, bool)>> = HashMap::new();
        for (p, _) in m.ordre.iter().zip(&m.membre).filter(|x| *x.1 == 0) {
            let Some(q) = machine.pieces.get(p) else {
                tient.insert(*p, vec![(1e8, false); CASES]);
                continue;
            };
            let t = inverse(&tour(q.tour));
            tient.insert(*p, (0..CASES).map(|i| (q.analyse.cases[vers_piece(&t, place(i))] as usize).checked_sub(1).filter(|n| !q.casse[*n])
                .map_or((0.0, false), |n| {
                let x = q.analyse.morceaux[n].corps;
                let part = q.analyse.morceaux[n].part * if x.plate() || x.forme == Forme::Film { (x.d() / cube()).min(1.0) } else { (x.volume() / cube().powi(3)).min(1.0) };
                // Un metal rouge ne tient plus grand-chose.
                let mou = if x.m().nature == Nature::Metal { (1.0 - (q.temperature[n] / x.m().fusion - 0.35) / 0.26).clamp(0.02, 1.0) } else { 1.0 };
                ((x.m().traction * part * q.reste[n] * mou) as f32, x.m().souple())
            })).collect());
        }
        for (p, a) in &tient {
            for axe in 0..3 {
                let mut q = *p;
                q[axe] += 1;
                let voisin = tient.get(&q).filter(|_| tenus(machine, *p, q, axe));
                for i in 0..CASES {
                    if a[i].0 == 0.0 {
                        continue;
                    }
                    let b = match crate::plan::voisine(i, 2 * axe) {
                        Some(j) => a[j],
                        None => {
                            let mut l = place(i);
                            l[axe] = 0;
                            voisin.map_or((0.0, false), |v| v[crate::plan::rang(l)])
                        }
                    };
                    let t = a[i].0.min(b.0) as f64;
                    if t > 0.0 {
                        let l = place(i);
                        let mut c: V3 = std::array::from_fn(|k| p[k] as f64 * pave() + (l[k] as f64 + 0.5) * cube());
                        c[axe] += 0.5 * cube();
                        sections.entry((axe, p[axe] * n + l[axe] as i32 + 1)).or_default().push((c, t * cube() * cube(), t, a[i].1 || b.1));
                    }
                }
            }
        }
        let section = |l: Option<&Vec<(V3, f64, f64, bool)>>| {
            let Some(l) = l else { return Section::default() };
            let n: f64 = l.iter().map(|x| x.1).sum();
            let centre = fois(l.iter().fold([0.0; 3], |a, x| plus(a, fois(x.0, x.1))), 1.0 / n);
            let mut s = Section { n, centre, serre: if l.iter().any(|x| x.2 < 3e7) { 10.0 } else { 1.0 }, souple: l.iter().all(|x| x.3), ..Default::default() };
            for (c, f, ..) in l {
                let d = moins(*c, centre);
                for k in 0..3 {
                    s.i[k] += f * (d[k] * d[k] + cube() * cube() / 12.0);
                    s.bord[k] = s.bord[k].max(d[k].abs() + 0.5 * cube());
                }
            }
            s
        };
        for axe in 0..3 {
            let l = m.ordre.iter().zip(&m.membre).filter(|x| *x.1 == 0).map(|x| x.0[axe]);
            let (bas, haut) = (l.clone().min().unwrap_or(0), l.max().unwrap_or(0));
            for p in bas + 1..=haut {
                // Huit coupes d'un cote du joint, huit de l'autre.
                c.joints.push((axe, p, (p * n - 8..p * n + 8).map(|s| section(sections.get(&(axe, s)))).collect()));
            }
        }
        c
    }
}

/// Ces deux blocs se tiennent-ils, l'un derriere l'autre le long de cet axe ?
fn tenus(machine: &Machine, a: P3, b: P3, axe: usize) -> bool {
    let (Some(p), Some(q)) = (machine.pieces.get(&a), machine.pieces.get(&b)) else { return true };
    let face = |p: &Posee, f: usize| p.analyse.plan.liaisons[face_de(tourne_i(&inverse(&tour(p.tour)), FACES[f]))];
    face(p, 2 * axe) == Liaison::Soudee && face(q, 2 * axe + 1) == Liaison::Soudee && !machine.coupes.contains(&(a, axe))
}

impl Mouvement {
    /// Le joint du chassis qui a trop porte pendant ce battement : son axe, son rang, et combien de fois trop. `g` : la pesanteur,
    /// dans ses axes ; `avant` : son mouvement au debut.
    pub(super) fn plus_charge(&self, g: V3, avant: V6, dt: f64) -> Option<(usize, i32, f64)> {
        let c = &self.corps;
        let (w, u) = coupe(&c.v);
        let (w0, u0) = coupe(&avant);
        let alpha = fois(moins(w, w0), 1.0 / dt);
        let a0 = moins(plus(fois(moins(u, u0), 1.0 / dt), vectoriel(w, u)), g);
        // Ce que chaque bloc demande a ses voisins : de quoi le mener, moins ce que le dehors lui donne deja.
        let demande = |ou: V3, x: &Inertie| {
            let r = moins(ou, c.origine);
            let f = fois(plus(a0, plus(vectoriel(alpha, r), vectoriel(w, vectoriel(w, r)))), x.masse);
            force_en(r, f)
        };
        let mut l: Vec<(V3, V6)> = Vec::with_capacity(self.ordre.len() + self.points.len());
        for (k, x) in self.masses.iter().enumerate() {
            let d = demande(x.centre, x);
            let tourne = par(&x.i, alpha);
            l.push((self.tenue.cotes[k], std::array::from_fn(|i| d[i] - self.recus[k][i] / dt + if i < 3 { tourne[i] } else { 0.0 })));
        }
        for (p, kg) in &self.points {
            l.push((*p, demande(*p, &Inertie::point(*kg, *p))));
        }
        let mut pire: Option<(usize, i32, f64)> = None;
        for (axe, p, coupes) in &self.tenue.joints {
            let mut s = [0.0; 6];
            for (ou, f) in &l {
                if ou[*axe] > *p as f64 {
                    s.iter_mut().zip(f).for_each(|(a, b)| *a += b);
                }
            }
            let (m, f) = coupe(&s);
            let (a, b) = ((axe + 1) % 3, (axe + 2) % 3);
            for x in coupes.iter().filter(|x| x.n > 0.0) {
                if x.souple {
                    let t = (-f[*axe]).max(0.0).hypot(f[a].hypot(f[b])) / x.n;
                    if pire.is_none_or(|p| t > p.2) {
                        pire = Some((*axe, *p, t));
                    }
                    continue;
                }
                let m = moins(m, vectoriel(moins(x.centre, c.origine), f));
                let plie = m[a].abs() * x.bord[b] / x.i[b].max(1e-9 * pave3() * pave()) + m[b].abs() * x.bord[a] / x.i[a].max(1e-9 * pave3() * pave());
                let tire = -f[*axe] / x.n;
                // Ce qui le cisaille et le tord : le metal et le bois y tiennent un peu moins des trois cinquiemes de ce qu'ils tiennent tires.
                let j = x.i[a] + x.i[b];
                let coupe = (f[a].hypot(f[b]) / x.n + m[*axe].abs() * x.bord[a].hypot(x.bord[b]) / j.max(1e-9 * pave3() * pave())) / 0.577;
                let t = (plie + tire).max((plie - tire) / x.serre).max(0.0).hypot(coupe);
                if pire.is_none_or(|p| t > p.2) {
                    pire = Some((*axe, *p, t));
                }
            }
        }
        pire
    }
}

impl Engin {
    /// Ce qui tient a quoi : les lots de pieces et de blocs, le plus lourd d'abord.
    fn lots(&self) -> Vec<BTreeSet<P3>> {
        let mut voisins: BTreeMap<P3, Vec<P3>> = BTreeMap::new();
        for (a, b) in &self.machine.attaches {
            voisins.entry(*a).or_default().push(*b);
            voisins.entry(*b).or_default().push(*a);
        }
        for p in self.lests.keys() {
            for d in FACES {
                let q: P3 = std::array::from_fn(|k| p[k] + d[k]);
                if self.machine.pieces.contains_key(&q) || self.lests.contains_key(&q) {
                    voisins.entry(*p).or_default().push(q);
                    voisins.entry(q).or_default().push(*p);
                }
            }
        }
        let mut reste: BTreeSet<P3> = self.machine.pieces.keys().chain(self.lests.keys()).copied().collect();
        let mut l = Vec::new();
        while let Some(p) = reste.pop_first() {
            let (mut lot, mut file) = (BTreeSet::from([p]), vec![p]);
            while let Some(p) = file.pop() {
                for q in voisins.get(&p).into_iter().flatten() {
                    if reste.remove(q) {
                        lot.insert(*q);
                        file.push(*q);
                    }
                }
            }
            l.push(lot);
        }
        let poids = |l: &BTreeSet<P3>| l.iter().map(|p| self.machine.pieces.get(p).map_or_else(|| self.lests[p].kg, |q| q.analyse.masse)).sum::<f64>();
        l.sort_by(|a, b| poids(b).total_cmp(&poids(a)));
        l
    }

    /// Enleve ce qui a cede, et separe ce qui ne se tient plus.
    pub(super) fn trier(&mut self) {
        let morts: Vec<P3> = self.machine.pieces.iter().filter(|(_, q)| q.casse.iter().all(|c| *c)).map(|(p, _)| *p).collect();
        for p in &morts {
            self.machine.retirer(*p);
        }
        if self.machine.pieces.is_empty() {
            return;
        }
        self.machine.prete(&Nulle);
        let lots = self.lots();
        if lots.len() == 1 && morts.is_empty() {
            let (ou, q, v) = self.grille();
            self.refaire(ou, q, v);
            return;
        }
        // Chaque lot garde la place et l'elan du groupe dont il etait, et ce qui y tournait tourne encore.
        let c = &self.vie.corps;
        let r = matrice(c.q);
        let membre = |p: &P3| self.vie.ordre.iter().position(|q| q == p).map_or(0, |k| self.vie.membre[k]);
        let anciens = std::mem::take(&mut self.machine.rotors);
        let vieux: Vec<(f64, f64)> = c.angles.iter().copied().zip(c.vitesses.iter().copied()).collect();
        let mut poses = Vec::new();
        for lot in &lots {
            let chef = lot.iter().filter(|p| self.machine.pieces.contains_key(*p)).min_by_key(|p| membre(p)).copied();
            let place = c.places()[chef.map_or(0, |p| membre(&p))];
            let (w, u) = (c.tour_de(chef.map_or(0, |p| membre(&p))), c.vitesse(chef.map_or(0, |p| membre(&p)), place.t));
            let t = transposee(&place.r);
            poses.push((chef, plus(c.ou, par(&r, place.t)), compose(c.q, quaternion(&place.r)), joint(par(&t, w), par(&t, u))));
        }
        let mut engins = Vec::new();
        let reprises: BTreeMap<P3, crate::machine::Reprise> = self.machine.pieces.keys().copied().collect::<Vec<_>>().into_iter().zip(self.machine.reprises()).collect();
        for (n, (lot, (chef, ou, q, v))) in lots.iter().zip(poses).enumerate() {
            let mut machine = Machine::default();
            machine.a_part = self.machine.a_part;
            machine.courroies = self.machine.courroies.iter().filter(|c| lot.contains(&c.0) && lot.contains(&c.1)).copied().collect();
            machine.coupes = self.machine.coupes.iter().filter(|c| lot.contains(&c.0)).copied().collect();
            for p in lot {
                if let Some(mut x) = self.machine.pieces.remove(p) {
                    (x.reprise, x.pleine) = (reprises.get(p).cloned().unwrap_or_default(), true);
                    machine.pieces.insert(*p, x);
                } else if let Some(b) = self.machine.blocs.remove(p) {
                    machine.blocs.insert(*p, b);
                }
            }
            let lests: BTreeMap<P3, Lest> = lot.iter().filter_map(|p| self.lests.get(p).map(|l| (*p, *l))).collect();
            if machine.pieces.is_empty() {
                // Une batterie arrachee toute seule : elle tombe.
                self.tombes.extend(lests.keys().map(|p| Tombe { ou: *p, place: plus(ou, par(&matrice(q), au_milieu(p))), vitesse: par(&matrice(q), coupe(&v).1), entiere: true }));
                continue;
            }
            machine.libre = Some(chef.unwrap());
            machine.secouer();
            machine.prete(&Nulle);
            for x in &mut machine.rotors {
                if let Some((k, a)) = anciens.iter().enumerate().find(|(_, a)| a.axe == x.axe && a.centre == x.centre && a.pieces.iter().any(|p| x.pieces.contains(p))) {
                    (x.angle, x.vitesse) = vieux[k];
                    x.butees = a.butees;
                }
            }
            let mut e = Engin { machine, lests, vie: Mouvement::default(), debris: Vec::new(), tombes: Vec::new() };
            if n == 0 {
                (e.vie.chocs, e.vie.effort) = (std::mem::take(&mut self.vie.chocs), self.vie.effort);
                e.vie.coque = std::mem::take(&mut self.vie.coque);
            }
            e.vie.passagers = self.vie.passagers.iter().filter(|x| proche(&lots, x.0) == n).copied().collect();
            e.vie.gestes = self.vie.gestes.iter().filter(|x| lot.contains(&x.0)).copied().collect();
            e.refaire(ou, q, v);
            engins.push(e);
        }
        let (tombes, debris) = (std::mem::take(&mut self.tombes), std::mem::take(&mut self.debris));
        let evenements = std::mem::take(&mut self.machine.evenements);
        let mut l = engins.into_iter();
        if let Some(mut e) = l.next() {
            (e.tombes, e.debris, e.machine.evenements) = (tombes, debris, evenements);
            e.debris.extend(l);
            *self = e;
        }
    }

    /// Ce que ce battement a ecrase ou ouvert. Rend vrai s'il en a perdu quelque chose.
    pub(super) fn ceder(&mut self, avant: V6, g: V3, dt: f64) -> bool {
        let mut change = false;
        for k in std::mem::take(&mut self.vie.brises) {
            let p = self.vie.ordre[k];
            let place = self.vie.corps.places()[self.vie.membre[k]];
            let c = place.point(au_milieu(p));
            let r = matrice(self.vie.corps.q);
            self.tombes.push(Tombe { ou: p, place: plus(self.vie.corps.ou, par(&r, c)), vitesse: par(&r, self.vie.corps.vitesse(self.vie.membre[k], c)), entiere: false });
            if self.lests.remove(&p).is_some() {
                self.machine.blocs.remove(&p);
            } else {
                self.machine.retirer(p);
            }
            change = true;
        }
        if !change {
            if let Some((axe, p, t)) = self.vie.plus_charge(g, avant, dt) {
                self.vie.effort = t;
                if t > 1.0 {
                    let l: Vec<P3> = self.vie.ordre.iter().zip(&self.vie.membre).filter(|(q, m)| **m == 0 && q[axe] == p - 1).map(|x| *x.0).collect();
                    for q in l {
                        change |= self.machine.coupes.insert((q, axe));
                    }
                    self.machine.secouer();
                }
            }
        }
        change
    }
}

/// Le lot dont ce point est le plus pres.
fn proche(lots: &[BTreeSet<P3>], p: V3) -> usize {
    let d = |l: &BTreeSet<P3>| l.iter().map(|q| norme(moins(au_milieu(q), p))).fold(f64::INFINITY, f64::min);
    (0..lots.len()).min_by(|a, b| d(&lots[*a]).total_cmp(&d(&lots[*b]))).unwrap_or(0)
}
