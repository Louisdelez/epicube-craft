//! Les vraies cotes de ce qui a une taille connue, et ce que l'on dit de chaque metier.
use shared::apport as ap;
use shared::items::{self as it, Id};
use shared::science::ouvrage::Ouvrage;

pub struct Reel {
    /// Sa vraie longueur (m) ; sinon, son poids donne son echelle.
    pub long: Option<f64>,
    pub kg: Option<f64>,
    pub creux: bool,
    /// Combien de cubes dans sa longueur, et combien en tout, a peu pres.
    pub n: (usize, usize),
    pub cubes: f64,
}
pub fn de(id: Id) -> Reel {
    let r = |long: f64, kg: f64, n: (usize, usize), creux: bool| Reel { long: Some(long), kg: Some(kg), creux, n, cubes: 350.0 };
    let p = |kg: f64| Reel { long: None, kg: Some(kg), creux: false, n: (9, 18), cubes: 220.0 };
    match id {
        // Une caillette de veau, salee et sechee.
        ap::PRESURE => p(0.2),
        // L'horlogerie : une montre de poche fait cinq centimetres et demi, son mouvement quatre et demi.
        ap::MOUVEMENT | ap::CADRAN | ap::VERRE_CRISTAL => r(0.045, 0.05, (15, 15), false),
        ap::RESSORT | ap::ROUAGE => r(0.03, 0.01, (15, 15), false),
        ap::ECHAPPEMENT => r(0.02, 0.005, (14, 14), false),
        ap::BOITIER | ap::MONTRE_POCHE | ap::MONTRE_LUNE | ap::MONTRE_REPETITION | ap::MONTRE_LAQUEE | ap::MONTRE_CHEMINOT => r(0.055, 0.12, (15, 15), false),
        it::FISHING_ROD => r(1.8, 0.4, (45, 45), false),
        _ if it::meal(id).is_some() => p(0.4),
        _ => Reel { long: None, kg: None, creux: false, n: (8, 20), cubes: 220.0 },
    }
}

/// Le vrai metier, en deux phrases.
pub fn note(o: &Ouvrage) -> &'static str {
    let a = |l: &[&str]| o.corps.iter().any(|c| l.contains(&c.m().mot));
    if a(&["acier", "fer"]) && a(&["pin", "chene"]) {
        "Le fer se forge au jaune, vers mille deux cents degrés ; le bois se scie dans le fil, puis l'on assemble."
    } else if a(&["acier", "fer", "fonte"]) {
        "Le fer se travaille au jaune, vers mille deux cents degrés, et se réchauffe dès qu'il noircit."
    } else if a(&["cuivre", "or", "argent", "bronze", "laiton", "plomb", "etain"]) {
        "Ce métal se bat à froid ; on le recuit au rouge sombre quand il durcit sous le marteau."
    } else if a(&["verre"]) {
        "Le verre se coupe d'un trait de diamant, puis se casse net au bord de la table."
    } else if a(&["granite", "calcaire", "gres", "basalte", "ardoise", "quartz", "obsidienne"]) {
        "On suit le lit de la pierre : tracer, dégrossir au ciseau, puis dresser les faces."
    } else if a(&["brique", "argile"]) {
        "La terre se monte humide, sèche à l'ombre, puis cuit au rouge cerise, vers neuf cents degrés."
    } else if a(&["laine", "coton", "corde", "cuir"]) {
        "On coupe dans le droit fil, on assemble à grands points, puis on coud serré."
    } else if a(&["pin", "chene", "bambou"]) {
        "Le bois se fend dans son fil ; on le scie un peu trop long, puis on ajuste au rabot."
    } else if a(&["grain", "pate", "chair", "vegetal", "fromage", "sucre", "huile"]) {
        "Tout se prépare et se coupe d'abord ; on dresse à la fin, du plus lourd au plus léger."
    } else {
        ""
    }
}
