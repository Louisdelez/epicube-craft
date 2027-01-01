//! L'electronique, comparee a ce que disent les livres et les vraies mesures. D'abord des circuits nus, puis des pieces dessinees.
use science::electronique::circuit::{Bilan, Circuit, Composant, Lineaire};
use science::electronique::{Bipolaire, Champ, Genre, Jonction, Lampe, EPS0};
use science::matieres::{matiere, rang, Semi};
use std::f64::consts::{PI, TAU};

fn semi(mot: &str) -> Semi {
    matiere(rang(mot).unwrap()).semi.unwrap()
}
fn npn(aire: f64, large: f64) -> Genre {
    Genre::Bipolaire(Bipolaire { sens: 1.0, aire, large, base: semi("silicium_p_leger"), bouts: [5e24; 2] })
}
/// La jonction base-emetteur ou base-collecteur qui va avec ce transistor.
fn flanc(aire: f64) -> Genre {
    Genre::Jonction(Jonction::pn(&semi("silicium_p_leger"), &semi("silicium_n"), aire, [1.0, 0.0]))
}

/// Un circuit nu : des noeuds, le zero a la masse.
struct Nu {
    l: Lineaire,
    poses: Vec<Composant>,
}
impl Nu {
    fn de(n: usize, nb: usize) -> Nu {
        let mut l = Lineaire { n, nb, b: vec![0.0; n + nb], ..Default::default() };
        l.a.push((0, 0, 1.0));
        Nu { l, poses: Vec::new() }
    }
    fn r(&mut self, a: usize, b: usize, ohms: f64) -> &mut Nu {
        let g = 1.0 / ohms;
        self.l.a.extend([(a, a, g), (b, b, g), (a, b, -g), (b, a, -g)]);
        self
    }
    fn pile(&mut self, plus: usize, moins: usize, volts: f64, ohms: f64) -> &mut Nu {
        self.r(plus, moins, ohms);
        self.l.b[plus] += volts / ohms;
        self.l.b[moins] -= volts / ohms;
        self
    }
    fn c(&mut self, a: usize, b: usize, farads: f64) -> &mut Nu {
        self.l.c.push((a, b, farads));
        self
    }
    fn bobine(&mut self, k: usize, a: usize, b: usize, henrys: f64, ohms: f64) -> &mut Nu {
        let i = self.l.n + k;
        self.l.a.extend([(a, i, 1.0), (b, i, -1.0), (i, a, 1.0), (i, b, -1.0), (i, i, -ohms)]);
        self.l.m.push((k, k, henrys));
        self
    }
    fn pose(&mut self, genre: Genre, noeuds: &[usize]) -> &mut Nu {
        self.poses.push(Composant { genre, noeuds: noeuds.to_vec(), t: 300.0 });
        self
    }
    fn vivre(&self, x: &[f64]) -> Circuit {
        let mut c = Circuit::nouveau(&self.l, Vec::new(), &self.poses, x);
        c.regler(&self.l, &self.poses.iter().map(|p| p.t).collect::<Vec<_>>());
        c
    }
}
/// Avance jusqu'a ce que le circuit se fige.
fn figer(c: &mut Circuit, dt: f64) -> Bilan {
    for _ in 0..40 {
        let b = c.avancer(dt, 5000);
        if c.regime.is_some() {
            return b;
        }
    }
    panic!("le circuit ne se fige pas : {} pas, {} s", c.pas, c.temps);
}
fn pres(a: f64, b: f64, part: f64) -> bool {
    (a - b).abs() <= part * b.abs()
}

#[test]
fn un_condensateur_se_charge() {
    // Dix volts, mille ohms, un microfarad : 6,32 V au bout d'une milliseconde.
    let mut n = Nu::de(3, 0);
    n.pile(1, 0, 10.0, 1.0).r(1, 2, 999.0).c(2, 0, 1e-6);
    let mut c = n.vivre(&[0.0; 3]);
    c.avancer(1e-3, 10_000);
    let v = c.toutes(&c.x)[2];
    println!("apres une constante de temps : {v:.4} V en {} pas", c.pas);
    assert!(pres(v, 10.0 * (1.0 - (-1.0f64).exp()), 2e-3));
    let b = figer(&mut c, 0.05);
    println!("fige en {} pas : {:.4} V", c.pas, b.moyenne(2));
    assert!(pres(b.moyenne(2), 10.0, 1e-3) && c.pas < 300);
}

#[test]
fn une_bobine_et_un_condensateur_sonnent() {
    // Un millihenry, un nanofarad : 159,2 kHz. Dix ohms : le facteur de qualite est cent.
    let mut n = Nu::de(2, 1);
    n.bobine(0, 1, 0, 1e-3, 10.0).c(1, 0, 1e-9);
    let mut c = n.vivre(&[0.0, 10.0, 0.0]);
    let (mut avant, mut passages, mut t0) = (10.0, Vec::new(), 0.0);
    while passages.len() < 40 {
        c.avancer(1e-3, 1);
        let v = c.toutes(&c.x)[1];
        if avant < 0.0 && v >= 0.0 {
            passages.push(t0 + (c.temps - t0) * -avant / (v - avant));
        }
        (avant, t0) = (v, c.temps);
    }
    let f = 39.0 / (passages[39] - passages[0]);
    let crete = c.onde().iter().rev().take(60).map(|x| x.1[1].abs()).fold(0.0, f64::max);
    let voulu = 10.0 * (-PI * 39.5 / 100.0).exp();
    println!("{:.1} kHz ; apres quarante tours, {crete:.2} V (la theorie : {voulu:.2}), {} pas", f / 1e3, c.pas);
    assert!(pres(f, 1.0 / (TAU * 1e-6), 5e-3) && pres(crete, voulu, 0.08));
}

#[test]
fn un_transistor_amplifie_et_sature() {
    // Une base de vingt microns, un centimetre carre.
    let Genre::Bipolaire(q) = npn(1e-4, 2e-5) else { unreachable!() };
    let beta = q.gain(&semi("silicium_n"));
    let mesure = |vcc: f64, rb: f64, rc: f64| {
        let mut n = Nu::de(4, 0);
        n.pile(1, 0, vcc, 0.01).r(1, 2, rb).r(1, 3, rc).pose(npn(1e-4, 2e-5), &[3, 2, 0]).pose(flanc(1e-4), &[2, 0]).pose(flanc(1e-4), &[2, 3]);
        let mut c = n.vivre(&[0.0; 4]);
        let b = figer(&mut c, 0.05);
        let (vb, vc) = (b.moyenne(2), b.moyenne(3));
        ((vcc - vb) / rb, (vcc - vc) / rc, vb, vc)
    };
    let (ib, ic, vb, vc) = mesure(10.0, 100e3, 100.0);
    println!("beta calcule {beta:.0} ; mesure {:.0} : {:.1} uA de base, {:.2} mA de collecteur, Vbe {vb:.3} V, Vce {vc:.2} V", ic / ib, ib * 1e6, ic * 1e3);
    assert!((40.0..400.0).contains(&(ic / ib)) && (0.45..0.8).contains(&vb));
    let (ib, ic, _, vc) = mesure(10.0, 10e3, 10e3);
    println!("sature : Vce {:.0} mV, Ic/Ib {:.1}", vc * 1e3, ic / ib);
    assert!(vc < 0.2);
}

/// Deux transistors qui se renvoient la balle, sous cette tension : la periode est 1,386 R C.
fn multivibrateur(volts: f64, rb: f64, c: f64) -> Circuit {
    let mut n = Nu::de(6, 0);
    n.pile(1, 0, volts, 0.1);
    for (col, base, autre) in [(2, 3, 4), (4, 5, 2)] {
        n.r(1, col, 1e3).r(1, base, rb).c(autre, base, c);
        n.pose(npn(1e-6, 1e-5), &[col, base, 0]).pose(flanc(1e-6), &[base, 0]).pose(flanc(1e-6), &[base, col]);
    }
    n.vivre(&[0.0, 0.0, 0.0, 0.0, volts, 0.0])
}

#[test]
fn un_multivibrateur_bat_a_sa_frequence() {
    let (rb, c) = (47e3, 10e-9);
    let mut c_ = multivibrateur(5.0, rb, c);
    let depart = std::time::Instant::now();
    let b = figer(&mut c_, 0.1);
    let t = c_.regime.as_ref().unwrap().periode;
    println!("periode {:.1} us (1,386 R C : {:.1}), {} pas en {:?}, collecteur {:.2} V en moyenne", t * 1e6, 1.386 * rb * c * 1e6, c_.pas, depart.elapsed(), b.moyenne(2));
    assert!(pres(t, 1.386 * rb * c, 0.12));
}

/// Son tour est le plus court qui se repete, jamais deux tours pour un. Les derniers chiffres d'un calcul changent d'un systeme a
/// l'autre : une tension changee d'un rien en tient lieu ici.
#[test]
fn un_tour_ne_compte_jamais_double() {
    let (rb, c) = (47e3, 10e-9);
    let tours: Vec<f64> = (0..60).map(|k| {
        let mut m = multivibrateur(5.0 * (1.0 + k as f64 * 1e-13), rb, c);
        figer(&mut m, 0.1);
        m.regime.as_ref().unwrap().periode / (1.386 * rb * c)
    }).collect();
    let faux: Vec<&f64> = tours.iter().filter(|t| !pres(**t, 1.0, 0.12)).collect();
    assert!(faux.is_empty(), "{} tours sur {} comptent pour plusieurs : {faux:.2?}", faux.len(), tours.len());
}

/// Un oscillateur de Colpitts : la frequence de sa bobine avec ses deux condensateurs en serie.
#[test]
fn un_oscillateur_tient_sa_note() {
    let mut n = Nu::de(5, 1);
    let (l, c1, c2) = (10e-6, 1e-9, 4.7e-9);
    // Base a la masse pour les signaux ; la bobine charge le collecteur.
    n.pile(1, 0, 9.0, 0.1).r(1, 2, 47e3).r(2, 0, 10e3).c(2, 0, 100e-9).bobine(0, 1, 3, l, 0.5);
    n.c(3, 4, c1).c(4, 0, c2).r(4, 0, 1e3);
    n.pose(npn(1e-7, 1e-5), &[3, 2, 4]).pose(flanc(1e-7), &[2, 4]).pose(flanc(1e-7), &[2, 3]);
    let mut c = n.vivre(&[0.0; 6]);
    let depart = std::time::Instant::now();
    figer(&mut c, 0.1);
    let r = c.regime.as_ref().unwrap();
    let f = 1.0 / r.periode;
    let voulu = 1.0 / (TAU * (l * c1 * c2 / (c1 + c2)).sqrt());
    println!("{:.3} MHz (la formule : {:.3}), {} pas en {:?}", f / 1e6, voulu / 1e6, c.pas, depart.elapsed());
    assert!(pres(f, voulu, 0.06));
}

/// Deux transistors a grille : l'un tire vers le haut, l'autre vers le bas ; au repos, rien ne passe.
#[test]
fn un_inverseur_a_grilles_ne_consomme_rien() {
    let cox = 3.9 * EPS0 / 1e-7;
    let bas = Genre::Champ(Champ { sens: 1.0, corps: semi("silicium_p_leger"), cox, sortie: 4.65, aire: 1e-3, forme: 4.0 });
    let haut = Genre::Champ(Champ { sens: -1.0, corps: semi("silicium_n_leger"), cox, sortie: 4.65, aire: 1e-3, forme: 4.0 });
    for (entree, sortie) in [(0.0, 5.0), (5.0, 0.0)] {
        let mut n = Nu::de(4, 0);
        n.pile(1, 0, 5.0, 0.1).pile(2, 0, entree, 1e3).pose(bas.clone(), &[3, 2, 0, 0]).pose(haut.clone(), &[3, 2, 1, 1]);
        let b = figer(&mut n.vivre(&[0.0; 4]), 0.05);
        let i = (5.0 - b.moyenne(1)) / 0.1;
        println!("entree {entree} V : sortie {:.4} V, {:.2} uA", b.moyenne(3), i * 1e6);
        assert!((b.moyenne(3) - sortie).abs() < 0.05 && i.abs() < 1e-4);
    }
}

/// Une triode a filament de tungstene : le courant suit la puissance trois demis, et la grille le commande.
#[test]
fn une_triode_obeit_a_child_et_langmuir() {
    let lampe = Genre::Lampe(Lampe { aire: 1e-4, sortie: 4.55, perveance: 2e-5, influence: vec![0.9, 0.05], arrete: vec![0.05, 1.0], capas: vec![2e-12; 2] });
    let plaque = |vg: f64, vp: f64, t: f64| {
        let mut n = Nu::de(3, 0);
        n.pile(1, 0, vg, 1e3).pile(2, 0, vp, 1.0).pose(lampe.clone(), &[0, 0, 1, 2]);
        n.poses[0].t = t;
        let b = figer(&mut n.vivre(&[0.0; 3]), 0.05);
        (vp - b.moyenne(2)) / 1.0
    };
    let (a, b) = (plaque(0.0, 100.0, 2500.0), plaque(0.0, 200.0, 2500.0));
    println!("cent volts : {:.3} mA, deux cents : {:.3} mA, rapport {:.2} (2,83) ; grille a -5 V : {:.4} mA ; filament froid : {:.2e} mA", a * 1e3, b * 1e3, b / a, plaque(-5.0, 100.0, 2500.0) * 1e3, plaque(0.0, 100.0, 1200.0) * 1e3);
    assert!((2.4..3.0).contains(&(b / a)) && plaque(-12.0, 200.0, 2500.0) < 0.05 * b && plaque(0.0, 100.0, 1200.0) < 1e-6);
}

/// Ce que le noyau lit dans les plans tout faits.
#[test]
fn les_plans_ont_leurs_composants() {
    use science::analyse::Analyse;
    for p in science::exemples::electronique() {
        let a = Analyse::de(&p).unwrap_or_else(|e| panic!("{} : {e}", p.nom));
        println!("== {} : {:.1} kg, {} morceaux, avis {:?}", p.nom, a.masse, a.morceaux.len(), a.avis);
        let nom = |k: usize| a.morceaux[a.prises[k].morceau].corps.m().mot;
        for g in a.composants.gardes.iter().filter(|g| g.farads > 3e-12) {
            println!("   {} | {} : {:.3e} F, perce a {:.0} V", nom(g.a), nom(g.b), g.farads, g.claque);
        }
        for q in &a.composants.poses {
            match &q.genre {
                Genre::Bipolaire(b) => println!("   bipolaire {:+} : gain {:.0}, {:.2e} m2, base {:.1} um", b.sens, b.gain(&semi("silicium_n")), b.aire, b.large * 1e6),
                Genre::Champ(c) => println!("   grille {:+} : seuil {:.2} V, {:.2e} A/V2, W/L {:.2}, {:.1e} F", c.sens, c.seuil(300.0).0, c.beta(), c.forme, c.cox * c.aire),
                Genre::Lampe(l) => println!("   lampe : perveance {:.2e}, influence {:.3?}, arrete {:.3?}, emission a 2400 K {:.3} A, capas {:.2?} pF", l.perveance, l.influence, l.arrete, l.emission(2400.0), l.capas.iter().map(|c| c * 1e12).collect::<Vec<_>>()),
                g => println!("   {g:?}"),
            }
        }
        for b in &a.bobines {
            let r = a.morceaux[b.morceau].corps.m().resistivite * b.longueur / b.section;
            println!("   bobine : {:.0} tours, {:.3e} H (noyau x{:.1}), {r:.2} ohms", b.tours, b.inductance * b.noyau, b.noyau);
        }
        for m in &a.composants.membranes {
            let y: Vec<f64> = a.morceaux[m.morceau].y.iter().map(|y| 1.0 / y).collect();
            if m.serre(80.0) > 0.0 {
                println!("   micro a charbon : {:.1} ohms, {:.1} % pour une voix de 80 dB", y[0], m.serre(80.0) * 100.0);
                continue;
            }
            println!("   membrane : {:.2} N/A, {:.3?} ohms, {} cases ; un watt fait {:.0} dB (100 Hz {:.0}, 10 kHz {:.0}) ; une voix de 80 dB donne {:.3} mV", m.force, y[0], a.morceaux[m.morceau].cases.len(), m.son(y[0].powf(-0.5), 1000.0), m.son(y[0].powf(-0.5), 100.0), m.son(y[0].powf(-0.5), 1e4), m.capte(80.0, 1000.0) * 1e3);
        }
    }
}

// ---- Des pieces dessinees, posees cote a cote ; des blocs de fer font les fils.

use science::analyse::Analyse;
use science::electronique::ondes::{bruit, Onde, Recue};
use science::exemples::*;
use science::geometrie::P3;
use science::machine::radio::{Quoi, Son};
use science::machine::*;
use science::plan::Plan;
use std::sync::Arc;

/// De l'air au-dessus d'un sol humide (cent ohms metres).
struct Pre;
impl Dehors for Pre {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, p: P3) -> bool {
        p[1] < -3
    }
    fn terre(&self, p: P3) -> Option<f64> {
        (p[1] < -3).then_some(100.0)
    }
}
#[derive(Default)]
struct Table_(Machine);
impl Table_ {
    fn pose(&mut self, p: P3, plan: &Plan, t: u8) -> &mut Self {
        self.0.poser(p, Arc::new(Analyse::de(plan).unwrap_or_else(|e| panic!("{} : {e}", plan.nom))), t);
        self
    }
    fn bloc(&mut self, p: P3, role: Role) -> &mut Self {
        self.0.blocs.insert(p, Bloc::neuf(role));
        self
    }
    /// Un chemin de blocs de fer, de coin en coin.
    fn fil(&mut self, l: &[P3]) -> &mut Self {
        for w in l.windows(2) {
            let mut p = w[0];
            self.bloc(p, Role::Masse);
            while p != w[1] {
                let k = (0..3).find(|k| p[*k] != w[1][*k]).unwrap();
                p[k] += (w[1][k] - p[k]).signum();
                self.bloc(p, Role::Masse);
            }
        }
        self
    }
    fn pile(&mut self, p: P3, plus: usize, tension: f64) -> &mut Self {
        self.bloc(p, Role::Source { plus, tension, resistance: 0.05 })
    }
    fn vivre(&mut self, secondes: f64) -> &mut Self {
        for _ in 0..(secondes * 20.0).round() as usize {
            self.0.avancer(0.05, &Pre);
        }
        self
    }
    /// La tension d'une prise d'une piece, sur cette face de la piece.
    fn v(&self, p: P3, face: usize) -> f64 {
        let a = &self.0.pieces[&p].analyse;
        let m = a.sur_face(face, 7 + 16 * 7).expect("rien au milieu de cette face");
        self.0.tensions(p)[a.prise(m, Some(face)).unwrap()]
    }
}

#[test]
fn un_transistor_dessine_amplifie() {
    let mut m = Table_::default();
    // Le collecteur en -X par mille ohms, la base en +Y par cent mille, l'emetteur en +X a la masse.
    m.pose([0, 0, 0], &transistor(true), 0).pose([-2, 0, 0], &resistance("rc", 30), 0).pose([-1, 1, 0], &resistance("rb", 3), 0);
    m.fil(&[[-1, 0, 0], [-1, 0, 0]]).fil(&[[0, 1, 0], [0, 1, 0]]).fil(&[[-3, 0, 0], [-3, 1, 0], [-2, 1, 0]]).pile([-3, -1, 0], 2, 9.0).fil(&[[-3, -2, 0], [1, -2, 0], [1, 0, 0]]);
    m.bloc([-1, 0, 0], Role::Masse).bloc([0, 1, 0], Role::Masse);
    m.vivre(1.0);
    let zero = m.v([0, 0, 0], 0);
    let (vc, vb, vcc) = (m.v([0, 0, 0], 1) - zero, m.v([0, 0, 0], 2) - zero, m.v([-2, 0, 0], 1) - zero);
    let ohms = |p: P3| 1.0 / m.0.pieces[&p].analyse.morceaux.iter().find(|x| x.corps.m().mot == "nichrome").map(|x| -x.y[1]).unwrap();
    let (rc, rb) = (ohms([-2, 0, 0]), ohms([-1, 1, 0]));
    let (ic, ib) = ((vcc - vc) / rc, (vcc - vb) / rb);
    println!("transistor dessine : Vcc {vcc:.2}, Vb {vb:.3}, Vc {vc:.2} V ; Rc {rc:.0}, Rb {rb:.0} ; Ic {:.2} mA, Ib {:.1} uA, gain {:.0}", ic * 1e3, ib * 1e6, ic / ib);
    assert!((0.5..1.1).contains(&vb) && ic / ib > 50.0);
}

/// Deux portes NON-OU, chacune ecoutant l'autre : un bit, qui survit a ce que l'on deplace autour et au monde que l'on sauve.
#[test]
fn deux_portes_se_souviennent() {
    let mut m = Table_::default();
    m.pose([0, 0, 0], &porte_non_ou(), 0).pose([4, 0, 0], &porte_non_ou(), vers(&[(0, 1), (2, 2)]));
    m.fil(&[[0, 0, 1], [0, 0, 2], [3, 0, 2], [3, 0, 0]]).fil(&[[4, 0, -1], [4, 0, -2], [1, 0, -2], [1, 0, 0]]);
    m.fil(&[[0, 1, 0], [0, 2, 0], [7, 2, 0], [7, 1, 0]]).fil(&[[4, 1, 0], [4, 2, 0]]).pile([7, 0, 0], 2, 5.0).fil(&[[7, -1, 0], [7, -2, 0], [0, -2, 0], [0, -1, 0]]).fil(&[[4, -2, 0], [4, -1, 0]]);
    m.bloc([-1, 0, 0], Role::Masse).bloc([5, 0, 0], Role::Masse);
    let touche = |m: &mut Table_, x: i32, ferme: bool| {
        m.bloc([x, 1, 0], Role::Contact { ferme });
        m.0.secouer();
        m.vivre(0.5);
    };
    let sorties = |m: &Table_| {
        let zero = m.v([0, 0, 0], 3);
        [m.v([0, 0, 0], 4) - zero, m.v([4, 0, 0], 4) - m.v([4, 0, 0], 3)]
    };
    (touche(&mut m, -1, false), touche(&mut m, 5, false));
    for (x, voulu) in [(-1, [false, true]), (5, [true, false]), (-1, [false, true])] {
        let depart = std::time::Instant::now();
        touche(&mut m, x, true);
        touche(&mut m, x, false);
        println!("bascule poussee en x = {x} : {:.3?} V ({:.1?})", sorties(&m), depart.elapsed());
        assert!((0..2).all(|k| if voulu[k] { sorties(&m)[k] > 0.6 } else { sorties(&m)[k] < 0.3 }));
    }
    // Un monde sauve, et rouvert.
    let garde = m.0.reprises();
    let mut n = Table_::default();
    for ((p, x), r) in m.0.pieces.iter().zip(garde) {
        n.0.poser(*p, x.analyse.clone(), x.tour);
        n.0.pieces.get_mut(p).unwrap().reprise = r;
    }
    n.0.blocs = m.0.blocs.clone();
    n.vivre(0.5);
    println!("rouverte : {:.3?} V", sorties(&n));
    assert!(sorties(&n)[0] < 0.3 && sorties(&n)[1] > 0.6);
}

impl Table_ {
    /// Un mat de fer, de `haut` blocs au-dessus de ce point.
    fn mat(&mut self, p: P3, haut: i32) -> &mut Self {
        self.fil(&[p, [p[0], p[1] + haut, p[2]]])
    }
}

fn transfo() -> Plan {
    deux_bobinages("transformateur", 38_000, 14_000)
}
fn a_air() -> Plan {
    condensateur_feuillete("air", None)
}

/// Un oscillateur de Colpitts en pieces dessinees, et son mat.
fn emetteur(haut: i32) -> Table_ {
    let mut m = Table_::default();
    // Le transistor debout : le collecteur en haut, l'emetteur en bas, la base vers -X.
    let t = vers(&[(1, 2), (0, 3), (2, 1)]);
    m.pose([0, 0, 0], &transistor(true), t);
    // Du collecteur (0,1,0) a l'emetteur (0,-1,0), le premier condensateur, par la droite.
    m.fil(&[[0, 1, 0], [2, 1, 0]]).fil(&[[0, -1, 0], [2, -1, 0]]).pose([2, 0, 0], &a_air(), vers(&[(0, 2)]));
    // De l'emetteur a la masse (y = -3), le second et la resistance.
    m.pose([2, -2, 0], &a_air(), vers(&[(0, 2)])).pose([0, -2, 0], &resistance("re", 30), vers(&[(0, 2)]));
    m.fil(&[[-6, -3, 0], [2, -3, 0]]);
    // La base : dix mille ohms vers la masse, cent mille vers le plus, et un condensateur a la masse.
    m.fil(&[[-1, 0, 0], [-4, 0, 0]]).pose([-1, -1, 0], &resistance("b1", 9), vers(&[(0, 2)])).fil(&[[-1, -2, 0], [-1, -3, 0]]);
    m.pose([-3, -1, 0], &condensateur("cb", feuille("mica", 1000)), vers(&[(0, 2)])).fil(&[[-3, -2, 0], [-3, -3, 0]]);
    m.pose([-4, 1, 0], &resistance("b2", 4), vers(&[(0, 2)])).fil(&[[-4, 2, 0], [-6, 2, 0]]);
    // La bobine, du plus au collecteur.
    m.fil(&[[-4, 2, 0], [-4, 3, 0], [-1, 3, 0]]).pose([0, 3, 0], &bobine_d_accord(50_000), vers(&[(4, 1), (5, 0)])).fil(&[[1, 3, 0], [2, 3, 0], [2, 1, 0]]);
    m.fil(&[[-6, 2, 0], [-6, 0, 0]]).pile([-6, -1, 0], 2, 12.0).fil(&[[-6, -2, 0], [-6, -3, 0]]);
    if haut > 0 {
        m.mat([2, 3, 0], haut);
    }
    m
}

#[test]
fn un_emetteur_dessine_emet() {
    let mut forts = Vec::new();
    for haut in [0, 20] {
        let mut m = emetteur(haut);
        let depart = std::time::Instant::now();
        let pas = (0..60).find(|_| {
            m.0.avancer(0.05, &Pre);
            m.0.ondes().next().is_some()
        });
        let c = m.0.courbe([0, 0, 0], None).unwrap();
        let l: Vec<Onde> = m.0.ondes().copied().collect();
        println!("emetteur, mat de {haut} m : en regime au pas {pas:?} ({:.0?}), {:.0} kHz, collecteur {:.1?} V, {:.2} uW ; harmoniques {:?}", depart.elapsed(), 1e-3 / c.periode, c.bornes(), l[0].puissance * 1e6,
            l.iter().skip(1).map(|o| format!("{:.0} kHz {:.2} uW", o.f / 1e3, o.puissance * 1e6)).collect::<Vec<_>>());
        assert!((3e5..2e6).contains(&l[0].f) && c.bornes().1 > 13.0);
        forts.push(l[0].puissance);
        // Il continue de lui-meme.
        m.vivre(1.0);
        assert!(pres(m.0.ondes().next().unwrap().f, l[0].f, 0.02));
    }
    assert!(forts[1] > 20.0 * forts[0]);
}

/// Un poste a galene : un mat, une bobine et un condensateur accordes, le cristal, un transformateur et le haut-parleur. Aucune pile.
fn poste(haut: i32, bobine: u16) -> Table_ {
    let mut m = Table_::default();
    let debout = vers(&[(0, 2)]);
    m.mat([0, 0, 0], haut).fil(&[[-4, -3, 0], [2, -3, 0]]);
    m.pose([0, -1, 0], &bobine_d_accord(bobine), vers(&[(4, 2), (0, 0)])).fil(&[[0, -2, 0], [0, -3, 0]]);
    m.fil(&[[0, 0, 0], [2, 0, 0]]).pose([2, -1, 0], &a_air(), debout).fil(&[[2, -2, 0], [2, -3, 0]]);
    m.pose([-1, 0, 0], &galene(), 0).fil(&[[-2, 0, 0], [-4, 0, 0]]);
    m.pose([-2, -1, 0], &transfo(), 0).fil(&[[-2, -2, 0], [-2, -3, 0]]);
    m.pose([-4, -1, 0], &a_air(), debout).fil(&[[-4, -2, 0], [-4, -3, 0]]);
    m.pose([-3, -1, 0], &haut_parleur(1000), 0);
    for z in [-1, 1] {
        m.fil(&[[-3, -1, z], [-2, -1, z]]);
    }
    m
}

/// Une station que la voix module, a cette frequence et ce champ.
fn station(f: f64, champ: f64) -> Recue {
    Recue { onde: Onde { f, largeur: 0.0, puissance: 1.0, ton: 0.0, voix: 1.0 }, champ, d_ou: [1.0, 0.0, 0.0] }
}

#[test]
fn un_poste_a_galene_entend() {
    let mut m = poste(20, 50_000);
    m.vivre(1.0);
    let entend = |l: &[Recue], k: usize| m.0.entendre(l, &|f| bruit(f, 3e3, false)).iter().find(|s| s.quoi == Quoi::Onde(k)).map_or(0.0, |s| s.db);
    let l: Vec<String> = [300e3, 450e3, 500e3, 540e3, 560e3, 600e3, 640e3, 700e3, 900e3].iter().map(|f| format!("{:.0} kHz {:.0} dB", f / 1e3, entend(&[station(*f, 0.02)], 0))).collect();
    println!("poste a galene sous 20 mV/m : {}", l.join(", "));
    println!("sous 100 mV/m : {:.0} dB", entend(&[station(600e3, 0.1)], 0));
    // Accorde sur six cents kilohertz, il n'entend pas les autres ; et deux stations trop proches se melangent.
    let (seul, loin) = (entend(&[station(600e3, 0.02)], 0), entend(&[station(900e3, 0.02)], 0));
    assert!(seul > 4.0 && loin < 1.0);
    let a_deux = [station(600e3, 0.1), station(601e3, 0.1)];
    let sons = m.0.entendre(&a_deux, &|_| 0.0);
    println!("deux stations a un kilohertz l'une de l'autre : {:?}", sons.iter().map(|s| (s.quoi, s.db.round())).collect::<Vec<_>>());
    assert!(sons.iter().any(|s| matches!(s.quoi, Quoi::Ton(f) if (f - 1000.0).abs() < 1.0)) && sons.iter().any(|s| s.quoi == Quoi::Onde(1)));
}

/// Un mat que l'on charge a travers trois millions d'ohms, et un eclateur a son pied : la radio de 1895.
#[test]
fn une_etincelle_lance_une_onde() {
    let mut m = Table_::default();
    m.mat([0, 0, 0], 20).pose([0, -1, 0], &eclateur(1000), vers(&[(0, 2)])).fil(&[[0, -2, 0], [0, -3, 0], [4, -3, 0]]);
    m.bloc([1, 0, 0], Role::Recepteur { resistance: 3e6, lieux: vec![[1, 0, 0]] }).fil(&[[2, 0, 0], [4, 0, 0]]).pile([4, -1, 0], 2, 7000.0).fil(&[[4, -2, 0], [4, -3, 0]]);
    let depart = std::time::Instant::now();
    m.vivre(0.5);
    let l: Vec<Onde> = m.0.ondes().copied().collect();
    println!("une demi-seconde d'etincelles en {:.0?}", depart.elapsed());
    let o = l.iter().max_by(|a, b| a.puissance.total_cmp(&b.puissance)).unwrap();
    // Chaque coup vide la capacite du mat : un demi C V2.
    let coup = 0.5 * 124e-12 * m.0.pieces[&[0, -1, 0]].analyse.composants.poses.iter().find_map(|p| if let Genre::Eclateur(e) = &p.genre { Some(e.amorce) } else { None }).unwrap().powi(2);
    println!("{:.0} coups par seconde, {:.2} MHz sur {:.0} kHz, {:.1} mW sur les {:.1} mis dans les coups", o.ton, o.f / 1e6, o.largeur / 1e3, o.puissance * 1e3, coup * o.ton * 1e3);
    assert!(pres(o.f, 3.75e6, 0.15) && (0.05..1.0).contains(&(o.puissance / (coup * o.ton))) && o.largeur > 5e4 && (500.0..20e3).contains(&o.ton));
}

/// Un ruban qui ecoute, un transistor, et un ruban qui parle : ce que l'on dit a l'un sort plus fort de l'autre.
fn sono_nue(rb: u16) -> Table_ {
    let mut m = Table_::default();
    let debout = vers(&[(0, 2)]);
    // Le collecteur en haut, l'emetteur en bas, la base vers -X ; le haut-parleur entre le plus et le collecteur.
    m.pose([0, 0, 0], &transistor_de_puissance(), vers(&[(1, 2), (0, 3), (2, 1)]));
    m.fil(&[[0, -1, 0], [0, -3, 0]]).fil(&[[-6, -3, 0], [0, -3, 0]]);
    m.fil(&[[0, 1, 0], [0, 2, 0]]).pose([1, 2, 0], &haut_parleur(1000), vers(&[(4, 0), (2, 2)])).fil(&[[2, 2, 0], [2, 4, 0], [-6, 4, 0], [-6, 0, 0]]);
    m.pile([-6, -1, 0], 2, 4.5).fil(&[[-6, -2, 0], [-6, -3, 0]]);
    // La base, par le micro, au milieu d'une resistance venue du collecteur et d'un gros condensateur.
    m.fil(&[[-1, 0, 0], [-1, 0, 0]]).bloc([-1, 0, 0], Role::Masse).pose([-2, 0, 0], &haut_parleur(1000), vers(&[(4, 0), (2, 2)])).fil(&[[-3, 0, 0], [-4, 0, 0]]);
    m.pose([-3, -1, 0], &condensateur_feuillete("cb", Some(feuille("titanate", 50))), debout).fil(&[[-3, -2, 0], [-3, -3, 0]]);
    m.pose([-4, 1, 0], &resistance("rb", rb), debout).fil(&[[-4, 2, 0], [0, 2, 0]]);
    m
}

#[test]
fn la_voix_sort_plus_fort() {
    // Deux rubans et deux fils, sans pile : la voix y passe, mais on ne l'entend pas.
    let mut m = Table_::default();
    m.pose([0, 0, 0], &haut_parleur(1000), 0).pose([6, 0, 0], &haut_parleur(1000), 0).fil(&[[0, 0, 1], [6, 0, 1]]).fil(&[[0, 0, -1], [6, 0, -1]]);
    m.vivre(0.5);
    println!("80 dB devant un ruban : {:?} ; 120 dB : {:?}", m.0.parler([0, 0, 0], 80.0), m.0.parler([0, 0, 0], 120.0));
    let nu = m.0.parler([0, 0, 0], 120.0);
    assert!(nu.len() == 1 && nu[0].ou == [6, 0, 0] && m.0.parler([0, 0, 0], 80.0).is_empty());
    // Un transistor entre les deux : vingt decibels de plus.
    let depart = std::time::Instant::now();
    let mut m = sono_nue(100);
    m.vivre(2.0);
    let zero = m.v([0, 0, 0], 0);
    println!("sono : base {:.3}, collecteur {:.2} V ({:.0?})", m.v([0, 0, 0], 2) - zero, m.v([0, 0, 0], 1) - zero, depart.elapsed());
    let fort = m.0.parler([-2, 0, 0], 80.0);
    println!("80 dB au micro : {fort:?}");
    assert!(fort.len() == 1 && fort[0].ou == [1, 2, 0] && fort[0].db > nu[0].db - 40.0 + 15.0);
}

/// Un micro et un transistor devant la base de l'emetteur : la radio qui parle.
fn emetteur_a_voix(haut: i32) -> Table_ {
    let mut m = emetteur(haut);
    let debout = vers(&[(0, 2)]);
    m.pose([0, 0, 4], &transistor(true), vers(&[(1, 2), (0, 3), (2, 1)])).fil(&[[0, -1, 4], [0, -3, 4], [0, -3, 0]]);
    // Mille ohms du plus au collecteur, soixante-dix mille du collecteur a la base.
    m.fil(&[[0, 1, 4], [0, 1, 5], [0, 2, 5], [-4, 2, 5], [-4, 2, 4]]).pose([0, 2, 4], &resistance("rc", 30), debout).fil(&[[0, 3, 4], [0, 4, 4], [-6, 4, 4], [-6, 4, 0], [-6, 2, 0]]);
    m.pose([-4, 1, 4], &resistance("rb", 4), debout).fil(&[[-4, 0, 4], [-3, 0, 4]]);
    m.pose([-3, -1, 4], &condensateur("cb", feuille("mica", 50)), debout).fil(&[[-3, -2, 4], [-3, -3, 4], [0, -3, 4]]);
    m.pose([-2, 0, 4], &haut_parleur(1000), vers(&[(4, 0), (2, 2)])).bloc([-1, 0, 4], Role::Masse);
    // Du collecteur a la base de l'oscillateur, un condensateur : la voix passe, la pile non.
    m.pose([-1, 0, 1], &condensateur("lien", feuille("mica", 50)), vers(&[(0, 4)])).fil(&[[-1, 0, 2], [1, 0, 2], [1, 1, 2], [1, 1, 4], [0, 1, 4]]);
    m
}

#[test]
fn la_voix_module_une_onde() {
    let mut m = emetteur_a_voix(20);
    m.vivre(3.0);
    let zero = m.v([0, 0, 4], 0);
    println!("preampli : base {:.3}, collecteur {:.2} V ; {:.0} kHz, {:.1} uW", m.v([0, 0, 4], 2) - zero, m.v([0, 0, 4], 1) - zero, 1e-3 / m.0.courbe([0, 0, 0], None).unwrap().periode, 1e6 * m.0.ondes().map(|o| o.puissance).sum::<f64>());
    let l: Vec<f64> = [60.0, 80.0, 100.0].iter().map(|db| {
        let depart = std::time::Instant::now();
        let part = m.0.moduler([-2, 0, 4], *db);
        println!("{db} dB devant le micro : l'onde varie de {:.2} % ({:.0?})", part * 100.0, depart.elapsed());
        part
    }).collect();
    // Dix fois plus de pression, dix fois plus d'effet.
    assert!(l[2] > 5e-3 && pres(l[1], l[2] / 10.0, 0.4));
}

/// Un micro a charbon dans le fil du mat, comme en 1906 : la voix ouvre et ferme le chemin de l'onde elle-meme.
#[test]
fn des_grains_de_charbon_parlent_mieux() {
    let mut m = emetteur(0);
    m.pose([2, 4, 0], &micro_a_charbon(), vers(&[(0, 2)])).mat([2, 5, 0], 20);
    m.vivre(3.0);
    let onde = m.0.ondes().max_by(|a, b| a.puissance.total_cmp(&b.puissance)).copied();
    let l: Vec<f64> = [60.0, 80.0, 100.0].iter().map(|db| m.0.moduler([2, 4, 0], *db)).collect();
    println!("micro a charbon dans l'antenne : {onde:?} ; 60, 80, 100 dB : {:.2?} %", l.iter().map(|x| x * 100.0).collect::<Vec<_>>());
    assert!(onde.unwrap().puissance > 1e-5 && l[2] > 0.05 && l[1] > 5e-3);
}

/// Ce que l'atelier dit de chaque plan tout fait, comme le dirait un appareil de mesure.
#[test]
fn l_atelier_mesure_les_composants() {
    use science::electronique::composants::Trait;
    let tous = science::exemples::tous();
    let dit = |nom: &str| {
        let a = Analyse::de(tous.iter().find(|p| p.nom == nom).unwrap_or_else(|| panic!("{nom}"))).unwrap();
        a.composants.traits(&a)
    };
    for p in &tous {
        println!("{:32} {:?}", p.nom, dit(&p.nom));
    }
    // Le gain que donne le montage dessine (81), et un PNP moins bon : les trous vont moins vite.
    assert!(matches!(dit("Transistor NPN")[..], [Trait::Transistor { npn: true, gain }] if (70.0..95.0).contains(&gain)));
    assert!(matches!(dit("Transistor PNP")[..], [Trait::Transistor { npn: false, gain }] if (20.0..45.0).contains(&gain)));
    assert!(matches!(dit("Gros transistor")[..], [Trait::Transistor { npn: true, gain }] if gain > 5.0));
    assert!(matches!(dit("Transistor à grille N")[..], [Trait::Grille { n: true, seuil }] if (0.3..1.0).contains(&seuil)));
    assert!(matches!(dit("Diode")[..], [Trait::Redresseur { seuil, claque }] if (0.25..0.7).contains(&seuil) && claque > 100.0));
    assert!(matches!(dit("Condensateur 600 nF")[..], [Trait::Condensateur { farads, .. }] if (3e-7..1e-6).contains(&farads)));
    assert!(dit("Réchaud").is_empty());
}

impl Table_ {
    fn de(c: &Cablage) -> Table_ {
        let mut m = Table_::default();
        for (p, plan, t) in &c.montage() {
            m.pose(*p, plan, *t);
        }
        for p in &c.metal {
            m.bloc(*p, Role::Masse);
        }
        for (p, plus, u) in &c.piles {
            m.pile(*p, *plus, *u);
        }
        for p in &c.leviers {
            m.bloc(*p, Role::Contact { ferme: true });
        }
        m
    }
}

/// Un mat de vingt metres, un micro a charbon a son pied : quelques milliwatts d'onde, que la voix fait varier ; un poste au meme mat
/// tombe d'accord avec lui, et le fait entendre sans pile, ou bien plus fort avec deux transistors.
#[test]
fn un_poste_repond_a_un_emetteur() {
    let mut m = Table_::de(&emetteur_court(20, true));
    m.vivre(2.0);
    let o = *m.0.ondes().max_by(|a, b| a.puissance.total_cmp(&b.puissance)).unwrap();
    let part = m.0.moduler([2, 4, 0], 100.0);
    println!("emetteur : {:.3} MHz, {:.2} mW, 100 dB : {:.1} %", o.f / 1e6, o.puissance * 1e3, part * 100.0);
    assert!((1.5e6..2.0e6).contains(&o.f) && o.puissance > 5e-4 && part > 0.03);
    let (mut cristal, mut ampli) = (Table_::de(&poste_court(20)), Table_::de(&poste_amplifie(20)));
    cristal.vivre(1.0);
    ampli.vivre(10.0);
    for (nom, m, bas) in [("cristal", &cristal, 5.0), ("deux transistors", &ampli, 45.0)] {
        let entend = |f: f64| m.0.entendre(&[station(f, 0.02)], &|f| bruit(f, 6e3, false)).iter().find(|s| s.quoi == Quoi::Onde(0)).map_or(0.0, |s| s.db);
        let l: Vec<f64> = [1.0e6, 1.4e6, o.f, 2.2e6].iter().map(|f| entend(*f).round()).collect();
        println!("{nom}, 20 mV/m a 1 ; 1,4 ; {:.2} ; 2,2 MHz : {l:?} dB", o.f / 1e6);
        assert!(l[2] > bas && l[0] < l[2] - 5.0);
    }
}

/// Les montages tout faits : la sono, la sirene, le clignotant, la memoire d'un bit.
#[test]
fn les_montages_vivent() {
    let mut m = Table_::de(&sono());
    m.vivre(10.0);
    let l = m.0.parler([-4, -1, 0], 80.0);
    println!("sono : 80 dB au micro, {l:?}");
    assert!(l.len() == 1 && l[0].db > 35.0);
    let mut m = Table_::de(&sirene());
    let depart = std::time::Instant::now();
    m.vivre(20.0);
    let (vite, depart) = (depart.elapsed(), std::time::Instant::now());
    m.vivre(20.0);
    let l = m.0.entendre(&[], &|_| 0.0);
    println!("sirene : {l:?} ; vingt secondes en {vite:.0?}, puis en {:.0?}", depart.elapsed());
    assert!(matches!(l[..], [Son { quoi: Quoi::Ton(f), db, .. }] if (300.0..700.0).contains(&f) && db > 35.0));
    let mut m = Table_::de(&clignotant());
    m.bloc([7, 2, 0], Role::Recepteur { resistance: 144.0, lieux: vec![[7, 2, 0]] });
    let l: Vec<bool> = (0..150).map(|_| { m.0.avancer(0.1, &Pre); m.0.blocs[&[7, 2, 0]].puissance > 0.2 }).collect();
    let fois: Vec<usize> = (1..l.len()).filter(|k| l[*k] && !l[k - 1]).collect();
    println!("clignotant : s'allume a {fois:?} dixiemes de seconde");
    assert!(fois.len() >= 4 && fois.windows(2).all(|w| (20..45).contains(&(w[1] - w[0]))));
    let mut m = Table_::de(&bascule());
    m.bloc([10, 1, 0], Role::Recepteur { resistance: 144.0, lieux: vec![[10, 1, 0]] });
    for (x, allume) in [(-1, false), (5, true), (-1, false)] {
        for ferme in [true, false] {
            m.bloc([x, 1, 0], Role::Contact { ferme });
            m.0.secouer();
            m.vivre(0.5);
        }
        println!("bascule poussee en {x} : lampe {:.3} W", m.0.blocs[&[10, 1, 0]].puissance);
        assert_eq!(m.0.blocs[&[10, 1, 0]].puissance > 0.2, allume);
    }
}

/// Le meme circuit, mis en route sur un autre fil de calcul : il finit par chanter pareil, et l'appelant n'attend jamais.
#[test]
fn une_mise_en_route_se_fait_a_part() {
    let mut m = Table_::de(&sirene());
    m.0.blocs.get_mut(&[11, 1, 0]).unwrap().role = Role::Contact { ferme: true };
    m.0.a_part = true;
    let depart = std::time::Instant::now();
    let (mut long, mut n) = (0.0f64, 0);
    while !matches!(m.0.courbe([8, 1, 0], None), Some(c) if c.periode > 0.0 && m.0.calme) && depart.elapsed().as_secs() < 180 {
        let d = std::time::Instant::now();
        m.0.avancer(0.1, &Pre);
        long = long.max(d.elapsed().as_secs_f64());
        n += 1;
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let sons = m.0.entendre(&[], &|_| 0.0);
    println!("a part : {sons:?} apres {:.0?} et {n} appels, dont le plus long dure {:.0} ms", depart.elapsed(), long * 1e3);
    assert!(matches!(&sons[..], [Son { quoi: Quoi::Ton(f), db, .. }] if (300.0..700.0).contains(f) && *db > 35.0));
    // Tout dure dix a trente secondes, quarante sur les Mac de GitHub, ou chaque somme s'allonge ; une machine chargee peut faire
    // attendre un appel, jamais aussi longtemps.
    assert!(long < 1.0, "{long} s");
}
