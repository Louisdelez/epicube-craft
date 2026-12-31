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

/// Un semi-conducteur dope : ce qui fait ses jonctions (valeurs a 300 K).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Semi {
    /// Dope N (des electrons libres) ou P (des trous).
    pub n: bool,
    /// Les atomes dopants (1/m3).
    pub dopage: f64,
    /// Les porteurs minoritaires : leur diffusion (m2/s) et leur vie (s).
    pub diffusion: f64,
    pub vie: f64,
    /// La bande interdite (eV), les porteurs du materiau pur (1/m3) et ce que le dopage fort y ajoute (leur carre).
    pub bande: f64,
    pub ni: f64,
    pub serre: f64,
    pub epsilon: f64,
    /// La barriere d'un metal quelconque pose dessus, quand il est peu dope (eV).
    pub barriere: f64,
    /// La mobilite des electrons (N) ou des trous (P) sous une grille (m2/V/s).
    pub sous_grille: f64,
}

/// Un solide qui porte son propre oxygene : il brule de surface, sans air, et ses gaz poussent (Sutton).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Propulsif {
    /// La surface recule de `a` fois la pression (Pa) a la puissance `n` (m/s).
    pub a: f64,
    pub n: f64,
    /// La vitesse caracteristique de ses gaz (m/s), leur gamma, et leur chaleur (K).
    pub cstar: f64,
    pub gamma: f64,
    pub flamme: f64,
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
    /// La permittivite relative d'un isolant, et le champ qui le perce (V/m).
    pub epsilon: f64,
    pub claquage: f64,
    /// Ce qu'il faut a un electron pour quitter ce metal (eV).
    pub sortie: f64,
    pub semi: Option<Semi>,
    pub propulse: Option<Propulsif>,
    pub couleur: [u8; 3],
}

const JAMAIS: f64 = f64::INFINITY;

const BASE: Matiere = Matiere {
    mot: "", nom: "", nature: Nature::Isolant, densite: 0.0, resistivite: 1e14, alpha: 0.0, beta: 0.0, conduction: 0.0, chaleur: 1000.0, fusion: JAMAIS,
    traction: 0.0, emissivite: 0.9, mu: 1.0, saturation: 0.0, remanence: 0.0, curie: JAMAIS, potentiel: None, electrons: 0.0, molaire: 0.0,
    combustion: 0.0, ignition: JAMAIS, oxydation: JAMAIS, transparente: false, epsilon: 4.0, claquage: 1e7, sortie: 4.5, semi: None, propulse: None, couleur: [128; 3],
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

/// permittivite relative, champ de claquage (MV/m)
const fn dielectrique(m: Matiere, epsilon: f64, claquage: f64) -> Matiere {
    Matiere { epsilon, claquage: claquage * 1e6, ..m }
}

/// travail de sortie (eV)
const fn sortie(m: Matiere, sortie: f64) -> Matiere {
    Matiere { sortie, ..m }
}

/// Du silicium ou du germanium dope : dopage (1/m3), diffusion et vie des minoritaires, ce que le dopage fort serre.
#[allow(clippy::too_many_arguments)]
const fn dope(mot: &'static str, nom: &'static str, silicium: bool, n: bool, resistivite: f64, alpha: f64, dopage: f64, diffusion: f64, vie: f64, serre: f64, couleur: [u8; 3]) -> Matiere {
    let nature = if n { Nature::SemiN } else { Nature::SemiP };
    let base = if silicium { metal(mot, nom, 2329.0, resistivite, alpha, 148.0, 705.0, 1687.0, 60.0, couleur) } else { metal(mot, nom, 5323.0, resistivite, alpha, 60.0, 320.0, 1211.4, 60.0, couleur) };
    let semi = if silicium {
        Semi { n, dopage, diffusion, vie, bande: 1.12, ni: 1.0e16, serre, epsilon: 11.7, barriere: if n { 0.65 } else { 0.5 }, sous_grille: if n { 0.022 } else { 0.06 } }
    } else {
        Semi { n, dopage, diffusion, vie, bande: 0.66, ni: 2.4e19, serre, epsilon: 16.0, barriere: if n { 0.5 } else { 0.15 }, sous_grille: 0.05 }
    };
    Matiere { nature, semi: Some(semi), ..base }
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
    Matiere { mot: "air", nom: "Air", epsilon: 1.0, claquage: 3e6, densite: 1.2, conduction: 0.026, chaleur: 1005.0, transparente: true, ..BASE },
    Matiere { mot: "vide", nom: "Vide", nature: Nature::Vide, epsilon: 1.0, claquage: 3e7, resistivite: 1e16, transparente: true, couleur: [40, 44, 60], ..BASE },
    // Les metaux.
    fer(chimie(metal("fer", "Fer", 7874.0, 9.71e-8, 0.0056, 80.4, 449.0, 1811.0, 210.0, [198, 196, 192]), -0.447, 2.0, 55.845), 5000.0, 2.15),
    fer(chimie(metal("acier", "Acier", 7850.0, 1.6e-7, 0.004, 50.0, 490.0, 1700.0, 500.0, [150, 156, 164]), -0.44, 2.0, 55.845), 1000.0, 2.0),
    sortie(Matiere { emissivite: 0.2, ..chimie(metal("cuivre", "Cuivre", 8960.0, 1.68e-8, 0.00393, 401.0, 385.0, 1357.8, 210.0, [206, 116, 74]), 0.342, 2.0, 63.546) }, 4.65),
    metal("bronze", "Bronze", 8800.0, 1.5e-7, 0.0008, 60.0, 380.0, 1223.0, 300.0, [176, 128, 66]),
    metal("laiton", "Laiton", 8500.0, 6.4e-8, 0.0016, 115.0, 380.0, 1203.0, 340.0, [214, 180, 84]),
    sortie(chimie(metal("or", "Or", 19_300.0, 2.21e-8, 0.0034, 318.0, 129.0, 1337.3, 120.0, [250, 206, 70]), 1.498, 3.0, 196.967), 5.1),
    sortie(chimie(metal("argent", "Argent", 10_490.0, 1.59e-8, 0.0038, 429.0, 235.0, 1234.9, 170.0, [224, 226, 232]), 0.7996, 1.0, 107.868), 4.26),
    // L'aluminium se couvre d'oxyde : dans un bain, il se tient plus haut que son potentiel standard (-1,66 V).
    sortie(chimie(metal("aluminium", "Aluminium", 2700.0, 2.65e-8, 0.00429, 237.0, 897.0, 933.5, 90.0, [208, 212, 218]), -0.75, 3.0, 26.982), 4.08),
    sortie(chimie(metal("zinc", "Zinc", 7140.0, 5.90e-8, 0.0037, 116.0, 388.0, 692.7, 110.0, [170, 180, 190]), -0.7618, 2.0, 65.38), 4.33),
    sortie(fer(chimie(metal("nickel", "Nickel", 8908.0, 6.93e-8, 0.006, 90.9, 444.0, 1728.0, 320.0, [196, 192, 176]), -0.257, 2.0, 58.693), 300.0, 0.6), 5.15),
    sortie(chimie(metal("plomb", "Plomb", 11_340.0, 2.08e-7, 0.0039, 35.3, 129.0, 600.6, 15.0, [98, 102, 118]), -0.1262, 2.0, 207.2), 4.25),
    sortie(chimie(metal("etain", "Étain", 7287.0, 1.09e-7, 0.0045, 66.8, 228.0, 505.1, 14.0, [212, 214, 208]), -0.1375, 2.0, 118.71), 4.42),
    sortie(Matiere { beta: 4.6e-7, oxydation: 900.0, emissivite: 0.33, ..metal("tungstene", "Tungstène", 19_300.0, 5.4e-8, 0.0045, 173.0, 132.0, 3695.0, 980.0, [116, 120, 126]) }, 4.55),
    sortie(chimie(metal("titane", "Titane", 4506.0, 4.2e-7, 0.0038, 21.9, 523.0, 1941.0, 434.0, [160, 158, 156]), -0.1, 2.0, 47.867), 4.33),
    sortie(chimie(metal("platine", "Platine", 21_450.0, 1.05e-7, 0.00392, 71.6, 133.0, 2041.4, 165.0, [232, 232, 226]), 1.188, 2.0, 195.084), 5.65),
    sortie(brule(chimie(metal("magnesium", "Magnésium", 1738.0, 4.39e-8, 0.0039, 156.0, 1023.0, 923.0, 165.0, [200, 206, 204]), -2.372, 2.0, 24.305), 24.7, 746.0), 3.66),
    Matiere { emissivite: 0.7, ..metal("nichrome", "Nichrome", 8400.0, 1.10e-6, 0.00017, 11.3, 450.0, 1673.0, 700.0, [170, 160, 150]) },
    // Le graphite conduit sans se ronger dans les bains : il y prend le potentiel de ce qui s'y reduit.
    sortie(brule(Matiere { emissivite: 0.8, ..chimie(metal("graphite", "Graphite", 2200.0, 1.0e-5, -0.0005, 120.0, 709.0, 3900.0, 20.0, [58, 58, 64]), 1.6, 4.0, 12.011) }, 32.8, 973.0), 4.6),
    // Les aimants.
    aimant(Matiere { resistivite: 1e4, nature: Nature::Isolant, ..metal("ferrite", "Aimant de ferrite", 4900.0, 1e4, 0.0, 4.0, 700.0, 1700.0, 30.0, [70, 66, 72]) }, 0.4, 723.0),
    aimant(metal("alnico", "Aimant alnico", 7300.0, 5e-7, 0.001, 13.0, 460.0, 1573.0, 80.0, [140, 134, 128]), 1.2, 1083.0),
    aimant(metal("neodyme", "Aimant néodyme", 7500.0, 1.4e-6, 0.0, 9.0, 440.0, 1290.0, 80.0, [186, 190, 200]), 1.25, 583.0),
    // Ce qui ne conduit pas.
    dielectrique(brule(isolant("chene", "Chêne", 700.0, 0.17, 2000.0, JAMAIS, 90.0, [168, 130, 78]), 16.0, 573.0), 3.0, 3.0),
    dielectrique(brule(isolant("pin", "Pin", 500.0, 0.12, 2000.0, JAMAIS, 80.0, [212, 176, 116]), 16.0, 553.0), 2.5, 3.0),
    dielectrique(Matiere { transparente: true, ..isolant("verre", "Verre", 2500.0, 1.0, 840.0, 1000.0, 33.0, [200, 226, 232]) }, 7.0, 30.0),
    dielectrique(isolant("porcelaine", "Porcelaine", 2400.0, 1.5, 1000.0, 2000.0, 40.0, [240, 238, 230]), 6.0, 12.0),
    dielectrique(isolant("brique", "Brique", 1900.0, 0.72, 840.0, 1900.0, 2.8, [164, 84, 64]), 4.5, 3.0),
    dielectrique(isolant("granite", "Granite", 2650.0, 2.8, 790.0, 1500.0, 8.0, [150, 140, 136]), 6.0, 5.0),
    dielectrique(brule(isolant("caoutchouc", "Caoutchouc", 930.0, 0.16, 1900.0, 453.0, 20.0, [44, 42, 44]), 40.0, 620.0), 3.0, 20.0),
    dielectrique(brule(isolant("coton", "Toile de coton", 500.0, 0.04, 1300.0, JAMAIS, 60.0, [236, 230, 214]), 17.0, 680.0), 2.0, 3.0),
    dielectrique(brule(isolant("papier", "Papier", 800.0, 0.05, 1400.0, JAMAIS, 40.0, [238, 234, 220]), 16.0, 506.0), 3.0, 16.0),
    dielectrique(brule(isolant("cuir", "Cuir", 860.0, 0.14, 1500.0, JAMAIS, 25.0, [132, 84, 52]), 18.0, 600.0), 3.0, 3.0),
    brule(isolant("charbon", "Charbon", 1350.0, 0.25, 1300.0, JAMAIS, 2.0, [34, 32, 34]), 27.0, 700.0),
    brule(isolant("charbon_bois", "Charbon de bois", 400.0, 0.1, 1000.0, JAMAIS, 1.0, [50, 46, 44]), 30.0, 620.0),
    dielectrique(brule(isolant("cire", "Cire", 900.0, 0.25, 2200.0, 335.0, 1.0, [240, 214, 140]), 42.0, 500.0), 2.3, 10.0),
    dielectrique(Matiere { transparente: true, ..isolant("glace", "Glace", 917.0, 2.2, 2100.0, 273.15, 1.0, [172, 206, 244]) }, 3.2, 3.0),
    // Les bains. L'eau salee reduit l'oxygene dissous : au vrai, un couple zinc-cuivre y donne trois quarts de volt.
    bain("eau", "Eau douce", 998.0, 20.0, 4184.0, 0.0, 5.0, [70, 120, 210]),
    bain("eau_salee", "Eau salée", 1025.0, 0.21, 3990.0, 0.0, 60.0, [64, 140, 190]),
    bain("acide", "Acide sulfurique dilué", 1220.0, 0.014, 3000.0, 0.0, 3000.0, [214, 220, 130]),
    bain("sulfate_cuivre", "Sulfate de cuivre", 1150.0, 0.22, 3600.0, 0.342, 1000.0, [40, 110, 220]),
    // Le silicium dope.
    dope("silicium_n", "Silicium dopé N", true, true, 1e-4, 0.0, 5e24, 2.6e-4, 1e-7, 8.0, [92, 98, 128]),
    dope("silicium_p", "Silicium dopé P", true, false, 1e-4, 0.0, 8e24, 5e-4, 1e-7, 10.0, [128, 92, 108]),
    // La fonte : du fer et quatre pour cent de carbone. Elle fond trois cents degres plus tot que lui, et casse net.
    fer(chimie(metal("fonte", "Fonte", 7200.0, 1.0e-6, 0.001, 52.0, 460.0, 1427.0, 200.0, [104, 106, 112]), -0.44, 2.0, 55.845), 500.0, 1.5),
    // Le silicium qui fait les jonctions fines : un dopant pour cinquante millions d'atomes, ou cent fois plus.
    dope("silicium_n_leger", "Silicium N léger", true, true, 0.046, 0.007, 1e21, 1.2e-3, 1e-5, 1.0, [104, 112, 150]),
    dope("silicium_p_leger", "Silicium P léger", true, false, 0.136, 0.007, 1e21, 3.5e-3, 1e-5, 1.0, [150, 104, 124]),
    dope("silicium_n_moyen", "Silicium N moyen", true, true, 7.8e-4, 0.004, 1e23, 8e-4, 2e-6, 1.5, [98, 104, 140]),
    dope("silicium_p_moyen", "Silicium P moyen", true, false, 1.9e-3, 0.004, 1e23, 2e-3, 2e-6, 1.5, [140, 98, 116]),
    // Le germanium des premiers transistors : une base N legere, et du P fort allie a l'indium.
    dope("germanium_n", "Germanium N léger", false, true, 0.016, 0.006, 1e21, 4.7e-3, 5e-5, 1.0, [150, 156, 148]),
    dope("germanium_p", "Germanium dopé P", false, false, 3.1e-5, 0.0, 1e25, 1e-3, 1e-8, 5.0, [162, 144, 140]),
    // La galene : du sulfure de plomb, un semi-conducteur tel qu'on le ramasse. Un fil fin pose dessus redresse.
    Matiere { nature: Nature::SemiN, semi: Some(Semi { n: true, dopage: 1e23, diffusion: 1e-3, vie: 1e-8, bande: 0.41, ni: 3e21, serre: 1.0, epsilon: 170.0, barriere: 0.5, sous_grille: 0.02 }), ..metal("galene", "Galène", 7600.0, 1.25e-3, 0.0, 2.3, 208.0, 1391.0, 20.0, [104, 108, 122]) },
    // Ce qui garde les charges.
    Matiere { transparente: true, ..dielectrique(isolant("silice", "Verre de silice", 2200.0, 1.4, 740.0, 1996.0, 48.0, [214, 230, 240]), 3.9, 500.0) },
    dielectrique(isolant("mica", "Mica", 2850.0, 0.5, 880.0, 1573.0, 170.0, [186, 176, 150]), 6.0, 118.0),
    dielectrique(isolant("titanate", "Titanate de baryum", 6020.0, 2.6, 430.0, 1898.0, 40.0, [226, 218, 198]), 1500.0, 5.0),
    // Une lame d'air entre deux conducteurs, d'une epaisseur choisie : l'etincelle y saute.
    Matiere { transparente: true, resistivite: 1e16, ..dielectrique(isolant("lame_d_air", "Lame d'air", 1.2, 0.026, 1005.0, JAMAIS, 0.0, [206, 226, 244]), 1.0, 3.0) },
    // Une ferrite de manganese et de zinc : elle porte le flux comme le fer, sans conduire. Le noyau des bobines de radio.
    Matiere { nature: Nature::Isolant, ..fer(metal("ferrite_douce", "Ferrite douce", 4800.0, 1e4, 0.0, 4.0, 700.0, 1700.0, 30.0, [58, 56, 62]), 800.0, 0.35) },
    // Des grains d'anthracite, serres sans l'etre trop : ils se touchent mieux quand on les presse. Le micro de 1880.
    brule(metal("charbon_grains", "Charbon en grains", 900.0, 5.0, 0.0, 0.3, 709.0, 3900.0, 0.01, [38, 37, 40]), 32.8, 973.0),
    // Un propergol solide, tel que les manuels le decrivent : il recule de sept millimetres par seconde sous soixante-dix bars.
    Matiere { ignition: 570.0, propulse: Some(Propulsif { a: 2.8e-5, n: 0.35, cstar: 1530.0, gamma: 1.2, flamme: 3000.0 }), ..isolant("propergol", "Propergol solide", 1750.0, 0.35, 1250.0, JAMAIS, 1.0, [112, 104, 100]) },
    // De quoi batir tout le reste (docs/plan-fabrication.md). Les pierres.
    dielectrique(isolant("silex", "Silex", 2600.0, 3.0, 730.0, 1986.0, 50.0, [92, 88, 84]), 4.5, 10.0),
    dielectrique(isolant("obsidienne", "Obsidienne", 2400.0, 1.3, 850.0, 1400.0, 40.0, [38, 30, 48]), 7.0, 10.0),
    dielectrique(isolant("calcaire", "Calcaire", 2600.0, 1.7, 850.0, 1100.0, 5.0, [214, 206, 184]), 8.0, 5.0),
    dielectrique(isolant("gres", "Grès", 2300.0, 2.3, 800.0, 1900.0, 4.0, [214, 196, 146]), 5.0, 5.0),
    dielectrique(isolant("ardoise", "Ardoise", 2800.0, 2.0, 760.0, 1500.0, 30.0, [78, 82, 90]), 7.0, 5.0),
    dielectrique(isolant("basalte", "Basalte", 2900.0, 1.7, 840.0, 1450.0, 12.0, [74, 74, 80]), 8.0, 5.0),
    dielectrique(Matiere { transparente: true, ..isolant("quartz", "Cristal", 2650.0, 7.0, 740.0, 1986.0, 50.0, [226, 224, 230]) }, 4.5, 40.0),
    dielectrique(Matiere { transparente: true, ..isolant("gemme", "Pierre fine", 3000.0, 6.0, 750.0, 2100.0, 100.0, [92, 190, 170]) }, 6.0, 40.0),
    dielectrique(brule(Matiere { transparente: true, ..isolant("diamant", "Diamant", 3515.0, 2000.0, 509.0, 3900.0, 1200.0, [126, 226, 226]) }, 32.8, 1070.0), 5.7, 1000.0),
    // La terre et ce qu'on en fait. L'argile crue seche ; cuite, c'est de la brique.
    isolant("argile", "Argile", 1800.0, 1.1, 1400.0, 1900.0, 0.2, [152, 160, 172]),
    isolant("terre", "Terre", 1500.0, 0.8, 1300.0, 1600.0, 0.02, [122, 88, 60]),
    isolant("sable", "Sable", 1600.0, 0.4, 830.0, 1986.0, 0.0, [222, 208, 160]),
    isolant("platre", "Plâtre", 1200.0, 0.4, 1090.0, 1720.0, 1.5, [236, 232, 224]),
    isolant("beton", "Béton", 2300.0, 1.6, 880.0, 1500.0, 3.0, [160, 160, 156]),
    isolant("sel", "Sel", 2160.0, 6.0, 860.0, 1074.0, 2.0, [238, 234, 232]),
    brule(isolant("soufre", "Soufre", 2070.0, 0.2, 710.0, 388.4, 1.0, [230, 208, 74]), 9.3, 505.0),
    Matiere { transparente: true, ..isolant("neige", "Neige", 300.0, 0.15, 2090.0, 273.15, 0.0, [240, 246, 250]) },
    // Ce que donnent les plantes.
    brule(isolant("bambou", "Bambou", 700.0, 0.2, 1700.0, JAMAIS, 160.0, [186, 188, 96]), 16.0, 550.0),
    brule(isolant("paille", "Paille", 120.0, 0.05, 2000.0, JAMAIS, 1.0, [214, 190, 104]), 15.0, 480.0),
    brule(isolant("corde", "Corde de chanvre", 900.0, 0.06, 1600.0, JAMAIS, 300.0, [206, 190, 150]), 17.0, 540.0),
    brule(isolant("feuillage", "Feuillage", 200.0, 0.1, 2700.0, JAMAIS, 0.5, [96, 146, 70]), 8.0, 560.0),
    brule(isolant("vegetal", "Fruits et légumes", 950.0, 0.5, 3800.0, JAMAIS, 0.3, [186, 140, 74]), 1.0, 600.0),
    brule(isolant("grain", "Grains", 780.0, 0.15, 1700.0, JAMAIS, 0.1, [226, 206, 156]), 14.0, 580.0),
    brule(isolant("pate", "Pâte", 1100.0, 0.4, 2800.0, JAMAIS, 0.1, [232, 212, 170]), 9.0, 560.0),
    brule(isolant("sucre", "Sucre", 1400.0, 0.3, 1700.0, 433.0, 0.5, [176, 104, 46]), 16.0, 620.0),
    brule(isolant("huile", "Corps gras", 920.0, 0.17, 2000.0, 305.0, 0.1, [238, 214, 120]), 37.0, 630.0),
    brule(isolant("laque", "Laque", 1200.0, 0.2, 1600.0, JAMAIS, 40.0, [120, 30, 26]), 25.0, 650.0),
    // Ce que donnent les betes.
    brule(isolant("laine", "Laine", 130.0, 0.04, 1360.0, JAMAIS, 5.0, [232, 230, 224]), 22.0, 870.0),
    brule(isolant("plume", "Plumes", 40.0, 0.03, 1400.0, JAMAIS, 1.0, [236, 236, 238]), 22.0, 860.0),
    isolant("os", "Os", 1900.0, 0.5, 1300.0, 1900.0, 100.0, [228, 222, 200]),
    brule(isolant("corne", "Corne et écaille", 1300.0, 0.3, 1500.0, JAMAIS, 100.0, [120, 104, 74]), 20.0, 750.0),
    brule(isolant("chair", "Viande et poisson", 1050.0, 0.5, 3500.0, JAMAIS, 0.2, [196, 96, 84]), 5.0, 620.0),
    brule(isolant("fromage", "Fromage et œufs", 1080.0, 0.35, 2800.0, 335.0, 0.1, [240, 208, 116]), 15.0, 600.0),
    // Les couleurs en poudre, le petrole et son bitume.
    isolant("pigment", "Pigment", 1500.0, 0.3, 900.0, 1600.0, 0.0, [150, 90, 150]),
    brule(isolant("petrole", "Pétrole", 850.0, 0.14, 2100.0, 250.0, 0.0, [36, 32, 30]), 43.0, 500.0),
    brule(isolant("bitume", "Bitume", 1040.0, 0.17, 1700.0, 390.0, 1.0, [30, 30, 32]), 40.0, 680.0),
    Matiere { resistivite: 9.6e-7, ..metal("mercure", "Mercure", 13_546.0, 9.6e-7, 0.0009, 8.3, 140.0, 234.3, 0.0, [206, 210, 216]) },
    // Les metaux des alliages.
    metal("chrome", "Chrome", 7190.0, 1.25e-7, 0.003, 93.9, 449.0, 2180.0, 280.0, [214, 220, 228]),
    fer(metal("cobalt", "Cobalt", 8900.0, 6.2e-8, 0.006, 100.0, 421.0, 1768.0, 225.0, [120, 134, 176]), 250.0, 1.8),
    metal("molybdene", "Molybdène", 10_280.0, 5.3e-8, 0.0044, 138.0, 251.0, 2896.0, 485.0, [150, 156, 170]),
    metal("manganese", "Manganèse", 7210.0, 1.44e-6, 0.0004, 7.8, 479.0, 1519.0, 200.0, [150, 134, 130]),
    metal("vanadium", "Vanadium", 6110.0, 1.97e-7, 0.0039, 30.7, 489.0, 2183.0, 400.0, [146, 160, 176]),
    metal("niobium", "Niobium", 8570.0, 1.52e-7, 0.0026, 53.7, 265.0, 2750.0, 275.0, [160, 164, 186]),
    metal("tantale", "Tantale", 16_690.0, 1.31e-7, 0.0035, 57.5, 140.0, 3290.0, 285.0, [124, 128, 146]),
    metal("antimoine", "Antimoine", 6697.0, 4.17e-7, 0.005, 24.4, 207.0, 903.8, 11.0, [196, 204, 208]),
    metal("lithium", "Lithium", 534.0, 9.28e-8, 0.0043, 84.8, 3582.0, 453.7, 1.0, [220, 220, 214]),
    metal("uranium", "Uranium", 19_050.0, 2.8e-7, 0.0034, 27.5, 116.0, 1405.3, 400.0, [128, 138, 108]),
    // Une piece deja faite, que l'on rapporte sur l'ouvrage : une serrure, une montre, un coffre. Sa nuance dit laquelle.
    isolant("piece", "Pièce rapportée", 1000.0, 0.5, 1000.0, 1500.0, 20.0, [196, 164, 92]),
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

    /// Elle se plie comme elle veut : une etoffe, une peau, une gomme.
    pub fn souple(&self) -> bool {
        matches!(self.mot, "caoutchouc" | "coton" | "cuir" | "papier" | "laine")
    }

    /// Une chose faite de cette seule matiere se retaille-t-elle en autre chose ? Du bois, de la pierre, du verre, une gemme : oui ; un
    /// metal se refond d'abord, une etoffe se decoud mal.
    pub fn retaille(&self) -> bool {
        matches!(
            self.mot,
            "pin" | "chene" | "bambou" | "granite" | "calcaire" | "gres" | "ardoise" | "basalte" | "obsidienne" | "silex" | "quartz" | "gemme" | "diamant" | "verre" | "glace" | "neige" | "argile" | "terre" | "sable" | "charbon" | "charbon_bois" | "paille" | "os" | "sel" | "soufre"
        )
    }

    /// Une pierre, ou une terre cuite : cela se taille.
    pub fn pierre(&self) -> bool {
        matches!(self.mot, "granite" | "calcaire" | "gres" | "ardoise" | "basalte" | "obsidienne" | "silex" | "quartz" | "gemme" | "diamant" | "brique" | "porcelaine" | "argile" | "sel" | "glace")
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
