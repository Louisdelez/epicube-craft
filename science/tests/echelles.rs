//! Les memes pieces a d'autres echelles : ce que disent les lois de similitude, du decimetre au micron.
use science::analyse::*;
use science::engin::*;
use science::exemples::*;
use science::geometrie::*;
use science::machine::*;
use science::plan::*;
use science::unites::G;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::Arc;

fn pres(x: f64, vrai: f64, a: f64) {
    assert!((x / vrai - 1.0).abs() < a, "{x} au lieu de {vrai}");
}
fn an(p: &Plan) -> Arc<Analyse> {
    Arc::new(Analyse::de(p).unwrap_or_else(|e| panic!("{} : {e}", p.nom)))
}
fn dans(x: usize, a: usize, b: usize) -> bool {
    (a..b).contains(&x)
}
fn vers(paires: &[(usize, usize)]) -> u8 {
    (0..24).find(|t| paires.iter().all(|(a, b)| tourne_i(&tour(*t), FACES[*a]) == FACES[*b])).unwrap()
}
/// Un seizieme de metre, divise par tant.
fn pas(k: u32) -> u32 {
    PAS / k
}
struct Murs(Vec<P3>);
impl Dehors for Murs {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, p: P3) -> bool {
        self.0.contains(&p)
    }
}

#[test]
fn les_lois_de_similitude() {
    let barre = |m: &str| {
        let mut p = Plan::nouveau("barre");
        p.remplir(massif(m), |q| dans(q[1], 4, 6) && dans(q[2], 4, 7));
        p
    };
    let bob = bobine_fixe(1000);
    let grand = (an(&barre("fer")), an(&bob));
    for k in [10u32, 100, 1000, 62_500] {
        let s = 1.0 / k as f64;
        let p = barre("fer").reduit(pas(k));
        let o = p.ecrire();
        assert_eq!(Plan::lire(&o).unwrap(), p);
        assert_ne!(p.cle(), barre("fer").cle());
        let a = an(&p);
        // Une resistance grandit comme l'inverse de la taille, une masse fond comme son cube, une inertie comme sa cinquieme puissance.
        pres(a.morceaux[0].y[1] / grand.0.morceaux[0].y[1], s, 1e-6);
        pres(a.masse / grand.0.masse, s.powi(3), 1e-6);
        pres(a.inertie[1] / grand.0.inertie[1], s.powi(5), 1e-6);
        assert_eq!(cube(), H, "l'echelle est revenue");
        if k == 10 {
            // Le meme bobinage, un fil dix fois plus fin : autant de tours, une inductance dix fois moindre.
            let b = an(&bob.reduit(pas(k)));
            pres(b.bobines[0].tours, grand.1.bobines[0].tours, 0.02);
            pres(b.bobines[0].inductance / grand.1.bobines[0].inductance, s, 0.03);
        }
    }
    let mut o = barre("fer").reduit(pas(10)).ecrire();
    o[1..5].copy_from_slice(&3u32.to_le_bytes());
    assert!(Plan::lire(&o).is_none(), "trois nanometres : plus fin que tout");
}

/// Un tube en U de quarante centimetres : son eau balance racine de dix fois plus vite que dans celui de quatre metres.
#[test]
fn un_petit_tube_en_u() {
    for k in [1u32, 2, 5, 10, 100] {
        tube_en_u(k);
    }
}
fn tube_en_u(k: u32) {
    let s = 1.0 / k as f64;
    let coude = |x: usize| {
        let mut p = Plan::nouveau("coude");
        p.remplir(massif("acier"), |q| dans(q[2], 5, 11) && dans(q[0], 5, 11) && q[1] > 4 || dans(q[1], 5, 11) && dans(q[2], 5, 11) && (if x == 0 { q[0] > 4 } else { q[0] < 11 }));
        let creux = |q: [usize; 3]| dans(q[2], 6, 10) && (dans(q[0], 6, 10) && q[1] > 5 || dans(q[1], 6, 10) && (if x == 0 { q[0] > 5 } else { q[0] < 10 }));
        p.vider(creux);
        p.remplir(massif("eau"), creux);
        p.reduit(pas(k))
    };
    let tuyau = |eau: usize| {
        let mut p = Plan::nouveau("tuyau");
        p.remplir(massif("acier"), |q| dans(q[2], 5, 11) && dans(q[0], 5, 11));
        p.vider(|q| dans(q[2], 6, 10) && dans(q[0], 6, 10));
        p.remplir(massif("eau"), |q| dans(q[2], 6, 10) && dans(q[0], 6, 10) && q[1] < eau);
        p.reduit(pas(k))
    };
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&coude(0)), 0);
    m.poser([1, 0, 0], an(&coude(1)), 0);
    for y in 1..5 {
        m.poser([0, y, 0], an(&tuyau(if y < 3 { 16 } else if y == 3 { 8 } else { 0 })), 0);
        m.poser([1, y, 0], an(&tuyau(if y < 2 { 16 } else if y == 2 { 8 } else { 0 })), 0);
    }
    let branche = |m: &Machine, x: i32| (0..5).flat_map(|y| m.fluides.volumes_de([x, y, 0])).filter(|v| v.vif).map(|v| v.eau).sum::<f64>();
    let (mut avant, mut passages, mut t) = (1.0f64, Vec::<f64>::new(), 0.0f64);
    m.avancer(1e-6, &Calme);
    let eau0 = m.fluides.total().0;
    pres(eau0, 1000.0 * 6.0 * s.powi(3) / 16.0, 0.03);
    let dt = 0.06 * s.sqrt();
    for _ in 0..100 {
        m.avancer(dt, &Calme);
        t += dt;
        let d = branche(&m, 0) - branche(&m, 1);
        if passages.is_empty() && (t / dt).round() as i32 % 20 == 1 {
            println!("{t:.2} s : {d:.4} kg");
        }
        if d * avant < 0.0 {
            passages.push(t - dt * d.abs() / (d - avant).abs());
        }
        avant = d;
    }
    println!("1/{k} : passages {passages:.3?}, attendu {:.3} s", PI * (6.0 * s / (2.0 * G)).sqrt());
    assert!(passages.len() >= 3);
    pres((passages[2] - passages[0]) / 2.0, PI * (6.0 * s / (2.0 * G)).sqrt(), 0.12);
    pres(m.fluides.total().0 - m.fluides.bilan.eau, eau0, 1e-6);
}

/// Le moteur a courant continu, dix fois plus petit : un gros moteur de jouet, sous douze volts.
fn petit_moteur(k: u32) -> (Machine, Murs) {
    let q = |p: Plan| an(&p.reduit(pas(k)));
    let mut m = Machine::default();
    m.poser([0, 1, 0], q(induit()), 0);
    m.poser([0, 1, 1], q(collecteur()), 0);
    m.poser([1, 1, 0], q(bloc_aimant()), 0);
    m.poser([-1, 1, 0], q(bloc_aimant()), 0);
    m.poser([0, 2, 1], q(balai()), 0);
    m.poser([0, 0, 1], q(balai()), vers(&[(3, 2)]));
    let (coude, droit) = (q(cable("c", &[0, 4])), q(cable("d", &[0, 1])));
    // Une source de douze volts.
    m.blocs.insert([1, -1, 1], Bloc::neuf(Role::Source { plus: 0, tension: 12.0, resistance: 0.05 }));
    m.poser([0, -1, 1], coude.clone(), vers(&[(0, 0), (4, 2)]));
    m.poser([2, -1, 1], coude.clone(), vers(&[(0, 1), (4, 2)]));
    for y in 0..3 {
        m.poser([2, y, 1], droit.clone(), vers(&[(0, 2)]));
    }
    m.poser([2, 3, 1], coude.clone(), vers(&[(0, 3), (4, 1)]));
    m.poser([1, 3, 1], droit.clone(), 0);
    m.poser([0, 3, 1], coude.clone(), vers(&[(0, 0), (4, 3)]));
    (m, Murs(vec![[0, 1, -1], [0, 1, 2], [3, 1, 0], [-2, 1, 0]]))
}

#[test]
fn un_petit_moteur_tourne() {
    for k in [10u32, 40] {
        let (mut m, dehors) = petit_moteur(k);
        m.avancer(0.0005, &dehors);
        assert_eq!(m.rotors.len(), 1);
        assert_eq!(m.rotors[0].bloque, None);
        m.rotors[0].angle = 0.9;
        let depart = std::time::Instant::now();
        for n in 0..600 {
            m.avancer(0.005, &dehors);
            if n % 100 == 99 {
                let r = &m.rotors[0];
                println!("1/{k}, {:.1} s : {:.0} tr/min, inertie {:.2e}, couple {:.2e} N m, le plus chaud {:.0} K, {} pas", n as f64 * 0.005, r.vitesse * 9.549, r.inertie, r.magnetique, m.pieces.values().map(|p| p.plus_chaud()).fold(0.0, f64::max), m.petits_pas);
            }
        }
        println!("trois secondes en {:.2} s", depart.elapsed().as_secs_f64());
        // Plus petit, plus vif : le meme moteur en grand fait quelques tours par seconde.
        assert!(m.rotors[0].vitesse.abs() > 30.0, "1/{k} : {}", m.rotors[0].vitesse);
    }
}

/// Une machine a vapeur de table : dix centimetres par bloc.
#[test]
fn une_machine_a_vapeur_de_table() {
    let mut m = Machine::default();
    for (p, plan, t) in science::exemples::machine_a_vapeur() {
        m.poser(p, an(&plan.reduit(pas(10))), t);
    }
    let sol = Calme;
    m.avancer(1e-4, &sol);
    m.rotors[0].angle = 0.2;
    let c = m.pieces[&[1, 1, 1]].analyse.morceaux[0].capacite;
    println!("chaudiere : {c:.0} J/K ; volant {:.2e} kg m2", m.rotors[0].inertie);
    let mut lancee = false;
    let depart = std::time::Instant::now();
    for n in 0..4000 {
        let p = m.fluides.volumes_de([1, 1, 1]).iter().max_by(|a, b| a.eau.total_cmp(&b.eau)).unwrap().etat.p;
        if p > 1.6e5 && !lancee {
            lancee = true;
            m.rotors[0].vitesse = 25.0;
        }
        if p < 3e5 {
            // Trois kilowatts : un bon rechaud a gaz.
            m.pieces.get_mut(&[1, 1, 1]).unwrap().temperature[0] += 3e3 * 0.02 / c;
        }
        m.avancer(0.02, &sol);
        if n % 500 == 499 {
            println!("{:.0} s : {:.2} bar, {:.0} tr/min ; {:?}", n as f64 * 0.02, p / 1e5, m.rotors[0].vitesse * 9.549, m.evenements);
        }
    }
    println!("quatre-vingts secondes en {:.2} s ; pire {:.1e}", depart.elapsed().as_secs_f64(), m.fluides.pire);
    // Lancee a la main, ou partie toute seule avant : au ras du point mort, les derniers chiffres du calcul en decident, et ils
    // changent d'un systeme a l'autre.
    assert!(m.rotors[0].vitesse.abs() > 5.0, "elle tourne encore : {}, lancee a la main : {lancee}", m.rotors[0].vitesse);
}

/// Un transistor a grille de silicium de quelques microns, dessine case par case.
#[test]
fn un_transistor_de_microns() {
    let grand = science::exemples::tous();
    for p in grand.iter().filter(|p| !p.corps.iter().any(|c| c.forme == Forme::Grave)) {
        // Toute piece se lit a toute echelle, sans panique.
        for k in [7u32, 1000, 100_000] {
            let _ = Analyse::de(&p.reduit(pas(k)));
        }
    }
}

struct Table;
impl Monde for Table {
    fn air(&self, _: V3) -> Milieu {
        Milieu::default()
    }
    fn boites(&self, min: V3, max: V3, l: &mut Vec<Boite>) {
        if min[1] < 0.0 && max[1] > -1.0 {
            for x in -3..3 {
                for z in -3..3 {
                    l.push(Boite { min: [x as f64, -1.0, z as f64], max: [x as f64 + 1.0, 0.0, z as f64 + 1.0], sol: Sol::Bois, mouille: false });
                }
            }
        }
    }
}

/// Une charrette de quarante centimetres se pose sur une table, y reste, et roule quand on la pousse.
#[test]
fn une_charrette_de_poupee() {
    let mut m = Machine::default();
    let mut vus: BTreeMap<u64, Arc<Analyse>> = BTreeMap::new();
    for (p, plan, t) in charrette(4, roue()) {
        let plan = plan.reduit(pas(10));
        m.poser(p, vus.entry(plan.cle()).or_insert_with(|| an(&plan)).clone(), t);
    }
    let mut e = Engin::neuf(m, BTreeMap::new(), None, [0.0, 0.002, 0.0], [1.0, 0.0, 0.0, 0.0]);
    println!("{:.3} kg, {} rotors, {} roues ; {:?}", e.masse(), e.machine.rotors.len(), e.vie.roues.len(), e.vie.roues.first());
    assert_eq!(e.vie.roues.len(), 4);
    assert!((0.05..5.0).contains(&e.masse()));
    for _ in 0..60 {
        e.avancer(0.05, &Table);
    }
    let y = e.vie.corps.ou[1];
    println!("a {:.4} m du sol, {:.1e} m/s", y, science::geometrie::norme(e.vitesse()));
    assert!((0.0..0.2).contains(&y) && norme(e.vitesse()) < 0.01, "elle tient sur la table");
    let x = e.vie.corps.ou[0];
    e.vie.corps.v[3] = 0.5;
    for k in 0..4 {
        let r = e.vie.roues[k].rayon;
        let m = e.vie.roues[k].membre - 1;
        e.vie.corps.vitesses[m] = -0.5 / r;
    }
    for _ in 0..40 {
        e.avancer(0.05, &Table);
    }
    println!("elle a roule de {:.3} m, elle va a {:.3} m/s", e.vie.corps.ou[0] - x, norme(e.vitesse()));
    assert!((e.vie.corps.ou[0] - x).abs() > 0.2);
}
