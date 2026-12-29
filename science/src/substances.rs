//! Les substances de la chimie : leur formule, et ce que les tables de thermochimie en disent. Les valeurs sont celles que
//! publient l'USGS (Robie et Hemingway, bulletin 2131) et le NIST (tables JANAF), a quelques pour mille pres : l'enthalpie de
//! formation et l'entropie a 298,15 K, la chaleur molaire, la fusion. Tout le reste s'en calcule : le sens d'une reaction, sa
//! chaleur, la temperature ou un minerai cede son metal (`chimie`).
//!
//! **Une ligne ne change jamais de place** : son rang est ecrit dans les sauvegardes. Les gaz viennent d'abord.
use crate::unites::ZERO;
use std::sync::OnceLock;

/// La constante des gaz (J/mol/K), et la temperature des tables (K).
pub const R: f64 = 8.314_462_618;
pub const T0: f64 = 298.15;

/// Les elements que la table emploie, et leur masse molaire (g/mol).
pub const ELEMENTS: [(&str, f64); 35] = [
    ("H", 1.008), ("C", 12.011), ("N", 14.007), ("O", 15.999), ("F", 18.998), ("Na", 22.990), ("Mg", 24.305), ("Al", 26.982), ("Si", 28.085), ("S", 32.06), ("Cl", 35.45), ("Ca", 40.078), ("Ti", 47.867), ("Cr", 51.996),
    ("Mn", 54.938), ("Fe", 55.845), ("Co", 58.933), ("Ni", 58.693), ("Cu", 63.546), ("Zn", 65.38), ("Ag", 107.868), ("Sn", 118.71), ("W", 183.84), ("Pt", 195.084), ("Au", 196.967), ("Hg", 200.592), ("Pb", 207.2),
    ("Li", 6.94), ("V", 50.942), ("Nb", 92.906), ("Mo", 95.95), ("Sb", 121.760), ("Nd", 144.242), ("Ta", 180.948), ("U", 238.029),
];

/// Avec quoi une substance se melange une fois fondue.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Groupe {
    Gaz,
    /// Le fer et ce qui s'y dissout, le carbone compris.
    Fer,
    /// Les autres metaux.
    Metal,
    /// Les oxydes et les silicates : le laitier.
    Scorie,
    /// Les sulfures : la matte.
    Matte,
    Sel,
    /// Ce qui ne fond pas : le charbon, le bois, les carbonates, qui se defont avant.
    Tas,
}

#[derive(Clone, Copy, Debug)]
pub struct Substance {
    pub mot: &'static str,
    pub nom: &'static str,
    pub formule: &'static str,
    pub groupe: Groupe,
    /// L'enthalpie de formation (J/mol) et l'entropie (J/mol/K) a 298,15 K.
    pub hf: f64,
    pub s: f64,
    /// La chaleur molaire (J/mol/K) : a + b x + c x2 + d / (10 x2), x en milliers de kelvins.
    pub cp: [f64; 4],
    /// kg/m3
    pub densite: f64,
    /// La ou elle fond (K), et ce qu'il y faut (J/mol).
    pub fusion: f64,
    pub h_fusion: f64,
    /// La taille de ses morceaux (m).
    pub grain: f64,
    /// Ce qu'un kilo d'eau en dissout (kg).
    pub soluble: f64,
    pub couleur: [u8; 3],
}

const JAMAIS: f64 = f64::INFINITY;

const fn gaz(mot: &'static str, nom: &'static str, formule: &'static str, hf: f64, s: f64, cp: [f64; 3]) -> Substance {
    Substance { mot, nom, formule, groupe: Groupe::Gaz, hf: hf * 1e3, s, cp: [cp[0], cp[1], cp[2], 0.0], densite: 0.0, fusion: JAMAIS, h_fusion: 0.0, grain: 0.0, soluble: 0.0, couleur: [200; 3] }
}
/// hf (kJ/mol), s (J/mol/K), chaleur [a, b, d], densite, fusion (K), chaleur de fusion (kJ/mol)
#[allow(clippy::too_many_arguments)]
const fn corps(mot: &'static str, nom: &'static str, formule: &'static str, groupe: Groupe, hf: f64, s: f64, cp: [f64; 3], densite: f64, fusion: f64, h_fusion: f64, couleur: [u8; 3]) -> Substance {
    let grain = match groupe {
        Groupe::Fer | Groupe::Metal => 0.004,
        Groupe::Tas => 0.03,
        _ => 0.01,
    };
    Substance { mot, nom, formule, groupe, hf: hf * 1e3, s, cp: [cp[0], cp[1], 0.0, cp[2]], densite, fusion, h_fusion: h_fusion * 1e3, grain, soluble: 0.0, couleur }
}
const fn dissout(s: Substance, soluble: f64) -> Substance {
    Substance { soluble, ..s }
}

/// Les gaz, a leur rang.
pub const N2: usize = 0;
pub const O2: usize = 1;
pub const CO2: usize = 2;
pub const CO: usize = 3;
pub const H2: usize = 4;
pub const SO2: usize = 5;
pub const CH4: usize = 6;
pub const CL2: usize = 7;
pub const ZN_VAPEUR: usize = 8;
pub const HG_VAPEUR: usize = 9;
/// Combien de gaz secs ; la vapeur d'eau vient juste apres (l'eau a ses propres tables, dans `eau`).
pub const NG: usize = 10;
pub const H2O: usize = 10;

use Groupe::*;

pub static SUBSTANCES: &[Substance] = &[
    // L'azote de l'air, avec son argon : 28,15 g/mol.
    gaz("azote", "Azote", "N2", 0.0, 191.61, [27.12, 6.21, -0.93]),
    gaz("oxygene", "Oxygène", "O2", 0.0, 205.15, [26.74, 9.69, -2.004]),
    gaz("co2", "Dioxyde de carbone", "CO2", -393.51, 213.79, [29.25, 32.0, -7.95]),
    gaz("co", "Monoxyde de carbone", "CO", -110.53, 197.66, [26.70, 7.84, -1.51]),
    gaz("hydrogene", "Hydrogène", "H2", 0.0, 130.68, [28.22, 1.75, 0.58]),
    gaz("so2", "Dioxyde de soufre", "SO2", -296.81, 248.22, [33.48, 26.89, -6.98]),
    gaz("methane", "Méthane", "CH4", -74.87, 186.25, [16.30, 68.70, -14.51]),
    gaz("chlore", "Chlore", "Cl2", 0.0, 223.08, [32.75, 5.97, -1.50]),
    gaz("vapeur_zinc", "Vapeur de zinc", "Zn", 130.42, 160.98, [20.79, 0.0, 0.0]),
    gaz("vapeur_mercure", "Vapeur de mercure", "Hg", 61.38, 174.97, [20.79, 0.0, 0.0]),
    gaz("vapeur", "Vapeur d'eau", "H2O", -241.83, 188.83, [29.20, 13.92, -1.52]),
    // Ce qui brule.
    corps("carbone", "Charbon", "C", Tas, 0.0, 5.74, [17.15, 4.27, -8.79], 400.0, JAMAIS, 0.0, [44, 42, 44]),
    corps("bois", "Bois", "C6H10O5", Tas, -963.0, 185.0, [120.0, 280.0, 0.0], 650.0, JAMAIS, 0.0, [150, 112, 68]),
    corps("soufre", "Soufre", "S", Matte, 0.0, 32.05, [14.98, 26.11, 0.0], 2070.0, 388.4, 1.72, [230, 210, 60]),
    // Le fer et ce qui s'y dissout.
    corps("fer", "Fer", "Fe", Fer, 0.0, 27.32, [20.5, 18.9, 0.0], 7874.0, 1811.0, 13.81, [176, 172, 166]),
    corps("carbone_dissous", "Carbone dissous", "C", Fer, 0.0, 5.74, [17.15, 4.27, -8.79], 2200.0, JAMAIS, 0.0, [90, 90, 96]),
    corps("manganese", "Manganèse", "Mn", Fer, 0.0, 32.01, [23.85, 14.14, -1.57], 7440.0, 1519.0, 12.06, [168, 158, 156]),
    corps("nickel", "Nickel", "Ni", Fer, 0.0, 29.87, [21.5, 12.5, 0.0], 8908.0, 1728.0, 17.48, [196, 192, 176]),
    corps("cobalt", "Cobalt", "Co", Fer, 0.0, 30.04, [19.8, 16.7, 0.0], 8900.0, 1768.0, 16.2, [150, 156, 176]),
    corps("chrome", "Chrome", "Cr", Fer, 0.0, 23.62, [24.4, 9.87, -3.7], 7190.0, 2180.0, 21.0, [186, 194, 200]),
    corps("tungstene", "Tungstène", "W", Fer, 0.0, 32.64, [24.0, 3.2, 0.0], 19_300.0, 3687.0, 46.0, [116, 120, 126]),
    corps("titane", "Titane", "Ti", Fer, 0.0, 30.72, [22.1, 10.0, 0.0], 4506.0, 1941.0, 14.15, [160, 158, 156]),
    corps("silicium", "Silicium", "Si", Fer, 0.0, 18.81, [23.93, 2.47, -4.14], 2329.0, 1687.0, 50.21, [92, 98, 118]),
    // Les autres metaux.
    corps("cuivre", "Cuivre", "Cu", Metal, 0.0, 33.15, [22.64, 6.28, 0.0], 8960.0, 1357.8, 13.26, [206, 116, 74]),
    corps("etain", "Étain", "Sn", Metal, 0.0, 51.18, [21.5, 18.1, 0.0], 7287.0, 505.1, 7.03, [212, 214, 208]),
    corps("zinc", "Zinc", "Zn", Metal, 0.0, 41.63, [22.38, 10.04, 0.0], 7140.0, 692.7, 7.32, [170, 180, 190]),
    corps("plomb", "Plomb", "Pb", Metal, 0.0, 64.80, [23.56, 9.75, 0.0], 11_340.0, 600.6, 4.77, [98, 102, 118]),
    corps("argent", "Argent", "Ag", Metal, 0.0, 42.55, [21.3, 8.54, 1.51], 10_490.0, 1234.9, 11.30, [224, 226, 232]),
    corps("or", "Or", "Au", Metal, 0.0, 47.49, [23.68, 5.19, 0.0], 19_300.0, 1337.3, 12.55, [250, 206, 70]),
    corps("platine", "Platine", "Pt", Metal, 0.0, 41.63, [24.27, 5.36, 0.0], 21_450.0, 2041.4, 22.17, [232, 232, 226]),
    corps("aluminium", "Aluminium", "Al", Metal, 0.0, 28.30, [20.67, 12.38, 0.0], 2700.0, 933.5, 10.71, [208, 212, 218]),
    corps("magnesium", "Magnésium", "Mg", Metal, 0.0, 32.67, [22.3, 10.25, -0.43], 1738.0, 923.0, 8.48, [200, 206, 204]),
    corps("mercure", "Mercure", "Hg", Metal, 0.0, 75.90, [27.7, 0.0, 0.0], 13_546.0, 234.3, 2.30, [206, 210, 216]),
    corps("sodium", "Sodium", "Na", Metal, 0.0, 51.46, [24.5, 12.0, 0.0], 968.0, 371.0, 2.60, [214, 214, 206]),
    // Les oxydes.
    corps("hematite", "Hématite", "Fe2O3", Scorie, -826.2, 87.40, [118.0, 22.0, -18.0], 5260.0, 1838.0, 87.0, [132, 52, 40]),
    corps("magnetite", "Magnétite", "Fe3O4", Scorie, -1115.7, 146.14, [167.0, 30.0, -28.0], 5180.0, 1870.0, 138.0, [54, 52, 58]),
    corps("wustite", "Oxyde de fer", "FeO", Scorie, -266.27, 59.05, [50.8, 8.61, -3.31], 5700.0, 1650.0, 24.06, [60, 56, 54]),
    corps("oxyde_cuivre", "Oxyde de cuivre", "CuO", Scorie, -156.1, 42.60, [43.83, 16.77, -5.88], 6310.0, 1500.0, 49.0, [44, 42, 46]),
    corps("cuprite", "Cuprite", "Cu2O", Scorie, -170.6, 92.36, [58.2, 23.97, -1.59], 6000.0, 1508.0, 64.0, [168, 52, 40]),
    corps("cassiterite", "Cassitérite", "SnO2", Scorie, -577.6, 49.04, [73.9, 10.0, -21.6], 6950.0, 1903.0, 47.0, [92, 68, 52]),
    corps("oxyde_zinc", "Oxyde de zinc", "ZnO", Scorie, -350.5, 43.16, [48.99, 5.10, -9.12], 5610.0, 2248.0, 70.0, [230, 228, 214]),
    corps("litharge", "Litharge", "PbO", Scorie, -219.4, 66.32, [41.46, 15.33, 0.0], 9530.0, 1159.0, 25.5, [214, 150, 60]),
    corps("oxyde_argent", "Oxyde d'argent", "Ag2O", Scorie, -31.05, 121.3, [59.3, 40.8, -4.2], 7140.0, 1100.0, 30.0, [56, 50, 48]),
    corps("alumine", "Alumine", "Al2O3", Scorie, -1675.7, 50.92, [106.6, 17.78, -28.5], 3990.0, 2327.0, 111.0, [238, 238, 240]),
    corps("silice", "Silice", "SiO2", Scorie, -910.7, 41.46, [55.0, 12.0, -12.0], 2650.0, 1996.0, 9.6, [222, 214, 200]),
    corps("chaux", "Chaux vive", "CaO", Scorie, -635.1, 38.10, [49.62, 4.52, -6.95], 3340.0, 3200.0, 80.0, [240, 238, 228]),
    corps("magnesie", "Magnésie", "MgO", Scorie, -601.6, 26.95, [48.98, 3.14, -11.44], 3580.0, 3105.0, 77.0, [236, 236, 230]),
    corps("pyrolusite", "Pyrolusite", "MnO2", Scorie, -520.0, 52.80, [69.45, 10.21, -16.23], 5080.0, 1700.0, 60.0, [48, 46, 52]),
    corps("hausmannite", "Hausmannite", "Mn3O4", Scorie, -1384.5, 164.1, [144.9, 45.27, -9.2], 4860.0, 1835.0, 160.0, [84, 60, 50]),
    corps("oxyde_manganese", "Oxyde de manganèse", "MnO", Scorie, -385.2, 59.71, [46.48, 8.12, -3.68], 5430.0, 2115.0, 54.0, [96, 124, 92]),
    corps("oxyde_nickel", "Oxyde de nickel", "NiO", Scorie, -239.3, 37.99, [46.8, 8.46, 0.0], 6670.0, 2228.0, 50.0, [96, 138, 84]),
    corps("oxyde_cobalt", "Oxyde de cobalt", "CoO", Scorie, -237.9, 52.97, [48.28, 8.54, 1.67], 6440.0, 2103.0, 50.0, [62, 66, 80]),
    corps("oxyde_chrome", "Oxyde de chrome", "Cr2O3", Scorie, -1134.7, 81.15, [119.4, 9.2, -15.65], 5220.0, 2603.0, 125.0, [60, 104, 62]),
    corps("oxyde_tungstene", "Oxyde de tungstène", "WO3", Scorie, -842.9, 75.91, [87.65, 16.17, -17.5], 7160.0, 1745.0, 73.0, [214, 204, 80]),
    corps("rutile", "Rutile", "TiO2", Scorie, -944.0, 50.62, [62.86, 11.36, -9.99], 4230.0, 2130.0, 67.0, [130, 60, 48]),
    // Les silicates du laitier.
    corps("fayalite", "Fayalite", "Fe2SiO4", Scorie, -1478.2, 151.0, [152.76, 39.16, -28.03], 4390.0, 1490.0, 92.0, [74, 74, 60]),
    corps("wollastonite", "Wollastonite", "CaSiO3", Scorie, -1634.8, 81.81, [111.46, 15.06, -27.28], 2910.0, 1817.0, 57.3, [214, 216, 206]),
    // Les sulfures.
    corps("pyrite", "Pyrite", "FeS2", Matte, -171.5, 52.93, [74.81, 5.52, -12.76], 5010.0, 1015.0, 60.0, [206, 184, 110]),
    corps("troilite", "Sulfure de fer", "FeS", Matte, -101.0, 60.33, [52.5, 8.0, -4.0], 4830.0, 1461.0, 31.5, [122, 104, 80]),
    corps("chalcopyrite", "Chalcopyrite", "CuFeS2", Matte, -194.9, 124.9, [86.99, 53.56, -5.6], 4200.0, 1223.0, 60.0, [192, 160, 72]),
    corps("covellite", "Covellite", "CuS", Matte, -54.6, 67.40, [44.35, 11.05, 0.0], 4680.0, 780.0, 20.0, [52, 62, 104]),
    corps("chalcocite", "Chalcocite", "Cu2S", Matte, -83.9, 116.2, [82.0, 3.0, 0.0], 5650.0, 1403.0, 12.8, [84, 84, 92]),
    corps("galene", "Galène", "PbS", Matte, -98.3, 91.70, [44.6, 16.4, 0.0], 7600.0, 1391.0, 49.4, [110, 112, 126]),
    corps("blende", "Blende", "ZnS", Matte, -204.1, 58.66, [50.88, 5.19, -5.69], 4090.0, 2100.0, 60.0, [120, 78, 48]),
    corps("argentite", "Argentite", "Ag2S", Matte, -32.0, 142.9, [64.6, 39.96, 0.0], 7230.0, 1103.0, 7.9, [70, 70, 80]),
    corps("millerite", "Millérite", "NiS", Matte, -91.0, 53.0, [44.7, 8.0, 0.0], 5500.0, 1249.0, 30.0, [180, 164, 108]),
    corps("cinabre", "Cinabre", "HgS", Matte, -54.3, 82.5, [43.76, 15.56, 0.0], 8100.0, 1093.0, 26.0, [178, 40, 44]),
    // Ce que la chaleur defait.
    corps("calcaire", "Calcaire", "CaCO3", Tas, -1207.4, 91.71, [104.5, 21.92, -25.94], 2710.0, JAMAIS, 0.0, [216, 210, 196]),
    corps("magnesite", "Magnésite", "MgCO3", Tas, -1113.3, 65.09, [77.91, 57.74, -17.41], 3010.0, JAMAIS, 0.0, [226, 222, 212]),
    corps("siderite", "Sidérite", "FeCO3", Tas, -755.9, 95.47, [48.66, 112.1, 0.0], 3940.0, JAMAIS, 0.0, [156, 122, 82]),
    corps("smithsonite", "Smithsonite", "ZnCO3", Tas, -817.0, 81.19, [38.9, 138.0, 0.0], 4430.0, JAMAIS, 0.0, [170, 196, 190]),
    corps("cerusite", "Cérusite", "PbCO3", Tas, -699.2, 131.0, [51.84, 119.7, 0.0], 6550.0, JAMAIS, 0.0, [226, 224, 216]),
    corps("malachite", "Malachite", "Cu2CO5H2", Tas, -1054.0, 166.3, [100.0, 180.0, 0.0], 4000.0, JAMAIS, 0.0, [30, 132, 88]),
    corps("gibbsite", "Gibbsite", "AlO3H3", Tas, -1293.1, 68.44, [36.19, 190.8, 0.0], 2420.0, JAMAIS, 0.0, [212, 176, 150]),
    corps("goethite", "Goethite", "FeO2H", Tas, -559.5, 60.38, [49.37, 83.68, 0.0], 4270.0, JAMAIS, 0.0, [128, 82, 36]),
    corps("chaux_eteinte", "Chaux éteinte", "CaO2H2", Tas, -986.1, 83.39, [105.3, 11.95, -18.97], 2240.0, JAMAIS, 0.0, [238, 238, 236]),
    corps("gypse", "Gypse", "CaSO6H4", Tas, -2022.6, 194.1, [91.38, 318.0, 0.0], 2320.0, JAMAIS, 0.0, [232, 228, 218]),
    corps("anhydrite", "Anhydrite", "CaSO4", Tas, -1434.4, 107.4, [70.21, 98.74, 0.0], 2960.0, JAMAIS, 0.0, [222, 222, 222]),
    // Les sels et ce qui se dissout.
    dissout(corps("sel", "Sel gemme", "NaCl", Sel, -411.26, 72.11, [45.94, 16.32, 0.0], 2170.0, 1073.8, 28.16, [232, 226, 222]), 0.36),
    dissout(corps("soude", "Soude caustique", "NaOH", Sel, -425.8, 64.43, [56.5, 10.5, 0.0], 2130.0, 596.0, 6.60, [240, 240, 240]), 1.09),
    dissout(corps("sulfate_cuivre", "Sulfate de cuivre", "CuSO4", Tas, -771.4, 109.2, [73.4, 152.8, -12.3], 3600.0, JAMAIS, 0.0, [40, 110, 220]), 0.20),
    dissout(corps("sulfate_zinc", "Sulfate de zinc", "ZnSO4", Tas, -982.8, 110.5, [71.4, 87.0, 0.0], 3540.0, JAMAIS, 0.0, [226, 226, 230]), 0.54),
    dissout(corps("sulfate_fer", "Sulfate de fer", "FeSO4", Tas, -928.4, 107.5, [122.0, 37.8, -29.3], 3650.0, JAMAIS, 0.0, [130, 176, 140]), 0.26),
    dissout(corps("acide_sulfurique", "Acide sulfurique", "H2SO4", Sel, -814.0, 156.9, [111.0, 90.0, 0.0], 1830.0, 283.5, 10.7, [226, 224, 180]), 9.0),
    corps("cryolithe", "Cryolithe", "Na3AlF6", Sel, -3309.5, 238.5, [172.3, 158.5, 0.0], 2970.0, 1285.0, 107.0, [226, 232, 238]),
    dissout(corps("natron", "Natron", "Na2CO3", Sel, -1130.7, 135.0, [84.0, 105.0, 0.0], 2540.0, 1124.0, 29.7, [236, 234, 224]), 0.22),
    corps("silicate_soude", "Silicate de soude", "Na2SiO3", Scorie, -1554.9, 113.9, [130.1, 40.2, -27.1], 2400.0, 1362.0, 51.8, [196, 214, 206]),
    // Les metaux des mines d'aujourd'hui, et ce qu'on en trouve en terre.
    corps("molybdene", "Molybdène", "Mo", Fer, 0.0, 28.66, [23.2, 5.0, -0.6], 10_280.0, 2896.0, 37.5, [142, 146, 152]),
    corps("oxyde_molybdene", "Oxyde de molybdène", "MoO3", Scorie, -745.2, 77.74, [84.0, 24.6, -15.4], 4690.0, 1075.0, 48.7, [214, 218, 190]),
    corps("molybdenite", "Molybdénite", "MoS2", Matte, -271.8, 62.57, [71.7, 7.45, -9.2], 5060.0, 2648.0, 45.0, [96, 104, 118]),
    corps("vanadium", "Vanadium", "V", Fer, 0.0, 28.94, [23.6, 5.8, -0.4], 6110.0, 2183.0, 21.5, [150, 156, 164]),
    corps("oxyde_vanadium", "Oxyde de vanadium", "V2O5", Scorie, -1550.6, 131.0, [194.7, -16.3, -55.3], 3360.0, 943.0, 64.5, [206, 132, 44]),
    corps("trioxyde_vanadium", "Trioxyde de vanadium", "V2O3", Scorie, -1218.8, 98.3, [122.8, 19.9, -22.7], 4870.0, 2213.0, 117.0, [48, 50, 56]),
    corps("niobium", "Niobium", "Nb", Fer, 0.0, 36.40, [23.7, 3.8, -0.2], 8570.0, 2750.0, 30.0, [152, 150, 158]),
    corps("oxyde_niobium", "Oxyde de niobium", "Nb2O5", Scorie, -1899.5, 137.2, [154.4, 21.4, -25.5], 4600.0, 1785.0, 104.0, [226, 224, 214]),
    corps("tantale", "Tantale", "Ta", Fer, 0.0, 41.51, [24.8, 2.5, -0.16], 16_650.0, 3290.0, 36.6, [122, 126, 142]),
    corps("oxyde_tantale", "Oxyde de tantale", "Ta2O5", Scorie, -2046.0, 143.1, [154.8, 27.5, -24.8], 8200.0, 2145.0, 120.0, [232, 230, 224]),
    corps("antimoine", "Antimoine", "Sb", Metal, 0.0, 45.69, [23.1, 7.3, 0.0], 6697.0, 903.8, 19.87, [192, 198, 206]),
    corps("stibine", "Stibine", "Sb2S3", Matte, -174.9, 182.0, [101.8, 60.5, 0.0], 4640.0, 823.0, 47.9, [88, 92, 108]),
    corps("oxyde_antimoine", "Oxyde d'antimoine", "Sb2O3", Scorie, -708.6, 123.0, [92.05, 66.1, 0.0], 5580.0, 929.0, 54.4, [236, 236, 230]),
    corps("lithium", "Lithium", "Li", Metal, 0.0, 29.12, [23.5, 4.6, 0.0], 534.0, 453.7, 3.0, [206, 206, 204]),
    dissout(corps("chlorure_lithium", "Chlorure de lithium", "LiCl", Sel, -408.6, 59.31, [41.4, 23.4, -0.3], 2070.0, 883.0, 19.8, [234, 232, 226]), 0.84),
    corps("uranium", "Uranium", "U", Metal, 0.0, 50.20, [22.0, 19.0, 0.0], 19_050.0, 1408.0, 9.14, [118, 120, 116]),
    corps("uraninite", "Uraninite", "UO2", Scorie, -1085.0, 77.03, [80.3, 6.78, -16.6], 10_970.0, 3120.0, 74.8, [46, 48, 44]),
    corps("neodyme", "Néodyme", "Nd", Metal, 0.0, 71.09, [22.0, 18.0, 0.0], 7010.0, 1297.0, 7.14, [176, 172, 160]),
    corps("oxyde_neodyme", "Oxyde de néodyme", "Nd2O3", Scorie, -1807.9, 158.6, [117.1, 28.1, -12.6], 7240.0, 2593.0, 100.0, [186, 190, 216]),
];

/// Ce qui se calcule une fois pour toutes d'une substance.
#[derive(Clone, Debug)]
pub struct Fiche {
    /// (l'element, combien d'atomes)
    pub atomes: Vec<(usize, f64)>,
    /// kg/mol
    pub molaire: f64,
    /// L'energie de formation a 273,15 K (J/mol) : ce qu'une reaction rend ou prend a la chaleur sensible.
    pub e0: f64,
}

fn lire(formule: &str) -> Vec<(usize, f64)> {
    let mut l: Vec<(usize, f64)> = Vec::new();
    let c: Vec<char> = formule.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let mut j = i + 1;
        while j < c.len() && c[j].is_ascii_lowercase() {
            j += 1;
        }
        let s: String = c[i..j].iter().collect();
        let e = ELEMENTS.iter().position(|e| e.0 == s).unwrap_or_else(|| panic!("{formule} : {s} inconnu"));
        let mut k = j;
        while k < c.len() && c[k].is_ascii_digit() {
            k += 1;
        }
        let n = if k > j { c[j..k].iter().collect::<String>().parse().unwrap() } else { 1.0 };
        match l.iter_mut().find(|x| x.0 == e) {
            Some(x) => x.1 += n,
            None => l.push((e, n)),
        }
        i = k;
    }
    l
}

pub fn fiches() -> &'static [Fiche] {
    static T: OnceLock<Vec<Fiche>> = OnceLock::new();
    T.get_or_init(|| {
        SUBSTANCES.iter().enumerate().map(|(k, s)| {
            let atomes = lire(s.formule);
            let molaire = if k == N2 { 0.028_155 } else { atomes.iter().map(|(e, n)| ELEMENTS[*e].1 * n).sum::<f64>() / 1000.0 };
            let e0 = match k {
                // L'eau compte son energie depuis l'eau liquide a zero degre.
                H2O => -285_830.0 - 75.3 * (T0 - ZERO),
                _ => s.hf - s.monte(ZERO, T0) - if s.groupe == Groupe::Gaz { R * ZERO } else { 0.0 },
            };
            Fiche { atomes, molaire, e0 }
        }).collect()
    })
}

pub fn substance(k: usize) -> &'static Substance {
    &SUBSTANCES[k]
}
pub fn molaire(k: usize) -> f64 {
    fiches()[k].molaire
}
pub fn rang(mot: &str) -> Option<usize> {
    SUBSTANCES.iter().position(|s| s.mot == mot)
}
/// Le rang d'une substance que le noyau nomme lui-meme.
pub fn de(mot: &str) -> usize {
    rang(mot).unwrap_or_else(|| panic!("{mot} n'est pas dans la table"))
}

impl Substance {
    /// Ce que sa chaleur molaire donne d'une temperature a l'autre, sans la fusion (J/mol).
    pub fn monte(&self, de: f64, a: f64) -> f64 {
        let ([p, q, r, s], x, y) = (self.cp, de / 1000.0, a / 1000.0);
        1000.0 * (p * (y - x) + q / 2.0 * (y * y - x * x) + r / 3.0 * (y.powi(3) - x.powi(3)) + 0.1 * s * (1.0 / x - 1.0 / y))
    }
    pub fn cp(&self, t: f64) -> f64 {
        let ([p, q, r, s], x) = (self.cp, t / 1000.0);
        p + q * x + r * x * x + 0.1 * s / (x * x)
    }
    /// L'enthalpie (J/mol) et l'entropie (J/mol/K) de la forme stable a `t`.
    pub fn h(&self, t: f64) -> f64 {
        self.hf + self.monte(T0, t) + if t > self.fusion { self.h_fusion } else { 0.0 }
    }
    pub fn entropie(&self, t: f64) -> f64 {
        let ([p, q, r, s], x, y) = (self.cp, T0 / 1000.0, t / 1000.0);
        self.s + p * (y / x).ln() + q * (y - x) + r / 2.0 * (y * y - x * x) + 0.05 * s * (1.0 / (x * x) - 1.0 / (y * y)) + if t > self.fusion { self.h_fusion / self.fusion } else { 0.0 }
    }
    /// L'enthalpie libre (J/mol).
    pub fn g(&self, t: f64) -> f64 {
        self.h(t) - t * self.entropie(t)
    }
}

/// Ce qu'un creux tient de chaque gaz sec (kg).
pub type Gaz = [f64; NG];

/// L'air sec, au kilo.
pub const AIR: Gaz = [0.7680, 0.2314, 0.0006, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

pub fn air(kg: f64) -> Gaz {
    AIR.map(|x| x * kg)
}
pub fn total(g: &Gaz) -> f64 {
    g.iter().sum()
}

/// Un melange de gaz secs : sa masse, n R (J/K), et sa chaleur a volume constant (J/K) : a + b t + c t2.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Melange {
    pub kg: f64,
    pub nr: f64,
    a: f64,
    b: f64,
    c: f64,
}

impl Melange {
    pub fn de(g: &Gaz) -> Melange {
        static PAR_KILO: OnceLock<[[f64; 4]; NG]> = OnceLock::new();
        let l = PAR_KILO.get_or_init(|| std::array::from_fn(|k| {
            let (s, n) = (&SUBSTANCES[k], 1.0 / molaire(k));
            [n * R, n * (s.cp[0] - R), n * s.cp[1] / 1e3, n * s.cp[2] / 1e6]
        }));
        let mut m = Melange::default();
        for (x, p) in g.iter().zip(l) {
            if *x > 0.0 {
                m.kg += x;
                m.nr += x * p[0];
                m.a += x * p[1];
                m.b += x * p[2];
                m.c += x * p[3];
            }
        }
        m
    }
    pub fn air(kg: f64) -> Melange {
        Melange::de(&air(kg))
    }
    /// Son energie depuis zero degre (J).
    pub fn u(&self, t: f64) -> f64 {
        // Les tables s'arretent la ou l'air se liquefie presque ; plus bas, la droite suffit.
        (t - ZERO) * (self.a + self.b / 2.0 * (t + ZERO) + self.c / 3.0 * (t * t + t * ZERO + ZERO * ZERO))
    }
    pub fn cv(&self, t: f64) -> f64 {
        self.a + self.b * t + self.c * t * t
    }
    /// Sa constante (J/kg/K).
    pub fn r(&self) -> f64 {
        if self.kg > 0.0 { self.nr / self.kg } else { crate::eau::R_AIR }
    }
}

/// L'energie d'une mole de ce gaz sec depuis zero degre (J).
pub fn u_mole(k: usize, t: f64) -> f64 {
    SUBSTANCES[k].monte(ZERO, t) - R * (t - ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pres(x: f64, vrai: f64, a: f64, quoi: &str) {
        assert!((x / vrai - 1.0).abs() < a, "{quoi} : {x} au lieu de {vrai}");
    }

    #[test]
    fn les_formules_et_les_rangs() {
        assert_eq!((rang("vapeur"), rang("azote")), (Some(H2O), Some(N2)));
        for (k, s) in SUBSTANCES.iter().enumerate() {
            assert_eq!(s.groupe == Groupe::Gaz, k <= H2O, "{}", s.mot);
            assert!(SUBSTANCES.iter().filter(|x| x.mot == s.mot).count() == 1, "{}", s.mot);
            assert!(s.cp(300.0) > 5.0 && s.cp(1500.0) > 10.0, "{}", s.mot);
        }
        for (mot, m) in [("hematite", 159.69), ("malachite", 221.11), ("chalcopyrite", 183.52), ("gypse", 172.17), ("cryolithe", 209.94), ("bois", 162.14)] {
            pres(molaire(de(mot)) * 1000.0, m, 1e-3, mot);
        }
    }

    /// Les chaleurs molaires des tables JANAF, a 298 et a 1 500 K (J/mol/K).
    #[test]
    fn les_gaz_suivent_les_tables() {
        for (k, froid, chaud) in [(N2, 29.12, 34.85), (O2, 29.38, 36.56), (CO2, 37.13, 58.38), (CO, 29.14, 35.22), (H2, 28.84, 32.30), (SO2, 39.88, 57.0), (H2O, 33.59, 47.09)] {
            pres(SUBSTANCES[k].cp(298.15), froid, 0.03, SUBSTANCES[k].mot);
            pres(SUBSTANCES[k].cp(1500.0), chaud, 0.03, SUBSTANCES[k].mot);
        }
        // L'air : 287,05 J/kg/K, 718 J/kg/K a volume constant ; a 1 500 K, 924.
        let m = Melange::air(1.0);
        pres(m.r(), 287.05, 1e-3, "la constante de l'air");
        pres(m.cv(293.15), 718.0, 0.012, "la chaleur de l'air");
        pres(m.cv(1500.0), 924.0, 0.015, "la chaleur de l'air chaud");
        pres(m.u(1000.0) - m.u(300.0), 759.0e3 - 214.1e3, 0.01, "l'energie de l'air de 300 a 1 000 K");
    }
}
