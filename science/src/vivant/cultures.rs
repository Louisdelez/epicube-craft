//! Les plantes que l'on cultive, et leurs vrais nombres : la chaleur qu'il leur faut, la lumiere dont elles font de la matiere
//! (Kiniry 1989, Sinclair et Muchow 1999), l'eau qu'elles boivent (FAO 56, tableaux 12, 17 et 22), l'azote qu'il leur faut
//! (la dilution de Greenwood et de Justes) et la part qui s'en recolte. **Une ligne ne change jamais de place.**

/// Quand la part que l'on recolte se remplit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Organe {
    /// Apres la fleur : un grain, une gousse, un fruit.
    Grain,
    /// Sous terre, ou dans une pomme de feuilles, bien avant la fin : un tubercule, une racine, un chou.
    Reserve,
    /// Toute la plante, coupee : une fibre, un feuillage.
    Tout,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Culture {
    pub mot: &'static str,
    pub nom: &'static str,
    /// Le mais, la canne : ils tirent plus de la meme lumiere quand il fait chaud, et boivent moins.
    pub c4: bool,
    /// Ou elle ne pousse plus, ou elle pousse le mieux, ou elle cesse (degres), et le froid qui la tue.
    pub t: [f64; 3],
    pub gel: f64,
    /// La chaleur a recevoir (degres-jours) : du semis a la levee, de la levee a la fleur, de la fleur a la maturite.
    pub somme: [f64; 3],
    /// Les jours de froid qu'il lui faut avant de fleurir.
    pub hiver: f64,
    /// Un gramme de matiere seche par megajoule de lumiere utile retenue.
    pub rendement: f64,
    /// Ce qu'une feuille fait d'ombre (m2/g), et combien les feuilles se croisent.
    pub feuille: f64,
    pub ombre: f64,
    /// Ce qu'elle boit au plus, au regard d'une pelouse ; la part de la reserve qu'elle prend sans peine ; ses racines (m).
    pub boit: f64,
    pub aise: f64,
    pub racine: f64,
    /// L'azote qu'il lui faut (% de sa masse a une tonne par hectare), et comme il se dilue quand elle grandit.
    pub azote: [f64; 2],
    /// Elle tire son azote de l'air, avec les bacteries de ses racines.
    pub fixe: bool,
    pub organe: Organe,
    /// La part de la recolte dans la plante au plus, son eau quand on la cueille, et son azote (part de la matiere seche).
    pub indice: f64,
    pub eau: f64,
    pub grain_n: f64,
    /// Ce que l'on seme (g/m2 de matiere seche).
    pub semis: f64,
    /// Elle vit les pieds dans l'eau.
    pub noyee: bool,
    /// L'acidite ou elle ne vient plus, et celle d'ou elle vient bien.
    pub acide: [f64; 2],
    /// Ce qu'elle perd sans une abeille.
    pub abeille: f64,
}

const BLE: Culture = Culture {
    mot: "ble", nom: "Blé d'hiver", c4: false, t: [0.0, 21.0, 35.0], gel: -18.0, somme: [130.0, 1530.0, 830.0], hiver: 45.0, rendement: 2.6, feuille: 0.021, ombre: 0.5, boit: 1.10, aise: 0.55, racine: 1.5,
    azote: [5.35, 0.442], fixe: false, organe: Organe::Grain, indice: 0.48, eau: 0.14, grain_n: 0.020, semis: 15.0, noyee: false, acide: [4.5, 6.0], abeille: 0.0,
};
const RACINE: Culture = Culture { organe: Organe::Reserve, hiver: 0.0, indice: 0.75, grain_n: 0.014, eau: 0.88, racine: 0.6, aise: 0.35, gel: -3.0, semis: 0.6, ..BLE };
const LEGUMINEUSE: Culture = Culture {
    mot: "", nom: "", t: [8.0, 26.0, 38.0], gel: -1.5, somme: [80.0, 600.0, 750.0], hiver: 0.0, rendement: 1.8, feuille: 0.025, ombre: 0.6, boit: 1.10, aise: 0.5, racine: 1.2, azote: [5.0, 0.33], fixe: true, indice: 0.42, eau: 0.13,
    grain_n: 0.060, semis: 7.0, acide: [4.8, 6.0], ..BLE
};
const FRUIT: Culture = Culture { t: [9.0, 26.0, 37.0], gel: -0.5, somme: [90.0, 500.0, 850.0], hiver: 0.0, rendement: 2.3, feuille: 0.022, ombre: 0.6, boit: 1.05, aise: 0.4, racine: 0.8, indice: 0.55, eau: 0.92, grain_n: 0.025, semis: 0.5, ..BLE };
const ARBRISSEAU: Culture = Culture { organe: Organe::Grain, t: [4.0, 22.0, 34.0], gel: -25.0, somme: [0.0, 700.0, 1100.0], hiver: 0.0, rendement: 1.6, feuille: 0.012, boit: 0.85, racine: 0.8, indice: 0.30, eau: 0.85, grain_n: 0.008, semis: 60.0, abeille: 0.6, ..BLE };

pub static CULTURES: &[Culture] = &[
    BLE,
    Culture { mot: "ble_printemps", nom: "Blé de printemps", hiver: 0.0, gel: -8.0, somme: [120.0, 900.0, 780.0], ..BLE },
    Culture { mot: "seigle", nom: "Seigle", gel: -30.0, somme: [110.0, 1300.0, 800.0], rendement: 2.6, indice: 0.40, grain_n: 0.017, acide: [4.0, 5.3], ..BLE },
    Culture { mot: "orge", nom: "Orge", gel: -8.0, hiver: 0.0, somme: [110.0, 850.0, 700.0], rendement: 2.6, indice: 0.50, grain_n: 0.017, acide: [5.0, 6.3], ..BLE },
    Culture { mot: "epeautre", nom: "Épeautre", gel: -22.0, somme: [130.0, 1450.0, 850.0], rendement: 2.6, indice: 0.38, grain_n: 0.024, ..BLE },
    Culture {
        mot: "riz", nom: "Riz", t: [10.0, 29.0, 40.0], gel: 0.5, somme: [90.0, 1150.0, 480.0], hiver: 0.0, rendement: 2.5, feuille: 0.025, ombre: 0.5, boit: 1.15, aise: 0.2, racine: 0.5, azote: [5.2, 0.52], indice: 0.48, grain_n: 0.013,
        semis: 6.0, noyee: true, acide: [4.2, 5.3], ..BLE
    },
    Culture {
        mot: "mais", nom: "Maïs", c4: true, t: [8.0, 30.0, 42.0], gel: -1.0, somme: [70.0, 800.0, 830.0], hiver: 0.0, rendement: 3.6, feuille: 0.018, ombre: 0.6, boit: 1.15, racine: 1.4, azote: [3.4, 0.37], indice: 0.52, eau: 0.15, grain_n: 0.014,
        semis: 2.5, acide: [4.8, 5.8], ..BLE
    },
    Culture { mot: "soja", nom: "Soja", ..LEGUMINEUSE },
    Culture { mot: "haricot", nom: "Haricot", somme: [70.0, 480.0, 600.0], rendement: 1.7, racine: 0.6, aise: 0.45, grain_n: 0.038, acide: [5.0, 6.0], gel: -0.5, semis: 6.0, ..LEGUMINEUSE },
    Culture { mot: "arachide", nom: "Arachide", t: [11.0, 29.0, 40.0], somme: [90.0, 550.0, 1100.0], grain_n: 0.045, indice: 0.40, eau: 0.09, ..LEGUMINEUSE },
    Culture {
        mot: "pomme_de_terre", nom: "Pomme de terre", t: [3.0, 18.0, 30.0], gel: -1.5, somme: [170.0, 350.0, 1150.0], rendement: 2.8, feuille: 0.030, ombre: 0.8, azote: [4.6, 0.42], eau: 0.78, indice: 0.78, semis: 12.0, racine: 0.6, boit: 1.10, acide: [4.3, 5.2], ..RACINE
    },
    Culture { mot: "patate_douce", nom: "Patate douce", t: [12.0, 28.0, 38.0], gel: 0.0, somme: [100.0, 450.0, 1500.0], rendement: 2.4, ombre: 0.7, azote: [4.0, 0.40], eau: 0.72, indice: 0.65, semis: 6.0, racine: 1.4, aise: 0.65, acide: [4.3, 5.4], ..RACINE },
    Culture { mot: "topinambour", nom: "Topinambour", t: [5.0, 24.0, 36.0], gel: -4.0, somme: [150.0, 900.0, 1300.0], rendement: 2.8, azote: [4.6, 0.42], eau: 0.79, indice: 0.65, semis: 12.0, racine: 1.4, ..RACINE },
    Culture { mot: "betterave", nom: "Betterave", t: [3.0, 22.0, 34.0], gel: -5.0, somme: [120.0, 700.0, 1500.0], rendement: 3.2, ombre: 0.65, eau: 0.77, indice: 0.72, racine: 1.5, aise: 0.55, grain_n: 0.008, acide: [5.3, 6.4], ..RACINE },
    Culture { mot: "carotte", nom: "Carotte", t: [4.0, 20.0, 32.0], somme: [130.0, 500.0, 900.0], rendement: 2.6, indice: 0.70, ..RACINE },
    Culture { mot: "daikon", nom: "Daikon", t: [4.0, 20.0, 32.0], somme: [70.0, 350.0, 550.0], rendement: 2.6, eau: 0.94, indice: 0.65, ..RACINE },
    Culture { mot: "navet", nom: "Navet", t: [3.0, 18.0, 30.0], somme: [60.0, 280.0, 480.0], rendement: 2.6, eau: 0.92, indice: 0.60, ..RACINE },
    Culture { mot: "oignon", nom: "Oignon", t: [5.0, 21.0, 33.0], somme: [140.0, 700.0, 700.0], rendement: 2.2, feuille: 0.015, eau: 0.89, racine: 0.4, aise: 0.30, ..RACINE },
    Culture { mot: "poireau", nom: "Poireau", t: [3.0, 18.0, 30.0], gel: -12.0, somme: [150.0, 800.0, 900.0], rendement: 2.3, feuille: 0.014, eau: 0.86, indice: 0.65, racine: 0.4, aise: 0.30, ..RACINE },
    Culture { mot: "chou", nom: "Chou", t: [2.0, 18.0, 30.0], gel: -7.0, somme: [60.0, 600.0, 700.0], rendement: 2.7, feuille: 0.018, eau: 0.92, indice: 0.60, grain_n: 0.026, aise: 0.45, ..RACINE },
    Culture { mot: "tomate", nom: "Tomate", semis: 1.5, ..FRUIT },
    Culture { mot: "piment", nom: "Piment", t: [11.0, 26.0, 37.0], rendement: 2.0, eau: 0.90, indice: 0.45, semis: 1.0, aise: 0.30, ..FRUIT },
    Culture { mot: "gombo", nom: "Gombo", t: [13.0, 29.0, 40.0], rendement: 2.1, eau: 0.90, indice: 0.40, ..FRUIT },
    Culture { mot: "courge", nom: "Courge", t: [8.0, 26.0, 38.0], abeille: 0.95, indice: 0.60, eau: 0.90, racine: 1.4, ..FRUIT },
    Culture { mot: "pasteque", nom: "Pastèque", t: [11.0, 29.0, 40.0], abeille: 0.95, indice: 0.60, eau: 0.92, racine: 1.4, ..FRUIT },
    Culture { mot: "tournesol", nom: "Tournesol", t: [6.0, 26.0, 38.0], gel: -3.0, somme: [90.0, 800.0, 750.0], rendement: 2.3, ombre: 0.8, boit: 1.05, aise: 0.45, racine: 1.5, indice: 0.38, eau: 0.08, grain_n: 0.028, semis: 0.4, abeille: 0.25, ..FRUIT },
    Culture { mot: "coton", nom: "Coton", t: [12.0, 30.0, 40.0], somme: [60.0, 750.0, 900.0], rendement: 1.9, boit: 1.12, aise: 0.65, racine: 1.4, indice: 0.35, eau: 0.08, grain_n: 0.023, semis: 1.5, abeille: 0.15, ..FRUIT },
    Culture { mot: "lin", nom: "Lin", t: [2.0, 20.0, 32.0], gel: -5.0, hiver: 0.0, somme: [80.0, 650.0, 400.0], rendement: 2.2, organe: Organe::Tout, indice: 0.80, eau: 0.14, grain_n: 0.008, semis: 10.0, racine: 0.8, aise: 0.5, ..BLE },
    Culture { mot: "vigne", nom: "Vigne", t: [9.0, 25.0, 37.0], gel: -20.0, somme: [0.0, 450.0, 1200.0], hiver: 30.0, boit: 0.70, aise: 0.45, racine: 1.4, indice: 0.45, eau: 0.80, abeille: 0.0, ..ARBRISSEAU },
    Culture { mot: "safran", nom: "Crocus à safran", t: [2.0, 17.0, 28.0], gel: -15.0, somme: [0.0, 500.0, 600.0], hiver: 0.0, rendement: 1.2, organe: Organe::Grain, indice: 0.010, eau: 0.10, semis: 80.0, racine: 0.3, ..BLE },
    Culture { mot: "gentiane", nom: "Gentiane jaune", t: [0.0, 15.0, 26.0], gel: -30.0, somme: [100.0, 500.0, 700.0], hiver: 40.0, rendement: 1.2, eau: 0.75, indice: 0.55, semis: 20.0, ..RACINE },
    Culture { mot: "the", nom: "Thé", t: [11.0, 24.0, 35.0], gel: -10.0, organe: Organe::Tout, indice: 0.18, eau: 0.76, grain_n: 0.045, somme: [0.0, 350.0, 350.0], acide: [3.2, 4.3], abeille: 0.0, ..ARBRISSEAU },
    Culture { mot: "airelle", nom: "Airelle", t: [2.0, 17.0, 28.0], gel: -35.0, somme: [0.0, 400.0, 650.0], rendement: 1.0, acide: [3.0, 3.8], ..ARBRISSEAU },
    Culture { mot: "canne", nom: "Canne à sucre", c4: true, t: [13.0, 31.0, 42.0], gel: -1.0, somme: [150.0, 1800.0, 2600.0], hiver: 0.0, rendement: 3.6, feuille: 0.011, ombre: 0.5, boit: 1.20, aise: 0.65, racine: 1.4, azote: [3.4, 0.45], organe: Organe::Tout, indice: 0.75, eau: 0.72, grain_n: 0.002, semis: 40.0, acide: [4.3, 5.5], ..BLE },
];

/// Le rang d'une culture.
pub fn culture(mot: &str) -> Option<u8> {
    CULTURES.iter().position(|c| c.mot == mot).map(|k| k as u8)
}
