//! Les villages de la Suisse, apres le bourg a arcades (lots G3 a G5 de son plan) : ceux du nord (vignerons, horlogers,
//! Emmental, port du lac), ceux de la montagne et du sud (chalets, alpage, madriers, Engadine, Tessin), et la station de
//! montagne avec son grand hotel. La grande ville est a part (`cite`).
//!
//! Chaque sorte se reconnait de loin a une seule chose : une rangee de facades serrees, une rangee de fenetres, un toit
//! geant, un quai, un pignon fleuri, des murs noirs sur des disques de pierre, des murs blancs graves, des toits de
//! dalles. Tout se pose par `villages::deux_rues` ou `une_rue`, et le terrain epouse chaque batiment.
use super::villages::fontaine;
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::trade::profession_of_site;
use crate::usa::bourgs::{arbre, echelle, eglise, meuble, melange, patron, place, verger, Avant, Patron, Style, Toit};
use crate::usa::meubles::double;
use crate::villages::{deux_rues, forme, Chantier, Maquette, MX, MZ, X, Z};
use crate::woods as w;
use std::rc::Rc;

/// Le coffre d'une maison (voir `coffres`).
pub(crate) const COFFRE: u8 = 26;

pub(crate) fn b(f: usize) -> B {
    ishi::block(f)
}

// ---------------------------------------------------------------- l'atelier

/// Un toit a pente douce, un bloc de haut pour deux de large : le pignon sur la rue. Des pierres le chargent.
pub(crate) fn toit_doux(q: &mut Maquette, [x0, z0, x1, z1]: [i32; 4], y: i32, toit: usize, mur: B, pierres: bool) {
    let mi = (x1 - x0) / 2;
    for k in 0..=mi {
        let (bloc, h) = if k % 2 == 0 { (forme(toit, SLAB), y + k / 2) } else { (b(toit), y + k / 2) };
        for z in z0..=z1 {
            for x in [x0 + k, x1 - k] {
                q.mets(x, h, z, bloc);
                if pierres && k % 4 == 1 && z % 4 == 2 {
                    q.mets(x, h + 1, z, forme(PIERRE_SECHE, SLAB));
                }
            }
        }
        // Le pignon, sous le toit.
        for yy in y..h {
            for z in [z0 + 2, z1 - 2] {
                for x in [x0 + k, x1 - k] {
                    if x > x0 + 1 && x < x1 - 1 {
                        q.mets(x, yy, z, mur);
                    }
                }
            }
        }
    }
}

/// Une fenetre de deux blocs dans un mur de facade (z), ses volets et ses geraniums.
fn fenetre(q: &mut Maquette, x: i32, y: i32, z: i32, volets: bool, fleurs: bool) {
    q.plein([x, y, z], [x, y + 1, z], GLASS);
    if volets {
        for dx in [-1, 1] {
            meuble(q, x + dx, y, z - 1, VOLET, MZ);
            meuble(q, x + dx, y + 1, z - 1, VOLET, MZ);
        }
    }
    if fleurs {
        meuble(q, x, y, z - 1, GERANIUMS, MZ);
    }
}

/// L'interieur d'une maison de murs [x0, z0, x1, z1] et de `e` etages de quatre blocs : la boutique ou la piece
/// chaude en bas, les lits en haut, une echelle au fond, un plafond partout.
pub(crate) fn dedans(q: &mut Maquette, [x0, z0, x1, z1]: [i32; 4], e: i32, poste: Option<B>, bois: w::Essence, g: u32) {
    let xm = (x0 + x1) / 2;
    let planche = w::planks(bois);
    for k in 1..=e {
        q.plein([x0 + 1, 4 * k, z0 + 1], [x1 - 1, 4 * k, z1 - 1], planche);
    }
    let lits = |q: &mut Maquette, y: i32, z: i32| {
        q.lit(x0 + 2, y, z, MX);
    };
    match poste {
        Some(p) => {
            for x in x0 + 1..xm {
                q.mets(x, 1, z0 + 3, w::planks(w::NOYER));
            }
            meuble(q, xm, 1, z0 + 3, p, MZ);
            q.mets(x0 + 1, 2, z0 + 3, LAMPE_PETROLE);
            meuble(q, x1 - 1, 1, z0 + 1, VAISSELIER, MX);
            q.mets(x1 - 1, 1, z0 + 3, TARU);
            q.metier = profession_of_site(p);
            debug_assert!(!double(p));
        }
        None => {
            meuble(q, x1 - 1, 1, z0 + 2, POELE, MX);
            q.mets(x1 - 1, 2, z0 + 2, CATELLES);
            for z in [z0 + 1, z0 + 2] {
                meuble(q, x0 + 1, 1, z, BANC_COIN, X);
            }
            if x1 - x0 >= 8 {
                meuble(q, x0 + 3, 1, z0 + 2, TABLE_FERME, MZ);
                q.mets(x0 + 3, 2, z0 + 2, LAMPE_PETROLE);
            }
            if z1 - z0 >= 8 {
                meuble(q, x1 - 1, 1, z0 + 4, VAISSELIER, MX);
            }
        }
    }
    q.met(x0 + 1, 1, z1 - 3, CHEST, COFFRE);
    if e == 1 {
        lits(q, 1, z1 - 1);
    }
    for k in 1..e {
        echelle(q, x1 - 1, z1 - 1, 4 * k - 3, 4 * k + 1);
        let y = 4 * k + 1;
        lits(q, y, z1 - 1);
        if z1 - z0 >= 7 {
            lits(q, y, z1 - 3);
        }
        match (g >> k) % 4 {
            0 => meuble(q, x0 + 1, y, z0 + 1, BERCEAU, X),
            1 => meuble(q, x0 + 1, y, z0 + 1, HORLOGE_HAUTE, X),
            2 => q.mets(x0 + 1, y, z0 + 1, BOOKSHELF),
            _ => meuble(q, x0 + 1, y, z0 + 1, METIER_BRODER, X),
        }
        q.mets(x1 - 1, y, z0 + 1, LAMPE_PETROLE);
    }
    for k in 0..e {
        q.pend(xm, 4 * k + 3, (z0 + z1) / 2);
    }
}

/// Un chalet : un socle de pierre, des etages de bois, un grand toit doux qui deborde, le balcon fleuri.
#[derive(Clone, Copy)]
pub(crate) struct Chalet {
    pub l: i32,
    pub p: i32,
    pub etages: i32,
    pub socle: B,
    pub mur: B,
    pub bois: w::Essence,
    pub toit: usize,
    pub pierres: bool,
    pub fleurs: bool,
    pub poste: Option<B>,
    pub nom: Option<&'static str>,
    pub g: u32,
}

impl Chalet {
    pub(crate) fn batir(&self) -> Rc<Maquette> {
        let Chalet { l, p, etages: e, g, .. } = *self;
        let (x0, x1, z0, z1) = (2, l + 1, 2, p + 1);
        let xm = (x0 + x1) / 2;
        let haut = 4 * e;
        let mut q = Maquette::new(l + 4, haut + (l + 4) / 4 + 4, p + 4);
        q.toit = self.toit;
        q.bois = self.bois;
        let h1 = q.dim[1] - 1;
        q.plein([0, 1, 0], [l + 3, h1, p + 3], AIR);
        q.plein([x0, 0, z0], [x1, 0, z1], w::planks(self.bois));
        q.plein([xm - 1, 0, 0], [xm + 1, 0, 1], self.socle);
        q.murs([x0, 1, z0], [x1, haut, z1], self.mur);
        q.murs([x0, 1, z0], [x1, if e > 1 { 4 } else { 1 }, z1], self.socle);
        // Les tetes de poutres qui se croisent aux coins.
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
            q.plein([x, if e > 1 { 5 } else { 2 }, z], [x, haut, z], w::log(self.bois));
        }
        toit_doux(&mut q, [0, 0, l + 3, p + 3], haut + 1, self.toit, self.mur, self.pierres);
        q.porte(xm, 1, z0, self.bois, Z);
        for k in 0..e {
            let y = 4 * k + 2;
            for dx in (3..=(l - 1) / 2 - 1).step_by(3) {
                for x in [xm - dx, xm + dx] {
                    fenetre(&mut q, x, y, z0, true, self.fleurs && k == 0);
                }
            }
            if k > 0 {
                q.porte(xm, 4 * k + 1, z0, self.bois, Z);
            }
            for z in [z0 + 3, z1 - 2] {
                for x in [x0, x1] {
                    q.plein([x, y, z], [x, y + 1, z], GLASS);
                }
            }
        }
        // Le balcon de bois decoupe, ses geraniums.
        for k in 1..e {
            let y = 4 * k;
            q.plein([x0, y, 0], [x1, y, 1], w::slab(self.bois));
            // La rambarde : une piece decoupee, une jardiniere, tour a tour.
            for x in x0..=x1 {
                q.mets(x, y + 1, 0, w::fence(self.bois));
                if self.fleurs && (x - x0) % 2 == 1 {
                    meuble(&mut q, x, y + 1, 0, GERANIUMS, MZ);
                }
            }
            for x in [x0, x1] {
                q.mets(x, y + 1, 1, w::fence(self.bois));
                if k == 1 {
                    q.plein([x, 1, 0], [x, 3, 0], w::log(self.bois));
                }
            }
        }
        // La cheminee.
        q.plein([x1 - 1, haut, z0 + 2], [x1 - 1, h1, z0 + 2], b(PIERRE_SECHE));
        if let Some(t) = self.nom {
            q.enseigne(xm, 3, 1, t);
        }
        dedans(&mut q, [x0, z0, x1, z1], e, self.poste, self.bois, g);
        Rc::new(q)
    }
}

/// Des maisons cote a cote, mur contre mur : la rue serree des vignerons. Leurs debords de toit se recouvrent.
fn accoler(v: Vec<Rc<Maquette>>, bord: i32) -> Rc<Maquette> {
    let l = v.iter().map(|q| q.dim[0] - 2 * bord).sum::<i32>() + 2 * bord;
    let (h, p) = (v.iter().map(|q| q.dim[1]).max().unwrap(), v.iter().map(|q| q.dim[2]).max().unwrap());
    let mut o = Maquette::new(l, h, p);
    let mut dx = 0;
    for m in &v {
        for y in 0..m.dim[1] {
            for z in 0..m.dim[2] {
                for x in 0..m.dim[0] {
                    if let Some((bl, me)) = m.case([x, y, z]) {
                        // Un mur l'emporte sur l'air du voisin.
                        if bl != AIR || o.case([x + dx, y, z]).is_none() {
                            o.met(x + dx, y, z, bl, me);
                        }
                    }
                }
            }
        }
        o.textes.extend(m.textes.iter().map(|(p, t)| ([p[0] + dx, p[1], p[2]], *t)));
        o.metier = o.metier.or(m.metier);
        o.toit = m.toit;
        dx += m.dim[0] - 2 * bord;
    }
    Rc::new(o)
}

/// Une seule rue et sa place : les hameaux. Les lots se rangent des deux cotes, a tour de role.
fn une_rue(c: &mut Chantier, place: Rc<Maquette>, lots: Vec<Rc<Maquette>>) {
    deux_rues(c, place, lots, Default::default());
}

/// Un bassin de tronc et sa source : l'eau de la place.
fn bassin(q: &mut Maquette, x: i32, z: i32) {
    for dx in -1..=1 {
        meuble(q, x + dx, 1, z, BASSIN_TRONC, MZ);
    }
    q.plein([x, 1, z + 1], [x, 2, z + 1], w::log(w::MELEZE));
}

fn plat(l: i32, h: i32, p: i32, sol: B) -> Maquette {
    let mut q = Maquette::new(l, h, p);
    q.plein([0, 1, 0], [l - 1, h - 1, p - 1], AIR);
    q.plein([0, 0, 0], [l - 1, 0, p - 1], sol);
    q
}

/// Un champ d'ici, en bandes : seigle, orge, pommes de terre, choux, poireaux.
pub(crate) fn champs(g: u32) -> Rc<Maquette> {
    let mut q = plat(13, 4, 13, GRASS);
    let bandes = [[SEIGLE, POMMES_DE_TERRE, SEIGLE], [ORGE, CHOUX, POIREAUX], [EPEAUTRE, EPEAUTRE, POMMES_DE_TERRE], [BETTERAVES, ORGE, OIGNONS]][(g % 4) as usize];
    for z in 0..13 {
        for x in 0..13 {
            if x == 0 || z == 0 || x == 12 || z == 12 {
                q.mets(x, 1, z, w::fence(w::EPICEA));
            } else if z == 6 {
                q.mets(x, 0, z, WATER);
            } else {
                q.mets(x, 0, z, FARMLAND);
                q.met(x, 1, z, bandes[((x - 1) / 4).min(2) as usize], 7);
            }
        }
    }
    q.met(6, 1, 0, w::gate(w::EPICEA), Z << DOOR_FACING);
    q.mets(6, 0, 6, b(PIERRE_SECHE));
    Rc::new(q)
}

// ---------------------------------------------------------------- les vignerons (G3)

/// Trois murs de pierre seche en terrasses, une ligne de vigne sur chacune.
fn vignoble(g: u32) -> Rc<Maquette> {
    let (l, p) = (19, 16);
    let mut q = plat(l, 7, p, GRASS);
    for t in 0..4 {
        let z = 2 + t * 3 + t / 2;
        if t > 0 {
            q.plein([0, 1, z], [l - 1, t, p - 1], DIRT);
            q.plein([0, 1, z], [l - 1, t, z], b(PIERRE_SECHE));
        }
        for x in 1..l - 1 {
            if x == 9 {
                // L'escalier entre les murs.
                if t > 0 {
                    q.met(x, t, z, forme(PIERRE_SECHE, STAIRS), Z);
                }
                continue;
            }
            q.mets(x, t, z + 1, FARMLAND);
            q.met(x, t + 1, z + 1, VIGNE, if (x as u32 + g) % 3 == 0 { 5 } else { 7 });
        }
        q.mets(9, t, z + 1, GRAVEL);
    }
    Rc::new(q)
}

pub(crate) fn vignerons(c: &mut Chantier) {
    let g = c.graine;
    let style = |k: u32| Style { mur: [b(CALCAIRE_JAUNE), b(CREPI_BLANC), b(MOLASSE)][(k % 3) as usize], coin: b(CALCAIRE_JAUNE_TAILLE), sol: w::planks(w::CHATAIGNIER), toit: TUILE_PLATE, bois: w::CHATAIGNIER, vitre: GLASS, cheminee: b(CALCAIRE_JAUNE_TAILLE) };
    let maison = |k: u32| Patron { l: 7, p: 10, etages: 2 + (k % 3 == 1) as i32, toit: Toit::Long, avant: Avant::Rien, ..patron(style(g / 3 + k), g >> k) };
    let rang = |k: u32, postes: [Option<(B, &'static str)>; 3]| accoler((0..3).map(|i| {
        let m = maison(k + i);
        match postes[i as usize] {
            Some((p, n)) => m.metier(p).nomme(n).batir(),
            None => m.batir(),
        }
    }).collect(), 1);
    let p = place([b(CALCAIRE_JAUNE_TAILLE), COBBLE], g, |q| {
        fontaine(q, 8, 8, g);
        arbre(q, 3, 13, w::TILLEUL, 6);
    });
    let lots = vec![
        rang(0, [Some((PRESSOIR_VIN, "PRESSOIR")), None, Some((FOUR_PAIN, "BOULANGERIE"))]),
        rang(3, [None, Some((PRESSOIR_VIN, "CAVEAU")), None]),
        rang(6, [None, None, Some((METIER_BRODER, "BRODERIES"))]),
        rang(9, [Some((CHAUDRON_CUIVRE, "FROMAGERIE")), None, None]),
        vignoble(g), vignoble(g >> 3), vignoble(g >> 5), vignoble(g >> 7),
    ];
    let croix = [
        vec![eglise(style(1), 14, VITRAIL_BLEU), vignoble(g >> 9)],
        vec![vignoble(g >> 2), vignoble(g >> 4)],
        vec![rang(12, [None, Some((CHEVALET, "TONNELIER")), None]), vignoble(g >> 6)],
        vec![vignoble(g >> 8), verger(w::CERISIER, 16, 14)],
    ];
    deux_rues(c, p, lots, croix);
}

// ---------------------------------------------------------------- les horlogers (G3)

/// La ferme d'horlogers : longue et basse, une fenetre a chaque pas sur toute la facade, l'etabli derriere.
fn atelier(g: u32, poste: Option<B>, nom: Option<&'static str>) -> Rc<Maquette> {
    let (l, p, e) = (19, 11, 2);
    let (x0, x1, z0, z1) = (1, l, 2, p + 1);
    let mut q = Maquette::new(l + 2, 16, p + 4);
    q.toit = TAVILLONS;
    q.plein([0, 1, 0], [l + 1, 15, p + 3], AIR);
    q.plein([x0, 0, z0], [x1, 0, z1], w::planks(w::SAPIN_BLANC));
    q.murs([x0, 1, z0], [x1, 4 * e, z1], b(CREPI_BLANC));
    for x in [x0, x1] {
        for z in [z0, z1] {
            q.plein([x, 1, z], [x, 4 * e, z], b(CALCAIRE_JAUNE_TAILLE));
        }
    }
    // La rangee de fenetres : une sur deux colonnes, a chaque etage, un bandeau dessous.
    for k in 0..e {
        q.plein([x0, 4 * k + 1, z0], [x1, 4 * k + 1, z0], b(CALCAIRE_JAUNE_TAILLE));
        for x in (x0 + 1..x1).step_by(2) {
            q.plein([x, 4 * k + 2, z0], [x, 4 * k + 3, z0], GLASS);
            q.plein([x, 4 * k + 2, z1], [x, 4 * k + 3, z1], GLASS);
        }
    }
    let xm = (x0 + x1) / 2;
    q.plein([xm - 1, 1, z0], [xm + 1, 3, z0], b(CALCAIRE_JAUNE_TAILLE));
    q.porte(xm, 1, z0, w::SAPIN_BLANC, Z);
    dedans(&mut q, [x0, z0, x1, z1], e, poste, w::SAPIN_BLANC, g);
    // Le long etabli sous les fenetres, a l'etage : la lumiere du jour pour l'horloger.
    for x in (x0 + 3..x1 - 2).step_by(2) {
        meuble(&mut q, x, 5, z0 + 1, if x % 4 == 0 { ETABLI_HORLOGER } else { TABLE_FERME }, MZ);
        meuble(&mut q, x, 5, z0 + 2, TABOURET, Z);
    }
    // Un long toit bas, a peine pentu, qui descend jusqu'aux fenetres.
    let y = 4 * e + 1;
    for z in z0 - 2..=z1 + 2 {
        let k = (z - (z0 - 2)).min(z1 + 2 - z);
        let (bl, h) = if k % 2 == 0 { (forme(TAVILLONS, SLAB), y + k / 2) } else { (b(TAVILLONS), y + k / 2) };
        q.plein([0, h, z], [l + 1, h, z], bl);
        for yy in y..h {
            for x in [x0, x1] {
                q.mets(x, yy, z, b(TAVILLONS));
            }
        }
    }
    q.plein([x1 - 2, y, z0 + 3], [x1 - 2, y + 5, z0 + 3], b(CALCAIRE_JAUNE_TAILLE));
    if let Some(t) = nom {
        q.enseigne(xm, 3, 1, t);
    }
    Rc::new(q)
}

pub(crate) fn horlogers(c: &mut Chantier) {
    let g = c.graine;
    let s = Style { mur: b(CREPI_BLANC), coin: b(CALCAIRE_JAUNE_TAILLE), sol: w::planks(w::SAPIN_BLANC), toit: TAVILLONS, bois: w::SAPIN_BLANC, vitre: GLASS, cheminee: b(CALCAIRE_JAUNE_TAILLE) };
    let p = place([COBBLE, GRAVEL], g, |q| {
        fontaine(q, 5, 8, g);
        // L'horloge de la place, sur son pied, et le tableau des heures.
        q.plein([11, 1, 8], [11, 4, 8], b(CALCAIRE_JAUNE_TAILLE));
        q.met(11, 5, 8, HORLOGE_GARE, MZ);
        meuble(q, 11, 2, 7, TABLEAU_HEURES, MZ);
    });
    let lots = vec![
        atelier(g, Some(ETABLI_HORLOGER), Some("HORLOGERIE")), atelier(g >> 1, Some(ETABLI_HORLOGER), Some("COMPTOIR")),
        atelier(g >> 2, Some(POSTE_GUICHET), Some("POSTE")), atelier(g >> 3, None, None),
        atelier(g >> 4, Some(CHAUDRON_CUIVRE), Some("FROMAGERIE")), atelier(g >> 5, Some(CHEVALET), Some("SCIERIE")),
        atelier(g >> 6, None, None), atelier(g >> 7, Some(FOUR_PAIN), Some("BOULANGERIE")),
    ];
    let croix = [vec![eglise(s, 12, GLASS)], vec![pature(g, crate::suisse::betes::VACHE_BRUNE)], vec![atelier(g >> 8, None, None)], vec![pature(g >> 2, crate::suisse::betes::VACHE_BRUNE)]];
    deux_rues(c, p, lots, croix);
}

/// Un pre clos et ses betes.
fn pature(g: u32, e: crate::mobs::Espece) -> Rc<Maquette> {
    let (l, p) = (17, 15);
    let mut q = plat(l, 5, p, GRASS);
    for z in 0..p {
        for x in 0..l {
            if x == 0 || z == 0 || x == l - 1 || z == p - 1 {
                q.mets(x, 1, z, w::fence(w::EPICEA));
            } else if crate::util::hash(x, 0x77, z, g) % 4 == 0 {
                q.mets(x, 1, z, TALLGRASS);
            }
        }
    }
    q.met(l / 2, 1, 0, w::gate(w::EPICEA), Z << DOOR_FACING);
    bassin(&mut q, 4, 11);
    for k in 0..4 {
        q.betes.push(([4 + 3 * k, 1, 5 + (k % 2) * 3], e));
    }
    Rc::new(q)
}

// ---------------------------------------------------------------- l'Emmental (G3)

/// La ferme geante : l'habitation, l'etable et la grange sous un seul toit qui descend presque a terre.
fn ferme_geante(g: u32) -> Rc<Maquette> {
    let (l, p) = (27, 21);
    let mut q = Maquette::new(l, 22, p);
    q.toit = TAVILLONS;
    q.plein([0, 1, 0], [l - 1, 21, p - 1], AIR);
    let mur = w::planks(w::EPICEA);
    let (x0, x1, z0, z1) = (3, l - 4, 3, p - 4);
    q.plein([x0, 0, z0], [x1, 0, z1], mur);
    // Le grand toit d'abord, du rang trois jusqu'au faite ; puis on creuse dessous.
    q.toit_x(0, l - 1, 0, p - 1, 3, w::planks(w::MELEZE));
    q.murs([x0, 1, z0], [x1, 5, z1], mur);
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1), (13, z0)] {
        q.plein([x, 1, z], [x, 5, z], w::log(w::EPICEA));
    }
    q.plein([x0 + 1, 1, z0 + 1], [x1 - 1, 4, z1 - 1], AIR);
    // Le fenil sur toute la longueur.
    q.plein([x0 + 1, 5, z0 + 1], [x1 - 1, 5, z1 - 1], mur);
    // La facade de l'habitation : l'arc de bois sous le toit, les fenetres serrees, les geraniums.
    q.plein([x0, 1, z0], [12, 1, z0], b(MOLASSE_TAILLEE));
    for x in [5, 6, 8, 9, 11] {
        q.plein([x, 2, z0], [x, 3, z0], GLASS);
        meuble(&mut q, x, 2, z0 - 1, GERANIUMS, MZ);
    }
    q.porte(7, 1, z0, w::EPICEA, Z);
    q.porte(16, 1, z0, w::EPICEA, Z);
    q.porte(19, 1, z0, w::EPICEA, Z);
    // Les piliers du debord.
    for x in (1..l).step_by(5) {
        q.plein([x, 1, 1], [x, 3, 1], w::log(w::EPICEA));
    }
    // La cloison entre les gens et les betes.
    q.plein([13, 1, z0 + 1], [13, 4, z1 - 1], mur);
    q.porte(13, 1, 8, w::EPICEA, X);
    dedans_simple(&mut q, [x0, z0, 13, z1], g);
    for z in (z0 + 3..z1 - 1).step_by(3) {
        q.plein([20, 1, z], [x1 - 1, 1, z], w::fence(w::EPICEA));
        q.met(x1 - 1, 1, z + 1, RATELIER, MX);
    }
    for (k, z) in [6, 9, 12].into_iter().enumerate() {
        q.betes.push(([17 + k as i32 % 2, 1, z], crate::suisse::betes::VACHE_TACHETEE));
    }
    meuble(&mut q, 15, 1, z1 - 1, BANC_TRAITE, MZ);
    meuble(&mut q, 16, 1, z1 - 1, BOILLE, MZ);
    meuble(&mut q, 17, 1, z1 - 1, BOILLE, MZ);
    q.metier = profession_of_site(BANC_TRAITE);
    // Le foin sous le toit, et l'echelle qui y monte.
    q.plein([5, 6, 7], [11, 7, 12], BOTTE_FOIN);
    q.plein([16, 6, 7], [21, 8, 12], BOTTE_FOIN);
    echelle(&mut q, x1 - 1, z1 - 1, 1, 6);
    for (x, z) in [(8, 9), (18, 9)] {
        q.pend(x, 4, z);
    }
    q.plein([10, 5, 13], [10, 19, 13], b(MOLASSE_TAILLEE));
    Rc::new(q)
}

/// La piece d'une ferme, de plain-pied.
fn dedans_simple(q: &mut Maquette, [x0, z0, x1, z1]: [i32; 4], g: u32) {
    meuble(q, x1 - 1, 1, z0 + 2, POELE, MX);
    for z in [z0 + 1, z0 + 2] {
        meuble(q, x0 + 1, 1, z, BANC_COIN, X);
    }
    meuble(q, x0 + 3, 1, z0 + 2, TABLE_FERME, MZ);
    q.mets(x0 + 3, 2, z0 + 2, LAMPE_PETROLE);
    q.lit(x0 + 2, 1, z1 - 1, MX);
    q.lit(x0 + 2, 1, z1 - 3, MX);
    q.lit(x0 + 6, 1, z1 - 1, MX);
    q.met(x0 + 1, 1, z1 - 5, CHEST, COFFRE);
    meuble(q, x1 - 1, 1, z1 - 2, if g % 2 == 0 { VAISSELIER } else { HORLOGE_HAUTE }, MX);
}

pub(crate) fn emmental(c: &mut Chantier) {
    let g = c.graine;
    let maison = |k: u32, poste, nom| Chalet { l: 9, p: 9, etages: 2, socle: b(MOLASSE), mur: w::planks(w::EPICEA), bois: w::EPICEA, toit: TAVILLONS, pierres: false, fleurs: true, poste, nom, g: g >> k }.batir();
    let p = place([GRASS, GRASS], g, |q| {
        arbre(q, 8, 8, w::TILLEUL, 8);
        bassin(q, 4, 12);
        for (x, z) in [(6, 8), (10, 8)] {
            meuble(q, x, 1, z, BANC, if x < 8 { MX } else { X });
        }
    });
    let lots = vec![
        ferme_geante(g), ferme_geante(g >> 2),
        maison(1, Some(CHAUDRON_CUIVRE), Some("KÄSEREI")), ferme_geante(g >> 4),
        champs(g >> 3), maison(5, Some(FOUR_PAIN), Some("BÄCKEREI")), pature(g >> 6, crate::suisse::betes::VACHE_TACHETEE), grenier(w::EPICEA, w::planks(w::EPICEA), TAVILLONS),
    ];
    une_rue(c, p, lots);
}

/// Un grenier sur ses disques de pierre : les souris n'y montent pas (les madriers), ou un grenier de l'Emmental.
pub(crate) fn grenier(bois: w::Essence, mur: B, toit: usize) -> Rc<Maquette> {
    let (l, p) = (9, 9);
    let mut q = Maquette::new(l, 13, p);
    q.plein([0, 1, 0], [l - 1, 12, p - 1], AIR);
    q.plein([1, 0, 1], [7, 0, 7], b(PIERRE_SECHE));
    for x in [1, 4, 7] {
        for z in [1, 4, 7] {
            q.plein([x, 1, z], [x, 1, z], w::log(bois));
            meuble(&mut q, x, 2, z, DISQUE_PIERRE, 0);
        }
    }
    q.plein([1, 3, 1], [7, 3, 7], w::planks(bois));
    q.murs([1, 4, 1], [7, 6, 7], mur);
    q.plein([2, 4, 2], [6, 6, 6], AIR);
    q.porte(4, 4, 1, bois, Z);
    // L'escalier volant : il s'arrete avant la porte, pour les souris.
    q.met(4, 2, 0, forme(PIERRE_SECHE, STAIRS), Z);
    q.mets(4, 1, 0, b(PIERRE_SECHE));
    toit_doux(&mut q, [0, 0, l - 1, p - 1], 7, toit, mur, true);
    q.plein([2, 4, 5], [3, 5, 6], BOTTE_FOIN);
    q.met(6, 4, 6, CHEST, COFFRE);
    q.mets(5, 4, 6, TARU);
    q.mets(6, 4, 3, TARU);
    Rc::new(q)
}

// ---------------------------------------------------------------- le port du lac (G3)

/// Le debarcadere : un tablier sur pilotis, sa rambarde, son abri et ses bittes.
pub(crate) fn debarcadere(long: i32) -> Rc<Maquette> {
    let mut q = Maquette::new(9, 9, long);
    q.leger = true;
    let bois = w::MELEZE;
    for z in 0..long {
        for x in 2..=6 {
            q.mets(x, 1, z, w::planks(bois));
            q.plein([x, 2, z], [x, 4, z], AIR);
        }
        if z % 4 == 2 {
            for x in [2, 6] {
                q.mets(x, 0, z, w::log(bois));
                q.mets(x, 2, z, w::fence(bois));
            }
        }
    }
    // La tete : une plate-forme plus large, l'abri, le tableau des heures.
    q.plein([0, 1, long - 7], [8, 1, long - 1], w::planks(bois));
    for (x, z) in [(0, long - 2), (8, long - 2), (0, long - 6), (8, long - 6)] {
        meuble(&mut q, x, 2, z, BITTE, MZ);
    }
    for (x, z) in [(2, long - 6), (6, long - 6), (2, long - 3), (6, long - 3)] {
        q.plein([x, 2, z], [x, 4, z], w::fence(bois));
    }
    q.plein([1, 5, long - 7], [7, 5, long - 2], forme(TAVILLONS, SLAB));
    q.pend(4, 4, long - 5);
    meuble(&mut q, 4, 2, long - 3, BANC, MZ);
    meuble(&mut q, 3, 3, long - 6, TABLEAU_HEURES, MZ);
    q.mets(3, 2, long - 6, w::planks(bois));
    q.mets(3, 3, long - 5, w::planks(bois));
    Rc::new(q)
}

/// Le chateau sur l'eau : quatre tours, un pont de bois, la cour, la grande salle.
pub(crate) fn chateau_sur_l_eau(g: u32) -> Rc<Maquette> {
    let (l, h, p) = (25, 26, 31);
    let mut q = Maquette::new(l, h, p);
    let (mur, taille) = (b(MOLASSE), b(CALCAIRE_JAUNE_TAILLE));
    // Le rocher, puis la cour.
    for z in 8..p {
        for x in 0..l {
            let d = (x - 12).abs().max((z - 19).abs());
            if d <= 11 {
                q.mets(x, 0, z, if d == 11 { b(PIERRE_SECHE) } else { mur });
                q.plein([x, 1, z], [x, h - 1, z], AIR);
            }
        }
    }
    // Le pont-levis de bois.
    for z in 0..9 {
        for x in 11..=13 {
            q.mets(x, 1, z, w::planks(w::MELEZE));
            q.plein([x, 2, z], [x, 4, z], AIR);
        }
        for x in [10, 14] {
            q.mets(x, 2, z, w::fence(w::MELEZE));
            q.mets(x, 1, z, w::log(w::MELEZE));
        }
    }
    q.murs([2, 1, 9], [22, 8, 29], mur);
    q.plein([3, 1, 10], [21, 1, 28], COBBLE);
    for i in (2..=22).step_by(2) {
        for z in [9, 29] {
            q.mets(i, 9, z, mur);
        }
        q.mets(2, 9, i + 7, mur);
        q.mets(22, 9, i + 7, mur);
    }
    q.plein([11, 2, 9], [13, 4, 9], AIR);
    q.mets(12, 5, 9, taille);
    // Les tours : trois rondes au toit pointu, un donjon carre.
    for (k, (x, z)) in [(3, 10), (21, 10), (3, 28)].into_iter().enumerate() {
        let haut = 12 + (g >> k & 1) as i32 * 2;
        for y in 1..=haut {
            for (dx, dz) in (-2i32..=2).flat_map(|a| (-2i32..=2).map(move |c| (a, c))) {
                if dx.abs() + dz.abs() < 4 {
                    let bord = dx.abs() == 2 || dz.abs() == 2;
                    q.mets(x + dx, y, z + dz, if bord { if y % 5 == 3 && (dx == 0 || dz == 0) { GLASS } else { mur } } else if y > 1 { AIR } else { COBBLE });
                }
            }
        }
        for k in 0..4 {
            let r = 2 - k / 2;
            for (dx, dz) in (-r..=r).flat_map(|a| (-r..=r).map(move |c| (a, c))) {
                q.mets(x + dx, haut + 1 + k, z + dz, b(TUILE_PLATE));
            }
        }
        q.mets(x, haut + 5, z, forme(CUIVRE_VERT, SLAB));
    }
    q.murs([15, 1, 21], [22, 17, 29], taille);
    q.plein([16, 1, 22], [21, 17, 28], AIR);
    for y in [1, 6, 11, 16] {
        q.plein([16, y, 22], [21, y, 28], w::planks(w::CHENE_BLANC));
    }
    echelle(&mut q, 21, 28, 2, 17);
    for y in [3, 8, 13] {
        q.plein([18, y, 21], [18, y + 1, 21], GLASS);
        q.plein([15, y, 25], [15, y + 1, 25], GLASS);
        q.plein([22, y, 25], [22, y + 1, 25], GLASS);
        q.pend(18, y + 2, 25);
    }
    for i in (15..=22).step_by(2) {
        q.mets(i, 18, 21, taille);
        q.mets(i, 18, 29, taille);
    }
    q.porte(17, 2, 21, w::CHENE_BLANC, Z);
    // La grande salle, au fond de la cour.
    q.plein([4, 1, 23], [14, 1, 28], w::planks(w::CHENE_BLANC));
    q.murs([4, 2, 22], [15, 7, 28], mur);
    q.plein([5, 2, 23], [14, 6, 28], AIR);
    q.plein([4, 7, 22], [14, 7, 28], w::planks(w::CHENE_BLANC));
    q.porte(9, 2, 22, w::CHENE_BLANC, Z);
    for x in [6, 12] {
        q.plein([x, 3, 22], [x, 5, 22], VITRAIL_ALPESTRE);
    }
    q.plein([7, 2, 25], [11, 2, 25], w::planks(w::NOYER));
    for x in [7, 9, 11] {
        meuble(&mut q, x, 2, 24, CHAISE, Z);
        meuble(&mut q, x, 2, 26, CHAISE, MZ);
    }
    q.met(9, 6, 25, LUSTRE, 0);
    q.met(5, 2, 27, CHEST, COFFRE);
    q.lit(18, 7, 27, MX);
    q.lit(18, 12, 27, MX);
    q.met(20, 12, 23, CHEST, COFFRE);
    // Le puits de la cour.
    for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |c| (a, c))) {
        q.mets(9 + dx, 2, 15 + dz, if (dx, dz) == (0, 0) { WATER } else { forme(CALCAIRE_JAUNE_TAILLE, WALL) });
    }
    Rc::new(q)
}

/// Une cabane de pecheur : ses filets qui sechent, ses tonneaux.
fn cabane_de_pecheur(g: u32) -> Rc<Maquette> {
    let mut q = Rc::try_unwrap(Chalet { l: 7, p: 7, etages: 1, socle: b(MOLASSE), mur: w::planks(w::MELEZE), bois: w::MELEZE, toit: TUILE_PLATE, pierres: false, fleurs: false, poste: None, nom: Some("PÊCHERIE"), g }.batir()).ok().unwrap();
    let n = q.dim[2];
    for z in 3..n - 2 {
        q.mets(0, 1, z, if z % 3 == 0 { w::fence(w::MELEZE) } else { COBWEB });
        q.mets(0, 2, z, if z % 3 == 0 { w::fence(w::MELEZE) } else { AIR });
    }
    q.mets(q.dim[0] - 1, 1, 4, TARU);
    q.mets(q.dim[0] - 1, 1, 5, TARU);
    Rc::new(q)
}

pub(crate) fn port_du_lac(c: &mut Chantier) {
    let g = c.graine;
    let s = |k: u32| Style { mur: [b(CREPI_BLANC), b(MOLASSE), b(COLOMBAGE), b(CALCAIRE_JAUNE)][(k % 4) as usize], coin: b(MOLASSE_TAILLEE), sol: w::planks(w::HETRE), toit: TUILE_PLATE, bois: w::HETRE, vitre: GLASS, cheminee: b(MOLASSE_TAILLEE) };
    let maison = |k: u32| Patron { l: 9, p: 9, etages: 2, toit: if k % 2 == 0 { Toit::Pignon } else { Toit::Long }, ..patron(s(k + g), g >> k) };
    let p = place([b(MOLASSE_TAILLEE), COBBLE], g, |q| {
        fontaine(q, 8, 8, g);
        for x in [2, 14] {
            q.met(x, 1, 2, BITTE, 0);
            meuble(q, x, 1, 8, BANC, if x < 8 { X } else { MX });
        }
    });
    let lots = vec![
        cabane_de_pecheur(g), maison(1).metier(RECEPTION).nomme("HÔTEL DU LAC").batir(), maison(2).metier(FOUR_PAIN).nomme("BOULANGERIE").batir(), cabane_de_pecheur(g >> 2),
        maison(3).metier(POSTE_GUICHET).nomme("POSTE").batir(), maison(4).batir(), maison(5).metier(CONCHE).nomme("CHOCOLATS").batir(), maison(6).batir(), cabane_de_pecheur(g >> 4), maison(7).batir(),
    ];
    let croix = [vec![eglise(s(1), 14, VITRAIL_ALPESTRE)], vec![verger(w::POMMIER, 16, 14)], vec![maison(8).batir()], vec![champs(g >> 5)]];
    deux_rues(c, p, lots, croix);
    c.sur_l_eau(&debarcadere(27), 5, &[-1, 10, -12, 20, -22, 30, -32, 40, -42]);
    c.sur_l_eau(&chateau_sur_l_eau(g), 9, &[26, -28, 40, -42, 52, -54, 0]);
}

// ---------------------------------------------------------------- les chalets et l'alpage (G4)

pub(crate) fn chalets(c: &mut Chantier) {
    let g = c.graine;
    let chalet = |k: u32, poste, nom| Chalet { l: 9 + 2 * (k % 3) as i32, p: 10, etages: 2 + (k % 4 == 1) as i32, socle: b(CREPI_BLANC), mur: w::planks([w::EPICEA, w::MELEZE][(k % 2) as usize]), bois: w::EPICEA, toit: TAVILLONS, pierres: true, fleurs: true, poste, nom, g: g >> k }.batir();
    let p = place([GRAVEL, COBBLE], g, |q| {
        bassin(q, 8, 8);
        meuble(q, 3, 1, 8, BANC, X);
        meuble(q, 13, 1, 8, BANC, MX);
        arbre(q, 13, 13, w::TILLEUL, 6);
    });
    let lots = melange(c, vec![
        chalet(0, Some(BANC_TRAITE), Some("VACHER")), chalet(1, Some(CHAUDRON_CUIVRE), Some("LAITERIE")), chalet(2, Some(BUREAU_GUIDES), Some("GUIDES")), chalet(3, Some(ETABLI_GOUGES), Some("SCULPTURE")),
        chalet(4, Some(RECEPTION), Some("AUBERGE")), chalet(5, Some(CHEVALET), Some("SKIS")), chalet(6, None, None), chalet(7, None, None), chalet(8, None, None),
        pature(g >> 3, crate::suisse::betes::VACHE_BRUNE), grenier(w::EPICEA, w::planks(w::EPICEA), TAVILLONS),
    ]);
    let s = Style { mur: b(CREPI_BLANC), coin: b(PIERRE_SECHE), sol: w::planks(w::EPICEA), toit: TAVILLONS, bois: w::EPICEA, vitre: GLASS, cheminee: b(PIERRE_SECHE) };
    let croix = [vec![eglise(s, 20, GLASS)], vec![pature(g >> 5, crate::suisse::betes::VACHE_BRUNE)], vec![chalet(9, Some(METIER_BRODER), Some("BRODERIES"))], vec![chalet(10, None, None)]];
    deux_rues(c, p, lots, croix);
}

/// Une cabane d'alpage : pierre seche en bas, madriers en haut, un toit charge de pierres.
pub(crate) fn cabane_d_alpage(g: u32, poste: Option<B>) -> Rc<Maquette> {
    Chalet { l: 9, p: 8, etages: 1, socle: b(PIERRE_SECHE), mur: w::planks(w::AROLE), bois: w::AROLE, toit: BARDEAUX, pierres: true, fleurs: false, poste, nom: None, g }.batir()
}

/// L'alpage : quatre cabanes, un chaudron ; ses gens n'y sont que quand le troupeau y est (voir `server::suisse_alpage`).
pub(crate) fn alpage(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, GRAVEL], g, |q| {
        bassin(q, 8, 6);
        // La traite dehors : le ratelier, les boilles.
        for x in 5..=11 {
            q.met(x, 1, 11, if x % 2 == 0 { RATELIER } else { w::fence(w::AROLE) }, 0);
        }
        meuble(q, 4, 1, 11, BOILLE, 0);
        q.betes.extend([([6, 1, 13], crate::suisse::betes::VACHE_BRUNE), ([10, 1, 13], crate::suisse::betes::VACHE_TACHETEE), ([8, 1, 3], crate::suisse::betes::CHEVRE_COL_NOIR)]);
    });
    une_rue(c, p, vec![cabane_d_alpage(g, Some(CHAUDRON_CUIVRE)), cabane_d_alpage(g >> 1, Some(BANC_TRAITE)), cabane_d_alpage(g >> 2, None), cabane_d_alpage(g >> 3, None)]);
}

// ---------------------------------------------------------------- les madriers (G4)

pub(crate) fn madriers(c: &mut Chantier) {
    let g = c.graine;
    let noir = b(MADRIER_NOIRCI);
    let maison = |k: u32, poste, nom| Chalet { l: 9, p: 9, etages: 2 + (k % 3 == 0) as i32, socle: b(PIERRE_SECHE), mur: noir, bois: w::MELEZE, toit: TOIT_ARDOISE_NOIRE, pierres: false, fleurs: k % 2 == 0, poste, nom, g: g >> k }.batir();
    let raccard = || grenier(w::MELEZE, noir, TOIT_ARDOISE_NOIRE);
    let p = place([b(PIERRE_SECHE), GRAVEL], g, |q| {
        bassin(q, 8, 8);
        q.plein([3, 1, 3], [3, 4, 3], w::log(w::MELEZE));
        meuble(q, 3, 5, 3, POTEAU_POMME, 0);
    });
    let lots = melange(c, vec![
        maison(0, Some(FOUR_PAIN), Some("PAIN DE SEIGLE")), raccard(), maison(1, Some(BUREAU_GUIDES), Some("GUIDES")), raccard(),
        maison(2, Some(PRESSOIR_VIN), Some("CAVE")), raccard(), maison(3, None, None), maison(4, Some(ETAU_CRISTAUX), Some("CRISTAUX")),
        raccard(), maison(5, None, None), maison(6, Some(CHAUDRON_CUIVRE), Some("LAITERIE")), raccard(),
    ]);
    let s = Style { mur: b(CREPI_BLANC), coin: b(PIERRE_SECHE), sol: w::planks(w::MELEZE), toit: TOIT_ARDOISE_NOIRE, bois: w::MELEZE, vitre: GLASS, cheminee: b(PIERRE_SECHE) };
    let croix = [vec![eglise(s, 16, GLASS)], vec![verger(w::ABRICOTIER, 16, 14)], vec![maison(7, None, None), raccard()], vec![champs(g >> 5)]];
    deux_rues(c, p, lots, croix);
}

// ---------------------------------------------------------------- l'Engadine (G4)

/// La maison engadinoise : des murs epais de deux blocs, blancs et graves, des fenetres en entonnoir, une grande porte
/// voutee ou passait le char, un oriel.
fn engadinoise(g: u32, l: i32, poste: Option<B>, nom: Option<&'static str>) -> Rc<Maquette> {
    let (p, e) = (13, 2);
    let haut = 4 * e;
    let mut q = Maquette::new(l + 2, haut + (l + 2) / 4 + 5, p + 3);
    q.toit = DALLES_GNEISS;
    let h1 = q.dim[1] - 1;
    q.plein([0, 1, 0], [l + 1, h1, p + 2], AIR);
    let (x0, x1, z0, z1) = (1, l, 1, p);
    let xm = (x0 + x1) / 2;
    q.plein([x0, 0, z0], [x1, 0, z1], b(DALLES_GNEISS));
    let (blanc, grave) = (b(CREPI_BLANC), b(SGRAFFITO));
    // Deux epaisseurs de mur ; la frise gravee court aux angles, sous l'etage et sous le toit.
    q.murs([x0, 1, z0], [x1, haut + 1, z1], blanc);
    q.murs([x0 + 1, 1, z0 + 1], [x1 - 1, haut, z1 - 1], blanc);
    for y in [4, haut + 1] {
        q.murs([x0, y, z0], [x1, y, z1], grave);
    }
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        q.plein([x, 1, z], [x, haut, z], grave);
    }
    // L'entonnoir : le trou dehors est plus large que la vitre dedans.
    let entonnoir = |q: &mut Maquette, x: i32, y: i32| {
        q.plein([x - 1, y - 1, z0], [x + 1, y + 1, z0], grave);
        q.plein([x, y, z0], [x, y, z0], AIR);
        q.met(x, y - 1, z0, forme(CREPI_BLANC, STAIRS), Z);
        q.plein([x, y, z0 + 1], [x, y, z0 + 1], GLASS);
    };
    for k in 0..e {
        for dx in (3..xm - 1).step_by(4) {
            for x in [xm - dx - 1, xm + dx + 1] {
                if x > x0 + 1 && x < x1 - 1 {
                    entonnoir(&mut q, x, 4 * k + 2 + (k > 0) as i32);
                    meuble(&mut q, x, 4 * k + 2 + (k > 0) as i32, z0, GERANIUMS, MZ);
                }
            }
        }
        for z in [z0 + 4, z1 - 4] {
            for (x, d) in [(x0, 1), (x1, -1)] {
                q.mets(x, 4 * k + 3, z, AIR);
                q.mets(x + d, 4 * k + 3, z, GLASS);
            }
        }
    }
    // La grande porte voutee.
    q.plein([xm - 1, 1, z0], [xm + 1, 3, z0], AIR);
    for x in [xm - 2, xm + 2] {
        q.plein([x, 1, z0], [x, 3, z0], grave);
    }
    q.met(xm - 1, 3, z0, forme(CREPI_BLANC, STAIRS), MX | 4);
    q.met(xm + 1, 3, z0, forme(CREPI_BLANC, STAIRS), X | 4);
    q.plein([xm - 1, 1, z0 + 1], [xm + 1, 3, z0 + 1], w::planks(w::AROLE));
    q.porte(xm, 1, z0 + 1, w::AROLE, Z);
    // L'oriel, a l'etage.
    q.plein([xm - 1, 5, 0], [xm + 1, 5, 0], blanc);
    q.plein([xm - 1, 6, 0], [xm + 1, 7, 0], GLASS);
    q.plein([xm - 1, 8, 0], [xm + 1, 8, 0], grave);
    q.plein([xm - 1, 6, z0], [xm + 1, 7, z0 + 1], AIR);
    toit_doux(&mut q, [0, 0, l + 1, p + 2], haut + 2, DALLES_GNEISS, blanc, false);
    q.plein([x0 + 1, haut + 2, z0 + 1], [x1 - 1, haut + 2, z0 + 1], blanc);
    dedans(&mut q, [x0 + 1, z0 + 1, x1 - 1, z1 - 1], e, poste, w::AROLE, g);
    if let Some(t) = nom {
        q.enseigne(xm + 3, 2, 0, t);
    }
    Rc::new(q)
}

pub(crate) fn engadine(c: &mut Chantier) {
    let g = c.graine;
    let maison = |k: u32, poste, nom| engadinoise(g >> k, 13 + 2 * (k % 2) as i32, poste, nom);
    let p = place([b(DALLES_GNEISS), COBBLE], g, |q| {
        // La fontaine carree, son pilier grave.
        for (dx, dz) in (-2i32..=2).flat_map(|a| (-2i32..=2).map(move |c| (a, c))) {
            q.mets(8 + dx, 0, 8 + dz, b(GNEISS));
            q.mets(8 + dx, 1, 8 + dz, if dx.abs() == 2 || dz.abs() == 2 { forme(GNEISS, WALL) } else { WATER });
        }
        q.plein([8, 1, 8], [8, 4, 8], b(SGRAFFITO));
        q.mets(8, 5, 8, LANTERN);
        meuble(q, 3, 1, 8, BANC, X);
        meuble(q, 13, 1, 8, BANC, MX);
    });
    let lots = melange(c, vec![
        maison(0, Some(RECEPTION), Some("CHASA DA GIASTS")), maison(1, Some(FOUR_PAIN), Some("FURNARIA")), maison(2, Some(ETABLI_GOUGES), Some("ZEMBRIN")), maison(3, Some(METIER_BRODER), Some("BRODARIA")),
        maison(4, Some(BUREAU_GUIDES), Some("GUIDS")), maison(5, None, None), maison(6, Some(CHAUDRON_CUIVRE), Some("CHASCHARIA")), maison(7, None, None),
    ]);
    let s = Style { mur: b(CREPI_BLANC), coin: b(SGRAFFITO), sol: b(DALLES_GNEISS), toit: DALLES_GNEISS, bois: w::AROLE, vitre: GLASS, cheminee: b(GNEISS) };
    let croix = [vec![eglise(s, 22, GLASS)], vec![pature(g >> 3, crate::suisse::betes::NEZ_NOIR)], vec![maison(8, None, None)], vec![pature(g >> 5, crate::suisse::betes::VACHE_BRUNE)]];
    deux_rues(c, p, lots, croix);
}

// ---------------------------------------------------------------- le Tessin (G4)

/// Une maison de pierre seche au toit de dalles, sa pergola de vigne devant.
fn maison_de_pierre(g: u32, poste: Option<B>, nom: Option<&'static str>) -> Rc<Maquette> {
    let (l, p, e) = (9, 9, 2 + (g % 3 == 0) as i32);
    let mut q = Maquette::new(l + 2, 4 * e + 9, p + 6);
    let h1 = q.dim[1] - 1;
    q.toit = DALLES_GNEISS;
    q.bois = w::CHATAIGNIER;
    q.plein([0, 1, 0], [l + 1, h1, p + 5], AIR);
    let (x0, x1, z0, z1) = (1, l, 5, p + 4);
    let xm = (x0 + x1) / 2;
    q.plein([0, 0, 0], [l + 1, 0, p + 5], b(DALLES_GNEISS));
    let mur = b(if g % 2 == 0 { GNEISS } else { PIERRE_SECHE });
    q.murs([x0, 1, z0], [x1, 4 * e, z1], mur);
    q.porte(xm, 1, z0, w::CHATAIGNIER, Z);
    for k in 0..e {
        for x in [xm - 3, xm + 3] {
            q.mets(x, 4 * k + 2, z0, GLASS);
            if k > 0 {
                meuble(&mut q, x, 4 * k + 2, z0 - 1, GERANIUMS, MZ);
            }
        }
        if k > 0 {
            q.mets(xm, 4 * k + 2, z0, GLASS);
        }
        for x in [x0, x1] {
            q.mets(x, 4 * k + 2, z0 + 4, GLASS);
        }
    }
    q.toit_x(0, l + 1, z0 - 1, z1 + 1, 4 * e + 1, mur);
    // La pergola : des piliers de granit, des perches, la vigne qui court.
    for x in [1, 5, 9] {
        q.plein([x, 1, 1], [x, 3, 1], forme(GNEISS, WALL));
    }
    q.plein([0, 4, 0], [l + 1, 4, 3], w::fence(w::CHATAIGNIER));
    for z in 0..4 {
        for x in 0..l + 2 {
            if crate::util::hash(x, 0x9E, z, g) % 5 != 0 {
                q.mets(x, 5, z, w::leaves(w::CHATAIGNIER));
            }
        }
    }
    meuble(&mut q, 3, 1, 2, GUERIDON, 0);
    meuble(&mut q, 2, 1, 2, CHAISE, X);
    meuble(&mut q, 7, 1, 3, BANC, MZ);
    dedans(&mut q, [x0, z0, x1, z1], e, poste, w::CHATAIGNIER, g);
    q.plein([x1 - 1, 4 * e, z0 + 2], [x1 - 1, h1, z0 + 2], b(PIERRE_SECHE));
    if let Some(t) = nom {
        q.enseigne(xm, 3, z0 - 1, t);
    }
    Rc::new(q)
}

/// L'eglise du Tessin et son clocher fin, a part, tout en hauteur.
fn campanile() -> Rc<Maquette> {
    let mut q = Maquette::new(17, 30, 17);
    q.toit = DALLES_GNEISS;
    q.plein([0, 1, 0], [16, 29, 16], AIR);
    q.plein([0, 0, 0], [16, 0, 16], b(DALLES_GNEISS));
    let mur = b(GNEISS);
    // Le clocher : trois blocs de cote, vingt-deux de haut, des baies de plus en plus larges.
    q.murs([1, 1, 2], [3, 22, 4], mur);
    for y in [8, 13, 18] {
        for (x, z) in [(2, 2), (2, 4), (1, 3), (3, 3)] {
            q.plein([x, y, z], [x, y + 1 + (y == 18) as i32, z], AIR);
        }
    }
    q.mets(2, 17, 3, w::planks(w::CHATAIGNIER));
    q.met(2, 18, 3, CLOCHE, 0);
    q.plein([1, 23, 2], [3, 23, 4], forme(DALLES_GNEISS, SLAB));
    q.mets(2, 23, 3, b(DALLES_GNEISS));
    q.mets(2, 24, 3, forme(GNEISS, WALL));
    // La nef, crepie, son porche.
    q.murs([5, 1, 2], [15, 6, 15], b(CREPI_BLANC));
    q.toit_z(4, 16, 1, 16, 7, b(CREPI_BLANC));
    q.porte(10, 1, 2, w::CHATAIGNIER, Z);
    q.mets(10, 5, 2, VITRAIL_DORE);
    for z in [6, 10, 13] {
        for x in [5, 15] {
            q.plein([x, 3, z], [x, 4, z], VITRAIL_DORE);
        }
        for x in [7, 8, 12, 13] {
            q.met(x, 1, z - 1, BANC, Z);
        }
    }
    q.plein([9, 1, 13], [11, 1, 13], b(MARBRE_POLI));
    q.pend(10, 6, 9);
    q.plein([6, 7, 9], [14, 7, 9], w::planks(w::CHATAIGNIER));
    q.lit(8, 1, 14, MX);
    Rc::new(q)
}

pub(crate) fn tessin(c: &mut Chantier) {
    let g = c.graine;
    let maison = |k: u32, poste, nom| maison_de_pierre(g >> k, poste, nom);
    let p = place([b(DALLES_GNEISS), COBBLE], g, |q| {
        fontaine(q, 8, 8, g);
        for (x, z) in [(3, 3), (13, 3), (3, 13), (13, 13)] {
            q.plein([x, 0, z], [x, 0, z], GRASS);
            q.met(x, 1, z, PALMIER, 0);
            q.met(x, 2, z, PALMIER, crate::flowers::UPPER);
        }
        meuble(q, 8, 1, 3, BANC, Z);
    });
    let lots = melange(c, vec![
        maison(0, Some(FOUR_PAIN), Some("PANETTERIA")), maison(1, Some(PRESSOIR_VIN), Some("GROTTO")), maison(2, Some(RECEPTION), Some("ALBERGO")), maison(3, None, None),
        maison(4, Some(CHEVALET), Some("FALEGNAME")), maison(5, None, None), maison(6, Some(ETAU_CRISTAUX), Some("SCALPELLINO")), maison(7, None, None), maison(8, Some(CONCHE), Some("CIOCCOLATO")),
        verger(w::CHATAIGNIER, 16, 14),
    ]);
    let croix = [vec![campanile()], vec![vignoble(g)], vec![maison(9, None, None)], vec![verger(w::CHATAIGNIER, 16, 16)]];
    deux_rues(c, p, lots, croix);
}

// ---------------------------------------------------------------- la station de montagne (G5)

/// Le grand hotel : la cave, le hall, la salle a manger, trois etages de chambres, le toit et son belvedere.
pub(crate) fn grand_hotel(g: u32) -> Rc<Maquette> {
    let (l, p) = (37, 19);
    // La cave est sous la rue : cinq blocs.
    const CAVE: i32 = 5;
    let etages = 5;
    let mut q = Maquette::new(l, CAVE + 4 * etages + 14, p);
    q.creux = CAVE;
    q.toit = TOIT_ARDOISE_NOIRE;
    q.bois = w::NOYER;
    let h1 = q.dim[1] - 1;
    let rue = CAVE;
    let (blanc, taille) = (b(CREPI_BLANC), b(MOLASSE_TAILLEE));
    let (x0, x1, z0, z1) = (1, l - 2, 4, p - 2);
    let mi = l / 2;
    q.plein([0, rue + 1, 0], [l - 1, h1, p - 1], AIR);
    q.plein([0, rue, 0], [l - 1, rue, p - 1], b(DALLES_GNEISS));
    // La cave : les tonneaux, les meules sur leurs etageres, la chaudiere.
    q.plein([x0, 0, z0], [x1, rue - 1, z1], b(PIERRE_SECHE));
    q.plein([x0 + 1, 1, z0 + 1], [x1 - 1, rue - 1, z1 - 1], AIR);
    for x in (x0 + 2..x1 - 1).step_by(3) {
        q.mets(x, 1, z0 + 1, TARU);
        meuble(&mut q, x, 1, z1 - 1, ETAGERE_CAVE, MZ);
        if x % 2 == 0 {
            q.pend(x, rue - 1, (z0 + z1) / 2);
        }
    }
    meuble(&mut q, x0 + 1, 1, 10, FURNACE, X);
    q.met(x1 - 1, 1, 10, CHEST, COFFRE);
    // Les murs et les planchers.
    let y = |k: i32| rue + 4 * k;
    q.murs([x0, rue + 1, z0], [x1, y(etages), z1], blanc);
    for k in 0..=etages {
        let sol = if k == 0 { b(MARBRE_POLI) } else { w::planks(w::NOYER) };
        q.plein([x0 + 1, y(k), z0 + 1], [x1 - 1, y(k), z1 - 1], sol);
        if k > 0 {
            q.murs([x0, y(k), z0], [x1, y(k), z1], taille);
        }
    }
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1), (mi - 5, z0), (mi + 5, z0)] {
        q.plein([x, rue + 1, z], [x, y(etages), z], taille);
    }
    // Les fenetres et les balcons de fer.
    for k in 0..etages {
        for x in (x0 + 2..x1).step_by(3) {
            if (x - mi).abs() <= 2 && k == 0 {
                continue;
            }
            q.plein([x, y(k) + 1 + (k == 0) as i32, z0], [x, y(k) + 3, z0], GLASS);
            q.plein([x, y(k) + 2, z1], [x, y(k) + 3, z1], GLASS);
            if k > 0 {
                q.plein([x - 1, y(k), z0 - 1], [x + 1, y(k), z0 - 1], forme(MOLASSE_TAILLEE, SLAB));
                q.plein([x - 1, y(k), z0 - 1], [x + 1, y(k), z0 - 1], taille);
                q.plein([x - 1, y(k) + 1, z0 - 1], [x + 1, y(k) + 1, z0 - 1], BALCON_FER);
            }
        }
        for z in (z0 + 3..z1 - 1).step_by(4) {
            for x in [x0, x1] {
                q.plein([x, y(k) + 2, z], [x, y(k) + 3, z], GLASS);
            }
        }
    }
    // Le perron, la marquise, l'enseigne.
    for x in [mi - 1, mi + 1] {
        q.porte(x, rue + 1, z0, w::NOYER, Z);
    }
    q.mets(mi, rue + 1, z0, GLASS);
    q.mets(mi, rue + 2, z0, GLASS);
    for x in [mi - 4, mi + 4] {
        q.plein([x, rue + 1, 1], [x, rue + 4, 1], FONTE_OUVRAGEE);
        q.met(x, rue + 1, 0, REVERBERE, 0);
        q.met(x, rue + 2, 0, REVERBERE, DOOR_UPPER);
    }
    q.plein([mi - 4, rue + 5, 1], [mi + 4, rue + 5, 2], GLASS);
    q.enseigne(mi, rue + 4, z0 - 1, "GRAND HÔTEL");
    // La terrasse et son telescope.
    for x in [4, 8, l - 9, l - 5] {
        meuble(&mut q, x, rue + 1, 1, GUERIDON, 0);
        meuble(&mut q, x + 1, rue + 1, 1, CHAISE, MX);
    }
    meuble(&mut q, 1, rue + 1, 0, TELESCOPE, MZ);
    // L'ascenseur : une cabine a chaque plancher, de la cave au belvedere ; l'escalier de service au fond.
    let (ax, az) = (mi, z1 - 2);
    for k in 0..=etages {
        q.mets(ax, y(k), az, ASCENSEUR);
    }
    q.mets(ax, 0, az, ASCENSEUR);
    for k in 0..etages {
        q.murs([ax - 1, y(k) + 1, az - 1], [ax + 1, y(k) + 3, az + 1], w::planks(w::NOYER));
        q.plein([ax, y(k) + 1, az - 1], [ax, y(k) + 2, az], AIR);
        q.mets(ax, y(k) + 3, az, AIR);
    }
    echelle(&mut q, x0 + 1, z1 - 1, 1, y(etages) + 1);
    // Le hall : la reception, les malles, le lustre, les fauteuils.
    meuble(&mut q, mi + 4, rue + 1, 9, RECEPTION, MZ);
    q.plein([mi + 5, rue + 1, 9], [mi + 7, rue + 1, 9], w::planks(w::NOYER));
    q.metier = profession_of_site(RECEPTION);
    meuble(&mut q, mi + 6, rue + 1, 7, BAGAGES, MZ);
    meuble(&mut q, mi + 3, rue + 3, 11, TABLEAU_HEURES, MZ);
    q.plein([mi + 3, rue + 3, 12], [mi + 3, rue + 3, 12], w::planks(w::NOYER));
    q.met(mi, rue + 3, 8, LUSTRE, 0);
    for z in [7, 9] {
        meuble(&mut q, mi - 4, rue + 1, z, FAUTEUIL_VELOURS, X);
    }
    meuble(&mut q, mi - 3, rue + 1, 8, GUERIDON, 0);
    q.plein([mi - 1, rue + 1, 5], [mi + 1, rue + 1, 9], crate::dyes::carpet(14));
    // La salle a manger (a gauche), le salon et son piano (a droite).
    for x in [4, 8, 11] {
        for z in [7, 11] {
            meuble(&mut q, x, rue + 1, z, GUERIDON, 0);
            meuble(&mut q, x - 1, rue + 1, z, CHAISE, X);
            meuble(&mut q, x + 1, rue + 1, z, CHAISE, MX);
        }
        q.met(x, rue + 3, 9, LUSTRE, 0);
    }
    meuble(&mut q, 9, rue + 1, z1 - 1, CAQUELON, 0);
    meuble(&mut q, x1 - 2, rue + 1, z1 - 1, PIANO, MZ);
    meuble(&mut q, x1 - 6, rue + 1, z1 - 1, MIROIR, MZ);
    meuble(&mut q, x1 - 4, rue + 1, 12, FAUTEUIL_VELOURS, Z);
    meuble(&mut q, x1 - 1, rue + 1, 9, POELE, MX);
    q.met(x1 - 4, rue + 3, 10, LUSTRE, 0);
    // Les chambres : un couloir au milieu, une porte par chambre.
    for k in 1..etages {
        let y = y(k);
        q.plein([x0 + 1, y + 1, 9], [x1 - 1, y + 1, 9], crate::dyes::carpet(14));
        for z in [8, 11] {
            // La boiserie en bas, le crepi clair au-dessus : le couloir n'a pas de fenetre.
            q.plein([x0 + 1, y + 1, z], [x1 - 1, y + 1, z], w::planks(w::NOYER));
            q.plein([x0 + 1, y + 2, z], [x1 - 1, y + 3, z], b(CREPI_BLANC));
        }
        q.plein([ax - 1, y + 1, 11], [ax + 1, y + 3, 11], AIR);
        q.plein([x0 + 1, y + 1, 11], [x0 + 1, y + 3, 11], AIR);
        for (n, x) in (x0 + 5..x1 - 1).step_by(6).enumerate() {
            q.plein([x, y + 1, z0 + 1], [x, y + 3, 7], w::planks(w::NOYER));
            let c = x - 3;
            if c > x0 + 1 {
                q.porte(c, y + 1, 8, w::NOYER, MZ);
            }
            q.lit(x - 2, y + 1, z0 + 1, MX);
            meuble(&mut q, x - 1, y + 1, 6, if (n as u32 + k as u32 + g) % 3 == 0 { BAIGNOIRE } else { GUERIDON }, 0);
            meuble(&mut q, x - 4, y + 2, 7, MIROIR, MZ);
            q.pend(x - 3, y + 3, 6);
        }
        for x in (x0 + 4..x1).step_by(6) {
            q.pend(x, y + 3, 9);
        }
    }
    // Le toit a la mansarde, ses lucarnes, le belvedere de verre ou debouche l'ascenseur.
    let yt = y(etages) + 1;
    for k in 0..4 {
        q.murs([x0 + k, yt + k, z0 + k], [x1 - k, yt + k, z1 - k], b(TOIT_ARDOISE_NOIRE));
        for x in (x0 + 5..x1 - 4).step_by(6) {
            if k == 1 && (x - mi).abs() > 3 {
                q.mets(x, yt + 1, z0 + 1, GLASS);
            }
        }
    }
    q.plein([x0 + 4, yt + 3, z0 + 4], [x1 - 4, yt + 3, z1 - 4], b(CUIVRE_VERT));
    q.murs([ax - 2, yt, az - 3], [ax + 2, yt + 6, az + 1], GLASS);
    q.plein([ax - 1, yt, az - 2], [ax + 1, yt + 6, az], AIR);
    q.plein([ax - 2, yt + 7, az - 3], [ax + 2, yt + 7, az + 1], b(CUIVRE_VERT));
    q.mets(ax, yt + 8, az - 1, forme(MOLASSE_TAILLEE, WALL));
    q.plein([ax, yt, az - 3], [ax, yt + 1, az - 3], AIR);
    q.met(ax + 1, yt, az - 2, TELESCOPE, 0);
    q.pend(ax, yt + 6, az - 1);
    Rc::new(q)
}

/// La patinoire : une glace claire dans son rebord de neige, des lampions, des bancs.
pub(crate) fn patinoire() -> Rc<Maquette> {
    let (l, p) = (27, 21);
    let mut q = plat(l, 6, p, SNOW_BLOCK);
    for z in 2..p - 2 {
        for x in 2..l - 2 {
            q.mets(x, 0, z, crate::kori::ASSHUKU);
        }
    }
    for x in 1..l - 1 {
        for z in [1, p - 2] {
            q.mets(x, 1, z, if x % 9 == 4 { AIR } else { w::fence(w::EPICEA) });
        }
    }
    for z in 1..p - 1 {
        for x in [1, l - 2] {
            q.mets(x, 1, z, w::fence(w::EPICEA));
        }
    }
    // Les mats et leurs lampions, d'un bord a l'autre.
    for x in [1, 9, 17, l - 2] {
        for z in [1, p - 2] {
            q.plein([x, 1, z], [x, 4, z], w::fence(w::EPICEA));
            q.met(x, 5, z, LANTERNE_NEIGE, 0);
        }
    }
    // Les deux cibles du curling.
    for x in [5, l - 6] {
        for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |c| (a, c))) {
            q.mets(x + dx, 0, p / 2 + dz, if (dx, dz) == (0, 0) { crate::dyes::concrete(14) } else { crate::dyes::concrete(11) });
        }
    }
    meuble(&mut q, 13, 1, 0, BANC, Z);
    Rc::new(q)
}

/// La gare de montagne : le batiment, l'horloge, la verriere du quai et son heurtoir.
pub(crate) fn gare(g: u32, nom: &'static str) -> Rc<Maquette> {
    let mut q = Maquette::new(23, 14, 19);
    q.toit = TOIT_ARDOISE_NOIRE;
    q.plein([0, 1, 0], [22, 13, 18], AIR);
    q.plein([0, 0, 0], [22, 0, 18], b(MOLASSE_TAILLEE));
    let mur = b(MOLASSE);
    q.murs([1, 1, 2], [21, 5, 9], mur);
    q.toit_x(0, 22, 1, 10, 6, w::planks(w::MELEZE));
    for x in [4, 8, 14, 18] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 2, 9], [x, 3, 9], GLASS);
    }
    for z in [2, 9] {
        q.porte(11, 1, z, w::MELEZE, Z);
    }
    q.met(11, 4, 1, HORLOGE_GARE, MZ);
    q.met(11, 4, 10, HORLOGE_GARE, Z);
    q.enseigne(8, 4, 1, nom);
    meuble(&mut q, 5, 1, 4, POSTE_GUICHET, MZ);
    q.plein([2, 1, 4], [4, 1, 4], w::planks(w::NOYER));
    q.metier = profession_of_site(POSTE_GUICHET);
    meuble(&mut q, 16, 2, 8, TABLEAU_HEURES, MZ);
    for x in [14, 17] {
        meuble(&mut q, x, 1, 5, BANC, MZ);
    }
    meuble(&mut q, 20, 1, 4, POELE, MX);
    meuble(&mut q, 19, 1, 8, BAGAGES, MZ);
    q.lit(4, 1, 8, MX);
    q.pend(11, 5, 6);
    q.plein([2, 6, 6], [20, 6, 6], w::planks(w::MELEZE));
    // Le quai couvert et la voie en cul-de-sac.
    for x in [1, 7, 15, 21] {
        q.plein([x, 1, 12], [x, 4, 12], FONTE_OUVRAGEE);
    }
    q.plein([0, 5, 11], [22, 5, 14], GLASS);
    for x in 0..23 {
        q.mets(x, 0, 16, GRAVEL);
        q.met(x, 1, 16, if x == 22 { IRON_BLOCK } else { RAIL }, 0);
    }
    if g % 2 == 0 {
        meuble(&mut q, 13, 1, 12, BANC, Z);
    }
    Rc::new(q)
}

pub(crate) fn station(c: &mut Chantier) {
    let g = c.graine;
    let chalet = |k: u32, poste, nom| Chalet { l: 11, p: 10, etages: 3, socle: b(CREPI_BLANC), mur: w::planks(w::MELEZE), bois: w::MELEZE, toit: TOIT_ARDOISE_NOIRE, pierres: false, fleurs: true, poste, nom, g: g >> k }.batir();
    let p = place([b(DALLES_GNEISS), COBBLE], g, |q| {
        crate::usa::bourgs::kiosque(q, w::MELEZE, CUIVRE_VERT);
        meuble(q, 2, 1, 2, TELESCOPE, MZ);
        meuble(q, 14, 1, 2, BANC, MZ);
    });
    let lots = vec![
        grand_hotel(g), chalet(1, Some(BUREAU_GUIDES), Some("BUREAU DES GUIDES")), patinoire(), chalet(2, Some(CONCHE), Some("CONFISERIE")),
        chalet(3, Some(CHEVALET), Some("SKIS ET LUGES")), gare(g, "GARE"), chalet(4, Some(METIER_BRODER), Some("DENTELLES")), chalet(5, Some(POSTE_GUICHET), Some("POSTE")), chalet(6, None, None),
    ];
    let croix = [vec![chalet(7, Some(ETABLI_HORLOGER), Some("MONTRES"))], vec![chalet(8, None, None)], vec![chalet(9, Some(ETABLI_GOUGES), Some("SCULPTURE"))], vec![chalet(10, None, None)]];
    deux_rues(c, p, lots, croix);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;
    use crate::villages::{autour, chercher_sorte};

    /// G3 a G5 : chaque sorte se trouve, porte ce qui la distingue, loge ses gens et tient au sol.
    #[test]
    fn chaque_sorte_a_son_visage_et_tient_au_sol() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        // (la sorte, ses blocs reconnaissables, le moins de batiments, le moins de lits)
        let attendu: [(&str, Vec<B>, usize, i32); 10] = [
            ("village vigneron", vec![VIGNE, PRESSOIR_VIN, b(PIERRE_SECHE)], 6, 12),
            ("village d'horlogers", vec![ETABLI_HORLOGER, b(TAVILLONS), HORLOGE_GARE], 7, 12),
            ("hameau de l'Emmental", vec![BANC_TRAITE, BOTTE_FOIN, GERANIUMS], 5, 8),
            ("port du lac", vec![BITTE, COBWEB, TABLEAU_HEURES, LUSTRE], 9, 10),
            ("village de chalets", vec![GERANIUMS, VOLET, POELE], 7, 12),
            ("alpage", vec![CHAUDRON_CUIVRE, b(PIERRE_SECHE)], 4, 3),
            ("village de madriers", vec![b(MADRIER_NOIRCI), DISQUE_PIERRE], 7, 8),
            ("village engadinois", vec![b(SGRAFFITO), b(CREPI_BLANC)], 6, 10),
            ("village de pierre", vec![b(DALLES_GNEISS), CLOCHE, PALMIER], 6, 10),
            ("station de montagne", vec![ASCENSEUR, HORLOGE_GARE, LUSTRE, crate::kori::ASSHUKU], 7, 30),
        ];
        let mut fautes = Vec::new();
        for (nom, blocs, batis, lits) in attendu {
            let Some(s) = chercher_sorte(seed, 0, 0, 24_000, |x| x.nom == nom) else {
                fautes.push(format!("{nom} : introuvable"));
                continue;
            };
            let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
            let l = v.compte().0 as i32;
            println!("{nom} : {s:?}, {} batiments, {l} lits", v.batis.len());
            if v.batis.len() < batis || l < lits {
                fautes.push(format!("{nom} : {} batiments, {l} lits", v.batis.len()));
            }
            for bl in blocs {
                if !v.batis.iter().any(|x| x.maquette.cases.iter().flatten().any(|c| c.0 == bl)) {
                    fautes.push(format!("{nom} : sans le bloc {bl}"));
                }
            }
            if nom == "port du lac" {
                let a = |b: B| v.batis.iter().any(|x| x.maquette.cases.iter().flatten().any(|c| c.0 == b));
                println!("  debarcadere {}, chateau {}, place {}", a(TABLEAU_HEURES), a(LUSTRE), v.batis.iter().any(|x| x.maquette.dim == [17, 22, 17]));
            }
            // Sous chaque mur, le terrain fini porte la maison : pas de vide sous le rez-de-chaussee.
            let mut chunks = std::collections::HashMap::new();
            for x in &v.batis {
                if x.maquette.leger {
                    continue;
                }
                let y = x.pose.lo[1] + x.maquette.creux - 1;
                let mut vides = 0;
                for (px, pz) in [(x.pose.lo[0], x.pose.lo[2]), (x.pose.hi[0], x.pose.lo[2]), (x.pose.lo[0], x.pose.hi[2]), (x.pose.hi[0], x.pose.hi[2])] {
                    let k = (px.div_euclid(16), pz.div_euclid(16));
                    let c = chunks.entry(k).or_insert_with(|| crate::suisse::chunk(seed, k.0, k.1));
                    vides += (c.get(px.rem_euclid(16) as usize, (y - 1) as usize, pz.rem_euclid(16) as usize) == AIR) as i32;
                }
                if vides > 0 {
                    fautes.push(format!("{nom} : une maison en l'air a {:?} ({vides} coins)", x.pose.lo));
                }
            }
        }
        assert!(fautes.is_empty(), "{fautes:#?}");
    }

    /// G5 : l'hotel se visite de la cave au toit, l'ascenseur a chaque plancher, et chaque etage a ses lits.
    #[test]
    fn le_grand_hotel_se_visite_de_la_cave_au_toit() {
        let q = grand_hotel(7);
        let cages: Vec<[i32; 3]> = (0..q.dim[1]).flat_map(|y| (0..q.dim[2]).flat_map(move |z| (0..37).map(move |x| [x, y, z]))).filter(|p| q.case(*p).is_some_and(|c| c.0 == ASCENSEUR)).collect();
        assert_eq!(cages.len(), 7);
        assert!(cages.iter().all(|p| (p[0], p[2]) == (cages[0][0], cages[0][2])));
        for p in &cages {
            for h in 1..=2 {
                let c = q.case([p[0], p[1] + h, p[2]]);
                assert!(c.is_none_or(|c| c.0 == AIR), "la cabine est bouchee en {p:?} : {c:?}");
            }
        }
    }
}
