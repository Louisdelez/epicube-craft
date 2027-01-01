//! Ce qui remplit les creux des pieces, et y coule : l'eau, la vapeur, l'air. Rien n'y est nomme : une chaudiere est un creux ferme
//! que le feu chauffe, un tuyau un creux ouvert aux deux bouts, une pompe une partie qui coulisse et deux clapets.
//!
//! - Les creux de chaque piece se decoupent en volumes (`inonder`). Un creux largement ouvert au dehors ne retient de l'eau que
//!   sous son bord ; le reste de ses cases, c'est le dehors.
//! - Un volume tient de l'air, de l'eau et de l'energie (`eau::Etat`) ; l'eau y est en bas, a son niveau.
//! - La ou deux volumes se touchent, une ouverture. Ce qui y passe vient de la pression de chaque cote a cette hauteur, freine
//!   par l'inertie, les parois et les coudes (Bernoulli, Darcy, Idelchik) ; un gaz n'y va pas plus vite que le son.
//! - Ce qui coulisse (`Coulisseau`) avance sous la pression, la pesanteur et les cames des rotors. Le travail qu'il recoit, les
//!   volumes le perdent. Quand il a passe une case, les creux se redecoupent : une lumiere s'ouvre, un clapet se ferme.
//!
//! Toutes les pressions d'un pas se resolvent ensemble : de l'eau qui remplit tout, un piston lourd et une came ne se
//! contredisent pas. La masse et l'energie passent d'un volume a l'autre et ne se perdent que dehors (`bilan`).
use crate::chimie::{Charge, BRAISES};
use crate::eau::{self, Etat, ATM, RAIDEUR, R_AIR, R_VAPEUR, VISCOSITE_GAZ};
use crate::geometrie::*;
use crate::machine::{cases_du_monde, vers_piece, Dehors, Evenement, Jet, Milieu, Posee, Rotor, Table, Vue, ANGLES};
use crate::analyse::du_plat;
use crate::plan::*;
use crate::substances::{self, Gaz, Melange, NG};
use crate::systeme::Creux;
use crate::unites::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::{FRAC_PI_4, TAU};

mod cuves;
mod fourneau;
pub(crate) use fourneau::epaisseur;
pub(crate) use cuves::{conduit, courant};
pub use cuves::{Bain, Cuve, Trempe, Voie};
pub use fourneau::{compter, Tas};

/// Une case du monde : seize par bloc.
pub type C3 = [i32; 3];

/// Une case de creux qui n'est qu'un bout du dehors.
const DEHORS: u16 = u16::MAX;
/// Au-dela de tant de cases (un dixieme de metre carre), une ouverture sur le dehors vaut l'air libre.
const GRANDE: usize = 25;
/// La plus longue course d'un coulisseau (cases), et le plus grand creux du monde que des pieces enferment (blocs).
const COURSE: i32 = 48;
const CLOS: usize = 27;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Lieu {
    Plein,
    Volume(usize),
    /// Le dehors, dans ce bloc-la.
    Dehors(P3),
}

/// Ce qui est de l'autre cote d'une face de bloc.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cote {
    Site(usize),
    Mur,
    /// L'air ou l'eau du monde : son rang dans `exterieurs`.
    Libre(usize),
}

struct Site {
    ou: P3,
    /// La piece ; rien : un bloc d'air que des pieces enferment.
    piece: Option<usize>,
    cle: (u64, u8),
    tourne: bool,
    /// De chaque case, dans le sens du monde : ce qui la remplit pour de bon (le morceau, plus un).
    fixe: Vec<u16>,
    /// Un coulisseau y est en ce moment.
    bouche: Vec<bool>,
    /// Les fils qui le traversent (case, morceau, aire), et les cases percees (case, axe, diametre).
    fils: Vec<(u16, u16, f32)>,
    /// Les cases ou l'air passe a cote d'une dalle, d'une pente, dans un tube : cette taille, dans le sens du monde.
    tailles: HashMap<usize, (u8, u8)>,
    perces: Vec<(u16, usize, f64)>,
    cotes: [Cote; 6],
    exterieur: usize,
    /// De chaque case : 0, pleine ; `DEHORS` ; sinon son volume dans la piece, plus un.
    vol: Vec<u16>,
    esquisses: Vec<Esquisse>,
    base: usize,
    /// Par axe et par tranche, ce que la matiere y tient avant de se dechirer (N), et ses cases.
    tenue: [[(f64, u16); N]; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Esquisse {
    ouverte: bool,
    bord: u8,
}

/// Ce qui remplissait un creux, pour le sauver ou le verser : une de ses cases (dans le sens du monde), les gaz et l'eau (kg),
/// leur energie (J), et le tas qu'il tient.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contenu {
    pub case: u16,
    pub gaz: Gaz,
    pub eau: f64,
    pub u: f64,
    pub charge: Option<Charge>,
}

#[derive(Clone, Debug)]
pub struct Volume {
    pub site: usize,
    /// Son bloc, et une de ses cases.
    pub ou: P3,
    pub graine: u16,
    pub cases: usize,
    couches: [u16; N],
    /// Ce que les bouts des coulisseaux decouvrent ou couvrent de chaque couche, en cases.
    fines: [f32; N],
    etendue: [u8; 3],
    paroi: f64,
    murs: Vec<((usize, usize), [f32; N])>,
    /// Quelque chose qui conduit le courant y trempe-t-il ?
    electrodes: bool,
    tranches: [[u16; N]; 3],
    /// Ouvert au dehors : la pression de l'air y regne, et l'eau deborde a cette hauteur (m).
    pub ouverte: bool,
    pub bord: f64,
    /// De l'eau, une partie qui coulisse, une prise d'eau le touche-t-elle, de proche en proche ?
    pub vif: bool,
    geom: f64,
    /// Ce que l'escalier des cases compte de trop ou de moins, et ce que la place exacte des coulisseaux y change (m3).
    ecart: f64,
    delta: f64,
    voulu: f64,
    /// Les gaz secs, un par un, et l'eau en tout (kg) ; leur energie (J).
    pub gaz: Gaz,
    pub eau: f64,
    pub u: f64,
    pub etat: Etat,
    /// Ce qu'on y a jete : du charbon, du minerai, du metal ; et la place que cela prend (m3).
    pub charge: Option<Box<Charge>>,
    encombre: f64,
    /// La pression qui y regne une fois la chaleur du feu detendue (Pa).
    regime: f64,
    /// D'un creux ou l'on fait du feu : les gouttes que la fumee y laisse, trop peu pour couler (kg).
    rosee: f64,
    /// Le temps que son tas met encore a se poser (s).
    remue: f64,
    /// A-t-il deja brule pendant ce pas ?
    fait: bool,
    /// D'un creux ouvert qui tient un tas : ce qu'on y a souffle depuis le dernier pas (gaz, vapeur, energie).
    souffle: (Gaz, f64, f64),
    /// La hauteur de l'eau dans le monde (m).
    pub niveau: f64,
    exterieur: usize,
}

impl Lien {
    fn continuer(&mut self, v: &Lien) {
        (self.eau, self.gaz, self.vite, self.mouillee) = (v.eau, v.gaz, v.vite, v.mouillee);
    }
}

impl Volume {
    /// La pression qui y regne (Pa) : celle d'un feu ne garde pas les a-coups du calcul.
    pub fn pression(&self) -> f64 {
        if self.regime > 0.0 { self.regime } else { self.etat.p }
    }
    /// La place qu'il fait (m3).
    pub fn place(&self) -> f64 {
        (self.geom + self.ecart + self.delta - self.encombre).max(0.02 * self.geom + 1e-6 * pave3())
    }
    /// Tous ses gaz secs (kg).
    pub fn air(&self) -> f64 {
        substances::total(&self.gaz)
    }
    fn melange(&self) -> Melange {
        Melange::de(&self.gaz)
    }
    fn section(&self, axe: usize) -> f64 {
        self.geom / (self.etendue[axe].max(1) as f64 * cube())
    }
    fn diametre(&self) -> f64 {
        4.0 * self.geom / self.paroi.max(cube() * cube())
    }
}

/// La vitesse d'une main qui pousse un registre (m/s).
const MAIN: f64 = 0.6;
/// Ce que retient son loquet, une fois la main partie (Pa sur ce qu'il ferme) : un feu qui tire ne l'ouvre pas, une chaudiere qui creve, si.
const LOQUET: f64 = 6000.0;

impl Coulisseau {
    /// Une porte, un registre : il glisse a plat, et aucune came ne le pousse.
    pub fn se_mene(&self) -> bool {
        self.axe != 1 && self.cames.is_empty() && self.bornes.1 - self.bornes.0 > 0.5 * cube()
    }
    /// Au repos, son propre poids le retient.
    fn pose(&self) -> bool {
        self.axe != 1 && self.cames.is_empty() && self.v == 0.0 && self.main.is_none()
    }
    /// De combien ses bouts sont plus haut que la case ou on les range (m).
    fn monte(&self) -> f64 {
        if self.axe == 1 { self.s - self.k as f64 * cube() } else { 0.0 }
    }
}

/// Un bout d'ouverture : un volume, ou le dehors (son rang dans `exterieurs`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bout {
    Volume(usize),
    Dehors(usize),
}

type Cle = (C3, u8);

struct Lien {
    a: Bout,
    b: Bout,
    /// La hauteur de chaque cote, l'aire : par couche d'une case (ouverture debout) ou d'un coup (couchee).
    couches: Vec<(f64, f64, f64)>,
    /// Couchee : 1, `a` est dessus ; -1, dessous. 0 : debout.
    dessus: i8,
    aire: f64,
    longueur: f64,
    zeta: f64,
    lisse: f64,
    /// La face de `a` ou elle est, pour ce qu'une helice y pousse.
    face: Option<usize>,
    gros: bool,
    cle: Cle,
    /// Les kilos par seconde qui y passent, de `a` vers `b` : l'eau, les gaz.
    eau: f64,
    gaz: f64,
    /// La vitesse de ce qui y passe (m/s) : de l'eau s'il y en a, des gaz sinon.
    vite: f64,
    mouillee: bool,
    /// Le volume ouvert ou tombe l'eau qui en sort, et le bloc d'ou elle sort.
    recoit: Option<usize>,
    sort: P3,
    /// Ce qui s'y croise dans les deux sens (kg/s de chaque cote) : l'air froid entre par le bas, les gaz chauds sortent par le haut.
    mele: [f64; 2],
    /// Son milieu, et le sens de `a` vers `b` (rien : une fuite).
    milieu: V3,
    vers: V3,
}

/// Ce que l'eau et la vapeur ont fait dehors depuis qu'on l'a releve : le bloc, les kilos.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sortie {
    pub eau: f64,
    pub vapeur: f64,
    /// Les gaz chauds (kg), le plus chaud (K), et ce qui y brule encore a l'air (J).
    pub fumee: f64,
    pub chaud: f64,
    pub flamme: f64,
    /// Ce qui a coule ou est tombe dehors : du metal, du laitier, des morceaux.
    pub coulee: Option<Charge>,
}

/// Pourquoi une main n'a rien pris.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refus {
    Rien,
    Fondu,
    Feu,
}

/// Ce qui est entre du dehors (compte en moins s'il en est sorti).
#[derive(Clone, Copy, Debug, Default)]
pub struct Bilan {
    pub gaz: Gaz,
    pub eau: f64,
    pub energie: f64,
}

impl Bilan {
    pub fn air(&self) -> f64 {
        substances::total(&self.gaz)
    }
    fn souffle(&mut self, g: &Gaz, s: f64) {
        self.gaz.iter_mut().zip(g).for_each(|(x, y)| *x += s * y);
    }
}

struct Came {
    rotor: usize,
    bas: Table,
    haut: Table,
}

#[derive(Clone, Copy, Debug, Default)]
struct Appui {
    avant: f64,
    y_avant: f64,
    arriere: f64,
    y_arriere: f64,
}

/// Ce qui coulisse d'une piece : un piston et sa tige, un tiroir, un clapet.
pub struct Coulisseau {
    pub pieces: Vec<P3>,
    /// (rang de la piece, morceau)
    pub membres: Vec<(usize, usize)>,
    cle: (P3, usize),
    pub axe: usize,
    pub masse: f64,
    jeu: f64,
    /// Ce dont il a avance depuis sa place dessinee (m), et sa vitesse (m/s).
    pub s: f64,
    pub v: f64,
    pub bornes: (f64, f64),
    cases: Vec<C3>,
    avant: Vec<C3>,
    arriere: Vec<C3>,
    /// Les cases d'a cote, et la case du coulisseau qu'elles touchent.
    flancs: Vec<(C3, C3)>,
    k: i32,
    appuis: Vec<(Bout, Appui)>,
    cames: Vec<Came>,
    /// La poussee des fluides (N), au dernier pas.
    pub force: f64,
    /// La ou une main le mene (m), tant qu'elle le tient.
    pub main: Option<f64>,
    /// La main l'a laisse la : son loquet le tient.
    cale: bool,
    /// Une plaque qui glisse dans son plan : l'air passe autour de ses chants, et rien d'autre qu'une main ne la mene.
    plaque: bool,
}

/// Une ouverture, pour qui veut voir ce qui y passe : de quel creux a quel creux (rien : le dehors), ou, vers ou, combien (kg/s), a
/// quelle vitesse (m/s).
#[derive(Clone, Copy, Debug)]
pub struct Ouverture {
    pub a: Option<usize>,
    pub b: Option<usize>,
    pub milieu: V3,
    pub vers: V3,
    pub aire: f64,
    pub gaz: f64,
    pub eau: f64,
    pub vite: f64,
    /// Ce qui s'y croise en plus, de `a` vers `b` et de `b` vers `a` (kg/s).
    pub mele: [f64; 2],
}

#[derive(Default)]
pub struct Fluides {
    sites: Vec<Site>,
    place: BTreeMap<P3, usize>,
    pub volumes: Vec<Volume>,
    liens: Vec<Lien>,
    pub coulisseaux: Vec<Coulisseau>,
    exterieurs: Vec<(P3, Milieu)>,
    solides: BTreeMap<P3, bool>,
    inconnues: Vec<usize>,
    motif: Creux,
    pas: f64,
    /// La plus grosse faute qu'une resolution ait laissee, en part d'un volume : pour s'en assurer.
    pub pire: f64,
    /// Ce qui traverse une piece qui tourne (m/s, kg/m3), et ce que ses pales en retiennent (N).
    pub courants: BTreeMap<usize, (V3, f64)>,
    pub poussees: BTreeMap<usize, V3>,
    pub sorties: BTreeMap<P3, Sortie>,
    /// La chaleur des gaz qui en sont sortis, au-dessus de celle d'un air a quinze degres (J) : un ballon s'en gonfle.
    pub chaleurs: BTreeMap<P3, f64>,
    /// Les pieces a suivre bien qu'elles soient a sec : on va y verser.
    pub(crate) voulus: BTreeSet<P3>,
    /// Les blocs ou l'on vient d'approcher une flamme ; et quelque chose est-il tombe dans un creux qui dormait ?
    etincelles: BTreeSet<P3>,
    reveil: bool,
    /// Combien de pas se sont coupes en deux.
    pub coupes: usize,
    pub bilan: Bilan,
}

fn bloc(c: C3) -> (P3, usize) {
    (c.map(|x| x.div_euclid(N as i32)), rang(c.map(|x| x.rem_euclid(N as i32) as usize)))
}
fn case_du_monde(ou: P3, i: usize) -> C3 {
    let p = place(i);
    [0, 1, 2].map(|k| ou[k] * N as i32 + p[k] as i32)
}
fn pousse(c: C3, axe: usize, n: i32) -> C3 {
    let mut c = c;
    c[axe] += n;
    c
}
/// Une ouverture a bords vifs (Idelchik) : l'aire du trou sur celle d'avant, sur celle d'apres.
fn idelchik(avant: f64, apres: f64) -> f64 {
    (1.0 + 0.707 * (1.0 - avant.min(1.0)).sqrt() - apres.min(1.0)).powi(2)
}
/// Le frottement d'un tuyau d'acier lisse, tout a fait turbulent (Haaland ; rugosite : 0,05 mm).
fn darcy(d: f64) -> f64 {
    (1.8 * (5e-5 * pave() / d.max(1e-4 * pave()) / 3.7).powf(1.11).log10()).powi(-2)
}
/// Le debit d'un gaz a la vitesse du son, par metre carre et par pascal (kg/s), pour r T.
fn sonique(rt: f64) -> f64 {
    0.6726 / rt.max(1.0).sqrt()
}

/// Ce qu'une ouverture voit d'un cote.
#[derive(Clone, Copy)]
struct Regard {
    p: f64,
    niveau: f64,
    rho: f64,
    noye: bool,
    /// La masse volumique des gaz, et leur r T.
    gaz: f64,
    rt: f64,
    /// La hauteur ou se lit la pression des gaz, et ce qu'ils pesent de plus que l'air du dehors (kg/m3) : un gaz chaud est leger,
    /// et c'est tout le tirage d'une cheminee.
    y0: f64,
    lourd: f64,
}
impl Regard {
    fn en(&self, y: f64) -> (f64, bool) {
        if self.noye {
            (self.p + self.rho * G * (self.niveau - y), true)
        } else if y < self.niveau + 1e-7 * pave() {
            (self.p + self.rho * G * (self.niveau - y), true)
        } else {
            (self.p - self.lourd * G * (y - self.y0), false)
        }
    }
}

/// Un filet d'une ouverture : de l'eau ou des gaz.
struct Brin {
    lien: usize,
    /// Ce qu'il y a de lui par metre (kg/m).
    masse: f64,
    a: Option<usize>,
    b: Option<usize>,
    pa: f64,
    pb: f64,
    h: f64,
    /// Ce qui le freine : l'inertie sur le pas, le frottement lisse, celui qui va comme le carre.
    inertie: f64,
    lin: f64,
    carre: f64,
    /// Ce que vaut `carre` loin de la vitesse du son.
    libre: f64,
    avant: f64,
    /// Le debit autour duquel on le met en ligne droite.
    autour: f64,
    pas: f64,
    m: f64,
    ga: f64,
    gb: f64,
    gaz: bool,
    /// Le plus qu'un gaz passe, par pascal du cote d'ou il vient ; et s'il peut repasser dans l'autre sens.
    son: [f64; 2],
    retour: [bool; 2],
    /// De chaque cote : le volume d'un kilo d'eau, ou r T d'un gaz.
    va: f64,
    vb: f64,
}

/// Ce qui avance d'un bloc pendant un pas : des coulisseaux, et le rotor qui les tient.
struct Mobile {
    inertie: f64,
    /// Ce que le courant le retient, par metre par seconde.
    amorti: f64,
    vitesse: f64,
    force: f64,
    surfaces: Vec<(usize, f64)>,
    membres: Vec<(usize, f64)>,
    rotor: Option<usize>,
}

impl Fluides {
    pub fn vide(&self) -> bool {
        self.sites.is_empty()
    }
    /// Le plus long pas qu'il supporte (s).
    pub fn pas(&self) -> f64 {
        if self.volumes.iter().any(|v| v.vif) || !self.coulisseaux.is_empty() { self.pas } else { f64::INFINITY }
    }
    fn solide(&mut self, p: P3, dehors: &dyn Dehors) -> bool {
        *self.solides.entry(p).or_insert_with(|| dehors.solide(p))
    }
    fn exterieur(&mut self, p: P3, dehors: &dyn Dehors) -> usize {
        self.exterieurs.iter().position(|e| e.0 == p).unwrap_or_else(|| {
            self.exterieurs.push((p, dehors.bain(p)));
            self.exterieurs.len() - 1
        })
    }
    pub(crate) fn suit(&self, ou: P3) -> bool {
        self.place.contains_key(&ou)
    }
    pub fn lieu(&self, c: C3) -> Lieu {
        let (b, i) = bloc(c);
        match self.place.get(&b) {
            Some(s) => match self.sites[*s].vol[i] {
                0 => Lieu::Plein,
                DEHORS => Lieu::Dehors(b),
                n => Lieu::Volume(self.sites[*s].base + n as usize - 1),
            },
            None if self.solides.get(&b).copied().unwrap_or(false) => Lieu::Plein,
            None => Lieu::Dehors(b),
        }
    }
    /// Les volumes qui ont une case dans ce bloc.
    pub fn volumes_de(&self, ou: P3) -> &[Volume] {
        match self.place.get(&ou) {
            Some(s) => &self.volumes[self.sites[*s].base..self.sites[*s].base + self.sites[*s].esquisses.len()],
            None => &[],
        }
    }
    /// Une plaque que l'on tire ouvrirait-elle ce creux a la main : une porte, et pas le robinet d'un tuyau, qui ne donne que sur d'autres
    /// pieces ? De case en case, a travers les plaques, jamais dans le sens ou elles glissent.
    pub fn s_ouvrirait(&self, ou: P3) -> bool {
        let Some(s) = self.place.get(&ou).map(|s| &self.sites[*s]) else { return false };
        let Some(grand) = site_lot(s).max_by(|a, b| self.volumes[*a].geom.total_cmp(&self.volumes[*b].geom)) else { return false };
        let n = (grand - s.base) as u16 + 1;
        let mut lames = vec![None; CASES];
        for c in self.coulisseaux.iter().filter(|c| c.se_mene() && c.pieces.contains(&ou)) {
            for q in &c.cases {
                let (b, i) = bloc(pousse(*q, c.axe, c.k));
                if b == ou {
                    lames[i] = Some(c.axe);
                }
            }
        }
        let mut vu: Vec<bool> = s.vol.iter().map(|v| *v == n).collect();
        let mut pile: Vec<usize> = (0..CASES).filter(|i| vu[*i]).collect();
        while let Some(i) = pile.pop() {
            for f in 0..6 {
                // Tout droit a travers la plaque, s'il y en a une : son bouton, qui depasse du mur, n'est pas une ouverture.
                let mut j = voisine(i, f);
                let mut perce = false;
                while let Some(q) = j.filter(|q| lames[*q].is_some_and(|a| a != f / 2)) {
                    (j, perce) = (voisine(q, f), true);
                }
                match j {
                    None if (perce || s.vol[i] != n) && matches!(s.cotes[f], Cote::Libre(_)) => return true,
                    Some(q) if perce && s.vol[q] == DEHORS => return true,
                    Some(q) if !vu[q] && s.vol[q] != 0 && s.vol[q] != DEHORS && (perce || s.vol[q] == s.vol[i]) => {
                        vu[q] = true;
                        pile.push(q);
                    }
                    _ => {}
                }
            }
        }
        false
    }
    /// La sole de cette piece : le cote du plus grand carre que l'on poserait a plat dans un de ses creux, en cases. Un tuyau, un robinet
    /// n'en ont pas : leur passage est etroit.
    pub fn sole(&self, ou: P3) -> usize {
        let Some(s) = self.place.get(&ou).map(|s| &self.sites[*s]) else { return 0 };
        let mut cote = vec![0usize; CASES];
        for i in (0..CASES).filter(|i| s.vol[*i] != 0 && s.vol[*i] != DEHORS) {
            let (x, z) = (i % 16, i / 16 % 16);
            let de = |j: usize| if s.vol[j] == s.vol[i] { cote[j] } else { 0 };
            cote[i] = if x == 0 || z == 0 { 1 } else { 1 + de(i - 1).min(de(i - 16)).min(de(i - 17)) };
        }
        cote.into_iter().max().unwrap_or(0)
    }
    /// Les cases d'un creux, par suites : la premiere, et combien (x + 16 z + 256 y, dans le sens du monde).
    pub fn cases(&self, volume: usize) -> Vec<(u16, u16)> {
        let Some(v) = self.volumes.get(volume) else { return Vec::new() };
        let (site, n) = (&self.sites[v.site], (volume - self.sites[v.site].base) as u16 + 1);
        let mut l: Vec<(u16, u16)> = Vec::new();
        for i in (0..CASES).filter(|i| site.vol[*i] == n) {
            match l.last_mut() {
                Some(s) if s.0 as usize + s.1 as usize == i => s.1 += 1,
                _ => l.push((i as u16, 1)),
            }
        }
        l
    }
    pub fn coulisseau(&self, ou: P3) -> Option<&Coulisseau> {
        self.coulisseaux.iter().find(|c| c.pieces.contains(&ou))
    }
    pub fn coulisseau_mut(&mut self, ou: P3) -> Option<&mut Coulisseau> {
        self.coulisseaux.iter_mut().find(|c| c.pieces.contains(&ou))
    }
    /// Ce qui passe par les ouvertures de ce bloc (kg/s d'eau, de gaz) : la plus forte.
    pub fn debit(&self, ou: P3) -> (f64, f64) {
        let ici = |b: &Bout| matches!(b, Bout::Volume(v) if self.volumes[*v].ou == ou);
        self.liens.iter().filter(|l| ici(&l.a) || ici(&l.b)).fold((0.0, 0.0), |m, l| (m.0.max(l.eau.abs()), m.1.max(l.gaz.abs())))
    }
    /// Les ouvertures ou quelque chose passe, ou peut passer.
    pub fn ouvertures(&self) -> impl Iterator<Item = Ouverture> + '_ {
        let v = |b: Bout| if let Bout::Volume(v) = b { Some(v) } else { None };
        self.liens.iter().filter(|l| l.gros).map(move |l| Ouverture { a: v(l.a), b: v(l.b), milieu: l.milieu, vers: l.vers, aire: l.aire, gaz: l.gaz, eau: l.eau, vite: l.vite, mele: l.mele })
    }
    /// L'air ou l'eau qui entoure ce creux.
    pub fn dehors_de(&self, v: &Volume) -> Milieu {
        self.exterieurs.get(v.exterieur).map_or(Milieu::default(), |e| e.1)
    }
    /// Souffle de l'air du dehors (kg) sur le feu de ce bloc, ou dans son plus grand creux ; faux s'il n'y en a pas.
    pub(crate) fn souffler(&mut self, ou: P3, kg: f64) -> bool {
        let Some(s) = self.place.get(&ou) else { return false };
        let lot = site_lot(&self.sites[*s]);
        let Some(v) = lot.max_by(|a, b| {
            let cle = |v: usize| (self.volumes[v].charge.as_ref().is_some_and(|c| c.braise > 0.0), self.volumes[v].geom);
            cle(*a).partial_cmp(&cle(*b)).unwrap()
        }) else { return false };
        let (g, h) = du_dehors(&self.exterieurs[self.volumes[v].exterieur].1, kg);
        self.bilan.souffle(&g, 1.0);
        self.bilan.energie += h;
        let v = &mut self.volumes[v];
        if v.ouverte {
            v.souffle.0.iter_mut().zip(&g).for_each(|(x, y)| *x += y);
            v.souffle.2 += h;
        } else {
            v.gaz.iter_mut().zip(&g).for_each(|(x, y)| *x += y);
            v.u += h;
        }
        self.etats();
        true
    }
    /// Les blocs du dehors dont l'air ou l'eau compte ici.
    pub fn alentours(&self) -> impl Iterator<Item = P3> + '_ {
        self.exterieurs.iter().map(|e| e.0)
    }
    /// L'eau qui se voit dans ce bloc : une case de chaque creux qui en tient (dans le sens du monde), et sa hauteur au-dessus du
    /// bas du bloc (m).
    pub fn eaux(&self, ou: P3) -> Vec<(u16, f64)> {
        self.volumes_de(ou).iter().filter(|v| v.eau > 0.05 && !self.sites[v.site].tourne).map(|v| (v.graine, (v.niveau - pave() * ou[1] as f64).min(1.0))).filter(|x| x.1 > 0.0).collect()
    }
    /// Ce que contient chaque creux vivant de ce bloc, pour le sauver.
    pub fn contenus(&self, ou: P3) -> Vec<Contenu> {
        self.volumes_de(ou).iter().filter(|v| v.vif && v.air() + v.eau > 0.0 || v.charge.is_some()).map(|v| Contenu { case: v.graine, gaz: v.gaz, eau: v.eau, u: v.u, charge: v.charge.as_deref().cloned() }).collect()
    }
    /// Toute l'eau (kg), tout l'air (kg), toute l'energie (J) des creux.
    pub fn total(&self) -> (f64, f64, f64) {
        self.volumes.iter().filter(|v| v.vif).fold((0.0, 0.0, 0.0), |t, v| (t.0 + v.eau, t.1 + v.air(), t.2 + v.u))
    }

    /// Tout relire : les pieces ont change. `vieux` : ce que les creux tenaient.
    pub(crate) fn relier(mut vieux: Fluides, vue: &Vue, rotor_de: &[Option<usize>], rotors: &[Rotor], dehors: &dyn Dehors) -> Fluides {
        let mut f = Fluides { pas: 0.02, bilan: vieux.bilan, sorties: std::mem::take(&mut vieux.sorties), etincelles: std::mem::take(&mut vieux.etincelles), ..Default::default() };
        // Ne se suivent que les pieces ou quelque chose peut couler, et leurs voisines.
        let np = vue.ordre.len();
        let mut pris = vec![false; np];
        let mut file: Vec<usize> = (0..np).filter(|k| {
            let p = vue.pieces[*k];
            !p.analyse.eau.is_empty() && !p.pleine || vieux.voulus.contains(&vue.ordre[*k]) || !p.analyse.coulisses.is_empty() || !p.reprise.contenus.is_empty() || !vieux.contenus(vue.ordre[*k]).is_empty()
                || FACES.iter().any(|d| {
                    let q = ajoute(vue.ordre[*k], *d);
                    !vue.rang.contains_key(&q) && !dehors.solide(q) && dehors.bain(q).densite > 100.0
                })
        }).collect();
        if file.is_empty() {
            return f;
        }
        while let Some(k) = file.pop() {
            if !std::mem::replace(&mut pris[k], true) {
                file.extend(FACES.iter().filter_map(|d| vue.rang.get(&ajoute(vue.ordre[k], *d)).copied()).filter(|q| !pris[*q]));
            }
        }
        // Les blocs d'air que des pieces enferment de tous cotes sont des creux comme les autres.
        let mut ouverts: BTreeSet<P3> = BTreeSet::new();
        let mut clos: BTreeSet<P3> = BTreeSet::new();
        for k in (0..np).filter(|k| pris[*k]) {
            for d in FACES {
                let q = ajoute(vue.ordre[k], d);
                let bon = |f: &mut Fluides, q: P3| !vue.rang.contains_key(&q) && !f.solide(q, dehors);
                if clos.contains(&q) || ouverts.contains(&q) || !bon(&mut f, q) {
                    continue;
                }
                let (mut lot, mut i) = (vec![q], 0);
                let mut ferme = dehors.bain(q).densite < 100.0;
                while ferme && i < lot.len() {
                    for d in FACES {
                        let r = ajoute(lot[i], d);
                        if !lot.contains(&r) && bon(&mut f, r) {
                            lot.push(r);
                        }
                    }
                    i += 1;
                    ferme = lot.len() <= CLOS;
                }
                if ferme { clos.extend(lot) } else { ouverts.extend(lot) }
            }
        }
        for (ou, piece) in (0..np).filter(|k| pris[*k]).map(|k| (vue.ordre[k], Some(k))).chain(clos.into_iter().map(|q| (q, None))) {
            f.place.insert(ou, f.sites.len());
            let exterieur = f.exterieur(ou, dehors);
            f.sites.push(Site::nouveau(ou, piece, vue, rotor_de, exterieur));
        }
        for s in 0..f.sites.len() {
            for (k, d) in FACES.iter().enumerate() {
                let q = ajoute(f.sites[s].ou, *d);
                f.sites[s].cotes[k] = match f.place.get(&q).copied() {
                    Some(t) => Cote::Site(t),
                    None if f.solide(q, dehors) => Cote::Mur,
                    None => Cote::Libre(f.exterieur(q, dehors)),
                };
            }
        }
        f.coulisser(&vieux, vue, rotor_de, rotors, dehors);
        let tous: Vec<usize> = (0..f.sites.len()).collect();
        f.boucher(&tous);
        f.inonder_tout();
        for s in 0..f.sites.len() {
            f.volumes_du_site(s);
        }
        // Ce que les creux tenaient deja, ce qu'on y avait sauve, ou ce que le dessin y met.
        let meme: Vec<Option<usize>> = f.sites.iter().map(|s| vieux.place.get(&s.ou).copied().filter(|t| vieux.sites[*t].cle == s.cle)).collect();
        for s in 0..f.sites.len() {
            match meme[s] {
                Some(t) => {
                    let (o, lot) = (&vieux.sites[t], &vieux.volumes[vieux.sites[t].base..][..vieux.sites[t].esquisses.len()]);
                    f.transvaser(s, &o.vol, lot);
                }
                None => {
                    let p = f.sites[s].piece.map(|k| vue.pieces[k]);
                    f.remplir(s, p, vue);
                }
            }
        }
        f.brancher();
        for l in &mut f.liens {
            if let Some(v) = vieux.liens.iter().find(|v| v.cle == l.cle) {
                l.continuer(v);
            }
        }
        f.etats();
        f
    }

    /// Les parties qui coulissent : d'une piece a l'autre si elles se touchent le long du meme axe.
    fn coulisser(&mut self, vieux: &Fluides, vue: &Vue, rotor_de: &[Option<usize>], rotors: &[Rotor], dehors: &dyn Dehors) {
        struct Lot {
            axe: usize,
            piece: usize,
            morceaux: Vec<usize>,
            masse: f64,
            jeu: f64,
            cases: Vec<C3>,
        }
        let mut lots: Vec<Lot> = Vec::new();
        for (ou, s) in &self.place {
            let Some(k) = self.sites[*s].piece.filter(|k| rotor_de[*k].is_none()) else { continue };
            let an = &vue.pieces[k].analyse;
            for c in &an.coulisses {
                let axe = tourne_i(&vue.tours[k], FACES[2 * c.axe]).iter().position(|x| *x != 0).unwrap();
                let cases = (0..CASES).filter(|i| an.cases[vers_piece(&vue.inverses[k], place(*i))].checked_sub(1).is_some_and(|m| c.morceaux.contains(&(m as usize)))).map(|i| case_du_monde(*ou, i)).collect();
                lots.push(Lot { axe, piece: k, morceaux: c.morceaux.clone(), masse: c.masse, jeu: c.jeu, cases });
            }
        }
        if lots.is_empty() {
            return;
        }
        let de: HashMap<C3, usize> = lots.iter().enumerate().flat_map(|(n, l)| l.cases.iter().map(move |c| (*c, n))).collect();
        let mut groupe: Vec<usize> = (0..lots.len()).collect();
        for (c, n) in &de {
            for k in 0..3 {
                if let Some(m) = de.get(&pousse(*c, k, 1)).filter(|m| lots[**m].axe == lots[*n].axe) {
                    let (a, b) = (groupe[*n], groupe[*m]);
                    if a != b {
                        groupe.iter_mut().filter(|g| **g == a.max(b)).for_each(|g| *g = a.min(b));
                    }
                }
            }
        }
        for g in 0..lots.len() {
            let membres: Vec<usize> = (0..lots.len()).filter(|k| groupe[*k] == g).collect();
            if membres.is_empty() {
                continue;
            }
            let axe = lots[g].axe;
            let cases: Vec<C3> = membres.iter().flat_map(|k| lots[*k].cases.iter().copied()).collect();
            let sien = |c: &C3| de.get(c).is_some_and(|n| groupe[*n] == g);
            let bout = |n: i32| cases.iter().map(|c| pousse(*c, axe, n)).filter(|c| !sien(c)).collect::<Vec<C3>>();
            let (avant, arriere) = (bout(1), bout(-1));
            let mut flancs = Vec::new();
            for c in &cases {
                for k in (0..3).filter(|k| *k != axe) {
                    flancs.extend([1, -1].map(|n| pousse(*c, k, n)).into_iter().filter(|q| !sien(q)).map(|q| (q, *c)));
                }
            }
            // Jusqu'ou il va avant de heurter ce qui est fixe.
            let mut plein = |c: C3| {
                let (b, i) = bloc(c);
                match vue.rang.get(&b) {
                    Some(k) if rotor_de[*k].is_some() => false,
                    Some(k) => {
                        let an = &vue.pieces[*k].analyse;
                        an.cases[vers_piece(&vue.inverses[*k], place(i))].checked_sub(1).is_some_and(|m| an.morceaux[m as usize].corps.forme != Forme::Coulisse)
                    }
                    None => self.solide(b, dehors),
                }
            };
            let mut course = |bouts: &[C3], sens: i32| (0..COURSE).find(|n| bouts.iter().any(|c| plein(pousse(*c, axe, sens * n)))).unwrap_or(COURSE);
            let bornes = (-(course(&arriere, -1) as f64) * cube(), course(&avant, 1) as f64 * cube());
            let premier = (vue.ordre[lots[membres[0]].piece], lots[membres[0]].morceaux[0]);
            let mut pieces: Vec<P3> = membres.iter().map(|k| vue.ordre[lots[*k].piece]).collect();
            pieces.dedup();
            let du_sauvetage = || membres.iter().find_map(|k| vue.pieces[lots[*k].piece].reprise.glisses.iter().find(|g| lots[*k].morceaux.contains(&(g.0 as usize))).map(|g| (g.1, g.2)));
            let ancien = vieux.coulisseaux.iter().find(|c| c.cle == premier);
            let (s, v) = ancien.map(|c| (c.s, c.v)).or_else(du_sauvetage).unwrap_or((0.0, 0.0));
            let s = s.clamp(bornes.0, bornes.1);
            let membres_: Vec<(usize, usize)> = membres.iter().flat_map(|k| lots[*k].morceaux.iter().map(|m| (lots[*k].piece, *m))).collect();
            let long = |k: usize| cases.iter().map(|q| q[k]).max().unwrap_or(0) - cases.iter().map(|q| q[k]).min().unwrap_or(0);
            let plaque = (0..3).filter(|k| *k != axe).map(long).min().unwrap_or(0) < long(axe);
            let mut c = Coulisseau {
                pieces, membres: membres_, cle: premier, axe, masse: membres.iter().map(|k| lots[*k].masse).sum(), jeu: membres.iter().map(|k| lots[*k].jeu).fold(f64::INFINITY, f64::min),
                s, v, bornes, cases, avant, arriere, flancs, k: (s / cube()).round() as i32, appuis: Vec::new(), cames: Vec::new(), force: 0.0,
                // La main ne le lache pas parce que le reste se relie de nouveau.
                main: ancien.and_then(|c| c.main),
                cale: ancien.is_some_and(|c| c.cale),
                plaque,
            };
            for (r, rotor) in rotors.iter().enumerate().filter(|r| r.1.axe != axe) {
                c.cames.extend(came(&c, r, rotor, vue, rotor_de));
            }
            self.coulisseaux.push(c);
        }
    }

    /// Marque les cases ou sont les coulisseaux.
    fn boucher(&mut self, sites: &[usize]) {
        for s in sites {
            self.sites[*s].bouche.fill(false);
        }
        for c in &self.coulisseaux {
            for x in &c.cases {
                let (b, i) = bloc(pousse(*x, c.axe, c.k));
                if let Some(s) = self.place.get(&b).filter(|s| sites.contains(s)) {
                    self.sites[*s].bouche[i] = true;
                }
            }
        }
    }

    /// Les volumes de tous les sites. Ce qui est « dehors » gagne de proche en proche, et ne recule pas : cela finit.
    fn inonder_tout(&mut self) {
        for s in &mut self.sites {
            s.vol.fill(0);
        }
        let mut file: BTreeSet<usize> = (0..self.sites.len()).collect();
        while let Some(s) = file.pop_first() {
            for f in self.inonder(s) {
                if let Cote::Site(t) = self.sites[s].cotes[f] {
                    file.insert(t);
                }
            }
        }
    }

    /// Decoupe les creux d'un site ; rend les faces ou le dehors a change.
    fn inonder(&mut self, s: usize) -> Vec<usize> {
        let site = &self.sites[s];
        // Par ou l'on sort : (la case, sa hauteur de sortie, dans l'eau ?)
        let mut sorties: Vec<(usize, u8, bool, usize)> = Vec::new();
        for f in 0..6 {
            let mouille = |e: usize| self.exterieurs[e].1.densite > 100.0;
            for k in 0..256 {
                let c = du_plat(f, k);
                let i = rang(c);
                if site.plein(i) || !site.passe_bord(i, f) {
                    continue;
                }
                let eau = match site.cotes[f] {
                    Cote::Mur => continue,
                    Cote::Libre(e) => mouille(e),
                    Cote::Site(t) if self.sites[t].vol[rang(du_plat(f ^ 1, k))] == DEHORS => mouille(self.sites[t].exterieur),
                    Cote::Site(_) => continue,
                };
                sorties.push((i, match f { 2 => N as u8, 3 => 0, _ => c[1] as u8 }, eau, f));
            }
        }
        let mut vol = vec![0u16; CASES];
        let mut esquisses: Vec<Esquisse> = Vec::new();
        let mut pile = Vec::new();
        let etiqueter = |vol: &mut Vec<u16>, pile: &mut Vec<usize>, n: u16, depart: usize, bon: &dyn Fn(usize) -> bool| {
            let mut lot = Vec::new();
            pile.push(depart);
            vol[depart] = n;
            while let Some(i) = pile.pop() {
                lot.push(i);
                for j in (0..6).filter_map(|f| voisine(i, f).filter(|j| site.passe(i, f, *j))) {
                    if vol[j] == 0 && bon(j) {
                        vol[j] = n;
                        pile.push(j);
                    }
                }
            }
            lot
        };
        if site.tourne {
            // Une piece qui tourne brasse tout son bloc.
            (0..CASES).filter(|i| !site.plein(*i)).for_each(|i| vol[i] = 1);
        }
        let mut groupes: Vec<Vec<usize>> = Vec::new();
        if site.tourne {
            groupes.push((0..CASES).filter(|i| vol[*i] == 1).collect());
        } else {
            for i in 0..CASES {
                if vol[i] == 0 && !site.plein(i) && groupes.len() < DEHORS as usize - 2 {
                    let n = groupes.len() as u16 + 1;
                    groupes.push(etiqueter(&mut vol, &mut pile, n, i, &|j| !site.plein(j)));
                }
            }
        }
        // Ce qui s'ouvre en grand sur le dehors.
        let mut dehors: Vec<Vec<(usize, u8, bool, usize)>> = vec![Vec::new(); groupes.len()];
        for x in sorties {
            dehors[vol[x.0] as usize - 1].push(x);
        }
        let mut neuf = vec![0u16; CASES];
        for (g, lot) in groupes.iter().enumerate() {
            if lot.is_empty() {
                continue;
            }
            // Chaque face compte seule : un tuyau ouvert des deux bouts reste un tuyau.
            let large = (0..6).map(|f| dehors[g].iter().filter(|x| x.3 == f).count()).max().unwrap_or(0);
            // Un canal qui plonge dans l'eau du monde par un ou deux bouts : elle y coule, si large qu'il soit.
            let faces = (0..6).filter(|f| dehors[g].iter().any(|x| x.3 == *f)).count();
            let noye = dehors[g].iter().filter(|x| x.2).count() * 2 > dehors[g].len();
            if large <= GRANDE || noye && faces <= 2 && !site.tourne {
                esquisses.push(Esquisse { ouverte: false, bord: N as u8 });
                lot.iter().for_each(|i| neuf[*i] = esquisses.len() as u16);
                continue;
            }
            // Un petit trou dans son flanc ou son fond n'est pas un bord : l'eau y file selon son poids, l'air selon ce qui le pousse.
            let trous: BTreeSet<(usize, usize)> = (0..6).filter(|f| *f != 2).flat_map(|f| petits_trous(f, &dehors[g].iter().filter(|x| x.3 == f && !x.2).map(|x| x.0).collect())).collect();
            dehors[g].retain(|x| !trous.contains(&(x.3, x.0)));
            lot.iter().for_each(|i| neuf[*i] = DEHORS);
            // Dans l'eau du monde, il n'y a que l'eau du monde ; et rien ne reste dans ce qui tourne.
            if site.tourne || noye {
                continue;
            }
            // Par ou l'eau s'en irait : de chaque case, le plus bas des cols a passer.
            let mut col = vec![u8::MAX; CASES];
            let mut seaux: Vec<Vec<usize>> = vec![Vec::new(); N + 1];
            for (i, h, ..) in &dehors[g] {
                if *h < col[*i] {
                    col[*i] = *h;
                    seaux[*h as usize].push(*i);
                }
            }
            for h in 0..=N {
                while let Some(i) = seaux[h].pop() {
                    if col[i] as usize != h {
                        continue;
                    }
                    for j in (0..6).filter_map(|f| voisine(i, f).filter(|j| site.passe(i, f, *j))).filter(|j| vol[*j] as usize == g + 1) {
                        let c = h.max(place(j)[1]);
                        if (c as u8) < col[j] {
                            col[j] = c as u8;
                            seaux[c].push(j);
                        }
                    }
                }
            }
            let tient = |i: usize| vol[i] as usize == g + 1 && (place(i)[1] as u8) < col[i];
            let mut vu = vec![0u16; CASES];
            for i in lot {
                if vu[*i] == 0 && tient(*i) {
                    let bassin = etiqueter(&mut vu, &mut pile, 1, *i, &tient);
                    if bassin.len() >= 4 {
                        esquisses.push(Esquisse { ouverte: true, bord: col[*i] });
                        bassin.iter().for_each(|i| neuf[*i] = esquisses.len() as u16);
                    }
                }
            }
        }
        let change = (0..6).filter(|f| (0..256).any(|k| {
            let i = rang(du_plat(*f, k));
            (neuf[i] == DEHORS) != (site.vol[i] == DEHORS)
        })).collect();
        self.sites[s].vol = neuf;
        self.sites[s].esquisses = esquisses;
        change
    }

    /// Mesure les volumes d'un site, et les ajoute.
    fn volumes_du_site(&mut self, s: usize) {
        self.sites[s].base = self.volumes.len();
        let site = &self.sites[s];
        let y0 = pave() * site.ou[1] as f64;
        let mut l: Vec<Volume> = site.esquisses.iter().map(|e| Volume {
            site: s, ou: site.ou, graine: 0, cases: 0, couches: [0; N], fines: [0.0; N], etendue: [0; 3], paroi: 0.0, murs: Vec::new(), electrodes: false, tranches: [[0; N]; 3], ouverte: e.ouverte, bord: y0 + e.bord as f64 * cube(), vif: false,
            geom: 0.0, ecart: 0.0, delta: 0.0, voulu: f64::NAN, gaz: [0.0; NG], eau: 0.0, u: 0.0, charge: None, encombre: 0.0, regime: 0.0, rosee: 0.0, remue: 0.0, fait: false, souffle: Default::default(), etat: Etat { t: self.exterieurs[site.exterieur].1.temperature, ..Default::default() }, niveau: y0, exterieur: site.exterieur,
        }).collect();
        for i in 0..CASES {
            let n = site.vol[i];
            if n == 0 || n == DEHORS {
                continue;
            }
            let v = &mut l[n as usize - 1];
            let p = place(i);
            if v.cases == 0 {
                v.graine = i as u16;
            }
            v.cases += 1;
            v.couches[p[1]] += 1;
            for k in 0..3 {
                v.tranches[k][p[k]] += 1;
            }
            for f in 0..6 {
                let mur = match voisine(i, f) {
                    Some(j) => (site.vol[j] == 0).then(|| (site.piece, site.fixe[j])),
                    None => match site.cotes[f] {
                        Cote::Mur => Some((None, 0)),
                        Cote::Libre(_) => None,
                        Cote::Site(t) => {
                            let j = rang(du_plat(f ^ 1, crate::analyse::a_plat(f, p)));
                            (self.sites[t].fixe[j] != 0 || self.sites[t].bouche[j]).then(|| (self.sites[t].piece, self.sites[t].fixe[j]))
                        }
                    },
                };
                let Some((piece, m)) = mur else { continue };
                v.paroi += cube() * cube();
                if let (Some(k), Some(m)) = (piece, m.checked_sub(1).filter(|m| *m < u16::MAX - 1)) {
                    touche(&mut v.murs, (k, m as usize), p[1], (cube() * cube()) as f32);
                }
            }
        }
        for (i, m, aire) in &site.fils {
            let n = site.vol[*i as usize];
            if n != 0 && n != DEHORS {
                touche(&mut l[n as usize - 1].murs, (site.piece.unwrap(), *m as usize), place(*i as usize)[1], *aire);
            }
        }
        for v in &mut l {
            v.geom = v.cases as f64 * cube().powi(3);
            v.etendue = v.tranches.map(|t| t.iter().filter(|x| **x > 0).count() as u8);
        }
        self.volumes.extend(l);
    }

    /// Un site neuf : l'air du dehors, l'eau du dessin, ou ce qui y etait sauve.
    fn remplir(&mut self, s: usize, p: Option<&Posee>, vue: &Vue) {
        let site = &self.sites[s];
        let m = self.exterieurs[site.exterieur].1;
        let (air, t) = (m.pression / (R_AIR * m.temperature), m.temperature);
        let lot = site.base..site.base + site.esquisses.len();
        let mut eau = vec![0.0; lot.len()];
        let mut sauve = vec![false; lot.len()];
        if let Some(p) = p {
            for c in &p.reprise.contenus {
                if let Some(n) = site.vol.get(c.case as usize).filter(|n| **n != 0 && **n != DEHORS) {
                    let v = &mut self.volumes[site.base + *n as usize - 1];
                    v.verser(&c.gaz, c.eau, c.u, 1.0);
                    if let Some(t) = &c.charge {
                        v.entasser(t);
                    }
                    sauve[*n as usize - 1] = true;
                }
            }
            if !p.pleine {
                let t = &vue.tours[site.piece.unwrap()];
                for c in &p.analyse.eau {
                    let q = tourne_i(t, place(*c as usize).map(|x| 2 * x as i32 - 15)).map(|x| ((x + 15) / 2) as usize);
                    let n = site.vol[rang(q)];
                    if n != 0 && n != DEHORS {
                        eau[n as usize - 1] += cube().powi(3);
                    }
                }
            }
        }
        for (k, v) in self.volumes[lot].iter_mut().enumerate() {
            if sauve[k] {
                continue;
            }
            let e = eau[k].min(v.geom);
            v.eau = e * eau::eau(t).rl;
            v.gaz = if v.ouverte { [0.0; NG] } else { substances::air((v.geom - e) * air) };
            v.u = eau::energie_a(&v.melange(), v.eau, if v.ouverte { 0.0 } else { v.geom }, t);
        }
    }

    /// Verse dans les volumes d'un site ce que tenaient les anciens, au prorata des cases qu'ils ont en commun : les gaz selon
    /// la place, l'eau selon les cases mouillees.
    fn transvaser(&mut self, s: usize, vieux: &[u16], lot: &[Volume]) {
        let site = &self.sites[s];
        let (base, nn) = (site.base, site.esquisses.len());
        let mut communes = vec![[0.0f64; 2]; lot.len() * (nn + 2)];
        for i in 0..CASES {
            let o = vieux[i];
            if o == 0 || o == DEHORS {
                continue;
            }
            let v = &lot[o as usize - 1];
            let y = pave() * v.ou[1] as f64 + place(i)[1] as f64 * cube();
            let mouille = ((v.niveau - y) / cube()).clamp(0.0, 1.0);
            // 0 : recouvert ; 1 : le dehors ; ensuite, les neufs.
            let n = match site.vol[i] {
                0 => 0,
                DEHORS => 1,
                n => n as usize + 1,
            };
            let c = &mut communes[(o as usize - 1) * (nn + 2) + n];
            c[0] += 1.0 - 0.999 * mouille;
            c[1] += mouille;
        }
        let mut recu = vec![false; nn];
        for (o, v) in lot.iter().enumerate() {
            let c = &communes[o * (nn + 2)..(o + 1) * (nn + 2)];
            let e = eau::eau(v.etat.t);
            let ml = v.etat.liquide.min(v.eau);
            let ul = ml * e.ul;
            // Le tas va la ou il etait le plus.
            if let Some(t) = &v.charge {
                match (0..nn).filter(|n| c[n + 2][0] + c[n + 2][1] > 0.0).max_by(|a, b| (c[a + 2][0] + c[a + 2][1]).total_cmp(&(c[b + 2][0] + c[b + 2][1]))) {
                    Some(n) => self.volumes[base + n].entasser(t),
                    None => self.renverser(v.ou, (**t).clone()),
                }
            }
            for (phase, gaz, eau, u) in [(0, v.gaz, v.eau - ml, v.u - ul), (1, [0.0; NG], ml, ul)] {
                let total: f64 = c[1..].iter().map(|x| x[phase]).sum();
                if substances::total(&gaz) + eau <= 0.0 {
                    continue;
                }
                if total <= 0.0 {
                    // Tout est recouvert : cela passe a un voisin, ou se perd.
                    match (0..nn).max_by(|a, b| self.volumes[base + a].geom.total_cmp(&self.volumes[base + b].geom)) {
                        Some(n) => self.volumes[base + n].verser(&gaz, eau, u, 1.0),
                        None => self.perdre(v.ou, &gaz, eau, u, phase == 0),
                    }
                    continue;
                }
                for (n, x) in c.iter().enumerate().skip(1).filter(|x| x.1[phase] > 0.0) {
                    let k = x[phase] / total;
                    if n == 1 {
                        self.perdre(v.ou, &gaz.map(|x| k * x), k * eau, k * u, phase == 0);
                    } else {
                        recu[n - 2] = true;
                        self.volumes[base + n - 2].verser(&gaz, eau, u, k);
                    }
                }
            }
            // La place suit le contenu : l'escalier des cases ne serre ni ne detend rien.
            let total: f64 = c[1..].iter().map(|x| x[0] + x[1]).sum();
            for (n, x) in c.iter().enumerate().skip(2).filter(|_| total > 0.0 && !v.ouverte) {
                let part = (x[0] + x[1]) / total * (v.place() + v.encombre);
                let w = &mut self.volumes[base + n - 2];
                if part > 0.0 {
                    w.voulu = if w.voulu.is_finite() { w.voulu } else { 0.0 } + part;
                }
            }
        }
        for n in 0..nn {
            let v = &mut self.volumes[base + n];
            if recu[n] {
                v.etat.t = lot.iter().map(|o| o.etat.t).fold(f64::NAN, f64::max);
            }
            if v.ouverte {
                // Un volume qui s'ouvre perd son air ; l'eau garde sa chaleur.
                if v.air() > 0.0 || recu[n] {
                    let t = v.etat.t;
                    v.gaz = [0.0; NG];
                    v.u = v.eau * eau::eau(if t.is_finite() { t } else { T20 }).ul;
                }
            }
        }
    }

    fn perdre(&mut self, ou: P3, gaz: &Gaz, eau: f64, u: f64, vapeur: bool) {
        self.bilan.souffle(gaz, -1.0);
        self.bilan.eau -= eau;
        self.bilan.energie -= u;
        let s = self.sorties.entry(ou).or_default();
        if vapeur { s.vapeur += eau } else { s.eau += eau }
    }

    /// Un coulisseau a passe une case : les creux qu'il touche se redecoupent.
    fn redecouper(&mut self, sites: &[usize]) {
        let anciens: Vec<(usize, Vec<u16>)> = sites.iter().map(|s| (*s, self.sites[*s].vol.clone())).collect();
        self.boucher(sites);
        let mut tout = false;
        for s in sites {
            tout |= !self.inonder(*s).is_empty();
        }
        if tout {
            let gardes: Vec<(usize, Vec<u16>)> = (0..self.sites.len()).map(|s| (s, anciens.iter().find(|a| a.0 == s).map_or_else(|| self.sites[s].vol.clone(), |a| a.1.clone()))).collect();
            self.inonder_tout();
            return self.refaire(gardes);
        }
        self.refaire(anciens)
    }

    fn refaire(&mut self, anciens: Vec<(usize, Vec<u16>)>) {
        let mut vieux: Vec<Volume> = std::mem::take(&mut self.volumes);
        let bases: Vec<(usize, usize)> = {
            let mut b: Vec<usize> = self.sites.iter().map(|s| s.base).collect();
            b.push(vieux.len());
            (0..self.sites.len()).map(|s| (b[s], b[s + 1])).collect()
        };
        for s in 0..self.sites.len() {
            let lot: Vec<Volume> = vieux[bases[s].0..bases[s].1].iter_mut().map(|v| v.clone()).collect();
            match anciens.iter().find(|a| a.0 == s) {
                None => {
                    self.sites[s].base = self.volumes.len();
                    self.volumes.extend(lot);
                }
                Some((_, vol)) => {
                    self.volumes_du_site(s);
                    self.transvaser(s, vol, &lot);
                }
            }
        }
        self.rebrancher();
    }

    /// Refait les ouvertures ; ce qui coulait continue.
    fn rebrancher(&mut self) {
        let vieux = std::mem::take(&mut self.liens);
        self.brancher();
        for l in &mut self.liens {
            if let Some(v) = vieux.iter().find(|v| v.cle == l.cle) {
                l.continuer(v);
            }
        }
    }

    /// Les ouvertures entre volumes, ce que touchent les coulisseaux, et ce qui vit.
    fn brancher(&mut self) {
        let mut liens: Vec<Lien> = Vec::new();
        for s in 0..self.sites.len() {
            let site = &self.sites[s];
            for f in 0..6 {
                let voisin = match site.cotes[f] {
                    Cote::Mur => continue,
                    Cote::Site(_) if f % 2 == 1 => continue,
                    x => x,
                };
                let bout = |t: usize, n: u16| match n {
                    DEHORS => Bout::Dehors(self.sites[t].exterieur),
                    n => Bout::Volume(self.sites[t].base + n as usize - 1),
                };
                let mut trous: Vec<(Bout, Bout, usize, [u16; N], V3)> = Vec::new();
                for k in 0..256 {
                    let c = du_plat(f, k);
                    let n = site.vol[rang(c)];
                    if n == 0 {
                        continue;
                    }
                    let (mut a, mut b) = (bout(s, n), match voisin {
                        Cote::Libre(e) => Bout::Dehors(e),
                        Cote::Site(t) => match self.sites[t].vol[rang(du_plat(f ^ 1, k))] {
                            0 => continue,
                            n => bout(t, n),
                        },
                        Cote::Mur => unreachable!(),
                    });
                    if let (Bout::Dehors(_), Bout::Volume(_)) = (a, b) {
                        std::mem::swap(&mut a, &mut b);
                    }
                    let Bout::Volume(va) = a else { continue };
                    // Une cuve ouverte et l'air du dehors : c'est son bord qui compte.
                    let du_dessus = if self.volumes[va].site == s { f } else { f ^ 1 } == 2;
                    if self.volumes[va].ouverte && du_dessus && matches!(b, Bout::Dehors(e) if self.exterieurs[e].1.densite < 100.0) {
                        continue;
                    }
                    let mut ici = c.map(|x| x as f64 + 0.5);
                    ici[f / 2] += if f % 2 == 0 { 0.5 } else { -0.5 };
                    let ici: V3 = std::array::from_fn(|k| site.ou[k] as f64 * N as f64 + ici[k]);
                    match trous.iter_mut().find(|t| t.0 == a && t.1 == b) {
                        Some(t) => {
                            t.3[c[1]] += 1;
                            t.4 = plus(t.4, ici);
                        }
                        None => {
                            let mut h = [0; N];
                            h[c[1]] = 1;
                            trous.push((a, b, k, h, ici));
                        }
                    }
                }
                let y0 = pave() * site.ou[1] as f64;
                for (a, b, k, h, somme) in trous {
                    let couche = f / 2 == 1;
                    let y = y0 + if f == 2 { pave() } else { 0.0 };
                    let aire = h.iter().map(|x| *x as f64).sum::<f64>() * cube() * cube();
                    let couches = if couche { vec![(y, y, aire)] } else { h.iter().enumerate().filter(|x| *x.1 > 0).map(|(j, n)| (y0 + j as f64 * cube(), y0 + j as f64 * cube(), *n as f64 * cube() * cube())).collect() };
                    let de_a = matches!(a, Bout::Volume(v) if self.volumes[v].site == s);
                    // Le plus haut des deux est de l'autre cote de la face du dessus.
                    let dessus = if !couche { 0 } else if (f == 2) == de_a { -1 } else { 1 };
                    let mut l = Lien { a, b, couches, dessus, aire, longueur: 0.0, zeta: 0.0, lisse: 0.0, face: Some(if de_a { f } else { f ^ 1 }), gros: true, cle: (case_du_monde(site.ou, rang(du_plat(f, k))), f as u8), eau: 0.0, gaz: 0.0, vite: 0.0, mouillee: false, mele: [0.0; 2], recoit: None, sort: site.ou, milieu: fois(somme, cube() / h.iter().map(|x| *x as f64).sum::<f64>()), vers: FACES[if de_a { f } else { f ^ 1 }].map(|x| x as f64) };
                    if let Bout::Dehors(e) = b {
                        l.sort = self.exterieurs[e].0;
                        let sous = du_plat(f, k);
                        let mut c = case_du_monde(site.ou, rang(sous));
                        c = pousse(c, f / 2, if f % 2 == 0 { 1 } else { -1 });
                        if !de_a {
                            c = case_du_monde(site.ou, rang(sous));
                        }
                        l.recoit = self.tombe(c);
                    }
                    liens.push(l);
                }
            }
        }
        // Ce qui entre par une face sort par celle d'en face, s'il y en a une ; sinon il tourne.
        let mut faces = vec![0u8; self.volumes.len()];
        for l in &liens {
            for (k, b) in [l.a, l.b].into_iter().enumerate() {
                if let (Bout::Volume(v), Some(f)) = (b, l.face) {
                    faces[v] |= 1 << (f ^ k);
                }
            }
        }
        for l in &mut liens {
            self.freiner(l, l.face.unwrap(), |v, f| faces[v] & (1 << (f ^ 1)) != 0 || faces[v] & !(3 << (f & 6)) == 0);
        }
        self.trous_fins(&mut liens);
        let mut appuis = Vec::new();
        for c in &self.coulisseaux {
            appuis.push(self.appuyer(c, &mut liens));
        }
        for (c, a) in self.coulisseaux.iter_mut().zip(appuis) {
            c.appuis = a;
        }
        // Ce qui vit : ce que de l'eau, un coulisseau ou l'eau du monde touchent, de proche en proche.
        let nv = self.volumes.len();
        for v in &mut self.volumes {
            v.vif = v.eau > 1e-9 * pave3() || v.brule();
        }
        for (b, _) in self.coulisseaux.iter().flat_map(|c| &c.appuis) {
            if let Bout::Volume(v) = b {
                self.volumes[*v].vif = true;
            }
        }
        let mut voisins: Vec<Vec<usize>> = vec![Vec::new(); nv];
        for l in &liens {
            match (l.a, l.b) {
                (Bout::Volume(a), Bout::Volume(b)) => {
                    voisins[a].push(b);
                    voisins[b].push(a);
                }
                (Bout::Volume(a), Bout::Dehors(e)) if self.exterieurs[e].1.densite > 100.0 => self.volumes[a].vif = true,
                _ => {}
            }
        }
        let mut file: Vec<usize> = (0..nv).filter(|v| self.volumes[*v].vif).collect();
        while let Some(v) = file.pop() {
            for w in std::mem::take(&mut voisins[v]) {
                if !std::mem::replace(&mut self.volumes[w].vif, true) {
                    file.push(w);
                }
            }
        }
        liens.retain(|l| matches!(l.a, Bout::Volume(v) if self.volumes[v].vif));
        self.liens = liens;
        self.inconnues = (0..nv).filter(|v| self.volumes[*v].vif && !self.volumes[*v].ouverte).collect();
        let place = |b: &Bout| if let Bout::Volume(v) = b { self.inconnues.binary_search(v).ok() } else { None };
        let mut paires: Vec<(usize, usize)> = self.liens.iter().filter_map(|l| Some((place(&l.a)?, place(&l.b)?))).collect();
        // Des coulisseaux qu'un meme rotor tient melent leurs volumes.
        let mut tenus: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (n, c) in self.coulisseaux.iter().enumerate() {
            let l: Vec<usize> = c.appuis.iter().filter_map(|a| place(&a.0)).collect();
            tenus.entry(usize::MAX - n).or_default().extend(&l);
            for k in &c.cames {
                tenus.entry(k.rotor).or_default().extend(&l);
            }
        }
        for l in tenus.values() {
            paires.extend(l.iter().flat_map(|a| l.iter().map(move |b| (*a, *b))));
        }
        self.motif = Creux::nouveau(self.inconnues.len(), paires);
        self.pencher();
        for v in &mut self.volumes {
            if v.voulu.is_finite() {
                v.ecart = if v.ouverte { 0.0 } else { v.voulu - v.geom - v.delta };
                v.voulu = f64::NAN;
            }
        }
    }

    /// Ce que freine une ouverture, d'apres les deux creux qu'elle joint.
    fn freiner(&self, l: &mut Lien, f: usize, tout_droit: impl Fn(usize, usize) -> bool) {
        let axe = f / 2;
        let mut part = [0.0; 2];
        for (k, b) in [l.a, l.b].into_iter().enumerate() {
            let Bout::Volume(n) = b else {
                l.longueur += 0.25 * l.aire.sqrt();
                continue;
            };
            let v = &self.volumes[n];
            // Un conduit coude est plus long que sa boite : son creux sur sa section, d'apres ses parois.
            let d = v.diametre();
            let droit = v.etendue[axe].max(1) as f64 * cube() / 2.0;
            let long = (0.5 * v.geom / (d * d)).clamp(droit, 2.0 * droit);
            let s = v.geom / (2.0 * long);
            l.longueur += long * (l.aire / s).min(1.0) + 0.25 * l.aire.sqrt() * (1.0 - l.aire / s).max(0.0);
            l.zeta += darcy(d) * long / d * (l.aire / s).powi(2);
            l.lisse += 32.0 * long / (d * d * s);
            // De la face au milieu, tranche par tranche : ce qui s'etrangle et s'elargit perd de son elan (Borda et Carnot).
            let face = if k == 0 { f } else { f ^ 1 };
            let pleines: Vec<f64> = (0..N).map(|j| v.tranches[axe][if face % 2 == 0 { N - 1 - j } else { j }] as f64 * cube() * cube()).skip_while(|a| *a <= 0.0).take_while(|a| *a > 0.0).collect();
            part[k] = (l.aire / pleines.first().copied().unwrap_or(s)).min(1.0);
            if tout_droit(n, face) {
                for w in pleines[..pleines.len() / 2 + 1].windows(2) {
                    let (petit, grand) = (w[0].min(w[1]), w[0].max(w[1]));
                    l.zeta += 0.5 * (l.aire / petit).powi(2) * ((1.0 - petit / grand).powi(2) + 0.5 * (1.0 - petit / grand));
                }
            } else {
                // Un coude a angle vif (Idelchik : 1,1 en tout, d'une face a l'autre), et ce qui l'etrangle.
                let petit = pleines.iter().copied().fold(l.aire, f64::min);
                l.zeta += 0.55 * (l.aire / s).min(1.0).powi(2) + 1.5 * (l.aire / petit - 1.0).powi(2);
            }
        }
        // Le sens peut changer : la moyenne des deux.
        l.zeta += 0.5 * (idelchik(part[0], part[1]) + idelchik(part[1], part[0]));
    }

    /// Le volume ouvert ou tombe ce qui lache prise a cette case.
    fn tombe(&self, mut c: C3) -> Option<usize> {
        for _ in 0..16 * N {
            match self.lieu(c) {
                Lieu::Plein => return None,
                Lieu::Volume(v) => return self.volumes[v].ouverte.then_some(v),
                Lieu::Dehors(_) => c[1] -= 1,
            }
        }
        None
    }

    /// Les trous ronds des cases percees, d'une piece a l'autre s'il le faut.
    fn trous_fins(&self, liens: &mut Vec<Lien>) {
        for s in 0..self.sites.len() {
            for (i, axe, d) in &self.sites[s].perces {
                let c = case_du_monde(self.sites[s].ou, *i as usize);
                let perce = |c: C3| {
                    let (b, i) = bloc(c);
                    self.place.get(&b).and_then(|s| self.sites[*s].perces.iter().find(|p| p.0 as usize == i && p.1 == *axe).map(|p| p.2))
                };
                if perce(pousse(c, *axe, -1)).is_some() {
                    continue;
                }
                let (mut n, mut fin) = (1, *d);
                while let Some(d) = perce(pousse(c, *axe, n)) {
                    fin = fin.min(d);
                    n += 1;
                }
                let vers = |c: C3| match self.lieu(c) {
                    Lieu::Plein => None,
                    Lieu::Volume(v) => Some(Bout::Volume(v)),
                    Lieu::Dehors(p) => Some(Bout::Dehors(self.exterieurs.iter().position(|e| e.0 == p)?)),
                };
                let (ca, cb) = (pousse(c, *axe, -1), pousse(c, *axe, n));
                let (Some(mut a), Some(mut b)) = (vers(ca), vers(cb)) else { continue };
                let y = |c: C3| (c[1] as f64 + 0.5) * cube();
                let debout = *axe == 1;
                let (mut ya, mut yb) = if debout { (c[1] as f64 * cube(), (c[1] + n) as f64 * cube()) } else { (y(c), y(c)) };
                let mut bas = 1;
                let (mut haut_de_b, mut dehors) = (cb, cb);
                if let (Bout::Dehors(_), Bout::Volume(_)) = (a, b) {
                    std::mem::swap(&mut a, &mut b);
                    std::mem::swap(&mut ya, &mut yb);
                    bas = -1;
                    (haut_de_b, dehors) = (ca, ca);
                }
                if a == b || matches!(a, Bout::Dehors(_)) {
                    continue;
                }
                let aire = FRAC_PI_4 * fin * fin;
                let long = n as f64 * cube();
                liens.push(Lien {
                    a, b, couches: vec![(ya, yb, aire)], dessus: if debout { -bas } else { 0 }, aire, longueur: long + 0.5 * fin, zeta: 1.5 + darcy(fin) * long / fin, lisse: 32.0 * long / (fin * fin * aire),
                    face: None, gros: false, cle: (c, 6 + *axe as u8), eau: 0.0, gaz: 0.0, vite: 0.0, mouillee: false, mele: [0.0; 2], recoit: if matches!(b, Bout::Dehors(_)) { self.tombe(haut_de_b) } else { None }, sort: bloc(dehors).0,
                    milieu: plus(c.map(|x| (x as f64 + 0.5) * cube()), fois(crate::geometrie::axe(*axe), 0.5 * (n - 1) as f64 * cube())), vers: fois(crate::geometrie::axe(*axe), bas as f64),
                });
            }
        }
    }

    /// Ce que touchent les bouts d'un coulisseau ; son jeu et sa levee sont des fuites.
    fn appuyer(&self, c: &Coulisseau, liens: &mut Vec<Lien>) -> Vec<(Bout, Appui)> {
        let mut l: Vec<(Bout, Appui)> = Vec::new();
        let vers = |q: C3| match self.lieu(q) {
            Lieu::Plein => None,
            Lieu::Volume(v) => Some(Bout::Volume(v)),
            Lieu::Dehors(p) => Some(self.exterieurs.iter().position(|e| e.0 == p).map_or(Bout::Dehors(self.sites[self.place[&c.pieces[0]]].exterieur), Bout::Dehors)),
        };
        let debout = c.axe == 1;
        // Un siege : ce que le bout touche de plein (combien, et la somme des hauteurs).
        let mut siege = [(0usize, 0.0f64); 2];
        for (cote, cases) in [&c.avant, &c.arriere].into_iter().enumerate() {
            for q in cases {
                let q = pousse(*q, c.axe, c.k);
                let y = if debout { (q[1] + cote as i32) as f64 * cube() } else { (q[1] as f64 + 0.5) * cube() };
                let Some(b) = vers(q) else {
                    siege[cote] = (siege[cote].0 + 1, siege[cote].1 + y);
                    continue;
                };
                let k = l.iter().position(|x| x.0 == b).unwrap_or_else(|| {
                    l.push((b, Appui::default()));
                    l.len() - 1
                });
                let a = &mut l[k].1;
                let (aire, haut) = if cote == 0 { (&mut a.avant, &mut a.y_avant) } else { (&mut a.arriere, &mut a.y_arriere) };
                *haut += (y - *haut) * cube() * cube() / (*aire + cube() * cube());
                *aire += cube() * cube();
            }
        }
        let ici = self.sites[self.place[&c.pieces[0]]].ou;
        let fuite = |a: Bout, b: Bout, y: f64, aire: f64, longueur: f64, lisse: f64, n: u8| {
            let (a, b) = if matches!(a, Bout::Dehors(_)) { (b, a) } else { (a, b) };
            Lien { a, b, couches: vec![(y, y, aire)], dessus: 0, aire, longueur, zeta: 2.0, lisse, face: None, gros: false, cle: (case_du_monde(c.pieces[0], c.cle.1), n), eau: 0.0, gaz: 0.0, vite: 0.0, mouillee: false, mele: [0.0; 2], recoit: None, sort: ici, milieu: [0.0; 3], vers: [0.0; 3] }
        };
        // Le jeu : du creux de devant a celui de derriere, tout autour de ce que les parois serrent.
        let mut serre = 0usize;
        let mut tranches = BTreeSet::new();
        let mut autour: Vec<(Bout, usize, [usize; 2])> = Vec::new();
        let bouts: [BTreeSet<C3>; 2] = [c.avant.iter().map(|q| pousse(*q, c.axe, -1)).collect(), c.arriere.iter().map(|q| pousse(*q, c.axe, 1)).collect()];
        for (q, sienne) in &c.flancs {
            match vers(pousse(*q, c.axe, c.k)) {
                None => {
                    serre += 1;
                    tranches.insert(sienne[c.axe]);
                }
                Some(b) => {
                    let k = autour.iter().position(|x| x.0 == b).unwrap_or_else(|| {
                        autour.push((b, 0, [0; 2]));
                        autour.len() - 1
                    });
                    autour[k].1 += 1;
                    for e in 0..2 {
                        autour[k].2[e] += bouts[e].contains(sienne) as usize;
                    }
                }
            }
        }
        let gros = |avant: bool| l.iter().filter(|x| if avant { x.1.avant > 0.0 } else { x.1.arriere > 0.0 }).max_by(|x, y| if avant { x.1.avant.total_cmp(&y.1.avant) } else { x.1.arriere.total_cmp(&y.1.arriere) }).map(|x| (x.0, if avant { x.1.y_avant } else { x.1.y_arriere }));
        let hauteur = c.cases.iter().map(|q| q[1] as f64 + 0.5).sum::<f64>() / c.cases.len() as f64 * cube();
        if let (Some(a), Some(b), true) = (gros(true), gros(false), serre > 0) {
            if a.0 != b.0 && (matches!(a.0, Bout::Volume(_)) || matches!(b.0, Bout::Volume(_))) {
                let long = tranches.len() as f64 * cube();
                let perimetre = serre as f64 * cube() * cube() / long;
                liens.push(fuite(a.0, b.0, hauteur, perimetre * c.jeu, long, 12.0 * long / (perimetre * c.jeu.powi(3)), 10));
            }
        }
        // La levee : a peine decolle de son siege, un clapet laisse passer tout autour de son bout.
        let part = c.s / cube() - c.k as f64;
        for cote in 0..2 {
            let leve = if cote == 0 { -part } else { part };
            if siege[cote].0 == 0 || leve <= 1e-3 {
                continue;
            }
            for (b, x) in l.iter().filter(|x| if cote == 0 { x.1.avant > 0.0 } else { x.1.arriere > 0.0 }) {
                let (aire, y) = if cote == 0 { (x.avant, x.y_avant) } else { (x.arriere, x.y_arriere) };
                let Some(a) = autour.iter().filter(|a| a.2[cote] > 0 && a.0 != *b).max_by_key(|a| a.2[cote]) else { continue };
                if matches!(a.0, Bout::Volume(_)) || matches!(b, Bout::Volume(_)) {
                    let trou = (4.0 * aire.sqrt() * leve * cube()).min(aire);
                    liens.push(fuite(*b, a.0, y, trou, cube(), 0.0, 11 + cote as u8));
                }
            }
        }
        // Sous un bout pose sur du plein, l'eau et l'air se glissent : la moitie de la pression d'a cote, la moitie de celle du trou.
        for cote in 0..2 {
            if siege[cote].0 == 0 {
                continue;
            }
            let (aire, y) = (siege[cote].0 as f64 * cube() * cube(), siege[cote].1 / siege[cote].0 as f64);
            let a_cote = autour.iter().filter(|a| a.2[cote] > 0).max_by_key(|a| a.2[cote]).map(|a| a.0);
            let trou = l.iter().filter(|x| if cote == 0 { x.1.avant > 0.0 } else { x.1.arriere > 0.0 }).max_by(|x, y| (x.1.avant + x.1.arriere).total_cmp(&(y.1.avant + y.1.arriere))).map(|x| x.0);
            let qui: Vec<Bout> = [a_cote, trou].into_iter().flatten().collect();
            for b in &qui {
                let k = l.iter().position(|x| x.0 == *b).unwrap_or_else(|| {
                    l.push((*b, Appui::default()));
                    l.len() - 1
                });
                let a = &mut l[k].1;
                let (total, haut) = if cote == 0 { (&mut a.avant, &mut a.y_avant) } else { (&mut a.arriere, &mut a.y_arriere) };
                let part = aire / qui.len() as f64;
                *haut += (y - *haut) * part / (*total + part);
                *total += part;
            }
        }
        l
    }

    /// Les volumes d'apres la place exacte des coulisseaux.
    fn pencher(&mut self) {
        for v in &mut self.volumes {
            v.delta = 0.0;
            v.fines = [0.0; N];
        }
        for n in 0..self.coulisseaux.len() {
            let c = &self.coulisseaux[n];
            let x = (c.s / cube() - c.k as f64) as f32;
            if x != 0.0 {
                // Devant, il couvre ; derriere, il decouvre ; ou l'inverse s'il recule.
                let mut fines: Vec<(usize, usize, f32)> = Vec::new();
                for (cases, sens) in [(&c.avant, 1), (&c.arriere, -1)] {
                    for q in cases {
                        let q = pousse(*q, c.axe, c.k);
                        let Lieu::Volume(v) = self.lieu(q) else { continue };
                        let couvre = x * sens as f32;
                        let y = if couvre > 0.0 { q[1] } else { pousse(q, c.axe, -sens)[1] };
                        fines.push((v, (y - self.volumes[v].ou[1] * N as i32).clamp(0, N as i32 - 1) as usize, -couvre));
                    }
                }
                for (v, y, x) in fines {
                    self.volumes[v].fines[y] += x;
                }
            }
        }
        for c in &self.coulisseaux {
            for (b, a) in &c.appuis {
                if let Bout::Volume(v) = b {
                    self.volumes[*v].delta += (a.arriere - a.avant) * (c.s - c.k as f64 * cube());
                }
            }
        }
    }

    /// Temperature, pression et niveau de chaque volume vivant.
    fn etats(&mut self) {
        let feu = self.volumes.iter().any(|v| v.charge.is_some());
        for v in self.volumes.iter_mut().filter(|v| v.vif) {
            let t0 = if v.etat.t.is_finite() && v.etat.t > 1.0 { v.etat.t } else { T20 };
            if v.ouverte {
                let p = self.exterieurs[v.exterieur].1.pression;
                if v.eau < 1e-7 * pave3() {
                    v.eau = v.eau.max(0.0);
                    v.etat = Etat { t: t0, p, vl: 1e-3, liquide: v.eau, ..Default::default() };
                    v.u = v.eau * eau::eau(t0).ul;
                } else {
                    let (mut t, ul) = (t0, v.u / v.eau);
                    for _ in 0..8 {
                        let e = eau::eau(t);
                        t = (t + (ul - e.ul) / 4200.0).clamp(eau::T_MIN, eau::T_MAX);
                    }
                    let e = eau::eau(t);
                    v.etat = Etat { t, p, liquide: v.eau, vapeur: 0.0, gaz: 0.0, vl: 1.0 / e.rl, pv: e.p };
                }
            } else {
                // Un creux qui a de l'air n'a pas besoin que les cases tombent juste.
                if v.ecart != 0.0 && v.etat.gaz > 10.0 * v.ecart.abs() {
                    v.ecart *= 0.8;
                    if v.ecart.abs() < 1e-9 * pave3() {
                        v.ecart = 0.0;
                    }
                }
                v.etat = eau::etat(&v.melange(), v.eau, v.u, v.place(), t0);
            }
            v.rosee = if feu && !v.ouverte && v.etat.liquide < 3.0 * v.geom { v.etat.liquide } else { 0.0 };
            // Le niveau : couche par couche.
            let mut reste = v.etat.liquide * v.etat.vl;
            let plein = !v.ouverte && v.etat.gaz < 1e-6 * v.geom;
            let y0 = pave() * v.ou[1] as f64;
            let couche = |j: usize| (v.couches[j] as f64 + v.fines[j] as f64).max(0.0);
            let fond = (0..N).find(|j| couche(*j) > 1e-3).unwrap_or(0);
            v.niveau = y0 + fond as f64 * cube();
            if v.etat.liquide - v.rosee < 1e-7 * pave3() {
                // A sec : pas meme une flaque.
                v.niveau -= 1e-3 * pave();
                continue;
            }
            for j in fond..N {
                let place = couche(j) * cube().powi(3);
                if place <= 1e-3 * cube().powi(3) {
                    continue;
                }
                v.niveau = y0 + (j as f64 + if plein { 1.0 } else { (reste / place).min(1.0) }) * cube();
                reste -= place;
                if reste <= 0.0 && !plein {
                    break;
                }
            }
        }
    }

    fn regard(&self, b: Bout) -> Regard {
        match b {
            Bout::Volume(v) => {
                let v = &self.volumes[v];
                let e = &v.etat;
                if v.ouverte {
                    let m = &self.exterieurs[v.exterieur].1;
                    return Regard { p: e.p, niveau: v.niveau, rho: 1.0 / e.vl, noye: false, gaz: m.pression / (R_AIR * m.temperature), rt: R_AIR * m.temperature, y0: 0.0, lourd: 0.0 };
                }
                let (air, m) = (v.melange(), &self.exterieurs[v.exterieur].1);
                // La chaleur du dernier pas serre encore les gaz d'un foyer : ils pesent ce qu'ils peseront une fois detendus.
                let detend = if v.flambe() && m.densite < 100.0 { (m.pression / e.p.max(1e3)).powf(1.0 / 1.4) } else { 1.0 };
                let gaz = if e.gaz > 0.0 { (air.kg + e.vapeur) / e.gaz * detend } else { 0.0 };
                let rt = (air.nr + e.vapeur * R_VAPEUR) / (air.kg + e.vapeur).max(1e-12 * pave3()) * e.t;
                // Avec de l'eau, la pression est celle de sa surface ; sinon, celle du milieu.
                let (y0, dehors) = (if e.liquide > 1e-6 * pave3() { v.niveau } else { v.milieu() }, if m.densite > 100.0 { 1.2 } else { m.pression / (R_AIR * m.temperature) });
                // Au-dessus d'un coin de braises monte une colonne chaude, dans un tas encore froid.
                let coin = v.charge.as_ref().filter(|c| c.t < BRAISES).map_or(0.0, |c| c.braise.sqrt());
                let colonne = gaz * (1.0 - coin * (1.0 - e.t / BRAISES).max(0.0));
                Regard { p: e.p, niveau: v.niveau, rho: 1.0 / e.vl, noye: false, gaz, rt: rt.max(1e3), y0, lourd: colonne - dehors }
            }
            Bout::Dehors(e) => {
                let (ou, m) = &self.exterieurs[e];
                let noye = m.densite > 100.0;
                Regard { p: m.pression, niveau: pave() * (ou[1] as f64 + 0.5), rho: m.densite, noye, gaz: m.pression / (R_AIR * m.temperature), rt: R_AIR * m.temperature, y0: 0.0, lourd: 0.0 }.sec()
            }
        }
    }

    /// Les filets de chaque ouverture, d'apres ce que chaque cote montre a chaque hauteur.
    fn brins(&self, dt: f64) -> Vec<Brin> {
        let mut l = Vec::new();
        // La plus vive des eaux de chaque volume (m/s) : son elan passe a l'ouverture qu'elle atteint.
        let mut vives = vec![0.0f64; self.volumes.len()];
        for li in &self.liens {
            for b in [li.a, li.b] {
                if let Bout::Volume(v) = b {
                    if li.mouillee {
                        vives[v] = vives[v].max(li.vite.abs() * (li.aire / self.volumes[v].section(li.face.unwrap_or(0) / 2)).min(1.0));
                    }
                }
            }
        }
        for (n, li) in self.liens.iter().enumerate() {
            let (a, b) = (self.regard(li.a), self.regard(li.b));
            // L'eau, les gaz : l'aire, et ce qui pousse en plus de la difference des pressions.
            let mut part = [[0.0f64; 2]; 2];
            let mut retour = [[false; 2]; 2];
            for (ya, yb, aire) in &li.couches {
                let milieu = if li.dessus == 0 && li.gros { 0.5 * cube() } else { 0.0 };
                // Le poids de l'eau dans un trou qui descend, ou la legerete des gaz.
                let chute = |liquide: bool| if liquide { a.rho.max(b.rho) * G * (ya - yb) } else { 0.5 * (a.lourd + b.lourd) * G * (ya - yb) };
                let ((pa, la), (pb, lb)) = (a.en(ya + milieu), b.en(yb + milieu));
                let d = pa - pb;
                // Couchee, c'est le mouvement qui dit d'ou vient ce qui passe : l'elan, et ce que la pression y ajoute.
                let lance = if li.dessus != 0 && li.gros { li.vite * li.longueur / dt * if li.mouillee { a.rho.max(b.rho) } else if li.vite > 0.0 { a.gaz } else { b.gaz } } else { 0.0 };
                let (donne, eau) = if d + lance > 0.0 || (d + lance == 0.0 && la) { (0, la) } else { (1, lb) };
                let niveau = if donne == 0 { a } else { b };
                let y = if donne == 0 { *ya } else { *yb };
                // Une couche a demi mouillee : l'eau en bas, les gaz en haut.
                let mouille = if niveau.noye { 1.0 } else if !li.gros { eau as u8 as f64 } else if li.dessus != 0 {
                    // Couchee : une flaque qui passe toute avant la fin du pas laisse la place aux gaz ; un reste de gaz, a l'eau.
                    let file = (li.vite.abs() * dt).max(1e-9 * pave());
                    let dessus = (li.dessus > 0) == (donne == 0);
                    if dessus { if eau { ((niveau.niveau - y) / file).min(1.0) } else { 0.0 } } else if eau { 1.0 } else if niveau.niveau > y - cube() { (1.0 - (y - niveau.niveau) / file).clamp(0.0, 1.0) } else { 0.0 }
                } else { ((niveau.niveau - y) / cube()).clamp(0.0, 1.0) };
                for (phase, w, h) in [(0, mouille, 0.5 * mouille * cube()), (1, 1.0 - mouille, (1.0 - 0.5 * (1.0 - mouille)) * cube())] {
                    if w <= 1e-9 {
                        continue;
                    }
                    let h = if milieu == 0.0 { 0.0 } else { h };
                    let ((pa, la), (pb, lb)) = (a.en(ya + h), b.en(yb + h));
                    let (la, lb) = if li.dessus != 0 && li.gros { if donne == 0 { (phase == 0, lb) } else { (la, phase == 0) } } else { (la, lb) };
                    part[phase][0] += aire * w;
                    part[phase][1] += aire * w * (pa - pb + chute(phase == 0) - (a.p - b.p));
                    retour[phase][0] |= la == (phase == 0);
                    retour[phase][1] |= lb == (phase == 0);
                }
            }
            for phase in 0..2 {
                let [aire, h] = part[phase];
                if aire <= 0.0 {
                    continue;
                }
                let gaz = phase == 1;
                let h = h / aire + self.pale(li);
                let place = |b: &Bout| if let Bout::Volume(v) = b { self.inconnues.binary_search(v).ok() } else { None };
                let d = a.p - b.p + h;
                let source = if d >= 0.0 { a } else { b };
                let rho = if gaz { source.gaz.max(1e-4) } else { source.rho };
                if gaz && source.gaz <= 0.0 {
                    continue;
                }
                let mu = if gaz { VISCOSITE_GAZ * (self.chaud(if d >= 0.0 { li.a } else { li.b }) / T20).powf(0.7) } else { eau::visqueuse(self.chaud(if d >= 0.0 { li.a } else { li.b })) };
                let k = li.aire / aire;
                let lit = if gaz { self.lit(li) } else { (0.0, 0.0) };
                let mut avant = if gaz { li.gaz } else { li.eau };
                if li.gros && (li.dessus != 0 || avant == 0.0) {
                    // L'eau remplace le gaz, ou l'inverse : le mouvement continue. Mais un souffle ne lance pas l'eau qui dort.
                    let elan = match if li.vite >= 0.0 { li.a } else { li.b } {
                        Bout::Volume(v) if !gaz && !li.mouillee => vives[v],
                        _ => f64::INFINITY,
                    };
                    avant = li.vite.clamp(-elan, elan) * rho * aire;
                }
                let (va, vb) = if gaz { (a.rt, b.rt) } else { (1.0 / a.rho, 1.0 / b.rho) };
                let carre = li.zeta / (2.0 * rho * aire * aire) + lit.1 / rho;
                l.push(Brin {
                    lien: n, masse: rho * aire, a: place(&li.a), b: place(&li.b), pa: a.p, pb: b.p, h, inertie: li.longueur / aire / dt, lin: (li.lisse * k + lit.0) * mu / rho, carre, libre: carre,
                    avant, autour: avant, pas: 0.0, m: avant, ga: 0.0, gb: 0.0, gaz, son: [a.rt, b.rt].map(|rt| aire * sonique(rt)), retour: retour[phase], va, vb,
                });
            }
        }
        l
    }
    fn chaud(&self, b: Bout) -> f64 {
        match b {
            Bout::Volume(v) => self.volumes[v].etat.t,
            Bout::Dehors(e) => self.exterieurs[e].1.temperature,
        }
    }
    /// Ce que les pales d'une piece qui tourne prennent ou donnent de pression a une ouverture (Pa, de a vers b).
    fn pale(&self, l: &Lien) -> f64 {
        let Some(f) = l.face else { return 0.0 };
        let mut h = 0.0;
        for (b, f) in [(l.a, f), (l.b, f ^ 1)] {
            let Bout::Volume(v) = b else { continue };
            let v = &self.volumes[v];
            if let Some(p) = self.sites[v.site].piece.and_then(|k| self.poussees.get(&k)) {
                // La force des pales sur le fluide, le long de l'axe positif, puis de a vers b.
                let sens = if (f % 2 == 0) == (b == l.a) { 1.0 } else { -1.0 };
                h -= 0.5 * p[f / 2] / v.section(f / 2) * sens;
            }
        }
        h
    }

    /// Fait passer `dt` secondes ; vrai si rien ne bouge.
    pub(crate) fn avancer(&mut self, pieces: &mut [Posee], rotors: &mut [Rotor], dt: f64, evenements: &mut Vec<Evenement>) -> bool {
        if self.vide() || (self.coulisseaux.is_empty() && !self.volumes.iter().any(|v| v.vif)) {
            return true;
        }
        let nu = self.inconnues.len();
        let flots = self.flots();
        let mobiles = self.saisir(rotors, &flots, dt);
        let mut brins = self.brins(dt);
        let mut p: Vec<f64> = self.inconnues.iter().map(|v| self.volumes[*v].etat.p.max(1.0)).collect();
        let p0 = p.clone();
        // Newton : la place que prend ce que chaque volume garde doit faire celle qu'il a.
        let mut a = vec![0.0; self.motif.termes()];
        let mut b = vec![0.0; nu];
        let des_gaz = mobiles.is_empty() && self.volumes.iter().all(|v| !v.vif || v.etat.liquide - v.rosee < 1e-6 * pave3());
        let mut faute = self.fautes(&p0, &p, &mut brins, &mobiles, dt, !des_gaz, &mut a, &mut b);
        for _ in 0..60 {
            if nu == 0 || (faute.1 < 1e-7 && !(des_gaz && brins.iter_mut().fold(false, |f, r| r.etrangler(&p) | f))) || !self.motif.resoudre(&mut a, &mut b) {
                break;
            }
            if des_gaz {
                // Rien que des gaz, et de longs pas : on cherche les debits et les pressions a la fois. Autour d'un debit, un
                // frottement est presque une droite.
                for (p, pas) in p.iter_mut().zip(&b) {
                    *p = (*p + pas).clamp(0.2 * *p, 5.0 * *p).max(1.0);
                }
                for r in &mut brins {
                    r.couler(&p);
                    // S'il va et vient d'un tour a l'autre, on le met entre les deux.
                    let pas = r.m - r.autour;
                    let hesite = pas * r.pas < 0.0 && pas.abs() > 0.3 * r.pas.abs();
                    r.pas = if hesite { 0.5 * pas } else { pas };
                    r.autour += r.pas;
                }
                faute = self.fautes(&p0, &p, &mut brins, &mobiles, dt, false, &mut a, &mut b);
                continue;
            }
            // Un pas trop long se raccourcit.
            let (pas, depart) = (b.clone(), p.clone());
            let mut k = 1.0;
            loop {
                for n in 0..nu {
                    p[n] = (depart[n] + k * pas[n]).max(0.2 * depart[n]).max(1.0);
                }
                let neuve = self.fautes(&p0, &p, &mut brins, &mobiles, dt, true, &mut a, &mut b);
                if neuve.0 < faute.0 * (1.0 - 1e-3 * k) || k < 1e-6 {
                    faute = neuve;
                    break;
                }
                k *= 0.3;
            }
        }
        if des_gaz && faute.1 > 1e-4 && dt > 1e-3 {
            // Rien n'a encore bouge : on refait ce pas en deux.
            self.coupes += 1;
            let calme = self.avancer(pieces, rotors, 0.5 * dt, evenements);
            return self.avancer(pieces, rotors, 0.5 * dt, evenements) && calme;
        }
        self.pire = self.pire.max(faute.1);
        // Nul ne donne plus que ce qu'il a.
        let mut sort = vec![[0.0f64; 2]; self.volumes.len()];
        for r in &brins {
            let l = &self.liens[r.lien];
            if let Bout::Volume(v) = if r.m >= 0.0 { l.a } else { l.b } {
                sort[v][r.gaz as usize] += r.m.abs() * dt;
            }
        }
        let mut part = vec![[1.0f64; 2]; self.volumes.len()];
        let mut presse = 0.0f64;
        for (v, (s, k)) in self.volumes.iter().zip(sort.iter().zip(&mut part)) {
            for (phase, a_lui) in [v.etat.liquide, v.air() + v.etat.vapeur].into_iter().enumerate() {
                if s[phase] > 0.0 && !(phase == 1 && v.ouverte) {
                    k[phase] = (0.9 * a_lui / s[phase]).min(1.0);
                    if phase == 1 && v.etat.gaz > 1e-4 * pave3() {
                        presse = presse.max(s[1] / a_lui.max(1e-9) / dt);
                    }
                }
            }
        }
        let mut agite = 0.0f64;
        for l in &mut self.liens {
            (l.eau, l.gaz, l.vite, l.mouillee) = (0.0, 0.0, 0.0, false);
        }
        // Les creux ou il n'y a que des gaz se traitent le long du courant : ce qui y entre s'y mele, y brule, y laisse sa chaleur au
        // tas, et seulement alors en repart.
        let secs: Vec<bool> = self.volumes.iter().map(|v| des_gaz && v.vif && !v.ouverte && v.etat.liquide - v.rosee < 1e-9 * pave3() && (v.charge.is_some() || v.eau * R_VAPEUR < 0.4 * v.melange().nr)).collect();
        let mut attend = vec![0usize; self.volumes.len()];
        let mut partent: Vec<Vec<usize>> = vec![Vec::new(); self.volumes.len()];
        for (n, r) in brins.iter().enumerate().filter(|x| x.1.gaz && x.1.m != 0.0) {
            let (la, lb) = (self.liens[r.lien].a, self.liens[r.lien].b);
            let (de, vers) = if r.m >= 0.0 { (la, lb) } else { (lb, la) };
            if let Bout::Volume(v) = de {
                if secs[v] {
                    partent[v].push(n);
                    if let Bout::Volume(w) = vers {
                        attend[w] += 1;
                    }
                }
            }
        }
        for r in &brins {
            let (la, lb) = (self.liens[r.lien].a, self.liens[r.lien].b);
            let (de, vers) = if r.m >= 0.0 { (la, lb) } else { (lb, la) };
            if let (true, Bout::Volume(v)) = (r.gaz, de) {
                if secs[v] {
                    let l = &mut self.liens[r.lien];
                    l.gaz = r.m;
                    if !l.mouillee {
                        l.vite = r.m / r.masse;
                    }
                    agite = agite.max(r.m.abs() * 10.0);
                    continue;
                }
            }
            let k = if let Bout::Volume(v) = de { part[v][r.gaz as usize] } else { 1.0 };
            let m = r.m.abs() * k * dt;
            let l = &mut self.liens[r.lien];
            if r.gaz { l.gaz = r.m * k } else { l.eau = r.m * k }
            if !l.mouillee {
                l.vite = r.m * k / r.masse;
                l.mouillee = !r.gaz;
            }
            agite = agite.max(r.m.abs() * if r.gaz { 10.0 } else { 1.0 });
            self.passer(r.lien, de, vers, m, r.gaz);
        }
        let mut file: Vec<usize> = (0..secs.len()).filter(|v| secs[*v] && attend[*v] == 0).collect();
        let mut faits = secs.iter().map(|s| !s).collect::<Vec<bool>>();
        let mut suivant = 0;
        loop {
            let v = match file.pop() {
                Some(v) => v,
                None => {
                    // Un courant qui tourne en rond se coupe n'importe ou.
                    while suivant < faits.len() && faits[suivant] {
                        suivant += 1;
                    }
                    if suivant == faits.len() {
                        break;
                    }
                    suivant
                }
            };
            if std::mem::replace(&mut faits[v], true) {
                continue;
            }
            let pression = self.inconnues.binary_search(&v).map_or(self.volumes[v].etat.p, |k| p[k]);
            self.bruler(v, pression, dt);
            let (part, h, t, place) = self.volumes[v].contenu(pression);
            // Il lui reste toujours un peu de gaz.
            let mut reste = (1.0 - 0.02 * self.volumes[v].place() / place).max(0.0);
            for n in &partent[v] {
                let r = &brins[*n];
                let l = &self.liens[r.lien];
                let (vers, vol) = if r.m >= 0.0 { (l.b, r.volume(0, pression).0) } else { (l.a, r.volume(1, pression).0) };
                let k = (r.m.abs() * vol * dt / place).min(reste);
                reste -= k;
                let g = part.0.map(|x| x * k);
                let vol = &mut self.volumes[v];
                vol.gaz.iter_mut().zip(&g).for_each(|(a, b)| *a -= b);
                vol.eau -= k * part.1;
                vol.u -= k * h;
                self.livrer(r.lien, vers, g, k * part.1, k * h, 0.0, true, t);
                if let Bout::Volume(w) = vers {
                    attend[w] = attend[w].saturating_sub(1);
                    if attend[w] == 0 && secs[w] {
                        file.push(w);
                    }
                }
            }
        }
        let feu = self.volumes.iter().any(|v| v.brule());
        if feu {
            self.etats();
        }
        agite = agite.max(self.glouglou(dt)).max(self.tourbillonner(dt));
        if feu {
            self.etats();
        }

        // Les coulisseaux : leur vitesse, le travail qu'ils prennent aux volumes, leur place.
        let mut bouge = false;
        for m in &mobiles {
            let pousse = |p: &[f64]| m.surfaces.iter().map(|(k, s)| s * p[*k]).sum::<f64>();
            let q = m.vitesse + dt / m.inertie * (m.force + pousse(&p));
            for (k, s) in &m.surfaces {
                self.volumes[self.inconnues[*k]].u -= p[*k] * s * q * dt;
            }
            let mut q_ = q;
            let mut frein = 0.0;
            for (n, g) in &m.membres {
                let c = &mut self.coulisseaux[*n];
                c.force = c.appuis.iter().filter_map(|(b, a)| if let Bout::Volume(v) = b { self.inconnues.binary_search(v).ok().map(|k| p[k] * (a.arriere - a.avant)) } else { None }).sum::<f64>();
                // Ce que les joints et le poids retiennent.
                frein += g.abs() * (0.01 * c.force.abs() + if c.axe == 1 { 0.0 } else { 0.1 * c.masse * G });
                if let Some(r) = m.rotor {
                    // La came frotte sous ce qu'elle porte.
                    let porte = (c.masse * (g * q - c.v) / dt - c.force - exterieure(c, &self.exterieurs) + if c.axe == 1 { c.masse * G } else { 0.0 }).abs();
                    frein += 0.05 * porte * 0.5 * rotors[r].rayon;
                }
            }
            let f = frein * dt / m.inertie;
            q_ -= q_.clamp(-f, f);
            if let Some(r) = m.rotor {
                rotors[r].vitesse = q_;
            }
            for (n, g) in &m.membres {
                let c = &mut self.coulisseaux[*n];
                c.v = g * q_;
                c.cale &= c.main.is_some();
                c.s += g * q * dt;
                bouge |= c.v.abs() > 1e-4;
            }
        }
        for c in &mut self.coulisseaux {
            if c.s < c.bornes.0 || c.s > c.bornes.1 {
                c.s = c.s.clamp(c.bornes.0, c.bornes.1);
                c.v = 0.0;
            }
            if c.main.is_some_and(|m| (m.clamp(c.bornes.0, c.bornes.1) - c.s).abs() < 1e-4 * cube()) {
                (c.main, c.v, c.cale) = (None, 0.0, true);
            }
        }
        self.pencher();
        let mut touches: BTreeSet<usize> = BTreeSet::new();
        for c in &mut self.coulisseaux {
            let x = c.s / cube() - c.k as f64;
            // Un peu d'hesitation : une case ne s'ouvre et ne se ferme pas dix fois au meme endroit.
            if x.abs() > 0.55 {
                let neuf = (c.s / cube()).round() as i32;
                for q in &c.cases {
                    for k in [c.k, neuf] {
                        touches.extend(self.place.get(&bloc(pousse(*q, c.axe, k)).0));
                    }
                }
                c.k = neuf;
            }
        }
        let leve = self.coulisseaux.iter().any(|c| c.v != 0.0);
        if !touches.is_empty() {
            self.etats();
            let l: Vec<usize> = touches.into_iter().collect();
            self.redecouper(&l);
        } else if leve {
            self.lever();
        }

        let chauffe = self.chauffer(pieces, dt) & self.fourneaux(pieces, dt);
        let deborde = self.deborder(dt);
        if std::mem::take(&mut self.reveil) {
            self.rebrancher();
        }
        self.etats();
        for (k, v) in self.volumes.iter_mut().enumerate() {
            // (Un tas qui brule rend sa chaleur apres coup : la pression du pas est celle d'une fois detendue.)
            v.regime = if secs.get(k) == Some(&true) || v.charge.is_some() && !v.ouverte { self.inconnues.binary_search(&k).map_or(0.0, |k| p.get(k).copied().unwrap_or(0.0)) } else { 0.0 };
        }
        self.traverser();
        self.crever(pieces, evenements);
        // Le pas suivant : un creux ne se vide pas de ses gaz d'un coup, un coulisseau ne saute pas un quart de case.
        // De l'eau ou un coulisseau veulent des pas courts ; un feu qui tire se contente de demi-secondes.
        let mut pas: f64 = if self.coulisseaux.iter().all(|c| c.pose()) && self.volumes.iter().all(|v| !v.vif || v.etat.liquide - v.rosee < 1e-6 * pave3()) { 0.5 } else { 0.02 };
        if presse > 0.0 {
            pas = pas.min(if des_gaz { 0.3 } else { 0.35 } / presse);
        }
        for c in &self.coulisseaux {
            pas = pas.min(0.25 * cube() / c.v.abs().max(1e-9));
        }
        self.pas = pas.min(1.5 * self.pas.max(1e-3)).max(1e-3);
        agite < 1e-3 * pave() * pave() && !bouge && chauffe && deborde
    }

    /// De combien chaque volume deborde ou manque sous ces pressions (m3, dans `b`), et ce que cela change avec elles (`a`). Rend
    /// la somme des carres, et la pire faute, en part du volume : celle d'une place, ou d'un debit qui ne suit pas encore ce qui le
    /// pousse.
    #[allow(clippy::too_many_arguments)]
    fn fautes(&self, p0: &[f64], p: &[f64], brins: &mut [Brin], mobiles: &[Mobile], dt: f64, exact: bool, a: &mut [f64], b: &mut [f64]) -> (f64, f64) {
        a.fill(0.0);
        let mut pire = 0.0f64;
        for (k, v) in self.inconnues.iter().enumerate() {
            let v = &self.volumes[*v];
            let (place, cede) = contenance(v, p0[k], p[k]);
            b[k] = place - v.place();
            a[self.motif.place(k, k)] += cede;
        }
        for r in brins {
            if exact { r.suivre(p) } else { r.couler(p) }
            for (moi, autre, cote, sens, g_moi, g_autre) in [(r.a, r.b, 0, 1.0, r.ga, r.gb), (r.b, r.a, 1, -1.0, -r.gb, -r.ga)] {
                let Some(k) = moi else { continue };
                let (vol, serre) = r.volume(cote, p[k]);
                a[self.motif.place(k, k)] -= sens * r.m * vol * serre / p[k] * dt;
                pire = if exact { 0.0 } else { pire.max((r.m - r.autour).abs() * vol * dt / self.volumes[self.inconnues[k]].geom) };
                b[k] -= sens * r.m * vol * dt;
                a[self.motif.place(k, k)] += g_moi * vol * dt;
                if let Some(j) = autre {
                    a[self.motif.place(k, j)] += g_autre * vol * dt;
                }
            }
        }
        for m in mobiles {
            let q = m.vitesse + dt / m.inertie * (m.force + m.surfaces.iter().map(|(k, s)| s * p[*k]).sum::<f64>());
            for (k, s) in &m.surfaces {
                b[*k] -= s * q * dt;
                for (j, t) in &m.surfaces {
                    a[self.motif.place(*k, *j)] += s * t * dt * dt / m.inertie;
                }
            }
        }
        self.inconnues.iter().zip(b).fold((0.0, pire), |f, (v, b)| {
            let x = (*b / self.volumes[*v].geom).abs();
            (f.0 + x * x, f64::max(f.1, x))
        })
    }

    /// Ce qui avance librement pendant ce pas, et ce que les cames ou les butees tiennent.
    /// Ce qui traverse chaque volume, le long de chaque axe (m3/s).
    fn flots(&self) -> Vec<V3> {
        let mut q = vec![[0.0; 3]; self.volumes.len()];
        if self.coulisseaux.is_empty() {
            return q;
        }
        for l in &self.liens {
            let Some(f) = l.face else { continue };
            for (b, f, sens) in [(l.a, f, 0.5), (l.b, f ^ 1, -0.5)] {
                if let Bout::Volume(v) = b {
                    let r = self.regard(b);
                    q[v][f / 2] += (l.eau / r.rho + l.gaz / r.gaz.max(1e-3)) * sens * if f % 2 == 0 { 1.0 } else { -1.0 };
                }
            }
        }
        q
    }

    /// Ce que le courant pousse d'un coulisseau qu'il contourne, et de combien cela change avec sa vitesse (N, N s/m).
    fn entrainer(&self, c: &Coulisseau, flots: &[V3]) -> (f64, f64) {
        let mut f = (0.0, 0.0);
        for (b, a) in &c.appuis {
            let Bout::Volume(v) = b else { continue };
            if a.avant <= 0.0 || a.arriere <= 0.0 {
                continue;
            }
            let v_ = &self.volumes[*v];
            // Le passage qui reste a cote de lui.
            let libre = c.avant.iter().filter_map(|q| {
                let q = pousse(*q, c.axe, c.k - 1);
                let j = q[c.axe] - v_.ou[c.axe] * N as i32;
                (0..N as i32).contains(&j).then(|| v_.tranches[c.axe][j as usize])
            }).min().unwrap_or(0) as f64 * cube() * cube();
            if libre <= 0.0 {
                continue;
            }
            let aire = a.avant.min(a.arriere);
            let k = 1.0 + aire / libre;
            let w = flots[*v][c.axe] / libre - c.v * k;
            let r = self.regard(*b);
            let rho = |y: f64| if y + c.monte() < v_.niveau && v_.etat.liquide > 1e-6 * pave3() { r.rho } else { r.gaz };
            let q = 0.25 * (rho(a.y_avant) + rho(a.y_arriere)) * aire * w.abs();
            f = (f.0 + q * w, f.1 + 2.0 * q * k);
        }
        f
    }

    fn saisir(&mut self, rotors: &mut [Rotor], flots: &[V3], dt: f64) -> Vec<Mobile> {
        let mut seuls = Vec::new();
        let mut tenus: BTreeMap<usize, Mobile> = BTreeMap::new();
        for n in 0..self.coulisseaux.len() {
            // La came a tourne : elle a pousse ce qu'elle touche.
            let c = &self.coulisseaux[n];
            let (mut bas, mut haut) = ((c.bornes.0, None), (c.bornes.1, None));
            for k in &c.cames {
                let angle = rotors[k.rotor].angle;
                let (b, h) = (Table::lit(&k.bas.valeur, angle), Table::lit(&k.haut.valeur, angle));
                if b > bas.0 {
                    bas = (b, Some((k.rotor, Table::lit(&k.bas.pente, angle))));
                }
                if h < haut.0 {
                    haut = (h, Some((k.rotor, Table::lit(&k.haut.pente, angle))));
                }
            }
            if bas.0 > haut.0 {
                // Coince entre une came et un mur : la came s'arrete.
                for (r, _) in [bas.1, haut.1].into_iter().flatten() {
                    rotors[r].vitesse = 0.0;
                }
                let c = &mut self.coulisseaux[n];
                c.v = 0.0;
                continue;
            }
            // Ce qui frole sa came la suit.
            let colle = |b: &(f64, Option<(usize, f64)>)| b.1.is_some() && (c.s - b.0).abs() < 2e-3 * pave();
            let s = if colle(&bas) { bas.0 } else if colle(&haut) { haut.0 } else { c.s.clamp(bas.0, haut.0) };
            let recule = s - c.s;
            if recule != 0.0 {
                let l: Vec<(usize, f64)> = c.appuis.iter().filter_map(|(b, a)| if let Bout::Volume(v) = b { Some((*v, a.arriere - a.avant)) } else { None }).collect();
                for (v, aire) in l {
                    let v = &mut self.volumes[v];
                    if !v.ouverte {
                        v.delta += aire * recule;
                        v.u -= v.etat.p * aire * recule;
                    }
                }
                self.coulisseaux[n].s = s;
            }
            let c = &self.coulisseaux[n];
            let mut surfaces = Vec::new();
            let mut force = exterieure(c, &self.exterieurs) - if c.axe == 1 { c.masse * G } else { 0.0 };
            let mut deja = 0.0;
            for (b, a) in &c.appuis {
                let Bout::Volume(v) = b else { continue };
                let vol = &self.volumes[*v];
                let poids = |y: f64| (vol.niveau - y - c.monte()).max(0.0) * G / vol.etat.vl;
                force += a.arriere * poids(a.y_arriere) - a.avant * poids(a.y_avant);
                match self.inconnues.binary_search(v) {
                    Ok(k) => {
                        surfaces.push((k, a.arriere - a.avant));
                        deja += vol.pression() * (a.arriere - a.avant);
                    }
                    Err(_) => force += vol.pression() * (a.arriere - a.avant),
                }
            }
            // Pose a plat, il ne bouge que si quelque chose de plus fort que son frottement le pousse.
            let loquet = if c.cale { LOQUET * c.appuis.iter().map(|x| x.1.avant.max(x.1.arriere)).sum::<f64>() } else { 0.0 };
            if c.main.is_none() && c.pose() && (c.plaque || (force + deja).abs() < 0.3 * c.masse * G + loquet) {
                continue;
            }
            if let Some(cible) = c.main {
                // Une main le tient : elle le mene ou elle veut, quoi que le gaz en dise.
                let vitesse = ((cible.clamp(c.bornes.0, c.bornes.1) - s) / dt).clamp(-MAIN, MAIN);
                seuls.push(Mobile { inertie: 1e9, amorti: 0.0, vitesse, force: 0.0, surfaces, membres: vec![(n, 1.0)], rotor: None });
                continue;
            }
            let (traine, amorti) = self.entrainer(c, flots);
            force += traine;
            let libre = c.v + dt / c.masse * (force + deja);
            let contact = |borne: &(f64, Option<(usize, f64)>), signe: f64| (s - borne.0).abs() < 1e-6 * pave() && {
                let mur = borne.1.map_or(0.0, |(r, g)| rotors[r].vitesse * g);
                signe * (mur - libre) >= 0.0
            };
            let tenu = if contact(&bas, 1.0) { Some(bas.1) } else if contact(&haut, -1.0) { Some(haut.1) } else { None };
            match tenu {
                None => seuls.push(Mobile { inertie: c.masse, amorti, vitesse: c.v, force, surfaces, membres: vec![(n, 1.0)], rotor: None }),
                Some(None) => self.coulisseaux[n].v = 0.0,
                Some(Some((r, g))) => {
                    let m = tenus.entry(r).or_insert_with(|| Mobile { inertie: if rotors[r].bloque.is_some() { 1e12 } else { rotors[r].inertie }, vitesse: rotors[r].vitesse, amorti: 0.0, force: 0.0, surfaces: Vec::new(), membres: Vec::new(), rotor: Some(r) });
                    // Un choc mou : la quantite de mouvement se partage.
                    let i = m.inertie + g * g * c.masse;
                    m.vitesse = (m.vitesse * m.inertie + g * c.masse * c.v) / i;
                    m.inertie = i;
                    m.force += g * force;
                    m.amorti += g * g * amorti;
                    m.membres.push((n, g));
                    for (k, a) in surfaces {
                        match m.surfaces.iter_mut().find(|x| x.0 == k) {
                            Some(x) => x.1 += g * a,
                            None => m.surfaces.push((k, g * a)),
                        }
                    }
                }
            }
        }
        seuls.extend(tenus.into_values());
        for m in &mut seuls {
            m.inertie += dt * m.amorti;
        }
        seuls
    }

    /// La levee des clapets change sans qu'une case se decouvre : seules les fuites se relisent.
    fn lever(&mut self) {
        let leves = self.liens.iter().any(|l| l.cle.1 >= 11);
        let concerne = self.coulisseaux.iter().any(|c| {
            let part = c.s / cube() - c.k as f64;
            part.abs() > 1e-3
        });
        if !concerne && !leves {
            return;
        }
        let mut liens: Vec<Lien> = Vec::new();
        for c in &self.coulisseaux {
            self.appuyer(c, &mut liens);
        }
        liens.retain(|l| l.cle.1 >= 11 && matches!(l.a, Bout::Volume(v) if self.volumes[v].vif));
        let avant = self.liens.iter().filter(|l| l.cle.1 >= 11).count();
        let memes = avant == liens.len() && self.liens.iter().filter(|l| l.cle.1 >= 11).zip(&liens).all(|(a, b)| a.cle == b.cle && a.a == b.a && a.b == b.b);
        for l in &mut liens {
            if let Some(v) = self.liens.iter().find(|v| v.cle == l.cle) {
                l.continuer(v);
            }
        }
        if memes {
            let mut neufs = liens.into_iter();
            self.liens.iter_mut().filter(|l| l.cle.1 >= 11).for_each(|l| *l = neufs.next().unwrap());
        } else {
            self.rebrancher();
        }
    }

    /// Fait passer `m` kilos d'eau ou de gaz, avec leur energie.
    fn passer(&mut self, lien: usize, de: Bout, vers: Bout, m: f64, gaz: bool) {
        if m <= 0.0 {
            return;
        }
        let (secs, eau, u, haut) = match de {
            Bout::Volume(v) => {
                let v = &mut self.volumes[v];
                let e = &v.etat;
                if gaz {
                    if v.ouverte {
                        let x = &self.exterieurs[v.exterieur].1;
                        let (g, u) = du_dehors(x, m);
                        self.bilan.souffle(&g, 1.0);
                        self.bilan.energie += u;
                        (g, 0.0, u, 0.0)
                    } else {
                        let air = v.melange();
                        let total = air.kg + e.vapeur;
                        let k = (m / total.max(1e-30)).min(1.0);
                        let w = eau::eau(e.t);
                        let h = air.u(e.t) + air.nr * e.t + e.vapeur * (w.uv(e.t, e.vapeur / e.gaz.max(1e-9)) + R_VAPEUR * e.t);
                        let x = (v.gaz.map(|g| g * k), e.vapeur * k, h * k, 0.0);
                        v.gaz = v.gaz.map(|g| g * (1.0 - k));
                        v.eau -= x.1;
                        v.u -= x.2;
                        x
                    }
                } else {
                    let m = m.min(v.eau);
                    let ul = m * eau::eau(e.t).ul;
                    let pousse = m * e.p * e.vl;
                    v.eau -= m;
                    v.u -= ul;
                    // D'une cuve ouverte, c'est l'air du dehors qui pousse.
                    if v.ouverte { self.bilan.energie += pousse } else { v.u -= pousse }
                    ([0.0; NG], m, ul + pousse, v.niveau)
                }
            }
            Bout::Dehors(e) => {
                let x = &self.exterieurs[e].1;
                let t = x.temperature;
                let r = if gaz { let (g, u) = du_dehors(x, m); (g, 0.0, u, 0.0) } else { ([0.0; NG], m, m * (eau::eau(t).ul + x.pression / x.densite), pave() * (self.exterieurs[e].0[1] as f64 + 0.5)) };
                self.bilan.souffle(&r.0, 1.0);
                if r.1 > 0.0 {
                    // Ce qu'on prend a la riviere lui manque.
                    self.sorties.entry(self.exterieurs[e].0).or_default().eau -= r.1;
                }
                self.bilan.eau += r.1;
                self.bilan.energie += r.2;
                r
            }
        };
        let t = self.chaud(de);
        self.livrer(lien, vers, secs, eau, u, haut, gaz, t);
    }

    /// Ces gaz ou cette eau, avec leur energie, arrivent de l'autre cote de l'ouverture.
    #[allow(clippy::too_many_arguments)]
    fn livrer(&mut self, lien: usize, vers: Bout, secs: Gaz, eau: f64, u: f64, haut: f64, gaz: bool, t: f64) {
        match vers {
            Bout::Volume(v) => {
                let v = &mut self.volumes[v];
                if v.ouverte && gaz && v.charge.is_some() {
                    // On souffle sous un tas : il s'en servira.
                    v.souffle.0.iter_mut().zip(&secs).for_each(|(x, y)| *x += y);
                    (v.souffle.1, v.souffle.2) = (v.souffle.1 + eau, v.souffle.2 + u);
                    return;
                }
                if v.ouverte && gaz {
                    // Il fait des bulles, et s'en va ; la vapeur se condense dans l'eau froide.
                    let froid = v.eau > 1e-6 * pave3() && v.etat.t < eau::ebullition(v.etat.p) - 1.0;
                    if froid && eau > 0.0 {
                        let part = eau * eau::eau(v.etat.t).uv(v.etat.t, 0.1);
                        v.eau += eau;
                        v.u += part;
                        let ou = v.ou;
                        self.perdre(ou, &secs, 0.0, u - part, true);
                    } else {
                        let ou = v.ou;
                        self.perdre(ou, &secs, eau, u, true);
                    }
                    return;
                }
                // Ce que l'eau perd de hauteur la chauffe un peu ; ce qu'elle en gagne lui coute.
                let chute = if gaz || haut == 0.0 { 0.0 } else { eau * G * (haut - v.niveau) };
                let rend = if v.ouverte { eau * v.etat.p * v.etat.vl } else { 0.0 };
                v.verser(&secs, eau, u + chute - rend, 1.0);
                self.bilan.energie += chute - rend;
            }
            Bout::Dehors(e) => {
                let ou = self.liens[lien].sort;
                match self.liens[lien].recoit.filter(|_| !gaz && self.exterieurs[e].1.densite < 100.0) {
                    Some(v) => {
                        self.volumes[v].eau += eau;
                        self.volumes[v].u += u;
                    }
                    None => {
                        if gaz {
                            self.fumer(ou, &secs, t);
                        }
                        self.perdre(ou, &secs, eau, u, gaz)
                    }
                }
            }
        }
    }

    /// De l'eau au-dessus d'une large ouverture qui donne sur du gaz : elle tombe par paquets, et le gaz remonte en bulles.
    fn glouglou(&mut self, dt: f64) -> f64 {
        let mut fort = 0.0f64;
        for n in 0..self.liens.len() {
            let l = &self.liens[n];
            if l.dessus == 0 || !l.gros {
                continue;
            }
            let (haut, bas) = if l.dessus > 0 { (l.a, l.b) } else { (l.b, l.a) };
            let y = l.couches[0].0;
            let (rh, rb) = (self.regard(haut), self.regard(bas));
            if !rh.en(y + 1e-6 * pave()).1 || rb.en(y - 1e-6 * pave()).1 {
                continue;
            }
            // Wallis : ce que deux courants contraires laissent passer.
            let q = 0.25 * l.aire * (G * l.aire.sqrt()).sqrt() * dt;
            let place = match bas {
                Bout::Volume(v) if !self.volumes[v].ouverte => self.volumes[v].etat.gaz,
                _ => f64::INFINITY,
            };
            let a_lui = if let Bout::Volume(v) = haut { self.volumes[v].etat.liquide / rh.rho } else { f64::INFINITY };
            let q = q.min(0.5 * place).min(0.5 * a_lui);
            if q <= 0.0 {
                continue;
            }
            fort = fort.max(q * rh.rho / dt);
            self.passer(n, haut, bas, q * rh.rho, false);
            if rb.gaz > 0.0 {
                self.passer(n, bas, haut, q * rb.gaz, true);
            }
        }
        fort
    }

    /// La chaleur entre l'eau, la vapeur et les parois.
    fn chauffer(&mut self, pieces: &mut [Posee], dt: f64) -> bool {
        let mut calme = true;
        for v in self.volumes.iter_mut().filter(|v| v.vif) {
            if v.air() + v.eau < 1e-9 * pave3() {
                continue;
            }
            let e = v.etat;
            let bout = eau::ebullition(e.p);
            let capacite = if v.ouverte { v.eau * 4186.0 } else { { let air = v.melange(); (eau::energie_a(&air, v.eau, v.place(), e.t + 0.1) - eau::energie_a(&air, v.eau, v.place(), e.t)) / 0.1 } }.max(1e-3);
            let y0 = pave() * v.ou[1] as f64;
            for ((k, m), aires) in &v.murs {
                let p = &mut pieces[*k];
                if p.casse[*m] {
                    continue;
                }
                let mut mouille = 0.0;
                let mut sec = 0.0;
                for (j, a) in aires.iter().enumerate().filter(|x| *x.1 > 0.0) {
                    let w = ((v.niveau - y0) / cube() - j as f64).clamp(0.0, 1.0);
                    mouille += *a as f64 * w;
                    sec += *a as f64 * (1.0 - w);
                }
                let tm = p.temperature[*m];
                let ecart = tm - e.t;
                if e.liquide < 1e-6 * pave3() {
                    (mouille, sec) = (0.0, mouille + sec);
                }
                // L'eau tiede circule d'elle-meme ; au-dela de l'ebullition, les bulles l'arrachent (jusqu'au flux critique).
                let bulles = if tm > bout { (60.0 * (tm - bout).powi(2)).min(1.1e6 / (tm - bout)) } else { 0.0 };
                // La vapeur se condense sur ce qui est plus froid qu'elle ; un gaz sec echange peu.
                let part = e.pv / e.p.max(1.0);
                let rosee = if !v.ouverte && ecart < 0.0 && e.vapeur > 0.0 && tm < eau::ebullition(e.pv) { 5000.0 * part.clamp(0.0, 1.0).powi(2) } else { 0.0 };
                // Des gaz de combustion rayonnent : la vapeur et le gaz carbonique brillent dans l'infrarouge.
                let braise = if e.t.max(tm) > 700.0 { 0.15 * SIGMA * (e.t * e.t + tm * tm) * (e.t + tm) } else { 0.0 };
                let mut h = mouille * (600.0 + bulles) + if v.ouverte { 0.0 } else { sec * (8.0 + rosee + braise) };
                if h <= 0.0 || ecart.abs() < 1e-3 {
                    continue;
                }
                h /= 1.0 + h / (mouille + sec).max(1e-9) * epaisseur(p, *m);
                let cm = p.analyse.morceaux[*m].capacite * p.reste[*m].max(0.01);
                let c = capacite * cm / (capacite + cm);
                let q = c * ecart * (1.0 - (-h * dt / c).exp());
                p.temperature[*m] -= q / cm;
                v.u += q;
                calme &= (q / capacite).abs() < 0.02 * dt;
            }
        }
        calme
    }

    /// Les cuves ouvertes : ce qui deborde, ce qui bout, ce qui s'evapore.
    fn deborder(&mut self, dt: f64) -> bool {
        let mut calme = true;
        for n in 0..self.volumes.len() {
            let v = &self.volumes[n];
            if !v.ouverte || !v.vif || v.eau < 1e-7 * pave3() {
                continue;
            }
            let x = self.exterieurs[v.exterieur].1;
            let (te, pe, geom) = (v.etat.t, v.etat.p, v.geom);
            let e = eau::eau(te);
            let (ou, site) = (v.ou, v.site);
            let surface = v.couches[(((v.niveau - pave() * ou[1] as f64) / cube() - 1e-6).max(0.0) as usize).min(N - 1)] as f64 * cube() * cube();
            let trop = (v.eau / e.rl - geom) * e.rl;
            let (mut u, mut reste) = (v.u, v.eau);
            if trop > 0.0 {
                let part = trop / reste * u;
                (reste, u) = (reste - trop, u - part);
                calme &= trop < 1e-3 * pave3() * dt;
                // Ce qui deborde tombe plus bas, dans une autre cuve s'il y en a une.
                let bas = self.sites[site].vol.iter().position(|c| *c == DEHORS).map(|i| case_du_monde(ou, i)).and_then(|c| self.tombe(c)).filter(|w| *w != n);
                match bas {
                    Some(w) => {
                        self.volumes[w].eau += trop;
                        self.volumes[w].u += part;
                    }
                    None => self.perdre(ou, &[0.0; NG], trop, part, false),
                }
            }
            // A l'air : elle s'evapore selon la vapeur qui manque a l'air (humide a soixante pour cent), et y perd sa chaleur.
            let ta = x.temperature;
            let vent = norme(x.vitesse);
            let h = 8.0 + 3.0 * vent;
            let vapeur = (h / 1200.0 * (e.rv - 0.6 * eau::eau(ta).rv) * surface * dt).clamp(0.0, 0.2 * reste);
            let air = h * surface * (ta - te) * dt + 0.95 * SIGMA * surface * (ta.powi(4) - te.powi(4)) * dt;
            let part = vapeur * (e.ul + e.latente(te));
            let bout = eau::eau(eau::ebullition(pe));
            (reste, u) = (reste - vapeur, u - part + air);
            // Au-dela du point d'ebullition, tout ce qui chauffe devient vapeur.
            let exces = u - reste * bout.ul;
            let bouillie = if exces > 0.0 { (exces / bout.latente(eau::ebullition(pe))).min(0.5 * reste) } else { 0.0 };
            let emporte = bouillie * (bout.ul + bout.latente(eau::ebullition(pe)));
            (reste, u) = (reste - bouillie, u - emporte);
            let v = &mut self.volumes[n];
            calme &= ((air - part).abs() / (4186.0 * v.eau)) < 0.02 * dt && bouillie == 0.0;
            (v.eau, v.u) = (reste, u);
            self.bilan.energie += air;
            self.perdre(ou, &[0.0; NG], vapeur + bouillie, part + emporte, true);
        }
        calme
    }

    /// Ce qui traverse les pieces qui tournent : la vitesse, pour leurs pales.
    fn traverser(&mut self) {
        self.courants.clear();
        for l in &self.liens {
            let Some(f) = l.face else { continue };
            for (b, f, sens) in [(l.a, f, 1.0), (l.b, f ^ 1, -1.0)] {
                let Bout::Volume(v) = b else { continue };
                let v = &self.volumes[v];
                let site = &self.sites[v.site];
                let (true, Some(k)) = (site.tourne, site.piece) else { continue };
                let plein = v.etat.liquide * v.etat.vl > 0.5 * v.place();
                let rho = if plein { 1.0 / v.etat.vl } else { ((v.air() + v.etat.vapeur) / v.etat.gaz.max(1e-6 * pave3())).max(0.01) };
                // Ce qui sort par la face + va vers +.
                let q = if plein { l.eau } else { l.gaz } * sens * if f % 2 == 0 { 1.0 } else { -1.0 };
                let e = self.courants.entry(k).or_insert(([0.0; 3], rho));
                e.0[f / 2] += 0.5 * q / (rho * v.section(f / 2));
            }
        }
    }

    /// Ce que la pression chasse dehors pousse la machine de l'autre cote : chaque ouverture, et sa force.
    pub(crate) fn jaillir(&self, jets: &mut Vec<Jet>) {
        for l in &self.liens {
            let (Bout::Volume(v), Bout::Dehors(e)) = (l.a, l.b) else { continue };
            if l.eau + l.gaz <= 1e-9 * pave3() || l.vers == [0.0; 3] {
                continue;
            }
            let (v, dehors) = (&self.volumes[v], &self.exterieurs[e].1);
            let (p, pa) = (v.etat.p, dehors.pression);
            let (mut force, mut vite) = (0.0, 0.0f64);
            if l.eau > 0.0 && p > pa {
                // Torricelli : le jet va plus vite que ce qui remplit tout le trou.
                let u = (2.0 * (p - pa) / 1000.0).sqrt();
                force += l.eau * u;
                vite = u;
            }
            if l.gaz > 0.0 && p > pa {
                const GAMMA: f64 = 1.35;
                let rt = p * v.etat.gaz.max(1e-9 * pave3()) / (v.air() + v.etat.vapeur).max(1e-9 * pave3());
                // Un trou sans evasement : le gaz en sort au plus a la vitesse du son, et pousse encore de sa pression.
                let seuil = (2.0 / (GAMMA + 1.0)).powf(GAMMA / (GAMMA - 1.0));
                let sortie = (pa / p).max(seuil);
                let u = (2.0 * GAMMA / (GAMMA - 1.0) * rt * (1.0 - sortie.powf((GAMMA - 1.0) / GAMMA))).sqrt();
                force += l.gaz * u + (p * sortie - pa).max(0.0) * l.aire;
                vite = vite.max(u);
            }
            if force > 0.0 {
                jets.push(Jet { ou: l.milieu, bloc: self.sites[v.site].ou, vers: l.vers, force, debit: l.eau + l.gaz, vitesse: vite, chaud: v.etat.t, large: (4.0 * l.aire / std::f64::consts::PI).sqrt() });
            }
        }
    }
    /// Ce que pesent les creux, dans un air de cette densite (kg/m3) : ou, et combien de kilos. L'air d'une bouteille ne compte que
    /// pour ce qu'il a de plus que celui dont elle tient la place.
    pub fn masses(&self, dehors: f64) -> Vec<(P3, V3, f64)> {
        self.volumes.iter().filter_map(|v| {
            let charge = v.charge.as_ref().map_or(0.0, |c| c.masse());
            let kg = v.eau + charge + if v.ouverte { 0.0 } else { v.air() - v.place() * dehors };
            let bas = pave() * v.ou[1] as f64;
            let y = if v.eau > v.air() { bas + 0.5 * (v.niveau - bas).clamp(0.0, 1.0) } else { bas + 0.5 };
            (kg.abs() > 1e-3 * pave3()).then_some((v.ou, [pave() * (v.ou[0] as f64 + 0.5), y, pave() * (v.ou[2] as f64 + 0.5)], kg))
        }).collect()
    }

    /// Ce que la pression dechire.
    fn crever(&self, pieces: &[Posee], evenements: &mut Vec<Evenement>) {
        for site in &self.sites {
            let Some(p) = site.piece.map(|k| &pieces[k]) else { continue };
            let lot = &self.volumes[site.base..site.base + site.esquisses.len()];
            let trop = |v: &Volume| if v.vif && !v.ouverte { v.pression() - self.exterieurs[v.exterieur].1.pression } else { 0.0 };
            if lot.iter().all(|v| trop(v).abs() < 5e4) {
                continue;
            }
            // Un metal s'amollit bien avant de fondre : l'acier perd la moitie de sa force vers 530 degres.
            let mou = p.analyse.morceaux.iter().zip(&p.temperature).filter(|x| x.0.corps.m().nature == crate::matieres::Nature::Metal && x.0.corps.forme != Forme::Coulisse)
                .map(|(m, t)| (1.0 - (t / m.corps.m().fusion - 0.35) / 0.26).clamp(0.02, 1.0)).fold(1.0, f64::min);
            for k in 0..3 {
                for j in 0..N {
                    let pousse: f64 = lot.iter().map(|v| trop(v).max(0.0) * v.tranches[k][j] as f64 * cube() * cube() * plat(v, site.tenue[k][j].1, v.tranches[k][j])).sum();
                    if pousse > mou * site.tenue[k][j].0 && site.tenue[k][j].1 > 0 {
                        let p = lot.iter().map(|v| v.pression()).fold(0.0, f64::max);
                        // Ce que la detente libere : les gaz, et l'eau qui bout d'un coup.
                        let energie = lot.iter().map(|v| trop(v).max(0.0) * v.etat.gaz * 2.5 + 0.08 * 4200.0 * (v.etat.t - 373.15).max(0.0) * v.etat.liquide).sum();
                        evenements.push(Evenement::Creve { ou: site.ou, pression: p, energie });
                        return;
                    }
                }
            }
        }
    }

    /// Le milieu a change dehors.
    pub(crate) fn dehors(&mut self, dehors: &dyn Dehors) {
        for (p, m) in &mut self.exterieurs {
            *m = dehors.bain(*p);
        }
    }
    /// Verse de l'eau (kg, K) par une ouverture de ce bloc ; rend ce qui n'entre pas. Un creux ferme n'en recoit pas.
    pub fn verser(&mut self, ou: P3, kg: f64, t: f64) -> f64 {
        let Some(v) = self.ouvert(ou) else { return kg };
        let v = &mut self.volumes[v];
        let e = eau::eau(t);
        let libre = if v.ouverte { v.geom - v.eau / e.rl } else { v.etat.gaz.max(if v.vif { 0.0 } else { v.geom }) * 0.98 };
        let m = kg.min(libre.max(0.0) * e.rl);
        v.eau += m;
        v.u += m * e.ul;
        if let Some(c) = v.charge.as_deref_mut() {
            // L'eau qu'on jette sur des braises prend leur chaleur : il en faut assez.
            c.braise = (c.braise - m * 2.6e6 / (c.capacite() * 700.0).max(pave3())).max(0.0);
        }
        // L'air que l'eau chasse sort par ou elle entre.
        if !v.ouverte && libre > 0.0 {
            let k = m / e.rl / libre.max(1e-9 * pave3());
            let da = v.gaz.map(|g| g * k);
            let du = Melange::de(&da).u(v.etat.t);
            v.gaz = v.gaz.map(|g| g * (1.0 - k));
            v.u -= du;
            self.bilan.souffle(&da, -1.0);
            self.bilan.energie -= du;
        }
        self.bilan.eau += m;
        self.bilan.energie += m * e.ul;
        let vif = v.vif;
        if !vif {
            self.rebrancher();
        }
        self.etats();
        kg - m
    }
    /// Les aires de chaque morceau que touche un volume vivant : l'air du dehors n'y est plus.
    pub(crate) fn occupees(&self) -> BTreeMap<(usize, usize), f64> {
        let mut m = BTreeMap::new();
        for v in self.volumes.iter().filter(|v| v.vif) {
            for (k, a) in &v.murs {
                *m.entry(*k).or_default() += a.iter().map(|x| *x as f64).sum::<f64>();
            }
        }
        m
    }
}

fn site_lot(s: &Site) -> std::ops::Range<usize> {
    s.base..s.base + s.esquisses.len()
}

impl Volume {
    fn verser(&mut self, gaz: &Gaz, eau: f64, u: f64, k: f64) {
        self.gaz.iter_mut().zip(gaz).for_each(|(x, y)| *x += y * k);
        self.eau += eau * k;
        self.u += u * k;
    }
}

/// `m` kilos de l'air du dehors, et leur enthalpie (J).
fn du_dehors(x: &Milieu, m: f64) -> (Gaz, f64) {
    let g = substances::air(m);
    let a = Melange::de(&g);
    (g, a.u(x.temperature) + a.nr * x.temperature)
}

impl Regard {
    /// L'air du dehors n'a pas de surface d'eau.
    fn sec(mut self) -> Regard {
        if !self.noye {
            self.niveau = f64::NEG_INFINITY;
        }
        self
    }
}

impl Brin {
    /// Le volume d'un kilo, une fois du cote `a` (0) ou `b` (1) ou il fait `p` ; et comment il cede a la pression. Ce qui en part s'y
    /// est detendu ; ce qui y entre garde sa chaleur : un kilo de fumee prend quatre fois la place d'un kilo d'air frais.
    fn volume(&self, cote: usize, p: f64) -> (f64, f64) {
        let (moi, autre, p0) = if cote == 0 { (self.va, self.vb, self.pa) } else { (self.vb, self.va, self.pb) };
        if !self.gaz {
            (moi, 0.0)
        } else if (self.m >= 0.0) == (cote == 0) {
            // (Sa pente ferait diverger la recherche ; sans elle, on y va seulement un peu moins vite.)
            (moi / p0 * (p0 / p).powf(1.0 / 1.4), 0.0)
        } else {
            (autre / p, 1.0)
        }
    }
    /// Le debit exact sous ces pressions, et ses pentes : inertie (m - avant) + lin m + carre |m| m = d.
    fn suivre(&mut self, p: &[f64]) {
        let (pa, pb) = (self.a.map_or(self.pa, |k| p[k]), self.b.map_or(self.pb, |k| p[k]));
        let d = pa - pb + self.h;
        let (b, c) = (self.inertie + self.lin, d + self.inertie * self.avant);
        self.autour = c.signum() * 2.0 * c.abs() / (b + (b * b + 4.0 * self.carre * c.abs()).sqrt());
        self.couler(p);
        if self.gaz && self.m != 0.0 {
            let source = if self.m > 0.0 { 0 } else { 1 };
            let max = self.son[source] * [pa, pb][source];
            if self.m.abs() > max {
                self.m = self.m.signum() * max;
                (self.ga, self.gb) = if source == 0 { (self.son[0], 0.0) } else { (0.0, -self.son[1]) };
            }
        }
    }
    /// Le debit sous ces pressions, et ses pentes : inertie (m - avant) + lin m + carre |m| m = d, d'apres la droite qui touche cette
    /// courbe au debit `autour`.
    fn couler(&mut self, p: &[f64]) {
        let (pa, pb) = (self.a.map_or(self.pa, |k| p[k]), self.b.map_or(self.pb, |k| p[k]));
        let d = pa - pb + self.h + self.inertie * self.avant;
        let g = 1.0 / (self.inertie + self.lin + 2.0 * self.carre * self.autour.abs());
        let m = g * (d + self.carre * self.autour.abs() * self.autour);
        (self.m, self.ga, self.gb) = (m, g, -g);
        let source = if m >= 0.0 { 0 } else { 1 };
        if !self.retour[source] {
            // De ce cote, il n'y a pas de ce fluide a cette hauteur.
            (self.m, self.ga, self.gb) = (0.0, 0.0, 0.0);
            return;
        }
    }
    /// Un gaz ne passe pas plus vite que le son : s'il le depasse, l'ouverture le freine davantage. Vrai si elle a change.
    fn etrangler(&mut self, p: &[f64]) -> bool {
        if !self.gaz || self.m == 0.0 {
            return false;
        }
        let max = if self.m > 0.0 { self.son[0] * self.a.map_or(self.pa, |k| p[k]) } else { self.son[1] * self.b.map_or(self.pb, |k| p[k]) };
        let neuf = (self.carre * (self.m / max.max(1e-12)).powi(2)).max(self.libre);
        let change = (neuf / self.carre - 1.0).abs() > 0.01;
        if change {
            self.carre = neuf;
        }
        change
    }
}

/// La place que prendrait le contenu d'un volume a la pression `p` (il est a `p0`), et ce qu'il cede par pascal.
fn contenance(v: &Volume, p0: f64, p: f64) -> (f64, f64) {
    let e = &v.etat;
    let eau = e.liquide * e.vl;
    let g = e.gaz.max(0.0);
    if e.liquide - v.rosee <= 1e-9 * pave3() {
        // Rien que des gaz : serres d'un coup, ils chauffent (Laplace).
        let w = g * (p0 / p).powf(1.0 / 1.4);
        return (eau + w, w / (1.4 * p) + 1e-16 * pave3());
    }
    // L'eau cede un peu. L'air suit Boyle ; la vapeur garde sa pression tant que l'eau en rend : `c` metres cubes par pascal, ce
    // que sa chaleur permet. Soit W la place des gaz : p = n / W + pv - (W - g) / c.
    let mou = eau / RAIDEUR;
    let w = eau::eau(e.t);
    let pente = (eau::eau(e.t + 1.0).p - w.p).max(1.0);
    let c = e.liquide * 4200.0 / (w.latente(e.t) * w.rv * pente) + g / p0;
    let n = (p0 - e.pv).max(0.0) * g;
    let b = g + c * (e.pv - p);
    let r = (b * b + 4.0 * c * n).sqrt().max(1e-30);
    let place = if b > 0.0 { 0.5 * (b + r) } else { 2.0 * c * n / (r - b) };
    (eau - mou * (p - ATM) + place, mou + c * place / r)
}

/// Les trous d'au plus quatre cases de cette face, le bord du haut excepte.
fn petits_trous(f: usize, cases: &BTreeSet<usize>) -> Vec<(usize, usize)> {
    let mut reste = cases.clone();
    let mut l = Vec::new();
    while let Some(i) = reste.pop_first() {
        let (mut lot, mut pile) = (vec![i], vec![i]);
        while let Some(i) = pile.pop() {
            for j in (0..6).filter(|d| d / 2 != f / 2).filter_map(|d| voisine(i, d)) {
                if reste.remove(&j) {
                    lot.push(j);
                    pile.push(j);
                }
            }
        }
        if lot.len() <= 4 && lot.iter().all(|i| f / 2 == 1 || place(*i)[1] + 1 < N) {
            l.extend(lot.into_iter().map(|i| (f, i)));
        }
    }
    l
}

/// La poussee du dehors sur les bouts d'un coulisseau (N).
fn exterieure(c: &Coulisseau, exterieurs: &[(P3, Milieu)]) -> f64 {
    c.appuis.iter().map(|(b, a)| {
        let Bout::Dehors(e) = b else { return 0.0 };
        let (ou, m) = &exterieurs[*e];
        let p = |y: f64| m.pression + if m.densite > 100.0 { m.densite * G * (pave() * (ou[1] as f64 + 0.5) - y - c.monte()) } else { 0.0 };
        a.arriere * p(a.y_arriere) - a.avant * p(a.y_avant)
    }).sum()
}

/// Une paroi plate plie bien avant qu'une ronde ne s'etire : combien de fois plus, d'apres la forme du creux et son epaisseur.
fn plat(v: &Volume, matiere: u16, creux: u16) -> f64 {
    let boite = v.etendue.iter().map(|x| *x as f64).product::<f64>();
    // Un creux carre remplit sa boite ; un rond, 79 % ; une boule, 52 %.
    let carre = ((v.cases as f64 / boite.max(1.0) - 0.80) / 0.2).clamp(0.0, 1.0);
    let large = (creux as f64).sqrt();
    let epais = (matiere as f64 / (4.0 * large + 1.0)).max(0.05);
    1.0 + carre * 0.62 * large / epais
}

fn touche(murs: &mut Vec<((usize, usize), [f32; N])>, qui: (usize, usize), y: usize, aire: f32) {
    match murs.iter_mut().find(|m| m.0 == qui) {
        Some(m) => m.1[y] += aire,
        None => {
            let mut a = [0.0; N];
            a[y] = aire;
            murs.push((qui, a));
        }
    }
}

impl Site {
    fn nouveau(ou: P3, piece: Option<usize>, vue: &Vue, rotor_de: &[Option<usize>], exterieur: usize) -> Site {
        let mut s = Site {
            ou, piece, cle: (0, 0), tourne: false, fixe: vec![0; CASES], bouche: vec![false; CASES], fils: Vec::new(), tailles: HashMap::new(), perces: Vec::new(), cotes: [Cote::Mur; 6], exterieur, vol: vec![0; CASES], esquisses: Vec::new(), base: 0,
            tenue: [[(0.0, 0); N]; 3],
        };
        let Some(k) = piece else { return s };
        let (p, an) = (vue.pieces[k], &vue.pieces[k].analyse);
        s.cle = (an.cle, p.tour);
        s.tourne = rotor_de[k].is_some();
        for i in 0..CASES {
            let local = vers_piece(&vue.inverses[k], place(i));
            let Some(m) = an.cases[local].checked_sub(1).map(|m| m as usize) else {
                // Le vide tient a son verre : ni l'eau ni l'air n'y entrent.
                if an.pompe(local) {
                    s.fixe[i] = u16::MAX;
                }
                continue;
            };
            let c = &an.morceaux[m].corps;
            if p.casse[m] {
                continue;
            }
            let taille = an.taille(local);
            if crate::taille::aeree(taille.0) && !s.tourne {
                // Une dalle, une pente, un tube : l'air passe a cote d'elle, et se chauffe a sa peau.
                s.tailles.insert(i, crate::taille::tournee(taille, p.tour));
                s.fils.push((i as u16, m as u16, ((crate::taille::aire(taille.0) + 0.5) * cube() * cube()) as f32));
                continue;
            }
            match c.forme {
                Forme::Coulisse if !s.tourne => continue,
                Forme::Fil => {
                    s.fils.push((i as u16, m as u16, (std::f64::consts::PI * c.mesure.max(1) as f64 * 1e-6 * cube()) as f32));
                    continue;
                }
                Forme::Perce => s.perces.push((i as u16, tourne_i(&vue.tours[k], FACES[c.axe as usize]).iter().position(|x| *x != 0).unwrap(), (c.mesure.max(1) as f64 * 1e-6).min(cube()))),
                _ => {}
            }
            s.fixe[i] = m as u16 + 1;
            let q = place(i);
            for a in 0..3 {
                let t = &mut s.tenue[a][q[a]];
                t.0 += c.m().traction * c.section() * cube() * cube();
                t.1 += 1;
            }
        }
        s
    }
    fn plein(&self, i: usize) -> bool {
        self.fixe[i] != 0 || self.bouche[i]
    }
    /// L'air passe-t-il d'une case a sa voisine, ou au-dehors ? Une dalle, une planche ferment les faces qu'elles couvrent.
    fn passe(&self, i: usize, f: usize, j: usize) -> bool {
        self.tailles.is_empty() || crate::taille::passe(self.tailles.get(&i).copied(), f, self.tailles.get(&j).copied())
    }
    fn passe_bord(&self, i: usize, f: usize) -> bool {
        self.tailles.is_empty() || crate::taille::passe(self.tailles.get(&i).copied(), f, None)
    }
}

/// Ce qu'une piece qui tourne permet a un coulisseau, a chaque angle : une came, une manivelle dans une coulisse.
fn came(c: &Coulisseau, n: usize, r: &Rotor, vue: &Vue, rotor_de: &[Option<usize>]) -> Option<Came> {
    let (a, w) = (c.axe, r.axe);
    let t = 3 - a - w;
    // Les files du coulisseau : a cette tranche et a ce travers, d'ou a ou il va.
    let mut files: BTreeMap<(i32, i32), Vec<(i32, i32)>> = BTreeMap::new();
    let mut cases = c.cases.clone();
    cases.sort_by_key(|q| (q[w], q[t], q[a]));
    for q in &cases {
        let l = files.entry((q[w], q[t])).or_default();
        match l.last_mut() {
            Some(x) if x.1 + 1 == q[a] => x.1 = q[a],
            _ => l.push((q[a], q[a])),
        }
    }
    let loin = cases.iter().map(|q| (((q[t] as f64 + 0.5) * cube() - r.centre[t]).powi(2) + (((q[a] as f64 + 0.5) * cube() - r.centre[a]).abs() - COURSE as f64 * cube()).max(0.0).powi(2)).sqrt()).fold(f64::INFINITY, f64::min);
    if loin > r.rayon + 2.0 * cube() {
        return None;
    }
    let mut dents: Vec<(i32, f64, f64)> = Vec::new();
    for k in (0..rotor_de.len()).filter(|k| rotor_de[*k] == Some(n)) {
        for (_, p) in cases_du_monde(vue, k) {
            dents.push(((p[w] / cube()).floor() as i32, p[a] - r.centre[a], p[t] - r.centre[t]));
        }
    }
    let tranches: BTreeSet<i32> = files.keys().map(|k| k.0).collect();
    dents.retain(|d| tranches.contains(&d.0));
    if dents.is_empty() {
        return None;
    }
    // Le sens du tour : de l'axe suivant vers celui d'apres.
    let sens = if (w + 1) % 3 == a { 1.0 } else { -1.0 };
    let depart = (r.angle.rem_euclid(TAU) / TAU * ANGLES as f64).round() as usize % ANGLES;
    let libre = |angle: usize, pres: (f64, f64)| -> (f64, f64) {
        let (si, co) = (angle as f64 / ANGLES as f64 * TAU).sin_cos();
        let mut pris: Vec<(f64, f64)> = Vec::new();
        for (tr, x, y) in &dents {
            let (x, y) = (r.centre[a] + x * co - sens * y * si, r.centre[t] + y * co + sens * x * si);
            let j = (y / cube() - 0.5).floor() as i32;
            for q in j - 1..=j + 2 {
                let ecart = (y - (q as f64 + 0.5) * cube()).abs();
                if ecart >= cube() {
                    continue;
                }
                let d = (cube() * cube() - ecart * ecart).sqrt();
                for (de, a) in files.get(&(*tr, q)).into_iter().flatten() {
                    pris.push((x - d - (*a as f64 + 0.5) * cube(), x + d - (*de as f64 + 0.5) * cube()));
                }
            }
        }
        pris.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Le jour qui prolonge celui d'avant.
        let (mut bas, mut mieux, mut note) = (-9.0, pres, f64::NEG_INFINITY);
        for (de, a) in pris.into_iter().chain([(9.0, 9.0)]) {
            if de > bas {
                let commun = de.min(pres.1) - f64::max(bas, pres.0);
                if commun > note {
                    (mieux, note) = ((bas, de), commun);
                }
            }
            bas = f64::max(bas, a);
        }
        mieux
    };
    let mut l = vec![(0.0, 0.0); ANGLES];
    l[depart] = libre(depart, (c.s - 0.2 * cube(), c.s + 0.2 * cube()));
    for sens in [1i32, -1] {
        let mut pres = l[depart];
        for i in 1..=ANGLES as i32 / 2 {
            let k = (depart as i32 + sens * i).rem_euclid(ANGLES as i32) as usize;
            pres = libre(k, (pres.0.max(c.bornes.0 - cube()), pres.1.min(c.bornes.1 + cube())));
            l[k] = pres;
        }
    }
    let marge = 0.5 * cube();
    if l.iter().all(|x| x.0 <= c.bornes.0 && x.1 >= c.bornes.1) {
        return None;
    }
    // L'escalier des cases se lisse sur une dizaine de degres.
    let lisse = |f: &dyn Fn(usize) -> f64| Table::de((0..ANGLES as i32).map(|k| {
        let (mut s, mut p) = (0.0, 0.0);
        for d in -4..=4i32 {
            let w = (-(d * d) as f64 / 6.0).exp();
            s += w * f((k + d).rem_euclid(ANGLES as i32) as usize);
            p += w;
        }
        s / p
    }).collect());
    Some(Came { rotor: n, bas: lisse(&|k| l[k].0.max(c.bornes.0 - marge)), haut: lisse(&|k| l[k].1.min(c.bornes.1 + marge)) })
}
