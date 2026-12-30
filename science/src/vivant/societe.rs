//! La societe : ce qu'un champ nourrit, ce qu'on apprend et oublie, ce que valent les choses.
//!
//! - **Ce qu'un hectare nourrit** : sa recolte, moins la semence et les pertes, en kilocalories, au regard des 2 500 par
//!   jour d'un adulte.
//! - **La courbe d'apprentissage** (Wright, 1936) : chaque fois qu'on a fait deux fois plus d'ouvrages, chacun coute une
//!   part fixe de moins (un cinquieme pour les avions de Wright).
//! - **La courbe de l'oubli** (Ebbinghaus, 1885) : ce qu'on garde d'une lecon apprise, d'heure en heure et de jour en jour.
//! - **Le prix du grain** : la demande de pain plie peu (elasticite 0,4) ; une recolte courte d'un dixieme fait monter le
//!   prix de trois, d'une moitie le fait quintupler (la loi de King, 1696). Le grain garde d'une annee sur l'autre amortit.

/// Un adulte mange 2 500 kcal par jour.
pub const RATION: f64 = 2500.0;

/// Combien de personnes un hectare nourrit toute l'annee : recolte et semence (t/ha), kilocalories par kilo, part perdue.
pub fn nourrit(recolte: f64, semence: f64, kcal_kg: f64, pertes: f64) -> f64 {
    ((recolte - semence).max(0.0) * 1000.0 * kcal_kg * (1.0 - pertes.clamp(0.0, 1.0))) / (RATION * 365.0)
}

/// Ce que coute le `n`-ieme ouvrage, si le premier a coute `premier` et que chaque doublement garde la part `taux` du cout.
pub fn cout_appris(premier: f64, n: f64, taux: f64) -> f64 {
    premier * n.max(1.0).powf(taux.log2())
}

/// La part d'une lecon qui reste apres `minutes` (ce qu'on epargne a la rapprendre ; la formule d'Ebbinghaus).
pub fn souvenir(minutes: f64) -> f64 {
    let l = minutes.max(1.0).log10();
    1.84 / (l.powf(1.25) + 1.84)
}

/// Le marche d'une denree : son prix d'une annee ordinaire, ce qu'on en mange alors, et combien la demande plie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marche {
    pub prix: f64,
    pub besoin: f64,
    pub elasticite: f64,
    /// Ce qui reste des annees passees, dans les greniers.
    pub stock: f64,
}

/// Le ble d'autrefois : une annee de besoin, au prix de un.
pub const BLE: Marche = Marche { prix: 1.0, besoin: 1.0, elasticite: 0.4, stock: 0.0 };

impl Marche {
    /// Le prix quand il y a `offre` a vendre.
    pub fn prix_de(&self, offre: f64) -> f64 {
        self.prix * (offre.max(1e-6) / self.besoin).powf(-1.0 / self.elasticite)
    }
    /// Une annee : la recolte s'ajoute au grenier. Les annees pleines, on y garde ce qui depasse le besoin, jusqu'a `garde`
    /// annees de besoin ; les annees maigres, on le vide. Rend le prix de l'annee.
    pub fn annee(&mut self, recolte: f64, garde: f64) -> f64 {
        let dispo = recolte.max(0.0) + self.stock;
        let reserve = garde.max(0.0) * self.besoin;
        let offre = if dispo > self.besoin + reserve { dispo - reserve } else { dispo.min(self.besoin) };
        self.stock = dispo - offre;
        self.prix_de(offre)
    }
}
