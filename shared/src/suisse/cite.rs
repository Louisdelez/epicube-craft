//! La grande ville de la Suisse vers 1900 (lot G6) : un quadrillage de seize paves, comme celle d'Amerique, mais basse,
//! claire et pavee. Des ilots a cour, leurs arcades et leurs balcons de fer ; une ligne de tram au milieu de chaque
//! avenue du nord au sud ; un quai le long du canal ; la gare de verre, l'universite sous son dome, le marche couvert,
//! le grand hotel et la cathedrale. Les rues ne se peignent pas : `rue` les calcule, colonne par colonne.
use super::bourgs::{b, COFFRE};
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::*;
use crate::trade::profession_of_site;
use crate::usa::bourgs::{arbre, echelle, kiosque, meuble};
use crate::util::hash;
use crate::villages::{forme, Chantier, Maquette, Quadrillage, MX, MZ, X, Z};
use crate::woods as w;
use std::rc::Rc;

/// La ville s'etend a `DEMI` blocs de son centre ; le terrain la rejoint en `PENTE` blocs.
pub const DEMI: i32 = 79;
pub const PENTE: i32 = 26;
pub(super) static PLAN: Quadrillage = Quadrillage { demi: DEMI, pente: PENTE, rue };
/// D'une avenue a la suivante, et la largeur d'un pave.
const PAS: i32 = 38;
const PAVE: i32 = 27;
/// L'avenue du canal (son numero, d'est en ouest).
const CANAL: i32 = 1;

fn maille(u: i32) -> i32 {
    (u + PAS / 2 - 1).rem_euclid(PAS) - PAS / 2 + 1
}

/// Le numero de l'avenue dont (u) est le plus pres.
fn avenue(u: i32) -> i32 {
    (u + PAS / 2 - 1).div_euclid(PAS)
}

/// Le sol de la rue en (u, v), et ce qui s'y dresse ; None sous les paves.
pub(super) fn rue(u: i32, v: i32) -> Option<(B, [(B, u8); 4])> {
    if u.abs().max(v.abs()) > DEMI {
        return None;
    }
    let (a, c) = (maille(u), maille(v));
    let (da, dc) = (a.abs(), c.abs());
    let mut pose = [(AIR, 0); 4];
    if da > 5 && dc > 5 {
        return None;
    }
    // Le canal : quatre blocs d'eau entre deux quais, et un pont a chaque avenue.
    if avenue(v) == CANAL && dc <= 5 && da > 5 {
        let sol = match dc {
            0..=2 => WATER,
            3 => b(MOLASSE_TAILLEE),
            _ => b(DALLES_GNEISS),
        };
        let long = hash(u, 0x5D1, avenue(u), 3) % 7;
        match (dc, a.rem_euclid(9)) {
            (3, 4) => pose[0] = (BITTE, 0),
            (3, _) if long < 5 => pose[0] = (BALCON_FER, 0),
            (5, 0) => (pose[0], pose[1]) = ((REVERBERE, 0), (REVERBERE, DOOR_UPPER)),
            (5, 6) => pose[0] = (BANC, if c > 0 { MZ } else { Z }),
            _ => {}
        }
        return Some((sol, pose));
    }
    if da <= 3 || dc <= 3 {
        // La chaussee pavee ; au milieu des avenues du nord au sud, la voie du tram, sans coupure aux carrefours.
        if da == 0 {
            pose[0] = (VOIE_TRAM, Z);
        }
        let bande = da == 3 || dc == 3 && da > 3;
        return Some((if bande { b(MOLASSE_TAILLEE) } else if hash(u, 0x5D2, v, 1) % 9 == 0 { GRAVEL } else { COBBLE }, pose));
    }
    let sol = if da == 4 || dc == 4 { b(MOLASSE_TAILLEE) } else { b(DALLES_GNEISS) };
    let (long, sens, tram) = if da == 4 && dc > 5 { (c, if a > 0 { X } else { MX }, true) } else if dc == 4 && da > 5 { (a, if c > 0 { Z } else { MZ }, false) } else { return Some((sol, pose)) };
    match long {
        -13 | 0 | 13 => (pose[0], pose[1]) = ((REVERBERE, 0), (REVERBERE, DOOR_UPPER)),
        // Les mats du tram, leur bras vers la voie.
        -7 | 7 if tram => {
            let s = if a > 0 { MX } else { X };
            (pose[0], pose[1]) = ((MAT_TRAM, s), (MAT_TRAM, s | DOOR_UPPER));
        }
        4 | 5 if !tram => pose[0] = (BANC, sens),
        // L'arret : le tableau des heures sur son pied.
        -10 if tram && a > 0 => (pose[0], pose[1]) = ((BANC, sens), (AIR, 0)),
        _ => {}
    }
    Some((sol, pose))
}

/// Une voiture de tram a l'arret, sur sa voie : bleue et creme, ses banquettes de bois.
fn tram(g: u32) -> Rc<Maquette> {
    let mut q = Maquette::new(3, 6, 9);
    q.leger = true;
    let bas = crate::dyes::concrete([11, 13, 14][(g % 3) as usize]);
    let haut = crate::dyes::concrete(0);
    q.plein([0, 1, 1], [2, 1, 7], bas);
    q.plein([1, 1, 0], [1, 1, 8], forme(TOIT_ARDOISE_NOIRE, SLAB));
    for z in 1..=7 {
        for x in [0, 2] {
            q.mets(x, 2, z, if z == 4 { AIR } else { bas });
            q.mets(x, 3, z, if z == 4 { AIR } else if z % 3 == 1 { haut } else { GLASS });
            q.mets(x, 4, z, haut);
        }
        q.plein([1, 2, z], [1, 4, z], AIR);
    }
    for z in [1, 7] {
        q.mets(1, 3, z, GLASS);
        q.mets(1, 2, z, bas);
        q.mets(1, 4, z, haut);
    }
    q.plein([0, 5, 1], [2, 5, 7], forme(TOIT_ARDOISE_NOIRE, SLAB));
    meuble(&mut q, 1, 2, 2, BANC, Z);
    meuble(&mut q, 1, 2, 6, BANC, MZ);
    q.mets(1, 4, 4, PLAFONNIER);
    Rc::new(q)
}

fn pave(sol: B, h: i32) -> Maquette {
    let mut q = Maquette::new(PAVE, h, PAVE);
    q.plein([0, 1, 0], [PAVE - 1, h - 1, PAVE - 1], AIR);
    q.plein([0, 0, 0], [PAVE - 1, 0, PAVE - 1], sol);
    q
}

/// Un ilot : quatre corps de batiment autour d'une cour plantee ; des arcades en bas, trois etages, un toit d'ardoise.
fn ilot(g: u32, postes: [Option<(B, &'static str)>; 2]) -> Rc<Maquette> {
    let n = PAVE;
    let e = 4 + (g % 2) as i32;
    let haut = 4 * e;
    let mut q = pave(b(DALLES_GNEISS), haut + 8);
    q.toit = TOIT_ARDOISE_NOIRE;
    let mur = [b(MOLASSE), b(CREPI_BLANC), b(CALCAIRE_JAUNE), b(MOLASSE_TAILLEE)][(g >> 2) as usize % 4];
    let coin = [b(MOLASSE_TAILLEE), b(CALCAIRE_JAUNE_TAILLE)][(g >> 4) as usize % 2];
    // La cour fait onze blocs ; les corps, huit.
    let (a, z, c0, c1) = (0, n - 1, 8, n - 9);
    q.murs([a, 1, a], [z, haut, z], mur);
    q.murs([c0, 1, c0], [c1, haut, c1], mur);
    for k in 1..=e {
        q.plein([a + 1, 4 * k, a + 1], [z - 1, 4 * k, z - 1], w::planks(w::NOYER));
        q.murs([a, 4 * k, a], [z, 4 * k, z], coin);
    }
    q.plein([c0 + 1, 1, c0 + 1], [c1 - 1, haut + 6, c1 - 1], AIR);
    q.murs([c0, 1, c0], [c1, haut, c1], mur);
    q.plein([c0 + 1, 0, c0 + 1], [c1 - 1, 0, c1 - 1], GRASS);
    arbre(&mut q, n / 2, n / 2, w::TILLEUL, 7);
    bassin(&mut q, n / 2, c1 - 2);
    // Les arcades du rez-de-chaussee : un trottoir couvert sur les quatre faces.
    for i in a..=z {
        let pilier = i % 4 == 1 || i == a || i == z;
        for (x, zz) in [(i, a), (i, z), (a, i), (z, i)] {
            q.plein([x, 1, zz], [x, 3, zz], if pilier { coin } else { AIR });
        }
    }
    let (r, s) = (a + 2, z - 2);
    q.murs([r, 1, r], [s, 3, s], mur);
    for i in r + 1..s {
        let vitre = i % 4 != 1 && i % 4 != 3;
        for (x, zz) in [(i, r), (i, s), (r, i), (s, i)] {
            if vitre {
                q.plein([x, 2, zz], [x, 3, zz], GLASS);
            }
        }
    }
    // Les etages : une fenetre sur trois blocs, un balcon de fer sur deux au premier.
    for k in 1..e {
        for i in (a + 2..z - 1).step_by(3) {
            for (x, zz, bx, bz) in [(i, a, 0, 0), (i, z, 0, 0), (a, i, 0, 0), (z, i, 0, 0)] {
                let _ = (bx, bz);
                q.plein([x, 4 * k + 2, zz], [x, 4 * k + 3, zz], GLASS);
                if k == 1 {
                    q.mets(x, 4 * k + 1, zz, BALCON_FER);
                }
            }
            if (c0 + 2..c1 - 1).contains(&i) {
                for (x, zz) in [(i, c0), (i, c1), (c0, i), (c1, i)] {
                    q.plein([x, 4 * k + 2, zz], [x, 4 * k + 3, zz], GLASS);
                }
            }
        }
        // Les cloisons entre les quatre corps, leurs lits et leurs lampes.
        for (x, zz) in [(3, 3), (3, n - 5), (n - 6, 3), (n - 6, n - 5)] {
            q.lit(x + 1, 4 * k + 1, zz, MX);
            q.pend(x + 1, 4 * k + 3, zz + 1);
            if k == 1 {
                meuble(&mut q, x + 2, 4 * k + 1, zz, [POELE, VAISSELIER, HORLOGE_HAUTE, MIROIR][(g as i32 + x) as usize % 4], MX);
            }
        }
    }
    // L'escalier : une echelle dans un coin de cour, a chaque etage.
    q.plein([c0 - 1, 1, c0 - 1], [c0 - 1, haut, c0 - 1], AIR);
    echelle(&mut q, c0 - 1, c0 - 1, 1, 4 * (e - 1) + 1);
    q.mets(c0 - 1, 0, c0, mur);
    q.plein([c0 - 1, 1, c0], [c0 - 1, haut, c0], mur);
    // Le porche de la cour.
    for zz in [c1, s, z] {
        q.plein([n / 2, 1, zz], [n / 2, 3, zz], AIR);
    }
    q.porte(n / 2, 1, s, w::NOYER, MZ);
    q.plein([n / 2, 3, s], [n / 2, 3, s], mur);
    // Les deux boutiques, face a la rue.
    for (k, p) in postes.into_iter().enumerate() {
        let Some((bloc, nom)) = p else { continue };
        let x = 7 + 12 * k as i32;
        q.porte(x, 1, r, w::NOYER, Z);
        q.mets(x, 3, r, mur);
        q.enseigne(x, 3, r - 1, nom);
        meuble(&mut q, x + 2, 1, r + 3, bloc, MZ);
        q.plein([x + 3, 1, r + 3], [x + 4, 1, r + 3], w::planks(w::NOYER));
        q.mets(x + 4, 2, r + 3, LAMPE_PETROLE);
        q.pend(x + 1, 3, r + 2);
        q.metier = q.metier.or(profession_of_site(bloc));
    }
    q.met(c1 + 2, 5, 3, CHEST, COFFRE);
    // Le toit : une mansarde d'ardoise, ses lucarnes, des cheminees.
    for k in 0..4 {
        q.murs([a + k, haut + 1 + k, a + k], [z - k, haut + 1 + k, z - k], b(TOIT_ARDOISE_NOIRE));
        q.murs([c0 - k, haut + 1 + k, c0 - k], [c1 + k, haut + 1 + k, c1 + k], b(TOIT_ARDOISE_NOIRE));
        if k == 1 {
            for i in (4..n - 4).step_by(6) {
                for (x, zz) in [(i, 1), (i, z - 1), (1, i), (z - 1, i)] {
                    q.mets(x, haut + 2, zz, GLASS);
                }
            }
        }
    }
    for (x, zz) in [(4, 13), (n - 5, 13), (13, 4)] {
        q.plein([x, haut + 5, zz], [x, haut + 7, zz], b(TUILE_PLATE));
    }
    Rc::new(q)
}

fn bassin(q: &mut Maquette, x: i32, z: i32) {
    for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |c| (a, c))) {
        q.mets(x + dx, 1, z + dz, if (dx, dz) == (0, 0) { WATER } else { forme(MOLASSE_TAILLEE, WALL) });
    }
}

/// La gare : deux ailes de pierre, une halle de fer et de verre, l'horloge, quatre voies.
fn gare() -> Rc<Maquette> {
    let n = PAVE;
    let mut q = pave(b(DALLES_GNEISS), 24);
    let (mur, mi) = (b(MOLASSE_TAILLEE), n / 2);
    q.murs([0, 1, 1], [n - 1, 9, 9], mur);
    q.plein([1, 10, 2], [n - 2, 10, 8], b(TOIT_ARDOISE_NOIRE));
    q.murs([0, 10, 1], [n - 1, 10, 9], b(MARBRE_POLI));
    // Trois grandes portes, l'horloge sous son fronton.
    for x in [mi - 4, mi, mi + 4] {
        for z in [1, 9] {
            q.plein([x - 1, 1, z], [x + 1, 5, z], AIR);
            q.plein([x - 1, 5, z], [x + 1, 6, z], GLASS);
        }
    }
    for x in [2, 5, n - 6, n - 3] {
        for y in [2, 6] {
            q.plein([x, y, 1], [x, y + 1, 1], GLASS);
            q.plein([x, y, 9], [x, y + 1, 9], GLASS);
        }
    }
    q.plein([mi - 3, 10, 1], [mi + 3, 13, 1], mur);
    q.plein([mi - 1, 14, 1], [mi + 1, 14, 1], b(MARBRE_POLI));
    q.met(mi, 12, 0, HORLOGE_GARE, MZ);
    q.enseigne(mi, 8, 0, "GARE CENTRALE");
    q.met(mi, 7, 10, HORLOGE_GARE, Z);
    // Le hall : les guichets, le tableau des heures, les bancs, les malles.
    meuble(&mut q, 3, 1, 5, POSTE_GUICHET, X);
    q.metier = profession_of_site(POSTE_GUICHET);
    q.plein([3, 1, 3], [3, 1, 4], w::planks(w::NOYER));
    for x in [mi - 6, mi + 6] {
        q.met(x, 7, 5, LUSTRE, 0);
        q.plein([x, 8, 5], [x, 9, 5], w::fence(w::NOYER));
        meuble(&mut q, x, 1, 5, BANC, MZ);
    }
    for y in 2..=3 {
        meuble(&mut q, n - 2, y, 5, TABLEAU_HEURES, MX);
    }
    meuble(&mut q, n - 3, 1, 8, BAGAGES, MZ);
    q.lit(3, 1, 8, MX);
    // La halle : des arcs de fonte et du verre, au-dessus des voies.
    for z in 10..n {
        for x in 0..n {
            let d = (x - mi).abs() as f32 / mi as f32;
            let y = 7 + ((1.0 - d * d).max(0.0).sqrt() * 9.0) as i32;
            if z % 6 == 4 {
                q.mets(x, y, z, FONTE_OUVRAGEE);
                if d > 0.99 {
                    q.plein([x, 1, z], [x, y, z], FONTE_OUVRAGEE);
                }
            } else {
                q.mets(x, y, z, GLASS);
            }
        }
    }
    for x in [4, 9, 17, 22] {
        for z in 11..n {
            q.mets(x, 0, z, GRAVEL);
            q.met(x, 1, z, if z == 11 { IRON_BLOCK } else { RAIL }, (z != 11) as u8);
        }
    }
    for z in [14, 20] {
        meuble(&mut q, mi, 1, z, BANC, X);
        meuble(&mut q, mi + 1, 1, z + 2, BAGAGES, X);
    }
    Rc::new(q)
}

/// L'universite : un peristyle, la bibliotheque, l'observatoire sous le dome de cuivre vert.
fn universite() -> Rc<Maquette> {
    let n = PAVE;
    let mut q = pave(b(DALLES_GNEISS), 30);
    let (mur, mi) = (b(CALCAIRE_JAUNE_TAILLE), n / 2);
    q.murs([1, 1, 5], [n - 2, 12, n - 2], mur);
    q.plein([2, 0, 6], [n - 3, 0, n - 3], b(MARBRE_POLI));
    for y in [6, 12] {
        q.plein([2, y, 6], [n - 3, y, n - 3], w::planks(w::NOYER));
    }
    // Le peristyle : huit colonnes de marbre, le fronton.
    for x in (2..n - 1).step_by(3) {
        q.plein([x, 1, 2], [x, 9, 2], b(MARBRE_POLI));
    }
    q.plein([1, 10, 1], [n - 2, 10, 5], b(MARBRE_POLI));
    for k in 0..6 {
        q.plein([1 + 2 * k, 11 + k, 2], [n - 2 - 2 * k, 11 + k, 3], b(MARBRE_POLI));
    }
    q.plein([0, 0, 0], [n - 1, 0, 3], b(MARBRE_BLANC));
    for x in [mi - 1, mi + 1] {
        q.porte(x, 1, 5, w::NOYER, Z);
    }
    q.enseigne(mi, 4, 4, "UNIVERSITÉ");
    for y in [2, 8] {
        for i in (3..n - 3).step_by(4) {
            if (i - mi).abs() > 2 || y > 6 {
                q.plein([i, y, 5], [i, y + 2, 5], GLASS);
            }
            q.plein([i, y, n - 2], [i, y + 2, n - 2], GLASS);
            if i > 6 {
                for x in [1, n - 2] {
                    q.plein([x, y, i], [x, y + 2, i], GLASS);
                }
            }
        }
    }
    // Des rangs de livres et des tables ; en haut, le telescope et les cristaux.
    for x in (3..n - 3).step_by(4) {
        if (x - mi).abs() > 2 {
            q.plein([x, 1, 12], [x, 3, 20], BOOKSHELF);
            meuble(&mut q, x + 1, 1, 9, TABLE_FERME, MZ);
            meuble(&mut q, x + 1, 1, 10, CHAISE, MZ);
        }
    }
    meuble(&mut q, mi, 1, 14, ETAU_CRISTAUX, MZ);
    q.metier = profession_of_site(ETAU_CRISTAUX);
    for z in [10, 18] {
        q.met(mi, 5, z, LUSTRE, 0);
    }
    echelle(&mut q, n - 3, n - 3, 1, 13);
    q.lit(4, 7, n - 4, MX);
    q.lit(4, 7, n - 6, MX);
    q.met(3, 7, n - 9, CHEST, COFFRE);
    // Le dome.
    for y in 0..=9i32 {
        let r = ((81 - y * y).max(0) as f32).sqrt();
        for dz in -9..=9i32 {
            for dx in -9..=9i32 {
                let d = ((dx * dx + dz * dz) as f32).sqrt();
                if d <= r + 0.4 && d > r - 1.1 {
                    q.mets(mi + dx, 13 + y, 15 + dz, if y == 0 { b(MARBRE_POLI) } else { b(CUIVRE_VERT) });
                }
            }
        }
    }
    q.plein([mi, 14, 5 + 1], [mi, 15, 7], GLASS);
    q.mets(mi, 23, 15, forme(MARBRE_BLANC, WALL));
    meuble(&mut q, mi, 13, 13, TELESCOPE, MZ);
    q.pend(mi, 21, 15);
    Rc::new(q)
}

/// Le marche couvert : une halle de fonte et de verre, ses etals.
fn marche() -> Rc<Maquette> {
    let n = PAVE;
    let mut q = pave(b(MOLASSE_TAILLEE), 15);
    for x in (2..n).step_by(5) {
        for z in (2..n).step_by(5) {
            q.plein([x, 1, z], [x, 6, z], FONTE_OUVRAGEE);
            if (x + z) % 2 == 0 {
                q.met(x + 1, 6, z, LANTERN, 1);
                q.mets(x + 1, 7, z, IRON_BLOCK);
            }
        }
    }
    for k in 0..6 {
        let m = if k % 2 == 0 { GLASS } else { b(CUIVRE_VERT) };
        q.murs([1 + 2 * k, 7 + k, 1 + 2 * k], [n - 2 - 2 * k, 7 + k, n - 2 - 2 * k], m);
        q.murs([2 + 2 * k, 7 + k, 2 + 2 * k], [n - 3 - 2 * k, 7 + k, n - 3 - 2 * k], m);
    }
    // Les etals : un comptoir, sa marchandise, sa toile.
    let etals: [[B; 3]; 6] = [[MEULE_ALPAGE, MEULE_PLAINE, MEULE_MONTAGNE], [TARU, GERANIUMS, TARU], [CONCHE, TARU, BROYEUR], [FOUR_PAIN, TARU, TARU], [BOTTE_FOIN, BOILLE, TARU], [METIER_BRODER, crate::dyes::wool(14), crate::dyes::wool(11)]];
    for (k, e) in etals.into_iter().enumerate() {
        let (x, z) = (4 + (k as i32 % 3) * 8, 6 + (k as i32 / 3) * 11);
        for (i, bl) in e.into_iter().enumerate() {
            q.mets(x + i as i32, 1, z, w::planks(w::EPICEA));
            meuble(&mut q, x + i as i32, if profession_of_site(bl).is_some() { 1 } else { 2 }, z, bl, MZ);
            q.mets(x + i as i32, 4, z, crate::dyes::carpet(if (i + k) % 2 == 0 { 14 } else { 0 }));
            q.mets(x + i as i32, 3, z, w::slab(w::EPICEA));
        }
        for i in [-1, 3] {
            q.plein([x + i, 1, z], [x + i, 3, z], w::fence(w::EPICEA));
        }
    }
    q.metier = profession_of_site(FOUR_PAIN);
    q.enseigne(13, 5, 0, "HALLES");
    q.mets(13, 5, 1, IRON_BLOCK);
    Rc::new(q)
}

/// La cathedrale : la nef de molasse, deux tours, la rosace et les vitraux.
fn cathedrale() -> Rc<Maquette> {
    let n = PAVE;
    let mut q = pave(b(DALLES_GNEISS), 44);
    q.toit = TOIT_ARDOISE_NOIRE;
    let (mur, mi) = (b(MOLASSE), n / 2);
    q.murs([5, 1, 4], [n - 6, 14, n - 2], mur);
    q.toit_z(4, n - 5, 5, n - 1, 15, mur);
    for z in (8..n - 3).step_by(4) {
        for x in [5, n - 6] {
            q.plein([x, 4, z], [x, 11, z], if z % 8 == 0 { VITRAIL_ALPESTRE } else { VITRAIL_BLEU });
            // Les contreforts.
            let d = if x == 5 { -1 } else { 1 };
            q.plein([x + d, 1, z + 2], [x + d, 11, z + 2], b(MOLASSE_TAILLEE));
            q.plein([x + 2 * d, 1, z + 2], [x + 2 * d, 7, z + 2], b(MOLASSE_TAILLEE));
        }
    }
    // Les deux tours et leurs fleches de cuivre.
    for (k, x) in [4, n - 9].into_iter().enumerate() {
        let haut = 24 + 4 * k as i32;
        q.murs([x, 1, 2], [x + 4, haut, 6], b(MOLASSE_TAILLEE));
        q.plein([x + 1, 1, 3], [x + 3, haut - 1, 5], AIR);
        for y in (6..haut - 2).step_by(6) {
            for (a, c) in [(x + 2, 2), (x, 4), (x + 4, 4)] {
                q.plein([a, y, c], [a, y + 2, c], AIR);
            }
        }
        q.mets(x + 2, haut - 5, 4, w::planks(w::NOYER));
        q.met(x + 2, haut - 4, 4, CLOCHE, 0);
        for i in 0..5 {
            let r = 2 - i / 2;
            q.plein([x + 2 - r, haut + 1 + 2 * i, 4 - r], [x + 2 + r, haut + 2 + 2 * i, 4 + r], b(CUIVRE_VERT));
        }
        q.mets(x + 2, haut + 11, 4, FONTE_OUVRAGEE);
    }
    // Le portail et la rosace.
    q.plein([mi - 2, 1, 4], [mi + 2, 6, 4], b(MOLASSE_TAILLEE));
    for x in [mi - 1, mi + 1] {
        q.porte(x, 1, 4, w::NOYER, Z);
    }
    for (dx, dy) in (-2i32..=2).flat_map(|a| (-2i32..=2).map(move |c| (a, c))) {
        if dx.abs() + dy.abs() < 4 {
            q.mets(mi + dx, 10 + dy, 4, if (dx + dy) % 2 == 0 { VITRAIL_ROSE } else { VITRAIL_DORE });
        }
    }
    for z in (8..n - 6).step_by(2) {
        for x in [8, 9, 10, 11, n - 12, n - 11, n - 10, n - 9] {
            q.met(x, 1, z, BANC, Z);
        }
    }
    q.plein([mi - 2, 1, n - 5], [mi + 2, 1, n - 5], b(MARBRE_POLI));
    q.lit(7, 1, n - 3, MX);
    for z in [10, 18] {
        q.met(mi, 13, z, LUSTRE, 0);
        q.plein([6, 14, z], [n - 7, 14, z], w::planks(w::NOYER));
    }
    Rc::new(q)
}

/// Le parc : des allees, le kiosque a musique, des tilleuls, des bancs.
fn parc(g: u32) -> Rc<Maquette> {
    let n = PAVE;
    let mut q = pave(GRASS, 14);
    for i in 0..n {
        for k in -1..=1 {
            q.mets(i, 0, n / 2 + k, GRAVEL);
            q.mets(n / 2 + k, 0, i, GRAVEL);
        }
    }
    let mut petit = Maquette::new(17, 14, 17);
    kiosque(&mut petit, w::MELEZE, CUIVRE_VERT);
    for y in 0..14 {
        for z in 0..17 {
            for x in 0..17 {
                if let Some((bl, m)) = petit.case([x, y, z]) {
                    q.met(x + 5, y, z + 5, bl, m);
                }
            }
        }
    }
    for (k, (x, z)) in [(4, 4), (n - 5, 4), (4, n - 5), (n - 5, n - 5)].into_iter().enumerate() {
        arbre(&mut q, x, z, if (g >> k) & 1 == 0 { w::TILLEUL } else { w::HETRE }, 7);
        meuble(&mut q, x, 1, n / 2 + if z < n / 2 { -3 } else { 3 }, BANC, if z < n / 2 { Z } else { MZ });
    }
    Rc::new(q)
}

pub(super) fn batir(c: &mut Chantier) {
    let g = c.graine;
    c.axe = 0;
    let coin = |k: i32| k * PAS + 6;
    let mut boutiques = [
        (ETABLI_HORLOGER, "HORLOGERIE"), (CONCHE, "CHOCOLATERIE"), (POSTE_GUICHET, "POSTE"), (METIER_BRODER, "BRODERIES"), (FOUR_PAIN, "BOULANGERIE"), (CHAUDRON_CUIVRE, "FROMAGES"),
        (PRESSOIR_VIN, "ÉPICERIE"), (ETABLI_GOUGES, "ÉBÉNISTE"), (BUREAU_GUIDES, "CLUB DES CIMES"), (BANC_TRAITE, "LAITERIE"), (CHEVALET, "MENUISERIE"), (ETAU_CRISTAUX, "MINÉRAUX"),
        (ETABLI_HORLOGER, "MONTRES"), (CONCHE, "CONFISEUR"), (FOUR_PAIN, "TEA-ROOM"), (METIER_BRODER, "MODES"),
    ].into_iter();
    for kv in -2..2 {
        for ku in -2..2 {
            let (u, v) = (coin(ku), coin(kv));
            let r = hash(ku, 0x5D3, kv, g);
            let q = match (ku, kv) {
                (0, 0) => parc(r),
                (-1, 0) => gare(),
                (0, -1) => universite(),
                (-1, -1) => marche(),
                (1, 0) => cathedrale(),
                (1, -1) => {
                    // L'hotel, plus long qu'un pave, garde sa facade sur l'avenue : on prend sa version de ville.
                    ilot(r, [Some((RECEPTION, "HÔTEL DES ALPES")), boutiques.next()])
                }
                _ => ilot(r, [boutiques.next(), boutiques.next()]),
            };
            let ok = c.poser(&q, [u, v], 0, [u, v]);
            debug_assert!(ok, "un pave deja pris");
        }
    }
    // Les trams a l'arret, sur trois avenues.
    for (k, (u, v)) in [(0, -20), (-PAS, 18), (PAS, -24)].into_iter().enumerate() {
        c.poser(&tram(g >> k), [u - 1, v - 4], 0, [u, v]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;
    use crate::villages::{autour, chercher_sorte};

    /// G6 : la ville a ses paves, ses trams, ses quais, sa gare, de quoi loger ses gens ; et un chunk de ville ne coute
    /// guere plus qu'un chunk de campagne.
    #[test]
    fn la_ville_a_ses_trams_et_ne_ralentit_pas() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        let s = chercher_sorte(seed, 0, 0, 24_000, |s| s.plat()).expect("une grande ville");
        let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
        let (lits, _) = v.compte();
        let compte = |b: B| v.batis.iter().flat_map(|x| x.maquette.cases.iter().flatten()).filter(|c| c.0 == b).count();
        assert!(v.batis.len() >= 19 && lits > 60, "{} batiments, {lits} lits", v.batis.len());
        for f in super::super::metiers::METIERS {
            assert!(compte(f.poste) > 0, "pas de {}", f.nom);
        }
        let mut sols: std::collections::HashMap<B, usize> = Default::default();
        for (u, v) in (-DEMI..=DEMI).flat_map(|u| (-DEMI..=DEMI).map(move |v| (u, v))) {
            if let Some((sol, p)) = rue(u, v) {
                *sols.entry(sol).or_default() += 1;
                for (b, _) in p {
                    *sols.entry(b).or_default() += 1;
                }
            }
        }
        assert!([WATER, VOIE_TRAM, MAT_TRAM, BITTE, REVERBERE, BANC].iter().all(|b| sols.get(b).is_some_and(|n| *n >= 8)), "{sols:?}");
        let (cx, cz) = (s[0].div_euclid(16), s[2].div_euclid(16));
        let _ = crate::suisse::chunk(seed, cx, cz);
        let temps = |dx: i32| {
            let t = std::time::Instant::now();
            for k in 0..16 {
                std::hint::black_box(crate::suisse::chunk(seed, cx + dx + k % 4, cz - 2 + k / 4));
            }
            t.elapsed().as_secs_f64() / 16.0 * 1000.0
        };
        let (ville, campagne) = (temps(-2), temps(40));
        println!("un chunk de ville : {ville:.1} ms ; de campagne : {campagne:.1} ms ; la ville est en {s:?}");
        assert!(ville < campagne * 3.0 + 20.0, "{ville:.1} ms contre {campagne:.1}");
    }
}
