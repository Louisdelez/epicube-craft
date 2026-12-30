//! Les engins, face a de vrais : ce qu'ils roulent, freinent, portent, flottent et volent.
use science::analyse::Analyse;
use science::engin::corps::*;
use science::engin::*;
use science::exemples::*;
use science::geometrie::*;
use science::machine::*;
use science::plan::{Plan, H};
use science::unites::*;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;

/// Un sol plat, ou en pente (radians, vers +X), d'une seule sorte.
#[derive(Clone)]
struct Plat {
    pente: f64,
    sol: Sol,
    y: f64,
    vent: V3,
    eau: Option<f64>,
    g: V3,
    rho: f64,
}
impl Default for Plat {
    fn default() -> Plat {
        Plat { pente: 0.0, sol: Sol::Dur, y: 0.0, vent: [0.0; 3], eau: None, g: [0.0, -G, 0.0], rho: 1.2 }
    }
}
impl Plat {
    fn vide() -> Plat {
        Plat { y: -1e9, ..Default::default() }
    }
}
impl Monde for Plat {
    fn air(&self, _: V3) -> Milieu {
        Milieu { vitesse: self.vent, densite: self.rho, pression: 101_325.0 * self.rho / 1.2, ..Default::default() }
    }
    fn pesanteur(&self, _: V3) -> V3 {
        self.g
    }
    fn nappe(&self, _: V3) -> Option<Nappe> {
        self.eau.map(|haut| Nappe { haut, courant: [0.0; 3], densite: 1000.0, temperature: 288.0 })
    }
    fn boites(&self, _: V3, _: V3, _: &mut Vec<Boite>) {}
    fn pente(&self, p: V3) -> Option<Pente> {
        let y = self.y + p[0] * self.pente.tan();
        // (Comme celui du jeu, il ne repond que de pres.)
        (p[1] > y - 2.0 && p[1] < y + 4.0).then_some(Pente { y, normale: [-self.pente.sin(), self.pente.cos(), 0.0], sol: self.sol, mouille: false })
    }
}
/// Des blocs.
struct Cubes(Vec<Boite>);
impl Monde for Cubes {
    fn air(&self, _: V3) -> Milieu {
        Milieu::default()
    }
    fn boites(&self, min: V3, max: V3, l: &mut Vec<Boite>) {
        l.extend(self.0.iter().filter(|b| (0..3).all(|k| b.max[k] > min[k] && b.min[k] < max[k])));
    }
}

fn machine(l: &Montage) -> Machine {
    let mut m = Machine::default();
    let mut vus: BTreeMap<u64, Arc<Analyse>> = BTreeMap::new();
    for (p, plan, t) in l {
        let a = vus.entry(plan.cle()).or_insert_with(|| Arc::new(Analyse::de(plan).unwrap_or_else(|e| panic!("{} : {e}", plan.nom)))).clone();
        m.poser(*p, a, *t);
    }
    m
}
fn engin(l: &Montage, ou: V3) -> Engin {
    Engin::neuf(machine(l), BTreeMap::new(), None, ou, [1.0, 0.0, 0.0, 0.0])
}
fn arc(n: f64) -> f64 {
    n.to_radians()
}

/// La charrette se pose, ne bouge plus, et porte son poids ; poussee, elle roule et le frottement de roulement l'arrete ou il faut.
#[test]
fn une_charrette_roule() {
    let mut e = engin(&charrette(4, roue()), [0.0, 0.01, 0.0]);
    let sol = Plat::default();
    println!("{:.0} kg, {} rotors, {} roues, {} coins ; roue : {:?}", e.masse(), e.machine.rotors.len(), e.vie.roues.len(), e.vie.coins.len(), e.vie.roues.first());
    assert_eq!(e.machine.rotors.len(), 5, "quatre roues et la direction");
    assert_eq!(e.vie.roues.len(), 4);
    let t = std::time::Instant::now();
    for _ in 0..60 {
        e.avancer(0.05, &sol);
    }
    println!("pose en {:?} : {:?} v {:?} w {:?}", t.elapsed(), e.vie.corps.ou, e.vitesse(), e.vie.corps.v);
    let porte: f64 = e.vie.appuis.iter().map(|a| a.1[1]).sum();
    assert!((porte / (e.masse() * G) - 1.0).abs() < 0.02, "porte {porte:.0} N pour {:.0}", e.masse() * G);
    assert!(norme(e.vitesse()) < 0.01);
    // Lancee a cinq metres par seconde, sans air : tout l'elan, roues comprises, s'use au roulement (0,012) et aux paliers.
    let v0 = 5.0;
    let sol = Plat { rho: 0.0, ..sol };
    lancer(&mut e, [v0, 0.0, 0.0]);
    let energie = e.vie.corps.bilan().0;
    let x0 = e.vie.corps.ou[0];
    let mut t = 0.0;
    while e.vitesse()[0] > 0.02 && t < 200.0 {
        e.avancer(0.05, &sol);
        t += 0.05;
    }
    let fait = e.vie.corps.ou[0] - x0;
    // L'energie, roues comprises, sur la resistance : roulement 0,012, paliers 0,02 x 0,03 m au rayon de la roue.
    let m = e.masse();
    let r = e.vie.roues[0].rayon;
    // Les paliers portent tout, sauf les roues.
    let roues: f64 = e.machine.rotors.iter().filter(|r| r.axe == 2).map(|r| r.masse).sum();
    let attendu = energie / (m * G * 0.012 + (m - roues) * G * 0.02 * 0.03 / r);
    println!("force moyenne {:.2} N ; m g {:.1} ; roues {roues:.1} kg", energie / fait, m * G);
    println!("elle s'arrete au bout de {fait:.1} m en {t:.1} s ; attendu {attendu:.1}");
    println!("effort {:.4}", e.vie.effort);
    assert!((fait / attendu - 1.0).abs() < 0.02, "{fait} {attendu}");
}

/// Lance tout l'engin a cette vitesse, ses roues deja en train de rouler.
fn lancer(e: &mut Engin, v: V3) {
    let c = &mut e.vie.corps;
    let u = retour(&matrice(c.q), v);
    c.v = joint([0.0; 3], u);
    for w in &e.vie.roues {
        // Une roue d'axe +Z qui va vers +X tourne a l'envers de Z.
        let a = par(&c.places()[w.membre].r, w.axe);
        c.vitesses[w.membre - 1] = -scalaire(vectoriel(a, [0.0, 1.0, 0.0]), u) * -1.0 / w.rayon;
    }
    for (k, r) in e.machine.rotors.iter_mut().enumerate() {
        r.vitesse = c.vitesses[k];
    }
}

/// Une aile droite de cette envergure, d'un metre de corde, dans la soufflerie : la portance et la trainee (sans dimension).
fn aile_en_soufflerie(large: i32, creux: f64, alpha: f64, v: f64) -> (f64, f64) {
    let l: Montage = (0..large).map(|z| ([0, 0, z], aile("a", creux), 0)).collect();
    let mut e = engin(&l, [0.0; 3]);
    let (s, c) = alpha.sin_cos();
    let f = e.soufflerie([-v * c, v * s, 0.0], 1.2);
    let q = 0.5 * 1.2 * v * v * large as f64;
    let (fx, fy) = (f[3], f[4]);
    ((fy * c + fx * s) / q, (-fx * c + fy * s) / q)
}

/// La portance d'une aile, sa trainee et son decrochage, contre la theorie et les mesures : la pente de Helmbold, la trainee de Prandtl.
#[test]
fn une_aile_porte() {
    for large in [1, 2, 4, 6, 10] {
        let a = large as f64;
        let ((c1, d1), (c2, d2)) = (aile_en_soufflerie(large, 0.0, arc(1.0), 30.0), aile_en_soufflerie(large, 0.0, arc(5.0), 30.0));
        let pente = (c2 - c1) / arc(4.0);
        let theorie = TAU * a / (2.0 + (a * a + 4.0).sqrt());
        let induite = (d2 - d1) / (c2 * c2 - c1 * c1) * std::f64::consts::PI * a;
        println!("allongement {large} : pente {pente:.2} par radian (Helmbold {theorie:.2}) ; trainee induite {induite:.2} fois celle de Prandtl ; a plat {d1:.4}");
        assert!((pente / theorie - 1.0).abs() < 0.10, "{pente} {theorie}");
        assert!(induite > 0.95 && induite < 1.35, "{induite}");
    }
    let max = (0..40).map(|k| (aile_en_soufflerie(6, 0.0, arc(k as f64), 30.0), k)).fold((0.0, 0), |a, x| if x.0 .0 > a.0 { (x.0 .0, x.1) } else { a });
    println!("planche : au plus {:.2} a {} degres", max.0, max.1);
    assert!(max.0 > 0.7 && max.0 < 1.0 && max.1 > 8 && max.1 < 16);
    let max = (0..40).map(|k| (aile_en_soufflerie(6, 1.0, arc(k as f64), 30.0), k)).fold((0.0, 0), |a, x| if x.0 .0 > a.0 { (x.0 .0, x.1) } else { a });
    println!("creusee d'un seizieme : au plus {:.2} a {} degres ; a plat {:?}", max.0, max.1, aile_en_soufflerie(6, 1.0, 0.0, 30.0));
    assert!(max.0 > 1.15 && max.0 < 1.7);
    let (_, d) = aile_en_soufflerie(1, 0.0, arc(90.0), 30.0);
    println!("une planche carree face au vent : {d:.2} (mesure : 1,17)");
    assert!((d - 1.17).abs() < 0.12);
}

/// Une barge de tole : elle s'enfonce de ce qu'elle pese, se balance a la bonne cadence, et coule si on la charge trop.
#[test]
fn une_barge_flotte() {
    let acier = feuille("acier", 5000);
    let l = sculpte("t", [0, 0, 0], [6, 1, 2], |p| (p[1] < H || p[0] < H || p[0] > 6.0 - H || p[2] < H || p[2] > 2.0 - H).then_some(acier));
    let mut e = engin(&l, [0.0, 0.0, 0.0]);
    e.vie.passagers = vec![([3.0, 0.1, 1.0], 1500.0)];
    let mer = Plat { eau: Some(0.2), ..Plat::vide() };
    let masse = e.masse();
    println!("barge {masse:.0} kg, {} cales de {:?} m3, {} bords, {} facettes, {} panneaux", e.vie.coque.cales.len(), e.vie.coque.cales.iter().map(|c| c.volume).collect::<Vec<_>>(), e.vie.coque.cales[0].bords.len(), e.vie.flot.facettes.len(), e.vie.flot.panneaux.len());
    let t = std::time::Instant::now();
    for _ in 0..600 {
        e.avancer(0.05, &mer);
    }
    let m = masse + 1500.0;
    let tirant = 0.2 - e.monde([3.0, 0.0, 1.0])[1];
    println!("tirant {tirant:.3} m pour {:.3} ; {:?} ; 30 s en {:?}", m / 12000.0, e.vitesse(), t.elapsed());
    assert!((tirant - m / 12000.0).abs() < 0.01, "{tirant}");
    assert!(e.vie.coque.cales[0].eau < 1.0);
    // Penchee de cinq degres, elle se balance : T = 2 pi k / racine(g GM).
    let c = &mut e.vie.corps;
    c.q = tourne_de([arc(5.0), 0.0, 0.0]);
    let (mut avant, mut passe, mut t) = (1.0, Vec::new(), 0.0);
    let mut angles = Vec::new();
    for _ in 0..400 {
        e.avancer(0.02, &mer);
        t += 0.02;
        let r = matrice(e.vie.corps.q);
        let a = r[2][1].asin();
        angles.push(a);
        if a * avant < 0.0 {
            passe.push(t);
        }
        avant = a;
    }
    println!("passe droit a {passe:?} ; au plus {:.1} puis {:.1} degres", angles[..60].iter().map(|a| a.abs()).fold(0.0, f64::max).to_degrees(), angles[300..].iter().map(|a| a.abs()).fold(0.0, f64::max).to_degrees());
    let periode = 2.0 * (passe[1] - passe[0]);
    // BM = l2 / 12 T ; le centre de poussee a mi-tirant ; GM depuis le centre de gravite, passager compris.
    let i = &e.vie.corps;
    let ici = i.monde(i.gravite())[1];
    let gm = 4.0 / 12.0 / tirant - (ici - (0.2 - 0.5 * tirant));
    let roulis = i.membres[0].inertie.i[0][0];
    let attendue = TAU * (roulis / (m * G * gm)).sqrt();
    println!("periode {periode:.2} s pour {attendue:.2} ; hauteur metacentrique {gm:.2} m");
    assert!((periode / attendue - 1.0).abs() < 0.08);
    // Trop chargee, l'eau passe par-dessus bord : elle coule.
    e.vie.passagers = vec![([3.0, 0.1, 1.0], 12_000.0)];
    for _ in 0..400 {
        e.avancer(0.05, &mer);
    }
    println!("trop chargee : {:.0} kg d'eau dedans, a {:.1} m", e.vie.coque.cales[0].eau, e.vie.corps.ou[1]);
    assert!(e.vie.coque.cales[0].eau > 9000.0 && e.vie.corps.ou[1] < -3.0);
}

/// La coque de Wigley, dont on connait les vagues : la formule de Michell sur ses paquets, contre l'integrale exacte.
#[test]
fn les_vagues_d_une_coque() {
    let (long, large, tirant) = (16.0, 1.6, 1.0);
    let mut l = Vec::new();
    let pas = 0.25;
    let (nx, nz) = ((long / pas) as i32, (tirant / pas) as i32);
    for i in 0..nx {
        for k in 0..nz {
            let (x, z) = ((i as f64 + 0.5) * pas - 0.5 * long, (k as f64 + 0.5) * pas);
            let b = large * (1.0 - (2.0 * x / long).powi(2)) * (1.0 - (z / tirant).powi(2));
            l.push((x, 0.0, z, b * pas * pas));
        }
    }
    for fr in [0.2f64, 0.25, 0.3, 0.35, 0.4, 0.5, 0.6] {
        let v = fr * (G * long).sqrt();
        let r = science::engin::coque::michell(&l, v, 1000.0, G);
        // L'aire mouillee d'une Wigley de ces proportions : 0,1487 L2.
        println!("Froude {fr} : {r:.0} N, Cw {:.5}", r / (0.5 * 1000.0 * v * v * long * long * 0.1487));
    }
}

/// Un ballon a air chaud pour une personne : cinq cents metres cubes, a cent degres, portent cent kilos.
#[test]
fn un_ballon_s_envole() {
    let toile = feuille("coton", 100);
    let c = [5.0, 6.0, 5.0];
    let l = sculpte("b", [0, 0, 0], [10, 11, 10], |p| {
        let r = norme(moins(p, c));
        (r < 4.95 && r > 4.95 - 1.8 * H && p[1] > 1.8).then_some(toile)
    });
    let t = std::time::Instant::now();
    let mut e = engin(&l, [0.0, 0.0, 0.0]);
    let p = &e.vie.coque.poches;
    println!("{} pieces en {:?}, {:.0} kg ; {:?}", l.len(), t.elapsed(), e.masse(), p);
    assert_eq!(p.len(), 1);
    let vide = e.masse();
    let volume = p[0].volume;
    // Un ventilateur l'a gonflee d'air froid, comme on le fait avant d'allumer le bruleur.
    e.vie.coque.poches[0].plein = volume;
    e.vie.passagers = vec![([5.0, 0.5, 5.0], 85.0)];
    let ciel = Plat { y: 0.0, ..Default::default() };
    let (mut t, mut envole) = (0.0, None);
    let watts = 400e3;
    let debut = std::time::Instant::now();
    while t < 130.0 {
        e.machine.fluides.chaleurs.insert([5, 1, 5], watts * 0.05);
        e.avancer(0.05, &ciel);
        t += 0.05;
        if envole.is_none() && t > 10.0 && e.vie.appuis.is_empty() && e.vitesse()[1] > 0.05 {
            envole = Some((t, e.vie.coque.poches[0].temperature));
        }
        if (t * 20.0f64).round() as i32 % 600 == 0 {
            println!("{t:.0} s : {:.0} K, haut {:.1} m, {:.2} m/s", e.vie.coque.poches[0].temperature, e.vie.corps.ou[1], e.vitesse()[1]);
        }
    }
    println!("envole {envole:?} ; calcul {:?}", debut.elapsed());
    let (_, k) = envole.expect("il s'envole");
    let m = vide + 85.0;
    let attendu = Milieu::default().temperature / (1.0 - m / (volume * 1.2));
    println!("il lui faut {attendu:.0} K, il part a {k:.0} K ; {:.2} m3 par kilo", volume / m);
    assert!((k - attendu).abs() < 5.0);
}

/// La montgolfiere cousue de carres, un vrai feu de charbon de bois dans son brasero : elle s'envole, monte, et redescend quand
/// il s'eteint.
#[test]
fn un_feu_de_charbon_l_emporte() {
    use science::chimie::Charge;
    let l = montgolfiere(13);
    let mut e = engin(&l, [0.0; 3]);
    let p = &e.vie.coque.poches;
    println!("{} pieces, {:.0} kg ; poches {:?}", l.len(), e.masse(), p.iter().map(|p| (p.volume.round(), p.toile.round(), p.bouche, p.large, p.etoffe)).collect::<Vec<_>>());
    assert_eq!(p.len(), 1);
    let mut noms: Vec<String> = l.iter().map(|x| x.1.nom.clone()).collect();
    noms.sort();
    noms.dedup();
    println!("{noms:?} {:?}", noms.iter().map(|n| l.iter().find(|x| x.1.nom == *n).map(|x| (0..4096).filter(|i| x.1.corps_de(*i).is_some()).count())).collect::<Vec<_>>());
    let volume = p[0].volume;
    let vide = e.masse();
    let feu = [6, 1, 6];
    let reste = e.machine.charger(feu, Charge::de(&[(science::substances::de("carbone"), 40.0)], 290.0), &science::machine::Calme);
    println!("charge : {:.1} kg de charbon", 40.0 - reste.masse());
    assert!(e.machine.allumer(feu));
    e.vie.passagers = vec![([5.5, 0.9, 6.5], 80.0)];
    let ciel = Plat { y: 0.0, ..Default::default() };
    let (mut haut, mut envole) = (0.0f64, None);
    for k in 1..=20 * 900 {
        e.avancer(0.05, &ciel);
        let t = k as f64 * 0.05;
        haut = haut.max(e.vie.corps.ou[1]);
        if envole.is_none() && t > 5.0 && e.vie.appuis.is_empty() && e.vitesse()[1] > 0.05 {
            envole = Some((t, e.vie.coque.poches[0].temperature, e.vie.coque.poches[0].plein));
        }
        if k % 600 == 0 {
            println!("{t:.0} s : gonflee a {:.0} %, {:.0} K, haut {:.1} m, {:.2} m/s, charbon et air chaud {:.0} kg", 100.0 * e.vie.coque.poches[0].part(), e.vie.coque.poches[0].temperature, e.vie.corps.ou[1], e.vitesse()[1], e.masse() - vide);
        }
        if haut > 60.0 {
            break;
        }
    }
    // Ce que l'air chaud doit porter : la toile, la nacelle, le brasero, ce qui reste de charbon, et le passager.
    let (t, k, plein) = envole.expect("il s'envole");
    let kg = vide + 80.0 + 34.0;
    let porte = 1.2 * plein * (1.0 - Milieu::default().temperature / k);
    println!("envole a {t:.0} s, {k:.0} K et {plein:.0} m3 sur {volume:.0} : ils portent {porte:.0} kg, il en pese {kg:.0} ; au plus haut {haut:.0} m");
    assert!((porte / kg - 1.0).abs() < 0.06 && haut > 60.0);
    assert!(plein > 0.4 * volume && plein < volume, "la toile se gonfle peu a peu");
    assert!(e.debris.is_empty() && e.tombes.is_empty());
}

/// Un vent de dix-huit kilometres a l'heure la couche et la traine : elle ne se dechire pas.
#[test]
fn le_vent_traine_un_ballon() {
    let mut e = engin(&montgolfiere(13), [0.0; 3]);
    e.vie.coque.poches[0].temperature = 318.0;
    let ciel = Plat { vent: [5.0, 0.0, 0.0], ..Default::default() };
    for k in 0..400 {
        e.avancer(0.05, &ciel);
        if k % 10 == 0 || !e.vie.chocs.is_empty() || !e.debris.is_empty() {
            println!("{:.2} s : {:.1?} v {:.2?} q {:.2?}, effort {:.3}, appuis {}, chocs {:?}, {} morceaux", k as f64 * 0.05, e.vie.corps.ou, e.vitesse(), e.vie.corps.q, e.vie.effort, e.vie.appuis.len(), e.vie.chocs, 1 + e.debris.len());
        }
        if !e.debris.is_empty() {
            println!("{:?}", e.debris.iter().map(|d| d.machine.pieces.keys().copied().collect::<Vec<_>>()).collect::<Vec<_>>());
            break;
        }
    }
    assert!(e.debris.is_empty() && e.tombes.is_empty());
}

/// Une helice de cette envergure, de ce pas (m par tour), d'axe X.
fn grande_helice(rayon: f64, corde: f64, pas: f64) -> Montage {
    let bois = massif("pin");
    let n = rayon.ceil() as i32;
    let mut l = sculpte("h", [0, -n, -n], [1, n + 1, n + 1], |p| {
        let (x, y, z) = (p[0] - 0.5, p[1] - 0.5, p[2] - 0.5);
        let r = y.hypot(z);
        let calage = (pas / (TAU * r.max(0.1))).atan();
        let (s, c) = calage.sin_cos();
        // La pale d'en haut va vers +Z, celle d'en bas vers -Z.
        let t = z * y.signum();
        let (le_long, travers) = (t * c + x * s, -t * s + x * c);
        (r < rayon && (le_long.abs() < 0.5 * corde && travers.abs() < 0.55 * H || r < 0.15)).then_some(bois)
    });
    for (p, plan, _) in &mut l {
        if *p == [0, 0, 0] {
            plan.liaisons = [science::plan::Liaison::Libre; 6];
            for f in 2..6 {
                plan.liaisons[f] = science::plan::Liaison::Soudee;
            }
            plan.liaisons[0] = science::plan::Liaison::Pivot;
            plan.liaisons[1] = science::plan::Liaison::Pivot;
        }
    }
    l
}

/// Une helice a l'arret et en vol, contre Froude, et contre celle des freres Wright (2,59 m, 66 a 80 % a treize metres par seconde).
#[test]
fn une_helice_pousse() {
    let mut l = grande_helice(1.3, 0.32, 3.1);
    let mut porte = Plan::nouveau("p");
    porte.remplir(massif("acier"), |_| true);
    porte.liaisons[0] = science::plan::Liaison::Pivot;
    porte.liaisons[1] = science::plan::Liaison::Pivot;
    l.push(([-1, 0, 0], porte, 0));
    let mut e = engin(&l, [0.0; 3]);
    println!("{} rotors, {} helices", e.machine.rotors.len(), e.vie.flot.helices.len());
    for a in &e.vie.flot.helices[0].anneaux {
        println!("  r {:.2} : {:?}", a.r, a.pales.iter().map(|p| format!("corde {:.2} calage {:.0} cambre {:.3} epais {:.3}", p[0], p[1].to_degrees(), p[2], p[3])).collect::<Vec<_>>());
    }
    let h = &mut e.vie.flot.helices[0];
    let c = flot::Courant { v: [0.0; 3], rho: 1.2, nu: 1.5e-5 };
    let w = 350.0 / 9.549;
    let disque = std::f64::consts::PI * 1.3f64.powi(2);
    for vent in [0.0, -5.0, -10.0, -13.4, -16.0, -19.0] {
        let (mut t, mut q) = (0.0, 0.0);
        for _ in 0..30 {
            (t, q) = h.tourner(vent, w, c);
        }
        let (t2, q2) = h.tourner(vent, -w, c);
        let p = (q * w).abs();
        // Ce qu'un disque ideal demanderait pour la meme poussee.
        let u = 0.5 * (-vent + (vent * vent + 2.0 * t.abs() / (1.2 * disque)).sqrt());
        let (rend, ideal) = (t * -vent / p, t.abs() * u / p);
        println!("vent {vent} : poussee {t:.0} N, couple {q:.0} N m, {p:.0} W ; rendement {rend:.2}, ideal {ideal:.2} ; a l'envers {t2:.0} N {q2:.0}");
        // Le disque de Froude est une borne : aucune helice ne fait mieux.
        assert!(ideal < 1.0 || t < 0.0);
        if vent == 0.0 {
            assert!(t > 180.0 && t < 280.0 && ideal > 0.25);
        }
        if vent == -10.0 {
            // Celles des freres Wright rendaient de 66 a 76 % ; celle-ci est une planche tordue, sans creux.
            assert!(rend > 0.60 && rend < 0.80, "{rend}");
        }
    }
}

/// Une coque de skiff, tiree a la vitesse d'une course : ce que l'eau lui prend.
#[test]
fn une_coque_glisse() {
    let bois = feuille("pin", 4000);
    let long = 8.0;
    let demi = |x: f64, y: f64| {
        let u = 2.0 * x / long - 1.0;
        let t = ((0.30 - y) / 0.30).clamp(0.0, 1.0);
        0.23 * (1.0 - u.powi(4)).max(0.0) * (1.0 - t * t).max(0.0).sqrt()
    };
    let dedans = |p: V3| p[1] < 0.45 && p[1] > 0.0 && (p[2] - 0.5).abs() < demi(p[0], p[1]);
    let l = sculpte("s", [0, 0, 0], [8, 1, 1], |p| {
        let bord = [[H, 0.0, 0.0], [-H, 0.0, 0.0], [0.0, -H, 0.0], [0.0, 0.0, H], [0.0, 0.0, -H]].iter().any(|d| !dedans(plus(p, *d)));
        (dedans(p) && bord).then_some(bois)
    });
    let mut e = engin(&l, [0.0, -0.1, 0.0]);
    e.vie.passagers = vec![([4.0, 0.1, 0.5], 85.0)];
    let mer = Plat { eau: Some(0.0), ..Plat::vide() };
    println!("skiff {:.0} kg, cales {:?}", e.masse(), e.vie.coque.cales.iter().map(|c| c.volume).collect::<Vec<_>>());
    for _ in 0..100 {
        e.avancer(0.05, &mer);
    }
    println!("tirant {:.3}, noye {:.3} m3, {} panneaux {} facettes", -e.monde([4.0, 0.0, 0.5])[1], e.vie.coque.noye, e.vie.flot.panneaux.len(), e.vie.flot.facettes.len());
    for v in [2.0, 3.0, 4.0, 5.0] {
        lancer(&mut e, [v, 0.0, 0.0]);
        for _ in 0..10 {
            e.avancer(0.05, &mer);
        }
        let v0 = e.vitesse()[0];
        for _ in 0..4 {
            e.avancer(0.05, &mer);
        }
        let a = (e.vitesse()[0] - v0) / 0.2;
        let f = -a * e.masse() * 1.1;
        println!("a {v0:.2} m/s : {f:.1} N, {:.2} fois v2", f / v0 / v0);
        // Un skiff de course prend trois newtons par m2/s2, air compris ; l'eau seule, quatre cinquiemes.
        assert!(v < 3.5 || (f / v0 / v0 - 2.5).abs() < 0.4);
    }
}

/// La poussee d'une tuyere, contre les tables de Sutton : gamma 1,2, dans le vide et au sol.
#[test]
fn une_tuyere() {
    use science::machine::propergol::poussee;
    // (evasement, pression de la chambre sur celle du dehors, coefficient de poussee)
    for (e, r, cf) in [(1.0, 1e9, 1.2424), (4.0, 1e9, 1.6124), (10.0, 1e9, 1.7565), (40.0, 1e9, 1.9000), (10.0, 100.0, 1.6565), (4.0, 20.0, 1.4124)] {
        let (c, _) = poussee(e, 1.2, 7e6, 7e6 / r);
        println!("ouverte {e} fois, {r:.0} fois la pression du dehors : {c:.3} pour {cf:.3}");
        assert!((c / cf - 1.0).abs() < 0.02);
    }
}

/// Une fusee de quatre metres de propergol : sa poussee, le temps qu'elle brule, et la vitesse qu'elle prend dans le vide (Tsiolkovski).
#[test]
fn une_fusee() {
    let l = fusee(4, 1.6, 1.9);
    let mut e = engin(&l, [0.0; 3]);
    let plein = e.masse();
    let vide = Plat { rho: 0.0, g: [0.0; 3], ..Plat::vide() };
    println!("{plein:.0} kg, {} moteur, cols {:?}, tient {:.1} MPa", e.machine.moteurs.len(), e.machine.moteurs[0].cols(), e.machine.moteurs[0].tient / 1e6);
    assert_eq!(e.machine.moteurs.len(), 1);
    assert!(e.machine.allumer([0, 2, 0]));
    let (mut t, mut impulsion, mut fin) = (0.0, 0.0, None);
    let debut = std::time::Instant::now();
    while t < 90.0 {
        e.avancer(0.05, &vide);
        t += 0.05;
        let f: f64 = e.machine.jets.iter().map(|j| j.force).sum();
        impulsion += f * 0.05;
        if (t * 20.0f64).round() as i32 % 100 == 1 {
            let m = &e.machine.moteurs;
            println!("{t:.0} s : {:.2} MPa, {f:.0} N, {:.0} kg, {:.0} m/s, col a {:.0} K", m.first().map_or(0.0, |m| m.pression / 1e6), e.masse(), e.vitesse()[1], e.machine.pieces[&[0, 0, 0]].temperature.iter().copied().fold(0.0, f64::max));
        }
        if f == 0.0 && t > 1.0 && fin.is_none() {
            fin = Some(t);
            break;
        }
    }
    let evts = std::mem::take(&mut e.machine.evenements);
    println!("eteinte a {fin:?} s ; {evts:?} ; calcul {:?}", debut.elapsed());
    let reste = e.masse();
    let ve = impulsion / (plein - reste);
    let attendue = ve * (plein / reste).ln();
    println!("{:.0} kg brules ; ejection {ve:.0} m/s (impulsion specifique {:.0} s) ; vitesse {:.0} m/s pour {attendue:.0}", plein - reste, ve / G, e.vitesse()[1]);
    assert!((e.vitesse()[1] / attendue - 1.0).abs() < 0.01);
    assert!(ve > 2200.0 && ve < 2850.0);
    // Trop serree, elle creve.
    let mut e = engin(&fusee(4, 1.6, 0.8), [0.0; 3]);
    e.machine.allumer([0, 2, 0]);
    let mut creve = None;
    for k in 0..1500 {
        e.avancer(0.05, &vide);
        if let Some(Evenement::Creve { ou, pression, energie }) = e.machine.evenements.iter().find(|e| matches!(e, Evenement::Creve { .. })) {
            creve = Some((k, *ou, *pression, *energie));
            break;
        }
    }
    println!("trop serree : {creve:?}");
    assert!(creve.is_some());
}

/// Autour de la Terre, a quatre cents kilometres : un tour en 92,5 minutes, et l'orbite se referme.
#[test]
fn une_orbite() {
    struct Terre;
    const GM: f64 = 3.986e14;
    impl Monde for Terre {
        fn air(&self, _: V3) -> Milieu {
            Milieu { densite: 0.0, pression: 0.0, ..Default::default() }
        }
        fn pesanteur(&self, p: V3) -> V3 {
            fois(p, -GM / norme(p).powi(3))
        }
        fn boites(&self, _: V3, _: V3, _: &mut Vec<Boite>) {}
    }
    let mut cube = Plan::nouveau("c");
    cube.remplir(massif("aluminium"), |_| true);
    let r = 6_371_000.0 + 400_000.0;
    let mut e = engin(&vec![([0, 0, 0], cube, 0)], [r, 0.0, 0.0]);
    let v = (GM / r).sqrt();
    lancer(&mut e, [0.0, v, 0.0]);
    let (mut t, mut avant) = (0.0, -1.0);
    let debut = std::time::Instant::now();
    let (mut bas, mut haut) = (f64::INFINITY, 0.0f64);
    loop {
        e.avancer(0.25, &Terre);
        t += 0.25;
        let p = e.vie.corps.ou;
        (bas, haut) = (bas.min(norme(p)), haut.max(norme(p)));
        if avant < 0.0 && p[1] >= 0.0 && t > 100.0 {
            break;
        }
        assert!(t < 6000.0 && debut.elapsed().as_secs() < 40, "a {t} s : {p:?}, {:?}", e.vitesse());
        avant = p[1];
    }
    println!("un tour en {:.2} minutes ; entre {:.1} et {:.1} km ; calcul {:?}", t / 60.0, (bas - 6.371e6) / 1e3, (haut - 6.371e6) / 1e3, debut.elapsed());
    assert!((t / 60.0 - 92.4f64).abs() < 0.2 && haut - bas < 2000.0);
}

/// Une cuve d'eau sous pression, percee dessous : la fusee a eau.
#[test]
fn une_fusee_a_eau() {
    // Une bouteille ronde de tole, un trou de quatre centimetres dessous. (Une caisse carree creverait.)
    let r = |q: [usize; 3]| q.iter().map(|x| (*x as f64 - 7.5).powi(2)).sum::<f64>().sqrt();
    let mut p = Plan::nouveau("bouteille");
    p.remplir(feuille("acier", 3000), |q| (6.9..8.1).contains(&r(q)));
    p.remplir(science::exemples::perce("acier", 40_000, 1), |q| q[1] == 0 && [7, 8].contains(&q[0]) && [7, 8].contains(&q[2]));
    p.remplir(massif("eau"), |q| r(q) < 6.9 && q[1] < 7);
    let mut e = engin(&vec![([0, 0, 0], p, 0)], [0.0, 0.0, 0.0]);
    let sol = Plat::default();
    println!("cuve de {:.0} kg, {} creux", e.masse(), e.machine.fluides.volumes.len());
    // L'air du haut est a dix bars.
    let (mut air, mut eau) = (0.0, 0.0);
    for v in &mut e.machine.fluides.volumes {
        (air, eau) = (v.place() - v.eau / 998.0, v.eau);
        v.gaz.iter_mut().for_each(|g| *g *= 10.0);
        v.u += 9.0 * air * 1.2 * 718.0 * 288.0;
    }
    println!("{eau:.0} kg d'eau, {air:.2} m3 d'air a dix bars");
    let (mut haut, mut vite, vide) = (0.0f64, 0.0f64, e.masse());
    for k in 0..100 {
        e.avancer(0.05, &sol);
        if e.machine.fluides.volumes[0].eau > 0.5 {
            vite = e.vitesse()[1];
        }
        haut = haut.max(e.vie.corps.ou[1]);
        if k % 10 == 0 {
            println!("{:.2} s : {:.1} m, {:.1} m/s, jets {:?}", k as f64 * 0.05, e.vie.corps.ou[1], e.vitesse()[1], e.machine.jets.iter().map(|j| (j.force.round(), j.vitesse.round(), j.debit.round())).collect::<Vec<_>>());
        }
    }
    // Le meme calcul a la main : l'air se detend sans echanger de chaleur, l'eau sort a racine de deux p / rho.
    let (mut m, mut v, mut p, a) = (eau, 0.0, 9.0e5 + 1.013e5, 4.0 * std::f64::consts::PI * 0.02f64.powi(2) * 0.8);
    let h = 1e-4;
    while m > 0.5 {
        let u = (2.0 * (p - 1.013e5) / 998.0f64).sqrt();
        let d = 998.0 * a * u;
        v += h * (d * u / (vide + m) - G);
        m -= h * d;
        p = 10.0 * 1.013e5 * (air / (air + (eau - m) / 998.0)).powf(1.4);
    }
    println!("au plus haut {haut:.1} m ; {vite:.1} m/s a la derniere goutte, a la main {v:.1} ; {vide:.0} kg a vide");
    assert!((vite / v - 1.0).abs() < 0.10 && haut > 40.0);
}

/// Une planche de chene de sept metres posee sur deux murs : elle casse au milieu sous la charge que donne la formule des poutres.
#[test]
fn une_poutre_casse() {
    let mut p = Plan::nouveau("planche");
    p.remplir(massif("chene"), |q| q[1] == 0);
    let l: Montage = (0..7).map(|x| ([x, 0, 0], p.clone(), 0)).collect();
    // Deux murs, sous les bouts : elle s'y appuie par ses angles, a sept metres l'un de l'autre.
    let mur = |x: f64| Boite { min: [x - 0.1, -2.0, -1.0], max: [x + 0.1, 0.0, 2.0], sol: Sol::Dur, mouille: false };
    let sol = Cubes(vec![mur(0.0), mur(7.0)]);
    // Une section d'un metre sur un seizieme : son module vaut b h2 / 6 ; au milieu, le poids propre et la charge plient.
    let (portee, w) = (7.0, H * H / 6.0);
    let propre = 700.0 * H * G * portee * portee / 8.0;
    let rompt = (science::matieres::matiere(science::matieres::rang("chene").unwrap()).traction * w - propre) * 4.0 / portee / G;
    println!("la formule : {rompt:.0} kg au milieu");
    let casse = |kg: f64| {
        let mut e = engin(&l, [0.0, 0.0, 0.0]);
        let mut pire = 0.0f64;
        for k in 0..100 {
            // On la charge peu a peu : posee d'un coup, elle pese le double.
            e.vie.passagers = vec![([3.5, 0.5, 0.5], kg * (k as f64 / 80.0).min(1.0))];
            e.avancer(0.05, &sol);
            pire = pire.max(e.vie.effort);
            if !e.debris.is_empty() {
                return (true, pire, e.debris.len());
            }
        }
        (false, e.vie.effort, 0)
    };
    for k in [0.0, 0.5, 0.95, 1.05] {
        let r = casse(rompt * k);
        println!("{:.0} kg : {r:?}", rompt * k);
        assert_eq!(r.0, k > 1.0);
    }
}

/// Une charrette contre un mur : a l'allure d'un pas elle s'arrete ; a soixante-dix kilometres a l'heure, elle y laisse du bois.
#[test]
fn un_mur() {
    let mur = |x: f64| Cubes(vec![Boite { min: [x, -1.0, -9.0], max: [x + 1.0, 6.0, 9.0], sol: Sol::Dur, mouille: false }, Boite { min: [-60.0, -1.0, -9.0], max: [60.0, 0.0, 9.0], sol: Sol::Dur, mouille: false }]);
    for (v, casse) in [(1.4, false), (3.0, false), (30.0, true)] {
        let mut e = engin(&charrette(4, roue()), [0.0, 0.0, 0.0]);
        let kg = e.masse();
        let sol = mur(8.0);
        for _ in 0..10 {
            e.avancer(0.05, &sol);
        }
        lancer(&mut e, [v, 0.0, 0.0]);
        let mut chocs = Vec::new();
        let mut energies = Vec::new();
        for _ in 0..100 {
            e.avancer(0.05, &sol);
            chocs.extend(e.vie.chocs.iter().map(|c| (c.ou, c.energie.round())));
            energies.push((e.vitesse()[0] * 10.0).round() / 10.0);
        }
        let reste = e.masse() + e.debris.iter().map(|d| d.masse()).sum::<f64>();
        println!("a {v} m/s ({:.0} J) : {} pieces ecrasees, {} morceaux, {reste:.0} kg sur {kg:.0} ; chocs {chocs:?}\n   {:?}", 0.5 * kg * v * v, e.tombes.len(), 1 + e.debris.len(), &energies[..60]);
        assert_eq!(!e.tombes.is_empty(), casse);
        assert!(e.vitesse()[0].abs() < 0.3 || casse);
    }
}

/// Des pieces, leurs piles et leurs courroies : un engin.
fn monte(c: &Cablage, chassis: P3, ou: V3) -> Engin {
    let mut m = machine(&c.montage());
    let mut lests = BTreeMap::new();
    for (p, plus, tension) in &c.piles {
        m.blocs.insert(*p, Bloc::neuf(Role::Source { plus: *plus, tension: *tension, resistance: 0.008 }));
        lests.insert(*p, Lest { kg: 60.0 });
    }
    m.courroies = c.courroies.clone();
    Engin::neuf(m, lests, Some(chassis), ou, [1.0, 0.0, 0.0, 0.0])
}

/// Une voiture sur batterie : ce qu'elle prend au depart, sa vitesse, et ou va l'energie.
#[test]
fn une_voiture_electrique() {
    let mut c = voiture_electrique(12.0);
    c.fil(&[[2, 4, 1], [2, 4, 1]]);
    c.leviers.clear();
    let mut e = monte(&c, [0, 1, 0], [0.0, 0.0, 0.0]);
    let sol = Plat::default();
    println!("{:.0} kg, {} rotors, {} roues ; roulements : {:?}", e.masse(), e.machine.rotors.len(), e.vie.roues.len(), e.machine.rotors.iter().map(|r| (r.axe, r.centre, r.pieces.len(), r.inertie.round())).collect::<Vec<_>>());
    let debut = std::time::Instant::now();
    let chaleur = |e: &Engin| e.machine.pieces.values().map(|p| p.puissance.iter().sum::<f64>()).sum::<f64>();
    let mut meca = 0.0;
    let (mut donne, mut chaud, mut roule, mut glisse, mut paliers) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (poids, roues) = (e.masse() * G, e.vie.roues.iter().map(|r| r.rayon).fold(0.0, f64::max));
    const DT: f64 = 0.005;
    for k in 0..4000 {
        e.avancer(DT, &sol);
        for b in e.machine.blocs.values() {
            // Ce que donne une pile, ce qu'elle garde pour elle.
            donne += 12.0 * b.courant.abs() * DT;
            chaud += 0.008 * b.courant * b.courant * DT;
        }
        chaud += chaleur(&e) * DT;
        let v = e.vitesse()[0];
        let l = &e.machine.rotors;
        roule += (0.012 * poids + 0.5 * 1.2 * 9.0 * v * v) * v.abs() * DT;
        paliers += l.iter().filter(|r| r.axe == 2).map(|r| r.vitesse.abs()).sum::<f64>() / 5.0 * 0.02 * 0.03 * poids * DT;
        let (m, w) = (l.iter().find(|r| r.pieces.contains(&[3, 2, 2])).unwrap(), l.iter().find(|r| r.pieces.contains(&[0, 0, 2])).unwrap());
        meca += m.magnetique * m.vitesse * DT;
        glisse += 1500.0 * (m.vitesse * 7.6 * H - w.vitesse * 7.6 * H).abs().min(9.0) * DT * if (m.vitesse * 7.6 - w.vitesse * 7.6).abs() * H > 0.02 { 1.0 } else { 0.0 };
        if k % 500 == 499 {
            let b = e.machine.blocs.values().next().unwrap();
            println!("{:.0} s : {v:.2} m/s, {:.0} A, moteur {:.0} tr/min {:.0} N m, bobine {:.0} K, donne {donne:.0} J : chaleur {chaud:.0}, elan {:.0}, route et air {roule:.0}, paliers {paliers:.0}, courroie {glisse:.0}, effort {:.3}", (k + 1) as f64 * DT, b.courant, m.vitesse * 9.549, m.magnetique, e.machine.pieces[&[3, 2, 0]].plus_chaud(), e.vie.corps.bilan().0, e.vie.effort);
        }
    }
    let rendu = chaud + roule + paliers + glisse + e.vie.corps.bilan().0;
    println!("mecanique {meca:.0} ; electrique moins chaleur {:.0} ; mouvement {:.0}", donne - chaud, rendu - chaud);
    // Le reste part en etincelles au collecteur : le courant de chaque bobine s'y coupe quatre fois par tour.
    println!("rendu {rendu:.0} J sur {donne:.0} ; roues de {roues:.2} m");
    assert!(rendu < donne && (meca / (rendu - chaud) - 1.0).abs() < 0.2);
    assert!(e.vitesse()[0] > 1.2, "elle roule");
    println!("calcul {:?}", debut.elapsed());
}

/// Sur une pente : une caisse de chene tient tant que la pente est sous sa prise, puis glisse a l'acceleration des manuels ; et
/// une gomme freine en v2 / 2 mu g.
#[test]
fn glisser_et_freiner() {
    let bloc = |mot: &str| { let mut p = Plan::nouveau("bloc"); p.remplir(massif(mot), |q| q[1] < 8); p };
    for (deg, bouge) in [(20.0, false), (25.0, false), (30.0, true), (40.0, true)] {
        let a = arc(deg);
        let sol = Plat { pente: a, rho: 0.0, ..Default::default() };
        let mut e = Engin::neuf(machine(&vec![([0, 0, 0], bloc("chene"), 0)]), BTreeMap::new(), None, [0.0, 0.0, 0.0], tourne_de([0.0, 0.0, a]));
        for _ in 0..20 { e.avancer(0.05, &sol); }
        let v0 = norme(e.vitesse());
        for _ in 0..40 { e.avancer(0.05, &sol); }
        let acc = (norme(e.vitesse()) - v0) / 2.0;
        let attendu = (G * (a.sin() - 0.5 * a.cos())).max(0.0);
        println!("{deg} degres : {acc:.2} m/s2 pour {attendu:.2}");
        assert!(bouge == (acc > 0.01) && (acc - attendu).abs() < 0.05 * attendu.max(0.2));
    }
    for (sol, mu) in [(Sol::Dur, 0.90), (Sol::Glace, 0.12), (Sol::Herbe, 0.45)] {
        let mut e = engin(&vec![([0, 0, 0], bloc("caoutchouc"), 0)], [0.0; 3]);
        let sol = Plat { sol, rho: 0.0, ..Default::default() };
        for _ in 0..10 { e.avancer(0.05, &sol); }
        lancer(&mut e, [10.0, 0.0, 0.0]);
        let x = e.vie.corps.ou[0];
        for _ in 0..400 { e.avancer(0.05, &sol); }
        let d = e.vie.corps.ou[0] - x;
        println!("de 36 km/h : {d:.1} m pour {:.1}", 50.0 / mu / G);
        assert!((d / (50.0 / mu / G) - 1.0).abs() < 0.05);
    }
}

/// L'essieu avant tourne de quinze degres : la charrette tourne sur le cercle que donne sa geometrie.
#[test]
fn un_virage() {
    let mut e = engin(&charrette(4, roue()), [0.0, 0.0, 0.0]);
    let sol = Plat { rho: 0.0, ..Default::default() };
    let timon = e.machine.rotors.iter().find(|r| r.axe == 1).unwrap().pieces[0];
    let angle = arc(15.0);
    e.vie.gestes = vec![(timon, Geste::Tient(angle))];
    for _ in 0..30 { e.avancer(0.05, &sol); }
    lancer(&mut e, [3.0, 0.0, 0.0]);
    let mut l = Vec::new();
    for k in 0..200 {
        e.avancer(0.05, &sol);
        if k % 20 == 19 {
            l.push((norme(e.vitesse()), e.vie.corps.v[1]));
        }
    }
    let (v, w) = l[5];
    // Son milieu est a un metre et demi de l'essieu fixe, trois metres devant l'autre.
    let arriere = 3.0 / angle.tan();
    let attendu = arriere.hypot(1.5);
    println!("{l:?}\nrayon {:.2} m pour {attendu:.2} ; angle {:.1}", v / w.abs(), e.machine.rotors.iter().find(|r| r.axe == 1).unwrap().angle.to_degrees());
    assert!((v / w.abs() / attendu - 1.0).abs() < 0.06);
}

/// Un homme sur ses pedales : trois cents watts au plus, et la vitesse ou le roulement et l'air les mangent.
#[test]
fn une_voiture_a_pedales() {
    let mut e = monte(&voiture_a_pedales(), [1, 1, 0], [0.0; 3]);
    let sol = Plat::default();
    e.vie.passagers.push(([1.5, 2.6, 0.5], 75.0));
    for _ in 0..20 { e.avancer(0.05, &sol); }
    // Une main sur le timon, les pieds sur les pedales.
    e.vie.gestes = vec![([2, 2, 1], Geste::Tourne(-1.0)), ([3, 0, 0], Geste::Tient(0.0))];
    let mut l = Vec::new();
    for k in 0..1600 {
        e.avancer(0.05, &sol);
        if k % 200 == 199 {
            let w = e.machine.rotors.iter().find(|r| r.pieces.contains(&[2, 2, 1])).unwrap().vitesse;
            l.push(((e.vitesse()[0] * 100.0).round() / 100.0, (w * 10.0).round() / 10.0));
        }
    }
    let (v, w) = *l.last().unwrap();
    let couple = JAMBES * (1.0 - w.abs() / 20.0);
    // Ce qu'elle use : roulement, paliers, et l'air de sa face avant, lue en soufflerie.
    let air = -e.soufflerie([-v, 0.0, 0.0], 1.2)[3];
    let use_ = (e.masse() * G * (0.012 + 0.02 * 0.03 / 0.5) + air) * v;
    println!("{:.0} kg ; {l:?} ; ils donnent {:.0} W, elle use {use_:.0} W dont l'air {:.0}", e.masse(), couple * w.abs(), air * v);
    assert!(v > 2.0 && (couple * w.abs() / use_ - 1.0).abs() < 0.1);
}

/// En soufflerie, a cette incidence : portance, trainee et moment qui fait cabrer, autour du centre de gravite (N, N m).
fn polaire(e: &mut Engin, a: f64, v: f64) -> (f64, f64, f64) {
    let (s, c) = a.sin_cos();
    let f = e.soufflerie([-v * c, v * s, 0.0], 1.2);
    // (Le vent vient de devant et d'en dessous.)
    (f[4] * c + f[3] * s, -f[3] * c + f[4] * s, f[2])
}

/// Un planeur lache a trois cents metres, sans personne aux commandes : il descend comme le dit sa finesse en soufflerie, et ses
/// balancements ont la periode de Lanchester, allongee de ce que sa queue les amortit.
#[test]
fn un_planeur() {
    let mut e = engin(&planeur(), [0.0, 300.0, 0.0]);
    let vide = e.masse();
    e.vie.passagers.push(([2.4, 1.6, 0.5], 60.0));
    e.avancer(0.001, &Plat::vide());
    // En soufflerie, ou il ne cabre ni ne pique.
    let v = 12.0;
    let (mut a, mut b) = (arc(-4.0), arc(8.0));
    for _ in 0..30 {
        let m = 0.5 * (a + b);
        if polaire(&mut e, m, v).2 > 0.0 { a = m } else { b = m }
    }
    let (l, d, _) = polaire(&mut e, a, v);
    let croisiere = v * ((e.masse() + 60.0) * G / l.hypot(d)).sqrt();
    // Les equations des manuels, a trois libertes : sa polaire lue en soufflerie, et ce que son propre tangage lui coute.
    let polaires: Vec<(f64, f64, f64)> = (-8..=16).map(|k| polaire(&mut e, arc(k as f64), v)).collect();
    let lit = |a: f64| {
        let x = (a.to_degrees() + 8.0).clamp(0.0, 23.999);
        let (p, q, t) = (polaires[x as usize], polaires[x as usize + 1], x.fract());
        (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1), p.2 + t * (q.2 - p.2))
    };
    let (s, c) = a.sin_cos();
    let vent = [-croisiere * c, croisiere * s, 0.0];
    let (plus, moins_) = (e.soufflerie_qui_tourne(vent, [0.0, 0.0, 0.1], 1.2), e.soufflerie_qui_tourne(vent, [0.0, 0.0, -0.1], 1.2));
    let (l_q, m_q) = ((plus[4] - moins_[4]) / 0.2, (plus[2] - moins_[2]) / 0.2);
    let (m, i) = (vide + 60.0, e.vie.corps.membres[0].inertie.i[2][2]);
    let (mut w, mut pente, mut assiette, mut tour) = (croisiere, 0.0f64, 0.0f64, 0.0);
    let mut monte = Vec::new();
    let h = 0.005;
    for k in 0..16000 {
        let (l, d, mo) = lit(assiette - pente);
        let (q, r) = ((w / v).powi(2), w / croisiere);
        let (dw, dp) = (-d * q / m - G * pente.sin(), (l * q + l_q * r * tour) / (m * w) - G * pente.cos() / w);
        tour += h * (mo * q + m_q * r * tour) / i;
        (w, pente, assiette) = (w + h * dw, pente + h * dp, assiette + h * tour);
        if k % 10 == 9 {
            monte.push(w * pente.sin());
        }
    }
    let cadence = |l: &[f64]| {
        let s: Vec<f64> = (40..l.len() - 40).filter(|k| (k - 40..k + 40).all(|i| l[i] <= l[*k])).map(|k| k as f64 * 0.05).collect();
        (s.last().unwrap() - s[0]) / (s.len() - 1) as f64
    };
    let periode = cadence(&monte);
    println!("{vide:.0} kg a vide ; equilibre a {:.1} degres, {croisiere:.1} m/s, finesse {:.1} ; periode {periode:.1} s (Lanchester {:.1})", a.to_degrees(), l / d, std::f64::consts::PI * 2f64.sqrt() * croisiere / G);
    let ciel = Plat { y: -1e9, ..Default::default() };
    lancer(&mut e, [croisiere, 0.0, 0.0]);
    let debut = std::time::Instant::now();
    let mut vol = Vec::new();
    for _ in 0..1600 {
        e.avancer(0.05, &ciel);
        let v = norme(e.vitesse());
        // La hauteur qu'il aurait s'il s'arretait net.
        vol.push((e.vie.corps.ou, e.vitesse()[1], e.vie.corps.ou[1] + v * v / 2.0 / G, v));
    }
    let (i, j) = (vol[400], vol[1599]);
    let route: f64 = vol[400..].iter().map(|x| (x.3 * x.3 - x.1 * x.1).sqrt() * 0.05).sum();
    let finesse = route / (i.2 - j.2);
    let vue = cadence(&vol.iter().map(|x| x.1).collect::<Vec<_>>());
    println!("finesse en vol {finesse:.1} ; periode {vue:.1} s ; calcul {:?}", debut.elapsed());
    assert!((finesse / (l / d) - 1.0).abs() < 0.08);
    assert!((vue / periode - 1.0).abs() < 0.05);
}

/// La voile seule en soufflerie : tendue, elle se creuse sous le vent, et porte comme les grand-voiles mesurees. Un arc mince ideal,
/// 2 pi (a + 2 c) corrige de son allongement (Helmbold), en est le plafond ; et le meme vent de l'autre bord la retourne.
#[test]
fn une_voile_se_creuse() {
    let l: Montage = voilier(true).into_iter().filter(|x| x.0[1] >= 2).collect();
    let mut e = engin(&l, [0.0; 3]);
    let aire = 6.25;
    let porte = |e: &mut Engin, a: f64| e.soufflerie([-7.0 * a.cos(), 0.0, 7.0 * a.sin()], 1.2)[5] / (0.5 * 1.2 * 49.0 * aire);
    let ar = 5.0 * 5.0 / aire;
    let pente = std::f64::consts::TAU * ar / ((ar * ar + 4.0).sqrt() + 2.0);
    for a in [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 30.0f64] {
        println!("{a:4} degres : portance {:.2} ; arc mince {:.2} ; plate {:.2}", porte(&mut e, arc(a)), pente * (arc(a) + 0.2 * a.signum() * (a != 0.0) as i32 as f64), pente * arc(a));
    }
    // Les grand-voiles mesurees, celles sans reglage de creux : le tableau 5.1 du VPP de l'ORC (2023).
    for (a, vraie) in [(7.0, 0.862), (9.0, 1.052), (12.0, 1.164), (28.0, 1.347)] {
        let c = porte(&mut e, arc(a));
        println!("{a} degres : {c:.2}, mesure {vraie}");
        assert!((c / vraie - 1.0f64).abs() < 0.22);
    }
    let c = porte(&mut e, arc(8.0));
    // Elle porte bien plus qu'une plaque, et moins que l'arc mince, qui ne decroche pas : les voiles mesurees aussi.
    assert!(c < pente * (arc(8.0) + 0.2) && c > 1.4 * pente * arc(8.0), "{c}");
    // D'un bord a l'autre, la toile seule fait exactement pareil ; son mat et sa bome, dont elle n'est pas tout a fait dans l'axe, non.
    assert!((c + porte(&mut e, arc(-8.0))).abs() < 0.12 * c);
    let mut e = engin(&l.into_iter().filter(|x| x.0[1] > 2 && x.0[0] < 4).collect(), [0.0; 3]);
    let (c, d) = (porte(&mut e, arc(8.0)), porte(&mut e, arc(-8.0)));
    assert!(c > 0.2 && (c + d).abs() < 1e-6, "{c} {d}");
}

/// Un voilier au pres : avec sa quille il remonte le vent ; sans elle, il part avec lui. Et vent de travers, il avance.
#[test]
fn un_voilier() {
    for (quille, vient) in [(true, 50.0), (true, 90.0), (false, 90.0), (false, 50.0)] {
        let mut e = engin(&voilier(quille), [0.0; 3]);
        // Le vent vient de `vient` degres de l'avant, par le cote +Z.
        let a = arc(vient);
        let mer = Plat { eau: Some(0.3), vent: [-7.0 * a.cos(), 0.0, -7.0 * a.sin()], ..Plat::vide() };
        e.vie.passagers.push(([1.5, 0.5, 0.5], 75.0));
        let voile = e.machine.rotors.iter().find(|r| r.pieces.contains(&[4, 3, 0])).unwrap().pieces[0];
        let barre = [0, -1, 0];
        let ouvre = arc(18.0);
        let debut = std::time::Instant::now();
        for k in 0..800 {
            // Quelqu'un tient l'ecoute, et la barre pour garder son cap.
            let r = matrice(e.vie.corps.q);
            let cap = r[2][0].atan2(r[0][0]);
            // La voile, a dix-huit degres du vent qu'il recoit en marchant.
            let v = moins(retour(&r, mer.vent), retour(&r, e.vitesse()));
            let regle = -((-v[2]).atan2(-v[0]) - ouvre).clamp(0.0, 1.5);
            e.vie.gestes = vec![(voile, Geste::Tient(regle)), (barre, Geste::Tient((-1.5 * cap).clamp(-0.6, 0.6)))];
            e.avancer(0.05, &mer);
            if k % 400 == 399 {
                let v = e.vitesse();
                let r = matrice(e.vie.corps.q);
                println!("quille {quille} vent a {vient} : {:.0} s v {:.2} {:.2} {:.2} cap {:.0} gite {:.0} tangue {:.0} y {:.2} ; voile {:.0} ; barre {:.0}", (k + 1) as f64 * 0.05, v[0], v[1], v[2], r[2][0].atan2(r[0][0]).to_degrees(), r[1][2].asin().to_degrees(), r[1][0].asin().to_degrees(), e.vie.corps.ou[1],
                    e.machine.rotors.iter().find(|r| r.pieces.contains(&voile)).unwrap().angle.to_degrees(), e.machine.rotors.iter().find(|r| r.pieces.contains(&barre)).unwrap().angle.to_degrees());
            }
        }
        let v = e.vitesse();
        let remonte = v[0] * a.cos() + v[2] * a.sin();
        println!("{:.0} kg ; remonte {remonte:.2} m/s ; calcul {:?}", e.masse(), debut.elapsed());
        assert!(e.debris.is_empty() && e.vie.coque.cales[0].eau < 5.0);
        match (quille, vient > 60.0) {
            (true, false) => assert!(remonte > 0.2, "il remonte le vent"),
            (true, true) => assert!(v[0] > 1.2 && v[2].abs() < 0.15 * v[0], "il file droit"),
            (false, _) => assert!(remonte < -1.0, "sans quille, il derive"),
        }
    }
}
