//! Ce qu'on jette dans un creux, et ce que le feu en fait. Un fourneau n'est rien d'autre : des briques, du charbon, du minerai,
//! un trou en bas ou l'air entre et un en haut ou il sort. Les gaz le traversent (`fluides`), reagissent avec le tas (`chimie`)
//! et le chauffent ; ce qui fond coule vers le bas, ce qui se consume laisse descendre le reste.
use super::*;
use crate::chimie::{self, reagir, Air, VIDES};
use crate::matieres::Nature;
use crate::substances::{Groupe, CH4, CO, H2, HG_VAPEUR, SUBSTANCES, ZN_VAPEUR};

/// Ce qui se voit d'un tas dans un bloc.
#[derive(Clone, Debug, PartialEq)]
pub struct Tas {
    /// Une case de son creux, la hauteur de ses morceaux et celle de son bain au-dessus du bas du bloc (m).
    pub case: u16,
    pub morceaux: f64,
    pub bain: f64,
    pub t: f64,
    /// La substance la plus grosse des morceaux, celle du dessus du bain ; et brule-t-il ?
    pub solide: Option<usize>,
    pub fondu: Option<usize>,
    pub feu: bool,
}

/// Une ouverture plus etroite que cela retient les morceaux (m2).
fn passe() -> f64 {
    4.0 * cube() * cube()
}
/// L'ordre ou se rangent les bains, du plus lourd au plus leger.
const BAINS: [Groupe; 5] = [Groupe::Metal, Groupe::Fer, Groupe::Matte, Groupe::Scorie, Groupe::Sel];

/// Deux corps qui se touchent : ce qui passe de l'un (a `ta`) a l'autre pendant `dt`, sans depasser leur moyenne (J).
fn partage(ta: f64, ca: f64, tb: f64, cb: f64, ha: f64, dt: f64) -> f64 {
    let c = ca * cb / (ca + cb).max(1e-12);
    if c <= 0.0 { 0.0 } else { c * (ta - tb) * (1.0 - (-ha * dt / c).exp()) }
}
/// La temperature de ces gaz et de cette vapeur, d'apres leur enthalpie (J).
fn a_pression(m: &Melange, vapeur: f64, h: f64) -> f64 {
    let nr = m.nr + vapeur * R_VAPEUR;
    let mut t = 500.0;
    for _ in 0..12 {
        let e = m.u(t) + vapeur * eau::eau(t).u0 + nr * t - h;
        t = (t - e / (m.cv(t) + vapeur * 1700.0 + nr).max(1e-12)).clamp(60.0, 6000.0);
    }
    t
}
fn rayonne(a: f64, b: f64) -> f64 {
    SIGMA * (a * a + b * b) * (a + b)
}

/// Ce qu'une paroi qui conduit mal oppose, de sa peau a son milieu (m2 K/W).
pub(crate) fn epaisseur(p: &Posee, m: usize) -> f64 {
    let mo = &p.analyse.morceaux[m];
    let c = mo.corps.m();
    if c.nature != Nature::Isolant || c.conduction <= 0.0 {
        return 0.0;
    }
    let aire = mo.a_l_air + mo.enfermee + mo.au_vide + mo.au_bord.iter().sum::<f64>();
    mo.volume / aire.max(cube() * cube()) / c.conduction
}

impl Volume {
    /// Un creux plein de gaz, une fois sa pression etablie : ses gaz et sa vapeur, leur enthalpie, leur temperature, et la place
    /// qu'ils prendraient.
    pub(super) fn contenu(&self, pression: f64) -> ((Gaz, f64), f64, f64, f64) {
        let mel = self.melange();
        let vapeur = (self.eau - self.rosee).max(0.0);
        let h = self.u - self.rosee * eau::eau(self.etat.t).ul + pression * self.place();
        let t = a_pression(&mel, vapeur, h);
        ((self.gaz, vapeur), h, t, ((mel.nr + vapeur * R_VAPEUR) * t / pression).max(1e-9 * pave3()))
    }
    /// Y brule-t-il quelque chose, ou un gaz peut-il y bruler ?
    pub(super) fn brule(&self) -> bool {
        self.remue > 0.0 || self.flambe()
    }
    pub(super) fn flambe(&self) -> bool {
        self.charge.as_ref().is_some_and(|c| c.vif()) || self.gaz[CO] + self.gaz[H2] + self.gaz[CH4] > 1e-6 * pave3()
    }
    /// Le milieu de sa hauteur (m).
    pub(super) fn milieu(&self) -> f64 {
        let haut = (0..N).rev().find(|j| self.couches[*j] > 0).unwrap_or(0) + 1;
        let bas = (0..N).find(|j| self.couches[*j] > 0).unwrap_or(0);
        pave() * self.ou[1] as f64 + 0.5 * (haut + bas) as f64 * cube()
    }
    pub(super) fn entasser(&mut self, c: &Charge) {
        self.charge.get_or_insert_with(Default::default).verse(c);
        self.remue = 5.0;
        self.encombrer();
    }
    pub(super) fn encombrer(&mut self) {
        if self.charge.as_ref().is_some_and(|c| c.vide()) {
            self.charge = None;
        }
        self.encombre = self.charge.as_ref().map_or(0.0, |c| {
            let (s, l) = c.place();
            s + l
        });
    }
    /// La place que tient son tas, vides compris (m3).
    fn foison(&self) -> f64 {
        self.charge.as_ref().map_or(0.0, |c| {
            let (s, l) = c.place();
            (s / (1.0 - VIDES)).max(s + l)
        })
    }
    /// Jusqu'ou montent le bain et les morceaux (m, dans le monde).
    pub(super) fn niveaux(&self) -> (f64, f64) {
        let y0 = pave() * self.ou[1] as f64;
        let fond = (0..N).find(|j| self.couches[*j] > 0).unwrap_or(0);
        let bas = y0 + fond as f64 * cube();
        let Some(c) = &self.charge else { return (bas, bas) };
        let (s, l) = c.place();
        let monte = |mut v: f64, creux: &dyn Fn(f64) -> f64| {
            let mut y = bas;
            for j in fond..N {
                let place = self.couches[j] as f64 * cube().powi(3) * creux(y0 + (j as f64 + 0.5) * cube());
                if place <= 0.0 {
                    continue;
                }
                y = y0 + (j as f64 + (v / place).min(1.0)) * cube();
                v -= place;
                if v <= 0.0 {
                    break;
                }
            }
            y
        };
        let tas = if s > 1e-9 * pave3() { monte(s / (1.0 - VIDES), &|_| 1.0) } else { bas };
        let bain = if l > 1e-9 * pave3() { monte(l, &|y| if y < tas { VIDES } else { 1.0 }) } else { bas };
        (bain, tas)
    }
    /// L'aire d'une tranche a cette hauteur (m2).
    fn dalle(&self, y: f64) -> f64 {
        let j = (((y - pave() * self.ou[1] as f64) / cube() - 1e-6).max(0.0) as usize).min(N - 1);
        (0..N).map(|d| self.couches[(j + d).min(N - 1)]).find(|c| *c > 0).unwrap_or(1) as f64 * cube() * cube()
    }
}

impl Fluides {
    /// Ce qui tombe ou coule dehors.
    pub(super) fn renverser(&mut self, ou: P3, c: Charge) {
        self.sorties.entry(ou).or_default().coulee.get_or_insert_with(Default::default).verse(&c);
    }
    pub(super) fn fumer(&mut self, ou: P3, g: &Gaz, t: f64) {
        if t < 320.0 {
            return;
        }
        let s = self.sorties.entry(ou).or_default();
        s.fumee += substances::total(g);
        s.chaud = s.chaud.max(t);
        let mut chaleur = 1100.0 * substances::total(g) * (t - 288.0);
        if t > 800.0 {
            let reste = 10.1e6 * g[CO] + 120e6 * g[H2] + 50e6 * g[CH4];
            s.flamme += reste;
            chaleur += reste;
        }
        *self.chaleurs.entry(ou).or_default() += chaleur;
    }

    /// Ce qu'un tas oppose aux gaz qui passent par cette ouverture (Ergun) : pour mu / rho m, et pour m2 / rho.
    pub(super) fn lit(&self, l: &Lien) -> (f64, f64) {
        let mut r = (0.0, 0.0);
        for b in [l.a, l.b] {
            let Bout::Volume(v) = b else { continue };
            let v = &self.volumes[v];
            let Some(c) = &v.charge else { continue };
            let (_, tas) = v.niveaux();
            let bas = pave() * v.ou[1] as f64;
            let (long, section) = if l.dessus != 0 {
                (0.5 * (tas - bas).max(0.0), v.section(1))
            } else if l.couches[0].0 < tas {
                let axe = l.face.unwrap_or(0) / 2;
                (0.5 * v.etendue[axe] as f64 * cube(), v.section(axe))
            } else {
                continue;
            };
            let (d, e) = (c.grain(), VIDES);
            r.0 += 150.0 * (1.0 - e) * (1.0 - e) / (e.powi(3) * d * d) * long / section;
            r.1 += 1.75 * (1.0 - e) / (e.powi(3) * d) * long / (section * section);
        }
        r
    }

    /// Un gaz leger sous un gaz lourd, ou a cote : ils se croisent dans l'ouverture (Epstein), et le feu trouve son air.
    pub(super) fn tourbillonner(&mut self, dt: f64) -> f64 {
        for n in 0..self.liens.len() {
            self.liens[n].mele = [0.0; 2];
            let l = &self.liens[n];
            if !l.gros {
                continue;
            }
            let (ra, rb) = (self.regard(l.a), self.regard(l.b));
            let (ga, gb) = (ra.gaz, rb.gaz);
            if ga <= 0.0 || gb <= 0.0 || (ga - gb).abs() < 0.15 {
                continue;
            }
            let y = l.couches[0].0;
            let moyen = 0.5 * (ga + gb);
            let g_ = G * (ga - gb).abs() / moyen;
            let q = if l.dessus != 0 {
                let haut_lourd = if l.dessus > 0 { ga > gb } else { gb > ga };
                if !haut_lourd || ra.en(y + 1e-6 * l.dessus as f64).1 || rb.en(y - 1e-6 * l.dessus as f64).1 {
                    continue;
                }
                0.055 * l.aire.powf(1.25) * g_.sqrt()
            } else {
                if ra.en(y + 0.5 * cube()).1 || rb.en(y + 0.5 * cube()).1 {
                    continue;
                }
                0.1 * l.aire * (g_ * l.couches.len() as f64 * cube()).sqrt()
            };
            // Un courant franc les emporte dans le meme sens.
            let net = l.gaz.abs() / if l.gaz > 0.0 { ga } else { gb };
            let q = (q - 0.4 * net).max(0.0) * dt;
            if q <= 0.0 {
                continue;
            }
            let (a, b) = (l.a, l.b);
            let a_lui = |b: Bout| if let Bout::Volume(v) = b { let v = &self.volumes[v]; if v.ouverte { f64::INFINITY } else { 0.2 * v.etat.gaz } } else { f64::INFINITY };
            let q = q.min(a_lui(a)).min(a_lui(b));
            self.passer(n, a, b, q * ga, true);
            self.passer(n, b, a, q * gb, true);
            self.liens[n].mele = [q * ga / dt, q * gb / dt];
        }
        0.0
    }

    /// Un pas de tous les tas : ils reagissent, chauffent, fondent, coulent et descendent. Vrai si rien n'y change.
    pub(super) fn fourneaux(&mut self, pieces: &mut [Posee], dt: f64) -> bool {
        if self.volumes.iter().all(|v| v.charge.is_none() && !v.brule() && v.gaz[ZN_VAPEUR] + v.gaz[HG_VAPEUR] < 1e-9 * pave3()) {
            return true;
        }
        let mut calme = true;
        for n in 0..self.volumes.len() {
            let vapeurs = self.volumes[n].gaz[ZN_VAPEUR] + self.volumes[n].gaz[HG_VAPEUR] > 1e-7 * pave3();
            if !self.volumes[n].vif || (self.volumes[n].charge.is_none() && !self.volumes[n].brule() && !vapeurs) {
                continue;
            }
            let etincelle = self.etincelles.contains(&self.volumes[n].ou);
            if self.volumes[n].ouverte {
                calme &= self.foyer_ouvert(n, dt, etincelle);
            } else if self.volumes[n].fait {
                // Il a deja brule, le long du courant.
                self.volumes[n].fait = false;
            } else {
                let v = &mut self.volumes[n];
                if vapeurs && v.charge.is_none() && v.etat.t < 1200.0 {
                    // Un condenseur : la vapeur d'un metal s'y pose.
                    v.charge = Some(Box::new(Charge { t: v.etat.t, ..Default::default() }));
                }
                let e = v.etat;
                let (_, tas) = v.niveaux();
                let bas = pave() * v.ou[1] as f64 + (0..N).find(|j| v.couches[*j] > 0).unwrap_or(0) as f64 * cube();
                let noye = if e.liquide - v.rosee > 1e-3 * pave3() { ((v.niveau - bas) / (tas - bas).max(1e-3 * pave())).clamp(0.0, 1.0) } else { 0.0 };
                let aire = v.dalle(v.niveaux().0);
                let mut vapeur = e.vapeur;
                let mut air = Air { gaz: &mut v.gaz, vapeur: &mut vapeur, u: &mut v.u, volume: e.gaz.max(1e-4 * pave3()), t: e.t };
                reagir(v.charge.as_deref_mut(), &mut air, aire, dt, etincelle);
                v.eau += vapeur - e.vapeur;
                v.encombrer();
                if let Some(c) = v.charge.as_deref_mut() {
                    // Les gaz passent entre les morceaux, et prennent leur chaleur.
                    let gaz = Melange::de(&v.gaz);
                    let e = eau::etat(&gaz, v.eau, v.u, (v.geom + v.ecart + v.delta - v.encombre).max(0.02 * v.geom + 1e-6 * pave3()), e.t);
                    let (s, l) = c.place();
                    let peau = 6.0 * s / c.grain() + if l > 0.0 { aire } else { 0.0 };
                    let q = partage(e.t, gaz.cv(e.t) + e.vapeur * 1600.0, c.t, c.capacite(), 40.0 * peau, dt);
                    // L'eau qui touche un tas brulant bout.
                    let q = q + if e.liquide > 1e-6 * pave3() { partage(e.t, e.liquide * 4186.0, c.t, c.capacite(), 800.0 * peau, dt) } else { 0.0 };
                    // Ce qui est sous l'eau ne brule plus.
                    c.braise = c.braise.min(1.0 - noye);
                    v.u -= q;
                    c.u += q;
                    c.temperer();
                }
            }
            calme &= !self.volumes[n].brule();
            self.cuire(n, pieces, dt);
        }
        self.etincelles.clear();
        self.descendre(dt);
        for v in &mut self.volumes {
            v.remue = (v.remue - dt).max(0.0);
            if let Some(c) = v.charge.as_deref_mut().filter(|c| c.braise > 0.0 && !chimie::combustible(c)) {
                c.braise = 0.0;
            }
            v.encombrer();
        }
        calme
    }

    /// Un creux ou il n'y a que des gaz et un tas : l'air qui vient d'arriver y brule, et passe sa chaleur aux morceaux.
    pub(super) fn bruler(&mut self, n: usize, pression: f64, dt: f64) {
        let v = &mut self.volumes[n];
        let vapeurs = v.gaz[ZN_VAPEUR] + v.gaz[HG_VAPEUR] > 1e-7 * pave3();
        v.fait = true;
        if v.charge.is_none() && !v.brule() && !vapeurs {
            return;
        }
        let (_, _, t, place) = v.contenu(pression);
        if vapeurs && v.charge.is_none() && t < 1200.0 {
            // Un condenseur : la vapeur d'un metal s'y pose.
            v.charge = Some(Box::new(Charge { t, ..Default::default() }));
        }
        let aire = v.dalle(v.niveaux().0);
        let mut vapeur = (v.eau - v.rosee).max(0.0);
        let etincelle = self.etincelles.contains(&v.ou);
        reagir(v.charge.as_deref_mut(), &mut Air { gaz: &mut v.gaz, vapeur: &mut vapeur, u: &mut v.u, volume: place, t }, aire, dt, etincelle);
        v.eau = vapeur + v.rosee;
        v.encombrer();
        let (_, _, t, _) = v.contenu(pression);
        let mel = v.melange();
        if let Some(c) = v.charge.as_deref_mut() {
            // Les gaz passent entre les morceaux, et prennent leur chaleur.
            let (s, l) = c.place();
            let peau = 6.0 * s / c.grain() + if l > 0.0 { aire } else { 0.0 };
            let q = partage(t, mel.cv(t) + mel.nr + vapeur * 2000.0, c.t, c.capacite(), 40.0 * peau, dt);
            v.u -= q;
            let cap = c.capacite();
            c.chauffer(q, cap);
        }
    }

    /// Un tas a l'air libre : l'air qu'on y souffle, celui qui y vient tout seul, et ce qui s'en va en fumee.
    fn foyer_ouvert(&mut self, n: usize, dt: f64, etincelle: bool) -> bool {
        let v = &mut self.volumes[n];
        let (mut gaz, mut vapeur, mut u) = std::mem::take(&mut v.souffle);
        let ou = v.ou;
        let Some(c) = v.charge.as_deref_mut() else {
            self.perdre(ou, &gaz, vapeur, u, true);
            return true;
        };
        let x = self.exterieurs[v.exterieur].1;
        let aire = v.couches.iter().rev().find(|k| **k > 0).map_or(cube() * cube(), |k| *k as f64 * cube() * cube());
        let sous_l_eau = x.densite > 100.0 || v.eau > 1.0;
        if c.vif() && !sous_l_eau {
            // L'air qui descend vers un feu, le long de ses bords.
            let tb = if c.braise > 0.0 { c.t.max(700.0) } else { c.t };
            let rho = x.densite.min(1.5);
            let leger = (1.0 - x.temperature / tb).max(0.0);
            let m = (0.055 * aire.powf(1.25) * (G * leger).sqrt() + 0.002 * aire) * rho * dt;
            let (g, h) = du_dehors(&x, m);
            self.bilan.souffle(&g, 1.0);
            self.bilan.energie += h;
            gaz.iter_mut().zip(&g).for_each(|(a, b)| *a += b);
            u += h;
        }
        let mel = Melange::de(&gaz);
        if mel.kg + vapeur > 1e-9 * pave3() {
            // `u` compte leur enthalpie : a pression constante, l'air du dehors leur fait place.
            let nr = mel.nr + vapeur * R_VAPEUR;
            let place = |t: f64| nr * t / x.pression.max(1e3);
            let t = a_pression(&mel, vapeur, u);
            let mut interne = u - nr * t;
            reagir(Some(c), &mut Air { gaz: &mut gaz, vapeur: &mut vapeur, u: &mut interne, volume: place(t), t }, aire, dt, etincelle);
            let mel = Melange::de(&gaz);
            let nr2 = mel.nr + vapeur * R_VAPEUR;
            let t2 = a_pression(&mel, vapeur, interne + nr * t);
            let (s, l) = c.place();
            let peau = 6.0 * s / c.grain() + if l > 0.0 { aire } else { 0.0 };
            let q = partage(t2, mel.cv(t2) + nr2 + vapeur * 1600.0, c.t, c.capacite(), 40.0 * peau, dt);
            c.u += q;
            let sort = t2 - q / (mel.cv(t2) + nr2 + vapeur * 1600.0).max(1e-9);
            // Ce qui a change de moles a pousse l'air du dehors, ou l'a laisse revenir.
            let h = interne + nr * t - q;
            self.perdre(ou, &gaz, vapeur, h, true);
            self.fumer(ou, &gaz, sort);
        }
        let v = &mut self.volumes[n];
        let c = v.charge.as_deref_mut().unwrap();
        // Il rayonne vers le ciel, et l'air le refroidit ; l'eau l'eteint.
        let cap = c.capacite();
        let t = c.t;
        let q = partage(t, cap, x.temperature, 1e12, aire * (0.8 * rayonne(t, x.temperature) + 10.0), dt);
        c.u -= q;
        self.bilan.energie -= q;
        if v.eau > 1e-3 * pave3() {
            let q = partage(v.etat.t, v.eau * 4186.0, c.t, cap, 2000.0 * aire, dt);
            v.u -= q;
            c.u += q;
            c.braise = 0.0;
        }
        c.temperer();
        !v.brule()
    }

    /// Le tas et ses parois.
    fn cuire(&mut self, n: usize, pieces: &mut [Posee], dt: f64) {
        let v = &mut self.volumes[n];
        let (bain, tas) = v.niveaux();
        let (haut, y0) = (bain.max(tas), pave() * v.ou[1] as f64);
        let dalle = v.dalle(haut);
        let Some(c) = v.charge.as_deref_mut() else { return };
        let cap = c.capacite();
        if cap <= 0.0 {
            return;
        }
        let (depart, t0) = (c.u, c.t);
        let sec: f64 = v.murs.iter().map(|(_, a)| a.iter().enumerate().map(|(j, a)| *a as f64 * (1.0 - ((haut - y0) / cube() - j as f64).clamp(0.0, 1.0))).sum::<f64>()).sum();
        for ((k, m), aires) in &v.murs {
            let p = &mut pieces[*k];
            if p.casse[*m] {
                continue;
            }
            let touche: f64 = aires.iter().enumerate().map(|(j, a)| *a as f64 * ((haut - y0) / cube() - j as f64).clamp(0.0, 1.0)).sum();
            let vu = (aires.iter().map(|a| *a as f64).sum::<f64>() - touche) / sec.max(cube() * cube()) * dalle;
            let (tm, tc) = (p.temperature[*m], c.t);
            let r = rayonne(tm, tc);
            let h = touche * (40.0 + 0.4 * r + if bain > tas { 300.0 } else { 0.0 }) + vu.min(dalle) * 0.7 * r;
            if h <= 0.0 || (tm - tc).abs() < 1e-3 {
                continue;
            }
            // Ce que la paroi oppose, de sa peau a son coeur.
            let aire = (touche + vu).max(1e-9);
            let h = h / (1.0 + h / aire * epaisseur(p, *m));
            let cm = p.analyse.morceaux[*m].capacite * p.reste[*m].max(0.01);
            let q = partage(tm, cm, tc, cap, h, dt);
            p.temperature[*m] -= q / cm;
            c.u += q;
            c.t += q / cap;
        }
        let q = c.u - depart;
        c.u = depart;
        c.t = t0;
        c.chauffer(q, cap);
    }

    /// Ce qui est fondu coule par ou il peut, les morceaux descendent la ou il y a de la place ; et deux tas qui se touchent se
    /// chauffent.
    fn descendre(&mut self, dt: f64) {
        for n in 0..self.liens.len() {
            let l = &self.liens[n];
            if !l.gros {
                continue;
            }
            for sens in [true, false] {
                let l = &self.liens[n];
                let (de, vers) = if sens { (l.a, l.b) } else { (l.b, l.a) };
                let Bout::Volume(d) = de else { continue };
                let Some(c) = &self.volumes[d].charge else { continue };
                let dessus = (l.dessus > 0) == sens && l.dessus != 0;
                if l.dessus != 0 && !dessus {
                    continue;
                }
                // Le bain : ce qui se trouve a la hauteur du seuil passe, comme un liquide pousse par son poids.
                let seuil = l.couches[0].0;
                let (bain, _) = self.volumes[d].niveaux();
                let en_face = match vers {
                    Bout::Volume(w) if !dessus => self.volumes[w].niveaux().0,
                    _ => f64::NEG_INFINITY,
                };
                let charge = bain - seuil.max(en_face);
                if charge > 1e-4 * pave3() {
                    let haut = l.couches.len() as f64 * cube();
                    let passage = if dessus { l.aire } else { l.aire * (charge / haut).min(1.0) };
                    let q = 0.6 * passage * (2.0 * G * charge).sqrt() * dt;
                    // Les bains s'etagent du plus lourd au plus leger.
                    let mut y = pave() * self.volumes[d].ou[1] as f64 + (0..N).find(|j| self.volumes[d].couches[*j] > 0).unwrap_or(0) as f64 * cube();
                    let place = |g: Groupe| (0..SUBSTANCES.len()).filter(|k| c.kg[*k] > 0.0 && c.groupe_de(*k) == g).map(|k| c.kg[k] / SUBSTANCES[k].densite * c.fondu(k)).sum::<f64>();
                    let total: f64 = BAINS.iter().map(|g| place(*g)).sum();
                    let profond = bain - y;
                    let mut choix = None;
                    for g in BAINS {
                        let v = place(g);
                        if v <= 0.0 {
                            continue;
                        }
                        y += profond * v / total;
                        if y > seuil + 1e-4 * pave() {
                            choix = Some((g, v));
                            break;
                        }
                    }
                    if let Some((g, v)) = choix.filter(|x| c.fonte.part[x.0 as usize] > 0.4) {
                        // Un laitier est pateux.
                        let f = (q * if g == Groupe::Scorie { 0.2 } else { 1.0 } / v).min(0.5);
                        let (sort, recoit) = (l.sort, l.recoit);
                        let c = self.volumes[d].charge.as_deref_mut().unwrap();
                        let fondu: Vec<f64> = (0..SUBSTANCES.len()).map(|k| if c.kg[k] > 0.0 && c.groupe_de(k) == g { f * c.fondu(k) } else { 0.0 }).collect();
                        let coule = c.prend(|k| fondu[k]);
                        self.volumes[d].encombrer();
                        self.arriver(vers, recoit, sort, coule);
                    }
                }
                // Les morceaux.
                let l = &self.liens[n];
                let (sort, aire, recoit) = (l.sort, l.aire, l.recoit);
                let plein = self.volumes[d].foison();
                if dessus && aire >= passe() && plein > 1e-6 * pave3() {
                    let place = match (vers, recoit) {
                        (Bout::Volume(w), _) | (Bout::Dehors(_), Some(w)) => (0.97 * self.volumes[w].geom - self.volumes[w].foison()).max(0.0),
                        (Bout::Dehors(_), None) => f64::INFINITY,
                    };
                    let f = (place.min(0.3 * aire * dt) / plein).min(1.0);
                    if f > 1e-6 {
                        let c = self.volumes[d].charge.as_deref_mut().unwrap();
                        let solide: Vec<f64> = (0..SUBSTANCES.len()).map(|k| f * (1.0 - c.fondu(k))).collect();
                        let tombe = c.prend(|k| solide[k]);
                        // Les gaz lui cedent la place, et montent prendre la sienne.
                        let (s, l) = tombe.place();
                        let gaz = self.regard(vers).gaz;
                        if gaz > 0.0 && !self.volumes[d].ouverte {
                            self.passer(n, vers, de, (s + l) * gaz, true);
                        }
                        self.volumes[d].encombrer();
                        self.arriver(vers, recoit, sort, tombe);
                    }
                }
            }
            // La chaleur d'un lit a l'autre : ses morceaux se touchent et rayonnent.
            let l = &self.liens[n];
            if let (Bout::Volume(a), Bout::Volume(b)) = (l.a, l.b) {
                let (aire, long) = (l.aire, if l.dessus != 0 { 0.5 } else { 0.3 });
                if let (Some(x), Some(y)) = (&self.volumes[a].charge, &self.volumes[b].charge) {
                    let (tx, ty) = (x.t, y.t);
                    if (tx - ty).abs() > 1.0 {
                        let k = 0.3 + 4.0 * SIGMA * x.grain().max(y.grain()) * (0.5 * (tx + ty)).powi(3);
                        let (cx, cy) = (x.capacite(), y.capacite());
                        let q = partage(tx, cx, ty, cy, k * aire / long, dt);
                        for (v, q, cap) in [(a, -q, cx), (b, q, cy)] {
                            self.volumes[v].charge.as_deref_mut().unwrap().chauffer(q, cap);
                        }
                    }
                }
            }
        }
    }

    fn arriver(&mut self, vers: Bout, recoit: Option<usize>, sort: P3, c: Charge) {
        if c.vide() {
            return;
        }
        match (vers, recoit) {
            (Bout::Volume(w), _) | (Bout::Dehors(_), Some(w)) => {
                self.volumes[w].entasser(&c);
                if !self.volumes[w].vif {
                    self.reveil = true;
                }
            }
            (Bout::Dehors(_), None) => self.renverser(sort, c),
        }
    }

    /// Le creux de ce bloc ou l'on peut jeter quelque chose : une cuve ouverte d'abord, puis le plus grand de ceux qui donnent sur
    /// l'air.
    pub(super) fn ouvert(&self, ou: P3) -> Option<usize> {
        let s = self.place.get(&ou).map(|s| &self.sites[*s])?;
        let libres: BTreeSet<usize> = self.liens_libres(ou);
        // Une fente dans l'epaisseur d'un mur n'est pas le four : si son grand creux est ferme, il est ferme.
        let grand = site_lot(s).map(|v| self.volumes[v].geom).fold(0.0, f64::max);
        site_lot(s).filter(|v| (self.volumes[*v].ouverte || libres.contains(v)) && self.volumes[*v].geom > 0.15 * grand).max_by(|a, b| {
            let cle = |v: usize| (self.volumes[v].ouverte, self.volumes[v].geom);
            cle(*a).partial_cmp(&cle(*b)).unwrap()
        })
    }
    /// Les creux de ce bloc qu'une ouverture assez large relie a l'air, d'apres les cases (les ouvertures d'un creux qui dort ne sont
    /// pas gardees).
    fn liens_libres(&self, ou: P3) -> BTreeSet<usize> {
        let s = &self.sites[self.place[&ou]];
        let mut n: BTreeMap<usize, usize> = BTreeMap::new();
        for f in 0..6 {
            for k in 0..256 {
                let c = du_plat(f, k);
                let v = s.vol[rang(c)];
                if v == 0 || v == DEHORS {
                    continue;
                }
                let libre = match s.cotes[f] {
                    Cote::Libre(e) => self.exterieurs[e].1.densite < 100.0,
                    Cote::Site(t) => self.sites[t].vol[rang(du_plat(f ^ 1, k))] == DEHORS,
                    Cote::Mur => false,
                };
                if libre {
                    *n.entry(s.base + v as usize - 1).or_default() += 1;
                }
            }
        }
        n.into_iter().filter(|x| x.1 >= 4).map(|x| x.0).collect()
    }

    /// Jette un tas par une ouverture de ce bloc ; rend ce qui n'entre pas.
    pub fn charger(&mut self, ou: P3, c: Charge) -> Charge {
        match self.ouvert(ou) {
            Some(v) => self.entasser(v, c),
            None => c,
        }
    }
    /// Une tremie a sa propre bouche dans le mur : elle verse dans le grand creux du bloc, meme porte fermee.
    pub fn verser_dedans(&mut self, ou: P3, c: Charge) -> Charge {
        let grand = self.volumes_de(ou).iter().map(|v| v.geom).fold(0.0, f64::max);
        match self.ouvert(ou).or_else(|| self.volumes.iter().position(|v| v.ou == ou && v.geom == grand)) {
            Some(v) => self.entasser(v, c),
            None => c,
        }
    }
    fn entasser(&mut self, v: usize, mut c: Charge) -> Charge {
        let vol = &mut self.volumes[v];
        let libre = (0.95 * vol.geom - vol.foison() - if vol.ouverte { 0.0 } else { vol.etat.liquide * vol.etat.vl }).max(0.0);
        let (s, l) = c.place();
        let veut = (s / (1.0 - VIDES)).max(s + l);
        let f = (libre / veut.max(1e-12)).min(1.0);
        if f <= 1e-6 {
            return c;
        }
        let entre = if f >= 1.0 { std::mem::take(&mut c) } else { c.prend(|_| f) };
        vol.entasser(&entre);
        let eveille = !vol.vif && vol.brule();
        if eveille {
            self.rebrancher();
        }
        self.etats();
        c
    }

    /// La place qu'il reste pour un tas dans ce bloc (m3), s'il s'y trouve un creux ou l'on peut mettre la main.
    pub fn libre(&self, ou: P3) -> Option<f64> {
        let v = &self.volumes[self.place.get(&ou).and_then(|_| self.ouvert(ou))?];
        Some((0.95 * v.geom - v.foison() - if v.ouverte { 0.0 } else { v.etat.liquide * v.etat.vl }).max(0.0))
    }
    /// Reprend a la main, dans ce bloc, ce que `part` dit de chaque substance (de 0 a 1).
    pub fn reprendre(&mut self, ou: P3, part: impl Fn(&Charge, usize) -> f64) -> Option<Charge> {
        let v = self.ouvert(ou).filter(|v| self.volumes[*v].charge.is_some())?;
        let vol = &mut self.volumes[v];
        let c = vol.charge.as_deref_mut().unwrap();
        let l: Vec<f64> = (0..SUBSTANCES.len()).map(|k| if c.kg[k] > 0.0 { part(c, k) } else { 0.0 }).collect();
        let pris = c.prend(|k| l[k]);
        vol.encombrer();
        self.etats();
        (!pris.vide()).then_some(pris)
    }

    /// Ce qu'une main (ou une pince, si c'est chaud) sort d'ici, `max` kilos au plus : les metaux d'abord, puis le reste, sorte par
    /// sorte. Ce qui a fondu ensemble vient ensemble ; ce qui est fondu ou dissous ne se prend pas.
    pub(crate) fn ramasser(&mut self, ou: P3, max: f64) -> Result<Charge, Refus> {
        let v = self.ouvert(ou).filter(|v| self.volumes[*v].charge.is_some()).ok_or(Refus::Rien)?;
        let vol = &self.volumes[v];
        let c = vol.charge.as_deref().unwrap();
        let (mut choix, mut refus): (Option<(u8, f64, Vec<(usize, f64)>)>, Refus) = (None, Refus::Rien);
        let mut lots: Vec<(u8, Vec<(usize, f64)>)> = Vec::new();
        for (k, m) in c.present() {
            let m = m - vol.dissous(k);
            if m < 1e-6 * pave3() {
                continue;
            }
            if c.fondu(k) > 0.1 {
                refus = Refus::Fondu;
                continue;
            }
            let (rang, ensemble) = match SUBSTANCES[k].groupe {
                Groupe::Fer | Groupe::Metal => (0, c.allie),
                Groupe::Matte => (1, true),
                Groupe::Scorie | Groupe::Sel => (2, true),
                _ if c.braise > 0.0 => {
                    refus = if refus == Refus::Rien { Refus::Feu } else { refus };
                    continue;
                }
                _ => (3, false),
            };
            match lots.iter_mut().find(|l| ensemble && l.0 == rang) {
                Some(l) => l.1.push((k, m)),
                None => lots.push((rang, vec![(k, m)])),
            }
        }
        for (rang, l) in lots {
            let kg: f64 = l.iter().map(|x| x.1).sum();
            if choix.as_ref().is_none_or(|c| rang < c.0 || rang == c.0 && kg > c.1) {
                choix = Some((rang, kg, l));
            }
        }
        let Some((_, kg, l)) = choix else { return Err(refus) };
        let f = (max / kg).min(1.0);
        self.reprendre(ou, |c, k| l.iter().find(|x| x.0 == k).map_or(0.0, |x| f * x.1 / c.kg[k])).ok_or(Refus::Rien)
    }

    /// Une flamme approchee : le tas prend, les gaz s'allument.
    pub(crate) fn allumer(&mut self, ou: P3) -> bool {
        let Some(s) = self.place.get(&ou).copied() else { return false };
        let lot = site_lot(&self.sites[s]);
        let mut pris = false;
        for v in lot {
            let v = &mut self.volumes[v];
            if v.gaz[CO] + v.gaz[H2] + v.gaz[CH4] > 1e-6 * pave3() {
                pris = true;
            }
            if v.eau > 1e-3 * pave3() {
                continue;
            }
            if let Some(c) = v.charge.as_deref_mut().filter(|c| chimie::combustible(c)) {
                c.braise = c.braise.max(0.05);
                pris = true;
            }
        }
        if pris {
            self.etincelles.insert(ou);
            self.rebrancher();
            self.etats();
        }
        pris
    }

    /// Les tas de ce bloc, pour les montrer et les mesurer.
    pub fn tas(&self, ou: P3) -> Vec<Tas> {
        self.volumes_de(ou).iter().filter(|v| !self.sites[v.site].tourne).filter_map(|v| {
            let c = v.charge.as_deref()?;
            let (bain, tas) = v.niveaux();
            let y0 = pave() * ou[1] as f64;
            let bas = y0 + (0..N).find(|j| v.couches[*j] > 0).unwrap_or(0) as f64 * cube();
            let gros = |fondu: bool| (0..SUBSTANCES.len()).filter(|k| c.kg[*k] > 1e-6 * pave3()).map(|k| (k, c.kg[k] / SUBSTANCES[k].densite * if fondu { c.fondu(k) } else { 1.0 - c.fondu(k) })).filter(|x| x.1 > 1e-9).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
            let dessus = BAINS.iter().rev().find_map(|g| (0..SUBSTANCES.len()).filter(|k| c.kg[*k] * c.fondu(*k) > 1e-3 * pave3() && c.groupe_de(*k) == *g).max_by(|a, b| c.kg[*a].total_cmp(&c.kg[*b])));
            Some(Tas { case: v.graine, morceaux: if tas > bas { tas - y0 } else { 0.0 }, bain: if bain > bas { bain - y0 } else { 0.0 }, t: c.t, solide: gros(false), fondu: dessus, feu: c.braise > 0.5 && c.t > 800.0 })
        }).collect()
    }
    /// Les lumens que ses braises et ses bains jettent dehors, par deux decimetres carres d'ouvertures.
    pub fn lueur(&self, ou: P3) -> f64 {
        self.volumes_de(ou).iter().filter_map(|v| v.charge.as_deref()).map(|c| 0.02 * SIGMA * c.t.powi(4) * crate::matieres::lumens_par_watt(c.t)).sum()
    }
    /// Ce que pesent les atomes des creux et des tas, element par element (kg), et toute leur energie, celle des liaisons comprise
    /// (J) : pour s'assurer que rien ne se perd.
    pub fn inventaire(&self) -> (Vec<f64>, f64) {
        let (mut l, mut e) = (vec![0.0; substances::ELEMENTS.len()], 0.0);
        for v in self.volumes.iter().filter(|v| v.vif || v.charge.is_some()) {
            compter(&mut l, &mut e, &v.gaz, v.eau, v.charge.as_deref());
            e += v.u;
        }
        (l, e)
    }
}

/// Ajoute a un inventaire des gaz, de l'eau et un tas.
pub fn compter(l: &mut [f64], e: &mut f64, gaz: &Gaz, eau: f64, charge: Option<&Charge>) {
    let mut pose = |k: usize, kg: f64| {
        let f = &substances::fiches()[k];
        let mol = kg / f.molaire;
        let m: f64 = f.atomes.iter().map(|(a, n)| substances::ELEMENTS[*a].1 * n).sum();
        f.atomes.iter().for_each(|(a, n)| l[*a] += kg * substances::ELEMENTS[*a].1 * n / m);
        *e += mol * f.e0;
    };
    gaz.iter().enumerate().for_each(|(k, m)| pose(k, *m));
    pose(substances::H2O, eau);
    if let Some(c) = charge {
        c.kg.iter().enumerate().filter(|x| *x.1 != 0.0).for_each(|(k, m)| pose(k, *m));
        *e += c.u;
    }
}
