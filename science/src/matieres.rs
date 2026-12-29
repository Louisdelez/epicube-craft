//! Les vraies matieres. Valeurs usuelles des tables de physique et de chimie (20 degres, matiere courante) : une vraie
//! piece s'en ecarte de quelques pour cent, bien plus pour le bois, la pierre ou un tissu. **Une ligne ne change jamais de
//! place** : son rang est ecrit dans les plans.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    Metal,
    Isolant,
    /// Un liquide qui conduit par ses ions.
    Electrolyte,
    SemiN,
    SemiP,
    /// Une case dont on a pompe l'air.
    Vide,
}

#[derive(Clone, Copy, Debug)]
pub struct Matiere {
    pub mot: &'static str,
    pub nom: &'static str,
    pub nature: Nature,
    /// kg/m3
    pub densite: f64,
    /// Ohm metre a 20 degres, puis ce qu'elle gagne par kelvin, et par kelvin au carre.
    pub resistivite: f64,
    pub alpha: f64,
    pub beta: f64,
    /// W/m/K
    pub conduction: f64,
    /// J/kg/K
    pub chaleur: f64,
    /// La ou elle fond, bout ou se defait (K).
    pub fusion: f64,
    /// La resistance a la traction (Pa).
    pub traction: f64,
    pub emissivite: f64,
    /// La permeabilite relative, et le champ ou elle sature (T).
    pub mu: f64,
    pub saturation: f64,
    /// Le champ qu'un aimant garde (T), et la temperature ou il le perd (K).
    pub remanence: f64,
    pub curie: f64,
    /// Le potentiel standard (V), les electrons echanges et la masse molaire (kg/mol). Pour un electrolyte : le potentiel de
    /// ce qui s'y reduit.
    pub potentiel: Option<f64>,
    pub electrons: f64,
    pub molaire: f64,
    /// Le pouvoir calorifique (J/kg) et la temperature ou elle prend feu (K).
    pub combustion: f64,
    pub ignition: f64,
    /// Au-dela, l'air la ronge vite (K).
    pub oxydation: f64,
    pub transparente: bool,
    pub couleur: [u8; 3],
}

const JAMAIS: f64 = f64::INFINITY;

const BASE: Matiere = Matiere {
    mot: "", nom: "", nature: Nature::Isolant, densite: 0.0, resistivite: 1e14, alpha: 0.0, beta: 0.0, conduction: 0.0, chaleur: 1000.0, fusion: JAMAIS,
    traction: 0.0, emissivite: 0.9, mu: 1.0, saturation: 0.0, remanence: 0.0, curie: JAMAIS, potentiel: None, electrons: 0.0, molaire: 0.0,
    combustion: 0.0, ignition: JAMAIS, oxydation: JAMAIS, transparente: false, couleur: [128; 3],
};

/// densite, resistivite, alpha, conduction, chaleur, fusion, traction (MPa), couleur
#[allow(clippy::too_many_arguments)]
const fn metal(mot: &'static str, nom: &'static str, densite: f64, resistivite: f64, alpha: f64, conduction: f64, chaleur: f64, fusion: f64, traction: f64, couleur: [u8; 3]) -> Matiere {
    Matiere { mot, nom, nature: Nature::Metal, densite, resistivite, alpha, conduction, chaleur, fusion, traction: traction * 1e6, emissivite: 0.3, couleur, ..BASE }
}

/// potentiel standard, electrons, masse molaire (g/mol)
const fn chimie(m: Matiere, potentiel: f64, electrons: f64, molaire: f64) -> Matiere {
    Matiere { potentiel: Some(potentiel), electrons, molaire: molaire / 1000.0, ..m }
}

const fn fer(m: Matiere, mu: f64, saturation: f64) -> Matiere {
    Matiere { mu, saturation, ..m }
}

const fn aimant(m: Matiere, remanence: f64, curie: f64) -> Matiere {
    Matiere { remanence, curie, ..m }
}

/// densite, conduction, chaleur, fusion, traction (MPa), couleur
#[allow(clippy::too_many_arguments)]
const fn isolant(mot: &'static str, nom: &'static str, densite: f64, conduction: f64, chaleur: f64, fusion: f64, traction: f64, couleur: [u8; 3]) -> Matiere {
    Matiere { mot, nom, densite, conduction, chaleur, fusion, traction: traction * 1e6, couleur, ..BASE }
}

/// pouvoir calorifique (MJ/kg), ignition (K)
const fn brule(m: Matiere, combustion: f64, ignition: f64) -> Matiere {
    Matiere { combustion: combustion * 1e6, ignition, ..m }
}

/// densite, resistivite, chaleur, potentiel de ce qui se reduit, concentration (mol/m3) rangee dans `molaire`
const fn bain(mot: &'static str, nom: &'static str, densite: f64, resistivite: f64, chaleur: f64, reduit: f64, concentration: f64, couleur: [u8; 3]) -> Matiere {
    Matiere { mot, nom, nature: Nature::Electrolyte, densite, resistivite, conduction: 0.6, chaleur, fusion: 373.15, potentiel: Some(reduit), electrons: 2.0, molaire: concentration, transparente: true, couleur, ..BASE }
}

pub static MATIERES: &[Matiere] = &[
    // 0 : l'air, la case vide.
    Matiere { mot: "air", nom: "Air", densite: 1.2, conduction: 0.026, chaleur: 1005.0, transparente: true, ..BASE },
    Matiere { mot: "vide", nom: "Vide", nature: Nature::Vide, resistivite: 1e16, transparente: true, couleur: [40, 44, 60], ..BASE },
    // Les metaux.
    fer(chimie(metal("fer", "Fer", 7874.0, 9.71e-8, 0.0056, 80.4, 449.0, 1811.0, 210.0, [198, 196, 192]), -0.447, 2.0, 55.845), 5000.0, 2.15),
    fer(chimie(metal("acier", "Acier", 7850.0, 1.6e-7, 0.004, 50.0, 490.0, 1700.0, 500.0, [150, 156, 164]), -0.44, 2.0, 55.845), 1000.0, 2.0),
    Matiere { emissivite: 0.2, ..chimie(metal("cuivre", "Cuivre", 8960.0, 1.68e-8, 0.00393, 401.0, 385.0, 1357.8, 210.0, [206, 116, 74]), 0.342, 2.0, 63.546) },
    metal("bronze", "Bronze", 8800.0, 1.5e-7, 0.0008, 60.0, 380.0, 1223.0, 300.0, [176, 128, 66]),
    metal("laiton", "Laiton", 8500.0, 6.4e-8, 0.0016, 115.0, 380.0, 1203.0, 340.0, [214, 180, 84]),
    chimie(metal("or", "Or", 19_300.0, 2.21e-8, 0.0034, 318.0, 129.0, 1337.3, 120.0, [250, 206, 70]), 1.498, 3.0, 196.967),
    chimie(metal("argent", "Argent", 10_490.0, 1.59e-8, 0.0038, 429.0, 235.0, 1234.9, 170.0, [224, 226, 232]), 0.7996, 1.0, 107.868),
    // L'aluminium se couvre d'oxyde : dans un bain, il se tient plus haut que son potentiel standard (-1,66 V).
    chimie(metal("aluminium", "Aluminium", 2700.0, 2.65e-8, 0.00429, 237.0, 897.0, 933.5, 90.0, [208, 212, 218]), -0.75, 3.0, 26.982),
    chimie(metal("zinc", "Zinc", 7140.0, 5.90e-8, 0.0037, 116.0, 388.0, 692.7, 110.0, [170, 180, 190]), -0.7618, 2.0, 65.38),
    fer(chimie(metal("nickel", "Nickel", 8908.0, 6.93e-8, 0.006, 90.9, 444.0, 1728.0, 320.0, [196, 192, 176]), -0.257, 2.0, 58.693), 300.0, 0.6),
    chimie(metal("plomb", "Plomb", 11_340.0, 2.08e-7, 0.0039, 35.3, 129.0, 600.6, 15.0, [98, 102, 118]), -0.1262, 2.0, 207.2),
    chimie(metal("etain", "Étain", 7287.0, 1.09e-7, 0.0045, 66.8, 228.0, 505.1, 14.0, [212, 214, 208]), -0.1375, 2.0, 118.71),
    Matiere { beta: 4.6e-7, oxydation: 900.0, emissivite: 0.33, ..metal("tungstene", "Tungstène", 19_300.0, 5.4e-8, 0.0045, 173.0, 132.0, 3695.0, 980.0, [116, 120, 126]) },
    chimie(metal("titane", "Titane", 4506.0, 4.2e-7, 0.0038, 21.9, 523.0, 1941.0, 434.0, [160, 158, 156]), -0.1, 2.0, 47.867),
    chimie(metal("platine", "Platine", 21_450.0, 1.05e-7, 0.00392, 71.6, 133.0, 2041.4, 165.0, [232, 232, 226]), 1.188, 2.0, 195.084),
    brule(chimie(metal("magnesium", "Magnésium", 1738.0, 4.39e-8, 0.0039, 156.0, 1023.0, 923.0, 165.0, [200, 206, 204]), -2.372, 2.0, 24.305), 24.7, 746.0),
    Matiere { emissivite: 0.7, ..metal("nichrome", "Nichrome", 8400.0, 1.10e-6, 0.00017, 11.3, 450.0, 1673.0, 700.0, [170, 160, 150]) },
    // Le graphite conduit sans se ronger dans les bains : il y prend le potentiel de ce qui s'y reduit.
    brule(Matiere { emissivite: 0.8, ..chimie(metal("graphite", "Graphite", 2200.0, 1.0e-5, -0.0005, 120.0, 709.0, 3900.0, 20.0, [58, 58, 64]), 1.6, 4.0, 12.011) }, 32.8, 973.0),
    // Les aimants.
    aimant(Matiere { resistivite: 1e4, nature: Nature::Isolant, ..metal("ferrite", "Aimant de ferrite", 4900.0, 1e4, 0.0, 4.0, 700.0, 1700.0, 30.0, [70, 66, 72]) }, 0.4, 723.0),
    aimant(metal("alnico", "Aimant alnico", 7300.0, 5e-7, 0.001, 13.0, 460.0, 1573.0, 80.0, [140, 134, 128]), 1.2, 1083.0),
    aimant(metal("neodyme", "Aimant néodyme", 7500.0, 1.4e-6, 0.0, 9.0, 440.0, 1290.0, 80.0, [186, 190, 200]), 1.25, 583.0),
    // Ce qui ne conduit pas.
    brule(isolant("chene", "Chêne", 700.0, 0.17, 2000.0, JAMAIS, 90.0, [168, 130, 78]), 16.0, 573.0),
    brule(isolant("pin", "Pin", 500.0, 0.12, 2000.0, JAMAIS, 80.0, [212, 176, 116]), 16.0, 553.0),
    Matiere { transparente: true, ..isolant("verre", "Verre", 2500.0, 1.0, 840.0, 1000.0, 33.0, [200, 226, 232]) },
    isolant("porcelaine", "Porcelaine", 2400.0, 1.5, 1000.0, 2000.0, 40.0, [240, 238, 230]),
    isolant("brique", "Brique", 1900.0, 0.72, 840.0, 1900.0, 2.8, [164, 84, 64]),
    isolant("granite", "Granite", 2650.0, 2.8, 790.0, 1500.0, 8.0, [150, 140, 136]),
    brule(isolant("caoutchouc", "Caoutchouc", 930.0, 0.16, 1900.0, 453.0, 20.0, [44, 42, 44]), 40.0, 620.0),
    brule(isolant("coton", "Toile de coton", 500.0, 0.04, 1300.0, JAMAIS, 60.0, [236, 230, 214]), 17.0, 680.0),
    brule(isolant("papier", "Papier", 800.0, 0.05, 1400.0, JAMAIS, 40.0, [238, 234, 220]), 16.0, 506.0),
    brule(isolant("cuir", "Cuir", 860.0, 0.14, 1500.0, JAMAIS, 25.0, [132, 84, 52]), 18.0, 600.0),
    brule(isolant("charbon", "Charbon", 1350.0, 0.25, 1300.0, JAMAIS, 2.0, [34, 32, 34]), 27.0, 700.0),
    brule(isolant("charbon_bois", "Charbon de bois", 400.0, 0.1, 1000.0, JAMAIS, 1.0, [50, 46, 44]), 30.0, 620.0),
    brule(isolant("cire", "Cire", 900.0, 0.25, 2200.0, 335.0, 1.0, [240, 214, 140]), 42.0, 500.0),
    Matiere { transparente: true, ..isolant("glace", "Glace", 917.0, 2.2, 2100.0, 273.15, 1.0, [172, 206, 244]) },
    // Les bains. L'eau salee reduit l'oxygene dissous : au vrai, un couple zinc-cuivre y donne trois quarts de volt.
    bain("eau", "Eau douce", 998.0, 20.0, 4184.0, 0.0, 5.0, [70, 120, 210]),
    bain("eau_salee", "Eau salée", 1025.0, 0.21, 3990.0, 0.0, 60.0, [64, 140, 190]),
    bain("acide", "Acide sulfurique dilué", 1220.0, 0.014, 3000.0, 0.0, 3000.0, [214, 220, 130]),
    bain("sulfate_cuivre", "Sulfate de cuivre", 1150.0, 0.22, 3600.0, 0.342, 1000.0, [40, 110, 220]),
    // Le silicium dope.
    Matiere { nature: Nature::SemiN, ..metal("silicium_n", "Silicium dopé N", 2329.0, 1e-4, 0.0, 148.0, 705.0, 1687.0, 60.0, [92, 98, 128]) },
    Matiere { nature: Nature::SemiP, ..metal("silicium_p", "Silicium dopé P", 2329.0, 1e-4, 0.0, 148.0, 705.0, 1687.0, 60.0, [128, 92, 108]) },
    // La fonte : du fer et quatre pour cent de carbone. Elle fond trois cents degres plus tot que lui, et casse net.
    fer(chimie(metal("fonte", "Fonte", 7200.0, 1.0e-6, 0.001, 52.0, 460.0, 1427.0, 200.0, [104, 106, 112]), -0.44, 2.0, 55.845), 500.0, 1.5),
];

pub fn matiere(k: u8) -> &'static Matiere {
    MATIERES.get(k as usize).unwrap_or(&MATIERES[0])
}

pub fn rang(mot: &str) -> Option<u8> {
    MATIERES.iter().position(|m| m.mot == mot).map(|k| k as u8)
}

impl Matiere {
    /// La resistivite a cette temperature.
    pub fn rho(&self, t: f64) -> f64 {
        let d = t - crate::unites::T20;
        self.resistivite * (1.0 + self.alpha * d + self.beta * d.max(0.0) * d).max(0.05)
    }

    /// Le courant y passe-t-il, a l'echelle d'une machine ?
    pub fn conduit(&self) -> bool {
        self.resistivite < 1e3 && !matches!(self.nature, Nature::Vide)
    }

    pub fn electrode(&self) -> bool {
        self.nature == Nature::Metal && self.potentiel.is_some()
    }
}

/// La resistance de surface d'une electrode dans son bain (ohm m2) : les bulles et la lenteur de la reaction.
pub fn polarisation(bain: &Matiere) -> f64 {
    match bain.mot {
        "sulfate_cuivre" => 0.0005,
        "acide" => 0.002,
        _ => 0.01,
    }
}

/// Les lumens que donne un watt rayonne par un corps a cette temperature (corps noir, oeil de jour).
pub fn lumens_par_watt(t: f64) -> f64 {
    const TABLE: [(f64, f64); 10] = [(1000.0, 0.0003), (1500.0, 0.08), (2000.0, 1.6), (2400.0, 6.4), (2700.0, 12.5), (3000.0, 21.0), (3500.0, 37.5), (4000.0, 54.0), (5000.0, 79.0), (6500.0, 95.0)];
    if t <= TABLE[0].0 {
        return 0.0;
    }
    for w in TABLE.windows(2) {
        if t <= w[1].0 {
            let k = (t - w[0].0) / (w[1].0 - w[0].0);
            return (w[0].1.ln() * (1.0 - k) + w[1].1.ln() * k).exp();
        }
    }
    95.0
}

/// La couleur dont rougeoie un corps chaud, et sa force de 0 a 1.
pub fn rougeoiement(t: f64) -> ([u8; 3], f64) {
    let force = ((t - 780.0) / 900.0).clamp(0.0, 1.0);
    let k = (t / 100.0).max(10.0);
    let v = (99.47 * k.ln() - 161.12).clamp(0.0, 255.0);
    let b = if k <= 19.0 { 0.0 } else { (138.52 * (k - 10.0).ln() - 305.04).clamp(0.0, 255.0) };
    ([255, v as u8, b as u8], force)
}
