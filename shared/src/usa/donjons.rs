//! Les donjons des USA (lot H10) : la ville fantome et sa banque, la mine d'or, le galion des noyes, et le tunnel de
//! John Henry. Comme les petits lieux (`haltes`), chacun est un village a ses propres cases, plus larges. Les deux
//! derniers, le metro abandonne et la tour vide, se batissent dans la grande ville (`cite`).
//!
//! Ce qui les garde tient dans des steles maudites : leur meta est le rang de la creature (`gardien`).
use super::betes;
use super::bourgs::{echelle, meuble};
use super::contrees::*;
use super::villages::*;
use crate::apport::*;
use crate::blocks::*;
use crate::gen::Seed;
use crate::haichi::{potential, Placed, Set, Spread, Template};
use crate::haltes::Terrain;
use crate::hinagata::transform;
use crate::ishi::{self, *};
use crate::mobs::Espece;
use crate::trade::profession_of_site;
use crate::util::hash;
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Les coffres des donjons (voir `gen::chest_loot`).
pub const COFFRE_BANQUE: u8 = 31;
pub const COFFRE_OR: u8 = 32;
pub const COFFRE_METRO: u8 = 33;
pub const COFFRE_TOUR: u8 = 34;
pub const COFFRE_PIRATE: u8 = 35;
pub const COFFRE_TUNNEL: u8 = 36;

pub use crate::betes::stele;

#[derive(Clone, Copy, PartialEq)]
enum Pose {
    /// Un village entier (voir `Chantier`).
    Ville,
    /// Il descend sous le sol.
    Sous,
    /// Au fond de la mer.
    Fond,
}

pub struct Donjon {
    /// Le mot de la commande /localiser.
    pub mot: &'static str,
    pub sorte: Sorte,
    pose: Pose,
    batir: fn(u32) -> Rc<Maquette>,
}

/// On en ajoute a la fin.
pub static DONJONS: &[Donjon] = &[
    Donjon { mot: "ville_fantome", sorte: ville_de("Ville fantôme", &[SONORA, VALLEE_BRULANTE, GRAND_BASSIN, DESERT_DE_SEL, GYPSE_BLANC, BADLANDS], fantome), pose: Pose::Ville, batir: |g| banque(g) },
    Donjon { mot: "mine_d_or", sorte: lieu("Mine d'or", &[SEQUOIAS, GRANITE, COLLINES_DOREES, VALLEE_CENTRALE, SOMMETS, ALPINE]), pose: Pose::Sous, batir: mine },
    Donjon { mot: "galion_des_noyes", sorte: lieu("Galion des noyés", &[GOLFE]), pose: Pose::Fond, batir: galion },
    Donjon { mot: "tunnel_de_john_henry", sorte: lieu("Tunnel de John Henry", &[FUMANTES, CORNOUILLERS, BLANCHES]), pose: Pose::Sous, batir: tunnel },
];

/// Une case tous les trente-huit chunks : un donjon se cherche.
const CASES: Set = Set { name: "donjons des USA", spacing: 38, separation: 12, salt: 0x0A5A_1849, spread: Spread::Linear, frequency: 1.0, exclusion: None };
const PORTEE: i32 = 96;

thread_local! {
    static VUS: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Village>>>> = RefCell::default();
}

fn poser(seed: Seed, d: &'static Donjon, x: i32, z: i32, g: u32) -> Option<Village> {
    let mer = seed.sea();
    let col = |x: i32, z: i32| super::relief::colonne(seed, x, z);
    if d.pose == Pose::Ville {
        // Un sol sec, sans grande pente.
        let hs: Vec<i32> = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).map(|(a, b)| col(x + a * 24, z + b * 24)).map(|c| if c.riviere { 0 } else { c.h }).collect();
        let (bas, haut) = (*hs.iter().min()?, *hs.iter().max()?);
        if bas <= mer + 1 || haut - bas > 18 {
            return None;
        }
        return Some(super::villages::batir(seed, &d.sorte, x, z));
    }
    let q = (d.batir)(g);
    // Sous terre, il faut une colline du bon cote : on essaie les quatre sens.
    let n = if d.pose == Pose::Sous { 4 } else { 1 };
    let col = |x: i32, z: i32| {
        let c = super::relief::colonne(seed, x, z);
        Terrain { h: c.h, eau: c.eau, riviere: c.riviere }
    };
    (0..n).find_map(|k| tourne(mer, &col, d, x, z, g, &q, ((g >> 5) + k & 3) as u8))
}

/// La mine d'or sur un autre sol que celui de ce pays (la Terre) : sous une colline, dans un des quatre sens.
pub(crate) fn mine_sur(mer: i32, col: &dyn Fn(i32, i32) -> Terrain, x: i32, z: i32, g: u32) -> Option<Village> {
    let d = &DONJONS[1];
    let q = (d.batir)(g);
    (0..4).find_map(|k| tourne(mer, col, d, x, z, g, &q, ((g >> 5) + k & 3) as u8))
}

/// Les colonnes au-dessus de la salle du marteau, qui monte jusqu'a fleur de sol : la colline doit la couvrir.
const VOUTE: [[i32; 2]; 9] = [[1, 58], [15, 58], [29, 58], [1, 70], [15, 70], [29, 70], [1, 83], [15, 83], [29, 83]];

#[allow(clippy::too_many_arguments)]
fn tourne(mer: i32, col: &dyn Fn(i32, i32) -> Terrain, d: &'static Donjon, x: i32, z: i32, g: u32, q: &Rc<Maquette>, tour: u8) -> Option<Village> {
    let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
    let r = [x - l / 2, z - p / 2, x - l / 2 + l - 1, z - p / 2 + p - 1];
    let sols: Vec<_> = (0..=4).flat_map(|a| (0..=4).map(move |b| (a, b))).map(|(a, b)| col(r[0] + (l - 1) * a / 4, r[1] + (p - 1) * b / 4)).collect();
    let (bas, haut) = (sols.iter().map(|c| c.h).min()?, sols.iter().map(|c| c.h).max()?);
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, tour);
    let y = match d.pose {
        Pose::Fond => {
            if haut > mer - 13 {
                return None;
            }
            bas.max(3)
        }
        _ => {
            // Le sol ne descend nulle part sous le plafond des galeries ; la facade donne la hauteur de l'entree.
            let f = q.facade();
            let o = [r[0] - t[0].min(0), r[1] - t[2].min(0)];
            let m = transform([f[0], 0, f[1]], 0, tour);
            let e = col(o[0] + m[0], o[1] + m[2]);
            if e.h <= mer + 1 || e.riviere || bas < e.h - 10 || haut - e.h > 34 || sols.iter().any(|c| c.h < c.eau) {
                return None;
            }
            let couvert = |c: &[i32; 2]| {
                let m = transform([c[0], 0, c[1]], 0, tour);
                col(o[0] + m[0], o[1] + m[2]).h >= e.h + 2
            };
            if d.mot == "tunnel_de_john_henry" && !VOUTE.iter().all(couvert) {
                return None;
            }
            e.h
        }
    };
    let origin = [r[0] - t[0].min(0), y - q.creux, r[1] - t[2].min(0)];
    if origin[1] < 8 || origin[1] + hi[1] >= crate::chunk::H as i32 - 2 {
        return None;
    }
    let pose = Placed { t: 0, origin, rot: tour, lo: [r[0], origin[1], r[1]], hi: [r[2], origin[1] + hi[1], r[3]], depth: 0, seed: g };
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: false }, maquette: q.clone() };
    Some(Village { sorte: &d.sorte, site: [x, y, z], batis: vec![bati], rues: vec![], lampes: vec![] })
}

/// Rien d'autre n'est bati la.
fn libre(seed: Seed, v: &Village) -> bool {
    v.batis.iter().all(|b| {
        let r = [b.pose.lo[0] - 8, b.pose.lo[2] - 8, b.pose.hi[0] + 8, b.pose.hi[2] + 8];
        let touche = |o: &Rc<Village>| o.batis.iter().any(|o| o.pose.lo[0] <= r[2] && o.pose.hi[0] >= r[0] && o.pose.lo[2] <= r[3] && o.pose.hi[2] >= r[1]);
        !super::voies::pres(seed, r) && !villes(seed, r[0], r[1], r[2], r[3]).iter().any(touche) && !super::haltes::autour(seed, r[0], r[1], r[2], r[3]).iter().any(touche)
    }) && super::merveilles::autour(seed, v.site[0] - 30, v.site[2] - 30, v.site[0] + 30, v.site[2] + 30).is_empty()
}

fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
    if let Some(v) = VUS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let (cx, cz) = potential(seed.n, &CASES, gx * CASES.spacing, gz * CASES.spacing);
    let g = hash(cx, 0x7D1, cz, seed.n);
    // Le point de la case, puis huit autres a l'entour.
    let v = (0..9i32).find_map(|k| {
        let (a, b) = if k == 0 { (0, 0) } else { [(3, 0), (-3, 0), (0, 3), (0, -3), (3, 3), (-3, 3), (3, -3), (-3, -3)][k as usize - 1] };
        let (x, z) = ((cx + a) * 16 + 8, (cz + b) * 16 + 8);
        let (_, p) = super::colonne(seed, x, z);
        let d = DONJONS.iter().find(|d| d.sorte.contrees.contains(&p))?;
        poser(seed, d, x, z, g >> 3).filter(|v| libre(seed, v))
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
    let (pas, m) = (CASES.spacing * 16, PORTEE + 48);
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

/// La salle ou dort la machine du tunnel de John Henry, s'il est pres d'ici : son milieu, au sol.
pub fn salle_du_marteau(seed: Seed, x: i32, z: i32) -> Option<[i32; 3]> {
    let v = autour(seed, x, z, x, z).into_iter().find(|v| std::ptr::eq(v.sorte, &DONJONS[3].sorte))?;
    Some(v.batis[0].pose.world(SALLE))
}

/// Les planches de relecture et les essais : chaque donjon d'un seul batiment, et les deux de la grande ville.
pub fn maquettes(g: u32) -> Vec<(&'static str, Rc<Maquette>)> {
    DONJONS.iter().map(|d| (d.mot, (d.batir)(g))).chain([("metro_abandonne", metro_abandonne(g))]).collect()
}

// ---------------------------------------------------------------- les lieux

fn b(f: usize) -> B {
    ishi::block(f)
}

fn stele_de(q: &mut Maquette, x: i32, y: i32, z: i32, e: Espece) {
    q.met(x, y, z, SPAWNER, stele(e));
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

/// Ce que les annees ont fait d'un batiment : les vitres cassees, les planches tombees, les lits et les etals partis.
fn ruine(q: &Rc<Maquette>, g: u32) -> Rc<Maquette> {
    let [l, h, p] = q.dim;
    let mut n = Maquette::new(l, h, p);
    (n.cases, n.textes, n.toit, n.creux) = (q.cases.clone(), q.textes.clone(), q.toit, q.creux);
    for y in 0..h {
        for z in 0..p {
            for x in 0..l {
                let Some((c, m)) = q.case([x, y, z]) else { continue };
                let t = hash(x + l * y, 0x7D3, z, g) % 100;
                let neuf = match c {
                    AIR if y > 0 && t < 2 && q.case([x, y + 1, z]).is_some_and(|c| c.0 != AIR) => (COBWEB, 0),
                    AIR => (AIR, 0),
                    LIT | LANTERN | LAMPE_PETROLE => (AIR, 0),
                    GLASS if t < 70 => (AIR, 0),
                    CHEST if t < 55 => (AIR, 0),
                    CHEST => (CHEST, COFFRE),
                    // L'enclume, trop lourde, y est restee.
                    c if c != ANVIL && profession_of_site(c).is_some() => (AIR, 0),
                    // Rien ne manque au sol ni aux murs du bas : on n'y tombe pas, rien ne flotte.
                    c if y >= 3 && t < 7 && q.case([x, y + 1, z]).is_none_or(|c| c.0 == AIR) && c != CHEST => (AIR, 0),
                    _ => (c, m),
                };
                n.met(x, y, z, neuf.0, neuf.1);
            }
        }
    }
    Rc::new(n)
}

/// La banque de la ville fantome : la chambre forte sous terre, et ceux qui la gardent.
fn banque(g: u32) -> Rc<Maquette> {
    let mut q = Maquette::new(13, 17, 15);
    q.creux = 9;
    let (mur, coin, sol) = (b(BRIQUE_ROUGE), b(CALCAIRE_TAILLE), b(CALCAIRE_TAILLE));
    let y0 = 9;
    q.plein([0, y0 + 1, 0], [12, 16, 14], AIR);
    q.plein([0, y0, 0], [12, y0, 14], sol);
    q.murs([1, y0 + 1, 2], [11, y0 + 5, 13], mur);
    for (x, z) in [(1, 2), (11, 2), (1, 13), (11, 13)] {
        q.plein([x, y0 + 1, z], [x, y0 + 6, z], coin);
    }
    for x in 1..=11 {
        for z in 2..=13 {
            if hash(x, 1, z, g) % 6 != 0 {
                q.mets(x, y0 + 6, z, w::planks(w::PONDEROSA));
            }
        }
    }
    q.plein([5, y0 + 1, 2], [7, y0 + 3, 2], AIR);
    q.enseigne(6, y0 + 5, 1, "BANK");
    for x in [3, 9] {
        q.plein([x, y0 + 2, 2], [x, y0 + 3, 2], IRON_BARS);
    }
    // Les guichets, renverses d'un cote.
    q.plein([2, y0 + 1, 7], [8, y0 + 1, 7], w::planks(w::HICKORY));
    q.plein([2, y0 + 2, 7], [6, y0 + 3, 7], IRON_BARS);
    q.mets(10, y0 + 1, 8, COBWEB);
    q.mets(2, y0 + 5, 12, COBWEB);
    stele_de(&mut q, 4, y0 + 1, 10, betes::HORS_LA_LOI);
    // La chambre forte, sous le plancher : une trappe, une echelle, des murs de fer et deux gardes.
    galerie(&mut q, [2, 1, 3], [10, 4, 12], sol);
    q.murs([1, 0, 2], [11, 5, 13], IRON_BLOCK);
    q.plein([1, 0, 2], [11, 0, 13], b(GRANITE_NOIR));
    q.plein([10, 1, 12], [10, y0, 12], AIR);
    q.plein([10, 1, 13], [10, y0, 13], b(GRANITE_NOIR));
    echelle(&mut q, 10, 12, 1, y0);
    q.plein([2, 1, 8], [7, 3, 8], IRON_BARS);
    q.plein([8, 1, 8], [9, 1, 8], AIR);
    for x in [2, 4, 6] {
        q.met(x, 1, 4, CHEST, if x == 4 { COFFRE_BANQUE } else { COFFRE });
    }
    q.mets(3, 1, 3, GOLD_BLOCK);
    q.mets(5, 1, 3, IRON_BLOCK);
    q.mets(7, 1, 3, GOLD_BLOCK);
    stele_de(&mut q, 5, 1, 6, betes::HORS_LA_LOI);
    q.mets(9, 4, 4, COBWEB);
    q.pend(6, 4, 10);
    Rc::new(q)
}

/// La vieille mine de la ville fantome : le chevalement casse, le puits, une galerie et ses wagonnets.
fn vieux_puits(g: u32) -> Rc<Maquette> {
    let mut q = Maquette::new(15, 30, 23);
    q.creux = 16;
    let (y0, bois, roche) = (16, w::PONDEROSA, b(GRANITE_GRIS));
    q.plein([2, y0 + 1, 0], [12, 29, 12], AIR);
    q.plein([2, y0, 0], [12, y0, 12], w::planks(bois));
    for y in 1..=11 {
        let d = 4 - y / 4;
        for (k, (sx, sz)) in [(-1, -1), (1, -1), (-1, 1), (1, 1)].into_iter().enumerate() {
            if k != 1 || y < 6 {
                q.mets(7 + sx * d, y0 + y, 6 + sz * d, w::log(bois));
            }
        }
    }
    q.plein([6, y0 + 12, 5], [8, y0 + 12, 7], w::planks(bois));
    // Le puits et son echelle ; la galerie file vers le fond.
    galerie(&mut q, [6, 1, 5], [8, y0 - 1, 7], roche);
    q.plein([6, y0, 5], [8, y0, 7], AIR);
    q.plein([7, 1, 8], [7, y0, 8], roche);
    echelle(&mut q, 7, 7, 1, y0);
    galerie(&mut q, [6, 1, 9], [8, 3, 20], roche);
    q.plein([6, 1, 8], [8, 3, 8], AIR);
    q.plein([7, 1, 8], [7, 3, 8], roche);
    for z in 8..=20 {
        q.met(6, 1, z, RAIL, 0);
    }
    galerie(&mut q, [1, 1, 14], [13, 3, 16], roche);
    q.met(6, 1, 15, RAIL, 0);
    for z in [10, 18] {
        boisage(&mut q, 7, 1, z, false, bois);
    }
    for x in [3, 11] {
        boisage(&mut q, x, 1, 15, true, bois);
    }
    q.met(1, 1, 15, CHEST, super::grottes::COFFRE_MINE);
    q.met(13, 1, 15, CHEST, super::grottes::COFFRE_MINE);
    stele_de(&mut q, 8, 1, 20, betes::MINEUR_FANTOME);
    for k in 0..6 {
        q.mets(1 + (hash(k, 2, 1, g) % 13) as i32, 3, 14 + (hash(k, 2, 2, g) % 3) as i32, COBWEB);
    }
    Rc::new(q)
}

/// La ville fantome : une ville du Far West, morte. Ni lits, ni postes, ni lumieres ; la banque et la mine se gardent.
fn fantome(c: &mut Chantier) {
    let g = c.graine;
    let mut lots: Vec<Rc<Maquette>> = super::bourgs::lots_du_far_west(g).iter().enumerate().map(|(k, q)| ruine(q, g >> k)).collect();
    // Le saloon a encore ses habitues.
    let mut s = Rc::try_unwrap(lots.remove(0)).ok().unwrap();
    let mi = s.dim[0] / 2;
    let milieu = s.dim[2] / 2;
    stele_de(&mut s, mi, 1, milieu, betes::HORS_LA_LOI);
    lots.insert(0, Rc::new(s));
    lots.insert(1, banque(g));
    lots.truncate(9);
    let place = ruine(&super::bourgs::place_du_far_west(g), g >> 9);
    let croix = [vec![vieux_puits(g)], vec![ruine(&Rc::new(chateau_d_eau()), g >> 3)], vec![ruine(&Rc::new(maison_de_terre()), g >> 4)], vec![ruine(&Rc::new(maison_de_terre()), g >> 6)]];
    deux_rues(c, place, lots, croix);
    c.v.lampes.clear();
}

/// La mine d'or : la cabane du puits, sa cage, deux etages de galeries ; tout en bas, la chambre du filon.
fn mine(g: u32) -> Rc<Maquette> {
    let n = 43;
    let mut q = Maquette::new(n, 46, n);
    q.creux = 34;
    let (y0, bois, roche) = (34, w::PONDEROSA, b(GRANITE_GRIS));
    let mi = n / 2;
    // La cabane, a fleur de sol, contre la facade.
    q.plein([mi - 6, y0 + 1, 0], [mi + 6, 45, 13], AIR);
    q.plein([mi - 5, y0, 0], [mi + 5, y0, 12], w::planks(bois));
    q.murs([mi - 4, y0 + 1, 2], [mi + 4, y0 + 4, 12], w::planks(bois));
    q.toit_z(mi - 5, mi + 5, 1, 13, y0 + 5, w::planks(bois));
    q.plein([mi - 1, y0 + 1, 2], [mi + 1, y0 + 3, 2], AIR);
    q.enseigne(mi, y0 + 4, 1, "GOLD MINE - KEEP OUT");
    q.met(mi + 3, y0 + 1, 4, CHEST, super::grottes::COFFRE_MINE);
    q.mets(mi - 3, y0 + 1, 4, TARU);
    meuble(&mut q, mi - 3, y0 + 1, 10, FURNACE, X);
    q.pend(mi, y0 + 4, 4);
    // Le puits : la cage (trois paliers l'un sous l'autre), et l'echelle de secours.
    galerie(&mut q, [mi - 1, 2, 7], [mi + 1, y0 - 1, 9], roche);
    q.plein([mi - 1, y0, 7], [mi + 1, y0, 9], AIR);
    q.plein([mi - 1, 2, 10], [mi - 1, y0, 10], w::planks(bois));
    echelle(&mut q, mi - 1, 9, 2, y0);
    q.mets(mi, y0, 8, ASCENSEUR);
    for (niveau, fin) in [(18, false), (2, true)] {
        // Le palier de la cage.
        q.plein([mi - 1, niveau - 1, 7], [mi + 1, niveau - 1, 9], w::planks(bois));
        q.plein([mi - 1, niveau - 1, 9], [mi - 1, niveau - 1, 9], if fin { roche } else { AIR });
        if !fin {
            echelle(&mut q, mi - 1, 9, niveau - 1, niveau - 1);
        }
        q.mets(mi, niveau - 1, 8, ASCENSEUR);
        // La grande galerie, ses rails, et les boyaux de chaque cote.
        galerie(&mut q, [mi - 1, niveau, 10], [mi + 1, niveau + 2, 38], roche);
        q.plein([mi - 1, niveau, 10], [mi - 1, niveau + 2, 10], w::planks(bois));
        for z in 10..=38 {
            q.met(mi, niveau, z, RAIL, 0);
            if z % 6 == 0 {
                boisage(&mut q, mi, niveau, z, false, bois);
                q.met(mi, niveau, z, RAIL, 0);
            }
        }
        for (k, z) in [15i32, 22, 29, 36].into_iter().enumerate() {
            for s in [-1i32, 1] {
                let long = 8 + (hash(k as i32, s, niveau, g) % 9) as i32;
                let (a, e) = (mi + s * 2, mi + s * (2 + long));
                galerie(&mut q, [a.min(e), niveau, z - 1], [a.max(e), niveau + 2, z + 1], roche);
                boisage(&mut q, mi + s * 5, niveau, z, true, bois);
                // Le filon affleure dans ses murs.
                for i in 3..long {
                    for (dy, dz) in [(0, 2), (1, -2), (2, 2), (1, 2), (3, 0)] {
                        let t = hash(i * 7 + dy, k as i32 + niveau, dz * s, g) % 100;
                        if t < if fin { 22 } else { 12 } {
                            q.mets(mi + s * (2 + i), niveau + dy, z + dz, if t % 3 == 0 { GRAVIER_OR } else { GOLD_ORE });
                        }
                    }
                }
                match (k as i32 + (s + 1) / 2 + g as i32) % 4 {
                    0 => q.met(e, niveau, z, CHEST, super::grottes::COFFRE_MINE),
                    1 => stele_de(&mut q, e - s, niveau, z, betes::MINEUR_FANTOME),
                    2 => q.plein([(e - 2 * s).min(e), niveau, z - 1], [(e - 2 * s).max(e), niveau + 1, z + 1], GRAVEL),
                    _ => q.mets(e, niveau + 2, z, COBWEB),
                }
            }
        }
        for k in 0..10 {
            let z = 12 + (hash(k, niveau, 5, g) % 26) as i32;
            q.mets(mi - 1 + (k % 2) * 2, niveau + 2, z, COBWEB);
        }
        q.pend(mi, niveau + 2, 12);
    }
    // La chambre du filon, au bout du bas : l'or fait un mur, le tresor attend derriere les fantomes.
    galerie(&mut q, [mi - 8, 2, 30], [mi + 8, 10, 41], roche);
    for x in mi - 8..=mi + 8 {
        for y in 2..=10 {
            if hash(x, y, 77, g) % 100 < 38 {
                q.mets(x, y, 42, GOLD_ORE);
            }
        }
    }
    for (x, z, h) in [(mi - 5, 33, 9), (mi + 5, 33, 9), (mi - 5, 39, 9), (mi + 5, 39, 9)] {
        q.plein([x, 2, z], [x, h + 1, z], w::log(bois));
        q.met(x, 6, z - 1, LANTERN, 0);
        q.mets(x, 5, z - 1, w::fence(bois));
    }
    for z in 30..=37 {
        q.met(mi, 2, z, RAIL, 0);
    }
    stele_de(&mut q, mi - 4, 2, 36, betes::MINEUR_FANTOME);
    stele_de(&mut q, mi + 4, 2, 36, betes::MINEUR_FANTOME);
    q.met(mi, 2, 41, CHEST, COFFRE_OR);
    q.met(mi - 7, 2, 41, CHEST, super::grottes::COFFRE_MINE);
    q.mets(mi - 1, 2, 41, GOLD_BLOCK);
    q.mets(mi + 1, 2, 41, GOLD_BLOCK);
    Rc::new(q)
}

/// Le galion des noyes : la coque couchee dans la vase, ses trois ponts, la cabine du capitaine ou l'air est reste.
fn galion(g: u32) -> Rc<Maquette> {
    let (l, n, xm) = (21, 46, 10);
    let mut q = Maquette::new(l, 24, n);
    q.leger = true;
    let (chene, pont, noir) = (w::planks(CHENE), w::planks(w::PIN_LONG), w::log(CHENE));
    for z in 1..n - 1 {
        // Le flanc : rond a l'avant, droit a l'arriere.
        let t = ((z - 16) as f32 / 30.0).max((16 - z) as f32 / 16.0).clamp(0.0, 1.0);
        for y in 0..=9 {
            let large = [0.25, 0.55, 0.8, 0.95, 1.0, 1.0, 0.98, 0.94, 0.92, 0.94][y as usize];
            let d = (7.0 * (1.0 - t.powi(3) * if z < 16 { 1.0 } else { 0.35 }) * large).round() as i32;
            for x in xm - d..=xm + d {
                let bord = (x - xm).abs() == d || y == 0 || z == 1 || z == n - 2;
                let troue = bord && y > 0 && hash(x / 3, y / 2, z / 3, g) % 7 == 0;
                let pl = (y == 4 || y == 8) && hash(x, y, z, g) % 8 != 0;
                let c = if troue { WATER } else if bord { if y == 5 || y == 9 { noir } else { chene } } else if pl { pont } else { WATER };
                q.mets(x, y, z, c);
            }
            if z % 5 == 0 && y > 0 && y < 9 {
                for x in [xm - d, xm + d] {
                    q.mets(x, y, z, noir);
                }
            }
        }
    }
    // Des ecoutilles d'un pont a l'autre.
    for (y, z) in [(8, 20), (4, 12), (8, 8)] {
        q.plein([xm - 1, y, z], [xm + 1, y, z + 2], WATER);
    }
    // Le chateau arriere, et la cabine seche du capitaine.
    q.plein([xm - 5, 9, 33], [xm + 5, 9, 43], pont);
    q.murs([xm - 5, 10, 33], [xm + 5, 14, 43], chene);
    q.plein([xm - 4, 10, 34], [xm + 4, 13, 42], AIR);
    q.plein([xm - 6, 14, 32], [xm + 6, 14, 44], pont);
    for z in [33, 43] {
        for x in [xm - 5, xm + 5] {
            q.plein([x, 10, z], [x, 15, z], noir);
        }
    }
    for x in [xm - 3, xm, xm + 3] {
        q.plein([x, 11, 43], [x, 12, 43], crate::dyes::glass(4));
    }
    // Un sas de planches : on entre par une trappe, dessous.
    q.plein([xm, 9, 35], [xm, 9, 35], w::trapdoor(CHENE));
    meuble(&mut q, xm - 3, 10, 40, TABLE_FERME, Z);
    meuble(&mut q, xm - 3, 10, 39, CHAISE, Z);
    q.mets(xm + 4, 10, 42, BOOKSHELF);
    q.mets(xm + 4, 11, 42, BOOKSHELF);
    q.met(xm, 10, 42, CHEST, COFFRE_PIRATE);
    q.mets(xm - 1, 10, 42, GOLD_BLOCK);
    q.mets(xm + 1, 10, 42, GOLD_BLOCK);
    q.pend(xm, 13, 38);
    stele_de(&mut q, xm + 3, 10, 36, betes::PIRATE);
    // La cale : les barils, le second coffre, d'autres noyes.
    for (x, y, z) in [(xm - 3, 1, 18), (xm + 2, 1, 22), (xm + 3, 5, 26), (xm - 4, 5, 14), (xm - 2, 1, 27)] {
        q.mets(x, y, z, TARU);
    }
    q.met(xm, 1, 28, CHEST, COFFRE_BALEINIER);
    q.met(xm + 2, 5, 10, CHEST, COFFRE_BALEINIER);
    stele_de(&mut q, xm, 1, 20, betes::PIRATE);
    stele_de(&mut q, xm, 5, 24, betes::PIRATE);
    // Les canons sont au fond : deux souches de fonte par bord. Les mats : un debout, un couche.
    for z in [13, 19, 25] {
        for s in [-1, 1] {
            q.met(xm + s * 5, 5, z, FONTE_OUVRAGEE, 0);
            q.met(xm + s * 6, 5, z, FONTE_OUVRAGEE, 0);
        }
    }
    q.plein([xm, 1, 15], [xm, 20, 15], w::log(w::PONDEROSA));
    for x in xm - 5..=xm + 5 {
        if x != xm {
            q.met(x, 17, 15, w::log(w::PONDEROSA), w::AXIS_X);
            for y in 13..=16 {
                if hash(x, y, 3, g) % 5 > 1 {
                    q.mets(x, y, 15, crate::dyes::wool(15));
                }
            }
        }
    }
    for k in 0..9 {
        q.met(xm + 2 + k, (10 - k).max(1), 28, w::log(w::PONDEROSA), w::AXIS_X);
    }
    Rc::new(q)
}

/// Le milieu de la grande salle du tunnel, au sol, dans son repere.
const SALLE: [i32; 3] = [15, 1, 70];

/// Le tunnel de John Henry : la tranchee et ses rails, le portail de pierre, la galerie, et la salle ou la machine a
/// vapeur est restee, au bout de la voie.
fn tunnel(g: u32) -> Rc<Maquette> {
    let (l, n, mi) = (31, 86, 15);
    let mut q = Maquette::new(l, 22, n);
    q.creux = 12;
    let (y0, roche, pierre) = (12, b(GRANITE_GRIS), b(GRANITE_GRIS_TAILLE));
    // La tranchee descend d'un bloc tous les deux pas, murs taluttes de pierre, jusqu'au portail.
    for z in 0..26 {
        let sol = (y0 - (z + 1) / 2).max(0);
        for x in mi - 4..=mi + 4 {
            let mur = i32::abs(x - mi) >= 4;
            q.plein([x, sol, z], [x, sol, z], if mur { pierre } else { GRAVEL });
            if mur {
                q.plein([x, sol, z], [x, y0, z], pierre);
            } else {
                q.plein([x, sol + 1, z], [x, 21, z], AIR);
            }
        }
        // Un demi-pas au pied de chaque ressaut : on descend sans sauter.
        if z % 2 == 1 && sol > 0 {
            for x in mi - 3..=mi + 3 {
                q.mets(x, sol + 1, z - 1, AIR);
            }
        }
        if z >= 24 {
            q.met(mi, sol + 1, z, RAIL, 0);
        }
    }
    // Le portail.
    q.plein([mi - 5, 0, 26], [mi + 5, y0 + 1, 27], pierre);
    q.plein([mi - 6, y0 + 1, 26], [mi + 6, y0 + 1, 27], b(CALCAIRE_TAILLE));
    q.plein([mi - 3, 1, 26], [mi + 3, 5, 27], AIR);
    q.plein([mi - 2, 6, 26], [mi + 2, 6, 27], AIR);
    q.enseigne(mi, 9, 25, "BIG BEND TUNNEL 1870");
    // La galerie, voutee ; un boisage, une lanterne de loin en loin ; des eboulis.
    for z in 28..=58 {
        galerie(&mut q, [mi - 3, 1, z], [mi + 3, 5, z], roche);
        q.mets(mi - 3, 5, z, roche);
        q.mets(mi + 3, 5, z, roche);
        q.plein([mi - 3, 0, z], [mi + 3, 0, z], GRAVEL);
        if hash(z, 5, 5, g) % 6 != 0 {
            q.met(mi, 1, z, RAIL, 0);
        }
        if z % 7 == 0 {
            for x in [mi - 3, mi + 3] {
                q.plein([x, 1, z], [x, 4, z], w::log(CHENE));
            }
            for x in mi - 3..=mi + 3 {
                q.met(x, 5, z, w::log(CHENE), w::AXIS_X);
            }
        }
        if z % 14 == 3 {
            q.pend(mi + 2, 4, z);
        }
    }
    for k in 0..7 {
        let z = 30 + (hash(k, 6, 1, g) % 26) as i32;
        let x = if k % 2 == 0 { mi - 2 } else { mi + 2 };
        q.mets(x, 1, z, if k % 3 == 0 { TARU } else { GRAVEL });
    }
    // Deux niches d'ouvriers, avec ce qu'ils ont laisse.
    for (s, z, coffre) in [(-1, 38, super::grottes::COFFRE_MINE), (1, 50, COFFRE_TUNNEL)] {
        let (a, e) = (mi + s * 4, mi + s * 7);
        galerie(&mut q, [a.min(e), 1, z - 1], [a.max(e), 3, z + 1], roche);
        q.met(e, 1, z, CHEST, coffre);
        stele_de(&mut q, mi + s * 6, 1, z - 1, betes::MINEUR_FANTOME);
        q.pend(mi + s * 5, 3, z + 1);
    }
    // La salle de la machine : large, haute, ses piliers laisses dans la roche, la voie qui y meurt.
    galerie(&mut q, [2, 1, 59], [28, 11, 82], roche);
    q.plein([mi - 3, 1, 58], [mi + 3, 5, 59], AIR);
    for z in 59..=82 {
        for x in 2..=28 {
            q.mets(x, 0, z, if hash(x, 8, z, g) % 4 == 0 { GRAVEL } else { roche });
            // Le plafond remonte au milieu.
            let d = ((x - mi).abs() as f32 / 13.0).powi(2) + ((z - 70) as f32 / 12.0).powi(2);
            let haut = (11.5 - d * 4.5) as i32;
            for y in haut.max(5)..=11 {
                q.mets(x, y, z, roche);
            }
        }
    }
    for (x, z) in [(6, 64), (24, 64), (6, 77), (24, 77)] {
        q.plein([x, 1, z], [x + 1, 10, z + 1], pierre);
        q.met(x, 4, z - 1, LANTERN, 0);
        q.mets(x, 3, z - 1, w::fence(CHENE));
    }
    for z in 59..=64 {
        q.met(mi, 1, z, RAIL, 0);
    }
    for (x, z) in [(4, 70), (27, 72), (11, 81), (20, 81)] {
        q.mets(x, 1, z, TARU);
    }
    q.met(mi, 1, 82, CHEST, COFFRE_TUNNEL);
    Rc::new(q)
}

// ---------------------------------------------------------------- sous la grande ville, et au-dessus

/// De combien la ligne abandonnee descend sous la rue.
pub(super) const CREUX_ABANDON: i32 = 27;
/// Ou tombe son echelle dans le metro, le long de la ligne.
pub(super) const DEMI_ABANDON: i32 = 70;

/// La ligne abandonnee : une station noyee d'ombre sous le metro, ses rames rouillees, son eau ; elle file sur z. On y
/// descend par une trappe du tunnel d'en haut (son echelle, au milieu).
pub(super) fn metro_abandonne(g: u32) -> Rc<Maquette> {
    let (l, n, mi) = (15, 2 * DEMI_ABANDON + 1, DEMI_ABANDON);
    let mut q = Maquette::new(l, 18, n);
    q.creux = CREUX_ABANDON;
    let (carreau, beton, sale) = (b(CARREAUX_METRO), b(BETON), b(GRANITE_GRIS));
    let use_ = |x: i32, y: i32, z: i32| if hash(x, y, z, g) % 5 == 0 { sale } else { carreau };
    // Le tunnel, d'un bout a l'autre : de l'eau croupie par endroits, la voie rompue.
    for z in 0..n {
        galerie(&mut q, [5, 1, z], [9, 5, z], beton);
        if z == 0 || z == n - 1 {
            q.plein([4, 0, z], [10, 6, z], beton);
            continue;
        }
        q.plein([5, 0, z], [9, 0, z], GRAVEL);
        let noye = (z / 9) % 4 == 1;
        if noye {
            q.plein([5, 1, z], [9, 1, z], WATER);
        } else if hash(z, 1, 1, g) % 4 != 0 {
            q.met(7, 1, z, RAIL, 0);
        }
        if noye && (z % 9 == 0 || z % 9 == 8) {
            q.plein([5, 1, z], [9, 1, z], beton);
        }
        if z % 17 == 8 {
            q.mets(6, 5, z, COBWEB);
        }
    }
    // La station : deux quais, des piliers, des bancs, un mur effondre.
    let (a, e) = (mi - 24, mi + 24);
    for z in a..=e {
        galerie(&mut q, [1, 1, z], [13, 6, z], beton);
        for x in [0, 14] {
            for y in 1..=6 {
                q.mets(x, y, z, use_(x, y, z));
            }
            q.mets(x, 4, z, b(GRANITE_NOIR));
        }
        for x in [1, 2, 3, 4, 10, 11, 12, 13] {
            q.mets(x, 1, z, if x == 4 || x == 10 { b(CALCAIRE_TAILLE) } else { use_(x, 1, z) });
        }
        q.mets(7, 0, z, GRAVEL);
        if (z - a) % 8 == 4 {
            for x in [4, 10] {
                q.plein([x, 2, z], [x, 6, z], carreau);
            }
        }
        if (z - a) % 24 == 2 {
            q.mets(2, 6, z, PLAFONNIER);
        }
        if (z - a) % 12 == 8 {
            q.met(1, 2, z, BANC, X);
            q.mets(13, 5, z, COBWEB);
        }
    }
    for z in [a, e] {
        for x in [1, 2, 3, 4, 10, 11, 12, 13] {
            q.plein([x, 1, z], [x, 6, z], carreau);
        }
    }
    // Une rame a quai, portes ouvertes.
    for z in mi - 16..=mi - 2 {
        let bout = z == mi - 16 || z == mi - 2;
        for y in 1..=4 {
            for x in 5..=9 {
                let bord = x == 5 || x == 9;
                let c = match y {
                    1 => CHROME,
                    4 => CHROME,
                    _ if bout && x == 7 => AIR,
                    _ if bout => CHROME,
                    _ if bord && (z - mi).rem_euclid(5) == 2 => AIR,
                    3 if bord => GLASS,
                    _ if bord => CHROME,
                    _ => AIR,
                };
                q.mets(x, y, z, c);
            }
        }
    }
    q.met(7, 2, mi - 14, CHEST, COFFRE_METRO);
    stele_de(&mut q, 7, 2, mi - 8, betes::HORS_LA_LOI);
    // Le guichet, et la reserve ou l'on cachait l'alcool pendant les annees seches.
    galerie(&mut q, [1, 2, e + 2], [3, 4, e + 8], beton);
    q.plein([2, 2, e + 1], [2, 3, e + 1], AIR);
    q.plein([2, 2, e], [2, 3, e], AIR);
    for (x, z) in [(1, e + 4), (3, e + 4), (1, e + 6), (3, e + 6)] {
        q.mets(x, 2, z, TARU);
    }
    q.met(2, 2, e + 8, CHEST, COFFRE_METRO);
    stele_de(&mut q, 2, 2, e + 5, betes::HORS_LA_LOI);
    // Les alligators des egouts : on en parle depuis 1930.
    for z in [14, 18, 50, n - 12] {
        q.betes.push(([7, 2, z], betes::ALLIGATOR));
    }
    stele_de(&mut q, 6, 1, n - 24, betes::FEU_DES_MARAIS);
    stele_de(&mut q, 8, 1, 26, betes::MINEUR_FANTOME);
    // L'echelle, jusque sous la trappe du metro : la voie d'en haut croise ici.
    for y in 7..=17 {
        for (x, z) in [(11, mi + 2), (13, mi + 2), (12, mi + 1), (11, mi + 1), (13, mi + 1)] {
            q.mets(x, y, z, beton);
        }
    }
    q.plein([12, 2, mi + 3], [12, 17, mi + 3], beton);
    q.plein([12, 2, mi + 1], [12, 4, mi + 1], AIR);
    echelle(&mut q, 12, mi + 2, 2, 16);
    q.mets(12, 17, mi + 2, w::trapdoor(CHENE));
    Rc::new(q)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::betes::gardien;
    use crate::terre::USA;

    fn graine() -> Seed {
        crate::terre::graine(Seed::current(2026), crate::terre::USA)
    }

    /// Chacun existe, a son coffre a lui et ses gardiens ; tous les gardiens sont des monstres.
    #[test]
    fn chaque_donjon_a_son_tresor_et_ses_gardiens() {
        for (mot, q) in maquettes(0x5A17_2B3D) {
            let coffre = q.cases.iter().flatten().filter(|c| c.0 == CHEST && (COFFRE_BANQUE..=COFFRE_TUNNEL).contains(&c.1)).count();
            let steles: Vec<_> = q.cases.iter().flatten().filter(|c| c.0 == SPAWNER).map(|c| gardien(USA, c.1).expect("un gardien")).collect();
            assert!(coffre >= 1 && steles.len() >= 2 && steles.iter().all(|e| crate::mobs::hostile(*e)), "{mot} : {coffre} coffres, {} steles", steles.len());
        }
        let l = crate::registre::PAYS + 40;
        assert_eq!(gardien(USA, stele(l)), Some(l));
        assert_eq!(gardien(USA, 0), None);
    }

    /// On les trouve, dans leur contree, sans qu'ils se marchent dessus ; ceux qui s'enterrent le sont vraiment.
    #[test]
    fn les_donjons_se_trouvent() {
        let seed = graine();
        for d in DONJONS {
            let trouves: Vec<[i32; 3]> = [(0, 0), (9000, 0), (-9000, 0), (0, 7000), (0, -7000)].iter().filter_map(|p| chercher(seed, d.mot, p.0, p.1, 12_000)).collect();
            assert!(!trouves.is_empty(), "pas de {}", d.mot);
            let s = trouves[0];
            let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).expect("il est la");
            assert!(libre(seed, &v));
            println!("{} : {s:?}", d.mot);
            // Le plafond de la salle du marteau reste sous l'herbe.
            if d.mot == "tunnel_de_john_henry" {
                for s in trouves {
                    let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
                    let b = &v.batis[0];
                    for (x, z) in (1..30).flat_map(|x| (58..84).map(move |z| (x, z))) {
                        let p = b.pose.world([x, 12, z]);
                        let h = super::super::relief::colonne(seed, p[0], p[2]).h;
                        assert!(h >= p[1], "le toit depasse en {p:?} : sol {h}");
                    }
                }
            }
        }
    }

    /// Les chunks d'un donjon portent ses coffres et ses steles, a la place que dit sa maquette.
    #[test]
    fn un_donjon_se_pose_dans_les_chunks() {
        let seed = graine();
        let s = chercher(seed, "mine_d_or", 0, 0, 30_000).expect("une mine d'or");
        let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
        let b = &v.batis[0];
        let mut vus = 0;
        for cz in b.pose.lo[2].div_euclid(16)..=b.pose.hi[2].div_euclid(16) {
            for cx in b.pose.lo[0].div_euclid(16)..=b.pose.hi[0].div_euclid(16) {
                let c = crate::usa::chunk(seed, cx, cz);
                vus += c.b.iter().zip(&c.m).filter(|(b, m)| **b == CHEST && **m == COFFRE_OR).count();
            }
        }
        assert_eq!(vus, 1);
    }

    /// La machine dort au milieu de sa salle : de l'air au-dessus du sol, de la place autour.
    #[test]
    fn la_salle_du_marteau_est_vide() {
        let q = tunnel(5);
        for x in -4..=4 {
            for z in -4..=4 {
                for y in 1..=4 {
                    assert_eq!(q.case([SALLE[0] + x, y, SALLE[2] + z]).map(|c| c.0), Some(AIR), "{x} {y} {z}");
                }
            }
        }
        let seed = graine();
        let s = chercher(seed, "tunnel_de_john_henry", 0, 0, 30_000).expect("un tunnel");
        assert!(salle_du_marteau(seed, s[0], s[2]).is_some());
    }
}
