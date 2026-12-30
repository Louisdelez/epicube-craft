//! Les engins : ce qu'une cle detache du monde. Leurs pieces ne sont plus des blocs, mais un corps que porte la mecanique du noyau
//! (`shared::science::engin`) : rien ici ne dit qu'une chose est une voiture ou un avion. On donne au noyau le sol, l'air, l'eau, la
//! pesanteur et les mains du pilote ; il dit ou va l'engin, et ce qui y casse. Le mode d'emploi est dans
//! docs/plan-science/07-vehicules.md.
use super::*;
use crate::science::{etat_de, Creux, Etat, PucesGardees};
use sc::engin::corps::{coupe, matrice, par, quaternion, retour, transposee, M3, Q, V6};
use sc::engin::{Boite, Engin, Geste, Lest, Monde, Nappe, Pente, Sol};
use sc::geometrie::{self, axe, fois, moins, norme, plus, scalaire, tourne_i, vectoriel, V3};
use serde::{Deserialize, Serialize};
use shared::apport as ap;
use shared::planete::globe;
use shared::proto::{EnginVu, PoseVue};
use shared::science::{self as sc, commande as cd, Bloc, Evenement, Machine, Milieu, Role};
use shared::signal::{add, DIRS6};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};

type P3 = [i32; 3];

const ENGINS: &str = "engins.bin";
/// Plus de blocs que cela ne se detachent pas d'un coup.
const GRAND: usize = 1200;
/// Ce que pese quelqu'un (kg), et jusqu'ou portent ses bras.
const HOMME: f64 = 80.0;
const BRAS: f64 = 8.0;
/// Une epaule pousse de quatre cents newtons, et donne trois cents watts.
const EPAULE: f64 = 400.0;
/// Jusqu'ou l'on voit un engin (m).
const VUE: f64 = 1500.0;
/// La masse de la Terre fois la constante de la gravitation (m3/s2), et sa rotation (rad/s).
const GM: f64 = 3.986_004_4e14;
const OMEGA: f64 = 7.292_115e-5;
/// Au-dessus, le monde plat ne suffit plus : on avance dans le vrai espace.
const HAUT: f64 = 20_000.0;

static SUIVANT: AtomicU32 = AtomicU32::new(sc::ENGIN);

/// Ce que tient le pilote : comment (`commande`), et a quel angle il le tient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Commande {
    pub mode: u8,
    pub angle: f64,
}

pub(crate) struct Vehicule {
    pub id: u32,
    pub engin: Engin,
    pub arts: BTreeMap<P3, u64>,
    /// Les blocs du jeu qu'il emporte : une batterie, un panneau, un levier.
    pub blocs: BTreeMap<P3, (blocks::B, u8)>,
    pub commandes: BTreeMap<P3, Commande>,
    /// Qui y est assis, ou, et vers ou il regardait en s'asseyant.
    pub gens: Vec<(u32, V3, P3)>,
    /// Une main lance ce rotor, ou une epaule pousse : jusqu'a quand.
    coups: Vec<(P3, f64, u64)>,
    pousses: Vec<(V3, V3, u64)>,
    relaches: Vec<(P3, u64)>,
    /// Depuis combien de battements plus rien n'y bouge.
    sommeil: u32,
    bouge: bool,
    change: bool,
    vus: HashMap<u32, crate::coutures::Piece>,
    /// L'air qu'il y avait autour de lui au dernier pas.
    air: Milieu,
    /// Le point de sa grille dont on dit la place : son centre de gravite, la derniere fois qu'on l'a montre en entier. Depuis, il a pu
    /// changer (l'air d'une enveloppe, du charbon brule), et ceux qui le regardent n'en savent rien.
    repere: V3,
    /// La cle de l'ouvrage dont il sort : il se reprend a la main.
    pub(crate) ouvrage: Option<u64>,
    pub(crate) cout: f64,
}

/// Une piece gardee : son etat, ce que tiennent ses creux, ses tensions, ses puces, et de combien son propergol a brule.
#[derive(Serialize, Deserialize)]
struct PieceGardee {
    ou: P3,
    etat: Etat,
    creux: Option<Creux>,
    tensions: Vec<f32>,
    puces: Option<PucesGardees>,
    recul: f64,
}
/// Un bloc garde : le bloc, sa meta, et ce qui lui reste (J).
type BlocGarde = (P3, blocks::B, u8, f64);

#[derive(Serialize, Deserialize)]
struct EnginGarde {
    pieces: Vec<PieceGardee>,
    blocs: Vec<BlocGarde>,
    courroies: Vec<(P3, P3, bool)>,
    coupes: Vec<(P3, u8)>,
    commandes: Vec<(P3, Commande)>,
    chassis: Option<P3>,
    ou: V3,
    q: Q,
    v: V6,
    cales: Vec<f64>,
    poches: Vec<[f64; 2]>,
}

/// Un bloc du jeu qui part avec les pieces qu'il touche.
fn embarque(b: blocks::B) -> bool {
    matches!(b, blocks::VOLT_BLOCK | blocks::SUNDIAL | blocks::LEVER) || blocks::is_button(b)
}

fn case(p: V3) -> P3 {
    p.map(|x| x.floor() as i32)
}
fn milieu(p: P3) -> V3 {
    p.map(|x| x as f64 + 0.5)
}
/// Le milieu d'une piece dans la grille d'un engin dont les pieces ont ce cote (m).
fn milieu_de(p: P3, cote: f64) -> V3 {
    fois(milieu(p), cote)
}
/// Le cote d'une piece de cet engin (m) : un metre, sauf s'il sort d'un atelier plus fin.
fn cote_de(e: &Engin) -> f64 {
    e.machine.pas() as f64 / sc::plan::PAS as f64
}

/// Le repere d'un point de la Terre, en metres : l'est de sa grille, le haut, le sud de sa grille, a angle droit.
fn repere(p: Vec3) -> glam::DMat3 {
    let m = globe::repere(p);
    let y = m.y_axis.normalize();
    let x = (m.x_axis - y * m.x_axis.dot(y)).normalize();
    glam::DMat3::from_cols(x, y, x.cross(y))
}

/// Ce qu'est ce bloc pour ce qui roule dessus, et si la nature l'a pose la.
fn terrain(b: blocks::B) -> (Sol, bool) {
    thread_local!(static VUS: RefCell<HashMap<blocks::B, (Sol, bool)>> = RefCell::new(HashMap::new()));
    VUS.with(|t| *t.borrow_mut().entry(b).or_insert_with(|| {
        use blocks::*;
        let naturel = matches!(shape(b), Shape::Cube) && (shared::creatif::natural(b) || shared::ishi::natural(b)) && !shared::woods::is_log(b) && !shared::woods::is_leaves(b) && !shared::woods::is_stem(b) && !matches!(b, CACTUS);
        let de = |mot: &str| shared::pesee::fiche(b as items::Id).is_some_and(|f| f.de.iter().filter(|x| sc::substances::SUBSTANCES[x.0 as usize].mot == mot).map(|x| x.1).sum::<f64>() > 0.5 * f.kg);
        let sol = match b {
            GRASS => Sol::Herbe,
            SNOW | SNOW_LAYER => Sol::Neige,
            SAND | GRAVEL | AKASUNA => Sol::Sable,
            _ if friction(b) > 0.9 => Sol::Glace,
            _ if is_dirt(b) || matches!(b, FARMLAND | NENDO) => Sol::Terre,
            _ if sc::masse(b) => Sol::Metal,
            _ if shared::woods::is_log(b) || de("bois") => Sol::Bois,
            _ => Sol::Dur,
        };
        (sol, naturel || matches!(b, SNOW_LAYER))
    }))
}

/// Le monde, vu d'un engin pendant un battement.
struct Alentour<'a> {
    srv: &'a Server,
    air: Milieu,
    rayon: f64,
    /// Son centre de gravite au debut du battement : le centre de la Terre est droit dessous, a `centre` metres.
    ici: V3,
    centre: f64,
    terre: bool,
    tour: V3,
    g: f64,
    mouille: bool,
    hauts: RefCell<HashMap<P3, Option<(f64, Sol, bool)>>>,
    eaux: RefCell<HashMap<P3, Option<Nappe>>>,
}

impl<'a> Alentour<'a> {
    fn neuf(srv: &'a Server, ici: V3, rayon: f64) -> Alentour<'a> {
        let p = Vec3::from(ici);
        let terre = srv.dim == shared::terre::GLOBE;
        let mut air = srv.air_ici(case(ici));
        let dehors = srv.dehors(p.x, p.y, p.z);
        if !dehors {
            air.vitesse = [0.0; 3];
        }
        let tour = if terre { (repere(p).transpose() * Vec3::new(0.0, 0.0, OMEGA)).to_array() } else { [0.0; 3] };
        let pluie = dehors && if terre { srv.temps_terre(case(ici)).pluie } else { srv.weather.rain };
        Alentour { srv, air, rayon, ici, centre: if terre { globe::monde(p).length() } else { 0.0 }, terre, tour, g: sc::unites::G * shared::planete::profondeur::pesanteur(srv.dim, p), mouille: pluie, hauts: Default::default(), eaux: Default::default() }
    }

    /// Le dessus du sol pres de cette hauteur, ce qu'il est, et s'il est naturel.
    fn haut(&self, x: i32, z: i32, y: i32) -> Option<(f64, Sol, bool)> {
        *self.hauts.borrow_mut().entry([x, y, z]).or_insert_with(|| {
            let w = &self.srv.world;
            let mut couvert = true;
            for k in (y - 4..=y + 2).rev() {
                let Some((b, m)) = w.get([x, k, z]) else { return None };
                let plein = b != AIR && b != ap::PIECE && blocks::solid(b, m);
                if plein && !(couvert && k == y + 2) {
                    let (sol, naturel) = terrain(b);
                    let h = if matches!(blocks::shape(b), blocks::Shape::Cube) { 1.0 } else { blocks::boxes(b, m, true, |_, _| AIR).iter().map(|x| x[4] as f64).fold(0.0, f64::max) };
                    return Some((k as f64 + h, sol, naturel));
                }
                couvert = plein;
                if plein {
                    // Dans la roche jusqu'au-dessus de la tete.
                    return None;
                }
            }
            None
        })
    }
}

impl Monde for Alentour<'_> {
    fn air(&self, _: V3) -> Milieu {
        self.air
    }
    fn nappe(&self, p: V3) -> Option<Nappe> {
        let c = case(p);
        *self.eaux.borrow_mut().entry(c).or_insert_with(|| {
            let w = &self.srv.world;
            let mut q = c;
            if w.water(q) {
                while q[1] < c[1] + 400 && w.water(add(q, [0, 1, 0])) {
                    q[1] += 1;
                }
            } else {
                let fond = c[1] - self.rayon.ceil() as i32 - 2;
                loop {
                    q[1] -= 1;
                    if w.water(q) {
                        break;
                    }
                    if q[1] <= fond || w.get(q).is_none_or(|(b, m)| blocks::solid(b, m)) {
                        return None;
                    }
                }
            }
            let m = w.liquid(q).map_or(0, |x| x.1);
            let haut = q[1] as f64 + if m & 8 != 0 { 1.0 } else { (8 - (m & 7)) as f64 / 9.0 };
            let mut courant = self.srv.courant_ici(q, m);
            let mer = self.srv.courant_marin(Vec3::from(milieu(q)));
            (courant[0], courant[2]) = (courant[0] + mer[0], courant[2] + mer[1]);
            // L'eau de mer pese un quarantieme de plus que l'eau douce.
            let salee = self.terre && (q[1] == 0 || q[1] == -1);
            Some(Nappe { haut, courant, densite: if salee { 1025.0 } else { 998.0 }, temperature: self.air.temperature.clamp(273.5, 303.0) })
        })
    }
    fn pesanteur(&self, p: V3) -> V3 {
        if !self.terre || self.ici[1] < -2000.0 {
            return [0.0, -self.g, 0.0];
        }
        let r = [p[0] - self.ici[0], self.centre + p[1] - self.ici[1], p[2] - self.ici[2]];
        let n = norme(r);
        moins(fois(r, -GM / (n * n * n)), vectoriel(self.tour, vectoriel(self.tour, r)))
    }
    fn tour(&self) -> V3 {
        self.tour
    }
    fn boites(&self, min: V3, max: V3, l: &mut Vec<Boite>) {
        let w = &self.srv.world;
        let (a, b) = (case(min), case(max));
        let plein = |p: P3| w.get(p).is_none_or(|(b, m)| b != ap::PIECE && blocks::opaque(b) && blocks::solid(b, m));
        for x in a[0]..=b[0] {
            for z in a[2]..=b[2] {
                for y in a[1]..=b[1] {
                    let p = [x, y, z];
                    let Some((b, m)) = w.get(p) else { continue };
                    if b == AIR || !blocks::solid(b, m) || DIRS6.iter().all(|d| plein(add(p, *d))) {
                        continue;
                    }
                    let (sol, naturel) = terrain(b);
                    // Le dessus du sol naturel est une pente ; une falaise garde son mur.
                    if naturel && self.haut(x, z, y).is_some_and(|h| h.2 && (y + 1) as f64 > h.0 - 1.0) {
                        continue;
                    }
                    let coin = p.map(|v| v as f64);
                    if matches!(blocks::shape(b), blocks::Shape::Cube) || b == ap::PIECE {
                        l.push(Boite { min: coin, max: plus(coin, [1.0; 3]), sol, mouille: self.mouille });
                    } else {
                        for c in blocks::boxes_in(b, m, true, |dx, dz| w.get([x + dx, y, z + dz]).unwrap_or((AIR, 0))) {
                            l.push(Boite { min: plus(coin, [c[0] as f64, c[1] as f64, c[2] as f64]), max: plus(coin, [c[3] as f64, c[4] as f64, c[5] as f64]), sol, mouille: self.mouille });
                        }
                    }
                }
            }
        }
    }
    fn pente(&self, p: V3) -> Option<Pente> {
        let [x, y, z] = case(p);
        let (h, sol, naturel) = self.haut(x, z, y)?;
        if !naturel {
            return None;
        }
        // Chaque coin est a la moyenne des quatre colonnes qui s'y touchent ; une marche de deux metres reste une marche.
        let col = |dx: i32, dz: i32| self.haut(x + dx, z + dz, y).filter(|c| c.2 && (c.0 - h).abs() < 1.5).map_or(h, |c| c.0);
        let c: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| if (i, j) == (1, 1) { h } else { col(i as i32 - 1, j as i32 - 1) }));
        let coin = |i: usize, j: usize| (c[i][j] + c[i + 1][j] + c[i][j + 1] + c[i + 1][j + 1]) / 4.0;
        let (fx, fz) = (p[0] - x as f64, p[2] - z as f64);
        let (a, b, d, e) = (coin(0, 0), coin(1, 0), coin(0, 1), coin(1, 1));
        let yy = (a * (1.0 - fx) + b * fx) * (1.0 - fz) + (d * (1.0 - fx) + e * fx) * fz;
        let (px, pz) = ((b - a) * (1.0 - fz) + (e - d) * fz, (d - a) * (1.0 - fx) + (e - b) * fx);
        Some(Pente { y: yy, normale: geometrie::unite([-px, 1.0, -pz]), sol, mouille: self.mouille })
    }
}

/// L'air autour d'un engin, pour ce qu'une main y verse ou y jette.
pub(crate) struct Bord(pub Milieu);
impl sc::machine::Dehors for Bord {
    fn milieu(&self, _: P3) -> Milieu {
        self.0
    }
    fn solide(&self, _: P3) -> bool {
        false
    }
}

/// Dans quel sens tourner ce rotor pour que l'engin obeisse : `f` l'avant du pilote, `r` du centre de gravite au rotor.
fn sens(mode: u8, a: V3, f: V3, r: V3) -> f64 {
    let u = [0.0, 1.0, 0.0];
    let gauche = vectoriel(u, f);
    let signe = |x: f64| if x < -1e-9 { -1.0 } else { 1.0 };
    // Piquer du nez : l'avant descend. Une gouverne de derriere fait l'inverse d'une de devant.
    let pique = vectoriel(u, f).map(|x| x);
    let devant = signe(scalaire(r, f));
    let (droit, lateral) = (a[1].abs() > 0.5, scalaire(a, gauche).abs() > 0.5);
    match mode & 7 {
        // La roue qui avance tourne ainsi.
        cd::PEDALES if lateral => signe(scalaire(a, gauche)),
        cd::LEVIER if lateral => signe(scalaire(a, pique)) * devant,
        cd::BARRE if droit => signe(a[1]) * devant,
        // Un aileron de gauche se leve quand celui de droite s'abaisse.
        cd::BARRE if lateral => signe(scalaire(a, pique)) * signe(scalaire(r, gauche)),
        cd::BARRE => -signe(scalaire(a, f)),
        _ => 1.0,
    }
}

impl Vehicule {
    fn neuf(engin: Engin, arts: BTreeMap<P3, u64>, blocs: BTreeMap<P3, (blocks::B, u8)>) -> Vehicule {
        let id = SUIVANT.fetch_add(1, Ordering::Relaxed);
        Vehicule { id, engin, arts, blocs, commandes: BTreeMap::new(), gens: Vec::new(), coups: Vec::new(), pousses: Vec::new(), relaches: Vec::new(), sommeil: 0, bouge: true, change: true, vus: HashMap::new(), air: Milieu::default(), repere: [0.0; 3], ouvrage: None, cout: 0.0 }
    }
    /// Ou est son centre de gravite.
    pub(crate) fn ou(&self) -> V3 {
        self.engin.vie.corps.ou
    }
    fn rayon(&self) -> f64 {
        let c = self.cote();
        self.engin.vie.ordre.iter().map(|p| norme(moins(milieu_de(*p, c), self.engin.vie.corps.origine)) + 0.87 * c).fold(1.0, f64::max)
    }
    /// Le cote de ses pieces (m).
    pub(crate) fn cote(&self) -> f64 {
        cote_de(&self.engin)
    }
    /// Le milieu d'une de ses pieces, dans sa grille (m).
    fn milieu(&self, p: P3) -> V3 {
        milieu_de(p, self.cote())
    }
    /// Un point du monde, dans sa grille.
    fn grille(&self, p: V3) -> V3 {
        let c = &self.engin.vie.corps;
        plus(c.origine, retour(&matrice(c.q), moins(p, c.ou)))
    }
    /// La vitesse de ce point de son chassis, dans le monde.
    fn vitesse_en(&self, p: V3) -> V3 {
        let c = &self.engin.vie.corps;
        let (w, u) = coupe(&c.v);
        par(&matrice(c.q), plus(u, vectoriel(w, moins(p, c.origine))))
    }
    /// Ce client a tout oublie : on lui redira tout.
    pub(crate) fn oublier(&mut self, id: u32) {
        self.vus.remove(&id);
    }
    fn reveiller(&mut self) {
        self.sommeil = 0;
        self.engin.machine.calme = false;
    }
    fn pose(&self) -> PoseVue {
        let c = &self.engin.vie.corps;
        let r = matrice(c.q);
        let (w, u) = coupe(&c.v);
        let bras = moins(self.repere, c.origine);
        PoseVue { ou: plus(c.ou, par(&r, bras)), q: c.q.map(|x| x as f32), v: par(&r, plus(u, vectoriel(w, bras))).map(|x| x as f32), w: par(&r, w).map(|x| x as f32), angles: c.angles.iter().zip(&c.vitesses).map(|(a, v)| [(*a).rem_euclid(std::f64::consts::TAU) as f32, *v as f32]).collect(), vent: self.air.vitesse.map(|x| x as f32), poches: self.toiles().map(|p| [p.part() as f32, (self.air.densite * (1.0 - self.air.temperature / p.temperature.max(self.air.temperature))) as f32]).collect() }
    }
    /// Ses enveloppes de toile.
    fn toiles(&self) -> impl Iterator<Item = &sc::engin::coque::Poche> {
        self.engin.vie.coque.poches.iter().filter(|p| p.etoffe > 0.0)
    }
    fn vue(&self) -> EnginVu {
        let e = &self.engin;
        // Tout se dit en pieces : qui le regarde n'a qu'a multiplier par leur cote.
        let cote = self.cote();
        let en = |x: V3| x.map(|x| (x / cote) as f32);
        let membre: BTreeMap<P3, u16> = e.vie.ordre.iter().zip(&e.vie.membre).map(|(p, m)| (*p, *m as u16)).collect();
        // Les cases d'un metre dont sa coque chasse l'eau.
        let mut seches = Vec::new();
        if !e.vie.coque.cales.is_empty() {
            let (mut a, mut b) = ([i32::MAX; 3], [i32::MIN; 3]);
            for p in &e.vie.ordre {
                (0..3).for_each(|k| (a[k], b[k]) = (a[k].min(p[k]), b[k].max(p[k])));
            }
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        // Une case ou l'eau n'entre nulle part, ou presque.
                        let n = (0..27).filter(|k| e.vie.coque.seche([x as f64 + 0.2 + 0.3 * (k % 3) as f64, y as f64 + 0.2 + 0.3 * (k / 3 % 3) as f64, z as f64 + 0.2 + 0.3 * (k / 9) as f64].map(|x| x * cote))).count();
                        if n >= 5 {
                            seches.push([x, y, z]);
                        }
                    }
                }
            }
        }
        EnginVu {
            id: self.id,
            pieces: e.machine.pieces.keys().filter_map(|p| Some((*p, *self.arts.get(p)?, membre.get(p).copied().unwrap_or(0)))).collect(),
            blocs: self.blocs.iter().map(|(p, b)| (*p, b.0, b.1, membre.get(p).copied().unwrap_or(0))).collect(),
            cote: cote as f32,
            centre: en(self.repere),
            groupes: e.machine.rotors.iter().map(|r| (r.porteur.map_or(0, |p| p as u16 + 1), r.axe as u8, en(r.centre))).collect(),
            courroies: e.machine.courroies.clone(),
            commandes: self.commandes.iter().map(|(p, c)| (*p, c.mode)).collect(),
            gens: self.gens.iter().map(|g| (g.0, en(g.1), g.2)).collect(),
            poches: self.toiles().map(|p| (en(p.bouche), (p.volume / cote.powi(3)) as f32)).collect(),
            seches,
            pose: self.pose(),
        }
    }
    /// Ce que fait le pilote de ses mains et de ses pieds.
    fn mener(&mut self, touches: u8, tick: u64) {
        use shared::proto::steer::*;
        let e = &mut self.engin;
        let rotors = &e.machine.rotors;
        self.commandes.retain(|p, _| rotors.iter().any(|r| r.pieces.contains(p)));
        let mut gestes: Vec<(P3, Geste)> = Vec::new();
        if let Some(g) = self.gens.first() {
            let f = g.2.map(|x| x as f64);
            for (p, c) in &mut self.commandes {
                let r = rotors.iter().find(|r| r.pieces.contains(p)).unwrap();
                let (plus_, moins_) = match c.mode & 7 {
                    cd::BARRE => (LEFT, RIGHT),
                    cd::MANETTE => (UP, SPRINT),
                    _ => (FORWARD, BACK),
                };
                let s = (touches & plus_ != 0) as i32 as f64 - (touches & moins_ != 0) as i32 as f64;
                let s = s * sens(c.mode, axe(r.axe), f, moins(r.centre, e.vie.corps.origine)) * if c.mode & cd::INVERSE != 0 { -1.0 } else { 1.0 };
                if c.mode & 7 == cd::PEDALES {
                    if s != 0.0 {
                        gestes.push((*p, Geste::Tourne(s)));
                    }
                    continue;
                }
                // Une manette reste ou on la laisse ; le reste revient au milieu quand on le lache.
                let (vite, large) = if c.mode & 7 == cd::MANETTE { (0.5, 2.9) } else { (1.0, 0.44) };
                let (bas, haut) = r.butees.map_or((-large, large), |b| (b.0.max(-large), b.1.min(large)));
                let pas = vite * DT;
                c.angle = if c.mode & 7 == cd::MANETTE { c.angle + s * pas } else { c.angle + (s * large - c.angle).clamp(-pas, pas) }.clamp(bas, haut);
                gestes.push((*p, Geste::Tient(c.angle)));
            }
        }
        self.coups.retain(|c| c.2 > tick);
        gestes.extend(self.coups.iter().map(|c| (c.0, Geste::Tourne(c.1))));
        e.vie.gestes = gestes;
        self.pousses.retain(|c| c.2 > tick);
        e.vie.pousses = self.pousses.iter().map(|c| (c.0, c.1)).collect();
    }
}

/// D'un engin defait, ce qui fait une piece du monde.
fn garder(v: &mut Vehicule) -> EnginGarde {
    let (ou, q, vit) = v.engin.grille();
    let e = &mut v.engin;
    let reprises = e.machine.reprises();
    let pieces = e.machine.pieces.iter().zip(reprises).filter_map(|((p, x), r)| {
        let mut etat = etat_de(*v.arts.get(p)?, x, e.machine.rotor(*p).map_or((0.0, 0.0), |r| (r.angle as f32, r.vitesse as f32)));
        etat.oublier();
        let tensions = r.tensions.clone();
        let puces = (!r.puces.is_empty()).then(|| crate::science::garder_puces(*p, &r.puces));
        Some(PieceGardee { ou: *p, etat, creux: x.pleine.then(|| crate::science::garder_creux(*p, r)), tensions, puces, recul: x.recul })
    }).collect();
    EnginGarde {
        pieces,
        blocs: v.blocs.iter().map(|(p, b)| (*p, b.0, b.1, e.machine.blocs.get(p).map_or(0.0, |x| x.energie))).collect(),
        courroies: e.machine.courroies.clone(),
        coupes: e.machine.coupes.iter().map(|c| (c.0, c.1 as u8)).collect(),
        commandes: v.commandes.iter().map(|(p, c)| (*p, *c)).collect(),
        chassis: e.machine.libre.filter(|p| e.machine.pieces.contains_key(p)),
        ou,
        q,
        v: vit,
        cales: e.vie.coque.cales.iter().map(|c| c.eau).collect(),
        poches: e.vie.coque.poches.iter().map(|c| [c.temperature, c.part()]).collect(),
    }
}

/// Le role et le poids des blocs qu'il emporte, dans sa grille.
fn bloc_de(blocs: &BTreeMap<P3, (blocks::B, u8)>, p: P3) -> Option<(Bloc, Lest)> {
    let get = |q: P3| blocs.get(&q).copied().unwrap_or((AIR, 0));
    let (b, _) = get(p);
    Some((Bloc::neuf(sc::role(&get, p)?), Lest { kg: shared::pesee::du_bloc(b) }))
}

impl Server {
    pub(crate) fn engin(&self, id: u32) -> Option<&Vehicule> {
        self.world.science.engins.iter().find(|v| v.id == id)
    }
    /// Y a-t-il un engin tout pres : on peut s'y tenir debout.
    pub(crate) fn pres_d_un_engin(&self, p: Vec3) -> bool {
        self.world.science.engins.iter().any(|v| norme(moins(p.to_array(), v.ou())) < v.rayon() + 3.0)
    }

    /// La cle, sur une piece du monde : tout ce qui tient a elle, ou y tourne, s'en detache.
    pub(crate) fn detacher(&mut self, id: u32, pos: P3) -> Option<u32> {
        let dit = shared::usa::dits::dit;
        self.relier_circuits();
        let k = self.world.science.de.get(&pos).copied()?;
        let mut ch = self.world.science.chantiers.remove(&k)?;
        // Qui tient a qui : le noyau ne le dit que d'un engin.
        ch.m.libre = Some(pos);
        ch.m.secouer();
        ch.m.prete(&Bord(Milieu::default()));
        let mut lot: BTreeSet<P3> = BTreeSet::from([pos]);
        let mut file = vec![pos];
        while let Some(p) = file.pop() {
            let liens = ch.m.attaches.iter().filter_map(|(a, b)| if *a == p { Some(*b) } else if *b == p { Some(*a) } else { None });
            // Un bloc tient a tout ce qui le touche : un cable pose sur une batterie part avec elle.
            let bloc = self.world.get(p).is_some_and(|b| b.0 != ap::PIECE);
            let blocs = DIRS6.iter().map(|d| add(p, *d)).filter(|q| self.world.get(*q).is_some_and(|b| embarque(b.0) || bloc && b.0 == ap::PIECE));
            for q in liens.chain(blocs) {
                if lot.insert(q) {
                    file.push(q);
                }
            }
        }
        let (mut a, mut b) = ([i32::MAX; 3], [i32::MIN; 3]);
        for p in &lot {
            (0..3).for_each(|k| (a[k], b[k]) = (a[k].min(p[k]), b[k].max(p[k])));
        }
        ch.m.libre = None;
        if lot.len() > GRAND || (0..3).any(|k| b[k] - a[k] >= sc::GRILLE) {
            ch.m.secouer();
            self.world.science.chantiers.insert(k, ch);
            self.info(id, &dit("C'est trop grand pour bouger d'un bloc.", &[]));
            return None;
        }
        self.world.science.de.retain(|_, v| *v != k);
        let ici = |p: P3| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let mut m = Machine::default();
        m.a_part = true;
        m.rotors = ch.m.rotors.iter().filter(|r| r.pieces.iter().any(|p| lot.contains(p))).cloned().map(|mut r| {
            r.pieces = r.pieces.into_iter().map(ici).collect();
            r.centre = moins(r.centre, a.map(|x| x as f64));
            r.bloque = None;
            r
        }).collect();
        let reprises = ch.m.reprises();
        let (mut arts, mut blocs, mut lests) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        let mut autres = Vec::new();
        for ((p, mut x), r) in std::mem::take(&mut ch.m.pieces).into_iter().zip(reprises) {
            if x.pleine {
                x.reprise = r;
            }
            let art = ch.arts[&p];
            if lot.contains(&p) {
                arts.insert(ici(p), art);
                m.pieces.insert(ici(p), x);
            } else {
                let elan = ch.m.rotors.iter().find(|r| r.pieces.contains(&p)).map_or((0.0, 0.0), |r| (r.angle as f32, r.vitesse as f32));
                self.world.science.etats.insert(p, etat_de(art, &x, elan));
                autres.push(p);
            }
        }
        for p in &lot {
            if let Some((b, m)) = self.world.get(*p).filter(|b| b.0 != ap::PIECE) {
                blocs.insert(ici(*p), (b, m));
            }
        }
        for (p, x) in std::mem::take(&mut ch.m.blocs) {
            if !lot.contains(&p) {
                // Une batterie qui reste garde sa charge, au kilojoule pres.
                if self.world.get(p).is_some_and(|b| b.0 == blocks::VOLT_BLOCK) {
                    self.world.set_art(p, sc::BATTERIE_KJ.saturating_sub((x.energie / 1000.0).ceil() as u64));
                }
                autres.push(p);
            } else if let Some((mut n, l)) = bloc_de(&blocs, ici(p)) {
                if x.energie.is_finite() {
                    n.energie = x.energie;
                }
                m.blocs.insert(ici(p), n);
                lests.insert(ici(p), l);
            }
        }
        for (p, _) in blocs.clone() {
            if let std::collections::btree_map::Entry::Vacant(e) = lests.entry(p) {
                if let Some((mut n, l)) = bloc_de(&blocs, p) {
                    if blocs[&p].0 == blocks::VOLT_BLOCK {
                        n.energie = sc::BATTERIE_KJ.saturating_sub(self.world.art(add(p, a))) as f64 * 1000.0;
                    }
                    e.insert(l);
                    m.blocs.insert(p, n);
                }
            }
        }
        let s = &mut self.world.science;
        let (siennes, reste): (Vec<_>, Vec<_>) = s.courroies.drain(..).partition(|c| lot.contains(&c.0) && lot.contains(&c.1));
        s.courroies = reste;
        s.courroies_dites = false;
        m.courroies = siennes.into_iter().map(|c| (ici(c.0), ici(c.1), c.2)).collect();
        // L'eau reprend sa place.
        let niveau = self.niveau_autour(a, b);
        for p in &lot {
            self.world.set(*p, AIR, 0);
        }
        if let Some(n) = niveau {
            for x in a[0]..=b[0] {
                for z in a[2]..=b[2] {
                    for y in a[1]..=b[1].min(n) {
                        if self.world.get([x, y, z]).is_some_and(|c| c.0 == AIR) {
                            self.world.set([x, y, z], blocks::WATER, 0);
                        }
                    }
                }
            }
        }
        self.world.science.sales.extend(lot.iter().copied().chain(autres));
        self.relier_circuits();
        let v = Vehicule::neuf(Engin::neuf(m, lests, None, a.map(|x| x as f64), [1.0, 0.0, 0.0, 0.0]), arts, blocs);
        let n = v.id;
        self.world.science.engins.push(v);
        self.sound(pos, shared::proto::sound::LEVER, 1);
        Some(n)
    }

    /// Jusqu'ou montait l'eau au bord de cette boite : la plus haute case d'eau dormante qui la touche.
    fn niveau_autour(&self, a: P3, b: P3) -> Option<i32> {
        let mut n: Option<i32> = None;
        for y in a[1]..=b[1] {
            let bord = (a[0] - 1..=b[0] + 1).flat_map(|x| [[x, y, a[2] - 1], [x, y, b[2] + 1]]).chain((a[2]..=b[2]).flat_map(|z| [[a[0] - 1, y, z], [b[0] + 1, y, z]]));
            let (mut eau, mut tout) = (0, 0);
            for p in bord {
                tout += 1;
                eau += self.world.liquid(p).is_some_and(|x| x == (blocks::WATER, 0)) as i32;
            }
            if eau * 2 > tout {
                n = Some(y);
            }
        }
        n
    }

    /// La cle, sur un engin arrete : il reprend sa place dans la grille du monde.
    pub(crate) fn reposer(&mut self, id: u32, eid: u32) -> bool {
        let dit = shared::usa::dits::dit;
        let Some(k) = self.world.science.engins.iter().position(|v| v.id == eid) else { return false };
        let v = &self.world.science.engins[k];
        let c = &v.engin.vie.corps;
        let (w, _) = coupe(&c.v);
        if norme(v.engin.vitesse()) > 0.5 || norme(w) > 0.3 {
            self.info(id, &dit("Il bouge encore : arrête-le d'abord.", &[]));
            return true;
        }
        // Le quart de tour le plus proche.
        let r = matrice(c.q);
        let quart = |n: u8| -> M3 {
            let (x, z) = (shared::hinagata::turn_dir([1, 0, 0], 0, n), shared::hinagata::turn_dir([0, 0, 1], 0, n));
            [0, 1, 2].map(|i| [x[i] as f64, (i == 1) as i32 as f64, z[i] as f64])
        };
        let trace = |n: u8| { let t = quart(n); (0..3).map(|i| scalaire(t[i], r[i])).sum::<f64>() };
        let n = (0..4u8).max_by(|a, b| trace(*a).total_cmp(&trace(*b))).unwrap();
        if (0.5 * (trace(n) - 1.0)).clamp(-1.0, 1.0).acos() > 0.35 {
            self.info(id, &dit("Trop de travers : range-le dans le sens des blocs, bien à plat.", &[]));
            return true;
        }
        let t = quart(n);
        let coin = moins(c.ou, par(&t, c.origine));
        let demi = par(&t, [0.5; 3]);
        let base: V3 = std::array::from_fn(|k| (coin[k] + demi[k] - 0.5).round());
        let la = |p: P3, y: i32| -> P3 { let q = plus(base, par(&t, p.map(|x| x as f64))); [q[0].round() as i32, q[1].round() as i32 + y, q[2].round() as i32] };
        let tout: Vec<P3> = v.engin.machine.pieces.keys().chain(v.blocs.keys()).copied().collect();
        let libre = |y: i32| tout.iter().all(|p| self.world.get(la(*p, y)).is_some_and(|b| items::replaceable(b.0)));
        let Some(y) = [0, 1, -1].into_iter().find(|y| libre(*y)) else {
            self.info(id, &dit("Il n'y a pas la place de le reposer ici.", &[]));
            return true;
        };
        let mut v = self.world.science.engins.remove(k);
        for g in std::mem::take(&mut v.gens) {
            self.lever_du_siege(g.0, &v, g.1);
        }
        let reprises = v.engin.machine.reprises();
        let ti = t.map(|l| l.map(|x| x.round() as i32));
        let glissieres: Vec<(P3, u16, usize)> = v.engin.machine.fluides.coulisseaux.iter().flat_map(|c| { let ordre: Vec<P3> = v.engin.machine.pieces.keys().copied().collect(); c.membres.iter().map(move |m| (ordre[m.0], m.1 as u16, c.axe)).collect::<Vec<_>>() }).collect();
        // Un axe qui change de sens change le signe de ce qui se compte le long de lui.
        let signe = |a: usize| { let d = tourne_i(&ti, geometrie::FACES[2 * a]); if d.iter().sum::<i32>() < 0 { -1.0 } else { 1.0 } };
        for ((p, mut x), mut r) in std::mem::take(&mut v.engin.machine.pieces).into_iter().zip(reprises) {
            for g in &mut r.glisses {
                if let Some(c) = glissieres.iter().find(|c| c.0 == p && c.1 == g.0) {
                    (g.1, g.2) = (g.1 * signe(c.2), g.2 * signe(c.2));
                }
            }
            if x.pleine {
                x.reprise = r;
            }
            let q = la(p, y);
            let vieux = geometrie::tour(x.tour);
            let voulu: [[i32; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| ti[i][k] * vieux[k][j]).sum()));
            let tour = (0..24).find(|k| geometrie::tour(*k) == voulu).unwrap_or(x.tour);
            let art = sc::parure(v.arts[&p], tour);
            let elan = v.engin.machine.rotors.iter().find(|r| r.pieces.contains(&p)).map_or((0.0, 0.0), |r| ((r.angle * signe(r.axe)) as f32, 0.0));
            self.world.set(q, ap::PIECE, sc::meta(&x.analyse.plan));
            self.world.set_art(q, art);
            self.world.science.etats.insert(q, etat_de(art, &x, elan));
            self.world.science.sales.push(q);
        }
        for (p, (b, m)) in &v.blocs {
            let q = la(*p, y);
            self.world.set(q, *b, shared::hinagata::turn_meta(*b, *m, 0, n));
            if *b == blocks::VOLT_BLOCK {
                let j = v.engin.machine.blocs.get(p).map_or(0.0, |x| x.energie);
                self.world.set_art(q, sc::BATTERIE_KJ.saturating_sub((j / 1000.0).ceil() as u64));
            }
            self.world.science.sales.push(q);
        }
        let s = &mut self.world.science;
        s.courroies.extend(v.engin.machine.courroies.iter().map(|c| (la(c.0, y), la(c.1, y), c.2)));
        s.courroies_dites = false;
        self.oublier_engin(&v);
        self.sound(case(v.ou()), shared::proto::sound::LEVER, 0);
        true
    }

    /// Un engin de plus dans ce monde.
    pub(crate) fn nouvel_engin(&mut self, e: Engin, arts: BTreeMap<P3, u64>, ouvrage: Option<u64>) -> u32 {
        let mut v = Vehicule::neuf(e, arts, BTreeMap::new());
        v.ouvrage = ouvrage;
        let id = v.id;
        self.world.science.engins.push(v);
        id
    }
    /// Il s'en va tout entier ; ceux qui y etaient assis se levent.
    pub(crate) fn retirer_engin(&mut self, k: usize) {
        let mut v = self.world.science.engins.remove(k);
        for g in std::mem::take(&mut v.gens) {
            self.lever_du_siege(g.0, &v, g.1);
        }
        self.oublier_engin(&v);
    }

    /// Dit a qui le connaissait qu'il n'est plus la.
    fn oublier_engin(&self, v: &Vehicule) {
        for c in v.vus.keys().filter_map(|k| self.clients.get(k)) {
            c.send(ServerMsg::EnginParti { id: v.id });
        }
    }

    /// Un clic sur un engin : la cle le repose, l'outil ou le seau sert comme sur une piece du monde ; la main vide s'assied, prend
    /// une commande, lance un rotor ; accroupi, elle pousse.
    pub(crate) fn engin_use(&mut self, id: u32, eid: u32, piece: P3, face: P3, ou: [f32; 3], coup: bool) {
        let dit = shared::usa::dits::dit;
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && c.window == Win::None) else { return };
        let (accroupi, tenu, regard, oeil) = (c.sneaking, c.inv[c.sel], [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()], c.eye());
        let assis = c.riding == Some(eid);
        let Some(k) = self.world.science.engins.iter().position(|v| v.id == eid) else { return };
        let v = &self.world.science.engins[k];
        if !v.engin.machine.pieces.contains_key(&piece) && !v.blocs.contains_key(&piece) || !ou.iter().all(|x| x.is_finite()) {
            return;
        }
        if c.chez_lui(Vec3::from(v.engin.monde(v.milieu(piece)))).distance(oeil) > BRAS {
            return;
        }
        let ou = ou.map(|x| x * v.cote() as f32);
        self.world.science.engins[k].reveiller();
        let case_ = sc::case_d_engin(eid, piece);
        if coup && self.world.science.engins[k].ouvrage.is_some() {
            return self.reprendre_ouvrage(id, k);
        }
        if coup {
            // La cle en defait une piece ; les autres outils n'y peuvent rien.
            if tenu.is_some_and(|s| s.id == ap::CLE_MECANICIEN) {
                self.defaire_une_piece(id, k, piece);
            }
            return;
        }
        match tenu.map(|s| s.id) {
            Some(ap::CLE_MECANICIEN) if self.world.science.engins[k].ouvrage.is_some() => return self.reprendre_ouvrage(id, k),
            Some(ap::CLE_MECANICIEN) => {
                self.reposer(id, eid);
                return;
            }
            Some(s) if crate::science::instrument(s) => return,
            Some(s) if s == items::HIDAMA || s == items::FLINT || s == blocks::TORCH as items::Id || s == items::WATER_BUCKET || shared::lots::au_four(s, accroupi) || s == ap::LOT => {
                self.piece_use(id, case_, face);
                return;
            }
            _ => {}
        }
        // Un levier, un bouton.
        if let Some((b, m)) = self.world.science.engins[k].blocs.get(&piece).copied().filter(|b| b.0 == blocks::LEVER || blocks::is_button(b.0)) {
            let tick = self.tick;
            let v = &mut self.world.science.engins[k];
            let on = if b == blocks::LEVER { m ^ 1 } else { m | 1 };
            v.actionner(piece, on);
            if b != blocks::LEVER {
                v.relaches.push((piece, tick + 20));
            }
            let v = &self.world.science.engins[k];
            let au = case(v.engin.monde(v.milieu(piece)));
            self.sound(au, if b == blocks::LEVER { shared::proto::sound::LEVER } else { shared::proto::sound::BUTTON }, 0);
            return;
        }
        let tick = self.tick;
        let v = &mut self.world.science.engins[k];
        let rotor = v.engin.machine.rotors.iter().find(|r| r.pieces.contains(&piece)).map(|r| (r.pieces[0], r.axe));
        if accroupi && !(assis && rotor.is_some()) {
            // Un homme qui marche n'en pousse plus autant.
            let d = geometrie::unite([regard[0], 0.0, regard[2]]);
            let vite = scalaire(v.vitesse_en(v.milieu(piece)), d).max(0.0);
            let f = EPAULE.min(300.0 / vite.max(0.1));
            v.pousses.push((ou.map(|x| x as f64), fois(d, f), tick + 8));
            return;
        }
        if let Some((chef, a)) = rotor {
            if !assis {
                v.coups.push((piece, if scalaire(regard, axe((a + 1) % 3)) < 0.0 { -1.0 } else { 1.0 }, tick + 10));
                return;
            }
            // Chaque clic donne au pilote une autre facon de tenir ce rotor.
            let f = v.gens.iter().find(|g| g.0 == id).map_or([1, 0, 0], |g| g.2);
            let lateral = a != 1 && f[a] == 0;
            let modes: &[u8] = if a == 1 { &[cd::BARRE, cd::MANETTE, cd::LEVIER] } else if lateral { &[cd::PEDALES, cd::LEVIER, cd::BARRE, cd::MANETTE] } else { &[cd::BARRE, cd::MANETTE] };
            // Chacune, puis la meme a l'envers.
            let suite: Vec<u8> = modes.iter().flat_map(|m| [*m, *m | cd::INVERSE]).collect();
            let vieux = v.engin.machine.rotors.iter().find(|r| r.pieces[0] == chef).and_then(|r| r.pieces.iter().find_map(|p| v.commandes.remove(p)));
            let mode = match vieux {
                None => suite[0],
                Some(c) => suite.iter().position(|m| *m == c.mode).and_then(|k| suite.get(k + 1)).copied().unwrap_or(0),
            };
            if mode != 0 {
                v.commandes.insert(chef, Commande { mode, angle: vieux.map_or(0.0, |c| c.angle) });
            }
            v.change = true;
            let mot = match mode & 7 {
                cd::PEDALES => "Tu le fais tourner : avancer et reculer.",
                cd::LEVIER => "Un levier dans ta main : avancer et reculer.",
                cd::BARRE => "Une barre dans ta main : gauche et droite.",
                cd::MANETTE => "Une manette : sauter et courir. Elle reste où tu la laisses.",
                _ => "Tu ne le tiens plus.",
            };
            let mot = if mode & cd::INVERSE != 0 { format!("{} {}", dit(mot, &[]), dit("(à l'envers)", &[])) } else { dit(mot, &[]) };
            self.info(id, &mot);
            return;
        }
        if assis {
            return;
        }
        // S'asseoir : la ou l'on a clique, sur le dessus de la piece.
        let place: V3 = [ou[0] as f64, if face[1] > 0 { ou[1] as f64 } else { ou[1] as f64 + 0.1 }, ou[2] as f64];
        let d = retour(&matrice(v.engin.vie.corps.q), regard);
        let vers = if d[0].abs() > d[2].abs() { [d[0].signum() as i32, 0, 0] } else { [0, 0, d[2].signum() as i32] };
        self.set_ride(id, None);
        let v = &mut self.world.science.engins[k];
        v.gens.push((id, place, vers));
        v.change = true;
        if let Some(c) = self.clients.get_mut(&id) {
            c.riding = Some(eid);
            c.steer = 0;
            c.send(ServerMsg::Ride { id: Some(eid) });
        }
    }

    /// La cle defait cette piece : elle va dans le sac de qui la tient, le reste se relie de nouveau.
    fn defaire_une_piece(&mut self, id: u32, k: usize, piece: P3) {
        let v = &mut self.world.science.engins[k];
        let au = v.engin.monde(v.milieu(piece));
        v.engin.machine.retirer(piece);
        v.engin.machine.secouer();
        v.engin.lests.remove(&piece);
        v.engin.machine.blocs.remove(&piece);
        let objet = match (v.arts.remove(&piece), v.blocs.remove(&piece)) {
            (Some(a), _) => Some(sc::objet(sc::cle_de(a), 1)),
            (_, Some(b)) => Some(Stack::new(b.0 as items::Id, 1)),
            _ => None,
        };
        // Une courroie sans poulie tombe avec elle.
        let n = v.engin.machine.courroies.len();
        v.engin.machine.courroies.retain(|c| c.0 != piece && c.1 != piece);
        let courroies = n - v.engin.machine.courroies.len();
        v.change = true;
        self.sound(case(au), shared::proto::sound::BLOC, shared::proto::sound::BLOC_BALANCE);
        if self.clients.get(&id).is_none_or(|c| c.mode != shared::rules::CREATIVE) {
            for st in objet.into_iter().chain((courroies > 0).then(|| Stack::new(ap::COURROIE, courroies as _))) {
                self.spawn_drop(Vec3::from(au), Vec3::ZERO, st, 0.2);
            }
        }
    }

    /// Quelqu'un se leve : il est debout la ou il etait assis.
    fn lever_du_siege(&mut self, id: u32, v: &Vehicule, place: V3) {
        let p = plus(v.engin.monde(place), [0.0, 0.1, 0.0]);
        if self.clients.get(&id).is_none_or(|c| c.riding != Some(v.id)) {
            return;
        }
        self.set_ride(id, None);
        if let Some(c) = self.clients.get_mut(&id) {
            c.pos = c.chez_lui(Vec3::from(p)).to_array();
            c.fall_peak = c.pos[1];
            c.moved = true;
            let pos = c.pos;
            c.send(ServerMsg::Teleport { pos });
        }
    }
    /// Il a demande a descendre.
    pub(crate) fn quitter_engin(&mut self, id: u32, eid: u32) -> bool {
        let Some(k) = self.world.science.engins.iter().position(|v| v.id == eid) else { return false };
        let mut v = self.world.science.engins.remove(k);
        if let Some(n) = v.gens.iter().position(|g| g.0 == id) {
            let g = v.gens.remove(n);
            v.change = true;
            self.lever_du_siege(id, &v, g.1);
        }
        v.reveiller();
        self.world.science.engins.insert(k, v);
        true
    }

    /// Un vingtieme de seconde de tous les engins de ce monde.
    pub(crate) fn tick_engins(&mut self) {
        if self.world.science.engins.is_empty() {
            return;
        }
        let mut l = std::mem::take(&mut self.world.science.engins);
        let mut neufs = Vec::new();
        for v in &mut l {
            let t = Instant::now();
            self.avancer_engin(v, &mut neufs);
            v.cout += 0.05 * (t.elapsed().as_secs_f64() * 1e3 - v.cout);
        }
        let (restent, finis): (Vec<_>, Vec<_>) = l.into_iter().partition(|v| !v.engin.machine.pieces.is_empty());
        for mut v in finis {
            for g in std::mem::take(&mut v.gens) {
                self.lever_du_siege(g.0, &v, g.1);
            }
            self.oublier_engin(&v);
        }
        self.world.science.engins = restent;
        self.world.science.engins.extend(neufs);
        self.dire_engins();
    }

    /// Le monde est-il charge autour de lui ? Loin au-dessus du sol, il n'y a rien a charger.
    fn monde_charge(&self, p: V3, rayon: f64) -> bool {
        let terre = self.dim == shared::terre::GLOBE;
        [[0.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].iter().all(|d| {
            let q = case([p[0] + d[0] * rayon, p[1] - 0.7 * rayon, p[2] + d[1] * rayon]);
            if !terre {
                return self.world.chunks.contains_key(&(q[0] >> 4, q[2] >> 4));
            }
            self.world.cube_charge(q.map(|x| x >> 4)) || q[1] > 9_000 || shared::planete::source::source().is_some_and(|s| q[1] > s.sol(q[0], q[2]).0 + 40)
        })
    }

    fn avancer_engin(&mut self, v: &mut Vehicule, neufs: &mut Vec<Vehicule>) {
        let tick = self.tick;
        let n = v.gens.len();
        v.gens.retain(|g| self.clients.get(&g.0).is_some_and(|c| c.riding == Some(v.id) && !c.dead && c.dim == self.dim));
        v.change |= v.gens.len() != n;
        let touches = v.gens.iter().filter_map(|g| self.clients.get(&g.0)).fold(0, |a, c| a | c.steer);
        v.mener(touches, tick);
        for (p, _) in v.relaches.iter().filter(|r| r.1 <= tick).copied().collect::<Vec<_>>() {
            let m = v.blocs.get(&p).map_or(0, |b| b.1);
            v.actionner(p, m & !1);
        }
        v.relaches.retain(|r| r.1 > tick);
        v.bouge = false;
        // Ce qui dort se relit une fois par seconde.
        if v.sommeil > 40 && (tick + v.id as u64) % TPS as u64 != 0 && v.engin.vie.gestes.is_empty() && v.engin.vie.pousses.is_empty() {
            return;
        }
        let (ou, rayon) = (v.ou(), v.rayon());
        if !self.monde_charge(ou, rayon) {
            return;
        }
        // Ceux qu'il porte : assis, ou debout sur lui.
        v.engin.vie.passagers = v.gens.iter().map(|g| (plus(g.1, [0.0, 0.35, 0.0]), HOMME)).collect();
        for c in self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim && c.riding.is_none() && c.on_ground && !c.fly) {
            let p = c.pos;
            if norme(moins(p, ou)) > rayon + 2.0 {
                continue;
            }
            let q = v.grille(p);
            if v.engin.machine.pieces.contains_key(&case(plus(q, [0.0, -0.1, 0.0]))) {
                v.engin.vie.passagers.push((plus(q, [0.0, 0.9, 0.0]), HOMME));
            }
        }
        if (tick + v.id as u64) % TPS as u64 == 0 {
            self.soleil_d_engin(v);
        }
        let avant: Vec<V3> = v.gens.iter().map(|g| v.vitesse_en(g.1)).collect();
        {
            let monde = Alentour::neuf(self, ou, rayon);
            v.air = monde.air;
            v.engin.avancer(DT, &monde);
        }
        if v.engin.machine.pieces.is_empty() {
            self.ramasser_les_restes(v, neufs);
            return;
        }
        let c = &mut v.engin.vie.corps;
        if !c.ou.iter().chain(&c.v).chain(&c.q).all(|x| x.is_finite()) {
            // Jamais vu ; mais un nombre perdu ne doit pas perdre le monde.
            eprintln!("engin {} : mouvement perdu, il est remis ou il etait", v.id);
            (c.ou, c.q, c.v) = (ou, [1.0, 0.0, 0.0, 0.0], [0.0; 6]);
            c.vitesses.iter_mut().for_each(|x| *x = 0.0);
        }
        if self.dim == shared::terre::GLOBE {
            self.passer_les_bords(v, ou);
        }
        self.ramasser_les_restes(v, neufs);
        self.effets_d_engin(v);
        // Ce qui l'arrete d'un coup blesse ceux qu'il porte : la chute qui donnerait cette vitesse.
        for (g, a) in v.gens.clone().iter().zip(avant) {
            let dv = norme(moins(v.vitesse_en(g.1), a));
            if dv > 6.0 {
                let mal = (dv * dv / (2.0 * sc::unites::G) - 3.0).floor();
                if mal > 0.0 {
                    self.hurt(g.0, mal, blessure::Dmg::Fall, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                }
            }
        }
        self.heurter_les_vivants(v);
        let c = &v.engin.vie.corps;
        let calme = c.v.iter().all(|x| x.abs() < 0.02) && c.vitesses.iter().all(|x| x.abs() < 0.03) && v.engin.machine.calme && v.engin.machine.jets.is_empty() && v.engin.vie.pousses.is_empty()
            // (Une toile qui se gonfle ou retombe se montre.)
            && v.toiles().all(|p| p.part() < 0.031 && p.temperature < v.air.temperature + 1.0);
        v.sommeil = if calme { v.sommeil + 1 } else { 0 };
        v.bouge = v.sommeil < 3;
        // Le pilote voit de son siege.
        for g in v.gens.clone() {
            self.placer_passager(g.0, v.engin.monde(g.1));
        }
    }

    /// Tres haut, le monde plat se deforme : on avance dans l'espace, et l'on relit sa place. Partout, un bord se passe.
    fn passer_les_bords(&mut self, v: &mut Vehicule, avant: V3) {
        let c = &mut v.engin.vie.corps;
        let mat = |m: glam::DMat3| -> M3 { let t = m.to_cols_array_2d(); transposee(&t) };
        if avant[1] > HAUT {
            let (a, d) = (Vec3::from(avant), Vec3::from(c.ou) - Vec3::from(avant));
            let r = repere(a);
            let b = globe::a_plat(globe::monde(a) + r * d);
            let tourne_ = repere(b).transpose() * r;
            c.ou = b.to_array();
            c.q = quaternion(&sc::engin::corps::produit(&mat(tourne_), &matrice(c.q)));
            return;
        }
        if let Some(t) = globe::traverser(Vec3::from(c.ou), globe::JEU) {
            let m = repere(t.pos).transpose() * repere(Vec3::from(c.ou));
            c.ou = t.pos.to_array();
            c.q = quaternion(&sc::engin::corps::produit(&mat(m), &matrice(c.q)));
        }
    }

    /// Un passager est ou son siege l'emmene ; s'il change de face, son client recoit tout de nouveau.
    fn placer_passager(&mut self, id: u32, p: V3) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let (a, b) = (Vec3::from(c.pos), Vec3::from(p));
        c.fall_peak = p[1];
        c.on_ground = true;
        if shared::terre::globe(c.dim) && globe::piece(a) != globe::piece(b) {
            let regard = globe::vers_piece(a, globe::piece(b)).map(|t| t.regard(c.yaw, c.pitch));
            (c.pos, c.prev, c.moved) = (p, p, true);
            if let Some((yaw, pitch, _)) = regard {
                (c.yaw, c.pitch) = (yaw, pitch);
            }
            self.resync(id);
            return;
        }
        c.pos = p;
        c.moved = true;
    }

    /// Ce qui s'en est separe vit sa vie ; ce qui en est tombe se ramasse, s'il est entier.
    fn ramasser_les_restes(&mut self, v: &mut Vehicule, neufs: &mut Vec<Vehicule>) {
        for t in std::mem::take(&mut v.engin.tombes) {
            let au = Vec3::from(t.place);
            self.puffs("nuage", t.place, [0.3; 3], 0.05, 12);
            self.sound(case(t.place), shared::proto::sound::BLOC, shared::proto::sound::BLOC_BALANCE);
            // (La miette d'un ouvrage fin ne se ramasse pas : son plan ne fait pas un bloc.)
            let objet = match (v.arts.get(&t.ou).filter(|_| v.ouvrage.is_none()), v.blocs.get(&t.ou)) {
                (Some(a), _) => Some(sc::objet(sc::cle_de(*a), 1)),
                (_, Some(b)) => Some(Stack::new(b.0 as items::Id, 1)),
                _ => None,
            };
            if let Some(st) = objet.filter(|_| t.entiere) {
                self.spawn_drop(au, Vec3::from(t.vitesse), st, 0.5);
            }
        }
        for mut e in std::mem::take(&mut v.engin.debris) {
            let tombes = std::mem::take(&mut e.tombes);
            v.engin.tombes.extend(tombes);
            let siennes = |p: &P3| e.machine.pieces.contains_key(p) || e.lests.contains_key(p);
            let arts = v.arts.iter().filter(|x| siennes(x.0)).map(|(p, a)| (*p, *a)).collect();
            let blocs = v.blocs.iter().filter(|x| siennes(x.0)).map(|(p, b)| (*p, *b)).collect();
            let commandes: BTreeMap<P3, Commande> = v.commandes.iter().filter(|x| siennes(x.0)).map(|(p, c)| (*p, *c)).collect();
            let mut n = Vehicule::neuf(e, arts, blocs);
            n.commandes = commandes;
            n.ouvrage = v.ouvrage;
            // Chacun reste sur le morceau ou il est assis.
            let pres = |e: &Engin, p: V3| e.vie.ordre.iter().map(|q| norme(moins(milieu_de(*q, cote_de(e)), p))).fold(f64::INFINITY, f64::min);
            let (partent, restent): (Vec<_>, Vec<_>) = std::mem::take(&mut v.gens).into_iter().partition(|g| pres(&n.engin, g.1) < pres(&v.engin, g.1));
            (v.gens, n.gens) = (restent, partent);
            for g in &n.gens {
                if let Some(c) = self.clients.get_mut(&g.0) {
                    c.riding = Some(n.id);
                    c.send(ServerMsg::Ride { id: Some(n.id) });
                }
            }
            neufs.push(n);
            v.change = true;
        }
        let pieces = &v.engin.machine.pieces;
        let n = v.arts.len() + v.blocs.len();
        v.arts.retain(|p, _| pieces.contains_key(p));
        let lests = &v.engin.lests;
        v.blocs.retain(|p, _| lests.contains_key(p));
        v.change |= v.arts.len() + v.blocs.len() != n;
    }

    /// Le soleil sur ses panneaux ; ses batteries pleines ne prennent plus rien.
    fn soleil_d_engin(&mut self, v: &mut Vehicule) {
        for (p, (b, _)) in &v.blocs {
            let e = if *b == blocks::SUNDIAL { self.soleil_sur(v.engin.monde(plus(v.milieu(*p), [0.0, 0.5, 0.0]))) } else { 0.0 };
            let Some(x) = v.engin.machine.blocs.get_mut(p) else { continue };
            match b {
                b if *b == blocks::SUNDIAL => {
                    if sc::ensoleiller(x, e) {
                        v.engin.machine.calme = false;
                    }
                }
                b if *b == blocks::VOLT_BLOCK => x.energie = x.energie.min(sc::BATTERIE_KJ as f64 * 1000.0),
                _ => {}
            }
        }
    }

    /// Ce qu'on en voit et qu'on en entend : ses jets, sa fumee, ce qui y claque, y fond ou y creve.
    fn effets_d_engin(&mut self, v: &mut Vehicule) {
        use shared::proto::sound as so;
        let tick = self.tick;
        let cote = v.cote();
        let e = &mut v.engin;
        let evenements = std::mem::take(&mut e.machine.evenements);
        let sorties = std::mem::take(&mut e.machine.fluides.sorties);
        let c = &e.vie.corps;
        let r = matrice(c.q);
        let feu: BTreeSet<P3> = e.machine.moteurs.iter().flat_map(|m| m.pieces()).collect();
        for j in e.machine.jets.iter().filter(|j| j.force > 20.0) {
            let vers = par(&r, j.vers);
            let au = plus(e.monde(j.ou), fois(vers, 0.4));
            let n = (j.force / 400.0).clamp(1.0, 6.0) as u16;
            if feu.contains(&j.bloc) || j.chaud > 800.0 {
                self.puffs("flamme", au, [0.12; 3], 0.05, 2 * n);
                self.puffs("grande_fumee", plus(au, vers), [0.35; 3], 0.03, n);
                if tick % 8 == 0 {
                    self.sound(case(au), so::BLOC, so::BLOC_HITODAMA_ETEINTE);
                }
            } else if j.debit > 0.5 {
                self.puffs(if j.chaud > 370.0 { "nuage" } else { "eclaboussure" }, au, [0.15; 3], 0.1, 3 * n);
            }
        }
        for (p, s) in sorties {
            let au = e.monde(milieu_de(p, cote));
            if s.fumee / DT > 5e-4 && s.chaud > 330.0 && tick % 6 == 0 {
                self.puffs("fumee", au, [0.15; 3], 0.01, 2);
            }
            if s.flamme / DT > 2e3 && s.chaud > 700.0 && tick % 4 == 0 {
                self.puffs("flamme", au, [0.14, 0.1, 0.14], 0.02, (s.flamme / DT / 1e4).clamp(1.0, 5.0) as u16);
            }
            if s.vapeur / DT > 2e-3 && tick % 2 == 0 {
                self.puffs("nuage", au, [0.2; 3], 0.03, 2);
            }
            if s.eau / DT > 0.05 && tick % 2 == 0 {
                self.puffs("eau_qui_tombe", au, [0.1; 3], 0.0, 4);
            }
        }
        let mut dire = tick % 10 == 0;
        for x in evenements {
            let place = |p: P3| e.monde(milieu_de(p, cote));
            match x {
                Evenement::Claque { ou, .. } => self.sound(case(place(ou)), so::LEVER, 0),
                Evenement::PrendFeu { ou, .. } => self.puffs("flamme", place(ou), [0.3; 3], 0.02, 12),
                Evenement::Fond { ou, .. } | Evenement::Brule { ou, .. } | Evenement::Perce { ou, .. } => {
                    self.sound(case(place(ou)), so::BLOC, so::BLOC_HITODAMA_ETEINTE);
                    self.puffs("fumee", place(ou), [0.2; 3], 0.02, 8);
                    dire = true;
                }
                Evenement::Creve { ou, energie, .. } => self.explode(Vec3::from(place(ou)), (1.2 * (energie / 3e6).cbrt()).clamp(0.4, 8.0)),
                Evenement::Eclate { ou } => self.explode(Vec3::from(place(ou)), 1.5),
                Evenement::Use { .. } | Evenement::FilFond { .. } => {}
            }
        }
        let choc = e.vie.chocs.iter().map(|c| c.energie).fold(0.0, f64::max);
        if choc > 200.0 {
            self.sound(case(c.ou), so::BLOC, so::BLOC_BALANCE);
        }
        if dire {
            let list = crate::science::vues(&e.machine, 1.0, false, |p| sc::case_d_engin(v.id, p));
            for l in list.chunks(256) {
                for c in v.vus.keys().filter_map(|k| self.clients.get(k)) {
                    c.send(ServerMsg::Pieces { list: l.to_vec() });
                }
            }
        }
    }

    /// Qui se trouve sur son chemin le prend de plein fouet.
    fn heurter_les_vivants(&mut self, v: &Vehicule) {
        if norme(v.engin.vitesse()) < 3.0 {
            return;
        }
        let (ou, rayon) = (v.ou(), v.rayon());
        let touche = |p: V3, haut: f64| -> Option<V3> {
            if norme(moins(p, ou)) > rayon + 2.0 {
                return None;
            }
            [0.2, 0.5, 0.9].iter().map(|k| v.grille(plus(p, [0.0, k * haut, 0.0])))
                // (De la toile s'ecarte : elle ne blesse personne.)
                .find(|q| v.engin.machine.pieces.get(&case(*q)).is_some_and(|p| !p.analyse.morceaux.iter().all(|x| x.corps.toile()))).map(|q| v.vitesse_en(q))
        };
        let gens: Vec<(u32, V3)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.riding.is_none() && !(c.on_ground && v.engin.machine.pieces.contains_key(&case(plus(v.grille(c.pos), [0.0, -0.3, 0.0]))))).filter_map(|(id, c)| Some((*id, touche(c.pos, 1.8)?))).collect();
        let mal = |u: V3| (norme(u).powi(2) / (2.0 * sc::unites::G)).floor();
        for (id, u) in gens {
            if mal(u) >= 1.0 {
                self.hurt(id, mal(u), blessure::Dmg::FallingBlock, Vec3::from(fois(u, 0.05)), false, shared::proto::blow::PLAIN);
            }
        }
        let betes: Vec<(u32, V3)> = self.mobs.iter().filter(|m| m.hp > 0.0).filter_map(|m| Some((m.id, touche(m.pos.to_array(), 1.0)?))).collect();
        for (id, u) in betes {
            if mal(u) >= 1.0 {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.vel = m.vel * 0.3 + Vec3::from(u) * 0.8;
                    m.hp -= mal(u);
                }
            }
        }
    }

    /// Montre a chacun les engins qui l'entourent, et ou ils en sont.
    fn dire_engins(&mut self) {
        let mut l = std::mem::take(&mut self.world.science.engins);
        for v in &mut l {
            v.vus.retain(|id, _| self.clients.get(id).is_some_and(|c| c.ready && c.dim == self.dim));
            if v.change || v.vus.is_empty() {
                v.repere = v.engin.vie.corps.origine;
            }
            let (vue, pose) = (std::cell::OnceCell::new(), std::cell::OnceCell::new());
            for (id, c) in self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim) {
                let pres = c.riding == Some(v.id) || c.loin_de(Vec3::from(v.ou())) < VUE;
                let grille = c.sa_grille();
                match (pres, v.vus.get(id).copied()) {
                    (true, None) => c.send(ServerMsg::Engin(Box::new(vue.get_or_init(|| v.vue()).clone()))),
                    (true, Some(_)) if v.change => c.send(ServerMsg::Engin(Box::new(vue.get_or_init(|| v.vue()).clone()))),
                    (true, Some(g)) if v.bouge || g != grille => c.send(ServerMsg::EnginPos { id: v.id, pose: pose.get_or_init(|| v.pose()).clone() }),
                    (false, Some(_)) => c.send(ServerMsg::EnginParti { id: v.id }),
                    _ => {}
                }
                if pres {
                    v.vus.insert(*id, grille);
                } else {
                    v.vus.remove(id);
                }
            }
            v.change = false;
        }
        self.world.science.engins = l;
    }

    // ---------------------------------------------------------------- la sauvegarde

    pub(crate) fn save_engins(&mut self) {
        let Some(dir) = self.world.dir.clone() else { return };
        let f = dir.join(ENGINS);
        if self.world.science.engins.is_empty() && !f.exists() {
            return;
        }
        let l: Vec<EnginGarde> = self.world.science.engins.iter_mut().map(garder).collect();
        if let Ok(b) = bincode::serialize(&(l, &self.world.science.courroies, self.world.science.engins.iter().map(|v| v.ouvrage).collect::<Vec<_>>())) {
            disque::ecrire_en_gardant_plus_tard(f, b);
        }
    }

    pub(crate) fn load_engins(&mut self) {
        let Some(b) = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(ENGINS))) else { return };
        // (Avant les ouvrages, il n'y avait que deux listes.)
        type Vieux = (Vec<EnginGarde>, Vec<(P3, P3, bool)>);
        let lu = bincode::deserialize::<(Vec<EnginGarde>, Vec<(P3, P3, bool)>, Vec<Option<u64>>)>(&b).or_else(|_| bincode::deserialize::<Vieux>(&b).map(|(l, c)| (l, c, Vec::new())));
        let Ok((l, courroies, ouvrages)) = lu else {
            eprintln!("engins.bin ne se lit pas : les engins de ce monde sont laisses de cote");
            return;
        };
        self.world.science.courroies = courroies;
        self.world.science.courroies_dites = false;
        for (rang, g) in l.into_iter().enumerate() {
            let mut m = Machine::default();
            m.a_part = true;
            let (mut arts, mut blocs, mut lests, mut tournent) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), Vec::new());
            for x in g.pieces {
                let Some(a) = self.plans.get(&sc::cle_de(x.etat.art())).cloned() else { continue };
                let mut p = sc::Posee::neuve(a, sc::tour_de(x.etat.art()), 288.0);
                tournent.push((x.ou, x.etat.elan()));
                arts.insert(x.ou, x.etat.art());
                x.etat.rendre(&mut p);
                if let Some(c) = x.creux {
                    (p.pleine, p.reprise) = (true, crate::science::rendre_creux(c).1);
                }
                p.reprise.tensions = x.tensions;
                if let Some(c) = x.puces {
                    p.reprise.puces = crate::science::rendre_puces(c).1;
                }
                p.recul = x.recul;
                m.pieces.insert(x.ou, p);
            }
            for (p, b, meta, _) in &g.blocs {
                blocs.insert(*p, (*b, *meta));
            }
            for (p, _, _, j) in &g.blocs {
                if let Some((mut n, l)) = bloc_de(&blocs, *p) {
                    if blocs[p].0 == blocks::VOLT_BLOCK {
                        n.energie = *j;
                    }
                    m.blocs.insert(*p, n);
                    lests.insert(*p, l);
                }
            }
            if m.pieces.is_empty() {
                continue;
            }
            m.courroies = g.courroies;
            m.coupes = g.coupes.into_iter().map(|c| (c.0, c.1 as usize)).collect();
            let mut e = Engin::neuf(m, lests, g.chassis, g.ou, g.q);
            for (p, (angle, vitesse)) in tournent {
                if let Some(r) = e.machine.rotors.iter_mut().find(|r| r.pieces[0] == p) {
                    (r.angle, r.vitesse) = (angle, vitesse);
                }
            }
            for (a, b) in e.vie.coque.cales.iter_mut().zip(&g.cales) {
                a.eau = *b;
            }
            for (a, b) in e.vie.coque.poches.iter_mut().zip(&g.poches) {
                a.temperature = b[0];
                a.plein = b[1].clamp(0.0, 1.0) * a.volume;
            }
            e.refaire(g.ou, g.q, g.v);
            let mut v = Vehicule::neuf(e, arts, blocs);
            v.commandes = g.commandes.into_iter().collect();
            v.ouvrage = ouvrages.get(rang).copied().flatten();
            self.world.science.engins.push(v);
        }
    }

    // ---------------------------------------------------------------- les courroies

    /// Une courroie en main : une poulie, puis l'autre ; accroupi, elle se croise. Deux fois la meme : on l'en retire.
    pub(crate) fn courroie_use(&mut self, id: u32, pos: P3) {
        let dit = shared::usa::dits::dit;
        self.relier_circuits();
        let croisee = self.clients.get(&id).is_some_and(|c| c.sneaking);
        let Some(debut) = self.world.science.bouts.remove(&id).filter(|p| self.world.get(*p).is_some_and(|b| b.0 == ap::PIECE)) else {
            self.world.science.bouts.insert(id, pos);
            self.info(id, &dit("Touche maintenant l'autre poulie.", &[]));
            return;
        };
        if debut == pos {
            let (otees, restent): (Vec<_>, Vec<_>) = self.world.science.courroies.drain(..).partition(|c| c.0 == pos || c.1 == pos);
            self.world.science.courroies = restent;
            self.world.science.courroies_dites = false;
            self.world.science.sales.push(pos);
            if !otees.is_empty() {
                self.give(id, Stack::new(ap::COURROIE, otees.len() as _));
                self.info(id, &dit("La courroie est ôtée.", &[]));
            }
            return;
        }
        // Le rotor dont elle est, si son moyeu est bien au milieu du bloc : son axe.
        let axe_de = |p: P3| {
            let r = self.world.science.chantiers.get(self.world.science.de.get(&p)?)?.m.rotor(p)?;
            let c = moins(milieu(p), r.centre);
            (0..3).all(|k| k == r.axe || c[k].abs() < 0.01).then_some(r.axe)
        };
        let loin = norme(moins(milieu(pos), milieu(debut)));
        match (axe_de(debut), axe_de(pos)) {
            (Some(a), Some(b)) if a == b && pos[a] == debut[a] && (1.5..=8.1).contains(&loin) => {
                let s = &mut self.world.science;
                s.courroies.push((debut, pos, croisee));
                s.courroies_dites = false;
                s.sales.extend([debut, pos]);
                self.sound(pos, shared::proto::sound::LEVER, 1);
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
                    c.inv[c.sel] = c.inv[c.sel].filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
                    c.inv_dirty = true;
                }
            }
            _ => self.info(id, &dit("Une courroie va d'une poulie à une autre, face à face, à huit mètres au plus.", &[])),
        }
    }

    /// Les courroies de ce monde, a ceux qui n'en savent pas la derniere liste.
    pub(crate) fn dire_courroies(&mut self) {
        let s = &mut self.world.science;
        if !std::mem::replace(&mut s.courroies_dites, true) {
            let get = |p: &P3| self.world.get(*p).is_none_or(|b| b.0 == ap::PIECE);
            let (l, laches): (Vec<_>, Vec<_>) = self.world.science.courroies.iter().copied().partition(|c| get(&c.0) && get(&c.1));
            self.world.science.courroies = l;
            // Une poulie n'est plus la : sa courroie tombe.
            for c in laches {
                self.spawn_drop(Vec3::from(milieu(c.0)), Vec3::ZERO, Stack::new(ap::COURROIE, 1), 0.5);
            }
            self.broadcast(ServerMsg::Courroies { list: self.world.science.courroies.clone() }, None);
        }
    }
}

impl Vehicule {
    /// Un levier ou un bouton change : le contact aussi.
    fn actionner(&mut self, p: P3, m: u8) {
        let Some(b) = self.blocs.get_mut(&p) else { return };
        b.1 = m;
        if let (Some((n, _)), Some(x)) = (bloc_de(&self.blocs, p), self.engin.machine.blocs.get_mut(&p)) {
            if let Role::Contact { .. } = n.role {
                x.role = n.role;
            }
        }
        self.engin.machine.calme = false;
        self.sommeil = 0;
        self.change = true;
    }
}

#[cfg(test)]
#[path = "engins_essais.rs"]
mod essais;
