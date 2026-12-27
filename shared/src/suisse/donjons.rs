//! Les donjons de la Suisse (lot G16) : la mine de sel et son eau qui monte, la mine d'or du col et ses galeries qui
//! cedent, le chateau du reitre et son pont-levis, la manufacture arretee, le Grand Hotel ferme, le coeur du glacier ;
//! et l'antre ou dort le dragon du Pilate (B14). Comme les petits lieux, chacun est un village d'un seul batiment, a ses
//! propres cases, plus larges. Ce qui les garde tient dans des steles maudites (`betes::stele`) ; ce qui y bouge est dans
//! `server::donjons_suisses`, qui en retrouve les pieces par leurs `zones`.
use super::betes::{AUTOMATE_HORLOGER, BONHOMME_HIVER, CRISTALLIER, REITRE_DE_FER};
use super::bourgs::b;
use super::contrees::*;
use crate::apport::*;
use crate::betes::{stele, stele_d_ailleurs};
use crate::blocks::*;
use crate::gen::{Pays, Seed};
use crate::haichi::{potential, Placed, Set, Spread, Template};
use crate::hinagata::transform;
use crate::kori::ASSHUKU;
use crate::ishi::GNEISS;
use crate::ishi::*;
use crate::mobs::Espece;
use crate::usa::betes::MINEUR_FANTOME;
use crate::usa::bourgs::{echelle, meuble};
use crate::util::hash;
use crate::villages::{villes, Bati, Lampe, Maquette, Sorte, Village, MX, MZ, X, Z};
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Les coffres des donjons (voir `coffres`).
pub const COFFRE_SEL: u8 = 37;
pub const COFFRE_COL: u8 = 38;
pub const COFFRE_REITRE: u8 = 39;
pub const COFFRE_MANUFACTURE: u8 = 40;
pub const COFFRE_HOTEL: u8 = 41;
pub const COFFRE_COEUR: u8 = 42;
/// Ce qu'ont laisse les ouvriers, les mineurs, les clients : le petit coffre, dans tous.
pub const COFFRE_OUBLI: u8 = 43;
pub const COFFRE_DRAGON: u8 = 44;

#[derive(Clone, Copy, PartialEq)]
enum Pose {
    /// Il descend sous le sol ; rien, au-dessus de lui, ne descend de plus de tant de blocs sous son entree.
    Sous(i32),
    /// Sur un sol qui ne monte pas de plus de tant de blocs.
    Sol(i32),
}

pub struct Donjon {
    /// Le mot de la commande /localiser.
    pub mot: &'static str,
    pub sorte: Sorte,
    pose: Pose,
    batir: fn(u32) -> Rc<Maquette>,
}

const fn donjon(mot: &'static str, nom: &'static str, contrees: &'static [Pays], pose: Pose, batir: fn(u32) -> Rc<Maquette>) -> Donjon {
    Donjon { mot, sorte: Sorte { nom, contrees, part: 1, rue: [GRAVEL, GRAVEL], lampe: Lampe::Aucune, marche: None, plat: None, nation: false, batir: |_| {} }, pose, batir }
}

pub const SEL: usize = 0;
pub const COL: usize = 1;
pub const REITRE: usize = 2;
pub const MANUFACTURE: usize = 3;
pub const HOTEL: usize = 4;
pub const COEUR: usize = 5;
pub const ANTRE: usize = 6;

/// On en ajoute a la fin.
pub static DONJONS: &[Donjon] = &[
    donjon("mine_de_sel", "Mine de sel", &[PRES_NARCISSES, SAPINS_EPICEAS, MARAIS_ALTITUDE, PLAINE_FLEUVE, VIGNES_MURS], Pose::Sous(11), mine_de_sel),
    donjon("mine_d_or_du_col", "Mine d'or du col", &[MELEZIN, AROLES, HAUTE_VALLEE_LACS, VALLEE_GRANIT, CHATAIGNERAIE], Pose::Sous(15), mine_du_col),
    donjon("chateau_du_reitre", "Château du reître", &[HETRAIE, COLLINES_CULTIVEES, VERGERS, PLAINE_NOIRE, EMMENTAL, PRES_NARCISSES], Pose::Sol(12), chateau),
    donjon("manufacture_arretee", "Manufacture arrêtée", &[CRETES_SAPINS, PATURAGE_BOISE, TOURBIERE, COMBE], Pose::Sol(12), manufacture),
    donjon("grand_hotel_ferme", "Grand Hôtel fermé", &[ALPAGE, PESSIERE, VALLEE_GLACIAIRE, LANDE_RHODODENDRONS], Pose::Sol(18), hotel),
    donjon("coeur_du_glacier", "Cœur du glacier", &[GRAND_GLACIER], Pose::Sous(15), coeur),
    donjon("antre_du_dragon", "Antre du dragon", &[CRETES_CALCAIRES, SAPINS_EPICEAS, LAC_FALAISES], Pose::Sol(20), antre_bati),
];

/// Une case tous les trente chunks : un donjon se cherche. La Suisse est plus serree que l'Amerique, ses donjons aussi.
const CASES: Set = Set { name: "donjons de la Suisse", spacing: 30, separation: 10, salt: 0x0A5B_1816, spread: Spread::Linear, frequency: 1.0, exclusion: None };
const PORTEE: i32 = 80;

thread_local! {
    static VUS: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Village>>>> = RefCell::default();
}

fn poser(seed: Seed, d: &'static Donjon, x: i32, z: i32, g: u32) -> Option<Village> {
    let q = (d.batir)(g);
    (0..4).find_map(|k| tourne(seed, d, x, z, g, &q, ((g >> 5) + k & 3) as u8))
}

fn tourne(seed: Seed, d: &'static Donjon, x: i32, z: i32, g: u32, q: &Rc<Maquette>, tour: u8) -> Option<Village> {
    let mer = seed.sea();
    let col = |x: i32, z: i32| super::eaux::colonne(seed, x, z);
    let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
    let r = [x - l / 2, z - p / 2, x - l / 2 + l - 1, z - p / 2 + p - 1];
    let sols: Vec<_> = (0..=4).flat_map(|a| (0..=4).map(move |b| (a, b))).map(|(a, b)| col(r[0] + (l - 1) * a / 4, r[1] + (p - 1) * b / 4)).collect();
    if sols.iter().any(|c| c.h < c.eau || c.h <= mer || c.riviere) {
        return None;
    }
    let (bas, haut) = (sols.iter().map(|c| c.h).min()?, sols.iter().map(|c| c.h).max()?);
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, tour);
    let o = [r[0] - t[0].min(0), r[1] - t[2].min(0)];
    let y = match d.pose {
        Pose::Sous(toit) => {
            // La facade donne la hauteur de l'entree ; le sol ne descend nulle part sous le plafond des galeries.
            let f = q.facade();
            let m = transform([f[0], 0, f[1] + 4], 0, tour);
            let e = col(o[0] + m[0], o[1] + m[2]).h;
            if bas < e - toit || haut - e > 60 {
                return None;
            }
            e
        }
        Pose::Sol(marge) => {
            if haut - bas > marge {
                return None;
            }
            sols[12].h
        }
    };
    let origin = [o[0], y - q.creux, o[1]];
    if origin[1] < 8 || origin[1] + hi[1] >= crate::chunk::H as i32 - 2 {
        return None;
    }
    let pose = Placed { t: 0, origin, rot: tour, lo: [r[0], origin[1], r[1]], hi: [r[2], origin[1] + hi[1], r[3]], depth: 0, seed: g };
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: matches!(d.pose, Pose::Sol(_)) }, maquette: q.clone() };
    Some(Village { sorte: &d.sorte, site: [x, y, z], batis: vec![bati], rues: vec![], lampes: vec![] })
}

/// Rien d'autre n'est bati la.
fn libre(seed: Seed, v: &Village) -> bool {
    v.batis.iter().all(|b| {
        let r = [b.pose.lo[0] - 10, b.pose.lo[2] - 10, b.pose.hi[0] + 10, b.pose.hi[2] + 10];
        let touche = |o: &Rc<Village>| o.batis.iter().any(|o| o.pose.lo[0] <= r[2] && o.pose.hi[0] >= r[0] && o.pose.lo[2] <= r[3] && o.pose.hi[2] >= r[1]);
        !crate::voies::pres(seed, r)
            && !villes(seed, r[0], r[1], r[2], r[3]).iter().any(|o| touche(o) || o.tient(v.site[0], v.site[2], 40))
            && !super::haltes::autour(seed, r[0], r[1], r[2], r[3]).iter().any(touche)
            && super::merveilles::autour(seed, r[0] - 12, r[1] - 12, r[2] + 12, r[3] + 12).is_empty()
    })
}

fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
    if let Some(v) = VUS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let (cx, cz) = potential(seed.n, &CASES, gx * CASES.spacing, gz * CASES.spacing);
    let g = hash(cx, 0x7E1, cz, seed.n);
    // Le point de la case, puis huit autres a l'entour ; a chacun, au sort parmi ceux qui veulent sa contree.
    let v = (0..9i32).find_map(|k| {
        let (a, b) = if k == 0 { (0, 0) } else { [(3, 0), (-3, 0), (0, 3), (0, -3), (3, 3), (-3, 3), (3, -3), (-3, -3)][k as usize - 1] };
        let (x, z) = ((cx + a) * 16 + 8, (cz + b) * 16 + 8);
        let (_, p) = super::colonne(seed, x, z);
        let veulent: Vec<&'static Donjon> = DONJONS.iter().filter(|d| d.sorte.contrees.contains(&p)).collect();
        (0..veulent.len()).find_map(|j| poser(seed, veulent[(g as usize + j) % veulent.len()], x, z, g >> 3).filter(|v| libre(seed, v)))
    });
    let v = v.map(Rc::new);
    VUS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert((seed, gx, gz), v.clone());
    });
    v
}

/// Les donjons qui touchent ce rectangle de colonnes.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let (pas, m) = (CASES.spacing * 16, PORTEE);
    let mut out = Vec::new();
    for gz in (z0 - m).div_euclid(pas)..=(z1 + m).div_euclid(pas) {
        for gx in (x0 - m).div_euclid(pas)..=(x1 + m).div_euclid(pas) {
            // La case n'est batie que si l'un de ses neuf points peut toucher le rectangle.
            let (cx, cz) = potential(seed.n, &CASES, gx * CASES.spacing, gz * CASES.spacing);
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            if x < x0 - m || x > x1 + m || z < z0 - m || z > z1 + m {
                continue;
            }
            let Some(v) = de_la_case(seed, gx, gz) else { continue };
            if v.batis.iter().any(|b| x1 >= b.pose.lo[0] - 8 && x0 <= b.pose.hi[0] + 8 && z1 >= b.pose.lo[2] - 8 && z0 <= b.pose.hi[2] + 8) {
                out.push(v);
            }
        }
    }
    out
}

/// Le donjon de ce nom le plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, mot: &str, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    let d = DONJONS.iter().find(|d| d.mot == mot)?;
    let pas = CASES.spacing * 16;
    let (gx, gz) = (x.div_euclid(pas), z.div_euclid(pas));
    let loin = |s: [i32; 3]| ((s[0] - x) as i64).pow(2) + ((s[2] - z) as i64).pow(2);
    let mut mieux: Option<[i32; 3]> = None;
    for k in 0..=r / pas + 1 {
        for (a, b) in (-k..=k).flat_map(|a| (-k..=k).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == k) {
            if let Some(v) = de_la_case(seed, gx + a, gz + b).filter(|v| std::ptr::eq(v.sorte, &d.sorte)) {
                if loin(v.site) <= (r as i64).pow(2) && mieux.is_none_or(|m| loin(v.site) < loin(m)) {
                    mieux = Some(v.site);
                }
            }
        }
        if mieux.is_some_and(|m| loin(m) <= (((k - 1).max(0) * pas) as i64).pow(2)) {
            break;
        }
    }
    mieux
}

/// Le rang d'un donjon, s'il en est un.
pub fn rang(v: &Village) -> Option<usize> {
    DONJONS.iter().position(|d| std::ptr::eq(v.sorte, &d.sorte))
}

/// Le donjon de cette sorte qui touche ce point.
pub fn ici(seed: Seed, k: usize, x: i32, z: i32) -> Option<Rc<Village>> {
    autour(seed, x, z, x, z).into_iter().find(|v| rang(v) == Some(k))
}

/// Une piece d'un donjon, dans le monde : ses deux coins, bornes comprises.
pub fn piece(v: &Village, a: [i32; 3], z: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    let (p, q) = (v.batis[0].pose.world(a), v.batis[0].pose.world(z));
    (std::array::from_fn(|k| p[k].min(q[k])), std::array::from_fn(|k| p[k].max(q[k])))
}

/// Ou dort le dragon du Pilate, si son antre est pres d'ici.
pub fn antre(seed: Seed, x: i32, z: i32) -> Option<[i32; 3]> {
    let v = autour(seed, x - 60, z - 60, x + 60, z + 60).into_iter().find(|v| rang(v) == Some(ANTRE))?;
    Some(v.batis[0].pose.world(NID))
}

/// Les planches de relecture et les essais.
pub fn maquettes(g: u32) -> Vec<(&'static str, Rc<Maquette>)> {
    DONJONS.iter().map(|d| (d.mot, (d.batir)(g))).collect()
}

// ---------------------------------------------------------------- les gestes communs

fn stele_de(q: &mut Maquette, x: i32, y: i32, z: i32, e: Espece) {
    // Le mineur fantome vient d'Amerique.
    q.met(x, y, z, SPAWNER, if e == MINEUR_FANTOME { stele_d_ailleurs(e) } else { stele(e) });
}

/// Une galerie creusee : sa coque d'un bloc de roche (les grottes et les nappes n'y entrent pas), puis le vide.
fn galerie(q: &mut Maquette, a: [i32; 3], z: [i32; 3], roche: B) {
    for y in a[1] - 1..=z[1] + 1 {
        for k in a[2] - 1..=z[2] + 1 {
            for x in a[0] - 1..=z[0] + 1 {
                if q.case([x, y, k]).is_none() {
                    q.mets(x, y, k, roche);
                }
            }
        }
    }
    q.plein(a, z, AIR);
}

/// Un boisage : deux montants, une traverse. `long_x` : la galerie file sur x.
fn boisage(q: &mut Maquette, x: i32, y: i32, z: i32, long_x: bool, bois: w::Essence) {
    let (a, axe) = if long_x { ([0, 1], w::AXIS_Z) } else { ([1, 0], w::AXIS_X) };
    for s in [-1, 1] {
        q.plein([x + a[0] * s, y, z + a[1] * s], [x + a[0] * s, y + 1, z + a[1] * s], w::fence(bois));
    }
    for s in -1..=1 {
        q.met(x + a[0] * s, y + 2, z + a[1] * s, w::log(bois), axe);
    }
}

/// La cabane d'un puits, contre la facade : ses murs, son toit, sa porte ouverte, son enseigne.
fn cabane(q: &mut Maquette, mi: i32, y0: i32, bois: w::Essence, mur: B, texte: &'static str) {
    q.toit = TAVILLONS;
    q.bois = bois;
    q.plein([mi - 6, y0 + 1, 0], [mi + 6, y0 + 11, 13], AIR);
    q.plein([mi - 5, y0, 0], [mi + 5, y0, 12], w::planks(bois));
    q.murs([mi - 4, y0 + 1, 2], [mi + 4, y0 + 4, 12], mur);
    q.toit_z(mi - 5, mi + 5, 1, 13, y0 + 5, mur);
    q.plein([mi - 1, y0 + 1, 2], [mi + 1, y0 + 3, 2], AIR);
    q.enseigne(mi, y0 + 4, 1, texte);
    q.pend(mi, y0 + 4, 4);
    q.met(mi + 3, y0 + 1, 4, CHEST, COFFRE_OUBLI);
    meuble(q, mi - 3, y0 + 1, 4, BANC, X);
}

/// Un puits de trois sur trois et son echelle, de `haut` a `bas` ; `z` est son bord avant.
fn puits(q: &mut Maquette, mi: i32, z: i32, bas: i32, haut: i32, roche: B) {
    galerie(q, [mi - 1, bas, z], [mi + 1, haut, z + 2], roche);
    q.plein([mi - 1, bas, z + 3], [mi - 1, haut, z + 3], roche);
    echelle(q, mi - 1, z + 2, bas, haut);
}

// ---------------------------------------------------------------- la mine de sel

/// La chambre du tresor et le boyau qui y mene : l'eau salee y monte (voir `zones_du_sel`).
const BOYAU: [[i32; 3]; 2] = [[11, 2, 3], [30, 3, 4]];
const COUDE: [[i32; 3]; 2] = [[28, 2, 5], [30, 3, 7]];
const TRESOR: [[i32; 3]; 2] = [[2, 2, 1], [10, 4, 5]];

/// Ou l'eau monte, et la piece qui la fait monter quand on y entre.
pub fn zones_du_sel(v: &Village) -> ([([i32; 3], [i32; 3]); 3], ([i32; 3], [i32; 3])) {
    let p = |c: [[i32; 3]; 2]| piece(v, c[0], c[1]);
    ([p(BOYAU), p(COUDE), p(TRESOR)], p(TRESOR))
}

/// La mine de sel : la cabane, deux puits d'echelles, la galerie des cristalliers, la grande saline et son bac ; au bout
/// d'un boyau bas, la chambre ou l'eau monte.
fn mine_de_sel(g: u32) -> Rc<Maquette> {
    let (l, n, mi, y0) = (37, 47, 18, 30);
    let mut q = Maquette::new(l, 42, n);
    q.creux = y0;
    let (bois, sel) = (w::EPICEA, SEL_GEMME);
    cabane(&mut q, mi, y0, bois, w::planks(bois), "SALINE");
    puits(&mut q, mi, 7, 14, y0, sel);
    // La galerie du haut : des niches a cristaux de chaque cote.
    galerie(&mut q, [mi - 1, 14, 10], [mi + 1, 16, 35], sel);
    q.plein([mi - 1, 14, 10], [mi - 1, 16, 10], w::planks(bois));
    for z in [13, 20, 27] {
        boisage(&mut q, mi, 14, z, false, bois);
        q.pend(mi, 16, z + 1);
    }
    for (k, (s, z)) in [(-1, 17), (1, 17), (-1, 24), (1, 24)].into_iter().enumerate() {
        let (a, e) = (mi + s * 2, mi + s * 9);
        galerie(&mut q, [a.min(e), 14, z - 1], [a.max(e), 16, z + 1], sel);
        for i in 0..8 {
            if hash(i, k as i32, 3, g) % 3 == 0 {
                q.mets(a + s * i, 14 + (i % 3), z + 2, [FENTE_CRISTAL, FENTE_FUME, FENTE_FLUORITE][i as usize % 3]);
            }
        }
        match (k as u32 + g) % 4 {
            0 | 2 => q.met(e, 14, z, CHEST, COFFRE_OUBLI),
            _ => stele_de(&mut q, e, 14, z, CRISTALLIER),
        }
    }
    // Le second puits, puis la saline.
    puits(&mut q, mi, 33, 2, 14, sel);
    q.plein([mi, 13, 33], [mi + 1, 13, 35], w::planks(bois));
    galerie(&mut q, [5, 2, 9], [31, 10, 29], sel);
    galerie(&mut q, [mi - 1, 2, 30], [mi + 1, 4, 32], sel);
    // Le bac de saumure, et la passerelle.
    q.plein([7, 0, 13], [29, 0, 21], sel);
    q.plein([8, 1, 14], [28, 1, 20], WATER);
    q.plein([mi - 1, 1, 13], [mi + 1, 1, 21], w::planks(bois));
    for (x, z) in [(9, 11), (27, 11), (9, 25), (27, 25)] {
        q.plein([x - 1, 2, z - 1], [x + 1, 10, z + 1], sel);
        q.mets(x, 4, z - 1, BLOC_CRISTAL);
        q.mets(x, 7, z + 1, BLOC_CRISTAL);
    }
    for x in [13, 23] {
        q.pend(x, 10, 17);
    }
    stele_de(&mut q, 12, 2, 25, CRISTALLIER);
    stele_de(&mut q, 24, 2, 11, CRISTALLIER);
    q.met(6, 2, 28, CHEST, COFFRE_OUBLI);
    // Le boyau bas et la chambre du tresor. Une pancarte previent.
    for c in [COUDE, BOYAU, TRESOR] {
        galerie(&mut q, c[0], c[1], sel);
    }
    q.plein([28, 2, 8], [30, 3, 8], AIR);
    q.mets(31, 3, 9, BLOC_CRISTAL);
    q.mets(20, 1, 3, BLOC_CRISTAL);
    q.mets(6, 1, 3, BLOC_CRISTAL);
    q.met(3, 2, 3, CHEST, COFFRE_SEL);
    q.met(3, 2, 5, CHEST, COFFRE_OUBLI);
    Rc::new(q)
}

// ---------------------------------------------------------------- la mine d'or du col

/// La mine d'or du col : une longue galerie, ses boyaux, et des plafonds de gravier que rien ne tient plus.
fn mine_du_col(g: u32) -> Rc<Maquette> {
    let (l, n, mi, y0) = (35, 47, 17, 24);
    let mut q = Maquette::new(l, 36, n);
    q.creux = y0;
    let (bois, roche) = (w::MELEZE, b(GNEISS));
    cabane(&mut q, mi, y0, bois, w::planks(bois), "MINE D'OR");
    puits(&mut q, mi, 7, 2, y0, roche);
    galerie(&mut q, [mi - 1, 2, 10], [mi + 1, 4, 35], roche);
    q.plein([mi - 1, 2, 10], [mi - 1, 4, 10], w::planks(bois));
    let eboulis = |q: &mut Maquette, a: [i32; 2], z: [i32; 2]| q.plein([a[0], 5, a[1]], [z[0], 7, z[1]], GRAVEL);
    for z in 10..=35 {
        q.met(mi, 2, z, RAIL, 0);
    }
    for z in [12, 18, 24, 30] {
        boisage(&mut q, mi, 2, z, false, bois);
        q.met(mi, 2, z, RAIL, 0);
        // Entre deux boisages, le plafond ne tient qu'a l'habitude.
        eboulis(&mut q, [mi - 1, z + 2], [mi + 1, z + 4]);
    }
    for (k, z) in [15i32, 21, 27].into_iter().enumerate() {
        for s in [-1i32, 1] {
            let (a, e) = (mi + s * 2, mi + s * 13);
            galerie(&mut q, [a.min(e), 2, z - 1], [a.max(e), 4, z + 1], roche);
            boisage(&mut q, mi + s * 4, 2, z, true, bois);
            let c = [mi + s * 7, mi + s * 9];
            eboulis(&mut q, [c[0].min(c[1]), z - 1], [c[0].max(c[1]), z + 1]);
            for i in 3..12 {
                for (dy, dz) in [(0, 2), (1, -2), (2, 2), (1, 2)] {
                    if hash(i * 7 + dy, k as i32, dz * s, g) % 100 < 16 {
                        q.mets(mi + s * (2 + i), 2 + dy, z + dz, OR_FILON);
                    }
                }
            }
            match (k as i32 + (s + 1) / 2 + g as i32).rem_euclid(3) {
                0 => q.met(e, 2, z, CHEST, COFFRE_OUBLI),
                1 => stele_de(&mut q, e, 2, z, MINEUR_FANTOME),
                _ => q.mets(e, 4, z, COBWEB),
            }
        }
        q.pend(mi + 1, 4, z);
    }
    // La poche du filon.
    galerie(&mut q, [mi - 7, 2, 36], [mi + 7, 8, 44], roche);
    q.plein([mi - 1, 2, 35], [mi + 1, 4, 36], AIR);
    for x in mi - 7..=mi + 7 {
        for y in 2..=8 {
            if hash(x, y, 77, g) % 100 < 40 {
                q.mets(x, y, 45, if hash(x, y, 78, g) % 4 == 0 { FENTE_CRISTAL } else { OR_FILON });
            }
        }
    }
    for x in [mi - 5, mi + 5] {
        q.plein([x, 2, 40], [x, 8, 40], w::log(bois));
        q.met(x, 4, 39, LANTERN, 0);
        q.mets(x, 3, 39, w::fence(bois));
        stele_de(&mut q, x - (x - mi).signum() * 2, 2, 42, MINEUR_FANTOME);
    }
    q.met(mi, 2, 44, CHEST, COFFRE_COL);
    q.met(mi - 6, 2, 44, CHEST, COFFRE_OUBLI);
    q.mets(mi - 1, 2, 44, GOLD_BLOCK);
    q.mets(mi + 1, 2, 44, GOLD_BLOCK);
    Rc::new(q)
}

// ---------------------------------------------------------------- le chateau du reitre

const CHATEAU_Y: i32 = 5;
/// Le pont-levis : leve, il ferme la porte ; baisse, il passe la douve.
const LEVE: [[i32; 3]; 2] = [[16, CHATEAU_Y + 1, 4], [18, CHATEAU_Y + 4, 4]];
const BAISSE: [[i32; 3]; 2] = [[16, CHATEAU_Y, 1], [18, CHATEAU_Y, 4]];
/// La cloche de la porte, sur la rive.
const APPEL: [i32; 3] = [20, CHATEAU_Y + 1, 0];

/// Le pont-levis d'un chateau : la cloche qui l'appelle, ou il est leve, ou il se couche.
pub fn pont_levis(v: &Village) -> ([i32; 3], ([i32; 3], [i32; 3]), ([i32; 3], [i32; 3])) {
    (v.batis[0].pose.world(APPEL), piece(v, LEVE[0], LEVE[1]), piece(v, BAISSE[0], BAISSE[1]))
}

/// Le chateau du reitre : la douve, le pont-levis, la cour, et le donjon de quatre etages.
pub(crate) fn chateau(g: u32) -> Rc<Maquette> {
    let (l, n, y0) = (35, 41, CHATEAU_Y);
    let mut q = Maquette::new(l, 36, n);
    q.creux = y0;
    q.bois = w::CHENE_BLANC;
    q.toit = TUILE_PLATE;
    let taille = b(MOLASSE_TAILLEE);
    let mur = |x: i32, y: i32, z: i32| if hash(x, y, z, g) % 5 == 0 { b(MURAILLE_MOUSSUE) } else { b(CALCAIRE_JAUNE) };
    q.plein([0, 0, 0], [l - 1, y0, n - 1], b(PIERRE_SECHE));
    q.plein([0, y0 + 1, 0], [l - 1, 35, n - 1], AIR);
    // La douve, tout autour de l'ile.
    q.plein([1, 1, 1], [l - 2, y0 - 1, n - 2], WATER);
    q.plein([1, y0, 1], [l - 2, y0, n - 2], AIR);
    q.plein([5, 0, 5], [29, y0, 35], b(PIERRE_SECHE));
    q.plein([6, y0, 6], [28, y0, 34], COBBLE);
    let bordure = |q: &mut Maquette, a: [i32; 2], z: [i32; 2], bas: i32, haut: i32| {
        for (x, k) in (a[0]..=z[0]).flat_map(|x| (a[1]..=z[1]).map(move |k| (x, k))).filter(|(x, k)| *x == a[0] || *x == z[0] || *k == a[1] || *k == z[1]) {
            for y in bas..=haut {
                let c = mur(x, y, k);
                q.mets(x, y, k, c);
            }
            if (x + k) % 2 == 0 {
                q.mets(x, haut + 1, k, taille);
            }
        }
    };
    bordure(&mut q, [5, 5], [29, 35], y0 + 1, y0 + 8);
    // Le chemin de ronde, et les tours d'angle.
    for (x, z) in (6..=28).flat_map(|x| (6..=34).map(move |z| (x, z))).filter(|(x, z)| *x == 6 || *x == 28 || *z == 6 || *z == 34) {
        q.mets(x, y0 + 6, z, w::planks(w::CHENE_BLANC));
    }
    for (x, z) in [(3, 3), (27, 3), (3, 33), (27, 33)] {
        q.plein([x, 0, z], [x + 4, y0, z + 4], b(PIERRE_SECHE));
        bordure(&mut q, [x, z], [x + 4, z + 4], y0 + 1, y0 + 12);
        q.plein([x + 1, y0 + 1, z + 1], [x + 3, y0 + 11, z + 3], AIR);
        q.plein([x + 1, y0 + 12, z + 1], [x + 3, y0 + 12, z + 3], w::planks(w::CHENE_BLANC));
        q.mets(x + 2, y0 + 13, z + 2, GIROUETTE);
        // Du chemin de ronde, on entre dans la tour.
        let (ix, iz) = (if x < 15 { x + 4 } else { x }, if z < 15 { z + 3 } else { z + 1 });
        q.plein([x + 1, y0 + 6, z + 1], [x + 3, y0 + 6, z + 3], w::planks(w::CHENE_BLANC));
        q.plein([ix, y0 + 7, iz], [ix, y0 + 8, iz], AIR);
    }
    // La porte, et le pont leve devant.
    q.plein([15, y0 + 1, 5], [19, y0 + 9, 5], taille);
    q.plein([16, y0 + 1, 5], [18, y0 + 4, 5], AIR);
    q.plein([16, y0 + 1, 6], [18, y0 + 4, 6], AIR);
    q.plein(LEVE[0], LEVE[1], w::planks(w::CHENE_BLANC));
    q.met(APPEL[0], APPEL[1], APPEL[2], CLOCHE, 0);
    q.enseigne(17, y0 + 7, 4, "FERMÉ");
    // La cour : l'echelle du chemin de ronde, le puits, des tonneaux, la forge froide.
    echelle(&mut q, 7, 33, y0 + 1, y0 + 6);
    q.mets(7, y0 + 6, 34, taille);
    q.plein([9, y0 + 1, 12], [11, y0 + 1, 14], taille);
    q.mets(10, y0 + 1, 13, WATER);
    for (x, z) in [(25, 10), (26, 10), (26, 11), (8, 28)] {
        q.mets(x, y0 + 1, z, TARU);
    }
    meuble(&mut q, 26, y0 + 1, 15, FURNACE, MX);
    q.mets(25, y0 + 1, 18, ANVIL);
    stele_de(&mut q, 17, y0 + 1, 14, REITRE_DE_FER);
    q.met(8, y0 + 1, 26, CHEST, COFFRE_OUBLI);
    // Le donjon : quatre etages de sept blocs, une echelle, un tresor sous le toit.
    let (a, z) = ([12, 20], [22, 30]);
    bordure(&mut q, a, z, y0 + 1, y0 + 26);
    for x in [a[0], z[0]] {
        for k in [a[1], z[1]] {
            q.plein([x, y0 + 1, k], [x, y0 + 28, k], taille);
        }
    }
    q.plein([17, y0 + 1, 20], [17, y0 + 2, 20], AIR);
    for k in 0..4 {
        let y = y0 + k * 6;
        if k > 0 {
            q.plein([13, y, 21], [21, y, 29], w::planks(w::CHENE_BLANC));
        }
        for x in [12, 22] {
            q.mets(x, y + 3, 25, IRON_BARS);
        }
        q.mets(17, y + 4, 30, IRON_BARS);
        q.pend(17, y + 5, 25);
        stele_de(&mut q, 17, y + 1, 26, REITRE_DE_FER);
    }
    q.plein([13, y0 + 24, 21], [21, y0 + 24, 29], w::planks(w::CHENE_BLANC));
    // L'echelle change de coin a chaque etage : on traverse la salle.
    for (k, x) in [(0, 13), (1, 21), (2, 13), (3, 21)] {
        let y = y0 + k * 6;
        echelle(&mut q, x, 29, y + 1, y + 6);
    }
    meuble(&mut q, 15, y0 + 1, 22, TABLE_FERME, Z);
    meuble(&mut q, 15, y0 + 1, 23, CHAISE, MZ);
    q.met(20, y0 + 7, 22, CHEST, COFFRE_OUBLI);
    q.lit(14, y0 + 13, 23, X);
    q.met(17, y0 + 19, 22, CHEST, COFFRE_REITRE);
    q.mets(16, y0 + 19, 22, GOLD_BLOCK);
    q.mets(18, y0 + 19, 22, IRON_BLOCK);
    Rc::new(q)
}

// ---------------------------------------------------------------- la manufacture arretee

const HORLOGE: [i32; 3] = [16, 1, 9];
const GRILLE: [[i32; 3]; 2] = [[15, 1, 13], [17, 3, 13]];

/// La grande horloge d'une manufacture, et la grille qu'elle leve.
pub fn grande_horloge(v: &Village) -> ([i32; 3], ([i32; 3], [i32; 3])) {
    (v.batis[0].pose.world(HORLOGE), piece(v, GRILLE[0], GRILLE[1]))
}

/// La manufacture arretee : trois etages d'etablis sous de hautes fenetres, le clocheton, et la chambre forte derriere
/// sa grille, que la grande horloge commande.
pub(crate) fn manufacture(g: u32) -> Rc<Maquette> {
    let (l, n) = (33, 19);
    let mut q = Maquette::new(l, 34, n);
    q.toit = TUILE_PLATE;
    q.bois = w::EPICEA;
    let (mur, coin, sol) = (b(CREPI_BLANC), b(CALCAIRE_JAUNE_TAILLE), w::planks(w::EPICEA));
    q.plein([0, 1, 0], [l - 1, 33, n - 1], AIR);
    q.plein([1, 0, 2], [31, 0, 17], b(DALLES_GNEISS));
    q.plein([13, 0, 0], [19, 0, 1], b(DALLES_GNEISS));
    q.murs([1, 1, 2], [31, 15, 17], mur);
    for (x, z) in [(1, 2), (31, 2), (1, 17), (31, 17), (12, 2), (20, 2)] {
        q.plein([x, 1, z], [x, 15, z], coin);
    }
    for y in [5, 10, 15] {
        q.plein([2, y, 3], [30, y, 16], sol);
        q.plein([1, y, 2], [31, y, 2], coin);
    }
    // De grandes fenetres : un horloger travaille au jour.
    for y in [2, 7, 12] {
        for x in (3..30).step_by(3) {
            for z in [2, 17] {
                if !(14..=18).contains(&x) || y > 2 {
                    let casse = hash(x, y, z, g) % 4 == 0;
                    q.plein([x, y, z], [x + 1, y + 1, z], if casse { AIR } else { GLASS });
                }
            }
        }
    }
    q.toit_x(0, 32, 1, 18, 16, mur);
    // Le clocheton et son horloge arretee.
    q.plein([14, 16, 2], [18, 23, 6], mur);
    q.plein([15, 16, 3], [17, 22, 5], AIR);
    meuble(&mut q, 16, 21, 1, HORLOGE_CLOCHER, MZ);
    q.mets(16, 21, 2, coin);
    for k in 0..3 {
        q.plein([13 + k, 24 + k, 1 + k], [19 - k, 24 + k, 7 - k], b(TUILE_PLATE));
    }
    q.mets(16, 27, 4, GIROUETTE);
    q.porte(16, 1, 2, w::EPICEA, Z);
    q.enseigne(16, 4, 1, "MANUFACTURE");
    // La grande salle : l'horloge au milieu, les machines froides, les gardiens.
    meuble(&mut q, HORLOGE[0], HORLOGE[1], HORLOGE[2], GRANDE_HORLOGE, MZ);
    for x in [4, 8, 24, 28] {
        q.met(x, 1, 6, FONTE_OUVRAGEE, 0);
        q.met(x, 2, 6, FONTE_OUVRAGEE, 0);
        meuble(&mut q, x, 1, 7, ETABLI_HORLOGER, Z);
        meuble(&mut q, x, 1, 11, ETABLI_HORLOGER, Z);
    }
    stele_de(&mut q, 6, 1, 14, AUTOMATE_HORLOGER);
    stele_de(&mut q, 26, 1, 14, AUTOMATE_HORLOGER);
    // La chambre forte.
    q.murs([13, 1, 13], [19, 4, 17], b(GRANITE_NOIR));
    q.plein([14, 1, 14], [18, 4, 16], AIR);
    q.plein(GRILLE[0], GRILLE[1], IRON_BARS);
    q.met(16, 1, 16, CHEST, COFFRE_MANUFACTURE);
    q.mets(15, 1, 16, GOLD_BLOCK);
    q.met(17, 1, 16, CHEST, COFFRE_OUBLI);
    q.pend(16, 4, 15);
    // Les etages : l'echelle, des rangs d'etablis, des automates a figure.
    for (y, x) in [(0, 2), (5, 30)] {
        echelle(&mut q, x, 16, y + 1, y + 5);
        q.plein([x, y + 1, 17], [x, y + 5, 17], mur);
    }
    for y in [6, 11] {
        for x in (5..28).step_by(4) {
            for z in [5, 13] {
                meuble(&mut q, x, y, z, if hash(x, y, z, g) % 5 == 0 { AUTOMATE_FIGURE } else { ETABLI_HORLOGER }, if z == 5 { Z } else { MZ });
                meuble(&mut q, x, y, if z == 5 { 6 } else { 12 }, TABOURET, X);
            }
        }
        stele_de(&mut q, if y == 6 { 10 } else { 22 }, y, 9, AUTOMATE_HORLOGER);
        q.met(if y == 6 { 4 } else { 28 }, y, 15, CHEST, COFFRE_OUBLI);
        for x in [9, 23] {
            q.pend(x, y + 3, 9);
        }
    }
    Rc::new(q)
}

// ---------------------------------------------------------------- le Grand Hotel ferme

/// Le Grand Hotel ferme : cinq etages sous la neige, un ascenseur, une salle de bal gelee ; la suite du dernier etage
/// n'a jamais rendu sa clef.
pub(crate) fn hotel(g: u32) -> Rc<Maquette> {
    let (l, n, mi) = (37, 21, 18);
    let mut q = Maquette::new(l, 40, n);
    q.toit = TOIT_ARDOISE_NOIRE;
    q.bois = w::EPICEA;
    let (mur, coin, sol) = (b(CREPI_BLANC), b(GNEISS), w::planks(w::EPICEA));
    q.plein([0, 1, 0], [l - 1, 39, n - 1], AIR);
    q.plein([1, 0, 1], [35, 0, 19], b(MARBRE_POLI));
    q.murs([1, 1, 3], [35, 25, 19], mur);
    for (x, z) in [(1, 3), (35, 3), (1, 19), (35, 19), (12, 3), (24, 3)] {
        q.plein([x, 1, z], [x, 25, z], coin);
    }
    for k in 1..=5 {
        q.plein([2, k * 5, 4], [34, k * 5, 18], sol);
    }
    for k in 0..5 {
        let y = k * 5;
        for x in (3..35).step_by(3) {
            for z in [3, 19] {
                if x == mi && z == 3 && k == 0 {
                    continue;
                }
                q.plein([x, y + 2, z], [x, y + 3, z], if hash(x, y, z, g) % 5 == 0 { ICE } else { GLASS });
            }
            if k > 0 && x % 2 == 0 {
                q.mets(x, y + 1, 2, BALCON_FER);
                q.mets(x, y, 2, sol);
            }
        }
    }
    q.toit_x(0, 36, 2, 20, 26, mur);
    q.enseigne(mi, 4, 2, "GRAND HOTEL");
    q.porte(mi, 1, 3, w::EPICEA, Z);
    for x in [mi - 2, mi + 2] {
        q.plein([x, 1, 1], [x, 4, 1], b(MARBRE_BLANC));
    }
    q.plein([mi - 3, 5, 0], [mi + 3, 5, 2], b(MARBRE_BLANC));
    // Le hall : la reception, les malles jamais reprises, l'ascenseur.
    meuble(&mut q, mi + 3, 1, 14, RECEPTION, MZ);
    for x in [mi - 4, mi - 3] {
        meuble(&mut q, x, 1, 5, BAGAGES, Z);
    }
    meuble(&mut q, mi + 4, 1, 6, FAUTEUIL_VELOURS, MX);
    q.pend(mi, 4, 8);
    // La cage : on la prend a chaque etage, dans une niche de fer.
    for k in 0..5 {
        let y = k * 5;
        q.mets(mi, y, 16, ASCENSEUR);
        q.plein([mi, y + 1, 16], [mi, y + 3, 16], AIR);
        for x in [mi - 1, mi + 1] {
            q.plein([x, y + 1, 16], [x, y + 3, 17], FONTE_OUVRAGEE);
        }
        q.plein([mi, y + 1, 17], [mi, y + 3, 17], FONTE_OUVRAGEE);
    }
    // La salle de bal, prise dans la glace.
    q.plein([12, 1, 4], [12, 4, 18], mur);
    q.plein([12, 1, 9], [12, 3, 12], AIR);
    q.plein([2, 0, 4], [11, 0, 18], ICE);
    for (x, z) in (2..=11).flat_map(|x| (4..=18).map(move |z| (x, z))) {
        if hash(x, 9, z, g) % 9 == 0 {
            q.met(x, 1, z, SNOW_LAYER, 0);
        }
    }
    for z in [7, 15] {
        q.met(7, 4, z, LUSTRE, 0);
        meuble(&mut q, 2, 1, z, MIROIR, X);
        stele_de(&mut q, 7, 1, z, BONHOMME_HIVER);
    }
    meuble(&mut q, 4, 1, 17, PIANO, MZ);
    q.met(10, 1, 17, CHEST, COFFRE_OUBLI);
    // La salle a manger, de l'autre cote.
    q.plein([24, 1, 4], [24, 4, 18], mur);
    q.plein([24, 1, 9], [24, 3, 11], AIR);
    for x in [27, 31] {
        for z in [7, 13] {
            meuble(&mut q, x, 1, z, GUERIDON, X);
            meuble(&mut q, x - 1, 1, z, CHAISE, X);
            meuble(&mut q, x + 1, 1, z, CHAISE, MX);
        }
        q.pend(x, 4, 10);
    }
    stele_de(&mut q, 29, 1, 16, BONHOMME_HIVER);
    // Les etages : un couloir, des chambres de chaque cote.
    for k in 1..4 {
        let y = k * 5;
        for z in [8, 12] {
            q.plein([2, y + 1, z], [34, y + 4, z], mur);
        }
        for x in [7, 13, 23, 29] {
            q.plein([x, y + 1, 4], [x, y + 4, 7], mur);
            q.plein([x, y + 1, 13], [x, y + 4, 18], mur);
        }
        for (j, x) in [4i32, 10, 26, 32].into_iter().enumerate() {
            for (z, mur_z, dir) in [(5, 8, Z), (15, 12, MZ)] {
                let ouvert = hash(x, y, z, g) % 3 != 0;
                if ouvert {
                    q.plein([x, y + 1, mur_z], [x, y + 2, mur_z], AIR);
                } else {
                    q.porte(x, y + 1, mur_z, w::EPICEA, dir);
                }
                q.lit(x + 1, y + 1, z, MX);
                match (hash(x, y, z + 1, g) + j as u32) % 5 {
                    0 => q.met(x - 1, y + 1, z + 1, CHEST, COFFRE_OUBLI),
                    1 => stele_de(&mut q, x - 1, y + 1, z + 1, BONHOMME_HIVER),
                    2 => meuble(&mut q, x - 1, y + 1, z + 1, BAGAGES, X),
                    _ => q.met(x - 1, y + 1, z + 1, SNOW_LAYER, 0),
                }
            }
        }
        // Le palier devant l'ascenseur.
        q.plein([mi - 1, y + 1, 12], [mi + 1, y + 3, 12], AIR);
        q.plein([mi, y + 1, 13], [mi, y + 3, 15], AIR);
        for x in [8, 28] {
            q.pend(x, y + 4, 10);
        }
        if k == 2 {
            stele_de(&mut q, mi, y + 1, 10, BONHOMME_HIVER);
        }
    }
    // La suite.
    let y = 20;
    for x in [8, 28] {
        q.pend(x, y + 4, 9);
    }
    q.lit(6, y + 1, 10, MX);
    meuble(&mut q, 31, y + 1, 10, FAUTEUIL_VELOURS, MX);
    meuble(&mut q, 29, y + 1, 10, GUERIDON, X);
    meuble(&mut q, 34, y + 1, 14, MIROIR, MX);
    meuble(&mut q, 2, y + 1, 14, POELE, X);
    stele_de(&mut q, 10, y + 1, 9, BONHOMME_HIVER);
    stele_de(&mut q, 26, y + 1, 9, BONHOMME_HIVER);
    q.met(33, y + 1, 17, CHEST, COFFRE_HOTEL);
    q.met(3, y + 1, 17, CHEST, COFFRE_OUBLI);
    // La neige est entree par le toit.
    for (x, z) in (3..34).flat_map(|x| (5..18).map(move |z| (x, z))) {
        if hash(x, 11, z, g) % 13 == 0 && q.case([x, y + 1, z]).is_some_and(|c| c.0 == AIR) && x != mi {
            q.met(x, y + 1, z, SNOW_LAYER, (hash(x, 12, z, g) % 3) as u8);
        }
    }
    Rc::new(q)
}

// ---------------------------------------------------------------- le coeur du glacier

/// Le labyrinthe : neuf cases sur neuf, de quatre blocs.
const CASE: i32 = 4;
const COTE: i32 = 9;

/// Les murs abattus du labyrinthe : un arbre qui passe partout, puis quelques boucles.
fn dedale(g: u32) -> Vec<([i32; 2], [i32; 2])> {
    let mut vu = vec![[false; COTE as usize]; COTE as usize];
    let mut pile = vec![[COTE / 2, 0]];
    let mut ouvert = Vec::new();
    vu[0][(COTE / 2) as usize] = true;
    let mut k = 0;
    while let Some(&c) = pile.last() {
        k += 1;
        let mut voisins: Vec<[i32; 2]> = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().map(|d| [c[0] + d[0], c[1] + d[1]]).filter(|v| (0..COTE).contains(&v[0]) && (0..COTE).contains(&v[1]) && !vu[v[1] as usize][v[0] as usize]).collect();
        if voisins.is_empty() {
            pile.pop();
            continue;
        }
        let v = voisins.swap_remove(hash(k, c[0], c[1], g) as usize % voisins.len());
        vu[v[1] as usize][v[0] as usize] = true;
        ouvert.push((c, v));
        pile.push(v);
    }
    for i in 0..9 {
        let c = [(hash(i, 1, 1, g) % (COTE as u32 - 1)) as i32, (hash(i, 1, 2, g) % COTE as u32) as i32];
        ouvert.push((c, [c[0] + 1, c[1]]));
    }
    ouvert
}

/// Le coeur du glacier : un puits dans la glace, un labyrinthe bleu, et au bout la salle ou la glace luit. Le froid y
/// mord ; une flamme rechauffe.
fn coeur(g: u32) -> Rc<Maquette> {
    let (l, y0) = (COTE * CASE + 5, 24);
    let mut q = Maquette::new(l, 30, l + 8);
    q.creux = y0;
    let (bleue, tassee) = (GLACE_GLACIER, ASSHUKU);
    let mi = l / 2;
    // La bouche : une planche, trois piquets, une corde.
    q.plein([mi - 2, y0 + 1, 1], [mi + 2, y0 + 5, 7], AIR);
    q.plein([mi - 2, y0, 2], [mi + 2, y0, 6], SNOW_BLOCK);
    for (x, z) in [(mi - 2, 2), (mi + 2, 2), (mi + 2, 6), (mi - 2, 6)] {
        q.plein([x, y0 + 1, z], [x, y0 + 2, z], w::fence(w::EPICEA));
        q.met(x, y0 + 3, z, LANTERN, 0);
    }
    puits(&mut q, mi, 3, 2, y0, bleue);
    // La galerie d'entree, puis le labyrinthe.
    let o = [2, 9];
    galerie(&mut q, [mi - 1, 2, 6], [mi + 1, 4, o[1]], bleue);
    q.plein([mi - 1, 2, 6], [mi - 1, 4, 6], bleue);
    let dans = |c: [i32; 2]| [o[0] + c[0] * CASE, o[1] + c[1] * CASE];
    for (x, z) in (0..COTE).flat_map(|x| (0..COTE).map(move |z| (x, z))) {
        let p = dans([x, z]);
        galerie(&mut q, [p[0], 2, p[1]], [p[0] + 2, 4, p[1] + 2], if hash(x, 5, z, g) % 3 == 0 { tassee } else { bleue });
    }
    for (a, z) in dedale(g) {
        let (p, r) = (dans([a[0].min(z[0]), a[1].min(z[1])]), dans([a[0].max(z[0]), a[1].max(z[1])]));
        q.plein([p[0], 2, p[1]], [r[0] + 2, 4, r[1] + 2], AIR);
    }
    let entree = dans([COTE / 2, 0]);
    q.plein([entree[0], 2, o[1] - 1], [entree[0] + 2, 4, o[1]], AIR);
    // Des lueurs dans la glace, des steles et des coffres dans les culs-de-sac.
    for (x, z) in (0..COTE).flat_map(|x| (0..COTE).map(move |z| (x, z))) {
        let p = dans([x, z]);
        let t = hash(x, 6, z, g) % 12;
        if t < 3 {
            q.mets(p[0] + 1, 1, p[1] + 1, BLOC_CRISTAL);
        }
        match t {
            4 if z > 1 => stele_de(&mut q, p[0] + 1, 2, p[1] + 1, CRISTALLIER),
            5 if z > 1 => q.met(p[0] + 1, 2, p[1] + 1, CHEST, COFFRE_OUBLI),
            _ => {}
        }
    }
    // Le coeur : au fond, haut, lumineux.
    let c = dans([COTE / 2 - 1, COTE - 3]);
    galerie(&mut q, [c[0], 2, c[1]], [c[0] + 10, 10, c[1] + 10], bleue);
    q.plein([c[0], 2, c[1]], [c[0] + 10, 10, c[1] + 10], AIR);
    q.plein([c[0], 1, c[1]], [c[0] + 10, 1, c[1] + 10], ICE);
    for (x, z) in [(1, 1), (9, 1), (1, 9), (9, 9)] {
        let h = 4 + (hash(x, 8, z, g) % 5) as i32;
        q.plein([c[0] + x, 2, c[1] + z], [c[0] + x, h, c[1] + z], bleue);
        q.mets(c[0] + x, h + 1, c[1] + z, BLOC_CRISTAL);
    }
    stele_de(&mut q, c[0] + 3, 2, c[1] + 4, CRISTALLIER);
    stele_de(&mut q, c[0] + 7, 2, c[1] + 4, CRISTALLIER);
    q.mets(c[0] + 5, 1, c[1] + 5, BLOC_CRISTAL);
    q.met(c[0] + 5, 2, c[1] + 9, CHEST, COFFRE_COEUR);
    q.mets(c[0] + 4, 2, c[1] + 9, BLOC_CRISTAL);
    q.mets(c[0] + 6, 2, c[1] + 9, BLOC_CRISTAL);
    Rc::new(q)
}

// ---------------------------------------------------------------- l'antre du dragon

const NID: [i32; 3] = [14, 1, 13];

/// L'antre du dragon du Pilate : un cirque de rochers ouvert sur le ciel, un surplomb au fond, des os et de l'or.
pub(crate) fn antre_bati(g: u32) -> Rc<Maquette> {
    let n = 29;
    let mut q = Maquette::new(n, 13, n);
    let roche = |x: i32, y: i32, z: i32| match hash(x / 2, y / 2, z / 2, g) % 5 {
        0 => b(CALCAIRE),
        1 => COBBLE,
        _ => STONE,
    };
    for (x, z) in (0..n).flat_map(|x| (0..n).map(move |z| (x, z))) {
        let d = (((x - 14) as f32).powi(2) + ((z - 14) as f32).powi(2)).sqrt();
        if d > 14.2 {
            continue;
        }
        let sol = if hash(x, 1, z, g) % 5 == 0 { GRAVEL } else { STONE };
        q.mets(x, 0, z, sol);
        for y in 1..13 {
            q.mets(x, y, z, AIR);
        }
        // La couronne ; une breche devant.
        if d > 10.6 && !(z < 8 && (x - 14).abs() < 4) {
            let haut = 3 + (hash(x / 3, 2, z / 3, g) % 4) as i32 + if z > 20 { 3 } else { 0 } - if d > 13.0 { 2 } else { 0 };
            for y in 1..=haut {
                let r = roche(x, y, z);
                q.mets(x, y, z, r);
            }
        }
        // Le surplomb.
        if z > 20 && d <= 10.8 {
            q.mets(x, 8, z, STONE);
            q.mets(x, 9, z, b(CALCAIRE));
        }
    }
    // Le tresor, sous le surplomb, et ce qui reste des chevaliers.
    q.met(14, 1, 23, CHEST, COFFRE_DRAGON);
    for (x, z) in [(12, 23), (16, 22), (13, 22), (17, 23)] {
        q.mets(x, 1, z, if x % 2 == 0 { GOLD_BLOCK } else { BONE_BLOCK });
    }
    for k in 0..9 {
        let (x, z) = (6 + (hash(k, 4, 0, g) % 17) as i32, 7 + (hash(k, 5, 0, g) % 13) as i32);
        if (x - NID[0]).abs().max((z - NID[2]).abs()) > 3 && q.case([x, 1, z]).is_some_and(|c| c.0 == AIR) {
            q.mets(x, 1, z, BONE_BLOCK);
        }
    }
    Rc::new(q)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::betes::gardien;
    use crate::terre::SUISSE;


    /// Chaque donjon a son tresor, ses gardiens (ou son dragon), et rien n'y manque de texture.
    #[test]
    fn chaque_donjon_a_son_coffre_et_ses_gardiens() {
        let coffres = [COFFRE_SEL, COFFRE_COL, COFFRE_REITRE, COFFRE_MANUFACTURE, COFFRE_HOTEL, COFFRE_COEUR, COFFRE_DRAGON];
        for g in 0..6u32 {
            for ((mot, q), c) in maquettes(g * 977 + 3).into_iter().zip(coffres) {
                assert_eq!(q.cases.iter().flatten().filter(|x| x.0 == CHEST && x.1 == c).count(), 1, "{mot}");
                let steles: Vec<_> = q.cases.iter().flatten().filter(|c| c.0 == SPAWNER).map(|c| gardien(SUISSE, c.1).unwrap_or_else(|| panic!("{mot} : une stele sans gardien"))).collect();
                assert!(steles.len() >= 3 || mot == "antre_du_dragon", "{mot} : {}", steles.len());
                assert!(steles.iter().all(|e| crate::mobs::hostile(*e)), "{mot}");
                assert!(super::super::coffres::table(c).is_some());
            }
        }
    }

    /// On va a pied de la facade au tresor, echelles comprises ; ce qui s'ouvre (pont-levis, grille) est tenu pour ouvert.
    #[test]
    fn on_atteint_chaque_tresor() {
        let coffres = [COFFRE_SEL, COFFRE_COL, COFFRE_REITRE, COFFRE_MANUFACTURE, COFFRE_HOTEL, COFFRE_COEUR, COFFRE_DRAGON];
        for g in [3u32, 980, 5011, 77_777] {
            for (i, (mot, q)) in maquettes(g).into_iter().enumerate() {
                let mut q = (*q).clone();
                if i == REITRE {
                    q.plein(LEVE[0], LEVE[1], AIR);
                    q.plein(BAISSE[0], BAISSE[1], w::planks(w::EPICEA));
                }
                if i == MANUFACTURE {
                    q.plein(GRILLE[0], GRILLE[1], AIR);
                }
                let y0 = q.creux;
                // Hors de la maquette : l'air au-dessus du sol.
                let case = |p: [i32; 3]| q.case(p).map_or(if p[1] > y0 { AIR } else { STONE }, |c| c.0);
                let passe = |p: [i32; 3]| {
                    let c = case(p);
                    !solid(c, 0) || w::is_door(c) || c == ROPE_LADDER
                };
                let tient = |p: [i32; 3]| case(p) == ROPE_LADDER || case(p) == WATER || !passe([p[0], p[1] - 1, p[2]]) || case([p[0], p[1] - 1, p[2]]) == ROPE_LADDER;
                let debut = [q.dim[0] / 2, y0 + 1, 0];
                let but = (0..q.cases.len()).find(|k| q.cases[*k].is_some_and(|c| c.0 == CHEST && c.1 == coffres[i])).map(|k| {
                    let k = k as i32;
                    [k % q.dim[0], k / q.dim[0] / q.dim[2], k / q.dim[0] % q.dim[2]]
                }).unwrap();
                let mut vus = std::collections::HashSet::from([debut]);
                let mut file = std::collections::VecDeque::from([debut]);
                while let Some(p) = file.pop_front() {
                    let mut suite = Vec::new();
                    for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                        for h in [1, 0, -1, -2, -3] {
                            suite.push([p[0] + d[0], p[1] + h, p[2] + d[1]]);
                        }
                    }
                    if case(p) == ROPE_LADDER || case(p) == WATER {
                        suite.extend([[p[0], p[1] + 1, p[2]], [p[0], p[1] - 1, p[2]]]);
                    }
                    if case([p[0], p[1] - 1, p[2]]) == ROPE_LADDER {
                        suite.push([p[0], p[1] - 1, p[2]]);
                    }
                    if case([p[0], p[1] - 1, p[2]]) == ASCENSEUR {
                        suite.extend([[p[0], p[1] + 5, p[2]], [p[0], p[1] - 5, p[2]]]);
                    }
                    for s in suite {
                        let dans = (0..q.dim[0]).contains(&s[0]) && (0..q.dim[2]).contains(&s[2]) && (0..q.dim[1]).contains(&s[1]);
                        // On ne descend pas a travers un mur : les cases entre les deux hauteurs sont libres.
                        let descente = (s[1]..=p[1]).all(|y| passe([s[0], y, s[2]]) || y > s[1] + 1 && s[0] == p[0]);
                        if dans && passe(s) && passe([s[0], s[1] + 1, s[2]]) && tient(s) && descente && vus.insert(s) {
                            file.push_back(s);
                        }
                    }
                }
                let pres = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| vus.contains(&[but[0] + d[0], but[1], but[2] + d[1]]));
                assert!(pres, "{mot} (graine {g}) : le tresor {but:?} est hors d'atteinte ({} cases vues, {:?})", vus.len(), (0..q.dim[1]).map(|y| (y, vus.iter().filter(|c| c[1] == y).count())).filter(|c| c.1 > 0).collect::<Vec<_>>());
            }
        }
    }

    /// Chacun se trouve a moins de douze mille blocs du depart, et rien d'autre n'est bati sur lui.
    #[test]
    fn chaque_donjon_se_trouve() {
        let seed = crate::terre::graine(Seed::current(2026), SUISSE);
        for d in DONJONS {
            let p = chercher(seed, d.mot, 0, 0, 12_800).unwrap_or_else(|| panic!("{} introuvable", d.mot));
            let v = ici(seed, DONJONS.iter().position(|x| x.mot == d.mot).unwrap(), p[0], p[2]).expect("il est la");
            assert!(libre(seed, &v));
            println!("{:22} {p:?}", d.mot);
        }
    }
}
