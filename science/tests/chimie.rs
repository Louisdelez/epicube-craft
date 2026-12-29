//! De vrais fours, compares a la realite.
use science::analyse::Analyse;
use science::chimie::{reagir, Air, Charge};
use science::eau::ATM;
use science::exemples as ex;
use science::fluides::compter;
use science::machine::{Calme, Dehors, Machine, Milieu};
use science::geometrie::P3;
use science::plan::*;
use science::substances::{de, Melange, ELEMENTS, NG, SUBSTANCES};
use std::sync::Arc;

fn an(p: &Plan) -> Arc<Analyse> {
    Arc::new(Analyse::de(p).unwrap())
}
/// Deux soufflets, chacun devant sa tuyere.
struct Deux([(P3, f64); 2]);
impl Dehors for Deux {
    fn milieu(&self, p: P3) -> Milieu {
        let d = self.0.iter().find(|x| x.0 == p).map_or(0.0, |x| x.1);
        Milieu { pression: ATM + d, ..Default::default() }
    }
    fn solide(&self, _: P3) -> bool {
        false
    }
}
/// Un fut de briques : quatorze cases dehors, `creux` dedans ; `fond` : ferme en bas ; `trous` : des events a deux cases du bas.
fn fut(creux: usize, fond: bool, trous: usize) -> Plan {
    let mut p = Plan::nouveau("fut");
    p.remplir(ex::massif("brique"), |_| true);
    let a = (16 - creux) / 2;
    p.vider(|q| (a..a + creux).contains(&q[0]) && (a..a + creux).contains(&q[2]) && (!fond || q[1] > 1));
    if trous > 0 {
        p.vider(|q| (2..2 + trous).contains(&q[1]) && (8 - trous / 2 - trous % 2..8 + trous / 2).contains(&q[2]));
    }
    p
}
/// Tout ce que la machine tient, et ce qui en est sorti : les atomes (kg), l'energie des creux (J).
fn compte(m: &Machine) -> (Vec<f64>, f64) {
    let (mut l, mut e) = m.fluides.inventaire();
    let b = &m.fluides.bilan;
    compter(&mut l, &mut e, &b.gaz.map(|x| -x), -b.eau, None);
    for s in m.fluides.sorties.values() {
        if let Some(c) = &s.coulee {
            compter(&mut l, &mut e, &[0.0; 10], 0.0, Some(c));
        }
    }
    (l, e)
}
fn montre(m: &Machine, ou: P3) -> String {
    let v = m.fluides.volumes_de(ou).iter().max_by(|a, b| a.cases.cmp(&b.cases)).unwrap();
    let g = v.air().max(1e-9);
    let gaz: Vec<String> = (0..10).filter(|k| v.gaz[*k] > 0.005 * g).map(|k| format!("{} {:.0}%", SUBSTANCES[k].formule, 100.0 * v.gaz[k] / g)).collect();
    let c = v.charge.as_deref().map_or(String::new(), |c| {
        let l: Vec<String> = (0..c.kg.len()).filter(|k| c.kg[*k] > 1e-3).map(|k| format!("{} {:.2}", SUBSTANCES[k].formule, c.kg[k])).collect();
        format!("{:.0} K, braise {:.2} [{}]", c.t, c.braise, l.join(", "))
    });
    format!("y{} gaz {:.0} K {} | {}", ou[1], v.etat.t, gaz.join(" "), c)
}

/// Une cheminee : un feu de charbon de bois en bas d'un fut de trois metres tire son air tout seul.
#[test]
fn le_tirage() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&fut(6, true, 2)), 0);
    for y in 1..4 {
        m.poser([0, y, 0], an(&fut(5, false, 0)), 0);
    }
    let reste = m.charger([0, 3, 0], Charge::de(&[(de("carbone"), 10.0)], 290.0), &Calme);
    println!("reste {:.2}", reste.masse());
    for _ in 0..100 {
        m.avancer(0.1, &Calme);
    }
    println!("{}", montre(&m, [0, 0, 0]));
    assert!(m.allumer([0, 0, 0]));
    let avant = compte(&m);
    for n in 0..3600 {
        m.avancer(1.0, &Calme);
        if n % 400 == 399 {
            println!("{} s, {} pas, debit {:.2} g/s", n + 1, m.petits_pas, 1e3 * m.fluides.debit([0, 3, 0]).1);
            for y in 0..4 {
                println!("  {}  mur {:.0} K", montre(&m, [0, y, 0]), m.pieces[&[0, y, 0]].temperature[0]);
            }
        }
    }
    let apres = compte(&m);
    for (k, (a, b)) in avant.0.iter().zip(&apres.0).enumerate() {
        assert!((a - b).abs() < 1e-6 * a.abs().max(1.0), "{} : {a} puis {b}", ELEMENTS[k].0);
    }
}
/// L'air du dehors, et un soufflet qui pousse de tant de pascals dans la tuyere du bloc a cote.
struct Souffle(P3, f64);
impl Dehors for Souffle {
    fn milieu(&self, p: P3) -> Milieu {
        Milieu { pression: ATM + if p == self.0 { self.1 } else { 0.0 }, ..Default::default() }
    }
    fn solide(&self, _: P3) -> bool {
        false
    }
}
/// Un bas fourneau : un fut de briques de `haut` blocs, une tuyere a trente-cinq centimetres du sol, du charbon de bois et du minerai
/// lit par lit : `minerai` kilos pour cinq de charbon.
fn bas_fourneau(haut: i32, souffle: f64, heures: f64, minerai: f64) -> Machine {
    let mut m = Machine::default();
    let mut bas = fut(6, true, 0);
    bas.vider(|q| q[0] < 6 && (6..8).contains(&q[1]) && (7..9).contains(&q[2]));
    m.poser([0, 0, 0], an(&bas), 0);
    for y in 1..=haut {
        m.poser([0, y, 0], an(&fut(6, false, 0)), 0);
    }
    let dehors = Souffle([-1, 0, 0], souffle);
    let charbon = |kg: f64| Charge::de(&[(de("carbone"), 0.95 * kg), (de("chaux"), 0.02 * kg), (de("silice"), 0.03 * kg)], 290.0);
    let lit = Charge::de(&[(de("hematite"), 0.85 * minerai), (de("silice"), 0.12 * minerai), (de("alumine"), 0.03 * minerai)], 290.0);
    let mut file = Charge::default();
    let (mut mis, mut lits, mut mine) = (0.0, 0, 0.0);
    let t0 = std::time::Instant::now();
    let mut pas = 0;
    m.charger([0, haut, 0], charbon(1.0), &dehors);
    m.avancer(0.01, &dehors);
    let mut avant = compte(&m);
    for n in 0..(heures * 3600.0) as usize {
        if file.vide() && n as f64 <= (heures - 0.5) * 3600.0 {
            let mineral = minerai > 0.0 && n > 900 && lits % 2 == 1;
            file = if mineral { lit.clone() } else { charbon(5.0) };
            mine += if mineral { minerai } else { 0.0 };
            compter(&mut avant.0, &mut avant.1, &[0.0; 10], 0.0, Some(&file));
            lits += 1;
        }
        let masse = file.masse();
        file = m.charger([0, haut, 0], file, &dehors);
        mis += masse - file.masse();
        if n == 30 {
            assert!(m.allumer([0, 0, 0]));
        }
        if n % 1000 == 777 {
            // On touche au monde autour : tout se relie de nouveau, sans rien changer.
            m.secouer();
        }
        m.avancer(1.0, &dehors);
        pas += m.petits_pas;
        if n % 1800 == 1799 {
            println!("{:.1} h, {mis:.0} kg mis dont {mine:.0} de minerai, {:.1} pas/s, coupes {}", (n + 1) as f64 / 3600.0, pas as f64 / 1800.0, m.fluides.coupes);
            pas = 0;
            for y in (0..=haut).rev() {
                println!("  {}  mur {:.0} K", montre(&m, [0, y, 0]), m.pieces[&[0, y, 0]].temperature[0]);
            }
        }
    }
    println!("{:.1} s de calcul", t0.elapsed().as_secs_f64());
    let apres = compte(&m);
    let mut reste = (vec![0.0; ELEMENTS.len()], 0.0);
    compter(&mut reste.0, &mut reste.1, &[0.0; 10], 0.0, Some(&file));
    for (k, (a, b)) in avant.0.iter().zip(&apres.0).enumerate() {
        assert!((a - b - reste.0[k]).abs() < 1e-6 * a.abs().max(1.0), "{} : {a} puis {b}", ELEMENTS[k].0);
    }
    m
}
fn tas(m: &Machine, ou: P3) -> Charge {
    m.fluides.volumes_de(ou).iter().max_by_key(|v| v.cases).and_then(|v| v.charge.as_deref()).cloned().unwrap_or_default()
}
fn kg(c: &Charge, mot: &str) -> f64 {
    c.kg[de(mot)]
}
/// Un bas fourneau rend une loupe de fer, solide, dans sa scorie : la moitie du poids du minerai, a 1 200 ou 1 300 degres.
#[test]
fn le_bas_fourneau() {
    let m = bas_fourneau(1, 400.0, 3.0, 5.0);
    let c = tas(&m, [0, 0, 0]);
    let fer = kg(&c, "fer");
    assert!((20.0..38.0).contains(&fer), "{fer}");
    assert!((1400.0..1650.0).contains(&c.t), "{}", c.t);
    assert!(kg(&c, "carbone_dissous") < 0.01 * fer && c.fondu(de("fer")) < 0.2);
}
/// Le meme four, plus haut et mieux souffle, fond le fer : il a pris quatre pour cent de carbone, et c'est de la fonte.
#[test]
fn le_haut_fourneau() {
    let m = bas_fourneau(2, 4000.0, 1.6, 2.5);
    let c = tas(&m, [0, 0, 0]);
    let part = kg(&c, "carbone_dissous") / kg(&c, "fer");
    assert!(kg(&c, "fer") > 5.0 && c.fondu(de("fer")) > 0.9 && part > 0.02, "{part}");
}
/// Un foyer ouvert, une tuyere dans son flanc : ce qu'on y met, et ce qu'on y retrouve.
fn foyer(souffle: f64, charge: &[(&str, f64)], minutes: usize, recharge: f64) -> Machine {
    let mut m = Machine::default();
    let mut bas = fut(6, true, 0);
    bas.vider(|q| q[0] < 6 && (4..5).contains(&q[1]) && (7..9).contains(&q[2]));
    m.poser([0, 0, 0], an(&bas), 0);
    let dehors = Souffle([-1, 0, 0], souffle);
    let l: Vec<(usize, f64)> = charge.iter().map(|(k, m)| (de(k), *m)).collect();
    let r = m.charger([0, 0, 0], Charge::de(&l, 290.0), &dehors);
    println!("reste {:.1}", r.masse());
    m.avancer(1.0, &dehors);
    m.allumer([0, 0, 0]);
    let t0 = std::time::Instant::now();
    for n in 0..minutes * 60 {
        m.avancer(1.0, &dehors);
        let c = m.fluides.volumes_de([0, 0, 0]).iter().max_by_key(|v| v.cases).and_then(|v| v.charge.as_ref()).map_or(0.0, |c| c.kg[de("carbone")]);
        if recharge > 0.0 && c < 0.5 * recharge {
            m.charger([0, 0, 0], Charge::de(&[(de("carbone"), recharge)], 290.0), &dehors);
        }
        if n % (minutes * 10) == minutes * 10 - 1 {
            println!("{} min  {}  mur {:.0} K", (n + 1) / 60, montre(&m, [0, 0, 0]), m.pieces[&[0, 0, 0]].temperature[0]);
        }
    }
    println!("{:.1} s de calcul", t0.elapsed().as_secs_f64());
    m
}
/// Le cuivre : la malachite et le charbon, sous un soufflet. Il fond, et se rassemble.
#[test]
fn le_cuivre() {
    let m = foyer(400.0, &[("carbone", 12.0), ("malachite", 20.0), ("silice", 2.0)], 45, 8.0);
    let c = tas(&m, [0, 0, 0]);
    // La malachite tient 57,5 pour cent de cuivre.
    assert!((10.0..11.5).contains(&kg(&c, "cuivre")), "{}", kg(&c, "cuivre"));
    assert!(c.t > 1357.8 && c.fondu(de("cuivre")) > 0.99, "{}", c.t);
}
/// Du cuivre et du minerai d'etain font du bronze, qui fond bien avant le cuivre.
#[test]
fn le_bronze() {
    let m = foyer(400.0, &[("carbone", 12.0), ("cuivre", 18.0), ("cassiterite", 3.0)], 30, 8.0);
    let mut c = tas(&m, [0, 0, 0]);
    let part = kg(&c, "etain") / (kg(&c, "etain") + kg(&c, "cuivre"));
    assert!((0.05..0.12).contains(&part), "{part}");
    c.a(1300.0);
    assert!(c.fondu(de("cuivre")) > 0.9, "{:?}", c.fonte);
    assert_eq!(science::chimie::matiere(&[(de("cuivre"), 0.9), (de("etain"), 0.1)]), Some("bronze"));
}
/// La coupellation : le vent brule le plomb, pas l'argent.
#[test]
fn la_coupellation() {
    // Un four a reverbere : le feu dans une chambre, sous un soufflet genereux ; ses flammes lechent le bain d'a cote, et ce
    // qu'il leur reste d'air brule le plomb. (Dans le meme creuset, le charbon le rendrait aussitot.)
    let mut m = Machine::default();
    let mut feu = fut(8, true, 0);
    feu.vider(|q| q[0] < 6 && (4..6).contains(&q[1]) && (7..9).contains(&q[2]) || q[0] > 9 && (10..13).contains(&q[1]) && (5..11).contains(&q[2]));
    feu.remplir(ex::massif("brique"), |q| q[1] > 13);
    let mut bain = fut(10, true, 0);
    bain.vider(|q| q[0] < 5 && (10..13).contains(&q[1]) && (5..11).contains(&q[2]));
    bain.remplir(ex::massif("brique"), |q| q[1] > 13 && !((9..13).contains(&q[0]) && (6..10).contains(&q[2])));
    bain.vider(|q| q[0] > 9 && (8..10).contains(&q[1]) && (7..9).contains(&q[2]));
    m.poser([0, 0, 0], an(&feu), 0);
    m.poser([1, 0, 0], an(&bain), 0);
    let dehors = Deux([([-1, 0, 0], 300.0), ([2, 0, 0], 5.0)]);
    let charbon = |kg: f64| Charge::de(&[(de("carbone"), kg)], 290.0);
    assert!(m.charger([0, 0, 0], charbon(10.0), &dehors).masse() < 1e-6);
    assert!(m.charger([1, 0, 0], Charge::de(&[(de("plomb"), 20.0), (de("argent"), 0.4)], 290.0), &dehors).masse() < 1e-6);
    m.avancer(1.0, &dehors);
    m.allumer([0, 0, 0]);
    for n in 0..3600 {
        m.avancer(1.0, &dehors);
        if kg(&tas(&m, [0, 0, 0]), "carbone") < 9.0 {
            m.charger([0, 0, 0], charbon(2.0), &dehors);
        }
        if n % 900 == 899 {
            println!("{}\n{}", montre(&m, [0, 0, 0]), montre(&m, [1, 0, 0]));
        }
    }
    let c = tas(&m, [1, 0, 0]);
    assert!(kg(&c, "plomb") < 0.5 && kg(&c, "argent") > 0.36, "{} {}", kg(&c, "plomb"), kg(&c, "argent"));
}
/// La galene se grille, puis se reduit d'elle-meme : du plomb, et du soufre qui s'en va en fumee.
#[test]
fn la_galene() {
    let m = foyer(60.0, &[("carbone", 4.0), ("galene", 20.0)], 40, 0.0);
    let c = tas(&m, [0, 0, 0]);
    assert!(kg(&c, "plomb") > 5.0 && kg(&c, "galene") < 1.0, "{}", kg(&c, "plomb"));
}
/// Du sable, du natron et de la chaux : le sable seul ne fond qu'a 1 720 degres, le melange coule a 1 200, et c'est du verre.
#[test]
fn le_verre() {
    let mut seul = Charge::de(&[(de("silice"), 5.0)], 1900.0);
    assert!(seul.fondu(de("silice")) < 0.01);
    seul.a(2010.0);
    assert!(seul.fondu(de("silice")) > 0.99);
    let m = foyer(600.0, &[("carbone", 12.0), ("silice", 5.0), ("natron", 2.0), ("chaux", 0.7)], 30, 8.0);
    let mut c = tas(&m, [0, 0, 0]);
    assert!(kg(&c, "silicate_soude") > 1.5, "{}", kg(&c, "silicate_soude"));
    c.a(1450.0);
    println!("{:?}", c.fonte);
    assert!(c.fondu(de("silice")) > 0.9);
}
/// Un four a chaux qui tire tout seul : le calcaire perd son gaz carbonique.
#[test]
fn le_four_a_chaux() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&fut(8, true, 3)), 0);
    for y in 1..3 {
        m.poser([0, y, 0], an(&fut(8, false, 0)), 0);
    }
    for _ in 0..3 {
        m.charger([0, 2, 0], Charge::de(&[(de("carbone"), 8.0)], 290.0), &Calme);
        m.charger([0, 2, 0], Charge::de(&[(de("calcaire"), 25.0)], 290.0), &Calme);
        for _ in 0..30 {
            m.avancer(1.0, &Calme);
        }
    }
    m.allumer([0, 0, 0]);
    for n in 0..5 * 3600 {
        m.avancer(1.0, &Calme);
        if n % 3600 == 3599 {
            println!("{} h, tirage {:.1} g/s", (n + 1) / 3600, 1e3 * m.fluides.debit([0, 2, 0]).1);
            for y in (0..3).rev() {
                println!("  {}  mur {:.0} K", montre(&m, [0, y, 0]), m.pieces[&[0, y, 0]].temperature[0]);
            }
        }
    }
    let c = tas(&m, [0, 0, 0]);
    let cuit = kg(&c, "chaux") * 100.09 / 56.08 / 75.0;
    assert!((0.5..1.0).contains(&cuit), "{cuit}");
}
/// Une meule : le bois a qui l'air manque ne brule pas, il se charbonne.
#[test]
fn la_meule() {
    // Une meule : du bois, a peine d'air.
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&fut(12, true, 1)), 0);
    let r = m.charger([0, 0, 0], Charge::de(&[(de("bois"), 150.0)], 290.0), &Calme);
    let mut toit = fut(12, false, 0);
    toit.remplir(ex::massif("brique"), |q| q[1] > 13 && !(q[0] == 8 && q[2] == 8));
    m.poser([0, 1, 0], an(&toit), 0);
    println!("reste {:.1}", r.masse());
    m.avancer(1.0, &Calme);
    m.allumer([0, 0, 0]);
    for n in 0..5400 {
        m.avancer(1.0, &Calme);
        if n % 3600 == 3599 {
                        println!("{} h", (n + 1) / 3600);
            for y in (0..2).rev() {
                println!("  {}  mur {:.0} K", montre(&m, [0, y, 0]), m.pieces[&[0, y, 0]].temperature[0]);
            }
        }
    }
    let c = tas(&m, [0, 0, 0]);
    // Une bonne meule rend le quart du bois.
    assert!((30.0..50.0).contains(&kg(&c, "carbone")) && kg(&c, "bois") < 15.0, "{} {}", kg(&c, "carbone"), kg(&c, "bois"));
}

/// La coulee : un creuset perce au fond laisse filer son bronze dans le moule du dessous, qui le fige ; les morceaux restent.
#[test]
fn la_coulee() {
    let mut m = Machine::default();
    let mut p = Plan::nouveau("creuset");
    p.remplir(ex::massif("brique"), |_| true);
    p.vider(|q| (3..13).contains(&q[0]) && (3..13).contains(&q[2]) && q[1] > 2);
    p.vider(|q| (7..9).contains(&q[0]) && (7..9).contains(&q[2]));
    let mut moule = Plan::nouveau("moule");
    moule.remplir(ex::massif("brique"), |q| q[1] < 8);
    moule.vider(|q| (4..12).contains(&q[0]) && (2..14).contains(&q[2]) && q[1] > 3);
    m.poser([0, 1, 0], an(&p), 0);
    m.poser([0, 0, 0], an(&moule), 0);
    for q in m.pieces.values_mut() {
        q.temperature.fill(500.0);
    }
    let r = m.charger([0, 1, 0], Charge::de(&[(de("cuivre"), 100.0), (de("etain"), 11.0), (de("carbone"), 2.0)], 1420.0), &Calme);
    assert!(r.masse() < 1e-9);
    m.avancer(0.1, &Calme);
    let (avant, _) = compte(&m);
    for n in 0..60 {
        m.avancer(if n < 20 { 1.0 } else { 60.0 }, &Calme);
        if n % 10 == 9 || n < 4 {
            println!("{}\n{}", montre(&m, [0, 1, 0]), montre(&m, [0, 0, 0]));
        }
    }
    let (apres, _) = compte(&m);
    for (k, (a, b)) in avant.iter().zip(&apres).enumerate() {
        assert!((a - b).abs() < 1e-6 * a.max(1.0), "{} : {a} puis {b}", ELEMENTS[k].0);
    }
    let l = m.ramasser([0, 0, 0], 1e3).unwrap();
    let (cu, sn) = (l.kg[de("cuivre")], l.kg[de("etain")]);
    println!("lingot {cu:.1} + {sn:.1} kg, {:.0} K, {:?}", l.t, science::chimie::matiere(&l.present().collect::<Vec<_>>()));
    assert!(cu > 95.0 && (0.08..0.1).contains(&(sn / (cu + sn))));
    assert_eq!(science::chimie::matiere(&l.present().collect::<Vec<_>>()), Some("bronze"));
    // Un peu d'etain a brule : on ne coule jamais sans perte.
    assert!(l.t < 500.0);
}

/// Les metaux des mines d'aujourd'hui : l'antimoine cede son soufre au fer, le molybdene son oxygene au charbon ; le vanadium, le
/// niobium et le tantale ne le cedent qu'a l'aluminium, l'uranium au magnesium.
#[test]
fn les_metaux_rares() {
    let four = |l: &[(&str, f64)], t: f64, minutes: usize| {
        // Un creuset ferme, dans un four tenu a cette chaleur ; ce qu'il prend de plus, il le rend en dix minutes.
        let mut c = Charge::de(&l.iter().map(|x| (de(x.0), x.1)).collect::<Vec<_>>(), t);
        for _ in 0..minutes * 60 {
            let (mut gaz, mut vapeur, mut u) = ([0.0; 10], 0.0, 0.0);
            gaz[0] = 0.01;
            let m = science::substances::Melange::de(&gaz);
            u += m.u(c.t);
            let chaud = c.t;
            science::chimie::reagir(Some(&mut c), &mut science::chimie::Air { gaz: &mut gaz, vapeur: &mut vapeur, u: &mut u, volume: 0.05, t: chaud }, 0.05, 1.0, false);
            c.a(t + (c.t - t).max(0.0) * 0.998);
        }
        let vu: Vec<String> = c.present().filter(|x| x.1 > 1e-3).map(|(k, x)| format!("{} {x:.2}", SUBSTANCES[k].formule)).collect();
        println!("{l:?} a {t} K -> {:.0} K {}", c.t, vu.join(", "));
        c
    };
    // (le melange, la chaleur, le metal, ce que ses atomes promettent, la part qu'on en tire au moins)
    for (l, t, metal, promis) in [
        (vec![("stibine", 10.0), ("fer", 5.2)], 1250.0, "antimoine", 7.17),
        (vec![("oxyde_molybdene", 10.0), ("carbone", 3.0)], 1300.0, "molybdene", 6.67),
        (vec![("oxyde_vanadium", 10.0), ("aluminium", 5.2)], 1300.0, "vanadium", 5.60),
        (vec![("oxyde_niobium", 10.0), ("aluminium", 3.5)], 1500.0, "niobium", 6.99),
        (vec![("oxyde_tantale", 10.0), ("aluminium", 2.1)], 1700.0, "tantale", 8.19),
        (vec![("uraninite", 10.0), ("magnesium", 1.9)], 1500.0, "uranium", 8.82),
    ] {
        let c = four(&l, t, 90);
        let m = kg(&c, metal);
        assert!((0.85 * promis..promis * 1.01).contains(&m), "{metal} : {m:.2} kg sur {promis}");
    }
    // Au charbon, a la chaleur d'un bas fourneau, l'uranium, le tantale et le vanadium restent des oxydes.
    for (l, metal) in [(vec![("uraninite", 10.0), ("carbone", 3.0)], "uranium"), (vec![("oxyde_tantale", 10.0), ("carbone", 3.0)], "tantale"), (vec![("oxyde_vanadium", 10.0), ("carbone", 5.0)], "vanadium")] {
        let c = four(&l, 1450.0, 60);
        assert!(kg(&c, metal) < 0.5, "{metal} : {:.2}", kg(&c, metal));
    }
}

/// Un four trop charge s'etouffe, son peu de fer se rouille en refroidissant : le carbone qu'il tenait ne reste pas dissous dans
/// rien, et le calcul reste un calcul.
#[test]
fn du_carbone_sans_fer() {
    let l = [("carbone", 28.0), ("fer", 1e-9), ("carbone_dissous", 4e-5), ("wustite", 42.0), ("silice", 5.0), ("fayalite", 28.0)];
    let mut c = Charge::de(&l.map(|(k, x)| (de(k), x)), 290.0);
    for t in (60..3000).step_by(10) {
        let (e, f) = c.energie(t as f64);
        assert!(e.is_finite() && f.part.iter().all(|p| (0.0..=1.0).contains(p)), "{t} K : {e} {f:?}");
    }
    // De l'air, et du temps : ce fer se rouille.
    c.a(1100.0);
    c.braise = 1.0;
    let avant = c.kg[de("carbone")] + c.kg[de("carbone_dissous")];
    for _ in 0..50 {
        let (mut vapeur, mut gaz) = (0.0, [0.0; NG]);
        (gaz[0], gaz[1]) = (0.27, 0.08);
        let mut u = Melange::de(&gaz).u(1100.0);
        reagir(Some(&mut c), &mut Air { gaz: &mut gaz, vapeur: &mut vapeur, u: &mut u, volume: 1.0, t: 1100.0 }, 0.5, 10.0, false);
        assert!(c.t.is_finite() && u.is_finite());
    }
    assert!(c.kg[de("fer")] > 1e-6 || c.kg[de("carbone_dissous")] == 0.0, "{} de fer, {} de carbone dissous", c.kg[de("fer")], c.kg[de("carbone_dissous")]);
    assert!(c.kg[de("carbone")] < avant);
}
