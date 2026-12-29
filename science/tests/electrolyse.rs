//! Le courant dans les bains, compare a la realite : les seuils, les masses de Faraday, l'energie d'un kilo.
use science::analyse::Analyse;
use science::chimie::Charge;
use science::exemples as ex;
use science::fluides::compter;
use science::machine::*;
use science::plan::*;
use science::substances::{de, ELEMENTS, SUBSTANCES};
use science::unites::*;
use std::sync::Arc;

/// Une cuve ouverte de porcelaine (ou d'autre chose), deux plaques dedans, chacune menee dehors par une tige : `moins` vers -X,
/// `plus` vers +X.
fn cuve(paroi: &str, moins: &str, plus: &str) -> Plan {
    let mut p = Plan::nouveau("cuve");
    p.remplir(ex::massif(paroi), |_| true);
    p.vider(|q| (1..15).contains(&q[0]) && q[1] > 0 && (1..15).contains(&q[2]));
    for (mot, x, bord) in [(moins, 3usize, 0..3), (plus, 12, 13..16)] {
        p.remplir(ex::massif(mot), |q| q[0] == x && (3..15).contains(&q[1]) && (2..14).contains(&q[2]) || bord.contains(&q[0]) && q[1] == 13 && q[2] == 8);
    }
    p
}
/// Une source de `volts` entre les deux plaques d'une cuve posee en 0, 0, 0.
fn monter(p: &Plan, volts: f64) -> Machine {
    let mut m = Machine::default();
    m.poser([0, 0, 0], Arc::new(Analyse::de(p).unwrap()), 0);
    for q in [[1, 0, 0], [1, 0, 1], [-1, 0, 1], [-1, 0, 0]] {
        m.blocs.insert(q, Bloc::neuf(Role::Masse));
    }
    m.blocs.insert([0, 0, 1], Bloc::neuf(Role::Source { plus: 0, tension: volts, resistance: 1e-4 }));
    m
}
#[allow(dead_code)]
fn dire(m: &Machine) {
    for e in m.electrodes([0, 0, 0]) {
        println!("  electrode {} : {:.3} V, {:.1} S, ecart {:.2}", e.morceau, e.u, e.g, e.ecart);
        for (v, i) in e.voies.iter().zip(&e.courants) {
            println!("     seuil {:.3} V, max {:.3} A, {:.4} A ; {:?} {:?}", v.seuil, v.max, i, v.bain.iter().map(|b| (SUBSTANCES[b.0].mot, b.1)).collect::<Vec<_>>(), v.surface.map(|s| (SUBSTANCES[s.0].mot, s.1, s.2)));
        }
    }
}
fn tas(m: &Machine) -> Charge {
    m.fluides.volumes_de([0, 0, 0]).iter().max_by_key(|v| v.cases).and_then(|v| v.charge.as_deref()).cloned().unwrap_or_default()
}
fn kg(c: &Charge, mot: &str) -> f64 {
    c.kg[de(mot)]
}
fn amperes(m: &Machine) -> f64 {
    m.blocs[&[0, 0, 1]].courant
}
/// Les atomes de la cuve, de ce qui en est sorti et de ce qui s'est pose.
fn atomes(m: &Machine) -> Vec<f64> {
    let (mut l, mut e) = m.fluides.inventaire();
    let b = &m.fluides.bilan;
    compter(&mut l, &mut e, &b.gaz.map(|x| -x), -b.eau, None);
    for d in m.pieces.values().flat_map(|p| p.depots.values()) {
        compter(&mut l, &mut e, &[0.0; 10], 0.0, Some(d));
    }
    l
}
fn meme(a: &[f64], b: &[f64], sauf: &[&str]) {
    for (k, (x, y)) in a.iter().zip(b).enumerate().filter(|x| !sauf.contains(&ELEMENTS[x.0].0)) {
        assert!((x - y).abs() < 1e-6 * x.abs().max(1.0), "{} : {x} puis {y}", ELEMENTS[k].0);
    }
}
fn verse(m: &mut Machine, eau: f64, sels: &[(&str, f64)]) {
    m.verser([0, 0, 0], eau, 293.15, &Calme);
    let l: Vec<(usize, f64)> = sels.iter().map(|(k, x)| (de(k), *x)).collect();
    let r = m.charger([0, 0, 0], Charge::de(&l, 293.15), &Calme);
    assert!(r.masse() < 1e-9, "reste {}", r.masse());
}

/// L'eau ne se separe qu'au-dela de 1,23 volt, et de 1,8 environ avec du nickel ; un kilo d'hydrogene demande cinquante kWh.
#[test]
fn l_eau_se_separe() {
    let mut dernier = 0.0;
    for volts in [1.0, 1.5, 1.8, 2.0, 2.5] {
        let mut m = monter(&cuve("porcelaine", "nickel", "nickel"), volts);
        verse(&mut m, 300.0, &[("soude", 60.0)]);
        m.avancer(0.1, &Calme);
        let avant = atomes(&m);
        let h0 = m.fluides.bilan.gaz[4];
        for _ in 0..600 {
            m.avancer(1.0, &Calme);
        }
        let i = amperes(&m);
        let h = h0 - m.fluides.bilan.gaz[4];
        println!("{volts} V : {i:.1} A, hydrogene {:.3} g, Faraday {:.3} g", 1e3 * h, 1e3 * i * 600.0 / (2.0 * FARADAY) * 2.016e-3);
        meme(&avant, &atomes(&m), &[]);
        if volts < 1.7 {
            assert!(i < 0.5, "{i}");
        } else if volts > 1.9 {
            assert!((h / (i * 600.0 / (2.0 * FARADAY) * 2.016e-3) - 1.0).abs() < 0.03);
            let kwh = volts * i * 600.0 / 3.6e6 / h;
            println!("   {kwh:.1} kWh par kilo");
            assert!(i > dernier && (45.0..75.0).contains(&kwh));
        }
        dernier = i;
    }
}

/// Le cuivre s'affine : une anode de cuivre noir se dissout, le cuivre pur se pose en face, l'or et l'argent tombent en boue.
#[test]
fn l_affinage_du_cuivre() {
    // La cathode pend haut ; l'anode de graphite descend dans le tas de cuivre noir.
    let mut p = cuve("porcelaine", "cuivre", "graphite");
    p.vider(|q| q[0] == 3 && (1..6).contains(&q[1]) && (1..15).contains(&q[2]));
    p.remplir(ex::massif("graphite"), |q| q[0] == 12 && (1..3).contains(&q[1]) && (2..14).contains(&q[2]));
    let mut m = monter(&p, 0.4);
    verse(&mut m, 450.0, &[("sulfate_cuivre", 60.0), ("acide_sulfurique", 75.0), ("cuivre", 200.0), ("argent", 0.4), ("or", 0.02), ("plomb", 1.0)]);
    m.avancer(0.1, &Calme);
    let avant = atomes(&m);
    let mut charge = 0.0;
    for _ in 0..3600 {
        m.avancer(2.0, &Calme);
        charge += amperes(&m) * 2.0;
    }
    let depot: f64 = m.pieces[&[0, 0, 0]].depots.values().map(|d| kg(d, "cuivre")).sum();
    let autre: f64 = m.pieces[&[0, 0, 0]].depots.values().map(|d| d.masse()).sum::<f64>() - depot;
    println!("{:.0} A, depot {:.3} kg, Faraday {:.3} kg, autre {autre:.6}, reste {:.2} kg de cuivre, {:.2} d'argent", amperes(&m), depot, charge / (2.0 * FARADAY) * 0.063546, kg(&tas(&m), "cuivre"), kg(&tas(&m), "argent"));
    meme(&avant, &atomes(&m), &[]);
    assert!((depot / (charge / (2.0 * FARADAY) * 0.063546) - 1.0).abs() < 0.03 && depot > 0.05 && autre < 1e-6);
    assert!((kg(&tas(&m), "argent") - 0.4).abs() < 1e-6 && (kg(&tas(&m), "or") - 0.02).abs() < 1e-6);
}

/// Une pile de Volta : du zinc et du cuivre dans l'acide font pres d'un volt, sans aucune source.
#[test]
fn une_pile() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], Arc::new(Analyse::de(&cuve("porcelaine", "zinc", "cuivre")).unwrap()), 0);
    for q in [[1, 0, 0], [1, 0, 1], [-1, 0, 1], [-1, 0, 0]] {
        m.blocs.insert(q, Bloc::neuf(Role::Masse));
    }
    m.blocs.insert([0, 0, 1], Bloc::neuf(Role::Recepteur { resistance: 1.0, lieux: vec![[0, 0, 1]] }));
    verse(&mut m, 150.0, &[("acide_sulfurique", 20.0), ("sulfate_cuivre", 20.0)]);
    m.secouer();
    for _ in 0..600 {
        m.avancer(1.0, &Calme);
    }
    let b = &m.blocs[&[0, 0, 1]];
    println!("{:.2} V, {:.1} A, {:.1} W ; zinc {:.4}", b.tension, b.courant, b.puissance, m.pieces[&[0, 0, 0]].reste.iter().copied().fold(1.0, f64::min));
    assert!((0.7..1.15).contains(&b.tension) && b.courant > 0.7);
    assert!(m.pieces[&[0, 0, 0]].reste.iter().any(|r| *r < 0.9999));
}

/// Une saumure donne du chlore, de l'hydrogene et de la soude.
#[test]
fn la_saumure() {
    let mut m = monter(&cuve("porcelaine", "fer", "graphite"), 4.0);
    verse(&mut m, 250.0, &[("sel", 80.0)]);
    m.avancer(0.1, &Calme);
    let avant = atomes(&m);
    for _ in 0..1800 {
        m.avancer(2.0, &Calme);
    }
    let c = tas(&m);
    let chlore = -m.fluides.bilan.gaz[7];
    println!("{:.0} A, chlore {:.2} kg, soude {:.2} kg, sel {:.2} kg, bain {:.0} K", amperes(&m), chlore, kg(&c, "soude"), kg(&c, "sel"), m.fluides.volumes_de([0, 0, 0])[0].etat.t);
    meme(&avant, &atomes(&m), &[]);
    assert!((kg(&c, "soude") / chlore - 80.0 / 70.9).abs() < 0.02, "Une tonne de chlore vient avec 1,13 tonne de soude.");
}

/// L'aluminium : de l'alumine dans la cryolithe fondue, des anodes de graphite qui se consument.
#[test]
fn l_aluminium() {
    // Un caisson de brique : au fond, une dalle de graphite ; au-dessus, a une case d'elle, un bloc de graphite ; un trou pour
    // les gaz.
    let mut p = Plan::nouveau("cuve a aluminium");
    p.remplir(ex::massif("brique"), |_| true);
    p.vider(|q| (2..14).contains(&q[0]) && (4..16).contains(&q[1]) && (2..14).contains(&q[2]));
    p.remplir(ex::massif("graphite"), |q| (2..14).contains(&q[0]) && (2..4).contains(&q[1]) && (2..14).contains(&q[2]) || q[0] < 2 && (2..4).contains(&q[1]) && (6..10).contains(&q[2]));
    p.remplir(ex::massif("graphite"), |q| (3..13).contains(&q[0]) && (5..12).contains(&q[1]) && (3..13).contains(&q[2]) || q[0] > 12 && (10..12).contains(&q[1]) && (6..10).contains(&q[2]));
    let mut m = monter(&p, 6.0);
    let r = m.charger([0, 0, 0], Charge::de(&[(de("cryolithe"), 130.0), (de("alumine"), 12.0)], 1330.0), &Calme);
    assert!(r.masse() < 1e-9);
    // Son couvercle, un trou au milieu pour les gaz.
    let mut p = Plan::nouveau("couvercle");
    p.remplir(ex::massif("brique"), |q| q[1] < 3 && !((6..10).contains(&q[0]) && (6..10).contains(&q[2])));
    m.poser([0, 1, 0], Arc::new(Analyse::de(&p).unwrap()), 0);
    for p in m.pieces.values_mut() {
        p.temperature.fill(1300.0);
    }
    m.avancer(0.1, &Calme);
    let avant = atomes(&m);
    let (mut joules, mut charge) = (0.0, 0.0);
    for n in 0..1800 {
        m.avancer(1.0, &Calme);
        joules += m.blocs[&[0, 0, 1]].puissance;
        charge += amperes(&m);
        if n % 300 == 299 {
            let c = tas(&m);
            println!("{:.0} A, {:.0} K, aluminium {:.3} kg, alumine {:.2}, fonte {:?}", amperes(&m), c.t, kg(&c, "aluminium"), kg(&c, "alumine"), c.fonte.part);
        }
    }
    let c = tas(&m);
    let al = kg(&c, "aluminium");
    println!("{:.1} kWh par kilo, anode {:.4}", joules / 3.6e6 / al, m.pieces[&[0, 0, 0]].reste.iter().copied().fold(1.0, f64::min));
    meme(&avant, &atomes(&m), &["C"]);
    assert!((al / (charge / (3.0 * FARADAY) * 0.026982) - 1.0).abs() < 0.05, "{al}");
    // Une vraie usine y met treize a quinze kilowattheures par kilo ; les premieres petites cuves, plus de vingt.
    assert!((13.0..30.0).contains(&(joules / 3.6e6 / al)));
}

/// Le lithium et le neodyme : l'un sort de son chlorure fondu, l'autre de son oxyde dissous dans des fluorures.
#[test]
fn le_lithium_et_le_neodyme() {
    for (bain, t, volts, metal, par_electron) in [(vec![("chlorure_lithium", 90.0)], 1000.0, 6.0, "lithium", 0.00694), (vec![("cryolithe", 130.0), ("oxyde_neodyme", 5.0)], 1420.0, 7.0, "neodyme", 0.144242 / 3.0)] {
        let mut p = Plan::nouveau("cuve");
        p.remplir(ex::massif("brique"), |_| true);
        p.vider(|q| (2..14).contains(&q[0]) && (4..16).contains(&q[1]) && (2..14).contains(&q[2]));
        p.remplir(ex::massif("graphite"), |q| (2..14).contains(&q[0]) && (2..4).contains(&q[1]) && (2..14).contains(&q[2]) || q[0] < 2 && (2..4).contains(&q[1]) && (6..10).contains(&q[2]));
        p.remplir(ex::massif("graphite"), |q| (3..13).contains(&q[0]) && (5..12).contains(&q[1]) && (3..13).contains(&q[2]) || q[0] > 12 && (10..12).contains(&q[1]) && (6..10).contains(&q[2]));
        let mut m = monter(&p, volts);
        let l: Vec<(usize, f64)> = bain.iter().map(|x| (de(x.0), x.1)).collect();
        assert!(m.charger([0, 0, 0], Charge::de(&l, t), &Calme).masse() < 1e-9);
        for p in m.pieces.values_mut() {
            p.temperature.fill(t);
        }
        m.avancer(0.1, &Calme);
        let avant = atomes(&m);
        let mut charge = 0.0;
        for _ in 0..600 {
            m.avancer(0.1, &Calme);
            charge += 0.1 * amperes(&m);
        }
        let c = tas(&m);
        let kilos = kg(&c, metal);
        println!("{metal} : {kilos:.3} kg, {:.0} A, {:.0} K", amperes(&m), c.t);
        meme(&avant, &atomes(&m), &["C"]);
        assert!(kilos > 0.01 && (kilos / (charge / FARADAY * par_electron) - 1.0).abs() < 0.06, "{metal} : {kilos} pour {:.3} promis", charge / FARADAY * par_electron);
    }
}
