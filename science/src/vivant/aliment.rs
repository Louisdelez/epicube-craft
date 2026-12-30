//! Ce que nourrit un aliment, et ce qu'un corps en fait. Les valeurs sont celles des tables de composition (l'USDA FoodData
//! Central, la table Ciqual) : par cent grammes tels quels, l'eau, les proteines, les graisses, les sucres, et ce qu'il faut de
//! vitamines et de sels pour ne pas tomber malade.
//!
//! L'energie se calcule, elle ne se donne pas : quatre kilocalories par gramme de proteine ou de sucre, neuf par gramme de
//! graisse, sept par gramme d'alcool (Atwater). Une kilocalorie vaut 4 184 joules.

/// Ce qu'un gramme rend (kJ).
pub const PROTEINE: f64 = 16.74;
pub const SUCRE: f64 = 16.74;
pub const GRAISSE: f64 = 37.66;
pub const ALCOOL: f64 = 29.29;
/// Une kilocalorie (kJ).
pub const KCAL: f64 = 4.184;

/// Les vitamines et les sels suivis : ce qu'il en faut par jour (mg), ce que le corps en tient en reserve (jours), le mal qui
/// vient a en manquer, et ce qui arrive a en avoir trop (mg par jour, 0 : jamais trop).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitamine {
    pub mot: &'static str,
    pub nom: &'static str,
    pub mal: &'static str,
    pub par_jour: f64,
    pub reserve: f64,
    pub trop: f64,
}
const fn v(mot: &'static str, nom: &'static str, mal: &'static str, par_jour: f64, reserve: f64, trop: f64) -> Vitamine {
    Vitamine { mot, nom, mal, par_jour, reserve, trop }
}
/// **Une ligne ne change jamais de place.**
pub const VITAMINES: [Vitamine; 8] = [
    v("c", "Vitamine C", "le scorbut", 45.0, 60.0, 0.0),
    v("a", "Vitamine A", "la cécité nocturne", 0.9, 400.0, 3.0),
    v("b1", "Vitamine B1", "le béribéri", 1.2, 20.0, 0.0),
    v("b3", "Vitamine B3", "la pellagre", 16.0, 50.0, 0.0),
    v("b12", "Vitamine B12", "l'anémie", 0.0024, 900.0, 0.0),
    v("d", "Vitamine D", "le rachitisme", 0.015, 60.0, 0.1),
    v("fer", "Fer", "l'anémie", 11.0, 300.0, 45.0),
    v("iode", "Iode", "le goitre", 0.15, 90.0, 1.1),
];

/// Ce que vaut cent grammes d'un aliment, tel qu'on le mange.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Aliment {
    /// En grammes pour cent : l'eau, les proteines, les graisses, les sucres (fibres comprises), l'alcool, le sel.
    pub eau: f64,
    pub proteine: f64,
    pub graisse: f64,
    pub sucre: f64,
    pub alcool: f64,
    pub sel: f64,
    /// Les huit vitamines et sels (mg pour cent grammes).
    pub vitamines: [f64; 8],
    /// Ce qu'il porte de poison (0 a 1 : une dose mortelle par cent grammes).
    pub poison: f64,
    /// Ce qui s'en digere (0 a 1) ; une ecorce ou une herbe, peu.
    pub digeste: f64,
    /// Comme il est fade ou bon (0 a 1).
    pub gout: f64,
}

impl Aliment {
    /// L'energie de cent grammes (kJ).
    pub fn energie(&self) -> f64 {
        (PROTEINE * self.proteine + GRAISSE * self.graisse + SUCRE * self.sucre + ALCOOL * self.alcool) * self.digeste
    }
    /// Un aliment fait de parts d'autres (parts quelconques, ramenees a un).
    pub fn melange(l: &[(Aliment, f64)]) -> Aliment {
        let tout: f64 = l.iter().map(|x| x.1).sum();
        let mut a = Aliment { digeste: 0.0, ..Default::default() };
        if tout <= 0.0 {
            return a;
        }
        for (x, p) in l {
            let p = p / tout;
            a.eau += p * x.eau;
            a.proteine += p * x.proteine;
            a.graisse += p * x.graisse;
            a.sucre += p * x.sucre;
            a.alcool += p * x.alcool;
            a.sel += p * x.sel;
            a.poison += p * x.poison;
            a.gout += p * x.gout;
            a.digeste += p * x.digeste;
            for k in 0..8 {
                a.vitamines[k] += p * x.vitamines[k];
            }
        }
        a
    }
    /// Ce qu'il devient en perdant de l'eau (0 a 1 de ce qu'il en a) : le sechage, le fumage, la cuisson.
    pub fn seche(&self, part: f64) -> Aliment {
        let perdu = self.eau * part.clamp(0.0, 0.99);
        let f = 100.0 / (100.0 - perdu);
        let mut a = Aliment { eau: (self.eau - perdu) * f, ..*self };
        for x in [&mut a.proteine, &mut a.graisse, &mut a.sucre, &mut a.alcool, &mut a.sel, &mut a.poison] {
            *x *= f;
        }
        for k in 0..8 {
            a.vitamines[k] *= f;
        }
        a
    }
    /// La cuisson : elle rend digeste, et brule une part des vitamines fragiles (C et B1).
    pub fn cuit(&self, chaleur: f64) -> Aliment {
        let mut a = Aliment { digeste: (self.digeste + 0.25 * chaleur).min(0.98), poison: self.poison * (1.0 - 0.8 * chaleur), gout: (self.gout + 0.2 * chaleur).min(1.0), ..*self };
        a.vitamines[0] *= 1.0 - 0.5 * chaleur;
        a.vitamines[2] *= 1.0 - 0.3 * chaleur;
        a.seche(0.25 * chaleur)
    }
}

const fn al(eau: f64, proteine: f64, graisse: f64, sucre: f64, vitamines: [f64; 8], digeste: f64, gout: f64) -> Aliment {
    Aliment { eau, proteine, graisse, sucre, alcool: 0.0, sel: 0.0, vitamines, poison: 0.0, digeste, gout }
}
/// Quelques aliments de table, pour s'y comparer et pour composer les autres. Ordre des vitamines : C, A, B1, B3, B12, D, fer, iode.
pub const BLE: Aliment = al(10.6, 13.7, 2.5, 71.2, [0.0, 0.0, 0.38, 5.5, 0.0, 0.0, 3.5, 0.0], 0.90, 0.3);
pub const PAIN: Aliment = al(37.0, 8.5, 3.2, 49.0, [0.0, 0.0, 0.42, 4.4, 0.0, 0.0, 3.6, 0.0], 0.95, 0.7);
pub const RIZ: Aliment = al(11.6, 7.1, 0.7, 79.9, [0.0, 0.0, 0.07, 1.6, 0.0, 0.0, 0.8, 0.0], 0.95, 0.4);
pub const RIZ_COMPLET: Aliment = al(10.4, 7.9, 2.9, 77.2, [0.0, 0.0, 0.40, 5.1, 0.0, 0.0, 1.5, 0.0], 0.90, 0.4);
/// Le mais porte 3,6 mg de niacine, mais liee : le corps n'en tire guere que ce que lui donnent ses proteines, d'ou la pellagre
/// de ceux qui n'ont que lui. La chaux la libere (c'est la nixtamalisation) : voir `MAIS_CHAULE`.
pub const MAIS: Aliment = al(10.4, 9.4, 4.7, 74.3, [0.0, 0.011, 0.39, 0.6, 0.0, 0.0, 2.7, 0.0], 0.88, 0.4);
pub const MAIS_CHAULE: Aliment = Aliment { vitamines: [0.0, 0.011, 0.30, 3.6, 0.0, 0.0, 2.7, 0.0], digeste: 0.92, ..MAIS };
pub const POMME_DE_TERRE: Aliment = al(79.0, 2.0, 0.1, 17.5, [19.7, 0.0, 0.08, 1.1, 0.0, 0.0, 0.8, 0.0], 0.60, 0.3);
pub const HARICOT: Aliment = al(11.8, 21.6, 1.4, 63.0, [4.5, 0.0, 0.50, 2.1, 0.0, 0.0, 5.0, 0.0], 0.75, 0.4);
pub const CHOU: Aliment = al(92.2, 1.3, 0.1, 5.8, [36.6, 0.005, 0.06, 0.2, 0.0, 0.0, 0.5, 0.0], 0.55, 0.3);
pub const POMME: Aliment = al(85.6, 0.3, 0.2, 13.8, [4.6, 0.003, 0.02, 0.1, 0.0, 0.0, 0.1, 0.0], 0.70, 0.9);
pub const BOEUF: Aliment = al(72.0, 20.0, 7.0, 0.0, [0.0, 0.0, 0.05, 5.0, 0.0026, 0.0, 2.1, 0.0], 0.95, 0.6);
pub const POISSON: Aliment = al(76.0, 20.0, 3.5, 0.0, [0.0, 0.015, 0.09, 5.4, 0.0032, 0.011, 0.4, 0.10], 0.95, 0.6);
pub const FOIE: Aliment = al(70.8, 20.4, 3.6, 3.9, [1.3, 4.97, 0.19, 13.2, 0.0597, 0.0012, 4.9, 0.0], 0.95, 0.3);
pub const OEUF: Aliment = al(76.2, 12.6, 9.5, 0.7, [0.0, 0.16, 0.04, 0.1, 0.0011, 0.002, 1.8, 0.027], 0.95, 0.6);
pub const LAIT: Aliment = al(88.1, 3.3, 3.3, 4.7, [0.9, 0.046, 0.04, 0.1, 0.0005, 0.0013, 0.03, 0.016], 0.97, 0.8);
pub const FROMAGE: Aliment = al(37.0, 25.0, 33.0, 1.3, [0.0, 0.30, 0.03, 0.1, 0.0008, 0.0006, 0.7, 0.045], 0.95, 0.9);
pub const BEURRE: Aliment = al(16.2, 0.9, 81.1, 0.1, [0.0, 0.68, 0.0, 0.0, 0.0002, 0.0015, 0.0, 0.0], 0.98, 0.9);
pub const MIEL: Aliment = al(17.1, 0.3, 0.0, 82.1, [0.5, 0.0, 0.0, 0.1, 0.0, 0.0, 0.4, 0.0], 0.99, 1.0);
pub const VOLAILLE: Aliment = al(75.0, 21.0, 3.0, 0.0, [0.0, 0.016, 0.07, 9.0, 0.0004, 0.0001, 0.9, 0.0], 0.95, 0.6);
pub const PORC: Aliment = al(65.0, 19.0, 15.0, 0.0, [0.0, 0.002, 0.70, 4.5, 0.0007, 0.0007, 0.9, 0.0], 0.95, 0.7);
pub const LARD: Aliment = al(0.5, 0.5, 99.0, 0.0, [0.0; 8], 0.95, 0.4);
pub const CRUSTACE: Aliment = al(79.0, 18.5, 1.0, 0.5, [2.0, 0.005, 0.03, 1.8, 0.0040, 0.0, 0.8, 0.10], 0.95, 0.8);
pub const NOIX: Aliment = al(4.0, 13.0, 66.0, 14.0, [1.3, 0.001, 0.40, 1.1, 0.0, 0.0, 2.8, 0.0], 0.90, 0.8);
pub const SOJA: Aliment = al(72.0, 12.0, 5.2, 9.0, [6.1, 0.0, 0.20, 0.9, 0.0, 0.0, 2.3, 0.0], 0.85, 0.4);
pub const TOFU: Aliment = al(84.5, 8.1, 4.8, 1.9, [0.1, 0.0, 0.08, 0.2, 0.0, 0.0, 2.0, 0.0], 0.95, 0.4);
pub const ALGUE: Aliment = al(85.0, 5.8, 0.3, 5.1, [39.0, 0.26, 0.10, 1.5, 0.0, 0.0, 1.8, 1.0], 0.70, 0.5);
pub const AGRUME: Aliment = al(85.2, 0.8, 0.3, 13.3, [26.7, 0.034, 0.06, 0.4, 0.0, 0.0, 0.2, 0.0], 0.90, 0.9);
pub const BAIE: Aliment = al(84.0, 0.8, 0.4, 14.0, [12.0, 0.003, 0.04, 0.4, 0.0, 0.0, 0.3, 0.0], 0.85, 0.9);
pub const LEGUME: Aliment = al(94.0, 1.0, 0.2, 4.0, [14.0, 0.042, 0.04, 0.6, 0.0, 0.0, 0.3, 0.0], 0.80, 0.5);
pub const CAROTTE: Aliment = al(88.3, 0.9, 0.2, 9.6, [5.9, 0.835, 0.07, 1.0, 0.0, 0.0, 0.3, 0.0], 0.75, 0.6);
pub const COURGE: Aliment = al(91.6, 1.0, 0.1, 6.5, [9.0, 0.426, 0.05, 0.6, 0.0, 0.0, 0.8, 0.0], 0.75, 0.5);
pub const PATATE_DOUCE: Aliment = al(77.0, 1.6, 0.1, 20.0, [2.4, 0.709, 0.08, 0.6, 0.0, 0.0, 0.6, 0.0], 0.65, 0.6);
pub const AVOCAT: Aliment = al(73.0, 2.0, 14.7, 8.5, [10.0, 0.007, 0.07, 1.7, 0.0, 0.0, 0.6, 0.0], 0.90, 0.8);
pub const CHAMPIGNON: Aliment = al(91.0, 2.7, 0.3, 4.3, [2.0, 0.0, 0.08, 3.7, 0.0, 0.0002, 0.5, 0.0], 0.70, 0.6);
pub const CHOCOLAT: Aliment = al(1.4, 7.8, 42.6, 46.0, [0.0, 0.002, 0.03, 1.1, 0.0003, 0.0, 11.9, 0.0], 0.90, 1.0);
pub const SUCRE_BLANC: Aliment = al(0.2, 0.0, 0.0, 99.8, [0.0; 8], 1.0, 0.9);
pub const CIDRE: Aliment = Aliment { alcool: 4.0, ..al(92.5, 0.0, 0.0, 3.5, [0.0; 8], 1.0, 0.8) };
pub const EAU: Aliment = al(100.0, 0.0, 0.0, 0.0, [0.0; 8], 1.0, 0.2);
