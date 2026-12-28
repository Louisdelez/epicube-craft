//! Les 118 elements du tableau periodique (docs/plan-terre/11-tout-sur-terre.md). Chacun est un objet ; on les tire des
//! mineraux et de l'air au laboratoire (`extraire`). Ceux que la nature n'a pas ne se trouvent pas.
//!
//! `donnees/elements.txt`, fait par `atelier-epicube/tout/elements.py`.
use super::mineraux;
use crate::apport::{self as ap, ELEMENTS};
use crate::items::{self, Id};
use std::sync::OnceLock;

pub const COMBIEN: usize = 118;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    /// Seulement fabrique par l'homme.
    Fabrique,
    /// Des traces, la ou d'autres se desintegrent.
    Traces,
    Naturel,
}

pub struct Element {
    pub z: u8,
    pub symbole: &'static str,
    pub mot: &'static str,
    /// En francais, en anglais, en japonais.
    pub noms: [&'static str; 3],
    pub masse: &'static str,
    /// Sa place dans le tableau ; colonne 0 : lanthanides et actinides, les deux rangees du bas.
    pub periode: u8,
    pub colonne: u8,
    pub famille: &'static str,
    pub etat: &'static str,
    /// En kelvins ; None : inconnu.
    pub fusion: Option<f32>,
    pub ebullition: Option<f32>,
    /// En grammes par centimetre cube.
    pub densite: &'static str,
    pub decouverte: &'static str,
    pub couches: &'static str,
    pub couleur: u32,
    /// Milligrammes par kilo d'ecorce terrestre.
    pub ecorce: f64,
    pub nature: Nature,
    pub oxydation: &'static str,
}

pub fn tous() -> &'static [Element] {
    static T: OnceLock<Vec<Element>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../donnees/elements.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| {
                let c: Vec<&'static str> = l.split(';').collect();
                Element {
                    z: c[0].parse().unwrap(),
                    symbole: c[1],
                    mot: c[2],
                    noms: [c[3], c[4], c[5]],
                    masse: c[6],
                    periode: c[7].parse().unwrap(),
                    colonne: c[8].parse().unwrap(),
                    famille: c[9],
                    etat: c[10],
                    fusion: c[11].parse().ok(),
                    ebullition: c[12].parse().ok(),
                    densite: c[13],
                    decouverte: c[14],
                    couches: c[15],
                    couleur: u32::from_str_radix(c[16], 16).unwrap(),
                    ecorce: c[17].parse().unwrap(),
                    nature: [Nature::Fabrique, Nature::Traces, Nature::Naturel][c[18].parse::<usize>().unwrap()],
                    oxydation: c[19],
                }
            })
            .collect()
    })
}

pub fn element(z: u8) -> Option<&'static Element> {
    tous().get((z as usize).checked_sub(1)?)
}

/// L'element de ce symbole.
pub fn du_symbole(s: &str) -> Option<u8> {
    tous().iter().find(|e| e.symbole == s).map(|e| e.z)
}

/// L'objet de cet element, et l'element de cet objet.
pub fn objet(z: u8) -> Id {
    ELEMENTS + z as Id - 1
}
pub fn de_objet(id: Id) -> Option<&'static Element> {
    tous().get(id.checked_sub(ELEMENTS)? as usize)
}

impl Element {
    pub fn radioactif(&self) -> bool {
        matches!(self.z, 43 | 61 | 84..)
    }

    /// Ou on le trouve dans le jeu, en une ligne.
    pub fn ou(&self) -> &'static str {
        match (self.nature, self.z) {
            (Nature::Fabrique, _) => "N'existe pas dans la nature : fabriqué atome par atome",
            (Nature::Traces, 93 | 94) => "Des traces infimes dans les minerais d'uranium",
            (Nature::Traces, _) => "Des traces, dans les minerais d'uranium et de thorium",
            (_, 2) => "Dans le gaz naturel",
            (_, 7 | 10 | 18 | 36 | 54) => "Dans l'air",
            (_, 1) => "Dans l'eau",
            _ => "Dans ses minéraux",
        }
    }
}

/// Ce que le laboratoire tire d'un objet : les numeros des elements, du plus lourd au plus leger ; vide : rien a en tirer.
pub fn extraire(id: Id) -> Vec<u8> {
    let mut v = match id {
        items::WATER_BUCKET => vec![1, 8],
        // Un bol vide se remplit d'air : ses gaz se separent en le refroidissant.
        items::BOWL => vec![7, 8, 10, 18, 36, 54],
        ap::GAZ_NATUREL => vec![1, 2, 6],
        ap::PETROLE => vec![1, 6, 16],
        ap::SEL => vec![11, 17],
        items::COAL | items::CHARCOAL => vec![6],
        items::IRON_INGOT => vec![26],
        items::COPPER_INGOT => vec![29],
        items::GOLD_INGOT => vec![79],
        items::DIAMOND => vec![6],
        ap::TERRES_RARES_BRUT | ap::LINGOT_TERRES_RARES => (57..=71).filter(|z| *z != 61).chain([21, 39]).collect(),
        ap::URANIUM_BRUT | ap::LINGOT_URANIUM => RADIOACTIFS.to_vec(),
        _ => match mineraux::de_objet(id) {
            Some(m) => m.elements(),
            None => METAUX.iter().find(|m| m.0.contains(&id)).map(|m| m.1.to_vec()).unwrap_or_default(),
        },
    };
    // La ou il y a de l'uranium ou du thorium, il y a ce qu'ils deviennent.
    if v.contains(&92) || v.contains(&90) {
        v.extend(RADIOACTIFS.iter().filter(|z| **z != 92 && **z != 90));
    }
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.dedup();
    v
}

const RADIOACTIFS: &[u8] = &[92, 94, 93, 91, 90, 89, 88, 87, 86, 85, 84, 82, 61, 43, 2];

/// Les minerais du jeu et ce qu'ils portent, compagnons compris : le zinc donne le cadmium, la bauxite le gallium.
const METAUX: &[(&[Id], &[u8])] = &[
    (&[ap::ARGENT_BRUT, ap::LINGOT_ARGENT], &[47]),
    (&[ap::ETAIN_BRUT], &[50, 49, 8]),
    (&[ap::LINGOT_ETAIN], &[50]),
    (&[ap::PLOMB_BRUT], &[82, 83, 81, 16]),
    (&[ap::LINGOT_PLOMB], &[82]),
    (&[ap::ZINC_BRUT], &[30, 48, 32, 49, 16]),
    (&[ap::LINGOT_ZINC], &[30]),
    (&[ap::NICKEL_BRUT], &[28, 27, 16]),
    (&[ap::LINGOT_NICKEL], &[28]),
    (&[ap::COBALT_BRUT], &[27, 33, 16]),
    (&[ap::LINGOT_COBALT], &[27]),
    (&[ap::CHROME_BRUT], &[24, 26, 8]),
    (&[ap::LINGOT_CHROME], &[24]),
    (&[ap::PLATINE_BRUT], &[78, 46, 45, 44, 77, 76]),
    (&[ap::LINGOT_PLATINE], &[78]),
    (&[ap::TITANE_BRUT], &[22, 26, 8]),
    (&[ap::LINGOT_TITANE], &[22]),
    (&[ap::TUNGSTENE_BRUT], &[74, 25, 26, 8]),
    (&[ap::LINGOT_TUNGSTENE], &[74]),
    (&[ap::MOLYBDENE_BRUT], &[42, 75, 16]),
    (&[ap::LINGOT_MOLYBDENE], &[42]),
    (&[ap::MANGANESE_BRUT], &[25, 8]),
    (&[ap::LINGOT_MANGANESE], &[25]),
    (&[ap::VANADIUM_BRUT], &[23, 8]),
    (&[ap::LINGOT_VANADIUM], &[23]),
    (&[ap::NIOBIUM_BRUT], &[41, 73, 8]),
    (&[ap::LINGOT_NIOBIUM], &[41]),
    (&[ap::TANTALE_BRUT], &[73, 41, 8]),
    (&[ap::LINGOT_TANTALE], &[73]),
    (&[ap::ANTIMOINE_BRUT], &[51, 16]),
    (&[ap::LINGOT_ANTIMOINE], &[51]),
    (&[ap::LITHIUM_BRUT], &[3, 37, 55]),
    (&[ap::LINGOT_LITHIUM], &[3]),
    (&[ap::BAUXITE], &[13, 31, 8]),
    (&[ap::LINGOT_ALUMINIUM], &[13]),
    (&[ap::PHOSPHATE], &[15, 20, 9, 8]),
    (&[ap::POTASSE], &[19, 17]),
    (&[ap::GRAPHITE], &[6]),
    (&[ap::BARYTINE], &[56, 38, 16, 8]),
    (&[ap::MAGNESITE], &[12, 6, 8]),
    (&[ap::ZIRCON], &[40, 72, 14, 8]),
    (&[ap::BERYL], &[4, 13, 14, 8]),
    (&[ap::CINABRE], &[80, 16]),
    (&[ap::MERCURE], &[80]),
    (&[ap::BORAX], &[5, 11, 8]),
    (&[items::IO], &[16, 34, 52]),
    (&[items::NORI], &[53, 35]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_les_donne_par_leur_mot() {
        use crate::commands::item_from;
        assert_eq!(item_from("element_or"), Some(objet(79)));
        assert_eq!(item_from("mineral_talc").and_then(crate::apport::mineral).map(|m| m.mot), Some("talc"));
        assert_eq!(item_from("bojarite").and_then(crate::apport::mineral).map(|m| m.mot), Some("bojarite"));
    }

    #[test]
    fn le_tableau_est_entier() {
        assert_eq!(tous().len(), COMBIEN);
        let mut places = std::collections::HashSet::new();
        for (k, e) in tous().iter().enumerate() {
            assert_eq!(e.z as usize, k + 1);
            assert!(e.noms.iter().all(|n| !n.is_empty()), "{:?}", e.noms);
            assert!(e.colonne == 0 || places.insert((e.periode, e.colonne)), "{}", e.symbole);
            assert_eq!(du_symbole(e.symbole), Some(e.z));
        }
        assert_eq!(tous().iter().filter(|e| e.colonne == 0).count(), 30);
        let ou = |s: &str| element(du_symbole(s).unwrap()).map(|e| (e.periode, e.colonne)).unwrap();
        assert_eq!([ou("H"), ou("He"), ou("Fe"), ou("Au"), ou("La"), ou("Lu"), ou("Og")], [(1, 1), (1, 18), (4, 8), (6, 11), (6, 0), (6, 0), (7, 18)]);
    }

    /// Tout ce que la nature a se tire de quelque chose du jeu ; rien d'autre.
    #[test]
    fn chaque_element_naturel_se_trouve() {
        let tire: std::collections::HashSet<u8> = crate::commands::all_items().into_iter().flat_map(extraire).collect();
        for e in tous() {
            assert_eq!(tire.contains(&e.z), e.nature != Nature::Fabrique, "{}", e.noms[0]);
        }
    }
}
