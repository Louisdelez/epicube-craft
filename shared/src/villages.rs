//! Les villages d'un pays : le placement, les maquettes, les rues, le terrain qui les epouse. Ce moteur est a tous les
//! pays (lot F2 du plan de la Suisse) ; chacun y apporte son `Urbanisme` : ses sortes de villages, ou elles se fondent,
//! ses petits lieux et ses donjons.
//!
//! Le placement est celui du Japon (`haichi::potential`, `Placed`, la barbe du terrain) ; le plan est une grand-rue, une
//! rue en croix, des lots de part et d'autre. Chaque batiment est une maquette peinte une fois dans son propre repere
//! (x le long de la rue, z en s'en eloignant), tournee et posee d'un bloc sur le sol, qui s'y adapte.
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::{idx, Chunk, H};
use crate::gen::{Pays, Seed};
use crate::haichi::{beard_target, potential, Placed, Set, Template};
use crate::hinagata::{transform, turn_meta};
use crate::ishi::{self, BARDEAUX, CLIN, SLAB, STAIRS};
use crate::mobs::Espece;
use crate::signal::DIRS4;
use crate::trade::Metier;
use crate::util::{hash, Rng};
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Ce que le moteur des villages demande a un pays.
pub struct Urbanisme {
    /// Ses sortes de villages.
    pub sortes: &'static [Sorte],
    /// Les cases du placement : un essai par case.
    pub cases: Set,
    /// Le sol d'une colonne avant tout village : sa hauteur, et s'il y court une riviere.
    pub sol: fn(Seed, i32, i32) -> (i32, bool),
    /// Ce qu'une contree laisse passer : le denivele sous un village, et combien de ses vingt-cinq sondes peuvent etre
    /// mouillees.
    pub tolerance: fn(Pays) -> (i32, i32),
    /// Cette sorte se fonde-t-elle aujourd'hui ? (Les villages des nations attendent leurs lecteurs.)
    pub ouverte: fn(&Sorte) -> bool,
    /// Le bois des pontons, des marches et des poteaux de ses rues.
    pub bois: w::Essence,
    /// Une route ou une voie touche-t-elle ce rectangle ? Un petit lieu ? On n'y batit rien a la demande.
    pub voie: fn(Seed, [i32; 4]) -> bool,
    pub halte: fn(Seed, [i32; 4]) -> bool,
    /// Ce qui est bati hors des villages (petits lieux, gares, donjons) et qui touche un rectangle (x0, z0, x1, z1).
    pub lieux: fn(Seed, [i32; 4]) -> Vec<Rc<Village>>,
}

/// L'urbanisme du pays de cette graine ; None au Japon (`structures`, `shukuba`), et la ou personne ne batit encore.
pub fn urbanisme(seed: Seed) -> Option<&'static Urbanisme> {
    crate::terre::sol(seed.terre)?.villages
}

/// Une ville tout a plat sur son quadrillage : jusqu'ou elle s'etend, en combien de blocs le terrain la rejoint, et le
/// sol de ses rues en (u, v) avec ce qui s'y dresse.
pub struct Quadrillage {
    pub demi: i32,
    pub pente: i32,
    pub rue: fn(i32, i32) -> Option<(B, [(B, u8); 4])>,
}

/// Une sorte de village : ou il se fonde, et comment il se batit.
pub struct Sorte {
    pub nom: &'static str,
    pub contrees: &'static [Pays],
    /// Sa part quand plusieurs sortes veulent la meme contree.
    pub(crate) part: u32,
    /// Le sol de ses rues (un bloc sur sept est le second), et ses lampes.
    pub(crate) rue: [B; 2],
    pub(crate) lampe: Lampe,
    /// Le demi-bloc au pied d'un ressaut : une famille de pierre ; None : une planche.
    pub(crate) marche: Option<usize>,
    /// Le sol s'aplanit sous elle tout entiere : une grande ville.
    pub(crate) plat: Option<&'static Quadrillage>,
    /// Le village d'un peuple dont on n'invente rien : ni vote, ni cirque, ni fete.
    pub(crate) nation: bool,
    pub(crate) batir: fn(&mut Chantier),
}

impl Sorte {
    pub fn nation(&self) -> bool {
        self.nation
    }

    /// Son mot dans la commande /localiser : le nom, sans accents ni espaces.
    pub fn mot(&self) -> String {
        self.nom.to_lowercase().chars().map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'â' | 'à' => 'a',
            'ô' => 'o',
            'ï' => 'i',
            ' ' | '-' | '\'' => '_',
            c => c,
        }).collect()
    }

    pub fn plat(&self) -> bool {
        self.plat.is_some()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lampe {
    /// Une lanterne sur un poteau.
    Poteau,
    /// Le reverbere de fonte.
    Reverbere,
    /// Une lanterne sous une potence rouge : les quartiers d'Asie.
    Potence,
    Aucune,
}
/// Jusqu'ou un village s'etend autour de sa place.
pub(crate) const RAYON: i32 = 84;

// ---------------------------------------------------------------- les maquettes

pub(crate) type Case = Option<(B, u8)>;

/// Un batiment dans son repere : la facade est en z = 0 et regarde vers les z negatifs ; y = 0 remplace le dessus du sol.
#[derive(Clone)]
pub struct Maquette {
    pub dim: [i32; 3],
    pub(crate) cases: Vec<Case>,
    /// L'enseigne (la case du panneau, son texte).
    pub(crate) textes: Vec<([i32; 3], &'static str)>,
    pub(crate) betes: Vec<([i32; 3], Espece)>,
    /// Le metier qu'on y exerce.
    pub(crate) metier: Option<Metier>,
    /// La famille de son toit.
    pub(crate) toit: usize,
    /// Le bois de ses enseignes.
    pub(crate) bois: w::Essence,
    /// De combien de blocs il descend sous la rue (le metro).
    pub(crate) creux: i32,
    /// Il n'a pas de fondations : un pont, une epave.
    pub(crate) leger: bool,
}

pub(crate) const X: u8 = 0;
pub(crate) const MX: u8 = 1;
pub(crate) const Z: u8 = 2;
pub(crate) const MZ: u8 = 3;

impl Maquette {
    pub(crate) fn new(l: i32, h: i32, p: i32) -> Maquette {
        Maquette { dim: [l, h, p], cases: vec![None; (l * h * p) as usize], textes: vec![], betes: vec![], metier: None, toit: BARDEAUX, bois: w::CHENE_BLANC, creux: 0, leger: false }
    }

    /// Le milieu de sa facade, la ou l'on entre (x, z).
    pub(crate) fn facade(&self) -> [i32; 2] {
        [self.dim[0] / 2, 0]
    }

    pub(crate) fn rang(&self, p: [i32; 3]) -> Option<usize> {
        (0..3).all(|k| (0..self.dim[k]).contains(&p[k])).then(|| ((p[1] * self.dim[2] + p[2]) * self.dim[0] + p[0]) as usize)
    }

    pub(crate) fn case(&self, p: [i32; 3]) -> Case {
        self.rang(p).and_then(|k| self.cases[k])
    }

    pub(crate) fn met(&mut self, x: i32, y: i32, z: i32, b: B, m: u8) {
        if let Some(k) = self.rang([x, y, z]) {
            self.cases[k] = Some((b, m));
        }
    }

    pub(crate) fn mets(&mut self, x: i32, y: i32, z: i32, b: B) {
        self.met(x, y, z, b, 0);
    }

    /// Une boite pleine, bornes comprises.
    pub(crate) fn plein(&mut self, a: [i32; 3], z: [i32; 3], b: B) {
        for y in a[1]..=z[1] {
            for k in a[2]..=z[2] {
                for x in a[0]..=z[0] {
                    self.mets(x, y, k, b);
                }
            }
        }
    }

    /// Les quatre murs d'une piece.
    pub(crate) fn murs(&mut self, a: [i32; 3], z: [i32; 3], b: B) {
        self.plein(a, [z[0], z[1], a[2]], b);
        self.plein([a[0], a[1], z[2]], z, b);
        self.plein(a, [a[0], z[1], z[2]], b);
        self.plein([z[0], a[1], a[2]], z, b);
    }

    pub(crate) fn porte(&mut self, x: i32, y: i32, z: i32, e: w::Essence, dir: u8) {
        self.met(x, y, z, w::door(e), dir << DOOR_FACING);
        self.met(x, y + 1, z, w::door(e), dir << DOOR_FACING | DOOR_UPPER);
    }

    /// Une lanterne pendue au plafond.
    pub(crate) fn pend(&mut self, x: i32, y: i32, z: i32) {
        self.met(x, y, z, LANTERN, 1);
    }

    pub(crate) fn lit(&mut self, x: i32, y: i32, z: i32, dir: u8) {
        let d = DIRS4[dir as usize];
        self.met(x, y, z, LIT, dir | BED_PAIR);
        self.met(x + d[0], y, z + d[2], LIT, dir | BED_PAIR | BED_HEAD);
    }

    /// Un toit a deux pans, faitage le long de x, du bord avant `z0` au bord arriere `z1`, deborde d'un bloc de chaque
    /// cote s'il y a la place ; les pignons se ferment en `mur`.
    pub(crate) fn toit_x(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, mur: B) {
        let mut k = 0;
        while z0 + k <= z1 - k {
            let (a, b) = (z0 + k, z1 - k);
            for x in x0..=x1 {
                if a == b {
                    self.mets(x, y + k, a, forme(self.toit, SLAB));
                } else {
                    self.met(x, y + k, a, forme(self.toit, STAIRS), Z);
                    self.met(x, y + k, b, forme(self.toit, STAIRS), MZ);
                }
            }
            for z in a + 1..b {
                for x in [x0 + 1, x1 - 1] {
                    self.mets(x, y + k, z, mur);
                }
                for x in x0 + 2..x1 - 1 {
                    self.mets(x, y + k, z, AIR);
                }
            }
            k += 1;
        }
    }

    /// De meme, faitage le long de z.
    pub(crate) fn toit_z(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, mur: B) {
        let mut k = 0;
        while x0 + k <= x1 - k {
            let (a, b) = (x0 + k, x1 - k);
            for z in z0..=z1 {
                if a == b {
                    self.mets(a, y + k, z, forme(self.toit, SLAB));
                } else {
                    self.met(a, y + k, z, forme(self.toit, STAIRS), X);
                    self.met(b, y + k, z, forme(self.toit, STAIRS), MX);
                }
            }
            for x in a + 1..b {
                for z in [z0 + 1, z1 - 1] {
                    self.mets(x, y + k, z, mur);
                }
                for z in z0 + 2..z1 - 1 {
                    self.mets(x, y + k, z, AIR);
                }
            }
            k += 1;
        }
    }

    pub(crate) fn enseigne(&mut self, x: i32, y: i32, z: i32, texte: &'static str) {
        self.met(x, y, z, w::wall_sign(self.bois), MZ);
        self.textes.push(([x, y, z], texte));
    }
}

/// Une forme taillee d'une famille de pierre, ou de bardeaux.
pub(crate) fn forme(famille: usize, f: u8) -> B {
    ishi::id(famille, f).unwrap_or_else(|| panic!("la famille {famille} ({}) n a pas la forme {f}", ishi::FAMS.get(famille).map_or("?", |x| x.key)))
}

pub(crate) fn clin(c: u8) -> B {
    ishi::block(CLIN + c as usize)
}

// ---------------------------------------------------------------- le village

/// Un batiment pose.
pub struct Bati {
    pub pose: Placed,
    pub(crate) gabarit: Template,
    pub maquette: Rc<Maquette>,
}

pub struct Village {
    pub sorte: &'static Sorte,
    /// Sa place : le milieu, et le sol.
    pub site: [i32; 3],
    pub batis: Vec<Bati>,
    /// Les rues : des rectangles (x0, z0, x1, z1) qui suivent le sol.
    pub rues: Vec<[i32; 4]>,
    /// Les reverberes, au bord des rues.
    pub(crate) lampes: Vec<[i32; 2]>,
}

/// Le chantier d'un village : son repere (u le long de la grand-rue, v en travers) et ce qui est deja bati.
pub(crate) struct Chantier<'a> {
    pub(crate) seed: Seed,
    pub(crate) graine: u32,
    pub(crate) rng: Rng,
    pub(crate) site: [i32; 2],
    pub(crate) axe: u8,
    pub(crate) sol: &'a dyn Fn(i32, i32) -> i32,
    pub(crate) v: Village,
}

impl Chantier<'_> {
    /// Du repere du village a celui du monde.
    pub(crate) fn monde(&self, u: i32, v: i32) -> [i32; 2] {
        let t = transform([u, 0, v], 0, self.axe);
        [self.site[0] + t[0], self.site[1] + t[2]]
    }

    /// Le rectangle du monde entre deux coins du repere.
    pub(crate) fn cadre(&self, a: [i32; 2], b: [i32; 2]) -> [i32; 4] {
        let (p, q) = (self.monde(a[0], a[1]), self.monde(b[0], b[1]));
        [p[0].min(q[0]), p[1].min(q[1]), p[0].max(q[0]), p[1].max(q[1])]
    }

    pub(crate) fn hauteur(&self, u: i32, v: i32) -> i32 {
        let p = self.monde(u, v);
        (self.sol)(p[0], p[1])
    }

    /// Pose `q`, la facade vers `tour` (0 : vers les v negatifs, puis par quarts de tour), sur le rectangle dont `coin`
    /// est le plus petit coin. `devant` : le point de la rue qu'il regarde. Non si le sol ne s'y prete pas.
    pub(crate) fn poser(&mut self, q: &Rc<Maquette>, coin: [i32; 2], tour: u8, devant: [i32; 2]) -> bool {
        let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
        let bout = [coin[0] + l - 1, coin[1] + p - 1];
        let mer = self.seed.sea();
        let rue = self.hauteur(devant[0], devant[1]);
        let hs = [self.hauteur((coin[0] + bout[0]) / 2, (coin[1] + bout[1]) / 2), self.hauteur(coin[0], coin[1]), self.hauteur(bout[0], bout[1]), self.hauteur(coin[0], bout[1]), self.hauteur(bout[0], coin[1])];
        if !self.v.sorte.plat() && (rue <= mer || hs.iter().any(|h| *h < mer || (h - rue).abs() > 9)) {
            return false;
        }
        let y = if self.v.sorte.plat() { self.v.site[1] } else { (2 * rue + hs[0]).div_euclid(3) }.max(mer + 1);
        let c = self.cadre(coin, bout);
        let rot = (tour + self.axe) & 3;
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let t = transform(hi, 0, rot);
        let y = y - q.creux;
        let origin = [c[0] - t[0].min(0), y, c[1] - t[2].min(0)];
        let pose = Placed { t: 0, origin, rot, lo: [c[0], y, c[1]], hi: [c[2], y + hi[1], c[3]], depth: 0, seed: self.graine };
        debug_assert_eq!((pose.world(hi)[0], pose.world(hi)[2]), (origin[0] + t[0], origin[2] + t[2]));
        if self.v.batis.iter().any(|b| b.pose.lo[0] <= c[2] && b.pose.hi[0] >= c[0] && b.pose.lo[2] <= c[3] && b.pose.hi[2] >= c[1]) {
            return false;
        }
        self.v.batis.push(Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: true }, maquette: q.clone() });
        true
    }

    /// Pose `q` sur l'eau la plus proche au bout d'une des quatre rues : son bord (z = 0) mord de `mord` blocs sur la rive
    /// et regarde la terre. `ecarts` : de combien il peut se decaler le long de la rive, du plus voulu au moins voulu.
    pub(crate) fn sur_l_eau(&mut self, q: &Rc<Maquette>, mord: i32, ecarts: &[i32]) -> bool {
        // La facade vers les v negatifs : l'eau est vers les v positifs ; puis par quarts de tour.
        let sens = |t: u8| {
            let d = transform([0, 0, 1], 0, t);
            [d[0], d[2]]
        };
        let mer = self.seed.sea();
        for &e in ecarts {
            let rive = |t: u8| {
                let (d, c) = (sens(t), sens((t + 1) & 3));
                let eau = |k: i32| self.hauteur(d[0] * k + c[0] * e, d[1] * k + c[1] * e) < mer;
                (12..RAYON + 20).step_by(2).find(|k| (0..5).all(|i| eau(k + i * 4))).map(|k| (k, t))
            };
            let mut choix: Vec<(i32, u8)> = (0..4u8).filter_map(rive).collect();
            choix.sort();
            if choix.into_iter().any(|(k, t)| self.amarrer(q, mord, e, k, t)) {
                return true;
            }
        }
        false
    }

    fn amarrer(&mut self, q: &Rc<Maquette>, mord: i32, ecart: i32, k: i32, t: u8) -> bool {
        let mer = self.seed.sea();
        let sens = |t: u8| {
            let d = transform([0, 0, 1], 0, t);
            [d[0], d[2]]
        };
        let (d, cote) = (sens(t), sens((t + 1) & 3));
        let (l, p) = (q.dim[0], q.dim[2]);
        let debut = [d[0] * (k - mord) + cote[0] * ecart, d[1] * (k - mord) + cote[1] * ecart];
        let bout = [debut[0] + d[0] * (p - 1), debut[1] + d[1] * (p - 1)];
        let demi = [cote[0] * (l / 2), cote[1] * (l / 2)];
        let xs = [debut[0] - demi[0], debut[0] + demi[0], bout[0] - demi[0], bout[0] + demi[0]];
        let zs = [debut[1] - demi[1], debut[1] + demi[1], bout[1] - demi[1], bout[1] + demi[1]];
        let coin = [*xs.iter().min().unwrap(), *zs.iter().min().unwrap()];
        let fin = [*xs.iter().max().unwrap(), *zs.iter().max().unwrap()];
        let c = self.cadre(coin, fin);
        if self.v.batis.iter().any(|b| b.pose.lo[0] <= c[2] && b.pose.hi[0] >= c[0] && b.pose.lo[2] <= c[3] && b.pose.hi[2] >= c[1]) {
            return false;
        }
        let rot = (t + self.axe) & 3;
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let e = transform(hi, 0, rot);
        let origin = [c[0] - e[0].min(0), mer, c[1] - e[2].min(0)];
        let pose = Placed { t: 0, origin, rot, lo: [c[0], mer, c[1]], hi: [c[2], mer + hi[1], c[3]], depth: 0, seed: self.graine };
        self.v.batis.push(Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: false }, maquette: q.clone() });
        // La rue va jusqu'a la rive, et un quai la longe jusque-la.
        let k = k - mord - 1;
        for (a, b, u, v) in [(9, k.max(10), 0, 0), (k, k, 0, ecart)] {
            let p = [d[0] * a + cote[0] * u, d[1] * a + cote[1] * u];
            let q = [d[0] * b + cote[0] * v, d[1] * b + cote[1] * v];
            let large = if u == v { [2 * cote[0].abs(), 2 * cote[1].abs()] } else { [2 * d[0].abs(), 2 * d[1].abs()] };
            let r = self.cadre([p[0].min(q[0]) - large[0], p[1].min(q[1]) - large[1]], [p[0].max(q[0]) + large[0], p[1].max(q[1]) + large[1]]);
            self.v.rues.push(r);
        }
        true
    }

    /// Pose `q` sous ce qui est deja bati, a la profondeur qu'il veut (la ligne abandonnee de la grande ville).
    pub(crate) fn dessous(&mut self, q: &Rc<Maquette>, coin: [i32; 2]) {
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let c = self.cadre(coin, [coin[0] + hi[0], coin[1] + hi[2]]);
        let t = transform(hi, 0, self.axe);
        let y = self.v.site[1] - q.creux;
        if y < 3 {
            return;
        }
        let origin = [c[0] - t[0].min(0), y, c[1] - t[2].min(0)];
        let pose = Placed { t: 0, origin, rot: self.axe, lo: [c[0], y, c[1]], hi: [c[2], y + hi[1], c[3]], depth: 0, seed: self.graine };
        self.v.batis.push(Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: false }, maquette: q.clone() });
    }

    /// Une rangee de lots le long d'une rue : `grande` (la grand-rue) ou la rue en croix ; `sens` : vers quel bout ;
    /// `cote` : de quel cote. Part a `debut` et rend ou elle s'arrete, et les maquettes qui n'ont pas trouve de place.
    pub(crate) fn rangee(&mut self, grande: bool, sens: i32, cote: i32, debut: i32, recul: i32, lots: Vec<Rc<Maquette>>) -> (i32, Vec<Rc<Maquette>>) {
        let (mut k, mut restent) = (debut, Vec::new());
        let mut fin = debut;
        for q in lots {
            let (l, p) = (q.dim[0], q.dim[2]);
            let mut pose = false;
            for _ in 0..4 {
                if k + l > RAYON - 8 {
                    break;
                }
                let long = if sens > 0 { k } else { -(k + l - 1) };
                let large = if cote > 0 { recul } else { -(recul + p - 1) };
                let milieu = long + l / 2;
                let (coin, devant, tour) = if grande {
                    ([long, large], [milieu, 0], if cote > 0 { 0 } else { 2 })
                } else {
                    ([large, long], [0, milieu], if cote > 0 { 3 } else { 1 })
                };
                if self.poser(&q, coin, tour, devant) {
                    pose = true;
                    break;
                }
                k += 4;
            }
            if pose {
                k += l + 2;
                fin = k;
            } else {
                restent.push(q);
            }
        }
        (fin, restent)
    }
}

/// Le plan commun des villes et des villages : la place (17 sur 17), la grand-rue et ses `lots` a tour de role des deux
/// cotes, la rue en croix ; ce qui ne trouve pas de place s'essaie plus loin.
pub(crate) fn deux_rues(c: &mut Chantier, place: Rc<Maquette>, lots: Vec<Rc<Maquette>>, croix: [Vec<Rc<Maquette>>; 4]) {
    // La place d'abord : elle borde les quatre rues.
    c.poser(&place, [-8, -8], 0, [0, 0]);
    // Les quatre rangees de la grand-rue, a tour de role.
    let mut rangs: [Vec<Rc<Maquette>>; 4] = Default::default();
    for (k, q) in lots.into_iter().enumerate() {
        rangs[k % 4].push(q);
    }
    let cotes = [(1, 1), (-1, -1), (1, -1), (-1, 1)];
    let (mut bouts, mut restent) = ([10i32, 10], Vec::new());
    for (rang, (sens, cote)) in rangs.into_iter().zip(cotes) {
        let (fin, r) = c.rangee(true, sens, cote, 10, 4, rang);
        let b = &mut bouts[(sens < 0) as usize];
        *b = (*b).max(fin);
        restent.extend(r);
    }
    let mut travers = [20i32, 20];
    let mut dehors = Vec::new();
    for (k, (mut rang, (sens, cote))) in croix.into_iter().zip(cotes).enumerate() {
        if k == 3 {
            rang.append(&mut restent);
        }
        let (fin, r) = c.rangee(false, sens, cote, 20, 4, rang);
        let b = &mut travers[(sens < 0) as usize];
        *b = (*b).max(fin);
        dehors.extend(r);
    }
    // Un dernier essai, au bout de la grand-rue.
    for (sens, cote) in cotes {
        let debut = bouts[(sens < 0) as usize];
        let (fin, r) = c.rangee(true, sens, cote, debut, 4, std::mem::take(&mut dehors));
        let b = &mut bouts[(sens < 0) as usize];
        *b = (*b).max(fin);
        dehors = r;
    }
    // Les rues, et leurs reverberes.
    for (a, z) in [([9, -3], [bouts[0], 3]), ([-bouts[1], -3], [-9, 3])] {
        c.v.rues.push(c.cadre(a, z));
    }
    for (a, z) in [([-2, 9], [2, travers[0]]), ([-2, -travers[1]], [2, -9])] {
        c.v.rues.push(c.cadre(a, z));
    }
    for k in (14..bouts[0].max(bouts[1])).step_by(12) {
        for (u, v, ok) in [(k, 3, k < bouts[0]), (-k, -3, k < bouts[1])] {
            if ok {
                c.v.lampes.push(c.monde(u, v));
            }
        }
    }
    for k in (24..travers[0].max(travers[1])).step_by(14) {
        for (u, v, ok) in [(2, k, k < travers[0]), (-2, -k, k < travers[1])] {
            if ok {
                c.v.lampes.push(c.monde(u, v));
            }
        }
    }
}

/// Batit un village de cette sorte autour de ce point, quel que soit le terrain.
pub fn batir(seed: Seed, sorte: &'static Sorte, x: i32, z: i32) -> Village {
    let vues: RefCell<HashMap<(i32, i32), i32>> = Default::default();
    let colonne = urbanisme(seed).expect("un pays qui batit").sol;
    batir_sur(seed, sorte, x, z, &|x, z| *vues.borrow_mut().entry((x, z)).or_insert_with(|| colonne(seed, x, z).0))
}

/// De meme, sur le sol que dit `sol` : la hauteur du plus haut bloc solide de chaque colonne.
pub fn batir_sur(seed: Seed, sorte: &'static Sorte, x: i32, z: i32, sol: &dyn Fn(i32, i32) -> i32) -> Village {
    let graine = hash(x, 0x7A1, z, seed.n);
    let v = Village { sorte, site: [x, sol(x, z), z], batis: vec![], rues: vec![], lampes: vec![] };
    let mut c = Chantier { seed, graine, rng: Rng::new(graine as u64), site: [x, z], axe: (graine >> 9 & 1) as u8, sol, v };
    (sorte.batir)(&mut c);
    c.v
}

/// La sorte de village qui se fonde ici : la contree la veut, et le sol est assez plat et sec.
pub(crate) fn fondation(seed: Seed, x: i32, z: i32) -> Option<&'static Sorte> {
    let pays = crate::terre::sol(seed.terre)?;
    let u = pays.villages?;
    let (h0, p) = (pays.colonne)(seed, x, z);
    // Parmi les sortes qui veulent cette contree, au sort, selon leur part.
    let veulent = || u.sortes.iter().filter(|s| s.contrees.contains(&p) && (u.ouverte)(s));
    let total: u32 = veulent().map(|s| s.part).sum();
    if total == 0 {
        return None;
    }
    let mut tire = hash(x, 0x7A3, z, seed.n) % total;
    let sorte = veulent().find(|s| {
        let a_elle = tire < s.part;
        tire = tire.wrapping_sub(s.part);
        a_elle
    })?;
    let (pente, mut mouille) = (u.tolerance)(p);
    if h0 < seed.sea() - 1 {
        return None;
    }
    let (mut bas, mut haut) = (h0, h0);
    for k in -2..=2 {
        for j in -2..=2 {
            let (h, riviere) = (u.sol)(seed, x + k * 24, z + j * 24);
            if h <= seed.sea() + 1 || riviere && k.abs() <= 1 && j.abs() <= 1 {
                if mouille == 0 {
                    return None;
                }
                mouille -= 1;
            }
            (bas, haut) = (bas.min(h), haut.max(h));
        }
    }
    (haut - bas <= pente).then_some(sorte)
}

thread_local! {
    static VUS: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Village>>>> = RefCell::default();
}

/// Les essais refont un village deja vu.
#[cfg(test)]
pub(crate) fn oublier() {
    VUS.with(|c| c.borrow_mut().clear());
}

/// Le village de cette case du placement.
pub(crate) fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
    if let Some(v) = VUS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let cases = &urbanisme(seed)?.cases;
    let (cx, cz) = potential(seed.n, cases, gx * cases.spacing, gz * cases.spacing);
    let (x, z) = (cx * 16 + 8, cz * 16 + 8);
    let v = fondation(seed, x, z).map(|s| Rc::new(batir(seed, s, x, z)));
    VUS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert((seed, gx, gz), v.clone());
    });
    v
}

/// Tout ce qui est bati et qui touche ce rectangle de colonnes : les villages, puis les petits lieux, les gares et les
/// donjons.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let Some(u) = urbanisme(seed) else { return vec![] };
    let mut v = villes(seed, x0, z0, x1, z1);
    v.extend((u.lieux)(seed, [x0, z0, x1, z1]));
    v
}

/// Les villages seuls.
pub fn villes(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let Some(u) = urbanisme(seed) else { return vec![] };
    let pas = u.cases.spacing * 16;
    let m = RAYON + 32;
    let mut out = Vec::new();
    for gz in (z0 - m).div_euclid(pas)..=(z1 + m).div_euclid(pas) {
        for gx in (x0 - m).div_euclid(pas)..=(x1 + m).div_euclid(pas) {
            let Some(v) = de_la_case(seed, gx, gz) else { continue };
            if (v.site[0] - m..=v.site[0] + m).contains(&x0.clamp(v.site[0] - m, v.site[0] + m)) && x1 >= v.site[0] - m && x0 <= v.site[0] + m && z1 >= v.site[2] - m && z0 <= v.site[2] + m {
                out.push(v);
            }
        }
    }
    out
}

/// Le village le plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    chercher_sorte(seed, x, z, r, |_| true)
}

/// Le village le plus proche dont la sorte plait a `veut`.
pub fn chercher_sorte(seed: Seed, x: i32, z: i32, r: i32, veut: impl Fn(&'static Sorte) -> bool) -> Option<[i32; 3]> {
    let pas = urbanisme(seed)?.cases.spacing * 16;
    let (gx, gz) = (x.div_euclid(pas), z.div_euclid(pas));
    let mut mieux: Option<(i64, [i32; 3])> = None;
    for k in 0..=r / pas + 1 {
        for (a, b) in (-k..=k).flat_map(|a| (-k..=k).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == k) {
            if let Some(v) = de_la_case(seed, gx + a, gz + b).filter(|v| veut(v.sorte)) {
                let d = ((v.site[0] - x) as i64).pow(2) + ((v.site[2] - z) as i64).pow(2);
                if d <= (r as i64).pow(2) && mieux.is_none_or(|m| d < m.0) {
                    mieux = Some((d, v.site));
                }
            }
        }
        // Un anneau de plus : une case plus loin peut encore etre plus proche.
        if mieux.is_some_and(|(d, _)| d <= ((k * pas) as i64).pow(2)) {
            break;
        }
    }
    mieux.map(|m| m.1)
}

/// Les boites des batiments qui touchent ce rectangle (le portail les evite).
pub fn boites(seed: Seed, r: [i32; 4]) -> Vec<([i32; 3], [i32; 3])> {
    autour(seed, r[0], r[1], r[2], r[3]).iter().flat_map(|v| v.batis.iter().map(|b| (b.pose.lo, b.pose.hi)).collect::<Vec<_>>()).filter(|(a, b)| a[0] <= r[2] && b[0] >= r[0] && a[2] <= r[3] && b[2] >= r[1]).collect()
}

/// Les betes de ses enclos, pour ce chunk.
pub fn betes(v: &Village, cx: i32, cz: i32) -> Vec<([f64; 3], Espece)> {
    let mut out = Vec::new();
    for b in &v.batis {
        for (p, e) in &b.maquette.betes {
            let q = b.pose.world(*p);
            if (q[0].div_euclid(16), q[2].div_euclid(16)) == (cx, cz) {
                out.push(([q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5], *e));
            }
        }
    }
    out
}

pub fn habitants(seed: Seed, cx: i32, cz: i32) -> Vec<([f64; 3], Espece)> {
    autour(seed, cx * 16, cz * 16, cx * 16 + 15, cz * 16 + 15).iter().flat_map(|v| betes(v, cx, cz)).collect()
}

impl Village {
    /// Ce qu'on sait de lui quand il est bati ailleurs (la Terre, `planete::bourgs`) : sa place, l'emprise de ses batiments
    /// et ses rues, sans leurs murs.
    pub fn trace(sorte: &'static Sorte, site: [i32; 3], batis: &[[i32; 4]], rues: &[[i32; 4]]) -> Village {
        let murs = Rc::new(Maquette::new(1, 1, 1));
        let pose = |r: &[i32; 4]| Placed { t: 0, origin: [r[0], site[1], r[1]], rot: 0, lo: [r[0], site[1], r[1]], hi: [r[2], site[1] + 1, r[3]], depth: 0, seed: 0 };
        let gabarit = Template { lo: [0; 3], hi: [0; 3], conns: &[], rigid: true, beard: false };
        Village { sorte, site, batis: batis.iter().map(|r| Bati { pose: pose(r), gabarit, maquette: murs.clone() }).collect(), rues: rues.to_vec(), lampes: vec![] }
    }

    /// Cette colonne est-elle a moins de `m` blocs d'un batiment ou d'une rue ? Rien d'autre n'y pousse.
    pub fn tient(&self, x: i32, z: i32, m: i32) -> bool {
        if self.sorte.plat.is_some_and(|q| (x - self.site[0]).abs().max((z - self.site[2]).abs()) <= q.demi + m) {
            return true;
        }
        let dans = |a: [i32; 4]| x >= a[0] - m && z >= a[1] - m && x <= a[2] + m && z <= a[3] + m;
        self.rues.iter().any(|r| dans(*r)) || self.batis.iter().any(|b| dans([b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]))
    }

    /// Les lits et les postes qu'il compte.
    pub fn compte(&self) -> (usize, Vec<Metier>) {
        let lits = self.batis.iter().map(|b| b.maquette.cases.iter().filter(|c| matches!(c, Some((LIT, m)) if m & BED_HEAD != 0)).count()).sum();
        (lits, self.batis.iter().filter_map(|b| b.maquette.metier).collect())
    }
}

/// Le sol que la ville veut en (x, z), et combien elle y tient : autour de chaque batiment ; sous une grande ville,
/// partout, et le terrain la rejoint en pente douce.
fn vise(v: &Village, x: i32, z: i32) -> Option<(i32, f32)> {
    let Some(q) = v.sorte.plat else {
        // Ce qui s'enterre (un puits de mine) donne au terrain la hauteur de son entree, pas celle de son fond.
        let creux: Vec<Placed> = v.batis.iter().map(|b| Placed { origin: [b.pose.origin[0], b.pose.origin[1] + b.maquette.creux, b.pose.origin[2]], ..b.pose.clone() }).collect();
        return beard_target(creux.iter().zip(&v.batis).map(|(p, b)| (p, &b.gabarit)), x, z);
    };
    let d = ((x - v.site[0]).abs().max((z - v.site[2]).abs()) - q.demi).max(0) as f32 / q.pente as f32;
    (d < 1.0).then(|| (v.site[1], (1.0 - d) * (1.0 - d) * (1.0 + 2.0 * d)))
}

/// La hauteur du sol en (x, z), qui etait `h`, une fois le terrain venu a la ville.
pub fn epouse(v: &Village, x: i32, z: i32, h: i32) -> i32 {
    vise(v, x, z).map_or(h, |(t, poids)| ((h as f32 + (t - h) as f32 * poids).round() as i32).clamp(2, H as i32 - 3))
}

/// Le terrain qui epouse les batiments : appele quand le sol est pose, avant les plantes. Met `hs` a jour.
pub fn barbe(c: &mut Chunk, v: &Village, cx: i32, cz: i32, mer: i32, hs: &mut [[i32; 16]; 16]) {
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
        let h = hs[lz][lx];
        let neuf = epouse(v, x, z, h);
        if neuf == h {
            continue;
        }
        let dessus = match c.get(lx, h as usize, lz) {
            AIR | WATER | LAVA | ICE => GRASS,
            b if h < mer && neuf >= mer && b != SAND => GRASS,
            b => b,
        };
        let sous = match c.get(lx, (h - 1).max(0) as usize, lz) {
            AIR | WATER | LAVA => DIRT,
            GRASS => DIRT,
            b => b,
        };
        if neuf > h {
            for y in h..neuf {
                c.set(lx, y as usize, lz, sous);
            }
        } else {
            for y in neuf + 1..=h {
                c.set(lx, y as usize, lz, if y <= mer { WATER } else { AIR });
            }
        }
        c.set(lx, neuf as usize, lz, dessus);
        hs[lz][lx] = neuf;
    }
}

/// La hauteur du sol en (x, z) une fois le terrain venu a la ville (voir `barbe`).
pub(crate) fn sol_dresse(seed: Seed, v: &Village, x: i32, z: i32) -> i32 {
    epouse(v, x, z, urbanisme(seed).map_or(0, |u| (u.sol)(seed, x, z).0))
}

/// Pose sur ce chunk ce qui lui revient du village : les rues, les reverberes, les batiments et leurs fondations.
pub fn dresser(c: &mut Chunk, seed: Seed, v: &Village, cx: i32, cz: i32, mer: i32, hs: &[[i32; 16]; 16]) {
    let parler = crate::terre::nation(seed.terre).and_then(|n| n.commune).and_then(|c| c.parler);
    let chene = urbanisme(seed).map_or(w::CHENE_BLANC, |u| u.bois);
    // L'enseigne est dans la langue du lieu ; la gare et la poste disent aussi le nom du village.
    let dire = |t: &'static str| {
        let nom = parler.filter(|_| matches!(t, "GARE" | "POSTE")).map(|p| (p.village)(seed, v));
        (parler.map_or(t, |p| (p.enseigne)(seed, v.site[0], v.site[2], t)).to_string(), nom)
    };
    dresser_sur(c, v, (cx, cz), mer, hs, chene, &|x, z| sol_dresse(seed, v, x, z), &dire);
}

/// De meme : `sol` dit la hauteur du sol hors de ce chunk, `dire` ce qu'on lit sur une enseigne (sa ligne, et une autre
/// au-dessous).
#[allow(clippy::too_many_arguments)]
pub fn dresser_sur(c: &mut Chunk, v: &Village, (cx, cz): (i32, i32), mer: i32, hs: &[[i32; 16]; 16], chene: w::Essence, sol: &dyn Fn(i32, i32) -> i32, dire: &dyn Fn(&'static str) -> (String, Option<String>)) {
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h) = (cx * 16 + lx as i32, cz * 16 + lz as i32, hs[lz][lx]);
        if v.rues.iter().any(|r| x >= r[0] && z >= r[1] && x <= r[2] && z <= r[3]) && !v.batis.iter().any(|b| b.maquette.creux == 0 && b.pose.covers(x, z)) {
            let y = h.max(mer);
            // La rue suit le sol ; sur l'eau, un ponton.
            c.set(lx, y as usize, lz, if h < mer { w::planks(chene) } else { v.sorte.rue[(hash(x, 0x7A2, z, 5) % 7 == 0) as usize] });
            for dy in 1..=3 {
                c.set(lx, (y + dy) as usize, lz, AIR);
            }
            // Une planche au pied de chaque ressaut : on monte la rue sans sauter.
            let plus_haut = DIRS4.iter().any(|d| {
                let (nx, nz) = (x + d[0], z + d[2]);
                let dans = v.rues.iter().any(|r| nx >= r[0] && nz >= r[1] && nx <= r[2] && nz <= r[3]);
                let (kx, kz) = (lx as i32 + d[0], lz as i32 + d[2]);
                let voisin = if (0..16).contains(&kx) && (0..16).contains(&kz) { hs[kz as usize][kx as usize] } else { sol(nx, nz) };
                dans && voisin.max(mer) == y + 1
            });
            if plus_haut && !v.lampes.contains(&[x, z]) {
                c.set(lx, y as usize, lz, v.sorte.rue[1]);
                c.set(lx, y as usize + 1, lz, v.sorte.marche.map_or(w::slab(chene), |f| forme(f, SLAB)));
            }
            if v.lampes.contains(&[x, z]) {
                match v.sorte.lampe {
                    Lampe::Reverbere => {
                        c.set(lx, y as usize + 1, lz, REVERBERE);
                        let i = idx(lx, y as usize + 2, lz);
                        (c.b[i], c.m[i]) = (REVERBERE, DOOR_UPPER);
                    }
                    l => {
                        let bois = if l == Lampe::Potence { w::fence(w::SAKURA) } else { w::fence(chene) };
                        for dy in 1..=3 {
                            c.set(lx, (y + dy) as usize, lz, bois);
                        }
                        c.set(lx, y as usize + 4, lz, LANTERN);
                    }
                }
            }
        }
        if let Some(q) = v.sorte.plat {
            if let Some((sol, pose)) = (q.rue)(x - v.site[0], z - v.site[2]) {
                let y = h.max(mer);
                c.set(lx, y as usize, lz, sol);
                for (k, (b, m)) in pose.into_iter().enumerate() {
                    let i = idx(lx, y as usize + 1 + k, lz);
                    (c.b[i], c.m[i]) = (b, m);
                }
            }
        }
        for b in v.batis.iter().filter(|b| b.pose.covers(x, z)) {
            let base = b.pose.origin[1];
            for y in base..=b.pose.hi[1].min(H as i32 - 2) {
                let p = b.pose.local([x, y, z]);
                let Some((bloc, m)) = b.maquette.case(p) else { continue };
                let i = idx(lx, y as usize, lz);
                c.b[i] = bloc;
                // Le coffre garde sa table de butin ; le reste tourne avec le batiment.
                c.m[i] = if bloc == CHEST { m } else { turn_meta(bloc, m, 0, b.pose.rot) };
                if let Some((_, t)) = b.maquette.textes.iter().find(|(q, _)| *q == p) {
                    let mut s = crate::kanban::Sign::default();
                    let (mot, nom) = dire(t);
                    s.sides[0].lines[1] = mot;
                    if let Some(n) = nom {
                        s.sides[0].lines[2] = n;
                    }
                    c.text.insert(i as u32, s.encode());
                }
            }
            // Les fondations, jusqu'au sol.
            if b.maquette.creux == 0 && !b.maquette.leger && b.maquette.case(b.pose.local([x, base, z])).is_some() {
                for y in (2..base).rev().take(14) {
                    let cur = c.get(lx, y as usize, lz);
                    if !matches!(cur, AIR | WATER | LAVA) && solid(cur, 0) {
                        break;
                    }
                    c.set(lx, y as usize, lz, DIRT);
                }
            }
        }
    }
}

// --------------------------------------------------------------------------------------- ce qui se batit a la demande

/// Un bloc a poser : sa case dans le monde, lui, son etat.
pub type Bloc = ([i32; 3], B, u8);

/// Les blocs d'une maquette posee la : `coin` est le plus petit coin de son emprise, `y` son sol. Du bas vers le haut, les
/// blocs pleins avant ceux qui s'accrochent : on peut les poser dans cet ordre.
pub fn blocs(q: &Maquette, coin: [i32; 2], y: i32, rot: u8) -> Vec<Bloc> {
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, rot);
    let o = [coin[0] - t[0].min(0), y, coin[1] - t[2].min(0)];
    let mut v = Vec::new();
    for y in 0..q.dim[1] {
        for z in 0..q.dim[2] {
            for x in 0..q.dim[0] {
                let Some((b, m)) = q.case([x, y, z]).filter(|c| c.0 != AIR) else { continue };
                let t = transform([x, y, z], 0, rot);
                // Pas de butin dans ce qui se batit a la demande : un coffre y serait vide, on met un tonneau.
                let b = if b == CHEST { TARU } else { b };
                v.push(([o[0] + t[0], o[1] + t[1], o[2] + t[2]], b, turn_meta(b, m, 0, rot)));
            }
        }
    }
    v.sort_by_key(|(p, b, _)| (p[1], !opaque(*b), p[2], p[0]));
    v
}

/// L'emprise au sol d'une maquette tournee.
pub fn emprise(q: &Maquette, rot: u8) -> [i32; 2] {
    if rot % 2 == 0 { [q.dim[0], q.dim[2]] } else { [q.dim[2], q.dim[0]] }
}

/// Un terrain libre au bord de ce village pour une emprise de `l` sur `p` : son plus petit coin et son sol. `sauf` : les
/// rectangles deja pris. Le sol y est presque plat et sec ; rien du village, d'un lieu ou d'une voie ne s'y trouve.
pub fn terrain_libre(seed: Seed, v: &Village, dim: [i32; 2], g: u32, sauf: &[[i32; 4]]) -> Option<([i32; 2], i32)> {
    terrains_libres(seed, v, dim, g, sauf, 1).pop()
}

/// Les `n` meilleurs terrains libres, du meilleur au moins bon.
pub fn terrains_libres(seed: Seed, v: &Village, dim: [i32; 2], g: u32, sauf: &[[i32; 4]], n: usize) -> Vec<([i32; 2], i32)> {
    let u = urbanisme(seed);
    let sol = |x: i32, z: i32| Some(sol_dresse(seed, v, x, z)).filter(|h| *h > seed.sea());
    terrains_sur(v, dim, g, sauf, n, &sol, &|r| u.is_none_or(|u| (u.voie)(seed, r)), &|r| u.is_some_and(|u| (u.halte)(seed, r)))
}

/// Les `n` meilleurs terrains autour de ce village sur le sol `sol` (None : de l'eau, ou un sol que l'on ne connait pas),
/// hors des voies et des petits lieux.
#[allow(clippy::too_many_arguments)]
pub fn terrains_sur(v: &Village, [l, p]: [i32; 2], g: u32, sauf: &[[i32; 4]], n: usize, sol: &dyn Fn(i32, i32) -> Option<i32>, voie: &dyn Fn([i32; 4]) -> bool, halte: &dyn Fn([i32; 4]) -> bool) -> Vec<([i32; 2], i32)> {
    let mut choix: Vec<([i32; 2], i32, i32)> = Vec::new();
    for rayon in (24..=140).step_by(12) {
        let pas = (rayon / 6).max(8);
        for k in 0..pas {
            let a = (k as f64 + (g % 16) as f64 / 16.0) / pas as f64 * std::f64::consts::TAU;
            let c = [v.site[0] + (a.cos() * rayon as f64) as i32 - l / 2, v.site[2] + (a.sin() * rayon as f64) as i32 - p / 2];
            let r = [c[0] - 2, c[1] - 2, c[0] + l + 1, c[1] + p + 1];
            if sauf.iter().any(|s| s[0] <= r[2] && s[2] >= r[0] && s[1] <= r[3] && s[3] >= r[1]) {
                continue;
            }
            let bord = (0..=4).flat_map(|i| (0..=4).map(move |j| (i, j))).map(|(i, j)| [r[0] + (r[2] - r[0]) * i / 4, r[1] + (r[3] - r[1]) * j / 4]);
            if bord.clone().any(|[x, z]| v.tient(x, z, 1)) || voie(r) {
                continue;
            }
            let Some(hs) = bord.map(|[x, z]| sol(x, z)).collect::<Option<Vec<i32>>>() else { continue };
            let (bas, haut) = (*hs.iter().min().unwrap(), *hs.iter().max().unwrap());
            if haut - bas > 4 {
                continue;
            }
            choix.push((c, haut, (haut - bas) * 30 + rayon));
        }
    }
    choix.sort_by_key(|c| (c.2, c.0));
    choix.into_iter().filter(|(c, ..)| !halte([c[0] - 4, c[1] - 4, c[0] + l + 4, c[1] + p + 4])).map(|(c, y, _)| (c, y)).take(n).collect()
}
