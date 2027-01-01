//! Les fluides contre de vraies valeurs : des formules connues et des objets reels.
use science::analyse::*;
use science::eau::{self, ATM};
use science::exemples::*;
use science::machine::*;
use science::plan::*;
use science::unites::*;
use std::sync::Arc;
use std::f64::consts::PI;

fn pres(x: f64, vrai: f64, a: f64) {
    assert!((x / vrai - 1.0).abs() < a, "{x} au lieu de {vrai}");
}
fn an(p: &Plan) -> Arc<Analyse> {
    Arc::new(Analyse::de(p).unwrap_or_else(|e| panic!("{} : {e}", p.nom)))
}
fn monter(m: &mut Machine, l: Montage) {
    for (ou, p, t) in l {
        m.poser(ou, an(&p), t);
    }
}
fn dans(x: usize, a: usize, b: usize) -> bool {
    (a..b).contains(&x)
}
/// Un tuyau d'acier droit le long de l'axe `k`, de quatre cases de creux ; `plein` : ce qui y est mouille ; `bouche` : la face fermee.
fn tuyau_droit(k: usize, eau: impl Fn([usize; 3]) -> bool, bouche: Option<usize>) -> Plan {
    let mut p = Plan::nouveau("tuyau");
    let (u, v) = ((k + 1) % 3, (k + 2) % 3);
    p.remplir(massif("acier"), |q| dans(q[u], 5, 11) && dans(q[v], 5, 11));
    let creux = |q: [usize; 3]| dans(q[u], 6, 10) && dans(q[v], 6, 10) && bouche.is_none_or(|f| q[f / 2] != if f % 2 == 0 { 15 } else { 0 });
    p.vider(creux);
    p.remplir(massif("eau"), |q| creux(q) && eau(q));
    p
}
fn tourner(m: &mut Machine, s: f64) {
    let n = (s / 0.1).round() as usize;
    for _ in 0..n {
        m.avancer(0.1, &Calme);
    }
}

/// Dix metres d'eau pesent une atmosphere.
#[test]
fn la_pression_au_fond_d_une_colonne() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&tuyau_droit(1, |_| true, Some(3))), 0);
    for y in 1..10 {
        m.poser([0, y, 0], an(&tuyau_droit(1, |_| true, None)), 0);
    }
    tourner(&mut m, 5.0);
    for y in 0..10 {
        let v = &m.fluides.volumes_de([0, y, 0])[..];
        let v = v.iter().find(|v| v.vif).unwrap();
        let fond = v.etat.p + (v.niveau - y as f64) / v.etat.vl * G;
        println!("y {y} : {:.0} Pa, {:.1} kg, niveau {:.2}", fond - ATM, v.eau, v.niveau);
        if y < 9 {
            pres(fond - ATM, eau::eau(T20).rl * G * (10.0 - y as f64 - 1e-9), 0.01);
        }
    }
}

/// Une cuve ouverte se vide par un trou rond : Torricelli.
#[test]
fn torricelli() {
    let mut p = Plan::nouveau("cuve");
    p.remplir(massif("acier"), |q| q[1] == 0 || [q[0], q[2]].iter().any(|x| *x == 0 || *x == 15));
    p.remplir(perce("acier", 20_000, 1), |q| q == [8, 0, 8]);
    p.remplir(massif("eau"), |q| q[1] > 0 && dans(q[0], 1, 15) && dans(q[2], 1, 15));
    let mut m = Machine::default();
    m.poser([0, 5, 0], an(&p), 0);
    m.avancer(0.1, &Calme);
    let v = m.fluides.volumes_de([0, 5, 0]).iter().find(|v| v.vif).unwrap().clone();
    assert!(v.ouverte);
    let h0 = v.niveau - 5.0 + 0.0;
    let mut t = 0.1;
    while m.fluides.volumes_de([0, 5, 0])[0].niveau - 5.0 > H + 0.02 && t < 2000.0 {
        m.avancer(0.1, &Calme);
        t += 0.1;
    }
    // Le trou debouche 6 cm sous le fond : la charge va jusqu'en bas du trou.
    let (a, s) = ((14.0 * H).powi(2), std::f64::consts::FRAC_PI_4 * 0.02f64.powi(2));
    let h1 = m.fluides.volumes_de([0, 5, 0])[0].niveau - 5.0;
    // Un trou long de trois diametres : le coefficient de debit d'un ajutage, 0,75 a 0,82.
    for c in [0.72, 0.82] {
        println!("Cq {c} : {:.0} s", a / (c * s) * (2.0 / G).sqrt() * (h0.sqrt() - h1.sqrt()));
    }
    println!("vide en {t:.0} s, de {h0:.3} a {h1:.3} m");
    let vrai = a / (0.77 * s) * (2.0 / G).sqrt() * (h0.sqrt() - h1.sqrt());
    pres(t, vrai, 0.08);
}

/// Un tube en U de deux branches : l'eau y balance avec une periode de 2 pi racine (L / 2 g).
#[test]
fn le_balancier_d_un_tube_en_u() {
    // Deux branches de quatre blocs, un fond d'un bloc entre elles.
    let coude = |x: usize| {
        let mut p = Plan::nouveau("coude");
        p.remplir(massif("acier"), |q| dans(q[2], 5, 11) && dans(q[0], 5, 11) && q[1] > 4 || dans(q[1], 5, 11) && dans(q[2], 5, 11) && (if x == 0 { q[0] > 4 } else { q[0] < 11 }));
        let creux = |q: [usize; 3]| dans(q[2], 6, 10) && (dans(q[0], 6, 10) && q[1] > 5 || dans(q[1], 6, 10) && (if x == 0 { q[0] > 5 } else { q[0] < 10 }));
        p.vider(creux);
        p.remplir(massif("eau"), creux);
        p
    };
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&coude(0)), 0);
    m.poser([1, 0, 0], an(&coude(1)), 0);
    for y in 1..5 {
        // A gauche, l'eau monte a 3,5 m ; a droite, a 2,5 m.
        m.poser([0, y, 0], an(&tuyau_droit(1, |q| y < 3 || y == 3 && q[1] < 8, None)), 0);
        m.poser([1, y, 0], an(&tuyau_droit(1, |q| y < 2 || y == 2 && q[1] < 8, None)), 0);
    }
    let branche = |m: &Machine, x: i32| (0..5).flat_map(|y| m.fluides.volumes_de([x, y, 0])).filter(|v| v.vif).map(|v| v.eau).sum::<f64>();
    let (mut avant, mut passages, mut t) = (1.0, Vec::new(), 0.0);
    m.avancer(1e-6, &Calme);
    let eau0 = m.fluides.total().0;
    let mut haut = Vec::new();
    for _ in 0..200 {
        m.avancer(0.05, &Calme);
        t += 0.05;
        let d = branche(&m, 0) - branche(&m, 1);
        haut.push(d / 62.4);
        if d * avant < 0.0 {
            passages.push(t - 0.05 * d.abs() / (d - avant).abs());
        }
        avant = d;
    }
    let demi = (passages[2] - passages[0]) / 2.0;
    // La longueur de la colonne : le fil du milieu.
    let l: f64 = 2.0 * (3.0 - 0.5) + 1.0;
    println!("demi-periodes : {passages:.2?} ; attendu {:.3} s ; ecarts {:.2?}", PI * (l / (2.0 * G)).sqrt(), haut.iter().step_by(10).collect::<Vec<_>>());
    pres(demi, PI * (l / (2.0 * G)).sqrt(), 0.10);
    // Rien ne se perd : ce qui manque s'est evapore dehors.
    pres(m.fluides.total().0 - m.fluides.bilan.eau, eau0, 1e-9);
}

/// Une cuve pleine par le haut nourrit vingt metres de tuyau : Darcy et Weisbach.
#[test]
fn la_perte_de_charge_d_un_long_tuyau() {
    let mut m = Machine::default();
    // Une prise d'eau dans un lac, dix metres sous sa surface ; l'autre bout a l'air.
    struct Lac;
    impl Dehors for Lac {
        fn milieu(&self, p: science::geometrie::P3) -> Milieu {
            if p[0] < 0 { Milieu { densite: 998.0, pression: ATM + 998.0 * G * 10.0, oxygene: false, ..Default::default() } } else { Milieu::default() }
        }
        fn solide(&self, _: science::geometrie::P3) -> bool {
            false
        }
    }
    for x in 0..20 {
        m.poser([x, 0, 0], an(&tuyau_droit(0, |_| false, None)), 0);
    }
    for _ in 0..300 {
        m.avancer(0.1, &Lac);
    }
    println!("pire faute {:e}", m.fluides.pire);
    let q = m.fluides.debit([10, 0, 0]).0;
    let (d, s) = (0.25f64, 0.0625f64);
    // Le frottement d'un tuyau carre de 25 cm, rugueux de 0,05 mm : f = 0,0145 (Haaland) ; l'entree, 0,5 ; la sortie, 1.
    let f = 0.0145;
    let vrai = 998.0 * s * (2.0 * G * 10.0 / (1.5 + f * 20.0 / d)).sqrt();
    println!("{q:.0} kg/s ; attendu {vrai:.0}");
    pres(q, vrai, 0.08);
}

/// Un piston qui comprime de l'air vite : p V^1,4 ne change pas ; et l'energie se retrouve.
#[test]
fn une_pompe_a_velo() {
    // Un cylindre bouche, d'axe Y, un piston de plomb qui tombe dedans.
    let mut p = Plan::nouveau("cylindre");
    let d = |q: [usize; 3]| (q[0] as f64 - 7.5).hypot(q[2] as f64 - 7.5);
    p.remplir(massif("acier"), |q| d(q) < 5.0 && (d(q) > 3.9 || q[1] == 0));
    p.remplir(coulisse("plomb", 1, 1), |q| d(q) < 3.9 && dans(q[1], 13, 16));
    let a = an(&p);
    let mut m = Machine::default();
    m.poser([0, 0, 0], a.clone(), 0);
    m.avancer(1e-4, &Calme);
    let masse = m.fluides.coulisseaux[0].masse;
    let v0 = m.fluides.volumes_de([0, 0, 0]).iter().find(|v| v.vif).unwrap().place();
    let aire = v0 / (12.0 * H);
    let (mut bas, mut t) = (0.0f64, 0.0);
    let mut plus = (0.0, 0.0, 0.0);
    while t < 1.0 {
        m.avancer(0.002, &Calme);
        t += 0.002;
        let c = &m.fluides.coulisseaux[0];
        let v = m.fluides.volumes_de([0, 0, 0]).iter().find(|v| v.vif && !v.ouverte).unwrap();
        if c.s < bas {
            bas = c.s;
            plus = (v.etat.p, v.place(), v.etat.t);
        }
    }
    println!("piston de {masse:.0} kg sur {aire:.4} m2 : descend de {:.3} m, {:.0} Pa, {:.0} K", -bas, plus.0, plus.2);
    pres(plus.0 * plus.1.powf(1.4), ATM * v0.powf(1.4), 0.03);
    // Au plus bas : ce que le poids et l'air du dehors ont donne, l'air du dedans l'a pris.
    let donne = (masse * G + ATM * aire) * -bas;
    let pris = ATM * v0 / 0.4 * ((v0 / plus.1).powf(0.4) - 1.0);
    println!("donne {donne:.0} J, pris {pris:.0} J");
    pres(pris, donne, 0.06);
    // Puis il se pose ou la pression porte son poids, a la temperature ou l'air est revenu.
    for _ in 0..200 {
        m.avancer(0.1, &Calme);
    }
    let v = m.fluides.volumes_de([0, 0, 0]).iter().find(|v| v.vif && !v.ouverte).unwrap();
    println!("repos : {:.0} Pa, {:.1} K, s {:.3}", v.etat.p, v.etat.t, m.fluides.coulisseaux[0].s);
    pres(v.etat.p - ATM, masse * G / aire, 0.05);
}

/// Une bouilloire fermee de cent litres : ce que le feu donne, l'eau, la vapeur et l'acier le tiennent, et la pression suit la
/// vraie courbe de la vapeur.
#[test]
fn une_chaudiere() {
    let mut p = Plan::nouveau("chaudiere");
    let d = |q: [usize; 3]| (q[0] as f64 - 7.5).hypot(q[2] as f64 - 7.5);
    p.remplir(massif("acier"), |q| d(q) < 7.0);
    p.vider(|q| d(q) < 6.0 && dans(q[1], 1, 15));
    p.remplir(massif("eau"), |q| d(q) < 6.0 && dans(q[1], 1, 5));
    let mut m = Machine::default();
    m.poser([0, 1, 0], an(&p), 0);
    m.avancer(0.01, &Calme);
    let kg = m.fluides.total().0;
    let u0 = m.fluides.total().2;
    // Un megawatt dans l'acier du fond.
    let t0 = m.pieces[&[0, 1, 0]].temperature[0];
    let mut donne = 0.0;
    let c = m.pieces[&[0, 1, 0]].analyse.morceaux[0].capacite;
    for s in 0..6000 {
        m.pieces.get_mut(&[0, 1, 0]).unwrap().temperature[0] += 1e6 * 0.1 / c;
        donne += 1e5;
        m.avancer(0.1, &Calme);
        let v = m.fluides.volumes_de([0, 1, 0]).iter().find(|v| v.vif).unwrap();
        if s % 600 == 599 {
            println!("{} s : {:.1} C, {:.2} bar, {:.2} kg de vapeur, acier {:.1} C, {} pas", s / 10 + 1, v.etat.t - ZERO, v.etat.p / 1e5, v.etat.vapeur, m.pieces[&[0, 1, 0]].temperature[0] - ZERO, m.petits_pas);
        }
        if v.etat.p > 11e5 {
            println!("dix bars en {} s", s / 10);
            break;
        }
    }
    let v = m.fluides.volumes_de([0, 1, 0]).iter().find(|v| v.vif).unwrap();
    // 10,03 bars de vapeur a 180 degres, et l'air du depart, chauffe.
    let air = ATM * v.etat.t / T20 * (v.place() - kg / 998.0) / v.etat.gaz;
    println!("vapeur {:.2} bar, air {:.2} bar", v.etat.pv / 1e5, air / 1e5);
    pres(v.etat.p, eau::eau(v.etat.t).p + air, 0.01);
    pres(v.eau, kg, 1e-9);
    let acier = c * (m.pieces[&[0, 1, 0]].temperature[0] - t0);
    let garde = m.fluides.total().2 - u0 + acier;
    println!("{kg:.0} kg d'eau ; donne {:.1} MJ, garde {:.1} MJ (acier {:.1})", donne / 1e6, garde / 1e6, acier / 1e6);
    assert!(garde < donne && garde > 0.75 * donne, "le reste est parti dans l'air");
}

/// Un flotteur de liege... de pin (450 kg/m3) dans un puits : il s'enfonce de la part de son poids.
#[test]
fn archimede() {
    // Un puits d'un bloc, un cylindre de pin qui y coulisse de haut en bas, avec du jeu pour l'eau.
    let mut p = Plan::nouveau("puits");
    p.remplir(massif("acier"), |q| q[1] == 0 || [q[0], q[2]].iter().any(|x| *x == 0 || *x == 15));
    p.remplir(coulisse("pin", 1000, 1), |q| dans(q[0], 5, 11) && dans(q[2], 5, 11) && dans(q[1], 1, 9));
    p.remplir(massif("eau"), |q| dans(q[0], 1, 15) && dans(q[2], 1, 15) && dans(q[1], 1, 11) && !(dans(q[0], 5, 11) && dans(q[2], 5, 11) && q[1] < 9));
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&p), 0);
    for _ in 0..1200 {
        m.avancer(0.05, &Calme);
    }
    let c = &m.fluides.coulisseaux[0];
    let v = m.fluides.volumes_de([0, 0, 0]).iter().find(|v| v.vif).unwrap();
    let rho = c.masse / (36.0 * 8.0 * H.powi(3));
    let enfonce = v.niveau - (H + c.s);
    println!("pin de {rho:.0} kg/m3 : enfonce de {enfonce:.3} m sur 0,5 ; s {:.3}, v {:.4}, niveau {:.3}", c.s, c.v, v.niveau);
    pres(enfonce / 0.5, rho / eau::eau(v.etat.t).rl, 0.03);
}

/// Une presse : la meme pression pousse un petit piston et un grand ; les forces sont comme les aires.
#[test]
fn la_presse_hydraulique() {
    // Deux cylindres debout, joints par le bas ; a gauche un piston de 4 x 4 cases, a droite de 12 x 12.
    let cylindre = |a: usize, b: usize, charge: &str, vers: usize| {
        let mut p = Plan::nouveau("cylindre");
        let dedans = |q: [usize; 3]| dans(q[0], a, b) && dans(q[2], a, b);
        p.remplir(massif("acier"), |_| true);
        p.vider(|q| dedans(q) && q[1] > 0);
        let canal = |q: [usize; 3]| dans(q[1], 1, 4) && dans(q[2], 6, 10) && if vers == 0 { q[0] >= a } else { q[0] < b };
        p.vider(canal);
        p.remplir(massif("eau"), |q| canal(q) || dedans(q) && dans(q[1], 1, 8));
        p.remplir(coulisse(charge, 1, 1), |q| dedans(q) && dans(q[1], 8, 14));
        p
    };
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&cylindre(6, 10, "or", 0)), 0);
    m.poser([1, 0, 0], an(&cylindre(2, 14, "aluminium", 1)), 0);
    for _ in 0..200 {
        m.avancer(0.05, &Calme);
    }
    let l = &m.fluides.coulisseaux;
    let (petit, grand) = if l[0].masse < l[1].masse { (&l[0], &l[1]) } else { (&l[1], &l[0]) };
    println!("petit {:.1} kg s {:.4} ; grand {:.1} kg s {:.4}", petit.masse, petit.s, grand.masse, grand.s);
    // 19,3 fois la densite de l'or contre 2,7 : le petit descend, le grand monte, neuf fois moins.
    let (ap, ag) = (16.0 * H * H, 144.0 * H * H);
    assert!(petit.masse / ap > grand.masse / ag);
    pres(-petit.s * ap, grand.s * ag, 0.05);
}

/// Un clapet laisse passer l'eau dans un sens et la retient dans l'autre.
#[test]
fn un_clapet() {
    struct Eaux(f64, f64);
    impl Dehors for Eaux {
        fn milieu(&self, p: science::geometrie::P3) -> Milieu {
            let bas = p[1] < 0;
            Milieu { densite: 998.0, oxygene: false, pression: if bas { self.0 } else { self.1 }, ..Default::default() }
        }
        fn solide(&self, _: science::geometrie::P3) -> bool {
            false
        }
    }
    let essai = |bas: f64, haut: f64| {
        let mut m = Machine::default();
        m.poser([0, 0, 0], an(&clapet()), 0);
        for _ in 0..100 {
            m.avancer(0.05, &Eaux(bas, haut));
        }
        let c = &m.fluides.coulisseaux[0];
        println!("bas {bas:.0} haut {haut:.0} : {:?} kg/s, clapet s {:.4} bornes {:?}", m.fluides.debit([0, 0, 0]), c.s, c.bornes);
        m.fluides.debit([0, 0, 0]).0
    };
    let monte = essai(3e5, 2e5);
    let descend = essai(2e5, 3e5);
    assert!(monte > 100.0, "{monte}");
    assert!(descend.abs() < 1.0, "{descend}");
}

struct Sol;
impl Dehors for Sol {
    fn milieu(&self, _: science::geometrie::P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, p: science::geometrie::P3) -> bool {
        p[1] < 0
    }
}

/// Une machine a vapeur : une chaudiere, un cylindre, un tiroir, deux cames sur un arbre, un volant. Rien ne lui dit de tourner.
#[test]
fn la_machine_a_vapeur() {
    let mut m = Machine::default();
    monter(&mut m, science::exemples::machine_a_vapeur());
    m.avancer(1e-4, &Sol);
    println!("rotors {:?}", m.rotors.iter().map(|r| (r.axe, r.centre, r.inertie, r.bloque)).collect::<Vec<_>>());
    for c in &m.fluides.coulisseaux {
        println!("coulisseau {:?} {:.0} kg bornes {:?} s {:.3}", c.pieces, c.masse, c.bornes, c.s);
    }
    m.rotors[0].angle = 0.2;
    let depart = std::time::Instant::now();
    let c = m.pieces[&[1, 1, 1]].analyse.morceaux[0].capacite;
    let mut feu = 0.0;
    let mut t = 0.0;
    let mut lancee = false;
    for n in 0..4000 {
        let v = m.fluides.volumes_de([1, 1, 1]).iter().max_by(|a, b| a.eau.total_cmp(&b.eau)).unwrap();
        let p = v.etat.p;
        // Trois megawatts jusqu'a trois bars ; puis on lance le volant a la main, comme il se doit.
        if p > 3e5 && !lancee {
            lancee = true;
            m.rotors[0].vitesse = 2.0;
        }
        if p < 3e5 {
            m.pieces.get_mut(&[1, 1, 1]).unwrap().temperature[0] += 3e6 * 0.05 / c;
            feu += 3e6 * 0.05;
        }
        m.avancer(0.05, &Sol);
        t += 0.05;
        if n % 100 == 99 {
            let r = &m.rotors[0];
            println!("{t:.0} s : {:.2} bar, {:.0} tr/min, angle {:.2}, elan {:.0} J, feu {:.1} MJ, {} pas ; {:?}", p / 1e5, r.vitesse * 9.549, r.angle, 0.5 * r.inertie * r.vitesse.powi(2), feu / 1e6, m.petits_pas, m.fluides.coulisseaux.iter().map(|c| (c.s / H * 100.0).round() / 100.0).collect::<Vec<_>>());
        }
    }
    println!("{t:.0} s de jeu en {:.2} s ; pire {:.1e}", depart.elapsed().as_secs_f64(), m.fluides.pire);
    assert!(m.rotors[0].vitesse.abs() > 1.0);
}

/// La meme came et le meme cylindre, avec deux clapets, font une pompe : elle monte l'eau d'un lac, et prend au volant un peu
/// plus que le poids de l'eau levee.
#[test]
fn une_pompe_a_piston() {
    struct Rive;
    impl Dehors for Rive {
        fn milieu(&self, p: science::geometrie::P3) -> Milieu {
            // Un lac, sa surface a y = 0.
            if p[1] < 0 && p[2] == 1 { Milieu { densite: 998.0, pression: ATM + 998.0 * G * (-0.5 - p[1] as f64 ), oxygene: false, ..Default::default() } } else { Milieu::default() }
        }
        fn solide(&self, p: science::geometrie::P3) -> bool {
            p[1] < 0 && p[2] != 1
        }
    }
    let mut m = Machine::default();
    monter(&mut m, science::exemples::pompe(3));
    m.avancer(1e-4, &Rive);
    // D'abord, de quoi l'amorcer : dix tours.
    let mut tours = 0.0;
    // Ce qui sort en haut ; et ce que le lac y perd.
    let haut = |m: &Machine| m.fluides.sorties.values().map(|s| s.eau.max(0.0)).sum::<f64>();
    let pris = |m: &Machine| -m.fluides.sorties.values().map(|s| s.eau.min(0.0)).sum::<f64>();
    let elan = |m: &Machine| m.rotors.iter().map(|r| 0.5 * r.inertie * r.vitesse * r.vitesse).sum::<f64>();
    println!("rotors {:?}", m.rotors.iter().map(|r| (r.inertie, r.bloque)).collect::<Vec<_>>());
    let (mut donne, mut leve, mut depart) = (0.0, 0.0, (0.0, 0.0));
    for n in 0..1200 {
        // Un moteur tient le volant a trente tours par minute.
        let e = elan(&m);
        m.rotors[0].vitesse = std::f64::consts::PI;
        let ajout = elan(&m) - e;
        m.avancer(0.05, &Rive);
        tours += m.rotors[0].vitesse * 0.05 / std::f64::consts::TAU;
        donne += ajout;
        leve = haut(&m);
        if n == 599 {
            depart = (donne, leve);
        }
        if n % 100 == 99 {
            println!("{:.1} tours : {leve:.0} kg sortis en haut, donne {donne:.0} J ; {:?} ; {:?}", tours, m.fluides.coulisseaux.iter().map(|c| (c.s / H * 10.0).round() / 10.0).collect::<Vec<_>>(), m.fluides.volumes_de([0, 1, 1]).iter().map(|v| (v.etat.p / 1e3, v.eau)).collect::<Vec<_>>());
        }
    }
    let (kg, joules) = (leve - depart.1, donne - depart.0);
    // Quinze tours ; 6 x 6 cases sur 5 cases de course ; six metres de haut.
    let cylindree = 36.0 * H * H * 5.0 * H * 998.0;
    println!("{:.1} kg par tour pour {cylindree:.1} ; {joules:.0} J pour {:.0} J de poids leve", kg / 15.0, kg * G * 6.0);
    pres(kg / 15.0, cylindree, 0.12);
    assert!(joules > kg * G * 6.0 && joules < 2.0 * kg * G * 6.0);
    // Rien ne nait dans la pompe : le lac a perdu ce qui est sorti, et ce qui la remplit.
    let dedans = m.fluides.total().0;
    println!("{:.1} kg pris au lac, {:.1} sortis, {dedans:.1} dans la pompe", pris(&m), haut(&m));
    pres(pris(&m), haut(&m) + dedans, 0.01);
    println!("pire {:.1e}", m.fluides.pire);
}

/// Un cube de pin a demi enfonce se couche ; une coque de tole porte ce qu'elle deplace, et se tient droite.
#[test]
fn ce_qui_flotte() {
    use science::flotte::flottaison;
    let cube = |mot: &str| {
        let mut p = Plan::nouveau("cube");
        p.remplir(massif(mot), |_| true);
        an(&p)
    };
    let pin = cube("pin");
    let f = flottaison(&[([0, 0, 0], &pin, 0)], 1000.0).unwrap();
    println!("pin : {f:?}");
    pres(f.tirant.unwrap(), 0.5, 0.01);
    // I / V - distance des centres : 1/6 - 1/4.
    pres(f.metacentre, 1.0 / 6.0 - 0.25, 0.03);
    assert_eq!(flottaison(&[([0, 0, 0], &cube("acier"), 0)], 1000.0).unwrap().tirant, None);
    // Une barge de cinq metres sur trois, de tole d'une case, ouverte en haut.
    let mut l = Vec::new();
    for x in 0..5 {
        for z in 0..3 {
            for y in 0..2 {
                let mut p = Plan::nouveau("tole");
                p.remplir(massif("acier"), |q| y == 0 && q[1] == 0 || x == 0 && q[0] == 0 || x == 4 && q[0] == 15 || z == 0 && q[2] == 0 || z == 2 && q[2] == 15);
                if !p.vide() {
                    l.push(([x, y, z], an(&p)));
                }
            }
        }
    }
    let l: Vec<_> = l.iter().map(|(p, a)| (*p, &**a, 0)).collect();
    let depart = std::time::Instant::now();
    let f = flottaison(&l, 1000.0).unwrap();
    println!("barge : {f:?} en {:?}", depart.elapsed());
    let acier: f64 = 7850.0 * (15.0 * H + (2.0 - H) * (5.0 * 3.0 - (5.0 - 2.0 * H) * (3.0 - 2.0 * H)));
    pres(f.masse, acier, 1e-6);
    pres(f.tirant.unwrap(), acier / 15000.0, 0.01);
    pres(f.portee, 30000.0, 1e-6);
    assert!(f.metacentre > 0.0);
    // Percee sous l'eau, elle ne porte plus que sa matiere : elle coule.
    let mut p = Plan::nouveau("tole percee");
    p.remplir(massif("acier"), |q| q[1] == 0 && q != [8, 0, 8]);
    let trouee = an(&p);
    let l: Vec<_> = l.into_iter().map(|x| if x.0 == [2, 0, 1] { (x.0, &*trouee, 0) } else { x }).collect();
    assert_eq!(flottaison(&l, 1000.0).unwrap().tirant, None);
}

struct Vent(f64);
impl Dehors for Vent {
    fn milieu(&self, _: science::geometrie::P3) -> Milieu {
        Milieu { vitesse: [0.0, 0.0, self.0], ..Default::default() }
    }
    fn solide(&self, p: science::geometrie::P3) -> bool {
        p[1] < -9
    }
}

/// Un moulin de quatre ailes de trois metres dans un vent de huit metres par seconde.
#[test]
fn un_moulin_a_voiles() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&moyeu()), 0);
    let mut pilier = Plan::nouveau("pilier");
    pilier.remplir(massif("chene"), |q| dans(q[0], 4, 12) && q[2] < 12 || dans(q[0], 6, 10) && dans(q[1], 6, 10));
    for y in -9..=0 {
        m.poser([0, y, -1], an(&pilier), 0);
    }
    // Quatre quarts de tour autour de Z.
    let tours: Vec<(u8, [f64; 3])> = (0..24u8).filter_map(|t| {
        let r = science::geometrie::tour(t);
        let z = science::geometrie::tourne(&r, [0.0, 0.0, 1.0]);
        (z[2] > 0.9).then(|| (t, science::geometrie::tourne(&r, [1.0, 0.0, 0.0])))
    }).collect();
    assert_eq!(tours.len(), 4);
    for (t, x) in tours {
        for k in 1..=3 {
            m.poser([x[0].round() as i32 * k, x[1].round() as i32 * k, 0], an(&voile()), t);
        }
    }
    let vent = Vent(8.0);
    let mut max = 0.0f64;
    m.avancer(1e-3, &vent);
    assert_eq!(m.rotors.len(), 1);
    println!("moulin : {:.0} kg m2, rayon {:.2} m, bloque {:?}", m.rotors[0].inertie, m.rotors[0].rayon, m.rotors[0].bloque);
    for _ in 0..1200 {
        m.avancer(0.05, &vent);
        max = max.max(m.rotors[0].souffle * m.rotors[0].vitesse);
    }
    let r = &m.rotors[0];
    let dispo = 0.5 * 1.2 * PI * r.rayon.powi(2) * 512.0;
    println!("{:.0} tr/min a vide, bout de pale {:.1} fois le vent ; au mieux {max:.0} W, {:.2} de ce qui passe", r.vitesse * 9.549, r.vitesse.abs() * r.rayon / 8.0, max / dispo);
    assert!((0.05..0.593).contains(&(max / dispo)));
}

/// Une turbine dans un tuyau large : elle prend a l'eau moins que ce que l'eau perd.
#[test]
fn une_turbine() {
    // Un canal d'un bloc de cote, de six blocs, entre deux lacs ; celui d'amont est cinq metres plus haut.
    struct Barrage;
    impl Dehors for Barrage {
        fn milieu(&self, p: science::geometrie::P3) -> Milieu {
            let haut = if p[2] < 0 { 10.0 } else { 5.0 };
            Milieu { densite: 998.0, pression: ATM + 998.0 * G * haut, oxygene: false, ..Default::default() }
        }
        fn solide(&self, _: science::geometrie::P3) -> bool {
            false
        }
    }
    let mut canal = Plan::nouveau("canal");
    canal.remplir(massif("acier"), |q| [q[0], q[1]].iter().any(|x| *x == 0 || *x == 15));
    let mut paroi = Plan::nouveau("paroi");
    paroi.remplir(massif("acier"), |q| q[1] < 2);
    let mut croix = canal.clone();
    croix.remplir(massif("acier"), |q| dans(q[0], 6, 10) && dans(q[1], 6, 10) || dans(q[0], 7, 9) || dans(q[1], 7, 9));
    croix.liaisons[4] = Liaison::Pivot;
    let mut m = Machine::default();
    for z in 0..6 {
        match z {
            3 => {
                m.poser([0, 0, z], an(&turbine()), 0);
                for (t, y) in (0..24u8).map(|t| (t, science::geometrie::tourne(&science::geometrie::tour(t), [0.0, 1.0, 0.0]))) {
                    let ou = [y[0].round() as i32, y[1].round() as i32, z];
                    if y[2].abs() < 0.1 && !m.pieces.contains_key(&ou) {
                        m.poser(ou, an(&paroi), t);
                    }
                }
            }
            2 => m.poser([0, 0, z], an(&croix), 0),
            _ => m.poser([0, 0, z], an(&canal), 0),
        }
    }
    m.avancer(1e-3, &Barrage);
    println!("rotors {:?}, volumes {}", m.rotors.iter().map(|r| (r.inertie, r.bloque)).collect::<Vec<_>>(), m.fluides.volumes.len());
    let mut mieux = (0.0, 0.0);
    for charge in [0.0, 5.0, 10.0, 15.0, 20.0, 30.0] {
        // Un frein tient la roue a cette vitesse.
        let sens = m.rotors[0].souffle.signum();
        let (mut prise, mut q) = (0.0, 0.0);
        for n in 0..200 {
            m.rotors[0].vitesse = sens * charge;
            m.avancer(0.05, &Barrage);
            if n >= 100 {
                prise += m.rotors[0].souffle * sens * charge / 100.0;
                q += m.fluides.debit([0, 0, 1]).0 / 100.0;
            }
        }
        // Euler : l'eau repart le long des pales, tournee de V tan b - u ; au rayon qui partage le debit en deux.
        let (v, u) = (q / 998.0 / (PI * 0.47 * 0.47), charge * 0.47 / 2f64.sqrt());
        let euler = q * u * (2.0 * v - u);
        println!("{charge} rad/s : {q:.0} kg/s, {:.1} kW pris, {:.1} selon Euler, {:.1} kW de chute, couple {:.0} N m", prise / 1e3, euler / 1e3, q * G * 5.0 / 1e3, m.rotors[0].souffle);
        assert!(prise <= q * G * 5.0, "pas d'energie gratuite");
        if prise > mieux.0 {
            mieux = (prise, euler);
        }
    }
    println!("au mieux {:.1} kW pour {:.1}", mieux.0 / 1e3, mieux.1 / 1e3);
    // Des pales epaisses de deux cases ne couvrent que les deux tiers du tuyau, et leurs bords freinent : loin de l'ideal, jamais
    // au-dela.
    assert!((0.2..1.0).contains(&(mieux.0 / mieux.1)));
    println!("pire {:.1e}", m.fluides.pire);
}

/// Un ballon de verre qu'on chauffe trop eclate a la pression que tient sa paroi : sigma e / r.
#[test]
fn l_eclatement() {
    let d = |q: [usize; 3]| (q[0] as f64 - 7.5).hypot(q[2] as f64 - 7.5);
    let mut m = Machine::default();
    let mut tient = 0.0;
    for y in 0..3 {
        let mut p = Plan::nouveau("bombe");
        p.remplir(massif("verre"), |q| d(q) < 7.6);
        p.vider(|q| d(q) < 6.6 && !(y == 0 && q[1] < 2 || y == 2 && q[1] > 13));
        if y == 0 {
            p.remplir(massif("eau"), |q| d(q) < 6.6 && q[1] == 2);
        }
        let a = an(&p);
        tient = a.morceaux[0].corps.m().traction * H / (6.6 * H);
        m.poser([0, 1 + y, 0], a, 0);
    }
    let mut eclat = None;
    for n in 0..40000 {
        for p in m.pieces.values_mut() {
            p.temperature[0] = (p.temperature[0] + 0.05).min(950.0);
        }
        m.avancer(0.1, &Calme);
        if let Some(Evenement::Creve { pression, energie, .. }) = m.evenements.iter().find(|e| matches!(e, Evenement::Creve { .. })) {
            eclat = Some((*pression, *energie, n));
            break;
        }
        m.evenements.clear();
    }
    let (p, e, n) = eclat.expect("il eclate");
    println!("eclate a {:.1} bar au bout de {} s ({:.1} MJ) ; paroi mince : {:.1} bar", p / 1e5, n / 10, e / 1e6, tient / 1e5);
    assert!(p > 0.5 * tient && p < 1.6 * tient);
}

/// Un feu de charbon sous une chaudiere la fait bouillir.
#[test]
fn un_feu_de_charbon() {
    let mut feu = Plan::nouveau("feu");
    feu.remplir(massif("charbon"), |q| q[1] < 6);
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&feu), 0);
    m.poser([0, 1, 0], an(&chaudiere()), 0);
    m.avancer(0.05, &Calme);
    m.pieces.get_mut(&[0, 0, 0]).unwrap().temperature[0] = 900.0;
    let masse = |m: &Machine| m.pieces.get(&[0, 0, 0]).map_or(0.0, |p| p.reste[0] * p.analyse.morceaux[0].masse);
    let depart = masse(&m);
    for n in 0..9000 {
        m.avancer(0.1, &Calme);
        if n % 1000 == 999 {
            let v = m.fluides.volumes_de([0, 1, 0]).iter().max_by(|a, b| a.eau.total_cmp(&b.eau)).unwrap();
            println!("{} s : braise {:.0} C, charbon {:.0} kg brules, acier {:.0} C, eau {:.0} C, {:.0} kg, vapeur sortie {:.2} kg/s", (n + 1) / 10, m.pieces[&[0, 0, 0]].temperature[0] - ZERO, depart - masse(&m), m.pieces[&[0, 1, 0]].temperature[0] - ZERO, v.etat.t - ZERO, v.eau, m.fluides.debit([0, 1, 0]).1);
        }
    }
    let v = m.fluides.volumes_de([0, 1, 0]).iter().max_by(|a, b| a.eau.total_cmp(&b.eau)).unwrap();
    assert!(v.etat.t > 370.0, "l'eau bout");
}
/// On remplit une cuve vide au seau ; un creux ferme ne prend rien ; ce qu'une piece tient se retrouve apres une sauvegarde.
#[test]
fn verser_et_retrouver() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&cuve("Cuve", false)), 0);
    m.avancer(0.05, &Calme);
    assert!(m.fluides.vide());
    let reste = m.verser([0, 0, 0], 1000.0, 290.0, &Calme);
    let tient = 14.0 * 14.0 * 15.0 * H.powi(3) * 998.0;
    println!("la cuve prend {:.0} kg sur {tient:.0}", 1000.0 - reste);
    pres(1000.0 - reste, tient, 0.02);
    for _ in 0..100 {
        m.avancer(0.05, &Calme);
    }
    pres(m.fluides.total().0, tient, 0.02);
    assert_eq!(m.fluides.eaux([0, 0, 0]).len(), 1);
    // Sauvee, puis relue.
    let r = m.reprises().remove(0);
    let mut n = Machine::default();
    n.poser([0, 0, 0], an(&cuve("Cuve", false)), 0);
    let p = n.pieces.get_mut(&[0, 0, 0]).unwrap();
    (p.reprise, p.pleine) = (r, true);
    n.avancer(0.05, &Calme);
    pres(n.fluides.total().0, m.fluides.total().0, 1e-6);
    // Une chaudiere bouchee.
    let mut f = Machine::default();
    let mut p = chaudiere();
    p.remplir(massif("acier"), |q| q[0] == 0 && dans(q[1], 6, 10) && dans(q[2], 6, 10));
    f.poser([0, 0, 0], an(&p), 0);
    f.avancer(0.05, &Calme);
    assert_eq!(f.verser([0, 0, 0], 100.0, 290.0, &Calme), 100.0);
}

/// Un robinet au bout d'une cuve : pousse a la main, il ferme et ne laisse que son jeu ; tire, il laisse couler.
#[test]
fn un_robinet() {
    let mut m = Machine::default();
    m.poser([0, 2, 0], an(&cuve("Cuve à sortie", true)), 0);
    m.poser([1, 2, 0], an(&tuyau("Tuyau droit", &[0, 1])), 0);
    m.poser([2, 2, 0], an(&robinet()), vers(&[(4, 0), (2, 2)]));
    m.avancer(0.05, &Calme);
    let suite = |m: &mut Machine, sens: f64| {
        assert!(m.pousser([2, 2, 0], [0.0, 0.0, sens], 150.0));
        for _ in 0..20 {
            m.avancer(0.1, &Calme);
        }
        m.fluides.coulisseau([2, 2, 0]).unwrap().s
    };
    pres(suite(&mut m, 1.0), 0.25, 0.01);
    m.verser([0, 2, 0], 1000.0, 288.0, &Calme);
    for _ in 0..50 {
        m.avancer(0.1, &Calme);
    }
    let plein = m.fluides.total().0;
    for _ in 0..100 {
        m.avancer(0.1, &Calme);
    }
    let fuite = (plein - m.fluides.total().0) / 10.0;
    let s = suite(&mut m, -1.0);
    let coule = (plein - m.fluides.total().0) / 2.0;
    println!("{plein:.0} kg ; ferme, il fuit de {fuite:.3} kg/s ; ouvert (s {s:.3}), il laisse {coule:.0} kg/s");
    assert!(plein > 400.0 && fuite.abs() < 0.2 && coule > 20.0);
}
