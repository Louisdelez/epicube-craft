//! Le noyau contre de vraies valeurs : des formules connues et des objets reels.
use science::analyse::*;
use science::exemples::*;
use science::geometrie::*;
use science::machine::*;
use science::matieres::*;
use science::plan::*;
use std::sync::Arc;

fn pres(x: f64, vrai: f64, a: f64) {
    assert!((x / vrai - 1.0).abs() < a, "{x} au lieu de {vrai}");
}
fn an(p: &Plan) -> Arc<Analyse> {
    Arc::new(Analyse::de(p).unwrap_or_else(|e| panic!("{} : {e}", p.nom)))
}
/// L'orientation qui envoie ces faces de la piece vers ces faces du monde.
fn vers(paires: &[(usize, usize)]) -> u8 {
    (0..24).find(|t| paires.iter().all(|(a, b)| tourne_i(&tour(*t), FACES[*a]) == FACES[*b])).unwrap()
}
/// Une rangee de piles en serie le long de X, puis un fil qui revient a la premiere par z = 1, avec `charge` au milieu.
fn serie(m: &mut Machine, piles: i32, charge: &Plan) {
    let (pile, droit, coude) = (an(&pile_volta()), an(&cable("d", &[0, 1])), an(&cable("c", &[0, 4])));
    for x in 0..piles {
        m.poser([x, 0, 0], pile.clone(), 0);
    }
    // Coudes aux deux bouts : ils relient +Z et la pile.
    m.poser([-1, 0, 0], coude.clone(), 0);
    m.poser([piles, 0, 0], coude.clone(), vers(&[(0, 4), (4, 1)]));
    m.poser([-1, 0, 1], coude.clone(), vers(&[(0, 5), (4, 0)]));
    m.poser([piles, 0, 1], coude, vers(&[(0, 1), (4, 5)]));
    for x in 0..piles {
        m.poser([x, 0, 1], droit.clone(), 0);
    }
    m.poser([0, 0, 1], an(charge), 0);
}

#[test]
fn la_resistance_d_une_barre_et_d_un_coude() {
    let mut p = Plan::nouveau("barre");
    p.remplir(massif("cuivre"), |q| q[1] < 2 && q[2] < 3);
    let a = an(&p);
    let m = &a.morceaux[0];
    let g = -m.y[1];
    // R = rho L / S. Les prises des cotes ne prennent pas de courant.
    let k = a.prises.iter().position(|p| p.ou == Ou::Face(0)).unwrap();
    let l = a.prises.iter().position(|p| p.ou == Ou::Face(1)).unwrap();
    assert!(g > 0.0 && k != l);
    let mut p = Plan::nouveau("barre au milieu");
    p.remplir(massif("fer"), |q| dans(q[1], 4, 6) && dans(q[2], 4, 7));
    let a = an(&p);
    pres(1.0 / -a.morceaux[0].y[1], 9.71e-8 / (6.0 * H * H), 1e-6);
    pres(a.masse, 7874.0 * 6.0 * H * H, 1e-9);
    // Un disque plein : I = m r2 / 2.
    let mut p = Plan::nouveau("disque");
    p.remplir(massif("acier"), |q| (q[0] as f64 - 7.5).hypot(q[1] as f64 - 7.5) < 8.0);
    let a = an(&p);
    // Ses cases dessinent un disque un peu plus grand : son rayon se lit de son aire.
    let r2 = a.masse / 7850.0 / std::f64::consts::PI;
    pres(a.inertie[2], a.masse * r2 / 2.0, 0.01);
}
fn dans(x: usize, a: usize, b: usize) -> bool {
    (a..b).contains(&x)
}

#[test]
fn les_piles_ont_leur_vraie_tension() {
    for (gauche, bain, droite, volts) in [("zinc", "acide", "cuivre", 0.762), ("zinc", "sulfate_cuivre", "cuivre", 1.104), ("fer", "eau_salee", "cuivre", 0.447), ("cuivre", "acide", "cuivre", 0.0), ("magnesium", "eau_salee", "graphite", 2.372)] {
        let mut p = pile_volta();
        for (vieux, neuf) in [("zinc", gauche), ("acide", bain), ("cuivre", droite)] {
            for c in p.corps.iter_mut().filter(|c| c.m().mot == vieux) {
                c.matiere = science::matieres::rang(neuf).unwrap();
            }
        }
        let mut m = Machine::default();
        m.poser([0, 0, 0], an(&p), 0);
        m.avancer(0.05, &Calme);
        let a = m.pieces[&[0, 0, 0]].analyse.clone();
        let v = m.tensions([0, 0, 0]);
        let k = |f: usize| v[a.prise(a.sur_face(f, 136).unwrap(), Some(f)).unwrap()];
        assert!((k(0) - k(1) - volts).abs() < 0.01, "{gauche}/{droite} : {} V au lieu de {volts}", k(0) - k(1));
    }
}

/// Seize piles de Volta font douze volts ; le rechaud y prend U2/R et chauffe.
#[test]
fn la_loi_d_ohm_et_l_effet_joule() {
    let mut m = Machine::default();
    serie(&mut m, 16, &rechaud());
    m.avancer(0.05, &Calme);
    let p = &m.pieces[&[0, 0, 1]];
    let k = p.analyse.morceaux.iter().position(|m| m.corps.m().mot == "nichrome").unwrap();
    let r = 1.10e-6 * 12.0 * H / (std::f64::consts::FRAC_PI_4 * 1e-6);
    let interne = 16.0 * 0.021;
    pres(p.courant[k], 16.0 * 0.762 / (r + interne), 0.05);
    pres(p.puissance[k], p.courant[k].powi(2) * r, 0.02);
    for _ in 0..200 {
        m.avancer(0.05, &Calme);
    }
    let t = m.pieces[&[0, 0, 1]].temperature[k];
    println!("le fil du rechaud : {:.0} K, {:.0} W", t, m.pieces[&[0, 0, 1]].puissance[k]);
    assert!((500.0..1500.0).contains(&t), "{t}");
}

/// Une source ideale : une pile dont on force la tension, pour les essais au secteur.
fn secteur(v: f64) -> (Machine, usize) {
    let n = (v / 0.7618).round() as i32;
    let mut m = Machine::default();
    serie(&mut m, n, &ampoule("a", 8, 45));
    (m, n as usize)
}

/// Une vraie ampoule de 60 W a 120 V : un fil de 45 micrometres long de 53 cm, vers 2 800 K, 14 lumens par watt.
#[test]
fn l_ampoule_a_incandescence() {
    let (mut m, _) = secteur(120.0);
    let t0 = std::time::Instant::now();
    m.avancer(0.05, &Calme);
    println!("allumage : {} petits pas, {:?}", m.petits_pas, t0.elapsed());
    for _ in 0..60 {
        m.avancer(0.05, &Calme);
    }
    println!("allumee : {} petits pas ; {:?}", m.petits_pas, m.evenements);
    let p = &m.pieces[&[0, 0, 1]];
    let k = p.analyse.morceaux.iter().position(|m| m.corps.m().mot == "tungstene").unwrap();
    let (t, w, l) = (p.temperature[k], p.puissance[k], p.lumens());
    println!("{t:.0} K, {w:.1} W, {l:.0} lumens, {:.1} lm/W", l / w);
    assert!(!p.casse[k]);
    assert!((2500.0..2900.0).contains(&t) && (50.0..70.0).contains(&w) && (8.0..17.0).contains(&(l / w)));
    // A l'air, le filament brule.
    let mut q = ampoule("ouverte", 8, 45);
    q.vider(|c| c[1] > 9);
    let (mut m, _) = secteur(120.0);
    m.poser([0, 0, 1], an(&q), 0);
    for _ in 0..400 {
        m.avancer(0.05, &Calme);
    }
    assert!(m.evenements.iter().any(|e| matches!(e, Evenement::Brule { matiere, .. } if matiere_mot(*matiere) == "tungstene")), "{:?}", m.evenements);
}
fn matiere_mot(m: u8) -> &'static str {
    matiere(m).mot
}

/// L'inductance d'une bobine a air, contre la formule de Wheeler ; le champ d'un solenoide, contre mu0 n I.
#[test]
fn l_inductance_d_une_bobine() {
    let mut p = Plan::nouveau("bobine a air");
    let r = |q: [usize; 3]| (q[1] as f64 - 7.5).hypot(q[2] as f64 - 7.5);
    p.remplir(bobinage("cuivre", 2000, 0), |q| dans(q[0], 1, 15) && r(q) < 7.0 && r(q) > 5.0);
    p.remplir(massif("argent"), |q| q[0] == 6 && dans(q[1], 7, 9) && (q[2] == 0 || q[2] == 15));
    let a = an(&p);
    let b = &a.bobines[0];
    let (rm, l, e) = (6.0 * H, 14.0 * H, 2.0 * H);
    let wheeler = 31.6e-6 * b.tours * b.tours * rm * rm / (6.0 * rm + 9.0 * l + 10.0 * e);
    println!("{:.0} tours, {:.0} m de fil, {:.3} H (Wheeler {:.3} H)", b.tours, b.longueur, b.inductance, wheeler);
    pres(b.inductance, wheeler, 0.12);
    // Solenoide fini : B = mu0 n I / racine(1 + (D/L)2).
    pres(b.champ, 1.2566e-6 * b.tours / l / (1.0 + (2.0 * rm / l).powi(2)).sqrt(), 0.08);
    pres(demagnetisant(1.0001), 1.0 / 3.0, 0.01);
    pres(demagnetisant(10.0), 0.0203, 0.02);
}

struct Souffle(V3, Vec<P3>);
impl Dehors for Souffle {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu { vitesse: self.0, ..Default::default() }
    }
    fn solide(&self, p: P3) -> bool {
        self.1.contains(&p)
    }
}

/// Une helice tourne au vent, dans le sens de ses pales, sans jamais prendre plus que Betz ; sans vent, elle s'arrete.
#[test]
fn l_helice_au_vent() {
    let mut m = Machine::default();
    m.poser([0, 0, 0], an(&helice()), 0);
    let dehors = Souffle([0.0, 0.0, -10.0], vec![[0, 0, -1]]);
    m.avancer(0.05, &dehors);
    assert_eq!(m.rotors.len(), 1);
    assert_eq!(m.rotors[0].bloque, None);
    let mut max: f64 = 0.0;
    for _ in 0..1200 {
        m.avancer(0.05, &dehors);
        let r = &m.rotors[0];
        max = max.max(r.souffle * r.vitesse);
    }
    let v = m.rotors[0].vitesse;
    let tete = v.abs() * m.rotors[0].rayon / 10.0;
    println!("{:.0} tr/min, bout de pale {tete:.1} fois le vent, {max:.0} W au plus", v * 9.549);
    assert!((0.5..6.0).contains(&tete), "{tete}");
    assert!(max <= 0.593 * 0.5 * 1.2 * 3.1416 * 0.25 * 1000.0 * 1.01);
    let contre = Souffle([0.0, 0.0, 10.0], vec![[0, 0, -1]]);
    for _ in 0..3000 {
        m.avancer(0.05, &contre);
    }
    assert!(m.rotors[0].vitesse * v < 0.0, "le vent s'est retourne, elle aussi");
    // Un mur a cote l'arrete.
    let mur = Souffle([0.0, 0.0, 10.0], vec![[0, 0, -1], [1, 0, 0]]);
    m.secouer();
    m.avancer(0.05, &mur);
    assert_eq!(m.rotors[0].bloque, None, "un disque de moins d'un bloc passe a cote d'un mur");
}

/// Le moteur a courant continu, piece par piece. `Machine`, et l'induit en [0, 1, 0].
fn moteur(piles: i32) -> (Machine, Souffle) {
    let mut m = Machine::default();
    m.poser([0, 1, 0], an(&induit()), 0);
    m.poser([0, 1, 1], an(&collecteur()), 0);
    m.poser([1, 1, 0], an(&bloc_aimant()), 0);
    m.poser([-1, 1, 0], an(&bloc_aimant()), 0);
    m.poser([0, 2, 1], an(&balai()), 0);
    m.poser([0, 0, 1], an(&balai()), vers(&[(3, 2)]));
    // Les piles au-dessous, et des fils jusqu'aux balais.
    let pile = an(&pile_volta());
    let (coude, droit) = (an(&cable("c", &[0, 4])), an(&cable("d", &[0, 1])));
    for x in 1..piles + 1 {
        m.poser([x, -1, 1], pile.clone(), 0);
    }
    // Le moins monte tout droit au balai du bas ; le plus fait le tour par le haut.
    m.poser([0, -1, 1], coude.clone(), vers(&[(0, 0), (4, 2)]));
    m.poser([piles + 1, -1, 1], coude.clone(), vers(&[(0, 1), (4, 2)]));
    for y in 0..3 {
        m.poser([piles + 1, y, 1], droit.clone(), vers(&[(0, 2)]));
    }
    m.poser([piles + 1, 3, 1], coude.clone(), vers(&[(0, 3), (4, 1)]));
    for x in 1..piles + 1 {
        m.poser([x, 3, 1], droit.clone(), 0);
    }
    m.poser([0, 3, 1], coude.clone(), vers(&[(0, 0), (4, 3)]));
    (m, Souffle([0.0; 3], vec![[0, 1, -1], [0, 1, 2], [2, 1, 0], [-2, 1, 0]]))
}

#[test]
fn le_moteur_tourne_et_rend_ce_qu_il_prend() {
    // Sans piles : on le lance a la main, il fait naitre une tension entre ses balais.
    let (mut m, dehors) = moteur(0);
    m.pieces.retain(|p, _| (0..3).contains(&p[1]) && p[0].abs() < 2 && !(p[0] == 1 && p[2] == 1));
    m.avancer(0.01, &dehors);
    println!("rotor : {:?} {:.1} kg m2 ; bobine {:?}", m.rotors[0].bloque, m.rotors[0].inertie, m.pieces[&[0, 1, 0]].analyse.bobines.iter().map(|b| (b.tours, b.inductance, b.noyau)).collect::<Vec<_>>());
    assert_eq!(m.rotors[0].bloque, None);
    m.rotors[0].vitesse = 10.0;
    m.rotors[0].angle = 0.8;
    let mut l = Vec::new();
    for _ in 0..70 {
        m.avancer(0.01, &dehors);
        let (h, b) = (m.tensions([0, 2, 1]), m.tensions([0, 0, 1]));
        l.push(h[0] - b[0]);
    }
    println!("tension aux balais : {:?}", l.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>());
    let moyenne = l.iter().sum::<f64>() / l.len() as f64;
    let max = l.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    assert!(moyenne.abs() > 0.4 * max && max > 1.0 && l.iter().filter(|x| x.abs() < 0.05 * max).count() < 12, "le collecteur redresse : {moyenne} {max}");
}

/// Sur seize piles, il part tout seul ; ce que les piles donnent se retrouve en chaleur, en elan et en frottement.
#[test]
fn l_energie_du_moteur_se_conserve() {
    let (mut m, dehors) = moteur(16);
    m.avancer(0.0005, &dehors);
    assert_eq!(m.rotors.len(), 1);
    assert_eq!(m.rotors[0].bloque, None);
    m.rotors[0].angle = 0.9;
    let (mut donne, mut chaud, mut frotte) = (0.0, 0.0, 0.0);
    let mut t = 0.0;
    let dt = 0.001;
    for k in 0..12000 {
        m.avancer(dt, &dehors);
        t += dt;
        let i = m.pieces[&[1, -1, 1]].courant[m.pieces[&[1, -1, 1]].analyse.morceaux.iter().position(|m| m.corps.m().mot == "zinc").unwrap()];
        donne += 16.0 * 0.762 * i * dt;
        chaud += m.pieces.values().flat_map(|p| &p.puissance).sum::<f64>() * dt;
        let r = &m.rotors[0];
        frotte += 0.02 * r.masse * 9.81 * 0.03 * r.vitesse.abs() * dt;
        if k % 1000 == 999 {
            println!("{t:.0} s : {:.0} tr/min, {i:.1} A, couple {:.1} N m ; donne {donne:.0} J, chaleur {chaud:.0} J, elan {:.0} J, paliers {frotte:.0} J", r.vitesse * 9.549, r.magnetique, 0.5 * r.inertie * r.vitesse.powi(2));
        }
    }
    let r = &m.rotors[0];
    assert!(r.vitesse.abs() > 0.5, "il tourne : {}", r.vitesse);
    let rendu = chaud + frotte + 0.5 * r.inertie * r.vitesse.powi(2);
    assert!((rendu / donne - 1.0).abs() < 0.05, "donne {donne:.0} J, rendu {rendu:.0} J");
}

/// Un court-circuit fait fondre un fil fin, pas un gros cable.
#[test]
fn un_court_circuit() {
    let mut fusible = Plan::nouveau("fusible");
    fusible.remplir(massif("porcelaine"), |q| q[1] < 7);
    fusible.remplir(massif("cuivre"), |q| dans(q[1], 7, 9) && dans(q[2], 7, 9) && (q[0] < 3 || q[0] > 12));
    fusible.remplir(fil("etain", 500), |q| q[1] == 8 && q[2] == 8 && dans(q[0], 3, 13));
    let mut m = Machine::default();
    serie(&mut m, 8, &fusible);
    for _ in 0..100 {
        m.avancer(0.05, &Calme);
    }
    assert!(m.evenements.iter().any(|e| matches!(e, Evenement::Fond { ou: [0, 0, 1], matiere } if matiere_mot(*matiere) == "etain")), "{:?}", m.evenements);
    assert!(m.pieces[&[2, 0, 1]].courant.iter().all(|i| *i < 1e-3), "plus rien ne passe");
    assert!(m.pieces.iter().filter(|p| *p.0 != [0, 0, 1]).all(|p| !p.1.casse.contains(&true)));
}

/// Les blocs du jeu : une batterie, un interrupteur, une lampe, un relais, des fils nus.
#[test]
fn les_blocs_du_jeu_dans_un_vrai_circuit() {
    // Une boucle de fils de 6 x 3 : la batterie au milieu d'un cote (plus vers +X), la lampe en face, l'interrupteur au bout.
    let boucle = |m: &mut Machine, ferme: bool| {
        m.blocs.clear();
        for x in 0..6 {
            for z in 0..3 {
                if x == 0 || x == 5 || z == 0 || z == 2 {
                    m.blocs.insert([x, 0, z], Bloc::neuf(Role::Fil { vers: vec![] }));
                }
            }
        }
        m.blocs.insert([2, 0, 0], Bloc { energie: 1e6, ..Bloc::neuf(Role::Source { plus: 0, tension: 12.0, resistance: 0.05 }) });
        m.blocs.insert([3, 0, 2], Bloc::neuf(Role::Recepteur { resistance: 24.0, lieux: vec![[3, 0, 2]] }));
        m.blocs.insert([5, 0, 1], Bloc::neuf(Role::Contact { ferme }));
        m.secouer();
    };
    let mut m = Machine::default();
    boucle(&mut m, false);
    for _ in 0..3 {
        m.avancer(0.05, &Calme);
    }
    assert!(m.blocs[&[3, 0, 2]].puissance < 1e-6 && m.calme);
    boucle(&mut m, true);
    m.avancer(1.0, &Calme);
    let l = &m.blocs[&[3, 0, 2]];
    pres(l.puissance, 6.0, 0.02);
    pres(m.blocs[&[0, 0, 1]].courant, 0.5, 0.02);
    pres(1e6 - m.blocs[&[2, 0, 0]].energie, 6.0, 0.02);
    // Un seul fil ne suffit pas : il faut un aller et un retour.
    m.blocs.remove(&[0, 0, 1]);
    m.secouer();
    m.avancer(0.05, &Calme);
    assert!(m.blocs[&[3, 0, 2]].puissance < 1e-6);
    // Un court-circuit : la batterie donne 240 A au plus, et le fil fond.
    boucle(&mut m, true);
    m.blocs.insert([3, 0, 2], Bloc::neuf(Role::Fil { vers: vec![] }));
    m.secouer();
    let mut t = 0;
    while !m.evenements.iter().any(|e| matches!(e, Evenement::FilFond { .. })) && t < 2000 {
        m.avancer(0.05, &Calme);
        t += 1;
    }
    println!("court-circuit : {:.0} A, {:.0} K apres {:.0} s", m.blocs[&[0, 0, 0]].courant, m.blocs[&[0, 0, 0]].temperature, t as f64 * 0.05);
    assert!(m.blocs[&[0, 0, 0]].courant > 140.0);
}

#[test]
fn le_relais_ouvre_et_ferme() {
    // La bobine entre -Z et +Z, le contact entre -X et +X : la lampe s'allume quand la bobine a son courant.
    for repos in [false, true] {
        for commande in [false, true] {
            let mut m = Machine::default();
            let mut pose = |p: P3, r: Role| m.blocs.insert(p, Bloc::neuf(r));
            let fil = || Role::Fil { vers: vec![] };
            pose([0, 0, 0], Role::Relais { avant: 0, repos });
            // La commande : une batterie de z = -1 a z = 1, par x = 5.
            for p in [[0, 0, -1], [0, 0, -2], [0, 0, 1], [0, 0, 2], [1, 0, -2], [2, 0, -2], [3, 0, -2], [4, 0, -2], [5, 0, -2], [1, 0, 2], [2, 0, 2], [3, 0, 2], [4, 0, 2], [5, 0, 2], [5, 0, 1], [5, 0, 0]] {
                pose(p, fil());
            }
            pose([5, 0, -1], Role::Source { plus: 4, tension: if commande { 12.0 } else { 0.0 }, resistance: 0.1 });
            // La puissance : une batterie et une lampe en haut, au-dessus de masses de metal.
            for p in [[1, 0, 0], [1, 1, 0], [-1, 0, 0], [-1, 1, 0], [-1, 2, 0], [-1, 3, 0], [1, 3, 0]] {
                pose(p, Role::Masse);
            }
            pose([1, 2, 0], Role::Source { plus: 2, tension: 12.0, resistance: 0.1 });
            pose([0, 3, 0], Role::Recepteur { resistance: 24.0, lieux: vec![[0, 3, 0]] });
            for _ in 0..4 {
                m.avancer(0.05, &Calme);
            }
            assert_eq!(m.blocs[&[0, 3, 0]].puissance > 5.0, commande != repos, "repos {repos}, commande {commande}");
        }
    }
}
