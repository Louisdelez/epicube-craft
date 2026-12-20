//! Les petits lieux (lot H9) : ce qu'on trouve au bord de la route, entre deux villes. Chacun est un village d'un seul
//! batiment : il se pose, epouse le sol et se dresse comme les autres (voir `villages`), il a seulement ses propres
//! cases, bien plus serrees, et ses propres envies : un phare veut la cote, un pont veut une riviere, une epave la mer.
use super::bourgs::{arbre, echelle, meuble, Avant, Patron, Style, Toit};
use super::contrees::{MANOOMIN, *};
use super::villages::{forme, *};
use crate::apport::*;
use crate::blocks::*;
use crate::gen::{Pays, Seed};
use crate::haichi::{potential, Placed, Set, Spread, Template};
use crate::hinagata::transform;
use crate::ishi::{self, *};
use crate::trade::profession_of_site;
use crate::util::hash;
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Ou un lieu se pose.
#[derive(Clone, Copy, PartialEq)]
enum Pose {
    /// Sur un sol a peu pres plat.
    Sol,
    /// Au bord de l'eau, la facade vers elle.
    Rive,
    /// D'une rive a l'autre d'une riviere.
    Pont,
    /// Au fond de la mer.
    Fond,
}

pub struct Halte {
    /// Le mot de la commande /localiser.
    pub mot: &'static str,
    pub sorte: Sorte,
    pose: Pose,
    batir: fn(u32, i32) -> Rc<Maquette>,
}

const fn halte(mot: &'static str, nom: &'static str, contrees: &'static [Pays], pose: Pose, batir: fn(u32, i32) -> Rc<Maquette>) -> Halte {
    Halte { mot, sorte: lieu(nom, contrees), pose, batir }
}

/// On en ajoute a la fin.
pub static HALTES: &[Halte] = &[
    halte("phare", "Phare", &[MAINE, CAP_DE_SABLE, MARAIS_SALES, COTE_DU_GOLFE, COTE_DES_SEQUOIAS, FORET_PLUVIALE, COLLINES_DOREES, GRAND_LAC, MANOOMIN], Pose::Rive, phare),
    halte("baleinier_echoue", "Baleinier échoué", &[CAP_DE_SABLE, MAINE, MARAIS_SALES, FORET_PLUVIALE], Pose::Rive, echoue),
    halte("pont_couvert", "Pont couvert", &[NOUVELLE_ANGLETERRE, BLANCHES, CORNOUILLERS, CHENES, FUMANTES, MANOOMIN, PINEDE, MAINE, BOIS_DU_NORD, HERBES_HAUTES], Pose::Pont, pont),
    halte("cabane_de_trappeur", "Cabane de trappeur", &[SAPINS_NOIRS, TREMBLES, PINS_TORDUS, BOIS_DU_NORD, SEQUOIAS, GRANITE, BLANCHES, CASCADES, ALPINE, MANOOMIN], Pose::Sol, cabane),
    halte("village_des_falaises", "Village des falaises", &[MESA, PLATEAU_ROUGE, GRAND_CANYON], Pose::Sol, falaises),
    halte("fort_abandonne", "Fort abandonné", &[HERBES_COURTES, HERBES_HAUTES, DUNES_HERBEUSES, BADLANDS, TEXAS], Pose::Sol, fort),
    halte("ranch", "Ranch", &[TEXAS, HERBES_COURTES, CHAPARRAL, VALLEE_CENTRALE, GRAND_BASSIN, SONORA, DUNES_HERBEUSES], Pose::Sol, ranch),
    halte("observatoire", "Observatoire", &[SOMMETS, ALPINE, GYPSE_BLANC, SONORA, MESA, CHAPARRAL, DESERT_DE_SEL, VALLEE_BRULANTE], Pose::Sol, observatoire),
    halte("labyrinthe_de_mais", "Labyrinthe de maïs", &[HERBES_HAUTES, CHENES, SAVANE, NOUVELLE_ANGLETERRE, CORNOUILLERS], Pose::Sol, labyrinthe),
    halte("chariots_en_cercle", "Chariots en cercle", &[HERBES_COURTES, HERBES_HAUTES, GRAND_BASSIN, DESERT_DE_SEL, DUNES_HERBEUSES, BADLANDS], Pose::Sol, chariots),
    halte("station_service", "Station-service", &[SONORA, GRAND_BASSIN, VALLEE_BRULANTE, CHAPARRAL, TEXAS, CHENES, PLATEAU_ROUGE, SAVANE, GYPSE_BLANC], Pose::Sol, station),
    halte("moulin", "Moulin à eau", &[FUMANTES, CORNOUILLERS, NOUVELLE_ANGLETERRE, CHENES, PINEDE, BLANCHES], Pose::Rive, moulin),
    halte("tour_a_eau", "Tour à eau", &[HERBES_COURTES, HERBES_HAUTES, TEXAS, GRAND_BASSIN, SONORA, SAVANE, VALLEE_CENTRALE, PINEDE], Pose::Sol, tour_a_eau),
    halte("grange", "Grange et silo", &[SAVANE, CHENES, HERBES_HAUTES, MANOOMIN, NOUVELLE_ANGLETERRE, VALLEE_CENTRALE, BAYOU, COTE_DU_GOLFE], Pose::Sol, ferme_et_silo),
    halte("epave", "Épave", &[MER_ATLANTIQUE, GOLFE, PACIFIQUE, VARECH, GRAND_LAC], Pose::Fond, epave),
];

/// Une case tous les treize chunks : on croise un lieu toutes les deux ou trois minutes de marche.
const CASES: Set = Set { name: "haltes des USA", spacing: 13, separation: 5, salt: 0x0A5A_1926, spread: Spread::Linear, frequency: 1.0, exclusion: None };
/// Le plus loin qu'un lieu s'etend de son milieu.
const PORTEE: i32 = 34;

thread_local! {
    static VUS: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Village>>>> = RefCell::default();
}

/// Les cinq hauteurs d'un rectangle : le milieu, les quatre coins.
fn assise(seed: Seed, r: [i32; 4]) -> [super::relief::Colonne; 5] {
    let c = |x: i32, z: i32| super::relief::colonne(seed, x, z);
    [c((r[0] + r[2]) / 2, (r[1] + r[3]) / 2), c(r[0], r[1]), c(r[2], r[1]), c(r[0], r[3]), c(r[2], r[3])]
}

/// Pose le lieu `h` autour de (x, z), s'il s'y trouve bien.
fn poser(seed: Seed, h: &'static Halte, x: i32, z: i32, g: u32) -> Option<Village> {
    let mer = seed.sea();
    let col = |x: i32, z: i32| super::relief::colonne(seed, x, z);
    let mut ici = [x, z];
    let mut tour = (g >> 5 & 3) as u8;
    let mut long = 0;
    let mut eau = None;
    match h.pose {
        Pose::Sol => {}
        Pose::Fond => {
            if col(x, z).h > mer - 9 {
                return None;
            }
        }
        Pose::Rive => {
            // La rive la plus proche, dans un des quatre sens : la facade (z negatifs) regarde l'eau.
            let pas = |t: u8| {
                let d = transform([0, 0, -1], 0, t);
                [d[0], d[2]]
            };
            let sec = |p: [i32; 2]| col(p[0], p[1]).h > mer + 1;
            if !sec(ici) {
                return None;
            }
            let (t, k) = (0..4u8).filter_map(|t| {
                let d = pas(t);
                (4..72).step_by(4).find(|k| !sec([x + d[0] * k, z + d[1] * k])).map(|k| (t, k))
            }).min_by_key(|v| v.1)?;
            let d = pas(t);
            let recul = 12;
            (tour, ici) = (t, [x + d[0] * (k - recul), z + d[1] * (k - recul)]);
        }
        Pose::Pont => {
            // Une riviere a moins de 96 blocs, et ses deux rives en face l'une de l'autre.
            let lit = |x: i32, z: i32| {
                let c = col(x, z);
                c.h < c.eau && c.eau == mer
            };
            let (ex, ez) = (0..24i32).flat_map(|k| [(k * 6, 0), (-k * 6, 0), (0, k * 6), (0, -k * 6), (k * 4, k * 4), (-k * 4, k * 4)]).map(|d| (x + d.0, z + d.1)).find(|p| lit(p.0, p.1))?;
            let mieux = [(1, 0), (0, 1)].into_iter().filter_map(|(a, b)| {
                let bord = |s: i32| (1..26).find(|k| (0..3).all(|e| !lit(ex + a * s * (k + e), ez + b * s * (k + e))));
                bord(1).zip(bord(-1)).map(|(p, m)| (p + m, a, b, p, m))
            }).min()?;
            let (_, a, b, p, m) = mieux;
            long = p + m + 9;
            ici = [ex + a * (p - m) / 2, ez + b * (p - m) / 2];
            tour = if a != 0 { 1 } else { 0 };
            let (c1, c2) = (col(ex + a * (p + 3), ez + b * (p + 3)).h, col(ex - a * (m + 3), ez - b * (m + 3)).h);
            if (c1 - c2).abs() > 3 || long > 48 {
                return None;
            }
            eau = Some(c1.max(c2).max(mer + 2));
        }
    }
    let q = (h.batir)(g, long);
    let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
    let c = [ici[0] - l / 2, ici[1] - p / 2];
    let r = [c[0], c[1], c[0] + l - 1, c[1] + p - 1];
    let sols = assise(seed, r);
    let y = match h.pose {
        Pose::Pont => eau?,
        Pose::Fond => sols.iter().map(|c| c.h).min()?.max(3),
        _ => {
            let (bas, haut) = (sols.iter().map(|c| c.h).min()?, sols.iter().map(|c| c.h).max()?);
            let marge = if h.pose == Pose::Rive { 12 } else { 9 };
            if haut - bas > marge || sols[0].h <= mer + 1 || h.pose == Pose::Sol && (bas <= mer || sols.iter().any(|c| c.riviere)) {
                return None;
            }
            sols[0].h.max(mer + 1)
        }
    };
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, tour);
    let origin = [r[0] - t[0].min(0), y - q.creux, r[1] - t[2].min(0)];
    if origin[1] < 3 || origin[1] + hi[1] >= crate::chunk::H as i32 - 2 {
        return None;
    }
    let pose = Placed { t: 0, origin, rot: tour, lo: [r[0], origin[1], r[1]], hi: [r[2], origin[1] + hi[1], r[3]], depth: 0, seed: g };
    let epouse = matches!(h.pose, Pose::Sol | Pose::Rive) && q.creux == 0;
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: epouse }, maquette: q };
    Some(Village { sorte: &h.sorte, site: [ici[0], y, ici[1]], batis: vec![bati], rues: vec![], lampes: vec![] })
}

fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
    if let Some(v) = VUS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let (cx, cz) = potential(seed.n, &CASES, gx * CASES.spacing, gz * CASES.spacing);
    let (x, z) = (cx * 16 + 8, cz * 16 + 8);
    let g = hash(x, 0x7B1, z, seed.n);
    let (_, p) = super::colonne(seed, x, z);
    // Au sort parmi ceux qui veulent cette contree ; si le premier n'y tient pas, le suivant essaie.
    let veulent: Vec<&'static Halte> = HALTES.iter().filter(|h| h.sorte.contrees.contains(&p)).collect();
    let n = veulent.len();
    let v = (0..n).find_map(|k| poser(seed, veulent[(g as usize + k) % n], x, z, g >> 3)).filter(|v| {
        // Jamais sur une ville ni sur la voie du train.
        let b = &v.batis[0].pose;
        !super::voies::pres(seed, [b.lo[0] - 6, b.lo[2] - 6, b.hi[0] + 6, b.hi[2] + 6]) &&
        villes(seed, b.lo[0] - 12, b.lo[2] - 12, b.hi[0] + 12, b.hi[2] + 12).iter().all(|o| !o.batis.iter().any(|o| o.pose.lo[0] - 12 <= b.hi[0] && o.pose.hi[0] + 12 >= b.lo[0] && o.pose.lo[2] - 12 <= b.hi[2] && o.pose.hi[2] + 12 >= b.lo[2]) && !o.tient(v.site[0], v.site[2], 40))
    });
    let v = v.map(Rc::new);
    VUS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 1024 {
            c.clear();
        }
        c.insert((seed, gx, gz), v.clone());
    });
    v
}

/// Les petits lieux qui touchent ce rectangle de colonnes. Un lieu de rive ou de pont peut glisser loin de sa case.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let (pas, m) = (CASES.spacing * 16, PORTEE + 8);
    let loin = m + 150;
    let mut out = Vec::new();
    for gz in (z0 - loin).div_euclid(pas)..=(z1 + loin).div_euclid(pas) {
        for gx in (x0 - loin).div_euclid(pas)..=(x1 + loin).div_euclid(pas) {
            let Some(v) = de_la_case(seed, gx, gz) else { continue };
            let b = &v.batis[0].pose;
            if x1 >= b.lo[0] - 8 && x0 <= b.hi[0] + 8 && z1 >= b.lo[2] - 8 && z0 <= b.hi[2] + 8 {
                out.push(v);
            }
        }
    }
    out
}

/// Le lieu de ce nom le plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, mot: &str, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    let h = HALTES.iter().find(|h| h.mot == mot)?;
    let pas = CASES.spacing * 16;
    let (gx, gz) = (x.div_euclid(pas), z.div_euclid(pas));
    let mut mieux: Option<(i64, [i32; 3])> = None;
    for k in 0..=r / pas + 1 {
        for (a, b) in (-k..=k).flat_map(|a| (-k..=k).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == k) {
            if let Some(v) = de_la_case(seed, gx + a, gz + b).filter(|v| std::ptr::eq(v.sorte, &h.sorte)) {
                let d = ((v.site[0] - x) as i64).pow(2) + ((v.site[2] - z) as i64).pow(2);
                if d <= (r as i64).pow(2) && mieux.is_none_or(|m| d < m.0) {
                    mieux = Some((d, v.site));
                }
            }
        }
        if mieux.is_some_and(|(d, _)| d <= (((k - 1).max(0) * pas) as i64).pow(2)) {
            break;
        }
    }
    mieux.map(|m| m.1)
}

/// Les planches de relecture et les essais : chaque lieu, bati une fois.
pub fn maquettes(g: u32) -> Vec<(&'static str, Rc<Maquette>)> {
    HALTES.iter().map(|h| (h.mot, (h.batir)(g, 21))).collect()
}

// ---------------------------------------------------------------- les lieux

fn b(f: usize) -> B {
    ishi::block(f)
}

const CHENE: w::Essence = w::CHENE_BLANC;

/// Un disque plein de rayon `r` au niveau `y`.
fn disque(q: &mut Maquette, c: [i32; 2], y: i32, r: f32, bl: B) {
    let n = r.ceil() as i32;
    for dz in -n..=n {
        for dx in -n..=n {
            if ((dx * dx + dz * dz) as f32).sqrt() <= r {
                q.mets(c[0] + dx, y, c[1] + dz, bl);
            }
        }
    }
}

/// Le phare : la tour blanche a bandes rouges, l'echelle, la lanterne de verre, la maison de qui veille.
fn phare(g: u32, _: i32) -> Rc<Maquette> {
    let mut q = Maquette::new(21, 38, 13);
    q.toit = TOIT_ARDOISE;
    let (cx, cz) = (6, 6);
    let bande = [clin(14), b(BRIQUE_ROUGE), clin(15)][(g % 3) as usize];
    let haut = 26;
    disque(&mut q, [cx, cz], 0, 5.6, b(GRANITE_GRIS_TAILLE));
    for y in 1..=haut {
        let r = 4.6 - y as f32 * 0.075;
        disque(&mut q, [cx, cz], y, r, if (y / 5) % 2 == 1 { bande } else { b(PLATRE) });
        disque(&mut q, [cx, cz], y, r - 1.0, AIR);
        if y % 7 == 0 {
            disque(&mut q, [cx, cz], y, r - 1.0, w::planks(CHENE));
            q.mets(cx, y + 2, cz - r as i32, GLASS);
        }
    }
    // Un mur au fond, sur toute la hauteur, pour porter l'echelle.
    q.plein([cx, 1, cz + 2], [cx, haut, cz + 2], b(PLATRE));
    echelle(&mut q, cx, cz + 1, 1, haut + 1);
    // La chambre de la lanterne, sa galerie, son feu.
    disque(&mut q, [cx, cz], haut, 4.3, b(GRANITE_NOIR));
    q.mets(cx, haut, cz + 1, AIR);
    q.met(cx, haut, cz + 1, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
    q.mets(cx, haut + 1, cz + 2, b(PLATRE));
    for dz in -4i32..=4 {
        for dx in -4i32..=4 {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            if (3.6..=4.4).contains(&d) {
                q.mets(cx + dx, haut + 1, cz + dz, GRILLE_FONTE);
            } else if (1.9..=2.9).contains(&d) && !(dx == 0 && dz == 2) {
                q.plein([cx + dx, haut + 1, cz + dz], [cx + dx, haut + 3, cz + dz], GLASS);
            }
        }
    }
    q.plein([cx - 1, haut + 1, cz - 1], [cx, haut + 1, cz], FONTE_OUVRAGEE);
    q.plein([cx - 1, haut + 2, cz - 1], [cx, haut + 2, cz], ENSEIGNE_DOREE);
    disque(&mut q, [cx, cz], haut + 4, 3.4, bande);
    disque(&mut q, [cx, cz], haut + 5, 2.2, bande);
    q.mets(cx, haut + 6, cz, bande);
    q.met(cx, haut + 7, cz, GIROUETTE, 0);
    q.plein([cx, 1, 1], [cx, 2, 2], AIR);
    q.porte(cx, 1, 2, CHENE, Z);
    // La maison, accolee.
    q.plein([12, 0, 2], [20, 0, 10], w::planks(CHENE));
    q.plein([11, 1, 1], [20, 10, 11], AIR);
    q.murs([12, 1, 2], [20, 4, 10], clin(0));
    q.toit_x(11, 20, 1, 11, 5, clin(0));
    q.porte(16, 1, 2, CHENE, Z);
    for x in [14, 18] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 2, 10], [x, 3, 10], GLASS);
    }
    q.lit(14, 1, 9, MX);
    q.met(13, 1, 4, CHEST, COFFRE);
    q.met(19, 1, 4, CASIER_HOMARDS, MX);
    q.metier = profession_of_site(CASIER_HOMARDS);
    meuble(&mut q, 19, 1, 7, FURNACE, MX);
    meuble(&mut q, 16, 1, 7, TABLE_FERME, MZ);
    meuble(&mut q, 17, 1, 7, CHAISE, MX);
    q.mets(16, 2, 7, LAMPE_PETROLE);
    Rc::new(q)
}

/// Une coque de bois, longue de `n` : ce que partagent le baleinier echoue et l'epave.
fn coque(q: &mut Maquette, xm: i32, n: i32, trous: u32, vide: B) {
    let pont = w::planks(w::PIN_LONG);
    for z in 1..n - 1 {
        let t = (z - n / 2).abs() as f32 / (n as f32 / 2.0 - 1.0);
        for y in 0..=6 {
            let d = (4.4 * (1.0 - t * t * t) * [0.3, 0.6, 0.85, 1.0, 1.0, 1.0, 1.0][y as usize]).round() as i32;
            for x in xm - d..=xm + d {
                let bord = (x - xm).abs() == d || y == 0 || z == 1 || z == n - 2;
                let troue = bord && hash(x / 2, y / 2, z / 3, trous) % 5 == 0 && y > 0;
                q.mets(x, y, z, if troue { vide } else if bord { if y == 4 { clin(0) } else { w::planks(CHENE) } } else if y == 4 && hash(x, 9, z, trous) % 5 != 0 { pont } else { vide });
            }
            // Les membrures.
            if z % 4 == 0 && y > 0 {
                for x in [xm - d, xm + d] {
                    q.mets(x, y, z, w::log(CHENE));
                }
            }
        }
    }
}

/// Le baleinier echoue : sa coque ouverte, son grand mat couche, ses barils ; le harpon est dans la cale.
fn echoue(g: u32, _: i32) -> Rc<Maquette> {
    let (l, n) = (17, 32);
    let mut q = Maquette::new(l, 17, n);
    for z in 0..n {
        for x in 0..l {
            if hash(x, 3, z, g) % 3 != 0 {
                q.mets(x, 0, z, SAND);
            }
        }
    }
    coque(&mut q, 7, n, g, AIR);
    for z in 2..n - 2 {
        q.mets(7, 0, z, w::log(CHENE));
    }
    q.plein([7, 1, 9], [7, 13, 9], w::log(w::PONDEROSA));
    for x in 3..=11 {
        if x != 7 {
            q.met(x, 11, 9, w::log(w::PONDEROSA), w::AXIS_X);
            if (hash(x, 4, 0, g) % 3) > 0 {
                q.mets(x, 10, 9, crate::dyes::wool(0));
                q.mets(x, 9, 9, crate::dyes::wool(0));
            }
        }
    }
    // Le grand mat, abattu par-dessus bord.
    for k in 0..8 {
        q.met(9 + k, 7 - k * 3 / 4, 18, w::log(w::PONDEROSA), w::AXIS_X);
    }
    for (x, y, z) in [(6, 5, 14), (8, 5, 15), (14, 1, 12), (15, 1, 20), (1, 1, 22)] {
        q.mets(x, y, z, TARU);
    }
    q.met(7, 1, 22, CHEST, COFFRE_BALEINIER);
    q.met(8, 1, 13, CHEST, COFFRE);
    q.plein([2, 1, 26], [2, 1, 29], BONE_BLOCK);
    q.met(7, 5, n - 6, ROUE_CHARIOT, MZ);
    Rc::new(q)
}

/// L'epave au fond : la meme coque, rongee, pleine d'eau, ses algues.
fn epave(g: u32, _: i32) -> Rc<Maquette> {
    let (l, n) = (15, 30);
    let mut q = Maquette::new(l, 12, n);
    coque(&mut q, 7, n, g, WATER);
    q.plein([7, 1, 8], [7, 9, 8], w::log(CHENE));
    for k in 0..6 {
        q.met(8 + k, 5 - k / 2, 19, w::log(CHENE), w::AXIS_X);
    }
    q.met(7, 1, 22, CHEST, COFFRE_BALEINIER);
    q.mets(6, 1, 12, TARU);
    q.mets(8, 1, 14, TARU);
    Rc::new(q)
}

/// Le pont couvert : un tablier, deux flancs de planches rouges ajoures de croix, un toit. `long` : sa longueur.
fn pont(g: u32, long: i32) -> Rc<Maquette> {
    let n = long.max(13);
    let mut q = Maquette::new(9, 12, n);
    q.toit = BARDEAUX;
    let mur = [clin(14), clin(0), w::planks(w::PIN_LONG)][(g % 3) as usize];
    q.plein([0, 1, 0], [8, 11, n - 1], AIR);
    q.plein([2, 0, 0], [6, 0, n - 1], w::planks(CHENE));
    for z in 2..n - 2 {
        for x in [1, 7] {
            q.met(x, 0, z, w::log(CHENE), w::AXIS_Z);
            for y in 1..=4 {
                let fenetre = y == 3 && z % 5 != 2;
                q.mets(x, y, z, if z % 5 == 2 { w::log(CHENE) } else if fenetre { AIR } else { mur });
            }
        }
    }
    q.toit_z(0, 8, 1, n - 2, 5, mur);
    // Les pignons restent ouverts au passage.
    for z in [2, n - 3] {
        q.plein([2, 5, z], [6, 5, z], mur);
    }
    for z in (6..n - 4).step_by(8) {
        q.plein([2, 5, z], [6, 5, z], w::planks(CHENE));
        q.pend(4, 4, z);
    }
    q.enseigne(4, 4, 0, "WALK YOUR HORSES");
    q.mets(4, 4, 0, AIR);
    q.textes.clear();
    q.creux = 0;
    q.leger = true;
    Rc::new(q)
}

/// La cabane du trappeur : un seul abri de rondins, ses peaux, sa pile de bois, et la carte qu'on y a laissee.
fn cabane(g: u32, _: i32) -> Rc<Maquette> {
    let s = Style { mur: RONDINS, coin: w::log(w::PONDEROSA), sol: w::planks(w::PONDEROSA), toit: BARDEAUX, bois: w::PONDEROSA, vitre: GLASS, cheminee: b(GRANITE_GRIS) };
    let r = Patron { s, l: 9, p: 8, etages: 1, toit: Toit::Long, avant: Avant::Porche, metier: None, enseigne: None, g }.batir();
    let mut q = Rc::try_unwrap(r).ok().unwrap();
    for case in q.cases.iter_mut().flatten() {
        if case.0 == CHEST {
            case.1 = COFFRE_TRAPPEUR;
        }
    }
    q.met(8, 1, 1, w::log(w::PONDEROSA), w::AXIS_X);
    q.met(7, 1, 1, w::log(w::PONDEROSA), w::AXIS_X);
    q.met(2, 1, 1, SECHOIR, 0);
    q.met(7, 2, 8, POSTE_TRAPPEUR, MX);
    q.met(8, 1, 8, POSTE_TRAPPEUR, MX);
    q.mets(7, 2, 8, AIR);
    q.metier = profession_of_site(POSTE_TRAPPEUR);
    Rc::new(q)
}

/// Le village en ruine sous la falaise : des tours et des chambres de pierre dans une alcove de gres. On regarde, on ne
/// pille pas : il n'y a rien a prendre.
fn falaises(g: u32, _: i32) -> Rc<Maquette> {
    let (l, h, n) = (39, 24, 22);
    let mut q = Maquette::new(l, h, n);
    let (gres, taille) = (b(GRES_CREME), b(GRES_CREME));
    for z in 0..n {
        for x in 0..l {
            let bout = ((x - l / 2).abs() as f32 / (l as f32 / 2.0)).powi(4);
            let sommet = (19.0 - bout * 9.0 + (hash(x / 3, 1, z / 3, g) % 3) as f32 - if z < 8 { (8 - z) as f32 * 0.4 } else { 0.0 }) as i32;
            for y in 0..=sommet.min(h - 1) {
                // L'alcove : un grand ovale ouvert vers l'avant.
                let a = (((x - l / 2) as f32 / 16.5).powi(2) + ((y - 5) as f32 / 8.5).powi(2)).sqrt();
                let creux = y > 0 && a < 1.0 && (z as f32) < 15.0 - 5.0 * a * a;
                let devant = z < 3 + (hash(x / 2, 2, 0, g) % 3) as i32 - (y > 13) as i32 * 2;
                if devant && y > 0 {
                    continue;
                }
                q.mets(x, y, z, if creux { AIR } else if (y / 3) % 3 == 1 { b(GRES_ROUGE) } else { gres });
            }
        }
    }
    // Les chambres, en deux rangs, entamees par le temps.
    for (x, z, w_, d, t) in [(7, 9, 5, 4, 4), (12, 10, 5, 4, 7), (17, 9, 4, 5, 5), (23, 10, 5, 4, 6), (28, 9, 4, 4, 4), (14, 6, 4, 4, 3), (20, 5, 5, 4, 3)] {
        for y in 1..=t {
            for zz in z..z + d {
                for xx in x..x + w_ {
                    let bord = xx == x || xx == x + w_ - 1 || zz == z || zz == z + d - 1;
                    let ruine = y >= t - 1 && hash(xx, y, zz, g) % 3 == 0;
                    if q.case([xx, y, zz]).is_some_and(|c| c.0 == AIR) {
                        let porte = zz == z && xx == x + w_ / 2 && (y - 1) % 3 < 2 && y < 6;
                        q.mets(xx, y, zz, if bord && !ruine && !porte { taille } else { AIR });
                    }
                }
            }
        }
        for xx in [x + 1, x + w_ - 2] {
            q.met(xx, t.min(3), z - 1, w::log(w::PONDEROSA), w::AXIS_Z);
        }
    }
    // La tour ronde et les fosses rondes.
    for y in 1..=9 {
        disque(&mut q, [10, 8], y, 2.4, taille);
        disque(&mut q, [10, 8], y, 1.4, AIR);
        if y % 3 == 2 {
            q.mets(10, y, 6, AIR);
        }
    }
    for x in [17, 25] {
        disque(&mut q, [x, 4], 0, 2.5, taille);
        disque(&mut q, [x, 4], 0, 1.5, AIR);
    }
    q.creux = 0;
    Rc::new(q)
}

/// Le fort abandonne : sa palissade, ses deux tours de guet, la caserne vide, la poudriere.
fn fort(g: u32, _: i32) -> Rc<Maquette> {
    let n = 31;
    let mut q = Maquette::new(n, 13, n);
    q.toit = BARDEAUX;
    let (pieu, bois) = (w::log(w::PONDEROSA), w::planks(w::PONDEROSA));
    q.plein([0, 1, 0], [n - 1, 12, n - 1], AIR);
    for z in 0..n {
        for x in 0..n {
            q.mets(x, 0, z, if hash(x, 5, z, g) % 3 == 0 { GRAVEL } else { crate::tsuika::MICHI });
        }
    }
    for k in 0..n {
        for (x, z) in [(k, 0), (k, n - 1), (0, k), (n - 1, k)] {
            let casse = hash(x / 3, 6, z / 3, g) % 6 == 0;
            let h = if casse { 1 } else { 4 + (k % 2) };
            q.plein([x, 1, z], [x, h, z], pieu);
        }
    }
    // Le chemin de ronde.
    for k in 1..n - 1 {
        for (x, z) in [(k, 1), (k, n - 2), (1, k), (n - 2, k)] {
            if hash(x, 7, z, g) % 5 != 0 {
                q.mets(x, 3, z, w::slab(w::PONDEROSA));
            }
        }
    }
    q.plein([13, 1, 0], [17, 4, 1], AIR);
    q.plein([13, 5, 0], [17, 5, 0], pieu);
    // Les tours.
    for (x, z) in [(0, 0), (n - 6, n - 6)] {
        q.murs([x, 1, z], [x + 5, 7, z + 5], pieu);
        q.plein([x + 1, 1, z + 1], [x + 4, 6, z + 4], AIR);
        q.plein([x, 7, z], [x + 5, 7, z + 5], bois);
        q.murs([x, 8, z], [x + 5, 8, z + 5], w::fence(w::PONDEROSA));
        q.plein([x + 2, 1, if z == 0 { z + 5 } else { z }], [x + 3, 2, if z == 0 { z + 5 } else { z }], AIR);
        echelle(&mut q, x + 1, z + 4 - (z > 0) as i32 * 0, 1, 7);
    }
    // La caserne : le toit a moitie tombe.
    q.murs([8, 1, 21], [24, 4, 28], RONDINS);
    q.plein([9, 1, 22], [23, 4, 27], AIR);
    q.toit_x(7, 25, 20, 29, 5, RONDINS);
    for x in 8..24 {
        for z in 21..28 {
            for y in 5..10 {
                if hash(x / 3, y, z / 2, g) % 3 == 0 {
                    q.mets(x, y, z, AIR);
                }
            }
        }
    }
    q.plein([15, 1, 21], [16, 2, 21], AIR);
    for x in (10..23).step_by(3) {
        q.met(x, 1, 27, BANC, Z);
    }
    q.met(22, 1, 26, CHEST, COFFRE);
    // La poudriere de pierre.
    q.murs([22, 1, 6], [27, 3, 11], b(CALCAIRE));
    q.plein([23, 1, 7], [26, 3, 10], AIR);
    q.plein([22, 4, 6], [27, 4, 11], forme(CALCAIRE, SLAB));
    q.plein([22, 1, 8], [22, 2, 8], AIR);
    q.met(26, 1, 10, CHEST, COFFRE);
    q.mets(26, 1, 7, TARU);
    q.mets(25, 1, 7, TARU);
    // Le mat sans drapeau, les chariots casses.
    q.plein([15, 1, 13], [15, 10, 13], w::fence(w::PONDEROSA));
    q.met(8, 1, 10, ROUE_CHARIOT, X);
    q.met(9, 1, 12, ROUE_CHARIOT, Z);
    q.plein([7, 1, 11], [7, 1, 13], bois);
    Rc::new(q)
}

/// Le ranch : la maison longue a galerie, le corral et ses betes, l'eolienne.
fn ranch(g: u32, _: i32) -> Rc<Maquette> {
    let (l, n) = (35, 28);
    let mut q = Maquette::new(l, 17, n);
    q.plein([0, 1, 0], [l - 1, 16, n - 1], AIR);
    let s = Style { mur: w::planks(w::MESQUITE), coin: w::log(w::MESQUITE), sol: w::planks(w::PONDEROSA), toit: if g & 1 == 0 { BARDEAUX } else { TOLE_ONDULEE }, bois: w::MESQUITE, vitre: GLASS, cheminee: b(GRES_ROUGE) };
    let maison = Patron { s, l: 15, p: 9, etages: 1, toit: Toit::Long, avant: Avant::Porche, metier: None, enseigne: None, g }.metier(POSTE_ELEVEUR).nomme("DOUBLE C RANCH").batir();
    tamponner(&mut q, &maison, [2, 0, 0]);
    let m = eolienne();
    tamponner(&mut q, &m, [24, 0, 2]);
    // Le corral.
    for k in 0..l - 4 {
        for (x, z) in [(2 + k, 14), (2 + k, n - 2)] {
            q.mets(x, 1, z, CLOTURE_RANCH);
        }
    }
    for z in 14..=n - 2 {
        for x in [2, l - 3, 17] {
            q.mets(x, 1, z, CLOTURE_RANCH);
        }
    }
    q.met(9, 1, 14, w::gate(w::MESQUITE), Z << DOOR_FACING);
    q.met(25, 1, 14, w::gate(w::MESQUITE), Z << DOOR_FACING);
    q.met(17, 1, 20, w::gate(w::MESQUITE), X << DOOR_FACING);
    for x in [5, 6, 28] {
        q.met(x, 1, 16, ABREUVOIR, Z);
    }
    q.mets(12, 1, 25, BOTTE_BLE);
    q.mets(13, 1, 25, BOTTE_BLE);
    q.mets(12, 2, 25, BOTTE_BLE);
    q.betes = vec![([6, 1, 20], super::betes::VACHE), ([9, 1, 22], super::betes::VACHE), ([12, 1, 19], super::betes::VACHE), ([14, 1, 22], super::betes::VACHE), ([21, 1, 19], crate::mobs::UMA), ([25, 1, 22], crate::mobs::UMA), ([29, 1, 20], crate::mobs::UMA)];
    q.metier = maison.metier;
    Rc::new(q)
}

/// Recopie une maquette dans une autre, son coin en `o`.
pub(super) fn tamponner(q: &mut Maquette, m: &Maquette, o: [i32; 3]) {
    for z in 0..m.dim[2] {
        for y in 0..m.dim[1] {
            for x in 0..m.dim[0] {
                if let Some((bl, k)) = m.case([x, y, z]) {
                    q.met(x + o[0], y + o[1], z + o[2], bl, k);
                }
            }
        }
    }
    q.textes.extend(m.textes.iter().map(|(p, t)| ([p[0] + o[0], p[1] + o[1], p[2] + o[2]], *t)));
}

/// L'observatoire : un tambour blanc, sa coupole fendue, la grande lunette.
fn observatoire(_: u32, _: i32) -> Rc<Maquette> {
    let (n, r) = (21, 8.4f32);
    let mut q = Maquette::new(n, 18, n);
    let c = [10, 10];
    disque(&mut q, c, 0, r + 1.0, b(CALCAIRE_TAILLE));
    for y in 1..=6 {
        disque(&mut q, c, y, r, b(STUC));
        disque(&mut q, c, y, r - 1.0, AIR);
    }
    disque(&mut q, c, 7, r + 0.6, b(CALCAIRE_TAILLE));
    disque(&mut q, c, 7, r - 1.0, AIR);
    for y in 0..9 {
        let e = (r * r - (y * y) as f32).max(0.0).sqrt();
        disque(&mut q, c, 8 + y, e, CHROME);
        let d = ((r - 1.0).powi(2) - (y * y) as f32).max(0.0).sqrt();
        if d > 0.4 {
            disque(&mut q, c, 8 + y, d, AIR);
        }
        // La fente, vers l'avant.
        q.plein([9, 8 + y, 0], [11, 8 + y, 10], AIR);
    }
    // La lunette, sur son pied de fonte, pointee par la fente.
    q.plein([9, 1, 9], [11, 3, 11], b(GRANITE_NOIR));
    q.plein([10, 4, 10], [10, 6, 10], FONTE_OUVRAGEE);
    for k in 0..7 {
        let (y, z) = (6 + k, 12 - k);
        q.plein([10, y, z], [10, y + 1, z], COPPER_BLOCK);
        q.mets(9, y, z, GOLD_BLOCK);
        q.mets(11, y, z, GOLD_BLOCK);
        if k % 3 != 0 {
            q.mets(9, y, z, AIR);
            q.mets(11, y, z, AIR);
        }
    }
    q.mets(10, 13, 5, GLASS);
    q.porte(10, 1, 2, CHENE, Z);
    for (x, z) in [(2, 10), (18, 10)] {
        q.plein([x, 2, z], [x, 3, z], GLASS);
    }
    for (x, z, b_) in [(5, 5, BOOKSHELF), (15, 5, BOOKSHELF), (5, 15, BOOKSHELF), (4, 14, BOOKSHELF)] {
        q.plein([x, 1, z], [x, 3, z], b_);
    }
    q.met(14, 1, 15, POSTE_INSTITUTRICE, Z);
    q.metier = profession_of_site(POSTE_INSTITUTRICE);
    q.lit(8, 1, 16, MX);
    q.met(10, 1, 16, CHEST, COFFRE);
    for (x, z) in [(4, 10), (16, 10)] {
        q.mets(x, 6, z, PLAFONNIER);
    }
    q.creux = 0;
    Rc::new(q)
}

/// Les murs du labyrinthe : 0 passage, 1 mais. Une exploration au hasard de la graine, sur 14 x 14 cases ; il a toujours
/// une seule issue, et un chemin jusqu'au milieu.
pub(super) fn dedale(g: u32, n: usize) -> Vec<Vec<bool>> {
    let mut mur = vec![vec![true; n]; n];
    let mut rng = crate::util::Rng::new(g as u64 + 1);
    let mut pile = vec![(1usize, 1usize)];
    mur[1][1] = false;
    while let Some(&(x, z)) = pile.last() {
        let voisins: Vec<(i32, i32)> = [(2, 0), (-2, 0), (0, 2), (0, -2)].into_iter().filter(|(a, c)| {
            let (u, v) = (x as i32 + a, z as i32 + c);
            u > 0 && v > 0 && u < n as i32 - 1 && v < n as i32 - 1 && mur[v as usize][u as usize]
        }).collect();
        if voisins.is_empty() {
            pile.pop();
            continue;
        }
        let (a, c) = voisins[rng.range(0, voisins.len() as i32) as usize];
        mur[(z as i32 + c / 2) as usize][(x as i32 + a / 2) as usize] = false;
        let p = ((x as i32 + a) as usize, (z as i32 + c) as usize);
        mur[p.1][p.0] = false;
        pile.push(p);
    }
    mur[0][n / 2 / 2 * 2 + 1] = false;
    mur
}

/// Le labyrinthe de mais : on entre par-devant, le coffre attend au milieu, les epouvantails regardent passer.
fn labyrinthe(g: u32, _: i32) -> Rc<Maquette> {
    let n = 33;
    let mut q = Maquette::new(n, 7, n);
    let mur = dedale(g, n as usize);
    let mur_de = |x: i32, z: i32| mur[z as usize][x as usize];
    for z in 0..n {
        for x in 0..n {
            q.plein([x, 1, z], [x, 6, z], AIR);
            let coeur = (x - 16).abs() <= 2 && (z - 16).abs() <= 2;
            if mur_de(x, z) && !coeur {
                q.mets(x, 0, z, FARMLAND);
                // Sous le mais, une haie : on ne passe pas au travers.
                q.mets(x, 1, z, BOTTE_BLE);
                q.mets(x, 2, z, w::leaves(w::MESQUITE));
                q.mets(x, 3, z, w::leaves(w::MESQUITE));
            } else {
                q.mets(x, 0, z, crate::tsuika::MICHI);
            }
        }
    }
    q.met(16, 1, 16, CHEST, COFFRE_LABYRINTHE);
    for (x, z) in [(14, 14), (18, 14), (14, 18), (18, 18)] {
        q.met(x, 1, z, KABOCHA_LANTERN, (x / 4 % 4) as u8);
    }
    let mut poses = 0;
    for k in 0..200 {
        let (x, z) = (1 + (hash(k, 8, 1, g) % (n as u32 - 2)) as i32, 1 + (hash(k, 8, 2, g) % (n as u32 - 2)) as i32);
        if mur_de(x, z) && (x - 16).abs() > 3 && poses < 5 {
            q.met(x, 4, z, EPOUVANTAIL, (k % 4) as u8);
            q.met(x, 5, z, EPOUVANTAIL, (k % 4) as u8 | DOOR_UPPER);
            poses += 1;
        }
    }
    let e = n / 2 / 2 * 2 + 1;
    q.plein([e - 1, 1, 0], [e - 1, 4, 0], w::log(w::HICKORY));
    q.plein([e + 1, 1, 0], [e + 1, 4, 0], w::log(w::HICKORY));
    q.plein([e - 1, 5, 0], [e + 1, 5, 0], w::planks(w::HICKORY));
    Rc::new(q)
}

/// Un chariot bache, vide, tourne selon x (`long`) ou z.
fn chariot(q: &mut Maquette, x: i32, z: i32, selon_x: bool) {
    let (toile, bois) = (crate::dyes::wool(0), w::planks(w::HICKORY));
    for i in 0..4 {
        for j in -2i32..=2 {
            let (a, c) = if selon_x { (x + i, z + j) } else { (x + j, z + i) };
            if j.abs() <= 1 {
                q.mets(a, 1, c, bois);
                q.mets(a, 2, c, AIR);
                q.mets(a, 4, c, toile);
            } else {
                q.mets(a, 2, c, w::slab(w::HICKORY));
                q.mets(a, 3, c, toile);
                if i == 0 || i == 3 {
                    q.met(a, 1, c, ROUE_CHARIOT, if selon_x { if j < 0 { MZ } else { Z } } else if j < 0 { MX } else { X });
                }
            }
        }
    }
}

/// Les chariots en cercle : huit chariots autour du feu, la nuit avant de repartir.
fn chariots(g: u32, _: i32) -> Rc<Maquette> {
    let n = 31;
    let mut q = Maquette::new(n, 6, n);
    q.plein([0, 1, 0], [n - 1, 5, n - 1], AIR);
    for (x, z, s) in [(13, 3, true), (13, 27, true), (3, 13, false), (27, 13, false), (5, 6, true), (22, 6, true), (5, 24, true), (22, 24, true)] {
        chariot(&mut q, x, z, s);
    }
    q.met(15, 1, 15, IRORI, 1);
    for (x, z, a) in [(13, 15, w::AXIS_Z), (17, 15, w::AXIS_Z), (15, 13, w::AXIS_X), (15, 17, w::AXIS_X)] {
        q.met(x, 1, z, w::log(w::HICKORY), a);
    }
    q.met(14, 2, 3, CHEST, COFFRE);
    q.met(6, 2, 24, CHEST, COFFRE);
    q.met(19, 1, 12, FER_POSE, 0);
    q.mets(11, 1, 18, TARU);
    q.mets(12, 1, 19, TARU);
    q.betes = vec![([12, 1, 11], super::betes::VACHE), ([18, 1, 19], super::betes::VACHE)];
    let _ = g;
    Rc::new(q)
}

/// Ce qui traine au campement.
const FER_POSE: B = BANC;

/// La station-service : l'auvent, deux pompes, le garage, l'enseigne sur son mat.
fn station(g: u32, _: i32) -> Rc<Maquette> {
    let (l, n) = (25, 21);
    let mut q = Maquette::new(l, 14, n);
    let (blanc, rouge) = (b(CARREAUX_METRO), clin(14));
    q.plein([0, 1, 0], [l - 1, 13, n - 1], AIR);
    q.plein([0, 0, 0], [l - 1, 0, n - 1], b(BETON));
    q.plein([0, 0, 1], [l - 1, 0, 8], BITUME);
    // La boutique et le garage.
    q.murs([4, 1, 11], [20, 5, 19], blanc);
    q.plein([4, 5, 11], [20, 5, 19], rouge);
    q.plein([4, 6, 11], [20, 6, 19], b(BETON));
    q.plein([5, 5, 12], [19, 5, 18], AIR);
    q.plein([6, 2, 11], [10, 3, 11], GLASS);
    q.porte(8, 1, 11, CHENE, Z);
    q.plein([14, 1, 11], [18, 4, 11], AIR);
    q.plein([12, 1, 12], [12, 5, 18], blanc);
    q.plein([12, 1, 15], [12, 2, 15], AIR);
    // L'auvent et les pompes.
    q.plein([6, 5, 3], [14, 5, 10], rouge);
    q.plein([7, 6, 4], [13, 6, 9], b(BETON));
    for x in [7, 13] {
        q.plein([x, 1, 4], [x, 4, 4], CHROME);
        q.met(x + if x == 7 { 1 } else { -1 }, 1, 5, POMPE, MZ);
        q.mets(x, 4, 7, PLAFONNIER);
    }
    q.mets(10, 1, 5, ENSEIGNE_ROUGE);
    q.mets(10, 2, 5, blanc);
    // L'enseigne.
    q.plein([22, 1, 3], [22, 8, 3], FONTE_OUVRAGEE);
    q.plein([21, 9, 3], [23, 11, 3], if g & 1 == 0 { ENSEIGNE_ROUGE } else { ENSEIGNE_BLEUE });
    q.mets(22, 10, 3, ENSEIGNE_DOREE);
    q.lit(6, 1, 18, MX);
    q.met(9, 1, 18, CHEST, COFFRE);
    q.met(6, 1, 13, HORLOGE_HAUTE, X);
    q.met(6, 2, 13, HORLOGE_HAUTE, X | DOOR_UPPER);
    meuble(&mut q, 10, 1, 14, TABLE_FERME, MZ);
    q.met(17, 1, 18, POSTE_FORGERON, MZ);
    q.metier = profession_of_site(POSTE_FORGERON);
    q.mets(19, 1, 13, TARU);
    q.mets(19, 1, 14, TARU);
    for x in [8, 16] {
        q.mets(x, 5, 15, PLAFONNIER);
    }
    q.enseigne(8, 4, 10, "GAS - OIL - PIE");
    q.mets(8, 4, 10, AIR);
    q.textes.clear();
    q.met(9, 4, 10, w::wall_sign(CHENE), MZ);
    q.textes.push(([9, 4, 10], "GAS - OIL - PIE"));
    Rc::new(q)
}

fn moulin(g: u32, _: i32) -> Rc<Maquette> {
    let s = Style { mur: w::planks(w::PIN_LONG), coin: b(GRANITE_GRIS), sol: w::planks(CHENE), toit: BARDEAUX, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    super::bourgs::moulin_a_eau(s, g)
}

/// La tour a eau d'une halte de chemin de fer : la cuve, le bras, un bout de voie, la cabane du garde-barriere.
fn tour_a_eau(g: u32, _: i32) -> Rc<Maquette> {
    let mut q = Maquette::new(21, 16, 17);
    q.plein([0, 1, 0], [20, 15, 16], AIR);
    tamponner(&mut q, &chateau_d_eau(), [2, 0, 6]);
    q.plein([0, 0, 1], [20, 0, 3], GRAVEL);
    for x in 0..21 {
        q.met(x, 1, 2, RAIL, 1);
    }
    q.plein([5, 8, 3], [5, 8, 6], IRON_CHAIN);
    q.plein([5, 6, 3], [5, 7, 3], IRON_CHAIN);
    let s = Style { mur: clin(if g & 1 == 0 { 14 } else { 13 }), coin: clin(0), sol: w::planks(CHENE), toit: BARDEAUX, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    let m = Patron { s, l: 7, p: 8, etages: 1, toit: Toit::Long, avant: Avant::Rien, metier: None, enseigne: None, g }.batir();
    tamponner(&mut q, &m, [11, 0, 5]);
    q.met(10, 1, 4, SIGNAL, Z);
    q.met(10, 2, 4, SIGNAL, Z | DOOR_UPPER);
    q.metier = profession_of_site(SIGNAL);
    Rc::new(q)
}

/// La grange rouge et son silo.
fn ferme_et_silo(g: u32, _: i32) -> Rc<Maquette> {
    let m = grange();
    let (l, n) = (m.dim[0] + 10, m.dim[2].max(13));
    let mut q = Maquette::new(l, m.dim[1].max(21), n);
    tamponner(&mut q, &m, [0, 0, 0]);
    q.metier = m.metier;
    q.betes = m.betes.clone();
    let c = [m.dim[0] + 5, 6];
    disque(&mut q, c, 0, 4.2, b(BETON));
    for y in 1..=16 {
        disque(&mut q, c, y, 3.7, if y % 4 == 0 { b(GRANITE_GRIS_TAILLE) } else { b(BETON) });
        disque(&mut q, c, y, 2.7, if y < 7 { BOTTE_BLE } else { AIR });
    }
    for (k, r) in [(17, 3.7), (18, 2.8), (19, 1.5)] {
        disque(&mut q, c, k, r, b(TOLE_ONDULEE));
    }
    if g & 1 == 0 {
        q.met(m.dim[0] + 1, 1, 1, BALLE_COTON, 0);
    }
    arbre(&mut q, m.dim[0] + 1, n - 2, w::POMMIER, 4);
    Rc::new(q)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// H9 : chaque lieu se trouve a moins de vingt minutes de marche (a 5,6 blocs par seconde) d'ou qu'on parte sur sa
    /// cote, ou a defaut dans ses contrees ; le village des falaises n'a rien a prendre ; le labyrinthe mene au coffre.
    #[test]
    fn chaque_lieu_se_trouve_en_moins_de_vingt_minutes() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let mut loin = Vec::new();
        for h in HALTES {
            // Des departs pris dans ses contrees.
            let mut departs = 0;
            let mut pire = 0;
            for k in 0..40_000i32 {
                let (x, z) = (-((hash(k, 1, 0, 21) % 12_000) as i32), (hash(k, 2, 0, 21) % 6_000) as i32 - 3_000);
                if !h.sorte.contrees.contains(&super::super::colonne(seed, x, z).1) {
                    continue;
                }
                departs += 1;
                let d = chercher(seed, h.mot, x, z, 6_720).map_or(i32::MAX, |p| (p[0] - x).abs().max((p[2] - z).abs()));
                pire = pire.max(d);
                if departs >= 8 {
                    break;
                }
            }
            if departs == 0 || pire > 6_720 {
                loin.push((h.mot, departs, pire));
            }
        }
        assert!(loin.is_empty(), "{loin:?}");
    }

    #[test]
    fn les_lieux_se_batissent() {
        for g in 0..6 {
            for (mot, q) in maquettes(g * 77) {
                assert!(q.dim[0].max(q.dim[2]) <= 2 * PORTEE, "{mot} est trop grand");
                let coffres = q.cases.iter().flatten().filter(|c| c.0 == CHEST).count();
                assert_eq!(coffres == 0, matches!(mot, "pont_couvert" | "village_des_falaises" | "grange") && coffres == 0, "{mot} : {coffres} coffres");
            }
            // Le coeur du labyrinthe se rejoint depuis l'entree.
            let n = 33usize;
            let m = dedale(g, n);
            let mut vus = vec![vec![false; n]; n];
            let mut file = vec![(n / 2 / 2 * 2 + 1, 0usize)];
            while let Some((x, z)) = file.pop() {
                if vus[z][x] {
                    continue;
                }
                vus[z][x] = true;
                for (a, c) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (u, v) = (x as i32 + a, z as i32 + c);
                    if (0..n as i32).contains(&u) && (0..n as i32).contains(&v) && !m[v as usize][u as usize] {
                        file.push((u as usize, v as usize));
                    }
                }
            }
            assert!((14..=18).any(|z| (14..=18).any(|x| vus[z][x])), "{g}");
        }
    }
}
