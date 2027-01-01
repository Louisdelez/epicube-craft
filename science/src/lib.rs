//! Le noyau scientifique du jeu (docs/plan-science.md). Une piece n'a pas de fonction : elle a une forme et de vraies
//! matieres, et tout le reste s'en calcule. Unites SI partout (metre, kilogramme, seconde, ampere, kelvin).
//!
//! - `matieres` : les vraies matieres et leurs constantes ;
//! - `plan` : le plan d'une piece (16 x 16 x 16 cases), son ecriture en octets et sa cle ;
//! - `analyse` : ce que la forme donne : masse, morceaux, resistances, bobines, aimants, prise au vent ;
//! - `machine` : les pieces posees cote a cote, qui vivent ensemble : courants, chaleur, rotation ;
//! - `eau` : l'eau, sa vapeur et l'air, d'apres les vraies tables ;
//! - `substances` : les vraies substances, leur formule et leur thermochimie ;
//! - `chimie` : les reactions qui s'en deduisent, et les tas qui chauffent, fondent et reagissent ;
//! - `electronique` : jonctions, transistors, lampes, condensateurs, et les ondes ;
//! - `informatique` : des puces gravees, leurs portes, leurs memoires et leurs programmes ;
//! - `fluides` : ce qui remplit les creux des pieces et y coule, et ce que sa pression pousse ;
//! - `nappe` : les liquides a l'air libre du monde : niveaux, courants, chutes, pression, et la lave ;
//! - `ouvrage` : ce que l'on batit a l'atelier, a toutes les echelles, et ses etapes ;
//! - `grille` : des cases sur plusieurs blocs ;
//! - `engin` : une machine qui n'est plus fixee : elle roule, flotte, vole ou tombe, d'apres sa forme et ses masses ;
//! - `vivant` : la plante et sa terre, la bete, le corps, les germes, l'heredite et les populations ;
//! - `exemples` : des plans tout faits, que rien ne distingue de ceux d'un joueur.
pub mod analyse;
pub mod chimie;
pub mod eau;
pub mod electronique;
pub mod engin;
pub mod exemples;
pub mod flotte;
pub mod fluides;
pub mod geometrie;
pub mod grille;
pub mod informatique;
pub mod machine;
pub mod matieres;
pub mod nappe;
pub mod ouvrage;
pub mod plan;
pub mod substances;
pub mod systeme;
pub mod taille;
pub mod vivant;

/// Les constantes de la nature.
pub mod unites {
    /// La pesanteur au sol (m/s2).
    pub const G: f64 = 9.806_65;
    /// Stefan-Boltzmann (W/m2/K4).
    pub const SIGMA: f64 = 5.670_374_419e-8;
    /// Faraday (C/mol).
    pub const FARADAY: f64 = 96_485.332_12;
    /// La permeabilite du vide (H/m).
    pub const MU0: f64 = 1.256_637_062_12e-6;
    /// Zero degre Celsius (K).
    pub const ZERO: f64 = 273.15;
    /// La temperature ou se donnent les resistivites (K).
    pub const T20: f64 = 293.15;
    /// k/e : la tension thermique par kelvin (V/K).
    pub const KB_E: f64 = 8.617_333_262e-5;
}
