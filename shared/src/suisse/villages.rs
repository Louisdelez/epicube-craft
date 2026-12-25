//! Les villages de la Suisse. Le premier (lot G1) : le bourg a arcades du Plateau, ses rues couvertes, sa fontaine
//! peinte et sa tour de l'horloge ; une boutique par metier (G2), des maisons ou l'on dort. Le moteur est celui de tous
//! les pays (`crate::villages`), l'atelier des maisons celui des bourgs d'Amerique (`usa::bourgs`).
use super::bourgs::{self, champs};
use super::cite;
use super::contrees::*;
use crate::ishi::GNEISS;
use crate::apport::*;
use crate::blocks::*;
use crate::haichi::{Set, Spread};
use crate::ishi::{self, *};
use crate::usa::bourgs::{arbre, melange, meuble, patron, place, Avant, Patron, Style, Toit};
use crate::villages::{deux_rues, forme, Chantier, Lampe, Maquette, Sorte, Urbanisme};
use crate::woods as w;
use std::rc::Rc;

fn b(f: usize) -> B {
    ishi::block(f)
}

const PAVES: [B; 2] = [COBBLE, GRAVEL];

/// Une sorte de village de campagne.
const fn sorte(nom: &'static str, contrees: &'static [crate::gen::Pays], part: u32, rue: [B; 2], marche: usize, batir: fn(&mut Chantier)) -> Sorte {
    Sorte { nom, contrees, part, rue, lampe: Lampe::Poteau, marche: Some(marche), plat: None, nation: false, batir }
}

/// On en ajoute a la fin : le rang d'une sorte la designe.
pub static SORTES: &[Sorte] = &[
    sorte("bourg à arcades", &[COLLINES_CULTIVEES, VERGERS, COTEAU_VIGNES, PLAINE_NOIRE, HETRAIE], 10, PAVES, CALCAIRE_JAUNE_TAILLE, arcades),
    // Le nord (G3).
    sorte("village vigneron", &[COTEAU_VIGNES, VIGNES_MURS], 30, PAVES, CALCAIRE_JAUNE_TAILLE, bourgs::vignerons),
    sorte("village d'horlogers", &[CRETES_SAPINS, PATURAGE_BOISE, COMBE, TOURBIERE], 10, PAVES, CALCAIRE_JAUNE_TAILLE, bourgs::horlogers),
    sorte("hameau de l'Emmental", &[EMMENTAL], 10, [GRAVEL, COBBLE], MOLASSE_TAILLEE, bourgs::emmental),
    sorte("port du lac", &[RIVE_ROSEAUX, LAC_FALAISES], 10, PAVES, MOLASSE_TAILLEE, bourgs::port_du_lac),
    // La montagne et le sud (G4).
    sorte("village de chalets", &[PRES_NARCISSES, SAPINS_EPICEAS, MARAIS_ALTITUDE, CRETES_CALCAIRES, VALLEE_GLACIAIRE, PESSIERE], 10, [GRAVEL, COBBLE], PIERRE_SECHE, bourgs::chalets),
    Sorte { lampe: Lampe::Aucune, ..sorte("alpage", &[ALPAGE, LANDE_RHODODENDRONS], 10, [GRASS, GRAVEL], PIERRE_SECHE, bourgs::alpage) },
    sorte("village de madriers", &[PLAINE_FLEUVE, STEPPE_ROCHEUSE, PINEDE_CLAIRE, ABRICOTIERS, VIGNES_MURS], 10, [GRAVEL, COBBLE], PIERRE_SECHE, bourgs::madriers),
    sorte("village engadinois", &[MELEZIN, AROLES, HAUTE_VALLEE_LACS], 10, PAVES, GNEISS, bourgs::engadine),
    sorte("village de pierre", &[CHATAIGNERAIE, CAMELIAS, LAC_DU_SUD, PLAINE_DU_SUD, VALLEE_GRANIT], 10, PAVES, GNEISS, bourgs::tessin),
    // La station (G5) et la grande ville (G6).
    Sorte { lampe: Lampe::Reverbere, ..sorte("station de montagne", &[VALLEE_GLACIAIRE, PESSIERE, HAUTE_VALLEE_LACS, MELEZIN], 4, PAVES, GNEISS, bourgs::station) },
    Sorte { lampe: Lampe::Aucune, plat: Some(&cite::PLAN), ..sorte("grande ville", &[COLLINES_CULTIVEES, HETRAIE, VERGERS, PLAINE_NOIRE], 2, PAVES, MOLASSE_TAILLEE, cite::batir) },
];

/// Ce qu'une contree supporte de pente et de rives, en blocs sur le carre du village et en points mouilles.
fn tolerance(p: crate::gen::Pays) -> (i32, i32) {
    match p {
        EMMENTAL => (24, 0),
        RIVE_ROSEAUX | LAC_FALAISES | LAC_DU_SUD => (26, 14),
        COTEAU_VIGNES | VIGNES_MURS | CRETES_SAPINS | PATURAGE_BOISE | COMBE | PRES_NARCISSES | SAPINS_EPICEAS | CRETES_CALCAIRES | CHATAIGNERAIE | CAMELIAS => (30, 0),
        ALPAGE | LANDE_RHODODENDRONS | PESSIERE | VALLEE_GLACIAIRE | MELEZIN | AROLES | HAUTE_VALLEE_LACS | VALLEE_GRANIT | STEPPE_ROCHEUSE | PINEDE_CLAIRE => (36, 0),
        _ => (16, 0),
    }
}

/// Le placement : un essai par case de 30 chunks.
const CASES: Set = Set { name: "villages de la Suisse", spacing: 30, separation: 8, salt: 0x0C4E_1291, spread: Spread::Linear, frequency: 1.0, exclusion: None };

/// Ce que le moteur des villages demande a la Suisse.
pub static URBANISME: Urbanisme = Urbanisme {
    sortes: SORTES,
    cases: CASES,
    sol: |seed, x, z| {
        let c = super::relief::colonne(seed, x, z);
        (c.h, c.riviere || c.trait_ == super::relief::Trait::Chemin)
    },
    tolerance,
    ouverte: |_| true,
    bois: w::EPICEA,
    voie: crate::voies::pres,
    halte: |seed, [x0, z0, x1, z1]| !super::haltes::autour(seed, x0, z0, x1, z1).is_empty(),
    lieux: |seed, [x0, z0, x1, z1]| {
        let mut v = super::haltes::autour(seed, x0, z0, x1, z1);
        v.extend(super::donjons::autour(seed, x0, z0, x1, z1));
        let gares = crate::voies::autour(seed, x0, z0, x1, z1).iter().flat_map(|v| v.gares.clone()).collect::<Vec<_>>();
        let quais = super::bateaux::autour(seed, x0, z0, x1, z1).iter().flat_map(|r| r.gares.clone()).collect::<Vec<_>>();
        v.extend(gares.into_iter().chain(quais).filter(|g| {
            let b = &g.batis[0].pose;
            b.lo[0] - 8 <= x1 && b.hi[0] + 8 >= x0 && b.lo[2] - 8 <= z1 && b.hi[2] + 8 >= z0
        }));
        v
    },
};

/// Le style du bourg : la molasse et le calcaire jaune, les tuiles plates, l'epicea.
fn style() -> Style {
    Style { mur: b(CREPI_BLANC), coin: b(ishi::MOLASSE_TAILLEE), sol: w::planks(w::EPICEA), toit: TUILE_PLATE, bois: w::EPICEA, vitre: GLASS, cheminee: b(CALCAIRE_JAUNE_TAILLE) }
}

/// Le bourg a arcades : une grand-rue bordee de maisons a arcades, la fontaine au milieu de la place, la tour de
/// l'horloge et l'eglise dans la rue en croix.
fn arcades(c: &mut Chantier) {
    let g = c.graine;
    let s = style();
    let p = place([b(CALCAIRE_JAUNE_TAILLE), COBBLE], g, |q| {
        q.toit = TUILE_PLATE;
        fontaine(q, 8, 8, g);
        for (x, z) in [(3, 3), (13, 13)] {
            arbre(q, x, z, w::TILLEUL, 6);
        }
    });
    // Les facades : crepi blanc, ou la molasse, ou le calcaire jaune, chacune a sa teinte.
    let murs = [b(CREPI_BLANC), b(ishi::MOLASSE), b(CALCAIRE_JAUNE), b(CREPI_BLANC), b(SGRAFFITO)];
    let maison = |k: usize| Patron { l: if k % 3 == 0 { 11 } else { 9 }, p: 10, etages: 2 + (k % 3 == 1) as i32, avant: Avant::Arcades, toit: Toit::Long, ..patron(Style { mur: murs[(k + g as usize) % murs.len()], ..s }, g >> k) };
    let mut lots: Vec<Rc<Maquette>> = super::metiers::METIERS.iter().enumerate().map(|(k, f)| maison(k).metier(f.poste).nomme(enseigne(f.nom)).batir()).collect();
    lots.extend((0..6).map(|k| maison(k + 3).batir()));
    let lots = melange(c, lots);
    let croix = [
        vec![tour_de_l_horloge(g), crate::usa::bourgs::verger(w::CERISIER, 16, 14)],
        vec![crate::usa::bourgs::eglise(Style { mur: b(CALCAIRE_JAUNE_TAILLE), coin: b(MOLASSE_TAILLEE), ..s }, 22, GLASS), champs(g >> 3)],
        vec![maison(11).batir(), crate::usa::bourgs::verger(w::POMMIER, 16, 16)],
        vec![champs(g >> 5), maison(12).batir()],
    ];
    deux_rues(c, p, lots, croix);
}

/// L'enseigne d'une boutique, en francais : le bourg est a la limite du francais et de l'allemand, et les autres
/// langues attendent leurs lecteurs (lot G11).
fn enseigne(metier: &str) -> &'static str {
    match metier {
        "Vacher" => "LAITERIE",
        "Vigneron" => "CAVE",
        "Guide de montagne" => "GUIDES",
        "Cristallier" => "CRISTAUX",
        "Chocolatier" => "CHOCOLATS",
        "Boulanger" => "BOULANGERIE",
        "Sculpteur sur bois" => "SCULPTURE",
        "Brodeuse" => "BRODERIES",
        "Forestier" => "FORESTIER",
        "Postier" => "POSTE",
        "Hôtelier" => "HÔTEL",
        "Fromager" => "FROMAGERIE",
        "Horloger" => "HORLOGERIE",
        _ => "OUVERT",
    }
}

/// La fontaine peinte : un bassin de pierre, et sur sa colonne une figure aux couleurs vives.
pub(crate) fn fontaine(q: &mut Maquette, x: i32, z: i32, g: u32) {
    for (dx, dz) in (-2..=2).flat_map(|a| (-2..=2).map(move |c| (a, c))) {
        q.mets(x + dx, 0, z + dz, b(CALCAIRE_JAUNE_TAILLE));
        let bord = dx.abs() == 2 || dz.abs() == 2;
        q.mets(x + dx, 1, z + dz, if bord { forme(CALCAIRE_JAUNE_TAILLE, WALL) } else { WATER });
    }
    // La colonne, puis la figure : un habit de couleur, un chapeau.
    let teintes = [14, 11, 4, 1];
    q.plein([x, 1, z], [x, 3, z], b(MOLASSE_TAILLEE));
    q.mets(x, 4, z, crate::dyes::wool(teintes[(g % 4) as usize]));
    q.mets(x, 5, z, crate::dyes::wool(teintes[((g >> 2) % 4) as usize]));
    q.mets(x, 6, z, crate::dyes::wool(0));
    q.mets(x, 7, z, forme(CUIVRE_VERT, SLAB));
}

/// La tour de l'horloge : une porte de ville, son passage voute, l'horloge haut sur la facade et le toit pointu.
fn tour_de_l_horloge(g: u32) -> Rc<Maquette> {
    let _ = g;
    let (l, p, haut) = (7, 7, 18);
    let mut q = Maquette::new(l, haut + 6, p);
    q.toit = TUILE_PLATE;
    q.plein([0, 1, 0], [l - 1, haut + 5, p - 1], AIR);
    q.plein([0, 0, 0], [l - 1, 0, p - 1], COBBLE);
    q.murs([0, 1, 0], [l - 1, haut, p - 1], b(CALCAIRE_JAUNE_TAILLE));
    // Le passage, d'une rue a l'autre.
    q.plein([2, 1, 0], [4, 4, p - 1], AIR);
    q.plein([1, 5, 1], [5, 5, p - 2], w::planks(w::EPICEA));
    // L'horloge, sur les deux faces.
    for z in [0, p - 1] {
        q.mets(3, haut - 4, z, HORLOGE_HAUTE);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            q.mets(3 + dx, haut - 4 + dy, z, b(MARBRE_POLI));
        }
    }
    // Le toit en pyramide.
    for k in 0..4 {
        q.murs([k, haut + 1 + k, k], [l - 1 - k, haut + 1 + k, p - 1 - k], b(TUILE_PLATE));
    }
    q.mets(3, haut + 5, 3, b(CUIVRE_VERT));
    q.met(3, haut - 1, 3, CLOCHE, 0);
    meuble(&mut q, 1, 1, 1, BANC, 0);
    Rc::new(q)
}

#[cfg(test)]
mod tests {
    use crate::gen::Seed;
    use crate::terre::{graine, SUISSE};

    /// G1 : un bourg a arcades se fonde sur le Plateau, pas loin du depart ; il a un lit et une boutique par metier.
    #[test]
    fn un_bourg_a_arcades_pres_du_depart() {
        let seed = graine(Seed::current(7), SUISSE);
        let v = crate::villages::chercher_sorte(seed, 0, 0, 6000, |s| s.nom == "bourg à arcades").expect("un bourg");
        let bourg = crate::villages::villes(seed, v[0] - 8, v[2] - 8, v[0] + 8, v[2] + 8).into_iter().next().unwrap();
        assert_eq!(bourg.sorte.nom, "bourg à arcades");
        let (lits, metiers) = bourg.compte();
        assert!(lits >= 6, "{lits} lits");
        for f in super::super::metiers::METIERS {
            assert!(bourg.batis.iter().any(|b| b.maquette.cases.iter().flatten().any(|c| c.0 == f.poste)), "pas de {}", f.nom);
        }
        assert!(metiers.len() >= super::super::metiers::METIERS.len(), "{metiers:?}");
    }
}
