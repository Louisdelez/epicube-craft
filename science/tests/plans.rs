//! Les fours tout faits, comme dans le jeu : poses dans l'air calme, charges a la main, allumes, laisses.
use science::analyse::Analyse;
use science::chimie::Charge;
use science::exemples as ex;
use science::machine::*;
use science::geometrie::P3;
use science::substances::{de, SUBSTANCES};
use std::sync::Arc;

fn monter(l: ex::Montage) -> Machine {
    let mut m = Machine::default();
    for (p, plan, t) in l {
        m.poser(p, Arc::new(Analyse::de(&plan).unwrap()), t);
    }
    m
}
fn montre(m: &Machine, ou: P3) -> String {
    let v = m.fluides.volumes_de(ou).iter().max_by(|a, b| a.cases.cmp(&b.cases)).unwrap();
    let g = v.air().max(1e-9);
    let gaz: Vec<String> = (0..10).filter(|k| v.gaz[*k] > 0.01 * g).map(|k| format!("{} {:.0}%", SUBSTANCES[k].formule, 100.0 * v.gaz[k] / g)).collect();
    let c = v.charge.as_deref().map_or(String::new(), |c| {
        let l: Vec<String> = c.present().filter(|x| x.1 > 1e-2).map(|(k, x)| format!("{} {x:.2}", SUBSTANCES[k].formule)).collect();
        format!("{:.0} K, braise {:.2} [{}]", c.t, c.braise, l.join(", "))
    });
    format!("y{} gaz {:.0} K {} | {} mur {:.0} K", ou[1], v.etat.t, gaz.join(" "), c, m.pieces[&ou].temperature[0])
}
fn tas(m: &Machine, ou: P3) -> Charge {
    m.fluides.volumes_de(ou).iter().max_by_key(|v| v.cases).and_then(|v| v.charge.as_deref()).cloned().unwrap_or_default()
}
fn kg(c: &Charge, mot: &str) -> f64 {
    c.kg[de(mot)]
}
fn mele(l: &[(&str, f64)]) -> Charge {
    Charge::de(&l.iter().map(|(k, x)| (de(k), *x)).collect::<Vec<_>>(), 290.0)
}
fn charbon(kg: f64) -> Charge {
    mele(&[("carbone", 0.95 * kg), ("chaux", 0.02 * kg), ("silice", 0.03 * kg)])
}
/// Un lit mince sous une haute cheminee : `n` futs, jamais plus de `lit` kilos de charbon en bas.
fn mince(n: i32, lit: f64, minerai: &[(&str, f64)], heures: f64) -> Charge {
    let mut m = monter(ex::bas_fourneau(n));
    let (bas, haut) = ([0, 0, 0], [0, n, 0]);
    m.charger(haut, charbon(3.0), &Calme);
    m.avancer(1.0, &Calme);
    assert!(m.allumer(bas));
    let t0 = std::time::Instant::now();
    let (mut pas, mut mis, mut mine) = (0, 0.0, 0.0);
    for t in 0..(heures * 3600.0) as usize {
        let c: f64 = (0..=n).map(|y| kg(&tas(&m, [0, y, 0]), "carbone")).sum();
        if t % 60 == 0 && c < lit {
            mis += 2.0 - m.charger(haut, charbon(2.0), &Calme).masse();
            if t > 1800 && (t as f64) < (heures - 0.7) * 3600.0 {
                m.charger(haut, mele(minerai), &Calme);
                mine += minerai.iter().map(|x| x.1).sum::<f64>();
            }
        }
        m.avancer(1.0, &Calme);
        pas += m.petits_pas;
        if t % 1800 == 1799 {
            println!("{:.1} h, {:.1} pas/s, {mis:.0} kg de charbon, {mine:.0} de minerai, tirage {:.1} g/s, {:.1} s de calcul", (t + 1) as f64 / 3600.0, pas as f64 / 1800.0, 1e3 * m.fluides.debit(haut).1, t0.elapsed().as_secs_f64());
            for y in (0..3).rev() {
                println!("  {}", montre(&m, [0, y, 0]));
            }
            pas = 0;
        }
    }
    tas(&m, bas)
}
/// Des briques, du charbon de bois, du minerai, six metres de haut : du fer, sans soufflet. Il ne fond pas : c'est une eponge.
#[test]
fn du_fer_au_tirage() {
    let c = mince(5, 20.0, &[("hematite", 1.3), ("silice", 0.2)], 3.0);
    let fer = kg(&c, "fer");
    // 31 kg d'hematite en tiennent 21,8.
    assert!((15.0..22.0).contains(&fer) && c.fondu(de("fer")) < 0.2 && kg(&c, "carbone_dissous") < 0.01 * fer, "{fer}");
}
/// Le meme, moins haut, avec de la malachite : le cuivre fond, et reste sous les events.
#[test]
fn du_cuivre_au_tirage() {
    let c = mince(4, 12.0, &[("malachite", 1.8), ("silice", 0.2)], 2.5);
    assert!((12.0..14.6).contains(&kg(&c, "cuivre")) && c.fondu(de("cuivre")) > 0.9, "{}", kg(&c, "cuivre"));
}
/// Rempli jusqu'en haut, le meme four etouffe : le charbon retient l'air, et rien ne se reduit.
#[test]
fn un_four_trop_plein() {
    let mut m = monter(ex::bas_fourneau(3));
    for _ in 0..60 {
        m.charger([0, 3, 0], charbon(5.0), &Calme);
        m.avancer(1.0, &Calme);
    }
    assert!(m.allumer([0, 0, 0]));
    for _ in 0..3600 {
        m.avancer(1.0, &Calme);
    }
    println!("{}", montre(&m, [0, 0, 0]));
    assert!(tas(&m, [0, 0, 0]).t < 1200.0);
}

fn minerai_de_fer(kg: f64) -> Charge {
    mele(&[("hematite", 0.87 * kg), ("silice", 0.10 * kg), ("alumine", 0.03 * kg)])
}

/// Un bloc plus haut : la prise d'air de la soufflerie est dessous.
fn leve(l: ex::Montage) -> ex::Montage {
    l.into_iter().map(|(p, plan, t)| ([p[0], p[1] + 1, p[2]], plan, t)).collect()
}
/// Le sol, et un poteau sous le palier.
struct Poteau;
impl Dehors for Poteau {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, p: P3) -> bool {
        p[1] < 0 || p == [0, 0, -2]
    }
}
/// Un moteur tient la came a tant de tours par seconde ; `long` : le pas qu'on demande (s).
fn souffle(tours: f64, n: i32, heures: f64, long: f64) -> Charge {
    let mut m = monter(leve(ex::four_souffle(n)));
    let (bas, haut) = ([2, 4, 1], [2, 4 + n, 1]);
    let t0 = std::time::Instant::now();
    m.charger(haut, charbon(3.0), &Poteau);
    m.avancer(1e-3, &Poteau);
    println!("{} rotors, {} volumes, {} coulisseaux", m.rotors.len(), m.fluides.volumes.len(), m.fluides.coulisseaux.len());
    let (mut pas, mut air, mut pmax, mut travail, mut lits, mut t, mut mis) = (0, 0.0, 0.0f64, 0.0, 0, 0.0, 0.0);
    let (mut file, mut dit, mut feu, mut panier) = (Charge::default(), 900.0, false, 600.0);
    while t < heures * 3600.0 {
        if t > 20.0 && !feu {
            assert!(m.allumer(bas));
            feu = true;
        }
        if file.vide() && t <= (heures - 0.5) * 3600.0 && t >= panier {
            file = if t > 1500.0 && lits % 2 == 1 { minerai_de_fer(4.0) } else { charbon(5.0) };
            (lits, panier) = (lits + 1, panier.max(t - 60.0) + 60.0);
        }
        let avant = file.masse();
        file = m.charger(haut, file, &Poteau);
        mis += avant - file.masse();
        let e = 0.5 * m.rotors[0].inertie * m.rotors[0].vitesse.powi(2);
        m.rotors[0].vitesse = tours * std::f64::consts::TAU;
        travail += 0.5 * m.rotors[0].inertie * m.rotors[0].vitesse.powi(2) - e;
        m.avancer(long, &Poteau);
        t += long;
        pas += m.petits_pas;
        air += m.fluides.debit(haut).1 * long;
        pmax = pmax.max(m.fluides.volumes_de([1, 4, 1])[0].pression() - 101_325.0);
        if t >= dit {
            println!("{:.0} min, {:.1} pas/s, sortie {:.1} g/s, {pmax:.0} Pa au plus, {:.0} W, {mis:.0} kg mis, {:.1} s de calcul", t / 60.0, pas as f64 / 900.0, 1e3 * air / 900.0, travail / 900.0, t0.elapsed().as_secs_f64());
            (pas, air, pmax, travail) = (0, 0.0, 0.0, 0.0);
            dit += 900.0;
            for y in (bas[1]..=haut[1]).rev() {
                println!("  {}", montre(&m, [bas[0], y, bas[2]]));
            }
        }
    }
    tas(&m, bas)
}
/// La soufflerie, un quart de tour par seconde : le four fait son fer en une heure.
#[test]
fn un_four_souffle() {
    let c = souffle(0.25, 2, 1.0, 0.1);
    assert!(kg(&c, "fer") > 1.5 && c.t > 1400.0, "{} {}", kg(&c, "fer"), c.t);
}
/// La soufflerie seule : ce que donne un coup de piston.
#[test]
fn soufflerie_seule() {
    let mut m = monter(leve(ex::soufflerie()));
    m.avancer(1e-3, &Poteau);
    let mut sorti = 0.0;
    for n in 0..160 {
        if n == 80 {
            // Le premier tour l'amorce.
            sorti = 0.0;
        }
        m.rotors[0].vitesse = 0.25 * std::f64::consts::TAU;
        m.avancer(0.05, &Poteau);
        sorti += m.fluides.debit([0, 4, 1]).1 * 0.05;
    }
    // Un plateau de 14 x 10 cases qui fait cinq cases de course.
    let plein = 140.0 * 5.0 * 0.0625f64.powi(3) * 1.204;
    println!("un tour : {sorti:.3} kg d'air, au mieux {plein:.3}");
    assert!((0.7..1.02).contains(&(sorti / plein)), "{sorti}");
}

/// Le reverbere : le feu a cote du bain, et deux futs de cheminee. `n` : combien de futs.
fn sole(n: i32, l: &[(&str, f64)], heures: f64, chauffe: f64) -> Machine {
    let mut l0 = ex::reverbere();
    l0.truncate(2);
    l0.extend((1..=n).map(|y| ([1, y, 0], ex::fut(), 0)));
    let mut m = monter(l0);
    let (feu, bain) = ([0, 0, 0], [1, 0, 0]);
    let r = m.charger(bain, mele(l), &Calme);
    println!("reste {:.1}", r.masse());
    m.charger(feu, charbon(5.0), &Calme);
    m.avancer(1.0, &Calme);
    assert!(m.allumer(feu));
    let t0 = std::time::Instant::now();
    let (mut pas, mut mis) = (0, 0.0);
    for n in 0..(heures * 3600.0) as usize {
        if n % 60 == 0 && kg(&tas(&m, feu), "carbone") < chauffe {
            mis += 2.0 - m.charger(feu, charbon(2.0), &Calme).masse();
        }
        m.avancer(1.0, &Calme);
        pas += m.petits_pas;
        if n % 1800 == 1799 {
            println!("{:.1} h, {:.1} pas/s, {mis:.0} kg de charbon, tirage {:.1} g/s, {:.1} s de calcul\n  {}\n  {}", (n + 1) as f64 / 3600.0, pas as f64 / 1800.0, 1e3 * m.fluides.debit([1, 1, 0]).1, t0.elapsed().as_secs_f64(), montre(&m, feu), montre(&m, bain));
            pas = 0;
        }
    }
    m
}
/// Le minerai de plomb, a cote du feu et sans soufflet : le plomb d'abord ; puis le vent le brule, et l'argent reste.
#[test]
fn le_plomb_puis_l_argent() {
    let l = [("galene", 30.0), ("argentite", 0.06)];
    let c = tas(&sole(3, &l, 2.6, 8.0), [1, 0, 0]);
    assert!(kg(&c, "plomb") > 18.0 && kg(&c, "galene") < 4.0, "{} {}", kg(&c, "plomb"), kg(&c, "galene"));
    let c = tas(&sole(3, &l, 4.6, 8.0), [1, 0, 0]);
    // 60 g d'argentite tiennent 52 g d'argent ; 28 kg de litharge en gardent 14.
    assert!(kg(&c, "plomb") < 6.0 && (0.034..0.053).contains(&kg(&c, "argent")), "{} {}", kg(&c, "plomb"), kg(&c, "argent"));
}
