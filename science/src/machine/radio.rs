//! Ce qu'une machine entend et fait entendre : les ondes qui frappent ses antennes et ses bobines, une voix devant une membrane, et
//! le son que ses membranes en rendent.
use super::*;
use crate::electronique::circuit::Freine;
use crate::electronique::composants::Moteur;

/// Ce qu'une membrane fait entendre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quoi {
    /// Un son de cette hauteur (Hz).
    Ton(f64),
    /// Ce que porte l'onde de ce rang, dans la liste recue : sa voix, ou les coups de sa cle.
    Onde(usize),
    /// La voix que l'on a dite devant une autre membrane du meme circuit.
    Voix,
    /// Le souffle du bruit et des parasites.
    Souffle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Son {
    pub ou: P3,
    pub quoi: Quoi,
    /// Son niveau a un metre (dB).
    pub db: f64,
}

/// Ce qu'une oreille distingue encore (dB).
const OREILLE: f64 = 0.0;
/// Combien d'harmoniques d'un creneau comptent.
const HARMONIQUES: usize = 9;
/// Ce qu'un recepteur laisse passer de part et d'autre d'une porteuse (Hz) : les aigus d'une voix.
const VOIX: f64 = 3000.0;

/// Une membrane posee dans le monde.
struct Tole {
    ou: P3,
    /// Le courant qui la pousse, d'apres les inconnues de l'ilot.
    courant: Vec<(usize, f64)>,
    /// Ou une voix met sa tension : dans le fil d'une bobine, ou en courant dans les deux noeuds d'un ruban (A pour un volt).
    voix: Vec<(usize, f64)>,
    m: elec::composants::Membrane,
}
impl Tole {
    /// La tension que cette voix met dans son circuit : celle de son moteur, ou celle que le courant de la pile perd et gagne dans
    /// des grains que l'on presse.
    fn capte(&self, db: f64, x: &[f64]) -> f64 {
        match self.m.moteur {
            Moteur::Grains(_) => self.m.serre(db) * (x[self.voix[0].0] - x[self.voix[1].0]),
            _ => self.m.capte(db, TON),
        }
    }
    fn lit(&self, x: &[f64]) -> f64 {
        self.courant.iter().map(|(k, c)| c * x[*k]).sum()
    }
    fn lit_cx(&self, x: &[Cx]) -> f64 {
        self.courant.iter().fold(Cx::default(), |s, (k, c)| s.plus(Cx(c * x[*k].0, c * x[*k].1))).grand()
    }
}

/// Ce que voit un oscilloscope : la duree d'un tour (s ; zero : rien ne se repete), et la tension a chaque instant (s, V).
#[derive(Clone, Debug, Default)]
pub struct Courbe {
    pub periode: f64,
    pub points: Vec<(f64, f64)>,
    /// Ces volts sont-ils comptes a partir du moins de la pile, faute de difference d'un bout a l'autre ?
    pub du_moins: bool,
}
/// Sous quoi un appareil ne voit pas de difference d'un bout a l'autre d'un conducteur (V).
const PAREIL: f64 = 1e-3;
impl Courbe {
    /// Le plus bas, le plus haut (V).
    pub fn bornes(&self) -> (f64, f64) {
        self.points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.1), a.1.max(p.1)))
    }
    /// La moyenne, et la valeur efficace autour d'elle (V).
    pub fn moyenne(&self) -> (f64, f64) {
        let duree = self.points.last().map_or(0.0, |p| p.0) - self.points.first().map_or(0.0, |p| p.0);
        if duree <= 0.0 {
            return (self.points.first().map_or(0.0, |p| p.1), 0.0);
        }
        let somme = |f: &dyn Fn(f64) -> f64| self.points.windows(2).map(|w| 0.5 * (w[1].0 - w[0].0) * (f(w[0].1) + f(w[1].1))).sum::<f64>() / duree;
        let m = somme(&|v| v);
        (m, somme(&|v| (v - m) * (v - m)).sqrt())
    }
}

impl Machine {
    /// La tension entre deux prises d'une piece (celles qui bougent le plus, si on ne les choisit pas) ; d'un bloc ou d'un simple
    /// cable, sa tension face au moins de la pile.
    pub fn courbe(&self, ou: P3, prises: Option<[usize; 2]>) -> Option<Courbe> {
        let t = self.topo.as_ref()?;
        // (Une batterie a deux bouts, un bloc de metal un seul.)
        let source = || t.ilots.iter().flat_map(|i| &i.elements).find_map(|e| match e {
            Element::Source { ou: q, plus, moins } if *q == ou => Some(vec![*plus, *moins]),
            _ => None,
        });
        let noeuds: Vec<usize> = t.ordre.iter().position(|p| *p == ou).map(|k| t.noeud[k].clone()).or_else(source).or_else(|| t.coeurs.get(&ou).map(|n| vec![*n]))?;
        let i = t.ilots.iter().find(|i| noeuds.iter().any(|n| i.noeuds.binary_search(n).is_ok()))?;
        let rang = |n: usize| i.noeuds.binary_search(&n).ok();
        let Some(c) = &i.vif else {
            let v: Vec<f64> = noeuds.iter().filter(|n| rang(**n).is_some()).map(|n| t.tension[*n]).collect();
            let u = match prises {
                Some([a, b]) => t.tension[noeuds[a]] - t.tension[noeuds[b]],
                None => v.iter().fold(f64::NEG_INFINITY, |m, x| m.max(*x)) - v.iter().fold(f64::INFINITY, |m, x| m.min(*x)),
            };
            if prises.is_none() && u < PAREIL {
                let a = noeuds.iter().find_map(|n| rang(*n))?;
                return Some(Courbe { periode: 0.0, points: vec![(0.0, t.tension[i.noeuds[a]] - t.tension[i.reperes[a]])], du_moins: true });
            }
            return Some(Courbe { periode: 0.0, points: vec![(0.0, u)], du_moins: false });
        };
        let l: Vec<(f64, Vec<f64>)> = c.onde().into_iter().map(|(t, x)| (t, c.toutes(&x))).collect();
        let suite = |a: usize, b: Option<usize>| -> Vec<(f64, f64)> { l.iter().map(|(t, x)| (*t, x[a] - b.map_or(0.0, |b| x[b]))).collect() };
        let places: Vec<usize> = noeuds.iter().filter_map(|n| rang(*n)).collect();
        let mut du_moins = false;
        let points = match prises {
            Some([a, b]) => suite(rang(noeuds[a])?, Some(rang(noeuds[b])?)),
            None => {
                let ampleur = |p: &Vec<(f64, f64)>| {
                    let (b, h) = p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.1), a.1.max(p.1)));
                    h - b + 1e-3 * h.abs().max(b.abs())
                };
                let entre = places.iter().enumerate().flat_map(|(k, a)| places[..k].iter().map(move |b| (*b, *a))).map(|(a, b)| suite(a, Some(b))).max_by(|a, b| ampleur(a).total_cmp(&ampleur(b)));
                entre.filter(|p| p.iter().any(|x| x.1.abs() >= PAREIL)).unwrap_or_else(|| {
                    du_moins = true;
                    suite(places[0], rang(i.reperes[places[0]]))
                })
            }
        };
        Some(Courbe { periode: c.chante().map_or(0.0, |r| r.periode), points, du_moins })
    }
    fn toles(&self, t: &Topologie, i: &Ilot) -> Vec<Tole> {
        let mut l = Vec::new();
        for e in &i.elements {
            match e {
                Element::Bobine(k) => {
                    let b = &t.bobines[*k];
                    let rang = i.noeuds.len() + i.bobines.binary_search(k).unwrap();
                    l.extend(self.pieces[&t.ordre[b.piece]].analyse.composants.membranes.iter().filter(|m| m.moteur == Moteur::Bobine(b.k)).map(|m| Tole { ou: t.ordre[b.piece], courant: vec![(rang, 1.0)], voix: vec![(rang, 1.0)], m: *m }));
                }
                Element::Morceau { piece, morceau, noeuds } => {
                    let p = &self.pieces[&t.ordre[*piece]];
                    for m in p.analyse.composants.membranes.iter().filter(|m| m.morceau == *morceau && !matches!(m.moteur, Moteur::Bobine(_))) {
                        let mm = &p.analyse.morceaux[*morceau];
                        let (g, [a, b]) = (mm.y[0] * mm.corps.m().resistivite / mm.corps.m().rho(p.temperature[*morceau]), [0, 1].map(|k| i.place(noeuds[k])));
                        l.push(Tole { ou: t.ordre[*piece], courant: vec![(a, g), (b, -g)], voix: vec![(a, g), (b, -g)], m: *m });
                    }
                }
                _ => {}
            }
        }
        l.retain(|m| !self.pieces[&m.ou].casse[m.m.morceau]);
        l
    }
    /// Ce que deviennent chaque bobine et chaque antenne d'un ilot, a cette frequence : l'effet de peau dans le fil, et le fer du
    /// noyau, feuillete, qui ne suit plus au-dela de quelques kilohertz (une ferrite, de quelques megahertz).
    fn pertes(&self, t: &Topologie, i: &Ilot, f: f64) -> Vec<Freine> {
        let bobines = i.bobines.iter().map(|k| {
            let b = &t.bobines[*k];
            let p = &self.pieces[&t.ordre[b.piece]];
            let an = &p.analyse.bobines[b.k];
            let rho = p.analyse.morceaux[an.morceau].corps.m().rho(p.temperature[an.morceau]);
            let peau = (rho / (PI * f * MU0)).sqrt();
            let d = (4.0 * an.section / PI).sqrt();
            let fer = p.analyse.morceaux.iter().any(|m| m.corps.m().mu > 1.5 && m.conduit() && !m.corps.mince());
            let x = f / if fer { 5e3 } else { 5e6 };
            // Un, plus ce que le noyau ajoute, a un pole.
            let q = (an.noyau - 1.0) / (1.0 + x * x);
            (rho * an.longueur / an.section * (d / (4.0 * peau) - 0.75).max(0.0), Cx((1.0 + q) / an.noyau, -q * x / an.noyau))
        });
        bobines.chain(i.antennes.iter().map(|k| (t.antennes[*k].fouet.rayonne(f) - t.antennes[*k].r, Cx(1.0, 0.0)))).collect()
    }
    /// Les tensions que cette onde met dans les antennes et les bobines d'un ilot (amplitude, V).
    fn frappe(&self, t: &Topologie, i: &Ilot, r: &Recue) -> Vec<(usize, Cx)> {
        let nn = i.noeuds.len();
        let e = r.champ * std::f64::consts::SQRT_2;
        let mut l: Vec<(usize, Cx)> = i.antennes.iter().enumerate().map(|(j, k)| (nn + i.bobines.len() + j, Cx(e * t.antennes[*k].fouet.haut, 0.0))).collect();
        for (j, k) in i.bobines.iter().enumerate() {
            let b = &t.bobines[*k];
            let noyau = self.pieces[&t.ordre[b.piece]].analyse.bobines[b.k].noyau;
            // Le champ magnetique de l'onde est couche, en travers de sa route.
            let aire = b.bouts.iter().fold([0.0; 3], |a, x| plus(a, fois(vectoriel(x.ou, x.dl), 0.5)));
            let travers = vectoriel(r.d_ou, [0.0, 1.0, 0.0]);
            l.push((nn + j, Cx(0.0, TAU * r.onde.f / ondes::C * e * noyau * scalaire(aire, travers))));
        }
        l
    }

    /// Un nombre qui ne change que si ses circuits changent assez pour qu'on les entende autrement : leurs tensions a vingt
    /// millivolts pres, la hauteur de leur chant a un quart de pour cent.
    pub fn empreinte(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for (s, _) in self.topo.iter().filter_map(|t| t.logique.as_ref()).flat_map(|l| l.notes()) {
            (s.noeud, (s.note.ln() * 400.0) as i64, (s.part * 50.0) as i64).hash(&mut h);
        }
        for i in self.topo.iter().flat_map(|t| &t.ilots) {
            let Some(c) = &i.vif else { continue };
            (i.noeuds.len(), i.antennes.len(), c.calme()).hash(&mut h);
            match c.chante() {
                Some(r) => ((r.periode.ln() * 400.0) as i64).hash(&mut h),
                None => c.x.iter().for_each(|x| ((x * 50.0).round() as i64).hash(&mut h)),
            }
        }
        h.finish()
    }

    /// Ce que rendent les membranes de cette machine, sous ces ondes. `bruit` : le champ du bruit naturel a une frequence (V/m).
    pub fn entendre(&self, recues: &[Recue], bruit: &dyn Fn(f64) -> f64) -> Vec<Son> {
        let Some(t) = &self.topo else { return Vec::new() };
        let mut sons = Vec::new();
        for i in &t.ilots {
            let (Some(c), toles) = (&i.vif, self.toles(t, i)) else { continue };
            if toles.is_empty() {
                continue;
            }
            // Une puce qui pousse et tire son fil : un creneau, ses harmoniques, et ce que chaque membrane en recoit.
            for (s, volts) in t.logique.iter().flat_map(|l| l.notes()) {
                let Ok(noeud) = i.noeuds.binary_search(&s.noeud) else { continue };
                let mut forts = vec![0.0; toles.len()];
                for k in 1..=HARMONIQUES {
                    let (f, tour) = (k as f64 * s.note, std::f64::consts::PI * k as f64);
                    let amper = s.g * 2.0 * volts / tour * (tour * s.part).sin() / std::f64::consts::SQRT_2;
                    if f > 16e3 || amper.abs() < 1e-12 {
                        continue;
                    }
                    let mut exc = vec![(noeud, Cx(amper, 0.0))];
                    if let Ok(m) = i.noeuds.binary_search(&s.moins) {
                        exc.push((m, Cx(-amper, 0.0)));
                    }
                    let Some(u) = c.petit(f, &exc, &self.pertes(t, i, f)) else { continue };
                    for (p, m) in forts.iter_mut().zip(&toles) {
                        *p += 10f64.powf(m.m.son(m.lit_cx(&u), f) / 10.0);
                    }
                }
                for (p, m) in forts.iter().zip(&toles) {
                    let db = 10.0 * p.max(1e-9).log10();
                    if db > OREILLE {
                        sons.push(Son { ou: m.ou, quoi: Quoi::Ton(s.note), db });
                    }
                }
            }
            if let Some(regime) = c.chante() {
                // Le circuit chante de lui-meme.
                let f = 1.0 / regime.periode;
                for m in &toles {
                    let l: Vec<(f64, f64)> = regime.trace.iter().map(|(t, x)| (*t, m.lit(&c.toutes(x)))).collect();
                    let forts: Vec<f64> = ondes::harmoniques(&l, 30).iter().enumerate().map(|(h, a)| (f * (h + 1) as f64, *a)).map(|(f, a)| if (20.0..16e3).contains(&f) { 10f64.powf(m.m.son(a, f) / 10.0) } else { 0.0 }).collect();
                    let p: f64 = forts.iter().sum();
                    // Un tour mesure peut compter plusieurs battements presque pareils : l'oreille entend le battement.
                    let seul = |n: usize| forts.iter().enumerate().filter(|(h, _)| (h + 1) % n != 0).map(|x| x.1).sum::<f64>() < 0.02 * p;
                    let hauteur = f * (1..=8).rev().find(|n| seul(*n)).unwrap_or(1) as f64;
                    let db = 10.0 * p.max(1e-9).log10();
                    if db > OREILLE {
                        sons.push(Son { ou: m.ou, quoi: Quoi::Ton(hauteur), db });
                    }
                }
                continue;
            }
            if !c.calme() || recues.is_empty() || i.antennes.is_empty() && i.bobines.is_empty() {
                continue;
            }
            // Ce que chaque onde met sur ses composants : la plus forte commande.
            let part = |r: &Recue| {
                let u = c.petit(r.onde.f, &self.frappe(t, i, r), &self.pertes(t, i, r.onde.f))?;
                Some(c.sur_les_composants(&u))
            };
            let forces: Vec<f64> = recues.iter().map(|r| part(r).unwrap_or(0.0)).collect();
            let Some(k) = (0..recues.len()).max_by(|a, b| forces[*a].total_cmp(&forces[*b])).filter(|k| forces[*k] > 1e-7) else { continue };
            let fort = &recues[k];
            let Some((_, audio)) = c.detecter(fort.onde.f, &self.frappe(t, i, fort), &self.pertes(t, i, fort.onde.f), &self.pertes(t, i, TON)) else { continue };
            for m in &toles {
                // Pour une onde que la voix module tout entiere.
                let entier = m.m.son(m.lit_cx(&audio) / std::f64::consts::SQRT_2, TON);
                let mut dit = |quoi, part: f64| {
                    let db = entier + 20.0 * part.max(1e-9).log10();
                    if db > OREILLE {
                        sons.push(Son { ou: m.ou, quoi, db });
                    }
                };
                let mut souffle = (bruit(fort.onde.f) / fort.champ).powi(2);
                for (j, r) in recues.iter().enumerate() {
                    // Une onde large n'entre que pour la part qui tombe dans la bande ; celle qui domine y fait taire les autres.
                    let ecart = r.onde.f - fort.onde.f;
                    let mut x = forces[j] / forces[k];
                    if j != k && r.onde.largeur > VOIX {
                        let large = (VOIX / r.onde.largeur).min(1.0).sqrt() / (1.0 + (2.0 * ecart / r.onde.largeur).powi(2)).sqrt();
                        x = x.max(r.champ / fort.champ * large);
                    }
                    let entend = if j == k { 1.0 } else if x > 0.9 { 0.5 } else { 0.5 * x * x };
                    if r.onde.voix > 0.0 {
                        dit(Quoi::Onde(j), entend * r.onde.voix);
                    }
                    if r.onde.ton > 0.0 {
                        // Des coups de courant : leur hauteur, si l'oreille peut la suivre.
                        dit(if r.onde.ton >= 20.0 { Quoi::Ton(r.onde.ton) } else { Quoi::Onde(j) }, entend);
                        if j != k {
                            souffle += x * x;
                        }
                    } else if r.onde.voix == 0.0 && j == k {
                        dit(Quoi::Onde(j), 0.3);
                    }
                    // Deux porteuses voisines battent.
                    if j != k && (20.0..15e3).contains(&ecart.abs()) {
                        dit(Quoi::Ton(ecart.abs()), x);
                    }
                }
                dit(Quoi::Souffle, souffle.sqrt());
            }
        }
        sons
    }

    /// Une voix de ce niveau (dB) devant cette piece : ce qu'en rendent les autres membranes du circuit.
    pub fn parler(&self, ou: P3, db: f64) -> Vec<Son> {
        let Some(t) = &self.topo else { return Vec::new() };
        let mut sons = Vec::new();
        for i in &t.ilots {
            let (Some(c), toles) = (&i.vif, self.toles(t, i)) else { continue };
            if !c.calme() {
                continue;
            }
            let x = c.toutes(&c.x);
            let exc: Vec<(usize, Cx)> = toles.iter().filter(|m| m.ou == ou).flat_map(|m| m.voix.iter().map(|(k, g)| (*k, Cx(g * m.capte(db, &x), 0.0)))).collect();
            if exc.is_empty() {
                continue;
            }
            let Some(u) = c.petit(TON, &exc, &self.pertes(t, i, TON)) else { continue };
            for m in toles.iter().filter(|m| m.ou != ou) {
                let db = m.m.son(m.lit_cx(&u), TON);
                if db > OREILLE {
                    sons.push(Son { ou: m.ou, quoi: Quoi::Voix, db });
                }
            }
        }
        sons
    }
    /// De combien cette voix fait varier les ondes que la machine lance (0 a 1) : ses circuits se rejouent, la voix a son plus haut
    /// et a son plus bas.
    pub fn moduler(&self, ou: P3, db: f64) -> f64 {
        self.epreuves(ou, db).into_iter().map(Epreuve::part).fold(0.0, f64::max)
    }
    /// Ses circuits, prets a etre rejoues devant cette voix : c'est long, et cela peut se faire a part.
    pub fn epreuves(&self, ou: P3, db: f64) -> Vec<Epreuve> {
        let Some(t) = &self.topo else { return Vec::new() };
        let mut l = Vec::new();
        for i in &t.ilots {
            let (Some(c), toles) = (&i.vif, self.toles(t, i)) else { continue };
            if i.ondes.is_empty() || i.antennes.is_empty() || c.chante().is_none() {
                continue;
            }
            let nn = i.noeuds.len();
            let miens: Vec<Tole> = toles.into_iter().filter(|m| m.ou == ou).collect();
            let (Some(v), false) = (c.vive(nn + i.bobines.len()), miens.is_empty()) else { continue };
            l.push(Epreuve { c: (**c).clone(), v, db, miens });
        }
        l
    }
}

/// Un circuit qui lance une onde, et la voix qu'on va dire devant ses membranes.
pub struct Epreuve {
    c: elec::circuit::Circuit,
    /// L'inconnue ou se lit l'onde : le courant de son antenne.
    v: usize,
    db: f64,
    miens: Vec<Tole>,
}
impl Epreuve {
    /// De combien l'onde varie (0 a 1).
    pub fn part(self) -> f64 {
        let Epreuve { mut c, v, db, miens } = self;
        // Une voix trop faible se perdrait dans le calcul : on force, et on ramene.
        let force = miens.iter().map(|m| (30e-3 / (m.m.capte(db, TON) * std::f64::consts::SQRT_2)).min(0.2 / m.m.serre(db))).fold(f64::INFINITY, f64::min).max(1.0);
        // Une note carree, trois demi-tours : ce que vaut l'onde au bout de chacun.
        let mut l = [0.0; 3];
        for (k, a) in l.iter_mut().enumerate() {
            let sens = [1.0, -1.0, 1.0][k] * force * std::f64::consts::SQRT_2;
            let pas = if k == 0 { 1.0 } else { 2.0 };
            for m in &miens {
                if let Moteur::Grains(_) = m.m.moteur {
                    // (g pour un, moins ce qu'il valait.)
                    let ([(a, g), (b, _)], part) = ([m.voix[0], m.voix[1]], m.m.serre(db));
                    let vaut = |s: f64| g / (1.0 + (part * s).clamp(-0.7, 0.7));
                    c.serrer(a, b, vaut(sens) - if k == 0 { g } else { vaut(-sens) });
                } else {
                    c.pousser(&m.voix.iter().map(|(k, g)| (*k, sens * pas * g * m.m.capte(db, TON))).collect::<Vec<_>>());
                }
            }
            c.franc = true;
            c.avancer(0.5 / TON, 60_000);
            *a = c.bouge(v);
        }
        ((l[2] - l[1]).abs() / (l[1] + l[2]).max(1e-15) / force).min(1.0)
    }
}
