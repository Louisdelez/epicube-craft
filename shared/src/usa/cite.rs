//! La grande ville art deco (lot H8) : un quadrillage de seize paves de 27 blocs, des avenues de bitume, et des
//! gratte-ciel a gradins. Tout y est plat : la ville choisit son sol, et le terrain la rejoint (voir `villages::vise`).
//! Une tour n'est peinte qu'une fois par ville, quel que soit le nombre de chunks qui la demandent ; les rues, les
//! trottoirs et leur mobilier ne sont pas peints du tout : `rue` les calcule, colonne par colonne.
use super::bourgs::{arbre, echelle, losange, meuble, Avant, Patron, Style, Toit};
use super::villages::{forme, *};
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::trade::profession_of_site;
use crate::util::hash;
use crate::woods as w;
use std::rc::Rc;

/// La ville s'etend a `DEMI` blocs de son centre ; le terrain la rejoint en `PENTE` blocs.
pub const DEMI: i32 = 79;
pub const PENTE: i32 = 26;
/// Son plan, pour le moteur des villages.
pub(super) static PLAN: Quadrillage = Quadrillage { demi: DEMI, pente: PENTE, rue };
/// D'une avenue a la suivante, et la largeur d'un pave.
const PAS: i32 = 38;
const PAVE: i32 = 27;

fn b(f: usize) -> B {
    ishi::block(f)
}

/// Ou l'on est dans la maille : de -18 a 19, 0 au milieu de l'avenue.
fn maille(u: i32) -> i32 {
    (u + PAS / 2 - 1).rem_euclid(PAS) - PAS / 2 + 1
}

/// Le sol de la rue en (u, v), et ce qui s'y dresse : `None` sous les paves. Le repere est celui du monde, au centre.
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
    if da <= 3 || dc <= 3 {
        // La chaussee : la ligne du milieu, les passages pour pietons aux carrefours.
        let croise = da <= 3 && dc <= 3;
        let ligne = !croise && ((da == 0 && c.rem_euclid(4) < 2) || (dc == 0 && a.rem_euclid(4) < 2));
        let passage = !croise && (da <= 3 && dc == 5 && a.rem_euclid(2) == 0 || dc <= 3 && da == 5 && c.rem_euclid(2) == 0);
        return Some((if passage || ligne { b(PLATRE) } else { BITUME }, pose));
    }
    let sol = if da == 4 || dc == 4 { b(GRANITE_GRIS_TAILLE) } else { b(BETON) };
    // Le mobilier, au bord du trottoir.
    let (long, sens) = if da == 4 && dc > 5 { (c, if a > 0 { X } else { MX }) } else if dc == 4 && da > 5 { (a, if c > 0 { Z } else { MZ }) } else { return Some((sol, pose)) };
    let cote = (a > 0) as i32 + 2 * (c > 0) as i32 + hash(u.div_euclid(PAS), 0x5C1, v.div_euclid(PAS), 7) as i32 % 3;
    match long {
        -13 | 0 | 13 => {
            pose[0] = (REVERBERE, 0);
            pose[1] = (REVERBERE, DOOR_UPPER);
        }
        7 if cote % 3 == 0 => pose[0] = (BOUCHE_INCENDIE, sens),
        -6 if cote % 3 == 1 => pose[0] = (BOITE_LETTRES, sens),
        9 | 10 if cote % 3 == 2 => pose[0] = (BANC, sens),
        -18 if cote % 2 == 0 => {
            pose[0] = (SIGNAL, sens);
            pose[1] = (SIGNAL, sens | DOOR_UPPER);
        }
        _ => {}
    }
    Some((sol, pose))
}

/// Une tour : ses gradins, son couronnement, sa fleche.
struct Tour {
    mur: B,
    /// Les montants qui filent du trottoir au sommet.
    raie: B,
    /// Les allegues entre deux fenetres.
    bandeau: B,
    couronne: B,
    /// La hauteur ou chaque gradin s'arrete, en etages de quatre blocs.
    gradins: &'static [i32],
    fleche: i32,
    nom: &'static str,
}

/// Les tours, en trois airs : la pierre claire et son chrome, la brique brune, le granite noir et or.
const TOURS: &[Tour] = &[
    Tour { mur: ishi::NEUVES + (CALCAIRE_TAILLE - SEVENTH) as B * 4, raie: CHROME, bandeau: FRISE_DECO, couronne: CHROME, gradins: &[5, 12, 19, 24, 27], fleche: 26, nom: "CHRYSANTHEMUM TOWER" },
    Tour { mur: ishi::NEUVES + (BRIQUE_BRUNE - SEVENTH) as B * 4, raie: ishi::NEUVES + (CALCAIRE_TAILLE - SEVENTH) as B * 4, bandeau: FRISE_DECO, couronne: ishi::NEUVES + (TERRE_CUITE - SEVENTH) as B * 4, gradins: &[4, 10, 15, 18], fleche: 14, nom: "UNION TRUST" },
    Tour { mur: ishi::NEUVES + (GRANITE_NOIR - SEVENTH) as B * 4, raie: FRISE_DECO, bandeau: ENSEIGNE_DOREE, couronne: GOLD_BLOCK, gradins: &[6, 14, 20], fleche: 12, nom: "RADIATOR BUILDING" },
    Tour { mur: ishi::NEUVES + (BETON - SEVENTH) as B * 4, raie: ishi::NEUVES + (GRANITE_NOIR - SEVENTH) as B * 4, bandeau: CHROME, couronne: FRISE_DECO, gradins: &[3, 8, 12, 15, 17], fleche: 20, nom: "EXCHANGE" },
];

fn tour(t: &Tour, g: u32) -> Rc<Maquette> {
    let n = PAVE;
    let etages = *t.gradins.last().unwrap();
    let haut = etages * 4 + 2;
    let mut q = Maquette::new(n, haut + t.fleche + 8, n);
    let mi = n / 2;
    q.plein([0, 0, 0], [n - 1, 0, n - 1], b(BETON));
    let mut bas = 0;
    for (k, &fin) in t.gradins.iter().enumerate() {
        let r = k as i32 * 2 + 1;
        let (a, z) = (r, n - 1 - r);
        for e in bas..fin {
            let y = e * 4 + 1;
            // Les quatre faces : une raie tous les trois blocs, deux fenetres entre deux, un bandeau a l'etage.
            for i in a..=z {
                let coin = i == a || i == z;
                let raie = coin || (i - mi) % 3 == 0;
                for (x, zz) in [(i, a), (i, z), (a, i), (z, i)] {
                    for dy in 0..4 {
                        let allume = hash(i, e, (x + zz) % 7, g) % 5 == 0;
                        let bl = match dy {
                            _ if coin => t.mur,
                            _ if raie => t.raie,
                            0 => t.mur,
                            3 => t.bandeau,
                            _ if allume => crate::dyes::glass(4),
                            _ => GLASS,
                        };
                        q.mets(x, y + dy, zz, bl);
                    }
                }
            }
            for x in a + 1..z {
                for zz in a + 1..z {
                    q.plein([x, y, zz], [x, y + 2, zz], AIR);
                    q.mets(x, y + 3, zz, b(BETON));
                }
            }
            // Le noyau : la cage d'echelle, une lampe a chaque etage.
            q.murs([mi - 1, y, mi + 1], [mi + 1, y + 2, mi + 3], b(BETON));
            q.plein([mi, y, mi + 1], [mi, y + 1, mi + 1], AIR);
            q.mets(mi, y, mi + 2, AIR);
            for (x, zz) in [(mi - 3, mi - 2), (mi + 3, mi - 2)] {
                q.mets(x, y + 2, zz, PLAFONNIER);
            }
        }
        // Le parapet du gradin.
        let y = fin * 4 + 1;
        q.murs([a, y, a], [z, y, z], t.couronne);
        for (x, zz) in [(a, a), (a, z), (z, a), (z, z)] {
            q.plein([x, y + 1, zz], [x, y + 2, zz], t.raie);
        }
        bas = fin;
    }
    echelle(&mut q, mi, mi + 2, 1, haut);
    // Le rez-de-chaussee : l'entree haute, le hall et son comptoir, un mur de vitrines.
    let a = 1;
    q.plein([mi - 2, 1, a], [mi + 2, 7, a], t.raie);
    q.plein([mi - 1, 1, a], [mi + 1, 5, a], GLASS);
    q.plein([mi - 1, 4, a], [mi + 1, 4, a], t.couronne);
    q.porte(mi, 1, a, CHENE, Z);
    q.enseigne(mi, 3, 0, t.nom);
    q.plein([2, 0, 2], [n - 3, 0, n - 3], b(CALCAIRE_TAILLE));
    for k in (2..n - 2).step_by(2) {
        q.mets(k, 0, 2 + k % 4, b(GRANITE_NOIR));
    }
    q.plein([mi - 4, 1, mi - 2], [mi - 1, 1, mi - 2], b(GRANITE_NOIR));
    meuble(&mut q, mi - 4, 2, mi - 2, LAMPE_PETROLE, 0);
    for x in [4, n - 5] {
        meuble(&mut q, x, 1, 5, BANC, if x < mi { X } else { MX });
        meuble(&mut q, x, 1, n - 5, HORLOGE_HAUTE, if x < mi { X } else { MX });
        q.mets(x, 3, mi, PLAFONNIER);
    }
    // Le telegraphe du hall, et le logis de qui garde la tour.
    q.met(mi + 4, 1, mi + 3, POSTE_TELEGRAPHISTE, MZ);
    q.metier = profession_of_site(POSTE_TELEGRAPHISTE);
    for (x, zz) in [(4, n - 8), (4, n - 10), (n - 5, n - 8)] {
        q.lit(x, 5, zz, if x < mi { MX } else { X });
        q.lit(x, 9, zz, if x < mi { MX } else { X });
    }
    q.met(3, 5, n - 6, CHEST, COFFRE);
    // Des bureaux, un etage sur trois.
    for e in (1..etages).step_by(3) {
        let r = t.gradins.iter().position(|f| *f > e).unwrap() as i32 * 2 + 1;
        for x in [r + 3, n - 4 - r] {
            if (x - mi).abs() > 2 {
                meuble(&mut q, x, e * 4 + 1, r + 2, TABLE_FERME, Z);
                meuble(&mut q, x, e * 4 + 1, r + 3, CHAISE, MZ);
            }
        }
    }
    // Le couronnement : un dome a degres et sa fleche de chrome.
    let r = t.gradins.len() as i32 * 2 - 1;
    let (a, z) = (r + 2, n - 3 - r);
    let mut k = 0;
    while a + k <= z - k && k < 5 {
        let y = haut + k * 2;
        q.plein([a + k, y, a + k], [z - k, y + 1, z - k], if k % 2 == 0 { t.mur } else { t.couronne });
        for i in (a + k + 1..z - k).step_by(2) {
            for (x, zz) in [(i, a + k), (i, z - k), (a + k, i), (z - k, i)] {
                q.mets(x, y + 1, zz, VITRAIL_DORE);
            }
        }
        k += 1;
    }
    let y = haut + 2 * k;
    let f = (haut + t.fleche - y).max(3);
    q.plein([mi, y - 2, mi], [mi, y + f, mi], t.couronne);
    q.plein([mi, y + f + 1, mi], [mi, y + f + 3, mi], IRON_BARS);
    // Le haut de l'echelle debouche sous le dome : une trappe le ferme.
    Rc::new(q)
}

/// La tour fermee depuis la crise (lot H10) : ses vitres cassees, ses etages sans lumiere. On n'y monte qu'en ascenseur :
/// chaque plateau mene a celui du dessus, et la cage change de cote a mi-chemin. Le coffre est tout en haut.
fn tour_vide(t: &Tour, g: u32) -> Rc<Maquette> {
    use super::betes::{AUTOMATE, HORS_LA_LOI};
    use super::donjons::{stele, COFFRE_TOUR};
    let mut q = Rc::try_unwrap(tour(t, g)).ok().unwrap();
    let mi = PAVE / 2;
    let etages = *t.gradins.last().unwrap();
    let [l, h, p] = q.dim;
    for y in 0..h {
        for z in 0..p {
            for x in 0..l {
                let Some((c, m)) = q.case([x, y, z]) else { continue };
                let r = hash(x + l * y, 0x7D7, z, g) % 100;
                match c {
                    LIT | CHEST | BANC | CHAISE | LAMPE_PETROLE => q.mets(x, y, z, AIR),
                    c if profession_of_site(c).is_some() => q.mets(x, y, z, AIR),
                    PLAFONNIER if r < 80 && y > 4 => q.mets(x, y, z, COBWEB),
                    GLASS if r < 14 && y > 8 => q.mets(x, y, z, AIR),
                    c if c == crate::dyes::glass(4) => q.mets(x, y, z, GLASS),
                    // L'echelle a disparu, et sa cage est muree a chaque etage.
                    ROPE_LADDER => q.mets(x, y, z, if y % 4 == 0 { b(BETON) } else { AIR }),
                    _ => q.met(x, y, z, c, m),
                }
            }
        }
    }
    q.metier = None;
    for t in &mut q.textes {
        t.1 = "CLOSED SINCE 1929";
    }
    // Les deux cages : celle de gauche jusqu'a mi-hauteur, celle de droite ensuite ; un etage les relie.
    let relais = etages / 2;
    for (x, etage) in (0..=relais).map(|e| (mi - 3, e)).chain((relais..etages).map(|e| (mi + 3, e))) {
        q.mets(x, etage * 4, mi - 1, ASCENSEUR);
        q.plein([x, etage * 4 + 1, mi - 1], [x, etage * 4 + 2, mi - 1], AIR);
        // La cage se voit : deux montants de fonte.
        for z in [mi - 2, mi] {
            q.plein([x, etage * 4 + 1, z], [x, etage * 4 + 2, z], if z == mi { GRILLE_FONTE } else { AIR });
        }
    }
    // Les gardiens : des bandits en bas, puis les automates qu'on a oublie d'arreter.
    for e in (2..etages - 1).step_by(3) {
        let x = if e <= relais { mi + 2 } else { mi - 2 };
        q.met(x, e * 4 + 1, mi - 3, SPAWNER, stele(if e < etages / 3 { HORS_LA_LOI } else { AUTOMATE }));
        q.mets(x, e * 4 + 3, mi - 3, COBWEB);
        if e % 2 == 0 {
            q.met(x + if x > mi { 1 } else { -1 }, e * 4 + 1, mi - 3, CHEST, COFFRE);
        }
    }
    // Le dernier etage : le bureau du patron.
    let y = (etages - 1) * 4 + 1;
    q.plein([mi - 3, y, mi - 3], [mi + 3, y + 2, mi - 2], AIR);
    q.plein([mi - 3, y - 1, mi - 3], [mi + 3, y - 1, mi - 2], crate::dyes::wool(14));
    q.met(mi, y, mi - 3, CHEST, COFFRE_TOUR);
    q.mets(mi - 1, y, mi - 3, GOLD_BLOCK);
    q.mets(mi + 1, y, mi - 3, GOLD_BLOCK);
    q.met(mi - 3, y, mi + 1, SPAWNER, stele(AUTOMATE));
    q.mets(mi, y + 2, mi - 2, PLAFONNIER);
    Rc::new(q)
}

/// Un immeuble de 13 sur 13, en rangs de quatre par pave : la boutique en bas, des logements au-dessus.
fn immeuble(g: u32, poste: Option<B>, nom: Option<&'static str>) -> Rc<Maquette> {
    let style = |mur: usize, coin: B| Style { mur: b(mur), coin, sol: b(BETON), toit: BETON, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_BRUNE) };
    let s = match g % 5 {
        0 => style(BRIQUE_BRUNE, b(CALCAIRE_TAILLE)),
        1 => style(CALCAIRE_TAILLE, FRISE_DECO),
        2 => style(BRIQUE_ROUGE, b(CALCAIRE_TAILLE)),
        3 => style(GRANITE_NOIR, CHROME),
        _ => style(TERRE_CUITE, b(CALCAIRE)),
    };
    let p = Patron { s, l: 11, p: 10, etages: 3 + (g >> 4 & 3) as i32, toit: Toit::Plat, avant: Avant::Rien, metier: None, enseigne: None, g };
    let p = poste.map_or(p, |m| p.metier(m));
    let p = nom.map_or(p, |n| p.nomme(n));
    let mut q = Rc::try_unwrap(p.batir()).ok().unwrap();
    // L'auvent, l'escalier de secours de fonte, le chateau d'eau du toit.
    let h = p.etages * 4;
    if poste.is_some() {
        q.plein([2, 4, 1], [10, 4, 1], [ENSEIGNE_ROUGE, ENSEIGNE_BLEUE, ENSEIGNE_DOREE][(g >> 6) as usize % 3]);
    } else {
        for k in 1..p.etages {
            q.plein([3, 4 * k, 1], [5, 4 * k, 1], GRILLE_FONTE);
            q.mets(3, 4 * k + 1, 1, GRILLE_FONTE);
            q.mets(5, 4 * k + 1, 1, GRILLE_FONTE);
        }
    }
    for y in (4..=h).step_by(4) {
        for x in [1, 11] {
            q.mets(x, y, 2, FRISE_DECO);
        }
    }
    if q.dim[1] > h + 5 {
        q.plein([8, h + 3, 8], [10, h + 4, 10], w::planks(w::PONDEROSA));
    }
    Rc::new(q)
}

/// Le cinema : son fronton de lumieres, sa salle et ses rangs de fauteuils.
fn cinema() -> Rc<Maquette> {
    let (l, p) = (13, 27);
    let mut q = Maquette::new(l, 22, p);
    q.plein([0, 0, 0], [l - 1, 0, p - 1], b(BETON));
    q.murs([0, 1, 1], [l - 1, 11, p - 1], b(BRIQUE_BRUNE));
    q.plein([1, 1, 2], [l - 2, 11, p - 2], AIR);
    q.plein([0, 12, 1], [l - 1, 12, p - 1], b(BETON));
    q.plein([0, 1, 1], [l - 1, 12, 1], b(GRANITE_NOIR));
    for x in [0, 3, 9, 12] {
        q.plein([x, 1, 1], [x, 14, 1], CHROME);
    }
    q.plein([5, 13, 1], [7, 20, 1], ENSEIGNE_ROUGE);
    q.plein([6, 13, 1], [6, 21, 1], ENSEIGNE_DOREE);
    q.plein([1, 5, 0], [11, 5, 0], ENSEIGNE_DOREE);
    q.plein([1, 6, 0], [11, 6, 0], FRISE_DECO);
    q.plein([4, 1, 1], [8, 3, 1], AIR);
    q.porte(5, 1, 2, CHENE, Z);
    q.porte(7, 1, 2, CHENE, Z);
    for x in [1, 2, 3, 4, 6, 8, 9, 10, 11] {
        q.plein([x, 1, 2], [x, 4, 2], b(GRANITE_NOIR));
    }
    q.plein([5, 3, 2], [5, 4, 2], b(GRANITE_NOIR));
    q.plein([7, 3, 2], [7, 4, 2], b(GRANITE_NOIR));
    q.enseigne(6, 3, 1, "ROXY - TONIGHT");
    q.plein([1, 0, 3], [11, 0, p - 2], crate::dyes::wool(14));
    for z in (8..22).step_by(2) {
        for x in [2, 3, 4, 8, 9, 10] {
            q.met(x, 1, z, CHAISE, Z);
        }
    }
    // L'ecran, le piano de la fosse, les lumieres.
    q.plein([2, 3, p - 2], [10, 8, p - 2], crate::dyes::wool(0));
    q.murs([1, 2, p - 2], [11, 9, p - 2], b(GRANITE_NOIR));
    q.plein([2, 3, p - 2], [10, 8, p - 2], crate::dyes::wool(0));
    q.met(3, 1, p - 4, PIANO, Z);
    q.metier = profession_of_site(PIANO);
    for z in [6, 13, 20] {
        for x in [1, 11] {
            q.mets(x, 8, z, PLAFONNIER);
        }
        q.mets(6, 11, z, PLAFONNIER);
    }
    q.lit(2, 1, 4, MX);
    q.met(11, 1, 4, CHEST, COFFRE);
    Rc::new(q)
}

/// Le diner : un wagon de chrome, son comptoir, ses tabourets.
fn diner() -> Rc<Maquette> {
    let mut q = Maquette::new(13, 8, 13);
    q.plein([0, 0, 0], [12, 0, 12], b(BETON));
    q.plein([0, 0, 2], [12, 0, 10], b(CARREAUX_METRO));
    q.murs([0, 1, 2], [12, 4, 10], CHROME);
    q.plein([1, 2, 2], [11, 3, 2], GLASS);
    for z in [4, 6, 8] {
        for x in [0, 12] {
            q.plein([x, 2, z], [x, 3, z], GLASS);
        }
    }
    q.plein([0, 5, 1], [12, 5, 11], CHROME);
    q.plein([1, 6, 2], [11, 6, 2], ENSEIGNE_ROUGE);
    q.plein([1, 1, 3], [11, 4, 9], AIR);
    q.porte(6, 1, 2, CHENE, Z);
    q.plein([2, 1, 6], [10, 1, 6], b(CARREAUX_METRO));
    for x in [2, 4, 6, 8, 10] {
        q.met(x, 1, 5, TABOURET, MZ);
    }
    q.met(8, 1, 6, POSTE_CUISINIER, MZ);
    meuble(&mut q, 3, 1, 9, FRITEUSE, MZ);
    meuble(&mut q, 5, 1, 9, PLAN_CUISINE, MZ);
    meuble(&mut q, 7, 1, 9, FURNACE, MZ);
    q.met(11, 1, 9, CHEST, COFFRE);
    q.lit(11, 1, 7, Z);
    q.metier = profession_of_site(POSTE_CUISINIER);
    for x in [3, 9] {
        q.mets(x, 4, 5, PLAFONNIER);
    }
    q.enseigne(6, 4, 1, "DINER");
    Rc::new(q)
}

/// Le parc du centre : les allees, l'etang, les arbres, la cloche sous son kiosque.
fn parc(g: u32) -> Rc<Maquette> {
    let n = PAVE;
    let mut q = Maquette::new(n, 14, n);
    let m = n / 2;
    for z in 0..n {
        for x in 0..n {
            let (dx, dz) = (x - m, z - m);
            let allee = dx.abs() <= 1 || dz.abs() <= 1 || dx.abs().max(dz.abs()) == m || dx * dx + dz * dz <= 20;
            q.mets(x, 0, z, if allee { GRAVEL } else { GRASS });
            if (dx + 8).pow(2) + (dz + 8).pow(2) <= 14 {
                q.mets(x, 0, z, WATER);
            }
        }
    }
    q.plein([0, 1, 0], [n - 1, 13, n - 1], AIR);
    for (k, (x, z)) in [(4, 18), (9, 21), (19, 5), (21, 10), (18, 19), (22, 22), (6, 11)].into_iter().enumerate() {
        arbre(&mut q, x, z, if (g >> k) & 1 == 0 { w::ERABLE } else { CHENE }, 5 + (k % 3) as i32);
    }
    for (dx, dz) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        q.plein([m + dx, 1, m + dz], [m + dx, 4, m + dz], FONTE_OUVRAGEE);
    }
    q.plein([m - 3, 5, m - 3], [m + 3, 5, m + 3], forme(TOIT_ARDOISE, SLAB));
    q.plein([m - 1, 5, m - 1], [m + 1, 6, m + 1], b(TOIT_ARDOISE));
    q.met(m, 1, m, CLOCHE, 0);
    for (x, z, s) in [(m - 4, m - 2, X), (m + 4, m + 2, MX), (m - 2, m + 4, MZ), (m + 2, m - 4, Z)] {
        q.met(x, 1, z, BANC, s);
    }
    for (x, z) in [(2, 2), (n - 3, 2), (2, n - 3), (n - 3, n - 3)] {
        meuble(&mut q, x, 1, z, REVERBERE, 0);
    }
    q.met(m + 5, 1, m, POMPE, MX);
    Rc::new(q)
}

/// De combien de blocs le metro passe sous la rue.
const CREUX: i32 = 10;
const QUAI: i32 = 64;

/// Le metro : une station de carreaux sous la grande avenue, ses deux quais, sa voie, et les escaliers du trottoir.
/// Elle s'allonge sur x ; la voie file sous la ville d'un bout a l'autre.
fn metro() -> Rc<Maquette> {
    let l = 2 * DEMI - 7;
    let mut q = Maquette::new(l, CREUX + 5, 11);
    q.creux = CREUX;
    let mi = l / 2;
    let (blanc, beton) = (b(CARREAUX_METRO), b(BETON));
    // Le tunnel.
    for x in 0..l {
        q.murs([x, 0, 2], [x, 6, 8], beton);
        q.plein([x, 1, 3], [x, 5, 7], AIR);
        q.plein([x, 0, 2], [x, 0, 8], beton);
        q.plein([x, 6, 2], [x, 6, 8], beton);
        q.mets(x, 0, 5, GRAVEL);
        q.met(x, 1, 5, RAIL, 1);
        if x % 12 == 6 {
            q.mets(x, 5, 3, PLAFONNIER);
        }
    }
    for x in [0, l - 1] {
        q.plein([x, 1, 3], [x, 5, 7], beton);
    }
    // La station.
    let (a, z) = (mi - QUAI / 2, mi + QUAI / 2);
    q.murs([a, 0, 0], [z, 7, 10], blanc);
    q.plein([a, 0, 0], [z, 0, 10], beton);
    q.plein([a + 1, 1, 1], [z - 1, 6, 9], AIR);
    q.plein([a, 7, 0], [z, 7, 10], beton);
    q.plein([a, 1, 4], [a, 4, 6], AIR);
    q.plein([z, 1, 4], [z, 4, 6], AIR);
    for x in a + 1..z {
        for k in [1, 2, 3, 7, 8, 9] {
            q.mets(x, 1, k, if k == 3 || k == 7 { ENSEIGNE_DOREE } else { blanc });
            if k == 3 || k == 7 {
                q.mets(x, 1, k, b(CALCAIRE_TAILLE));
            }
        }
        q.mets(x, 0, 5, GRAVEL);
        q.met(x, 1, 5, RAIL, 1);
        for k in [0, 10] {
            q.mets(x, 4, k, b(GRANITE_NOIR));
        }
        if (x - a) % 8 == 4 {
            q.plein([x, 2, 3], [x, 6, 3], CHROME);
            q.plein([x, 2, 7], [x, 6, 7], CHROME);
            q.mets(x, 6, 2, PLAFONNIER);
            q.mets(x, 6, 8, PLAFONNIER);
        }
        if (x - a) % 16 == 10 {
            q.met(x, 2, 1, BANC, MZ);
            q.met(x, 2, 9, BANC, Z);
        }
    }
    // Deux escaliers, un par quai : ils montent le long du mur jusqu'au trottoir.
    for (x0, zz, s) in [(a + 6, 0, 1), (z - 6, 10, -1)] {
        for k in 0..CREUX - 1 {
            let (x, y) = (x0 + s * k, 2 + k);
            q.plein([x, y - 1, zz], [x, y - 1, zz], blanc);
            q.met(x, y, zz, forme(CARREAUX_METRO, STAIRS), if s > 0 { X } else { MX });
            for yy in y + 1..=y + 3 {
                if yy <= CREUX + 1 || k < CREUX - 2 && yy <= CREUX {
                    q.mets(x, yy, zz, AIR);
                }
            }
            // Le mur d'a cote garde l'escalier du reste du sol.
            if y > 6 && y < CREUX {
                for c in [zz - 1, zz + 1] {
                    if (0..11).contains(&c) {
                        q.mets(x, y, c, blanc);
                        q.mets(x, y + 1, c, if y + 1 < CREUX { blanc } else { b(GRANITE_GRIS_TAILLE) });
                    }
                }
            }
        }
        // On entre de plain-pied depuis le quai.
        for k in 0..3 {
            let c = if zz == 0 { 1 } else { 9 };
            q.plein([x0 + s * k, 2, c], [x0 + s * k, 5, c], AIR);
        }
        // La rambarde et l'enseigne de la bouche.
        let bord = if zz == 0 { 1 } else { 9 };
        for k in 4..CREUX - 1 {
            q.mets(x0 + s * k, CREUX + 1, bord, GRILLE_FONTE);
        }
        let x = x0 + s * 4;
        q.plein([x, CREUX + 1, bord], [x, CREUX + 3, bord], FONTE_OUVRAGEE);
        q.mets(x, CREUX + 4, bord, ENSEIGNE_BLEUE);
        for k in 4..CREUX - 2 {
            q.plein([x0 + s * k, CREUX + 1, zz], [x0 + s * k, CREUX + 2, zz], AIR);
        }
    }
    // Deux wagonnets attendent : on descend en ville en train.
    Rc::new(q)
}

/// La ville : le parc au centre, quatre tours autour, le cinema, le diner, le stade, et des immeubles.
pub(super) fn batir(c: &mut Chantier) {
    let g = c.graine;
    c.axe = 0;
    // Le coin d'un pave.
    let coin = |k: i32| k * PAS + 6;
    let mut postes = [POSTE_MARCHAND, POSTE_FORGERON, POSTE_TELEGRAPHISTE, POSTE_DOCTEUR, POSTE_TISSERAND, POSTE_MENUISIER, PIANO, POSTE_INSTITUTRICE, CASIER_HOMARDS, SIGNAL, POSTE_CUISINIER, POSTE_MARCHAND].into_iter();
    let noms = [Some("DEPARTMENT STORE"), None, Some("BOOKS & NEWS"), Some("PHARMACY"), Some("TAILOR"), None, Some("JAZZ CLUB"), None, Some("FISH MARKET"), Some("TICKETS"), Some("AUTOMAT"), Some("HATS")];
    let mut rang = 0usize;
    let mut tours = 0usize;
    let poser = |c: &mut Chantier, q: Rc<Maquette>, u: i32, v: i32, tour: u8| {
        let devant = [u, v];
        let ok = c.poser(&q, [u, v], tour, devant);
        debug_assert!(ok, "un pave deja pris");
    };
    for kv in -2..2 {
        for ku in -2..2 {
            let (u, v) = (coin(ku), coin(kv));
            let r = hash(ku, 0x5C2, kv, g);
            match (ku, kv) {
                (0, 0) => poser(c, parc(g), u, v, 0),
                (-1, -1) | (0, -1) | (-1, 0) | (1, 0) => {
                    let t = &TOURS[(tours + g as usize) % TOURS.len()];
                    // Une des quatre est vide : le donjon qui monte.
                    let q = if (ku, kv) == (1, 0) { tour_vide(t, r) } else { tour(t, r) };
                    tours += 1;
                    poser(c, q, u, v, (r % 4) as u8);
                }
                (1, 1) => poser(c, losange(), u, v, 0),
                (0, 1) => {
                    poser(c, cinema(), u, v, 0);
                    poser(c, diner(), u + 14, v, 0);
                    poser(c, immeuble(r, None, None), u + 14, v + 14, 2);
                }
                _ => {
                    for (du, dv, tour) in [(0, 0, 0u8), (14, 0, 0), (0, 14, 2), (14, 14, 2)] {
                        let h = hash(u + du, 0x5C3, v + dv, g);
                        let poste = (h % 2 == 0 || rang < 4).then(|| postes.next()).flatten();
                        let nom = poste.and_then(|_| noms[rang.min(11)]);
                        rang += poste.is_some() as usize;
                        poser(c, immeuble(h >> 3, poste, nom), u + du, v + dv, tour);
                    }
                }
            }
        }
    }
    // Le metro passe sous l'avenue du milieu : sa maquette descend, rien ne la touche dans la rue.
    let m = metro();
    let l = m.dim[0];
    poser(c, m, -(l / 2), -5, 0);
    // Plus bas encore, la ligne abandonnee ; elle passe sous le metro, sous l'avenue d'a cote.
    c.dessous(&super::donjons::metro_abandonne(g), [PAS - 7, -super::donjons::DEMI_ABANDON]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;

    /// H10 : la tour vide se monte en ascenseur jusqu'au coffre, jamais par une echelle ; chaque plateau a de l'air.
    #[test]
    fn la_tour_vide_se_monte_en_ascenseur() {
        for t in TOURS {
            let q = tour_vide(t, 9);
            let etages = *t.gradins.last().unwrap();
            let mi = PAVE / 2;
            let cage = |x: i32| (0..etages).filter(|e| q.case([x, e * 4, mi - 1]).is_some_and(|c| c.0 == ASCENSEUR)).collect::<Vec<_>>();
            let (a, z) = (cage(mi - 3), cage(mi + 3));
            assert!(a[0] == 0 && a.last() == z.first() && *z.last().unwrap() == etages - 1, "{a:?} {z:?}");
            assert!(!q.cases.iter().flatten().any(|c| c.0 == ROPE_LADDER || c.0 == LIT));
            for (x, e) in a.iter().map(|e| (mi - 3, e)).chain(z.iter().map(|e| (mi + 3, e))) {
                assert!((1..=2).all(|d| q.case([x, e * 4 + d, mi - 1]).is_some_and(|c| c.0 == AIR)));
            }
            assert_eq!(q.cases.iter().flatten().filter(|c| c.0 == CHEST && c.1 == super::super::donjons::COFFRE_TOUR).count(), 1);
        }
    }

    /// Le metro abandonne : on y descend par une trappe du tunnel en service, l'echelle touche les deux.
    #[test]
    fn le_metro_abandonne_a_son_echelle() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let s = chercher_sorte(seed, -3000, 0, 12_000, |s| s.plat()).expect("une grande ville");
        let a = |x: i32, y: i32, z: i32| {
            let c = crate::usa::chunk(seed, x.div_euclid(16), z.div_euclid(16));
            c.get(x.rem_euclid(16) as usize, y as usize, z.rem_euclid(16) as usize)
        };
        let (x, z) = (s[0] + PAS + 5, s[2] + 2);
        assert_eq!(a(x, s[1] - CREUX, z), w::trapdoor(CHENE));
        assert_eq!(a(x, s[1] - CREUX + 1, z), AIR);
        for y in s[1] - super::super::donjons::CREUX_ABANDON + 2..s[1] - CREUX {
            assert_eq!(a(x, y, z), ROPE_LADDER, "{y}");
        }
        assert_eq!(a(x, s[1] - super::super::donjons::CREUX_ABANDON + 2, z - 1), AIR);
    }

    /// H8 : la ville a ses seize paves, ses tours, son metro, de quoi loger ses gens ; son sol est plat ; et un chunk de
    /// ville ne coute guere plus qu'un chunk de campagne.
    #[test]
    fn la_ville_est_complete_et_se_genere_vite() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let s = chercher_sorte(seed, -3000, 0, 12_000, |s| s.plat()).expect("une grande ville");
        let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
        let (lits, metiers) = v.compte();
        assert!(v.batis.len() >= 35 && lits > 60 && metiers.len() >= 14, "{} batiments, {lits} lits, {} metiers", v.batis.len(), metiers.len());
        let haut = v.batis.iter().map(|b| b.pose.hi[1]).max().unwrap() - s[1];
        assert!((80..200).contains(&haut) && s[1] + haut < crate::chunk::H as i32, "{haut} blocs de haut");
        let (cx, cz) = (s[0].div_euclid(16), s[2].div_euclid(16));
        let _ = crate::usa::chunk(seed, cx, cz);
        let temps = |dx: i32| {
            let t = std::time::Instant::now();
            for k in 0..16 {
                std::hint::black_box(crate::usa::chunk(seed, cx + dx + k % 4, cz - 2 + k / 4));
            }
            t.elapsed().as_secs_f64() / 16.0 * 1000.0
        };
        let (ville, campagne) = (temps(-2), temps(40));
        println!("un chunk de ville : {ville:.1} ms ; de campagne : {campagne:.1} ms");
        assert!(ville < campagne * 3.0 + 20.0, "{ville:.1} ms contre {campagne:.1}");
        // Les avenues sont plates et degagees ; le metro passe dessous.
        let c = crate::usa::chunk(seed, cx, cz);
        let (x, z) = ((s[0] - cx * 16) as usize, (s[2] - cz * 16) as usize);
        assert!(matches!(c.get(x, s[1] as usize, z), BITUME) && c.get(x, s[1] as usize + 1, z) == AIR);
        assert_eq!(c.get(x, (s[1] - CREUX + 1) as usize, z), RAIL);
    }
}
