//! Une machine que rien ne fixe : elle roule, flotte, vole ou tombe. Rien ne dit ce qu'elle est : une roue est ce qui est rond et
//! tourne, une aile ce qui est mince et que le vent prend, une coque ce que l'eau ne remplit pas. Tout se lit de ses pieces.
//!
//! - `corps` : la mecanique du chassis et de ce qui tourne dessus ;
//! - `sol` : ce qui touche le sol, sa prise, son roulement ;
//! - `flot` : ce que l'air et l'eau lui font quand il y bouge ;
//! - `coque` : ce qui flotte, ce qui s'envole a l'air chaud, les vagues ;
//!
//! Sa machine (courants, chaleur, fluides, aimants) continue de vivre dans sa propre grille : elle dit a chaque rotor le couple
//! qu'il recoit, et l'engin lui rend la vitesse qu'il a prise.
use crate::geometrie::*;
use crate::machine::*;
use crate::matieres::{Matiere, Nature};
use crate::plan::{cube, milieu, pave, pave3, place, Forme, Liaison, CASES, N};
use crate::unites::*;
use std::collections::BTreeMap;

pub mod casse;
pub mod coque;
pub mod corps;
pub mod flot;
pub mod sol;

use corps::*;
use casse::Carcasse;
pub use coque::Coque;
pub use flot::Flot;
use flot::Courant;
pub use sol::{Boite, Pente, Sol};
use sol::*;

/// L'eau a la verticale d'un point : la hauteur de sa surface, son courant.
#[derive(Clone, Copy, Debug)]
pub struct Nappe {
    pub haut: f64,
    pub courant: V3,
    pub densite: f64,
    pub temperature: f64,
}

/// Le monde ou il va : des points en metres, Y vers le haut.
pub trait Monde {
    /// L'air qu'il y a la.
    fn air(&self, p: V3) -> Milieu;
    fn nappe(&self, _: V3) -> Option<Nappe> {
        None
    }
    /// Ce que la pesanteur donne la (m/s2).
    fn pesanteur(&self, _: V3) -> V3 {
        [0.0, -G, 0.0]
    }
    /// La rotation du repere (rad/s) : celle de la Terre.
    fn tour(&self) -> V3 {
        [0.0; 3]
    }
    /// Les blocs qui touchent cette boite.
    fn boites(&self, min: V3, max: V3, l: &mut Vec<Boite>);
    /// Le sol naturel a la verticale de ce point, s'il y en a tout pres.
    fn pente(&self, _: V3) -> Option<Pente> {
        None
    }
}

/// Ce qu'une main ou un pied fait d'un rotor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geste {
    /// Le tient a cet angle (radians depuis le repos).
    Tient(f64),
    /// Le tourne, dans ce sens : une manivelle, des pedales.
    Tourne(f64),
}

/// La force d'un bras sur ce qu'il tient (N), au bout de ce qui tourne ou a un metre et demi au plus ; le couple de deux jambes sur
/// des pedales (N m) : elles donnent au mieux trois cents watts, et ne suivent plus au-dela de vingt radians par seconde.
pub const MAIN: f64 = 200.0;
pub const JAMBES: f64 = 60.0;
const VIVE: f64 = 20.0;

/// Le pas de la mecanique (s).
const PAS: f64 = 0.004;

/// Un choc : la piece ou le bloc qui l'a pris, et l'energie (J).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choc {
    pub ou: P3,
    pub energie: f64,
}

/// Une chose posee sur l'engin qui n'est pas une piece : une batterie, un panneau, une lampe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lest {
    pub kg: f64,
}

pub struct Engin {
    pub machine: Machine,
    pub lests: BTreeMap<P3, Lest>,
    pub vie: Mouvement,
    /// Ce qui s'en est separe, et ce qui en est tombe, depuis qu'on ne l'a demande.
    pub debris: Vec<Engin>,
    pub tombes: Vec<Tombe>,
}

/// Une piece arrachee : sa place dans la grille, puis dans le monde, et sa vitesse. Ecrasee, ou d'un seul morceau ?
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tombe {
    pub ou: P3,
    pub place: V3,
    pub vitesse: V3,
    pub entiere: bool,
}

/// Tout ce qui bouge de lui.
#[derive(Default)]
pub struct Mouvement {
    pub corps: Corps,
    /// Les pieces puis les autres blocs, leur masse, et le groupe dont ils sont.
    pub ordre: Vec<P3>,
    pub masses: Vec<Inertie>,
    pub membre: Vec<usize>,
    pub roues: Vec<Roue>,
    pub coins: Vec<Coin>,
    /// Ceux qu'il porte : ou (dans la grille), et leur poids (kg).
    pub passagers: Vec<(V3, f64)>,
    pub gestes: Vec<(P3, Geste)>,
    /// Ce qui le pousse du dehors : ou (dans la grille), et la force (N, dans le monde). Une epaule, une corde.
    pub pousses: Vec<(V3, V3)>,
    /// De chaque rotor : la longueur sur laquelle on le tient (m).
    bras: Vec<f64>,
    pub chocs: Vec<Choc>,
    /// Ses appuis du dernier pas, et ce que chacun porte (N, dans les axes du chassis).
    pub appuis: Vec<(Appui, V3)>,
    butees: Vec<Option<(f64, f64)>>,
    carcasse: Vec<Inertie>,
    /// Ce que porte chaque palier (N, dans les axes du chassis).
    portes: Vec<V3>,
    elans: BTreeMap<u64, [f64; 4]>,
    /// Ce que le dehors a donne a chaque bloc depuis le debut du battement (N s, N m s, autour de l'origine du chassis).
    recus: Vec<V6>,
    rayon: f64,
    pub flot: Flot,
    pub coque: Coque,
    pub repos: f64,
    /// Ce que tient son chassis, ce qui vient de s'y ecraser, et la part de sa force que le plus charge de ses joints a portee.
    tenue: Carcasse,
    brises: Vec<usize>,
    pub effort: f64,
    /// Ce qu'il porte sans que ce soit de lui : des gens, de l'eau, de l'air chaud (kg).
    points: Vec<(V3, f64)>,
}

impl Engin {
    /// Detache ces pieces du monde : le coin de leur grille y est a `ou`, tourne de `q`. `chassis` : une piece de ce qui porte
    /// tout ; sans elle, le groupe le plus lourd.
    pub fn neuf(mut machine: Machine, lests: BTreeMap<P3, Lest>, chassis: Option<P3>, ou: V3, q: Q) -> Engin {
        machine.libre = Some(chassis.unwrap_or([i32::MIN; 3]));
        machine.secouer();
        let mut e = Engin { machine, lests, vie: Mouvement::default(), debris: Vec::new(), tombes: Vec::new() };
        e.refaire(ou, q, [0.0; 6]);
        e
    }

    /// Relit ses pieces : sa grille est a `ou`, tournee de `q`, au mouvement `v` (celui du coin de la grille, dans ses axes).
    pub fn refaire(&mut self, ou: V3, q: Q, v: V6) {
        let _e = self.machine.echelle();
        self.machine.prete(&Nulle);
        let rotor_de = self.machine.rotor_de().to_vec();
        let pieces: Vec<P3> = self.machine.pieces.keys().copied().collect();
        let mut m = Mouvement { passagers: std::mem::take(&mut self.vie.passagers), gestes: std::mem::take(&mut self.vie.gestes), chocs: std::mem::take(&mut self.vie.chocs), effort: self.vie.effort, ..Default::default() };
        for (k, p) in pieces.iter().enumerate() {
            m.ordre.push(*p);
            m.masses.push(peser(*p, &self.machine.pieces[p]));
            m.membre.push(rotor_de[k].map_or(0, |r| r + 1));
        }
        // Une batterie est du groupe de la piece qu'elle touche.
        let mut reste: Vec<(P3, Lest)> = self.lests.iter().map(|(p, l)| (*p, *l)).collect();
        while !reste.is_empty() {
            let voisin = |p: P3, m: &Mouvement| (0..m.ordre.len()).find(|k| (0..3).map(|i| (m.ordre[*k][i] - p[i]).abs()).sum::<i32>() == 1).map(|k| m.membre[k]);
            let k = (0..reste.len()).find(|k| voisin(reste[*k].0, &m).is_some()).unwrap_or(0);
            let (p, l) = reste.remove(k);
            let g = voisin(p, &m).unwrap_or(0);
            m.ordre.push(p);
            m.masses.push(Inertie::boite(l.kg, au_milieu(p), [0.9 * pave(); 3]));
            m.membre.push(g);
        }
        let mut membres = vec![Membre::default()];
        for r in &self.machine.rotors {
            membres.push(Membre { porteur: r.porteur.map_or(0, |p| p + 1), axe: axe(r.axe), centre: r.centre, inertie: Inertie::default() });
        }
        for (i, g) in m.masses.iter().zip(&m.membre) {
            membres[*g].inertie.ajoute(i);
        }
        m.carcasse = membres.iter().map(|x| x.inertie).collect();
        let mut tout = Inertie::default();
        m.carcasse.iter().for_each(|i| tout.ajoute(i));
        // Tout se compte autour du centre de gravite.
        let o = tout.centre;
        m.butees = self.machine.rotors.iter().map(|r| r.butees).collect();
        m.portes = vec![[0.0; 3]; self.machine.rotors.len()];
        m.recus = vec![[0.0; 6]; m.ordre.len()];
        m.rayon = m.ordre.iter().map(|p| norme(moins(au_milieu(p), o)) + 0.87 * pave()).fold(0.0, f64::max);
        let mut c = Corps::neuf(membres, o, plus(ou, par(&matrice(q), o)), q);
        let (w, u) = coupe(&v);
        c.v = joint(w, plus(u, vectoriel(w, o)));
        m.bras = self.machine.rotors.iter().map(|r| r.rayon.clamp(0.2 * pave(), 1.5)).collect();
        for (k, r) in self.machine.rotors.iter().enumerate() {
            c.vitesses[k] = r.vitesse;
            c.angles[k] = match r.butees {
                // Un levier garde son angle, et non son angle a un tour pres.
                Some(_) => (r.angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI,
                None => r.angle,
            };
        }
        c.placer();
        m.corps = c;
        toucher(&self.machine, &self.lests, &mut m);
        m.tenue = Carcasse::lire(&self.machine, &m);
        m.flot = Flot::lire(&self.machine, &self.lests.keys().copied().collect::<Vec<_>>(), &m);
        m.coque = Coque::lire(&self.machine, &m);
        // Ce que ses cales et ses poches tenaient y reste.
        for (a, b) in m.coque.cales.iter_mut().zip(&self.vie.coque.cales) {
            a.eau = b.eau.min(1000.0 * a.volume);
        }
        for (a, b) in m.coque.poches.iter_mut().zip(&self.vie.coque.poches) {
            a.temperature = b.temperature;
            if a.etoffe > 0.0 {
                a.plein = b.part().min(1.0) * a.volume;
            }
        }
        for (k, r) in self.machine.rotors.iter_mut().enumerate() {
            r.inertie = m.corps.inertie_vue(k + 1);
        }
        self.vie = m;
    }

    /// Ou est le coin de sa grille, et son mouvement : de quoi le refaire a l'identique.
    pub fn grille(&self) -> (V3, Q, V6) {
        let c = &self.vie.corps;
        let o = c.origine;
        let (w, u) = coupe(&c.v);
        (moins(c.ou, par(&matrice(c.q), o)), c.q, joint(w, moins(u, vectoriel(w, o))))
    }
    /// Un point de sa grille (sur le chassis), dans le monde.
    pub fn monde(&self, p: V3) -> V3 {
        self.vie.corps.monde(moins(p, self.vie.corps.origine))
    }
    /// Sa vitesse, dans le monde.
    pub fn vitesse(&self) -> V3 {
        let c = &self.vie.corps;
        par(&matrice(c.q), coupe(&c.v).1)
    }
    /// Une soufflerie : la force et le moment, autour de son centre de gravite et dans les axes de sa grille, que ce vent lui donne.
    pub fn soufflerie(&mut self, vent: V3, densite: f64) -> V6 {
        self.soufflerie_qui_tourne(vent, [0.0; 3], densite)
    }
    /// La meme ; il y tourne sur lui-meme (rad/s).
    pub fn soufflerie_qui_tourne(&mut self, vent: V3, tour: V3, densite: f64) -> V6 {
        let l = self.soufflerie_par_bloc(vent, tour, densite);
        let (w, f) = coupe(&l.iter().fold([0.0; 6], |a, b| std::array::from_fn(|k| a[k] + b.1[k])));
        joint(moins(w, vectoriel(self.vie.corps.gravite(), f)), f)
    }
    /// Ce que recoit chaque bloc, autour de l'origine du chassis.
    pub fn soufflerie_par_bloc(&mut self, vent: V3, tour: V3, densite: f64) -> Vec<(P3, V6)> {
        let _e = self.machine.echelle();
        let mut l = vec![[0.0; 6]; self.vie.ordre.len()];
        let c = &mut self.vie.corps;
        c.placer();
        let (v, w) = (c.v, c.vitesses.clone());
        c.v = joint(tour, fois(vectoriel(tour, c.gravite()), -1.0));
        self.vie.flot.relacher();
        self.vie.flot.pousser(&self.vie.corps, Courant { v: vent, rho: densite, nu: if densite > 100.0 { 1.1e-6 } else { 1.5e-5 * 1.2 / densite } }, None, [0.0, 1.0, 0.0], &|_| false, &mut l, 0.0);
        (self.vie.corps.v, self.vie.corps.vitesses) = (v, w);
        self.vie.ordre.iter().copied().zip(l).collect()
    }
    pub fn masse(&self) -> f64 {
        self.vie.corps.masse()
    }

    /// Fait passer `dt` secondes.
    pub fn avancer(&mut self, dt: f64, monde: &dyn Monde) {
        let _e = self.machine.echelle();
        let vu = Vu::de(&self.vie.corps, monde);
        let avant = self.machine.reliee;
        self.machine.prete(&vu);
        if self.machine.reliee != avant {
            // Une piece a cede, un moteur s'est eteint : sa forme n'est plus la meme.
            self.trier();
            if self.machine.pieces.is_empty() {
                return;
            }
        }
        let vu = Vu::de(&self.vie.corps, monde);
        let (debut, g) = (self.vie.corps.v, retour(&vu.r, monde.pesanteur(self.vie.corps.ou)));
        self.vie.commencer(&self.machine, monde.air(self.vie.corps.ou).densite);
        let chaleurs = std::mem::take(&mut self.machine.fluides.chaleurs);
        let mut porte = Porte { m: &mut self.vie, monde, autour: Blocs::default(), proches: Vec::new(), pente: false, air: Milieu::default(), nappe: None };
        porte.regarder(&chaleurs, dt);
        self.machine.avancer_avec(dt, &vu, Some(&mut porte));
        for e in &self.machine.evenements {
            // Une chambre qui creve, une roue qui eclate ne sont plus la.
            if let Evenement::Creve { ou, .. } | Evenement::Eclate { ou } = e {
                self.vie.brises.extend(self.vie.ordre.iter().position(|p| p == ou));
            }
        }
        if self.ceder(debut, g, dt) {
            self.trier();
        }
    }
}

/// Le dehors d'une machine qu'on relie sans qu'elle soit nulle part.
struct Nulle;
impl Dehors for Nulle {
    fn milieu(&self, _: P3) -> Milieu {
        Milieu::default()
    }
    fn solide(&self, _: P3) -> bool {
        false
    }
}

/// Ce que la machine voit du monde, depuis sa grille qui bouge.
struct Vu<'a> {
    monde: &'a dyn Monde,
    r: M3,
    coin: V3,
    w: V3,
    u: V3,
}
impl<'a> Vu<'a> {
    fn de(c: &Corps, monde: &'a dyn Monde) -> Vu<'a> {
        let r = matrice(c.q);
        let (w, u) = coupe(&c.v);
        Vu { monde, r, coin: moins(c.ou, par(&r, c.origine)), w, u: moins(u, vectoriel(w, c.origine)) }
    }
    fn en(&self, p: P3) -> (V3, V3) {
        let c = au_milieu(p);
        (plus(self.coin, par(&self.r, c)), plus(self.u, vectoriel(self.w, c)))
    }
}
impl Dehors for Vu<'_> {
    fn milieu(&self, p: P3) -> Milieu {
        let (ou, v) = self.en(p);
        if let Some(n) = self.monde.nappe(ou).filter(|n| n.haut > ou[1]) {
            let air = self.monde.air(ou);
            return Milieu { temperature: n.temperature, vitesse: moins(retour(&self.r, n.courant), v), densite: n.densite, pression: air.pression + n.densite * G * (n.haut - ou[1]), oxygene: false };
        }
        let mut m = self.monde.air(ou);
        m.vitesse = moins(retour(&self.r, m.vitesse), v);
        m
    }
    /// Ses creux ne connaissent que l'air : l'eau de la mer, c'est sa coque qui s'en occupe.
    fn bain(&self, p: P3) -> Milieu {
        self.monde.air(self.en(p).0)
    }
    fn solide(&self, _: P3) -> bool {
        false
    }
}

/// La masse d'une piece posee la, son centre et son inertie, case par case.
fn peser(ou: P3, p: &Posee) -> Inertie {
    let t = tour(p.tour);
    let base = au_milieu(ou);
    let (mut m, mut c, mut i) = (0.0, [0.0; 3], [[0.0; 3]; 3]);
    let mut points = Vec::new();
    for (k, x) in p.analyse.morceaux.iter().enumerate() {
        if p.casse[k] {
            continue;
        }
        let un = x.masse * p.reste[k] / x.cases.len().max(1) as f64;
        for q in &x.cases {
            let r = tourne(&t, milieu(*q as usize));
            m += un;
            c = plus(c, fois(r, un));
            points.push((r, un));
        }
    }
    let c = fois(c, 1.0 / m.max(1e-9 * pave3()));
    for (r, un) in points {
        let d = moins(r, c);
        let d2 = scalaire(d, d) + cube() * cube() / 6.0;
        for a in 0..3 {
            for b in 0..3 {
                i[a][b] += un * (if a == b { d2 } else { 0.0 } - d[a] * d[b]);
            }
        }
    }
    Inertie { masse: m.max(1e-6 * pave3()), centre: plus(base, c), i }
}

/// Les cases pleines d'une piece, dans la grille : leur milieu, et leur morceau.
fn cases(ou: P3, p: &Posee) -> impl Iterator<Item = (V3, usize)> + '_ {
    let t = tour(p.tour);
    let base = au_milieu(ou);
    p.analyse.cases.iter().enumerate().filter_map(move |(i, m)| {
        let m = (*m as usize).checked_sub(1)?;
        (!p.casse[m]).then(|| (plus(base, tourne(&t, milieu(i))), m))
    })
}

/// Ses roues et ses coins : ce qui est rond et tourne roule, le reste racle.
fn toucher(machine: &Machine, lests: &BTreeMap<P3, Lest>, m: &mut Mouvement) {
    let element: BTreeMap<P3, usize> = m.ordre.iter().enumerate().map(|(k, p)| (*p, k)).collect();
    let mut rond = vec![false; machine.rotors.len() + 1];
    for (n, r) in machine.rotors.iter().enumerate() {
        let (u, v) = ((r.axe + 1) % 3, (r.axe + 2) % 3);
        const TOUR: usize = 48;
        // Par tranche le long de l'axe : jusqu'ou il va dans chaque direction, et de quoi est ce bord.
        let mut tranches: BTreeMap<i32, [(f64, u8, usize); TOUR]> = BTreeMap::new();
        for p in &r.pieces {
            let piece = &machine.pieces[p];
            for (c, k) in cases(*p, piece) {
                let (x, y) = (c[u] - r.centre[u], c[v] - r.centre[v]);
                let d = x.hypot(y);
                let l = tranches.entry((c[r.axe] / cube()).floor() as i32).or_insert([(0.0, 0, 0); TOUR]);
                // Une case pres du moyeu couvre plusieurs directions.
                let large = (0.6 * cube() / d.max(0.5 * cube())).min(3.2);
                let (a, demi) = (y.atan2(x), (large / std::f64::consts::TAU * TOUR as f64).ceil() as i32);
                let milieu = (a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * TOUR as f64) as i32;
                for i in -demi..=demi {
                    let e = &mut l[(milieu + i).rem_euclid(TOUR as i32) as usize];
                    if d > e.0 {
                        *e = (d, piece.analyse.morceaux[k].corps.matiere, element[p]);
                    }
                }
            }
        }
        // Les tranches rondes, de proche en proche.
        let mut roue: Option<(i32, i32, f64, u8, usize)> = None;
        let mut roues = Vec::new();
        for (t, l) in &tranches {
            let (bas, haut) = l.iter().fold((f64::INFINITY, 0.0f64), |a, x| (a.0.min(x.0), a.1.max(x.0)));
            let moyen = l.iter().map(|x| x.0).sum::<f64>() / TOUR as f64 + 0.35 * cube();
            let est = haut - bas < 1.5 * cube() && moyen > 1.5 * cube();
            let bord = l.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            match &mut roue {
                Some(w) if est && w.1 == t - 1 && (moyen - w.2).abs() < 0.7 * cube() => w.1 = *t,
                _ => {
                    roues.extend(roue.take());
                    if est {
                        roue = Some((*t, *t, moyen, bord.1, bord.2));
                    }
                }
            }
        }
        roues.extend(roue);
        let grand = roues.iter().map(|w| w.2).fold(0.0, f64::max);
        // Un essieu mince entre ses roues ne touche rien ; mais une forme qui n'est pas ronde a son bord racle.
        rond[n + 1] = grand > 0.0 && r.rayon < grand + 1.5 * cube();
        for (a, b, rayon, matiere, element) in roues.into_iter().filter(|w| w.2 > 0.5 * grand) {
            let mut centre = r.centre;
            centre[r.axe] = (a + b + 1) as f64 * 0.5 * cube();
            m.roues.push(Roue { membre: n + 1, element, centre, axe: axe(r.axe), rayon, demi: (b - a + 1) as f64 * 0.5 * cube(), matiere });
        }
    }
    // Les coins : de chaque piece, ce qui avance le plus dans chaque direction, si rien ne le couvre.
    let plein = |p: V3| {
        let b = bloc_en(p);
        machine.pieces.get(&b).is_some_and(|q| {
            let c: [usize; 3] = std::array::from_fn(|i| (((p[i] / pave() - b[i] as f64) * N as f64) as usize).min(N - 1));
            q.analyse.cases[vers_piece(&inverse(&tour(q.tour)), c)] != 0
        }) || lests.contains_key(&b)
    };
    let mut vers: Vec<V3> = Vec::new();
    for a in -1..=1 {
        for b in -1..=1 {
            for c in -1..=1 {
                if (a, b, c) != (0, 0, 0) {
                    vers.push([a as f64, b as f64, c as f64]);
                }
            }
        }
    }
    for (k, p) in m.ordre.iter().enumerate() {
        let g = m.membre[k];
        if rond[g] {
            continue;
        }
        let mut pris: Vec<V3> = Vec::new();
        let l: Vec<(V3, u8)> = match machine.pieces.get(p) {
            Some(q) => cases(*p, q).map(|(c, x)| (c, q.analyse.morceaux[x].corps.matiere)).collect(),
            None => vers.iter().filter(|d| d.iter().all(|x| *x != 0.0)).map(|d| (plus(au_milieu(p), fois(*d, 0.47 * pave())), crate::matieres::rang("chene").unwrap_or(0) as u8)).collect(),
        };
        for d in &vers {
            // (Un rien d'ecart entre les axes choisit toujours le meme coin d'une face plate.)
            let e = plus(*d, [0.011 * d[1] + 0.003, 0.007 * d[2] + 0.001, 0.013 * d[0] + 0.002]);
            let Some((c, matiere)) = l.iter().max_by(|a, b| scalaire(a.0, e).total_cmp(&scalaire(b.0, e))) else { continue };
            if (0..3).any(|i| d[i] != 0.0 && plein(plus(*c, fois(axe(i), d[i] * cube())))) {
                continue;
            }
            let ou = plus(*c, fois(*d, 0.5 * cube()));
            if pris.iter().all(|q| norme(moins(*q, ou)) > 0.5 * cube()) {
                pris.push(ou);
                m.coins.push(Coin { membre: g, element: k, ou, matiere: *matiere });
            }
        }
    }
}

struct Porte<'a> {
    m: &'a mut Mouvement,
    monde: &'a dyn Monde,
    autour: Blocs,
    /// Ceux de ses coins qui pourraient toucher quelque chose pendant ce battement.
    proches: Vec<usize>,
    pente: bool,
    air: Milieu,
    nappe: Option<Nappe>,
}

impl Mouvement {
    /// Au debut d'un battement : ses masses, avec ceux et ce qu'il porte.
    fn commencer(&mut self, machine: &Machine, air: f64) {
        // Un propergol s'allege en brulant.
        let mut allege = false;
        for p in machine.moteurs.iter().filter(|m| m.recul > 0.0).flat_map(|m| m.pieces()) {
            if let Some(k) = self.ordre.iter().position(|q| *q == p) {
                self.masses[k] = peser(p, &machine.pieces[&p]);
                allege = true;
            }
        }
        if allege {
            self.carcasse.iter_mut().for_each(|c| *c = Inertie::default());
            for (i, g) in self.masses.iter().zip(&self.membre) {
                self.carcasse[*g].ajoute(i);
            }
        }
        for (x, i) in self.corps.membres.iter_mut().zip(&self.carcasse) {
            x.inertie = *i;
        }
        self.points = self.passagers.clone();
        for (p, kg) in &self.passagers {
            self.corps.membres[0].inertie.ajoute(&Inertie::point(*kg, *p));
        }
        // Ce qui coule et ce qui attend dans ses creux.
        for (ou, p, kg) in machine.fluides.masses(air) {
            if let Some(k) = self.ordre.iter().position(|q| *q == ou) {
                self.corps.membres[self.membre[k]].inertie.ajoute(&Inertie::point(kg, p));
                self.points.push((p, kg));
            }
        }
        self.recus.iter_mut().for_each(|r| *r = [0.0; 6]);
        self.chocs.clear();
        self.corps.placer();
    }
}

impl Porte<'_> {
    /// Ce qu'il y a autour de lui pour ce battement.
    fn regarder(&mut self, chaleurs: &BTreeMap<P3, f64>, dt: f64) {
        let c = &self.m.corps;
        let r = matrice(c.q);
        let v = par(&r, coupe(&c.v).1);
        let marge = 0.3 + 0.5 * G * dt * dt;
        let min: V3 = std::array::from_fn(|k| c.ou[k] - self.m.rayon - marge + (v[k] * dt).min(0.0));
        let max: V3 = std::array::from_fn(|k| c.ou[k] + self.m.rayon + marge + (v[k] * dt).max(0.0));
        self.air = self.monde.air(c.ou);
        self.nappe = self.monde.nappe(c.ou).filter(|n| n.haut > c.ou[1] - self.m.rayon);
        let haut = retour(&r, [0.0, 1.0, 0.0]);
        let dehors = (self.air.temperature, self.air.densite);
        self.m.coque.vivre(&self.m.corps, self.nappe.map(|n| (n.densite, n.haut - self.m.corps.ou[1])), haut, dehors, chaleurs, dt);
        // Ce qu'il porte dans ses creux est de sa masse.
        for (p, kg) in self.m.coque.charges(&self.m.corps, dehors) {
            self.m.corps.membres[0].inertie.ajoute(&Inertie::point(kg, plus(p, self.m.corps.origine)));
            self.m.points.push((plus(p, self.m.corps.origine), kg));
        }
        self.m.corps.ajoutee = self.nappe.map_or([0.0; 3], |n| self.m.coque.entraine(haut, n.densite));
        self.m.corps.placer();
        let c = &self.m.corps;
        self.autour.boites.clear();
        self.monde.boites(min, max, &mut self.autour.boites);
        self.autour.ranger(min, max);
        let rayon = self.m.rayon;
        // Le monde ne repond que pres de son sol : on le cherche de son pied, la ou il en est le plus pres, puis de son milieu.
        let pieds = self.m.coins.iter().map(|x| (x.membre, x.ou, 0.0)).chain(self.m.roues.iter().map(|w| (w.membre, w.centre, w.rayon)));
        let pied = pieds.map(|(k, p, bas)| moins(par(&r, c.places()[k].point(p)), [0.0, bas, 0.0])).min_by(|a, b| a[1].total_cmp(&b[1])).unwrap_or([0.0; 3]);
        let pied = plus(c.ou, pied);
        // (En tombant vite, il ira loin pendant ce battement.)
        let chute = (v[1] * dt).min(0.0);
        let n = (-chute / 3.0).ceil().min(40.0) as i32;
        self.pente = (0..=n).any(|k| self.monde.pente(plus(pied, [0.0, chute * k as f64 / n.max(1) as f64, 0.0])).is_some()) || [[0.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].iter().any(|d| {
            [pied[1], c.ou[1], min[1]].iter().any(|y| self.monde.pente([c.ou[0] + d[0] * rayon, *y, c.ou[2] + d[1] * rayon]).is_some_and(|s| s.y > min[1] - rayon))
        });
        // Une grande enveloppe a des milliers de coins, et presque tous en l'air.
        let elan = norme(coupe(&c.v).1);
        self.proches.clear();
        for (i, x) in self.m.coins.iter().enumerate() {
            let p = c.places()[x.membre].point(x.ou);
            let q = plus(c.ou, par(&r, p));
            let loin = marge + dt * (elan + norme(c.vitesse(x.membre, p)));
            let sol = || [q[1], q[1] - loin].iter().any(|y| self.monde.pente([q[0], *y, q[2]]).is_some_and(|s| s.y > q[1] - 2.0 * loin));
            if self.autour.a_portee(q, loin) || self.pente && sol() {
                self.proches.push(i);
            }
        }
    }

    fn petit_pas(&mut self, couples: &[f64], roulements: &[(usize, usize, f64, f64, f64)], jets: &[Jet], h: f64) {
        let m = &mut *self.m;
        let nm = m.corps.membres.len();
        let r = matrice(m.corps.q);
        let mut efforts = vec![[0.0; 6]; nm];
        // Le poids, et ce que la rotation du monde y ajoute.
        // (A mi-chemin : une orbite se referme.)
        let g = retour(&r, self.monde.pesanteur(plus(m.corps.ou, fois(par(&r, coupe(&m.corps.v).1), 0.5 * h))));
        let tour = retour(&r, self.monde.tour());
        for (k, x) in m.corps.membres.iter().enumerate() {
            let c = m.corps.places()[k].point(x.inertie.centre);
            let mut a = g;
            if tour != [0.0; 3] {
                a = moins(a, fois(vectoriel(tour, m.corps.vitesse(k, c)), 2.0));
            }
            efforts[k] = force_en(c, fois(a, x.inertie.masse));
        }
        for (ou, f) in &m.pousses {
            let w = force_en(m.corps.places()[0].point(*ou), retour(&r, *f));
            efforts[0].iter_mut().zip(w).for_each(|(a, b)| *a += b);
        }
        // L'air et l'eau.
        let haut = retour(&r, [0.0, 1.0, 0.0]);
        let vent = Courant { v: retour(&r, self.air.vitesse), rho: self.air.densite, nu: 1.8e-5 / self.air.densite.max(1e-9) };
        let eau = self.nappe.map(|n| (Courant { v: retour(&r, n.courant), rho: n.densite, nu: 1.1e-6 }, n.haut - m.corps.ou[1]));
        let mut recu = vec![[0.0; 6]; m.ordre.len()];
        // Une enveloppe a demi gonflee donne moins de prise au vent.
        m.flot.prise.clear();
        for p in m.coque.poches.iter().filter(|p| p.part() < 0.999) {
            m.flot.prise.extend(p.toiles.iter().map(|e| (*e, p.part().powf(2.0 / 3.0))));
        }
        m.flot.pousser(&m.corps, vent, eau, haut, &|p| m.coque.seche(p), &mut recu, h);
        m.coque.porter(&m.corps, eau.map(|(c, y)| (c.rho, y, c.v)), haut, (self.air.temperature, self.air.densite), norme(g), &mut recu, h);
        // Ce qui jaillit de lui le pousse de l'autre cote.
        for j in jets {
            let Some(k) = m.ordre.iter().position(|p| *p == j.bloc) else { continue };
            let p = m.corps.places()[m.membre[k]];
            for (a, b) in recu[k].iter_mut().zip(force_en(p.point(j.ou), par(&p.r, fois(j.vers, -j.force)))) {
                *a += b;
            }
        }
        for (k, w) in recu.iter().enumerate() {
            for i in 0..6 {
                efforts[m.membre[k]][i] += w[i];
                m.recus[k][i] += w[i] * h;
            }
        }

        // Ce qui touche.
        let mut l = Vec::new();
        appuis(&m.corps, &m.roues, &m.coins, &self.proches, &Autour { blocs: &self.autour, monde: self.monde, pente: self.pente }, &mut l);
        l.retain(|a| !m.brises.contains(&a.element));
        // Ce qui heurte : chaque piece prend sa part du choc, et n'arrete l'engin qu'autant qu'elle le peut.
        // (Tout ce qui heurte du meme cote n'est qu'un choc, en son milieu.)
        let mut cotes: Vec<(V3, Vec<f64>, f64, Vec<usize>)> = Vec::new();
        for a in &l {
            let j = m.corps.lit(a.membre, a.ou, a.normale);
            let v = -m.corps.lit_vitesse(&j);
            if v > 1.5 {
                match cotes.iter_mut().find(|c| scalaire(c.0, a.normale) > 0.9) {
                    Some(c) => {
                        c.1.iter_mut().zip(&j).for_each(|(a, b)| *a += b);
                        c.2 += v;
                        c.3.push(a.element);
                    }
                    None => cotes.push((a.normale, j, v, vec![a.element])),
                }
            }
        }
        // De chaque piece : sa part, ses points, et le choc entier.
        let mut heurts: BTreeMap<usize, (f64, usize, f64)> = BTreeMap::new();
        for (_, mut j, v, qui) in cotes {
            let n = qui.len() as f64;
            j.iter_mut().for_each(|x| *x /= n);
            let mut x = Ligne { j, ..Default::default() };
            m.corps.preparer(&mut x);
            let tout = 0.5 * x.masse_vue() * (v / n).powi(2);
            for e in qui {
                let h = heurts.entry(e).or_default();
                *h = (h.0 + tout / n, h.1 + 1, h.2.max(tout));
            }
        }
        let mut lignes: Vec<Ligne> = Vec::new();
        for a in &l {
            let vieux = m.elans.get(&a.cle).copied().unwrap_or_default();
            let n = lignes.len();
            let mut x = Ligne { j: m.corps.lit(a.membre, a.ou, a.normale), max: f64::INFINITY, lambda: vieux[0], cle: a.cle, ..Default::default() };
            m.corps.preparer(&mut x);
            // Ce qui touche cede un peu : un pneu selon sa gomme, le reste a peine.
            let masse = x.masse_vue();
            let dur = masse * (0.3 / h).powi(2);
            let k = a.raideur.min(dur);
            let c = 2.0 * (k * masse).sqrt() * if k < dur { 0.3 } else { 1.0 };
            x.mou = 1.0 / (h * (c + h * k));
            // Cinq millimetres d'enfoncement ne comptent pas : l'appui ne clignote pas.
            x.vise = (if k < dur { a.fond } else { (a.fond - 0.004 * pave()).max(0.0) } * h * k * x.mou).min(4.0);
            let entre = -m.corps.lit_vitesse(&x.j);
            if let Some((e, n, tout)) = heurts.get(&a.element).filter(|_| entre > 1.5) {
                let tient = m.tenue.tient[a.element];
                if *e > tient {
                    // Elle s'ecrase : elle ne lui prend que l'energie qu'elle mange.
                    x.max = masse * entre * (1.0 - (1.0 - tient / tout.max(tient)).sqrt()) / *n as f64;
                    if !m.brises.contains(&a.element) {
                        m.brises.push(a.element);
                    }
                }
                if m.chocs.iter().all(|c| c.ou != m.ordre[a.element]) {
                    m.chocs.push(Choc { ou: m.ordre[a.element], energie: *e });
                }
            }
            lignes.push(x);
            let u = unite(vectoriel(a.normale, if a.normale[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
            let v = vectoriel(a.normale, u);
            for (i, d) in [u, v].into_iter().enumerate() {
                lignes.push(Ligne { j: m.corps.lit(a.membre, a.tient, d), presse: Some((n, a.prise)), couple: i == 0, lambda: vieux[1 + i], cle: a.cle, ..Default::default() });
            }
            if let Some((u, bras)) = a.roule {
                lignes.push(Ligne { j: m.corps.lit_tour(a.membre, u), presse: Some((n, bras)), lambda: vieux[3], cle: a.cle, ..Default::default() });
            }
            if a.pivote > 1e-4 {
                lignes.push(Ligne { j: m.corps.lit_tour(a.membre, a.normale), presse: Some((n, a.pivote)), cle: a.cle, ..Default::default() });
            }
        }
        let contacts = lignes.len();
        // Ce que l'air et l'eau retiennent d'une pelle, d'une voile qui tourne : au pas meme, sinon elle s'affole.
        for k in 1..nm {
            let f = m.flot.freins.get(k).copied().unwrap_or(0.0);
            if f > 0.0 {
                let mut j = m.corps.vide();
                j[5 + k] = 1.0;
                lignes.push(Ligne { j, min: f64::NEG_INFINITY, max: f64::INFINITY, vise: m.corps.vitesses[k - 1], mou: 1.0 / (h * f), ..Default::default() });
            }
        }
        // Les paliers frottent, d'apres ce qu'ils portent.
        for k in 0..nm - 1 {
            let mut j = m.corps.vide();
            j[6 + k] = 1.0;
            let f = PALIER * TOURILLON * pave() * norme(m.portes[k]) * h;
            lignes.push(Ligne { j: j.clone(), min: -f, max: f, ..Default::default() });
            if let Some((bas, haut)) = m.butees[k] {
                let a = m.corps.angles[k];
                let vise = |reste: f64| if reste > 0.0 { -reste / h } else { -0.2 * reste / h };
                if a - bas < 0.3 {
                    lignes.push(Ligne { j: j.clone(), max: f64::INFINITY, vise: vise(a - bas), ..Default::default() });
                }
                if haut - a < 0.3 {
                    j[6 + k] = -1.0;
                    lignes.push(Ligne { j, max: f64::INFINITY, vise: vise(haut - a), ..Default::default() });
                }
            }
        }
        // Les engrenages et les courroies.
        for (i, k, ra, rb, prise) in roulements {
            let mut j = m.corps.vide();
            (j[6 + i], j[6 + k]) = (*ra, *rb);
            lignes.push(Ligne { j, min: -prise * h, max: prise * h, ..Default::default() });
        }
        // Les mains et les pieds.
        for (p, g) in &m.gestes {
            let Some(k) = m.ordre.iter().position(|q| q == p).and_then(|e| m.membre[e].checked_sub(1)) else { continue };
            let mut j = m.corps.vide();
            j[6 + k] = 1.0;
            let (vise, couple) = match g {
                Geste::Tient(a) => {
                    let a = m.butees[k].map_or(*a, |b| a.clamp(b.0, b.1));
                    (((a - m.corps.angles[k]) * 8.0).clamp(-6.0, 6.0), MAIN * m.bras.get(k).copied().unwrap_or(0.4))
                }
                Geste::Tourne(s) => {
                    let w = (m.corps.vitesses[k] * s.signum() / VIVE).clamp(0.0, 1.0);
                    (s * VIVE, JAMBES * s.abs() * (1.0 - w))
                }
            };
            lignes.push(Ligne { j, vise, min: -couple * h, max: couple * h, ..Default::default() });
        }

        m.corps.pas(&efforts, couples, &mut lignes, l.is_empty(), 40, h);

        // Ce que les appuis ont donne : pour les reprendre, pour les paliers, pour la carcasse.
        m.elans.clear();
        m.appuis.clear();
        for (p, f) in m.portes.iter_mut().zip(&efforts[1..]) {
            *p = coupe(f).1;
        }
        let mut n = 0;
        for a in &l {
            let mut v = [lignes[n].lambda, lignes[n + 1].lambda, lignes[n + 2].lambda, 0.0];
            let (mut f, mut w) = ([0.0; 3], [0.0; 6]);
            for x in &lignes[n..n + 3] {
                for z in 0..3 {
                    f[z] += x.lambda * x.j[3 + z];
                }
                w.iter_mut().zip(&x.j).for_each(|(a, j)| *a += x.lambda * j);
            }
            n += 3;
            if a.roule.is_some() {
                v[3] = lignes[n].lambda;
                n += 1;
            }
            n += (a.pivote > 1e-4) as usize;
            m.elans.insert(a.cle, v);
            for (x, y) in m.recus[a.element].iter_mut().zip(w) {
                *x += y;
            }
            if a.membre > 0 {
                m.portes[a.membre - 1] = plus(m.portes[a.membre - 1], fois(f, 1.0 / h));
            }
            m.appuis.push((*a, fois(f, 1.0 / h)));
        }
        // Un palier porte aussi ce que porte ce qui tourne dessus.
        for k in (1..nm - 1).rev() {
            if let Some(p) = m.corps.membres[k + 1].porteur.checked_sub(1) {
                m.portes[p] = plus(m.portes[p], m.portes[k]);
            }
        }
        debug_assert_eq!(n, contacts);
    }
}

impl Porteur for Porte<'_> {
    fn elan(&mut self, rotors: &mut [Rotor], roulements: &[(usize, usize, f64, f64, f64)], jets: &[Jet], dt: f64) {
        // Les cames ont pousse les rotors : ce qu'elles leur ont donne passe par leur palier.
        let couples: Vec<f64> = rotors.iter().enumerate().map(|(k, r)| r.magnetique + r.souffle + (r.vitesse - self.m.corps.vitesses[k]) * r.inertie / dt).collect();
        // Dans le vide et loin de tout, rien ne presse : on avance a grands pas, tant qu'il ne tourne pas vite.
        let seul = self.air.densite < 1e-7 && self.nappe.is_none() && self.autour.boites.is_empty() && !self.pente;
        let pas = if seul { (0.1 / (norme(coupe(&self.m.corps.v).0) + self.m.corps.vitesses.iter().map(|w| w.abs()).sum::<f64>()).max(1e-9)).clamp(PAS, 0.25) } else { PAS };
        let n = (dt / pas - 1e-6).ceil().max(1.0);
        for _ in 0..n as usize {
            self.petit_pas(&couples, roulements, jets, dt / n);
        }
        for (k, r) in rotors.iter_mut().enumerate() {
            r.vitesse = self.m.corps.vitesses[k];
            r.angle = self.m.corps.angles[k].rem_euclid(std::f64::consts::TAU);
            r.inertie = self.m.corps.inertie_vue(k + 1);
        }
    }
}
