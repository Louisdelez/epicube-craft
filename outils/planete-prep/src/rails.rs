// Les chemins de fer : `planete-prep rails sortie.bin [sud nord ouest est]`. Lit ce que `rails.py` a mis au net
// (travail/rails/lignes.tsv et gares.tsv) et la recette, et ecrit ce que lit `shared/src/planete/rails.rs`.
//
// 1. Une seule voie la ou plusieurs se superposent ; les morceaux d'une meme ligne mis bout a bout.
// 2. Le trace lisse, un point tous les dix metres ; la hauteur du terrain sous chacun.
// 3. Le profil : au plus pres du sol sans passer la pente ; ce qui est trop bas est un tunnel, trop haut, un pont. La ou
//    une gare tombe trop loin du sol, la pente permise augmente autour. Deux voies qui se touchent y ont la meme hauteur.
// 4. Les lignes des trains : une voie, prolongee sur ses voisines jusqu'a une gare a chaque bout.

use crate::planete::globe;
use crate::planete::lieux;
use crate::planete::rails::{Gare, Ligne, Mode, Point, Reseau, Voie, FIN, HAUT, LONG};
use crate::Dossiers;
use glam::DVec3;
use planete_recette::terrain::Terrain;
use rayon::prelude::*;
use std::collections::{BinaryHeap, HashMap};

/// D'un echantillon au suivant (metres).
const PAS: f64 = 10.0;
/// Deux axes plus proches se superposent : chacun porte deux voies, larges de neuf metres.
const MEME: f64 = 13.0;

struct Trace {
    pays: [u8; 2],
    rang: u8,
    allure: u8,
    pente: f64,
    nom: String,
    p: Vec<DVec3>,
}

fn sur_terre(la: f64, lo: f64) -> DVec3 {
    globe::direction_latlon(la, lo) * globe::RAYON
}
fn long(p: &[DVec3]) -> f64 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Un point tous les `pas` metres, les deux bouts compris.
fn semer(p: &[DVec3], pas: f64) -> Vec<DVec3> {
    let l = long(p);
    let n = (l / pas).round().max(1.0) as usize;
    let (mut k, mut avant) = (0, 0.0);
    let mut o = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let s = l * i as f64 / n as f64;
        while k + 2 < p.len() && avant + p[k].distance(p[k + 1]) < s {
            avant += p[k].distance(p[k + 1]);
            k += 1;
        }
        let d = p[k].distance(p[k + 1]);
        o.push(p[k].lerp(p[k + 1], ((s - avant) / d.max(1e-9)).clamp(0.0, 1.0)));
    }
    o
}

/// Des points de l'espace, ranges par cubes de seize metres.
#[derive(Default)]
struct Semis {
    tetes: HashMap<u64, u32>,
    /// (la place, la voie, son rang sur elle, le suivant du meme cube).
    pts: Vec<(DVec3, u32, u32, u32)>,
}
impl Semis {
    const COTE: f64 = 16.0;
    fn cle(c: [i64; 3]) -> u64 {
        c.iter().fold(0, |a, v| a << 21 | (*v & 0x1F_FFFF) as u64)
    }
    fn cube(p: DVec3) -> [i64; 3] {
        (p / Self::COTE).floor().to_array().map(|v| v as i64)
    }
    fn mettre(&mut self, p: DVec3, voie: u32, rang: u32) {
        let n = self.pts.len() as u32;
        let t = self.tetes.entry(Self::cle(Self::cube(p))).or_insert(u32::MAX);
        self.pts.push((p, voie, rang, std::mem::replace(t, n)));
    }
    /// Les points a moins de `r` metres (seize au plus).
    fn pres(&self, p: DVec3, r: f64, mut f: impl FnMut(f64, u32, u32)) {
        let c = Self::cube(p);
        for k in 0..27i64 {
            let mut i = self.tetes.get(&Self::cle([c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1])).copied().unwrap_or(u32::MAX);
            while i != u32::MAX {
                let q = &self.pts[i as usize];
                let d = q.0.distance(p);
                if d <= r {
                    f(d, q.1, q.2);
                }
                i = q.3;
            }
        }
    }
    fn plus_pres(&self, p: DVec3, r: f64, bon: impl Fn(u32, u32) -> bool) -> Option<(f64, u32, u32)> {
        let mut m: Option<(f64, u32, u32)> = None;
        self.pres(p, r, |d, v, i| if bon(v, i) && m.is_none_or(|x| d < x.0) { m = Some((d, v, i)) });
        m
    }
}

fn cap(p: &[DVec3], i: usize) -> DVec3 {
    (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or_zero()
}

/// Retire les bouts de voies d'une gare qui longent la vraie ligne : la gare y serait, et aucun train n'y passerait.
fn voies_de_garage(voies: &mut Vec<Trace>) {
    const PRES: f64 = 45.0;
    let cube = |p: DVec3| (p / PRES).floor().to_array().map(|v| v as i64);
    let court = |t: &Trace| long(&t.p) < 1000.0;
    let mut autour: HashMap<[i64; 3], Vec<DVec3>> = HashMap::new();
    for p in voies.iter().filter(|t| court(t)).flat_map(|t| &t.p) {
        let c = cube(*p);
        for k in 0..27 {
            autour.entry([c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1]).or_default();
        }
    }
    for p in voies.iter().filter(|t| !court(t)).flat_map(|t| &t.p) {
        if let Some(v) = autour.get_mut(&cube(*p)) {
            v.push(*p);
        }
    }
    let longe = |p: DVec3| {
        let c = cube(p);
        (0..27).any(|k| autour.get(&[c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1]).is_some_and(|v| v.iter().any(|q| q.distance(p) < PRES)))
    };
    voies.retain(|t| !court(t) || !t.p.iter().all(|p| longe(*p)));
}

/// Les traces sans leurs doubles : ce qui longe de trop pres une voie deja gardee s'en va, le reste s'y raccorde.
fn dedoubler(mut t: Vec<Trace>) -> Vec<Trace> {
    t.sort_by(|a, b| a.rang.cmp(&b.rang).then(long(&b.p).total_cmp(&long(&a.p))));
    let mut semis = Semis::default();
    let mut gardees: Vec<Trace> = Vec::new();
    for t in t {
        let p = semer(&t.p, PAS);
        let n = p.len();
        let double: Vec<Option<DVec3>> = (0..n).map(|i| {
            let c = cap(&p, i);
            let mut m: Option<(f64, DVec3)> = None;
            semis.pres(p[i], MEME, |d, v, k| {
                let q = &gardees[v as usize].p;
                if cap(q, k as usize).dot(c).abs() > 0.9 && m.is_none_or(|x| d < x.0) {
                    m = Some((d, q[k as usize]));
                }
            });
            m.map(|x| x.1)
        }).collect();
        // Les suites de points doubles ou non ; une suite double trop courte n'est qu'un croisement ou un bout commun.
        let mut suites: Vec<(bool, usize, usize)> = Vec::new();
        for (i, d) in double.iter().enumerate() {
            match suites.last_mut() {
                Some(s) if s.0 == d.is_some() => s.2 = i,
                _ => suites.push((d.is_some(), i, i)),
            }
        }
        let mut fondues: Vec<(bool, usize, usize)> = Vec::new();
        for (d, a, b) in suites {
            let d = d && (b - a) as f64 * PAS >= 40.0;
            match fondues.last_mut() {
                Some(s) if s.0 == d => s.2 = b,
                _ => fondues.push((d, a, b)),
            }
        }
        let entiere = fondues.len() == 1;
        for (d, a, b) in fondues {
            if d || !entiere && ((b - a) as f64) * PAS < 200.0 {
                continue;
            }
            let mut q: Vec<DVec3> = p[a..=b].to_vec();
            // Le raccord : jusqu'a l'axe de l'autre, quelques points plus loin, en douceur.
            if a > 0 {
                q.insert(0, double[a - 1].unwrap());
            }
            if b + 1 < n {
                q.push(double[b + 1].unwrap());
            }
            let k = gardees.len() as u32;
            for (i, x) in q.iter().enumerate() {
                semis.mettre(*x, k, i as u32);
            }
            gardees.push(Trace { p: q, nom: t.nom.clone(), ..t });
        }
    }
    gardees
}

/// Met bout a bout les traces qui se suivent, la meme ligne et le plus droit d'abord.
fn enchainer(t: Vec<Trace>) -> Vec<Trace> {
    let mut bouts = Semis::default();
    for (i, x) in t.iter().enumerate() {
        bouts.mettre(x.p[0], i as u32, 0);
        bouts.mettre(x.p[x.p.len() - 1], i as u32, 1);
    }
    let bout = |v: u32, b: u32| {
        let p = &t[v as usize].p;
        // La place, et le cap en sortant.
        let k = 4.min(p.len() - 1);
        if b == 0 { (p[0], (p[0] - p[k]).normalize_or_zero()) } else { (p[p.len() - 1], (p[p.len() - 1] - p[p.len() - 1 - k]).normalize_or_zero()) }
    };
    let mut choix: Vec<(f64, (u32, u32), (u32, u32))> = Vec::new();
    for v in 0..t.len() as u32 {
        for b in 0..2 {
            let (p, c) = bout(v, b);
            bouts.pres(p, 4.0, |_, w, d| {
                if (w, d) <= (v, b) || w == v {
                    return;
                }
                let droit = -c.dot(bout(w, d).1);
                let (x, y) = (&t[v as usize], &t[w as usize]);
                if droit > 0.5 && x.pays == y.pays && x.allure == y.allure {
                    choix.push((droit + if x.nom == y.nom { 0.5 } else { 0.0 } + if x.rang == y.rang { 0.2 } else { 0.0 }, (v, b), (w, d)));
                }
            });
        }
    }
    choix.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut suite: HashMap<(u32, u32), (u32, u32)> = HashMap::new();
    for (_, a, b) in choix {
        if !suite.contains_key(&a) && !suite.contains_key(&b) {
            suite.insert(a, b);
            suite.insert(b, a);
        }
    }
    let mut vues = vec![false; t.len()];
    let mut o = Vec::new();
    // D'abord celles qui ont un bout libre, puis les boucles.
    let departs: Vec<(u32, u32)> = (0..t.len() as u32).flat_map(|v| [(v, 0), (v, 1)]).filter(|b| !suite.contains_key(b)).chain((0..t.len() as u32).map(|v| (v, 0))).collect();
    for d in departs {
        if vues[d.0 as usize] {
            continue;
        }
        let (mut p, mut ici): (Vec<DVec3>, _) = (Vec::new(), d);
        let tete = &t[d.0 as usize];
        let (mut rang, mut pente) = (tete.rang, tete.pente);
        loop {
            let (v, b) = ici;
            if std::mem::replace(&mut vues[v as usize], true) {
                break;
            }
            let x = &t[v as usize];
            (rang, pente) = (rang.min(x.rang), pente.max(x.pente));
            let mut q = x.p.clone();
            if b == 1 {
                q.reverse();
            }
            p.extend(q.into_iter().skip(!p.is_empty() as usize));
            match suite.get(&(v, 1 - b)) {
                Some(n) => ici = *n,
                None => break,
            }
        }
        o.push(Trace { p, rang, pente, nom: tete.nom.clone(), ..*tete });
    }
    o.sort_by(|a, b| a.rang.cmp(&b.rang).then(b.p.len().cmp(&a.p.len())));
    o
}

/// Adoucit les angles : la moyenne des points a quarante metres a la ronde ; les bouts ne bougent pas.
fn lisser(p: &[DVec3]) -> Vec<DVec3> {
    let n = p.len();
    (0..n).map(|i| {
        let k = 4.min(i).min(n - 1 - i);
        let (mut s, mut w) = (DVec3::ZERO, 0.0);
        for j in i - k..=i + k {
            let d = (j as f64 - i as f64) / 2.0;
            let g = (-d * d / 2.0).exp();
            s += p[j] * g;
            w += g;
        }
        s / w
    }).collect()
}

/// Ce que le profil sait de chaque point : la hauteur voulue, et ce que coute d'etre un metre dessous ou dessus.
#[derive(Clone, Copy)]
struct Voulu {
    y: f64,
    dessous: u32,
    dessus: u32,
}

/// Le profil le moins cher dont la pente ne passe jamais `pente[i]` entre les points `i` et `i + 1`.
fn profil(v: &[Voulu], pente: &[f64]) -> Vec<f64> {
    #[derive(PartialEq)]
    struct F(f64);
    impl Eq for F {}
    impl PartialOrd for F {
        fn partial_cmp(&self, o: &F) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for F {
        fn cmp(&self, o: &F) -> std::cmp::Ordering {
            self.0.total_cmp(&o.0)
        }
    }
    // Le cout du meilleur chemin jusqu'ici, selon la hauteur : convexe, en morceaux. A gauche du creux, ses angles (`g`) ;
    // a droite, les siens (`d`, en negatif) ; `dec` : de combien la pente permise les a ecartes.
    let (mut g, mut d): (BinaryHeap<F>, BinaryHeap<F>) = Default::default();
    let mut dec = 0.0;
    let mut creux = Vec::with_capacity(v.len());
    for (i, x) in v.iter().enumerate() {
        if i > 0 {
            dec += pente[i - 1] * PAS;
        }
        for _ in 0..x.dessus {
            g.push(F(x.y + dec));
            let m = g.pop().unwrap().0 - dec;
            d.push(F(-(m - dec)));
        }
        for _ in 0..x.dessous {
            d.push(F(-(x.y - dec)));
            let m = -d.pop().unwrap().0 + dec;
            g.push(F(m + dec));
        }
        creux.push((g.peek().map_or(f64::MIN, |a| a.0 - dec), d.peek().map_or(f64::MAX, |a| -a.0 + dec)));
    }
    let n = v.len();
    let mut y = vec![0.0; n];
    y[n - 1] = v[n - 1].y.clamp(creux[n - 1].0, creux[n - 1].1.max(creux[n - 1].0));
    for i in (0..n - 1).rev() {
        let m = y[i + 1];
        let but = m.clamp(creux[i].0, creux[i].1.max(creux[i].0));
        y[i] = but.clamp(m - pente[i] * PAS, m + pente[i] * PAS);
    }
    y
}

/// Le sol sous un point : sa hauteur, et si c'est de l'eau (alors le dessus de l'eau et son fond).
#[derive(Clone, Copy, Default)]
struct Sol {
    y: f32,
    fond: f32,
    eau: bool,
}

/// Les bras de mer que la voie passe en tunnel : Seikan, Kanmon, l'Hudson et l'East River (sud, nord, ouest, est).
const SOUS_L_EAU: [[f64; 4]; 3] = [[41.1, 41.62, 140.1, 140.6], [33.85, 34.0, 130.85, 131.02], [40.68, 40.80, -74.03, -73.93]];

struct Pose {
    p: Vec<DVec3>,
    sol: Vec<Sol>,
    y: Vec<f64>,
    mode: Vec<Mode>,
    gares: Vec<(usize, u32)>,
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let depart = std::time::Instant::now();
    let dit = |m: String| println!("[{:5.1} s] {m}", depart.elapsed().as_secs_f64());
    let sortie = args.first().ok_or("planete-prep rails sortie.bin [sud nord ouest est]")?;
    let region: Vec<f64> = args[1..].iter().filter_map(|a| a.parse().ok()).collect();
    let dedans = |la: f64, lo: f64| match region[..] {
        [s, n, o, e] => la >= s && la <= n && lo >= o && lo <= e,
        _ => true,
    };
    let lire = |n: &str| std::fs::read_to_string(d.travail.join("rails").join(n)).map_err(|e| format!("{n} : {e} (d'abord rails.py)"));
    let mut bruts = Vec::new();
    for l in lire("lignes.tsv")?.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        let p: Vec<(f64, f64)> = c[5].split(' ').filter_map(|q| q.split_once(',')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
        if p.iter().any(|q| !dedans(q.0, q.1)) {
            continue;
        }
        let mut q: Vec<DVec3> = p.iter().map(|q| sur_terre(q.0, q.1)).collect();
        q.dedup_by(|a, b| a.distance(*b) < 0.05);
        if q.len() > 1 {
            let b = c[0].as_bytes();
            bruts.push(Trace { pays: [b[0], b[1]], rang: c[1].parse().unwrap_or(9), allure: c[2].parse().unwrap_or(1), pente: c[3].parse().unwrap_or(0.09), nom: c[4].into(), p: q });
        }
    }
    let km = |t: &[Trace]| t.iter().map(|t| long(&t.p)).sum::<f64>() / 1000.0;
    dit(format!("{} traces, {:.0} km", bruts.len(), km(&bruts)));
    let gardees = dedoubler(bruts);
    dit(format!("sans doubles : {} traces, {:.0} km", gardees.len(), km(&gardees)));
    let mut voies = enchainer(gardees);
    voies.retain(|t| long(&t.p) > 150.0);
    voies.par_iter_mut().for_each(|t| t.p = semer(&lisser(&semer(&t.p, PAS)), PAS));
    voies_de_garage(&mut voies);
    dit(format!("{} voies, {:.0} km ; la plus longue {:.0} km", voies.len(), km(&voies), voies.iter().map(|t| long(&t.p)).fold(0.0, f64::max) / 1000.0));

    // Les gares, chacune sur la voie la plus proche.
    let mut semis = Semis::default();
    for (v, t) in voies.iter().enumerate() {
        for (i, p) in t.p.iter().enumerate() {
            semis.mettre(*p, v as u32, i as u32);
        }
    }
    let table = lieux::table();
    let mut gares: Vec<(usize, usize, Gare)> = Vec::new();
    let mut prises: HashMap<u32, Vec<usize>> = HashMap::new();
    let (mut lues, mut loin) = (0, 0);
    for l in lire("gares.tsv")?.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        let (la, lo): (f64, f64) = (c[1].parse().unwrap_or(0.0), c[2].parse().unwrap_or(0.0));
        if !dedans(la, lo) {
            continue;
        }
        lues += 1;
        let (p, b) = (sur_terre(la, lo), c[0].as_bytes());
        // De plus en plus loin : les gares des Etats-Unis sont a la porte du batiment.
        let max: f64 = if b == b"US" { 350.0 } else { 120.0 };
        let mut m: Option<(f64, usize, usize)> = None;
        let anneaux = (max / 15.0) as i32;
        let est = DVec3::Z.cross(p).normalize();
        let nord = p.cross(est).normalize();
        for r in 0..=anneaux {
            if m.is_some_and(|m| m.0 < (r - 1) as f64 * 15.0) {
                break;
            }
            for k in 0..(r * 6).max(1) {
                let a = k as f64 / (r * 6).max(1) as f64 * std::f64::consts::TAU;
                let q = p + (est * a.cos() + nord * a.sin()) * r as f64 * 15.0;
                if let Some((_, v, i)) = semis.plus_pres(q, 16.0, |v, _| voies[v as usize].pays == b) {
                    let e = voies[v as usize].p[i as usize].distance(p);
                    if e <= max && m.is_none_or(|m| e < m.0) {
                        m = Some((e, v as usize, i as usize));
                    }
                }
            }
        }
        let Some((_, v, i)) = m else {
            loin += 1;
            continue;
        };
        let la_dessus = prises.entry(v as u32).or_default();
        if la_dessus.iter().any(|k| (k.abs_diff(i) as f64) * PAS < 420.0) || voies[v].p.len() < 14 {
            continue;
        }
        la_dessus.push(i);
        let autour = table.autour(la, lo, 6_000.0);
        let village = autour.iter().filter(|(_, k)| table.lieux[*k].genre.habite()).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, k)| &table.lieux[*k]);
        let grande = autour.iter().any(|(e, k)| *e < 3_000.0 && table.lieux[*k].gens >= 100_000);
        let nom = if c[3].is_empty() { village.map_or("Gare", |l| l.nom) } else { c[3] };
        let nom: String = nom.replace('\'', "'").chars().filter(|c| (' '..='~').contains(c) || "àáâäæçèéêëìíîïñòóôöùúûüœÀÁÂÄÇÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜ".contains(*c)).take(40).collect();
        let bord = (if grande { 7 } else { 4 }).min(voies[v].p.len() / 2 - 1);
        let i = i.clamp(bord, voies[v].p.len() - 1 - bord);
        gares.push((v, i, Gare { voie: v as u32, s: 0.0, pays: [b[0], b[1]], region: village.map_or([b'?'; 2], |l| l.region), grande, cote: 0, nom: nom.trim().into() }));
    }
    dit(format!("{} gares sur {lues} arrets ({loin} trop loin d'une voie)", gares.len()));

    // Le terrain sous chaque voie.
    let terrain = Terrain::ouvrir_avec(&d.recette, 3 << 30, true).map_err(|e| e.to_string())?;
    let lire_sol = |l: &mut planete_recette::terrain::Loupe, p: DVec3| -> Sol {
        let u = p.normalize();
        let (la, lo) = globe::latlon(u);
        l.colonne(la, lo, (u * globe::RAYON).to_array()).map_or(Sol::default(), |c| {
            let sol = c.sol();
            Sol { y: c.haut as f32, fond: sol as f32, eau: c.haut > sol }
        })
    };
    let morceaux: Vec<(usize, usize)> = voies.iter().enumerate().flat_map(|(v, t)| (0..t.p.len()).step_by(512).map(move |i| (v, i))).collect();
    // Huit fils : le disque ne va pas plus vite, et la machine reste libre.
    let fils = rayon::ThreadPoolBuilder::new().num_threads(8).build().map_err(|e| e.to_string())?;
    let sols: Vec<Vec<Sol>> = fils.install(|| morceaux.par_iter().map(|&(v, i)| {
        let mut l = terrain.loupe();
        voies[v].p[i..(i + 512).min(voies[v].p.len())].iter().map(|p| lire_sol(&mut l, *p)).collect()
    }).collect());
    let mut poses: Vec<Pose> = voies.iter().map(|t| Pose { p: t.p.clone(), sol: Vec::with_capacity(t.p.len()), y: vec![], mode: vec![], gares: vec![] }).collect();
    for ((v, _), s) in morceaux.iter().zip(sols) {
        poses[*v].sol.extend(s);
    }
    for (k, (v, i, _)) in gares.iter().enumerate() {
        poses[*v].gares.push((*i, k as u32));
    }
    dit(format!("le terrain : {} points", poses.iter().map(|p| p.sol.len()).sum::<usize>()));

    // Les profils, les grandes voies d'abord : les autres s'y raccordent.
    let mut poses_faites: Vec<bool> = vec![false; voies.len()];
    let mut raides = Vec::new();
    for v in 0..voies.len() {
        let n = poses[v].p.len();
        let faites = &poses_faites;
        let mut touches: Vec<(usize, f64)> = Vec::new();
        for i in 0..n {
            if let Some((_, w, j)) = semis.plus_pres(poses[v].p[i], if i == 0 || i == n - 1 { 15.0 } else { 9.0 }, |w, _| w as usize != v && faites[w as usize]) {
                touches.push((i, poses[w as usize].y[j as usize]));
            }
        }
        let grande: Vec<(usize, usize)> = poses[v].gares.iter().map(|(i, g)| (*i, if gares[*g as usize].2.grande { 6 } else { 3 })).collect();
        let (y, mode, pente) = poser(&poses[v].p, &poses[v].sol, &grande, &touches, voies[v].pente, voies[v].allure, &voies[v].pays == b"US");
        raides.push(pente);
        (poses[v].y, poses[v].mode) = (y, mode);
        poses_faites[v] = true;
    }
    let mut par: HashMap<([u8; 2], u8), f64> = HashMap::new();
    for (t, p) in voies.iter().zip(&poses) {
        for m in &p.mode {
            *par.entry((t.pays, *m as u8)).or_default() += PAS / 1000.0;
        }
    }
    let mut par: Vec<_> = par.into_iter().collect();
    par.sort_by_key(|p| p.0);
    for ((p, m), l) in par {
        dit(format!("{} {} : {l:.0} km", String::from_utf8_lossy(&p), ["au sol", "en tunnel", "sur un pont"][m as usize]));
    }
    let ecarts: Vec<f64> = poses.iter().flat_map(|p| p.gares.iter().map(move |(i, _)| (p.y[*i] - p.sol[*i].y as f64).abs())).collect();
    dit(format!("gares a plus de 6 m du sol : {} ; ponts de plus de 60 m : {:.1} km", ecarts.iter().filter(|e| **e > 6.0).count(), poses.iter().flat_map(|p| p.y.iter().zip(&p.sol)).filter(|(y, s)| **y - s.y as f64 > 60.0).count() as f64 * PAS / 1000.0));

    // Les plus grands ouvrages, pour les regarder.
    let mut grands: Vec<(usize, f64, String)> = Vec::new();
    for (t, p) in voies.iter().zip(&poses) {
        let mut k = 0;
        while k < p.y.len() {
            let haut = |i: usize| p.y[i] - p.sol[i].y as f64;
            let mut m = k;
            while m < p.y.len() && haut(m) > 40.0 {
                m += 1;
            }
            if m > k {
                let i = (k..m).max_by(|a, b| haut(*a).total_cmp(&haut(*b))).unwrap();
                let (la, lo) = globe::latlon(p.p[i].normalize());
                grands.push((m - k, haut(i), format!("{la:.4} {lo:.4} {}", t.nom)));
            }
            k = m + 1;
        }
    }
    grands.sort_by_key(|g| std::cmp::Reverse(g.0));
    for (l, h, ou) in grands.iter().take(12) {
        dit(format!("  pont de {} m, haut de {h:.0} m : {ou}", *l as f64 * PAS));
    }

    // Le cote ou poser le batiment de chaque gare.
    let cotes: Vec<i8> = fils.install(|| gares.par_iter().map(|(v, i, _)| {
        let (p, mut l) = (&poses[*v], terrain.loupe());
        if p.mode[*i] != Mode::Sol {
            return 0;
        }
        let (c, haut) = (cap(&p.p, *i), p.p[*i].normalize());
        let droite = c.cross(haut).normalize();
        let mut m: Option<(f64, i8)> = None;
        for cote in [1i8, -1] {
            let mut pire: f64 = 0.0;
            for (a, b) in [(0.0, 11.0), (-9.0, 11.0), (9.0, 11.0), (0.0, 17.0), (-9.0, 21.0), (9.0, 21.0)] {
                let q = p.p[*i] + c * a + droite * b * cote as f64;
                let s = lire_sol(&mut l, q);
                pire = pire.max(if s.eau || semis.plus_pres(q, 11.0, |w, _| w as usize != *v).is_some() { 99.0 } else { (s.y as f64 - p.y[*i]).abs() });
            }
            if pire <= 6.0 && m.is_none_or(|m| pire < m.0) {
                m = Some((pire, cote));
            }
        }
        m.map_or(0, |m| m.1)
    }).collect());
    dit(format!("{} gares ont la place d'un batiment", cotes.iter().filter(|c| **c != 0).count()));

    // Le reseau, en peu de points.
    let mut r = Reseau::default();
    let reduits: Vec<Vec<usize>> = poses.par_iter().map(reduire).collect();
    let mut places: Vec<Vec<f64>> = Vec::new();
    for ((t, p), garde) in voies.iter().zip(&poses).zip(&reduits) {
        let de = r.points.len() as u32;
        let (mut s, mut avant): (f64, Option<DVec3>) = (0.0, None);
        let mut ici = vec![0.0; p.p.len()];
        let mut dernier = 0;
        for &i in garde {
            let (la, lo) = globe::latlon(p.p[i].normalize());
            let mut q = Point { la: (la * FIN).round() as i32, lo: (lo * FIN).round() as i32, y: (p.y[i] * HAUT).round() as i16, mode: p.mode[i], s: 0.0 };
            let d = q.direction();
            let avant_s = s;
            s += avant.map_or(0.0, |a: DVec3| a.distance(d) * globe::RAYON);
            avant = Some(d);
            q.s = s as f32;
            for k in dernier..=i {
                ici[k] = avant_s + (s - avant_s) * if i > dernier { (k - dernier) as f64 / (i - dernier) as f64 } else { 1.0 };
            }
            dernier = i;
            r.points.push(q);
        }
        places.push(ici);
        r.voies.push(Voie { de, a: r.points.len() as u32, pays: t.pays });
    }
    for ((v, i, g), cote) in gares.into_iter().zip(cotes) {
        r.gares.push(Gare { s: places[v][i] as f32, cote, ..g });
    }
    r.lignes = tracer_lignes(&voies, &poses, &places, &r, &semis, &raides);
    let sans = (0..r.gares.len() as u32).filter(|g| !r.lignes.iter().any(|l| l.arrets.iter().any(|a| a.1 == *g))).count();
    dit(format!("{} lignes, {:.0} km ; {sans} gares sans train", r.lignes.len(), r.lignes.iter().map(|l| l.long()).sum::<f64>() / 1000.0));
    let brut = r.ecrire();
    let z = miniz_oxide::deflate::compress_to_vec(&brut, 9);
    dit(format!("{} points, {} octets, {} serres", r.points.len(), brut.len(), z.len()));
    let relu = Reseau::lire(&brut).ok_or("le fichier ne se relit pas")?;
    if relu.points.len() != r.points.len() || relu.points.iter().zip(&r.points).any(|(a, b)| (a.la, a.lo, a.y, a.mode) != (b.la, b.lo, b.y, b.mode) || (a.s - b.s).abs() > 0.5) || relu.gares != r.gares {
        return Err("le fichier ne se relit pas pareil".into());
    }
    std::fs::write(sortie, z).map_err(|e| format!("{sortie} : {e}"))
}

/// Le profil d'une voie, ce qui la porte, et sa plus forte pente.
fn poser(p: &[DVec3], sol: &[Sol], gares: &[(usize, usize)], touches: &[(usize, f64)], pente_max: f64, allure: u8, usa: bool) -> (Vec<f64>, Vec<Mode>, f64) {
    let n = p.len();
    let sous: Vec<bool> = p.iter().zip(sol).map(|(p, s)| s.eau && {
        let (la, lo) = globe::latlon(p.normalize());
        SOUS_L_EAU.iter().any(|b| la >= b[0] && la <= b[1] && lo >= b[2] && lo <= b[3])
    }).collect();
    // Le relief fin n'est pas l'affaire d'un train : la mediane de cinquante metres.
    let h: Vec<f64> = (0..n).map(|i| {
        let mut v: Vec<f64> = (i.saturating_sub(2)..=(i + 2).min(n - 1)).map(|k| if sous[k] { sol[k].fond as f64 - 12.0 } else if sol[k].eau { sol[k].y as f64 + 4.0 } else { sol[k].y as f64 }).collect();
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    }).collect();
    let mut pente = vec![if allure == 2 { 0.03 } else { 0.028 }; n];
    let plats: Vec<(usize, usize)> = gares.iter().map(|(i, d)| (i.saturating_sub(*d), (i + d).min(n - 1))).collect();
    let mut voulus: Vec<Voulu> = h.iter().zip(sol).zip(&sous).map(|((y, s), t)| Voulu { y: *y, dessous: if s.eau && !t { 4 } else { 1 }, dessus: 2 }).collect();
    for (i, _) in gares {
        voulus[*i] = Voulu { y: h[*i], dessous: 60, dessus: 60 };
    }
    // Les ravins de moins de quatre cents metres ne comptent pas, jusqu'a cinquante metres de creux : un pont les passe.
    let fenetre = |v: &[f64], f: fn(f64, f64) -> f64| -> Vec<f64> { (0..n).map(|i| v[i.saturating_sub(20)..=(i + 20).min(n - 1)].iter().copied().reduce(f).unwrap()).collect() };
    let comblee: Vec<f64> = fenetre(&fenetre(&h, f64::max), f64::min).iter().zip(&h).map(|(c, h)| c.min(h + 50.0)).collect();
    let mut fixes: Vec<(usize, f64)> = Vec::new();
    let mut y = Vec::new();
    for tour in 0..9 {
        let mut g = pente.clone();
        for (a, b) in &plats {
            g[*a..*b].fill(0.0);
        }
        let mut v = voulus.clone();
        // Une montagne ne tire pas la voie vers le haut : on passe dessous, a la hauteur des vallees que cette pente relie.
        let mut plafond = comblee.clone();
        for i in 1..n {
            plafond[i] = plafond[i].min(plafond[i - 1] + pente[i - 1] * PAS);
        }
        for i in (0..n - 1).rev() {
            plafond[i] = plafond[i].min(plafond[i + 1] + pente[i] * PAS);
        }
        for (v, c) in v.iter_mut().zip(&plafond) {
            v.y = v.y.min(c + 10.0);
        }
        for (i, _) in gares {
            v[*i].y = h[*i];
        }
        for (i, y) in &fixes {
            v[*i] = Voulu { y: *y, dessous: 400, dessus: 400 };
        }
        y = profil(&v, &g);
        // Une autre voie : a la meme hauteur qu'elle, ou bien au-dessus ou au-dessous.
        let mut change = false;
        for (i, z) in touches {
            let e = (y[*i] - z).abs();
            if e > 0.3 && (e < 9.0 || *i < 2 || *i + 3 > n) && !fixes.contains(&(*i, *z)) {
                fixes.push((*i, *z));
                change = true;
            }
        }
        let mut elargir = |a: usize, b: usize, max: f64| {
            for k in a..=b.min(n - 1) {
                if pente[k] < max {
                    pente[k] = (pente[k] * 1.55).min(max);
                    change = true;
                }
            }
        };
        if tour < 8 {
            for (i, _) in gares {
                if (y[*i] - h[*i]).abs() > 4.0 {
                    elargir(i.saturating_sub(180), i + 180, pente_max);
                }
            }
            for (i, z) in &fixes {
                if (y[*i] - z).abs() > 0.5 {
                    elargir(i.saturating_sub(120), i + 120, pente_max.max(0.09));
                }
            }
            // Un tres long pont au-dessus d'une vallee : la voie y descend.
            let mut k = 0;
            while k < n {
                let mut m = k;
                while m < n && y[m] - h[m] > 22.0 {
                    m += 1;
                }
                if m - k > 45 {
                    elargir(k.saturating_sub(60), m + 60, pente_max.min(0.09));
                }
                k = m + 1;
            }
            // Aux Etats-Unis, un tunnel de plus d'un kilometre est rarissime : la voie grimpe d'abord tant qu'elle peut.
            let mut k = 0;
            while usa && k < n {
                let mut m = k;
                while m < n && h[m] - y[m] > 7.0 {
                    m += 1;
                }
                if (m - k) as f64 * PAS > 1000.0 {
                    elargir(k.saturating_sub(300), m + 300, if allure == 0 { pente_max } else { 0.045 });
                }
                k = m + 1;
            }
        }
        if !change {
            break;
        }
    }
    let mut mode = vec![Mode::Sol; n];
    // De combien le sol depasse la voie : le vrai sol sous un pont, le bon sens sous un tunnel.
    let mut ici = Mode::Sol;
    for i in 0..n {
        let e = h[i] - y[i];
        let eau = sol[i].eau && !sous[i];
        ici = if sous[i] || e >= if ici == Mode::Tunnel { 7.0 } else { 9.5 } {
            Mode::Tunnel
        } else if eau || -e >= if ici == Mode::Pont { 3.5 } else { 6.0 } {
            Mode::Pont
        } else {
            Mode::Sol
        };
        mode[i] = ici;
    }
    // Ni tunnel ni pont de quelques metres, ni jour entre deux tunnels.
    for (quoi, court) in [(Mode::Sol, 3), (Mode::Tunnel, 4)] {
        let mut k = 0;
        while k < n {
            let mut m = k;
            while m < n && mode[m] == mode[k] {
                m += 1;
            }
            let voisins = (k > 0).then(|| mode[k - 1]).into_iter().chain((m < n).then(|| mode[m])).collect::<Vec<_>>();
            if mode[k] == quoi && m - k < court && voisins.len() == 2 && voisins[0] == voisins[1] {
                mode[k..m].fill(voisins[0]);
            }
            k = m;
        }
    }
    let raide = y.windows(2).map(|w| (w[1] - w[0]).abs() / PAS).fold(0.0, f64::max);
    (y, mode, raide)
}

/// Les points a garder : la ligne droite s'ecarte de moins de soixante centimetres des autres.
fn reduire(p: &Pose) -> Vec<usize> {
    let n = p.p.len();
    let bloc = (LONG / PAS) as usize - 5;
    let mut fixes: Vec<usize> = (0..n).step_by(bloc).chain([n - 1]).collect();
    fixes.extend((1..n).filter(|i| p.mode[*i] != p.mode[*i - 1]));
    fixes.sort_unstable();
    fixes.dedup();
    let mut garde = vec![false; n];
    let mut pile: Vec<(usize, usize)> = fixes.windows(2).map(|w| (w[0], w[1])).collect();
    fixes.iter().for_each(|i| garde[*i] = true);
    while let Some((a, b)) = pile.pop() {
        let (d, dy) = (p.p[b] - p.p[a], p.y[b] - p.y[a]);
        let m = (a + 1..b).map(|i| {
            let t = ((p.p[i] - p.p[a]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            (p.p[i].distance(p.p[a] + d * t).max((p.y[i] - p.y[a] - dy * t).abs()), i)
        }).max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((e, i)) = m.filter(|m| m.0 > 0.6) {
            let _ = e;
            garde[i] = true;
            pile.extend([(a, i), (i, b)]);
        }
    }
    (0..n).filter(|i| garde[*i]).collect()
}

/// Ce que suivent les trains : chaque voie, et de quoi rejoindre une gare a chaque bout.
fn tracer_lignes(voies: &[Trace], poses: &[Pose], places: &[Vec<f64>], r: &Reseau, semis: &Semis, raides: &[f64]) -> Vec<Ligne> {
    let mut arrets: Vec<Vec<(f64, u32)>> = vec![vec![]; voies.len()];
    for (g, x) in r.gares.iter().enumerate() {
        arrets[x.voie as usize].push((x.s as f64, g as u32));
    }
    arrets.iter_mut().for_each(|a| a.sort_by(|x, y| x.0.total_cmp(&y.0)));
    let fin = |v: usize| places[v][places[v].len() - 1];
    // De ce bout, la suite jusqu'a une gare : des bouts de voies.
    let prolonger = |v: usize, bout: bool, droit_min: f64, mut reste: f64| -> Option<Vec<(u32, f32, f32)>> {
        let mut o = Vec::new();
        let (mut v, mut i, mut c) = {
            let p = &poses[v].p;
            let i = if bout { p.len() - 1 } else { 0 };
            (v, i, cap(p, i) * if bout { 1.0 } else { -1.0 })
        };
        for _ in 0..12 {
            // La voie que l'on touche, dans le sens le plus droit.
            let mut m: Option<(f64, usize, usize, bool)> = None;
            semis.pres(poses[v].p[i], 15.9, |d, w, j| {
                let (w, j) = (w as usize, j as usize);
                if w == v {
                    return;
                }
                let q = &poses[w].p;
                for avant in [true, false] {
                    if avant && j + 3 >= q.len() || !avant && j < 3 {
                        continue;
                    }
                    let droit = (cap(q, j) * if avant { 1.0 } else { -1.0 }).dot(c);
                    let note = droit - d / 60.0;
                    if droit > droit_min && m.is_none_or(|m| note > m.0) {
                        m = Some((note, w, j, avant));
                    }
                }
            });
            let (_, w, j, avant) = m?;
            let s = places[w][j];
            // La premiere gare dans ce sens.
            let g = if avant { arrets[w].iter().find(|a| a.0 > s + 20.0) } else { arrets[w].iter().rev().find(|a| a.0 < s - 20.0) };
            if let Some(g) = g.filter(|g| (g.0 - s).abs() < reste) {
                o.push((w as u32, s as f32, g.0 as f32));
                return Some(o);
            }
            let but = if avant { fin(w) } else { 0.0 };
            reste -= (but - s).abs();
            if g.is_some() || reste <= 0.0 {
                return None;
            }
            o.push((w as u32, s as f32, but as f32));
            i = if avant { poses[w].p.len() - 1 } else { 0 };
            c = cap(&poses[w].p, i) * if avant { 1.0 } else { -1.0 };
            v = w;
        }
        None
    };
    let mut out: Vec<Ligne> = Vec::new();
    // D'abord sans detour ; puis, pour les gares ou rien ne passe, de plus loin et par des coudes plus serres.
    let mut servies = std::collections::HashSet::new();
    for (v, (droit, loin)) in (0..voies.len()).map(|v| (v, (0.3, 60_000.0))).chain((0..voies.len()).map(|v| (v, (-0.35, 500_000.0)))) {
        let siens = &arrets[v];
        if droit < 0.0 && siens.iter().all(|a| servies.contains(&a.1)) {
            continue;
        }
        let (premier, dernier) = (siens.first().map(|a| a.0), siens.last().map(|a| a.0));
        let avant = prolonger(v, false, droit, loin);
        let apres = prolonger(v, true, droit, loin);
        let (Some(de), Some(a)) = (if avant.is_some() { Some(0.0) } else { premier }, if apres.is_some() { Some(fin(v)) } else { dernier }) else { continue };
        if a - de < 200.0 {
            continue;
        }
        let mut bouts: Vec<(u32, f32, f32)> = avant.unwrap_or_default().into_iter().rev().map(|(v, x, y)| (v, y, x)).collect();
        bouts.push((v as u32, de as f32, a as f32));
        bouts.extend(apres.unwrap_or_default());
        bouts.retain(|b| (b.1 - b.2).abs() > 1.0);
        let mut cumul = vec![0.0];
        for b in &bouts {
            cumul.push(cumul[cumul.len() - 1] + (b.2 as f64 - b.1 as f64).abs());
        }
        let mut l = Ligne { allure: if raides[v] > 0.1 { 0 } else { voies[v].allure.max(1) }, bouts, cumul, arrets: vec![] };
        for (k, b) in l.bouts.iter().enumerate() {
            let (bas, haut) = (b.1.min(b.2) as f64 - 0.5, b.1.max(b.2) as f64 + 0.5);
            l.arrets.extend(arrets[b.0 as usize].iter().filter(|a| a.0 >= bas && a.0 <= haut).map(|a| (l.cumul[k] + (a.0 - b.1 as f64).abs(), a.1)));
        }
        l.arrets.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.arrets.dedup_by(|a, b| a.1 == b.1);
        if l.arrets.len() >= 2 {
            servies.extend(l.arrets.iter().map(|a| a.1));
            out.push(l);
        }
    }
    out
}
