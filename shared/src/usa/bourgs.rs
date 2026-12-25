//! Les bourgs de l'est et de l'ouest (lots H6 et H7). Presque tout y sort d'un meme atelier (`Patron::batir`) : une
//! maison ou une boutique d'une largeur, d'une profondeur, d'un nombre d'etages, d'un style et d'une facade donnes ; et
//! chaque bourg a ses deux ou trois batiments qui n'existent que chez lui, ceux qui le font reconnaitre de loin.
use super::villages::{forme, *};
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::trade::{profession_of_site, Metier};
use crate::util::hash;
use crate::woods as w;
use std::rc::Rc;

/// De quoi un bourg fait ses murs.
#[derive(Clone, Copy)]
pub(crate) struct Style {
    pub mur: B,
    pub coin: B,
    pub sol: B,
    /// La famille des toits.
    pub toit: usize,
    pub bois: w::Essence,
    pub vitre: B,
    pub cheminee: B,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Toit {
    /// Deux pans, le faitage le long de la rue.
    Long,
    /// Deux pans, le pignon sur la rue.
    Pignon,
    Plat,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Avant {
    Rien,
    Porche,
    /// Un balcon de fonte au-dessus du trottoir, a chaque etage.
    Balcon,
    /// Une fausse facade, plus haute que le toit.
    Facade,
    /// Des arcades : le bas recule sous les etages, des piliers portent la facade au bord de la rue (les bourgs de la
    /// Suisse).
    Arcades,
}

/// Un batiment a faire : `l` et `p`, la largeur (impaire) et la profondeur des murs.
#[derive(Clone, Copy)]
pub(crate) struct Patron {
    pub s: Style,
    pub l: i32,
    pub p: i32,
    pub etages: i32,
    pub toit: Toit,
    pub avant: Avant,
    pub metier: Option<Metier>,
    pub enseigne: Option<&'static str>,
    pub g: u32,
}

/// Le meuble `b`, tourne vers `sens`.
pub(crate) fn meuble(q: &mut Maquette, x: i32, y: i32, z: i32, b: B, sens: u8) {
    if machine_de(b) || crate::ro::is_oven(b) {
        q.met(x, y, z, b, crate::ro::meta(sens as usize, false));
    } else {
        q.met(x, y, z, b, sens);
        if super::meubles::double(b) {
            q.met(x, y + 1, z, b, sens | DOOR_UPPER);
        }
    }
}

pub(crate) fn echelle(q: &mut Maquette, x: i32, z: i32, y0: i32, y1: i32) {
    for y in y0..=y1 {
        // Elle tient au mur du fond (+z).
        q.met(x, y, z, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
    }
}

/// Un arbre de verger ou de place : un tronc court et sa boule.
pub(crate) fn arbre(q: &mut Maquette, x: i32, z: i32, e: w::Essence, h: i32) {
    let f = w::leaves(e);
    for y in h - 1..=h + 2 {
        let r = if y == h + 2 { 1 } else { 2 };
        for (dx, dz) in (-r..=r).flat_map(|a: i32| (-r..=r).map(move |b: i32| (a, b))) {
            if dx.abs() + dz.abs() < 2 * r + (r == 1) as i32 && q.case([x + dx, y, z + dz]).is_none_or(|c| c.0 == AIR) {
                q.mets(x + dx, y, z + dz, f);
            }
        }
    }
    q.plein([x, 1, z], [x, h, z], w::log(e));
}

impl Patron {
    pub(crate) fn metier(self, poste: B) -> Patron {
        Patron { metier: profession_of_site(poste), ..self }
    }

    pub(crate) fn nomme(self, t: &'static str) -> Patron {
        Patron { enseigne: Some(t), ..self }
    }

    pub(crate) fn batir(&self) -> Rc<Maquette> {
        let Patron { s, l, p, etages: e, g, .. } = *self;
        let (x0, x1, z0, z1, xm) = (1, l, 2, p + 1, (l + 1) / 2);
        let haut = 4 * e;
        let pans = match self.toit {
            Toit::Long => (p + 3) / 2 + 1,
            Toit::Pignon => (l + 3) / 2 + 1,
            Toit::Plat => 3,
        };
        let mut q = Maquette::new(l + 2, haut + pans + 3, p + 3);
        q.toit = s.toit;
        let h1 = q.dim[1] - 1;
        let (planche, dalle) = (w::planks(s.bois), w::slab(s.bois));
        q.plein([0, 1, 0], [l + 1, h1, p + 2], AIR);
        q.plein([x0, 0, z0], [x1, 0, z1], s.sol);
        if self.avant != Avant::Rien {
            q.plein([x0, 0, 0], [x1, 0, 1], planche);
        }
        q.murs([x0, 1, z0], [x1, haut, z1], s.mur);
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
            q.plein([x, 1, z], [x, haut, z], s.coin);
        }
        for k in 1..e {
            q.plein([x0 + 1, 4 * k, z0 + 1], [x1 - 1, 4 * k, z1 - 1], planche);
        }
        // Le toit.
        match self.toit {
            Toit::Long => q.toit_x(0, l + 1, z0 - 1, z1 + 1, haut + 1, s.mur),
            Toit::Pignon => q.toit_z(0, l + 1, z0 - 1, z1 + 1, haut + 1, s.mur),
            Toit::Plat => {
                q.plein([x0, haut + 1, z0], [x1, haut + 1, z1], if s.sol == planche { ishi::block(s.toit) } else { s.sol });
                q.murs([x0, haut + 1, z0], [x1, haut + 2, z1], s.coin);
                q.plein([x0 + 1, haut + 2, z0 + 1], [x1 - 1, haut + 2, z1 - 1], AIR);
            }
        }
        if self.avant == Avant::Facade {
            q.plein([x0, haut + 1, z0], [x1, haut + 2, z0], s.mur);
            q.plein([x0, haut + 3, z0], [x1, haut + 3, z0], s.coin);
            for x in [x0, x1] {
                q.plein([x, 1, z0], [x, haut + 3, z0], s.coin);
            }
        }
        // Les ouvertures.
        q.porte(xm, 1, z0, s.bois, Z);
        for k in 0..e {
            let y = 4 * k + 2;
            for x in x0 + 1..x1 {
                let d = (x - xm).abs();
                let vitrine = self.metier.is_some() && k == 0;
                if if vitrine { d >= 2 } else { d == 3 || (k > 0 && d == 0 && l < 9) || (l >= 13 && d == 5) } {
                    q.plein([x, y, z0], [x, y + 1, z0], s.vitre);
                }
                if d == 2 {
                    q.plein([x, y, z1], [x, y + 1, z1], s.vitre);
                }
            }
            for z in [z0 + 3, z1 - 2] {
                for x in [x0, x1] {
                    q.plein([x, y, z], [x, y + 1, z], s.vitre);
                }
            }
        }
        // La facade.
        match self.avant {
            Avant::Rien => {}
            Avant::Porche | Avant::Facade => {
                for x in [x0, xm - 2, xm + 2, x1] {
                    q.plein([x, 1, 0], [x, 3, 0], w::fence(s.bois));
                }
                q.plein([x0, 4, 0], [x1, 4, 1], dalle);
                if self.metier.is_none() {
                    meuble(&mut q, x0 + 1, 1, 1, if g & 1 == 0 { FAUTEUIL_BASCULE } else { BANC }, MZ);
                }
            }
            Avant::Arcades => {
                // Les etages avancent jusqu'a la rue ; en bas, des piliers et un passage couvert.
                q.plein([x0, 0, 0], [x1, 0, 1], s.sol);
                q.plein([x0, 4, 0], [x1, haut, 0], s.mur);
                q.plein([x0 + 1, 4, 1], [x1 - 1, 4, 1], planche);
                for x in (x0..=x1).filter(|x| (x - x0) % 4 == 0 || *x == x1) {
                    q.plein([x, 1, 0], [x, 3, 0], s.coin);
                }
                for k in 1..e {
                    let y = 4 * k + 2;
                    q.plein([x0 + 1, y - 1, z0], [x1 - 1, y + 2, z0], AIR);
                    q.plein([x0 + 1, 4 * k, z0], [x1 - 1, 4 * k, z0], planche);
                    for x in x0 + 1..x1 {
                        if (x - xm).abs() % 3 == 0 && (x - xm).abs() > 0 {
                            q.plein([x, y, 0], [x, y + 1, 0], s.vitre);
                        }
                    }
                }
            }
            Avant::Balcon => {
                for k in 1..=e {
                    for x in [x0, xm - 2, xm + 2, x1] {
                        q.plein([x, 4 * k - 3, 0], [x, 4 * k - 1, 0], if k == 1 { FONTE_OUVRAGEE } else { GRILLE_FONTE });
                    }
                    q.plein([x0, 4 * k, 0], [x1, 4 * k, 1], if k == e { ishi::id(s.toit, SLAB).unwrap_or(dalle) } else { planche });
                    if k < e {
                        q.plein([x0, 4 * k + 1, 0], [x1, 4 * k + 1, 0], GRILLE_FONTE);
                        for x in [x0, x1] {
                            q.mets(x, 4 * k + 1, 1, GRILLE_FONTE);
                        }
                        q.porte(xm, 4 * k + 1, z0, s.bois, Z);
                        meuble(&mut q, x1 - 1, 4 * k + 1, 1, CHAISE, MZ);
                    }
                }
            }
        }
        if let Some(t) = self.enseigne.or(self.metier.map(|m| etalage(m).0)) {
            q.enseigne(xm, 3, 1, t);
        }
        match self.metier {
            Some(m) => self.boutique(&mut q, m),
            None => self.logis(&mut q),
        }
        // Les etages : une echelle au fond, deux lits, de quoi ranger.
        for k in 1..e {
            echelle(&mut q, x1 - 1, z1 - 1, 4 * k - 3, 4 * k + 1);
            let y = 4 * k + 1;
            q.lit(x0 + 2, y, z1 - 1, MX);
            if l >= 9 {
                q.lit(x0 + 2, y, z1 - 3, MX);
            }
            match (g >> k) % 4 {
                0 => meuble(&mut q, x0 + 1, y, z0 + 2, BAIGNOIRE, X),
                1 => meuble(&mut q, x0 + 1, y, z0 + 1, HORLOGE_HAUTE, X),
                2 => q.mets(x0 + 1, y, z0 + 1, BOOKSHELF),
                _ => meuble(&mut q, x0 + 1, y, z0 + 1, CHAISE, X),
            }
            q.mets(x1 - 1, y, z0 + 1, planche);
            q.mets(x1 - 1, y + 1, z0 + 1, LAMPE_PETROLE);
            self.lampe(&mut q, k);
        }
        self.lampe(&mut q, 0);
        q.metier = self.metier;
        Rc::new(q)
    }

    /// La lampe d'un etage : au plafond, ou sous une poutre quand le toit est trop haut.
    fn lampe(&self, q: &mut Maquette, k: i32) {
        let (xm, zm) = ((self.l + 1) / 2, 2 + self.p / 2 - (self.metier.is_some() && k == 0) as i32 * 2);
        if k + 1 == self.etages && self.toit != Toit::Plat {
            q.plein([2, 4 * k + 4, zm], [self.l - 1, 4 * k + 4, zm], w::planks(self.s.bois));
        }
        let y = if k + 1 == self.etages && self.toit == Toit::Plat { 4 * k + 4 } else { 4 * k + 3 };
        q.pend(xm, y, zm);
    }

    /// Le bas d'une maison : le lit, la table, le feu et sa cheminee.
    fn logis(&self, q: &mut Maquette) {
        let (s, g) = (self.s, self.g);
        let (x0, x1, z0, z1) = (1, self.l, 2, self.p + 1);
        q.lit(x0 + 2, 1, z1 - 1, MX);
        if self.p >= 8 {
            q.lit(x0 + 2, 1, z1 - 3, MX);
        }
        q.met(x0 + 1, 1, z0 + 1, CHEST, COFFRE);
        if self.l >= 9 {
            q.met(x1 - 3, 1, z0 + 3, TABLE_FERME, MZ);
            meuble(q, x1 - 4, 1, z0 + 3, CHAISE, X);
            q.mets(x1 - 3, 2, z0 + 3, LAMPE_PETROLE);
        }
        meuble(q, x1 - 1, 1, z0 + 1, PLAN_CUISINE, MX);
        meuble(q, x1 - 1, 1, z0 + 4, FURNACE, MX);
        // Le conduit, du fourneau au-dessus du toit.
        let haut = q.dim[1] - 2;
        q.plein([x1 - 1, 2, z0 + 4], [x1 - 1, haut, z0 + 4], s.cheminee);
        if self.etages == 1 && g % 3 == 0 {
            meuble(q, x1 - 1, 1, z1 - 1, HORLOGE_HAUTE, MZ);
        }
    }

    /// Le bas d'une boutique : le comptoir et le poste, l'etalage ; derriere la cloison, le lit de qui la tient.
    fn boutique(&self, q: &mut Maquette, m: Metier) {
        let f = super::metiers::fiche(m).expect("un metier des USA");
        let (x0, x1, z0, z1, xm) = (1, self.l, 2, self.p + 1, (self.l + 1) / 2);
        let bois = w::planks(self.s.bois);
        for x in x0 + 1..xm + 1 {
            q.mets(x, 1, z0 + 4, w::planks(beau_bois(self.s.bois)));
        }
        q.met(xm, 1, z0 + 4, f.poste, MZ);
        if super::meubles::double(f.poste) {
            q.met(xm, 2, z0 + 4, f.poste, MZ | DOOR_UPPER);
        }
        q.mets(x0 + 1, 2, z0 + 4, LAMPE_PETROLE);
        let decor = etalage(m).1;
        for (k, (x, z)) in [(x0 + 1, z0 + 2), (x1 - 1, z0 + 3), (x1 - 1, z0 + 2), (x0 + 1, z0 + 1)].into_iter().enumerate() {
            q.mets(x, 1, z, decor[k]);
        }
        q.mets(x1 - 1, 2, z0 + 2, decor[3]);
        q.plein([x0 + 1, 1, z0 + 6], [x1 - 1, 3, z0 + 6], bois);
        q.porte(x1 - 2, 1, z0 + 6, self.s.bois, Z);
        q.lit(x0 + 2, 1, z1 - 1, MX);
        q.met(x0 + 4, 1, z1 - 1, CHEST, COFFRE);
        if self.etages == 1 {
            q.mets(x1 - 1, 1, z1 - 1, bois);
            q.mets(x1 - 1, 2, z1 - 1, LAMPE_PETROLE);
        }
    }
}

const CHENE: w::Essence = w::CHENE_BLANC;

fn b(f: usize) -> B {
    ishi::block(f)
}

/// Un patron de depart, que chaque bourg adapte.
pub(crate) fn patron(s: Style, g: u32) -> Patron {
    Patron { s, l: 9, p: 10, etages: 1, toit: Toit::Long, avant: Avant::Rien, metier: None, enseigne: None, g }
}

// ---------------------------------------------------------------- les batiments communs

/// Le bois d'un comptoir ou d'un choeur : le hickory en Amerique ; ailleurs, celui de la maison.
fn beau_bois(bois: w::Essence) -> w::Essence {
    if bois >= w::EPICEA { bois } else { w::HICKORY }
}

/// Une eglise de bois : la nef, ses bancs, et la fleche au-dessus de la porte.
pub(crate) fn eglise(s: Style, fleche: i32, vitrail: B) -> Rc<Maquette> {
    let mut q = Maquette::new(13, 14 + fleche, 22);
    q.toit = s.toit;
    q.plein([0, 1, 0], [12, 13 + fleche, 21], AIR);
    q.plein([1, 0, 1], [11, 0, 20], s.sol);
    q.murs([1, 1, 2], [11, 7, 20], s.mur);
    q.toit_z(0, 12, 1, 21, 8, s.mur);
    for z in [5, 8, 11, 14, 17] {
        for x in [1, 11] {
            q.plein([x, 2, z], [x, 5, z], vitrail);
        }
    }
    // Le clocher : une tour carree, la chambre de la cloche, la fleche.
    let t = 9 + fleche / 3;
    q.murs([4, 1, 1], [8, t, 5], s.mur);
    q.plein([5, 1, 2], [7, t - 1, 4], AIR);
    for (x, z) in [(4, 1), (8, 1), (4, 5), (8, 5)] {
        q.plein([x, 1, z], [x, t, z], s.coin);
    }
    q.plein([5, 5, 2], [7, 5, 4], w::planks(s.bois));
    q.plein([5, 1, 5], [7, 4, 5], AIR);
    for (a, c) in [(6, 1), (6, 5), (4, 3), (8, 3)] {
        q.plein([a, t - 3, c], [a, t - 2, c], AIR);
    }
    q.mets(6, t - 4, 3, w::planks(s.bois));
    q.mets(6, t - 3, 3, CLOCHE);
    q.plein([4, t + 1, 1], [8, t + 1, 5], ishi::id(s.toit, SLAB).unwrap());
    let fl = ishi::block(s.toit);
    q.plein([5, t + 1, 2], [7, t + 1 + fleche / 4, 4], fl);
    q.plein([6, t + 2, 3], [6, t + 1 + fleche / 2, 3], fl);
    q.plein([6, t + 2 + fleche / 2, 3], [6, t + 3 + fleche / 2, 3], w::fence(s.bois));
    q.met(6, t + 4 + fleche / 2, 3, GIROUETTE, 0);
    q.porte(6, 1, 1, s.bois, Z);
    for z in [8, 10, 12, 14] {
        for x in [2, 3, 4, 8, 9, 10] {
            q.met(x, 1, z, BANC, Z);
        }
    }
    q.plein([4, 1, 17], [8, 1, 19], w::planks(beau_bois(s.bois)));
    meuble(&mut q, 6, 2, 17, KENDAI, 0);
    for z in [8, 14] {
        q.plein([2, 7, z], [10, 7, z], w::planks(s.bois));
        q.pend(6, 6, z);
    }
    q.lit(9, 1, 19, MX);
    q.met(3, 1, 19, CHEST, COFFRE);
    Rc::new(q)
}

/// Un enclos d'arbres fruitiers, en rangs.
pub(crate) fn verger(e: w::Essence, l: i32, p: i32) -> Rc<Maquette> {
    let mut q = Maquette::new(l, 9, p);
    q.plein([0, 0, 0], [l - 1, 0, p - 1], GRASS);
    q.plein([0, 1, 0], [l - 1, 8, p - 1], AIR);
    for z in 0..p {
        for x in 0..l {
            if x == 0 || x == l - 1 || z == 0 || z == p - 1 {
                q.mets(x, 1, z, CLOTURE_RANCH);
            }
        }
    }
    q.met(l / 2, 1, 0, w::gate(CHENE), Z << DOOR_FACING);
    for z in (3..p - 2).step_by(5) {
        for x in (3..l - 2).step_by(5) {
            arbre(&mut q, x, z, e, 4);
        }
    }
    q.mets(1, 1, 1, TARU);
    Rc::new(q)
}

/// Une place de 17 sur 17 : son sol, et ce qu'elle porte au milieu.
pub(crate) fn place(sol: [B; 2], g: u32, milieu: impl Fn(&mut Maquette)) -> Rc<Maquette> {
    let mut q = Maquette::new(17, 22, 17);
    for z in 0..17 {
        for x in 0..17 {
            q.mets(x, 0, z, sol[(hash(x, 0x77, z, g) % 6 == 0) as usize]);
        }
    }
    q.plein([0, 1, 0], [16, 21, 16], AIR);
    milieu(&mut q);
    Rc::new(q)
}

pub(crate) fn cloche(q: &mut Maquette, x: i32, z: i32, bois: w::Essence) {
    q.plein([x - 1, 0, z - 1], [x + 1, 0, z + 1], b(CALCAIRE_TAILLE));
    q.met(x, 1, z, CLOCHE, 0);
    for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        q.plein([x + dx, 1, z + dz], [x + dx, 3, z + dz], w::fence(bois));
    }
    q.plein([x - 1, 4, z - 1], [x + 1, 4, z + 1], forme(q.toit, SLAB));
}

pub(crate) fn puits(q: &mut Maquette, x: i32, z: i32) {
    for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |c| (a, c))) {
        q.mets(x + dx, 0, z + dz, b(CALCAIRE));
        q.mets(x + dx, 1, z + dz, forme(CALCAIRE, WALL));
    }
    q.mets(x, 0, z, WATER);
    q.mets(x, 1, z, AIR);
    q.met(x + 2, 1, z, POMPE, X);
}

pub(crate) fn bancs(q: &mut Maquette) {
    for (x, z, s) in [(4, 8, MX), (12, 8, X), (8, 4, MZ), (8, 12, Z)] {
        q.met(x, 1, z, BANC, s);
    }
}

/// Un kiosque a musique : huit colonnes, un toit pointu, le piano dessous.
pub(crate) fn kiosque(q: &mut Maquette, bois: w::Essence, toit: usize) {
    let (a, z) = (5, 11);
    q.plein([a, 0, a], [z, 0, z], b(BRIQUE_ROUGE));
    q.plein([a, 1, a], [z, 1, z], w::slab(bois));
    q.plein([a + 1, 1, a + 1], [z - 1, 1, z - 1], w::planks(bois));
    for (x, k) in [(a, a), (z, a), (a, z), (z, z), (8, z), (a, 8), (z, 8)] {
        q.plein([x, 2, k], [x, 4, k], w::fence(bois));
    }
    for k in 0..4 {
        q.plein([a + k, 5 + k, a + k], [z - k, 5 + k, z - k], if k == 3 { forme(toit, SLAB) } else { forme(toit, SLAB) });
        if k < 3 {
            q.murs([a + k, 5 + k, a + k], [z - k, 5 + k, z - k], b(toit));
            q.plein([a + k + 1, 5 + k, a + k + 1], [z - k - 1, 5 + k, z - k - 1], AIR);
        }
    }
    q.pend(8, 8, 8);
    meuble(q, 8, 2, 9, PIANO, MZ);
    meuble(q, 8, 2, 7, TABOURET, MZ);
}

pub(crate) fn champs(g: u32) -> Rc<Maquette> {
    Rc::new(champ(g))
}

/// Les lots d'un bourg : une boutique par poste, puis des maisons, dans un ordre qui tient a la graine.
pub(crate) fn melange(c: &mut Chantier, mut v: Vec<Rc<Maquette>>) -> Vec<Rc<Maquette>> {
    for i in (1..v.len()).rev() {
        v.swap(i, c.rng.range(0, i as i32 + 1) as usize);
    }
    v
}

/// La grange du village, peinte autrement.
fn grange_de(mur: B) -> Rc<Maquette> {
    let mut q = grange();
    let rouge = clin(14);
    for case in q.cases.iter_mut().flatten() {
        if case.0 == rouge {
            case.0 = mur;
        }
    }
    Rc::new(q)
}

// ---------------------------------------------------------------- l'est (H6)

fn gris_de_mer() -> Style {
    Style { mur: b(BARDEAUX), coin: clin(0), sol: w::planks(w::PIN_LONG), toit: TOIT_ARDOISE, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) }
}

/// Le port baleinier : des maisons de bardeaux gris aux coins blancs, la promenade au faite des toits d'ou l'on guette
/// les voiles, l'arche en os de baleine, le baleinier dans son bassin, et l'auberge ou l'on attend de partir.
pub(crate) fn port(c: &mut Chantier) {
    let g = c.graine;
    let s = gris_de_mer();
    let p = place([b(GRANITE_GRIS_TAILLE), b(GRANITE_GRIS)], g, |q| {
        q.toit = TOIT_ARDOISE;
        // L'arche : deux machoires de baleine, dressees.
        for (x, y) in [(5, 1), (5, 2), (5, 3), (5, 4), (6, 5), (6, 6), (7, 7), (7, 8), (8, 8), (9, 8), (9, 7), (10, 6), (10, 5), (11, 4), (11, 3), (11, 2), (11, 1)] {
            q.mets(x, y, 5, BONE_BLOCK);
        }
        cloche(q, 8, 11, CHENE);
        puits(q, 3, 12);
        for (x, z) in [(13, 12), (14, 12), (13, 13), (2, 3), (3, 3)] {
            q.mets(x, 1, z, TARU);
        }
        q.mets(13, 2, 12, TARU);
        q.met(14, 1, 3, CASIER_HOMARDS, X);
        q.met(14, 1, 4, CASIER_HOMARDS, Z);
        q.met(14, 2, 4, CASIER_HOMARDS, X);
    });
    let guet = |g: u32, m: Option<B>| {
        let pat = Patron { etages: 2, l: 9, p: 10, avant: Avant::Rien, ..patron(s, g) };
        let pat = m.map_or(pat, |m| pat.metier(m));
        let r = pat.batir();
        let mut q = Rc::try_unwrap(r).ok().unwrap();
        // La promenade de la veuve, au faite.
        let y = q.dim[1] - 3;
        let zm = 2 + pat.p / 2;
        q.plein([3, y - 1, zm - 1], [7, y - 1, zm + 1], w::planks(CHENE));
        for z in zm - 1..=zm + 1 {
            for x in 3..=7 {
                if x == 3 || x == 7 || (z - zm).abs() == 1 {
                    q.mets(x, y, z, w::fence(CHENE));
                }
            }
        }
        Rc::new(q)
    };
    let auberge = Patron { l: 13, p: 12, etages: 2, avant: Avant::Porche, ..patron(Style { mur: clin(11), ..s }, g) }.metier(POSTE_CUISINIER).nomme("SPOUTER INN").batir();
    let mut lots = vec![auberge, guet(g, Some(CASIER_HOMARDS)), guet(g >> 1, Some(POSTE_MARCHAND)), guet(g >> 2, Some(POSTE_MENUISIER)), guet(g >> 3, Some(POSTE_FORGERON))];
    lots.extend([POSTE_TISSERAND, POSTE_DOCTEUR, CASIER_HOMARDS].map(|m| Patron { ..patron(s, g) }.metier(m).batir()));
    for k in 0..5 {
        lots.push(if k % 2 == 0 { guet(g >> k, None) } else { Patron { l: 9, p: 9, avant: Avant::Porche, ..patron(s, g >> k) }.batir() });
    }
    let croix = [
        vec![baleinier(), champs(g >> 3)],
        vec![eglise(Style { mur: clin(0), ..s }, 16, GLASS), Rc::new(ecole())],
        vec![Rc::new(ferme(g)), Patron { p: 9, ..patron(s, g >> 6) }.batir()],
        vec![guet(g >> 7, None), verger(w::POMMIER, 13, 13)],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le trois-mats dans son bassin : la coque noire et sa bande blanche, trois mats, des voiles carguees, les baleinieres.
fn baleinier() -> Rc<Maquette> {
    let (l, n) = (15, 34);
    let mut q = Maquette::new(l, 30, n);
    q.plein([0, 1, 0], [l - 1, 29, n - 1], AIR);
    let xm = 7;
    let (noir, blanc, pont) = (clin(15), clin(0), w::planks(w::PIN_LONG));
    // La coque : plus large en haut et au milieu, fine aux bouts.
    let demi = |z: i32, y: i32| -> i32 {
        let t = (z - n / 2).abs() as f32 / (n as f32 / 2.0 - 1.0);
        let large = 4.6 * (1.0 - t * t * t);
        let creux = [0.35, 0.65, 0.85, 1.0, 1.0, 1.0][(y - 2).clamp(0, 5) as usize];
        (large * creux).round() as i32
    };
    for z in 2..n - 2 {
        for y in 2..=7 {
            let d = demi(z, y);
            for x in xm - d..=xm + d {
                let bord = (x - xm).abs() == d || y == 2 || d != demi(z, y - 1) && (x - xm).abs() > demi(z, y - 1) || z == 2 || z == n - 3;
                q.mets(x, y, z, if y == 7 && !bord { AIR } else if bord { if y == 5 { blanc } else { noir } } else if y == 6 { pont } else { AIR });
            }
        }
    }
    // Les mats, les vergues, les voiles carguees, les haubans.
    for (z, h) in [(8, 26), (17, 29), (25, 24)] {
        q.plein([xm, 2, z], [xm, h - 4, z], w::log(w::PONDEROSA));
        q.plein([xm, h - 3, z], [xm, h - 1, z], w::fence(w::PONDEROSA));
        for (y, d) in [(12, 6), (18, 4)] {
            if y < h - 4 {
                for x in xm - d..=xm + d {
                    if x != xm {
                        q.met(x, y, z, w::log(w::PONDEROSA), w::AXIS_X);
                        q.mets(x, y - 1, z, crate::dyes::wool(0));
                    }
                }
            }
        }
        for y in 8..12 {
            for s in [-1, 1] {
                q.mets(xm + s * (4 - (y - 8) / 2).min(demi(z, 7)), y, z, GRILLE_FONTE);
            }
        }
    }
    // Le chaudron de brique ou l'on fond la graisse, le panneau de cale, la barre.
    q.plein([xm - 1, 7, 12], [xm + 1, 7, 13], b(BRIQUE_ROUGE));
    q.mets(xm, 8, 12, FONTE_OUVRAGEE);
    q.mets(xm + 1, 7, 20, TARU);
    q.mets(xm - 1, 7, 21, TARU);
    q.met(xm, 7, 28, ROUE_CHARIOT, MZ);
    q.met(xm - 2, 7, 22, CHEST, COFFRE);
    q.mets(xm + 1, 7, 28, LANTERN);
    // Les baleinieres pendues aux flancs.
    for z in [14, 15, 16] {
        for x in [xm - 5, xm + 5] {
            q.mets(x, 8, z, w::slab(CHENE));
        }
    }
    // L'echelle de coupee.
    for k in 0..5 {
        q.met(xm + 5 + (k == 0) as i32, 1 + k, 18 + (4 - k), w::stairs(CHENE), MZ);
        if k > 0 {
            q.plein([xm + 5, 1, 22 - k], [xm + 5, k, 22 - k], w::planks(CHENE));
        }
    }
    q.plein([xm + 5, 6, 17], [xm + 5, 6, 17], w::planks(CHENE));
    q.mets(xm + 4, 7, 17, AIR);
    q.enseigne(xm, 6, 1, "THE ESSEX");
    // Il flotte dans son bassin : tout descend de deux blocs, l'eau monte a la ligne du quai.
    let page = (l * n) as usize;
    q.cases.copy_within(2 * page.., 0);
    let fin = q.cases.len();
    q.cases[fin - 2 * page..].fill(None);
    for t in &mut q.textes {
        t.0[1] -= 2;
    }
    for z in 0..n {
        for x in 0..l {
            let quai = x == 0 || x == l - 1 || z == 0 || z == n - 1;
            if quai {
                q.mets(x, 0, z, b(GRANITE_GRIS_TAILLE));
            } else if q.case([x, 0, z]).is_none_or(|c| c.0 == AIR) {
                q.mets(x, 0, z, WATER);
            }
        }
    }
    // Les bittes du quai et ce qu'on charge.
    for z in [6, 17, 28] {
        for x in [0, l - 1] {
            q.mets(x, 1, z, w::log(CHENE));
        }
    }
    for (x, z) in [(l - 1, 10), (l - 1, 11), (0, 24), (0, 23)] {
        q.mets(x, 1, z, TARU);
    }
    Rc::new(q)
}

/// Le village de Nouvelle-Angleterre : des maisons blanches autour d'un pre, l'eglise blanche a longue fleche, les murets
/// de pierre seche, la grange rouge, les erables.
pub(crate) fn nouvelle_angleterre(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: clin(0), coin: clin(8), sol: w::planks(w::ERABLE), toit: TOIT_ARDOISE, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    let p = place([GRASS, GRASS], g, |q| {
        q.toit = TOIT_ARDOISE;
        for k in 0..17 {
            for (x, z) in [(k, 0), (k, 16), (0, k), (16, k)] {
                if (k - 8i32).abs() > 2 {
                    q.mets(x, 1, z, forme(GRANITE_GRIS, WALL));
                }
            }
            q.mets(k, 0, 8, GRAVEL);
            q.mets(8, 0, k, GRAVEL);
        }
        kiosque(q, CHENE, TOIT_ARDOISE);
        for (x, z) in [(3, 3), (13, 13), (3, 13)] {
            arbre(q, x, z, w::ERABLE, 5);
        }
        cloche(q, 13, 3, CHENE);
    });
    let teintes = [0, 4, 14, 0, 3, 8, 0];
    let maison = |k: usize| Patron { l: if k % 3 == 0 { 11 } else { 9 }, p: 9, etages: 2, avant: if k % 2 == 0 { Avant::Porche } else { Avant::Rien }, toit: if k % 4 == 1 { Toit::Pignon } else { Toit::Long }, ..patron(Style { mur: clin(teintes[(k + g as usize) % 7]), ..s }, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = [POSTE_MARCHAND, POSTE_CUISINIER, POSTE_MENUISIER, POSTE_FORGERON, POSTE_DOCTEUR, POSTE_TISSERAND, PIANO].iter().enumerate().map(|(k, m)| Patron { etages: 1 + (k as i32 + 1) % 2, p: 10, avant: Avant::Porche, ..maison(k) }.metier(*m).batir()).collect();
    lots.extend((0..6).map(|k| maison(k).batir()));
    let croix = [
        vec![eglise(Style { coin: clin(0), ..s }, 24, GLASS), verger(w::POMMIER, 18, 18)],
        vec![grange_de(clin(14)), Rc::new(chateau_d_eau())],
        vec![Rc::new(ecole()), Rc::new(ferme(g))],
        vec![champs(g >> 5), maison(8).batir()],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le hameau des Appalaches : des cabanes de rondins a cheminee de pierre, un porche et son fauteuil, le moulin a eau,
/// le violon et le banjo.
pub(crate) fn appalaches(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: RONDINS, coin: w::log(w::HICKORY), sol: w::planks(w::HICKORY), toit: BARDEAUX, bois: w::HICKORY, vitre: GLASS, cheminee: b(GRANITE_GRIS) };
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        cloche(q, 8, 8, w::HICKORY);
        puits(q, 3, 13);
        // Le feu ou l'on joue le soir, des rondins autour.
        q.mets(13, 1, 13, IRORI);
        for (x, z, a) in [(11, 13, w::AXIS_Z), (15, 13, w::AXIS_Z), (13, 11, w::AXIS_X), (13, 15, w::AXIS_X)] {
            q.met(x, 1, z, w::log(w::HICKORY), a);
        }
        arbre(q, 3, 3, w::CORNOUILLER, 4);
        arbre(q, 13, 3, w::HICKORY, 6);
    });
    let cabane = |k: usize| Patron { l: 9, p: 8 + (k % 2) as i32, avant: Avant::Porche, ..patron(s, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = [PIANO, POSTE_MARCHAND, POSTE_TRAPPEUR, POSTE_CUISINIER, POSTE_MENUISIER, POSTE_TISSERAND].iter().enumerate().map(|(k, m)| Patron { p: 10, ..cabane(k) }.metier(*m).batir()).collect();
    lots.extend((0..5).map(|k| cabane(k).batir()));
    let lots = melange(c, lots);
    let croix = [
        vec![moulin_a_eau(s, g), champs(1)],
        vec![eglise(Style { mur: w::planks(w::PIN_LONG), ..s }, 8, GLASS)],
        vec![grange_de(w::planks(w::PIN_LONG)), champs(2)],
        vec![Rc::new(ferme(0)), cabane(7).batir()],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le moulin a eau : sa meule, sa roue a aubes dans le bief.
pub(crate) fn moulin_a_eau(s: Style, g: u32) -> Rc<Maquette> {
    let base = Patron { l: 9, p: 11, etages: 2, avant: Avant::Rien, ..patron(Style { mur: w::planks(w::PIN_LONG), coin: b(GRANITE_GRIS), ..s }, g) }.metier(POSTE_MEUNIER).nomme("GRIST MILL").batir();
    let mut q = Maquette::new(17, base.dim[1], base.dim[2]);
    for z in 0..base.dim[2] {
        for y in 0..base.dim[1] {
            for x in 0..base.dim[0] {
                if let Some((bl, m)) = base.case([x, y, z]) {
                    q.met(x, y, z, bl, m);
                }
            }
        }
        // Le bief.
        for x in 11..=15 {
            q.mets(x, 0, z, if x == 11 || x == 15 { b(GRANITE_GRIS) } else { WATER });
            q.plein([x, 1, z], [x, 12, z], AIR);
        }
    }
    // La roue : deux cercles et douze pales.
    let (cy, cz) = (4, 7);
    for x in 12..=14 {
        for k in 0..48 {
            let a = k as f32 / 48.0 * std::f32::consts::TAU;
            let (y, z) = ((cy as f32 + a.sin() * 4.2).round() as i32, (cz as f32 + a.cos() * 4.2).round() as i32);
            if x != 13 || k % 4 == 0 {
                q.mets(x, y, z, w::planks(w::HICKORY));
            }
        }
        for d in 1..=3 {
            for (dy, dz) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                if x == 13 {
                    q.mets(x, cy + dy, cz + dz, w::fence(w::HICKORY));
                }
            }
        }
    }
    for x in 10..=14 {
        q.met(x, cy, cz, w::log(w::HICKORY), w::AXIS_X);
    }
    meuble(&mut q, 3, 1, 4, MOULIN_MAIS, X);
    q.textes = base.textes.clone();
    q.metier = base.metier;
    Rc::new(q)
}

/// Le quartier creole : des facades de couleur, des balcons de fonte a chaque etage, le toit d'ardoise, la place au
/// kiosque, le marche couvert, les reverberes.
pub(crate) fn creole(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: b(STUC), coin: clin(0), sol: w::planks(w::CYPRES), toit: TOIT_ARDOISE, bois: w::CYPRES, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    let p = place([b(GRANITE_GRIS_TAILLE), b(BRIQUE_ROUGE)], g, |q| {
        q.toit = TOIT_ARDOISE;
        kiosque(q, w::CYPRES, TOIT_ARDOISE);
        for (x, z) in [(2, 2), (14, 2), (2, 14), (14, 14)] {
            q.mets(x, 0, z, GRASS);
            arbre(q, x, z, w::CYPRES, 5);
        }
        for (x, z) in [(8, 2), (2, 8)] {
            meuble(q, x, 1, z, REVERBERE, 0);
        }
        cloche(q, 14, 8, w::CYPRES);
    });
    let murs = [clin(6), clin(3), b(STUC), clin(4), clin(5), b(BRIQUE_ROUGE), clin(1), clin(9)];
    let maison = |k: usize| Patron { l: 9, p: 11, etages: 2 + (k % 3 == 0) as i32, avant: Avant::Balcon, toit: if k % 2 == 0 { Toit::Long } else { Toit::Plat }, ..patron(Style { mur: murs[(k + g as usize) % 8], ..s }, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = [PIANO, POSTE_CUISINIER, POSTE_MARCHAND, CASIER_HOMARDS, POSTE_TISSERAND, POSTE_DOCTEUR, POSTE_FORGERON].iter().enumerate().map(|(k, m)| {
        let p = maison(k).metier(*m);
        if k == 0 { p.nomme("MUSIC HALL").batir() } else if k == 1 { p.nomme("GUMBO - BEIGNETS").batir() } else { p.batir() }
    }).collect();
    lots.extend((2..7).map(|k| maison(k).batir()));
    let croix = [
        vec![halle(), champs(4)],
        vec![eglise(Style { mur: b(STUC), coin: b(CALCAIRE), ..s }, 18, VITRAIL_BLEU)],
        vec![maison(9).batir(), Rc::new(ferme(1))],
        vec![Rc::new(ecole()), maison(4).batir()],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le marche couvert : une longue halle ouverte, ses etals.
fn halle() -> Rc<Maquette> {
    let mut q = Maquette::new(13, 11, 24);
    q.toit = TOIT_ARDOISE;
    q.plein([1, 0, 1], [11, 0, 22], b(BRIQUE_ROUGE));
    q.plein([0, 1, 0], [12, 10, 23], AIR);
    for z in (2..=21).step_by(4) {
        for x in [1, 11] {
            q.plein([x, 1, z], [x, 4, z], b(CALCAIRE_TAILLE));
        }
    }
    for x in [1, 11] {
        q.plein([x, 5, 1], [x, 5, 22], clin(0));
    }
    q.toit_z(0, 12, 0, 23, 6, clin(0));
    let etals: [B; 6] = [BOTTE_BLE, TARU, CASIER_HOMARDS, KABOCHA, BALLE_COTON, TARU];
    for (k, z) in (3..=20).step_by(3).enumerate() {
        for x in [3, 9] {
            q.met(x, 1, z, TABLE_FERME, if x == 3 { X } else { MX });
            q.mets(x, 1, z + 1, etals[(k + (x == 9) as usize * 2) % 6]);
        }
    }
    for z in [6, 12, 18] {
        q.plein([2, 5, z], [10, 5, z], w::planks(w::CYPRES));
        q.pend(6, 4, z);
    }
    q.enseigne(5, 4, 0, "MARKET");
    Rc::new(q)
}

// ---------------------------------------------------------------- l'ouest (H7)

/// La ville du Far West : le bois brut et blanchi, les fausses facades, le saloon, le bureau du sherif et sa cellule,
/// la banque, l'ecurie, le chateau d'eau, les saguaros.
pub(crate) fn far_west(c: &mut Chantier) {
    let g = c.graine;
    let s = style_du_far_west();
    let adobe = |k: usize| masure(s, g, k);
    let (p, lots) = (place_du_far_west(g), lots_du_far_west(g));
    let croix = [
        vec![ecurie(s), Rc::new(eolienne())],
        vec![Rc::new(chateau_d_eau()), Rc::new(ecole())],
        vec![grange_de(w::planks(w::PONDEROSA))],
        vec![eglise(Style { mur: w::planks(w::TREMBLE), ..s }, 8, GLASS), adobe(6)],
    ];
    deux_rues(c, p, lots, croix);
}

fn style_du_far_west() -> Style {
    Style { mur: w::planks(w::MESQUITE), coin: w::planks(w::PONDEROSA), sol: w::planks(w::PONDEROSA), toit: BARDEAUX, bois: w::PONDEROSA, vitre: GLASS, cheminee: b(ADOBE) }
}

/// Sa place : la cloche, le puits, l'abreuvoir, deux saguaros.
pub(crate) fn place_du_far_west(g: u32) -> Rc<Maquette> {
    place([crate::tsuika::MICHI, SAND], g, |q| {
        cloche(q, 8, 8, w::PONDEROSA);
        puits(q, 3, 12);
        q.met(13, 1, 4, ABREUVOIR, MZ);
        q.met(12, 1, 4, ABREUVOIR, MZ);
        for x in 11..=14 {
            q.mets(x, 1, 5, w::fence(w::PONDEROSA));
        }
        for (x, z, h) in [(3, 3, 4), (13, 13, 5)] {
            q.mets(x, 0, z, SAND);
            q.plein([x, 1, z], [x, h, z], SAGUARO);
            q.mets(x + 1, 3, z, SAGUARO);
            q.mets(x + 1, 4, z, SAGUARO);
        }
        q.met(11, 1, 12, ROUE_CHARIOT, Z);
        q.mets(5, 1, 4, TARU);
    })
}

/// Une masure d'adobe.
fn masure(s: Style, g: u32, k: usize) -> Rc<Maquette> {
    Patron { l: 9, p: 8, toit: Toit::Plat, avant: Avant::Rien, ..patron(Style { mur: b(ADOBE), coin: b(ADOBE), sol: crate::tsuika::MICHI, toit: ADOBE, ..s }, g >> k) }.batir()
}

/// Les maisons de sa grand-rue : le saloon d'abord.
pub(crate) fn lots_du_far_west(g: u32) -> Vec<Rc<Maquette>> {
    let s = style_du_far_west();
    let murs = [w::planks(w::MESQUITE), w::planks(w::PONDEROSA), w::planks(w::TREMBLE), clin(12), w::planks(w::HICKORY)];
    let boite = |k: usize| Patron { l: 9, p: 10, etages: 1 + (k % 4 == 3) as i32, avant: Avant::Facade, toit: Toit::Plat, ..patron(Style { mur: murs[(k + g as usize) % 5], ..s }, g >> k) };
    let mut lots = vec![Rc::new(saloon(g)), prison(s), banque(s)];
    lots.extend([POSTE_MARCHAND, POSTE_FORGERON, POSTE_ORPAILLEUR, POSTE_TELEGRAPHISTE, POSTE_DOCTEUR, SIGNAL, POSTE_MENUISIER].iter().enumerate().map(|(k, m)| boite(k).metier(*m).batir()));
    let adobe = |k: usize| masure(s, g, k);
    lots.extend((0..5).map(|k| if k % 2 == 0 { adobe(k) } else { Patron { metier: None, ..boite(k) }.batir() }));
    lots
}

/// Le bureau du sherif : son comptoir, et une cellule vide a barreaux.
fn prison(s: Style) -> Rc<Maquette> {
    let q = Patron { avant: Avant::Facade, toit: Toit::Plat, l: 9, p: 10, ..patron(s, 3) }.nomme("SHERIFF").batir();
    let mut q = Rc::try_unwrap(q).ok().unwrap();
    q.plein([2, 1, 3], [8, 3, 10], AIR);
    for z in 7..=10 {
        q.plein([5, 1, z], [5, 4, z], IRON_BARS);
    }
    q.plein([6, 1, 7], [8, 4, 7], IRON_BARS);
    q.plein([6, 1, 7], [6, 2, 7], AIR);
    q.lit(7, 1, 10, X);
    q.lit(3, 1, 10, MX);
    q.met(3, 1, 5, TABLE_FERME, MZ);
    meuble(&mut q, 3, 1, 6, CHAISE, MZ);
    q.mets(3, 2, 5, LAMPE_PETROLE);
    q.mets(2, 1, 3, BOOKSHELF);
    q.met(8, 1, 4, CHEST, COFFRE);
    q.pend(5, 4, 5);
    Rc::new(q)
}

/// La banque de brique : les guichets grilles, la chambre forte.
fn banque(s: Style) -> Rc<Maquette> {
    let st = Style { mur: b(BRIQUE_ROUGE), coin: b(CALCAIRE_TAILLE), sol: b(CALCAIRE_TAILLE), ..s };
    let q = Patron { avant: Avant::Rien, toit: Toit::Plat, l: 9, p: 10, etages: 1, ..patron(st, 1) }.nomme("BANK").batir();
    let mut q = Rc::try_unwrap(q).ok().unwrap();
    q.plein([2, 1, 3], [8, 3, 10], AIR);
    q.plein([2, 1, 6], [8, 1, 6], w::planks(w::HICKORY));
    q.plein([2, 2, 6], [8, 3, 6], IRON_BARS);
    q.mets(8, 1, 6, AIR);
    q.mets(8, 2, 6, AIR);
    q.plein([5, 1, 8], [7, 3, 10], IRON_BLOCK);
    q.mets(6, 1, 9, GOLD_BLOCK);
    q.lit(3, 1, 10, MX);
    q.met(2, 1, 8, CHEST, COFFRE);
    q.met(2, 1, 3, HORLOGE_HAUTE, X);
    q.met(2, 2, 3, HORLOGE_HAUTE, X | DOOR_UPPER);
    q.pend(5, 4, 5);
    Rc::new(q)
}

/// L'ecurie de louage : des stalles, le foin, et le lit du palefrenier.
fn ecurie(s: Style) -> Rc<Maquette> {
    let mut q = Maquette::new(15, 13, 20);
    q.toit = s.toit;
    q.plein([1, 0, 1], [13, 0, 12], crate::tsuika::MICHI);
    q.plein([0, 1, 0], [14, 12, 19], AIR);
    q.murs([1, 1, 1], [13, 4, 12], s.mur);
    q.toit_z(0, 14, 0, 13, 5, s.mur);
    for z in [1, 12] {
        q.plein([6, 1, z], [8, 3, z], AIR);
    }
    for z in [3, 6, 9] {
        for x in [2, 3, 4, 10, 11, 12] {
            q.mets(x, 1, z, w::fence(s.bois));
        }
        q.mets(2, 1, z + 1, BOTTE_BLE);
        q.met(12, 1, z + 1, ABREUVOIR, MX);
    }
    q.lit(3, 1, 11, MX);
    q.met(12, 1, 2, CHEST, COFFRE);
    q.plein([2, 4, 6], [12, 4, 6], w::planks(s.bois));
    q.pend(7, 3, 6);
    q.met(11, 1, 11, POSTE_ELEVEUR, MZ);
    q.metier = profession_of_site(POSTE_ELEVEUR);
    q.enseigne(7, 5, 0, "LIVERY STABLE");
    for x in 0..=14 {
        q.mets(x, 1, 19, CLOTURE_RANCH);
    }
    for z in 13..=19 {
        for x in [0, 14] {
            q.mets(x, 1, z, CLOTURE_RANCH);
        }
    }
    for x in [1, 2, 3, 4, 10, 11, 12, 13] {
        q.mets(x, 1, 13, CLOTURE_RANCH);
    }
    q.betes = vec![([4, 1, 16], crate::mobs::UMA), ([7, 1, 17], crate::mobs::UMA), ([11, 1, 16], crate::mobs::UMA)];
    Rc::new(q)
}

/// Le camp de mineurs : le chevalement au-dessus du puits, le sluice, les tentes de toile, les cabanes, le bureau
/// d'essai et la cantine.
pub(crate) fn mineurs(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: RONDINS, coin: w::log(w::PONDEROSA), sol: w::planks(w::PONDEROSA), toit: BARDEAUX, bois: w::PONDEROSA, vitre: GLASS, cheminee: b(GRANITE_GRIS) };
    let p = place([GRAVEL, crate::tsuika::MICHI], g, |q| {
        // Le sluice : une longue rigole de bois en pente, et le gravier qu'on y lave.
        for z in 1..=15 {
            q.mets(2, 1 + (z < 8) as i32, z, w::planks(w::PONDEROSA));
            q.mets(4, 1 + (z < 8) as i32, z, w::planks(w::PONDEROSA));
            q.mets(3, (z < 8) as i32, z, w::planks(w::PONDEROSA));
            q.met(3, 1 + (z < 8) as i32, z, WATER, if z < 8 { 1 } else { 2 });
        }
        q.plein([2, 1, 0], [4, 2, 0], w::planks(w::PONDEROSA));
        q.plein([2, 1, 16], [4, 1, 16], w::planks(w::PONDEROSA));
        q.mets(5, 1, 12, GRAVIER_OR);
        q.mets(6, 1, 13, GRAVEL);
        cloche(q, 9, 9, w::PONDEROSA);
        q.mets(13, 1, 13, IRORI);
        for (x, z, a) in [(11, 13, w::AXIS_Z), (15, 13, w::AXIS_Z), (13, 11, w::AXIS_X)] {
            q.met(x, 1, z, w::log(w::PONDEROSA), a);
        }
        // Le bout de voie et son minerai.
        for z in 0..7 {
            q.met(13, 1, z, RAIL, 0);
        }
        q.mets(14, 1, 6, COAL_ORE);
        q.mets(12, 1, 6, IRON_ORE);
    });
    let cabane = |k: usize| Patron { l: 9, p: 8, avant: if k % 2 == 0 { Avant::Porche } else { Avant::Rien }, ..patron(s, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = [POSTE_ORPAILLEUR, POSTE_FORGERON, POSTE_CUISINIER, POSTE_MARCHAND, POSTE_TELEGRAPHISTE, POSTE_DOCTEUR].iter().enumerate().map(|(k, m)| Patron { p: 10, avant: if k % 2 == 0 { Avant::Facade } else { Avant::Porche }, ..cabane(k) }.metier(*m).batir()).collect();
    for k in 0..7 {
        lots.push(if k % 2 == 0 { tente(g >> k) } else { cabane(k).batir() });
    }
    let lots = melange(c, lots);
    let croix = [vec![chevalement(), tente(1)], vec![bocard(s), tente(2)], vec![cabane(2).batir(), tente(3)], vec![ecurie(s)]];
    deux_rues(c, p, lots, croix);
}

/// Une tente de toile sur un plancher : un lit, un coffre, une lampe.
pub(crate) fn tente(g: u32) -> Rc<Maquette> {
    let mut q = Maquette::new(7, 7, 8);
    let toile = crate::dyes::wool([0, 8, 12][(g % 3) as usize]);
    q.plein([0, 1, 0], [6, 6, 7], AIR);
    q.plein([1, 0, 1], [5, 0, 6], w::planks(w::PONDEROSA));
    for z in 1..=6 {
        for (k, x) in [(0, 0), (0, 6), (1, 1), (1, 5), (2, 2), (2, 4), (3, 3)] {
            q.mets(x, 1 + k, z, toile);
            if k > 0 {
                q.mets(x, k, z, if z == 6 { toile } else { AIR });
            }
        }
        for x in [0, 6] {
            q.mets(x, 1, z, toile);
        }
    }
    for y in 1..=3 {
        for x in 1 + (y - 1)..=5 - (y - 1) {
            q.mets(x, y, 6, toile);
        }
        q.mets(3, y, 1, AIR);
    }
    q.lit(2, 1, 5, X);
    q.met(4, 1, 5, CHEST, COFFRE);
    q.plein([3, 4, 0], [3, 4, 7], w::fence(w::PONDEROSA));
    q.mets(4, 1, 2, LAMPE_PETROLE);
    Rc::new(q)
}

/// Le chevalement : quatre pieds penches, la molette, la cabane du treuil, et le puits qui s'enfonce (bouche).
fn chevalement() -> Rc<Maquette> {
    let mut q = Maquette::new(13, 19, 17);
    q.plein([0, 1, 0], [12, 18, 16], AIR);
    q.plein([2, 0, 1], [10, 0, 9], w::planks(w::PONDEROSA));
    for y in 1..=14 {
        let d = 4 - y / 4;
        for (sx, sz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            q.mets(6 + sx * d, y, 5 + sz * d, w::log(w::PONDEROSA));
        }
        if y % 4 == 3 {
            for k in -d + 1..d {
                for (x, z) in [(6 + k, 5 - d), (6 + k, 5 + d), (6 - d, 5 + k), (6 + d, 5 + k)] {
                    q.mets(x, y, z, w::fence(w::PONDEROSA));
                }
            }
        }
    }
    q.plein([4, 15, 3], [8, 15, 7], w::planks(w::PONDEROSA));
    q.met(6, 17, 4, ROUE_CHARIOT, X);
    q.met(6, 17, 5, ROUE_CHARIOT, X);
    q.plein([6, 16, 6], [6, 17, 6], w::fence(w::PONDEROSA));
    // Le puits : barre de planches, la cage pend.
    q.plein([5, 0, 4], [7, 0, 6], w::trapdoor(w::PONDEROSA));
    q.plein([6, 2, 5], [6, 14, 5], IRON_CHAIN);
    for (x, z) in [(4, 3), (8, 3), (4, 7), (8, 7)] {
        q.mets(x, 1, z, CLOTURE_RANCH);
    }
    // La cabane du treuil.
    q.plein([3, 0, 11], [9, 0, 15], w::planks(w::PONDEROSA));
    q.murs([3, 1, 11], [9, 3, 15], b(TOLE_ONDULEE));
    q.plein([2, 4, 10], [10, 4, 16], forme(TOLE_ONDULEE, SLAB));
    q.porte(6, 1, 11, w::PONDEROSA, Z);
    q.mets(5, 1, 14, FURNACE);
    q.mets(6, 1, 14, IRON_BLOCK);
    q.met(8, 1, 14, CHEST, COFFRE);
    q.pend(6, 3, 13);
    for z in 0..=3 {
        q.met(10, 1, z, RAIL, 0);
    }
    Rc::new(q)
}

/// Le bocard : le moulin a minerai, en gradins de tole contre la pente.
fn bocard(s: Style) -> Rc<Maquette> {
    let mut q = Maquette::new(13, 16, 18);
    q.toit = TOLE_ONDULEE;
    q.plein([0, 1, 0], [12, 15, 17], AIR);
    for (k, z) in [(0, 2), (1, 7), (2, 12)] {
        let h = 5 + 3 * k;
        q.plein([1, 0, z], [11, 0, z + 4], s.sol);
        q.murs([1, 1, z], [11, h, z + 4], s.mur);
        q.plein([0, h + 1, z - 1], [12, h + 1, z + 4], forme(TOLE_ONDULEE, SLAB));
        for x in [3, 6, 9] {
            q.plein([x, h - 1, z], [x, h - 1, z], GLASS);
        }
        if k > 0 {
            q.plein([4, 1, z], [8, 3, z], AIR);
        }
    }
    q.plein([2, 1, 3], [10, 4, 5], AIR);
    q.porte(6, 1, 2, s.bois, Z);
    for x in [3, 5, 7, 9] {
        q.plein([x, 1, 14], [x, 3, 14], IRON_BLOCK);
        q.plein([x, 4, 14], [x, 7, 14], w::log(w::PONDEROSA));
        q.mets(x, 1, 13, if x % 4 == 1 { GOLD_ORE } else { GRAVIER_OR });
    }
    q.lit(3, 1, 10, MX);
    q.met(9, 1, 10, CHEST, COFFRE);
    q.pend(6, 5, 4);
    q.met(10, 1, 4, POSTE_FORGERON, MX);
    q.metier = profession_of_site(POSTE_FORGERON);
    q.enseigne(6, 3, 1, "STAMP MILL");
    Rc::new(q)
}

/// Le rancho : l'hacienda autour de son patio, la chapelle a mur-clocher, les arcades blanches sous les tuiles rondes,
/// les orangers, le corral.
pub(crate) fn rancho(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: b(STUC), coin: b(STUC), sol: b(BRIQUE_ROUGE), toit: TUILE_RONDE, bois: w::MESQUITE, vitre: GLASS, cheminee: b(ADOBE) };
    let p = place([b(ADOBE), b(BRIQUE_ROUGE)], g, |q| {
        q.toit = TUILE_RONDE;
        // La fontaine a deux vasques.
        for z in 5..=11 {
            for x in 5..=11 {
                let d = (x - 8i32).pow(2) + (z - 8i32).pow(2);
                if d <= 10 {
                    q.mets(x, 0, z, b(CALCAIRE));
                    q.mets(x, 1, z, if d > 5 { forme(CALCAIRE, SLAB) } else { WATER });
                }
            }
        }
        q.plein([8, 1, 8], [8, 3, 8], forme(CALCAIRE, WALL));
        q.mets(8, 4, 8, WATER);
        for (x, z) in [(3, 3), (13, 3), (3, 13), (13, 13)] {
            q.mets(x, 0, z, GRASS);
            arbre(q, x, z, w::MIKAN, 4);
        }
        cloche(q, 8, 14, w::MESQUITE);
    });
    let case = |k: usize| Patron { l: 9 + 2 * (k % 2) as i32, p: 9, avant: if k % 3 == 0 { Avant::Porche } else { Avant::Rien }, ..patron(Style { mur: if k % 2 == 0 { b(STUC) } else { b(ADOBE) }, ..s }, g >> k) };
    let mut lots = vec![hacienda(s)];
    lots.extend([POSTE_MARCHAND, POSTE_TISSERAND, POSTE_FORGERON, POSTE_CUISINIER, POSTE_MENUISIER].iter().enumerate().map(|(k, m)| Patron { p: 10, l: 9, avant: Avant::Porche, ..case(k) }.metier(*m).batir()));
    lots.extend((0..5).map(|k| case(k).batir()));
    let croix = [
        vec![mission(s), verger(w::MIKAN, 18, 18)],
        vec![ecurie(Style { mur: b(ADOBE), ..s }), champs(3)],
        vec![Rc::new(ferme(0)), verger(w::AVOCATIER, 13, 18)],
        vec![case(8).batir(), champs(2)],
    ];
    deux_rues(c, p, lots, croix);
}

/// L'hacienda : quatre ailes basses autour d'un patio a arcades.
fn hacienda(s: Style) -> Rc<Maquette> {
    let n = 23;
    let mut q = Maquette::new(n, 10, n);
    q.toit = s.toit;
    q.plein([0, 1, 0], [n - 1, 9, n - 1], AIR);
    q.plein([1, 0, 1], [n - 2, 0, n - 2], s.sol);
    q.murs([1, 1, 1], [n - 2, 4, n - 2], s.mur);
    q.murs([6, 1, 6], [n - 7, 4, n - 7], s.mur);
    // Le toit : une seule pente de tuiles, du patio vers le dehors.
    for k in 0..4 {
        let (a, z) = (k, n - 1 - k);
        for i in a..=z {
            q.met(i, 5 + k / 2, a, forme(s.toit, if k % 2 == 0 { SLAB } else { BLOCK }), 0);
            q.mets(i, 5 + k / 2, z, forme(s.toit, if k % 2 == 0 { SLAB } else { BLOCK }));
            q.mets(a, 5 + k / 2, i, forme(s.toit, if k % 2 == 0 { SLAB } else { BLOCK }));
            q.mets(z, 5 + k / 2, i, forme(s.toit, if k % 2 == 0 { SLAB } else { BLOCK }));
        }
    }
    for k in 4..8 {
        let (a, z) = (k, n - 1 - k);
        for i in a..=z {
            for (x, zz) in [(i, a), (i, z), (a, i), (z, i)] {
                q.mets(x, 6 - (k - 4) / 2, zz, forme(s.toit, if k % 2 == 0 { BLOCK } else { SLAB }));
            }
        }
    }
    // Les arcades du patio et son jardin.
    for k in (8..n - 8).step_by(2) {
        for (x, z) in [(k, 6), (k, n - 7), (6, k), (n - 7, k)] {
            q.plein([x, 1, z], [x, 3, z], AIR);
        }
    }
    for i in 7..n - 7 {
        for j in 7..n - 7 {
            q.mets(i, 0, j, if (i + j) % 5 == 0 { GRASS } else { b(ADOBE) });
        }
    }
    puits(&mut q, 11, 11);
    for (x, z) in [(8, 8), (14, 14)] {
        q.mets(x, 0, z, GRASS);
        q.mets(x, 1, z, AGAVE);
    }
    // Les chambres, la cuisine, la salle.
    q.plein([11, 1, 1], [11, 3, 1], AIR);
    q.plein([10, 1, 1], [12, 3, 1], AIR);
    q.plein([10, 1, 6], [12, 3, 6], AIR);
    for z in [8, 12, 16] {
        q.plein([2, 1, z], [5, 4, z], s.mur);
        q.plein([4, 1, z], [4, 2, z], AIR);
        q.lit(3, 1, z - 2, MX);
        q.mets(1, 2, z - 2, s.vitre);
        q.mets(1, 3, z - 2, s.vitre);
        q.pend(4, 4, z - 2);
    }
    q.met(2, 1, 18, CHEST, COFFRE);
    meuble(&mut q, n - 3, 1, 9, FURNACE, MX);
    meuble(&mut q, n - 3, 1, 10, PLAN_CUISINE, MX);
    q.met(n - 3, 1, 13, POSTE_CUISINIER, MX);
    q.met(n - 5, 1, 11, TABLE_FERME, MZ);
    meuble(&mut q, n - 5, 1, 12, CHAISE, MZ);
    q.pend(n - 4, 4, 11);
    for x in [8, 11, 14] {
        q.met(x, 1, n - 4, TABLE_FERME, MZ);
        meuble(&mut q, x + 1, 1, n - 4, CHAISE, MX);
        q.plein([x, 2, n - 2], [x, 3, n - 2], s.vitre);
    }
    q.pend(11, 4, n - 4);
    q.metier = profession_of_site(POSTE_CUISINIER);
    Rc::new(q)
}

/// La chapelle de la mission : un mur-clocher blanc, ses trois cloches dans leurs arches.
fn mission(s: Style) -> Rc<Maquette> {
    let mut q = Maquette::new(13, 17, 22);
    q.toit = s.toit;
    q.plein([0, 1, 0], [12, 16, 21], AIR);
    q.plein([1, 0, 1], [11, 0, 20], s.sol);
    q.murs([1, 1, 2], [11, 6, 20], s.mur);
    q.toit_z(0, 12, 3, 21, 7, s.mur);
    for (y, d) in [(7, 5), (8, 5), (9, 5), (10, 4), (11, 4), (12, 3), (13, 2), (14, 1), (15, 0)] {
        q.plein([6 - d, y, 2], [6 + d, y, 2], s.mur);
    }
    for (x, y) in [(3, 8), (9, 8), (6, 11)] {
        q.plein([x, y, 2], [x, y + 1, 2], AIR);
        q.mets(x, y, 2, CLOCHE);
    }
    q.mets(6, 16, 2, w::fence(s.bois));
    q.plein([5, 1, 2], [7, 3, 2], b(ADOBE));
    q.porte(6, 1, 2, s.bois, Z);
    for z in [6, 10, 14] {
        for x in [1, 11] {
            q.plein([x, 3, z], [x, 4, z], VITRAIL_DORE);
        }
    }
    for z in [7, 9, 11, 13] {
        for x in [3, 4, 8, 9] {
            q.met(x, 1, z, BANC, Z);
        }
    }
    q.plein([4, 1, 18], [8, 1, 18], b(CALCAIRE));
    for x in [4, 8] {
        q.mets(x, 2, 18, LANTERN);
    }
    q.plein([2, 6, 10], [10, 6, 10], w::planks(s.bois));
    q.pend(6, 5, 10);
    q.lit(9, 1, 16, MX);
    q.met(2, 1, 19, CHEST, COFFRE);
    Rc::new(q)
}

/// Le village de la vallee centrale : des rangs d'agrumes et d'avocatiers a perte de vue, les fermes japonaises et
/// mexicaines cote a cote, le hangar aux fruits au bord de la voie.
pub(crate) fn vallee(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: clin(0), coin: clin(13), sol: w::planks(w::SEQUOIA), toit: BARDEAUX, bois: w::SEQUOIA, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    let p = place([crate::tsuika::MICHI, GRASS], g, |q| {
        cloche(q, 8, 8, w::SEQUOIA);
        puits(q, 3, 12);
        bancs(q);
        for (x, z) in [(3, 3), (13, 3), (13, 13)] {
            arbre(q, x, z, w::MIKAN, 4);
        }
    });
    let tons = [0, 13, 4, 3, 0];
    let maison = |k: usize| Patron { l: 9, p: 9, avant: Avant::Porche, ..patron(Style { mur: clin(tons[(k + g as usize) % 5]), ..s }, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = vec![hangar()];
    lots.extend([POSTE_MARCHAND, POSTE_CUISINIER, POSTE_DOCTEUR, POSTE_FORGERON, POSTE_TELEGRAPHISTE].iter().enumerate().map(|(k, m)| Patron { p: 10, ..maison(k) }.metier(*m).batir()));
    lots.extend((0..6).map(|k| if k % 3 == 1 { maison_japonaise(g >> k, None, None) } else { maison(k).batir() }));
    let croix = [
        vec![verger(w::MIKAN, 23, 23), Rc::new(ecole())],
        vec![verger(w::AVOCATIER, 23, 18), Rc::new(eolienne())],
        vec![Rc::new(ferme(g)), verger(w::MIKAN, 18, 18), champs(2)],
        vec![Rc::new(chateau_d_eau()), champs(1), verger(w::POMMIER, 18, 18)],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le hangar ou l'on trie et emballe les fruits, son quai de chargement.
fn hangar() -> Rc<Maquette> {
    let mut q = Maquette::new(17, 12, 14);
    q.toit = TOLE_ONDULEE;
    q.plein([0, 1, 0], [16, 11, 13], AIR);
    q.plein([1, 0, 0], [15, 0, 12], w::planks(w::SEQUOIA));
    q.murs([1, 1, 3], [15, 4, 12], clin(13));
    q.toit_x(0, 16, 2, 13, 5, clin(13));
    q.plein([4, 1, 3], [12, 3, 3], AIR);
    for x in [4, 8, 12] {
        q.met(x, 1, 7, TABLE_FERME, MZ);
        q.mets(x + 1, 1, 7, TARU);
        q.mets(x, 1, 10, TARU);
        q.mets(x, 2, 10, TARU);
        q.mets(x - 1, 1, 10, TARU);
    }
    q.plein([2, 4, 7], [14, 4, 7], w::planks(w::SEQUOIA));
    for x in [5, 11] {
        q.pend(x, 3, 7);
    }
    q.lit(3, 1, 5, MX);
    q.lit(14, 1, 5, X);
    q.met(2, 1, 11, CHEST, COFFRE);
    q.met(14, 1, 9, POSTE_FERMIER, MX);
    q.metier = profession_of_site(POSTE_FERMIER);
    q.enseigne(8, 4, 2, "SUNNY GROVE FRUIT");
    Rc::new(q)
}

// ---------------------------------------------------------------- les quartiers d'Asie (H7)

/// Une maison de ville japonaise d'outre-mer : le bas en brique ou en clin, l'etage de hinoki sous un toit de kawara, les
/// parois de papier, le noren a la porte.
fn maison_japonaise(g: u32, metier: Option<B>, nom: Option<&'static str>) -> Rc<Maquette> {
    let s = Style { mur: w::planks(w::HINOKI), coin: w::log(w::SUGI), sol: w::planks(w::HINOKI), toit: KAWARA, bois: w::SUGI, vitre: SHOJI, cheminee: b(BRIQUE_ROUGE) };
    let pat = Patron { l: 9, p: 10, etages: 1 + (metier.is_some() || g & 1 == 0) as i32, avant: Avant::Porche, ..patron(s, g) };
    let pat = metier.map_or(pat, |m| pat.metier(m));
    let pat = nom.map_or(pat, |n| pat.nomme(n));
    let mut q = Rc::try_unwrap(pat.batir()).ok().unwrap();
    if metier.is_some() {
        // Le bas en brique, comme toute la rue ; le noren aux deux battants.
        for z in 2..=11 {
            for x in [1, 9] {
                for y in 1..=3 {
                    if q.case([x, y, z]).is_some_and(|c| c.0 == s.mur || c.0 == s.coin) {
                        q.mets(x, y, z, b(BRIQUE_ROUGE));
                    }
                }
            }
        }
        for x in [4, 6] {
            q.met(x, 3, 1, crate::dyes::wall_banner([11, 14, 13][(g % 3) as usize]), MZ);
        }
    } else {
        for z in 3..=10 {
            for x in 2..=8 {
                if q.case([x, 0, z]).is_some() && (x + z) % 2 == 0 {
                    q.met(x, 0, z, TATAMI, (x % 2) as u8);
                } else {
                    q.met(x, 0, z, TATAMI, 0);
                }
            }
        }
    }
    for x in [1, 9] {
        q.met(x, 3, 1, LANTERN, 1);
    }
    Rc::new(q)
}

/// Le quartier japonais : les enseignes des deux pays, le bain public, le temple de bois, le jardin et son torii, le
/// terrain de baseball des gamins.
pub(crate) fn japantown(c: &mut Chantier) {
    let g = c.graine;
    let p = place([b(GRANITE_GRIS_TAILLE), GRAVEL], g, |q| {
        // Un torii, un etang, deux cerisiers.
        for x in [5, 11] {
            q.plein([x, 1, 3], [x, 5, 3], w::log(w::SAKURA));
        }
        q.plein([4, 5, 3], [12, 5, 3], w::planks(w::SAKURA));
        q.plein([3, 7, 3], [13, 7, 3], forme(KAWARA, SLAB));
        q.plein([4, 6, 3], [12, 6, 3], w::planks(w::SAKURA));
        for z in 6..=10 {
            for x in 5..=11 {
                q.mets(x, 0, z, if (x - 8i32).abs() + (z - 8i32).abs() < 5 { WATER } else { MOSS });
            }
        }
        for (x, z) in [(3, 12), (13, 12)] {
            q.mets(x, 0, z, GRASS);
            arbre(q, x, z, w::SAKURA, 5);
        }
        cloche(q, 8, 14, w::SAKURA);
    });
    let mut lots: Vec<Rc<Maquette>> = [
        (POSTE_CUISINIER, "UDON - SOBA"),
        (POSTE_MARCHAND, "KOBAYASHI & SONS"),
        (POSTE_DOCTEUR, "Dr. ITO"),
        (POSTE_TISSERAND, "DRY GOODS"),
        (CASIER_HOMARDS, "FISH MARKET"),
        (POSTE_INSTITUTRICE, "NICHIGO GAKUEN"),
    ].iter().enumerate().map(|(k, (m, n))| maison_japonaise(g >> k, Some(*m), Some(n))).collect();
    lots.insert(2, bain_public());
    lots.extend((0..5).map(|k| maison_japonaise(g >> k | (k == 1) as u32, None, None)));
    let brique = Style { mur: b(BRIQUE_ROUGE), coin: b(CALCAIRE_TAILLE), sol: w::planks(CHENE), toit: TOIT_ARDOISE, bois: CHENE, vitre: GLASS, cheminee: b(BRIQUE_ROUGE) };
    lots.push(Patron { etages: 3, p: 11, toit: Toit::Plat, ..patron(brique, g) }.metier(POSTE_TELEGRAPHISTE).batir());
    let croix = [
        vec![losange(), maison_japonaise(g, None, None)],
        vec![temple(), maison_japonaise(g >> 1, None, None)],
        vec![verger(w::MIKAN, 13, 13), champs(g)],
        vec![Patron { etages: 2, p: 9, toit: Toit::Plat, ..patron(brique, g >> 2) }.batir(), champs(3)],
    ];
    deux_rues(c, p, lots, croix);
}

/// Le bain public : la cheminee haute, le bassin chaud, les vestiaires.
fn bain_public() -> Rc<Maquette> {
    let mut q = Maquette::new(13, 18, 15);
    q.toit = KAWARA;
    let mur = w::planks(w::HINOKI);
    q.plein([0, 1, 0], [12, 17, 14], AIR);
    q.plein([1, 0, 1], [11, 0, 13], b(CARREAUX_METRO));
    q.murs([1, 1, 2], [11, 4, 13], mur);
    q.toit_x(0, 12, 1, 14, 5, mur);
    q.porte(6, 1, 2, w::HINOKI, Z);
    for x in [3, 9] {
        q.plein([x, 2, 2], [x, 3, 2], SHOJI);
    }
    for (x, t) in [(5, 11), (7, 14)] {
        q.met(x, 3, 1, crate::dyes::wall_banner(t), MZ);
    }
    q.enseigne(6, 4, 1, "SENTO - BATH");
    // Le bassin.
    q.plein([3, 0, 8], [9, 0, 11], WATER);
    q.plein([2, 1, 6], [10, 4, 6], w::planks(w::SUGI));
    q.plein([4, 1, 6], [4, 2, 6], AIR);
    q.plein([8, 1, 6], [8, 2, 6], AIR);
    q.mets(10, 1, 12, FURNACE);
    q.plein([11, 1, 13], [11, 16, 13], b(BRIQUE_ROUGE));
    q.lit(3, 1, 4, MX);
    q.met(10, 1, 4, CHEST, COFFRE);
    q.plein([2, 4, 9], [10, 4, 9], w::planks(w::SUGI));
    q.pend(6, 3, 9);
    q.pend(6, 4, 4);
    Rc::new(q)
}

/// Le temple de bois du quartier.
fn temple() -> Rc<Maquette> {
    let mut q = Maquette::new(15, 15, 17);
    q.toit = KAWARA;
    let mur = w::planks(w::HINOKI);
    q.plein([0, 1, 0], [14, 14, 16], AIR);
    q.plein([1, 0, 1], [13, 0, 15], b(GRANITE_GRIS_TAILLE));
    q.plein([1, 1, 2], [13, 1, 15], w::slab(w::HINOKI));
    q.murs([2, 1, 4], [12, 5, 14], mur);
    q.plein([3, 1, 5], [11, 1, 13], mur);
    q.plein([3, 2, 5], [11, 5, 13], AIR);
    for x in [1, 5, 9, 13] {
        q.plein([x, 2, 2], [x, 5, 2], w::log(w::SUGI));
    }
    q.toit_x(0, 14, 1, 16, 6, mur);
    q.plein([6, 2, 4], [8, 3, 4], AIR);
    q.mets(6, 1, 1, w::slab(w::HINOKI));
    q.mets(7, 1, 1, w::slab(w::HINOKI));
    q.mets(8, 1, 1, w::slab(w::HINOKI));
    for x in [4, 10] {
        q.plein([x, 2, 4], [x, 4, 4], SHOJI);
    }
    q.plein([5, 2, 12], [9, 2, 12], w::planks(w::SAKURA));
    q.mets(7, 3, 12, GOLD_BLOCK);
    for x in [5, 9] {
        q.mets(x, 3, 12, LANTERN);
    }
    q.plein([3, 6, 9], [11, 6, 9], w::planks(w::SUGI));
    q.pend(7, 5, 9);
    q.lit(4, 2, 7, MX);
    Rc::new(q)
}

/// Le terrain de baseball : le losange de terre, les quatre bases, la butte du lanceur, les gradins.
pub(crate) fn losange() -> Rc<Maquette> {
    let n = 27;
    let mut q = Maquette::new(n, 6, n);
    q.plein([0, 1, 0], [n - 1, 5, n - 1], AIR);
    let terre = crate::tsuika::MICHI;
    for z in 0..n {
        for x in 0..n {
            // Le marbre en (4, 4) ; les bases en (18, 4), (18, 18), (4, 18).
            let dans = (3..=19).contains(&x) && (3..=19).contains(&z) && !((6..=16).contains(&x) && (6..=16).contains(&z));
            let butte = (x - 11i32).abs() <= 1 && (z - 11i32).abs() <= 1;
            q.mets(x, 0, z, if dans || butte { terre } else if x == 4 || z == 4 { b(PLATRE) } else { GRASS });
        }
    }
    for (x, z) in BASES {
        q.met(x, 1, z, BASE_BASEBALL, 0);
    }
    q.mets(11, 1, 11, w::slab(CHENE));
    // Le grillage derriere le marbre, les gradins, le tableau.
    for k in 0..=9 {
        q.plein([k, 1, 0], [k, 3, 0], GRILLE_FONTE);
        q.plein([0, 1, k], [0, 3, k], GRILLE_FONTE);
    }
    for k in 12..=22 {
        for (h, x) in [(1, 1), (2, 0)] {
            q.met(k, h, x, w::stairs(CHENE), MZ);
            q.met(x, h, k, w::stairs(CHENE), MX);
        }
        q.mets(k, 1, 0, w::planks(CHENE));
        q.mets(0, 1, k, w::planks(CHENE));
    }
    q.plein([n - 2, 1, n - 8], [n - 2, 2, n - 8], w::fence(CHENE));
    q.plein([n - 2, 1, n - 4], [n - 2, 2, n - 4], w::fence(CHENE));
    q.plein([n - 2, 3, n - 9], [n - 2, 5, n - 3], b(ARDOISE_BLEUE));
    Rc::new(q)
}

/// Le marbre, puis les trois bases du losange, dans l'ordre ou l'on court.
pub const BASES: [(i32, i32); 4] = [(4, 4), (18, 4), (18, 18), (4, 18)];

/// Le quartier chinois : la porte aux trois toits verts et rouges, les balcons laques, les lanternes, l'herboriste, la
/// blanchisserie, la maison de l'association.
pub(crate) fn chinatown(c: &mut Chantier) {
    let g = c.graine;
    let p = place([b(GRANITE_GRIS_TAILLE), b(BRIQUE_ROUGE)], g, |q| {
        paifang(q, 3);
        for (x, z) in [(3, 13), (13, 13)] {
            q.mets(x, 0, z, GRASS);
            arbre(q, x, z, w::YANAGI, 5);
        }
        cloche(q, 8, 11, w::SAKURA);
        bancs(q);
        // Les deux lions de pierre.
        for x in [1, 15] {
            q.mets(x, 1, 1, b(CALCAIRE));
            q.mets(x, 2, 1, forme(CALCAIRE, WALL));
        }
    });
    let s = Style { mur: b(BRIQUE_ROUGE), coin: w::log(w::SAKURA), sol: w::planks(w::SUGI), toit: TERRE_CUITE, bois: w::SAKURA, vitre: GLASS, cheminee: b(BRIQUE_BRUNE) };
    let maison = |k: usize| {
        let pat = Patron { l: 9, p: 11, etages: 2 + (k % 2) as i32, avant: Avant::Balcon, toit: Toit::Long, ..patron(Style { mur: if k % 3 == 2 { clin(14) } else { b(BRIQUE_ROUGE) }, ..s }, g >> k) };
        pat
    };
    // Les balcons : du bois laque rouge au lieu de la fonte, et une lanterne a chaque poteau.
    let laque = |r: Rc<Maquette>| {
        let mut q = Rc::try_unwrap(r).ok().unwrap();
        for case in q.cases.iter_mut().flatten() {
            match case.0 {
                FONTE_OUVRAGEE => case.0 = w::log(w::SAKURA),
                GRILLE_FONTE => case.0 = w::fence(w::SAKURA),
                _ => {}
            }
        }
        for x in [2, 8] {
            q.met(x, 3, 0, LANTERN, 1);
        }
        Rc::new(q)
    };
    let mut lots: Vec<Rc<Maquette>> = [
        (POSTE_DOCTEUR, "HERB SHOP"),
        (POSTE_CUISINIER, "NOODLES - TEA"),
        (POSTE_TISSERAND, "LAUNDRY"),
        (POSTE_MARCHAND, "SING FAT CO."),
        (CASIER_HOMARDS, "FISH & POULTRY"),
        (POSTE_FORGERON, "IRON WORKS"),
        (SIGNAL, "RAILROAD MEN"),
    ].iter().enumerate().map(|(k, (m, n))| laque(maison(k).metier(*m).nomme(n).batir())).collect();
    lots.extend((0..5).map(|k| laque(maison(k).batir())));
    let croix = [
        vec![laque(Patron { l: 13, p: 12, etages: 3, ..maison(0) }.nomme("SIX COMPANIES").batir()), champs(g)],
        vec![laque(maison(3).batir()), Rc::new(ecole())],
        vec![verger(w::MIKAN, 13, 13), laque(maison(6).batir())],
        vec![laque(maison(5).batir()), champs(3)],
    ];
    deux_rues(c, p, lots, croix);
}

/// La porte du quartier, a cheval sur la place : quatre piliers laques, trois toits releves, l'inscription.
fn paifang(q: &mut Maquette, z: i32) {
    let (laque, vert) = (w::log(w::SAKURA), TERRE_CUITE);
    for x in [2, 6, 10, 14] {
        let h = if x == 6 || x == 10 { 8 } else { 6 };
        q.mets(x, 1, z, b(CALCAIRE_TAILLE));
        q.plein([x, 2, z], [x, h, z], laque);
    }
    for (a, d, y) in [(1, 7, 6), (9, 15, 6), (4, 12, 9)] {
        q.plein([a + 1, y - 1, z], [d - 1, y - 1, z], FRISE_DECO);
        q.plein([a, y, z], [d, y, z], b(vert));
        q.plein([a, y, z - 1], [d, y, z - 1], forme(vert, SLAB));
        q.plein([a, y, z + 1], [d, y, z + 1], forme(vert, SLAB));
        q.plein([a + 1, y + 1, z], [d - 1, y + 1, z], forme(vert, SLAB));
        for x in [a, d] {
            q.mets(x, y + 1, z, forme(vert, SLAB));
        }
    }
    for x in [4, 8, 12] {
        q.met(x, 4 + 3 * (x == 8) as i32, z, LANTERN, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;

    /// H6, H7 : chaque bourg tient sur sa contree, ses batiments ne se touchent pas, il a de quoi loger ses metiers, une
    /// place et une cloche, et deux bourgs ne se batissent pas des memes blocs.
    #[test]
    fn chaque_bourg_est_complet_et_a_son_air() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let mut airs: Vec<(&str, Vec<B>)> = Vec::new();
        for s in SORTES.iter().filter(|s| !s.nation() && !s.plat()) {
            let mut mieux: Option<Village> = None;
            let mut essais = 0;
            for k in 0..60_000i32 {
                let (x, z) = (-((hash(k, 1, 0, 11) % 12_000) as i32), (hash(k, 2, 0, 11) % 4_000) as i32 - 2_000);
                if essais >= 24 {
                    break;
                }
                if fondation(seed, x, z).is_none_or(|f| f.nom != s.nom) {
                    continue;
                }
                essais += 1;
                let v = batir(seed, s, x, z);
                for (i, a) in v.batis.iter().enumerate() {
                    for c in &v.batis[..i] {
                        assert!(!(0..3).step_by(2).all(|k| a.pose.lo[k] <= c.pose.hi[k] && a.pose.hi[k] >= c.pose.lo[k]), "{} : deux batiments se touchent", s.nom);
                    }
                }
                if mieux.as_ref().is_none_or(|m| m.batis.len() < v.batis.len()) {
                    mieux = Some(v);
                }
            }
            let v = mieux.unwrap_or_else(|| panic!("{} ne se fonde nulle part", s.nom));
            let (lits, metiers) = v.compte();
            assert!(v.batis.len() >= 14 && metiers.len() >= 5 && lits > metiers.len(), "{} : {} batiments, {lits} lits, {} metiers", s.nom, v.batis.len(), metiers.len());
            let mut n: std::collections::HashMap<B, usize> = Default::default();
            for (x, _) in v.batis.iter().flat_map(|b| b.maquette.cases.iter().flatten()) {
                *n.entry(*x).or_default() += 1;
            }
            assert!(n.contains_key(&CLOCHE), "{} n'a pas de cloche", s.nom);
            let mut t: Vec<(usize, B)> = n.into_iter().filter(|x| !matches!(x.0, AIR | DIRT | GRASS) && solid(x.0, 0)).map(|(b, k)| (k, b)).collect();
            t.sort_unstable_by(|a, b| b.cmp(a));
            airs.push((s.nom, t.iter().take(6).map(|x| x.1).collect()));
        }
        for (i, a) in airs.iter().enumerate() {
            for c in &airs[..i] {
                assert!(a.1.iter().filter(|x| c.1.contains(x)).count() <= 4, "{} ressemble a {} : {:?}", a.0, c.0, a.1);
            }
        }
    }
}
