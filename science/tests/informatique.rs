//! L'informatique contre les vraies machines : portes, bascules, memoires, processeurs, langages.
use science::informatique::exemples as ex;
use science::informatique::masque;
use science::informatique::moteur::{Dessin, Ligne, Moteur};
use science::informatique::portes::EnPortes;
use science::informatique::procede::Procede;
use science::informatique::puce::*;
use std::sync::Arc;

const TROIS: Procede = Procede { trait_: 3e-6, verre: false };

fn lire(t: &str) -> Puce {
    masque::lire(t, &[]).unwrap_or_else(|e| panic!("{e}"))
}
fn seule(t: &str) -> Moteur {
    let mut m = Moteur::neuf(vec![Arc::new(Dessin::neuf(lire(t), TROIS))], &[], 7);
    m.alimenter(0, 5.0, 300.0);
    m
}

#[test]
fn un_compteur_compte() {
    let mut m = seule("puce Compteur\nplus @ 1\nmoins @ 2\nsortie q[8]\noscillateur h 1 MHz\néveil r\nregistre n[8] à h\nn <- r ? 0 : n + 1\nq = n");
    m.avancer(1.5e-3, u64::MAX);
    // L'eveil dure une milliseconde ; puis cinq cents battements.
    assert_eq!(m.valeur(0, "n"), Some(500 % 256));
    assert!(m.sur, "un compteur de huit bits passe a 1 MHz en trois microns : {} ps", m.pire);
}

/// Sous le micron : la tension, le retard d'une porte et la place d'un transistor, contre ce que l'on sait des vraies puces. Une puce de
/// 45 nm (2008) vit sous un volt, bat en une quinzaine de picosecondes et porte de trois a sept millions de transistors par mm2 ; une
/// de la generation de treize nanometres de trait (2018) sous 0,75 V, en cinq environ, et en porte de cinquante a cent millions.
#[test]
fn les_traits_les_plus_fins() {
    for (nm, volts, ps, millions) in [(1000.0, 5.0, 300.0, 0.012), (250.0, 2.5, 70.0, 0.1), (40.0, 1.0, 15.0, 5.0), (13.0, 0.75, 5.0, 75.0)] {
        let pr = Procede { trait_: nm * 1e-9, verre: false };
        let d = Dessin::neuf(lire(ex::PROCESSEUR), pr);
        let b = &d.bilan;
        let serre = 1e-12 / (80.0 * pr.trait_ * pr.trait_);
        let porte = pr.porte(volts, 300.0) * 1e12;
        println!("{nm:5} nm : de {:.2} a {:.2} V, porte {porte:.1} ps sous {volts} V, {serre:.3} millions par mm2, processeur de {:.2e} mm2 a {:.1} MHz ; rendement {:.4}", pr.depart(), pr.tient(), b.aire * 1e6, 1e6 / (b.chemin as f64 * porte), science::informatique::procede::rendement(b, &pr, 1e-4).0);
        assert!(pr.depart() < volts && volts <= pr.tient() * 1.001 && pr.tient() < 2.2 * volts);
        assert!((0.3..3.0).contains(&(porte / ps)), "{porte} ps");
        assert!((0.3..3.5).contains(&(serre / millions)) || nm > 100.0);
        assert!(b.aire > 0.0 && science::informatique::procede::rendement(b, &pr, 1e-4).0 > 0.5);
    }
    // Le compteur du plus fin des scanners compte encore juste.
    let mut m = Moteur::neuf(vec![Arc::new(Dessin::neuf(lire("puce Compteur\nplus @ 1\nmoins @ 2\nsortie q[8]\noscillateur h 1 GHz\néveil r\nregistre n[8] à h\nn <- r ? 0 : n + 1\nq = n"), Procede { trait_: 13e-9, verre: false }))], &[], 7);
    m.alimenter(0, 0.8, 300.0);
    m.avancer(1e-3 + 1e-6, u64::MAX);
    println!("un milliard de battements par seconde : pire chemin {} ps, sur : {}", m.pire, m.sur);
    assert!(m.sur && m.valeur(0, "n").is_some());
}

const PUCES: [(&str, &str); 8] = [("horloge", ex::HORLOGE), ("processeur", ex::PROCESSEUR), ("vive", ex::VIVE), ("morte", ex::MORTE), ("durable", ex::DURABLE), ("ecran", ex::ECRAN), ("clavier", ex::CLAVIER), ("ports", ex::PORTS)];

#[test]
fn ce_que_pesent_les_puces() {
    for (nom, t) in PUCES {
        let p = lire(t);
        for l in [10e-6, 3e-6, 1e-6] {
            let pr = Procede { trait_: l, verre: false };
            let d = Dessin::neuf(p.clone(), pr);
            let b = &d.bilan;
            let v = pr.tient().min(12.0);
            println!("{nom:11} {:4.0} um : {:7} transistors, {:5} portes, {:8.2} mm2, chemin {:5.1}, porte {:6.2} ns sous {v:4.1} V, {:6.2} MHz", l * 1e6, b.transistors, b.portes, b.aire * 1e6, b.chemin, pr.porte(v, 300.0) * 1e9, 1e-6 / (b.chemin as f64 * pr.porte(v, 300.0)));
        }
    }
}

/// Un ordinateur : les cartes voulues, toutes leurs broches de meme numero reliees.
fn bus(cartes: Vec<Puce>, pr: Procede, volts: f64) -> Moteur {
    let n = cartes.len();
    let lignes: Vec<Ligne> = (1..=49).map(|b| Ligne { broches: (0..n).map(|c| (c, b)).collect(), dehors: false }).collect();
    let mut m = Moteur::neuf(cartes.into_iter().map(|p| Arc::new(Dessin::neuf(p, pr))).collect(), &lignes, 99);
    for c in 0..n {
        m.alimenter(c, volts, 300.0);
    }
    m
}
const DIX: Procede = Procede { trait_: 1e-5, verre: false };
fn assembler(t: &str) -> Vec<u64> {
    science::informatique::assembleur::traduire(t, ex::jeu()).unwrap_or_else(|e| panic!("{e}")).mots
}
fn ordinateur(programme: &[u64]) -> Moteur {
    let cartes = PUCES.iter().take(7).map(|(_, t)| masque::lire(t, programme).unwrap_or_else(|e| panic!("{e}"))).collect();
    bus(cartes, DIX, 12.0)
}

#[test]
fn le_processeur_calcule() {
    let p = assembler("
        charge pile, 0x3F80
        charge r0, 0          // la somme de 1 à 100
        charge r1, 100
    encore: ajoute r0, r0, r1
        ajoute r1, r1, -1
        si_non r1, encore
        charge r2, 0x2000
        mets r0, [r2 + 5]
        appelle triple
        mets r0, [r2 + 6]
        lis r3, [r2 + 5]
        petit r4, r3, r0      // 5050 < 15150
        mets r4, [r2 + 7]
        charge r4, -3
        petit r5, r4, r3
        dessous r4, r4, r3
        mets r5, [r2 + 8]
        mets r4, [r2 + 9]
        charge r4, 0x1234
        echange r4, r4
        mets r4, [r2 + 10]
        demi r4, r4
        seizieme r4, r4
        mets r4, [r2 + 11]
    fin: saute fin
    triple: ajoute r1, r0, r0
        ajoute r0, r0, r1
        rends");
    let mut m = ordinateur(&p);
    println!("le plus long chemin : {} ns, un battement : {} ns, sur : {}", m.pire / 1000, 1e9 / m.frequence(), m.sur);
    let t = std::time::Instant::now();
    m.avancer(0.1, u64::MAX);
    let (vive, _) = m.memoire(2, 0);
    println!("{:?} en {:?} ; {} pas, {} battements sautes ; pc {:x?}", &vive[5..12], t.elapsed(), m.pas_faits, m.sautes, m.valeur(1, "pc"));
    assert_eq!(vive[5..12], [5050, 15150, 1, 1, 0, 0x3412, 0x3412 >> 1 >> 4]);
    assert!(m.sautes > 40_000, "la boucle finale ne coute rien");
}

#[test]
fn la_vitesse_du_moteur() {
    // Un crible d'Eratosthene sans fin : des calculs, des lectures, des ecritures.
    let p = assembler("
    tout: charge r1, 0x2000
        charge r0, 0
        charge r2, 1000
    efface: mets r0, [r1]
        ajoute r1, r1, 1
        ajoute r2, r2, -1
        si_non r2, efface
        charge r1, 2
    suivant: charge r3, 0x2000
        ajoute r2, r1, r1
    raye: charge r4, 1000
        dessous r4, r2, r4
        si_nul r4, assez
        ajoute r4, r3, r2
        mets r1, [r4]
        ajoute r2, r2, r1
        saute raye
    assez: ajoute r1, r1, 1
        charge r4, 500
        dessous r4, r1, r4
        si_non r4, suivant
        saute tout");
    let mut m = ordinateur(&p);
    m.avancer(0.01, u64::MAX);
    let (t, a) = (std::time::Instant::now(), m.pas_faits);
    for _ in 0..std::env::var("TOURS").map_or(1, |x| x.parse().unwrap()) {
        m.toucher(6, 1);
        m.toucher(6, 0);
        m.avancer(0.2, u64::MAX);
    }
    let s = t.elapsed().as_secs_f64();
    println!("{:.0} ms ; {:.0} pas par battement, {:.1} ns par pas ; {} sautes", s * 1e3, (m.pas_faits - a) as f64 / 5e5, s * 1e9 / (m.pas_faits - a) as f64, m.sautes);
}

fn des(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    s.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// Un programme au hasard, qui passe par toutes les instructions, sauf les sauts vers un registre : ils le perdraient.
fn au_hasard() -> Vec<u64> {
    let mut s = 12345u64;
    (0..8192).map(|_| des(&mut s) & 0xFFFF).map(|x| if x >> 12 == 12 { x ^ 0x8000 } else { x }).collect()
}

#[test]
fn les_portes_font_comme_les_mots() {
    let programme = au_hasard();
    let mut m = ordinateur(&programme);
    m.avancer(0.001_001, u64::MAX);
    let p = m.dessins[1].puce.clone();
    let g = EnPortes::de(&p);
    let mut v = vec![false; g.g.quand.len()];
    v[1] = true;
    let mut vus = [0u32; 16];
    let noms: Vec<(String, Net)> = p.noms.iter().filter(|x| x.0 != "h").cloned().collect();
    for tour in 0..6000 {
        // Ce que les registres et les entrees valent ; puis toutes les portes, une par une.
        for r in &p.registres {
            g.poser(&mut v, r.q, m.valeur(1, &r.nom).unwrap());
        }
        for q in p.ports.iter().filter(|q| q.entree != RIEN) {
            g.poser(&mut v, q.entree, m.valeur(1, &q.nom).unwrap());
        }
        let r = m.memoire(1, 0).0.to_vec();
        g.passer(&mut v, &|_, a| r[a as usize]);
        for (nom, n) in &noms {
            assert_eq!(g.lire(&v, *n), m.valeur(1, nom).unwrap(), "{nom} au battement {tour}");
        }
        vus[(m.valeur(1, "ir").unwrap() >> 12) as usize] += 1;
        let apres: Vec<u64> = p.registres.iter().map(|r| if r.si == RIEN || g.lire(&v, r.si) == 1 { g.lire(&v, r.d) } else { g.lire(&v, r.q) }).collect();
        let ecrit: Vec<(u64, u64)> = p.memoires[0].ecrit.iter().filter(|e| e[2] == RIEN || g.lire(&v, e[2]) == 1).map(|e| (g.lire(&v, e[0]), g.lire(&v, e[1]))).collect();
        m.avancer(2e-6, u64::MAX);
        for (r, x) in p.registres.iter().zip(apres) {
            assert_eq!(m.valeur(1, &r.nom).unwrap(), x, "{} apres le battement {tour}", r.nom);
        }
        for (a, x) in ecrit {
            assert_eq!(m.memoire(1, 0).0[a as usize], x);
        }
    }
    println!("{} portes, {} transistors ; instructions vues : {vus:?}", g.g.l.len(), g.g.transistors());
    assert!(vus.iter().enumerate().all(|(k, n)| *n > 20 || k == 12));
}

#[test]
fn la_version_condensee_ne_change_rien() {
    let programme = au_hasard();
    let (mut a, mut b) = (ordinateur(&programme), ordinateur(&programme));
    b.detaille = true;
    for k in 0..200 {
        a.avancer(1.37e-4, u64::MAX);
        b.avancer(1.37e-4, u64::MAX);
        for (c, d) in a.dessins.iter().enumerate() {
            for (nom, _) in &d.puce.noms {
                assert_eq!(a.valeur(c, nom), b.valeur(c, nom), "{nom} au tour {k}");
            }
            for i in 0..d.puce.memoires.len() {
                assert!(a.memoire(c, i).0 == b.memoire(c, i).0, "memoire {} au tour {k}", d.puce.memoires[i].nom);
            }
        }
    }
    println!("{} pas contre {}", a.pas_faits, b.pas_faits);
}

fn plume(t: &str) -> Vec<u64> {
    let o = science::informatique::programme(&format!("plume\n{t}")).unwrap_or_else(|e| panic!("{e}"));
    o.mots
}
/// Fait tourner un programme jusqu'a ce qu'il s'arrete, et rend les premiers mots de son tableau.
fn fait_tourner(t: &str, n: usize, duree: f64) -> Vec<i16> {
    let p = plume(t);
    let mut m = ordinateur(&p);
    m.avancer(duree, u64::MAX);
    assert!(m.sautes > 0, "il ne s'est pas arrete : pc {:x?}, {:?}", m.valeur(1, "pc"), &m.memoire(2, 0).0[..n]);
    m.memoire(2, 0).0[..n].iter().map(|x| *x as u16 as i16).collect()
}

#[test]
fn plume_calcule() {
    let r = fait_tourner(r#"
const N = 7
var r[40], k, melange = 3 * N
table carres = 0, 1, 4, 9, 16, 25
fonction note(x) { r[k] = x; k += 1 }
fonction fact(n) { si n < 2 { retourne 1 } retourne n * fact(n - 1) }
fonction fib(n) { si n < 2 { retourne n } retourne fib(n - 1) + fib(n - 2) }
fonction longueur(t) { var n = 0
  tant que t[n] != 0 { n += 1 }
  retourne n }
fonction pgcd(a, b) { tant que b != 0 { var c = a % b
    a = b
    b = c }
  retourne a }
fonction cinq(a, b, c, d, e) { retourne a - b * c + d - e }
fonction renverse(de, vers, n) { pour i de 0 à n - 1 { vers[n - 1 - i] = de[i] } }
fonction debut() {
  note(fact(7))
  note(fib(15))
  note(longueur("Bonjour"))
  note(pgcd(1071, 462))
  note(cinq(100, 3, 4, 5, 6))
  note(-17 / 5)
  note(-17 % 5)
  note(1000 >> 3)
  note(melange)
  note(carres[3] + carres[5])
  var s = 0
  pour i de 10 à 1 pas -1 { si i == 5 { continue } si i == 2 { sors } s += i }
  note(s)
  note((3 < 4) + (4 <= 4) * 2 + (5 > 6) * 4 + (5 >= 6) * 8 + (-1 < 1) * 16 + dessous(-1, 1) * 32)
  note(!0 + !5 * 2)
  note((k == 13 && s != 0) || 0)
  s = 3
  note(1 << s)
  note(0x8000 >> (s + 1))
  r[30] = 'a' ; r[31] = 'b' ; r[32] = 'c'
  renverse(r + 30, r + 33, 3)
  note(r[33])
  note(~s & 0xFF)
  note((s + 1) * (s + 2) - (s + 3) * (s * 2 + fact(3)) )
  mem[r + k] = mem[r + k - 1] - 1
}"#, 21, 1.0);
    println!("{r:?}");
    assert_eq!(r, [5040, 610, 7, 21, 87, -3, -2, 125, 21, 34, 10 + 9 + 8 + 7 + 6 + 4 + 3, 1 + 2 + 16, 1, 1, 8, 2048, 'c' as i16, 252, 20 - 72, -53, r[20]]);
}

/// L'ecran, tel qu'on le lirait.
fn lire_ecran(m: &Moteur) -> Vec<String> {
    ex::lire(m.memoire(5, 0).0)
}
struct Bureau {
    m: Moteur,
}
impl Bureau {
    fn neuf() -> Bureau {
        let o = science::informatique::programme(ex::SYSTEME).unwrap_or_else(|e| panic!("{e}"));
        let a = o.noms["t_police"] as usize;
        println!("le systeme : {} mots, dont {} de police", o.mots.len(), o.mots.len() - a);
        let mut m = ordinateur(&o.mots);
        m.avancer(0.8, u64::MAX);
        Bureau { m }
    }
    fn tape(&mut self, t: &str) {
        let noms = self.m.dessins[6].puce.touches[0].noms.clone();
        for c in t.chars() {
            let n = match c {
                '\n' => "Ent".to_string(),
                ' ' => "Esp".to_string(),
                '\u{1b}' => "Esc".to_string(),
                '\u{8}' => "Eff".to_string(),
                c => c.to_string(),
            };
            let k = noms.iter().position(|x| *x == n).unwrap_or_else(|| panic!("pas de touche {c:?}"));
            self.m.toucher(6, 1 << k);
            self.m.avancer(0.03, u64::MAX);
            self.m.toucher(6, 0);
            self.m.avancer(if c == '\n' { 0.25 } else { 0.03 }, u64::MAX);
        }
    }
    fn lit(&self) -> Vec<String> {
        lire_ecran(&self.m)
    }
}

#[test]
fn on_programme_en_basic() {
    let t = std::time::Instant::now();
    let mut b = Bureau::neuf();
    b.tape("AFFICHE 6*7\n10 POUR I = 1 JUSQUE 5\n20 AFFICHE I, I*I\n30 SUIVANT I\n40 AFFICHE \"FINI\"\nLISTE\nLANCE\n");
    b.m.avancer(1.0, u64::MAX);
    let l = b.lit();
    println!("{}\n{:?} pour {:.1} s", l.join("\n"), t.elapsed(), b.m.t as f64 * 1e-12);
    assert!(l.contains(&"42".to_string()) && l.contains(&"5 25".to_string()) && l.contains(&"FINI".to_string()));
}

mod en_pieces {
    use science::analyse::Analyse;
    use science::exemples as ex;
    use science::machine::radio::Quoi;
    use science::machine::{Bloc, Calme, Evenement, Machine, Role};
    use science::plan::Plan;
    use std::sync::Arc;

    /// Un ordinateur pose en cartes, sa pile, son haut-parleur et sa lampe.
    pub fn monter(volts: f64) -> Machine {
        cabler(ex::bureau(), volts)
    }
    fn cabler(b: ex::Cablage, volts: f64) -> Machine {
        let mut m = Machine::default();
        for (p, plan, t) in b.montage() {
            m.poser(p, Arc::new(Analyse::de(&plan).unwrap_or_else(|e| panic!("{} : {e}", plan.nom))), t);
        }
        for (p, plus, _) in b.piles {
            m.blocs.insert(p, Bloc::neuf(Role::Source { plus, tension: volts, resistance: 0.05 }));
        }
        m
    }
    fn passe(m: &mut Machine, dt: f64) {
        for _ in 0..(dt / 0.1).round() as usize {
            m.avancer(0.1, &Calme);
            m.attendre_les_puces();
        }
    }
    fn tape(m: &mut Machine, t: &str) {
        let noms = m.puces().find_map(|p| p.dessin.puce.touches.first().map(|t| t.noms.clone())).unwrap();
        for c in t.chars() {
            let n = match c { '\n' => "Ent".into(), ' ' => "Esp".into(), c => c.to_string() };
            assert!(m.toucher([0, 0, 6], 1 << noms.iter().position(|x| *x == n).unwrap()));
            assert!(m.toucher([0, 0, 6], 0));
            passe(m, 0.1);
        }
        passe(m, 0.3);
    }
    fn ecran(m: &Machine) -> Vec<String> {
        let e = m.puces().find(|p| p.dessin.puce.ecran().is_some()).unwrap().ecran.to_vec();
        if e.is_empty() { Vec::new() } else { science::informatique::exemples::lire(&e) }
    }

    #[test]
    fn l_ordinateur_en_pieces_vit() {
        let mut m = monter(12.0);
        passe(&mut m, 1.0);
        for p in m.puces() {
            println!("{:?} {} : {:.2} V, {:.1} mW, {:?} Hz, {:?}", p.ou, p.dessin.puce.nom, p.volts, p.watts * 1e3, p.hertz, p.sur);
        }
        assert!(ecran(&m)[0] == "CUBE BASIC", "{:?}", ecran(&m));
        tape(&mut m, "AFFICHE 6*7\n");
        println!("{}", ecran(&m).join("\n"));
        assert!(ecran(&m).contains(&"42".to_string()));
        // Une fois tranquille, il ne demande plus rien.
        let t = std::time::Instant::now();
        let mut n = 0;
        while !m.calme && n < 900 {
            m.avancer(0.1, &Calme);
            n += 1;
        }
        println!("calme apres {} s, {:?}", n as f64 / 10.0, t.elapsed());
        assert!(m.calme);
        // La lampe au bout de la premiere sortie.
        let lampe = |m: &Machine| m.pieces[&[1, 1, 7]].plus_chaud();
        assert!(lampe(&m) < 300.0);
        tape(&mut m, "SORTIE 1\n");
        passe(&mut m, 2.0);
        let puce = m.pieces[&[0, 0, 7]].plus_chaud();
        println!("la lampe : {:.0} K, {:.1} lm ; la puce qui la nourrit : {puce:.0} K", lampe(&m), m.pieces[&[1, 1, 7]].lumens());
        assert!(lampe(&m) > 1200.0);
        // Une note : le programme pousse et tire le fil du haut-parleur.
        tape(&mut m, "SORTIE 0:SON 440,2000\n");
        passe(&mut m, 0.5);
        let l = m.entendre(&[], &|_| 0.0);
        println!("{l:?} {:?}\n{}", m.sorties(), ecran(&m).join("\n"));
        assert!(l.iter().any(|s| matches!(s.quoi, Quoi::Ton(f) if (f - 440.0).abs() < 6.0) && s.db > 40.0));
        passe(&mut m, 2.5);
        assert!(m.entendre(&[], &|_| 0.0).is_empty(), "il s'est tu");
        // Combien de temps dure une attente, et une note : sa lampe et son haut-parleur le disent.
        let mut dure = |t: &str, k: usize| {
            tape(&mut m, t);
            let (mut s, mut notes) = (0.0, Vec::new());
            for _ in 0..25 {
                m.avancer(0.1, &Calme);
                let x = m.sorties()[k];
                s += 0.1 * x.1;
                if x.2 > 0.0 { notes.push(x.2) }
            }
            println!("{t:?} : {s:.3} s, {notes:.1?}");
            (s, notes.get(notes.len() / 2).copied().unwrap_or(0.0))
        };
        // (La frappe elle-meme prend un peu de ce temps : elle attend une fin de ligne.)
        let (s, _) = dure("ATTENDS 600:SORTIE 1:ATTENDS 1000:SORTIE 0\n", 1);
        assert!((s - 1.0).abs() < 0.03);
        for f in [100.0, 440.0, 3000.0] {
            let (s, note) = dure(&format!("ATTENDS 600:SON {f},1500\n"), 0);
            assert!((2.0 * s - 1.5).abs() < 0.1 && (note / f - 1.0).abs() < 0.05);
        }
    }

    #[test]
    fn il_reprend_ou_il_en_etait() {
        let mut m = monter(12.0);
        passe(&mut m, 0.8);
        tape(&mut m, "10 A=A+1\n20 VA 10\nSAUVE\n");
        passe(&mut m, 1.0);
        tape(&mut m, "LANCE\n");
        passe(&mut m, 0.5);
        // Le monde se ferme, et se rouvre.
        let r = m.reprises();
        let mut n = Machine::default();
        for ((p, x), r) in m.pieces.iter().zip(r) {
            n.poser(*p, x.analyse.clone(), x.tour);
            n.pieces.get_mut(p).unwrap().reprise = r;
        }
        n.blocs = m.blocs.clone();
        passe(&mut n, 0.3);
        assert_eq!(ecran(&n), ecran(&m));
        n.toucher([0, 0, 6], 1 << 15);
        n.toucher([0, 0, 6], 0);
        passe(&mut n, 0.4);
        tape(&mut n, "AFFICHE A\n");
        let e = ecran(&n);
        println!("{}", e.join("\n"));
        let a: i32 = e.iter().rev().filter(|l| !l.is_empty()).nth(2).and_then(|l| l.parse().ok()).unwrap();
        assert!(a > 200, "il comptait encore : {a}");
        // On ote la pile, on la remet : la memoire vive a tout perdu, la cartouche non.
        let pile = n.blocs.remove(&[0, 1, 0]).unwrap();
        n.secouer();
        passe(&mut n, 0.3);
        assert!(ecran(&n).is_empty());
        n.blocs.insert([0, 1, 0], pile);
        n.secouer();
        passe(&mut n, 1.0);
        tape(&mut n, "LISTE\nCHARGE\nLISTE\n");
        let e = ecran(&n);
        println!("{}", e.join("\n"));
        assert_eq!(e.iter().filter(|l| *l == "10 A=A+1").count(), 1);
    }

    /// Une seconde pile sous la carte : le programme lit la broche du dessous.
    #[test]
    fn il_lit_un_fil() {
        let lit = |volts: f64| {
            let mut b = ex::bureau();
            b.fil(&[[0, -1, 7]]).pile([1, -1, 7], 1, volts).fil(&[[2, -1, 7], [3, -1, 7], [3, 2, 7], [2, 2, 7]]);
            let mut m = cabler(b, 12.0);
            m.blocs.get_mut(&[1, -1, 7]).unwrap().role = Role::Source { plus: 1, tension: volts, resistance: 0.05 };
            passe(&mut m, 1.0);
            tape(&mut m, "AFFICHE ENTREE\n");
            let e = ecran(&m);
            e.iter().rev().filter(|l| !l.is_empty()).nth(2).unwrap().clone()
        };
        assert_eq!([lit(12.0), lit(9.0), lit(3.0), lit(0.1)], ["2", "2", "0", "0"]);
    }

    #[test]
    fn trop_de_volts_la_percent() {
        let mut m = monter(24.0);
        passe(&mut m, 0.3);
        let perces = m.evenements.iter().filter(|e| matches!(e, Evenement::Perce { .. })).count();
        assert_eq!(perces, 8, "{:?}", m.evenements);
        // Et a cinq volts, un trait de quatre microns est trop lent pour cette horloge-la.
        let mut m = monter(5.0);
        passe(&mut m, 1.0);
        let l: Vec<_> = m.puces().map(|p| p.sur).collect();
        println!("a cinq volts : {:?}", l[0]);
        assert!(!l[0].unwrap().0);
    }

    /// Le meme, mais ses puces calculent sur leur propre fil : sur une machine chargee, il montre la meme chose un peu plus tard.
    #[test]
    fn a_part_il_fait_pareil() {
        let mut m = monter(12.0);
        m.a_part = true;
        let attendre = |m: &mut Machine, ligne: &str| {
            let depart = std::time::Instant::now();
            loop {
                passe(m, 0.1);
                if ecran(m).iter().any(|l| l == ligne) {
                    return;
                }
                assert!(depart.elapsed().as_secs() < 180, "il n'affiche pas {ligne} : {:?}", ecran(m));
            }
        };
        attendre(&mut m, "PRET");
        assert_eq!(ecran(&m)[0], "CUBE BASIC");
        tape(&mut m, "AFFICHE 6*7\n");
        attendre(&mut m, "42");
    }

    /// Tout ce que l'atelier propose pour commencer se grave, et un programme d'un joueur prend la place du systeme.
    #[test]
    fn les_modeles_se_gravent_et_tournent() {
        use science::informatique::{exemples as ie, graver, procede::Procede};
        use science::plan::Gravure;
        for (nom, c) in ie::CIRCUITS {
            let t = std::time::Instant::now();
            let p = if nom == "Guirlande" { ie::PROGRAMMES[0].1 } else { ie::SYSTEME };
            let d = graver(&Gravure { circuit: c.into(), programme: p.into() }, Procede { trait_: 4e-6, verre: false }).unwrap_or_else(|e| panic!("{nom} : {e}"));
            println!("{nom} : {} transistors, {:.2} mm2, {:?}", d.bilan.transistors, d.bilan.aire * 1e6, t.elapsed());
        }
        for (nom, p) in &ie::PROGRAMMES[1..3] {
            let mut b = ex::bureau();
            let morte = b.pieces.iter_mut().find(|x| x.1.nom == "Mémoire morte").unwrap();
            morte.1.gravure.as_mut().unwrap().programme = p.to_string();
            let mut m = cabler(b, 12.0);
            passe(&mut m, 0.3);
            let l: Vec<bool> = (0..20).map(|_| { passe(&mut m, 0.1); m.sorties().iter().any(|s| s.1 > 0.5) }).collect();
            println!("{nom} : {}", l.iter().map(|x| if *x { '#' } else { '.' }).collect::<String>());
            let fronts = l.windows(2).filter(|w| w[0] != w[1]).count();
            assert!((3..=5).contains(&fronts), "{nom} : {fronts}");
        }
    }

    /// Six lignes de circuit, une pile, une ampoule : elle s'allume et s'eteint une fois par seconde.
    #[test]
    fn la_puce_a_clignoter_clignote() {
        let mut m = cabler(ex::clignotant_grave(), 12.0);
        passe(&mut m, 2.0);
        let l: Vec<f64> = (0..30).map(|_| { passe(&mut m, 0.1); m.pieces[&[0, 1, 0]].plus_chaud() }).collect();
        println!("{l:.0?}");
        let haut = l.iter().cloned().fold(0.0, f64::max);
        let fronts = l.windows(2).filter(|w| w[0] < 0.7 * haut && w[1] >= 0.7 * haut).count();
        assert!(haut > 1200.0 && (2..=4).contains(&fronts), "{fronts}");
        // Le courant ne passe que par la lampe : la plaquette ne fuit pas d'une broche a l'autre.
        let i = m.pieces[&[-1, 0, 0]].courant.iter().cloned().fold(0.0, f64::max);
        assert!(i < 1.0, "{i} A");
    }

    /// Une puce a soi : quatre portes, une carte minuscule.
    #[test]
    fn une_puce_a_quatre_portes() {
        let mut p = Plan::nouveau("Essai");
        let c = ex::carte("Essai", "puce Trop\nplus @ 1\nmoins @ 2\nentree a @ 60\nsortie b @ 61\nb = ~a", "");
        assert!(Analyse::de(&c).unwrap_err().contains("61 broches"));
        p.remplir(ex::massif("cuivre"), |q| q[1] == 8 && q[2] == 8 && q[0] != 8);
        assert!(Analyse::de(&p).is_ok());
    }
}

mod contre_les_vraies {
    use super::*;
    use science::electronique::circuit::{Circuit, Composant, Lineaire};
    use science::electronique::{Champ, Genre};
    use science::matieres::{matiere, rang};

    /// Un anneau de cinq inverseurs, resolu transistor par transistor (le noyau de l'etape cinq) : son battement, contre la formule.
    #[test]
    fn une_porte_va_comme_ses_transistors() {
        for (um, volts) in [(10.0, 5.0), (10.0, 10.0), (10.0, 15.0), (5.0, 10.0), (3.0, 5.0)] {
            let pr = Procede { trait_: um * 1e-6, verre: false };
            let champ = |sens: f64, mot: &str, forme: f64| {
                let corps = matiere(rang(mot).unwrap()).semi.unwrap();
                let mut c = Champ { sens, corps, cox: pr.cox(), sortie: 4.65, aire: 2e3 * pr.trait_ * pr.trait_, forme };
                // Le dopage du canal se regle pour que tous s'ouvrent a la meme tension.
                c.sortie += sens * (pr.seuil() - c.seuil(300.0).0);
                Genre::Champ(c)
            };
            // Mille fois plus larges, avec mille fois plus de charge : le meme retard, loin des picofarads que le noyau met a chaque fil.
            let (n, p) = (champ(1.0, "silicium_p_leger", 2e3), champ(-1.0, "silicium_n_leger", 4e3));
            let mut l = Lineaire { n: 7, nb: 0, b: vec![0.0; 7], ..Default::default() };
            l.a.extend([(0, 0, 1.0), (1, 1, 10.0)]);
            l.b[1] = volts * 10.0;
            let mut poses = Vec::new();
            for k in 0..5 {
                let (e, s) = (2 + k, 2 + (k + 1) % 5);
                l.c.push((s, 0, 1e3 * pr.farads()));
                l.a.push((s, s, 1e-9));
                poses.push(Composant { genre: n.clone(), noeuds: vec![s, e, 0, 0], t: 300.0 });
                poses.push(Composant { genre: p.clone(), noeuds: vec![s, e, 1, 1], t: 300.0 });
            }
            let mut c = Circuit::nouveau(&l, Vec::new(), &poses, &[0.0, volts, 0.0, volts, 0.0, volts, 0.3 * volts]);
            c.regler(&l, &[300.0; 10]);
            let tp = pr.porte(volts, 300.0);
            let (mut avant, mut monte) = (0.0, Vec::new());
            while monte.len() < 12 && c.pas < 20_000 && c.regime.is_none() {
                let t = c.temps;
                c.avancer(tp * 0.3, 1);
                let v = c.toutes(&c.x)[2] - 0.5 * volts;
                if avant < 0.0 && v >= 0.0 {
                    monte.push(t + (c.temps - t) * -avant / (v - avant));
                }
                avant = v;
            }
            let k = monte.len() - 1;
            let tour = (monte[k] - monte[k / 2]) / (k - k / 2) as f64;
            let vrai = tour / 10.0;
            println!("{um} um, {volts} V : {:.2} ns par inverseur, la formule {:.2} ns ({} pas)", vrai * 1e9, tp * 1e9, c.pas);
            assert!((0.5..1.6).contains(&(tp / vrai)));
        }
    }

    /// Le retard contre la tension : le CD4069 (cinquante picofarads) donne 55, 30 et 25 ns sous 5, 10 et 15 volts.
    #[test]
    fn plus_de_volts_va_plus_vite() {
        let pr = Procede { trait_: 7e-6, verre: false };
        let t = |v: f64| pr.porte(v, 300.0);
        println!("sept microns : {:.1}, {:.1} et {:.1} ns ; 5 V contre 10 : {:.2} (CD4069 : 1,83) ; 5 contre 15 : {:.2} (2,2)", t(5.0) * 1e9, t(10.0) * 1e9, t(15.0) * 1e9, t(5.0) / t(10.0), t(5.0) / t(15.0));
        assert!((1.5..3.6).contains(&(t(5.0) / t(10.0))) && (1.8..5.0).contains(&(t(5.0) / t(15.0))));
        assert!(t(1.5).is_infinite() && pr.porte(5.0, 400.0) > 1.3 * t(5.0));
    }

    #[test]
    fn nos_puces_et_les_leurs() {
        let grave = |t: &str, um: f64, v: f64| {
            let pr = Procede { trait_: um * 1e-6, verre: false };
            let d = Dessin::neuf(lire(t), pr);
            let b = d.bilan.clone();
            let porte = pr.porte(v, 300.0);
            (b.transistors, b.aire * 1e6, 1e-6 / (b.chemin as f64 * porte), b.acces as f64 * porte * 1e9, b.aire / (b.transistors as f64 * pr.trait_ * pr.trait_))
        };
        println!("notre processeur, grave comme :");
        for (nom, um, v, transistors, mm2, mhz) in [("4004", 10.0, 15.0, 2300, 12.0, 0.74), ("6502", 8.0, 5.0, 3510, 21.0, 1.0), ("CDP1802", 6.0, 10.0, 5000, 27.0, 6.4), ("Z80", 4.0, 5.0, 8500, 18.0, 2.5), ("8086", 3.2, 5.0, 29_000, 33.0, 5.0)] {
            let (t, a, f, _, c) = grave(ex::PROCESSEUR, um, v);
            let leur = mm2 * 1e-6 / (transistors as f64 * um * um * 1e-12);
            println!("  {nom:8} {um:4} um {v:4} V : {t} transistors ({transistors}), {a:.1} mm2 ({mm2}), {c:.0} carres par transistor ({leur:.0}), {f:.2} MHz ({mhz})");
            assert!((0.4..2.5).contains(&(c / leur)) && (0.2..5.0).contains(&(f / mhz)));
        }
        let vive = |mots: usize, bits: usize| {
            let a = (mots as f64).log2() as usize;
            format!("puce Vive\nplus @ 1\nmoins @ 2\nentrée h @ 3, ecrit @ 4\nentrée adr[{a}] @ 5\nbus don[{bits}] @ 30\nmémoire m[{mots}] de {bits} à h\nm[adr] <- don si ecrit\ndon = m[adr] si ~ecrit")
        };
        for (nom, mots, bits, um, mm2, ns) in [("2114", 1024, 4, 5.0, 0.0, [200.0, 450.0]), ("6116", 2048, 8, 3.0, 0.0, [120.0, 200.0]), ("6264", 8192, 8, 2.0, 34.0, [100.0, 150.0])] {
            let (t, a, _, acces, _) = grave(&vive(mots, bits), um, 5.0);
            println!("  {nom} : {t} transistors, {a:.1} mm2 ({mm2}), lue en {acces:.0} ns ({ns:?})");
            assert!(acces > 0.35 * ns[0] && acces < 1.5 * ns[1]);
        }
    }

    /// Trop vite, il se trompe. Assez de volts, et il se rattrape.
    #[test]
    fn trop_vite_il_se_trompe() {
        let o = science::informatique::programme(ex::SYSTEME).unwrap();
        let tourne = |khz: u32, volts: f64| {
            let cartes = PUCES.iter().take(7).map(|(_, t)| masque::lire(&t.replace("500 kHz", &format!("{khz} kHz")), &o.mots).unwrap()).collect();
            let mut m = bus(cartes, DIX, volts);
            m.avancer(0.45, u64::MAX);
            let e = lire_ecran(&m);
            println!("{khz} kHz sous {volts} V : le plus long chemin {:.0} ns, sur {}, {} rates, l'ecran dit {:?}", m.pire as f64 / 1e3, m.sur, m.rates, e[0]);
            (m.sur, e[0] == "CUBE BASIC")
        };
        assert_eq!(tourne(500, 12.0), (true, true));
        assert_eq!(tourne(500, 6.0), (false, false));
        assert_eq!(tourne(250, 8.0), (true, true));
        assert_eq!(tourne(2000, 12.0), (false, false));
    }

    /// Une puce ne consomme que lorsqu'elle bascule : comme le carre de la tension, comme la frequence.
    #[test]
    fn ce_qu_il_mange() {
        let o = science::informatique::programme(ex::SYSTEME).unwrap();
        let mange = |khz: u32, volts: f64| {
            let cartes = PUCES.iter().take(7).map(|(_, t)| masque::lire(&t.replace("500 kHz", &format!("{khz} kHz")), &o.mots).unwrap()).collect();
            let mut m = bus(cartes, DIX, volts);
            m.avancer(0.1, u64::MAX);
            (0..7).for_each(|c| { m.puissance(c, 0.1); });
            m.avancer(0.05, u64::MAX);
            m.puissance(1, 0.05) * 1e3
        };
        let (a, b, c) = (mange(500, 12.0), mange(250, 12.0), mange(250, 8.5));
        println!("le processeur : {a:.2} mW a 500 kHz et 12 V, {b:.2} a 250 kHz, {c:.2} a 250 kHz et 8,5 V (un CDP1802 a cette vitesse et sous 12 V : une dizaine)");
        assert!((1.7..2.3).contains(&(a / b)) && (1.7..2.3).contains(&(b / c)) && (2.0..30.0).contains(&a));
    }

    #[test]
    fn la_memoire_s_allume_au_hasard() {
        let allume = |graine: u64| {
            let mut m = Moteur::neuf(vec![Arc::new(Dessin::neuf(lire(ex::VIVE), DIX))], &[], graine);
            m.alimenter(0, 12.0, 300.0);
            m.memoire(0, 0).0.to_vec()
        };
        let (a, b) = (allume(1), allume(2));
        let uns: u32 = a.iter().map(|x| x.count_ones()).sum();
        println!("{:.1} % de uns", uns as f64 / 1310.72);
        assert!((0.48..0.52).contains(&(uns as f64 / 131_072.0)) && a != b);
    }

    /// Le crible de la revue Byte (1981) : 1899 nombres premiers.
    #[test]
    fn le_crible_de_byte() {
        let r = {
            let p = plume(r#"
var r[4], drapeaux[512]
fonction leve(i) { drapeaux[i >> 4] |= 1 << (i & 15) }
fonction debut() {
  var n = 0
  pour i de 0 à 511 { drapeaux[i] = 0 }
  pour i de 0 à 8190 {
    si (drapeaux[i >> 4] >> (i & 15) & 1) == 0 {
      var p = i + i + 3, k = i + p
      tant que k <= 8190 { leve(k) ; k += p }
      n += 1
    }
  }
  r[0] = n
  r[1] = 1
}"#);
            let mut m = ordinateur(&p);
            let mut t = 0.0;
            while m.memoire(2, 0).0[1] != 1 || t < 0.2 {
                m.avancer(0.1, u64::MAX);
                t += 0.1;
                assert!(t < 60.0, "{:?}", &m.memoire(2, 0).0[..4]);
            }
            (m.memoire(2, 0).0[0], t)
        };
        println!("{} nombres premiers en {:.1} s a 500 kHz (un 6502 a 1 MHz, en assembleur : 1,4 s ; en BASIC : 280 s)", r.0, r.1);
        assert_eq!(r.0, 1899);
    }

    /// Deux ordinateurs, un fil et une masse entre eux : l'un envoie, a trois cents bauds, l'autre ecoute.
    #[test]
    fn deux_machines_se_parlent() {
        let parle = plume(r#"
const PORTE = 0xFF10
fonction attend(n) { tant que n != 0 { n -= 1 } }
fonction envoie(c) {
  c = c << 1 | 0x200
  pour i de 0 à 9 { mem[PORTE] = c & 1 ; c >>= 1 ; attend(406) }
}
table texte = "BONJOUR", 0
fonction debut() {
  mem[PORTE] = 1
  attend(9000)
  var k = 0
  tant que texte[k] != 0 { envoie(texte[k]) ; k += 1 }
}"#);
        let ecoute = plume(r#"
const PORTE = 0xFF10
var recu[16]
fonction attend(n) { tant que n != 0 { n -= 1 } }
fonction debut() {
  pour i de 0 à 15 { recu[i] = 0 }
  attend(4000)
  pour k de 0 à 6 {
    tant que mem[PORTE + 1] & 1 { }
    attend(600)
    var c = 0
    pour i de 0 à 7 { c = c >> 1 | (mem[PORTE + 1] & 1) << 7 ; attend(404) }
    recu[k] = c
  }
}"#);
        // Le second a une horloge un peu differente : personne n'a deux quartz pareils.
        let cartes = |p: &[u64], khz: &str| PUCES.iter().map(|(_, t)| masque::lire(&t.replace("500 kHz", khz), p).unwrap()).collect::<Vec<_>>();
        let mut l = cartes(&parle, "500 kHz");
        l.extend(cartes(&ecoute, "507 kHz"));
        let mut lignes: Vec<Ligne> = (0..2).flat_map(|m| (1..=49).map(move |b| Ligne { broches: (0..8).map(|c| (m * 8 + c, b)).collect(), dehors: false })).collect();
        lignes.push(Ligne { broches: vec![(7, 54), (15, 51)], dehors: true });
        let mut m = Moteur::neuf(l.into_iter().map(|p| Arc::new(Dessin::neuf(p, DIX))).collect(), &lignes, 5);
        (0..16).for_each(|c| m.alimenter(c, 12.0, 300.0));
        m.avancer(0.5, u64::MAX);
        let v = m.voir(98);
        let recu: String = m.memoire(10, 0).0[..7].iter().map(|x| *x as u8 as char).collect();
        println!("recu : {recu:?} ; le fil a change {} fois ; {:?}", v.fronts, &m.memoire(10, 0).0[..8]);
        assert_eq!(recu, "BONJOUR");
    }
}
